# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Builds circuits."""

from __future__ import annotations

import dataclasses
import os
from collections.abc import Iterable, Mapping
from typing import Literal

from qrace._arguments import list_items, list_values, write_angles
from qrace._choices import Theme, find_choice
from qrace._held import Held
from qrace._layer import api
from qrace.errors import ErrorKind, QraceError
from qrace.instructions import Instruction, read_instructions

# One qubit or bit, by its number, or several.
Numbers = int | Iterable[int]
# An angle in radians, or the text of an expression with parameters in it: `"2 * theta"`.
Angle = float | str


@dataclasses.dataclass(frozen=True)
class Register:
    """Some qubits, or some bits, under one name: a program calls them that."""

    name: str
    size: int


class QuantumCircuit(Held[api.QuantumCircuit]):
    """A quantum circuit, built with Qiskit's methods. It is an OpenQASM 3 program underneath.

    A qubit is a number, from 0 in the order the qubits were added, and so is a bit. Angles are in radians. What adds
    to a circuit gives it back, so that calls can follow one another: `circuit.h(0).cx(0, 1)`.
    """

    def __init__(self, num_qubits: int = 0, num_clbits: int = 0) -> None:
        """Makes a circuit of qubits in a register `q` and bits in a register `c`."""
        self._handle = api.quantum_circuit_new(num_qubits, num_clbits)

    @classmethod
    def from_qasm(cls, qasm: str) -> QuantumCircuit:
        """Reads an OpenQASM 3 program, or an OpenQASM 2 one. All of it is kept."""
        return cls._hold(api.quantum_circuit_from_qasm(qasm))

    @classmethod
    def from_qasm_file(cls, path: str | os.PathLike[str]) -> QuantumCircuit:
        """Reads the program in a file, with the files it includes, which are read from beside it."""
        return cls._hold(api.quantum_circuit_from_qasm_file(os.fspath(path)))

    def copy(self) -> QuantumCircuit:
        """Makes a circuit that is the same: a change to one is no change to the other."""
        return self._hold(api.quantum_circuit_copy(self._handle))

    def __copy__(self) -> QuantumCircuit:
        return self.copy()

    def __deepcopy__(self, _memo: object) -> QuantumCircuit:
        return self.copy()

    def __reduce__(self) -> tuple[object, ...]:
        """Pickles the circuit as its program, for another process to have."""
        return type(self).from_qasm, (self.to_qasm(),)

    @property
    def num_qubits(self) -> int:
        """How many qubits the circuit has."""
        return api.quantum_circuit_num_qubits(self._handle)

    @property
    def num_clbits(self) -> int:
        """How many bits the circuit has."""
        return api.quantum_circuit_num_clbits(self._handle)

    @property
    def qregs(self) -> list[Register]:
        """The registers of qubits, in the order of their qubits."""
        count = api.quantum_circuit_get_qreg_count(self._handle)
        return [_read_register(api.quantum_circuit_get_qreg(self._handle, index)) for index in range(count)]

    @property
    def cregs(self) -> list[Register]:
        """The registers of bits, in the order of their bits."""
        count = api.quantum_circuit_get_creg_count(self._handle)
        return [_read_register(api.quantum_circuit_get_creg(self._handle, index)) for index in range(count)]

    @property
    def parameters(self) -> list[str]:
        """The names of the parameters that have no value yet: the inputs of the program."""
        count = api.quantum_circuit_get_parameter_count(self._handle)
        return [api.quantum_circuit_get_parameter(self._handle, index) or "" for index in range(count)]

    def add_quantum_register(self, size: int, name: str) -> QuantumCircuit:
        """Adds qubits under a name, numbered after the ones there are."""
        api.quantum_circuit_add_quantum_register(self._handle, size, name)
        return self

    def add_classical_register(self, size: int, name: str) -> QuantumCircuit:
        """Adds bits under a name, numbered after the ones there are."""
        api.quantum_circuit_add_classical_register(self._handle, size, name)
        return self

    def h(self, qubit: int) -> QuantumCircuit:
        """Applies the Hadamard gate."""
        return self.append("h", [], [qubit])

    def x(self, qubit: int) -> QuantumCircuit:
        """Applies the Pauli X gate: a bit flip."""
        return self.append("x", [], [qubit])

    def y(self, qubit: int) -> QuantumCircuit:
        """Applies the Pauli Y gate."""
        return self.append("y", [], [qubit])

    def z(self, qubit: int) -> QuantumCircuit:
        """Applies the Pauli Z gate: a phase flip."""
        return self.append("z", [], [qubit])

    def s(self, qubit: int) -> QuantumCircuit:
        """Applies the square root of Z."""
        return self.append("s", [], [qubit])

    def sdg(self, qubit: int) -> QuantumCircuit:
        """Applies the inverse of `s`."""
        return self.append("sdg", [], [qubit])

    def t(self, qubit: int) -> QuantumCircuit:
        """Applies the square root of `s`."""
        return self.append("t", [], [qubit])

    def tdg(self, qubit: int) -> QuantumCircuit:
        """Applies the inverse of `t`."""
        return self.append("tdg", [], [qubit])

    def sx(self, qubit: int) -> QuantumCircuit:
        """Applies the square root of X."""
        return self.append("sx", [], [qubit])

    def id(self, qubit: int) -> QuantumCircuit:
        """Applies the gate that does nothing."""
        return self.append("id", [], [qubit])

    def p(self, theta: Angle, qubit: int) -> QuantumCircuit:
        """Applies a phase of `theta` on 1, and none on 0."""
        return self.append("p", [theta], [qubit])

    def rx(self, theta: Angle, qubit: int) -> QuantumCircuit:
        """Rotates by `theta` about the x axis."""
        return self.append("rx", [theta], [qubit])

    def ry(self, theta: Angle, qubit: int) -> QuantumCircuit:
        """Rotates by `theta` about the y axis."""
        return self.append("ry", [theta], [qubit])

    def rz(self, phi: Angle, qubit: int) -> QuantumCircuit:
        """Rotates by `phi` about the z axis."""
        return self.append("rz", [phi], [qubit])

    def u(self, theta: Angle, phi: Angle, lam: Angle, qubit: int) -> QuantumCircuit:
        """Applies any gate on one qubit, by its three angles: OpenQASM's `U`."""
        return self.append("U", [theta, phi, lam], [qubit])

    def cx(self, control: int, target: int) -> QuantumCircuit:
        """Applies X to the target if the control is 1: the CNOT gate."""
        return self.append("cx", [], [control, target])

    def cy(self, control: int, target: int) -> QuantumCircuit:
        """Applies Y to the target if the control is 1."""
        return self.append("cy", [], [control, target])

    def cz(self, control: int, target: int) -> QuantumCircuit:
        """Applies Z to the target if the control is 1."""
        return self.append("cz", [], [control, target])

    def ch(self, control: int, target: int) -> QuantumCircuit:
        """Applies the Hadamard gate to the target if the control is 1."""
        return self.append("ch", [], [control, target])

    def cp(self, theta: Angle, control: int, target: int) -> QuantumCircuit:
        """Applies `p` to the target if the control is 1."""
        return self.append("cp", [theta], [control, target])

    def crx(self, theta: Angle, control: int, target: int) -> QuantumCircuit:
        """Applies `rx` to the target if the control is 1."""
        return self.append("crx", [theta], [control, target])

    def cry(self, theta: Angle, control: int, target: int) -> QuantumCircuit:
        """Applies `ry` to the target if the control is 1."""
        return self.append("cry", [theta], [control, target])

    def crz(self, theta: Angle, control: int, target: int) -> QuantumCircuit:
        """Applies `rz` to the target if the control is 1."""
        return self.append("crz", [theta], [control, target])

    def cu(self, theta: Angle, phi: Angle, lam: Angle, gamma: Angle, control: int, target: int) -> QuantumCircuit:
        """Applies Qiskit's `u` to the target, with a phase of `gamma` more, if the control is 1."""
        return self.append("cu", [theta, phi, lam, gamma], [control, target])

    def swap(self, qubit1: int, qubit2: int) -> QuantumCircuit:
        """Makes two qubits change places."""
        return self.append("swap", [], [qubit1, qubit2])

    def ccx(self, control1: int, control2: int, target: int) -> QuantumCircuit:
        """Applies X to the target if both controls are 1: the Toffoli gate."""
        return self.append("ccx", [], [control1, control2, target])

    def cswap(self, control: int, target1: int, target2: int) -> QuantumCircuit:
        """Makes two targets change places if the control is 1: the Fredkin gate."""
        return self.append("cswap", [], [control, target1, target2])

    def append(self, name: str, angles: Iterable[Angle], qubits: Iterable[int]) -> QuantumCircuit:
        """Applies a gate by its name: any above, another of `stdgates.inc`, or one the program defines.

        An angle is a number, or the text of an expression, `"2 * theta"`. A name in it that the program does not have
        is a new parameter of the circuit. Every gate above takes an angle so.
        """
        angles = list_values(angles, "angles")
        qubits = list_values(qubits, "qubits")
        numbers = [angle for angle in angles if not isinstance(angle, str)]
        if len(numbers) == len(angles):
            api.quantum_circuit_append(self._handle, name, numbers, qubits)
        else:
            api.quantum_circuit_append_expressions(self._handle, name, write_angles(angles), qubits)
        return self

    def measure(self, qubits: Numbers, clbits: Numbers) -> QuantumCircuit:
        """Measures a qubit into a bit, or each qubit of a list into the bit at its place in the other.

        If one of a list cannot be measured, those before it are.
        """
        measured = _list_numbers(qubits, "qubits")
        written = _list_numbers(clbits, "clbits")
        if len(measured) != len(written):
            message = f"invalid input: {len(measured)} qubits cannot be measured into {len(written)} bits"
            raise QraceError(ErrorKind.INVALID_INPUT, message)
        for qubit, clbit in zip(measured, written, strict=True):
            api.quantum_circuit_measure(self._handle, qubit, clbit)
        return self

    def measure_all(self) -> QuantumCircuit:
        """Measures every qubit into a new register of bits, `meas`, after a barrier."""
        api.quantum_circuit_measure_all(self._handle)
        return self

    def reset(self, qubit: int) -> QuantumCircuit:
        """Puts a qubit back to 0."""
        api.quantum_circuit_reset(self._handle, qubit)
        return self

    def barrier(self, *qubits: Numbers) -> QuantumCircuit:
        """Puts a barrier on these qubits, or on all of them if none is given."""
        numbers = [number for given in qubits for number in _list_numbers(given, "qubits")]
        api.quantum_circuit_barrier(self._handle, numbers)
        return self

    def delay(self, duration: float, qubits: Numbers, unit: Literal["ns", "us", "ms", "s"]) -> QuantumCircuit:
        """Makes a qubit wait, or each of a list, or all of them for an empty list."""
        api.quantum_circuit_delay(self._handle, duration, _list_numbers(qubits, "qubits"), unit)
        return self

    def assign_parameters(self, values: Mapping[str, float]) -> QuantumCircuit:
        """Makes a circuit with these parameters given values: `assign_parameters({"theta": 0.5})`.

        The others stay parameters, and this circuit is not changed.
        """
        return self._hold(api.quantum_circuit_assign_parameters(self._handle, *list_items(values, "values")))

    def compose(self, other: QuantumCircuit, qubits: Numbers = (), clbits: Numbers = ()) -> QuantumCircuit:
        """Makes a circuit of this one with another after it: `compose(other, [2, 0])`.

        Qubit n of the other is the n-th of `qubits`, and its bit n the n-th of `clbits`. With none given, they are the
        first of this circuit's.
        """
        placed = _list_numbers(qubits, "qubits"), _list_numbers(clbits, "clbits")
        return self._hold(api.quantum_circuit_compose(self._handle, other._handle, *placed))

    def inverse(self) -> QuantumCircuit:
        """Makes the circuit that undoes this one: the inverse of each gate, the last first."""
        return self._hold(api.quantum_circuit_inverse(self._handle))

    def control(self, num_ctrl_qubits: int = 1) -> QuantumCircuit:
        """Makes the circuit that does what this one does where `num_ctrl_qubits` more qubits are all 1.

        They are its first qubits, in a register `control`.
        """
        return self._hold(api.quantum_circuit_control(self._handle, num_ctrl_qubits))

    def power(self, exponent: int) -> QuantumCircuit:
        """Makes the circuit that does this one `exponent` times, or its inverse if that is below 0."""
        return self._hold(api.quantum_circuit_power(self._handle, exponent))

    def depth(self) -> int:
        """Counts the steps the circuit takes if operations on different qubits are done at once."""
        return api.quantum_circuit_depth(self._handle)

    def size(self) -> int:
        """Counts the gates, measurements, resets and delays of the circuit."""
        return api.quantum_circuit_size(self._handle)

    def count_ops(self) -> dict[str, int]:
        """Counts each operation of the circuit, by name."""
        return read_counts(api.quantum_circuit_count_ops(self._handle))

    def instructions(self) -> list[Instruction]:
        """Lists what the circuit does: its loops are run, and its definitions opened down to the gates."""
        return read_instructions(api.quantum_circuit_get_instructions(self._handle))

    def to_qasm(self) -> str:
        """Writes the circuit as the text of an OpenQASM 3 program."""
        return api.quantum_circuit_to_qasm(self._handle)

    def draw(
        self,
        output: Literal["text", "svg", "latex"] = "text",
        *,
        fold: int | None = None,
        width: float | None = None,
        scale: float | None = None,
        theme: Theme | None = None,
    ) -> str:
        """Draws the circuit.

        Args:
            output: `text`, for a terminal, `svg`, for a page, or `latex`, for a paper.
            fold: the most characters a line of text has, 80 if left out, or for the others the most columns of the
                circuit a row has, 25 if left out. -1 is for one row, however long.
            width: the most units a row of an SVG drawing is wide, before it is scaled. As wide as its columns if left out.
            scale: how many times its own size an SVG drawing is shown at.
            theme: the page an SVG drawing is for, `light` or `dark`.
        """
        if output not in ("text", "svg", "latex"):
            raise ValueError(f"a circuit is drawn as 'text', 'svg' or 'latex', not as {output!r}")
        if output == "svg":
            return self._draw_svg(fold, width, scale, theme)
        if width is not None or scale is not None or theme is not None:
            raise ValueError("`width`, `scale` and `theme` are for an SVG drawing only")
        return self._draw_text(fold) if output == "text" else self._draw_latex(fold)

    def __str__(self) -> str:
        return self.draw()

    def _repr_svg_(self) -> str:
        """Draws the circuit for a Jupyter notebook, which calls this to show it."""
        return self.draw("svg")

    def _draw_text(self, fold: int | None) -> str:
        options = api.draw_options_new()
        if fold is not None:
            api.draw_options_set_fold(options, fold)
        return api.draw(self._handle, options)

    def _draw_svg(self, fold: int | None, width: float | None, scale: float | None, theme: Theme | None) -> str:
        options = api.svg_options_new()
        if fold is not None:
            api.svg_options_set_fold(options, fold)
        if width is not None:
            api.svg_options_set_width(options, width)
        if scale is not None:
            api.svg_options_set_scale(options, scale)
        if theme is not None:
            api.svg_options_set_theme(options, find_choice(api.Theme, theme, "theme"))
        return api.draw_svg(self._handle, options)

    def _draw_latex(self, fold: int | None) -> str:
        options = api.latex_options_new()
        if fold is not None:
            api.latex_options_set_fold(options, fold)
        return api.draw_latex(self._handle, options)


def read_counts(counts: api.Counts) -> dict[str, int]:
    """Copies counts out of the library, in the order of their keys, and frees what it has for them."""
    with counts:
        entries = [api.counts_get(counts, index) for index in range(api.counts_get_count(counts))]
    return {entry.key or "": entry.count for entry in entries}


def _read_register(register: api.Register) -> Register:
    return Register(name=register.name or "", size=register.size)


def _list_numbers(numbers: Numbers, name: str) -> list[int]:
    # What is no number and no collection, as None or a str, is refused where it is used, by its name.
    if isinstance(numbers, str) or not isinstance(numbers, Iterable):
        return [numbers]
    return list_values(numbers, name)
