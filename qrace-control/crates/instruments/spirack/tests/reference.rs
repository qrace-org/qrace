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

//! The bytes sent and the values returned are those of the Python reference.

mod utils;

use qrace_control_spirack::{ModuleType, Span, SpiRack};
use serde_json::{Value, json};
use utils::MemoryRack;

const REFERENCE: &str = include_str!("fixtures/reference.json");

/// The first byte of the command that selects a chip, in hexadecimal: `c`.
const SELECT: &str = "63";
/// The first byte of the command that reads from a chip, in hexadecimal: `r`.
const READ: &str = "72";

#[test]
fn every_operation_sends_what_the_reference_sends_and_returns_what_it_returns() {
    let operations: Vec<Value> = serde_json::from_str(REFERENCE).expect("the fixture is JSON");
    let memory = MemoryRack::new();
    let mut rack = memory.connect();

    let mut selected: Option<String> = None;

    assert!(operations.len() > 100);
    for (index, operation) in operations.iter().enumerate() {
        let name = operation["name"].as_str().expect("a name");
        let arguments = operation["arguments"].as_array().expect("arguments");
        let context = format!("operation {index}, {name}{arguments:?}");

        let result = run(&mut rack, name, arguments);

        let sent: Vec<String> = memory
            .take_written()
            .iter()
            .map(|bytes| get_hex(bytes))
            .collect();
        let expected: Vec<&str> = operation["sent"]
            .as_array()
            .expect("what was sent")
            .iter()
            .map(|bytes| bytes.as_str().expect("bytes"))
            .collect();
        // The reference keeps the span it last saw; this reads it, as something else may have
        // changed it.
        if name != "get_stepsize" {
            let mut ours = sent.iter().map(String::as_str).peekable();
            for bytes in expected {
                // A chip that is selected already is not selected again. It is after a set,
                // which ends by reading the DAC back, as the reference's does not.
                let is_selected = bytes.starts_with(SELECT) && selected.as_deref() == Some(bytes);
                if is_selected && ours.peek() != Some(&bytes) {
                    continue;
                }
                assert_eq!(ours.next(), Some(bytes), "{context}: {sent:?}");
                if bytes.starts_with(SELECT) {
                    selected = Some(bytes.to_owned());
                }
            }
            let read_back: Vec<&str> = ours.collect();
            if name == "set_current" || name == "set_voltage" {
                // It asks what the read a set starts with asks.
                let get_reads = |sent: &[&str]| -> Vec<String> {
                    let reads = sent.iter().filter(|bytes| bytes.starts_with(READ));
                    reads.map(|bytes| (*bytes).to_owned()).collect()
                };
                let all: Vec<&str> = sent.iter().map(String::as_str).collect();
                let asked = get_reads(&read_back);
                assert_eq!(asked.len(), 2, "{context}: {sent:?}");
                assert_eq!(asked, get_reads(&all)[..2], "{context}: {sent:?}");
                if let Some(select) = read_back
                    .iter()
                    .rev()
                    .find(|bytes| bytes.starts_with(SELECT))
                {
                    selected = Some((*select).to_owned());
                }
            } else {
                assert!(read_back.is_empty(), "{context}: {sent:?}");
            }
        }
        assert_eq!(result, operation["result"], "{context}");
    }
}

fn run(rack: &mut SpiRack, name: &str, arguments: &[Value]) -> Value {
    let address = |index: usize| arguments[index].as_u64().expect("a number") as u8;
    let number = |index: usize| arguments[index].as_f64().expect("a number");
    match name {
        "get_firmware_version" => json!(rack.get_firmware_version().expect(name)),
        "get_temperature" => json!(rack.get_temperature().expect(name)),
        "get_battery_voltages" => json!(rack.get_battery_voltages().expect(name)),
        "add_spi_module" => {
            let module_type = ModuleType::from_name(arguments[1].as_str().expect("a type"));
            rack.add_spi_module(address(0), module_type.expect("a type"))
                .expect(name);
            Value::Null
        }
        "set_current" => {
            rack.set_current(address(0), address(1), number(2))
                .expect(name);
            Value::Null
        }
        "set_voltage" => {
            rack.set_voltage(address(0), address(1), number(2))
                .expect(name);
            Value::Null
        }
        "get_current" => json!(rack.get_current(address(0), address(1)).expect(name)),
        "get_voltage" => json!(rack.get_voltage(address(0), address(1)).expect(name)),
        "get_stepsize" => json!(rack.get_stepsize(address(0), address(1)).expect(name)),
        "get_span" => {
            let span = rack.get_span(address(0), address(1)).expect(name);
            // The reference returns the number the DAC chip has for the span.
            let number = match span {
                Span::RangeMaxUni | Span::Range4VUni => 0,
                Span::Range8VUni => 1,
                Span::RangeMaxBi | Span::Range4VBi => 2,
                Span::Range8VBi => 3,
                Span::RangeMinBi | Span::Range2VBi => 4,
            };
            json!(number)
        }
        other => panic!("the fixture has an operation this test does not know: {other}"),
    }
}

fn get_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
