// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "misr-al-raqm-al-qawmi-with-swift",
    platforms: [.macOS(.v10_15), .iOS(.v13), .tvOS(.v13), .watchOS(.v6)],
    products: [
        .library(name: "PublicProjectsMisrAlRaqmAlQawmi", targets: ["PublicProjectsMisrAlRaqmAlQawmi"]),
    ],
    targets: [
        .target(name: "PublicProjectsMisrAlRaqmAlQawmi", path: "implementations/swift/Sources/PublicProjectsMisrAlRaqmAlQawmi"),
        .testTarget(name: "PublicProjectsMisrAlRaqmAlQawmiTests", dependencies: ["PublicProjectsMisrAlRaqmAlQawmi"], path: "implementations/swift/Tests/PublicProjectsMisrAlRaqmAlQawmiTests"),
    ]
)
