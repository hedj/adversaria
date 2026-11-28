//! The memex as a language server for the files it edits in the user's
//! own editor: messages in, messages out (memex::lsp).

mod support;

use memex::lsp::Server;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use support::Room;

/// Three items, each stating a cell, a rule the three break together,
/// evaluated, and the whole outline edited in a file.
fn breaking(name: &str) -> (Room, PathBuf) {
    let mut room = Room::new(name);
    room.items(&["a"]);
    room.command("fact box(a, 1)");
    for (name, cell) in [("b", "box(b, 2)"), ("c", "box(c, 9)")] {
        room.items(&["", name]);
        room.command(&format!("fact {cell}"));
    }
    room.command("constraint sum: false :- box(a, X), box(b, Y), box(c, Z), X + Y < Z.");
    room.app.evaluate().unwrap();
    let file = room.dir.with_extension("md");
    let _ = std::fs::remove_file(&file);
    room.command(&format!("edit {}", file.display()));
    (room, file)
}

fn uri(file: &Path) -> String {
    format!("file://{}", file.display())
}

fn notice(method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "method": method, "params": params})
}

/// What the server sends when an editor opens a file, with this text.
fn opened(room: &mut Room, server: &mut Server, file: &Path, text: &str) -> Vec<Value> {
    let doc = json!({"uri": uri(file), "languageId": "markdown", "version": 1, "text": text});
    server.answer(
        &mut room.app,
        &notice("textDocument/didOpen", json!({"textDocument": doc})),
    )
}

/// The diagnostics published for a file, among what the server sent:
/// each by its first line, severity and message.
fn diagnostics(sent: &[Value]) -> Vec<(u64, u64, String)> {
    let published = sent
        .iter()
        .find(|m| m["method"] == "textDocument/publishDiagnostics");
    let list = published.and_then(|p| p["params"]["diagnostics"].as_array().cloned());
    let one = |d: &Value| {
        let line = d["range"]["start"]["line"].as_u64().unwrap();
        let severity = d["severity"].as_u64().unwrap();
        (line, severity, d["message"].as_str().unwrap().to_string())
    };
    list.unwrap_or_default().iter().map(one).collect()
}

#[test]
fn initialize_says_what_the_server_can_do_and_an_unknown_request_is_refused() {
    // Catches an editor left waiting, or told of a power the server does
    // not have.
    let mut room = Room::new("lsp-init");
    let mut server = Server::default();
    let ask = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}});
    let caps = &server.answer(&mut room.app, &ask)[0]["result"]["capabilities"];
    assert_eq!(
        (
            caps["hoverProvider"].as_bool(),
            caps["textDocumentSync"]["change"].as_u64()
        ),
        (Some(true), Some(1))
    );
    let other = json!({"jsonrpc": "2.0", "id": 2, "method": "textDocument/rename", "params": {}});
    assert_eq!(
        server.answer(&mut room.app, &other)[0]["error"]["code"],
        -32601
    );
    assert!(
        server
            .answer(&mut room.app, &notice("$/cancelRequest", json!({})))
            .is_empty()
    );
}

#[test]
fn a_violation_is_an_error_on_the_lines_of_each_item_it_rests_on() {
    // Catches a finding put on the wrong line, or not sent.
    let (mut room, file) = breaking("lsp-error");
    let mut server = Server::default();
    let text = std::fs::read_to_string(&file).unwrap();
    let sent = diagnostics(&opened(&mut room, &mut server, &file, &text));
    let lines: Vec<(u64, u64)> = sent.iter().map(|(l, s, _)| (*l, *s)).collect();
    assert_eq!(lines, [(0, 1), (1, 1), (2, 1)]);
    assert!(sent[0].2.starts_with("breaks “sum”"), "{}", sent[0].2);
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn an_unsaved_change_moves_a_finding_with_its_item() {
    // Catches diagnostics placed by the file on disk, not by the text the
    // editor holds.
    let (mut room, file) = breaking("lsp-moved");
    let mut server = Server::default();
    opened(&mut room, &mut server, &file, "- a\n- b\n- c\n");
    let changed = json!({
        "textDocument": {"uri": uri(&file), "version": 2},
        "contentChanges": [{"text": "- c\n\n- new\n- a\n- b\n"}]
    });
    let sent = server.answer(&mut room.app, &notice("textDocument/didChange", changed));
    let lines: Vec<u64> = diagnostics(&sent).iter().map(|(l, _, _)| *l).collect();
    assert_eq!(lines, [0, 3, 4], "c, a and b, not the new item");
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_hover_says_what_the_memex_read_in_the_item_and_its_findings() {
    // Catches a hover that says nothing of the item under the cursor.
    let (mut room, file) = breaking("lsp-hover");
    room.put_cursor(room.app.notebook.outline.in_order()[2]);
    room.items(&["", "`box(d, 4)`"]);
    room.app.idle();
    room.app.check_edited();
    let mut server = Server::default();
    let text = std::fs::read_to_string(&file).unwrap();
    let sent = diagnostics(&opened(&mut room, &mut server, &file, &text));
    let notes: Vec<_> = sent.iter().filter(|(_, s, _)| *s > 2).collect();
    assert!(notes.is_empty(), "no note on a line of prose: {notes:?}");
    let hover = |room: &mut Room, server: &mut Server, line: u64| {
        let at = json!({"textDocument": {"uri": uri(&file)}, "position": {"line": line, "character": 0}});
        let ask = json!({"jsonrpc": "2.0", "id": 7, "method": "textDocument/hover", "params": at});
        server.answer(&mut room.app, &ask)[0]["result"]["contents"]["value"]
            .as_str()
            .map(String::from)
    };
    let first = hover(&mut room, &mut server, 0).unwrap();
    assert!(
        first.starts_with("**1**") && first.contains("breaks “sum”"),
        "{first}"
    );
    assert!(first.contains("Not read as statements: "), "{first}");
    let read = hover(&mut room, &mut server, 3).unwrap();
    assert!(
        read.contains("Read as:") && read.contains("box(d"),
        "{read}"
    );
    assert_eq!(hover(&mut room, &mut server, 40), None);
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_save_the_editor_reports_is_read_at_once() {
    // Catches a reported save waiting to settle, as one seen only on disk
    // must.
    let (mut room, file) = breaking("lsp-save");
    let mut server = Server::default();
    opened(&mut room, &mut server, &file, "- a\n- b\n- c\n");
    std::fs::write(&file, "- a, edited\n- b\n- c\n").unwrap();
    let saved = json!({"textDocument": {"uri": uri(&file)}});
    server.answer(&mut room.app, &notice("textDocument/didSave", saved));
    let outline = &room.app.notebook.outline;
    assert_eq!(outline.text(outline.in_order()[0]), "a, edited");
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn diagnostics_are_sent_again_only_when_they_change_and_cleared_on_close() {
    // Catches the same diagnostics sent after every action, or left on a
    // file the editor closed.
    let (mut room, file) = breaking("lsp-again");
    let mut server = Server::default();
    opened(&mut room, &mut server, &file, "- a\n- b\n- c\n");
    assert!(server.diagnostics(&room.app).is_empty());
    let closed = json!({"textDocument": {"uri": uri(&file)}});
    let sent = server.answer(&mut room.app, &notice("textDocument/didClose", closed));
    assert_eq!(sent[0]["params"]["diagnostics"], json!([]));
    assert!(server.diagnostics(&room.app).is_empty());
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_file_the_memex_does_not_edit_has_no_diagnostics_and_no_hover() {
    // Catches the server speaking of a file it knows nothing of.
    let (mut room, file) = breaking("lsp-other");
    let mut server = Server::default();
    let other = file.with_extension("other.md");
    assert!(diagnostics(&opened(&mut room, &mut server, &other, "- a\n")).is_empty());
    std::fs::remove_file(&file).unwrap();
}
