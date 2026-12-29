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
// Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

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
use qrace_twin_ffi as _;

/// What the message of a failure of the library starts with. The rest is JSON: its kind,
/// message, line, column and detail, which `index.js` makes the error of.
const ERROR_MARK: &str = "qrace_twin-error:";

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
        pub fn qrace_twin_chip_free(chip: *mut c_void);
        pub fn qrace_twin_chip_get_values(chip: *mut c_void, values: *mut QraceTwinChipValuesNative) -> i32;
        pub fn qrace_twin_chip_new(values: *const QraceTwinChipValuesNative, chip: *mut *mut c_void) -> i32;
        pub fn qrace_twin_chip_read(text: *const c_char, format: i32, chip: *mut *mut c_void) -> i32;
        pub fn qrace_twin_chip_to_json(chip: *mut c_void, json: *mut *mut c_char) -> i32;
        pub fn qrace_twin_free_string(text: *mut c_char);
        pub fn qrace_twin_get_addresses(twin: *mut c_void, addresses: *mut QraceTwinAddressesNative) -> i32;
        pub fn qrace_twin_get_version(version: *mut *mut c_char) -> i32;
        pub fn qrace_twin_last_error_message() -> *const c_char;
        pub fn qrace_twin_start(chip: *mut c_void, wiring: *mut c_void, options: *const QraceTwinOptionsNative, twin: *mut *mut c_void) -> i32;
        pub fn qrace_twin_stop(twin: *mut c_void);
        pub fn qrace_twin_wiring_free(wiring: *mut c_void);
        pub fn qrace_twin_wiring_get_values(wiring: *mut c_void, values: *mut QraceTwinWiringValuesNative) -> i32;
        pub fn qrace_twin_wiring_new(values: *const QraceTwinWiringValuesNative, wiring: *mut *mut c_void) -> i32;
        pub fn qrace_twin_wiring_read(text: *const c_char, format: i32, wiring: *mut *mut c_void) -> i32;
        pub fn qrace_twin_wiring_to_json(wiring: *mut c_void, json: *mut *mut c_char) -> i32;
    }
}

const QRACE_CONTROL_FORMAT_VALUES: [i32; 3] = [0, 1, 2];

const QRACE_TWIN_MODULE_TYPE_VALUES: [i32; 5] = [0, 1, 2, 3, 4];

const QRACE_TWIN_PHASE_DIRECTION_VALUES: [i32; 2] = [0, 1];

const QRACE_TWIN_STATUS_VALUES: [i32; 4] = [0, 1, 2, 3];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinAddressesNative {
    cluster: *const c_char,
    racks: *const QraceTwinRackNative,
    rack_count: usize,
    other_clusters: *const QraceTwinClusterAddressNative,
    other_cluster_count: usize,
}

impl QraceTwinAddressesNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinAddresses {
    #[napi(js_name = "cluster")]
    pub cluster: Option<String>,
    #[napi(js_name = "racks")]
    pub racks: Vec<QraceTwinRack>,
    #[napi(js_name = "otherClusters")]
    pub other_clusters: Vec<QraceTwinClusterAddress>,
}

impl QraceTwinAddresses {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinAddressesNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let cluster_read = unsafe { read_text(native.cluster) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let racks_read_native = unsafe { read_array(native.racks, native.rack_count) };
        let mut racks_read = Vec::new();
        for item in &racks_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinRack::from_native(item)? };
            racks_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let other_clusters_read_native = unsafe { read_array(native.other_clusters, native.other_cluster_count) };
        let mut other_clusters_read = Vec::new();
        for item in &other_clusters_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinClusterAddress::from_native(item)? };
            other_clusters_read.push(read);
        }
        Ok(Self {
            cluster: cluster_read,
            racks: racks_read,
            other_clusters: other_clusters_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinBiasLineNative {
    coupler: *const c_char,
    component: *const c_char,
    module: u8,
    dac: u8,
    resistance: *const f64,
}

impl QraceTwinBiasLineNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinBiasLine {
    #[napi(js_name = "coupler")]
    pub coupler: Option<String>,
    #[napi(js_name = "component")]
    pub component: Option<String>,
    #[napi(js_name = "module")]
    pub module: f64,
    #[napi(js_name = "dac")]
    pub dac: f64,
    #[napi(js_name = "resistance")]
    pub resistance: Option<f64>,
}

impl QraceTwinBiasLine {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinBiasLineNative> {
        let coupler_native = arena.text(&self.coupler)?;
        let component_native = arena.text(&self.component)?;
        let module_native = to_u8("module", self.module)?;
        let dac_native = to_u8("dac", self.dac)?;
        let resistance_native = match &self.resistance {
            Some(given) => {
                let value = *given;
                arena.value(value)
            }
            None => ptr::null(),
        };
        Ok(QraceTwinBiasLineNative {
            coupler: coupler_native,
            component: component_native,
            module: module_native,
            dac: dac_native,
            resistance: resistance_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinBiasLineNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let coupler_read = unsafe { read_text(native.coupler) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let component_read = unsafe { read_text(native.component) };
        let module_read = f64::from(native.module);
        let dac_read = f64::from(native.dac);
        let mut resistance_read = None;
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        if let Some(given) = unsafe { native.resistance.as_ref() } {
            let read = *given;
            resistance_read = Some(read);
        }
        Ok(Self {
            coupler: coupler_read,
            component: component_read,
            module: module_read,
            dac: dac_read,
            resistance: resistance_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinChipValuesNative {
    transmons: *const QraceTwinTransmonNative,
    transmon_count: usize,
    resonators: *const QraceTwinResonatorNative,
    resonator_count: usize,
    couplers: *const QraceTwinCouplerNative,
    coupler_count: usize,
    static_zz: *const bool,
    noise_seed: *const u64,
    flux_phase_bins: *const u32,
}

impl QraceTwinChipValuesNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinChipValues {
    #[napi(js_name = "transmons")]
    pub transmons: Vec<QraceTwinTransmon>,
    #[napi(js_name = "resonators")]
    pub resonators: Vec<QraceTwinResonator>,
    #[napi(js_name = "couplers")]
    pub couplers: Vec<QraceTwinCoupler>,
    #[napi(js_name = "staticZz")]
    pub static_zz: Option<bool>,
    #[napi(js_name = "noiseSeed")]
    pub noise_seed: Option<BigInt>,
    #[napi(js_name = "fluxPhaseBins")]
    pub flux_phase_bins: Option<f64>,
}

impl QraceTwinChipValues {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinChipValuesNative> {
        let mut transmons_native = Vec::new();
        for item in &self.transmons {
            transmons_native.push(item.to_native(arena)?);
        }
        let transmons_native = arena.array(transmons_native);
        let transmon_count_native = get_length("transmon_count", &[self.transmons.len()])?;
        let mut resonators_native = Vec::new();
        for item in &self.resonators {
            resonators_native.push(item.to_native(arena)?);
        }
        let resonators_native = arena.array(resonators_native);
        let resonator_count_native = get_length("resonator_count", &[self.resonators.len()])?;
        let mut couplers_native = Vec::new();
        for item in &self.couplers {
            couplers_native.push(item.to_native(arena)?);
        }
        let couplers_native = arena.array(couplers_native);
        let coupler_count_native = get_length("coupler_count", &[self.couplers.len()])?;
        let static_zz_native = match &self.static_zz {
            Some(given) => {
                let value = *given;
                arena.value(value)
            }
            None => ptr::null(),
        };
        let noise_seed_native = match &self.noise_seed {
            Some(given) => {
                let value = to_u64("noise_seed", given)?;
                arena.value(value)
            }
            None => ptr::null(),
        };
        let flux_phase_bins_native = match &self.flux_phase_bins {
            Some(given) => {
                let value = to_u32("flux_phase_bins", *given)?;
                arena.value(value)
            }
            None => ptr::null(),
        };
        Ok(QraceTwinChipValuesNative {
            transmons: transmons_native,
            transmon_count: transmon_count_native,
            resonators: resonators_native,
            resonator_count: resonator_count_native,
            couplers: couplers_native,
            coupler_count: coupler_count_native,
            static_zz: static_zz_native,
            noise_seed: noise_seed_native,
            flux_phase_bins: flux_phase_bins_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinChipValuesNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let transmons_read_native = unsafe { read_array(native.transmons, native.transmon_count) };
        let mut transmons_read = Vec::new();
        for item in &transmons_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinTransmon::from_native(item)? };
            transmons_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let resonators_read_native = unsafe { read_array(native.resonators, native.resonator_count) };
        let mut resonators_read = Vec::new();
        for item in &resonators_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinResonator::from_native(item)? };
            resonators_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let couplers_read_native = unsafe { read_array(native.couplers, native.coupler_count) };
        let mut couplers_read = Vec::new();
        for item in &couplers_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinCoupler::from_native(item)? };
            couplers_read.push(read);
        }
        let mut static_zz_read = None;
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        if let Some(given) = unsafe { native.static_zz.as_ref() } {
            let read = *given;
            static_zz_read = Some(read);
        }
        let mut noise_seed_read = None;
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        if let Some(given) = unsafe { native.noise_seed.as_ref() } {
            let read = BigInt::from(*given);
            noise_seed_read = Some(read);
        }
        let mut flux_phase_bins_read = None;
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        if let Some(given) = unsafe { native.flux_phase_bins.as_ref() } {
            let read = f64::from(*given);
            flux_phase_bins_read = Some(read);
        }
        Ok(Self {
            transmons: transmons_read,
            resonators: resonators_read,
            couplers: couplers_read,
            static_zz: static_zz_read,
            noise_seed: noise_seed_read,
            flux_phase_bins: flux_phase_bins_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinClusterNative {
    name: *const c_char,
    port: u16,
    modules: *const QraceTwinModuleNative,
    module_count: usize,
}

impl QraceTwinClusterNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinCluster {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "port")]
    pub port: f64,
    #[napi(js_name = "modules")]
    pub modules: Vec<QraceTwinModule>,
}

impl QraceTwinCluster {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinClusterNative> {
        let name_native = arena.text(&self.name)?;
        let port_native = to_u16("port", self.port)?;
        let mut modules_native = Vec::new();
        for item in &self.modules {
            modules_native.push(item.to_native(arena)?);
        }
        let modules_native = arena.array(modules_native);
        let module_count_native = get_length("module_count", &[self.modules.len()])?;
        Ok(QraceTwinClusterNative {
            name: name_native,
            port: port_native,
            modules: modules_native,
            module_count: module_count_native,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinClusterAddressNative {
    name: *const c_char,
    address: *const c_char,
}

impl QraceTwinClusterAddressNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinClusterAddress {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "address")]
    pub address: Option<String>,
}

impl QraceTwinClusterAddress {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinClusterAddressNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let address_read = unsafe { read_text(native.address) };
        Ok(Self {
            name: name_read,
            address: address_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinConnectorNative {
    component: *const c_char,
    slot: u32,
    index: u32,
    gain: f64,
}

impl QraceTwinConnectorNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinConnector {
    #[napi(js_name = "component")]
    pub component: Option<String>,
    #[napi(js_name = "slot")]
    pub slot: f64,
    #[napi(js_name = "index")]
    pub index: f64,
    #[napi(js_name = "gain")]
    pub gain: f64,
}

impl QraceTwinConnector {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinConnectorNative> {
        let component_native = arena.text(&self.component)?;
        let slot_native = to_u32("slot", self.slot)?;
        let index_native = to_u32("index", self.index)?;
        let gain_native = self.gain;
        Ok(QraceTwinConnectorNative {
            component: component_native,
            slot: slot_native,
            index: index_native,
            gain: gain_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinConnectorNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let component_read = unsafe { read_text(native.component) };
        let slot_read = f64::from(native.slot);
        let index_read = f64::from(native.index);
        let gain_read = native.gain;
        Ok(Self {
            component: component_read,
            slot: slot_read,
            index: index_read,
            gain: gain_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinCouplerNative {
    name: *const c_char,
    transmons: [*const c_char; 2],
    max_frequency: f64,
    asymmetry: f64,
    anharmonicity: f64,
    couplings: [f64; 2],
    direct_coupling: f64,
    t1: *const f64,
    t2: *const f64,
    flux_offset: f64,
    flux_per_current: f64,
    flux_per_amplitude: f64,
}

impl QraceTwinCouplerNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinCoupler {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "transmons")]
    pub transmons: Vec<Option<String>>,
    #[napi(js_name = "maxFrequency")]
    pub max_frequency: f64,
    #[napi(js_name = "asymmetry")]
    pub asymmetry: f64,
    #[napi(js_name = "anharmonicity")]
    pub anharmonicity: f64,
    #[napi(js_name = "couplings")]
    pub couplings: Vec<f64>,
    #[napi(js_name = "directCoupling")]
    pub direct_coupling: f64,
    #[napi(js_name = "t1")]
    pub t1: Option<f64>,
    #[napi(js_name = "t2")]
    pub t2: Option<f64>,
    #[napi(js_name = "fluxOffset")]
    pub flux_offset: f64,
    #[napi(js_name = "fluxPerCurrent")]
    pub flux_per_current: f64,
    #[napi(js_name = "fluxPerAmplitude")]
    pub flux_per_amplitude: f64,
}

impl QraceTwinCoupler {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinCouplerNative> {
        let name_native = arena.text(&self.name)?;
        check_size("transmons", self.transmons.len(), 2, true)?;
        let mut transmons_native = [ptr::null(); 2];
        for (index, item) in self.transmons.iter().enumerate() {
            transmons_native[index] = arena.text(item)?;
        }
        let max_frequency_native = self.max_frequency;
        let asymmetry_native = self.asymmetry;
        let anharmonicity_native = self.anharmonicity;
        check_size("couplings", self.couplings.len(), 2, true)?;
        let mut couplings_native = [0.0; 2];
        for (index, item) in self.couplings.iter().enumerate() {
            couplings_native[index] = *item;
        }
        let direct_coupling_native = self.direct_coupling;
        let t1_native = match &self.t1 {
            Some(given) => {
                let value = *given;
                arena.value(value)
            }
            None => ptr::null(),
        };
        let t2_native = match &self.t2 {
            Some(given) => {
                let value = *given;
                arena.value(value)
            }
            None => ptr::null(),
        };
        let flux_offset_native = self.flux_offset;
        let flux_per_current_native = self.flux_per_current;
        let flux_per_amplitude_native = self.flux_per_amplitude;
        Ok(QraceTwinCouplerNative {
            name: name_native,
            transmons: transmons_native,
            max_frequency: max_frequency_native,
            asymmetry: asymmetry_native,
            anharmonicity: anharmonicity_native,
            couplings: couplings_native,
            direct_coupling: direct_coupling_native,
            t1: t1_native,
            t2: t2_native,
            flux_offset: flux_offset_native,
            flux_per_current: flux_per_current_native,
            flux_per_amplitude: flux_per_amplitude_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinCouplerNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        let mut transmons_read = Vec::new();
        for item in &native.transmons[..2] {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { read_text(*item) };
            transmons_read.push(read);
        }
        let max_frequency_read = native.max_frequency;
        let asymmetry_read = native.asymmetry;
        let anharmonicity_read = native.anharmonicity;
        let mut couplings_read = Vec::new();
        for item in &native.couplings[..2] {
            let read = *item;
            couplings_read.push(read);
        }
        let direct_coupling_read = native.direct_coupling;
        let mut t1_read = None;
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        if let Some(given) = unsafe { native.t1.as_ref() } {
            let read = *given;
            t1_read = Some(read);
        }
        let mut t2_read = None;
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        if let Some(given) = unsafe { native.t2.as_ref() } {
            let read = *given;
            t2_read = Some(read);
        }
        let flux_offset_read = native.flux_offset;
        let flux_per_current_read = native.flux_per_current;
        let flux_per_amplitude_read = native.flux_per_amplitude;
        Ok(Self {
            name: name_read,
            transmons: transmons_read,
            max_frequency: max_frequency_read,
            asymmetry: asymmetry_read,
            anharmonicity: anharmonicity_read,
            couplings: couplings_read,
            direct_coupling: direct_coupling_read,
            t1: t1_read,
            t2: t2_read,
            flux_offset: flux_offset_read,
            flux_per_current: flux_per_current_read,
            flux_per_amplitude: flux_per_amplitude_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinCrosstalkNative {
    line: *const c_char,
    transmon: *const c_char,
    gain: f64,
    phase: f64,
}

impl QraceTwinCrosstalkNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinCrosstalk {
    #[napi(js_name = "line")]
    pub line: Option<String>,
    #[napi(js_name = "transmon")]
    pub transmon: Option<String>,
    #[napi(js_name = "gain")]
    pub gain: f64,
    #[napi(js_name = "phase")]
    pub phase: f64,
}

impl QraceTwinCrosstalk {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinCrosstalkNative> {
        let line_native = arena.text(&self.line)?;
        let transmon_native = arena.text(&self.transmon)?;
        let gain_native = self.gain;
        let phase_native = self.phase;
        Ok(QraceTwinCrosstalkNative {
            line: line_native,
            transmon: transmon_native,
            gain: gain_native,
            phase: phase_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinCrosstalkNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let line_read = unsafe { read_text(native.line) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let transmon_read = unsafe { read_text(native.transmon) };
        let gain_read = native.gain;
        let phase_read = native.phase;
        Ok(Self {
            line: line_read,
            transmon: transmon_read,
            gain: gain_read,
            phase: phase_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinDriveNative {
    transmon: *const c_char,
    connector: QraceTwinConnectorNative,
}

impl QraceTwinDriveNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinDrive {
    #[napi(js_name = "transmon")]
    pub transmon: Option<String>,
    #[napi(js_name = "connector")]
    pub connector: QraceTwinConnector,
}

impl QraceTwinDrive {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinDriveNative> {
        let transmon_native = arena.text(&self.transmon)?;
        let connector_native = self.connector.to_native(arena)?;
        Ok(QraceTwinDriveNative {
            transmon: transmon_native,
            connector: connector_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinDriveNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let transmon_read = unsafe { read_text(native.transmon) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let connector_read = unsafe { QraceTwinConnector::from_native(&native.connector)? };
        Ok(Self {
            transmon: transmon_read,
            connector: connector_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinFeedlineNative {
    transmons: *const *const c_char,
    transmon_count: usize,
    source: QraceTwinConnectorNative,
    sink: QraceTwinConnectorNative,
    noise: f64,
    delay: i64,
}

impl QraceTwinFeedlineNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinFeedline {
    #[napi(js_name = "transmons")]
    pub transmons: Vec<Option<String>>,
    #[napi(js_name = "source")]
    pub source: QraceTwinConnector,
    #[napi(js_name = "sink")]
    pub sink: QraceTwinConnector,
    #[napi(js_name = "noise")]
    pub noise: f64,
    #[napi(js_name = "delay")]
    pub delay: BigInt,
}

impl QraceTwinFeedline {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinFeedlineNative> {
        let mut transmons_native = Vec::new();
        for item in &self.transmons {
            transmons_native.push(arena.text(item)?);
        }
        let transmons_native = arena.array(transmons_native);
        let transmon_count_native = get_length("transmon_count", &[self.transmons.len()])?;
        let source_native = self.source.to_native(arena)?;
        let sink_native = self.sink.to_native(arena)?;
        let noise_native = self.noise;
        let delay_native = to_i64("delay", &self.delay)?;
        Ok(QraceTwinFeedlineNative {
            transmons: transmons_native,
            transmon_count: transmon_count_native,
            source: source_native,
            sink: sink_native,
            noise: noise_native,
            delay: delay_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinFeedlineNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let transmons_read_native = unsafe { read_array(native.transmons, native.transmon_count) };
        let mut transmons_read = Vec::new();
        for item in &transmons_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { read_text(*item) };
            transmons_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let source_read = unsafe { QraceTwinConnector::from_native(&native.source)? };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let sink_read = unsafe { QraceTwinConnector::from_native(&native.sink)? };
        let noise_read = native.noise;
        let delay_read = BigInt::from(native.delay);
        Ok(Self {
            transmons: transmons_read,
            source: source_read,
            sink: sink_read,
            noise: noise_read,
            delay: delay_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinFluxLineNative {
    coupler: *const c_char,
    port: QraceTwinConnectorNative,
    mixer_frequency: *const f64,
}

impl QraceTwinFluxLineNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinFluxLine {
    #[napi(js_name = "coupler")]
    pub coupler: Option<String>,
    #[napi(js_name = "port")]
    pub port: QraceTwinConnector,
    #[napi(js_name = "mixerFrequency")]
    pub mixer_frequency: Option<f64>,
}

impl QraceTwinFluxLine {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinFluxLineNative> {
        let coupler_native = arena.text(&self.coupler)?;
        let port_native = self.port.to_native(arena)?;
        let mixer_frequency_native = match &self.mixer_frequency {
            Some(given) => {
                let value = *given;
                arena.value(value)
            }
            None => ptr::null(),
        };
        Ok(QraceTwinFluxLineNative {
            coupler: coupler_native,
            port: port_native,
            mixer_frequency: mixer_frequency_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinFluxLineNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let coupler_read = unsafe { read_text(native.coupler) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let port_read = unsafe { QraceTwinConnector::from_native(&native.port)? };
        let mut mixer_frequency_read = None;
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        if let Some(given) = unsafe { native.mixer_frequency.as_ref() } {
            let read = *given;
            mixer_frequency_read = Some(read);
        }
        Ok(Self {
            coupler: coupler_read,
            port: port_read,
            mixer_frequency: mixer_frequency_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinModuleNative {
    slot: u32,
    module_type: i32,
}

impl QraceTwinModuleNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinModule {
    #[napi(js_name = "slot")]
    pub slot: f64,
    #[napi(js_name = "moduleType")]
    pub module_type: f64,
}

impl QraceTwinModule {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, _arena: &mut Arena) -> Result<QraceTwinModuleNative> {
        let slot_native = to_u32("slot", self.slot)?;
        let module_type_native = check_enum("QraceTwinModuleType", &QRACE_TWIN_MODULE_TYPE_VALUES, self.module_type)?;
        Ok(QraceTwinModuleNative {
            slot: slot_native,
            module_type: module_type_native,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinOptionsNative {
    cluster: *const c_char,
    port: u16,
    seed: *const u64,
    modules: *const QraceTwinModuleNative,
    module_count: usize,
    idn: *const c_char,
    other_clusters: *const QraceTwinClusterNative,
    other_cluster_count: usize,
}

impl QraceTwinOptionsNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinOptions {
    #[napi(js_name = "cluster")]
    pub cluster: Option<String>,
    #[napi(js_name = "port")]
    pub port: f64,
    #[napi(js_name = "seed")]
    pub seed: Option<BigInt>,
    #[napi(js_name = "modules")]
    pub modules: Vec<QraceTwinModule>,
    #[napi(js_name = "idn")]
    pub idn: Option<String>,
    #[napi(js_name = "otherClusters")]
    pub other_clusters: Vec<QraceTwinCluster>,
}

impl QraceTwinOptions {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinOptionsNative> {
        let cluster_native = arena.text(&self.cluster)?;
        let port_native = to_u16("port", self.port)?;
        let seed_native = match &self.seed {
            Some(given) => {
                let value = to_u64("seed", given)?;
                arena.value(value)
            }
            None => ptr::null(),
        };
        let mut modules_native = Vec::new();
        for item in &self.modules {
            modules_native.push(item.to_native(arena)?);
        }
        let modules_native = arena.array(modules_native);
        let module_count_native = get_length("module_count", &[self.modules.len()])?;
        let idn_native = arena.text(&self.idn)?;
        let mut other_clusters_native = Vec::new();
        for item in &self.other_clusters {
            other_clusters_native.push(item.to_native(arena)?);
        }
        let other_clusters_native = arena.array(other_clusters_native);
        let other_cluster_count_native = get_length("other_cluster_count", &[self.other_clusters.len()])?;
        Ok(QraceTwinOptionsNative {
            cluster: cluster_native,
            port: port_native,
            seed: seed_native,
            modules: modules_native,
            module_count: module_count_native,
            idn: idn_native,
            other_clusters: other_clusters_native,
            other_cluster_count: other_cluster_count_native,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinRackNative {
    name: *const c_char,
    address: *const c_char,
}

impl QraceTwinRackNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinRack {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "address")]
    pub address: Option<String>,
}

impl QraceTwinRack {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinRackNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let address_read = unsafe { read_text(native.address) };
        Ok(Self {
            name: name_read,
            address: address_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinResonatorNative {
    name: *const c_char,
    frequency: f64,
    dispersive_shift: f64,
    bare_frequency: f64,
    critical_amplitude: f64,
    internal_quality: f64,
    coupling_quality: f64,
}

impl QraceTwinResonatorNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinResonator {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "frequency")]
    pub frequency: f64,
    #[napi(js_name = "dispersiveShift")]
    pub dispersive_shift: f64,
    #[napi(js_name = "bareFrequency")]
    pub bare_frequency: f64,
    #[napi(js_name = "criticalAmplitude")]
    pub critical_amplitude: f64,
    #[napi(js_name = "internalQuality")]
    pub internal_quality: f64,
    #[napi(js_name = "couplingQuality")]
    pub coupling_quality: f64,
}

impl QraceTwinResonator {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinResonatorNative> {
        let name_native = arena.text(&self.name)?;
        let frequency_native = self.frequency;
        let dispersive_shift_native = self.dispersive_shift;
        let bare_frequency_native = self.bare_frequency;
        let critical_amplitude_native = self.critical_amplitude;
        let internal_quality_native = self.internal_quality;
        let coupling_quality_native = self.coupling_quality;
        Ok(QraceTwinResonatorNative {
            name: name_native,
            frequency: frequency_native,
            dispersive_shift: dispersive_shift_native,
            bare_frequency: bare_frequency_native,
            critical_amplitude: critical_amplitude_native,
            internal_quality: internal_quality_native,
            coupling_quality: coupling_quality_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinResonatorNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        let frequency_read = native.frequency;
        let dispersive_shift_read = native.dispersive_shift;
        let bare_frequency_read = native.bare_frequency;
        let critical_amplitude_read = native.critical_amplitude;
        let internal_quality_read = native.internal_quality;
        let coupling_quality_read = native.coupling_quality;
        Ok(Self {
            name: name_read,
            frequency: frequency_read,
            dispersive_shift: dispersive_shift_read,
            bare_frequency: bare_frequency_read,
            critical_amplitude: critical_amplitude_read,
            internal_quality: internal_quality_read,
            coupling_quality: coupling_quality_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinTransmonNative {
    name: *const c_char,
    frequency: f64,
    anharmonicity: f64,
    rabi_frequency: f64,
    t1: f64,
    t2: f64,
    phase_direction: i32,
    residual_population: f64,
    frequency_drift: f64,
}

impl QraceTwinTransmonNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinTransmon {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "frequency")]
    pub frequency: f64,
    #[napi(js_name = "anharmonicity")]
    pub anharmonicity: f64,
    #[napi(js_name = "rabiFrequency")]
    pub rabi_frequency: f64,
    #[napi(js_name = "t1")]
    pub t1: f64,
    #[napi(js_name = "t2")]
    pub t2: f64,
    #[napi(js_name = "phaseDirection")]
    pub phase_direction: f64,
    #[napi(js_name = "residualPopulation")]
    pub residual_population: f64,
    #[napi(js_name = "frequencyDrift")]
    pub frequency_drift: f64,
}

impl QraceTwinTransmon {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinTransmonNative> {
        let name_native = arena.text(&self.name)?;
        let frequency_native = self.frequency;
        let anharmonicity_native = self.anharmonicity;
        let rabi_frequency_native = self.rabi_frequency;
        let t1_native = self.t1;
        let t2_native = self.t2;
        let phase_direction_native = check_enum("QraceTwinPhaseDirection", &QRACE_TWIN_PHASE_DIRECTION_VALUES, self.phase_direction)?;
        let residual_population_native = self.residual_population;
        let frequency_drift_native = self.frequency_drift;
        Ok(QraceTwinTransmonNative {
            name: name_native,
            frequency: frequency_native,
            anharmonicity: anharmonicity_native,
            rabi_frequency: rabi_frequency_native,
            t1: t1_native,
            t2: t2_native,
            phase_direction: phase_direction_native,
            residual_population: residual_population_native,
            frequency_drift: frequency_drift_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinTransmonNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        let frequency_read = native.frequency;
        let anharmonicity_read = native.anharmonicity;
        let rabi_frequency_read = native.rabi_frequency;
        let t1_read = native.t1;
        let t2_read = native.t2;
        let phase_direction_read = f64::from(native.phase_direction);
        let residual_population_read = native.residual_population;
        let frequency_drift_read = native.frequency_drift;
        Ok(Self {
            name: name_read,
            frequency: frequency_read,
            anharmonicity: anharmonicity_read,
            rabi_frequency: rabi_frequency_read,
            t1: t1_read,
            t2: t2_read,
            phase_direction: phase_direction_read,
            residual_population: residual_population_read,
            frequency_drift: frequency_drift_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceTwinWiringValuesNative {
    drives: *const QraceTwinDriveNative,
    drive_count: usize,
    feedlines: *const QraceTwinFeedlineNative,
    feedline_count: usize,
    fluxes: *const QraceTwinFluxLineNative,
    flux_count: usize,
    biases: *const QraceTwinBiasLineNative,
    bias_count: usize,
    crosstalk: *const QraceTwinCrosstalkNative,
    crosstalk_count: usize,
    synq: *const *const c_char,
    synq_count: usize,
}

impl QraceTwinWiringValuesNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceTwinWiringValues {
    #[napi(js_name = "drives")]
    pub drives: Vec<QraceTwinDrive>,
    #[napi(js_name = "feedlines")]
    pub feedlines: Vec<QraceTwinFeedline>,
    #[napi(js_name = "fluxes")]
    pub fluxes: Vec<QraceTwinFluxLine>,
    #[napi(js_name = "biases")]
    pub biases: Vec<QraceTwinBiasLine>,
    #[napi(js_name = "crosstalk")]
    pub crosstalk: Vec<QraceTwinCrosstalk>,
    #[napi(js_name = "synq")]
    pub synq: Vec<Option<String>>,
}

impl QraceTwinWiringValues {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, arena: &mut Arena) -> Result<QraceTwinWiringValuesNative> {
        let mut drives_native = Vec::new();
        for item in &self.drives {
            drives_native.push(item.to_native(arena)?);
        }
        let drives_native = arena.array(drives_native);
        let drive_count_native = get_length("drive_count", &[self.drives.len()])?;
        let mut feedlines_native = Vec::new();
        for item in &self.feedlines {
            feedlines_native.push(item.to_native(arena)?);
        }
        let feedlines_native = arena.array(feedlines_native);
        let feedline_count_native = get_length("feedline_count", &[self.feedlines.len()])?;
        let mut fluxes_native = Vec::new();
        for item in &self.fluxes {
            fluxes_native.push(item.to_native(arena)?);
        }
        let fluxes_native = arena.array(fluxes_native);
        let flux_count_native = get_length("flux_count", &[self.fluxes.len()])?;
        let mut biases_native = Vec::new();
        for item in &self.biases {
            biases_native.push(item.to_native(arena)?);
        }
        let biases_native = arena.array(biases_native);
        let bias_count_native = get_length("bias_count", &[self.biases.len()])?;
        let mut crosstalk_native = Vec::new();
        for item in &self.crosstalk {
            crosstalk_native.push(item.to_native(arena)?);
        }
        let crosstalk_native = arena.array(crosstalk_native);
        let crosstalk_count_native = get_length("crosstalk_count", &[self.crosstalk.len()])?;
        let mut synq_native = Vec::new();
        for item in &self.synq {
            synq_native.push(arena.text(item)?);
        }
        let synq_native = arena.array(synq_native);
        let synq_count_native = get_length("synq_count", &[self.synq.len()])?;
        Ok(QraceTwinWiringValuesNative {
            drives: drives_native,
            drive_count: drive_count_native,
            feedlines: feedlines_native,
            feedline_count: feedline_count_native,
            fluxes: fluxes_native,
            flux_count: flux_count_native,
            biases: biases_native,
            bias_count: bias_count_native,
            crosstalk: crosstalk_native,
            crosstalk_count: crosstalk_count_native,
            synq: synq_native,
            synq_count: synq_count_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceTwinWiringValuesNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let drives_read_native = unsafe { read_array(native.drives, native.drive_count) };
        let mut drives_read = Vec::new();
        for item in &drives_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinDrive::from_native(item)? };
            drives_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let feedlines_read_native = unsafe { read_array(native.feedlines, native.feedline_count) };
        let mut feedlines_read = Vec::new();
        for item in &feedlines_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinFeedline::from_native(item)? };
            feedlines_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let fluxes_read_native = unsafe { read_array(native.fluxes, native.flux_count) };
        let mut fluxes_read = Vec::new();
        for item in &fluxes_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinFluxLine::from_native(item)? };
            fluxes_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let biases_read_native = unsafe { read_array(native.biases, native.bias_count) };
        let mut biases_read = Vec::new();
        for item in &biases_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinBiasLine::from_native(item)? };
            biases_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let crosstalk_read_native = unsafe { read_array(native.crosstalk, native.crosstalk_count) };
        let mut crosstalk_read = Vec::new();
        for item in &crosstalk_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { QraceTwinCrosstalk::from_native(item)? };
            crosstalk_read.push(read);
        }
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let synq_read_native = unsafe { read_array(native.synq, native.synq_count) };
        let mut synq_read = Vec::new();
        for item in &synq_read_native {
            // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
            let read = unsafe { read_text(*item) };
            synq_read.push(read);
        }
        Ok(Self {
            drives: drives_read,
            feedlines: feedlines_read,
            fluxes: fluxes_read,
            biases: biases_read,
            crosstalk: crosstalk_read,
            synq: synq_read,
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
        let message = read_text(library::qrace_twin_last_error_message());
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
    unsafe { library::qrace_twin_free_string(pointer) };
    text
}

#[napi(js_name = "qraceTwinChipGetValues")]
pub fn qrace_twin_chip_get_values(chip: Option<&NativeHandle>) -> Result<QraceTwinChipValues> {
    let chip = share(chip);
    call_qrace_twin_chip_get_values(chip, false)
}

fn call_qrace_twin_chip_get_values(chip: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceTwinChipValues> {
    let holds = Holds::new(&[(&chip, "QraceTwinChip")], is_waiting)?;
    let chip_native = holds.get_pointer(&chip);
    let mut values_native: QraceTwinChipValuesNative = QraceTwinChipValuesNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_chip_get_values(chip_native, &mut values_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let values_read = unsafe { QraceTwinChipValues::from_native(&values_native)? };
    Ok(values_read)
}

#[napi(js_name = "qraceTwinChipNew")]
pub fn qrace_twin_chip_new(values: QraceTwinChipValues) -> Result<NativeHandle> {
    call_qrace_twin_chip_new(values)
}

fn call_qrace_twin_chip_new(values: QraceTwinChipValues) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let values_native = values.to_native(arena)?;
    let values_native = arena.value(values_native);
    let mut chip_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_chip_new(values_native, &mut chip_native) };
    check(status)?;
    let chip_read = make_handle(chip_native, library::qrace_twin_chip_free, "QraceTwinChip", true, None);
    Ok(chip_read)
}

#[napi(js_name = "qraceTwinChipRead")]
pub fn qrace_twin_chip_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_qrace_twin_chip_read(text, format)
}

fn call_qrace_twin_chip_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("QraceControlFormat", &QRACE_CONTROL_FORMAT_VALUES, format)?;
    let mut chip_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_chip_read(text_native, format_native, &mut chip_native) };
    check(status)?;
    let chip_read = make_handle(chip_native, library::qrace_twin_chip_free, "QraceTwinChip", true, None);
    Ok(chip_read)
}

#[napi(js_name = "qraceTwinChipToJson")]
pub fn qrace_twin_chip_to_json(chip: Option<&NativeHandle>) -> Result<Option<String>> {
    let chip = share(chip);
    call_qrace_twin_chip_to_json(chip, false)
}

fn call_qrace_twin_chip_to_json(chip: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&chip, "QraceTwinChip")], is_waiting)?;
    let chip_native = holds.get_pointer(&chip);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_chip_to_json(chip_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}

#[napi(js_name = "qraceTwinGetAddresses")]
pub fn qrace_twin_get_addresses(twin: Option<&NativeHandle>) -> Result<QraceTwinAddresses> {
    let twin = share(twin);
    call_qrace_twin_get_addresses(twin, false)
}

fn call_qrace_twin_get_addresses(twin: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceTwinAddresses> {
    let holds = Holds::new(&[(&twin, "QraceControlTwin")], is_waiting)?;
    let twin_native = holds.get_pointer(&twin);
    let mut addresses_native: QraceTwinAddressesNative = QraceTwinAddressesNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_get_addresses(twin_native, &mut addresses_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let addresses_read = unsafe { QraceTwinAddresses::from_native(&addresses_native)? };
    Ok(addresses_read)
}

#[napi(js_name = "qraceTwinGetVersion")]
pub fn qrace_twin_get_version() -> Result<Option<String>> {
    call_qrace_twin_get_version()
}

fn call_qrace_twin_get_version() -> Result<Option<String>> {
    let mut version_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_get_version(&mut version_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let version_read = unsafe { take_text(version_native) };
    Ok(version_read)
}

#[napi(js_name = "qraceTwinStart")]
pub fn qrace_twin_start<'env>(env: &'env Env, chip: Option<&NativeHandle>, wiring: Option<&NativeHandle>, options: Option<QraceTwinOptions>) -> Result<Object<'env>> {
    let chip = share(chip);
    let wiring = share(wiring);
    let handles = vec![chip.clone(), wiring.clone()];
    LongCall::start(env, handles, move || call_qrace_twin_start(chip, wiring, options, true))
}

fn call_qrace_twin_start(chip: Option<Arc<Handle>>, wiring: Option<Arc<Handle>>, options: Option<QraceTwinOptions>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&chip, "QraceTwinChip"), (&wiring, "QraceTwinWiring")], is_waiting)?;
    let chip_native = holds.get_pointer(&chip);
    let wiring_native = holds.get_pointer(&wiring);
    let options_native = match &options {
        Some(given) => {
            let value = given.to_native(arena)?;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let mut twin_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_start(chip_native, wiring_native, options_native, &mut twin_native) };
    check(status)?;
    let twin_read = make_handle(twin_native, library::qrace_twin_stop, "QraceControlTwin", false, None);
    Ok(twin_read)
}

#[napi(js_name = "qraceTwinWiringGetValues")]
pub fn qrace_twin_wiring_get_values(wiring: Option<&NativeHandle>) -> Result<QraceTwinWiringValues> {
    let wiring = share(wiring);
    call_qrace_twin_wiring_get_values(wiring, false)
}

fn call_qrace_twin_wiring_get_values(wiring: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceTwinWiringValues> {
    let holds = Holds::new(&[(&wiring, "QraceTwinWiring")], is_waiting)?;
    let wiring_native = holds.get_pointer(&wiring);
    let mut values_native: QraceTwinWiringValuesNative = QraceTwinWiringValuesNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_wiring_get_values(wiring_native, &mut values_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let values_read = unsafe { QraceTwinWiringValues::from_native(&values_native)? };
    Ok(values_read)
}

#[napi(js_name = "qraceTwinWiringNew")]
pub fn qrace_twin_wiring_new(values: QraceTwinWiringValues) -> Result<NativeHandle> {
    call_qrace_twin_wiring_new(values)
}

fn call_qrace_twin_wiring_new(values: QraceTwinWiringValues) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let values_native = values.to_native(arena)?;
    let values_native = arena.value(values_native);
    let mut wiring_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_wiring_new(values_native, &mut wiring_native) };
    check(status)?;
    let wiring_read = make_handle(wiring_native, library::qrace_twin_wiring_free, "QraceTwinWiring", true, None);
    Ok(wiring_read)
}

#[napi(js_name = "qraceTwinWiringRead")]
pub fn qrace_twin_wiring_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    call_qrace_twin_wiring_read(text, format)
}

fn call_qrace_twin_wiring_read(text: Option<String>, format: f64) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let format_native = check_enum("QraceControlFormat", &QRACE_CONTROL_FORMAT_VALUES, format)?;
    let mut wiring_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_wiring_read(text_native, format_native, &mut wiring_native) };
    check(status)?;
    let wiring_read = make_handle(wiring_native, library::qrace_twin_wiring_free, "QraceTwinWiring", true, None);
    Ok(wiring_read)
}

#[napi(js_name = "qraceTwinWiringToJson")]
pub fn qrace_twin_wiring_to_json(wiring: Option<&NativeHandle>) -> Result<Option<String>> {
    let wiring = share(wiring);
    call_qrace_twin_wiring_to_json(wiring, false)
}

fn call_qrace_twin_wiring_to_json(wiring: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&wiring, "QraceTwinWiring")], is_waiting)?;
    let wiring_native = holds.get_pointer(&wiring);
    let mut json_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_twin_wiring_to_json(wiring_native, &mut json_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let json_read = unsafe { take_text(json_native) };
    Ok(json_read)
}
