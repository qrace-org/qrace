# This code is part of rfqontrol.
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

"""Turns OpenQASM 3 programs into instructions for radio frequency controllers, and runs them.

So far it compiles a schedule of gates and pulses to a timed schedule with `compile_to_device`,
and compiles timed schedules for a Qblox cluster and runs them: see `rfqontrol.qblox`.
"""

from rfqontrol._native import RfqontrolError, compile_to_device

__all__ = ["RfqontrolError", "compile_to_device"]
