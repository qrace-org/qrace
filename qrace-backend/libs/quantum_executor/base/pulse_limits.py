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
"""Checks that a job's pulse-level blocks keep to the limits the device's operators set, as
the device is open to whoever MSS lets send to it"""

from typing import Dict, Mapping, Optional, Sequence, Tuple

from libs.device_parameters import BackendConfig, DeviceCalibration
from libs.device_parameters.dtos import PulseLimits
from utils.exc import UnsupportedCircuitError

from .frames import Frame
from .pulses import Capture, FrequencySetting, Play, PulseUse


def check_pulse_limits(
    circuits: Sequence[Optional[PulseUse]],
    shots: int,
    limits: Optional[PulseLimits],
    frame_frequencies: Mapping[str, float],
) -> None:
    """Checks the pulse-level blocks of a job's circuits keep to the device's limits; a job
    of none is not checked

    Each play is checked for its kind of frame, its amplitude and its samples, each change
    of a frame's frequency for how far it moves the frame from its calibrated frequency,
    and each capture for its duration; each frame's energy per shot and over the job, and
    the duration of a circuit's blocks per shot, for theirs.

    Args:
        circuits: what each of the job's circuits does with pulses; none for a circuit
            of gates alone
        shots: the shots of each circuit
        limits: the device's limits; none takes no pulse-level jobs
        frame_frequencies: the calibrated frequency of each of the device's frames, by name

    Raises:
        UnsupportedCircuitError: the device takes no pulse-level jobs: its operators have
            set no pulse limits
        UnsupportedCircuitError: {what}, {value}, is beyond the device's limit of {limit}
        UnsupportedCircuitError: frame {name} is not one of the device's
        UnsupportedCircuitError: {kind} frames may not be played on this device
    """
    pulse_uses = [pulses for pulses in circuits if pulses is not None]
    if not pulse_uses:
        return
    if limits is None:
        raise UnsupportedCircuitError(
            "the device takes no pulse-level jobs: its operators have set no pulse limits"
        )

    job_energies: Dict[str, float] = {}
    for pulses in pulse_uses:
        shot_energies = _check_circuit_pulses(pulses, limits, frame_frequencies)
        for frame, energy in shot_energies.items():
            job_energies[frame] = job_energies.get(frame, 0.0) + energy * shots
    for frame, energy in job_energies.items():
        limit = _get_kind_limit(limits.max_energy_per_job, frame)
        _check_at_most(f"the energy on {frame} over the job", energy, limit)


def get_calibrated_frame_frequencies(backend_config: BackendConfig) -> Dict[str, float]:
    """Gets the calibrated frequency of each frame the device publishes, from its
    calibration: each qubit's drive and readout, and each coupler's flux at its CZ's

    Args:
        backend_config: the device's backend config, with its calibration

    Returns:
        the frequencies in hertz, by the frames' names, e.g. q12_drive; a frame of no
        calibrated frequency, as of a device not calibrated, is left out
    """
    if backend_config.calibration_config is None:
        return {}
    calibration = DeviceCalibration.from_config(backend_config)
    frequencies = {}
    for qubit in calibration.qubits:
        if qubit.frequency is not None:
            frequencies[f"q{qubit.id:02d}_drive"] = float(qubit.frequency.value)
    for resonator in calibration.resonators or []:
        if resonator.frequency is not None:
            frequencies[f"q{resonator.id:02d}_readout"] = float(
                resonator.frequency.value
            )
    for coupler in calibration.couplers or []:
        if coupler.frequency is not None and coupler.full_name:
            qubits = (int(q.lstrip("q")) for q in coupler.full_name.split("_"))
            name = "_".join(f"q{qubit_id:02d}" for qubit_id in qubits)
            frequencies[f"{name}_coupler"] = float(coupler.frequency.value)
    return frequencies


def _check_circuit_pulses(
    pulses: PulseUse, limits: PulseLimits, frame_frequencies: Mapping[str, float]
) -> Dict[str, float]:
    """Checks a circuit's pulses keep to the limits, and gets each frame's energy in a
    shot

    Raises:
        UnsupportedCircuitError: {what}, {value}, is beyond the device's limit of {limit}
        UnsupportedCircuitError: frame {name} is not one of the device's
        UnsupportedCircuitError: {kind} frames may not be played on this device
    """
    energies: Dict[str, float] = {}
    for op in pulses.operations:
        calibrated = _get_calibrated_frequency(op.frame, frame_frequencies)
        if isinstance(op, Play):
            _check_play(op, limits)
            energies[op.frame] = energies.get(op.frame, 0.0) + op.energy
        elif isinstance(op, FrequencySetting):
            _check_at_most(
                f"moving {op.frame} from its calibrated frequency",
                abs(op.frequency - calibrated),
                limits.max_frequency_offset,
                unit=(1e6, "MHz"),
            )
        elif isinstance(op, Capture):
            _check_at_most(
                f"a capture on {op.frame}",
                op.duration,
                limits.max_capture_duration,
                unit=(1e-6, "us"),
            )

    _check_at_most(
        "the pulse-level blocks of a shot",
        pulses.duration,
        limits.max_pulse_duration,
        unit=(1e-6, "us"),
    )
    for frame, energy in energies.items():
        limit = _get_kind_limit(limits.max_energy_per_shot, frame)
        _check_at_most(f"the energy on {frame} in a shot", energy, limit)
    return energies


def _check_play(play: Play, limits: PulseLimits) -> None:
    """Checks a play keeps to the limits of its frame's kind

    Raises:
        UnsupportedCircuitError: {what}, {value}, is beyond the device's limit of {limit}
        UnsupportedCircuitError: {kind} frames may not be played on this device
    """
    _check_at_most(
        f"the amplitude of a waveform on {play.frame}",
        play.peak,
        _get_kind_limit(limits.max_amplitude, play.frame),
    )
    _check_at_most(
        f"the samples of a waveform on {play.frame}",
        play.num_samples,
        limits.max_samples_per_waveform,
    )


def _get_calibrated_frequency(
    frame: str, frame_frequencies: Mapping[str, float]
) -> float:
    """Gets the frame's calibrated frequency

    Raises:
        UnsupportedCircuitError: frame {name} is not one of the device's
    """
    if frame not in frame_frequencies:
        raise UnsupportedCircuitError(f"frame {frame} is not one of the device's")
    return frame_frequencies[frame]


def _get_kind_limit(limits_by_kind: Mapping[str, float], frame: str) -> float:
    """Gets the limit of the frame's kind

    Raises:
        UnsupportedCircuitError: {kind} frames may not be played on this device
    """
    kind = Frame.from_name(frame).kind
    if kind not in limits_by_kind:
        raise UnsupportedCircuitError(f"{kind} frames may not be played on this device")
    return limits_by_kind[kind]


def _check_at_most(
    what: str, value: float, limit: float, unit: Tuple[float, str] = (1.0, "")
) -> None:
    """Checks the value of what is described is at most the limit, both shown in the unit
    of the given size and name

    Raises:
        UnsupportedCircuitError: {what}, {value}, is beyond the device's limit of {limit}
    """
    if value > limit * (1 + 1e-9):
        size, name = unit
        raise UnsupportedCircuitError(
            f"{what}, {value / size:.6g} {name}, is beyond the device's limit of "
            f"{limit / size:.6g} {name}".replace(" ,", ",").rstrip()
        )
