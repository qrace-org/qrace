# Ruby

The package builds, draws and simulates circuits in Ruby, and fits them to a device. Its names are Qiskit's, as they are
in Python.

> Every release has this package: [Installing](../../../../docs/src/installing.md) says how to get it.

```ruby
require 'qrace'

circuit = Qrace::QuantumCircuit.new(2, 2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure([0, 1], [0, 1])
puts circuit.draw

result = Qrace.simulate(circuit, shots: 1000)
result.get_counts.each { |bits, count| puts "#{bits}: #{count}" }

puts circuit.to_qasm
```

It needs Ruby 3.2 or later, on Linux with glibc 2.34 or later (x86_64 or arm64), as RHEL 9 has, or on macOS
(arm64).

A gem can be made from the repository too, for the system it is made on, with Rust:

```bash
gem install --local "$(bindings/ruby/scripts/build-package.sh)"
```

The program above is `bindings/ruby/examples/bell.rb`.

## Circuits

[Circuits](circuit.md) says what each method does. In Ruby they are:

| | |
|---|---|
| `QuantumCircuit.new(num_qubits, num_clbits)` | Each is 0 if left out |
| `QuantumCircuit.from_qasm(text)`, `QuantumCircuit.from_qasm_file(path)` | The circuit a program is |
| `h`, `x`, `y`, `z`, `s`, `sdg`, `t`, `tdg`, `sx`, `id`, `p`, `rx`, `ry`, `rz`, `u`, `cx`, `cy`, `cz`, `ch`, `cp`, `crx`, `cry`, `crz`, `cu`, `swap`, `ccx`, `cswap` | The gates, with [Qiskit's order of arguments](circuit.md#gates): `rz(phi, qubit)` |
| `append(name, angles, qubits)` | A gate by its name |
| `measure(qubits, clbits)` | A qubit into a bit, or a list of qubits into a list of bits |
| `measure_all`, `reset(qubit)` | |
| `barrier(*qubits)` | `barrier(0, 1)`, `barrier([0, 1])`, or `barrier` for all of them |
| `delay(duration, qubits, unit)` | A qubit or a list of them, and `:ns`, `:us`, `:ms` or `:s` |
| `add_quantum_register(size, name)`, `add_classical_register(size, name)` | |
| `num_qubits`, `num_clbits`, `parameters` | |
| `qregs`, `cregs` | A list of `Register`, each with a `name` and a `size` |
| `rx('2 * theta', 0)` | An angle is a number, or the text of an expression with [parameters in it](circuit.md#parameters) |
| `assign_parameters(theta: 0.5)` | A new circuit. A Hash of texts will do too: `{ 'theta' => 0.5 }` |
| `compose(other, qubits, clbits)`, `inverse`, `control(num_ctrl_qubits)`, `power(exponent)` | A new circuit, [made of others](circuit.md#circuits-of-circuits): `circuit.compose(other, [2, 0])`. One control is added if no number is given |
| `copy`, `depth`, `size`, `to_qasm` | `dup` and `clone` do what `copy` does |
| `count_ops` | A Hash of names and numbers |
| `instructions` | [What the circuit does](evaluation.md#instructions), each gate, measurement and wait: its `name`, `params`, `qubits` and `clbits`, and for an `if_else` a `condition`, an `if_block` and an `else_block` |
| `draw`, `draw(:text, fold: 100)`, `draw(:svg, fold: 25, width: 600, scale: 2, theme: :dark)`, `draw(:latex, fold: 25)` | The circuit as [text, SVG or LaTeX](drawing.md). A theme is `:light` or `:dark`, and a `fold` of -1 is none. `puts circuit` draws it as text, and [a notebook](drawing.md#in-a-notebook) as SVG |

What adds to a circuit gives the circuit back, so that calls can follow one another. A list of qubits is an array or any
other collection, such as a range:

```ruby
require 'qrace'

puts Qrace::QuantumCircuit.new(3, 3).h(0).cx(0, 1).cx(1, 2).measure(0..2, 0..2)
```

`Qrace.format_qasm(text)` formats a program, and `Qrace.convert_qasm2(text)` writes an OpenQASM 2 program as
OpenQASM 3.

## Simulating

```ruby
require 'qrace'

circuit = Qrace::QuantumCircuit.new(2).h(0).cx(0, 1).measure_all

noise = { depolarizing: 0.001, relaxation: { t1: 50e-6, t2: 70e-6, gate_seconds: 20e-9 } }
result = Qrace.simulate(circuit, shots: 1000, seed: 7, noise: noise)
puts result.get_counts['00']
```

| Option | |
|---|---|
| `shots` | How many times the circuit is run: 1024 if left out |
| `seed` | What the random numbers start from. `result.seed` is the one a run had |
| `max_qubits` | The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out |
| `noise` | A [noise model](simulator.md#noise): `bit_flip`, `phase_flip`, `depolarizing`, `depolarizing_two_qubit`, `depolarizing_pair`, `readout_0_as_1`, `readout_1_as_0`, `relaxation`, `local` |
| `noise[:local]` | The [noise of some gates or qubits](simulator.md#noise-of-some-gates-or-qubits): a list of `{ noise: noise, gate: 'cx', qubits: [0, 1] }` |

Counts are a Hash, in the order of their keys. `Qrace.draw_histogram_svg(counts, scale: 1, theme: :light,
should_show_probabilities: false)` draws them as an [SVG chart](drawing.md#a-histogram-of-counts): those of a simulation,
or any Hash of the same shape. `Qrace.draw_histogram_of_runs_svg({ ideal: ideal, noisy: noisy })` compares up to 4 runs,
with the same options.

`simulate`, `get_statevector`, `get_expectation_value`, `estimate_expectation_value`, `get_gradient` and `transpile` may
take long. Other threads run meanwhile, and may use the circuit, the observable and the target the call was given: it
works on the circuit as it was. A call cannot be stopped once it runs. What interrupts a thread, such as Ctrl-C,
`Timeout.timeout` or `Thread#kill`, does so once the call is done.

## States and observables

```ruby
require 'qrace'

circuit = Qrace::QuantumCircuit.new(2).h(0).cx(0, 1)

state = Qrace.get_statevector(circuit)
observable = Qrace::SparsePauliOp.from_list([['ZZ', 1], ['XX', 0.5]])
p state.probabilities_dict
p state.expectation_value(observable)
```

| | |
|---|---|
| `Qrace.get_statevector(circuit)` | The [state](observables.md#from-a-state) a circuit that measures nothing leaves |
| `Qrace::Statevector.from_label(label)` | A [state](observables.md#from-a-label) with a letter a qubit, such as `+0` |
| `state.probabilities` | An array of numbers, for a state of any size |
| `state.amplitudes`, `state.amplitude(index)` | An array of `Complex`, for 20 qubits at most, and one of them, for a state of any size |
| `state.probabilities_dict` | A Hash of the values that can be measured, for 20 qubits at most |
| `Qrace.get_expectation_value(circuit, observable)` | What an observable is expected to measure of a circuit, with no state asked for: also of a [Clifford circuit](observables.md#from-a-circuit) on up to 10,000 qubits |
| `Qrace.estimate_expectation_value(circuit, observable, shots: …, noise: …)` | What it is expected to measure [on noisy qubits](observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots |
| `state.expectation_value(observable)`, `Qrace.get_expectation_value_of_counts(counts, observable)` | What an observable is expected to measure |

### Gradients

`get_gradient` gives how fast the value of an observable grows with each parameter, for an optimizer that goes downhill:

```ruby
require 'qrace'

energy = Qrace::SparsePauliOp.from_list([['ZZ', 1], ['XI', 0.5], ['IX', 0.5]])
ansatz = Qrace.real_amplitudes(2, :linear, 1)

angles = ansatz.parameters.to_h { |name| [name, 0.1] }
200.times do
  gradient = Qrace.get_gradient(ansatz, angles, energy)
  ansatz.parameters.zip(gradient) { |name, slope| angles[name] -= 0.2 * slope }
end
p Qrace.get_expectation_value(ansatz.assign_parameters(angles), energy)
```

It is an array with a number a parameter, in the order of `circuit.parameters`. Every parameter is given a value.
[Gradients](observables.md#gradients) says which circuits have one.

## Ready-made circuits

[Ready-made circuits](algorithms.md) says what each is for. In Ruby each is a method of `Qrace` that gives a
`QuantumCircuit`:

```ruby
require 'qrace'

step = Qrace.grover_operator(Qrace.grover_oracle(['10110']))
num_steps = Qrace.optimal_num_iterations(1, 5) # 1 value marked, of the 32 of 5 qubits

start = Qrace::QuantumCircuit.new(5)
5.times { |qubit| start.h(qubit) }
state = Qrace.get_statevector(start.compose(step.power(num_steps)))
p state.probabilities_dict['10110']
```

| | |
|---|---|
| `qft(num_qubits)`, `phase_estimation(num_evaluation_qubits, unitary)` | |
| `grover_oracle(marked_states)`, `grover_operator(oracle, state_preparation)` | The values are texts, as keys of counts. The search starts from every value alike if `state_preparation` is left out |
| `optimal_num_iterations(num_solutions, num_qubits)` | A number |
| `real_amplitudes(num_qubits, entanglement, reps)`, `efficient_su2(num_qubits, entanglement, reps)` | The entanglement is `:reverse_linear`, as if left out, `:linear`, `:circular` or `:full`. There are 3 `reps` if left out |
| `qaoa_ansatz(cost_operator, reps)` | The cost is a `SparsePauliOp`. There is 1 of `reps` if left out |
| `adder(num_state_qubits)`, `multiplier(num_state_qubits)` | |
| `prepare_state(amplitudes)` | An array of numbers, `Complex` or not, as `state.amplitudes` gives |

## Fitting a circuit to a device

```ruby
require 'qrace'

circuit = Qrace::QuantumCircuit.new(3).h(0).cx(0, 1).cx(0, 2).measure_all

target = Qrace::Target.new(3, [[0, 1], [1, 2]], ['rx', 'ry', 'rz', 'cz'])
fitted = Qrace.transpile(circuit, target, optimization_level: 3)
puts fitted.circuit.to_qasm
p fitted.initial_layout, fitted.final_layout
```

[Fitting a circuit to a device](transpiler.md) says what is done, and what is refused. In Ruby it is:

| | |
|---|---|
| `Target.new(num_qubits, coupling_map, basis_gates)` | A device of qubits numbered from 0 |
| `Target.from_device_config(text)` | The one a device configuration of qrace-control describes, in JSON or YAML |
| `target.qubits`, `target.coupling_map` | The numbers of its qubits, and the pairs of them a gate can be on |
| `Qrace.transpile(circuit, target, **options)` | The `circuit`, on hardware qubits, its `initial_layout` and its `final_layout` |

The options are `optimization_level`, from 0 to 3 and 2 if left out, `initial_layout`, a list of the target's qubits,
and `should_reset_qubits`, which is `true` if left out.

qrace-control [runs the fitted circuit](../running-on-hardware.md) and gives, for each bit, a 0 or a 1 for every
measurement into it, shot by shot. `get_counts_of_shots` counts them under the keys a simulation has:

```ruby
require 'qrace'

circuit = Qrace::QuantumCircuit.from_qasm('bit[2] c; c[0] = measure $0; c[1] = measure $1;')
measured = { 'c[0]' => [0, 1, 1], 'c[1]' => [0, 0, 1] }
p Qrace.get_counts_of_shots(circuit, measured)
```

The circuit is the one that ran, that of `transpile`.

## Running on a backend

A [backend](provider.md) is a quantum computer that takes circuits as jobs, through a server at any address:

```ruby,ignore
provider = Qrace::Provider.new('http://localhost:8012/api/v1', token: 'my-token')
backend = provider.get_backend('sim_2q')
job = backend.run(Qrace.transpile(circuit, backend.target).circuit, shots: 1000)
puts job.result.get_counts
```

| | |
|---|---|
| `Qrace::Provider.new(url, token:)` | The cloud, and a token from its page Tokens |
| `Qrace::Provider.with_key(url, client:, key_file:)` | [A runner itself](provider.md#straight-to-a-runner), with a private key it knows the public one of |
| `provider.for_user(user)` | The same runner for one of your own users |
| `provider.backends`, `provider.get_backend(name)` | The backends it knows, or the one of a name |
| `provider.job(job_id)` | A job that was sent before |
| `provider.projects`, `provider.requests` | Each `Project` [with the time left](provider.md#projects-and-their-time), and each `Request`, with the answer |
| `provider.create_time_request(project_id, qpu_seconds, reason)` | Asks for more time, and gives the request's id |
| `backend.name`, `version`, `description`, `num_qubits`, `online?`, `simulator?` | What the server said of it |
| `backend.target` | Its gates and couplings, asked of the server |
| `backend.run(circuits, shots: 1024, meas_level: 2, meas_return: nil, project_id: nil)` | Sends one circuit or an Array of them, as one job, [measured](provider.md#shots-points-and-signals) at level `2`, `1` or `0`, with a `meas_return` of `:single` or `:avg`. `project_id` is [the project](provider.md#projects-and-their-time) whose time it takes |
| `backend.booking_rules` | A `BookingRules`, with lengths in seconds: [what a booking may be](provider.md#bookings) |
| `backend.bookings`, `backend.my_bookings` | The bookings that have not ended, or your own, each a `Booking` |
| `backend.create_booking(starts_at, ends_at)`, `backend.change_booking(booking_id, starts_at, ends_at)`, `backend.cancel_booking(booking_id)` | Books the backend and gives the booking's id, moves the booking, or cancels it. The times are `Time`s |
| `job.job_id`, `job.status` | Its id, and how far it is: `:queued`, `:running`, `:done`, `:cancelled` or `:failed` |
| `Qrace::JobStatus.final?(status)` | Whether a job of the status has ended |
| `job.wait(timeout: nil)` | The status once it has ended, or `timeout` seconds are over |
| `job.result` | Waits for its end, and gives a `JobResult` |
| `job.data`, `job.save_data(path)` | Waits for its end, and gives [all that it measured](provider.md#the-data-of-a-job) as `JobData`, or saves it |
| `job.cancel` | Asks the backend to cancel it |
| `result.shots`, `result.get_counts(circuit = 0)` | How many times each circuit was run, and what one of them measured |
| `result.get_memory(circuit = 0)` | The bits of each shot, in the order they were run |
| `result.get_points(circuit = 0)` | At measurement levels 1 and 0, the points of each measured bit, as `Complex` numbers |
| `Qrace::JobData.read(path)` | The data of a job that `save_data` saved |
| `data.measurements` | Each `Measurement`: its `circuit`, `qubit`, `clbit`, `points`, and the `frequency` and `start` of a signal |

Ctrl-C ends a wait within a second or so, as `Timeout.timeout` does, and the job goes on. A server that is slow to
answer is waited for first.


## Errors

What the library refuses is raised as a `Qrace::Error`:

```ruby
require 'qrace'

begin
  Qrace::QuantumCircuit.from_qasm("qubit q;\nh q")
rescue Qrace::Error => e
  puts "#{e.line}:#{e.column}: #{e.message}"
end
```

`line` and `column` are where in a program the mistake is, from 1, and nil if it is in none. `kind` is `:invalid_input`,
`:unsupported`, `:connection_error`, of a connection that failed, `:timeout`, of a server that did not answer in time,
`:backend_error`, a failure that the server or the backend reports, such as a failed job, or `:internal_error`, a fault
of qrace's own.

A number the library has no room for, such as a qubit below 0, is a `RangeError`, and what is no whole number is no
qubit, but a `TypeError`. An option or a name that is not known is an `ArgumentError`.

## Memory

The library keeps circuits, states, observables and targets outside Ruby's own memory. Each is freed some time after
nothing uses it, so a short program need not close any. Ruby does not see how much memory they hold, though, and may be
in no hurry: a state of 20 qubits takes 16 MiB, and one of 28 takes 4 GiB. `close` frees one at once, which is worth it
where a loop makes large ones:

```ruby
require 'qrace'

(1..20).each do |num_qubits|
  circuit = Qrace::QuantumCircuit.new(num_qubits).h(0)
  state = Qrace.get_statevector(circuit)
  puts state.amplitude(0).real
  state.close
end
```

One that is closed is refused with an `IOError`.
