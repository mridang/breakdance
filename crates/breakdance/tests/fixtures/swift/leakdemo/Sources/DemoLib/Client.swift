import Dep

/// Public entry point.
public struct Client {
    private let transport: Transport

    public init(transport: Transport) {
        self.transport = transport
    }

    /// Public result type (fine).
    public func fetch() -> Response {
        transport.send("/")
    }

    /// Leaks a type from the dependency package (external leak).
    public func headers() -> Headers {
        Headers()
    }

    /// Leaks a type that is internal by convention: underscore name, not meant for callers (internal leak).
    public func peek() -> _Internals {
        _Internals(id: 0)
    }
}

/// Public result type.
public struct Response {
    public let status: Int

    public init(status: Int) {
        self.status = status
    }
}

/// Public protocol the caller implements.
public protocol Transport {
    func send(_ path: String) -> Response
}

/// Public so the API can name it, but underscore-prefixed: internal by convention.
public struct _Internals {
    public let id: Int

    public init(id: Int) {
        self.id = id
    }
}

/// Module-internal helper, present in the internal-level symbol graph only.
internal struct Cache {
    var entries: [String: Int] = [:]
}
