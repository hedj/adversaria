//! The language server's messages, carried over a Unix socket that the
//! running memex listens on (crate::lsp answers them). An editor runs
//! `memex lsp DIR`, which joins its standard input and output to the
//! socket of the memex open on DIR. The socket is in `$XDG_RUNTIME_DIR`
//! (or the temporary directory), named by the journal directory's path,
//! not in the journal directory, which holds the journal's files alone.
//!
//! Each message is framed as the protocol frames it: a header,
//! `Content-Length: N`, a blank line, then N bytes of JSON.

use crate::app::App;
use crate::lsp::Server;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

/// The socket of the memex open on a journal directory.
pub fn socket_path(dir: &Path) -> Result<PathBuf, String> {
    let dir = dir
        .canonicalize()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    let uid = std::fs::metadata(&dir).map_err(|e| e.to_string())?.uid();
    let base = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(run) => PathBuf::from(run).join("adversaria"),
        None => std::env::temp_dir().join(format!("adversaria-{uid}")),
    };
    let name = format::record::sha256_hex(dir.as_os_str().as_encoded_bytes());
    Ok(base.join(format!("{}.sock", &name[..16])))
}

/// One message read, as the protocol frames it; none at the end of the
/// stream.
pub fn read_message(r: &mut impl BufRead) -> io::Result<Option<Value>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if r.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some(n) = line.strip_prefix("Content-Length:") {
            length = n.trim().parse::<usize>().ok();
        }
    }
    let n = length.ok_or_else(|| bad("a message with no Content-Length"))?;
    let mut body = vec![0; n];
    r.read_exact(&mut body)?;
    serde_json::from_slice(&body)
        .map(Some)
        .map_err(|e| bad(&e.to_string()))
}

/// One message written, framed.
pub fn write_message(w: &mut impl Write, message: &Value) -> io::Result<()> {
    let body = message.to_string();
    write!(w, "Content-Length: {}\r\n\r\n{body}", body.len())?;
    w.flush()
}

fn bad(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

/// What a connection's thread tells the memex.
enum Heard {
    Joined(UnixStream),
    Said(Value),
    Left,
}

/// The socket the memex listens on, the editors joined to it, and what
/// each said that waits to be answered.
pub struct Listener {
    path: PathBuf,
    heard: Receiver<(usize, Heard)>,
    editors: HashMap<usize, (UnixStream, Server)>,
}

impl Listener {
    /// Listen on the socket of a journal directory, calling `wake` after
    /// each thing an editor says. A socket left by a memex that ended is
    /// taken over: the journal's lock lets one memex alone open it.
    pub fn bind(dir: &Path, wake: impl Fn() + Send + Sync + 'static) -> Result<Listener, String> {
        let path = socket_path(dir)?;
        let base = path.parent().expect("a socket is in a directory");
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(base)
            .map_err(|e| format!("{}: {e}", base.display()))?;
        let _ = std::fs::remove_file(&path);
        let socket = UnixListener::bind(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (tell, heard) = channel();
        let wake = std::sync::Arc::new(wake);
        std::thread::spawn(move || accept(socket, tell, wake));
        let editors = HashMap::new();
        Ok(Listener {
            path,
            heard,
            editors,
        })
    }

    /// Answer all that the editors have said, sending each reply to the
    /// editor that asked.
    pub fn serve(&mut self, app: &mut App) {
        while let Ok((n, heard)) = self.heard.try_recv() {
            match heard {
                Heard::Joined(stream) => {
                    self.editors.insert(n, (stream, Server::default()));
                }
                Heard::Said(message) => {
                    if let Some((stream, server)) = self.editors.get_mut(&n) {
                        let replies = server.answer(app, &message);
                        send(stream, &replies);
                    }
                }
                Heard::Left => {
                    self.editors.remove(&n);
                }
            }
        }
    }

    /// Send each editor the diagnostics that changed with the notebook.
    pub fn refresh(&mut self, app: &App) {
        for (stream, server) in self.editors.values_mut() {
            let sent = server.diagnostics(app);
            send(stream, &sent);
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Messages sent to an editor; one that has gone is left for its thread
/// to report.
fn send(stream: &mut UnixStream, messages: &[Value]) {
    for m in messages {
        if write_message(stream, m).is_err() {
            return;
        }
    }
}

/// Take each editor that joins, numbered, and read what it says on a
/// thread of its own.
fn accept(
    socket: UnixListener,
    tell: Sender<(usize, Heard)>,
    wake: std::sync::Arc<dyn Fn() + Send + Sync>,
) {
    for (n, stream) in socket.incoming().enumerate() {
        let Ok(stream) = stream else { continue };
        let Ok(writer) = stream.try_clone() else {
            continue;
        };
        if tell.send((n, Heard::Joined(writer))).is_err() {
            return;
        }
        let (tell, wake) = (tell.clone(), wake.clone());
        std::thread::spawn(move || listen(n, stream, tell, wake));
    }
}

/// Read one editor's messages until it leaves, or says what cannot be
/// read.
fn listen(
    n: usize,
    stream: UnixStream,
    tell: Sender<(usize, Heard)>,
    wake: std::sync::Arc<dyn Fn() + Send + Sync>,
) {
    let mut reader = BufReader::new(stream);
    while let Ok(Some(message)) = read_message(&mut reader) {
        if tell.send((n, Heard::Said(message))).is_err() {
            return;
        }
        wake();
    }
    let _ = tell.send((n, Heard::Left));
    wake();
}

/// `memex lsp DIR`: join standard input and output to the socket of the
/// memex open on DIR, until either ends.
pub fn bridge(dir: &Path) -> Result<(), String> {
    let path = socket_path(dir)?;
    let stream = UnixStream::connect(&path)
        .map_err(|_| format!("no memex is open on {}: open it first", dir.display()))?;
    let mut to_memex = stream.try_clone().map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        let _ = io::copy(&mut io::stdin().lock(), &mut to_memex);
        let _ = to_memex.shutdown(std::net::Shutdown::Write);
    });
    flowed(stream, io::stdout().lock()).map_err(|e| e.to_string())
}

/// Copy all a stream says to a writer, flushed as it comes: standard
/// output is buffered by line, and a message's body ends with none.
fn flowed(mut from: impl Read, mut to: impl Write) -> io::Result<()> {
    let mut buf = [0u8; 8192];
    loop {
        let n = from.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        to.write_all(&buf[..n])?;
        to.flush()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_message_written_reads_back_and_a_frame_without_length_is_refused() {
        // Catches a frame an editor would not read, or a broken one taken.
        let m = json!({"jsonrpc": "2.0", "id": 1, "result": {"text": "café"}});
        let mut bytes = vec![];
        write_message(&mut bytes, &m).unwrap();
        write_message(&mut bytes, &m).unwrap();
        let mut r = BufReader::new(&bytes[..]);
        assert_eq!(read_message(&mut r).unwrap(), Some(m.clone()));
        assert_eq!(read_message(&mut r).unwrap(), Some(m));
        assert_eq!(read_message(&mut r).unwrap(), None);
        let mut r = BufReader::new(&b"Content-Type: x\r\n\r\n{}"[..]);
        assert!(read_message(&mut r).is_err());
    }
}
