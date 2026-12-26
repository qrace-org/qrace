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


/// What one acquisition measured.
public struct AcquisitionResult: Equatable, Sendable {
    /// What was measured, one repetition after the other. A value nothing was acquired for is NaN.
    public enum Values: Equatable, Sendable {
        /// A 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged.
        case thresholded([Double])
        /// Points of the IQ plane.
        case iq([IQPoint])
        /// Counts of triggers.
        case counts([Double])
        /// Each count of triggers there was, and how many repetitions had it.
        case distribution([TriggerCount])
        /// Times of triggers, in nanoseconds.
        case times([Double])
        /// For each window, the times of its triggers, in nanoseconds.
        case timeTraces([[Double]])
    }

    /// How the acquisition was made.
    public let acquisitionProtocol: AcquisitionProtocol
    /// What repeating the program did to it.
    public let binMode: BinMode
    /// How many repetitions the values hold: 1 if they were averaged into one.
    public let repetitions: Int
    public let values: Values

    /// Copies one result.
    init(_ result: RfqontrolLayer.AcquisitionResult) {
        acquisitionProtocol = AcquisitionProtocol(rawValue: result.protocol_.rawValue)!
        binMode = BinMode(rawValue: result.binMode.rawValue)!
        repetitions = Int(result.repetitions)
        values = AcquisitionResult.readValues(result)
    }

    /// Copies the results of a run out of the library, by label.
    static func readAll(_ results: RfqontrolLayer.Results) throws -> [String: AcquisitionResult] {
        var resultsByLabel: [String: AcquisitionResult] = [:]
        for index in 0..<(try RfqontrolLayer.resultsGetCount(results: results)) {
            let result = try RfqontrolLayer.resultsGet(results: results, index: index)
            resultsByLabel[result.label!] = AcquisitionResult(result)
        }
        return resultsByLabel
    }

    private static func readValues(_ result: RfqontrolLayer.AcquisitionResult) -> Values {
        switch result.kind {
        case .thresholded:
            return .thresholded(result.values)
        case .iq:
            return .iq(zip(result.values, result.imaginary).map { IQPoint(i: $0, q: $1) })
        case .counts:
            return .counts(result.values)
        case .distribution:
            let pairs = zip(result.counts, result.occurrences)
            return .distribution(pairs.map { TriggerCount(count: Int($0), occurrences: Int($1)) })
        case .times:
            return .times(result.values)
        case .timeTraces:
            return .timeTraces(readTraces(result))
        }
    }

    /// Cuts the times of all windows, which are one after the other, where each window ends.
    private static func readTraces(_ result: RfqontrolLayer.AcquisitionResult) -> [[Double]] {
        var traces: [[Double]] = []
        var start = 0
        for end in result.traceEnds {
            traces.append(Array(result.values[start..<end]))
            start = end
        }
        return traces
    }
}

/// A point of the IQ plane.
public struct IQPoint: Hashable, Sendable {
    public let i: Double
    public let q: Double
}

/// How many repetitions had a count of triggers.
public struct TriggerCount: Hashable, Sendable {
    public let count: Int
    public let occurrences: Int
}
