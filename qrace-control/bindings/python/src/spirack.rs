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

//! Qblox SPI racks, as the class `qrace.control.spirack.SpiRack`.

use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
use std::thread;
use std::time::Duration;

use pyo3::prelude::*;
use qrace_control::Result;
use qrace_control::spirack::{
    ModuleType, Ramp as RustRamp, RampControl, Span, SpiRack as RustSpiRack,
};

use crate::error::{get_invalid_input_err, to_py_err};
use crate::record::{Field, get_argument, record};

const DEFAULT_TIMEOUT: f64 = 1.0;
/// How often a call that ramps, or that waits for one, looks for Ctrl-C.
const SIGNAL_INTERVAL: Duration = Duration::from_millis(50);
/// How often a call that waits for a ramp of another thread looks whether the rack is free.
const LOCK_INTERVAL: Duration = Duration::from_millis(1);

/// Why a call on the rack did not come to a value.
enum Failure {
    Closed,
    Rack(qrace_control::Error),
    /// Python was interrupted while the call waited, as by Ctrl-C.
    Interrupt(PyErr),
}

impl From<Failure> for PyErr {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Closed => get_invalid_input_err("the SPI rack is closed"),
            Failure::Rack(error) => to_py_err(&error),
            Failure::Interrupt(interrupt) => interrupt,
        }
    }
}

record! {
    /// How a DAC ramps: in steps of at most `max_step` amperes or volts, `rate` of them a second.
    Ramp(RustRamp) in "qrace.control.spirack" { rate, max_step }
    check |ramp| ramp.check().map_err(|error| to_py_err(&error));
}

/// An open connection to an SPI rack.
#[pyclass(module = "qrace.control.spirack")]
pub(crate) struct SpiRack {
    // Python shares the object between threads, so the connection is behind a `Mutex`, a lock
    // that owns what it guards. None once it is closed.
    rack: Mutex<Option<RustSpiRack>>,
    /// Beside the rack: a ramp holds the rack until it is done.
    ramp_control: RampControl,
}

#[pymethods]
impl SpiRack {
    #[staticmethod]
    #[pyo3(signature = (port, timeout=DEFAULT_TIMEOUT))]
    fn connect(py: Python<'_>, port: &str, timeout: f64) -> PyResult<Self> {
        let timeout = Duration::try_from_secs_f64(timeout).map_err(|_| {
            get_invalid_input_err(&format!(
                "{timeout} is not a timeout: it is a number of seconds, above 0"
            ))
        })?;
        let rack = py
            .detach(|| RustSpiRack::connect(port, timeout))
            .map_err(|error| to_py_err(&error))?;
        Ok(Self {
            ramp_control: rack.get_ramp_control(),
            rack: Mutex::new(Some(rack)),
        })
    }

    fn close(&self, py: Python<'_>) -> PyResult<()> {
        py.detach(|| {
            let rack = self.wait_for_rack()?.take();
            drop(rack);
            Ok(())
        })
    }

    fn __enter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    #[pyo3(signature = (*_arguments))]
    fn __exit__(&self, py: Python<'_>, _arguments: &Bound<'_, PyAny>) -> PyResult<()> {
        self.close(py)
    }

    fn get_firmware_version(&self, py: Python<'_>) -> PyResult<String> {
        self.run(py, RustSpiRack::get_firmware_version)
    }

    fn get_temperature(&self, py: Python<'_>) -> PyResult<f64> {
        self.run(py, RustSpiRack::get_temperature)
    }

    fn get_battery_voltages(&self, py: Python<'_>) -> PyResult<(f64, f64)> {
        let [positive, negative] = self.run(py, RustSpiRack::get_battery_voltages)?;
        Ok((positive, negative))
    }

    fn add_spi_module(
        &self,
        py: Python<'_>,
        address: i64,
        module_type: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let address = get_number("module address", address)?;
        let module_type: ModuleType = get_argument(module_type, "module_type")?;
        self.run(py, |rack| rack.add_spi_module(address, module_type))
    }

    fn get_modules<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let modules: BTreeMap<u8, ModuleType> = self.run(py, |rack| Ok(rack.get_modules()))?;
        modules.to_object(py)
    }

    fn set_current(&self, py: Python<'_>, module: i64, dac: i64, current: f64) -> PyResult<()> {
        let (module, dac) = get_dac_address(module, dac)?;
        self.run_ramp(py, |rack| rack.set_current(module, dac, current))
    }

    fn get_current(&self, py: Python<'_>, module: i64, dac: i64) -> PyResult<f64> {
        let (module, dac) = get_dac_address(module, dac)?;
        self.run(py, |rack| rack.get_current(module, dac))
    }

    fn set_voltage(&self, py: Python<'_>, module: i64, dac: i64, voltage: f64) -> PyResult<()> {
        let (module, dac) = get_dac_address(module, dac)?;
        self.run_ramp(py, |rack| rack.set_voltage(module, dac, voltage))
    }

    fn get_voltage(&self, py: Python<'_>, module: i64, dac: i64) -> PyResult<f64> {
        let (module, dac) = get_dac_address(module, dac)?;
        self.run(py, |rack| rack.get_voltage(module, dac))
    }

    fn set_span(
        &self,
        py: Python<'_>,
        module: i64,
        dac: i64,
        span: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let (module, dac) = get_dac_address(module, dac)?;
        let span: Span = get_argument(span, "span")?;
        self.run(py, |rack| rack.set_span(module, dac, span))
    }

    fn get_span<'py>(&self, py: Python<'py>, module: i64, dac: i64) -> PyResult<Bound<'py, PyAny>> {
        let (module, dac) = get_dac_address(module, dac)?;
        self.run(py, |rack| rack.get_span(module, dac))?
            .to_object(py)
    }

    fn get_stepsize(&self, py: Python<'_>, module: i64, dac: i64) -> PyResult<f64> {
        let (module, dac) = get_dac_address(module, dac)?;
        self.run(py, |rack| rack.get_stepsize(module, dac))
    }

    fn set_ramp(
        &self,
        py: Python<'_>,
        module: i64,
        dac: i64,
        ramp: &Bound<'_, Ramp>,
    ) -> PyResult<()> {
        let (module, dac) = get_dac_address(module, dac)?;
        let ramp = Some(ramp.get().inner);
        self.run(py, |rack| rack.set_ramp(module, dac, ramp))
    }

    fn clear_ramp(&self, py: Python<'_>, module: i64, dac: i64) -> PyResult<()> {
        let (module, dac) = get_dac_address(module, dac)?;
        self.run(py, |rack| rack.set_ramp(module, dac, None))
    }

    fn get_ramp(&self, py: Python<'_>, module: i64, dac: i64) -> PyResult<Option<Ramp>> {
        let (module, dac) = get_dac_address(module, dac)?;
        let ramp = self.run(py, |rack| rack.get_ramp(module, dac))?;
        Ok(ramp.map(|inner| Ramp { inner }))
    }

    fn set_dacs_zero(&self, py: Python<'_>) -> PyResult<()> {
        self.run_ramp(py, RustSpiRack::set_dacs_zero)
    }

    fn stop_ramp(&self) {
        self.ramp_control.stop();
    }

    fn is_ramping(&self) -> bool {
        self.ramp_control.is_ramping()
    }
}

impl SpiRack {
    /// Runs a call on the rack without holding the interpreter: a ramp can take minutes.
    fn run<T: Send>(
        &self,
        py: Python<'_>,
        action: impl FnOnce(&mut RustSpiRack) -> Result<T> + Send,
    ) -> PyResult<T> {
        let outcome = py.detach(|| {
            let mut rack = self.wait_for_rack().map_err(Failure::Interrupt)?;
            let rack = rack.as_mut().ok_or(Failure::Closed)?;
            action(rack).map_err(Failure::Rack)
        });
        Ok(outcome?)
    }

    /// Waits for the rack, which a ramp that another thread asked for holds until it is done,
    /// and looks for an interrupt of Python meanwhile, as by Ctrl-C: the ramp is then stopped,
    /// and the interrupt is what the call fails with.
    fn wait_for_rack(&self) -> PyResult<MutexGuard<'_, Option<RustSpiRack>>> {
        let mut waited = Duration::ZERO;
        loop {
            match self.rack.try_lock() {
                Ok(rack) => return Ok(rack),
                Err(TryLockError::Poisoned(poisoned)) => return Ok(poisoned.into_inner()),
                Err(TryLockError::WouldBlock) => {}
            }
            thread::sleep(LOCK_INTERVAL);
            waited += LOCK_INTERVAL;
            if waited < SIGNAL_INTERVAL {
                continue;
            }
            waited = Duration::ZERO;
            if let Err(interrupt) = Python::attach(|py| py.check_signals()) {
                self.ramp_control.stop();
                return Err(interrupt);
            }
        }
    }

    /// Runs a call that may ramp, and stops the ramp if Python is interrupted meanwhile, as by
    /// Ctrl-C: the interrupt is then raised, and the DAC stays at the step it is on.
    ///
    /// Python handles signals on its main thread, between calls into it. So the call runs on
    /// a thread of its own, and this one looks for signals until it is done.
    fn run_ramp(
        &self,
        py: Python<'_>,
        action: impl FnOnce(&mut RustSpiRack) -> Result<()> + Send,
    ) -> PyResult<()> {
        let (result, interrupt) = py.detach(|| {
            // A scope waits for its thread before it ends, so the thread may borrow `self`.
            thread::scope(|scope| {
                // A channel, unlike joining the thread, can be waited on a while at a time.
                let (sender, receiver) = mpsc::channel();
                scope.spawn(move || {
                    // The receiver waits until this is sent.
                    let _ = sender.send(self.run_locked(action));
                });
                self.wait_for_ramp(&receiver)
            })
        });
        if let Some(interrupt) = interrupt {
            return Err(interrupt);
        }
        Ok(result?)
    }

    /// Runs a call on the rack once no other call holds it.
    fn run_locked(
        &self,
        action: impl FnOnce(&mut RustSpiRack) -> Result<()>,
    ) -> std::result::Result<(), Failure> {
        let mut rack = self.lock();
        let rack = rack.as_mut().ok_or(Failure::Closed)?;
        action(rack).map_err(Failure::Rack)
    }

    /// Waits for the result of a ramp on another thread, and stops the ramp if Python is
    /// interrupted meanwhile. Returns the result, and the interrupt if one came.
    fn wait_for_ramp(
        &self,
        receiver: &Receiver<std::result::Result<(), Failure>>,
    ) -> (std::result::Result<(), Failure>, Option<PyErr>) {
        let mut interrupt = None;
        loop {
            match receiver.recv_timeout(SIGNAL_INTERVAL) {
                Ok(result) => return (result, interrupt),
                Err(RecvTimeoutError::Disconnected) => return (Ok(()), interrupt),
                Err(RecvTimeoutError::Timeout) => {}
            }
            if interrupt.is_none()
                && let Err(error) = Python::attach(|py| py.check_signals())
            {
                interrupt = Some(error);
            }
            if interrupt.is_some() {
                // Again each time: the ramp may not have started when the first came.
                self.ramp_control.stop();
            }
        }
    }

    /// A call that panicked mid-exchange leaves the connection usable or broken, not locked.
    fn lock(&self) -> MutexGuard<'_, Option<RustSpiRack>> {
        self.rack.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn get_dac_address(module: i64, dac: i64) -> PyResult<(u8, u8)> {
    Ok((
        get_number("module address", module)?,
        get_number("dac", dac)?,
    ))
}

/// Python integers have no bounds; an address and a DAC are small numbers, zero or more.
fn get_number(name: &str, value: i64) -> PyResult<u8> {
    u8::try_from(value).map_err(|_| {
        get_invalid_input_err(&format!(
            "{value} is not a {name}: it is a whole number from 0 to 255"
        ))
    })
}
