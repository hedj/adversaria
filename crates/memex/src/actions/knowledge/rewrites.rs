//! `check english`: Claude asked for the English the notebook reads of an
//! item's text that did not read, and its answer taken in when it comes
//! (crate::claude; docs/design.md § Claude's rewrites). Each candidate is
//! read as typed text is; the first that reads is offered as the item's
//! mend, recorded as an offer, and `adopt fix` takes it, marked as the
//! suggestion it adopts.

use crate::app::App;
use format::bodies::{Mark, Offer, View};
use format::terms::Term;
use std::collections::BTreeSet;

/// At most this many of the notebook's names go with a question.
const NAMES: usize = 200;

impl App {
    /// Ask Claude, in a thread of its own, for the notebook's English of
    /// the target's text, which was written in this session and did not
    /// read.
    pub(crate) fn check_english(&mut self, target: u64) -> Result<String, String> {
        let outline = &self.notebook.outline;
        if let Some(a) = self.session.asking() {
            let n = outline.number(a.item);
            return Err(format!("Claude is still answering about {n}"));
        }
        if self.session.prose_hint(target).is_none() {
            return Err(
                "Claude is asked only of a text written in this session that did not read".into(),
            );
        }
        let text = outline.text(target);
        let names = names_of(&self.notebook.facts_now()?);
        let wake = self.session.wake();
        let asking = crate::claude::ask(self.session.claude(), target, &text, &names, wake)?;
        let said = format!(
            "asked {} for the English of {}; what it writes is read before it is offered",
            asking.model,
            outline.number(target)
        );
        self.session.set_asking(Some(asking));
        Ok(said)
    }

    /// Take in Claude's answer, if it has come: offer the first candidate
    /// that reads as the item's mend, and say what came. Whether one came.
    pub fn take_claude(&mut self) -> bool {
        let Some(answer) = self.session.asking().and_then(|a| a.answer()) else {
            return false;
        };
        self.take_answer(answer);
        true
    }

    /// Wait for Claude's answer, if one is asked for, and take it in.
    pub fn wait_for_claude(&mut self) {
        let Some(answer) = self.session.asking().map(|a| a.wait()) else {
            return;
        };
        self.take_answer(answer);
    }

    fn take_answer(&mut self, answer: Result<Vec<String>, String>) {
        let Some(asking) = self.session.asking() else {
            return;
        };
        let (item, text, model) = (asking.item, asking.text.clone(), asking.model.clone());
        self.session.set_asking(None);
        self.session.message = match answer {
            Err(why) => format!("Claude did not answer: {why}"),
            Ok(_) if self.notebook.outline.text(item) != text => {
                format!(
                    "Claude answered after {} changed; ask again",
                    self.number(item)
                )
            }
            Ok(candidates) => self.offer_rewrite(item, &model, candidates),
        };
    }

    /// Offer the first candidate that reads as the item's mend, and record
    /// the offer; or say that none read, and why the first did not.
    fn offer_rewrite(&mut self, item: u64, model: &str, candidates: Vec<String>) -> String {
        let mut first_why = None;
        for candidate in &candidates {
            match self.reads_whole(candidate) {
                Ok(()) => {
                    self.session
                        .set_rewrite(item, candidate.clone(), model.into());
                    self.record_rewrite(item, model, candidate);
                    let n = self.number(item);
                    return format!("{model} offers for {n}: “{candidate}” · adopt fix takes it");
                }
                Err(why) => first_why = first_why.or(Some(why)),
            }
        }
        match first_why {
            None => format!("{model} gave no rewrite of {}", self.number(item)),
            Some(why) => format!(
                "none of {model}'s {} rewrites of {} reads; the first: {why}",
                candidates.len(),
                self.number(item)
            ),
        }
    }

    /// Whether a text reads whole as statements, or why not.
    fn reads_whole(&mut self, text: &str) -> Result<(), String> {
        match self.ace_read(text)? {
            crate::ace::Reading::Read(..) => Ok(()),
            crate::ace::Reading::Unread(_, crate::ace::Unread::Undated) => {
                Err(format!("“{text}” is in the past and names no date"))
            }
            crate::ace::Reading::Unread(_, crate::ace::Unread::Unnamed) => {
                Err(format!("“{text}” speaks of a thing with no name"))
            }
            crate::ace::Reading::Unread(_, crate::ace::Unread::Unstated) => {
                Err(format!("“{text}” says something the notebook cannot state"))
            }
            crate::ace::Reading::NotAce(_) => Err(format!("“{text}” is not ACE")),
        }
    }

    /// Record Claude's rewrite as an offer, by its key and in its words.
    fn record_rewrite(&mut self, item: u64, model: &str, rewrite: &str) {
        let offer = Offer {
            keys: vec![rewrite_key(item, model, rewrite)],
            said: Some(vec![format!("mend {}: “{rewrite}”", self.number(item))]),
            drawn: None,
            common: Default::default(),
        };
        let _ = self.write_here(View::Offer(offer));
    }

    /// How adopting Claude's rewrite of an item marks the suggestion it
    /// adopts, if the item's mend is Claude's.
    pub(crate) fn rewrite_mark(&self, item: u64, rewrite: &str) -> Option<Mark> {
        let model = self.session.rewritten_by(item)?;
        Some(Mark {
            kind: "rewrite".into(),
            evidence: rewrite_key(item, model, rewrite),
            score: 0,
            later: Default::default(),
        })
    }

    fn number(&self, item: u64) -> String {
        self.notebook.outline.number(item)
    }
}

/// A rewrite's key: what it rewrites, into what, by which model.
fn rewrite_key(item: u64, model: &str, rewrite: &str) -> String {
    format!("rewrite({item}) | {rewrite} | {model}")
}

/// The names a world's facts use, its predicates' and its things', sorted,
/// at most NAMES of them: so that Claude reuses them.
fn names_of(facts: &[(u64, Term)]) -> Vec<String> {
    let mut names = BTreeSet::new();
    for (_, f) in facts {
        collect_names(crate::reason::claimed(f), &mut names);
    }
    names.into_iter().take(NAMES).collect()
}

fn collect_names(t: &Term, names: &mut BTreeSet<String>) {
    match t {
        Term::Atom(a) => {
            names.insert(a.clone());
        }
        Term::Compound(f, args) if f != "node_def" && f != "rule_def" => {
            names.insert(f.clone());
            args.iter().for_each(|a| collect_names(a, names));
        }
        _ => {}
    }
}
