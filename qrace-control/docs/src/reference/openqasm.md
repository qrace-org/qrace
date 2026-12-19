# OpenQASM 3

rfqontrol reads a program in [OpenQASM 3](https://openqasm.com), converts it to a
[schedule](./schedule.md) of gates, and from there compiles it as any schedule.

```qasm
OPENQASM 3;
include "stdgates.inc";

qubit q;
bit c;

reset q;
h q;
c = measure q;
```

```rust
use rfqontrol::compile;
use rfqontrol::qblox::HardwareConfig;
use rfqontrol::schedule::QuantumDevice;

let device = QuantumDevice::from_json_or_yaml(&device_text)?;
let hardware = HardwareConfig::from_json_or_yaml(&hardware_text)?;
let compiled = compile(&program, 1024, &device, &hardware)?;  // run 1024 times
```

`compile` is the four stages one after the other, each of which can be called alone:

| Stage | Rust | Gives |
| --- | --- | --- |
| Parse | `rfqontrol::qasm::parse` | The syntax tree. |
| Convert | `rfqontrol::schedule::convert_to_schedule` | A [schedule](./schedule.md) that is run once. Set its `repetitions`. |
| Compile to device | `rfqontrol::schedule::compile_to_device` | A [timed schedule](./timed-schedule.md), with a [device configuration](./device-configuration.md). |
| Compile to hardware | `rfqontrol::qblox::compile` | [Instructions](./qblox-compiler.md#compiled-instructions), with a hardware configuration. |

The same calls are in [Python](./python.md), [Go](./go.md) and the [C ABI](./c-abi.md).
`examples/run_program` in each language compiles a program, runs it on a cluster and counts what each
bit measured.

An error found while a program is parsed or converted names its line and its column, both counted
from 1. One found later, such as a qubit the device configuration does not have, names the qubit:

```text
invalid input: line 9, column 1: there is no gate named 'hh'
```

A program that does not make sense is `InvalidInput`; one that has what is not converted yet is
`Unsupported`.

## Qubits

Qubits are numbered from 0 in the order they are declared, and qubit `n` is the element `q<n>` of the
device configuration. A hardware qubit `$n` is the element `q<n>` too.

```qasm
qubit[2] a;   // a[0] is q0, a[1] is q1
qubit b;      // b is q2
```

A program has declared qubits or hardware qubits, not both. A register has 1 to 65,536 qubits or
bits, and qubits are declared outside every block.

A gate, `reset` or `measure` takes one qubit, or several of one register: all of it (`a`), one
(`a[1]`, `a[-1]` for the last), a range with both ends included (`a[0:1]`, `a[0:2:4]` with the step in
the middle) or a set (`a[{0, 2}]`).

## What is done when

A statement starts as soon as every qubit and bit it is on is free, so statements on different qubits
are done at the same time:

```text
x q[0]; x q[0];   // one after the other
x q[1];           // at the start, with the first x on q[0]
cz q[0], q[1];    // when both are done
```

A gate on a register is the gate on each of its qubits, and a gate on two registers the gate on each
pair: they do not wait for each other. A `reset` or a `measure` of a register is one unit: it starts
when all its qubits are free, is done on all at the same time, and holds them all until the last is
done. A measurement into a bit also waits for what was last measured into that bit, so that the
values of a bit stay in the order they are written.

`barrier q;` makes its qubits wait for each other: what follows on any of them starts when all are
free. `barrier;` is on every qubit of the program. `delay[100ns] q;` holds its qubits that long, and
`delay[100ns];` every qubit.

In the schedule, a `reset` and a `measure` that no bit keeps name all their qubits in one operation;
a `measure` of a register into bits is a schedule of its own, named after its line and column. An operation that others are placed against has its position in the program as its `label`,
and is placed with `ref_op` and [`timing_constraints`](./schedule.md#placing-an-operation).

## Gates

The gates on one qubit of `stdgates.inc`, and the built-in `U`, are converted to the gates of the
schedule. They are known whether or not the program includes `stdgates.inc`. Angles are radians in a
program and degrees in a schedule.

| OpenQASM | Schedule |
| --- | --- |
| `x`, `y`, `z`, `h`, `s`, `sdg`, `t`, `tdg` | `X`, `Y`, `Z`, `H`, `S`, `SDagger`, `T`, `TDagger` |
| `sx` | `X90` |
| `rx(θ)` | `Rxy(θ, 0)` |
| `ry(θ)` | `Rxy(θ, 90)` |
| `rz(λ)`, `p(λ)`, `phase(λ)`, `u1(λ)` | `Rz(λ)` |
| `U(θ, φ, λ)`, `u3(θ, φ, λ)` | `Rz(λ)`, then `Rxy(θ, 90)`, then `Rz(φ)` |
| `u2(φ, λ)` | `U(π/2, φ, λ)` |
| `id` | Nothing. It takes no time: use `delay`. |

A gate is what OpenQASM says it is but for a global phase, which nothing measures. A rotation by a
whole number of turns is left out, so `U(0, 0, λ)` is one `Rz`. `gphase` does nothing.

Two gates on two qubits are gates of the schedule, the control first:

| OpenQASM | Schedule |
| --- | --- |
| `cz a, b;` | `CZ` with `qC` `a` and `qT` `b` |
| `cx a, b;`, `CX a, b;` | `CNOT` with `qC` `a` and `qT` `b` |

The other gates on several qubits of `stdgates.inc` are made of these and of gates on one qubit:
`cy`, `ch`, `cp`, `cphase`, `crx`, `cry`, `crz`, `cu`, `swap`, `ccx` and `cswap`. A `swap` is three
`CNOT`, a `ccx` six, and a controlled rotation two with rotations of the target between them.

Each operand of a gate is one qubit, or several of a register. Registers of as many qubits are taken
qubit by qubit, and one qubit goes with each qubit of a register: `cx a, b;` with
`qubit a; qubit[2] b;` is `cx a, b[0]; cx a, b[1];`. Gates that share no qubit are done at the same
time. Every two qubits that a `CZ` or a `CNOT` is on need an
[edge](./device-configuration.md#edges) in the device configuration.

## Gate modifiers

| Modifier | Is |
| --- | --- |
| `inv @ g` | The gate that undoes `g`. Where that has a name it is that gate: `inv @ s` is `sdg`, `inv @ rx(θ)` is `rx(-θ)`. |
| `pow(k) @ g` | `g` done `k` times for a whole `k`, its inverse for a negative one. For any other `k`, the principal power, of a gate that is on one qubit, with or without controls: `pow(0.5) @ x` is `sx`, `pow(0.5) @ cx` a controlled `sx`. |
| `ctrl @ g`, `ctrl(n) @ g` | `g` done if the control qubits are 1. They come first among the qubits. |
| `negctrl @ g`, `negctrl(n) @ g` | `g` done if the control qubits are 0. |

Modifiers are read from the right, and the controls of the first are the first qubits:
`ctrl @ negctrl @ x a, b, c;` flips `c` if `a` is 1 and `b` is 0.

`ctrl @ x` is a `CNOT` and `ctrl @ z` a `CZ`. Any other gate on one qubit with one control is two
`CNOT`, rotations of the target and a `Rz` of the control. Each control more makes it some three
times as long. Under a control the phase of a gate counts, and is what `stdgates.inc` gives it:
`ctrl @ rz(λ)` is not `ctrl @ p(λ)`, and `U(θ, φ, λ)` has the phase `θ/2` more than the `u3` of
OpenQASM 2. `ctrl @ gphase(λ) a;` is `p(λ) a;`.

## Gate definitions

```text
gate bell a, b { h a; cx a, b; }
gate turn(theta) a { rz(theta / 2) a; rx(theta) a; }

bell q[0], q[1];
ctrl @ turn(pi / 4) q[0], q[1];
```

A defined gate is the gates of its body, on the qubits it is given, and takes modifiers as any gate
does. Its body has gates, `gphase` and `barrier`, which does nothing there; its gates are those
defined before it. Its angles hide constants of the same name, and of constants it sees those of the
program, not those of a block it is used in.

A program that does not include `stdgates.inc` may define a gate the file has, such as `h`, and its
definition is then the gate. `U` cannot be defined.

One statement becomes at most 100,000 gates; definitions use one another at most 64 deep, and a gate
has at most 64 modifiers.

## Other statements

| OpenQASM | Schedule |
| --- | --- |
| `reset q;` | `Reset` |
| `delay[100ns] q;` | An `IdlePulse` of that length, which holds the qubits it names, or every qubit if it names none. The units are `ns`, `us` or `µs` (the micro sign, U+00B5), `ms` and `s`. A Qblox cluster takes whole nanoseconds; the compiler for the hardware checks that, and its error names the operation, not the line. |
| `c = measure q;`, `measure q -> c;`, `bit c = measure q;` | `Measure`, kept under the name of the bit. |
| `measure q;` | `Measure` that no bit keeps: averaged, under the label of the device configuration. |
| `barrier q;` | No operation: what follows on its qubits waits for all of them. |
| `nop`, `pragma`, annotations | Nothing. |
| `{ ... }`, `box { ... }` | The statements inside. |
| `end;` | Nothing after it is done. |
| `include "stdgates.inc";`, `include "qelib1.inc";` | Nothing. No other file is read. |
| `qubit`, `qreg`, `bit`, `creg` | Declare qubits and bits. |
| `const` | Declares a constant of type `float`, `angle`, `int`, `uint` or `duration`. One declared in a block ends with the block, and hides one of the same name outside it. |

## Bits

A measurement into a bit is a `Measure` with the protocol `ThresholdedIQIntegration` that keeps every
repetition. Its label is the name of the bit: `c`, or `c[0]` in a register. So
[the results](./qblox-compiler.md#results) of a run have, under each bit that was measured into, a 0
or a 1 for every repetition, in order.

```qasm
bit[2] c;
c[0] = measure q;    // results["c[0]"]
```

The 0 or 1 is which side of `measure.acq_threshold` the measurement fell on, after it was turned by
`measure.acq_rotation`: both are in the device configuration.

A bit that is measured into twice has two values for every repetition, in the order they were
measured. The bits of a register are separate results; rfqontrol does not join them into a number.

## Angles and durations

The argument of a gate, the size of a register, an index and a duration are expressions of constants:

- numbers, `pi` or `π`, `tau` or `τ`, `euler` or `ℇ`, and constants the program declares;
- `+`, `-`, `*`, `/`, `%` and `**`. As in C, dividing two whole numbers gives a whole number: `1/2` is
  0, and `pi/2` or `1.0/2` is not;
- `sin`, `cos`, `tan`, `arcsin`, `arccos`, `arctan`, `exp`, `log`, `sqrt`, `floor`, `ceiling`, `mod`;
- `float(...)`, `angle(...)`, `int(...)` and `uint(...)` of a number. A cast to a whole number drops
  the fraction, as in C;
- durations, which add and subtract, and multiply and divide by a number.

A whole number is at most 2^63 - 1. A result that is infinite or not a number is refused, and so is
an angle too large to be written in degrees, which is from about 3e306 rad.

An `int[8]` or a `uint[8]` takes a value that fits in its bits, and a `uint` one that is not negative.
The widths of `float` and `angle` are not applied: both are 64-bit floats.

## Not converted yet

These are `Unsupported`:

- `pow` with an exponent that is not a whole number, of gates that are not one gate on one qubit,
  such as `pow(0.5) @ swap`;
- `for`, `while` and `if` in a gate definition;
- `cal`, `defcal`, `defcalgrammar` and `extern`;
- `if`, `for`, `while`, `switch`, subroutines, `input`, `output`, assignments, `let`, variables
  other than bits, and bits declared in a block;
- a `box` or a gate with a duration, `stretch`, and the unit `dt`;
- an `include` of any other file;
- versions of OpenQASM other than 3.0 and 3.1.

## The syntax tree

`parse` gives the tree that `openqasm3`, the reference parser in Python, gives for the same program:
the same nodes, with the same fields. As JSON, a node is an object with its type under `node` and
where it is under `span`:

```json
{"node": "QuantumGate", "span": {"start_line": 9, "start_column": 0, "end_line": 9, "end_column": 3},
 "annotations": [], "modifiers": [], "name": {"span": {...}, "name": "h"}, "arguments": [],
 "qubits": [{"span": {...}, "name": "q"}], "duration": null}
```

In a span, lines count from 1 and columns from 0, as in the reference. A span ends at the last
character of its node; the reference ends it at the first character of the node's last token, so the
two agree on where a node starts and not always on where it ends. The parser reads all of OpenQASM 3,
also what is not converted yet; the bodies of `cal` and `defcal` are kept as text.

- A whole number is at most 2^64 - 1, and a float is 64 bits.
- Statements and expressions nest at most 64 deep. Every operator in a row of them is a level, as
  it is in the tree: a sum of more than about 60 terms is refused, and can be split over constants.
- A byte order mark at the start of a program is skipped.
