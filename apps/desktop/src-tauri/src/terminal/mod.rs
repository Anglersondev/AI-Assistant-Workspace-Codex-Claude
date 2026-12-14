//! Agent sessions in a pseudo-terminal, streamed to xterm.js.
//!
//! The program and its arguments come from `aiw_core::agents::launch`; this
//! module only runs them. No shell is involved.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use aiw_core::agents::launch::LaunchSpec;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde::Serialize;
use tauri::ipc::Channel;

/// What the interface receives for one session.
#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TerminalEvent {
    Output { data: String },
    Exit { code: Option<u32> },
}

struct Session {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
}

#[derive(Default)]
pub struct Terminals {
    next: AtomicU32,
    sessions: Mutex<HashMap<u32, Session>>,
}

#[derive(Debug, Serialize)]
pub struct SessionInfo {
    pub id: u32,
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
}

impl Terminals {
    pub fn start(
        self: &Arc<Self>,
        spec: &LaunchSpec,
        cols: u16,
        rows: u16,
        events: Channel<TerminalEvent>,
    ) -> Result<SessionInfo, String> {
        let pair = native_pty_system()
            .openpty(size(cols, rows))
            .map_err(|e| format!("pty: {e}"))?;
        let mut command = CommandBuilder::new(&spec.program);
        command.args(&spec.args);
        command.cwd(&spec.cwd);
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");
        for (name, value) in &spec.env {
            command.env(name, value);
        }
        let child = pair
            .slave
            .spawn_command(command)
            .map_err(|e| format!("spawn: {e}"))?;
        drop(pair.slave);
        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| format!("pty reader: {e}"))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|e| format!("pty writer: {e}"))?;

        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        self.sessions
            .lock()
            .map_err(|_| "terminal state poisoned")?
            .insert(
                id,
                Session {
                    master: pair.master,
                    writer,
                    child,
                },
            );

        let terminals = Arc::clone(self);
        std::thread::spawn(move || {
            let mut decoder = Utf8Stream::default();
            let mut buffer = [0u8; 16 * 1024];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        let data = decoder.push(&buffer[..read]);
                        if !data.is_empty() && events.send(TerminalEvent::Output { data }).is_err()
                        {
                            break;
                        }
                    }
                }
            }
            let code = terminals.finish(id);
            let _ = events.send(TerminalEvent::Exit { code });
        });

        Ok(SessionInfo {
            id,
            program: spec.program.display().to_string(),
            args: spec.args.clone(),
            cwd: spec.cwd.display().to_string(),
        })
    }

    pub fn write(&self, id: u32, data: &str) -> Result<(), String> {
        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| "terminal state poisoned")?;
        let session = sessions.get_mut(&id).ok_or("session not found")?;
        session
            .writer
            .write_all(data.as_bytes())
            .map_err(|e| e.to_string())?;
        session.writer.flush().map_err(|e| e.to_string())
    }

    pub fn resize(&self, id: u32, cols: u16, rows: u16) -> Result<(), String> {
        let sessions = self
            .sessions
            .lock()
            .map_err(|_| "terminal state poisoned")?;
        let session = sessions.get(&id).ok_or("session not found")?;
        session
            .master
            .resize(size(cols, rows))
            .map_err(|e| e.to_string())
    }

    /// Ends the program. Its conversation history stays with the agent.
    pub fn close(&self, id: u32) -> Result<(), String> {
        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| "terminal state poisoned")?;
        if let Some(session) = sessions.get_mut(&id) {
            session.child.kill().map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn finish(&self, id: u32) -> Option<u32> {
        let mut session = self.sessions.lock().ok()?.remove(&id)?;
        session.child.wait().ok().map(|status| status.exit_code())
    }
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows: rows.clamp(2, 500),
        cols: cols.clamp(2, 1000),
        pixel_width: 0,
        pixel_height: 0,
    }
}

/// Turns a byte stream into text without splitting multi-byte characters
/// across chunks.
#[derive(Default)]
pub struct Utf8Stream {
    pending: Vec<u8>,
}

impl Utf8Stream {
    pub fn push(&mut self, bytes: &[u8]) -> String {
        self.pending.extend_from_slice(bytes);
        let mut text = String::new();
        loop {
            match std::str::from_utf8(&self.pending) {
                Ok(valid) => {
                    text.push_str(valid);
                    self.pending.clear();
                    return text;
                }
                Err(error) => {
                    let (valid, rest) = self.pending.split_at(error.valid_up_to());
                    text.push_str(std::str::from_utf8(valid).unwrap_or_default());
                    match error.error_len() {
                        // Incomplete character at the end: keep it for the next chunk.
                        None => {
                            self.pending = rest.to_vec();
                            return text;
                        }
                        Some(bad) => {
                            text.push('\u{fffd}');
                            self.pending = rest[bad..].to_vec();
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Utf8Stream;

    #[test]
    fn keeps_characters_split_between_chunks() {
        let bytes = "ação ✓ 日本".as_bytes();
        let mut stream = Utf8Stream::default();
        let mut text = String::new();
        for chunk in bytes.chunks(1) {
            text.push_str(&stream.push(chunk));
        }
        assert_eq!(text, "ação ✓ 日本");
    }

    #[test]
    fn replaces_invalid_bytes_and_continues() {
        let mut stream = Utf8Stream::default();
        assert_eq!(stream.push(b"a\xffb"), "a\u{fffd}b");
    }
}
