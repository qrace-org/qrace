# Fitting a circuit to a device

A device has a few gates, and couples only some of its qubits. `transpile` gives a circuit that does what another
does with those gates on those qubits. It is Qiskit's `transpile`.

```rust
use qrace_sdk::{QuantumCircuit, Target, TranspileOptions, transpile};

let mut circuit = QuantumCircuit::new(3, 0)?;
circuit.h(0)?;
circuit.cx(0, 1)?;
circuit.cx(0, 2)?;
circuit.measure_all()?;
let target = Target::new(3, &[(0, 1), (1, 2)], &["rx", "ry", "rz", "cz"]);

let fitted = transpile(&circuit, &target, &TranspileOptions::default())?;
println!("{}", fitted.circuit.to_qasm());
```

The fitted circuit leaves the same state as the first but for a phase of the whole state, which nothing measures.
The same circuit, target and options always give the same one.

## The target

| Field | What it is |
|---|---|
| `qubits` | The numbers of its qubits. A number may be missing, as that of a qubit that is out of use. |
| `coupling_map` | The pairs of qubits a gate can be on. A pair is coupled both ways round. |
| `basis_gates` | Its gates, by their names in `stdgates.inc`, and `U` |

`Target::new(num_qubits, coupling_map, basis_gates)` has its qubits numbered from 0.

`Target::from_device_config(text)` reads a [device configuration of
qrace-control](https://github.com/chalmersnextlabs/qrace-control/blob/main/docs/src/reference/device-configuration.md), in
JSON or YAML:

- Qubit `n` is the element qrace-control plays `$n` on: `q<n>`, or the one `program_rules.qubits` names.
- Its gates are `rx`, `ry`, `rz` and `cz`, each a pulse or none. qrace-control makes the others of these.
- A qubit without a calibrated `rxy` or its frequency `f01`, and two qubits without a calibrated `cz` both ways
  round, are left out: qrace-control refuses a gate on them. Of several edges between two qubits, it is the one
  qrace-control plays that counts.
- An element that is no qubit, such as a coupler, is passed over.

A circuit is written in these of its gates, the first that it has:

- on one qubit, `rz` and `ry`, with `rx` where it saves an `rz`; `rz` and `rx`; `rz` and `sx`, with `x` for half
  a turn; or `U`;
- on two qubits, `cz` or `cx`. A target may have neither, for circuits that need none.

## What is given back

| Field | What it is |
|---|---|
| `circuit` | The circuit on the target's qubits, named as hardware qubits: `$3` is qubit 3 |
| `initial_layout` | The target's qubit that each qubit of the circuit starts on |
| `final_layout` | The one it is on at the end, which differs where qubits were swapped |

The circuit has the qubits up to the highest that a gate, a measurement or another instruction is on: a qubit
the circuit does nothing to may be in a layout and not in it. The bits keep their names and their numbers, so
the counts are read as those of the first circuit are.

An `if` on [what is measured](evaluation.md#what-depends-on-a-measurement) is fitted on both its sides. Each side
swaps its qubits back at its end, so that what comes after finds them in one place, whichever side was done.

qrace-control refuses to measure a qubit again after an `if` that read its first result and did nothing to it. A
`barrier q;` before the second measurement makes it wait for the `if`.

## Options

`optimization_level` says how much is done to make the circuit short. It is 2 unless told otherwise.

| Level | What is done |
|---|---|
| 0 | Each gate is rewritten by itself, and qubit `n` starts on the `n`th of the target |
| 1 | Qubits start where few swaps are needed. Gates on one qubit are merged, and an `rz` is moved past every `cz`, and left out before a measurement |
| 2 | What two qubits do in a row is rewritten with the fewest gates between them, three at most |
| 3 | More places to start on are tried |

A higher level is not a shorter circuit every time: the fewest gates are looked for, and not always found.

`initial_layout` places the qubits: `Some(vec![2, 0, 1])` starts qubit 0 on qubit 2 of the target.

`should_reset_qubits`, which is `true` unless told otherwise, starts the circuit with a `reset` of every qubit it
uses. A circuit is written as if its qubits start at 0, and simulated so. A device starts a shot with them as the
last shot left them: without the resets, an `x` that is measured gives 1 in every other shot only. qrace-control
plays a reset only on a qubit whose device configuration sets `reset.duration`.

A `barrier` keeps the gates before it apart from those after it, at every level.

## Refused

- `InvalidInput`: more qubits than the target has, a target with a qubit twice, a layout with a qubit twice or
  one the target lacks, and qubits that meet in the circuit and cannot be joined on the target. On a target of
  many separate groups that the circuit all but fills, the search for room can give up before it finds it.
- `Unsupported`: a `while`, an angle or an index that depends on a measurement; `cal` and `defcal`, whose gates
  are the pulses they give them; a gate with more than 64 controls; more than 10,000,000 gates; a target with a
  qubit numbered above 2047; and gates of a target that do not make every gate.

Every parameter needs a value first.

## Names

`transpile` returns a `FittedCircuit` with the layouts beside the circuit, where Qiskit returns the circuit with
its layout in it.
