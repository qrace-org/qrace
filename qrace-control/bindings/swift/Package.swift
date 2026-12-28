// swift-tools-version: 6.0
// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.


import PackageDescription

// The libraries are built for each system by scripts/build-libraries.sh. A program looks for them where they
// are now, so the folder of the package stays where it is.
#if os(macOS)
    let system = "macos-arm64"
#elseif arch(arm64)
    let system = "linux-arm64"
#else
    let system = "linux-x86_64"
#endif
let libraryFolder = "\(Context.packageDirectory)/lib/\(system)"

let package = Package(
    name: "rfqontrol",
    platforms: [.macOS(.v14)],
    products: [
        .library(name: "Rfqontrol", targets: ["Rfqontrol"])
    ],
    targets: [
        .systemLibrary(name: "CRfqontrol"),
        .systemLibrary(name: "CRfqontrolTwin"),
        .target(
            name: "Rfqontrol",
            dependencies: ["CRfqontrol", "CRfqontrolTwin"],
            linkerSettings: [
                .unsafeFlags(["-L\(libraryFolder)", "-Xlinker", "-rpath", "-Xlinker", libraryFolder])
            ]
        ),
        .testTarget(name: "RfqontrolTests", dependencies: ["Rfqontrol"]),
    ]
)
