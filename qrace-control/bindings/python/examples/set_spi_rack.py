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

"""Sets a current or a voltage on an SPI rack and reads it back.

    python examples/set_spi_rack.py /dev/ttys004 2 S4g 0 1.5e-3

The arguments are the serial port, the address of the module, its type, the DAC and the value:
amperes for an S4g, volts for a D5a.
"""

import sys

from qrace.control import ControlError
from qrace.control.spirack import SpiModuleType, SpiRack

MODULE_TYPES = {"S4g": SpiModuleType.S4G, "D5a": SpiModuleType.D5A}

USAGE = "usage: set_spi_rack.py <port> <module address> <S4g or D5a> <dac> <value>"


def main(arguments: list[str]) -> int:
    try:
        run(arguments)
    except (ControlError, ValueError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


def run(arguments: list[str]) -> None:
    """Sets the DAC given to its value and prints what it read before and after."""
    if len(arguments) != 5:
        raise ValueError(USAGE)
    port, module_type = arguments[0], MODULE_TYPES.get(arguments[2])
    if module_type is None:
        raise ValueError(USAGE)
    try:
        module, dac, value = int(arguments[1]), int(arguments[3]), float(arguments[4])
    except ValueError:
        raise ValueError(USAGE) from None

    with SpiRack.connect(port) as rack:
        print(f"firmware {rack.get_firmware_version()}, {rack.get_temperature()} °C")
        rack.add_spi_module(module, module_type)
        is_current = rack.get_modules()[module] == SpiModuleType.S4G
        unit = "A" if is_current else "V"
        print(f"span {rack.get_span(module, dac)}, in steps of {rack.get_stepsize(module, dac)} {unit}")
        before, after = set_and_read_back(rack, module, dac, value, is_current)
        print(f"dac {dac} of module {module}: {before} {unit} -> {after} {unit}")


def set_and_read_back(
    rack: SpiRack, module: int, dac: int, value: float, is_current: bool
) -> tuple[float, float]:
    """Sets the current or the voltage of a DAC, and returns what it read before and after."""
    if is_current:
        get, set_value = rack.get_current, rack.set_current
    else:
        get, set_value = rack.get_voltage, rack.set_voltage
    before = get(module, dac)
    set_value(module, dac, value)
    return before, get(module, dac)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
