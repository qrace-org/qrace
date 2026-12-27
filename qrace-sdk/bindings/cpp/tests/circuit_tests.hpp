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

#pragma once

#include <filesystem>
#include <limits>
#include <map>
#include <set>
#include <string>
#include <utility>
#include <vector>

#include <alqontrol.hpp>

#include "utils/circuits.hpp"
#include "utils/testing.hpp"

inline std::vector<Test> circuit_tests(const std::filesystem::path& repository) {
    using namespace alqontrol;
    static const std::string parametric_program =
        "input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;";
    return {
        {"a circuit has as many qubits and bits as it is given, and none if it is given no number", [] {
            const QuantumCircuit circuit(3, 2);
            const QuantumCircuit empty;

            require(circuit.qregs() == std::vector<Register>{{"q", 3}}, "the qubits differ");
            require(circuit.cregs() == std::vector<Register>{{"c", 2}}, "the bits differ");
            require_equal(0, empty.num_qubits() + empty.num_clbits() + QuantumCircuit(0).num_qubits());
        }},
        {"a circuit is read from a file", [repository] {
            const auto circuit = QuantumCircuit::from_qasm_file(repository / "examples/bell.qasm");

            require(circuit.count_ops() == make_bell_pair().count_ops(), "the operations differ");
        }},
        {"a file that is none, or a folder, is refused", [repository] {
            require_throws<Error>([&] { QuantumCircuit::from_qasm_file(repository / "examples/none.qasm"); });
            require_throws<Error>([&] { QuantumCircuit::from_qasm_file(repository / "examples"); });
        }},
        {"a mistake in a program is thrown with its line and column", [] {
            const auto refusal = require_throws<Error>([] { QuantumCircuit::from_qasm("qubit q;\n\n  ¤"); });

            require(refusal.kind() == ErrorKind::invalid_input, "the kind differs");
            require_equal(3U, refusal.line());
            require_equal(3U, refusal.column());
            require_contains(refusal.what(), "unexpected character '¤'");
        }},
        {"a list of qubits is measured into a list of as many bits, and one qubit into one", [] {
            QuantumCircuit circuit(3, 3);
            circuit.measure({0, 1}, {1, 0});
            circuit.measure(2, 2);
            circuit.measure({}, {});

            require_contains(
                circuit.to_qasm(), "c[1] = measure q[0];\nc[0] = measure q[1];\nc[2] = measure q[2];\n");
            require_equal(3, circuit.size());
        }},
        {"any container of whole numbers is a list of qubits", [] {
            QuantumCircuit circuit(3, 3);
            circuit.delay(1, std::set<long>{0, 1, 2}, "ns");
            circuit.measure(std::vector<std::size_t>{0, 1}, std::vector<int>{0, 1});

            require_contains(circuit.to_qasm(), "delay[1ns] q[0], q[1], q[2];");
            require_contains(circuit.to_qasm(), "c[1] = measure q[1];");
        }},
        {"an empty list is every qubit to a barrier and to a delay", [] {
            QuantumCircuit circuit(2);
            circuit.barrier();
            circuit.delay(1, {}, "ns");

            require_contains(circuit.to_qasm(), "barrier;\ndelay[1ns];\n");
        }},
        {"a circuit lists what it does", [] {
            const auto circuit = QuantumCircuit::from_qasm(
                "include \"stdgates.inc\"; qubit[2] q; bit[2] c; bit d; negctrl @ rx(0.5) q[1], q[0];"
                " c = measure q; d = measure q[0];"
                " if (c == 2) { x q[1]; if (d) { delay[2s] q[0]; } } else { h q[0]; }");

            const std::vector<alqontrol::Instruction> instructions = circuit.instructions();

            require(instructions.size() == 5, "there are not 5 instructions");
            const alqontrol::Instruction crx{"crx_o0", {0.5}, {1, 0}, {}, std::nullopt, {}, {}};
            require(instructions[0] == crx, "crx differs");
            const alqontrol::Instruction measurement{"measure", {}, {1}, {1}, std::nullopt, {}, {}};
            require(instructions[2] == measurement, "the second measurement differs");
            const alqontrol::Instruction& branch = instructions[4];
            require(branch.condition == alqontrol::Condition{{0, 1}, {2}}, "the condition differs");
            require(branch.if_block.at(0).name == "x" && branch.else_block.at(0).name == "h", "the blocks differ");
            const alqontrol::Instruction& inner = branch.if_block.at(1);
            require(inner.condition == alqontrol::Condition{{2}, {1}}, "the inner condition differs");
            require(inner.if_block.at(0).params == std::vector<double>{2.0}, "the delay differs");
        }},
        {"a name in an angle is a new parameter of the circuit", [] {
            QuantumCircuit circuit(1);
            circuit.rx("2 * theta", 0);
            circuit.append_expressions("U", {"theta", "0.5", "phi"}, 0);

            require(circuit.parameters() == std::vector<std::string>{"theta", "phi"}, "the parameters differ");
            require_contains(circuit.to_qasm(), "rx(2 * theta) q[0];\nU(theta, 0.5, phi) q[0];");
        }},
        {"a parameter is given a value in a new circuit", [] {
            const auto circuit = QuantumCircuit::from_qasm(parametric_program);
            const QuantumCircuit assigned = circuit.assign_parameters({{"phi", 0.5}});

            require(assigned.parameters() == std::vector<std::string>{"theta"}, "phi has no value");
            require(circuit.parameters() == std::vector<std::string>{"theta", "phi"}, "the circuit is changed");
            const auto refusal = require_throws<Error>([&] { circuit.assign_parameters({{"lam", 1}}); });
            require_contains(refusal.what(), "no input named 'lam'");
        }},
        {"a copy is apart from its circuit, however it is made", [] {
            QuantumCircuit circuit = make_bell_pair();
            const std::string program = circuit.to_qasm();
            const QuantumCircuit constructed(circuit);
            const QuantumCircuit copied = circuit.copy();
            QuantumCircuit assigned;
            assigned = circuit;

            circuit.x(0);

            require(circuit.to_qasm() != program, "the circuit is as it was");
            require_equal(program, constructed.to_qasm());
            require_equal(program, copied.to_qasm());
            require_equal(program, assigned.to_qasm());
        }},
        {"a circuit that is moved from is refused, and may be given another", [] {
            QuantumCircuit circuit = make_bell_pair();
            const QuantumCircuit moved = std::move(circuit);
            const QuantumCircuit oracle = grover_oracle({"11"});

            require_equal(2, moved.num_qubits());
            require_throws<Error>([&] { circuit.h(0); });
            require_throws<Error>([&] { simulate(circuit); });
            require_throws<Error>([&] { grover_operator(oracle, circuit); });
            const QuantumCircuit copy = circuit;
            require_throws<Error>([&] { copy.size(); });
            circuit = moved;
            require_equal(2, circuit.num_qubits());
        }},
        {"a circuit made of others leaves them as they are", [] {
            QuantumCircuit circuit(3);
            circuit.h(0);
            QuantumCircuit flip(1);
            flip.x(0);

            const QuantumCircuit composed = circuit.compose(flip.control(), {2, 0}).compose(flip, 1);

            require_contains(composed.to_qasm(), "h q[0];\ncx q[2], q[0];\nx q[1];");
            require_equal(2, circuit.compose(circuit).size());
            require_equal(1, circuit.size());
            require_equal(1, flip.num_qubits());
        }},
        {"a power takes the least number there is", [] {
            const QuantumCircuit empty(1);

            require_equal(0, empty.power(std::numeric_limits<int>::min()).size());
        }},
        {"a program is formatted, and one of OpenQASM 2 converted", [] {
            require_equal("qubit q;\nh q;\n", format_qasm("qubit   q;h    q;"));
            require_equal(
                "OPENQASM 3.0;\ninclude \"stdgates.inc\";",
                convert_qasm2("OPENQASM 2.0;\ninclude \"qelib1.inc\";"));
        }},
    };
}
