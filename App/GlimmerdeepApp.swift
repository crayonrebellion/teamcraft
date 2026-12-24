import AppKit
import SwiftUI

@main
struct GlimmerdeepApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate

    var body: some Scene {
        Window(gameName, id: "game") {
            RootView(model: delegate.model)
                .frame(minWidth: 900, minHeight: 560)
                .preferredColorScheme(.dark)
        }
        .defaultSize(width: 1280, height: 760)
        .commands { CommandGroup(replacing: .newItem) {} }
    }
}

/// The name comes from project.yml.
let gameName = Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String ?? "Game"

final class AppDelegate: NSObject, NSApplicationDelegate {
    let model = AppModel()

    func applicationDidFinishLaunching(_ notification: Notification) {
        Pad.shared.start(model)
        // The first use makes the sounds in the background.
        Sounds.player.soundVolume = Float(Settings.shared.soundVolume)
        Sounds.player.musicVolume = Float(Settings.shared.musicVolume)
        Demo.startIfNecessary(model)
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    /// The app waits until the world is in the save file.
    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        guard let session = model.session else { return .terminateNow }
        Task {
            await session.stop()
            sender.reply(toApplicationShouldTerminate: true)
        }
        return .terminateLater
    }
}

struct RootView: View {
    @Bindable var model: AppModel

    var body: some View {
        ZStack {
            if let session = model.session {
                GameScreen(session: session, model: model)
            } else {
                MenuScreen(model: model)
            }
        }
        .alert("A problem occurred", isPresented: Binding(get: { model.problem != nil }, set: { if !$0 { model.problem = nil } })) {
            Button("OK") { model.problem = nil }
        } message: {
            Text(model.problem ?? "")
        }
    }
}
