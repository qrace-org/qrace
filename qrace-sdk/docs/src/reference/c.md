# C ABI

`qrace-ffi` builds a shared and a static library, `libqrace_ffi`, with the header
`crates/interface/c/include/qrace.h`. Any language that can call C can use it, and the wrappers for other
languages are generated from it.

```sh
cargo build --release -p qrace-ffi   # target/release/libqrace_ffi.{a,so,dylib}
```

```c
#include <inttypes.h>
#include <stdio.h>
#include "qrace.h"

int main(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceSimulationOptions *options = NULL;
    QraceSimulationResult *result = NULL;
    QraceCounts *counts = NULL;
    char *drawing = NULL;
    size_t key_count = 0;
    size_t first = 0;
    size_t both[] = {0, 1};
    int exit_code = 1;

    /* A Bell pair: h on qubit 0, cx from qubit 0 to qubit 1, and each measured into its bit. */
    if (qrace_quantum_circuit_new(2, 2, &circuit) == QRACE_OK &&
        qrace_quantum_circuit_append(circuit, "h", NULL, 0, &first, 1) == QRACE_OK &&
        qrace_quantum_circuit_append(circuit, "cx", NULL, 0, both, 2) == QRACE_OK &&
        qrace_quantum_circuit_measure(circuit, 0, 0) == QRACE_OK &&
        qrace_quantum_circuit_measure(circuit, 1, 1) == QRACE_OK &&
        qrace_draw(circuit, NULL, &drawing) == QRACE_OK &&
        qrace_simulation_options_new(&options) == QRACE_OK &&
        qrace_simulation_options_set_shots(options, 1000) == QRACE_OK &&
        qrace_simulation_options_set_seed(options, 7) == QRACE_OK &&
        qrace_simulate(circuit, options, &result) == QRACE_OK &&
        qrace_simulation_result_get_counts(result, &counts) == QRACE_OK &&
        qrace_counts_get_count(counts, &key_count) == QRACE_OK) {
        printf("%s", drawing);
        for (size_t index = 0; index < key_count; index++) {
            QraceCount entry;
            qrace_counts_get(counts, index, &entry);
            printf("%s: %" PRIu64 "\n", entry.key, entry.count);
        }
        exit_code = 0;
    } else {
        fprintf(stderr, "%s\n", qrace_last_error_message());
    }

    /* What was not made is null, and freeing null does nothing. */
    qrace_counts_free(counts);
    qrace_simulation_result_free(result);
    qrace_simulation_options_free(options);
    qrace_free_string(drawing);
    qrace_quantum_circuit_free(circuit);
    return exit_code;
}
```

It is compiled against the header and linked with the library. `-rpath` tells the program where the shared
library is when it runs:

```sh
cc example.c -I crates/interface/c/include -L target/release -lqrace_ffi -Wl,-rpath,target/release -o example
./example
```

```text
     ┌───┐     ┌─┐
q_0: ┤ H ├──■──┤M├───
     └───┘┌─┴─┐└╥┘┌─┐
q_1: ─────┤ X ├─╫─┤M├
          └───┘ ║ └╥┘
c: 2/═══════════╩══╩═
                0  1
00: 506
11: 494
```

## Rules

The rules are [qrace-control's](https://github.com/qrace-org/qrace/tree/main/qrace-control), so that one generator of wrappers
reads both libraries.

- **Every function that can fail returns a `QraceStatus`.** `QRACE_OK` is 0. On anything else,
  `qrace_last_error_message()` is the reason: the kind of the failure, its line and column if it is in a program,
  and what is wrong. `qrace_last_error_line()` and `qrace_last_error_column()` are where in the text of a program
  the failure is, from 1, or 0 if it is at no place in one. The kind of a failure is the status its call
  returned.
- **The last error is the calling thread's.** Read it on the thread that made the failing call. The library
  owns the message, which is valid until that thread's next call that fails.
- **The result is the last argument**: a pointer to where it is written.
- **A circuit, options and results are handles**: pointers to values the library keeps. A function gives one
  through its last argument, and the `_free` of its type frees it.
- **Options have a function an option.** `qrace_simulation_options_new` gives the options a simulation has unless
  told otherwise, and `qrace_simulation_options_set_shots` changes one of them. A function that takes options
  takes null for the ones it has unless told otherwise. An option added later is one more function, so a
  program written before it goes on working.
- **Free what the library gives.** A handle is yours to free with the `_free` of its type, and a `char **`
  output with `qrace_free_string`. Both accept null.
- **A text is freed as it was given.** Do not shorten it by writing a zero byte into it before
  `qrace_free_string`: the library frees as many bytes as it gave.
- **On a failure, a handle or a `char **` output is set to null**, so there is nothing to free. Any other
  output is left as it was: a number, a struct such as a `QraceRegister`, and an array with its count.
- **An array comes with its count**: `qubits` with `qubit_count`, and `amplitudes` with `amplitude_count`. An
  array of none may be null. Two arrays that go together, as `names` and `values`, each have a count, and the
  counts must be equal.
- **A `const char **` output is text the library keeps**, as the name of a parameter is the circuit's: do not
  free it. It is valid until its handle is freed, and is left as it was on a failure.
- **A struct points into its handle.** The name of a `QraceRegister` is the circuit's, the key of a `QraceCount`
  the counts', the label of a `QracePauliTerm` the observable's, the amplitudes and the probabilities the
  state's, the values the gradient's, and the qubits of an instruction the instructions': each is valid until its
  handle is freed.
- **An enum is given as one of its values.** C takes any number for a `QraceTheme` or a `QraceEntanglement`, and
  the library does not check it: what another number does is undefined.
- **Null is an error, not a crash**, and so is text that is not UTF-8: both give `QRACE_INVALID_INPUT`. Text ends
  with a zero byte.
- **One thread at a time changes a handle.** Several threads may read one at the same time, while none changes or
  frees it. A function that takes a `const` pointer to it only reads. Different handles may be used from different
  threads.
- **Calls block.** A long simulation is the caller's to put on a thread.
- **No panic leaves the library.** A fault of its own is `QRACE_INTERNAL_ERROR`. A handle the call was changing
  may then be half changed: free it, and use it for nothing else.

## Functions

| Function | Does |
| --- | --- |
| `qrace_quantum_circuit_new(num_qubits, num_clbits, &circuit)` | A [circuit](./circuit.md) of qubits in a register `q` and bits in a register `c`. |
| `qrace_quantum_circuit_from_qasm(qasm, &circuit)` | The circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program is converted first. |
| `qrace_quantum_circuit_from_qasm_file(path, &circuit)` | The circuit of a program in a file, with the files it includes, read from beside it. A mistake in an included file is at the `include`, and its message names the file and the place in it. A program with a zero byte in it is refused. |
| `qrace_quantum_circuit_copy(circuit, &copy)` | A circuit of its own that is the same: a change to one is no change to the other. |
| `qrace_quantum_circuit_add_quantum_register`, `_add_classical_register` `(circuit, size, name)` | Adds qubits, or bits, under a name, numbered after the ones there are. |
| `qrace_quantum_circuit_append(circuit, name, params, param_count, qubits, qubit_count)` | Applies a gate by its name, `U`, a gate of `stdgates.inc` or one the program defines, with its angles in radians, on qubits in Qiskit's order. It is what the `h`, `cx` and `rz` of a wrapper call. |
| `qrace_quantum_circuit_append_expressions(circuit, name, params, param_count, qubits, qubit_count)` | A gate whose angles are the text of expressions with [parameters in it](circuit.md#parameters) |
| `qrace_quantum_circuit_measure(circuit, qubit, clbit)` | Measures a qubit into a bit. |
| `qrace_quantum_circuit_measure_all(circuit)` | Measures every qubit into a new register of bits, `meas`, after a barrier. |
| `qrace_quantum_circuit_reset(circuit, qubit)` | Puts a qubit back to 0. |
| `qrace_quantum_circuit_barrier(circuit, qubits, qubit_count)` | A barrier on qubits, or on all of them if there are none. |
| `qrace_quantum_circuit_delay(circuit, duration, qubits, qubit_count, unit)` | Makes qubits wait, or all of them if there are none. The unit is `ns`, `us`, `ms` or `s`. |
| `qrace_quantum_circuit_depth(circuit, &depth)`, `qrace_quantum_circuit_size(circuit, &size)` | How many steps the circuit takes if operations on different qubits are done at once, and how many gates, measurements, resets and delays it has. |
| `qrace_quantum_circuit_count_ops(circuit, &counts)` | How many of each operation the circuit has, by name, as a `QraceCounts` to free with `qrace_counts_free`. |
| `qrace_quantum_circuit_get_instructions(circuit, &instructions)`, `qrace_instructions_free(instructions)` | What the circuit [comes to](./evaluation.md#instructions), as a `QraceInstructions`: its loops are run and its definitions opened. |
| `qrace_instructions_get_count(instructions, &count)`, `qrace_instructions_get_name(instructions, index, &name)` | How many instructions there are, and what the one at an index is called: `cx`, `measure`, `delay`, or a [name](./evaluation.md#modifiers) that modifiers make, as `cx_o0`. |
| `qrace_instructions_get_params(instructions, index, &params, &param_count)` | Its angles in radians, or the seconds of a delay. |
| `qrace_instructions_get_qubits(instructions, index, &qubits, &qubit_count)`, `qrace_instructions_get_clbits(instructions, index, &clbits, &clbit_count)` | The qubits it is on, the controls first, and the bits it writes. |
| `qrace_instructions_get_condition_clbits(instructions, index, &clbits, &clbit_count)`, `qrace_instructions_get_condition_values(instructions, index, &values, &value_count)` | The bits an `if_else` is decided by, and the numbers they make that its first block is done for, the first bit the lowest. |
| `qrace_instructions_get_if_block(instructions, index, &block)`, `qrace_instructions_get_else_block(instructions, index, &block)` | The two blocks of an `if_else`, each a `QraceInstructions` of its own. |
| `qrace_quantum_circuit_num_qubits(circuit, &num_qubits)`, `qrace_quantum_circuit_num_clbits(circuit, &num_clbits)` | How many qubits, and bits, the circuit has. |
| `qrace_quantum_circuit_get_qreg_count(circuit, &count)`, `qrace_quantum_circuit_get_qreg(circuit, index, &qreg)` | The quantum registers, in the order of their qubits, as `QraceRegister`s: a `name`, a `size`, and `is_indexed`, which is false for one declared without a size, as `qubit q;`. |
| `qrace_quantum_circuit_get_creg_count(circuit, &count)`, `qrace_quantum_circuit_get_creg(circuit, index, &creg)` | The classical registers, in the order of their bits. |
| `qrace_quantum_circuit_get_parameter_count(circuit, &count)`, `qrace_quantum_circuit_get_parameter(circuit, index, &name)` | The [parameters](./circuit.md#parameters) of the circuit, the inputs of its program that have no value yet, by name, in the order they are declared. |
| `qrace_quantum_circuit_assign_parameters(circuit, names, name_count, values, value_count, &assigned)` | A new circuit with these parameters given values, `values[i]` for `names[i]`. The others stay parameters. |
| `qrace_quantum_circuit_compose(circuit, other, qubits, qubit_count, clbits, clbit_count, &composed)` | A new circuit with `other` [after](./circuit.md#circuits-of-circuits) `circuit`, on these of its qubits and bits, or on the first of them if there are none. |
| `qrace_quantum_circuit_inverse(circuit, &inverse)`, `qrace_quantum_circuit_control(circuit, num_ctrl_qubits, &controlled)`, `qrace_quantum_circuit_power(circuit, exponent, &power)` | A new circuit that undoes this one, does it where more qubits are 1, or does it a number of times. |
| `qrace_qft(num_qubits, &circuit)` | A [ready-made circuit](./algorithms.md), as those below: the Fourier transform. |
| `qrace_phase_estimation(num_evaluation_qubits, unitary, &circuit)` | How far the circuit `unitary` turns the phase of a state. |
| `qrace_grover_oracle(marked_states, marked_state_count, &circuit)` | What marks the values a search looks for, each written as a key of counts. |
| `qrace_grover_operator(oracle, state_preparation, &circuit)` | One step of Grover's search. `state_preparation` is the circuit the search starts with, or null for every value alike. |
| `qrace_optimal_num_iterations(num_solutions, num_qubits, &num_iterations)` | How many steps make a marked value most likely. |
| `qrace_real_amplitudes`, `qrace_efficient_su2` `(num_qubits, entanglement, reps, &circuit)` | An ansatz for VQE. How a layer ties the qubits is `QRACE_ENTANGLEMENT_REVERSE_LINEAR`, `_LINEAR`, `_CIRCULAR` or `_FULL`. |
| `qrace_qaoa_ansatz(cost_operator, reps, &circuit)` | The ansatz of QAOA, for an observable to make the least. |
| `qrace_adder`, `qrace_multiplier` `(num_state_qubits, &circuit)` | The sum and the product of two numbers. |
| `qrace_prepare_state(amplitudes, amplitude_count, &circuit)` | A given state, made of qubits at 0. Its amplitudes are `QraceComplex`es, as `qrace_statevector_get_amplitudes` gives them. |
| `qrace_quantum_circuit_to_qasm(circuit, &qasm)` | The circuit as the text of an OpenQASM 3 program. |
| `qrace_quantum_circuit_free(circuit)` | Frees a circuit. |
| `qrace_draw(circuit, options, &drawing)` | The circuit [drawn](./drawing.md) as text for a terminal. `options` may be null. |
| `qrace_draw_options_new(&options)`, `qrace_draw_options_free(options)` | The options of a drawing: lines of at most 80 characters. |
| `qrace_draw_options_set_fold(options, fold)` | The most characters a line has, or -1 for lines as long as the circuit, as in Qiskit. |
| `qrace_draw_svg(circuit, options, &svg)` | The circuit [drawn as SVG](./drawing.md) for a page: the text of one `<svg>` element. `options` may be null. |
| `qrace_svg_options_new(&options)`, `qrace_svg_options_free(options)` | The options of an SVG drawing: rows of at most 25 columns, in its own size, for a light page. |
| `qrace_svg_options_set_fold(options, fold)` | The most columns of the circuit a row has, or -1 for one row. |
| `qrace_svg_options_set_width(options, width)` | The most units a row is wide, above 0: a longer one goes on in a row below. |
| `qrace_svg_options_set_scale(options, scale)`, `qrace_svg_options_set_theme(options, theme)` | How many times its own size the drawing is shown at, above 0 and at most 1000, and `QRACE_THEME_LIGHT` or `QRACE_THEME_DARK`. |
| `qrace_draw_latex(circuit, options, &latex)` | The circuit [drawn as LaTeX](./drawing.md#as-latex) for a paper: the text of a file that compiles as it is. `options` may be null. |
| `qrace_latex_options_new(&options)`, `qrace_latex_options_free(options)` | The options of a LaTeX drawing: rows of at most 25 columns. |
| `qrace_latex_options_set_fold(options, fold)` | The most columns of the circuit a row has, or -1 for one row. |
| `qrace_draw_histogram_svg(counts, options, &svg)` | Counts drawn as SVG: a bar for each key, as high as its count. `options` may be null. |
| `qrace_histogram_options_new(&options)`, `qrace_histogram_options_free(options)` | The options of a histogram: its own size, for a light page. |
| `qrace_histogram_options_set_scale(options, scale)`, `qrace_histogram_options_set_theme(options, theme)` | As those of an SVG drawing. |
| `qrace_histogram_options_set_should_show_probabilities(options, should_show_probabilities)` | Whether a bar is as high as its probability, and not as its count. |
| `qrace_draw_histogram_of_runs_svg(runs, options, &svg)` | The counts of 1 to 4 runs in one chart, side by side. `options` may be null. |
| `qrace_histogram_runs_new(&runs)`, `qrace_histogram_runs_add(runs, name, counts)`, `qrace_histogram_runs_free(runs)` | The runs of one chart, each with its name. The counts are copied. |
| `qrace_simulate(circuit, options, &result)` | [Runs](./simulator.md) the circuit shot by shot, with the noise of the options if they have any. `options` may be null. |
| `qrace_simulation_options_new(&options)`, `qrace_simulation_options_free(options)` | The options of a simulation: 1024 shots, a seed of its own for each run, and at most 28 qubits. |
| `qrace_simulation_options_set_shots(options, shots)` | How many times the circuit is run. |
| `qrace_simulation_options_set_seed(options, seed)` | What the random numbers start from: the same seed gives the same counts. |
| `qrace_simulation_options_set_max_qubits(options, max_qubits)` | The most qubits a circuit may use. One with more is `QRACE_UNSUPPORTED`, unless it is a [Clifford circuit](./simulator.md#clifford-circuits-on-many-qubits). |
| `qrace_simulation_options_set_noise(options, noise)` | How noisy the qubits are. The options take a copy of the noise model. |
| `qrace_noise_model_new(&noise)`, `qrace_noise_model_free(noise)` | A [noise model](./simulator.md#noise), without noise until some is set. |
| `qrace_noise_model_set_bit_flip`, `_set_phase_flip`, `_set_depolarizing`, `_set_depolarizing_two_qubit`, `_set_depolarizing_pair`, `_set_readout_0_as_1`, `_set_readout_1_as_0` `(noise, chance)` | The chance of each error, from 0 to 1. It is checked when a circuit is simulated. |
| `qrace_noise_model_set_relaxation(noise, t1, t2, gate_seconds)` | How a qubit loses its state as time passes, in seconds. |
| `qrace_noise_model_add_local(noise, gate, qubits, qubit_count, local)` | Gives some gates or qubits [noise of their own](simulator.md#noise-of-some-gates-or-qubits), a copy of `local`. A null `gate` is every gate, and no qubits are every one |
| `qrace_simulation_result_get_counts(result, &counts)` | How many shots measured each value of the bits, as a `QraceCounts` to free with `qrace_counts_free`. |
| `qrace_simulation_result_get_shots(result, &shots)`, `qrace_simulation_result_get_seed(result, &seed)` | The shots of the run, and the seed it used: given again, it gives the same counts again. |
| `qrace_simulation_result_free(result)` | Frees a result. Its counts may outlive it. |
| `qrace_counts_get_count(counts, &count)`, `qrace_counts_get(counts, index, &entry)` | How many keys the counts have, and the one at an index, in the order of the keys as text, as a `QraceCount`: a `key`, written as Qiskit writes it, with the first bit last, and its `count`. |
| `qrace_counts_from_list(keys, key_count, values, value_count, &counts)` | Counts from elsewhere, as those a device measured, to draw or to ask an observable of: `values[i]` for `keys[i]`. |
| `qrace_counts_free(counts)` | Frees counts. |
| `qrace_get_statevector(circuit, &statevector)` | The state a circuit leaves, as a `QraceStatevector`. It is for one that neither measures nor resets a qubit it has used. |
| `qrace_statevector_from_label(label, &statevector)` | A state with a letter a qubit, as [`from_label`](./observables.md#from-a-label) has them. |
| `qrace_statevector_evolve(statevector, circuit, &evolved)` | The state that a circuit leaves of another, which stays as it is. |
| `qrace_statevector_sample_counts(statevector, shots, seed, &counts)` | The counts of measuring every qubit of that many copies of a state. `seed` may be null. |
| `qrace_statevector_measure(statevector, qubits, qubit_count, seed, &measured)` | What some qubits are measured as, or every one if there is none, as a `QraceMeasuredState`. |
| `qrace_measured_state_get_value(measured, &value)`, `qrace_measured_state_get_statevector(measured, &statevector)` | What the qubits were, as text to free with `qrace_free_string`, and the state after that. |
| `qrace_measured_state_free(measured)` | Frees what was measured. The state after it may outlive it. |
| `qrace_statevector_get_memory_size(statevector)` | How many bytes its amplitudes take, for a garbage collector that has to be told. |
| `qrace_statevector_get_amplitudes(statevector, &amplitudes, &amplitude_count)` | The amplitudes of the state, as `QraceComplex`es of a `re` and an `im`: the one at an index is that of the value whose number the index is, where bit `q` of the number is qubit `q`. |
| `qrace_statevector_get_probabilities(statevector, &probabilities, &probabilities_count)` | How likely each value of the qubits is to be measured, at the index its amplitude is at. |
| `qrace_statevector_get_amplitude(statevector, index, &amplitude)` | One amplitude of the state. |
| `qrace_statevector_num_qubits(statevector, &num_qubits)` | How many qubits the state is of. |
| `qrace_statevector_free(statevector)` | Frees a state. |
| `qrace_sparse_pauli_op_from_list(labels, label_count, coefficients, coefficient_count, &observable)` | An [observable](./observables.md): the sum of Pauli strings, `labels[i]` times `coefficients[i]`. |
| `qrace_sparse_pauli_op_num_qubits(observable, &num_qubits)` | How many qubits the observable is on. |
| `qrace_sparse_pauli_op_get_term_count(observable, &count)`, `qrace_sparse_pauli_op_get_term(observable, index, &term)` | Its Pauli strings, in the order they were given in, as `QracePauliTerm`s: a `label` and a `coefficient`. |
| `qrace_sparse_pauli_op_copy(observable, &copy)` | An observable of its own that is the same: a gradient or an expectation value may be worked out with one while the other is used or freed. |
| `qrace_sparse_pauli_op_free(observable)` | Frees an observable. |
| `qrace_statevector_expectation_value(statevector, observable, &value)` | What a state is expected to measure of an observable. |
| `qrace_get_expectation_value(circuit, observable, &value)` | What a circuit is expected to measure of an observable, with no state asked for: also for a [Clifford circuit](./observables.md#from-a-circuit) on up to 10,000 qubits. |
| `qrace_estimate_expectation_value(circuit, observable, options, &value)` | What it is expected to measure [on noisy qubits](./observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots of the options, or of 1024 if they are null. |
| `qrace_get_expectation_value_of_counts(counts, observable, &value)` | The mean of an observable of `I` and `Z` over the shots that were counted. |
| `qrace_get_gradient(circuit, names, name_count, values, value_count, observable, &gradient)` | How fast the expected value of an observable grows with each parameter, as a `QraceGradient`: its [gradient](./observables.md#gradients), where the parameter `names[i]` is `values[i]`. |
| `qrace_gradient_get_values(gradient, &values, &value_count)` | The numbers of the gradient, in the order of the circuit's parameters. |
| `qrace_gradient_free(gradient)` | Frees a gradient. |
| `qrace_target_new(num_qubits, couplings, coupling_count, basis_gates, basis_gate_count, &target)` | A [device](./transpiler.md#the-target) of qubits counted from 0, with `QraceCoupling`s of a `qubit1` and a `qubit2`, and gates by name. |
| `qrace_target_from_device_config(text, &target)` | The device a device configuration of qrace-control describes, from the text of its file. |
| `qrace_target_get_qubits(target, &qubits, &qubit_count)`, `qrace_target_get_coupling_count(target, &count)`, `qrace_target_get_coupling(target, index, &coupling)` | The numbers of its qubits, and its couplings. |
| `qrace_target_copy(target, &copy)` | A device of its own that is the same: a circuit may be fitted to one while the other is used or freed. |
| `qrace_target_free(target)` | Frees a target. |
| `qrace_transpile(circuit, target, options, &fitted)` | The circuit [fitted](./transpiler.md) to a device. `options` may be null. |
| `qrace_transpile_options_new(&options)`, `qrace_transpile_options_free(options)` | The options of a fitting: level 2, a layout that is chosen, and qubits reset at the start. |
| `qrace_transpile_options_set_optimization_level(options, level)`, `_set_initial_layout(options, qubits, qubit_count)`, `_set_should_reset_qubits(options, should_reset_qubits)` | As those [in Rust](./transpiler.md#options). |
| `qrace_fitted_circuit_get_circuit(fitted, &circuit)` | The circuit on the device's qubits, to free with `qrace_quantum_circuit_free`. |
| `qrace_fitted_circuit_get_initial_layout`, `_get_final_layout` `(fitted, &qubits, &qubit_count)` | The device's qubit that each qubit of the circuit starts on, and the one it is on at the end. |
| `qrace_fitted_circuit_free(fitted)` | Frees a fitted circuit. |
| `qrace_measured_bits_new(&measured)`, `qrace_measured_bits_free(measured)` | What a device measured, with no bit in it yet. |
| `qrace_measured_bits_set(measured, name, values, value_count)` | What a bit was measured as, by its name, `c[0]`: a 0 or a 1 for every shot. |
| `qrace_get_counts_of_shots(circuit, measured, &counts)` | The [counts](../running-on-hardware.md) of what a device measured, as a `QraceCounts`. `circuit` is the one that ran. |
| `qrace_provider_new(url, token, &provider)`, `qrace_provider_free(provider)` | The [cloud](./provider.md#the-cloud) at a URL, and a token from its page Tokens. Nothing is sent yet. |
| `qrace_provider_new_with_key(url, client, key_file, &provider)` | A [runner itself](./provider.md#straight-to-a-runner), with the file of a private key it knows the public one of. |
| `qrace_provider_get_for_user(provider, user, &user_provider)` | The same runner for one of the client's own users. |
| `qrace_provider_get_backends(provider, &backends)` | The [backends](./provider.md#backends) the server knows, as a `QraceBackends`. |
| `qrace_backends_get_count(backends, &count)`, `qrace_backends_get_backend(backends, index, &backend)`, `qrace_backends_free(backends)` | How many they are, and each of them. |
| `qrace_provider_get_backend(provider, name, &backend)` | The backend of a name. |
| `qrace_backend_get_info(backend, &info)` | What the server said of it, a `QraceBackendInfo`: its `name`, `version`, `description`, `num_qubits`, `is_online` and `is_simulator`. The texts are the backend's. |
| `qrace_backend_get_target(backend, &target)` | Its gates and couplings, to transpile a circuit to. |
| `qrace_circuits_new(&circuits)`, `qrace_circuits_add(circuits, circuit)`, `qrace_circuits_free(circuits)` | The circuits of one job. Each is copied. |
| `qrace_run_options_new(&options)`, `qrace_run_options_set_shots(options, shots)`, `_set_project_id(options, project_id)`, `qrace_run_options_free(options)` | How they are run: 1024 shots unless told otherwise, on the time of [the project](./provider.md#projects-and-their-time) of the token or of this one. |
| `qrace_run_options_set_meas_level(options, meas_level)`, `_set_meas_return(options, meas_return)` | [What is measured](./provider.md#shots-points-and-signals): `QRACE_MEAS_CLASSIFIED` unless told otherwise, `_KERNELED` or `_RAW`; and of each shot, `QRACE_MEAS_SINGLE`, or the mean, `QRACE_MEAS_AVERAGE`. |
| `qrace_backend_run(backend, circuits, options, &job)` | Sends them as a [job](./provider.md#jobs), without waiting for it. `options` may be null. |
| `qrace_backend_get_booking_rules(backend, &rules)` | [What a booking may be](./provider.md#bookings), a `QraceBookingRules` with lengths in seconds. |
| `qrace_backend_get_bookings(backend, &bookings)`, `qrace_backend_get_my_bookings(backend, &bookings)` | The bookings that have not ended, or those of the token's user, as a `QraceBookings`. |
| `qrace_bookings_get_count(bookings, &count)`, `qrace_bookings_get_booking(bookings, index, &booking)`, `qrace_bookings_free(bookings)` | How many they are, and each `QraceBooking`: its `id`, `user_id`, `starts_at` and `ends_at`. The texts are the bookings'. |
| `qrace_backend_create_booking(backend, starts_at, ends_at, &booking_id)` | Books the backend, and gives the booking's id. Times are seconds since 1970, in UTC. |
| `qrace_backend_change_booking(backend, booking_id, starts_at, ends_at)`, `qrace_backend_cancel_booking(backend, booking_id)` | Moves a booking that has not started, or cancels it. |
| `qrace_backend_free(backend)` | Frees a backend. |
| `qrace_provider_get_projects(provider, &projects)`, `qrace_projects_get_count(projects, &count)`, `qrace_projects_get_project(projects, index, &project)`, `qrace_projects_free(projects)` | The [projects](./provider.md#projects-and-their-time) of the token's user, each a `QraceProject`. The texts are the projects'. |
| `qrace_provider_create_time_request(provider, project_id, qpu_seconds, reason, &request_id)` | Asks for more time, and gives the request's id. |
| `qrace_provider_get_requests(provider, &requests)`, `qrace_requests_get_count(requests, &count)`, `qrace_requests_get_request(requests, index, &request)`, `qrace_requests_free(requests)` | What the token's user asked for, each a `QraceRequest`, whose `status` is `QRACE_REQUEST_PENDING`, `_GRANTED`, `_DECLINED` or `_WITHDRAWN`. The texts are the requests'. |
| `qrace_provider_get_job(provider, job_id, &job)` | A job that was sent before. |
| `qrace_job_get_id(job, &job_id)` | The id it is found by, a text of the job's. |
| `qrace_job_get_status(job, &job_status)` | How far it is: `QRACE_JOB_QUEUED`, `_RUNNING`, `_DONE`, `_CANCELLED` or `_FAILED`. |
| `qrace_job_wait(job, timeout, &job_status)` | The same, once it has ended or `timeout` seconds are over. |
| `qrace_job_get_result(job, &result)` | What it measured, as a `QraceJobResult`. It waits for the end of the job, however long that takes. |
| `qrace_job_get_data(job, &data)`, `qrace_job_save_data(job, path)`, `qrace_job_data_read(path, &data)` | [All that a job measured](./provider.md#the-data-of-a-job), a `QraceJobData`: asked of the server, saved as a `.npz` file, or read from one. |
| `qrace_job_data_get_info(data, &info)`, `qrace_job_data_free(data)` | How the job was measured, a `QraceJobDataInfo`. |
| `qrace_job_data_get_measurement(data, index, &measurement)`, `qrace_job_data_get_points(data, index, &points, &point_count)` | What a measurement was of, a `QraceMeasurement`, and its points, which are the data's. |
| `qrace_job_cancel(job)` | Asks the backend to cancel it. |
| `qrace_job_free(job)` | Frees a job, which goes on running. |
| `qrace_job_result_get_shots(result, &shots)`, `qrace_job_result_get_circuit_count(result, &count)` | How many times each circuit was run, and how many circuits there were. |
| `qrace_job_result_get_counts(result, index, &counts)` | What a circuit measured, as a `QraceCounts`. |
| `qrace_job_result_get_memory(result, index, &memory)` | The bits of each shot of a circuit, a line each, at `QRACE_MEAS_CLASSIFIED`. Free the text with `qrace_free_string`. |
| `qrace_job_result_get_meas_level(result, &meas_level)` | How far the backend worked out what it measured. |
| `qrace_job_result_get_measured_bit_count(result, index, &count)`, `qrace_job_result_get_points(result, index, measured_bit, &points, &point_count)` | The points of each measured bit, at the other levels. They are the result's. |
| `qrace_job_result_free(result)` | Frees the result of a job. |
| `qrace_get_version(&version)` | The version of the library that is loaded, as `2027.1.5`. |
| `qrace_format_qasm(qasm, &formatted)` | A program written the one way the library writes OpenQASM 3, with its comments. |
| `qrace_convert_qasm2(qasm, &converted)` | An OpenQASM 2 program [as OpenQASM 3](./circuit.md#openqasm-2), each statement on the line it was on. |
| `qrace_last_error_message()` | The message of the calling thread's last failure, or an empty text. Never null. |
| `qrace_last_error_line()`, `qrace_last_error_column()` | Where in a program that failure is, or 0. |
| `qrace_free_string(text)` | Frees a text the library gave through a `char **`. |

Rust's `probabilities_dict` has no function here: its key for an index of `probabilities` is the index in
binary, with `num_qubits` digits, and it leaves out the values of probability 0.

| Status | Value | Means |
| --- | --- | --- |
| `QRACE_OK` | 0 | The call did what it was asked. |
| `QRACE_CONNECTION_ERROR` | 1 | A server or a backend could not be reached. |
| `QRACE_TIMEOUT` | 2 | It did not answer in time. |
| `QRACE_BACKEND_ERROR` | 4 | It failed itself, or a job did. |
| `QRACE_UNSUPPORTED` | 5 | What is asked is not supported: a statement that is not simulated yet, or a circuit of more qubits than fit in memory. |
| `QRACE_INVALID_INPUT` | 6 | A value cannot be used: a program that is not OpenQASM 3, a qubit the circuit lacks, no shots, or a null pointer. |
| `QRACE_INTERNAL_ERROR` | 7 | A fault in qrace itself. |

The values are those of qrace-control's `QraceControlStatus`, whose 4 is a failure of an instrument.
