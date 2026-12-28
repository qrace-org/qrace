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

private let firstPause = Duration.milliseconds(100)
private let longestPause = Duration.seconds(2)
/// The turns of the calls that ask a server, which wait for no simulation.
private let serverTurns = Turns(count: 16)

/// How far a job is.
public enum JobStatus: Sendable {
    /// It waits for its turn.
    case queued
    /// It runs.
    case running
    /// It ran, and what it measured can be read.
    case done
    /// It was cancelled.
    case cancelled
    /// It could not be run.
    case failed

    /// Whether nothing more happens to a job of this status.
    public var isFinal: Bool {
        switch self {
        case .done, .cancelled, .failed: true
        case .queued, .running: false
        }
    }

    init(_ status: AlqontrolLayer.JobStatus) {
        self =
            switch status {
            case .queued: .queued
            case .running: .running
            case .done: .done
            case .cancelled: .cancelled
            case .failed: .failed
            }
    }
}

/// A server that knows some quantum computers.
public struct Provider: @unchecked Sendable {
    // Several tasks may use it at once, as the library never changes it.
    private let handle: AlqontrolLayer.Provider

    /// Makes a provider of the server at an address: on the internet, on a network or on this computer. Nothing is
    /// sent yet.
    ///
    /// - Parameters:
    ///   - url: Where the server is.
    ///   - token: The app token of an account on it, left out for a server without accounts.
    public init(url: String, token: String? = nil) throws {
        handle = try AlqontrolLayer.providerNew(url: url, token: token)
    }

    /// Makes a provider of a backend itself, with no frontend in between. Nothing is sent yet.
    ///
    /// - Parameters:
    ///   - url: Where the backend is.
    ///   - client: The name that its admin registered this program's public key under.
    ///   - keyFile: The path of the PEM file of its private key, which signs each request and is never sent.
    public init(url: String, client: String, keyFile: String) throws {
        handle = try AlqontrolLayer.providerNewWithKey(url: url, client: client, keyFile: keyFile)
    }

    private init(handle: AlqontrolLayer.Provider) {
        self.handle = handle
    }

    /// Gives the same backend for one of the client's own users, whose jobs no other user sees.
    public func forUser(_ user: String) throws -> Provider {
        Provider(handle: try AlqontrolLayer.providerGetForUser(provider: handle, user: user))
    }

    /// Asks the server for the quantum computers it knows, those that are offline too.
    public func backends() async throws -> [Backend] {
        try await Background.run(taking: serverTurns) {
            let list = try AlqontrolLayer.providerGetBackends(provider: handle)
            return try (0..<AlqontrolLayer.backendsGetCount(backends: list)).map {
                try Backend(try AlqontrolLayer.backendsGetBackend(backends: list, index: $0))
            }
        }
    }

    /// Asks the server for the quantum computer of a name.
    public func getBackend(_ name: String) async throws -> Backend {
        try await Background.run(taking: serverTurns) {
            try Backend(try AlqontrolLayer.providerGetBackend(provider: handle, name: name))
        }
    }

    /// Asks the server for a job that was sent before, from this program or another.
    public func job(_ jobId: String) async throws -> Job {
        try await Background.run(taking: serverTurns) {
            try Job(try AlqontrolLayer.providerGetJob(provider: handle, jobId: jobId))
        }
    }
}

/// How circuits are run on a backend.
public struct RunOptions: Hashable, Sendable {
    /// How many times each circuit is run.
    public var shots: Int

    public init(shots: Int = 1024) {
        self.shots = shots
    }

    /// Copies the options into the library.
    func makeHandle() throws -> AlqontrolLayer.RunOptions {
        let handle = try AlqontrolLayer.runOptionsNew()
        let shots = UInt64(try Checks.checkCount(shots, "shots"))
        try AlqontrolLayer.runOptionsSetShots(options: handle, shots: shots)
        return handle
    }
}

/// A quantum computer, or a simulator of one, as the server said it was when it was asked for it.
public struct Backend: @unchecked Sendable {
    // Several tasks may use it at once, as the library never changes it.
    private let handle: AlqontrolLayer.Backend

    /// What the server knows it by.
    public let name: String
    /// The version of what runs it.
    public let version: String
    /// What its owners say of it, or an empty text.
    public let description: String
    /// How many qubits it has.
    public let numQubits: Int
    /// Whether it takes jobs.
    public let isOnline: Bool
    /// Whether it simulates a quantum computer.
    public let isSimulator: Bool

    init(_ handle: AlqontrolLayer.Backend) throws {
        let info = try AlqontrolLayer.backendGetInfo(backend: handle)
        self.handle = handle
        name = info.name ?? ""
        version = info.version_ ?? ""
        description = info.description ?? ""
        numQubits = info.numQubits
        isOnline = info.isOnline
        isSimulator = info.isSimulator
    }

    /// Asks the server for its gates and which qubits it couples, to transpile a circuit to before it is run.
    public func target() async throws -> Target {
        try await Background.run(taking: serverTurns) {
            Target(try AlqontrolLayer.backendGetTarget(backend: handle))
        }
    }

    /// Sends a circuit to be run, and gives the job without waiting for it.
    public func run(_ circuit: QuantumCircuit, options: RunOptions = RunOptions()) async throws -> Job {
        try await run([circuit], options: options)
    }

    /// Sends circuits to be run, as one job, and gives the job without waiting for it.
    ///
    /// Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does not couple:
    /// a circuit of several qubits is best transpiled to ``target()`` first.
    public func run(_ circuits: [QuantumCircuit], options: RunOptions = RunOptions()) async throws -> Job {
        try await Background.run(taking: serverTurns) {
            let copies = try AlqontrolLayer.circuitsNew()
            for circuit in circuits {
                try AlqontrolLayer.circuitsAdd(circuits: copies, circuit: circuit.handle)
            }
            let options = try options.makeHandle()
            return try Job(try AlqontrolLayer.backendRun(backend: handle, circuits: copies, options: options))
        }
    }
}

/// Circuits that were sent to a backend.
public struct Job: @unchecked Sendable {
    // Several tasks may use it at once, as the library never changes it.
    private let handle: AlqontrolLayer.Job

    /// The id that the server knows the job by, to find it again with ``Provider/job(_:)``.
    public let jobId: String

    init(_ handle: AlqontrolLayer.Job) throws {
        self.handle = handle
        jobId = try AlqontrolLayer.jobGetId(job: handle) ?? ""
    }

    /// Asks the server how far the job is.
    public func status() async throws -> JobStatus {
        try await Background.run(taking: serverTurns) {
            JobStatus(try AlqontrolLayer.jobGetStatus(job: handle))
        }
    }

    /// Waits until the job has ended, or until a time is over, and gives how far it is then. The server is asked
    /// again after a pause, so that no thread is held meanwhile.
    ///
    /// - Parameter timeout: The most time to wait, 0 or more: for as long as it takes if left out.
    /// - Throws: `CancellationError` once the task is cancelled. The job goes on.
    public func wait(timeout: Duration? = nil) async throws -> JobStatus {
        if let timeout, timeout < .zero {
            throw AlqontrolError(.invalidInput, "timeout is \(timeout), and must be 0 or more")
        }
        let clock = ContinuousClock()
        let start = clock.now
        var pause = firstPause
        var latest = try await status()
        while !latest.isFinal {
            let left = timeout.map { $0 - start.duration(to: clock.now) } ?? longestPause
            if left <= .zero {
                break
            }
            try await Task.sleep(for: min(pause, left))
            pause = min(pause * 2, longestPause)
            latest = try await status()
        }
        return latest
    }

    /// Waits until the job has ended, and gives what its circuits measured. A job that failed or was cancelled
    /// throws an ``AlqontrolError`` that says why.
    public func result() async throws -> JobResult {
        _ = try await wait()
        return try await Background.run(taking: serverTurns) {
            try JobResult(try AlqontrolLayer.jobGetResult(job: handle))
        }
    }

    /// Asks the backend to cancel the job. At a frontend, only the program that sent a job can.
    public func cancel() async throws {
        try await Background.run(taking: serverTurns) {
            try AlqontrolLayer.jobCancel(job: handle)
        }
    }
}

/// What the circuits of a job measured.
public struct JobResult: Hashable, Sendable {
    private let counts: [Counts]
    /// How many times each circuit was run.
    public let shots: Int

    init(_ handle: AlqontrolLayer.JobResult) throws {
        counts = try (0..<AlqontrolLayer.jobResultGetCircuitCount(result: handle)).map {
            try readCounts(try AlqontrolLayer.jobResultGetCounts(result: handle, index: $0))
        }
        shots = Int(try AlqontrolLayer.jobResultGetShots(result: handle))
    }

    /// Gives how many shots measured each value of the bits of the circuit at an index, from 0.
    public func getCounts(circuit: Int = 0) throws -> Counts {
        guard counts.indices.contains(circuit) else {
            throw AlqontrolError(.invalidInput, "circuit is \(circuit), and must be below \(counts.count)")
        }
        return counts[circuit]
    }
}
