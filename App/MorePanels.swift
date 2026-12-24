import AppKit
import GameCore
import GameNet
import SwiftUI

/// The strength of the Tide Warden.
struct WardenBar: View {
    let strength: Double

    var body: some View {
        VStack(spacing: 5) {
            Text("Tide Warden").font(.system(.title3, weight: .bold)).foregroundStyle(.white).shadow(color: .black, radius: 2)
            ZStack(alignment: .leading) {
                Rectangle().fill(.black.opacity(0.55))
                Rectangle().fill(Color(hex: 0x3FC9C4)).frame(width: max(400 * strength, 3))
            }
            .frame(width: 400, height: 12)
            .overlay(Rectangle().strokeBorder(Color.mist.opacity(0.5), lineWidth: 1.5))
        }
        .animation(.easeOut(duration: 0.2), value: strength)
        .accessibilityElement().accessibilityLabel("Tide Warden, \(Int(strength * 100)) percent")
    }
}

/// The glimmer points and the effects of the drinks.
struct MagicStatus: View {
    let session: GameSession

    var body: some View {
        VStack(alignment: .trailing, spacing: 6) {
            HStack(spacing: 7) {
                Rectangle().fill(Color(hex: 0x9FC4FF)).frame(width: 11, height: 11).rotationEffect(.degrees(45))
                Text("\(session.glimmer)").bold().monospacedDigit()
            }
            .padding(.horizontal, 11).padding(.vertical, 6)
            .background(Color.night.opacity(0.72), in: .rect(cornerRadius: 3))
            .accessibilityElement().accessibilityLabel("\(session.glimmer) glimmer points")
            ForEach(session.effects.sorted { $0.key.rawValue < $1.key.rawValue }, id: \.key) { effect, seconds in
                HStack(spacing: 8) {
                    Text(effect.name).bold()
                    Text("\(seconds / 60):\(String(format: "%02d", seconds % 60))").monospacedDigit().opacity(0.8)
                }
                .font(.callout)
                .padding(.horizontal, 10).padding(.vertical, 5)
                .background(Color.night.opacity(0.72), in: .rect(cornerRadius: 3))
            }
        }
        .foregroundStyle(Color.mist)
    }
}

/// The rune table: the player selects a tool and then a rune.
struct RunePanel: View {
    let session: GameSession
    @State private var slot: Int?
    @State private var label = HoverLabel()

    private var tools: [(slot: Int, stack: ItemStack)] {
        session.satchel.slots.enumerated().compactMap { index, stack in stack.flatMap { $0.item.tool == nil ? nil : (index, $0) } }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack {
                Text("Rune table").font(.system(.title, weight: .bold))
                Spacer()
                Text("\(session.glimmer) glimmer").bold().foregroundStyle(Color(hex: 0x9FC4FF))
            }
            if tools.isEmpty { Text("Bring a tool or a blade in your satchel.").opacity(0.8) }
            HStack(spacing: 6) {
                ForEach(tools.prefix(9), id: \.slot) { tool in
                    Button { slot = tool.slot } label: {
                        StackView(stack: tool.stack).frame(width: 50, height: 50)
                            .background(Color.mist.opacity(slot == tool.slot ? 0.3 : 0.09), in: .rect(cornerRadius: 3))
                            .overlay(Rectangle().strokeBorder(slot == tool.slot ? Color.amber : .clear, lineWidth: 2))
                    }
                    .buttonStyle(.plain)
                    .itemName(tool.stack)
                }
            }
            if let slot, let stack = session.satchel.slots[slot], let info = stack.item.tool {
                Text(stack.title).font(.system(.headline)).foregroundStyle(Color.amber)
                ForEach(Rune.allCases.filter { $0.fits(info) }, id: \.self) { rune in row(rune, stack, slot) }
            } else if !tools.isEmpty {
                Text("Select a tool.").opacity(0.8)
            }
            Text("You get glimmer when you dig ore, win against creatures, and harvest grain.").font(.callout).opacity(0.7)
        }
        .frame(width: 520)
        .fixedSize()
        .panel()
        .showsItemNames(label)
        .onAppear { slot = tools.first?.slot }
        .onExitCommand { session.closePanel() }
    }

    private func row(_ rune: Rune, _ stack: ItemStack, _ slot: Int) -> some View {
        let level = stack.rune == rune ? stack.runeLevel + 1 : 1, price = Rune.price(level: level)
        let isReady = level <= 3 && session.glimmer >= price.glimmer && session.satchel.count(of: price.items) >= Int(price.items.count)
        return HStack {
            VStack(alignment: .leading, spacing: 2) {
                Text("\(rune.name) \(min(level, 3))").bold()
                Text(rune.about).font(.callout).opacity(0.8)
                Text(level > 3 ? "This rune has the highest level." : "\(price.glimmer) glimmer, \(price.items.count) \(price.items.name)")
                    .font(.caption).foregroundStyle(isReady || level > 3 ? Color.mist.opacity(0.75) : Color(hex: 0xF08A70))
            }
            Spacer()
            Button("Engrave") { session.engrave(slot: slot, rune: rune) }.buttonStyle(GameButtonStyle(isMain: isReady)).disabled(!isReady)
        }
        .padding(9)
        .background(Color.mist.opacity(0.07), in: .rect(cornerRadius: 3))
    }
}

extension ItemStack {
    /// The name of the item and of its rune.
    var title: String {
        if let label { return "\(item.name): \(label)" }
        return rune.map { "\(item.name), \($0.name) \(runeLevel)" } ?? item.name
    }
}

/// The rules that only the host can change.
struct HostOptions: View {
    let host: GameHost
    let session: GameSession
    @State private var isPeaceful = false
    @State private var hurtsPlayers = false
    @State private var keepsItems = true
    @State private var isGuarded = false
    @State private var isReady = false

    private var place: BlockPosition {
        let p = session.body.position
        return BlockPosition(x: Int32(p.x.rounded(.down)), y: Int32(p.y.rounded(.down)), z: Int32(p.z.rounded(.down)))
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 9) {
            Text("Host options").font(.system(.headline)).foregroundStyle(Color.amber)
            if !session.isCreative {
                Toggle("Peaceful world", isOn: $isPeaceful)
                Toggle("Players can hurt each other", isOn: $hurtsPlayers)
                Toggle("Keep items after a rest", isOn: $keepsItems)
            }
            Toggle("Guard this area", isOn: $isGuarded)
            Text("In a guarded area, only you can change blocks and open chests. It goes \(WorldSettings.guardDistance) blocks to each side.")
                .font(.caption).opacity(0.7).frame(maxWidth: .infinity, alignment: .leading).fixedSize(horizontal: false, vertical: true)
        }
        .frame(width: 270)
        .toggleStyle(SquareToggleStyle())
        .disabled(!isReady)
        .task {
            let settings = await host.settings
            (isPeaceful, hurtsPlayers, keepsItems) = (settings.isPeaceful, settings.hurtsPlayers, settings.keepsItems)
            isGuarded = await host.isGuarded(place)
            isReady = true
        }
        .onChange(of: isPeaceful) { _, new in change { await $0.setPeaceful(new) } }
        .onChange(of: hurtsPlayers) { _, new in change { await $0.setHurtsPlayers(new) } }
        .onChange(of: keepsItems) { _, new in change { await $0.setKeepsItems(new) } }
        .onChange(of: isGuarded) { _, new in
            let place = place
            change { if await $0.isGuarded(place) != new { await $0.toggleGuard(at: place) } }
        }
    }

    private func change(_ action: @escaping @Sendable (GameHost) async -> Void) {
        guard isReady else { return }
        let host = host
        Task { await action(host) }
    }
}

/// The settings of this Mac: sound, view, mouse, and keys.
struct SettingsPanel: View {
    @Bindable var settings = Settings.shared
    let close: () -> Void
    @State private var waiting: GameAction?
    @State private var monitor: Any?

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text("Settings").font(.system(.title, weight: .bold))
            HStack(alignment: .top, spacing: 34) {
                VStack(alignment: .leading, spacing: 13) {
                    slider("Sounds", $settings.soundVolume, 0...1)
                    slider("Music", $settings.musicVolume, 0...1)
                    slider("Mouse speed", $settings.lookSpeed, 0.3...2.5)
                    Toggle("Reverse up and down", isOn: $settings.isLookReversed)
                    Toggle("Show the guide", isOn: $settings.showsGuide)
                    VStack(alignment: .leading, spacing: 6) {
                        Text("View distance: \(settings.viewColumns * 32) blocks")
                        SquareSlider(value: Binding(get: { Double(settings.viewColumns) }, set: { settings.viewColumns = Int($0.rounded()) }), range: 4...8, step: 1)
                        Text("Select a smaller distance on a slow Mac.").font(.caption).opacity(0.7)
                    }
                    Text("Controller: the left stick moves, the right stick turns. The triggers dig and build. A jumps, X opens the satchel, and Y opens the map.")
                        .font(.caption).opacity(0.7).fixedSize(horizontal: false, vertical: true)
                }
                .frame(width: 260)
                VStack(spacing: 5) {
                    ForEach(GameAction.allCases) { action in
                        HStack {
                            Text(action.name)
                            Spacer()
                            Button(waiting == action ? "Press a key" : settings.name(action)) { listen(for: action) }
                                .font(.callout.bold())
                                .buttonStyle(.plain)
                                .frame(width: 110, height: 25)
                                .background(waiting == action ? Color.amber.opacity(0.4) : Color.mist.opacity(0.12), in: .rect(cornerRadius: 3))
                        }
                    }
                }
                .font(.callout)
                .frame(width: 280)
            }
            .toggleStyle(SquareToggleStyle())
            HStack {
                Button("Usual Keys") { settings.resetKeys() }.buttonStyle(GameButtonStyle())
                Spacer()
                Button("Done") { close() }.buttonStyle(GameButtonStyle(isMain: true))
            }
        }
        .fixedSize()
        .panel()
        .onDisappear(perform: stopListening)
    }

    private func slider(_ name: String, _ value: Binding<Double>, _ range: ClosedRange<Double>) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(name)
            SquareSlider(value: value, range: range)
        }
    }

    private func listen(for action: GameAction) {
        stopListening()
        waiting = action
        monitor = NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .flagsChanged]) { event in
            // A modifier key counts when it goes down.
            if event.type == .flagsChanged, GameKey.modifier(event)?.isDown != true { return event }
            if let key = GameKey(event) { settings.set(key, for: action) }
            stopListening()
            return nil
        }
    }

    private func stopListening() {
        if let monitor { NSEvent.removeMonitor(monitor) }
        monitor = nil
        waiting = nil
    }
}

/// The name of a pet in a creative world.
struct PetNamePanel: View {
    let session: GameSession
    @State private var name = ""
    @FocusState private var isActive: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Name of your pet").font(.system(.title, weight: .bold))
            NameField(name: $name).focused($isActive).onSubmit { session.namePet(name) }
            HStack {
                Spacer()
                Button("Cancel") { session.closePanel() }.buttonStyle(GameButtonStyle())
                Button("Give Name") { session.namePet(name) }.buttonStyle(GameButtonStyle(isMain: true)).disabled(ItemStack.nameTag(name) == nil)
            }
        }
        .frame(width: 360)
        .fixedSize()
        .panel()
        .onAppear { isActive = true }
        .onExitCommand { session.closePanel() }
    }
}

/// A text field for a name that fits on a tag.
struct NameField: View {
    @Binding var name: String

    var body: some View {
        TextField("Name", text: $name).textFieldStyle(.plain)
            .padding(.horizontal, 14).padding(.vertical, 8).background(.black.opacity(0.3), in: .rect(cornerRadius: 3))
            .onChange(of: name) { if name.count > ItemStack.labelLimit { name = String(name.prefix(ItemStack.labelLimit)) } }
    }
}

/// The offers of a villager: items for items.
struct TradePanel: View {
    let session: GameSession
    @State private var label = HoverLabel()

    var body: some View {
        if let job = session.trader?.job {
            VStack(alignment: .leading, spacing: 14) {
                Text(job.name).font(.system(.title, weight: .bold))
                Text(job.greeting).foregroundStyle(Color.amber)
                ForEach(session.offers) { offer in row(offer) }
                Text(session.isCreative ? "You can trade in a survival world." : "You give the items on the left, and you get the item on the right. The offers change every \(Trade.period) days.")
                    .font(.callout).opacity(0.7)
            }
            .frame(width: 480)
            .fixedSize()
            .panel()
            .showsItemNames(label)
            .onExitCommand { session.closePanel() }
        }
    }

    private func row(_ offer: Trade) -> some View {
        let isReady = !session.isCreative && session.satchel.canMake(offer.recipe)
        return HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                ForEach(Array(offer.recipe.ingredients.enumerated()), id: \.offset) { _, part in
                    let amount = session.satchel.count(of: part)
                    Text("\(part.count) \(part.name)").bold()
                    Text("You have \(amount)").font(.caption).foregroundStyle(amount >= Int(part.count) ? Color.mist.opacity(0.75) : Color(hex: 0xF08A70))
                }
            }
            .frame(width: 150, alignment: .leading)
            Text("\u{2192}").font(.title2).foregroundStyle(Color.amber)
            StackView(stack: offer.recipe.result).frame(width: 46, height: 46).itemName(offer.recipe.result)
            Text(offer.recipe.result.item.name).bold()
            Spacer()
            Button("Trade") {
                session.sounds.play(.make, session, volume: 0.6)
                if let trader = session.trader { session.client.trade(with: trader.id, offer) }
            }
            .buttonStyle(GameButtonStyle(isMain: isReady)).disabled(!isReady)
        }
        .padding(10)
        .background(Color.mist.opacity(0.07), in: .rect(cornerRadius: 3))
    }
}
