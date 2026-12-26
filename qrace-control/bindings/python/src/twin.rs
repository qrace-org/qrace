// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The twin: a chip behind an emulated cluster and SPI racks, for tests. A chip and its wiring
//! are Rust's, made in Python by keyword or read from a file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use pyo3::prelude::*;
use rfqontrol::{Error, ErrorKind};
use rfqontrol_emulator::qblox::ModuleType;
use rfqontrol_twin::{
    BiasLine as RustBiasLine, Chip as RustChip, ClusterOptions, Connector as RustConnector,
    Coupler as RustCoupler, Crosstalk as RustCrosstalk, Emulators, Feedline as RustFeedline,
    FluxLine as RustFluxLine, Format, Options, Resonator as RustResonator,
    Transmon as RustTransmon, Twin as RustTwin, Wiring as RustWiring,
};

use crate::error::{get_invalid_input_err, get_twin_err, to_py_err};
use crate::record::{Field, get_argument, get_optional_argument, record};

record! {
    /// A fixed-frequency transmon, as it is, not as its calibration finds it.
    Transmon(RustTransmon) in "rfqontrol.twin" {
        frequency,
        anharmonicity,
        rabi_frequency,
        t1,
        t2,
        phase_direction = Default::default(),
        residual_population = Default::default(),
        frequency_drift = Default::default(),
    }
    check |transmon| transmon.check("the transmon").map_err(get_twin_err);
}

record! {
    /// A transmon's readout resonator, a hanger on its feedline.
    Resonator(RustResonator) in "rfqontrol.twin" {
        frequency,
        dispersive_shift,
        bare_frequency,
        critical_amplitude,
        internal_quality,
        coupling_quality,
    }
    check |resonator| resonator.check("the resonator").map_err(get_twin_err);
}

record! {
    /// A flux-tunable coupler: a transmon of a SQUID between two transmons.
    Coupler(RustCoupler) in "rfqontrol.twin" {
        transmons,
        max_frequency,
        asymmetry = Default::default(),
        anharmonicity,
        couplings,
        direct_coupling = Default::default(),
        t1 = None,
        t2 = None,
        flux_offset = Default::default(),
        flux_per_current = Default::default(),
        flux_per_amplitude,
    }
    check |coupler| coupler.check_values("the coupler").map_err(get_twin_err);
}

record! {
    /// A chip: its transmons and their resonators, by transmon name, and its couplers.
    Chip(RustChip) in "rfqontrol.twin" {
        transmons,
        resonators,
        couplers = Default::default(),
        static_zz = true,
        noise_seed = None,
        flux_phase_bins = None,
    }
    check |chip| chip.check().map_err(get_twin_err);
    reader from_toml(text: &str) => |py, text| parse(py, text, Format::Toml, RustChip::parse);
    reader from_json(text: &str) => |py, text| parse(py, text, Format::Json, RustChip::parse);
    reader from_yaml(text: &str) => |py, text| parse(py, text, Format::Yaml, RustChip::parse);
    reader from_file(path: PathBuf) => |py, path: PathBuf| read(py, &path, RustChip::read);
}

record! {
    /// An RF output or input of a module of a cluster, and the gain of the cable on it.
    Connector(RustConnector) in "rfqontrol.twin" {
        component,
        slot,
        index,
        gain = Default::default(),
    }
    check |connector| connector.check("the connector").map_err(get_twin_err);
}

record! {
    /// A readout feedline: the resonators hanging on it, and where it meets the cluster.
    Feedline(RustFeedline) in "rfqontrol.twin" {
        transmons,
        source,
        sink,
        noise = Default::default(),
        delay = Default::default(),
    }
    check |feedline| feedline.check().map_err(get_twin_err);
}

record! {
    /// A coupler's flux line: the output that drives it, through a mixer if the output is RF.
    FluxLine(RustFluxLine) in "rfqontrol.twin" {
        port,
        mixer_frequency = None,
    }
    check |line| line.check("the flux line").map_err(get_twin_err);
}

record! {
    /// A coupler's DC bias: an output of a module of an SPI rack, whose current it takes.
    BiasLine(RustBiasLine) in "rfqontrol.twin" {
        component,
        module,
        dac,
        resistance = None,
    }
    check |line| line.check("the bias line").map_err(get_twin_err);
}

record! {
    /// What a transmon's drive line plays that also reaches another transmon.
    Crosstalk(RustCrosstalk) in "rfqontrol.twin" {
        line,
        transmon,
        gain,
        phase = Default::default(),
    }
    check |crosstalk| crosstalk.check().map_err(get_twin_err);
}

record! {
    /// How the instruments are wired to the chip.
    Wiring(RustWiring) in "rfqontrol.twin" {
        drives,
        feedlines,
        fluxes = Default::default(),
        biases = Default::default(),
        crosstalk = Default::default(),
        synq = Default::default(),
    }
    check |wiring| wiring.check_values().map_err(get_twin_err);
    reader from_toml(text: &str) => |py, text| parse(py, text, Format::Toml, parse_wiring);
    reader from_json(text: &str) => |py, text| parse(py, text, Format::Json, parse_wiring);
    reader from_yaml(text: &str) => |py, text| parse(py, text, Format::Yaml, parse_wiring);
    reader from_file(path: PathBuf) => |py, path: PathBuf| read(py, &path, read_wiring);
}

/// Reads text of a chip or a wiring in a format, refusing what is not one or is out of range.
fn parse<T: Send>(
    py: Python<'_>,
    text: &str,
    format: Format,
    parse: fn(&str, Format) -> rfqontrol_twin::Result<T>,
) -> PyResult<T> {
    py.detach(|| parse(text, format)).map_err(get_twin_err)
}

/// Reads a file of a chip or a wiring, in JSON, YAML or TOML by its extension.
fn read<T: Send>(
    py: Python<'_>,
    path: &Path,
    read: fn(&Path) -> rfqontrol_twin::Result<T>,
) -> PyResult<T> {
    py.detach(|| read(path)).map_err(get_twin_err)
}

fn parse_wiring(text: &str, format: Format) -> rfqontrol_twin::Result<RustWiring> {
    let wiring = RustWiring::parse(text, format)?;
    wiring.check_values()?;
    Ok(wiring)
}

fn read_wiring(path: &Path) -> rfqontrol_twin::Result<RustWiring> {
    let wiring = RustWiring::read(path)?;
    wiring.check_values()?;
    Ok(wiring)
}

/// How a further cluster of a twin of several is started, besides `cluster`.
#[pyclass(frozen, module = "rfqontrol.twin")]
pub(crate) struct OtherCluster {
    inner: ClusterOptions,
}

#[pymethods]
impl OtherCluster {
    #[new]
    #[pyo3(signature = (*, port=None, modules=None))]
    fn new(
        py: Python<'_>,
        port: Option<&Bound<'_, PyAny>>,
        modules: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let inner = ClusterOptions {
            port: get_port(port)?.unwrap_or_default(),
            modules: get_modules(py, modules)?,
        };
        Ok(Self { inner })
    }
}

fn get_port(port: Option<&Bound<'_, PyAny>>) -> PyResult<Option<u16>> {
    let port = port.map(|port| get_argument::<Option<u16>>(port, "port"));
    Ok(port.transpose()?.flatten())
}

/// The name of each module by its slot, from the argument `modules`.
fn get_modules(
    py: Python<'_>,
    modules: Option<&Bound<'_, PyAny>>,
) -> PyResult<BTreeMap<u32, String>> {
    let modules: BTreeMap<u32, ModuleType> =
        get_optional_argument(modules, "modules")?.unwrap_or_default();
    let mut names = BTreeMap::new();
    for (slot, module) in modules {
        names.insert(slot, get_module_name(py, module)?);
    }
    Ok(names)
}

/// A twin that runs until it is stopped.
#[pyclass(module = "rfqontrol.twin")]
pub(crate) struct Twin {
    // Python shares the object between threads, so the instruments are behind a `Mutex`, a
    // lock that owns what it guards. None once they are stopped.
    emulators: Mutex<Option<Emulators>>,
}

#[pymethods]
impl Twin {
    /// Starts a twin of a chip and the wiring of the instruments to it.
    // The arguments are those of the Python method, which takes the last six by name.
    #[expect(clippy::too_many_arguments)]
    #[staticmethod]
    #[pyo3(signature = (chip, wiring, *, cluster=None, port=None, seed=None, modules=None, idn=None, other_clusters=None))]
    fn start(
        py: Python<'_>,
        chip: &Bound<'_, Chip>,
        wiring: &Bound<'_, Wiring>,
        cluster: Option<&Bound<'_, PyAny>>,
        port: Option<&Bound<'_, PyAny>>,
        seed: Option<&Bound<'_, PyAny>>,
        modules: Option<&Bound<'_, PyAny>>,
        idn: Option<&Bound<'_, PyAny>>,
        other_clusters: Option<BTreeMap<String, PyRef<'_, OtherCluster>>>,
    ) -> PyResult<Self> {
        let options = get_options(py, cluster, port, seed, modules, idn, other_clusters)?;
        let chip = chip.get().inner.clone();
        let wiring = wiring.get().inner.clone();
        let emulators = py
            .detach(|| RustTwin::start_with_options(chip, wiring, &options))
            .map_err(|error| get_start_err(&error))?;
        Ok(Self {
            emulators: Mutex::new(Some(emulators)),
        })
    }

    /// The cluster's address, `HOST:PORT`, which `Cluster.connect` takes.
    #[getter]
    fn cluster_address(&self) -> PyResult<String> {
        Ok(self.get_addresses()?.0)
    }

    /// The address, `HOST:PORT`, of each further cluster by name.
    #[getter]
    fn other_cluster_addresses(&self) -> PyResult<BTreeMap<String, String>> {
        let emulators = self.lock();
        Ok(get_running(&emulators)?.get_other_addresses())
    }

    /// Each SPI rack's port by name, `socket://HOST:PORT`, which `SpiRack.connect` takes.
    #[getter]
    fn rack_addresses(&self) -> PyResult<BTreeMap<String, String>> {
        Ok(self.get_addresses()?.1)
    }

    /// Stops its instruments. Stopping twice does nothing.
    fn stop(&self, py: Python<'_>) {
        py.detach(|| {
            let emulators = self.lock().take();
            drop(emulators);
        });
    }

    fn __enter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    #[pyo3(signature = (*_arguments))]
    fn __exit__(&self, py: Python<'_>, _arguments: &Bound<'_, PyAny>) {
        self.stop(py);
    }
}

/// The name the twin reads a module type by: the value of its member.
fn get_module_name(py: Python<'_>, module: ModuleType) -> PyResult<String> {
    module.to_plain(py)?.extract()
}

impl Twin {
    fn lock(&self) -> MutexGuard<'_, Option<Emulators>> {
        self.emulators
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn get_addresses(&self) -> PyResult<(String, BTreeMap<String, String>)> {
        let emulators = self.lock();
        Ok(get_running(&emulators)?.get_addresses())
    }
}

/// The instruments of a twin that is not stopped.
fn get_running(emulators: &Option<Emulators>) -> PyResult<&Emulators> {
    match emulators {
        Some(emulators) => Ok(emulators),
        None => Err(get_invalid_input_err("the twin is stopped")),
    }
}

/// The options of a twin, of the arguments of `Twin.start`.
fn get_options(
    py: Python<'_>,
    cluster: Option<&Bound<'_, PyAny>>,
    port: Option<&Bound<'_, PyAny>>,
    seed: Option<&Bound<'_, PyAny>>,
    modules: Option<&Bound<'_, PyAny>>,
    idn: Option<&Bound<'_, PyAny>>,
    other_clusters: Option<BTreeMap<String, PyRef<'_, OtherCluster>>>,
) -> PyResult<Options> {
    let mut options = Options::default();
    if let Some(cluster) = cluster {
        options.cluster = get_argument(cluster, "cluster")?;
    }
    if let Some(port) = get_port(port)? {
        options.port = port;
    }
    if let Some(seed) = seed {
        options.seed = get_argument(seed, "seed")?;
    }
    options.modules = get_modules(py, modules)?;
    if let Some(idn) = idn {
        options.idn = get_argument(idn, "idn")?;
    }
    for (name, other) in other_clusters.unwrap_or_default() {
        options.other_clusters.insert(name, other.inner.clone());
    }
    Ok(options)
}

/// A twin that cannot listen is a failure of connecting, and any other of its input.
fn get_start_err(error: &rfqontrol_twin::Error) -> PyErr {
    let kind = if error.is_listening() {
        ErrorKind::Connection
    } else {
        ErrorKind::InvalidInput
    };
    to_py_err(&Error::new(kind, error.to_string()))
}
