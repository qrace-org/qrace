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

struct ScheduleTests {
    private let data = TwoQubits.getPath("../../../../interface/rust/examples/data/")
    private let fixtures = TwoQubits.getPath("../../../../../bindings/fixtures/")
    private let overrides: [String: JSONValue] = ["amp180": 0.4]

    @Test("A schedule built in code is the one read from JSON")
    func buildsSchedule() throws {
        let read = try readObject(Schedule(contentsOfFile: data + "gates.json").toJSON())
        let name = try #require(read["name"] as? String)
        let repetitions = try #require(read["repetitions"] as? Int)

        let builder = try ScheduleBuilder(name: name, repetitions: repetitions)
        try builder.add(.reset(qubits: ["q0"]))
        try builder.add(.h(qubits: ["q0"]))
        try builder.add(.rz(theta: 90, qubit: "q0"))
        try builder.add(.x90(qubit: "q0"))
        try builder.add(.measure(qubits: ["q0"], acqLabel: "q0"))

        let built = try readObject(builder.build().toJSON())
        #expect(NSDictionary(dictionary: built) == NSDictionary(dictionary: read))
    }

    @Test("Operations are placed against each other")
    func placesOperations() throws {
        let builder = try ScheduleBuilder(name: "placed", repetitions: 2, clocks: ["q0.01": 5.1e9])
        try builder.add(makePulse(), label: "first")
        try builder.add(makePulse(), relTime: 100e-9, refOp: "first", refPt: .start, refPtNew: .center)
        try builder.add(makePulse(), timingConstraints: [TimingConstraint(relTime: 1e-6, refSchedulable: "first")])

        let device = try DeviceConfig(contentsOfFile: data + "device_config.yaml")
        let timed = try compileToDevice(builder.build(), device: device)

        let starts = try readOperations(timed.toJSON()).map { Int((($0["time"] as! Double) * 1e9).rounded()) }
        #expect(starts == [0, 90, 1020])
    }

    @Test("Every operation has the arguments of the Python wrapper")
    func matchesGoldenSchedules() throws {
        for (name, schedule) in [("required", try buildRequired()), ("full", try buildFull())] {
            let expected = try Schedule(contentsOfFile: fixtures + "operations_\(name).json")

            #expect(try schedule.toJSON() == expected.toJSON(), "\(name)")
        }
    }

    @Test("A schedule runs on a cluster")
    func runsSchedule() async throws {
        let builder = try ScheduleBuilder(name: "run", repetitions: 4)
        try builder.add(.reset(qubits: ["q0"]))
        try builder.add(.x(qubit: "q0"))
        try builder.add(.measure(qubits: ["q0"], averageSegmentRepetitions: false))
        let device = try DeviceConfig(contentsOfFile: data + "device_config.yaml")
        let hardware = try HardwareConfig(contentsOfFile: data + "hardware_config.json")
        let timed = try compileToDevice(builder.build(), device: device)
        let instructions = try #require(compileTimedSchedule(timed, hardware: hardware).clusters["cluster0"])
        let emulator = try Emulator(["qblox", "--port", "0", "--module", "2=qcm-rf", "--module", "4=qrm-rf"])
        defer { emulator.stop() }

        let cluster = try await Cluster.connect(to: emulator.address)
        let results = try await cluster.run(instructions)

        #expect(results.values.first?.repetitions == 4)
        #expect(try TimedSchedule(json: timed.toJSON()).toJSON() == timed.toJSON())
    }

    @Test("What the library refuses is an error")
    func refusesValues() throws {
        let builder = try ScheduleBuilder()
        try builder.add(makePulse(), refOp: "later")
        let refused: [() throws -> Void] = [
            { _ = try ScheduleOperation.idlePulse(duration: -1e-9) },
            { _ = try ScheduleOperation.cz(control: "q0", target: "q0") },
            { _ = try ScheduleOperation.measure(qubits: []) },
            { _ = try ScheduleOperation.loop(body: .x(qubit: "q0"), repetitions: 0) },
            { _ = try ScheduleBuilder(repetitions: 0) },
            { _ = try builder.build() },
        ]

        for call in refused {
            let error = #expect(throws: ControlError.self) { try call() }
            #expect(error?.kind == .invalidInput)
        }
    }

    private func makePulse() throws -> ScheduleOperation {
        try .squarePulse(amplitude: 0.5, duration: 20e-9, port: "q0:mw", clock: "q0.01")
    }

    private func readObject(_ json: String) throws -> [String: Any] {
        try #require(JSONSerialization.jsonObject(with: Data(json.utf8)) as? [String: Any])
    }

    private func readOperations(_ json: String) throws -> [[String: Any]] {
        try #require(readObject(json)["operations"] as? [[String: Any]])
    }

    /// As `build_required` of `bindings/python/tests/test_golden_schedules.py`.
    private func buildRequired() throws -> Schedule {
        let bare = try ScheduleOperation.squarePulse(amplitude: 0.5, duration: 2e-8, port: "q0:mw")
        let inner = try ScheduleBuilder()
        try inner.add(bare)
        let builder = try ScheduleBuilder()
        for operation in try makeRequiredGates() + makeRequiredPulses(bare) + [.schedule(inner.build())] {
            try builder.add(operation)
        }
        return try builder.build()
    }

    private func makeRequiredGates() throws -> [ScheduleOperation] {
        [
            try .x(qubit: "q0"),
            try .y(qubit: "q0"),
            try .x90(qubit: "q0"),
            try .y90(qubit: "q0"),
            try .z(qubit: "q0"),
            try .z90(qubit: "q0"),
            try .s(qubit: "q0"),
            try .sDagger(qubit: "q0"),
            try .t(qubit: "q0"),
            try .tDagger(qubit: "q0"),
            try .h(qubits: ["q0"]),
            try .reset(qubits: ["q0", "q1"]),
            try .cz(control: "q0", target: "q1"),
            try .cnot(control: "q0", target: "q1"),
            try .rxy(theta: 90, phi: 30, qubit: "q0"),
            try .rz(theta: 90, qubit: "q0"),
            try .measure(qubits: ["q0"]),
            try .conditionalReset(qubit: "q0"),
            try .idlePulse(duration: 1e-9),
        ]
    }

    private func makeRequiredPulses(_ bare: ScheduleOperation) throws -> [ScheduleOperation] {
        let port = "q0:res"
        let clock = "q0.ro"
        let mw = "q0:mw"
        let digital = "q0:switch"
        let samples = [IQPoint(i: 0, q: 0), IQPoint(i: 0, q: 1)]
        return [
            bare,
            try .dragPulse(amplitude: 0.5, beta: 0.1, duration: 2e-8, port: port, clock: clock),
            try .gaussPulse(amplitude: 0.5, duration: 2e-8, port: mw),
            try .rampPulse(amplitude: 0.5, duration: 2e-8, port: mw),
            try .softSquarePulse(amplitude: 0.5, duration: 2e-8, port: mw),
            try .numericalPulse(samples: samples, tSamples: [0, 1e-9], port: mw),
            try .voltageOffset(offsetPathI: 0.1, offsetPathQ: 0.2, port: mw),
            try .shiftClockPhase(phaseShift: 90, clock: clock),
            try .setClockPhase(phase: 90, clock: clock),
            try .resetClockPhase(clock: clock),
            try .setClockFrequency(clock: clock),
            try .readClockPhase(clock: clock, reading: "a"),
            try .shiftClockPhaseByReadings(clock: clock, phaseShift: 1, readings: ["a": 2]),
            try .setClockPhaseByReadings(clock: clock, phase: 1, readings: ["a": 2]),
            try .stretchDelay(duration: 1e-9, stretches: ["a": 2]),
            try .synchronize(),
            try .iqIntegration(port: port, clock: clock, acqLabel: "iq"),
            try .thresholdedIqIntegration(port: port, clock: clock, duration: 1e-6, acqLabel: "thresholded"),
            try .trace(port: port, clock: clock, duration: 1e-6, acqLabel: "trace"),
            try .triggerCount(port: port, clock: clock, duration: 1e-6, acqLabel: "count"),
            try .triggerCountDistribution(port: port, clock: clock, duration: 1e-6, acqLabel: "distribution"),
            try .thresholdedTriggerCount(port: port, clock: clock, duration: 1e-6, threshold: 2, acqLabel: "many"),
            try .timetag(duration: 1e-6, port: digital, acqLabel: "tag"),
            try .timetagTrace(duration: 1e-6, port: digital, acqLabel: "tags"),
            try .markerPulse(duration: 1e-6, port: digital),
            try .timestamp(port: digital),
            try .loop(body: bare, repetitions: 3),
            try .loop(body: .stepped(operation: bare, step: 0.05), repetitions: 2),
            try .conditional(body: bare, feedbackTriggerLabel: "m0"),
        ]
    }

    /// As `build_full` of `bindings/python/tests/test_golden_schedules.py`.
    private func buildFull() throws -> Schedule {
        let both = try makeDrivePulse(0.1, 0.2)
        // Only the amplitude of a real pulse steps.
        let real = try makeDrivePulse(0.1, 0)
        let builder = try ScheduleBuilder(
            name: "every operation", repetitions: 2, clocks: ["q0.01": 5.1e9, "q0.ro": 7e9], duration: 1e-3)
        try placePulses(builder, both)
        let inner = try ScheduleBuilder(name: "inner", repetitions: 2)
        try inner.add(both)
        for operation in try makeFullGates() + makeFullPulses(both, real) + [.schedule(inner.build())] {
            try builder.add(operation)
        }
        return try builder.build()
    }

    private func makeDrivePulse(_ amplitude: Double, _ amplitudeQ: Double) throws -> ScheduleOperation {
        try .squarePulse(
            amplitude: amplitude, amplitudeQ: amplitudeQ, duration: 2e-8, port: "q0:mw", clock: "q0.01", phase: 45)
    }

    /// Adds a pulse three times, with every argument that places one.
    private func placePulses(_ builder: ScheduleBuilder, _ operation: ScheduleOperation) throws {
        try builder.add(operation, label: "first")
        try builder.add(
            operation, label: "second", relTime: 1e-7, refOp: "first", refPt: .start, refPtNew: .center)
        let constraint = TimingConstraint(
            relTime: 2e-7, refSchedulable: "first", refPt: .center, refPtNew: .end)
        try builder.add(operation, timingConstraints: [constraint])
    }

    private func makeFullGates() throws -> [ScheduleOperation] {
        [
            try .x(qubit: "q0", deviceOverrides: overrides),
            try .y(qubit: "q0", deviceOverrides: overrides),
            try .x90(qubit: "q0", deviceOverrides: overrides),
            try .y90(qubit: "q0", deviceOverrides: overrides),
            try .z(qubit: "q0", deviceOverrides: overrides),
            try .z90(qubit: "q0", deviceOverrides: overrides),
            try .s(qubit: "q0", deviceOverrides: overrides),
            try .sDagger(qubit: "q0", deviceOverrides: overrides),
            try .t(qubit: "q0", deviceOverrides: overrides),
            try .tDagger(qubit: "q0", deviceOverrides: overrides),
            try .h(qubits: ["q0"], deviceOverrides: overrides),
            try .reset(qubits: ["q0", "q1"], deviceOverrides: overrides),
            try .cz(control: "q0", target: "q1", deviceOverrides: overrides),
            try .cnot(control: "q0", target: "q1", deviceOverrides: overrides),
            try .rxy(theta: 90, phi: 30, qubit: "q0", deviceOverrides: overrides),
            try .rz(theta: 90, qubit: "q0", deviceOverrides: overrides),
            try .measure(
                qubits: ["q0", "q1"], acqLabel: "measured", acqProtocol: "ThresholdedIQIntegration",
                averageSegmentRepetitions: false, feedbackTriggerLabel: "m0",
                deviceOverrides: ["reset_clock_phase": false, "acq_weight_type": "SSB"]),
            try .conditionalReset(qubit: "q0", acqLabel: "reset", averageSegmentRepetitions: false),
            try .idlePulse(duration: 1e-9),
        ]
    }

    private func makeFullPulses(
        _ both: ScheduleOperation,
        _ real: ScheduleOperation
    ) throws -> [ScheduleOperation] {
        let port = "q0:res"
        let clock = "q0.ro"
        let mw = "q0:mw"
        let drive = "q0.01"
        let digital = "q0:switch"
        let marker = "q0.digital"
        let samples = [IQPoint(i: 0, q: 0), IQPoint(i: 0, q: 1)]
        return [
            both,
            try .dragPulse(
                amplitude: 0.7, beta: 0.1, duration: 4e-8, port: mw, clock: drive, sigma: 4e-9, phase: 45),
            try .gaussPulse(amplitude: 0.7, duration: 4e-8, port: mw, clock: drive, sigma: 4e-9, phase: 45),
            try .rampPulse(amplitude: 0.7, duration: 4e-8, port: mw, clock: drive, phase: 45),
            try .softSquarePulse(amplitude: 0.7, duration: 4e-8, port: mw, clock: drive, phase: 45),
            try .numericalPulse(
                samples: samples, tSamples: [0, 1e-9], port: mw, clock: drive, amplitude: IQPoint(i: 0.7, q: 0),
                interpolation: .cubic, phase: 45),
            try .voltageOffset(offsetPathI: 0.1, offsetPathQ: 0.2, port: mw, clock: drive),
            try .shiftClockPhase(phaseShift: 90, clock: clock),
            try .setClockPhase(phase: 90, clock: clock),
            try .resetClockPhase(clock: clock),
            try .setClockFrequency(clock: clock, frequency: 7e9),
            try .readClockPhase(clock: clock, reading: "a"),
            try .shiftClockPhaseByReadings(clock: clock, phaseShift: 1, readings: ["a": 2, "b": 3]),
            try .setClockPhaseByReadings(clock: clock, phase: 1, readings: ["a": 2, "b": 3]),
            try .stretchDelay(duration: 1e-9, stretches: ["a": 2, "b": 3]),
            try .synchronize(),
            try .iqIntegration(
                port: port, clock: clock, acqLabel: "iq", duration: 1e-6, weightsA: [0.5, 1],
                weightsB: [0.25, 0.75], averageSegmentRepetitions: false),
            try .thresholdedIqIntegration(
                port: port, clock: clock, duration: 1e-6, acqLabel: "thresholded", acqRotation: 30,
                acqThreshold: 0.5, averageSegmentRepetitions: false, feedbackTriggerLabel: "m1"),
            try .trace(port: port, clock: clock, duration: 1e-6, acqLabel: "trace"),
            try .triggerCount(
                port: port, clock: clock, duration: 1e-6, acqLabel: "count", averageSegmentRepetitions: false,
                fineStartDelay: 1e-9, fineEndDelay: 2e-9),
            try .triggerCountDistribution(
                port: port, clock: clock, duration: 1e-6, acqLabel: "distribution", fineStartDelay: 1e-9,
                fineEndDelay: 2e-9),
            try .thresholdedTriggerCount(
                port: port, clock: clock, duration: 1e-6, threshold: 2, acqLabel: "many",
                feedbackTriggerCondition: .lessThan, averageSegmentRepetitions: false, feedbackTriggerLabel: "m2"),
            try .timetag(
                duration: 1e-6, port: digital, acqLabel: "tag", clock: marker, averageSegmentRepetitions: false,
                timeSource: .last, timeRef: .port, timeRefPort: "q1:switch", fineStartDelay: 1e-9,
                fineEndDelay: 2e-9),
            try .timetagTrace(
                duration: 1e-6, port: digital, acqLabel: "tags", clock: marker, timeRef: .port,
                timeRefPort: "q1:switch", fineStartDelay: 1e-9, fineEndDelay: 2e-9),
            try .markerPulse(
                duration: 1e-6, port: digital, clock: marker, fineStartDelay: 1e-9, fineEndDelay: 2e-9),
            try .timestamp(port: digital, clock: marker),
            try .loop(body: both, repetitions: 3, strategy: .unrolled),
            try .loop(body: .stepped(operation: real, step: 0.05), repetitions: 2),
            try .conditional(
                body: both, feedbackTriggerLabel: "m0", otherFeedbackTriggerLabels: ["m1"],
                feedbackTriggerOperator: .and),
        ]
    }

    @Test("A program is converted to a schedule that runs as often as said")
    func convertsProgram() throws {
        let program = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit q;\nfor int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }"

        let converted = try convertToSchedule(program, options: CompileOptions(repetitions: 7))
        let unrolled = try convertToSchedule(
            program, options: CompileOptions(repetitions: 7, loopStrategy: .unrolled))

        #expect(try converted.toJSON().contains("\"repetitions\":7"))
        #expect(try converted.toJSON() != unrolled.toJSON())
        #expect(try converted.withRepetitions(3).toJSON().contains("\"repetitions\":3"))
    }

    @Test("A program is inspected without converting it")
    func inspectsProgram() throws {
        let summary = try inspectProgram(
            "qubit[100] q;\ninclude \"mine.inc\";\ndefcal measure $3 -> bit { }",
            includes: ["mine.inc": "creg e[4]; x $9;"])

        #expect(summary.qubitRegisters.map(\.size) == [100])
        #expect(summary.bitRegisters.map(\.name) == ["e"])
        #expect(summary.highestHardwareQubit == 9)
        #expect(summary.calibrations.map(\.qubits) == [["$3"]])
        #expect(try inspectProgram("qubit q;").highestHardwareQubit == nil)
    }
}
