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
                if stack.durability > 0, stack.wear > 0 {
                    let part = 1 - Double(stack.wear) / Double(stack.durability)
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
    @State private var drag: Drag?
    @State private var frames = Frames()
    @State private var search = ""
    @State private var showsOnlyPossible = false
    /// The place in the satchel of the tag that gets a name.
    @State var tagSlot: Int?
    @State var tagName = ""
    @FocusState private var writesName: Bool

    /// The place for a name tag at the workbench. The tag stays in the satchel until it has a name.
    private static let tagPlace = ItemPlace(slot: 250)

    /// The item that the player moves with the mouse, and its position.
    private struct Drag { let from: ItemPlace, stack: ItemStack; var point: CGPoint }
    /// The positions of all places in the panel. A change of a position does not draw the panel again.
    private final class Frames { var places: [ItemPlace: CGRect] = [:] }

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
                if session.chest == nil { armor }
                if session.chest == nil, session.stations.contains(.workbench) { nameTag }
                HStack {
                    Text(source == nil && drag == nil ? "Drag an item to its new place. You can also click the item, and then click the place." : "Hold Option to move one half.")
                        .font(.caption).opacity(0.7)
                    Spacer()
                    Button("Drop") {
                        if let source, !source.isInChest, source.armorPart == nil, let stack = session.satchel.slots[Int(source.slot)] {
                            session.client.dropItem(slot: Int(source.slot), count: stack.count)
                        }
                        source = nil
                    }
                    .buttonStyle(GameButtonStyle())
                    .disabled(source == nil || source?.isInChest == true || source?.armorPart != nil)
                }
            }
            .frame(width: 430)
            if session.chest == nil { recipes }
        }
        .fixedSize()
        .overlay(alignment: .topLeading) {
            if let drag {
                GeometryReader { area in
                    let origin = area.frame(in: .named("items")).origin
                    StackView(stack: drag.stack).frame(width: 48, height: 48)
                        .position(x: drag.point.x - origin.x, y: drag.point.y - origin.y)
                }
                .allowsHitTesting(false)
            }
        }
        .panel()
        .showsItemNames(label)
        .onExitCommand { session.closePanel() }
    }

    /// The four places for the armor of the player.
    private var armor: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("Armor").font(.callout).opacity(0.7)
            HStack(spacing: 6) {
                ForEach(ArmorInfo.Part.allCases, id: \.self) { part in
                    place(.armor(part), session.armor.slots[part.rawValue], hint: ["Helmet", "Vest", "Leg guards", "Boots"][part.rawValue])
                }
                Text("It stops \(Int((session.armor.protection * 100).rounded())) percent of the damage.").font(.caption).opacity(0.7).padding(.leading, 6)
            }
        }
    }

    /// The tag that the player put in the workbench.
    private var tag: ItemStack? {
        guard let tagSlot, let stack = session.satchel.slots[tagSlot], stack.item == .thing(.nameTag) else { return nil }
        return stack
    }

    /// The place for a name tag, with a text field for the name.
    private var nameTag: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("Name tag").font(.callout).opacity(0.7)
            HStack(spacing: 8) {
                place(Self.tagPlace, tag, hint: "Tag")
                if tag != nil {
                    NameField(name: $tagName).focused($writesName).onSubmit(writeName)
                    Button("Write Name", action: writeName).buttonStyle(GameButtonStyle(isMain: true)).disabled(ItemStack.nameTag(tagName) == nil)
                } else {
                    Text("Put a name tag here to write a name on it.").font(.caption).opacity(0.7)
                }
            }
        }
    }

    private func writeName() {
        guard let tagSlot, tag != nil, ItemStack.nameTag(tagName) != nil else { return }
        session.writeName(slot: tagSlot, tagName)
        self.tagSlot = nil
        tagName = ""
    }

    private func title(_ text: String) -> some View {
        Text(text).font(.system(.title2, weight: .bold))
    }

    private func places(_ satchel: Satchel, range: Range<Int>, isInChest: Bool) -> some View {
        LazyVGrid(columns: grid, spacing: 6) {
            ForEach(range, id: \.self) { index in
                place(ItemPlace(isInChest: isInChest, slot: index), satchel.slots[index])
            }
        }
    }

    private func place(_ place: ItemPlace, _ stack: ItemStack?, hint: String? = nil) -> some View {
        let isSource = source == place || drag?.from == place, isGoal = drag.map { goal(at: $0.point) == place } ?? false
        return ZStack {
            RoundedRectangle(cornerRadius: 3).fill(Color.mist.opacity(isSource || isGoal ? 0.3 : 0.09))
            if let stack { StackView(stack: stack).opacity(drag?.from == place ? 0.3 : 1) }
            else if let hint { Text(hint).font(.system(size: 9)).multilineTextAlignment(.center).opacity(0.5) }
        }
        .frame(width: 48, height: 48)
        .overlay(RoundedRectangle(cornerRadius: 3).strokeBorder(isSource || isGoal ? Color.amber : .clear, lineWidth: 2))
        .itemName(stack)
        .onGeometryChange(for: CGRect.self) { $0.frame(in: .named("items")) } action: { frames.places[place] = $0 }
        .gesture(DragGesture(minimumDistance: 0, coordinateSpace: .named("items"))
            .onChanged { value in
                if drag != nil { drag!.point = value.location }
                else if let stack, max(abs(value.translation.width), abs(value.translation.height)) > 5 {
                    source = nil
                    drag = Drag(from: place, stack: stack, point: value.location)
                }
            }
            .onEnded { value in
                // A press without a move is a click.
                guard let from = drag?.from else { return select(place, stack) }
                drag = nil
                if let to = goal(at: value.location) { move(from, to) }
            })
        .accessibilityElement()
        .accessibilityLabel(stack.map { "\($0.count) \($0.title)" } ?? hint ?? "Empty place")
        .accessibilityAddTraits(.isButton)
        .accessibilityAction { select(place, stack) }
    }

    private func goal(at point: CGPoint) -> ItemPlace? {
        frames.places.first { ($0.key != Self.tagPlace || session.chest == nil && session.stations.contains(.workbench)) && $0.value.insetBy(dx: -3, dy: -3).contains(point) && ($0.key.isInChest ? session.chest != nil : $0.key.armorPart == nil || session.chest == nil) }?.key
    }

    private func select(_ place: ItemPlace, _ stack: ItemStack?) {
        guard let from = source else {
            // A click on the tag in the workbench takes it back.
            if place == Self.tagPlace { tagSlot = nil } else if stack != nil { source = place }
            return
        }
        source = nil
        move(from, place)
    }

    private func move(_ from: ItemPlace, _ place: ItemPlace) {
        if from == Self.tagPlace { return tagSlot = nil }
        if place == Self.tagPlace {
            guard !from.isInChest, from.armorPart == nil, session.satchel.slots[Int(from.slot)]?.item == .thing(.nameTag) else { return }
            tagSlot = Int(from.slot)
            return writesName = true
        }
        let origin = from.armorPart != nil ? session.armor : from.isInChest ? session.chest : session.satchel
        guard from != place, let moved = origin?.slots[from.armorPart?.rawValue ?? Int(from.slot)] else { return }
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
