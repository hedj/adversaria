//! The measures report (docs/plan.md, Milestone 7), from the journal alone.
//!
//! Every entry is one user action, one observation the memex recorded, or
//! an entry the memex wrote on its own (from version 2, marked
//! `"by": "memex"`: a session's start, a reading of a text and what it
//! states, relinking, the record that closes a save of a file edited in
//! the user's own editor), which is not the user's action. A save's
//! edits are the user's writing; what the user searched or navigated in
//! that editor is not recorded, so the report counts saves apart.
//! Actions by kind, after Licklider's count of his own work:
//! * writing: edit (create, text, move, delete, facts, derive, constraint), link, name;
//! * searching: view leap and find;
//! * following links: view follow;
//! * navigating: view move, fold, pane, scope; view go (to an address),
//!   back and forward; view world that goes to a world (`go`), leaving the
//!   one shown open;
//! * deciding: adopt, retract, suppose, undo, redo, purge, view dismiss, and
//!   view world that dismisses or adopts a world;
//! * checking: view interrogate; view move that ends with the inspector
//!   showing a claim's questions (`inspects`); facts that are rulings;
//!   and view verdict, the user's word on whether a finding is right;
//! * importing: import; exporting: view export.
//!
//! A view written (from version 2) records only where writing left the
//! cursor: in the text typed, on an item made, off one deleted. It is
//! part of the writing before it, not an action, and not navigating.
//!
//! A verdict (version 2) is the user's word on findings: a real error, the
//! rule is wrong, the text was misread, or known already. A finding
//! judged more than once counts by its last verdict.
//!
//! Clerical work is searching, following links and navigating.
//! Observations (not actions): view observed (the violations and
//! disagreements reasoning found) and view offer (each suggestion the
//! memex made, in its words, from version 3; an offer of version 1 or 2,
//! recorded only once drawn on the screen, is marked `drawn` when
//! migrated, and those counted apart; so is each offer of a journal of
//! version 1 or 2 not migrated, whose entry 1 names no version).
//! A suggestion is adopted by an entry that carries "suggestion"; it is
//! later retracted if a retract entry names that entry.
//! A violation is gone if a later observation in the actual world no
//! longer shows it. Why it went is what that observation records under
//! `gone` (version 2): corrected, its rule changed or deleted, an item
//! under it deleted, or such an item's text no longer read; without a
//! record, as in version 1, the reason is unrecorded.

use format::bodies::{Body, Common, Edit, Gone, Observed, View};
use format::record::{Entry, EntryKind};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The verdicts on findings, as verdict entries name them.
pub const VERDICTS: [&str; 4] = ["error", "rule", "misread", "known"];

/// Why a violation went, as observed entries record it, and when they
/// record nothing.
pub const WHY: [&str; 5] = ["corrected", "rule", "deleted", "unread", "unrecorded"];

pub const KINDS: [&str; 8] = [
    "writing",
    "searching",
    "following links",
    "navigating",
    "deciding",
    "checking",
    "importing",
    "exporting",
];

#[derive(Debug, Default, PartialEq)]
pub struct Report {
    pub entries: usize,
    pub actions: BTreeMap<&'static str, usize>,
    pub observations: usize,
    /// Entries the memex wrote on its own, other than observations.
    pub by_memex: usize,
    /// View entries that record only where writing left the cursor.
    pub left_by_writing: usize,
    /// Entries that are none of these: the memex's first entry, or a view
    /// the report does not know. Counted, not hidden.
    pub unclassified: usize,
    pub offered: usize,
    /// Of those offered, the ones recorded by version 1 or 2, which
    /// recorded a suggestion only once it was drawn.
    pub offered_drawn: usize,
    pub adopted: usize,
    pub dismissed: usize,
    pub adopted_then_retracted: usize,
    pub violations_seen: usize,
    /// Violations later gone in the actual world.
    pub violations_gone: usize,
    /// Of those, the ones gone because their facts were corrected.
    pub violations_corrected: usize,
    /// Of those gone, how many went for each reason, as WHY names them.
    pub gone_why: BTreeMap<&'static str, usize>,
    pub disagreements_seen: usize,
    /// The findings given a verdict, by their last verdict, as VERDICTS
    /// names them.
    pub verdicts: BTreeMap<&'static str, usize>,
    /// Saves of a file edited in the user's own editor, and the entries
    /// they wrote.
    pub saves: usize,
    pub saved_entries: usize,
}

/// Whether a facts edit states a ruling: a fact ruling(...), not any
/// fact that holds the word.
fn states_a_ruling(common: &Common) -> bool {
    common.facts().iter().any(|f| f["f"] == "ruling")
}

/// The kind of action an entry is, or None for an observation (or the first
/// entry, which the memex writes itself). An edit, a link or a name is
/// writing by its kind, whether or not its body reads.
pub fn kind(e: &Entry) -> Option<&'static str> {
    let common = common(e);
    let adopts = common.suggestion.is_some();
    match (e.kind(), Body::of(e)) {
        (EntryKind::Edit, Some(Body::Edit(Edit::Init(_)))) => None,
        (EntryKind::Edit, Some(Body::Edit(Edit::Facts(_)))) if states_a_ruling(&common) => {
            Some("checking")
        }
        (EntryKind::Edit | EntryKind::Link | EntryKind::Name, _) if adopts => Some("deciding"),
        (EntryKind::Edit | EntryKind::Link | EntryKind::Name, _) => Some("writing"),
        (
            EntryKind::Adopt
            | EntryKind::Retract
            | EntryKind::Suppose
            | EntryKind::Undo
            | EntryKind::Redo
            | EntryKind::Purge,
            _,
        ) => Some("deciding"),
        (EntryKind::Import, _) => Some("importing"),
        (EntryKind::View, Some(Body::View(v))) => view_kind(&v),
        (EntryKind::View, _) => None,
    }
}

/// The kind of action a view is: a move to a claim item, which shows its
/// questions in the inspector without a command (docs/concepts.md,
/// decision 4), is a check.
fn view_kind(v: &View) -> Option<&'static str> {
    match v {
        View::Leap(_) | View::Find(_) => Some("searching"),
        View::Follow(_) => Some("following links"),
        View::Move(m) if m.state.inspects.is_some() => Some("checking"),
        View::Move(_)
        | View::Fold(_)
        | View::Pane(_)
        | View::Scope(_)
        | View::Go(_)
        | View::Back(_)
        | View::Forward(_) => Some("navigating"),
        View::World(w) if w.go.is_some() => Some("navigating"),
        View::Dismiss(_) | View::World(_) => Some("deciding"),
        View::Interrogate(_) | View::Verdict(_) => Some("checking"),
        View::Export(_) => Some("exporting"),
        View::Start(_) | View::Written(_) | View::Observed(_) | View::Offer(_) => None,
    }
}

/// What an entry's body holds that any body may; nothing, if it holds
/// none or that does not read.
fn common(e: &Entry) -> Common {
    let common = e.body().map(Common::of);
    common.and_then(Result::ok).unwrap_or_default()
}

/// An entry's view, if it is one that reads.
fn view_of(e: &Entry) -> Option<View> {
    match Body::of(e)? {
        Body::View(v) => Some(v),
        _ => None,
    }
}

pub fn measure(entries: &[Entry]) -> Report {
    let mut r = Report::of(entries.len());
    let (mut offers, mut watch) = (Offers::default(), Watch::default());
    for e in entries {
        r.count(e);
        offers.read(e);
        watch.read(e);
    }
    offers.report(&mut r, &retracted(entries));
    watch.report(&mut r);
    r.verdicts = verdicts(entries);
    r
}

impl Report {
    /// A report of a journal of n entries, every kind of action at 0.
    fn of(n: usize) -> Report {
        let actions = KINDS.iter().map(|k| (*k, 0)).collect();
        Report {
            entries: n,
            actions,
            ..Default::default()
        }
    }

    /// An entry, as an observation, the memex's own, where writing left
    /// the cursor, an action of its kind, or none of these; and a
    /// dismissal counted.
    fn count(&mut self, e: &Entry) {
        let view = view_of(e);
        let record = matches!(view, Some(View::Observed(_) | View::Offer(_)));
        match kind(e) {
            _ if record => self.observations += 1,
            _ if common(e).by_memex() => self.by_memex += 1,
            _ if matches!(view, Some(View::Written(_))) => self.left_by_writing += 1,
            Some(k) => *self.actions.get_mut(k).unwrap() += 1,
            None => self.unclassified += 1,
        }
        if matches!(view, Some(View::Dismiss(_))) {
            self.dismissed += 1;
        }
        if let Some(Body::Edit(Edit::Saved(s))) = Body::of(e) {
            self.saves += 1;
            self.saved_entries += e.seq.saturating_sub(s.of) as usize;
        }
    }
}

/// The entries that retract entries, by the entry each retracts.
fn retracted(entries: &[Entry]) -> BTreeSet<u64> {
    let target = |e: &Entry| match Body::of(e)? {
        Body::Retract(r) => Some(r.target),
        _ => None,
    };
    entries.iter().filter_map(target).collect()
}

/// How many findings have each verdict last.
fn verdicts(entries: &[Entry]) -> BTreeMap<&'static str, usize> {
    let mut judged = Judged::default();
    entries.iter().for_each(|e| judged.read(e));
    judged.counts()
}

/// Each finding's last verdict, by its name.
#[derive(Default)]
struct Judged(BTreeMap<String, &'static str>);

impl Judged {
    /// A verdict entry: its word, for each finding it names.
    fn read(&mut self, e: &Entry) {
        let Some(View::Verdict(v)) = view_of(e) else {
            return;
        };
        let Some(word) = VERDICTS.iter().find(|w| v.verdict.as_deref() == Some(**w)) else {
            return;
        };
        let named = v.findings.into_iter();
        self.0.extend(named.map(|f| (f, *word)));
    }

    /// How many findings have each verdict last.
    fn counts(&self) -> BTreeMap<&'static str, usize> {
        let count = |v: &&str| self.0.values().filter(|w| *w == v).count();
        VERDICTS.iter().map(|v| (*v, count(v))).collect()
    }
}

/// Why each violation an observation records as gone went, by its name;
/// a reason the report does not know is unrecorded.
fn reasons(o: &Observed) -> BTreeMap<String, &'static str> {
    let each = |g: &Gone| (g.finding.clone(), reason(g.why.as_deref()));
    o.gone.iter().flatten().map(each).collect()
}

/// A reason, as WHY names it.
fn reason(why: Option<&str>) -> &'static str {
    let known = WHY.iter().find(|w| why == Some(**w));
    known.copied().unwrap_or("unrecorded")
}

/// The offers recorded by version 1 or 2, if any were: they recorded a
/// suggestion only once drawn, so they count fewer than were made.
fn drawn_said(drawn: usize) -> String {
    match drawn {
        0 => String::new(),
        n => format!(
            "; {n} of those offered recorded by version 1 or 2, which recorded only those drawn"
        ),
    }
}

/// The suggestions offered, by key, and the entries that adopted one.
#[derive(Default)]
struct Offers {
    offered: BTreeSet<String>,
    drawn: BTreeSet<String>,
    adopted: Vec<u64>,
    /// Entry 1 names no version of 3 or later: the journal was written
    /// by version 1 or 2 and not migrated, so each of its offers was
    /// recorded only once drawn.
    before_3: bool,
}

impl Offers {
    fn read(&mut self, e: &Entry) {
        if e.seq == 1 {
            let version = match Body::of(e) {
                Some(Body::Edit(Edit::Init(i))) => i.version,
                _ => None,
            };
            self.before_3 = version.is_none_or(|v| v < 3);
        }
        if common(e).suggestion.is_some() {
            self.adopted.push(e.seq);
        }
        if let Some(View::Offer(o)) = view_of(e) {
            if self.before_3 || o.drawn == Some(true) {
                self.drawn.extend(o.keys.iter().cloned());
            }
            self.offered.extend(o.keys);
        }
    }

    fn report(&self, r: &mut Report, retracted: &BTreeSet<u64>) {
        r.offered = self.offered.len();
        r.offered_drawn = self.drawn.len();
        r.adopted = self.adopted.len();
        r.adopted_then_retracted = self
            .adopted
            .iter()
            .filter(|s| retracted.contains(s))
            .count();
    }
}

/// What observations showed: the violations and disagreements seen, the
/// violations later gone in the actual world with why each went, and the
/// violations shown last.
#[derive(Default)]
struct Watch {
    violations: BTreeSet<String>,
    disagreements: BTreeSet<String>,
    gone: BTreeMap<String, &'static str>,
    last: Vec<String>,
}

impl Watch {
    fn read(&mut self, e: &Entry) {
        if let Some(View::Observed(o)) = view_of(e) {
            self.observe(&o);
        }
    }

    /// An observation: a violation that the actual world showed when last
    /// observed and does not show now is gone, for the reason recorded. A
    /// supposition's observations are seen, but compared with nothing:
    /// they are not the actual world's.
    fn observe(&mut self, o: &Observed) {
        let now = o.violations.clone();
        self.violations.extend(now.iter().cloned());
        self.disagreements.extend(o.disagreements.iter().cloned());
        if o.world.as_deref() == Some("actual") {
            self.went(&now, &reasons(o));
            self.last = now;
        }
    }

    /// Each violation shown last and not now, gone for its reason.
    fn went(&mut self, now: &[String], why: &BTreeMap<String, &'static str>) {
        let gone = self.last.iter().filter(|k| !now.contains(k));
        for k in gone {
            let reason = why.get(k).copied().unwrap_or("unrecorded");
            self.gone.insert(k.clone(), reason);
        }
    }

    fn report(&self, r: &mut Report) {
        r.violations_seen = self.violations.len();
        r.violations_gone = self.gone.len();
        r.gone_why = WHY.iter().map(|w| (*w, self.count_gone(w))).collect();
        r.violations_corrected = r.gone_why["corrected"];
        r.disagreements_seen = self.disagreements.len();
    }

    /// How many violations went for a reason.
    fn count_gone(&self, why: &str) -> usize {
        self.gone.values().filter(|w| **w == why).count()
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let actions: usize = self.actions.values().sum();
        writeln!(
            f,
            "journal: {} entries: {actions} actions, {} observations",
            self.entries, self.observations
        )?;
        writeln!(
            f,
            "other entries: {} views where writing left the cursor, {} written by the memex on its own, {} unclassified",
            self.left_by_writing, self.by_memex, self.unclassified
        )?;
        writeln!(f, "actions by kind:")?;
        for k in KINDS {
            writeln!(f, "  {k:<16} {}", self.actions[k])?;
        }
        let clerical = self.actions["searching"]
            + self.actions["following links"]
            + self.actions["navigating"];
        let share = if actions == 0 {
            0.0
        } else {
            100.0 * clerical as f64 / actions as f64
        };
        writeln!(
            f,
            "clerical share (searching, following links, navigating): {clerical} of {actions}, {share:.1}%"
        )?;
        writeln!(
            f,
            "saves from your own editor: {}, writing {} entries; what was searched or navigated there is not recorded",
            self.saves, self.saved_entries
        )?;
        writeln!(
            f,
            "suggestions: {} offered, {} adopted, {} dismissed, {} adopted and later retracted{}",
            self.offered,
            self.adopted,
            self.dismissed,
            self.adopted_then_retracted,
            drawn_said(self.offered_drawn)
        )?;
        writeln!(
            f,
            "constraint violations: {} seen, {} later gone in the actual world",
            self.violations_seen, self.violations_gone
        )?;
        let why = |w: &str| self.gone_why.get(w).copied().unwrap_or(0);
        writeln!(
            f,
            "  gone because: {} corrected, {} their rule changed or deleted, {} an item under them deleted, {} its text no longer read, {} not recorded",
            why("corrected"),
            why("rule"),
            why("deleted"),
            why("unread"),
            why("unrecorded")
        )?;
        writeln!(
            f,
            "disagreements between sources: {} seen",
            self.disagreements_seen
        )?;
        let said = |v: &str| self.verdicts.get(v).copied().unwrap_or(0);
        write!(
            f,
            "verdicts on findings: {} a real error, {} the rule is wrong, {} the text was misread, {} known already",
            said("error"),
            said("rule"),
            said("misread"),
            said("known")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn chain(bodies: &[(EntryKind, serde_json::Value)]) -> Vec<Entry> {
        let mut out: Vec<Entry> = Vec::new();
        for body in bodies {
            let entry = next(&out, body);
            out.push(entry);
        }
        out
    }

    /// The entry of a kind and a body after these, numbered after the
    /// last.
    fn next(es: &[Entry], (kind, body): &(EntryKind, serde_json::Value)) -> Entry {
        Entry::new(es.len() as u64 + 1, after(es), *kind, body.clone()).unwrap()
    }

    /// The last entry, as Entry::new names a parent.
    fn after(es: &[Entry]) -> Option<(u64, &str)> {
        es.last().map(|e| (e.seq, e.hash.as_str()))
    }

    #[test]
    fn a_violation_gone_only_in_a_supposition_is_not_gone() {
        // Catches a supposed world counted as a correction: the actual world
        // still has the violation.
        let obs = |v: &[&str], w: &str| {
            (
                EntryKind::View,
                json!({"op": "observed", "violations": v, "disagreements": [], "world": w}),
            )
        };
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            obs(&["x"], "actual"),
            obs(&[], "suppose y"),
            obs(&["x"], "actual"),
        ]);
        let r = measure(&es);
        assert_eq!((r.violations_seen, r.violations_gone), (1, 0));
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            obs(&["x"], "actual"),
            obs(&[], "actual"),
        ]);
        assert_eq!(measure(&es).violations_gone, 1);
        // A supposition's observations are not what the actual world is
        // compared with: one seen only there is not corrected, and one
        // gone from the actual world after a supposition is (the code
        // review, B1).
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            obs(&["z"], "suppose y"),
            obs(&[], "actual"),
        ]);
        assert_eq!(measure(&es).violations_gone, 0);
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            obs(&["x"], "actual"),
            obs(&[], "suppose y"),
            obs(&[], "actual"),
        ]);
        assert_eq!(measure(&es).violations_gone, 1);
    }

    #[test]
    fn what_the_memex_writes_on_its_own_is_no_action_of_the_user() {
        // Catches a reading's facts counted as the user's writing, which
        // raised the actions and lowered the clerical share.
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            (
                EntryKind::View,
                json!({"op": "start", "build": "abc", "by": "memex"}),
            ),
            (
                EntryKind::Edit,
                json!({"op": "facts", "item": 2, "by": "memex"}),
            ),
            (EntryKind::Edit, json!({"op": "facts", "item": 2})),
            (
                EntryKind::View,
                json!({"op": "offer", "keys": ["k"], "by": "memex"}),
            ),
        ]);
        let r = measure(&es);
        assert_eq!((r.by_memex, r.actions["writing"]), (2, 1));
        assert_eq!((r.observations, r.unclassified), (1, 1));
    }

    #[test]
    fn a_save_from_the_user_s_editor_is_counted_and_its_record_is_no_action() {
        // Catches a save's closing record counted as writing, or saves not
        // reported, so that a clerical share hides that some writing was
        // done where navigating is not recorded.
        let text = |add: &str| json!({"op": "text", "item": 2, "add": add, "spans": []});
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init", "version": 3})),
            (
                EntryKind::Edit,
                json!({"op": "create", "under": 0, "after": null}),
            ),
            (EntryKind::Edit, text("a")),
            (EntryKind::Edit, text("b")),
            (
                EntryKind::Edit,
                json!({"op": "saved", "file": "notes.md", "of": 3, "by": "memex"}),
            ),
        ]);
        let r = measure(&es);
        assert_eq!((r.saves, r.saved_entries), (1, 2));
        assert_eq!((r.by_memex, r.actions["writing"]), (1, 3));
        let said = r.to_string();
        assert!(
            said.contains("saves from your own editor: 1, writing 2 entries"),
            "{said}"
        );
    }

    #[test]
    fn an_offer_recorded_only_once_drawn_is_counted_apart() {
        // Catches an offer of version 1 or 2, which recorded only the
        // suggestions drawn, counted as if it recorded each one made; or
        // a suggestion offered twice counted twice.
        let offer = |keys: &[&str], drawn: bool| {
            let mut b = json!({"op": "offer", "keys": keys, "by": "memex"});
            if drawn {
                b["drawn"] = json!(true);
            }
            (EntryKind::View, b)
        };
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init", "version": 3})),
            offer(&["a", "b"], true),
            offer(&["b", "c"], false),
        ]);
        let r = measure(&es);
        assert_eq!((r.offered, r.offered_drawn), (3, 2));
        assert!(
            r.to_string()
                .contains("2 of those offered recorded by version 1 or 2"),
            "{r}"
        );
    }

    #[test]
    fn each_offer_of_a_journal_not_migrated_from_version_2_is_counted_drawn() {
        // Catches a version 2 journal read as it was written, its offers
        // not marked, counted as if it recorded each suggestion made.
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            (
                EntryKind::View,
                json!({"op": "offer", "keys": ["a"], "by": "memex"}),
            ),
        ]);
        assert_eq!(measure(&es).offered_drawn, 1);
    }

    #[test]
    fn a_violation_gone_is_counted_by_the_reason_recorded() {
        // Catches every violation that went counted as corrected, though
        // its rule was deleted; or a reason lost when none is recorded.
        let obs = |v: &[&str], gone: serde_json::Value| {
            let b = json!({"op": "observed", "violations": v, "disagreements": [], "world": "actual", "gone": gone});
            (EntryKind::View, b)
        };
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            obs(&["x", "y", "z"], json!([])),
            obs(
                &["z"],
                json!([{"finding": "x", "why": "rule"}, {"finding": "y", "why": "corrected"}]),
            ),
            obs(&[], json!(null)),
        ]);
        let r = measure(&es);
        assert_eq!(r.violations_gone, 3);
        let why = |w| r.gone_why[w];
        assert_eq!(
            (why("rule"), why("corrected"), why("unrecorded")),
            (1, 1, 1)
        );
        assert_eq!(r.violations_corrected, 1);
    }

    #[test]
    fn a_finding_counts_by_its_last_verdict() {
        // Catches verdicts not counted, or a finding judged twice counted
        // twice.
        let verdict = |word: &str, findings: &[&str]| {
            let b = json!({"op": "verdict", "verdict": word, "rule": 3, "under": 2, "findings": findings});
            (EntryKind::View, b)
        };
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            verdict("known", &["a"]),
            verdict("rule", &["b", "c"]),
            verdict("error", &["a"]),
        ]);
        let r = measure(&es);
        let said = |v| r.verdicts[v];
        assert_eq!(
            (said("error"), said("rule"), said("misread"), said("known")),
            (1, 2, 0, 0)
        );
    }

    #[test]
    fn a_move_to_a_claims_questions_is_checking() {
        // Catches a check made by selecting a claim item counted as
        // navigating: checking would fall with no less of it done.
        let moved = |inspects: serde_json::Value| {
            (EntryKind::View, json!({"op": "move", "inspects": inspects}))
        };
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            moved(json!(3)),
            moved(json!(null)),
        ]);
        assert_eq!(
            (kind(&es[1]), kind(&es[2])),
            (Some("checking"), Some("navigating"))
        );
    }

    #[test]
    fn going_to_a_world_is_navigating_and_leaving_one_is_deciding() {
        // Catches a world gone to, the one shown left open, counted as a
        // decision on that world.
        let world = |b: serde_json::Value| (EntryKind::View, b);
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            world(json!({"op": "world", "go": 0})),
            world(json!({"op": "world", "close": true})),
            world(json!({"op": "world", "commit": true})),
        ]);
        let kinds: Vec<_> = es[1..].iter().map(kind).collect();
        assert_eq!(
            kinds,
            [Some("navigating"), Some("deciding"), Some("deciding")]
        );
    }

    #[test]
    fn where_writing_left_the_cursor_is_not_navigating() {
        // Catches the view entry after each burst of typing counted as a
        // move of the user's, as all 14 moves of the version-1 fixture were.
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            (EntryKind::Edit, json!({"op": "text", "item": 2})),
            (EntryKind::View, json!({"op": "written"})),
            (EntryKind::View, json!({"op": "move"})),
        ]);
        let r = measure(&es);
        assert_eq!(r.left_by_writing, 1);
        assert_eq!((r.actions["writing"], r.actions["navigating"]), (1, 1));
        assert_eq!(r.unclassified, 1, "the first entry alone");
    }

    #[test]
    fn going_to_an_address_back_or_forward_is_navigating() {
        // Catches the jumps of go, back and forward left unclassified, as
        // eight of the version-1 fixture's nine unclassified entries were,
        // and a verdict on a finding counted as no action.
        let view = |op: &str| (EntryKind::View, json!({"op": op}));
        let ops = ["go", "back", "forward", "verdict"];
        let mut bodies = vec![(EntryKind::Edit, json!({"op": "init"}))];
        bodies.extend(ops.map(view));
        let kinds: Vec<_> = chain(&bodies)[1..].iter().map(kind).collect();
        let navigating = Some("navigating");
        assert_eq!(
            kinds,
            [navigating, navigating, navigating, Some("checking")]
        );
    }

    #[test]
    fn a_find_is_searching_as_a_leap_is() {
        // Catches the find command's view entry counted as no action, so
        // searching by it was missing from the clerical share.
        let view = |op: &str| (EntryKind::View, json!({"op": op}));
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            view("find"),
            view("leap"),
        ]);
        assert_eq!(
            (kind(&es[1]), kind(&es[2])),
            (Some("searching"), Some("searching"))
        );
    }

    #[test]
    fn a_fact_is_checking_only_if_it_is_a_ruling() {
        // Catches a fact that holds the word ruling, topic(x, ruling),
        // taken for a check (the code review, B2).
        let facts = |f: serde_json::Value| {
            (
                EntryKind::Edit,
                json!({"op": "facts", "item": 2, "facts": [f]}),
            )
        };
        let ruling = json!({"f": "ruling", "args": [2, "doi", "found", "h"]});
        let topic = json!({"f": "topic", "args": [{"a": "x"}, {"a": "ruling"}]});
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            facts(ruling),
            facts(topic),
        ]);
        assert_eq!(kind(&es[1]), Some("checking"));
        assert_eq!(kind(&es[2]), Some("writing"));
    }

    #[test]
    fn a_disagreement_shown_twice_is_seen_once() {
        // Catches disagreements not counted, or counted at each showing.
        let shown = || {
            let b = json!({"op": "observed", "violations": [], "disagreements": ["d1"], "world": "actual"});
            (EntryKind::View, b)
        };
        let es = chain(&[(EntryKind::Edit, json!({"op": "init"})), shown(), shown()]);
        assert_eq!(measure(&es).disagreements_seen, 1);
    }

    #[test]
    fn an_adoption_later_retracted_is_counted() {
        // Catches a retraction of an adopted suggestion missed.
        let es = chain(&[
            (EntryKind::Edit, json!({"op": "init"})),
            (EntryKind::Edit, json!({"op": "facts", "suggestion": "k1"})),
            (EntryKind::Retract, json!({"target": 2})),
        ]);
        assert_eq!(measure(&es).adopted_then_retracted, 1);
    }
}
