//! `check english`: Claude asked for the English the notebook reads of an
//! item whose text did not read (docs/design.md § Claude's rewrites),
//! through a stub of the Messages API on this machine: no request leaves
//! it, and the key is no real one. These need APE: the Nix shell sets
//! APE_HOME.

mod support;

use format::record::EntryKind;
use memex::claude::Endpoint;
use serde_json::json;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, channel};
use support::Room;

const NOTE: &str = "The lab found 18 parts per billion in Well 3 in March.";
const MODEL: &str = "claude-opus-5-5";

/// A stub of the Messages API that answers one request with a status and
/// a body, and hands over the request it was sent: its head and body.
fn stub(status: &str, body: String) -> (String, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (send, got) = channel();
    let status = status.to_string();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let (head, length) = request_head(&mut reader);
        let mut sent = vec![0; length];
        reader.read_exact(&mut sent).unwrap();
        let reply = format!(
            "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(reply.as_bytes()).unwrap();
        let _ = send.send(head + &String::from_utf8_lossy(&sent));
    });
    (format!("http://127.0.0.1:{port}/v1/messages"), got)
}

/// A request's head, and the length of its body.
fn request_head(reader: &mut impl BufRead) -> (String, usize) {
    let (mut head, mut length) = (String::new(), 0);
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let lower = line.to_ascii_lowercase();
        if let Some(n) = lower.strip_prefix("content-length:") {
            length = n.trim().parse().unwrap();
        }
        head.push_str(&line);
        if line == "\r\n" {
            return (head, length);
        }
    }
}

/// A reply of the Messages API whose text gives these candidates.
fn answer(candidates: &[&str]) -> String {
    let text = json!({ "candidates": candidates }).to_string();
    json!({"stop_reason": "end_turn", "content": [{"type": "text", "text": text}]}).to_string()
}

/// A memex that asks Claude at a URL, with a note that does not read.
fn noted(name: &str, url: &str, key: Option<&str>) -> Room {
    let mut r = Room::new(name);
    let endpoint = Endpoint {
        url: url.into(),
        key: key.map(String::from),
        model: MODEL.into(),
    };
    r.app.session.set_claude(endpoint);
    r.items(&[NOTE]);
    r.app.idle();
    r
}

#[test]
fn a_rewrite_that_reads_is_offered_and_adopt_fix_takes_it_as_a_suggestion() {
    // Catches a candidate offered unread, the first that reads passed
    // over, the request without its key, version, model, schema or note,
    // the offer unrecorded, or the adoption not marked as a suggestion.
    // Read on 17 December 2026, "in March" is March 2026 (docs/design.md
    // § Granules of time).
    let rewrite = "The lead of Well-3 was 18 in March.";
    let (url, got) = stub("200 OK", answer(&["The lab finds lead.", rewrite]));
    let mut r = noted("claude-offer", &url, Some("test-key"));
    r.app.reason.day = Some((2026, 12, 17));
    r.command("check english");
    r.app.wait_for_claude();
    let offered = format!("{MODEL} offers for 1: “{rewrite}” · adopt fix takes it");
    assert_eq!(r.app.session.message, offered);
    let sent = got.recv().unwrap();
    for part in [
        "x-api-key: test-key",
        "anthropic-version: 2026-10-21",
        MODEL,
        "json_schema",
        NOTE,
    ] {
        assert!(sent.contains(part), "{part:?} not in {sent}");
    }
    let offer = r.body_of(r.last(EntryKind::View));
    assert_eq!(offer["op"], "offer");
    assert!(
        offer["keys"][0].as_str().unwrap().contains(rewrite),
        "{offer}"
    );
    let mends: Vec<_> = r
        .app
        .open_offers()
        .into_iter()
        .filter(|o| o.kind == "mend")
        .collect();
    assert_eq!(mends[0].source, format!("Claude, {MODEL}"));
    r.command("adopt fix");
    assert_eq!(r.text(r.app.cursor()), rewrite);
    let adopted = r.body_of(r.last(EntryKind::Edit));
    assert_eq!(adopted["suggestion"]["kind"], "rewrite", "{adopted}");
    r.app.idle();
    let facts = memex::store::facts(r.app.journal().entries(), r.app.notebook.tip).unwrap();
    let shown: Vec<String> = facts.iter().map(|(_, f)| memex::reason::show(f)).collect();
    assert!(
        shown.contains(&"holds_at(lead(well_3, 18), date(2026, 3))".to_string()),
        "{shown:?}"
    );
}

#[test]
fn rewrites_that_do_not_read_are_not_offered() {
    // Catches a candidate offered though the reader does not read it.
    let (url, _got) = stub("200 OK", answer(&["The lab finds lead."]));
    let mut r = noted("claude-unread", &url, Some("test-key"));
    r.command("check english");
    r.app.wait_for_claude();
    let said = &r.app.session.message;
    assert!(
        said.starts_with(&format!("none of {MODEL}'s 1 rewrites of 1 reads")),
        "{said}"
    );
    assert!(r.app.open_offers().iter().all(|o| o.kind != "mend"));
}

#[test]
fn a_rewrite_in_the_past_with_no_date_is_refused_for_that() {
    // Catches a rewrite that names no date refused for another reason,
    // which would not say what it left out.
    let (url, _got) = stub("200 OK", answer(&["The lead of Well-3 was not 18."]));
    let mut r = noted("claude-undated", &url, Some("test-key"));
    r.command("check english");
    r.app.wait_for_claude();
    let said = &r.app.session.message;
    assert!(
        said.ends_with("“The lead of Well-3 was not 18.” is in the past and names no date"),
        "{said}"
    );
}

#[test]
fn a_refusal_or_an_error_is_said_and_offers_nothing() {
    // Catches a refusal or an API error read as an empty answer, or not
    // said.
    let refused =
        json!({"stop_reason": "refusal", "stop_details": {"category": "cyber"}, "content": []});
    let (url, _got) = stub("200 OK", refused.to_string());
    let mut r = noted("claude-refused", &url, Some("test-key"));
    r.command("check english");
    r.app.wait_for_claude();
    assert_eq!(
        r.app.session.message,
        "Claude did not answer: Claude declined (cyber)"
    );
    let error =
        json!({"type": "error", "error": {"type": "rate_limit_error", "message": "slow down"}});
    let (url, _got) = stub("429 Too Many Requests", error.to_string());
    let mut r = noted("claude-error", &url, Some("test-key"));
    r.command("check english");
    r.app.wait_for_claude();
    let said = "Claude did not answer: the API answered 429, rate_limit_error: slow down";
    assert_eq!(r.app.session.message, said);
}

#[test]
fn claude_is_not_asked_without_a_key_or_of_a_text_that_reads() {
    // Catches a request sent with no key, or of text the notebook reads.
    let mut r = noted("claude-no-key", "http://127.0.0.1:9/v1/messages", None);
    assert!(r.refused("check english").contains("ANTHROPIC_API_KEY"));
    let mut r = Room::new("claude-reads");
    r.app.session.set_claude(Endpoint {
        url: "http://127.0.0.1:9/v1/messages".into(),
        key: Some("k".into()),
        model: MODEL.into(),
    });
    r.items(&["The lead of Well-3 is 18."]);
    r.app.idle();
    assert!(r.refused("check english").contains("did not read"));
}

#[test]
fn an_answer_about_a_text_changed_since_is_not_offered() {
    // Catches a rewrite of the old text offered as a mend of the new.
    let (url, _got) = stub("200 OK", answer(&["The lead of Well-3 was 18 in March."]));
    let mut r = noted("claude-changed", &url, Some("test-key"));
    r.command("check english");
    r.typ(" Again.");
    r.app.flush();
    r.app.wait_for_claude();
    assert_eq!(
        r.app.session.message,
        "Claude answered after 1 changed; ask again"
    );
    assert!(r.app.open_offers().iter().all(|o| o.kind != "mend"));
}
