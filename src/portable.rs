// SPDX-License-Identifier: MIT
//! Portable Rust equivalents of four worker kernels. No Rattle proof transfers
//! to this crate. Compare outputs with the frozen workers before deployment.
#![deny(unsafe_op_in_unsafe_fn)]
use std::{
    panic::{catch_unwind, UnwindSafe},
    slice, str,
};

/// DTW, full grid, absolute u32 differences, no normalization.
pub fn dtw(a: &[u32], b: &[u32]) -> Option<u64> {
    if a.is_empty() || b.is_empty() || a.len().max(b.len()) > 4096 {
        return None;
    }
    let mut row = vec![u64::MAX; b.len() + 1];
    row[0] = 0;
    for &x in a {
        let mut diag = row[0];
        row[0] = u64::MAX;
        for (j, &y) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = diag.min(above).min(row[j]) + u64::from(x.abs_diff(y));
            diag = above;
        }
    }
    Some(row[b.len()])
}
/// PMTiles Z/X/Y to ordinal, including the prefix of all lower zooms.
pub fn tile_id(z: u32, mut x: u32, mut y: u32) -> Option<u64> {
    if z > 31 || x >> z != 0 || y >> z != 0 {
        return None;
    }
    let mut id = 0u64;
    for level in (0..z).rev() {
        let mask = 1u32 << level;
        let right = x & mask != 0;
        let upper = y & mask != 0;
        let order = if right {
            if upper {
                2
            } else {
                3
            }
        } else if upper {
            1
        } else {
            0
        };
        id = 4 * id + order;
        if !upper {
            if right {
                x = !x;
                y = !y;
            }
            std::mem::swap(&mut x, &mut y);
        }
    }
    Some(id + ((1u64 << (2 * z)) - 1) / 3)
}
/// Unit-cost edit distance over Unicode scalar values. No normalization.
pub fn edit(a: &str, b: &str) -> Option<u32> {
    if a.len().max(b.len()) > 16384 {
        return None;
    }
    let (n, m) = (a.chars().count(), b.chars().count());
    if n.max(m) > 4096 {
        return None;
    }
    let (a, b) = if n >= m { (a, b) } else { (b, a) };
    let b: Vec<_> = b.chars().collect();
    let mut row: Vec<u32> = (0..=b.len() as u32).collect();
    for x in a.chars() {
        let mut diag = row[0];
        row[0] += 1;
        for (j, &y) in b.iter().enumerate() {
            let top = row[j + 1];
            row[j + 1] = (diag + u32::from(x != y)).min(top.min(row[j]) + 1);
            diag = top;
        }
    }
    Some(row[b.len()])
}
/// Validate 1..=128 ASCII digits including the check digit.
pub fn luhn(s: &[u8]) -> Option<bool> {
    if s.is_empty() || s.len() > 128 {
        return None;
    }
    let (mut plain, mut doubled) = (0u32, 0u32);
    for &b in s {
        if !b.is_ascii_digit() {
            return None;
        }
        let d = u32::from(b - b'0');
        (plain, doubled) = (doubled + d, plain + if d < 5 { 2 * d } else { 2 * d - 9 });
    }
    Some(plain % 10 == 0)
}
fn status(f: impl FnOnce() -> Option<u64> + UnwindSafe) -> i64 {
    match catch_unwind(f) {
        Ok(Some(v)) => v as i64,
        Ok(None) => -1,
        Err(_) => -2,
    }
}
// SAFETY: each nonempty input is a single live allocation, immutable for
// the duration of the call. A null pointer is permitted for zero length.
unsafe fn checked<'a, T>(p: *const T, n: usize, max: usize) -> Option<&'a [T]> {
    if n == 0 {
        return Some(&[]);
    }
    if n > max || p.is_null() || !p.is_aligned() {
        return None;
    }
    Some(unsafe { slice::from_raw_parts(p, n) })
}
#[no_mangle]
pub extern "C" fn rp_abi_version() -> u32 {
    1
}
#[no_mangle]
pub extern "C" fn rp_tile_id(z: u32, x: u32, y: u32) -> i64 {
    status(|| tile_id(z, x, y))
}
/// # Safety
/// Provide aligned, readable arrays of an and bn u32 values until return.
#[no_mangle]
pub unsafe extern "C" fn rp_dtw(a: *const u32, an: usize, b: *const u32, bn: usize) -> i64 {
    status(|| unsafe { dtw(checked(a, an, 4096)?, checked(b, bn, 4096)?) })
}
/// # Safety
/// Provide readable UTF-8 buffers of an and bn bytes until return.
#[no_mangle]
pub unsafe extern "C" fn rp_edit_utf8(a: *const u8, an: usize, b: *const u8, bn: usize) -> i64 {
    status(|| unsafe {
        let a = str::from_utf8(checked(a, an, 16384)?).ok()?;
        let b = str::from_utf8(checked(b, bn, 16384)?).ok()?;
        edit(a, b).map(u64::from)
    })
}
/// # Safety
/// Provide a readable buffer of n bytes until return.
#[no_mangle]
pub unsafe extern "C" fn rp_luhn(s: *const u8, n: usize) -> i64 {
    status(|| unsafe { luhn(checked(s, n, 128)?).map(u64::from) })
}

// Finish only after every record validated. No partially updated output on errors.
unsafe fn finish<T: Copy>(v: Vec<T>, out: *mut T, cap: usize) -> Option<u64> {
    if v.is_empty() {
        return Some(0);
    }
    if out.is_null() || !out.is_aligned() || cap < v.len() {
        return None;
    }
    // SAFETY: The caller guarantees a writable buffer of cap items.
    unsafe {
        std::ptr::copy_nonoverlapping(v.as_ptr(), out, v.len());
    }
    Some(v.len() as u64)
}
/// # Safety
/// Provide count consecutive, aligned u32 triples and a disjoint, writable
/// aligned output of cap u64s. The return count is in records, not bytes.
#[no_mangle]
pub unsafe extern "C" fn rp_tiles_batch(
    xyz: *const u32,
    count: usize,
    out: *mut u64,
    cap: usize,
) -> i64 {
    status(|| unsafe {
        if count > 250000 || cap < count {
            return None;
        }
        let rows = checked(xyz, 3 * count, 750000)?;
        let mut v = Vec::with_capacity(count);
        for t in rows.chunks_exact(3) {
            v.push(tile_id(t[0], t[1], t[2])?);
        }
        finish(v, out, cap)
    })
}
/// # Safety
/// Provide count*width readable bytes and cap disjoint writable bytes.
/// Leading zeroes are meaningful. There are no separators or terminators.
#[no_mangle]
pub unsafe extern "C" fn rp_luhn_fixed(
    data: *const u8,
    count: usize,
    width: usize,
    out: *mut u8,
    cap: usize,
) -> i64 {
    status(|| unsafe {
        if count > 500000 || width == 0 || width > 128 || cap < count {
            return None;
        }
        let rows = checked(data, count * width, 16 * 1024 * 1024)?;
        let mut v = Vec::with_capacity(count);
        for t in rows.chunks_exact(width) {
            v.push(u8::from(luhn(t)?));
        }
        finish(v, out, cap)
    })
}
