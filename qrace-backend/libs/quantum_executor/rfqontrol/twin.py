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
"""A simulated device's chip behind rfqontrol's twin of its cluster: the chip of its backend
config's simulator section, wired as its hardware config connects the cluster to it, as the
quantify executor wires tergite-twin's"""

import re
from typing import Any, Dict, Iterator, List, Mapping, Optional, Tuple

import toml

from libs.device_parameters.dtos import ChipConfig

from .device import get_default_phase_direction

# the frequency of the mixer that takes a coupler's flux line down to its modulation
CZ_MIXER_FREQUENCY = 4.4e9
# the twin's name of each module type of the instruments' metadata
MODULE_TYPES = {
    "QCM": "qcm",
    "QCM_RF": "qcm-rf",
    "QRM": "qrm",
    "QRM_RF": "qrm-rf",
    "QTM": "qtm",
}
_OUTPUT = re.compile(
    r"^(?P<cluster>.+)\.module(?P<slot>\d+)\.complex_output_(?P<index>\d+)$"
)


def get_chip(
    chip: ChipConfig, hardware_config: Optional[Mapping[str, Any]] = None
) -> str:
    """Gets the chip as rfqontrol's twin takes it, in TOML

    Args:
        chip: the chip's true parameters, as the backend config gives them
        hardware_config: the device's hardware config, whose LOs say where a phase shift
            moves the carriers of the qubits that the chip does not say it of

    Returns:
        the chip's TOML
    """
    transmons = {}
    for name, qubit in chip.qubits.items():
        transmon = qubit.model_dump(exclude_none=True)
        transmon["phase_direction"] = qubit.phase_direction or (
            get_default_phase_direction(name, qubit.frequency, hardware_config)
        )
        transmons[name] = transmon
    couplers = {}
    for name, coupler in chip.couplers.items():
        parameters = coupler.model_dump(exclude_none=True)
        qubits = name.split("_")
        couplings = parameters.pop("couplings")
        # the chip's flux is per amplitude of the pulse the cluster plays; the twin's, per
        # amplitude at the chip, which the CZ mixer halves
        parameters["flux_per_amplitude"] *= 2
        couplers[name] = {
            "transmons": qubits,
            "couplings": [couplings[qubit] for qubit in qubits],
            **parameters,
        }
    document: Dict[str, Any] = {
        "static_zz": chip.should_simulate_static_zz,
        "transmons": transmons,
        "resonators": {
            name: resonator.model_dump(exclude_none=True)
            for name, resonator in chip.resonators.items()
        },
    }
    if couplers:
        document["couplers"] = couplers
    if chip.noise_seed is not None:
        document["noise_seed"] = chip.noise_seed
    return toml.dumps(document)


def get_wiring(
    chip: ChipConfig, hardware_config: Mapping[str, Any], cluster: str
) -> str:
    """Gets the cluster's wiring to the chip, in TOML: the outputs the hardware config
    connects to its qubits' drive lines, its couplers' flux lines, through the CZ mixer,
    and its resonators' feedlines, each read on its module's input

    Args:
        chip: the chip's true parameters
        hardware_config: the device's hardware config
        cluster: the name of the cluster

    Returns:
        the wiring's TOML, of the chip's qubits and couplers alone
    """
    drives: Dict[str, Dict[str, Any]] = {}
    fluxes: Dict[str, Dict[str, Any]] = {}
    feedlines: Dict[Tuple[int, int], List[str]] = {}
    for slot, index, element, line in _get_connections(hardware_config, cluster):
        output = {"component": cluster, "slot": slot, "index": index}
        if line == "mw" and element in chip.qubits:
            drives[element] = output
        elif line == "fl" and element in chip.couplers:
            fluxes[element] = {"port": output, "mixer_frequency": CZ_MIXER_FREQUENCY}
        elif line == "res" and element in chip.qubits:
            feedlines.setdefault((slot, index), []).append(element)
    document: Dict[str, Any] = {"drives": drives}
    if fluxes:
        document["fluxes"] = fluxes
    document["feedlines"] = [
        {
            "transmons": transmons,
            "source": {"component": cluster, "slot": slot, "index": index},
            "sink": {"component": cluster, "slot": slot, "index": 0},
            "delay": 0,
            "noise": chip.readout_noise,
        }
        for (slot, index), transmons in sorted(feedlines.items())
    ]
    return toml.dumps(document)


def get_modules(modules: Mapping[str, Any]) -> Dict[int, str]:
    """Gets the twin's type of each of a cluster's modules, by slot

    Args:
        modules: the cluster's modules in the instruments' metadata, by slot

    Returns:
        each module's type, by slot
    """
    return {
        int(slot): MODULE_TYPES[module.instrument_type]
        for slot, module in modules.items()
    }


def _get_connections(
    hardware_config: Mapping[str, Any], cluster: str
) -> Iterator[Tuple[int, int, str, str]]:
    """Gets each of the cluster's complex outputs the hardware config connects to a port,
    with the element and line of the port, e.g. q06 and mw"""
    graph = (hardware_config.get("connectivity") or {}).get("graph") or []
    # a list of pairs, or networkx's node-link data, as qblox-scheduler writes it
    edges = (
        [(link["source"], link["target"]) for link in graph.get("links", [])]
        if isinstance(graph, dict)
        else [tuple(edge) for edge in graph if len(edge) == 2]
    )
    for edge in edges:
        for output, port in (edge, edge[::-1]):
            matched = _OUTPUT.match(str(output))
            if matched is None or matched["cluster"] != cluster or ":" not in port:
                continue
            element, _, line = str(port).partition(":")
            yield int(matched["slot"]), int(matched["index"]), element, line
