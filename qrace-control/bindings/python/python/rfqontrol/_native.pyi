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
import enum
import os
from typing import Any, Self, final

class ErrorKind(enum.Enum):
    """What kind of failure an `RfqontrolError` is."""

    CONNECTION = ...
    TIMEOUT = ...
    PROTOCOL = ...
    INSTRUMENT = ...
    UNSUPPORTED = ...
    INVALID_INPUT = ...
    STOPPED = ...
    INTERNAL = ...

class ModuleParameter(enum.Enum):
    """A setting of a module of a cluster that is one number."""

    OUTPUT_ATTENUATION = ...
    """Decibels, a whole even number. RF modules only."""
    INPUT_ATTENUATION = ...
    """Decibels, a whole even number. RF readout modules only."""
    INPUT_GAIN = ...
    """Decibels, a whole number. Baseband readout modules only."""
    DAC_OFFSET = ...
    """Volts, on a baseband module's output."""
    OUTPUT_AMPLIFIER_OFFSET = ...
    """Millivolts, on one path of an RF module's output."""
    INPUT_OFFSET = ...
    """Volts, on a readout module's input."""
    LO_FREQUENCY = ...
    """Hertz, a whole number. RF modules only."""
    LO_ENABLED = ...
    """1 if the local oscillator is on, else 0. RF modules only."""

class SpiModuleType(enum.Enum):
    """The kind of a module in an SPI rack."""

    S4G = ...
    """Four current sources."""
    D5A = ...
    """Sixteen voltage sources."""

class Span(enum.Enum):
    """The range of a DAC of an SPI rack."""

    RANGE_MAX_UNI = ...
    """Of an S4g: 0 to 50 mA."""
    RANGE_MAX_BI = ...
    """Of an S4g: -50 to 50 mA."""
    RANGE_MIN_BI = ...
    """Of an S4g: -25 to 25 mA."""
    RANGE_4V_UNI = ...
    """Of a D5a: 0 to 4 V."""
    RANGE_4V_BI = ...
    """Of a D5a: -4 to 4 V."""
    RANGE_8V_UNI = ...
    """Of a D5a: 0 to 8 V."""
    RANGE_8V_BI = ...
    """Of a D5a: -8 to 8 V."""
    RANGE_2V_BI = ...
    """Of a D5a: -2 to 2 V."""

@final
class Ramp:
    """How a DAC ramps: in steps of at most `max_step` amperes or volts, `rate` of them a second."""

    rate: float
    max_step: float
    def __init__(self, rate: float, max_step: float) -> None: ...

class RfqontrolError(Exception):
    """Raised by every failing call."""

    kind: ErrorKind
    line: int | None
    """The line of the program text the failure is in, from 1, if it is in one."""
    column: int | None
    """The column of that line, from 1 and in characters."""

class _Document:
    """A value read once, from a dict, JSON, YAML or a file, and refused there if it is not what it
    says: an attribute it does not have, one of the wrong type, one out of its range. It cannot
    change."""

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> Self:
        """Reads a dict of plain values, as `to_dict` gives them."""

    @classmethod
    def from_json(cls, text: str) -> Self:
        """Reads JSON text."""

    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> Self:
        """Reads a file by its extension: `.json`, and for a configuration `.yaml` or `.yml`."""

    def to_dict(self) -> dict[str, Any]:
        """The plain values it was read from: dicts, lists, numbers and text."""

@final
class HardwareConfig(_Document):
    """A qblox-scheduler hardware configuration (`QbloxHardwareCompilationConfig`)."""

    @classmethod
    def from_yaml(cls, text: str) -> Self:
        """Reads YAML text; the tags qblox-scheduler writes for its Python classes are ignored."""

@final
class DeviceConfig(_Document):
    """A qblox-scheduler device configuration: the qubits and what it takes to do a gate on each."""

    @classmethod
    def from_yaml(cls, text: str) -> Self:
        """Reads YAML text."""

@final
class Schedule(_Document):
    """A schedule of gates and pulse-level operations, without times."""

@final
class TimedSchedule(_Document):
    """What to play and acquire, and when. It names no instrument."""

@final
class ClusterInstructions(_Document):
    """What one cluster is set up and run with."""

@final
class CompiledInstructions(_Document):
    """Everything needed to run a schedule."""

    @property
    def clusters(self) -> dict[str, ClusterInstructions]:
        """Each cluster's instructions, by the cluster's name."""

    @property
    def generic(self) -> dict[str, float]:
        """What to set the local oscillators outside the clusters to, which rfqontrol does not drive."""

class _Cluster:
    """The connection that `rfqontrol.qblox.Cluster` wraps in types."""

    @staticmethod
    def connect(address: str, timeout: float = 10.0) -> "_Cluster": ...
    def close(self) -> None: ...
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
    def wait_for_sequencer(self, slot: int, sequencer: int, timeout: float = 10.0) -> dict[str, Any]: ...
    def get_acquisitions(self, slot: int, sequencer: int) -> dict[str, dict[str, Any]]: ...
    def prepare(self, instructions: ClusterInstructions) -> None: ...
    def start(self, instructions: ClusterInstructions) -> None: ...
    def wait_done(self, instructions: ClusterInstructions, timeout: float = 10.0) -> None: ...
    def get_results(self, instructions: ClusterInstructions) -> dict[str, dict[str, Any]]: ...
    def set_reference_source(self, is_internal: bool) -> None: ...
    def set_module_parameter(
        self, slot: int, parameter: ModuleParameter, index: int, value: float
    ) -> None: ...
    def get_module_parameter(self, slot: int, parameter: ModuleParameter, index: int) -> float: ...
    def get_sequencer_config(self, slot: int, sequencer: int) -> dict[str, Any]: ...
    def update_sequencer_config(self, slot: int, sequencer: int, changes: dict[str, Any]) -> None: ...
    def get_channel_map(self, slot: int, sequencer: int) -> tuple[list[int], list[int]]: ...
    def set_channel_map(self, slot: int, sequencer: int, channel_map: Sequence[Sequence[int]]) -> None: ...
    def get_acquisition_channel_map(self, slot: int, sequencer: int) -> tuple[list[int], list[int]]: ...
    def set_acquisition_channel_map(
        self, slot: int, sequencer: int, channel_map: Sequence[Sequence[int]]
    ) -> None: ...
    def get_scope_config(self, slot: int) -> dict[str, Any]: ...
    def update_scope_config(self, slot: int, changes: dict[str, Any]) -> None: ...
    def get_io_channel_config(self, slot: int, channel: int) -> dict[str, Any]: ...
    def update_io_channel_config(self, slot: int, channel: int, changes: dict[str, Any]) -> None: ...
    def get_io_channel_scope_data(self, slot: int, channel: int) -> list[Any]: ...

def compile(schedule: TimedSchedule, hardware_config: HardwareConfig) -> CompiledInstructions:
    """Compiles a timed schedule for the Qblox clusters of a hardware configuration."""

def check_sequence(sequence: dict[str, Any]) -> None: ...
def join_bits(results: dict[str, dict[str, Any]], register: str) -> list[int]: ...
def compile_to_device(schedule: Schedule, device_config: DeviceConfig) -> TimedSchedule:
    """Compiles a schedule of gates and pulse-level operations to a timed schedule."""

def parse(program: str) -> dict[str, Any]:
    """Parses an OpenQASM 3 program to its syntax tree: each node a dict with its type under `node`."""

def convert_to_schedule(
    program: str,
    *,
    inputs: dict[str, bool | int | float | list[Any]] | None = None,
    includes: dict[str, str] | None = None,
    time_step: float | None = None,
) -> Schedule:
    """Converts an OpenQASM 3 program to a schedule of gates that is run once.

    `inputs` is the value of each `input` of the program, by name; an array is a list, with a
    list in it for each dimension after the first, and a duration is a number of
    seconds. `includes` is the text of each file the program includes, by the name it is
    included as. `time_step` is how long `1dt` is, in seconds.
    """

def compile_program(
    program: str,
    device_config: DeviceConfig,
    hardware_config: HardwareConfig,
    repetitions: int = 1,
    *,
    inputs: dict[str, bool | int | float | list[Any]] | None = None,
    includes: dict[str, str] | None = None,
    time_step: float | None = None,
) -> CompiledInstructions:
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

    def add_spi_module(self, address: int, module_type: SpiModuleType) -> None:
        """Says what module is at an address, 1 to 15. Its DACs are read and not changed.

        A rack cannot tell an S4g from a D5a: check the type against the module.
        """

    def get_modules(self) -> dict[int, SpiModuleType]:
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

    def set_span(self, module: int, dac: int, span: Span) -> None:
        """Changes the span of a DAC, keeping what it outputs."""

    def get_span(self, module: int, dac: int) -> Span:
        """Reads the span of a DAC."""

    def get_stepsize(self, module: int, dac: int) -> float:
        """The smallest change a DAC makes in its span, in amperes or volts."""

    def set_ramp(self, module: int, dac: int, ramp: Ramp) -> None:
        """Makes a DAC go to each new value by a ramp: steps of at most `max_step`, at `rate` a second.

        Both are in amperes or volts and above 0. A rate that takes more than a day to cross
        the widest span of the module is taken for a mistake, and refused.
        """

    def clear_ramp(self, module: int, dac: int) -> None:
        """Makes a DAC go to each new value at once, which is how it starts."""

    def get_ramp(self, module: int, dac: int) -> Ramp | None:
        """The ramp of a DAC; None if it has none."""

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

class _Twin:
    """The running twin, which `rfqontrol.twin.Twin` wraps. Takes the plain values of its classes."""

    @staticmethod
    def start(
        chip: dict[str, Any],
        wiring: dict[str, Any],
        *,
        cluster: str,
        port: int | None = None,
        seed: int | None = None,
        modules: dict[int, str] | None = None,
        idn: str | None = None,
    ) -> "_Twin": ...
    @property
    def cluster_address(self) -> str: ...
    @property
    def rack_addresses(self) -> dict[str, str]: ...
    def stop(self) -> None: ...
    def __enter__(self) -> "_Twin": ...
    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None: ...

def read_chip(text: str, format: str) -> dict[str, Any]:
    """The plain values of the chip that text of a format holds, checked."""

def read_wiring(text: str, format: str) -> dict[str, Any]:
    """The plain values of the wiring that text of a format holds, checked as far as the chip allows."""

def check_chip(chip: dict[str, Any]) -> None: ...
def check_transmon(owner: str, transmon: dict[str, Any]) -> None: ...
def check_resonator(owner: str, resonator: dict[str, Any]) -> None: ...
def check_coupler(owner: str, coupler: dict[str, Any]) -> None: ...
def check_feedline(feedline: dict[str, Any]) -> None: ...
def check_flux_line(owner: str, line: dict[str, Any]) -> None: ...
def check_bias_line(owner: str, line: dict[str, Any]) -> None: ...
def check_wiring(wiring: dict[str, Any]) -> None: ...
