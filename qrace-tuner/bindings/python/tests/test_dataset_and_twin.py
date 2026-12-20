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

import json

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


def test_numbers_that_are_not_finite_are_kept(tmp_path) -> None:
    np.save(tmp_path / "points.npy", np.array([0.0, 1.0, 2.0]))
    np.save(tmp_path / "yq06.npy", np.array([complex(np.nan, np.inf), -np.inf, 1.5 - 2j]))
    description = {
        "axes": {"points": {}},
        "variables": {"yq06": {"axes": ["points"]}},
    }
    (tmp_path / "dataset.json").write_text(json.dumps(description))

    values = read_dataset(tmp_path)["yq06"].values

    assert np.isnan(values[0].real) and values[0].imag == np.inf
    assert values[1] == -np.inf and values[2] == 1.5 - 2j
    assert not values.flags.writeable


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


@pytest.mark.parametrize(
    "arguments",
    [
        {"chip": "not a chip"},
        {"chip": None},
        {"port": -1},
        {"port": "1"},
        {"seed": True},
        {"modules": {"a": "qcm"}},
    ],
)
def test_a_twin_that_cannot_be_started_is_invalid_input(arguments: dict) -> None:
    given = {"chip": read("chip.toml"), "wiring": read("wiring.toml"), **arguments}

    with pytest.raises(TunerError) as raised:
        Twin.start(given.pop("chip"), given.pop("wiring"), **given)
    assert raised.value.kind == "invalid_input", raised.value
