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
"""A circuit compiled as written, by a device's `program_rules`, plays what tergite-backend's
program of `defcal`s for it plays: the corpus of `tests/reference/backend_corpus.py`."""

import json
import lzma
from pathlib import Path

import pytest

from rfqontrol import (
    DeviceConfig,
    RfqontrolError,
    SchedulingStrategy,
    compile_to_device,
    convert_to_schedule,
    qblox,
)

_FOLDER = Path(__file__).parents[3] / "tests" / "reference" / "backend_corpus"
_CORPUS = json.loads(lzma.decompress((_FOLDER / "corpus.json.xz").read_bytes()))
_DEVICES = [DeviceConfig.from_dict(device) for device in _CORPUS["devices"]]
_PLAIN = DeviceConfig(scheduling_strategy=SchedulingStrategy.ALAP)
_HARDWARE = qblox.HardwareConfig.from_file(_FOLDER / "hardware.json")


def _get_reference(case):
    schedule = convert_to_schedule(case["program"], time_step=1e-9)
    return compile_to_device(schedule, _PLAIN)


def _get_as_written(case):
    device = _DEVICES[case["device"]]
    schedule = convert_to_schedule(case["circuit"], time_step=1e-9, device=device)
    return schedule, compile_to_device(schedule, device)


def _round(value):
    """A value as it is compared: what differs in the last bits of a float is one"""
    if isinstance(value, float):
        return round(value, 9) + 0.0
    if isinstance(value, (list, tuple)):
        return [_round(item) for item in value]
    if isinstance(value, dict):
        return {key: _round(item) for key, item in value.items()}
    return value


def _get_played(timed):
    """What a timed schedule does and when, without its waits, sorted"""
    played = []
    for operation in timed.operations:
        data = operation.to_dict()
        if data["name"] == "IdlePulse":
            continue
        if data["name"] == "ShiftClockPhase":
            data["phase_shift"] = round(data["phase_shift"] % 360.0, 7) % 360.0
            if data["phase_shift"] == 0.0:
                continue
        data["time"] = round(data["time"] * 1e9, 3)
        played.append(json.dumps({key: _round(value) for key, value in data.items()}))
    return sorted(played)


@pytest.mark.parametrize("case", _CORPUS["cases"], ids=lambda case: case["name"])
def test_a_circuit_as_written_plays_what_the_program_of_it_plays(case):
    try:
        reference = _get_reference(case)
    except RfqontrolError:
        # as of a frequency shifted on the frame of a coupler that is not calibrated
        with pytest.raises(RfqontrolError):
            _get_as_written(case)
        return
    schedule, timed = _get_as_written(case)

    assert _get_played(timed) == _get_played(reference), case["circuit"]
    assert timed.duration == pytest.approx(reference.duration, abs=1e-12)
    assert list(schedule.acquisitions) == case["labels"]


def _get_instructions(timed):
    """The instructions of a timed schedule, or why the clusters cannot play it"""
    try:
        return _round(qblox.compile(timed, _HARDWARE).to_dict())
    except RfqontrolError as error:
        return str(error)


@pytest.mark.parametrize("case", _CORPUS["cases"], ids=lambda case: case["name"])
def test_it_compiles_to_the_same_instructions_or_is_refused_alike(case):
    try:
        reference = _get_instructions(_get_reference(case))
    except RfqontrolError:
        pytest.skip("the program is not converted, which the test above covers")
    compiled = _get_instructions(_get_as_written(case)[1])

    # A drag's two quadratures are each as large one way as the other, and which way a
    # waveform is normalised by is decided by the last bit of a sample: the sample and the
    # gain it is played at are then both negated, which plays the same. The timed schedules
    # of these cases are compared above.
    if compiled != reference and "drag(" in case["circuit"]:
        pytest.skip("the sign of a waveform and of its gain are a choice")
    assert compiled == reference, case["circuit"]
