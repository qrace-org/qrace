// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! A chip and a wiring as structs of C, in both directions: a caller makes one of them, checked as
//! one read from text is, and gets one back to read it.

use std::collections::BTreeMap;
use std::ffi::{CString, c_char};
use std::panic::AssertUnwindSafe;
use std::ptr;

use qrace_twin::{
    BiasLine, Chip, Connector, Coupler, Crosstalk, Feedline, FluxLine, PhaseDirection, Resonator,
    Transmon, Wiring,
};

use crate::{
    Failure, QraceTwinChip, QraceTwinStatus, QraceTwinWiring, get, get_array, get_null_failure,
    get_text, invalid, put, run,
};

/// Where a drive's carrier goes by a positive phase shift.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceTwinPhaseDirection {
    /// Behind, as the `Rz` of `qblox-scheduler` needs. It is the default.
    QRACE_TWIN_PHASE_BEHIND = 0,
    /// Ahead, as Qblox documents.
    QRACE_TWIN_PHASE_AHEAD = 1,
}

/// A fixed-frequency transmon of a chip, by its name.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinTransmon {
    pub name: *const c_char,
    /// Of the transition from |0> to |1>, in Hz.
    pub frequency: f64,
    /// The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0.
    pub anharmonicity: f64,
    /// The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
    pub rabi_frequency: f64,
    /// The relaxation time, in seconds.
    pub t1: f64,
    /// The dephasing time, in seconds: at most twice `t1`.
    pub t2: f64,
    pub phase_direction: QraceTwinPhaseDirection,
    /// The population of |1> that it relaxes to, as its bath excites it, from 0 up to 0.5.
    pub residual_population: f64,
    /// How far its frequency wanders, in Hz over the square root of a second the chip plays.
    pub frequency_drift: f64,
}

/// A transmon's readout resonator, by the name of its transmon.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinResonator {
    pub name: *const c_char,
    /// Of its dip with its transmon in |0>, at a weak readout, in Hz.
    pub frequency: f64,
    /// The shift of its dip, in Hz, with its transmon in |1>; not 0.
    pub dispersive_shift: f64,
    /// Of its dip at a readout too strong for the transmon to shift it, in Hz.
    pub bare_frequency: f64,
    /// The amplitude at the chip at which its dip is half way to its bare frequency.
    pub critical_amplitude: f64,
    pub internal_quality: f64,
    pub coupling_quality: f64,
}

/// A flux-tunable coupler, by its name. A number that may be left out is null if it is.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinCoupler {
    pub name: *const c_char,
    /// The names of the transmons it couples.
    pub transmons: [*const c_char; 2],
    /// Of its transition from |0> to |1> at zero flux, in Hz.
    pub max_frequency: f64,
    /// The part of its Josephson energy left at half a flux quantum, from 0 to 1.
    pub asymmetry: f64,
    /// In Hz; below 0.
    pub anharmonicity: f64,
    /// Its exchange coupling to each of its transmons, in their order, in Hz.
    pub couplings: [f64; 2],
    /// The exchange coupling between its transmons themselves, in Hz.
    pub direct_coupling: f64,
    /// Its relaxation time, in seconds; null if it does not decay.
    pub t1: *const f64,
    /// Its dephasing time, in seconds; given with `t1`.
    pub t2: *const f64,
    /// Its flux, in flux quanta, without a current or a pulse.
    pub flux_offset: f64,
    /// The flux, in flux quanta, of an ampere of DC current.
    pub flux_per_current: f64,
    /// The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip; not 0.
    pub flux_per_amplitude: f64,
}

/// A chip: each array holds its count of values, and is null if that is 0. A number that may be
/// left out is null if it is.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinChipValues {
    pub transmons: *const QraceTwinTransmon,
    pub transmon_count: usize,
    pub resonators: *const QraceTwinResonator,
    pub resonator_count: usize,
    pub couplers: *const QraceTwinCoupler,
    pub coupler_count: usize,
    /// Whether two driven transmons pick up the static ZZ of the parked coupler between them;
    /// true if null.
    pub static_zz: *const bool,
    /// What seeds the noise; fresh for each twin if null.
    pub noise_seed: *const u64,
    /// How many bins a turn of a flux pulse's carrier phase is rounded to; exact if null.
    pub flux_phase_bins: *const u32,
}

/// An RF output or input of a module of a cluster, and the gain of the cable on it.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinConnector {
    /// The name of the cluster.
    pub component: *const c_char,
    /// The module's slot, from 1.
    pub slot: u32,
    pub index: u32,
    /// In dB, attenuators and amplifiers together.
    pub gain: f64,
}

/// The drive line of a transmon.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinDrive {
    pub transmon: *const c_char,
    pub connector: QraceTwinConnector,
}

/// A readout feedline: the resonators hanging on it, and where it meets the cluster.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinFeedline {
    /// The names of the `transmon_count` transmons whose resonators hang on it.
    pub transmons: *const *const c_char,
    pub transmon_count: usize,
    /// The output that drives it.
    pub source: QraceTwinConnector,
    /// The input it reaches.
    pub sink: QraceTwinConnector,
    /// The standard deviation of the I, and of the Q, averaged over a microsecond, in full-scale
    /// units.
    pub noise: f64,
    /// The time of flight from its output to its input, in ns.
    pub delay: i64,
}

/// A coupler's flux line.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinFluxLine {
    pub coupler: *const c_char,
    pub port: QraceTwinConnector,
    /// The frequency of the local oscillator that mixes an RF output down, in Hz; null for a
    /// baseband output.
    pub mixer_frequency: *const f64,
}

/// A coupler's DC bias: an output of a module of an SPI rack.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinBiasLine {
    pub coupler: *const c_char,
    /// The name of the rack.
    pub component: *const c_char,
    /// The module's address in the rack, from 1 to 15.
    pub module: u8,
    /// The output's index on the module.
    pub dac: u8,
    /// The resistance, in ohms, that turns the voltage of a D5a into a current; null on an S4g.
    pub resistance: *const f64,
}

/// What a transmon's drive line plays that also reaches another transmon.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinCrosstalk {
    /// The transmon whose drive line it is.
    pub line: *const c_char,
    /// The transmon it also reaches.
    pub transmon: *const c_char,
    /// Its amplitude at that transmon, against the line's at its own.
    pub gain: f64,
    /// How far its carrier is ahead there of the line's at its own, in degrees.
    pub phase: f64,
}

/// A wiring: each array holds its count of values, and is null if that is 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinWiringValues {
    pub drives: *const QraceTwinDrive,
    pub drive_count: usize,
    pub feedlines: *const QraceTwinFeedline,
    pub feedline_count: usize,
    pub fluxes: *const QraceTwinFluxLine,
    pub flux_count: usize,
    pub biases: *const QraceTwinBiasLine,
    pub bias_count: usize,
    pub crosstalk: *const QraceTwinCrosstalk,
    pub crosstalk_count: usize,
    /// The names of the clusters that SYNQ joins, which share their reference.
    pub synq: *const *const c_char,
    pub synq_count: usize,
}

/// Makes a chip of values, and checks it as `qrace_twin_chip_read` checks one it reads. A name given
/// twice is refused. The values are copied: they may be freed once it returns.
///
/// On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
///
/// # Safety
///
/// `values` must be null or point to values whose arrays hold their counts, whose strings are
/// zero-terminated, whose numbers that may be left out are null or point to one, and whose phase
/// directions are each one of `QraceTwinPhaseDirection`. `chip` must point to memory a pointer can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_chip_new(
    values: *const QraceTwinChipValues,
    chip: *mut *mut QraceTwinChip,
) -> QraceTwinStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(chip, "chip", || {
            let chip = read_chip(get(values, "values")?)?;
            chip.check().map_err(invalid)?;
            QraceTwinChip::new(chip)
        })
    }
}

/// Writes the values of a chip to `*values`, every one of them set that it has. Its pointers are
/// valid until the chip is freed.
///
/// # Safety
///
/// `chip` must be a handle of a chip, and `values` must point to memory an `QraceTwinChipValues` can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_chip_get_values(
    chip: *const QraceTwinChip,
    values: *mut QraceTwinChipValues,
) -> QraceTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(chip, "chip") }?;
        if values.is_null() {
            return Err(get_null_failure("values"));
        }
        let (chip, view) = (&handle.chip, &handle.view);
        let written = QraceTwinChipValues {
            transmons: get_start(&view.transmons),
            transmon_count: view.transmons.len(),
            resonators: get_start(&view.resonators),
            resonator_count: view.resonators.len(),
            couplers: get_start(&view.couplers),
            coupler_count: view.couplers.len(),
            static_zz: &chip.static_zz,
            noise_seed: get_pointer(&chip.noise_seed),
            flux_phase_bins: get_pointer(&chip.flux_phase_bins),
        };
        // SAFETY: `values` is not null, and the caller guarantees it can be written to.
        unsafe { values.write(written) };
        Ok(())
    }))
}

/// Makes a wiring of values, and checks it as `qrace_twin_wiring_read` checks one it reads, as
/// `qrace_twin_chip_new` makes a chip. Free it with `qrace_twin_wiring_free`.
///
/// # Safety
///
/// `values` must be null or point to values whose arrays hold their counts, whose strings are
/// zero-terminated, and whose numbers that may be left out are null or point to one. `wiring` must
/// point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_wiring_new(
    values: *const QraceTwinWiringValues,
    wiring: *mut *mut QraceTwinWiring,
) -> QraceTwinStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(wiring, "wiring", || {
            let wiring = read_wiring(get(values, "values")?)?;
            wiring.check_values().map_err(invalid)?;
            QraceTwinWiring::new(wiring)
        })
    }
}

/// Writes the values of a wiring to `*values`. Its pointers are valid until the wiring is freed.
///
/// # Safety
///
/// `wiring` must be a handle of a wiring, and `values` must point to memory an
/// `QraceTwinWiringValues` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_wiring_get_values(
    wiring: *const QraceTwinWiring,
    values: *mut QraceTwinWiringValues,
) -> QraceTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let view = &unsafe { get(wiring, "wiring") }?.view;
        if values.is_null() {
            return Err(get_null_failure("values"));
        }
        let written = QraceTwinWiringValues {
            drives: get_start(&view.drives),
            drive_count: view.drives.len(),
            feedlines: get_start(&view.feedlines),
            feedline_count: view.feedlines.len(),
            fluxes: get_start(&view.fluxes),
            flux_count: view.fluxes.len(),
            biases: get_start(&view.biases),
            bias_count: view.biases.len(),
            crosstalk: get_start(&view.crosstalk),
            crosstalk_count: view.crosstalk.len(),
            synq: get_start(&view.synq),
            synq_count: view.synq.len(),
        };
        // SAFETY: `values` is not null, and the caller guarantees it can be written to.
        unsafe { values.write(written) };
        Ok(())
    }))
}

/// Zero-terminated copies of names, which stay where they are while this lives.
#[derive(Default)]
pub(crate) struct Names(Vec<CString>);

impl Names {
    pub(crate) fn add(&mut self, name: &str) -> Result<*const c_char, Failure> {
        let name = CString::new(name)
            .map_err(|_| invalid(format!("the name {name:?} holds a zero byte")))?;
        // A `CString`'s bytes stay where they are when it moves into the vector.
        let pointer = name.as_ptr();
        self.0.push(name);
        Ok(pointer)
    }

    /// Copies of names, and a pointer to each in their order.
    fn add_all(&mut self, names: &[String]) -> Result<Vec<*const c_char>, Failure> {
        names.iter().map(|name| self.add(name)).collect()
    }
}

/// The arrays of a chip's values. Their pointers are into `names` and into the chip they are made
/// of, which is not changed: a map's values stay where they are when the map is moved.
pub(crate) struct ChipView {
    _names: Names,
    transmons: Vec<QraceTwinTransmon>,
    resonators: Vec<QraceTwinResonator>,
    couplers: Vec<QraceTwinCoupler>,
}

impl ChipView {
    pub(crate) fn new(chip: &Chip) -> Result<Self, Failure> {
        let mut names = Names::default();
        let transmons = get_transmon_values(chip, &mut names)?;
        let resonators = get_resonator_values(chip, &mut names)?;
        let couplers = get_coupler_values(chip, &mut names)?;
        Ok(Self {
            _names: names,
            transmons,
            resonators,
            couplers,
        })
    }
}

/// The arrays of a wiring's values, as `ChipView` holds those of a chip.
pub(crate) struct WiringView {
    _names: Names,
    /// The names of the transmons of each feedline, which its value points to.
    _hung: Vec<Vec<*const c_char>>,
    drives: Vec<QraceTwinDrive>,
    feedlines: Vec<QraceTwinFeedline>,
    fluxes: Vec<QraceTwinFluxLine>,
    biases: Vec<QraceTwinBiasLine>,
    crosstalk: Vec<QraceTwinCrosstalk>,
    synq: Vec<*const c_char>,
}

impl WiringView {
    pub(crate) fn new(wiring: &Wiring) -> Result<Self, Failure> {
        let mut names = Names::default();
        let drives = get_drive_values(wiring, &mut names)?;
        let (hung, feedlines) = get_feedline_values(wiring, &mut names)?;
        let fluxes = get_flux_line_values(wiring, &mut names)?;
        let biases = get_bias_line_values(wiring, &mut names)?;
        let crosstalk = get_crosstalk_values(wiring, &mut names)?;
        let synq = names.add_all(&wiring.synq)?;
        Ok(Self {
            _names: names,
            _hung: hung,
            drives,
            feedlines,
            fluxes,
            biases,
            crosstalk,
            synq,
        })
    }
}

/// The C structs of a chip's transmons, their names kept in `names`.
fn get_transmon_values(chip: &Chip, names: &mut Names) -> Result<Vec<QraceTwinTransmon>, Failure> {
    let mut transmons = Vec::new();
    for (name, transmon) in &chip.transmons {
        // Every attribute is named, so that one the library gains is not left behind.
        let &Transmon {
            frequency,
            anharmonicity,
            rabi_frequency,
            t1,
            t2,
            phase_direction,
            residual_population,
            frequency_drift,
        } = transmon;
        transmons.push(QraceTwinTransmon {
            name: names.add(name)?,
            frequency,
            anharmonicity,
            rabi_frequency,
            t1,
            t2,
            phase_direction: match phase_direction {
                PhaseDirection::Ahead => QraceTwinPhaseDirection::QRACE_TWIN_PHASE_AHEAD,
                PhaseDirection::Behind => QraceTwinPhaseDirection::QRACE_TWIN_PHASE_BEHIND,
            },
            residual_population,
            frequency_drift,
        });
    }
    Ok(transmons)
}

/// The C structs of a chip's resonators, their names kept in `names`.
fn get_resonator_values(
    chip: &Chip,
    names: &mut Names,
) -> Result<Vec<QraceTwinResonator>, Failure> {
    let mut resonators = Vec::new();
    for (name, resonator) in &chip.resonators {
        let &Resonator {
            frequency,
            dispersive_shift,
            bare_frequency,
            critical_amplitude,
            internal_quality,
            coupling_quality,
        } = resonator;
        resonators.push(QraceTwinResonator {
            name: names.add(name)?,
            frequency,
            dispersive_shift,
            bare_frequency,
            critical_amplitude,
            internal_quality,
            coupling_quality,
        });
    }
    Ok(resonators)
}

/// The C structs of a chip's couplers, their names kept in `names`.
fn get_coupler_values(chip: &Chip, names: &mut Names) -> Result<Vec<QraceTwinCoupler>, Failure> {
    let mut couplers = Vec::new();
    for (name, coupler) in &chip.couplers {
        let Coupler {
            transmons,
            max_frequency,
            asymmetry,
            anharmonicity,
            couplings,
            direct_coupling,
            t1,
            t2,
            flux_offset,
            flux_per_current,
            flux_per_amplitude,
        } = coupler;
        couplers.push(QraceTwinCoupler {
            name: names.add(name)?,
            transmons: [names.add(&transmons[0])?, names.add(&transmons[1])?],
            max_frequency: *max_frequency,
            asymmetry: *asymmetry,
            anharmonicity: *anharmonicity,
            couplings: *couplings,
            direct_coupling: *direct_coupling,
            t1: get_pointer(t1),
            t2: get_pointer(t2),
            flux_offset: *flux_offset,
            flux_per_current: *flux_per_current,
            flux_per_amplitude: *flux_per_amplitude,
        });
    }
    Ok(couplers)
}

/// The C structs of a wiring's drive lines, their names kept in `names`.
fn get_drive_values(wiring: &Wiring, names: &mut Names) -> Result<Vec<QraceTwinDrive>, Failure> {
    let mut drives = Vec::new();
    for (transmon, connector) in &wiring.drives {
        drives.push(QraceTwinDrive {
            transmon: names.add(transmon)?,
            connector: get_connector(connector, names)?,
        });
    }
    Ok(drives)
}

/// The names of the transmons of each feedline, and the feedlines that point to them.
type FeedlineValues = (Vec<Vec<*const c_char>>, Vec<QraceTwinFeedline>);

/// The C structs of a wiring's feedlines, their names kept in `names`, and the arrays of
/// transmon names they point into.
fn get_feedline_values(wiring: &Wiring, names: &mut Names) -> Result<FeedlineValues, Failure> {
    let (mut hung, mut feedlines) = (Vec::new(), Vec::new());
    for line in &wiring.feedlines {
        let Feedline {
            transmons,
            source,
            sink,
            noise,
            delay,
        } = line;
        let transmons = names.add_all(transmons)?;
        feedlines.push(QraceTwinFeedline {
            transmons: get_start(&transmons),
            transmon_count: transmons.len(),
            source: get_connector(source, names)?,
            sink: get_connector(sink, names)?,
            noise: *noise,
            delay: *delay,
        });
        // Moving a vector leaves its values where they are.
        hung.push(transmons);
    }
    Ok((hung, feedlines))
}

/// The C structs of a wiring's flux lines, their names kept in `names`.
fn get_flux_line_values(
    wiring: &Wiring,
    names: &mut Names,
) -> Result<Vec<QraceTwinFluxLine>, Failure> {
    let mut fluxes = Vec::new();
    for (coupler, line) in &wiring.fluxes {
        let FluxLine {
            port,
            mixer_frequency,
        } = line;
        fluxes.push(QraceTwinFluxLine {
            coupler: names.add(coupler)?,
            port: get_connector(port, names)?,
            mixer_frequency: get_pointer(mixer_frequency),
        });
    }
    Ok(fluxes)
}

/// The C structs of a wiring's bias lines, their names kept in `names`.
fn get_bias_line_values(
    wiring: &Wiring,
    names: &mut Names,
) -> Result<Vec<QraceTwinBiasLine>, Failure> {
    let mut biases = Vec::new();
    for (coupler, line) in &wiring.biases {
        let BiasLine {
            component,
            module,
            dac,
            resistance,
        } = line;
        biases.push(QraceTwinBiasLine {
            coupler: names.add(coupler)?,
            component: names.add(component)?,
            module: *module,
            dac: *dac,
            resistance: get_pointer(resistance),
        });
    }
    Ok(biases)
}

/// The C structs of a wiring's crosstalks, their names kept in `names`.
fn get_crosstalk_values(
    wiring: &Wiring,
    names: &mut Names,
) -> Result<Vec<QraceTwinCrosstalk>, Failure> {
    let mut crosstalk = Vec::new();
    for value in &wiring.crosstalk {
        let Crosstalk {
            line,
            transmon,
            gain,
            phase,
        } = value;
        crosstalk.push(QraceTwinCrosstalk {
            line: names.add(line)?,
            transmon: names.add(transmon)?,
            gain: *gain,
            phase: *phase,
        });
    }
    Ok(crosstalk)
}

fn get_connector(connector: &Connector, names: &mut Names) -> Result<QraceTwinConnector, Failure> {
    let Connector {
        component,
        slot,
        index,
        gain,
    } = connector;
    Ok(QraceTwinConnector {
        component: names.add(component)?,
        slot: *slot,
        index: *index,
        gain: *gain,
    })
}

/// A pointer to a number that may be left out, or null if it is.
fn get_pointer<T>(value: &Option<T>) -> *const T {
    // The pointer is into the `Option` itself, which must outlive its use.
    match value {
        Some(value) => value,
        None => ptr::null(),
    }
}

/// A pointer to the start of an array, or null if it is empty.
pub(crate) fn get_start<T>(values: &[T]) -> *const T {
    if values.is_empty() {
        ptr::null()
    } else {
        values.as_ptr()
    }
}

/// The chip of values, unchecked.
///
/// # Safety
///
/// As `qrace_twin_chip_new` requires of `values`.
unsafe fn read_chip(values: &QraceTwinChipValues) -> Result<Chip, Failure> {
    // SAFETY: the caller guarantees each array holds its count.
    let (transmons, resonators, couplers) = unsafe {
        (
            get_array(values.transmons, values.transmon_count, "transmons")?,
            get_array(values.resonators, values.resonator_count, "resonators")?,
            get_array(values.couplers, values.coupler_count, "couplers")?,
        )
    };
    let mut chip = Chip {
        transmons: BTreeMap::new(),
        resonators: BTreeMap::new(),
        couplers: BTreeMap::new(),
        static_zz: true,
        noise_seed: None,
        flux_phase_bins: None,
    };
    // SAFETY: the caller guarantees each is null or points to a value.
    unsafe {
        chip.static_zz = values.static_zz.as_ref().copied().unwrap_or(true);
        chip.noise_seed = values.noise_seed.as_ref().copied();
        chip.flux_phase_bins = values.flux_phase_bins.as_ref().copied();
    }
    // SAFETY: the caller guarantees what each helper requires.
    unsafe {
        add_transmons(&mut chip, transmons)?;
        add_resonators(&mut chip, resonators)?;
        add_couplers(&mut chip, couplers)?;
    }
    Ok(chip)
}

/// # Safety
///
/// Each `name` must be a zero-terminated string.
unsafe fn add_transmons(chip: &mut Chip, transmons: &[QraceTwinTransmon]) -> Result<(), Failure> {
    for transmon in transmons {
        // SAFETY: the caller guarantees the string is zero-terminated.
        let name = unsafe { get_text(transmon.name, "name") }?;
        let value = Transmon {
            frequency: transmon.frequency,
            anharmonicity: transmon.anharmonicity,
            rabi_frequency: transmon.rabi_frequency,
            t1: transmon.t1,
            t2: transmon.t2,
            phase_direction: match transmon.phase_direction {
                QraceTwinPhaseDirection::QRACE_TWIN_PHASE_AHEAD => PhaseDirection::Ahead,
                QraceTwinPhaseDirection::QRACE_TWIN_PHASE_BEHIND => PhaseDirection::Behind,
            },
            residual_population: transmon.residual_population,
            frequency_drift: transmon.frequency_drift,
        };
        insert(&mut chip.transmons, name, value, "transmons")?;
    }
    Ok(())
}

/// # Safety
///
/// Each `name` must be a zero-terminated string.
unsafe fn add_resonators(
    chip: &mut Chip,
    resonators: &[QraceTwinResonator],
) -> Result<(), Failure> {
    for resonator in resonators {
        // SAFETY: the caller guarantees the string is zero-terminated.
        let name = unsafe { get_text(resonator.name, "name") }?;
        let value = Resonator {
            frequency: resonator.frequency,
            dispersive_shift: resonator.dispersive_shift,
            bare_frequency: resonator.bare_frequency,
            critical_amplitude: resonator.critical_amplitude,
            internal_quality: resonator.internal_quality,
            coupling_quality: resonator.coupling_quality,
        };
        insert(&mut chip.resonators, name, value, "resonators")?;
    }
    Ok(())
}

/// # Safety
///
/// Each string must be zero-terminated, and each `t1` and `t2` null or a number.
unsafe fn add_couplers(chip: &mut Chip, couplers: &[QraceTwinCoupler]) -> Result<(), Failure> {
    for coupler in couplers {
        // SAFETY: the caller guarantees each string is zero-terminated, and `t1` and `t2` null or
        // a number.
        let (name, first, second, t1, t2) = unsafe {
            (
                get_text(coupler.name, "name")?,
                get_text(coupler.transmons[0], "transmons")?,
                get_text(coupler.transmons[1], "transmons")?,
                coupler.t1.as_ref().copied(),
                coupler.t2.as_ref().copied(),
            )
        };
        let value = Coupler {
            transmons: [first.to_owned(), second.to_owned()],
            max_frequency: coupler.max_frequency,
            asymmetry: coupler.asymmetry,
            anharmonicity: coupler.anharmonicity,
            couplings: coupler.couplings,
            direct_coupling: coupler.direct_coupling,
            t1,
            t2,
            flux_offset: coupler.flux_offset,
            flux_per_current: coupler.flux_per_current,
            flux_per_amplitude: coupler.flux_per_amplitude,
        };
        insert(&mut chip.couplers, name, value, "couplers")?;
    }
    Ok(())
}

/// The wiring of values, unchecked.
///
/// # Safety
///
/// As `qrace_twin_wiring_new` requires of `values`.
unsafe fn read_wiring(values: &QraceTwinWiringValues) -> Result<Wiring, Failure> {
    // SAFETY: the caller guarantees each array holds its count.
    let (drives, feedlines, fluxes, biases, crosstalk) = unsafe {
        (
            get_array(values.drives, values.drive_count, "drives")?,
            get_array(values.feedlines, values.feedline_count, "feedlines")?,
            get_array(values.fluxes, values.flux_count, "fluxes")?,
            get_array(values.biases, values.bias_count, "biases")?,
            get_array(values.crosstalk, values.crosstalk_count, "crosstalk")?,
        )
    };
    let mut wiring = Wiring {
        drives: BTreeMap::new(),
        feedlines: Vec::new(),
        fluxes: BTreeMap::new(),
        biases: BTreeMap::new(),
        crosstalk: Vec::new(),
        synq: Vec::new(),
    };
    // SAFETY: the caller guarantees what each helper requires.
    unsafe {
        wiring.synq = read_names(values.synq, values.synq_count, "synq")?;
        add_drives(&mut wiring, drives)?;
        add_feedlines(&mut wiring, feedlines)?;
        add_flux_lines(&mut wiring, fluxes)?;
        add_bias_lines(&mut wiring, biases)?;
        add_crosstalk(&mut wiring, crosstalk)?;
    }
    Ok(wiring)
}

/// Copies of an array of names.
///
/// # Safety
///
/// `names` must be null or point to `count` zero-terminated strings.
unsafe fn read_names(
    names: *const *const c_char,
    count: usize,
    kind: &str,
) -> Result<Vec<String>, Failure> {
    // SAFETY: the caller guarantees the array holds its count.
    let names = unsafe { get_array(names, count, kind) }?;
    let mut read = Vec::new();
    for name in names {
        // SAFETY: the caller guarantees each string is zero-terminated.
        let name = unsafe { get_text(*name, kind) }?;
        read.push(name.to_owned());
    }
    Ok(read)
}

/// # Safety
///
/// Each string must be zero-terminated.
unsafe fn add_drives(wiring: &mut Wiring, drives: &[QraceTwinDrive]) -> Result<(), Failure> {
    for drive in drives {
        // SAFETY: the caller guarantees each string is zero-terminated.
        let (transmon, connector) = unsafe {
            (
                get_text(drive.transmon, "transmon")?,
                read_connector(&drive.connector)?,
            )
        };
        insert(&mut wiring.drives, transmon, connector, "drive lines")?;
    }
    Ok(())
}

/// # Safety
///
/// Each array must hold its count, and each string be zero-terminated.
unsafe fn add_feedlines(
    wiring: &mut Wiring,
    feedlines: &[QraceTwinFeedline],
) -> Result<(), Failure> {
    for line in feedlines {
        // SAFETY: the caller guarantees the array holds its count, and each string is
        // zero-terminated.
        let feedline = unsafe {
            Feedline {
                transmons: read_names(line.transmons, line.transmon_count, "transmons")?,
                source: read_connector(&line.source)?,
                sink: read_connector(&line.sink)?,
                noise: line.noise,
                delay: line.delay,
            }
        };
        wiring.feedlines.push(feedline);
    }
    Ok(())
}

/// # Safety
///
/// Each string must be zero-terminated, and each `mixer_frequency` null or a number.
unsafe fn add_flux_lines(wiring: &mut Wiring, fluxes: &[QraceTwinFluxLine]) -> Result<(), Failure> {
    for line in fluxes {
        // SAFETY: the caller guarantees each string is zero-terminated, and `mixer_frequency`
        // null or a number.
        let (coupler, value) = unsafe {
            (
                get_text(line.coupler, "coupler")?,
                FluxLine {
                    port: read_connector(&line.port)?,
                    mixer_frequency: line.mixer_frequency.as_ref().copied(),
                },
            )
        };
        insert(&mut wiring.fluxes, coupler, value, "flux lines")?;
    }
    Ok(())
}

/// # Safety
///
/// Each string must be zero-terminated, and each `resistance` null or a number.
unsafe fn add_bias_lines(wiring: &mut Wiring, biases: &[QraceTwinBiasLine]) -> Result<(), Failure> {
    for line in biases {
        // SAFETY: the caller guarantees each string is zero-terminated, and `resistance` null or a
        // number.
        let (coupler, component, resistance) = unsafe {
            (
                get_text(line.coupler, "coupler")?,
                get_text(line.component, "component")?,
                line.resistance.as_ref().copied(),
            )
        };
        let value = BiasLine {
            component: component.to_owned(),
            module: line.module,
            dac: line.dac,
            resistance,
        };
        insert(&mut wiring.biases, coupler, value, "biases")?;
    }
    Ok(())
}

/// # Safety
///
/// Each string must be zero-terminated.
unsafe fn add_crosstalk(
    wiring: &mut Wiring,
    crosstalk: &[QraceTwinCrosstalk],
) -> Result<(), Failure> {
    for value in crosstalk {
        // SAFETY: the caller guarantees each string is zero-terminated.
        let (line, transmon) = unsafe {
            (
                get_text(value.line, "line")?,
                get_text(value.transmon, "transmon")?,
            )
        };
        wiring.crosstalk.push(Crosstalk {
            line: line.to_owned(),
            transmon: transmon.to_owned(),
            gain: value.gain,
            phase: value.phase,
        });
    }
    Ok(())
}

/// # Safety
///
/// The connector's `component` must be null or a zero-terminated string.
unsafe fn read_connector(connector: &QraceTwinConnector) -> Result<Connector, Failure> {
    // SAFETY: as the caller guarantees.
    let component = unsafe { get_text(connector.component, "component") }?;
    Ok(Connector {
        component: component.to_owned(),
        slot: connector.slot,
        index: connector.index,
        gain: connector.gain,
    })
}

/// Adds a value by its name, refusing a second of the name, which would replace the first.
fn insert<T>(
    values: &mut BTreeMap<String, T>,
    name: &str,
    value: T,
    kind: &str,
) -> Result<(), Failure> {
    if values.insert(name.to_owned(), value).is_some() {
        return Err(invalid(format!("two {kind} are named {name}")));
    }
    Ok(())
}
