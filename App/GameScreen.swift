import GameCore
import SwiftUI

struct GameScreen: View {
    @Bindable var session: GameSession
    let model: AppModel

    var body: some View {
        ZStack {
            GameViewHolder(session: session).ignoresSafeArea()
            GameOverlay(session: session, leave: { model.leave() })
        }
        .onChange(of: session.state) { _, state in
            if case .ended(let reason) = state { model.leave(message: reason) }
        }
    }
}

/// All the parts of the screen that are on top of the world.
struct GameOverlay: View {
    @Bindable var session: GameSession
    let leave: () -> Void

    var body: some View {
        ZStack {
            if session.panel == .none || session.panel == .chat { nameTags }
            if session.panel == .none {
                Pointer()
                if let target = session.target { TargetView(target: target).offset(y: 58) }
            }
            if session.panel == .none || session.panel == .chat {
                VStack {
                    ZStack(alignment: .top) {
                        HStack(alignment: .top) {
                            GuideCard(guide: session.guide)
                            Spacer()
                            VStack(alignment: .trailing, spacing: 8) {
                                Text("\(Text(Settings.shared.name(.map)).bold().foregroundStyle(Color.amber))  Map")
                                    .font(.callout).foregroundStyle(Color.mist)
                                    .padding(.horizontal, 12).padding(.vertical, 6)
                                    .background(Color.night.opacity(0.75), in: .rect(cornerRadius: 3))
                                if !session.isCreative { MagicStatus(session: session) }
                            }
                        }
                        if let strength = session.wardenStrength { WardenBar(strength: strength) }
                    }
                    Spacer()
                }
                .padding(20)
                .allowsHitTesting(false)
            }
            // The bar hides when a large panel is open.
            if session.panel == .none || session.panel == .chat { VStack {
                Spacer()
                HStack(alignment: .bottom) {
                    ChatPanel(session: session)
                    Spacer()
                }
                if !session.isCreative { VitalsView(vitals: session.vitals) }
                BlockBar(session: session)
            }
            .padding(20) }
            if session.state == .connecting || session.readyPart < 0.6 { LoadingPanel(part: session.readyPart) }
            switch session.panel {
            case .pause: PausePanel(session: session, leave: leave)
            case .blocks: BlockPanel(session: session)
            case .satchel: SatchelPanel(session: session)
            case .runes: RunePanel(session: session)
            case .map: MapPanel(session: session)
            case .trade: TradePanel(session: session)
            case .petName: PetNamePanel(session: session)
            case .settings: SettingsPanel { session.panel = .pause }
            case .none, .chat: EmptyView()
            }
            if let reason = session.faintReason { FaintPanel(session: session, reason: reason) }
            if let problem = session.saveProblem {
                VStack {
                    Text("The world did not save: \(problem)").padding(12).background(.red.opacity(0.85), in: .rect(cornerRadius: 3))
                    Spacer()
                }
                .padding(20)
            }
        }
    }

    private var nameTags: some View {
        GeometryReader { area in
            ForEach(session.tags) { tag in
                Text(tag.name)
                    .font(.system(tag.isPet ? .caption : .callout, weight: .bold))
                    .padding(.horizontal, tag.isPet ? 7 : 10).padding(.vertical, tag.isPet ? 2 : 3)
                    .foregroundStyle(.white)
                    .background(Color.night.opacity(0.65), in: .rect(cornerRadius: 3))
                    .overlay(Rectangle().strokeBorder(Color.explorer(tag.color), lineWidth: 1.5))
                    .position(x: tag.place.x * area.size.width, y: tag.place.y * area.size.height)
            }
        }
        .ignoresSafeArea()
        .allowsHitTesting(false)
    }
}

/// The name and the health of the animal or the creature in front of the player.
private struct TargetView: View {
    let target: GameSession.Target

    var body: some View {
        VStack(spacing: 4) {
            Text(target.name).font(.system(.callout, weight: .bold)).foregroundStyle(target.health == nil ? Color.amber : .white)
            if let detail = target.detail { Text(detail).font(.caption).foregroundStyle(Color.mist) }
            if let health = target.health {
                ZStack(alignment: .leading) {
                    Rectangle().fill(.black.opacity(0.55))
                    Rectangle().fill(health > 0.35 ? Color(hex: 0x7DBB6A) : Color(hex: 0xE0604C)).frame(width: max(130 * health, 3))
                }
                .frame(width: 130, height: 8)
            }
        }
        .padding(.horizontal, 12).padding(.vertical, 6)
        .background(Color.night.opacity(0.72), in: .rect(cornerRadius: 3))
        .allowsHitTesting(false)
        .accessibilityElement(children: .combine)
    }
}

private struct Pointer: View {
    var body: some View {
        Rectangle().strokeBorder(.white.opacity(0.9), lineWidth: 2).frame(width: 10, height: 10)
            .shadow(color: .black.opacity(0.6), radius: 1.5)
            .ignoresSafeArea()
            .allowsHitTesting(false)
    }
}

private struct BlockBar: View {
    let session: GameSession

    private var hint: String? {
        let key = Settings.shared.name(.sneak)
        if session.mount == .dragon { return "Look where you want to fly. Left button: \(session.breathName ?? "breath"). Press \(key) to leave the dragon" }
        if session.mount != nil { return "Press \(key) to leave the horse" }
        return session.hasCatOnHead ? "Press \(key) to put the cat on the ground" : nil
    }

    var body: some View {
        VStack(spacing: 8) {
            if let hint {
                Text(hint)
                    .font(.callout.bold()).foregroundStyle(Color.amber)
                    .padding(.horizontal, 12).padding(.vertical, 5)
                    .background(Color.night.opacity(0.72), in: .rect(cornerRadius: 3))
            }
            Text(session.bar[session.selectedSlot]?.title ?? " ")
                .font(.system(.callout, weight: .semibold))
                .foregroundStyle(.white)
                .shadow(color: .black.opacity(0.7), radius: 2)
            HStack(spacing: 6) {
                ForEach(session.bar.indices, id: \.self) { index in
                    let isSelected = index == session.selectedSlot
                    ZStack {
                        if let stack = session.bar[index] { StackView(stack: stack) }
                    }
                        .frame(width: 50, height: 50)
                        .background(isSelected ? Color.amber.opacity(0.32) : .white.opacity(0.06), in: .rect(cornerRadius: 3))
                        .overlay(Rectangle().strokeBorder(isSelected ? Color.amber : .clear, lineWidth: 2.5))
                        .scaleEffect(isSelected ? 1.1 : 1)
                }
            }
            .padding(8)
            .background(Color.night.opacity(0.72), in: .rect(cornerRadius: 3))
        }
        .animation(.snappy(duration: 0.15), value: session.selectedSlot)
        .allowsHitTesting(false)
    }
}

private struct ChatPanel: View {
    let session: GameSession
    @State private var text = ""
    @FocusState private var isFocused: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 5) {
            ForEach(Array(session.chat.enumerated()), id: \.offset) { _, line in
                Text("\(Text(line.name.map { $0 + "  " } ?? "").bold().foregroundStyle(Color.amber))\(line.text)")
                    .font(.system(.body))
                    .foregroundStyle(.white)
                    .padding(.horizontal, 12).padding(.vertical, 5)
                    .background(Color.night.opacity(0.62), in: .rect(cornerRadius: 3))
            }
            if session.panel == .chat {
                TextField("Write a message", text: $text)
                    .textFieldStyle(.plain)
                    .font(.system(.body))
                    .padding(.horizontal, 14).padding(.vertical, 9)
                    .background(Color.night.opacity(0.9), in: .rect(cornerRadius: 3))
                    .focused($isFocused)
                    .onAppear { isFocused = true }
                    .onSubmit {
                        session.say(text)
                        text = ""
                    }
                    .onExitCommand { session.panel = .none }
            }
        }
        .frame(width: 380, alignment: .leading)
    }
}

private struct LoadingPanel: View {
    let part: Double

    var body: some View {
        VStack(spacing: 14) {
            Text("The world wakes up").font(.system(.title2, weight: .bold))
            ProgressView(value: min(part / 0.6, 1)).tint(.amber).frame(width: 240)
        }
        .panel()
    }
}

private struct PausePanel: View {
    let session: GameSession
    let leave: () -> Void

    var body: some View {
        VStack(spacing: 16) {
            Text("Rest stop").font(.system(.largeTitle, weight: .bold))
            if let hosting = session.hosting, hosting.listener != nil {
                VStack(spacing: 6) {
                    Text("Family code").opacity(0.75)
                    Text(hosting.code).font(.system(size: 44, weight: .heavy)).foregroundStyle(Color.amber)
                        .textSelection(.enabled)
                    ForEach(localAddresses(), id: \.self) { address in
                        Text(verbatim: "\(address):\(hosting.port)").font(.callout.monospaced()).textSelection(.enabled)
                    }
                }
            }
            HStack(alignment: .top, spacing: 34) {
                Grid(alignment: .leading, horizontalSpacing: 18, verticalSpacing: 4) {
                    let keys = Settings.shared
                    row("\(keys.name(.forward)) \(keys.name(.left)) \(keys.name(.back)) \(keys.name(.right))", "Move")
                    row(keys.name(.jump), "Jump or rise")
                    row(keys.name(.sneak), "Sneak, sink, get off, or put the cat down")
                    row("\(keys.name(.run)), or \(keys.name(.forward)) two times", "Run")
                    if session.isCreative { row("\(keys.name(.fly)), or \(keys.name(.jump)) two times", "Fly") }
                    row("Left button", "Dig, attack, or use the breath of a dragon")
                    row("Right button", "Build, use, feed, ride, trade, or wear armor")
                    row(keys.name(.inventory), session.isCreative ? "Blocks" : "Satchel")
                    row(keys.name(.map), "Map")
                    row(keys.name(.chat), "Chat")
                    if !session.isCreative { row(keys.name(.drop), "Throw one item") }
                }
                .font(.callout)
                if let hosting = session.hosting { HostOptions(host: hosting.host, session: session) }
            }
            HStack {
                Button("Leave the World", action: leave).buttonStyle(GameButtonStyle())
                Button("Settings") { session.panel = .settings }.buttonStyle(GameButtonStyle())
                Button("Continue") { session.panel = .none }.buttonStyle(GameButtonStyle(isMain: true))
            }
            Text("\(session.framesPerSecond) frames each second").font(.caption).opacity(0.6)
        }
        .panel()
    }

    private func row(_ key: String, _ action: String) -> some View {
        GridRow {
            Text(key).bold().foregroundStyle(Color.amber)
            Text(action)
        }
    }
}

private struct BlockPanel: View {
    let session: GameSession
    @State private var search = ""
    @State private var label = HoverLabel()

    /// The items that are useful in a creative world. Most of them are for animals.
    private static let things: [Thing] = [.apple, .bone, .glimmerfin, .honeycomb, .rawPoultry, .grain, .grainSeed, .berries, .stick, .shears, .ironBlade,
                                           .copperPetArmor, .ironPetArmor, .starglassPetArmor, .nameTag, .leash,
                                           .carrot, .potato, .tomato, .corn, .strawberry, .pumpkin, .bakedPotato, .roastedCorn, .vegetableStew, .pumpkinPie, .fruitSalad]

    private var items: [Item] {
        let all = BlockDefinition.all.filter { $0.isBreakable && $0.kind.usualKind == $0.kind }.map(\.kind)
        // The furniture comes before the other blocks.
        let blocks = (all.filter(\.isFurniture) + all.filter { !$0.isFurniture }).map { Item.block($0) }
        return (Self.things.map { .thing($0) } + blocks).filter { search.isEmpty || ItemStack($0).title.localizedCaseInsensitiveContains(search) }
    }

    var body: some View {
        VStack(spacing: 14) {
            HStack {
                Text("Blocks and items").font(.system(.title, weight: .bold))
                Spacer()
                TextField("Search", text: $search).textFieldStyle(.plain)
                    .padding(.horizontal, 14).padding(.vertical, 8)
                    .background(.black.opacity(0.3), in: .rect(cornerRadius: 3)).frame(width: 200)
            }
            ScrollView {
                LazyVGrid(columns: Array(repeating: GridItem(.fixed(86), spacing: 8), count: 6), spacing: 8) {
                    ForEach(items, id: \.self) { item in
                        Button {
                            session.choose(item)
                            session.panel = .none
                        } label: {
                            VStack(spacing: 3) {
                                ItemPicture(item: item).frame(height: 46)
                                Text(ItemStack(item).title).font(.caption2).lineLimit(2, reservesSpace: true)
                                    .multilineTextAlignment(.center)
                            }
                            .padding(6)
                            .frame(width: 86)
                            .background(Color.mist.opacity(0.08), in: .rect(cornerRadius: 3))
                        }
                        .buttonStyle(.plain)
                        .itemName(ItemStack(item))
                    }
                }
            }
            .frame(width: 570, height: 350)
        }
        .fixedSize()
        .panel()
        .showsItemNames(label)
        .onExitCommand { session.panel = .none }
    }
}

/// The addresses of this Mac on the home network.
private func localAddresses() -> [String] {
    var first: UnsafeMutablePointer<ifaddrs>?
    guard getifaddrs(&first) == 0 else { return [] }
    defer { freeifaddrs(first) }
    var result: [String] = []
    for item in sequence(first: first, next: { $0?.pointee.ifa_next }) {
        guard let item = item?.pointee, let address = item.ifa_addr, address.pointee.sa_family == UInt8(AF_INET),
              String(cString: item.ifa_name).hasPrefix("en") else { continue }
        var host = [CChar](repeating: 0, count: Int(NI_MAXHOST))
        if getnameinfo(address, socklen_t(address.pointee.sa_len), &host, socklen_t(host.count), nil, 0, NI_NUMERICHOST) == 0 {
            result.append(String(decoding: host.prefix { $0 != 0 }.map(UInt8.init(bitPattern:)), as: UTF8.self))
        }
    }
    return result
}
