// swift-tools-version: 5.9

import PackageDescription

let package = Package(
    name: "MevAppleToolkit",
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
        .library(name: "MevAppleSwiftTerm", targets: ["MevAppleSwiftTerm"]),
    ],
    dependencies: [
        .package(url: "https://github.com/migueldeicaza/SwiftTerm", "1.20.0"..<"1.99.0"),
    ],
    targets: [
        .target(
            name: "MevApplePlatform",
            path: "apple/MevAppleKit/Sources/MevApplePlatform"
        ),
        .target(
            name: "MevAppleKeychain",
            path: "apple/MevAppleKit/Sources/MevAppleKeychain"
        ),
        .target(
            name: "MevAppleNetwork",
            path: "apple/MevAppleKit/Sources/MevAppleNetwork"
        ),
        .target(
            name: "MevApplePerf",
            path: "apple/MevAppleKit/Sources/MevApplePerf"
        ),
        .target(
            name: "MevAppleQR",
            path: "apple/MevAppleKit/Sources/MevAppleQR"
        ),
        .target(
            name: "MevAppleCrux",
            path: "apple/MevAppleKit/Sources/MevAppleCrux"
        ),
        .target(
            name: "MevAppleSwiftUI",
            dependencies: ["MevApplePlatform", "MevAppleQR"],
            path: "apple/MevAppleKit/Sources/MevAppleSwiftUI"
        ),
        .target(
            name: "MevAppleFiles",
            dependencies: ["MevApplePlatform", "MevAppleSwiftUI"],
            path: "apple/MevAppleKit/Sources/MevAppleFiles"
        ),
        .target(
            name: "MevAppleTerminal",
            dependencies: ["MevApplePlatform", "MevAppleSwiftUI"],
            path: "apple/MevAppleKit/Sources/MevAppleTerminal"
        ),
        .target(
            name: "MevAppleSwiftTerm",
            dependencies: [
                "MevApplePlatform",
                "MevAppleTerminal",
                .product(name: "SwiftTerm", package: "SwiftTerm"),
            ],
            path: "apple/MevAppleSwiftTerm/Sources/MevAppleSwiftTerm"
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
            ],
            path: "apple/MevAppleKit/Tests/MevAppleKitTests"
        ),
    ]
)
