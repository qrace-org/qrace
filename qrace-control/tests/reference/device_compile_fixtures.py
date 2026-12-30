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

"""Writes the timed schedule qblox-scheduler compiles each gate-level scenario to.

    uv run --python 3.12 --with qblox-scheduler==1.1.1 \
        tests/reference/device_compile_fixtures.py

A scenario in `tests/reference/gate_scenarios/` is a schedule, as qrace-control reads it, and the name
of a device in `tests/reference/devices/`, with the values to change in it and its scheduling
strategy if that is not `asap`. The same schedule is
built with qblox-scheduler and taken through its device passes; the result goes to
`crates/interface/rust/tests/schedule/fixtures/<scenario>.json`, next to the inputs.

qblox-scheduler 1.1.1 reads a device file only with the classes of qblox-applications, which is
not published. `get_device_config` stands in for them: it gives each gate the factory of
qblox-scheduler that the transmon element of quantify-scheduler gave it.
"""

import argparse
import base64
import json
from pathlib import Path

import numpy as np
import qblox_scheduler
from qblox_compile_fixtures import to_arguments, without_nan
from qblox_scheduler import operations
from qblox_scheduler.backends.graph_compilation import (
    DeviceCompilationConfig,
    OperationCompilationConfig,
    SerialCompilationConfig,
    SerialCompiler,
)
from qblox_scheduler.operations import (
    composite_factories,
    measurement_factories,
    pulse_factories,
    pulse_library,
)
from qblox_scheduler.operations.conditional_reset import ConditionalReset
from qblox_scheduler.operations.control_flow_library import (
    ConditionalOperation,
    LoopOperation,
    LoopStrategy,
)
from qblox_scheduler.resources import ClockResource
from qblox_scheduler.schedules.schedule import TimeableSchedule, TimeableScheduleBase

REPOSITORY = Path(__file__).resolve().parents[2]
SCENARIOS = REPOSITORY / "tests/reference/gate_scenarios"
DEVICES = REPOSITORY / "tests/reference/devices"
FIXTURES = REPOSITORY / "crates/interface/rust/tests/schedule/fixtures"
TRIGGER_PROTOCOLS = {
    "TriggerCount", "TriggerCountDistribution", "ThresholdedTriggerCount", "Timetag", "TimetagTrace",
}
GATES_OF_SEVERAL_QUBITS = {"H", "Reset", "Measure"}
GATES_OF_TWO_QUBITS = {"CZ", "CNOT"}
GATES_OF_ONE_QUBIT = {
    "Rxy", "Rz", "X", "Y", "X90", "Y90", "Z", "Z90", "S", "SDagger", "T", "TDagger",
}  # fmt: skip
TIMING_FIELDS = ("label", "rel_time", "ref_op", "ref_pt", "ref_pt_new")
MORE_CONSTRAINTS = "timing_constraints"
FIXED_RXY = {"X": (180.0, 0.0), "X90": (90.0, 0.0), "Y": (180.0, 90.0), "Y90": (90.0, 90.0)}
FIXED_RZ = {"Z": 180.0, "Z90": 90.0, "S": 90.0, "SDagger": -90.0, "T": 45.0, "TDagger": -45.0}
PULSE_NAMES = {
    "qblox_scheduler.waveforms.square": "SquarePulse",
    "qblox_scheduler.waveforms.drag": "DRAGPulse",
    "qblox_scheduler.waveforms.gaussian": "GaussPulse",
    "qblox_scheduler.waveforms.ramp": "RampPulse",
    "qblox_scheduler.waveforms.soft_square": "SoftSquarePulse",
}
CLOCKS_WITHOUT_FREQUENCY = ("cl0.baseband", "digital")
START_OF_REPETITION = 4e-9


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", help="scenarios to write; all of them if none is given")
    names = parser.parse_args().names or sorted(path.stem for path in SCENARIOS.glob("*.json"))

    for name in names:
        scenario = json.loads((SCENARIOS / f"{name}.json").read_text())
        device = json.loads((DEVICES / f"{scenario['device']}.json").read_text())
        for element, changes in scenario.get("device_changes", {}).items():
            for group, values in changes.items():
                device["elements"][element][group].update(values)
        if "scheduling_strategy" in scenario:
            device["scheduling_strategy"] = scenario["scheduling_strategy"]
        for edge, changes in scenario.get("edge_changes", {}).items():
            for group, values in changes.items():
                device["edges"][edge][group].update(values)
        fixture = {
            "reference": f"qblox-scheduler {qblox_scheduler.__version__}",
            "description": scenario["description"],
            "device": without_nan(device),
            "schedule": scenario["schedule"],
            **compile_scenario(scenario["schedule"], device),
        }
        text = json.dumps(fixture, indent=1, allow_nan=False)
        (FIXTURES / f"{name}.json").write_text(text + "\n")
        print(f"wrote {name}")


def compile_scenario(schedule: dict, device: dict) -> dict:
    """Compiles a scenario with qblox-scheduler; a scenario it refuses yields the refusal."""
    try:
        config = SerialCompilationConfig(
            name="device passes only",
            device_compilation_config=get_device_config(device),
            hardware_compilation_config=None,
        )
        compiled = SerialCompiler("compiler").compile(get_schedule(schedule), config)
        return {"timed_schedule": get_timed_schedule(compiled)}
    except Exception as error:  # noqa: BLE001 - whatever the reference raises is the fixture
        return {"error": f"{type(error).__name__}: {error}"}


def get_device_config(device: dict) -> DeviceCompilationConfig:
    elements, clocks = {}, {}
    for name, element in device["elements"].items():
        assert element["element_type"] == "BasicTransmonElement", element["element_type"]
        elements[name] = get_element_config(name, element)
        frequencies = element["clock_freqs"]
        clocks[f"{name}.01"] = frequencies["f01"]
        clocks[f"{name}.12"] = frequencies["f12"]
        clocks[f"{name}.ro"] = frequencies["readout"]
    return DeviceCompilationConfig(
        elements=elements,
        clocks=clocks,
        edges={name: get_edge_config(edge, device) for name, edge in device["edges"].items()},
        scheduling_strategy=device.get("scheduling_strategy", "asap"),
    )


def get_edge_config(edge: dict, device: dict) -> dict[str, OperationCompilationConfig]:
    """What the composite square edge of quantify-scheduler gives a CZ."""
    assert edge["edge_type"] == "CompositeSquareEdge", edge["edge_type"]
    parent, child, cz = edge["parent_element_name"], edge["child_element_name"], edge["cz"]
    return {
        "CZ": OperationCompilationConfig(
            factory_func=pulse_factories.composite_square_pulse,
            factory_kwargs={
                "square_port": device["elements"][parent]["ports"]["flux"],
                "square_clock": "cl0.baseband",
                "square_amp": cz["square_amp"],
                "square_duration": cz["square_duration"],
                "virt_z_parent_qubit_phase": cz["parent_phase_correction"],
                "virt_z_parent_qubit_clock": f"{parent}.01",
                "virt_z_child_qubit_phase": cz["child_phase_correction"],
                "virt_z_child_qubit_clock": f"{child}.01",
            },
        ),
    }


def get_element_config(name: str, element: dict) -> dict[str, OperationCompilationConfig]:
    rxy, measure, ports = element["rxy"], element["measure"], element["ports"]
    clock = f"{name}.01"
    rxy_arguments = {
        "amp180": rxy["amp180"],
        "beta": rxy["beta"],
        "port": ports["microwave"],
        "clock": clock,
        "duration": rxy["duration"],
    }
    weights_a, weights_b = get_array(measure["acq_weights_a"]), get_array(measure["acq_weights_b"])
    has_weights = len(weights_a) > 0 and len(weights_b) > 0
    config = {
        "reset": OperationCompilationConfig(
            factory_func=pulse_library.IdlePulse,
            factory_kwargs={"duration": element["reset"]["duration"]},
        ),
        "Rxy": OperationCompilationConfig(
            factory_func=pulse_factories.rxy_drag_pulse,
            factory_kwargs=rxy_arguments,
            gate_info_factory_kwargs=["theta", "phi"],
        ),
        "Rz": OperationCompilationConfig(
            factory_func=pulse_factories.phase_shift,
            factory_kwargs={"clock": clock},
            gate_info_factory_kwargs=["theta"],
        ),
        "H": OperationCompilationConfig(
            factory_func=composite_factories.hadamard_as_y90z,
            factory_kwargs={"qubit": name},
        ),
        "measure": OperationCompilationConfig(
            factory_func=measurement_factories._dispersive_measurement,
            factory_kwargs={
                "port": ports["readout"],
                "clock": f"{name}.ro",
                "pulse_type": measure["pulse_type"],
                "pulse_amp": measure["pulse_amp"],
                "pulse_duration": measure["pulse_duration"],
                "gate_pulse_amp": None,
                "gate_port": None,
                "acq_delay": measure["acq_delay"],
                "acq_duration": measure["integration_time"],
                "acq_label": measure["acq_label"],
                "acq_protocol_default": "IQIntegration",
                "reset_clock_phase": measure["reset_clock_phase"],
                "acq_weights_a": weights_a if has_weights else None,
                "acq_weights_b": weights_b if has_weights else None,
                "acq_rotation": measure["acq_rotation"],
                "acq_threshold": measure["acq_threshold"],
                "num_points": None,
                "freq": None,
            },
            gate_info_factory_kwargs=[
                "acq_label_override",
                "coords",
                "acq_protocol",
                "average_segment_repetitions",
                "feedback_trigger_label",
            ],
        ),
    }
    for gate, (theta, phi) in FIXED_RXY.items():
        config[gate] = OperationCompilationConfig(
            factory_func=pulse_factories.rxy_drag_pulse,
            factory_kwargs={**rxy_arguments, "theta": theta, "phi": phi},
        )
    for gate, theta in FIXED_RZ.items():
        config[gate] = OperationCompilationConfig(
            factory_func=pulse_factories.phase_shift,
            factory_kwargs={"clock": clock, "theta": theta},
        )
    return config


def get_array(value) -> list[float]:
    """A list, or an array as qblox-scheduler writes it: base64 of 64-bit floats in JSON."""
    if isinstance(value, list):
        return value
    assert value["dtype"] == "float64", value["dtype"]
    if isinstance(value["data"], list):
        return value["data"]
    return np.frombuffer(base64.b64decode(value["data"]), dtype="<f8").tolist()


def get_schedule(schedule: dict) -> TimeableSchedule:
    built = TimeableSchedule(schedule.get("name", ""), schedule.get("repetitions", 1))
    for clock, frequency in schedule.get("clocks", {}).items():
        built.add_resource(ClockResource(clock, frequency))
    for entry in schedule["operations"]:
        timing = {key: entry[key] for key in TIMING_FIELDS if key in entry}
        fields = {
            key: value
            for key, value in entry.items()
            if key not in TIMING_FIELDS and key not in ("name", MORE_CONSTRAINTS)
        }
        schedulable = built.add(get_operation(entry["name"], fields), **timing)
        for constraint in entry.get(MORE_CONSTRAINTS, []):
            schedulable.add_timing_constraint(**constraint)
    return built


def get_operation(name: str, fields: dict):
    overrides = fields.pop("device_overrides", {})
    if name == "Schedule":
        return get_schedule(fields["schedule"])
    if name == "LoopOperation":
        body = dict(fields["body"])
        return LoopOperation(
            body=get_operation(body.pop("name"), body),
            repetitions=fields["repetitions"],
            strategy=LoopStrategy.UNROLLED,
        )
    if name == "ConditionalOperation":
        body = dict(fields["body"])
        return ConditionalOperation(
            body=get_operation(body.pop("name"), body),
            feedback_trigger_label=fields["feedback_trigger_label"],
        )
    if name == "ConditionalReset":
        return ConditionalReset(fields.pop("qubit"), **fields)
    if name in GATES_OF_SEVERAL_QUBITS:
        return getattr(operations, name)(*fields.pop("qubits"), **fields, **overrides)
    if name in GATES_OF_TWO_QUBITS:
        return getattr(operations, name)(fields.pop("qC"), fields.pop("qT"), **fields, **overrides)
    if name in GATES_OF_ONE_QUBIT:
        return getattr(operations, name)(**fields, **overrides)
    assert not overrides, f"{name} is not a gate"
    return getattr(operations, name)(**to_arguments(fields))


def get_timed_schedule(compiled) -> dict:
    """The schedule as qrace-control's timed schedule: its operations in order of time."""
    schedule, repetitions = get_one_repetition(compiled)
    leaves = get_leaves(schedule, 0.0)
    # A sort keeps the order of operations at the same nanosecond.
    leaves.sort(key=lambda leaf: round(leaf[0] * 1e9))
    return {
        "name": schedule["name"],
        "repetitions": repetitions,
        "clocks": dict(sorted(get_clocks(compiled).items())),
        "operations": [get_timed_operation(time, operation) for time, operation in leaves],
    }


def get_timed_operation(time: float, operation) -> dict:
    if not isinstance(operation, ConditionalOperation):
        return {"time": time, **get_fields(operation)}
    # What it plays, at times from the start of the schedule.
    leaves = get_leaves(operation.body, time)
    leaves.sort(key=lambda leaf: round(leaf[0] * 1e9))
    return {
        "time": time,
        "name": "ConditionalOperation",
        "feedback_trigger_label": operation.data["control_flow_info"]["feedback_trigger_label"],
        "duration": operation.duration,
        "operations": [get_timed_operation(inner, leaf) for inner, leaf in leaves],
    }


def get_one_repetition(compiled) -> tuple[TimeableScheduleBase, int]:
    """The schedule as it was written. The passes wrap it in a loop over its repetitions, where
    it comes after a reset of the phase of every clock and 4 ns of nothing."""
    (schedulable,) = compiled.schedulables.values()
    loop = compiled.operations[schedulable["operation_id"]]
    assert isinstance(loop, LoopOperation), type(loop)
    assert loop.data["control_flow_info"]["is_schedule_repetition"]
    last = list(loop.body.schedulables.values())[-1]
    assert abs(last["abs_time"] - START_OF_REPETITION) < 1e-15, last["abs_time"]
    schedule = loop.body.operations[last["operation_id"]]
    assert isinstance(schedule, TimeableScheduleBase), type(schedule)
    return schedule, loop.data["control_flow_info"]["repetitions"]


def get_leaves(operation, start: float) -> list:
    if not isinstance(operation, TimeableScheduleBase):
        return [(start, operation)]
    leaves = []
    for schedulable in operation.schedulables.values():
        inner = operation.operations[schedulable["operation_id"]]
        leaves += get_leaves(inner, start + schedulable["abs_time"])
    return leaves


def get_clocks(operation) -> dict[str, float]:
    clocks = {}
    if isinstance(operation, TimeableScheduleBase):
        for name, resource in operation.resources.items():
            if name not in CLOCKS_WITHOUT_FREQUENCY:
                clocks[name] = resource["freq"]
        for inner in operation.operations.values():
            clocks.update(get_clocks(inner))
    elif isinstance(operation, (LoopOperation, ConditionalOperation)):
        clocks.update(get_clocks(operation.body))
    return clocks


def get_fields(operation) -> dict:
    if operation.data["pulse_info"]:
        return get_pulse_fields(operation.data["pulse_info"])
    return get_acquisition_fields(operation.data["acquisition_info"])


def get_pulse_fields(info: dict) -> dict:
    if info["wf_func"] is not None:
        left_out = ("wf_func", "nr_sigma") + (("sigma",) if info.get("sigma") is None else ())
        fields = {key: to_plain(value) for key, value in info.items() if key not in left_out}
        return {"name": PULSE_NAMES[info["wf_func"]], **fields}
    clock = info["clock"]
    if info.get("reset_clock_phase"):
        return {"name": "ResetClockPhase", "clock": clock}
    if "phase_shift" in info:
        return {"name": "ShiftClockPhase", "phase_shift": info["phase_shift"], "clock": clock}
    assert info["port"] is None and set(info) == {"wf_func", "duration", "port", "clock"}, info
    return {"name": "IdlePulse", "duration": info["duration"]}


def get_acquisition_fields(info: dict) -> dict:
    protocol = info["protocol"]
    fields = {
        "port": info["port"],
        "clock": info["clock"],
        "duration": info["duration"],
        "acq_label": str(info["acq_label"]),
    }
    if protocol == "Trace":
        return {"name": "Trace", **fields}
    if protocol in TRIGGER_PROTOCOLS:
        return {"name": protocol, **fields, **get_trigger_fields(info)}
    fields["average_segment_repetitions"] = bool(info["average_segment_repetitions"])
    if protocol == "SSBIntegrationComplex":
        return {"name": "IQIntegration", **fields}
    if protocol == "NumericalSeparatedWeightedIntegration":
        weights = [np.real(waveform["samples"]).tolist() for waveform in info["waveforms"]]
        return {"name": "IQIntegration", **fields, "weights_a": weights[0], "weights_b": weights[1]}
    assert protocol == "ThresholdedIQIntegration", protocol
    fields["acq_rotation"] = info["acq_rotation"]
    fields["acq_threshold"] = info["acq_threshold"]
    if info.get("feedback_trigger_label") is not None:
        fields["feedback_trigger_label"] = info["feedback_trigger_label"]
    return {"name": "ThresholdedIQIntegration", **fields}


def get_trigger_fields(info: dict) -> dict:
    """The fields of an acquisition that counts triggers or records their times: those that
    are not what qrace-control leaves out."""
    fields = {}
    if "average_segment_repetitions" in info:
        fields["average_segment_repetitions"] = bool(info["average_segment_repetitions"])
    for key in ("fine_start_delay", "fine_end_delay"):
        if info.get(key):
            fields[key] = info[key]
    for key in ("time_source", "time_ref"):
        # The times of a trace are always those of its first trigger on: it has no source.
        if key in info and (key, info["protocol"]) != ("time_source", "TimetagTrace"):
            fields[key] = str(getattr(info[key], "value", info[key]))
    if info.get("time_ref_port") is not None:
        fields["time_ref_port"] = info["time_ref_port"]
    if "thresholded_trigger_count" in info:
        count = info["thresholded_trigger_count"]
        fields["threshold"] = count["threshold"]
        fields["feedback_trigger_condition"] = str(getattr(count["condition"], "value", count["condition"]))
    return fields


def to_plain(value):
    if isinstance(value, complex):
        return value.real if value.imag == 0 else [value.real, value.imag]
    if isinstance(value, (np.integer, np.floating, np.bool_)):
        return value.item()
    return value


if __name__ == "__main__":
    main()
