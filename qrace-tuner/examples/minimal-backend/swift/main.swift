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

// A minimal quantum backend: calibrates a chip, and runs OpenQASM 3 programs sent to it over HTTP.
//
//     swift run backend CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]
//
// Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.

import Foundation
import QraceControl
import QraceTuner

let qubits = ["q06", "q07"]
let couplers = ["q06_q07"]
let clusterName = "cluster0"
let lastNode = "cz_local_phases"
let readoutShots = 200
let emptyDevice = #"{"name": "chip", "elements": {}, "edges": {}}"#
let header = #"OPENQASM 3; defcalgrammar "openpulse"; include "device.inc";"#
let readZeros = header + "bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;"
let readOnes = header + "bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;"

/// A program that was sent, and what it has come to.
struct Job: Encodable {
    let jobId: Int
    var status = "pending"
    var counts: [String: Int]?
    var error: String?
}

/// The answer to a request: its status, and its JSON.
struct Reply {
    let status: Int
    let json: String

    init(_ status: Int, json: String) {
        self.status = status
        self.json = json
    }

    /// An answer that is a value.
    init(_ status: Int, _ value: some Encodable) throws {
        let encoder = JSONEncoder()
        encoder.keyEncodingStrategy = .convertToSnakeCase
        self.init(status, json: String(decoding: try encoder.encode(value), as: UTF8.self))
    }
}

/// A program that leaves bits of its register unmeasured.
struct UnmeasuredError: Error, CustomStringConvertible {
    let description = "a program must measure each bit of c"
}

/// The chip: its calibrations, as OpenPulse, and the cluster that plays them.
actor Device {
    private let address: String
    private let spiPort: String
    private let deviceConfig: QraceTuner.DeviceConfig
    private let nodeConfig: NodeConfig
    private let spiConfig: SpiConfig
    private let tunerHardware: QraceTuner.HardwareConfig
    private let hardware: QraceControl.HardwareConfig
    private var calibrations = ""
    private(set) var properties = "{}"

    /// Reads what is known of the chip before it is calibrated.
    init(folder: String, address: String, spiPort: String) throws {
        self.address = address
        self.spiPort = spiPort
        deviceConfig = try .init(contentsOfFile: folder + "/device_config.toml")
        nodeConfig = try .init(contentsOfFile: folder + "/node_config.toml")
        spiConfig = try .init(contentsOfFile: folder + "/spi_config.toml")
        tunerHardware = try .init(contentsOfFile: folder + "/hardware.json")
        hardware = try .init(contentsOfFile: folder + "/hardware.json")
    }

    /// Tunes the qubits and their CZ, then the readout that tells a 0 from a 1.
    func calibrate() async throws {
        let session = try await Session(
            qubits: qubits,
            deviceConfig: deviceConfig,
            hardwareConfig: tunerHardware,
            clusters: [clusterName: address],
            nodeConfig: nodeConfig,
            couplers: couplers,
            spiConfig: spiConfig,
            spiPort: spiPort
        )
        defer { session.close() }
        _ = try await session.tune(lastNode)
        properties = try await session.getDeviceState().toJSON()
        calibrations = try await session.getDeviceFile()
        try await calibrateReadout()
    }

    /// Has each `measure` give a bit, by the line halfway between the points of 0 and of 1.
    private func calibrateReadout() async throws {
        let zeros = try await run(readZeros, shots: readoutShots)
        let ones = try await run(readOnes, shots: readoutShots)
        for index in qubits.indices {
            let zero = getMean(zeros[index])
            let one = getMean(ones[index])
            let rotation = -atan2(one.q - zero.q, one.i - zero.i)
            let threshold = (zero.i + one.i) / 2 * cos(rotation) - (zero.q + one.q) / 2 * sin(rotation)
            setThreshold(ofQubit: index, rotation: rotation, threshold: threshold)
        }
    }

    /// Has a qubit's readout turned, and compared with a threshold, by the cluster itself.
    private func setThreshold(ofQubit qubit: Int, rotation: Double, threshold: Double) {
        calibrations = calibrations.replacingOccurrences(
            of: "capture_v1\\((q\(qubit)_acquire, \\w+)\\)",
            with: "capture_v2($1, \(rotation), \(threshold))",
            options: .regularExpression
        )
    }

    /// Runs a program, and gives what it measured into each bit of its register `c`.
    func run(_ program: String, shots: Int) async throws -> [AcquisitionResult] {
        let compiled = try compile(
            program,
            device: QraceControl.DeviceConfig(json: emptyDevice),
            hardware: hardware,
            options: CompileOptions(repetitions: shots, includes: ["device.inc": calibrations])
        )
        let cluster = try await Cluster.connect(to: address)
        let results = try await cluster.run(compiled.clusters[clusterName]!)
        await cluster.close()
        let bits = (0..<results.count).compactMap { results["c[\($0)]"] }
        guard !bits.isEmpty, bits.count == results.count else {
            throw UnmeasuredError()
        }
        return bits
    }
}

/// The jobs, and the one worker that does them in turn, as the chip does one thing at a time.
actor Backend {
    private let device: Device
    private var jobs: [Job] = []
    private let tasks: AsyncStream<@Sendable () async -> Void>.Continuation

    /// Calibrates the device before any job.
    init(device: Device) {
        self.device = device
        let (stream, continuation) = AsyncStream.makeStream(of: (@Sendable () async -> Void).self)
        tasks = continuation
        Task {
            for await task in stream {
                await task()
            }
        }
        continuation.yield { await calibrate(device) }
    }

    /// Gives the answer to a request.
    func answer(_ request: Request) async throws -> Reply {
        switch (request.method, request.path) {
        case ("POST", "/jobs"):
            let text = request.query.hasPrefix("shots=") ? String(request.query.dropFirst(6)) : "1000"
            guard let shots = Int(text), shots >= 0 else {
                return try Reply(400, ["error": "shots is no number: \(text)"])
            }
            return try Reply(201, addJob(request.body, shots: shots))
        case ("POST", "/recalibration/init"):
            tasks.yield { [device] in await calibrate(device) }
            return try Reply(202, ["status": "pending"])
        case ("GET", "/health"):
            return try Reply(200, ["status": "ok"])
        case ("GET", "/dynamic-properties"):
            return Reply(200, json: await device.properties)
        case ("GET", let path) where path.hasPrefix("/jobs/"):
            if let id = Int(path.dropFirst(6)), jobs.indices.contains(id) {
                return try Reply(200, jobs[id])
            }
            fallthrough
        default:
            return try Reply(404, ["error": "there is no \(request.path)"])
        }
    }

    /// Puts a program in the queue.
    private func addJob(_ program: String, shots: Int) -> Job {
        let job = Job(jobId: jobs.count)
        jobs.append(job)
        tasks.yield { await self.runJob(job.jobId, program: program, shots: shots) }
        return job
    }

    /// Runs a job's program, and keeps its counts, or why it has none.
    private func runJob(_ id: Int, program: String, shots: Int) async {
        jobs[id].status = "executing"
        do {
            jobs[id].counts = countBits(try await device.run(program, shots: shots))
            jobs[id].status = "successful"
        } catch {
            jobs[id].error = "\(error)"
            jobs[id].status = "failed"
        }
    }
}

/// A request, read from a client.
struct Request {
    var method = ""
    var path = ""
    var query = ""
    var body = ""

    /// Reads the line and headers, then a body as long as they say.
    init(from client: FileHandle) throws {
        var data = Data()
        while data.range(of: Data("\r\n\r\n".utf8)) == nil {
            guard let more = try client.read(upToCount: 1), !more.isEmpty else {
                return
            }
            data += more
        }
        let lines = String(decoding: data, as: UTF8.self).components(separatedBy: "\r\n")
        let words = lines[0].components(separatedBy: " ")
        guard words.count > 1 else {
            return
        }
        let target = words[1].components(separatedBy: "?")
        method = words[0]
        path = target[0]
        query = target.count > 1 ? target[1] : ""
        for line in lines where line.lowercased().hasPrefix("content-length:") {
            let length = Int(line.dropFirst(15).trimmingCharacters(in: .whitespaces)) ?? 0
            body = String(decoding: try client.read(upToCount: max(length, 0)) ?? Data(), as: UTF8.self)
        }
    }
}

/// Calibrates the device, or says why it could not.
func calibrate(_ device: Device) async {
    do {
        try await device.calibrate()
    } catch {
        FileHandle.standardError.write(Data("a calibration failed: \(error)\n".utf8))
    }
}

/// Gives the middle of the points of all shots.
func getMean(_ result: AcquisitionResult) -> (i: Double, q: Double) {
    guard case .iq(let points) = result.values else {
        return (.nan, .nan)
    }
    let count = Double(points.count)
    return (points.map(\.i).reduce(0, +) / count, points.map(\.q).reduce(0, +) / count)
}

/// Counts the shots of each outcome. Bit 0 is the last character, as in Qiskit.
func countBits(_ results: [AcquisitionResult]) -> [String: Int] {
    var outcomes: [String] = []
    for result in results {
        guard case .thresholded(let bits) = result.values else {
            continue
        }
        let digits = bits.map { $0 == 1 ? "1" : "0" }
        outcomes = outcomes.isEmpty ? digits : zip(digits, outcomes).map { $0 + $1 }
    }
    return Dictionary(outcomes.map { ($0, 1) }, uniquingKeysWith: +)
}

/// Listens on a port of this computer.
func listen(on port: UInt16) throws -> Int32 {
    #if canImport(Darwin)
        let server = socket(AF_INET, SOCK_STREAM, 0)
    #else
        let server = socket(AF_INET, Int32(SOCK_STREAM.rawValue), 0)
    #endif
    var isReused: Int32 = 1
    setsockopt(server, SOL_SOCKET, SO_REUSEADDR, &isReused, socklen_t(MemoryLayout<Int32>.size))
    var address = sockaddr_in()
    address.sin_family = sa_family_t(AF_INET)
    address.sin_port = port.bigEndian
    address.sin_addr.s_addr = inet_addr("127.0.0.1")
    let isBound = withUnsafePointer(to: &address) { pointer in
        pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            bind(server, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) == 0
        }
    }
    guard isBound, listen(server, 16) == 0 else {
        throw POSIXError(.EADDRINUSE)
    }
    return server
}

/// Answers requests until the program is stopped.
func serve(_ backend: Backend, port: UInt16) async throws {
    // To write to a client that has gone is an error then, and does not end the program.
    signal(SIGPIPE, SIG_IGN)
    let server = try listen(on: port)
    print("listening on http://localhost:\(port)")
    while true {
        let client = FileHandle(fileDescriptor: accept(server, nil, nil), closeOnDealloc: true)
        do {
            let reply = try await backend.answer(Request(from: client))
            let head = """
                HTTP/1.1 \(reply.status) \r
                Content-Type: application/json\r
                Content-Length: \(reply.json.utf8.count)\r
                Connection: close\r
                \r

                """
            try client.write(contentsOf: Data((head + reply.json).utf8))
        } catch {
            FileHandle.standardError.write(Data("a request failed: \(error)\n".utf8))
        }
    }
}

let arguments = CommandLine.arguments
let folder = arguments[1]
let port = arguments.count > 2 ? UInt16(arguments[2])! : 8000
if arguments.count > 3 {
    let device = try Device(folder: folder, address: arguments[3], spiPort: arguments[4])
    try await serve(Backend(device: device), port: port)
} else {
    let twin = try Twin(
        chip: Chip(contentsOfFile: folder + "/chip.toml"),
        wiring: Wiring(contentsOfFile: folder + "/wiring.toml"),
        options: TwinOptions(cluster: clusterName)
    )
    defer { twin.stop() }
    let device = try Device(folder: folder, address: twin.clusterAddress, spiPort: twin.rackAddresses["spi"]!)
    try await serve(Backend(device: device), port: port)
}
