/// A public type declared in a separate (dependency) package.
public struct Headers {
    public var values: [String: String]

    public init(values: [String: String] = [:]) {
        self.values = values
    }
}
