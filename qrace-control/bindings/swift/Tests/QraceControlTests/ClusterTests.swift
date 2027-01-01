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
import QraceControl
import Testing

struct ClusterTests {
    /// A pulse that is read as a point of the IQ plane.
    private let readPoint = """
        OPENQASM 3;
        defcalgrammar "openpulse";
        bit point;
        cal {
          port q0_res;
          frame q0_ro = newframe(q0_res, 6.4995e9, 0.0);
          @qrace.clock q0.ro
          frame q0_acquire = newframe(q0_res, 6.4995e9, 0.0);
          play(q0_ro, constant(0.05, 1200ns));
          delay[100ns] q0_acquire;
          point = capture_v1(q0_acquire, 1us);
        }
        """

    @Test("A cluster says what it is and has")
    func identifiesItself() async throws {
        let twin = try TwoQubits.startTwin()
        defer { twin.stop() }
        let cluster = try await Cluster.connect(to: twin.clusterAddress)

        let modules = try await cluster.getModules()

        #expect(try await cluster.getIdentity().manufacturer == "Qblox")
        #expect(modules.keys.sorted() == [2, 4, 6])
        #expect(modules[4]?.model == "cluster_qrm")
        #expect(modules[4]?.isRF == true)
    }

    @Test("A program runs from its start to its bits")
    func runsProgram() async throws {
        let results = try await runOnTwin(TwoQubits.one, 50)

        let result = try #require(results["c"])
        #expect(results.count == 1)
        #expect(result.acquisitionProtocol == .thresholdedIqIntegration)
        #expect(result.binMode == .append)
        #expect(result.repetitions == 50)
        #expect(result.values == .thresholded(Array(repeating: 1, count: 50)))
    }

    @Test("A run is stopped while it is waited for")
    func stopsRun() async throws {
        let instructions = try TwoQubits.compile(TwoQubits.one)
        let twin = try TwoQubits.startTwin()
        defer { twin.stop() }
        let cluster = try await Cluster.connect(to: twin.clusterAddress)
        try await cluster.prepare(instructions)
        try await cluster.arm(instructions)
        // It runs until the sequencer that it synchronizes with, which is not started.
        try await cluster.startSequencer(slot: 2, sequencer: 0)
        let waiting = Task { try await cluster.waitUntilDone(instructions) }
        try await Task.sleep(for: .milliseconds(50))

        try cluster.stopRun()

        let error = await #expect(throws: ControlError.self) { try await waiting.value }
        #expect(error?.kind == .stopped)
        #expect(try await cluster.run(instructions).count == 1)
    }

    @Test("Two entangled qubits measure the same nearly always")
    func entanglesQubits() async throws {
        let program = try String(contentsOfFile: TwoQubits.getPath("bell.qasm"), encoding: .utf8)

        let results = try await runOnTwin(program, 200)

        let first = try getBits(results["c[0]"])
        let second = try getBits(results["c[1]"])
        #expect((60...140).contains(first.count { $0 == 1 }))
        #expect(zip(first, second).count { $0 == $1 } >= 170)
    }

    @Test("Points of the IQ plane are the same on twins of one seed")
    func readsPoints() async throws {
        let first = try await runOnTwin(readPoint, 4)
        let second = try await runOnTwin(readPoint, 4)

        guard case .iq(let points) = first["point"]?.values else {
            Issue.record("the values are no points")
            return
        }
        #expect(points.count == 4)
        #expect(points.allSatisfy { $0.i != 0 || $0.q != 0 })
        #expect(first == second)
    }

    @Test("Runs asked for at one time each get the results of their own program")
    func runsInTurn() async throws {
        let options = CompileOptions(repetitions: 20)
        let one = try TwoQubits.compile(TwoQubits.one, options)
        let zero = try TwoQubits.compile(TwoQubits.one.replacingOccurrences(of: "x q;", with: ""), options)
        let twin = try TwoQubits.startTwin()
        defer { twin.stop() }
        let cluster = try await Cluster.connect(to: twin.clusterAddress)

        try await withThrowingTaskGroup(of: (Bool, [Double]).self) { group in
            for index in 0..<6 {
                let isOne = index.isMultiple(of: 2)
                group.addTask {
                    let results = try await cluster.run(isOne ? one : zero)
                    return (isOne, try getBits(results["c"]))
                }
            }
            for try await (isOne, bits) in group {
                // Now and then a qubit decays while it is read.
                #expect((bits.reduce(0, +) > 10) == isOne)
            }
        }
    }

    @Test("Two clusters run the same instructions at one time")
    func sharesInstructions() async throws {
        let instructions = try TwoQubits.compile(TwoQubits.one, CompileOptions(repetitions: 20))

        let results = try await withThrowingTaskGroup(of: [String: AcquisitionResult].self) { group in
            for _ in 0..<2 {
                let twin = try TwoQubits.startTwin(TwinOptions(seed: 7))
                group.addTask {
                    defer { twin.stop() }
                    return try await Cluster.connect(to: twin.clusterAddress).run(instructions)
                }
            }
            return try await group.reduce(into: []) { $0.append($1) }
        }

        #expect(results.count == 2)
        #expect(results[0] == results[1])
    }

    @Test("A slot has the module it is told to")
    func takesModules() async throws {
        let twin = try TwoQubits.startTwin(TwinOptions(modules: [8: .qtm]))
        defer { twin.stop() }
        let cluster = try await Cluster.connect(to: twin.clusterAddress)

        #expect(try await cluster.getModules()[8]?.model == "cluster_qtm")
        #expect(throws: ControlError.self) { try TwoQubits.startTwin(TwinOptions(modules: [-1: .qtm])) }
    }

    @Test("A chip and its wiring are read and written")
    func readsChip() throws {
        let chip = try Chip(contentsOfFile: TwoQubits.getPath("chip.toml"))
        let wiring = try Wiring(contentsOfFile: TwoQubits.getPath("wiring.toml"))

        #expect(try chip.toJSON().contains("\"transmons\""))
        #expect(try wiring.toJSON().contains("\"drives\""))
        #expect(throws: ControlError.self) { try Chip(toml: "transmons = 3") }
    }

    @Test("A cluster that is closed or not there is refused")
    func refusesClosedCluster() async throws {
        let twin = try TwoQubits.startTwin()
        let cluster = try await Cluster.connect(to: twin.clusterAddress)
        await cluster.close()
        await cluster.close()
        let closed = await #expect(throws: ControlError.self) { try await cluster.getIdentity() }
        #expect(closed?.kind == .connection)

        twin.stop()
        let stopped = await #expect(throws: ControlError.self) {
            try await Cluster.connect(to: twin.clusterAddress, timeout: .seconds(1))
        }
        #expect(stopped?.kind == .connection)
    }

    @Test("A run with a wrong timeout does not touch the cluster")
    func checksTimeoutFirst() async throws {
        let instructions = try TwoQubits.compile(TwoQubits.one)
        let twin = try TwoQubits.startTwin()
        defer { twin.stop() }
        let cluster = try await Cluster.connect(to: twin.clusterAddress)

        for timeout in [Duration.zero, .seconds(-1), .seconds(5_000_000)] {
            await #expect(throws: ControlError.self) { try await cluster.run(instructions, timeout: timeout) }
        }

        let error = await #expect(throws: ControlError.self) { try await cluster.getResults(instructions) }
        #expect(error?.message.contains("were the instructions prepared?") == true)
    }

    /// Runs a program on a twin of its own.
    private func runOnTwin(_ program: String, _ repetitions: Int) async throws -> [String: AcquisitionResult] {
        let instructions = try TwoQubits.compile(program, CompileOptions(repetitions: repetitions))
        let twin = try TwoQubits.startTwin(TwinOptions(seed: 7))
        defer { twin.stop() }
        return try await Cluster.connect(to: twin.clusterAddress).run(instructions)
    }
}

/// The bits that a result has.
private func getBits(_ result: AcquisitionResult?) throws -> [Double] {
    guard case .thresholded(let bits) = try #require(result).values else {
        Issue.record("the values are no bits")
        return []
    }
    return bits
}
