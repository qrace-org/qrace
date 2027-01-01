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

//! Qblox SPI racks across the C ABI.

use std::collections::BTreeMap;
use std::ffi::c_char;
use std::panic::AssertUnwindSafe;
use std::time::Duration;

use qrace_control::Result;
use qrace_control::spirack::{ModuleType, Ramp, RampControl, Span, SpiConfig, SpiRack};

use crate::documents::{free, get, put};
use crate::error::{QraceControlStatus, run};
use crate::text::{get_null_error, get_text, set_text};

/// The most modules an SPI rack holds: they are at the addresses 1 to 15.
pub const QRACE_CONTROL_SPI_MAX_MODULES: usize = 15;

/// The type of a module of an SPI rack.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceControlSpiModuleType {
    /// Four current sources.
    QRACE_CONTROL_SPI_S4G = 0,
    /// Sixteen voltage sources.
    QRACE_CONTROL_SPI_D5A = 1,
}

/// The range of a DAC. Its 18 bits are spread over the span, so a narrower span has finer
/// steps.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceControlSpan {
    /// 0 to 50 mA, on an S4g.
    QRACE_CONTROL_SPAN_MAX_UNI = 0,
    /// -50 to 50 mA, on an S4g.
    QRACE_CONTROL_SPAN_MAX_BI = 1,
    /// -25 to 25 mA, on an S4g.
    QRACE_CONTROL_SPAN_MIN_BI = 2,
    /// 0 to 4 V, on a D5a.
    QRACE_CONTROL_SPAN_4V_UNI = 3,
    /// -4 to 4 V, on a D5a.
    QRACE_CONTROL_SPAN_4V_BI = 4,
    /// 0 to 8 V, on a D5a.
    QRACE_CONTROL_SPAN_8V_UNI = 5,
    /// -8 to 8 V, on a D5a.
    QRACE_CONTROL_SPAN_8V_BI = 6,
    /// -2 to 2 V, on a D5a.
    QRACE_CONTROL_SPAN_2V_BI = 7,
}

/// A module that was added to an SPI rack, at its address.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceControlSpiModule {
    pub address: u8,
    pub module_type: QraceControlSpiModuleType,
}

/// The modules that were added to an SPI rack: the first `count` of `modules`, in the order of
/// their addresses.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceControlSpiModules {
    pub count: usize,
    pub modules: [QraceControlSpiModule; QRACE_CONTROL_SPI_MAX_MODULES],
}

/// An open connection to an SPI rack. It is used by one thread at a time.
pub struct QraceControlSpiRack {
    rack: SpiRack,
}

/// What stops the ramps of an SPI rack, and tells whether one is under way. It may be used
/// from any thread, also while another uses the rack, and after the rack is closed.
pub struct QraceControlRampControl {
    control: RampControl,
}

/// Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
/// unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
/// the TCP socket of an emulated rack.
///
/// `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
/// handle to close with `qrace_control_spi_rack_close`; on failure it is null.
///
/// # Safety
///
/// `port` must be a zero-terminated string. `rack` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_connect(
    port: *const c_char,
    timeout_ms: u32,
    rack: *mut *mut QraceControlSpiRack,
) -> QraceControlStatus {
    // SAFETY: the caller guarantees `rack` can be written to, and `port` is a zero-terminated
    // string.
    unsafe {
        put(rack, "rack", || {
            let port = get_text(port, "port")?;
            let timeout = Duration::from_millis(u64::from(timeout_ms));
            let rack = SpiRack::connect(port, timeout)?;
            Ok(QraceControlSpiRack { rack })
        })
    }
}

/// Closes a connection and frees its handle. What the rack outputs stays as it is. Passing
/// null does nothing.
///
/// # Safety
///
/// `rack` must be null or a handle from `qrace_control_spi_rack_connect` that was not closed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_close(rack: *mut QraceControlSpiRack) {
    // SAFETY: the caller guarantees `rack` is null or came from `qrace_control_spi_rack_connect`.
    unsafe { free(rack) }
}

/// Writes the firmware version of the controller to `*text`, as plain text. Free it with
/// `qrace_control_free_string`.
///
/// # Safety
///
/// `rack` must be an open handle. `text` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_firmware_version(
    rack: *mut QraceControlSpiRack,
    text: *mut *mut c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        if text.is_null() {
            return Err(get_null_error("text"));
        }
        // SAFETY: the caller guarantees `rack` is an open handle.
        let version = unsafe { get_rack(rack) }?.get_firmware_version()?;
        // SAFETY: the caller guarantees `text` can be written to.
        unsafe { set_text(text, "text", &version) }
    }))
}

/// Writes the temperature of the controller, in degrees Celsius, to `*temperature`.
///
/// # Safety
///
/// `rack` must be an open handle. `temperature` must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_temperature(
    rack: *mut QraceControlSpiRack,
    temperature: *mut f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        check_is_not_null(temperature, "temperature")?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        let value = unsafe { get_rack(rack) }?.get_temperature()?;
        // SAFETY: `temperature` is not null, and the caller guarantees it can be written to.
        unsafe { *temperature = value };
        Ok(())
    }))
}

/// Writes the positive and the negative battery voltage, in volts, to `*positive` and
/// `*negative`.
///
/// # Safety
///
/// `rack` must be an open handle. `positive` and `negative` must each point to memory a double
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_battery_voltages(
    rack: *mut QraceControlSpiRack,
    positive: *mut f64,
    negative: *mut f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        check_is_not_null(positive, "positive")?;
        check_is_not_null(negative, "negative")?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        let voltages = unsafe { get_rack(rack) }?.get_battery_voltages()?;
        // SAFETY: neither is null, and the caller guarantees both can be written to.
        unsafe {
            *positive = voltages[0];
            *negative = voltages[1];
        }
        Ok(())
    }))
}

/// Says that the module at `address`, 1 to 15, is of `module_type`, and reads its DACs.
/// Nothing they output changes. A module is added before its DACs are used.
///
/// # Safety
///
/// `rack` must be an open handle. `module_type` must be one of `QraceControlSpiModuleType`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_add_spi_module(
    rack: *mut QraceControlSpiRack,
    address: u8,
    module_type: QraceControlSpiModuleType,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        let module_type = get_module_type(module_type);
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.add_spi_module(address, module_type)
    }))
}

/// Writes the modules that were added to `*modules`.
///
/// # Safety
///
/// `rack` must be an open handle. `modules` must point to memory a `QraceControlSpiModules` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_modules(
    rack: *mut QraceControlSpiRack,
    modules: *mut QraceControlSpiModules,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        if modules.is_null() {
            return Err(get_null_error("modules"));
        }
        // SAFETY: the caller guarantees `rack` is an open handle.
        let added = unsafe { get_rack(rack) }?.get_modules();
        // SAFETY: `modules` is not null, and the caller guarantees it can be written to.
        unsafe { modules.write(get_module_list(added)) };
        Ok(())
    }))
}

/// Sets the current, in amperes, that DAC `dac` of the S4g at address `module` outputs. It
/// must be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is
/// done.
///
/// # Safety
///
/// `rack` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_set_current(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
    current: f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.set_current(module, dac, current)
    }))
}

/// Writes the current, in amperes, that a DAC of an S4g outputs to `*current`.
///
/// # Safety
///
/// `rack` must be an open handle. `current` must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_current(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
    current: *mut f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        check_is_not_null(current, "current")?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        let value = unsafe { get_rack(rack) }?.get_current(module, dac)?;
        // SAFETY: `current` is not null, and the caller guarantees it can be written to.
        unsafe { *current = value };
        Ok(())
    }))
}

/// Adds the couplers of an SPI configuration, to set the current of each by its name: the S4g that
/// each is on, unless it was added before, and the ramp of its DAC. Nothing that the rack outputs
/// changes. `spi_config` is the text of an `spi_config.toml`, which qrace-tuner reads too.
///
/// # Safety
///
/// `rack` must be an open handle. `spi_config` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_add_couplers(
    rack: *mut QraceControlSpiRack,
    spi_config: *const c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `spi_config` is a zero-terminated string.
        let config = SpiConfig::from_toml(unsafe { get_text(spi_config, "spi_config") }?)?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.add_couplers(&config)
    }))
}

/// Sets the current, in amperes, that biases a coupler. It must be within the coupler's
/// `max_current`, either way. This returns when the coupler's ramp is done.
///
/// # Safety
///
/// `rack` must be an open handle. `coupler` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_set_coupler_current(
    rack: *mut QraceControlSpiRack,
    coupler: *const c_char,
    current: f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `coupler` is a zero-terminated string.
        let coupler = unsafe { get_text(coupler, "coupler") }?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.set_coupler_current(coupler, current)
    }))
}

/// Writes the current, in amperes, that biases a coupler to `*current`.
///
/// # Safety
///
/// `rack` must be an open handle. `coupler` must be a zero-terminated string. `current` must point
/// to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_coupler_current(
    rack: *mut QraceControlSpiRack,
    coupler: *const c_char,
    current: *mut f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        check_is_not_null(current, "current")?;
        // SAFETY: the caller guarantees `coupler` is a zero-terminated string.
        let coupler = unsafe { get_text(coupler, "coupler") }?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        let value = unsafe { get_rack(rack) }?.get_coupler_current(coupler)?;
        // SAFETY: `current` is not null, and the caller guarantees it can be written to.
        unsafe { *current = value };
        Ok(())
    }))
}

/// Sets the voltage, in volts, that DAC `dac` of the D5a at address `module` outputs. It must
/// be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is done.
///
/// # Safety
///
/// `rack` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_set_voltage(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
    voltage: f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.set_voltage(module, dac, voltage)
    }))
}

/// Writes the voltage, in volts, that a DAC of a D5a outputs to `*voltage`.
///
/// # Safety
///
/// `rack` must be an open handle. `voltage` must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_voltage(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
    voltage: *mut f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        check_is_not_null(voltage, "voltage")?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        let value = unsafe { get_rack(rack) }?.get_voltage(module, dac)?;
        // SAFETY: `voltage` is not null, and the caller guarantees it can be written to.
        unsafe { *voltage = value };
        Ok(())
    }))
}

/// Changes the span of a DAC to `span`, keeping what it outputs. Fails if the span does not
/// hold that.
///
/// # Safety
///
/// `rack` must be an open handle. `span` must be one of `QraceControlSpan`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_set_span(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
    span: QraceControlSpan,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.set_span(module, dac, get_span(span))
    }))
}

/// Writes the span of a DAC to `*span`.
///
/// # Safety
///
/// `rack` must be an open handle. `span` must point to memory a `QraceControlSpan` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_span(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
    span: *mut QraceControlSpan,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        if span.is_null() {
            return Err(get_null_error("span"));
        }
        // SAFETY: the caller guarantees `rack` is an open handle.
        let value = unsafe { get_rack(rack) }?.get_span(module, dac)?;
        // SAFETY: `span` is not null, and the caller guarantees it can be written to.
        unsafe { span.write(get_span_code(value)) };
        Ok(())
    }))
}

/// Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
///
/// # Safety
///
/// `rack` must be an open handle. `stepsize` must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_stepsize(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
    stepsize: *mut f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        check_is_not_null(stepsize, "stepsize")?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        let value = unsafe { get_rack(rack) }?.get_stepsize(module, dac)?;
        // SAFETY: `stepsize` is not null, and the caller guarantees it can be written to.
        unsafe { *stepsize = value };
        Ok(())
    }))
}

/// Makes a DAC go to each new value in steps of at most `max_step`, in amperes or volts, at
/// `rate`, in amperes or volts a second. Both are above 0. A rate that takes more than a day
/// to cross the widest span of the module is taken for a mistake, and refused.
///
/// # Safety
///
/// `rack` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_set_ramp(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
    rate: f64,
    max_step: f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.set_ramp(module, dac, Some(Ramp { rate, max_step }))
    }))
}

/// Makes a DAC go to each new value at once, which is how a DAC starts.
///
/// # Safety
///
/// `rack` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_clear_ramp(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.set_ramp(module, dac, None)
    }))
}

/// Writes the ramp of a DAC to `*rate` and `*max_step`; both are 0 for a DAC with no ramp.
///
/// # Safety
///
/// `rack` must be an open handle. `rate` and `max_step` must each point to memory a double can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_ramp(
    rack: *mut QraceControlSpiRack,
    module: u8,
    dac: u8,
    rate: *mut f64,
    max_step: *mut f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        check_is_not_null(rate, "rate")?;
        check_is_not_null(max_step, "max_step")?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        let ramp = unsafe { get_rack(rack) }?.get_ramp(module, dac)?;
        let ramp = ramp.unwrap_or(Ramp {
            rate: 0.0,
            max_step: 0.0,
        });
        // SAFETY: neither is null, and the caller guarantees both can be written to.
        unsafe {
            *rate = ramp.rate;
            *max_step = ramp.max_step;
        }
        Ok(())
    }))
}

/// Sets every DAC of every module that was added to 0, each by its ramp if it has one.
///
/// # Safety
///
/// `rack` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_set_dacs_zero(
    rack: *mut QraceControlSpiRack,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.set_dacs_zero()
    }))
}

/// Writes a handle to what stops the ramps of a rack to `*control`. Free it with
/// `qrace_control_ramp_control_free`; on failure it is null.
///
/// Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
/// holds it until it is done. The control is then used from another thread.
///
/// # Safety
///
/// `rack` must be an open handle. `control` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_spi_rack_get_ramp_control(
    rack: *mut QraceControlSpiRack,
    control: *mut *mut QraceControlRampControl,
) -> QraceControlStatus {
    // SAFETY: the caller guarantees `control` can be written to, and `rack` is an open handle.
    unsafe {
        put(control, "control", || {
            let control = get_rack(rack)?.get_ramp_control();
            Ok(QraceControlRampControl { control })
        })
    }
}

/// Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
/// on, and the call that ramps returns `QRACE_CONTROL_STOPPED`. `qrace_control_spi_rack_set_dacs_zero` is stopped
/// as a whole. Does nothing if no ramp is under way.
///
/// # Safety
///
/// `control` must be a handle from `qrace_control_spi_rack_get_ramp_control` that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_ramp_control_stop(
    control: *const QraceControlRampControl,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees a pointer that is not null is a handle that is not freed.
        let handle = unsafe { get(control, "control") }?;
        handle.control.stop();
        Ok(())
    }))
}

/// Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
/// that has a ramp, or `qrace_control_spi_rack_set_dacs_zero`.
///
/// # Safety
///
/// `control` must be a handle from `qrace_control_spi_rack_get_ramp_control` that was not freed.
/// `is_ramping` must point to memory a bool can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_ramp_control_is_ramping(
    control: *const QraceControlRampControl,
    is_ramping: *mut bool,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        if is_ramping.is_null() {
            return Err(get_null_error("is_ramping"));
        }
        // SAFETY: the caller guarantees a pointer that is not null is a handle that is not freed.
        let handle = unsafe { get(control, "control") }?;
        // SAFETY: `is_ramping` is not null, and the caller guarantees it can be written to.
        unsafe { *is_ramping = handle.control.is_ramping() };
        Ok(())
    }))
}

/// Frees a handle from `qrace_control_spi_rack_get_ramp_control`. Passing null does nothing.
///
/// # Safety
///
/// `control` must be null or a handle from `qrace_control_spi_rack_get_ramp_control` that was not freed
/// before, and that no other thread is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_ramp_control_free(control: *mut QraceControlRampControl) {
    // SAFETY: the caller guarantees `control` is null or a handle that is not freed or in use.
    unsafe { free(control) }
}

/// Borrows the rack of an open handle, to use it.
///
/// # Safety
///
/// `rack` must be null or an open handle that outlives `'a` and that nothing else is using.
// The lifetime `'a` is how long the borrow lasts. The compiler cannot see it behind a raw
// pointer, so the caller of this function answers for it.
unsafe fn get_rack<'a>(rack: *mut QraceControlSpiRack) -> Result<&'a mut SpiRack> {
    // SAFETY: the caller guarantees a pointer that is not null is an open handle in sole use.
    let Some(handle) = (unsafe { rack.as_mut() }) else {
        return Err(get_null_error("rack"));
    };
    Ok(&mut handle.rack)
}

/// The type of module that C names.
fn get_module_type(module_type: QraceControlSpiModuleType) -> ModuleType {
    match module_type {
        QraceControlSpiModuleType::QRACE_CONTROL_SPI_S4G => ModuleType::S4g,
        QraceControlSpiModuleType::QRACE_CONTROL_SPI_D5A => ModuleType::D5a,
    }
}

/// The modules by address as C reads them.
fn get_module_list(added: BTreeMap<u8, ModuleType>) -> QraceControlSpiModules {
    let unused = QraceControlSpiModule {
        address: 0,
        module_type: QraceControlSpiModuleType::QRACE_CONTROL_SPI_S4G,
    };
    let mut list = QraceControlSpiModules {
        count: added.len(),
        modules: [unused; QRACE_CONTROL_SPI_MAX_MODULES],
    };
    // A rack takes modules at 15 addresses only, so each has its place.
    for (module, (address, module_type)) in list.modules.iter_mut().zip(added) {
        let module_type = match module_type {
            ModuleType::S4g => QraceControlSpiModuleType::QRACE_CONTROL_SPI_S4G,
            ModuleType::D5a => QraceControlSpiModuleType::QRACE_CONTROL_SPI_D5A,
        };
        *module = QraceControlSpiModule {
            address,
            module_type,
        };
    }
    list
}

/// The span that C names.
fn get_span(span: QraceControlSpan) -> Span {
    match span {
        QraceControlSpan::QRACE_CONTROL_SPAN_MAX_UNI => Span::RangeMaxUni,
        QraceControlSpan::QRACE_CONTROL_SPAN_MAX_BI => Span::RangeMaxBi,
        QraceControlSpan::QRACE_CONTROL_SPAN_MIN_BI => Span::RangeMinBi,
        QraceControlSpan::QRACE_CONTROL_SPAN_4V_UNI => Span::Range4VUni,
        QraceControlSpan::QRACE_CONTROL_SPAN_4V_BI => Span::Range4VBi,
        QraceControlSpan::QRACE_CONTROL_SPAN_8V_UNI => Span::Range8VUni,
        QraceControlSpan::QRACE_CONTROL_SPAN_8V_BI => Span::Range8VBi,
        QraceControlSpan::QRACE_CONTROL_SPAN_2V_BI => Span::Range2VBi,
    }
}

/// The span as the C ABI numbers it.
fn get_span_code(span: Span) -> QraceControlSpan {
    match span {
        Span::RangeMaxUni => QraceControlSpan::QRACE_CONTROL_SPAN_MAX_UNI,
        Span::RangeMaxBi => QraceControlSpan::QRACE_CONTROL_SPAN_MAX_BI,
        Span::RangeMinBi => QraceControlSpan::QRACE_CONTROL_SPAN_MIN_BI,
        Span::Range4VUni => QraceControlSpan::QRACE_CONTROL_SPAN_4V_UNI,
        Span::Range4VBi => QraceControlSpan::QRACE_CONTROL_SPAN_4V_BI,
        Span::Range8VUni => QraceControlSpan::QRACE_CONTROL_SPAN_8V_UNI,
        Span::Range8VBi => QraceControlSpan::QRACE_CONTROL_SPAN_8V_BI,
        Span::Range2VBi => QraceControlSpan::QRACE_CONTROL_SPAN_2V_BI,
    }
}

/// Refuses a null pointer to a number that is to be written.
fn check_is_not_null(output: *mut f64, name: &str) -> Result<()> {
    if output.is_null() {
        return Err(get_null_error(name));
    }
    Ok(())
}
