# C ABI

`alqontrol-ffi` builds a shared and a static library, `libalqontrol_ffi`, with the header
`crates/interface/c/include/alqontrol.h`. Any language that can call C can use it, and the wrappers for other
languages are generated from it.

```sh
cargo build --release -p alqontrol-ffi   # target/release/libalqontrol_ffi.{a,so,dylib}
```

```c
#include <inttypes.h>
#include <stdio.h>
#include "alqontrol.h"

int main(void) {
    AlqQuantumCircuit *circuit = NULL;
    AlqSimulationOptions *options = NULL;
    AlqSimulationResult *result = NULL;
    AlqCounts *counts = NULL;
    char *drawing = NULL;
    size_t key_count = 0;
    size_t first = 0;
    size_t both[] = {0, 1};
    int exit_code = 1;

    /* A Bell pair: h on qubit 0, cx from qubit 0 to qubit 1, and each measured into its bit. */
    if (alq_quantum_circuit_new(2, 2, &circuit) == ALQ_OK &&
        alq_quantum_circuit_append(circuit, "h", NULL, 0, &first, 1) == ALQ_OK &&
        alq_quantum_circuit_append(circuit, "cx", NULL, 0, both, 2) == ALQ_OK &&
        alq_quantum_circuit_measure(circuit, 0, 0) == ALQ_OK &&
        alq_quantum_circuit_measure(circuit, 1, 1) == ALQ_OK &&
        alq_draw(circuit, NULL, &drawing) == ALQ_OK &&
        alq_simulation_options_new(&options) == ALQ_OK &&
        alq_simulation_options_set_shots(options, 1000) == ALQ_OK &&
        alq_simulation_options_set_seed(options, 7) == ALQ_OK &&
        alq_simulate(circuit, options, &result) == ALQ_OK &&
        alq_simulation_result_get_counts(result, &counts) == ALQ_OK &&
        alq_counts_get_count(counts, &key_count) == ALQ_OK) {
        printf("%s", drawing);
        for (size_t index = 0; index < key_count; index++) {
            AlqCount entry;
            alq_counts_get(counts, index, &entry);
            printf("%s: %" PRIu64 "\n", entry.key, entry.count);
        }
        exit_code = 0;
    } else {
        fprintf(stderr, "%s\n", alq_last_error_message());
    }

    /* What was not made is null, and freeing null does nothing. */
    alq_counts_free(counts);
    alq_simulation_result_free(result);
    alq_simulation_options_free(options);
    alq_free_string(drawing);
    alq_quantum_circuit_free(circuit);
    return exit_code;
}
```

It is compiled against the header and linked with the library. `-rpath` tells the program where the shared
library is when it runs:

```sh
cc example.c -I crates/interface/c/include -L target/release -lalqontrol_ffi -Wl,-rpath,target/release -o example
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

The rules are [rfqontrol's](https://github.com/chalmersnextlabs/rfqontrol), so that one generator of wrappers
reads both libraries.

- **Every function that can fail returns an `AlqStatus`.** `ALQ_OK` is 0. On anything else,
  `alq_last_error_message()` is the reason: the kind of the failure, its line and column if it is in a program,
  and what is wrong. `alq_last_error_line()` and `alq_last_error_column()` are where in the text of a program
  the failure is, from 1, or 0 if it is at no place in one. The kind of a failure is the status its call
  returned.
- **The last error is the calling thread's.** Read it on the thread that made the failing call. The library
  owns the message, which is valid until that thread's next call that fails.
- **The result is the last argument**: a pointer to where it is written.
- **A circuit, options and results are handles**: pointers to values the library keeps. A function gives one
  through its last argument, and the `_free` of its type frees it.
- **Options have a function an option.** `alq_simulation_options_new` gives the options a simulation has unless
  told otherwise, and `alq_simulation_options_set_shots` changes one of them. A function that takes options
  takes null for the ones it has unless told otherwise. An option added later is one more function, so a
  program written before it goes on working.
- **Free what the library gives.** A handle is yours to free with the `_free` of its type, and a `char **`
  output with `alq_free_string`. Both accept null.
- **A text is freed as it was given.** Do not shorten it by writing a zero byte into it before
  `alq_free_string`: the library frees as many bytes as it gave.
- **On a failure, a handle or a `char **` output is set to null**, so there is nothing to free. Any other
  output is left as it was: a number, a struct such as an `AlqRegister`, and an array with its count.
- **An array comes with its count**: `qubits` with `qubit_count`, and `amplitudes` with `amplitude_count`. An
  array of none may be null. Two arrays that go together, as `names` and `values`, each have a count, and the
  counts must be equal.
- **A `const char **` output is text the library keeps**, as the name of a parameter is the circuit's: do not
  free it. It is valid until its handle is freed, and is left as it was on a failure.
- **A struct points into its handle.** The name of an `AlqRegister` is the circuit's, the key of an `AlqCount`
  the counts', the label of an `AlqPauliTerm` the observable's, the amplitudes and the probabilities the
  state's, the values the gradient's, and the qubits of an instruction the instructions': each is valid until its
  handle is freed.
- **An enum is given as one of its values.** C takes any number for an `AlqTheme` or an `AlqEntanglement`, and
  the library does not check it: what another number does is undefined.
- **Null is an error, not a crash**, and so is text that is not UTF-8: both give `ALQ_INVALID_INPUT`. Text ends
  with a zero byte.
- **One thread at a time changes a handle.** Several threads may read one at the same time, while none changes or
  frees it. A function that takes a `const` pointer to it only reads. Different handles may be used from different
  threads.
- **Calls block.** A long simulation is the caller's to put on a thread.
- **No panic leaves the library.** A fault of its own is `ALQ_INTERNAL_ERROR`. A handle the call was changing
  may then be half changed: free it, and use it for nothing else.

## Functions

| Function | Does |
| --- | --- |
| `alq_quantum_circuit_new(num_qubits, num_clbits, &circuit)` | A [circuit](./circuit.md) of qubits in a register `q` and bits in a register `c`. |
| `alq_quantum_circuit_from_qasm(qasm, &circuit)` | The circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program is converted first. |
| `alq_quantum_circuit_from_qasm_file(path, &circuit)` | The circuit of a program in a file, with the files it includes, read from beside it. A mistake in an included file is at the `include`, and its message names the file and the place in it. A program with a zero byte in it is refused. |
| `alq_quantum_circuit_copy(circuit, &copy)` | A circuit of its own that is the same: a change to one is no change to the other. |
| `alq_quantum_circuit_add_quantum_register`, `_add_classical_register` `(circuit, size, name)` | Adds qubits, or bits, under a name, numbered after the ones there are. |
| `alq_quantum_circuit_append(circuit, name, params, param_count, qubits, qubit_count)` | Applies a gate by its name, `U`, a gate of `stdgates.inc` or one the program defines, with its angles in radians, on qubits in Qiskit's order. It is what the `h`, `cx` and `rz` of a wrapper call. |
| `alq_quantum_circuit_append_expressions(circuit, name, params, param_count, qubits, qubit_count)` | A gate whose angles are the text of expressions with [parameters in it](circuit.md#parameters) |
| `alq_quantum_circuit_measure(circuit, qubit, clbit)` | Measures a qubit into a bit. |
| `alq_quantum_circuit_measure_all(circuit)` | Measures every qubit into a new register of bits, `meas`, after a barrier. |
| `alq_quantum_circuit_reset(circuit, qubit)` | Puts a qubit back to 0. |
| `alq_quantum_circuit_barrier(circuit, qubits, qubit_count)` | A barrier on qubits, or on all of them if there are none. |
| `alq_quantum_circuit_delay(circuit, duration, qubits, qubit_count, unit)` | Makes qubits wait, or all of them if there are none. The unit is `ns`, `us`, `ms` or `s`. |
| `alq_quantum_circuit_depth(circuit, &depth)`, `alq_quantum_circuit_size(circuit, &size)` | How many steps the circuit takes if operations on different qubits are done at once, and how many gates, measurements, resets and delays it has. |
| `alq_quantum_circuit_count_ops(circuit, &counts)` | How many of each operation the circuit has, by name, as an `AlqCounts` to free with `alq_counts_free`. |
| `alq_quantum_circuit_get_instructions(circuit, &instructions)`, `alq_instructions_free(instructions)` | What the circuit [comes to](./evaluation.md#instructions), as an `AlqInstructions`: its loops are run and its definitions opened. |
| `alq_instructions_get_count(instructions, &count)`, `alq_instructions_get_name(instructions, index, &name)` | How many instructions there are, and what the one at an index is called: `cx`, `measure`, `delay`, or a [name](./evaluation.md#modifiers) that modifiers make, as `cx_o0`. |
| `alq_instructions_get_params(instructions, index, &params, &param_count)` | Its angles in radians, or the seconds of a delay. |
| `alq_instructions_get_qubits(instructions, index, &qubits, &qubit_count)`, `alq_instructions_get_clbits(instructions, index, &clbits, &clbit_count)` | The qubits it is on, the controls first, and the bits it writes. |
| `alq_instructions_get_condition_clbits(instructions, index, &clbits, &clbit_count)`, `alq_instructions_get_condition_values(instructions, index, &values, &value_count)` | The bits an `if_else` is decided by, and the numbers they make that its first block is done for, the first bit the lowest. |
| `alq_instructions_get_if_block(instructions, index, &block)`, `alq_instructions_get_else_block(instructions, index, &block)` | The two blocks of an `if_else`, each an `AlqInstructions` of its own. |
| `alq_quantum_circuit_num_qubits(circuit, &num_qubits)`, `alq_quantum_circuit_num_clbits(circuit, &num_clbits)` | How many qubits, and bits, the circuit has. |
| `alq_quantum_circuit_get_qreg_count(circuit, &count)`, `alq_quantum_circuit_get_qreg(circuit, index, &qreg)` | The quantum registers, in the order of their qubits, as `AlqRegister`s: a `name`, a `size`, and `is_indexed`, which is false for one declared without a size, as `qubit q;`. |
| `alq_quantum_circuit_get_creg_count(circuit, &count)`, `alq_quantum_circuit_get_creg(circuit, index, &creg)` | The classical registers, in the order of their bits. |
| `alq_quantum_circuit_get_parameter_count(circuit, &count)`, `alq_quantum_circuit_get_parameter(circuit, index, &name)` | The [parameters](./circuit.md#parameters) of the circuit, the inputs of its program that have no value yet, by name, in the order they are declared. |
| `alq_quantum_circuit_assign_parameters(circuit, names, name_count, values, value_count, &assigned)` | A new circuit with these parameters given values, `values[i]` for `names[i]`. The others stay parameters. |
| `alq_quantum_circuit_compose(circuit, other, qubits, qubit_count, clbits, clbit_count, &composed)` | A new circuit with `other` [after](./circuit.md#circuits-of-circuits) `circuit`, on these of its qubits and bits, or on the first of them if there are none. |
| `alq_quantum_circuit_inverse(circuit, &inverse)`, `alq_quantum_circuit_control(circuit, num_ctrl_qubits, &controlled)`, `alq_quantum_circuit_power(circuit, exponent, &power)` | A new circuit that undoes this one, does it where more qubits are 1, or does it a number of times. |
| `alq_qft(num_qubits, &circuit)` | A [ready-made circuit](./algorithms.md), as those below: the Fourier transform. |
| `alq_phase_estimation(num_evaluation_qubits, unitary, &circuit)` | How far the circuit `unitary` turns the phase of a state. |
| `alq_grover_oracle(marked_states, marked_state_count, &circuit)` | What marks the values a search looks for, each written as a key of counts. |
| `alq_grover_operator(oracle, state_preparation, &circuit)` | One step of Grover's search. `state_preparation` is the circuit the search starts with, or null for every value alike. |
| `alq_optimal_num_iterations(num_solutions, num_qubits, &num_iterations)` | How many steps make a marked value most likely. |
| `alq_real_amplitudes`, `alq_efficient_su2` `(num_qubits, entanglement, reps, &circuit)` | An ansatz for VQE. How a layer ties the qubits is `ALQ_ENTANGLEMENT_REVERSE_LINEAR`, `_LINEAR`, `_CIRCULAR` or `_FULL`. |
| `alq_qaoa_ansatz(cost_operator, reps, &circuit)` | The ansatz of QAOA, for an observable to make the least. |
| `alq_adder`, `alq_multiplier` `(num_state_qubits, &circuit)` | The sum and the product of two numbers. |
| `alq_prepare_state(amplitudes, amplitude_count, &circuit)` | A given state, made of qubits at 0. Its amplitudes are `AlqComplex`es, as `alq_statevector_get_amplitudes` gives them. |
| `alq_quantum_circuit_to_qasm(circuit, &qasm)` | The circuit as the text of an OpenQASM 3 program. |
| `alq_quantum_circuit_free(circuit)` | Frees a circuit. |
| `alq_draw(circuit, options, &drawing)` | The circuit [drawn](./drawing.md) as text for a terminal. `options` may be null. |
| `alq_draw_options_new(&options)`, `alq_draw_options_free(options)` | The options of a drawing: lines of at most 80 characters. |
| `alq_draw_options_set_fold(options, fold)` | The most characters a line has, or -1 for lines as long as the circuit, as in Qiskit. |
| `alq_draw_svg(circuit, options, &svg)` | The circuit [drawn as SVG](./drawing.md) for a page: the text of one `<svg>` element. `options` may be null. |
| `alq_svg_options_new(&options)`, `alq_svg_options_free(options)` | The options of an SVG drawing: rows of at most 25 columns, in its own size, for a light page. |
| `alq_svg_options_set_fold(options, fold)` | The most columns of the circuit a row has, or -1 for one row. |
| `alq_svg_options_set_scale(options, scale)`, `alq_svg_options_set_theme(options, theme)` | How many times its own size the drawing is shown at, above 0 and at most 1000, and `ALQ_THEME_LIGHT` or `ALQ_THEME_DARK`. |
| `alq_draw_latex(circuit, options, &latex)` | The circuit [drawn as LaTeX](./drawing.md#as-latex) for a paper: the text of a file that compiles as it is. `options` may be null. |
| `alq_latex_options_new(&options)`, `alq_latex_options_free(options)` | The options of a LaTeX drawing: rows of at most 25 columns. |
| `alq_latex_options_set_fold(options, fold)` | The most columns of the circuit a row has, or -1 for one row. |
| `alq_draw_histogram_svg(counts, options, &svg)` | Counts drawn as SVG: a bar for each key, as high as its count. `options` may be null. |
| `alq_histogram_options_new(&options)`, `alq_histogram_options_free(options)` | The options of a histogram: its own size, for a light page. |
| `alq_histogram_options_set_scale(options, scale)`, `alq_histogram_options_set_theme(options, theme)` | As those of an SVG drawing. |
| `alq_simulate(circuit, options, &result)` | [Runs](./simulator.md) the circuit shot by shot, with the noise of the options if they have any. `options` may be null. |
| `alq_simulation_options_new(&options)`, `alq_simulation_options_free(options)` | The options of a simulation: 1024 shots, a seed of its own for each run, and at most 28 qubits. |
| `alq_simulation_options_set_shots(options, shots)` | How many times the circuit is run. |
| `alq_simulation_options_set_seed(options, seed)` | What the random numbers start from: the same seed gives the same counts. |
| `alq_simulation_options_set_max_qubits(options, max_qubits)` | The most qubits a circuit may use. One with more is `ALQ_UNSUPPORTED`, unless it is a [Clifford circuit](./simulator.md#clifford-circuits-on-many-qubits). |
| `alq_simulation_options_set_noise(options, noise)` | How noisy the qubits are. The options take a copy of the noise model. |
| `alq_noise_model_new(&noise)`, `alq_noise_model_free(noise)` | A [noise model](./simulator.md#noise), without noise until some is set. |
| `alq_noise_model_set_bit_flip`, `_set_phase_flip`, `_set_depolarizing`, `_set_depolarizing_two_qubit`, `_set_depolarizing_pair`, `_set_readout_0_as_1`, `_set_readout_1_as_0` `(noise, chance)` | The chance of each error, from 0 to 1. It is checked when a circuit is simulated. |
| `alq_noise_model_set_relaxation(noise, t1, t2, gate_seconds)` | How a qubit loses its state as time passes, in seconds. |
| `alq_noise_model_add_local(noise, gate, qubits, qubit_count, local)` | Gives some gates or qubits [noise of their own](simulator.md#noise-of-some-gates-or-qubits), a copy of `local`. A null `gate` is every gate, and no qubits are every one |
| `alq_simulation_result_get_counts(result, &counts)` | How many shots measured each value of the bits, as an `AlqCounts` to free with `alq_counts_free`. |
| `alq_simulation_result_get_shots(result, &shots)`, `alq_simulation_result_get_seed(result, &seed)` | The shots of the run, and the seed it used: given again, it gives the same counts again. |
| `alq_simulation_result_free(result)` | Frees a result. Its counts may outlive it. |
| `alq_counts_get_count(counts, &count)`, `alq_counts_get(counts, index, &entry)` | How many keys the counts have, and the one at an index, in the order of the keys as text, as an `AlqCount`: a `key`, written as Qiskit writes it, with the first bit last, and its `count`. |
| `alq_counts_from_list(keys, key_count, values, value_count, &counts)` | Counts from elsewhere, as those a device measured, to draw or to ask an observable of: `values[i]` for `keys[i]`. |
| `alq_counts_free(counts)` | Frees counts. |
| `alq_get_statevector(circuit, &statevector)` | The state a circuit leaves, as an `AlqStatevector`. It is for one that neither measures nor resets a qubit it has used. |
| `alq_statevector_from_label(label, &statevector)` | A state with a letter a qubit, as [`from_label`](./observables.md#from-a-label) has them. |
| `alq_statevector_evolve(statevector, circuit, &evolved)` | The state that a circuit leaves of another, which stays as it is. |
| `alq_statevector_sample_counts(statevector, shots, seed, &counts)` | The counts of measuring every qubit of that many copies of a state. `seed` may be null. |
| `alq_statevector_measure(statevector, qubits, qubit_count, seed, &measured)` | What some qubits are measured as, or every one if there is none, as an `AlqMeasuredState`. |
| `alq_measured_state_get_value(measured, &value)`, `alq_measured_state_get_statevector(measured, &statevector)` | What the qubits were, as text to free with `alq_free_string`, and the state after that. |
| `alq_measured_state_free(measured)` | Frees what was measured. The state after it may outlive it. |
| `alq_statevector_get_memory_size(statevector)` | How many bytes its amplitudes take, for a garbage collector that has to be told. |
| `alq_statevector_get_amplitudes(statevector, &amplitudes, &amplitude_count)` | The amplitudes of the state, as `AlqComplex`es of a `re` and an `im`: the one at an index is that of the value whose number the index is, where bit `q` of the number is qubit `q`. |
| `alq_statevector_get_probabilities(statevector, &probabilities, &probabilities_count)` | How likely each value of the qubits is to be measured, at the index its amplitude is at. |
| `alq_statevector_get_amplitude(statevector, index, &amplitude)` | One amplitude of the state. |
| `alq_statevector_num_qubits(statevector, &num_qubits)` | How many qubits the state is of. |
| `alq_statevector_free(statevector)` | Frees a state. |
| `alq_sparse_pauli_op_from_list(labels, label_count, coefficients, coefficient_count, &observable)` | An [observable](./observables.md): the sum of Pauli strings, `labels[i]` times `coefficients[i]`. |
| `alq_sparse_pauli_op_num_qubits(observable, &num_qubits)` | How many qubits the observable is on. |
| `alq_sparse_pauli_op_get_term_count(observable, &count)`, `alq_sparse_pauli_op_get_term(observable, index, &term)` | Its Pauli strings, in the order they were given in, as `AlqPauliTerm`s: a `label` and a `coefficient`. |
| `alq_sparse_pauli_op_copy(observable, &copy)` | An observable of its own that is the same: a gradient or an expectation value may be worked out with one while the other is used or freed. |
| `alq_sparse_pauli_op_free(observable)` | Frees an observable. |
| `alq_statevector_expectation_value(statevector, observable, &value)` | What a state is expected to measure of an observable. |
| `alq_get_expectation_value(circuit, observable, &value)` | What a circuit is expected to measure of an observable, with no state asked for: also for a [Clifford circuit](./observables.md#from-a-circuit) on up to 10,000 qubits. |
| `alq_estimate_expectation_value(circuit, observable, options, &value)` | What it is expected to measure [on noisy qubits](./observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots of the options, or of 1024 if they are null. |
| `alq_get_expectation_value_of_counts(counts, observable, &value)` | The mean of an observable of `I` and `Z` over the shots that were counted. |
| `alq_get_gradient(circuit, names, name_count, values, value_count, observable, &gradient)` | How fast the expected value of an observable grows with each parameter, as an `AlqGradient`: its [gradient](./observables.md#gradients), where the parameter `names[i]` is `values[i]`. |
| `alq_gradient_get_values(gradient, &values, &value_count)` | The numbers of the gradient, in the order of the circuit's parameters. |
| `alq_gradient_free(gradient)` | Frees a gradient. |
| `alq_target_new(num_qubits, couplings, coupling_count, basis_gates, basis_gate_count, &target)` | A [device](./transpiler.md#the-target) of qubits counted from 0, with `AlqCoupling`s of a `qubit1` and a `qubit2`, and gates by name. |
| `alq_target_from_device_config(text, &target)` | The device a device configuration of rfqontrol describes, from the text of its file. |
| `alq_target_get_qubits(target, &qubits, &qubit_count)`, `alq_target_get_coupling_count(target, &count)`, `alq_target_get_coupling(target, index, &coupling)` | The numbers of its qubits, and its couplings. |
| `alq_target_copy(target, &copy)` | A device of its own that is the same: a circuit may be fitted to one while the other is used or freed. |
| `alq_target_free(target)` | Frees a target. |
| `alq_transpile(circuit, target, options, &fitted)` | The circuit [fitted](./transpiler.md) to a device. `options` may be null. |
| `alq_transpile_options_new(&options)`, `alq_transpile_options_free(options)` | The options of a fitting: level 2, a layout that is chosen, and qubits reset at the start. |
| `alq_transpile_options_set_optimization_level(options, level)`, `_set_initial_layout(options, qubits, qubit_count)`, `_set_should_reset_qubits(options, should_reset_qubits)` | As those [in Rust](./transpiler.md#options). |
| `alq_fitted_circuit_get_circuit(fitted, &circuit)` | The circuit on the device's qubits, to free with `alq_quantum_circuit_free`. |
| `alq_fitted_circuit_get_initial_layout`, `_get_final_layout` `(fitted, &qubits, &qubit_count)` | The device's qubit that each qubit of the circuit starts on, and the one it is on at the end. |
| `alq_fitted_circuit_free(fitted)` | Frees a fitted circuit. |
| `alq_measured_bits_new(&measured)`, `alq_measured_bits_free(measured)` | What a device measured, with no bit in it yet. |
| `alq_measured_bits_set(measured, name, values, value_count)` | What a bit was measured as, by its name, `c[0]`: a 0 or a 1 for every shot. |
| `alq_get_counts_of_shots(circuit, measured, &counts)` | The [counts](../running-on-hardware.md) of what a device measured, as an `AlqCounts`. `circuit` is the one that ran. |
| `alq_provider_new(url, token, &provider)`, `alq_provider_free(provider)` | The [server](./provider.md#the-server) at a URL. `token` may be null. Nothing is sent yet. |
| `alq_provider_new_with_key(url, client, key_file, &provider)` | A [backend itself](./provider.md#straight-to-a-backend), with the file of a private key it knows the public one of. |
| `alq_provider_get_for_user(provider, user, &user_provider)` | The same backend for one of the client's own users. |
| `alq_provider_get_backends(provider, &backends)` | The [backends](./provider.md#backends) the server knows, as an `AlqBackends`. |
| `alq_backends_get_count(backends, &count)`, `alq_backends_get_backend(backends, index, &backend)`, `alq_backends_free(backends)` | How many they are, and each of them. |
| `alq_provider_get_backend(provider, name, &backend)` | The backend of a name. |
| `alq_backend_get_info(backend, &info)` | What the server said of it, an `AlqBackendInfo`: its `name`, `version`, `description`, `num_qubits`, `is_online` and `is_simulator`. The texts are the backend's. |
| `alq_backend_get_target(backend, &target)` | Its gates and couplings, to transpile a circuit to. |
| `alq_circuits_new(&circuits)`, `alq_circuits_add(circuits, circuit)`, `alq_circuits_free(circuits)` | The circuits of one job. Each is copied. |
| `alq_run_options_new(&options)`, `alq_run_options_set_shots(options, shots)`, `alq_run_options_free(options)` | How they are run: 1024 shots unless told otherwise. |
| `alq_backend_run(backend, circuits, options, &job)` | Sends them as a [job](./provider.md#jobs), without waiting for it. `options` may be null. |
| `alq_backend_free(backend)` | Frees a backend. |
| `alq_provider_get_job(provider, job_id, &job)` | A job that was sent before. |
| `alq_job_get_id(job, &job_id)` | The id it is found by, a text of the job's. |
| `alq_job_get_status(job, &job_status)` | How far it is: `ALQ_JOB_QUEUED`, `_RUNNING`, `_DONE`, `_CANCELLED` or `_FAILED`. |
| `alq_job_wait(job, timeout, &job_status)` | The same, once it has ended or `timeout` seconds are over. |
| `alq_job_get_result(job, &result)` | What it measured, as an `AlqJobResult`. It waits for the end of the job, however long that takes. |
| `alq_job_cancel(job)` | Asks the backend to cancel it. |
| `alq_job_free(job)` | Frees a job, which goes on running. |
| `alq_job_result_get_shots(result, &shots)`, `alq_job_result_get_circuit_count(result, &count)` | How many times each circuit was run, and how many circuits there were. |
| `alq_job_result_get_counts(result, index, &counts)` | What a circuit measured, as an `AlqCounts`. |
| `alq_job_result_free(result)` | Frees the result of a job. |
| `alq_get_version(&version)` | The version of the library that is loaded, as `2026.12.0`. |
| `alq_format_qasm(qasm, &formatted)` | A program written the one way the library writes OpenQASM 3, with its comments. |
| `alq_convert_qasm2(qasm, &converted)` | An OpenQASM 2 program [as OpenQASM 3](./circuit.md#openqasm-2), each statement on the line it was on. |
| `alq_last_error_message()` | The message of the calling thread's last failure, or an empty text. Never null. |
| `alq_last_error_line()`, `alq_last_error_column()` | Where in a program that failure is, or 0. |
| `alq_free_string(text)` | Frees a text the library gave through a `char **`. |

Rust's `probabilities_dict` has no function here: its key for an index of `probabilities` is the index in
binary, with `num_qubits` digits, and it leaves out the values of probability 0.

| Status | Value | Means |
| --- | --- | --- |
| `ALQ_OK` | 0 | The call did what it was asked. |
| `ALQ_CONNECTION_ERROR` | 1 | A server or a backend could not be reached. |
| `ALQ_TIMEOUT` | 2 | It did not answer in time. |
| `ALQ_BACKEND_ERROR` | 4 | It failed itself, or a job did. |
| `ALQ_UNSUPPORTED` | 5 | What is asked is not supported: a statement that is not simulated yet, or a circuit of more qubits than fit in memory. |
| `ALQ_INVALID_INPUT` | 6 | A value cannot be used: a program that is not OpenQASM 3, a qubit the circuit lacks, no shots, or a null pointer. |
| `ALQ_INTERNAL_ERROR` | 7 | A fault in alqontrol itself. |

The values are those of rfqontrol's `RfqStatus`, whose 4 is a failure of an instrument.
