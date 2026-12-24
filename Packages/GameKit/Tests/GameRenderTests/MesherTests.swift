import Testing
import GameCore
import GameRender

private func mesh(ground: Bool = false, _ edit: (inout Column) -> Void) -> ColumnMesh {
    let columns = (0..<9).map { i in
        var column = Column(position: .init(x: Int32(i % 3), z: Int32(i / 3)))
        if ground {
            for z in 0..<32 { for x in 0..<32 { column[x, 0, z] = Block(.stone) } }
        }
        if i == 4 { edit(&column) }
        return column
    }
    return Mesher.build(LitRegion(columns: columns))
}

@Test func oneBlockHasSixFaces() {
    #expect(mesh { $0[8, 40, 8] = Block(.stone) }.solid.count == 6)
}

@Test func blocksThatTouchHideTheSharedFaces() {
    let result = mesh { column in
        column[8, 40, 8] = Block(.stone)
        column[9, 40, 8] = Block(.glass)
    }
    // The stone face behind the glass stays visible. The glass face against the stone does not.
    #expect(result.solid.count == 11)
}

@Test func flatGroundJoinsIntoOneFace() {
    #expect(mesh(ground: true) { _ in }.solid.count == 1)
}

@Test func plantsAndWaterUseTheCorrectLists() {
    let result = mesh { column in
        column[4, 40, 4] = Block(.water)
        column[9, 40, 9] = Block(.sunpetal)
    }
    #expect(result.water.count == 6)
    #expect(result.solid.count == 4)
}
