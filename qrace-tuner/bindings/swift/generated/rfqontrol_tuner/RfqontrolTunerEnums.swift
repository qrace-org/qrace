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
//
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

import CRfqontrolTuner

extension RfqontrolTunerLayer {
    /// How the text of a document is written. Defined alike in `rfqontrol.h` and `rfqontrol_twin.h`.
    enum RfqFormat: Int {
        case json = 0
        case yaml = 1
        case toml = 2

        static func read(_ native: CRfqontrolTuner.RfqFormat) -> RfqFormat {
            guard let value = RfqFormat(rawValue: Int(native.rawValue)) else {
                fatalError("the library gave \(native.rawValue), which is no RfqFormat: it is of another version")
            }
            return value
        }

        var native: CRfqontrolTuner.RfqFormat {
            CRfqontrolTuner.RfqFormat(rawValue: numericCast(rawValue))
        }
    }

    /// Whether a node of a tune is starting or has ended.
    enum EventKind: Int {
        case started = 0
        case finished = 1

        static func read(_ native: CRfqontrolTuner.RfqTunerEventKind) -> EventKind {
            guard let value = EventKind(rawValue: Int(native.rawValue)) else {
                fatalError("the library gave \(native.rawValue), which is no EventKind: it is of another version")
            }
            return value
        }

        var native: CRfqontrolTuner.RfqTunerEventKind {
            CRfqontrolTuner.RfqTunerEventKind(rawValue: numericCast(rawValue))
        }
    }

    /// What a function did: `RFQ_TUNER_OK`, or why it failed, which `rfq_tuner_last_error_message` says.
    enum Status: Int {
        case ok = 0
        /// An instrument could not be reached, or the connection broke.
        case connectionError = 1
        /// An instrument did not answer in time.
        case timeout = 2
        /// An instrument answered with something its protocol does not allow.
        case protocolError = 3
        /// An instrument reported an error of its own.
        case instrumentError = 4
        /// An instrument, or something asked of it, is not supported.
        case unsupported = 5
        /// The caller passed a value that cannot be used.
        case invalidInput = 6
        /// A fault in rfqontrol-tuner itself.
        case internalError = 7
        /// The caller stopped what was being done before it was done.
        case stopped = 8
        /// A file could not be read or written.
        case ioError = 9
        /// An analysis could not find what it looks for.
        case analysisFailed = 10

        static func read(_ native: Int32) -> Status {
            guard let value = Status(rawValue: Int(native)) else {
                fatalError("the library gave \(native), which is no Status: it is of another version")
            }
            return value
        }
    }

}
