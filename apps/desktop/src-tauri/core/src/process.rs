//! Runs external programs safely.
//!
//! Every call takes a program and a list of arguments. There is deliberately no
//! function that accepts a command line as text, so nothing here can hand user
//! input to `sh -c` or `cmd /c`.

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::error::{CoreError, Result};

/// Largest amount of stdout or stderr kept from one run.
pub const OUTPUT_LIMIT: usize = 1024 * 1024;

/// A program call: resolved program, arguments, working folder and time limit.
#[derive(Debug, Clone)]
pub struct Invocation {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub cwd: Option<PathBuf>,
    pub timeout: Duration,
    /// Extra environment values, added on top of the inherited environment.
    pub env: Vec<(OsString, OsString)>,
    /// Inherited variables to remove before the call.
    pub env_remove: Vec<OsString>,
}

impl Invocation {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            cwd: None,
            timeout: Duration::from_secs(10),
            env: Vec::new(),
            env_remove: Vec::new(),
        }
    }

    pub fn arg(mut self, value: impl Into<OsString>) -> Self {
        self.args.push(value.into());
        self
    }

    pub fn args<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        self.args.extend(values.into_iter().map(Into::into));
        self
    }

    pub fn cwd(mut self, folder: impl Into<PathBuf>) -> Self {
        self.cwd = Some(folder.into());
        self
    }

    pub fn timeout(mut self, limit: Duration) -> Self {
        self.timeout = limit;
        self
    }

    pub fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    pub fn env_remove(mut self, key: impl Into<OsString>) -> Self {
        self.env_remove.push(key.into());
        self
    }
}

/// What a finished call produced.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Output {
    /// Exit code, or `None` when the program was stopped by a signal.
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// True when either stream was longer than [`OUTPUT_LIMIT`] and was cut.
    pub truncated: bool,
}

impl Output {
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }
}

/// Finds a program on `PATH`, honouring `PATHEXT` on Windows.
pub fn find_program(name: &str) -> Option<PathBuf> {
    which::which(name).ok()
}

/// Finds a program on an explicit search path. Used by tests and by callers
/// that must not depend on the inherited `PATH`.
pub fn find_program_in(name: &str, search_path: &std::ffi::OsStr, cwd: &Path) -> Option<PathBuf> {
    which::which_in(name, Some(search_path), cwd).ok()
}

/// Runs the call, waits up to its time limit and returns the captured output.
/// A program that runs past the limit is killed and reported as a timeout.
pub fn run(invocation: &Invocation) -> Result<Output> {
    let mut command = Command::new(&invocation.program);
    command
        .args(&invocation.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(folder) = &invocation.cwd {
        command.current_dir(folder);
    }
    for key in &invocation.env_remove {
        command.env_remove(key);
    }
    for (key, value) in &invocation.env {
        command.env(key, value);
    }

    let mut child = spawn(&mut command).map_err(|source| CoreError::Spawn {
        program: invocation.program.display().to_string(),
        source,
    })?;

    let stdout = child.stdout.take().map(read_limited);
    let stderr = child.stderr.take().map(read_limited);

    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(CoreError::Io)? {
            break status;
        }
        if started.elapsed() >= invocation.timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CoreError::Timeout {
                program: invocation.program.display().to_string(),
                seconds: invocation.timeout.as_secs_f32(),
            });
        }
        thread::sleep(Duration::from_millis(15));
    };

    // Both streams share one limit: the program has already ended.
    let drained_by = Instant::now() + DRAIN_LIMIT;
    let (stdout, out_cut) = collect(stdout, drained_by);
    let (stderr, err_cut) = collect(stderr, drained_by);
    Ok(Output {
        code: status.code(),
        stdout,
        stderr,
        truncated: out_cut || err_cut,
    })
}

/// Starts the program. A file that was just written (a fresh install or update)
/// can still be open in another process for a moment, which Linux reports as
/// "text file busy"; that case is retried briefly.
fn spawn(command: &mut Command) -> std::io::Result<std::process::Child> {
    let mut attempt = 0;
    loop {
        match command.spawn() {
            Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy && attempt < 5 => {
                attempt += 1;
                thread::sleep(Duration::from_millis(20 * attempt));
            }
            other => return other,
        }
    }
}

/// How long the output is still read after the program has ended. A program
/// closes its streams when it exits, so this only matters when it left a
/// background process holding them open (a shell start-up file that starts a
/// daemon, for example). Without a limit that process would keep the call,
/// and the app's start-up, waiting for as long as it lives.
const DRAIN_LIMIT: Duration = Duration::from_secs(1);

/// One stream being read on its own thread. The bytes are shared so they can
/// be taken even when the stream never closes.
struct Reader {
    kept: Arc<Mutex<(Vec<u8>, bool)>>,
    closed: mpsc::Receiver<()>,
}

fn read_limited<R: Read + Send + 'static>(mut stream: R) -> Reader {
    let kept = Arc::new(Mutex::new((Vec::new(), false)));
    let (done, closed) = mpsc::channel();
    let shared = Arc::clone(&kept);
    thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        loop {
            match stream.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    let Ok(mut state) = shared.lock() else { break };
                    let room = OUTPUT_LIMIT.saturating_sub(state.0.len());
                    if read > room {
                        state.1 = true;
                    }
                    state.0.extend_from_slice(&buffer[..read.min(room)]);
                }
            }
        }
        let _ = done.send(());
    });
    Reader { kept, closed }
}

/// What the stream produced, waiting for it to close until `drained_by`.
fn collect(reader: Option<Reader>, drained_by: Instant) -> (String, bool) {
    let Some(reader) = reader else {
        return (String::new(), false);
    };
    let _ = reader
        .closed
        .recv_timeout(drained_by.saturating_duration_since(Instant::now()));
    match reader.kept.lock() {
        Ok(mut state) => {
            let bytes = std::mem::take(&mut state.0);
            (String::from_utf8_lossy(&bytes).into_owned(), state.1)
        }
        Err(_) => (String::new(), false),
    }
}
