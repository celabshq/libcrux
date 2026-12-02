//! Helpers for testing zeroization in other libcrux crates.
//!
//! Only available with the `_testing-apis` feature. Not part of the stable API.

#![allow(unsafe_code)]

use core::mem::size_of;

/// Drop `*ptr` in place and check that its memory is all zero afterwards.
///
/// Panics if the memory is already all zero before the drop, since the check
/// would then pass trivially.
///
/// # Safety
/// - `ptr` must point to a valid, properly aligned value of type `T`, and its
///   memory must stay allocated after the drop (e.g. the value lives in a
///   [`ManuallyDrop`](core::mem::ManuallyDrop)).
/// - The value must not be dropped or used again afterwards.
/// - `T` must not contain padding or other uninitialized bytes, before or after
///   the drop, because every byte is read (reading uninitialized bytes is
///   undefined behaviour). Callers should assert this with a `size_of` check.
pub unsafe fn wiped_on_drop<T>(ptr: *mut T) -> bool {
    let bytes = ptr.cast::<u8>();
    // SAFETY: the caller guarantees that all `size_of::<T>()` bytes behind
    // `ptr` are allocated and initialized.
    let all_zero = || (0..size_of::<T>()).all(|i| unsafe { bytes.add(i).read_volatile() } == 0);
    assert!(!all_zero(), "value is already all zero before drop");
    // SAFETY: the caller guarantees `ptr` is valid and not dropped again.
    unsafe { core::ptr::drop_in_place(ptr) };
    all_zero()
}
