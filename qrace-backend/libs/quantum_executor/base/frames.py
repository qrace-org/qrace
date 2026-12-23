# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""The frames a device publishes for its pulse-level jobs, named after their ports: each
qubit's drive and readout, and each coupler's flux"""

import re
from dataclasses import dataclass
from typing import Tuple

# a frame's name, as the hardware config names its port: q12_drive, q12_readout, q12_q13_coupler
FRAME_NAME_REGEX = re.compile(r"^q(\d+)_(drive|readout)$|^q(\d+)_q(\d+)_(coupler)$")


@dataclass(frozen=True)
class Frame:
    """A frame the device publishes: a qubit's drive or readout, or a coupler's flux, its
    qubits by the numbers in their ids, played at a calibrated frequency"""

    kind: str
    qubit_ids: Tuple[int, ...]

    @classmethod
    def from_name(cls, name: str) -> "Frame":
        """Gets the frame of the name, e.g. q12_drive, q12_readout or q12_q13_coupler

        Args:
            name: the frame's name

        Returns:
            the frame

        Raises:
            ValueError: {name} is not a frame's name
        """
        matched = FRAME_NAME_REGEX.match(name)
        if matched is None:
            raise ValueError(f"{name} is not a frame's name")
        qubit, kind, parent, child, coupler = matched.groups()
        if coupler:
            return cls(kind=coupler, qubit_ids=(int(parent), int(child)))
        return cls(kind=kind, qubit_ids=(int(qubit),))

    @property
    def name(self) -> str:
        """The frame's name, its qubits' ids as the hardware config writes them"""
        return "_".join(
            [*(f"q{qubit_id:02d}" for qubit_id in self.qubit_ids), self.kind]
        )
