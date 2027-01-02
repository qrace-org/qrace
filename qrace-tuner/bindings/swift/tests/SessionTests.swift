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
import QraceTuner
import Testing

/// Sessions on a twin of a chip.
@Suite(.serialized)
struct SessionTests {
    private let resonator = "resonator_spectroscopy"
    private let rabiNodes = ["resonator_spectroscopy", "qubit_01_spectroscopy", "rabi_oscillations"]

    /// Keeps what a tune says of its progress.
    private actor Diary {
        var lines: [String] = []

        func add(_ progress: TuneProgress) {
            let step = progress.run == nil ? "start" : "end"
            lines.append("\(step) \(progress.node) \(progress.elements.joined(separator: ","))")
        }
    }

    private struct Enough: Error {}

    @Test("A qubit is tuned, and each node is told as it starts and ends")
    func tunesQubit() async throws {
        try await TwoTransmons.withSession { session in
            let diary = Diary()

            let runs = try await session.tune("rabi_oscillations") { await diary.add($0) }

            #expect(runs.map(\.node) == rabiNodes)
            #expect(await diary.lines == rabiNodes.flatMap { ["start \($0) q06", "end \($0) q06"] })
            let frequency = try #require(runs[1].fits["q06"]?["frequency"])
            #expect(abs(frequency.value - 4.8e9) < 1e6)
            #expect(try await session.getDeviceState().toJSON().contains("rabi_oscillations"))
            #expect(try await session.getDeviceFile().contains("defcal"))
        }
    }

    @Test("What a node measured has an I and a Q for each point of its axes")
    func givesDataset() async throws {
        try await TwoTransmons.withSession { session in
            let run = try await session.runNode(resonator)

            let variable = try #require(run.dataset.variables["yq06"])
            #expect(!variable.real.isEmpty)
            #expect(variable.real.count == variable.shape.reduce(1, *))
            #expect(variable.imaginary?.count == variable.real.count)
            #expect(variable.axes.count == variable.shape.count)
        }
    }

    @Test("What a session records is analysed to the same fits")
    func recordsDataset() async throws {
        let twin = try TwoTransmons.startTwin()
        defer { twin.stop() }
        let output = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString).path
        defer { try? FileManager.default.removeItem(atPath: output) }
        let session = try await TwoTransmons.openSession(twin.clusterAddress, output: output)

        let run = try await session.runNode(resonator)

        let files = try FileManager.default.subpathsOfDirectory(atPath: output)
        let file = try #require(files.first { $0.hasSuffix("/dataset.json") })
        let folder = "\(output)/\(file.dropLast("/dataset.json".count))"
        let recorded = try await Dataset(contentsOfFolder: folder)
        #expect(recorded.variables["yq06"]?.real == run.dataset.variables["yq06"]?.real)
        #expect(try await analyse(resonator, folder: folder, element: "q06") == run.fits["q06"])
    }

    @Test("A session starts from what an earlier one found")
    func startsFromEarlierState() async throws {
        let twin = try TwoTransmons.startTwin()
        defer { twin.stop() }
        let earlier = try await TwoTransmons.openSession(twin.clusterAddress)
        _ = try await earlier.tune(resonator)
        let state = try await earlier.getDeviceState()
        earlier.close()

        let session = try await TwoTransmons.openSession(twin.clusterAddress, start: state)
        let runs = try await session.tune("qubit_01_spectroscopy")

        #expect(runs.map(\.node) == ["qubit_01_spectroscopy"])
    }

    @Test("Nodes run in the order given")
    func runsNodesInOrder() async throws {
        try await TwoTransmons.withSession { session in
            let nodes = [resonator, "qubit_01_spectroscopy", resonator]

            let runs = try await session.runNodes(nodes)

            #expect(runs.map(\.node) == nodes)
        }
    }

    @Test("A stopped tune throws, and the session goes on")
    func stopsTune() async throws {
        try await TwoTransmons.withSession { session in
            let error = try await getError {
                _ = try await session.tune("rabi_oscillations") { progress in
                    if progress.run != nil {
                        session.stop()
                    }
                }
            }

            #expect(error.kind == .stopped)
            let run = try await session.runNode(resonator)
            #expect(run.fits["q06"] != nil)
        }
    }

    @Test("Closing the session stops its tune")
    func stopsTuneByClosing() async throws {
        try await TwoTransmons.withSession { session in
            let error = try await getError {
                _ = try await session.tune("rabi_oscillations") { _ in session.close() }
            }

            #expect(error.kind == .stopped)
        }
    }

    @Test("What the closure throws ends the tune, and the session goes on")
    func endsTuneByThrowing() async throws {
        try await TwoTransmons.withSession { session in
            await #expect(throws: Enough.self) {
                try await session.tune("rabi_oscillations") { _ in throw Enough() }
            }

            let run = try await session.runNode(resonator)
            #expect(run.fits["q06"] != nil)
        }
    }

    @Test("A cancelled task ends its tune")
    func endsTuneByCancelling() async throws {
        try await TwoTransmons.withSession { session in
            let tuning = Task {
                try await session.tune("rabi_oscillations") { _ in withUnsafeCurrentTask { $0?.cancel() } }
            }

            await #expect(throws: CancellationError.self) { try await tuning.value }
            let run = try await session.runNode(resonator)
            #expect(run.fits["q06"] != nil)
        }
    }

    @Test("A task that is cancelled already runs no node")
    func startsNoTuneWhenCancelled() async throws {
        let twin = try TwoTransmons.startTwin()
        defer { twin.stop() }
        let output = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString).path
        defer { try? FileManager.default.removeItem(atPath: output) }
        let session = try await TwoTransmons.openSession(twin.clusterAddress, output: output)
        defer { session.close() }

        let tuning = Task {
            withUnsafeCurrentTask { $0?.cancel() }
            return try await session.tune("rabi_oscillations")
        }

        await #expect(throws: CancellationError.self) { try await tuning.value }
        let files = try FileManager.default.subpathsOfDirectory(atPath: output)
        #expect(!files.contains { $0.hasSuffix("dataset.json") })
    }

    @Test("Another call while a tune runs is refused at once")
    func refusesCallDuringTune() async throws {
        try await TwoTransmons.withSession { session in
            let error = try await getError {
                _ = try await session.tune(resonator) { _ in _ = try await session.runNode(resonator) }
            }

            #expect(error.kind == .invalidInput)
            #expect(error.message.contains("in a tune"))
        }
    }

    @Test("A node that is not known is refused")
    func refusesUnknownNode() async throws {
        try await TwoTransmons.withSession { session in
            let error = try await getError { _ = try await session.tune("rabi") }

            #expect(error.kind == .invalidInput)
            #expect(error.message.contains("rabi"))
        }
    }

    @Test("A cluster that is not there is a connection error")
    func reportsMissingCluster() async throws {
        let error = try await getError { _ = try await TwoTransmons.openSession("127.0.0.1:1") }

        #expect(error.kind == .connection)
    }

    @Test("A closed session is refused")
    func refusesClosedSession() async throws {
        try await TwoTransmons.withSession { session in
            session.close()
            session.close()
            session.stop()

            let error = try await getError { _ = try await session.runNode(resonator) }

            #expect(error.kind == .connection)
            #expect(error.message == "the session is closed")
        }
    }

    @Test("An SPI configuration without its port, and a wrong timeout, are refused")
    func refusesWrongArguments() async throws {
        let spiConfig = try SpiConfig(contentsOfFile: "spi_config.toml")

        let withoutPort = try await getError {
            _ = try await TwoTransmons.openSession("127.0.0.1:1", spiConfig: spiConfig)
        }
        let withoutTime = try await getError {
            _ = try await TwoTransmons.openSession("127.0.0.1:1", timeout: .zero)
        }

        #expect(withoutPort.kind == .invalidInput)
        #expect(withoutTime.kind == .invalidInput)
    }

    @Test("A program and a current beyond a limit fail before they are played or set")
    func refusesBeyondLimits() async throws {
        let twin = try TwoTransmons.startTwin()
        defer { twin.stop() }
        let text = try String(contentsOfFile: "limits.toml", encoding: .utf8)
        func runLimited(_ limit: String, _ lower: String, _ node: String) async throws -> NodeRun {
            let session = try await TwoTransmons.openSession(
                twin.clusterAddress,
                qubits: ["q06", "q07"],
                couplers: ["q06_q07"],
                spiConfig: SpiConfig(contentsOfFile: "spi_config.toml"),
                spiPort: twin.rackAddresses["spi"],
                limits: Limits(toml: text.replacingOccurrences(of: limit, with: lower))
            )
            defer { session.close() }
            return try await session.runNode(node)
        }

        let within = try await runLimited("readout = 1.0", "readout = 1.0", resonator)
        let program = try await getError { _ = try await runLimited("readout = 1.0", "readout = 0.01", resonator) }
        let current = try await getError {
            _ = try await runLimited(
                "max_current = 3e-3", "max_current = 1e-6", "resonator_spectroscopy_vs_current")
        }

        #expect(within.failures.isEmpty)
        #expect(program.kind == .invalidInput)
        #expect(program.message.contains("max_amplitude"))
        #expect(current.kind == .invalidInput)
        #expect(current.message.contains("max_current"))
    }

    @Test("A CZ is tuned, and the seed file of the backend holds it")
    func tunesCZ() async throws {
        let twin = try TwoTransmons.startTwin()
        defer { twin.stop() }

        let session = try await TwoTransmons.openSession(
            twin.clusterAddress,
            qubits: ["q06", "q07"],
            couplers: ["q06_q07"],
            spiConfig: SpiConfig(contentsOfFile: "spi_config.toml"),
            spiPort: twin.rackAddresses["spi"]
        )

        let runs = try await session.tune("cz_local_phases")

        #expect(runs.last?.node == "cz_local_phases")
        #expect(runs.last?.failures.isEmpty == true)
        #expect(try await session.getDeviceFile().contains("defcal cz"))
        let seed = try await session.getDeviceState().toCalibrationSeed()
        #expect(seed.contains(/full_name = "q06_q07"[^\[]*cz_pulse_duration_constant/))
    }
}
