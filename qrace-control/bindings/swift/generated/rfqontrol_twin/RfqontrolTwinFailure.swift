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
//
// Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

extension RfqontrolTwinLayer {
    /// What a call that failed throws.
    struct Failure: Error, CustomStringConvertible {
        /// What the library says went wrong, or `nil` if the library was not called.
        let status: Status?
        let message: String
        /// The line of the program's text the failure is at, from 1, or 0.
        let line: UInt32
        /// The column of the line, from 1, or 0.
        let column: UInt32
        /// What a program is refused for, as JSON, if the library says it.
        let detail: String?

        var description: String {
            message
        }

        static func make(status: Status, message: String, line: UInt32, column: UInt32, detail: String?) -> Failure {
            Failure(status: status, message: message, line: line, column: column, detail: detail)
        }

        /// The error of a value that the library was not given, as it cannot take it.
        static func makeInvalidArgument(_ message: String) -> Failure {
            Failure(status: nil, message: message, line: 0, column: 0, detail: nil)
        }
    }
}
