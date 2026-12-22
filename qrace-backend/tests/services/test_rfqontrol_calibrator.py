# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""rfqontrol-tuner's recalibration of the simulated chip on the rfqontrol executor's twin,
and gate-level jobs on what it finds"""

import math
import shutil

import pytest

pytest.importorskip("rfqontrol_tuner")

from rfqontrol_tuner import DeviceState  # noqa: E402

from libs.quantum_executor.base.calibrator import (  # noqa: E402
    CalibrationFiles,
    get_calibrator,
)
from libs.quantum_executor.rfqontrol.calibrator import get_calibration  # noqa: E402
from libs.quantum_executor.rfqontrol.twin import get_biases  # noqa: E402
from tests.utils.chips import (  # noqa: E402
    BELL_STATE,
    BELL_STATE_SHARES,
    CHIP_ELEMENTS,
    get_chip_backend_config,
    get_chip_config,
    get_chip_executor,
    get_outcome_shares,
)
from tests.utils.fixtures import get_fixture_path  # noqa: E402

# what gate-level jobs read on the calibration the tuner finds, q12's bit first
_EXPECTED_SHARES = {
    "x $0;": {"10": 1.0},
    "x $1;": {"01": 1.0},
    "sx $0;\nsx $0;\nx $1;": {"11": 1.0},
    BELL_STATE: BELL_STATE_SHARES,
}
# from rough guesses, through every qubit's node and the CZ's
_FULL_TIMEOUT = 7200


def test_rfqontrol_tuner_runs_on_the_rfqontrol_executor_alone(tmp_path):
    files = CalibrationFiles(
        seed_file=tmp_path / "seed.toml",
        device_config=get_fixture_path("chip_calib_device_config.toml"),
        spi_config=get_fixture_path("dummy_spi_config.calib.toml"),
        node_config=get_fixture_path("chip_node_config.rfqontrol-tuner.toml"),
    )

    with pytest.raises(ValueError, match="runs on the rfqontrol executor"):
        get_calibrator("rfqontrol-tuner", files, "quantify")
    assert get_calibrator("rfqontrol-tuner", files, "rfqontrol") is not None


def test_a_missing_config_of_rfqontrol_tuner_is_named(tmp_path):
    files = CalibrationFiles(
        seed_file=tmp_path / "seed.toml",
        device_config=tmp_path / "device_config.toml",
        spi_config=tmp_path / "spi_config.toml",
        node_config=get_fixture_path("chip_node_config.rfqontrol-tuner.toml"),
    )

    with pytest.raises(FileNotFoundError, match="rfqontrol-tuner's config"):
        get_calibrator("rfqontrol-tuner", files, "rfqontrol")


def test_the_tuners_state_is_the_devices_calibration(tmp_path):
    state = DeviceState.from_dict(
        {
            "transmons": {
                "q12": {
                    "clock_freqs": {"f01": 4.5116e9},
                    "rxy": {"amp180": 0.1, "duration": 2.8e-8, "motzoi": -0.1},
                    "extended_clock_freqs": {"readout_2state_opt": 7.2601e9},
                    "measure": {"acq_delay": 2.2e-7, "pulse_duration": 2.5e-6},
                    "measure_2state_opt": {"pulse_amp": 0.05},
                    "lda_coef_0": 1.0,
                    "lda_coef_1": 2.0,
                    "lda_intercept": 3.0,
                }
            },
            "couplers": {
                "q12_q13": {
                    "cz_pulse_frequency": 489.6e6,
                    "cz_pulse_amplitude": 0.4,
                    "cz_pulse_duration": 3e-7,
                    "parking_current": 1e-5,
                    "cz_dynamic_control": 90.0,
                    "cz_dynamic_target": -45.0,
                }
            },
            "cs": {},
        }
    )

    calibration = get_calibration(
        state, get_chip_backend_config(tmp_path), {"q12_q13": ("q13", "q12")}
    )

    (qubit,) = calibration.qubits
    assert (qubit.frequency.value, qubit.pi_pulse_amplitude.value) == (4.5116e9, 0.1)
    assert qubit.pulse_sigma.value == pytest.approx(2.8e-8 / 8)
    (resonator,) = calibration.resonators
    assert (resonator.frequency.value, resonator.pulse_amplitude.value) == (
        7.2601e9,
        0.05,
    )
    assert calibration.discriminators["lda"]["q12"] == {
        "coef_0": 1.0,
        "coef_1": 2.0,
        "intercept": 3.0,
    }
    coupler, kept = calibration.couplers
    assert (coupler.full_name, kept.full_name) == ("q12_q13", "q12_q14")
    assert (coupler.control_qubit, coupler.target_qubit) == ("q13", "q12")
    # the CZ's clock, below the mixer, as tergite-tuner's
    assert coupler.frequency.value == pytest.approx(4.4e9 - 489.6e6)
    assert coupler.cz_pulse_dc_bias.value == 1e-5
    assert coupler.control_rz_lambda.value == pytest.approx(math.pi / 2)
    assert coupler.target_rz_lambda.value == pytest.approx(-math.pi / 4)


def test_a_coupler_the_tuner_did_not_calibrate_keeps_its_calibration(tmp_path):
    backend_config = get_chip_backend_config(tmp_path)
    state = DeviceState.from_dict(
        {"transmons": {}, "couplers": {"q12_q13": {"cz_pulse_amplitude": 0.9}}}
    )

    calibration = get_calibration(state, backend_config, {}, tuned_couplers=set())

    coupler = calibration.couplers[0]
    seeds = backend_config.calibration_config.coupler[0]
    assert coupler.full_name == "q12_q13"
    assert coupler.cz_pulse_amplitude.value == seeds["cz_pulse_amplitude"] != 0.9


def test_the_twin_biases_each_coupler_on_its_dac_of_the_spi_config():
    biases = get_biases(
        {"q12_q13": {"spi_module_number": 1, "dac_name": "dac2"}}, "spi_rack"
    )

    (bias,) = biases.values()
    assert (bias.component, bias.module, bias.dac) == ("spi_rack", 1, 2)
    with pytest.raises(ValueError, match="dac4 is not dac0 to dac3"):
        get_biases({"q12_q13": {"spi_module_number": 1, "dac_name": "dac4"}}, "spi")


@pytest.mark.full_recalibration
@pytest.mark.timeout(_FULL_TIMEOUT)
def test_rfqontrol_tuner_calibrates_the_chip_from_rough_guesses(tmp_path, mocker):
    """From the device config's guesses, each frequency 0.5 to 1.3 MHz off, through
    every qubit's node and the CZ's, parking the coupler"""
    seed_file = tmp_path / "sim_2q.rough.seed.toml"
    shutil.copy(get_fixture_path("sim_2q.rough.seed.toml"), seed_file)
    executor = get_chip_executor(
        tmp_path, seed_file, calibrator="rfqontrol-tuner", executor_type="rfqontrol"
    )

    calibration = executor.recalibrate()

    _check_calibration(executor, calibration, mocker)
    assert seed_file.with_suffix(".rfqontrol-tuner.json").exists()
    executor.close()


def _check_calibration(executor, calibration, mocker) -> None:
    """Checks the qubits' frequencies the tuner found, the coupler's CZ, and gate-level
    jobs on them"""
    chip = get_chip_config()
    found = {f"q{int(qubit.id)}": qubit.frequency.value for qubit in calibration.qubits}
    for name in CHIP_ELEMENTS:
        assert found[name] == pytest.approx(chip.qubits[name].frequency, abs=60e3)
    (coupler,) = calibration.couplers
    assert coupler.full_name == "q12_q13"
    assert coupler.cz_pulse_duration_constant.value > 0
    for body, expected in _EXPECTED_SHARES.items():
        shares = get_outcome_shares(executor, body, mocker)
        for outcome, share in shares.items():
            assert share == pytest.approx(expected.get(outcome, 0.0), abs=0.1), body
