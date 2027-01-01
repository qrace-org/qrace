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

//! What the library allocates, its caller can free: once every text and handle is freed,
//! nothing is left.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ffi::{CString, c_char};
use std::ptr;

use qrace_ffi::*;

/// A program that includes a file beside it, and one that there is no file of.
const PROGRAM_WITH_INCLUDE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/qasm/pair.qasm");
const MISSING_PROGRAM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/qasm/none.qasm");

thread_local! {
    /// How many blocks of memory this thread has allocated and not freed. The library works
    /// on the thread that calls it, but for a large state, so what the test's thread holds is
    /// what the library holds.
    static LIVE_BLOCKS: Cell<isize> = const { Cell::new(0) };
}

/// The system's allocator, which also counts what each thread holds.
struct CountingAllocator;

/// Every allocation of this test binary, the library's among them, goes through the value
/// that `#[global_allocator]` marks.
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

// SAFETY: memory is allocated and freed by the system's allocator, as it is without this.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE_BLOCKS.set(LIVE_BLOCKS.get() + 1);
        // SAFETY: what the caller guarantees is what the system's allocator asks for.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        LIVE_BLOCKS.set(LIVE_BLOCKS.get() - 1);
        // SAFETY: as above.
        unsafe { System.dealloc(block, layout) }
    }
}

#[test]
fn nothing_is_left_once_every_text_and_handle_is_freed() {
    // The first use allocates what a thread keeps: its last error.
    use_the_library();
    let live_blocks_before = LIVE_BLOCKS.get();

    use_the_library();

    assert_eq!(LIVE_BLOCKS.get(), live_blocks_before);
}

/// Calls every function that allocates, some that fail among them, and frees what each gave.
fn use_the_library() {
    format_a_program();
    convert_a_program();
    use_a_circuit();
    read_a_circuit_from_a_file();
    assign_the_parameters_of_a_circuit();
    draw_a_circuit();
    draw_a_circuit_and_counts_as_svg();
    draw_a_circuit_as_latex();
    simulate_a_circuit();
    read_the_state_of_a_circuit();
    make_an_observable();
    work_out_a_gradient();
    combine_circuits();
    make_ready_made_circuits();
    fit_a_circuit();
    count_the_shots_of_a_device();
    read_the_instructions_of_a_circuit();
    read_the_version();
}

fn read_the_version() {
    let mut version: *mut c_char = ptr::null_mut();
    // SAFETY: `version` can be written to, and what it is given is freed once.
    unsafe {
        assert_eq!(qrace_get_version(&mut version), QraceStatus::QRACE_OK);
        qrace_free_string(version);
    }
}

fn format_a_program() {
    let mut formatted: *mut c_char = ptr::null_mut();
    // SAFETY: the text is zero-terminated, `formatted` can be written to, and what it is given
    // is freed once.
    unsafe {
        assert_eq!(
            qrace_format_qasm(c"qubit q; h q;".as_ptr(), &mut formatted),
            QraceStatus::QRACE_OK
        );
        qrace_free_string(formatted);
        assert_eq!(
            qrace_format_qasm(c"qubit q; h q".as_ptr(), &mut formatted),
            QraceStatus::QRACE_INVALID_INPUT
        );
    }
}

fn convert_a_program() {
    let mut converted: *mut c_char = ptr::null_mut();
    // SAFETY: each text is zero-terminated, `converted` can be written to, and what it is
    // given is freed once.
    unsafe {
        assert_eq!(
            qrace_convert_qasm2(c"OPENQASM 2.0; qreg q[1];".as_ptr(), &mut converted),
            QraceStatus::QRACE_OK
        );
        qrace_free_string(converted);
        assert_eq!(
            qrace_convert_qasm2(c"qubit q;".as_ptr(), &mut converted),
            QraceStatus::QRACE_INVALID_INPUT
        );
    }
}

fn use_a_circuit() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut read: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut copy: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut qasm: *mut c_char = ptr::null_mut();
    let mut ops: *mut QraceCounts = ptr::null_mut();
    let qubits = [0, 1];
    // SAFETY: each text is zero-terminated, each output can be written to, the array has the
    // length it is passed with, and each handle and text is freed once.
    unsafe {
        qrace_quantum_circuit_new(2, 2, &mut circuit);
        qrace_quantum_circuit_add_quantum_register(circuit, 2, c"ancilla".as_ptr());
        qrace_quantum_circuit_add_quantum_register(circuit, 2, c"ancilla".as_ptr());
        qrace_quantum_circuit_add_classical_register(circuit, 1, c"flag".as_ptr());
        qrace_quantum_circuit_append(circuit, c"cx".as_ptr(), ptr::null(), 0, qubits.as_ptr(), 2);
        qrace_quantum_circuit_barrier(circuit, qubits.as_ptr(), 2);
        qrace_quantum_circuit_reset(circuit, 0);
        qrace_quantum_circuit_measure(circuit, 0, 0);
        qrace_quantum_circuit_measure_all(circuit);
        qrace_quantum_circuit_delay(circuit, 1.0, qubits.as_ptr(), 2, c"ns".as_ptr());
        assert_eq!(
            qrace_quantum_circuit_count_ops(circuit, &mut ops),
            QraceStatus::QRACE_OK
        );
        qrace_counts_free(ops);
        qrace_quantum_circuit_copy(circuit, &mut copy);
        qrace_quantum_circuit_free(copy);
        assert_eq!(
            qrace_quantum_circuit_to_qasm(circuit, &mut qasm),
            QraceStatus::QRACE_OK
        );
        assert_eq!(
            qrace_quantum_circuit_from_qasm(qasm, &mut read),
            QraceStatus::QRACE_OK
        );
        qrace_free_string(qasm);
        qrace_quantum_circuit_free(read);
        qrace_quantum_circuit_free(circuit);
        assert_eq!(
            qrace_quantum_circuit_from_qasm(c"qubit".as_ptr(), &mut read),
            QraceStatus::QRACE_INVALID_INPUT
        );
    }
}

fn read_a_circuit_from_a_file() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let path = CString::new(PROGRAM_WITH_INCLUDE).unwrap();
    let missing_path = CString::new(MISSING_PROGRAM).unwrap();
    // SAFETY: each text is zero-terminated, `circuit` can be written to, and the handle is
    // freed once.
    unsafe {
        assert_eq!(
            qrace_quantum_circuit_from_qasm_file(path.as_ptr(), &mut circuit),
            QraceStatus::QRACE_OK
        );
        qrace_quantum_circuit_free(circuit);
        assert_eq!(
            qrace_quantum_circuit_from_qasm_file(missing_path.as_ptr(), &mut circuit),
            QraceStatus::QRACE_INVALID_INPUT
        );
    }
}

fn assign_the_parameters_of_a_circuit() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut assigned: *mut QraceQuantumCircuit = ptr::null_mut();
    let names = [c"theta".as_ptr()];
    let unknown_names = [c"phi".as_ptr()];
    let values = [0.5];
    // SAFETY: each text is zero-terminated, each array has the length it is passed with, each
    // output can be written to, and each handle is freed once.
    unsafe {
        qrace_quantum_circuit_from_qasm(c"input float theta; qubit q;".as_ptr(), &mut circuit);
        assert_eq!(
            qrace_quantum_circuit_assign_parameters(
                circuit,
                names.as_ptr(),
                1,
                values.as_ptr(),
                1,
                &mut assigned
            ),
            QraceStatus::QRACE_OK
        );
        qrace_quantum_circuit_free(assigned);
        assert_eq!(
            qrace_quantum_circuit_assign_parameters(
                circuit,
                unknown_names.as_ptr(),
                1,
                values.as_ptr(),
                1,
                &mut assigned
            ),
            QraceStatus::QRACE_INVALID_INPUT
        );
        qrace_quantum_circuit_free(circuit);
    }
}

fn draw_a_circuit() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut options: *mut QraceDrawOptions = ptr::null_mut();
    let mut drawing: *mut c_char = ptr::null_mut();
    // SAFETY: each output can be written to, and each handle and text is freed once.
    unsafe {
        qrace_quantum_circuit_new(2, 2, &mut circuit);
        qrace_draw_options_new(&mut options);
        qrace_draw_options_set_fold(options, 40);
        assert_eq!(
            qrace_draw(circuit, options, &mut drawing),
            QraceStatus::QRACE_OK
        );
        qrace_free_string(drawing);
        qrace_draw_options_free(options);
        qrace_quantum_circuit_free(circuit);
    }
}

fn draw_a_circuit_and_counts_as_svg() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut counts: *mut QraceCounts = ptr::null_mut();
    let mut svg_options: *mut QraceSvgOptions = ptr::null_mut();
    let mut histogram_options: *mut QraceHistogramOptions = ptr::null_mut();
    let mut runs: *mut QraceHistogramRuns = ptr::null_mut();
    let mut svg: *mut c_char = ptr::null_mut();
    // SAFETY: each output can be written to, and each handle and text is freed once.
    unsafe {
        qrace_quantum_circuit_new(2, 2, &mut circuit);
        qrace_quantum_circuit_measure_all(circuit);
        qrace_counts_from_list([c"0".as_ptr()].as_ptr(), 1, [5].as_ptr(), 1, &mut counts);
        qrace_svg_options_new(&mut svg_options);
        qrace_histogram_options_new(&mut histogram_options);
        assert_eq!(
            qrace_draw_svg(circuit, svg_options, &mut svg),
            QraceStatus::QRACE_OK
        );
        qrace_free_string(svg);
        assert_eq!(
            qrace_draw_histogram_svg(counts, histogram_options, &mut svg),
            QraceStatus::QRACE_OK
        );
        qrace_free_string(svg);
        qrace_histogram_runs_new(&mut runs);
        qrace_histogram_runs_add(runs, c"ideal".as_ptr(), counts);
        assert_eq!(
            qrace_draw_histogram_of_runs_svg(runs, histogram_options, &mut svg),
            QraceStatus::QRACE_OK
        );
        qrace_free_string(svg);
        qrace_histogram_runs_free(runs);
        qrace_histogram_options_free(histogram_options);
        qrace_svg_options_free(svg_options);
        qrace_counts_free(counts);
        qrace_quantum_circuit_free(circuit);
    }
}

fn draw_a_circuit_as_latex() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut options: *mut QraceLatexOptions = ptr::null_mut();
    let mut latex: *mut c_char = ptr::null_mut();
    // SAFETY: each output can be written to, and each handle and text is freed once.
    unsafe {
        qrace_quantum_circuit_new(2, 2, &mut circuit);
        qrace_quantum_circuit_measure_all(circuit);
        qrace_latex_options_new(&mut options);
        assert_eq!(
            qrace_draw_latex(circuit, options, &mut latex),
            QraceStatus::QRACE_OK
        );
        qrace_free_string(latex);
        qrace_latex_options_free(options);
        qrace_quantum_circuit_free(circuit);
    }
}

fn simulate_a_circuit() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut options: *mut QraceSimulationOptions = ptr::null_mut();
    let mut noise: *mut QraceNoiseModel = ptr::null_mut();
    let mut result: *mut QraceSimulationResult = ptr::null_mut();
    let mut counts: *mut QraceCounts = ptr::null_mut();
    let program = c"qubit[2] q; bit[2] c; h q[0]; t q[0]; cx q[0], q[1]; c = measure q;";
    // SAFETY: the text is zero-terminated, each output can be written to, and each handle is
    // freed once.
    unsafe {
        qrace_quantum_circuit_from_qasm(program.as_ptr(), &mut circuit);
        qrace_simulation_options_new(&mut options);
        qrace_simulation_options_set_shots(options, 100);
        qrace_simulation_options_set_seed(options, 1);
        qrace_simulation_options_set_max_qubits(options, 2);
        qrace_noise_model_new(&mut noise);
        qrace_noise_model_set_bit_flip(noise, 0.1);
        qrace_simulation_options_set_noise(options, noise);
        qrace_noise_model_free(noise);
        assert_eq!(
            qrace_simulate(circuit, options, &mut result),
            QraceStatus::QRACE_OK
        );
        assert_eq!(
            qrace_simulation_result_get_counts(result, &mut counts),
            QraceStatus::QRACE_OK
        );
        qrace_counts_free(counts);
        qrace_simulation_result_free(result);
        qrace_simulation_options_set_max_qubits(options, 1);
        assert_eq!(
            qrace_simulate(circuit, options, &mut result),
            QraceStatus::QRACE_UNSUPPORTED
        );
        qrace_simulation_options_free(options);
        qrace_quantum_circuit_free(circuit);
    }
}

fn read_the_state_of_a_circuit() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut statevector: *mut QraceStatevector = ptr::null_mut();
    let mut probabilities: *const f64 = ptr::null();
    let mut probabilities_count = 0;
    // SAFETY: each output can be written to, and each handle is freed once.
    unsafe {
        qrace_quantum_circuit_new(2, 0, &mut circuit);
        assert_eq!(
            qrace_get_statevector(circuit, &mut statevector),
            QraceStatus::QRACE_OK
        );
        assert_eq!(
            qrace_statevector_get_probabilities(
                statevector,
                &mut probabilities,
                &mut probabilities_count
            ),
            QraceStatus::QRACE_OK
        );
        qrace_statevector_free(statevector);
        qrace_quantum_circuit_free(circuit);
    }
}

fn make_an_observable() {
    let mut observable: *mut QraceSparsePauliOp = ptr::null_mut();
    let labels = [c"ZZ".as_ptr(), c"XI".as_ptr()];
    let labels_of_two_lengths = [c"ZZ".as_ptr(), c"X".as_ptr()];
    let coefficients = [1.0, 0.5];
    // SAFETY: each text is zero-terminated, each array has the length it is passed with,
    // `observable` can be written to, and the handle is freed once.
    unsafe {
        assert_eq!(
            qrace_sparse_pauli_op_from_list(
                labels.as_ptr(),
                2,
                coefficients.as_ptr(),
                2,
                &mut observable
            ),
            QraceStatus::QRACE_OK
        );
        qrace_sparse_pauli_op_free(observable);
        assert_eq!(
            qrace_sparse_pauli_op_from_list(
                labels_of_two_lengths.as_ptr(),
                2,
                coefficients.as_ptr(),
                2,
                &mut observable
            ),
            QraceStatus::QRACE_INVALID_INPUT
        );
    }
}

fn work_out_a_gradient() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut observable: *mut QraceSparsePauliOp = ptr::null_mut();
    let mut copy: *mut QraceSparsePauliOp = ptr::null_mut();
    let mut gradient: *mut QraceGradient = ptr::null_mut();
    let program = c"input float a; qubit q; rx(a) q;";
    let (names, values) = ([c"a".as_ptr()], [0.5]);
    // SAFETY: each text is zero-terminated, each array has the length it is passed with, each
    // output can be written to, and each handle is freed once.
    unsafe {
        qrace_quantum_circuit_from_qasm(program.as_ptr(), &mut circuit);
        qrace_sparse_pauli_op_from_list(
            [c"Z".as_ptr()].as_ptr(),
            1,
            [1.0].as_ptr(),
            1,
            &mut observable,
        );
        qrace_sparse_pauli_op_copy(observable, &mut copy);
        assert_eq!(
            qrace_get_gradient(
                circuit,
                names.as_ptr(),
                1,
                values.as_ptr(),
                1,
                copy,
                &mut gradient
            ),
            QraceStatus::QRACE_OK
        );
        qrace_gradient_free(gradient);
        assert_eq!(
            qrace_get_gradient(circuit, ptr::null(), 0, ptr::null(), 0, copy, &mut gradient),
            QraceStatus::QRACE_INVALID_INPUT
        );
        qrace_sparse_pauli_op_free(copy);
        qrace_sparse_pauli_op_free(observable);
        qrace_quantum_circuit_free(circuit);
    }
}

fn combine_circuits() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut made: *mut QraceQuantumCircuit = ptr::null_mut();
    let (none, program) = (ptr::null(), c"qubit[2] q; h q[0]; cx q[0], q[1];");
    // SAFETY: the text is zero-terminated, an array of none may be null, each output can be
    // written to, and each handle is freed once.
    unsafe {
        qrace_quantum_circuit_from_qasm(program.as_ptr(), &mut circuit);
        qrace_quantum_circuit_compose(circuit, circuit, none, 0, none, 0, &mut made);
        qrace_quantum_circuit_free(made);
        qrace_quantum_circuit_inverse(circuit, &mut made);
        qrace_quantum_circuit_free(made);
        qrace_quantum_circuit_control(circuit, 1, &mut made);
        qrace_quantum_circuit_free(made);
        assert_eq!(
            qrace_quantum_circuit_power(circuit, 2, &mut made),
            QraceStatus::QRACE_OK
        );
        qrace_quantum_circuit_free(made);
        qrace_quantum_circuit_free(circuit);
    }
}

fn make_ready_made_circuits() {
    let mut gate: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut made: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut cost: *mut QraceSparsePauliOp = ptr::null_mut();
    let entanglement = QraceEntanglement::QRACE_ENTANGLEMENT_LINEAR;
    let state = [
        QraceComplex { re: 0.6, im: 0.0 },
        QraceComplex { re: 0.0, im: 0.8 },
    ];
    // SAFETY: each text is zero-terminated, each array has the length it is passed with, each
    // output can be written to, and each handle is freed once.
    unsafe {
        qrace_quantum_circuit_from_qasm(c"qubit q; z q;".as_ptr(), &mut gate);
        qrace_sparse_pauli_op_from_list([c"Z".as_ptr()].as_ptr(), 1, [1.0].as_ptr(), 1, &mut cost);
        qrace_qft(2, &mut made);
        qrace_quantum_circuit_free(made);
        qrace_phase_estimation(2, gate, &mut made);
        qrace_quantum_circuit_free(made);
        qrace_grover_oracle([c"10".as_ptr()].as_ptr(), 1, &mut made);
        qrace_quantum_circuit_free(made);
        qrace_grover_operator(gate, ptr::null(), &mut made);
        qrace_quantum_circuit_free(made);
        qrace_real_amplitudes(2, entanglement, 1, &mut made);
        qrace_quantum_circuit_free(made);
        qrace_efficient_su2(2, entanglement, 1, &mut made);
        qrace_quantum_circuit_free(made);
        qrace_qaoa_ansatz(cost, 1, &mut made);
        qrace_quantum_circuit_free(made);
        qrace_adder(1, &mut made);
        qrace_quantum_circuit_free(made);
        qrace_multiplier(1, &mut made);
        qrace_quantum_circuit_free(made);
        assert_eq!(
            qrace_prepare_state(state.as_ptr(), 2, &mut made),
            QraceStatus::QRACE_OK
        );
        qrace_quantum_circuit_free(made);
        assert_eq!(
            qrace_prepare_state(state.as_ptr(), 1, &mut made),
            QraceStatus::QRACE_INVALID_INPUT
        );
        qrace_sparse_pauli_op_free(cost);
        qrace_quantum_circuit_free(gate);
    }
}

fn fit_a_circuit() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut target: *mut QraceTarget = ptr::null_mut();
    let mut options: *mut QraceTranspileOptions = ptr::null_mut();
    let mut copy: *mut QraceTarget = ptr::null_mut();
    let mut fitted: *mut QraceFittedCircuit = ptr::null_mut();
    let mut fitted_circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let coupling = QraceCoupling {
        qubit1: 0,
        qubit2: 1,
    };
    let gates = [c"U".as_ptr(), c"cx".as_ptr()];
    let layout = [1, 0];
    let program = c"qubit[2] q; h q[0]; cx q[0], q[1];";
    // SAFETY: each text is zero-terminated, each array has the length it is passed with, each
    // output can be written to, and each handle is freed once.
    unsafe {
        qrace_quantum_circuit_from_qasm(program.as_ptr(), &mut circuit);
        qrace_target_new(2, &coupling, 1, gates.as_ptr(), 2, &mut target);
        qrace_target_copy(target, &mut copy);
        qrace_target_free(copy);
        qrace_transpile_options_new(&mut options);
        qrace_transpile_options_set_initial_layout(options, layout.as_ptr(), 2);
        assert_eq!(
            qrace_transpile(circuit, target, options, &mut fitted),
            QraceStatus::QRACE_OK
        );
        assert_eq!(
            qrace_fitted_circuit_get_circuit(fitted, &mut fitted_circuit),
            QraceStatus::QRACE_OK
        );
        qrace_quantum_circuit_free(fitted_circuit);
        qrace_fitted_circuit_free(fitted);
        qrace_transpile_options_free(options);
        qrace_target_free(target);
        qrace_quantum_circuit_free(circuit);
    }
}

fn count_the_shots_of_a_device() {
    let mut circuit: *mut QraceQuantumCircuit = ptr::null_mut();
    let mut measured: *mut QraceMeasuredBits = ptr::null_mut();
    let mut counts: *mut QraceCounts = ptr::null_mut();
    let values = [0.0, 1.0];
    // SAFETY: each text is zero-terminated, `values` has the length it is passed with, each
    // output can be written to, and each handle is freed once.
    unsafe {
        qrace_quantum_circuit_from_qasm(c"bit c; c = measure $0;".as_ptr(), &mut circuit);
        qrace_measured_bits_new(&mut measured);
        qrace_measured_bits_set(measured, c"c".as_ptr(), values.as_ptr(), 2);
        assert_eq!(
            qrace_get_counts_of_shots(circuit, measured, &mut counts),
            QraceStatus::QRACE_OK
        );
        qrace_counts_free(counts);
        qrace_measured_bits_free(measured);
        qrace_quantum_circuit_free(circuit);
    }
}

fn read_the_instructions_of_a_circuit() {
    let program = c"qubit q; bit c; c = measure q; if (c) { U(1, 2, 3) q; }";
    let mut circuit = ptr::null_mut();
    let mut instructions = ptr::null_mut();
    let mut block = ptr::null_mut();
    // SAFETY: the text is zero-terminated, each pointer can be written to, and each handle is
    // freed once.
    unsafe {
        qrace_quantum_circuit_from_qasm(program.as_ptr(), &mut circuit);
        qrace_quantum_circuit_get_instructions(circuit, &mut instructions);
        assert_eq!(
            qrace_instructions_get_if_block(instructions, 1, &mut block),
            QraceStatus::QRACE_OK
        );
        qrace_instructions_free(block);
        qrace_instructions_free(instructions);
        qrace_quantum_circuit_free(circuit);
    }
}
