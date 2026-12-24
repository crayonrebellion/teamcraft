// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "GameKit",
    platforms: [.macOS(.v26)],
    products: [
        .library(name: "GameCore", targets: ["GameCore"]),
    ],
    targets: [
        .target(name: "GameCore"),
        .testTarget(name: "GameCoreTests", dependencies: ["GameCore"]),
    ]
)
