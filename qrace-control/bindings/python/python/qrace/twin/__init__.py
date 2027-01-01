# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""A digital twin of the instruments, the wiring and the chip, for tests.

A chip and its wiring are qrace-control's own types, made by keyword or read from a file, and checked
as they are made::

    chip = Chip(
        transmons={"q0": Transmon(frequency=4.8e9, anharmonicity=-230e6, rabi_frequency=25e6,
                                  t1=60e-6, t2=50e-6)},
        resonators={"q0": Resonator(frequency=6.5e9, dispersive_shift=-1e6, bare_frequency=6.502e9,
                                    critical_amplitude=0.5, internal_quality=1e6,
                                    coupling_quality=2e4)},
    )
    wiring = Wiring(
        drives={"q0": Connector(component="cluster", slot=2, index=1)},
        feedlines=[Feedline(transmons=["q0"], source=Connector(component="cluster", slot=4, index=0),
                            sink=Connector(component="cluster", slot=4, index=0))],
    )
    with Twin.start(chip, wiring) as twin:
        ...

A chip or a wiring in a file is read by `Chip.from_file` and `Wiring.from_file`, or from text by
`from_toml`, `from_json` and `from_yaml`.

A wiring may put lines on modules of further clusters, each named in `other_clusters` of
`Twin.start`, and `synq` of the wiring joins those that play from one start.
"""

from qrace.control._native import (
    BiasLine,
    Chip,
    Connector,
    Coupler,
    Crosstalk,
    Feedline,
    FluxLine,
    ModuleType,
    OtherCluster,
    PhaseDirection,
    Resonator,
    Transmon,
    Twin,
    Wiring,
)

__all__ = [
    "BiasLine",
    "Chip",
    "Connector",
    "Coupler",
    "Crosstalk",
    "Feedline",
    "FluxLine",
    "ModuleType",
    "OtherCluster",
    "PhaseDirection",
    "Resonator",
    "Transmon",
    "Twin",
    "Wiring",
]
