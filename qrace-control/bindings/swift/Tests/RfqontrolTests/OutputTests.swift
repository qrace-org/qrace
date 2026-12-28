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



import Rfqontrol
import Testing

struct OutputTests {
    private let program = """
        include "stdgates.inc";
        qubit q;
        reset q;
        x q;
        bit c;
        c = measure q;
        output int[8] sign; sign = 1 - 2 * int(c);
        output float half; half = 0.5 * float(int(c));
        output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2;
        output bit copy; copy = c;
        """

    @Test("The outputs are worked out from the bits of each shot")
    func computesOutputs() async throws {
        let twin = try TwoQubits.startTwin(TwinOptions(seed: 7))
        defer { twin.stop() }
        let cluster = try await Cluster.connect(to: twin.clusterAddress)
        let results = try await cluster.run(TwoQubits.compile(program, CompileOptions(repetitions: 5)))
        guard case .thresholded(let measured) = try #require(results["c"]).values else {
            Issue.record("the program measures bits")
            return
        }
        let bits = measured.map { Int($0) }

        let outputs = try computeOutputs(program, results: results, repetitions: 5)

        let sign = try #require(outputs["sign"])
        #expect(sign.kind == .int && sign.width == 8 && sign.shape.isEmpty)
        #expect(sign.values == .integers(bits.map { 1 - 2 * $0 }))
        #expect(outputs["half"]?.values == .numbers(bits.map { 0.5 * Double($0) }))
        #expect(outputs["pair"]?.shape == [2])
        #expect(outputs["pair"]?.values == .integers(bits.flatMap { [$0, 2] }))
        #expect(outputs["copy"]?.values == .booleans(bits.map { $0 == 1 }))
        #expect(throws: RfqontrolError.self) {
            _ = try computeOutputs(program, results: [:], repetitions: 5)
        }
    }

    @Test("The bits of a register are joined into a number a shot")
    func joinsBits() throws {
        let results = ["c[0]": makeBits([1, 0, 1]), "c[1]": makeBits([0, 0, 1])]

        #expect(try joinBits(results, register: "c") == [1, 0, 3])
        #expect(throws: RfqontrolError.self) { _ = try joinBits(results, register: "d") }
    }

    private func makeBits(_ bits: [Double]) -> AcquisitionResult {
        AcquisitionResult(
            acquisitionProtocol: .thresholdedIqIntegration,
            binMode: .append,
            repetitions: bits.count,
            values: .thresholded(bits)
        )
    }
}
