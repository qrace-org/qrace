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

//! An SPI rack: its controller and the modules a program has said are in it.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::error::{Error, ErrorKind, Result};

use crate::spirack::config::{SpiConfig, SpiDac};
use crate::spirack::controller::{Controller, SOCKET_PREFIX, Stream};
use crate::spirack::dac::{self, CODE_COUNT, DacLocation};
use crate::spirack::module::{ModuleType, Span};

const CONTROLLER_ADDRESS: u8 = 0;
const MAX_ADDRESS: u8 = 15;
/// The longest a ramp may take across the widest span of its module: a rate that needs
/// longer is taken for a mistake, such as amperes given as milliamperes.
const MAX_RAMP_DURATION: Duration = Duration::from_secs(24 * 60 * 60);

/// How a DAC goes to a new value in steps rather than at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ramp {
    /// How fast the output changes, in amperes or volts a second.
    pub rate: f64,
    /// The most the output changes in one step, in amperes or volts.
    pub max_step: f64,
}

impl Ramp {
    /// Requires a rate and a step that are numbers above 0.
    pub fn check(&self) -> Result<()> {
        for (name, number) in [("rate", self.rate), ("max_step", self.max_step)] {
            if !(number.is_finite() && number > 0.0) {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!("the '{name}' of a ramp is above 0, not {number}"),
                ));
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct RampState {
    /// How many calls that ramp are under way, one in another.
    depth: u32,
    is_stopping: bool,
}

/// Stops the ramps of a rack, and tells whether one is under way, from any thread: a ramp
/// holds the rack itself until it is done. Clones are of the same rack.
#[derive(Clone, Default)]
pub struct RampControl {
    /// Shared by the rack and by every clone: `Arc` gives the state several owners, the
    /// `Mutex` lets one thread at a time change it, and the `Condvar` wakes a thread that
    /// waits for it to change.
    state: Arc<(Mutex<RampState>, Condvar)>,
}

impl RampControl {
    /// Stops the ramp that is under way, if one is: its DAC stays at the step it is on, and
    /// the call that ramps fails with `Stopped`. `set_dacs_zero` is stopped as a whole, and
    /// leaves the DACs it had not come to as they were.
    ///
    /// Does nothing if no ramp is under way: one that starts later is not stopped.
    pub fn stop(&self) {
        let mut state = self.lock();
        if state.depth > 0 {
            state.is_stopping = true;
            self.state.1.notify_all();
        }
    }

    /// Whether a call that ramps is under way: a set of a DAC that has a ramp, or
    /// `set_dacs_zero`.
    pub fn is_ramping(&self) -> bool {
        self.lock().depth > 0
    }

    /// Marks a call that ramps as under way, until what this returns is dropped.
    fn begin(&self) -> RampGuard<'_> {
        self.lock().depth += 1;
        RampGuard(self)
    }

    fn is_stopping(&self) -> bool {
        self.lock().is_stopping
    }

    /// Waits until a moment, or until the ramp is stopped. Returns whether it was stopped.
    fn wait_until(&self, moment: Instant) -> bool {
        let mut state = self.lock();
        loop {
            let left = moment.saturating_duration_since(Instant::now());
            if state.is_stopping || left.is_zero() {
                return state.is_stopping;
            }
            // Waiting lets the lock go and gives it back, so that `stop` can take it.
            let waited = self.state.1.wait_timeout(state, left);
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// The state is two flags: a thread that panicked while it held them left them usable.
    fn lock(&self) -> MutexGuard<'_, RampState> {
        self.state.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Marks a ramp as under way for as long as it lives. The `'a` says it borrows the control
/// it marks, which therefore outlives it.
struct RampGuard<'a>(&'a RampControl);

impl Drop for RampGuard<'_> {
    fn drop(&mut self) {
        let mut state = self.0.lock();
        state.depth = state.depth.saturating_sub(1);
        if state.depth == 0 {
            // A stop is of the ramps under way, not of the next one.
            state.is_stopping = false;
        }
    }
}

struct Module {
    module_type: ModuleType,
    /// By DAC; `None` for one that goes to a new value at once.
    ramps: Vec<Option<Ramp>>,
}

/// An open connection to an SPI rack.
///
/// A rack does not know what modules it holds: name each with [`SpiRack::add_spi_module`]
/// before using it. A DAC is named by the address of its module and its number in it.
pub struct SpiRack {
    controller: Controller,
    modules: BTreeMap<u8, Module>,
    /// The DAC that biases each coupler that was added, by the coupler's name.
    couplers: BTreeMap<String, SpiDac>,
    ramp_control: RampControl,
}

impl SpiRack {
    /// Opens the serial port of a rack's controller, such as `/dev/ttyACM0` or `COM4`, and
    /// unlocks it. `timeout` is how long the rack has to answer anything asked of it, and is
    /// above 0.
    ///
    /// A port that starts with `socket://`, as in `socket://127.0.0.1:5026`, is a TCP socket:
    /// what an emulated rack is on where there is no pseudo-terminal.
    ///
    /// A rack takes one connection at a time: this fails with `Connection` while another has
    /// the port.
    pub fn connect(port: &str, timeout: Duration) -> Result<Self> {
        if timeout.is_zero() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "a timeout is above 0: it is how long the rack has to answer",
            ));
        }
        let controller = Controller::open(port, timeout)?;
        Self::start(controller).map_err(|error| explain_no_rack(port, error))
    }

    /// Speaks to a rack over a stream that is already open.
    // `Box<dyn Stream>` is any type that is a stream, behind a pointer.
    pub fn from_stream(stream: Box<dyn Stream>) -> Result<Self> {
        Self::start(Controller::new(stream))
    }

    fn start(mut controller: Controller) -> Result<Self> {
        controller.unlock()?;
        // Whatever is at the other end has to answer as a rack does.
        controller.get_firmware_version()?;
        Ok(Self {
            controller,
            modules: BTreeMap::new(),
            couplers: BTreeMap::new(),
            ramp_control: RampControl::default(),
        })
    }

    /// The version of the firmware of the controller, as it gives it, such as `v1.6`.
    pub fn get_firmware_version(&mut self) -> Result<String> {
        self.controller.get_firmware_version()
    }

    /// The temperature of the controller, in degrees Celsius.
    pub fn get_temperature(&mut self) -> Result<f64> {
        self.controller.get_temperature()
    }

    /// The positive and the negative battery voltage, in volts.
    pub fn get_battery_voltages(&mut self) -> Result<[f64; 2]> {
        self.controller.get_battery_voltages()
    }

    /// Says that the module at an address, 1 to 15, is of a type, and reads its DACs. Nothing
    /// they output changes.
    ///
    /// The address is set by switches on the module. A rack cannot tell what is at an
    /// address, or whether anything is: this fails only if what answers is not what a module
    /// of the type could answer. An S4g and a D5a answer alike, so one added as the other is
    /// not found out, and is then set to a wrong output: check the type against the module.
    pub fn add_spi_module(&mut self, address: u8, module_type: ModuleType) -> Result<()> {
        self.check_is_free_address(address)?;
        for dac in 0..module_type.get_dac_count() {
            self.read_output(module_type, address, dac)?;
        }
        let ramps = vec![None; usize::from(module_type.get_dac_count())];
        self.modules.insert(address, Module { module_type, ramps });
        Ok(())
    }

    /// Adds the couplers of a configuration, to set the current of each by its name: the S4g that each is on,
    /// unless it was added before, and the ramp of its DAC. Nothing that the rack outputs changes. None is added
    /// if one is on a DAC that another has, or on a module of another type.
    pub fn add_couplers(&mut self, config: &SpiConfig) -> Result<()> {
        for (coupler, dac) in &config.dacs {
            self.check_coupler(config, coupler, *dac)?;
        }
        for (coupler, dac) in &config.dacs {
            self.add_coupler(coupler, *dac)?;
        }
        Ok(())
    }

    /// Sets the current that biases a coupler, in amperes, as [`set_current`](Self::set_current) does.
    ///
    /// It must be within the coupler's `max_current`, either way.
    pub fn set_coupler_current(&mut self, coupler: &str, current: f64) -> Result<()> {
        let dac = self.get_coupler_dac(coupler)?;
        // Not `>`: a current that is not a number is refused too.
        // "God is faithful, who will not allow you to be tempted above what you are able." (1 Corinthians 10:13)
        let is_within = current.abs() <= dac.max_current;
        if !is_within {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{current} A is beyond the max_current of {coupler}, ±{} A",
                    dac.max_current
                ),
            ));
        }
        self.set_current(dac.module, dac.dac, current)
    }

    /// Reads the current that biases a coupler, in amperes.
    pub fn get_coupler_current(&mut self, coupler: &str) -> Result<f64> {
        let dac = self.get_coupler_dac(coupler)?;
        self.get_current(dac.module, dac.dac)
    }

    /// The modules that were added, by address.
    pub fn get_modules(&self) -> BTreeMap<u8, ModuleType> {
        self.modules
            .iter()
            .map(|(&address, module)| (address, module.module_type))
            .collect()
    }

    /// What stops the ramps of this rack, and tells whether one is under way, from another
    /// thread.
    pub fn get_ramp_control(&self) -> RampControl {
        self.ramp_control.clone()
    }

    /// Sets the current a DAC of an S4g outputs, in amperes.
    ///
    /// The current must be within the span of the DAC. It becomes the nearest step of the
    /// span towards the bottom of the span. If the DAC has a ramp, this returns when the ramp
    /// is done, or fails with `Stopped` if it was [stopped](RampControl::stop).
    pub fn set_current(&mut self, module: u8, dac: u8, current: f64) -> Result<()> {
        self.set_value(module, dac, ModuleType::S4g, current)
    }

    /// Reads the current a DAC of an S4g outputs, in amperes.
    pub fn get_current(&mut self, module: u8, dac: u8) -> Result<f64> {
        self.get_value(module, dac, ModuleType::S4g)
    }

    /// Sets the voltage a DAC of a D5a outputs, in volts.
    ///
    /// The voltage must be within the span of the DAC. It becomes the nearest step of the
    /// span. If the DAC has a ramp, this returns when the ramp is done, or fails with
    /// `Stopped` if it was [stopped](RampControl::stop).
    pub fn set_voltage(&mut self, module: u8, dac: u8, voltage: f64) -> Result<()> {
        self.set_value(module, dac, ModuleType::D5a, voltage)
    }

    /// Reads the voltage a DAC of a D5a outputs, in volts.
    pub fn get_voltage(&mut self, module: u8, dac: u8) -> Result<f64> {
        self.get_value(module, dac, ModuleType::D5a)
    }

    /// Changes the span of a DAC, keeping what it outputs: the span and the value change at
    /// the same moment, and the value moves by at most half a step of the new span.
    ///
    /// Fails if the new span does not hold what the DAC outputs.
    pub fn set_span(&mut self, module: u8, dac: u8, span: Span) -> Result<()> {
        let module_type = self.get_module_type(module, dac)?;
        check_is_span_of(span, module_type, module)?;
        let (_, value) = self.read_output(module_type, module, dac)?;
        let Some(code) = span.get_nearest_code(value) else {
            let (unit, (min, max)) = (module_type.get_unit(), span.get_range());
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "dac {dac} of module {module} is at {value} {unit}, outside '{}', which is \
                     {min} {unit} to {max} {unit}; set it to a value in that range first",
                    span.get_name()
                ),
            ));
        };
        let location = module_type.get_location(module, dac);
        dac::write_span_and_code(&mut self.controller, location, span.get_number(), code)?;
        self.check_output(location, module, dac, span, code)
    }

    /// Reads the span of a DAC.
    pub fn get_span(&mut self, module: u8, dac: u8) -> Result<Span> {
        let module_type = self.get_module_type(module, dac)?;
        Ok(self.read_output(module_type, module, dac)?.0)
    }

    /// The smallest change a DAC makes in its span, in amperes or volts.
    pub fn get_stepsize(&mut self, module: u8, dac: u8) -> Result<f64> {
        Ok(self.get_span(module, dac)?.get_stepsize())
    }

    /// Makes a DAC go to each new value in steps, or at once for `None`, which is how a DAC
    /// starts.
    ///
    /// A rate that would take more than a day to cross the widest span of the module is taken
    /// for a mistake, and refused.
    pub fn set_ramp(&mut self, module: u8, dac: u8, ramp: Option<Ramp>) -> Result<()> {
        let module_type = self.get_module_type(module, dac)?;
        if let Some(ramp) = ramp {
            ramp.check()?;
            check_ramp_rate(ramp, module_type)?;
        }
        if let Some(module) = self.modules.get_mut(&module) {
            module.ramps[usize::from(dac)] = ramp;
        }
        Ok(())
    }

    /// The ramp of a DAC; `None` if it goes to a new value at once.
    pub fn get_ramp(&self, module: u8, dac: u8) -> Result<Option<Ramp>> {
        self.get_module_type(module, dac)?;
        Ok(self.find_ramp(module, dac))
    }

    /// Sets every DAC of every module that was added to 0, each by its ramp if it has one.
    ///
    /// Fails with `Stopped` if it was [stopped](RampControl::stop): the DAC that was ramping
    /// stays where it is, and those after it are as they were.
    pub fn set_dacs_zero(&mut self) -> Result<()> {
        // A clone of the same control: the guard would otherwise borrow `self`, which
        // `set_value` changes.
        let control = self.ramp_control.clone();
        // Until this is dropped, when the function returns, a call that ramps is under way.
        let _under_way = control.begin();
        for (module, module_type) in self.get_modules() {
            for dac in 0..module_type.get_dac_count() {
                if control.is_stopping() {
                    return Err(Error::new(
                        ErrorKind::Stopped,
                        format!(
                            "setting the DACs to zero was stopped before dac {dac} of module \
                             {module}; it and those after it are as they were"
                        ),
                    ));
                }
                self.set_value(module, dac, module_type, 0.0)?;
            }
        }
        Ok(())
    }

    /// Checks that a coupler of a configuration can be added: that its DAC gives currents, and is not another's.
    fn check_coupler(&self, config: &SpiConfig, coupler: &str, dac: SpiDac) -> Result<()> {
        for (other, taken) in self.couplers.iter().chain(&config.dacs) {
            if other != coupler && (taken.module, taken.dac) == (dac.module, dac.dac) {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!("{other} and {coupler} are on one DAC: give each its own"),
                ));
            }
        }
        if self.modules.contains_key(&dac.module) {
            self.get_module_type_as(dac.module, dac.dac, ModuleType::S4g)?;
        }
        check_ramp_rate(get_ramp_of(dac), ModuleType::S4g)
    }

    /// Adds a coupler that was checked.
    fn add_coupler(&mut self, coupler: &str, dac: SpiDac) -> Result<()> {
        if !self.modules.contains_key(&dac.module) {
            self.add_spi_module(dac.module, ModuleType::S4g)?;
        }
        self.set_ramp(dac.module, dac.dac, Some(get_ramp_of(dac)))?;
        self.couplers.insert(coupler.to_owned(), dac);
        Ok(())
    }

    /// The DAC of a coupler that was added.
    fn get_coupler_dac(&self, coupler: &str) -> Result<SpiDac> {
        self.couplers.get(coupler).copied().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidInput,
                format!("no coupler '{coupler}' was added; add it with 'add_couplers'"),
            )
        })
    }

    /// Checks that a module can be added at an address.
    fn check_is_free_address(&self, address: u8) -> Result<()> {
        if address == CONTROLLER_ADDRESS || address > MAX_ADDRESS {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("a module is at address 1 to {MAX_ADDRESS}, not {address}"),
            ));
        }
        if let Some(module) = self.modules.get(&address) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "module {address} was already added, as {}",
                    get_name_with_article(module.module_type)
                ),
            ));
        }
        Ok(())
    }

    fn set_value(&mut self, module: u8, dac: u8, expected: ModuleType, value: f64) -> Result<()> {
        let module_type = self.get_module_type_as(module, dac, expected)?;
        let (span, present) = self.read_output(module_type, module, dac)?;
        let Some(code) = span.get_code(value) else {
            let (unit, (min, max)) = (module_type.get_unit(), span.get_range());
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{value} {unit} is outside the span of dac {dac} of module {module}, '{}', \
                     which is {min} {unit} to {max} {unit}",
                    span.get_name()
                ),
            ));
        };
        let location = module_type.get_location(module, dac);
        if let Some(ramp) = self.find_ramp(module, dac) {
            // To the step the DAC ends on: one that is on it already has nowhere to go.
            let is_done = self.ramp(location, span, present, span.get_value(code), ramp)?;
            if !is_done {
                return Err(self.read_stopped_error(module_type, module, dac, value)?);
            }
        }
        dac::write_code(&mut self.controller, location, code)?;
        self.check_output(location, module, dac, span, code)
    }

    /// The ramp of a DAC, or `None` if it has none or there is no such module.
    fn find_ramp(&self, module: u8, dac: u8) -> Option<Ramp> {
        // `?` returns `None` from the function if no module is at the address.
        self.modules.get(&module)?.ramps[usize::from(dac)]
    }

    /// The error for a ramp to `value` that was stopped, which says where the DAC was left.
    /// Fails if that cannot be read.
    fn read_stopped_error(
        &mut self,
        module_type: ModuleType,
        module: u8,
        dac: u8,
        value: f64,
    ) -> Result<Error> {
        let (_, reached) = self.read_output(module_type, module, dac)?;
        let unit = module_type.get_unit();
        Ok(Error::new(
            ErrorKind::Stopped,
            format!(
                "the ramp of dac {dac} of module {module} to {value} {unit} was \
                 stopped; the DAC is at {reached} {unit}"
            ),
        ))
    }

    /// Reads a DAC back after it was written to. Nothing at the address, or something that
    /// does not take what a module takes, does not answer with what was written.
    fn check_output(
        &mut self,
        location: DacLocation,
        module: u8,
        dac: u8,
        span: Span,
        code: u32,
    ) -> Result<()> {
        let read = dac::read_output(&mut self.controller, location)?;
        if read == (span.get_number(), code) {
            return Ok(());
        }
        let name = get_name_with_article(span.get_module_type());
        Err(Error::new(
            ErrorKind::Protocol,
            format!(
                "dac {dac} of module {module} was set to code {code} in span number {} and reads \
                 back code {} in span number {}; is {name} at address {module}?",
                span.get_number(),
                read.1,
                read.0
            ),
        ))
    }

    /// Steps the output towards a value, to one step short of it. Returns whether it got
    /// there: it did not if the ramp was stopped.
    fn ramp(
        &mut self,
        location: DacLocation,
        span: Span,
        start: f64,
        end: f64,
        ramp: Ramp,
    ) -> Result<bool> {
        let change = end - start;
        // More steps than the DAC has codes would repeat codes.
        let step_count = (change.abs() / ramp.max_step)
            .ceil()
            .min(f64::from(CODE_COUNT));
        if step_count < 1.0 {
            return Ok(true);
        }
        let duration = get_ramp_duration(change, ramp.rate)?;
        let step_count = step_count as u32;
        // Until this is dropped, on any return, the ramp is under way.
        let _under_way = self.ramp_control.begin();
        // Each step has its moment, so that what a step takes does not add up.
        let begin = Instant::now();
        for step in 1..=step_count {
            let part = f64::from(step) / f64::from(step_count);
            if self.ramp_control.wait_until(begin + duration.mul_f64(part)) {
                return Ok(false);
            }
            if step < step_count
                && let Some(code) = span.get_code(start + change * part)
            {
                dac::write_code(&mut self.controller, location, code)?;
            }
        }
        Ok(true)
    }

    fn get_value(&mut self, module: u8, dac: u8, expected: ModuleType) -> Result<f64> {
        let module_type = self.get_module_type_as(module, dac, expected)?;
        Ok(self.read_output(module_type, module, dac)?.1)
    }

    /// The span and the value a DAC outputs.
    fn read_output(&mut self, module_type: ModuleType, module: u8, dac: u8) -> Result<(Span, f64)> {
        let location = module_type.get_location(module, dac);
        let (number, code) = dac::read_output(&mut self.controller, location)?;
        let Some(span) = Span::from_number(module_type, number) else {
            let name = get_name_with_article(module_type);
            return Err(Error::new(
                ErrorKind::Protocol,
                format!(
                    "dac {dac} of module {module} answers that its span is number {number}, \
                     which {name} does not have; is the module at address {module} {name}?"
                ),
            ));
        };
        Ok((span, span.get_value(code)))
    }

    fn get_module_type_as(&self, module: u8, dac: u8, expected: ModuleType) -> Result<ModuleType> {
        let module_type = self.get_module_type(module, dac)?;
        if module_type != expected {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "module {module} is {}, which outputs {}, not {}",
                    get_name_with_article(module_type),
                    get_quantity(module_type),
                    get_quantity(expected)
                ),
            ));
        }
        Ok(module_type)
    }

    /// The type of a module that was added, having checked that it has the DAC.
    fn get_module_type(&self, module: u8, dac: u8) -> Result<ModuleType> {
        let Some(added) = self.modules.get(&module) else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("no module was added at address {module}; add it with 'add_spi_module'"),
            ));
        };
        let module_type = added.module_type;
        if dac >= module_type.get_dac_count() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{} has dacs 0 to {}, not {dac}",
                    get_name_with_article(module_type),
                    module_type.get_dac_count() - 1
                ),
            ));
        }
        Ok(module_type)
    }
}

/// What to say of a port where no rack was found: what answered, if anything, was not one.
fn explain_no_rack(port: &str, error: Error) -> Error {
    match error.kind {
        ErrorKind::Timeout => Error::new(
            ErrorKind::Timeout,
            format!("nothing answered on '{port}' in time; is it an SPI rack?"),
        ),
        // A socket is closed from the other end to a second connection.
        ErrorKind::Connection if port.starts_with(SOCKET_PREFIX) => Error::new(
            ErrorKind::Connection,
            format!(
                "'{port}' closed the connection before it answered: {}; a rack takes one \
                 connection at a time",
                error.message
            ),
        ),
        _ => error,
    }
}

/// Checks that a span is one that the module at an address has.
fn check_is_span_of(span: Span, module_type: ModuleType, module: u8) -> Result<()> {
    if span.get_module_type() != module_type {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "'{}' is a span of {}; module {module} is {}, which has {}",
                span.get_name(),
                get_name_with_article(span.get_module_type()),
                get_name_with_article(module_type),
                get_span_names(module_type)
            ),
        ));
    }
    Ok(())
}

/// The ramp of a coupler's DAC.
fn get_ramp_of(dac: SpiDac) -> Ramp {
    Ramp {
        rate: dac.ramp_rate,
        max_step: dac.ramp_max_step,
    }
}

/// Refuses a rate that would take more than a day to cross the widest span of a module.
fn check_ramp_rate(ramp: Ramp, module_type: ModuleType) -> Result<()> {
    let widest = get_widest_range(module_type);
    if widest / ramp.rate > MAX_RAMP_DURATION.as_secs_f64() {
        let unit = module_type.get_unit();
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a ramp at a rate of {} {unit} a second takes more than a day to cross \
                 the {widest} {unit} of {}; is the rate in {unit} a second?",
                ramp.rate,
                get_name_with_article(module_type)
            ),
        ));
    }
    Ok(())
}

/// How long a ramp takes to change an output by `change` at `rate` a second.
fn get_ramp_duration(change: f64, rate: f64) -> Result<Duration> {
    match Duration::try_from_secs_f64(change.abs() / rate) {
        Ok(duration) if duration <= MAX_RAMP_DURATION => Ok(duration),
        _ => Err(Error::new(
            ErrorKind::InvalidInput,
            format!("a ramp at a rate of {rate} takes more than a day"),
        )),
    }
}

fn get_name_with_article(module_type: ModuleType) -> &'static str {
    match module_type {
        ModuleType::S4g => "an S4g",
        ModuleType::D5a => "a D5a",
    }
}

/// The width of the widest span of a module, in amperes or volts.
fn get_widest_range(module_type: ModuleType) -> f64 {
    let mut widest: f64 = 0.0;
    for span in module_type.get_spans() {
        let (min, max) = span.get_range();
        widest = widest.max(max - min);
    }
    widest
}

fn get_quantity(module_type: ModuleType) -> &'static str {
    match module_type {
        ModuleType::S4g => "currents",
        ModuleType::D5a => "voltages",
    }
}

fn get_span_names(module_type: ModuleType) -> String {
    let names: Vec<&str> = module_type
        .get_spans()
        .iter()
        .map(|span| span.get_name())
        .collect();
    names.join(", ")
}
