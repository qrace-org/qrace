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
//
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

//! The functions of the library for JavaScript, over Node-API.

// What is shared by every ABI is here whole, whether this one uses it or not.
#![allow(dead_code, unused_imports)]
#![allow(clippy::too_many_arguments)]

use std::any::Any;
use std::cell::Cell;
use std::collections::VecDeque;
use std::ffi::{CStr, CString, c_char, c_void};
use std::panic::{self, AssertUnwindSafe};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError};
use std::thread;

use napi::bindgen_prelude::{BigInt, Float64ArraySlice, Object, ObjectFinalize};
use napi::bindgen_prelude::{ToNapiValue, TypeName};
use napi::{Env, Error, Result, Status, ValueType, sys};
use napi_derive::napi;

// Links the library, whose functions are declared below as C has them.
use qrace_control_ffi as _;

/// What the message of a failure of the library starts with. The rest is JSON: its kind,
/// message, line, column and detail, which `index.js` makes the error of.
const ERROR_MARK: &str = "qrace_control-error:";

/// The largest whole number below which JavaScript's numbers hold every whole number.
const MOST_WHOLE_NUMBER: f64 = 9_007_199_254_740_991.0;

/// How many long calls run at once, at the least: as many as Node's pool has threads.
const LEAST_LONG_CALLS: usize = 4;

/// The bytes of stack a long call has: as many as a thread of Node's pool.
const LONG_CALL_STACK_SIZE: usize = 8 * 1024 * 1024;

/// The number of the handle made last.
static LAST_NUMBER: AtomicU64 = AtomicU64::new(0);

/// The long calls that run and those that wait. Everything that starts, queues or ends one
/// locks it.
static LONG_CALLS: Mutex<LongCalls> = Mutex::new(LongCalls {
    waiting: VecDeque::new(),
    running_count: 0,
});

/// What is to free, and how far the freeing has come. `FREES_CHANGED` tells of every change.
static FREES: Mutex<Frees> = Mutex::new(Frees {
    waiting: VecDeque::new(),
    asked_count: 0,
    done_count: 0,
    is_started: false,
});
static FREES_CHANGED: Condvar = Condvar::new();

// A worker has JavaScript of its own, on a thread of its own, which ends before the rest.
thread_local! {
    /// Whether Node was told what to do when the JavaScript of this thread ends.
    static IS_ENDING_HOOKED: Cell<bool> = const { Cell::new(false) };
    /// Whether the JavaScript of this thread is ending: what it lets go of is then freed where
    /// it is let go of, as the thread that frees may not outlive the end.
    static IS_ENDING: Cell<bool> = const { Cell::new(false) };
}

/// What frees the handle a pointer is to.
type Free = unsafe extern "C" fn(*mut c_void);

/// What says how many bytes the handle a pointer is to holds.
type ReadMemory = unsafe extern "C" fn(*mut c_void) -> usize;

/// Something the library keeps and JavaScript points to. It is freed when it is closed, or
/// when JavaScript lets go of it.
pub struct Handle {
    /// Null once freed. A call locks it to write for as long as it uses the handle, or only to
    /// read if other calls may use it at the same time.
    pointer: RwLock<*mut c_void>,
    is_shared: bool,
    is_closed: AtomicBool,
    /// Whether a long call has it for itself. Changed only under the lock of `LONG_CALLS`.
    is_taken: AtomicBool,
    /// How many bytes the library said it holds when it was made; 0 if it does not say.
    memory: i64,
    /// Whether JavaScript's collector counts those bytes as held.
    is_memory_told: AtomicBool,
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

    /// Tells JavaScript's collector that the handle holds its bytes, or that it no longer
    /// does. The collector cannot see them, and collects sooner when it knows of many.
    fn tell_memory(&self, env: &Env, is_held: bool) -> Result<()> {
        let was_held = self.is_memory_told.swap(is_held, Ordering::SeqCst);
        if self.memory == 0 || was_held == is_held {
            return Ok(());
        }
        let change = if is_held { self.memory } else { -self.memory };
        env.adjust_external_memory(change)?;
        Ok(())
    }

    /// Leaves the pointer to be freed off the event loop, and null here.
    fn free_pointer(&self, pointer: &mut *mut c_void) {
        if pointer.is_null() {
            return;
        }
        // No call is using the pointer, as the caller holds its lock, and none will: it is
        // null from here on.
        free_off_the_event_loop(Freeing {
            pointer: *pointer,
            free: self.free,
        });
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

/// A pointer of the library's to free, with what frees it.
struct Freeing {
    pointer: *mut c_void,
    free: Free,
}

// SAFETY: nothing else has the pointer, and the library lets it be freed on another thread
// than made it.
unsafe impl Send for Freeing {}

impl Freeing {
    fn free(self) {
        // SAFETY: the pointer is the library's, not yet freed, and nothing else has it.
        unsafe { (self.free)(self.pointer) };
    }
}

/// The pointers that wait to be freed, on a thread that does nothing else: the library may
/// take long to free one, and the event loop must not wait for it.
struct Frees {
    waiting: VecDeque<Freeing>,
    /// How many were ever left to be freed, and how many of them are.
    asked_count: u64,
    done_count: u64,
    /// Whether the thread that frees is running.
    is_started: bool,
}

/// Locks what several threads change. A thread that broke off with the lock leaves what it
/// held as it was, which is whole between any two steps here.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn free_off_the_event_loop(freeing: Freeing) {
    if IS_ENDING.get() {
        freeing.free();
        return;
    }
    let mut frees = lock(&FREES);
    frees.waiting.push_back(freeing);
    frees.asked_count += 1;
    if !frees.is_started {
        frees.is_started = true;
        thread::spawn(free_what_waits);
    }
    FREES_CHANGED.notify_all();
}

/// Frees each pointer that waits, oldest first, for as long as the addon is loaded.
fn free_what_waits() {
    let mut frees = lock(&FREES);
    loop {
        let Some(freeing) = frees.waiting.pop_front() else {
            frees = wait_for_change(frees);
            continue;
        };
        drop(frees);
        freeing.free();
        frees = lock(&FREES);
        frees.done_count += 1;
        FREES_CHANGED.notify_all();
    }
}

fn wait_for_change(frees: MutexGuard<'static, Frees>) -> MutexGuard<'static, Frees> {
    (FREES_CHANGED.wait(frees)).unwrap_or_else(PoisonError::into_inner)
}

/// Waits until the first `count` pointers left to be freed are freed.
fn wait_for_frees(count: u64) {
    let mut frees = lock(&FREES);
    while frees.done_count < count {
        frees = wait_for_change(frees);
    }
}

/// Has Node free everything that waits before the JavaScript of this thread ends. Node runs
/// the hook on the thread of that JavaScript.
fn free_all_at_the_end(env: &Env) {
    if IS_ENDING_HOOKED.replace(true) {
        return;
    }
    // If Node refuses the hook, what waits when JavaScript ends is not freed: the system
    // takes it back.
    let _ = env.add_env_cleanup_hook((), |()| free_all_now());
}

/// Run when JavaScript loads the addon, on its thread. Other JavaScript may have ended on
/// that thread, as each file of tests does in Deno: this one has not.
#[napi(module_exports)]
pub fn begin(_exports: Object) -> Result<()> {
    IS_ENDING_HOOKED.set(false);
    IS_ENDING.set(false);
    Ok(())
}

fn free_all_now() {
    IS_ENDING.set(true);
    let asked_count = lock(&FREES).asked_count;
    wait_for_frees(asked_count);
}

/// A handle as JavaScript holds it. `index.js` wraps it in the class of its type.
#[napi(custom_finalize)]
pub struct NativeHandle {
    handle: Arc<Handle>,
}

#[napi]
impl NativeHandle {
    #[napi]
    pub fn close(&self, env: &Env) -> Result<()> {
        free_all_at_the_end(env);
        self.handle.close();
        self.handle.tell_memory(env, false)
    }

    /// Has the collector count the bytes the handle holds. `index.js` calls it for a handle
    /// whose library says how many they are.
    #[napi(js_name = "tellMemory")]
    pub fn tell_memory(&self, env: &Env) -> Result<()> {
        self.handle.tell_memory(env, true)
    }

    #[napi(getter, js_name = "isClosed")]
    pub fn is_closed(&self) -> bool {
        self.handle.is_closed.load(Ordering::SeqCst)
    }
}

// What JavaScript no longer holds is let go of here, on the thread of the event loop, and
// freed when the last call that uses it has returned.
impl ObjectFinalize for NativeHandle {
    fn finalize(self, env: Env) -> Result<()> {
        free_all_at_the_end(&env);
        self.handle.tell_memory(&env, false)
    }
}

fn make_handle(
    pointer: *mut c_void,
    free: Free,
    type_name: &'static str,
    is_shared: bool,
    read_memory: Option<ReadMemory>,
) -> NativeHandle {
    let memory = match read_memory {
        // SAFETY: the pointer is to a handle the library just gave, which nothing else has.
        Some(read_memory) if !pointer.is_null() => unsafe { read_memory(pointer) },
        _ => 0,
    };
    let handle = Handle {
        pointer: RwLock::new(pointer),
        is_shared,
        is_closed: AtomicBool::new(false),
        is_taken: AtomicBool::new(false),
        // More bytes than an `i64` counts are told as the most it counts.
        memory: i64::try_from(memory).unwrap_or(i64::MAX),
        is_memory_told: AtomicBool::new(false),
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

/// A call that may take long. It runs on a thread of its own, so that neither the event loop
/// nor a thread of Node's pool waits for it, and JavaScript gets a promise of what it returns.
struct LongCall {
    /// The handles it uses. One that calls may not share is used by one long call at a time.
    handles: Vec<Arc<Handle>>,
    /// How many pointers had been left to be freed when it was made. It runs when they are
    /// freed, so that it finds closed what JavaScript closed before it.
    frees_before: u64,
    /// Makes the call and settles the promise. It is boxed as each call is a function of its
    /// own type, and `Send` as it runs on another thread.
    run: Box<dyn FnOnce() + Send>,
}

/// The long calls that wait, oldest first, and how many run.
struct LongCalls {
    waiting: VecDeque<LongCall>,
    running_count: usize,
}

impl LongCall {
    /// Starts `call` off the event loop, when no other long call is using one of `handles`,
    /// and gives the promise of what it returns. `T` is what it returns: something Node-API
    /// can give to JavaScript (`ToNapiValue`) from another thread (`Send`).
    fn start<'env, T>(
        env: &'env Env,
        handles: Vec<Option<Arc<Handle>>>,
        call: impl FnOnce() -> Result<T> + Send + 'static,
    ) -> Result<Object<'env>>
    where
        T: ToNapiValue + Send + 'static,
    {
        // What settles the promise, on the event loop: a function that gives the value.
        type Settle<T> = Box<dyn FnOnce(Env) -> Result<T>>;
        let (deferred, promise) = env.create_deferred::<T, Settle<T>>()?;
        // A call that breaks off is caught, so that it settles its promise and lets go of
        // its handles as any other.
        let run = move || match panic::catch_unwind(AssertUnwindSafe(call)) {
            Ok(Ok(value)) => deferred.resolve(Box::new(move |_| Ok(value))),
            Ok(Err(error)) => deferred.reject(error),
            Err(_) => deferred.reject(get_usage_error("a call broke off".to_owned())),
        };
        let long_call = LongCall {
            // `flatten` leaves out each handle that was not given.
            handles: handles.into_iter().flatten().collect(),
            frees_before: lock(&FREES).asked_count,
            run: Box::new(run),
        };
        let mut long_calls = lock(&LONG_CALLS);
        long_calls.waiting.push_back(long_call);
        start_ready_calls(&mut long_calls);
        Ok(promise)
    }

    /// Whether no long call has a handle of this one for itself.
    fn is_ready(&self) -> bool {
        (self.handles.iter()).all(|handle| !handle.is_taken.load(Ordering::SeqCst))
    }

    fn uses_one_of(&self, numbers: &[u64]) -> bool {
        (self.handles.iter()).any(|handle| numbers.contains(&handle.number))
    }

    /// The numbers of the handles it has for itself while it runs: those calls may not share.
    fn get_numbers_taken(&self) -> Vec<u64> {
        let taken = self.handles.iter().filter(|handle| !handle.is_shared);
        taken.map(|handle| handle.number).collect()
    }

    /// Takes each handle that calls may not share, or lets go of it.
    fn set_handles_taken(&self, is_taken: bool) {
        for handle in &self.handles {
            if !handle.is_shared {
                handle.is_taken.store(is_taken, Ordering::SeqCst);
            }
        }
    }

    /// Makes the call, then starts those that waited for it.
    fn run(self) {
        wait_for_frees(self.frees_before);
        (self.run)();
        let mut long_calls = lock(&LONG_CALLS);
        for handle in &self.handles {
            handle.is_taken.store(false, Ordering::SeqCst);
        }
        long_calls.running_count -= 1;
        start_ready_calls(&mut long_calls);
    }
}

/// Starts each call that waits and whose handles are free, oldest first, while fewer run than
/// may at once. A call that goes on waiting keeps its handles from the calls made after it,
/// so the calls on a handle run in the order they were made.
fn start_ready_calls(long_calls: &mut LongCalls) {
    let most_running = thread::available_parallelism()
        .map_or(LEAST_LONG_CALLS, |count| count.get().max(LEAST_LONG_CALLS));
    let mut awaited = Vec::new();
    let mut still_waiting = VecDeque::new();
    for long_call in std::mem::take(&mut long_calls.waiting) {
        let is_started = long_calls.running_count < most_running
            && long_call.is_ready()
            && !long_call.uses_one_of(&awaited);
        if is_started {
            long_call.set_handles_taken(true);
            long_calls.running_count += 1;
            let thread = thread::Builder::new().stack_size(LONG_CALL_STACK_SIZE);
            (thread.spawn(move || long_call.run()))
                .expect("the system has no thread left for a long call");
        } else {
            awaited.extend(long_call.get_numbers_taken());
            still_waiting.push_back(long_call);
        }
    }
    long_calls.waiting = still_waiting;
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
        pub fn qrace_control_acquisitions_free(acquisitions: *mut c_void);
        pub fn qrace_control_acquisitions_get(acquisitions: *mut c_void, index: usize, acquisition: *mut QraceControlAcquisitionNative) -> i32;
        pub fn qrace_control_acquisitions_get_count(acquisitions: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_control_channels_free(channels: *mut c_void);
        pub fn qrace_control_channels_get(channels: *mut c_void, map: *mut QraceControlChannelMapNative) -> i32;
        pub fn qrace_control_cluster_instructions_free(instructions: *mut c_void);
        pub fn qrace_control_cluster_instructions_read(text: *const c_char, format: i32, instructions: *mut *mut c_void) -> i32;
        pub fn qrace_control_cluster_instructions_to_json(instructions: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_compile(qasm: *const c_char, device: *mut c_void, hardware: *mut c_void, repetitions: u32, options: *mut c_void, compiled: *mut *mut c_void) -> i32;
        pub fn qrace_control_compile_to_device(schedule: *mut c_void, device: *mut c_void, timed: *mut *mut c_void) -> i32;
        pub fn qrace_control_compiled_instructions_free(compiled: *mut c_void);
        pub fn qrace_control_compiled_instructions_get_cluster(compiled: *mut c_void, name: *const c_char, instructions: *mut *mut c_void) -> i32;
        pub fn qrace_control_compiled_instructions_get_generic(compiled: *mut c_void, index: usize, name: *mut *const c_char, value: *mut f64) -> i32;
        pub fn qrace_control_compiled_instructions_get_generic_count(compiled: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_control_compiled_instructions_get_name(compiled: *mut c_void, index: usize, name: *mut *const c_char) -> i32;
        pub fn qrace_control_compiled_instructions_get_name_count(compiled: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_control_compiled_instructions_to_json(compiled: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_compute_outputs(qasm: *const c_char, options: *mut c_void, results: *const QraceControlAcquisitionResultNative, count: usize, repetitions: u32, outputs: *mut *mut c_void) -> i32;
        pub fn qrace_control_conversion_options_add_bools(options: *mut c_void, name: *const c_char, values: *const bool, count: usize, dimensions: *const usize, dimension_count: usize) -> i32;
        pub fn qrace_control_conversion_options_add_floats(options: *mut c_void, name: *const c_char, values: *const f64, count: usize, dimensions: *const usize, dimension_count: usize) -> i32;
        pub fn qrace_control_conversion_options_add_include(options: *mut c_void, name: *const c_char, text: *const c_char) -> i32;
        pub fn qrace_control_conversion_options_add_integers(options: *mut c_void, name: *const c_char, values: *const i64, count: usize, dimensions: *const usize, dimension_count: usize) -> i32;
        pub fn qrace_control_conversion_options_free(options: *mut c_void);
        pub fn qrace_control_conversion_options_new(options: *mut *mut c_void) -> i32;
        pub fn qrace_control_conversion_options_set_device(options: *mut c_void, device: *mut c_void) -> i32;
        pub fn qrace_control_conversion_options_set_loop_strategy(options: *mut c_void, strategy: u32) -> i32;
        pub fn qrace_control_conversion_options_set_max_operations(options: *mut c_void, max_operations: u64) -> i32;
        pub fn qrace_control_conversion_options_set_time_step(options: *mut c_void, time_step: f64) -> i32;
        pub fn qrace_control_convert_to_schedule(qasm: *const c_char, options: *mut c_void, schedule: *mut *mut c_void) -> i32;
        pub fn qrace_control_device_config_free(config: *mut c_void);
        pub fn qrace_control_device_config_read(text: *const c_char, format: i32, config: *mut *mut c_void) -> i32;
        pub fn qrace_control_device_config_to_json(config: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_free_string(text: *mut c_char);
        pub fn qrace_control_get_version(version: *mut *mut c_char) -> i32;
        pub fn qrace_control_hardware_config_free(config: *mut c_void);
        pub fn qrace_control_hardware_config_read(text: *const c_char, format: i32, config: *mut *mut c_void) -> i32;
        pub fn qrace_control_hardware_config_to_json(config: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_last_error_column() -> u32;
        pub fn qrace_control_last_error_detail() -> *const c_char;
        pub fn qrace_control_last_error_line() -> u32;
        pub fn qrace_control_last_error_message() -> *const c_char;
        pub fn qrace_control_numbers_free(numbers: *mut c_void);
        pub fn qrace_control_numbers_get(numbers: *mut c_void, values: *mut *const u64, length: *mut usize) -> i32;
        pub fn qrace_control_operation_conditional(body: *mut c_void, labels: *const *const c_char, label_count: usize, operator: u32, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_conditional_reset(qubit: *const c_char, acq_label: *const c_char, average_segment_repetitions: *const bool, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_drag_pulse(amplitude: f64, beta: f64, duration: f64, port: *const c_char, clock: *const c_char, sigma: *const f64, phase: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_free(operation: *mut c_void);
        pub fn qrace_control_operation_gate(gate: i32, qubits: *const *const c_char, qubit_count: usize, overrides: *const QraceControlDeviceOverrideNative, override_count: usize, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_gauss_pulse(amplitude: f64, duration: f64, port: *const c_char, clock: *const c_char, sigma: *const f64, phase: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_idle_pulse(duration: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_iq_integration(port: *const c_char, clock: *const c_char, duration: *const f64, acq_label: *const c_char, weights_a: *const f64, weights_b: *const f64, weights_count: usize, average_segment_repetitions: *const bool, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_loop(body: *mut c_void, repetitions: u32, strategy: u32, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_marker_pulse(duration: f64, port: *const c_char, clock: *const c_char, fine_start_delay: f64, fine_end_delay: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_measure(qubits: *const *const c_char, qubit_count: usize, acq_label: *const c_char, acq_protocol: *const c_char, average_segment_repetitions: *const bool, feedback_trigger_label: *const c_char, overrides: *const QraceControlDeviceOverrideNative, override_count: usize, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_numerical_pulse(samples: *const QraceControlComplexNative, t_samples: *const f64, count: usize, port: *const c_char, clock: *const c_char, amplitude: *const QraceControlComplexNative, interpolation: u32, phase: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_ramp_pulse(amplitude: f64, duration: f64, port: *const c_char, clock: *const c_char, phase: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_read_clock_phase(clock: *const c_char, reading: *const c_char, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_reset_clock_phase(clock: *const c_char, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_rxy(theta: f64, phi: f64, qubit: *const c_char, overrides: *const QraceControlDeviceOverrideNative, override_count: usize, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_rz(theta: f64, qubit: *const c_char, overrides: *const QraceControlDeviceOverrideNative, override_count: usize, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_schedule(schedule: *mut c_void, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_set_clock_frequency(clock: *const c_char, frequency: *const f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_set_clock_phase(phase: f64, clock: *const c_char, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_set_clock_phase_by_readings(phase: f64, clock: *const c_char, names: *const *const c_char, factors: *const f64, count: usize, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_shift_clock_phase(phase_shift: f64, clock: *const c_char, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_shift_clock_phase_by_readings(phase_shift: f64, clock: *const c_char, names: *const *const c_char, factors: *const f64, count: usize, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_soft_square_pulse(amplitude: f64, duration: f64, port: *const c_char, clock: *const c_char, phase: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_square_pulse(amplitude: QraceControlComplexNative, duration: f64, port: *const c_char, clock: *const c_char, phase: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_stepped(operation: *mut c_void, step: f64, stepped: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_stretch_delay(duration: f64, names: *const *const c_char, factors: *const f64, count: usize, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_synchronize(operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_thresholded_iq_integration(port: *const c_char, clock: *const c_char, duration: f64, acq_label: *const c_char, acq_rotation: f64, acq_threshold: f64, average_segment_repetitions: *const bool, feedback_trigger_label: *const c_char, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_thresholded_trigger_count(port: *const c_char, clock: *const c_char, duration: f64, threshold: u32, feedback_trigger_condition: u32, acq_label: *const c_char, average_segment_repetitions: *const bool, feedback_trigger_label: *const c_char, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_timestamp(port: *const c_char, clock: *const c_char, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_timetag(duration: f64, port: *const c_char, clock: *const c_char, acq_label: *const c_char, average_segment_repetitions: *const bool, time_source: u32, time_ref: u32, time_ref_port: *const c_char, fine_start_delay: f64, fine_end_delay: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_timetag_trace(duration: f64, port: *const c_char, clock: *const c_char, acq_label: *const c_char, time_ref: u32, time_ref_port: *const c_char, fine_start_delay: f64, fine_end_delay: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_trace(duration: f64, port: *const c_char, clock: *const c_char, acq_label: *const c_char, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_trigger_count(port: *const c_char, clock: *const c_char, duration: f64, acq_label: *const c_char, average_segment_repetitions: *const bool, fine_start_delay: f64, fine_end_delay: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_trigger_count_distribution(port: *const c_char, clock: *const c_char, duration: f64, acq_label: *const c_char, fine_start_delay: f64, fine_end_delay: f64, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_operation_voltage_offset(offset_path_i: f64, offset_path_q: f64, port: *const c_char, clock: *const c_char, operation: *mut *mut c_void) -> i32;
        pub fn qrace_control_outputs_free(outputs: *mut c_void);
        pub fn qrace_control_outputs_get(outputs: *mut c_void, index: usize, output: *mut QraceControlOutputNative) -> i32;
        pub fn qrace_control_outputs_get_count(outputs: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_control_qasm_inspect(qasm: *const c_char, options: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_qasm_parse(qasm: *const c_char, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_qblox_arm(cluster: *mut c_void, instructions: *mut c_void) -> i32;
        pub fn qrace_control_qblox_arm_sequencer(cluster: *mut c_void, slot: u32, sequencer: u32) -> i32;
        pub fn qrace_control_qblox_check_error_queue(cluster: *mut c_void) -> i32;
        pub fn qrace_control_qblox_close(cluster: *mut c_void);
        pub fn qrace_control_qblox_compile(schedule: *mut c_void, hardware: *mut c_void, compiled: *mut *mut c_void) -> i32;
        pub fn qrace_control_qblox_connect(address: *const c_char, timeout_ms: u32, cluster: *mut *mut c_void) -> i32;
        pub fn qrace_control_qblox_delete_acquisition_data(cluster: *mut c_void, slot: u32, sequencer: u32) -> i32;
        pub fn qrace_control_qblox_get_acquisition_channel_map(cluster: *mut c_void, slot: u32, sequencer: u32, channels: *mut *mut c_void) -> i32;
        pub fn qrace_control_qblox_get_acquisitions(cluster: *mut c_void, slot: u32, sequencer: u32, acquisitions: *mut *mut c_void) -> i32;
        pub fn qrace_control_qblox_get_channel_map(cluster: *mut c_void, slot: u32, sequencer: u32, channels: *mut *mut c_void) -> i32;
        pub fn qrace_control_qblox_get_identity(cluster: *mut c_void, identity: *mut QraceControlIdentityNative) -> i32;
        pub fn qrace_control_qblox_get_io_channel_config(cluster: *mut c_void, slot: u32, channel: u32, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_qblox_get_io_channel_scope_data(cluster: *mut c_void, slot: u32, channel: u32, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_qblox_get_module(cluster: *mut c_void, index: usize, module: *mut QraceControlModuleNative) -> i32;
        pub fn qrace_control_qblox_get_module_count(cluster: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_control_qblox_get_module_parameter(cluster: *mut c_void, slot: u32, parameter: i32, index: u32, value: *mut f64) -> i32;
        pub fn qrace_control_qblox_get_results(cluster: *mut c_void, instructions: *mut c_void, results: *mut *mut c_void) -> i32;
        pub fn qrace_control_qblox_get_run_control(cluster: *mut c_void, control: *mut *mut c_void) -> i32;
        pub fn qrace_control_qblox_get_scope_config(cluster: *mut c_void, slot: u32, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_qblox_get_sequencer_config(cluster: *mut c_void, slot: u32, sequencer: u32, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_qblox_get_sequencer_status(cluster: *mut c_void, slot: u32, sequencer: u32, report: *mut *mut c_void) -> i32;
        pub fn qrace_control_qblox_join_bits(results: *const QraceControlAcquisitionResultNative, count: usize, register: *const c_char, numbers: *mut *mut c_void) -> i32;
        pub fn qrace_control_qblox_prepare(cluster: *mut c_void, instructions: *mut c_void) -> i32;
        pub fn qrace_control_qblox_set_acquisition_channel_map(cluster: *mut c_void, slot: u32, sequencer: u32, map: *const QraceControlChannelMapNative) -> i32;
        pub fn qrace_control_qblox_set_channel_map(cluster: *mut c_void, slot: u32, sequencer: u32, map: *const QraceControlChannelMapNative) -> i32;
        pub fn qrace_control_qblox_set_module_parameter(cluster: *mut c_void, slot: u32, parameter: i32, index: u32, value: f64) -> i32;
        pub fn qrace_control_qblox_set_reference_source(cluster: *mut c_void, is_internal: bool) -> i32;
        pub fn qrace_control_qblox_start(cluster: *mut c_void, instructions: *mut c_void) -> i32;
        pub fn qrace_control_qblox_start_all_sequencers(cluster: *mut c_void) -> i32;
        pub fn qrace_control_qblox_start_sequencer(cluster: *mut c_void, slot: u32, sequencer: u32) -> i32;
        pub fn qrace_control_qblox_stop_all_sequencers(cluster: *mut c_void) -> i32;
        pub fn qrace_control_qblox_stop_sequencer(cluster: *mut c_void, slot: u32, sequencer: u32) -> i32;
        pub fn qrace_control_qblox_store_scope_acquisition(cluster: *mut c_void, slot: u32, sequencer: u32, name: *const c_char) -> i32;
        pub fn qrace_control_qblox_update_io_channel_config(cluster: *mut c_void, slot: u32, channel: u32, changes_json: *const c_char) -> i32;
        pub fn qrace_control_qblox_update_scope_config(cluster: *mut c_void, slot: u32, changes_json: *const c_char) -> i32;
        pub fn qrace_control_qblox_update_sequencer_config(cluster: *mut c_void, slot: u32, sequencer: u32, changes_json: *const c_char) -> i32;
        pub fn qrace_control_qblox_upload_sequence(cluster: *mut c_void, slot: u32, sequencer: u32, sequence: *mut c_void) -> i32;
        pub fn qrace_control_qblox_wait_done(cluster: *mut c_void, instructions: *mut c_void, timeout_ms: u32) -> i32;
        pub fn qrace_control_qblox_wait_for_sequencer(cluster: *mut c_void, slot: u32, sequencer: u32, timeout_ms: u32, report: *mut *mut c_void) -> i32;
        pub fn qrace_control_ramp_control_free(control: *mut c_void);
        pub fn qrace_control_ramp_control_is_ramping(control: *mut c_void, is_ramping: *mut bool) -> i32;
        pub fn qrace_control_ramp_control_stop(control: *mut c_void) -> i32;
        pub fn qrace_control_results_free(results: *mut c_void);
        pub fn qrace_control_results_get(results: *mut c_void, index: usize, result: *mut QraceControlAcquisitionResultNative) -> i32;
        pub fn qrace_control_results_get_count(results: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_control_run_control_free(control: *mut c_void);
        pub fn qrace_control_run_control_stop(control: *mut c_void) -> i32;
        pub fn qrace_control_schedule_builder_add(builder: *mut c_void, operation: *mut c_void, placement: *const QraceControlPlacementNative, constraints: *const QraceControlTimingConstraintNative, constraint_count: usize) -> i32;
        pub fn qrace_control_schedule_builder_build(builder: *mut c_void, schedule: *mut *mut c_void) -> i32;
        pub fn qrace_control_schedule_builder_free(builder: *mut c_void);
        pub fn qrace_control_schedule_builder_new(name: *const c_char, repetitions: u32, builder: *mut *mut c_void) -> i32;
        pub fn qrace_control_schedule_builder_set_clock(builder: *mut c_void, clock: *const c_char, frequency: f64) -> i32;
        pub fn qrace_control_schedule_builder_set_duration(builder: *mut c_void, duration: f64) -> i32;
        pub fn qrace_control_schedule_free(schedule: *mut c_void);
        pub fn qrace_control_schedule_read(text: *const c_char, format: i32, schedule: *mut *mut c_void) -> i32;
        pub fn qrace_control_schedule_to_json(schedule: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn qrace_control_schedule_with_repetitions(schedule: *mut c_void, repetitions: u32, repeated: *mut *mut c_void) -> i32;
        pub fn qrace_control_sequence_free(sequence: *mut c_void);
        pub fn qrace_control_sequence_new(program: *const c_char, waveforms: *const QraceControlWaveformNative, waveform_count: usize, weights: *const QraceControlWaveformNative, weight_count: usize, acquisitions: *const QraceControlAcquisitionSpecNative, acquisition_count: usize, sequence: *mut *mut c_void) -> i32;
        pub fn qrace_control_sequence_read(text: *const c_char, format: i32, sequence: *mut *mut c_void) -> i32;
        pub fn qrace_control_sequencer_report_free(report: *mut c_void);
        pub fn qrace_control_sequencer_report_get(report: *mut c_void, status: *mut QraceControlSequencerStatusNative) -> i32;
        pub fn qrace_control_spi_rack_add_couplers(rack: *mut c_void, spi_config: *const c_char) -> i32;
        pub fn qrace_control_spi_rack_add_spi_module(rack: *mut c_void, address: u8, module_type: i32) -> i32;
        pub fn qrace_control_spi_rack_clear_ramp(rack: *mut c_void, module: u8, dac: u8) -> i32;
        pub fn qrace_control_spi_rack_close(rack: *mut c_void);
        pub fn qrace_control_spi_rack_connect(port: *const c_char, timeout_ms: u32, rack: *mut *mut c_void) -> i32;
        pub fn qrace_control_spi_rack_get_battery_voltages(rack: *mut c_void, positive: *mut f64, negative: *mut f64) -> i32;
        pub fn qrace_control_spi_rack_get_coupler_current(rack: *mut c_void, coupler: *const c_char, current: *mut f64) -> i32;
        pub fn qrace_control_spi_rack_get_current(rack: *mut c_void, module: u8, dac: u8, current: *mut f64) -> i32;
        pub fn qrace_control_spi_rack_get_firmware_version(rack: *mut c_void, text: *mut *mut c_char) -> i32;
        pub fn qrace_control_spi_rack_get_modules(rack: *mut c_void, modules: *mut QraceControlSpiModulesNative) -> i32;
        pub fn qrace_control_spi_rack_get_ramp(rack: *mut c_void, module: u8, dac: u8, rate: *mut f64, max_step: *mut f64) -> i32;
        pub fn qrace_control_spi_rack_get_ramp_control(rack: *mut c_void, control: *mut *mut c_void) -> i32;
        pub fn qrace_control_spi_rack_get_span(rack: *mut c_void, module: u8, dac: u8, span: *mut i32) -> i32;
        pub fn qrace_control_spi_rack_get_stepsize(rack: *mut c_void, module: u8, dac: u8, stepsize: *mut f64) -> i32;
        pub fn qrace_control_spi_rack_get_temperature(rack: *mut c_void, temperature: *mut f64) -> i32;
        pub fn qrace_control_spi_rack_get_voltage(rack: *mut c_void, module: u8, dac: u8, voltage: *mut f64) -> i32;
        pub fn qrace_control_spi_rack_set_coupler_current(rack: *mut c_void, coupler: *const c_char, current: f64) -> i32;
        pub fn qrace_control_spi_rack_set_current(rack: *mut c_void, module: u8, dac: u8, current: f64) -> i32;
        pub fn qrace_control_spi_rack_set_dacs_zero(rack: *mut c_void) -> i32;
        pub fn qrace_control_spi_rack_set_ramp(rack: *mut c_void, module: u8, dac: u8, rate: f64, max_step: f64) -> i32;
        pub fn qrace_control_spi_rack_set_span(rack: *mut c_void, module: u8, dac: u8, span: i32) -> i32;
        pub fn qrace_control_spi_rack_set_voltage(rack: *mut c_void, module: u8, dac: u8, voltage: f64) -> i32;
        pub fn qrace_control_timed_schedule_free(schedule: *mut c_void);
        pub fn qrace_control_timed_schedule_read(text: *const c_char, format: i32, schedule: *mut *mut c_void) -> i32;
        pub fn qrace_control_timed_schedule_to_json(schedule: *mut c_void, json: *mut *mut c_char) -> i32;
    }
}

const QRACE_CONTROL_ACQUISITION_PROTOCOL_VALUES: [i32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

const QRACE_CONTROL_BIN_MODE_VALUES: [i32; 3] = [0, 1, 2];

const QRACE_CONTROL_FORMAT_VALUES: [i32; 3] = [0, 1, 2];

const QRACE_CONTROL_GATE_VALUES: [i32; 14] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];

const QRACE_CONTROL_INTERPOLATION_VALUES: [i32; 6] = [1, 2, 3, 4, 5, 6];

const QRACE_CONTROL_LOOP_STRATEGY_VALUES: [i32; 2] = [1, 2];

const QRACE_CONTROL_MODULE_PARAMETER_VALUES: [i32; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

const QRACE_CONTROL_OUTPUT_TYPE_VALUES: [i32; 6] = [0, 1, 2, 3, 4, 5];

const QRACE_CONTROL_OVERRIDE_KIND_VALUES: [i32; 3] = [1, 2, 3];

const QRACE_CONTROL_REFERENCE_POINT_VALUES: [i32; 3] = [1, 2, 3];

const QRACE_CONTROL_SEQUENCER_STATES_VALUES: [i32; 5] = [0, 1, 2, 3, 4];

const QRACE_CONTROL_SEQUENCER_STATUSES_VALUES: [i32; 3] = [0, 1, 2];

const QRACE_CONTROL_SPAN_VALUES: [i32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

const QRACE_CONTROL_SPI_MODULE_TYPE_VALUES: [i32; 2] = [0, 1];

const QRACE_CONTROL_STATUS_VALUES: [i32; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

const QRACE_CONTROL_TIME_REF_VALUES: [i32; 5] = [1, 2, 3, 4, 5];

const QRACE_CONTROL_TIME_SOURCE_VALUES: [i32; 3] = [1, 2, 3];

const QRACE_CONTROL_TRIGGER_CONDITION_VALUES: [i32; 2] = [1, 2];

const QRACE_CONTROL_TRIGGER_OPERATOR_VALUES: [i32; 6] = [1, 2, 3, 4, 5, 6];

const QRACE_CONTROL_VALUES_KIND_VALUES: [i32; 6] = [0, 1, 2, 3, 4, 5];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlAcquisitionNative {
    name: *const c_char,
    index: u32,
    scope_path0: QraceControlScopePathNative,
    scope_path1: QraceControlScopePathNative,
    integration_path0: *const f64,
    integration_path0_length: usize,
    integration_path1: *const f64,
    integration_path1_length: usize,
    threshold: *const f64,
    threshold_length: usize,
    avg_cnt: *const u32,
    avg_cnt_length: usize,
}

impl QraceControlAcquisitionNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlAcquisition {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "index")]
    pub index: f64,
    #[napi(js_name = "scopePath0")]
    pub scope_path0: QraceControlScopePath,
    #[napi(js_name = "scopePath1")]
    pub scope_path1: QraceControlScopePath,
    #[napi(js_name = "integrationPath0")]
    pub integration_path0: Vec<f64>,
    #[napi(js_name = "integrationPath1")]
    pub integration_path1: Vec<f64>,
    #[napi(js_name = "threshold")]
    pub threshold: Vec<f64>,
    #[napi(js_name = "avgCnt")]
    pub avg_cnt: Vec<f64>,
}

impl QraceControlAcquisition {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlAcquisitionNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        let index_read = f64::from(native.index);
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let scope_path0_read = unsafe { QraceControlScopePath::from_native(&native.scope_path0)? };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let scope_path1_read = unsafe { QraceControlScopePath::from_native(&native.scope_path1)? };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let integration_path0_read_native = unsafe { read_array(native.integration_path0, native.integration_path0_length) };
        let mut integration_path0_read = Vec::new();
        for item in &integration_path0_read_native {
            let read = *item;
            integration_path0_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let integration_path1_read_native = unsafe { read_array(native.integration_path1, native.integration_path1_length) };
        let mut integration_path1_read = Vec::new();
        for item in &integration_path1_read_native {
            let read = *item;
            integration_path1_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let threshold_read_native = unsafe { read_array(native.threshold, native.threshold_length) };
        let mut threshold_read = Vec::new();
        for item in &threshold_read_native {
            let read = *item;
            threshold_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let avg_cnt_read_native = unsafe { read_array(native.avg_cnt, native.avg_cnt_length) };
        let mut avg_cnt_read = Vec::new();
        for item in &avg_cnt_read_native {
            let read = f64::from(*item);
            avg_cnt_read.push(read);
        }
        Ok(Self {
            name: name_read,
            index: index_read,
            scope_path0: scope_path0_read,
            scope_path1: scope_path1_read,
            integration_path0: integration_path0_read,
            integration_path1: integration_path1_read,
            threshold: threshold_read,
            avg_cnt: avg_cnt_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlAcquisitionResultNative {
    label: *const c_char,
    protocol: i32,
    bin_mode: i32,
    repetitions: u32,
    kind: i32,
    values: *const f64,
    imaginary: *const f64,
    length: usize,
    counts: *const u32,
    occurrences: *const u32,
    distribution_length: usize,
    trace_ends: *const usize,
    trace_count: usize,
}

impl QraceControlAcquisitionResultNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlAcquisitionResult {
    #[napi(js_name = "label")]
    pub label: Option<String>,
    #[napi(js_name = "protocol")]
    pub protocol: f64,
    #[napi(js_name = "binMode")]
    pub bin_mode: f64,
    #[napi(js_name = "repetitions")]
    pub repetitions: f64,
    #[napi(js_name = "kind")]
    pub kind: f64,
    #[napi(js_name = "values")]
    pub values: Vec<f64>,
    #[napi(js_name = "imaginary")]
    pub imaginary: Vec<f64>,
    #[napi(js_name = "counts")]
    pub counts: Vec<f64>,
    #[napi(js_name = "occurrences")]
    pub occurrences: Vec<f64>,
    #[napi(js_name = "traceEnds")]
    pub trace_ends: Vec<f64>,
}

impl QraceControlAcquisitionResult {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceControlAcquisitionResultNative> {
        let label_native = arena.text(&self.label)?;
        let protocol_native = check_enum("QraceControlAcquisitionProtocol", &QRACE_CONTROL_ACQUISITION_PROTOCOL_VALUES, self.protocol)?;
        let bin_mode_native = check_enum("QraceControlBinMode", &QRACE_CONTROL_BIN_MODE_VALUES, self.bin_mode)?;
        let repetitions_native = to_u32("repetitions", self.repetitions)?;
        let kind_native = check_enum("QraceControlValuesKind", &QRACE_CONTROL_VALUES_KIND_VALUES, self.kind)?;
        let mut values_native = Vec::new();
        for item in &self.values {
            values_native.push(*item);
        }
        let values_native = arena.array(values_native);
        let mut imaginary_native = Vec::new();
        for item in &self.imaginary {
            imaginary_native.push(*item);
        }
        let imaginary_native = arena.array(imaginary_native);
        let length_native = get_length("length", &[self.values.len(), self.imaginary.len()])?;
        let mut counts_native = Vec::new();
        for item in &self.counts {
            counts_native.push(to_u32("counts", *item)?);
        }
        let counts_native = arena.array(counts_native);
        let mut occurrences_native = Vec::new();
        for item in &self.occurrences {
            occurrences_native.push(to_u32("occurrences", *item)?);
        }
        let occurrences_native = arena.array(occurrences_native);
        let distribution_length_native = get_length("distribution_length", &[self.counts.len(), self.occurrences.len()])?;
        let mut trace_ends_native = Vec::new();
        for item in &self.trace_ends {
            trace_ends_native.push(to_usize("trace_ends", *item)?);
        }
        let trace_ends_native = arena.array(trace_ends_native);
        let trace_count_native = get_length("trace_count", &[self.trace_ends.len()])?;
        Ok(QraceControlAcquisitionResultNative {
            label: label_native,
            protocol: protocol_native,
            bin_mode: bin_mode_native,
            repetitions: repetitions_native,
            kind: kind_native,
            values: values_native,
            imaginary: imaginary_native,
            length: length_native,
            counts: counts_native,
            occurrences: occurrences_native,
            distribution_length: distribution_length_native,
            trace_ends: trace_ends_native,
            trace_count: trace_count_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlAcquisitionResultNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let label_read = unsafe { read_text(native.label) };
        let protocol_read = f64::from(native.protocol);
        let bin_mode_read = f64::from(native.bin_mode);
        let repetitions_read = f64::from(native.repetitions);
        let kind_read = f64::from(native.kind);
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let values_read_native = unsafe { read_array(native.values, native.length) };
        let mut values_read = Vec::new();
        for item in &values_read_native {
            let read = *item;
            values_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let imaginary_read_native = unsafe { read_array(native.imaginary, native.length) };
        let mut imaginary_read = Vec::new();
        for item in &imaginary_read_native {
            let read = *item;
            imaginary_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let counts_read_native = unsafe { read_array(native.counts, native.distribution_length) };
        let mut counts_read = Vec::new();
        for item in &counts_read_native {
            let read = f64::from(*item);
            counts_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let occurrences_read_native = unsafe { read_array(native.occurrences, native.distribution_length) };
        let mut occurrences_read = Vec::new();
        for item in &occurrences_read_native {
            let read = f64::from(*item);
            occurrences_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let trace_ends_read_native = unsafe { read_array(native.trace_ends, native.trace_count) };
        let mut trace_ends_read = Vec::new();
        for item in &trace_ends_read_native {
            let read = from_usize(*item);
            trace_ends_read.push(read);
        }
        Ok(Self {
            label: label_read,
            protocol: protocol_read,
            bin_mode: bin_mode_read,
            repetitions: repetitions_read,
            kind: kind_read,
            values: values_read,
            imaginary: imaginary_read,
            counts: counts_read,
            occurrences: occurrences_read,
            trace_ends: trace_ends_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlAcquisitionSpecNative {
    name: *const c_char,
    num_bins: u32,
    index: *const u32,
}

impl QraceControlAcquisitionSpecNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlAcquisitionSpec {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "numBins")]
    pub num_bins: f64,
    #[napi(js_name = "index")]
    pub index: Option<f64>,
}

impl QraceControlAcquisitionSpec {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceControlAcquisitionSpecNative> {
        let name_native = arena.text(&self.name)?;
        let num_bins_native = to_u32("num_bins", self.num_bins)?;
        let index_native = match &self.index {
            Some(given) => {
                let value = to_u32("index", *given)?;
                arena.value(value)
            }
            None => ptr::null(),
        };
        Ok(QraceControlAcquisitionSpecNative {
            name: name_native,
            num_bins: num_bins_native,
            index: index_native,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlChannelMapNative {
    path0: *const u32,
    path0_length: usize,
    path1: *const u32,
    path1_length: usize,
}

impl QraceControlChannelMapNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlChannelMap {
    #[napi(js_name = "path0")]
    pub path0: Vec<f64>,
    #[napi(js_name = "path1")]
    pub path1: Vec<f64>,
}

impl QraceControlChannelMap {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceControlChannelMapNative> {
        let mut path0_native = Vec::new();
        for item in &self.path0 {
            path0_native.push(to_u32("path0", *item)?);
        }
        let path0_native = arena.array(path0_native);
        let path0_length_native = get_length("path0_length", &[self.path0.len()])?;
        let mut path1_native = Vec::new();
        for item in &self.path1 {
            path1_native.push(to_u32("path1", *item)?);
        }
        let path1_native = arena.array(path1_native);
        let path1_length_native = get_length("path1_length", &[self.path1.len()])?;
        Ok(QraceControlChannelMapNative {
            path0: path0_native,
            path0_length: path0_length_native,
            path1: path1_native,
            path1_length: path1_length_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlChannelMapNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let path0_read_native = unsafe { read_array(native.path0, native.path0_length) };
        let mut path0_read = Vec::new();
        for item in &path0_read_native {
            let read = f64::from(*item);
            path0_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let path1_read_native = unsafe { read_array(native.path1, native.path1_length) };
        let mut path1_read = Vec::new();
        for item in &path1_read_native {
            let read = f64::from(*item);
            path1_read.push(read);
        }
        Ok(Self {
            path0: path0_read,
            path1: path1_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlComplexNative {
    re: f64,
    im: f64,
}

impl QraceControlComplexNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlComplex {
    #[napi(js_name = "re")]
    pub re: f64,
    #[napi(js_name = "im")]
    pub im: f64,
}

impl QraceControlComplex {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, _arena: &mut Arena) -> Result<QraceControlComplexNative> {
        let re_native = self.re;
        let im_native = self.im;
        Ok(QraceControlComplexNative {
            re: re_native,
            im: im_native,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlDeviceOverrideNative {
    name: *const c_char,
    kind: u32,
    number: f64,
    text: *const c_char,
    flag: bool,
}

impl QraceControlDeviceOverrideNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlDeviceOverride {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "kind")]
    pub kind: f64,
    #[napi(js_name = "number")]
    pub number: f64,
    #[napi(js_name = "text")]
    pub text: Option<String>,
    #[napi(js_name = "flag")]
    pub flag: bool,
}

impl QraceControlDeviceOverride {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceControlDeviceOverrideNative> {
        let name_native = arena.text(&self.name)?;
        let kind_native = to_u32("kind", self.kind)?;
        let number_native = self.number;
        let text_native = arena.text(&self.text)?;
        let flag_native = self.flag;
        Ok(QraceControlDeviceOverrideNative {
            name: name_native,
            kind: kind_native,
            number: number_native,
            text: text_native,
            flag: flag_native,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlIdentityNative {
    manufacturer: *const c_char,
    model: *const c_char,
    serial: *const c_char,
    firmware_version: *const c_char,
    scpi_major: u32,
    scpi_minor: u32,
}

impl QraceControlIdentityNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlIdentity {
    #[napi(js_name = "manufacturer")]
    pub manufacturer: Option<String>,
    #[napi(js_name = "model")]
    pub model: Option<String>,
    #[napi(js_name = "serial")]
    pub serial: Option<String>,
    #[napi(js_name = "firmwareVersion")]
    pub firmware_version: Option<String>,
    #[napi(js_name = "scpiMajor")]
    pub scpi_major: f64,
    #[napi(js_name = "scpiMinor")]
    pub scpi_minor: f64,
}

impl QraceControlIdentity {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlIdentityNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let manufacturer_read = unsafe { read_text(native.manufacturer) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let model_read = unsafe { read_text(native.model) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let serial_read = unsafe { read_text(native.serial) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let firmware_version_read = unsafe { read_text(native.firmware_version) };
        let scpi_major_read = f64::from(native.scpi_major);
        let scpi_minor_read = f64::from(native.scpi_minor);
        Ok(Self {
            manufacturer: manufacturer_read,
            model: model_read,
            serial: serial_read,
            firmware_version: firmware_version_read,
            scpi_major: scpi_major_read,
            scpi_minor: scpi_minor_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlModuleNative {
    slot: u32,
    model: *const c_char,
    is_rf: bool,
}

impl QraceControlModuleNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlModule {
    #[napi(js_name = "slot")]
    pub slot: f64,
    #[napi(js_name = "model")]
    pub model: Option<String>,
    #[napi(js_name = "isRf")]
    pub is_rf: bool,
}

impl QraceControlModule {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlModuleNative) -> Result<Self> {
        let slot_read = f64::from(native.slot);
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let model_read = unsafe { read_text(native.model) };
        let is_rf_read = native.is_rf;
        Ok(Self {
            slot: slot_read,
            model: model_read,
            is_rf: is_rf_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlOutputNative {
    name: *const c_char,
    output_type: i32,
    width: u32,
    shape: *const usize,
    dimension_count: usize,
    length: usize,
    bools: *const bool,
    integers: *const i64,
    floats: *const f64,
}

impl QraceControlOutputNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlOutput {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "outputType")]
    pub output_type: f64,
    #[napi(js_name = "width")]
    pub width: f64,
    #[napi(js_name = "shape")]
    pub shape: Vec<f64>,
    #[napi(js_name = "bools")]
    pub bools: Vec<bool>,
    #[napi(js_name = "integers")]
    pub integers: Vec<BigInt>,
    #[napi(js_name = "floats")]
    pub floats: Vec<f64>,
}

impl QraceControlOutput {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlOutputNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        let output_type_read = f64::from(native.output_type);
        let width_read = f64::from(native.width);
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let shape_read_native = unsafe { read_array(native.shape, native.dimension_count) };
        let mut shape_read = Vec::new();
        for item in &shape_read_native {
            let read = from_usize(*item);
            shape_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let bools_read_native = unsafe { read_array(native.bools, native.length) };
        let mut bools_read = Vec::new();
        for item in &bools_read_native {
            let read = *item;
            bools_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let integers_read_native = unsafe { read_array(native.integers, native.length) };
        let mut integers_read = Vec::new();
        for item in &integers_read_native {
            let read = BigInt::from(*item);
            integers_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let floats_read_native = unsafe { read_array(native.floats, native.length) };
        let mut floats_read = Vec::new();
        for item in &floats_read_native {
            let read = *item;
            floats_read.push(read);
        }
        Ok(Self {
            name: name_read,
            output_type: output_type_read,
            width: width_read,
            shape: shape_read,
            bools: bools_read,
            integers: integers_read,
            floats: floats_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlPlacementNative {
    label: *const c_char,
    rel_time: f64,
    ref_op: *const c_char,
    ref_pt: u32,
    ref_pt_new: u32,
}

impl QraceControlPlacementNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlPlacement {
    #[napi(js_name = "label")]
    pub label: Option<String>,
    #[napi(js_name = "relTime")]
    pub rel_time: f64,
    #[napi(js_name = "refOp")]
    pub ref_op: Option<String>,
    #[napi(js_name = "refPt")]
    pub ref_pt: f64,
    #[napi(js_name = "refPtNew")]
    pub ref_pt_new: f64,
}

impl QraceControlPlacement {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceControlPlacementNative> {
        let label_native = arena.text(&self.label)?;
        let rel_time_native = self.rel_time;
        let ref_op_native = arena.text(&self.ref_op)?;
        let ref_pt_native = to_u32("ref_pt", self.ref_pt)?;
        let ref_pt_new_native = to_u32("ref_pt_new", self.ref_pt_new)?;
        Ok(QraceControlPlacementNative {
            label: label_native,
            rel_time: rel_time_native,
            ref_op: ref_op_native,
            ref_pt: ref_pt_native,
            ref_pt_new: ref_pt_new_native,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlScopePathNative {
    data: *const f64,
    length: usize,
    is_out_of_range: bool,
    avg_cnt: u32,
}

impl QraceControlScopePathNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlScopePath {
    #[napi(js_name = "data")]
    pub data: Vec<f64>,
    #[napi(js_name = "isOutOfRange")]
    pub is_out_of_range: bool,
    #[napi(js_name = "avgCnt")]
    pub avg_cnt: f64,
}

impl QraceControlScopePath {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlScopePathNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let data_read_native = unsafe { read_array(native.data, native.length) };
        let mut data_read = Vec::new();
        for item in &data_read_native {
            let read = *item;
            data_read.push(read);
        }
        let is_out_of_range_read = native.is_out_of_range;
        let avg_cnt_read = f64::from(native.avg_cnt);
        Ok(Self {
            data: data_read,
            is_out_of_range: is_out_of_range_read,
            avg_cnt: avg_cnt_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlSequencerStatusNative {
    status: i32,
    state: i32,
    exit_code: i32,
    info_flags: *const *const c_char,
    info_flag_count: usize,
    warn_flags: *const *const c_char,
    warn_flag_count: usize,
    err_flags: *const *const c_char,
    err_flag_count: usize,
    log: *const c_char,
}

impl QraceControlSequencerStatusNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlSequencerStatus {
    #[napi(js_name = "status")]
    pub status: f64,
    #[napi(js_name = "state")]
    pub state: f64,
    #[napi(js_name = "exitCode")]
    pub exit_code: f64,
    #[napi(js_name = "infoFlags")]
    pub info_flags: Vec<Option<String>>,
    #[napi(js_name = "warnFlags")]
    pub warn_flags: Vec<Option<String>>,
    #[napi(js_name = "errFlags")]
    pub err_flags: Vec<Option<String>>,
    #[napi(js_name = "log")]
    pub log: Option<String>,
}

impl QraceControlSequencerStatus {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlSequencerStatusNative) -> Result<Self> {
        let status_read = f64::from(native.status);
        let state_read = f64::from(native.state);
        let exit_code_read = f64::from(native.exit_code);
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let info_flags_read_native = unsafe { read_array(native.info_flags, native.info_flag_count) };
        let mut info_flags_read = Vec::new();
        for item in &info_flags_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { read_text(*item) };
            info_flags_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let warn_flags_read_native = unsafe { read_array(native.warn_flags, native.warn_flag_count) };
        let mut warn_flags_read = Vec::new();
        for item in &warn_flags_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { read_text(*item) };
            warn_flags_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let err_flags_read_native = unsafe { read_array(native.err_flags, native.err_flag_count) };
        let mut err_flags_read = Vec::new();
        for item in &err_flags_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { read_text(*item) };
            err_flags_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let log_read = unsafe { read_text(native.log) };
        Ok(Self {
            status: status_read,
            state: state_read,
            exit_code: exit_code_read,
            info_flags: info_flags_read,
            warn_flags: warn_flags_read,
            err_flags: err_flags_read,
            log: log_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlSpiModuleNative {
    address: u8,
    module_type: i32,
}

impl QraceControlSpiModuleNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlSpiModule {
    #[napi(js_name = "address")]
    pub address: f64,
    #[napi(js_name = "moduleType")]
    pub module_type: f64,
}

impl QraceControlSpiModule {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlSpiModuleNative) -> Result<Self> {
        let address_read = f64::from(native.address);
        let module_type_read = f64::from(native.module_type);
        Ok(Self {
            address: address_read,
            module_type: module_type_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlSpiModulesNative {
    count: usize,
    modules: [QraceControlSpiModuleNative; 15],
}

impl QraceControlSpiModulesNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlSpiModules {
    #[napi(js_name = "modules")]
    pub modules: Vec<QraceControlSpiModule>,
}

impl QraceControlSpiModules {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceControlSpiModulesNative) -> Result<Self> {
        let mut modules_read = Vec::new();
        for item in &native.modules[..native.count.min(15)] {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceControlSpiModule::from_native(item)? };
            modules_read.push(read);
        }
        Ok(Self {
            modules: modules_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlTimingConstraintNative {
    rel_time: f64,
    ref_schedulable: *const c_char,
    ref_pt: u32,
    ref_pt_new: u32,
}

impl QraceControlTimingConstraintNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlTimingConstraint {
    #[napi(js_name = "relTime")]
    pub rel_time: f64,
    #[napi(js_name = "refSchedulable")]
    pub ref_schedulable: Option<String>,
    #[napi(js_name = "refPt")]
    pub ref_pt: f64,
    #[napi(js_name = "refPtNew")]
    pub ref_pt_new: f64,
}

impl QraceControlTimingConstraint {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceControlTimingConstraintNative> {
        let rel_time_native = self.rel_time;
        let ref_schedulable_native = arena.text(&self.ref_schedulable)?;
        let ref_pt_native = to_u32("ref_pt", self.ref_pt)?;
        let ref_pt_new_native = to_u32("ref_pt_new", self.ref_pt_new)?;
        Ok(QraceControlTimingConstraintNative {
            rel_time: rel_time_native,
            ref_schedulable: ref_schedulable_native,
            ref_pt: ref_pt_native,
            ref_pt_new: ref_pt_new_native,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceControlWaveformNative {
    name: *const c_char,
    data: *const f64,
    length: usize,
    index: *const u32,
}

impl QraceControlWaveformNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceControlWaveform {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "data")]
    pub data: Vec<f64>,
    #[napi(js_name = "index")]
    pub index: Option<f64>,
}

impl QraceControlWaveform {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceControlWaveformNative> {
        let name_native = arena.text(&self.name)?;
        let mut data_native = Vec::new();
        for item in &self.data {
            data_native.push(*item);
        }
        let data_native = arena.array(data_native);
        let length_native = get_length("length", &[self.data.len()])?;
        let index_native = match &self.index {
            Some(given) => {
                let value = to_u32("index", *given)?;
                arena.value(value)
            }
            None => ptr::null(),
        };
        Ok(QraceControlWaveformNative {
            name: name_native,
            data: data_native,
            length: length_native,
            index: index_native,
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
        let message = read_text(library::qrace_control_last_error_message());
        let line = library::qrace_control_last_error_line();
        let column = library::qrace_control_last_error_column();
        let detail = read_text(library::qrace_control_last_error_detail());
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
    unsafe { library::qrace_control_free_string(pointer) };
    text
}

#[napi(js_name = "qraceControlAcquisitionsGet")]
pub fn qrace_control_acquisitions_get(acquisitions: Option<&NativeHandle>, index: f64) -> Result<QraceControlAcquisition> {
    let acquisitions = share(acquisitions);
    call_qrace_control_acquisitions_get(acquisitions, index, false)
}

fn call_qrace_control_acquisitions_get(acquisitions: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceControlAcquisition> {
    let holds = Holds::new(&[(&acquisitions, "QraceControlAcquisitions")], is_waiting)?;
    let acquisitions_native = holds.get_pointer(&acquisitions);
    let index_native = to_usize("index", index)?;
    let mut acquisition_native: QraceControlAcquisitionNative = QraceControlAcquisitionNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_acquisitions_get(acquisitions_native, index_native, &mut acquisition_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let acquisition_read = unsafe { QraceControlAcquisition::from_native(&acquisition_native)? };
    Ok(acquisition_read)
}

#[napi(js_name = "qraceControlAcquisitionsGetCount")]
pub fn qrace_control_acquisitions_get_count(acquisitions: Option<&NativeHandle>) -> Result<f64> {
    let acquisitions = share(acquisitions);
    call_qrace_control_acquisitions_get_count(acquisitions, false)
}

fn call_qrace_control_acquisitions_get_count(acquisitions: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&acquisitions, "QraceControlAcquisitions")], is_waiting)?;
    let acquisitions_native = holds.get_pointer(&acquisitions);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_acquisitions_get_count(acquisitions_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceControlChannelsGet")]
pub fn qrace_control_channels_get(channels: Option<&NativeHandle>) -> Result<QraceControlChannelMap> {
    let channels = share(channels);
    call_qrace_control_channels_get(channels, false)
}

fn call_qrace_control_channels_get(channels: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceControlChannelMap> {
    let holds = Holds::new(&[(&channels, "QraceControlChannels")], is_waiting)?;
    let channels_native = holds.get_pointer(&channels);
    let mut map_native: QraceControlChannelMapNative = QraceControlChannelMapNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_channels_get(channels_native, &mut map_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let map_read = unsafe { QraceControlChannelMap::from_native(&map_native)? };
    Ok(map_read)
}

#[napi(js_name = "qraceControlClusterInstructionsRead")]
pub fn qrace_control_cluster_instructions_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_qrace_control_cluster_instructions_read(text, format)
}

fn call_qrace_control_cluster_instructions_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("QraceControlFormat", &QRACE_CONTROL_FORMAT_VALUES, format)?;
    let mut instructions_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_cluster_instructions_read(text_native, format_native, &mut instructions_native) };
    check(status)?;
    let instructions_read = make_handle(instructions_native, library::qrace_control_cluster_instructions_free, "QraceControlClusterInstructions", true, None);
    Ok(instructions_read)
}

#[napi(js_name = "qraceControlClusterInstructionsToJson")]
pub fn qrace_control_cluster_instructions_to_json(instructions: Option<&NativeHandle>) -> Result<Option<String>> {
    let instructions = share(instructions);
    call_qrace_control_cluster_instructions_to_json(instructions, false)
}

fn call_qrace_control_cluster_instructions_to_json(instructions: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&instructions, "QraceControlClusterInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_cluster_instructions_to_json(instructions_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlCompile")]
pub fn qrace_control_compile<'env>(env: &'env Env, qasm: Option<String>, device: Option<&NativeHandle>, hardware: Option<&NativeHandle>, repetitions: f64, options: Option<&NativeHandle>) -> Result<Object<'env>> {
    let device = share(device);
    let hardware = share(hardware);
    let options = share(options);
    let handles = vec![device.clone(), hardware.clone(), options.clone()];
    LongCall::start(env, handles, move || call_qrace_control_compile(qasm, device, hardware, repetitions, options, true))
}

fn call_qrace_control_compile(qasm: Option<String>, device: Option<Arc<Handle>>, hardware: Option<Arc<Handle>>, repetitions: f64, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&device, "QraceControlDeviceConfig"), (&hardware, "QraceControlHardwareConfig"), (&options, "QraceControlConversionOptions")], is_waiting)?;
    let qasm_native = arena.text(&qasm)?;
    let device_native = holds.get_pointer(&device);
    let hardware_native = holds.get_pointer(&hardware);
    let repetitions_native = to_u32("repetitions", repetitions)?;
    let options_native = holds.get_pointer(&options);
    let mut compiled_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_compile(qasm_native, device_native, hardware_native, repetitions_native, options_native, &mut compiled_native) };
    check(status)?;
    let compiled_read = make_handle(compiled_native, library::qrace_control_compiled_instructions_free, "QraceControlCompiledInstructions", false, None);
    Ok(compiled_read)
}

#[napi(js_name = "qraceControlCompileToDevice")]
pub fn qrace_control_compile_to_device<'env>(env: &'env Env, schedule: Option<&NativeHandle>, device: Option<&NativeHandle>) -> Result<Object<'env>> {
    let schedule = share(schedule);
    let device = share(device);
    let handles = vec![schedule.clone(), device.clone()];
    LongCall::start(env, handles, move || call_qrace_control_compile_to_device(schedule, device, true))
}

fn call_qrace_control_compile_to_device(schedule: Option<Arc<Handle>>, device: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&schedule, "QraceControlSchedule"), (&device, "QraceControlDeviceConfig")], is_waiting)?;
    let schedule_native = holds.get_pointer(&schedule);
    let device_native = holds.get_pointer(&device);
    let mut timed_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_compile_to_device(schedule_native, device_native, &mut timed_native) };
    check(status)?;
    let timed_read = make_handle(timed_native, library::qrace_control_timed_schedule_free, "QraceControlTimedSchedule", false, None);
    Ok(timed_read)
}

#[napi(js_name = "qraceControlCompiledInstructionsGetCluster")]
pub fn qrace_control_compiled_instructions_get_cluster(compiled: Option<&NativeHandle>, name: Option<String>) -> Result<NativeHandle> {
    let compiled = share(compiled);
    call_qrace_control_compiled_instructions_get_cluster(compiled, name, false)
}

fn call_qrace_control_compiled_instructions_get_cluster(compiled: Option<Arc<Handle>>, name: Option<String>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&compiled, "QraceControlCompiledInstructions")], is_waiting)?;
    let compiled_native = holds.get_pointer(&compiled);
    let name_native = arena.text(&name)?;
    let mut instructions_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_compiled_instructions_get_cluster(compiled_native, name_native, &mut instructions_native) };
    check(status)?;
    let instructions_read = make_handle(instructions_native, library::qrace_control_cluster_instructions_free, "QraceControlClusterInstructions", true, None);
    Ok(instructions_read)
}

#[napi(object, object_from_js = false)]
pub struct QraceControlCompiledInstructionsGetGenericResult {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "value")]
    pub value: f64,
}

#[napi(js_name = "qraceControlCompiledInstructionsGetGeneric")]
pub fn qrace_control_compiled_instructions_get_generic(compiled: Option<&NativeHandle>, index: f64) -> Result<QraceControlCompiledInstructionsGetGenericResult> {
    let compiled = share(compiled);
    call_qrace_control_compiled_instructions_get_generic(compiled, index, false)
}

fn call_qrace_control_compiled_instructions_get_generic(compiled: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceControlCompiledInstructionsGetGenericResult> {
    let holds = Holds::new(&[(&compiled, "QraceControlCompiledInstructions")], is_waiting)?;
    let compiled_native = holds.get_pointer(&compiled);
    let index_native = to_usize("index", index)?;
    let mut name_native: *const c_char = ptr::null();
    let mut value_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_compiled_instructions_get_generic(compiled_native, index_native, &mut name_native, &mut value_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let name_read = unsafe { read_text(name_native) };
    let value_read = value_native;
    Ok(QraceControlCompiledInstructionsGetGenericResult {
        name: name_read,
        value: value_read,
    })
}

#[napi(js_name = "qraceControlCompiledInstructionsGetGenericCount")]
pub fn qrace_control_compiled_instructions_get_generic_count(compiled: Option<&NativeHandle>) -> Result<f64> {
    let compiled = share(compiled);
    call_qrace_control_compiled_instructions_get_generic_count(compiled, false)
}

fn call_qrace_control_compiled_instructions_get_generic_count(compiled: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&compiled, "QraceControlCompiledInstructions")], is_waiting)?;
    let compiled_native = holds.get_pointer(&compiled);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_compiled_instructions_get_generic_count(compiled_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceControlCompiledInstructionsGetName")]
pub fn qrace_control_compiled_instructions_get_name(compiled: Option<&NativeHandle>, index: f64) -> Result<Option<String>> {
    let compiled = share(compiled);
    call_qrace_control_compiled_instructions_get_name(compiled, index, false)
}

fn call_qrace_control_compiled_instructions_get_name(compiled: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&compiled, "QraceControlCompiledInstructions")], is_waiting)?;
    let compiled_native = holds.get_pointer(&compiled);
    let index_native = to_usize("index", index)?;
    let mut name_native: *const c_char = ptr::null();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_compiled_instructions_get_name(compiled_native, index_native, &mut name_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let name_read = unsafe { read_text(name_native) };
    Ok(name_read)
}

#[napi(js_name = "qraceControlCompiledInstructionsGetNameCount")]
pub fn qrace_control_compiled_instructions_get_name_count(compiled: Option<&NativeHandle>) -> Result<f64> {
    let compiled = share(compiled);
    call_qrace_control_compiled_instructions_get_name_count(compiled, false)
}

fn call_qrace_control_compiled_instructions_get_name_count(compiled: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&compiled, "QraceControlCompiledInstructions")], is_waiting)?;
    let compiled_native = holds.get_pointer(&compiled);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_compiled_instructions_get_name_count(compiled_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceControlCompiledInstructionsToJson")]
pub fn qrace_control_compiled_instructions_to_json(compiled: Option<&NativeHandle>) -> Result<Option<String>> {
    let compiled = share(compiled);
    call_qrace_control_compiled_instructions_to_json(compiled, false)
}

fn call_qrace_control_compiled_instructions_to_json(compiled: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&compiled, "QraceControlCompiledInstructions")], is_waiting)?;
    let compiled_native = holds.get_pointer(&compiled);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_compiled_instructions_to_json(compiled_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlComputeOutputs")]
pub fn qrace_control_compute_outputs<'env>(env: &'env Env, qasm: Option<String>, options: Option<&NativeHandle>, results: Vec<QraceControlAcquisitionResult>, repetitions: f64) -> Result<Object<'env>> {
    let options = share(options);
    let handles = vec![options.clone()];
    LongCall::start(env, handles, move || call_qrace_control_compute_outputs(qasm, options, results, repetitions, true))
}

fn call_qrace_control_compute_outputs(qasm: Option<String>, options: Option<Arc<Handle>>, results: Vec<QraceControlAcquisitionResult>, repetitions: f64, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let qasm_native = arena.text(&qasm)?;
    let options_native = holds.get_pointer(&options);
    let mut results_native = Vec::new();
    for item in &results {
        results_native.push(item.to_native(arena)?);
    }
    let results_native = arena.array(results_native);
    let count_native = get_length("count", &[results.len()])?;
    let repetitions_native = to_u32("repetitions", repetitions)?;
    let mut outputs_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_compute_outputs(qasm_native, options_native, results_native, count_native, repetitions_native, &mut outputs_native) };
    check(status)?;
    let outputs_read = make_handle(outputs_native, library::qrace_control_outputs_free, "QraceControlOutputs", false, None);
    Ok(outputs_read)
}

#[napi(js_name = "qraceControlConversionOptionsAddBools")]
pub fn qrace_control_conversion_options_add_bools(options: Option<&NativeHandle>, name: Option<String>, values: Vec<bool>, dimensions: Vec<f64>) -> Result<()> {
    let options = share(options);
    call_qrace_control_conversion_options_add_bools(options, name, values, dimensions, false)
}

fn call_qrace_control_conversion_options_add_bools(options: Option<Arc<Handle>>, name: Option<String>, values: Vec<bool>, dimensions: Vec<f64>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let name_native = arena.text(&name)?;
    let mut values_native = Vec::new();
    for item in &values {
        values_native.push(*item);
    }
    let values_native = arena.array(values_native);
    let count_native = get_length("count", &[values.len()])?;
    let mut dimensions_native = Vec::new();
    for item in &dimensions {
        dimensions_native.push(to_usize("dimensions", *item)?);
    }
    let dimensions_native = arena.array(dimensions_native);
    let dimension_count_native = get_length("dimension_count", &[dimensions.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_conversion_options_add_bools(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlConversionOptionsAddFloats")]
pub fn qrace_control_conversion_options_add_floats(options: Option<&NativeHandle>, name: Option<String>, values: Vec<f64>, dimensions: Vec<f64>) -> Result<()> {
    let options = share(options);
    call_qrace_control_conversion_options_add_floats(options, name, values, dimensions, false)
}

fn call_qrace_control_conversion_options_add_floats(options: Option<Arc<Handle>>, name: Option<String>, values: Vec<f64>, dimensions: Vec<f64>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let name_native = arena.text(&name)?;
    let mut values_native = Vec::new();
    for item in &values {
        values_native.push(*item);
    }
    let values_native = arena.array(values_native);
    let count_native = get_length("count", &[values.len()])?;
    let mut dimensions_native = Vec::new();
    for item in &dimensions {
        dimensions_native.push(to_usize("dimensions", *item)?);
    }
    let dimensions_native = arena.array(dimensions_native);
    let dimension_count_native = get_length("dimension_count", &[dimensions.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_conversion_options_add_floats(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlConversionOptionsAddInclude")]
pub fn qrace_control_conversion_options_add_include(options: Option<&NativeHandle>, name: Option<String>, text: Option<String>) -> Result<()> {
    let options = share(options);
    call_qrace_control_conversion_options_add_include(options, name, text, false)
}

fn call_qrace_control_conversion_options_add_include(options: Option<Arc<Handle>>, name: Option<String>, text: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let name_native = arena.text(&name)?;
    let text_native = arena.text(&text)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_conversion_options_add_include(options_native, name_native, text_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlConversionOptionsAddIntegers")]
pub fn qrace_control_conversion_options_add_integers(options: Option<&NativeHandle>, name: Option<String>, values: Vec<BigInt>, dimensions: Vec<f64>) -> Result<()> {
    let options = share(options);
    call_qrace_control_conversion_options_add_integers(options, name, values, dimensions, false)
}

fn call_qrace_control_conversion_options_add_integers(options: Option<Arc<Handle>>, name: Option<String>, values: Vec<BigInt>, dimensions: Vec<f64>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let name_native = arena.text(&name)?;
    let mut values_native = Vec::new();
    for item in &values {
        values_native.push(to_i64("values", item)?);
    }
    let values_native = arena.array(values_native);
    let count_native = get_length("count", &[values.len()])?;
    let mut dimensions_native = Vec::new();
    for item in &dimensions {
        dimensions_native.push(to_usize("dimensions", *item)?);
    }
    let dimensions_native = arena.array(dimensions_native);
    let dimension_count_native = get_length("dimension_count", &[dimensions.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_conversion_options_add_integers(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlConversionOptionsNew")]
pub fn qrace_control_conversion_options_new() -> Result<NativeHandle> {
    call_qrace_control_conversion_options_new()
}

fn call_qrace_control_conversion_options_new() -> Result<NativeHandle> {
    let mut options_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_conversion_options_new(&mut options_native) };
    check(status)?;
    let options_read = make_handle(options_native, library::qrace_control_conversion_options_free, "QraceControlConversionOptions", false, None);
    Ok(options_read)
}

#[napi(js_name = "qraceControlConversionOptionsSetDevice")]
pub fn qrace_control_conversion_options_set_device(options: Option<&NativeHandle>, device: Option<&NativeHandle>) -> Result<()> {
    let options = share(options);
    let device = share(device);
    call_qrace_control_conversion_options_set_device(options, device, false)
}

fn call_qrace_control_conversion_options_set_device(options: Option<Arc<Handle>>, device: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions"), (&device, "QraceControlDeviceConfig")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let device_native = holds.get_pointer(&device);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_conversion_options_set_device(options_native, device_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlConversionOptionsSetLoopStrategy")]
pub fn qrace_control_conversion_options_set_loop_strategy(options: Option<&NativeHandle>, strategy: f64) -> Result<()> {
    let options = share(options);
    call_qrace_control_conversion_options_set_loop_strategy(options, strategy, false)
}

fn call_qrace_control_conversion_options_set_loop_strategy(options: Option<Arc<Handle>>, strategy: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let strategy_native = to_u32("strategy", strategy)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_conversion_options_set_loop_strategy(options_native, strategy_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlConversionOptionsSetMaxOperations")]
pub fn qrace_control_conversion_options_set_max_operations(options: Option<&NativeHandle>, max_operations: BigInt) -> Result<()> {
    let options = share(options);
    call_qrace_control_conversion_options_set_max_operations(options, max_operations, false)
}

fn call_qrace_control_conversion_options_set_max_operations(options: Option<Arc<Handle>>, max_operations: BigInt, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let max_operations_native = to_u64("max_operations", &max_operations)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_conversion_options_set_max_operations(options_native, max_operations_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlConversionOptionsSetTimeStep")]
pub fn qrace_control_conversion_options_set_time_step(options: Option<&NativeHandle>, time_step: f64) -> Result<()> {
    let options = share(options);
    call_qrace_control_conversion_options_set_time_step(options, time_step, false)
}

fn call_qrace_control_conversion_options_set_time_step(options: Option<Arc<Handle>>, time_step: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let time_step_native = time_step;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_conversion_options_set_time_step(options_native, time_step_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlConvertToSchedule")]
pub fn qrace_control_convert_to_schedule<'env>(env: &'env Env, qasm: Option<String>, options: Option<&NativeHandle>) -> Result<Object<'env>> {
    let options = share(options);
    let handles = vec![options.clone()];
    LongCall::start(env, handles, move || call_qrace_control_convert_to_schedule(qasm, options, true))
}

fn call_qrace_control_convert_to_schedule(qasm: Option<String>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let qasm_native = arena.text(&qasm)?;
    let options_native = holds.get_pointer(&options);
    let mut schedule_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_convert_to_schedule(qasm_native, options_native, &mut schedule_native) };
    check(status)?;
    let schedule_read = make_handle(schedule_native, library::qrace_control_schedule_free, "QraceControlSchedule", false, None);
    Ok(schedule_read)
}

#[napi(js_name = "qraceControlDeviceConfigRead")]
pub fn qrace_control_device_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_qrace_control_device_config_read(text, format)
}

fn call_qrace_control_device_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("QraceControlFormat", &QRACE_CONTROL_FORMAT_VALUES, format)?;
    let mut config_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_device_config_read(text_native, format_native, &mut config_native) };
    check(status)?;
    let config_read = make_handle(config_native, library::qrace_control_device_config_free, "QraceControlDeviceConfig", true, None);
    Ok(config_read)
}

#[napi(js_name = "qraceControlDeviceConfigToJson")]
pub fn qrace_control_device_config_to_json(config: Option<&NativeHandle>) -> Result<Option<String>> {
    let config = share(config);
    call_qrace_control_device_config_to_json(config, false)
}

fn call_qrace_control_device_config_to_json(config: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&config, "QraceControlDeviceConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_device_config_to_json(config_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlGetVersion")]
pub fn qrace_control_get_version() -> Result<Option<String>> {
    call_qrace_control_get_version()
}

fn call_qrace_control_get_version() -> Result<Option<String>> {
    let mut version_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_get_version(&mut version_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let version_read = unsafe { take_text(version_native) };
    Ok(version_read)
}

#[napi(js_name = "qraceControlHardwareConfigRead")]
pub fn qrace_control_hardware_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_qrace_control_hardware_config_read(text, format)
}

fn call_qrace_control_hardware_config_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("QraceControlFormat", &QRACE_CONTROL_FORMAT_VALUES, format)?;
    let mut config_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_hardware_config_read(text_native, format_native, &mut config_native) };
    check(status)?;
    let config_read = make_handle(config_native, library::qrace_control_hardware_config_free, "QraceControlHardwareConfig", true, None);
    Ok(config_read)
}

#[napi(js_name = "qraceControlHardwareConfigToJson")]
pub fn qrace_control_hardware_config_to_json(config: Option<&NativeHandle>) -> Result<Option<String>> {
    let config = share(config);
    call_qrace_control_hardware_config_to_json(config, false)
}

fn call_qrace_control_hardware_config_to_json(config: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&config, "QraceControlHardwareConfig")], is_waiting)?;
    let config_native = holds.get_pointer(&config);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_hardware_config_to_json(config_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlNumbersGet")]
pub fn qrace_control_numbers_get(numbers: Option<&NativeHandle>) -> Result<Vec<BigInt>> {
    let numbers = share(numbers);
    call_qrace_control_numbers_get(numbers, false)
}

fn call_qrace_control_numbers_get(numbers: Option<Arc<Handle>>, is_waiting: bool) -> Result<Vec<BigInt>> {
    let holds = Holds::new(&[(&numbers, "QraceControlNumbers")], is_waiting)?;
    let numbers_native = holds.get_pointer(&numbers);
    let mut values_native: *const u64 = ptr::null();
    let mut length_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_numbers_get(numbers_native, &mut values_native, &mut length_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let values_read_native = unsafe { read_array(values_native, length_native) };
    let mut values_read = Vec::new();
    for item in &values_read_native {
        let read = BigInt::from(*item);
        values_read.push(read);
    }
    Ok(values_read)
}

#[napi(js_name = "qraceControlOperationConditional")]
pub fn qrace_control_operation_conditional(body: Option<&NativeHandle>, labels: Vec<Option<String>>, operator: f64) -> Result<NativeHandle> {
    let body = share(body);
    call_qrace_control_operation_conditional(body, labels, operator, false)
}

fn call_qrace_control_operation_conditional(body: Option<Arc<Handle>>, labels: Vec<Option<String>>, operator: f64, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&body, "QraceControlOperation")], is_waiting)?;
    let body_native = holds.get_pointer(&body);
    let mut labels_native = Vec::new();
    for item in &labels {
        labels_native.push(arena.text(item)?);
    }
    let labels_native = arena.array(labels_native);
    let label_count_native = get_length("label_count", &[labels.len()])?;
    let operator_native = to_u32("operator", operator)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_conditional(body_native, labels_native, label_count_native, operator_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationConditionalReset")]
pub fn qrace_control_operation_conditional_reset(qubit: Option<String>, acq_label: Option<String>, average_segment_repetitions: Option<bool>) -> Result<NativeHandle> {
    call_qrace_control_operation_conditional_reset(qubit, acq_label, average_segment_repetitions)
}

fn call_qrace_control_operation_conditional_reset(qubit: Option<String>, acq_label: Option<String>, average_segment_repetitions: Option<bool>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let qubit_native = arena.text(&qubit)?;
    let acq_label_native = arena.text(&acq_label)?;
    let average_segment_repetitions_native = match &average_segment_repetitions {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_conditional_reset(qubit_native, acq_label_native, average_segment_repetitions_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationDragPulse")]
pub fn qrace_control_operation_drag_pulse(amplitude: f64, beta: f64, duration: f64, port: Option<String>, clock: Option<String>, sigma: Option<f64>, phase: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_drag_pulse(amplitude, beta, duration, port, clock, sigma, phase)
}

fn call_qrace_control_operation_drag_pulse(amplitude: f64, beta: f64, duration: f64, port: Option<String>, clock: Option<String>, sigma: Option<f64>, phase: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let amplitude_native = amplitude;
    let beta_native = beta;
    let duration_native = duration;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let sigma_native = match &sigma {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let phase_native = phase;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_drag_pulse(amplitude_native, beta_native, duration_native, port_native, clock_native, sigma_native, phase_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationGate")]
pub fn qrace_control_operation_gate(gate: f64, qubits: Vec<Option<String>>, overrides: Vec<QraceControlDeviceOverride>) -> Result<NativeHandle> {
    call_qrace_control_operation_gate(gate, qubits, overrides)
}

fn call_qrace_control_operation_gate(gate: f64, qubits: Vec<Option<String>>, overrides: Vec<QraceControlDeviceOverride>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let gate_native = check_enum("QraceControlGate", &QRACE_CONTROL_GATE_VALUES, gate)?;
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(arena.text(item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    let mut overrides_native = Vec::new();
    for item in &overrides {
        overrides_native.push(item.to_native(arena)?);
    }
    let overrides_native = arena.array(overrides_native);
    let override_count_native = get_length("override_count", &[overrides.len()])?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_gate(gate_native, qubits_native, qubit_count_native, overrides_native, override_count_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationGaussPulse")]
pub fn qrace_control_operation_gauss_pulse(amplitude: f64, duration: f64, port: Option<String>, clock: Option<String>, sigma: Option<f64>, phase: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_gauss_pulse(amplitude, duration, port, clock, sigma, phase)
}

fn call_qrace_control_operation_gauss_pulse(amplitude: f64, duration: f64, port: Option<String>, clock: Option<String>, sigma: Option<f64>, phase: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let amplitude_native = amplitude;
    let duration_native = duration;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let sigma_native = match &sigma {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let phase_native = phase;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_gauss_pulse(amplitude_native, duration_native, port_native, clock_native, sigma_native, phase_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationIdlePulse")]
pub fn qrace_control_operation_idle_pulse(duration: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_idle_pulse(duration)
}

fn call_qrace_control_operation_idle_pulse(duration: f64) -> Result<NativeHandle> {
    let duration_native = duration;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_idle_pulse(duration_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationIqIntegration")]
pub fn qrace_control_operation_iq_integration(port: Option<String>, clock: Option<String>, duration: Option<f64>, acq_label: Option<String>, weights_a: Vec<f64>, weights_b: Vec<f64>, average_segment_repetitions: Option<bool>) -> Result<NativeHandle> {
    call_qrace_control_operation_iq_integration(port, clock, duration, acq_label, weights_a, weights_b, average_segment_repetitions)
}

fn call_qrace_control_operation_iq_integration(port: Option<String>, clock: Option<String>, duration: Option<f64>, acq_label: Option<String>, weights_a: Vec<f64>, weights_b: Vec<f64>, average_segment_repetitions: Option<bool>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let duration_native = match &duration {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let acq_label_native = arena.text(&acq_label)?;
    let mut weights_a_native = Vec::new();
    for item in &weights_a {
        weights_a_native.push(*item);
    }
    let weights_a_native = arena.array(weights_a_native);
    let mut weights_b_native = Vec::new();
    for item in &weights_b {
        weights_b_native.push(*item);
    }
    let weights_b_native = arena.array(weights_b_native);
    let weights_count_native = get_length("weights_count", &[weights_a.len(), weights_b.len()])?;
    let average_segment_repetitions_native = match &average_segment_repetitions {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_iq_integration(port_native, clock_native, duration_native, acq_label_native, weights_a_native, weights_b_native, weights_count_native, average_segment_repetitions_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationLoop")]
pub fn qrace_control_operation_loop(body: Option<&NativeHandle>, repetitions: f64, strategy: f64) -> Result<NativeHandle> {
    let body = share(body);
    call_qrace_control_operation_loop(body, repetitions, strategy, false)
}

fn call_qrace_control_operation_loop(body: Option<Arc<Handle>>, repetitions: f64, strategy: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&body, "QraceControlOperation")], is_waiting)?;
    let body_native = holds.get_pointer(&body);
    let repetitions_native = to_u32("repetitions", repetitions)?;
    let strategy_native = to_u32("strategy", strategy)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_loop(body_native, repetitions_native, strategy_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationMarkerPulse")]
pub fn qrace_control_operation_marker_pulse(duration: f64, port: Option<String>, clock: Option<String>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_marker_pulse(duration, port, clock, fine_start_delay, fine_end_delay)
}

fn call_qrace_control_operation_marker_pulse(duration: f64, port: Option<String>, clock: Option<String>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let duration_native = duration;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let fine_start_delay_native = fine_start_delay;
    let fine_end_delay_native = fine_end_delay;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_marker_pulse(duration_native, port_native, clock_native, fine_start_delay_native, fine_end_delay_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationMeasure")]
pub fn qrace_control_operation_measure(qubits: Vec<Option<String>>, acq_label: Option<String>, acq_protocol: Option<String>, average_segment_repetitions: Option<bool>, feedback_trigger_label: Option<String>, overrides: Vec<QraceControlDeviceOverride>) -> Result<NativeHandle> {
    call_qrace_control_operation_measure(qubits, acq_label, acq_protocol, average_segment_repetitions, feedback_trigger_label, overrides)
}

fn call_qrace_control_operation_measure(qubits: Vec<Option<String>>, acq_label: Option<String>, acq_protocol: Option<String>, average_segment_repetitions: Option<bool>, feedback_trigger_label: Option<String>, overrides: Vec<QraceControlDeviceOverride>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(arena.text(item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    let acq_label_native = arena.text(&acq_label)?;
    let acq_protocol_native = arena.text(&acq_protocol)?;
    let average_segment_repetitions_native = match &average_segment_repetitions {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let feedback_trigger_label_native = arena.text(&feedback_trigger_label)?;
    let mut overrides_native = Vec::new();
    for item in &overrides {
        overrides_native.push(item.to_native(arena)?);
    }
    let overrides_native = arena.array(overrides_native);
    let override_count_native = get_length("override_count", &[overrides.len()])?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_measure(qubits_native, qubit_count_native, acq_label_native, acq_protocol_native, average_segment_repetitions_native, feedback_trigger_label_native, overrides_native, override_count_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationNumericalPulse")]
pub fn qrace_control_operation_numerical_pulse(samples: Vec<QraceControlComplex>, t_samples: Vec<f64>, port: Option<String>, clock: Option<String>, amplitude: Option<QraceControlComplex>, interpolation: f64, phase: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_numerical_pulse(samples, t_samples, port, clock, amplitude, interpolation, phase)
}

fn call_qrace_control_operation_numerical_pulse(samples: Vec<QraceControlComplex>, t_samples: Vec<f64>, port: Option<String>, clock: Option<String>, amplitude: Option<QraceControlComplex>, interpolation: f64, phase: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let mut samples_native = Vec::new();
    for item in &samples {
        samples_native.push(item.to_native(arena)?);
    }
    let samples_native = arena.array(samples_native);
    let mut t_samples_native = Vec::new();
    for item in &t_samples {
        t_samples_native.push(*item);
    }
    let t_samples_native = arena.array(t_samples_native);
    let count_native = get_length("count", &[samples.len(), t_samples.len()])?;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let amplitude_native = match &amplitude {
        Some(given) => {
            let value = given.to_native(arena)?;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let interpolation_native = to_u32("interpolation", interpolation)?;
    let phase_native = phase;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_numerical_pulse(samples_native, t_samples_native, count_native, port_native, clock_native, amplitude_native, interpolation_native, phase_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationRampPulse")]
pub fn qrace_control_operation_ramp_pulse(amplitude: f64, duration: f64, port: Option<String>, clock: Option<String>, phase: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_ramp_pulse(amplitude, duration, port, clock, phase)
}

fn call_qrace_control_operation_ramp_pulse(amplitude: f64, duration: f64, port: Option<String>, clock: Option<String>, phase: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let amplitude_native = amplitude;
    let duration_native = duration;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let phase_native = phase;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_ramp_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationReadClockPhase")]
pub fn qrace_control_operation_read_clock_phase(clock: Option<String>, reading: Option<String>) -> Result<NativeHandle> {
    call_qrace_control_operation_read_clock_phase(clock, reading)
}

fn call_qrace_control_operation_read_clock_phase(clock: Option<String>, reading: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let clock_native = arena.text(&clock)?;
    let reading_native = arena.text(&reading)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_read_clock_phase(clock_native, reading_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationResetClockPhase")]
pub fn qrace_control_operation_reset_clock_phase(clock: Option<String>) -> Result<NativeHandle> {
    call_qrace_control_operation_reset_clock_phase(clock)
}

fn call_qrace_control_operation_reset_clock_phase(clock: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let clock_native = arena.text(&clock)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_reset_clock_phase(clock_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationRxy")]
pub fn qrace_control_operation_rxy(theta: f64, phi: f64, qubit: Option<String>, overrides: Vec<QraceControlDeviceOverride>) -> Result<NativeHandle> {
    call_qrace_control_operation_rxy(theta, phi, qubit, overrides)
}

fn call_qrace_control_operation_rxy(theta: f64, phi: f64, qubit: Option<String>, overrides: Vec<QraceControlDeviceOverride>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let theta_native = theta;
    let phi_native = phi;
    let qubit_native = arena.text(&qubit)?;
    let mut overrides_native = Vec::new();
    for item in &overrides {
        overrides_native.push(item.to_native(arena)?);
    }
    let overrides_native = arena.array(overrides_native);
    let override_count_native = get_length("override_count", &[overrides.len()])?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_rxy(theta_native, phi_native, qubit_native, overrides_native, override_count_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationRz")]
pub fn qrace_control_operation_rz(theta: f64, qubit: Option<String>, overrides: Vec<QraceControlDeviceOverride>) -> Result<NativeHandle> {
    call_qrace_control_operation_rz(theta, qubit, overrides)
}

fn call_qrace_control_operation_rz(theta: f64, qubit: Option<String>, overrides: Vec<QraceControlDeviceOverride>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let theta_native = theta;
    let qubit_native = arena.text(&qubit)?;
    let mut overrides_native = Vec::new();
    for item in &overrides {
        overrides_native.push(item.to_native(arena)?);
    }
    let overrides_native = arena.array(overrides_native);
    let override_count_native = get_length("override_count", &[overrides.len()])?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_rz(theta_native, qubit_native, overrides_native, override_count_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationSchedule")]
pub fn qrace_control_operation_schedule(schedule: Option<&NativeHandle>) -> Result<NativeHandle> {
    let schedule = share(schedule);
    call_qrace_control_operation_schedule(schedule, false)
}

fn call_qrace_control_operation_schedule(schedule: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&schedule, "QraceControlSchedule")], is_waiting)?;
    let schedule_native = holds.get_pointer(&schedule);
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_schedule(schedule_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationSetClockFrequency")]
pub fn qrace_control_operation_set_clock_frequency(clock: Option<String>, frequency: Option<f64>) -> Result<NativeHandle> {
    call_qrace_control_operation_set_clock_frequency(clock, frequency)
}

fn call_qrace_control_operation_set_clock_frequency(clock: Option<String>, frequency: Option<f64>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let clock_native = arena.text(&clock)?;
    let frequency_native = match &frequency {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_set_clock_frequency(clock_native, frequency_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationSetClockPhase")]
pub fn qrace_control_operation_set_clock_phase(phase: f64, clock: Option<String>) -> Result<NativeHandle> {
    call_qrace_control_operation_set_clock_phase(phase, clock)
}

fn call_qrace_control_operation_set_clock_phase(phase: f64, clock: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let phase_native = phase;
    let clock_native = arena.text(&clock)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_set_clock_phase(phase_native, clock_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationSetClockPhaseByReadings")]
pub fn qrace_control_operation_set_clock_phase_by_readings(phase: f64, clock: Option<String>, names: Vec<Option<String>>, factors: Vec<f64>) -> Result<NativeHandle> {
    call_qrace_control_operation_set_clock_phase_by_readings(phase, clock, names, factors)
}

fn call_qrace_control_operation_set_clock_phase_by_readings(phase: f64, clock: Option<String>, names: Vec<Option<String>>, factors: Vec<f64>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let phase_native = phase;
    let clock_native = arena.text(&clock)?;
    let mut names_native = Vec::new();
    for item in &names {
        names_native.push(arena.text(item)?);
    }
    let names_native = arena.array(names_native);
    let mut factors_native = Vec::new();
    for item in &factors {
        factors_native.push(*item);
    }
    let factors_native = arena.array(factors_native);
    let count_native = get_length("count", &[names.len(), factors.len()])?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_set_clock_phase_by_readings(phase_native, clock_native, names_native, factors_native, count_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationShiftClockPhase")]
pub fn qrace_control_operation_shift_clock_phase(phase_shift: f64, clock: Option<String>) -> Result<NativeHandle> {
    call_qrace_control_operation_shift_clock_phase(phase_shift, clock)
}

fn call_qrace_control_operation_shift_clock_phase(phase_shift: f64, clock: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let phase_shift_native = phase_shift;
    let clock_native = arena.text(&clock)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_shift_clock_phase(phase_shift_native, clock_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationShiftClockPhaseByReadings")]
pub fn qrace_control_operation_shift_clock_phase_by_readings(phase_shift: f64, clock: Option<String>, names: Vec<Option<String>>, factors: Vec<f64>) -> Result<NativeHandle> {
    call_qrace_control_operation_shift_clock_phase_by_readings(phase_shift, clock, names, factors)
}

fn call_qrace_control_operation_shift_clock_phase_by_readings(phase_shift: f64, clock: Option<String>, names: Vec<Option<String>>, factors: Vec<f64>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let phase_shift_native = phase_shift;
    let clock_native = arena.text(&clock)?;
    let mut names_native = Vec::new();
    for item in &names {
        names_native.push(arena.text(item)?);
    }
    let names_native = arena.array(names_native);
    let mut factors_native = Vec::new();
    for item in &factors {
        factors_native.push(*item);
    }
    let factors_native = arena.array(factors_native);
    let count_native = get_length("count", &[names.len(), factors.len()])?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_shift_clock_phase_by_readings(phase_shift_native, clock_native, names_native, factors_native, count_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationSoftSquarePulse")]
pub fn qrace_control_operation_soft_square_pulse(amplitude: f64, duration: f64, port: Option<String>, clock: Option<String>, phase: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_soft_square_pulse(amplitude, duration, port, clock, phase)
}

fn call_qrace_control_operation_soft_square_pulse(amplitude: f64, duration: f64, port: Option<String>, clock: Option<String>, phase: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let amplitude_native = amplitude;
    let duration_native = duration;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let phase_native = phase;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_soft_square_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationSquarePulse")]
pub fn qrace_control_operation_square_pulse(amplitude: QraceControlComplex, duration: f64, port: Option<String>, clock: Option<String>, phase: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_square_pulse(amplitude, duration, port, clock, phase)
}

fn call_qrace_control_operation_square_pulse(amplitude: QraceControlComplex, duration: f64, port: Option<String>, clock: Option<String>, phase: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let amplitude_native = amplitude.to_native(arena)?;
    let duration_native = duration;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let phase_native = phase;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_square_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationStepped")]
pub fn qrace_control_operation_stepped(operation: Option<&NativeHandle>, step: f64) -> Result<NativeHandle> {
    let operation = share(operation);
    call_qrace_control_operation_stepped(operation, step, false)
}

fn call_qrace_control_operation_stepped(operation: Option<Arc<Handle>>, step: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&operation, "QraceControlOperation")], is_waiting)?;
    let operation_native = holds.get_pointer(&operation);
    let step_native = step;
    let mut stepped_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_stepped(operation_native, step_native, &mut stepped_native) };
    check(status)?;
    let stepped_read = make_handle(stepped_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(stepped_read)
}

#[napi(js_name = "qraceControlOperationStretchDelay")]
pub fn qrace_control_operation_stretch_delay(duration: f64, names: Vec<Option<String>>, factors: Vec<f64>) -> Result<NativeHandle> {
    call_qrace_control_operation_stretch_delay(duration, names, factors)
}

fn call_qrace_control_operation_stretch_delay(duration: f64, names: Vec<Option<String>>, factors: Vec<f64>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let duration_native = duration;
    let mut names_native = Vec::new();
    for item in &names {
        names_native.push(arena.text(item)?);
    }
    let names_native = arena.array(names_native);
    let mut factors_native = Vec::new();
    for item in &factors {
        factors_native.push(*item);
    }
    let factors_native = arena.array(factors_native);
    let count_native = get_length("count", &[names.len(), factors.len()])?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_stretch_delay(duration_native, names_native, factors_native, count_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationSynchronize")]
pub fn qrace_control_operation_synchronize() -> Result<NativeHandle> {
    call_qrace_control_operation_synchronize()
}

fn call_qrace_control_operation_synchronize() -> Result<NativeHandle> {
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_synchronize(&mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationThresholdedIqIntegration")]
pub fn qrace_control_operation_thresholded_iq_integration(port: Option<String>, clock: Option<String>, duration: f64, acq_label: Option<String>, acq_rotation: f64, acq_threshold: f64, average_segment_repetitions: Option<bool>, feedback_trigger_label: Option<String>) -> Result<NativeHandle> {
    call_qrace_control_operation_thresholded_iq_integration(port, clock, duration, acq_label, acq_rotation, acq_threshold, average_segment_repetitions, feedback_trigger_label)
}

fn call_qrace_control_operation_thresholded_iq_integration(port: Option<String>, clock: Option<String>, duration: f64, acq_label: Option<String>, acq_rotation: f64, acq_threshold: f64, average_segment_repetitions: Option<bool>, feedback_trigger_label: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let duration_native = duration;
    let acq_label_native = arena.text(&acq_label)?;
    let acq_rotation_native = acq_rotation;
    let acq_threshold_native = acq_threshold;
    let average_segment_repetitions_native = match &average_segment_repetitions {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let feedback_trigger_label_native = arena.text(&feedback_trigger_label)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_thresholded_iq_integration(port_native, clock_native, duration_native, acq_label_native, acq_rotation_native, acq_threshold_native, average_segment_repetitions_native, feedback_trigger_label_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationThresholdedTriggerCount")]
pub fn qrace_control_operation_thresholded_trigger_count(port: Option<String>, clock: Option<String>, duration: f64, threshold: f64, feedback_trigger_condition: f64, acq_label: Option<String>, average_segment_repetitions: Option<bool>, feedback_trigger_label: Option<String>) -> Result<NativeHandle> {
    call_qrace_control_operation_thresholded_trigger_count(port, clock, duration, threshold, feedback_trigger_condition, acq_label, average_segment_repetitions, feedback_trigger_label)
}

fn call_qrace_control_operation_thresholded_trigger_count(port: Option<String>, clock: Option<String>, duration: f64, threshold: f64, feedback_trigger_condition: f64, acq_label: Option<String>, average_segment_repetitions: Option<bool>, feedback_trigger_label: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let duration_native = duration;
    let threshold_native = to_u32("threshold", threshold)?;
    let feedback_trigger_condition_native = to_u32("feedback_trigger_condition", feedback_trigger_condition)?;
    let acq_label_native = arena.text(&acq_label)?;
    let average_segment_repetitions_native = match &average_segment_repetitions {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let feedback_trigger_label_native = arena.text(&feedback_trigger_label)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_thresholded_trigger_count(port_native, clock_native, duration_native, threshold_native, feedback_trigger_condition_native, acq_label_native, average_segment_repetitions_native, feedback_trigger_label_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationTimestamp")]
pub fn qrace_control_operation_timestamp(port: Option<String>, clock: Option<String>) -> Result<NativeHandle> {
    call_qrace_control_operation_timestamp(port, clock)
}

fn call_qrace_control_operation_timestamp(port: Option<String>, clock: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_timestamp(port_native, clock_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationTimetag")]
pub fn qrace_control_operation_timetag(duration: f64, port: Option<String>, clock: Option<String>, acq_label: Option<String>, average_segment_repetitions: Option<bool>, time_source: f64, time_ref: f64, time_ref_port: Option<String>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_timetag(duration, port, clock, acq_label, average_segment_repetitions, time_source, time_ref, time_ref_port, fine_start_delay, fine_end_delay)
}

fn call_qrace_control_operation_timetag(duration: f64, port: Option<String>, clock: Option<String>, acq_label: Option<String>, average_segment_repetitions: Option<bool>, time_source: f64, time_ref: f64, time_ref_port: Option<String>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let duration_native = duration;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let acq_label_native = arena.text(&acq_label)?;
    let average_segment_repetitions_native = match &average_segment_repetitions {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let time_source_native = to_u32("time_source", time_source)?;
    let time_ref_native = to_u32("time_ref", time_ref)?;
    let time_ref_port_native = arena.text(&time_ref_port)?;
    let fine_start_delay_native = fine_start_delay;
    let fine_end_delay_native = fine_end_delay;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_timetag(duration_native, port_native, clock_native, acq_label_native, average_segment_repetitions_native, time_source_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationTimetagTrace")]
pub fn qrace_control_operation_timetag_trace(duration: f64, port: Option<String>, clock: Option<String>, acq_label: Option<String>, time_ref: f64, time_ref_port: Option<String>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_timetag_trace(duration, port, clock, acq_label, time_ref, time_ref_port, fine_start_delay, fine_end_delay)
}

fn call_qrace_control_operation_timetag_trace(duration: f64, port: Option<String>, clock: Option<String>, acq_label: Option<String>, time_ref: f64, time_ref_port: Option<String>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let duration_native = duration;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let acq_label_native = arena.text(&acq_label)?;
    let time_ref_native = to_u32("time_ref", time_ref)?;
    let time_ref_port_native = arena.text(&time_ref_port)?;
    let fine_start_delay_native = fine_start_delay;
    let fine_end_delay_native = fine_end_delay;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_timetag_trace(duration_native, port_native, clock_native, acq_label_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationTrace")]
pub fn qrace_control_operation_trace(duration: f64, port: Option<String>, clock: Option<String>, acq_label: Option<String>) -> Result<NativeHandle> {
    call_qrace_control_operation_trace(duration, port, clock, acq_label)
}

fn call_qrace_control_operation_trace(duration: f64, port: Option<String>, clock: Option<String>, acq_label: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let duration_native = duration;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let acq_label_native = arena.text(&acq_label)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_trace(duration_native, port_native, clock_native, acq_label_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationTriggerCount")]
pub fn qrace_control_operation_trigger_count(port: Option<String>, clock: Option<String>, duration: f64, acq_label: Option<String>, average_segment_repetitions: Option<bool>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_trigger_count(port, clock, duration, acq_label, average_segment_repetitions, fine_start_delay, fine_end_delay)
}

fn call_qrace_control_operation_trigger_count(port: Option<String>, clock: Option<String>, duration: f64, acq_label: Option<String>, average_segment_repetitions: Option<bool>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let duration_native = duration;
    let acq_label_native = arena.text(&acq_label)?;
    let average_segment_repetitions_native = match &average_segment_repetitions {
        Some(given) => {
            let value = *given;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let fine_start_delay_native = fine_start_delay;
    let fine_end_delay_native = fine_end_delay;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_trigger_count(port_native, clock_native, duration_native, acq_label_native, average_segment_repetitions_native, fine_start_delay_native, fine_end_delay_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationTriggerCountDistribution")]
pub fn qrace_control_operation_trigger_count_distribution(port: Option<String>, clock: Option<String>, duration: f64, acq_label: Option<String>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    call_qrace_control_operation_trigger_count_distribution(port, clock, duration, acq_label, fine_start_delay, fine_end_delay)
}

fn call_qrace_control_operation_trigger_count_distribution(port: Option<String>, clock: Option<String>, duration: f64, acq_label: Option<String>, fine_start_delay: f64, fine_end_delay: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let duration_native = duration;
    let acq_label_native = arena.text(&acq_label)?;
    let fine_start_delay_native = fine_start_delay;
    let fine_end_delay_native = fine_end_delay;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_trigger_count_distribution(port_native, clock_native, duration_native, acq_label_native, fine_start_delay_native, fine_end_delay_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOperationVoltageOffset")]
pub fn qrace_control_operation_voltage_offset(offset_path_i: f64, offset_path_q: f64, port: Option<String>, clock: Option<String>) -> Result<NativeHandle> {
    call_qrace_control_operation_voltage_offset(offset_path_i, offset_path_q, port, clock)
}

fn call_qrace_control_operation_voltage_offset(offset_path_i: f64, offset_path_q: f64, port: Option<String>, clock: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let offset_path_i_native = offset_path_i;
    let offset_path_q_native = offset_path_q;
    let port_native = arena.text(&port)?;
    let clock_native = arena.text(&clock)?;
    let mut operation_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_operation_voltage_offset(offset_path_i_native, offset_path_q_native, port_native, clock_native, &mut operation_native) };
    check(status)?;
    let operation_read = make_handle(operation_native, library::qrace_control_operation_free, "QraceControlOperation", false, None);
    Ok(operation_read)
}

#[napi(js_name = "qraceControlOutputsGet")]
pub fn qrace_control_outputs_get(outputs: Option<&NativeHandle>, index: f64) -> Result<QraceControlOutput> {
    let outputs = share(outputs);
    call_qrace_control_outputs_get(outputs, index, false)
}

fn call_qrace_control_outputs_get(outputs: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceControlOutput> {
    let holds = Holds::new(&[(&outputs, "QraceControlOutputs")], is_waiting)?;
    let outputs_native = holds.get_pointer(&outputs);
    let index_native = to_usize("index", index)?;
    let mut output_native: QraceControlOutputNative = QraceControlOutputNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_outputs_get(outputs_native, index_native, &mut output_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let output_read = unsafe { QraceControlOutput::from_native(&output_native)? };
    Ok(output_read)
}

#[napi(js_name = "qraceControlOutputsGetCount")]
pub fn qrace_control_outputs_get_count(outputs: Option<&NativeHandle>) -> Result<f64> {
    let outputs = share(outputs);
    call_qrace_control_outputs_get_count(outputs, false)
}

fn call_qrace_control_outputs_get_count(outputs: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&outputs, "QraceControlOutputs")], is_waiting)?;
    let outputs_native = holds.get_pointer(&outputs);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_outputs_get_count(outputs_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceControlQasmInspect")]
pub fn qrace_control_qasm_inspect<'env>(env: &'env Env, qasm: Option<String>, options: Option<&NativeHandle>) -> Result<Object<'env>> {
    let options = share(options);
    let handles = vec![options.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qasm_inspect(qasm, options, true))
}

fn call_qrace_control_qasm_inspect(qasm: Option<String>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&options, "QraceControlConversionOptions")], is_waiting)?;
    let qasm_native = arena.text(&qasm)?;
    let options_native = holds.get_pointer(&options);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qasm_inspect(qasm_native, options_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlQasmParse")]
pub fn qrace_control_qasm_parse<'env>(env: &'env Env, qasm: Option<String>) -> Result<Object<'env>> {
    let handles = vec![];
    LongCall::start(env, handles, move || call_qrace_control_qasm_parse(qasm))
}

fn call_qrace_control_qasm_parse(qasm: Option<String>) -> Result<Option<String>> {
    let arena = &mut Arena::default();
    let qasm_native = arena.text(&qasm)?;
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qasm_parse(qasm_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlQbloxArm")]
pub fn qrace_control_qblox_arm<'env>(env: &'env Env, cluster: Option<&NativeHandle>, instructions: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let instructions = share(instructions);
    let handles = vec![cluster.clone(), instructions.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_arm(cluster, instructions, true))
}

fn call_qrace_control_qblox_arm(cluster: Option<Arc<Handle>>, instructions: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster"), (&instructions, "QraceControlClusterInstructions")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let instructions_native = holds.get_pointer(&instructions);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_arm(cluster_native, instructions_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxArmSequencer")]
pub fn qrace_control_qblox_arm_sequencer<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_arm_sequencer(cluster, slot, sequencer, true))
}

fn call_qrace_control_qblox_arm_sequencer(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_arm_sequencer(cluster_native, slot_native, sequencer_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxCheckErrorQueue")]
pub fn qrace_control_qblox_check_error_queue<'env>(env: &'env Env, cluster: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_check_error_queue(cluster, true))
}

fn call_qrace_control_qblox_check_error_queue(cluster: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_check_error_queue(cluster_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxCompile")]
pub fn qrace_control_qblox_compile<'env>(env: &'env Env, schedule: Option<&NativeHandle>, hardware: Option<&NativeHandle>) -> Result<Object<'env>> {
    let schedule = share(schedule);
    let hardware = share(hardware);
    let handles = vec![schedule.clone(), hardware.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_compile(schedule, hardware, true))
}

fn call_qrace_control_qblox_compile(schedule: Option<Arc<Handle>>, hardware: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&schedule, "QraceControlTimedSchedule"), (&hardware, "QraceControlHardwareConfig")], is_waiting)?;
    let schedule_native = holds.get_pointer(&schedule);
    let hardware_native = holds.get_pointer(&hardware);
    let mut compiled_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_compile(schedule_native, hardware_native, &mut compiled_native) };
    check(status)?;
    let compiled_read = make_handle(compiled_native, library::qrace_control_compiled_instructions_free, "QraceControlCompiledInstructions", false, None);
    Ok(compiled_read)
}

#[napi(js_name = "qraceControlQbloxConnect")]
pub fn qrace_control_qblox_connect<'env>(env: &'env Env, address: Option<String>, timeout_ms: f64) -> Result<Object<'env>> {
    let handles = vec![];
    LongCall::start(env, handles, move || call_qrace_control_qblox_connect(address, timeout_ms))
}

fn call_qrace_control_qblox_connect(address: Option<String>, timeout_ms: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let address_native = arena.text(&address)?;
    let timeout_ms_native = to_u32("timeout_ms", timeout_ms)?;
    let mut cluster_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_connect(address_native, timeout_ms_native, &mut cluster_native) };
    check(status)?;
    let cluster_read = make_handle(cluster_native, library::qrace_control_qblox_close, "QraceControlQbloxCluster", false, None);
    Ok(cluster_read)
}

#[napi(js_name = "qraceControlQbloxDeleteAcquisitionData")]
pub fn qrace_control_qblox_delete_acquisition_data<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_delete_acquisition_data(cluster, slot, sequencer, true))
}

fn call_qrace_control_qblox_delete_acquisition_data(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_delete_acquisition_data(cluster_native, slot_native, sequencer_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxGetAcquisitionChannelMap")]
pub fn qrace_control_qblox_get_acquisition_channel_map<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_acquisition_channel_map(cluster, slot, sequencer, true))
}

fn call_qrace_control_qblox_get_acquisition_channel_map(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let mut channels_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_acquisition_channel_map(cluster_native, slot_native, sequencer_native, &mut channels_native) };
    check(status)?;
    let channels_read = make_handle(channels_native, library::qrace_control_channels_free, "QraceControlChannels", false, None);
    Ok(channels_read)
}

#[napi(js_name = "qraceControlQbloxGetAcquisitions")]
pub fn qrace_control_qblox_get_acquisitions<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_acquisitions(cluster, slot, sequencer, true))
}

fn call_qrace_control_qblox_get_acquisitions(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let mut acquisitions_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_acquisitions(cluster_native, slot_native, sequencer_native, &mut acquisitions_native) };
    check(status)?;
    let acquisitions_read = make_handle(acquisitions_native, library::qrace_control_acquisitions_free, "QraceControlAcquisitions", false, None);
    Ok(acquisitions_read)
}

#[napi(js_name = "qraceControlQbloxGetChannelMap")]
pub fn qrace_control_qblox_get_channel_map<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_channel_map(cluster, slot, sequencer, true))
}

fn call_qrace_control_qblox_get_channel_map(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let mut channels_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_channel_map(cluster_native, slot_native, sequencer_native, &mut channels_native) };
    check(status)?;
    let channels_read = make_handle(channels_native, library::qrace_control_channels_free, "QraceControlChannels", false, None);
    Ok(channels_read)
}

#[napi(js_name = "qraceControlQbloxGetIdentity")]
pub fn qrace_control_qblox_get_identity<'env>(env: &'env Env, cluster: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_identity(cluster, true))
}

fn call_qrace_control_qblox_get_identity(cluster: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceControlIdentity> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let mut identity_native: QraceControlIdentityNative = QraceControlIdentityNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_identity(cluster_native, &mut identity_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let identity_read = unsafe { QraceControlIdentity::from_native(&identity_native)? };
    Ok(identity_read)
}

#[napi(js_name = "qraceControlQbloxGetIoChannelConfig")]
pub fn qrace_control_qblox_get_io_channel_config<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, channel: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_io_channel_config(cluster, slot, channel, true))
}

fn call_qrace_control_qblox_get_io_channel_config(cluster: Option<Arc<Handle>>, slot: f64, channel: f64, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let channel_native = to_u32("channel", channel)?;
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_io_channel_config(cluster_native, slot_native, channel_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlQbloxGetIoChannelScopeData")]
pub fn qrace_control_qblox_get_io_channel_scope_data<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, channel: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_io_channel_scope_data(cluster, slot, channel, true))
}

fn call_qrace_control_qblox_get_io_channel_scope_data(cluster: Option<Arc<Handle>>, slot: f64, channel: f64, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let channel_native = to_u32("channel", channel)?;
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_io_channel_scope_data(cluster_native, slot_native, channel_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlQbloxGetModule")]
pub fn qrace_control_qblox_get_module<'env>(env: &'env Env, cluster: Option<&NativeHandle>, index: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_module(cluster, index, true))
}

fn call_qrace_control_qblox_get_module(cluster: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceControlModule> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let index_native = to_usize("index", index)?;
    let mut module_native: QraceControlModuleNative = QraceControlModuleNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_module(cluster_native, index_native, &mut module_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let module_read = unsafe { QraceControlModule::from_native(&module_native)? };
    Ok(module_read)
}

#[napi(js_name = "qraceControlQbloxGetModuleCount")]
pub fn qrace_control_qblox_get_module_count<'env>(env: &'env Env, cluster: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_module_count(cluster, true))
}

fn call_qrace_control_qblox_get_module_count(cluster: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_module_count(cluster_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceControlQbloxGetModuleParameter")]
pub fn qrace_control_qblox_get_module_parameter<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, parameter: f64, index: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_module_parameter(cluster, slot, parameter, index, true))
}

fn call_qrace_control_qblox_get_module_parameter(cluster: Option<Arc<Handle>>, slot: f64, parameter: f64, index: f64, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let parameter_native = check_enum("QraceControlModuleParameter", &QRACE_CONTROL_MODULE_PARAMETER_VALUES, parameter)?;
    let index_native = to_u32("index", index)?;
    let mut value_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_module_parameter(cluster_native, slot_native, parameter_native, index_native, &mut value_native) };
    check(status)?;
    let value_read = value_native;
    Ok(value_read)
}

#[napi(js_name = "qraceControlQbloxGetResults")]
pub fn qrace_control_qblox_get_results<'env>(env: &'env Env, cluster: Option<&NativeHandle>, instructions: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let instructions = share(instructions);
    let handles = vec![cluster.clone(), instructions.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_results(cluster, instructions, true))
}

fn call_qrace_control_qblox_get_results(cluster: Option<Arc<Handle>>, instructions: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster"), (&instructions, "QraceControlClusterInstructions")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let instructions_native = holds.get_pointer(&instructions);
    let mut results_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_results(cluster_native, instructions_native, &mut results_native) };
    check(status)?;
    let results_read = make_handle(results_native, library::qrace_control_results_free, "QraceControlResults", false, None);
    Ok(results_read)
}

#[napi(js_name = "qraceControlQbloxGetRunControl")]
pub fn qrace_control_qblox_get_run_control<'env>(env: &'env Env, cluster: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_run_control(cluster, true))
}

fn call_qrace_control_qblox_get_run_control(cluster: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let mut control_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_run_control(cluster_native, &mut control_native) };
    check(status)?;
    let control_read = make_handle(control_native, library::qrace_control_run_control_free, "QraceControlRunControl", false, None);
    Ok(control_read)
}

#[napi(js_name = "qraceControlQbloxGetScopeConfig")]
pub fn qrace_control_qblox_get_scope_config<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_scope_config(cluster, slot, true))
}

fn call_qrace_control_qblox_get_scope_config(cluster: Option<Arc<Handle>>, slot: f64, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_scope_config(cluster_native, slot_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlQbloxGetSequencerConfig")]
pub fn qrace_control_qblox_get_sequencer_config<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_sequencer_config(cluster, slot, sequencer, true))
}

fn call_qrace_control_qblox_get_sequencer_config(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_sequencer_config(cluster_native, slot_native, sequencer_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlQbloxGetSequencerStatus")]
pub fn qrace_control_qblox_get_sequencer_status<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_get_sequencer_status(cluster, slot, sequencer, true))
}

fn call_qrace_control_qblox_get_sequencer_status(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let mut report_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_get_sequencer_status(cluster_native, slot_native, sequencer_native, &mut report_native) };
    check(status)?;
    let report_read = make_handle(report_native, library::qrace_control_sequencer_report_free, "QraceControlSequencerReport", false, None);
    Ok(report_read)
}

#[napi(js_name = "qraceControlQbloxJoinBits")]
pub fn qrace_control_qblox_join_bits<'env>(env: &'env Env, results: Vec<QraceControlAcquisitionResult>, register: Option<String>) -> Result<Object<'env>> {
    let handles = vec![];
    LongCall::start(env, handles, move || call_qrace_control_qblox_join_bits(results, register))
}

fn call_qrace_control_qblox_join_bits(results: Vec<QraceControlAcquisitionResult>, register: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let mut results_native = Vec::new();
    for item in &results {
        results_native.push(item.to_native(arena)?);
    }
    let results_native = arena.array(results_native);
    let count_native = get_length("count", &[results.len()])?;
    let register_native = arena.text(&register)?;
    let mut numbers_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_join_bits(results_native, count_native, register_native, &mut numbers_native) };
    check(status)?;
    let numbers_read = make_handle(numbers_native, library::qrace_control_numbers_free, "QraceControlNumbers", false, None);
    Ok(numbers_read)
}

#[napi(js_name = "qraceControlQbloxPrepare")]
pub fn qrace_control_qblox_prepare<'env>(env: &'env Env, cluster: Option<&NativeHandle>, instructions: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let instructions = share(instructions);
    let handles = vec![cluster.clone(), instructions.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_prepare(cluster, instructions, true))
}

fn call_qrace_control_qblox_prepare(cluster: Option<Arc<Handle>>, instructions: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster"), (&instructions, "QraceControlClusterInstructions")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let instructions_native = holds.get_pointer(&instructions);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_prepare(cluster_native, instructions_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxSetAcquisitionChannelMap")]
pub fn qrace_control_qblox_set_acquisition_channel_map<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64, map: QraceControlChannelMap) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_set_acquisition_channel_map(cluster, slot, sequencer, map, true))
}

fn call_qrace_control_qblox_set_acquisition_channel_map(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, map: QraceControlChannelMap, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let map_native = map.to_native(arena)?;
    let map_native = arena.value(map_native);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_set_acquisition_channel_map(cluster_native, slot_native, sequencer_native, map_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxSetChannelMap")]
pub fn qrace_control_qblox_set_channel_map<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64, map: QraceControlChannelMap) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_set_channel_map(cluster, slot, sequencer, map, true))
}

fn call_qrace_control_qblox_set_channel_map(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, map: QraceControlChannelMap, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let map_native = map.to_native(arena)?;
    let map_native = arena.value(map_native);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_set_channel_map(cluster_native, slot_native, sequencer_native, map_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxSetModuleParameter")]
pub fn qrace_control_qblox_set_module_parameter<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, parameter: f64, index: f64, value: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_set_module_parameter(cluster, slot, parameter, index, value, true))
}

fn call_qrace_control_qblox_set_module_parameter(cluster: Option<Arc<Handle>>, slot: f64, parameter: f64, index: f64, value: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let parameter_native = check_enum("QraceControlModuleParameter", &QRACE_CONTROL_MODULE_PARAMETER_VALUES, parameter)?;
    let index_native = to_u32("index", index)?;
    let value_native = value;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_set_module_parameter(cluster_native, slot_native, parameter_native, index_native, value_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxSetReferenceSource")]
pub fn qrace_control_qblox_set_reference_source<'env>(env: &'env Env, cluster: Option<&NativeHandle>, is_internal: bool) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_set_reference_source(cluster, is_internal, true))
}

fn call_qrace_control_qblox_set_reference_source(cluster: Option<Arc<Handle>>, is_internal: bool, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let is_internal_native = is_internal;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_set_reference_source(cluster_native, is_internal_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxStart")]
pub fn qrace_control_qblox_start<'env>(env: &'env Env, cluster: Option<&NativeHandle>, instructions: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let instructions = share(instructions);
    let handles = vec![cluster.clone(), instructions.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_start(cluster, instructions, true))
}

fn call_qrace_control_qblox_start(cluster: Option<Arc<Handle>>, instructions: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster"), (&instructions, "QraceControlClusterInstructions")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let instructions_native = holds.get_pointer(&instructions);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_start(cluster_native, instructions_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxStartAllSequencers")]
pub fn qrace_control_qblox_start_all_sequencers<'env>(env: &'env Env, cluster: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_start_all_sequencers(cluster, true))
}

fn call_qrace_control_qblox_start_all_sequencers(cluster: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_start_all_sequencers(cluster_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxStartSequencer")]
pub fn qrace_control_qblox_start_sequencer<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_start_sequencer(cluster, slot, sequencer, true))
}

fn call_qrace_control_qblox_start_sequencer(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_start_sequencer(cluster_native, slot_native, sequencer_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxStopAllSequencers")]
pub fn qrace_control_qblox_stop_all_sequencers<'env>(env: &'env Env, cluster: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_stop_all_sequencers(cluster, true))
}

fn call_qrace_control_qblox_stop_all_sequencers(cluster: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_stop_all_sequencers(cluster_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxStopSequencer")]
pub fn qrace_control_qblox_stop_sequencer<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_stop_sequencer(cluster, slot, sequencer, true))
}

fn call_qrace_control_qblox_stop_sequencer(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_stop_sequencer(cluster_native, slot_native, sequencer_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxStoreScopeAcquisition")]
pub fn qrace_control_qblox_store_scope_acquisition<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64, name: Option<String>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_store_scope_acquisition(cluster, slot, sequencer, name, true))
}

fn call_qrace_control_qblox_store_scope_acquisition(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, name: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let name_native = arena.text(&name)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_store_scope_acquisition(cluster_native, slot_native, sequencer_native, name_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxUpdateIoChannelConfig")]
pub fn qrace_control_qblox_update_io_channel_config<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, channel: f64, changes_json: Option<String>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_update_io_channel_config(cluster, slot, channel, changes_json, true))
}

fn call_qrace_control_qblox_update_io_channel_config(cluster: Option<Arc<Handle>>, slot: f64, channel: f64, changes_json: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let channel_native = to_u32("channel", channel)?;
    let changes_json_native = arena.text(&changes_json)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_update_io_channel_config(cluster_native, slot_native, channel_native, changes_json_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxUpdateScopeConfig")]
pub fn qrace_control_qblox_update_scope_config<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, changes_json: Option<String>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_update_scope_config(cluster, slot, changes_json, true))
}

fn call_qrace_control_qblox_update_scope_config(cluster: Option<Arc<Handle>>, slot: f64, changes_json: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let changes_json_native = arena.text(&changes_json)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_update_scope_config(cluster_native, slot_native, changes_json_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxUpdateSequencerConfig")]
pub fn qrace_control_qblox_update_sequencer_config<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64, changes_json: Option<String>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_update_sequencer_config(cluster, slot, sequencer, changes_json, true))
}

fn call_qrace_control_qblox_update_sequencer_config(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, changes_json: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let changes_json_native = arena.text(&changes_json)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_update_sequencer_config(cluster_native, slot_native, sequencer_native, changes_json_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxUploadSequence")]
pub fn qrace_control_qblox_upload_sequence<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64, sequence: Option<&NativeHandle>) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let sequence = share(sequence);
    let handles = vec![cluster.clone(), sequence.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_upload_sequence(cluster, slot, sequencer, sequence, true))
}

fn call_qrace_control_qblox_upload_sequence(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, sequence: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster"), (&sequence, "QraceControlSequence")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let sequence_native = holds.get_pointer(&sequence);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_upload_sequence(cluster_native, slot_native, sequencer_native, sequence_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxWaitDone")]
pub fn qrace_control_qblox_wait_done<'env>(env: &'env Env, cluster: Option<&NativeHandle>, instructions: Option<&NativeHandle>, timeout_ms: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let instructions = share(instructions);
    let handles = vec![cluster.clone(), instructions.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_wait_done(cluster, instructions, timeout_ms, true))
}

fn call_qrace_control_qblox_wait_done(cluster: Option<Arc<Handle>>, instructions: Option<Arc<Handle>>, timeout_ms: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster"), (&instructions, "QraceControlClusterInstructions")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let instructions_native = holds.get_pointer(&instructions);
    let timeout_ms_native = to_u32("timeout_ms", timeout_ms)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_wait_done(cluster_native, instructions_native, timeout_ms_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlQbloxWaitForSequencer")]
pub fn qrace_control_qblox_wait_for_sequencer<'env>(env: &'env Env, cluster: Option<&NativeHandle>, slot: f64, sequencer: f64, timeout_ms: f64) -> Result<Object<'env>> {
    let cluster = share(cluster);
    let handles = vec![cluster.clone()];
    LongCall::start(env, handles, move || call_qrace_control_qblox_wait_for_sequencer(cluster, slot, sequencer, timeout_ms, true))
}

fn call_qrace_control_qblox_wait_for_sequencer(cluster: Option<Arc<Handle>>, slot: f64, sequencer: f64, timeout_ms: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&cluster, "QraceControlQbloxCluster")], is_waiting)?;
    let cluster_native = holds.get_pointer(&cluster);
    let slot_native = to_u32("slot", slot)?;
    let sequencer_native = to_u32("sequencer", sequencer)?;
    let timeout_ms_native = to_u32("timeout_ms", timeout_ms)?;
    let mut report_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_qblox_wait_for_sequencer(cluster_native, slot_native, sequencer_native, timeout_ms_native, &mut report_native) };
    check(status)?;
    let report_read = make_handle(report_native, library::qrace_control_sequencer_report_free, "QraceControlSequencerReport", false, None);
    Ok(report_read)
}

#[napi(js_name = "qraceControlRampControlIsRamping")]
pub fn qrace_control_ramp_control_is_ramping(control: Option<&NativeHandle>) -> Result<bool> {
    let control = share(control);
    call_qrace_control_ramp_control_is_ramping(control, false)
}

fn call_qrace_control_ramp_control_is_ramping(control: Option<Arc<Handle>>, is_waiting: bool) -> Result<bool> {
    let holds = Holds::new(&[(&control, "QraceControlRampControl")], is_waiting)?;
    let control_native = holds.get_pointer(&control);
    let mut is_ramping_native: bool = false;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_ramp_control_is_ramping(control_native, &mut is_ramping_native) };
    check(status)?;
    let is_ramping_read = is_ramping_native;
    Ok(is_ramping_read)
}

#[napi(js_name = "qraceControlRampControlStop")]
pub fn qrace_control_ramp_control_stop(control: Option<&NativeHandle>) -> Result<()> {
    let control = share(control);
    call_qrace_control_ramp_control_stop(control, false)
}

fn call_qrace_control_ramp_control_stop(control: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&control, "QraceControlRampControl")], is_waiting)?;
    let control_native = holds.get_pointer(&control);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_ramp_control_stop(control_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlResultsGet")]
pub fn qrace_control_results_get(results: Option<&NativeHandle>, index: f64) -> Result<QraceControlAcquisitionResult> {
    let results = share(results);
    call_qrace_control_results_get(results, index, false)
}

fn call_qrace_control_results_get(results: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceControlAcquisitionResult> {
    let holds = Holds::new(&[(&results, "QraceControlResults")], is_waiting)?;
    let results_native = holds.get_pointer(&results);
    let index_native = to_usize("index", index)?;
    let mut result_native: QraceControlAcquisitionResultNative = QraceControlAcquisitionResultNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_results_get(results_native, index_native, &mut result_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let result_read = unsafe { QraceControlAcquisitionResult::from_native(&result_native)? };
    Ok(result_read)
}

#[napi(js_name = "qraceControlResultsGetCount")]
pub fn qrace_control_results_get_count(results: Option<&NativeHandle>) -> Result<f64> {
    let results = share(results);
    call_qrace_control_results_get_count(results, false)
}

fn call_qrace_control_results_get_count(results: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&results, "QraceControlResults")], is_waiting)?;
    let results_native = holds.get_pointer(&results);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_results_get_count(results_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceControlRunControlStop")]
pub fn qrace_control_run_control_stop(control: Option<&NativeHandle>) -> Result<()> {
    let control = share(control);
    call_qrace_control_run_control_stop(control, false)
}

fn call_qrace_control_run_control_stop(control: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&control, "QraceControlRunControl")], is_waiting)?;
    let control_native = holds.get_pointer(&control);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_run_control_stop(control_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlScheduleBuilderAdd")]
pub fn qrace_control_schedule_builder_add(builder: Option<&NativeHandle>, operation: Option<&NativeHandle>, placement: Option<QraceControlPlacement>, constraints: Vec<QraceControlTimingConstraint>) -> Result<()> {
    let builder = share(builder);
    let operation = share(operation);
    call_qrace_control_schedule_builder_add(builder, operation, placement, constraints, false)
}

fn call_qrace_control_schedule_builder_add(builder: Option<Arc<Handle>>, operation: Option<Arc<Handle>>, placement: Option<QraceControlPlacement>, constraints: Vec<QraceControlTimingConstraint>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&builder, "QraceControlScheduleBuilder"), (&operation, "QraceControlOperation")], is_waiting)?;
    let builder_native = holds.get_pointer(&builder);
    let operation_native = holds.get_pointer(&operation);
    let placement_native = match &placement {
        Some(given) => {
            let value = given.to_native(arena)?;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let mut constraints_native = Vec::new();
    for item in &constraints {
        constraints_native.push(item.to_native(arena)?);
    }
    let constraints_native = arena.array(constraints_native);
    let constraint_count_native = get_length("constraint_count", &[constraints.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_schedule_builder_add(builder_native, operation_native, placement_native, constraints_native, constraint_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlScheduleBuilderBuild")]
pub fn qrace_control_schedule_builder_build(builder: Option<&NativeHandle>) -> Result<NativeHandle> {
    let builder = share(builder);
    call_qrace_control_schedule_builder_build(builder, false)
}

fn call_qrace_control_schedule_builder_build(builder: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&builder, "QraceControlScheduleBuilder")], is_waiting)?;
    let builder_native = holds.get_pointer(&builder);
    let mut schedule_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_schedule_builder_build(builder_native, &mut schedule_native) };
    check(status)?;
    let schedule_read = make_handle(schedule_native, library::qrace_control_schedule_free, "QraceControlSchedule", false, None);
    Ok(schedule_read)
}

#[napi(js_name = "qraceControlScheduleBuilderNew")]
pub fn qrace_control_schedule_builder_new(name: Option<String>, repetitions: f64) -> Result<NativeHandle> {
    call_qrace_control_schedule_builder_new(name, repetitions)
}

fn call_qrace_control_schedule_builder_new(name: Option<String>, repetitions: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let name_native = arena.text(&name)?;
    let repetitions_native = to_u32("repetitions", repetitions)?;
    let mut builder_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_schedule_builder_new(name_native, repetitions_native, &mut builder_native) };
    check(status)?;
    let builder_read = make_handle(builder_native, library::qrace_control_schedule_builder_free, "QraceControlScheduleBuilder", false, None);
    Ok(builder_read)
}

#[napi(js_name = "qraceControlScheduleBuilderSetClock")]
pub fn qrace_control_schedule_builder_set_clock(builder: Option<&NativeHandle>, clock: Option<String>, frequency: f64) -> Result<()> {
    let builder = share(builder);
    call_qrace_control_schedule_builder_set_clock(builder, clock, frequency, false)
}

fn call_qrace_control_schedule_builder_set_clock(builder: Option<Arc<Handle>>, clock: Option<String>, frequency: f64, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&builder, "QraceControlScheduleBuilder")], is_waiting)?;
    let builder_native = holds.get_pointer(&builder);
    let clock_native = arena.text(&clock)?;
    let frequency_native = frequency;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_schedule_builder_set_clock(builder_native, clock_native, frequency_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlScheduleBuilderSetDuration")]
pub fn qrace_control_schedule_builder_set_duration(builder: Option<&NativeHandle>, duration: f64) -> Result<()> {
    let builder = share(builder);
    call_qrace_control_schedule_builder_set_duration(builder, duration, false)
}

fn call_qrace_control_schedule_builder_set_duration(builder: Option<Arc<Handle>>, duration: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&builder, "QraceControlScheduleBuilder")], is_waiting)?;
    let builder_native = holds.get_pointer(&builder);
    let duration_native = duration;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_schedule_builder_set_duration(builder_native, duration_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlScheduleRead")]
pub fn qrace_control_schedule_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_qrace_control_schedule_read(text, format)
}

fn call_qrace_control_schedule_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("QraceControlFormat", &QRACE_CONTROL_FORMAT_VALUES, format)?;
    let mut schedule_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_schedule_read(text_native, format_native, &mut schedule_native) };
    check(status)?;
    let schedule_read = make_handle(schedule_native, library::qrace_control_schedule_free, "QraceControlSchedule", false, None);
    Ok(schedule_read)
}

#[napi(js_name = "qraceControlScheduleToJson")]
pub fn qrace_control_schedule_to_json(schedule: Option<&NativeHandle>) -> Result<Option<String>> {
    let schedule = share(schedule);
    call_qrace_control_schedule_to_json(schedule, false)
}

fn call_qrace_control_schedule_to_json(schedule: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&schedule, "QraceControlSchedule")], is_waiting)?;
    let schedule_native = holds.get_pointer(&schedule);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_schedule_to_json(schedule_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceControlScheduleWithRepetitions")]
pub fn qrace_control_schedule_with_repetitions(schedule: Option<&NativeHandle>, repetitions: f64) -> Result<NativeHandle> {
    let schedule = share(schedule);
    call_qrace_control_schedule_with_repetitions(schedule, repetitions, false)
}

fn call_qrace_control_schedule_with_repetitions(schedule: Option<Arc<Handle>>, repetitions: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&schedule, "QraceControlSchedule")], is_waiting)?;
    let schedule_native = holds.get_pointer(&schedule);
    let repetitions_native = to_u32("repetitions", repetitions)?;
    let mut repeated_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_schedule_with_repetitions(schedule_native, repetitions_native, &mut repeated_native) };
    check(status)?;
    let repeated_read = make_handle(repeated_native, library::qrace_control_schedule_free, "QraceControlSchedule", false, None);
    Ok(repeated_read)
}

#[napi(js_name = "qraceControlSequenceNew")]
pub fn qrace_control_sequence_new(program: Option<String>, waveforms: Vec<QraceControlWaveform>, weights: Vec<QraceControlWaveform>, acquisitions: Vec<QraceControlAcquisitionSpec>) -> Result<NativeHandle> {
    call_qrace_control_sequence_new(program, waveforms, weights, acquisitions)
}

fn call_qrace_control_sequence_new(program: Option<String>, waveforms: Vec<QraceControlWaveform>, weights: Vec<QraceControlWaveform>, acquisitions: Vec<QraceControlAcquisitionSpec>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let program_native = arena.text(&program)?;
    let mut waveforms_native = Vec::new();
    for item in &waveforms {
        waveforms_native.push(item.to_native(arena)?);
    }
    let waveforms_native = arena.array(waveforms_native);
    let waveform_count_native = get_length("waveform_count", &[waveforms.len()])?;
    let mut weights_native = Vec::new();
    for item in &weights {
        weights_native.push(item.to_native(arena)?);
    }
    let weights_native = arena.array(weights_native);
    let weight_count_native = get_length("weight_count", &[weights.len()])?;
    let mut acquisitions_native = Vec::new();
    for item in &acquisitions {
        acquisitions_native.push(item.to_native(arena)?);
    }
    let acquisitions_native = arena.array(acquisitions_native);
    let acquisition_count_native = get_length("acquisition_count", &[acquisitions.len()])?;
    let mut sequence_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_sequence_new(program_native, waveforms_native, waveform_count_native, weights_native, weight_count_native, acquisitions_native, acquisition_count_native, &mut sequence_native) };
    check(status)?;
    let sequence_read = make_handle(sequence_native, library::qrace_control_sequence_free, "QraceControlSequence", false, None);
    Ok(sequence_read)
}

#[napi(js_name = "qraceControlSequenceRead")]
pub fn qrace_control_sequence_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_qrace_control_sequence_read(text, format)
}

fn call_qrace_control_sequence_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("QraceControlFormat", &QRACE_CONTROL_FORMAT_VALUES, format)?;
    let mut sequence_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_sequence_read(text_native, format_native, &mut sequence_native) };
    check(status)?;
    let sequence_read = make_handle(sequence_native, library::qrace_control_sequence_free, "QraceControlSequence", false, None);
    Ok(sequence_read)
}

#[napi(js_name = "qraceControlSequencerReportGet")]
pub fn qrace_control_sequencer_report_get(report: Option<&NativeHandle>) -> Result<QraceControlSequencerStatus> {
    let report = share(report);
    call_qrace_control_sequencer_report_get(report, false)
}

fn call_qrace_control_sequencer_report_get(report: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceControlSequencerStatus> {
    let holds = Holds::new(&[(&report, "QraceControlSequencerReport")], is_waiting)?;
    let report_native = holds.get_pointer(&report);
    let mut status_native: QraceControlSequencerStatusNative = QraceControlSequencerStatusNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_sequencer_report_get(report_native, &mut status_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let status_read = unsafe { QraceControlSequencerStatus::from_native(&status_native)? };
    Ok(status_read)
}

#[napi(js_name = "qraceControlSpiRackAddCouplers")]
pub fn qrace_control_spi_rack_add_couplers<'env>(env: &'env Env, rack: Option<&NativeHandle>, spi_config: Option<String>) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_add_couplers(rack, spi_config, true))
}

fn call_qrace_control_spi_rack_add_couplers(rack: Option<Arc<Handle>>, spi_config: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let spi_config_native = arena.text(&spi_config)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_add_couplers(rack_native, spi_config_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlSpiRackAddSpiModule")]
pub fn qrace_control_spi_rack_add_spi_module<'env>(env: &'env Env, rack: Option<&NativeHandle>, address: f64, module_type: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_add_spi_module(rack, address, module_type, true))
}

fn call_qrace_control_spi_rack_add_spi_module(rack: Option<Arc<Handle>>, address: f64, module_type: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let address_native = to_u8("address", address)?;
    let module_type_native = check_enum("QraceControlSpiModuleType", &QRACE_CONTROL_SPI_MODULE_TYPE_VALUES, module_type)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_add_spi_module(rack_native, address_native, module_type_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlSpiRackClearRamp")]
pub fn qrace_control_spi_rack_clear_ramp<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_clear_ramp(rack, module, dac, true))
}

fn call_qrace_control_spi_rack_clear_ramp(rack: Option<Arc<Handle>>, module: f64, dac: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_clear_ramp(rack_native, module_native, dac_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlSpiRackConnect")]
pub fn qrace_control_spi_rack_connect<'env>(env: &'env Env, port: Option<String>, timeout_ms: f64) -> Result<Object<'env>> {
    let handles = vec![];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_connect(port, timeout_ms))
}

fn call_qrace_control_spi_rack_connect(port: Option<String>, timeout_ms: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let port_native = arena.text(&port)?;
    let timeout_ms_native = to_u32("timeout_ms", timeout_ms)?;
    let mut rack_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_connect(port_native, timeout_ms_native, &mut rack_native) };
    check(status)?;
    let rack_read = make_handle(rack_native, library::qrace_control_spi_rack_close, "QraceControlSpiRack", false, None);
    Ok(rack_read)
}

#[napi(object, object_from_js = false)]
pub struct QraceControlSpiRackGetBatteryVoltagesResult {
    #[napi(js_name = "positive")]
    pub positive: f64,
    #[napi(js_name = "negative")]
    pub negative: f64,
}

#[napi(js_name = "qraceControlSpiRackGetBatteryVoltages")]
pub fn qrace_control_spi_rack_get_battery_voltages<'env>(env: &'env Env, rack: Option<&NativeHandle>) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_battery_voltages(rack, true))
}

fn call_qrace_control_spi_rack_get_battery_voltages(rack: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceControlSpiRackGetBatteryVoltagesResult> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let mut positive_native: f64 = 0.0;
    let mut negative_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_battery_voltages(rack_native, &mut positive_native, &mut negative_native) };
    check(status)?;
    let positive_read = positive_native;
    let negative_read = negative_native;
    Ok(QraceControlSpiRackGetBatteryVoltagesResult {
        positive: positive_read,
        negative: negative_read,
    })
}

#[napi(js_name = "qraceControlSpiRackGetCouplerCurrent")]
pub fn qrace_control_spi_rack_get_coupler_current<'env>(env: &'env Env, rack: Option<&NativeHandle>, coupler: Option<String>) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_coupler_current(rack, coupler, true))
}

fn call_qrace_control_spi_rack_get_coupler_current(rack: Option<Arc<Handle>>, coupler: Option<String>, is_waiting: bool) -> Result<f64> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let coupler_native = arena.text(&coupler)?;
    let mut current_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_coupler_current(rack_native, coupler_native, &mut current_native) };
    check(status)?;
    let current_read = current_native;
    Ok(current_read)
}

#[napi(js_name = "qraceControlSpiRackGetCurrent")]
pub fn qrace_control_spi_rack_get_current<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_current(rack, module, dac, true))
}

fn call_qrace_control_spi_rack_get_current(rack: Option<Arc<Handle>>, module: f64, dac: f64, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    let mut current_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_current(rack_native, module_native, dac_native, &mut current_native) };
    check(status)?;
    let current_read = current_native;
    Ok(current_read)
}

#[napi(js_name = "qraceControlSpiRackGetFirmwareVersion")]
pub fn qrace_control_spi_rack_get_firmware_version<'env>(env: &'env Env, rack: Option<&NativeHandle>) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_firmware_version(rack, true))
}

fn call_qrace_control_spi_rack_get_firmware_version(rack: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let mut text_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_firmware_version(rack_native, &mut text_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let text_read = unsafe { take_text(text_native) };
    Ok(text_read)
}

#[napi(js_name = "qraceControlSpiRackGetModules")]
pub fn qrace_control_spi_rack_get_modules<'env>(env: &'env Env, rack: Option<&NativeHandle>) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_modules(rack, true))
}

fn call_qrace_control_spi_rack_get_modules(rack: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceControlSpiModules> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let mut modules_native: QraceControlSpiModulesNative = QraceControlSpiModulesNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_modules(rack_native, &mut modules_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let modules_read = unsafe { QraceControlSpiModules::from_native(&modules_native)? };
    Ok(modules_read)
}

#[napi(object, object_from_js = false)]
pub struct QraceControlSpiRackGetRampResult {
    #[napi(js_name = "rate")]
    pub rate: f64,
    #[napi(js_name = "maxStep")]
    pub max_step: f64,
}

#[napi(js_name = "qraceControlSpiRackGetRamp")]
pub fn qrace_control_spi_rack_get_ramp<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_ramp(rack, module, dac, true))
}

fn call_qrace_control_spi_rack_get_ramp(rack: Option<Arc<Handle>>, module: f64, dac: f64, is_waiting: bool) -> Result<QraceControlSpiRackGetRampResult> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    let mut rate_native: f64 = 0.0;
    let mut max_step_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_ramp(rack_native, module_native, dac_native, &mut rate_native, &mut max_step_native) };
    check(status)?;
    let rate_read = rate_native;
    let max_step_read = max_step_native;
    Ok(QraceControlSpiRackGetRampResult {
        rate: rate_read,
        max_step: max_step_read,
    })
}

#[napi(js_name = "qraceControlSpiRackGetRampControl")]
pub fn qrace_control_spi_rack_get_ramp_control<'env>(env: &'env Env, rack: Option<&NativeHandle>) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_ramp_control(rack, true))
}

fn call_qrace_control_spi_rack_get_ramp_control(rack: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let mut control_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_ramp_control(rack_native, &mut control_native) };
    check(status)?;
    let control_read = make_handle(control_native, library::qrace_control_ramp_control_free, "QraceControlRampControl", false, None);
    Ok(control_read)
}

#[napi(js_name = "qraceControlSpiRackGetSpan")]
pub fn qrace_control_spi_rack_get_span<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_span(rack, module, dac, true))
}

fn call_qrace_control_spi_rack_get_span(rack: Option<Arc<Handle>>, module: f64, dac: f64, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    let mut span_native: i32 = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_span(rack_native, module_native, dac_native, &mut span_native) };
    check(status)?;
    let span_read = f64::from(span_native);
    Ok(span_read)
}

#[napi(js_name = "qraceControlSpiRackGetStepsize")]
pub fn qrace_control_spi_rack_get_stepsize<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_stepsize(rack, module, dac, true))
}

fn call_qrace_control_spi_rack_get_stepsize(rack: Option<Arc<Handle>>, module: f64, dac: f64, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    let mut stepsize_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_stepsize(rack_native, module_native, dac_native, &mut stepsize_native) };
    check(status)?;
    let stepsize_read = stepsize_native;
    Ok(stepsize_read)
}

#[napi(js_name = "qraceControlSpiRackGetTemperature")]
pub fn qrace_control_spi_rack_get_temperature<'env>(env: &'env Env, rack: Option<&NativeHandle>) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_temperature(rack, true))
}

fn call_qrace_control_spi_rack_get_temperature(rack: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let mut temperature_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_temperature(rack_native, &mut temperature_native) };
    check(status)?;
    let temperature_read = temperature_native;
    Ok(temperature_read)
}

#[napi(js_name = "qraceControlSpiRackGetVoltage")]
pub fn qrace_control_spi_rack_get_voltage<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_get_voltage(rack, module, dac, true))
}

fn call_qrace_control_spi_rack_get_voltage(rack: Option<Arc<Handle>>, module: f64, dac: f64, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    let mut voltage_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_get_voltage(rack_native, module_native, dac_native, &mut voltage_native) };
    check(status)?;
    let voltage_read = voltage_native;
    Ok(voltage_read)
}

#[napi(js_name = "qraceControlSpiRackSetCouplerCurrent")]
pub fn qrace_control_spi_rack_set_coupler_current<'env>(env: &'env Env, rack: Option<&NativeHandle>, coupler: Option<String>, current: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_set_coupler_current(rack, coupler, current, true))
}

fn call_qrace_control_spi_rack_set_coupler_current(rack: Option<Arc<Handle>>, coupler: Option<String>, current: f64, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let coupler_native = arena.text(&coupler)?;
    let current_native = current;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_set_coupler_current(rack_native, coupler_native, current_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlSpiRackSetCurrent")]
pub fn qrace_control_spi_rack_set_current<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64, current: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_set_current(rack, module, dac, current, true))
}

fn call_qrace_control_spi_rack_set_current(rack: Option<Arc<Handle>>, module: f64, dac: f64, current: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    let current_native = current;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_set_current(rack_native, module_native, dac_native, current_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlSpiRackSetDacsZero")]
pub fn qrace_control_spi_rack_set_dacs_zero<'env>(env: &'env Env, rack: Option<&NativeHandle>) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_set_dacs_zero(rack, true))
}

fn call_qrace_control_spi_rack_set_dacs_zero(rack: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_set_dacs_zero(rack_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlSpiRackSetRamp")]
pub fn qrace_control_spi_rack_set_ramp<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64, rate: f64, max_step: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_set_ramp(rack, module, dac, rate, max_step, true))
}

fn call_qrace_control_spi_rack_set_ramp(rack: Option<Arc<Handle>>, module: f64, dac: f64, rate: f64, max_step: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    let rate_native = rate;
    let max_step_native = max_step;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_set_ramp(rack_native, module_native, dac_native, rate_native, max_step_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlSpiRackSetSpan")]
pub fn qrace_control_spi_rack_set_span<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64, span: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_set_span(rack, module, dac, span, true))
}

fn call_qrace_control_spi_rack_set_span(rack: Option<Arc<Handle>>, module: f64, dac: f64, span: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    let span_native = check_enum("QraceControlSpan", &QRACE_CONTROL_SPAN_VALUES, span)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_set_span(rack_native, module_native, dac_native, span_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlSpiRackSetVoltage")]
pub fn qrace_control_spi_rack_set_voltage<'env>(env: &'env Env, rack: Option<&NativeHandle>, module: f64, dac: f64, voltage: f64) -> Result<Object<'env>> {
    let rack = share(rack);
    let handles = vec![rack.clone()];
    LongCall::start(env, handles, move || call_qrace_control_spi_rack_set_voltage(rack, module, dac, voltage, true))
}

fn call_qrace_control_spi_rack_set_voltage(rack: Option<Arc<Handle>>, module: f64, dac: f64, voltage: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&rack, "QraceControlSpiRack")], is_waiting)?;
    let rack_native = holds.get_pointer(&rack);
    let module_native = to_u8("module", module)?;
    let dac_native = to_u8("dac", dac)?;
    let voltage_native = voltage;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_spi_rack_set_voltage(rack_native, module_native, dac_native, voltage_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceControlTimedScheduleRead")]
pub fn qrace_control_timed_schedule_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_qrace_control_timed_schedule_read(text, format)
}

fn call_qrace_control_timed_schedule_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("QraceControlFormat", &QRACE_CONTROL_FORMAT_VALUES, format)?;
    let mut schedule_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_timed_schedule_read(text_native, format_native, &mut schedule_native) };
    check(status)?;
    let schedule_read = make_handle(schedule_native, library::qrace_control_timed_schedule_free, "QraceControlTimedSchedule", false, None);
    Ok(schedule_read)
}

#[napi(js_name = "qraceControlTimedScheduleToJson")]
pub fn qrace_control_timed_schedule_to_json(schedule: Option<&NativeHandle>) -> Result<Option<String>> {
    let schedule = share(schedule);
    call_qrace_control_timed_schedule_to_json(schedule, false)
}

fn call_qrace_control_timed_schedule_to_json(schedule: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&schedule, "QraceControlTimedSchedule")], is_waiting)?;
    let schedule_native = holds.get_pointer(&schedule);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_control_timed_schedule_to_json(schedule_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}
