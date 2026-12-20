# This code is part of rfqontrol-tuner.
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

"""Tunes a qubit of a chip on rfqontrol's twin, and prints what each node found.

    uv run examples/tune_qubit.py [CHIP_FOLDER] [QUBIT] [TARGET]

The chip folder holds the twin's chip.toml and wiring.toml, and the session's device_config.toml,
node_config.toml and hardware.json, as the test chips do. By default it tunes q06 of the two-transmon
test chip to ramsey_correction.
"""

import sys
from pathlib import Path

from rfqontrol_tuner import Progress, Session, Twin

CHIP = Path(__file__).resolve().parents[3] / "crates/rfqontrol-tuner/tests/chips/two_transmons"
CLUSTER = "cluster0"


def report(event: Progress) -> None:
    if event.event == "started":
        print(f"{event.node}: {', '.join(event.elements)}")
        return
    for element, fits in event.run.fits.items():
        found = ", ".join(f"{name} = {fit.value:.6g}" for name, fit in fits.items())
        print(f"  {element}: {found}")
    for element, failure in event.run.failures.items():
        print(f"  {element}: not calibrated, {failure}")


def main() -> None:
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else CHIP
    qubit = sys.argv[2] if len(sys.argv) > 2 else "q06"
    target = sys.argv[3] if len(sys.argv) > 3 else "ramsey_correction"

    def read(name: str) -> str:
        return (folder / name).read_text()

    with (
        Twin.start(read("chip.toml"), read("wiring.toml"), cluster=CLUSTER) as twin,
        Session.open(
            qubits=[qubit],
            device_config=read("device_config.toml"),
            node_config=read("node_config.toml"),
            hardware_config=read("hardware.json"),
            clusters={CLUSTER: twin.cluster_address},
        ) as session,
    ):
        session.tune(target, report)
        print(session.device_file)


if __name__ == "__main__":
    main()
