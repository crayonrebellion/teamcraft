import AppKit
import GameCore
import GameNet
import SwiftUI

/// A self-test that runs only with special launch arguments. It uses a temporary world.
///   --demo-host <folder> --port <number>
///   --demo-join <folder> --port <number>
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
                return NSApp.terminate(nil)
            }
            report.append("window visible \(NSApp.windows.first?.occlusionState.contains(.visible) ?? false)")
            if let host = session.hosting?.host, !session.isCreative {
                let gifts: [(Item, UInt16)] = [(.thing(.copperPick), 1), (.block(.lantern), 6), (.thing(.berries), 9), (.block(.amberPlanks), 32),
                                               (.thing(.cord), 4), (.thing(.stick), 12), (.thing(.copperBar), 7), (.thing(.starglass), 3)]
                for (item, count) in gifts { await host.give(ItemStack(item, count), to: session.client.number) }
                await host.edit(Block(.workbench), at: BlockPosition(
                    x: Int32(session.body.position.x.rounded(.down)) + 3, y: Int32(session.body.position.y), z: Int32(session.body.position.z.rounded(.down))))
            }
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
            NSApp.terminate(nil)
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
        NSApp.terminate(nil)
    }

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
