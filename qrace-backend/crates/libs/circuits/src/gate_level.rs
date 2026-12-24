// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Checks that a device's configs can run gate-level jobs, without its instruments
//!
//! For each device on clusters, it reports as errors what would fail its gate-level jobs or their
//! counts, and as warnings what leaves them a gate fewer, or the device without pulse-level jobs.
//! It compiles one circuit for each port and clock that gate-level jobs play, as a job does, so
//! what the compiler refuses of the hardware config shows; and it checks the frequency each
//! sequencer's NCO would get, which only the instrument refuses.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bcc_config::DeviceSettings;
use bcc_config::device_parameters::{
    BackendConfig, CalibrationValue, CouplerCalibration, DeviceCalibration, QubitCalibration,
};
use bcc_config::hardware::load_hardware_config;
use indexmap::IndexMap;
use rfqontrol::qasm;
use rfqontrol::qblox::{self, HardwareConfig};
use rfqontrol::schedule::{self, ConversionOptions, QuantumDevice};
use serde_json::Value;

use crate::compile::SetupError;
use crate::configuration::get_device_config;
use crate::device::{Device, get_device, get_element_name, parse_qubit_name};

/// the frequencies a Qblox sequencer's NCO may be set to, either way
const NCO_LIMIT_HZ: f64 = 500e6;
/// the qubit fields gate-level jobs compile their X, SX and RX from
const REQUIRED_QUBIT_FIELDS: [&str; 3] = ["frequency", "pi_pulse_amplitude", "pi_pulse_duration"];
/// the readout resonator fields a gate-level measurement is played and acquired with
const REQUIRED_RESONATOR_FIELDS: [&str; 4] = [
    "frequency",
    "pulse_amplitude",
    "pulse_duration",
    "acq_integration_time",
];
const LDA_FIELDS: [&str; 3] = ["coef_0", "coef_1", "intercept"];

/// What the check found of a transmon, a coupler or the device, named as the hardware config
/// names them: an error fails gate-level jobs or their counts, a warning leaves them a gate
/// fewer
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub is_error: bool,
    pub subject: String,
    pub message: String,
}

impl Finding {
    fn error(subject: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            is_error: true,
            subject: subject.into(),
            message: message.into(),
        }
    }

    fn warning(subject: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            is_error: false,
            ..Self::error(subject, message)
        }
    }
}

/// Checks the configs a device's settings name for gate-level jobs
pub fn check_device(settings: &DeviceSettings) -> Result<Vec<Finding>, SetupError> {
    let config = |error: bcc_config::ConfigError| SetupError::Config(error.to_string());
    let backend_config =
        BackendConfig::from_toml(&settings.backend_settings, &settings.calibration_seed)
            .map_err(config)?;
    let hardware = load_hardware_config(&settings.hardware_config_file).map_err(config)?;
    check_configs(&backend_config, &hardware)
}

/// What `bcc check-gate-level` prints of the device of each env file, and whether it found an
/// error
pub fn report(env_file: &Path, findings: &[Finding]) -> (String, bool) {
    let errors = findings.iter().filter(|finding| finding.is_error).count();
    let mut text = format!(
        "{}: {errors} errors, {} warnings\n",
        env_file.display(),
        findings.len() - errors
    );
    for finding in findings {
        let level = if finding.is_error {
            "error  "
        } else {
            "warning"
        };
        text.push_str(&format!(
            "  {level} {}: {}\n",
            finding.subject, finding.message
        ));
    }
    (text, errors > 0)
}

/// The env file's path as Python resolves it
pub fn resolve(env_file: &Path, current_dir: &Path) -> PathBuf {
    let path = current_dir.join(env_file);
    path.canonicalize().unwrap_or(path)
}

/// Checks a device's backend config, with its calibration, and its clusters' hardware config
/// for gate-level jobs
///
/// The compilation of a transmon or coupler whose calibration falls short is not checked, as its
/// errors would only repeat that.
pub fn check_configs(
    config: &BackendConfig,
    hardware_config: &Value,
) -> Result<Vec<Finding>, SetupError> {
    if config.calibration_config.is_none() {
        return Ok(vec![Finding::error(
            "device",
            "has no calibration, which gate-level jobs compile from",
        )]);
    }
    let calibration = DeviceCalibration::from_config(config)
        .map_err(|error| SetupError::Config(error.to_string()))?;
    let mut findings = check_qubits(config, &calibration);
    findings.extend(check_couplers(config, &calibration)?);
    if config.pulse_limits.is_none() {
        findings.push(Finding::warning(
            "device",
            "sets no pulse_limits in its backend config, so it refuses pulse-level jobs",
        ));
    }
    let with_errors: BTreeSet<String> = findings
        .iter()
        .filter(|finding| finding.is_error)
        .map(|finding| finding.subject.clone())
        .collect();
    let compilation = check_compilation(config, hardware_config, &calibration, &with_errors)?;
    findings.extend(compilation);
    Ok(findings)
}

/// The calibration each qubit's gates, readout and counts need, that it lacks
fn check_qubits(config: &BackendConfig, calibration: &DeviceCalibration) -> Vec<Finding> {
    let mut findings = Vec::new();
    for qubit_id in config.device_config.qubit_numbers() {
        let name = get_element_name(qubit_id);
        // the last of an id, where one is calibrated twice
        let qubit = calibration
            .qubits
            .iter()
            .rfind(|qubit| qubit.id == Some(qubit_id));
        let Some(qubit) = qubit else {
            findings.push(Finding::error(name, "has no calibration"));
            continue;
        };
        check_gate_fields(&name, qubit, &mut findings);
        check_resonator_fields(&name, qubit_id, calibration, &mut findings);
        check_lda_fields(&name, qubit_id, calibration, &mut findings);
    }
    findings
}

fn check_gate_fields(name: &str, qubit: &QubitCalibration, findings: &mut Vec<Finding>) {
    let values = [
        &qubit.frequency,
        &qubit.pi_pulse_amplitude,
        &qubit.pi_pulse_duration,
    ];
    for (field, value) in REQUIRED_QUBIT_FIELDS.iter().zip(values) {
        if get_value(value.as_ref()).is_none() {
            findings.push(Finding::error(
                name,
                format!("has no {field}, which its X gates need"),
            ));
        }
    }
}

fn check_resonator_fields(
    name: &str,
    qubit_id: i64,
    calibration: &DeviceCalibration,
    findings: &mut Vec<Finding>,
) {
    let resonator = calibration
        .resonators
        .iter()
        .flatten()
        .rfind(|resonator| resonator.id == Some(qubit_id));
    let Some(resonator) = resonator else {
        findings.push(Finding::error(name, "has no readout resonator calibration"));
        return;
    };
    let values = [
        &resonator.frequency,
        &resonator.pulse_amplitude,
        &resonator.pulse_duration,
        &resonator.acq_integration_time,
    ];
    for (field, value) in REQUIRED_RESONATOR_FIELDS.iter().zip(values) {
        if get_value(value.as_ref()).is_none() {
            findings.push(Finding::error(
                name,
                format!("has no resonator {field}, which its readout needs"),
            ));
        }
    }
}

/// The discriminator that turns the qubit's readouts into counts
fn check_lda_fields(
    name: &str,
    qubit_id: i64,
    calibration: &DeviceCalibration,
    findings: &mut Vec<Finding>,
) {
    let lda_key = format!("q{qubit_id}");
    let fields = match &calibration.discriminators {
        Some(discriminators) => discriminators.get("lda").and_then(|lda| lda.get(&lda_key)),
        None => None,
    };
    let mut missing = Vec::new();
    for field in LDA_FIELDS {
        let is_there = matches!(fields, Some(fields) if fields.get(field).is_some());
        if !is_there {
            missing.push(field);
        }
    }
    if !missing.is_empty() {
        findings.push(Finding::error(
            name,
            format!(
                "has no {} in discriminators.lda.{lda_key}, so its counts (meas_level 2) \
                 cannot be discriminated",
                missing.join(", ")
            ),
        ));
    }
}

/// The coupled pairs that get no CZ, and the couplers whose CZ cannot be played or plays no
/// pulse
fn check_couplers(
    config: &BackendConfig,
    calibration: &DeviceCalibration,
) -> Result<Vec<Finding>, SetupError> {
    let mut couplers: IndexMap<BTreeSet<i64>, &CouplerCalibration> = IndexMap::new();
    for coupler in calibration.couplers.iter().flatten() {
        couplers.insert(qubit_pair(coupler.full_name.as_deref())?, coupler);
    }
    let mut findings = Vec::new();
    for (first, second) in config.device_config.coupling_dict.values() {
        let pair = qubit_pair(Some(&format!("{first}_{second}")))?;
        let name: Vec<String> = pair.iter().map(|&id| get_element_name(id)).collect();
        let name = name.join("_");
        let Some(coupler) = couplers.get(&pair) else {
            findings.push(Finding::warning(
                name,
                "has no calibration, so its qubits get no cz",
            ));
            continue;
        };
        let duration = get_value(coupler.cz_pulse_duration_rise.as_ref()).unwrap_or(0.0)
            + get_value(coupler.cz_pulse_duration_constant.as_ref()).unwrap_or(0.0);
        if get_value(coupler.frequency.as_ref()).is_none() {
            findings.push(Finding::error(
                name,
                "has no frequency, which its CZ is played at",
            ));
        } else if duration <= 0.0
            || matches!(
                get_value(coupler.cz_pulse_amplitude.as_ref()),
                None | Some(0.0)
            )
        {
            findings.push(Finding::error(
                name,
                "is calibrated with no CZ pulse, so the cz the SDK offers on its qubits only \
                 shifts their phases",
            ));
        }
    }
    Ok(findings)
}

/// What the compiler refuses of each port and clock gate-level jobs play, and the NCO
/// frequencies beyond what a sequencer takes, but of the subjects with errors already
fn check_compilation(
    config: &BackendConfig,
    hardware_config: &Value,
    calibration: &DeviceCalibration,
    with_errors: &BTreeSet<String>,
) -> Result<Vec<Finding>, SetupError> {
    let qubit_ids = config.device_config.qubit_numbers();
    let names: Vec<String> = qubit_ids.iter().map(|&id| get_element_name(id)).collect();
    let lo_frequencies = lo_frequencies(hardware_config);
    let compiler = GateCompiler::new(config, hardware_config)?;
    let mut findings = Vec::new();
    for (index, (&qubit_id, name)) in qubit_ids.iter().zip(&names).enumerate() {
        if with_errors.contains(name) {
            continue;
        }
        let drive = calibration
            .qubits
            .iter()
            .find(|qubit| qubit.id == Some(qubit_id));
        findings.extend(check_port_clock(
            &compiler,
            &format!("x ${index};"),
            &format!("{name}:mw-{name}.01"),
            drive.and_then(|qubit| get_value(qubit.frequency.as_ref())),
            &lo_frequencies,
        ));
        let readout = calibration
            .resonators
            .iter()
            .flatten()
            .find(|resonator| resonator.id == Some(qubit_id));
        findings.extend(check_port_clock(
            &compiler,
            &format!("c[0] = measure ${index};"),
            &format!("{name}:res-{name}.ro"),
            readout.and_then(|resonator| get_value(resonator.frequency.as_ref())),
            &lo_frequencies,
        ));
    }
    for coupler in compiler.device.couplers.values() {
        let (parent, child) = coupler.name.split_once('_').unwrap_or_default();
        if [coupler.name.as_str(), parent, child]
            .iter()
            .any(|subject| with_errors.contains(*subject))
        {
            continue;
        }
        let statement = cz_statement(&names, parent, child)?;
        findings.extend(check_port_clock(
            &compiler,
            &statement,
            &format!("{0}:fl-{0}.cz", coupler.name),
            Some(coupler.frequency),
            &lo_frequencies,
        ));
    }
    Ok(findings)
}

/// A cz of the two elements, by their places among the device's
fn cz_statement(names: &[String], parent: &str, child: &str) -> Result<String, SetupError> {
    let index = |element: &str| {
        names
            .iter()
            .position(|name| name == element)
            .ok_or_else(|| SetupError::Config(format!("'{element}' is not in list")))
    };
    Ok(format!("cz ${}, ${};", index(parent)?, index(child)?))
}

/// Compiles gates for the device as the executor does
struct GateCompiler {
    dt: f64,
    device: Device,
    // `Arc`: as `get_device_config`'s callers share it
    device_config: Arc<QuantumDevice>,
    hardware: HardwareConfig,
}

impl GateCompiler {
    fn new(config: &BackendConfig, hardware_config: &Value) -> Result<Self, SetupError> {
        let text = bcc_config::pyjson::to_dumps(hardware_config)
            .map_err(|error| SetupError::Config(error.to_string()))?;
        Ok(Self {
            dt: config.general_config.dt,
            device: get_device(config)?,
            device_config: Arc::new(get_device_config(config, Some(hardware_config))?),
            hardware: HardwareConfig::from_json(&text)?,
        })
    }

    /// Compiles a circuit of the statement, its qubit $i being the device's i-th qubit
    fn compile(&self, statement: &str) -> Result<(), rfqontrol::Error> {
        let program = format!("OPENQASM 3.0;\ninclude \"stdgates.inc\";\nbit[1] c;\n{statement}\n");
        let mut options = ConversionOptions::default();
        options.time_step = Some(self.dt);
        options.device = Some(QuantumDevice::clone(&self.device_config));
        let converted = schedule::convert_to_schedule_with(&qasm::parse(&program)?, &options)?;
        let timed = schedule::compile_to_device(&converted, &self.device_config)?;
        qblox::compile(&timed, &self.hardware)?;
        Ok(())
    }
}

/// What is refused of a circuit of the statement, which plays the port and clock at the
/// frequency: an NCO frequency beyond a sequencer's, naming the LO where the hardware config sets
/// the port and clock one, or else what the compiler refuses
fn check_port_clock(
    compiler: &GateCompiler,
    statement: &str,
    port_clock: &str,
    frequency: Option<f64>,
    lo_frequencies: &IndexMap<String, f64>,
) -> Option<Finding> {
    let subject = port_clock.split(':').next().unwrap_or(port_clock);
    if let (Some(&lo), Some(frequency)) = (lo_frequencies.get(port_clock), frequency) {
        let nco = frequency - lo;
        if nco.abs() > NCO_LIMIT_HZ {
            return Some(Finding::error(
                subject,
                format!(
                    "the LO of {port_clock} is {:.1} MHz, so its NCO would be {:.1} MHz, \
                     beyond ±{:.0} MHz; set the LO within {:.0} MHz of its {:.1} MHz",
                    lo / 1e6,
                    nco / 1e6,
                    NCO_LIMIT_HZ / 1e6,
                    NCO_LIMIT_HZ / 1e6,
                    frequency / 1e6,
                ),
            ));
        }
    }
    match compiler.compile(statement) {
        Ok(()) => None,
        Err(error) => Some(Finding::error(
            subject,
            format!("does not compile on {port_clock}: {error}"),
        )),
    }
}

/// The LO frequency the hardware config sets for each port and clock that has one
fn lo_frequencies(hardware_config: &Value) -> IndexMap<String, f64> {
    let mut frequencies = IndexMap::new();
    let entries = hardware_config
        .pointer("/hardware_options/modulation_frequencies")
        .and_then(Value::as_object);
    for (port_clock, entry) in entries.into_iter().flatten() {
        if let Some(lo) = entry.get("lo_freq").and_then(Value::as_f64) {
            frequencies.insert(port_clock.clone(), lo);
        }
    }
    frequencies
}

/// The numbers of the two qubits a coupler's name joins, e.g. {6, 7} for q06_q07
fn qubit_pair(name: Option<&str>) -> Result<BTreeSet<i64>, SetupError> {
    let mut pair = BTreeSet::new();
    let name = name.unwrap_or_default();
    if name.is_empty() {
        return Ok(pair);
    }
    for qubit in name.split('_') {
        let Some(id) = parse_qubit_name(qubit) else {
            return Err(SetupError::Config(format!(
                "invalid literal for int() with base 10: '{}'",
                qubit.trim_start_matches('q')
            )));
        };
        pair.insert(id);
    }
    Ok(pair)
}

/// The calibration value's number, or none if it has none
fn get_value(value: Option<&CalibrationValue<f64>>) -> Option<f64> {
    match value {
        Some(value) if !value.value.is_nan() => Some(value.value),
        _ => None,
    }
}
