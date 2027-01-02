# C++

The package builds, draws and simulates circuits in C++17, and fits them to a device. Its names are
Qiskit's, spelled as they are in Python: `measure_all`, `QuantumCircuit`.

> Every release has this package: [Installing](../../../../docs/src/installing.md) says how to get it.

```cpp
#include <iostream>

#include <qrace.hpp>

int main() {
    qrace::QuantumCircuit circuit(2, 2);
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.measure({0, 1}, {0, 1});
    std::cout << circuit.draw() << "\n";

    qrace::SimulationOptions options;
    options.shots = 1000;
    for (const auto& [bits, count] : qrace::simulate(circuit, options).get_counts()) {
        std::cout << bits << ": " << count << "\n";
    }

    std::cout << circuit.to_qasm();
}
```

It needs a compiler for C++17, on Linux with glibc 2.34 or later (x86_64 or arm64), as RHEL 9 has, or on macOS
(arm64).

A package can be made from the repository too, for the system it is made on, with Rust:

```bash
bindings/cpp/scripts/build-package.sh
```

That puts an archive in `bindings/cpp/packages`, and says its name. In it is one folder, with the headers, the shared
library and files for pkg-config and CMake. Unpack it where you keep such things, in a path without spaces, and name
its `lib/pkgconfig` to pkg-config:

```bash
export PKG_CONFIG_PATH=<the unpacked folder>/lib/pkgconfig
```

```bash
c++ -std=c++17 bell.cpp -o bell $(pkg-config --cflags --libs qrace)
```

With CMake, name the unpacked folder in `CMAKE_PREFIX_PATH`, as in
`cmake -B build -DCMAKE_PREFIX_PATH=<the unpacked folder>`, and link the target it finds:

```cmake
cmake_minimum_required(VERSION 3.16)
project(bell CXX)

find_package(qrace REQUIRED)
add_executable(bell bell.cpp)
target_link_libraries(bell PRIVATE qrace::qrace)
```

The program finds the library in the unpacked folder when it runs. The program above is
`bindings/cpp/examples/bell.cpp`.

### In a notebook

A Jupyter notebook, with a kernel for C++17, is told where the unpacked folder is before a cell has `#include <qrace.hpp>`. The
library ends in `.dylib` on macOS. With xeus-cling, that is a cell of its own:

```c++
#pragma cling add_include_path("<the unpacked folder>/include")
#pragma cling load("<the unpacked folder>/lib/libqrace_ffi.so")
```

With xeus-cpp, set `CPLUS_INCLUDE_PATH=<the unpacked folder>/include` before Jupyter is started, and load the library:

```c++
#include <CppInterOp/CppInterOp.h>
Cpp::LoadLibrary("<the unpacked folder>/lib/libqrace_ffi.so");
```

A circuit at the end of a cell is [shown as SVG](drawing.md#in-a-notebook) by xeus-cling. In xeus-cpp, include
`<xcpp/xdisplay.hpp>` and call `xcpp::display(circuit)`.

On Linux on arm64, take xeus-cpp, and add `"-mno-outline-atomics"` to the `argv` in the kernel's `kernel.json`, without which it
finds no atomic operations. xeus-cling 0.13 of conda-forge does not start there.

## Circuits

[Circuits](circuit.md) says what each method does. In C++ they are:

| | |
|---|---|
| `QuantumCircuit circuit(num_qubits, num_clbits)` | Each is 0 if left out |
| `QuantumCircuit::from_qasm(text)`, `QuantumCircuit::from_qasm_file(path)` | The circuit a program is |
| `h`, `x`, `y`, `z`, `s`, `sdg`, `t`, `tdg`, `sx`, `id`, `p`, `rx`, `ry`, `rz`, `u`, `cx`, `cy`, `cz`, `ch`, `cp`, `crx`, `cry`, `crz`, `cu`, `swap`, `ccx`, `cswap` | The gates, with [Qiskit's order of arguments](circuit.md#gates): `rz(phi, qubit)` |
| `append(name, angles, qubits)` | A gate by its name |
| `measure(qubits, clbits)` | A qubit into a bit, or a list of qubits into a list of bits |
| `measure_all()`, `reset(qubit)` | |
| `barrier({0, 1})`, `barrier()` | On these qubits, or on all of them |
| `delay(duration, qubits, unit)` | A qubit or a list of them, and `"ns"`, `"us"`, `"ms"` or `"s"` |
| `add_quantum_register(size, name)`, `add_classical_register(size, name)` | |
| `num_qubits()`, `num_clbits()`, `parameters()` | |
| `qregs()`, `cregs()` | A list of `Register`, each with a `name` and a `size` |
| `rx("2 * theta", 0)`, `append_expressions(name, angles, qubits)` | A gate whose angles are the text of expressions with [parameters in it](circuit.md#parameters) |
| `assign_parameters(values)` | A new circuit, with the values of a `std::map` |
| `compose(other, qubits, clbits)`, `inverse()`, `control(num_ctrl_qubits)`, `power(exponent)` | A new circuit, [made of others](circuit.md#circuits-of-circuits): `circuit.compose(other, {2, 0})`. One control is added if no number is given |
| `copy()`, `depth()`, `size()`, `to_qasm()` | |
| `count_ops()` | A `std::map` of names and numbers |
| `instructions()` | [What the circuit does](evaluation.md#instructions), each gate, measurement and wait: its `name`, `params`, `qubits` and `clbits`, and for an `if_else` a `condition`, an `if_block` and an `else_block` |
| `draw()`, `draw({100})` | The circuit as [text](drawing.md), in lines of 100 characters. -1 is one line, however long |
| `draw_svg(options)` | The circuit as SVG. `SvgOptions` has a `fold`, a `width`, a `scale` and a `theme`, `Theme::light` or `Theme::dark`. [A notebook](drawing.md#in-a-notebook) shows a circuit so |
| `draw_latex(options)` | The circuit as [LaTeX](drawing.md#as-latex), for a paper. `LatexOptions` has a `fold` |

A list of qubits is written `{0, 1}`, or is any container of whole numbers, such as a `std::vector<int>`. One qubit is
a list too. A `double` is no qubit: `rz(0, 0.5)`, whose arguments are the wrong way round, does not compile.

`format_qasm(text)` formats a program, and `convert_qasm2(text)` writes an OpenQASM 2 program as OpenQASM 3.

```cpp
#include <iostream>
#include <map>
#include <string>

#include <qrace.hpp>

int main() {
    const auto circuit = qrace::QuantumCircuit::from_qasm("input float theta; qubit q; rx(theta) q;");
    std::map<std::string, double> values;
    values["theta"] = 1.5;
    std::cout << circuit.assign_parameters(values).draw();
}
```

## Simulating

```cpp
#include <iostream>

#include <qrace.hpp>

int main() {
    qrace::QuantumCircuit circuit(2);
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.measure_all();

    qrace::Relaxation relaxation;
    relaxation.t1 = 50e-6;
    relaxation.t2 = 70e-6;
    relaxation.gate_seconds = 20e-9;
    qrace::NoiseModel noise;
    noise.depolarizing = 0.001;
    noise.relaxation = relaxation;

    qrace::SimulationOptions options;
    options.shots = 1000;
    options.seed = 7;
    options.noise = noise;
    const auto result = qrace::simulate(circuit, options);
    std::cout << result.get_counts().at("00") << "\n";
}
```

| Option | |
|---|---|
| `shots` | How many times the circuit is run: 1024 if left out |
| `seed` | What the random numbers start from. `result.seed()` is the one a run had |
| `max_qubits` | The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out |
| `noise` | A [noise model](simulator.md#noise): `bit_flip`, `phase_flip`, `depolarizing`, `depolarizing_two_qubit`, `depolarizing_pair`, `readout_0_as_1`, `readout_1_as_0`, `relaxation`, `local` |
| `noise->local` | The [noise of some gates or qubits](simulator.md#noise-of-some-gates-or-qubits): a vector of `LocalNoise{noise, "cx", {0, 1}}` |

`Counts` is a `std::map<std::string, std::int64_t>`. `draw_histogram_svg(counts, options)` draws one as an
[SVG chart](drawing.md#a-histogram-of-counts): that of a simulation, or any other.
`draw_histogram_of_runs_svg({{"ideal", ideal}, {"noisy", noisy}}, options)` compares up to 4 runs. `HistogramOptions` has a
`scale`, a `theme` and `should_show_probabilities`.

### In a program that does other work

`simulate`, `get_statevector`, `get_expectation_value`, `estimate_expectation_value`, `get_gradient` and `transpile` may
take long, and work until they are done. `std::async` puts one on another thread:

```cpp
#include <future>
#include <iostream>

#include <qrace.hpp>

int main() {
    qrace::QuantumCircuit circuit(1);
    circuit.h(0);
    circuit.measure_all();

    auto result = std::async(std::launch::async, [circuit] { return qrace::simulate(circuit); });
    circuit.x(0);  // The simulation has a copy.
    std::cout << result.get().shots() << "\n";
}
```

Any number of threads may use one object at the same time, as long as each calls `const` methods of it, or gives it to a
function that takes it as `const`. While one thread changes a circuit, no other may use it: give the other a copy. A
simulation cannot be stopped once it runs.

## States and observables

```cpp
#include <iostream>

#include <qrace.hpp>

int main() {
    qrace::QuantumCircuit circuit(2);
    circuit.h(0);
    circuit.cx(0, 1);

    const auto state = qrace::get_statevector(circuit);
    const auto observable = qrace::SparsePauliOp::from_list({{"ZZ", 1}, {"XX", 0.5}});
    for (const auto& [bits, probability] : state.probabilities_dict()) {
        std::cout << bits << ": " << probability << "\n";
    }
    std::cout << state.expectation_value(observable) << "\n";
}
```

| | |
|---|---|
| `get_statevector(circuit)` | The [state](observables.md#from-a-state) a circuit that measures nothing leaves |
| `Statevector::from_label(label)` | A [state](observables.md#from-a-label) with a letter a qubit, such as `+0` |
| `state.probabilities()` | A `std::vector<double>` |
| `state.amplitudes()`, `state.amplitude(index)` | A `std::vector<std::complex<double>>`, which takes as much memory again as the state, and one of them |
| `state.probabilities_dict()` | A `std::map` of the values that can be measured, for 20 qubits at most |
| `get_expectation_value(circuit, observable)` | What an observable is expected to measure of a circuit, with no state asked for: also of a [Clifford circuit](observables.md#from-a-circuit) on up to 10,000 qubits |
| `estimate_expectation_value(circuit, observable, options)` | What it is expected to measure [on noisy qubits](observables.md#on-noisy-qubits), or after what the circuit measures: the mean over the shots |
| `state.expectation_value(observable)`, `get_expectation_value_of_counts(counts, observable)` | What an observable is expected to measure |

### Gradients

`get_gradient` gives how fast the value of an observable grows with each parameter, for an optimizer that goes
downhill:

```cpp
#include <cstddef>
#include <iostream>
#include <map>
#include <string>

#include <qrace.hpp>

int main() {
    const auto energy = qrace::SparsePauliOp::from_list({{"ZZ", 1}, {"XI", 0.5}, {"IX", 0.5}});
    const auto ansatz = qrace::real_amplitudes(2, qrace::Entanglement::linear, 1);

    const auto names = ansatz.parameters();
    std::map<std::string, double> angles;
    for (const std::string& name : names) {
        angles[name] = 0.1;
    }
    for (int step = 0; step < 200; step++) {
        const auto gradient = qrace::get_gradient(ansatz, angles, energy);
        for (std::size_t index = 0; index < names.size(); index++) {
            angles[names[index]] -= 0.2 * gradient[index];
        }
    }
    std::cout << qrace::get_expectation_value(ansatz.assign_parameters(angles), energy) << "\n";
}
```

It is a `std::vector<double>` with a number a parameter, in the order of `circuit.parameters()`. Every parameter is
given a value. [Gradients](observables.md#gradients) says which circuits have one.

## Ready-made circuits

[Ready-made circuits](algorithms.md) says what each is for. In C++ each is a function that gives a `QuantumCircuit`:

```cpp
#include <iostream>

#include <qrace.hpp>

int main() {
    const auto oracle = qrace::grover_oracle({"10110"});
    const auto step = qrace::grover_operator(oracle);
    const int num_steps = qrace::optimal_num_iterations(1, 5);  // 1 value marked, of the 32 of 5 qubits

    qrace::QuantumCircuit start(5);
    for (int qubit = 0; qubit < 5; qubit++) {
        start.h(qubit);
    }
    const auto search = start.compose(step.power(num_steps));
    std::cout << qrace::get_statevector(search).probabilities_dict().at("10110") << "\n";
}
```

| | |
|---|---|
| `qft(num_qubits)`, `phase_estimation(num_evaluation_qubits, unitary)` | |
| `grover_oracle(marked_states)`, `grover_operator(oracle, state_preparation)` | The values are texts, as keys of counts. The search starts from every value alike if `state_preparation` is left out |
| `optimal_num_iterations(num_solutions, num_qubits)` | An `int` |
| `real_amplitudes(num_qubits, entanglement, reps)`, `efficient_su2(num_qubits, entanglement, reps)` | The entanglement is `Entanglement::reverse_linear`, as if left out, `linear`, `circular` or `full`. There are 3 `reps` if left out |
| `qaoa_ansatz(cost_operator, reps)` | The cost is a `SparsePauliOp`. There is 1 of `reps` if left out |
| `adder(num_state_qubits)`, `multiplier(num_state_qubits)` | |
| `prepare_state(amplitudes)` | A `std::vector<std::complex<double>>`, such as what `state.amplitudes()` gives |

## Fitting a circuit to a device

```cpp
#include <iostream>

#include <qrace.hpp>

int main() {
    qrace::QuantumCircuit circuit(3);
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.cx(0, 2);
    circuit.measure_all();

    const qrace::Target target(3, {{0, 1}, {1, 2}}, {"rx", "ry", "rz", "cz"});
    qrace::TranspileOptions options;
    options.optimization_level = 3;
    const auto fitted = qrace::transpile(circuit, target, options);
    std::cout << fitted.circuit.to_qasm();
    for (const int qubit : fitted.final_layout) {
        std::cout << qubit << " ";
    }
}
```

[Fitting a circuit to a device](transpiler.md) says what is done, and what is refused. In C++ it is:

| | |
|---|---|
| `Target target(num_qubits, coupling_map, basis_gates)` | A device of qubits numbered from 0 |
| `Target::from_device_config(text)` | The one a device configuration of qrace-control describes, in JSON or YAML |
| `target.qubits()`, `target.coupling_map()` | The numbers of its qubits, and the pairs of them a gate can be on |
| `transpile(circuit, target, options)` | The `circuit`, on hardware qubits, its `initial_layout` and its `final_layout` |

The options are `optimization_level`, from 0 to 3 and 2 if left out, `initial_layout`, a list of the target's qubits,
and `should_reset_qubits`, which is `true` if left out.

qrace-control [runs the fitted circuit](../running-on-hardware.md) and gives, for each bit, a 0 or a 1 for every
measurement into it, shot by shot. `get_counts_of_shots` counts them under the keys a simulation has:

```cpp
#include <iostream>
#include <map>
#include <string>
#include <vector>

#include <qrace.hpp>

int main() {
    const auto circuit =
        qrace::QuantumCircuit::from_qasm("bit[2] c; c[0] = measure $0; c[1] = measure $1;");
    std::map<std::string, std::vector<double>> measured;
    measured["c[0]"] = {0, 1, 1};
    measured["c[1]"] = {0, 0, 1};
    for (const auto& [bits, count] : qrace::get_counts_of_shots(circuit, measured)) {
        std::cout << bits << ": " << count << "\n";
    }
}
```

The circuit is the one that ran, that of `transpile`.

## Running on a backend

A [backend](provider.md) is a quantum computer that takes circuits as jobs, through a server at any address:

```cpp,ignore
const qrace::Provider provider("http://localhost:8012/api/v1", "my-token");
const auto backend = provider.get_backend("sim_2q");
qrace::RunOptions options;
options.shots = 1000;
const auto job = backend.run(qrace::transpile(circuit, backend.target()).circuit, options);
for (const auto& [bits, count] : job.result().get_counts()) {
    std::cout << bits << ": " << count << "\n";
}
```

| | |
|---|---|
| `Provider(url, token)` | The cloud, and a token from its page Tokens |
| `Provider::with_key(url, client, key_file)` | [A runner itself](provider.md#straight-to-a-runner), with a private key it knows the public one of |
| `provider.for_user(user)` | The same runner for one of your own users |
| `provider.backends()`, `provider.get_backend(name)` | The backends it knows, or the one of a name |
| `provider.job(job_id)` | A job that was sent before |
| `provider.projects()`, `provider.requests()` | Each `Project` [with the time left](provider.md#projects-and-their-time), and each `Request`, with the answer |
| `provider.create_time_request(project_id, qpu_seconds, reason)` | Asks for more time, and gives the request's id |
| `backend.name()`, `version()`, `description()`, `num_qubits()`, `is_online()`, `is_simulator()` | What the server said of it |
| `backend.target()` | Its gates and couplings, asked of the server |
| `backend.run(circuits, options)` | Sends one circuit or a `std::vector` of them as one `Job`, 1024 shots each unless the `RunOptions` say otherwise, [measured](provider.md#shots-points-and-signals) as their `meas_level` and `meas_return` say. The `project_id` is [the project](provider.md#projects-and-their-time) whose time it takes |
| `backend.booking_rules()` | A `BookingRules`: [what a booking may be](provider.md#bookings) |
| `backend.bookings()`, `backend.my_bookings()` | The bookings that have not ended, or your own, each a `Booking` |
| `backend.create_booking(starts_at, ends_at)`, `backend.change_booking(booking_id, starts_at, ends_at)`, `backend.cancel_booking(booking_id)` | Books the backend and gives the booking's id, moves the booking, or cancels it. The times are those of `std::chrono::system_clock` |
| `job.job_id()`, `job.status()` | Its id, and how far it is: a `JobStatus` |
| `is_final(status)` | Whether a job of the status has ended |
| `job.wait()`, `job.wait(timeout)` | The `JobStatus` once it has ended, or the `std::chrono` duration is over |
| `job.result()` | Waits for its end, and gives a `JobResult` |
| `job.data()`, `job.save_data(path)` | Waits for its end, and gives [all that it measured](provider.md#the-data-of-a-job) as `JobData`, or saves it |
| `job.cancel()` | Asks the backend to cancel it |
| `result.shots()`, `result.get_counts(circuit = 0)` | How many times each circuit was run, and what one of them measured |
| `result.get_memory(circuit = 0)` | The bits of each shot, in the order they were run |
| `result.get_points(circuit = 0)` | At measurement levels 1 and 0, the points of each measured bit, as `std::complex<double>` numbers |
| `JobData::read(path)` | The data of a job that `save_data` saved |
| `data.measurements()` | Each `Measurement`: its `circuit()`, `qubit()`, `clbit()`, `points()`, and the `frequency()` and `start()` of a signal |

`wait()` blocks until the job has ended: give it a timeout, and call it again, where the program has other things to see
to meanwhile.


## Errors

What the library refuses is thrown as a `qrace::Error`:

```cpp
#include <iostream>

#include <qrace.hpp>

int main() {
    try {
        qrace::QuantumCircuit::from_qasm("qubit q;\nh q");
    } catch (const qrace::Error& error) {
        std::cout << error.line() << ":" << error.column() << ": " << error.what() << "\n";
    }
}
```

`line()` and `column()` are where in a program the mistake is, from 1, and 0 if it is in none. `kind()` is
`ErrorKind::invalid_input`, `ErrorKind::unsupported`, `ErrorKind::connection_error`, of a connection that failed,
`ErrorKind::timeout`, of a server that did not answer in time, `ErrorKind::backend_error`, a failure that the server or
the backend reports, such as a failed job, or `ErrorKind::internal_error`, a fault of qrace's own.

An argument that is a mistake in the program that calls is a `std::invalid_argument`, whose message names it: a qubit
or a number of shots below 0, a number that does not fit, or a text with a zero character in it.

## Copies and memory

A `QuantumCircuit`, a `SparsePauliOp` and a `Target` are values, as a `std::vector` is: a copy is apart from what it was
copied from, and what one holds is given back when it is destroyed. Take a circuit as a `const QuantumCircuit&` where
no copy is needed.

A `Statevector` can be moved, and not copied: one of 20 qubits takes 16 MiB, and one of 28 takes 4 GiB. What was moved
from is not to be used but to be given another value: the library refuses it with an `Error`.
