import AppKit
import GameAudio
import GameCore
import GameNet
import GameRender
import MetalKit
import Observation

/// One game that a player can see and control.
@Observable
final class GameSession {
    struct Hosting {
        let host: GameHost
        let listener: HostListener?
        let code: String
        let port: UInt16
    }

    struct NameTag: Identifiable, Equatable {
        let id: UInt32
        let name: String
        let color: Int
        let place: CGPoint
        /// The name of a pet has a smaller picture.
        var isPet = false
    }

    enum Panel { case none, pause, blocks, satchel, chat, runes, map, settings, trade, petName }

    // The screen shows these values.
    private(set) var state = GameClient.State.connecting
    private(set) var tags: [NameTag] = []
    private(set) var chat: [GameClient.ChatLine] = []
    private(set) var readyPart = 0.0
    private(set) var framesPerSecond = 0
    private(set) var saveProblem: String?
    private(set) var satchel = Satchel()
    private(set) var chest: Satchel?
    private(set) var vitals = Vitals()
    private(set) var faintReason: String?
    private(set) var stations: Set<Station> = [.hands]
    private(set) var isCreative = true
    private(set) var glimmer = 0
    /// The effects of the drinks with the seconds that remain.
    private(set) var effects: [Effect: Int] = [:]
    /// The strength of the Tide Warden from 0 to 1, or nil when it sleeps.
    private(set) var wardenStrength: Double?
    var panel = Panel.none { didSet { panelChanged() } }
    /// The bar of a creative world.
    var slots: [Item] = [BlockKind.stoneBrick, .clayBrick, .amberPlanks, .silverPlanks, .glass, .lantern, .amberLog, .turf].map { .block($0) }
    /// The animal that the player rides, or nil.
    private(set) var mount: AnimalKind?
    /// The name of the breath of the dragon that the player rides.
    private(set) var breathName: String?
    private(set) var hasCatOnHead = false
    private(set) var armor = Satchel(count: Satchel.armorCount)
    /// The villager of the open trade panel.
    private(set) var trader: (id: UInt32, job: Job)?
    /// The present offers of this villager.
    private(set) var offers: [Trade] = []
    /// The pet that gets a name in a creative world.
    private(set) var petToName: UInt32?
    var selectedSlot = 0 { didSet { client.select(slot: selectedSlot) } }
    let guide = Guide()
    let map = WorldMap()

    let hosting: Hosting?
    @ObservationIgnored let client: GameClient
    @ObservationIgnored let renderer: Renderer
    @ObservationIgnored weak var view: GameView?
    @ObservationIgnored private(set) var body = PlayerBody(position: .zero)
    @ObservationIgnored var yaw: Float = 0
    @ObservationIgnored var pitch: Float = 0
    @ObservationIgnored private(set) var averageFrameTime = 0.0

    @ObservationIgnored private(set) var now = 0.0
    @ObservationIgnored let sounds = Sounds()
    /// The chair or the sofa that the player uses now.
    @ObservationIgnored private(set) var seat: BlockPosition?
    /// The block that the player digs now.
    var digTarget: BlockPosition? { digging?.position }

    @ObservationIgnored private var actions: Set<GameAction> = []
    /// The left stick of a game controller: x is to the right, y is forward.
    @ObservationIgnored var padMove = SIMD2<Float>.zero
    @ObservationIgnored private var swingStart = -1.0
    @ObservationIgnored private var bobDistance = 0.0
    @ObservationIgnored private var clouds: Float = 0
    @ObservationIgnored private var nextFlash = 0.0
    @ObservationIgnored private var flash: Float = 0
    @ObservationIgnored private var ground: [ColumnPosition: [Int16]] = [:]
    @ObservationIgnored private var viewColumns = Settings.shared.viewColumns
    @ObservationIgnored private var buttons: Set<Int> = []
    @ObservationIgnored private var nextAction = 0.0
    @ObservationIgnored private var digging: (position: BlockPosition, start: Double, time: Double, slot: Int)?
    @ObservationIgnored private var digProgress: Float = 0
    @ObservationIgnored private var nextStationCheck = 0.0
    @ObservationIgnored private var lastJump = 0.0
    @ObservationIgnored private var lastForward = -1.0
    /// The player pressed forward two times, and runs until the key is up.
    @ObservationIgnored private var isDashing = false
    @ObservationIgnored private var feet = SIMD3<Double>.zero
    @ObservationIgnored private var viewWidth = 0.0
    @ObservationIgnored private var scrollTotal = 0.0
    @ObservationIgnored private var isPlaced = false
    /// The time of the last update, and the time of the last picture.
    @ObservationIgnored private var lastFrame = 0.0
    @ObservationIgnored private var lastPicture = 0.0
    @ObservationIgnored private var backgroundLoop: Task<Void, Never>?
    @ObservationIgnored private var physicsTime = 0.0
    @ObservationIgnored private var previousPosition = SIMD3<Double>.zero
    @ObservationIgnored private var eyeDrop = 0.0
    @ObservationIgnored private var nextPose = 0.0
    @ObservationIgnored private var frameCount = 0
    @ObservationIgnored private var frameStart = 0.0
    @ObservationIgnored private var jobs: [ColumnPosition: Int] = [:]
    @ObservationIgnored private var jobNumber = 0
    @ObservationIgnored private var runningJobs = 0
    @ObservationIgnored private var lights: [ColumnPosition: ColumnLight] = [:]
    /// The wings, the climb, and the curve of each dragon.
    @ObservationIgnored private var dragonMotions: [UInt32: DragonMotion] = [:]
    @ObservationIgnored private var walks: [UInt16: (position: SIMD3<Double>, distance: Float, speed: Float)] = [:]
    @ObservationIgnored private let startTime = CACurrentMediaTime()

    private static let largestJobCount = 5

    init(link: any Link, profile: PlayerProfile, code: String, hosting: Hosting?) throws {
        self.hosting = hosting
        renderer = try Renderer()
        renderer.viewDistance = Float(viewColumns * 32)
        client = GameClient(link: link, profile: profile, code: code, viewDistance: UInt8(viewColumns))
        // macOS does not draw a hidden window, but the game must continue to read messages.
        backgroundLoop = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .milliseconds(50))
                guard let self else { return }
                let now = CACurrentMediaTime()
                if now - lastPicture > 0.25 { _ = advance(now, aspect: 16 / 9) }
            }
        }
    }

    func stop() async {
        map.save(seed: client.seed, world: client.worldName)
        backgroundLoop?.cancel()
        view?.releaseMouse()
        client.leave()
        hosting?.listener?.stop()
        await hosting?.host.stop()
    }

    // MARK: Controls

    var isControlling: Bool { panel == .none && state == .playing && faintReason == nil }

    func keyDown(_ code: UInt16) {
        if code == GameKey.escape { return panel == .none ? (panel = .pause) : closePanel() }
        if let action = Settings.shared.action(for: code) { return press(action) }
        if code == 36, panel == .none { panel = .chat }
        if let number = GameKey.numbers.firstIndex(of: code), panel == .none { selectedSlot = number }
    }

    func keyUp(_ code: UInt16) { if let action = Settings.shared.action(for: code) { release(action) } }

    func press(_ action: GameAction) {
        switch action {
        case .inventory where panel == .none: panel = isCreative ? .blocks : .satchel
        case .inventory where [.blocks, .satchel, .runes, .map, .trade].contains(panel): closePanel()
        case .map where panel == .none: panel = .map
        case .map where panel == .map: closePanel()
        case .chat where panel == .none: panel = .chat
        case .fly where panel == .none: if client.isCreative, client.horse == nil { body.isFlying.toggle() }
        case .drop where panel == .none: if !isCreative { client.dropItem(slot: selectedSlot, count: 1) }
        case .jump where panel == .none:
            if client.isCreative, client.horse == nil, now - lastJump < 0.28 { body.isFlying.toggle() }
            lastJump = now
            actions.insert(action)
        case .forward where panel == .none:
            if now - lastForward < 0.32 { isDashing = true }
            lastForward = now
            actions.insert(action)
        case .sneak where panel == .none:
            // The first press leaves the horse or the dragon. The next press puts the cat on the ground.
            if client.horse != nil { client.dismount() }
            else if client.heads[client.number] != nil, !body.isFlying { client.putDownCat() }
            actions.insert(action)
        default: if panel == .none { actions.insert(action) }
        }
    }

    func release(_ action: GameAction) {
        actions.remove(action)
        if action == .forward { isDashing = false }
    }

    func changeSlot(_ steps: Int) { selectedSlot = ((selectedSlot + steps) % slots.count + slots.count) % slots.count }

    func padReset() { padMove = .zero }

    func look(x: Double, y: Double) {
        guard isControlling else { return }
        let speed = 0.0024 * Settings.shared.lookSpeed, y = Settings.shared.isLookReversed ? -y : y
        yaw = (yaw + Float(x * speed)).remainder(dividingBy: 2 * .pi)
        pitch = min(max(pitch - Float(y * speed), -1.55), 1.55)
    }

    func buttonDown(_ button: Int) {
        guard isControlling else { return }
        buttons.insert(button)
        nextAction = 0
    }

    func buttonUp(_ button: Int) { buttons.remove(button) }

    func scroll(_ amount: Double, isExact: Bool) {
        guard isControlling else { return }
        scrollTotal += isExact ? amount / 24 : amount
        let steps = Int(scrollTotal.rounded(.towardZero))
        guard steps != 0 else { return }
        scrollTotal -= Double(steps)
        changeSlot(-steps.signum())
    }

    /// The items in the bar. A creative world has all blocks without a limit.
    var bar: [ItemStack?] {
        isCreative ? slots.map { ItemStack($0) } : Array(satchel.slots.prefix(Satchel.barCount))
    }

    func closePanel() {
        if chest != nil { client.closeChest() }
        panel = .none
    }

    func wakeUp() {
        client.wakeUp()
        view?.captureMouse()
    }

    private func panelChanged() {
        actions = []
        isDashing = false
        buttons = []
        padMove = .zero
        if panel == .none { view?.captureMouse() } else { view?.releaseMouse() }
    }

    func say(_ text: String) {
        if !text.trimmingCharacters(in: .whitespaces).isEmpty { client.say(text) }
        panel = .none
    }

    func writeName(slot: Int, _ text: String) {
        client.writeName(slot: slot, text)
        sounds.play(.make, self, volume: 0.7)
    }

    func namePet(_ text: String) {
        if let petToName { client.namePet(petToName, text) }
        closePanel()
    }

    func make(_ recipe: Recipe) {
        client.make(recipe)
        sounds.play(.make, self, volume: 0.7)
    }

    func engrave(slot: Int, rune: Rune) {
        client.engrave(slot: slot, rune: rune)
        sounds.play(.rune, self)
    }

    private var input: MoveInput {
        var input = MoveInput()
        guard isControlling else { return input }
        input.forward = min(max((actions.contains(.forward) ? 1 : 0) - (actions.contains(.back) ? 1 : 0) + padMove.y, -1), 1)
        input.side = min(max((actions.contains(.right) ? 1 : 0) - (actions.contains(.left) ? 1 : 0) + padMove.x, -1), 1)
        input.jump = actions.contains(.jump)
        input.sneak = actions.contains(.sneak) && client.horse == nil
        input.sprint = actions.contains(.run) || (isDashing && input.forward > 0)
        return input
    }

    // MARK: Frames

    var direction: SIMD3<Double> {
        SIMD3(Double(sin(yaw) * cos(pitch)), Double(sin(pitch)), Double(-cos(yaw) * cos(pitch)))
    }

    func frame(in view: MTKView) {
        let now = CACurrentMediaTime()
        let time = now - lastPicture
        lastPicture = now
        countFrame(now)
        let (camera, hit) = advance(now, aspect: Float(view.drawableSize.width / max(view.drawableSize.height, 1)))
        guard let drawable = view.currentDrawable, let commands = renderer.queue.makeCommandBuffer() else { return }
        do {
            try renderer.draw(camera: camera, daylight: daylight(camera, now, time), seconds: Float(now - startTime),
                              isUnderwater: isUnderwater(camera), shapes: figures(now, time), overlays: overlays(camera, now),
                              selected: panel == .none ? hit?.position : nil, progress: digProgress,
                              to: drawable.texture, commands: commands)
            commands.present(drawable)
            commands.commit()
        } catch {
            client.leave()
        }
    }

    /// Reads messages, moves the player, and starts mesh jobs. This function does not draw.
    private func advance(_ now: Double, aspect: Float) -> (Camera, BlockHit?) {
        let time = lastFrame == 0 ? 0 : min(now - lastFrame, 0.25)
        lastFrame = now
        self.now = now
        client.update(time: now)
        if state != client.state { state = client.state }
        if let seed = client.seed { map.load(seed: seed, world: client.worldName) }
        if let place = client.newPlace {
            client.newPlace = nil
            seat = nil
            let move = place.position - body.position
            if isPlaced, (move * move).sum() > 200 * 200 {
                // The new area is not in memory yet, so the loading panel shows again.
                readyPart = 0
                sounds.play(.well, self)
            }
            body.place(at: place.position)
            body.isFlying = place.isFlying
            if !isPlaced { (yaw, pitch) = (place.yaw, place.pitch) }
            isPlaced = true
            previousPosition = place.position
        }
        if viewColumns != Settings.shared.viewColumns {
            viewColumns = Settings.shared.viewColumns
            renderer.viewDistance = Float(viewColumns * 32)
            client.setViewDistance(UInt8(viewColumns))
        }
        let newMount = mountKind(of: client.number)
        body.speedFactor = (isActive(.swift) ? 1.4 : 1) * (newMount == .horse ? 1.9 : 1)
        body.jumpFactor = (isActive(.leap) ? 1.35 : 1) * (newMount == .horse ? 1.3 : 1)
        body.extraHeight = seatHeight(of: client.number)
        body.flightLook = newMount == .dragon ? direction : nil
        body.fallLimit = client.hasSoftFall ? 5 : nil
        if newMount == .horse { body.isFlying = false }
        if mount != newMount {
            // A player who leaves a dragon in the air falls, but the dragon follows.
            if mount == .dragon, !client.isCreative { body.isFlying = false }
            mount = newMount
        }
        client.hold(isCreative ? bar[selectedSlot]?.item : nil)
        moveBody(time)
        updateMeshes()

        let blend = physicsTime * 60
        feet = previousPosition + (body.position - previousPosition) * blend
        eyeDrop *= exp(-time * 14)
        let sneak = seat != nil ? Explorer.sittingDrop : input.sneak && !body.isFlying ? 0.18 : 0
        // The view becomes a small amount wider when the player runs.
        let runs = input.sprint && input.forward > 0 && state == .playing
        viewWidth += ((runs ? 1 : 0) - viewWidth) * min(time * 8, 1)
        let camera = Camera(position: feet + [0, PlayerBody.eyeHeight + body.extraHeight - sneak - eyeDrop, 0], yaw: yaw, pitch: pitch,
                            fieldOfView: Float(70 + viewWidth * 7) * .pi / 180)
        let hit = state == .playing ? client.firstBlock(from: camera.position, direction: direction, reach: 6) : nil
        act(on: hit, now)
        updateScreen(camera, now, aspect: aspect)
        updateWeather(camera, now, time)
        guide.update(self, time)
        return (camera, hit)
    }

    func savePicture(to url: URL) throws {
        let camera = Camera(position: body.eye, yaw: yaw, pitch: pitch)
        try renderer.saveSnapshot(camera: camera, daylight: daylight(camera, lastFrame, 0),
                                  shapes: figures(lastFrame, 0), overlays: overlays(camera, lastFrame), width: 1280, height: 720, to: url)
    }

    // MARK: Weather and light

    private func isActive(_ effect: Effect) -> Bool { client.effects[effect].map { $0 > now } ?? false }

    private func daylight(_ camera: Camera, _ now: Double, _ time: Double) -> Daylight {
        var light = Daylight(time: client.timeOfDay)
        light.isUnderglow = Underglow.contains(camera.position.x)
        light.clouds = clouds
        light.hasGlimmer = client.isLightBack
        light.nightSight = isActive(.night) ? 1 : 0
        light.flash = flash
        return light
    }

    private func updateWeather(_ camera: Camera, _ now: Double, _ time: Double) {
        let isReef = Underglow.contains(camera.position.x)
        let target: Float = client.weather == .clear ? 0 : client.weather == .rain ? 0.85 : 1
        clouds += min(max(target - clouds, -Float(time) / 6), Float(time) / 6)
        flash = max(flash - Float(time) * 3, 0)
        if client.weather == .storm, !isReef, now >= nextFlash {
            if nextFlash > 0 {
                flash = 1
                sounds.thunder(at: now)
            }
            nextFlash = now + .random(in: 7...22)
        }
        var rain = isReef ? 0 : max(clouds - 0.4, 0) / 0.6
        let x = Int32(camera.position.x.rounded(.down)), z = Int32(camera.position.z.rounded(.down))
        // The rain is not loud below a roof.
        if let height = groundHeight(x, z)?.height, Double(height) > camera.position.y { rain *= 0.3 }
        sounds.update(self, rain: rain)
    }

    /// The height of the highest solid block. A negative number in the list shows a cold area.
    private func groundHeight(_ x: Int32, _ z: Int32) -> (height: Int, isCold: Bool)? {
        let place = ColumnPosition(x: x >> 5, z: z >> 5)
        guard let value = ground[place]?[Int(x & 31) + Int(z & 31) * 32] else { return nil }
        return (Int(abs(value)), value < 0)
    }

    /// The hand of the player, the item in it, and the rain.
    private func overlays(_ camera: Camera, _ now: Double) -> [Shape] {
        var shapes: [Shape] = []
        if clouds > 0.4, !Underglow.contains(camera.position.x) {
            shapes = Rain.shapes(camera: camera, seconds: Float(now - startTime), count: Int((clouds - 0.4) * 800), ground: groundHeight)
        }
        guard faintReason == nil, panel == .none || panel == .chat else { return shapes }
        let swing = Float(min(max((now - swingStart) / 0.26, 0), 1)), walk = Float(bobDistance * 3)
        if let cat = client.heads[client.number], let state = client.entities[cat]?.state {
            shapes += HeldItem.paws(AnimalFigures.pawColor(AnimalLook(state.detail).breed), camera: camera, seconds: Float(now - startTime), light: light(at: camera.position))
        }
        return shapes + HeldItem.firstPerson(bar[selectedSlot]?.item, color: client.color, camera: camera, swing: swing,
                                             bob: [sin(walk) * 0.012, -abs(cos(walk)) * 0.012], light: light(at: camera.position))
    }

    /// The animal that this player rides.
    private func mountKind(of number: UInt16) -> AnimalKind? {
        client.riders[number].flatMap { client.entities[$0]?.state.kind }.flatMap { Self.animals[$0] }
    }

    /// The height of the seat, or zero for a player who walks.
    private func seatHeight(of number: UInt16) -> Double {
        guard let state = client.riders[number].flatMap({ client.entities[$0]?.state }), let kind = Self.animals[state.kind] else { return 0 }
        return AnimalFigures.seatHeight(of: kind, breed: AnimalLook(state.detail).breed)
    }

    private func isUnderwater(_ camera: Camera) -> Bool {
        let p = camera.position
        return client.block(x: Int32(p.x.rounded(.down)), y: Int32((p.y + 0.1).rounded(.down)),
                            z: Int32(p.z.rounded(.down)))?.definition.shape == .fluid
    }

    private func countFrame(_ now: Double) {
        frameCount += 1
        if now - frameStart >= 1 {
            framesPerSecond = Int((Double(frameCount) / (now - frameStart)).rounded())
            averageFrameTime = (now - frameStart) / Double(frameCount)
            frameCount = 0
            frameStart = now
            if let hosting {
                Task {
                    let problem = await hosting.host.saveProblem
                    if problem != saveProblem { saveProblem = problem }
                }
            }
        }
    }

    private func moveBody(_ time: Double) {
        guard state == .playing else { return }
        checkSeat()
        physicsTime += time
        while physicsTime >= 1.0 / 60 {
            physicsTime -= 1.0 / 60
            previousPosition = body.position
            let wasOnGround = body.isOnGround
            body.step(input, yaw: yaw, world: client, time: 1.0 / 60)
            if body.isOnGround { bobDistance += (body.velocity.x * body.velocity.x + body.velocity.z * body.velocity.z).squareRoot() / 60 }
            // A step up moves the eyes slowly, so the view does not jump.
            let rise = body.position.y - previousPosition.y
            if abs(rise) > 0.1, wasOnGround, body.isOnGround {
                eyeDrop += rise
                previousPosition.y = body.position.y
            }
        }
        if lastFrame >= nextPose {
            nextPose = lastFrame + 0.05
            client.move(to: PlayerPose(position: body.position, yaw: yaw, pitch: pitch, isSneaking: input.sneak,
                                       isFlying: body.isFlying, isOnGround: body.isOnGround,
                                       isRunning: input.sprint && input.forward > 0, isSitting: seat != nil))
        }
    }

    /// Puts the player on a chair or a sofa.
    private func sit(at place: BlockPosition, _ block: Block) {
        guard client.horse == nil, let (position, angle) = Furniture.seat(on: block, at: place) else { return }
        let above = client.block(x: place.x, y: place.y + 1, z: place.z)
        // A seat has space for one player.
        let isTaken = client.players.values.contains { player in
            let pose = player.pose(at: now), offset = pose.position - position
            return pose.isSitting && (offset * offset).sum() < 0.3
        }
        guard above?.definition.isSolid == false, !isTaken else { return }
        actions = []
        body.place(at: position)
        body.isFlying = false
        (previousPosition, yaw, pitch) = (position, angle, 0)
        seat = place
        sounds.play(.make, self, volume: 0.25)
    }

    /// The player stands up with each movement key, and when somebody removes the seat.
    private func checkSeat() {
        guard let place = seat else { return }
        let move = input, isThere = client.block(x: place.x, y: place.y, z: place.z)?.kind.isSeat == true
        if move.forward != 0 || move.side != 0 || move.jump || move.sneak || body.isFlying || client.horse != nil || !isThere || !isNear(SIMD3(Double(place.x) + 0.5, Double(place.y) + 0.5, Double(place.z) + 0.5), 1) {
            seat = nil
        }
    }

    private func act(on hit: BlockHit?, _ now: Double) {
        guard isControlling, buttons.contains(0) else {
            digging = nil
            digProgress = 0
            if isControlling, !buttons.isEmpty, now >= nextAction {
                nextAction = now + 0.22
                if buttons.contains(1) { useOrPlace(hit) }
                else if let hit { pick(client.block(x: hit.position.x, y: hit.position.y, z: hit.position.z)?.kind) }
            }
            return
        }
        if client.ridesDragon {
            // The left button uses the breath of the dragon.
            digging = nil
            digProgress = 0
            guard now >= nextAction else { return }
            nextAction = now + 0.9
            return client.breathe()
        }
        if let creature = creature(Self.living, before: hit?.distance ?? 4.5, now) {
            digging = nil
            digProgress = 0
            if now >= nextAction {
                if let state = client.entities[creature]?.state, Self.animals[state.kind] != nil, AnimalLook(state.detail).isTame {
                    // One click is one command to a tame animal. A stick changes its look.
                    nextAction = now + 0.4
                    buttons = []
                    swing(isAttack: false)
                    guard bar[selectedSlot]?.item == .thing(.stick) else { return client.attack(creature) }
                    client.changeBreed(creature)
                    return sounds.play(.rune, self, volume: 0.35)
                }
                nextAction = now + 0.36
                swing(isAttack: true)
                client.attack(creature)
            }
            return
        }
        if let other = player(before: hit?.distance ?? 4, now) {
            digging = nil
            digProgress = 0
            if now >= nextAction {
                nextAction = now + 0.45
                swing(isAttack: true)
                client.hitPlayer(other)
            }
            return
        }
        guard let hit, let kind = client.block(x: hit.position.x, y: hit.position.y, z: hit.position.z)?.kind,
              let time = client.digTime(for: kind) else {
            digging = nil
            digProgress = 0
            if now - swingStart > 0.4 { swing(isAttack: hit == nil) }
            return
        }
        guard now >= nextAction else { return }
        if now - swingStart > 0.26 { swing(isAttack: false) }
        if digging?.position != hit.position || digging?.slot != selectedSlot {
            digging = (hit.position, now, Double(time), selectedSlot)
            client.startBreak(at: hit.position)
        }
        guard let digging else { return }
        digProgress = time > 0 ? Float(min((now - digging.start) / digging.time, 1)) : 0
        if now - digging.start >= digging.time {
            client.breakBlock(at: hit.position)
            self.digging = nil
            digProgress = 0
            nextAction = now + (isCreative ? 0.22 : 0.08)
        }
    }

    private func swing(isAttack: Bool) {
        swingStart = now
        if isAttack { sounds.play(.swing, self, volume: 0.6) }
    }

    /// The nearest player on the line of the view.
    private func player(before limit: Double, _ now: Double) -> UInt16? {
        client.players.compactMap { number, player -> (UInt16, Double)? in
            let offset = player.pose(at: now).position + [0, 0.8, 0] - body.eye, along = (offset * direction).sum()
            let side = offset - direction * along
            return along > 0 && along < min(limit, 4) && (side * side).sum() < 0.5 ? (number, along) : nil
        }.min { $0.1 < $1.1 }?.0
    }

    /// The nearest creature on the line of the view.
    private func creature(_ kinds: Set<EntityKind>, before limit: Double, _ now: Double) -> UInt32? {
        let eye = body.eye, line = direction
        var best: (id: UInt32, distance: Double)?
        let hidden = Set(client.heads.values)
        for (id, entity) in client.entities where kinds.contains(entity.state.kind) && id != client.horse && !hidden.contains(id) {
            let isLarge = entity.state.kind == .tideWarden || entity.state.kind == .dragon, reach = isLarge ? 6.5 : 4.5
            let (width, low, high) = Self.size(of: entity.state.kind)
            let pose = entity.pose(at: now), front = SIMD3(sin(Double(pose.yaw)), 0, -cos(Double(pose.yaw)))
            // The body of a dragon is long and narrow, so the line can hit its front, its middle, or its back.
            let isDragon = pose.kind == .dragon, look = AnimalLook(pose.detail)
            let scale = isDragon ? AnimalKind.dragonScale(breed: look.breed) * (look.isYoung ? 0.55 : 1) : 1
            for place in isDragon ? [0, 1.5, -1.4] : [0.0] {
                var offset = pose.position + front * (place * scale) - eye
                // The line can hit a tall animal at each height of its body.
                offset.y += min(max(-offset.y, low * scale), high * scale)
                let along = (offset * line).sum()
                guard along > 0, along < min(limit + (isLarge ? 1.7 * max(scale, 1) : 0.5), reach), along < best?.distance ?? .infinity else { continue }
                let side = offset - line * along
                if (side * side).sum() < width * width * scale * scale { best = (id, along) }
            }
        }
        return best?.id
    }

    /// The width of the body, and the lowest and the highest place that a hit can touch.
    private static func size(of kind: EntityKind) -> (width: Double, low: Double, high: Double) {
        switch kind {
        case .tideWarden: (1.7, 0.6, 3.6)
        case .umbrox: (1.0, 0.6, 2.4)
        case .dragon: (0.85, 0.8, 2.9)
        case .thornback: (0.8, 0.5, 0.9)
        case .villager: (0.45, 0.4, 1.6)
        case .cat: (0.45, 0.25, 0.35)
        default: (0.65, 0.65, 0.65)
        }
    }

    func isNear(_ place: SIMD3<Double>, _ distance: Double) -> Bool {
        let offset = place - body.position
        return (offset * offset).sum() < distance * distance
    }

    private func useOrPlace(_ hit: BlockHit?) {
        let held = bar[selectedSlot]
        let isSneaking = actions.contains(.sneak)
        if let animal = creature(Set(Self.animals.keys), before: hit?.distance ?? 4.5, lastFrame), let kind = client.entities[animal]?.state.kind {
            if kind == .villager, let job = client.entities[animal].flatMap({ Job(rawValue: AnimalLook($0.state.detail).breed) }) {
                buttons = []
                trader = (animal, job)
                offers = []
                client.askOffers(of: animal)
                sounds.play(.hello, self, volume: 0.7)
                return panel = .trade
            }
            if isCreative, held?.item == .thing(.nameTag), AnimalLook(client.entities[animal]!.state.detail).isTame {
                buttons = []
                petToName = animal
                return panel = .petName
            }
            if Self.animals[kind]?.canBeTame == true || client.leads[animal] != nil || held?.item == .thing(.leash) {
                // One click is one touch, because a tame animal stays or follows after each touch.
                buttons = []
                nextAction = lastFrame + 0.4
                return client.touch(animal)
            }
            if held != nil { return client.touch(animal) }
        }
        if held?.item == .thing(.fishingRod) {
            nextAction = lastFrame + 0.5
            buttons = []
            let water = client.firstBlock(from: body.eye, direction: direction, reach: 11, stopsAtWater: true)
            // The host uses the position only when the line is not in the water.
            return client.fish(at: water?.position ?? BlockPosition(x: 0, y: -1, z: 0))
        }
        if let hit, let kind = client.block(x: hit.position.x, y: hit.position.y, z: hit.position.z)?.kind {
            if kind == .chest, !isSneaking {
                client.openChest(at: hit.position)
                buttons = []
                return panel = .satchel
            }
            if kind.isFence, !isSneaking, client.leadsAnimal || client.leads.values.contains(where: { $0.player == 0 && $0.fence == hit.position }) {
                // The fence takes the leash, or it gives the leash back.
                buttons = []
                sounds.play(.make, self, volume: 0.4)
                return client.use(hit.position)
            }
            if kind == .dimLantern || kind == .hangingApple || (kind == .beeHive && !isSneaking) { return client.use(hit.position) }
            if [.runeTable, .kettle, .workbench, .kiln].contains(kind), !isSneaking, !isCreative {
                buttons = []
                return panel = kind == .runeTable ? .runes : .satchel
            }
            if [.dryWell, .glowWell, .tideBell].contains(kind), !isSneaking {
                buttons = []
                return client.use(hit.position)
            }
            if kind == .bedroll || [.amberDoor, .silverDoor, .needleDoor, .sparkSwitch, .timer].contains(kind), !isSneaking {
                buttons = []
                return client.use(hit.position)
            }
            if Furniture.hasLooks(kind), held?.item == .thing(.stick) {
                buttons = []
                sounds.play(.rune, self, volume: 0.25)
                return client.use(hit.position)
            }
            if kind.usualKind == .fireplace, !isSneaking {
                buttons = []
                return client.use(hit.position)
            }
            if kind.isSeat, !isSneaking, let block = client.block(x: hit.position.x, y: hit.position.y, z: hit.position.z) {
                buttons = []
                return sit(at: hit.position, block)
            }
            let isSeed = Farming.crop(from: held?.item) != nil && kind == .tilledSoil
            let isDigTool = held?.item.tool?.kind == .shovel && kind.canBeTilled
            let isBerry = held?.item == .thing(.berries) && vitals.energy >= Vitals.limit
            if isSeed || isDigTool || isBerry { return client.use(hit.position) }
            if let block = held?.item.block {
                guard let (new, place) = Placement.find(block, hit: hit, look: direction, in: client) else { return }
                if BlockDefinition.of(block).shape == .plant {
                    guard let ground = client.block(x: place.x, y: place.y - 1, z: place.z)?.kind, Farming.canStand(block, on: ground) else { return }
                }
                guard !body.overlaps(new, at: place) else { return }
                swing(isAttack: false)
                return client.placeBlock(new, at: place)
            }
        }
        if held?.item.armor != nil, !isCreative {
            buttons = []
            sounds.play(.make, self, volume: 0.5)
            return client.eat()
        }
        if let item = held?.item, item.isForMouth {
            nextAction = lastFrame + 0.6
            if item.food == nil || vitals.energy < Vitals.limit || item.effect != nil {
                sounds.play(item.food == nil ? .drink : .eat, self)
                swing(isAttack: false)
            }
            client.eat()
        }
    }

    /// Puts a block in the bar, or selects it if it is already there.
    func pick(_ kind: BlockKind?) {
        guard let kind = kind?.usualKind, kind != .air else { return }
        guard isCreative else {
            if let slot = bar.firstIndex(where: { $0?.item == .block(kind) }) { selectedSlot = slot }
            return
        }
        choose(.block(kind))
    }

    /// Puts an item in the bar of a creative world.
    func choose(_ item: Item) {
        if let slot = slots.firstIndex(of: item) { selectedSlot = slot } else { slots[selectedSlot] = item }
    }

    static let animals: [EntityKind: AnimalKind] = [
        .woolback: .woolback, .puddleHen: .puddleHen, .shellTortoise: .shellTortoise, .sheep: .sheep, .cow: .cow, .pig: .pig,
        .bird: .bird, .horse: .horse, .wolf: .wolf, .cat: .cat, .dragon: .dragon, .villager: .villager,
    ]

    /// Everything that a player can hit, except for other players.
    private static let living: Set<EntityKind> = Set(animals.keys).union([.gloomcap, .rattlekin, .duskwing, .tideling, .tideWarden])
        .union(nightMonsters.keys)
    private static let nightMonsters: [EntityKind: NightFigures.EntityKindNumber] = [
        .murkstalker: .murkstalker, .gloombell: .gloombell, .thornback: .thornback, .umbrox: .umbrox,
    ]

    /// The animal or the creature in front of the player.
    struct Target: Equatable {
        let name: String
        let detail: String?
        /// Nil for a villager, because nobody can hurt a villager.
        let health: Double?
    }

    private(set) var target: Target?

    private func findTarget(_ now: Double) -> Target? {
        guard isControlling else { return nil }
        let limit = client.firstBlock(from: body.eye, direction: direction, reach: 4.5)?.distance ?? 4.5
        guard let id = creature(Self.living, before: limit, now), let state = client.entities[id]?.state, state.kind != .tideWarden else { return nil }
        let condition = Condition(state.condition), health = Double(condition.health)
        guard let kind = Self.animals[state.kind] else {
            return Target(name: "\(state.kind)".prefix(1).uppercased() + "\(state.kind)".dropFirst(), detail: nil, health: health)
        }
        if kind == .villager { return Target(name: Job(rawValue: AnimalLook(state.detail).breed)?.name ?? "Villager", detail: "Right-click to trade.", health: nil) }
        let look = AnimalLook(state.detail), type = kind == .dragon ? "\(AnimalKind.dragonName(breed: look.breed)) dragon" : kind.word
        let word = look.isYoung ? "young \(type)" : type
        let name = word.prefix(1).uppercased() + word.dropFirst()
        guard look.isTame else {
            let growls = AnimalCoat(state.coat).isGrowling
            return Target(name: name, detail: growls ? "It growls. Put your blade away!" : nil, health: health)
        }
        let petName = client.petNames[id]
        if look.isFallen { return Target(name: petName ?? "Tame \(word)", detail: "It has no health. Feed it honeycomb.", health: 0) }
        guard kind.isFighter, let power = condition.power else { return Target(name: petName ?? "Tame \(word)", detail: look.isSitting ? "It stays here." : "It follows its owner.", health: health) }
        let powerName = kind == .dragon ? power.breathName : power.name
        return Target(name: petName.map { "\($0), \(condition.character.name.lowercased()) \(word)" } ?? "\(condition.character.name) \(word)", detail: "\(powerName). \(look.isSitting ? "It stays here." : condition.character.about)", health: health)
    }

    // MARK: World pictures

    private func updateMeshes() {
        for position in client.takeRemovedColumns() {
            renderer.removeMesh(at: position)
            lights[position] = nil
            jobs[position] = nil
            ground[position] = nil
        }
        let center = ColumnPosition(x: Int32((body.position.x / 32).rounded(.down)), z: Int32((body.position.z / 32).rounded(.down)))
        guard runningJobs < Self.largestJobCount else { return }
        for position in client.takeChangedColumns(limit: Self.largestJobCount - runningJobs, near: center) {
            guard let columns = client.neighbors(of: position) else { continue }
            jobNumber += 1
            runningJobs += 1
            let number = jobNumber
            jobs[position] = number
            Task.detached(priority: .userInitiated) { [weak self] in
                let region = LitRegion(columns: columns)
                let mesh = Mesher.build(region), light = ColumnLight(region), view = ColumnView(columns[4])
                await self?.finishJob(position, number, mesh, light, view)
            }
        }
    }

    private func finishJob(_ position: ColumnPosition, _ number: Int, _ mesh: ColumnMesh, _ light: ColumnLight, _ view: ColumnView) {
        runningJobs -= 1
        // A newer job for the same column can finish first.
        guard jobs[position] == number else { return }
        renderer.setMesh(mesh, at: position)
        lights[position] = light
        ground[position] = view.heights
        map.add(view, at: position)
        guard readyPart < 1 else { return }
        let x = Int32((body.position.x / 32).rounded(.down)), z = Int32((body.position.z / 32).rounded(.down))
        readyPart = min(Double(lights.keys.count { abs($0.x - x) <= 3 && abs($0.z - z) <= 3 }) / 40, 1)
    }

    private func light(at p: SIMD3<Double>) -> SIMD4<Float> {
        let block = BlockPosition(x: Int32(p.x.rounded(.down)), y: Int32(p.y.rounded(.down)), z: Int32(p.z.rounded(.down)))
        return lights[block.column]?.value(x: block.localX, y: Int(block.y), z: block.localZ) ?? SIMD4(1, 0, 0, 0)
    }

    private func figures(_ now: Double, _ time: Double) -> [Shape] {
        var shapes: [Shape] = []
        for (number, player) in client.players {
            let pose = player.pose(at: now)
            var walk = walks[number] ?? (pose.position, 0, 0)
            let move = pose.position - walk.position
            let distance = Float((move.x * move.x + move.z * move.z).squareRoot())
            if distance < 4 { walk.distance += distance }
            if time > 0 { walk.speed += (min(distance / Float(time), 8) - walk.speed) * Float(min(time * 10, 1)) }
            walk.position = pose.position
            walks[number] = walk
            let rides = client.riders[number] != nil, seat = seatHeight(of: number)
            shapes += Explorer.shapes(
                position: pose.position + [0, seat, 0], yaw: pose.yaw, pitch: pose.pitch, color: Int(player.color), walk: walk.distance,
                speed: walk.speed, isSneaking: pose.isSneaking && !rides, isRiding: rides, isSitting: pose.isSitting && !rides, seconds: Float(now - startTime), held: client.held[number],
                worn: client.worn[number] ?? [], light: light(at: pose.position + [0, 0.9, 0]))
            if let cat = client.heads[number], let state = client.entities[cat]?.state {
                var look = AnimalLook(state.detail)
                (look.isSitting, look.isFlying) = (true, false)
                let top = seat + (rides ? 1.58 : pose.isSitting ? 1.58 - Explorer.sittingDrop : pose.isSneaking ? 1.42 : 1.58)
                shapes += AnimalFigures.shapes(.cat, look: look, coat: AnimalCoat(state.coat), position: pose.position + [0, top, 0], yaw: pose.yaw,
                                               seconds: Float(now - startTime), speed: 0, light: light(at: pose.position + [0, 1.5, 0]))
            }
        }
        let seconds = Float(now - startTime), riders = Dictionary(client.riders.map { ($1, $0) }, uniquingKeysWith: { first, _ in first })
        let hidden = Set(client.heads.values)
        for (id, entity) in client.entities where !hidden.contains(id) {
            let pose = entity.pose(at: now)
            // The feet can be in a block without light, so the light above also counts.
            let light = simd_max(light(at: pose.position + [0, 0.5, 0]), light(at: pose.position + [0, 1.4, 0]))
            // The number changes the start time, so creatures of one group do not move together.
            let phase = seconds + Float(id % 17) * 0.37, isHurt = pose.detail & 1 != 0
            switch pose.kind {
            case .drop:
                if let item = Item(rawValue: pose.detail) {
                    shapes += CreatureFigures.drop(item, position: pose.position, seconds: phase, light: light)
                }
            case .gloomcap:
                shapes += CreatureFigures.gloomcap(position: pose.position, yaw: pose.yaw, seconds: phase, isHurt: isHurt, light: light)
            case .rattlekin:
                shapes += CreatureFigures.rattlekin(position: pose.position, yaw: pose.yaw, seconds: phase, isHurt: isHurt, light: light)
            case .duskwing:
                shapes += CreatureFigures.duskwing(position: pose.position, yaw: pose.yaw, seconds: phase, isHurt: isHurt, light: light)
            case .woolback, .puddleHen, .shellTortoise, .sheep, .cow, .pig, .bird, .horse, .wolf, .cat, .dragon, .villager:
                guard let kind = Self.animals[pose.kind] else { continue }
                // A horse or a dragon is always exactly below its rider.
                var (place, yaw, speed) = (pose.position, pose.yaw, entity.speed), look = AnimalLook(pose.detail)
                if let rider = riders[id] {
                    if rider == client.number {
                        (place, yaw) = (feet, self.yaw)
                        speed = Float((body.velocity.x * body.velocity.x + body.velocity.z * body.velocity.z).squareRoot())
                        if kind == .dragon { look.isFlying = !body.isOnGround }
                    } else if let player = client.players[rider] {
                        let pose = player.pose(at: now)
                        (place, yaw, speed) = (pose.position, pose.yaw, walks[rider]?.speed ?? 0)
                    }
                }
                var motion: DragonMotion?
                if kind == .dragon {
                    var new = dragonMotions[id] ?? DragonMotion()
                    new.update(position: place, yaw: yaw, isFlying: look.isFlying, isRidden: riders[id] != nil, view: riders[id] == client.number ? pitch : nil,
                               pace: Float(1 / AnimalKind.dragonScale(breed: look.breed).squareRoot()), now: now)
                    (dragonMotions[id], motion, yaw) = (new, new, new.yaw)
                }
                shapes += AnimalFigures.shapes(kind, look: look, coat: AnimalCoat(pose.coat), condition: Condition(pose.condition), position: place, yaw: yaw, seconds: phase, speed: speed,
                                               motion: motion, isRidden: riders[id] != nil, light: light)
            case .fishingFloat:
                shapes += AnimalFigures.fishingFloat(position: pose.position, seconds: seconds, hasFish: isHurt, light: light)
            case .tideling:
                shapes += ReefFigures.tideling(position: pose.position, yaw: pose.yaw, seconds: phase, isHurt: isHurt, light: light)
            case .tideWarden:
                shapes += ReefFigures.warden(position: pose.position, yaw: pose.yaw, seconds: seconds, speed: entity.speed,
                                             action: Int(pose.detail >> 1 & 3), isHurt: isHurt, light: self.light(at: pose.position + [0, 2.5, 0]))
            case .tideRock: shapes += ReefFigures.rock(position: pose.position, seconds: phase, light: light)
            case .spore: shapes += CreatureFigures.spore(position: pose.position, seconds: phase, light: light)
            case .lightBall: shapes += NightFigures.lightBall(position: pose.position, seconds: phase, light: light)
            case .breath:
                if let power = WolfPower(rawValue: UInt8(clamping: pose.detail)) {
                    shapes += NightFigures.breath(power, position: pose.position, yaw: pose.yaw, seconds: phase, light: light)
                }
            case .murkstalker, .gloombell, .thornback, .umbrox:
                guard let kind = Self.nightMonsters[pose.kind] else { continue }
                shapes += NightFigures.shapes(kind, position: pose.position, yaw: pose.yaw, seconds: phase, speed: entity.speed, isHurt: isHurt,
                                              isCharging: pose.detail & 2 != 0, light: light)
                shapes += ConditionFigures.effects(Condition(pose.condition), position: pose.position, height: NightFigures.height(of: kind), seconds: phase, light: light)
            }
            if [.gloomcap, .rattlekin, .duskwing, .tideling].contains(pose.kind) {
                shapes += ConditionFigures.effects(Condition(pose.condition), position: pose.position, height: pose.kind == .gloomcap ? 1.3 : 0.9, seconds: phase, light: light)
            }
        }
        if dragonMotions.count > 64 { dragonMotions = dragonMotions.filter { client.entities[$0.key] != nil } }
        for (id, lead) in client.leads where !hidden.contains(id) {
            guard let entity = client.entities[id], let kind = Self.animals[entity.state.kind] else { continue }
            let pose = entity.pose(at: now), look = AnimalLook(pose.detail)
            let neck = pose.position + [0, AnimalFigures.neckHeight(of: kind, breed: look.breed, isYoung: look.isYoung), 0]
            let start: SIMD3<Double>
            if lead.player == 0 {
                start = SIMD3(Double(lead.fence.x) + 0.5, Double(lead.fence.y) + 0.8, Double(lead.fence.z) + 0.5)
            } else if lead.player == client.number {
                // The hand of this player is below the view, on the right side.
                start = feet + [cos(Double(yaw)) * 0.35 + sin(Double(yaw)) * 0.3, 0.95, sin(Double(yaw)) * 0.35 - cos(Double(yaw)) * 0.3]
            } else if let holder = client.players[lead.player]?.pose(at: now) {
                start = holder.position + [cos(Double(holder.yaw)) * 0.35, 0.85, sin(Double(holder.yaw)) * 0.35]
            } else { continue }
            shapes += AnimalFigures.leash(from: start, to: neck, light: light(at: neck + [0, 0.4, 0]))
        }
        return shapes
    }

    private func updateScreen(_ camera: Camera, _ now: Double, aspect: Float) {
        var newTags = client.players.compactMap { number, player -> NameTag? in
            let head = player.pose(at: now).position + [0, 1.95 + seatHeight(of: number) + (client.heads[number] == nil ? 0 : 0.55), 0]
            let offset = head - camera.position
            guard (offset * offset).sum() < 96 * 96, let place = camera.screenPoint(head, aspect: aspect) else { return nil }
            return NameTag(id: UInt32(number), name: player.name, color: Int(player.color),
                           place: CGPoint(x: Double(place.x), y: Double(place.y)))
        }.sorted { $0.id < $1.id }
        let onHeads = Set(client.heads.values)
        for (id, name) in client.petNames.sorted(by: { $0.key < $1.key }) where client.horse != id && !onHeads.contains(id) {
            guard let entity = client.entities[id], let kind = Self.animals[entity.state.kind] else { continue }
            let look = AnimalLook(entity.state.detail), height = Double(AnimalFigures.height(of: kind, breed: look.breed)) * (look.isYoung ? 0.6 : 1) + 0.3
            let head = entity.pose(at: now).position + [0, height, 0], offset = head - camera.position
            guard (offset * offset).sum() < 32 * 32, let place = camera.screenPoint(head, aspect: aspect) else { continue }
            // The numbers of the players are small, so these numbers are always different.
            newTags.append(NameTag(id: id &+ 100_000, name: name, color: Int(look.ownerColor), place: CGPoint(x: Double(place.x), y: Double(place.y)), isPet: true))
        }
        if newTags != tags { tags = newTags }
        let newTarget = findTarget(now)
        if newTarget != target { target = newTarget }
        if isCreative != client.isCreative { isCreative = client.isCreative }
        if satchel != client.satchel { satchel = client.satchel }
        if armor != client.armor { armor = client.armor }
        let hasCat = client.heads[client.number] != nil
        if hasCat != hasCatOnHead { hasCatOnHead = hasCat }
        let breath = mount == .dragon ? client.horse.flatMap { client.entities[$0] }.flatMap { Condition($0.state.condition).power?.breathName } : nil
        if breath != breathName { breathName = breath }
        if panel == .trade, let trader {
            if let new = client.offers, new.villager == trader.id, new.list != offers { offers = new.list }
            // The panel closes when the villager is too far away.
            if let state = client.entities[trader.id]?.state, isNear(state.position, 6.5) {} else { closePanel() }
        }
        if vitals != client.vitals { vitals = client.vitals }
        if glimmer != client.glimmer { glimmer = client.glimmer }
        let newEffects = client.effects.compactMapValues { $0 > now ? Int(($0 - now).rounded(.up)) : nil }
        if newEffects != effects { effects = newEffects }
        let strength = client.entities.values.first { $0.state.kind == .tideWarden }.map { Double($0.state.detail >> 8) / 200 }
        if strength != wardenStrength { wardenStrength = strength }
        if panel == .map { map.update(self) }
        if chest != client.chest?.satchel {
            chest = client.chest?.satchel
        }
        if faintReason != client.faintReason {
            faintReason = client.faintReason
            if faintReason != nil {
                panel = .none
                view?.releaseMouse()
            }
        }
        if panel == .satchel || panel == .runes, now >= nextStationCheck {
            nextStationCheck = now + 0.3
            let near = client.stations(near: body.position)
            if near != stations { stations = near }
        }
        let lines = client.chat.suffix(panel == .chat ? 12 : 6).filter { panel == .chat || now - $0.time < 9 }
        if lines != chat { chat = lines }
    }
}
