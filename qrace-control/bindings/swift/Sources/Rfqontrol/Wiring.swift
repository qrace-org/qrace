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


/// Which output and input of which instrument drives and reads each part of a chip, for a ``Twin``.
public struct Wiring: @unchecked Sendable {
    // Several tasks may use it at once, as the library only reads it.
    let handle: RfqontrolTwinLayer.Wiring

    /// Reads a file by the end of its name: `.toml`, `.json`, `.yaml` or `.yml`.
    public init(contentsOfFile path: String) throws {
        let document = try Document(path: path)
        // The two C ABIs number the formats alike.
        let format = RfqontrolTwinLayer.RfqFormat(rawValue: document.format.rawValue)!
        handle = try RfqontrolTwinLayer.wiringRead(text: document.text, format: format)
    }

    /// Reads the text of a TOML file.
    public init(toml: String) throws {
        handle = try RfqontrolTwinLayer.wiringRead(text: toml, format: .toml)
    }

    /// Gives what was read as the text of JSON.
    public func toJSON() throws -> String {
        try RfqontrolTwinLayer.wiringToJson(wiring: handle)!
    }
}
