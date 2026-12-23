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

//! The settings of each device, from its env file and the env variables
//!
//! Every key is `BCC_<NAME>`, for the setting `<name>`. In the environment,
//! `BCC_<PREFIX>_<NAME>`, `<PREFIX>` being default_prefix in upper case with `_` for any
//! character but letters and digits, sets this device's `<name>`, over `BCC_<NAME>`, which
//! sets every device's, over the env file's `BCC_<NAME>`. A bare `<NAME>` is not read, and in
//! the env file is an error. An empty value counts as unset.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Component, Path, PathBuf};

use chrono::{DateTime, FixedOffset, Utc};
use serde::Serialize;

use crate::{ConfigError, ErrorDetail, Loc, ValidationError, dotenv, lax};

/// The env variables a process reads its settings from
pub type Environment = BTreeMap<String, String>;

const SQLITE_URL_PREFIX: &str = "sqlite:///";
const TITLE: &str = "DeviceSettings";
/// the settings renamed with the quantify executor's removal, by their old keys
const RENAMED_KEYS: [(&str, &str); 2] = [
    ("BCC_QUANTIFY_CONFIG_FILE", "BCC_HARDWARE_CONFIG_FILE"),
    ("BCC_QUANTIFY_METADATA_FILE", "BCC_INSTRUMENTS_FILE"),
];

/// Where settings are read from
#[derive(Debug, Clone)]
pub struct SettingsContext {
    pub environment: Environment,
    /// the folder relative paths are read from
    pub current_dir: PathBuf,
    /// the folder the default files are in, which the settings name where none is given:
    /// that of the executable, or, of one `cargo` built, the checkout it was built in
    pub app_root: PathBuf,
}

impl SettingsContext {
    /// The context of this process: its env variables and folder, and the root of the
    /// default files
    pub fn from_process() -> std::io::Result<Self> {
        let current_dir = std::env::current_dir()?;
        let app_root = get_app_root(&std::env::current_exe()?.canonicalize()?)
            .unwrap_or_else(|| current_dir.clone());
        // a variable that is not Unicode is left out
        let mut environment = Environment::new();
        for (key, value) in std::env::vars_os() {
            if let (Ok(key), Ok(value)) = (key.into_string(), value.into_string()) {
                environment.insert(key, value);
            }
        }
        Ok(Self {
            environment,
            current_dir,
            app_root,
        })
    }
}

/// The folder of the default files of an executable: its own, or, of one in a `target`
/// folder of cargo's, the folder holding `target`, where a checkout's files are
fn get_app_root(executable: &Path) -> Option<PathBuf> {
    let folder = executable.parent()?;
    for ancestor in folder.ancestors() {
        if is_target_folder(ancestor)
            && let Some(checkout) = ancestor.parent()
        {
            return Some(checkout.to_path_buf());
        }
    }
    Some(folder.to_path_buf())
}

/// Whether the folder is one that cargo builds into
fn is_target_folder(folder: &Path) -> bool {
    let is_named_target = matches!(folder.file_name(), Some(name) if name == "target");
    is_named_target && folder.join("CACHEDIR.TAG").is_file()
}

/// A value kept out of debug output
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Secret(String);

impl Secret {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// What recalibrates a device
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Calibrator {
    #[serde(rename = "rfqontrol-tuner")]
    RfqontrolTuner,
    #[serde(rename = "none")]
    None,
}

/// The settings of one device
#[derive(Debug, Clone, Serialize)]
pub struct DeviceSettings {
    pub default_prefix: String,
    pub app_settings: String,
    pub storage_root: PathBuf,
    pub storage_prefix_dirname: Option<String>,
    pub logfile_download_pool_dirname: String,
    pub job_upload_pool_dirname: String,
    pub job_pre_proc_pool_dirname: String,
    /// set by `BCC_JOB_SUPERVISOR_LOG`
    pub job_supervisor_log_name: String,
    pub job_supervisor_log_max_bytes: i64,
    pub job_supervisor_log_backup_count: i64,
    pub executor_data_dirname: String,
    pub backend_settings: PathBuf,
    pub calibration_seed: PathBuf,
    pub calibrator: Calibrator,
    pub calibration_node_config_file: PathBuf,
    pub calibration_device_config_file: PathBuf,
    pub calibration_spi_config_file: PathBuf,
    pub mss_machine_root_url: String,
    pub mss_device_events_endpoint: String,
    pub mss_connection_timeout: f64,
    pub mss_connection_max_attempts: i64,
    pub mss_response_timeout: f64,
    pub mss_max_reconnection_delay: f64,
    pub machine_root_url: String,
    pub port: i64,
    pub mss_public_key_path: PathBuf,
    pub mss_nonce_ttl: f64,
    pub jobs_store_ttl: f64,
    pub private_key_file: PathBuf,
    pub private_key_password: Option<Secret>,
    pub hardware_config_file: PathBuf,
    pub instruments_file: PathBuf,
    pub max_time_slot_length: f64,
    pub min_time_slot_length: f64,
    pub max_slots_per_day: i64,
    pub max_idle_time: i64,
    pub max_execution_time: i64,
    pub max_preprocessing_time: i64,
    pub max_postprocessing_time: i64,
    pub max_recalibration_queue_time: i64,
    pub max_execution_queue_time: i64,
    pub max_worker_start_time: i64,
    pub max_worker_wait_time: f64,
    pub default_recalibration_interval: f64,
    pub recalibrations_ttl: f64,
    pub should_recalibrate_at_start: bool,
    pub booking_db_url: String,
    pub jwt_secret: Secret,
    pub jwt_ttl: f64,
    pub cors_origins: Vec<String>,
    pub log_level: String,
    /// stands in for the time now of bookings; none in production
    pub current_date: Option<DateTime<FixedOffset>>,
}

impl DeviceSettings {
    /// The time now in UTC, or `BCC_CURRENT_DATE` where set
    pub fn utc_now(&self) -> DateTime<Utc> {
        match self.current_date {
            Some(date) => date.with_timezone(&Utc),
            None => Utc::now(),
        }
    }

    /// The folder the quantum executor keeps its experiments' data in
    pub fn executor_data_dir(&self) -> PathBuf {
        self.device_root().join(&self.executor_data_dirname)
    }

    /// The folder the preprocessed jobs wait in to be executed
    pub fn preprocessed_job_pool(&self) -> PathBuf {
        self.device_root().join(&self.job_pre_proc_pool_dirname)
    }

    /// The lock that starting a device, which migrates its database, holds
    pub fn start_up_lock_file(&self) -> PathBuf {
        self.storage_root.join(".start-up.lock")
    }

    /// The folder whose files name the ports the device's waiting workers listen on
    pub fn wakeups_dir(&self) -> PathBuf {
        self.device_root().join("wakeups")
    }

    /// The folder the uploaded job files are kept in until preprocessed
    pub fn job_upload_pool(&self) -> PathBuf {
        self.prefix_root().join(&self.job_upload_pool_dirname)
    }

    /// The folder the jobs' results files are kept in, for their users to download
    pub fn log_file_pool(&self) -> PathBuf {
        self.prefix_root().join(&self.logfile_download_pool_dirname)
    }

    /// The file the jobs' failures are logged to
    pub fn job_supervisor_log(&self) -> PathBuf {
        self.prefix_root().join(&self.job_supervisor_log_name)
    }

    /// The folder this device shares with those of the same storage prefix
    pub fn prefix_root(&self) -> PathBuf {
        let prefix = self
            .storage_prefix_dirname
            .as_deref()
            .filter(|prefix| !prefix.is_empty())
            .unwrap_or(&self.default_prefix);
        self.storage_root.join(prefix)
    }

    fn device_root(&self) -> PathBuf {
        self.storage_root.join(&self.default_prefix)
    }
}

/// The devices a process serves, the first being the default one
#[derive(Debug, Clone)]
pub struct Devices(Vec<DeviceSettings>);

impl Devices {
    /// Reads the devices of the env files, or of `.env` where none is given; a later file of
    /// a device named before replaces it
    pub fn load(env_files: &[PathBuf], context: &SettingsContext) -> Result<Self, ConfigError> {
        let mut devices: Vec<DeviceSettings> = Vec::new();
        let none = [PathBuf::from(".env")];
        let env_files = if env_files.is_empty() {
            &none[..]
        } else {
            env_files
        };
        for env_file in env_files {
            let env_file = resolve(&context.current_dir.join(env_file));
            let device = read_device_settings(&env_file, context)?;
            match devices
                .iter_mut()
                .find(|other| other.default_prefix == device.default_prefix)
            {
                Some(other) => *other = device,
                None => devices.push(device),
            }
        }
        Ok(Self(devices))
    }

    /// Reads the devices of the env files `BCC_ENV_FILE` names, separated as in `PATH`, or
    /// of `.env`
    pub fn load_from_environment(context: &SettingsContext) -> Result<Self, ConfigError> {
        let listed = match context.environment.get("BCC_ENV_FILE") {
            Some(listed) => listed,
            None => ".env",
        };
        let env_files: Vec<PathBuf> = listed.split(':').map(PathBuf::from).collect();
        Self::load(&env_files, context)
    }

    /// The names of the devices, i.e. their default_prefix, the default one first
    pub fn names(&self) -> Vec<&str> {
        self.0
            .iter()
            .map(|device| device.default_prefix.as_str())
            .collect()
    }

    /// The settings of the named device, or else of the default one
    pub fn get(&self, name: Option<&str>) -> Option<&DeviceSettings> {
        match name {
            Some(name) if !name.is_empty() => {
                self.0.iter().find(|device| device.default_prefix == name)
            }
            _ => self.0.first(),
        }
    }

    /// The settings of the default device
    pub fn default_device(&self) -> &DeviceSettings {
        &self.0[0]
    }

    // `impl Iterator`: some iterator over the devices, whose own type callers need not know
    pub fn iter(&self) -> impl Iterator<Item = &DeviceSettings> {
        self.0.iter()
    }
}

/// Reads a device's settings: its own `BCC_<PREFIX>_<NAME>` env variables over `BCC_<NAME>`,
/// over the env file's `BCC_<NAME>`
///
/// Refuses a file with a key without the `BCC_` prefix, which would be ignored, and the keys
/// of settings that were renamed or removed.
pub fn read_device_settings(
    env_file: &Path,
    context: &SettingsContext,
) -> Result<DeviceSettings, ConfigError> {
    let file_values = read_env_file(env_file, &context.environment)?;
    check_keys_are_prefixed(env_file, &file_values)?;
    let default_prefix = find_default_prefix(&file_values, &context.environment);
    let device_env_prefix = default_prefix.map(get_device_env_prefix);
    check_no_removed_keys(
        env_file,
        &file_values,
        &context.environment,
        device_env_prefix.as_deref(),
    )?;
    let source = Source {
        device_env_prefix,
        environment: &context.environment,
        shared: by_lowercase_name(
            context
                .environment
                .iter()
                .map(|(key, value)| (key, Some(value))),
        ),
        file: by_lowercase_name(file_values.iter().map(|(key, value)| (key, value.as_ref()))),
        errors: Vec::new(),
    };
    source.read(context)
}

/// The device's `default_prefix`, which names it: the environment's, or else the env file's
fn find_default_prefix<'v>(
    file_values: &'v [(String, Option<String>)],
    environment: &'v Environment,
) -> Option<&'v str> {
    // `'v`: the name found is borrowed from one of the two, not copied
    if let Some(prefix) = non_empty(environment.get("BCC_DEFAULT_PREFIX")) {
        return Some(prefix);
    }
    let (_, value) = file_values
        .iter()
        .find(|(key, _)| key == "BCC_DEFAULT_PREFIX")?;
    non_empty(value.as_ref())
}

/// The values that are not empty, by their keys in lower case
// generic over the iterator, as the environment and the env file keep their values differently
fn by_lowercase_name<'v>(
    values: impl Iterator<Item = (&'v String, Option<&'v String>)>,
) -> BTreeMap<String, String> {
    let mut by_name = BTreeMap::new();
    for (key, value) in values {
        if let Some(value) = non_empty(value) {
            by_name.insert(key.to_lowercase(), value.to_owned());
        }
    }
    by_name
}

fn read_env_file(
    env_file: &Path,
    environment: &Environment,
) -> Result<Vec<(String, Option<String>)>, ConfigError> {
    if !env_file.is_file() {
        return Ok(Vec::new());
    }
    let text =
        std::fs::read_to_string(env_file).map_err(|error| ConfigError::io(env_file, error))?;
    Ok(dotenv::parse(&text, environment))
}

fn non_empty(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|value| !value.is_empty())
}

fn check_keys_are_prefixed(
    env_file: &Path,
    file_values: &[(String, Option<String>)],
) -> Result<(), ConfigError> {
    let mut bare: Vec<&str> = file_values
        .iter()
        .map(|(key, _)| key.as_str())
        .filter(|key| !key.starts_with("BCC_"))
        .collect();
    if bare.is_empty() {
        return Ok(());
    }
    bare.sort_unstable();
    Err(ConfigError::Refused(format!(
        "{}: {} must be written BCC_<NAME>, as only BCC_ prefixed keys are read",
        env_file.display(),
        bare.join(", ")
    )))
}

fn check_no_removed_keys(
    env_file: &Path,
    file_values: &[(String, Option<String>)],
    environment: &Environment,
    device_env_prefix: Option<&str>,
) -> Result<(), ConfigError> {
    let values = set_keys(file_values, environment, device_env_prefix);
    let mut problems = Vec::new();
    for (key, replacement) in RENAMED_KEYS {
        if values.contains_key(key) {
            problems.push(format!("{key} is now {replacement}"));
        }
    }
    if let Some(executor) = values.get("BCC_EXECUTOR_TYPE")
        && *executor != "rfqontrol"
    {
        problems.push(format!(
            "BCC_EXECUTOR_TYPE={executor} is gone: rfqontrol is the one executor"
        ));
    }
    if problems.is_empty() {
        return Ok(());
    }
    Err(ConfigError::Refused(format!(
        "{} or the environment: {}",
        env_file.display(),
        problems.join("; ")
    )))
}

/// Every setting that is set, by its `BCC_<NAME>` key, from the env file and the environment
fn set_keys<'v>(
    file_values: &'v [(String, Option<String>)],
    environment: &'v Environment,
    device_env_prefix: Option<&str>,
) -> BTreeMap<String, &'v str> {
    // `'v`: the values are borrowed from the file's and the environment's, not copied
    let mut values = BTreeMap::new();
    for (key, value) in file_values {
        if let Some(value) = non_empty(value.as_ref()) {
            values.insert(key.clone(), value);
        }
    }
    for (key, value) in environment {
        if !value.is_empty() {
            values.insert(key.clone(), value.as_str());
        }
    }
    // the device's own variables last, as they override the others
    if let Some(prefix) = device_env_prefix {
        for (key, value) in environment {
            if let Some(name) = key.strip_prefix(prefix)
                && !value.is_empty()
            {
                values.insert(format!("BCC_{name}"), value.as_str());
            }
        }
    }
    values
}

/// `BCC_<PREFIX>_`, `<PREFIX>` being the default prefix in upper case with `_` for any
/// character but letters and digits
fn get_device_env_prefix(default_prefix: &str) -> String {
    let prefix: String = default_prefix
        .to_uppercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("BCC_{prefix}_")
}

type Parsed<T> = Result<T, (&'static str, String)>;

/// The values a device's settings are read from, by precedence
// `'a`: it borrows the process's environment rather than copying it for each device
struct Source<'a> {
    device_env_prefix: Option<String>,
    environment: &'a Environment,
    /// the env variables, by their lower-cased names
    shared: BTreeMap<String, String>,
    /// the env file's values, by their lower-cased keys
    file: BTreeMap<String, String>,
    errors: Vec<ErrorDetail>,
}

impl Source<'_> {
    fn raw(&self, name: &str) -> Option<String> {
        let key = format!("bcc_{}", name.to_lowercase());
        if let Some(value) = self.device_value(name) {
            return Some(value);
        }
        self.shared
            .get(&key)
            .or_else(|| self.file.get(&key))
            .cloned()
    }

    /// The device's own env variable of the name
    fn device_value(&self, name: &str) -> Option<String> {
        let prefix = self.device_env_prefix.as_ref()?;
        let value = self.environment.get(&format!("{prefix}{name}"));
        non_empty(value).map(str::to_owned)
    }

    fn fail(&mut self, field: &str, kind: &'static str, msg: String, input: Option<&str>) {
        self.errors.push(ErrorDetail {
            kind,
            loc: vec![Loc::from(field)],
            msg,
            input: input.map(|input| input.into()),
        });
    }

    /// The setting read with `parse`, noting what it refuses; none if unset or refused
    // `T` is whatever the setting is read as, and `FnOnce` a parser that is called once
    fn parsed<T>(
        &mut self,
        field: &str,
        name: &str,
        parse: impl FnOnce(&str) -> Parsed<T>,
    ) -> Option<T> {
        let raw = self.raw(name)?;
        match parse(&raw) {
            Ok(value) => Some(value),
            Err((kind, msg)) => {
                self.fail(field, kind, msg, Some(&raw));
                None
            }
        }
    }

    fn string(&mut self, field: &str, default: &str) -> String {
        self.raw(&field.to_uppercase())
            .unwrap_or_else(|| default.to_owned())
    }

    fn required(&mut self, field: &str) -> String {
        self.raw(&field.to_uppercase()).unwrap_or_else(|| {
            self.fail(field, "missing", "Field required".to_owned(), None);
            String::new()
        })
    }

    fn float(&mut self, field: &str, default: f64) -> f64 {
        self.parsed(field, &field.to_uppercase(), |raw| {
            lax::parse_float(raw).ok_or_else(|| {
                (
                    "float_parsing",
                    "Input should be a valid number, unable to parse string as a number".to_owned(),
                )
            })
        })
        .unwrap_or(default)
    }

    /// A limit, a negative one of which is none at all
    fn limit(&mut self, field: &str, default: f64) -> f64 {
        let value = self.float(field, default);
        if value > 0.0 { value } else { 0.0 }
    }

    fn int(&mut self, field: &str, default: i64) -> i64 {
        self.parsed(field, &field.to_uppercase(), |raw| {
            lax::parse_int(raw).ok_or_else(|| {
                (
                    "int_parsing",
                    "Input should be a valid integer, unable to parse string as an integer"
                        .to_owned(),
                )
            })
        })
        .unwrap_or(default)
    }

    fn int_limit(&mut self, field: &str, default: i64) -> i64 {
        self.int(field, default).max(0)
    }

    /// An int that may not be negative
    fn count(&mut self, field: &str, default: i64) -> i64 {
        let value = self.int(field, default);
        if value < 0 {
            let raw = self.raw(&field.to_uppercase());
            self.fail(
                field,
                "greater_than_equal",
                "Input should be greater than or equal to 0".to_owned(),
                raw.as_deref(),
            );
        }
        value
    }

    fn bool(&mut self, field: &str, default: bool) -> bool {
        self.parsed(field, &field.to_uppercase(), |raw| {
            lax::parse_bool(raw).ok_or_else(|| {
                (
                    "bool_parsing",
                    "Input should be a valid boolean, unable to interpret input".to_owned(),
                )
            })
        })
        .unwrap_or(default)
    }

    fn path(&mut self, field: &str, default: PathBuf, context: &SettingsContext) -> PathBuf {
        let path = match self.raw(&field.to_uppercase()) {
            Some(given) => PathBuf::from(given),
            None => default,
        };
        absolute(&context.current_dir, &path)
    }

    /// The path of a file that must exist
    fn key_file(
        &mut self,
        field: &str,
        default: PathBuf,
        context: &SettingsContext,
        message: impl FnOnce(&Path) -> String,
    ) -> PathBuf {
        let given = self.raw(&field.to_uppercase());
        let path = match &given {
            Some(given) => PathBuf::from(given),
            None => default,
        };
        let path = resolve(&context.current_dir.join(path));
        if !path.exists() {
            let msg = format!("Value error, {}", message(&path));
            self.fail(field, "value_error", msg, given.as_deref());
        }
        path
    }

    fn calibrator(&mut self) -> Calibrator {
        self.parsed("calibrator", "CALIBRATOR", |raw| match raw {
            "rfqontrol-tuner" => Ok(Calibrator::RfqontrolTuner),
            "none" => Ok(Calibrator::None),
            _ => Err((
                "literal_error",
                "Input should be 'rfqontrol-tuner' or 'none'".to_owned(),
            )),
        })
        .unwrap_or(Calibrator::RfqontrolTuner)
    }

    fn worker_wait_time(&mut self) -> f64 {
        let seconds = self.float("max_worker_wait_time", 5.0);
        if seconds.is_nan() || seconds <= 0.0 {
            let raw = self.raw("MAX_WORKER_WAIT_TIME");
            self.fail(
                "max_worker_wait_time",
                "greater_than",
                "Input should be greater than 0".to_owned(),
                raw.as_deref(),
            );
        }
        seconds
    }

    /// The origins listed, separated by commas
    fn cors_origins(&mut self) -> Vec<String> {
        let mut cors_origins = Vec::new();
        for origin in self.raw("CORS_ORIGINS").unwrap_or_default().split(',') {
            let origin = origin.trim();
            if !origin.is_empty() {
                cors_origins.push(origin.to_owned());
            }
        }
        cors_origins
    }

    fn current_date(&mut self) -> Option<DateTime<FixedOffset>> {
        self.parsed("current_date", "CURRENT_DATE", |raw| {
            lax::parse_datetime(raw).map_err(|reason| {
                (
                    "datetime_from_date_parsing",
                    format!("Input should be a valid datetime or date, {reason}"),
                )
            })
        })
    }

    /// Reads every setting, then gives all that are refused together
    // one line a setting, in the order that their errors are listed in
    fn read(mut self, context: &SettingsContext) -> Result<DeviceSettings, ConfigError> {
        let root = context.app_root.clone();
        let default_prefix = self.required("default_prefix");
        let app_settings = self.string("app_settings", "production");
        let storage_root = self.path("storage_root", "/tmp".into(), context);
        let storage_prefix_dirname = self.raw("STORAGE_PREFIX_DIRNAME");
        let logfile_download_pool_dirname =
            self.string("logfile_download_pool_dirname", "logfile_download_pool");
        let job_upload_pool_dirname = self.string("job_upload_pool_dirname", "job_upload_pool");
        let job_pre_proc_pool_dirname =
            self.string("job_pre_proc_pool_dirname", "job_preproc_pool");
        let job_supervisor_log_name = self
            .raw("JOB_SUPERVISOR_LOG")
            .unwrap_or_else(|| "job_supervisor.log".to_owned());
        let job_supervisor_log_max_bytes =
            self.count("job_supervisor_log_max_bytes", 10 * 1024 * 1024);
        let job_supervisor_log_backup_count = self.count("job_supervisor_log_backup_count", 5);
        let executor_data_dirname = self.string("executor_data_dirname", "executor_data");
        let backend_settings = self.path(
            "backend_settings",
            root.join("backend_config.toml"),
            context,
        );
        let calibration_seed = self.path(
            "calibration_seed",
            root.join("calibration.seed.toml"),
            context,
        );
        let calibrator = self.calibrator();
        let calibration_node_config_file = self.path(
            "calibration_node_config_file",
            root.join("node_config.calib.toml"),
            context,
        );
        let calibration_device_config_file = self.path(
            "calibration_device_config_file",
            root.join("device_config.calib.toml"),
            context,
        );
        let calibration_spi_config_file = self.path(
            "calibration_spi_config_file",
            root.join("spi_config.calib.toml"),
            context,
        );
        let mss_machine_root_url = self.string("mss_machine_root_url", "http://localhost:8002");
        let mss_device_events_endpoint = self.raw("MSS_DEVICE_EVENTS_ENDPOINT");
        let mss_connection_timeout = self.float("mss_connection_timeout", 5.0);
        let mss_connection_max_attempts = self.int("mss_connection_max_attempts", 5);
        let mss_response_timeout = self.float("mss_response_timeout", 120.0);
        let mss_max_reconnection_delay = self.float("mss_max_reconnection_delay", 60.0);
        let machine_root_url = self.string("machine_root_url", "http://localhost:8000");
        let port = self.int("port", 8000);
        let mss_public_key_path = self.key_file(
            "mss_public_key_path",
            root.join("public-mss-key.pem"),
            context,
            |path| format!("{} does not exist", path.display()),
        );
        let mss_nonce_ttl = self.float("mss_nonce_ttl", 300.0);
        let jobs_store_ttl = self.float("jobs_store_ttl", 1_209_600.0);
        let private_key_file = self.key_file(
            "private_key_file",
            root.join("private-bcc-key.pem"),
            context,
            |path| format!("private key file '{}' does not exist", path.display()),
        );
        let private_key_password = self.raw("PRIVATE_KEY_PASSWORD").map(Secret);
        let hardware_config_file = self.path(
            "hardware_config_file",
            root.join("hardware-config.json"),
            context,
        );
        let instruments_file = self.path("instruments_file", root.join("instruments.yml"), context);
        let max_time_slot_length = self.limit("max_time_slot_length", 21_600.0);
        let min_time_slot_length = self.limit("min_time_slot_length", 120.0);
        let max_slots_per_day = self.int_limit("max_slots_per_day", 1);
        let max_idle_time = self.int_limit("max_idle_time", 900);
        let max_execution_time = self.int_limit("max_execution_time", 600);
        let max_preprocessing_time = self.int_limit("max_preprocessing_time", 300);
        let max_postprocessing_time = self.int_limit("max_postprocessing_time", 180);
        let max_recalibration_queue_time = self.int_limit("max_recalibration_queue_time", 5400);
        let max_execution_queue_time = self.int_limit("max_execution_queue_time", 86_400);
        let max_worker_start_time = self.int_limit("max_worker_start_time", 600);
        let max_worker_wait_time = self.worker_wait_time();
        let default_recalibration_interval = self.float("default_recalibration_interval", 86_400.0);
        let recalibrations_ttl = self.float("recalibrations_ttl", 1_209_600.0);
        let should_recalibrate_at_start = self.bool("should_recalibrate_at_start", false);
        let booking_db_url = make_sqlite_path_absolute(
            self.string("booking_db_url", "sqlite:///booking_db.db"),
            &context.current_dir,
        );
        let jwt_secret = Secret(self.required("jwt_secret"));
        let jwt_ttl = self.limit("jwt_ttl", 900.0);
        let cors_origins = self.cors_origins();
        let log_level = self.string("log_level", "ERROR").trim().to_uppercase();
        let current_date = self.current_date();

        if !self.errors.is_empty() {
            return Err(ValidationError {
                title: TITLE.to_owned(),
                errors: self.errors,
            }
            .into());
        }
        let mss_device_events_endpoint = match mss_device_events_endpoint {
            Some(endpoint) => endpoint,
            None => get_mss_device_events_endpoint(&mss_machine_root_url, &default_prefix)
                .map_err(|message| ValidationError::value(TITLE, message))?,
        };
        Ok(DeviceSettings {
            current_date: current_date.filter(|_| app_settings != "production"),
            default_prefix,
            app_settings,
            storage_root,
            storage_prefix_dirname,
            logfile_download_pool_dirname,
            job_upload_pool_dirname,
            job_pre_proc_pool_dirname,
            job_supervisor_log_name,
            job_supervisor_log_max_bytes,
            job_supervisor_log_backup_count,
            executor_data_dirname,
            backend_settings,
            calibration_seed,
            calibrator,
            calibration_node_config_file,
            calibration_device_config_file,
            calibration_spi_config_file,
            mss_machine_root_url,
            mss_device_events_endpoint,
            mss_connection_timeout,
            mss_connection_max_attempts,
            mss_response_timeout,
            mss_max_reconnection_delay,
            machine_root_url,
            port,
            mss_public_key_path,
            mss_nonce_ttl,
            jobs_store_ttl,
            private_key_file,
            private_key_password,
            hardware_config_file,
            instruments_file,
            max_time_slot_length,
            min_time_slot_length,
            max_slots_per_day,
            max_idle_time,
            max_execution_time,
            max_preprocessing_time,
            max_postprocessing_time,
            max_recalibration_queue_time,
            max_execution_queue_time,
            max_worker_start_time,
            max_worker_wait_time,
            default_recalibration_interval,
            recalibrations_ttl,
            should_recalibrate_at_start,
            booking_db_url,
            jwt_secret,
            jwt_ttl,
            cors_origins,
            log_level,
        })
    }
}

/// The path from the folder, as Python's `Path.absolute` writes it: without `.` steps and
/// repeated separators
fn absolute(folder: &Path, path: &Path) -> PathBuf {
    folder
        .join(path)
        .components()
        .filter(|component| *component != Component::CurDir)
        .collect()
}

/// The absolute path with its links followed, as Python's `Path.resolve`, as far as it exists
pub(crate) fn resolve(path: &Path) -> PathBuf {
    if let Ok(resolved) = path.canonicalize() {
        return resolved;
    }
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            component => {
                result.push(component);
                if let Ok(resolved) = result.canonicalize() {
                    result = resolved;
                }
            }
        }
    }
    result
}

fn make_sqlite_path_absolute(url: String, folder: &Path) -> String {
    match url.strip_prefix(SQLITE_URL_PREFIX) {
        Some(path) if !matches!(path, "" | ":memory:") && !Path::new(path).is_absolute() => {
            format!(
                "{SQLITE_URL_PREFIX}{}",
                absolute(folder, Path::new(path)).display()
            )
        }
        _ => url,
    }
}

/// MSS's websocket for a device's events, at the host of MSS's URL, as Python's `urlsplit`
/// reads it
fn get_mss_device_events_endpoint(root_url: &str, default_prefix: &str) -> Result<String, String> {
    let (scheme, rest) = split_scheme(root_url);
    let (host, port) = split_netloc(rest);
    let port = parse_port(port)?;
    let scheme = if matches!(scheme.as_str(), "https" | "wss") {
        "wss"
    } else {
        "ws"
    };
    let host = if host.is_empty() {
        "None".to_owned()
    } else {
        host.to_lowercase()
    };
    let port = match port {
        Some(port) => format!(":{port}"),
        None => String::new(),
    };
    Ok(format!(
        "{scheme}://{host}{port}/devices/ws/{default_prefix}"
    ))
}

/// A URL's scheme, in lower case, and what follows it; no scheme where it has none
fn split_scheme(url: &str) -> (String, &str) {
    let is_scheme = |text: &str| {
        text.starts_with(|c: char| c.is_ascii_alphabetic())
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    };
    match url.split_once(':') {
        Some((scheme, rest)) if is_scheme(scheme) => (scheme.to_lowercase(), rest),
        _ => (String::new(), url),
    }
}

/// The host and port, as written, of what follows a URL's scheme: those between `//` and
/// the path, query or fragment, without any user and password
fn split_netloc(rest: &str) -> (&str, &str) {
    let netloc = match rest.strip_prefix("//") {
        Some(rest) => &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())],
        None => "",
    };
    let host_and_port = match netloc.rsplit_once('@') {
        Some((_user, host_and_port)) => host_and_port,
        None => netloc,
    };
    // an IPv6 host is written in brackets
    let Some(bracketed) = host_and_port.strip_prefix('[') else {
        return host_and_port.split_once(':').unwrap_or((host_and_port, ""));
    };
    let (host, after) = bracketed.split_once(']').unwrap_or((bracketed, ""));
    let (_, port) = after.split_once(':').unwrap_or((after, ""));
    (host, port)
}

/// The port number; none for no port, or port 0
fn parse_port(port: &str) -> Result<Option<u16>, String> {
    if port.is_empty() {
        return Ok(None);
    }
    if !port.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!(
            "Port could not be cast to integer value as '{port}'"
        ));
    }
    let number: u16 = port
        .parse()
        .map_err(|_| "Port out of range 0-65535".to_owned())?;
    Ok((number != 0).then_some(number))
}

#[cfg(test)]
mod app_root_tests {
    use super::*;

    #[test]
    fn a_cargo_build_reads_the_checkouts_files_and_an_installed_binary_those_beside_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let target = folder.path().join("target");
        std::fs::create_dir_all(target.join("release")).expect("folders");
        std::fs::write(target.join("CACHEDIR.TAG"), "").expect("a tag");

        let built = get_app_root(&target.join("release/bcc"));
        let installed = get_app_root(Path::new("/usr/lib/tergite-backend/bcc"));

        assert_eq!(built.as_deref(), Some(folder.path()));
        assert_eq!(
            installed.as_deref(),
            Some(Path::new("/usr/lib/tergite-backend"))
        );
    }
}
