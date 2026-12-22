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
"""Recalibration with rfqontrol-tuner, which tergite-backend[rfqontrol-tuner] installs, on
the rfqontrol executor's clusters or twin"""

import logging
import math
from pathlib import Path
from typing import Any, Dict, List, Mapping, Optional, Sequence, Tuple

from rfqontrol_tuner import DeviceConfig, DeviceState, NodeConfig, Session, SpiConfig

from libs.device_parameters import BackendConfig, DeviceCalibration
from libs.device_parameters.dtos import (
    CalibrationValue,
    CouplerCalibration,
    QubitCalibration,
    ResonatorCalibration,
)
from libs.quantum_executor.base.calibrator import (
    CalibrationFiles,
    Calibrator,
    check_files_exist,
)
from libs.quantum_executor.rfqontrol.hardware import CalibrationHardware
from utils.datetime import utc_now_str

# the qubits' nodes, in order: tergite-tuner's of a recalibration
QUBIT_NODES = (
    "resonator_spectroscopy",
    "qubit_01_spectroscopy",
    "rabi_oscillations",
    "ramsey_correction",
    "motzoi_parameter",
    "n_rabi_oscillations",
    "resonator_spectroscopy_1",
    "ro_frequency_two_state_optimization",
    "ro_amplitude_two_state_optimization",
    "qubit_12_spectroscopy",
    "rabi_oscillations_12",
    "ramsey_correction_12",
    "motzoi_12_parameter",
    "resonator_spectroscopy_2",
    "ro_frequency_three_state_optimization",
    "ro_amplitude_three_state_optimization",
    "three_state_discrimination",
)
# the couplers' nodes, in order: tergite-tuner's, around the CZ the device config guesses
# or the last recalibration found, at the coupler's parking current
COUPLER_NODES = ("cz_chevron", "cz_calibration", "cz_local_phases", "cz_rb")
# what measures the qubits' gates, of which the backend keeps nothing: last, as the tuner
# runs no coupler whose qubit fails a node before it
BENCHMARKING_NODES = ("randomized_benchmarking",)
# the frequency of the mixer that the couplers' CZ pulses play through, which the tuner
# keeps each CZ's frequency as its offset from, as tergite-tuner
_CZ_MIXER_FREQUENCY = 4.4e9
# a DRAG pulse is this many of its sigmas long, as the tuner's
_DRAG_SIGMAS = 8


class RfqontrolTunerCalibrator(Calibrator[CalibrationHardware]):
    """Recalibrates the device with rfqontrol-tuner, from tergite-tuner's configs, on the
    rfqontrol executor's clusters, or on its twin as on real hardware"""

    def __init__(self, files: CalibrationFiles):
        """
        Args:
            files: the backend's calibration files, tergite-tuner's configs among them,
                each read here once, and checked by rfqontrol-tuner

        Raises:
            FileNotFoundError: rfqontrol-tuner's config {file} not found
            TunerError: rfqontrol-tuner refuses a config
        """
        check_files_exist("rfqontrol-tuner", files.node_config, files.device_config)
        self.files = files
        self.device_config = DeviceConfig.from_file(files.device_config)
        self.node_config = NodeConfig.from_file(files.node_config)
        self.spi_config = (
            SpiConfig.from_file(files.spi_config)
            if Path(files.spi_config).is_file()
            else None
        )

    @property
    def results_file(self) -> Path:
        """Where the tuner's device state of the last recalibration is kept, beside the
        seed, which the next starts from"""
        return Path(self.files.seed_file).with_suffix(".rfqontrol-tuner.json")

    def recalibrate(self, hardware: CalibrationHardware) -> DeviceCalibration:
        """Recalibrates the device, from the tuner's device state of the last
        recalibration, or from its device config the first time

        Its couplers are recalibrated where an SPI rack sets their currents; without
        one, they keep the calibration the device has.

        Args:
            hardware: the executor's clusters, or twin, to run on

        Returns:
            the new calibration

        Raises:
            TunerError: the session cannot open, or a node cannot run
        """
        backend_config = hardware.backend_config
        device = backend_config.device_config
        couplers = (
            [f"{q1}_{q2}" for q1, q2 in device.coupling_dict.values()]
            if hardware.spi_port is not None and self.spi_config is not None
            else []
        )
        start = (
            DeviceState.from_file(self.results_file)
            if self.results_file.exists()
            else None
        )
        nodes = [
            *QUBIT_NODES,
            *(COUPLER_NODES if couplers else ()),
            *BENCHMARKING_NODES,
        ]
        logging.info(f"recalibrating {device.qubit_ids} and {couplers}...")
        with Session.open(
            qubits=device.qubit_ids,
            couplers=couplers,
            device_config=self.device_config,
            node_config=self.node_config,
            spi_config=self.spi_config if couplers else None,
            spi_port=hardware.spi_port if couplers else None,
            hardware_config=hardware.hardware_config,
            clusters=hardware.clusters,
            start=start,
            output=hardware.data_dir / "rfqontrol-tuner" / utc_now_str(),
            timeout=hardware.timeout,
        ) as session:
            runs = session.run_nodes(nodes)
            state = session.device_state
        for run in runs:
            for element, failure in run.failures.items():
                logging.warning(f"{run.node}: {element} not calibrated: {failure}")
        self.results_file.write_text(state.to_json())
        return get_calibration(
            state, backend_config, self._get_coupler_roles(), set(couplers)
        )

    def _get_coupler_roles(self) -> Dict[str, Tuple[str, str]]:
        """Gets each coupler's control and target qubits, by its name, as the device
        config gives them, those of couplers it gives none left out"""
        couplers = self.device_config.to_dict().get("device", {}).get("coupler", {})
        return {
            name: (coupler["control_qubit"], coupler["target_qubit"])
            for name, coupler in couplers.items()
            if "control_qubit" in coupler and "target_qubit" in coupler
        }


def create_calibrator(files: CalibrationFiles) -> RfqontrolTunerCalibrator:
    """Creates the rfqontrol-tuner calibrator of the backend's calibration files

    Args:
        files: the backend's calibration files

    Returns:
        the calibrator

    Raises:
        FileNotFoundError: rfqontrol-tuner's config {file} not found
        TunerError: rfqontrol-tuner refuses a config
    """
    return RfqontrolTunerCalibrator(files)


def get_calibration(
    state: DeviceState,
    backend_config: BackendConfig,
    coupler_roles: Mapping[str, Tuple[str, str]],
    tuned_couplers: Optional[set] = None,
) -> DeviceCalibration:
    """Gets the device's calibration from the tuner's device state, as tergite-tuner's
    results give it

    Args:
        state: the tuner's device state, in tergite-tuner's shape
        backend_config: the backend's config, with the calibration the device has now
        coupler_roles: each coupler's control and target qubits, by its name; one
            without takes the order of its name
        tuned_couplers: the couplers the tuner calibrated; the others keep the
            calibration the device has; all of the state's if none

    Returns:
        the calibration
    """
    transmons = state.transmons
    general = backend_config.general_config
    tuned = set(state.couplers) if tuned_couplers is None else tuned_couplers
    coupler_ids = {
        f"{q1}_{q2}": int(key.lstrip("u"))
        for key, (q1, q2) in backend_config.device_config.coupling_dict.items()
    }
    couplers = _get_couplers(state.couplers, tuned, coupler_ids, coupler_roles)
    if backend_config.calibration_config is not None:
        kept = DeviceCalibration.from_config(backend_config).couplers or []
        couplers += [c for c in kept if c.full_name not in tuned]
    return DeviceCalibration(
        name=general.name,
        version=general.version,
        qubits=[_get_qubit(name, record) for name, record in transmons.items()],
        resonators=[_get_resonator(name, record) for name, record in transmons.items()],
        couplers=sorted(couplers, key=lambda coupler: coupler.id),
        discriminators={
            "lda": {
                name: {
                    "coef_0": record.get("lda_coef_0"),
                    "coef_1": record.get("lda_coef_1"),
                    "intercept": record.get("lda_intercept"),
                }
                for name, record in transmons.items()
            }
        },
        last_calibrated=utc_now_str(),
    )


def _get(record: Mapping[str, Any], field: str) -> Any:
    """Gets a field of an element's record, as {group}:{name}, or none"""
    value: Any = record
    for part in field.split(":"):
        if not isinstance(value, Mapping):
            return None
        value = value.get(part)
    return value


def _get_qubit(name: str, record: Mapping[str, Any]) -> QubitCalibration:
    """Gets a qubit's calibration from its record"""
    duration = _get(record, "rxy:duration")
    return QubitCalibration(
        id=name,
        frequency=CalibrationValue.from_scalar(
            _get(record, "clock_freqs:f01"), unit="Hz"
        ),
        pi_pulse_amplitude=CalibrationValue.from_scalar(_get(record, "rxy:amp180")),
        pi_pulse_duration=CalibrationValue.from_scalar(duration, unit="s"),
        pi_pulse_motzoi=CalibrationValue.from_scalar(_get(record, "rxy:motzoi")),
        pulse_type=CalibrationValue.from_scalar("Gaussian"),
        pulse_sigma=CalibrationValue.from_scalar(
            None if duration is None else duration / _DRAG_SIGMAS, unit="s"
        ),
        t1_decoherence=CalibrationValue.from_scalar(_get(record, "t1_time"), unit="us"),
        t2_decoherence=CalibrationValue.from_scalar(
            _get(record, "t2_echo_time"), unit="us"
        ),
    )


def _get_resonator(name: str, record: Mapping[str, Any]) -> ResonatorCalibration:
    """Gets a qubit's resonator's calibration from its record: its readout of two
    states"""
    return ResonatorCalibration(
        id=name,
        acq_delay=CalibrationValue.from_scalar(
            _get(record, "measure:acq_delay"), unit="s"
        ),
        acq_integration_time=CalibrationValue.from_scalar(
            _get(record, "measure:integration_time"), unit="s"
        ),
        frequency=CalibrationValue.from_scalar(
            _get(record, "extended_clock_freqs:readout_2state_opt"), unit="Hz"
        ),
        pulse_delay=CalibrationValue.from_scalar(
            _get(record, "measure:ro_pulse_delay") or 0.0, unit="s"
        ),
        pulse_duration=CalibrationValue.from_scalar(
            _get(record, "measure:pulse_duration"), unit="s"
        ),
        pulse_amplitude=CalibrationValue.from_scalar(
            _get(record, "measure_2state_opt:pulse_amp")
        ),
        pulse_type=CalibrationValue.from_scalar("Square"),
    )


def _get_couplers(
    couplers: Mapping[str, Mapping[str, Any]],
    tuned: set,
    ids: Mapping[str, int],
    roles: Mapping[str, Tuple[str, str]],
) -> List[CouplerCalibration]:
    """Gets the calibration of each tuned coupler the backend config couples"""
    return [
        _get_coupler(name, record, ids[name], roles.get(name, name.split("_")))
        for name, record in couplers.items()
        if name in tuned and name in ids
    ]


def _get_coupler(
    name: str, record: Mapping[str, Any], index: int, role: Sequence[str]
) -> CouplerCalibration:
    """Gets a coupler's calibration from its record: its CZ, at its parking current"""
    frequency = _get(record, "cz_pulse_frequency")
    control, target = (_get(record, field) for field in _PHASES)
    return CouplerCalibration(
        id=index,
        full_name=name,
        control_qubit=role[0],
        target_qubit=role[1],
        frequency=CalibrationValue.from_scalar(
            None if frequency is None else _CZ_MIXER_FREQUENCY - frequency, unit="Hz"
        ),
        cz_pulse_amplitude=CalibrationValue.from_scalar(
            _get(record, "cz_pulse_amplitude")
        ),
        cz_pulse_dc_bias=CalibrationValue.from_scalar(_get(record, "parking_current")),
        cz_pulse_duration_constant=CalibrationValue.from_scalar(
            _get(record, "cz_pulse_duration"), unit="s"
        ),
        control_rz_lambda=CalibrationValue.from_scalar(
            None if control is None else math.radians(control), unit="rad"
        ),
        target_rz_lambda=CalibrationValue.from_scalar(
            None if target is None else math.radians(target), unit="rad"
        ),
        pulse_type=CalibrationValue.from_scalar("wacqt_cz"),
    )


# the coupler's fields of the phases the CZ leaves on its control and target, in degrees
_PHASES = ("cz_dynamic_control", "cz_dynamic_target")
