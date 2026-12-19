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

"""Writes what qblox-scheduler compiles each scenario to, for rfqontrol's tests to compare with.

    uv run --python 3.12 --with qblox-scheduler==1.1.1 \
        tests/reference/qblox_compile_fixtures.py

A scenario in `tests/reference/scenarios/` is a timed schedule and a hardware configuration, as
rfqontrol reads them. The same schedule is built with qblox-scheduler and compiled; the result
goes to `crates/rfqontrol-qblox/tests/fixtures/<scenario>.json`, next to the inputs.
"""

import argparse
import dataclasses
import enum
import json
from collections.abc import Mapping
from pathlib import Path

import numpy as np
import qblox_scheduler
from qblox_scheduler import QuantumDevice, operations
from qblox_scheduler.backends.graph_compilation import SerialCompiler
from qblox_scheduler.resources import ClockResource
from qblox_scheduler.schedules.schedule import TimeableSchedule

REPOSITORY = Path(__file__).resolve().parents[2]
SCENARIOS = REPOSITORY / "tests/reference/scenarios"
FIXTURES = REPOSITORY / "crates/rfqontrol-qblox/tests/fixtures"
COMPLEX_FIELDS = {"amplitude", "samples", "weights_a", "weights_b"}
WAVEFORM_FIELDS = {"waveforms", "weights"}
UNSTABLE_FIELD = "acq_index_dim_name"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", help="scenarios to write; all of them if none is given")
    names = parser.parse_args().names or sorted(path.stem for path in SCENARIOS.glob("*.json"))

    for name in names:
        scenario = json.loads((SCENARIOS / f"{name}.json").read_text())
        fixture = {
            "reference": f"qblox-scheduler {qblox_scheduler.__version__}",
            "timed_schedule": scenario["timed_schedule"],
            "hardware_config": scenario["hardware_config"],
            **compile_scenario(scenario),
        }
        (FIXTURES / f"{name}.json").write_text(json.dumps(fixture, indent=1) + "\n")
        print(f"wrote {name}")


def compile_scenario(scenario: dict) -> dict:
    """Compiles a scenario with qblox-scheduler; a scenario it refuses yields the refusal."""
    try:
        compiled = compile_schedule(scenario["timed_schedule"], scenario["hardware_config"])
    except Exception as error:  # noqa: BLE001 - whatever the reference raises is the fixture
        return {"error": f"{type(error).__name__}: {error}"}
    return {"compiled_instructions": to_stable(to_json(compiled.compiled_instructions))}


def compile_schedule(timed_schedule: dict, hardware_config: dict):
    schedule = TimeableSchedule(timed_schedule.get("name", ""), timed_schedule.get("repetitions", 1))
    for clock, frequency in timed_schedule.get("clocks", {}).items():
        schedule.add_resource(ClockResource(clock, frequency))

    anchor = None
    for timed in timed_schedule["operations"]:
        fields = {key: value for key, value in timed.items() if key not in ("time", "name")}
        operation = getattr(operations, timed["name"])(**to_arguments(fields))
        if anchor is None:
            assert timed["time"] == 0, "the first operation of a scenario is at time 0"
            anchor = schedule.add(operation)
        else:
            schedule.add(operation, ref_op=anchor, ref_pt="start", rel_time=timed["time"])

    device = QuantumDevice("device")
    device.hardware_config = hardware_config
    return SerialCompiler("compiler").compile(schedule, device.generate_compilation_config())


def to_arguments(fields: dict) -> dict:
    """rfqontrol writes a complex number as `[real, imaginary]`."""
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
