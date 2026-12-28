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



import Foundation
import Rfqontrol
import Testing

private let qcmSlot = 2
private let qrmSlot = 4
private let binCount = 10

struct SequencerTests {
    private let acquiring = Q1Sequence(
        program: """
                  move    0, R0     # bin
                  move    10, R1    # bins left
                  move    0, R2     # weight
            shot: play    0, 0, 4
                  acquire_weighed 0, R0, R2, R2, 100
                  add     R0, 1, R0
                  wait    1000
                  loop    R1, @shot
                  stop
            """,
        waveforms: ["block": Waveform([0.5, 0.5, 0.5, 0.5], index: 0)],
        weights: ["flat": Waveform([1, 1, 1, 1], index: 0)],
        acquisitions: ["averaged": AcquisitionSpec(binCount, index: 0), "single": AcquisitionSpec(1, index: 1)]
    )

    @Test("A sequence runs and its acquisitions come back")
    func runsSequence() async throws {
        try await connect { cluster in
            try await cluster.uploadSequence(slot: qrmSlot, sequencer: 0, acquiring)
            try await cluster.armSequencer(slot: qrmSlot, sequencer: 0)
            let armed = try await cluster.getSequencerStatus(slot: qrmSlot, sequencer: 0)
            try await cluster.startSequencer(slot: qrmSlot, sequencer: 0)
            let stopped = try await cluster.waitForSequencer(slot: qrmSlot, sequencer: 0)
            let acquisitions = try await cluster.getAcquisitions(slot: qrmSlot, sequencer: 0)
            try await cluster.stopSequencer(slot: qrmSlot, sequencer: 0)
            try await cluster.checkErrorQueue()

            #expect(armed.state == .armed && armed.status == .okay)
            #expect(stopped.state == .stopped && stopped.errFlags.isEmpty)
            #expect(acquisitions.keys.sorted() == ["averaged", "single"])
            let bins = try #require(acquisitions["averaged"]).bins
            #expect(bins.path0.count == binCount && bins.threshold.count == binCount)
            #expect(bins.avgCnt == Array(repeating: 1, count: binCount))
            #expect(acquisitions["single"]?.bins.path0.first?.isNaN == true)
            #expect(acquisitions["single"]?.index == 1)
        }
    }

    // The numbers are those of the Python wrapper: a waveform, a weight or a path in the place of another changes them.
    @Test("Each path plays its waveform and is weighed by its weight")
    func playsEachPath() async throws {
        let sequence = Q1Sequence(
            program: "set_mrk 15\nplay 0, 1, 4\nacquire_weighed 0, 0, 0, 1, 1000\nstop",
            waveforms: ["i": makeConstant(0.5, 1200, 0), "q": makeConstant(0.25, 1200, 1)],
            weights: ["first": makeConstant(1, 600, 0), "second": makeConstant(0.5, 600, 1)],
            acquisitions: ["m": AcquisitionSpec(1, index: 0)]
        )
        let twin = try TwoQubits.startTwin(TwinOptions(seed: 7))
        let cluster = try await Cluster.connect(to: twin.clusterAddress)

        try await cluster.uploadSequence(slot: qrmSlot, sequencer: 0, sequence)
        try await cluster.armSequencer(slot: qrmSlot, sequencer: 0)
        try await cluster.startSequencer(slot: qrmSlot, sequencer: 0)
        _ = try await cluster.waitForSequencer(slot: qrmSlot, sequencer: 0)
        let bins = try #require(try await cluster.getAcquisitions(slot: qrmSlot, sequencer: 0)["m"]).bins

        #expect(abs(bins.path0[0] - 25.323410034179688) < 1e-4)
        #expect(abs(bins.path1[0] - 6.4148454666137695) < 1e-4)
        await cluster.close()
        twin.stop()
    }

    @Test("A misspelled key of a sequence file is refused")
    func refusesMisspelledKey() throws {
        let error = #expect(throws: RfqontrolError.self) {
            _ = try Q1Sequence(json: #"{"program": "stop", "weigths": {}}"#)
        }
        #expect(error?.kind == .invalidInput && error?.message.contains("weigths") == true)
    }

    @Test("Every sequencer is started and stopped and a scope kept")
    func keepsScope() async throws {
        try await connect { cluster in
            try await cluster.uploadSequence(slot: qrmSlot, sequencer: 0, acquiring)
            try await cluster.armSequencer(slot: qrmSlot, sequencer: 0)
            try await cluster.startAllSequencers()
            _ = try await cluster.waitForSequencer(slot: qrmSlot, sequencer: 0)
            try await cluster.storeScopeAcquisition(slot: qrmSlot, sequencer: 0, name: "single")
            let stored = try await cluster.getAcquisitions(slot: qrmSlot, sequencer: 0)
            try await cluster.deleteAcquisitionData(slot: qrmSlot, sequencer: 0)
            let deleted = try await cluster.getAcquisitions(slot: qrmSlot, sequencer: 0)
            try await cluster.armSequencer(slot: qrmSlot, sequencer: 0)
            try await cluster.stopAllSequencers()

            #expect(stored["single"]?.scope.path0.data.count == 16384)
            #expect(deleted["averaged"]?.bins.avgCnt == Array(repeating: 0, count: binCount))
            #expect(try await cluster.getSequencerStatus(slot: qrmSlot, sequencer: 0).state == .stopped)
        }
    }

    @Test("A sequence needs only a program, which has to assemble")
    func refusesProgram() async throws {
        try await connect { cluster in
            try await cluster.uploadSequence(slot: qcmSlot, sequencer: 0, Q1Sequence(program: "wait 100\nstop"))

            let error = await #expect(throws: RfqontrolError.self) {
                try await cluster.uploadSequence(slot: qcmSlot, sequencer: 0, Q1Sequence(program: "fly R0\nstop"))
            }
            #expect(error?.kind == .instrument)
        }
    }

    @Test("A sequence file is read")
    func readsSequence() throws {
        let sequence = try Q1Sequence(
            json: """
                {"program": "stop", "waveforms": {"a": {"data": [0.5, -1], "index": 0}},
                 "acquisitions": {"m": {"num_bins": 2, "index": 0}}}
                """)

        let expected = Q1Sequence(
            program: "stop",
            waveforms: ["a": Waveform([0.5, -1], index: 0)],
            acquisitions: ["m": AcquisitionSpec(2, index: 0)]
        )
        #expect(sequence == expected)
    }

    @Test("A sequencer configuration is updated in part")
    func updatesConfig() async throws {
        try await connect { cluster in
            try await cluster.updateSequencerConfig(
                slot: qcmSlot, sequencer: 0, changes: ["/seq_proc/sync_en": true, "/awg/0/nco/freq_hz": 50e6])

            let config = try await cluster.getSequencerConfig(slot: qcmSlot, sequencer: 0)
            #expect(config["seq_proc"]?["sync_en"] == true)
            #expect(config["awg"]?[0]?["nco"]?["freq_hz"] == 50e6)
            await #expect(throws: RfqontrolError.self) {
                try await cluster.updateSequencerConfig(slot: qcmSlot, sequencer: 0, changes: ["/awg/0/nco/x": 1])
            }
        }
    }

    @Test("Channel maps and module settings are set and read back")
    func setsChannels() async throws {
        try await connect { cluster in
            let map = ChannelMap(path0: [0], path1: [1])
            try await cluster.setChannelMap(slot: qcmSlot, sequencer: 0, map)
            #expect(try await cluster.getChannelMap(slot: qcmSlot, sequencer: 0) == map)
            try await cluster.setAcquisitionChannelMap(slot: qrmSlot, sequencer: 0, map)
            #expect(try await cluster.getAcquisitionChannelMap(slot: qrmSlot, sequencer: 0) == map)
            try await cluster.setModuleParameter(slot: qcmSlot, .dacOffset, index: 1, to: 0.25)
            let offset = try await cluster.getModuleParameter(slot: qcmSlot, .dacOffset, index: 1)
            #expect(abs(offset - 0.25) < 1e-3)
            try await cluster.updateScopeConfig(slot: qrmSlot, changes: [:])
            _ = try await cluster.getScopeConfig(slot: qrmSlot)
            try await cluster.setReferenceSource(isInternal: false)
        }
    }

    @Test("The channels of a timetag module are set and read")
    func setsTimetagChannels() async throws {
        try await connect(["--module", "6=qtm"]) { cluster in
            try await cluster.updateIOChannelConfig(slot: 6, channel: 0, changes: ["out_mode": "high"])

            #expect(try await cluster.getIOChannelConfig(slot: 6, channel: 0)["out_mode"] == "high")
            _ = try await cluster.getIOChannelScopeData(slot: 6, channel: 0)
        }
    }

    private func connect(_ arguments: [String] = [], _ call: (Cluster) async throws -> Void) async throws {
        let emulator = try Emulator(["qblox", "--port", "0"] + arguments)
        defer { emulator.stop() }
        try await call(Cluster.connect(to: emulator.address))
    }

    private func makeConstant(_ value: Double, _ count: Int, _ index: Int) -> Waveform {
        Waveform(Array(repeating: value, count: count), index: index)
    }
}
