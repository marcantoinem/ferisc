//! The WebAssembly exports: the page writes a request in this module's
//! memory, calls [`fw_call`] and reads the answer there.

use crate::chip::WasmChipDriver;
use crate::simulator::Simulator;
use std::cell::RefCell;

thread_local! {
    static SIMULATOR: RefCell<Simulator<WasmChipDriver>> =
        RefCell::new(Simulator::new(WasmChipDriver));
    /// The last answer.
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Memory for `len` bytes of request, for the page to fill.
#[unsafe(no_mangle)]
pub extern "C" fn fw_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len.max(1));
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

/// Runs the JSON request at `ptr`, which it frees; the answer is JSON at
/// [`fw_out_ptr`], [`fw_out_len`] bytes long, until the next call.
///
/// # Safety
///
/// `ptr` comes from [`fw_alloc`] with this `len`, was given to no other call,
/// and the page wrote its `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_call(ptr: *mut u8, len: usize) {
    // SAFETY: `fw_alloc` made the buffer as a `Vec` of this capacity, and its
    // `len` bytes are written.
    let request = unsafe { Vec::from_raw_parts(ptr, len, len.max(1)) };
    let answer = SIMULATOR.with_borrow_mut(|simulator| simulator.answer(&request));
    OUT.set(answer);
}

#[unsafe(no_mangle)]
pub extern "C" fn fw_out_ptr() -> *const u8 {
    OUT.with_borrow(|out| out.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn fw_out_len() -> usize {
    OUT.with_borrow(String::len)
}
