import AppKit
import GameController

/// Reads a game controller. In the world it moves the player. In menus it moves the pointer.
final class Pad {
    static let shared = Pad()

    private weak var model: AppModel?
    private var old: Set<Button> = []
    private var task: Task<Void, Never>?
    /// The part of a point that the pointer did not move yet.
    private var pointerRest = CGPoint.zero

    private enum Button { case a, b, x, y, leftShoulder, rightShoulder, leftTrigger, rightTrigger, menu, leftStick, down }

    static var isConnected: Bool { GCController.current?.extendedGamepad != nil }

    func start(_ model: AppModel) {
        self.model = model
        task = Task { [weak self] in
            while !Task.isCancelled {
                self?.poll(1.0 / 120)
                try? await Task.sleep(for: Pad.isConnected ? .milliseconds(8) : .seconds(1))
            }
        }
    }

    private func poll(_ time: Double) {
        guard let pad = GCController.current?.extendedGamepad, NSApp.isActive else {
            // A controller that stops must not continue to hold a button.
            if !old.isEmpty {
                old = []
                model?.session?.padReset()
            }
            return
        }
        var now: Set<Button> = []
        let inputs: [(Button, GCControllerButtonInput?)] = [
            (.a, pad.buttonA), (.b, pad.buttonB), (.x, pad.buttonX), (.y, pad.buttonY), (.leftShoulder, pad.leftShoulder),
            (.rightShoulder, pad.rightShoulder), (.leftTrigger, pad.leftTrigger), (.rightTrigger, pad.rightTrigger),
            (.menu, pad.buttonMenu), (.leftStick, pad.leftThumbstickButton), (.down, pad.dpad.down),
        ]
        for (button, input) in inputs where input?.isPressed == true { now.insert(button) }
        let pressed = now.subtracting(old), released = old.subtracting(now)
        old = now
        let move = Self.stick(pad.leftThumbstick), look = Self.stick(pad.rightThumbstick)

        guard let session = model?.session, session.isControlling else {
            model?.session?.padReset()
            return movePointer(move, look, pressed, time)
        }
        session.padMove = SIMD2(Float(move.x), Float(move.y))
        if look != .zero { session.look(x: look.x * 1250 * time, y: -look.y * 900 * time) }
        for button in pressed {
            switch button {
            case .a: session.press(.jump)
            case .b: session.press(.sneak)
            case .leftStick: session.press(.run)
            case .x: session.press(.inventory)
            case .y: session.press(.map)
            case .down: session.press(.drop)
            case .leftShoulder: session.changeSlot(-1)
            case .rightShoulder: session.changeSlot(1)
            case .rightTrigger: session.buttonDown(0)
            case .leftTrigger: session.buttonDown(1)
            case .menu: session.panel = .pause
            }
        }
        for button in released {
            switch button {
            case .a: session.release(.jump)
            case .b: session.release(.sneak)
            case .leftStick: session.release(.run)
            case .rightTrigger: session.buttonUp(0)
            case .leftTrigger: session.buttonUp(1)
            default: break
            }
        }
    }

    /// Removes the small values around the center, and gives fine control near it.
    private static func stick(_ pad: GCControllerDirectionPad) -> SIMD2<Double> {
        let value = SIMD2(Double(pad.xAxis.value), Double(pad.yAxis.value)), length = (value * value).sum().squareRoot()
        guard length > 0.14 else { return .zero }
        let strength = min((length - 0.14) / 0.82, 1)
        return value / length * strength * strength
    }

    // MARK: Menus

    private func movePointer(_ move: SIMD2<Double>, _ scroll: SIMD2<Double>, _ pressed: Set<Button>, _ time: Double) {
        guard let window = NSApp.keyWindow, let screen = NSScreen.screens.first else { return }
        if move != .zero {
            let place = NSEvent.mouseLocation
            pointerRest.x += move.x * 900 * time
            pointerRest.y += move.y * 900 * time
            let step = CGPoint(x: pointerRest.x.rounded(.towardZero), y: pointerRest.y.rounded(.towardZero))
            pointerRest = CGPoint(x: pointerRest.x - step.x, y: pointerRest.y - step.y)
            // The pointer stays in the window of the game.
            let x = min(max(place.x + step.x, window.frame.minX + 2), window.frame.maxX - 2)
            let y = min(max(place.y + step.y, window.frame.minY + 2), window.frame.maxY - 2)
            CGWarpMouseCursorPosition(CGPoint(x: x, y: screen.frame.height - y))
        }
        if abs(scroll.y) > 0.05, let event = CGEvent(scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: Int32(scroll.y * 1100 * time), wheel2: 0, wheel3: 0),
           let native = NSEvent(cgEvent: event) {
            window.contentView?.hitTest(window.mouseLocationOutsideOfEventStream)?.scrollWheel(with: native)
        }
        if pressed.contains(.a) { Self.click(window, at: window.mouseLocationOutsideOfEventStream) }
        if pressed.contains(.b) || pressed.contains(.menu) {
            if let session = model?.session { session.faintReason == nil ? session.closePanel() : session.wakeUp() }
        }
    }

    /// Sends a click to a window of this app.
    static func click(_ window: NSWindow, at place: CGPoint) {
        for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
            guard let event = NSEvent.mouseEvent(
                with: type, location: place, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
                context: nil, eventNumber: 0, clickCount: 1, pressure: type == .leftMouseDown ? 1 : 0) else { continue }
            NSApp.postEvent(event, atStart: false)
        }
    }
}
