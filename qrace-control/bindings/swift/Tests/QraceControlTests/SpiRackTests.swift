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
import QraceControl
import Testing

private let s4g = 2
private let d5a = 4

/// One coupler, on the S4g, with a quick ramp.
private let spiConfig = """
    [q0_q1]
    spi_module_number = 2
    dac_name = "dac1"
    ramp_rate = 1.0
    ramp_max_step = 1e-3
    """

struct SpiRackTests {
    @Test("A current and a voltage are set and read back")
    func setsOutputs() async throws {
        try await connect { rack in
            try await rack.setCurrent(module: s4g, dac: 1, to: 12.5e-3)
            try await rack.setVoltage(module: d5a, dac: 9, to: -1)

            #expect(abs(try await rack.getCurrent(module: s4g, dac: 1) - 12.5e-3) < 1e-12)
            #expect(try await rack.getVoltage(module: d5a, dac: 9) == -1)
            #expect(try await rack.getModules() == [s4g: .s4g, d5a: .d5a])
        }
    }

    @Test("A coupler's current is set by its name")
    func setsCoupler() async throws {
        try await connect { rack in
            try await rack.addCouplers(spiConfig)

            try await rack.setCouplerCurrent("q0_q1", to: 1.5e-3)

            let current = try await rack.getCouplerCurrent("q0_q1")
            #expect(abs(current - 1.5e-3) < 1e-6)
            #expect(try await rack.getCurrent(module: s4g, dac: 1) == current)
            await #expect(throws: ControlError.self) { try await rack.setCouplerCurrent("q0_q1", to: 4e-3) }
        }
    }

    @Test("The controller reports its version, temperature and batteries")
    func reportsController() async throws {
        try await connect { rack in
            let batteries = try await rack.getBatteryVoltages()

            #expect(try await rack.getFirmwareVersion() == "v1.0")
            #expect(try await rack.getTemperature() == 25)
            #expect(abs(batteries.positive - 6) < 2e-3 && abs(batteries.negative + 6) < 2e-3)
        }
    }

    @Test("A span changes and keeps the value")
    func changesSpan() async throws {
        try await connect { rack in
            try await rack.setVoltage(module: d5a, dac: 0, to: 1.5)

            try await rack.setSpan(module: d5a, dac: 0, to: .range2vBi)

            #expect(try await rack.getSpan(module: d5a, dac: 0) == .range2vBi)
            #expect(try await rack.getVoltage(module: d5a, dac: 0) == 1.5)
            #expect(try await rack.getStepsize(module: d5a, dac: 0) == 4.0 / 262_144)
            #expect(try await rack.getSpan(module: s4g, dac: 0) == .rangeMaxBi)
        }
    }

    @Test("A ramp takes its time")
    func ramps() async throws {
        try await connect { rack in
            try await rack.setRamp(module: d5a, dac: 2, Ramp(rate: 10, maxStep: 0.1))
            let clock = ContinuousClock()

            let elapsed = try await clock.measure { try await rack.setVoltage(module: d5a, dac: 2, to: 3) }

            #expect(elapsed >= .milliseconds(300))
            #expect(try await rack.getRamp(module: d5a, dac: 2) == Ramp(rate: 10, maxStep: 0.1))
            try await rack.clearRamp(module: d5a, dac: 2)
            #expect(try await rack.getRamp(module: d5a, dac: 2) == nil)
        }
    }

    @Test("A ramp is stopped")
    func stopsRamp() async throws {
        try await connect { rack in
            try await rack.setRamp(module: s4g, dac: 0, Ramp(rate: 20e-3, maxStep: 1e-4))
            try rack.stopRamp()
            let ramping = Task { try await rack.setCurrent(module: s4g, dac: 0, to: 40e-3) }
            try await waitForRamp(rack)
            try await Task.sleep(for: .milliseconds(60))

            try rack.stopRamp()

            let error = await #expect(throws: ControlError.self) { try await ramping.value }
            #expect(error?.kind == .stopped)
            #expect(try !rack.isRamping)
            let current = try await rack.getCurrent(module: s4g, dac: 0)
            #expect(current > 0 && current < 10e-3)
        }
    }

    @Test("A close waits for the ramp, which can still be stopped")
    func closesAfterRamp() async throws {
        try await connect { rack in
            try await rack.setRamp(module: d5a, dac: 1, Ramp(rate: 1, maxStep: 0.01))
            let ramping = Task { try await rack.setVoltage(module: d5a, dac: 1, to: 3) }
            try await waitForRamp(rack)
            let closing = Task { await rack.close() }
            try await Task.sleep(for: .milliseconds(50))

            #expect(try rack.isRamping)
            try rack.stopRamp()

            let error = await #expect(throws: ControlError.self) { try await ramping.value }
            #expect(error?.kind == .stopped)
            await closing.value
            #expect(try !rack.isRamping)
        }
    }

    @Test("Every DAC goes to zero")
    func zeroesDacs() async throws {
        try await connect { rack in
            try await rack.setCurrent(module: s4g, dac: 3, to: -20e-3)
            try await rack.setVoltage(module: d5a, dac: 15, to: 3.5)

            try await rack.setDacsZero()

            #expect(try await rack.getCurrent(module: s4g, dac: 3) == 0)
            #expect(try await rack.getVoltage(module: d5a, dac: 15) == 0)
        }
    }

    @Test("What cannot be done is refused")
    func refusesCalls() async throws {
        try await connect { rack in
            let error = await #expect(throws: ControlError.self) {
                try await rack.setVoltage(module: s4g, dac: 0, to: 0)
            }
            #expect(error?.message == "invalid input: module 2 is an S4g, which outputs currents, not voltages")
            await #expect(throws: ControlError.self) { try await rack.setCurrent(module: -1, dac: 0, to: 0) }
            await rack.close()
            await #expect(throws: ControlError.self) { try await rack.getTemperature() }
        }
        let error = await #expect(throws: ControlError.self) {
            _ = try await SpiRack.connect(to: "/dev/qrace-control-no-such-port")
        }
        #expect(error?.kind == .connection)
    }

    /// A rack with an S4g and a D5a, on the serial port that the emulator makes.
    private func connect(_ call: (SpiRack) async throws -> Void) async throws {
        let emulator = try Emulator(["spirack"])
        defer { emulator.stop() }
        let rack = try await SpiRack.connect(to: emulator.address, timeout: .seconds(5))
        try await rack.addSpiModule(s4g, .s4g)
        try await rack.addSpiModule(d5a, .d5a)
        try await call(rack)
        await rack.close()
    }

    /// Waits until the rack ramps, or fails.
    private func waitForRamp(_ rack: SpiRack) async throws {
        let deadline = ContinuousClock.now + .seconds(5)
        while try !rack.isRamping {
            try #require(ContinuousClock.now < deadline, "no ramp started")
            try await Task.sleep(for: .milliseconds(1))
        }
    }
}
