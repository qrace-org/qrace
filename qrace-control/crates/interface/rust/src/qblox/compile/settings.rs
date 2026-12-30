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

//! Settings that follow from the hardware options: frequencies, offsets, gains, attenuations.

use std::collections::BTreeMap;
use std::fmt::Display;

use crate::error::{Error, ErrorKind, Result};

use super::assign::{Sequencer, get_input, get_port_clock, is_rf};
use super::instructions::ModuleSettings;
use crate::qblox::config::{
    ChannelKind, HardwareOptions, InputGain, LoCalibration, MixerCorrections, ModuleType,
    SidebandCalibration,
};

/// The furthest, in hertz, a sequencer's oscillator goes from zero.
pub(crate) use crate::qblox::config::MAX_NCO_FREQUENCY;
/// How close two frequencies are, relative to the larger, to count as the same.
const FREQUENCY_TOLERANCE: f64 = 1e-9;
const MAX_RF_OFFSET_MILLIVOLTS: f64 = 50.0;
const MAX_QCM_OFFSET_VOLTS: f64 = 2.5;
const MAX_QRM_OFFSET_VOLTS: f64 = 0.5;

/// A sequencer's oscillator: whether it modulates, and at what frequency in hertz.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Modulation {
    pub(crate) nco_en: bool,
    pub(crate) modulation_freq: Option<f64>,
}

/// The settings of a module that its sequencers' hardware options give, without the
/// frequencies that follow from the clocks.
pub(crate) fn get_module_settings(
    module_type: ModuleType,
    sequencers: &[Sequencer],
    options: &HardwareOptions,
) -> Result<ModuleSettings> {
    let mut settings = ModuleSettings::default();
    for sequencer in sequencers {
        apply_options(&mut settings, module_type, sequencer, options)?;
    }
    // Another port and clock on the output may have given the offsets.
    check_calibrated_have_no_offsets(&settings)?;
    Ok(settings)
}

/// The frequency of each local oscillator outside the clusters that a port is wired through:
/// what the `lo_freq` or the `interm_freq` of the ports and clocks on it say, which is the
/// same for all of them. `clocks` are the frequencies of the clocks of the schedule.
pub(crate) fn get_local_oscillator_frequencies(
    sequencers: &[Sequencer],
    options: &HardwareOptions,
    clocks: &BTreeMap<String, f64>,
) -> Result<BTreeMap<String, f64>> {
    // The frequency of each oscillator, and the port and clock that says so.
    let mut frequencies: BTreeMap<String, (f64, String)> = BTreeMap::new();
    // The oscillators a port and clock says nothing about, with the first that does not.
    let mut unset: BTreeMap<&str, String> = BTreeMap::new();
    for sequencer in sequencers {
        let Some(oscillator) = &sequencer.local_oscillator else {
            continue;
        };
        let key = get_port_clock(&sequencer.port, &sequencer.clock);
        let Some(frequency) = get_wired_frequency(sequencer, oscillator, options, clocks, &key)?
        else {
            unset.entry(oscillator).or_insert(key);
            continue;
        };
        add_oscillator_frequency(&mut frequencies, oscillator, frequency, key)?;
    }
    check_all_are_set(&unset, &frequencies)?;
    Ok(frequencies
        .into_iter()
        .map(|(oscillator, (frequency, _))| (oscillator, frequency))
        .collect())
}

/// Works out a sequencer's oscillator from its clock and options, and with it, on an RF
/// module, the local oscillator of its output. `lo_frequencies` are those of the local
/// oscillators outside the clusters.
pub(crate) fn assign_frequencies(
    sequencer: &Sequencer,
    options: &HardwareOptions,
    clock_frequency: Option<f64>,
    module_settings: &mut ModuleSettings,
    lo_frequencies: &BTreeMap<String, f64>,
) -> Result<Modulation> {
    let key = get_port_clock(&sequencer.port, &sequencer.clock);
    let interm_freq = options
        .modulation_frequencies
        .get(&key)
        .and_then(|frequencies| frequencies.interm_freq);
    let nco_en = interm_freq != Some(0.0);
    let Some(clock_frequency) = clock_frequency else {
        return Ok(Modulation {
            nco_en,
            modulation_freq: interm_freq,
        });
    };

    // The frequency of the oscillator outside the clusters that the port is wired through.
    let outside_frequency = match &sequencer.local_oscillator {
        Some(oscillator) => lo_frequencies.get(oscillator).copied(),
        None => None,
    };
    let modulation_freq = if let Some(lo_frequency) = outside_frequency {
        let frequency =
            get_mixed_frequency(sequencer, clock_frequency, lo_frequency, interm_freq, &key)?;
        Some(frequency)
    } else if !is_rf(sequencer.module_type) {
        get_baseband_frequency(clock_frequency, interm_freq, &key)?
    } else {
        let frequency = tune_rf_output(
            sequencer,
            clock_frequency,
            interm_freq,
            module_settings,
            &key,
        )?;
        Some(frequency)
    };
    Ok(Modulation {
        nco_en,
        modulation_freq,
    })
}

/// Applies the hardware options of one sequencer's port and clock to its module's settings.
fn apply_options(
    settings: &mut ModuleSettings,
    module_type: ModuleType,
    sequencer: &Sequencer,
    options: &HardwareOptions,
) -> Result<()> {
    let key = get_port_clock(&sequencer.port, &sequencer.clock);
    let output =
        (sequencer.channel.kind == ChannelKind::ComplexOutput).then_some(sequencer.channel.index);

    let frequencies = options.modulation_frequencies.get(&key);
    if let Some(lo_freq) = frequencies.and_then(|frequencies| frequencies.lo_freq)
        && is_rf(module_type)
    {
        set_lo_frequency(settings, sequencer.channel.index, lo_freq)?;
    }
    if let Some(corrections) = options.mixer_corrections.get(&key) {
        set_mixer_corrections(settings, module_type, output, corrections, &key)?;
    }
    if let Some(gain) = options.input_gain.get(&key) {
        set_input_gain(settings, module_type, sequencer, *gain, &key)?;
    }
    if let Some(attenuation) = options.output_att.get(&key) {
        set_output_attenuation(settings, module_type, output, *attenuation, &key)?;
    }
    if let Some(attenuation) = options.input_att.get(&key) {
        set_input_attenuation(settings, module_type, *attenuation, &key)?;
    }
    Ok(())
}

/// The frequency a port and clock puts its local oscillator outside the clusters at, or
/// `None` if its `modulation_frequencies` say nothing about it.
fn get_wired_frequency(
    sequencer: &Sequencer,
    oscillator: &str,
    options: &HardwareOptions,
    clocks: &BTreeMap<String, f64>,
    key: &str,
) -> Result<Option<f64>> {
    let Some(clock_frequency) = clocks.get(&sequencer.clock).copied() else {
        return Err(get_frequency_error(format!(
            "'{key}' is wired through the local oscillator '{oscillator}', and the clock \
             '{}' has no frequency in the schedule",
            sequencer.clock
        )));
    };
    let clock_frequency = get_downconverted(sequencer, clock_frequency, key)?;
    let given = options.modulation_frequencies.get(key);
    let lo_freq = given.and_then(|frequencies| frequencies.lo_freq);
    let interm_freq = given.and_then(|frequencies| frequencies.interm_freq);
    // Without mixing, the oscillator is at the clock's frequency, whatever 'lo_freq' says.
    if !sequencer.mix_lo {
        if interm_freq.is_none() {
            return Err(get_frequency_error(format!(
                "'{key}' has 'mix_lo: false' and no 'interm_freq' in 'modulation_frequencies', \
                 which it then needs"
            )));
        }
        return Ok(Some(clock_frequency));
    }
    match (lo_freq, interm_freq) {
        (None, None) => Ok(None),
        (Some(lo_freq), Some(interm_freq)) => {
            check_adds_up(lo_freq, interm_freq, clock_frequency, key)?;
            Ok(Some(lo_freq))
        }
        (Some(lo_freq), None) => Ok(Some(lo_freq)),
        (None, Some(interm_freq)) => Ok(Some(clock_frequency - interm_freq)),
    }
}

/// Notes the frequency of an oscillator, which all on it have to agree on.
fn add_oscillator_frequency(
    frequencies: &mut BTreeMap<String, (f64, String)>,
    oscillator: &str,
    frequency: f64,
    key: String,
) -> Result<()> {
    match frequencies.get(oscillator) {
        Some((other, other_key)) if !is_close(*other, frequency) => {
            Err(get_frequency_error(format!(
                "'{other_key}' puts the local oscillator '{oscillator}' at {other} Hz and \
                 '{key}' at {frequency} Hz; the ports wired through one oscillator share \
                 its frequency"
            )))
        }
        Some(_) => Ok(()),
        None => {
            frequencies.insert(oscillator.to_owned(), (frequency, key));
            Ok(())
        }
    }
}

/// Checks that every oscillator that some port and clock says nothing about has a frequency
/// from another.
fn check_all_are_set(
    unset: &BTreeMap<&str, String>,
    frequencies: &BTreeMap<String, (f64, String)>,
) -> Result<()> {
    for (oscillator, key) in unset {
        if !frequencies.contains_key(*oscillator) {
            return Err(get_frequency_error(format!(
                "'{key}' is wired through the local oscillator '{oscillator}', and no port and \
                 clock on it has a 'lo_freq' or an 'interm_freq' in 'modulation_frequencies'; one \
                 of them is needed to reach the clock's frequency"
            )));
        }
    }
    Ok(())
}

/// The frequency of a sequencer whose port is wired through an oscillator outside the
/// clusters, which is at `lo_frequency`.
fn get_mixed_frequency(
    sequencer: &Sequencer,
    clock_frequency: f64,
    lo_frequency: f64,
    interm_freq: Option<f64>,
    key: &str,
) -> Result<f64> {
    let clock_frequency = get_downconverted(sequencer, clock_frequency, key)?;
    // The mixer adds the frequency of its oscillator to that of the sequencer. Without
    // mixing, the oscillator is at the clock's frequency and the sequencer keeps its own.
    let interm_freq = match interm_freq {
        Some(interm_freq) if !sequencer.mix_lo => interm_freq,
        _ => clock_frequency - lo_frequency,
    };
    check_nco_frequency(interm_freq, key)?;
    Ok(interm_freq)
}

/// The frequency of a sequencer of a baseband module, which has no local oscillator: its
/// sequencer makes the whole frequency. An `interm_freq` of zero is kept as it is.
fn get_baseband_frequency(
    clock_frequency: f64,
    interm_freq: Option<f64>,
    key: &str,
) -> Result<Option<f64>> {
    if interm_freq == Some(0.0) {
        return Ok(interm_freq);
    }
    if let Some(interm_freq) = interm_freq
        && !is_close(interm_freq, clock_frequency)
    {
        return Err(get_frequency_error(format!(
            "'{key}' has an 'interm_freq' of {interm_freq} Hz and its clock is at \
             {clock_frequency} Hz; on a module without a local oscillator the two are \
             the same, or 'interm_freq' is zero or left out"
        )));
    }
    check_nco_frequency(clock_frequency, key)?;
    Ok(Some(clock_frequency))
}

/// Sets the local oscillator of an RF module's output, and returns the frequency the
/// sequencer modulates at beside it. An RF module mixes with its oscillator whatever
/// 'mix_lo' says.
fn tune_rf_output(
    sequencer: &Sequencer,
    clock_frequency: f64,
    interm_freq: Option<f64>,
    module_settings: &mut ModuleSettings,
    key: &str,
) -> Result<f64> {
    let clock_frequency = get_downconverted(sequencer, clock_frequency, key)?;
    let output = sequencer.channel.index;
    let lo_freq = if output == 0 {
        module_settings.lo0_freq
    } else {
        module_settings.lo1_freq
    };
    let (lo_freq, interm_freq) = match (lo_freq, interm_freq) {
        (None, None) => {
            return Err(get_frequency_error(format!(
                "'{key}' has neither 'lo_freq' nor 'interm_freq' in 'modulation_frequencies'; \
                 one of them is needed to reach its clock's {clock_frequency} Hz"
            )));
        }
        (Some(lo_freq), Some(interm_freq)) => {
            check_adds_up(lo_freq, interm_freq, clock_frequency, key)?;
            (lo_freq, interm_freq)
        }
        (None, Some(interm_freq)) => (clock_frequency - interm_freq, interm_freq),
        (Some(lo_freq), None) => (lo_freq, clock_frequency - lo_freq),
    };
    check_nco_frequency(interm_freq, key)?;
    set_lo_frequency(module_settings, output, lo_freq)?;
    Ok(interm_freq)
}

/// Checks that a local oscillator and an intermediate frequency make the clock's.
fn check_adds_up(lo_freq: f64, interm_freq: f64, clock_frequency: f64, key: &str) -> Result<()> {
    if !is_close(lo_freq + interm_freq, clock_frequency) {
        return Err(get_frequency_error(format!(
            "'{key}' has a local oscillator at {lo_freq} Hz and an 'interm_freq' of \
             {interm_freq} Hz, which do not add up to its clock's {clock_frequency} Hz"
        )));
    }
    Ok(())
}

/// Applies the `mixer_corrections` of a port and clock: its calibration and DC offsets.
fn set_mixer_corrections(
    settings: &mut ModuleSettings,
    module_type: ModuleType,
    output: Option<u32>,
    corrections: &MixerCorrections,
    key: &str,
) -> Result<()> {
    let Some(output) = output else {
        return Err(get_option_error(
            "mixer_corrections",
            key,
            "a port wired to a complex output",
        ));
    };
    let is_calibrated = corrections.auto_lo_cal != LoCalibration::Off
        || corrections.auto_sideband_cal != SidebandCalibration::Off;
    if is_calibrated && !is_rf(module_type) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "'{key}' has an 'auto_lo_cal' or 'auto_sideband_cal' in \
                 'mixer_corrections' and is on a {module_type}; an RF module \
                 calibrates its mixers, and a baseband module has none"
            ),
        ));
    }
    if corrections.auto_lo_cal != LoCalibration::Off {
        set_lo_calibration(settings, output, corrections, key)?;
    }
    set_offsets(settings, module_type, output, corrections, key)
}

fn set_lo_calibration(
    settings: &mut ModuleSettings,
    output: u32,
    corrections: &MixerCorrections,
    key: &str,
) -> Result<()> {
    if corrections.dc_offset_i.is_some() || corrections.dc_offset_q.is_some() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "'{key}' has both an 'auto_lo_cal' and a 'dc_offset_i' or \
                 'dc_offset_q' in 'mixer_corrections'; the calibration sets the \
                 offsets. Leave out one or the other"
            ),
        ));
    }
    let calibration = if output == 0 {
        &mut settings.out0_lo_freq_cal_type_default
    } else {
        &mut settings.out1_lo_freq_cal_type_default
    };
    if *calibration != LoCalibration::Off && *calibration != corrections.auto_lo_cal {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the 'auto_lo_cal' of '{key}' is not that of another port and \
                 clock on output {output}; those on one output share its local \
                 oscillator"
            ),
        ));
    }
    *calibration = corrections.auto_lo_cal;
    Ok(())
}

/// Sets the DC offsets of the two paths of an output, in the unit the module takes.
fn set_offsets(
    settings: &mut ModuleSettings,
    module_type: ModuleType,
    output: u32,
    corrections: &MixerCorrections,
    key: &str,
) -> Result<()> {
    let (scale, limit, unit) = match module_type {
        ModuleType::Qcm => (1.0, MAX_QCM_OFFSET_VOLTS, "V"),
        ModuleType::Qrm => (1.0, MAX_QRM_OFFSET_VOLTS, "V"),
        _ => (1e3, MAX_RF_OFFSET_MILLIVOLTS, "mV"),
    };
    let (path_i, path_q) = if output == 0 {
        (
            &mut settings.offset_ch0_path_i,
            &mut settings.offset_ch0_path_q,
        )
    } else {
        (
            &mut settings.offset_ch1_path_i,
            &mut settings.offset_ch1_path_q,
        )
    };
    for (offset, setting, path) in [
        (corrections.dc_offset_i, path_i, "I"),
        (corrections.dc_offset_q, path_q, "Q"),
    ] {
        let Some(offset) = offset else { continue };
        let offset = offset * scale;
        if offset.is_nan() || offset.abs() > limit {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the mixer offset of '{key}' on path {path} is {offset} {unit}; a \
                     {module_type} takes -{limit} {unit} to {limit} {unit}"
                ),
            ));
        }
        set_unique(
            setting,
            offset,
            &format!("the offset of output {output} on path {path}"),
        )?;
    }
    Ok(())
}

fn set_input_gain(
    settings: &mut ModuleSettings,
    module_type: ModuleType,
    sequencer: &Sequencer,
    gain: InputGain,
    key: &str,
) -> Result<()> {
    if module_type != ModuleType::Qrm {
        return Err(get_option_error("input_gain", key, "a port on a QRM"));
    }
    // The input the port is wired to, or the one beside its output.
    let channel = get_input(sequencer).unwrap_or(&sequencer.channel);
    let is_real = matches!(
        channel.kind,
        ChannelKind::RealInput | ChannelKind::RealOutput
    );
    match (gain, is_real) {
        (InputGain::Complex { gain_i, gain_q }, false) => {
            set_unique(&mut settings.in0_gain, gain_i, "the gain of input 0")?;
            set_unique(&mut settings.in1_gain, gain_q, "the gain of input 1")
        }
        (InputGain::Real(gain), true) => {
            let setting = if channel.index == 0 {
                &mut settings.in0_gain
            } else {
                &mut settings.in1_gain
            };
            let what = format!("the gain of input {}", channel.index);
            set_unique(setting, gain, &what)
        }
        (InputGain::Complex { .. }, true) => Err(get_option_error(
            "input_gain",
            key,
            "one number on a real channel",
        )),
        (InputGain::Real(_), false) => Err(get_option_error(
            "input_gain",
            key,
            "'gain_I' and 'gain_Q' on a complex channel",
        )),
    }
}

fn set_output_attenuation(
    settings: &mut ModuleSettings,
    module_type: ModuleType,
    output: Option<u32>,
    attenuation: f64,
    key: &str,
) -> Result<()> {
    let (true, Some(output)) = (is_rf(module_type), output) else {
        return Err(get_option_error(
            "output_att",
            key,
            "a port wired to an output of an RF module",
        ));
    };
    let attenuation = get_whole_decibels(attenuation, "output_att", key)?;
    let setting = if output == 0 {
        &mut settings.out0_att
    } else {
        &mut settings.out1_att
    };
    let what = format!("the attenuation of output {output}");
    set_unique(setting, attenuation, &what)
}

fn set_input_attenuation(
    settings: &mut ModuleSettings,
    module_type: ModuleType,
    attenuation: f64,
    key: &str,
) -> Result<()> {
    if module_type != ModuleType::QrmRf {
        return Err(get_option_error("input_att", key, "a port on a QRM_RF"));
    }
    let attenuation = get_whole_decibels(attenuation, "input_att", key)?;
    set_unique(
        &mut settings.in0_att,
        attenuation,
        "the attenuation of input 0",
    )
}

/// An output whose local oscillator is calibrated has no offsets given to it: the
/// calibration sets them.
fn check_calibrated_have_no_offsets(settings: &ModuleSettings) -> Result<()> {
    for (output, calibration, offsets) in [
        (
            0,
            settings.out0_lo_freq_cal_type_default,
            [settings.offset_ch0_path_i, settings.offset_ch0_path_q],
        ),
        (
            1,
            settings.out1_lo_freq_cal_type_default,
            [settings.offset_ch1_path_i, settings.offset_ch1_path_q],
        ),
    ] {
        if calibration != LoCalibration::Off && offsets.iter().any(Option::is_some) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "output {output} has an 'auto_lo_cal' for one port and clock and a \
                     'dc_offset_i' or 'dc_offset_q' for another in 'mixer_corrections'; the \
                     calibration sets the offsets of the output. Leave out one or the other"
                ),
            ));
        }
    }
    Ok(())
}

/// What is compiled for a clock: its frequency, or behind a downconverter the difference of
/// the downconverter's and the clock's.
fn get_downconverted(sequencer: &Sequencer, clock_frequency: f64, key: &str) -> Result<f64> {
    let Some(downconverter_freq) = sequencer.downconverter_freq else {
        return Ok(clock_frequency);
    };
    if downconverter_freq < clock_frequency {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "'{key}' has a 'downconverter_freq' of {downconverter_freq} Hz, which is below \
                 its clock's {clock_frequency} Hz"
            ),
        ));
    }
    Ok(downconverter_freq - clock_frequency)
}

/// Checks a frequency is one a sequencer's oscillator reaches.
pub(crate) fn check_nco_frequency(frequency: f64, key: &str) -> Result<()> {
    if frequency.is_nan() || frequency.abs() > MAX_NCO_FREQUENCY {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the sequencer of '{key}' would modulate at {frequency} Hz; it reaches \
                 -{MAX_NCO_FREQUENCY} Hz to {MAX_NCO_FREQUENCY} Hz"
            ),
        ));
    }
    Ok(())
}

fn set_lo_frequency(settings: &mut ModuleSettings, output: u32, frequency: f64) -> Result<()> {
    let setting = if output == 0 {
        &mut settings.lo0_freq
    } else {
        &mut settings.lo1_freq
    };
    match *setting {
        Some(previous) if !is_close(previous, frequency) => Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the local oscillator of output {output} would be at both {previous} Hz and \
                 {frequency} Hz; ports on one output share it"
            ),
        )),
        _ => {
            *setting = Some(frequency);
            Ok(())
        }
    }
}

/// Sets a setting that ports may share, or fails if one of them gave another value. It works
/// on any `T` that can be compared, copied and printed.
fn set_unique<T: PartialEq + Copy + Display>(
    setting: &mut Option<T>,
    value: T,
    what: &str,
) -> Result<()> {
    match *setting {
        Some(previous) if previous != value => Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{what} would be both {previous} and {value}; ports on one module share it"),
        )),
        _ => {
            *setting = Some(value);
            Ok(())
        }
    }
}

fn get_whole_decibels(attenuation: f64, option: &str, key: &str) -> Result<i64> {
    if attenuation.fract() != 0.0 || !(0.0..=1e3).contains(&attenuation) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "'{option}' of '{key}' is {attenuation} dB; it is a whole number that is not negative"
            ),
        ));
    }
    #[allow(clippy::cast_possible_truncation)] // Whole and small: checked above.
    Ok(attenuation as i64)
}

/// An `InvalidInput` error about the frequencies of the hardware options.
fn get_frequency_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

fn get_option_error(option: &str, key: &str, takes: &str) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!("'{option}' is given for '{key}'; it takes {takes}"),
    )
}

fn is_close(left: f64, right: f64) -> bool {
    (left - right).abs() <= FREQUENCY_TOLERANCE * left.abs().max(right.abs())
}
