/// The meaning of the state bits of the circuit parts.
public enum CircuitState {
    /// The bit of a gate or a timer that gives power.
    public static let on: UInt8 = 4
    /// The bit of a pusher that moved its head.
    public static let extended: UInt8 = 8
    /// The bit of a head that belongs to a puller.
    public static let pulls: UInt8 = 8
}

extension Block {
    public var isWire: Bool { kind == .sparkWire }

    /// True when a wire makes a connection to this block.
    public var isCircuitPart: Bool {
        switch kind {
        case .sparkWire, .sparkSwitch, .stepPlate, .sparkLamp, .sparkLampLit, .notGate, .andGate, .timer, .pusher, .puller: true
        default: kind.isDoor
        }
    }
}

enum CircuitBoxes {
    static func boxes(_ block: Block) -> [BlockBox]? {
        let state = block.state, isOn = state & CircuitState.on != 0, lamp: BlockBox.Part = isOn ? .lit : .dark
        switch block.kind {
        case .sparkWire: return [BlockBox(6, 0, 6, 10, 1, 10, state > 0 ? .lit : .dark)]
        case .sparkSwitch:
            let isOn = state & 1 != 0, wall = Int(state >> 1)
            // The base is on the floor or on the wall. The handle shows the position.
            if wall == 0 {
                return [BlockBox(5, 0, 5, 11, 3, 11), BlockBox(7, 3, isOn ? 5 : 9, 9, 9, isOn ? 7 : 11, .metal),
                        BlockBox(6, 9, isOn ? 4 : 8, 10, 12, isOn ? 8 : 12, isOn ? .lit : .dark)]
            }
            return [BlockBox(5, 4, 0, 11, 12, 3), BlockBox(7, isOn ? 9 : 5, 3, 9, isOn ? 11 : 7, 8, .metal),
                    BlockBox(6, isOn ? 8 : 4, 8, 10, isOn ? 12 : 8, 11, isOn ? .lit : .dark)].map { $0.turned(to: wall - 1) }
        case .stepPlate: return [BlockBox(1, 0, 1, 15, state == 0 ? 2 : 1, 15)]
        case .notGate, .andGate, .timer:
            var parts = [BlockBox(0, 0, 0, 16, 2, 16), BlockBox(6, 2, 1, 10, 5, 5, lamp)]
            if block.kind == .andGate {
                parts += [BlockBox(1, 2, 6, 4, 4, 10, .metal), BlockBox(12, 2, 6, 15, 4, 10, .metal)]
            } else {
                parts.append(BlockBox(6, 2, 11, 10, 4, 15, .metal))
            }
            if block.kind == .timer {
                // The marker moves to the back when the delay is longer.
                let place = 6 + (state >> 3 & 3)
                parts.append(BlockBox(3, 2, place, 13, 4, place + 1, .dark))
            }
            return parts.map { $0.turned(to: Int(state & 3)) }
        case .pusher, .puller:
            let body = BlockBox(0, 0, 4, 16, 16, 16), direction = Int(state & 7)
            let front = state & CircuitState.extended != 0 ? BlockBox(6, 6, 0, 10, 10, 4, .metal)
                : BlockBox(0, 0, 0, 16, 16, 4, block.kind == .puller ? .lit : .front)
            return [body, front].map { $0.turned(to: direction) }
        case .pusherHead:
            return [BlockBox(0, 0, 0, 16, 16, 4, state & CircuitState.pulls != 0 ? .lit : .front),
                    BlockBox(6, 6, 4, 10, 10, 16, .metal)].map { $0.turned(to: Int(state & 7)) }
        default: return nil
        }
    }
}
