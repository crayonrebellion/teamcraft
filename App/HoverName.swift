import GameCore
import SwiftUI

/// The name of the item below the mouse pointer. A panel has one label for all its items.
@Observable
final class HoverLabel {
    fileprivate(set) var stack: ItemStack?
    fileprivate(set) var place = CGPoint.zero
    @ObservationIgnored fileprivate var owner: UUID?

    /// The self-test uses this function, because a picture has no mouse pointer.
    func show(_ stack: ItemStack, at place: CGPoint) { (self.stack, self.place) = (stack, place) }
}

struct HoverLabelView: View {
    let stack: ItemStack

    private var detail: String? {
        if let tool = stack.tool {
            let uses = "\(tool.durability - min(stack.wear, tool.durability)) uses left"
            return tool.kind == .shears ? uses : "\(String(format: "%.1f", tool.damage)) damage, \(uses)"
        }
        if let armor = stack.item.armor {
            return "Stops \(Int((armor.protection * 100).rounded())) percent of the damage, \(armor.durability - min(stack.wear, armor.durability)) uses left"
        }
        if let level = stack.item.petArmor { return "For a wolf, cat, horse, or dragon. \(String(format: "%.1f", PetArmor.strength(level: level))) times stronger" }
        if stack.item == .thing(.nameTag) { return stack.label == nil ? "Write a name on it at a workbench." : "Right-click your pet to give it this name." }
        if stack.item == .thing(.leash) { return "Right-click an animal to lead it. Right-click a fence to tie it there." }
        if stack.item == .thing(.honeycomb) { return "Food. It wakes up a pet without health, and two dragons with it have a baby." }
        if let food = stack.item.food { return "Food, \(Int(food)) energy" }
        return stack.item.isForMouth ? "Drink" : nil
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 1) {
            Text(stack.title).font(.system(.callout, weight: .bold)).foregroundStyle(.white)
            if let detail { Text(detail).font(.caption).foregroundStyle(Color.mist.opacity(0.85)) }
        }
        .padding(.horizontal, 10).padding(.vertical, 5)
        .background(Color(hex: 0x0B141B), in: .rect(cornerRadius: 3))
        .overlay(Rectangle().strokeBorder(Color.amber, lineWidth: 1.5))
        .fixedSize()
        .allowsHitTesting(false)
    }
}

private struct HoverArea: ViewModifier {
    let label: HoverLabel

    func body(content: Content) -> some View {
        content
            .environment(label)
            .coordinateSpace(.named("items"))
            .overlay(alignment: .topLeading) {
                if let stack = label.stack {
                    HoverLabelView(stack: stack).offset(x: label.place.x + 16, y: label.place.y - 44)
                }
            }
    }
}

private struct HoverName: ViewModifier {
    let stack: ItemStack?
    @Environment(HoverLabel.self) private var label: HoverLabel?
    @State private var id = UUID()

    func body(content: Content) -> some View {
        content
            .contentShape(.rect)
            .onContinuousHover(coordinateSpace: .named("items")) { phase in
                guard let label else { return }
                switch phase {
                case .active(let place):
                    label.owner = id
                    if label.stack != stack { label.stack = stack }
                    label.place = place
                case .ended: hide()
                }
            }
            // The item below the pointer can change without a move of the mouse.
            .onChange(of: stack) { if label?.owner == id { label?.stack = stack } }
            .onDisappear(perform: hide)
    }

    private func hide() {
        guard label?.owner == id else { return }
        label?.owner = nil
        label?.stack = nil
    }
}

extension View {
    /// Shows the item names in this panel.
    func showsItemNames(_ label: HoverLabel) -> some View { modifier(HoverArea(label: label)) }
    /// Shows the name of this item when the mouse pointer is on it.
    func itemName(_ stack: ItemStack?) -> some View { modifier(HoverName(stack: stack)) }
}
