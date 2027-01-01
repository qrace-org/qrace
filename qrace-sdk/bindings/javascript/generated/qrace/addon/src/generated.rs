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
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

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
use qrace_ffi as _;

/// What the message of a failure of the library starts with. The rest is JSON: its kind,
/// message, line, column and detail, which `index.js` makes the error of.
const ERROR_MARK: &str = "qrace-error:";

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
        pub fn qrace_adder(num_state_qubits: usize, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_backend_cancel_booking(backend: *mut c_void, booking_id: *const c_char) -> i32;
        pub fn qrace_backend_change_booking(backend: *mut c_void, booking_id: *const c_char, starts_at: f64, ends_at: f64) -> i32;
        pub fn qrace_backend_create_booking(backend: *mut c_void, starts_at: f64, ends_at: f64, booking_id: *mut *mut c_char) -> i32;
        pub fn qrace_backend_free(backend: *mut c_void);
        pub fn qrace_backend_get_booking_rules(backend: *mut c_void, rules: *mut QraceBookingRulesNative) -> i32;
        pub fn qrace_backend_get_bookings(backend: *mut c_void, bookings: *mut *mut c_void) -> i32;
        pub fn qrace_backend_get_info(backend: *mut c_void, info: *mut QraceBackendInfoNative) -> i32;
        pub fn qrace_backend_get_my_bookings(backend: *mut c_void, bookings: *mut *mut c_void) -> i32;
        pub fn qrace_backend_get_target(backend: *mut c_void, target: *mut *mut c_void) -> i32;
        pub fn qrace_backend_run(backend: *mut c_void, circuits: *mut c_void, options: *mut c_void, job: *mut *mut c_void) -> i32;
        pub fn qrace_backends_free(backends: *mut c_void);
        pub fn qrace_backends_get_backend(backends: *mut c_void, index: usize, backend: *mut *mut c_void) -> i32;
        pub fn qrace_backends_get_count(backends: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_bookings_free(bookings: *mut c_void);
        pub fn qrace_bookings_get_booking(bookings: *mut c_void, index: usize, booking: *mut QraceBookingNative) -> i32;
        pub fn qrace_bookings_get_count(bookings: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_circuits_add(circuits: *mut c_void, circuit: *mut c_void) -> i32;
        pub fn qrace_circuits_free(circuits: *mut c_void);
        pub fn qrace_circuits_new(circuits: *mut *mut c_void) -> i32;
        pub fn qrace_convert_qasm2(qasm: *const c_char, converted: *mut *mut c_char) -> i32;
        pub fn qrace_counts_free(counts: *mut c_void);
        pub fn qrace_counts_from_list(keys: *const *const c_char, key_count: usize, values: *const u64, value_count: usize, counts: *mut *mut c_void) -> i32;
        pub fn qrace_counts_get(counts: *mut c_void, index: usize, entry: *mut QraceCountNative) -> i32;
        pub fn qrace_counts_get_count(counts: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_draw(circuit: *mut c_void, options: *mut c_void, drawing: *mut *mut c_char) -> i32;
        pub fn qrace_draw_histogram_of_runs_svg(runs: *mut c_void, options: *mut c_void, svg: *mut *mut c_char) -> i32;
        pub fn qrace_draw_histogram_svg(counts: *mut c_void, options: *mut c_void, svg: *mut *mut c_char) -> i32;
        pub fn qrace_draw_latex(circuit: *mut c_void, options: *mut c_void, latex: *mut *mut c_char) -> i32;
        pub fn qrace_draw_options_free(options: *mut c_void);
        pub fn qrace_draw_options_new(options: *mut *mut c_void) -> i32;
        pub fn qrace_draw_options_set_fold(options: *mut c_void, fold: i32) -> i32;
        pub fn qrace_draw_svg(circuit: *mut c_void, options: *mut c_void, svg: *mut *mut c_char) -> i32;
        pub fn qrace_efficient_su2(num_qubits: usize, entanglement: i32, reps: usize, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_estimate_expectation_value(circuit: *mut c_void, observable: *mut c_void, options: *mut c_void, value: *mut f64) -> i32;
        pub fn qrace_fitted_circuit_free(fitted: *mut c_void);
        pub fn qrace_fitted_circuit_get_circuit(fitted: *mut c_void, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_fitted_circuit_get_final_layout(fitted: *mut c_void, qubits: *mut *const usize, qubit_count: *mut usize) -> i32;
        pub fn qrace_fitted_circuit_get_initial_layout(fitted: *mut c_void, qubits: *mut *const usize, qubit_count: *mut usize) -> i32;
        pub fn qrace_format_qasm(qasm: *const c_char, formatted: *mut *mut c_char) -> i32;
        pub fn qrace_free_string(text: *mut c_char);
        pub fn qrace_get_counts_of_shots(circuit: *mut c_void, measured: *mut c_void, counts: *mut *mut c_void) -> i32;
        pub fn qrace_get_expectation_value(circuit: *mut c_void, observable: *mut c_void, value: *mut f64) -> i32;
        pub fn qrace_get_expectation_value_of_counts(counts: *mut c_void, observable: *mut c_void, value: *mut f64) -> i32;
        pub fn qrace_get_gradient(circuit: *mut c_void, names: *const *const c_char, name_count: usize, values: *const f64, value_count: usize, observable: *mut c_void, gradient: *mut *mut c_void) -> i32;
        pub fn qrace_get_statevector(circuit: *mut c_void, statevector: *mut *mut c_void) -> i32;
        pub fn qrace_get_version(version: *mut *mut c_char) -> i32;
        pub fn qrace_gradient_free(gradient: *mut c_void);
        pub fn qrace_gradient_get_values(gradient: *mut c_void, values: *mut *const f64, value_count: *mut usize) -> i32;
        pub fn qrace_grover_operator(oracle: *mut c_void, state_preparation: *mut c_void, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_grover_oracle(marked_states: *const *const c_char, marked_state_count: usize, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_histogram_options_free(options: *mut c_void);
        pub fn qrace_histogram_options_new(options: *mut *mut c_void) -> i32;
        pub fn qrace_histogram_options_set_scale(options: *mut c_void, scale: f64) -> i32;
        pub fn qrace_histogram_options_set_should_show_probabilities(options: *mut c_void, should_show_probabilities: bool) -> i32;
        pub fn qrace_histogram_options_set_theme(options: *mut c_void, theme: i32) -> i32;
        pub fn qrace_histogram_runs_add(runs: *mut c_void, name: *const c_char, counts: *mut c_void) -> i32;
        pub fn qrace_histogram_runs_free(runs: *mut c_void);
        pub fn qrace_histogram_runs_new(runs: *mut *mut c_void) -> i32;
        pub fn qrace_instructions_free(instructions: *mut c_void);
        pub fn qrace_instructions_get_clbits(instructions: *mut c_void, index: usize, clbits: *mut *const usize, clbit_count: *mut usize) -> i32;
        pub fn qrace_instructions_get_condition_clbits(instructions: *mut c_void, index: usize, clbits: *mut *const usize, clbit_count: *mut usize) -> i32;
        pub fn qrace_instructions_get_condition_values(instructions: *mut c_void, index: usize, values: *mut *const u64, value_count: *mut usize) -> i32;
        pub fn qrace_instructions_get_count(instructions: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_instructions_get_else_block(instructions: *mut c_void, index: usize, block: *mut *mut c_void) -> i32;
        pub fn qrace_instructions_get_if_block(instructions: *mut c_void, index: usize, block: *mut *mut c_void) -> i32;
        pub fn qrace_instructions_get_name(instructions: *mut c_void, index: usize, name: *mut *const c_char) -> i32;
        pub fn qrace_instructions_get_params(instructions: *mut c_void, index: usize, params: *mut *const f64, param_count: *mut usize) -> i32;
        pub fn qrace_instructions_get_qubits(instructions: *mut c_void, index: usize, qubits: *mut *const usize, qubit_count: *mut usize) -> i32;
        pub fn qrace_job_cancel(job: *mut c_void) -> i32;
        pub fn qrace_job_data_free(data: *mut c_void);
        pub fn qrace_job_data_get_info(data: *mut c_void, info: *mut QraceJobDataInfoNative) -> i32;
        pub fn qrace_job_data_get_measurement(data: *mut c_void, index: usize, measurement: *mut QraceMeasurementNative) -> i32;
        pub fn qrace_job_data_get_points(data: *mut c_void, index: usize, points: *mut *const QraceComplexNative, point_count: *mut usize) -> i32;
        pub fn qrace_job_data_read(path: *const c_char, data: *mut *mut c_void) -> i32;
        pub fn qrace_job_free(job: *mut c_void);
        pub fn qrace_job_get_data(job: *mut c_void, data: *mut *mut c_void) -> i32;
        pub fn qrace_job_get_id(job: *mut c_void, job_id: *mut *const c_char) -> i32;
        pub fn qrace_job_get_result(job: *mut c_void, result: *mut *mut c_void) -> i32;
        pub fn qrace_job_get_status(job: *mut c_void, job_status: *mut i32) -> i32;
        pub fn qrace_job_result_free(result: *mut c_void);
        pub fn qrace_job_result_get_circuit_count(result: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_job_result_get_counts(result: *mut c_void, index: usize, counts: *mut *mut c_void) -> i32;
        pub fn qrace_job_result_get_meas_level(result: *mut c_void, meas_level: *mut i32) -> i32;
        pub fn qrace_job_result_get_measured_bit_count(result: *mut c_void, index: usize, count: *mut usize) -> i32;
        pub fn qrace_job_result_get_memory(result: *mut c_void, index: usize, memory: *mut *mut c_char) -> i32;
        pub fn qrace_job_result_get_points(result: *mut c_void, index: usize, measured_bit: usize, points: *mut *const QraceComplexNative, point_count: *mut usize) -> i32;
        pub fn qrace_job_result_get_shots(result: *mut c_void, shots: *mut u64) -> i32;
        pub fn qrace_job_save_data(job: *mut c_void, path: *const c_char) -> i32;
        pub fn qrace_job_wait(job: *mut c_void, timeout: f64, job_status: *mut i32) -> i32;
        pub fn qrace_last_error_column() -> u32;
        pub fn qrace_last_error_line() -> u32;
        pub fn qrace_last_error_message() -> *const c_char;
        pub fn qrace_latex_options_free(options: *mut c_void);
        pub fn qrace_latex_options_new(options: *mut *mut c_void) -> i32;
        pub fn qrace_latex_options_set_fold(options: *mut c_void, fold: i32) -> i32;
        pub fn qrace_measured_bits_free(measured: *mut c_void);
        pub fn qrace_measured_bits_new(measured: *mut *mut c_void) -> i32;
        pub fn qrace_measured_bits_set(measured: *mut c_void, name: *const c_char, values: *const f64, value_count: usize) -> i32;
        pub fn qrace_measured_state_free(measured: *mut c_void);
        pub fn qrace_measured_state_get_statevector(measured: *mut c_void, statevector: *mut *mut c_void) -> i32;
        pub fn qrace_measured_state_get_value(measured: *mut c_void, value: *mut *mut c_char) -> i32;
        pub fn qrace_multiplier(num_state_qubits: usize, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_noise_model_add_local(noise: *mut c_void, gate: *const c_char, qubits: *const usize, qubit_count: usize, local: *mut c_void) -> i32;
        pub fn qrace_noise_model_free(noise: *mut c_void);
        pub fn qrace_noise_model_new(noise: *mut *mut c_void) -> i32;
        pub fn qrace_noise_model_set_bit_flip(noise: *mut c_void, chance: f64) -> i32;
        pub fn qrace_noise_model_set_depolarizing(noise: *mut c_void, chance: f64) -> i32;
        pub fn qrace_noise_model_set_depolarizing_pair(noise: *mut c_void, chance: f64) -> i32;
        pub fn qrace_noise_model_set_depolarizing_two_qubit(noise: *mut c_void, chance: f64) -> i32;
        pub fn qrace_noise_model_set_phase_flip(noise: *mut c_void, chance: f64) -> i32;
        pub fn qrace_noise_model_set_readout_0_as_1(noise: *mut c_void, chance: f64) -> i32;
        pub fn qrace_noise_model_set_readout_1_as_0(noise: *mut c_void, chance: f64) -> i32;
        pub fn qrace_noise_model_set_relaxation(noise: *mut c_void, t1: f64, t2: f64, gate_seconds: f64) -> i32;
        pub fn qrace_optimal_num_iterations(num_solutions: u64, num_qubits: usize, num_iterations: *mut u32) -> i32;
        pub fn qrace_phase_estimation(num_evaluation_qubits: usize, unitary: *mut c_void, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_prepare_state(amplitudes: *const QraceComplexNative, amplitude_count: usize, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_projects_free(projects: *mut c_void);
        pub fn qrace_projects_get_count(projects: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_projects_get_project(projects: *mut c_void, index: usize, project: *mut QraceProjectNative) -> i32;
        pub fn qrace_provider_create_time_request(provider: *mut c_void, project_id: *const c_char, qpu_seconds: f64, reason: *const c_char, request_id: *mut *mut c_char) -> i32;
        pub fn qrace_provider_free(provider: *mut c_void);
        pub fn qrace_provider_get_backend(provider: *mut c_void, name: *const c_char, backend: *mut *mut c_void) -> i32;
        pub fn qrace_provider_get_backends(provider: *mut c_void, backends: *mut *mut c_void) -> i32;
        pub fn qrace_provider_get_for_user(provider: *mut c_void, user: *const c_char, user_provider: *mut *mut c_void) -> i32;
        pub fn qrace_provider_get_job(provider: *mut c_void, job_id: *const c_char, job: *mut *mut c_void) -> i32;
        pub fn qrace_provider_get_projects(provider: *mut c_void, projects: *mut *mut c_void) -> i32;
        pub fn qrace_provider_get_requests(provider: *mut c_void, requests: *mut *mut c_void) -> i32;
        pub fn qrace_provider_new(url: *const c_char, token: *const c_char, provider: *mut *mut c_void) -> i32;
        pub fn qrace_provider_new_with_key(url: *const c_char, client: *const c_char, key_file: *const c_char, provider: *mut *mut c_void) -> i32;
        pub fn qrace_qaoa_ansatz(cost_operator: *mut c_void, reps: usize, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_qft(num_qubits: usize, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_add_classical_register(circuit: *mut c_void, size: usize, name: *const c_char) -> i32;
        pub fn qrace_quantum_circuit_add_quantum_register(circuit: *mut c_void, size: usize, name: *const c_char) -> i32;
        pub fn qrace_quantum_circuit_append(circuit: *mut c_void, name: *const c_char, params: *const f64, param_count: usize, qubits: *const usize, qubit_count: usize) -> i32;
        pub fn qrace_quantum_circuit_append_expressions(circuit: *mut c_void, name: *const c_char, params: *const *const c_char, param_count: usize, qubits: *const usize, qubit_count: usize) -> i32;
        pub fn qrace_quantum_circuit_assign_parameters(circuit: *mut c_void, names: *const *const c_char, name_count: usize, values: *const f64, value_count: usize, assigned: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_barrier(circuit: *mut c_void, qubits: *const usize, qubit_count: usize) -> i32;
        pub fn qrace_quantum_circuit_compose(circuit: *mut c_void, other: *mut c_void, qubits: *const usize, qubit_count: usize, clbits: *const usize, clbit_count: usize, composed: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_control(circuit: *mut c_void, num_ctrl_qubits: usize, controlled: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_copy(circuit: *mut c_void, copy: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_count_ops(circuit: *mut c_void, counts: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_delay(circuit: *mut c_void, duration: f64, qubits: *const usize, qubit_count: usize, unit: *const c_char) -> i32;
        pub fn qrace_quantum_circuit_depth(circuit: *mut c_void, depth: *mut usize) -> i32;
        pub fn qrace_quantum_circuit_free(circuit: *mut c_void);
        pub fn qrace_quantum_circuit_from_qasm(qasm: *const c_char, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_from_qasm_file(path: *const c_char, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_get_creg(circuit: *mut c_void, index: usize, creg: *mut QraceRegisterNative) -> i32;
        pub fn qrace_quantum_circuit_get_creg_count(circuit: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_quantum_circuit_get_instructions(circuit: *mut c_void, instructions: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_get_parameter(circuit: *mut c_void, index: usize, name: *mut *const c_char) -> i32;
        pub fn qrace_quantum_circuit_get_parameter_count(circuit: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_quantum_circuit_get_qreg(circuit: *mut c_void, index: usize, qreg: *mut QraceRegisterNative) -> i32;
        pub fn qrace_quantum_circuit_get_qreg_count(circuit: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_quantum_circuit_inverse(circuit: *mut c_void, inverse: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_measure(circuit: *mut c_void, qubit: usize, clbit: usize) -> i32;
        pub fn qrace_quantum_circuit_measure_all(circuit: *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_new(num_qubits: usize, num_clbits: usize, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_num_clbits(circuit: *mut c_void, num_clbits: *mut usize) -> i32;
        pub fn qrace_quantum_circuit_num_qubits(circuit: *mut c_void, num_qubits: *mut usize) -> i32;
        pub fn qrace_quantum_circuit_power(circuit: *mut c_void, exponent: i32, power: *mut *mut c_void) -> i32;
        pub fn qrace_quantum_circuit_reset(circuit: *mut c_void, qubit: usize) -> i32;
        pub fn qrace_quantum_circuit_size(circuit: *mut c_void, size: *mut usize) -> i32;
        pub fn qrace_quantum_circuit_to_qasm(circuit: *mut c_void, qasm: *mut *mut c_char) -> i32;
        pub fn qrace_real_amplitudes(num_qubits: usize, entanglement: i32, reps: usize, circuit: *mut *mut c_void) -> i32;
        pub fn qrace_requests_free(requests: *mut c_void);
        pub fn qrace_requests_get_count(requests: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_requests_get_request(requests: *mut c_void, index: usize, request: *mut QraceRequestNative) -> i32;
        pub fn qrace_run_options_free(options: *mut c_void);
        pub fn qrace_run_options_new(options: *mut *mut c_void) -> i32;
        pub fn qrace_run_options_set_meas_level(options: *mut c_void, meas_level: i32) -> i32;
        pub fn qrace_run_options_set_meas_return(options: *mut c_void, meas_return: i32) -> i32;
        pub fn qrace_run_options_set_project_id(options: *mut c_void, project_id: *const c_char) -> i32;
        pub fn qrace_run_options_set_shots(options: *mut c_void, shots: u64) -> i32;
        pub fn qrace_simulate(circuit: *mut c_void, options: *mut c_void, result: *mut *mut c_void) -> i32;
        pub fn qrace_simulation_options_free(options: *mut c_void);
        pub fn qrace_simulation_options_new(options: *mut *mut c_void) -> i32;
        pub fn qrace_simulation_options_set_max_qubits(options: *mut c_void, max_qubits: usize) -> i32;
        pub fn qrace_simulation_options_set_noise(options: *mut c_void, noise: *mut c_void) -> i32;
        pub fn qrace_simulation_options_set_seed(options: *mut c_void, seed: u64) -> i32;
        pub fn qrace_simulation_options_set_shots(options: *mut c_void, shots: u64) -> i32;
        pub fn qrace_simulation_result_free(result: *mut c_void);
        pub fn qrace_simulation_result_get_counts(result: *mut c_void, counts: *mut *mut c_void) -> i32;
        pub fn qrace_simulation_result_get_seed(result: *mut c_void, seed: *mut u64) -> i32;
        pub fn qrace_simulation_result_get_shots(result: *mut c_void, shots: *mut u64) -> i32;
        pub fn qrace_sparse_pauli_op_copy(observable: *mut c_void, copy: *mut *mut c_void) -> i32;
        pub fn qrace_sparse_pauli_op_free(observable: *mut c_void);
        pub fn qrace_sparse_pauli_op_from_list(labels: *const *const c_char, label_count: usize, coefficients: *const f64, coefficient_count: usize, observable: *mut *mut c_void) -> i32;
        pub fn qrace_sparse_pauli_op_get_term(observable: *mut c_void, index: usize, term: *mut QracePauliTermNative) -> i32;
        pub fn qrace_sparse_pauli_op_get_term_count(observable: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_sparse_pauli_op_num_qubits(observable: *mut c_void, num_qubits: *mut usize) -> i32;
        pub fn qrace_statevector_evolve(statevector: *mut c_void, circuit: *mut c_void, evolved: *mut *mut c_void) -> i32;
        pub fn qrace_statevector_expectation_value(statevector: *mut c_void, observable: *mut c_void, value: *mut f64) -> i32;
        pub fn qrace_statevector_free(statevector: *mut c_void);
        pub fn qrace_statevector_from_label(label: *const c_char, statevector: *mut *mut c_void) -> i32;
        pub fn qrace_statevector_get_amplitude(statevector: *mut c_void, index: usize, amplitude: *mut QraceComplexNative) -> i32;
        pub fn qrace_statevector_get_amplitudes(statevector: *mut c_void, amplitudes: *mut *const QraceComplexNative, amplitude_count: *mut usize) -> i32;
        pub fn qrace_statevector_get_memory_size(statevector: *mut c_void) -> usize;
        pub fn qrace_statevector_get_probabilities(statevector: *mut c_void, probabilities: *mut *const f64, probabilities_count: *mut usize) -> i32;
        pub fn qrace_statevector_measure(statevector: *mut c_void, qubits: *const usize, qubit_count: usize, seed: *const u64, measured: *mut *mut c_void) -> i32;
        pub fn qrace_statevector_num_qubits(statevector: *mut c_void, num_qubits: *mut usize) -> i32;
        pub fn qrace_statevector_sample_counts(statevector: *mut c_void, shots: u64, seed: *const u64, counts: *mut *mut c_void) -> i32;
        pub fn qrace_svg_options_free(options: *mut c_void);
        pub fn qrace_svg_options_new(options: *mut *mut c_void) -> i32;
        pub fn qrace_svg_options_set_fold(options: *mut c_void, fold: i32) -> i32;
        pub fn qrace_svg_options_set_scale(options: *mut c_void, scale: f64) -> i32;
        pub fn qrace_svg_options_set_theme(options: *mut c_void, theme: i32) -> i32;
        pub fn qrace_svg_options_set_width(options: *mut c_void, width: f64) -> i32;
        pub fn qrace_target_copy(target: *mut c_void, copy: *mut *mut c_void) -> i32;
        pub fn qrace_target_free(target: *mut c_void);
        pub fn qrace_target_from_device_config(text: *const c_char, target: *mut *mut c_void) -> i32;
        pub fn qrace_target_get_coupling(target: *mut c_void, index: usize, coupling: *mut QraceCouplingNative) -> i32;
        pub fn qrace_target_get_coupling_count(target: *mut c_void, count: *mut usize) -> i32;
        pub fn qrace_target_get_qubits(target: *mut c_void, qubits: *mut *const usize, qubit_count: *mut usize) -> i32;
        pub fn qrace_target_new(num_qubits: usize, couplings: *const QraceCouplingNative, coupling_count: usize, basis_gates: *const *const c_char, basis_gate_count: usize, target: *mut *mut c_void) -> i32;
        pub fn qrace_transpile(circuit: *mut c_void, target: *mut c_void, options: *mut c_void, fitted: *mut *mut c_void) -> i32;
        pub fn qrace_transpile_options_free(options: *mut c_void);
        pub fn qrace_transpile_options_new(options: *mut *mut c_void) -> i32;
        pub fn qrace_transpile_options_set_initial_layout(options: *mut c_void, qubits: *const usize, qubit_count: usize) -> i32;
        pub fn qrace_transpile_options_set_optimization_level(options: *mut c_void, level: u8) -> i32;
        pub fn qrace_transpile_options_set_should_reset_qubits(options: *mut c_void, should_reset_qubits: bool) -> i32;
    }
}

const QRACE_ENTANGLEMENT_VALUES: [i32; 4] = [0, 1, 2, 3];

const QRACE_JOB_STATUS_VALUES: [i32; 5] = [0, 1, 2, 3, 4];

const QRACE_MEAS_LEVEL_VALUES: [i32; 3] = [0, 1, 2];

const QRACE_MEAS_RETURN_TYPE_VALUES: [i32; 2] = [0, 1];

const QRACE_REQUEST_STATUS_VALUES: [i32; 4] = [0, 1, 2, 3];

const QRACE_STATUS_VALUES: [i32; 7] = [0, 1, 2, 4, 5, 6, 7];

const QRACE_THEME_VALUES: [i32; 2] = [0, 1];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceBackendInfoNative {
    name: *const c_char,
    version: *const c_char,
    description: *const c_char,
    num_qubits: usize,
    is_online: bool,
    is_simulator: bool,
}

impl QraceBackendInfoNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceBackendInfo {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "version")]
    pub version: Option<String>,
    #[napi(js_name = "description")]
    pub description: Option<String>,
    #[napi(js_name = "numQubits")]
    pub num_qubits: f64,
    #[napi(js_name = "isOnline")]
    pub is_online: bool,
    #[napi(js_name = "isSimulator")]
    pub is_simulator: bool,
}

impl QraceBackendInfo {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceBackendInfoNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let version_read = unsafe { read_text(native.version) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let description_read = unsafe { read_text(native.description) };
        let num_qubits_read = from_usize(native.num_qubits);
        let is_online_read = native.is_online;
        let is_simulator_read = native.is_simulator;
        Ok(Self {
            name: name_read,
            version: version_read,
            description: description_read,
            num_qubits: num_qubits_read,
            is_online: is_online_read,
            is_simulator: is_simulator_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceBookingNative {
    id: *const c_char,
    user_id: *const c_char,
    starts_at: f64,
    ends_at: f64,
}

impl QraceBookingNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceBooking {
    #[napi(js_name = "id")]
    pub id: Option<String>,
    #[napi(js_name = "userId")]
    pub user_id: Option<String>,
    #[napi(js_name = "startsAt")]
    pub starts_at: f64,
    #[napi(js_name = "endsAt")]
    pub ends_at: f64,
}

impl QraceBooking {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceBookingNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let id_read = unsafe { read_text(native.id) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let user_id_read = unsafe { read_text(native.user_id) };
        let starts_at_read = native.starts_at;
        let ends_at_read = native.ends_at;
        Ok(Self {
            id: id_read,
            user_id: user_id_read,
            starts_at: starts_at_read,
            ends_at: ends_at_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceBookingRulesNative {
    min_length: f64,
    max_length: f64,
    max_per_day: u64,
    max_idle_time: f64,
    max_days_ahead: u64,
}

impl QraceBookingRulesNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceBookingRules {
    #[napi(js_name = "minLength")]
    pub min_length: f64,
    #[napi(js_name = "maxLength")]
    pub max_length: f64,
    #[napi(js_name = "maxPerDay")]
    pub max_per_day: BigInt,
    #[napi(js_name = "maxIdleTime")]
    pub max_idle_time: f64,
    #[napi(js_name = "maxDaysAhead")]
    pub max_days_ahead: BigInt,
}

impl QraceBookingRules {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceBookingRulesNative) -> Result<Self> {
        let min_length_read = native.min_length;
        let max_length_read = native.max_length;
        let max_per_day_read = BigInt::from(native.max_per_day);
        let max_idle_time_read = native.max_idle_time;
        let max_days_ahead_read = BigInt::from(native.max_days_ahead);
        Ok(Self {
            min_length: min_length_read,
            max_length: max_length_read,
            max_per_day: max_per_day_read,
            max_idle_time: max_idle_time_read,
            max_days_ahead: max_days_ahead_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceComplexNative {
    re: f64,
    im: f64,
}

impl QraceComplexNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceComplex {
    #[napi(js_name = "re")]
    pub re: f64,
    #[napi(js_name = "im")]
    pub im: f64,
}

impl QraceComplex {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, _arena: &mut Arena) -> Result<QraceComplexNative> {
        let re_native = self.re;
        let im_native = self.im;
        Ok(QraceComplexNative {
            re: re_native,
            im: im_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceComplexNative) -> Result<Self> {
        let re_read = native.re;
        let im_read = native.im;
        Ok(Self {
            re: re_read,
            im: im_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceCountNative {
    key: *const c_char,
    count: u64,
}

impl QraceCountNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceCount {
    #[napi(js_name = "key")]
    pub key: Option<String>,
    #[napi(js_name = "count")]
    pub count: BigInt,
}

impl QraceCount {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceCountNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let key_read = unsafe { read_text(native.key) };
        let count_read = BigInt::from(native.count);
        Ok(Self {
            key: key_read,
            count: count_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceCouplingNative {
    qubit1: usize,
    qubit2: usize,
}

impl QraceCouplingNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceCoupling {
    #[napi(js_name = "qubit1")]
    pub qubit1: f64,
    #[napi(js_name = "qubit2")]
    pub qubit2: f64,
}

impl QraceCoupling {
    /// The struct for C to read. What it points to is kept by the arena.
    fn to_native(&self, _arena: &mut Arena) -> Result<QraceCouplingNative> {
        let qubit1_native = to_usize("qubit1", self.qubit1)?;
        let qubit2_native = to_usize("qubit2", self.qubit2)?;
        Ok(QraceCouplingNative {
            qubit1: qubit1_native,
            qubit2: qubit2_native,
        })
    }

    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceCouplingNative) -> Result<Self> {
        let qubit1_read = from_usize(native.qubit1);
        let qubit2_read = from_usize(native.qubit2);
        Ok(Self {
            qubit1: qubit1_read,
            qubit2: qubit2_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceJobDataInfoNative {
    job_id: *const c_char,
    meas_level: i32,
    meas_return: i32,
    shots: u64,
    measurement_count: usize,
}

impl QraceJobDataInfoNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceJobDataInfo {
    #[napi(js_name = "jobId")]
    pub job_id: Option<String>,
    #[napi(js_name = "measLevel")]
    pub meas_level: f64,
    #[napi(js_name = "measReturn")]
    pub meas_return: f64,
    #[napi(js_name = "shots")]
    pub shots: BigInt,
    #[napi(js_name = "measurementCount")]
    pub measurement_count: f64,
}

impl QraceJobDataInfo {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceJobDataInfoNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let job_id_read = unsafe { read_text(native.job_id) };
        let meas_level_read = f64::from(native.meas_level);
        let meas_return_read = f64::from(native.meas_return);
        let shots_read = BigInt::from(native.shots);
        let measurement_count_read = from_usize(native.measurement_count);
        Ok(Self {
            job_id: job_id_read,
            meas_level: meas_level_read,
            meas_return: meas_return_read,
            shots: shots_read,
            measurement_count: measurement_count_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceMeasurementNative {
    circuit: usize,
    qubit: i64,
    clbit: usize,
    frequency: f64,
    start: f64,
}

impl QraceMeasurementNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceMeasurement {
    #[napi(js_name = "circuit")]
    pub circuit: f64,
    #[napi(js_name = "qubit")]
    pub qubit: BigInt,
    #[napi(js_name = "clbit")]
    pub clbit: f64,
    #[napi(js_name = "frequency")]
    pub frequency: f64,
    #[napi(js_name = "start")]
    pub start: f64,
}

impl QraceMeasurement {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceMeasurementNative) -> Result<Self> {
        let circuit_read = from_usize(native.circuit);
        let qubit_read = BigInt::from(native.qubit);
        let clbit_read = from_usize(native.clbit);
        let frequency_read = native.frequency;
        let start_read = native.start;
        Ok(Self {
            circuit: circuit_read,
            qubit: qubit_read,
            clbit: clbit_read,
            frequency: frequency_read,
            start: start_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QracePauliTermNative {
    label: *const c_char,
    coefficient: f64,
}

impl QracePauliTermNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QracePauliTerm {
    #[napi(js_name = "label")]
    pub label: Option<String>,
    #[napi(js_name = "coefficient")]
    pub coefficient: f64,
}

impl QracePauliTerm {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QracePauliTermNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let label_read = unsafe { read_text(native.label) };
        let coefficient_read = native.coefficient;
        Ok(Self {
            label: label_read,
            coefficient: coefficient_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceProjectNative {
    id: *const c_char,
    name: *const c_char,
    description: *const c_char,
    is_personal: bool,
    is_active: bool,
    is_pulse_allowed: bool,
    qpu_seconds: f64,
}

impl QraceProjectNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceProject {
    #[napi(js_name = "id")]
    pub id: Option<String>,
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "description")]
    pub description: Option<String>,
    #[napi(js_name = "isPersonal")]
    pub is_personal: bool,
    #[napi(js_name = "isActive")]
    pub is_active: bool,
    #[napi(js_name = "isPulseAllowed")]
    pub is_pulse_allowed: bool,
    #[napi(js_name = "qpuSeconds")]
    pub qpu_seconds: f64,
}

impl QraceProject {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceProjectNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let id_read = unsafe { read_text(native.id) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let description_read = unsafe { read_text(native.description) };
        let is_personal_read = native.is_personal;
        let is_active_read = native.is_active;
        let is_pulse_allowed_read = native.is_pulse_allowed;
        let qpu_seconds_read = native.qpu_seconds;
        Ok(Self {
            id: id_read,
            name: name_read,
            description: description_read,
            is_personal: is_personal_read,
            is_active: is_active_read,
            is_pulse_allowed: is_pulse_allowed_read,
            qpu_seconds: qpu_seconds_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceRegisterNative {
    name: *const c_char,
    size: usize,
    is_indexed: bool,
}

impl QraceRegisterNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceRegister {
    #[napi(js_name = "name")]
    pub name: Option<String>,
    #[napi(js_name = "size")]
    pub size: f64,
    #[napi(js_name = "isIndexed")]
    pub is_indexed: bool,
}

impl QraceRegister {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceRegisterNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let name_read = unsafe { read_text(native.name) };
        let size_read = from_usize(native.size);
        let is_indexed_read = native.is_indexed;
        Ok(Self {
            name: name_read,
            size: size_read,
            is_indexed: is_indexed_read,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QraceRequestNative {
    id: *const c_char,
    kind: *const c_char,
    project_name: *const c_char,
    qpu_seconds: f64,
    reason: *const c_char,
    status: i32,
    answer: *const c_char,
    granted_qpu_seconds: f64,
    created_at: f64,
}

impl QraceRequestNative {
    fn zeroed() -> Self {
        // SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.
        unsafe { std::mem::zeroed() }
    }
}

#[napi(object)]
pub struct QraceRequest {
    #[napi(js_name = "id")]
    pub id: Option<String>,
    #[napi(js_name = "kind")]
    pub kind: Option<String>,
    #[napi(js_name = "projectName")]
    pub project_name: Option<String>,
    #[napi(js_name = "qpuSeconds")]
    pub qpu_seconds: f64,
    #[napi(js_name = "reason")]
    pub reason: Option<String>,
    #[napi(js_name = "status")]
    pub status: f64,
    #[napi(js_name = "answer")]
    pub answer: Option<String>,
    #[napi(js_name = "grantedQpuSeconds")]
    pub granted_qpu_seconds: f64,
    #[napi(js_name = "createdAt")]
    pub created_at: f64,
}

impl QraceRequest {
    /// A copy of the struct C wrote, and of all it points to.
    ///
    /// # Safety
    ///
    /// The library wrote the struct, and what it points to is still there.
    unsafe fn from_native(native: &QraceRequestNative) -> Result<Self> {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let id_read = unsafe { read_text(native.id) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let kind_read = unsafe { read_text(native.kind) };
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let project_name_read = unsafe { read_text(native.project_name) };
        let qpu_seconds_read = native.qpu_seconds;
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let reason_read = unsafe { read_text(native.reason) };
        let status_read = f64::from(native.status);
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let answer_read = unsafe { read_text(native.answer) };
        let granted_qpu_seconds_read = native.granted_qpu_seconds;
        let created_at_read = native.created_at;
        Ok(Self {
            id: id_read,
            kind: kind_read,
            project_name: project_name_read,
            qpu_seconds: qpu_seconds_read,
            reason: reason_read,
            status: status_read,
            answer: answer_read,
            granted_qpu_seconds: granted_qpu_seconds_read,
            created_at: created_at_read,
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
        let message = read_text(library::qrace_last_error_message());
        let line = library::qrace_last_error_line();
        let column = library::qrace_last_error_column();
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
    unsafe { library::qrace_free_string(pointer) };
    text
}

#[napi(js_name = "qraceAdder")]
pub fn qrace_adder(num_state_qubits: f64) -> Result<NativeHandle> {
    call_qrace_adder(num_state_qubits)
}

fn call_qrace_adder(num_state_qubits: f64) -> Result<NativeHandle> {
    let num_state_qubits_native = to_usize("num_state_qubits", num_state_qubits)?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_adder(num_state_qubits_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceBackendCancelBooking")]
pub fn qrace_backend_cancel_booking<'env>(env: &'env Env, backend: Option<&NativeHandle>, booking_id: Option<String>) -> Result<Object<'env>> {
    let backend = share(backend);
    let handles = vec![backend.clone()];
    LongCall::start(env, handles, move || call_qrace_backend_cancel_booking(backend, booking_id, true))
}

fn call_qrace_backend_cancel_booking(backend: Option<Arc<Handle>>, booking_id: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&backend, "QraceBackend")], is_waiting)?;
    let backend_native = holds.get_pointer(&backend);
    let booking_id_native = arena.text(&booking_id)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backend_cancel_booking(backend_native, booking_id_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceBackendChangeBooking")]
pub fn qrace_backend_change_booking<'env>(env: &'env Env, backend: Option<&NativeHandle>, booking_id: Option<String>, starts_at: f64, ends_at: f64) -> Result<Object<'env>> {
    let backend = share(backend);
    let handles = vec![backend.clone()];
    LongCall::start(env, handles, move || call_qrace_backend_change_booking(backend, booking_id, starts_at, ends_at, true))
}

fn call_qrace_backend_change_booking(backend: Option<Arc<Handle>>, booking_id: Option<String>, starts_at: f64, ends_at: f64, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&backend, "QraceBackend")], is_waiting)?;
    let backend_native = holds.get_pointer(&backend);
    let booking_id_native = arena.text(&booking_id)?;
    let starts_at_native = starts_at;
    let ends_at_native = ends_at;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backend_change_booking(backend_native, booking_id_native, starts_at_native, ends_at_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceBackendCreateBooking")]
pub fn qrace_backend_create_booking<'env>(env: &'env Env, backend: Option<&NativeHandle>, starts_at: f64, ends_at: f64) -> Result<Object<'env>> {
    let backend = share(backend);
    let handles = vec![backend.clone()];
    LongCall::start(env, handles, move || call_qrace_backend_create_booking(backend, starts_at, ends_at, true))
}

fn call_qrace_backend_create_booking(backend: Option<Arc<Handle>>, starts_at: f64, ends_at: f64, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&backend, "QraceBackend")], is_waiting)?;
    let backend_native = holds.get_pointer(&backend);
    let starts_at_native = starts_at;
    let ends_at_native = ends_at;
    let mut booking_id_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backend_create_booking(backend_native, starts_at_native, ends_at_native, &mut booking_id_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let booking_id_read = unsafe { take_text(booking_id_native) };
    Ok(booking_id_read)
}

#[napi(js_name = "qraceBackendGetBookingRules")]
pub fn qrace_backend_get_booking_rules<'env>(env: &'env Env, backend: Option<&NativeHandle>) -> Result<Object<'env>> {
    let backend = share(backend);
    let handles = vec![backend.clone()];
    LongCall::start(env, handles, move || call_qrace_backend_get_booking_rules(backend, true))
}

fn call_qrace_backend_get_booking_rules(backend: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceBookingRules> {
    let holds = Holds::new(&[(&backend, "QraceBackend")], is_waiting)?;
    let backend_native = holds.get_pointer(&backend);
    let mut rules_native: QraceBookingRulesNative = QraceBookingRulesNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backend_get_booking_rules(backend_native, &mut rules_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let rules_read = unsafe { QraceBookingRules::from_native(&rules_native)? };
    Ok(rules_read)
}

#[napi(js_name = "qraceBackendGetBookings")]
pub fn qrace_backend_get_bookings<'env>(env: &'env Env, backend: Option<&NativeHandle>) -> Result<Object<'env>> {
    let backend = share(backend);
    let handles = vec![backend.clone()];
    LongCall::start(env, handles, move || call_qrace_backend_get_bookings(backend, true))
}

fn call_qrace_backend_get_bookings(backend: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&backend, "QraceBackend")], is_waiting)?;
    let backend_native = holds.get_pointer(&backend);
    let mut bookings_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backend_get_bookings(backend_native, &mut bookings_native) };
    check(status)?;
    let bookings_read = make_handle(bookings_native, library::qrace_bookings_free, "QraceBookings", true, None);
    Ok(bookings_read)
}

#[napi(js_name = "qraceBackendGetInfo")]
pub fn qrace_backend_get_info(backend: Option<&NativeHandle>) -> Result<QraceBackendInfo> {
    let backend = share(backend);
    call_qrace_backend_get_info(backend, false)
}

fn call_qrace_backend_get_info(backend: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceBackendInfo> {
    let holds = Holds::new(&[(&backend, "QraceBackend")], is_waiting)?;
    let backend_native = holds.get_pointer(&backend);
    let mut info_native: QraceBackendInfoNative = QraceBackendInfoNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backend_get_info(backend_native, &mut info_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let info_read = unsafe { QraceBackendInfo::from_native(&info_native)? };
    Ok(info_read)
}

#[napi(js_name = "qraceBackendGetMyBookings")]
pub fn qrace_backend_get_my_bookings<'env>(env: &'env Env, backend: Option<&NativeHandle>) -> Result<Object<'env>> {
    let backend = share(backend);
    let handles = vec![backend.clone()];
    LongCall::start(env, handles, move || call_qrace_backend_get_my_bookings(backend, true))
}

fn call_qrace_backend_get_my_bookings(backend: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&backend, "QraceBackend")], is_waiting)?;
    let backend_native = holds.get_pointer(&backend);
    let mut bookings_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backend_get_my_bookings(backend_native, &mut bookings_native) };
    check(status)?;
    let bookings_read = make_handle(bookings_native, library::qrace_bookings_free, "QraceBookings", true, None);
    Ok(bookings_read)
}

#[napi(js_name = "qraceBackendGetTarget")]
pub fn qrace_backend_get_target<'env>(env: &'env Env, backend: Option<&NativeHandle>) -> Result<Object<'env>> {
    let backend = share(backend);
    let handles = vec![backend.clone()];
    LongCall::start(env, handles, move || call_qrace_backend_get_target(backend, true))
}

fn call_qrace_backend_get_target(backend: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&backend, "QraceBackend")], is_waiting)?;
    let backend_native = holds.get_pointer(&backend);
    let mut target_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backend_get_target(backend_native, &mut target_native) };
    check(status)?;
    let target_read = make_handle(target_native, library::qrace_target_free, "QraceTarget", true, None);
    Ok(target_read)
}

#[napi(js_name = "qraceBackendRun")]
pub fn qrace_backend_run<'env>(env: &'env Env, backend: Option<&NativeHandle>, circuits: Option<&NativeHandle>, options: Option<&NativeHandle>) -> Result<Object<'env>> {
    let backend = share(backend);
    let circuits = share(circuits);
    let options = share(options);
    let handles = vec![backend.clone(), circuits.clone(), options.clone()];
    LongCall::start(env, handles, move || call_qrace_backend_run(backend, circuits, options, true))
}

fn call_qrace_backend_run(backend: Option<Arc<Handle>>, circuits: Option<Arc<Handle>>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&backend, "QraceBackend"), (&circuits, "QraceCircuits"), (&options, "QraceRunOptions")], is_waiting)?;
    let backend_native = holds.get_pointer(&backend);
    let circuits_native = holds.get_pointer(&circuits);
    let options_native = holds.get_pointer(&options);
    let mut job_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backend_run(backend_native, circuits_native, options_native, &mut job_native) };
    check(status)?;
    let job_read = make_handle(job_native, library::qrace_job_free, "QraceJob", true, None);
    Ok(job_read)
}

#[napi(js_name = "qraceBackendsGetBackend")]
pub fn qrace_backends_get_backend(backends: Option<&NativeHandle>, index: f64) -> Result<NativeHandle> {
    let backends = share(backends);
    call_qrace_backends_get_backend(backends, index, false)
}

fn call_qrace_backends_get_backend(backends: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&backends, "QraceBackends")], is_waiting)?;
    let backends_native = holds.get_pointer(&backends);
    let index_native = to_usize("index", index)?;
    let mut backend_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backends_get_backend(backends_native, index_native, &mut backend_native) };
    check(status)?;
    let backend_read = make_handle(backend_native, library::qrace_backend_free, "QraceBackend", true, None);
    Ok(backend_read)
}

#[napi(js_name = "qraceBackendsGetCount")]
pub fn qrace_backends_get_count(backends: Option<&NativeHandle>) -> Result<f64> {
    let backends = share(backends);
    call_qrace_backends_get_count(backends, false)
}

fn call_qrace_backends_get_count(backends: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&backends, "QraceBackends")], is_waiting)?;
    let backends_native = holds.get_pointer(&backends);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_backends_get_count(backends_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceBookingsGetBooking")]
pub fn qrace_bookings_get_booking(bookings: Option<&NativeHandle>, index: f64) -> Result<QraceBooking> {
    let bookings = share(bookings);
    call_qrace_bookings_get_booking(bookings, index, false)
}

fn call_qrace_bookings_get_booking(bookings: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceBooking> {
    let holds = Holds::new(&[(&bookings, "QraceBookings")], is_waiting)?;
    let bookings_native = holds.get_pointer(&bookings);
    let index_native = to_usize("index", index)?;
    let mut booking_native: QraceBookingNative = QraceBookingNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_bookings_get_booking(bookings_native, index_native, &mut booking_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let booking_read = unsafe { QraceBooking::from_native(&booking_native)? };
    Ok(booking_read)
}

#[napi(js_name = "qraceBookingsGetCount")]
pub fn qrace_bookings_get_count(bookings: Option<&NativeHandle>) -> Result<f64> {
    let bookings = share(bookings);
    call_qrace_bookings_get_count(bookings, false)
}

fn call_qrace_bookings_get_count(bookings: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&bookings, "QraceBookings")], is_waiting)?;
    let bookings_native = holds.get_pointer(&bookings);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_bookings_get_count(bookings_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceCircuitsAdd")]
pub fn qrace_circuits_add(circuits: Option<&NativeHandle>, circuit: Option<&NativeHandle>) -> Result<()> {
    let circuits = share(circuits);
    let circuit = share(circuit);
    call_qrace_circuits_add(circuits, circuit, false)
}

fn call_qrace_circuits_add(circuits: Option<Arc<Handle>>, circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&circuits, "QraceCircuits"), (&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuits_native = holds.get_pointer(&circuits);
    let circuit_native = holds.get_pointer(&circuit);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_circuits_add(circuits_native, circuit_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceCircuitsNew")]
pub fn qrace_circuits_new() -> Result<NativeHandle> {
    call_qrace_circuits_new()
}

fn call_qrace_circuits_new() -> Result<NativeHandle> {
    let mut circuits_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_circuits_new(&mut circuits_native) };
    check(status)?;
    let circuits_read = make_handle(circuits_native, library::qrace_circuits_free, "QraceCircuits", false, None);
    Ok(circuits_read)
}

#[napi(js_name = "qraceConvertQasm2")]
pub fn qrace_convert_qasm2(qasm: Option<String>) -> Result<Option<String>> {
    call_qrace_convert_qasm2(qasm)
}

fn call_qrace_convert_qasm2(qasm: Option<String>) -> Result<Option<String>> {
    let arena = &mut Arena::default();
    let qasm_native = arena.text(&qasm)?;
    let mut converted_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_convert_qasm2(qasm_native, &mut converted_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let converted_read = unsafe { take_text(converted_native) };
    Ok(converted_read)
}

#[napi(js_name = "qraceCountsFromList")]
pub fn qrace_counts_from_list(keys: Vec<Option<String>>, values: Vec<BigInt>) -> Result<NativeHandle> {
    call_qrace_counts_from_list(keys, values)
}

fn call_qrace_counts_from_list(keys: Vec<Option<String>>, values: Vec<BigInt>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let mut keys_native = Vec::new();
    for item in &keys {
        keys_native.push(arena.text(item)?);
    }
    let keys_native = arena.array(keys_native);
    let key_count_native = get_length("key_count", &[keys.len()])?;
    let mut values_native = Vec::new();
    for item in &values {
        values_native.push(to_u64("values", item)?);
    }
    let values_native = arena.array(values_native);
    let value_count_native = get_length("value_count", &[values.len()])?;
    let mut counts_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_counts_from_list(keys_native, key_count_native, values_native, value_count_native, &mut counts_native) };
    check(status)?;
    let counts_read = make_handle(counts_native, library::qrace_counts_free, "QraceCounts", true, None);
    Ok(counts_read)
}

#[napi(js_name = "qraceCountsGet")]
pub fn qrace_counts_get(counts: Option<&NativeHandle>, index: f64) -> Result<QraceCount> {
    let counts = share(counts);
    call_qrace_counts_get(counts, index, false)
}

fn call_qrace_counts_get(counts: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceCount> {
    let holds = Holds::new(&[(&counts, "QraceCounts")], is_waiting)?;
    let counts_native = holds.get_pointer(&counts);
    let index_native = to_usize("index", index)?;
    let mut entry_native: QraceCountNative = QraceCountNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_counts_get(counts_native, index_native, &mut entry_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let entry_read = unsafe { QraceCount::from_native(&entry_native)? };
    Ok(entry_read)
}

#[napi(js_name = "qraceCountsGetCount")]
pub fn qrace_counts_get_count(counts: Option<&NativeHandle>) -> Result<f64> {
    let counts = share(counts);
    call_qrace_counts_get_count(counts, false)
}

fn call_qrace_counts_get_count(counts: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&counts, "QraceCounts")], is_waiting)?;
    let counts_native = holds.get_pointer(&counts);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_counts_get_count(counts_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceDraw")]
pub fn qrace_draw(circuit: Option<&NativeHandle>, options: Option<&NativeHandle>) -> Result<Option<String>> {
    let circuit = share(circuit);
    let options = share(options);
    call_qrace_draw(circuit, options, false)
}

fn call_qrace_draw(circuit: Option<Arc<Handle>>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&options, "QraceDrawOptions")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let options_native = holds.get_pointer(&options);
    let mut drawing_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_draw(circuit_native, options_native, &mut drawing_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let drawing_read = unsafe { take_text(drawing_native) };
    Ok(drawing_read)
}

#[napi(js_name = "qraceDrawHistogramOfRunsSvg")]
pub fn qrace_draw_histogram_of_runs_svg(runs: Option<&NativeHandle>, options: Option<&NativeHandle>) -> Result<Option<String>> {
    let runs = share(runs);
    let options = share(options);
    call_qrace_draw_histogram_of_runs_svg(runs, options, false)
}

fn call_qrace_draw_histogram_of_runs_svg(runs: Option<Arc<Handle>>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&runs, "QraceHistogramRuns"), (&options, "QraceHistogramOptions")], is_waiting)?;
    let runs_native = holds.get_pointer(&runs);
    let options_native = holds.get_pointer(&options);
    let mut svg_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_draw_histogram_of_runs_svg(runs_native, options_native, &mut svg_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let svg_read = unsafe { take_text(svg_native) };
    Ok(svg_read)
}

#[napi(js_name = "qraceDrawHistogramSvg")]
pub fn qrace_draw_histogram_svg(counts: Option<&NativeHandle>, options: Option<&NativeHandle>) -> Result<Option<String>> {
    let counts = share(counts);
    let options = share(options);
    call_qrace_draw_histogram_svg(counts, options, false)
}

fn call_qrace_draw_histogram_svg(counts: Option<Arc<Handle>>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&counts, "QraceCounts"), (&options, "QraceHistogramOptions")], is_waiting)?;
    let counts_native = holds.get_pointer(&counts);
    let options_native = holds.get_pointer(&options);
    let mut svg_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_draw_histogram_svg(counts_native, options_native, &mut svg_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let svg_read = unsafe { take_text(svg_native) };
    Ok(svg_read)
}

#[napi(js_name = "qraceDrawLatex")]
pub fn qrace_draw_latex(circuit: Option<&NativeHandle>, options: Option<&NativeHandle>) -> Result<Option<String>> {
    let circuit = share(circuit);
    let options = share(options);
    call_qrace_draw_latex(circuit, options, false)
}

fn call_qrace_draw_latex(circuit: Option<Arc<Handle>>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&options, "QraceLatexOptions")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let options_native = holds.get_pointer(&options);
    let mut latex_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_draw_latex(circuit_native, options_native, &mut latex_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let latex_read = unsafe { take_text(latex_native) };
    Ok(latex_read)
}

#[napi(js_name = "qraceDrawOptionsNew")]
pub fn qrace_draw_options_new() -> Result<NativeHandle> {
    call_qrace_draw_options_new()
}

fn call_qrace_draw_options_new() -> Result<NativeHandle> {
    let mut options_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_draw_options_new(&mut options_native) };
    check(status)?;
    let options_read = make_handle(options_native, library::qrace_draw_options_free, "QraceDrawOptions", false, None);
    Ok(options_read)
}

#[napi(js_name = "qraceDrawOptionsSetFold")]
pub fn qrace_draw_options_set_fold(options: Option<&NativeHandle>, fold: f64) -> Result<()> {
    let options = share(options);
    call_qrace_draw_options_set_fold(options, fold, false)
}

fn call_qrace_draw_options_set_fold(options: Option<Arc<Handle>>, fold: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceDrawOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let fold_native = to_i32("fold", fold)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_draw_options_set_fold(options_native, fold_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceDrawSvg")]
pub fn qrace_draw_svg(circuit: Option<&NativeHandle>, options: Option<&NativeHandle>) -> Result<Option<String>> {
    let circuit = share(circuit);
    let options = share(options);
    call_qrace_draw_svg(circuit, options, false)
}

fn call_qrace_draw_svg(circuit: Option<Arc<Handle>>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&options, "QraceSvgOptions")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let options_native = holds.get_pointer(&options);
    let mut svg_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_draw_svg(circuit_native, options_native, &mut svg_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let svg_read = unsafe { take_text(svg_native) };
    Ok(svg_read)
}

#[napi(js_name = "qraceEfficientSu2")]
pub fn qrace_efficient_su2(num_qubits: f64, entanglement: f64, reps: f64) -> Result<NativeHandle> {
    call_qrace_efficient_su2(num_qubits, entanglement, reps)
}

fn call_qrace_efficient_su2(num_qubits: f64, entanglement: f64, reps: f64) -> Result<NativeHandle> {
    let num_qubits_native = to_usize("num_qubits", num_qubits)?;
    let entanglement_native = check_enum("QraceEntanglement", &QRACE_ENTANGLEMENT_VALUES, entanglement)?;
    let reps_native = to_usize("reps", reps)?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_efficient_su2(num_qubits_native, entanglement_native, reps_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceEstimateExpectationValue")]
pub fn qrace_estimate_expectation_value<'env>(env: &'env Env, circuit: Option<&NativeHandle>, observable: Option<&NativeHandle>, options: Option<&NativeHandle>) -> Result<Object<'env>> {
    let circuit = share(circuit);
    let observable = share(observable);
    let options = share(options);
    let handles = vec![circuit.clone(), observable.clone(), options.clone()];
    LongCall::start(env, handles, move || call_qrace_estimate_expectation_value(circuit, observable, options, true))
}

fn call_qrace_estimate_expectation_value(circuit: Option<Arc<Handle>>, observable: Option<Arc<Handle>>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&observable, "QraceSparsePauliOp"), (&options, "QraceSimulationOptions")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let observable_native = holds.get_pointer(&observable);
    let options_native = holds.get_pointer(&options);
    let mut value_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_estimate_expectation_value(circuit_native, observable_native, options_native, &mut value_native) };
    check(status)?;
    let value_read = value_native;
    Ok(value_read)
}

#[napi(js_name = "qraceFittedCircuitGetCircuit")]
pub fn qrace_fitted_circuit_get_circuit(fitted: Option<&NativeHandle>) -> Result<NativeHandle> {
    let fitted = share(fitted);
    call_qrace_fitted_circuit_get_circuit(fitted, false)
}

fn call_qrace_fitted_circuit_get_circuit(fitted: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&fitted, "QraceFittedCircuit")], is_waiting)?;
    let fitted_native = holds.get_pointer(&fitted);
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_fitted_circuit_get_circuit(fitted_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceFittedCircuitGetFinalLayout")]
pub fn qrace_fitted_circuit_get_final_layout(fitted: Option<&NativeHandle>) -> Result<Vec<f64>> {
    let fitted = share(fitted);
    call_qrace_fitted_circuit_get_final_layout(fitted, false)
}

fn call_qrace_fitted_circuit_get_final_layout(fitted: Option<Arc<Handle>>, is_waiting: bool) -> Result<Vec<f64>> {
    let holds = Holds::new(&[(&fitted, "QraceFittedCircuit")], is_waiting)?;
    let fitted_native = holds.get_pointer(&fitted);
    let mut qubits_native: *const usize = ptr::null();
    let mut qubit_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_fitted_circuit_get_final_layout(fitted_native, &mut qubits_native, &mut qubit_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let qubits_read_native = unsafe { read_array(qubits_native, qubit_count_native) };
    let mut qubits_read = Vec::new();
    for item in &qubits_read_native {
        let read = from_usize(*item);
        qubits_read.push(read);
    }
    Ok(qubits_read)
}

#[napi(js_name = "qraceFittedCircuitGetInitialLayout")]
pub fn qrace_fitted_circuit_get_initial_layout(fitted: Option<&NativeHandle>) -> Result<Vec<f64>> {
    let fitted = share(fitted);
    call_qrace_fitted_circuit_get_initial_layout(fitted, false)
}

fn call_qrace_fitted_circuit_get_initial_layout(fitted: Option<Arc<Handle>>, is_waiting: bool) -> Result<Vec<f64>> {
    let holds = Holds::new(&[(&fitted, "QraceFittedCircuit")], is_waiting)?;
    let fitted_native = holds.get_pointer(&fitted);
    let mut qubits_native: *const usize = ptr::null();
    let mut qubit_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_fitted_circuit_get_initial_layout(fitted_native, &mut qubits_native, &mut qubit_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let qubits_read_native = unsafe { read_array(qubits_native, qubit_count_native) };
    let mut qubits_read = Vec::new();
    for item in &qubits_read_native {
        let read = from_usize(*item);
        qubits_read.push(read);
    }
    Ok(qubits_read)
}

#[napi(js_name = "qraceFormatQasm")]
pub fn qrace_format_qasm(qasm: Option<String>) -> Result<Option<String>> {
    call_qrace_format_qasm(qasm)
}

fn call_qrace_format_qasm(qasm: Option<String>) -> Result<Option<String>> {
    let arena = &mut Arena::default();
    let qasm_native = arena.text(&qasm)?;
    let mut formatted_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_format_qasm(qasm_native, &mut formatted_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let formatted_read = unsafe { take_text(formatted_native) };
    Ok(formatted_read)
}

#[napi(js_name = "qraceGetCountsOfShots")]
pub fn qrace_get_counts_of_shots(circuit: Option<&NativeHandle>, measured: Option<&NativeHandle>) -> Result<NativeHandle> {
    let circuit = share(circuit);
    let measured = share(measured);
    call_qrace_get_counts_of_shots(circuit, measured, false)
}

fn call_qrace_get_counts_of_shots(circuit: Option<Arc<Handle>>, measured: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&measured, "QraceMeasuredBits")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let measured_native = holds.get_pointer(&measured);
    let mut counts_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_get_counts_of_shots(circuit_native, measured_native, &mut counts_native) };
    check(status)?;
    let counts_read = make_handle(counts_native, library::qrace_counts_free, "QraceCounts", true, None);
    Ok(counts_read)
}

#[napi(js_name = "qraceGetExpectationValue")]
pub fn qrace_get_expectation_value<'env>(env: &'env Env, circuit: Option<&NativeHandle>, observable: Option<&NativeHandle>) -> Result<Object<'env>> {
    let circuit = share(circuit);
    let observable = share(observable);
    let handles = vec![circuit.clone(), observable.clone()];
    LongCall::start(env, handles, move || call_qrace_get_expectation_value(circuit, observable, true))
}

fn call_qrace_get_expectation_value(circuit: Option<Arc<Handle>>, observable: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&observable, "QraceSparsePauliOp")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let observable_native = holds.get_pointer(&observable);
    let mut value_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_get_expectation_value(circuit_native, observable_native, &mut value_native) };
    check(status)?;
    let value_read = value_native;
    Ok(value_read)
}

#[napi(js_name = "qraceGetExpectationValueOfCounts")]
pub fn qrace_get_expectation_value_of_counts(counts: Option<&NativeHandle>, observable: Option<&NativeHandle>) -> Result<f64> {
    let counts = share(counts);
    let observable = share(observable);
    call_qrace_get_expectation_value_of_counts(counts, observable, false)
}

fn call_qrace_get_expectation_value_of_counts(counts: Option<Arc<Handle>>, observable: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&counts, "QraceCounts"), (&observable, "QraceSparsePauliOp")], is_waiting)?;
    let counts_native = holds.get_pointer(&counts);
    let observable_native = holds.get_pointer(&observable);
    let mut value_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_get_expectation_value_of_counts(counts_native, observable_native, &mut value_native) };
    check(status)?;
    let value_read = value_native;
    Ok(value_read)
}

#[napi(js_name = "qraceGetGradient")]
pub fn qrace_get_gradient<'env>(env: &'env Env, circuit: Option<&NativeHandle>, names: Vec<Option<String>>, values: Vec<f64>, observable: Option<&NativeHandle>) -> Result<Object<'env>> {
    let circuit = share(circuit);
    let observable = share(observable);
    let handles = vec![circuit.clone(), observable.clone()];
    LongCall::start(env, handles, move || call_qrace_get_gradient(circuit, names, values, observable, true))
}

fn call_qrace_get_gradient(circuit: Option<Arc<Handle>>, names: Vec<Option<String>>, values: Vec<f64>, observable: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&observable, "QraceSparsePauliOp")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut names_native = Vec::new();
    for item in &names {
        names_native.push(arena.text(item)?);
    }
    let names_native = arena.array(names_native);
    let name_count_native = get_length("name_count", &[names.len()])?;
    let mut values_native = Vec::new();
    for item in &values {
        values_native.push(*item);
    }
    let values_native = arena.array(values_native);
    let value_count_native = get_length("value_count", &[values.len()])?;
    let observable_native = holds.get_pointer(&observable);
    let mut gradient_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_get_gradient(circuit_native, names_native, name_count_native, values_native, value_count_native, observable_native, &mut gradient_native) };
    check(status)?;
    let gradient_read = make_handle(gradient_native, library::qrace_gradient_free, "QraceGradient", true, None);
    Ok(gradient_read)
}

#[napi(js_name = "qraceGetStatevector")]
pub fn qrace_get_statevector<'env>(env: &'env Env, circuit: Option<&NativeHandle>) -> Result<Object<'env>> {
    let circuit = share(circuit);
    let handles = vec![circuit.clone()];
    LongCall::start(env, handles, move || call_qrace_get_statevector(circuit, true))
}

fn call_qrace_get_statevector(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut statevector_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_get_statevector(circuit_native, &mut statevector_native) };
    check(status)?;
    let statevector_read = make_handle(statevector_native, library::qrace_statevector_free, "QraceStatevector", true, Some(library::qrace_statevector_get_memory_size));
    Ok(statevector_read)
}

#[napi(js_name = "qraceGetVersion")]
pub fn qrace_get_version() -> Result<Option<String>> {
    call_qrace_get_version()
}

fn call_qrace_get_version() -> Result<Option<String>> {
    let mut version_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_get_version(&mut version_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let version_read = unsafe { take_text(version_native) };
    Ok(version_read)
}

#[napi(js_name = "qraceGradientGetValues")]
pub fn qrace_gradient_get_values(gradient: Option<&NativeHandle>) -> Result<Floats> {
    let gradient = share(gradient);
    call_qrace_gradient_get_values(gradient, false)
}

fn call_qrace_gradient_get_values(gradient: Option<Arc<Handle>>, is_waiting: bool) -> Result<Floats> {
    let holds = Holds::new(&[(&gradient, "QraceGradient")], is_waiting)?;
    let gradient_native = holds.get_pointer(&gradient);
    let mut values_native: *const f64 = ptr::null();
    let mut value_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_gradient_get_values(gradient_native, &mut values_native, &mut value_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let values_read = Floats(unsafe { read_array(values_native, value_count_native) });
    Ok(values_read)
}

#[napi(js_name = "qraceGroverOperator")]
pub fn qrace_grover_operator(oracle: Option<&NativeHandle>, state_preparation: Option<&NativeHandle>) -> Result<NativeHandle> {
    let oracle = share(oracle);
    let state_preparation = share(state_preparation);
    call_qrace_grover_operator(oracle, state_preparation, false)
}

fn call_qrace_grover_operator(oracle: Option<Arc<Handle>>, state_preparation: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&oracle, "QraceQuantumCircuit"), (&state_preparation, "QraceQuantumCircuit")], is_waiting)?;
    let oracle_native = holds.get_pointer(&oracle);
    let state_preparation_native = holds.get_pointer(&state_preparation);
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_grover_operator(oracle_native, state_preparation_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceGroverOracle")]
pub fn qrace_grover_oracle(marked_states: Vec<Option<String>>) -> Result<NativeHandle> {
    call_qrace_grover_oracle(marked_states)
}

fn call_qrace_grover_oracle(marked_states: Vec<Option<String>>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let mut marked_states_native = Vec::new();
    for item in &marked_states {
        marked_states_native.push(arena.text(item)?);
    }
    let marked_states_native = arena.array(marked_states_native);
    let marked_state_count_native = get_length("marked_state_count", &[marked_states.len()])?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_grover_oracle(marked_states_native, marked_state_count_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceHistogramOptionsNew")]
pub fn qrace_histogram_options_new() -> Result<NativeHandle> {
    call_qrace_histogram_options_new()
}

fn call_qrace_histogram_options_new() -> Result<NativeHandle> {
    let mut options_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_histogram_options_new(&mut options_native) };
    check(status)?;
    let options_read = make_handle(options_native, library::qrace_histogram_options_free, "QraceHistogramOptions", false, None);
    Ok(options_read)
}

#[napi(js_name = "qraceHistogramOptionsSetScale")]
pub fn qrace_histogram_options_set_scale(options: Option<&NativeHandle>, scale: f64) -> Result<()> {
    let options = share(options);
    call_qrace_histogram_options_set_scale(options, scale, false)
}

fn call_qrace_histogram_options_set_scale(options: Option<Arc<Handle>>, scale: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceHistogramOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let scale_native = scale;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_histogram_options_set_scale(options_native, scale_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceHistogramOptionsSetShouldShowProbabilities")]
pub fn qrace_histogram_options_set_should_show_probabilities(options: Option<&NativeHandle>, should_show_probabilities: bool) -> Result<()> {
    let options = share(options);
    call_qrace_histogram_options_set_should_show_probabilities(options, should_show_probabilities, false)
}

fn call_qrace_histogram_options_set_should_show_probabilities(options: Option<Arc<Handle>>, should_show_probabilities: bool, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceHistogramOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let should_show_probabilities_native = should_show_probabilities;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_histogram_options_set_should_show_probabilities(options_native, should_show_probabilities_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceHistogramOptionsSetTheme")]
pub fn qrace_histogram_options_set_theme(options: Option<&NativeHandle>, theme: f64) -> Result<()> {
    let options = share(options);
    call_qrace_histogram_options_set_theme(options, theme, false)
}

fn call_qrace_histogram_options_set_theme(options: Option<Arc<Handle>>, theme: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceHistogramOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let theme_native = check_enum("QraceTheme", &QRACE_THEME_VALUES, theme)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_histogram_options_set_theme(options_native, theme_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceHistogramRunsAdd")]
pub fn qrace_histogram_runs_add(runs: Option<&NativeHandle>, name: Option<String>, counts: Option<&NativeHandle>) -> Result<()> {
    let runs = share(runs);
    let counts = share(counts);
    call_qrace_histogram_runs_add(runs, name, counts, false)
}

fn call_qrace_histogram_runs_add(runs: Option<Arc<Handle>>, name: Option<String>, counts: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&runs, "QraceHistogramRuns"), (&counts, "QraceCounts")], is_waiting)?;
    let runs_native = holds.get_pointer(&runs);
    let name_native = arena.text(&name)?;
    let counts_native = holds.get_pointer(&counts);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_histogram_runs_add(runs_native, name_native, counts_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceHistogramRunsNew")]
pub fn qrace_histogram_runs_new() -> Result<NativeHandle> {
    call_qrace_histogram_runs_new()
}

fn call_qrace_histogram_runs_new() -> Result<NativeHandle> {
    let mut runs_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_histogram_runs_new(&mut runs_native) };
    check(status)?;
    let runs_read = make_handle(runs_native, library::qrace_histogram_runs_free, "QraceHistogramRuns", false, None);
    Ok(runs_read)
}

#[napi(js_name = "qraceInstructionsGetClbits")]
pub fn qrace_instructions_get_clbits(instructions: Option<&NativeHandle>, index: f64) -> Result<Vec<f64>> {
    let instructions = share(instructions);
    call_qrace_instructions_get_clbits(instructions, index, false)
}

fn call_qrace_instructions_get_clbits(instructions: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Vec<f64>> {
    let holds = Holds::new(&[(&instructions, "QraceInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let index_native = to_usize("index", index)?;
    let mut clbits_native: *const usize = ptr::null();
    let mut clbit_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_instructions_get_clbits(instructions_native, index_native, &mut clbits_native, &mut clbit_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let clbits_read_native = unsafe { read_array(clbits_native, clbit_count_native) };
    let mut clbits_read = Vec::new();
    for item in &clbits_read_native {
        let read = from_usize(*item);
        clbits_read.push(read);
    }
    Ok(clbits_read)
}

#[napi(js_name = "qraceInstructionsGetConditionClbits")]
pub fn qrace_instructions_get_condition_clbits(instructions: Option<&NativeHandle>, index: f64) -> Result<Vec<f64>> {
    let instructions = share(instructions);
    call_qrace_instructions_get_condition_clbits(instructions, index, false)
}

fn call_qrace_instructions_get_condition_clbits(instructions: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Vec<f64>> {
    let holds = Holds::new(&[(&instructions, "QraceInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let index_native = to_usize("index", index)?;
    let mut clbits_native: *const usize = ptr::null();
    let mut clbit_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_instructions_get_condition_clbits(instructions_native, index_native, &mut clbits_native, &mut clbit_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let clbits_read_native = unsafe { read_array(clbits_native, clbit_count_native) };
    let mut clbits_read = Vec::new();
    for item in &clbits_read_native {
        let read = from_usize(*item);
        clbits_read.push(read);
    }
    Ok(clbits_read)
}

#[napi(js_name = "qraceInstructionsGetConditionValues")]
pub fn qrace_instructions_get_condition_values(instructions: Option<&NativeHandle>, index: f64) -> Result<Vec<BigInt>> {
    let instructions = share(instructions);
    call_qrace_instructions_get_condition_values(instructions, index, false)
}

fn call_qrace_instructions_get_condition_values(instructions: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Vec<BigInt>> {
    let holds = Holds::new(&[(&instructions, "QraceInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let index_native = to_usize("index", index)?;
    let mut values_native: *const u64 = ptr::null();
    let mut value_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_instructions_get_condition_values(instructions_native, index_native, &mut values_native, &mut value_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let values_read_native = unsafe { read_array(values_native, value_count_native) };
    let mut values_read = Vec::new();
    for item in &values_read_native {
        let read = BigInt::from(*item);
        values_read.push(read);
    }
    Ok(values_read)
}

#[napi(js_name = "qraceInstructionsGetCount")]
pub fn qrace_instructions_get_count(instructions: Option<&NativeHandle>) -> Result<f64> {
    let instructions = share(instructions);
    call_qrace_instructions_get_count(instructions, false)
}

fn call_qrace_instructions_get_count(instructions: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&instructions, "QraceInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_instructions_get_count(instructions_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceInstructionsGetElseBlock")]
pub fn qrace_instructions_get_else_block(instructions: Option<&NativeHandle>, index: f64) -> Result<NativeHandle> {
    let instructions = share(instructions);
    call_qrace_instructions_get_else_block(instructions, index, false)
}

fn call_qrace_instructions_get_else_block(instructions: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&instructions, "QraceInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let index_native = to_usize("index", index)?;
    let mut block_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_instructions_get_else_block(instructions_native, index_native, &mut block_native) };
    check(status)?;
    let block_read = make_handle(block_native, library::qrace_instructions_free, "QraceInstructions", false, None);
    Ok(block_read)
}

#[napi(js_name = "qraceInstructionsGetIfBlock")]
pub fn qrace_instructions_get_if_block(instructions: Option<&NativeHandle>, index: f64) -> Result<NativeHandle> {
    let instructions = share(instructions);
    call_qrace_instructions_get_if_block(instructions, index, false)
}

fn call_qrace_instructions_get_if_block(instructions: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&instructions, "QraceInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let index_native = to_usize("index", index)?;
    let mut block_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_instructions_get_if_block(instructions_native, index_native, &mut block_native) };
    check(status)?;
    let block_read = make_handle(block_native, library::qrace_instructions_free, "QraceInstructions", false, None);
    Ok(block_read)
}

#[napi(js_name = "qraceInstructionsGetName")]
pub fn qrace_instructions_get_name(instructions: Option<&NativeHandle>, index: f64) -> Result<Option<String>> {
    let instructions = share(instructions);
    call_qrace_instructions_get_name(instructions, index, false)
}

fn call_qrace_instructions_get_name(instructions: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&instructions, "QraceInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let index_native = to_usize("index", index)?;
    let mut name_native: *const c_char = ptr::null();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_instructions_get_name(instructions_native, index_native, &mut name_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let name_read = unsafe { read_text(name_native) };
    Ok(name_read)
}

#[napi(js_name = "qraceInstructionsGetParams")]
pub fn qrace_instructions_get_params(instructions: Option<&NativeHandle>, index: f64) -> Result<Floats> {
    let instructions = share(instructions);
    call_qrace_instructions_get_params(instructions, index, false)
}

fn call_qrace_instructions_get_params(instructions: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Floats> {
    let holds = Holds::new(&[(&instructions, "QraceInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let index_native = to_usize("index", index)?;
    let mut params_native: *const f64 = ptr::null();
    let mut param_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_instructions_get_params(instructions_native, index_native, &mut params_native, &mut param_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let params_read = Floats(unsafe { read_array(params_native, param_count_native) });
    Ok(params_read)
}

#[napi(js_name = "qraceInstructionsGetQubits")]
pub fn qrace_instructions_get_qubits(instructions: Option<&NativeHandle>, index: f64) -> Result<Vec<f64>> {
    let instructions = share(instructions);
    call_qrace_instructions_get_qubits(instructions, index, false)
}

fn call_qrace_instructions_get_qubits(instructions: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Vec<f64>> {
    let holds = Holds::new(&[(&instructions, "QraceInstructions")], is_waiting)?;
    let instructions_native = holds.get_pointer(&instructions);
    let index_native = to_usize("index", index)?;
    let mut qubits_native: *const usize = ptr::null();
    let mut qubit_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_instructions_get_qubits(instructions_native, index_native, &mut qubits_native, &mut qubit_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let qubits_read_native = unsafe { read_array(qubits_native, qubit_count_native) };
    let mut qubits_read = Vec::new();
    for item in &qubits_read_native {
        let read = from_usize(*item);
        qubits_read.push(read);
    }
    Ok(qubits_read)
}

#[napi(js_name = "qraceJobCancel")]
pub fn qrace_job_cancel<'env>(env: &'env Env, job: Option<&NativeHandle>) -> Result<Object<'env>> {
    let job = share(job);
    let handles = vec![job.clone()];
    LongCall::start(env, handles, move || call_qrace_job_cancel(job, true))
}

fn call_qrace_job_cancel(job: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&job, "QraceJob")], is_waiting)?;
    let job_native = holds.get_pointer(&job);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_cancel(job_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceJobDataGetInfo")]
pub fn qrace_job_data_get_info(data: Option<&NativeHandle>) -> Result<QraceJobDataInfo> {
    let data = share(data);
    call_qrace_job_data_get_info(data, false)
}

fn call_qrace_job_data_get_info(data: Option<Arc<Handle>>, is_waiting: bool) -> Result<QraceJobDataInfo> {
    let holds = Holds::new(&[(&data, "QraceJobData")], is_waiting)?;
    let data_native = holds.get_pointer(&data);
    let mut info_native: QraceJobDataInfoNative = QraceJobDataInfoNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_data_get_info(data_native, &mut info_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let info_read = unsafe { QraceJobDataInfo::from_native(&info_native)? };
    Ok(info_read)
}

#[napi(js_name = "qraceJobDataGetMeasurement")]
pub fn qrace_job_data_get_measurement(data: Option<&NativeHandle>, index: f64) -> Result<QraceMeasurement> {
    let data = share(data);
    call_qrace_job_data_get_measurement(data, index, false)
}

fn call_qrace_job_data_get_measurement(data: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceMeasurement> {
    let holds = Holds::new(&[(&data, "QraceJobData")], is_waiting)?;
    let data_native = holds.get_pointer(&data);
    let index_native = to_usize("index", index)?;
    let mut measurement_native: QraceMeasurementNative = QraceMeasurementNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_data_get_measurement(data_native, index_native, &mut measurement_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let measurement_read = unsafe { QraceMeasurement::from_native(&measurement_native)? };
    Ok(measurement_read)
}

#[napi(js_name = "qraceJobDataGetPoints")]
pub fn qrace_job_data_get_points(data: Option<&NativeHandle>, index: f64) -> Result<Vec<QraceComplex>> {
    let data = share(data);
    call_qrace_job_data_get_points(data, index, false)
}

fn call_qrace_job_data_get_points(data: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Vec<QraceComplex>> {
    let holds = Holds::new(&[(&data, "QraceJobData")], is_waiting)?;
    let data_native = holds.get_pointer(&data);
    let index_native = to_usize("index", index)?;
    let mut points_native: *const QraceComplexNative = ptr::null();
    let mut point_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_data_get_points(data_native, index_native, &mut points_native, &mut point_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let points_read_native = unsafe { read_array(points_native, point_count_native) };
    let mut points_read = Vec::new();
    for item in &points_read_native {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let read = unsafe { QraceComplex::from_native(item)? };
        points_read.push(read);
    }
    Ok(points_read)
}

#[napi(js_name = "qraceJobDataRead")]
pub fn qrace_job_data_read<'env>(env: &'env Env, path: Option<String>) -> Result<Object<'env>> {
    let handles = vec![];
    LongCall::start(env, handles, move || call_qrace_job_data_read(path))
}

fn call_qrace_job_data_read(path: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let path_native = arena.text(&path)?;
    let mut data_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_data_read(path_native, &mut data_native) };
    check(status)?;
    let data_read = make_handle(data_native, library::qrace_job_data_free, "QraceJobData", true, None);
    Ok(data_read)
}

#[napi(js_name = "qraceJobGetData")]
pub fn qrace_job_get_data<'env>(env: &'env Env, job: Option<&NativeHandle>) -> Result<Object<'env>> {
    let job = share(job);
    let handles = vec![job.clone()];
    LongCall::start(env, handles, move || call_qrace_job_get_data(job, true))
}

fn call_qrace_job_get_data(job: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&job, "QraceJob")], is_waiting)?;
    let job_native = holds.get_pointer(&job);
    let mut data_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_get_data(job_native, &mut data_native) };
    check(status)?;
    let data_read = make_handle(data_native, library::qrace_job_data_free, "QraceJobData", true, None);
    Ok(data_read)
}

#[napi(js_name = "qraceJobGetId")]
pub fn qrace_job_get_id(job: Option<&NativeHandle>) -> Result<Option<String>> {
    let job = share(job);
    call_qrace_job_get_id(job, false)
}

fn call_qrace_job_get_id(job: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&job, "QraceJob")], is_waiting)?;
    let job_native = holds.get_pointer(&job);
    let mut job_id_native: *const c_char = ptr::null();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_get_id(job_native, &mut job_id_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let job_id_read = unsafe { read_text(job_id_native) };
    Ok(job_id_read)
}

#[napi(js_name = "qraceJobGetResult")]
pub fn qrace_job_get_result<'env>(env: &'env Env, job: Option<&NativeHandle>) -> Result<Object<'env>> {
    let job = share(job);
    let handles = vec![job.clone()];
    LongCall::start(env, handles, move || call_qrace_job_get_result(job, true))
}

fn call_qrace_job_get_result(job: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&job, "QraceJob")], is_waiting)?;
    let job_native = holds.get_pointer(&job);
    let mut result_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_get_result(job_native, &mut result_native) };
    check(status)?;
    let result_read = make_handle(result_native, library::qrace_job_result_free, "QraceJobResult", true, None);
    Ok(result_read)
}

#[napi(js_name = "qraceJobGetStatus")]
pub fn qrace_job_get_status<'env>(env: &'env Env, job: Option<&NativeHandle>) -> Result<Object<'env>> {
    let job = share(job);
    let handles = vec![job.clone()];
    LongCall::start(env, handles, move || call_qrace_job_get_status(job, true))
}

fn call_qrace_job_get_status(job: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&job, "QraceJob")], is_waiting)?;
    let job_native = holds.get_pointer(&job);
    let mut job_status_native: i32 = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_get_status(job_native, &mut job_status_native) };
    check(status)?;
    let job_status_read = f64::from(job_status_native);
    Ok(job_status_read)
}

#[napi(js_name = "qraceJobResultGetCircuitCount")]
pub fn qrace_job_result_get_circuit_count(result: Option<&NativeHandle>) -> Result<f64> {
    let result = share(result);
    call_qrace_job_result_get_circuit_count(result, false)
}

fn call_qrace_job_result_get_circuit_count(result: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&result, "QraceJobResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_result_get_circuit_count(result_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceJobResultGetCounts")]
pub fn qrace_job_result_get_counts(result: Option<&NativeHandle>, index: f64) -> Result<NativeHandle> {
    let result = share(result);
    call_qrace_job_result_get_counts(result, index, false)
}

fn call_qrace_job_result_get_counts(result: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&result, "QraceJobResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let index_native = to_usize("index", index)?;
    let mut counts_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_result_get_counts(result_native, index_native, &mut counts_native) };
    check(status)?;
    let counts_read = make_handle(counts_native, library::qrace_counts_free, "QraceCounts", true, None);
    Ok(counts_read)
}

#[napi(js_name = "qraceJobResultGetMeasLevel")]
pub fn qrace_job_result_get_meas_level(result: Option<&NativeHandle>) -> Result<f64> {
    let result = share(result);
    call_qrace_job_result_get_meas_level(result, false)
}

fn call_qrace_job_result_get_meas_level(result: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&result, "QraceJobResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let mut meas_level_native: i32 = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_result_get_meas_level(result_native, &mut meas_level_native) };
    check(status)?;
    let meas_level_read = f64::from(meas_level_native);
    Ok(meas_level_read)
}

#[napi(js_name = "qraceJobResultGetMeasuredBitCount")]
pub fn qrace_job_result_get_measured_bit_count(result: Option<&NativeHandle>, index: f64) -> Result<f64> {
    let result = share(result);
    call_qrace_job_result_get_measured_bit_count(result, index, false)
}

fn call_qrace_job_result_get_measured_bit_count(result: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&result, "QraceJobResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let index_native = to_usize("index", index)?;
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_result_get_measured_bit_count(result_native, index_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceJobResultGetMemory")]
pub fn qrace_job_result_get_memory(result: Option<&NativeHandle>, index: f64) -> Result<Option<String>> {
    let result = share(result);
    call_qrace_job_result_get_memory(result, index, false)
}

fn call_qrace_job_result_get_memory(result: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&result, "QraceJobResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let index_native = to_usize("index", index)?;
    let mut memory_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_result_get_memory(result_native, index_native, &mut memory_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let memory_read = unsafe { take_text(memory_native) };
    Ok(memory_read)
}

#[napi(js_name = "qraceJobResultGetPoints")]
pub fn qrace_job_result_get_points(result: Option<&NativeHandle>, index: f64, measured_bit: f64) -> Result<Vec<QraceComplex>> {
    let result = share(result);
    call_qrace_job_result_get_points(result, index, measured_bit, false)
}

fn call_qrace_job_result_get_points(result: Option<Arc<Handle>>, index: f64, measured_bit: f64, is_waiting: bool) -> Result<Vec<QraceComplex>> {
    let holds = Holds::new(&[(&result, "QraceJobResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let index_native = to_usize("index", index)?;
    let measured_bit_native = to_usize("measured_bit", measured_bit)?;
    let mut points_native: *const QraceComplexNative = ptr::null();
    let mut point_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_result_get_points(result_native, index_native, measured_bit_native, &mut points_native, &mut point_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let points_read_native = unsafe { read_array(points_native, point_count_native) };
    let mut points_read = Vec::new();
    for item in &points_read_native {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let read = unsafe { QraceComplex::from_native(item)? };
        points_read.push(read);
    }
    Ok(points_read)
}

#[napi(js_name = "qraceJobResultGetShots")]
pub fn qrace_job_result_get_shots(result: Option<&NativeHandle>) -> Result<BigInt> {
    let result = share(result);
    call_qrace_job_result_get_shots(result, false)
}

fn call_qrace_job_result_get_shots(result: Option<Arc<Handle>>, is_waiting: bool) -> Result<BigInt> {
    let holds = Holds::new(&[(&result, "QraceJobResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let mut shots_native: u64 = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_result_get_shots(result_native, &mut shots_native) };
    check(status)?;
    let shots_read = BigInt::from(shots_native);
    Ok(shots_read)
}

#[napi(js_name = "qraceJobSaveData")]
pub fn qrace_job_save_data<'env>(env: &'env Env, job: Option<&NativeHandle>, path: Option<String>) -> Result<Object<'env>> {
    let job = share(job);
    let handles = vec![job.clone()];
    LongCall::start(env, handles, move || call_qrace_job_save_data(job, path, true))
}

fn call_qrace_job_save_data(job: Option<Arc<Handle>>, path: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&job, "QraceJob")], is_waiting)?;
    let job_native = holds.get_pointer(&job);
    let path_native = arena.text(&path)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_save_data(job_native, path_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceJobWait")]
pub fn qrace_job_wait<'env>(env: &'env Env, job: Option<&NativeHandle>, timeout: f64) -> Result<Object<'env>> {
    let job = share(job);
    let handles = vec![job.clone()];
    LongCall::start(env, handles, move || call_qrace_job_wait(job, timeout, true))
}

fn call_qrace_job_wait(job: Option<Arc<Handle>>, timeout: f64, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&job, "QraceJob")], is_waiting)?;
    let job_native = holds.get_pointer(&job);
    let timeout_native = timeout;
    let mut job_status_native: i32 = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_job_wait(job_native, timeout_native, &mut job_status_native) };
    check(status)?;
    let job_status_read = f64::from(job_status_native);
    Ok(job_status_read)
}

#[napi(js_name = "qraceLatexOptionsNew")]
pub fn qrace_latex_options_new() -> Result<NativeHandle> {
    call_qrace_latex_options_new()
}

fn call_qrace_latex_options_new() -> Result<NativeHandle> {
    let mut options_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_latex_options_new(&mut options_native) };
    check(status)?;
    let options_read = make_handle(options_native, library::qrace_latex_options_free, "QraceLatexOptions", false, None);
    Ok(options_read)
}

#[napi(js_name = "qraceLatexOptionsSetFold")]
pub fn qrace_latex_options_set_fold(options: Option<&NativeHandle>, fold: f64) -> Result<()> {
    let options = share(options);
    call_qrace_latex_options_set_fold(options, fold, false)
}

fn call_qrace_latex_options_set_fold(options: Option<Arc<Handle>>, fold: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceLatexOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let fold_native = to_i32("fold", fold)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_latex_options_set_fold(options_native, fold_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceMeasuredBitsNew")]
pub fn qrace_measured_bits_new() -> Result<NativeHandle> {
    call_qrace_measured_bits_new()
}

fn call_qrace_measured_bits_new() -> Result<NativeHandle> {
    let mut measured_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_measured_bits_new(&mut measured_native) };
    check(status)?;
    let measured_read = make_handle(measured_native, library::qrace_measured_bits_free, "QraceMeasuredBits", false, None);
    Ok(measured_read)
}

#[napi(js_name = "qraceMeasuredBitsSet")]
pub fn qrace_measured_bits_set(measured: Option<&NativeHandle>, name: Option<String>, values: Vec<f64>) -> Result<()> {
    let measured = share(measured);
    call_qrace_measured_bits_set(measured, name, values, false)
}

fn call_qrace_measured_bits_set(measured: Option<Arc<Handle>>, name: Option<String>, values: Vec<f64>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&measured, "QraceMeasuredBits")], is_waiting)?;
    let measured_native = holds.get_pointer(&measured);
    let name_native = arena.text(&name)?;
    let mut values_native = Vec::new();
    for item in &values {
        values_native.push(*item);
    }
    let values_native = arena.array(values_native);
    let value_count_native = get_length("value_count", &[values.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_measured_bits_set(measured_native, name_native, values_native, value_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceMeasuredStateGetStatevector")]
pub fn qrace_measured_state_get_statevector(measured: Option<&NativeHandle>) -> Result<NativeHandle> {
    let measured = share(measured);
    call_qrace_measured_state_get_statevector(measured, false)
}

fn call_qrace_measured_state_get_statevector(measured: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&measured, "QraceMeasuredState")], is_waiting)?;
    let measured_native = holds.get_pointer(&measured);
    let mut statevector_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_measured_state_get_statevector(measured_native, &mut statevector_native) };
    check(status)?;
    let statevector_read = make_handle(statevector_native, library::qrace_statevector_free, "QraceStatevector", true, Some(library::qrace_statevector_get_memory_size));
    Ok(statevector_read)
}

#[napi(js_name = "qraceMeasuredStateGetValue")]
pub fn qrace_measured_state_get_value(measured: Option<&NativeHandle>) -> Result<Option<String>> {
    let measured = share(measured);
    call_qrace_measured_state_get_value(measured, false)
}

fn call_qrace_measured_state_get_value(measured: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&measured, "QraceMeasuredState")], is_waiting)?;
    let measured_native = holds.get_pointer(&measured);
    let mut value_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_measured_state_get_value(measured_native, &mut value_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let value_read = unsafe { take_text(value_native) };
    Ok(value_read)
}

#[napi(js_name = "qraceMultiplier")]
pub fn qrace_multiplier(num_state_qubits: f64) -> Result<NativeHandle> {
    call_qrace_multiplier(num_state_qubits)
}

fn call_qrace_multiplier(num_state_qubits: f64) -> Result<NativeHandle> {
    let num_state_qubits_native = to_usize("num_state_qubits", num_state_qubits)?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_multiplier(num_state_qubits_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceNoiseModelAddLocal")]
pub fn qrace_noise_model_add_local(noise: Option<&NativeHandle>, gate: Option<String>, qubits: Vec<f64>, local: Option<&NativeHandle>) -> Result<()> {
    let noise = share(noise);
    let local = share(local);
    call_qrace_noise_model_add_local(noise, gate, qubits, local, false)
}

fn call_qrace_noise_model_add_local(noise: Option<Arc<Handle>>, gate: Option<String>, qubits: Vec<f64>, local: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&noise, "QraceNoiseModel"), (&local, "QraceNoiseModel")], is_waiting)?;
    let noise_native = holds.get_pointer(&noise);
    let gate_native = arena.text(&gate)?;
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(to_usize("qubits", *item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    let local_native = holds.get_pointer(&local);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_add_local(noise_native, gate_native, qubits_native, qubit_count_native, local_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceNoiseModelNew")]
pub fn qrace_noise_model_new() -> Result<NativeHandle> {
    call_qrace_noise_model_new()
}

fn call_qrace_noise_model_new() -> Result<NativeHandle> {
    let mut noise_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_new(&mut noise_native) };
    check(status)?;
    let noise_read = make_handle(noise_native, library::qrace_noise_model_free, "QraceNoiseModel", false, None);
    Ok(noise_read)
}

#[napi(js_name = "qraceNoiseModelSetBitFlip")]
pub fn qrace_noise_model_set_bit_flip(noise: Option<&NativeHandle>, chance: f64) -> Result<()> {
    let noise = share(noise);
    call_qrace_noise_model_set_bit_flip(noise, chance, false)
}

fn call_qrace_noise_model_set_bit_flip(noise: Option<Arc<Handle>>, chance: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&noise, "QraceNoiseModel")], is_waiting)?;
    let noise_native = holds.get_pointer(&noise);
    let chance_native = chance;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_set_bit_flip(noise_native, chance_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceNoiseModelSetDepolarizing")]
pub fn qrace_noise_model_set_depolarizing(noise: Option<&NativeHandle>, chance: f64) -> Result<()> {
    let noise = share(noise);
    call_qrace_noise_model_set_depolarizing(noise, chance, false)
}

fn call_qrace_noise_model_set_depolarizing(noise: Option<Arc<Handle>>, chance: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&noise, "QraceNoiseModel")], is_waiting)?;
    let noise_native = holds.get_pointer(&noise);
    let chance_native = chance;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_set_depolarizing(noise_native, chance_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceNoiseModelSetDepolarizingPair")]
pub fn qrace_noise_model_set_depolarizing_pair(noise: Option<&NativeHandle>, chance: f64) -> Result<()> {
    let noise = share(noise);
    call_qrace_noise_model_set_depolarizing_pair(noise, chance, false)
}

fn call_qrace_noise_model_set_depolarizing_pair(noise: Option<Arc<Handle>>, chance: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&noise, "QraceNoiseModel")], is_waiting)?;
    let noise_native = holds.get_pointer(&noise);
    let chance_native = chance;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_set_depolarizing_pair(noise_native, chance_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceNoiseModelSetDepolarizingTwoQubit")]
pub fn qrace_noise_model_set_depolarizing_two_qubit(noise: Option<&NativeHandle>, chance: f64) -> Result<()> {
    let noise = share(noise);
    call_qrace_noise_model_set_depolarizing_two_qubit(noise, chance, false)
}

fn call_qrace_noise_model_set_depolarizing_two_qubit(noise: Option<Arc<Handle>>, chance: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&noise, "QraceNoiseModel")], is_waiting)?;
    let noise_native = holds.get_pointer(&noise);
    let chance_native = chance;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_set_depolarizing_two_qubit(noise_native, chance_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceNoiseModelSetPhaseFlip")]
pub fn qrace_noise_model_set_phase_flip(noise: Option<&NativeHandle>, chance: f64) -> Result<()> {
    let noise = share(noise);
    call_qrace_noise_model_set_phase_flip(noise, chance, false)
}

fn call_qrace_noise_model_set_phase_flip(noise: Option<Arc<Handle>>, chance: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&noise, "QraceNoiseModel")], is_waiting)?;
    let noise_native = holds.get_pointer(&noise);
    let chance_native = chance;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_set_phase_flip(noise_native, chance_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceNoiseModelSetReadout0As1")]
pub fn qrace_noise_model_set_readout_0_as_1(noise: Option<&NativeHandle>, chance: f64) -> Result<()> {
    let noise = share(noise);
    call_qrace_noise_model_set_readout_0_as_1(noise, chance, false)
}

fn call_qrace_noise_model_set_readout_0_as_1(noise: Option<Arc<Handle>>, chance: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&noise, "QraceNoiseModel")], is_waiting)?;
    let noise_native = holds.get_pointer(&noise);
    let chance_native = chance;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_set_readout_0_as_1(noise_native, chance_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceNoiseModelSetReadout1As0")]
pub fn qrace_noise_model_set_readout_1_as_0(noise: Option<&NativeHandle>, chance: f64) -> Result<()> {
    let noise = share(noise);
    call_qrace_noise_model_set_readout_1_as_0(noise, chance, false)
}

fn call_qrace_noise_model_set_readout_1_as_0(noise: Option<Arc<Handle>>, chance: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&noise, "QraceNoiseModel")], is_waiting)?;
    let noise_native = holds.get_pointer(&noise);
    let chance_native = chance;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_set_readout_1_as_0(noise_native, chance_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceNoiseModelSetRelaxation")]
pub fn qrace_noise_model_set_relaxation(noise: Option<&NativeHandle>, t1: f64, t2: f64, gate_seconds: f64) -> Result<()> {
    let noise = share(noise);
    call_qrace_noise_model_set_relaxation(noise, t1, t2, gate_seconds, false)
}

fn call_qrace_noise_model_set_relaxation(noise: Option<Arc<Handle>>, t1: f64, t2: f64, gate_seconds: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&noise, "QraceNoiseModel")], is_waiting)?;
    let noise_native = holds.get_pointer(&noise);
    let t1_native = t1;
    let t2_native = t2;
    let gate_seconds_native = gate_seconds;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_noise_model_set_relaxation(noise_native, t1_native, t2_native, gate_seconds_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceOptimalNumIterations")]
pub fn qrace_optimal_num_iterations(num_solutions: BigInt, num_qubits: f64) -> Result<f64> {
    call_qrace_optimal_num_iterations(num_solutions, num_qubits)
}

fn call_qrace_optimal_num_iterations(num_solutions: BigInt, num_qubits: f64) -> Result<f64> {
    let num_solutions_native = to_u64("num_solutions", &num_solutions)?;
    let num_qubits_native = to_usize("num_qubits", num_qubits)?;
    let mut num_iterations_native: u32 = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_optimal_num_iterations(num_solutions_native, num_qubits_native, &mut num_iterations_native) };
    check(status)?;
    let num_iterations_read = f64::from(num_iterations_native);
    Ok(num_iterations_read)
}

#[napi(js_name = "qracePhaseEstimation")]
pub fn qrace_phase_estimation(num_evaluation_qubits: f64, unitary: Option<&NativeHandle>) -> Result<NativeHandle> {
    let unitary = share(unitary);
    call_qrace_phase_estimation(num_evaluation_qubits, unitary, false)
}

fn call_qrace_phase_estimation(num_evaluation_qubits: f64, unitary: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&unitary, "QraceQuantumCircuit")], is_waiting)?;
    let num_evaluation_qubits_native = to_usize("num_evaluation_qubits", num_evaluation_qubits)?;
    let unitary_native = holds.get_pointer(&unitary);
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_phase_estimation(num_evaluation_qubits_native, unitary_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qracePrepareState")]
pub fn qrace_prepare_state(amplitudes: Vec<QraceComplex>) -> Result<NativeHandle> {
    call_qrace_prepare_state(amplitudes)
}

fn call_qrace_prepare_state(amplitudes: Vec<QraceComplex>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let mut amplitudes_native = Vec::new();
    for item in &amplitudes {
        amplitudes_native.push(item.to_native(arena)?);
    }
    let amplitudes_native = arena.array(amplitudes_native);
    let amplitude_count_native = get_length("amplitude_count", &[amplitudes.len()])?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_prepare_state(amplitudes_native, amplitude_count_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceProjectsGetCount")]
pub fn qrace_projects_get_count(projects: Option<&NativeHandle>) -> Result<f64> {
    let projects = share(projects);
    call_qrace_projects_get_count(projects, false)
}

fn call_qrace_projects_get_count(projects: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&projects, "QraceProjects")], is_waiting)?;
    let projects_native = holds.get_pointer(&projects);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_projects_get_count(projects_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceProjectsGetProject")]
pub fn qrace_projects_get_project(projects: Option<&NativeHandle>, index: f64) -> Result<QraceProject> {
    let projects = share(projects);
    call_qrace_projects_get_project(projects, index, false)
}

fn call_qrace_projects_get_project(projects: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceProject> {
    let holds = Holds::new(&[(&projects, "QraceProjects")], is_waiting)?;
    let projects_native = holds.get_pointer(&projects);
    let index_native = to_usize("index", index)?;
    let mut project_native: QraceProjectNative = QraceProjectNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_projects_get_project(projects_native, index_native, &mut project_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let project_read = unsafe { QraceProject::from_native(&project_native)? };
    Ok(project_read)
}

#[napi(js_name = "qraceProviderCreateTimeRequest")]
pub fn qrace_provider_create_time_request<'env>(env: &'env Env, provider: Option<&NativeHandle>, project_id: Option<String>, qpu_seconds: f64, reason: Option<String>) -> Result<Object<'env>> {
    let provider = share(provider);
    let handles = vec![provider.clone()];
    LongCall::start(env, handles, move || call_qrace_provider_create_time_request(provider, project_id, qpu_seconds, reason, true))
}

fn call_qrace_provider_create_time_request(provider: Option<Arc<Handle>>, project_id: Option<String>, qpu_seconds: f64, reason: Option<String>, is_waiting: bool) -> Result<Option<String>> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&provider, "QraceProvider")], is_waiting)?;
    let provider_native = holds.get_pointer(&provider);
    let project_id_native = arena.text(&project_id)?;
    let qpu_seconds_native = qpu_seconds;
    let reason_native = arena.text(&reason)?;
    let mut request_id_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_provider_create_time_request(provider_native, project_id_native, qpu_seconds_native, reason_native, &mut request_id_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let request_id_read = unsafe { take_text(request_id_native) };
    Ok(request_id_read)
}

#[napi(js_name = "qraceProviderGetBackend")]
pub fn qrace_provider_get_backend<'env>(env: &'env Env, provider: Option<&NativeHandle>, name: Option<String>) -> Result<Object<'env>> {
    let provider = share(provider);
    let handles = vec![provider.clone()];
    LongCall::start(env, handles, move || call_qrace_provider_get_backend(provider, name, true))
}

fn call_qrace_provider_get_backend(provider: Option<Arc<Handle>>, name: Option<String>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&provider, "QraceProvider")], is_waiting)?;
    let provider_native = holds.get_pointer(&provider);
    let name_native = arena.text(&name)?;
    let mut backend_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_provider_get_backend(provider_native, name_native, &mut backend_native) };
    check(status)?;
    let backend_read = make_handle(backend_native, library::qrace_backend_free, "QraceBackend", true, None);
    Ok(backend_read)
}

#[napi(js_name = "qraceProviderGetBackends")]
pub fn qrace_provider_get_backends<'env>(env: &'env Env, provider: Option<&NativeHandle>) -> Result<Object<'env>> {
    let provider = share(provider);
    let handles = vec![provider.clone()];
    LongCall::start(env, handles, move || call_qrace_provider_get_backends(provider, true))
}

fn call_qrace_provider_get_backends(provider: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&provider, "QraceProvider")], is_waiting)?;
    let provider_native = holds.get_pointer(&provider);
    let mut backends_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_provider_get_backends(provider_native, &mut backends_native) };
    check(status)?;
    let backends_read = make_handle(backends_native, library::qrace_backends_free, "QraceBackends", true, None);
    Ok(backends_read)
}

#[napi(js_name = "qraceProviderGetForUser")]
pub fn qrace_provider_get_for_user(provider: Option<&NativeHandle>, user: Option<String>) -> Result<NativeHandle> {
    let provider = share(provider);
    call_qrace_provider_get_for_user(provider, user, false)
}

fn call_qrace_provider_get_for_user(provider: Option<Arc<Handle>>, user: Option<String>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&provider, "QraceProvider")], is_waiting)?;
    let provider_native = holds.get_pointer(&provider);
    let user_native = arena.text(&user)?;
    let mut user_provider_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_provider_get_for_user(provider_native, user_native, &mut user_provider_native) };
    check(status)?;
    let user_provider_read = make_handle(user_provider_native, library::qrace_provider_free, "QraceProvider", true, None);
    Ok(user_provider_read)
}

#[napi(js_name = "qraceProviderGetJob")]
pub fn qrace_provider_get_job<'env>(env: &'env Env, provider: Option<&NativeHandle>, job_id: Option<String>) -> Result<Object<'env>> {
    let provider = share(provider);
    let handles = vec![provider.clone()];
    LongCall::start(env, handles, move || call_qrace_provider_get_job(provider, job_id, true))
}

fn call_qrace_provider_get_job(provider: Option<Arc<Handle>>, job_id: Option<String>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&provider, "QraceProvider")], is_waiting)?;
    let provider_native = holds.get_pointer(&provider);
    let job_id_native = arena.text(&job_id)?;
    let mut job_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_provider_get_job(provider_native, job_id_native, &mut job_native) };
    check(status)?;
    let job_read = make_handle(job_native, library::qrace_job_free, "QraceJob", true, None);
    Ok(job_read)
}

#[napi(js_name = "qraceProviderGetProjects")]
pub fn qrace_provider_get_projects<'env>(env: &'env Env, provider: Option<&NativeHandle>) -> Result<Object<'env>> {
    let provider = share(provider);
    let handles = vec![provider.clone()];
    LongCall::start(env, handles, move || call_qrace_provider_get_projects(provider, true))
}

fn call_qrace_provider_get_projects(provider: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&provider, "QraceProvider")], is_waiting)?;
    let provider_native = holds.get_pointer(&provider);
    let mut projects_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_provider_get_projects(provider_native, &mut projects_native) };
    check(status)?;
    let projects_read = make_handle(projects_native, library::qrace_projects_free, "QraceProjects", true, None);
    Ok(projects_read)
}

#[napi(js_name = "qraceProviderGetRequests")]
pub fn qrace_provider_get_requests<'env>(env: &'env Env, provider: Option<&NativeHandle>) -> Result<Object<'env>> {
    let provider = share(provider);
    let handles = vec![provider.clone()];
    LongCall::start(env, handles, move || call_qrace_provider_get_requests(provider, true))
}

fn call_qrace_provider_get_requests(provider: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&provider, "QraceProvider")], is_waiting)?;
    let provider_native = holds.get_pointer(&provider);
    let mut requests_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_provider_get_requests(provider_native, &mut requests_native) };
    check(status)?;
    let requests_read = make_handle(requests_native, library::qrace_requests_free, "QraceRequests", true, None);
    Ok(requests_read)
}

#[napi(js_name = "qraceProviderNew")]
pub fn qrace_provider_new(url: Option<String>, token: Option<String>) -> Result<NativeHandle> {
    call_qrace_provider_new(url, token)
}

fn call_qrace_provider_new(url: Option<String>, token: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let url_native = arena.text(&url)?;
    let token_native = arena.text(&token)?;
    let mut provider_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_provider_new(url_native, token_native, &mut provider_native) };
    check(status)?;
    let provider_read = make_handle(provider_native, library::qrace_provider_free, "QraceProvider", true, None);
    Ok(provider_read)
}

#[napi(js_name = "qraceProviderNewWithKey")]
pub fn qrace_provider_new_with_key(url: Option<String>, client: Option<String>, key_file: Option<String>) -> Result<NativeHandle> {
    call_qrace_provider_new_with_key(url, client, key_file)
}

fn call_qrace_provider_new_with_key(url: Option<String>, client: Option<String>, key_file: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let url_native = arena.text(&url)?;
    let client_native = arena.text(&client)?;
    let key_file_native = arena.text(&key_file)?;
    let mut provider_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_provider_new_with_key(url_native, client_native, key_file_native, &mut provider_native) };
    check(status)?;
    let provider_read = make_handle(provider_native, library::qrace_provider_free, "QraceProvider", true, None);
    Ok(provider_read)
}

#[napi(js_name = "qraceQaoaAnsatz")]
pub fn qrace_qaoa_ansatz(cost_operator: Option<&NativeHandle>, reps: f64) -> Result<NativeHandle> {
    let cost_operator = share(cost_operator);
    call_qrace_qaoa_ansatz(cost_operator, reps, false)
}

fn call_qrace_qaoa_ansatz(cost_operator: Option<Arc<Handle>>, reps: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&cost_operator, "QraceSparsePauliOp")], is_waiting)?;
    let cost_operator_native = holds.get_pointer(&cost_operator);
    let reps_native = to_usize("reps", reps)?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_qaoa_ansatz(cost_operator_native, reps_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceQft")]
pub fn qrace_qft(num_qubits: f64) -> Result<NativeHandle> {
    call_qrace_qft(num_qubits)
}

fn call_qrace_qft(num_qubits: f64) -> Result<NativeHandle> {
    let num_qubits_native = to_usize("num_qubits", num_qubits)?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_qft(num_qubits_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceQuantumCircuitAddClassicalRegister")]
pub fn qrace_quantum_circuit_add_classical_register(circuit: Option<&NativeHandle>, size: f64, name: Option<String>) -> Result<()> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_add_classical_register(circuit, size, name, false)
}

fn call_qrace_quantum_circuit_add_classical_register(circuit: Option<Arc<Handle>>, size: f64, name: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let size_native = to_usize("size", size)?;
    let name_native = arena.text(&name)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_add_classical_register(circuit_native, size_native, name_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceQuantumCircuitAddQuantumRegister")]
pub fn qrace_quantum_circuit_add_quantum_register(circuit: Option<&NativeHandle>, size: f64, name: Option<String>) -> Result<()> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_add_quantum_register(circuit, size, name, false)
}

fn call_qrace_quantum_circuit_add_quantum_register(circuit: Option<Arc<Handle>>, size: f64, name: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let size_native = to_usize("size", size)?;
    let name_native = arena.text(&name)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_add_quantum_register(circuit_native, size_native, name_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceQuantumCircuitAppend")]
pub fn qrace_quantum_circuit_append(circuit: Option<&NativeHandle>, name: Option<String>, params: Vec<f64>, qubits: Vec<f64>) -> Result<()> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_append(circuit, name, params, qubits, false)
}

fn call_qrace_quantum_circuit_append(circuit: Option<Arc<Handle>>, name: Option<String>, params: Vec<f64>, qubits: Vec<f64>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let name_native = arena.text(&name)?;
    let mut params_native = Vec::new();
    for item in &params {
        params_native.push(*item);
    }
    let params_native = arena.array(params_native);
    let param_count_native = get_length("param_count", &[params.len()])?;
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(to_usize("qubits", *item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_append(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceQuantumCircuitAppendExpressions")]
pub fn qrace_quantum_circuit_append_expressions(circuit: Option<&NativeHandle>, name: Option<String>, params: Vec<Option<String>>, qubits: Vec<f64>) -> Result<()> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_append_expressions(circuit, name, params, qubits, false)
}

fn call_qrace_quantum_circuit_append_expressions(circuit: Option<Arc<Handle>>, name: Option<String>, params: Vec<Option<String>>, qubits: Vec<f64>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let name_native = arena.text(&name)?;
    let mut params_native = Vec::new();
    for item in &params {
        params_native.push(arena.text(item)?);
    }
    let params_native = arena.array(params_native);
    let param_count_native = get_length("param_count", &[params.len()])?;
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(to_usize("qubits", *item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_append_expressions(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceQuantumCircuitAssignParameters")]
pub fn qrace_quantum_circuit_assign_parameters(circuit: Option<&NativeHandle>, names: Vec<Option<String>>, values: Vec<f64>) -> Result<NativeHandle> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_assign_parameters(circuit, names, values, false)
}

fn call_qrace_quantum_circuit_assign_parameters(circuit: Option<Arc<Handle>>, names: Vec<Option<String>>, values: Vec<f64>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut names_native = Vec::new();
    for item in &names {
        names_native.push(arena.text(item)?);
    }
    let names_native = arena.array(names_native);
    let name_count_native = get_length("name_count", &[names.len()])?;
    let mut values_native = Vec::new();
    for item in &values {
        values_native.push(*item);
    }
    let values_native = arena.array(values_native);
    let value_count_native = get_length("value_count", &[values.len()])?;
    let mut assigned_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_assign_parameters(circuit_native, names_native, name_count_native, values_native, value_count_native, &mut assigned_native) };
    check(status)?;
    let assigned_read = make_handle(assigned_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(assigned_read)
}

#[napi(js_name = "qraceQuantumCircuitBarrier")]
pub fn qrace_quantum_circuit_barrier(circuit: Option<&NativeHandle>, qubits: Vec<f64>) -> Result<()> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_barrier(circuit, qubits, false)
}

fn call_qrace_quantum_circuit_barrier(circuit: Option<Arc<Handle>>, qubits: Vec<f64>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(to_usize("qubits", *item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_barrier(circuit_native, qubits_native, qubit_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceQuantumCircuitCompose")]
pub fn qrace_quantum_circuit_compose(circuit: Option<&NativeHandle>, other: Option<&NativeHandle>, qubits: Vec<f64>, clbits: Vec<f64>) -> Result<NativeHandle> {
    let circuit = share(circuit);
    let other = share(other);
    call_qrace_quantum_circuit_compose(circuit, other, qubits, clbits, false)
}

fn call_qrace_quantum_circuit_compose(circuit: Option<Arc<Handle>>, other: Option<Arc<Handle>>, qubits: Vec<f64>, clbits: Vec<f64>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&other, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let other_native = holds.get_pointer(&other);
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(to_usize("qubits", *item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    let mut clbits_native = Vec::new();
    for item in &clbits {
        clbits_native.push(to_usize("clbits", *item)?);
    }
    let clbits_native = arena.array(clbits_native);
    let clbit_count_native = get_length("clbit_count", &[clbits.len()])?;
    let mut composed_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_compose(circuit_native, other_native, qubits_native, qubit_count_native, clbits_native, clbit_count_native, &mut composed_native) };
    check(status)?;
    let composed_read = make_handle(composed_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(composed_read)
}

#[napi(js_name = "qraceQuantumCircuitControl")]
pub fn qrace_quantum_circuit_control(circuit: Option<&NativeHandle>, num_ctrl_qubits: f64) -> Result<NativeHandle> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_control(circuit, num_ctrl_qubits, false)
}

fn call_qrace_quantum_circuit_control(circuit: Option<Arc<Handle>>, num_ctrl_qubits: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let num_ctrl_qubits_native = to_usize("num_ctrl_qubits", num_ctrl_qubits)?;
    let mut controlled_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_control(circuit_native, num_ctrl_qubits_native, &mut controlled_native) };
    check(status)?;
    let controlled_read = make_handle(controlled_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(controlled_read)
}

#[napi(js_name = "qraceQuantumCircuitCopy")]
pub fn qrace_quantum_circuit_copy(circuit: Option<&NativeHandle>) -> Result<NativeHandle> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_copy(circuit, false)
}

fn call_qrace_quantum_circuit_copy(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut copy_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_copy(circuit_native, &mut copy_native) };
    check(status)?;
    let copy_read = make_handle(copy_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(copy_read)
}

#[napi(js_name = "qraceQuantumCircuitCountOps")]
pub fn qrace_quantum_circuit_count_ops(circuit: Option<&NativeHandle>) -> Result<NativeHandle> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_count_ops(circuit, false)
}

fn call_qrace_quantum_circuit_count_ops(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut counts_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_count_ops(circuit_native, &mut counts_native) };
    check(status)?;
    let counts_read = make_handle(counts_native, library::qrace_counts_free, "QraceCounts", true, None);
    Ok(counts_read)
}

#[napi(js_name = "qraceQuantumCircuitDelay")]
pub fn qrace_quantum_circuit_delay(circuit: Option<&NativeHandle>, duration: f64, qubits: Vec<f64>, unit: Option<String>) -> Result<()> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_delay(circuit, duration, qubits, unit, false)
}

fn call_qrace_quantum_circuit_delay(circuit: Option<Arc<Handle>>, duration: f64, qubits: Vec<f64>, unit: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let duration_native = duration;
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(to_usize("qubits", *item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    let unit_native = arena.text(&unit)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_delay(circuit_native, duration_native, qubits_native, qubit_count_native, unit_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceQuantumCircuitDepth")]
pub fn qrace_quantum_circuit_depth(circuit: Option<&NativeHandle>) -> Result<f64> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_depth(circuit, false)
}

fn call_qrace_quantum_circuit_depth(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut depth_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_depth(circuit_native, &mut depth_native) };
    check(status)?;
    let depth_read = from_usize(depth_native);
    Ok(depth_read)
}

#[napi(js_name = "qraceQuantumCircuitFromQasm")]
pub fn qrace_quantum_circuit_from_qasm(qasm: Option<String>) -> Result<NativeHandle> {
    call_qrace_quantum_circuit_from_qasm(qasm)
}

fn call_qrace_quantum_circuit_from_qasm(qasm: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let qasm_native = arena.text(&qasm)?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_from_qasm(qasm_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceQuantumCircuitFromQasmFile")]
pub fn qrace_quantum_circuit_from_qasm_file(path: Option<String>) -> Result<NativeHandle> {
    call_qrace_quantum_circuit_from_qasm_file(path)
}

fn call_qrace_quantum_circuit_from_qasm_file(path: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let path_native = arena.text(&path)?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_from_qasm_file(path_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceQuantumCircuitGetCreg")]
pub fn qrace_quantum_circuit_get_creg(circuit: Option<&NativeHandle>, index: f64) -> Result<QraceRegister> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_get_creg(circuit, index, false)
}

fn call_qrace_quantum_circuit_get_creg(circuit: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceRegister> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let index_native = to_usize("index", index)?;
    let mut creg_native: QraceRegisterNative = QraceRegisterNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_get_creg(circuit_native, index_native, &mut creg_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let creg_read = unsafe { QraceRegister::from_native(&creg_native)? };
    Ok(creg_read)
}

#[napi(js_name = "qraceQuantumCircuitGetCregCount")]
pub fn qrace_quantum_circuit_get_creg_count(circuit: Option<&NativeHandle>) -> Result<f64> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_get_creg_count(circuit, false)
}

fn call_qrace_quantum_circuit_get_creg_count(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_get_creg_count(circuit_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceQuantumCircuitGetInstructions")]
pub fn qrace_quantum_circuit_get_instructions(circuit: Option<&NativeHandle>) -> Result<NativeHandle> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_get_instructions(circuit, false)
}

fn call_qrace_quantum_circuit_get_instructions(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut instructions_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_get_instructions(circuit_native, &mut instructions_native) };
    check(status)?;
    let instructions_read = make_handle(instructions_native, library::qrace_instructions_free, "QraceInstructions", false, None);
    Ok(instructions_read)
}

#[napi(js_name = "qraceQuantumCircuitGetParameter")]
pub fn qrace_quantum_circuit_get_parameter(circuit: Option<&NativeHandle>, index: f64) -> Result<Option<String>> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_get_parameter(circuit, index, false)
}

fn call_qrace_quantum_circuit_get_parameter(circuit: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let index_native = to_usize("index", index)?;
    let mut name_native: *const c_char = ptr::null();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_get_parameter(circuit_native, index_native, &mut name_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let name_read = unsafe { read_text(name_native) };
    Ok(name_read)
}

#[napi(js_name = "qraceQuantumCircuitGetParameterCount")]
pub fn qrace_quantum_circuit_get_parameter_count(circuit: Option<&NativeHandle>) -> Result<f64> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_get_parameter_count(circuit, false)
}

fn call_qrace_quantum_circuit_get_parameter_count(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_get_parameter_count(circuit_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceQuantumCircuitGetQreg")]
pub fn qrace_quantum_circuit_get_qreg(circuit: Option<&NativeHandle>, index: f64) -> Result<QraceRegister> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_get_qreg(circuit, index, false)
}

fn call_qrace_quantum_circuit_get_qreg(circuit: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceRegister> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let index_native = to_usize("index", index)?;
    let mut qreg_native: QraceRegisterNative = QraceRegisterNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_get_qreg(circuit_native, index_native, &mut qreg_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let qreg_read = unsafe { QraceRegister::from_native(&qreg_native)? };
    Ok(qreg_read)
}

#[napi(js_name = "qraceQuantumCircuitGetQregCount")]
pub fn qrace_quantum_circuit_get_qreg_count(circuit: Option<&NativeHandle>) -> Result<f64> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_get_qreg_count(circuit, false)
}

fn call_qrace_quantum_circuit_get_qreg_count(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_get_qreg_count(circuit_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceQuantumCircuitInverse")]
pub fn qrace_quantum_circuit_inverse(circuit: Option<&NativeHandle>) -> Result<NativeHandle> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_inverse(circuit, false)
}

fn call_qrace_quantum_circuit_inverse(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut inverse_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_inverse(circuit_native, &mut inverse_native) };
    check(status)?;
    let inverse_read = make_handle(inverse_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(inverse_read)
}

#[napi(js_name = "qraceQuantumCircuitMeasure")]
pub fn qrace_quantum_circuit_measure(circuit: Option<&NativeHandle>, qubit: f64, clbit: f64) -> Result<()> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_measure(circuit, qubit, clbit, false)
}

fn call_qrace_quantum_circuit_measure(circuit: Option<Arc<Handle>>, qubit: f64, clbit: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let qubit_native = to_usize("qubit", qubit)?;
    let clbit_native = to_usize("clbit", clbit)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_measure(circuit_native, qubit_native, clbit_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceQuantumCircuitMeasureAll")]
pub fn qrace_quantum_circuit_measure_all(circuit: Option<&NativeHandle>) -> Result<()> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_measure_all(circuit, false)
}

fn call_qrace_quantum_circuit_measure_all(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_measure_all(circuit_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceQuantumCircuitNew")]
pub fn qrace_quantum_circuit_new(num_qubits: f64, num_clbits: f64) -> Result<NativeHandle> {
    call_qrace_quantum_circuit_new(num_qubits, num_clbits)
}

fn call_qrace_quantum_circuit_new(num_qubits: f64, num_clbits: f64) -> Result<NativeHandle> {
    let num_qubits_native = to_usize("num_qubits", num_qubits)?;
    let num_clbits_native = to_usize("num_clbits", num_clbits)?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_new(num_qubits_native, num_clbits_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceQuantumCircuitNumClbits")]
pub fn qrace_quantum_circuit_num_clbits(circuit: Option<&NativeHandle>) -> Result<f64> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_num_clbits(circuit, false)
}

fn call_qrace_quantum_circuit_num_clbits(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut num_clbits_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_num_clbits(circuit_native, &mut num_clbits_native) };
    check(status)?;
    let num_clbits_read = from_usize(num_clbits_native);
    Ok(num_clbits_read)
}

#[napi(js_name = "qraceQuantumCircuitNumQubits")]
pub fn qrace_quantum_circuit_num_qubits(circuit: Option<&NativeHandle>) -> Result<f64> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_num_qubits(circuit, false)
}

fn call_qrace_quantum_circuit_num_qubits(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut num_qubits_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_num_qubits(circuit_native, &mut num_qubits_native) };
    check(status)?;
    let num_qubits_read = from_usize(num_qubits_native);
    Ok(num_qubits_read)
}

#[napi(js_name = "qraceQuantumCircuitPower")]
pub fn qrace_quantum_circuit_power(circuit: Option<&NativeHandle>, exponent: f64) -> Result<NativeHandle> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_power(circuit, exponent, false)
}

fn call_qrace_quantum_circuit_power(circuit: Option<Arc<Handle>>, exponent: f64, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let exponent_native = to_i32("exponent", exponent)?;
    let mut power_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_power(circuit_native, exponent_native, &mut power_native) };
    check(status)?;
    let power_read = make_handle(power_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(power_read)
}

#[napi(js_name = "qraceQuantumCircuitReset")]
pub fn qrace_quantum_circuit_reset(circuit: Option<&NativeHandle>, qubit: f64) -> Result<()> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_reset(circuit, qubit, false)
}

fn call_qrace_quantum_circuit_reset(circuit: Option<Arc<Handle>>, qubit: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let qubit_native = to_usize("qubit", qubit)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_reset(circuit_native, qubit_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceQuantumCircuitSize")]
pub fn qrace_quantum_circuit_size(circuit: Option<&NativeHandle>) -> Result<f64> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_size(circuit, false)
}

fn call_qrace_quantum_circuit_size(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut size_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_size(circuit_native, &mut size_native) };
    check(status)?;
    let size_read = from_usize(size_native);
    Ok(size_read)
}

#[napi(js_name = "qraceQuantumCircuitToQasm")]
pub fn qrace_quantum_circuit_to_qasm(circuit: Option<&NativeHandle>) -> Result<Option<String>> {
    let circuit = share(circuit);
    call_qrace_quantum_circuit_to_qasm(circuit, false)
}

fn call_qrace_quantum_circuit_to_qasm(circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<Option<String>> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let mut qasm_native: *mut c_char = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_quantum_circuit_to_qasm(circuit_native, &mut qasm_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let qasm_read = unsafe { take_text(qasm_native) };
    Ok(qasm_read)
}

#[napi(js_name = "qraceRealAmplitudes")]
pub fn qrace_real_amplitudes(num_qubits: f64, entanglement: f64, reps: f64) -> Result<NativeHandle> {
    call_qrace_real_amplitudes(num_qubits, entanglement, reps)
}

fn call_qrace_real_amplitudes(num_qubits: f64, entanglement: f64, reps: f64) -> Result<NativeHandle> {
    let num_qubits_native = to_usize("num_qubits", num_qubits)?;
    let entanglement_native = check_enum("QraceEntanglement", &QRACE_ENTANGLEMENT_VALUES, entanglement)?;
    let reps_native = to_usize("reps", reps)?;
    let mut circuit_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_real_amplitudes(num_qubits_native, entanglement_native, reps_native, &mut circuit_native) };
    check(status)?;
    let circuit_read = make_handle(circuit_native, library::qrace_quantum_circuit_free, "QraceQuantumCircuit", false, None);
    Ok(circuit_read)
}

#[napi(js_name = "qraceRequestsGetCount")]
pub fn qrace_requests_get_count(requests: Option<&NativeHandle>) -> Result<f64> {
    let requests = share(requests);
    call_qrace_requests_get_count(requests, false)
}

fn call_qrace_requests_get_count(requests: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&requests, "QraceRequests")], is_waiting)?;
    let requests_native = holds.get_pointer(&requests);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_requests_get_count(requests_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceRequestsGetRequest")]
pub fn qrace_requests_get_request(requests: Option<&NativeHandle>, index: f64) -> Result<QraceRequest> {
    let requests = share(requests);
    call_qrace_requests_get_request(requests, index, false)
}

fn call_qrace_requests_get_request(requests: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceRequest> {
    let holds = Holds::new(&[(&requests, "QraceRequests")], is_waiting)?;
    let requests_native = holds.get_pointer(&requests);
    let index_native = to_usize("index", index)?;
    let mut request_native: QraceRequestNative = QraceRequestNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_requests_get_request(requests_native, index_native, &mut request_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let request_read = unsafe { QraceRequest::from_native(&request_native)? };
    Ok(request_read)
}

#[napi(js_name = "qraceRunOptionsNew")]
pub fn qrace_run_options_new() -> Result<NativeHandle> {
    call_qrace_run_options_new()
}

fn call_qrace_run_options_new() -> Result<NativeHandle> {
    let mut options_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_run_options_new(&mut options_native) };
    check(status)?;
    let options_read = make_handle(options_native, library::qrace_run_options_free, "QraceRunOptions", false, None);
    Ok(options_read)
}

#[napi(js_name = "qraceRunOptionsSetMeasLevel")]
pub fn qrace_run_options_set_meas_level(options: Option<&NativeHandle>, meas_level: f64) -> Result<()> {
    let options = share(options);
    call_qrace_run_options_set_meas_level(options, meas_level, false)
}

fn call_qrace_run_options_set_meas_level(options: Option<Arc<Handle>>, meas_level: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceRunOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let meas_level_native = check_enum("QraceMeasLevel", &QRACE_MEAS_LEVEL_VALUES, meas_level)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_run_options_set_meas_level(options_native, meas_level_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceRunOptionsSetMeasReturn")]
pub fn qrace_run_options_set_meas_return(options: Option<&NativeHandle>, meas_return: f64) -> Result<()> {
    let options = share(options);
    call_qrace_run_options_set_meas_return(options, meas_return, false)
}

fn call_qrace_run_options_set_meas_return(options: Option<Arc<Handle>>, meas_return: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceRunOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let meas_return_native = check_enum("QraceMeasReturnType", &QRACE_MEAS_RETURN_TYPE_VALUES, meas_return)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_run_options_set_meas_return(options_native, meas_return_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceRunOptionsSetProjectId")]
pub fn qrace_run_options_set_project_id(options: Option<&NativeHandle>, project_id: Option<String>) -> Result<()> {
    let options = share(options);
    call_qrace_run_options_set_project_id(options, project_id, false)
}

fn call_qrace_run_options_set_project_id(options: Option<Arc<Handle>>, project_id: Option<String>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&options, "QraceRunOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let project_id_native = arena.text(&project_id)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_run_options_set_project_id(options_native, project_id_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceRunOptionsSetShots")]
pub fn qrace_run_options_set_shots(options: Option<&NativeHandle>, shots: BigInt) -> Result<()> {
    let options = share(options);
    call_qrace_run_options_set_shots(options, shots, false)
}

fn call_qrace_run_options_set_shots(options: Option<Arc<Handle>>, shots: BigInt, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceRunOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let shots_native = to_u64("shots", &shots)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_run_options_set_shots(options_native, shots_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceSimulate")]
pub fn qrace_simulate<'env>(env: &'env Env, circuit: Option<&NativeHandle>, options: Option<&NativeHandle>) -> Result<Object<'env>> {
    let circuit = share(circuit);
    let options = share(options);
    let handles = vec![circuit.clone(), options.clone()];
    LongCall::start(env, handles, move || call_qrace_simulate(circuit, options, true))
}

fn call_qrace_simulate(circuit: Option<Arc<Handle>>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&options, "QraceSimulationOptions")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let options_native = holds.get_pointer(&options);
    let mut result_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_simulate(circuit_native, options_native, &mut result_native) };
    check(status)?;
    let result_read = make_handle(result_native, library::qrace_simulation_result_free, "QraceSimulationResult", true, None);
    Ok(result_read)
}

#[napi(js_name = "qraceSimulationOptionsNew")]
pub fn qrace_simulation_options_new() -> Result<NativeHandle> {
    call_qrace_simulation_options_new()
}

fn call_qrace_simulation_options_new() -> Result<NativeHandle> {
    let mut options_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_simulation_options_new(&mut options_native) };
    check(status)?;
    let options_read = make_handle(options_native, library::qrace_simulation_options_free, "QraceSimulationOptions", false, None);
    Ok(options_read)
}

#[napi(js_name = "qraceSimulationOptionsSetMaxQubits")]
pub fn qrace_simulation_options_set_max_qubits(options: Option<&NativeHandle>, max_qubits: f64) -> Result<()> {
    let options = share(options);
    call_qrace_simulation_options_set_max_qubits(options, max_qubits, false)
}

fn call_qrace_simulation_options_set_max_qubits(options: Option<Arc<Handle>>, max_qubits: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceSimulationOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let max_qubits_native = to_usize("max_qubits", max_qubits)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_simulation_options_set_max_qubits(options_native, max_qubits_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceSimulationOptionsSetNoise")]
pub fn qrace_simulation_options_set_noise(options: Option<&NativeHandle>, noise: Option<&NativeHandle>) -> Result<()> {
    let options = share(options);
    let noise = share(noise);
    call_qrace_simulation_options_set_noise(options, noise, false)
}

fn call_qrace_simulation_options_set_noise(options: Option<Arc<Handle>>, noise: Option<Arc<Handle>>, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceSimulationOptions"), (&noise, "QraceNoiseModel")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let noise_native = holds.get_pointer(&noise);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_simulation_options_set_noise(options_native, noise_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceSimulationOptionsSetSeed")]
pub fn qrace_simulation_options_set_seed(options: Option<&NativeHandle>, seed: BigInt) -> Result<()> {
    let options = share(options);
    call_qrace_simulation_options_set_seed(options, seed, false)
}

fn call_qrace_simulation_options_set_seed(options: Option<Arc<Handle>>, seed: BigInt, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceSimulationOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let seed_native = to_u64("seed", &seed)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_simulation_options_set_seed(options_native, seed_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceSimulationOptionsSetShots")]
pub fn qrace_simulation_options_set_shots(options: Option<&NativeHandle>, shots: BigInt) -> Result<()> {
    let options = share(options);
    call_qrace_simulation_options_set_shots(options, shots, false)
}

fn call_qrace_simulation_options_set_shots(options: Option<Arc<Handle>>, shots: BigInt, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceSimulationOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let shots_native = to_u64("shots", &shots)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_simulation_options_set_shots(options_native, shots_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceSimulationResultGetCounts")]
pub fn qrace_simulation_result_get_counts(result: Option<&NativeHandle>) -> Result<NativeHandle> {
    let result = share(result);
    call_qrace_simulation_result_get_counts(result, false)
}

fn call_qrace_simulation_result_get_counts(result: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&result, "QraceSimulationResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let mut counts_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_simulation_result_get_counts(result_native, &mut counts_native) };
    check(status)?;
    let counts_read = make_handle(counts_native, library::qrace_counts_free, "QraceCounts", true, None);
    Ok(counts_read)
}

#[napi(js_name = "qraceSimulationResultGetSeed")]
pub fn qrace_simulation_result_get_seed(result: Option<&NativeHandle>) -> Result<BigInt> {
    let result = share(result);
    call_qrace_simulation_result_get_seed(result, false)
}

fn call_qrace_simulation_result_get_seed(result: Option<Arc<Handle>>, is_waiting: bool) -> Result<BigInt> {
    let holds = Holds::new(&[(&result, "QraceSimulationResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let mut seed_native: u64 = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_simulation_result_get_seed(result_native, &mut seed_native) };
    check(status)?;
    let seed_read = BigInt::from(seed_native);
    Ok(seed_read)
}

#[napi(js_name = "qraceSimulationResultGetShots")]
pub fn qrace_simulation_result_get_shots(result: Option<&NativeHandle>) -> Result<BigInt> {
    let result = share(result);
    call_qrace_simulation_result_get_shots(result, false)
}

fn call_qrace_simulation_result_get_shots(result: Option<Arc<Handle>>, is_waiting: bool) -> Result<BigInt> {
    let holds = Holds::new(&[(&result, "QraceSimulationResult")], is_waiting)?;
    let result_native = holds.get_pointer(&result);
    let mut shots_native: u64 = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_simulation_result_get_shots(result_native, &mut shots_native) };
    check(status)?;
    let shots_read = BigInt::from(shots_native);
    Ok(shots_read)
}

#[napi(js_name = "qraceSparsePauliOpCopy")]
pub fn qrace_sparse_pauli_op_copy(observable: Option<&NativeHandle>) -> Result<NativeHandle> {
    let observable = share(observable);
    call_qrace_sparse_pauli_op_copy(observable, false)
}

fn call_qrace_sparse_pauli_op_copy(observable: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&observable, "QraceSparsePauliOp")], is_waiting)?;
    let observable_native = holds.get_pointer(&observable);
    let mut copy_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_sparse_pauli_op_copy(observable_native, &mut copy_native) };
    check(status)?;
    let copy_read = make_handle(copy_native, library::qrace_sparse_pauli_op_free, "QraceSparsePauliOp", true, None);
    Ok(copy_read)
}

#[napi(js_name = "qraceSparsePauliOpFromList")]
pub fn qrace_sparse_pauli_op_from_list(labels: Vec<Option<String>>, coefficients: Vec<f64>) -> Result<NativeHandle> {
    call_qrace_sparse_pauli_op_from_list(labels, coefficients)
}

fn call_qrace_sparse_pauli_op_from_list(labels: Vec<Option<String>>, coefficients: Vec<f64>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let mut labels_native = Vec::new();
    for item in &labels {
        labels_native.push(arena.text(item)?);
    }
    let labels_native = arena.array(labels_native);
    let label_count_native = get_length("label_count", &[labels.len()])?;
    let mut coefficients_native = Vec::new();
    for item in &coefficients {
        coefficients_native.push(*item);
    }
    let coefficients_native = arena.array(coefficients_native);
    let coefficient_count_native = get_length("coefficient_count", &[coefficients.len()])?;
    let mut observable_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_sparse_pauli_op_from_list(labels_native, label_count_native, coefficients_native, coefficient_count_native, &mut observable_native) };
    check(status)?;
    let observable_read = make_handle(observable_native, library::qrace_sparse_pauli_op_free, "QraceSparsePauliOp", true, None);
    Ok(observable_read)
}

#[napi(js_name = "qraceSparsePauliOpGetTerm")]
pub fn qrace_sparse_pauli_op_get_term(observable: Option<&NativeHandle>, index: f64) -> Result<QracePauliTerm> {
    let observable = share(observable);
    call_qrace_sparse_pauli_op_get_term(observable, index, false)
}

fn call_qrace_sparse_pauli_op_get_term(observable: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QracePauliTerm> {
    let holds = Holds::new(&[(&observable, "QraceSparsePauliOp")], is_waiting)?;
    let observable_native = holds.get_pointer(&observable);
    let index_native = to_usize("index", index)?;
    let mut term_native: QracePauliTermNative = QracePauliTermNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_sparse_pauli_op_get_term(observable_native, index_native, &mut term_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let term_read = unsafe { QracePauliTerm::from_native(&term_native)? };
    Ok(term_read)
}

#[napi(js_name = "qraceSparsePauliOpGetTermCount")]
pub fn qrace_sparse_pauli_op_get_term_count(observable: Option<&NativeHandle>) -> Result<f64> {
    let observable = share(observable);
    call_qrace_sparse_pauli_op_get_term_count(observable, false)
}

fn call_qrace_sparse_pauli_op_get_term_count(observable: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&observable, "QraceSparsePauliOp")], is_waiting)?;
    let observable_native = holds.get_pointer(&observable);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_sparse_pauli_op_get_term_count(observable_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceSparsePauliOpNumQubits")]
pub fn qrace_sparse_pauli_op_num_qubits(observable: Option<&NativeHandle>) -> Result<f64> {
    let observable = share(observable);
    call_qrace_sparse_pauli_op_num_qubits(observable, false)
}

fn call_qrace_sparse_pauli_op_num_qubits(observable: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&observable, "QraceSparsePauliOp")], is_waiting)?;
    let observable_native = holds.get_pointer(&observable);
    let mut num_qubits_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_sparse_pauli_op_num_qubits(observable_native, &mut num_qubits_native) };
    check(status)?;
    let num_qubits_read = from_usize(num_qubits_native);
    Ok(num_qubits_read)
}

#[napi(js_name = "qraceStatevectorEvolve")]
pub fn qrace_statevector_evolve<'env>(env: &'env Env, statevector: Option<&NativeHandle>, circuit: Option<&NativeHandle>) -> Result<Object<'env>> {
    let statevector = share(statevector);
    let circuit = share(circuit);
    let handles = vec![statevector.clone(), circuit.clone()];
    LongCall::start(env, handles, move || call_qrace_statevector_evolve(statevector, circuit, true))
}

fn call_qrace_statevector_evolve(statevector: Option<Arc<Handle>>, circuit: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&statevector, "QraceStatevector"), (&circuit, "QraceQuantumCircuit")], is_waiting)?;
    let statevector_native = holds.get_pointer(&statevector);
    let circuit_native = holds.get_pointer(&circuit);
    let mut evolved_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_statevector_evolve(statevector_native, circuit_native, &mut evolved_native) };
    check(status)?;
    let evolved_read = make_handle(evolved_native, library::qrace_statevector_free, "QraceStatevector", true, Some(library::qrace_statevector_get_memory_size));
    Ok(evolved_read)
}

#[napi(js_name = "qraceStatevectorExpectationValue")]
pub fn qrace_statevector_expectation_value(statevector: Option<&NativeHandle>, observable: Option<&NativeHandle>) -> Result<f64> {
    let statevector = share(statevector);
    let observable = share(observable);
    call_qrace_statevector_expectation_value(statevector, observable, false)
}

fn call_qrace_statevector_expectation_value(statevector: Option<Arc<Handle>>, observable: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&statevector, "QraceStatevector"), (&observable, "QraceSparsePauliOp")], is_waiting)?;
    let statevector_native = holds.get_pointer(&statevector);
    let observable_native = holds.get_pointer(&observable);
    let mut value_native: f64 = 0.0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_statevector_expectation_value(statevector_native, observable_native, &mut value_native) };
    check(status)?;
    let value_read = value_native;
    Ok(value_read)
}

#[napi(js_name = "qraceStatevectorFromLabel")]
pub fn qrace_statevector_from_label(label: Option<String>) -> Result<NativeHandle> {
    call_qrace_statevector_from_label(label)
}

fn call_qrace_statevector_from_label(label: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let label_native = arena.text(&label)?;
    let mut statevector_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_statevector_from_label(label_native, &mut statevector_native) };
    check(status)?;
    let statevector_read = make_handle(statevector_native, library::qrace_statevector_free, "QraceStatevector", true, Some(library::qrace_statevector_get_memory_size));
    Ok(statevector_read)
}

#[napi(js_name = "qraceStatevectorGetAmplitude")]
pub fn qrace_statevector_get_amplitude(statevector: Option<&NativeHandle>, index: f64) -> Result<QraceComplex> {
    let statevector = share(statevector);
    call_qrace_statevector_get_amplitude(statevector, index, false)
}

fn call_qrace_statevector_get_amplitude(statevector: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceComplex> {
    let holds = Holds::new(&[(&statevector, "QraceStatevector")], is_waiting)?;
    let statevector_native = holds.get_pointer(&statevector);
    let index_native = to_usize("index", index)?;
    let mut amplitude_native: QraceComplexNative = QraceComplexNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_statevector_get_amplitude(statevector_native, index_native, &mut amplitude_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let amplitude_read = unsafe { QraceComplex::from_native(&amplitude_native)? };
    Ok(amplitude_read)
}

#[napi(js_name = "qraceStatevectorGetAmplitudes")]
pub fn qrace_statevector_get_amplitudes(statevector: Option<&NativeHandle>) -> Result<Vec<QraceComplex>> {
    let statevector = share(statevector);
    call_qrace_statevector_get_amplitudes(statevector, false)
}

fn call_qrace_statevector_get_amplitudes(statevector: Option<Arc<Handle>>, is_waiting: bool) -> Result<Vec<QraceComplex>> {
    let holds = Holds::new(&[(&statevector, "QraceStatevector")], is_waiting)?;
    let statevector_native = holds.get_pointer(&statevector);
    let mut amplitudes_native: *const QraceComplexNative = ptr::null();
    let mut amplitude_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_statevector_get_amplitudes(statevector_native, &mut amplitudes_native, &mut amplitude_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let amplitudes_read_native = unsafe { read_array(amplitudes_native, amplitude_count_native) };
    let mut amplitudes_read = Vec::new();
    for item in &amplitudes_read_native {
        // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
        let read = unsafe { QraceComplex::from_native(item)? };
        amplitudes_read.push(read);
    }
    Ok(amplitudes_read)
}

#[napi(js_name = "qraceStatevectorGetMemorySize")]
pub fn qrace_statevector_get_memory_size(statevector: Option<&NativeHandle>) -> Result<f64> {
    let statevector = share(statevector);
    call_qrace_statevector_get_memory_size(statevector, false)
}

fn call_qrace_statevector_get_memory_size(statevector: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&statevector, "QraceStatevector")], is_waiting)?;
    let statevector_native = holds.get_pointer(&statevector);
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let returned = unsafe { library::qrace_statevector_get_memory_size(statevector_native) };
    let read = from_usize(returned);
    Ok(read)
}

#[napi(js_name = "qraceStatevectorGetProbabilities")]
pub fn qrace_statevector_get_probabilities(statevector: Option<&NativeHandle>) -> Result<Floats> {
    let statevector = share(statevector);
    call_qrace_statevector_get_probabilities(statevector, false)
}

fn call_qrace_statevector_get_probabilities(statevector: Option<Arc<Handle>>, is_waiting: bool) -> Result<Floats> {
    let holds = Holds::new(&[(&statevector, "QraceStatevector")], is_waiting)?;
    let statevector_native = holds.get_pointer(&statevector);
    let mut probabilities_native: *const f64 = ptr::null();
    let mut probabilities_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_statevector_get_probabilities(statevector_native, &mut probabilities_native, &mut probabilities_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let probabilities_read = Floats(unsafe { read_array(probabilities_native, probabilities_count_native) });
    Ok(probabilities_read)
}

#[napi(js_name = "qraceStatevectorMeasure")]
pub fn qrace_statevector_measure<'env>(env: &'env Env, statevector: Option<&NativeHandle>, qubits: Vec<f64>, seed: Option<BigInt>) -> Result<Object<'env>> {
    let statevector = share(statevector);
    let handles = vec![statevector.clone()];
    LongCall::start(env, handles, move || call_qrace_statevector_measure(statevector, qubits, seed, true))
}

fn call_qrace_statevector_measure(statevector: Option<Arc<Handle>>, qubits: Vec<f64>, seed: Option<BigInt>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&statevector, "QraceStatevector")], is_waiting)?;
    let statevector_native = holds.get_pointer(&statevector);
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(to_usize("qubits", *item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    let seed_native = match &seed {
        Some(given) => {
            let value = to_u64("seed", given)?;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let mut measured_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_statevector_measure(statevector_native, qubits_native, qubit_count_native, seed_native, &mut measured_native) };
    check(status)?;
    let measured_read = make_handle(measured_native, library::qrace_measured_state_free, "QraceMeasuredState", true, None);
    Ok(measured_read)
}

#[napi(js_name = "qraceStatevectorNumQubits")]
pub fn qrace_statevector_num_qubits(statevector: Option<&NativeHandle>) -> Result<f64> {
    let statevector = share(statevector);
    call_qrace_statevector_num_qubits(statevector, false)
}

fn call_qrace_statevector_num_qubits(statevector: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&statevector, "QraceStatevector")], is_waiting)?;
    let statevector_native = holds.get_pointer(&statevector);
    let mut num_qubits_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_statevector_num_qubits(statevector_native, &mut num_qubits_native) };
    check(status)?;
    let num_qubits_read = from_usize(num_qubits_native);
    Ok(num_qubits_read)
}

#[napi(js_name = "qraceStatevectorSampleCounts")]
pub fn qrace_statevector_sample_counts<'env>(env: &'env Env, statevector: Option<&NativeHandle>, shots: BigInt, seed: Option<BigInt>) -> Result<Object<'env>> {
    let statevector = share(statevector);
    let handles = vec![statevector.clone()];
    LongCall::start(env, handles, move || call_qrace_statevector_sample_counts(statevector, shots, seed, true))
}

fn call_qrace_statevector_sample_counts(statevector: Option<Arc<Handle>>, shots: BigInt, seed: Option<BigInt>, is_waiting: bool) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&statevector, "QraceStatevector")], is_waiting)?;
    let statevector_native = holds.get_pointer(&statevector);
    let shots_native = to_u64("shots", &shots)?;
    let seed_native = match &seed {
        Some(given) => {
            let value = to_u64("seed", given)?;
            arena.value(value)
        }
        None => ptr::null(),
    };
    let mut counts_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_statevector_sample_counts(statevector_native, shots_native, seed_native, &mut counts_native) };
    check(status)?;
    let counts_read = make_handle(counts_native, library::qrace_counts_free, "QraceCounts", true, None);
    Ok(counts_read)
}

#[napi(js_name = "qraceSvgOptionsNew")]
pub fn qrace_svg_options_new() -> Result<NativeHandle> {
    call_qrace_svg_options_new()
}

fn call_qrace_svg_options_new() -> Result<NativeHandle> {
    let mut options_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_svg_options_new(&mut options_native) };
    check(status)?;
    let options_read = make_handle(options_native, library::qrace_svg_options_free, "QraceSvgOptions", false, None);
    Ok(options_read)
}

#[napi(js_name = "qraceSvgOptionsSetFold")]
pub fn qrace_svg_options_set_fold(options: Option<&NativeHandle>, fold: f64) -> Result<()> {
    let options = share(options);
    call_qrace_svg_options_set_fold(options, fold, false)
}

fn call_qrace_svg_options_set_fold(options: Option<Arc<Handle>>, fold: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceSvgOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let fold_native = to_i32("fold", fold)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_svg_options_set_fold(options_native, fold_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceSvgOptionsSetScale")]
pub fn qrace_svg_options_set_scale(options: Option<&NativeHandle>, scale: f64) -> Result<()> {
    let options = share(options);
    call_qrace_svg_options_set_scale(options, scale, false)
}

fn call_qrace_svg_options_set_scale(options: Option<Arc<Handle>>, scale: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceSvgOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let scale_native = scale;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_svg_options_set_scale(options_native, scale_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceSvgOptionsSetTheme")]
pub fn qrace_svg_options_set_theme(options: Option<&NativeHandle>, theme: f64) -> Result<()> {
    let options = share(options);
    call_qrace_svg_options_set_theme(options, theme, false)
}

fn call_qrace_svg_options_set_theme(options: Option<Arc<Handle>>, theme: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceSvgOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let theme_native = check_enum("QraceTheme", &QRACE_THEME_VALUES, theme)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_svg_options_set_theme(options_native, theme_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceSvgOptionsSetWidth")]
pub fn qrace_svg_options_set_width(options: Option<&NativeHandle>, width: f64) -> Result<()> {
    let options = share(options);
    call_qrace_svg_options_set_width(options, width, false)
}

fn call_qrace_svg_options_set_width(options: Option<Arc<Handle>>, width: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceSvgOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let width_native = width;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_svg_options_set_width(options_native, width_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceTargetCopy")]
pub fn qrace_target_copy(target: Option<&NativeHandle>) -> Result<NativeHandle> {
    let target = share(target);
    call_qrace_target_copy(target, false)
}

fn call_qrace_target_copy(target: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&target, "QraceTarget")], is_waiting)?;
    let target_native = holds.get_pointer(&target);
    let mut copy_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_target_copy(target_native, &mut copy_native) };
    check(status)?;
    let copy_read = make_handle(copy_native, library::qrace_target_free, "QraceTarget", true, None);
    Ok(copy_read)
}

#[napi(js_name = "qraceTargetFromDeviceConfig")]
pub fn qrace_target_from_device_config(text: Option<String>) -> Result<NativeHandle> {
    call_qrace_target_from_device_config(text)
}

fn call_qrace_target_from_device_config(text: Option<String>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let text_native = arena.text(&text)?;
    let mut target_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_target_from_device_config(text_native, &mut target_native) };
    check(status)?;
    let target_read = make_handle(target_native, library::qrace_target_free, "QraceTarget", true, None);
    Ok(target_read)
}

#[napi(js_name = "qraceTargetGetCoupling")]
pub fn qrace_target_get_coupling(target: Option<&NativeHandle>, index: f64) -> Result<QraceCoupling> {
    let target = share(target);
    call_qrace_target_get_coupling(target, index, false)
}

fn call_qrace_target_get_coupling(target: Option<Arc<Handle>>, index: f64, is_waiting: bool) -> Result<QraceCoupling> {
    let holds = Holds::new(&[(&target, "QraceTarget")], is_waiting)?;
    let target_native = holds.get_pointer(&target);
    let index_native = to_usize("index", index)?;
    let mut coupling_native: QraceCouplingNative = QraceCouplingNative::zeroed();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_target_get_coupling(target_native, index_native, &mut coupling_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let coupling_read = unsafe { QraceCoupling::from_native(&coupling_native)? };
    Ok(coupling_read)
}

#[napi(js_name = "qraceTargetGetCouplingCount")]
pub fn qrace_target_get_coupling_count(target: Option<&NativeHandle>) -> Result<f64> {
    let target = share(target);
    call_qrace_target_get_coupling_count(target, false)
}

fn call_qrace_target_get_coupling_count(target: Option<Arc<Handle>>, is_waiting: bool) -> Result<f64> {
    let holds = Holds::new(&[(&target, "QraceTarget")], is_waiting)?;
    let target_native = holds.get_pointer(&target);
    let mut count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_target_get_coupling_count(target_native, &mut count_native) };
    check(status)?;
    let count_read = from_usize(count_native);
    Ok(count_read)
}

#[napi(js_name = "qraceTargetGetQubits")]
pub fn qrace_target_get_qubits(target: Option<&NativeHandle>) -> Result<Vec<f64>> {
    let target = share(target);
    call_qrace_target_get_qubits(target, false)
}

fn call_qrace_target_get_qubits(target: Option<Arc<Handle>>, is_waiting: bool) -> Result<Vec<f64>> {
    let holds = Holds::new(&[(&target, "QraceTarget")], is_waiting)?;
    let target_native = holds.get_pointer(&target);
    let mut qubits_native: *const usize = ptr::null();
    let mut qubit_count_native: usize = 0;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_target_get_qubits(target_native, &mut qubits_native, &mut qubit_count_native) };
    check(status)?;
    // SAFETY: the library wrote this, so its pointers are null or to what it says they are.
    let qubits_read_native = unsafe { read_array(qubits_native, qubit_count_native) };
    let mut qubits_read = Vec::new();
    for item in &qubits_read_native {
        let read = from_usize(*item);
        qubits_read.push(read);
    }
    Ok(qubits_read)
}

#[napi(js_name = "qraceTargetNew")]
pub fn qrace_target_new(num_qubits: f64, couplings: Vec<QraceCoupling>, basis_gates: Vec<Option<String>>) -> Result<NativeHandle> {
    call_qrace_target_new(num_qubits, couplings, basis_gates)
}

fn call_qrace_target_new(num_qubits: f64, couplings: Vec<QraceCoupling>, basis_gates: Vec<Option<String>>) -> Result<NativeHandle> {
    let arena = &mut Arena::default();
    let num_qubits_native = to_usize("num_qubits", num_qubits)?;
    let mut couplings_native = Vec::new();
    for item in &couplings {
        couplings_native.push(item.to_native(arena)?);
    }
    let couplings_native = arena.array(couplings_native);
    let coupling_count_native = get_length("coupling_count", &[couplings.len()])?;
    let mut basis_gates_native = Vec::new();
    for item in &basis_gates {
        basis_gates_native.push(arena.text(item)?);
    }
    let basis_gates_native = arena.array(basis_gates_native);
    let basis_gate_count_native = get_length("basis_gate_count", &[basis_gates.len()])?;
    let mut target_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_target_new(num_qubits_native, couplings_native, coupling_count_native, basis_gates_native, basis_gate_count_native, &mut target_native) };
    check(status)?;
    let target_read = make_handle(target_native, library::qrace_target_free, "QraceTarget", true, None);
    Ok(target_read)
}

#[napi(js_name = "qraceTranspile")]
pub fn qrace_transpile<'env>(env: &'env Env, circuit: Option<&NativeHandle>, target: Option<&NativeHandle>, options: Option<&NativeHandle>) -> Result<Object<'env>> {
    let circuit = share(circuit);
    let target = share(target);
    let options = share(options);
    let handles = vec![circuit.clone(), target.clone(), options.clone()];
    LongCall::start(env, handles, move || call_qrace_transpile(circuit, target, options, true))
}

fn call_qrace_transpile(circuit: Option<Arc<Handle>>, target: Option<Arc<Handle>>, options: Option<Arc<Handle>>, is_waiting: bool) -> Result<NativeHandle> {
    let holds = Holds::new(&[(&circuit, "QraceQuantumCircuit"), (&target, "QraceTarget"), (&options, "QraceTranspileOptions")], is_waiting)?;
    let circuit_native = holds.get_pointer(&circuit);
    let target_native = holds.get_pointer(&target);
    let options_native = holds.get_pointer(&options);
    let mut fitted_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_transpile(circuit_native, target_native, options_native, &mut fitted_native) };
    check(status)?;
    let fitted_read = make_handle(fitted_native, library::qrace_fitted_circuit_free, "QraceFittedCircuit", true, None);
    Ok(fitted_read)
}

#[napi(js_name = "qraceTranspileOptionsNew")]
pub fn qrace_transpile_options_new() -> Result<NativeHandle> {
    call_qrace_transpile_options_new()
}

fn call_qrace_transpile_options_new() -> Result<NativeHandle> {
    let mut options_native: *mut c_void = ptr::null_mut();
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_transpile_options_new(&mut options_native) };
    check(status)?;
    let options_read = make_handle(options_native, library::qrace_transpile_options_free, "QraceTranspileOptions", false, None);
    Ok(options_read)
}

#[napi(js_name = "qraceTranspileOptionsSetInitialLayout")]
pub fn qrace_transpile_options_set_initial_layout(options: Option<&NativeHandle>, qubits: Vec<f64>) -> Result<()> {
    let options = share(options);
    call_qrace_transpile_options_set_initial_layout(options, qubits, false)
}

fn call_qrace_transpile_options_set_initial_layout(options: Option<Arc<Handle>>, qubits: Vec<f64>, is_waiting: bool) -> Result<()> {
    let arena = &mut Arena::default();
    let holds = Holds::new(&[(&options, "QraceTranspileOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let mut qubits_native = Vec::new();
    for item in &qubits {
        qubits_native.push(to_usize("qubits", *item)?);
    }
    let qubits_native = arena.array(qubits_native);
    let qubit_count_native = get_length("qubit_count", &[qubits.len()])?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_transpile_options_set_initial_layout(options_native, qubits_native, qubit_count_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceTranspileOptionsSetOptimizationLevel")]
pub fn qrace_transpile_options_set_optimization_level(options: Option<&NativeHandle>, level: f64) -> Result<()> {
    let options = share(options);
    call_qrace_transpile_options_set_optimization_level(options, level, false)
}

fn call_qrace_transpile_options_set_optimization_level(options: Option<Arc<Handle>>, level: f64, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceTranspileOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let level_native = to_u8("level", level)?;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_transpile_options_set_optimization_level(options_native, level_native) };
    check(status)?;
    Ok(())
}

#[napi(js_name = "qraceTranspileOptionsSetShouldResetQubits")]
pub fn qrace_transpile_options_set_should_reset_qubits(options: Option<&NativeHandle>, should_reset_qubits: bool) -> Result<()> {
    let options = share(options);
    call_qrace_transpile_options_set_should_reset_qubits(options, should_reset_qubits, false)
}

fn call_qrace_transpile_options_set_should_reset_qubits(options: Option<Arc<Handle>>, should_reset_qubits: bool, is_waiting: bool) -> Result<()> {
    let holds = Holds::new(&[(&options, "QraceTranspileOptions")], is_waiting)?;
    let options_native = holds.get_pointer(&options);
    let should_reset_qubits_native = should_reset_qubits;
    // SAFETY: each pointer is null or to what lives until the call returns, as the library asks.
    let status = unsafe { library::qrace_transpile_options_set_should_reset_qubits(options_native, should_reset_qubits_native) };
    check(status)?;
    Ok(())
}
