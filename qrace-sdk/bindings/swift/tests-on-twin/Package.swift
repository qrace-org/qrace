// swift-tools-version: 6.0
// This code is part of alqontrol.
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

// The packages are unpacked beside this one by scripts/test-on-twin.sh.
let packages: [Target.Dependency] = [
    .product(name: "Alqontrol", package: "alqontrol"),
    .product(name: "Rfqontrol", package: "rfqontrol"),
]

let package = Package(
    name: "tests-on-twin",
    platforms: [.macOS(.v14)],
    dependencies: [.package(path: "../alqontrol"), .package(path: "../rfqontrol")],
    targets: [
        .executableTarget(name: "tests", dependencies: packages),
        .executableTarget(name: "example", dependencies: packages),
    ]
)
