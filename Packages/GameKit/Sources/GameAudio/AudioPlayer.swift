import AVFAudio

/// Plays the sounds and the music of the game.
@MainActor
public final class AudioPlayer {
    private let engine = AVAudioEngine()
    private let format = AVAudioFormat(standardFormatWithSampleRate: Double(Synth.rate), channels: 1)!
    private var voices: [AVAudioPlayerNode] = []
    private var nextVoice = 0
    private let rainVoice = AVAudioPlayerNode(), musicVoice = AVAudioPlayerNode()
    private var sounds: [Sound: AVAudioPCMBuffer] = [:]
    private var lastPlay: [Sound: Double] = [:]
    private var tune: Tune?
    private var tuneNumber = Int.random(in: 0..<1000)
    private var nextTune = 0.0
    private var isReady = false
    public var soundVolume: Float = 0.8
    public var musicVolume: Float = 0.5 { didSet { musicVoice.volume = musicVolume } }

    public init() {
        for _ in 0..<20 { voices.append(AVAudioPlayerNode()) }
        for node in voices + [rainVoice, musicVoice] {
            engine.attach(node)
            engine.connect(node, to: engine.mainMixerNode, format: format)
        }
        engine.mainMixerNode.outputVolume = 0.8
        Task {
            // A background thread makes the sounds, so the game starts quickly.
            let made = await Task.detached(priority: .utility) { (Dictionary(uniqueKeysWithValues: Sound.allCases.map { ($0, $0.render()) }), Sound.rain()) }.value
            sounds = made.0.compactMapValues(buffer)
            start()
            guard isReady, let rain = buffer(made.1) else { return }
            rainVoice.volume = 0
            Self.schedule(rain, on: rainVoice, options: .loops)
            rainVoice.play()
        }
    }

    private static func schedule(_ buffer: AVAudioPCMBuffer, on voice: AVAudioPlayerNode, options: AVAudioPlayerNodeBufferOptions = []) {
        voice.scheduleBuffer(buffer, at: nil, options: options, completionHandler: nil)
    }

    private func start() {
        do {
            try engine.start()
            isReady = true
        } catch {
            // The game continues without sound when the Mac has no sound output.
            isReady = false
        }
    }

    private func buffer(_ samples: [Float]) -> AVAudioPCMBuffer? {
        guard let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(samples.count)), let data = buffer.floatChannelData else { return nil }
        buffer.frameLength = AVAudioFrameCount(samples.count)
        for (i, sample) in samples.enumerated() { data[0][i] = min(max(sample, -1), 1) }
        return buffer
    }

    /// Plays a sound. The offset is the position relative to the listener, and right is the direction to the right.
    public func play(_ sound: Sound, volume: Float = 1, offset: SIMD3<Double> = .zero, right: SIMD3<Double> = [1, 0, 0], now: Double) {
        guard isReady, soundVolume > 0, let buffer = sounds[sound], now - (lastPlay[sound] ?? -1) > 0.035 else { return }
        // The engine stops when the user changes the sound output.
        if !engine.isRunning { start() }
        guard engine.isRunning else { return }
        let distance = Float((offset * offset).sum().squareRoot()), near = max(0, 1 - distance / (sound == .thunder || sound == .bell ? 200 : 26))
        guard near > 0.02 else { return }
        lastPlay[sound] = now
        let voice = voices[nextVoice]
        nextVoice = (nextVoice + 1) % voices.count
        voice.stop()
        voice.volume = volume * soundVolume * near * near
        voice.pan = distance > 1 ? min(max(Float((offset * right).sum()) / distance * 0.7, -1), 1) : 0
        voice.scheduleBuffer(buffer, at: nil)
        voice.play()
    }

    public func setRain(_ strength: Float) { rainVoice.volume = strength * soundVolume * 0.5 }

    /// Starts a new piece when the place changes, or after a silent time.
    public func updateMusic(_ wanted: Tune, now: Double) {
        guard isReady, musicVolume > 0 else {
            if tune != nil {
                musicVoice.stop()
                tune = nil
            }
            return
        }
        // Day and night do not stop a piece. A battle and the Underglow do.
        let isUrgent = tune != wanted && (wanted == .battle || tune == .battle || wanted == .reef || tune == .reef)
        guard isUrgent || now >= nextTune else { return }
        tune = wanted
        tuneNumber += 1
        nextTune = now + 600
        musicVoice.stop()
        let number = tuneNumber
        Task {
            let samples = await Task.detached(priority: .utility) { wanted.render(number: number) }.value
            guard number == tuneNumber, engine.isRunning, let piece = buffer(samples) else { return }
            musicVoice.volume = musicVolume
            Self.schedule(piece, on: musicVoice)
            musicVoice.play()
            nextTune = now + Double(samples.count) / Double(Synth.rate) + (wanted == .battle ? 0 : .random(in: 25...70))
        }
    }

    public func stop() {
        engine.stop()
        isReady = false
    }
}
