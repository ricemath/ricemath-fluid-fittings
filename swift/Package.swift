// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathFluidFittings",
    products: [
        .library(name: "RiceMathFluidFittings", targets: ["RiceMathFluidFittings"]),
        .executable(name: "RiceMathFluidFittingsExample", targets: ["RiceMathFluidFittingsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFluidFittings", path: "Sources/CRiceMathFluidFittings"),
        .target(
            name: "RiceMathFluidFittings",
            dependencies: ["CRiceMathFluidFittings"],
            path: "Sources/RiceMathFluidFittings"
        ),
        .executableTarget(
            name: "RiceMathFluidFittingsExample",
            dependencies: ["RiceMathFluidFittings"],
            path: "Sources/RiceMathFluidFittingsExample"
        ),
        .testTarget(
            name: "RiceMathFluidFittingsTests",
            dependencies: ["RiceMathFluidFittings"],
            path: "tests/RiceMathFluidFittingsTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
