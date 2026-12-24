import Foundation
import Network
import Synchronization

/// A connection that moves full messages in the correct order.
public protocol Link: AnyObject, Sendable {
    func send(_ message: [UInt8])
    /// Returns all new messages, and removes them from the link.
    func receive() -> [[UInt8]]
    var isClosed: Bool { get }
    /// Sends the messages that are waiting, and then closes the connection.
    func close()
}

/// A connection in one app. Single-player games use this link.
public final class MemoryLink: Link {
    private final class Channel: Sendable {
        let messages = Mutex<[[UInt8]]>([])
        let isClosed = Atomic(false)
    }

    private let input: Channel
    private let output: Channel

    private init(input: Channel, output: Channel) {
        self.input = input
        self.output = output
    }

    public static func pair() -> (MemoryLink, MemoryLink) {
        let a = Channel(), b = Channel()
        return (MemoryLink(input: a, output: b), MemoryLink(input: b, output: a))
    }

    public func send(_ message: [UInt8]) {
        guard !isClosed else { return }
        output.messages.withLock { $0.append(message) }
    }

    public func receive() -> [[UInt8]] {
        input.messages.withLock { messages in
            defer { messages = [] }
            return messages
        }
    }

    public var isClosed: Bool { input.isClosed.load(ordering: .acquiring) || output.isClosed.load(ordering: .acquiring) }
    public func close() { output.isClosed.store(true, ordering: .releasing) }
}

/// A TCP connection. Each message starts with its length in four bytes.
public final class SocketLink: Link {
    private struct State {
        var messages: [[UInt8]] = []
        var waitingBytes = 0
        var isClosed = false
    }

    /// A connection with more data than this limit is not correct, and it closes.
    private static let waitingLimit = 32 * 1024 * 1024

    private let connection: NWConnection
    private let largestMessage: Int
    private let state = Mutex(State())
    private let queue = DispatchQueue(label: "glimmerdeep.link", qos: .userInteractive)

    public init(_ connection: NWConnection, largestMessage: Int) {
        self.connection = connection
        self.largestMessage = largestMessage
        connection.stateUpdateHandler = { [weak self] state in
            switch state {
            case .failed, .cancelled: self?.end()
            default: break
            }
        }
        connection.start(queue: queue)
        readLength()
    }

    public convenience init(to endpoint: NWEndpoint) {
        self.init(NWConnection(to: endpoint, using: Self.parameters), largestMessage: Protocol.largestHostMessage + 64)
    }

    static var parameters: NWParameters {
        let tcp = NWProtocolTCP.Options()
        tcp.noDelay = true
        tcp.enableKeepalive = true
        tcp.keepaliveIdle = 5
        tcp.keepaliveInterval = 3
        tcp.keepaliveCount = 3
        tcp.connectionTimeout = 10
        let parameters = NWParameters(tls: nil, tcp: tcp)
        parameters.serviceClass = .interactiveVideo
        return parameters
    }

    public func send(_ message: [UInt8]) {
        guard !isClosed else { return }
        var data = withUnsafeBytes(of: UInt32(message.count).littleEndian) { Data($0) }
        data.append(contentsOf: message)
        connection.send(content: data, completion: .contentProcessed { [weak self] error in
            if error != nil { self?.end() }
        })
    }

    public func receive() -> [[UInt8]] {
        state.withLock { state in
            defer {
                state.messages = []
                state.waitingBytes = 0
            }
            return state.messages
        }
    }

    public var isClosed: Bool { state.withLock { $0.isClosed } }

    public func close() {
        connection.send(content: nil, contentContext: .finalMessage, isComplete: true,
                        completion: .contentProcessed { [connection] _ in connection.cancel() })
        state.withLock { $0.isClosed = true }
    }

    private func end() {
        state.withLock { $0.isClosed = true }
        connection.cancel()
    }

    private func readLength() {
        connection.receive(minimumIncompleteLength: 4, maximumLength: 4) { [weak self] data, _, _, error in
            guard let self else { return }
            guard error == nil, let data, data.count == 4 else { return end() }
            let length = data.enumerated().reduce(0) { $0 | Int($1.element) << ($1.offset * 8) }
            guard length > 0, length <= largestMessage else { return end() }
            readMessage(length)
        }
    }

    private func readMessage(_ length: Int) {
        connection.receive(minimumIncompleteLength: length, maximumLength: length) { [weak self] data, _, _, error in
            guard let self else { return }
            guard error == nil, let data, data.count == length else { return end() }
            let isTooFull = state.withLock { state in
                state.messages.append(Array(data))
                state.waitingBytes += length
                return state.waitingBytes > Self.waitingLimit
            }
            isTooFull ? end() : readLength()
        }
    }
}
