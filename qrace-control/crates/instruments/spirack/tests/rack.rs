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

//! What a rack does for each call, against an emulated rack in memory.

mod utils;

use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::thread;
use std::time::{Duration, Instant};

use qrace_control_emulator::spirack::{DacState, POWER_UP_CODE, RackConfig};
use qrace_control_error::ErrorKind;
use qrace_control_spirack::{ModuleType, Ramp, RampControl, Span, SpiRack};
use utils::{D5A, EMPTY, MemoryRack, S4G, assert_close};

const MAX_CODE: u32 = (1 << 18) - 1;

#[test]
fn connecting_unlocks_the_rack_and_asks_for_its_version() {
    let memory = MemoryRack::new();
    assert!(memory.is_locked());

    let mut rack = SpiRack::from_stream(Box::new(memory.get_stream())).expect("the rack answers");

    assert!(!memory.is_locked());
    assert_eq!(memory.take_written(), [b"u".to_vec(), b"v".to_vec()]);
    assert_eq!(rack.get_firmware_version().as_deref(), Ok("v1.0"));
    assert!(rack.get_modules().is_empty());
}

#[test]
fn the_controller_reports_its_temperature_and_batteries() {
    let config = RackConfig {
        temperature: -12.25,
        battery_voltages: [6.5, -5.75],
        firmware_version: "v1.6 - May 10 2019 - mt".to_owned(),
        ..RackConfig::default()
    };
    let mut rack = MemoryRack::from_config(&config).connect();

    assert_eq!(rack.get_temperature(), Ok(-12.25));
    let [positive, negative] = rack.get_battery_voltages().expect("the voltages");
    // The converter has 12 bits over about 7 V.
    assert!((positive - 6.5).abs() < 2e-3, "{positive}");
    assert!((negative + 5.75).abs() < 2e-3, "{negative}");
    assert_eq!(
        rack.get_firmware_version().as_deref(),
        Ok("v1.6 - May 10 2019 - mt")
    );
}

#[test]
fn a_current_and_a_voltage_are_set_and_read_back() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();

    rack.set_current(S4G, 1, 12.5e-3).expect("a current");
    rack.set_voltage(D5A, 9, -1.0).expect("a voltage");

    assert_close(rack.get_current(S4G, 1).expect("a current"), 12.5e-3);
    assert_close(rack.get_voltage(D5A, 9).expect("a voltage"), -1.0);
    // -50 mA to 50 mA and -4 V to 4 V, each over 2^18 codes.
    assert_eq!(memory.get_dac(S4G, 1).code, 5 << 15);
    assert_eq!(memory.get_dac(D5A, 9).code, 3 << 15);
    // Nothing else moved.
    for dac in [0, 2, 3] {
        assert_eq!(memory.get_dac(S4G, dac).code, POWER_UP_CODE);
    }
    assert_eq!(rack.get_span(S4G, 1), Ok(Span::RangeMaxBi));
    assert_eq!(rack.get_span(D5A, 9), Ok(Span::Range4VBi));
    assert_eq!(rack.get_stepsize(S4G, 1), Ok(100e-3 / 262_144.0));
    assert_eq!(rack.get_stepsize(D5A, 9), Ok(8.0 / 262_144.0));
    assert_eq!(
        rack.get_modules(),
        BTreeMap::from([(S4G, ModuleType::S4g), (D5A, ModuleType::D5a)])
    );
}

#[test]
fn what_a_dac_was_left_at_is_read_and_not_changed_when_its_module_is_added() {
    let memory = MemoryRack::new();
    let left = DacState {
        span: 4,
        code: 1 << 16,
    };
    memory.set_dac(S4G, 3, left);
    memory.set_dac(D5A, 0, left);

    let mut rack = memory.connect_with_modules();

    assert_eq!(rack.get_span(S4G, 3), Ok(Span::RangeMinBi));
    assert_close(rack.get_current(S4G, 3).expect("a current"), -12.5e-3);
    assert_eq!(rack.get_span(D5A, 0), Ok(Span::Range2VBi));
    assert_close(rack.get_voltage(D5A, 0).expect("a voltage"), -1.0);
    assert_eq!(memory.get_dac(S4G, 3), left);
    assert_eq!(memory.get_dac(D5A, 0), left);
}

#[test]
fn a_value_outside_the_span_is_refused_and_nothing_is_written() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();
    rack.set_span(D5A, 2, Span::Range2VBi).expect("a span");

    let cases = [
        rack.set_current(S4G, 0, 50.1e-3),
        rack.set_current(S4G, 0, -0.051),
        rack.set_current(S4G, 0, f64::NAN),
        rack.set_current(S4G, 0, f64::INFINITY),
        rack.set_voltage(D5A, 0, 4.001),
        rack.set_voltage(D5A, 2, 2.5),
    ];

    for result in &cases {
        let error = result.clone().expect_err("it is outside the span");
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    }
    assert_eq!(
        cases[0].clone().unwrap_err().to_string(),
        "invalid input: 0.0501 A is outside the span of dac 0 of module 2, 'range_max_bi', which \
         is -0.05 A to 0.05 A"
    );
    assert_eq!(
        cases[5].clone().unwrap_err().to_string(),
        "invalid input: 2.5 V is outside the span of dac 2 of module 4, 'range_2V_bi', which is \
         -2 V to 2 V"
    );
    assert_eq!(memory.get_dac(S4G, 0).code, POWER_UP_CODE);
    assert_eq!(memory.get_dac(D5A, 0).code, POWER_UP_CODE);
}

#[test]
fn the_ends_of_a_span_are_allowed() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();

    rack.set_current(S4G, 0, 50e-3).expect("the top");
    rack.set_current(S4G, 1, -50e-3).expect("the bottom");
    rack.set_voltage(D5A, 0, 4.0).expect("the top");
    rack.set_voltage(D5A, 1, -4.0).expect("the bottom");

    assert_eq!(memory.get_dac(S4G, 0).code, MAX_CODE);
    assert_eq!(memory.get_dac(S4G, 1).code, 0);
    assert_eq!(memory.get_dac(D5A, 0).code, MAX_CODE);
    assert_eq!(memory.get_dac(D5A, 1).code, 0);
    // The top of a span is its last code, one step below.
    let step = rack.get_stepsize(S4G, 0).expect("a step");
    assert_close(rack.get_current(S4G, 0).expect("a current"), 50e-3 - step);
}

#[test]
fn a_dac_that_is_not_there_is_refused() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();

    let cases = [
        (
            rack.set_current(EMPTY, 0, 0.0),
            "no module was added at address 7; add it with 'add_spi_module'",
        ),
        (
            rack.set_current(S4G, 4, 0.0),
            "an S4g has dacs 0 to 3, not 4",
        ),
        (
            rack.set_voltage(D5A, 16, 0.0),
            "a D5a has dacs 0 to 15, not 16",
        ),
        (
            rack.set_voltage(S4G, 0, 0.0),
            "module 2 is an S4g, which outputs currents, not voltages",
        ),
        (
            rack.get_current(D5A, 0).map(|_| ()),
            "module 4 is a D5a, which outputs voltages, not currents",
        ),
        (
            rack.get_span(S4G, 9).map(|_| ()),
            "an S4g has dacs 0 to 3, not 9",
        ),
        (
            rack.get_stepsize(EMPTY, 0).map(|_| ()),
            "no module was added at address 7; add it with 'add_spi_module'",
        ),
        (
            rack.set_ramp(D5A, 20, None),
            "a D5a has dacs 0 to 15, not 20",
        ),
        (
            rack.get_ramp(1, 0).map(|_| ()),
            "no module was added at address 1; add it with 'add_spi_module'",
        ),
        (
            rack.add_spi_module(0, ModuleType::S4g),
            "a module is at address 1 to 15, not 0",
        ),
        (
            rack.add_spi_module(16, ModuleType::D5a),
            "a module is at address 1 to 15, not 16",
        ),
        (
            rack.add_spi_module(S4G, ModuleType::D5a),
            "module 2 was already added, as an S4g",
        ),
    ];

    for (result, message) in cases {
        let error = result.expect_err(message);
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
        assert_eq!(error.message, message);
    }
    assert!(memory.take_written().is_empty());
}

#[test]
fn a_span_changes_together_with_the_code_that_keeps_the_value() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();
    rack.set_current(S4G, 0, 10e-3).expect("a current");
    rack.set_voltage(D5A, 5, 1.5).expect("a voltage");
    memory.take_written();

    rack.set_span(S4G, 0, Span::RangeMaxUni).expect("a span");
    let written = memory.take_written();
    rack.set_span(D5A, 5, Span::Range8VBi).expect("a span");

    // 10 mA was code 157286 of -50 mA to 50 mA, a little below it. That value is code
    // 2 * (157286 - 131072) of 0 to 50 mA, which has steps half the size.
    assert_eq!(
        memory.get_dac(S4G, 0),
        DacState {
            span: 0,
            code: 52_428
        }
    );
    // 1.5 V is 9.5 sixteenths of -8 V to 8 V.
    assert_eq!(
        memory.get_dac(D5A, 5),
        DacState {
            span: 3,
            code: 19 << 13
        }
    );
    let step = rack.get_stepsize(S4G, 0).expect("a step");
    assert!((rack.get_current(S4G, 0).expect("a current") - 10e-3).abs() < step);
    assert_close(rack.get_voltage(D5A, 5).expect("a voltage"), 1.5);
    assert_eq!(rack.get_span(S4G, 0), Ok(Span::RangeMaxUni));
    // After reading what the DAC outputs: the span, then the code, then one update of both.
    let words: Vec<u8> = written
        .iter()
        .filter(|bytes| bytes[0] == b'w')
        .map(|bytes| bytes[1] >> 4)
        .collect();
    assert_eq!(words, [0b0010, 0b0011, 0b0100]);
}

#[test]
fn a_span_that_does_not_hold_the_value_or_is_of_another_module_is_refused() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();
    rack.set_current(S4G, 0, -10e-3).expect("a current");
    rack.set_voltage(D5A, 0, 3.0).expect("a voltage");
    let before = (memory.get_dac(S4G, 0), memory.get_dac(D5A, 0));

    let outside = rack.set_span(S4G, 0, Span::RangeMaxUni).unwrap_err();
    let narrow = rack.set_span(D5A, 0, Span::Range2VBi).unwrap_err();
    let other = rack.set_span(S4G, 0, Span::Range4VBi).unwrap_err();

    assert_eq!(outside.kind, ErrorKind::InvalidInput);
    assert!(
        outside
            .message
            .starts_with("dac 0 of module 2 is at -0.0100")
            && outside.message.ends_with(
                "A, outside 'range_max_uni', which is 0 A to 0.05 A; set it to a value in that \
                 range first"
            ),
        "{outside}"
    );
    assert_eq!(
        narrow.message,
        "dac 0 of module 4 is at 3 V, outside 'range_2V_bi', which is -2 V to 2 V; set it to a \
         value in that range first"
    );
    assert_eq!(
        other.message,
        "'range_4V_bi' is a span of a D5a; module 2 is an S4g, which has range_max_uni, \
         range_max_bi, range_min_bi"
    );
    assert_eq!((memory.get_dac(S4G, 0), memory.get_dac(D5A, 0)), before);
}

#[test]
fn a_ramp_steps_to_the_value_and_takes_its_time() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();
    let ramp = Ramp {
        rate: 0.1,
        max_step: 1e-3,
    };
    rack.set_ramp(S4G, 2, Some(ramp)).expect("a ramp");
    memory.take_written();

    let start = Instant::now();
    rack.set_current(S4G, 2, 4.5e-3).expect("a current");
    let elapsed = start.elapsed();

    // 4.5 mA in steps of at most 1 mA is five steps; at 0.1 A/s it takes 45 ms.
    let codes: Vec<u32> = memory
        .take_written()
        .iter()
        .filter(|bytes| bytes[0] == b'w')
        .map(|bytes| u32::from_be_bytes([0, bytes[2], bytes[3], bytes[4]]) >> 6)
        .collect();
    assert_eq!(codes.len(), 5);
    assert!(codes.is_sorted(), "{codes:?}");
    let steps: Vec<u32> = codes.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!(
        steps.iter().all(|step| step.abs_diff(steps[0]) <= 1),
        "{steps:?}"
    );
    assert_eq!(codes[4], memory.get_dac(S4G, 2).code);
    let step = rack.get_stepsize(S4G, 2).expect("a step");
    assert!((rack.get_current(S4G, 2).expect("a current") - 4.5e-3).abs() < step);
    assert!(elapsed >= Duration::from_millis(45), "{elapsed:?}");
    assert!(elapsed < Duration::from_secs(2), "{elapsed:?}");
    assert_eq!(rack.get_ramp(S4G, 2), Ok(Some(ramp)));
    assert_eq!(rack.get_ramp(S4G, 0), Ok(None));
}

#[test]
fn a_ramp_goes_down_too_and_is_taken_off_again() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();
    let ramp = Ramp {
        rate: 100.0,
        max_step: 0.5,
    };
    rack.set_ramp(D5A, 3, Some(ramp)).expect("a ramp");
    memory.take_written();

    rack.set_voltage(D5A, 3, -2.0).expect("a voltage");
    let ramped = count_writes(&memory);
    rack.set_voltage(D5A, 3, -2.0).expect("the same voltage");
    let unchanged = count_writes(&memory);
    rack.set_ramp(D5A, 3, None).expect("no ramp");
    rack.set_voltage(D5A, 3, 3.0).expect("a voltage");
    let at_once = count_writes(&memory);

    assert_eq!((ramped, unchanged, at_once), (4, 1, 1));
    assert_close(rack.get_voltage(D5A, 3).expect("a voltage"), 3.0);
}

#[test]
fn a_ramp_needs_a_rate_and_a_step_above_zero() {
    let mut rack = MemoryRack::new().connect_with_modules();

    for (rate, max_step, name) in [
        (0.0, 1e-3, "rate"),
        (-1.0, 1e-3, "rate"),
        (f64::NAN, 1e-3, "rate"),
        (1.0, 0.0, "max_step"),
        (1.0, f64::INFINITY, "max_step"),
    ] {
        let error = rack
            .set_ramp(S4G, 0, Some(Ramp { rate, max_step }))
            .unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert!(error.message.contains(name), "{error}");
    }
    assert_eq!(rack.get_ramp(S4G, 0), Ok(None));
}

#[test]
fn every_dac_goes_to_zero() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();
    rack.set_current(S4G, 3, -20e-3).expect("a current");
    rack.set_voltage(D5A, 15, 3.5).expect("a voltage");
    rack.set_voltage(D5A, 7, 1.0).expect("a voltage");
    rack.set_span(D5A, 7, Span::Range4VUni).expect("a span");

    rack.set_dacs_zero().expect("zero");

    for dac in 0..4 {
        assert_eq!(rack.get_current(S4G, dac), Ok(0.0));
    }
    for dac in 0..16 {
        assert_eq!(rack.get_voltage(D5A, dac), Ok(0.0));
    }
    // Zero is the bottom of a span that starts there, and its spans stay as they were.
    assert_eq!(memory.get_dac(D5A, 7), DacState { span: 0, code: 0 });
}

#[test]
fn an_address_with_nothing_at_it_reads_as_zeros() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect();

    // A rack cannot tell: zeros are what an S4g at the bottom of 'range_max_uni' answers.
    rack.add_spi_module(EMPTY, ModuleType::S4g).expect("zeros");

    assert_eq!(rack.get_span(EMPTY, 0), Ok(Span::RangeMaxUni));
    assert_eq!(rack.get_current(EMPTY, 0), Ok(0.0));
}

#[test]
fn a_set_that_does_not_read_back_is_a_protocol_error() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect();
    rack.add_spi_module(EMPTY, ModuleType::S4g).expect("zeros");

    let error = rack.set_current(EMPTY, 0, 1e-3).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Protocol, "{error}");
    assert!(
        error.message.ends_with("is an S4g at address 7?"),
        "{error}"
    );
    let error = rack.set_span(EMPTY, 0, Span::RangeMaxBi).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Protocol, "{error}");
    // With a ramp too, which ends with the same check.
    let ramp = Ramp {
        rate: 1.0,
        max_step: 1e-3,
    };
    rack.set_ramp(EMPTY, 0, Some(ramp)).expect("a ramp");
    let error = rack.set_current(EMPTY, 0, 1e-3).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Protocol, "{error}");
}

#[test]
fn a_ramp_that_could_take_more_than_a_day_is_refused() {
    let mut rack = MemoryRack::new().connect_with_modules();
    let get_ramp = |rate: f64| Ramp {
        rate,
        max_step: 1e-3,
    };

    // The widest span of an S4g is 0.1 A and that of a D5a is 16 V: a day at 1.16 µA/s and
    // at 185 µV/s.
    for (module, rate) in [(S4G, 1e-20), (S4G, 1.1e-6), (D5A, 1e-300), (D5A, 1.8e-4)] {
        let error = rack.set_ramp(module, 0, Some(get_ramp(rate))).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
        assert!(error.message.contains("more than a day"), "{error}");
        assert_eq!(rack.get_ramp(module, 0), Ok(None));
    }
    rack.set_ramp(S4G, 0, Some(get_ramp(1.2e-6)))
        .expect("a ramp");
    rack.set_ramp(D5A, 0, Some(get_ramp(1.9e-4)))
        .expect("a ramp");
}

/// Stops the ramp of a rack once one is under way, from another thread, and returns how long
/// that took to come.
fn stop_when_ramping(control: &RampControl) -> thread::JoinHandle<Duration> {
    let control = control.clone();
    thread::spawn(move || {
        let begin = Instant::now();
        while !control.is_ramping() && begin.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(1));
        }
        // Into the ramp, so that it has taken steps.
        thread::sleep(Duration::from_millis(60));
        control.stop();
        begin.elapsed()
    })
}

#[test]
fn a_ramp_is_stopped_from_another_thread_and_leaves_the_dac_where_it_is() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();
    // 40 mA at 20 mA a second: two seconds, in steps of 0.1 mA every 5 ms.
    let ramp = Ramp {
        rate: 20e-3,
        max_step: 1e-4,
    };
    rack.set_ramp(S4G, 0, Some(ramp)).expect("a ramp");
    let control = rack.get_ramp_control();
    assert!(!control.is_ramping());
    // A stop with no ramp under way does not stop the next one.
    control.stop();
    let stopper = stop_when_ramping(&control);

    let begin = Instant::now();
    let error = rack.set_current(S4G, 0, 40e-3).unwrap_err();

    let elapsed = begin.elapsed();
    stopper.join().expect("the thread that stops");
    assert_eq!(error.kind, ErrorKind::Stopped, "{error}");
    assert!(
        error
            .message
            .starts_with("the ramp of dac 0 of module 2 to 0.04 A was stopped; the DAC is at 0.00"),
        "{error}"
    );
    // Stopped at once, not at the next step or at the end.
    assert!(elapsed < Duration::from_millis(500), "{elapsed:?}");
    assert!(!control.is_ramping());
    let reached = rack.get_current(S4G, 0).expect("a current");
    assert!(reached > 0.0 && reached < 10e-3, "{reached}");
    assert!(error.message.contains(&format!("{reached} A")), "{error}");

    // The rack is as usable as before: the next ramp is not stopped by the last stop.
    rack.set_ramp(S4G, 0, Some(Ramp { rate: 1.0, ..ramp }))
        .expect("a ramp");
    rack.set_current(S4G, 0, 0.0).expect("a ramp to the end");
    assert_eq!(rack.get_current(S4G, 0), Ok(0.0));
}

#[test]
fn setting_every_dac_to_zero_is_stopped_as_a_whole() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();
    for dac in 0..4 {
        rack.set_current(S4G, dac, 37.5e-3).expect("a current");
    }
    rack.set_voltage(D5A, 3, 1.0).expect("a voltage");
    let before = rack.get_current(S4G, 2).expect("a current");
    let ramp = Ramp {
        rate: 20e-3,
        max_step: 1e-4,
    };
    rack.set_ramp(S4G, 1, Some(ramp)).expect("a ramp");
    let control = rack.get_ramp_control();
    let stopper = stop_when_ramping(&control);

    let error = rack.set_dacs_zero().unwrap_err();

    stopper.join().expect("the thread that stops");
    assert_eq!(error.kind, ErrorKind::Stopped, "{error}");
    assert!(!control.is_ramping());
    // The DAC before the one that ramps is at zero, that one is part of the way, and those
    // after it are as they were.
    assert_eq!(rack.get_current(S4G, 0), Ok(0.0));
    let reached = rack.get_current(S4G, 1).expect("a current");
    assert!(reached > 30e-3 && reached < before, "{reached}");
    assert_eq!(rack.get_current(S4G, 2), Ok(before));
    assert_close(rack.get_voltage(D5A, 3).expect("a voltage"), 1.0);

    rack.set_ramp(S4G, 1, None).expect("no ramp");
    rack.set_dacs_zero().expect("zeros");
    assert_eq!(rack.get_current(S4G, 2), Ok(0.0));
    assert_eq!(rack.get_voltage(D5A, 3), Ok(0.0));
}

#[test]
fn a_ramp_to_the_step_a_dac_is_on_returns_at_once() {
    let memory = MemoryRack::new();
    let mut rack = memory.connect_with_modules();
    rack.set_current(S4G, 0, 5e-3).expect("a current");
    // Slow enough that the part of a step between 5 mA and the step below it would take
    // a tenth of a second.
    let ramp = Ramp {
        rate: 2e-6,
        max_step: 1e-3,
    };
    rack.set_ramp(S4G, 0, Some(ramp)).expect("a ramp");

    let start = Instant::now();
    rack.set_current(S4G, 0, 5e-3).expect("a current");

    assert!(
        start.elapsed() < Duration::from_millis(50),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn a_ramp_of_many_steps_takes_the_time_of_its_rate() {
    let mut rack = MemoryRack::new().connect_with_modules();
    let ramp = Ramp {
        rate: 20e-3,
        max_step: 10e-6,
    };
    rack.set_ramp(S4G, 1, Some(ramp)).expect("a ramp");

    // 4 mA at 20 mA/s is 200 ms, in 400 steps: what a step takes must not add up.
    let start = Instant::now();
    rack.set_current(S4G, 1, 4e-3).expect("a current");
    let elapsed = start.elapsed();

    assert!(elapsed >= Duration::from_millis(200), "{elapsed:?}");
    assert!(elapsed < Duration::from_millis(260), "{elapsed:?}");
}

#[test]
fn a_module_that_answers_with_a_span_it_does_not_have_is_refused() {
    let memory = MemoryRack::new();
    // Number 3 is -8 V to 8 V on a D5a; an S4g has no such span. Dac 3 of a D5a is on the
    // chip where an S4g has its dac 2.
    memory.set_dac(
        D5A,
        3,
        DacState {
            span: 3,
            code: POWER_UP_CODE,
        },
    );
    let mut rack = memory.connect();

    let error = rack.add_spi_module(D5A, ModuleType::S4g).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Protocol);
    assert_eq!(
        error.message,
        "dac 2 of module 4 answers that its span is number 3, which an S4g does not have; is the \
         module at address 4 an S4g?"
    );
    assert!(rack.get_modules().is_empty());
    rack.add_spi_module(D5A, ModuleType::D5a).expect("a D5a");
}

#[test]
fn what_does_not_answer_as_a_rack_is_refused() {
    let silent = SpiRack::from_stream(Box::new(Scripted::new(b""))).err();
    let endless = SpiRack::from_stream(Box::new(Scripted::new(&[b'x'; 400]))).err();
    let binary = SpiRack::from_stream(Box::new(Scripted::new(&[0xff, 0xfe, b'\n']))).err();
    let closed = SpiRack::from_stream(Box::new(io::Cursor::new(Vec::new()))).err();

    let kinds = [silent, endless, binary, closed].map(|error| error.map(|error| error.kind));
    assert_eq!(
        kinds,
        [
            Some(ErrorKind::Timeout),
            Some(ErrorKind::Protocol),
            Some(ErrorKind::Protocol),
            Some(ErrorKind::Connection),
        ]
    );
}

#[test]
fn an_answer_that_comes_a_byte_at_a_time_is_read_whole() {
    let mut rack = SpiRack::from_stream(Box::new(Scripted::new(b"v1.0\r\nv2.3\n\x03\x20")))
        .expect("a version");

    assert_eq!(rack.get_firmware_version().as_deref(), Ok("v2.3"));
    assert_eq!(rack.get_temperature(), Ok(25.0));
    assert_eq!(
        rack.get_temperature().map_err(|error| error.kind),
        Err(ErrorKind::Timeout)
    );
}

fn count_writes(memory: &MemoryRack) -> usize {
    memory
        .take_written()
        .iter()
        .filter(|bytes| bytes[0] == b'w')
        .count()
}

/// A stream that answers with fixed bytes, one for each read, and then times out.
struct Scripted {
    answer: Vec<u8>,
    position: usize,
}

impl Scripted {
    fn new(answer: &[u8]) -> Self {
        Self {
            answer: answer.to_vec(),
            position: 0,
        }
    }
}

impl Read for Scripted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let Some(&byte) = self.answer.get(self.position) else {
            return Err(io::Error::from(io::ErrorKind::TimedOut));
        };
        buffer[0] = byte;
        self.position += 1;
        Ok(1)
    }
}

impl Write for Scripted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
