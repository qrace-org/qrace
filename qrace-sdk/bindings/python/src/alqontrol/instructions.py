# This code is part of alqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""What a circuit comes to: each gate, measurement and wait, in its order."""

from __future__ import annotations

import dataclasses

from alqontrol._layer import api


@dataclasses.dataclass(frozen=True)
class Instruction:
    """One thing a circuit does."""

    # The name of a gate, or `gphase`, `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
    name: str
    # The angles in radians, the seconds of a delay, or the 0 or 1 that a bit is set to.
    params: list[float]
    # The qubits it is on: the controls of a gate and then its targets.
    qubits: list[int]
    # The bits it writes, after those that an `if_else` reads.
    clbits: list[int]
    # What an `if_else` is decided by, and what it does if that holds and if it does not.
    condition: Condition | None = None
    if_block: list[Instruction] = dataclasses.field(default_factory=list)
    else_block: list[Instruction] = dataclasses.field(default_factory=list)


@dataclasses.dataclass(frozen=True)
class Condition:
    """What an `if_else` asks of bits: whether the number they make is one of some."""

    # The first is the lowest bit of the number.
    clbits: list[int]
    values: list[int]


def read_instructions(instructions: api.Instructions) -> list[Instruction]:
    """Copies instructions out of the library, and frees what it has for them."""
    with instructions:
        return [_read_instruction(instructions, index) for index in range(api.instructions_get_count(instructions))]


def _read_instruction(instructions: api.Instructions, index: int) -> Instruction:
    clbits = api.instructions_get_condition_clbits(instructions, index)
    values = api.instructions_get_condition_values(instructions, index)
    return Instruction(
        name=api.instructions_get_name(instructions, index) or "",
        params=list(api.instructions_get_params(instructions, index)),
        qubits=api.instructions_get_qubits(instructions, index),
        clbits=api.instructions_get_clbits(instructions, index),
        condition=Condition(clbits, values) if clbits else None,
        if_block=read_instructions(api.instructions_get_if_block(instructions, index)),
        else_block=read_instructions(api.instructions_get_else_block(instructions, index)),
    )
