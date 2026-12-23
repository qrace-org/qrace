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
"""The rfqontrol executor: each circuit, as it was written, compiled by rfqontrol for the
device's Qblox clusters and run on them, or on its twin of a simulated chip"""

import json
import logging
import math
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Dict, List, Mapping, Optional, Sequence, Tuple

import numpy as np
import rfqontrol
import toml
import xarray
from rfqontrol.operations import LoopStrategy
from rfqontrol.qblox import (
    AcquisitionResult,
    Cluster,
    ClusterInstructions,
    HardwareConfig,
)
from rfqontrol.spirack import SpiModuleType, SpiRack
from rfqontrol.twin import BiasLine, Twin

from libs.device_parameters import BackendConfig, DeviceCalibration
from utils.exc import UnsupportedCircuitError

from ..base.calibrator import (
    CalibrationFiles,
    CalibratorName,
    get_calibrator,
    save_calibration_seed,
)
from ..base.circuits import CircuitExperiment, QasmCircuit
from ..base.executor import QuantumExecutor
from ..base.pulses import Play
from ..base.quantum_job import get_experiment_name
from ..base.quantum_job.dtos import MeasRet, NativeQobjConfig
from ..base.quantum_job.typing import QExperimentResult
from ..utils.instruments import (
    CLUSTER_INSTRUMENT_TYPE,
    SPI_RACK_INSTRUMENT_TYPE,
    InstrumentConfig,
    Instruments,
)
from ..utils.logger import ExperimentLogger
from .circuits import MAX_OPERATIONS, ReadCircuit, read_circuit
from .configuration import get_device_config
from .defcals import add_pulse_calibration
from .device import get_device, get_element_name, get_frame_frequencies
from .hardware import CalibrationHardware
from .twin import get_biases, get_chip, get_modules, get_wiring

# how long, in seconds, the twin may take to answer a program beyond how long it plays: it
# simulates each shot, which takes far longer than the shot, as the CZ's benchmarking's
# sequences of many two-qubit Cliffords do
_TWIN_TIMEOUT = 1800.0
# how long a cluster may take to answer, and to finish beyond what its program plays
CLUSTER_TIMEOUT = 10.0
# the same of the twin of a simulated chip, which answers once it has played the chip
TWIN_TIMEOUT = 300.0
# the port of a cluster's SCPI server, where its address gives none
SCPI_PORT = 5025
_logger = logging.getLogger(__name__)


@dataclass(frozen=True)
class CompiledProgram:
    """A circuit's program, compiled for the clusters

    Attributes:
        qasm: the program, the circuit as it was written
        labels: the label of each acquisition channel's results, in the channels' order
        instructions: each cluster's instructions, by its name
        shot_duration: the seconds one shot takes
    """

    qasm: str
    labels: Tuple[str, ...]
    instructions: Mapping[str, ClusterInstructions]
    shot_duration: float


class RfqontrolExecutor(QuantumExecutor):
    """Runs a device's circuits with rfqontrol: on its clusters, or on rfqontrol's twin of
    the chip of its backend config's simulator section"""

    def __init__(
        self,
        hardware_config_file: Path,
        instruments_file: Path,
        backend_config: BackendConfig,
        *,
        data_dir: Path,
        calib_node_conf: Optional[Path] = None,
        calib_device_conf: Optional[Path] = None,
        calib_spi_conf: Optional[Path] = None,
        calib_seed_file: Optional[Path] = None,
        calibrator: CalibratorName = "none",
    ) -> None:
        """
        Args:
            hardware_config_file: the clusters' Qblox hardware compilation config, which
                rfqontrol reads
            instruments_file: the instruments: the clusters' addresses and modules
            backend_config: the device's backend config, with its calibration
            data_dir: the directory where to save experiment data
            calib_node_conf: the calibrator's settings of each node
            calib_device_conf: the device's rough parameters
            calib_spi_conf: the SPI rack's DAC of each coupler
            calib_seed_file: the calibration seed
            calibrator: the calibrator the device recalibrates with; none never
                recalibrates it

        Raises:
            ValueError: a dummy cluster plays on a simulated chip, but there is none
            ValueError: a simulated chip plays behind dummy instruments, but {name} is not
            ValueError: a simulated chip plays behind one cluster, but the instruments file
                lists {n}
            RfqontrolError: the twin cannot start, or a cluster cannot be reached
        """
        super().__init__(data_dir=data_dir, backend_config=backend_config)
        self.calib_seed_file = Path(calib_seed_file or "")
        self._spi_config_file = Path(calib_spi_conf or "")
        self._calibrator = get_calibrator(
            calibrator,
            CalibrationFiles(
                seed_file=Path(calib_seed_file or ""),
                device_config=Path(calib_device_conf or ""),
                spi_config=Path(calib_spi_conf or ""),
                node_config=Path(calib_node_conf or ""),
            ),
        )
        self.hardware_config = _get_hardware_config(hardware_config_file)
        # read once, and checked there, for rfqontrol to compile with
        self._hardware_config = HardwareConfig.from_dict(self.hardware_config)
        self.instruments = Instruments.from_yaml(instruments_file)
        self._clusters = {
            name: conf
            for name, conf in self.instruments.root.items()
            if conf.instrument_type == CLUSTER_INSTRUMENT_TYPE
        }
        self._rack = self._get_rack()
        self._biases: Dict[str, BiasLine] = {}
        self._twin = self._start_twin()
        self._set_parking_currents()
        self._addresses = self._get_addresses()
        self._apply_calibration()

    def to_circuit_experiments(
        self, circuits: List[QasmCircuit], native_config: NativeQobjConfig, /
    ) -> List[CircuitExperiment[CompiledProgram]]:
        """Compiles the circuits of a gate-level job for the clusters, each circuit qubit i
        being the i-th qubit by its number

        Args:
            circuits: the circuits of the job
            native_config: the native config for the job

        Returns:
            an experiment per circuit, whose duration its compilation gives

        Raises:
            UnsupportedCircuitError: a circuit has a gate or qubits the device lacks, needs
                what is not calibrated, or is refused by rfqontrol
        """
        experiments = []
        for idx, circuit in enumerate(circuits):
            read = read_circuit(circuit, self.backend_config)
            if read.refusal is not None:
                raise UnsupportedCircuitError(read.refusal)
            self._check_calibration(read)
            self._check_sample_time(read)
            compiled = self._get_compiled(circuit.qasm, read, native_config.shots)
            experiments.append(
                CircuitExperiment(
                    name=get_experiment_name(circuit.name, idx + 1),
                    schedule=compiled,
                    duration=round(compiled.shot_duration * native_config.shots, 12),
                    readout=read.readout,
                )
            )
        return experiments

    def run_native(
        self,
        experiment: CircuitExperiment[CompiledProgram],
        /,
        *,
        native_config: NativeQobjConfig,
        logger: ExperimentLogger,
    ) -> QExperimentResult:
        """Runs a circuit's program on the clusters

        Args:
            experiment: the experiment to run
            native_config: native config for the job
            logger: the logger for the given experiment

        Returns:
            xarray.Dataset of results, one data variable per acquisition channel
        """
        delay = self.instruments.experiment_delay
        if delay > 0:
            time.sleep(delay)
        compiled = experiment.schedule
        logger.info(f"Program of {experiment.name}:\n{compiled.qasm}")
        answer_timeout = CLUSTER_TIMEOUT if self._twin is None else TWIN_TIMEOUT
        timeout = experiment.duration + answer_timeout
        clusters = {
            name: Cluster.connect(self._addresses[name], answer_timeout)
            for name in compiled.instructions
        }
        try:
            for name, cluster in clusters.items():
                cluster.prepare(compiled.instructions[name])
            for name, cluster in clusters.items():
                cluster.start(compiled.instructions[name])
            results = {}
            for name, cluster in clusters.items():
                cluster.wait_done(compiled.instructions[name], timeout)
                results.update(cluster.get_results(compiled.instructions[name]))
        finally:
            for cluster in clusters.values():
                cluster.close()
        return _get_dataset(
            results,
            compiled.labels,
            is_averaged=native_config.meas_return == MeasRet.AVERAGED,
        )

    def add_pulse_calibration(
        self, calibration: DeviceCalibration
    ) -> DeviceCalibration:
        """Adds to the calibration the frames the device's pulse-level jobs may play on and
        its gates' defcals, each playing what its gate plays; none if its backend config
        sets no pulse limits, as it then takes no pulse-level jobs

        Args:
            calibration: the device's calibration, of this executor's backend config

        Returns:
            the calibration, with the frames and defcals where the device takes
            pulse-level jobs
        """
        return add_pulse_calibration(
            calibration, self.backend_config, self.hardware_config
        )

    def recalibrate(self, **kwargs: Any) -> DeviceCalibration | None:
        """Recalibrates the device with its calibrator, on its clusters or twin, and
        keeps the calibration in the seed file and for the jobs after it

        Returns:
            the new calibration; none if the device has no calibrator
        """
        if self._calibrator is None:
            return None
        calibration = self._calibrator.recalibrate(
            CalibrationHardware(
                backend_config=self.backend_config,
                hardware_config=self._hardware_config,
                clusters=self._addresses,
                spi_port=self._get_spi_port(),
                data_dir=Path(self.data_dir),
                timeout=None if self._twin is None else _TWIN_TIMEOUT,
            )
        )
        logging.info(f"calibration complete. Saving to {self.calib_seed_file}...")
        save_calibration_seed(calibration, self.calib_seed_file)
        # so that the jobs after it run on it, not on the calibration it began with
        self.backend_config = self.backend_config.model_copy(
            update={"calibration_config": calibration.to_calibration_config()}
        )
        self._apply_calibration()
        return calibration

    def close(self) -> None:
        """Stops the twin of a simulated chip"""
        if self._twin is not None:
            self._twin.stop()
            self._twin = None

    def _apply_calibration(self) -> None:
        """Takes the device's pulses from its backend config's calibration"""
        self._device = get_device(self.backend_config)
        self._frame_frequencies = get_frame_frequencies(self.backend_config)
        self._device_config = get_device_config(
            self.backend_config, self.hardware_config
        )

    def _check_sample_time(self, read: ReadCircuit) -> None:
        """Refuses waveforms whose samples are not rfqontrol's, which would be played at
        the wrong rate

        Raises:
            UnsupportedCircuitError: a block's samples are {dt} s apart, but rfqontrol
                plays one a nanosecond
        """
        dt = self.backend_config.general_config.dt
        operations = () if read.pulses is None else read.pulses.operations
        if not math.isclose(dt, 1e-9) and any(
            isinstance(op, Play) for op in operations
        ):
            raise UnsupportedCircuitError(
                f"a block's samples are {dt} s apart, but rfqontrol plays one a "
                "nanosecond"
            )

    def _check_calibration(self, read: ReadCircuit) -> None:
        """Refuses a circuit that needs a frame or a pulse the calibration lacks

        Raises:
            UnsupportedCircuitError: frame {name} is not one of the device's: {names}
            UnsupportedCircuitError: qubit {name} is not calibrated
            UnsupportedCircuitError: qubits {a} and {b} have no coupler
        """
        for frame in read.frames:
            if frame not in self._frame_frequencies:
                names = ", ".join(sorted(self._frame_frequencies)) or "none"
                raise UnsupportedCircuitError(
                    f"frame {frame} is not one of the device's: {names}"
                )
        for need in read.needs:
            # a CZ plays on its coupler's flux and shifts the phases of its drives
            is_read = need.kind == "read"
            for qubit_id in need.qubit_ids:
                qubit = self._device.qubits.get(qubit_id)
                if qubit is None or not (qubit.is_read if is_read else qubit.is_driven):
                    raise UnsupportedCircuitError(
                        f"qubit {get_element_name(qubit_id)} is not calibrated"
                    )
            if need.kind == "coupler" and not self._device.get_coupler(*need.qubit_ids):
                first, second = map(get_element_name, need.qubit_ids)
                raise UnsupportedCircuitError(
                    f"qubits {first} and {second} have no coupler"
                )

    def _get_compiled(
        self, qasm: str, read: ReadCircuit, shots: int
    ) -> CompiledProgram:
        """Compiles a circuit's program to each cluster's instructions

        Raises:
            UnsupportedCircuitError: rfqontrol refuses the program
        """
        try:
            schedule = rfqontrol.convert_to_schedule(
                qasm,
                time_step=self.backend_config.general_config.dt,
                repetitions=shots,
                device=self._device_config,
                loop_strategy=LoopStrategy.UNROLLED,
                max_operations=MAX_OPERATIONS,
            )
            timed = rfqontrol.compile_to_device(schedule, self._device_config)
            compiled = rfqontrol.qblox.compile(timed, self._hardware_config)
        except rfqontrol.RfqontrolError as exp:
            raise UnsupportedCircuitError(f"rfqontrol refuses the circuit: {exp}")
        return CompiledProgram(
            qasm=qasm,
            labels=read.labels,
            instructions=compiled.clusters,
            shot_duration=timed.duration,
        )

    def _start_twin(self) -> Optional[Twin]:
        """Starts the twin of the simulated chip of the backend config's simulator
        section, behind the instruments' one dummy cluster; none for a device on clusters

        Raises:
            ValueError: a dummy cluster plays on a simulated chip, but there is none
            ValueError: a simulated chip plays behind dummy instruments, but {name} is not
            ValueError: a simulated chip plays behind one cluster, but the instruments file
                lists {n}
        """
        simulator = self.backend_config.simulator
        if simulator is None:
            dummies = [name for name, conf in self._clusters.items() if conf.is_dummy]
            if dummies:
                raise ValueError(
                    f"{', '.join(dummies)} is a dummy cluster, which plays on a simulated "
                    "chip: add a [simulator.chip] section to the backend config, or set "
                    "is_dummy to false for a real cluster"
                )
            return None
        real = [
            name
            for name, conf in {
                **self._clusters,
                **dict([self._rack] if self._rack else []),
            }.items()
            if not conf.is_dummy
        ]
        if real:
            raise ValueError(
                "a simulated chip plays behind dummy instruments, but "
                f"{', '.join(real)} is not one"
            )
        if len(self._clusters) != 1:
            raise ValueError(
                f"a simulated chip plays behind one cluster, but the instruments file "
                f"lists {len(self._clusters)}"
            )
        ((name, conf),) = self._clusters.items()
        if self._rack is not None and self._spi_config_file.is_file():
            self._biases = get_biases(toml.load(self._spi_config_file), self._rack[0])
        return Twin.start(
            get_chip(simulator.chip, self.hardware_config),
            get_wiring(simulator.chip, self.hardware_config, name, self._biases),
            cluster=name,
            modules=get_modules(conf.modules or {}),
        )

    def _set_parking_currents(self) -> None:
        """Sets each coupler the twin biases to the parking current of its calibration, as
        a real rack keeps it from the recalibration before; the twin's starts at 0 A"""
        if self._twin is None or self._rack is None or not self._biases:
            return
        calibration = self.backend_config.calibration_config
        if calibration is None:
            return
        couplers = DeviceCalibration.from_config(self.backend_config).couplers or []
        currents = {
            coupler.full_name: coupler.cz_pulse_dc_bias.value
            for coupler in couplers
            if coupler.cz_pulse_dc_bias is not None
            and coupler.cz_pulse_dc_bias.value is not None
        }
        biases = {
            name: bias for name, bias in self._biases.items() if currents.get(name)
        }
        if not biases:
            return
        address = self._twin.rack_addresses[self._rack[0]]
        with SpiRack.connect(address) as rack:
            for module in sorted({bias.module for bias in biases.values()}):
                rack.add_spi_module(module, SpiModuleType.S4G)
            for name, bias in biases.items():
                rack.set_current(bias.module, bias.dac, float(currents[name]))
        logging.info(f"parked the twin's couplers at {currents}")

    def _get_rack(self) -> Optional[Tuple[str, InstrumentConfig]]:
        """Gets the SPI rack of the instruments, by its name, if there is one"""
        racks = [
            (name, conf)
            for name, conf in self.instruments.root.items()
            if conf.instrument_type == SPI_RACK_INSTRUMENT_TYPE
        ]
        return racks[0] if racks else None

    def _get_spi_port(self) -> Optional[str]:
        """Gets the port of the SPI rack that sets the couplers' currents: the twin's
        emulated rack for a simulated chip, else the instruments' real one; none if there
        is none, or it is a dummy"""
        if self._rack is None:
            return None
        name, conf = self._rack
        if self._twin is not None:
            return self._twin.rack_addresses.get(name)
        return None if conf.is_dummy else conf.port

    def _get_addresses(self) -> Dict[str, str]:
        """Gets each cluster's address: the twin's for a simulated chip, else its own"""
        if self._twin is not None:
            return {name: self._twin.cluster_address for name in self._clusters}
        return {
            name: (
                conf.ip_address
                if ":" in str(conf.ip_address)
                else f"{conf.ip_address}:{SCPI_PORT}"
            )
            for name, conf in self._clusters.items()
        }


def _get_hardware_config(file: Path) -> Dict[str, Any]:
    """Reads the clusters' hardware config, its connectivity as the pairs rfqontrol takes
    where it is networkx's node-link data"""
    config = json.loads(Path(file).read_text())
    connectivity = config.get("connectivity") or {}
    graph = connectivity.get("graph")
    if isinstance(graph, dict):
        connectivity["graph"] = [
            [link["source"], link["target"]] for link in graph.get("links", [])
        ]
    return config


def _get_dataset(
    results: Mapping[str, AcquisitionResult], labels: Sequence[str], is_averaged: bool
) -> xarray.Dataset:
    """Gets the dataset of a run's results, a data variable per acquisition channel, its
    IQ point of each shot, or their mean

    Raises:
        RuntimeError: the clusters kept no results of {label}
    """
    variables = {}
    for channel, label in enumerate(labels):
        result = results.get(label)
        if result is None:
            raise RuntimeError(f"the clusters kept no results of {label}")
        values = np.asarray(result.values, dtype=complex)
        dimension = f"acq_index_{channel}"
        if is_averaged:
            variables[channel] = xarray.DataArray(
                values.mean(keepdims=True), dims=(dimension,)
            )
        else:
            variables[channel] = xarray.DataArray(
                values.reshape(-1, 1), dims=("repetition", dimension)
            )
    return xarray.Dataset(variables)
