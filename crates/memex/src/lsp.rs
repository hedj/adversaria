//! The memex as a language server (the Language Server Protocol, 3.17)
//! for the files it edits in the user's own editor (actions::editor):
//! each item's findings as diagnostics on its lines, and, on hover, what
//! the memex read in the item's text. A save the editor reports is read
//! at once. This answers messages; crate::serve carries them.
//!
//! Only lines are used, never a column within one, so the encoding of
//! positions does not matter: a diagnostic runs from the start of its
//! item's first line to the start of the line after its last.

use crate::app::App;
use crate::bullets::Bullet;
use crate::marks::item_marks;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;

/// What the server knows of one editor: the files it has open, by their
/// URI, with the text it holds of each, and the diagnostics last sent.
#[derive(Default)]
pub struct Server {
    open: HashMap<String, String>,
    sent: HashMap<String, Value>,
}

/// A request's reply, a notification, or an error, as JSON-RPC writes it.
fn reply(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn notice(method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "method": method, "params": params})
}

fn refusal(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// JSON-RPC's code for a method the server does not have.
const NO_METHOD: i64 = -32601;

impl Server {
    /// What to send in answer to a message from the editor, in order.
    pub fn answer(&mut self, app: &mut App, message: &Value) -> Vec<Value> {
        let method = message["method"].as_str().unwrap_or_default();
        let params = &message["params"];
        let id = message.get("id");
        match (method, id) {
            ("initialize", Some(id)) => vec![reply(id, capabilities())],
            ("shutdown", Some(id)) => vec![reply(id, Value::Null)],
            ("textDocument/hover", Some(id)) => vec![reply(id, self.hover(app, params))],
            (_, Some(id)) => vec![refusal(id, NO_METHOD, &format!("no method {method}"))],
            ("textDocument/didOpen", None) => {
                let doc = &params["textDocument"];
                self.hold(doc["uri"].as_str(), doc["text"].as_str());
                self.diagnostics(app)
            }
            ("textDocument/didChange", None) => {
                let last = params["contentChanges"].as_array().and_then(|c| c.last());
                self.hold(
                    params["textDocument"]["uri"].as_str(),
                    last.and_then(|c| c["text"].as_str()),
                );
                self.diagnostics(app)
            }
            ("textDocument/didSave", None) => {
                let path = params["textDocument"]["uri"].as_str().and_then(path_of);
                if path.is_some_and(|p| app.told_saved(&p)) {
                    app.check_edited();
                }
                self.diagnostics(app)
            }
            ("textDocument/didClose", None) => {
                let uri = params["textDocument"]["uri"].as_str().unwrap_or_default();
                self.open.remove(uri);
                self.sent.remove(uri);
                vec![published(uri, vec![])]
            }
            _ => vec![],
        }
    }

    /// The diagnostics of each file open that differ from those last sent:
    /// to send after the notebook changes, and after each change here.
    pub fn diagnostics(&mut self, app: &App) -> Vec<Value> {
        let mut out = vec![];
        for (uri, text) in &self.open {
            let now = Value::Array(diagnosed(app, uri, text));
            if self.sent.get(uri) != Some(&now) {
                self.sent.insert(uri.clone(), now.clone());
                out.push(published(uri, now.as_array().cloned().unwrap_or_default()));
            }
        }
        out
    }

    /// Hold the text an editor has of a file, by its URI.
    fn hold(&mut self, uri: Option<&str>, text: Option<&str>) {
        if let (Some(uri), Some(text)) = (uri, text) {
            self.open.insert(uri.to_string(), text.to_string());
        }
    }

    /// What the memex read in the item on the line asked about, and its
    /// findings, as Markdown; nothing, if no item is there.
    fn hover(&self, app: &App, params: &Value) -> Value {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or_default();
        let line = params["position"]["line"].as_u64().unwrap_or(u64::MAX) as usize;
        let item = self
            .items(app, uri)
            .into_iter()
            .find(|(b, _)| (b.lines.0..=b.lines.1).contains(&line))
            .and_then(|(_, item)| item);
        match item {
            Some(item) => json!({"contents": {"kind": "markdown", "value": said_of(app, item)}}),
            None => Value::Null,
        }
    }

    /// The bullets of a file open, each with the item it keeps.
    fn items(&self, app: &App, uri: &str) -> Vec<(Bullet, Option<u64>)> {
        let held = self.open.get(uri).zip(path_of(uri));
        held.and_then(|(text, path)| app.edited_items(&path, text))
            .unwrap_or_default()
    }
}

/// What the server can do: hold each file's whole text as it changes,
/// hear of saves, and answer hovers.
fn capabilities() -> Value {
    json!({
        "capabilities": {
            "textDocumentSync": {"openClose": true, "change": 1, "save": true},
            "hoverProvider": true
        },
        "serverInfo": {"name": "memex"}
    })
}

/// A file's diagnostics, as the protocol publishes them.
fn published(uri: &str, diagnostics: Vec<Value>) -> Value {
    notice(
        "textDocument/publishDiagnostics",
        json!({"uri": uri, "diagnostics": diagnostics}),
    )
}

/// The diagnostics of a text an editor holds: each finding on an item, an
/// error if it is a violation, else a warning. Why a text was not read is
/// in the hover alone: most of a notebook is prose, and it would mark
/// nearly every line.
fn diagnosed(app: &App, uri: &str, text: &str) -> Vec<Value> {
    let Some(items) = path_of(uri).and_then(|p| app.edited_items(&p, text)) else {
        return vec![];
    };
    let eval = app.reason.eval[0].as_ref();
    let outline = &app.notebook.outline;
    let mut out = vec![];
    for (b, item) in items {
        let Some(item) = item else { continue };
        let marks = eval
            .map(|e| item_marks(e, outline, item))
            .unwrap_or_default();
        for m in marks {
            out.push(diagnostic(&b, if m.loud { 1 } else { 2 }, &m.text));
        }
    }
    out
}

/// A diagnostic over a bullet's lines.
fn diagnostic(b: &Bullet, severity: u8, message: &str) -> Value {
    json!({
        "range": {
            "start": {"line": b.lines.0, "character": 0},
            "end": {"line": b.lines.1 + 1, "character": 0}
        },
        "severity": severity,
        "source": "memex",
        "message": message
    })
}

/// What the memex says of an item: its number, what it read in its text,
/// and its findings.
fn said_of(app: &App, item: u64) -> String {
    let outline = &app.notebook.outline;
    let mut said = vec![format!("**{}**", outline.number(item))];
    match outline.readings.get(&item) {
        Some(r) if !r.said.is_empty() => {
            said.push("Read as:".into());
            said.extend(
                r.said
                    .iter()
                    .map(|(kind, prolog)| format!("- {kind}: `{prolog}`")),
            );
        }
        _ => said.push(match app.session.prose_hint(item) {
            Some(why) => format!("Not read as statements: {why}"),
            None => "Not read as statements.".into(),
        }),
    }
    let eval = app.reason.eval[0].as_ref();
    let marks = eval
        .map(|e| item_marks(e, outline, item))
        .unwrap_or_default();
    if !marks.is_empty() {
        said.push("Findings:".into());
        said.extend(marks.iter().map(|m| format!("- {}", m.text)));
    }
    said.join("\n\n")
}

/// The path a `file:` URI names, its escapes undone.
fn path_of(uri: &str) -> Option<PathBuf> {
    let escaped = uri.strip_prefix("file://")?;
    let bytes = escaped.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| (*b as char).to_digit(16));
        match (bytes[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (b, _, _) => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok().map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_uri_names_its_path_with_its_escapes_undone() {
        // Catches a path with a space or a non-ASCII letter not found.
        assert_eq!(
            path_of("file:///tmp/my%20notes/caf%C3%A9.md"),
            Some("/tmp/my notes/café.md".into())
        );
        assert_eq!(path_of("untitled:1"), None);
        assert_eq!(path_of("file:///a%2"), Some("/a%2".into()));
    }
}
