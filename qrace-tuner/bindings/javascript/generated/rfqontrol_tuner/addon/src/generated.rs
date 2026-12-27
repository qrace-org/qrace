// This code is part of rfqontrol-tuner.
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
//
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

//! The functions of the library for JavaScript, over Node-API.

// What is shared by every ABI is here whole, whether this one uses it or not.
#![allow(dead_code, unused_imports)]
#![allow(clippy::too_many_arguments)]

use std::any::Any;
use std::ffi::{CStr, CString, c_char, c_void};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError};

use napi::bindgen_prelude::{AsyncTask, BigInt, Float64ArraySlice, ToNapiValue, TypeName};
use napi::{Env, Error, Result, Status, Task, ValueType, sys};
use napi_derive::napi;

// Links the library, whose functions are declared below as C has them.
use rfqontrol_tuner_ffi as _;

/// What the message of a failure of the library starts with. The rest is JSON: its kind,
/// message, line, column and detail, which `index.js` makes the error of.
const ERROR_MARK: &str = "rfqontrol_tuner-error:";

/// The largest whole number below which JavaScript's numbers hold every whole number.
const MOST_WHOLE_NUMBER: f64 = 9_007_199_254_740_991.0;

/// The number of the handle made last.
static LAST_NUMBER: AtomicU64 = AtomicU64::new(0);

/// What frees the handle a pointer is to.
type Free = unsafe extern "C" fn(*mut c_void);

/// Something the library keeps and JavaScript points to. It is freed when it is closed, or
/// when JavaScript lets go of it.
pub struct Handle {
    /// Null once freed. A call locks it to write for as long as it uses the handle, or only to
    /// read if other calls may use it at the same time.
    pointer: RwLock<*mut c_void>,
    is_shared: bool,
    is_closed: AtomicBool,
    /// What a call that takes several handles orders them by to wait for each: see `Holds`.
    /// No two handles have one number, and it never changes.
    number: u64,
    free: Free,
    type_name: &'static str,
}

// SAFETY: the pointer is used under its lock, by one thread at a time unless the library lets
// several, and freed when no other uses it. The library lets that be on another thread than
// made it.
unsafe impl Send for Handle {}
// SAFETY: as above.
unsafe impl Sync for Handle {}

impl Handle {
    /// Closes the handle: now if no call is using it, else when that call returns.
    fn close(&self) {
        self.is_closed.store(true, Ordering::SeqCst);
        self.free_if_closed();
    }

    /// Frees a closed handle that no call is using. Each call does this as it ends, so the last
    /// of them frees it.
    fn free_if_closed(&self) {
        if !self.is_closed.load(Ordering::SeqCst) {
            return;
        }
        if let Ok(mut pointer) = self.pointer.try_write() {
            self.free_pointer(&mut pointer);
        }
    }

    fn free_pointer(&self, pointer: &mut *mut c_void) {
        if pointer.is_null() {
            return;
        }
        // SAFETY: the pointer is the library's, not yet freed, and no call is using it, as
        // the caller holds its lock.
        unsafe { (self.free)(*pointer) };
        *pointer = ptr::null_mut();
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let mut pointer = match self.pointer.get_mut() {
            Ok(pointer) => *pointer,
            Err(poisoned) => **poisoned.get_ref(),
        };
        self.free_pointer(&mut pointer);
    }
}

/// A handle in the hands of one call. A close asked for meanwhile is done when this drops.
struct Held<'a> {
    handle: &'a Handle,
    pointer: *mut c_void,
    /// None once the call is done with the handle.
    lock: Option<Lock<'a>>,
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        drop(self.lock.take());
        self.handle.free_if_closed();
    }
}

impl<'a> Held<'a> {
    /// Takes the handle for one call. A call off the event loop waits for a handle in use, and
    /// one on it is refused, unless calls may share the handle.
    fn new(handle: &'a Handle, is_waiting: bool) -> Result<Self> {
        if handle.is_closed.load(Ordering::SeqCst) {
            return Err(get_closed_error(handle));
        }
        let lock = Lock::new(handle, is_waiting)?;
        let held = Held {
            handle,
            pointer: lock.get_pointer(),
            lock: Some(lock),
        };
        // The handle may have been closed while this call waited for it. The call it waited
        // for has then freed it, or this one does as `held` drops.
        if held.pointer.is_null() || handle.is_closed.load(Ordering::SeqCst) {
            return Err(get_closed_error(handle));
        }
        Ok(held)
    }
}

/// The lock of a handle's pointer: for one call alone, or beside others that share it.
enum Lock<'a> {
    Alone(RwLockWriteGuard<'a, *mut c_void>),
    Shared(RwLockReadGuard<'a, *mut c_void>),
}

impl<'a> Lock<'a> {
    fn new(handle: &'a Handle, is_waiting: bool) -> Result<Self> {
        let pointer = &handle.pointer;
        match (handle.is_shared, is_waiting) {
            (true, true) => (pointer.read().map(Lock::Shared))
                .map_err(|error| get_lock_error(handle, error.into())),
            (true, false) => (pointer.try_read().map(Lock::Shared))
                .map_err(|error| get_lock_error(handle, error)),
            (false, true) => (pointer.write().map(Lock::Alone))
                .map_err(|error| get_lock_error(handle, error.into())),
            (false, false) => (pointer.try_write().map(Lock::Alone))
                .map_err(|error| get_lock_error(handle, error)),
        }
    }

    fn get_pointer(&self) -> *mut c_void {
        match self {
            Lock::Alone(pointer) => **pointer,
            Lock::Shared(pointer) => **pointer,
        }
    }
}

/// The handles a call holds, so that none is freed or used by another call under it.
struct Holds<'a> {
    held: Vec<Held<'a>>,
}

impl<'a> Holds<'a> {
    /// Holds every handle given, each with the name of the type it must be, until this drops;
    /// or none if one is refused, as those held by then drop.
    ///
    /// They are taken in the order of their numbers, whatever the order they are given in: two
    /// calls that took the same two handles in opposite orders would wait for each other
    /// without end.
    fn new(given: &[(&'a Option<Arc<Handle>>, &str)], is_waiting: bool) -> Result<Self> {
        let mut handles: Vec<&'a Handle> = Vec::new();
        for (handle, type_name) in given {
            let Some(handle) = handle else {
                continue;
            };
            if handle.type_name != *type_name {
                let message = format!("a {} was passed for a {type_name}", handle.type_name);
                return Err(get_usage_error(message));
            }
            handles.push(handle);
        }
        handles.sort_by_key(|handle| handle.number);
        // A handle passed twice to one call is held once: its lock cannot be taken again.
        handles.dedup_by_key(|handle| handle.number);
        let mut holds = Holds { held: Vec::new() };
        for handle in handles {
            holds.held.push(Held::new(handle, is_waiting)?);
        }
        Ok(holds)
    }

    /// The pointer of a handle this holds; null for no handle.
    fn get_pointer(&self, handle: &Option<Arc<Handle>>) -> *mut c_void {
        if let Some(handle) = handle {
            for held in &self.held {
                if held.handle.number == handle.number {
                    return held.pointer;
                }
            }
        }
        ptr::null_mut()
    }
}

/// A handle as JavaScript holds it. `index.js` wraps it in the class of its type.
#[napi]
pub struct NativeHandle {
    handle: Arc<Handle>,
}

#[napi]
impl NativeHandle {
    #[napi]
    pub fn close(&self) {
        self.handle.close();
    }

    #[napi(getter, js_name = "isClosed")]
    pub fn is_closed(&self) -> bool {
        self.handle.is_closed.load(Ordering::SeqCst)
    }
}

fn make_handle(
    pointer: *mut c_void,
    free: Free,
    type_name: &'static str,
    is_shared: bool,
) -> NativeHandle {
    let handle = Handle {
        pointer: RwLock::new(pointer),
        is_shared,
        is_closed: AtomicBool::new(false),
        number: LAST_NUMBER.fetch_add(1, Ordering::SeqCst) + 1,
        free,
        type_name,
    };
    NativeHandle {
        handle: Arc::new(handle),
    }
}

/// The handle behind what JavaScript passed, to keep through a call that outlives it.
fn share(handle: Option<&NativeHandle>) -> Option<Arc<Handle>> {
    handle.map(|native| native.handle.clone())
}

/// What a call's arguments point to, kept until the call has returned.
#[derive(Default)]
struct Arena {
    texts: Vec<CString>,
    // The arrays hold values of many types, so each is kept as a box of any type: nothing
    // reads it again, it is only kept from being freed.
    arrays: Vec<Box<dyn Any>>,
}

impl Arena {
    /// The text as C reads it, or null for none.
    fn text(&mut self, text: &Option<String>) -> Result<*const c_char> {
        let Some(text) = text else {
            return Ok(ptr::null());
        };
        let Ok(copy) = CString::new(text.as_str()) else {
            return Err(get_usage_error("a text has a zero byte in it".to_owned()));
        };
        let pointer = copy.as_ptr();
        self.texts.push(copy);
        Ok(pointer)
    }

    /// A pointer to the values, or null for none: an empty array is passed as null. `T` is
    /// the type of a value, and `'static` says it borrows nothing, as what is kept must not.
    fn array<T: 'static>(&mut self, values: Vec<T>) -> *const T {
        if values.is_empty() {
            return ptr::null();
        }
        // The values stay where they are when the vector that owns them moves.
        let pointer = values.as_ptr();
        self.arrays.push(Box::new(values));
        pointer
    }

    /// A pointer to one value.
    fn value<T: 'static>(&mut self, value: T) -> *const T {
        self.array(vec![value])
    }
}

/// A call that may take long, run off the event loop. JavaScript gets a promise of what it
/// returns.
pub struct LongCall<T> {
    // The call, as a function to run once on another thread (`Send`). It is boxed as each
    // call is a function of its own type, and taken out of the `Option` when it is run.
    run: Option<Box<dyn FnOnce() -> Result<T> + Send>>,
}

impl<T> LongCall<T> {
    /// Starts `run` off the event loop. `T` is what it returns: something Node-API can give
    /// to JavaScript (`ToNapiValue`, `TypeName`) from another thread (`Send`).
    fn start(run: impl FnOnce() -> Result<T> + Send + 'static) -> AsyncTask<LongCall<T>>
    where
        T: ToNapiValue + TypeName + Send + 'static,
    {
        AsyncTask::new(LongCall {
            run: Some(Box::new(run)),
        })
    }
}

impl<T: ToNapiValue + TypeName + Send + 'static> Task for LongCall<T> {
    type Output = T;
    type JsValue = T;

    fn compute(&mut self) -> Result<T> {
        match self.run.take() {
            Some(run) => run(),
            None => Err(get_usage_error("a call was run twice".to_owned())),
        }
    }

    fn resolve(&mut self, _env: Env, output: T) -> Result<T> {
        Ok(output)
    }
}

/// The error of a caller who passed what cannot be passed on to the library.
fn get_usage_error(message: String) -> Error {
    Error::new(Status::InvalidArg, message)
}

fn get_closed_error(handle: &Handle) -> Error {
    get_usage_error(format!("the {} is closed", handle.type_name))
}

/// The error of a call that could not have a handle's lock. `Guard` is what it would have had.
fn get_lock_error<Guard>(handle: &Handle, error: TryLockError<Guard>) -> Error {
    let type_name = handle.type_name;
    get_usage_error(match error {
        TryLockError::WouldBlock => {
            format!("the {type_name} is in use by a call that has not returned")
        }
        TryLockError::Poisoned(_) => format!("a call that used the {type_name} broke off"),
    })
}

/// The error of a call the library refused or failed, for `index.js` to read.
fn get_library_error(
    kind: i32,
    message: Option<String>,
    line: u32,
    column: u32,
    detail: Option<String>,
) -> Error {
    let fields = serde_json::json!({
        "kind": kind,
        "message": message.unwrap_or_default(),
        "line": line,
        "column": column,
        "detail": detail,
    });
    Error::new(Status::GenericFailure, format!("{ERROR_MARK}{fields}"))
}

/// The number JavaScript gave, if it is a whole one from `least` to `most`. JavaScript has
/// one kind of number, so -1 and 1.5 arrive where C takes an unsigned whole number, and
/// would be passed on as 4294967295 and 1.
fn to_whole(name: &str, value: f64, least: f64, most: f64) -> Result<f64> {
    // Neither infinity nor what is not a number has a fraction of 0.
    if value.fract() != 0.0 || value < least || value > most {
        return Err(get_range_error(name, &format!("a whole number from {least} to {most}")));
    }
    Ok(value)
}

// In each function below the cast is exact: the number is whole and in the type's range.

fn to_u8(name: &str, value: f64) -> Result<u8> {
    Ok(to_whole(name, value, 0.0, f64::from(u8::MAX))? as u8)
}

fn to_u16(name: &str, value: f64) -> Result<u16> {
    Ok(to_whole(name, value, 0.0, f64::from(u16::MAX))? as u16)
}

fn to_u32(name: &str, value: f64) -> Result<u32> {
    Ok(to_whole(name, value, 0.0, f64::from(u32::MAX))? as u32)
}

fn to_i32(name: &str, value: f64) -> Result<i32> {
    Ok(to_whole(name, value, f64::from(i32::MIN), f64::from(i32::MAX))? as i32)
}

fn to_usize(name: &str, value: f64) -> Result<usize> {
    Ok(to_whole(name, value, 0.0, MOST_WHOLE_NUMBER)? as usize)
}

fn to_u64(name: &str, value: &BigInt) -> Result<u64> {
    let (is_negative, number, is_exact) = value.get_u64();
    if is_negative || !is_exact {
        return Err(get_range_error(name, "from 0 to 2^64 - 1"));
    }
    Ok(number)
}

fn to_i64(name: &str, value: &BigInt) -> Result<i64> {
    let (number, is_exact) = value.get_i64();
    if !is_exact {
        return Err(get_range_error(name, "from -2^63 to 2^63 - 1"));
    }
    Ok(number)
}

/// A size as JavaScript's number, which is exact up to `MOST_WHOLE_NUMBER`: no array is
/// longer.
fn from_usize(value: usize) -> f64 {
    value as f64
}

fn get_range_error(name: &str, range: &str) -> Error {
    get_usage_error(format!("{name} is not {range}"))
}

/// The value of an enum, if the enum has it. The library must not be given any other.
fn check_enum(type_name: &str, values: &[i32], value: f64) -> Result<i32> {
    match to_i32(type_name, value) {
        Ok(whole) if values.contains(&whole) => Ok(whole),
        _ => Err(get_usage_error(format!("{type_name} has no variant {value}"))),
    }
}

/// The one length of the arrays that share it. An empty array is left out, so only those
/// with values must be as long as each other.
fn get_length(name: &str, lengths: &[usize]) -> Result<usize> {
    let longest = lengths.iter().copied().max().unwrap_or(0);
    for length in lengths {
        if *length != 0 && *length != longest {
            let message = format!("the arrays counted by {name} have {length} and {longest} values");
            return Err(get_usage_error(message));
        }
    }
    Ok(longest)
}

/// Refuses an array that does not fit the place C has for it.
fn check_size(name: &str, length: usize, size: usize, is_exact: bool) -> Result<()> {
    if length > size || (is_exact && length != size) {
        let wanted = if is_exact { "exactly" } else { "at most" };
        let message = format!("{name} takes {wanted} {size} values, not {length}");
        return Err(get_usage_error(message));
    }
    Ok(())
}

/// The numbers of an array that a function gives, which JavaScript gets as a `Float64Array`.
pub struct Floats(Vec<f64>);

impl ToNapiValue for Floats {
    /// Copies the numbers to memory of JavaScript's own. Memory of Rust's would be freed only
    /// when the event loop turns, so a loop that reads many arrays would fill the computer's.
    ///
    /// # Safety
    ///
    /// `env` is the environment of the call that returns the numbers.
    unsafe fn to_napi_value(env: sys::napi_env, floats: Self) -> Result<sys::napi_value> {
        let copy = Float64ArraySlice::copy_from(&Env::from_raw(env), &floats.0)?;
        // SAFETY: the environment is that of the call, as the caller promises.
        unsafe { ToNapiValue::to_napi_value(env, copy) }
    }
}

impl TypeName for Floats {
    fn type_name() -> &'static str {
        "Float64Array"
    }

    fn value_type() -> ValueType {
        ValueType::Object
    }
}

/// A copy of the text C keeps at a pointer, or none for null.
///
/// # Safety
///
/// The pointer is null or to zero-terminated text.
unsafe fn read_text(pointer: *const c_char) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    // SAFETY: the pointer is to zero-terminated text, as the caller promises.
    let text = unsafe { CStr::from_ptr(pointer) };
    Some(text.to_string_lossy().into_owned())
}

/// A copy of the `count` values C keeps at a pointer: none if the pointer is null.
///
/// # Safety
///
/// The pointer is null or to `count` values.
unsafe fn read_array<T: Copy>(pointer: *const T, count: usize) -> Vec<T> {
    if pointer.is_null() {
        return Vec::new();
    }
    // SAFETY: the pointer is to `count` values, as the caller promises.
    let values = unsafe { std::slice::from_raw_parts(pointer, count) };
    values.to_vec()
}

mod library {
    use std::ffi::{c_char, c_void};

    use super::*;

    unsafe extern "C" {
        pub fn rfq_tuner_analyse(node: *const c_char, dataset: *mut c_void, element: *const c_char, fits: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_close(session: *mut c_void);
        pub fn rfq_tuner_dataset_free(dataset: *mut c_void);
        pub fn rfq_tuner_dataset_get_attributes(dataset: *mut c_void, attributes: *mut *const c_char) -> i32;
        pub fn rfq_tuner_dataset_get_axis(dataset: *mut c_void, index: usize, axis: *mut RfqTunerAxisNative) -> i32;
        pub fn rfq_tuner_dataset_get_axis_count(dataset: *mut c_void, count: *mut usize) -> i32;
        pub fn rfq_tuner_dataset_get_variable(dataset: *mut c_void, index: usize, variable: *mut RfqTunerVariableNative) -> i32;
        pub fn rfq_tuner_dataset_get_variable_count(dataset: *mut c_void, count: *mut usize) -> i32;
        pub fn rfq_tuner_dataset_read(path: *const c_char, dataset: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_device_config_free(config: *mut c_void);
        pub fn rfq_tuner_device_config_read(text: *const c_char, format: i32, config: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_device_config_to_json(config: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn rfq_tuner_device_state_free(state: *mut c_void);
        pub fn rfq_tuner_device_state_read(text: *const c_char, format: i32, state: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_device_state_to_json(state: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn rfq_tuner_fits_free(fits: *mut c_void);
        pub fn rfq_tuner_fits_get(fits: *mut c_void, index: usize, fit: *mut RfqTunerFitNative) -> i32;
        pub fn rfq_tuner_fits_get_count(fits: *mut c_void, count: *mut usize) -> i32;
        pub fn rfq_tuner_free_string(text: *mut c_char);
        pub fn rfq_tuner_get_device_file(session: *mut c_void, openpulse: *mut *mut c_char) -> i32;
        pub fn rfq_tuner_get_device_state(session: *mut c_void, state: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_hardware_config_free(config: *mut c_void);
        pub fn rfq_tuner_hardware_config_read(text: *const c_char, format: i32, config: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_hardware_config_to_json(config: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn rfq_tuner_last_error_message() -> *const c_char;
        pub fn rfq_tuner_node_config_free(config: *mut c_void);
        pub fn rfq_tuner_node_config_read(text: *const c_char, format: i32, config: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_node_config_to_json(config: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn rfq_tuner_open(config: *mut c_void, session: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_run_free(run: *mut c_void);
        pub fn rfq_tuner_run_get(run: *mut c_void, index: usize, outcome: *mut RfqTunerOutcomeNative) -> i32;
        pub fn rfq_tuner_run_get_count(run: *mut c_void, count: *mut usize) -> i32;
        pub fn rfq_tuner_run_get_dataset(run: *mut c_void, dataset: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_run_get_fits(run: *mut c_void, index: usize, fits: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_run_get_node(run: *mut c_void, node: *mut *const c_char) -> i32;
        pub fn rfq_tuner_run_node(session: *mut c_void, node: *const c_char, run: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_session_config_add_cluster(config: *mut c_void, name: *const c_char, address: *const c_char) -> i32;
        pub fn rfq_tuner_session_config_add_dependency(config: *mut c_void, node: *const c_char, nodes: *const *const c_char, node_count: usize) -> i32;
        pub fn rfq_tuner_session_config_free(config: *mut c_void);
        pub fn rfq_tuner_session_config_new(qubits: *const *const c_char, qubit_count: usize, device_config: *mut c_void, hardware_config: *mut c_void, config: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_session_config_set_couplers(config: *mut c_void, couplers: *const *const c_char, coupler_count: usize) -> i32;
        pub fn rfq_tuner_session_config_set_node_config(config: *mut c_void, node_config: *mut c_void) -> i32;
        pub fn rfq_tuner_session_config_set_output(config: *mut c_void, output: *const c_char) -> i32;
        pub fn rfq_tuner_session_config_set_spi(config: *mut c_void, spi_config: *mut c_void, spi_port: *const c_char) -> i32;
        pub fn rfq_tuner_session_config_set_start(config: *mut c_void, start: *mut c_void) -> i32;
        pub fn rfq_tuner_session_config_set_timeout(config: *mut c_void, timeout_ms: u64) -> i32;
        pub fn rfq_tuner_spi_config_free(config: *mut c_void);
        pub fn rfq_tuner_spi_config_read(text: *const c_char, format: i32, config: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_spi_config_to_json(config: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn rfq_tuner_start_nodes(session: *mut c_void, nodes: *const *const c_char, node_count: usize, tune: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_start_tune(session: *mut c_void, target: *const c_char, tune: *mut *mut c_void) -> i32;
        pub fn rfq_tuner_stop(session: *mut c_void);
        pub fn rfq_tuner_tune_advance(tune: *mut c_void, has_event: *mut bool) -> i32;
        pub fn rfq_tuner_tune_end(tune: *mut c_void) -> i32;
        pub fn rfq_tuner_tune_free(tune: *mut c_void);
        pub fn rfq_tuner_tune_get_event(tune: *mut c_void, event: *mut RfqTunerEventNative) -> i32;
        pub fn rfq_tuner_tune_get_run(tune: *mut c_void, run: *mut *mut c_void) -> i32;
    }
}

const RFQ_FORMAT_VALUES: [i32; 3] = [0, 1, 2];

const RFQ_TUNER_EVENT_KIND_VALUES: [i32; 2] = [0, 1];

const RFQ_TUNER_STATUS_VALUES: [i32; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RfqTunerAxisNative {
    name: *const c_char,
    values: *const f64,
    length: usize,
    attributes: *const c_char,
}

impl RfqTunerAxisNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct RfqTunerAxis {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "values")]
    pub values: Vec<f64>,
    #[napi(js_name = "attributes")]
    pub attributes: Option<String>,
}

impl RfqTunerAxis {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &RfqTunerAxisNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let values_read_native = unsafe { read_array(native.values, native.length) };
        let mut values_read = Vec::new();
        for item in &values_read_native {
            let read = *item;
            values_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let attributes_read = unsafe { read_text(native.attributes) };
        Ok(Self {
            name: name_read,
            values: values_read,
            attributes: attributes_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RfqTunerEventNative {
    kind: i32,
    node: *const c_char,
    elements: *const *const c_char,
    element_count: usize,
}

impl RfqTunerEventNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct RfqTunerEvent {
    #[napi(js_name = "kind")]
    pub kind: f64,
    #[napi(js_name = "node")]
    pub node: Option<String>,
    #[napi(js_name = "elements")]
    pub elements: Vec<Option<String>>,
}

impl RfqTunerEvent {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &RfqTunerEventNative) -> Result<Self> {
        let kind_read = f64::from(native.kind);
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let node_read = unsafe { read_text(native.node) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let elements_read_native = unsafe { read_array(native.elements, native.element_count) };
        let mut elements_read = Vec::new();
        for item in &elements_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { read_text(*item) };
            elements_read.push(read);
        }
        Ok(Self {
            kind: kind_read,
            node: node_read,
            elements: elements_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RfqTunerFitNative {
    name: *const c_char,
    value: f64,
    error: f64,
    has_error: bool,
}

impl RfqTunerFitNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct RfqTunerFit {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "value")]
    pub value: f64,
    #[napi(js_name = "error")]
    pub error: f64,
    #[napi(js_name = "hasError")]
    pub has_error: bool,
}

impl RfqTunerFit {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &RfqTunerFitNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        let value_read = native.value;
        let error_read = native.error;
        let has_error_read = native.has_error;
        Ok(Self {
            name: name_read,
            value: value_read,
            error: error_read,
            has_error: has_error_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RfqTunerOutcomeNative {
    element: *const c_char,
    status: i32,
    message: *const c_char,
}

impl RfqTunerOutcomeNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct RfqTunerOutcome {
    #[napi(js_name = "element")]
    pub element: Option<String>,
    #[napi(js_name = "status")]
    pub status: f64,
    #[napi(js_name = "message")]
    pub message: Option<String>,
}

impl RfqTunerOutcome {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &RfqTunerOutcomeNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let element_read = unsafe { read_text(native.element) };
        let status_read = f64::from(native.status);
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let message_read = unsafe { read_text(native.message) };
        Ok(Self {
            element: element_read,
            status: status_read,
            message: message_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RfqTunerVariableNative {
    name: *const c_char,
    axes: *const *const c_char,
    axis_count: usize,
    real: *const f64,
    imaginary: *const f64,
    length: usize,
    attributes: *const c_char,
}

impl RfqTunerVariableNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct RfqTunerVariable {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "axes")]
    pub axes: Vec<Option<String>>,
    #[napi(js_name = "real")]
    pub real: Vec<f64>,
    #[napi(js_name = "imaginary")]
    pub imaginary: Vec<f64>,
    #[napi(js_name = "attributes")]
    pub attributes: Option<String>,
}

impl RfqTunerVariable {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &RfqTunerVariableNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let axes_read_native = unsafe { read_array(native.axes, native.axis_count) };
        let mut axes_read = Vec::new();
        for item in &axes_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { read_text(*item) };
            axes_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let real_read_native = unsafe { read_array(native.real, native.length) };
        let mut real_read = Vec::new();
        for item in &real_read_native {
            let read = *item;
            real_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let imaginary_read_native = unsafe { read_array(native.imaginary, native.length) };
        let mut imaginary_read = Vec::new();
        for item in &imaginary_read_native {
            let read = *item;
            imaginary_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let attributes_read = unsafe { read_text(native.attributes) };
        Ok(Self {
            name: name_read,
            axes: axes_read,
            real: real_read,
            imaginary: imaginary_read,
            attributes: attributes_read,
        })
    }
}

fn check(status: i32) -> Result<()> {
    if status == 0 {
        return Ok(());
    }
    // SAFETY: the functions take nothing, and the text they give is the library's and
    // stays until this thread calls it again.
    unsafe {
        let message = read_text(library::rfq_tuner_last_error_message());
        let line = 0;
        let column = 0;
        let detail = None;
        Err(get_library_error(status, message, line, column, detail))
    }
}

/// A copy of a text the library gave away, which is then freed.
///
/// # Safety
///
/// The pointer is null or to a text the library gave away, not yet freed.
unsafe fn take_text(pointer: *mut c_char) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    // SAFETY: the pointer is to a text of the library's, as the caller promises.
    let text = unsafe { read_text(pointer) };
    // SAFETY: the text is the caller's to free, and is not read after.
    unsafe { library::rfq_tuner_free_string(pointer) };
    text
}

#[napi(js_name = "rfqTunerAnalyse")]
pub fn rfq_tuner_analyse(node: Option<String>, dataset: Option<&NativeHandle>, element: Option<String>) -> AsyncTask<LongCall<NativeHandle>> {
    let dataset = share(dataset);
    LongCall::start(move || call_rfq_tuner_analyse(node, dataset, element, true))
}

fn call_rfq_tuner_analyse(node: Option<String>, dataset: Option<Arc<Handle>>, element: Option<String>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&dataset, "RfqTunerDataset")], is_waiting)?;
    let node_native = arena.text(&node)?;
    let dataset_native = holds.get_pointer(&dataset);
    let element_native = arena.text(&element)?;
    let mut fits_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_analyse(node_native, dataset_native, element_native, &mut fits_native) };
    check(status)?;
    let fits_read = make_handle(fits_native, library::rfq_tuner_fits_free, "RfqTunerFits", true);
    Ok(fits_read)
}

#[napi(js_name = "rfqTunerDatasetGetAttributes")]
pub fn rfq_tuner_dataset_get_attributes(dataset: Option<&NativeHandle>) -> Result<Option<String>> {
    let dataset = share(dataset);
    call_rfq_tuner_dataset_get_attributes(dataset, false)
}

fn call_rfq_tuner_dataset_get_attributes(dataset: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&dataset, "RfqTunerDataset")], is_waiting)?;
    let dataset_native = holds.get_pointer(&dataset);
    let mut attributes_native: *const c_char = ptr::null();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_dataset_get_attributes(dataset_native, &mut attributes_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let attributes_read = unsafe { read_text(attributes_native) };
    Ok(attributes_read)
}

#[napi(js_name = "rfqTunerDatasetGetAxis")]
pub fn rfq_tuner_dataset_get_axis(dataset: Option<&NativeHandle>, index: f64) -> Result<RfqTunerAxis> {
    let dataset = share(dataset);
    call_rfq_tuner_dataset_get_axis(dataset, index, false)
}

fn call_rfq_tuner_dataset_get_axis(dataset: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<RfqTunerAxis> {
    let holds = Holds::new(&[(&dataset, "RfqTunerDataset")], is_waiting)?;
    let dataset_native = holds.get_pointer(&dataset);
    let index_native = to_usize("index", index)?;
    let mut axis_native: RfqTunerAxisNative = RfqTunerAxisNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_dataset_get_axis(dataset_native, index_native, &mut axis_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let axis_read = unsafe { RfqTunerAxis::from_native(&axis_native)? };
    Ok(axis_read)
}

#[napi(js_name = "rfqTunerDatasetGetAxisCount")]
pub fn rfq_tuner_dataset_get_axis_count(dataset: Option<&NativeHandle>) -> Result<f64> {
    let dataset = share(dataset);
    call_rfq_tuner_dataset_get_axis_count(dataset, false)
}

fn call_rfq_tuner_dataset_get_axis_count(dataset: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&dataset, "RfqTunerDataset")], is_waiting)?;
    let dataset_native = holds.get_pointer(&dataset);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_dataset_get_axis_count(dataset_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "rfqTunerDatasetGetVariable")]
pub fn rfq_tuner_dataset_get_variable(dataset: Option<&NativeHandle>, index: f64) -> Result<RfqTunerVariable> {
    let dataset = share(dataset);
    call_rfq_tuner_dataset_get_variable(dataset, index, false)
}

fn call_rfq_tuner_dataset_get_variable(dataset: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<RfqTunerVariable> {
    let holds = Holds::new(&[(&dataset, "RfqTunerDataset")], is_waiting)?;
    let dataset_native = holds.get_pointer(&dataset);
    let index_native = to_usize("index", index)?;
    let mut variable_native: RfqTunerVariableNative = RfqTunerVariableNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_dataset_get_variable(dataset_native, index_native, &mut variable_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let variable_read = unsafe { RfqTunerVariable::from_native(&variable_native)? };
    Ok(variable_read)
}

#[napi(js_name = "rfqTunerDatasetGetVariableCount")]
pub fn rfq_tuner_dataset_get_variable_count(dataset: Option<&NativeHandle>) -> Result<f64> {
    let dataset = share(dataset);
    call_rfq_tuner_dataset_get_variable_count(dataset, false)
}

fn call_rfq_tuner_dataset_get_variable_count(dataset: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&dataset, "RfqTunerDataset")], is_waiting)?;
    let dataset_native = holds.get_pointer(&dataset);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_dataset_get_variable_count(dataset_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "rfqTunerDatasetRead")]
pub fn rfq_tuner_dataset_read(path: Option<String>) -> AsyncTask<LongCall<NativeHandle>> {
    LongCall::start(move || call_rfq_tuner_dataset_read(path))
}

fn call_rfq_tuner_dataset_read(path: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let path_native = arena.text(&path)?;
    let mut dataset_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_dataset_read(path_native, &mut dataset_native) };
    check(status)?;
    let dataset_read = make_handle(dataset_native, library::rfq_tuner_dataset_free, "RfqTunerDataset", true);
    Ok(dataset_read)
}

#[napi(js_name = "rfqTunerDeviceConfigRead")]
pub fn rfq_tuner_device_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_rfq_tuner_device_config_read(text, format)
}

fn call_rfq_tuner_device_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("RfqFormat", &RFQ_FORMAT_VALUES, format)?;
    let mut config_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_device_config_read(text_native, format_native, &mut config_native) };
    check(status)?;
    let config_read = make_handle(config_native, library::rfq_tuner_device_config_free, "RfqTunerDeviceConfig", true);
    Ok(config_read)
}

#[napi(js_name = "rfqTunerDeviceConfigToJson")]
pub fn rfq_tuner_device_config_to_json(config: Option<&NativeHandle>) -> Result<Option<String>> {
    let config = share(config);
    call_rfq_tuner_device_config_to_json(config, false)
}

fn call_rfq_tuner_device_config_to_json(config: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&config, "RfqTunerDeviceConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_device_config_to_json(config_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "rfqTunerDeviceStateRead")]
pub fn rfq_tuner_device_state_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_rfq_tuner_device_state_read(text, format)
}

fn call_rfq_tuner_device_state_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("RfqFormat", &RFQ_FORMAT_VALUES, format)?;
    let mut state_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_device_state_read(text_native, format_native, &mut state_native) };
    check(status)?;
    let state_read = make_handle(state_native, library::rfq_tuner_device_state_free, "RfqTunerDeviceState", true);
    Ok(state_read)
}

#[napi(js_name = "rfqTunerDeviceStateToJson")]
pub fn rfq_tuner_device_state_to_json(state: Option<&NativeHandle>) -> Result<Option<String>> {
    let state = share(state);
    call_rfq_tuner_device_state_to_json(state, false)
}

fn call_rfq_tuner_device_state_to_json(state: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&state, "RfqTunerDeviceState")], is_waiting)?;
    let state_native = holds.get_pointer(&state);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_device_state_to_json(state_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "rfqTunerFitsGet")]
pub fn rfq_tuner_fits_get(fits: Option<&NativeHandle>, index: f64) -> Result<RfqTunerFit> {
    let fits = share(fits);
    call_rfq_tuner_fits_get(fits, index, false)
}

fn call_rfq_tuner_fits_get(fits: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<RfqTunerFit> {
    let holds = Holds::new(&[(&fits, "RfqTunerFits")], is_waiting)?;
    let fits_native = holds.get_pointer(&fits);
    let index_native = to_usize("index", index)?;
    let mut fit_native: RfqTunerFitNative = RfqTunerFitNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_fits_get(fits_native, index_native, &mut fit_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let fit_read = unsafe { RfqTunerFit::from_native(&fit_native)? };
    Ok(fit_read)
}

#[napi(js_name = "rfqTunerFitsGetCount")]
pub fn rfq_tuner_fits_get_count(fits: Option<&NativeHandle>) -> Result<f64> {
    let fits = share(fits);
    call_rfq_tuner_fits_get_count(fits, false)
}

fn call_rfq_tuner_fits_get_count(fits: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&fits, "RfqTunerFits")], is_waiting)?;
    let fits_native = holds.get_pointer(&fits);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_fits_get_count(fits_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "rfqTunerGetDeviceFile")]
pub fn rfq_tuner_get_device_file(session: Option<&NativeHandle>) -> AsyncTask<LongCall<Option<String>>> {
    let session = share(session);
    LongCall::start(move || call_rfq_tuner_get_device_file(session, true))
}

fn call_rfq_tuner_get_device_file(session: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&session, "RfqTunerSession")], is_waiting)?;
    let session_native = holds.get_pointer(&session);
    let mut openpulse_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_get_device_file(session_native, &mut openpulse_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let openpulse_read = unsafe { take_text(openpulse_native) };
    Ok(openpulse_read)
}

#[napi(js_name = "rfqTunerGetDeviceState")]
pub fn rfq_tuner_get_device_state(session: Option<&NativeHandle>) -> AsyncTask<LongCall<NativeHandle>> {
    let session = share(session);
    LongCall::start(move || call_rfq_tuner_get_device_state(session, true))
}

fn call_rfq_tuner_get_device_state(session: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&session, "RfqTunerSession")], is_waiting)?;
    let session_native = holds.get_pointer(&session);
    let mut state_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_get_device_state(session_native, &mut state_native) };
    check(status)?;
    let state_read = make_handle(state_native, library::rfq_tuner_device_state_free, "RfqTunerDeviceState", true);
    Ok(state_read)
}

#[napi(js_name = "rfqTunerHardwareConfigRead")]
pub fn rfq_tuner_hardware_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_rfq_tuner_hardware_config_read(text, format)
}

fn call_rfq_tuner_hardware_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("RfqFormat", &RFQ_FORMAT_VALUES, format)?;
    let mut config_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_hardware_config_read(text_native, format_native, &mut config_native) };
    check(status)?;
    let config_read = make_handle(config_native, library::rfq_tuner_hardware_config_free, "RfqTunerHardwareConfig", true);
    Ok(config_read)
}

#[napi(js_name = "rfqTunerHardwareConfigToJson")]
pub fn rfq_tuner_hardware_config_to_json(config: Option<&NativeHandle>) -> Result<Option<String>> {
    let config = share(config);
    call_rfq_tuner_hardware_config_to_json(config, false)
}

fn call_rfq_tuner_hardware_config_to_json(config: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&config, "RfqTunerHardwareConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_hardware_config_to_json(config_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "rfqTunerNodeConfigRead")]
pub fn rfq_tuner_node_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_rfq_tuner_node_config_read(text, format)
}

fn call_rfq_tuner_node_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("RfqFormat", &RFQ_FORMAT_VALUES, format)?;
    let mut config_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_node_config_read(text_native, format_native, &mut config_native) };
    check(status)?;
    let config_read = make_handle(config_native, library::rfq_tuner_node_config_free, "RfqTunerNodeConfig", true);
    Ok(config_read)
}

#[napi(js_name = "rfqTunerNodeConfigToJson")]
pub fn rfq_tuner_node_config_to_json(config: Option<&NativeHandle>) -> Result<Option<String>> {
    let config = share(config);
    call_rfq_tuner_node_config_to_json(config, false)
}

fn call_rfq_tuner_node_config_to_json(config: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&config, "RfqTunerNodeConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_node_config_to_json(config_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "rfqTunerOpen")]
pub fn rfq_tuner_open(config: Option<&NativeHandle>) -> AsyncTask<LongCall<NativeHandle>> {
    let config = share(config);
    LongCall::start(move || call_rfq_tuner_open(config, true))
}

fn call_rfq_tuner_open(config: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&config, "RfqTunerSessionConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let mut session_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_open(config_native, &mut session_native) };
    check(status)?;
    let session_read = make_handle(session_native, library::rfq_tuner_close, "RfqTunerSession", true);
    Ok(session_read)
}

#[napi(js_name = "rfqTunerRunGet")]
pub fn rfq_tuner_run_get(run: Option<&NativeHandle>, index: f64) -> Result<RfqTunerOutcome> {
    let run = share(run);
    call_rfq_tuner_run_get(run, index, false)
}

fn call_rfq_tuner_run_get(run: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<RfqTunerOutcome> {
    let holds = Holds::new(&[(&run, "RfqTunerRun")], is_waiting)?;
    let run_native = holds.get_pointer(&run);
    let index_native = to_usize("index", index)?;
    let mut outcome_native: RfqTunerOutcomeNative = RfqTunerOutcomeNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_run_get(run_native, index_native, &mut outcome_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let outcome_read = unsafe { RfqTunerOutcome::from_native(&outcome_native)? };
    Ok(outcome_read)
}

#[napi(js_name = "rfqTunerRunGetCount")]
pub fn rfq_tuner_run_get_count(run: Option<&NativeHandle>) -> Result<f64> {
    let run = share(run);
    call_rfq_tuner_run_get_count(run, false)
}

fn call_rfq_tuner_run_get_count(run: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&run, "RfqTunerRun")], is_waiting)?;
    let run_native = holds.get_pointer(&run);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_run_get_count(run_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "rfqTunerRunGetDataset")]
pub fn rfq_tuner_run_get_dataset(run: Option<&NativeHandle>) -> Result<NativeHandle> {
    let run = share(run);
    call_rfq_tuner_run_get_dataset(run, false)
}

fn call_rfq_tuner_run_get_dataset(run: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&run, "RfqTunerRun")], is_waiting)?;
    let run_native = holds.get_pointer(&run);
    let mut dataset_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_run_get_dataset(run_native, &mut dataset_native) };
    check(status)?;
    let dataset_read = make_handle(dataset_native, library::rfq_tuner_dataset_free, "RfqTunerDataset", true);
    Ok(dataset_read)
}

#[napi(js_name = "rfqTunerRunGetFits")]
pub fn rfq_tuner_run_get_fits(run: Option<&NativeHandle>, index: f64) -> Result<NativeHandle> {
    let run = share(run);
    call_rfq_tuner_run_get_fits(run, index, false)
}

fn call_rfq_tuner_run_get_fits(run: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&run, "RfqTunerRun")], is_waiting)?;
    let run_native = holds.get_pointer(&run);
    let index_native = to_usize("index", index)?;
    let mut fits_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_run_get_fits(run_native, index_native, &mut fits_native) };
    check(status)?;
    let fits_read = make_handle(fits_native, library::rfq_tuner_fits_free, "RfqTunerFits", true);
    Ok(fits_read)
}

#[napi(js_name = "rfqTunerRunGetNode")]
pub fn rfq_tuner_run_get_node(run: Option<&NativeHandle>) -> Result<Option<String>> {
    let run = share(run);
    call_rfq_tuner_run_get_node(run, false)
}

fn call_rfq_tuner_run_get_node(run: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&run, "RfqTunerRun")], is_waiting)?;
    let run_native = holds.get_pointer(&run);
    let mut node_native: *const c_char = ptr::null();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_run_get_node(run_native, &mut node_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let node_read = unsafe { read_text(node_native) };
    Ok(node_read)
}

#[napi(js_name = "rfqTunerRunNode")]
pub fn rfq_tuner_run_node(session: Option<&NativeHandle>, node: Option<String>) -> AsyncTask<LongCall<NativeHandle>> {
    let session = share(session);
    LongCall::start(move || call_rfq_tuner_run_node(session, node, true))
}

fn call_rfq_tuner_run_node(session: Option<Arc<Handle>>, node: Option<String>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&session, "RfqTunerSession")], is_waiting)?;
    let session_native = holds.get_pointer(&session);
    let node_native = arena.text(&node)?;
    let mut run_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_run_node(session_native, node_native, &mut run_native) };
    check(status)?;
    let run_read = make_handle(run_native, library::rfq_tuner_run_free, "RfqTunerRun", true);
    Ok(run_read)
}

#[napi(js_name = "rfqTunerSessionConfigAddCluster")]
pub fn rfq_tuner_session_config_add_cluster(config: Option<&NativeHandle>, name: Option<String>, address: Option<String>) -> Result<()> {
    let config = share(config);
    call_rfq_tuner_session_config_add_cluster(config, name, address, false)
}

fn call_rfq_tuner_session_config_add_cluster(config: Option<Arc<Handle>>, name: Option<String>, address: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&config, "RfqTunerSessionConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let name_native = arena.text(&name)?;
    let address_native = arena.text(&address)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_session_config_add_cluster(config_native, name_native, address_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "rfqTunerSessionConfigAddDependency")]
pub fn rfq_tuner_session_config_add_dependency(config: Option<&NativeHandle>, node: Option<String>, nodes: Vec<Option<String>>) -> Result<()> {
    let config = share(config);
    call_rfq_tuner_session_config_add_dependency(config, node, nodes, false)
}

fn call_rfq_tuner_session_config_add_dependency(config: Option<Arc<Handle>>, node: Option<String>, nodes: Vec<Option<String>>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&config, "RfqTunerSessionConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let node_native = arena.text(&node)?;
    let mut nodes_native = Vec::new();
    for item in &nodes {
        nodes_native.push(arena.text(item)?);
    }
    let nodes_native = arena.array(nodes_native);
    let node_count_native = get_length("node_count", &[nodes.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_session_config_add_dependency(config_native, node_native, nodes_native, node_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "rfqTunerSessionConfigNew")]
pub fn rfq_tuner_session_config_new(qubits: Vec<Option<String>>, device_config: Option<&NativeHandle>, hardware_config: Option<&NativeHandle>) -> Result<NativeHandle> {
    let device_config = share(device_config);
    let hardware_config = share(hardware_config);
    call_rfq_tuner_session_config_new(qubits, device_config, hardware_config, false)
}

fn call_rfq_tuner_session_config_new(qubits: Vec<Option<String>>, device_config: Option<Arc<Handle>>, hardware_config: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&device_config, "RfqTunerDeviceConfig"), (&hardware_config, "RfqTunerHardwareConfig")], is_waiting)?;
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(arena.text(item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    let device_config_native = holds.get_pointer(&device_config);
    let hardware_config_native = holds.get_pointer(&hardware_config);
    let mut config_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_session_config_new(qubits_native, qubit_count_native, device_config_native, hardware_config_native, &mut config_native) };
    check(status)?;
    let config_read = make_handle(config_native, library::rfq_tuner_session_config_free, "RfqTunerSessionConfig", false);
    Ok(config_read)
}

#[napi(js_name = "rfqTunerSessionConfigSetCouplers")]
pub fn rfq_tuner_session_config_set_couplers(config: Option<&NativeHandle>, couplers: Vec<Option<String>>) -> Result<()> {
    let config = share(config);
    call_rfq_tuner_session_config_set_couplers(config, couplers, false)
}

fn call_rfq_tuner_session_config_set_couplers(config: Option<Arc<Handle>>, couplers: Vec<Option<String>>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&config, "RfqTunerSessionConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let mut couplers_native = Vec::new();
    for item in &couplers {
        couplers_native.push(arena.text(item)?);
    }
    let couplers_native = arena.array(couplers_native);
    let coupler_count_native = get_length("coupler_count", &[couplers.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_session_config_set_couplers(config_native, couplers_native, coupler_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "rfqTunerSessionConfigSetNodeConfig")]
pub fn rfq_tuner_session_config_set_node_config(config: Option<&NativeHandle>, node_config: Option<&NativeHandle>) -> Result<()> {
    let config = share(config);
    let node_config = share(node_config);
    call_rfq_tuner_session_config_set_node_config(config, node_config, false)
}

fn call_rfq_tuner_session_config_set_node_config(config: Option<Arc<Handle>>, node_config: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&config, "RfqTunerSessionConfig"), (&node_config, "RfqTunerNodeConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let node_config_native = holds.get_pointer(&node_config);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_session_config_set_node_config(config_native, node_config_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "rfqTunerSessionConfigSetOutput")]
pub fn rfq_tuner_session_config_set_output(config: Option<&NativeHandle>, output: Option<String>) -> Result<()> {
    let config = share(config);
    call_rfq_tuner_session_config_set_output(config, output, false)
}

fn call_rfq_tuner_session_config_set_output(config: Option<Arc<Handle>>, output: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&config, "RfqTunerSessionConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let output_native = arena.text(&output)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_session_config_set_output(config_native, output_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "rfqTunerSessionConfigSetSpi")]
pub fn rfq_tuner_session_config_set_spi(config: Option<&NativeHandle>, spi_config: Option<&NativeHandle>, spi_port: Option<String>) -> Result<()> {
    let config = share(config);
    let spi_config = share(spi_config);
    call_rfq_tuner_session_config_set_spi(config, spi_config, spi_port, false)
}

fn call_rfq_tuner_session_config_set_spi(config: Option<Arc<Handle>>, spi_config: Option<Arc<Handle>>, spi_port: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&config, "RfqTunerSessionConfig"), (&spi_config, "RfqTunerSpiConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let spi_config_native = holds.get_pointer(&spi_config);
    let spi_port_native = arena.text(&spi_port)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_session_config_set_spi(config_native, spi_config_native, spi_port_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "rfqTunerSessionConfigSetStart")]
pub fn rfq_tuner_session_config_set_start(config: Option<&NativeHandle>, start: Option<&NativeHandle>) -> Result<()> {
    let config = share(config);
    let start = share(start);
    call_rfq_tuner_session_config_set_start(config, start, false)
}

fn call_rfq_tuner_session_config_set_start(config: Option<Arc<Handle>>, start: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&config, "RfqTunerSessionConfig"), (&start, "RfqTunerDeviceState")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let start_native = holds.get_pointer(&start);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_session_config_set_start(config_native, start_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "rfqTunerSessionConfigSetTimeout")]
pub fn rfq_tuner_session_config_set_timeout(config: Option<&NativeHandle>, timeout_ms: BigInt) -> Result<()> {
    let config = share(config);
    call_rfq_tuner_session_config_set_timeout(config, timeout_ms, false)
}

fn call_rfq_tuner_session_config_set_timeout(config: Option<Arc<Handle>>, timeout_ms: BigInt, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&config, "RfqTunerSessionConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let timeout_ms_native = to_u64("timeout_ms", &timeout_ms)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_session_config_set_timeout(config_native, timeout_ms_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "rfqTunerSpiConfigRead")]
pub fn rfq_tuner_spi_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_rfq_tuner_spi_config_read(text, format)
}

fn call_rfq_tuner_spi_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("RfqFormat", &RFQ_FORMAT_VALUES, format)?;
    let mut config_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_spi_config_read(text_native, format_native, &mut config_native) };
    check(status)?;
    let config_read = make_handle(config_native, library::rfq_tuner_spi_config_free, "RfqTunerSpiConfig", true);
    Ok(config_read)
}

#[napi(js_name = "rfqTunerSpiConfigToJson")]
pub fn rfq_tuner_spi_config_to_json(config: Option<&NativeHandle>) -> Result<Option<String>> {
    let config = share(config);
    call_rfq_tuner_spi_config_to_json(config, false)
}

fn call_rfq_tuner_spi_config_to_json(config: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&config, "RfqTunerSpiConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_spi_config_to_json(config_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "rfqTunerStartNodes")]
pub fn rfq_tuner_start_nodes(session: Option<&NativeHandle>, nodes: Vec<Option<String>>) -> AsyncTask<LongCall<NativeHandle>> {
    let session = share(session);
    LongCall::start(move || call_rfq_tuner_start_nodes(session, nodes, true))
}

fn call_rfq_tuner_start_nodes(session: Option<Arc<Handle>>, nodes: Vec<Option<String>>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&session, "RfqTunerSession")], is_waiting)?;
    let session_native = holds.get_pointer(&session);
    let mut nodes_native = Vec::new();
    for item in &nodes {
        nodes_native.push(arena.text(item)?);
    }
    let nodes_native = arena.array(nodes_native);
    let node_count_native = get_length("node_count", &[nodes.len()])?;
    let mut tune_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_start_nodes(session_native, nodes_native, node_count_native, &mut tune_native) };
    check(status)?;
    let tune_read = make_handle(tune_native, library::rfq_tuner_tune_free, "RfqTunerTune", false);
    Ok(tune_read)
}

#[napi(js_name = "rfqTunerStartTune")]
pub fn rfq_tuner_start_tune(session: Option<&NativeHandle>, target: Option<String>) -> AsyncTask<LongCall<NativeHandle>> {
    let session = share(session);
    LongCall::start(move || call_rfq_tuner_start_tune(session, target, true))
}

fn call_rfq_tuner_start_tune(session: Option<Arc<Handle>>, target: Option<String>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&session, "RfqTunerSession")], is_waiting)?;
    let session_native = holds.get_pointer(&session);
    let target_native = arena.text(&target)?;
    let mut tune_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_start_tune(session_native, target_native, &mut tune_native) };
    check(status)?;
    let tune_read = make_handle(tune_native, library::rfq_tuner_tune_free, "RfqTunerTune", false);
    Ok(tune_read)
}

#[napi(js_name = "rfqTunerStop")]
pub fn rfq_tuner_stop(session: Option<&NativeHandle>) -> Result<()> {
    let session = share(session);
    call_rfq_tuner_stop(session, false)
}

fn call_rfq_tuner_stop(session: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&session, "RfqTunerSession")], is_waiting)?;
    let session_native = holds.get_pointer(&session);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    unsafe { library::rfq_tuner_stop(session_native) };
    Ok(())
}

#[napi(js_name = "rfqTunerTuneAdvance")]
pub fn rfq_tuner_tune_advance(tune: Option<&NativeHandle>) -> AsyncTask<LongCall<bool>> {
    let tune = share(tune);
    LongCall::start(move || call_rfq_tuner_tune_advance(tune, true))
}

fn call_rfq_tuner_tune_advance(tune: Option<Arc<Handle>>, is_waiting: bool) -> Result<bool> {
    let holds = Holds::new(&[(&tune, "RfqTunerTune")], is_waiting)?;
    let tune_native = holds.get_pointer(&tune);
    let mut has_event_native: bool = false;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_tune_advance(tune_native, &mut has_event_native) };
    check(status)?;
    let has_event_read = has_event_native;
    Ok(has_event_read)
}

#[napi(js_name = "rfqTunerTuneEnd")]
pub fn rfq_tuner_tune_end(tune: Option<&NativeHandle>) -> AsyncTask<LongCall<()>> {
    let tune = share(tune);
    LongCall::start(move || call_rfq_tuner_tune_end(tune, true))
}

fn call_rfq_tuner_tune_end(tune: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&tune, "RfqTunerTune")], is_waiting)?;
    let tune_native = holds.get_pointer(&tune);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_tune_end(tune_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "rfqTunerTuneGetEvent")]
pub fn rfq_tuner_tune_get_event(tune: Option<&NativeHandle>) -> Result<RfqTunerEvent> {
    let tune = share(tune);
    call_rfq_tuner_tune_get_event(tune, false)
}

fn call_rfq_tuner_tune_get_event(tune: Option<Arc<Handle>>, is_waiting: bool) -> Result<RfqTunerEvent> {
    let holds = Holds::new(&[(&tune, "RfqTunerTune")], is_waiting)?;
    let tune_native = holds.get_pointer(&tune);
    let mut event_native: RfqTunerEventNative = RfqTunerEventNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_tune_get_event(tune_native, &mut event_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let event_read = unsafe { RfqTunerEvent::from_native(&event_native)? };
    Ok(event_read)
}

#[napi(js_name = "rfqTunerTuneGetRun")]
pub fn rfq_tuner_tune_get_run(tune: Option<&NativeHandle>) -> Result<NativeHandle> {
    let tune = share(tune);
    call_rfq_tuner_tune_get_run(tune, false)
}

fn call_rfq_tuner_tune_get_run(tune: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&tune, "RfqTunerTune")], is_waiting)?;
    let tune_native = holds.get_pointer(&tune);
    let mut run_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::rfq_tuner_tune_get_run(tune_native, &mut run_native) };
    check(status)?;
    let run_read = make_handle(run_native, library::rfq_tuner_run_free, "RfqTunerRun", true);
    Ok(run_read)
}
