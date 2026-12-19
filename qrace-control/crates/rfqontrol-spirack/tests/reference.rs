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

//! The bytes sent and the values returned are those of the Python reference.

mod utils;

use rfqontrol_spirack::{ModuleType, Span, SpiRack};
use serde_json::{Value, json};
use utils::MemoryRack;

const REFERENCE: &str = include_str!("fixtures/reference.json");

#[test]
fn every_operation_sends_what_the_reference_sends_and_returns_what_it_returns() {
    let operations: Vec<Value> = serde_json::from_str(REFERENCE).expect("the fixture is JSON");
    let memory = MemoryRack::new();
    let mut rack = memory.connect();

    assert!(operations.len() > 100);
    for (index, operation) in operations.iter().enumerate() {
        let name = operation["name"].as_str().expect("a name");
        let arguments = operation["arguments"].as_array().expect("arguments");
        let context = format!("operation {index}, {name}{arguments:?}");

        let result = run(&mut rack, name, arguments);

        let sent: Vec<Value> = memory
            .take_written()
            .iter()
            .map(|bytes| json!(get_hex(bytes)))
            .collect();
        // The reference keeps the span it last saw; this reads it, as something else may have
        // changed it.
        if name != "get_stepsize" {
            assert_eq!(json!(sent), operation["sent"], "{context}");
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
