// SPDX-License-Identifier: MIT
//! Rust port, or a client for a trusted worker built from ../../rattle_interop/kernels/pfzy.rt.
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

pub const PACKAGE: &str = "pfzy";
pub fn methods(name: &str) -> &'static [&'static str] {
    if name == PACKAGE {
        &["rank_many"]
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
        std::path::PathBuf::from(std::env::var_os("RATTLE_PFZY_WORKER").ok_or(Error::Internal)?);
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
/// Run a single binary frame matching the worker in ../../rattle_interop/kernels/pfzy.rt.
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
    // Standard Rust port of ../../rattle_interop/kernels/pfzy.rt. Input errors return to the caller.
    // SPDX-License-Identifier: MIT

    mod skip {

        pub fn penalty(trailing: bool) -> u32 {
            if trailing {
                5
            } else {
                10
            }
        }
    }

    fn bonus(prev: u8, ch: u8) -> f64 {
        match prev {
            b'/' => 0.9,
            b'-' | b'_' | b' ' => 0.8,
            b'.' => 0.6,
            x if x.is_ascii_lowercase() && ch.is_ascii_uppercase() => 0.7,
            _ => 0.0,
        }
    }

    fn rank(query: &[u8], word: &[u8], out: &mut Vec<u8>) {
        let n = word.len();
        let m = query.len();
        let mut at = 0usize;
        for &x in word {
            if at < m && x.to_ascii_lowercase() == query[at] {
                at += 1;
            }
        }
        if at != m {
            out.extend_from_slice(&f64::NEG_INFINITY.to_le_bytes());
            return;
        }
        if n == m {
            out.extend_from_slice(&f64::INFINITY.to_le_bytes());
            out.extend(0..m as u8);
            return;
        }
        // Keep only the preceding score row and a two-bit trace per cell.
        let mut best = vec![f64::NEG_INFINITY; n];
        let mut hit = best.clone();
        let mut trace = vec![0u8; m * n];
        for i in 0..m {
            let gap = skip::penalty(i + 1 == m) as f64 / 1000.0;
            let mut recent = f64::NEG_INFINITY;
            let mut diag = f64::NEG_INFINITY;
            let mut chain = f64::NEG_INFINITY;
            for j in 0..n {
                let left = if j == 0 { b'/' } else { word[j - 1] };
                let step = chain + 1.0;
                let value = if word[j].to_ascii_lowercase() != query[i] {
                    f64::NEG_INFINITY
                } else if i == 0 {
                    bonus(left, word[j]) - (j as f64) * 0.005
                } else {
                    step.max(diag + bonus(left, word[j]))
                };
                recent = value.max(recent - gap);
                if value.is_finite() {
                    trace[i * n + j] =
                        1 + 2 * (value == recent) as u8 + 4 * (i > 0 && recent == step) as u8;
                }
                diag = best[j];
                chain = hit[j];
                best[j] = recent;
                hit[j] = value;
            }
        }
        out.extend_from_slice(&best[n - 1].to_le_bytes());
        let mut j = n;
        let mut must_match = false;
        let mut positions = vec![0u8; m];
        for i in (0..m).rev() {
            while j > 0 {
                j -= 1;
                let flags = trace[i * n + j];
                if flags != 0 && (must_match || flags & 2 != 0) {
                    must_match = flags & 4 != 0;
                    positions[i] = j as u8;
                    break;
                }
            }
        }
        out.extend_from_slice(&positions);
    }

    pub(super) fn run(frame: &[u8]) -> Result<Vec<u8>, crate::Error> {
        use crate::Error::Invalid;
        if frame.len() >= 4096001 {
            return Err(Invalid);
        }
        let data = frame;
        if data.len() < 3 || data.len() > 4096000 {
            return Err(Invalid);
        }
        let k = data[0] as usize;
        if !(1..=32).contains(&k) || data.len() <= k + 1 {
            return Err(Invalid);
        }
        let q = &data[1..1 + k];
        if !q.iter().all(u8::is_ascii_lowercase) {
            return Err(Invalid);
        }
        let mut p = k + 1;
        let mut count = 0u32;
        let mut out = Vec::new();
        while p < data.len() {
            let n = data[p] as usize;
            p += 1;
            count += 1;
            if p + n > data.len() || count > 50000 || !data[p..p + n].is_ascii() {
                return Err(Invalid);
            }
            rank(q, &data[p..p + n], &mut out);
            p += n;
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
        require!((2..=2).contains(&a.len()));
        let run = |b: &[u8]| -> R<Vec<u8>> {
            budget(b)?;
            crate::call(b)
        };
        let mut b = Vec::new();
        let opt = |i: usize, d: u32| -> R<u32> { a.get(i).map_or(Ok(d), num) };
        let empty = || -> R<V> { Ok(json!([])) };
        match name {
            "pfzy" => {
                let query = text(&a[0])?;
                let choices = array(&a[1])?;
                require!(ascii_word(query, 32) && choices.len() <= 50000);
                if choices.is_empty() {
                    return empty();
                }
                b.push(query.len() as u8);
                b.extend(query.bytes());
                for t in choices {
                    let s = text(t)?;
                    require!(s.is_ascii() && s.len() <= 255);
                    b.push(s.len() as u8);
                    b.extend(s.bytes())
                }
                let out = run(&b)?;
                let mut pos = 0;
                let mut rows = vec![];
                for _ in choices {
                    let score = f64::from_le_bytes(
                        out.get(pos..pos + 8).ok_or(Internal)?.try_into().unwrap(),
                    );
                    pos += 8;
                    let idx = if score == f64::NEG_INFINITY {
                        V::Null
                    } else {
                        let n = pos + query.len();
                        let t = json!(out.get(pos..n).ok_or(Internal)?);
                        pos = n;
                        t
                    };
                    rows.push(json!([scalar(score), idx]));
                }
                return Ok(V::Array(rows));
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
    pub extern "C" fn rattle_pfzy_abi_version() -> u32 {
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
    pub unsafe extern "C" fn rattle_pfzy_invoke(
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
    pub unsafe extern "C" fn rattle_pfzy_free(out: *mut Buffer) {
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
    /// Only for the matching static native method in org.rattle.pfzy.RattlePfzy.
    #[no_mangle]
    pub unsafe extern "system" fn Java_org_rattle_pfzy_RattlePfzy_invoke0(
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
