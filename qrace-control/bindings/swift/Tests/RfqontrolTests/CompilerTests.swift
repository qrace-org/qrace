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


import Foundation
import Rfqontrol
import Testing

struct CompilerTests {
    @Test("A program is compiled for each cluster it runs on")
    func compilesForEachCluster() throws {
        let device = try DeviceConfig(contentsOfFile: TwoQubits.getPath("device.json"))
        let hardware = try HardwareConfig(contentsOfFile: TwoQubits.getPath("hardware.json"))

        let compiled = try compile(TwoQubits.one, device: device, hardware: hardware)

        #expect(Array(compiled.clusters.keys) == ["cluster"])
        #expect(compiled.generic.isEmpty)
    }

    @Test("A document is read the same from a file and from a text")
    func readsDocuments() throws {
        let device = try DeviceConfig(contentsOfFile: TwoQubits.getPath("device.json"))
        let hardware = try HardwareConfig(contentsOfFile: TwoQubits.getPath("hardware.json"))

        #expect(try DeviceConfig(json: try device.toJSON()).toJSON() == device.toJSON())
        #expect(try HardwareConfig(yaml: try hardware.toJSON()).toJSON() == hardware.toJSON())
        #expect(throws: RfqontrolError.self) { try DeviceConfig(contentsOfFile: "device.txt") }
        #expect(throws: CocoaError.self) { try DeviceConfig(contentsOfFile: "missing.json") }
    }

    @Test("A file with a zero byte is refused, and not read up to it")
    func refusesZeroByte() throws {
        let chip = try Chip(contentsOfFile: TwoQubits.getPath("chip.toml"))

        try withTemporaryFile(try chip.toJSON() + "\0garbage", extension: "json") { path in
            #expect(throws: RfqontrolError.self) { try Chip(contentsOfFile: path) }
        }
    }

    @Test("A file with a byte order mark is read without it")
    func readsByteOrderMark() throws {
        let device = try DeviceConfig(contentsOfFile: TwoQubits.getPath("device.json"))

        try withTemporaryFile(try "\u{FEFF}" + device.toJSON(), extension: "JSON") { path in
            let read = try DeviceConfig(contentsOfFile: path)
            #expect(try read.toJSON() == device.toJSON())
        }
    }

    @Test("Instructions are read back from the JSON they are written as")
    func readsInstructionsBack() throws {
        let json = try TwoQubits.compile(TwoQubits.one).toJSON()

        #expect(try ClusterInstructions(json: json).toJSON() == json)
    }

    @Test("An input is a number, a truth value or an array")
    func takesInputs() throws {
        let expected = try compileWithInput("int value", "value * 100ns", 3)
        let table = Input([7.0, 1.0, 2.0, 7.0], dimensions: [2, 2])

        #expect(try compileWithInput("float value", "value * 100ns", 3.0) == expected)
        #expect(try compileWithInput("float value", "value * 100ns", 3) == expected)
        #expect(try compileWithInput("duration value", "value", 3e-7) == expected)
        #expect(try compileWithInput("bool value", "(1 + 2 * int(value)) * 100ns", true) == expected)
        #expect(
            try compileWithInput("array[int, 2] value", "(value[0] + value[1]) * 100ns", Input([1, 2]))
                == expected)
        #expect(
            try compileWithInput("array[float, 2, 2] value", "(value[0, 1] + value[1, 0]) * 100ns", table)
                == expected)
    }

    @Test("An included file is given as its text")
    func takesIncludes() throws {
        let options = CompileOptions(includes: ["mine.inc": "include \"stdgates.inc\"; gate flip a { x a; }"])

        let included = try TwoQubits.compile("include \"mine.inc\"; qubit q; flip q; bit c = measure q;", options)

        let written = try TwoQubits.compile("include \"stdgates.inc\"; qubit q; x q; bit c = measure q;")
        #expect(try included.toJSON() == written.toJSON())
    }

    @Test("dt is as long as it is told to be")
    func takesTimeStep() throws {
        let options = CompileOptions(timeStep: 4e-9)

        let inSteps = try TwoQubits.compile("qubit q; delay[100dt] q; bit c = measure q;", options)

        let inTime = try TwoQubits.compile("qubit q; delay[400ns] q; bit c = measure q;")
        #expect(try inSteps.toJSON() == inTime.toJSON())
    }

    @Test("A mistake in a program is an error with where it is")
    func locatesMistakes() throws {
        let error = try #require(throws: RfqontrolError.self) { try TwoQubits.compile("qubit q;\n\n  ¤") }

        #expect(error.kind == .invalidInput)
        #expect(error.line == 3)
        #expect(error.column == 3)
        #expect(error.localizedDescription == error.message)
    }

    @Test("What cannot be used is refused")
    func refusesWhatCannotBeUsed() throws {
        let error = try #require(throws: RfqontrolError.self) {
            try TwoQubits.compile(TwoQubits.one, CompileOptions(maxOperations: 1))
        }
        #expect(error.kind == .unsupported)

        for options in [CompileOptions(repetitions: -1), CompileOptions(maxOperations: -1)] {
            let error = try #require(throws: RfqontrolError.self) { try TwoQubits.compile(TwoQubits.one, options) }
            #expect(error.kind == .invalidInput)
        }
        #expect(throws: RfqontrolError.self) { try TwoQubits.compile("qubit q;\0") }
    }

    @Test("Several tasks may compile with one configuration")
    func compilesAtTheSameTime() async throws {
        let device = try DeviceConfig(contentsOfFile: TwoQubits.getPath("device.json"))
        let hardware = try HardwareConfig(contentsOfFile: TwoQubits.getPath("hardware.json"))

        let texts = try await withThrowingTaskGroup(of: String.self) { group in
            for _ in 0..<8 {
                group.addTask {
                    let compiled = try compile(TwoQubits.one, device: device, hardware: hardware)
                    return try compiled.clusters["cluster"]!.toJSON()
                }
            }
            return try await group.reduce(into: Set<String>()) { $0.insert($1) }
        }

        #expect(texts.count == 1)
    }

    /// Compiles a program that declares one input and waits for as long as it says.
    private func compileWithInput(_ declaration: String, _ delay: String, _ value: Input) throws -> String {
        let program = "input \(declaration); qubit q; delay[\(delay)] q; bit c = measure q;"
        return try TwoQubits.compile(program, CompileOptions(inputs: ["value": value])).toJSON()
    }

    /// Writes a file for a test, and removes it once the test is done with it.
    private func withTemporaryFile(_ text: String, extension: String, _ test: (String) throws -> Void) throws {
        let file = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString)
            .appendingPathExtension(`extension`)
        try text.write(to: file, atomically: true, encoding: .utf8)
        defer { try? FileManager.default.removeItem(at: file) }
        try test(file.path)
    }
}
