# A quantum computer on your laptop

In a quarter of an hour you draw a circuit, simulate it, play it as pulses on a simulated chip, and calibrate a chip
yourself. It takes no knowledge of physics, but `git`, Python 3.10 or later, and either a Mac with Apple
silicon or Linux with glibc 2.34 or later, as Ubuntu 22.04 and Debian 12 have.

## 1. Install

```shell
python3 -m venv qrace-tutorial
. qrace-tutorial/bin/activate
pip install "qrace[all]"
```

This installs the libraries and the command `qrace`.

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

## 3. Run it on a chip

So far a program worked out what a perfect quantum computer would do. A real one is a chip that is played with microwave
pulses, by instruments that also listen to its answers. qrace has both simulated, so you need neither. The files that describe
such a chip are in the repository:

```shell
git clone --depth 1 https://github.com/qrace-org/qrace.git
```

Save this as `chip.py`:

```python
from pathlib import Path

from qrace import QuantumCircuit, Target, control, get_counts_of_shots, transpile
from qrace.control.qblox import Cluster, HardwareConfig
from qrace.twin import Chip, Twin, Wiring

FILES = Path("qrace/qrace-sdk/examples/twin")

circuit = QuantumCircuit(2, 2).h(0).cx(0, 1).measure([0, 1], [0, 1])

# Write the circuit with the gates that the chip has.
target = Target.from_device_config((FILES / "device.json").read_text())
fitted = transpile(circuit, target).circuit
print(fitted.draw())

# Compile it to pulses.
device = control.DeviceConfig.from_file(FILES / "device.json")
hardware = HardwareConfig.from_file(FILES / "hardware.json")
compiled = control.compile(fitted.to_qasm(), device, hardware, repetitions=1000)
instructions = compiled.clusters["cluster"]

# Play them on the simulated chip.
chip = Chip.from_file(FILES / "chip.toml")
wiring = Wiring.from_file(FILES / "wiring.toml")
with Twin.start(chip, wiring) as twin, Cluster.connect(twin.cluster_address) as cluster:
    cluster.prepare(instructions)
    cluster.start(instructions)
    cluster.wait_done(instructions)
    results = cluster.get_results(instructions)

measured = {bit: result.values for bit, result in results.items()}
print("On the chip:", get_counts_of_shots(fitted, measured))
```

```shell
python chip.py
```

```text
           ░ ┌───────┐┌─────────┐     ┌─┐
 $0: ─|0>──░─┤ Rz(π) ├┤ Ry(π/2) ├──■──┤M├───────────────────────
           ░ ├───────┤├─────────┤┌─┴─┐└╥┘┌───────┐┌─────────┐┌─┐
 $1: ─|0>──░─┤ Rz(π) ├┤ Ry(π/2) ├┤ Z ├─╫─┤ Rz(π) ├┤ Ry(π/2) ├┤M├
           ░ └───────┘└─────────┘└───┘ ║ └───────┘└─────────┘└╥┘
c: 2/══════════════════════════════════╩══════════════════════╩═
                                       0                      1

On the chip: {'00': 523, '01': 5, '10': 22, '11': 450}
```

Two things changed on the way:

- **The circuit is another one.** This chip has no `h` and no `cx`. `transpile` wrote them with the gates it has.
- **There are a few `01` and `10`.** The simulated chip errs as a real one does: its qubits forget, and its readout is
  mistaken now and then.

What happened to the circuit between the two is in [How it works together](how-it-works.md#the-way-of-a-circuit).

## 4. Calibrate a chip

That chip was calibrated for you. The next one is not: its files say only roughly how its qubits are to be played. This
program, from the repository too, calibrates one of them:

```shell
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

- [Five small programs](sdk/tutorial.md) end with a search that needs one look where you would need three.
- [Running on hardware](sdk/running-on-hardware.md) has step 3 in every language.
- [Running on a backend](sdk/running-on-a-backend.md) sends a circuit to a quantum computer that others use too.
- [qrace-cloud](https://qrace-org.github.io/qrace-cloud/latest/tutorial.html) makes your chip, or the simulated one, a
  quantum computer that others send jobs to.
- [The minimal backends](https://github.com/qrace-org/qrace/tree/main/qrace-tuner/examples/minimal-backend) show, in each
  of ten languages, how the libraries make a small backend together.
