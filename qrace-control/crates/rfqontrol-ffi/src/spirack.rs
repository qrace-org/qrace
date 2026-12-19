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

//! Qblox SPI racks across the C ABI.

use std::collections::BTreeMap;
use std::ffi::c_char;
use std::panic::AssertUnwindSafe;
use std::ptr;
use std::time::Duration;

use rfqontrol::spirack::{ModuleType, Ramp, RampControl, Span, SpiRack};
use rfqontrol::{Error, ErrorKind, Result};

use crate::error::{RfqStatus, run};
use crate::text::{get_null_error, get_text, set_json, set_text};

/// An open connection to an SPI rack. It is used by one thread at a time.
pub struct RfqSpiRack {
    rack: SpiRack,
}

/// What stops the ramps of an SPI rack, and tells whether one is under way. It may be used
/// from any thread, also while another uses the rack, and after the rack is closed.
pub struct RfqRampControl {
    control: RampControl,
}

/// Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
/// unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
/// the TCP socket of an emulated rack.
///
/// `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
/// handle to close with `rfq_spi_rack_close`; on failure it is null.
///
/// # Safety
///
/// `port` must be a zero-terminated string. `rack` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_spi_rack_connect(
    port: *const c_char,
    timeout_ms: u32,
    rack: *mut *mut RfqSpiRack,
) -> RfqStatus {
    // Nothing of the rack is left half-changed if this unwinds: the handle is not yet made.
    run(AssertUnwindSafe(|| {
        if rack.is_null() {
            return Err(get_null_error("rack"));
        }
        // SAFETY: `rack` is not null, and the caller guarantees it can be written to.
        unsafe { *rack = ptr::null_mut() };
        // SAFETY: the caller guarantees `port` is a zero-terminated string.
        let port = unsafe { get_text(port, "port") }?;
        let timeout = Duration::from_millis(u64::from(timeout_ms));
        let handle = Box::new(RfqSpiRack {
            rack: SpiRack::connect(port, timeout)?,
        });
        // SAFETY: as above.
        unsafe { *rack = Box::into_raw(handle) };
        Ok(())
    }))
}

/// Closes a connection and frees its handle. What the rack outputs stays as it is. Passing
/// null does nothing.
///
/// # Safety
///
/// `rack` must be null or a handle from `rfq_spi_rack_connect` that was not closed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_spi_rack_close(rack: *mut RfqSpiRack) {
    if rack.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `rack` came from `Box::into_raw` in `rfq_spi_rack_connect`.
    let handle = unsafe { Box::from_raw(rack) };
    // Dropping a connection only closes a port, but nothing may unwind into the caller.
    let _ = run(AssertUnwindSafe(move || {
        drop(handle);
        Ok(())
    }));
}

/// Writes the firmware version of the controller to `*text`, as plain text. Free it with
/// `rfq_free_string`.
///
/// # Safety
///
/// `rack` must be an open handle. `text` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_spi_rack_get_firmware_version(
    rack: *mut RfqSpiRack,
    text: *mut *mut c_char,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_spi_rack_get_temperature(
    rack: *mut RfqSpiRack,
    temperature: *mut f64,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_spi_rack_get_battery_voltages(
    rack: *mut RfqSpiRack,
    positive: *mut f64,
    negative: *mut f64,
) -> RfqStatus {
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

/// Says that the module at `address`, 1 to 15, is of `module_type`, `S4g` or `D5a`, and reads
/// its DACs. Nothing they output changes. A module is added before its DACs are used.
///
/// # Safety
///
/// `rack` must be an open handle. `module_type` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_spi_rack_add_spi_module(
    rack: *mut RfqSpiRack,
    address: u8,
    module_type: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `module_type` is a zero-terminated string.
        let module_type = ModuleType::from_name(unsafe { get_text(module_type, "module_type") }?)?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.add_spi_module(address, module_type)
    }))
}

/// Writes the modules that were added to `*json`: an object from address to `S4g` or `D5a`.
/// Free it with `rfq_free_string`.
///
/// # Safety
///
/// `rack` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_spi_rack_get_modules(
    rack: *mut RfqSpiRack,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `rack` is an open handle.
        let modules: BTreeMap<u8, &str> = unsafe { get_rack(rack) }?
            .get_modules()
            .into_iter()
            .map(|(address, module_type)| (address, module_type.get_name()))
            .collect();
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &modules) }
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
pub unsafe extern "C" fn rfq_spi_rack_set_current(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
    current: f64,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_spi_rack_get_current(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
    current: *mut f64,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        check_is_not_null(current, "current")?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        let value = unsafe { get_rack(rack) }?.get_current(module, dac)?;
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
pub unsafe extern "C" fn rfq_spi_rack_set_voltage(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
    voltage: f64,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_spi_rack_get_voltage(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
    voltage: *mut f64,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        check_is_not_null(voltage, "voltage")?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        let value = unsafe { get_rack(rack) }?.get_voltage(module, dac)?;
        // SAFETY: `voltage` is not null, and the caller guarantees it can be written to.
        unsafe { *voltage = value };
        Ok(())
    }))
}

/// Changes the span of a DAC to `span`, such as `range_max_bi` or `range_4V_bi`, keeping what
/// it outputs. Fails if the span does not hold that.
///
/// # Safety
///
/// `rack` must be an open handle. `span` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_spi_rack_set_span(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
    span: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `span` is a zero-terminated string.
        let span = Span::from_name(unsafe { get_text(span, "span") }?)?;
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.set_span(module, dac, span)
    }))
}

/// Writes the name of the span of a DAC to `*text`, as plain text. Free it with
/// `rfq_free_string`.
///
/// # Safety
///
/// `rack` must be an open handle. `text` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_spi_rack_get_span(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
    text: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        if text.is_null() {
            return Err(get_null_error("text"));
        }
        // SAFETY: the caller guarantees `rack` is an open handle.
        let span = unsafe { get_rack(rack) }?.get_span(module, dac)?;
        // SAFETY: the caller guarantees `text` can be written to.
        unsafe { set_text(text, "text", span.get_name()) }
    }))
}

/// Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
///
/// # Safety
///
/// `rack` must be an open handle. `stepsize` must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_spi_rack_get_stepsize(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
    stepsize: *mut f64,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_spi_rack_set_ramp(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
    rate: f64,
    max_step: f64,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_spi_rack_clear_ramp(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_spi_rack_get_ramp(
    rack: *mut RfqSpiRack,
    module: u8,
    dac: u8,
    rate: *mut f64,
    max_step: *mut f64,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_spi_rack_set_dacs_zero(rack: *mut RfqSpiRack) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `rack` is an open handle.
        unsafe { get_rack(rack) }?.set_dacs_zero()
    }))
}

/// Writes a handle to what stops the ramps of a rack to `*control`. Free it with
/// `rfq_ramp_control_free`; on failure it is null.
///
/// Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
/// holds it until it is done. The control is then used from another thread.
///
/// # Safety
///
/// `rack` must be an open handle. `control` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_spi_rack_get_ramp_control(
    rack: *mut RfqSpiRack,
    control: *mut *mut RfqRampControl,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        if control.is_null() {
            return Err(get_null_error("control"));
        }
        // SAFETY: `control` is not null, and the caller guarantees it can be written to.
        unsafe { *control = ptr::null_mut() };
        // SAFETY: the caller guarantees `rack` is an open handle.
        let ramp_control = unsafe { get_rack(rack) }?.get_ramp_control();
        let handle = Box::new(RfqRampControl {
            control: ramp_control,
        });
        // SAFETY: as above.
        unsafe { *control = Box::into_raw(handle) };
        Ok(())
    }))
}

/// Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
/// on, and the call that ramps returns `RFQ_STOPPED`. `rfq_spi_rack_set_dacs_zero` is stopped
/// as a whole. Does nothing if no ramp is under way.
///
/// # Safety
///
/// `control` must be a handle from `rfq_spi_rack_get_ramp_control` that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_ramp_control_stop(control: *const RfqRampControl) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees a pointer that is not null is a handle that is not freed.
        let handle = unsafe { control.as_ref() }.ok_or_else(|| get_null_error("control"))?;
        handle.control.stop();
        Ok(())
    }))
}

/// Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
/// that has a ramp, or `rfq_spi_rack_set_dacs_zero`.
///
/// # Safety
///
/// `control` must be a handle from `rfq_spi_rack_get_ramp_control` that was not freed.
/// `is_ramping` must point to memory a bool can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_ramp_control_is_ramping(
    control: *const RfqRampControl,
    is_ramping: *mut bool,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        if is_ramping.is_null() {
            return Err(get_null_error("is_ramping"));
        }
        // SAFETY: the caller guarantees a pointer that is not null is a handle that is not freed.
        let handle = unsafe { control.as_ref() }.ok_or_else(|| get_null_error("control"))?;
        // SAFETY: `is_ramping` is not null, and the caller guarantees it can be written to.
        unsafe { *is_ramping = handle.control.is_ramping() };
        Ok(())
    }))
}

/// Frees a handle from `rfq_spi_rack_get_ramp_control`. Passing null does nothing.
///
/// # Safety
///
/// `control` must be null or a handle from `rfq_spi_rack_get_ramp_control` that was not freed
/// before, and that no other thread is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_ramp_control_free(control: *mut RfqRampControl) {
    if control.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `control` came from `Box::into_raw` and is not in use.
    let handle = unsafe { Box::from_raw(control) };
    let _ = run(AssertUnwindSafe(move || {
        drop(handle);
        Ok(())
    }));
}

/// # Safety
///
/// `rack` must be null or an open handle that outlives `'a` and that nothing else is using.
unsafe fn get_rack<'a>(rack: *mut RfqSpiRack) -> Result<&'a mut SpiRack> {
    // SAFETY: the caller guarantees a pointer that is not null is an open handle in sole use.
    unsafe { rack.as_mut() }
        .map(|handle| &mut handle.rack)
        .ok_or_else(|| get_null_error("rack"))
}

fn check_is_not_null(output: *mut f64, name: &str) -> Result<()> {
    if output.is_null() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("'{name}' is null"),
        ));
    }
    Ok(())
}
