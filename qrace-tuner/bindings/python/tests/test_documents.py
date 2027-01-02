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

"""The configurations and device states a session takes, read and checked as they are made."""

from __future__ import annotations

import copy
import enum
import pickle

import pytest
from qrace.tuner import (
    DeviceConfig,
    DeviceState,
    ErrorKind,
    Limits,
    NodeConfig,
    SpiConfig,
    Status,
    TunerError,
)
from utils.files import CHIP, read

DOCUMENTS = [
    (DeviceConfig, "device_config.toml"),
    (NodeConfig, "node_config.toml"),
    (Limits, "limits.toml"),
    (SpiConfig, "spi_config.toml"),
]


@pytest.mark.parametrize(("kind", "name"), DOCUMENTS)
def test_a_document_is_read_alike_from_toml_json_a_dict_and_a_file(kind: type, name: str) -> None:
    document = kind.from_toml(read(name))

    assert kind.from_file(CHIP / name) == document
    assert kind.from_json(document.to_json()) == document
    assert kind.from_dict(document.to_dict()) == document
    assert pickle.loads(pickle.dumps(document)) == document
    assert copy.deepcopy(document) == document
    assert document != object()


@pytest.mark.parametrize(
    ("kind", "text"),
    [
        (DeviceConfig, "[device]\nname = 5"),
        (DeviceConfig, "not toml ["),
        (NodeConfig, "t1 = 5"),
        (Limits, "max_current = 1e-3"),
        (SpiConfig, '[c]\nspi_module_number = 16\ndac_name = "dac0"'),
        (SpiConfig, '[c]\nspi_module_number = 1\ndac_name = "dac9"'),
    ],
)
def test_a_document_that_is_not_one_is_invalid_input(kind: type, text: str) -> None:
    with pytest.raises(TunerError) as raised:
        kind.from_toml(text)
    assert raised.value.kind is ErrorKind.INVALID_INPUT, raised.value


def test_a_file_is_read_by_its_extension(tmp_path) -> None:
    (tmp_path / "device.yaml").write_text("device: {}")

    with pytest.raises(TunerError) as raised:
        DeviceConfig.from_file(tmp_path / "device.yaml")
    assert raised.value.kind is ErrorKind.INVALID_INPUT
    with pytest.raises(TunerError) as raised:
        DeviceConfig.from_file(tmp_path / "missing.toml")
    assert raised.value.kind is ErrorKind.IO


def test_from_dict_takes_a_mapping() -> None:
    with pytest.raises(TypeError):
        NodeConfig.from_dict("t1 = {}")
    with pytest.raises(TypeError):
        NodeConfig.from_toml(5)


def test_a_device_state_gives_each_element_s_values_and_statuses() -> None:
    state = DeviceState.from_dict(
        {
            "transmons": {"q06": {"rxy": {"amp180": 0.25}}},
            "couplers": {"q06_q07": {"parking_current": 1e-3}},
            "cs": {"q06": {"rabi_oscillations": "calibrated", "t1": "not_calibrated"}},
        }
    )

    assert state.transmons == {"q06": {"rxy": {"amp180": 0.25}}}
    assert state.couplers == {"q06_q07": {"parking_current": 1e-3}}
    assert state.statuses == {
        "q06": {"rabi_oscillations": Status.CALIBRATED, "t1": Status.NOT_CALIBRATED}
    }
    with pytest.raises(TunerError) as raised:
        DeviceState.from_dict({"cs": {"q06": {"t1": "done"}}})
    assert raised.value.kind is ErrorKind.INVALID_INPUT


def test_the_enumerations_are_enums() -> None:
    for kind in (ErrorKind, Status):
        assert issubclass(kind, enum.Enum)
    assert ErrorKind("invalid_input") is ErrorKind.INVALID_INPUT
    assert Status.NOT_CALIBRATED.value == "not_calibrated"


def test_a_document_cannot_be_changed() -> None:
    document = DeviceConfig.from_file(CHIP / "device_config.toml")

    with pytest.raises(AttributeError):
        document.name = "other"  # type: ignore[misc]
