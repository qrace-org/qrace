# Drawing

`draw` gives a circuit as text, for a terminal or a log. It looks as Qiskit's text drawing does.
[`draw_svg`](#as-svg) gives it as SVG, for a page, [`draw_latex`](#as-latex) as LaTeX, for a paper, and
[`draw_histogram_svg`](#a-histogram-of-counts) draws what a run counted.

```rust
use qrace::{DrawOptions, QuantumCircuit, draw};

let mut circuit = QuantumCircuit::new(2, 2)?;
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
| `┤ If c[0] ├`, `┤ Else ├`, `┤ End ├` | An `if` on what is measured. `■` is on each register it reads |
| `global phase: π/4` | A phase of the whole circuit, above the drawing |

An angle is written as a fraction of π where it is one, and with four decimals otherwise.

A gate under modifiers is drawn as what it became: `inv @ s` is `┤ Sdg ├`, `inv @ U(π,0,π)` is
`┤ U_dg(π,0,π) ├`, `pow(0.5) @ x` is `┤ X^0.5 ├`, and `ctrl @ x` is an `X` with a control.

What is done at one time is in one column, and a gate is as far left as the gates before it on its qubits
allow. What a loop or a gate definition of the program does is drawn gate by gate, as the program is
[evaluated](evaluation.md) first.

### An `if` on what is measured

```text
     ┌─┐   ┌───────────┐┌───┐┌──────┐     ┌─────┐
q_0: ┤M├───┤           ├┤ X ├┤      ├─────┤     ├
     └╥┘┌─┐│ If c == 2 │└───┘│ Else │┌───┐│ End │
q_1: ─╫─┤M├┤           ├─────┤      ├┤ H ├┤     ├
      ║ └╥┘└─────╥─────┘     └──────┘└───┘└─────┘
c: 2/═╩══╩═══════■═══════════════════════════════
      0  1
```

What is done where the condition holds is after its box, and what is done where it does not is after `Else`.
Each box is over all the qubits of the `if`, and those between them. A `switch` is an `if` for each
case, in the `Else` of the one before, or for half of the cases where they are many.

| Condition | |
|---|---|
| `c[0]`, `!c[0]` | The bit is 1, or 0 |
| `c == 2` | The number the bits of `c` make. Also with `!=`, `<=`, `>=`, and `in {1, 2}` for one of a few |
| `c[0] ++ d[1] == 3` | The number that some bits make, the first of them the lowest |

It says what the condition comes to, not how the program has it: `c[1] && !c[0]` is `c == 2` for a register of
two bits. Of a list, the first four numbers are written, and `…` for the rest.

What an `if` gives a bit as a value and does to the phase of the whole circuit is not drawn, nor in the line of
the `global phase`. An `if` that does nothing else is left out.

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

`draw_svg` gives a circuit as the text of an SVG file, for a page or a notebook. It looks as Qiskit's
`mpl` drawing does.

```rust
use qrace::{QuantumCircuit, SvgOptions, draw_svg};

let mut circuit = QuantumCircuit::new(2, 2)?;
circuit.h(0)?;
circuit.cx(0, 1)?;
circuit.measure(0, 0)?;
circuit.measure(1, 1)?;
let svg = draw_svg(&circuit, &SvgOptions::default())?;
// Write `svg` to a file, bell.svg, or put it in a page.
```

{{#include ../../../crates/interface/rust/tests/diagram/snapshots/bell.svg}}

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
| A grey box, `Delay(100ns)` | A delay, on each qubit it is on |
| Grey boxes, `If c[0]`, `Else` and `End` | An `if` on what is measured. A dot is on each register it reads |
| `global phase: π/4` | A phase of the whole circuit, above the drawing |

Angles, conditions, and gates under modifiers, are written as in the text drawing.

The colour of a gate says its kind, which its label says too:

| Colour | Gates |
|---|---|
| Red | `h` |
| Blue | `x`, `y`, `z`, `id`, and a swap |
| Green | Turns about the z axis: `s`, `sdg`, `t`, `tdg`, `p`, `rz` |
| Orange | Any other, as `sx`, `rx`, `ry` and `U` |

### Options

| Field | Default | |
|---|---|---|
| `fold` | `Some(25)` | The most columns of the circuit a row has. `None` for one row as long as the circuit |
| `width` | `None` | The most units a row is wide, before the drawing is scaled. A row has one column at least. `None` for rows as wide as their columns |
| `scale` | `1.0` | How many times its own size the drawing is shown at |
| `theme` | `Theme::Light` | `Theme::Light` for dark lines on white, `Theme::Dark` for light lines on near black |

A circuit of more columns than the fold, or wider than the `width`, goes on in a row below, as the text drawing does. Each
wire of a row that goes on ends with `»`, and each wire of the row that follows starts with `«`.

{{#include ../../../crates/interface/rust/tests/diagram/snapshots/folded.svg}}

`scale` changes the `width` and the `height` of the drawing only. Its `viewBox` and all that is in it stay as
they are, so a page can also size the drawing itself.

### The file

The drawing is one `<svg>` element, and needs nothing else: it runs no script and reads no font, stylesheet or
image. Its sizes are in the units of its `viewBox`. It paints its own background, so it reads on any page.

Its letters are in the monospace font of the reader's machine. Every character of such a font is as wide as
the next, which is how a box is made to fit its label.

### In a notebook

In a Jupyter notebook, a circuit at the end of a cell is shown as SVG:

```python
from qrace import QuantumCircuit

circuit = QuantumCircuit(2, 2)
circuit.h(0)
circuit.cx(0, 1)
circuit
```

| Language | Kernel |
|---|---|
| Python | IPython |
| R | IRkernel |
| Ruby | IRuby |
| Go | gophernotes |
| C++ | xeus-cling, and xeus-cpp with `xcpp::display(circuit)` of `<xcpp/xdisplay.hpp>` |
| JavaScript | Deno |

It has the default options. For others, and in other notebooks, give the text of the drawing to what the notebook shows an
SVG with, as `IPython.display.SVG(circuit.draw("svg", scale=2))` in Python.

## As LaTeX

`draw_latex` gives a circuit as the text of a LaTeX file, for a paper. It looks as the SVG drawing does, in the fonts of
the paper and without colours.

```rust
use qrace::{LatexOptions, QuantumCircuit, draw_latex};

let mut circuit = QuantumCircuit::new(2, 2)?;
circuit.h(0)?;
circuit.cx(0, 1)?;
circuit.measure(0, 0)?;
circuit.measure(1, 1)?;
let latex = draw_latex(&circuit, &LatexOptions::default())?;
// Write `latex` to a file, bell.tex, and compile it: pdflatex bell.tex
```

```latex
{{#include ../../../crates/interface/rust/tests/diagram/snapshots/bell.tex}}
```

- **The file compiles as it is**, to a PDF as large as the drawing, which a paper includes as a figure.
- **`pdflatex` has room for about a thousand cells**, a cell being one qubit in one column. 200 columns on 5 qubits take
  it 16 seconds, and a chain of gates on 50 qubits stops it with `TeX capacity exceeded`. `lualatex` has room for more.
- **To edit it in a paper**, copy what is from `\begin{quantikz}` to `\end{quantikz}` into the paper, and what is
  between `\documentclass` and `\begin{document}` into its preamble.
- **It needs the package quantikz, of version 1 or later**, which TeX Live has from 2024 on.
- **A gate has the sign papers give it**: `Rz(π/2)` is *R*<sub>z</sub>(*π*/2), and `Sdg` is *S*<sup>†</sup>. Any other
  is written as in the text drawing.
- **A Greek letter that LaTeX has a command for is written with it.** Any other letter beyond the Latin ones needs
  `lualatex`, and a font that has it.

### Options

| Field | Default | |
|---|---|---|
| `fold` | `Some(25)` | The most columns of the circuit a row has. `None` for one row as long as the circuit |

A circuit of more columns than the fold goes on in a row below, and `…` is on each wire where it does. A column of a
paper has room for about 6.

## A histogram of counts

`draw_histogram_svg` gives the counts of a run as an SVG chart: a bar for each value the bits had, as high as
its count.

```rust
use qrace::{HistogramOptions, SimulationOptions, draw_histogram_svg, simulate};

let result = simulate(&circuit, &SimulationOptions::default())?;
let svg = draw_histogram_svg(&result.counts, &HistogramOptions::default());
```

{{#include ../../../crates/interface/rust/tests/diagram/snapshots/histogram.svg}}

It draws any `BTreeMap<String, u64>`, so counts from elsewhere are drawn as well. A map of nothing is a chart
with its axis and no bar.

### What is drawn

| Mark | |
|---|---|
| A bar | A key of the counts, in the order of the keys. A count of 0 has none. A browser shows the key and the count where the pointer rests on a bar |
| The number above a bar | Its count |
| What is written under a bar | Its key. A key too long for the room of its bar is turned, and ends under the bar |
| The lines across, with a number before each | Round counts, up to the highest. From 10,000 on they are written short: `20K`, `1.5M` |

### Options

| Field | Default | |
|---|---|---|
| `scale` | `1.0` | How many times its own size the chart is shown at |
| `theme` | `Theme::Light` | `Theme::Light` for a white chart, `Theme::Dark` for one of near black |
| `should_show_probabilities` | `false` | Whether a bar is as high as the part of the shots that had its key, and not as their count |

### Several runs

`draw_histogram_of_runs_svg` draws 1 to 4 runs in one chart, to compare them. Each key has a bar of each run, in the
colour that the name of the run has above the chart. Runs of different numbers of shots compare by their probabilities:

```rust
use qrace::{HistogramOptions, draw_histogram_of_runs_svg};

let mut options = HistogramOptions::default();
options.should_show_probabilities = true;
let svg = draw_histogram_of_runs_svg(&[("ideal", &ideal.counts), ("noisy", &noisy.counts)], &options)?;
```

{{#include ../../../crates/interface/rust/tests/diagram/snapshots/histogram_of_runs.svg}}

### Many keys

A chart of many keys is wider, and none of its keys is left out. Each bar of a few has 48 units of room. More
bars have less each, down to 16, and beyond 30 bars the chart is 16 units wider for each: 64 keys are 1,024
units of bars.

Where the bars are too near for the counts above them, the counts are left out, and the lines across say how
high a bar is.

<div style="overflow-x: auto">
{{#include ../../../crates/interface/rust/tests/diagram/snapshots/histogram_of_64_keys.svg}}
</div>

The file is as that of a circuit: one `<svg>` element that needs nothing else.

## Departures from Qiskit

- A register of bits is always drawn as one line.
- A gate the program defines is drawn as the gates it is made of.
- A barrier on qubits that are not neighbours leaves the qubits between them free.
- The SVG drawing has a colour for each kind of gate and not for each gate, writes a name as `q_0` and not with its
  number set low, and draws `cz` as a `Z` with a control.
- A histogram is as wide as its keys need, and has the values in the order of their bits.
