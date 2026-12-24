import Testing
import GameCore

private func region(_ edit: (inout Column) -> Void) -> LitRegion {
    var columns: [Column] = []
    for z in Int32(-1)...1 {
        for x in Int32(-1)...1 {
            var column = Column(position: .init(x: x, z: z))
            for bz in 0..<32 { for bx in 0..<32 { column[bx, 0, bz] = Block(.stone) } }
            if x == 0, z == 0 { edit(&column) }
            columns.append(column)
        }
    }
    return LitRegion(columns: columns)
}

@Test func openGroundHasFullSkyLight() {
    let lit = region { _ in }
    #expect(lit.light(x: 5, y: 1, z: 5).sky == 15)
    #expect(lit.light(x: 5, y: 0, z: 5).sky == 0)
    #expect(lit.light(x: 5, y: 250, z: 5).sky == 15)
}

@Test func skyLightDecreasesBelowARoof() {
    let lit = region { column in
        for z in 4..<27 { for x in 4..<27 { column[x, 3, z] = Block(.stone) } }
    }
    #expect(lit.light(x: 3, y: 1, z: 15).sky == 15)
    #expect(lit.light(x: 4, y: 1, z: 15).sky == 14)
    #expect(lit.light(x: 8, y: 1, z: 15).sky == 10)
}

@Test func lanternLightHasColorAndStopsAtWalls() {
    let lit = region { column in
        column[10, 1, 10] = Block(.lantern)
        for y in 1..<20 { for z in 0..<32 { column[14, y, z] = Block(.stone) } }
    }
    #expect(lit.light(x: 10, y: 1, z: 10).block == SIMD3(15, 12, 7))
    #expect(lit.light(x: 7, y: 1, z: 10).block == SIMD3(12, 9, 4))
    #expect(lit.light(x: 15, y: 1, z: 10).block == .zero)
}
