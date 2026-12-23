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
"""The frames a device on rfqontrol lets pulse-level jobs play on, and its gates as the
OpenPulse defcals it publishes with its calibration, each playing what the gate plays"""

from typing import Any, Iterator, List, Mapping, Optional, Sequence, Set, Tuple

from libs.device_parameters import BackendConfig, DeviceCalibration
from libs.device_parameters.dtos import GateDefcal, PulseFrame

from ..base.frames import Frame
from .device import (
    Coupler,
    Device,
    get_ahead_qubits,
    get_device,
    get_element_name,
    get_frame_frequencies,
)
from .waveforms import (
    SAMPLE_TIME,
    format_number,
    format_samples,
    get_drag_samples,
    get_soft_square_samples,
)

# what a published rz plays: a shift, which a cal block holds its frame a grid interval for
RZ_BODY = "shift_phase({frame}, theta);"


def add_pulse_calibration(
    calibration: DeviceCalibration,
    backend_config: BackendConfig,
    hardware_config: Optional[Mapping[str, Any]] = None,
) -> DeviceCalibration:
    """Adds to the calibration the frames the device's pulse-level jobs may play on and its
    gates' defcals; none if its backend config sets no pulse limits, as it then takes no
    pulse-level jobs

    Args:
        calibration: the device's calibration, of the backend config
        backend_config: the device's backend config
        hardware_config: the hardware config of the device's clusters, whose LOs say
            where a phase shift moves the carriers of the qubits that the backend config
            does not say it of

    Returns:
        the calibration, with the frames and defcals where the device takes pulse-level
        jobs
    """
    if backend_config.pulse_limits is None:
        return calibration
    frames, defcals = get_pulse_calibration(backend_config, hardware_config)
    return calibration.model_copy(update={"frames": frames, "defcals": defcals})


def get_pulse_calibration(
    backend_config: BackendConfig,
    hardware_config: Optional[Mapping[str, Any]] = None,
) -> Tuple[List[PulseFrame], List[GateDefcal]]:
    """Gets the frames a device's pulse-level jobs may play on, and the defcals of its x,
    sx, rz and cz, each playing what a job's gate of that name plays on rfqontrol

    The x and sx play the samples of the program's rxy, the cz those of its flux pulse.
    A phase shift a gate plays on a qubit whose carrier it moves ahead is published
    negated, as a cal block's is negated there. A cz is given in both orders of its
    qubits; measure is not given, as a job may not define it.

    Args:
        backend_config: the device's backend config, with its calibration
        hardware_config: the hardware config of the device's clusters

    Returns:
        the frames and the defcals; none of either for a device without a calibration
    """
    if backend_config.calibration_config is None:
        return [], []
    frequencies = get_frame_frequencies(backend_config)
    qubit_numbers = backend_config.device_config.qubit_numbers
    device = get_device(backend_config)
    ahead = get_ahead_qubits(device, backend_config, hardware_config or {})
    frames = _get_frames(frequencies, qubit_numbers)
    defcals = list(_get_defcals(device, frequencies, qubit_numbers, ahead))
    return frames, defcals


def _get_frames(
    frequencies: Mapping[str, float], qubit_numbers: Sequence[int]
) -> List[PulseFrame]:
    """Gets the frames of the calibrated frequencies, whose qubits are the device's"""
    frames = []
    for name, frequency in sorted(frequencies.items()):
        frame = Frame.from_name(name)
        if not set(frame.qubit_ids) <= set(qubit_numbers):
            continue
        frames.append(
            PulseFrame(
                name=frame.name,
                kind=frame.kind,
                qubits=[qubit_numbers.index(qubit_id) for qubit_id in frame.qubit_ids],
                frequency=frequency,
            )
        )
    return frames


def _get_defcals(
    device: Device,
    frequencies: Mapping[str, float],
    qubit_numbers: Sequence[int],
    ahead: Set[int],
) -> Iterator[GateDefcal]:
    """Gets the defcals of each driven qubit's x, sx and rz, and each coupler's cz"""
    for index, qubit_id in enumerate(qubit_numbers):
        qubit = device.qubits.get(qubit_id)
        frame = f"{get_element_name(qubit_id)}_drive"
        if qubit is None or not qubit.is_driven or frame not in frequencies:
            continue
        pi_pulse = get_drag_samples(qubit)
        for gate, scale in (("x", 1.0), ("sx", 0.5)):
            samples = format_samples([scale * sample for sample in pi_pulse])
            body = f"waveform {gate}_pulse = {samples};\nplay({frame}, {gate}_pulse);"
            yield _get_defcal(gate, [index], body)
        yield _get_defcal("rz", [index], RZ_BODY.format(frame=frame), "angle theta")

    for coupler in device.couplers.values():
        if not {coupler.parent, coupler.child} <= set(qubit_numbers):
            continue
        flux = f"{coupler.name}_coupler"
        if flux not in frequencies:
            # it has no frame to play on, so its cz is its phase corrections alone
            flux = None
        body = _get_cz_body(coupler, flux, ahead)
        indices = [
            qubit_numbers.index(coupler.parent),
            qubit_numbers.index(coupler.child),
        ]
        yield _get_defcal("cz", indices, body)
        yield _get_defcal("cz", indices[::-1], body)


def _get_cz_body(coupler: Coupler, flux: Optional[str], ahead: Set[int]) -> str:
    """Gets the statements of a coupler's cz: its flux pulse between its waits, and then
    its qubits' phase corrections, negated on a carrier they move ahead, as a cal block
    negates them again; the corrections alone where its flux has no frame"""
    lines = []
    if flux is not None and coupler.duration > 0:
        wait = _get_wait(flux, coupler.wait)
        lines.append(
            f"waveform square = {format_samples(get_soft_square_samples(coupler))};"
        )
        lines.extend(wait)
        lines.append(f"play({flux}, square);")
        lines.extend(wait)
    drives = [
        f"{get_element_name(qubit_id)}_drive"
        for qubit_id in (coupler.parent, coupler.child)
    ]
    if flux is not None:
        lines.append(f"barrier {flux}, {', '.join(drives)};")
    for qubit_id, drive, phase in (
        (coupler.parent, drives[0], coupler.parent_phase),
        (coupler.child, drives[1], coupler.child_phase),
    ):
        sign = -1 if qubit_id in ahead else 1
        lines.append(f"shift_phase({drive}, {format_number(sign * phase)});")
    return "\n".join(lines)


def _get_wait(frame: str, seconds: float) -> List[str]:
    """Gets the delay of the frame for the seconds, in samples; none for no time"""
    samples = round(seconds / SAMPLE_TIME)
    return [f"delay[{samples}dt] {frame};"] if samples > 0 else []


def _get_defcal(
    gate: str, qubits: List[int], body: str, parameter: str = ""
) -> GateDefcal:
    """Gets the defcal of the gate on the physical qubits, with the body's statements"""
    signature = f"{gate}({parameter})" if parameter else gate
    operands = ", ".join(f"${qubit}" for qubit in qubits)
    statements = "".join(f"    {line}\n" for line in body.splitlines())
    program = f"defcal {signature} {operands} {{\n{statements}}}"
    return GateDefcal(gate=gate, qubits=qubits, program=program)
