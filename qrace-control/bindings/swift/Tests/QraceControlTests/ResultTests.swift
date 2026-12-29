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


import Testing

@testable import QraceControl

/// What the package makes of the values of the library, for those that no program here measures.
struct ResultTests {
    @Test("A value of an enum is named as that of the library")
    func namesEnumsAlike() {
        for value in 0..<16 {
            #expect(
                getName(AcquisitionProtocol(rawValue: value))
                    == getName(QraceControlLayer.AcquisitionProtocol(rawValue: value)))
            #expect(getName(BinMode(rawValue: value)) == getName(QraceControlLayer.BinMode(rawValue: value)))
            #expect(getName(ModuleType(rawValue: value)) == getName(QraceTwinLayer.ModuleType(rawValue: value)))
            #expect(
                getName(QraceControlLayer.Format(rawValue: value))
                    == getName(QraceTwinLayer.QraceControlFormat(rawValue: value)))
        }
    }

    @Test("Times of all windows are cut where each window ends")
    func cutsTraces() {
        let result = QraceControlLayer.AcquisitionResult(kind: .timeTraces, values: [1, 2, 3], traceEnds: [2, 2, 3])

        #expect(AcquisitionResult(result).values == .timeTraces([[1, 2], [], [3]]))
    }

    @Test("Counts and times are as the library gives them")
    func readsCounts() {
        let counts = QraceControlLayer.AcquisitionResult(kind: .counts, values: [3, 4])
        let times = QraceControlLayer.AcquisitionResult(kind: .times, values: [1.5])
        let distribution = QraceControlLayer.AcquisitionResult(
            kind: .distribution, counts: [0, 2], occurrences: [7, 1])

        #expect(AcquisitionResult(counts).values == .counts([3, 4]))
        #expect(AcquisitionResult(times).values == .times([1.5]))
        #expect(
            AcquisitionResult(distribution).values
                == .distribution([
                    TriggerCount(count: 0, occurrences: 7), TriggerCount(count: 2, occurrences: 1),
                ]))
    }

    private func getName<Value>(_ value: Value?) -> String? {
        value.map { "\($0)" }
    }
}
