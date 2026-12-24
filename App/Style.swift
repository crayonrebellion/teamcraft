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

/// The dark, round surface behind menus.
struct PanelBackground: ViewModifier {
    func body(content: Content) -> some View {
        content
            .padding(24)
            .background(Color.night.opacity(0.88), in: .rect(cornerRadius: 26))
            .overlay(RoundedRectangle(cornerRadius: 26).strokeBorder(Color.mist.opacity(0.14)))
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
                .font(.system(.body, design: .rounded, weight: .semibold))
                .padding(.horizontal, 18)
                .padding(.vertical, 10)
                .frame(minWidth: 44)
                .foregroundStyle(isMain ? Color.night : Color.mist)
                .background(isMain ? Color.amber : Color.mist.opacity(0.13), in: .capsule)
                .brightness(isHovered && isEnabled ? 0.08 : 0)
                .scaleEffect(configuration.isPressed ? 0.97 : 1)
                .opacity(isEnabled ? 1 : 0.45)
                .contentShape(.capsule)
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
