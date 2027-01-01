// SPDX-License-Identifier: MIT
#[allow(dead_code)]
mod core;
pub use core::estimate_v11;

/// Return zero on success, 1 for out-of-domain values and 2 for invalid framing.
/// The output is written only on success. A zero-length input may be null.
///
/// # Safety
/// For n > 0, data must be aligned, initialized and readable for n doubles.
/// out must be aligned and writable for one double. Neither buffer may be
/// concurrently accessed or overlap the other during this call.
#[no_mangle]
pub unsafe extern "C" fn rattle_psquare_v11(
    data: *const f64, n: usize, percentile: f64, out: *mut f64,
) -> i32 {
    if n > 1_000_000 || out.is_null() || !out.is_aligned() ||
        (n > 0 && (data.is_null() || !data.is_aligned())) { return 2; }
    let xs = if n == 0 { &[] } else {
        // SAFETY: See the caller obligations above. The length is bounded.
        unsafe { std::slice::from_raw_parts(data, n) }
    };
    match estimate_v11(xs, percentile) {
        Some(answer) => {
            // SAFETY: The caller provides a writable output.
            unsafe { out.write(answer); }
            0
        }
        None => 1
    }
}
