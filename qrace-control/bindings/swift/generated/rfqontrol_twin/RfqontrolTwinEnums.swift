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

import CRfqontrolTwin

extension RfqontrolTwinLayer {
    /// How the text of a chip or a wiring is written. Defined alike in `rfqontrol.h`.
    enum RfqFormat: Int {
        case json = 0
        case yaml = 1
        case toml = 2

        static func read(_ native: CRfqontrolTwin.RfqFormat) -> RfqFormat {
            guard let value = RfqFormat(rawValue: Int(native.rawValue)) else {
                fatalError("the library gave \(native.rawValue), which is no RfqFormat: it is of another version")
            }
            return value
        }

        var native: CRfqontrolTwin.RfqFormat {
            CRfqontrolTwin.RfqFormat(rawValue: numericCast(rawValue))
        }
    }

    /// The type of a module of a twin's cluster.
    enum ModuleType: Int {
        case qcm = 0
        case qcmRf = 1
        case qrm = 2
        case qrmRf = 3
        case qtm = 4

        static func read(_ native: CRfqontrolTwin.RfqTwinModuleType) -> ModuleType {
            guard let value = ModuleType(rawValue: Int(native.rawValue)) else {
                fatalError("the library gave \(native.rawValue), which is no ModuleType: it is of another version")
            }
            return value
        }

        var native: CRfqontrolTwin.RfqTwinModuleType {
            CRfqontrolTwin.RfqTwinModuleType(rawValue: numericCast(rawValue))
        }
    }

    /// Where a drive's carrier goes by a positive phase shift.
    enum PhaseDirection: Int {
        /// Behind, as the `Rz` of `qblox-scheduler` needs. It is the default.
        case behind = 0
        /// Ahead, as Qblox documents.
        case ahead = 1

        static func read(_ native: CRfqontrolTwin.RfqTwinPhaseDirection) -> PhaseDirection {
            guard let value = PhaseDirection(rawValue: Int(native.rawValue)) else {
                fatalError("the library gave \(native.rawValue), which is no PhaseDirection: it is of another version")
            }
            return value
        }

        var native: CRfqontrolTwin.RfqTwinPhaseDirection {
            CRfqontrolTwin.RfqTwinPhaseDirection(rawValue: numericCast(rawValue))
        }
    }

    /// What a call came to. Anything but `RFQ_TWIN_OK` is a failure.
    enum Status: Int {
        case ok = 0
        /// The caller passed a value that cannot be used: a chip, a wiring or an option the twin
        /// refuses, or a null pointer.
        case invalidInput = 1
        /// An instrument of the twin could not listen on a port.
        case listenError = 2
        /// A fault in the twin itself.
        case internalError = 3

        static func read(_ native: Int32) -> Status {
            guard let value = Status(rawValue: Int(native)) else {
                fatalError("the library gave \(native), which is no Status: it is of another version")
            }
            return value
        }
    }

}
