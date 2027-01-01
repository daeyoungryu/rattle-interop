// SPDX-License-Identifier: MIT
//! Rust port, or a client for a trusted worker built from ../../rattle_interop/kernels/tripy.rt.
//! The original partial contracts do not apply to this compilation.
#![deny(unsafe_op_in_unsafe_fn)]
#[cfg(not(target_pointer_width = "64"))]
compile_error!("Use a 64-bit target");
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum Error {
    Invalid = 1,
    Unknown = 2,
    Limit = 3,
    Internal = 4,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Invalid => "invalid argument or rejected input",
            Self::Unknown => "unknown package or method",
            Self::Limit => "batch too large",
            Self::Internal => "unexpected response or internal failure",
        })
    }
}
impl std::error::Error for Error {}
pub const MAX: usize = 64 * 1024 * 1024;

pub const PACKAGE: &str = "tripy";
pub fn methods(name: &str) -> &'static [&'static str] {
    if name == PACKAGE {
        &["triangulate"]
    } else {
        &[]
    }
}
/// Run an explicitly configured local Rattle executable. Trust is required
/// for its absolute path and the working environment. No shell is involved.
#[cfg(feature = "rattle-worker")]
pub fn call(frame: &[u8]) -> Result<Vec<u8>, Error> {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    if frame.len() > MAX {
        return Err(Error::Limit);
    }
    let path =
        std::path::PathBuf::from(std::env::var_os("RATTLE_TRIPY_WORKER").ok_or(Error::Internal)?);
    if !path.is_absolute() || !path.is_file() {
        return Err(Error::Internal);
    }
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Error::Internal)?;
    let mut input = child.stdin.take().ok_or(Error::Internal)?;
    let output = child.stdout.take().ok_or(Error::Internal)?;
    // Read and write concurrently so even a large request can make progress.
    std::thread::scope(|s| {
        let writer = s.spawn(move || input.write_all(frame));
        let reader = s.spawn(move || {
            let mut data = Vec::new();
            output
                .take(MAX as u64 + 1)
                .read_to_end(&mut data)
                .map(|_| data)
        });
        let start = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(exit)) => break exit,
                Ok(None) if start.elapsed() < Duration::from_secs(60) => {
                    std::thread::sleep(Duration::from_micros(250))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Error::Internal);
                }
            }
        };
        if status.code() == Some(2) {
            return Err(Error::Invalid);
        }
        if !status.success() {
            return Err(Error::Internal);
        }
        writer
            .join()
            .map_err(|_| Error::Internal)?
            .map_err(|_| Error::Internal)?;
        let bytes = reader
            .join()
            .map_err(|_| Error::Internal)?
            .map_err(|_| Error::Internal)?;
        if bytes.len() > MAX {
            return Err(Error::Limit);
        }
        Ok(bytes)
    })
}

#[cfg(not(feature = "rattle-worker"))]
/// Run a single binary frame matching the worker in ../../rattle_interop/kernels/tripy.rt.
pub fn call(frame: &[u8]) -> Result<Vec<u8>, Error> {
    if frame.len() > MAX {
        return Err(Error::Limit);
    }
    let output = std::panic::catch_unwind(|| kernel::run(frame)).map_err(|_| Error::Internal)??;
    if output.len() > MAX {
        return Err(Error::Limit);
    }
    Ok(output)
}
/// Accept a UTF-8 request object. Return the JSON-encoded result.
pub fn json(input: &[u8]) -> Result<Vec<u8>, Error> {
    std::panic::catch_unwind(|| bridge::dispatch(input)).map_err(|_| Error::Internal)?
}
fn invoke(mode: i32, data: &[u8]) -> Result<Vec<u8>, Error> {
    match mode {
        0 => call(data),
        1 => json(data),
        _ => Err(Error::Invalid),
    }
}
#[cfg(not(feature = "rattle-worker"))]
mod kernel {
    // Standard Rust port of ../../rattle_interop/kernels/tripy.rt. Input errors return to the caller.
    // SPDX-License-Identifier: MIT
    use std::collections::VecDeque;

    mod orientation {

        pub fn above(area: u64, bound: u64) -> bool {
            area > bound
        }
    }

    type P = (i64, i64);
    fn cross(a: P, b: P, c: P) -> i64 {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    }

    fn intersects(a: P, b: P, c: P, d: P) -> bool {
        if a.0.max(b.0) < c.0.min(d.0)
            || c.0.max(d.0) < a.0.min(b.0)
            || a.1.max(b.1) < c.1.min(d.1)
            || c.1.max(d.1) < a.1.min(b.1)
        {
            return false;
        }
        cross(a, b, c).signum() * cross(a, b, d).signum() <= 0
            && cross(c, d, a).signum() * cross(c, d, b).signum() <= 0
    }

    fn ear(ring: &[P], i: usize) -> bool {
        let n = ring.len();
        let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
        // The signed cross product lies in [-8e12, 8e12]. Shift both operands
        // into the nonnegative domain of the proved predicate.
        let bias = 8_000_000_000_000i64;
        if !orientation::above((cross(a, b, c) + bias) as u64, bias as u64) {
            return false;
        }
        let xlo = a.0.min(b.0).min(c.0);
        let xhi = a.0.max(b.0).max(c.0);
        let ylo = a.1.min(b.1).min(c.1);
        let yhi = a.1.max(b.1).max(c.1);
        for &p in ring {
            if p.0 < xlo || p.0 > xhi || p.1 < ylo || p.1 > yhi {
                continue;
            }
            if p != a
                && p != b
                && p != c
                && cross(a, b, p) >= 0
                && cross(b, c, p) >= 0
                && cross(c, a, p) >= 0
            {
                return false;
            }
        }
        true
    }

    pub(super) fn run(frame: &[u8]) -> Result<Vec<u8>, crate::Error> {
        use crate::Error::Invalid;
        if frame.len() >= 16385 {
            return Err(Invalid);
        }
        let data = frame;
        if data.len() < 24 || data.len() % 8 != 0 {
            return Err(Invalid);
        }
        let mut ring: Vec<P> = data
            .chunks_exact(8)
            .map(|r| {
                (
                    i32::from_le_bytes(r[..4].try_into().unwrap()) as i64,
                    i32::from_le_bytes(r[4..].try_into().unwrap()) as i64,
                )
            })
            .collect();
        if ring
            .iter()
            .any(|&(x, y)| x.abs() > 1000000 || y.abs() > 1000000)
        {
            return Err(Invalid);
        }
        let n = ring.len();
        let mut total = 0i64;
        for i in 0..n {
            let a = ring[i];
            let b = ring[(i + 1) % n];
            if cross(a, b, ring[(i + 2) % n]) == 0 {
                return Err(Invalid);
            }
            total += a.0 * b.1 - b.0 * a.1;
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                if intersects(a, b, ring[j], ring[(j + 1) % n]) {
                    return Err(Invalid);
                }
            }
        }
        if total == 0 {
            return Err(Invalid);
        }
        if total < 0 {
            ring.reverse();
        }
        let mut ready: VecDeque<P> = (0..n).filter(|&i| ear(&ring, i)).map(|i| ring[i]).collect();
        let mut out = Vec::new();
        let mut sum = 0i64;
        while ring.len() >= 3 {
            let b = ready.pop_front().ok_or(Invalid)?;
            let i = ring.iter().position(|&p| p == b).ok_or(Invalid)?;
            if !ear(&ring, i) {
                return Err(Invalid);
            }
            let a = ring[(i + ring.len() - 1) % ring.len()];
            let c = ring[(i + 1) % ring.len()];
            sum += cross(a, b, c);
            for (x, y) in [a, b, c] {
                out.extend_from_slice(&(x as i32).to_le_bytes());
                out.extend_from_slice(&(y as i32).to_le_bytes());
            }
            ring.remove(i);
            let m = ring.len();
            if m > 3 {
                for k in [(i + m - 1) % m, i % m] {
                    let vertex = ring[k];
                    if ear(&ring, k) {
                        if !ready.contains(&vertex) {
                            ready.push_back(vertex);
                        }
                    } else {
                        ready.retain(|&p| p != vertex);
                    }
                }
            }
        }
        if sum != total.abs() {
            return Err(Invalid);
        }
        Ok(out)
    }
}
#[allow(dead_code, unused_variables, unused_mut)]
mod bridge {
    use crate::{Error, Error::*};
    use serde_json::{json, Value as V};
    type R<T> = Result<T, Error>;
    const MAX_JSON: usize = 16 * 1024 * 1024;
    macro_rules! require {
        ($e:expr) => {
            if !($e) {
                return Err(Invalid);
            }
        };
    }
    fn array(v: &V) -> R<&[V]> {
        v.as_array().map(Vec::as_slice).ok_or(Invalid)
    }
    fn row(v: &V, n: usize) -> R<&[V]> {
        let x = array(v)?;
        require!(x.len() == n);
        Ok(x)
    }
    fn text(v: &V) -> R<&str> {
        v.as_str().ok_or(Invalid)
    }
    fn num(v: &V) -> R<u32> {
        v.as_u64().and_then(|x| x.try_into().ok()).ok_or(Invalid)
    }
    fn int(v: &V) -> R<i32> {
        v.as_i64().and_then(|x| x.try_into().ok()).ok_or(Invalid)
    }
    fn real(v: &V) -> R<f64> {
        v.as_f64().filter(|x| x.is_finite()).ok_or(Invalid)
    }
    fn word(b: &mut Vec<u8>, v: u32) {
        b.extend(v.to_le_bytes())
    }
    fn words(b: &mut Vec<u8>, a: &[u32]) {
        for &v in a {
            word(b, v)
        }
    }
    fn dbl(b: &mut Vec<u8>, v: f64) {
        b.extend(v.to_le_bytes())
    }
    fn header(b: &mut Vec<u8>, op: u32, n: usize, m: usize) {
        words(b, &[op, n as u32, m as u32])
    }
    fn pad(b: &mut Vec<u8>) {
        b.resize(b.len().next_multiple_of(4), 0)
    }
    fn string(b: Vec<u8>) -> R<String> {
        String::from_utf8(b).map_err(|_| Internal)
    }
    fn scalar(x: f64) -> V {
        if x.is_finite() {
            json!(x)
        } else if x.is_sign_positive() {
            json!("inf")
        } else {
            json!("-inf")
        }
    }
    fn unicode(b: &mut Vec<u8>, s: &str) {
        for c in s.chars() {
            word(b, c as u32)
        }
    }
    fn whitespace(c: char) -> bool {
        c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
    }
    fn budget(b: &[u8]) -> R<()> {
        if b.len() > MAX_JSON {
            Err(Limit)
        } else {
            Ok(())
        }
    }
    fn ascii_word(s: &str, max: usize) -> bool {
        !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_lowercase())
    }
    fn split32(b: &[u8]) -> R<Vec<u32>> {
        if b.len() % 4 != 0 {
            return Err(Internal);
        }
        Ok(b.chunks_exact(4)
            .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
            .collect())
    }
    fn floats(b: &[u8]) -> R<Vec<f64>> {
        if b.len() % 8 != 0 {
            return Err(Internal);
        }
        Ok(b.chunks_exact(8)
            .map(|x| f64::from_le_bytes(x.try_into().unwrap()))
            .collect())
    }
    fn truth(b: &[u8]) -> R<V> {
        if b.iter().any(|&n| n > 1) {
            return Err(Internal);
        }
        Ok(V::Array(b.iter().map(|&x| json!(x == 1)).collect()))
    }
    pub(crate) fn dispatch(payload: &[u8]) -> R<Vec<u8>> {
        budget(payload)?;
        let v: V = serde_json::from_slice(payload).map_err(|_| Invalid)?;
        let obj = v.as_object().ok_or(Invalid)?;
        require!(obj
            .keys()
            .all(|k| matches!(k.as_str(), "package" | "args" | "method")));
        let name = text(&v["package"])?;
        let methods = crate::methods(name);
        if methods.is_empty() {
            return Err(Unknown);
        }
        let m = if let Some(method) = obj.get("method") {
            text(method)?
        } else {
            methods[0]
        };
        if !methods.contains(&m) {
            return Err(Unknown);
        }
        let a = array(&v["args"])?;
        let got = eval(name, m, a)?;
        let result = serde_json::to_vec(&got).map_err(|_| Internal)?;
        if result.len() > crate::MAX {
            return Err(Limit);
        }
        Ok(result)
    }
    fn eval(name: &str, m: &str, a: &[V]) -> R<V> {
        require!((1..=1).contains(&a.len()));
        let run = |b: &[u8]| -> R<Vec<u8>> {
            budget(b)?;
            crate::call(b)
        };
        let mut b = Vec::new();
        let opt = |i: usize, d: u32| -> R<u32> { a.get(i).map_or(Ok(d), num) };
        let empty = || -> R<V> { Ok(json!([])) };
        let rows = array(&a[0])?;
        let n = rows.len();
        match name {
            "tripy" => {
                require!((3..=if name == "tripy" { 2048 } else { 100000 }).contains(&n));
                for p in rows {
                    for x in row(p, 2)? {
                        let k = int(x)?;
                        require!(k.unsigned_abs() <= 1000000);
                        word(&mut b, k as u32)
                    }
                }
                let out = run(&b)?;
                if name == "tripy" {
                    Ok(V::Array(
                        split32(&out)?
                            .chunks_exact(6)
                            .map(|x| {
                                V::Array(
                                    x.chunks_exact(2)
                                        .map(|p| json!([p[0] as i32, p[1] as i32]))
                                        .collect(),
                                )
                            })
                            .collect(),
                    ))
                } else {
                    Ok(V::Array(floats(&out)?.into_iter().map(scalar).collect()))
                }
            }
            _ => Err(Unknown),
        }
    }
}
mod ffi {
    //! C ABI. Output ownership crosses the boundary once. No shared scratch buffers.
    use crate::Error;
    use std::{panic::catch_unwind, ptr, slice};
    #[repr(C)]
    pub struct Buffer {
        data: *mut u8,
        len: usize,
    }
    impl Buffer {
        fn empty() -> Self {
            Self {
                data: ptr::null_mut(),
                len: 0,
            }
        }
    }
    #[no_mangle]
    pub extern "C" fn rattle_tripy_abi_version() -> u32 {
        2
    }
    unsafe fn bytes<'a>(p: *const u8, n: usize, limit: usize) -> Result<&'a [u8], Error> {
        if n > limit {
            return Err(Error::Limit);
        }
        if n == 0 {
            return Ok(&[]);
        }
        if p.is_null() {
            return Err(Error::Invalid);
        }
        Ok(unsafe { slice::from_raw_parts(p, n) })
    }
    /// # Safety
    /// Input pointers cover their indicated lengths for this call. Output must
    /// point to an aligned, empty, writable buffer disjoint from every input.
    #[no_mangle]
    pub unsafe extern "C" fn rattle_tripy_invoke(
        mode: i32,
        data: *const u8,
        n: usize,
        out: *mut Buffer,
    ) -> i32 {
        if out.is_null() || !out.is_aligned() {
            return Error::Invalid as i32;
        }
        unsafe { ptr::write(out, Buffer::empty()) }
        match catch_unwind(|| unsafe { crate::invoke(mode, bytes(data, n, crate::MAX)?) }) {
            Ok(Ok(v)) => {
                if !v.is_empty() {
                    let len = v.len();
                    let data = Box::into_raw(v.into_boxed_slice()) as *mut u8;
                    unsafe { ptr::write(out, Buffer { data, len }) }
                }
                0
            }
            Ok(Err(e)) => e as i32,
            Err(_) => Error::Internal as i32,
        }
    }
    /// # Safety
    /// Only release a buffer returned by this library. Do not copy or edit its fields.
    #[no_mangle]
    pub unsafe extern "C" fn rattle_tripy_free(out: *mut Buffer) {
        if out.is_null() || !out.is_aligned() {
            return;
        }
        let v = unsafe { ptr::replace(out, Buffer::empty()) };
        if !v.data.is_null() {
            unsafe { drop(Box::from_raw(ptr::slice_from_raw_parts_mut(v.data, v.len))) }
        }
    }
}
mod jni {
    //! JNI byte arrays avoid modified UTF-8 and do not pin Java heap pointers.
    use crate::Error;
    use jni_sys::{jbyteArray, jclass, jint, JNIEnv};
    use std::{panic::catch_unwind, ptr};
    unsafe fn read(env: *mut JNIEnv, array: jbyteArray, limit: usize) -> Result<Vec<u8>, Error> {
        if array.is_null() {
            return Err(Error::Invalid);
        }
        let api = unsafe { &**env };
        let len = unsafe { api.GetArrayLength.unwrap()(env, array) };
        if len < 0 || len as usize > limit {
            return Err(Error::Limit);
        }
        let mut bytes = vec![0u8; len as usize];
        if len > 0 {
            unsafe {
                api.GetByteArrayRegion.unwrap()(env, array, 0, len, bytes.as_mut_ptr().cast())
            }
        }
        if unsafe { api.ExceptionCheck.unwrap()(env) } != 0 {
            return Err(Error::Internal);
        }
        Ok(bytes)
    }
    /// # Safety
    /// Only for the matching static native method in org.rattle.tripy.RattleTripy.
    #[no_mangle]
    pub unsafe extern "system" fn Java_org_rattle_tripy_RattleTripy_invoke0(
        env: *mut JNIEnv,
        _class: jclass,
        mode: jint,
        data: jbyteArray,
    ) -> jbyteArray {
        let api = unsafe { &**env };
        let reply = catch_unwind(|| unsafe { crate::invoke(mode, &read(env, data, crate::MAX)?) })
            .unwrap_or(Err(Error::Internal));
        unsafe {
            if api.ExceptionCheck.unwrap()(env) != 0 {
                return ptr::null_mut();
            }
            match reply {
                Ok(v) => {
                    let arr = api.NewByteArray.unwrap()(env, v.len() as i32);
                    if !arr.is_null() && !v.is_empty() {
                        api.SetByteArrayRegion.unwrap()(
                            env,
                            arr,
                            0,
                            v.len() as i32,
                            v.as_ptr().cast(),
                        )
                    }
                    arr
                }
                Err(e) => {
                    let class = match e {
                        Error::Internal => c"java/lang/IllegalStateException",
                        _ => c"java/lang/IllegalArgumentException",
                    };
                    let ty = api.FindClass.unwrap()(env, class.as_ptr());
                    if !ty.is_null() {
                        let msg = match e {
                            Error::Invalid => c"Rejected input",
                            Error::Unknown => c"Unknown package or method",
                            Error::Limit => c"Batch too large",
                            Error::Internal => c"Unexpected core result",
                        };
                        api.ThrowNew.unwrap()(env, ty, msg.as_ptr());
                    }
                    ptr::null_mut()
                }
            }
        }
    }
}
