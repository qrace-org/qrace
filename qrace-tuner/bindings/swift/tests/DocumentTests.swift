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

/// The files a session is opened with, and recorded datasets.
struct DocumentTests {
    private let recorded = "../../data/resonator_spectroscopy/20240904-151511-375"

    @Test("Each configuration reads its file, and what it writes")
    func readsConfigurations() throws {
        let device = try DeviceConfig(contentsOfFile: "device_config.toml").toJSON()
        let node = try NodeConfig(contentsOfFile: "node_config.toml").toJSON()
        let hardware = try HardwareConfig(contentsOfFile: "hardware.json").toJSON()
        let spi = try SpiConfig(contentsOfFile: "spi_config.toml").toJSON()
        let limits = try Limits(contentsOfFile: "limits.toml").toJSON()

        #expect(try DeviceConfig(json: device).toJSON() == device)
        #expect(try NodeConfig(json: node).toJSON() == node)
        #expect(try HardwareConfig(json: hardware).toJSON() == hardware)
        #expect(try SpiConfig(json: spi).toJSON() == spi)
        #expect(try Limits(json: limits).toJSON() == limits)
        #expect(spi.contains("q06_q07"))
    }

    @Test("A configuration with a mistake is refused, saying what it is")
    func refusesMistake() async throws {
        let error = try await getError { _ = try DeviceConfig(toml: "[device]\nnme = 'chip'") }

        #expect(error.kind == .invalidInput)
        #expect(error.message.contains("nme"))
        #expect(error.localizedDescription == error.message)
    }

    @Test("A file whose name says no format is refused")
    func refusesUnknownFormat() async throws {
        let error = try await getError { _ = try DeviceConfig(contentsOfFile: "chip.txt") }

        #expect(error.kind == .invalidInput)
    }

    @Test("A recorded dataset is read and analysed")
    func analysesRecordedDataset() async throws {
        let dataset = try await Dataset(contentsOfFolder: recorded)
        let fits = try await analyse("resonator_spectroscopy", folder: recorded, element: "q06")

        #expect(!dataset.variables.isEmpty)
        for variable in dataset.variables.values {
            #expect(variable.real.count == variable.shape.reduce(1, *))
        }
        #expect(try #require(fits["frequency"]).value > 6e9)
    }

    @Test("A dataset that is not there is refused")
    func refusesMissingDataset() async throws {
        let error = try await getError { _ = try await Dataset(contentsOfFolder: "missing") }

        #expect(error.kind == .file)
    }
}
