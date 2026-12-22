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

"""Runs a sequence file on one sequencer of a cluster and prints what it acquired.

    python examples/run_sequence.py 127.0.0.1:5025 4 0 ../../crates/rfqontrol/examples/data/sequence.json
"""

import json
import math
import sys
from pathlib import Path

from rfqontrol import RfqontrolError
from rfqontrol.qblox import Cluster, Sequence

TIMEOUT = 10.0
USAGE = "usage: run_sequence.py <address> <slot> <sequencer> <sequence file>"


def main(arguments: list[str]) -> int:
    try:
        run(arguments)
    except (RfqontrolError, ValueError, OSError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


def run(arguments: list[str]) -> None:
    if len(arguments) != 4:
        raise ValueError(USAGE)
    address, slot, sequencer, path = arguments
    slot, sequencer = int(slot), int(sequencer)
    sequence = Sequence.from_dict(json.loads(Path(path).read_text()))

    with Cluster.connect(address, TIMEOUT) as cluster:
        identity = cluster.get_identity()
        modules = cluster.get_modules()
        print(
            f"Connected to {identity.manufacturer} {identity.model} "
            f"(firmware {identity.firmware_version})"
        )
        for module in modules.values():
            print(f"  slot {module.slot}: {module.model}")

        cluster.upload_sequence(slot, sequencer, sequence)
        cluster.arm_sequencer(slot, sequencer)
        cluster.start_sequencer(slot, sequencer)
        status = cluster.wait_for_sequencer(slot, sequencer, TIMEOUT)
        flags = status.info_flags + status.warn_flags + status.err_flags
        print(
            f"Sequencer {sequencer} in slot {slot}: {status.state.name} ({status.status.name}), "
            f"flags: {', '.join(flags)}"
        )

        if modules[slot].model == "cluster_qrm":
            acquisitions = replace_nan(
                {name: acquisition.to_dict() for name, acquisition in cluster.get_acquisitions(slot, sequencer).items()}
            )
            print(json.dumps(acquisitions, indent=2))


def replace_nan(value):
    """JSON has no NaN; a bin nothing was acquired into is printed as null."""
    if isinstance(value, dict):
        return {key: replace_nan(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [replace_nan(item) for item in value]
    if isinstance(value, float) and math.isnan(value):
        return None
    return value


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
