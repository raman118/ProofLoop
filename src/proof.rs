use crate::{config::Check, storage::*};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    io::{ErrorKind, Read},
    os::{fd::AsRawFd, unix::process::CommandExt},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Verdict {
    Pass,
    Fail,
    Timeout,
    Stale,
    Skipped,
    NotVerified,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Evidence {
    pub check: Check,
    pub task: Option<String>,
    pub expected: String,
    pub actual: String,
    pub exit: Option<i32>,
    pub duration_ms: u128,
    pub timestamp: u64,
    pub output: String,
    pub status: Verdict,
    pub fingerprint: String,
}
struct Group(Child);
impl Drop for Group {
    fn drop(&mut self) {
        // Each child starts a private process group before exec.
        unsafe {
            libc::kill(-(self.0.id() as i32), libc::SIGKILL);
        }
        let _ = self.0.wait();
    }
}
fn nonblocking(fd: i32) -> Result<()> {
    // Linux pipe descriptor owned by ChildStdout or ChildStderr.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    ensure!(
        flags >= 0 && unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } >= 0,
        "cannot configure capture pipe"
    );
    Ok(())
}
fn drain(pipe: &mut impl Read, output: &mut Vec<u8>, limit: usize) -> Result<()> {
    let mut buf = [0; 8192];
    for _ in 0..64 {
        match pipe.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => output.extend_from_slice(&buf[..n.min(limit - output.len())]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => break,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
fn command(c: &Check, e: &mut Evidence) -> Result<()> {
    let mut cmd = Command::new(&c.argv[0]);
    cmd.args(&c.argv[1..])
        .current_dir(safe(&c.cwd)?)
        .env_clear()
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for k in [
        "HOME",
        "LANG",
        "TMPDIR",
        "RUSTUP_HOME",
        "CARGO_HOME",
        "RUSTUP_TOOLCHAIN",
        "SystemRoot",
    ] {
        if let Some(v) = std::env::var_os(k) {
            cmd.env(k, v);
        }
    }
    let paths = std::env::var_os("PATH").unwrap_or_default();
    cmd.env(
        "PATH",
        std::env::join_paths(std::env::split_paths(&paths).filter(|p| p.is_absolute()))?,
    );
    let mut child = Group(cmd.spawn()?);
    let mut out = child.0.stdout.take().unwrap();
    let mut err = child.0.stderr.take().unwrap();
    nonblocking(out.as_raw_fd())?;
    nonblocking(err.as_raw_fd())?;
    let start = Instant::now();
    let mut bytes = vec![];
    loop {
        drain(&mut out, &mut bytes, c.capture_bytes)?;
        drain(&mut err, &mut bytes, c.capture_bytes)?;
        if let Some(s) = child.0.try_wait()? {
            e.exit = s.code();
            e.actual = s.to_string();
            e.status = if s.success() {
                Verdict::Pass
            } else {
                Verdict::Fail
            };
            break;
        }
        if start.elapsed() >= Duration::from_secs(c.timeout_secs) {
            e.actual = "deadline exceeded".into();
            e.status = Verdict::Timeout;
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    drop(child);
    drain(&mut out, &mut bytes, c.capture_bytes)?;
    drain(&mut err, &mut bytes, c.capture_bytes)?;
    e.output = String::from_utf8_lossy(&bytes).into_owned();
    Ok(())
}
pub fn execute(c: &Check, task: Option<&str>, fp: &str) -> Evidence {
    let start = Instant::now();
    let mut e = Evidence {
        check: c.clone(),
        task: task.map(str::to_owned),
        expected: if c.file.is_some() {
            "regular file exists"
        } else {
            "exit code 0"
        }
        .into(),
        actual: String::new(),
        exit: None,
        duration_ms: 0,
        timestamp: now(),
        output: String::new(),
        status: Verdict::Fail,
        fingerprint: fp.into(),
    };
    if let Some(f) = &c.file {
        match safe(f) {
            Ok(p) if p.is_file() => {
                e.actual = "file exists".into();
                e.status = Verdict::Pass
            }
            _ => e.actual = "missing or unsafe file".into(),
        }
    } else if let Err(err) = command(c, &mut e) {
        e.actual = err.to_string();
        e.status = Verdict::Fail
    }
    e.duration_ms = start.elapsed().as_millis();
    e
}
