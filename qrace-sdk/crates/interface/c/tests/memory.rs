// This code is part of alqontrol.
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

//! What the library allocates, its caller can free: once every text and handle is freed,
//! nothing is left.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ffi::c_char;
use std::ptr;

use alqontrol_c::*;

thread_local! {
    /// How many blocks of memory this thread has allocated and not freed. The library works
    /// on the thread that calls it, so what the test's thread holds is what the library holds.
    static LIVE_BLOCKS: Cell<isize> = const { Cell::new(0) };
}

/// The system's allocator, which also counts what each thread holds.
struct CountingAllocator;

/// Every allocation of this test binary, the library's among them, goes through the value
/// that `#[global_allocator]` marks.
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

// SAFETY: memory is allocated and freed by the system's allocator, as it is without this.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE_BLOCKS.set(LIVE_BLOCKS.get() + 1);
        // SAFETY: what the caller guarantees is what the system's allocator asks for.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        LIVE_BLOCKS.set(LIVE_BLOCKS.get() - 1);
        // SAFETY: as above.
        unsafe { System.dealloc(block, layout) }
    }
}

#[test]
fn nothing_is_left_once_every_text_and_handle_is_freed() {
    // The first use allocates what a thread keeps: its last error.
    use_the_library();
    let live_blocks_before = LIVE_BLOCKS.get();

    use_the_library();

    assert_eq!(LIVE_BLOCKS.get(), live_blocks_before);
}

/// Calls every function that allocates, one that fails among them, and frees what each gave.
fn use_the_library() {
    let mut formatted: *mut c_char = ptr::null_mut();
    // SAFETY: the text is zero-terminated, `formatted` can be written to, and what it is given
    // is freed once.
    unsafe {
        assert_eq!(
            alq_format_qasm(c"qubit q; h q;".as_ptr(), &mut formatted),
            AlqStatus::ALQ_OK
        );
        alq_free_string(formatted);
        assert_eq!(
            alq_format_qasm(c"qubit q; h q".as_ptr(), &mut formatted),
            AlqStatus::ALQ_INVALID_INPUT
        );
    }
}
