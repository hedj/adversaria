//! Claude's rewrite of free English into the English the notebook reads
//! (docs/design.md § Claude's rewrites): asked by `check english` of an
//! item whose text did not read, through the Messages API, in a thread of
//! its own so that no key waits; each candidate is then read by the
//! reader, and the first that reads is offered as the item's mend. The
//! request goes as curl posts it, as the source check's does, with the
//! key on curl's standard input, never among its arguments.

use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

/// The model asked, unless ANTHROPIC_MODEL names another.
pub const MODEL: &str = "claude-opus-5-5";
const API_VERSION: &str = "2026-10-21";
/// The beta of the server-side fallback, which reruns a request a safety
/// classifier declines on a model that may answer it.
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";
/// At most this many candidates are asked for.
const CANDIDATES: usize = 3;

/// Where Claude is asked, with what key, and which model.
#[derive(Debug, Clone, PartialEq)]
pub struct Endpoint {
    pub url: String,
    pub key: Option<String>,
    pub model: String,
}

impl Endpoint {
    /// The Messages API, the key from ANTHROPIC_API_KEY, and the model
    /// from ANTHROPIC_MODEL; ANTHROPIC_BASE_URL may name another server,
    /// as Anthropic's own clients allow.
    pub fn from_env() -> Endpoint {
        let var = |name| std::env::var(name).ok().filter(|v: &String| !v.is_empty());
        let base = var("ANTHROPIC_BASE_URL").unwrap_or("https://api.anthropic.com".into());
        Endpoint {
            url: format!("{}/v1/messages", base.trim_end_matches('/')),
            key: var("ANTHROPIC_API_KEY"),
            model: var("ANTHROPIC_MODEL").unwrap_or(MODEL.into()),
        }
    }
}

/// Called when an answer has come, so that the window takes it in.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// A question to Claude under way: the item asked about, its text then,
/// the model, and the answer when it comes: Claude's candidates, or why
/// there are none.
pub struct Asking {
    pub item: u64,
    pub text: String,
    pub model: String,
    answer: Receiver<Result<Vec<String>, String>>,
}

impl Asking {
    /// The answer, if it has come.
    pub fn answer(&self) -> Option<Result<Vec<String>, String>> {
        match self.answer.try_recv() {
            Ok(answer) => Some(answer),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("the asking stopped".into())),
        }
    }

    /// Wait for the answer.
    pub fn wait(&self) -> Result<Vec<String>, String> {
        self.answer
            .recv()
            .map_err(|_| "the asking stopped".to_string())?
    }
}

/// Ask Claude, in a thread of its own, for the notebook's English of an
/// item's text, given the names the notebook uses.
pub fn ask(
    endpoint: &Endpoint,
    item: u64,
    text: &str,
    names: &[String],
    wake: Option<Wake>,
) -> Result<Asking, String> {
    let key = endpoint
        .key
        .clone()
        .ok_or("Claude is not asked: ANTHROPIC_API_KEY is not set where the memex runs")?;
    let body = request(&endpoint.model, text, names).to_string();
    let url = endpoint.url.clone();
    let (send, answer) = channel();
    std::thread::spawn(move || {
        let _ = send.send(reply(&url, &key, &body));
        wake.iter().for_each(|wake| wake());
    });
    Ok(Asking {
        item,
        text: text.to_string(),
        model: endpoint.model.clone(),
        answer,
    })
}

/// What Claude is told: the English the notebook reads, with examples,
/// and what it must not do.
const SYSTEM: &str = "\
You rewrite one note from a personal notebook into the controlled English \
the notebook reads: Attempto Controlled English (ACE), as the notebook \
extends it. The notebook reads each sentence of your rewrite as a fact, a \
claim, a rule or a constraint, and checks it with a parser; a rewrite that \
does not parse is discarded.

Write only sentences of these forms:
- A fact of a named thing: The lead of Well-3 is 18. The label of Well-3 is \"Well 3\".
- A named thing is one capitalised word, or capitalised words joined by \
hyphens: Well-3, Lab-test, Council. Reuse the names the notebook already uses.
- A value with a name of its own (a box): The fund is 2000.
- What a source says, kept apart from what the user holds: Council says that \
the lead of Well-3 is 9. When the source said it goes between the verb and \
\"that\": Council said in 2023 that the lead of Well-3 was 18.
- A rule: If the repair is X and the survey is Y then the cost is X + Y.
- A constraint: Nothing has more than 1 lead. The lead of Well-3 is not \
greater than 15.
- A time at the end of a sentence: in 2024, in 2024-03, on 2024-03-15, at \
2PM on 2024-03-15, at 14:30 on 2024-03-15.
- When a state starts or stops, at the end of a sentence: from 2024, until \
2025, from 2024 until 2025, after 2024-03-15, before 2025, from 9AM until \
5PM on 2024-03-15. Not \"to\" or \"since\".
- Words read on the day of writing: now, today, a weekday (the latest one), \
a month (the latest one) and a clock time with no day: The lead of Well-3 \
is 12 now. The lead of Well-3 was 18 until today. The lead of Well-3 was 9 \
on Tuesday at 2PM.
- The simple past: The lead of Well-3 was 18 in March.
- A negation: The lead of Well-3 is not 18. In the past, only with a time of \
its own: Lab-1 did not test Well-3 in 2024.

Do not write: units after numbers (write 18, not 18 parts per billion), the \
future, the perfect (has tested), a negation in the past with no time of its \
own, a time phrase at the start of a sentence, noon (write 12PM), a month \
and a year in words (write 2024-03, not March 2024), a weekday or a month in \
lower case, a clock time set apart from its day by a comma, or two \
sentences joined by a comma. Keep every number and name the note gives; state nothing the note \
does not state; leave out what cannot be said in these forms. Each candidate \
is a whole rewrite of the note, best first, at most three.";

/// The schema of Claude's answer: its candidates.
fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "candidates": {"type": "array", "items": {"type": "string"}}
        },
        "required": ["candidates"],
        "additionalProperties": false
    })
}

/// The body of the request: the note, and the names the notebook uses.
pub fn request(model: &str, text: &str, names: &[String]) -> Value {
    let names = match names {
        [] => "(none yet)".to_string(),
        _ => names.join(", "),
    };
    let user = format!("Names and words the notebook already uses: {names}\n\nThe note:\n{text}");
    json!({
        "model": model,
        "max_tokens": 16000,
        "fallbacks": "default",
        "output_config": {
            "effort": "medium",
            "format": {"type": "json_schema", "schema": schema()}
        },
        "system": SYSTEM,
        "messages": [{"role": "user", "content": user}]
    })
}

/// Claude's candidates for a request, or why there are none.
fn reply(url: &str, key: &str, body: &str) -> Result<Vec<String>, String> {
    let (status, reply) = post(url, key, body)?;
    candidates(&status, &reply)
}

/// Post a body to the Messages API: the HTTP status, and the reply.
fn post(url: &str, key: &str, body: &str) -> Result<(String, String), String> {
    let mut curl = Command::new("curl")
        .args(["--config", "-", "-sS", "--max-time", "120"])
        .args(["--proto", "=https,http", "--noproxy", "localhost,127.0.0.1"])
        .args(["-w", "\n%{http_code}"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run curl: {e}"))?;
    let config = curl_config(url, key, body);
    let mut stdin = curl.stdin.take().ok_or("curl took no input")?;
    stdin
        .write_all(config.as_bytes())
        .map_err(|e| format!("cannot write to curl: {e}"))?;
    drop(stdin);
    let out = curl.wait_with_output().map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("the request failed: {}", why.trim()));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (reply, status) = text.rsplit_once('\n').unwrap_or(("", ""));
    Ok((status.trim().to_string(), reply.to_string()))
}

/// curl's configuration of the request, read from its standard input, so
/// that the key is in no process's arguments.
fn curl_config(url: &str, key: &str, body: &str) -> String {
    let lines = [
        ("url", url.to_string()),
        ("header", format!("x-api-key: {key}")),
        ("header", format!("anthropic-version: {API_VERSION}")),
        ("header", format!("anthropic-beta: {FALLBACK_BETA}")),
        ("header", "content-type: application/json".to_string()),
        ("data-binary", body.to_string()),
    ];
    let line = |(name, value): &(&str, String)| format!("{name} = \"{}\"\n", quoted(value));
    lines.iter().map(line).collect()
}

/// A value as a curl configuration writes one in double quotes.
fn quoted(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// Claude's candidates in a reply, or why there are none: an error the
/// API names, a refusal, an answer cut short, or one not of the schema.
pub fn candidates(status: &str, reply: &str) -> Result<Vec<String>, String> {
    let v: Value = serde_json::from_str(reply)
        .map_err(|_| format!("the API answered {status}, not in JSON"))?;
    if status != "200" {
        let kind = v["error"]["type"].as_str().unwrap_or("error");
        let why = v["error"]["message"].as_str().unwrap_or("");
        return Err(format!("the API answered {status}, {kind}: {why}"));
    }
    match v["stop_reason"].as_str() {
        Some("refusal") => {
            let category = v["stop_details"]["category"].as_str().unwrap_or("unnamed");
            return Err(format!("Claude declined ({category})"));
        }
        Some("max_tokens") => return Err("Claude's answer was cut short".into()),
        _ => {}
    }
    let blocks = v["content"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let text = blocks
        .iter()
        .filter(|b| b["type"] == "text")
        .filter_map(|b| b["text"].as_str())
        .collect::<String>();
    let answer: Value = serde_json::from_str(&text)
        .map_err(|_| "Claude's answer is not in the form asked for".to_string())?;
    let found = answer["candidates"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let found = found.iter().filter_map(Value::as_str).map(str::trim);
    let found: Vec<String> = found.filter(|c| !c.is_empty()).map(String::from).collect();
    Ok(found.into_iter().take(CANDIDATES).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ace::{Ace, Reading, WrittenOn, words_of};

    /// The sentences and the time phrases the grammar gives Claude, and
    /// what it tells Claude not to write.
    const SENTENCES: [&str; 14] = [
        "The lead of Well-3 is 18.",
        "The label of Well-3 is \"Well 3\".",
        "The fund is 2000.",
        "Council says that the lead of Well-3 is 9.",
        "Council said in 2023 that the lead of Well-3 was 18.",
        "If the repair is X and the survey is Y then the cost is X + Y.",
        "Nothing has more than 1 lead.",
        "The lead of Well-3 is not greater than 15.",
        "The lead of Well-3 is 12 now.",
        "The lead of Well-3 was 18 until today.",
        "The lead of Well-3 was 9 on Tuesday at 2PM.",
        "The lead of Well-3 was 18 in March.",
        "The lead of Well-3 is not 18.",
        "Lab-1 did not test Well-3 in 2024.",
    ];
    const PHRASES: [&str; 11] = [
        "in 2024",
        "in 2024-03",
        "on 2024-03-15",
        "at 2PM on 2024-03-15",
        "at 14:30 on 2024-03-15",
        "from 2024",
        "until 2025",
        "from 2024 until 2025",
        "after 2024-03-15",
        "before 2025",
        "from 9AM until 5PM on 2024-03-15",
    ];
    const NOT_WRITTEN: [&str; 6] = [
        "The lead of Well-3 was not 18.",
        "The lead of Well-3 is 18 at noon.",
        "The lead of Well-3 is 18 in March 2024.",
        "The lead of Well-3 is 18 on tuesday.",
        "The lead of Well-3 is 18 on 2024-03-15, at 2PM.",
        "Now the lead of Well-3 is 12.",
    ];

    #[test]
    fn each_form_the_grammar_gives_reads_and_each_it_forbids_does_not() {
        // Catches the grammar telling Claude a form the reader does not
        // read, so every rewrite in it is thrown away, or one it reads
        // left out of the grammar's list here. Read on Thursday
        // 17 December 2026, as "now" and "on Tuesday" need a day.
        let mut ace = Ace::start().unwrap();
        let words = words_of(&[]);
        let runs = [(0, WrittenOn::Day(2026, 12, 17))];
        let mut read = |text: &str| ace.read_with(&words, &runs, text).unwrap();
        let given = SENTENCES.map(|t| (t, t.to_string()));
        let phrased = PHRASES.map(|p| (p, format!("The lead of Well-3 is 18 {p}.")));
        for (form, text) in given.iter().chain(&phrased) {
            assert!(SYSTEM.contains(form), "the grammar lacks {form:?}");
            let reading = read(text);
            assert!(matches!(reading, Reading::Read(..)), "{text}: {reading:?}");
        }
        for text in NOT_WRITTEN {
            let reading = read(text);
            assert!(!matches!(reading, Reading::Read(..)), "{text}: {reading:?}");
        }
    }

    #[test]
    fn the_request_asks_for_candidates_in_a_schema_and_sends_no_sampling() {
        // Catches a request the API refuses at version 2026-10-21 (a
        // temperature), one that asks for free text, or the note left out.
        let r = request(MODEL, "The lab found 18 ppb.", &["well_3".into()]);
        assert_eq!(r["model"], MODEL);
        assert!(r.get("temperature").is_none() && r.get("thinking").is_none());
        assert_eq!(r["output_config"]["format"]["type"], "json_schema");
        let schema = &r["output_config"]["format"]["schema"];
        assert_eq!(schema["required"], json!(["candidates"]));
        assert_eq!(schema["additionalProperties"], false);
        let said = r["messages"][0]["content"].as_str().unwrap();
        assert!(said.contains("The lab found 18 ppb.") && said.contains("well_3"));
    }

    #[test]
    fn the_key_and_the_body_are_quoted_for_curl() {
        // Catches a quote or a backslash in the note ending curl's value
        // early, so the body sent is not the body built.
        let c = curl_config("u", "k\"ey", "{\"a\":\"b\\\\n\"}");
        assert!(c.contains("header = \"x-api-key: k\\\"ey\"\n"), "{c}");
        assert!(
            c.contains("data-binary = \"{\\\"a\\\":\\\"b\\\\\\\\n\\\"}\"\n"),
            "{c}"
        );
        assert!(c.contains("anthropic-version: 2026-10-21"), "{c}");
    }

    #[test]
    fn a_reply_gives_its_candidates_or_says_why_none() {
        // Catches a refusal, an error, or a cut answer read as candidates,
        // and blank or extra candidates kept.
        let ok = json!({"stop_reason": "end_turn", "content": [
            {"type": "thinking", "thinking": ""},
            {"type": "text", "text": "{\"candidates\": [\" A. \", \"\", \"B.\", \"C.\", \"D.\"]}"}
        ]});
        assert_eq!(
            candidates("200", &ok.to_string()).unwrap(),
            ["A.", "B.", "C."]
        );
        let refused =
            json!({"stop_reason": "refusal", "stop_details": {"category": "cyber"}, "content": []});
        assert_eq!(
            candidates("200", &refused.to_string()).unwrap_err(),
            "Claude declined (cyber)"
        );
        let cut = json!({"stop_reason": "max_tokens", "content": []});
        assert!(candidates("200", &cut.to_string()).is_err());
        let error =
            json!({"type": "error", "error": {"type": "rate_limit_error", "message": "slow down"}});
        let why = candidates("429", &error.to_string()).unwrap_err();
        assert_eq!(why, "the API answered 429, rate_limit_error: slow down");
        assert!(candidates("502", "<html>").is_err());
    }
}
