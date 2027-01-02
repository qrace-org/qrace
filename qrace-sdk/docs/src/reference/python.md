# Python

The package builds, draws and simulates circuits in Python, and fits them to a device. Its names are Qiskit's, and it
needs neither Qiskit nor any other package.

> Install it with `pip install qrace`.

```python
from qrace import QuantumCircuit, simulate

circuit = QuantumCircuit(2, 2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure([0, 1], [0, 1])
print(circuit.draw())

result = simulate(circuit, shots=1000)
for bits, count in result.get_counts().items():
    print(f"{bits}: {count}")

print(circuit.to_qasm())
```

It needs Python 3.10 or later, on Linux with glibc 2.34 or later (x86_64 or arm64), as RHEL 9 has, or on macOS
(arm64). It has type hints for editors and for mypy.

A wheel can be made from the repository too, for the system it is made on, with Rust and
[uv](https://docs.astral.sh/uv/):

```bash
pip install "$(bindings/python/scripts/build-package.sh)"
```

The program above is `bindings/python/examples/bell.py`.

The wheel puts [the `qrace` command](cli.md) in the environment too, with its manual and completions. Its extras install
the other components, all of the same version:

| Extra | Adds |
|---|---|
| `qrace[control]` | `qrace.control`, which compiles programs for a cluster and runs them, and `qrace.twin`, a simulated chip |
| `qrace[tuner]` | `qrace.tuner`, which calibrates a chip, and what it needs of `qrace[control]` |
| `qrace[all]` | All of them |

## Circuits

[Circuits](circuit.md) says what each method does. In Python they are:

| | |
|---|---|
| `QuantumCircuit(num_qubits, num_clbits)` | Each is 0 if left out |
| `QuantumCircuit.from_qasm(text)`, `QuantumCircuit.from_qasm_file(path)` | The circuit a program is |
| `h`, `x`, `y`, `z`, `s`, `sdg`, `t`, `tdg`, `sx`, `id`, `p`, `rx`, `ry`, `rz`, `u`, `cx`, `cy`, `cz`, `ch`, `cp`, `crx`, `cry`, `crz`, `cu`, `swap`, `ccx`, `cswap` | The gates, with [Qiskit's order of arguments](circuit.md#gates): `rz(phi, qubit)` |
| `append(name, angles, qubits)` | A gate by its name |
| `measure(qubits, clbits)` | A qubit into a bit, or a list of qubits into a list of bits. If one of a list cannot be measured, those before it are |
| `measure_all()`, `reset(qubit)` | |
| `barrier(*qubits)` | `barrier(0, 1)`, `barrier([0, 1])`, or `barrier()` for all of them |
| `delay(duration, qubits, unit)` | A qubit or a list of them, and `"ns"`, `"us"`, `"ms"` or `"s"`. Unlike in Qiskit, neither has a default |
| `add_quantum_register(size, name)`, `add_classical_register(size, name)` | |
| `num_qubits`, `num_clbits`, `parameters` | Attributes |
| `qregs`, `cregs` | Attributes: a list of `Register`, each with a `name` and a `size` |
| `rx("2 * theta", 0)` | An angle is a number, or the text of an expression with [parameters in it](circuit.md#parameters) |
| `assign_parameters({"theta": 0.5})` | A new circuit. Unlike in Qiskit, a list of values is refused: each is given by its name |
| `compose(other, qubits, clbits)`, `inverse()`, `control(num_ctrl_qubits)`, `power(exponent)` | A new circuit, [made of others](circuit.md#circuits-of-circuits): `circuit.compose(other, [2, 0])`. One control is added if no number is given |
| `copy()`, `depth()`, `size()`, `to_qasm()` | `copy.copy` and `copy.deepcopy` do what `copy` does. A circuit can be pickled, for another process to have |
| `count_ops()` | A dict of names and numbers |
| `instructions()` | [What the circuit does](evaluation.md#instructions), each gate, measurement and wait: its `name`, `params`, `qubits` and `clbits`, and for an `if_else` a `condition`, an `if_block` and an `else_block` |
| `draw()`, `draw("text", fold=100)`, `draw("svg", fold=25, width=600, scale=2, theme="dark")`, `draw("latex", fold=25)` | The circuit as [text, SVG or LaTeX](drawing.md). A theme is `"light"` or `"dark"`, and a `fold` of -1 is none. `print(circuit)` draws it as text, and [a notebook](drawing.md#in-a-notebook) as SVG |

What adds to a circuit gives the circuit back, so that calls can follow one another. A list of qubits is a list or
another collection with an order, such as a range. A set or a dict is refused:

```python
from qrace import QuantumCircuit

print(QuantumCircuit(3, 3).h(0).cx(0, 1).cx(1, 2).measure(range(3), range(3)))
```

`format_qasm(text)` formats a program, and `convert_qasm2(text)` writes an OpenQASM 2 program as OpenQASM 3.

## Simulating

```python
from qrace import NoiseModel, QuantumCircuit, Relaxation, simulate

circuit = QuantumCircuit(2).h(0).cx(0, 1).measure_all()

noise = NoiseModel(depolarizing=0.001, relaxation=Relaxation(t1=50e-6, t2=70e-6, gate_seconds=20e-9))
result = simulate(circuit, shots=1000, seed=7, noise=noise)
print(result.get_counts()["00"])
```

| Option | |
|---|---|
| `shots` | How many times the circuit is run: 1024 if left out |
| `seed` | What the random numbers start from. `result.seed` is the one a run had |
| `max_qubits` | The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out |
| `noise` | A [`NoiseModel`](simulator.md#noise): `bit_flip`, `phase_flip`, `depolarizing`, `depolarizing_two_qubit`, `depolarizing_pair`, `readout_0_as_1`, `readout_1_as_0`, `relaxation`, `local` |
| `noise.local` | The [noise of some gates or qubits](simulator.md#noise-of-some-gates-or-qubits): a list of `LocalNoise(noise, gate="cx", qubits=[0, 1])` |

Counts are a dict, in the order of their keys. `draw_histogram_svg(counts, scale=1, theme="light",
should_show_probabilities=False)` draws them as an [SVG chart](drawing.md#a-histogram-of-counts): those of a simulation, or
any dict of the same shape. `draw_histogram_of_runs_svg({"ideal": ideal, "noisy": noisy})` compares up to 4 runs, with the
same options.

`simulate`, `get_statevector`, `get_expectation_value`, `estimate_expectation_value`, `get_gradient` and `transpile` may
take long. Other threads run meanwhile, and may use the circuit, the observable and the target the call was given: it
works on the circuit as it was. A call cannot be stopped once it runs: Ctrl-C interrupts the program once the call is
done. In a program of `asyncio`, `await asyncio.to_thread(simulate, circuit)` lets the others go on.

## States and observables

```python
from qrace import QuantumCircuit, SparsePauliOp, get_statevector

circuit = QuantumCircuit(2).h(0).cx(0, 1)

state = get_statevector(circuit)
observable = SparsePauliOp.from_list([("ZZ", 1), ("XX", 0.5)])
print(state.probabilities_dict())
print(state.expectation_value(observable))
```

| | |
|---|---|
| `get_statevector(circuit)` | The [state](observables.md#from-a-state) a circuit that measures nothing leaves |
| `Statevector.from_label(label)` | A [state](observables.md#from-a-label) with a letter a qubit, such as `+0` |
| `state.probabilities()` | An `array.array` of numbers, for a state of any size. `numpy.asarray` takes it without a copy |
| `state.amplitudes()`, `state.amplitude(index)` | A list of `complex`, for 20 qubits at most, and one of them, for a state of any size |
| `state.probabilities_dict()` | A dict of the values that can be measured, for 20 qubits at most |
| `SparsePauliOp(["ZZ", "XX"], [1, 0.5])`, `SparsePauliOp("ZZ")` | An observable, which can be pickled too. `from_list` makes it of pairs, and `to_list` gives them back |
| `get_expectation_value(circuit, observable)` | What an observable is expected to measure of a circuit, with no state asked for: also of a [Clifford circuit](observables.md#from-a-circuit) on up to 10,000 qubits |
| `estimate_expectation_value(circuit, observable, shots=…, noise=…)` | What it is expected to measure [on noisy qubits](observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots |
| `state.expectation_value(observable)`, `get_expectation_value_of_counts(counts, observable)` | What an observable is expected to measure |

### Gradients

`get_gradient` gives how fast the value of an observable grows with each parameter, for an optimizer that goes downhill:

```python
from qrace import SparsePauliOp, get_expectation_value, get_gradient, real_amplitudes

energy = SparsePauliOp.from_list([("ZZ", 1), ("XI", 0.5), ("IX", 0.5)])
ansatz = real_amplitudes(2, "linear", 1)

angles = dict.fromkeys(ansatz.parameters, 0.1)
for _ in range(200):
    for name, slope in zip(ansatz.parameters, get_gradient(ansatz, angles, energy)):
        angles[name] -= 0.2 * slope
print(get_expectation_value(ansatz.assign_parameters(angles), energy))
```

It is a list with a number a parameter, in the order of `circuit.parameters`. Every parameter is given a value.
[Gradients](observables.md#gradients) says which circuits have one.

## Ready-made circuits

[Ready-made circuits](algorithms.md) says what each is for. In Python each is a function that gives a `QuantumCircuit`:

```python
from qrace import QuantumCircuit, get_statevector, grover_operator, grover_oracle, optimal_num_iterations

step = grover_operator(grover_oracle(["10110"]))
num_steps = optimal_num_iterations(1, 5)  # 1 value marked, of the 32 of 5 qubits

start = QuantumCircuit(5)
for qubit in range(5):
    start.h(qubit)
state = get_statevector(start.compose(step.power(num_steps)))
print(state.probabilities_dict()["10110"])
```

| | |
|---|---|
| `qft(num_qubits)`, `phase_estimation(num_evaluation_qubits, unitary)` | |
| `grover_oracle(marked_states)`, `grover_operator(oracle, state_preparation)` | The values are texts, as keys of counts. The search starts from every value alike if `state_preparation` is left out |
| `optimal_num_iterations(num_solutions, num_qubits)` | A number |
| `real_amplitudes(num_qubits, entanglement, reps)`, `efficient_su2(num_qubits, entanglement, reps)` | The entanglement is `"reverse_linear"`, as if left out, `"linear"`, `"circular"` or `"full"`. There are 3 `reps` if left out |
| `qaoa_ansatz(cost_operator, reps)` | The cost is a `SparsePauliOp`. There is 1 of `reps` if left out |
| `adder(num_state_qubits)`, `multiplier(num_state_qubits)` | |
| `prepare_state(amplitudes)` | A list of numbers, `complex` or not, as `state.amplitudes()` gives |

## Fitting a circuit to a device

```python
from qrace import QuantumCircuit, Target, transpile

circuit = QuantumCircuit(3).h(0).cx(0, 1).cx(0, 2).measure_all()

target = Target(3, [(0, 1), (1, 2)], ["rx", "ry", "rz", "cz"])
fitted = transpile(circuit, target, optimization_level=3)
print(fitted.circuit.to_qasm())
print(fitted.initial_layout, fitted.final_layout)
```

[Fitting a circuit to a device](transpiler.md) says what is done, and what is refused. In Python it is:

| | |
|---|---|
| `Target(num_qubits, coupling_map, basis_gates)` | A device of qubits numbered from 0 |
| `Target.from_device_config(text)` | The one a device configuration of qrace-control describes, in JSON or YAML |
| `target.qubits`, `target.coupling_map` | The numbers of its qubits, and the pairs of them a gate can be on |
| `transpile(circuit, target, **options)` | The `circuit`, on hardware qubits, its `initial_layout` and its `final_layout` |

The options are `optimization_level`, from 0 to 3 and 2 if left out, `initial_layout`, a list of the target's qubits,
and `should_reset_qubits`, which is `True` if left out.

qrace-control [runs the fitted circuit](../running-on-hardware.md) and gives, for each bit, a 0 or a 1 for every
measurement into it, shot by shot. `get_counts_of_shots` counts them under the keys a simulation has:

```python
from qrace import QuantumCircuit, get_counts_of_shots

circuit = QuantumCircuit.from_qasm("bit[2] c; c[0] = measure $0; c[1] = measure $1;")
measured = {"c[0]": [0, 1, 1], "c[1]": [0, 0, 1]}
print(get_counts_of_shots(circuit, measured))
```

The circuit is the one that ran, that of `transpile`.

## Running on a backend

A [backend](provider.md) is a quantum computer that takes circuits as jobs, through a server at any address:

```python,ignore
from qrace import Provider, transpile

backend = Provider("http://localhost:8012/api/v1", "my-token").get_backend("sim_2q")
job = backend.run(transpile(circuit, backend.target()).circuit, shots=1000)
print(job.result().get_counts())
```

| | |
|---|---|
| `Provider(url, token)` | The cloud, and a token from its page Tokens |
| `Provider.with_key(url, client, key_file)` | [A runner itself](provider.md#straight-to-a-runner), with a private key it knows the public one of |
| `provider.for_user(user)` | The same runner for one of your own users |
| `provider.backends()`, `provider.get_backend(name)` | The backends it knows, or the one of a name |
| `provider.job(job_id)` | A job that was sent before |
| `provider.projects()`, `provider.requests()` | Each `Project` [with the time left](provider.md#projects-and-their-time), and each `Request`, with the answer |
| `provider.create_time_request(project_id, qpu_seconds, reason)` | Asks for more time, and gives the request's id |
| `backend.name`, `version`, `description`, `num_qubits`, `is_online`, `is_simulator` | What the server said of it |
| `backend.target()` | Its gates and couplings, asked of the server |
| `backend.run(circuits, shots=1024, meas_level=2, meas_return=None, project_id=None)` | Sends one circuit or a list of them, as one `Job`, [measured](provider.md#shots-points-and-signals) as `MeasLevel` and `MeasReturnType` say, or as `1` and `"avg"`. `project_id` is [the project](provider.md#projects-and-their-time) whose time it takes |
| `backend.booking_rules()` | A `BookingRules`, with lengths in seconds: [what a booking may be](provider.md#bookings) |
| `backend.bookings()`, `backend.my_bookings()` | The bookings that have not ended, or your own, each a `Booking` |
| `backend.create_booking(starts_at, ends_at)`, `backend.change_booking(booking_id, starts_at, ends_at)`, `backend.cancel_booking(booking_id)` | Books the backend and gives the booking's id, moves the booking, or cancels it. The times are `datetime`s |
| `job.job_id`, `job.status()` | Its id, and how far it is: a `JobStatus`, of which `status.is_final` says whether the job has ended |
| `job.wait(timeout=None)` | The `JobStatus` once it has ended, or `timeout` seconds are over |
| `job.result()` | Waits for its end, and gives a `JobResult` |
| `job.data()`, `job.save_data(path)` | Waits for its end, and gives [all that it measured](provider.md#the-data-of-a-job) as `JobData`, or saves it |
| `job.cancel()` | Asks the backend to cancel it |
| `result.shots`, `result.get_counts(circuit=0)` | How many times each circuit was run, and what one of them measured |
| `result.get_memory(circuit=0)` | The bits of each shot, in the order they were run |
| `result.get_points(circuit=0)` | At measurement levels 1 and 0, the points of each measured bit, as `complex` numbers |
| `JobData.read(path)` | The data of a job that `save_data` saved |
| `data.measurements` | Each `Measurement`: its `circuit`, `qubit`, `clbit`, `points()`, and the `frequency` and `start` of a signal |

Ctrl-C ends a wait within a second or so, and the job goes on. A server that is slow to answer is waited for first.

## Errors

What the library refuses is raised as a `QraceError`:

```python
from qrace import QraceError, QuantumCircuit

try:
    QuantumCircuit.from_qasm("qubit q;\nh q")
except QraceError as error:
    print(f"{error.line}:{error.column}: {error}")
```

`line` and `column` are where in a program the mistake is, from 1, and None if it is in none. `kind` is
`ErrorKind.INVALID_INPUT`, `UNSUPPORTED` or `INTERNAL_ERROR`, a fault of qrace's own. A provider and what comes from
it also have `CONNECTION_ERROR`, `TIMEOUT` and `BACKEND_ERROR`, for a [job that failed](provider.md#what-goes-wrong) too.

A number the library has no room for, such as a qubit below 0, is an `OverflowError`, and what is no whole number is no
qubit, but a `TypeError`. A name that is not known, such as that of a theme, is a `ValueError`.

## Memory

The library keeps circuits, states, observables and targets outside Python's own memory. Each is freed once nothing uses
it, so a program need not close any. `close()`, or a `with`, frees one before that, which is worth it where a large one
is still named: a state of 20 qubits takes 16 MiB, and one of 28 takes 4 GiB.

```python
from qrace import QuantumCircuit, get_statevector

for num_qubits in range(1, 21):
    with get_statevector(QuantumCircuit(num_qubits).h(0)) as state:
        print(state.amplitude(0).real)
```

One that is closed is refused with a `ValueError`.
