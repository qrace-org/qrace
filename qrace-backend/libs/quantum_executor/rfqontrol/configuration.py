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
"""The rfqontrol device configurations of a device: that of its calibration, by which a
circuit is compiled, and that by which a circuit is read, which no calibration changes"""

import math
from typing import Any, Dict, List, Mapping, Optional, Sequence, Set, Tuple

from rfqontrol import DeviceConfig

from libs.device_parameters import BackendConfig

from ..base.frames import Frame
from .device import (
    RELAXATION_DURATION,
    RESET_DURATION,
    TIMEGRID,
    Coupler,
    Device,
    Qubit,
    get_ahead_qubits,
    get_device,
    get_element_name,
    get_frame_frequencies,
)
from .waveforms import get_drag_samples, get_soft_square_samples

# the samples of a pulse that stands in for a calibrated one
_STAND_IN_SAMPLES = [0.5, 0.5, 0.5, 0.5]


def get_device_config(
    backend_config: BackendConfig,
    hardware_config: Optional[Mapping[str, Any]] = None,
) -> DeviceConfig:
    """Gets rfqontrol's device configuration of a device's calibration: each transmon's
    and coupler's pulses, the frames the device publishes and the rules a program is
    converted by, as late as possible

    A transmon or coupler the calibration says too little of is left without the pulses
    it lacks, so that rfqontrol refuses a circuit that needs them.

    Args:
        backend_config: the device's backend config, with its calibration
        hardware_config: the hardware config of the device's clusters, whose LOs say
            where a phase shift moves the carriers of the qubits that the backend config
            does not say it of

    Returns:
        the device configuration
    """
    device = get_device(backend_config)
    ahead = get_ahead_qubits(device, backend_config, hardware_config)
    qubit_ids = backend_config.device_config.qubit_numbers
    elements = {}
    for qubit_id in qubit_ids:
        name = get_element_name(qubit_id)
        qubit = device.qubits.get(qubit_id) or Qubit(name=name)
        elements[name] = _get_element(qubit, is_ahead=qubit_id in ahead)
    # DeviceConfig is made of its document only; rfqontrol has no typed constructor of
    # its elements, edges or rules
    return DeviceConfig.from_dict(
        {
            "name": backend_config.general_config.name,
            "scheduling_strategy": "alap",
            "elements": elements,
            "edges": _get_edges(device, qubit_ids),
            "program_rules": {
                "qubits": [get_element_name(qubit_id) for qubit_id in qubit_ids],
                "shot_start_delay": RELAXATION_DURATION,
                "shot_end_delay": TIMEGRID,
                "frame_grid": TIMEGRID,
                "capture_holds_frame": True,
                "scalar_index": True,
                "delay_grid": TIMEGRID,
                "gates": "cz_and_rotations",
                "measurements": "runs",
                "acquisitions": "numbered",
                "waveforms": "openpulse",
                "frames": _get_frames(backend_config, ahead),
                "frame_update_duration": TIMEGRID,
                "capture_grid": TIMEGRID,
            },
        }
    )


def get_reading_config(
    qubit_ids: Sequence[int],
    couplings: Sequence[Tuple[int, int]],
    frames: Sequence[Tuple[str, str, float]],
) -> DeviceConfig:
    """Gets the device configuration by which a circuit is read, to check it before it is
    compiled: every transmon and coupler with a stand-in pulse, on ports apart from the
    frames', and no grid that would round what a circuit writes

    Args:
        qubit_ids: the numbers in the device's qubits' ids, in order
        couplings: the pairs of qubits the device's couplers couple, by the numbers in
            their ids
        frames: each frame a circuit may play on, as its name, its port and its frequency
            in hertz; a frame's clock is named after its port

    Returns:
        the device configuration
    """
    names = [get_element_name(qubit_id) for qubit_id in qubit_ids]
    edges = {}
    for pair in couplings:
        # either way round, as a CZ is the same
        for control, target in (pair, pair[::-1]):
            parent, child = get_element_name(control), get_element_name(target)
            edge = f"{parent}_{child}"
            edges[edge] = {
                "edge_type": "CompositeSquareEdge",
                "parent_element_name": parent,
                "child_element_name": child,
                "cz": {
                    "parent_phase_correction": 0.0,
                    "child_phase_correction": 0.0,
                    "flux_pulse": {
                        "wait_time": 0,
                        "port": f"gate:{edge}:fl",
                        "clock": "cl0.baseband",
                        "samples": _STAND_IN_SAMPLES,
                    },
                },
            }
    # made of its document for want of a typed constructor, as get_device_config's is
    return DeviceConfig.from_dict(
        {
            "name": "reading",
            "scheduling_strategy": "alap",
            "elements": {name: _get_stand_in_element(name) for name in names},
            "edges": edges,
            "program_rules": {
                "qubits": names,
                # so that a circuit of no operations is still a schedule
                "shot_start_delay": TIMEGRID,
                "gates": "cz_and_rotations",
                "measurements": "runs",
                "acquisitions": "numbered",
                "waveforms": "openpulse",
                "capture_holds_frame": True,
                # so that q[0] of `qubit q;` is q
                "scalar_index": True,
                "frames": {
                    name: {
                        "port": port,
                        "clock": port.replace(":", "."),
                        "frequency": frequency,
                        "elements": [
                            element
                            for element in map(
                                get_element_name, Frame.from_name(name).qubit_ids
                            )
                            if element in names
                        ],
                    }
                    for name, port, frequency in frames
                },
            },
        }
    )


def _get_stand_in_element(name: str) -> Dict[str, Any]:
    """Gets a transmon's element with a stand-in for each of its pulses"""
    return {
        "element_type": "BasicTransmonElement",
        "name": name,
        "ports": {
            "microwave": f"gate:{name}:mw",
            "readout": f"gate:{name}:res",
            "flux": f"gate:{name}:fl",
        },
        "reset": {"duration": TIMEGRID},
        "rz": {"duration": TIMEGRID},
        "clock_freqs": {"f01": 5e9, "readout": 7e9},
        "rxy": {"samples": _STAND_IN_SAMPLES},
        "measure": {
            "pulse_amp": 0.1,
            "pulse_duration": TIMEGRID,
            "acq_delay": TIMEGRID,
            "integration_time": TIMEGRID,
            "reset_clock_phase": False,
        },
    }


def _get_element(qubit: Qubit, is_ahead: bool) -> Dict[str, Any]:
    """Gets the transmon's element of the device configuration"""
    element = {
        "element_type": "BasicTransmonElement",
        "name": qubit.name,
        "reset": {"duration": RESET_DURATION},
        "rz": {
            "phase_direction": "ahead" if is_ahead else "behind",
            "duration": TIMEGRID,
        },
        "clock_freqs": {},
    }
    if qubit.is_driven:
        element["rxy"] = {"samples": _get_pairs(get_drag_samples(qubit))}
        element["clock_freqs"]["f01"] = qubit.frequency
    if qubit.is_read:
        element["measure"] = {
            "pulse_amp": qubit.readout_amplitude,
            "pulse_duration": qubit.readout_duration,
            "acq_delay": qubit.acq_delay,
            "integration_time": qubit.integration_time,
            "reset_clock_phase": False,
        }
        element["clock_freqs"]["readout"] = qubit.readout_frequency
    return element


def _get_edges(device: Device, qubit_ids: List[int]) -> Dict[str, Any]:
    """Gets the edge of each coupler between two of the qubits"""
    return {
        coupler.name: _get_edge(coupler)
        for coupler in device.couplers.values()
        if {coupler.parent, coupler.child} <= set(qubit_ids)
    }


def _get_edge(coupler: Coupler) -> Dict[str, Any]:
    """Gets the coupler's edge of the device configuration"""
    flux_pulse = {
        "wait_time": coupler.wait,
        "port": f"{coupler.name}:fl",
        "clock": f"{coupler.name}.cz",
    }
    if coupler.duration > 0 and coupler.frequency:
        flux_pulse["samples"] = _get_pairs(get_soft_square_samples(coupler))
    return {
        "edge_type": "CompositeSquareEdge",
        "parent_element_name": get_element_name(coupler.parent),
        "child_element_name": get_element_name(coupler.child),
        "cz": {
            "parent_phase_correction": math.degrees(coupler.parent_phase),
            "child_phase_correction": math.degrees(coupler.child_phase),
            "flux_pulse": flux_pulse,
        },
    }


def _get_frames(backend_config: BackendConfig, ahead: Set[int]) -> Dict[str, Any]:
    """Gets each published frame of the device's qubits, with its port and clock"""
    qubit_ids = set(backend_config.device_config.qubit_numbers)
    frames = {}
    for name, frequency in get_frame_frequencies(backend_config).items():
        frame = Frame.from_name(name)
        if not set(frame.qubit_ids) <= qubit_ids:
            continue
        elements = [get_element_name(qubit_id) for qubit_id in frame.qubit_ids]
        if frame.kind == "drive":
            port, clock = f"{elements[0]}:mw", f"{elements[0]}.01"
        elif frame.kind == "readout":
            port, clock = f"{elements[0]}:res", f"{elements[0]}.ro"
        else:
            coupler = "_".join(elements)
            port, clock = f"{coupler}:fl", f"{coupler}.cz"
        frames[name] = {
            "port": port,
            "clock": clock,
            "frequency": frequency,
            "elements": elements,
            "negates_phase": frame.kind == "drive" and frame.qubit_ids[0] in ahead,
        }
    return frames


def _get_pairs(samples: List[complex]) -> List[Any]:
    """Gets samples as the device configuration writes them: a number, or a
    [real, imaginary] pair"""
    return [
        sample.real if sample.imag == 0 else [sample.real, sample.imag]
        for sample in map(complex, samples)
    ]
