// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.



import Foundation

/// The emulator of qrace-control, run as a program of its own.
struct Emulator {
    /// Where it listens.
    let address: String
    private let process: Process

    /// Starts an emulator of `qblox` or `spirack`. Stop it once it is used no more.
    init(_ arguments: [String]) throws {
        let target = ProcessInfo.processInfo.environment["CARGO_TARGET_DIR"] ?? "../../target"
        let output = Pipe()
        process = Process()
        // Of a relative path that starts with `..`, macOS 27 loses the start.
        process.executableURL = URL(fileURLWithPath: "\(target)/release/qrace-instruments-emulator")
            .standardizedFileURL
        process.arguments = arguments
        process.standardOutput = output
        try process.run()
        var line: [UInt8] = []
        while let byte = try output.fileHandleForReading.read(upToCount: 1)?.first, byte != UInt8(ascii: "\n") {
            line.append(byte)
        }
        address = String(decoding: line, as: UTF8.self).split(separator: " ").last.map(String.init) ?? ""
    }

    func stop() {
        // Foundation may start it with SIGTERM blocked, so `terminate()` would leave it running.
        kill(process.processIdentifier, SIGKILL)
        process.waitUntilExit()
    }
}
