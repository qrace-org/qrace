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

"""Datasets recorded earlier, and the twin itself."""

from __future__ import annotations

import numpy as np
import pytest
from conftest import CLUSTER, DATA, read
from rfqontrol_tuner import TunerError, Twin, analyse, read_dataset

RESONATOR = DATA / "resonator_spectroscopy/20240904-151511-375"


def test_a_recorded_dataset_is_read_as_arrays() -> None:
    dataset = read_dataset(RESONATOR)

    assert dataset.variables
    for variable in dataset.variables.values():
        assert variable.values.shape == tuple(
            len(dataset.axes[axis].values) for axis in variable.axes
        )
        assert np.all(np.isfinite(variable.values))


def test_a_recorded_dataset_is_analysed_with_no_instrument() -> None:
    fits = analyse("resonator_spectroscopy", RESONATOR, "q06")

    assert fits["frequency"].value > 6e9


def test_a_missing_dataset_is_an_io_error(tmp_path) -> None:
    with pytest.raises(TunerError) as raised:
        read_dataset(tmp_path / "missing")
    assert raised.value.kind == "io"


def test_a_twin_gives_its_addresses_until_it_stops() -> None:
    twin = Twin.start(read("chip.toml"), read("wiring.toml"), cluster=CLUSTER, seed=7)
    host, port = twin.cluster_address.rsplit(":", 1)
    assert host and int(port) > 0
    assert all(port.startswith("socket://") for port in twin.rack_addresses.values())

    twin.stop()
    twin.stop()
    with pytest.raises(TunerError, match="stopped"):
        twin.cluster_address  # noqa: B018


def test_a_twin_of_a_chip_that_cannot_be_used_is_invalid_input() -> None:
    with pytest.raises(TunerError) as raised:
        Twin.start("not a chip", read("wiring.toml"))
    assert raised.value.kind == "invalid_input"
