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

from types import TracebackType
from collections.abc import Sequence
from typing import Any, Literal

ModuleParameter = Literal[
    "output_attenuation",
    "input_attenuation",
    "input_gain",
    "dac_offset",
    "output_amplifier_offset",
    "input_offset",
    "lo_frequency",
    "lo_enabled",
]

class RfqontrolError(Exception):
    """Raised by every failing call."""

    kind: Literal[
        "connection",
        "timeout",
        "protocol",
        "instrument",
        "unsupported",
        "invalid_input",
        "stopped",
        "internal",
    ]
    line: int | None
    """The line of the program text the failure is in, from 1, if it is in one."""
    column: int | None
    """The column of that line, from 1 and in characters."""

class Cluster:
    """An open connection to a Qblox cluster."""

    @staticmethod
    def connect(address: str, timeout: float = 10.0) -> "Cluster": ...
    def close(self) -> None: ...
    def __enter__(self) -> "Cluster": ...
    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None: ...
    def get_identity(self) -> dict[str, Any]: ...
    def get_modules(self) -> dict[int, dict[str, Any]]: ...
    def check_error_queue(self) -> None: ...
    def upload_sequence(self, slot: int, sequencer: int, sequence: dict[str, Any]) -> None: ...
    def arm_sequencer(self, slot: int, sequencer: int) -> None: ...
    def start_sequencer(self, slot: int, sequencer: int) -> None: ...
    def stop_sequencer(self, slot: int, sequencer: int) -> None: ...
    def start_all_sequencers(self) -> None: ...
    def stop_all_sequencers(self) -> None: ...
    def delete_acquisition_data(self, slot: int, sequencer: int) -> None: ...
    def store_scope_acquisition(self, slot: int, sequencer: int, name: str) -> None: ...
    def get_sequencer_status(self, slot: int, sequencer: int) -> dict[str, Any]: ...
    def wait_for_sequencer(
        self, slot: int, sequencer: int, timeout: float = 10.0
    ) -> dict[str, Any]: ...
    def get_acquisitions(self, slot: int, sequencer: int) -> dict[str, dict[str, Any]]: ...
    def prepare(self, instructions: dict[str, Any] | str) -> None: ...
    def start(self, instructions: dict[str, Any] | str) -> None: ...
    def wait_done(self, instructions: dict[str, Any] | str, timeout: float = 10.0) -> None: ...
    def get_results(self, instructions: dict[str, Any] | str) -> dict[str, dict[str, Any]]: ...
    def set_reference_source(self, is_internal: bool) -> None: ...
    def set_module_parameter(
        self, slot: int, parameter: ModuleParameter, index: int, value: float
    ) -> None: ...
    def get_module_parameter(self, slot: int, parameter: ModuleParameter, index: int) -> float: ...
    def get_sequencer_config(self, slot: int, sequencer: int) -> dict[str, Any]: ...
    def update_sequencer_config(
        self, slot: int, sequencer: int, changes: dict[str, Any]
    ) -> None: ...
    def get_channel_map(self, slot: int, sequencer: int) -> tuple[list[int], list[int]]: ...
    def set_channel_map(
        self, slot: int, sequencer: int, channel_map: Sequence[Sequence[int]]
    ) -> None: ...
    def get_acquisition_channel_map(
        self, slot: int, sequencer: int
    ) -> tuple[list[int], list[int]]: ...
    def set_acquisition_channel_map(
        self, slot: int, sequencer: int, channel_map: Sequence[Sequence[int]]
    ) -> None: ...
    def get_scope_config(self, slot: int) -> dict[str, Any]: ...
    def update_scope_config(self, slot: int, changes: dict[str, Any]) -> None: ...
    def get_io_channel_config(self, slot: int, channel: int) -> dict[str, Any]: ...
    def update_io_channel_config(
        self, slot: int, channel: int, changes: dict[str, Any]
    ) -> None: ...
    def get_io_channel_scope_data(self, slot: int, channel: int) -> list[Any]: ...

def compile(
    schedule: dict[str, Any] | str, hardware_config: dict[str, Any] | str
) -> dict[str, dict[str, Any]]:
    """Compiles a timed schedule for the Qblox clusters of a hardware configuration."""

def join_bits(results: dict[str, dict[str, Any]], register: str) -> list[int]:
    """Joins the bits of a register into one number for each repetition."""

def compile_to_device(
    schedule: dict[str, Any] | str, device_config: dict[str, Any] | str
) -> dict[str, Any]:
    """Compiles a schedule of gates and pulse-level operations to a timed schedule."""

def parse(program: str) -> dict[str, Any]:
    """Parses an OpenQASM 3 program to its syntax tree."""

def convert_to_schedule(
    program: str,
    *,
    inputs: dict[str, bool | int | float | list[Any]] | None = None,
    includes: dict[str, str] | None = None,
    time_step: float | None = None,
) -> dict[str, Any]:
    """Converts an OpenQASM 3 program to a schedule of gates that is run once.

    `inputs` is the value of each `input` of the program, by name; an array is a list, with a
    list in it for each dimension after the first, and a duration is a number of
    seconds. `includes` is the text of each file the program includes, by the name it is
    included as. `time_step` is how long `1dt` is, in seconds.
    """

def compile_program(
    program: str,
    device_config: dict[str, Any] | str,
    hardware_config: dict[str, Any] | str,
    repetitions: int = 1,
    *,
    inputs: dict[str, bool | int | float | list[Any]] | None = None,
    includes: dict[str, str] | None = None,
    time_step: float | None = None,
) -> dict[str, dict[str, Any]]:
    """Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.

    `inputs`, `includes` and `time_step` are as for `convert_to_schedule`.
    """

class SpiRack:
    """An open connection to a Qblox SPI rack.

    Every call raises RfqontrolError if the rack refuses it, does not answer in time or is closed.
    """

    @staticmethod
    def connect(port: str, timeout: float = 1.0) -> "SpiRack":
        """Opens the serial port of the rack's controller and unlocks it.

        `timeout`, in seconds and above 0, is how long the rack has to answer anything asked of
        it. A rack takes one connection at a time. A port that starts with `socket://`, as
        `socket://127.0.0.1:5026` does, is the TCP socket of an emulated rack.
        """

    def close(self) -> None:
        """Closes the port. What the rack outputs stays as it is.

        Waits for a ramp that is under way; `stop_ramp` first closes at once.
        """

    def __enter__(self) -> "SpiRack": ...
    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None: ...
    def get_firmware_version(self) -> str:
        """The version of the firmware of the controller, such as "v1.6"."""

    def get_temperature(self) -> float:
        """The temperature of the controller, in degrees Celsius."""

    def get_battery_voltages(self) -> tuple[float, float]:
        """The positive and the negative battery voltage, in volts."""

    def add_spi_module(self, address: int, module_type: Literal["S4g", "D5a"]) -> None:
        """Says what module is at an address, 1 to 15. Its DACs are read and not changed.

        A rack cannot tell an S4g from a D5a: check the type against the module.
        """

    def get_modules(self) -> dict[int, Literal["S4g", "D5a"]]:
        """The modules that were added, by address."""

    def set_current(self, module: int, dac: int, current: float) -> None:
        """Sets the current of a DAC of an S4g, in amperes, within its span.

        Returns when the DAC has read it back, after its ramp if it has one. A ramp that is
        stopped with `stop_ramp` raises an error of the kind 'stopped'; Ctrl-C stops it and
        raises KeyboardInterrupt, when the main thread is in a call on the rack. The DAC then
        stays at the step it is on.
        """

    def get_current(self, module: int, dac: int) -> float:
        """Reads the current a DAC of an S4g outputs, in amperes."""

    def set_voltage(self, module: int, dac: int, voltage: float) -> None:
        """Sets the voltage of a DAC of a D5a, in volts, within its span.

        Returns when the DAC has read it back, after its ramp if it has one, which is stopped
        as that of `set_current` is.
        """

    def get_voltage(self, module: int, dac: int) -> float:
        """Reads the voltage a DAC of a D5a outputs, in volts."""

    def set_span(self, module: int, dac: int, span: str) -> None:
        """Changes the span of a DAC, such as "range_max_bi", keeping what it outputs."""

    def get_span(self, module: int, dac: int) -> str:
        """Reads the span of a DAC."""

    def get_stepsize(self, module: int, dac: int) -> float:
        """The smallest change a DAC makes in its span, in amperes or volts."""

    def set_ramp(self, module: int, dac: int, rate: float, max_step: float) -> None:
        """Makes a DAC go to each new value in steps of at most `max_step`, at `rate` a second.

        Both are in amperes or volts and above 0. A rate that takes more than a day to cross
        the widest span of the module is taken for a mistake, and refused.
        """

    def clear_ramp(self, module: int, dac: int) -> None:
        """Makes a DAC go to each new value at once, which is how it starts."""

    def get_ramp(self, module: int, dac: int) -> dict[str, float] | None:
        """The `rate` and `max_step` of the ramp of a DAC; None if it has none."""

    def set_dacs_zero(self) -> None:
        """Sets every DAC of every module that was added to 0, each by its ramp if it has one.

        It is stopped as a whole: the DACs it had not come to are as they were.
        """

    def stop_ramp(self) -> None:
        """Stops the ramp that is under way, if one is, from another thread than the one that ramps.

        The DAC stays at the step it is on, and the call that ramps raises an error of the kind
        'stopped'. Does nothing if no ramp is under way.
        """

    def is_ramping(self) -> bool:
        """Whether a call that ramps is under way: a set of a DAC with a ramp, or `set_dacs_zero`."""

class Twin:
    """A chip behind an emulated cluster and SPI racks, which a test connects to as to real ones.

    Its instruments listen until it is stopped.
    """

    @staticmethod
    def start(
        chip: str,
        wiring: str,
        *,
        format: str = "toml",
        cluster: str = "cluster",
        port: int | None = None,
        seed: int | None = None,
        modules: dict[int, str] | None = None,
        idn: str | None = None,
    ) -> "Twin":
        """Starts a twin from the text of its chip and its wiring, in `format`: "json", "yaml"
        or "toml".

        `cluster` is the name the wiring gives the cluster, and `port` its local port; 0 or None
        picks a free one. `seed` is what the noise starts from, in place of the chip's `noise_seed`.
        `modules` gives a type ("qcm", "qcm-rf", "qrm", "qrm-rf" or "qtm") by slot; each other
        slot the wiring names gets the module it needs. `idn` is the answer to `*IDN?`.
        Raises RfqontrolError of the kind 'invalid_input' if the twin or an option is refused,
        and 'connection' if an instrument cannot listen, as on a port in use.
        """

    @property
    def cluster_address(self) -> str:
        """The cluster's address, `HOST:PORT`, which `Cluster.connect` takes."""

    @property
    def rack_addresses(self) -> dict[str, str]:
        """Each SPI rack's port by name, `socket://HOST:PORT`, which `SpiRack.connect` takes."""

    def stop(self) -> None:
        """Stops its instruments. Stopping twice does nothing."""

    def __enter__(self) -> "Twin": ...
    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None: ...
