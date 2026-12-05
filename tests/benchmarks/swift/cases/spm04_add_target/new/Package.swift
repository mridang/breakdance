// swift-tools-version:4.2
import PackageDescription
let package = Package(
    name: "Bar",
    products: [
        .library(name: "Baz", targets: ["Baz"]),
        .library(name: "Qux", targets: ["Qux", "Foo"]),
    ],
    targets: [
        .target(name: "Baz"),
        .target(name: "Qux"),
        .target(name: "Foo")
    ]
)
