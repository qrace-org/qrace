# This code is part of Tergite
#
# (C) Copyright Martin Ahindura 2024
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Tests specific to the quantum executor service"""

import os
import shutil
from pathlib import Path
from types import SimpleNamespace

import pytest
import rfqontrol

from libs.device_parameters import DeviceCalibration
from libs.device_parameters.dtos import BackendConfig
from libs.quantum_executor.base.calibrator import CalibrationFiles, get_calibrator
from libs.quantum_executor.base.circuits import QasmCircuit
from libs.quantum_executor.base.quantum_job.dtos import NativeQobjConfig
from libs.quantum_executor.rfqontrol.executor import RfqontrolExecutor
from tests.utils.circuits import get_qasm
from tests.utils.env import (
    TEST_CALIBRATION_DEVICE_CONFIG_FILE,
    TEST_CALIBRATION_NODE_CONFIG_FILE,
    TEST_CALIBRATION_SPI_CONFIG_FILE,
    TEST_HARDWARE_CONFIG_FILE,
    TEST_INSTRUMENTS_FILE,
    TEST_SYSTEM_SEED_FILE,
)
from tests.utils.fixtures import get_fixture_path

_REAL_HARDWARE_CONFIG_FILE = get_fixture_path("generic-hardware-config.json")
_REAL_HARDWARE_INSTRUMENTS_FILE = get_fixture_path("real-instruments.yml")
_BACKEND_CONFIG_PATH = get_fixture_path("backend_config.toml")
_CALIBRATION_SEED_FILE = get_fixture_path("system.seed.toml")


def test_attempts_to_connect_to_real_hardware(tmp_path, mocker):
    """A device with real clusters has no chip, and its runs connect to them"""
    mocker.patch("libs.quantum_executor.rfqontrol.executor.CLUSTER_TIMEOUT", 0.5)
    executor = _create_executor(
        tmp_path,
        hardware_config_file=_REAL_HARDWARE_CONFIG_FILE,
        instruments_file=_REAL_HARDWARE_INSTRUMENTS_FILE,
        backend_config=_get_backend_config(simulator=None),
    )
    native_config = NativeQobjConfig.from_measurement_settings(
        meas_level=1, meas_return="single", shots=1, n_qubits=3
    )
    circuit = QasmCircuit(
        name="m", qasm=get_qasm("c[0] = measure $0;", num_clbits=1), num_clbits=1
    )
    (experiment,) = executor.to_circuit_experiments([circuit], native_config)

    with pytest.raises(rfqontrol.RfqontrolError):
        executor.run_native(
            experiment, native_config=native_config, logger=mocker.MagicMock()
        )


def test_a_dummy_cluster_without_a_chip_is_refused(tmp_path):
    with pytest.raises(ValueError, match=r"clusterA is a dummy cluster.*simulator"):
        _create_executor(tmp_path, backend_config=_get_backend_config(simulator=None))


def test_a_chip_behind_a_real_cluster_is_refused(tmp_path):
    with pytest.raises(ValueError, match="dummy instruments, but clusterA is not one"):
        _create_executor(
            tmp_path,
            hardware_config_file=_REAL_HARDWARE_CONFIG_FILE,
            instruments_file=_REAL_HARDWARE_INSTRUMENTS_FILE,
        )


def test_executors_of_two_instruments_files_are_built_one_after_another(tmp_path):
    other_instruments_file = tmp_path / "instruments.yml"
    shutil.copy(TEST_INSTRUMENTS_FILE, other_instruments_file)
    first = _create_executor(tmp_path)

    second = _create_executor(tmp_path, instruments_file=other_instruments_file)

    assert second.instruments.root
    first.close()
    second.close()


def test_executors_leave_no_file_descriptors_of_their_clusters_open(tmp_path):
    """A worker's executors would run out of those their twins' clusters left open"""
    _create_executor(tmp_path).close()
    open_count = len(os.listdir("/dev/fd"))

    _create_executor(tmp_path).close()
    _create_executor(tmp_path).close()

    assert len(os.listdir("/dev/fd")) == open_count


def test_executor_refuses_a_missing_calibrator_config(tmp_path):
    pytest.importorskip("rfqontrol_tuner")

    with pytest.raises(FileNotFoundError, match="rfqontrol-tuner's config .*x.toml"):
        _create_executor(
            tmp_path,
            calibrator="rfqontrol-tuner",
            calib_device_conf=tmp_path / "x.toml",
        )


def test_an_executor_without_a_calibrator_never_recalibrates(tmp_path):
    executor = _create_executor(tmp_path, calibrator="none")

    assert executor.recalibrate() is None
    executor.close()


def test_a_calibrator_not_installed_is_refused_naming_what_is_missing(tmp_path, mocker):
    mocker.patch(
        "importlib.import_module",
        side_effect=ModuleNotFoundError(
            "No module named 'rfqontrol_tuner'", name="rfqontrol_tuner"
        ),
    )

    with pytest.raises(ModuleNotFoundError, match="needs rfqontrol_tuner"):
        get_calibrator("rfqontrol-tuner", CalibrationFiles(*[tmp_path] * 4))


def test_no_calibrator_is_got_for_none(tmp_path):
    assert get_calibrator("none", CalibrationFiles(*[tmp_path] * 4)) is None


@pytest.mark.parametrize("is_pulse_limited", [True, False], ids=["limits", "no-limits"])
def test_executor_adds_frames_and_defcals_only_where_the_device_has_pulse_limits(
    is_pulse_limited,
):
    backend_config = BackendConfig.from_toml(
        _BACKEND_CONFIG_PATH, seed_file=TEST_SYSTEM_SEED_FILE
    )
    if not is_pulse_limited:
        backend_config = backend_config.model_copy(update={"pulse_limits": None})
    # it reads no more of the executor than its backend and hardware configs
    executor = SimpleNamespace(backend_config=backend_config, hardware_config=None)
    calibration = DeviceCalibration.from_config(backend_config)

    got = RfqontrolExecutor.add_pulse_calibration(executor, calibration)

    assert bool(got.frames) is is_pulse_limited
    assert bool(got.defcals) is is_pulse_limited


def _get_backend_config(**updates) -> BackendConfig:
    """Gets the test backend config with the test seed, its fields updated"""
    config = BackendConfig.from_toml(
        _BACKEND_CONFIG_PATH, seed_file=_CALIBRATION_SEED_FILE
    )
    return config.model_copy(update=updates)


def _create_executor(data_dir: Path, **kwargs) -> RfqontrolExecutor:
    """Gets an executor of the test device, its arguments those given or the test ones"""
    arguments = dict(
        hardware_config_file=TEST_HARDWARE_CONFIG_FILE,
        instruments_file=TEST_INSTRUMENTS_FILE,
        backend_config=_get_backend_config(),
        data_dir=data_dir,
        calib_node_conf=TEST_CALIBRATION_NODE_CONFIG_FILE,
        calib_device_conf=TEST_CALIBRATION_DEVICE_CONFIG_FILE,
        calib_spi_conf=TEST_CALIBRATION_SPI_CONFIG_FILE,
        calib_seed_file=TEST_SYSTEM_SEED_FILE,
    )
    return RfqontrolExecutor(**{**arguments, **kwargs})
