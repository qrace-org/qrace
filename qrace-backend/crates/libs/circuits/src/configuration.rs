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

//! The rfqontrol device configurations of a device: that of its calibration, by which a circuit
//! is compiled, and that by which a circuit is read, which no calibration changes

use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock, Mutex};

use bcc_config::device_parameters::BackendConfig;
use indexmap::IndexMap;
use rfqontrol::schedule::{Complex64, QuantumDevice};
use serde_json::Value;

use crate::device::{
    Coupler, Device, DeviceError, Qubit, RELAXATION_DURATION, RESET_DURATION, TIMEGRID,
    get_ahead_qubits, get_device, get_element_name, get_frame_frequencies,
};
use crate::document::{Doc, object};
use crate::frame::Frame;
use crate::waveforms::{get_drag_samples, get_soft_square_samples};

/// The samples of a pulse that stands in for a calibrated one
const STAND_IN_SAMPLES: [f64; 4] = [0.5, 0.5, 0.5, 0.5];
/// how many reading configurations are kept, as the Python backend keeps
const CACHE_SIZE: usize = 16;

type Cache = Mutex<Vec<(ReadingKey, Arc<QuantumDevice>)>>;

/// Why a device configuration cannot be made
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error(transparent)]
    Device(#[from] DeviceError),
    #[error(transparent)]
    Rfqontrol(#[from] rfqontrol::Error),
}

/// rfqontrol's device configuration of a device's calibration: each transmon's and coupler's
/// pulses, the frames the device publishes and the rules a program is converted by, as late as
/// possible
///
/// A transmon or coupler the calibration says too little of is left without the pulses it lacks,
/// so that rfqontrol refuses a circuit that needs them.
pub fn get_device_config(
    config: &BackendConfig,
    hardware_config: Option<&Value>,
) -> Result<QuantumDevice, BuildError> {
    let device = get_device(config)?;
    let ahead = get_ahead_qubits(&device, config, hardware_config);
    let qubit_ids = config.device_config.qubit_numbers();
    let mut elements = Vec::new();
    for &qubit_id in &qubit_ids {
        let name = get_element_name(qubit_id);
        let empty = Qubit {
            name: name.clone(),
            ..Qubit::default()
        };
        let qubit = device.qubits.get(&qubit_id).unwrap_or(&empty);
        elements.push((name, element(qubit, ahead.contains(&qubit_id))?));
    }
    let document = object! {
        "name" => config.general_config.name.as_str(),
        "scheduling_strategy" => "alap",
        "elements" => Doc::Map(elements),
        "edges" => edges(&device, &qubit_ids)?,
        "program_rules" => object! {
            "qubits" => names(&qubit_ids),
            "shot_start_delay" => RELAXATION_DURATION,
            "shot_end_delay" => TIMEGRID,
            "frame_grid" => TIMEGRID,
            "capture_holds_frame" => true,
            "scalar_index" => true,
            "delay_grid" => TIMEGRID,
            "gates" => "cz_and_rotations",
            "measurements" => "runs",
            "acquisitions" => "numbered",
            "waveforms" => "openpulse",
            "frames" => frames(config, &ahead)?,
            "frame_update_duration" => TIMEGRID,
            "capture_grid" => TIMEGRID,
        },
    };
    Ok(QuantumDevice::from_json(&document.text())?)
}

/// What a reading configuration is made of
#[derive(Debug, Clone, PartialEq, Eq)]
struct ReadingKey {
    qubit_ids: Vec<i64>,
    couplings: Vec<(i64, i64)>,
    /// each frame's name, port and frequency's bits
    frames: Vec<(String, String, u64)>,
}

/// The device configuration by which a circuit is read: every transmon and coupler with a
/// stand-in pulse, on ports apart from the frames', and no grid that would round what a circuit
/// writes
///
/// `frames` are each frame a circuit may play on, as its name, its port and its frequency in
/// hertz; a frame's clock is named after its port. The configurations of the last few devices are
/// kept.
pub fn get_reading_config(
    qubit_ids: &[i64],
    couplings: &[(i64, i64)],
    frames: &[(String, String, f64)],
) -> Result<Arc<QuantumDevice>, rfqontrol::Error> {
    static CACHE: LazyLock<Cache> = LazyLock::new(|| Mutex::new(Vec::new()));
    let key = ReadingKey {
        qubit_ids: qubit_ids.to_vec(),
        couplings: couplings.to_vec(),
        frames: frames
            .iter()
            .map(|(name, port, frequency)| (name.clone(), port.clone(), frequency.to_bits()))
            .collect(),
    };
    let cached = {
        let mut cache = CACHE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        cache
            .iter()
            .position(|(other, _)| *other == key)
            .map(|index| {
                // the last used is at the end
                let entry = cache.remove(index);
                let device = entry.1.clone();
                cache.push(entry);
                device
            })
    };
    if let Some(device) = cached {
        return Ok(device);
    }
    let device = Arc::new(build_reading_config(qubit_ids, couplings, frames)?);
    let mut cache = CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if cache.len() >= CACHE_SIZE {
        cache.remove(0);
    }
    cache.push((key, device.clone()));
    Ok(device)
}

fn build_reading_config(
    qubit_ids: &[i64],
    couplings: &[(i64, i64)],
    frames: &[(String, String, f64)],
) -> Result<QuantumDevice, rfqontrol::Error> {
    let element_names: Vec<String> = qubit_ids.iter().map(|&id| get_element_name(id)).collect();
    let samples = || Doc::List(STAND_IN_SAMPLES.iter().map(|&s| s.into()).collect());
    let mut edge_map: IndexMap<String, Doc> = IndexMap::new();
    for &pair in couplings {
        // either way round, as a CZ is the same
        for (control, target) in [pair, (pair.1, pair.0)] {
            let (parent, child) = (get_element_name(control), get_element_name(target));
            let edge = format!("{parent}_{child}");
            edge_map.insert(
                edge.clone(),
                object! {
                    "edge_type" => "CompositeSquareEdge",
                    "parent_element_name" => parent,
                    "child_element_name" => child,
                    "cz" => object! {
                        "parent_phase_correction" => 0.0,
                        "child_phase_correction" => 0.0,
                        "flux_pulse" => object! {
                            "wait_time" => Doc::Int(0),
                            "port" => format!("gate:{edge}:fl"),
                            "clock" => "cl0.baseband",
                            "samples" => samples(),
                        },
                    },
                },
            );
        }
    }
    let mut frame_map: IndexMap<String, Doc> = IndexMap::new();
    for (name, port, frequency) in frames {
        let elements: Vec<Doc> = Frame::from_name(name)
            .map(|frame| frame.qubit_ids)
            .unwrap_or_default()
            .into_iter()
            .map(get_element_name)
            .filter(|element| element_names.contains(element))
            .map(Doc::from)
            .collect();
        frame_map.insert(
            name.clone(),
            object! {
                "port" => port.as_str(),
                "clock" => port.replace(':', "."),
                "frequency" => *frequency,
                "elements" => elements,
            },
        );
    }
    let stand_ins = element_names
        .iter()
        .map(|name| (name.clone(), stand_in_element(name, samples())))
        .collect();
    let document = object! {
        "name" => "reading",
        "scheduling_strategy" => "alap",
        "elements" => Doc::Map(stand_ins),
        "edges" => Doc::Map(edge_map.into_iter().collect()),
        "program_rules" => object! {
            "qubits" => element_names.iter().map(|name| name.as_str().into()).collect::<Vec<Doc>>(),
            // so that a circuit of no operations is still a schedule
            "shot_start_delay" => TIMEGRID,
            "gates" => "cz_and_rotations",
            "measurements" => "runs",
            "acquisitions" => "numbered",
            "waveforms" => "openpulse",
            "capture_holds_frame" => true,
            // so that q[0] of `qubit q;` is q
            "scalar_index" => true,
            "frames" => Doc::Map(frame_map.into_iter().collect()),
        },
    };
    QuantumDevice::from_json(&document.text())
}

fn stand_in_element(name: &str, samples: Doc) -> Doc {
    object! {
        "element_type" => "BasicTransmonElement",
        "name" => name,
        "ports" => object! {
            "microwave" => format!("gate:{name}:mw"),
            "readout" => format!("gate:{name}:res"),
            "flux" => format!("gate:{name}:fl"),
        },
        "reset" => object! { "duration" => TIMEGRID },
        "rz" => object! { "duration" => TIMEGRID },
        "clock_freqs" => object! { "f01" => 5e9, "readout" => 7e9 },
        "rxy" => object! { "samples" => samples },
        "measure" => object! {
            "pulse_amp" => 0.1,
            "pulse_duration" => TIMEGRID,
            "acq_delay" => TIMEGRID,
            "integration_time" => TIMEGRID,
            "reset_clock_phase" => false,
        },
    }
}

/// The transmon's element of the device configuration
fn element(qubit: &Qubit, is_ahead: bool) -> Result<Doc, DeviceError> {
    let mut entries = vec![
        ("element_type".to_owned(), Doc::from("BasicTransmonElement")),
        ("name".to_owned(), qubit.name.as_str().into()),
        ("reset".to_owned(), object! { "duration" => RESET_DURATION }),
        (
            "rz".to_owned(),
            object! {
                "phase_direction" => if is_ahead { "ahead" } else { "behind" },
                "duration" => TIMEGRID,
            },
        ),
    ];
    let mut clock_freqs = Vec::new();
    if qubit.is_driven() {
        entries.push((
            "rxy".to_owned(),
            object! { "samples" => pairs(get_drag_samples(qubit)?) },
        ));
        clock_freqs.push(("f01".to_owned(), float(qubit.frequency)));
    }
    if qubit.is_read() {
        entries.push((
            "measure".to_owned(),
            object! {
                "pulse_amp" => float(qubit.readout_amplitude),
                "pulse_duration" => float(qubit.readout_duration),
                "acq_delay" => qubit.acq_delay,
                "integration_time" => float(qubit.integration_time),
                "reset_clock_phase" => false,
            },
        ));
        clock_freqs.push(("readout".to_owned(), float(qubit.readout_frequency)));
    }
    entries.insert(4, ("clock_freqs".to_owned(), Doc::Map(clock_freqs)));
    Ok(Doc::Map(entries))
}

/// A calibrated number, which `is_driven` and `is_read` have found there
fn float(value: Option<f64>) -> Doc {
    Doc::Float(value.unwrap_or(f64::NAN))
}

/// The edge of each coupler between two of the qubits
fn edges(device: &Device, qubit_ids: &[i64]) -> Result<Doc, DeviceError> {
    let mut edges: IndexMap<String, Doc> = IndexMap::new();
    for coupler in device.couplers.values() {
        if qubit_ids.contains(&coupler.parent) && qubit_ids.contains(&coupler.child) {
            edges.insert(coupler.name.clone(), edge(coupler)?);
        }
    }
    Ok(Doc::Map(edges.into_iter().collect()))
}

fn edge(coupler: &Coupler) -> Result<Doc, DeviceError> {
    let mut flux_pulse = vec![
        ("wait_time".to_owned(), Doc::Float(coupler.wait)),
        ("port".to_owned(), format!("{}:fl", coupler.name).into()),
        ("clock".to_owned(), format!("{}.cz", coupler.name).into()),
    ];
    if coupler.duration > 0.0 && coupler.frequency != 0.0 {
        let samples = get_soft_square_samples(coupler)?
            .into_iter()
            .map(|sample| Complex64::new(sample, 0.0))
            .collect();
        flux_pulse.push(("samples".to_owned(), pairs(samples)));
    }
    Ok(object! {
        "edge_type" => "CompositeSquareEdge",
        "parent_element_name" => get_element_name(coupler.parent),
        "child_element_name" => get_element_name(coupler.child),
        "cz" => object! {
            "parent_phase_correction" => coupler.parent_phase.to_degrees(),
            "child_phase_correction" => coupler.child_phase.to_degrees(),
            "flux_pulse" => Doc::Map(flux_pulse),
        },
    })
}

/// Each published frame of the device's qubits, with its port and clock
fn frames(config: &BackendConfig, ahead: &BTreeSet<i64>) -> Result<Doc, DeviceError> {
    let qubit_ids = config.device_config.qubit_numbers();
    let mut frames = Vec::new();
    for (name, frequency) in get_frame_frequencies(config)? {
        let frame = Frame::from_name(&name)
            .ok_or_else(|| DeviceError::Value(format!("{name} is not a frame's name")))?;
        if !frame.qubit_ids.iter().all(|id| qubit_ids.contains(id)) {
            continue;
        }
        let elements: Vec<String> = frame
            .qubit_ids
            .iter()
            .map(|&id| get_element_name(id))
            .collect();
        use bcc_config::device_parameters::FrameKind::{Coupler, Drive, Readout};
        let (port, clock) = match frame.kind {
            Drive => (format!("{}:mw", elements[0]), format!("{}.01", elements[0])),
            Readout => (
                format!("{}:res", elements[0]),
                format!("{}.ro", elements[0]),
            ),
            Coupler => {
                let coupler = elements.join("_");
                (format!("{coupler}:fl"), format!("{coupler}.cz"))
            }
        };
        let negates_phase = frame.kind == Drive && ahead.contains(&frame.qubit_ids[0]);
        frames.push((
            name,
            object! {
                "port" => port,
                "clock" => clock,
                "frequency" => frequency,
                "elements" => elements.into_iter().map(Doc::from).collect::<Vec<Doc>>(),
                "negates_phase" => negates_phase,
            },
        ));
    }
    Ok(Doc::Map(frames))
}

fn names(qubit_ids: &[i64]) -> Vec<Doc> {
    qubit_ids
        .iter()
        .map(|&id| get_element_name(id).into())
        .collect()
}

/// Samples as the device configuration writes them: a number, or a [real, imaginary] pair
fn pairs(samples: Vec<Complex64>) -> Doc {
    Doc::List(
        samples
            .into_iter()
            .map(|sample| {
                if sample.im == 0.0 {
                    sample.re.into()
                } else {
                    Doc::List(vec![sample.re.into(), sample.im.into()])
                }
            })
            .collect(),
    )
}
