// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathFiniteMath",
    products: [
        .library(name: "RiceMathFiniteMath", targets: ["RiceMathFiniteMath"])
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFiniteMath", path: "Sources/CRiceMathFiniteMath"),
        .target(name: "RiceMathFiniteMath", dependencies: ["CRiceMathFiniteMath"]),
        .executableTarget(
            name: "RiceMathFiniteMathExample",
            dependencies: ["RiceMathFiniteMath"]
        ),
        .testTarget(
            name: "RiceMathFiniteMathTests",
            dependencies: ["RiceMathFiniteMath"],
            path: "tests/RiceMathFiniteMathTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
