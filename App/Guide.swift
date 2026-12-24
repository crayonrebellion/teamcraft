import Foundation
import GameCore
import Observation
import SwiftUI

/// Shows the player one small goal at a time. The game saves the goals for each world.
@Observable
final class Guide {
    struct Step {
        let title: String
        let hint: () -> String
        let isDone: (GameSession) -> Bool
    }

    private(set) var title: String?
    private(set) var hint = ""
    private(set) var part = ""
    @ObservationIgnored private var steps: [Step] = []
    @ObservationIgnored private var index = 0
    @ObservationIgnored private var saveName: String?
    @ObservationIgnored private var nextCheck = 0.0
    @ObservationIgnored private var walked = 0.0
    @ObservationIgnored private var hasOpenedBlocks = false
    @ObservationIgnored private var hasOpenedMap = false
    @ObservationIgnored private var hasTraded = false

    private static func key(_ action: GameAction) -> String { Settings.shared.name(action) }

    private static func has(_ session: GameSession, _ test: (Item) -> Bool) -> Bool {
        session.satchel.slots.contains { $0.map { test($0.item) } ?? false }
    }

    private func makeSteps(isCreative: Bool) -> [Step] {
        let walk = Step(title: "Walk around", hint: {
            "Move with \(Self.key(.forward)), \(Self.key(.left)), \(Self.key(.back)), and \(Self.key(.right)). Press \(Self.key(.forward)) two times to run. Turn with the mouse. Press \(Self.key(.jump)) to jump."
        }, isDone: { [weak self] _ in (self?.walked ?? 0) > 12 })
        let map = Step(title: "Open the map", hint: { "Press \(Self.key(.map)) to open the map. The small houses are villages. Their chests have useful items." }, isDone: { [weak self] in
            if $0.panel == .map { self?.hasOpenedMap = true }
            return self?.hasOpenedMap == true && $0.panel == .none
        })
        let friend = Step(title: "Find an animal friend", hint: {
            "Right-click a wild wolf with bones, a wild horse with apples, a wild bird with grain seeds, or a cat with fish. A tame animal follows you. Honeycomb helps a pet that lost its health."
        }, isDone: { session in
            session.client.horse != nil || session.client.entities.values.contains {
                [.horse, .wolf, .bird, .cat, .dragon].contains($0.state.kind) && AnimalLook($0.state.detail).isTame && session.isNear($0.state.position, 8)
            }
        })
        let dragon = Step(title: "Fly on a dragon", hint: {
            "Put your blade away, because a blade makes a wild dragon angry. Right-click the dragon with fish. When it is tame, right-click it again. Look where you want to fly, and hold \(Self.key(.forward))."
        }, isDone: { $0.client.ridesDragon })
        if isCreative {
            return [
                walk,
                map,
                Step(title: "Fly", hint: { "Press \(Self.key(.jump)) two times quickly. Hold it to rise, and hold \(Self.key(.sneak)) to sink." }, isDone: { $0.body.isFlying }),
                Step(title: "Select a block", hint: { "Press \(Self.key(.inventory)) to see all blocks. Click a block to put it in the bar." },
                     isDone: { [weak self] in
                         if $0.panel == .blocks { self?.hasOpenedBlocks = true }
                         return self?.hasOpenedBlocks == true && $0.panel == .none
                     }),
                friend,
                dragon,
                Step(title: "Visit the Underglow", hint: { "The map (\(Self.key(.map))) shows the nearest ancient well. Right-click the well two times." },
                     isDone: { Underglow.contains($0.body.position.x) }),
            ]
        }
        let logs: Set<Item> = [.block(.amberLog), .block(.silverLog), .block(.needleLog), .block(.blossomLog), .block(.giantLog)]
        return [
            walk,
            map,
            Step(title: "Get wood", hint: { "Look at the trunk of a tree. Hold the left mouse button until the block breaks. Then walk to the item." },
                 isDone: { Self.has($0, logs.contains) }),
            Step(title: "Make a workbench", hint: { "Press \(Self.key(.inventory)). Make planks from the wood, then sticks, and then a workbench." },
                 isDone: { Self.has($0) { $0 == .block(.workbench) } || $0.stations.contains(.workbench) }),
            Step(title: "Make a pick", hint: { "Break tall grass for fiber, and make cord. Put the workbench on the ground, stand near it, and make a wood pick." },
                 isDone: { Self.has($0) { $0.tool?.kind == .pick } }),
            Step(title: "Make a better pick", hint: { "Dig stone with the wood pick. A stone pick is faster, and it can dig copper." },
                 isDone: { Self.has($0) { $0.tool.map { $0.kind == .pick && $0.tier >= 2 } ?? false } }),
            Step(title: "Make light", hint: { "Find coal and copper in the ground. A kiln melts copper and makes glass. Then make lanterns. Light keeps creatures away." },
                 isDone: { Self.has($0) { $0 == .block(.lantern) } }),
            friend,
            Step(title: "Trade with a villager", hint: { "People live in the villages. Each villager has a job. Right-click a villager to trade items for items." }, isDone: { [weak self] in
                if $0.panel == .trade { self?.hasTraded = true }
                return self?.hasTraded == true && $0.panel == .none
            }),
            dragon,
            Step(title: "Make a bedroll", hint: { "Cut the wool of sheep or woolbacks with shears. When all players use a bedroll at night, the morning comes." },
                 isDone: { Self.has($0) { $0 == .block(.bedroll) } }),
            Step(title: "Make a Well Heart", hint: { "Iron and starglass are deep in the ground. Get starglass with an iron pick, and make a Well Heart." },
                 isDone: { Self.has($0) { $0 == .thing(.wellHeart) } || Underglow.contains($0.body.position.x) }),
            Step(title: "Go to the Underglow", hint: { "The map (\(Self.key(.map))) shows the nearest ancient well. Use the Well Heart there, and then use the well." },
                 isDone: { Underglow.contains($0.body.position.x) }),
            Step(title: "Bring the light back", hint: { "The map shows the Tide Bell. Bring your family, and ring the bell. Attack the Tide Warden when it rests and its center is gold." },
                 isDone: { $0.client.isLightBack }),
        ]
    }

    func update(_ session: GameSession, _ time: Double) {
        guard session.state == .playing, session.readyPart > 0.6, let seed = session.client.seed else { return }
        if session.panel == .none { walked += (session.body.velocity * [1, 0, 1] * session.body.velocity).sum().squareRoot() * time }
        guard session.now >= nextCheck else { return }
        nextCheck = session.now + 0.4
        if saveName == nil {
            saveName = "guide.\(seed).\(session.client.isCreative)"
            steps = makeSteps(isCreative: session.client.isCreative)
            index = Demo.playerID == nil ? UserDefaults.standard.integer(forKey: saveName!) : 0
        }
        if steps.indices.contains(index), steps[index].isDone(session) {
            index += 1
            if Demo.playerID == nil { UserDefaults.standard.set(index, forKey: saveName!) }
            session.sounds.play(.glimmer, session, volume: 0.7)
        }
        let step = steps.indices.contains(index) && Settings.shared.showsGuide ? steps[index] : nil
        if title != step?.title {
            title = step?.title
            part = "\(index + 1) of \(steps.count)"
        }
        let text = step?.hint() ?? ""
        if hint != text { hint = text }
    }
}

struct GuideCard: View {
    let guide: Guide

    var body: some View {
        if let title = guide.title {
            VStack(alignment: .leading, spacing: 5) {
                HStack {
                    Text(title).font(.system(.headline)).foregroundStyle(Color.amber)
                    Spacer()
                    Text(guide.part).font(.caption).opacity(0.65)
                }
                Text(guide.hint).font(.callout).fixedSize(horizontal: false, vertical: true)
            }
            .padding(12)
            .frame(width: 300)
            .foregroundStyle(Color.mist)
            .background(Color.night.opacity(0.75), in: .rect(cornerRadius: 3))
        }
    }
}
