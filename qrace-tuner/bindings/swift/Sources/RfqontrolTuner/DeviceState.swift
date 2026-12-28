// This code is part of rfqontrol-tuner.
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

/// What a session found of a chip, and which nodes each qubit and coupler is calibrated for.
public struct DeviceState: @unchecked Sendable {
    // Several tasks may use it at once, as the library only reads it.
    let handle: RfqontrolTunerLayer.DeviceState

    init(handle: RfqontrolTunerLayer.DeviceState) {
        self.handle = handle
    }

    /// Reads a file by the end of its name: `.json` or `.toml`.
    public init(contentsOfFile path: String) throws {
        let document = try Document(path: path)
        handle = try RfqontrolTunerLayer.deviceStateRead(text: document.text, format: document.format)
    }

    /// Reads the text of a JSON file.
    public init(json: String) throws {
        handle = try RfqontrolTunerLayer.deviceStateRead(text: json, format: .json)
    }

    /// Reads the text of a TOML file.
    public init(toml: String) throws {
        handle = try RfqontrolTunerLayer.deviceStateRead(text: toml, format: .toml)
    }

    /// Gives it as the text of JSON.
    public func toJSON() throws -> String {
        try RfqontrolTunerLayer.deviceStateToJson(state: handle)!
    }
}
