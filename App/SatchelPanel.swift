import GameCore
import GameNet
import GameRender
import SwiftUI

struct ItemPicture: View {
    let item: Item
    private static var pictures: [Item: CGImage] = [:]

    private var picture: CGImage? {
        if let known = Self.pictures[item] { return known }
        let new = ItemIcon.image(for: item)
        Self.pictures[item] = new
        return new
    }

    var body: some View {
        if let picture { Image(decorative: picture, scale: 2).resizable().scaledToFit() }
    }
}

/// One item with its quantity and the condition of the tool.
struct StackView: View {
    let stack: ItemStack

    var body: some View {
        ItemPicture(item: stack.item)
            .padding(5)
            .overlay(alignment: .bottomTrailing) {
                if stack.count > 1 {
                    Text("\(stack.count)")
                        .font(.system(size: 13, weight: .heavy))
                        .foregroundStyle(.white)
                        .shadow(color: .black, radius: 1.5)
                        .padding(2)
                }
            }
            .overlay(alignment: .bottom) {
                if let tool = stack.tool, stack.wear > 0 {
                    let part = 1 - Double(stack.wear) / Double(tool.durability)
                    Rectangle().fill(part > 0.3 ? Color(hex: 0x6FAE9F) : Color(hex: 0xE0604C))
                        .frame(width: 32 * part, height: 3).frame(width: 32, alignment: .leading)
                        .background(.black.opacity(0.5), in: .rect(cornerRadius: 3))
                }
            }
    }
}

/// The satchel, the open chest, and the recipes.
struct SatchelPanel: View {
    let session: GameSession
    @State var label = HoverLabel()
    @State private var source: ItemPlace?
    @State private var search = ""
    @State private var showsOnlyPossible = false

    private let grid = Array(repeating: GridItem(.fixed(48), spacing: 6), count: 8)

    var body: some View {
        HStack(alignment: .top, spacing: 24) {
            VStack(alignment: .leading, spacing: 12) {
                if let chest = session.chest {
                    title("Chest")
                    places(chest, range: chest.slots.indices, isInChest: true)
                }
                title("Satchel")
                places(session.satchel, range: Satchel.barCount..<Satchel.playerCount, isInChest: false)
                Text("Bar").font(.callout).opacity(0.7)
                places(session.satchel, range: 0..<Satchel.barCount, isInChest: false)
                HStack {
                    Text(source == nil ? "Click an item, and then click its new place." : "Hold Option to move one half.")
                        .font(.caption).opacity(0.7)
                    Spacer()
                    Button("Drop") {
                        if let source, !source.isInChest, let stack = session.satchel.slots[Int(source.slot)] {
                            session.client.dropItem(slot: Int(source.slot), count: stack.count)
                        }
                        source = nil
                    }
                    .buttonStyle(GameButtonStyle())
                    .disabled(source == nil || source?.isInChest == true)
                }
            }
            .frame(width: 430)
            if session.chest == nil { recipes }
        }
        .fixedSize()
        .panel()
        .showsItemNames(label)
        .onExitCommand { session.closePanel() }
    }

    private func title(_ text: String) -> some View {
        Text(text).font(.system(.title2, weight: .bold))
    }

    private func places(_ satchel: Satchel, range: Range<Int>, isInChest: Bool) -> some View {
        LazyVGrid(columns: grid, spacing: 6) {
            ForEach(range, id: \.self) { index in
                let place = ItemPlace(isInChest: isInChest, slot: index), stack = satchel.slots[index]
                Button { select(place, stack) } label: {
                    ZStack {
                        RoundedRectangle(cornerRadius: 3).fill(Color.mist.opacity(source == place ? 0.3 : 0.09))
                        if let stack { StackView(stack: stack) }
                    }
                    .frame(width: 48, height: 48)
                    .overlay(RoundedRectangle(cornerRadius: 3).strokeBorder(source == place ? Color.amber : .clear, lineWidth: 2))
                }
                .buttonStyle(.plain)
                .itemName(stack)
                .accessibilityLabel(stack.map { "\($0.count) \($0.title)" } ?? "Empty place")
            }
        }
    }

    private func select(_ place: ItemPlace, _ stack: ItemStack?) {
        guard let from = source else {
            if stack != nil { source = place }
            return
        }
        source = nil
        let origin = from.isInChest ? session.chest : session.satchel
        guard from != place, let moved = origin?.slots[Int(from.slot)] else { return }
        let half = NSEvent.modifierFlags.contains(.option) ? max(moved.count / 2, 1) : moved.count
        session.client.moveItem(from: from, to: place, count: half)
    }

    private var visibleRecipes: [Recipe] {
        Recipe.all.filter { recipe in
            (search.isEmpty || recipe.result.item.name.localizedCaseInsensitiveContains(search))
                && (!showsOnlyPossible || (session.stations.contains(recipe.station) && session.satchel.canMake(recipe)))
        }
    }

    private var recipes: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                title("Recipes")
                Spacer()
                Toggle("Ready now", isOn: $showsOnlyPossible).toggleStyle(SquareToggleStyle(fillsWidth: false)).font(.callout)
            }
            TextField("Search", text: $search).textFieldStyle(.plain)
                .padding(.horizontal, 14).padding(.vertical, 8).background(.black.opacity(0.3), in: .rect(cornerRadius: 3))
            ScrollView {
                LazyVStack(spacing: 7) {
                    ForEach(visibleRecipes) { recipe in RecipeRow(session: session, recipe: recipe) }
                }
            }
            .frame(height: 330)
        }
        .frame(width: 380)
    }
}

private struct RecipeRow: View {
    let session: GameSession
    let recipe: Recipe

    var body: some View {
        let hasStation = session.stations.contains(recipe.station)
        let isReady = hasStation && session.satchel.canMake(recipe)
        HStack(spacing: 10) {
            StackView(stack: recipe.result).frame(width: 42, height: 42).itemName(recipe.result)
            VStack(alignment: .leading, spacing: 2) {
                Text(recipe.result.item.name).font(.system(.callout, weight: .bold))
                ForEach(Array(recipe.ingredients.enumerated()), id: \.offset) { _, part in
                    let amount = session.satchel.count(of: part)
                    Text("\(part.name) \(min(amount, 99))/\(part.count)").font(.caption)
                        .foregroundStyle(amount >= Int(part.count) ? Color.mist.opacity(0.75) : Color(hex: 0xF08A70))
                }
                if !hasStation, let block = recipe.station.block {
                    Text("Stand near a \(BlockDefinition.of(block).name)").font(.caption).foregroundStyle(Color(hex: 0xF08A70))
                }
            }
            Spacer()
            Button("Make") { session.make(recipe) }.buttonStyle(GameButtonStyle(isMain: isReady)).disabled(!isReady)
        }
        .padding(8)
        .background(Color.mist.opacity(0.07), in: .rect(cornerRadius: 3))
    }
}

/// The health, the energy, and the air of the player.
struct VitalsView: View {
    let vitals: Vitals

    var body: some View {
        HStack(spacing: 10) {
            gauge("flame.fill", vitals.health / Vitals.limit, Color(hex: 0xF2A33A), "Health")
            gauge("leaf.fill", vitals.energy / Vitals.limit, Color(hex: 0x7DBB6A), "Energy")
            if vitals.air < Vitals.airLimit - 0.2 {
                gauge("bubbles.and.sparkles.fill", vitals.air / Vitals.airLimit, Color(hex: 0x6CC5E0), "Air")
            }
        }
    }

    private func gauge(_ symbol: String, _ part: Float, _ color: Color, _ name: String) -> some View {
        HStack(spacing: 6) {
            Image(systemName: symbol).foregroundStyle(part < 0.25 ? Color(hex: 0xE0604C) : color)
            ZStack(alignment: .leading) {
                Rectangle().fill(.black.opacity(0.45))
                Rectangle().fill(part < 0.25 ? Color(hex: 0xE0604C) : color).frame(width: max(CGFloat(part) * 128, 4))
            }
            .frame(width: 128, height: 9)
        }
        .padding(.horizontal, 11).padding(.vertical, 6)
        .background(Color.night.opacity(0.72), in: .rect(cornerRadius: 3))
        .animation(.easeOut(duration: 0.2), value: part)
        .accessibilityElement().accessibilityLabel("\(name) \(Int(part * 100)) percent")
    }
}

struct FaintPanel: View {
    let session: GameSession
    let reason: String

    var body: some View {
        ZStack {
            Color.night.opacity(0.55).ignoresSafeArea()
            VStack(spacing: 14) {
                Text("You need a rest").font(.system(.largeTitle, weight: .bold))
                Text(reason).opacity(0.8)
                Button("Wake Up") { session.wakeUp() }.buttonStyle(GameButtonStyle(isMain: true)).keyboardShortcut(.defaultAction)
            }
            .panel()
        }
    }
}
