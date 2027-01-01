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
import Foundation
import Testing

/// The cases every wrapper passes: what each gives is what Rust gives.
@Suite(.longCallLimit)
struct CaseTests {
    @Test("A case gives what Rust gives", arguments: try Case.readAll())
    func givesWhatRustGives(_ testCase: Case) async throws {
        #expect(testCase.findUnknownFields() == [])

        let outcome = try await getOutcomeOrError(testCase.fields)

        #expect(testCase.expected.findDifference(outcome) == nil)
    }
}

private struct UnknownName: Error {
    let name: String
}

private func getOutcomeOrError(_ testCase: JSON) async throws -> JSON {
    do {
        return .object(try await getOutcome(testCase))
    } catch let error as QraceError {
        return .object(["error": describeError(error)])
    }
}

/// All that is known of a case, by name.
private func getOutcome(_ testCase: JSON) async throws -> [String: JSON] {
    if let pairs = testCase["counts"] {
        let counts = pairs.items.map { ($0.items[0].text!, $0.items[1].integer!) }
        return try describeCounts(Dictionary(uniqueKeysWithValues: counts), testCase)
    }
    var outcome: [String: JSON] = [:]
    if testCase["is_formatted"]?.isTrue == true {
        outcome["formatted"] = .text(try formatQASM(try testCase.getText("qasm")))
    }
    if testCase["is_converted"]?.isTrue == true {
        outcome["converted"] = .text(try convertQASM2(try testCase.getText("qasm")))
    }
    if let search = testCase["search"] {
        let count = try optimalNumIterations(
            numSolutions: try search.getInteger("num_solutions"), numQubits: try search.getInteger("num_qubits"))
        outcome["optimal_num_iterations"] = .number(Double(count))
    }
    var unassigned = try startCircuit(testCase)
    try makeCalls(&unassigned, testCase["calls"])
    outcome.add(try describeUnassigned(unassigned, testCase))

    let values = testCase["values"]?.fields.compactMapValues(\.number) ?? [:]
    if testCase["has_gradient"]?.isTrue == true {
        let observable = try getObservable(testCase["observable"])
        outcome["gradient"] = .numbers(try await getGradient(unassigned, values, observable))
    }
    outcome.add(try await describeAssigned(try unassigned.assignParameters(values), testCase))
    return outcome
}

/// What is asked of the circuit before its parameters have values.
private func describeUnassigned(_ circuit: QuantumCircuit, _ testCase: JSON) throws -> [String: JSON] {
    var outcome: [String: JSON] = [
        "num_qubits": .number(Double(circuit.numQubits)),
        "num_clbits": .number(Double(circuit.numClbits)),
        "qregs": describeRegisters(circuit.qregs),
        "cregs": describeRegisters(circuit.cregs),
        "parameters": .list(circuit.parameters.map { .text($0) }),
    ]
    if let calls = testCase["calls_on_copy"] {
        var copy = circuit
        try makeCalls(&copy, calls)
        outcome["qasm_of_copy"] = .text(copy.toQASM())
    }
    if let combinations = testCase["combinations"] {
        outcome["combinations"] = .list(try combinations.items.map { .text(try combine(circuit, $0).toQASM()) })
    }
    // After the calls on the copy, which leave the circuit as it is.
    outcome["qasm"] = .text(circuit.toQASM())
    return outcome
}

/// What is asked of the circuit once its parameters have values.
private func describeAssigned(_ circuit: QuantumCircuit, _ testCase: JSON) async throws -> [String: JSON] {
    var outcome: [String: JSON] = [
        "text": .text(try circuit.draw()),
        "svg": .text(try circuit.drawSVG()),
        "latex": .text(try circuit.drawLaTeX()),
        "drawings": .list(try testCase["drawings"]?.items.map { .text(try draw(circuit, $0)) } ?? []),
    ]
    outcome.add(try describeSize(circuit))
    if let run = testCase["run"] {
        outcome.add(try await describeRun(circuit, run, testCase))
    }
    if testCase["has_state"]?.isTrue == true {
        outcome.add(try await describeState(circuit, testCase))
    }
    if testCase["has_expectation_value"]?.isTrue == true {
        let observable = try getObservable(testCase["observable"])
        outcome["expectation_value"] = .number(try await getExpectationValue(circuit, observable))
    }
    if let measured = testCase["measured"] {
        let bits = measured.fields.mapValues { $0.items.compactMap(\.number) }
        outcome["counts_of_shots"] = .pairs(try getCountsOfShots(circuit, bits))
    }
    if let fit = testCase["fit"] {
        outcome["fitted"] = .object(try await describeFit(circuit, fit, testCase))
    }
    return outcome
}

private func describeRegisters(_ registers: [Register]) -> JSON {
    .list(registers.map { .list([.text($0.name), .number(Double($0.size))]) })
}

private func describeSize(_ circuit: QuantumCircuit) throws -> [String: JSON] {
    [
        "depth": .number(Double(try circuit.depth())),
        "size": .number(Double(try circuit.size())),
        "count_ops": .pairs(try circuit.countOps()),
    ]
}

private func describeRun(_ circuit: QuantumCircuit, _ run: JSON, _ testCase: JSON) async throws -> [String: JSON] {
    var options = SimulationOptions()
    options.shots = run["shots"]?.integer ?? options.shots
    options.seed = run["seed"]?.integer.map(UInt64.init)
    options.maxQubits = run["max_qubits"]?.integer
    options.noise = run["noise"].map(getNoise)
    let result = try await simulate(circuit, options: options)
    var outcome = try describeCounts(result.getCounts(), testCase)
    outcome["shots"] = .number(Double(result.shots))
    outcome["seed"] = .number(Double(result.seed))
    return outcome
}

private func describeCounts(_ counts: Counts, _ testCase: JSON) throws -> [String: JSON] {
    let histogram = testCase["histogram"]
    let svg = try drawHistogramSVG(
        counts,
        scale: histogram?["scale"]?.number ?? 1,
        theme: try getTheme(histogram),
        shouldShowProbabilities: histogram?["should_show_probabilities"]?.isTrue ?? false)
    var outcome: [String: JSON] = ["counts": .pairs(counts), "histogram": .text(svg)]
    if let terms = testCase["observable"] {
        let observable = try getObservable(terms)
        outcome.add(describeObservable(observable))
        outcome["expectation_value_of_counts"] = .number(try getExpectationValueOfCounts(counts, observable))
    }
    return outcome
}

private func describeState(_ circuit: QuantumCircuit, _ testCase: JSON) async throws -> [String: JSON] {
    let state = try await getStatevector(circuit)
    var outcome: [String: JSON] = [
        "amplitudes": .list(state.amplitudes().map { .numbers([$0.real, $0.imaginary]) }),
        "probabilities": .numbers(state.probabilities()),
        "probabilities_dict": .pairs(try state.probabilitiesDict()),
    ]
    if let terms = testCase["observable"] {
        let observable = try getObservable(terms)
        outcome.add(describeObservable(observable))
        outcome["expectation_value_of_state"] = .number(try state.expectationValue(observable))
    }
    return outcome
}

private func describeObservable(_ observable: SparsePauliOp) -> [String: JSON] {
    [
        "observable": .list(observable.toList().map { .list([.text($0.0), .number($0.1)]) }),
        "num_qubits_of_observable": .number(Double(observable.numQubits)),
    ]
}

/// What a circuit is once it is fitted. Its program is not in it: the last digits of its angles differ between
/// processors.
private func describeFit(_ circuit: QuantumCircuit, _ fit: JSON, _ testCase: JSON) async throws -> [String: JSON] {
    let target = try getTarget(fit)
    var options = TranspileOptions()
    options.optimizationLevel = fit["optimization_level"]?.integer ?? options.optimizationLevel
    options.initialLayout = fit["initial_layout"].map { $0.items.compactMap(\.integer) }
    options.shouldResetQubits = fit["should_reset_qubits"]?.isTrue ?? options.shouldResetQubits
    let fitted = try await transpile(circuit, target: target, options: options)

    var outcome: [String: JSON] = [
        "qubits": .numbers(target.qubits),
        "coupling_map": .list(target.couplingMap.map { .numbers([$0.0, $0.1]) }),
        "initial_layout": .numbers(fitted.initialLayout),
        "final_layout": .numbers(fitted.finalLayout),
    ]
    outcome.add(try describeSize(fitted.circuit))
    if let run = testCase["run"] {
        outcome.add(try await describeRun(fitted.circuit, run, testCase))
    }
    return outcome
}

private func describeError(_ error: QraceError) -> JSON {
    let kind =
        switch error.kind {
        case .invalidInput: "invalid input"
        case .unsupported: "unsupported"
        case .internalError: "internal error"
        case .connectionError: "connection error"
        case .timeout: "timeout"
        case .backendError: "backend error"
        }
    return .object([
        "kind": .text(kind),
        "line": .number(Double(error.line)),
        "column": .number(Double(error.column)),
        "message": .text(error.message),
    ])
}

private func startCircuit(_ testCase: JSON) throws -> QuantumCircuit {
    if let qasm = testCase["qasm"]?.text {
        return try QuantumCircuit(qasm: qasm)
    }
    if let file = testCase["qasm_file"]?.text {
        return try QuantumCircuit(contentsOfFile: Case.getPath(file))
    }
    if let algorithm = testCase["algorithm"] {
        return try makeAlgorithm(algorithm)
    }
    let size = testCase["circuit"]
    return try QuantumCircuit(size?["qubits"]?.integer ?? 0, size?["clbits"]?.integer ?? 0)
}

private func makeAlgorithm(_ algorithm: JSON) throws -> QuantumCircuit {
    switch try algorithm.getText("name") {
    case "qft":
        return try qft(try algorithm.getInteger("num_qubits"))
    case "phase_estimation":
        let unitary = try QuantumCircuit(qasm: try algorithm.getText("unitary"))
        return try phaseEstimation(try algorithm.getInteger("num_qubits"), unitary)
    case "grover_oracle":
        return try groverOracle(algorithm.getTexts("marked_states"))
    case "grover_operator":
        let oracle = try QuantumCircuit(qasm: try algorithm.getText("oracle"))
        let start = try algorithm["state_preparation"]?.text.map { try QuantumCircuit(qasm: $0) }
        return try groverOperator(oracle, statePreparation: start)
    case "real_amplitudes":
        let numQubits = try algorithm.getInteger("num_qubits")
        let entanglement = try getEntanglement(algorithm)
        return try realAmplitudes(numQubits, entanglement: entanglement, reps: algorithm["reps"]?.integer ?? 3)
    case "efficient_su2":
        let numQubits = try algorithm.getInteger("num_qubits")
        let entanglement = try getEntanglement(algorithm)
        return try efficientSU2(numQubits, entanglement: entanglement, reps: algorithm["reps"]?.integer ?? 3)
    case "qaoa_ansatz":
        return try qaoaAnsatz(try getObservable(algorithm["cost_operator"]), reps: algorithm["reps"]?.integer ?? 1)
    case "adder":
        return try adder(try algorithm.getInteger("num_qubits"))
    case "multiplier":
        return try multiplier(try algorithm.getInteger("num_qubits"))
    case "prepare_state":
        let amplitudes = algorithm["amplitudes"]?.items ?? []
        return try prepareState(amplitudes.map { Complex($0.items[0].number!, $0.items[1].number!) })
    case let name:
        throw UnknownName(name: name)
    }
}

private func makeCalls(_ circuit: inout QuantumCircuit, _ calls: JSON?) throws {
    for call in calls?.items ?? [] {
        try makeCall(&circuit, call)
    }
}

private func makeCall(_ circuit: inout QuantumCircuit, _ call: JSON) throws {
    let method = try call.getText("method")
    let qubits = call.getIntegers("qubits")
    let angles = call.getNumbers("params")
    switch method {
    case "add_quantum_register":
        try circuit.addQuantumRegister(size: try call.getInteger("size"), name: try call.getText("name"))
    case "add_classical_register":
        try circuit.addClassicalRegister(size: try call.getInteger("size"), name: try call.getText("name"))
    case "append": try circuit.append(try call.getText("name"), angles: angles, qubits: qubits)
    case "barrier": try circuit.barrier(qubits)
    case "delay": try circuit.delay(angles[0], qubits, unit: try call.getText("unit"))
    case "measure": try circuit.measure(qubits, call.getIntegers("clbits"))
    case "measure_all": try circuit.measureAll()
    default: try applyGate(&circuit, method, angles, qubits)
    }
}

/// Calls the method of a gate, by its name.
private func applyGate(
    _ circuit: inout QuantumCircuit,
    _ name: String,
    _ angles: [Double],
    _ qubits: [Int]
) throws {
    switch name {
    case "h": try circuit.h(qubits[0])
    case "x": try circuit.x(qubits[0])
    case "y": try circuit.y(qubits[0])
    case "z": try circuit.z(qubits[0])
    case "s": try circuit.s(qubits[0])
    case "sdg": try circuit.sdg(qubits[0])
    case "t": try circuit.t(qubits[0])
    case "tdg": try circuit.tdg(qubits[0])
    case "sx": try circuit.sx(qubits[0])
    case "id": try circuit.id(qubits[0])
    case "reset": try circuit.reset(qubits[0])
    case "p": try circuit.p(angles[0], qubits[0])
    case "rx": try circuit.rx(angles[0], qubits[0])
    case "ry": try circuit.ry(angles[0], qubits[0])
    case "rz": try circuit.rz(angles[0], qubits[0])
    case "u": try circuit.u(angles[0], angles[1], angles[2], qubits[0])
    case "cx": try circuit.cx(qubits[0], qubits[1])
    case "cy": try circuit.cy(qubits[0], qubits[1])
    case "cz": try circuit.cz(qubits[0], qubits[1])
    case "ch": try circuit.ch(qubits[0], qubits[1])
    case "cp": try circuit.cp(angles[0], qubits[0], qubits[1])
    case "crx": try circuit.crx(angles[0], qubits[0], qubits[1])
    case "cry": try circuit.cry(angles[0], qubits[0], qubits[1])
    case "crz": try circuit.crz(angles[0], qubits[0], qubits[1])
    case "cu": try circuit.cu(angles[0], angles[1], angles[2], angles[3], qubits[0], qubits[1])
    case "swap": try circuit.swap(qubits[0], qubits[1])
    case "ccx": try circuit.ccx(qubits[0], qubits[1], qubits[2])
    case "cswap": try circuit.cswap(qubits[0], qubits[1], qubits[2])
    default: throw UnknownName(name: name)
    }
}

private func combine(_ circuit: QuantumCircuit, _ combination: JSON) throws -> QuantumCircuit {
    switch try combination.getText("method") {
    case "compose":
        let other = try QuantumCircuit(qasm: try combination.getText("qasm"))
        let clbits = combination.getIntegers("clbits")
        return try circuit.compose(other, qubits: combination.getIntegers("qubits"), clbits: clbits)
    case "inverse": return try circuit.inverse()
    case "control": return try circuit.control(try combination.getInteger("num_ctrl_qubits"))
    case "power": return try circuit.power(try combination.getInteger("exponent"))
    case let name: throw UnknownName(name: name)
    }
}

private func draw(_ circuit: QuantumCircuit, _ drawing: JSON) throws -> String {
    let fold = drawing["fold"]?.integer
    switch try drawing.getText("output") {
    case "text": return try circuit.draw(fold: fold)
    case "svg":
        let scale = drawing["scale"]?.number ?? 1
        let width = drawing["width"]?.number
        return try circuit.drawSVG(fold: fold, width: width, scale: scale, theme: try getTheme(drawing))
    case "latex": return try circuit.drawLaTeX(fold: fold)
    case let name: throw UnknownName(name: name)
    }
}

private func getTheme(_ options: JSON?) throws -> Theme {
    switch options?["theme"]?.text {
    case nil, "light": .light
    case "dark": .dark
    case let name?: throw UnknownName(name: name)
    }
}

private func getEntanglement(_ algorithm: JSON) throws -> Entanglement {
    switch algorithm["entanglement"]?.text {
    case nil, "reverse_linear": .reverseLinear
    case "linear": .linear
    case "circular": .circular
    case "full": .full
    case let name?: throw UnknownName(name: name)
    }
}

/// Makes the observable of a list of pairs, each a Pauli string and its number.
private func getObservable(_ terms: JSON?) throws -> SparsePauliOp {
    try SparsePauliOp((terms?.items ?? []).map { ($0.items[0].text!, $0.items[1].number!) })
}

private func getNoise(_ noise: JSON) -> NoiseModel {
    NoiseModel(
        bitFlip: noise["bit_flip"]?.number ?? 0,
        phaseFlip: noise["phase_flip"]?.number ?? 0,
        depolarizing: noise["depolarizing"]?.number ?? 0,
        depolarizingTwoQubit: noise["depolarizing_two_qubit"]?.number ?? 0,
        readout0As1: noise["readout_0_as_1"]?.number ?? 0,
        readout1As0: noise["readout_1_as_0"]?.number ?? 0,
        relaxation: noise["relaxation"].map { times in
            Relaxation(
                t1: times["t1"]?.number ?? 0,
                t2: times["t2"]?.number ?? 0,
                gateSeconds: times["gate_seconds"]?.number ?? 0
            )
        }
    )
}

private func getTarget(_ fit: JSON) throws -> Target {
    if let file = fit["device_config"]?.text {
        return try Target(deviceConfig: try String(contentsOfFile: Case.getPath(file), encoding: .utf8))
    }
    let couplingMap = (fit["coupling_map"]?.items ?? []).map { ($0.items[0].integer!, $0.items[1].integer!) }
    let basisGates = fit.getTexts("basis_gates")
    return try Target(
        numQubits: try fit.getInteger("num_qubits"), couplingMap: couplingMap, basisGates: basisGates)
}

extension [String: JSON] {
    fileprivate mutating func add(_ others: [String: JSON]) {
        merge(others) { _, new in new }
    }
}
