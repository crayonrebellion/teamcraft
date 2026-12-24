/// The weather is the same in the complete world. Cold areas get snow when other areas get rain.
public enum Weather: UInt8, Codable, Sendable, CaseIterable {
    case clear, rain, storm

    /// The next weather, and the seconds until it ends.
    public static func next(after old: Weather, random: Float, length: Float) -> (Weather, Double) {
        guard old == .clear else { return (.clear, Double(420 + length * 480)) }
        return (random < 0.7 ? .rain : .storm, Double(100 + length * 160))
    }
}
