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

import Foundation

/// A stand-in for a server that knows quantum computers, `crates/remote/stand-in`, which runs as long as the tests.
final class StandIn: @unchecked Sendable {
    /// The one all tests share, started by the first that asks. It stops when its input ends, with the tests.
    static let shared = Result { try StandIn() }

    let url: String
    private let process = Process()

    private init() throws {
        let output = Pipe()
        process.executableURL = URL(filePath: "/usr/bin/env")
        process.arguments = ["cargo", "run", "--quiet", "--release", "--locked", "--package", "alqontrol-stand-in"]
        process.currentDirectoryURL = URL(filePath: Repository.getPath(""))
        process.standardInput = Pipe()
        process.standardOutput = output
        try process.run()

        var line = Data()
        while !line.contains(UInt8(ascii: "\n")) {
            let part = output.fileHandleForReading.availableData
            if part.isEmpty {
                throw CocoaError(.fileReadUnknown)
            }
            line += part
        }
        url = String(decoding: line, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
    }
}
