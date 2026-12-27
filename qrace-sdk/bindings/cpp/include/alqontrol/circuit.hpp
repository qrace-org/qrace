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

#include <cstddef>
#include <filesystem>
#include <map>
#include <optional>
#include <string>
#include <type_traits>
#include <utility>
#include <vector>

#include <alqontrol/drawing.hpp>
#include <alqontrol/error.hpp>
#include <alqontrol/generated/alqontrol/api.hpp>
#include <alqontrol/instruction.hpp>
#include <alqontrol/whole_number.hpp>

namespace alqontrol {

/// Some qubits, or some bits, under one name.
struct Register {
    /// What a program calls them.
    std::string name;
    /// How many there are.
    int size;

    friend bool operator==(const Register& left, const Register& right) {
        return left.name == right.name && left.size == right.size;
    }

    friend bool operator!=(const Register& left, const Register& right) {
        return !(left == right);
    }
};

namespace detail {

/// The names and the numbers of a map, such as the values of parameters.
inline std::pair<std::vector<std::optional<std::string>>, std::vector<double>> split_values(
    const std::map<std::string, double>& values
) {
    std::vector<std::optional<std::string>> names;
    std::vector<double> numbers;
    for (const auto& [name, number] : values) {
        names.push_back(name);
        numbers.push_back(number);
    }
    return {names, numbers};
}

}  // namespace detail

/// A quantum circuit, built with Qiskit's methods. It is an OpenQASM 3 program underneath.
///
/// A qubit is a number, from 0 in the order the qubits were added, and so is a bit. Angles are in radians. A
/// copy is a circuit of its own. Several threads may read a circuit at the same time, while none changes it.
class QuantumCircuit {
public:
    /// Makes a circuit of qubits in a register `q` and bits in a register `c`.
    explicit QuantumCircuit(WholeNumber num_qubits = 0, WholeNumber num_clbits = 0)
        : handle_(generated::quantum_circuit_new(
              num_qubits.get_unsigned("num_qubits"), num_clbits.get_unsigned("num_clbits"))) {}

    /// Takes a circuit of the generated layer. A program has no use for it.
    // It takes that type alone, as the 0 of `QuantumCircuit(0)` would be a handle that is null too.
    template <typename Handle, typename = std::enable_if_t<std::is_same_v<Handle, generated::QuantumCircuit>>>
    explicit QuantumCircuit(Handle handle) : handle_(std::move(handle)) {}

    /// Reads an OpenQASM 3 program, or an OpenQASM 2 one. All of it is kept.
    static QuantumCircuit from_qasm(const std::string& qasm) {
        return QuantumCircuit(generated::quantum_circuit_from_qasm(qasm));
    }

    /// Reads the program in a file, with the files it includes, which are read from beside it.
    static QuantumCircuit from_qasm_file(const std::filesystem::path& path) {
        return QuantumCircuit(generated::quantum_circuit_from_qasm_file(path.string()));
    }

    QuantumCircuit(const QuantumCircuit& other)
        : handle_(other.handle_ ? generated::quantum_circuit_copy(other.handle_) : nullptr) {}

    QuantumCircuit(QuantumCircuit&& other) noexcept = default;

    QuantumCircuit& operator=(QuantumCircuit other) noexcept {
        handle_.swap(other.handle_);
        return *this;
    }

    ~QuantumCircuit() = default;

    /// Gives how many qubits the circuit has.
    int num_qubits() const {
        return static_cast<int>(generated::quantum_circuit_num_qubits(handle_));
    }

    /// Gives how many bits the circuit has.
    int num_clbits() const {
        return static_cast<int>(generated::quantum_circuit_num_clbits(handle_));
    }

    /// Gives the registers of qubits, in the order of their qubits.
    std::vector<Register> qregs() const {
        std::vector<Register> qregs;
        const std::size_t count = generated::quantum_circuit_get_qreg_count(handle_);
        for (std::size_t index = 0; index < count; index++) {
            const generated::Register qreg = generated::quantum_circuit_get_qreg(handle_, index);
            qregs.push_back({qreg.name.value(), static_cast<int>(qreg.size)});
        }
        return qregs;
    }

    /// Gives the registers of bits, in the order of their bits.
    std::vector<Register> cregs() const {
        std::vector<Register> cregs;
        const std::size_t count = generated::quantum_circuit_get_creg_count(handle_);
        for (std::size_t index = 0; index < count; index++) {
            const generated::Register creg = generated::quantum_circuit_get_creg(handle_, index);
            cregs.push_back({creg.name.value(), static_cast<int>(creg.size)});
        }
        return cregs;
    }

    /// Gives the names of the parameters that have no value yet: the inputs of the program.
    std::vector<std::string> parameters() const {
        std::vector<std::string> names;
        const std::size_t count = generated::quantum_circuit_get_parameter_count(handle_);
        for (std::size_t index = 0; index < count; index++) {
            names.push_back(generated::quantum_circuit_get_parameter(handle_, index).value());
        }
        return names;
    }

    /// Makes a circuit that is the same, as copying it does: a change to one is no change to the other.
    QuantumCircuit copy() const {
        return *this;
    }

    /// Adds qubits under a name, numbered after the ones there are.
    void add_quantum_register(WholeNumber size, const std::string& name) {
        generated::quantum_circuit_add_quantum_register(handle_, size.get_unsigned("size"), name);
    }

    /// Adds bits under a name, numbered after the ones there are.
    void add_classical_register(WholeNumber size, const std::string& name) {
        generated::quantum_circuit_add_classical_register(handle_, size.get_unsigned("size"), name);
    }

    /// Applies the Hadamard gate.
    void h(WholeNumber qubit) {
        append("h", {}, {qubit});
    }

    /// Applies the Pauli X gate: a bit flip.
    void x(WholeNumber qubit) {
        append("x", {}, {qubit});
    }

    /// Applies the Pauli Y gate.
    void y(WholeNumber qubit) {
        append("y", {}, {qubit});
    }

    /// Applies the Pauli Z gate: a phase flip.
    void z(WholeNumber qubit) {
        append("z", {}, {qubit});
    }

    /// Applies the square root of Z.
    void s(WholeNumber qubit) {
        append("s", {}, {qubit});
    }

    /// Applies the inverse of `s`.
    void sdg(WholeNumber qubit) {
        append("sdg", {}, {qubit});
    }

    /// Applies the square root of `s`.
    void t(WholeNumber qubit) {
        append("t", {}, {qubit});
    }

    /// Applies the inverse of `t`.
    void tdg(WholeNumber qubit) {
        append("tdg", {}, {qubit});
    }

    /// Applies the square root of X.
    void sx(WholeNumber qubit) {
        append("sx", {}, {qubit});
    }

    /// Applies the gate that does nothing.
    void id(WholeNumber qubit) {
        append("id", {}, {qubit});
    }

    /// Applies a phase of `theta` on 1, and none on 0.
    void p(double theta, WholeNumber qubit) {
        append("p", {theta}, {qubit});
    }

    /// Applies `p` with an expression for its angle, as `append_expressions` does.
    void p(const std::string& theta, WholeNumber qubit) {
        append_expressions("p", {theta}, {qubit});
    }

    /// Rotates by `theta` about the x axis.
    void rx(double theta, WholeNumber qubit) {
        append("rx", {theta}, {qubit});
    }

    /// Applies `rx` with an expression for its angle, as `append_expressions` does.
    void rx(const std::string& theta, WholeNumber qubit) {
        append_expressions("rx", {theta}, {qubit});
    }

    /// Rotates by `theta` about the y axis.
    void ry(double theta, WholeNumber qubit) {
        append("ry", {theta}, {qubit});
    }

    /// Applies `ry` with an expression for its angle, as `append_expressions` does.
    void ry(const std::string& theta, WholeNumber qubit) {
        append_expressions("ry", {theta}, {qubit});
    }

    /// Rotates by `phi` about the z axis.
    void rz(double phi, WholeNumber qubit) {
        append("rz", {phi}, {qubit});
    }

    /// Applies `rz` with an expression for its angle, as `append_expressions` does.
    void rz(const std::string& phi, WholeNumber qubit) {
        append_expressions("rz", {phi}, {qubit});
    }

    /// Applies any gate on one qubit, by its three angles: OpenQASM's `U`.
    void u(double theta, double phi, double lam, WholeNumber qubit) {
        append("U", {theta, phi, lam}, {qubit});
    }

    /// Applies X to the target if the control is 1: the CNOT gate.
    void cx(WholeNumber control, WholeNumber target) {
        append("cx", {}, {control, target});
    }

    /// Applies Y to the target if the control is 1.
    void cy(WholeNumber control, WholeNumber target) {
        append("cy", {}, {control, target});
    }

    /// Applies Z to the target if the control is 1.
    void cz(WholeNumber control, WholeNumber target) {
        append("cz", {}, {control, target});
    }

    /// Applies the Hadamard gate to the target if the control is 1.
    void ch(WholeNumber control, WholeNumber target) {
        append("ch", {}, {control, target});
    }

    /// Applies `p` to the target if the control is 1.
    void cp(double theta, WholeNumber control, WholeNumber target) {
        append("cp", {theta}, {control, target});
    }

    /// Applies `cp` with an expression for its angle, as `append_expressions` does.
    void cp(const std::string& theta, WholeNumber control, WholeNumber target) {
        append_expressions("cp", {theta}, {control, target});
    }

    /// Applies `rx` to the target if the control is 1.
    void crx(double theta, WholeNumber control, WholeNumber target) {
        append("crx", {theta}, {control, target});
    }

    /// Applies `crx` with an expression for its angle, as `append_expressions` does.
    void crx(const std::string& theta, WholeNumber control, WholeNumber target) {
        append_expressions("crx", {theta}, {control, target});
    }

    /// Applies `ry` to the target if the control is 1.
    void cry(double theta, WholeNumber control, WholeNumber target) {
        append("cry", {theta}, {control, target});
    }

    /// Applies `cry` with an expression for its angle, as `append_expressions` does.
    void cry(const std::string& theta, WholeNumber control, WholeNumber target) {
        append_expressions("cry", {theta}, {control, target});
    }

    /// Applies `rz` to the target if the control is 1.
    void crz(double theta, WholeNumber control, WholeNumber target) {
        append("crz", {theta}, {control, target});
    }

    /// Applies `crz` with an expression for its angle, as `append_expressions` does.
    void crz(const std::string& theta, WholeNumber control, WholeNumber target) {
        append_expressions("crz", {theta}, {control, target});
    }

    /// Applies Qiskit's `u` to the target, with a phase of `gamma` more, if the control is 1.
    void cu(double theta, double phi, double lam, double gamma, WholeNumber control, WholeNumber target) {
        append("cu", {theta, phi, lam, gamma}, {control, target});
    }

    /// Makes two qubits change places.
    void swap(WholeNumber qubit1, WholeNumber qubit2) {
        append("swap", {}, {qubit1, qubit2});
    }

    /// Applies X to the target if both controls are 1: the Toffoli gate.
    void ccx(WholeNumber control1, WholeNumber control2, WholeNumber target) {
        append("ccx", {}, {control1, control2, target});
    }

    /// Makes two targets change places if the control is 1: the Fredkin gate.
    void cswap(WholeNumber control, WholeNumber target1, WholeNumber target2) {
        append("cswap", {}, {control, target1, target2});
    }

    /// Applies a gate by its name: any above, another of `stdgates.inc`, or one the program defines.
    void append(const std::string& name, const std::vector<double>& angles, const WholeNumbers& qubits) {
        generated::quantum_circuit_append(handle_, name, angles, qubits.get_unsigned("a qubit of '" + name + "'"));
    }

    /// Applies a gate by its name, with angles written as OpenQASM 3 writes them:
    /// `append_expressions("rx", {"2 * theta"}, {0})`. A name in them that the program does not have is a new
    /// parameter of the circuit.
    void append_expressions(
        const std::string& name, const std::vector<std::string>& angles, const WholeNumbers& qubits) {
        const std::vector<std::optional<std::string>> texts(angles.begin(), angles.end());
        const auto places = qubits.get_unsigned("a qubit of '" + name + "'");
        generated::quantum_circuit_append_expressions(handle_, name, texts, places);
    }

    /// Measures a qubit into a bit, or each qubit of a list into the bit at its place in the other:
    /// `measure({0, 1}, {0, 1})`. If one of a list cannot be measured, those before it are.
    void measure(const WholeNumbers& qubits, const WholeNumbers& clbits) {
        const std::vector<std::size_t> places = qubits.get_unsigned("a qubit to measure");
        const std::vector<std::size_t> bits = clbits.get_unsigned("a bit to measure into");
        if (places.size() != bits.size()) {
            throw Error(
                "invalid input: " + std::to_string(places.size()) + " qubits cannot be measured into "
                    + std::to_string(bits.size()) + " bits",
                ErrorKind::invalid_input);
        }
        for (std::size_t index = 0; index < places.size(); index++) {
            generated::quantum_circuit_measure(handle_, places[index], bits[index]);
        }
    }

    /// Measures every qubit into a new register of bits, `meas`, after a barrier.
    void measure_all() {
        generated::quantum_circuit_measure_all(handle_);
    }

    /// Puts a qubit back to 0.
    void reset(WholeNumber qubit) {
        generated::quantum_circuit_reset(handle_, qubit.get_unsigned("qubit"));
    }

    /// Puts a barrier on these qubits, or on all of them if none is given.
    void barrier(const WholeNumbers& qubits = {}) {
        generated::quantum_circuit_barrier(handle_, qubits.get_unsigned("a qubit of a barrier"));
    }

    /// Makes a qubit wait, or each of a list, or all of them for an empty list. A unit is `ns`, `us`, `ms` or
    /// `s`.
    void delay(double duration, const WholeNumbers& qubits, const std::string& unit) {
        generated::quantum_circuit_delay(handle_, duration, qubits.get_unsigned("a qubit of a delay"), unit);
    }

    /// Makes a circuit with these parameters given values: `assign_parameters({{"theta", 0.5}})`. The others stay
    /// parameters, and this circuit is not changed.
    QuantumCircuit assign_parameters(const std::map<std::string, double>& values) const {
        const auto [names, numbers] = detail::split_values(values);
        return QuantumCircuit(generated::quantum_circuit_assign_parameters(handle_, names, numbers));
    }

    /// Makes a circuit of this one with another after it. Qubit n of the other is the n-th of `qubits`, and its
    /// bit n the n-th of `clbits`: `compose(other, {2, 0})`. With none given, they are the first of this
    /// circuit's.
    QuantumCircuit compose(
        const QuantumCircuit& other,
        const WholeNumbers& qubits = {},
        const WholeNumbers& clbits = {}
    ) const {
        return QuantumCircuit(generated::quantum_circuit_compose(
            handle_,
            other.handle_,
            qubits.get_unsigned("a qubit to compose on"),
            clbits.get_unsigned("a bit to compose on")));
    }

    /// Makes the circuit that undoes this one: the inverse of each gate, the last first.
    QuantumCircuit inverse() const {
        return QuantumCircuit(generated::quantum_circuit_inverse(handle_));
    }

    /// Makes the circuit that does what this one does where `num_ctrl_qubits` more qubits are all 1. They are
    /// its first qubits, in a register `control`.
    QuantumCircuit control(WholeNumber num_ctrl_qubits = 1) const {
        return QuantumCircuit(
            generated::quantum_circuit_control(handle_, num_ctrl_qubits.get_unsigned("num_ctrl_qubits")));
    }

    /// Makes the circuit that does this one `exponent` times, or its inverse if that is below 0.
    QuantumCircuit power(WholeNumber exponent) const {
        return QuantumCircuit(generated::quantum_circuit_power(handle_, exponent.get_int32("exponent")));
    }

    /// Counts the steps the circuit takes if operations on different qubits are done at once.
    int depth() const {
        return static_cast<int>(generated::quantum_circuit_depth(handle_));
    }

    /// Counts the gates, measurements, resets and delays of the circuit.
    int size() const {
        return static_cast<int>(generated::quantum_circuit_size(handle_));
    }

    /// Counts each operation of the circuit, by name.
    std::map<std::string, int> count_ops() const {
        const generated::Counts counts = generated::quantum_circuit_count_ops(handle_);
        std::map<std::string, int> operations;
        const std::size_t name_count = generated::counts_get_count(counts);
        for (std::size_t index = 0; index < name_count; index++) {
            const generated::Count entry = generated::counts_get(counts, index);
            operations.emplace(entry.key.value(), static_cast<int>(entry.count));
        }
        return operations;
    }

    /// Lists what the circuit does: its loops are run, and its definitions opened down to the gates.
    std::vector<Instruction> instructions() const {
        return detail::read_instructions(generated::quantum_circuit_get_instructions(handle_));
    }

    /// Writes the circuit as the text of an OpenQASM 3 program.
    std::string to_qasm() const {
        return generated::quantum_circuit_to_qasm(handle_).value();
    }

    /// Draws the circuit as text, for a terminal.
    std::string draw(const DrawOptions& options = {}) const {
        return generated::draw(handle_, detail::write_options(options)).value();
    }

    /// Draws the circuit as the text of an SVG file, for a page.
    std::string draw_svg(const SvgOptions& options = {}) const {
        return generated::draw_svg(handle_, detail::write_options(options)).value();
    }

    /// Draws the circuit as the text of a LaTeX file, for a paper. It uses the package quantikz.
    std::string draw_latex(const LatexOptions& options = {}) const {
        return generated::draw_latex(handle_, detail::write_options(options)).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::QuantumCircuit& handle() const {
        return handle_;
    }

private:
    generated::QuantumCircuit handle_;
};

}  // namespace alqontrol
