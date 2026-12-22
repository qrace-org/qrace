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

from rfqontrol import ErrorKind, RfqontrolError
from rfqontrol.qblox import AcquisitionSpec, Cluster, Sequence, Waveform
from rfqontrol.spirack import SpiRack
from rfqontrol.twin import Chip, ModuleType, Twin, Wiring

DATA = Path(__file__).resolve().parents[3] / "crates/rfqontrol-twin/tests/data"
CHIP = Chip.from_file(DATA / "pair_chip.toml")
WIRING = Wiring.from_file(DATA / "pair_wiring.toml")
TIMEOUT = 5.0
QRM_SLOT = 4
SEQUENCER = 0
PULSE_LENGTH = 1200
READOUT = Sequence(
    # The second marker switches the output of a QRM-RF on.
    program="set_mrk 2\nplay 0,0,4\nacquire 0,0,1200\nstop",
    waveforms={"block": Waveform(data=(0.5,) * PULSE_LENGTH, index=0)},
    acquisitions={"readout": AcquisitionSpec(num_bins=1, index=0)},
)


def read(twin: Twin) -> complex:
    with Cluster.connect(twin.cluster_address, TIMEOUT) as cluster:
        cluster.upload_sequence(QRM_SLOT, SEQUENCER, READOUT)
        cluster.arm_sequencer(QRM_SLOT, SEQUENCER)
        cluster.start_sequencer(QRM_SLOT, SEQUENCER)
        cluster.wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT)
        bins = cluster.get_acquisitions(QRM_SLOT, SEQUENCER)["readout"].acquisition.bins
    return complex(bins.integration.path0[0], bins.integration.path1[0])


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
    "options, expected",
    [
        ({"modules": {QRM_SLOT: ModuleType.QCM}}, "slot 4"),
        ({"idn": "a\nb"}, "control character"),
    ],
)
def test_a_twin_that_is_refused_is_invalid_input(options, expected):
    with pytest.raises(RfqontrolError, match=expected) as raised:
        Twin.start(CHIP, WIRING, **options)
    assert raised.value.kind == ErrorKind.INVALID_INPUT


@pytest.mark.parametrize(
    "arguments, expected",
    [
        ({"chip": "chip"}, "chip must be a Chip"),
        ({"wiring": {}}, "wiring must be a Wiring"),
        ({"modules": {QRM_SLOT: "qcm"}}, "must be a ModuleType"),
        ({"modules": {-1: ModuleType.QCM}}, None),
        ({"port": 70000}, "port is 70000"),
        ({"seed": -1}, "seed is -1"),
        ({"seed": 2**64}, "seed is"),
        ({"cluster": 1}, "cluster must be a str"),
    ],
)
def test_a_twin_started_with_the_wrong_types_is_refused_before_it_starts(arguments, expected):
    arguments = {"chip": CHIP, "wiring": WIRING, **arguments}
    if expected is None:
        with pytest.raises(RfqontrolError):
            Twin.start(**arguments)
    else:
        with pytest.raises(TypeError, match=expected):
            Twin.start(**arguments)


def test_a_stopped_twin_stops_listening():
    twin = Twin.start(CHIP, WIRING)
    address = twin.cluster_address
    twin.stop()
    twin.stop()

    with pytest.raises(RfqontrolError, match="stopped"):
        twin.cluster_address
    with pytest.raises(RfqontrolError) as raised:
        Cluster.connect(address, TIMEOUT)
    assert raised.value.kind == ErrorKind.CONNECTION
