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

from rfqontrol.twin import (
    BiasLine,
    Chip,
    Connector,
    Coupler,
    Feedline,
    FluxLine,
    ModuleType,
    PhaseDirection,
    Resonator,
    Transmon,
    Wiring,
)

from libs.device_parameters.dtos import ChipConfig

from .device import get_default_phase_direction

# the frequency of the mixer that takes a coupler's flux line down to its modulation
CZ_MIXER_FREQUENCY = 4.4e9
_OUTPUT = re.compile(
    r"^(?P<cluster>.+)\.module(?P<slot>\d+)\.complex_output_(?P<index>\d+)$"
)


def get_chip(
    chip: ChipConfig, hardware_config: Optional[Mapping[str, Any]] = None
) -> Chip:
    """Gets the chip as rfqontrol's twin takes it

    Args:
        chip: the chip's true parameters, as the backend config gives them
        hardware_config: the device's hardware config, whose LOs say where a phase shift
            moves the carriers of the qubits that the chip does not say it of

    Returns:
        the chip, which rfqontrol has checked

    Raises:
        RfqontrolError: rfqontrol refuses a value of the chip
    """
    transmons = {
        name: Transmon(
            frequency=qubit.frequency,
            anharmonicity=qubit.anharmonicity,
            rabi_frequency=qubit.rabi_frequency,
            t1=qubit.t1,
            t2=qubit.t2,
            phase_direction=PhaseDirection(
                qubit.phase_direction
                or get_default_phase_direction(name, qubit.frequency, hardware_config)
            ),
        )
        for name, qubit in chip.qubits.items()
    }
    resonators = {
        name: Resonator(
            frequency=resonator.frequency,
            dispersive_shift=resonator.dispersive_shift,
            bare_frequency=resonator.bare_frequency,
            critical_amplitude=resonator.critical_amplitude,
            internal_quality=resonator.internal_quality,
            coupling_quality=resonator.coupling_quality,
        )
        for name, resonator in chip.resonators.items()
    }
    couplers = {}
    for name, coupler in chip.couplers.items():
        qubits = name.split("_")
        couplers[name] = Coupler(
            transmons=qubits,
            max_frequency=coupler.max_frequency,
            anharmonicity=coupler.anharmonicity,
            couplings=[coupler.couplings[qubit] for qubit in qubits],
            asymmetry=coupler.asymmetry,
            t1=coupler.t1,
            t2=coupler.t2,
            flux_offset=coupler.flux_offset,
            flux_per_current=coupler.flux_per_current,
            # the chip's flux is per amplitude of the pulse the cluster plays; the twin's,
            # per amplitude at the chip, which the CZ mixer halves
            flux_per_amplitude=coupler.flux_per_amplitude * 2,
        )
    return Chip(
        transmons=transmons,
        resonators=resonators,
        couplers=couplers,
        static_zz=chip.should_simulate_static_zz,
        noise_seed=chip.noise_seed,
        flux_phase_bins=chip.flux_phase_bins or None,
    )


def get_wiring(
    chip: ChipConfig,
    hardware_config: Mapping[str, Any],
    cluster: str,
    biases: Optional[Mapping[str, BiasLine]] = None,
) -> Wiring:
    """Gets the cluster's wiring to the chip: the outputs the hardware config connects to
    its qubits' drive lines, its couplers' flux lines, through the CZ mixer, and its
    resonators' feedlines, each read on its module's input

    Args:
        chip: the chip's true parameters
        hardware_config: the device's hardware config
        cluster: the name of the cluster
        biases: the SPI rack's DAC that biases each coupler, of those of the chip; none
            leaves each at its flux offset

    Returns:
        the wiring of the chip's qubits and couplers alone, which rfqontrol has checked

    Raises:
        RfqontrolError: rfqontrol refuses a connection
    """
    drives: Dict[str, Connector] = {}
    fluxes: Dict[str, FluxLine] = {}
    feedlines: Dict[Tuple[int, int], List[str]] = {}
    for slot, index, element, line in _get_connections(hardware_config, cluster):
        output = Connector(component=cluster, slot=slot, index=index)
        if line == "mw" and element in chip.qubits:
            drives[element] = output
        elif line == "fl" and element in chip.couplers:
            fluxes[element] = FluxLine(port=output, mixer_frequency=CZ_MIXER_FREQUENCY)
        elif line == "res" and element in chip.qubits:
            feedlines.setdefault((slot, index), []).append(element)
    return Wiring(
        drives=drives,
        fluxes=fluxes,
        feedlines=[
            Feedline(
                transmons=transmons,
                source=Connector(component=cluster, slot=slot, index=index),
                sink=Connector(component=cluster, slot=slot, index=0),
                delay=0,
                noise=chip.readout_noise,
            )
            for (slot, index), transmons in sorted(feedlines.items())
        ],
        biases={
            name: bias for name, bias in (biases or {}).items() if name in chip.couplers
        },
    )


def get_biases(spi_config: Mapping[str, Any], rack: str) -> Dict[str, BiasLine]:
    """Gets the DAC of the SPI rack that biases each coupler, as tergite-tuner's SPI
    config gives them, which the twin emulates the rack's S4g modules of

    Args:
        spi_config: tergite-tuner's SPI config: each coupler's spi_module_number and
            dac_name, as dac0 to dac3
        rack: the rack's name

    Returns:
        each coupler's DAC, by its name

    Raises:
        ValueError: {coupler}'s dac_name {name} is not dac0 to dac3
    """
    biases = {}
    for coupler, dac in spi_config.items():
        match = re.fullmatch(r"dac([0-3])", str(dac["dac_name"]))
        if match is None:
            raise ValueError(
                f"{coupler}'s dac_name {dac['dac_name']} is not dac0 to dac3"
            )
        biases[coupler] = BiasLine(
            component=rack, module=int(dac["spi_module_number"]), dac=int(match[1])
        )
    return biases


def get_modules(modules: Mapping[str, Any]) -> Dict[int, ModuleType]:
    """Gets the twin's type of each of a cluster's modules, by slot

    Args:
        modules: the cluster's modules in the instruments' metadata, by slot

    Returns:
        each module's type, by slot
    """
    return {
        int(slot): ModuleType[module.instrument_type]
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
