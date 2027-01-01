// SPDX-License-Identifier: MIT
//! Rust port, or a client for a trusted worker built from ../../rattle_interop/kernels/metaphone.rt.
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

pub const PACKAGE: &str = "metaphone";
pub fn methods(name: &str) -> &'static [&'static str] {
    if name == PACKAGE {
        &["encode_many"]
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
        std::env::var_os("RATTLE_METAPHONE_WORKER").ok_or(Error::Internal)?,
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
/// Run a single binary frame matching the worker in ../../rattle_interop/kernels/metaphone.rt.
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
    // Standard Rust port of ../../rattle_interop/kernels/metaphone.rt. Input errors return to the caller.
    // SPDX-License-Identifier: MIT
    mod limits {
        pub fn bounded(n: u32, cap: u32) -> u32 {
            if n <= cap {
                n
            } else {
                cap
            }
        }
    }

    pub(super) fn run(frame: &[u8]) -> Result<Vec<u8>, crate::Error> {
        use crate::Error::Invalid;
        if frame.len() >= 8000001 {
            return Err(Invalid);
        }
        let input = frame;
        if input.is_empty() || input.len() > 8000000 {
            return Err(Invalid);
        }
        let mut out = Vec::with_capacity(input.len());
        for (i, word) in input.split(|&b| b == 10).enumerate() {
            let size = word.len() as u32;
            if i >= 100000
                || size == 0
                || size != limits::bounded(size, 128)
                || !word.iter().all(u8::is_ascii_lowercase)
            {
                return Err(Invalid);
            }
            encode(word, &mut out)?;
            out.push(10);
        }
        Ok(out)
    }
    // ASCII token transducer. Each action emits two fragments and advances by 1..4.
    // The last action is retained for the ambiguous GH cases of Metaphone 0.6.
    type Step = (&'static str, &'static str, usize);
    fn both(s: &'static str, n: usize) -> Step {
        (s, s, n)
    }
    fn vowel(c: u8) -> bool {
        b"aeiouy".contains(&c)
    }

    fn encode(word: &[u8], out: &mut Vec<u8>) -> Result<(), crate::Error> {
        use crate::Error::Invalid;
        let s = std::str::from_utf8(word).unwrap();
        let buf = format!("....{}......", s);
        let b = buf.as_bytes();
        let mut alt = Vec::with_capacity(word.len());
        let origin = out.len();
        let german = s.contains('w') || s.contains('k') || s.contains("cz");
        let sch = s.starts_with("sch");
        let mut pos = 4;
        if ["gn", "kn", "pn", "wr", "ps"]
            .iter()
            .any(|z| s.starts_with(z))
        {
            pos += 1;
        }
        if word[0] == b'x' {
            pos += 1;
            out.push(b'S');
            alt.push(b'S');
        }
        let mut action = both("", 1);
        while pos < 4 + word.len() {
            let first = pos == 4;
            let last = pos == word.len() + 3;
            let prev = b[pos - 1];
            let ch = b[pos];
            let next = b[pos + 1];
            let after = b[pos + 2];
            let two = &buf[pos + 1..pos + 3];
            let ctx = &buf[pos - 1..pos + 3];
            let tail = &buf[pos..];
            let prior = &buf[pos - 2..pos];
            let same = 1 + usize::from(next == ch);
            action = match ch {
                c if vowel(c) => both(if first { "A" } else { "" }, 1),
                b'b' => both("P", same),
                b'f' | b'v' => both("F", same),
                b'k' | b'q' => both("K", same),
                b'n' => both("N", same),
                b'm' => both("M", same),
                b'p' if next == b'h' => both("F", 2),
                b'p' => both("P", if next == b'b' { 2 } else { same }),
                b'd' => match next {
                    b'g' if b"iey".contains(&after) => both("J", 3),
                    b'g' => both("TK", 2),
                    b'd' | b't' => both("T", 2),
                    _ => both("T", 1),
                },
                b'h' => {
                    if (first || vowel(prev)) && vowel(next) {
                        both("H", 2)
                    } else {
                        both("", 1)
                    }
                }
                b'r' if last
                    && prior == "ie"
                    && !german
                    && !matches!(&buf[pos - 4..pos - 2], "ma" | "me") =>
                {
                    ("", "R", 1)
                }
                b'r' => both("R", same),
                b'l' if same == 2
                    && ((pos == word.len() + 1 && matches!(ctx, "illa" | "illo" | "alle"))
                        || (ctx == "alle"
                            && ["as", "os", "a", "o"].iter().any(|x| s.ends_with(x)))) =>
                {
                    ("L", "", 2)
                }
                b'l' => both("L", same),
                b'x' => {
                    let mute = last
                        && (matches!(prior, "au" | "ou")
                            || s.ends_with("iaux")
                            || s.ends_with("eaux"));
                    both(
                        if mute { "" } else { "KS" },
                        if next == b'c' { 2 } else { same },
                    )
                }
                b'w' => match next {
                    b'r' => both("R", 2),
                    v if first && vowel(v) => ("A", "F", 1),
                    b'h' if first => both("A", 1),
                    _ if sch
                        || (last && vowel(prev))
                        || matches!(
                            &buf[pos - 1..pos + 4],
                            "owski" | "owsky" | "ewski" | "ewsky"
                        ) =>
                    {
                        ("", "F", 1)
                    }
                    _ if tail.starts_with("wicz") || tail.starts_with("witz") => ("TS", "FX", 4),
                    _ => both("", 1),
                },
                b'z' if next == b'h' => both("J", 2),
                b'z' if (german && !first && prev != b't') || matches!(two, "zo" | "zi" | "za") => {
                    ("S", "TS", same)
                }
                b'z' => both("S", same),
                b't' if tail.starts_with("tion") || matches!(two, "ia" | "ch") => both("X", 3),
                b't' if next == b'h' || two == "th" => {
                    if sch || matches!(&buf[pos + 2..pos + 4], "om" | "am") {
                        both("T", 2)
                    } else {
                        ("0", "T", 2)
                    }
                }
                b't' => both("T", if next == b'd' { 2 } else { same }),
                b'j' if tail.starts_with("jose") => ("J", "H", same),
                b'j' if first => ("J", "A", same),
                b'j' if vowel(prev) && !german && b"ao".contains(&next) => ("J", "H", same),
                b'j' if last => ("J", " ", 1),
                b'j' if b"ltksnmbz".contains(&next) || b"skl".contains(&prev) => both("", same),
                b'j' => both("J", same),
                b's' => match next {
                    b'l' if matches!(prev, b'i' | b'y') => both("", 1),
                    _ if first && s.starts_with("sugar") => ("X", "S", 1),
                    b'h' => both(
                        if matches!(&tail[2..5], "eim" | "oek" | "olm" | "olz") {
                            "S"
                        } else {
                            "X"
                        },
                        2,
                    ),
                    b'i' if matches!(after, b'a' | b'o') => {
                        ("S", if german { "S" } else { "X" }, 3)
                    }
                    b'z' => ("S", "X", 2),
                    b'm' | b'n' | b'l' | b'w' if first => ("S", "X", 1),
                    b'c' if after == b'h' => match &tail[3..5] {
                        "er" | "en" => ("X", "SK", 3),
                        "oo" | "uy" | "ed" | "em" => both("SK", 3),
                        _ if first && !vowel(b[pos + 3]) && b[pos + 3] != b'w' => ("X", "S", 3),
                        _ => both("X", 3),
                    },
                    b'c' => both(if b"iey".contains(&after) { "S" } else { "SK" }, 3),
                    _ if last && matches!(prior, "ai" | "oi") => ("", "S", 1),
                    _ => both("S", same),
                },
                b'g' => match next {
                    b'h' if first => both(if after == b'i' { "J" } else { "K" }, 2),
                    b'h' if !vowel(prev) => both("K", 2),
                    b'h' if pos < 7 => action,
                    b'h' if b"bhd".contains(&b[pos - 2])
                        || b"bhd".contains(&b[pos - 3])
                        || b"bh".contains(&b[pos - 4]) =>
                    {
                        both("", 2)
                    }
                    b'h' if prev == b'u' && b"cglrt".contains(&b[pos - 3]) => both("F", 2),
                    b'h' if prev == b'i' => action,
                    b'h' => both("K", 2),
                    b'n' if pos == 5 && vowel(prev) && !german => ("KN", "N", 2),
                    b'n' if !german && &tail[2..4] != "ey" => ("N", "KN", 2),
                    b'n' => both("KN", 2),
                    b'l' if after == b'i' && !german => ("KL", "L", 2),
                    _ if first
                        && (next == b'y'
                            || matches!(
                                two,
                                "es" | "ep"
                                    | "eb"
                                    | "el"
                                    | "ey"
                                    | "ib"
                                    | "il"
                                    | "in"
                                    | "ie"
                                    | "ei"
                                    | "er"
                            )) =>
                    {
                        ("K", "J", 2)
                    }
                    _ if (two == "er" || next == b'y')
                        && !["danger", "ranger", "manger"]
                            .iter()
                            .any(|q| s.starts_with(q))
                        && !b"ei".contains(&prev)
                        && !(next == b'y' && b"ro".contains(&prev)) =>
                    {
                        ("K", "J", 2)
                    }
                    _ if b"eiy".contains(&next) || matches!(ctx, "aggi" | "oggi") => {
                        if sch || two == "et" {
                            both("K", 2)
                        } else {
                            ("J", "K", 2)
                        }
                    }
                    _ => both("K", same),
                },
                b'c' => match next {
                    b'h' if prev == b'a'
                        && pos >= 6
                        && !vowel(b[pos - 2])
                        && after != b'i'
                        && (after != b'e'
                            || matches!(&buf[pos - 2..pos + 4], "bacher" | "macher")) =>
                    {
                        both("K", 2)
                    }
                    _ if first && s.starts_with("caesar") => both("S", 2),
                    b'h' if tail.starts_with("chia") => both("K", 2),
                    b'h' if !first && tail.starts_with("chae") => ("K", "X", 2),
                    b'h' if first
                        && !s.starts_with("chore")
                        && ["charac", "charis", "chor", "chym", "chem"]
                            .iter()
                            .any(|z| s.starts_with(z)) =>
                    {
                        both("K", 2)
                    }
                    b'h' if sch
                        || matches!(&buf[pos - 2..pos + 4], "orches" | "archit" | "orchid")
                        || b"ts".contains(&after)
                        || ((first || b"aoue".contains(&prev))
                            && b"lrnmbhfvw".contains(&after))
                        || s.starts_with("mc") =>
                    {
                        both("K", 2)
                    }
                    b'h' => ("X", if first { "X" } else { "K" }, 2),
                    b'z' if prior != "wi" => ("S", "X", 2),
                    _ if tail.starts_with("ccia") => both("X", 3),
                    b'c' if !(pos == 5 && prev == b'm') => {
                        if !b"ieh".contains(&after) || &tail[2..4] == "hu" {
                            both("K", 2)
                        } else if (pos == 5 && prev == b'a')
                            || matches!(&buf[pos - 1..pos + 4], "uccee" | "ucces")
                        {
                            both("KS", 3)
                        } else {
                            both("X", 3)
                        }
                    }
                    b'i' if b"oea".contains(&after) => ("S", "X", 2),
                    b'i' | b'e' | b'y' => both("S", 2),
                    b'g' | b'q' | b'k' => both("K", 2),
                    b'c' if !matches!(after, b'e' | b'i') => both("K", 2),
                    _ => both("K", 1),
                },
                _ => return Err(Invalid),
            };
            out.extend_from_slice(action.0.as_bytes());
            alt.extend_from_slice(action.1.as_bytes());
            pos += action.2;
        }
        let distinct = out[origin..] != alt[..];
        out.push(9);
        if distinct {
            out.extend_from_slice(&alt);
        }
        Ok(())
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
        if n == 0 {
            return empty();
        }
        match name {
            "metaphone" => {
                let op = match name {
                    "a1" => 7,
                    "isodate" => 9,
                    "luhn" => 18,
                    "sort" if m == "natural_labels" => 15,
                    "sort" => 16,
                    _ => 0,
                };
                require!(
                    n <= match op {
                        7 => (MAX_JSON - 12) / 3,
                        9 => MAX_JSON / 11,
                        0 if name == "metaphone" => 100000,
                        0 => 200000,
                        _ => 500000,
                    }
                );
                let mut data = vec![];
                for t in rows {
                    let s = text(t)?;
                    require!(s.is_ascii() && !s.contains(['\n', '\0']));
                    if name == "metaphone" {
                        require!(ascii_word(s, 128))
                    }
                    if name == "pytimeparse" {
                        require!((2..=20).contains(&s.len()))
                    }
                    if name == "isodate" {
                        require!(s.len() == 10)
                    }
                    data.extend(s.bytes());
                    data.push(10)
                }
                if name == "metaphone" {
                    data.pop();
                }
                if op == 0 {
                    b = data
                } else {
                    pad(&mut data);
                    if op < 10 {
                        header(&mut b, op, data.len() / 4, 0)
                    } else {
                        header(&mut b, op, 1, data.len() / 4);
                        word(&mut b, n as u32)
                    }
                    b.extend(data);
                }
                let out = run(&b)?;
                match name {
                    "metaphone" => Ok(V::Array(
                        string(out)?
                            .lines()
                            .map(|s| json!(s.split('\t').collect::<Vec<_>>()))
                            .collect(),
                    )),
                    "luhn" => truth(&out),
                    "a1" => Ok(V::Array(
                        split32(&out)?.chunks_exact(2).map(|p| json!(p)).collect(),
                    )),
                    "isodate" => Ok(V::Array(
                        out.chunks_exact(4)
                            .map(|p| {
                                json!(format!(
                                    "{:04}-{:02}-{:02}",
                                    u16::from_le_bytes([p[0], p[1]]),
                                    p[2],
                                    p[3]
                                ))
                            })
                            .collect(),
                    )),
                    "sort" => Ok(V::Array(
                        split32(&out)?
                            .iter()
                            .map(|&i| rows[i as usize].clone())
                            .collect(),
                    )),
                    _ => Ok(json!(split32(&out)?)),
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
    pub extern "C" fn rattle_metaphone_abi_version() -> u32 {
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
    pub unsafe extern "C" fn rattle_metaphone_invoke(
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
    pub unsafe extern "C" fn rattle_metaphone_free(out: *mut Buffer) {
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
    /// Only for the matching static native method in org.rattle.metaphone.RattleMetaphone.
    #[no_mangle]
    pub unsafe extern "system" fn Java_org_rattle_metaphone_RattleMetaphone_invoke0(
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
