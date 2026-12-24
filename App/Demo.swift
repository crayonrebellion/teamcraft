import AppKit
import GameCore
import GameNet
import SwiftUI

/// A self-test that runs only with special launch arguments. It uses a temporary world.
///   --demo-host <folder> --port <number>
///   --demo-join <folder> --port <number>
/// The host can also have "--mode survival", "--tour yes", "--friends yes", or "--hunt yes".
enum Demo {
    private static func value(_ name: String) -> String? {
        let arguments = CommandLine.arguments
        guard let i = arguments.firstIndex(of: name), i + 1 < arguments.count else { return nil }
        return arguments[i + 1]
    }

    /// The name of the test player, or nil in a usual game.
    static let playerID: String? = value("--demo-host") != nil ? "Mia" : value("--demo-join") != nil ? "Leo" : nil

    static func startIfNecessary(_ model: AppModel) {
        guard let playerID, let port = value("--port").flatMap(UInt16.init),
              let path = value("--demo-host") ?? value("--demo-join") else { return }
        let folder = URL(fileURLWithPath: path), isHost = value("--demo-host") != nil
        Task {
            // The two windows are side by side, so macOS draws both of them.
            if let window = NSApp.windows.first, let screen = window.screen?.visibleFrame {
                let size = CGSize(width: screen.width / 2, height: min(screen.height, screen.width / 3))
                window.setFrame(CGRect(origin: CGPoint(x: isHost ? screen.minX : screen.midX, y: screen.maxY - size.height),
                                       size: size), display: true)
            }
            if isHost {
                let world = folder.appending(path: "demo-\(UUID().uuidString).glimmer")
                model.open(settings: WorldSettings(name: "Demo", seed: 2026, mode: value("--mode") == "survival" ? .survival : .creative), file: world,
                           isShared: true, port: port, code: "1234")
            } else {
                try? await Task.sleep(for: .seconds(2))
                model.join(address: "127.0.0.1:\(port)", code: "1234")
            }
            var report = ["player \(playerID)"]
            for _ in 0..<100 where (model.session?.readyPart ?? 0) < 1 { try? await Task.sleep(for: .milliseconds(100)) }
            guard let session = model.session, session.state == .playing else {
                try? """
                    The game did not start. \(model.problem ?? "")
                    session \(model.session != nil), state \(model.session.map { "\($0.state)" } ?? "-"), \
                    ready \(model.session?.readyPart ?? 0), columns \(model.session?.client.columns.count ?? 0), \
                    window visible \(NSApp.windows.first?.occlusionState.contains(.visible) ?? false)
                    """.write(
                    to: folder.appending(path: "\(playerID).txt"), atomically: true, encoding: .utf8)
                return quit()
            }
            report.append("window visible \(NSApp.windows.first?.occlusionState.contains(.visible) ?? false)")
            if let host = session.hosting?.host, !session.isCreative, value("--friends") == nil, value("--hunt") == nil {
                let gifts: [(Item, UInt16)] = [(.thing(.copperPick), 1), (.block(.lantern), 6), (.thing(.berries), 9), (.block(.amberPlanks), 32),
                                               (.thing(.cord), 4), (.thing(.stick), 12), (.thing(.copperBar), 7), (.thing(.starglass), 3)]
                for (item, count) in gifts { await host.give(ItemStack(item, count), to: session.client.number) }
                await host.edit(Block(.workbench), at: BlockPosition(
                    x: Int32(session.body.position.x.rounded(.down)) + 3, y: Int32(session.body.position.y), z: Int32(session.body.position.z.rounded(.down))))
            }
            if value("--hunt") != nil { return await hunt(session, folder, report) }
            if value("--friends") != nil { return await friends(session, folder, report) }
            if value("--tour") != nil { return await tour(session, model, folder, report) }
            // The guest walks away from the host, and then they look at each other.
            session.yaw = 0.4
            if !isHost {
                session.press(.forward)
                try? await Task.sleep(for: .milliseconds(900))
                session.release(.forward)
                session.say("Hello from Leo")
            } else {
                try? await Task.sleep(for: .milliseconds(900))
            }
            let feet = session.body.position
            let place = BlockPosition(x: Int32(feet.x.rounded(.down)) + (isHost ? 2 : -2), y: Int32(feet.y.rounded(.down)) + 1,
                                      z: Int32(feet.z.rounded(.down)))
            session.client.placeBlock(Block(isHost ? .lantern : .clayBrick), at: place)
            try? await Task.sleep(for: .seconds(4))
            if let other = session.client.players.values.first?.pose(at: CACurrentMediaTime()) {
                let offset = other.position - session.body.position
                session.yaw = Float(atan2(offset.x, -offset.z))
                session.pitch = -0.12
                report.append("sees the other player at \(offset)")
            }
            try? await Task.sleep(for: .seconds(2))
            report.append("frames each second \(session.framesPerSecond)")
            report.append("frame time \(session.averageFrameTime * 1000) ms")
            report.append("columns \(session.client.columns.count)")
            report.append("quads \(session.renderer.statistics.quads), draws \(session.renderer.statistics.drawCalls)")
            report.append("chat \(session.client.chat.map { ($0.name ?? "-") + ": " + $0.text })")
            report.append("save problem \(session.saveProblem ?? "none")")
            do {
                try session.savePicture(to: folder.appending(path: "\(playerID)-world.png"))
                for (name, panel) in [("bar", GameSession.Panel.none), ("pause", .pause), ("blocks", .blocks), ("satchel", .satchel)] where isHost {
                    session.panel = panel
                    if panel == .satchel { try? await Task.sleep(for: .milliseconds(500)) }
                    try savePicture(of: GameOverlay(session: session, leave: {}), to: folder.appending(path: "hud-\(name).png"))
                }
                if isHost { try savePicture(of: MenuScreen(model: model), to: folder.appending(path: "menu.png")) }
            } catch {
                report.append("picture problem \(error)")
            }
            if isHost { try? await Task.sleep(for: .seconds(4)) }
            try? report.joined(separator: "\n").write(to: folder.appending(path: "\(playerID).txt"), atomically: true, encoding: .utf8)
            quit()
        }
    }

    /// One player visits the new places, uses the panels, and wakes the Tide Warden.
    private static func tour(_ session: GameSession, _ model: AppModel, _ folder: URL, _ first: [String]) async {
        var report = first
        guard let host = session.hosting?.host else { return }
        func wait(_ seconds: Double) async { try? await Task.sleep(for: .seconds(seconds)) }
        func picture(_ name: String) { do { try session.savePicture(to: folder.appending(path: "tour-\(name).png")) } catch { report.append("picture problem \(error)") } }
        func panel(_ name: String, _ panel: GameSession.Panel) async {
            session.panel = panel
            await wait(0.5)
            do { try savePicture(of: GameOverlay(session: session, leave: {}), to: folder.appending(path: "panel-\(name).png")) } catch { report.append("panel problem \(error)") }
        }
        /// Moves an item to the first place of the bar, and selects it.
        func hold(_ thing: Thing) async {
            guard let slot = session.satchel.slots.firstIndex(where: { $0?.item == .thing(thing) }) else { return report.append("no \(thing)") }
            if slot != 0 { session.client.moveItem(from: ItemPlace(isInChest: false, slot: slot), to: ItemPlace(isInChest: false, slot: 0), count: 1) }
            session.selectedSlot = 0
            await wait(0.3)
        }
        let feet = session.body.position
        func cell(_ x: Int32, _ z: Int32) -> BlockPosition {
            BlockPosition(x: Int32(feet.x.rounded(.down)) + x, y: Int32(feet.y), z: Int32(feet.z.rounded(.down)) + z)
        }
        let gifts: [(Thing, UInt16)] = [(.ironPick, 1), (.starglassBlade, 1), (.wellHeart, 1), (.swiftDraught, 1), (.starglass, 6)]
        for (thing, count) in gifts { await host.give(ItemStack(.thing(thing), count), to: session.client.number) }
        await host.edit(Block(.runeTable), at: cell(2, 1))
        await host.setWeather(.storm)
        await wait(7)
        picture("storm")
        await panel("bar", .none)
        await panel("map", .map)
        await panel("runes", .runes)
        await panel("settings", .settings)
        await panel("pause", .pause)

        // The click must select "Continue" in the real window, in the same way as a click from a controller.
        if let window = NSApp.windows.first(where: { $0.isVisible && $0.styleMask.contains(.titled) }), let content = window.contentView {
            NSApp.activate()
            window.makeKeyAndOrderFront(nil)
            await wait(0.5)
            for y in stride(from: 40.0, to: content.bounds.height / 2, by: 14) where session.panel == .pause {
                Pad.click(window, at: CGPoint(x: content.bounds.midX + 125, y: y))
                await wait(0.05)
            }
            report.append("the click closed the panel: \(session.panel == .none)")
        }
        session.panel = .none

        // The player repairs a well, and goes to the Underglow.
        let well = cell(0, 2)
        await host.edit(Block(.dryWell), at: well)
        await wait(0.4)
        await hold(.wellHeart)
        await wait(0.2)
        session.client.use(well)
        await wait(0.6)
        let start = CACurrentMediaTime()
        session.client.use(well)
        await wait(0.3)
        for _ in 0..<150 where session.readyPart < 1 { await wait(0.1) }
        report.append("in the Underglow: \(Underglow.contains(session.body.position.x)), ready after \(CACurrentMediaTime() - start) s")
        await wait(1)
        picture("reef")
        await panel("reef-map", .map)
        session.panel = .none
        await hold(.swiftDraught)
        await wait(0.2)
        session.client.eat()
        // The host starts the fight here, because the walk to the arena is long.
        let id = await host.wakeWarden()
        await host.moveCreature(id, to: session.body.position + [0, 1, -9])
        session.yaw = 0
        await wait(1.5)
        picture("warden")
        await panel("warden", .none)
        await wait(6)
        report.append("health after the fight \(session.vitals.health), strength of the Tide Warden \(session.wardenStrength ?? -1), effects \(session.effects)")
        report.append("frames each second \(session.framesPerSecond), frame time \(session.averageFrameTime * 1000) ms")
        report.append("chat \(session.client.chat.map(\.text))")
        try? report.joined(separator: "\n").write(to: folder.appending(path: "tour.txt"), atomically: true, encoding: .utf8)
        quit()
    }

    /// One player hunts a cow, collects the meat, and moves the mouse pointer to an item in the satchel and in a chest.
    private static func hunt(_ session: GameSession, _ folder: URL, _ first: [String]) async {
        var report = first
        guard let host = session.hosting?.host else { return }
        let number = session.client.number, start = session.body.position
        func wait(_ seconds: Double) async { try? await Task.sleep(for: .seconds(seconds)) }
        func look(at place: SIMD3<Double>) {
            let offset = place - session.body.eye, flat = (offset.x * offset.x + offset.z * offset.z).squareRoot()
            (session.yaw, session.pitch) = (Float(atan2(offset.x, -offset.z)), Float(atan2(offset.y, flat)))
        }
        await host.setPeaceful(true)
        await host.setTime(0.4)
        await host.give(ItemStack(.thing(.stoneBlade)), to: number)
        let cow = await host.addAnimal(.cow, at: start + [0, 0.2, -2], breed: 2)
        await wait(0.6)
        var hits = 0, meatPlace = start
        while let state = session.client.entities[cow]?.state, hits < 20 {
            meatPlace = state.position
            await host.movePlayer(number, to: state.position + [0, 0.1, 1.8])
            await wait(0.15)
            if let place = session.client.entities[cow]?.pose(at: session.now).position { look(at: place + [0, 0.65, 0]) }
            await wait(0.05)
            session.buttonDown(0)
            await wait(0.12)
            session.buttonUp(0)
            hits += 1
            if hits == 2 {
                try? session.savePicture(to: folder.appending(path: "hunt-cow.png"))
                try? savePicture(of: GameOverlay(session: session, leave: {}), to: folder.appending(path: "hunt-label.png"))
                report.append("target \(session.target.map { "\($0)" } ?? "none")")
            }
            await wait(0.3)
        }
        report.append("the cow needed \(hits) hits with a stone blade")
        let drops = session.client.entities.values.filter { $0.state.kind == .drop }.map(\.state)
        report.append("items on the ground \(drops.map { "\(Item(rawValue: $0.detail)?.name ?? "-") at \($0.position - meatPlace)" })")
        await host.movePlayer(number, to: (drops.first?.position ?? meatPlace) + [0, 0.1, 0])
        await wait(1.5)
        report.append("meat in the satchel \(session.satchel.slots.compactMap { $0 }.first { $0.item == .thing(.rawMeat) }?.count ?? 0)")

        // The panel is in its own window, and it gets the same events as from a mouse.
        for hasChest in [false, true] {
            if hasChest {
                let place = BlockPosition(x: Int32(session.body.position.x.rounded(.down)) + 1, y: Int32(session.body.position.y.rounded(.down)), z: Int32(session.body.position.z.rounded(.down)))
                await host.edit(Block(.chest, state: 3), at: place)
                await wait(0.3)
                session.client.openChest(at: place)
            }
            session.panel = .satchel
            await wait(0.6)
            if hasChest { report.append("items in the chest \(session.chest?.slots.compactMap { $0?.title } ?? ["no chest"])") }
            let slots = hasChest ? session.chest?.slots ?? [] : session.satchel.slots
            var names: [String] = []
            for index in slots.indices.filter({ slots[$0] != nil && (hasChest || $0 < 8) }).prefix(3) {
                let label = HoverLabel(), host = NSHostingView(rootView: SatchelPanel(session: session, label: label).padding(60).preferredColorScheme(.dark))
                host.frame = CGRect(origin: .zero, size: host.fittingSize)
                let window = NSWindow(contentRect: host.frame, styleMask: .borderless, backing: .buffered, defer: false)
                window.isReleasedWhenClosed = false
                window.contentView = host
                window.level = .floating
                // The window moves to the pointer, so the pointer of the user stays at its place. The bar is below the three rows of the satchel.
                let mouse = NSEvent.mouseLocation, x = 109 + 54 * Double(index % 8), y = hasChest ? 141 + 54 * Double(index / 8) : 338
                window.setFrameOrigin(NSPoint(x: mouse.x - x, y: mouse.y - (host.bounds.height - y)))
                window.orderFront(nil)
                await wait(0.5)
                names.append("\(slots[index]!.title): \(label.stack?.title ?? "-")")
                if let picture = host.bitmapImageRepForCachingDisplay(in: host.bounds) {
                    host.cacheDisplay(in: host.bounds, to: picture)
                    try? picture.representation(using: .png, properties: [:])?.write(to: folder.appending(path: "hunt-names-\(hasChest)-\(index).png"))
                }
                window.close()
            }
            report.append("names below the pointer, chest \(hasChest): \(names)")
        }
        try? report.joined(separator: "\n").write(to: folder.appending(path: "hunt.txt"), atomically: true, encoding: .utf8)
        quit()
    }

    /// One player visits a village, rides a horse, and tames a wolf. The test uses the same keys and buttons as a player.
    private static func friends(_ session: GameSession, _ folder: URL, _ first: [String]) async {
        var report = first
        guard let host = session.hosting?.host, let seed = session.client.seed else { return }
        let number = session.client.number, forward: UInt16 = 13, jKey: UInt16 = 38, shift: UInt16 = 56
        func wait(_ seconds: Double) async { try? await Task.sleep(for: .seconds(seconds)) }
        func picture(_ name: String) { do { try session.savePicture(to: folder.appending(path: "friends-\(name).png")) } catch { report.append("picture problem \(error)") } }
        func panel(_ name: String) { do { try savePicture(of: GameOverlay(session: session, leave: {}), to: folder.appending(path: "friends-\(name).png")) } catch { report.append("panel problem \(error)") } }
        func hold(_ thing: Thing) async {
            for _ in 0..<20 where !session.bar.contains(where: { $0?.item == .thing(thing) }) { await wait(0.1) }
            guard let slot = session.bar.firstIndex(where: { $0?.item == .thing(thing) }) else { return report.append("no \(thing) in the bar") }
            session.selectedSlot = slot
            await wait(0.2)
        }
        func look(at place: SIMD3<Double>) {
            let offset = place - session.body.eye, flat = (offset.x * offset.x + offset.z * offset.z).squareRoot()
            session.yaw = Float(atan2(offset.x, -offset.z))
            session.pitch = Float(atan2(offset.y, flat))
        }
        /// Looks at an animal, and presses a mouse button one time.
        func click(_ id: UInt32, _ button: Int) async {
            guard let entity = session.client.entities[id] else { return report.append("the animal is not there") }
            look(at: entity.pose(at: session.now).position + [0, 0.65, 0])
            await wait(0.1)
            session.buttonDown(button)
            await wait(0.15)
            session.buttonUp(button)
            await wait(0.45)
        }
        func look(_ id: UInt32) -> AnimalLook { AnimalLook(session.client.entities[id]?.state.detail ?? 0) }
        func distance(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { (((a - b) * (a - b)) * [1, 0, 1]).sum().squareRoot() }

        await host.setTime(0.4)
        for (thing, count) in [(Thing.apple, UInt16(8)), (.bone, 8), (.stick, 2), (.ironBlade, 1), (.grainSeed, 8)] { await host.give(ItemStack(.thing(thing), count), to: number) }
        let start = session.body.position
        guard let village = TerrainGenerator(seed: seed).nearestVillage(x: Int32(start.x), z: Int32(start.z)) else { return report.append("no village") }
        report.append("village at \(village.center), \(Int(distance(start, SIMD3(Double(village.center.x), 0, Double(village.center.z))))) blocks from the start")
        let square = SIMD3(Double(village.center.x) + 0.5, Double(village.center.y) + 0.1, Double(village.center.z) + 3.5)
        await host.movePlayer(number, to: square)
        await wait(1)
        for _ in 0..<150 where session.readyPart < 1 { await wait(0.1) }
        await wait(2)
        session.yaw = 0.6
        await wait(0.3)
        picture("village")
        panel("bar")

        // The key J opens and closes the map.
        session.keyDown(jKey)
        session.keyUp(jKey)
        report.append("J opens the map: \(session.panel == .map)")
        await wait(2)
        report.append("markers \(session.map.markers.map { "\($0.name) \(Int($0.x)) \(Int($0.z))" })")
        panel("map")
        session.keyDown(jKey)
        session.keyUp(jKey)
        report.append("J closes the map: \(session.panel == .none)")

        // The speed after one press and after two presses.
        func run(_ presses: Int) async -> Double {
            await host.movePlayer(number, to: square)
            await wait(0.4)
            session.yaw = 0
            session.pitch = 0
            for press in 1...presses {
                session.keyDown(forward)
                if press < presses {
                    await wait(0.06)
                    session.keyUp(forward)
                    await wait(0.06)
                }
            }
            await wait(0.5)
            let velocity = session.body.velocity
            session.keyUp(forward)
            await wait(0.4)
            return (velocity.x * velocity.x + velocity.z * velocity.z).squareRoot()
        }
        let field = session.body.position
        for x in Int32(-3)...3 { for z in Int32(-14)...4 { for y in Int32(0)...3 {
            await host.edit(y == 0 ? Block(.stoneBrick) : .air, at: BlockPosition(x: Int32(field.x.rounded(.down)) + x, y: Int32(field.y) - 1 + y, z: Int32(field.z.rounded(.down)) + z))
        } } }
        await wait(0.5)
        report.append("speed with one press \(await run(1)), with two presses \(await run(2))")

        // The horse.
        await host.movePlayer(number, to: square)
        await wait(0.4)
        let horse = await host.addAnimal(.horse, at: square + [0, 0, -2.5], breed: 3)
        await wait(0.6)
        await hold(.apple)
        var count = 0
        while !look(horse).isTame, count < 4 {
            await click(horse, 1)
            count += 1
        }
        report.append("horse is tame after \(count) apples: \(look(horse).isTame)")
        await click(horse, 1)
        report.append("the player rides: \(session.client.horse == horse)")
        session.yaw = 0
        session.pitch = -0.25
        await wait(0.4)
        picture("ride")
        panel("ride-bar")
        report.append("speed on the horse with two presses \(await run(2))")
        report.append("the horse is below the player: \(session.client.entities[horse].map { distance($0.pose(at: session.now).position, session.body.position) } ?? -1)")
        session.keyDown(shift)
        await wait(0.1)
        session.keyUp(shift)
        await wait(0.5)
        report.append("the player left the horse: \(session.client.horse == nil)")

        // A tame horse follows its owner. A hit makes it stay, and it does not get damage.
        await host.movePlayer(number, to: square + [0, 0, -9])
        await wait(3)
        if let place = session.client.entities[horse]?.state.position { report.append("the horse followed to a distance of \(distance(place, session.body.position))") }
        await hold(.stick)
        let oldBreed = look(horse).breed
        await click(horse, 0)
        report.append("a stick changes the horse from look \(oldBreed) to \(look(horse).breed)")
        await hold(.ironBlade)
        await click(horse, 0)
        report.append("a hit makes the horse stay: \(look(horse).isSitting), health \(Condition(session.client.entities[horse]?.state.condition ?? 0).health)")
        if let place = session.client.entities[horse]?.state.position { look(at: place + [0, 0.5, 0]) }
        await wait(0.2)
        picture("horse-stays")
        panel("horse-label")

        // The bird.
        await host.movePlayer(number, to: square)
        await wait(0.3)
        await hold(.grainSeed)
        let bird = await host.addAnimal(.bird, at: square + [0.3, 0, -2], breed: 1)
        await wait(0.4)
        count = 0
        while !look(bird).isTame, count < 4 {
            await click(bird, 1)
            count += 1
        }
        report.append("bird is tame after \(count) seeds: \(look(bird).isTame)")
        await host.movePlayer(number, to: square + [0, 0, -9])
        await wait(2)
        if let state = session.client.entities[bird]?.state {
            report.append("the bird followed to a distance of \(distance(state.position, session.body.position)), flies: \(AnimalLook(state.detail).isFlying)")
            look(at: state.position)
            await wait(0.05)
            picture("bird")
        }

        // The hunt for a cow.
        await host.movePlayer(number, to: square)
        await wait(0.3)
        await hold(.ironBlade)
        let cow = await host.addAnimal(.cow, at: square + [0, 0, -2.5], breed: 0)
        await wait(0.4)
        var hits = 0
        while session.client.entities[cow] != nil, hits < 12 {
            if let place = session.client.entities[cow]?.state.position { await host.movePlayer(number, to: place + [0, 0.1, 2.2]) }
            await wait(0.12)
            await click(cow, 0)
            hits += 1
            if hits == 1 {
                report.append("health of the cow after one hit \(Condition(session.client.entities[cow]?.state.condition ?? 0).health)")
                if let place = session.client.entities[cow]?.pose(at: session.now).position { look(at: place + [0, 0.8, 0]) }
                await wait(0.1)
                picture("cow")
                panel("cow-label")
            }
        }
        await wait(1.5)
        report.append("the cow needed \(hits) hits, meat \(session.satchel.slots.compactMap { $0 }.first { $0.item == .thing(.rawMeat) }?.count ?? 0)")

        // The name of the item below the mouse pointer.
        session.panel = .satchel
        await wait(0.5)
        let label = HoverLabel()
        label.show(ItemStack(.thing(.ironBlade)), at: CGPoint(x: 120, y: 330))
        do { try savePicture(of: SatchelPanel(session: session, label: label).padding(60), to: folder.appending(path: "friends-names.png")) } catch { report.append("panel problem \(error)") }
        session.panel = .none

        // The wolf.
        await host.movePlayer(number, to: square)
        await wait(0.3)
        let wolf = await host.addAnimal(.wolf, at: square + [0.5, 0, -2])
        await host.setWolf(wolf, .fire, .loyal)
        await wait(0.5)
        await hold(.bone)
        count = 0
        while !look(wolf).isTame, count < 4 {
            await click(wolf, 1)
            count += 1
        }
        report.append("wolf is tame after \(count) bones: \(look(wolf).isTame)")
        await hold(.stick)
        var breeds: [UInt8] = []
        for _ in 0..<9 {
            await click(wolf, 0)
            breeds.append(look(wolf).breed)
        }
        report.append("looks after the clicks with a stick \(breeds)")
        if let place = session.client.entities[wolf]?.state.position { look(at: place + [0, 0.5, 0]) }
        picture("wolf")
        await click(wolf, 1)
        report.append("the wolf sits: \(look(wolf).isSitting)")
        picture("wolf-sits")
        await click(wolf, 1)
        await host.setTime(0.9)
        let creature = await host.spawn(.rattlekin, at: square + [0, 0.2, -8])
        session.yaw = 0
        session.pitch = -0.15
        var seconds = 0.0, hasFire = false
        while session.client.entities[creature] == nil, seconds < 2 { await wait(0.1); seconds += 0.1 }
        seconds = 0
        while session.client.entities[creature] != nil, seconds < 20 {
            await wait(0.1)
            seconds += 0.1
            if Condition(session.client.entities[creature]?.state.condition ?? 0).isBurning, !hasFire {
                hasFire = true
                if let place = session.client.entities[creature]?.state.position { look(at: place + [0, 0.5, 0]) }
                await wait(0.05)
                picture("wolf-fights")
            }
        }
        report.append("the wolf won after \(seconds) s, health \(session.vitals.health), the target was on fire: \(hasFire)")
        // All powers one after the other.
        for power in WolfPower.allCases {
            await host.setWolf(wolf, power, .loyal)
            let foe = await host.spawn(.rattlekin, at: square + [0, 0.2, -5])
            seconds = 0
            var seen: Set<String> = []
            await wait(0.2)
            while let state = session.client.entities[foe]?.state, seconds < 12 {
                let condition = Condition(state.condition)
                if condition.isBurning { seen.insert("fire") }
                if condition.isFrozen { seen.insert("ice") }
                if condition.isStunned { seen.insert("stop") }
                if power == .frost, condition.isFrozen, seen.count == 1, !seen.contains("picture") {
                    look(at: state.position + [0, 0.5, 0])
                    seen.insert("picture")
                    picture("frost")
                }
                await wait(0.1)
                seconds += 0.1
            }
            report.append("\(power.name): \((seconds * 10).rounded() / 10) s, effects \(seen.sorted())")
        }
        // Each character follows in its own way. The report gives the distance from the owner.
        await host.setPeaceful(true)
        for character in WolfCharacter.allCases {
            await host.setWolf(wolf, .luck, character)
            await host.movePlayer(number, to: square)
            await wait(0.2)
            session.selectedSlot = 7
            session.yaw = 0
            session.keyDown(forward)
            await wait(1)
            session.keyUp(forward)
            await wait(1.5)
            if let place = session.client.entities[wolf]?.state.position {
                let offset = place - session.body.position
                report.append("\(character.name): \((offset.x * 10).rounded() / 10) to the right, \((-offset.z * 10).rounded() / 10) to the front")
            }
        }
        report.append("frames each second \(session.framesPerSecond), frame time \(session.averageFrameTime * 1000) ms")
        report.append("chat \(session.client.chat.map(\.text))")
        try? report.joined(separator: "\n").write(to: folder.appending(path: "friends.txt"), atomically: true, encoding: .utf8)
        quit()
    }

    /// The app must quit outside of a task. The world does not save if the current task blocks the main actor.
    private static func quit() { RunLoop.main.perform { MainActor.assumeIsolated { NSApp.terminate(nil) } } }

    private static func savePicture(of view: some View, to url: URL) throws {
        let host = NSHostingView(rootView: view.preferredColorScheme(.dark)
            .frame(width: 1100, height: 660).background(Color(hex: 0x5F8579)))
        host.frame = CGRect(x: 0, y: 0, width: 1100, height: 660)
        let window = NSWindow(contentRect: host.frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.contentView = host
        host.layoutSubtreeIfNeeded()
        guard let picture = host.bitmapImageRepForCachingDisplay(in: host.bounds) else { return }
        host.cacheDisplay(in: host.bounds, to: picture)
        try picture.representation(using: .png, properties: [:])?.write(to: url)
    }
}
