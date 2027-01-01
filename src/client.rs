//! Local-only client. Use a trusted, previously verified directory.
//! Blocking, one process per batch. No Rattle compiler or Python at runtime.
use std::{
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
};
fn request_error(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg.to_owned())
}
fn bad_reply() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "unexpected worker reply")
}
fn push(out: &mut Vec<u8>, n: u32) {
    out.extend_from_slice(&n.to_le_bytes());
}
pub struct Client {
    bin: PathBuf,
}
impl Client {
    pub fn new(bin: impl AsRef<Path>) -> io::Result<Self> {
        Ok(Self {
            bin: bin.as_ref().canonicalize()?,
        })
    }
    /// Low-level API for trusted callers with an encoded request. No shell or PATH lookup.
    pub fn call(&self, name: &str, data: &[u8]) -> io::Result<Vec<u8>> {
        if name.is_empty()
            || name.len() > 64
            || !name
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            || data.len() > 64 * 1024 * 1024
        {
            return Err(request_error("invalid name or size"));
        }
        let mut child = Command::new(self.bin.join(name))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut input = child.stdin.take().unwrap();
        let output = child.stdout.take().unwrap();
        // Concurrent reading avoids a full-pipe deadlock even for multi-MiB batches.
        let mut bytes = Vec::new();
        let (write, read) = thread::scope(|s| {
            let w = s.spawn(move || input.write_all(data));
            let r = output.take(64 * 1024 * 1024 + 1).read_to_end(&mut bytes);
            (w.join().unwrap(), r)
        });
        let status = child.wait()?;
        if status.code() == Some(2) {
            return Err(request_error("worker rejected the request"));
        }
        if !status.success() {
            return Err(io::Error::other(format!("worker exited: {status}")));
        }
        write?;
        if read? > 64 * 1024 * 1024 {
            return Err(bad_reply());
        }
        Ok(bytes)
    }
    pub fn dtw(&self, a: &[u32], b: &[u32]) -> io::Result<u64> {
        if a.is_empty() || b.is_empty() || a.len() > 4096 || b.len() > 4096 {
            return Err(request_error("length must be 1..=4096"));
        }
        let mut buf = Vec::with_capacity(8 + 4 * (a.len() + b.len()));
        push(&mut buf, a.len() as u32);
        push(&mut buf, b.len() as u32);
        for &x in a.iter().chain(b) {
            push(&mut buf, x);
        }
        Ok(u64::from_le_bytes(
            self.call("dtw", &buf)?
                .try_into()
                .map_err(|_| bad_reply())?,
        ))
    }
    pub fn tile_ids(&self, rows: &[[u32; 3]]) -> io::Result<Vec<u64>> {
        if rows.is_empty() {
            return Ok(vec![]);
        }
        if rows.len() > 250000 {
            return Err(request_error("too many coordinates"));
        }
        let mut buf = Vec::with_capacity(12 * rows.len());
        for row in rows {
            let [z, x, y] = *row;
            if z > 31 || x >> z != 0 || y >> z != 0 {
                return Err(request_error("coordinate out of range"));
            }
            for v in [z, x, y] {
                push(&mut buf, v);
            }
        }
        let r = self.call("pmtiles", &buf)?;
        if r.len() != 8 * rows.len() {
            return Err(bad_reply());
        }
        Ok(r.chunks_exact(8)
            .map(|x| u64::from_le_bytes(x.try_into().unwrap()))
            .collect())
    }
    pub fn edit(&self, pairs: &[(&str, &str)]) -> io::Result<Vec<u32>> {
        if pairs.is_empty() {
            return Ok(vec![]);
        }
        let mut bytes = Vec::new();
        let mut cells = 0usize;
        for &(a, b) in pairs {
            let (n, m) = (a.chars().count(), b.chars().count());
            if n.max(m) > 4096 || bytes.len() + 12 + 4 * (n + m) > 16 * 1024 * 1024 {
                return Err(request_error("string or batch too long"));
            }
            cells += n * m;
            if cells > 128 * 1024 * 1024 {
                return Err(request_error("too many edit cells"));
            }
            for v in [11, n as u32, m as u32] {
                push(&mut bytes, v);
            }
            for c in a.chars().chain(b.chars()) {
                push(&mut bytes, c as u32);
            }
        }
        let raw = self.call("edit", &bytes)?;
        if raw.len() != pairs.len() * 4 {
            return Err(bad_reply());
        }
        Ok(raw
            .chunks_exact(4)
            .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
            .collect())
    }
    pub fn luhn(&self, items: &[&str]) -> io::Result<Vec<bool>> {
        if items.is_empty() {
            return Ok(vec![]);
        }
        if items.len() > 500_000 {
            return Err(request_error("too many items"));
        }
        let mut data = vec![0u8; 16];
        for s in items {
            if s.is_empty()
                || s.len() > 128
                || !s.bytes().all(|b| b.is_ascii_digit())
                || data.len() + s.len() + 1 > 16 * 1024 * 1024
            {
                return Err(request_error("invalid decimal input"));
            }
            data.extend_from_slice(s.as_bytes());
            data.push(10);
        }
        while data.len() % 4 != 0 {
            data.push(0);
        }
        let head = [18u32, 1, ((data.len() - 16) / 4) as u32, items.len() as u32];
        for (i, n) in head.iter().enumerate() {
            data[i * 4..i * 4 + 4].copy_from_slice(&n.to_le_bytes())
        }
        let r = self.call("luhn", &data)?;
        if r.len() != items.len() || r.iter().any(|&v| v > 1) {
            return Err(bad_reply());
        }
        Ok(r.iter().map(|&x| x == 1).collect())
    }
}
