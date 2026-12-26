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

from rfqontrol.qblox import HardwareConfig
from rfqontrol.twin import Chip, Twin, Wiring
from rfqontrol_tuner import DeviceConfig, Event, NodeConfig, Progress, Session

CHIP = Path(__file__).resolve().parents[3] / "crates/tuner/tests/chips/two_transmons"
QUBIT = "q06"
TARGET = "ramsey_correction"
CLUSTER = "cluster0"


def main() -> None:
    """Tunes the qubit the command line names, or the default one."""
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else CHIP
    qubit = sys.argv[2] if len(sys.argv) > 2 else QUBIT
    target = sys.argv[3] if len(sys.argv) > 3 else TARGET
    tune_on_twin(folder, qubit, target)


def tune_on_twin(folder: Path, qubit: str, target: str) -> None:
    """Tunes a qubit of the chip in `folder` on a twin of it, and prints what was found."""
    chip = Chip.from_file(folder / "chip.toml")
    wiring = Wiring.from_file(folder / "wiring.toml")
    with (
        Twin.start(chip, wiring, cluster=CLUSTER) as twin,
        Session.open(
            qubits=[qubit],
            device_config=DeviceConfig.from_file(folder / "device_config.toml"),
            node_config=NodeConfig.from_file(folder / "node_config.toml"),
            hardware_config=HardwareConfig.from_file(folder / "hardware.json"),
            clusters={CLUSTER: twin.cluster_address},
        ) as session,
    ):
        session.tune(target, report)
        print(session.device_state.to_json())
        print(session.device_file)


def report(event: Progress) -> None:
    """Prints a node as it starts, and what it found as it ends."""
    if event.event is Event.STARTED:
        print(f"{event.node}: {', '.join(event.elements)}")
        return
    for element, fits in event.run.fits.items():
        found = ", ".join(f"{name} = {fit.value:.6g}" for name, fit in fits.items())
        print(f"  {element}: {found}")
    for element, failure in event.run.failures.items():
        print(f"  {element}: not calibrated, {failure}")


if __name__ == "__main__":
    main()
