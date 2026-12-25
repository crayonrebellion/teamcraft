import Foundation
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

// MARK: Dragons

private func dragon(_ motion: DragonMotion, breed: UInt8 = 0, isFlying: Bool = true, seconds: Float = 1) -> [Shape] {
    AnimalFigures.shapes(.dragon, look: AnimalLook(isFlying: isFlying, breed: breed), position: .zero, yaw: 0, seconds: seconds, speed: 8, motion: motion, light: light)
}

@Test func dragonIsTwoTimesLargerAndHasWideWings() {
    let ground = dragon(DragonMotion(), isFlying: false).map(\.position), air = dragon(DragonMotion(seconds: 0, isFlying: true, effort: 0)).map(\.position)
    let long = ground.map(\.z).max()! - ground.map(\.z).min()!, wide = air.map(\.x).max()! - air.map(\.x).min()!, closed = ground.map(\.x).max()! - ground.map(\.x).min()!
    // The dragon of version 1.4 was approximately 3.5 blocks long, and its wings were 3.5 blocks wide.
    #expect(long > 6.4, "\(long)")
    #expect(wide > 7, "\(wide)")
    #expect(closed < 2.2, "The wings lie on the body: \(closed)")
}

@Test func eachTypeOfDragonHasItsOwnBodyAndSize() {
    var counts: Set<Int> = [], heights: Set<Double> = []
    for breed in 0..<AnimalKind.dragon.breedCount {
        let shapes = dragon(DragonMotion(), breed: breed, isFlying: false)
        counts.insert(shapes.count)
        heights.insert(AnimalFigures.seatHeight(of: .dragon, breed: breed))
        #expect(shapes.allSatisfy { $0.position.x.isFinite && $0.position.y.isFinite && $0.position.z.isFinite })
        #expect(shapes.map(\.position.y).min()! > -0.1, "Type \(breed) goes into the ground")
    }
    #expect(counts.count == 7 && heights.count == 7)
    #expect(AnimalKind.dragonHeads(breed: 1) == 3)
}

@Test func dragonMovesSmoothly() {
    var motion = DragonMotion(), place = SIMD3<Double>(0, 50, 0), yaw: Float = 0, old: [SIMD3<Double>]?, largest = 0.0
    for step in 0..<900 {
        let time = Double(step) / 60, isFlying = step > 120
        // The dragon stands, climbs, flies in a curve, and dives.
        let speed = SIMD3<Double>(Double(sin(yaw)), 0, -Double(cos(yaw))) * (isFlying ? 10 : 0) + [0, time < 5 && isFlying ? 4 : time > 10 ? -7 : 0, 0]
        place += speed / 60
        if time > 6, time < 9 { yaw += 0.8 / 60 }
        motion.update(position: place, yaw: yaw, isFlying: isFlying, isRidden: false, now: time)
        #expect(motion.spread >= 0 && motion.spread <= 1)
        if step == 280 { #expect(motion.effort > 0.8 && motion.pitch > 0.15 && motion.spread == 1) }
        // The curve goes to the right, so the right wing is low.
        if step == 520 { #expect(motion.bank < -0.1) }
        if step == 880 { #expect(motion.effort < 0.2 && motion.pitch < -0.2, "The dragon glides when it dives") }
        guard isFlying else { continue }
        let now = AnimalFigures.shapes(.dragon, look: AnimalLook(isFlying: true), position: .zero, yaw: motion.yaw, seconds: Float(time), speed: 8, motion: motion, light: light).map(\.position)
        if let old { for (a, b) in zip(old, now) { largest = max(largest, ((a - b) * (a - b)).sum().squareRoot()) } }
        old = now
    }
    // The tip of a wing is the fastest part. A jump would be much larger.
    #expect(largest < 0.35, "One part moved \(largest) blocks in one picture")
}

@Test(arguments: UInt8(0)..<7) func headOfTheDragonStaysBelowTheViewOfItsRider(_ breed: UInt8) {
    var motion = DragonMotion(), place = SIMD3<Double>(0, 50, 0)
    // The rider looks straight ahead and holds the key to go up.
    for step in 0..<240 {
        place += [0, 7.0 / 60, -12.0 / 60]
        motion.update(position: place, yaw: 0, isFlying: true, isRidden: true, view: 0, now: Double(step) / 60)
    }
    let eye = AnimalFigures.seatHeight(of: .dragon, breed: breed) + PlayerBody.eyeHeight
    for shape in dragon(motion, breed: breed) where shape.position.z < -2 && abs(shape.position.x) < 0.5 {
        #expect(shape.position.y + 0.3 < eye - 0.1 * -shape.position.z, "\(shape.position), the eye is at \(eye)")
    }
}
