// swift-tools-version:4.2
import PackageDescription
let package = Package(
    name: "ProductTargetRemoved",
    products: [
        .library(name: "ProductTargetRemoved", targets: ["Foo"]),
    ],
    targets: [
        .target(name: "Foo"),
        .target(name: "Bar"),
    ]
)
