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
"""The pulses of a device's gates on the rfqontrol executor, from its calibration"""

import math
from dataclasses import dataclass
from typing import Any, Dict, Mapping, Optional, Tuple

from libs.device_parameters import BackendConfig, DeviceCalibration
from libs.device_parameters.dtos import CalibrationValue, CouplerCalibration

from ..base.pulse_limits import get_calibrated_frame_frequencies

# a Qblox sequencer's grid, which the calibration's durations are rounded to
TIMEGRID = 4e-9
# how long a reset idles a transmon
RESET_DURATION = 300e-6
# how long every shot starts idle, for the transmons to relax
RELAXATION_DURATION = 500e-6
# the standard deviations a DRAG pulse's duration spans: its sigma is the duration over twice
# this, and its motzoi times sigma is the beta of a Qblox DRAG pulse
DRAG_NR_SIGMA = 4


@dataclass(frozen=True)
class Qubit:
    """A transmon's calibrated pulses, each in seconds, hertz and parts of full scale;
    none where the calibration lacks one

    Attributes:
        name: its name in the hardware config, e.g. q06
        frequency: its drive frequency, of its 0-1 transition
        amp180: the amplitude of its pi pulse
        duration: the duration of its pi pulse, on the grid
        beta: its DRAG coefficient, in seconds
        readout_frequency: its resonator's
        readout_amplitude: the amplitude of its readout pulse
        readout_duration: the duration of its readout pulse, on the grid
        acq_delay: how long after the readout pulse starts its integration does, on the grid
        integration_time: how long it integrates, on the grid
    """

    name: str
    frequency: Optional[float] = None
    amp180: Optional[float] = None
    duration: Optional[float] = None
    beta: float = 0.0
    readout_frequency: Optional[float] = None
    readout_amplitude: Optional[float] = None
    readout_duration: Optional[float] = None
    acq_delay: float = 0.0
    integration_time: Optional[float] = None

    @property
    def is_driven(self) -> bool:
        """Whether its pi pulse is calibrated"""
        return None not in (self.frequency, self.amp180, self.duration)

    @property
    def is_read(self) -> bool:
        """Whether its readout is calibrated"""
        return None not in (
            self.readout_frequency,
            self.readout_amplitude,
            self.readout_duration,
            self.integration_time,
        )


@dataclass(frozen=True)
class Coupler:
    """A coupler's calibrated CZ: a wait, a soft square
    pulse on its flux line at its frequency, a wait again, then a phase correction of each
    of its transmons

    Attributes:
        name: its name in the hardware config, e.g. q06_q07, its parent first
        parent: the number of its parent qubit, the first of its name
        child: the number of its child qubit
        frequency: the frequency its flux pulse is played at
        amplitude: the amplitude of its flux pulse
        duration: the duration of its flux pulse, on the grid
        wait: the wait before and after the pulse, on the grid
        parent_phase: the phase correction of the parent's drive, in radians
        child_phase: the phase correction of the child's drive, in radians
    """

    name: str
    parent: int
    child: int
    frequency: float
    amplitude: float
    duration: float
    wait: float
    parent_phase: float
    child_phase: float


@dataclass(frozen=True)
class Device:
    """The calibrated pulses of a device's transmons and couplers

    Attributes:
        qubits: each transmon's, by the number in its qubit's id
        couplers: each coupler's, by the numbers of its parent and its child
    """

    qubits: Mapping[int, Qubit]
    couplers: Mapping[Tuple[int, int], Coupler]

    def get_coupler(self, first: int, second: int) -> Optional[Coupler]:
        """Gets the coupler between two qubits, in either order

        Args:
            first: the number of a qubit
            second: the number of the other

        Returns:
            the coupler; none if the device has none between them
        """
        return self.couplers.get((first, second)) or self.couplers.get((second, first))


def get_element_name(qubit_id: int) -> str:
    """Gets the name of the qubit's transmon in the hardware config, e.g. q06 for qubit 6

    Args:
        qubit_id: the number in the qubit's id

    Returns:
        the transmon's name
    """
    return f"q{qubit_id:02d}"


def get_device(backend_config: BackendConfig) -> Device:
    """Gets the device's calibrated pulses from its backend config's calibration

    Args:
        backend_config: the device's backend config

    Returns:
        the pulses; none of a device not calibrated
    """
    if backend_config.calibration_config is None:
        return Device(qubits={}, couplers={})
    calibration = DeviceCalibration.from_config(backend_config)
    resonators = {resonator.id: resonator for resonator in calibration.resonators or []}
    qubits = {}
    for qubit in calibration.qubits:
        resonator = resonators.get(qubit.id)
        duration = _get_on_grid(qubit.pi_pulse_duration)
        motzoi = _get_value(qubit.pi_pulse_motzoi)
        qubits[qubit.id] = Qubit(
            name=get_element_name(qubit.id),
            frequency=_get_value(qubit.frequency),
            amp180=_get_value(qubit.pi_pulse_amplitude),
            duration=duration,
            beta=(
                motzoi * duration / (2 * DRAG_NR_SIGMA)
                if motzoi is not None and duration is not None
                else 0.0
            ),
            readout_frequency=_get_value(resonator and resonator.frequency),
            readout_amplitude=_get_value(resonator and resonator.pulse_amplitude),
            readout_duration=_get_on_grid(resonator and resonator.pulse_duration),
            acq_delay=_get_on_grid(resonator and resonator.acq_delay) or 0.0,
            integration_time=_get_on_grid(resonator and resonator.acq_integration_time),
        )
    couplers = {}
    for coupler in calibration.couplers or []:
        settings = _get_coupler(coupler)
        if settings is not None and {settings.parent, settings.child} <= set(qubits):
            couplers[(settings.parent, settings.child)] = settings
    return Device(qubits=qubits, couplers=couplers)


def get_frame_frequencies(backend_config: BackendConfig) -> Dict[str, float]:
    """Gets the calibrated frequency of each frame a job may play on; a frame of no
    calibrated frequency, or of 0 Hz, as an uncalibrated coupler's, is left out

    Args:
        backend_config: the device's backend config, with its calibration

    Returns:
        the frequencies in hertz, by the frames' names, e.g. q12_drive
    """
    return {
        name: frequency
        for name, frequency in get_calibrated_frame_frequencies(backend_config).items()
        if frequency and not math.isnan(frequency)
    }


def get_default_phase_direction(
    name: str, frequency: Optional[float], hardware_config: Optional[Mapping[str, Any]]
) -> str:
    """Gets which way a positive phase shift moves the carrier at the transmon, from where
    its drive's LO is: ahead when the LO is below its frequency, as Qblox documents

    Args:
        name: the transmon's name, e.g. q06
        frequency: its frequency, in Hz; none if not calibrated
        hardware_config: the hardware config of the clusters; none for no clusters

    Returns:
        the direction; behind if the config or the frequency does not say
    """
    if hardware_config is None or frequency is None or math.isnan(frequency):
        return "behind"
    options = hardware_config.get("hardware_options") or {}
    modulations = options.get("modulation_frequencies") or {}
    modulation = modulations.get(f"{name}:mw-{name}.01")
    if modulation is None:
        return "behind"
    if modulation.get("lo_freq") is not None:
        is_lo_below = modulation["lo_freq"] < frequency
    else:
        is_lo_below = (modulation.get("interm_freq") or 0.0) > 0
    return "ahead" if is_lo_below else "behind"


def get_ahead_qubits(
    device: Device,
    backend_config: BackendConfig,
    hardware_config: Optional[Mapping[str, Any]],
) -> frozenset:
    """Gets the qubits whose carrier a positive phase shift moves ahead, whose phase shifts
    are negated: as the backend config says, or else as their LO is

    Args:
        device: the device's pulses
        backend_config: the device's backend config, with its phase directions
        hardware_config: the hardware config of the clusters

    Returns:
        the numbers of the qubits
    """
    directions: Dict[int, str] = {
        int(qubit_id.lstrip("q")): direction
        for qubit_id, direction in backend_config.device_config.phase_directions.items()
    }
    ahead = set()
    for qubit_id, qubit in device.qubits.items():
        direction = directions.get(qubit_id) or get_default_phase_direction(
            qubit.name, qubit.frequency, hardware_config
        )
        if direction == "ahead":
            ahead.add(qubit_id)
    return frozenset(ahead)


def to_timegrid(duration: float) -> float:
    """Rounds a duration to the nearest point of the sequencers' grid

    Args:
        duration: the duration, in seconds

    Returns:
        the duration on the grid
    """
    return round(duration / TIMEGRID) * TIMEGRID


def _get_coupler(coupler: CouplerCalibration) -> Optional[Coupler]:
    """Gets a coupler's CZ, which times the pulse as a rise and a constant part and names
    its phase corrections by control and target; none if it is not calibrated"""
    if not coupler.full_name or coupler.frequency is None:
        return None
    parent, child = (int(name.lstrip("q")) for name in coupler.full_name.split("_"))
    control_phase = _get_value(coupler.control_rz_lambda) or 0.0
    target_phase = _get_value(coupler.target_rz_lambda) or 0.0
    is_parent_control = int(str(coupler.control_qubit).lstrip("q")) == parent
    parent_phase, child_phase = (
        (control_phase, target_phase)
        if is_parent_control
        else (target_phase, control_phase)
    )
    duration = (_get_value(coupler.cz_pulse_duration_rise) or 0.0) + (
        _get_value(coupler.cz_pulse_duration_constant) or 0.0
    )
    return Coupler(
        name=f"{get_element_name(parent)}_{get_element_name(child)}",
        parent=parent,
        child=child,
        frequency=float(coupler.frequency.value),
        amplitude=_get_value(coupler.cz_pulse_amplitude) or 0.0,
        duration=to_timegrid(duration),
        wait=to_timegrid(_get_value(coupler.cz_pulse_duration_before) or 0.0),
        parent_phase=_get_finite(parent_phase),
        child_phase=_get_finite(child_phase),
    )


def _get_value(value: Optional[CalibrationValue]) -> Optional[float]:
    """The calibrated value, as a number; none if not calibrated"""
    if value is None or value.value is None:
        return None
    return float(value.value)


def _get_on_grid(value: Optional[CalibrationValue]) -> Optional[float]:
    """The calibrated duration, rounded to the grid; none if not calibrated"""
    duration = _get_value(value)
    return None if duration is None else to_timegrid(duration)


def _get_finite(phase: float) -> float:
    """The phase, an uncalibrated (NaN) one none"""
    return 0.0 if math.isnan(phase) else phase
