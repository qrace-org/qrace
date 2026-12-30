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

"""Writes what qblox-scheduler compiles each scenario to, for qrace-control's tests to compare with.

    uv run --python 3.12 --with qblox-scheduler==1.1.1 \
        tests/reference/qblox_compile_fixtures.py

A scenario in `tests/reference/scenarios/` is a timed schedule and a hardware configuration, as
qrace-control reads them. The same schedule is built with qblox-scheduler and compiled; the result
goes to `crates/interface/rust/tests/qblox/fixtures/<scenario>.json`, next to the inputs.

A scenario may have a schedule of gates and the name of a device in `tests/reference/devices/`
instead of a timed schedule. qblox-scheduler then compiles the gates too: see
`device_compile_fixtures.py`.

A scenario with `"each_pass_has_a_bin": true` acquires in a loop that the instrument runs. qrace-control
keeps the result of every pass and qblox-scheduler averages them, so the program and the bins of
its sequencers that acquire are not compared.
"""

import argparse
import dataclasses
import enum
import json
import math
from collections.abc import Mapping
from pathlib import Path

import numpy as np
import qblox_scheduler
from qblox_scheduler import QuantumDevice, operations
from qblox_scheduler.backends.graph_compilation import (
    SerialCompilationConfig,
    SerialCompiler,
)
from qblox_scheduler.operations.control_flow_library import LoopOperation, LoopStrategy
from qblox_scheduler.resources import ClockResource
from qblox_scheduler.schedules.schedule import TimeableSchedule

REPOSITORY = Path(__file__).resolve().parents[2]
SCENARIOS = REPOSITORY / "tests/reference/scenarios"
DEVICES = REPOSITORY / "tests/reference/devices"
FIXTURES = REPOSITORY / "crates/interface/rust/tests/qblox/fixtures"
COMPLEX_FIELDS = {"amplitude", "samples", "weights_a", "weights_b"}
WAVEFORM_FIELDS = {"waveforms", "weights"}
UNSTABLE_FIELD = "acq_index_dim_name"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", help="scenarios to write; all of them if none is given")
    names = parser.parse_args().names or sorted(path.stem for path in SCENARIOS.glob("*.json"))

    for name in names:
        scenario = json.loads((SCENARIOS / f"{name}.json").read_text())
        if "schedule" in scenario:
            scenario["device"] = json.loads((DEVICES / f"{scenario['device']}.json").read_text())
            inputs = {"schedule": scenario["schedule"], "device": without_nan(scenario["device"])}
        else:
            inputs = {"timed_schedule": scenario["timed_schedule"]}
        fixture = {
            "reference": f"qblox-scheduler {qblox_scheduler.__version__}",
            **inputs,
            "hardware_config": scenario["hardware_config"],
            **compile_scenario(scenario),
        }
        if scenario.get("each_pass_has_a_bin"):
            # qrace-control keeps the result of every pass of a loop that the instrument runs.
            fixture["each_pass_has_a_bin"] = True
        text = json.dumps(fixture, indent=1, allow_nan=False)
        (FIXTURES / f"{name}.json").write_text(text + "\n")
        print(f"wrote {name}")


def compile_scenario(scenario: dict) -> dict:
    """Compiles a scenario with qblox-scheduler; a scenario it refuses yields the refusal."""
    try:
        if "schedule" in scenario:
            compiled = compile_gates(**scenario)
        else:
            compiled = compile_schedule(scenario["timed_schedule"], scenario["hardware_config"])
    except Exception as error:  # noqa: BLE001 - whatever the reference raises is the fixture
        return {"error": f"{type(error).__name__}: {error}"}
    return {"compiled_instructions": to_stable(to_json(compiled.compiled_instructions))}


def compile_schedule(timed_schedule: dict, hardware_config: dict):
    schedule = TimeableSchedule(timed_schedule.get("name", ""), timed_schedule.get("repetitions", 1))
    for clock, frequency in timed_schedule.get("clocks", {}).items():
        schedule.add_resource(ClockResource(clock, frequency))

    add_operations(schedule, timed_schedule["operations"], 0)

    device = QuantumDevice("device")
    device.hardware_config = hardware_config
    return SerialCompiler("compiler").compile(schedule, device.generate_compilation_config())


def add_operations(schedule: TimeableSchedule, timed_operations: list, start: float) -> None:
    """Adds timed operations at their times, which are counted from the start of the outermost
    schedule; `schedule` starts at `start`."""
    anchor = None
    for timed in timed_operations:
        operation = get_operation(timed)
        if anchor is None:
            assert timed["time"] == start, "the first operation is at the start of its schedule"
            anchor = schedule.add(operation)
        else:
            rel_time = timed["time"] - start
            schedule.add(operation, ref_op=anchor, ref_pt="start", rel_time=rel_time)


def get_operation(timed: dict):
    fields = {key: value for key, value in timed.items() if key not in ("time", "name")}
    if timed["name"] == "LoopOperation":
        # A pass lasts as long as the loop says, whatever is in it.
        body = TimeableSchedule("body")
        idle = {"time": timed["time"], "name": "IdlePulse", "duration": timed["pass_duration"]}
        add_operations(body, [idle, *timed["operations"]], timed["time"])
        return LoopOperation(
            body, repetitions=timed["repetitions"], strategy=LoopStrategy.REALTIME
        )
    if timed["name"] != "ConditionalOperation":
        return getattr(operations, timed["name"])(**to_arguments(fields))
    # The body lasts as long as the conditional says, whatever is in it, but for the 4 ns
    # qblox-scheduler adds for the hardware.
    body = TimeableSchedule("body")
    duration = round(timed["duration"] * 1e9 - 4) * 1e-9
    idle = {"time": timed["time"], "name": "IdlePulse", "duration": duration}
    add_operations(body, [idle, *timed["operations"]], timed["time"])
    return operations.ConditionalOperation(body, fields["feedback_trigger_label"])


def compile_gates(schedule: dict, device: dict, hardware_config: dict):
    """Compiles a schedule of gates, through the device passes and the hardware passes."""
    # Imported here: that module imports this one.
    import device_compile_fixtures as gates

    hardware = QuantumDevice("device")
    hardware.hardware_config = hardware_config
    config = SerialCompilationConfig(
        name="device and hardware passes",
        device_compilation_config=gates.get_device_config(device),
        hardware_compilation_config=hardware.generate_hardware_compilation_config(),
    )
    return SerialCompiler("compiler").compile(gates.get_schedule(schedule), config)


def without_nan(value):
    """A device file has `NaN` where a value is not set; in a fixture that is `null`."""
    if isinstance(value, dict):
        return {key: without_nan(item) for key, item in value.items()}
    if isinstance(value, list):
        return [without_nan(item) for item in value]
    return None if isinstance(value, float) and math.isnan(value) else value


def to_arguments(fields: dict) -> dict:
    """qrace-control writes a complex number as `[real, imaginary]`."""
    return {
        key: to_complex(value) if key in COMPLEX_FIELDS else value for key, value in fields.items()
    }


def to_complex(value):
    if isinstance(value, list) and len(value) == 2 and not isinstance(value[0], list):
        return complex(*value)
    if isinstance(value, list):
        return [to_complex(item) for item in value]
    return value


def to_json(value, parents: tuple = ()):
    """Reduces compiled instructions to plain JSON values. A link back to a parent is null."""
    if any(value is parent for parent in parents):
        return None
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        fields = {field.name: getattr(value, field.name) for field in dataclasses.fields(value)}
        return to_json(fields, (*parents, value))
    if hasattr(value, "model_dump"):
        return to_json(value.model_dump(), parents)
    if isinstance(value, Mapping):
        return {str(key): to_json(item, parents) for key, item in value.items()}
    if isinstance(value, (set, frozenset)):
        return sorted((to_json(item, parents) for item in value), key=repr)
    if isinstance(value, (list, tuple, np.ndarray)):
        return [to_json(item, parents) for item in value]
    if isinstance(value, enum.Enum):
        return to_json(value.value)
    if isinstance(value, (np.integer, np.floating, np.bool_)):
        return value.item()
    if isinstance(value, complex):
        return [value.real, value.imag]
    if value is None or isinstance(value, (bool, int, float, str)):
        return value
    return repr(value)


def to_stable(value):
    """Removes what differs from one run of Python to the next, so fixtures regenerate unchanged.

    qblox-scheduler names a waveform or weight by a hash of its samples, and builds the name of
    an acquisition's dimension from a set of labels; both depend on the interpreter's hash seed.
    A waveform is named by its index instead, and the dimension's name is left out.
    """
    if isinstance(value, list):
        return [to_stable(item) for item in value]
    if not isinstance(value, dict):
        return value
    stable = {}
    for key, item in value.items():
        if key == UNSTABLE_FIELD:
            continue
        if key in WAVEFORM_FIELDS and is_waveforms(item):
            by_index = sorted(item.values(), key=lambda waveform: waveform["index"])
            item = {str(waveform["index"]): waveform for waveform in by_index}
        stable[key] = to_stable(item)
    return stable


def is_waveforms(value) -> bool:
    return isinstance(value, dict) and all(
        isinstance(waveform, dict) and "index" in waveform for waveform in value.values()
    )


if __name__ == "__main__":
    main()
