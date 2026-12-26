# Drawing

`draw` gives a circuit as text, for a terminal or a log. It looks as Qiskit's text drawing does.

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
| `X` and `X`, tied | A swap |
| `┤M├` | A measurement. The double line goes down to the register, and the number under it is the bit |
| <code>&#124;0></code> | A reset |
| `░` | A barrier |
| `global phase: π/4` | A phase of the whole circuit, above the drawing |

An angle is written as a fraction of π where it is one, and with four decimals otherwise.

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

## Departures from Qiskit

- A register of bits is always drawn as one line.
- A gate the program defines is drawn as the gates it is made of.
- A barrier on qubits that are not neighbours leaves the qubits between them free.
