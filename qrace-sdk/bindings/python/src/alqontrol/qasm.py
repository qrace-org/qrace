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

"""What is done to the text of a program."""

from alqontrol._layer import api


def format_qasm(qasm: str) -> str:
    """Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks indented by four spaces.

    Comments are not kept.
    """
    return api.format_qasm(qasm)


def convert_qasm2(qasm: str) -> str:
    """Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on."""
    return api.convert_qasm2(qasm)
