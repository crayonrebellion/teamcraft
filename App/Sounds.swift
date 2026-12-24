import Foundation
import GameAudio
import GameCore
import GameNet

/// Compares the game with its last condition, and plays the correct sounds.
final class Sounds {
    static let player = AudioPlayer()

    private var walked: [UInt16: (place: SIMD3<Double>, distance: Double)] = [:]
    private var satchel = Satchel()
    private var health = Vitals.limit
    private var hasFainted = false
    private var isInWater = false
    private var glimmer = 0
    private var hasChest = false
    private var hurt: Set<UInt32> = []
    /// The wild dragons that growl now.
    private var growls: Set<UInt32> = []
    private var known: Set<UInt32> = []
    private var wardenAction = 0
    private var hasWarden = false
    private var nextDig = 0.0
    private var lastTime = 0.0
    private var isReady = false
    /// The time of the last storm light. The thunder comes later.
    private var thunderTime: Double?

    func play(_ sound: Sound, _ session: GameSession, at place: SIMD3<Double>? = nil, volume: Float = 1) {
        let yaw = Double(session.yaw)
        Self.player.play(sound, volume: volume, offset: place.map { $0 - session.body.eye } ?? .zero, right: [cos(yaw), 0, sin(yaw)], now: session.now)
    }

    func thunder(at time: Double) { thunderTime = time + .random(in: 0.5...2.2) }

    func update(_ session: GameSession, rain: Float) {
        let now = session.now, time = min(now - lastTime, 0.25), client = session.client, body = session.body
        lastTime = now
        // The first values are not events.
        if !isReady, session.state == .playing, session.readyPart > 0.9 {
            isReady = true
            (satchel, health, glimmer) = (client.satchel, client.vitals.health, client.glimmer)
            known = Set(client.entities.keys)
            _ = client.takeBlockChanges()
        }
        guard isReady else { return }

        if body.isOnGround, !body.isFlying { step(client.number, body.position, session, volume: 0.5) }
        for (number, player) in client.players { step(number, player.pose(at: now).position, session, volume: 0.6) }
        if let position = session.digTarget, now >= nextDig {
            nextDig = now + 0.24
            if let kind = client.block(x: position.x, y: position.y, z: position.z)?.kind { play(Self.dig(kind), session, volume: 0.55) }
        }
        for change in client.takeBlockChanges() { play(change, session) }

        if client.satchel != satchel {
            if session.panel == .none, Self.total(client.satchel) > Self.total(satchel) { play(.pickup, session, volume: 0.6) }
            satchel = client.satchel
        }
        if client.vitals.health < health - 0.4 { play(.hurt, session) }
        health = client.vitals.health
        if client.glimmer > glimmer { play(.glimmer, session, volume: 0.5) }
        glimmer = client.glimmer
        if (client.faintReason != nil) != hasFainted {
            hasFainted.toggle()
            if hasFainted { play(.faint, session) }
        }
        if (client.chest != nil) != hasChest {
            hasChest.toggle()
            play(.chest, session, volume: hasChest ? 0.8 : 0.4)
        }
        if body.isInWater != isInWater {
            isInWater = body.isInWater
            if isInWater || body.velocity.y > 1 { play(.splash, session, volume: Float(min(abs(body.velocity.y) / 8 + 0.2, 1))) }
        }
        updateCreatures(session, time)
        if let thunderTime, now >= thunderTime {
            self.thunderTime = nil
            play(.thunder, session, volume: 0.9)
        }
        Self.player.setRain(rain)
        let isNight = client.timeOfDay < 0.22 || client.timeOfDay > 0.78
        Self.player.updateMusic(hasWarden ? .battle : Underglow.contains(body.position.x) ? .reef : isNight ? .night : .day, now: now)
    }

    private func step(_ number: UInt16, _ place: SIMD3<Double>, _ session: GameSession, volume: Float) {
        var walk = walked[number] ?? (place, 0)
        let x = place.x - walk.place.x, z = place.z - walk.place.z, distance = (x * x + z * z).squareRoot()
        walk.place = place
        if distance < 3 { walk.distance += distance }
        if walk.distance > 2.1 {
            walk.distance = 0
            let cell = SIMD3(place.x.rounded(.down), (place.y - 0.1).rounded(.down), place.z.rounded(.down))
            if let kind = session.client.block(x: Int32(cell.x), y: Int32(cell.y), z: Int32(cell.z))?.kind, kind != .air, kind != .water {
                let sound: Sound = switch Self.dig(kind) {
                case .digStone: .stepStone
                case .digWood: .stepWood
                default: [.sand, .redSand, .ash, .reefSand, .gravel, .snow, .snowTurf].contains(kind) ? .stepSand : .stepSoft
                }
                play(sound, session, at: number == session.client.number ? nil : place, volume: volume)
            }
        }
        walked[number] = walk
    }

    private func updateCreatures(_ session: GameSession, _ time: Double) {
        var warden = false, newHurt: Set<UInt32> = [], newGrowls: Set<UInt32> = []
        for (id, entity) in session.client.entities {
            let state = entity.state, place = state.position
            switch state.kind {
            case .gloomcap, .rattlekin, .duskwing, .tideling:
                if state.detail & 1 != 0 { newHurt.insert(id) }
                if Double.random(in: 0..<1) < time / 7 {
                    let sound: Sound = state.kind == .gloomcap ? .gloom : state.kind == .duskwing ? .flutter : .rattle
                    play(sound, session, at: place, volume: 0.6)
                }
            case .murkstalker, .gloombell, .thornback, .umbrox:
                if state.detail & 1 != 0 { newHurt.insert(id) }
                if Double.random(in: 0..<1) < time / 6 {
                    let sound: Sound = state.kind == .gloombell ? .chime : state.kind == .umbrox ? .roar : .crackle
                    play(sound, session, at: place, volume: 0.7)
                }
            case .breath, .lightBall:
                if !known.contains(id) { play(state.kind == .breath ? .breath : .spore, session, at: place, volume: 0.8) }
            case .woolback, .puddleHen, .shellTortoise, .sheep, .cow, .pig, .bird, .horse, .wolf, .cat, .dragon, .villager:
                if AnimalCoat(state.coat).isGrowling {
                    newGrowls.insert(id)
                    if !growls.contains(id) { play(.growl, session, at: place) }
                }
                if AnimalLook(state.detail).isHurt {
                    newHurt.insert(id)
                    if !hurt.contains(id) { play(Self.voice(state.kind), session, at: place, volume: 0.7) }
                }
                let isFighting = [.wolf, .cat, .dragon].contains(state.kind) && AnimalLook(state.detail).isFighting
                if Double.random(in: 0..<1) < time / (isFighting ? 1 : 22) { play(Self.voice(state.kind), session, at: place, volume: 0.5) }
            case .spore, .tideRock:
                if !known.contains(id) { play(state.kind == .spore ? .spore : .rock, session, at: place, volume: 0.7) }
            case .tideWarden:
                warden = true
                if state.detail & 1 != 0 { newHurt.insert(id) }
                let action = Int(state.detail >> 1 & 3)
                if wardenAction == 1, action != 1 { play(.slam, session, at: place) }
                wardenAction = action
            case .drop, .fishingFloat: break
            }
        }
        for id in newHurt.subtracting(hurt) { if let entity = session.client.entities[id] { play(.hit, session, at: entity.state.position, volume: 0.8) } }
        hurt = newHurt
        growls = newGrowls
        known = Set(session.client.entities.keys)
        if warden, !hasWarden { play(.bell, session) }
        hasWarden = warden
    }

    private func play(_ change: GameClient.BlockChange, _ session: GameSession) {
        let old = change.old, new = change.new, p = change.position
        let place = SIMD3(Double(p.x) + 0.5, Double(p.y) + 0.5, Double(p.z) + 0.5)
        if old.kind == new.kind {
            if new.kind.isDoor { play(.door, session, at: place, volume: 0.7) }
            if new.kind == .sparkSwitch || new.kind == .stepPlate { play(.click, session, at: place) }
        } else if new.kind == .glowWell {
            play(.well, session, at: place)
        } else if new.isAir || new.kind == .water, !old.isAir, old.kind != .water {
            let sound: Sound = switch Self.dig(old.kind) {
            case .digStone: old.kind == .glass ? .breakGlass : .breakStone
            case .digWood: .breakWood
            default: .breakSoft
            }
            play(sound, session, at: place, volume: 0.75)
        } else if old.isAir || old.kind == .water, new.definition.isSolid {
            play(.place, session, at: place, volume: 0.75)
        }
    }

    private static func voice(_ kind: EntityKind) -> Sound {
        switch kind {
        case .sheep, .woolback: .bleat
        case .cow: .moo
        case .pig: .grunt
        case .bird: .chirp
        case .horse: .neigh
        case .wolf: .bark
        case .cat: .meow
        case .dragon: .roar
        case .villager: .hello
        default: .animal
        }
    }

    private static func dig(_ kind: BlockKind) -> Sound {
        switch BlockDefinition.of(kind).tool {
        case .pick: .digStone
        case .axe: .digWood
        default: .digSoft
        }
    }

    private static func total(_ satchel: Satchel) -> Int { satchel.slots.reduce(0) { $0 + Int($1?.count ?? 0) } }
}
