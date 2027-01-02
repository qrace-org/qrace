# R

The package builds, draws and simulates circuits in R, and fits them to a device. Its names are Qiskit's, as they are in
Python.

> Every release has this package: [Installing](../../../../docs/src/installing.md) says how to get it.

```r
library(qrace)

circuit <- quantum_circuit(2, 2)
circuit$h(0)
circuit$cx(0, 1)
circuit$measure(c(0, 1), c(0, 1))
print(circuit)

result <- simulate(circuit, shots = 1000)
result$counts

cat(circuit$to_qasm())
```

It needs R 4.3 or later and a C compiler, on Linux with glibc 2.34 or later (x86_64 or arm64), as RHEL 9 has,
or on macOS 13 or later on Apple silicon. R writes the lines of a drawing as codes, such as `<U+2500>`, where the locale
is not one of UTF-8: `LC_ALL=C.UTF-8` is.

A package can be made from the repository too, for the system it is made on, with Rust:

```bash
R CMD INSTALL "$(bindings/r/scripts/build-package.sh)"
```

The program above is `bindings/r/examples/bell.R`. `help(package = "qrace")` lists the pages of the manual.

## Circuits

[Circuits](circuit.md) says what each method does. Qubits and bits are numbered from 0, as in Qiskit, though R counts
from 1. In R they are:

| | |
|---|---|
| `quantum_circuit(num_qubits, num_clbits)` | Each is 0 if left out |
| `quantum_circuit_from_qasm(text)`, `quantum_circuit_from_qasm_file(file)` | The circuit a program is |
| `h`, `x`, `y`, `z`, `s`, `sdg`, `t`, `tdg`, `sx`, `id`, `p`, `rx`, `ry`, `rz`, `u`, `cx`, `cy`, `cz`, `ch`, `cp`, `crx`, `cry`, `crz`, `cu`, `swap`, `ccx`, `cswap` | The gates, with [Qiskit's order of arguments](circuit.md#gates): `circuit$rz(phi, qubit)` |
| `append(name, params, qubits)` | A gate by its name |
| `measure(qubits, clbits)` | A qubit into a bit, or each of a vector of qubits into the bit at its place |
| `measure_all()`, `reset(qubit)` | |
| `barrier(...)` | `barrier(0, 1)`, `barrier(0:1)`, or `barrier()` for all of them, as an empty vector is |
| `delay(duration, qubits, unit)` | A qubit or a vector of them, and `"ns"`, `"us"`, `"ms"` or `"s"` |
| `add_quantum_register(size, name)`, `add_classical_register(size, name)` | |
| `circuit$num_qubits`, `circuit$num_clbits`, `circuit$parameters` | |
| `circuit$qregs`, `circuit$cregs` | The size of each register, by its name |
| `circuit$rx("2 * theta", 0)` | An angle is a number, or the text of an expression with [parameters in it](circuit.md#parameters) |
| `assign_parameters(values)` | A new circuit, with a number a name: `circuit$assign_parameters(c(theta = 0.5))` |
| `compose(other, qubits, clbits)`, `inverse()`, `control(num_ctrl_qubits)`, `power(exponent)` | A new circuit, [made of others](circuit.md#circuits-of-circuits): `circuit$compose(other, c(2, 0))`. One control is added if no number is given |
| `copy()`, `depth()`, `size()`, `to_qasm()` | |
| `count_ops()` | A vector of numbers, with the names of the operations |
| `instructions()` | [What the circuit does](evaluation.md#instructions), each gate, measurement and wait: its `name`, `params`, `qubits` and `clbits`, and for an `if_else` a `condition`, an `if_block` and an `else_block` |
| `draw()`, `draw("text", fold = 100)`, `draw("svg", fold = 25, width = 600, scale = 2, theme = "dark")`, `draw("latex", fold = 25)` | The circuit as [text, SVG or LaTeX](drawing.md). A theme is `"light"` or `"dark"`, and a `fold` of -1 is none. `print(circuit)` draws it as text, and [a notebook](drawing.md#in-a-notebook) as SVG |

What adds to a circuit gives the circuit back, so that calls can follow one another. It changes the circuit itself,
under each name it has, where most of R makes a copy. `copy()` makes one that is apart:

```r
library(qrace)

pair <- quantum_circuit(2)$h(0)$cx(0, 1)
measured <- pair$copy()$measure_all()
print(measured)
print(pair)
```

`format_qasm(qasm)` formats a program, and `convert_qasm2(qasm)` writes an OpenQASM 2 program as OpenQASM 3.

A circuit is not kept in a file of R, such as `.RData`: a session that reads it back refuses to use it. Keep its
program, `circuit$to_qasm()`, instead.

## Simulating

```r
library(qrace)

circuit <- quantum_circuit(2)$h(0)$cx(0, 1)$measure_all()

noise <- noise_model(depolarizing = 0.001, relaxation = c(t1 = 50e-6, t2 = 70e-6, gate_seconds = 20e-9))
result <- simulate(circuit, shots = 1000, seed = 7, noise = noise)
result$counts[["00"]]
```

| Option | |
|---|---|
| `shots` | How many times the circuit is run: 1024 if left out. R's own name for it, `nsim`, does too, in its place |
| `seed` | What the random numbers start from, up to 2^53. `result$seed` is the one a run had |
| `max_qubits` | The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out |
| `noise` | A [noise model](simulator.md#noise), `noise_model(...)`: `bit_flip`, `phase_flip`, `depolarizing`, `depolarizing_two_qubit`, `depolarizing_pair`, `readout_0_as_1`, `readout_1_as_0`, `relaxation`, `local` |
| `local` of a noise model | The [noise of some gates or qubits](simulator.md#noise-of-some-gates-or-qubits): a list of `local_noise(noise, gate = "cx", qubits = c(0, 1))` |

A seed that is left out is drawn from R's own random numbers, so `set.seed` settles it.

Counts are a vector of numbers with the values as names, as R's `barplot` takes. `draw_histogram_svg(counts, scale = 1,
theme = "light", should_show_probabilities = FALSE)` draws them as an [SVG chart](drawing.md#a-histogram-of-counts): those of
a simulation, or a `table`. `draw_histogram_of_runs_svg(list(ideal = ideal, noisy = noisy))` compares up to 4 runs, with
the same options.

R waits while a call runs, and Ctrl-C stops it only once it is done. `parallel::mclapply` runs several at once.

## States and observables

```r
library(qrace)

circuit <- quantum_circuit(2)$h(0)$cx(0, 1)

state <- get_statevector(circuit)
observable <- sparse_pauli_op(c(ZZ = 1, XX = 0.5))
state$probabilities_dict()
state$expectation_value(observable)
```

| | |
|---|---|
| `get_statevector(circuit)` | The [state](observables.md#from-a-state) a circuit that measures nothing leaves |
| `statevector_from_label(label)` | A [state](observables.md#from-a-label) with a letter a qubit, such as `+0` |
| `state$probabilities()`, `state$amplitudes()` | A vector of numbers, or of complex numbers. That of the value 0 is the first, at the index 1 |
| `state$amplitude(index)` | One amplitude, by the value of the qubits, from 0 |
| `state$probabilities_dict()` | A vector with the values that can be measured as names, for 20 qubits at most |
| `get_expectation_value(circuit, observable)` | What an observable is expected to measure of a circuit, with no state asked for: also of a [Clifford circuit](observables.md#from-a-circuit) on up to 10,000 qubits |
| `estimate_expectation_value(circuit, observable, shots = …, noise = …)` | What it is expected to measure [on noisy qubits](observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots |
| `state$expectation_value(observable)`, `get_expectation_value_of_counts(counts, observable)` | What an observable is expected to measure |

### Gradients

`get_gradient` gives how fast the value of an observable grows with each parameter, for an optimizer that goes downhill:

```r
library(qrace)

energy <- sparse_pauli_op(c(ZZ = 1, XI = 0.5, IX = 0.5))
ansatz <- real_amplitudes(2, "linear", 1)

angles <- setNames(rep(0.1, length(ansatz$parameters)), ansatz$parameters)
for (step in 1:200) {
  angles <- angles - 0.2 * get_gradient(ansatz, angles, energy)
}
get_expectation_value(ansatz$assign_parameters(angles), energy)
```

It is a vector with a number a parameter, by name, in the order of `circuit$parameters`. Every parameter is given a
value. [Gradients](observables.md#gradients) says which circuits have one.

## Ready-made circuits

[Ready-made circuits](algorithms.md) says what each is for. In R each is a function that gives a circuit:

```r
library(qrace)

step <- grover_operator(grover_oracle("10110"))
num_steps <- optimal_num_iterations(1, 5)  # 1 value marked, of the 32 of 5 qubits

start <- quantum_circuit(5)
for (qubit in 0:4) {
  start$h(qubit)
}
state <- get_statevector(start$compose(step$power(num_steps)))
state$probabilities_dict()[["10110"]]
```

| | |
|---|---|
| `qft(num_qubits)`, `phase_estimation(num_evaluation_qubits, unitary)` | |
| `grover_oracle(marked_states)`, `grover_operator(oracle, state_preparation)` | The values are texts, as names of counts. The search starts from every value alike if `state_preparation` is left out |
| `optimal_num_iterations(num_solutions, num_qubits)` | A number |
| `real_amplitudes(num_qubits, entanglement, reps)`, `efficient_su2(num_qubits, entanglement, reps)` | The entanglement is `"reverse_linear"`, as if left out, `"linear"`, `"circular"` or `"full"`. There are 3 `reps` if left out |
| `qaoa_ansatz(cost_operator, reps)` | The cost is what `sparse_pauli_op` makes. There is 1 of `reps` if left out |
| `adder(num_state_qubits)`, `multiplier(num_state_qubits)` | |
| `prepare_state(amplitudes)` | A vector of numbers, complex or not, as `state$amplitudes()` gives |

## Fitting a circuit to a device

```r
library(qrace)

circuit <- quantum_circuit(3)$h(0)$cx(0, 1)$cx(0, 2)$measure_all()

device <- target(3, list(c(0, 1), c(1, 2)), c("rx", "ry", "rz", "cz"))
fitted <- transpile(circuit, device, optimization_level = 3)
cat(fitted$circuit$to_qasm())
fitted$initial_layout
fitted$final_layout
```

[Fitting a circuit to a device](transpiler.md) says what is done, and what is refused. In R it is:

| | |
|---|---|
| `target(num_qubits, coupling_map, basis_gates)` | A device of qubits numbered from 0 |
| `target_from_device_config(text)` | The one a device configuration of qrace-control describes, in JSON or YAML |
| `device$qubits`, `device$coupling_map` | The numbers of its qubits, and a list of the pairs of them a gate can be on |
| `transpile(circuit, target, ...)` | A list of the `circuit`, on hardware qubits, its `initial_layout` and its `final_layout` |

The options are `optimization_level`, from 0 to 3 and 2 if left out, `initial_layout`, a vector of the target's qubits,
and `should_reset_qubits`, which is `TRUE` if left out.

qrace-control [runs the fitted circuit](../running-on-hardware.md) and gives, for each bit, a 0 or a 1 for every
measurement into it, shot by shot. `get_counts_of_shots` counts them under the names a simulation gives:

```r
library(qrace)

circuit <- quantum_circuit_from_qasm("bit[2] c; c[0] = measure $0; c[1] = measure $1;")
measured <- list("c[0]" = c(0, 1, 1), "c[1]" = c(0, 0, 1))
get_counts_of_shots(circuit, measured)
```

The circuit is the one that ran, that of `transpile`.

## Running on a backend

A [backend](provider.md) is a quantum computer that takes circuits as jobs, through a server at any address:

```r,ignore
backend <- provider("http://localhost:8012/api/v1", "my-token")$get_backend("sim_2q")
job <- backend$run(transpile(circuit, backend$target())$circuit, shots = 1000)
job$result()$get_counts()
```

| | |
|---|---|
| `provider(url, token)` | The cloud, and a token from its page Tokens |
| `provider_with_key(url, client, key_file)` | [A runner itself](provider.md#straight-to-a-runner), with a private key it knows the public one of |
| `provider$for_user(user)` | The same runner for one of your own users |
| `provider$backends()`, `provider$get_backend(name)` | The backends it knows, or the one of a name |
| `provider$job(job_id)` | A job that was sent before |
| `provider$projects()`, `provider$requests()` | Each project [with the time left](provider.md#projects-and-their-time), and each request, as lists, with the answer |
| `provider$create_time_request(project_id, qpu_seconds, reason)` | Asks for more time, and gives the request's id |
| `backend$name`, `version`, `description`, `num_qubits`, `is_online`, `is_simulator` | What the server said of it |
| `backend$target()` | Its gates and couplings, asked of the server |
| `backend$run(circuits, shots = 1024, meas_level = 2, meas_return = NULL, project_id = NULL)` | Sends one circuit or a list of them, as one job, [measured](provider.md#shots-points-and-signals) at level `2`, `1` or `0`, with a `meas_return` of `"single"` or `"avg"`. `project_id` is [the project](provider.md#projects-and-their-time) whose time it takes |
| `backend$booking_rules()` | A list, with lengths in seconds: [what a booking may be](provider.md#bookings) |
| `backend$bookings()`, `backend$my_bookings()` | The bookings that have not ended, or your own, each a list |
| `backend$create_booking(starts_at, ends_at)`, `backend$change_booking(booking_id, starts_at, ends_at)`, `backend$cancel_booking(booking_id)` | Books the backend and gives the booking's id, moves the booking, or cancels it. The times are as `as.POSIXct` gives them |
| `job$job_id`, `job$status()` | Its id, and how far it is: `"queued"`, `"running"`, `"done"`, `"cancelled"` or `"failed"` |
| `is_final_status(status)` | Whether a job of the status has ended |
| `job$wait(timeout = NULL)` | The status once it has ended, or `timeout` seconds are over |
| `job$result()` | Waits for its end, and gives its result |
| `job$data()`, `job$save_data(file)` | Waits for its end, and gives [all that it measured](provider.md#the-data-of-a-job), or saves it |
| `job$cancel()` | Asks the backend to cancel it |
| `result$shots`, `result$get_counts(circuit = 1)` | How many times each circuit was run, and what one of them measured |
| `result$get_memory(circuit = 1)` | The bits of each shot, in the order they were run |
| `result$get_points(circuit = 1)` | At measurement levels 1 and 0, a list of the points of each measured bit, as complex vectors |
| `read_job_data(file)` | The data of a job that `save_data` saved |
| `data$measurements` | Each measurement: its `circuit`, from 1, `qubit`, `clbit`, `points()`, and the `frequency` and `start` of a signal |

An interrupt, as of Ctrl-C, ends a wait within a second or so, and the job goes on. A server that is slow to answer is
waited for first.


## Errors

What the library refuses stops with a condition of the class `qrace_error`:

```r
library(qrace)

tryCatch(
  quantum_circuit_from_qasm("qubit q;\nh q"),
  qrace_error = function(error) cat(error$line, ":", error$column, ": ", conditionMessage(error), "\n", sep = "")
)
```

`line` and `column` are where in a program the mistake is, from 1, and `NULL` if it is in none. `kind` is
`"invalid_input"`, `"unsupported"`, `"connection_error"`, of a connection that failed, `"timeout"`, of a server that did
not answer in time, `"backend_error"`, a failure that the server or the backend reports, such as a failed job, or
`"internal_error"`, a fault of qrace's own.

An argument that cannot be right, such as a qubit below 0 or a name that is not known, stops with a plain error that
names it. So does a number with a class, such as a date, `I(x)`, `ts(x)` or a `table`, though a `table` of one
dimension will do where each number has a name, as counts have.

## Memory

The library keeps circuits, states, observables and targets outside R's own memory. Each is freed some time after
nothing uses it. R does not see how much memory they hold, though, and may be in no hurry: a state of 20 qubits takes
16 MiB, and one of 28 takes 4 GiB. `close` frees one at once, which is worth it where a loop makes large ones:

```r
library(qrace)

for (num_qubits in 1:20) {
  state <- get_statevector(quantum_circuit(num_qubits)$h(0))
  print(state$amplitude(0))
  close(state)
}
```

One that is closed is refused.
