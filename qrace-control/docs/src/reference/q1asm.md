# Q1 assembler

A sequencer of a Qblox cluster runs a Q1 program. The cluster assembles the text of one when it is
uploaded, and refuses a program it cannot assemble. `qrace-control-emulator` assembles as the assembler
that `qblox-instruments` 1.4.2 ships does: the two take and refuse the same programs, make the same
instructions of them, and name the same errors at the same places.

This page says what that assembler takes. It was learned from the assembler itself, which is closed:
`tests/reference/q1asm_table.py` asks it for its instructions, and the comparison runs on every
program the Qblox compiler's fixtures hold and on a set of wrong ones, logs and all.

```sh
cargo run -p qrace-twin --bin qrace-control-emulator -- q1asm program.q1asm
```

```text
0: move 0xa, R0
1: play 0x0, 0x1, 0x4
2: sub R0, 0x1, R0
3: jnz 0x1
4: stop
```

It prints the instructions a program is assembled to, each with its address, and exits with 0; or
prints the assembler's log and exits with 1. `-` reads the standard input, and `--module qrm`
assembles for a module of that type. A byte that is not UTF-8 is read as a character that is not
ASCII.

## A line

```text
start:  play 0,1,4   # a pulse
```

A line is a label, an instruction and a comment; each may be left out. A line ends at a line feed,
a carriage return, or both; a vertical tab is a space.

- **A comment** starts at `#` and ends with the line.
- **A label** is letters, digits and `_`, not starting with a digit, and then `:`. It may stand alone
  on a line, and is the address of the next instruction, or of the end of the program.
- **An instruction** is its name and its arguments, which commas separate. Names are lower case.
- **An argument** is a register, `R0` to `R63`; a number; or a label, `@start`. A letter and a
  number, as `r1` or `x1`, is read as a register of that letter, and is in no form.
- **A number** is decimal, hexadecimal after `0x`, or octal after a `0`: `010` is 8. It may be
  negative. There is no `+`, no `0b` and no `_`.

Some things are taken that look wrong, because the assembler stops reading where a statement ends:

- A line that starts with punctuation other than `.`, `:`, `[`, `]` and `^`, or with a character
  that is not ASCII, is not read: `; nop` is empty.
- An empty argument ends the arguments, so a comma may follow the last one, and `move 1,,R0` is
  `move 1,`, which is in no form.
- So does such punctuation where the arguments would start, written onto the name or not:
  `nop; not read`. After an argument it is refused: `wait 4;5`.
- `$` is no such punctuation: `$name` is a symbol, which a cluster does not have, and `$` alone is
  no argument.
- A wait of any length is assembled: `wait 0`. That a wait is at least 4 ns is not checked here.
- A program needs no `stop`, and may be empty.

## Instructions

There are 87 instructions, in 189 forms: an argument that is a number in one form may be a register
in another. `crates/twin/twin/src/emulator/qblox/q1asm/table.rs` lists every form, with the range
of each argument.

Some instructions are assembled to others, and a label is the address after that:

| Written | Assembled to |
|---|---|
| `loop R0,@start` | `sub R0,1,R0` and `jnz @start` |
| `jge R0,3,@start` | `cmp R0,3` and `jae @start` |
| `jlt R0,3,@start` | `cmp R0,3` and `jb @start` |
| `acquire_weighted` | `acquire_weighed` |
| `lsl` | `asl` |
| `upd_thres`, `play_netzero`, the `fb_` instructions | `fb_cmd`, with their arguments in one value |

A negative number is its two's complement in the bits of its field: 32, or 16 for a gain or an
offset, so `set_awg_gain -8192,0` is `set_awg_gain 0xe000, 0x0`.

## Errors

A program is assembled in passes. A pass that finds errors reports them for every line, and no
later pass runs.

1. **Every line is read.** A wrong character in a number, a word that is no argument, a symbol, or
   something after an argument that is not a comma: `wait 4.0`, `move 1 R0`.
2. **Every instruction is found.** A name that is no instruction, or arguments in a form it does not
   have; the error lists the forms it has.
3. **Every label has an address.** A label that is used and not given, or given twice.
4. **Every value is in its range**, and the program is not too long. Of each instruction that is
   assembled only the first value out of its range is reported, so one in a `jge` names `cmp` or
   `jae`. An instruction after the first one too many is not checked. A number beyond 64 bits is
   named as the largest of 64 bits.

The log has each error with its line and column, the line of the program, and a mark under what is
in error. A line is counted from 1 and a column from 0. A tab is one column, and is written as four
spaces in the log. An argument is marked at the first place in the line that has its text, which
is not always where it is: `wait a` is wrong at the `a` of `wait`.

```text
assembler failed with 1 errors:
program.q1asm:2:5: Syntax error: Instruction wait argument 1 (seq_cnt_imm) value: 65536 out of range (0,65535): 
wait 65536
-----^^^^^
```

A line that starts with `.` is a directive, which a cluster has none of. It is refused by both, but
not always in the same words.

Through a cluster, the log is of the program that was sent: `qrace-control` sends it without comments,
blank lines or indentation, so its lines are counted in that. `qrace-control` refuses a program with a
character that is not ASCII before it is sent.

## What it does not check

The assembler sees the program only. A waveform, a weight or an acquisition that was never uploaded
is found when the program runs, not here.

A sequencer holds 16,384 instructions, counted after they are assembled. The emulator holds a QRM
and a QRM-RF to 12,288, as the documentation of Qblox says; the assembler that `qblox-instruments` ships
does not know the module's type, so that limit has not been compared with anything.
