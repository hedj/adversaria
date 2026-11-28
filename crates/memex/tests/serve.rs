//! The language server's transport: `memex lsp DIR`, which an editor runs,
//! joined to the socket of the memex open on DIR (memex::serve).

mod support;

use memex::serve::{Listener, read_message, write_message};
use serde_json::{Value, json};
use std::io::BufReader;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use support::Room;

/// `memex lsp` on a journal directory, as an editor runs it, and what it
/// writes, message by message.
fn bridge(dir: &std::path::Path) -> (Child, ChildStdin, Receiver<Value>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_memex"))
        .arg("lsp")
        .arg(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdin = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let (tell, heard) = channel();
    std::thread::spawn(move || {
        while let Ok(Some(m)) = read_message(&mut out) {
            if tell.send(m).is_err() {
                return;
            }
        }
    });
    (child, stdin, heard)
}

const WAIT: Duration = Duration::from_secs(10);

/// How a process ended, if it ends within the wait: a bridge that never
/// ends fails the test, and does not hang it.
fn ended(child: &mut Child) -> std::process::ExitStatus {
    let start = std::time::Instant::now();
    while start.elapsed() < WAIT {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = child.kill();
    panic!("memex lsp did not end");
}

#[test]
fn an_editor_running_memex_lsp_reaches_the_memex_open_on_the_directory() {
    // Catches a message lost on the way in or out, a frame broken, or the
    // bridge left running when the editor goes.
    let mut room = Room::new("serve-bridge");
    room.items(&["a"]);
    let file = room.dir.with_extension("md");
    let _ = std::fs::remove_file(&file);
    room.command(&format!("edit {}", file.display()));
    let (woken, wakes) = channel();
    let mut listener = Listener::bind(&room.dir, move || {
        let _ = woken.send(());
    })
    .unwrap();
    let (mut child, mut stdin, heard) = bridge(&room.dir);
    let mut ask = |m: Value, room: &mut Room, listener: &mut Listener| {
        write_message(&mut stdin, &m).unwrap();
        wakes.recv_timeout(WAIT).expect("the memex is woken");
        listener.serve(&mut room.app);
        heard.recv_timeout(WAIT).expect("an answer comes back")
    };
    let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}});
    let reply = ask(init, &mut room, &mut listener);
    assert_eq!(reply["result"]["serverInfo"]["name"], "memex");
    let uri = format!("file://{}", file.display());
    let doc = json!({"uri": uri, "languageId": "markdown", "version": 1, "text": "- a\n"});
    let open = json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument": doc}});
    let published = ask(open, &mut room, &mut listener);
    assert_eq!(published["method"], "textDocument/publishDiagnostics");
    drop(stdin);
    wakes
        .recv_timeout(WAIT)
        .expect("the memex hears the editor leave");
    listener.serve(&mut room.app);
    let status = ended(&mut child);
    assert!(status.success(), "{status}");
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn memex_lsp_with_no_memex_open_says_so_and_fails() {
    // Catches an editor's server that waits for ever, or ends saying
    // nothing.
    let room = Room::new("serve-none");
    let (mut child, stdin, _) = bridge(&room.dir);
    drop(stdin);
    let status = ended(&mut child);
    let mut err = String::new();
    std::io::Read::read_to_string(&mut child.stderr.take().unwrap(), &mut err).unwrap();
    assert!(!status.success());
    assert!(err.contains("no memex is open on"), "{err}");
}
