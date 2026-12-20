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

"""Writes what tergite-twin's chip does with a transmon and its resonator.

rfqontrol-twin's chip is ported from it, and a test compares the two: the resonator's
transmission at frequencies, levels and amplitudes, and the populations a transmon is read
with after drives and idling.

Run with the path of a checkout of tergite-twin:

    python twin_chip.py ../../../tergite-twin
"""

import json
import sys
from pathlib import Path

import numpy as np

FIXTURE = Path(__file__).parents[2] / "crates/rfqontrol-twin/tests/fixtures/twin_chip.json"
TRANSMON = {
    "frequency": 4.8e9,
    "anharmonicity": -230e6,
    "rabi_frequency": 25e6,
    "t1": 60e-6,
    "t2": 50e-6,
}
RESONATOR = {
    "frequency": 6.5e9,
    "dispersive_shift": -1e6,
    "bare_frequency": 6.502e9,
    "critical_amplitude": 0.5,
    "internal_quality": 1e6,
    "coupling_quality": 2e4,
}
# the amplitude of a square pulse of 20 ns that turns the transmon half a turn
PI_AMPLITUDE = 1 / (2 * TRANSMON["rabi_frequency"] * 20e-9)


def main(checkout: str) -> None:
    sys.path.insert(0, checkout)
    from tergite_twin.chip.cell import Cell
    from tergite_twin.chip.config import Resonator, Transmon
    from tergite_twin.chip.evolution import Pulse, get_read_populations
    from tergite_twin.chip.resonator import get_transmission
    from tergite_twin.signals import Tone

    resonator = Resonator(**RESONATOR)
    transmissions = []
    for frequency in (6.49e9, 6.499e9, 6.4995e9, 6.5e9, 6.501e9, 6.502e9, 6.51e9):
        for level in (0, 1, 2):
            for amplitude in (0.0, 0.1, 0.5, 2.0):
                value = get_transmission(resonator, np.array([frequency]), level, np.array([amplitude]))[0]
                transmissions.append({
                    "frequency": frequency,
                    "level": level,
                    "amplitude": amplitude,
                    "value": [value.real, value.imag],
                })

    def read(tones: list[tuple[int, list[complex], float, float]], times: list[int]) -> dict:
        cell = Cell({"q0": Transmon(**TRANSMON)})
        pulses = [
            Pulse("q0", Tone(start, np.array(envelope, dtype=complex), frequency, phase))
            for start, envelope, frequency, phase in tones
        ]
        read = get_read_populations(cell, pulses, times)
        return {
            "tones": [
                {
                    "start": start,
                    "envelope": [[sample.real, sample.imag] for sample in map(complex, envelope)],
                    "frequency": frequency,
                    "phase": phase,
                }
                for start, envelope, frequency, phase in tones
            ],
            "populations": [[time, list(read[time])] for time in times],
        }

    square = [PI_AMPLITUDE] * 20
    half = [PI_AMPLITUDE / 2] * 20
    gaussian = [
        complex(np.exp(-((t - 9.5) / 5) ** 2 / 2), 0.1 * (9.5 - t) / 5) * PI_AMPLITUDE * 0.8
        for t in range(20)
    ]
    frequency = TRANSMON["frequency"]
    cases = {
        "rabi": [read([(100, [a * x for x in square], frequency, 0.0)], [200]) for a in (0.0, 0.3, 0.5, 1.0, 1.4)],
        "detuned": [read([(100, square, frequency + d, 0.0)], [200]) for d in (-20e6, 3e6, 10e6)],
        "ramsey": [
            read([(100, half, frequency, 0.0), (120 + wait, half, frequency, phase)], [300 + wait])
            for wait in (0, 37, 500, 4000) for phase in (0.0, 0.25, 0.5, 0.71)
        ],
        "relaxation": [read([(100, square, frequency, 0.0)], [120 + wait]) for wait in (0, 1000, 30000, 100000)],
        "shaped": [read([(13, gaussian, frequency - 1e6, 0.3)], [40, 100])],
        "readings": [read([(100, half, frequency, 0.0), (400, half, frequency, 0.1)], [200, 500, 10000])],
    }
    FIXTURE.parent.mkdir(parents=True, exist_ok=True)
    fixture = {"transmon": TRANSMON, "resonator": RESONATOR, "transmissions": transmissions, "evolutions": cases}
    FIXTURE.write_text(json.dumps(fixture, indent=1) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
