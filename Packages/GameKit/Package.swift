// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "GameKit",
    platforms: [.macOS(.v26)],
    products: [
        .library(name: "GameCore", targets: ["GameCore"]),
        .library(name: "GameNet", targets: ["GameNet"]),
        .library(name: "GameRender", targets: ["GameRender"]),
        .library(name: "GameAudio", targets: ["GameAudio"]),
        .executable(name: "GlimmerTool", targets: ["GlimmerTool"]),
    ],
    targets: [
        .target(name: "GameCore"),
        .target(name: "GameNet", dependencies: ["GameCore"]),
        .target(name: "GameRender", dependencies: ["GameCore"]),
        .target(name: "GameAudio"),
        .executableTarget(name: "GlimmerTool", dependencies: ["GameCore", "GameRender"]),
        .testTarget(name: "GameCoreTests", dependencies: ["GameCore"]),
        .testTarget(name: "GameNetTests", dependencies: ["GameCore", "GameNet"]),
        .testTarget(name: "GameAudioTests", dependencies: ["GameAudio"]),
        .testTarget(name: "GameRenderTests", dependencies: ["GameCore", "GameRender"]),
    ]
)
