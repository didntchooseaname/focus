use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::{Error, Result};

pub(crate) const LOCAL_WITHIN: Duration = Duration::from_secs(600);
pub(crate) const NETWORK_WITHIN: Duration = Duration::from_secs(1800);
const POLL: Duration = Duration::from_millis(10);
#[cfg(unix)]
const GRACE: Duration = Duration::from_secs(3);

pub(crate) struct Output {
    pub success: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

pub(crate) struct Git<'a> {
    program: OsString,
    dir: PathBuf,
    env: Vec<(OsString, OsString)>,
    stop: &'a AtomicBool,
}

impl<'a> Git<'a> {
    pub fn new(dir: &Path, stop: &'a AtomicBool) -> Git<'a> {
        Git {
            program: std::env::var_os("FOCUS_GIT").unwrap_or_else(|| "git".into()),
            dir: dir.to_path_buf(),
            env: Vec::new(),
            stop,
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn set_env(&mut self, name: &str, value: impl Into<OsString>) {
        let value = value.into();
        match self.env.iter_mut().find(|(n, _)| n == name) {
            Some(entry) => entry.1 = value,
            None => self.env.push((name.into(), value)),
        }
    }

    pub fn configure(&mut self, settings: &[(String, String)]) {
        let first = std::env::var("GIT_CONFIG_COUNT")
            .ok()
            .and_then(|n| n.trim().parse::<usize>().ok())
            .unwrap_or(0);
        for (n, (key, value)) in settings.iter().enumerate() {
            self.set_env(&format!("GIT_CONFIG_KEY_{}", first + n), key);
            self.set_env(&format!("GIT_CONFIG_VALUE_{}", first + n), value);
        }
        self.set_env("GIT_CONFIG_COUNT", (first + settings.len()).to_string());
    }

    fn command(&self, args: &[&OsStr]) -> Command {
        let mut command = Command::new(&self.program);
        command
            .args(args)
            .current_dir(&self.dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for name in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_ASKPASS",
            "SSH_ASKPASS",
            "GIT_EDITOR",
        ] {
            command.env_remove(name);
        }
        command
            .env("LC_ALL", "C")
            .env("LANGUAGE", "C")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GCM_INTERACTIVE", "never")
            .env("SSH_ASKPASS_REQUIRE", "never")
            .env("GIT_MERGE_AUTOEDIT", "no");
        for (name, value) in &self.env {
            command.env(name, value);
        }
        command
    }

    pub fn stopped(&self) -> Result<()> {
        if self.stop.load(Ordering::Relaxed) {
            Err(Error::Stopped)
        } else {
            Ok(())
        }
    }

    pub fn network(&self, args: &[&OsStr]) -> Result<Output> {
        self.stopped()?;
        self.spawn(args, NETWORK_WITHIN, true)
    }

    pub fn run(&self, args: &[&OsStr], within: Duration) -> Result<Output> {
        self.spawn(args, within, false)
    }

    fn spawn(&self, args: &[&OsStr], within: Duration, stoppable: bool) -> Result<Output> {
        let mut child = match self.command(args).spawn() {
            Ok(child) => child,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(Error::GitMissing);
            }
            Err(source) => {
                return Err(Error::Io {
                    path: PathBuf::from(&self.program),
                    source,
                });
            }
        };
        let mut stdout = child.stdout.take();
        let mut stderr = child.stderr.take();
        let out = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(pipe) = stdout.as_mut() {
                let _ = pipe.read_to_end(&mut bytes);
            }
            bytes
        });
        let err = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(pipe) = stderr.as_mut() {
                let _ = pipe.read_to_end(&mut bytes);
            }
            bytes
        });
        let deadline = Instant::now() + within;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None)
                    if (stoppable && self.stop.load(Ordering::Relaxed))
                        || Instant::now() >= deadline =>
                {
                    end(&mut child);
                    break None;
                }
                Ok(None) => std::thread::sleep(POLL),
                Err(source) => {
                    let _ = child.kill();
                    return Err(Error::Io {
                        path: PathBuf::from(&self.program),
                        source,
                    });
                }
            }
        };
        let stdout = out.join().unwrap_or_default();
        let stderr = String::from_utf8_lossy(&err.join().unwrap_or_default()).into_owned();
        let Some(status) = status else {
            if stoppable && self.stop.load(Ordering::Relaxed) {
                return Err(Error::Stopped);
            }
            return Err(Error::Git {
                step: step_of(args),
                message: format!("no answer after {} s", within.as_secs()),
            });
        };
        Ok(Output {
            success: status.success(),
            stdout,
            stderr,
        })
    }

    pub fn ok(&self, args: &[&OsStr], within: Duration) -> Result<Vec<u8>> {
        let output = self.run(args, within)?;
        if output.success {
            Ok(output.stdout)
        } else {
            Err(classify(&step_of(args), &output))
        }
    }

    pub fn local(&self, args: &[&str]) -> Result<Vec<u8>> {
        let args: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        self.ok(&args, LOCAL_WITHIN)
    }

    pub fn text(&self, args: &[&str]) -> Result<String> {
        Ok(String::from_utf8_lossy(&self.local(args)?)
            .trim()
            .to_string())
    }

    pub fn try_text(&self, args: &[&str]) -> Result<Option<String>> {
        let args: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        let output = self.run(&args, LOCAL_WITHIN)?;
        Ok(output
            .success
            .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string()))
    }

    pub fn with_paths(&self, args: &[&str], paths: &[PathBuf]) -> Result<()> {
        for chunk in paths.chunks(200) {
            let mut all: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
            all.push(OsStr::new("--"));
            all.extend(chunk.iter().map(|p| p.as_os_str()));
            self.ok(&all, LOCAL_WITHIN)?;
        }
        Ok(())
    }
}

fn end(child: &mut std::process::Child) {
    #[cfg(unix)]
    {
        if let Ok(pid) = libc::pid_t::try_from(child.id()) {
            // SAFETY: the pid is our own child, not reaped yet: try_wait returned None.
            unsafe { libc::kill(pid, libc::SIGTERM) };
            let until = Instant::now() + GRACE;
            while Instant::now() < until {
                if let Ok(Some(_)) = child.try_wait() {
                    return;
                }
                std::thread::sleep(POLL);
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn step_of(args: &[&OsStr]) -> String {
    args.iter()
        .map(|a| a.to_string_lossy())
        .find(|a| !a.starts_with('-'))
        .map(|a| a.into_owned())
        .unwrap_or_default()
}

pub(crate) fn message_of(output: &Output) -> String {
    let text = format!(
        "{}\n{}",
        output.stderr,
        String::from_utf8_lossy(&output.stdout)
    );
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("hint:"))
        .collect();
    let start = lines.len().saturating_sub(4);
    lines[start..].join(" ")
}

pub(crate) fn classify(step: &str, output: &Output) -> Error {
    let message = message_of(output);
    let lower = output.stderr.to_lowercase();
    let any = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));
    if any(&["index.lock", "another git process"]) {
        return Error::Busy;
    }
    if any(&[
        "authentication failed",
        "could not read username",
        "could not read password",
        "terminal prompts disabled",
        "permission denied (publickey",
        "invalid username or password",
        "http basic: access denied",
        "returned error: 401",
        "returned error: 403",
        "write access to repository not granted",
        "permission to ",
    ]) {
        return Error::Auth(message);
    }
    if any(&[
        "repository not found",
        "returned error: 404",
        "does not appear to be a git repository",
        "not found",
    ]) && matches!(step, "fetch" | "push" | "ls-remote")
    {
        return Error::NotFound(message);
    }
    if any(&[
        "could not resolve host",
        "failed to connect",
        "connection timed out",
        "connection refused",
        "network is unreachable",
        "operation timed out",
        "unable to access",
        "ssl",
        "tls",
        "rpc failed",
        "early eof",
        "the remote end hung up",
        "could not read from remote repository",
    ]) {
        return Error::Network(message);
    }
    Error::Git {
        step: step.to_string(),
        message,
    }
}

pub(crate) fn split_z(bytes: &[u8]) -> Vec<PathBuf> {
    bytes
        .split(|b| *b == 0)
        .filter(|part| !part.is_empty())
        .map(path_of)
        .collect()
}

#[cfg(unix)]
pub(crate) fn path_of(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
pub(crate) fn path_of(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

pub(crate) fn basic(user: &str, secret: &str) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let input = format!("{user}:{secret}");
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for (i, shift) in [18u32, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(TABLE[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}
