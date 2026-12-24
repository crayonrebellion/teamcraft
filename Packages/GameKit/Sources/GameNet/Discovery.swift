import Foundation
import Network
import Synchronization

public let bonjourServiceType = "_glimmerdeep._tcp"

/// Shows a game on the local network and accepts connections from other Macs.
public final class HostListener: Sendable {
    private let listener: NWListener

    /// Bonjour shows the game when there is a name.
    public init(name: String?, port: UInt16 = 0, accept: @escaping @Sendable (any Link) -> Void) throws {
        listener = try NWListener(using: SocketLink.parameters, on: NWEndpoint.Port(rawValue: port) ?? .any)
        if let name { listener.service = NWListener.Service(name: name, type: bonjourServiceType) }
        listener.newConnectionHandler = { connection in
            accept(SocketLink(connection, largestMessage: Protocol.largestClientMessage))
        }
    }

    /// Starts the listener and returns its port number.
    public func start() async throws -> UInt16 {
        let isFinished = Mutex(false)
        return try await withCheckedThrowingContinuation { continuation in
            @Sendable func finish(_ result: Result<UInt16, any Error>) {
                let isFirst = isFinished.withLock { value in
                    defer { value = true }
                    return !value
                }
                if isFirst { continuation.resume(with: result) }
            }
            listener.stateUpdateHandler = { [listener] state in
                switch state {
                case .ready: finish(.success(listener.port?.rawValue ?? 0))
                case .failed(let error), .waiting(let error): finish(.failure(error))
                case .cancelled: finish(.failure(CancellationError()))
                default: break
                }
            }
            listener.start(queue: DispatchQueue(label: "glimmerdeep.listener"))
        }
    }

    public func stop() { listener.cancel() }
}

/// A game that a different Mac shows on the local network.
public struct FoundGame: Sendable, Identifiable, Hashable {
    public let name: String
    public let endpoint: NWEndpoint
    public var id: NWEndpoint { endpoint }
}

/// Finds games on the local network.
public final class GameFinder: Sendable {
    private let browser = NWBrowser(for: .bonjour(type: bonjourServiceType, domain: nil), using: .tcp)

    public init(update: @escaping @Sendable ([FoundGame]) -> Void) {
        browser.browseResultsChangedHandler = { results, _ in
            update(results.compactMap { result in
                guard case .service(let name, _, _, _) = result.endpoint else { return nil }
                return FoundGame(name: name, endpoint: result.endpoint)
            }.sorted { $0.name < $1.name })
        }
        browser.start(queue: .main)
    }

    public func stop() { browser.cancel() }
}
