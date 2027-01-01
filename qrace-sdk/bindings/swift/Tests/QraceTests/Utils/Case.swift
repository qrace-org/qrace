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

import Qrace
import Testing

/// One of the cases of `bindings/cases` that every wrapper passes, and what Rust gives for it.
struct Case: CustomTestStringConvertible, Sendable {
    let name: String
    let fields: JSON
    let expected: JSON

    var testDescription: String {
        name
    }

    static func readAll() throws -> [Case] {
        let cases = try JSON.read(contentsOfFile: getPath("cases.json"))
        let expected = try JSON.read(contentsOfFile: getPath("expected.json"))
        return try cases.items.map { fields in
            let name = try fields.getText("name")
            return Case(name: name, fields: fields, expected: try #require(expected[name]))
        }
    }

    /// Gives the path of a file that a case names.
    static func getPath(_ file: String) -> String {
        Repository.getPath("bindings/cases/\(file)")
    }

    /// The names of the fields that the tests do not know, so that nothing of a case is left out: see
    /// `crates/interface/c/tests/cases/case.rs`.
    func findUnknownFields() -> [String] {
        Case.findUnknownFields(fields, at: "")
    }

    /// The fields each part of a case may have, by where it is.
    private static let knownFields: [String: Set<String>] = [
        "": [
            "name", "circuit", "qasm", "qasm_file", "algorithm", "search", "is_formatted", "is_converted", "calls",
            "calls_on_copy", "combinations", "values", "drawings", "run", "fit", "measured", "counts", "histogram",
            "has_state", "has_expectation_value", "has_gradient", "observable",
        ],
        ".circuit": ["qubits", "clbits"],
        ".algorithm": [
            "name", "num_qubits", "unitary", "marked_states", "oracle", "state_preparation", "entanglement", "reps",
            "cost_operator", "amplitudes",
        ],
        ".search": ["num_solutions", "num_qubits"],
        ".calls": ["method", "params", "qubits", "clbits", "unit", "size", "name"],
        ".calls_on_copy": ["method", "params", "qubits", "clbits", "unit", "size", "name"],
        ".combinations": ["method", "qasm", "qubits", "clbits", "num_ctrl_qubits", "exponent"],
        ".drawings": ["output", "fold", "width", "scale", "theme"],
        ".run": ["shots", "seed", "max_qubits", "noise"],
        ".run.noise": [
            "bit_flip", "phase_flip", "depolarizing", "depolarizing_two_qubit", "readout_0_as_1", "readout_1_as_0",
            "relaxation",
        ],
        ".run.noise.relaxation": ["t1", "t2", "gate_seconds"],
        ".fit": [
            "num_qubits", "coupling_map", "basis_gates", "device_config", "optimization_level", "initial_layout",
            "should_reset_qubits",
        ],
        ".histogram": ["scale", "theme", "should_show_probabilities"],
    ]

    /// The parts whose fields are names of the case's own.
    private static let namedParts: Set<String> = [".values", ".measured"]

    private static func findUnknownFields(_ value: JSON, at place: String) -> [String] {
        switch value {
        case .list(let items):
            return items.flatMap { findUnknownFields($0, at: place) }
        case .object(let fields) where !namedParts.contains(place):
            return fields.flatMap { name, field in
                let isKnown = knownFields[place]?.contains(name) ?? false
                return isKnown ? findUnknownFields(field, at: "\(place).\(name)") : ["\(place).\(name)"]
            }
        default:
            return []
        }
    }
}
