//! Agent sessions in a pseudo-terminal, streamed to xterm.js.
//!
//! The program and its arguments come from `aiw_core::agents::launch`; this
//! module only runs them. No shell is involved.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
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
    /// Keys typed in the interface, on their way to the session's writer
    /// thread. Dropping it ends that thread.
    input: Sender<Vec<u8>>,
    child: Box<dyn Child + Send + Sync>,
}

/// Chunks waiting between the reader and the interface. When the interface
/// falls behind, the reader waits, and so does the program: its output never
/// piles up in memory.
const PENDING_CHUNKS: usize = 64;
/// Most text sent to the interface in one message.
const MESSAGE_LIMIT: usize = 256 * 1024;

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
        let (input, typed) = mpsc::channel::<Vec<u8>>();
        self.sessions
            .lock()
            .map_err(|_| "terminal state poisoned")?
            .insert(
                id,
                Session {
                    master: pair.master,
                    input,
                    child,
                },
            );

        // Writing blocks while the program is not reading. It happens here,
        // never under the sessions lock or on the thread that runs commands,
        // so one stalled program cannot freeze the window or other sessions.
        std::thread::spawn(move || write_input(writer, typed));

        let (chunks, pending) = mpsc::sync_channel::<Vec<u8>>(PENDING_CHUNKS);
        std::thread::spawn(move || read_output(&mut reader, &chunks));
        let terminals = Arc::clone(self);
        std::thread::spawn(move || {
            forward_output(&pending, |data| {
                events.send(TerminalEvent::Output { data }).is_ok()
            });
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

    /// Queues the text for the session's writer thread; never blocks.
    pub fn write(&self, id: u32, data: &str) -> Result<(), String> {
        let sessions = self
            .sessions
            .lock()
            .map_err(|_| "terminal state poisoned")?;
        let session = sessions.get(&id).ok_or("session not found")?;
        session
            .input
            .send(data.as_bytes().to_vec())
            .map_err(|_| "session input closed".to_string())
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

fn write_input(mut writer: Box<dyn Write + Send>, typed: Receiver<Vec<u8>>) {
    for bytes in typed {
        if writer.write_all(&bytes).is_err() || writer.flush().is_err() {
            break;
        }
    }
}

fn read_output(reader: &mut dyn Read, chunks: &SyncSender<Vec<u8>>) {
    let mut buffer = [0u8; 16 * 1024];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                if chunks.send(buffer[..read].to_vec()).is_err() {
                    break;
                }
            }
        }
    }
}

/// Sends the output to the interface. A pseudo-terminal hands over small
/// pieces (about 1 KiB at a time on macOS); whatever arrived while the last
/// message was being sent goes out together, so a program that prints a lot
/// costs a few large messages instead of thousands of small ones. Nothing is
/// held back to wait for more: a single key echo leaves at once.
/// `send` answers `false` once the interface is gone.
fn forward_output(pending: &Receiver<Vec<u8>>, mut send: impl FnMut(String) -> bool) {
    let mut decoder = Utf8Stream::default();
    while let Ok(mut bytes) = pending.recv() {
        while bytes.len() < MESSAGE_LIMIT {
            match pending.try_recv() {
                Ok(more) => bytes.extend_from_slice(&more),
                Err(_) => break,
            }
        }
        let data = decoder.push(&bytes);
        if !data.is_empty() && !send(data) {
            break;
        }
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
    use super::{MESSAGE_LIMIT, Utf8Stream, forward_output, read_output, write_input};
    use std::sync::mpsc;

    /// Pieces that pile up while the interface is busy leave as one message,
    /// in order, and a character split between pieces stays whole.
    #[test]
    fn waiting_output_is_sent_together_and_in_order() {
        let (chunks, pending) = mpsc::sync_channel(8);
        let text = "saída ✓ 日本";
        for piece in text.as_bytes().chunks(3) {
            chunks.send(piece.to_vec()).unwrap();
        }
        drop(chunks);
        let mut messages = Vec::new();
        forward_output(&pending, |data| {
            messages.push(data);
            true
        });
        assert_eq!(messages, [text]);
    }

    #[test]
    fn one_message_stays_near_the_limit_and_nothing_is_lost() {
        let (chunks, pending) = mpsc::sync_channel(8);
        let piece = vec![b'x'; MESSAGE_LIMIT / 2 + 1];
        for _ in 0..4 {
            chunks.send(piece.clone()).unwrap();
        }
        drop(chunks);
        let mut sizes = Vec::new();
        forward_output(&pending, |data| {
            sizes.push(data.len());
            true
        });
        assert_eq!(sizes, [piece.len() * 2, piece.len() * 2]);
    }

    #[test]
    fn forwarding_stops_when_the_interface_is_gone() {
        let (chunks, pending) = mpsc::sync_channel(8);
        chunks.send(b"a".to_vec()).unwrap();
        let mut calls = 0;
        forward_output(&pending, |_| {
            calls += 1;
            false
        });
        assert_eq!(calls, 1);
        drop(chunks);
    }

    #[test]
    fn reader_and_writer_threads_end_with_their_streams() {
        let (chunks, pending) = mpsc::sync_channel(8);
        read_output(&mut &b"abc"[..], &chunks);
        drop(chunks);
        assert_eq!(pending.iter().flatten().collect::<Vec<u8>>(), b"abc");

        let (input, typed) = mpsc::channel();
        input.send(b"ls\n".to_vec()).unwrap();
        drop(input);
        // Returns because the sender is gone; a session that ended frees its thread.
        write_input(Box::new(Vec::new()), typed);
    }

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

    /// The whole path with a real program: typed text reaches it, its output
    /// comes back, and closing the session reports the exit and frees it.
    #[cfg(unix)]
    #[test]
    fn a_real_session_echoes_input_and_reports_its_end() {
        use super::Terminals;
        use aiw_core::agents::launch::LaunchSpec;
        use std::sync::Arc;
        use std::time::Duration;
        use tauri::ipc::{Channel, InvokeResponseBody};

        let (seen, events) = mpsc::channel::<String>();
        let channel = Channel::new(move |body| {
            if let InvokeResponseBody::Json(text) = body {
                let _ = seen.send(text);
            }
            Ok(())
        });
        let terminals = Arc::new(Terminals::default());
        let spec = LaunchSpec {
            program: "/bin/cat".into(),
            args: Vec::new(),
            cwd: std::env::temp_dir(),
            env: Vec::new(),
        };
        let info = terminals.start(&spec, 80, 24, channel).unwrap();
        terminals.write(info.id, "aiw-ping\n").unwrap();
        terminals.resize(info.id, 100, 30).unwrap();

        let wait_for = |wanted: &str| {
            let mut all = String::new();
            while !all.contains(wanted) {
                all.push_str(
                    &events
                        .recv_timeout(Duration::from_secs(10))
                        .unwrap_or_else(|_| panic!("no {wanted:?} in {all:?}")),
                );
            }
        };
        wait_for("aiw-ping");
        terminals.close(info.id).unwrap();
        wait_for("\"kind\":\"exit\"");
        assert!(terminals.sessions.lock().unwrap().is_empty());
        assert!(terminals.write(info.id, "x").is_err());
    }
}
