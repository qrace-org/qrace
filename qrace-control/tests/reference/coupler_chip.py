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

"""Writes what tergite-twin's chip does with two transmons and the coupler between them.

rfqontrol-twin's chip is ported from it, and a test compares the two: the coupler's frequency
at a flux, the energies of the pair it parks, the transmons and resonators its bias current
moves, and the populations the pair is read with after drives and flux pulses.

Run with the path of a checkout of tergite-twin:

    python coupler_chip.py ../../../tergite-twin
"""

import json
import sys
from pathlib import Path

import numpy as np

FIXTURE = Path(__file__).parents[2] / "crates/rfqontrol-twin/tests/fixtures/coupler_chip.json"
TRANSMONS = {
    "q0": {
        "frequency": 4.8e9,
        "anharmonicity": -230e6,
        "rabi_frequency": 25e6,
        "t1": 60e-6,
        "t2": 50e-6,
    },
    "q1": {
        "frequency": 4.5e9,
        "anharmonicity": -230e6,
        "rabi_frequency": 25e6,
        "t1": 60e-6,
        "t2": 50e-6,
    },
}
RESONATORS = {
    name: {
        "frequency": frequency,
        "dispersive_shift": -1e6,
        "bare_frequency": frequency + 2e6,
        "critical_amplitude": 0.5,
        "internal_quality": 1e6,
        "coupling_quality": 2e4,
    }
    for name, frequency in [("q0", 6.5e9), ("q1", 6.7e9)]
}
COUPLERS = {
    "c01": {
        "transmons": ["q0", "q1"],
        "max_frequency": 7e9,
        "anharmonicity": -100e6,
        "couplings": [80e6, 80e6],
        "t1": 20e-6,
        "t2": 20e-6,
        "flux_offset": 0.2,
        "flux_per_current": 20.0,
        "flux_per_amplitude": 0.25,
    }
}
FLUXES = [0.0, 0.1, 0.2, 0.3, 0.45]
CURRENTS = [0.0, 5e-3, 10e-3]
# a pi pulse of 40 ns at the transmons' Rabi frequency
PI_AMPLITUDE = 1 / (2 * 25e6 * 40e-9)


def main(tergite_twin: str) -> None:
    sys.path.insert(0, tergite_twin)
    from tergite_twin.chip.config import Coupler
    from tergite_twin.chip.evolution import Pulse, get_read_populations
    from tergite_twin.chip.flux import get_coupler_frequency
    from tergite_twin.chip.resonator import get_transmission
    from tergite_twin.chip.twin_chip import TwinChip
    from tergite_twin.signals import Tone

    chip = TwinChip(TRANSMONS, RESONATORS, COUPLERS)
    coupler = Coupler(**COUPLERS["c01"])
    fixture = {
        "chip": {
            "transmons": TRANSMONS,
            "resonators": RESONATORS,
            "couplers": COUPLERS,
        },
        "coupler_frequencies": [
            [flux, float(get_coupler_frequency(coupler, flux))] for flux in FLUXES
        ],
        "parked": [
            [flux, chip._get_parked_energies("c01", flux).tolist()]
            for flux in [0.2, 0.3]
        ],
        "currents": [],
    }
    for current in CURRENTS:
        chip.set_current("c01", current)
        shifted = {
            name: [t.frequency, t.anharmonicity]
            for name in TRANSMONS
            for t in [chip._get_shifted(name, ["c01"])]
        }
        transmissions = []
        for name in TRANSMONS:
            resonator = chip._get_resonator(name)
            dip = RESONATORS[name]["frequency"]
            for frequency in dip + np.array([-3e6, -1e6, 0.0, 1e6, 3e6]):
                for level in range(3):
                    for amplitude in [0.0, 0.3]:
                        value = complex(
                            get_transmission(resonator, frequency, level, amplitude)
                        )
                        transmissions.append(
                            {
                                "transmon": name,
                                "frequency": float(frequency),
                                "level": level,
                                "amplitude": amplitude,
                                "value": [value.real, value.imag],
                            }
                        )
        fixture["currents"].append(
            {"current": current, "shifted": shifted, "transmissions": transmissions}
        )
    chip.set_current("c01", 0.0)

    active = chip._get_cell(("q0", "q1"), ("c01",), ["c01"])
    swap = _get_dressed_gap(active, (2, 0, 0), (1, 1, 0))
    fixture["swap_frequency"] = swap
    pi = np.full(40, PI_AMPLITUDE, complex)
    evolutions = []
    for offset, duration, amplitude, phase in [
        (-4e6, 160, 0.2, 0.0),
        (0.0, 160, 0.2, 0.0),
        (0.0, 400, 0.2, 0.0),
        (4e6, 400, 0.2, 0.25),
        (0.0, 400, 0.1, 0.5),
    ]:
        flux = np.full(duration, amplitude, complex)
        tones = [
            ("q0", Tone(0, pi, 4.8e9, 0.0)),
            ("q1", Tone(40, pi, 4.5e9, 0.0)),
            ("c01", Tone(100, flux, swap + offset, phase)),
        ]
        evolutions.append(
            _get_evolution(active, tones, [100 + duration + 20], Pulse, get_read_populations)
        )
    parked = chip._get_cell(("q0", "q1"), ("c01",), [])
    half = np.full(20, PI_AMPLITUDE, complex)
    ramsey = [
        ("q1", Tone(0, pi, 4.5e9, 0.0)),
        ("q0", Tone(40, half, 4.8e9, 0.0)),
        ("q0", Tone(1060, half, 4.8e9, 0.0)),
    ]
    evolutions.append(
        _get_evolution(parked, ramsey, [1100, 3000], Pulse, get_read_populations, False)
    )
    fixture["evolutions"] = evolutions
    FIXTURE.parent.mkdir(parents=True, exist_ok=True)
    FIXTURE.write_text(json.dumps(fixture, indent=1) + "\n")


def _get_dressed_gap(cell, upper, lower) -> float:
    """Gets the frequency between two dressed states of a cell, by their labels, in Hz."""
    energies = np.real(
        np.einsum("ij,ik,kj->j", cell._dressed.conj(), cell._hamiltonian, cell._dressed)
    )
    index = {tuple(state): i for i, state in enumerate(cell.basis)}
    return float(energies[index[upper]] - energies[index[lower]])


def _get_evolution(cell, tones, times, pulse, get_read_populations, active=True) -> dict:
    """Gets the populations of a cell's dressed states at times, after tones on its lines."""
    pulses = [pulse(name, tone) for name, tone in tones]
    populations = get_read_populations(cell, pulses, times)
    return {
        "active": active,
        "tones": [
            {
                "line": name,
                "start": tone.start,
                "envelope": [[float(v.real), float(v.imag)] for v in tone.envelope],
                "frequency": tone.frequency,
                "phase": tone.phase,
            }
            for name, tone in tones
        ],
        "basis": cell.basis.tolist(),
        "populations": [[time, populations[time].tolist()] for time in times],
    }


if __name__ == "__main__":
    main(sys.argv[1])
