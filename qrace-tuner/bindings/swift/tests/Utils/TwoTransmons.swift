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

import QraceTuner

import struct QraceControl.Chip
import class QraceControl.Twin
import struct QraceControl.TwinOptions
import struct QraceControl.Wiring

/// A chip of two qubits and a coupler, whose folder the tests run in.
enum TwoTransmons {
    /// Starts a twin of the chip.
    static func startTwin() throws -> Twin {
        try Twin(
            chip: Chip(contentsOfFile: "chip.toml"),
            wiring: Wiring(contentsOfFile: "wiring.toml"),
            options: TwinOptions(cluster: "cluster0")
        )
    }

    /// Opens a session on a cluster at an address.
    static func openSession(
        _ address: String,
        qubits: [String] = ["q06"],
        couplers: [String] = [],
        spiConfig: SpiConfig? = nil,
        spiPort: String? = nil,
        start: DeviceState? = nil,
        output: String? = nil,
        timeout: Duration = Session.defaultTimeout,
        limits: Limits? = nil
    ) async throws -> Session {
        try await Session(
            qubits: qubits,
            deviceConfig: DeviceConfig(contentsOfFile: "device_config.toml"),
            hardwareConfig: HardwareConfig(contentsOfFile: "hardware.json"),
            clusters: ["cluster0": address],
            nodeConfig: NodeConfig(contentsOfFile: "node_config.toml"),
            couplers: couplers,
            spiConfig: spiConfig,
            spiPort: spiPort,
            start: start,
            output: output,
            timeout: timeout,
            limits: limits
        )
    }

    /// Runs a test with a session on a twin of its own.
    static func withSession(_ body: (Session) async throws -> Void) async throws {
        let twin = try startTwin()
        defer { twin.stop() }
        let session = try await openSession(twin.clusterAddress)
        defer { session.close() }
        try await body(session)
    }
}
