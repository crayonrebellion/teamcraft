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
