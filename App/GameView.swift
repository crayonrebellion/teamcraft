import GameRender
import MetalKit
import SwiftUI

/// The Metal view. It also receives the keyboard and the mouse.
final class GameView: MTKView, MTKViewDelegate {
    private let session: GameSession
    private var isCaptured = false
    /// The game draws a maximum of this number of pixels, so large screens stay fast.
    private static let largestPixelCount = 3_700_000.0

    init(session: GameSession) {
        self.session = session
        super.init(frame: .zero, device: session.renderer.device)
        colorPixelFormat = Renderer.outputFormat
        preferredFramesPerSecond = 120
        autoResizeDrawable = false
        delegate = self
        session.view = self
    }

    @available(*, unavailable) required init(coder: NSCoder) { fatalError("This view does not use a storyboard") }

    override var acceptsFirstResponder: Bool { true }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard let window else { return releaseMouse() }
        window.acceptsMouseMovedEvents = true
        window.makeFirstResponder(self)
        NotificationCenter.default.addObserver(self, selector: #selector(windowLostFocus),
                                               name: NSWindow.didResignKeyNotification, object: window)
    }

    @objc private func windowLostFocus() {
        if isCaptured, session.panel == .none { session.panel = .pause }
    }

    override func layout() {
        super.layout()
        let scale = window?.backingScaleFactor ?? 2
        let full = CGSize(width: max(bounds.width * scale, 1), height: max(bounds.height * scale, 1))
        let factor = min(1, (Self.largestPixelCount / (full.width * full.height)).squareRoot())
        drawableSize = CGSize(width: (full.width * factor).rounded(), height: (full.height * factor).rounded())
    }

    func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}
    func draw(in view: MTKView) { session.frame(in: view) }

    // MARK: Mouse

    func captureMouse() {
        guard let window, window.isKeyWindow, NSApp.isActive, !isCaptured else { return }
        isCaptured = true
        window.makeFirstResponder(self)
        // The pointer goes to the center, so a click cannot select a different window.
        let center = window.convertPoint(toScreen: convert(CGPoint(x: bounds.midX, y: bounds.midY), to: nil))
        let screenHeight = NSScreen.screens.first?.frame.height ?? 0
        CGWarpMouseCursorPosition(CGPoint(x: center.x, y: screenHeight - center.y))
        CGAssociateMouseAndMouseCursorPosition(0)
        NSCursor.hide()
    }

    func releaseMouse() {
        guard isCaptured else { return }
        isCaptured = false
        CGAssociateMouseAndMouseCursorPosition(1)
        NSCursor.unhide()
    }

    private func press(_ button: Int) {
        if !isCaptured, session.isControlling { captureMouse() } else { session.buttonDown(button) }
    }

    private func turn(_ event: NSEvent) {
        if isCaptured { session.look(x: event.deltaX, y: event.deltaY) }
    }

    override func mouseDown(with event: NSEvent) { press(event.modifierFlags.contains(.control) && !isCaptured ? 1 : 0) }
    override func mouseUp(with event: NSEvent) { session.buttonUp(0) }
    override func rightMouseDown(with event: NSEvent) { press(1) }
    override func rightMouseUp(with event: NSEvent) { session.buttonUp(1) }
    override func otherMouseDown(with event: NSEvent) { press(2) }
    override func otherMouseUp(with event: NSEvent) { session.buttonUp(2) }
    override func mouseMoved(with event: NSEvent) { turn(event) }
    override func mouseDragged(with event: NSEvent) { turn(event) }
    override func rightMouseDragged(with event: NSEvent) { turn(event) }
    override func scrollWheel(with event: NSEvent) {
        session.scroll(event.scrollingDeltaY, isExact: event.hasPreciseScrollingDeltas)
    }

    // MARK: Keyboard

    override func keyDown(with event: NSEvent) {
        if !event.isARepeat { session.keyDown(event.keyCode) }
    }

    override func keyUp(with event: NSEvent) { session.keyUp(event.keyCode) }
    override func flagsChanged(with event: NSEvent) {
        guard let (code, isDown) = GameKey.modifier(event) else { return }
        isDown ? session.keyDown(code) : session.keyUp(code)
    }
}

struct GameViewHolder: NSViewRepresentable {
    let session: GameSession
    func makeNSView(context: Context) -> GameView { GameView(session: session) }
    func updateNSView(_ view: GameView, context: Context) {}
    static func dismantleNSView(_ view: GameView, coordinator: ()) { view.releaseMouse() }
}
