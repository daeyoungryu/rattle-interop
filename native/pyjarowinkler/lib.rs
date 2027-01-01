// SPDX-License-Identifier: MIT
//! Rust port, or a client for a trusted worker built from ../../rattle_interop/kernels/pyjarowinkler.rt.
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

pub const PACKAGE: &str = "pyjarowinkler";
pub fn methods(name: &str) -> &'static [&'static str] {
    if name == PACKAGE {
        &["similarities"]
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
    let path = std::path::PathBuf::from(
        std::env::var_os("RATTLE_PYJAROWINKLER_WORKER").ok_or(Error::Internal)?,
    );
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
/// Run a single binary frame matching the worker in ../../rattle_interop/kernels/pyjarowinkler.rt.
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
    // Standard Rust port of ../../rattle_interop/kernels/pyjarowinkler.rt. Input errors return to the caller.
    // SPDX-License-Identifier: MIT

    mod winkler {

        pub fn prefix(n: u32) -> u32 {
            if n > 4 {
                4
            } else {
                n
            }
        }
    }

    fn score(a: &[char], b: &[char]) -> f64 {
        if a == b {
            return 1.0;
        }
        let reach = (b.len() / 2).saturating_sub(1);
        let mut used = [false; 128];
        let mut aligned = Vec::with_capacity(a.len());
        for (i, &ch) in a.iter().enumerate() {
            let from = i.saturating_sub(reach);
            let stop = b.len().min(i + reach + 1);
            for j in from..stop {
                if !used[j] && ch == b[j] {
                    used[j] = true;
                    aligned.push(ch);
                    break;
                }
            }
        }
        if aligned.is_empty() {
            return 0.0;
        }
        let ordered = b
            .iter()
            .enumerate()
            .filter_map(|(j, ch)| used[j].then_some(ch));
        let misses = aligned.iter().zip(ordered).filter(|(l, r)| l != r).count();
        let m = aligned.len() as f64;
        let jaro = (m / a.len() as f64 + m / b.len() as f64 + (m - (misses / 2) as f64) / m) / 3.0;
        let prefix = a.iter().zip(b).take_while(|(l, r)| l == r).count();
        jaro + winkler::prefix(prefix as u32) as f64 * 0.1 * (1.0 - jaro)
    }

    fn read_text(data: &[u8], pos: &mut usize) -> Result<Vec<char>, crate::Error> {
        use crate::Error::Invalid;
        if *pos + 2 > data.len() {
            return Err(Invalid);
        }
        let n = u16::from_le_bytes([data[*pos], data[*pos + 1]]) as usize;
        *pos += 2;
        if n > 512 || *pos + n > data.len() {
            return Err(Invalid);
        }
        let s = std::str::from_utf8(&data[*pos..*pos + n]).map_err(|_| Invalid)?;
        *pos += n;
        let chars: Vec<char> = s.chars().collect();
        if chars.len() > 128 {
            return Err(Invalid);
        }
        Ok(chars)
    }

    pub(super) fn run(frame: &[u8]) -> Result<Vec<u8>, crate::Error> {
        use crate::Error::Invalid;
        if frame.len() >= 8388609 {
            return Err(Invalid);
        }
        let data = frame;
        if data.is_empty() || data.len() > 8388608 {
            return Err(Invalid);
        }
        let mut out = Vec::new();
        let mut pos = 0usize;
        while pos < data.len() {
            if out.len() >= 800000 {
                return Err(Invalid);
            }
            let a = read_text(data, &mut pos)?;
            let b = read_text(data, &mut pos)?;
            let s = if a.len() <= b.len() {
                score(&a, &b)
            } else {
                score(&b, &a)
            };
            out.extend_from_slice(&s.to_le_bytes());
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
        require!((1..=2).contains(&a.len()));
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
            "pyjarowinkler" => {
                let p = opt(1, 2)? as usize;
                require!(n <= 100000 && p <= 15);
                if n == 0 {
                    return empty();
                }
                for t in rows {
                    for v in row(t, 2)? {
                        let s = text(v)?;
                        require!(s.chars().count() <= 128);
                        let s = if name == "ngram" {
                            s
                        } else {
                            s.trim_matches(whitespace)
                        };
                        b.extend((s.len() as u16).to_le_bytes());
                        b.extend(s.bytes())
                    }
                }
                let v = floats(&run(&b)?)?;
                if name == "ngram" {
                    Ok(json!(v))
                } else {
                    Ok(V::Array(
                        v.iter()
                            .map(|x| json!(format!("{x:.p$}").parse::<f64>().unwrap()))
                            .collect(),
                    ))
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
    pub extern "C" fn rattle_pyjarowinkler_abi_version() -> u32 {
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
    pub unsafe extern "C" fn rattle_pyjarowinkler_invoke(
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
    pub unsafe extern "C" fn rattle_pyjarowinkler_free(out: *mut Buffer) {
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
    /// Only for the matching static native method in org.rattle.pyjarowinkler.RattlePyjarowinkler.
    #[no_mangle]
    pub unsafe extern "system" fn Java_org_rattle_pyjarowinkler_RattlePyjarowinkler_invoke0(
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
