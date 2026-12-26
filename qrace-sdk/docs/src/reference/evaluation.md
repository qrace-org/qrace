# What a program comes to

Before a circuit is simulated or drawn, its program is evaluated: `alqontrol_evaluator::evaluate` gives the
gates, measurements, resets and barriers it does, in order, on qubits and bits that are numbered.

```rust
let program = rfqontrol_qasm::parse("qubit[2] q; for int i in [0:1] { h q[i]; }")?;
let evaluation = alqontrol_evaluator::evaluate(&program)?;
// evaluation.instructions: h on qubit 0, h on qubit 1
```

## Qubits and bits

- A qubit is numbered by where it is declared: the first qubit of the first `qubit` declaration is 0.
- Hardware qubits come before those: `$3` is qubit 3, and a program that names `$3` has `$0` to `$3`.
- A bit is numbered the same way among the `bit` declarations outside every block.
- A bit starts at 0, and has what was last measured into it or given to it: `c[0] = 1;`, `bit[2] c = "10";`.
  A register is read as a number whose lowest bit is its first: `c == 2` is true when `c[1]` alone is 1.
- `get_registers` reads the declarations alone, and so works on a program that `evaluate` refuses.

## What is done to get there

- **Loops are run.** A `for` over a range or a set, a `while`, `break` and `continue`. A range has its end
  among its numbers: `[0:2]` is 0, 1 and 2.
- **Conditions are decided**: an `if`, a `while` and a `switch` on constants, variables and bits the program
  gave a value.
- **Values are worked out**: `int`, `uint`, `float`, `angle` and `bool`, their operators, casts, `pi`, `tau`,
  `euler`, and the functions `sin`, `cos`, `tan`, `arcsin`, `arccos`, `arctan`, `exp`, `log`, `sqrt`, `floor`,
  `ceiling`, `mod` and `pow`. Two integers divide to an integer: `1 / 2` is 0.
- **Gate definitions are opened**, down to `U` and the gates of `stdgates.inc`.
- **A gate on registers is applied to each member**: `cx q, r;` is a `cx` for each pair.

## Gates

`U` and the gates of `stdgates.inc` are known without the file being included, each with the matrix and the
phase the file gives it. A program may define a gate of that name itself, unless it includes the file.

A gate is its controls, its targets and what it does to the targets: a matrix on one qubit, or a swap of two.
`cx` is the matrix of `x` on its second qubit, controlled by its first.

## What depends on a measurement

A program that reads a bit it has measured, as `if (c) { x q; }` does, comes to no one list: what it does is
known only as it runs. `evaluate` refuses it as `Unsupported`, and `evaluate_static` gives `None` for it.

Such a program is run with a `Runner`, on a `Device`: the runner does each gate, measurement and reset on the
device as the program reaches it, and puts what the device measured in the bit. The simulator is such a device.

```rust
let runner = alqontrol_evaluator::Runner::new(&program)?;
let bits = runner.run(&mut device)?;
// bits: what each bit of the program was at its end
```

## Refused

A program is `InvalidInput` for what the language does not allow, such as a gate on one qubit twice, and
`Unsupported` for what is not evaluated yet. Both say the line and the column.

Not evaluated yet, and listed in [the roadmap](../roadmap.md): gate modifiers, `delay`, aliases, arrays,
durations, subroutines, externs, `input` and `output`, bits declared in a block, and files other than
`stdgates.inc`.

`cal` and `defcal` blocks, `pragma`, `nop` and `defcalgrammar` are passed over: they say how a gate is played,
and nothing of what it does.

## Limits

- 65,536 qubits, and as many bits.
- 1,000,000 instructions, which take about 300 MB.
- 100,000,000 passes of loops in all, so that a loop that never ends is stopped.
- 1,000,000 applications of the gates a program defines, and gates applying gates 64 deep, so that a gate
  that applies itself is stopped.
