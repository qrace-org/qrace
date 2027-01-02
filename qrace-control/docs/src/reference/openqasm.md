# OpenQASM 3

qrace-control reads a program in [OpenQASM 3](https://openqasm.com), converts it to a
[schedule](./schedule.md) of gates, and from there compiles it as any schedule. A program may say in
[OpenPulse](#calibrations) which pulses a gate is.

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
use qrace_control::compile;
use qrace_control::qblox::HardwareConfig;
use qrace_control::schedule::QuantumDevice;

let device = QuantumDevice::from_json_or_yaml(&device_text)?;
let hardware = HardwareConfig::from_json_or_yaml(&hardware_text)?;
let compiled = compile(&program, 1024, &device, &hardware)?;  // run 1024 times
```

`compile` is the four stages one after the other, each of which can be called alone:

| Stage | Rust | Gives |
| --- | --- | --- |
| Parse | `qrace_control::qasm::parse` | The syntax tree. |
| Convert | `qrace_control::schedule::convert_to_schedule` | A [schedule](./schedule.md) that is run once. Set its `repetitions`. |
| Compile to device | `qrace_control::schedule::compile_to_device` | A [timed schedule](./timed-schedule.md), with a [device configuration](./device-configuration.md). |
| Compile to hardware | `qrace_control::qblox::compile` | [Instructions](./qblox-compiler.md#compiled-instructions), with a hardware configuration. |

`compile_with` and `convert_to_schedule_with` also take the values of the program's
[inputs](#inputs) and the [files it includes](#included-files).

Every language has the same calls: see its page, such as [Python](./python.md), and the [C ABI](./c-abi.md).
`examples/run_program` in Rust, Python and Go compiles a program, runs it on a cluster and counts what each
bit measured.

An error found while a program is parsed or converted names its line and its column, both counted
from 1. One found later, such as a qubit the device configuration does not have, names the qubit:

```text
invalid input: line 9, column 1: there is no gate named 'hh'
```

The line and the column are also fields of the error, for a program that shows them its own way:
`position` in Rust, `line` and `column` in Python, `Line` and `Column` in Go,
`qrace_control_last_error_line()` and `qrace_control_last_error_column()` in C, and those that the page of each other
language names. A column counts characters, not bytes.
An error with no place in a program has none: `None` in Rust and Python, 0 in Go and C.

A program that does not make sense is `InvalidInput`; one that has what is not converted yet is
`Unsupported`.

## Qubits

A device's [`program_rules`](./device-configuration.md#program-rules), when the conversion is given
the device, change what a qubit is named, what gates become, which frames calibrations have and how
acquisitions are named. What this page says is what is done without them.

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
done. A qubit that a [`defcal`](#which-defcal-a-gate-is-done-by) resets or measures waits for the
frames of that `defcal` as well. A measurement into a bit also waits for what was last measured into
that bit, so that the values of a bit stay in the order they are written.

`barrier q;` makes its qubits wait for each other: what follows on any of them starts when all are
free. `barrier;` is on every qubit of the program. `delay[100ns] q;` holds its qubits that long, and
`delay[100ns];` every qubit. With no operand both are on every frame too.

In the schedule, a `reset` and a `measure` that no bit keeps name all their qubits in one operation;
a `measure` of a register into bits is a schedule of its own, named after its line and column. An operation that others are placed against has its position in the program as its `label`,
and is placed with `ref_op` and [`timing_constraints`](./schedule.md#placing-an-operation).

Compiled [as late as possible](./schedule.md#in-order), with `scheduling_strategy: alap`, each
statement is done as late as those after it on its qubits and bits let it: it ends as the next on
any of them starts, and each qubit's last ends with the circuit. The circuit is as long as it is as
soon as possible, and what is written stays in order on each qubit:

- A `barrier` lines its qubits up: no statement after it on one of them starts before all before it
  on any of them have ended.
- A mid-circuit `measure` ends as the next statement on its qubit or its bit starts; one with
  nothing after it ends with the circuit. An `if` on what is measured still starts 364 ns after the
  measurement at least.
- A `delay` keeps its length, and so does a `box`, in which what it holds goes as late as it can.
- The pulses of a `cal` or of the body of a `defcal` keep their times against each other: those
  that start together and those that follow one another in it move as one. A `defcal` holds its
  qubits and frames, as soon as possible or not; a `cal` holds each frame for what is on it.
- The qubits of a `measure` of a register into bits start together.

So that this can be told from the schedule, an operation of a `cal` or a `defcal` that is placed
against another of it names its own point, `ref_pt_new`, and so do those of a `measure` of a
register; one that starts when the first of the calibration does is placed against that one. A
conditional is placed against what it follows by `ref_op`. None of it changes a time as soon as
possible.

## Gates

The gates on one qubit of `stdgates.inc` and of `qelib1.inc`, the library of OpenQASM 2, and the
built-in `U`, are converted to the gates of the schedule. They are known whether or not the program
includes either file. Angles are radians in a program and degrees in a schedule.

| OpenQASM | Schedule |
| --- | --- |
| `x`, `y`, `z`, `h`, `s`, `sdg`, `t`, `tdg` | `X`, `Y`, `Z`, `H`, `S`, `SDagger`, `T`, `TDagger` |
| `sx` | `X90` |
| `sxdg` | `Rxy(-90, 0)` |
| `rx(θ)` | `Rxy(θ, 0)` |
| `ry(θ)` | `Rxy(θ, 90)` |
| `rz(λ)`, `p(λ)`, `phase(λ)`, `u1(λ)` | `Rz(λ)` |
| `U(θ, φ, λ)`, `u3(θ, φ, λ)`, `u(θ, φ, λ)` | `Rz(λ)`, then `Rxy(θ, 90)`, then `Rz(φ)` |
| `u2(φ, λ)` | `U(π/2, φ, λ)` |
| `id`, `i`, `u0(γ)` | Nothing. It takes no time: use `delay`. `i` is in neither gate file, so a program may define it. |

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

So are those that only `qelib1.inc` has:

| OpenQASM | Is |
| --- | --- |
| `cu1(λ) a, b;` | `cp(λ) a, b;` |
| `cu3(θ, φ, λ) a, b;` | `u3(θ, φ, λ)` on `b` if `a` is 1, with the phase Qiskit gives `u3`: `cu(θ, φ, λ, 0)`. |
| `csx a, b;`, `c3sqrtx a, b, c, d;` | `sx` on the last qubit if the others are 1. |
| `c3x a, b, c, d;`, `c4x a, b, c, d, e;` | `x` on the last qubit if the others are 1. |
| `rxx(θ) a, b;`, `rzz(θ) a, b;` | `exp(-i θ/2 X⊗X)` and `exp(-i θ/2 Z⊗Z)`: two `CNOT` with an `Rz` between them. |
| `rccx a, b, c;`, `rc3x a, b, c, d;` | A flip of the last qubit if the others are 1, with signs on some states that the flip does not have: three and six `CNOT`. |

A program that includes `stdgates.inc` and not `qelib1.inc` may define a gate of this table, as
programs that Qiskit writes do, and its definition is then the gate.

Each operand of a gate is one qubit, or several of a register. Registers of as many qubits are taken
qubit by qubit, and one qubit goes with each qubit of a register: `cx a, b;` with
`qubit a; qubit[2] b;` is `cx a, b[0]; cx a, b[1];`. Gates that share no qubit are done at the same
time. Every two qubits that a `CZ` or a `CNOT` is on need an
[edge](./device-configuration.md#edges) in the device configuration.

## Gate modifiers

| Modifier | Is |
| --- | --- |
| `inv @ g` | The gate that undoes `g`. Where that has a name it is that gate: `inv @ s` is `sdg`, `inv @ rx(θ)` is `rx(-θ)`. |
| `pow(k) @ g` | `g` done `k` times for a whole `k`, `3` or `3.0`, its inverse for a negative one. For any other `k`, the principal power: `pow(0.5) @ x` is `sx`, `pow(0.5) @ cx` a controlled `sx`. |
| `ctrl @ g`, `ctrl(n) @ g` | `g` done if the control qubits are 1. They come first among the qubits. |
| `negctrl @ g`, `negctrl(n) @ g` | `g` done if the control qubits are 0. |

Modifiers are read from the right, and the controls of the first are the first qubits:
`ctrl @ negctrl @ x a, b, c;` flips `c` if `a` is 1 and `b` is 0.

`ctrl @ x` is a `CNOT` and `ctrl @ z` a `CZ`. Any other gate on one qubit with one control is two
`CNOT`, rotations of the target and a `Rz` of the control. With more controls a gate is as many
`CNOT` as the square of their number, times some twelve: 18 for three, 58 for four, 146 for five,
734 for eight. No qubit that the gate is not on is used. A statement of more than 100,000 gates is
`Unsupported`: that is a gate with some forty controls.

The principal power of a gate has each of its phases, taken from -π to π, times the exponent. A
phase of half a turn is π, so the root of `z` is `s` however the `z` is written. An exponent is a
number as any other: `1/3` is 0, as a division of whole numbers is, and `1/3.0` a third. One
gate on one qubit, with or without controls, is one such gate to the power. Anything else, such as
`pow(0.5) @ swap` or a power of a gate that a `gate` defines, is worked out as a matrix on at most
5 qubits.

A matrix on two qubits is done as the fewest `CNOT` that do it but for a phase, with gates on one
qubit between them: its KAK (Cartan) decomposition. That is none if it is a gate on each qubit, one
if it is as far from that as a `CNOT` is, two for such as `pow(0.5) @ rxx(θ)`, and three at most, as
for `pow(0.5) @ swap`. A larger matrix, and one on two qubits with a further control, is done as
gates on one qubit with the other qubits as controls: correct, and not the fewest gates there are.
`ctrl @ pow(0.5) @ swap` is such a gate, and a gate that mixes every state of three qubits is some
two hundred `CNOT`.

What a statement is worked out as is made shorter where it can be: gates on one qubit that follow
one another are one `Rxy` and one `Rz`, and a `CNOT` or a `CZ` that is done twice is left out. So
`pow(0.5) @ x` is `Rxy(90, 0)`. Only what is worked out is touched: gates a program writes one
after the other, in a `gate` too, stay as they are written, and `pow(2) @ x` is two `X`. Under a
modifier they stay too: with `gate echo a { x a; x a; }`, `ctrl @ echo` is two `CNOT`.

Under a control the phase of a gate counts, and is what `stdgates.inc` gives it:
`ctrl @ rz(λ)` is not `ctrl @ p(λ)`, and `U(θ, φ, λ)` is as the specification of OpenQASM 3
defines it, with the phase `(θ + φ + λ)/2` more than the `u3` of OpenQASM 2. Some other importers
of OpenQASM 3 give `U` the phase of `u3`, and differ under a control. `u3` and `u` have the phase
of OpenQASM 2, so `ctrl @ u(θ, φ, λ)` is not `ctrl @ U(θ, φ, λ)`, and neither is `cu3(θ, φ, λ)`,
which has the phase Qiskit gives it. `ctrl @ gphase(λ) a;` is `p(λ) a;`.

## Gate definitions

```text
gate bell a, b { h a; cx a, b; }
gate turn(theta) a { rz(theta / 2) a; rx(theta) a; }

bell q[0], q[1];
ctrl @ turn(pi / 4) q[0], q[1];
```

A defined gate is the gates of its body, on the qubits it is given, and takes modifiers as any gate
does. Its body has gates, `gphase` and `barrier`, which does nothing there; its gates are those
defined before it. Its angles hide constants of the same name. It sees the constants of the program,
and not its variables or what a block it is used in declares.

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
| `barrier q;` | No operation: what follows on its qubits waits for all of them. A `Synchronize` in a program with a [stretch](#stretches) outside a box. |
| `nop`, `pragma`, annotations | Nothing. |
| `{ ... }`, `box { ... }` | The statements inside. |
| `box[100ns] { ... }`, `x[100ns] q;` | The statements inside, or the gate, as a schedule of that length. See [Boxes and gates of a given length](#boxes-and-gates-of-a-given-length). |
| `end;` | Nothing after it is done. |
| `include "stdgates.inc";`, `include "qelib1.inc";` | Nothing: the gates are known. |
| `include "mygates.inc";` | The statements of the file, which is given with the program. See [Included files](#included-files). |
| `input float theta;` | Declares a constant of the value the program is given. See [Inputs](#inputs). |
| `output bit[2] c;`, `output int n;` | Declares bits or a variable, whose value after a run is worked out for each repetition. See [Outputs](#outputs). |
| `qubit`, `qreg`, `bit`, `creg` | Declare qubits and bits. |
| `const` | Declares a constant of type `float`, `angle`, `int`, `uint`, `bool` or `duration`. One declared in a block ends with the block, and hides one of the same name outside it. |
| `int n = 3;`, `n += 1;` | Declares a variable, and gives it a value. See [Variables](#variables). |
| `array[float, 3] a = {0.1, 0.2, 0.3};` | Declares an array. See [Arrays](#arrays). |
| `let pair = q[0:1];` | Another name for qubits or bits. See [Aliases](#aliases). |
| `for int i in [0:3] { ... }` | The statements inside, once for each value, with `i` as a constant, or a [loop of the instrument](#sweeps). See [Loops and branches](#loops-and-branches). |
| `while (n < 3) { ... }` | The statements inside, for as long as the condition holds. |
| `if (n > 2) { ... } else { ... }` | The statements of the side the condition picks. |
| `switch (n) { case 0 { ... } default { ... } }` | The statements of the case that has the value. |
| `break;`, `continue;` | Leaves the loop, or the rest of its body this time. |
| `def name(...) { ... }`, `name(...);` | Defines a subroutine, and does its body. See [Subroutines](#subroutines). |

## Loops and branches

A `for`, a `while`, an `if` and a `switch` are worked out while the program is converted: the
schedule has the operations they come to, and no loop or branch of its own, but for a
[`for` that is a sweep](#sweeps).

```qasm
qubit[4] q;
bit[4] c;
for int i in [0:3] {
    if (i % 2 == 0) { x q[i]; }
    c[i] = measure q[i];
}
```

- A `for` runs over a range, `[start:end]` or `[start:step:end]`, of whole numbers and with its end
  among them, over a set, `{0.5, 1}`, or over an [array](#arrays). Its variable is a `float`, an `angle`, an `int`, a `uint`,
  a `bool` or a `duration`, and is a constant in the body.
- A `while` runs its body for as long as its condition holds, which it is asked before each run.
- A condition is true or false: `true`, `false`, a `bool`, and comparisons with `==`, `!=`, `<`,
  `<=`, `>` and `>=`, joined by `!`, `&&` and `||`. A number is not a condition: write `n != 0`.
- A `switch` is on a whole number. It does the statements of the case that has that number among
  its values, or those of its `default`, or nothing; it does not go on into the next case.
- `break` leaves the innermost loop, and `continue` the rest of its body this time. In a case of a
  `switch`, either is for the loop the `switch` is in.
- What a body declares ends with it. An `end` in a body ends the program.
- The bodies of the loops and the subroutines of a program are run at most 1,000,000 times in all,
  so a `while` that never ends is refused. Every operation of a schedule is kept in memory: a
  million gates are about 1 GB when the schedule is compiled for a device, and a million boxes
  some four times that.

What is measured is not known before the program is run. An `if` or a `switch` on bits that
qubits were measured into is [played by the cluster](#an-if-on-what-is-measured). A `while` on
them is `Unsupported`: a cluster does not loop on a result, so write each pass out, in an `if` on
what the pass before it measured. A value worked out of them is for [the outputs](#outputs) alone:
a gate, a delay, an index, a loop or a constant that takes one is `Unsupported`. A bit that was
[given a value](#bits) is known, and is worked out as a variable is.

### Sweeps

A `for` over a range is a [`LoopOperation`](./schedule.md#a-loop-the-instrument-runs) that the
instrument runs, if its passes are alike but for values that grow by as much from each pass to the
next:

```qasm
for int i in [0:100] {
    delay[i * 40ns + 20ns] $0;
    sx $0;
    c = measure $0;
    delay[200us] $0;
}
```

- What may step: the amplitude of a waveform, the frequency of `set_frequency` or
  `shift_frequency`, the angle of `shift_phase`, and the duration of a `delay`, as a calibration
  or a gate comes to them. They step as [the timed schedule does](./timed-schedule.md#parameters-that-step).
- The schedule, and its results, are those of the loop written out.
- It is written out if anything else differs between passes, a value does not step linearly, a
  delay is under 8 ns in a pass or steps by part of a nanosecond, a frequency steps by part of a
  quarter of a hertz, the passes are not done one after the other, or what a pass ends with takes no
  time, such as `rz`.
- It is also written out in a `box`, a gate with a duration or a calibration, in an `if` on what
  is measured, if it has a `break`, and if an `if` is on a bit that it measured.
- With the option `loop_strategy` `unrolled` every loop is written out. `qrace_control::compile` also
  writes them out if a loop is more than the [Qblox compiler](./qblox-compiler.md#parameters-in-registers)
  can do.

### An if on what is measured

An `if` on bits that were measured into is a
[`ConditionalOperation`](./schedule.md#conditional-playback): the cluster plays its statements only
if the condition holds.

```qasm
c = measure q;                              // q is two qubits, c two bits
if (c[0]) { x q[0]; } else { y q[0]; }
if (c[0] && c[1]) { z q[0]; }
```

A cluster plays on one of six things that its results make:

| The condition holds if | Written as | Operator |
| --- | --- | --- |
| any bit is 1 | `c[0]`, `c[0] == 1`, `c[0] \|\| c[1]`, `c`, `c != 0` | `or` |
| every bit is 0 | `!c[0]`, `c[0] == 0`, `!c[0] && !c[1]`, `c == 0` | `nor` |
| every bit is 1 | `c[0] && c[1]`, `c == 3` | `and` |
| any bit is 0 | `!c[0] \|\| !c[1]`, `c != 3`, `~c` | `nand` |
| two bits differ | `c[0] != c[1]`, `c[0] ^ c[1]` | `xor` |
| two bits are the same | `c[0] == c[1]` | `xnor` |

- The condition is written with `!`, `~`, `&&`, `||`, `&`, `|`, `^`, `==` and `!=`, on bits, on a
  register or a part of one, and on either cast to `bool`, `int`, `uint` or `bit`. What is known in
  it is worked out first: `c[0] && n == 0` is `c[0]` or never holds. A condition that holds
  whatever is measured is no conditional: its statements are done, or left out.
- `~` of a register turns each of its bits over, so `~c` holds if any bit is 0; of one bit and of
  a `bool` it is `!`. Of a register cast to `int` or `uint` it is `Unsupported`.
- A condition that is none of the six, as `c[0] && !c[1]` and `c == 1` of two bits are, is
  `Unsupported`. It is worked out part by part, so each part that `&&` and `||` join has to be one
  of the six with what it is joined to: `c[0] && (c[0] || c[1])` is `c[0]`, and
  `(c[0] && c[1]) || (!c[0] && !c[1])` is `c[0] == c[1]`, but
  `(c[0] && !c[1]) || (!c[0] && c[1])` is `Unsupported`; write `c[0] != c[1]`.
- An `else` is a second conditional, on the operator that holds when the first does not. It is
  played after the statements of the `if` would have been, not instead of them.
- An `if` in another is played on both conditions, when both together are one of the six:
  `if (c[0]) { x q[0]; if (c[1]) { y q[0]; } z q[0]; }` is three conditionals, on `c[0]`, on
  `c[0] && c[1]` and on `c[0]`. In `if (c[0] != c[1])`, an `if (c[0] || c[1])` is played on
  `c[0] != c[1]`, and an `if (c[0])` is `Unsupported`, as is the `else` of an inner `if (c[1])` in an
  `if (c[0])`. An inner one in a box or a gate with a duration is `Unsupported`.
- A `switch` is an `if` for each case, and one for its `default` on none of the cases. Of two bits
  with `case 0` and `case 3`, the `default` is played on `c[0] != c[1]`.
- A measurement sends its result under the name of the qubit, and a conditional starts 364 ns after
  what it waits for: the measurements, and the last operation on each qubit its statements are on.
- The `if` is on the last measurement of each qubit. If a qubit was measured again since the bit was
  measured into, it is `Unsupported`.
- The bits of a condition on several are measured at once, as `c = measure q;` does. The Qblox
  compiler refuses one on results acquired one after another, which those of qubits with two
  `acq_delay`s are too: a sequencer forgets what it counted when the next acquisition it plays on
  starts. It also refuses a bit that two qubits were measured into: a label is of one port and
  clock.
- Its statements are gates, delays, barriers, measurements, and loops and branches that are worked
  out while the program is converted. A value given to a variable declared outside a subroutine it
  calls, and an `end`, a `break`, a `continue` or a `return` that leaves it are `Unsupported`.
- A bit that is measured into in an `if` on what is measured is in the results, with NaN for a
  repetition that did not acquire it. An `if` on such a bit is `Unsupported`: in such a repetition
  the bit keeps the value it had, and a result to play on is
  [not acquired in a conditional](./qblox-compiler.md#not-supported-yet).
- A bit that was measured in a box or in a gate with a duration is played on after it, and in
  another: `box[2us] { c = measure q; } box[1us] { if (c) x q; }`. An `if` in a box, on a bit that
  was measured before it, starts at least 364 ns after the box does, which the duration of the box
  has to have room for.
- A bit that a calibration measured into is played on when it was captured as a 0 or a 1, by
  `capture_v2`: one that a `defcal measure` returns, under the name of the qubit, and one that is
  assigned to a bit, `c = capture_v2(frame, 300ns);`, under the port and the clock of its frame.
  Another capture is `Unsupported` in an `if`.
- Bits of which some were given a value are played on those that were measured into. With
  `c[1] = 1;`, `c == 3` is `c[0]`, `c == 2` is `!c[0]`, `c == 1` never holds, and `c` always does.
- A `reset` in it is longer than [a cluster plays on a result](./qblox-compiler.md#conditional-playback).

## Variables

```qasm
qubit q;
float theta = pi;
int turn = 0;
while (turn < 3) {
    rx(theta) q;
    theta /= 2;
    turn += 1;
}
```

A variable is a `float`, an `angle`, an `int`, a `uint`, a `bool` or a `duration`. It is declared
with a value or without one, and one without is given a value before it is read. A gate, a delay or
an index that names a variable takes the value it has by then.

- An assignment is `=`, or an operator and `=`: `+=`, `-=`, `*=`, `/=`, `%=`, `**=`, `&=`, `|=`,
  `^=`, `<<=` and `>>=`.
- A value is of the type of its variable. A `float` and an `angle` take any number. An `int` and a
  `uint` take a whole number that fits: `int n = 2.5;` and `int n = 2.0;` are refused, and
  `int n = int(2.5);` is 2. A
  whole number that goes past its bits is refused and does not wrap around: `uint n = 0; n -= 1;`
  is an error.
- A variable that is declared in a block ends with the block, and hides one of the same name
  outside it. One that is declared outside and given a value inside keeps that value.
- A gate definition, a calibration and a subroutine see the constants of the program and not its
  variables.

- A bit of an `int` or a `uint` is read and given a value by its index: `n[0]` is the lowest bit,
  and `n[-1]` the highest, which is the sign of an `int`. Several bits at once, `n[0:1]`, are
  `Unsupported`.

Variables of other types, such as `complex`, are `Unsupported`; for `stretch`, see
[Stretches](#stretches).

### Bits

```qasm
bit[4] c = "0101";      // c[0] is 1: the bit on the right is bit 0
bit flag = 1;
c[1] = flag;
if (c == 7) { x q; }    // worked out while the program is converted
c[0] = measure q;       // from here, c[0] is what is measured
```

A bit is what it was last given or what was last measured into it. One that was given a value is
known while the program is converted, as a variable is; one that a qubit was measured into is not.

- A bit takes 0, 1, `true`, `false` or another bit. A register takes a whole number that fits in its
  bits, a string of as many bits as it has, or as many other bits; a number is for 63 bits at most.
- A bit that is given another, `d = c;`, is what that one was, known or measured, and stays so when
  the other is given something else. One that is given a bit that was measured into is
  [played on](#an-if-on-what-is-measured) as that one is; the two are one result to a cluster, and
  the results have it under the bit that was measured into. What is worked out of a measured bit,
  `d = !c;`, is for [the outputs](#outputs): an `if` on such a bit is `Unsupported`.
- A bit is read as `true` or `false` and as the number 0 or 1, and a register or a part of one as a
  whole number that is not negative. A string of bits is read as the number it writes. `bit(value)`
  and `bit[n](value)` cast to them, from a whole number that fits: `bit(5)` and `bit[3](9)` are
  `InvalidInput`.
- A bit that was given no value and was not measured into has none: to read it, in an `if` too, is
  `InvalidInput`.
- Results hold what was measured into a bit. A bit that was only given a value is not in them, and
  a value given to a bit after a measurement into it does not change them.
- Bits that a block or a subroutine declares end with it, and are returned under their name, as bits
  of the program are: those of a block that is done again, under one name. Bits declared while
  others of their name are in use, as in a subroutine that calls itself, are returned under the name
  and a number, `c#2`.

## Arrays

```qasm
qubit q;
array[float, 5] amplitudes = {0.1, 0.2, 0.3, 0.4, 0.5};
array[int, 2, 3] grid = {{0, 1, 2}, {3, 4, 5}};
array[duration, 3] waits;

for float amplitude in amplitudes { rx(amplitude * pi) q; }
waits[0] = 20ns;
waits[1] = 2 * waits[0];
delay[waits[grid[0, 1]]] q;
```

An array has elements of one type, a `float`, an `angle`, an `int`, a `uint`, a `bool` or a
`duration`, in 1 to 7 dimensions and at most 65,536 in all. Like a variable, it is worked out while
the program is converted.

- It is declared with a list in braces for each dimension, with another array of its shape, or with
  nothing: an element has no value until it is given one.
- An element has an index for each dimension, `grid[1][2]` or `grid[1, 2]`, from 0, or from the end
  if it is negative: `amplitudes[-1]`. It is read and given a value as a variable is, with `=` and
  with an operator and `=`.
- `a = b;` gives an array all the elements of another of its shape.
- A part of an array is a range of a dimension, `amplitudes[1:3]`, a set of indexes of one,
  `amplitudes[{0, 4}]`, or what is left when other dimensions have an index, `grid[1]` or
  `grid[:, 0]`. An array is declared with a part of its shape, `array[int, 3] row = grid[1];`, and
  an array or a part is given one: `row = grid[0];`, `grid[1] = row;`, `grid[:, 0] = grid[:, 2];`.
  A part is no value on its own: `int n = grid[0];` is `InvalidInput`.
- A `for` runs over an array of one dimension, or over a part that has one: a range of it,
  `amplitudes[1:3]` or `amplitudes[0:2:4]`, or what is left when the other dimensions have an
  index, `grid[1]` or `grid[:, 0]`. It runs over the values the array has when it starts.
- `sizeof(grid)` is how many elements the first dimension has, and `sizeof(grid, 1)` the second.
- A subroutine takes an array as `readonly array[int, 3] a` or `mutable array[int, 3] a`, or with
  `#dim = 1` in place of the sizes for any array of that many dimensions. It is given the name of
  an array of that type and shape. What the body does to a `mutable` one is done to the array it
  was given, when the subroutine returns. A `float` and an `angle` are one type here, whatever
  their widths; an `int`, a `uint` and each width of them are types of their own.
- An array is declared at the top of a program, as the language has it: not in a branch, a loop, a
  `box` or a subroutine. One in a block on its own, `{ ... }`, or in a `case` ends with the
  block.
- A gate definition and a calibration do not see arrays, and neither does `sizeof` in them. A
  subroutine sees those it is given.
- A subroutine is given the name of an array, and not a part of one.

An array of `complex` or of bits is `Unsupported`.

## Aliases

```qasm
qubit[4] q;
bit[4] c;
let pair = q[1:2];
let ends = q[0] ++ q[3];
let out = c[{0, 3}];
cz pair[0], pair[1];
out = measure ends;
```

`let` gives another name to qubits or to bits: a qubit or a bit, a register, a part of a register,
or several of these joined by `++`. The alias is used as a register is, and what is measured into an
alias of bits is kept under the names of the bits themselves, `c[0]` and `c[3]` here. An alias of one
qubit or bit, `let first = q[0];`, takes no index. An alias has each qubit or bit once, joins qubits
with qubits and bits with bits, and ends with the block it is declared in.

## Subroutines

```qasm
def prepare(qubit q, angle theta) { reset q; rx(theta) q; }
def parity(qubit a, qubit b) -> bit { cx a, b; return measure b; }
def double(int n) -> int { return 2 * n; }

qubit[2] q;
bit c;
prepare(q[0], pi / 2);
int n = double(2);
c = parity(q[0], q[1]);
```

A subroutine is done where it is called: the schedule has the operations of its body, on the qubits
it is given, each time.

- An argument is a `float`, an `angle`, an `int`, a `uint`, a `bool` or a `duration`, a bit or a
  register of bits (`bit b`, `bit[2] r`), one qubit (`qubit q`), or a register of a size
  (`qubit[2] r`), which takes a register, a part of one or an alias of that size. A number is given
  as a copy: what the body does to it stays in the body.
- Bits are given as copies too, of [what they are](#bits): a value that a bit takes, or bits, known
  or measured. An `if` in the body on a bit that was given a measured one is played by the cluster.
- A subroutine sees its arguments, what its body declares, the constants of the program, hardware
  qubits, and the gates and subroutines defined before the call. It does not see the variables,
  the qubits or the bits of the program.
- `return value;` gives the call its value, as the type after `->`. A call is a statement of its
  own, `prepare(q[0], pi);`, or a value in an expression: `int n = double(2) + 1;`,
  `rx(double(1) * pi) q[double(0)];`, `while (double(n) < 8) { ... }`.
- The calls of an expression are done in the order they are written, before the expression is
  worked out, each time it is: the condition of a `while` calls again before every run. What is
  on the right of `&&` and `||` is not called when the left side decides.
- `return measure q;` in a subroutine that returns a `bit` measures into the bits the call is
  assigned to, `c = parity(q[0], q[1]);`, or into none if the call is a statement of its own.
- A subroutine that returns a `bit` or a `bit[n]` also returns a value that bits take, or bits:
  `return 1;`, `return b;`. Bits that are known are a value in an expression, `if (flag(n))`. Bits
  that were measured into are given to bits, `c = f(q);`, and the results have them under the bit
  that the body measured into.
- An error in the body of a subroutine, of a gate definition or of a calibration that is written in
  an [included file](#included-files) says where in the file, at the place that uses it:
  `line 5, column 4: in 'mygates.inc', line 3, column 25: division by zero`.
- A subroutine may call itself. Calls are at most 64 deep, and each counts as one run among the
  1,000,000 that the loops of a program have.

- A call is a value in a gate definition too, `gate g(t) a { rx(half(t)) a; }`, and in the size of
  a register, of a type or of an array: `qubit[count()] q;`. A gate whose definition calls is done
  gate by gate, so a power of it that is not a whole number is `Unsupported`.

These are `Unsupported`: a call in the size of an argument of a subroutine; a call that returns what
is measured as a value, `int n = parity(q[0], q[1]);`; and `extern`.

## Inputs

`input` declares a value that whoever compiles the program gives, by its name. It is a constant from
there on: a gate definition and a subroutine see it, and it is given no other value. One that is an
array is seen as [an array](#arrays) is: a subroutine takes it as an argument.

```
input angle theta;
input int count;
qubit q;
for int i in [1:count] { rx(theta) q; }
```

```rust
use qrace_control::schedule::{ConversionOptions, Input};

let mut options = ConversionOptions::default();
options.inputs.insert("theta".to_owned(), Input::Float(0.5));
options.inputs.insert("count".to_owned(), Input::Integer(3));
let compiled = qrace_control::compile_with(&program, 1024, &device, &hardware, &options)?;
```

- An input is a `float`, an `angle`, an `int`, a `uint`, a `bool` or a `duration`. A value is a
  whole number, a float, or true or false, and is checked as the value of a constant of that type
  is: `1.5` is not an `int`. A `duration` is a number of seconds.
- An input that is an array, `input array[int, 3] places;`, is given a list of its elements, with a
  list in it for each dimension after the first: `Input::Array`, `[3, 1, 2]` in JSON. Each element
  is checked as an input of the type is. It is [an array](#arrays) that is read and not changed.
- JSON does not tell `2.0` from `2`, so an `int` or a `uint` takes either. A whole number is at
  most 2^63 - 1.
- An `input` is declared at the top of a program or of a file it includes, not in a block: one in
  a block is `InvalidInput` whether or not the block is done, and so is an `include` in one.
- It is `InvalidInput` to give an input no value, and to give a value for an input the program
  does not declare. An input that is declared after the `end` of a program is still one of its
  inputs, also in a file that is included after it.
- The schedule has the operations the values come to. A program is compiled again for other values.

## Outputs

A cluster computes nothing, so what a program declares as `output` is worked out on the host after
a run, for each repetition, from the bits that were measured in it.

```qasm
qubit[3] q;
bit[3] c = measure q;
output int[8] ones;
ones = popcount(c);
output bool parity;
parity = bool(c[0] ^ c[1] ^ c[2]);
```

```rust
let results = cluster.get_results(instructions)?;
let outputs = qrace_control::compute_outputs(&program, &results, 1024, &options)?;
let ones = &outputs["ones"].values; // OutputValues::Int, one for each repetition
```

- An `output` is bits, a `bool`, an `int`, a `uint`, a `float`, an `angle` in radians, or an array
  of these. It is declared at the top of a program, and its value is the one it has at the end.
- `compute_outputs` takes the program, the results of all the clusters that ran it, the
  repetitions it was compiled for and the same [inputs](#inputs), and gives an `OutputResult` for
  each output by name: `kind`, `width` of an `int` or a `uint`, `shape` (empty for one value, the
  size of a register of bits, the dimensions of an array) and `values`, which are `Bool`, `Int` or
  `Float`, repetition by repetition, the elements of each in the order of their indexes and bit 0
  first.
- Variables, bits and elements of arrays may be worked out of measured bits, with operators, casts,
  [the functions](#angles-and-durations) and indexes that are known, and given to one another.
  What does not depend on a measurement is a constant, the same in every repetition. A bit that is
  measured into again gives each use of it what it held then.
- A value is what it would be if the program worked it out while it is converted: a whole number
  that does not fit its type, a division by zero and the like are `InvalidInput`, which names the
  repetition. A wrong type is refused when the program is converted.
- A bit of an output that was given no value and not measured into is 0. An output of another type,
  or an element of one, that was given no value is `InvalidInput`.
- The bits of each repetition are needed: a result that is averaged over them is `InvalidInput`.
- These are `Unsupported`: an assignment in an `if` on what is measured; an output that depends on
  a bit that was measured in one; a whole array, or a subroutine's return value, that is worked out
  of measured bits; and an index that is worked out of measured bits.
- Every bit that is measured into is in the results, whether or not it is an `output`.

## Included files

`include` of a file other than a gate library is the statements of that file, where it is included.
The library does not read files: the text of each is given with the program, by the name it is
included as.

```rust
options.includes.insert("mygates.inc".to_owned(), std::fs::read_to_string("mygates.inc")?);
```

- A file may include files, at most 64 deep, and may start with `OPENQASM 3;`. One that includes
  itself, directly or through another, is `InvalidInput`.
- A program and its files include files at most 100 times together. More is `Unsupported`.
- An `include` is at the top of a program or of a file, not in a block.
- What a file declares is declared in the program: a gate, a constant, a subroutine, a calibration.
  A file that is included twice declares everything twice, which is `InvalidInput`: there is no
  include guard, so a file that two others need is included once, by the program, before them.
- `stdgates.inc` and `qelib1.inc` are the gates the library knows: a text given under either name
  is not read.
- An error in a file is at the `include`, and says where in the file:
  `line 2, column 1: in 'mygates.inc', line 3, column 1: there is no gate named 'foo'`.
- It is `InvalidInput` to include a file that is not given. One that is given and not included is
  not read.

## Measured bits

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
measured. The bits of a register are separate results;
[`join_bits`](./qblox-compiler.md#the-bits-of-a-register) joins them into one number for each
repetition.

## Boxes and gates of a given length

```qasm
qubit[2] q;
box[100ns] { x q[0]; delay[20ns] q[0]; x q[0]; }
y[60ns] q[1];
```

A `box` with a duration is [a schedule inside the schedule](./schedule.md#a-schedule-inside-a-schedule)
that lasts as long as the box says, named after where it is: `box at line 2, column 1`. It starts
when every qubit it is on is free, its statements start at its start, and what follows on any of
its qubits waits for all of its length. It is on the qubits of its gates, delays and barriers, so a
`delay` or a `barrier` in it puts a qubit in it that has no gate there. A gate that is nothing,
such as `id` or `rz(0)`, is on its qubit too. A box of an included file is named with the file:
`box at line 2, column 1 of my.inc`.

A gate with a duration is a box of that length around the gate, named `gate at line 3, column 1`.
The gate is not stretched: it is as long as the device configuration makes it, and the rest of the
length is waited. So `id[100ns] q;` is a wait of 100 ns on `q`.

How long the gates take is known when the schedule is compiled for a device. A box or a gate that
is given less time than its operations take is `InvalidInput` there, and its message names the box:
`the schedule 'box at line 2, column 1' is given 30 ns and its operations take 80 ns`.

A box that is on no qubit, such as one with no statement in it, is nothing.

A gate with a duration in a gate definition is a box wherever the defined gate is used. Such a
definition is done gate by gate, so a power of it that is not a whole number is `Unsupported`.

### durationof

`durationof({ ... })` is how long the block takes, run on its own: the statements in it are not
done, and it changes nothing, not a frame or a bit. It is a `duration` like any other:
`const duration d = durationof({ x q; });`, `delay[d / 2] q;`, `for int i in [1:int(d / 4ns)]`. The
block has gates, delays, barriers, measurements, resets, boxes, `for` loops and calls.

How long a gate takes is what compiling the block for the device makes of it. `compile` has the
device. A program that is only converted, or whose [outputs](#outputs) are computed, is given it:
`ConversionOptions::device` in Rust, `device=` of `convert_to_schedule` and `compute_outputs` in
Python, `qrace_control_conversion_options_set_device` in C and `qasm.Options.Device` in Go. Without it a
block of pulses and delays is timed, and a gate that the device does is `Unsupported`.

### Stretches

```qasm
qubit[2] q;
stretch a;
box[200ns] {
    delay[a] q[0]; x q[0]; delay[a] q[0];   // x in the middle of the box
}
box {
    stretch b;
    delay[b] q[0]; x q[0];                  // ends with the longer line
    x q[1]; x q[1]; x q[1];
}
```

A `stretch` is a length that is solved so that lines end together: those of a box fill it, and those
outside a box meet where the program synchronizes. It is used in `delay`s, alone or in an expression of
known durations and factors: `delay[2 * a] q;`, `delay[a - durationof({ x q; }) / 2] q;`. A `duration`
or a `stretch` may be declared as such an expression, `stretch c = 20ns + a;`, which is then another name
for it.

#### In a box

The box is cut where all of its qubits are synchronized, by a `barrier` or a statement on all of
them. Between two cuts, the statements on the same qubits make a line, and every line with a
stretch in it fills its cut: in a box with a duration, what the other cuts leave of it, and in one
without, as long as the longest line. A line with no stretch is no longer than that. Stretches that
this does not decide are the same length where they are in one line, so their factors weigh them:
`delay[a] q; x q; delay[2 * b] q;` waits one part before the gate and two after it. A stretch has
one value in the whole program.

An instrument plays whole nanoseconds, and a stretch is not rounded to them: a delay of 113 1/3 ns
is refused by the compiler for the hardware, as any other is.

#### Outside a box

```qasm
qubit[2] q;
stretch a;
barrier q;
x q[0]; x q[0]; x q[0];
delay[a] q[1]; x q[1]; delay[2 * a] q[1]; x q[1]; delay[a] q[1];   // two echoes, spread evenly
barrier q;
```

Outside a box, a line is what is on a qubit between two synchronizations of it: a `barrier`, a statement
on it and other qubits, such as a `cz`, or the start or the end of the program. These are solved when the
schedule is compiled for a device, once every gate has its length: converting makes a
[`StretchDelay`](./schedule.md#what-is-worked-out-when-compiling) of each such delay and a `Synchronize`
of each point where lines meet, and needs no device. A synchronization is as soon as every line into it
allows with nothing waited for a stretch, and every line with a stretch ends exactly there. Stretches that
this does not decide are the same length where they are in one line. A stretch that a box solved has that
length outside it, and its line ends at the synchronization too. A program with such a stretch has its
loops written out.

#### What is refused

- a stretch as the duration of a box or a gate, in a calibration, or given a new value: these are not
  converted yet;
- a box whose statements between two cuts are on qubits that only partly agree, such as
  `cz q[0], q[1];` beside a `delay` on `q[0]` alone in a box of three qubits;
- stretches that more than one choice of lengths would fit, such as different ones on both sides of a
  cut in a box with a duration;
- lengths that do not fit: a negative stretch or delay, or lines that cannot end together
  (`InvalidInput`);
- in a box: an `if` on what is measured, a frame or a bit that different qubits of it use, a `cal`, and a
  box without a duration that has a stretch in another with one, and a fourth box with a stretch
  inside three;
- outside a box: a delay with a stretch in an `if` on what is measured, or in a `durationof`, and delays
  with a stretch side by side on two frames of a qubit between two synchronizations.

### The unit dt

`dt` is the time step of the hardware, which a program does not say. It is given with the program,
in seconds, as `time_step`: see [Python](./python.md), [Go](./go.md) and the
[C ABI](./c-abi.md), and `ConversionOptions` in Rust. `delay[25dt] q;` with a time step of 4 ns
is `delay[100ns] q;`. A program that uses `dt` and is given no time step is `Unsupported`, and a
time step that is not above 0 is `InvalidInput`.

A duration in `dt` is rounded to the attosecond, so that 25 steps of 4 ns are the number written
`100ns`. Sums of such durations are then not always equal to the last bit: `3dt + 4dt == 7dt` may
be false. One that is too long for a number is `InvalidInput`.

## Angles and durations

The argument of a gate, the size of a register, an index, a duration and the value of a constant or
a variable are expressions:

- numbers, `pi` or `π`, `tau` or `τ`, `euler` or `ℇ`, and the constants and variables the program
  declares. Those six names are the language's: nothing a program declares has one of them;
- `+`, `-`, `*`, `/`, `%` and `**`. As in C, dividing two whole numbers gives a whole number: `1/2` is
  0, and `pi/2` or `1.0/2` is not. `%` and `mod` take whole numbers;
- `sin`, `cos`, `tan`, `arcsin`, `arccos`, `arctan`, `exp`, `log`, `sqrt`, `floor`, `ceiling`, `mod`,
  `popcount`;
- `float(...)`, `angle(...)`, `int(...)` and `uint(...)` of a number. A cast to a whole number drops
  the fraction, as in C;
- durations, which add and subtract, and multiply and divide by a number;
- `&`, `|`, `^`, `<<`, `>>` and `~` of whole numbers, and `&`, `|` and `^` of two bools. A shift is by
  0 to 63 bits, and one that goes past the bits of a whole number is refused. `~` is of the 64 bits
  of a whole number with a sign, so `~0` is -1, whatever the width of the variable it is from;
- `true` and `false`, comparisons, and `!`, `&&` and `||`. As in C, the right side of `&&` and `||`
  is not looked at when the left side decides. `bool(...)` of a number is whether it is not 0, and
  `int(...)` of a `bool` is 0 or 1.

A whole number is at most 2^63 - 1. A result that is infinite or not a number is refused, and so is
an angle too large to be written in degrees, which is from about 3e306 rad.

An `int[8]` or a `uint[8]` takes a value that fits in its bits, and a `uint` one that is not negative.
The widths of `float` and `angle` are not applied: both are 64-bit floats.

## Calibrations

A program that calibrates its own gates says so in OpenPulse: in `cal` blocks, which are done where
they stand, and in `defcal`s, each of which is the pulses of one gate. What is in them becomes
[pulse-level operations](./schedule.md#pulse-level-operations) of the schedule.

```qasm
OPENQASM 3;
defcalgrammar "openpulse";

cal {
    port q0_mw;
    port q0_res;
    frame q0_01 = newframe(q0_mw, 5.1e9, 0.0);
    frame q0_ro = newframe(q0_res, 7.2e9, 0.0);
    @qrace.clock q0.ro
    frame q0_acquire = newframe(q0_res, 7.2e9, 0.0);
}

defcal x $0 {
    play(q0_01, drag(0.4, 20ns, 5ns, 1e-10));
}

defcal measure $0 -> bit {
    play(q0_ro, constant(0.2, 300ns));
    delay[100ns] q0_acquire;
    return capture_v2(q0_acquire, 200ns);
}

qubit q;
bit c;
x q;
c = measure q;
```

`examples/data/calibrated.qasm` is this program; `examples/run_program` runs it. The only grammar is
`"openpulse"`, and a program need not name it.

### Ports and frames

A frame is a port and a clock of qblox-scheduler, and the hardware configuration says which output
they are, as for any schedule. Their names come from the names in the program:

| In the program | Name | Rule |
| --- | --- | --- |
| `port q0_mw;` | Port `q0:mw` | The last `_` inside the name is the `:`. |
| `frame q0_01 = newframe(...)` | Clock `q0.01` | The last `_` inside the name is the `.`. |
| `@qrace.port feedline`, then `port p;` | Port `feedline` | The annotation gives the name. |
| `@qrace.clock q0.ro`, then `frame f = ...` | Clock `q0.ro` | The annotation gives the name. |

A name with no `_` inside it is used as it is. An `extern port` is refused, as the reference parser
refuses it: a port is declared `port name;`. `@qrace.port` is before the declaration of a port
and `@qrace.clock` before that of a frame; either anywhere else in a calibration, and any other
annotation that starts with `@qrace`, is refused.

`newframe(port, frequency, phase)` gives the clock its frequency, in hertz, and shifts it to the
phase. Frames may share a clock, as one that plays a readout tone and one that acquires it do; they
are then made with one frequency and one phase, and a shift of either is a shift of both. Without
the annotation the two are two clocks, and a cluster gives each a sequencer of its own.

A frame is busy as a qubit is: what is on one frame is done one after the other, and two frames do
not wait for each other, also when they share a port and a clock. So a pulse and a capture overlap
when they are on two frames.

### Waveforms

| OpenPulse | Schedule |
| --- | --- |
| `constant(amplitude, duration)` | `SquarePulse` |
| `gaussian(amplitude, duration, sigma)` | `GaussPulse` |
| `drag(amplitude, duration, sigma, beta)` | `DRAGPulse` |
| `{0.1, 0.2, ...}` in a `waveform` declaration | `NumericalPulse`: a sample for each nanosecond. |
| `sine(amplitude, duration, frequency, phase)` | `NumericalPulse` of `amplitude * sin(2π * frequency * t + phase)`. |
| `sech(amplitude, duration, sigma)` | `NumericalPulse` of `amplitude / cosh((t - duration/2) / sigma)`. |
| `gaussian_square(amplitude, duration, square_width, sigma)` | `NumericalPulse` that is flat for `square_width` in its middle, and rises before it and falls after it as a Gaussian of `sigma`. |
| `sum(first, second)` | `NumericalPulse`: the two waveforms added, sample by sample. |
| `mix(first, second)` | `NumericalPulse`: the two waveforms multiplied, sample by sample. |
| `scale(waveform, factor)` | The waveform with its amplitude times the factor. |
| `phase_shift(waveform, angle)` | The waveform turned by the angle. |

An amplitude is a part of full scale, between -1 and 1, and may be complex: `0.2 + 0.1im`. `beta` is
in seconds, as in qblox-scheduler: the other quadrature is the derivative of the Gaussian times it.
A Qblox cluster plays nothing shorter than 4 ns.

A waveform that is worked out sample by sample has a sample for each nanosecond, at `t` = 0 ns,
1 ns and so on from its start. It lasts a whole number of nanoseconds, and at most 1 ms. The two
waveforms of a `sum` or a `mix` are as long as each other. A `gaussian` or a `drag` in one is sampled
as a cluster plays it: its ends are moved to zero.

- The `NumericalPulse` of the schedule has its last sample twice, at the start and at the end of the
  last nanosecond, so that the sample is held for all of it. A cluster is given one sample for each
  nanosecond.
- A sample each nanosecond is 1 GS/s: a `sine` above 500 MHz is the samples of a lower frequency.
- All such waveforms of a program have at most 16,000,000 samples together, each one counted every
  time it is worked out: more is `InvalidInput`. A sequencer of a cluster stores 16,384 samples, so a
  long waveform that converts is refused when the program is compiled for a cluster.
- An amplitude beyond full scale, of a waveform or of what a scale makes of it, is refused when the
  program is compiled for a cluster too.

### What is done on a frame

| OpenPulse | Schedule |
| --- | --- |
| `play(frame, waveform);` | The pulse of the waveform. |
| `shift_phase(frame, angle);` | `ShiftClockPhase` |
| `set_phase(frame, angle);` | `SetClockPhase`, which compiling for a device makes the `ShiftClockPhase` from the phase the clock has by then. The carrier runs on. |
| `set_frequency(frame, hertz);` | `SetClockFrequency` |
| `shift_frequency(frame, hertz);` | `SetClockFrequency` to what the clock has by then, plus the shift. |
| `set_scale(frame, factor);` | What is played on the frame after it has its amplitude times the factor. |
| `shift_scale(frame, change);` | The same, with the scale the frame has by then plus the change. |
| `get_frequency(frame)` | The frequency the clock of the frame has by then, in hertz. |
| `get_phase(frame)` | The phase the clock of the frame has by then, in radians. See below. |
| `get_scale(frame)` | The scale the frame has by then: 1 until it is set. |
| `delay[100ns] frame;` | `IdlePulse` that holds the frames it names. It may name qubits too. |
| `barrier frame;` | What follows on the frames and qubits it names waits for all of them. |

The phase a clock has by then counts every shift before it: those of the calibrations, and those of
the gates that the device configuration does by a shift, such as an `rz` with no `defcal` and the
corrections of a `cz`. "Before it" is by when each is done, not by where it is written: a
`set_phase` at the start of a schedule counts no gate that is done later, wherever the gate is in
the program. A phase that is set to what the clock already has, or to a whole turn from it, is left
out, and a shift is the shorter way round.

#### get_phase

`get_phase(frame)` is the phase its clock has by then, in radians from 0 to a turn: the phase the
frame was made with, and every `shift_phase` and `set_phase` since. It is read while the program is
converted where only one frame changes the phase of the clock: it is then a number like any other.

Where a gate that the device configuration does shifts or resets the clock (a virtual Z such as `rz` or
`h`, a `cz`, a `measure` for the readout clock), anywhere in the program, or where a second frame changes
it, the phase is known only once the schedule is timed. It is then read when compiling for a device,
[in the order of time](./schedule.md#what-is-worked-out-when-compiling), as a `set_phase` is done:
`barrier f, $0;` orders a frame after a gate. Such a phase is what `shift_phase` and `set_phase` take,
added to, taken from, and multiplied and divided by known numbers, and a `float` or an `angle` may be
declared from it for them:

```qasm
rz(pi / 2) $0;
cal {
    barrier f, $0;
    float a = get_phase(f);
    shift_phase(f, pi - a / 2);
}
```

Its other uses are `Unsupported`: in a waveform, an angle of a gate, a condition, a duration, a frequency,
a scale, a new value of a variable, or an argument of a subroutine or of a gate. So is reading it, or
putting it on a frame, in an `if` on what is measured. A clock that an `if` on what is measured changes on a
frame is `Unsupported` for `get_phase`, and one that a gate in such an `if` shifts is `InvalidInput` when
compiled, as its phase depends on what is measured.

#### Scales

The scale of a frame is of the frame, not of its clock: two frames on one clock have a scale each.
A scale stays until it is set again: one that the body of a `defcal` sets is there after the gate,
in later gates and calibrations. It is of what is played, not of the weights of a capture.
`get_phase`, `get_frequency` and `get_scale` are read in a statement of a `cal` or of the body of a `defcal`.

### What else a calibration has

A `cal` and the body of a `defcal` have what a program has everywhere: gates, `measure`, `reset`,
`delay`, `barrier`, `box`, `if`, `for`, `while`, `switch`, `let` of qubits, constants, variables, and
calls of subroutines. A subroutine that a calibration calls plays on frames as the calibration does;
called from anywhere else, `play` and the like are refused in it. A block on its own, `{ ... }`, is
not a statement of a calibration in the grammar of OpenPulse, and neither is a `gate`, a `cal` or a
`defcal`: the parser refuses them as `InvalidInput`.

```qasm
cal {
    int steps = 4;
    for int step in [1:steps] {
        play(q0_01, constant(0.1 * step, 20ns));
    }
}
```

- A gate in a calibration is done by its `defcal` where it has one, so a `defcal` may be made of
  others. One that comes to itself is refused 64 deep.
- A calibration names a hardware qubit, `$0`, whatever the program declares; the body of a `defcal`
  also has its qubits under the names the `defcal` gives them.
- What a `cal` declares, every calibration after it sees, and nothing else does: the program does
  not. A later `cal` sees a variable as it is by then and may change it; the body of a `defcal` sees
  it as a constant of the value it has where the gate is used.
- A `cal` sees the constants of the program and not its variables, as a gate definition does. A
  name is declared once in a program, in a `cal` or outside.
- A subroutine or a gate definition that a calibration uses sees what a `cal` declared, as a
  constant of the value it has by then. Used from the program, it does not.
- What the body of a `defcal` declares ends with the body, and is new each time the gate is used. A
  port, a frame or a waveform that is declared in a block ends with the block.
- An array that a `cal` declares is seen as its variables are: a later `cal` reads and changes it,
  and the body of a `defcal`, and a subroutine or a gate definition that a calibration uses, read it
  as it is where the gate is used and do not change it.
- Bits that a `cal` declares are seen in every calibration after it, which may give them a value
  and measure into them, and not by the program. A bit that is measured into is in the results.
- `let` gives a port, a frame or a waveform another name, until the block or the body it is in
  ends: `let drive = q0_01;`. One at the top of a `cal` stays for the calibrations after it, as
  what the `cal` declares does. A frame under two names is one frame: what is played on one waits for
  what is on the other, and they have one scale. Outside a calibration it is `InvalidInput`.

A cluster does one thing at a time on a port and clock, and the next 4 ns later or more. Nothing
is put in for this: the program writes the `delay`, and one that does not is refused when it is
compiled for a cluster, with the port and the clock and no line.

- After a pulse or a capture shorter than 4 ns, the program has a `delay` up to 4 ns from where it
  starts: `play(q0_01, constant(0.1, 3ns)); delay[1ns] q0_01;`.
- The frequency of a frame is set at most once in 4 ns, so there is a `delay[4ns]` or more between
  two of `set_frequency` and `shift_frequency`. Shifts of the phase at one instant are added up.

### Captures

| OpenPulse | Schedule |
| --- | --- |
| `capture_v1(frame, duration)` | `IQIntegration` over the duration. |
| `capture_v1(frame, waveform)` | `IQIntegration` with the waveform as the weights of both quadratures. The waveform is real and a `constant` or a list of samples. |
| `capture_v2(frame, duration)` | `ThresholdedIQIntegration`: a 0 or a 1. |
| `capture_v2(frame, duration, rotation, threshold)` | The same, turned by the rotation, in radians, and compared with the threshold. The rotation is kept as 0° to 360°. |
| `capture_v3(frame, duration)` | `Trace` |

What a capture acquires is kept under a label, as [a bit](#measured-bits) is: the bit it is assigned to,
`c = capture_v2(...);`, a bit of the calibration that is declared with it,
`bit b = capture_v2(...);`, or the bit of the measurement when a `defcal measure` returns it. A `measure`
with no bit keeps it under the name of the qubit, `q0`, averaged over the repetitions as a `measure`
with no bit is without a `defcal`: one value for each time the qubit is measured. Every other capture
keeps each repetition. A capture that is kept nowhere is refused, in
a `defcal measure` too: what is measured is what the body returns, and a `defcal measure` whose body
returns no capture is refused where a qubit is measured by it.

`capture`, `capture_v0` and `capture_v4` are `Unsupported`.

### Which defcal a gate is done by

A gate, a `measure` or a `reset` is done by the body of a `defcal` of that name that is for its
qubits and its angles:

- `$0` in a `defcal` is the element `q0`: the hardware qubit `$0` of a program, and the first qubit
  a program declares. A name, `defcal x q { ... }`, is any qubit.
- An argument with a type, `defcal rz(angle theta) $0`, is any value of that type, and the body uses
  it as a constant. The type is a `float`, an `angle`, an `int`, a `uint`, a `bool` or a `duration`:
  `defcal wait(duration d) $0`. A whole number is one however the gate writes it: `g(2.0)` fits
  `int n`. An argument that is a value, `defcal rx(pi) $0`, is that angle only: a number, not `true`
  or a duration, and `rx(-pi)` is another angle, which that `defcal` is not for.
- Of several that fit, the one that names the most hardware qubits is used, then the one that names
  the most values, then the one written last.

A gate on a register is done qubit by qubit: by a `defcal` where one fits, and as the device
configuration says where none does. A gate that only a `defcal` gives a meaning, such as one named
`bump`, is refused on qubits no `defcal` of it is for.

A `defcal` is one unit, as a gate is: it starts when its qubits and the frames its body names are
free, and holds them all, the frames it plays little on too, until the last of them is done. The same
statements in a `cal` hold each frame for what is on it alone. Its body is converted where the gate
is used, so one that is never used is never refused. Nothing of a body is done after its `return`.

A `defcal` is for the gates written after it: a gate before it is done as the device configuration
says.

A gate in the body of a `gate` is done by its `defcal` too: a gate that a `gate` defines is done gate
by gate of its body when one of them, or one of theirs, has a `defcal`.

A gate with a modifier is done by a `defcal` where it is another gate by name:

| Gate | Done by the `defcal` of |
| --- | --- |
| `inv @ g`, for `g` one of `id`, `i`, `u0`, `x`, `y`, `z`, `h`, `cx`, `cy`, `cz`, `ch`, `swap`, `ccx`, `cswap`, `c3x`, `c4x`, `rccx` | `g` |
| `inv @ g(θ)`, for `g` one of `rx`, `ry`, `rz`, `p`, `phase`, `u1`, `cp`, `cphase`, `cu1`, `crx`, `cry`, `crz`, `rxx`, `rzz` | `g(-θ)` |
| `inv @ s`, `inv @ sdg`, `inv @ t`, `inv @ tdg`, `inv @ sx`, `inv @ sxdg` | `sdg`, `s`, `tdg`, `t`, `sxdg`, `sx` |
| `ctrl @ g`, for `g` one of `x`, `y`, `z`, `h`, `p`, `phase`, `u1`, `rx`, `ry`, `rz`, `sx`, `cx`, `ccx`, `c3x`, `swap` | `cx`, `cy`, `cz`, `ch`, `cp`, `cphase`, `cu1`, `crx`, `cry`, `crz`, `csx`, `ccx`, `c3x`, `c4x`, `cswap` |
| `pow(k) @ g`, for a whole `k` | `g`, done `k` times; the gate `inv @ g` is, for a negative `k`. At most 10,000 times. |

Modifiers are taken one after the other, so `ctrl @ inv @ rz(θ)` is done by the `defcal` of
`crz(-θ)`. A gate that a `gate` defines has its modifiers on each gate of its body: `inv @ g` is the
gates of the body undone, the last one first, `ctrl @ g` each of them controlled, and `pow(k) @ g`
the body `k` times. Any other gate with a modifier, such as `negctrl @ x` or `pow(0.5) @ x`, and one whose gate by name has no `defcal` for its qubits, is worked out as
[without calibrations](#gate-modifiers) and done as the device configuration says: a `defcal x`
says what `x` is, and not what `negctrl @ x` is.

### Not converted in a calibration

These are `Unsupported`: a subroutine that is defined in a calibration; `input` and `include`;
a `cal` in a block; and a `defcal` that returns what is not a capture.

An `extern` of a built-in function, such as `extern gaussian(complex, duration, duration) ->
waveform;` or `extern capture_v1(frame, duration) -> bit;` in a `cal` block, changes nothing if it has as many
arguments as the function takes; an `extern` of anything else is `Unsupported`.

## Limits

A program nests at most 64 levels deep, all of these counted together: the body of a block, a loop,
a branch, a case, a box, a subroutine, a calibration or a `durationof`; an included file; a gate
definition that is done; a gate that is given a duration; and a call that is given to another call.
A deeper one is refused with [`too_deep`](./errors.md), so that no program can overflow the stack:
so a subroutine that calls itself in an `if` in a `for` does so 21 times, though calls alone may be
64 deep, and each `else if` of a chain is a level. `inspect_program` counts blocks and included
files so.

The deepest program that is accepted is parsed and converted in less than 1 MiB of stack in a debug
build and 256 KiB in a release build: half of what a secondary thread of macOS has.

Converting takes at most 10 000 000 steps, so that no program takes it for ever: a step is a
statement or a pass of a loop that is converted, a gate that a definition comes to, or a qubit or a
value that one of these is on. A program that needs more is refused with
[`too_much_work`](./errors.md). Boxes whose [stretches](#stretches) are solved are inside one
another at most 3 deep; a box with no delay by a stretch in it, but in boxes with a duration, is
not one of them.

## Not converted yet

These are `Unsupported`:

- `pow` with an exponent that is not a whole number, of gates on more than 5 qubits;
- `for`, `while`, `if` and `switch` in a gate definition;
- a `while` on what is measured, a `for` over bits, and an `if` or a `switch` on what is measured
  that [a cluster does not play on](#an-if-on-what-is-measured);
- `extern` of a function that is not built in, and [some of OpenPulse](#not-converted-in-a-calibration);
- an `output` of a `duration` or a `complex`, [some of what outputs take](#outputs), and
  [some of what subroutines do](#subroutines);
- variables that are not a `float`, an `angle`, an `int`, a `uint`, a `bool` or a `duration`;
- a constant, a variable or an alias of a block that has the name of a qubit, a bit or an alias
  outside it;
- [some uses of `stretch`](#stretches) and [of `get_phase`](#get_phase);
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
also what is not converted yet.

A tree is written back as text with `to_string`, as are a statement and an expression of it: a
statement a line, the statements of a block four spaces deeper, and parentheses only where the
precedence of operators needs them. A tree that `parse` gave is written as a program that parses to
the same tree, spans aside. A tree keeps no comments, so none are written, and a number is written in
base 10 however the program had it.

`qasm::format` writes the text of a program anew in the same way, and keeps its comments. A comment
on a line of its own stays on one, above the statement it was above. One beside a statement stays
beside it, and one within a statement goes to the end of its line. Of the blank lines between two
statements, one is kept. An `else` with no statement is left out, unless its braces hold a comment.

```rust
let tree = qrace_control::qasm::parse("qubit q;h q;")?;
assert_eq!(tree.to_string(), "qubit q;\nh q;\n");
```

`qasm::parse_partly` reads a text that is still being written. It gives the tree of the statements that parse, and for
each of the others where it is and what is wrong with it. The body of a calibration is one of them as a whole.

In a calibration the keyword of an annotation ends at its first dot, as the reference has it:
`@qrace.clock q0.ro` is the keyword `qrace` and the command `.clock q0.ro` there, and the
keyword `qrace.clock` and the command `q0.ro` anywhere else.

- A whole number is at most 2^64 - 1, and a float is 64 bits.
- Statements and expressions nest at most 64 deep. Every operator in a row of them is a level, as
  it is in the tree: a sum of more than about 60 terms is refused, and can be split over constants.
  A statement with a block, such as an `if` or a `box`, is two levels: they nest 31 deep.
- A byte order mark at the start of a program is skipped.
