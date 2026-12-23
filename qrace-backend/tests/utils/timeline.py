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
"""What a compiled schedule plays, on the clusters' grid of samples: its pulses, the changes
of its clocks and its acquisitions"""

import math
from bisect import bisect_right
from dataclasses import dataclass, field
from typing import Any, Dict, Hashable, List, Optional, Tuple

import numpy as np

# the clusters' sampling interval, in seconds
SAMPLE = 1e-9


@dataclass(frozen=True)
class Pulse:
    """A pulse, its envelope sampled on the clusters' grid, from its first sample"""

    start: int
    port: str
    clock: str
    samples: np.ndarray
    # the same for pulses of the same samples
    key: Hashable

    @property
    def end(self) -> int:
        """The sample after its last"""
        return self.start + len(self.samples)


@dataclass(frozen=True)
class ClockChange:
    """A change of a clock: its phase reset to 0, shifted by turns, or its frequency set,
    to its own again where none"""

    start: int
    clock: str
    is_reset: bool = False
    phase_shift: float = 0.0
    frequency: Optional[float] = None
    is_frequency_set: bool = False


@dataclass(frozen=True)
class Loop:
    """A loop around an acquisition

    Attributes:
        repetitions: how many times its body runs
        iteration: the iteration the acquisition is in, if the loop is unrolled; None if
            its body plays once for all its iterations
    """

    repetitions: int
    iteration: Optional[int] = None


@dataclass(frozen=True)
class Acquisition:
    """An acquisition, with the loops it is in, outermost first"""

    start: int
    duration: int
    port: str
    clock: str
    channel: Hashable
    bin_mode: str
    protocol: str
    label: Tuple[Optional[str], ...] = ()
    loops: Tuple[Loop, ...] = ()


@dataclass
class Timeline:
    """What a compiled schedule plays, each in the order of its start"""

    repetitions: int
    pulses: List[Pulse] = field(default_factory=list)
    clock_changes: List[ClockChange] = field(default_factory=list)
    acquisitions: List[Acquisition] = field(default_factory=list)
    # each clock's frequency where no change sets it, in hertz
    frequencies: Dict[str, float] = field(default_factory=dict)


class Clocks:
    """The clocks of a timeline, their phases in turns and their frequencies at each sample,
    as the clusters' oscillators keep them: phase continuous across a change of frequency,
    from 0 at the start of each repetition"""

    def __init__(self, timeline: Timeline) -> None:
        """
        Args:
            timeline: the timeline whose clocks these are
        """
        self._starts: Dict[str, List[int]] = {}
        # each change's sample, phase then and frequency after it
        self._states: Dict[str, List[Tuple[int, float, float]]] = {}
        for clock, frequency in timeline.frequencies.items():
            self._starts[clock] = [0]
            self._states[clock] = [(0, 0.0, frequency)]
        for change in sorted(timeline.clock_changes, key=lambda item: item.start):
            if change.clock not in self._states:
                continue
            start, phase, frequency = self._get_state(change.clock, change.start)
            phase = _get_phase(phase, frequency, change.start - start)
            if change.is_reset:
                phase = 0.0
            phase = (phase + change.phase_shift) % 1.0
            if change.is_frequency_set:
                frequency = (
                    timeline.frequencies[change.clock]
                    if change.frequency is None
                    else change.frequency
                )
            self._starts[change.clock].append(change.start)
            self._states[change.clock].append((change.start, phase, frequency))

    def get_frequency(self, clock: str, sample: int) -> float:
        """Gets the clock's frequency at the sample, in hertz

        Args:
            clock: the clock's name
            sample: the sample

        Returns:
            its frequency

        Raises:
            KeyError: the clock has no frequency
        """
        return self._get_state(clock, sample)[2]

    def get_phases(self, clock: str, samples: np.ndarray) -> np.ndarray:
        """Gets the clock's phase at each of the samples, in turns, as of the state at the
        first: none of its changes after the first is applied

        Args:
            clock: the clock's name
            samples: the samples, the first the earliest

        Returns:
            its phase at each, in [0, 1)

        Raises:
            KeyError: the clock has no frequency
        """
        start, phase, frequency = self._get_state(clock, int(samples[0]))
        return _get_phase(phase, frequency, np.asarray(samples) - start)

    def _get_state(self, clock: str, sample: int) -> Tuple[int, float, float]:
        """Gets the last change of the clock at or before the sample"""
        position = bisect_right(self._starts[clock], sample) - 1
        return self._states[clock][max(position, 0)]


def get_timeline(schedule: Any, timed: Any) -> Timeline:
    """Gets what a schedule rfqontrol compiled for a device plays

    Args:
        schedule: the schedule of the program, which gives its clocks' frequencies
        timed: the schedule compiled to the device, which times each operation

    Returns:
        its timeline

    Raises:
        ValueError: the timeline holds no {operation}
    """
    timeline = Timeline(
        repetitions=timed.repetitions,
        frequencies=dict(schedule.to_dict()["clocks"]),
    )
    for operation in timed.operations:
        values = operation.to_dict()
        name, start = values["name"], round(operation.time / SAMPLE)
        clock = values.get("clock")
        if name == "IdlePulse":
            continue
        if name == "ShiftClockPhase":
            turns = values["phase_shift"] / 360
            timeline.clock_changes.append(ClockChange(start, clock, phase_shift=turns))
        elif name == "SetClockFrequency":
            timeline.clock_changes.append(
                ClockChange(
                    start, clock, frequency=values["frequency"], is_frequency_set=True
                )
            )
        elif name in ("SquarePulse", "NumericalPulse"):
            samples = _get_samples(values, round(operation.duration / SAMPLE))
            timeline.pulses.append(
                Pulse(start, values["port"], clock, samples, samples.tobytes())
            )
        elif name == "IQIntegration":
            timeline.acquisitions.append(
                Acquisition(
                    start=start,
                    duration=round(operation.duration / SAMPLE),
                    port=values["port"],
                    clock=clock,
                    channel=values["acq_label"],
                    # the name qblox-scheduler gave the protocol, as the snapshots have it
                    protocol="SSBIntegrationComplex",
                    bin_mode="append",
                )
            )
        else:
            raise ValueError(f"the timeline holds no {name}")
    return timeline


def _get_samples(values: Dict[str, Any], count: int) -> np.ndarray:
    """Gets the samples of a square or a numerical pulse, a nanosecond apart"""
    if values["name"] == "SquarePulse":
        level = values["amplitude"] * np.exp(1j * np.radians(values["phase"]))
        return np.full(count, level, complex)
    samples = np.asarray(values["samples"], float)[:count]
    # a complex sample is [real, imaginary], a real one a number
    if samples.ndim == 2:
        samples = samples[:, 0] + 1j * samples[:, 1]
    return samples * values["amplitude"] * np.exp(1j * np.radians(values["phase"]))


def get_turns(frequency: float, samples: Any) -> Any:
    """Gets the turns of a frequency over the samples, modulo 1

    Args:
        frequency: the frequency, in hertz
        samples: a number of samples, or an array of them

    Returns:
        the turns, in [0, 1)
    """
    return (math.fmod(frequency * SAMPLE, 1.0) * samples) % 1.0


def _get_phase(phase: float, frequency: float, samples: Any) -> Any:
    """Gets the phase, in turns, after the samples at the frequency, from the phase"""
    return (phase + get_turns(frequency, samples)) % 1.0
