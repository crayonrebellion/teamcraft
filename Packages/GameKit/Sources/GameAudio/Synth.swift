import Foundation

/// Makes sounds from simple waves and noise. The game does not load sound files.
struct Synth {
    static let rate: Float = 44_100
    var samples: [Float]
    private var random: UInt64

    init(seconds: Float, seed: UInt64 = 1) {
        samples = [Float](repeating: 0, count: Int(seconds * Self.rate))
        random = seed &* 0x9E37_79B9_7F4A_7C15 | 1
    }

    mutating func noise() -> Float {
        random ^= random << 13
        random ^= random >> 7
        random ^= random << 17
        return Float(random >> 40) / Float(1 << 23) - 1
    }

    enum Wave { case sine, triangle, square }

    static func wave(_ wave: Wave, _ phase: Float) -> Float {
        let part = phase - phase.rounded(.down)
        return switch wave {
        case .sine: sinf(part * 2 * .pi)
        case .triangle: 1 - abs(part * 4 - 2)
        case .square: part < 0.5 ? 0.6 : -0.6
        }
    }

    /// Adds a tone. The pitch goes from the first value to the second value.
    mutating func tone(_ wave: Wave, from first: Float, to second: Float, start: Float = 0, length: Float, volume: Float,
                       attack: Float = 0.004, decay: Float = 4) {
        var phase: Float = 0
        let offset = Int(start * Self.rate), count = Int(length * Self.rate)
        for i in 0..<count where offset + i < samples.count {
            let t = Float(i) / Float(count), time = Float(i) / Self.rate
            phase += (first * powf(second / first, t)) / Self.rate
            samples[offset + i] += Self.wave(wave, phase) * volume * min(time / attack, 1) * expf(-decay * t) * min((1 - t) * 20, 1)
        }
    }

    /// Adds noise. The filter value is from 0 (dark) to 1 (bright).
    mutating func hiss(start: Float = 0, length: Float, volume: Float, filter: Float, end: Float? = nil, attack: Float = 0.002, decay: Float = 5) {
        var low: Float = 0
        let offset = Int(start * Self.rate), count = Int(length * Self.rate)
        for i in 0..<count where offset + i < samples.count {
            let t = Float(i) / Float(count), time = Float(i) / Self.rate, cut = filter + ((end ?? filter) - filter) * t
            low += (noise() - low) * cut
            samples[offset + i] += low * volume * min(time / attack, 1) * expf(-decay * t) * min((1 - t) * 20, 1)
        }
    }

    /// Adds a soft copy of the sound after a short time.
    mutating func echo(_ delay: Float, _ strength: Float) {
        let distance = Int(delay * Self.rate)
        guard distance < samples.count else { return }
        for i in distance..<samples.count { samples[i] += samples[i - distance] * strength }
    }

    /// Makes the end agree with the start, so the sound can repeat.
    mutating func closeLoop(_ seconds: Float) {
        let count = Int(seconds * Self.rate), first = samples.count - count
        for i in 0..<count {
            let part = Float(i) / Float(count)
            samples[i] = samples[i] * part + samples[first + i] * (1 - part)
        }
        samples.removeLast(count)
    }
}

public enum Sound: String, CaseIterable, Sendable {
    case stepSoft, stepStone, stepWood, stepSand
    case digSoft, digStone, digWood, breakSoft, breakStone, breakWood, breakGlass, place
    case pickup, eat, drink, hurt, faint, swing, hit, splash, door, click, chest, make, rune, glimmer
    case rattle, gloom, flutter, animal, spore, slam, rock, bell, well, thunder
    case bleat, moo, grunt, chirp, neigh, bark

    func render() -> [Float] {
        var s = Synth(seconds: 0.35, seed: UInt64(Self.allCases.firstIndex(of: self)!) + 3)
        switch self {
        case .stepSoft: s.hiss(length: 0.11, volume: 0.5, filter: 0.16)
        case .stepStone:
            s.hiss(length: 0.06, volume: 0.35, filter: 0.5)
            s.tone(.sine, from: 180, to: 110, length: 0.06, volume: 0.25)
        case .stepWood:
            s.hiss(length: 0.05, volume: 0.25, filter: 0.3)
            s.tone(.triangle, from: 210, to: 130, length: 0.09, volume: 0.3)
        case .stepSand: s.hiss(length: 0.15, volume: 0.32, filter: 0.35, end: 0.15)
        case .digSoft: s.hiss(length: 0.14, volume: 0.6, filter: 0.2)
        case .digStone:
            s.hiss(length: 0.07, volume: 0.5, filter: 0.7)
            s.tone(.triangle, from: 420, to: 260, length: 0.08, volume: 0.3)
        case .digWood:
            s.hiss(length: 0.06, volume: 0.3, filter: 0.3)
            s.tone(.triangle, from: 260, to: 150, length: 0.12, volume: 0.45)
        case .breakSoft: s.hiss(length: 0.24, volume: 0.9, filter: 0.25, end: 0.08)
        case .breakStone:
            for i in 0..<4 { s.hiss(start: Float(i) * 0.045, length: 0.1, volume: 0.6 - Float(i) * 0.1, filter: 0.6) }
            s.tone(.triangle, from: 240, to: 80, length: 0.2, volume: 0.35)
        case .breakWood:
            for i in 0..<3 { s.tone(.triangle, from: 330 - Float(i) * 60, to: 120, start: Float(i) * 0.05, length: 0.12, volume: 0.4) }
            s.hiss(length: 0.16, volume: 0.35, filter: 0.35)
        case .breakGlass: for i in 0..<7 { s.tone(.sine, from: 2100 + Float(i * 377 % 900), to: 2500, start: Float(i) * 0.022, length: 0.14, volume: 0.13) }
        case .place:
            s.tone(.triangle, from: 190, to: 120, length: 0.1, volume: 0.5)
            s.hiss(length: 0.05, volume: 0.3, filter: 0.3)
        case .pickup: s.tone(.square, from: 520, to: 880, length: 0.09, volume: 0.13, decay: 2)
        case .eat: for i in 0..<3 { s.hiss(start: Float(i) * 0.1, length: 0.07, volume: 0.55, filter: 0.3) }
        case .drink: for i in 0..<3 { s.tone(.sine, from: 260 + Float(i) * 40, to: 430, start: Float(i) * 0.1, length: 0.08, volume: 0.3) }
        case .hurt: s.tone(.square, from: 330, to: 150, length: 0.2, volume: 0.25)
        case .faint:
            s = Synth(seconds: 1.2)
            for (i, note) in [Float(392), 330, 262, 196].enumerated() { s.tone(.triangle, from: note, to: note, start: Float(i) * 0.2, length: 0.5, volume: 0.3) }
        case .swing: s.hiss(length: 0.13, volume: 0.22, filter: 0.1, end: 0.4, attack: 0.05, decay: 2)
        case .hit:
            s.hiss(length: 0.08, volume: 0.6, filter: 0.4)
            s.tone(.triangle, from: 170, to: 70, length: 0.13, volume: 0.6)
        case .splash: s.hiss(length: 0.34, volume: 0.6, filter: 0.5, end: 0.08)
        case .door:
            s.tone(.triangle, from: 130, to: 210, length: 0.14, volume: 0.35, decay: 1.5)
            s.tone(.triangle, from: 150, to: 90, start: 0.14, length: 0.1, volume: 0.5)
        case .click: s.tone(.square, from: 900, to: 700, length: 0.03, volume: 0.2)
        case .chest:
            s.tone(.triangle, from: 160, to: 300, length: 0.2, volume: 0.35, decay: 1.5)
            s.hiss(length: 0.08, volume: 0.2, filter: 0.3)
        case .make: for (i, note) in [Float(523), 659, 784].enumerated() { s.tone(.square, from: note, to: note, start: Float(i) * 0.06, length: 0.12, volume: 0.13) }
        case .rune:
            s = Synth(seconds: 1.4)
            for (i, note) in [Float(440), 554, 659, 880, 1109].enumerated() { s.tone(.triangle, from: note, to: note, start: Float(i) * 0.09, length: 0.7, volume: 0.18) }
            s.echo(0.16, 0.35)
        case .glimmer: for i in 0..<2 { s.tone(.sine, from: 1175 + Float(i) * 393, to: 1175 + Float(i) * 393, start: Float(i) * 0.06, length: 0.2, volume: 0.12) }
        case .rattle: for i in 0..<6 { s.tone(.square, from: 900 - Float(i % 3) * 170, to: 500, start: Float(i) * 0.05, length: 0.035, volume: 0.15) }
        case .gloom: s.tone(.triangle, from: 120, to: 75, length: 0.34, volume: 0.45, attack: 0.05, decay: 1)
        case .flutter: for i in 0..<5 { s.hiss(start: Float(i) * 0.06, length: 0.05, volume: 0.3, filter: 0.15) }
        case .animal:
            s.tone(.square, from: 310, to: 250, length: 0.13, volume: 0.14, attack: 0.02, decay: 1)
            s.tone(.square, from: 290, to: 220, start: 0.15, length: 0.18, volume: 0.14, attack: 0.02, decay: 1)
        case .bleat:
            s = Synth(seconds: 0.6)
            // Short tones that go up and down make the voice shake.
            for i in 0..<9 { s.tone(.square, from: 420 - Float(i % 2) * 45, to: 390 - Float(i % 2) * 45, start: Float(i) * 0.055, length: 0.065, volume: 0.15, attack: 0.01, decay: 0.6) }
        case .moo:
            s = Synth(seconds: 1.1)
            s.tone(.triangle, from: 128, to: 158, length: 0.35, volume: 0.42, attack: 0.08, decay: 0.2)
            s.tone(.triangle, from: 158, to: 104, start: 0.33, length: 0.7, volume: 0.42, attack: 0.02, decay: 1.2)
        case .grunt: for i in 0..<2 { s.tone(.square, from: 150, to: 95, start: Float(i) * 0.16, length: 0.12, volume: 0.26, attack: 0.01, decay: 1) }
        case .chirp: for i in 0..<4 { s.tone(.sine, from: 2300 + Float(i % 2) * 500, to: 3100, start: Float(i) * 0.075, length: 0.055, volume: 0.17, decay: 2) }
        case .neigh:
            s = Synth(seconds: 1)
            for i in 0..<11 { s.tone(.square, from: 900 - Float(i) * 48 + Float(i % 2) * 90, to: 840 - Float(i) * 48, start: Float(i) * 0.075, length: 0.085, volume: 0.13, attack: 0.01, decay: 0.5) }
        case .bark:
            for i in 0..<2 {
                s.tone(.square, from: 430, to: 210, start: Float(i) * 0.17, length: 0.11, volume: 0.24, decay: 2)
                s.hiss(start: Float(i) * 0.17, length: 0.07, volume: 0.3, filter: 0.3)
            }
        case .spore: s.tone(.sine, from: 700, to: 260, length: 0.25, volume: 0.25)
        case .slam:
            s = Synth(seconds: 1.1)
            s.tone(.sine, from: 95, to: 32, length: 1.0, volume: 0.95, decay: 3)
            s.hiss(length: 0.6, volume: 0.9, filter: 0.12, end: 0.03)
        case .rock:
            s.hiss(length: 0.3, volume: 0.7, filter: 0.15)
            s.tone(.triangle, from: 110, to: 60, length: 0.25, volume: 0.5)
        case .bell:
            s = Synth(seconds: 3)
            for (part, volume) in [(Float(1), Float(0.4)), (2.01, 0.22), (2.76, 0.18), (5.4, 0.08)] { s.tone(.sine, from: 174 * part, to: 174 * part, length: 2.9, volume: volume, decay: 4) }
        case .well:
            s = Synth(seconds: 1.6)
            s.tone(.sine, from: 220, to: 880, length: 1.4, volume: 0.3, attack: 0.2, decay: 1)
            s.tone(.triangle, from: 330, to: 1320, length: 1.4, volume: 0.14, attack: 0.3, decay: 1)
            s.echo(0.11, 0.4)
        case .thunder:
            s = Synth(seconds: 3)
            s.hiss(length: 2.9, volume: 2.2, filter: 0.08, end: 0.012, attack: 0.05, decay: 3)
            for i in 0..<4 { s.hiss(start: Float(i) * 0.31, length: 0.5, volume: 1.2, filter: 0.05, attack: 0.03) }
        }
        return s.samples
    }

    static func rain() -> [Float] {
        var s = Synth(seconds: 5, seed: 99)
        s.hiss(length: 5, volume: 0.35, filter: 0.35, attack: 0.001, decay: 0)
        for i in 0..<240 { s.tone(.sine, from: 1300 + Float(i * 53 % 1700), to: 700, start: Float(i) * 0.0205, length: 0.02, volume: 0.035) }
        s.closeLoop(0.5)
        return s.samples
    }
}

/// The music is new for each piece. The number selects the melody.
public enum Tune: Sendable {
    case day, night, reef, battle

    func render(number: Int) -> [Float] {
        let scale: [Float], beat: Float, bars: Int
        switch self {
        case .day: (scale, beat, bars) = ([0, 2, 4, 7, 9], 0.42, 24)
        case .night: (scale, beat, bars) = ([0, 3, 5, 7, 10], 0.56, 18)
        case .reef: (scale, beat, bars) = ([0, 2, 4, 6, 9, 11], 0.50, 20)
        case .battle: (scale, beat, bars) = ([0, 1, 3, 5, 7, 8], 0.24, 32)
        }
        var s = Synth(seconds: Float(bars * 4) * beat + 3, seed: UInt64(number * 7 + 13))
        let root: Float = self == .battle ? 98 : self == .night ? 147 : 165
        func pitch(_ step: Int) -> Float { root * powf(2, (scale[step % scale.count] + Float(step / scale.count) * 12) / 12) }
        var step = scale.count + 2
        // A short melody comes back with small changes, so the piece has a form.
        let motif = (0..<8).map { _ in Int((s.noise() + 1) * 2.49) - 2 }
        for bar in 0..<bars {
            let start = Float(bar * 4) * beat, chord = [0, 3, 1, 2][bar / 2 % 4]
            if self == .battle {
                for i in 0..<4 {
                    s.tone(.sine, from: 120, to: 45, start: start + Float(i) * beat, length: 0.18, volume: i % 2 == 0 ? 0.5 : 0.28)
                    s.tone(.square, from: pitch(chord), to: pitch(chord), start: start + Float(i) * beat, length: beat * 0.8, volume: 0.10, decay: 2)
                }
            } else {
                for part in [0, 2, 4] { s.tone(.triangle, from: pitch(chord + part), to: pitch(chord + part), start: start, length: beat * 4.4, volume: 0.055, attack: 0.5, decay: 1) }
            }
            for i in 0..<4 {
                let index = (bar * 4 + i) % 8, isSilent = s.noise() > (self == .battle ? 0.7 : 0.05)
                step = min(max(step + motif[index], scale.count), scale.count * 3 - 1)
                guard !isSilent else { continue }
                s.tone(self == .battle ? .square : .triangle, from: pitch(step), to: pitch(step), start: start + Float(i) * beat, length: self == .battle ? 0.22 : 1.3,
                       volume: self == .battle ? 0.09 : 0.13, attack: 0.008, decay: 5)
            }
        }
        s.echo(beat * 1.5, 0.32)
        return s.samples
    }
}
