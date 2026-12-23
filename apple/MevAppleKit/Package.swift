// swift-tools-version: 5.9

import PackageDescription

let package = Package(
    name: "MevAppleKit",
    platforms: [.iOS(.v17), .macOS(.v14)],
    products: [
        .library(name: "MevApplePlatform", targets: ["MevApplePlatform"]),
        .library(name: "MevAppleKeychain", targets: ["MevAppleKeychain"]),
        .library(name: "MevAppleNetwork", targets: ["MevAppleNetwork"]),
        .library(name: "MevApplePerf", targets: ["MevApplePerf"]),
        .library(name: "MevAppleQR", targets: ["MevAppleQR"]),
        .library(name: "MevAppleCrux", targets: ["MevAppleCrux"]),
        .library(name: "MevAppleSwiftUI", targets: ["MevAppleSwiftUI"]),
        .library(name: "MevAppleFiles", targets: ["MevAppleFiles"]),
        .library(name: "MevAppleTerminal", targets: ["MevAppleTerminal"]),
    ],
    targets: [
        .target(name: "MevApplePlatform"),
        .target(name: "MevAppleKeychain"),
        .target(name: "MevAppleNetwork"),
        .target(name: "MevApplePerf"),
        .target(name: "MevAppleQR"),
        .target(name: "MevAppleCrux"),
        .target(
            name: "MevAppleSwiftUI",
            dependencies: ["MevApplePlatform", "MevAppleQR"]
        ),
        .target(
            name: "MevAppleFiles",
            dependencies: ["MevApplePlatform", "MevAppleSwiftUI"]
        ),
        .target(
            name: "MevAppleTerminal",
            dependencies: ["MevApplePlatform", "MevAppleSwiftUI"]
        ),
        .testTarget(
            name: "MevAppleKitTests",
            dependencies: [
                "MevApplePlatform",
                "MevAppleKeychain",
                "MevApplePerf",
                "MevAppleQR",
                "MevAppleCrux",
                "MevAppleSwiftUI",
                "MevAppleFiles",
                "MevAppleTerminal",
            ]
        ),
    ]
)
