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

#pragma once

#include <complex>
#include <filesystem>
#include <initializer_list>
#include <map>
#include <optional>
#include <set>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#include <qrace.hpp>

#include "utils/files.hpp"
#include "utils/json.hpp"
#include "utils/testing.hpp"

namespace cases {

using namespace qrace;

inline void require_known_names(const Json& object, const std::set<std::string>& known) {
    for (const auto& field : object.fields()) {
        require(known.count(field.first) == 1, "the tests do not know the field '" + field.first + "'");
    }
}

inline void require_known_names_of_each(const Json& object, const std::string& name, const std::set<std::string>& known) {
    if (const Json* list = object.find(name)) {
        for (const Json& item : list->items()) {
            require_known_names(item, known);
        }
    }
}

/// Checks that the tests know every field of a case, so that nothing of it is left out: see
/// `crates/interface/c/tests/cases/case.rs`.
inline void require_known_case(const Json& test_case) {
    require_known_names(
        test_case,
        {"name", "circuit", "qasm", "qasm_file", "algorithm", "search", "is_formatted", "is_converted", "calls",
         "calls_on_copy", "combinations", "values", "drawings", "run", "fit", "measured", "counts", "histogram",
         "has_state", "has_expectation_value", "has_gradient", "observable"});
    const std::set<std::string> names_of_call = {"method", "params", "qubits", "clbits", "unit", "size", "name"};
    require_known_names_of_each(test_case, "calls", names_of_call);
    require_known_names_of_each(test_case, "calls_on_copy", names_of_call);
    require_known_names_of_each(
        test_case, "combinations", {"method", "qasm", "qubits", "clbits", "num_ctrl_qubits", "exponent"});
    require_known_names_of_each(test_case, "drawings", {"output", "fold", "width", "scale", "theme"});
    const std::map<std::string, std::set<std::string>> names_of_parts = {
        {"circuit", {"qubits", "clbits"}},
        {"algorithm",
         {"name", "num_qubits", "unitary", "marked_states", "oracle", "state_preparation", "entanglement", "reps",
          "cost_operator", "amplitudes"}},
        {"search", {"num_solutions", "num_qubits"}},
        {"histogram", {"scale", "theme", "should_show_probabilities"}},
        {"run", {"shots", "seed", "max_qubits", "noise"}},
        {"fit",
         {"num_qubits", "coupling_map", "basis_gates", "device_config", "optimization_level", "initial_layout",
          "should_reset_qubits"}},
    };
    for (const auto& [part, names] : names_of_parts) {
        if (const Json* field = test_case.find(part)) {
            require_known_names(*field, names);
        }
    }
    const Json* run = test_case.find("run");
    const Json* noise = run == nullptr ? nullptr : run->find("noise");
    if (noise != nullptr) {
        require_known_names(
            *noise,
            {"bit_flip", "phase_flip", "depolarizing", "depolarizing_two_qubit", "readout_0_as_1", "readout_1_as_0",
             "relaxation"});
        if (const Json* times = noise->find("relaxation")) {
            require_known_names(*times, {"t1", "t2", "gate_seconds"});
        }
    }
}

template <typename Value>
Json to_pairs(const std::map<std::string, Value>& values) {
    Json::List pairs;
    for (const auto& [name, value] : values) {
        pairs.push_back(Json::List{name, value});
    }
    return pairs;
}

inline Json to_pairs(const std::vector<Register>& registers) {
    Json::List pairs;
    for (const Register& some : registers) {
        pairs.push_back(Json::List{some.name, some.size});
    }
    return pairs;
}

inline std::vector<std::string> get_texts(const Json& object, const std::string& name) {
    std::vector<std::string> texts;
    if (const Json* list = object.find(name)) {
        for (const Json& item : list->items()) {
            texts.push_back(item.text());
        }
    }
    return texts;
}

/// Makes the observable of a list of pairs, each a Pauli string and its number.
inline SparsePauliOp get_observable(const Json& terms) {
    std::vector<std::pair<std::string, double>> list;
    for (const Json& term : terms.items()) {
        list.emplace_back(term.items().at(0).text(), term.items().at(1).number());
    }
    return SparsePauliOp::from_list(list);
}

inline Entanglement get_entanglement(const std::string& name) {
    static const std::map<std::string, Entanglement> entanglements = {
        {"reverse_linear", Entanglement::reverse_linear},
        {"linear", Entanglement::linear},
        {"circular", Entanglement::circular},
        {"full", Entanglement::full},
    };
    return entanglements.at(name);
}

inline Theme get_theme(const Json& options) {
    static const std::map<std::string, Theme> themes = {
        {"", Theme::light}, {"light", Theme::light}, {"dark", Theme::dark}};
    return themes.at(options.text_or_empty("theme"));
}

inline double get_scale(const Json& options) {
    return options.find("scale") == nullptr ? 1 : options.number_or_0("scale");
}

inline HistogramOptions get_histogram_options(const Json& options) {
    const Json* should_show_probabilities = options.find("should_show_probabilities");
    return {
        get_scale(options),
        get_theme(options),
        should_show_probabilities != nullptr && should_show_probabilities->is_true(),
    };
}

inline std::optional<WholeNumber> get_optional(const Json& object, const std::string& name) {
    const Json* field = object.find(name);
    return field == nullptr ? std::nullopt : std::optional<WholeNumber>(field->integer());
}

inline QuantumCircuit make_algorithm(const Json& algorithm) {
    const std::string name = algorithm.text_or_empty("name");
    const int num_qubits = algorithm.integer_or_0("num_qubits");
    const std::optional<WholeNumber> reps = get_optional(algorithm, "reps");
    if (name == "qft") {
        return qft(num_qubits);
    }
    if (name == "phase_estimation") {
        return phase_estimation(num_qubits, QuantumCircuit::from_qasm(algorithm.text_or_empty("unitary")));
    }
    if (name == "grover_oracle") {
        return grover_oracle(get_texts(algorithm, "marked_states"));
    }
    if (name == "grover_operator") {
        const auto oracle = QuantumCircuit::from_qasm(algorithm.text_or_empty("oracle"));
        const Json* start = algorithm.find("state_preparation");
        return start == nullptr ? grover_operator(oracle)
                                : grover_operator(oracle, QuantumCircuit::from_qasm(start->text()));
    }
    if (name == "real_amplitudes") {
        return reps ? real_amplitudes(num_qubits, get_entanglement(algorithm.text_or_empty("entanglement")), *reps)
                    : real_amplitudes(num_qubits);
    }
    if (name == "efficient_su2") {
        return reps ? efficient_su2(num_qubits, get_entanglement(algorithm.text_or_empty("entanglement")), *reps)
                    : efficient_su2(num_qubits);
    }
    if (name == "qaoa_ansatz") {
        const SparsePauliOp cost = get_observable(algorithm.fields().at("cost_operator"));
        return reps ? qaoa_ansatz(cost, *reps) : qaoa_ansatz(cost);
    }
    if (name == "adder") {
        return adder(num_qubits);
    }
    if (name == "multiplier") {
        return multiplier(num_qubits);
    }
    if (name == "prepare_state") {
        std::vector<std::complex<double>> amplitudes;
        for (const Json& amplitude : algorithm.fields().at("amplitudes").items()) {
            amplitudes.emplace_back(amplitude.items().at(0).number(), amplitude.items().at(1).number());
        }
        return prepare_state(amplitudes);
    }
    throw std::logic_error("there is no circuit '" + name + "'");
}

/// Calls the method of a gate, by its name.
inline void call_gate(
    QuantumCircuit& circuit,
    const std::string& name,
    const std::vector<double>& angles,
    const std::vector<int>& qubits
) {
    using Circuit = QuantumCircuit;
    using Number = WholeNumber;
    static const std::map<std::string, void (Circuit::*)(Number)> on_one = {
        {"h", &Circuit::h}, {"x", &Circuit::x}, {"y", &Circuit::y}, {"z", &Circuit::z}, {"s", &Circuit::s},
        {"sdg", &Circuit::sdg}, {"t", &Circuit::t}, {"tdg", &Circuit::tdg}, {"sx", &Circuit::sx},
        {"id", &Circuit::id}, {"reset", &Circuit::reset}};
    static const std::map<std::string, void (Circuit::*)(double, Number)> turns = {
        {"p", &Circuit::p}, {"rx", &Circuit::rx}, {"ry", &Circuit::ry}, {"rz", &Circuit::rz}};
    static const std::map<std::string, void (Circuit::*)(Number, Number)> on_two = {
        {"cx", &Circuit::cx}, {"cy", &Circuit::cy}, {"cz", &Circuit::cz}, {"ch", &Circuit::ch},
        {"swap", &Circuit::swap}};
    static const std::map<std::string, void (Circuit::*)(double, Number, Number)> controlled_turns = {
        {"cp", &Circuit::cp}, {"crx", &Circuit::crx}, {"cry", &Circuit::cry}, {"crz", &Circuit::crz}};
    static const std::map<std::string, void (Circuit::*)(Number, Number, Number)> on_three = {
        {"ccx", &Circuit::ccx}, {"cswap", &Circuit::cswap}};

    if (on_one.count(name) == 1) {
        (circuit.*on_one.at(name))(qubits.at(0));
    } else if (turns.count(name) == 1) {
        (circuit.*turns.at(name))(angles.at(0), qubits.at(0));
    } else if (on_two.count(name) == 1) {
        (circuit.*on_two.at(name))(qubits.at(0), qubits.at(1));
    } else if (controlled_turns.count(name) == 1) {
        (circuit.*controlled_turns.at(name))(angles.at(0), qubits.at(0), qubits.at(1));
    } else if (on_three.count(name) == 1) {
        (circuit.*on_three.at(name))(qubits.at(0), qubits.at(1), qubits.at(2));
    } else if (name == "u") {
        circuit.u(angles.at(0), angles.at(1), angles.at(2), qubits.at(0));
    } else if (name == "cu") {
        circuit.cu(angles.at(0), angles.at(1), angles.at(2), angles.at(3), qubits.at(0), qubits.at(1));
    } else {
        throw std::logic_error("there is no method '" + name + "'");
    }
}

inline void make_call(QuantumCircuit& circuit, const Json& call) {
    const std::string method = call.text_or_empty("method");
    const auto angles = call.numbers<double>("params");
    const auto qubits = call.numbers<int>("qubits");
    if (method == "add_quantum_register") {
        circuit.add_quantum_register(call.integer_or_0("size"), call.text_or_empty("name"));
    } else if (method == "add_classical_register") {
        circuit.add_classical_register(call.integer_or_0("size"), call.text_or_empty("name"));
    } else if (method == "append") {
        circuit.append(call.text_or_empty("name"), angles, qubits);
    } else if (method == "barrier") {
        circuit.barrier(qubits);
    } else if (method == "delay") {
        circuit.delay(angles.at(0), qubits, call.text_or_empty("unit"));
    } else if (method == "measure") {
        circuit.measure(qubits, call.numbers<int>("clbits"));
    } else if (method == "measure_all") {
        circuit.measure_all();
    } else {
        call_gate(circuit, method, angles, qubits);
    }
}

inline void make_calls(QuantumCircuit& circuit, const Json& test_case, const std::string& name) {
    if (const Json* calls = test_case.find(name)) {
        for (const Json& call : calls->items()) {
            make_call(circuit, call);
        }
    }
}

inline QuantumCircuit start_circuit(const Json& test_case, const std::filesystem::path& folder) {
    if (const Json* qasm = test_case.find("qasm")) {
        return QuantumCircuit::from_qasm(qasm->text());
    }
    if (const Json* file = test_case.find("qasm_file")) {
        return QuantumCircuit::from_qasm_file(folder / file->text());
    }
    if (const Json* algorithm = test_case.find("algorithm")) {
        return make_algorithm(*algorithm);
    }
    const Json* size = test_case.find("circuit");
    return size == nullptr ? QuantumCircuit()
                           : QuantumCircuit(size->integer_or_0("qubits"), size->integer_or_0("clbits"));
}

inline QuantumCircuit combine(const QuantumCircuit& circuit, const Json& combination) {
    const std::string method = combination.text_or_empty("method");
    if (method == "compose") {
        return circuit.compose(
            QuantumCircuit::from_qasm(combination.text_or_empty("qasm")),
            combination.numbers<int>("qubits"),
            combination.numbers<int>("clbits"));
    }
    if (method == "inverse") {
        return circuit.inverse();
    }
    if (method == "control") {
        return circuit.control(combination.integer_or_0("num_ctrl_qubits"));
    }
    if (method == "power") {
        return circuit.power(combination.integer_or_0("exponent"));
    }
    throw std::logic_error("there is no method '" + method + "'");
}

inline std::string draw(const QuantumCircuit& circuit, const Json& drawing) {
    const std::string output = drawing.text_or_empty("output");
    const std::optional<WholeNumber> fold = get_optional(drawing, "fold");
    if (output == "text") {
        return circuit.draw({fold});
    }
    if (output == "svg") {
        SvgOptions options{fold, get_scale(drawing), get_theme(drawing)};
        if (const Json* width = drawing.find("width")) {
            options.width = width->number();
        }
        return circuit.draw_svg(options);
    }
    if (output == "latex") {
        return circuit.draw_latex({fold});
    }
    throw std::logic_error("there is no drawing '" + output + "'");
}

inline void add_circuit(Json::Object& outcome, const QuantumCircuit& circuit) {
    outcome["qasm"] = circuit.to_qasm();
    outcome["num_qubits"] = circuit.num_qubits();
    outcome["num_clbits"] = circuit.num_clbits();
    outcome["qregs"] = to_pairs(circuit.qregs());
    outcome["cregs"] = to_pairs(circuit.cregs());
    outcome["parameters"] = circuit.parameters();
}

inline void add_size(Json::Object& outcome, const QuantumCircuit& circuit) {
    outcome["depth"] = circuit.depth();
    outcome["size"] = circuit.size();
    outcome["count_ops"] = to_pairs(circuit.count_ops());
}

inline void add_observable(Json::Object& outcome, const SparsePauliOp& observable) {
    Json::List terms;
    for (const auto& [label, coefficient] : observable.to_list()) {
        terms.push_back(Json::List{label, coefficient});
    }
    outcome["observable"] = terms;
    outcome["num_qubits_of_observable"] = observable.num_qubits();
}

inline void add_counts(Json::Object& outcome, const Counts& counts, const Json& test_case) {
    outcome["counts"] = to_pairs(counts);
    const Json* histogram = test_case.find("histogram");
    outcome["histogram"] = histogram == nullptr
        ? draw_histogram_svg(counts)
        : draw_histogram_svg(counts, get_histogram_options(*histogram));
    if (const Json* terms = test_case.find("observable")) {
        const SparsePauliOp observable = get_observable(*terms);
        add_observable(outcome, observable);
        outcome["expectation_value_of_counts"] = get_expectation_value_of_counts(counts, observable);
    }
}

inline NoiseModel get_noise(const Json& noise) {
    NoiseModel model;
    model.bit_flip = noise.number_or_0("bit_flip");
    model.phase_flip = noise.number_or_0("phase_flip");
    model.depolarizing = noise.number_or_0("depolarizing");
    model.depolarizing_two_qubit = noise.number_or_0("depolarizing_two_qubit");
    model.readout_0_as_1 = noise.number_or_0("readout_0_as_1");
    model.readout_1_as_0 = noise.number_or_0("readout_1_as_0");
    if (const Json* times = noise.find("relaxation")) {
        model.relaxation = {times->number_or_0("t1"), times->number_or_0("t2"), times->number_or_0("gate_seconds")};
    }
    return model;
}

inline void add_run(Json::Object& outcome, const QuantumCircuit& circuit, const Json& run, const Json& test_case) {
    SimulationOptions options;
    options.shots = get_optional(run, "shots");
    options.seed = get_optional(run, "seed");
    options.max_qubits = get_optional(run, "max_qubits");
    if (const Json* noise = run.find("noise")) {
        options.noise = get_noise(*noise);
    }
    const SimulationResult result = simulate(circuit, options);
    outcome["shots"] = result.shots();
    outcome["seed"] = result.seed();
    add_counts(outcome, result.get_counts(), test_case);
}

inline void add_state(Json::Object& outcome, const QuantumCircuit& circuit, const Json& test_case) {
    const Statevector state = get_statevector(circuit);
    Json::List amplitudes;
    for (const std::complex<double>& amplitude : state.amplitudes()) {
        amplitudes.push_back(Json::List{amplitude.real(), amplitude.imag()});
    }
    outcome["amplitudes"] = amplitudes;
    outcome["probabilities"] = state.probabilities();
    outcome["probabilities_dict"] = to_pairs(state.probabilities_dict());
    if (const Json* terms = test_case.find("observable")) {
        const SparsePauliOp observable = get_observable(*terms);
        add_observable(outcome, observable);
        outcome["expectation_value_of_state"] = state.expectation_value(observable);
    }
}

inline Target get_target(const Json& fit, const std::filesystem::path& folder) {
    if (const Json* file = fit.find("device_config")) {
        return Target::from_device_config(read_file(folder / file->text()));
    }
    std::vector<std::pair<int, int>> coupling_map;
    for (const Json& pair : fit.fields().at("coupling_map").items()) {
        coupling_map.emplace_back(pair.items().at(0).integer(), pair.items().at(1).integer());
    }
    return Target(fit.integer_or_0("num_qubits"), coupling_map, get_texts(fit, "basis_gates"));
}

/// What a circuit is once it is fitted. Its program is not in it: the last digits of its angles differ between
/// processors.
inline Json fit_circuit(
    const QuantumCircuit& circuit,
    const Json& fit,
    const Json& test_case,
    const std::filesystem::path& folder
) {
    const Target target = get_target(fit, folder);
    TranspileOptions options;
    options.optimization_level = get_optional(fit, "optimization_level");
    if (fit.find("initial_layout") != nullptr) {
        options.initial_layout = fit.numbers<int>("initial_layout");
    }
    if (const Json* should_reset_qubits = fit.find("should_reset_qubits")) {
        options.should_reset_qubits = should_reset_qubits->is_true();
    }
    const FittedCircuit fitted = transpile(circuit, target, options);

    Json::List coupling_map;
    for (const auto& [qubit1, qubit2] : target.coupling_map()) {
        coupling_map.push_back(Json::List{qubit1, qubit2});
    }
    Json::Object outcome;
    outcome["qubits"] = target.qubits();
    outcome["coupling_map"] = coupling_map;
    outcome["initial_layout"] = fitted.initial_layout;
    outcome["final_layout"] = fitted.final_layout;
    add_size(outcome, fitted.circuit);
    if (const Json* run = test_case.find("run")) {
        add_run(outcome, fitted.circuit, *run, test_case);
    }
    return outcome;
}

/// What is asked of the circuit before its parameters have values.
inline void add_unassigned(Json::Object& outcome, const QuantumCircuit& circuit, const Json& test_case) {
    if (test_case.find("calls_on_copy") != nullptr) {
        QuantumCircuit copy = circuit;
        make_calls(copy, test_case, "calls_on_copy");
        outcome["qasm_of_copy"] = copy.to_qasm();
    }
    if (const Json* combinations = test_case.find("combinations")) {
        Json::List programs;
        for (const Json& combination : combinations->items()) {
            programs.push_back(combine(circuit, combination).to_qasm());
        }
        outcome["combinations"] = programs;
    }
    add_circuit(outcome, circuit);
}

inline std::map<std::string, double> get_values(const Json& test_case) {
    std::map<std::string, double> values;
    if (const Json* field = test_case.find("values")) {
        for (const auto& [name, value] : field->fields()) {
            values[name] = value.number();
        }
    }
    return values;
}

inline void add_drawings(Json::Object& outcome, const QuantumCircuit& circuit, const Json& test_case) {
    outcome["text"] = circuit.draw();
    outcome["svg"] = circuit.draw_svg();
    outcome["latex"] = circuit.draw_latex();
    Json::List drawings;
    if (const Json* asked = test_case.find("drawings")) {
        for (const Json& drawing : asked->items()) {
            drawings.push_back(draw(circuit, drawing));
        }
    }
    outcome["drawings"] = drawings;
}

inline void add_counts_of_shots(Json::Object& outcome, const QuantumCircuit& circuit, const Json& measured) {
    std::map<std::string, std::vector<double>> bits;
    for (const auto& field : measured.fields()) {
        bits[field.first] = measured.numbers<double>(field.first);
    }
    outcome["counts_of_shots"] = to_pairs(get_counts_of_shots(circuit, bits));
}

/// All that is known of a case, by name.
inline Json::Object get_outcome(const Json& test_case, const std::filesystem::path& folder) {
    Json::Object outcome;
    if (const Json* pairs = test_case.find("counts")) {
        Counts counts;
        for (const Json& pair : pairs->items()) {
            counts[pair.items().at(0).text()] = pair.items().at(1).integer();
        }
        add_counts(outcome, counts, test_case);
        return outcome;
    }
    if (test_case.is_set("is_formatted")) {
        outcome["formatted"] = format_qasm(test_case.text_or_empty("qasm"));
    }
    if (test_case.is_set("is_converted")) {
        outcome["converted"] = convert_qasm2(test_case.text_or_empty("qasm"));
    }
    if (const Json* search = test_case.find("search")) {
        outcome["optimal_num_iterations"] =
            optimal_num_iterations(search->integer_or_0("num_solutions"), search->integer_or_0("num_qubits"));
    }
    QuantumCircuit unassigned = start_circuit(test_case, folder);
    make_calls(unassigned, test_case, "calls");
    add_unassigned(outcome, unassigned, test_case);
    const std::map<std::string, double> values = get_values(test_case);
    if (test_case.is_set("has_gradient")) {
        outcome["gradient"] = get_gradient(unassigned, values, get_observable(test_case.fields().at("observable")));
    }
    const QuantumCircuit circuit = unassigned.assign_parameters(values);
    add_drawings(outcome, circuit, test_case);
    add_size(outcome, circuit);
    if (const Json* run = test_case.find("run")) {
        add_run(outcome, circuit, *run, test_case);
    }
    if (test_case.is_set("has_state")) {
        add_state(outcome, circuit, test_case);
    }
    if (test_case.is_set("has_expectation_value")) {
        outcome["expectation_value"] =
            get_expectation_value(circuit, get_observable(test_case.fields().at("observable")));
    }
    if (const Json* measured = test_case.find("measured")) {
        add_counts_of_shots(outcome, circuit, *measured);
    }
    if (const Json* fit = test_case.find("fit")) {
        outcome["fitted"] = fit_circuit(circuit, *fit, test_case, folder);
    }
    return outcome;
}

inline Json describe_error(const Error& error) {
    static const std::map<ErrorKind, std::string> kinds = {
        {ErrorKind::connection_error, "connection error"},
        {ErrorKind::timeout, "timeout"},
        {ErrorKind::backend_error, "backend error"},
        {ErrorKind::invalid_input, "invalid input"},
        {ErrorKind::unsupported, "unsupported"},
        {ErrorKind::internal_error, "internal error"},
    };
    return Json::Object{
        {"kind", kinds.at(error.kind())},
        {"line", error.line()},
        {"column", error.column()},
        {"message", std::string(error.what())},
    };
}

inline Json::Object get_outcome_or_error(const Json& test_case, const std::filesystem::path& folder) {
    try {
        return get_outcome(test_case, folder);
    } catch (const Error& error) {
        return {{"error", describe_error(error)}};
    }
}

}  // namespace cases

/// The cases every wrapper passes: what each gives is what Rust gives.
inline std::vector<Test> case_tests(const std::filesystem::path& repository) {
    const std::filesystem::path folder = repository / "bindings/cases";
    const Json all = JsonReader::read(read_file(folder / "cases.json"));
    const Json expected = JsonReader::read(read_file(folder / "expected.json"));
    std::vector<Test> tests;
    for (const Json& test_case : all.items()) {
        const std::string name = test_case.fields().at("name").text();
        const Json outcome = expected.fields().at(name);
        tests.push_back({"case: " + name, [test_case, outcome, folder, name] {
            cases::require_known_case(test_case);
            outcome.require_same(cases::get_outcome_or_error(test_case, folder), name);
        }});
    }
    return tests;
}
