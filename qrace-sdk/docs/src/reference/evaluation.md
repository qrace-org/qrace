# What a program comes to

Before a circuit is simulated or drawn, its program is evaluated: `qrace::evaluator::evaluate` gives the
gates, measurements, resets, barriers and delays it does and the bits it sets, in order, on qubits and bits
that are numbered.

```rust
let program = qrace_control::qasm::parse("qubit[2] q; for int i in [0:1] { h q[i]; }")?;
let evaluation = qrace::evaluator::evaluate(&program)?;
// evaluation.instructions: h on qubit 0, h on qubit 1
```

`evaluate` stops at the first mistake. `find_mistakes` goes on, for an editor to show up to 20 while a program is written. It
stops where what follows may depend on the mistake: after any statement but a gate, a barrier, a reset or a delay. It runs
10,000 steps at most, and finds nothing in a program with inputs. `evaluate_briefly` does as `evaluate`, for as many steps as it
is given.

## Qubits and bits

- A qubit is numbered by where it is declared: the first qubit of the first `qubit` declaration is 0.
- Hardware qubits come before those: `$3` is qubit 3, and a program that names `$3` has `$0` to `$3`.
- A bit is numbered the same way among the `bit` declarations outside every block.
- A bit starts at 0, or at what a circuit before it left when it is [composed](circuit.md#circuits-of-circuits),
  and has what was last measured into it or given to it: `c[0] = 1;`, `bit[2] c = "10";`.
  A register is read as a number whose lowest bit is its first: `c == 2` is true when `c[1]` alone is 1.
- Bits a block declares are a value of that block, as an `int` is, and no part of what the program measures
  out. A qubit is measured into them only in a run: see [below](#what-depends-on-a-measurement).
- An index below zero counts from the end, also in a range: `q[-1]` is the last qubit and `q[0:-2]` all but it.
- An alias is another name for qubits or bits: `let ends = q[{0, 2}];`, or several joined, `let all = q ++ a;`.
  It has each of them once, and what is given to it, or measured into it, is given to them.
- `get_registers` reads the declarations alone, and so works on a program that `evaluate` refuses.

## What is done to get there

- **Loops are run.** A `for` over a range or a set, a `while`, `break` and `continue`. A range has its end
  among its numbers: `[0:2]` is 0, 1 and 2.
- **Conditions are decided**: an `if`, a `while` and a `switch` on constants, variables and bits the program
  gave a value.
- **A `box` is the statements in it.** Its duration, as in `box[100us] { x q; }`, is not kept, nor is that of a gate,
  `x[40ns] q;`: they say how long it is played, and not what it does.
- **Values are worked out**: `int`, `uint`, `float`, `angle`, `complex` and `bool`, their operators, casts, `pi`, `tau`,
  `euler`, and the functions `sin`, `cos`, `tan`, `arcsin`, `arccos`, `arctan`, `exp`, `log`, `sqrt`, `floor`,
  `ceiling`, `mod`, `real` and `imag`. A `complex` has `+`, `-`, `*`, `/`, `**`, `exp` and `sqrt`. Two
  integers divide to an integer: `1 / 2` is 0. `popcount(x)`, `rotl(x, n)` and `rotr(x, n)` are of bits and of
  integers with a size.
- **A sized integer wraps around** when it is given a value or changed: a `uint[4]` at 15 is 0 after `+= 1`, and an
  `int[8]` at 127 is -128. It keeps its size through an expression, so the sum of two `uint[8]` that are 200 and 100
  is 44. Of two sizes the larger is taken, and two that are as large, one with a sign and one without, make one
  without. Arithmetic and the bit operators first make both sides of that size. A comparison goes by the values as
  they are: a `uint[8]` of 5 is more than an `int[8]` of -1. An `int` or a `uint` without a size is kept in 64 bits,
  with a sign, and going past them is an error. It is larger than every size below 64: a `uint[4]` at 15 and 1 make
  16. A sized integer of 64 bits goes before it. A literal past the `int` range is a `uint[64]`, and so wraps around.
  A size is 64 at most, and a `float` of any size is a 64-bit float.
- **An `angle` is kept from 0 up to a turn** when it is given a value or changed: `angle a = -pi / 2;` is `3 * pi / 2`.
  One with a size is the nearest of as many steps as its bits count: an `angle[2]` is a number of quarter turns, and
  the even one of two that are as near. An expression with it is worked out as a float, and so is the angle of a gate:
  `rx(-a)` is not brought within a turn.
- **Bits keep their lowest bits** of a change and of a number below zero: `bit[2] c = "11"; c <<= 1;` leaves
  `"10"`, and `c = -1;` leaves `"11"`, which is how `~` is kept. A number above what they hold is refused.
- **Arrays keep their values**, over one dimension or more: `array[int, 2, 3] grid = {{1, 2, 3}, {4, 5, 6}};`. One
  without values starts at 0. `grid[1][0]` and `grid[1, 0]` are the same value. Fewer indices, or a range, name
  a part: `grid[0]` is a row and `grid[0:1, 2]` a column, which is given to an array of its sizes, or gets one's
  values. A loop runs over what has one dimension, and `sizeof(grid, 1)` counts along the second.
  A subroutine takes one as `readonly array[int, 3] a`, or as `mutable` to change it.
- **Durations are values**: `100ns`, `us`, `ms` and `s`, their sums and differences, and their multiples and
  fractions by a number. Two of them are compared, and divided to a number. An array may hold them, a loop
  run over them, and a subroutine take and return them. A `delay[duration] q;` is kept in seconds with the
  qubits it is on, and `delay[duration];` is on every qubit.
- **Gate definitions are opened**, down to `U` and the gates of `stdgates.inc`.
- **Subroutines are run where they are called.** A `def` takes values, which it has its own copy of, and
  qubits, which it acts on. Its body sees its arguments, the constants of the program and its hardware qubits,
  and no other name. It may call itself.
- **A gate on registers is applied to each member**: `cx q, r;` is a `cx` for each pair.

## Inputs and outputs

An `output` is a variable, or bits, like any other. An `input` is a value the program is given before it is
run: `bind_inputs` gives a program with `input float theta;` written as `const float theta = 0.5;`, and
`get_input_names` lists the inputs still without a value. A program with such an input is refused.

```rust
let bound = qrace::evaluator::bind_inputs(&program, &[("theta", 0.5)])?;
let evaluation = qrace::evaluator::evaluate(&bound)?;
```

An integer is given as a whole number, a `bool` or a `bit` as 0 or 1, and a `duration` in seconds. An input
is given one value, and wraps it as its type does: 300 given to an `int[8]` is 44.

An array and a `complex` are given number by number, and all at once: `input array[float, 2] a;` takes `a[0]` and
`a[1]`, and `input complex z;` takes `real(z)` and `imag(z)`. An array that was given its values is an array like
any other, which a program may change and which a gate and a subroutine do not see.

An input may be the size of a register, `input int n; qubit[n] q;`. `get_registers` needs its value. It is a
number: a size cannot be read from an input that is an array. The arrays that are inputs take 65536 numbers at
most, all together.

## Gates

`U` and the gates of `stdgates.inc` are known without the file being included, each with the matrix and the
phase the file gives it. A program may define a gate of that name itself, unless it includes the file.

A gate is its controls, its targets and what it does to the targets: a matrix on one qubit, or a swap of two.
`cx` is the matrix of `x` on its second qubit, controlled by its first.

### Modifiers

A gate under modifiers is worked out without them first, as the gates and phases it is made of. Each modifier
then changes those, the one written nearest the gate first: `ctrl @ inv @ s a, b;` controls the inverse of `s`.

| Modifier | What the gates become |
|---|---|
| `inv @` | The inverse of each, the last first |
| `pow(n) @`, `n` whole | The gates `n` times, or their inverses for an `n` below 0 |
| `pow(x) @`, any other `x` | The principal power of the matrix of one gate, with a `gphase` beside it as part of the matrix. A gate with controls is raised under them, and the phase apart. A gate made of several is refused, and so is a swap |
| `ctrl @`, `ctrl(n) @` | Each gate with `n` more controls: the first qubits the statement names |
| `negctrl @`, `negctrl(n) @` | The same, with open controls: the gate is applied where they are 0 |

A phase of the whole state under a control is a phase gate: `ctrl @ gphase(a) q;` is `p(a) q;`.

A gate is named for what it became, as Qiskit names it: `sdg` for the inverse of `s`, `rx(-a)` for that of
`rx(a)`, `U_dg` for that of `U`, with the angles of `U`, `x^0.5` for a power, and `cx` for a controlled `x`. The name
that an instruction gives, `name()`, ends in the number its controls are to make where some are open, the first the
lowest bit: `cx_o0` for `negctrl @ x`, and `ccx_o1` where the first is to be 1 and the second 0.

## Instructions

An `Evaluation` has the registers of the program, `qregs` and `cregs`, and its `instructions`:

| Instruction | What it is |
|---|---|
| `Gate` | A gate on qubits: its `name`, the `base` gate under its modifiers, its `params`, `controls`, `open_controls` and `targets`, and its `operation` on the targets |
| `GlobalPhase` | A phase of the whole state, in radians: `gphase` |
| `Measure` | A qubit measured into a bit, or into none |
| `Reset` | A qubit put back to 0 |
| `Barrier` | A line across qubits, which does nothing to them |
| `Delay` | Qubits left alone for some seconds |
| `SetClbit` | A bit given a value the program works out: `c[0] = 1;` |
| `Branch` | An `if` on what is measured, with [both its sides](#what-depends-on-a-measurement) |

A gate is applied where its `controls` are 1 and its `open_controls` are 0.

Whatever an instruction is, it says as much of itself:

| Method | Gives |
|---|---|
| `name()` | The name of a gate, or `gphase`, `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else` |
| `params()` | The angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 a bit is set to |
| `qubits()` | The qubits it is on: the controls of a gate and then its targets |
| `clbits()` | The bits it writes, after those that an `if` reads |

The qubits and bits of an `if_else` are those of its two blocks, and one may be there twice.

## What depends on a measurement

An `if` or a `switch` on bits that were measured, as `if (c) { x q; }`, comes to a `Branch`:

- Its `condition` has the bits it reads, `clbits`, and whether it holds for each value they can have, `holds`:
  `c == 2` on two bits is `[false, false, true, false]`, and `values()` lists the 2 alone. It reads 10 measured bits at
  most.
- Its `if_block` and `else_block` are the instructions of its sides, which may have branches of their own.
- A `switch` is a branch for each case that a measured value leads to, each in the `else_block` of the one before. One
  of more than 8 such cases is a branch on whether the value is in the first half of them, with each half in a side.
- At most 20 branches are one inside the other, so that the circuit written out can be read back.
- One that holds whatever is measured is no branch: the instructions of that side are done.
- A bit that the two sides leave different is not known after them, and a later `if` on it is a branch too.

What else depends on a measurement is known only as the program runs, and `evaluate` refuses it as
`Unsupported`: a `while` on a measured bit; an angle, a variable or an index worked out from one; a variable
given a value in a branch; a `break`, `continue`, `return` or `end` in one; and a measurement into a variable, as
`uint[2] n = measure q;` is, or returned from a subroutine: `return measure q;`. In a run, qubits are measured into an
integer of at least as many bits, the first qubit its lowest, and one qubit into a `bool`.

`evaluate_static` gives `None` for a program with any of this, a branch included. Such a program is run with a
`Runner`, on a `Device`: the runner does each gate, measurement and reset on the device as the program reaches
it, and puts what the device measured in the bit. The simulator is such a device.

```rust
let runner = qrace::evaluator::Runner::new(&program)?;
let bits = runner.run(&mut device)?;
// bits: what each bit of the program was at its end
```

A `Device` has five methods: `apply` for a gate, `add_phase` for a `gphase`, `measure`, which gives what the
qubit was, `reset` and `delay`. A barrier and a bit the program sets are not told to it.

## Refused

A program is `InvalidInput` for what the language does not allow, such as a gate on one qubit twice, and
`Unsupported` for what is not evaluated yet. Both say the line and the column.

A gate the program defines, a subroutine and what is declared outside every block share their names: one of
them named as another is refused. The gates of `stdgates.inc` are not among them: a variable may be named `x`.

Not evaluated yet, and listed in [the roadmap](../../../../ROADMAP.md):

- A duration in `dt`, a `stretch` and `durationof`, but for that of a gate or a `box`.

An `extern` is refused as `Unsupported`: a program says how it is called, and not what it does.

An `include` of a file other than `stdgates.inc` is refused here, since a syntax tree does not say where its
file is: [a circuit read from its file](circuit.md) has the included files in it.

A gate that only a `defcal` defines is refused as `Unsupported`: a `defcal` says how the gate is played, and
a gate definition of the same name says what it does.

`cal` and `defcal` blocks, `pragma`, `nop` and `defcalgrammar` are passed over: they say how a gate is played,
and nothing of what it does.

## Limits

- 65,536 qubits, and as many bits. An array has as many values at most.
- A size of 1 to 64 for an `int`, a `uint`, and the bits a block declares.
- 1,000,000 instructions, which take about 300 MB.
- 100,000,000 passes of loops in all, so that a loop that never ends is stopped.
- 1,000,000 applications of the gates a program defines, and gates applying gates 64 deep, so that a gate
  that applies itself is stopped.
- 1,000,000 calls of subroutines, and subroutines calling subroutines 64 deep.
