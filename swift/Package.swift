// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathDimensional",
    products: [
        .library(name: "RiceMathDimensional", targets: ["RiceMathDimensional"]),
        .executable(name: "RiceMathDimensionalExample", targets: ["RiceMathDimensionalExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathDimensional"),
        .target(name: "RiceMathDimensional", dependencies: ["CRiceMathDimensional"]),
        .executableTarget(
            name: "RiceMathDimensionalExample",
            dependencies: ["RiceMathDimensional"],
            path: "examples"
        ),
        .testTarget(
            name: "RiceMathDimensionalTests",
            dependencies: ["RiceMathDimensional"],
            path: "tests/RiceMathDimensionalTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
