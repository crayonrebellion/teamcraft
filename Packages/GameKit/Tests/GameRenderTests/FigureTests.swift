import GameCore
@testable import GameRender
import Testing

private let light = SIMD4<Float>(1, 0, 0, 0)

@Test func babyHasColorsFromTwoParents() {
    func colors(_ breed: UInt8, _ coat: AnimalCoat, _ kind: AnimalKind) -> Set<SIMD3<Float>> {
        Set(AnimalFigures.shapes(kind, look: AnimalLook(breed: breed), coat: coat, position: .zero, yaw: 0, seconds: 0, speed: 0, light: light).map(\.color))
    }
    for kind in [AnimalKind.wolf, .cat, .horse, .bird, .dragon] {
        let first = colors(0, AnimalCoat(), kind), second = colors(2, AnimalCoat(), kind)
        for pattern in UInt8(0)..<8 {
            let baby = colors(0, AnimalCoat(mate: 2, pattern: pattern), kind)
            #expect(!baby.isDisjoint(with: first.subtracting(second)) && !baby.isDisjoint(with: second.subtracting(first)), "\(kind) \(pattern)")
        }
    }
}

@Test func armorAddsPlates() {
    for kind in AnimalKind.allCases where kind.canWearArmor {
        func count(_ armor: UInt8) -> Int { AnimalFigures.shapes(kind, look: AnimalLook(isTame: true), coat: AnimalCoat(armor: armor), position: .zero, yaw: 0, seconds: 0, speed: 0, light: light).count }
        #expect(count(2) > count(0), "\(kind)")
    }
}
