import CoreGraphics
import Foundation
import GameCore
import GameRender
import Observation
import SwiftUI

/// The areas that the player saw, and the markers on the map.
@Observable
final class WorldMap {
    struct Marker: Identifiable, Equatable {
        enum Kind: Equatable { case me(Float), player, well, bell, village }
        let id: String
        let kind: Kind
        let name: String
        let color: Int
        let x: Double
        let z: Double
    }

    private(set) var markers: [Marker] = []
    /// The number changes when there are new pictures.
    private(set) var version = 0
    @ObservationIgnored private var pixels: [ColumnPosition: [UInt32]] = [:]
    @ObservationIgnored private var pictures: [ColumnPosition: CGImage] = [:]
    @ObservationIgnored private var nextUpdate = 0.0
    @ObservationIgnored private var well: BlockPosition?
    @ObservationIgnored private var villages: [BlockPosition] = []
    @ObservationIgnored private var wellCenter: SIMD2<Double>?
    @ObservationIgnored private var hasLoaded = false
    private static let largestCount = 6000

    func add(_ view: ColumnView, at position: ColumnPosition) {
        guard pixels[position] != nil || pixels.count < Self.largestCount else { return }
        if pixels[position] == view.colors { return }
        pixels[position] = view.colors
        pictures[position] = nil
        version += 1
    }

    func picture(at position: ColumnPosition) -> CGImage? {
        if let known = pictures[position] { return known }
        guard let colors = pixels[position], let provider = CGDataProvider(data: colors.withUnsafeBytes { Data($0) } as CFData),
              let space = CGColorSpace(name: CGColorSpace.sRGB) else { return nil }
        let picture = CGImage(width: 32, height: 32, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: 128, space: space,
                              bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue), provider: provider,
                              decode: nil, shouldInterpolate: false, intent: .defaultIntent)
        pictures[position] = picture
        return picture
    }

    /// Changes the markers ten times each second.
    func update(_ session: GameSession) {
        guard session.now >= nextUpdate else { return }
        nextUpdate = session.now + 0.1
        let client = session.client, place = session.body.position, isReef = Underglow.contains(place.x)
        var new = client.players.map { number, player -> Marker in
            let pose = player.pose(at: session.now)
            return Marker(id: "player \(number)", kind: .player, name: player.name, color: Int(player.color), x: pose.position.x, z: pose.position.z)
        }.sorted { $0.id < $1.id }
        if isReef {
            new.append(Marker(id: "bell", kind: .bell, name: "Tide Bell", color: 0, x: Double(Underglow.bell.x), z: Double(Underglow.bell.z)))
            new.append(Marker(id: "well", kind: .well, name: "Well to the open sky", color: 0, x: Double(Underglow.well.x), z: Double(Underglow.well.z)))
        } else {
            findWell(near: SIMD2(place.x, place.z), seed: client.seed)
            // The map shows each village that the player saw, and the nearest village.
            for (index, village) in villages.enumerated() where index == 0 || pixels[village.column] != nil {
                new.append(Marker(id: "village \(village.x) \(village.z)", kind: .village, name: "Village", color: 0, x: Double(village.x), z: Double(village.z)))
            }
            if let well { new.append(Marker(id: "well", kind: .well, name: "Ancient well", color: 0, x: Double(well.x), z: Double(well.z))) }
        }
        new.append(Marker(id: "me", kind: .me(session.yaw), name: "You", color: client.color, x: place.x, z: place.z))
        if new != markers { markers = new }
    }

    private func findWell(near place: SIMD2<Double>, seed: UInt32?) {
        guard let seed else { return }
        if let wellCenter {
            let move = place - wellCenter
            guard (move * move).sum() > 48 * 48 else { return }
        }
        wellCenter = place
        Task {
            (well, villages) = await Task.detached {
                let generator = TerrainGenerator(seed: seed), x = Int32(place.x), z = Int32(place.y)
                return (generator.nearestWell(x: x, z: z), generator.villages(around: x, z))
            }.value
        }
    }

    // MARK: File

    private static func file(_ seed: UInt32, _ world: String) -> URL {
        let name = world.unicodeScalars.map { CharacterSet.alphanumerics.contains($0) ? String($0) : "-" }.joined()
        return URL.applicationSupportDirectory.appending(path: "Glimmerdeep/Maps/\(seed)-\(name).map")
    }

    /// Reads the map of the last visit.
    func load(seed: UInt32, world: String) {
        guard !hasLoaded else { return }
        hasLoaded = true
        guard Demo.playerID == nil else { return }
        let file = Self.file(seed, world)
        Task {
            let old = await Task.detached(priority: .utility) { () -> [ColumnPosition: [UInt32]] in
                guard let packed = try? Data(contentsOf: file), let data = try? (packed as NSData).decompressed(using: .lzfse) as Data else { return [:] }
                let words = data.withUnsafeBytes { Array($0.bindMemory(to: UInt32.self)) }
                var result: [ColumnPosition: [UInt32]] = [:]
                for start in stride(from: 0, to: words.count - 1025, by: 1026) {
                    result[ColumnPosition(x: Int32(bitPattern: words[start]), z: Int32(bitPattern: words[start + 1]))] = Array(words[(start + 2)..<(start + 1026)])
                }
                return result
            }.value
            pixels.merge(old) { new, _ in new }
            version += 1
        }
    }

    func save(seed: UInt32?, world: String) {
        guard let seed, Demo.playerID == nil, !pixels.isEmpty else { return }
        var words: [UInt32] = []
        words.reserveCapacity(pixels.count * 1026)
        for (position, colors) in pixels { words += [UInt32(bitPattern: position.x), UInt32(bitPattern: position.z)] + colors }
        let file = Self.file(seed, world)
        try? FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        // The map is not important for the game, so a problem here does not stop the player.
        try? (words.withUnsafeBytes { Data($0) } as NSData).compressed(using: .lzfse).write(to: file, options: .atomic)
    }
}

struct MapPanel: View {
    let session: GameSession
    @State private var scale = 2.0
    @State private var shift = CGSize.zero
    @State private var dragStart: CGSize?

    var body: some View {
        let map = session.map
        VStack(spacing: 14) {
            HStack {
                Text(Underglow.contains(session.body.position.x) ? "Map of the Underglow" : "Map").font(.system(.title, weight: .bold))
                Spacer()
                Button("Zoom Out", systemImage: "minus") { scale = max(scale / 2, 0.5) }.labelStyle(.iconOnly).buttonStyle(GameButtonStyle())
                Button("Zoom In", systemImage: "plus") { scale = min(scale * 2, 8) }.labelStyle(.iconOnly).buttonStyle(GameButtonStyle())
                Button("Find Me") { shift = .zero }.buttonStyle(GameButtonStyle())
            }
            Canvas(rendersAsynchronously: false) { context, size in draw(map, context, size) }
                .frame(width: 720, height: 400)
                .background(Color(hex: 0x0B1A20))
                .clipShape(.rect(cornerRadius: 3))
                .gesture(DragGesture(minimumDistance: 1).onChanged { value in
                    let start = dragStart ?? shift
                    dragStart = start
                    shift = CGSize(width: start.width + value.translation.width, height: start.height + value.translation.height)
                }.onEnded { _ in dragStart = nil })
            Text("Drag the map to move it. North is at the top.").font(.callout).opacity(0.7)
        }
        .fixedSize()
        .panel()
        .onExitCommand { session.closePanel() }
    }

    private func draw(_ map: WorldMap, _ context: GraphicsContext, _ size: CGSize) {
        // This read makes the view follow the new pictures.
        _ = map.version
        guard let me = map.markers.last else { return }
        func point(_ x: Double, _ z: Double) -> CGPoint {
            CGPoint(x: size.width / 2 + shift.width + (x - me.x) * scale, y: size.height / 2 + shift.height + (z - me.z) * scale)
        }
        let corner = point(0, 0), tile = 32 * scale
        for z in Int32((-corner.y / tile).rounded(.down))...Int32(((size.height - corner.y) / tile).rounded(.down)) {
            for x in Int32((-corner.x / tile).rounded(.down))...Int32(((size.width - corner.x) / tile).rounded(.down)) {
                guard let picture = map.picture(at: ColumnPosition(x: x, z: z)) else { continue }
                let start = point(Double(x) * 32, Double(z) * 32)
                context.draw(Image(decorative: picture, scale: 1).interpolation(.none), in: CGRect(x: start.x, y: start.y, width: tile + 0.5, height: tile + 0.5))
            }
        }
        for marker in map.markers {
            var place = point(marker.x, marker.z)
            // A marker outside the map stays at the edge, so it shows the direction.
            let isOutside = !CGRect(origin: .zero, size: size).insetBy(dx: 14, dy: 14).contains(place)
            place.x = min(max(place.x, 16), size.width - 16)
            place.y = min(max(place.y, 16), size.height - 26)
            let color: Color = switch marker.kind {
            case .me, .player: .explorer(marker.color)
            case .well: Color(hex: 0x56E0CF)
            case .bell: Color(hex: 0xF7D88C)
            case .village: Color(hex: 0xC8623F)
            }
            var shape = context
            shape.translateBy(x: place.x, y: place.y)
            if case .me(let yaw) = marker.kind {
                shape.rotate(by: .radians(Double(yaw)))
                shape.fill(Path(CGRect(x: -3, y: -13, width: 6, height: 8)), with: .color(.white))
            } else if marker.kind != .player {
                shape.rotate(by: .degrees(45))
            }
            if marker.kind == .village {
                // A small house: a wall and a roof with two steps.
                shape.rotate(by: .degrees(-45))
                shape.fill(Path(CGRect(x: -9, y: -4, width: 18, height: 5)), with: .color(.white))
                shape.fill(Path(CGRect(x: -5, y: -9, width: 10, height: 5)), with: .color(.white))
                shape.fill(Path(CGRect(x: -7, y: 1, width: 14, height: 9)), with: .color(.white))
                shape.fill(Path(CGRect(x: -7, y: -3, width: 14, height: 4)), with: .color(color))
                shape.fill(Path(CGRect(x: -3, y: -7, width: 6, height: 4)), with: .color(color))
                shape.fill(Path(CGRect(x: -5, y: 2, width: 10, height: 6)), with: .color(Color(hex: 0xE8B25C)))
            }
            let square = marker.kind == .village ? Path() : Path(CGRect(x: -6, y: -6, width: 12, height: 12))
            shape.fill(square, with: .color(color))
            shape.stroke(square, with: .color(.white), lineWidth: 2)
            let distance = Int(((marker.x - me.x) * (marker.x - me.x) + (marker.z - me.z) * (marker.z - me.z)).squareRoot())
            let text = isOutside || [.well, .bell, .village].contains(marker.kind) ? "\(marker.name), \(distance) blocks" : marker.name
            let label = context.resolve(Text(text).font(.system(size: 12, weight: .bold)).foregroundStyle(.white)), area = label.measure(in: size)
            let center = CGPoint(x: min(max(place.x, area.width / 2 + 6), size.width - area.width / 2 - 6),
                                 // The label of a village is above it, so a player in the village does not cover it.
                                 y: place.y + (marker.kind == .village && place.y > 30 ? -20 : 17))
            context.fill(Path(CGRect(x: center.x - area.width / 2 - 4, y: center.y - area.height / 2 - 1, width: area.width + 8, height: area.height + 2)),
                         with: .color(Color.night.opacity(0.75)))
            context.draw(label, at: center)
        }
    }
}
