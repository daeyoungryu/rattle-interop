//! Optional local worker. Only a trusted host may configure TC_RATTLE.
use std::{
    io::{Read, Write},
    net::Shutdown,
    os::fd::OwnedFd,
    os::unix::net::UnixStream,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub fn call<T: Copy + Into<u16>>(op: u8, a: &[T], b: &[T]) -> Option<i32> {
    let program = PathBuf::from(std::env::var_os("TC_RATTLE")?);
    if !program.is_absolute() {
        return None;
    }
    let mut frame = Vec::with_capacity(9 + 2 * (a.len() + b.len()));
    frame.extend_from_slice(b"TCB1");
    frame.push(op);
    frame.extend_from_slice(&(a.len() as u16).to_le_bytes());
    frame.extend_from_slice(&(b.len() as u16).to_le_bytes());
    for &unit in a.iter().chain(b) {
        frame.extend_from_slice(&unit.into().to_le_bytes())
    }
    let (mut channel, remote) = UnixStream::pair().ok()?;
    let timeout = Duration::from_secs(5);
    channel.set_read_timeout(Some(timeout)).ok()?;
    channel.set_write_timeout(Some(timeout)).ok()?;
    let mut child = Command::new(program)
        .env_clear()
        .stdin(Stdio::from(OwnedFd::from(remote.try_clone().ok()?)))
        .stdout(Stdio::from(OwnedFd::from(remote)))
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    let exchange = || -> Option<i32> {
        channel.write_all(&frame).ok()?;
        channel.shutdown(Shutdown::Write).ok()?;
        let mut bytes = [0u8; 4];
        channel.read_exact(&mut bytes).ok()?;
        if channel.read(&mut [0u8; 1]).ok()? != 0 {
            return None;
        }
        loop {
            if let Some(status) = child.try_wait().ok()? {
                if !status.success() {
                    return None;
                }
                break;
            }
            if start.elapsed() > timeout {
                return None;
            }
            std::thread::yield_now();
        }
        let v = u32::from_le_bytes(bytes) as usize;
        let (n, m) = (a.len(), b.len());
        let ok = match op {
            0 => v >= n.abs_diff(m) && v <= n.max(m),
            1 => v <= n.min(m),
            _ => v >= n.abs_diff(m) && v <= n + m && (n + m - v) % 2 == 0,
        };
        ok.then_some(v as i32)
    };
    let mut exchange = exchange;
    let result = exchange();
    if result.is_none() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}
