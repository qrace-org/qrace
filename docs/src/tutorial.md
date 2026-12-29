# A quantum computer on your laptop

In a quarter of an hour you draw a circuit, simulate it, start a backend with a simulated chip, send the circuit there as a
job, and calibrate a chip yourself. It takes no knowledge of physics, but `git`, Python 3.12 or later, and either a Mac with Apple
silicon or Linux with glibc 2.39 or newer, as Ubuntu 24.04 and Debian 13 have.

## 1. Install

**The packages are not published yet.** Until they are, build them from a copy of the repository, which takes
[Rust](https://rustup.rs), [CMake](https://cmake.org), a C compiler and [uv](https://docs.astral.sh/uv/), and add
`--find-links wheels` to the last line of the next block:

```text
tools/installed/build-wheels.sh wheels
```

Then:

```shell
python3 -m venv qrace-tutorial
. qrace-tutorial/bin/activate
pip install "qrace[all]"
```

This installs the libraries, the backend and the command `qrace`.

## 2. Draw and run a circuit

This circuit has two qubits. The gate `h` makes the first a coin in the air, and `cx` ties the second to it. Save it as
`bell.qasm`:

```qasm
OPENQASM 3.0;
include "stdgates.inc";

qubit[2] q;
bit[2] c;

h q[0];
cx q[0], q[1];
c = measure q;
```

Look at it, and run it a thousand times:

```shell
qrace draw bell.qasm
qrace run bell.qasm --shots 1000 --seed 7
```

```text
     ┌───┐     ┌─┐
q_0: ┤ H ├──■──┤M├───
     └───┘┌─┴─┐└╥┘┌─┐
q_1: ─────┤ X ├─╫─┤M├
          └───┘ ║ └╥┘
c: 2/═══════════╩══╩═
                0  1
1000 shots, seed 7
00  506  ████████████████████████████████████████
11  494  ███████████████████████████████████████
```

Each qubit alone is a fair coin, yet the two always agree: there is no `01` and no `10`. They are **entangled**.

## 3. Start a backend

So far a program worked out what a perfect quantum computer would do. A real one is a machine that others use too, behind a
server. Make one, with a simulated chip of two qubits:

```shell
qrace backend provision sim_2q --device sim_2q --folder .
```

The new folder `sim_2q` holds its settings, its chip and a key for you. Start it in another terminal, in the same folder
and with the same environment active:

```shell,background
qrace backend start --host 127.0.0.1 --env-file sim_2q/backend.env
```

`--host 127.0.0.1` keeps it to this computer.

## 4. Send it the circuit

Save this as `send.py`:

```python
from qrace import Provider, QuantumCircuit, transpile

backend = Provider.with_key("http://localhost:8010", "me", "sim_2q/client.key").get_backend("sim_2q")

circuit = QuantumCircuit(2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure_all()

fitted = transpile(circuit, backend.target()).circuit
print(fitted.draw())

job = backend.run(fitted, shots=1000)
print(job.result().get_counts())
```

```shell
python send.py
```

```text
              ░ ┌─────────┐┌─────────┐     ┌─────────┐                      »
    $0: ─|0>──░─┤ Rz(π/2) ├┤ Rx(π/2) ├──■──┤ Rz(π/2) ├──────────────────────»
              ░ ├─────────┤├─────────┤┌─┴─┐└┬───────┬┘┌─────────┐┌─────────┐»
    $1: ─|0>──░─┤ Rz(π/2) ├┤ Rx(π/2) ├┤ Z ├─┤ Rz(π) ├─┤ Rx(π/2) ├┤ Rz(π/2) ├»
              ░ └─────────┘└─────────┘└───┘ └───────┘ └─────────┘└─────────┘»
meas: 2/════════════════════════════════════════════════════════════════════»
«         ░ ┌─┐
«    $0: ─░─┤M├───
«         ░ └╥┘┌─┐
«    $1: ─░──╫─┤M├
«         ░  ║ └╥┘
«meas: 2/════╩══╩═
«            0  1

{'00': 473, '01': 15, '10': 19, '11': 493}
```

Two things changed on the way:

- **The circuit is another one.** This chip has no `h` and no `cx`. `transpile` wrote them with the gates it has.
- **There are a few `01` and `10`.** The simulated chip errs as a real one does: its qubits forget, and its readout is
  mistaken now and then.

What happened to the circuit between the two is in [How it works together](how-it-works.md#the-way-of-a-circuit).

## 5. Calibrate a chip

The backend's chip was calibrated for you. This one is not: its files say only roughly how its qubits are to be played. They
are in the repository, with a program that calibrates one qubit:

```shell
git clone --depth 1 https://github.com/qrace-org/qrace.git
python qrace/qrace-tuner/bindings/python/examples/tune_qubit.py
```

It starts the simulated chip and prints each step with what it found, and at the end the calibrated gates:

```text
resonator_spectroscopy: q06
  q06: A = 0.0100113, Qe = 19906.4, …, frequency = 6.50008e+09, …
qubit_01_spectroscopy: q06
  q06: amplitude = 0.002, frequency = 4.8e+09
rabi_oscillations: q06
  q06: amp180 = 0.475476, amplitude = 0.00478009, …
ramsey_correction: q06
  q06: frequency = 4.8e+09
…
defcal x $0 { play(q0_01, drag(0.4754757091102123, 56ns, 7.0ns, 0.0)); }
…
```

Each step uses what the one before it found. The first looks for the frequency at which the qubit's readout answers, the
next for the frequency of the qubit itself, and `rabi_oscillations` for how strong a pulse turns a 0 into a 1. The pages of
[the nodes](tuner/nodes/rabi-oscillations.md) explain each.

## Where to go next

- Stop the backend with Ctrl+C, and delete the folder to remove all that this page made.
- [Five small programs](sdk/tutorial.md) end with a search that needs one look where you would need three.
- [Running on a backend](sdk/running-on-a-backend.md) has step 4 in every language.
- [Deployment](backend/deployment.md) makes the backend a service, and [Configuration](backend/configuration.md) gives it
  real instruments.
- [The minimal backends](https://github.com/qrace-org/qrace/tree/main/qrace-tuner/examples/minimal-backend) show, in each
  of ten languages, how the libraries make a small backend together.
