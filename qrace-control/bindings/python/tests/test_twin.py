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

import math
from pathlib import Path

import pytest

from rfqontrol import RfqontrolError
from rfqontrol.qblox import Cluster
from rfqontrol.spirack import SpiRack
from rfqontrol.twin import Twin

DATA = Path(__file__).resolve().parents[3] / "crates/rfqontrol-twin/tests/data"
CHIP = (DATA / "pair_chip.toml").read_text()
WIRING = (DATA / "pair_wiring.toml").read_text()
TIMEOUT = 5.0
QRM_SLOT = 4
SEQUENCER = 0
PULSE_LENGTH = 1200
READOUT = {
    # The second marker switches the output of a QRM-RF on.
    "program": "set_mrk 2\nplay 0,0,4\nacquire 0,0,1200\nstop",
    "waveforms": {"block": {"data": [0.5] * PULSE_LENGTH, "index": 0}},
    "acquisitions": {"readout": {"num_bins": 1, "index": 0}},
}


def read(twin: Twin) -> complex:
    with Cluster.connect(twin.cluster_address, TIMEOUT) as cluster:
        cluster.upload_sequence(QRM_SLOT, SEQUENCER, READOUT)
        cluster.arm_sequencer(QRM_SLOT, SEQUENCER)
        cluster.start_sequencer(QRM_SLOT, SEQUENCER)
        cluster.wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT)
        bins = cluster.get_acquisitions(QRM_SLOT, SEQUENCER)["readout"]["acquisition"]["bins"]
    return complex(bins["integration"]["path0"][0], bins["integration"]["path1"][0])


def test_a_program_runs_on_a_twin():
    with Twin.start(CHIP, WIRING, seed=7) as twin:
        with SpiRack.connect(twin.rack_addresses["spi"], TIMEOUT):
            pass
        readout = read(twin)

    # The readout comes back through the feedline, where an emulator alone hears silence: half of
    # full scale on each path over the 924 ns of the integration after the feedline's delay.
    assert math.isclose(readout.real, 462, rel_tol=0.01)
    assert math.isclose(readout.imag, 462, rel_tol=0.01)


def test_a_seed_makes_twins_read_the_same():
    readouts = []
    for _ in range(2):
        with Twin.start(CHIP, WIRING, seed=7) as twin:
            readouts.append(read(twin))
    assert readouts[0] == readouts[1]


@pytest.mark.parametrize(
    "chip, options, expected",
    [
        (CHIP.replace("t1 =", "tone ="), {}, "the chip: "),
        (CHIP, {"format": "ini"}, "none of json"),
        (CHIP, {"modules": {QRM_SLOT: "qcm"}}, "slot 4"),
        (CHIP, {"modules": {QRM_SLOT: "qxm"}}, "not one of qcm"),
        (CHIP, {"modules": {-1: "qcm"}}, "a slot is -1"),
        (CHIP, {"port": 70000}, "the port is 70000"),
        (CHIP, {"seed": -1}, "the seed is -1"),
        (CHIP, {"seed": 2**64}, "the seed is"),
        (CHIP, {"idn": "a\nb"}, "control character"),
    ],
)
def test_a_twin_that_is_refused_is_invalid_input(chip, options, expected):
    with pytest.raises(RfqontrolError, match=expected) as raised:
        Twin.start(chip, WIRING, **options)
    assert raised.value.kind == "invalid_input"


def test_a_stopped_twin_stops_listening():
    twin = Twin.start(CHIP, WIRING)
    address = twin.cluster_address
    twin.stop()
    twin.stop()

    with pytest.raises(RfqontrolError, match="stopped"):
        twin.cluster_address
    with pytest.raises(RfqontrolError) as raised:
        Cluster.connect(address, TIMEOUT)
    assert raised.value.kind == "connection"
