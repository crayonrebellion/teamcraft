extension BlockSource {
    /// The stations that a player at this position can use.
    public func stations(near position: SIMD3<Double>) -> Set<Station> {
        var found: Set<Station> = [.hands]
        let x = Int32(position.x.rounded(.down)), y = Int32(position.y.rounded(.down)), z = Int32(position.z.rounded(.down))
        for dy in Int32(-2)...3 {
            for dz in Int32(-4)...4 {
                for dx in Int32(-4)...4 {
                    switch block(x: x + dx, y: y + dy, z: z + dz)?.kind {
                    case .workbench: found.insert(.workbench)
                    case .kiln: found.insert(.kiln)
                    case .kettle: found.insert(.kettle)
                    default: break
                    }
                }
            }
        }
        return found
    }
}
