// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "GameKit",
    platforms: [.macOS(.v26)],
    products: [
        .library(name: "GameCore", targets: ["GameCore"]),
        .library(name: "GameRender", targets: ["GameRender"]),
        .executable(name: "GlimmerTool", targets: ["GlimmerTool"]),
    ],
    targets: [
        .target(name: "GameCore"),
        .target(name: "GameRender", dependencies: ["GameCore"]),
        .executableTarget(name: "GlimmerTool", dependencies: ["GameCore", "GameRender"]),
        .testTarget(name: "GameCoreTests", dependencies: ["GameCore"]),
        .testTarget(name: "GameRenderTests", dependencies: ["GameCore", "GameRender"]),
    ]
)
