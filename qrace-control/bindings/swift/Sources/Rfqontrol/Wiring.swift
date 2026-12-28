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

    /// Makes a wiring of values: `drives` by transmon, `fluxes` and `biases` by coupler.
    public init(
        drives: [String: Connector],
        feedlines: [Feedline],
        fluxes: [String: FluxLine] = [:],
        biases: [String: BiasLine] = [:],
        crosstalk: [Crosstalk] = [],
        synq: [String] = []
    ) throws {
        let values = RfqontrolTwinLayer.WiringValues(
            drives: try drives.sorted { $0.key < $1.key }.map { transmon, connector in
                RfqontrolTwinLayer.Drive(transmon: transmon, connector: try Wiring.write(connector))
            },
            feedlines: try feedlines.map { feedline in
                RfqontrolTwinLayer.Feedline(
                    transmons: feedline.transmons,
                    source: try Wiring.write(feedline.source),
                    sink: try Wiring.write(feedline.sink),
                    noise: feedline.noise,
                    delay: Int64(feedline.delay)
                )
            },
            fluxes: try fluxes.sorted { $0.key < $1.key }.map { coupler, line in
                RfqontrolTwinLayer.FluxLine(
                    coupler: coupler, port: try Wiring.write(line.port), mixerFrequency: line.mixerFrequency)
            },
            biases: try biases.sorted { $0.key < $1.key }.map { coupler, line in
                guard let module = UInt8(exactly: line.module), let dac = UInt8(exactly: line.dac) else {
                    throw RfqontrolError(.invalidInput, "the bias of \(coupler) is on no DAC of an SPI rack")
                }
                return RfqontrolTwinLayer.BiasLine(
                    coupler: coupler, component: line.component, module: module, dac: dac,
                    resistance: line.resistance)
            },
            crosstalk: crosstalk.map {
                RfqontrolTwinLayer.Crosstalk(line: $0.line, transmon: $0.transmon, gain: $0.gain, phase: $0.phase)
            },
            synq: synq
        )
        handle = try RfqontrolTwinLayer.wiringNew(values: values)
    }

    private static func write(_ connector: Connector) throws -> RfqontrolTwinLayer.Connector {
        RfqontrolTwinLayer.Connector(
            component: connector.component,
            slot: try Checks.checkCount(connector.slot, "a slot"),
            index: try Checks.checkCount(connector.index, "an index"),
            gain: connector.gain
        )
    }

    /// Gives what was read as the text of JSON.
    public func toJSON() throws -> String {
        try RfqontrolTwinLayer.wiringToJson(wiring: handle)!
    }
}
