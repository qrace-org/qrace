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

//! The SPI rack functions of the C ABI, against an emulated rack on a pseudo-terminal.

#![cfg(unix)]

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char};
use std::ptr;
use std::thread;
use std::time::{Duration, Instant};

use qrace_control_emulator::spirack::{DacState, ModuleType, RackConfig, RackEmulator};
use qrace_control_ffi::{
    QraceControlRampControl, QraceControlSpan, QraceControlSpiModule, QraceControlSpiModuleType,
    QraceControlSpiModules, QraceControlSpiRack, QraceControlStatus, qrace_control_free_string,
    qrace_control_last_error_message, qrace_control_ramp_control_free,
    qrace_control_ramp_control_is_ramping, qrace_control_ramp_control_stop,
    qrace_control_spi_rack_add_spi_module, qrace_control_spi_rack_clear_ramp,
    qrace_control_spi_rack_close, qrace_control_spi_rack_connect,
    qrace_control_spi_rack_get_battery_voltages, qrace_control_spi_rack_get_current,
    qrace_control_spi_rack_get_firmware_version, qrace_control_spi_rack_get_modules,
    qrace_control_spi_rack_get_ramp, qrace_control_spi_rack_get_ramp_control,
    qrace_control_spi_rack_get_span, qrace_control_spi_rack_get_stepsize,
    qrace_control_spi_rack_get_temperature, qrace_control_spi_rack_get_voltage,
    qrace_control_spi_rack_set_current, qrace_control_spi_rack_set_dacs_zero,
    qrace_control_spi_rack_set_ramp, qrace_control_spi_rack_set_span,
    qrace_control_spi_rack_set_voltage,
};

const S4G: u8 = 2;
const D5A: u8 = 4;
const S4G_TYPE: QraceControlSpiModuleType = QraceControlSpiModuleType::QRACE_CONTROL_SPI_S4G;
const D5A_TYPE: QraceControlSpiModuleType = QraceControlSpiModuleType::QRACE_CONTROL_SPI_D5A;
const TIMEOUT_MS: u32 = 5000;

/// An emulated rack and an open handle to it, with both modules added.
struct TestRack {
    emulator: RackEmulator,
    handle: *mut QraceControlSpiRack,
}

impl TestRack {
    fn new() -> Self {
        let config = RackConfig {
            modules: BTreeMap::from([(S4G, ModuleType::S4g), (D5A, ModuleType::D5a)]),
            ..RackConfig::default()
        };
        let emulator = RackEmulator::start(&config).expect("a pseudo-terminal");
        let (status, handle) = connect(emulator.get_port());
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        for (address, module_type) in [(S4G, S4G_TYPE), (D5A, D5A_TYPE)] {
            // SAFETY: the handle is open.
            let status =
                unsafe { qrace_control_spi_rack_add_spi_module(handle, address, module_type) };
            assert_eq!(
                status,
                QraceControlStatus::QRACE_CONTROL_OK,
                "{}",
                get_last_error()
            );
        }
        Self { emulator, handle }
    }
}

impl Drop for TestRack {
    fn drop(&mut self) {
        // SAFETY: the handle is open and is closed exactly once.
        unsafe { qrace_control_spi_rack_close(self.handle) };
    }
}

fn connect(port: &str) -> (QraceControlStatus, *mut QraceControlSpiRack) {
    let port = CString::new(port).unwrap();
    let mut handle = ptr::null_mut();
    // SAFETY: the string is zero-terminated and `handle` can be written to.
    let status = unsafe { qrace_control_spi_rack_connect(port.as_ptr(), TIMEOUT_MS, &mut handle) };
    (status, handle)
}

fn get_last_error() -> String {
    // SAFETY: the library returns a valid C string that lives until its next call.
    unsafe { CStr::from_ptr(qrace_control_last_error_message()) }
        .to_str()
        .unwrap()
        .to_owned()
}

/// Reads and frees a string the library returned.
fn take_text(text: *mut c_char) -> String {
    assert!(!text.is_null());
    // SAFETY: `text` was just returned by the library and is freed exactly once below.
    let value = unsafe { CStr::from_ptr(text) }.to_str().unwrap().to_owned();
    // SAFETY: as above.
    unsafe { qrace_control_free_string(text) };
    value
}

#[test]
fn a_current_and_a_voltage_are_set_and_read_back() {
    let rack = TestRack::new();
    let (mut current, mut voltage, mut stepsize) = (f64::NAN, f64::NAN, f64::NAN);
    let mut span = QraceControlSpan::QRACE_CONTROL_SPAN_MAX_UNI;
    let none = QraceControlSpiModule {
        address: 0,
        module_type: S4G_TYPE,
    };
    let mut modules = QraceControlSpiModules {
        count: 0,
        modules: [none; 15],
    };

    // SAFETY: the handle is open and every output can be written to.
    let statuses = unsafe {
        [
            qrace_control_spi_rack_set_current(rack.handle, S4G, 1, 12.5e-3),
            qrace_control_spi_rack_get_current(rack.handle, S4G, 1, &mut current),
            qrace_control_spi_rack_set_voltage(rack.handle, D5A, 9, -1.0),
            qrace_control_spi_rack_set_span(
                rack.handle,
                D5A,
                9,
                QraceControlSpan::QRACE_CONTROL_SPAN_2V_BI,
            ),
            qrace_control_spi_rack_get_voltage(rack.handle, D5A, 9, &mut voltage),
            qrace_control_spi_rack_get_span(rack.handle, D5A, 9, &mut span),
            qrace_control_spi_rack_get_stepsize(rack.handle, D5A, 9, &mut stepsize),
            qrace_control_spi_rack_get_modules(rack.handle, &mut modules),
        ]
    };

    assert_eq!(
        statuses,
        [QraceControlStatus::QRACE_CONTROL_OK; 8],
        "{}",
        get_last_error()
    );
    assert!((current - 12.5e-3).abs() < 1e-12, "{current}");
    assert_eq!(voltage, -1.0);
    assert_eq!(span, QraceControlSpan::QRACE_CONTROL_SPAN_2V_BI);
    assert_eq!(stepsize, 4.0 / 262_144.0);
    let added: Vec<_> = modules.modules[..modules.count]
        .iter()
        .map(|module| (module.address, module.module_type))
        .collect();
    assert_eq!(added, [(S4G, S4G_TYPE), (D5A, D5A_TYPE)]);
    assert_eq!(
        rack.emulator.get_dac(S4G, 1).map(|dac| dac.code),
        Some(5 << 15)
    );
    assert_eq!(
        rack.emulator.get_dac(D5A, 9),
        Some(DacState {
            span: 4,
            code: 1 << 16
        })
    );
}

#[test]
fn the_controller_reports_its_version_temperature_and_batteries() {
    let rack = TestRack::new();
    let (mut temperature, mut positive, mut negative) = (f64::NAN, f64::NAN, f64::NAN);
    let mut version = ptr::null_mut();

    // SAFETY: the handle is open and every output can be written to.
    let statuses = unsafe {
        [
            qrace_control_spi_rack_get_firmware_version(rack.handle, &mut version),
            qrace_control_spi_rack_get_temperature(rack.handle, &mut temperature),
            qrace_control_spi_rack_get_battery_voltages(rack.handle, &mut positive, &mut negative),
        ]
    };

    assert_eq!(
        statuses,
        [QraceControlStatus::QRACE_CONTROL_OK; 3],
        "{}",
        get_last_error()
    );
    assert_eq!(take_text(version), "v1.0");
    assert_eq!(temperature, 25.0);
    assert!((positive - 6.0).abs() < 2e-3 && (negative + 6.0).abs() < 2e-3);
}

#[test]
fn a_ramp_is_set_read_and_cleared_and_every_dac_goes_to_zero() {
    let rack = TestRack::new();
    let (mut rate, mut max_step, mut current) = (f64::NAN, f64::NAN, f64::NAN);
    let (mut cleared_rate, mut cleared_step) = (f64::NAN, f64::NAN);

    // SAFETY: the handle is open and every output can be written to.
    let statuses = unsafe {
        [
            qrace_control_spi_rack_set_ramp(rack.handle, S4G, 0, 1.0, 1e-3),
            qrace_control_spi_rack_get_ramp(rack.handle, S4G, 0, &mut rate, &mut max_step),
            qrace_control_spi_rack_set_current(rack.handle, S4G, 0, 4e-3),
            qrace_control_spi_rack_set_voltage(rack.handle, D5A, 0, 2.0),
            qrace_control_spi_rack_clear_ramp(rack.handle, S4G, 0),
            qrace_control_spi_rack_get_ramp(
                rack.handle,
                S4G,
                0,
                &mut cleared_rate,
                &mut cleared_step,
            ),
            qrace_control_spi_rack_set_dacs_zero(rack.handle),
            qrace_control_spi_rack_get_current(rack.handle, S4G, 0, &mut current),
        ]
    };

    assert_eq!(
        statuses,
        [QraceControlStatus::QRACE_CONTROL_OK; 8],
        "{}",
        get_last_error()
    );
    assert_eq!((rate, max_step), (1.0, 1e-3));
    assert_eq!((cleared_rate, cleared_step), (0.0, 0.0));
    assert_eq!(current, 0.0);
    let middle = Some(1 << 17);
    assert_eq!(rack.emulator.get_dac(D5A, 0).map(|dac| dac.code), middle);
}

/// A control is used from another thread than the rack.
struct Control(*mut QraceControlRampControl);

// SAFETY: a ramp control may be used from any thread.
unsafe impl Send for Control {}

impl Control {
    fn is_ramping(&self) -> bool {
        let mut is_ramping = false;
        // SAFETY: the control is not freed and the output can be written to.
        let status = unsafe { qrace_control_ramp_control_is_ramping(self.0, &mut is_ramping) };
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        is_ramping
    }
}

#[test]
fn a_ramp_is_stopped_from_another_thread() {
    let rack = TestRack::new();
    let mut control = ptr::null_mut();
    // SAFETY: the handle is open and the outputs can be written to.
    let statuses = unsafe {
        [
            qrace_control_spi_rack_get_ramp_control(rack.handle, &mut control),
            // 40 mA at 20 mA a second: two seconds.
            qrace_control_spi_rack_set_ramp(rack.handle, S4G, 0, 20e-3, 1e-4),
        ]
    };
    assert_eq!(
        statuses,
        [QraceControlStatus::QRACE_CONTROL_OK; 2],
        "{}",
        get_last_error()
    );
    let control = Control(control);
    assert!(!control.is_ramping());
    let stopper = thread::spawn(move || {
        let begin = Instant::now();
        while !control.is_ramping() && begin.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(1));
        }
        thread::sleep(Duration::from_millis(60));
        // SAFETY: the control is not freed.
        let status = unsafe { qrace_control_ramp_control_stop(control.0) };
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        control
    });

    let begin = Instant::now();
    // SAFETY: the handle is open, and only this thread uses it.
    let status = unsafe { qrace_control_spi_rack_set_current(rack.handle, S4G, 0, 40e-3) };

    let (elapsed, message) = (begin.elapsed(), get_last_error());
    let control = stopper.join().expect("the thread that stops");
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_STOPPED,
        "{message}"
    );
    assert!(
        message.starts_with("stopped: the ramp of dac 0 of module 2 to 0.04 A was stopped"),
        "{message}"
    );
    assert!(elapsed < Duration::from_millis(500), "{elapsed:?}");
    assert!(!control.is_ramping());
    let mut current = f64::NAN;
    // SAFETY: the handle is open and the output can be written to.
    let status = unsafe { qrace_control_spi_rack_get_current(rack.handle, S4G, 0, &mut current) };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    assert!(current > 0.0 && current < 10e-3, "{current}");

    // A control outlives its rack, and has nothing to stop then.
    drop(rack);
    assert!(!control.is_ramping());
    // SAFETY: the control is not freed, and is freed exactly once; null is allowed.
    unsafe {
        assert_eq!(
            qrace_control_ramp_control_stop(control.0),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        qrace_control_ramp_control_free(control.0);
        qrace_control_ramp_control_free(ptr::null_mut());
        assert_eq!(
            qrace_control_ramp_control_stop(ptr::null()),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
    }
}

#[test]
fn what_cannot_be_done_is_invalid_input() {
    let rack = TestRack::new();
    let mut value = f64::NAN;

    // SAFETY: the handle is open and `value` can be written to; a null output is refused
    // before it is used.
    let statuses = unsafe {
        [
            qrace_control_spi_rack_set_current(rack.handle, S4G, 0, 0.06),
            qrace_control_spi_rack_set_voltage(rack.handle, S4G, 0, 0.0),
            qrace_control_spi_rack_get_current(rack.handle, 9, 0, &mut value),
            qrace_control_spi_rack_add_spi_module(rack.handle, 16, S4G_TYPE),
            qrace_control_spi_rack_set_span(
                rack.handle,
                S4G,
                0,
                QraceControlSpan::QRACE_CONTROL_SPAN_4V_BI,
            ),
            qrace_control_spi_rack_get_voltage(rack.handle, D5A, 0, ptr::null_mut()),
            qrace_control_spi_rack_get_span(rack.handle, D5A, 0, ptr::null_mut()),
            qrace_control_spi_rack_set_dacs_zero(ptr::null_mut()),
            qrace_control_spi_rack_get_modules(rack.handle, ptr::null_mut()),
            qrace_control_spi_rack_set_ramp(rack.handle, S4G, 0, 0.0, 1e-3),
        ]
    };

    assert_eq!(
        statuses,
        [QraceControlStatus::QRACE_CONTROL_INVALID_INPUT; 10]
    );
    assert_eq!(
        get_last_error(),
        "invalid input: the 'rate' of a ramp is above 0, not 0"
    );
    assert!(value.is_nan());
    assert_eq!(
        rack.emulator.get_dac(S4G, 0).map(|dac| dac.code),
        Some(1 << 17)
    );
}

#[test]
fn each_failure_leaves_its_message() {
    let rack = TestRack::new();

    // SAFETY: the handle is open.
    let status = unsafe { qrace_control_spi_rack_set_current(rack.handle, S4G, 0, 0.06) };
    let outside = get_last_error();
    // SAFETY: as above.
    let other_status = unsafe { qrace_control_spi_rack_set_voltage(rack.handle, S4G, 0, 0.0) };
    let other = get_last_error();

    assert_eq!(
        (status, other_status),
        (
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        )
    );
    assert_eq!(
        outside,
        "invalid input: 0.06 A is outside the span of dac 0 of module 2, 'range_max_bi', which \
         is -0.05 A to 0.05 A"
    );
    assert_eq!(
        other,
        "invalid input: module 2 is an S4g, which outputs currents, not voltages"
    );
}

#[test]
fn a_port_that_is_not_there_gives_no_handle() {
    let (status, handle) = connect("/dev/qrace-control-no-such-port");
    let message = get_last_error();
    let mut handle_of_null = ptr::dangling_mut();
    // SAFETY: a null port is refused before it is read, and the output can be written to.
    let null_status =
        unsafe { qrace_control_spi_rack_connect(ptr::null(), TIMEOUT_MS, &mut handle_of_null) };
    // SAFETY: closing null does nothing.
    unsafe { qrace_control_spi_rack_close(ptr::null_mut()) };

    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_CONNECTION_ERROR);
    assert!(handle.is_null());
    assert!(
        message.starts_with("connection error: cannot open the serial port"),
        "{message}"
    );
    assert_eq!(null_status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(handle_of_null.is_null());
}
