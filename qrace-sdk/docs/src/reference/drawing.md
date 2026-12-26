# Drawing

`draw` gives a circuit as text, for a terminal or a log. It looks as Qiskit's text drawing does.
[`draw_svg`](#as-svg) gives it as SVG, for a page.

```rust
use alqontrol::{DrawOptions, QuantumCircuit, draw};

let mut circuit = QuantumCircuit::new(2, 2);
circuit.h(0)?;
circuit.cx(0, 1)?;
circuit.measure(0, 0)?;
circuit.measure(1, 1)?;
print!("{}", draw(&circuit, &DrawOptions::default())?);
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

## What is drawn

| | |
|---|---|
| `q_0: ───` | A qubit, named by its register and its place in it. A qubit declared alone has its name, and a hardware qubit is `$0` |
| `c: 2/═══` | A register of bits, with how many it has |
| `┤ H ├` | A gate, with its angles if it has any: `┤ Rz(π/2) ├` |
| `■` | A control, tied to its gate by a line |
| `o` | An open control, of `negctrl`: the gate is applied where its qubit is 0 |
| `X` and `X`, tied | A swap |
| `┤M├` | A measurement. The double line goes down to the register, and the number under it is the bit |
| <code>&#124;0></code> | A reset |
| `░` | A barrier |
| `┤ Delay(100ns) ├` | A delay, on each qubit it is on |
| `global phase: π/4` | A phase of the whole circuit, above the drawing |

An angle is written as a fraction of π where it is one, and with four decimals otherwise.

A gate under modifiers is drawn as what it became: `inv @ s` is `┤ Sdg ├`, `inv @ U(π,0,π)` is
`┤ U_dg(π,0,π) ├`, `pow(0.5) @ x` is `┤ X^0.5 ├`, and `ctrl @ x` is an `X` with a control.

What is done at one time is in one column, and a gate is as far left as the gates before it on its qubits
allow. What a loop or a gate definition of the program does is drawn gate by gate, as the program is
[evaluated](evaluation.md) first.

## Options

| Field | Default | |
|---|---|---|
| `fold` | `Some(80)` | The most characters a line has. `None` for lines as long as the circuit |

A circuit wider than the fold goes on below. Lines that go on end with `»`, and the lines that follow start
with `«`:

```text
   ┌───┐┌───┐┌───┐»
q: ┤ H ├┤ H ├┤ H ├»
   └───┘└───┘└───┘»
«   ┌───┐┌───┐┌───┐
«q: ┤ H ├┤ H ├┤ H ├
«   └───┘└───┘└───┘
```

## As SVG

`draw_svg` gives a circuit as the text of an SVG file, for a page, a notebook or a paper. It looks as Qiskit's
`mpl` drawing does.

```rust
use alqontrol::{QuantumCircuit, SvgOptions, draw_svg};

let mut circuit = QuantumCircuit::new(2, 2);
circuit.h(0)?;
circuit.cx(0, 1)?;
circuit.measure(0, 0)?;
circuit.measure(1, 1)?;
let svg = draw_svg(&circuit, &SvgOptions::default())?;
// Write `svg` to a file, bell.svg, or put it in a page.
```

{{#include ../../../crates/drawing/diagram/tests/snapshots/bell.svg}}

What is in each column is what the text drawing has in it: the two are laid out by the same code.

### What is drawn

| Mark | |
|---|---|
| A line, with a name before it | A qubit, named as in the text drawing: `q_0`, `a`, `$0` |
| A double line, with a slash and a number at its start | A register of bits. The number is how many it has |
| A box with a label | A gate, with its angles if it has any: `Rz(π/2)`. The box is as wide as its label |
| A dot | A control, tied to its gate by a line |
| A ring | An open control, of `negctrl` |
| ⊕ | The target of a controlled `x`: of `cx` and `ccx`. Any other gate with a control keeps its box |
| Two ×, tied | A swap |
| A grey box with a dial | A measurement. The double line goes down to the register and ends in an arrow, and the number under it is the bit |
| A grey box, <code>&#124;0⟩</code> | A reset |
| A dashed line down the qubits | A barrier |
| A box, `Delay(100ns)` | A delay, on each qubit it is on |
| `global phase: π/4` | A phase of the whole circuit, above the drawing |

Angles, and gates under modifiers, are written as in the text drawing.

### Options

| Field | Default | |
|---|---|---|
| `fold` | `Some(25)` | The most columns of the circuit a row has. `None` for one row as long as the circuit |
| `scale` | `1.0` | How many times its own size the drawing is shown at |
| `theme` | `Theme::Light` | `Theme::Light` for dark lines on white, `Theme::Dark` for light lines on near black |

A circuit of more columns than the fold goes on in a row below, as the text drawing goes on below. Each wire of
a row that goes on ends with `»`, and each wire of the row that follows starts with `«`.

{{#include ../../../crates/drawing/diagram/tests/snapshots/folded.svg}}

`scale` changes the `width` and the `height` of the drawing only. Its `viewBox` and all that is in it stay as
they are, so a page can also size the drawing itself.

### The file

The drawing is one `<svg>` element, and needs nothing else: it runs no script and reads no font, stylesheet or
image. Its sizes are in the units of its `viewBox`. It paints its own background, so it reads on any page.

Its letters are in the monospace font of the reader's machine. Every character of such a font is as wide as
the next, which is how a box is made to fit its label.

## Departures from Qiskit

- A register of bits is always drawn as one line.
- A gate the program defines is drawn as the gates it is made of.
- A barrier on qubits that are not neighbours leaves the qubits between them free.
- The SVG drawing has one colour for every gate, writes a name as `q_0` and not with its number set low, and
  draws `cz` as a `Z` with a control.
