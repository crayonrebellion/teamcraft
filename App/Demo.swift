import AppKit
import GameCore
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
            // The guest walks away from the host, and then they look at each other.
            session.yaw = 0.4
            if !isHost {
                session.hold(13)
                try? await Task.sleep(for: .milliseconds(900))
                session.keyUp(13)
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
