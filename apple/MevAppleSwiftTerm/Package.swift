// swift-tools-version: 5.9

import PackageDescription

let package = Package(
    name: "MevAppleSwiftTerm",
    platforms: [.iOS(.v17), .macOS(.v14)],
    products: [
        .library(name: "MevAppleSwiftTerm", targets: ["MevAppleSwiftTerm"]),
    ],
    dependencies: [
        .package(path: "../MevAppleKit"),
        .package(url: "https://github.com/migueldeicaza/SwiftTerm", "1.20.0"..<"1.99.0"),
    ],
    targets: [
        .target(
            name: "MevAppleSwiftTerm",
            dependencies: [
                .product(name: "MevApplePlatform", package: "MevAppleKit"),
                .product(name: "MevAppleTerminal", package: "MevAppleKit"),
                "SwiftTerm",
            ]
        ),
    ]
)
