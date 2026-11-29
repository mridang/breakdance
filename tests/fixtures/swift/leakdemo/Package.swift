// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "LeakDemo",
    products: [.library(name: "DemoLib", targets: ["DemoLib"])],
    dependencies: [.package(path: "dep")],
    targets: [
        .target(name: "DemoLib", dependencies: [.product(name: "Dep", package: "dep")]),
    ]
)
