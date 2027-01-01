//! Scalar scores with unit costs. C uses bytes, Java uses UTF-16 units.
#![deny(unsafe_op_in_unsafe_fn)]
pub mod client;
mod core_ops;
pub mod portable;
#[cfg(all(feature = "rattle", unix))]
mod worker;
pub use core_ops::{score, Metric, MAX_UNITS};
use std::{panic::catch_unwind, slice};

// No foreign pointer is retained. A null pointer is valid only for length zero.
// SAFETY: caller guarantees n initialized, readable, aligned and immutable units
// in one live allocation for the duration of the synchronous call.
unsafe fn run<T: Copy + Into<u16> + std::panic::RefUnwindSafe>(
    op: u32,
    a: *const T,
    n: usize,
    b: *const T,
    m: usize,
) -> i32 {
    if n > MAX_UNITS || m > MAX_UNITS {
        return -2;
    }
    let kind = match op & !16 {
        0 => Metric::Edit,
        1 => Metric::Lcs,
        2 => Metric::LcsDistance,
        _ => return -1,
    };
    if n > 0 && (a.is_null() || !a.is_aligned()) || m > 0 && (b.is_null() || !b.is_aligned()) {
        return -1;
    }
    catch_unwind(|| {
        // SAFETY: valid buffers by caller contract, lengths bounded above.
        let x = if n == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(a, n) }
        };
        let y = if m == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(b, m) }
        };
        if op & 16 != 0 {
            #[cfg(all(feature = "rattle", unix))]
            {
                return worker::call((op & 3) as u8, x, y).unwrap_or(-4);
            }
            #[cfg(not(all(feature = "rattle", unix)))]
            {
                return -4;
            }
        }
        score(kind, x, y).map_or(-2, |v| v as i32)
    })
    .unwrap_or(-3)
}

/// # Safety
/// Each non-empty buffer must be valid for its stated length for this call.
#[no_mangle]
pub unsafe extern "C" fn tc_bytes_v1(
    op: u32,
    a: *const u8,
    n: usize,
    b: *const u8,
    m: usize,
) -> i32 {
    // SAFETY: same contract as run.
    unsafe { run(op, a, n, b, m) }
}
/// # Safety
/// Same contract as tc_bytes_v1 with aligned u16 buffers and lengths in units.
#[no_mangle]
pub unsafe extern "C" fn tc_u16_v1(
    op: u32,
    a: *const u16,
    n: usize,
    b: *const u16,
    m: usize,
) -> i32 {
    // SAFETY: same contract as run.
    unsafe { run(op, a, n, b, m) }
}
