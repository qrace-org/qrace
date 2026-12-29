# The qrace command

`qrace` draws, runs, fits to a device and formats an OpenQASM 3 program from a terminal. It also starts the other
[components](#components).

The [Python wheel](python.md) installs it, and so does Rust:

```bash
cargo install --path crates/interface/cli
```

Each command takes the file of a program, or `-` to read what is piped in:

```bash
cat examples/bell.qasm | qrace draw -
```

An OpenQASM 2 program is read as [the OpenQASM 3 it is converted to](circuit.md#openqasm-2), so `qrace fmt`
writes it as OpenQASM 3.

A file the program includes is read from beside it. A program that is piped in has no folder, and may
include `stdgates.inc` only.

## qrace draw

Draws the circuit of a program, as [`draw`](drawing.md) does.

```bash
qrace draw examples/bell.qasm
```

```text
     ┌───┐     ┌─┐
q_0: ┤ H ├──■──┤M├───
     └───┘┌─┴─┐└╥┘┌─┐
q_1: ─────┤ X ├─╫─┤M├
          └───┘ ║ └╥┘
c: 2/═══════════╩══╩═
                0  1
```

| Option | Default | |
|---|---|---|
| `--fold <WIDTH>` | 80, or 25 with `--svg` or `--latex` | The most a line has before the drawing goes on below: characters of text, or columns of an SVG or of LaTeX |
| `--no-fold` | | Lines as long as the circuit |
| `--svg` | | An [SVG](drawing.md) for a page, in place of text: `qrace draw bell.qasm --svg > bell.svg` |
| `--latex` | | [LaTeX](drawing.md#as-latex) for a paper, in place of text: `qrace draw bell.qasm --latex > bell.tex` |
| `--input <NAME=VALUE>` | | A value for an input of the program: `--input theta=0.5`. Once for each input |

## qrace run

Simulates a program with exact gates, as [`simulate`](simulator.md) does, and prints what it counted: the
shots and the seed, then a line for each value of the bits with its count and a bar.

```bash
qrace run examples/bell.qasm --shots 1000 --seed 7
```

```text
1000 shots, seed 7
00  506  ████████████████████████████████████████
11  494  ███████████████████████████████████████
```

| Option | Default | |
|---|---|---|
| `--shots <SHOTS>` | 1024 | How many times the program is run |
| `--seed <SEED>` | a new one each run | What the random numbers start from. The same seed counts the same |
| `--max-qubits <QUBITS>` | 28 | The most qubits simulated, unless it is a [Clifford circuit](./simulator.md#clifford-circuits-on-many-qubits). Each one more doubles the memory |
| `--json` | | One line of JSON in place of the bars: `{"shots": 1000, "seed": 7, "counts": {"00": 506, "11": 494}}` |
| `--svg` | | The counts as an [SVG histogram](drawing.md), in place of the bars |
| `--input <NAME=VALUE>` | | A value for an input of the program: `--input theta=0.5`. Once for each input |

Gates are exact unless [noise](simulator.md#noise) is asked for. A chance is from 0 to 1:

| Option | |
|---|---|
| `--bit-flip <CHANCE>` | The chance that a gate flips a qubit it is on |
| `--phase-flip <CHANCE>` | The chance that a gate flips the phase of a qubit it is on |
| `--depolarizing <CHANCE>` | The chance that a gate on one qubit is followed by an X, a Y or a Z |
| `--depolarizing-two-qubit <CHANCE>` | The same chance for each qubit of a gate on two qubits or more |
| `--depolarizing-pair <CHANCE>` | The chance that a gate on two qubits is followed by an error on the pair |
| `--readout-error <CHANCE>` | The chance that a qubit is read as what it is not |
| `--t1 <SECONDS>`, `--t2 <SECONDS>` | How fast a qubit at 1 falls to 0, and how fast its phase fades. Given together |
| `--gate-seconds <SECONDS>` | How long a gate lasts, for a qubit to relax in. With `--t1` and `--t2` |

```bash
qrace run examples/bell.qasm --depolarizing-two-qubit 0.02 --readout-error 0.01
```

## qrace transpile

Fits a program to the gates and the couplings of a device, as [`transpile`](transpiler.md) does, and prints the
program it becomes.

```bash
qrace transpile examples/bell.qasm --device examples/device.json
```

```text
OPENQASM 3.0;
include "stdgates.inc";
bit[2] c;
reset $0;
reset $1;
barrier $0, $1;
rz(3.141592653589793) $0;
ry(1.5707963267948966) $0;
rz(3.141592653589793) $1;
ry(1.5707963267948966) $1;
cz $0, $1;
c[0] = measure $0;
rz(3.141592653589793) $1;
ry(1.5707963267948966) $1;
c[1] = measure $1;
```

| Option | Default | |
|---|---|---|
| `--device <FILE>` | | The [device configuration](transpiler.md#the-target) of qrace-control, in JSON or YAML. Needed |
| `--optimization-level <LEVEL>` | 2 | [How much](transpiler.md#options) is done to make the program short, from 0 to 3 |
| `--no-reset` | | Leaves out the resets at the start. With them, a qubit needs `reset.duration` in the device configuration |
| `--input <NAME=VALUE>` | | A value for an input of the program: `--input theta=0.5`. Once for each input |

## qrace fmt

Prints a program a statement a line, with blocks indented by four spaces. Its comments are kept, and one blank line
where it has any between two statements.

```bash
qrace fmt examples/bell.qasm
```

| Option | |
|---|---|
| `--write` | Writes the program back to its file, in place of printing it |
| `--check` | Prints nothing if the program is formatted, and else names its file and ends with status 1, as a check in CI needs |

Several files may be given. If one has a mistake, none is written, and each that has one is named. An OpenQASM 2 program is written back as OpenQASM 3.
Lines end as on Linux and macOS, also where they ended as on Windows.

## Components

The other components of qrace are programs of their own, installed apart, which `qrace` starts by their names:

```bash
qrace backend start
```

runs `qrace-backend start`. The program is looked for beside `qrace` first and then on the `PATH`, and what it ends
with is what `qrace` ends with. A program `qrace-lab` that you write is started by `qrace lab` in the same way.

## Help

`qrace help run`, or `qrace run --help`, prints the options of a command with an example, and `qrace help backend`
those of a component.

`qrace completions bash` prints a script that completes the commands as you type them. There is one for `zsh` and
`fish` too:

```bash
source <(qrace completions bash)
```

`qrace manual <FOLDER>` writes the pages of the manual, `qrace.1`, `qrace-run.1` and so on, for a package to install:

```bash
mkdir -p ~/.local/share/man/man1 && qrace manual ~/.local/share/man/man1 && man qrace-run
```

## Errors

A command that fails on its program prints one line and ends with status 1. One that is typed wrongly, as
with an option it does not have or a value an option cannot have, such as `--shots 0`, prints what is wrong
and how to see the command's help, and ends with status 2. A mistake in a program is given with its file,
line and column, as a compiler gives one:

```text
error: bell.qasm:4:1: expected ';' after a gate, found 'c'
```
