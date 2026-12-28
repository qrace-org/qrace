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

struct TwinValueTests {
    @Test("A chip and a wiring of values are what their JSON says")
    func makesValues() throws {
        let chip = try makeChip().toJSON()
        let wiring = try makeWiring().toJSON()

        #expect(chip.contains("\"q0\"") && chip.contains("\"c01\""))
        #expect(wiring.contains("\"spi\""))
        #expect(throws: RfqontrolError.self) {
            _ = try Wiring(drives: [:], feedlines: [], synq: ["a"])
        }
    }

    @Test("A program runs on a twin of values")
    func runsOnValues() async throws {
        let instructions = try TwoQubits.compile(TwoQubits.one, CompileOptions(repetitions: 5))
        let twin = try Twin(chip: makeChip(), wiring: makeWiring(), options: TwinOptions(seed: 7))
        defer { twin.stop() }
        let cluster = try await Cluster.connect(to: twin.clusterAddress)

        let results = try await cluster.run(instructions)

        #expect(Array(twin.rackAddresses.keys) == ["spi"])
        #expect(results["c"]?.repetitions == 5)
    }

    @Test("A twin of two clusters listens on each")
    func startsTwoClusters() async throws {
        var plain = try String(contentsOfFile: TwoQubits.getPath("wiring.toml"), encoding: .utf8)
        plain = plain.replacingOccurrences(
            of: #"(source|sink) = \{ component = "cluster""#, with: #"$1 = { component = "readout""#,
            options: .regularExpression)
        let chip = try Chip(contentsOfFile: TwoQubits.getPath("chip.toml"))
        let wiring = try Wiring(toml: "synq = [\"cluster\", \"readout\"]\n" + plain)

        let twin = try Twin(
            chip: chip, wiring: wiring, options: TwinOptions(otherClusters: ["readout": OtherCluster()]))
        defer { twin.stop() }

        #expect(Array(twin.otherClusterAddresses.keys) == ["readout"])
        let drive = try await Cluster.connect(to: twin.clusterAddress)
        let readout = try await Cluster.connect(to: try #require(twin.otherClusterAddresses["readout"]))
        #expect(try await drive.getModules()[4] == nil)
        #expect(try await readout.getModules()[4] != nil)
    }

    private func makeChip() throws -> Chip {
        func makeTransmon(_ frequency: Double) -> Transmon {
            Transmon(frequency: frequency, anharmonicity: -230e6, rabiFrequency: 25e6, t1: 60e-6, t2: 50e-6)
        }
        func makeResonator(_ frequency: Double) -> Resonator {
            Resonator(
                frequency: frequency, dispersiveShift: -1e6, bareFrequency: frequency + 2e6, criticalAmplitude: 0.5,
                internalQuality: 1e6, couplingQuality: 2e4)
        }
        let coupler = Coupler(
            transmons: ["q0", "q1"], maxFrequency: 7e9, anharmonicity: -100e6, couplings: [80e6, 80e6],
            fluxPerAmplitude: 0.25, t1: 20e-6, t2: 20e-6, fluxOffset: 0.2, fluxPerCurrent: 20)
        return try Chip(
            transmons: ["q0": makeTransmon(4.8e9), "q1": makeTransmon(4.5e9)],
            resonators: ["q0": makeResonator(6.5e9), "q1": makeResonator(6.7e9)],
            couplers: ["c01": coupler],
            noiseSeed: 7
        )
    }

    private func makeWiring() throws -> Wiring {
        let readout = Connector(component: "cluster", slot: 4, index: 0)
        return try Wiring(
            drives: [
                "q0": Connector(component: "cluster", slot: 2, index: 0),
                "q1": Connector(component: "cluster", slot: 2, index: 1),
            ],
            feedlines: [
                Feedline(
                    transmons: ["q0", "q1"], source: Connector(component: "cluster", slot: 4, index: 0, gain: -20),
                    sink: readout, noise: 1e-3, delay: 100)
            ],
            fluxes: ["c01": FluxLine(port: Connector(component: "cluster", slot: 6, index: 0))],
            biases: ["c01": BiasLine(component: "spi", module: 4, dac: 1)]
        )
    }
}
