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
import Testing

@testable import Qrace

private let token = "app-token"
/// The signal that the stand-in gives of each measured bit.
private let signals = [0.5, 1.5].map { im in (0..<4).map { Complex(Double($0), im) } }

@Suite(.longCallLimit)
struct ProviderTests {
    private let url: String
    private let provider: Provider

    init() throws {
        url = try StandIn.shared.get().url
        provider = try Provider(url: url, token: token)
    }

    @Test("The backends of a server are listed")
    func listsBackends() async throws {
        let backends = try await provider.backends()

        #expect(backends.map(\.name) == ["sim_3q", "offline"])
        #expect(backends.map(\.isOnline) == [true, false])
        let simulator = try #require(backends.first)
        #expect(simulator.numQubits == 3)
        #expect(simulator.isSimulator)
        #expect(simulator.version == "2027.1.0-rc.5")
        #expect(simulator.description == "Three qubits in a row")
    }

    @Test("A circuit is fitted to a backend, run and counted")
    func runsCircuit() async throws {
        let backend = try await provider.getBackend("sim_3q")
        let fitted = try await transpile(try Circuits.makeBellPair(), target: try await backend.target())

        let job = try await backend.run(fitted.circuit, options: RunOptions(shots: 100))

        #expect(try await job.wait() == .done)
        let result = try await job.result()
        #expect(result.shots == 100)
        #expect(try result.getCounts() == ["00": 50, "11": 50])
    }

    @Test("Several circuits are one job")
    func runsSeveralCircuits() async throws {
        let backend = try await provider.getBackend("sim_3q")
        var measuredTwice = try Circuits.makeBellPair()
        try measuredTwice.measureAll()

        let result = try await backend.run([try Circuits.makeBellPair(), measuredTwice]).result()

        #expect(result.shots == 1024)
        #expect(try result.getCounts(circuit: 1) == ["00 00": 512, "11 11": 512])
        await expectRefused(.invalidInput, "there is no circuit 2") { _ = try result.getCounts(circuit: 2) }
        await expectRefused(.invalidInput, "circuit is -1") { _ = try result.getCounts(circuit: -1) }
    }

    @Test("The bits of each shot come in order")
    func readsMemory() async throws {
        let result = try await sendBellPair(RunOptions(shots: 3)).result()

        #expect(result.measLevel == .classified)
        #expect(try result.getMemory() == ["00", "11", "00"])
        await expectRefused(.invalidInput, "levels 0 and 1 only") { _ = try result.getPoints() }
    }

    @Test("The points of each measured bit are read")
    func readsPoints() async throws {
        let single = try await sendBellPair(RunOptions(shots: 2, measLevel: .kerneled)).result()
        let options = RunOptions(shots: 2, measLevel: .kerneled, measReturn: .average)
        let average = try await sendBellPair(options).result()

        #expect(single.measLevel == .kerneled)
        let points = [[Complex(-1, 0.5), Complex(1, 0.5)], [Complex(-1, 1.5), Complex(1, 1.5)]]
        #expect(try single.getPoints() == points)
        #expect(try average.getPoints() == [[Complex(0, 0.5)], [Complex(0, 1.5)]])
        await expectRefused(.invalidInput, "level 2 only") { _ = try single.getCounts() }
    }

    @Test("The signal is read")
    func readsSignal() async throws {
        let result = try await sendBellPair(RunOptions(shots: 2, measLevel: .raw)).result()

        #expect(result.measLevel == .raw)
        #expect(try result.getPoints() == signals)
    }

    @Test("The data of a job are saved and read")
    func savesData() async throws {
        let job = try await sendBellPair(RunOptions(shots: 2, measLevel: .raw))
        let file = FileManager.default.temporaryDirectory.appendingPathComponent("\(UUID().uuidString).npz")
        defer { try? FileManager.default.removeItem(at: file) }

        try await job.saveData(file.path)
        let data = try await JobData.read(file.path)

        #expect(data.jobId == job.jobId)
        #expect(data.shots == 2)
        #expect(data.measLevel == .raw)
        #expect(data.measReturn == .average)
        let second = try #require(data.measurements.last)
        #expect(second.circuit == 0)
        #expect(second.qubit == 7)
        #expect(second.clbit == 1)
        #expect(second.frequency == 50e6)
        #expect(second.start == 2e-6)
        #expect(try second.points() == signals[1])
        #expect(try await job.data().measurements.map(\.qubit) == data.measurements.map(\.qubit))
    }

    @Test("The points behind the bits are in the data")
    func readsPointsBehindBits() async throws {
        let data = try await sendBellPair(RunOptions(shots: 2)).data()

        #expect(data.measLevel == .classified)
        let first = try #require(data.measurements.first)
        #expect(try first.points() == [Complex(-1, 0.5), Complex(1, 0.5)])
        #expect(first.frequency == nil)
        #expect(first.start == nil)
    }

    @Test("A level or a file that there is not is refused")
    func refusesLevelAndFile() async throws {
        await expectRefused(.invalidInput, "mean") {
            _ = try await sendBellPair(RunOptions(measLevel: .raw, measReturn: .single))
        }
        await expectRefused(.invalidInput, "nowhere.npz") { _ = try await JobData.read("nowhere.npz") }
    }

    @Test("A client with a key sends jobs for its users")
    func sendsJobsForUsers() async throws {
        let keyFile = Repository.getPath("crates/remote/stand-in/client_key.pem")
        let backendItself = try Provider(url: url, client: "lab", keyFile: keyFile)
        let ofAda = try backendItself.forUser("ada")
        let backend = try await ofAda.getBackend("sim_3q")

        let job = try await backend.run(try Circuits.makeBellPair(), options: RunOptions(shots: 10))

        #expect(try await ofAda.job(job.jobId).result().getCounts() == ["00": 5, "11": 5])
        await #expect(throws: QraceError.self) { try await backendItself.forUser("bob").job(job.jobId) }
    }

    @Test("A key that cannot be read is refused")
    func refusesMissingKey() throws {
        #expect(throws: QraceError.self) { try Provider(url: url, client: "lab", keyFile: "missing.key") }
    }

    @Test("A job is found by its id")
    func findsJob() async throws {
        let backend = try await provider.getBackend("sim_3q")
        let sent = try await backend.run(try Circuits.makeBellPair(), options: RunOptions(shots: 10))

        let found = try await provider.job(sent.jobId)

        #expect(try await found.result().getCounts() == ["00": 5, "11": 5])
    }

    @Test("A job is cancelled")
    func cancelsJob() async throws {
        let backend = try await provider.getBackend("sim_3q")
        let job = try await backend.run(try Circuits.makeBellPair())

        try await job.cancel()

        #expect(try await job.status() == .cancelled)
        #expect(JobStatus.cancelled.isFinal)
        await expectRefused(.backendError, "was cancelled") { _ = try await job.result() }
    }

    @Test("A job that does not end is waited for no longer than asked")
    func timesOut() async throws {
        let job = try await provider.job("queued-job")

        #expect(try await job.wait(timeout: .milliseconds(10)) == .queued)
        #expect(try await job.wait(timeout: .zero) == .queued)
    }

    @Test("A task that is cancelled waits no longer")
    func stopsWaiting() async throws {
        let job = try await provider.job("queued-job")
        let waiting = Task { try await job.result() }
        try await Task.sleep(for: .milliseconds(200))

        waiting.cancel()

        await #expect(throws: CancellationError.self) { try await waiting.value }
    }

    @Test("Many jobs are waited for at once while other calls go on")
    func holdsUpNoCall() async throws {
        let job = try await provider.job("queued-job")
        let start = ContinuousClock.now

        let statuses = try await withThrowingTaskGroup(of: JobStatus.self) { group in
            for _ in 0..<64 {
                group.addTask { try await job.wait(timeout: .seconds(3)) }
            }
            let counts = try await simulate(try Circuits.makeBellPair()).getCounts()
            #expect(ContinuousClock.now - start < .seconds(3))
            #expect(counts.keys.sorted() == ["00", "11"])
            return try await group.reduce(into: []) { $0.append($1) }
        }

        #expect(statuses == Array(repeating: .queued, count: 64))
    }

    @Test("A timeout below zero is refused")
    func refusesTimeout() async throws {
        let job = try await provider.job("queued-job")

        await expectRefused(.invalidInput, "timeout") { _ = try await job.wait(timeout: .seconds(-1)) }
    }

    @Test("What goes wrong has a kind of its own")
    func refusesByKind() async throws {
        let failed = try await provider.job("failed-job")
        let backend = try await provider.getBackend("sim_3q")
        let circuit = try Circuits.makeBellPair()
        let unknown = try Provider(url: url, token: "another")
        // Nothing listens on port 1.
        let unreachable = try Provider(url: "http://127.0.0.1:1")

        await expectRefused(.backendError, "qubit 0 is not calibrated") { _ = try await failed.result() }
        await expectRefused(.invalidInput, "at most 1000000 shots") {
            _ = try await backend.run(circuit, options: RunOptions(shots: 1_000_001))
        }
        await expectRefused(.invalidInput, "shots") {
            _ = try await backend.run(circuit, options: RunOptions(shots: -1))
        }
        await expectRefused(.invalidInput, "the token is not valid") { _ = try await unknown.backends() }
        await expectRefused(.connectionError, "") { _ = try await unreachable.backends() }
    }

    private func sendBellPair(_ options: RunOptions) async throws -> Job {
        try await provider.getBackend("sim_3q").run(try Circuits.makeBellPair(), options: options)
    }

    private func expectRefused(
        _ kind: QraceError.Kind,
        _ message: String,
        sourceLocation: SourceLocation = #_sourceLocation,
        _ call: () async throws -> Void
    ) async {
        let error = await #expect(throws: QraceError.self, sourceLocation: sourceLocation) { try await call() }
        #expect(error?.kind == kind, sourceLocation: sourceLocation)
        #expect(message.isEmpty || error?.message.contains(message) == true, sourceLocation: sourceLocation)
    }
}
