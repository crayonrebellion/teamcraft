import GameCore
import GameRender
import SwiftUI

extension Color {
    init(hex: UInt32) {
        self.init(red: Double((hex >> 16) & 255) / 255, green: Double((hex >> 8) & 255) / 255, blue: Double(hex & 255) / 255)
    }

    static let amber = Color(hex: 0xF2B04A)
    static let night = Color(hex: 0x10232B)
    static let mist = Color(hex: 0xD7E8E6)

    static func explorer(_ number: Int) -> Color { Color(hex: Explorer.colors[abs(number) % Explorer.colors.count]) }
}

/// The dark surface behind menus.
struct PanelBackground: ViewModifier {
    func body(content: Content) -> some View {
        content
            .padding(24)
            .background(Color.night.opacity(0.88), in: .rect(cornerRadius: 3))
            .overlay(RoundedRectangle(cornerRadius: 3).strokeBorder(Color.mist.opacity(0.14)))
            .foregroundStyle(Color.mist)
    }
}

extension View {
    func panel() -> some View { modifier(PanelBackground()) }
}

struct GameButtonStyle: ButtonStyle {
    var isMain = false

    func makeBody(configuration: Configuration) -> some View { Label(configuration: configuration, isMain: isMain) }

    private struct Label: View {
        let configuration: Configuration
        let isMain: Bool
        @Environment(\.isEnabled) private var isEnabled
        @State private var isHovered = false

        var body: some View {
            configuration.label
                .font(.system(.body, weight: .semibold))
                .padding(.horizontal, 18)
                .padding(.vertical, 10)
                .frame(minWidth: 44)
                .foregroundStyle(isMain ? Color.night : Color.mist)
                .background(isMain ? Color.amber : Color.mist.opacity(0.13), in: .rect(cornerRadius: 3))
                .brightness(isHovered && isEnabled ? 0.08 : 0)
                .scaleEffect(configuration.isPressed ? 0.97 : 1)
                .opacity(isEnabled ? 1 : 0.45)
                .contentShape(.rect)
                .onHover { isHovered = $0 }
        }
    }
}

struct BlockPicture: View {
    let kind: BlockKind
    private static var pictures: [BlockKind: CGImage] = [:]

    private var picture: CGImage? {
        if let known = Self.pictures[kind] { return known }
        let new = BlockIcon.image(for: kind)
        Self.pictures[kind] = new
        return new
    }

    var body: some View {
        if let picture { Image(decorative: picture, scale: 2).resizable().scaledToFit() }
    }
}

/// A switch from squares. The complete game has a square style.
struct SquareToggleStyle: ToggleStyle {
    var fillsWidth = true

    func makeBody(configuration: Configuration) -> some View {
        Button { configuration.isOn.toggle() } label: {
            HStack(spacing: 12) {
                configuration.label
                if fillsWidth { Spacer(minLength: 0) }
                ZStack(alignment: configuration.isOn ? .trailing : .leading) {
                    Rectangle().fill(configuration.isOn ? Color.amber : Color.mist.opacity(0.18)).frame(width: 40, height: 20)
                    Rectangle().fill(configuration.isOn ? Color.night : Color.mist).frame(width: 14, height: 14).padding(3)
                }
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .animation(.snappy(duration: 0.12), value: configuration.isOn)
        .accessibilityRepresentation { Toggle(isOn: configuration.$isOn) { configuration.label } }
    }
}

/// A slider from squares.
struct SquareSlider: View {
    @Binding var value: Double
    let range: ClosedRange<Double>
    var step: Double?

    var body: some View {
        GeometryReader { area in
            let part = (value - range.lowerBound) / (range.upperBound - range.lowerBound), width = area.size.width - 14
            ZStack(alignment: .leading) {
                Rectangle().fill(Color.mist.opacity(0.18)).frame(height: 6)
                Rectangle().fill(Color.amber).frame(width: 7 + width * part, height: 6)
                Rectangle().fill(Color.mist).frame(width: 14, height: 18).offset(x: width * part)
            }
            .frame(height: area.size.height)
            .contentShape(.rect)
            .gesture(DragGesture(minimumDistance: 0).onChanged { drag in
                let new = range.lowerBound + min(max((drag.location.x - 7) / width, 0), 1) * (range.upperBound - range.lowerBound)
                value = step.map { (new / $0).rounded() * $0 } ?? new
            })
        }
        .frame(height: 20)
        .accessibilityRepresentation { Slider(value: $value, in: range) }
    }
}
