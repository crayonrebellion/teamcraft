import AppKit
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
        let id: UInt16
        let name: String
        let color: Int
        let place: CGPoint
    }

    enum Panel { case none, pause, blocks, satchel, chat }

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
    var panel = Panel.none { didSet { panelChanged() } }
    var slots: [BlockKind] = [.stoneBrick, .clayBrick, .amberPlanks, .silverPlanks, .glass, .lantern, .amberLog, .turf]
    var selectedSlot = 0 { didSet { client.select(slot: selectedSlot) } }

    let hosting: Hosting?
    @ObservationIgnored let client: GameClient
    @ObservationIgnored let renderer: Renderer
    @ObservationIgnored weak var view: GameView?
    @ObservationIgnored private(set) var body = PlayerBody(position: .zero)
    @ObservationIgnored var yaw: Float = 0
    @ObservationIgnored var pitch: Float = 0
    @ObservationIgnored private(set) var averageFrameTime = 0.0

    @ObservationIgnored private var keys: Set<UInt16> = []
    @ObservationIgnored private var isShiftDown = false
    @ObservationIgnored private var isControlDown = false
    @ObservationIgnored private var buttons: Set<Int> = []
    @ObservationIgnored private var nextAction = 0.0
    @ObservationIgnored private var digging: (position: BlockPosition, start: Double, time: Double, slot: Int)?
    @ObservationIgnored private var digProgress: Float = 0
    @ObservationIgnored private var nextStationCheck = 0.0
    @ObservationIgnored private var lastJump = 0.0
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
    @ObservationIgnored private var walks: [UInt16: (position: SIMD3<Double>, distance: Float, speed: Float)] = [:]
    @ObservationIgnored private let startTime = CACurrentMediaTime()

    private static let viewColumns = 6
    private static let largestJobCount = 5

    init(link: any Link, profile: PlayerProfile, code: String, hosting: Hosting?) throws {
        self.hosting = hosting
        renderer = try Renderer()
        renderer.viewDistance = Float(Self.viewColumns * 32)
        client = GameClient(link: link, profile: profile, code: code, viewDistance: UInt8(Self.viewColumns))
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
        backgroundLoop?.cancel()
        view?.releaseMouse()
        client.leave()
        hosting?.listener?.stop()
        await hosting?.host.stop()
    }

    // MARK: Controls

    private enum Key {
        static let w: UInt16 = 13, a: UInt16 = 0, s: UInt16 = 1, d: UInt16 = 2, space: UInt16 = 49
        static let e: UInt16 = 14, f: UInt16 = 3, t: UInt16 = 17, enter: UInt16 = 36, escape: UInt16 = 53
        static let numbers: [UInt16] = [18, 19, 20, 21, 23, 22, 26, 28]
    }

    var isControlling: Bool { panel == .none && state == .playing && faintReason == nil }

    func keyDown(_ code: UInt16) {
        switch code {
        case Key.escape: panel == .none ? (panel = .pause) : closePanel()
        case Key.e where panel == .none: panel = isCreative ? .blocks : .satchel
        case Key.e where panel == .blocks || panel == .satchel: closePanel()
        case Key.t where panel == .none, Key.enter where panel == .none: panel = .chat
        case Key.f where panel == .none: if client.isCreative { body.isFlying.toggle() }
        case Key.space where panel == .none:
            let now = CACurrentMediaTime()
            if client.isCreative, now - lastJump < 0.28 { body.isFlying.toggle() }
            lastJump = now
            keys.insert(code)
        default:
            if let number = Key.numbers.firstIndex(of: code), panel == .none { selectedSlot = number }
            keys.insert(code)
        }
    }

    func keyUp(_ code: UInt16) { keys.remove(code) }

    func modifiersChanged(_ flags: NSEvent.ModifierFlags) {
        isShiftDown = flags.contains(.shift)
        isControlDown = flags.contains(.control)
    }

    func look(x: Double, y: Double) {
        guard isControlling else { return }
        let speed = 0.0024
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
        selectedSlot = ((selectedSlot - steps.signum()) % slots.count + slots.count) % slots.count
    }

    /// The items in the bar. A creative world has all blocks without a limit.
    var bar: [ItemStack?] {
        isCreative ? slots.map { ItemStack(.block($0)) } : Array(satchel.slots.prefix(Satchel.barCount))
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
        keys = []
        buttons = []
        if panel == .none { view?.captureMouse() } else { view?.releaseMouse() }
    }

    func say(_ text: String) {
        if !text.trimmingCharacters(in: .whitespaces).isEmpty { client.say(text) }
        panel = .none
    }

    /// The self-test uses this function to hold a key.
    func hold(_ code: UInt16) { keys.insert(code) }

    private var input: MoveInput {
        var input = MoveInput()
        guard isControlling else { return input }
        input.forward = (keys.contains(Key.w) ? 1 : 0) - (keys.contains(Key.s) ? 1 : 0)
        input.side = (keys.contains(Key.d) ? 1 : 0) - (keys.contains(Key.a) ? 1 : 0)
        input.jump = keys.contains(Key.space)
        input.sneak = isShiftDown
        input.sprint = isControlDown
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
            try renderer.draw(camera: camera, daylight: Daylight(time: client.timeOfDay), seconds: Float(now - startTime),
                              isUnderwater: isUnderwater(camera), shapes: figures(now, time),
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
        client.update(time: now)
        if state != client.state { state = client.state }
        if let place = client.newPlace {
            client.newPlace = nil
            body.place(at: place.position)
            body.isFlying = place.isFlying
            if !isPlaced { (yaw, pitch) = (place.yaw, place.pitch) }
            isPlaced = true
            previousPosition = place.position
        }
        moveBody(time)
        updateMeshes()

        let blend = physicsTime * 60
        let feet = previousPosition + (body.position - previousPosition) * blend
        eyeDrop *= exp(-time * 14)
        let sneak = input.sneak && !body.isFlying ? 0.18 : 0
        let camera = Camera(position: feet + [0, PlayerBody.eyeHeight - sneak - eyeDrop, 0], yaw: yaw, pitch: pitch)
        let hit = state == .playing ? client.firstBlock(from: camera.position, direction: direction, reach: 6) : nil
        act(on: hit, now)
        updateScreen(camera, now, aspect: aspect)
        return (camera, hit)
    }

    func savePicture(to url: URL) throws {
        let camera = Camera(position: body.eye, yaw: yaw, pitch: pitch)
        try renderer.saveSnapshot(camera: camera, daylight: Daylight(time: client.timeOfDay),
                                  shapes: figures(lastFrame, 0), width: 1280, height: 720, to: url)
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
        physicsTime += time
        while physicsTime >= 1.0 / 60 {
            physicsTime -= 1.0 / 60
            previousPosition = body.position
            let wasOnGround = body.isOnGround
            body.step(input, yaw: yaw, world: client, time: 1.0 / 60)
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
                                       isRunning: input.sprint && input.forward > 0))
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
        if let creature = creature([.gloomcap, .rattlekin, .duskwing], before: hit?.distance ?? 4.5, now) {
            digging = nil
            digProgress = 0
            if now >= nextAction {
                nextAction = now + 0.36
                client.attack(creature)
            }
            return
        }
        guard let hit, let kind = client.block(x: hit.position.x, y: hit.position.y, z: hit.position.z)?.kind,
              let time = client.digTime(for: kind) else {
            digging = nil
            digProgress = 0
            return
        }
        guard now >= nextAction else { return }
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

    /// The nearest creature on the line of the view.
    private func creature(_ kinds: Set<EntityKind>, before limit: Double, _ now: Double) -> UInt32? {
        let eye = body.eye, line = direction
        var best: (id: UInt32, distance: Double)?
        for (id, entity) in client.entities where kinds.contains(entity.state.kind) {
            let offset = entity.pose(at: now).position + [0, 0.65, 0] - eye
            let along = (offset * line).sum()
            guard along > 0, along < min(limit + 0.5, 4.5), along < best?.distance ?? .infinity else { continue }
            let side = offset - line * along
            if (side * side).sum() < 0.65 * 0.65 { best = (id, along) }
        }
        return best?.id
    }

    private func useOrPlace(_ hit: BlockHit?) {
        let held = bar[selectedSlot]
        if let animal = creature([.woolback, .puddleHen, .shellTortoise], before: hit?.distance ?? 4.5, lastFrame), held != nil {
            return client.touch(animal)
        }
        if held?.item == .thing(.fishingRod) {
            nextAction = lastFrame + 0.5
            buttons = []
            let water = client.firstBlock(from: body.eye, direction: direction, reach: 11, stopsAtWater: true)
            // The host uses the position only when the line is not in the water.
            return client.fish(at: water?.position ?? BlockPosition(x: 0, y: -1, z: 0))
        }
        if let hit, let kind = client.block(x: hit.position.x, y: hit.position.y, z: hit.position.z)?.kind {
            if kind == .chest, !isShiftDown {
                client.openChest(at: hit.position)
                buttons = []
                return panel = .satchel
            }
            if kind == .dimLantern { return client.use(hit.position) }
            if kind == .bedroll || [.amberDoor, .silverDoor, .needleDoor, .sparkSwitch, .timer].contains(kind), !isShiftDown {
                buttons = []
                return client.use(hit.position)
            }
            let isSeed = held?.item == .thing(.grainSeed) && kind == .tilledSoil
            let isDigTool = held?.item.tool?.kind == .shovel && [.turf, .soil, .snowTurf, .peat].contains(kind)
            let isBerry = held?.item == .thing(.berries) && vitals.energy >= Vitals.limit
            if isSeed || isDigTool || isBerry { return client.use(hit.position) }
            if let block = held?.item.block {
                guard let (new, place) = Placement.find(block, hit: hit, look: direction, in: client) else { return }
                if BlockDefinition.of(block).shape == .plant {
                    guard let ground = client.block(x: place.x, y: place.y - 1, z: place.z)?.kind, Farming.canStand(block, on: ground) else { return }
                }
                guard !body.overlaps(new, at: place) else { return }
                return client.placeBlock(new, at: place)
            }
        }
        if held?.item.food != nil {
            nextAction = lastFrame + 0.6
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
        if let slot = slots.firstIndex(of: kind) { selectedSlot = slot } else { slots[selectedSlot] = kind }
    }

    // MARK: World pictures

    private func updateMeshes() {
        for position in client.takeRemovedColumns() {
            renderer.removeMesh(at: position)
            lights[position] = nil
            jobs[position] = nil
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
                let mesh = Mesher.build(region), light = ColumnLight(region)
                await self?.finishJob(position, number, mesh, light)
            }
        }
    }

    private func finishJob(_ position: ColumnPosition, _ number: Int, _ mesh: ColumnMesh, _ light: ColumnLight) {
        runningJobs -= 1
        // A newer job for the same column can finish first.
        guard jobs[position] == number else { return }
        renderer.setMesh(mesh, at: position)
        lights[position] = light
        if readyPart < 1 { readyPart = min(Double(lights.count) / 40, 1) }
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
            shapes += Explorer.shapes(
                position: pose.position, yaw: pose.yaw, pitch: pose.pitch, color: Int(player.color), walk: walk.distance,
                speed: walk.speed, isSneaking: pose.isSneaking, seconds: Float(now - startTime),
                light: light(at: pose.position + [0, 0.9, 0]))
        }
        let seconds = Float(now - startTime)
        for (id, entity) in client.entities {
            let pose = entity.pose(at: now), light = light(at: pose.position + [0, 0.5, 0])
            // The number changes the start time, so creatures of one group do not move together.
            let phase = seconds + Float(id % 17) * 0.37, isHurt = pose.detail == 1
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
            case .woolback, .puddleHen, .shellTortoise:
                let move = entity.speed, isYoung = pose.detail & 1 != 0, isHappy = pose.detail & 4 != 0
                if pose.kind == .woolback {
                    shapes += AnimalFigures.woolback(position: pose.position, yaw: pose.yaw, seconds: phase, speed: move, isYoung: isYoung,
                                                     isBare: pose.detail & 2 != 0, isHappy: isHappy, light: light)
                } else if pose.kind == .puddleHen {
                    shapes += AnimalFigures.puddleHen(position: pose.position, yaw: pose.yaw, seconds: phase, speed: move,
                                                      isYoung: isYoung, isHappy: isHappy, light: light)
                } else {
                    shapes += AnimalFigures.shellTortoise(position: pose.position, yaw: pose.yaw, seconds: phase, speed: move,
                                                          isYoung: isYoung, isHappy: isHappy, light: light)
                }
            case .fishingFloat:
                shapes += AnimalFigures.fishingFloat(position: pose.position, seconds: seconds, hasFish: isHurt, light: light)
            case .spore: shapes += CreatureFigures.spore(position: pose.position, seconds: phase, light: light)
            }
        }
        return shapes
    }

    private func updateScreen(_ camera: Camera, _ now: Double, aspect: Float) {
        let newTags = client.players.compactMap { number, player -> NameTag? in
            let head = player.pose(at: now).position + [0, 1.95, 0]
            let offset = head - camera.position
            guard (offset * offset).sum() < 96 * 96, let place = camera.screenPoint(head, aspect: aspect) else { return nil }
            return NameTag(id: number, name: player.name, color: Int(player.color),
                           place: CGPoint(x: Double(place.x), y: Double(place.y)))
        }.sorted { $0.id < $1.id }
        if newTags != tags { tags = newTags }
        if isCreative != client.isCreative { isCreative = client.isCreative }
        if satchel != client.satchel { satchel = client.satchel }
        if vitals != client.vitals { vitals = client.vitals }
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
        if panel == .satchel, now >= nextStationCheck {
            nextStationCheck = now + 0.3
            let near = client.stations(near: body.position)
            if near != stations { stations = near }
        }
        let lines = client.chat.suffix(panel == .chat ? 12 : 6).filter { panel == .chat || now - $0.time < 9 }
        if lines != chat { chat = lines }
    }
}
