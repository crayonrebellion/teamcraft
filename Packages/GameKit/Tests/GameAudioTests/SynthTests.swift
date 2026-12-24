import Testing
@testable import GameAudio

@Test func allSoundsAreAudibleAndNotTooLoud() {
    for sound in Sound.allCases {
        let samples = sound.render(), top = samples.map(abs).max() ?? 0
        #expect(top > 0.04 && top < 1.6, "\(sound) has the level \(top)")
        #expect(abs(samples.last ?? 1) < 0.05, "\(sound) stops with a click")
        #expect(samples.allSatisfy { $0.isFinite })
    }
}

@Test func musicIsDifferentForEachNumber() {
    for tune in [Tune.day, .night, .reef, .battle] {
        let first = tune.render(number: 1), top = first.map(abs).max() ?? 0
        #expect(top > 0.1 && top < 1.3, "\(tune) has the level \(top)")
        #expect(first != tune.render(number: 2))
    }
}

/// A calm rain has only a small part of its strength in the high tones.
@Test func rainIsLowSoftAndHasNoJump() {
    let samples = Sound.rain(), top = samples.map(abs).max() ?? 0
    func strength(_ values: [Float]) -> Float { (values.reduce(0) { $0 + $1 * $1 } / Float(values.count)).squareRoot() }
    // The difference between two neighbors is large for a high tone and small for a low tone.
    let steps = zip(samples, samples.dropFirst()).map { $1 - $0 }
    #expect(top > 0.1 && top < 0.7, "The level is \(top)")
    #expect(strength(steps) / strength(samples) < 0.1, "The rain is too bright: \(strength(steps) / strength(samples))")
    #expect(abs(samples.first! - samples.last!) < 0.05, "The loop has a click")
    // The strength of each second stays near the mean.
    let seconds = stride(from: 0, to: samples.count - 44_100, by: 44_100).map { strength(Array(samples[$0..<($0 + 44_100)])) }
    #expect(seconds.max()! / seconds.min()! < 2.2, "The rain is not even: \(seconds)")
}
