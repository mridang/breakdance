public protocol Store {
    func load() -> Int
    func save(_ v: Int)
}
