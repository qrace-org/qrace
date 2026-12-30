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

//! Reading a device configuration from the files qblox-scheduler writes.

use qrace_control::ErrorKind;
use qrace_control::schedule::QuantumDevice;
use qrace_control::schedule::device::{DeviceElement, Edge, SchedulingStrategy};

const JSON: &str = include_str!("../../../../../tests/reference/devices/one_qubit.json");
const YAML: &str = include_str!("../../../../../tests/reference/devices/one_qubit.yaml");
const TWO_QUBITS: &str = include_str!("../../../../../tests/reference/devices/two_qubits.json");

fn get_element<'a>(
    device: &'a QuantumDevice,
    name: &str,
) -> &'a qrace_control::schedule::device::BasicTransmonElement {
    let DeviceElement::BasicTransmonElement(element) = &device.elements[name];
    element
}

#[test]
fn a_device_is_read_from_the_json_qblox_scheduler_writes() {
    // The file has a bare NaN, which JSON does not allow, where a frequency is not set.
    assert!(JSON.contains("\"f12\": NaN"));

    let device = QuantumDevice::from_json(JSON).unwrap();

    assert_eq!(device.name, "one_qubit");
    assert_eq!(device.scheduling_strategy, SchedulingStrategy::Asap);
    assert_eq!(device.cfg_sched_repetitions, Some(1024));
    assert_eq!(device.hardware_config, None);
    let element = get_element(&device, "q0");
    assert_eq!(element.name.as_deref(), Some("q0"));
    assert_eq!(element.reset.duration, Some(2e-4));
    assert_eq!(element.rxy.amp180, Some(0.1));
    assert_eq!(element.rxy.beta, Some(1.25e-10));
    assert_eq!(element.rxy.duration, Some(4e-8));
    assert_eq!(element.measure.pulse_type, "SquarePulse");
    assert_eq!(element.measure.pulse_amp, Some(0.05));
    assert_eq!(element.measure.acq_label, "0");
    assert_eq!(element.measure.acq_delay, Some(2e-7));
    assert_eq!(element.measure.integration_time, Some(1.9e-6));
    assert!(element.measure.reset_clock_phase);
    assert!(element.measure.acq_weights_a.is_empty());
    assert_eq!(element.ports.microwave.as_deref(), Some("q0:mw"));
    assert_eq!(element.ports.readout.as_deref(), Some("q0:res"));
    assert_eq!(element.clock_freqs.f01, Some(5.1e9));
    assert_eq!(element.clock_freqs.f12, None);
    assert_eq!(element.clock_freqs.readout, Some(7.6e9));
}

#[test]
fn the_same_device_in_yaml_reads_the_same() {
    // The file has the tags qblox-scheduler writes, and `.nan` where a frequency is not set.
    assert!(YAML.starts_with("!QuantumDevice") && YAML.contains("!numpy.ndarray"));
    let from_json = QuantumDevice::from_json(JSON).unwrap();

    assert_eq!(QuantumDevice::from_yaml(YAML).unwrap(), from_json);
    assert_eq!(QuantumDevice::from_json_or_yaml(YAML).unwrap(), from_json);
    assert_eq!(QuantumDevice::from_json_or_yaml(JSON).unwrap(), from_json);
}

#[test]
fn a_device_with_two_qubits_and_an_edge_is_read() {
    let device = QuantumDevice::from_json(TWO_QUBITS).unwrap();

    assert_eq!(device.elements.keys().collect::<Vec<_>>(), ["q0", "q1"]);
    assert_eq!(get_element(&device, "q1").measure.acq_label, "1");
    let Edge::CompositeSquareEdge(edge) = &device.edges["q0_q1"];
    assert_eq!(edge.parent_element_name, "q0");
    assert_eq!(edge.child_element_name, "q1");
    assert_eq!(edge.cz.square_amp, Some(0.1));
    assert_eq!(edge.cz.child_phase_correction, Some(11.0));
}

#[test]
fn weights_are_read_from_base64_and_from_lists() {
    // numpy.array([0.0, 1.5, -2.0]), as qblox-scheduler writes it to JSON and to YAML.
    let empty = r#""acq_weights_a": {
          "data": "",
          "shape": [
            0
          ],
          "dtype": "float64"
        }"#;
    assert!(JSON.contains(empty));
    let base64 = r#""acq_weights_a": {"data": "AAAAAAAAAAAAAAAAAAD4PwAAAAAAAADA", "shape": [3], "dtype": "float64"}"#;
    let list = r#""acq_weights_a": [0, 1.5, -2]"#;
    let yaml_empty = "acq_weights_a: !numpy.ndarray\n        dtype: float64\n        shape: [0]\n        data: []";
    assert!(YAML.contains(yaml_empty));
    let yaml = "acq_weights_a: !numpy.ndarray\n        dtype: float64\n        shape: [3]\n        data: [0.0, 1.5, -2.0]";

    for device in [
        QuantumDevice::from_json(&JSON.replace(empty, base64)).unwrap(),
        QuantumDevice::from_json(&JSON.replace(empty, list)).unwrap(),
        QuantumDevice::from_yaml(&YAML.replace(yaml_empty, yaml)).unwrap(),
    ] {
        assert_eq!(
            get_element(&device, "q0").measure.acq_weights_a,
            [0.0, 1.5, -2.0]
        );
    }

    for wrong in [
        base64.replace("float64", "float32"),
        base64.replace("[3]", "[1, 3]"),
        base64.replace("AAAAAAAAAAAAAAAAAAD4PwAAAAAAAADA", "AAAA"),
        base64.replace("AAAAAAAAAAAAAAAAAAD4PwAAAAAAAADA", "****"),
    ] {
        let error = QuantumDevice::from_json(&JSON.replace(empty, &wrong)).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{wrong}");
    }
}

#[test]
fn a_device_with_little_in_it_is_read() {
    let device = QuantumDevice::from_json(
        r#"{"elements": {"q0": {"element_type": "BasicTransmonElement",
            "rxy": {"amp180": 0.2}, "measure": {"acq_label": "m"}}}}"#,
    )
    .unwrap();

    let element = get_element(&device, "q0");
    assert_eq!(element.rxy.amp180, Some(0.2));
    assert_eq!(element.rxy.duration, None);
    assert_eq!(element.measure.acq_label, "m");
    assert!(element.measure.reset_clock_phase);
    assert_eq!(element.ports.microwave, None);
    assert!(device.edges.is_empty());
}

#[test]
fn nan_inside_text_is_left_alone() {
    let device = QuantumDevice::from_json(&JSON.replace("one_qubit", "NaN \\\" NaN")).unwrap();

    assert_eq!(device.name, "NaN \" NaN");
    assert_eq!(get_element(&device, "q0").clock_freqs.f12, None);
}

#[test]
fn a_device_that_cannot_be_used_is_refused() {
    for (from, to, kind, part) in [
        (
            "BasicTransmonElement",
            "FluxoniumElement",
            ErrorKind::InvalidInput,
            "FluxoniumElement",
        ),
        (
            "\"amp180\": 0.1",
            "\"amp180\": \"0.1\"",
            ErrorKind::InvalidInput,
            "0.1",
        ),
        (
            "\"amp180\": 0.1",
            "\"amp181\": 0.1",
            ErrorKind::InvalidInput,
            "amp181",
        ),
        (
            "\"edges\": {}",
            "\"edgess\": {}",
            ErrorKind::InvalidInput,
            "edgess",
        ),
        (
            "\"name\": \"q0\"",
            "\"name\": \"q1\"",
            ErrorKind::InvalidInput,
            "'q1' under 'q0'",
        ),
        (
            "\"asap\"",
            "\"sideways\"",
            ErrorKind::InvalidInput,
            "sideways",
        ),
        (
            "\"name\": \"one_qubit\"",
            "\"deserialization_type\": \"QuantumDevice\"",
            ErrorKind::Unsupported,
            "migrate-configs",
        ),
    ] {
        assert!(JSON.contains(from), "the device file has no {from}");

        let error = QuantumDevice::from_json(&JSON.replace(from, to)).unwrap_err();

        assert_eq!(error.kind, kind, "{error}");
        assert!(error.message.contains(part), "no '{part}' in: {error}");
    }
    assert_eq!(
        QuantumDevice::from_yaml("elements: [").unwrap_err().kind,
        ErrorKind::InvalidInput
    );
    assert_eq!(
        QuantumDevice::from_json("{").unwrap_err().kind,
        ErrorKind::InvalidInput
    );
}

#[test]
fn weights_that_are_null_are_not_set() {
    let minimal = |weights: &str| {
        format!(
            r#"{{"elements": {{"q0": {{"element_type": "BasicTransmonElement",
                "measure": {{{weights}}}}}}}}}"#
        )
    };
    for weights in [
        r#""acq_weights_a": null"#,
        r#""acq_weights_b": null"#,
        r#""acq_weights_a": null, "acq_weights_b": NaN"#,
    ] {
        let device = QuantumDevice::from_json(&minimal(weights)).unwrap();

        let element = get_element(&device, "q0");
        assert!(element.measure.acq_weights_a.is_empty(), "{weights}");
        assert!(element.measure.acq_weights_b.is_empty(), "{weights}");
    }
    let yaml = "elements:\n  q0: !BasicTransmonElement\n    measure:\n      acq_weights_a:\n      acq_weights_b: ~\n";
    let device = QuantumDevice::from_yaml(yaml).unwrap();
    assert!(get_element(&device, "q0").measure.acq_weights_a.is_empty());

    let error = QuantumDevice::from_json(&minimal(r#""acq_weights_a": "many""#)).unwrap_err();
    assert!(
        error
            .message
            .contains("an array that is a list of numbers, or 'data', 'shape' and 'dtype'"),
        "{error}"
    );
}

#[test]
fn text_that_is_no_device_says_what_it_is_not() {
    let cases = [
        ("{{{ not: [valid", "the device configuration is not JSON: "),
        ("{\"elements\": {", "the device configuration is not JSON: "),
        ("elements: [", "the device configuration is not YAML: "),
        (
            "hello world",
            "it is YAML, but not a mapping with 'elements'",
        ),
        (
            "- 1\n- 2\n",
            "it is YAML, but not a mapping with 'elements'",
        ),
        ("", "it is YAML, but not a mapping with 'elements'"),
        (
            "{\"elements\": 3}",
            "the device configuration cannot be read: ",
        ),
        ("elements: 3", "the device configuration cannot be read: "),
    ];
    for (text, expected) in cases {
        let error = QuantumDevice::from_json_or_yaml(text).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{text}");
        assert!(error.message.contains(expected), "{text}: {error}");
    }
}
