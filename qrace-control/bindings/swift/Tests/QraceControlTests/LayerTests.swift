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


import Testing

@testable import QraceControl

/// The generated layer against the library: what the package itself does not use of it.
struct LayerTests {
    @Test("The library that is loaded says the version of its source")
    func readsVersion() throws {
        #expect(try QraceControlLayer.getVersion() == QraceControlLayer.version)
        #expect(try QraceTwinLayer.getVersion() == QraceTwinLayer.version)
    }

    @Test("An error is read on the thread that failed")
    func readsErrorsByThread() async {
        await withTaskGroup(of: Int.self) { group in
            for (program, line) in [("¤", 1), ("qubit q;\n\n  ¤", 3)] {
                group.addTask {
                    (0..<200).count { _ in
                        let error = #expect(throws: ControlError.self) {
                            try QraceControlLayer.qasmParse(qasm: program)
                        }
                        return error?.line != line
                    }
                }
            }
            for await misplaced in group {
                #expect(misplaced == 0)
            }
        }
    }

    @Test("Structs cross both ways with their arrays")
    func copiesStructs() throws {
        let program = """
            qubit q; bit c; c = measure q;
            output int[8] sign; sign = 1 - 2 * int(c);
            output array[bool, 2] flags; flags[0] = bool(c); flags[1] = true;
            """
        let result = QraceControlLayer.AcquisitionResult(
            label: "c",
            protocol_: .thresholdedIqIntegration,
            binMode: .append,
            repetitions: 2,
            kind: .thresholded,
            values: [1, 0]
        )

        let outputs = try QraceControlLayer.computeOutputs(
            qasm: program, options: nil, results: [result], repetitions: 2)
        let flags = try QraceControlLayer.outputsGet(outputs: outputs, index: 0)
        let sign = try QraceControlLayer.outputsGet(outputs: outputs, index: 1)

        #expect(flags.name == "flags")
        #expect(flags.shape == [2])
        #expect(flags.bools == [true, true, false, true])
        #expect(sign.integers == [-1, 1])
        #expect(sign.bools.isEmpty)
        let numbers = try QraceControlLayer.qbloxJoinBits(results: [result], register: "c")
        #expect(try QraceControlLayer.numbersGet(numbers: numbers) == [1, 0])
    }

    @Test("Arrays that share a length must be as long as each other")
    func checksLengths() throws {
        _ = try QraceControlLayer.operationStretchDelay(duration: 1e-7, names: ["a", "b"], factors: [0.5, 2])
        #expect(throws: ControlError.self) {
            try QraceControlLayer.operationStretchDelay(duration: 1e-7, names: ["a", "b"], factors: [0.5])
        }
    }

    @Test("Arrays in place cross both ways")
    func copiesArraysInPlace() throws {
        let coupler = QraceTwinLayer.Coupler(
            name: "c0",
            transmons: ["q0", "q1"],
            maxFrequency: 7e9,
            anharmonicity: -100e6,
            couplings: [80e6, 90e6],
            fluxPerCurrent: 1,
            fluxPerAmplitude: 1
        )
        var values = QraceTwinLayer.ChipValues(
            transmons: ["q0", "q1"].map(makeTransmon),
            resonators: ["q0", "q1"].map(makeResonator),
            couplers: [coupler]
        )

        let read = try QraceTwinLayer.chipGetValues(chip: QraceTwinLayer.chipNew(values: values))

        #expect(read.couplers == [coupler])
        #expect(read.transmons == values.transmons)
        #expect(read.noiseSeed == nil)
        values.couplers[0].transmons = ["q0"]
        #expect(throws: ControlError.self) { try QraceTwinLayer.chipNew(values: values) }
    }

    private func makeTransmon(_ name: String) -> QraceTwinLayer.Transmon {
        QraceTwinLayer.Transmon(
            name: name, frequency: 4.8e9, anharmonicity: -230e6, rabiFrequency: 25e6, t1: 60e-6, t2: 50e-6)
    }

    private func makeResonator(_ name: String) -> QraceTwinLayer.Resonator {
        QraceTwinLayer.Resonator(
            name: name,
            frequency: 6.5e9,
            dispersiveShift: -1e6,
            bareFrequency: 6.502e9,
            criticalAmplitude: 0.5,
            internalQuality: 1e6,
            couplingQuality: 2e4
        )
    }
}
