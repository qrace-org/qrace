// This code is part of alqontrol.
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
// Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

import CAlqontrol

extension AlqontrolLayer {
    /// Which qubits a layer of an ansatz ties together, each pair with a `cx`.
    enum Entanglement: Int {
        /// Each qubit with the next, the last pair first. It gives the same as
        /// `ALQ_ENTANGLEMENT_FULL`, with fewer gates.
        case reverseLinear = 0
        /// Each qubit with the next, the first pair first.
        case linear = 1
        /// The last qubit with the first, and then as `ALQ_ENTANGLEMENT_LINEAR`.
        case circular = 2
        /// Each qubit with every one after it.
        case full = 3

        static func read(_ native: CAlqontrol.AlqEntanglement) -> Entanglement {
            guard let value = Entanglement(rawValue: Int(native.rawValue)) else {
                fatalError("the library gave \(native.rawValue), which is no Entanglement: it is of another version")
            }
            return value
        }

        var native: CAlqontrol.AlqEntanglement {
            CAlqontrol.AlqEntanglement(rawValue: numericCast(rawValue))
        }
    }

    /// How far a job is.
    enum JobStatus: Int {
        /// It waits for its turn.
        case queued = 0
        case running = 1
        /// It ran, and what it measured can be read.
        case done = 2
        case cancelled = 3
        case failed = 4

        static func read(_ native: CAlqontrol.AlqJobStatus) -> JobStatus {
            guard let value = JobStatus(rawValue: Int(native.rawValue)) else {
                fatalError("the library gave \(native.rawValue), which is no JobStatus: it is of another version")
            }
            return value
        }

        var native: CAlqontrol.AlqJobStatus {
            CAlqontrol.AlqJobStatus(rawValue: numericCast(rawValue))
        }
    }

    /// What a call came to. Anything but `ALQ_OK` is a failure.
    ///
    /// The numbers are those of rfqontrol's `RfqStatus`, which has more of them: alqontrol has no
    /// instrument to fail.
    enum Status: Int {
        case ok = 0
        /// A server could not be reached, or the connection broke.
        case connectionError = 1
        /// A server did not answer in time.
        case timeout = 2
        /// A server or a quantum computer reported a failure of its own, such as a job that failed.
        case backendError = 4
        /// What is asked is not supported: a statement that is not simulated yet, or a circuit of
        /// more qubits than fit in memory.
        case unsupported = 5
        /// The caller passed a value that cannot be used.
        case invalidInput = 6
        /// A fault in alqontrol itself.
        case internalError = 7

        static func read(_ native: Int32) -> Status {
            guard let value = Status(rawValue: Int(native)) else {
                fatalError("the library gave \(native), which is no Status: it is of another version")
            }
            return value
        }
    }

    /// The page a drawing is made for.
    enum Theme: Int {
        /// Dark lines on white.
        case light = 0
        /// Light lines on near black.
        case dark = 1

        static func read(_ native: CAlqontrol.AlqTheme) -> Theme {
            guard let value = Theme(rawValue: Int(native.rawValue)) else {
                fatalError("the library gave \(native.rawValue), which is no Theme: it is of another version")
            }
            return value
        }

        var native: CAlqontrol.AlqTheme {
            CAlqontrol.AlqTheme(rawValue: numericCast(rawValue))
        }
    }

}
