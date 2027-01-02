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

//! The samples that a pulse of a timed schedule plays.

use qrace_control::ErrorKind;
use qrace_control::qblox::get_pulse_samples;
use qrace_control::schedule::{Complex64, PulseOperation};
use serde_json::{Value, json};

fn get_operation(operation: Value) -> PulseOperation {
    serde_json::from_value(operation).unwrap()
}

#[test]
fn a_pulse_gives_a_sample_for_each_nanosecond_it_plays() {
    let square = get_operation(json!({"name": "SquarePulse", "amplitude": [0.3, 0.4],
        "duration": 4e-9, "port": "q0:mw", "clock": "q0.01"}));
    let drag = get_operation(json!({"name": "DRAGPulse", "amplitude": 0.5, "beta": 2e-9,
        "duration": 40e-9, "port": "q0:mw", "clock": "q0.01"}));
    let sampled = get_operation(json!({"name": "NumericalPulse", "samples": [0.1, 0.3, 0.3],
        "t_samples": [0, 2e-9, 3e-9], "amplitude": 0.5, "port": "q0:fl"}));

    let square = get_pulse_samples(&square).unwrap().unwrap();
    let drag = get_pulse_samples(&drag).unwrap().unwrap();
    let sampled = get_pulse_samples(&sampled).unwrap().unwrap();

    assert_eq!(square, [Complex64::new(0.3, 0.4); 4]);
    assert_eq!(drag.len(), 40);
    assert!((drag[20].re - 0.5).abs() < 1e-3, "{}", drag[20]);
    // The derivative of a Gaussian 5 ns wide, one width before its middle.
    let slope = 0.5 * (-0.5_f64).exp() / 5e-9;
    assert!(
        (drag[15].im.abs() - 2e-9 * slope).abs() < 1e-3,
        "{}",
        drag[15]
    );
    for (sample, expected) in sampled.iter().zip([0.05, 0.1, 0.15]) {
        assert!((sample - expected).norm() < 1e-12, "{sampled:?}");
    }
}

#[test]
fn an_operation_that_is_not_a_pulse_has_no_samples() {
    for operation in [
        json!({"name": "IdlePulse", "duration": 1e-6}),
        json!({"name": "SetClockFrequency", "clock": "q0.01", "frequency": 5e9}),
        json!({"name": "IQIntegration", "duration": 1e-6, "acq_label": "q0", "port": "q0:res",
               "clock": "q0.ro"}),
    ] {
        assert_eq!(get_pulse_samples(&get_operation(operation)).unwrap(), None);
    }
}

#[test]
fn a_pulse_of_a_part_of_a_nanosecond_has_no_samples_to_give() {
    let pulse = get_operation(json!({"name": "SquarePulse", "amplitude": 0.5,
        "duration": 4.5e-9, "port": "q0:mw", "clock": "q0.01"}));

    let error = get_pulse_samples(&pulse).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}
