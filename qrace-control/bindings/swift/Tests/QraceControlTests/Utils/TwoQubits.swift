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


import QraceControl

/// A chip of two transmons, with what goes with it.
enum TwoQubits {
    /// Puts a qubit in 1 and reads it.
    static let one = """
        OPENQASM 3;
        include "stdgates.inc";
        qubit q;
        bit c;
        reset q;
        x q;
        c = measure q;
        """

    static func getPath(_ file: String) -> String {
        let folders = #filePath.split(separator: "/").dropLast(6)
        return "/" + folders.joined(separator: "/") + "/crates/twin/twin/examples/data/" + file
    }

    static func compile(
        _ program: String,
        _ options: CompileOptions = CompileOptions()
    ) throws -> ClusterInstructions {
        let device = try DeviceConfig(contentsOfFile: getPath("device.json"))
        let hardware = try HardwareConfig(contentsOfFile: getPath("hardware.json"))
        let compiled = try QraceControl.compile(program, device: device, hardware: hardware, options: options)
        return compiled.clusters["cluster"]!
    }

    static func startTwin(_ options: TwinOptions = TwinOptions()) throws -> Twin {
        let chip = try Chip(contentsOfFile: getPath("chip.toml"))
        let wiring = try Wiring(contentsOfFile: getPath("wiring.toml"))
        return try Twin(chip: chip, wiring: wiring, options: options)
    }
}
