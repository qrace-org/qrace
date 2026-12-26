# The alq command

`alq` draws, runs and formats an OpenQASM 3 program from a terminal.

```bash
cargo install --path crates/interface/cli
```

Each command takes the file of a program, or `-` to read what is piped in:

```bash
cat examples/bell.qasm | alq draw -
```

An OpenQASM 2 program is read as [the OpenQASM 3 it is converted to](circuit.md#openqasm-2), so `alq fmt`
writes it as OpenQASM 3.

A file the program includes is read from beside it. A program that is piped in has no folder, and may
include `stdgates.inc` only.

## alq draw

Draws the circuit of a program, as [`draw`](drawing.md) does.

```bash
alq draw examples/bell.qasm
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
| `--fold <CHARACTERS>` | 80 | The most characters a line has, before the drawing goes on below |
| `--no-fold` | | Lines as long as the circuit |
| `--input <NAME=VALUE>` | | A value for an input of the program: `--input theta=0.5`. Once for each input |

## alq run

Simulates a program with exact gates, as [`simulate`](simulator.md) does, and prints what it counted: the
shots and the seed, then a line for each value of the bits with its count and a bar.

```bash
alq run examples/bell.qasm --shots 1000 --seed 7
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
| `--max-qubits <QUBITS>` | 28 | The most qubits simulated. Each one more doubles the memory |
| `--input <NAME=VALUE>` | | A value for an input of the program: `--input theta=0.5`. Once for each input |

## alq fmt

Prints a program a statement a line, with blocks indented by four spaces.

```bash
alq fmt examples/bell.qasm
```

Comments are not kept, so the command prints the program and leaves the file as it is.

## Errors

A command that fails on its program prints one line and ends with status 1. One that is typed wrongly, as
with an option it does not have, prints how it is used and ends with status 2. A mistake in a program is given
with its file,
line and column, as a compiler gives one:

```text
error: bell.qasm:4:1: expected ';' after a gate, found 'c'
```
