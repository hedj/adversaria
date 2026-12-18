//! Reading what the user writes (docs/design.md § Reading controlled
//! English): an item whose text is ACE is read as its statements, as
//! written; prose is left as prose, with a hint at the cursor. These need
//! APE: the Nix shell sets APE_HOME.

mod support;

use format::terms::Term;
use memex::ace::Ace;
use memex::app::{App, Key};
use ratatui::style::Color;
use support::Room;

/// The facts the world states, with the entries that state them.
fn stated(app: &App) -> Vec<(u64, Term)> {
    let entries = app.journal().entries();
    memex::store::facts(entries, app.notebook.tip).unwrap()
}

/// The facts the world states, as Prolog writes them.
fn facts(app: &App) -> Vec<String> {
    let facts = stated(app);
    facts.iter().map(|(_, f)| memex::reason::show(f)).collect()
}

/// The facts the world states that came from an item.
fn facts_of(app: &App, item: u64) -> Vec<String> {
    let theirs = stated(app)
        .into_iter()
        .filter(|(s, _)| states(app, item, *s));
    theirs.map(|(_, f)| memex::reason::show(&f)).collect()
}

/// Whether an item states the fact of an entry.
fn states(app: &App, item: u64, seq: u64) -> bool {
    app.notebook.outline.states(item, seq)
}

#[test]
fn a_lexicon_of_twenty_thousand_names_is_sent_in_parts_then_by_what_changed() {
    // Catches the lexicon sent as one message, which holds at most 65,535
    // words (13,000 names did not fit), or a name kept once removed.
    let mut ace = Ace::start().unwrap();
    let many: Vec<Term> = (0..20_000)
        .map(|i| proper_name(&format!("event_{i}")))
        .collect();
    let text = "The date of event_19999 is 1988.";
    assert!(is_ace(&mut ace, &many, text));
    assert!(!is_ace(&mut ace, &many[..19_999], text));
}

#[test]
fn a_lexicon_changed_while_it_is_sent_in_parts_ends_as_the_one_asked_last() {
    // Catches what is left to send kept for entries no longer asked for:
    // a name of the first list sent and not taken out, or one of the
    // second never put in.
    let mut ace = Ace::start().unwrap();
    let first: Vec<Term> = (0..2_000)
        .map(|i| proper_name(&format!("event_{i}")))
        .collect();
    assert!(ace.lexicon_part(&first).unwrap().is_some(), "compared");
    assert!(ace.lexicon_part(&first).unwrap().is_some(), "a first part");
    let mut second = first[1_000..].to_vec();
    second.push(proper_name("buran_flight"));
    assert!(is_ace(
        &mut ace,
        &second,
        "The date of buran_flight is 1988."
    ));
    assert!(is_ace(&mut ace, &second, "The date of event_1999 is 1988."));
    assert!(!is_ace(&mut ace, &second, "The date of event_0 is 1988."));
}

#[test]
fn after_ape_refuses_an_entry_the_lexicon_is_sent_whole_again() {
    // Catches the lexicon taken as still held after APE refused a change,
    // which empties it: the same lexicon set again was not sent.
    let mut ace = Ace::start().unwrap();
    let flight = [proper_name("buran_flight")];
    let malformed = Term::Compound("pn_sg".into(), vec![Term::Atom("energia".into())]);
    let text = "The date of buran_flight is 1988.";
    assert!(is_ace(&mut ace, &flight, text));
    assert!(ace.set_lexicon(&[flight[0].clone(), malformed]).is_err());
    assert!(is_ace(&mut ace, &flight, text));
}

/// An entity as a proper name for itself, as the notebook's lexicon
/// gives it.
fn proper_name(name: &str) -> Term {
    let n = Term::Atom(name.into());
    Term::Compound(
        "pn_sg".into(),
        vec![n.clone(), n, Term::Atom("neutr".into())],
    )
}

/// Whether a text is ACE with this user lexicon.
fn is_ace(ace: &mut Ace, lexicon: &[Term], text: &str) -> bool {
    ace.parse_with(lexicon, text).unwrap().ace.is_some()
}

#[test]
fn an_item_written_in_ace_is_read_as_its_facts() {
    // Catches a sentence of ACE left unread, its fact not tied to its
    // item, or its text not marked as read, in the outline or on screen.
    let mut r = Room::new("read-fact");
    r.items(&["The date of Buran-flight is 1988."]);
    r.app.idle();
    let item = r.app.cursor();
    assert_eq!(facts_of(&r.app, item), ["date(buran_flight, 1988)"]);
    assert!(r.app.notebook.outline.has_meaning(item));
    let shown = r.style_of("The date of Buran-flight is 1988.");
    assert_eq!(shown.fg, Some(Color::Cyan), "read text has its colour");
}

#[test]
fn a_sentence_waits_to_be_read_until_the_user_pauses() {
    // Catches a keystroke that reads, which waits for APE (a second to
    // start) and so breaks the plan's 0.1 s from keystroke to screen.
    let mut r = Room::new("read-wait");
    r.items(&["The income is 2000."]);
    let item = r.app.cursor();
    assert!(facts_of(&r.app, item).is_empty(), "read before a pause");
    assert!(r.app.idle_work());
    r.app.idle();
    assert_eq!(facts_of(&r.app, item), ["box(income, 2000)"]);
    assert!(!r.app.idle_work());
}

#[test]
fn a_pause_is_taken_a_step_at_a_time() {
    // Catches a pause that writes the text and reads it in one step: a key
    // pressed during the pause waited for all of it, as the window could
    // not stop between.
    let mut r = Room::new("read-steps");
    r.typ("The income is 2000.");
    let item = r.app.cursor();
    assert!(r.app.pause_step(), "writing the text leaves its reading");
    assert!(facts_of(&r.app, item).is_empty(), "read in the first step");
    while r.app.pause_step() {}
    assert_eq!(facts_of(&r.app, item), ["box(income, 2000)"]);
}

#[test]
fn a_thing_with_no_name_is_not_read_and_says_why() {
    // Catches the hint for a sentence about one unnamed thing ("a fish"),
    // which ACE reads as "there is a fish", not saying so.
    let mut r = Room::new("read-unnamed");
    r.items(&["A fish is an animal."]);
    r.app.idle();
    let item = r.app.cursor();
    let hint = r
        .app
        .session
        .prose_hint(item)
        .unwrap_or_default()
        .to_string();
    let expected = "not read: ACE takes this as \"There is a fish X1. The fish X1 is an animal.\", which is about something with no name; write \"every\" to mean all of them, or give it a name";
    assert_eq!(hint, expected);
}

#[test]
fn a_text_with_a_part_the_notebook_cannot_state_says_so() {
    // Catches the hint for a sentence the notebook has no statement for
    // ("some fin of each fish") told as one about an unnamed thing.
    let mut r = Room::new("read-unstated");
    r.items(&["Every fish has a fin."]);
    r.app.idle();
    let item = r.app.cursor();
    let hint = r
        .app
        .session
        .prose_hint(item)
        .unwrap_or_default()
        .to_string();
    let expected = "not read: ACE takes this as \"Every fish has a fin.\", but the notebook has no statement for all of it";
    assert_eq!(hint, expected);
}

#[test]
fn a_negation_in_the_past_with_no_date_says_it_names_none() {
    // Catches "The lead of Well-3 was not 18." told as a text the notebook
    // has no statement for, which does not say what to add. It is about
    // one reading, and is not read without that reading's date (the
    // author's decision, 5 December 2026).
    let mut r = Room::new("read-undated");
    r.items(&["The lead of Well-3 was not 18."]);
    r.app.idle();
    let item = r.app.cursor();
    let hint = r
        .app
        .session
        .prose_hint(item)
        .unwrap_or_default()
        .to_string();
    let expected = "not read: it is in the past and names no date; say when, as in \"in 2024\" or \"on 2024-03-15\"";
    assert_eq!(hint, expected);
}

#[test]
fn a_kind_and_a_rule_on_it_are_read_and_kept() {
    // Catches "Nemo is a fish" read as a box, or a rule over a kind that
    // the memex's own checks refuse.
    let mut r = Room::new("read-kind");
    r.items(&["Nemo is a fish.", "Every fish is an animal."]);
    r.app.idle();
    assert!(
        facts(&r.app).contains(&"fish(nemo)".to_string()),
        "{:?}",
        facts(&r.app)
    );
    let said = &r.app.session.message;
    assert_eq!(said, "rule animal/1 kept");
}

#[test]
fn a_changed_sentence_is_read_again_in_place_of_the_old() {
    // Catches the old reading kept beside the new, so the item states two
    // dates, or the new text not read.
    let mut r = Room::new("read-again");
    r.items(&["The date of Buran-flight is 1988."]);
    r.app.idle();
    let item = r.app.cursor();
    r.tap(&[Key::Backspace; 5]);
    r.typ("1989.");
    r.app.idle();
    assert_eq!(facts_of(&r.app, item), ["date(buran_flight, 1989)"]);
}

#[test]
fn prose_is_not_read_and_says_why_at_the_cursor() {
    // Catches prose read as statements, a reading left when ACE is made
    // prose, or no hint of why the text was not read.
    let mut r = Room::new("read-prose");
    r.items(&["The date of Buran-flight is 1988."]);
    r.app.idle();
    let item = r.app.cursor();
    r.tap(&[Key::End]);
    r.typ(" It flew once, unmanned.");
    r.app.idle();
    assert!(
        facts_of(&r.app, item).is_empty(),
        "{:?}",
        facts_of(&r.app, item)
    );
    assert!(!r.app.notebook.outline.has_meaning(item));
    let shown = r.style_of("The date of Buran-flight is 1988.");
    assert_ne!(
        shown.fg,
        Some(Color::Cyan),
        "prose is not in read text's colour"
    );
    let hint = r
        .app
        .session
        .prose_hint(item)
        .unwrap_or_default()
        .to_string();
    assert!(hint.starts_with("prose: not ACE"), "{hint}");
    assert!(r.shows("prose: not ACE"));
}

#[test]
fn a_sentence_deleted_takes_its_reading_with_it() {
    // Catches an emptied item left stating what its text said.
    let mut r = Room::new("read-empty");
    r.items(&["The income is 2000."]);
    r.app.idle();
    let item = r.app.cursor();
    r.tap(&[Key::Backspace; 19]);
    r.app.idle();
    assert_eq!(r.text(item), "");
    assert!(
        facts_of(&r.app, item).is_empty(),
        "{:?}",
        facts_of(&r.app, item)
    );
}

#[test]
fn boxes_and_a_rule_between_them_are_read() {
    // Catches a box read as anything but cell/2, a rule not kept (a rule
    // for the box it reads is refused as recursive), or a later sentence
    // on the rule's value reading the box, so its constraint never fires.
    let mut r = Room::new("read-rule");
    r.items(&[
        "The income is 2000.",
        "The rent is 1200.",
        "If the income is X and the rent is Y then the rest is X - Y.",
        "It is false that the rest is smaller than 0.",
    ]);
    r.app.idle();
    let all = facts(&r.app);
    assert!(all.contains(&"box(income, 2000)".to_string()), "{all:?}");
    assert!(all.contains(&"box(rent, 1200)".to_string()), "{all:?}");
    let rules = stated(&r.app);
    let ruled = rules
        .iter()
        .any(|(_, f)| matches!(f, Term::Compound(n, _) if n == "rule_def"));
    assert!(ruled, "the rule is kept: {}", r.app.session.message);
    let outline = &r.app.notebook.outline;
    let on_rest: Vec<&str> = outline
        .constraints
        .values()
        .map(|c| c.rule.as_str())
        .collect();
    assert_eq!(on_rest.len(), 1, "{on_rest:?} {}", r.app.session.message);
    assert!(on_rest[0].contains("rest("), "{on_rest:?}");
}

#[test]
fn a_constraint_read_is_kept_by_its_text() {
    // Catches a constraint read but not kept, or kept under another name.
    let mut r = Room::new("read-constraint");
    r.items(&["It is false that the rent is greater than the income."]);
    r.app.idle();
    let names: Vec<&String> = r.outline().constraints.values().map(|c| &c.name).collect();
    assert_eq!(
        names,
        ["It is false that the rent is greater than the income"]
    );
    let said = &r.app.session.message;
    assert!(
        said.ends_with("kept: it fires on a planted violation"),
        "{said}"
    );
}

#[test]
fn each_constraint_of_a_text_is_kept_under_a_name_of_its_own() {
    // Catches two constraints of one text given one name, so the second
    // takes the first's place.
    let mut r = Room::new("read-constraints");
    r.items(&["It is false that the rent is greater than the income. It is false that the food is greater than the income."]);
    r.app.idle();
    let mut names: Vec<&String> = r.outline().constraints.values().map(|c| &c.name).collect();
    names.sort();
    let text = "It is false that the rent is greater than the income. It is false that the food is greater than the income";
    assert_eq!(names, [&format!("{text} (1)"), &format!("{text} (2)")]);
}

#[test]
fn what_a_source_says_is_read_as_its_claim() {
    // Catches what a source says taken for the user's own belief.
    let mut r = Room::new("read-claim");
    r.items(&["Talk-notes says that the date of Buran-flight is 1989."]);
    r.app.idle();
    let claims = r.app.notebook.claims_of(r.app.cursor());
    assert_eq!(claims.len(), 1, "{claims:?}");
    assert_eq!(claims[0].source, "Talk-notes");
}

#[test]
fn undo_takes_back_a_sentence_and_its_reading_together() {
    // Catches undo taking back the record of a reading and leaving its
    // facts, so the item states what its text no longer says.
    let mut r = Room::new("read-undo");
    r.items(&["The income is 2000."]);
    r.app.idle();
    r.command("undo");
    r.app.idle();
    assert!(
        facts(&r.app).iter().all(|f| !f.contains("income")),
        "{:?}",
        facts(&r.app)
    );
}

#[test]
fn a_reading_is_kept_in_the_journal() {
    // Catches a reading known only to the session: reopened, the item's
    // text is still marked as read, with its fact.
    let mut r = Room::new("read-reopen");
    r.items(&["The date of Buran-flight is 1988."]);
    r.app.idle();
    let item = r.app.cursor();
    let app = support::replayed(&r.dir);
    assert!(app.notebook.outline.has_meaning(item));
    assert_eq!(facts_of(&app, item), ["date(buran_flight, 1988)"]);
}

/// A room with fish, a rule that every fish is an animal, and a question,
/// read and evaluated.
fn asking(name: &str, question: &str) -> Room {
    let mut r = Room::new(name);
    r.items(&[
        "Nemo is a fish.",
        "Dory is a fish.",
        "Every fish is an animal.",
        question,
    ]);
    r.app.idle();
    r.app.evaluate().unwrap();
    r
}

#[test]
fn a_question_is_answered_under_it_and_the_answer_follows_the_facts() {
    // Catches a question read as a statement, its answer drawn in place of
    // its text, or an answer that does not change with the facts.
    let mut r = asking("ask-which", "What is an animal?");
    assert!(r.shows("What is an animal?"), "{:#?}", r.lines());
    assert!(r.shows("→ dory, nemo"), "{:#?}", r.lines());
    r.tap(&[Key::Enter]);
    r.typ("Bubbles is a fish.");
    r.app.idle();
    r.app.evaluate().unwrap();
    assert!(r.shows("→ bubbles, dory, nemo"), "{:#?}", r.lines());
}

#[test]
fn a_question_of_whether_is_answered_yes_or_no() {
    let r = asking("ask-whether", "Is Nemo an animal?");
    assert!(r.shows("→ yes"), "{:#?}", r.lines());
    let r = asking("ask-whether-not", "Is Bubbles an animal?");
    assert!(r.shows("→ no"), "{:#?}", r.lines());
}

#[test]
fn a_question_of_a_box_is_answered_with_its_value() {
    // Catches "What is the income?" asked of a kind, income(X), not of the
    // box the world holds: the answer would be none.
    let mut r = Room::new("ask-box");
    r.items(&["The income is 2000.", "What is the income?"]);
    r.app.idle();
    r.app.evaluate().unwrap();
    assert!(r.shows("→ 2000"), "{:#?}", r.lines());
}

#[test]
fn a_question_made_prose_loses_its_answer() {
    // Catches the answer of a question left after its text changed.
    let mut r = asking("ask-unsaid", "What is an animal?");
    r.tap(&[Key::End, Key::Backspace]);
    r.typ(", I wonder");
    r.app.idle();
    r.app.evaluate().unwrap();
    assert!(!r.shows("→ dory, nemo"), "{:#?}", r.lines());
}

#[test]
fn a_questions_answer_is_kept_in_the_journal() {
    // Catches a question known only to the session: reopened, it is
    // answered again.
    let r = asking("ask-reopen", "Who is an animal?");
    let mut app = support::replayed(&r.dir);
    app.evaluate().unwrap();
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 20)).unwrap();
    t.draw(|f| memex::ui::draw(f, &app)).unwrap();
    let screen = format!("{:?}", t.backend().buffer());
    assert!(screen.contains("→ dory, nemo"), "{screen}");
}

#[test]
fn in_a_supposition_each_world_answers_the_question() {
    // Catches a world showing a question's answer without its question,
    // or in place of it.
    let mut r = asking("ask-worlds", "What is an animal?");
    r.command("suppose that w");
    r.app.evaluate().unwrap();
    let rows = r.lines_at(120, 24);
    let row = rows.iter().find(|l| l.starts_with("4. What is an animal?"));
    let row = row.unwrap_or_else(|| panic!("{rows:#?}"));
    let sides: Vec<&str> = row.split('│').map(str::trim).collect();
    assert_eq!(
        sides, ["4. What is an animal? → dory, nemo"; 2],
        "{rows:#?}"
    );
}

#[test]
fn an_answer_is_shown_by_its_label() {
    // Catches an answer shown by its Prolog name though its thing has a
    // label, or a goal the memex refuses to run (label/2, atom_string/2).
    let mut r = Room::new("ask-label");
    r.items(&[
        "Nemo is a fish.",
        "Dory is a fish.",
        "The label of Nemo is \"Nemo the clownfish\".",
        "Every fish is an animal.",
        "What is an animal?",
    ]);
    r.app.idle();
    r.app.evaluate().unwrap();
    assert!(r.shows("→ Nemo the clownfish, dory"), "{:#?}", r.lines());
}

#[test]
fn which_things_are_animals_is_answered() {
    // Catches the question left prose (ACE has no plural after "are"; the
    // reader asks it in the singular) or "things" asked as a kind.
    let r = asking("ask-plural", "Which things are animals?");
    assert!(r.shows("→ dory, nemo"), "{:#?}", r.lines());
}

// Statements written in Prolog, between backticks (docs/concepts.md): what
// the statement commands typed, written in the item instead.

#[test]
fn a_fact_in_backticks_beside_prose_is_stated_by_its_item() {
    // Catches backticked Prolog left as text, or the prose around it
    // taken for the reason the item is not read.
    let mut r = Room::new("formal-fact");
    r.items(&["Buran flew once, in `date(buran_flight, 1988).` by our source"]);
    r.app.idle();
    let item = r.app.cursor();
    assert_eq!(facts_of(&r.app, item), ["date(buran_flight, 1988)"]);
    assert!(
        !r.app.session.message.contains("not read"),
        "{}",
        r.app.session.message
    );
}

#[test]
fn a_rule_a_constraint_and_a_claim_in_backticks_are_kept_as_their_kinds() {
    // Catches a clause stated as the wrong kind: a rule or a denial as a
    // fact, or a source's claim as the user's belief.
    let mut r = Room::new("formal-kinds");
    r.items(&[
        "`animal(X) :- fish(X).`",
        "One date per event: `false :- date(E, A), date(E, B), A \\= B.`",
        "`claims(\"Talk-notes\", date(buran_flight, 1989)).`",
    ]);
    r.app.idle();
    let rule = |f: &Term| matches!(f, Term::Compound(n, _) if n == "rule_def");
    assert!(stated(&r.app).iter().any(|(_, f)| rule(f)), "a rule");
    let names: Vec<&String> = r.outline().constraints.values().map(|c| &c.name).collect();
    assert_eq!(names, ["One date per event"], "named by the prose");
    let claims = r.app.notebook.claims_of(r.app.cursor());
    assert_eq!(claims.len(), 1, "{claims:?}");
    assert_eq!(claims[0].source, "Talk-notes");
}

#[test]
fn a_question_in_backticks_is_answered_and_a_template_is_filled() {
    // Catches a written question or template not shown with its answer.
    let mut r = Room::new("formal-asked");
    r.items(&[
        "`fish(nemo).`",
        "`?- fish(Answer).`",
        "The fish is {F}. `fish(F)`",
    ]);
    r.app.idle();
    r.app.evaluate().unwrap();
    assert!(r.shows("→ nemo"), "{:#?}", r.lines());
    assert!(r.shows("The fish is nemo."), "{:#?}", r.lines());
}

#[test]
fn an_item_deleted_before_the_pause_is_not_read() {
    // Catches a reading of an item that is gone: its facts retracted a
    // second time and its empty text recorded as read, as a redo of its
    // deletion did.
    let mut r = Room::new("read-deleted");
    r.items(&["The rent is 1200.", "Other"]);
    r.app.idle();
    r.put_cursor(r.outline().in_order()[0]);
    for line in ["delete", "undo", "redo"] {
        r.command(line);
    }
    let before = r.entry_count();
    r.app.idle();
    assert_eq!(r.entry_count(), before, "nothing to read: the item is gone");
}

/// Whether the screen, wide enough for the top bar, holds a text.
fn on_screen(r: &Room, text: &str) -> bool {
    r.lines_at(200, 30).iter().any(|l| l.contains(text))
}

#[test]
fn readings_at_different_times_are_a_change_not_a_disagreement() {
    // Catches a time phrase not read, its time not kept beside the fact,
    // or the one-value rule comparing a reading of 2023 with one of 2024,
    // which share no time (docs/design.md § Rules over time); and two
    // readings of one year passed.
    let mut apart = Room::new("time-apart");
    apart.items(&[
        "The lead of Well-3 is 18 in 2024.",
        "Council says that the lead of Well-3 is 9 in 2023.",
        "Nothing has more than 1 lead.",
    ]);
    apart.app.idle();
    apart.app.evaluate().unwrap();
    let held = facts(&apart.app);
    assert!(
        held.iter().any(|f| f == "holds_at(lead(well_3, 18), 2024)"),
        "{held:?}"
    );
    assert!(
        !on_screen(&apart, "disagreement"),
        "{:#?}",
        apart.lines_at(200, 30)
    );
    let mut same = Room::new("time-same");
    same.items(&[
        "The lead of Well-3 is 18 in 2024.",
        "Council says that the lead of Well-3 is 9 in 2024.",
        "Nothing has more than 1 lead.",
    ]);
    same.app.idle();
    same.app.evaluate().unwrap();
    assert!(
        on_screen(&same, "1 disagreement between sources"),
        "{:#?}",
        same.lines_at(200, 30)
    );
}

#[test]
fn a_reading_has_the_times_of_its_own_source() {
    // Catches the one-value rule read with a guard that takes a reading's
    // times from every source: the user's reading of 18 has no time, so
    // it holds in 2023 too, whatever year the council gives it.
    let mut r = Room::new("time-own-source");
    r.items(&[
        "The lead of Well-3 is 18.",
        "The lead of Well-3 is 9 in 2023.",
        "Council says that the lead of Well-3 is 18 in 2024.",
        "Nothing has more than 1 lead.",
    ]);
    r.app.idle();
    r.app.evaluate().unwrap();
    assert!(
        on_screen(&r, "1 constraint violation"),
        "{:#?}",
        r.lines_at(200, 30)
    );
}

#[test]
fn a_claim_holds_at_the_time_it_was_said() {
    // Catches "Council says in 2023 that ..." not read, as APE does not
    // parse it; the claim not given the time of its saying, so that it
    // holds at every time and meets the reading of 2024; a past in a
    // claim read as before today, not at its saying; and the saying not
    // kept as the user's fact (docs/design.md § More of time).
    let mut apart = Room::new("said-apart");
    apart.items(&[
        "The lead of Well-3 is 18 in 2024.",
        "Council says in 2023 that the lead of Well-3 is 9.",
        "Lab-2 said in 2022 that the lead of Well-3 was 12.",
        "Nothing has more than 1 lead.",
    ]);
    apart.app.idle();
    apart.app.evaluate().unwrap();
    let held = facts(&apart.app);
    let said = r#"said_at("Council", lead(well_3, 9), 2023)"#;
    assert!(held.iter().any(|f| f == said), "{held:?}");
    assert!(
        !on_screen(&apart, "disagreement"),
        "{:#?}",
        apart.lines_at(200, 30)
    );
    let mut same = Room::new("said-same");
    same.items(&[
        "The lead of Well-3 is 18 in 2024.",
        "Council says in 2024 that the lead of Well-3 is 9.",
        "Nothing has more than 1 lead.",
    ]);
    same.app.idle();
    same.app.evaluate().unwrap();
    assert!(
        on_screen(&same, "1 disagreement between sources"),
        "{:#?}",
        same.lines_at(200, 30)
    );
    // Saying in 2024 that a thing held does not say it held before 2024
    // (the author, 18 December 2026), so the past meets the reading of
    // 2024.
    let mut past = Room::new("said-past");
    past.items(&[
        "The lead of Well-3 is 18 in 2024.",
        "Lab-2 said in 2024 that the lead of Well-3 was 12.",
        "Nothing has more than 1 lead.",
    ]);
    past.app.idle();
    past.app.evaluate().unwrap();
    assert!(
        on_screen(&past, "1 disagreement between sources"),
        "{:#?}",
        past.lines_at(200, 30)
    );
}

#[test]
fn a_reading_holds_within_its_span() {
    // Catches "until" or "from" not read through the memex, or a span
    // compared as a point: 18 until 2025 and 12 from 2025 never hold at
    // once; 18 until 2026 overlaps 12 from 2025 (docs/design.md § More
    // of time).
    let mut apart = Room::new("span-apart");
    apart.items(&[
        "The lead of Well-3 is 18 until 2025.",
        "The lead of Well-3 is 12 from 2025.",
        "Nothing has more than 1 lead.",
    ]);
    apart.app.idle();
    apart.app.evaluate().unwrap();
    let held = facts(&apart.app);
    let span = "holds_at(lead(well_3, 18), span(open, 2025))";
    assert!(held.iter().any(|f| f == span), "{held:?}");
    assert!(
        !on_screen(&apart, "constraint violation"),
        "{:#?}",
        apart.lines_at(200, 30)
    );
    let mut over = Room::new("span-over");
    over.items(&[
        "The lead of Well-3 is 18 until 2026.",
        "The lead of Well-3 is 12 from 2025.",
        "Nothing has more than 1 lead.",
    ]);
    over.app.idle();
    over.app.evaluate().unwrap();
    assert!(
        on_screen(&over, "1 constraint violation"),
        "{:#?}",
        over.lines_at(200, 30)
    );
}

#[test]
fn a_reading_of_a_day_holds_at_each_minute_of_it() {
    // Catches a clock time not read through the memex, or a day compared
    // as a point: the author's rule is that a time named covers all of
    // what it names, so a reading of 18 on a day breaks "was not 18" at a
    // minute of it, and not at a minute of the next day (docs/design.md
    // § Granules of time).
    let mut over = Room::new("minute-over");
    over.items(&[
        "The lead of Well-3 was 18 on 2026-12-15.",
        "The lead of Well-3 was not 18 at 12PM on 2026-12-15.",
    ]);
    over.app.idle();
    over.app.evaluate().unwrap();
    let held = facts(&over.app);
    let day = "holds_at(lead(well_3, 18), date(2026, 12, 15))";
    assert!(held.iter().any(|f| f == day), "{held:?}");
    assert!(
        on_screen(&over, "1 constraint violation"),
        "{:#?}",
        over.lines_at(200, 30)
    );
    let mut apart = Room::new("minute-apart");
    apart.items(&[
        "The lead of Well-3 was 18 on 2026-12-15.",
        "The lead of Well-3 was not 18 at 12AM on 2026-12-16.",
    ]);
    apart.app.idle();
    apart.app.evaluate().unwrap();
    assert!(
        !on_screen(&apart, "constraint violation"),
        "{:#?}",
        apart.lines_at(200, 30)
    );
}

#[test]
fn a_weekday_and_a_clock_time_are_read_on_the_day() {
    // Catches a weekday, a month or a clock time with no day not read
    // through the memex on the day it reads on: on Thursday 5 March 2026,
    // "on Tuesday" is 3 March, "in June" is June 2025, and "at 12PM" is
    // noon of the 5th (docs/design.md § Granules of time). The day fixed
    // is not the day the tests run on, which the reader would otherwise
    // take.
    let mut r = Room::new("weekday");
    r.app.reason.day = Some((2026, 3, 5));
    r.items(&[
        "The lead of Well-3 was 18 on Tuesday.",
        "The lead of Well-3 was 12 in June.",
        "The lead of Well-4 was 9 at 12PM.",
        "The lead of Well-3 was not 18 at 12PM on Tuesday.",
    ]);
    r.app.idle();
    r.app.evaluate().unwrap();
    let held = facts(&r.app);
    for fact in [
        "holds_at(lead(well_3, 18), date(2026, 3, 3))",
        "holds_at(lead(well_3, 12), date(2025, 6))",
        "holds_at(lead(well_4, 9), date(2026, 3, 5, 12, 0))",
    ] {
        assert!(held.iter().any(|f| f == fact), "{fact} not in {held:?}");
    }
    assert!(
        on_screen(&r, "1 constraint violation"),
        "{:#?}",
        r.lines_at(200, 30)
    );
}

#[test]
fn a_time_phrase_in_a_rule_is_the_time_it_holds_at() {
    // Catches a time phrase in a rule's condition or a question not read
    // through the memex, or read as a time the facts must state: the cost
    // holds only in 2024, so a survey of 2025 gives none, and facts of no
    // time give a cost in 2024 alone (docs/design.md § More of time).
    let rule = "If the repair is X and the survey is Y in 2024 then the cost is X + Y.";
    let mut later = Room::new("rule-time-later");
    later.items(&[
        "The repair is 1200.",
        "The survey is 400 in 2025.",
        rule,
        "What is the cost?",
    ]);
    later.app.idle();
    later.app.evaluate().unwrap();
    assert_eq!(answer(&later, "What is the cost?"), "→ none");
    let mut same = Room::new("rule-time-timeless");
    same.items(&[
        "The repair is 1200.",
        "The survey is 400.",
        rule,
        "What is the cost in 2024?",
        "What is the cost in 2025?",
    ]);
    same.app.idle();
    same.app.evaluate().unwrap();
    assert_eq!(answer(&same, "What is the cost in 2024?"), "→ 1600");
    assert_eq!(answer(&same, "What is the cost in 2025?"), "→ none");
}

#[test]
fn now_is_the_day_the_text_was_written_on() {
    // Catches "now" not read through the memex, read on a day other than
    // the one fixed, a fact in the past not held before that day, or a
    // text read again on another day when the notebook is opened
    // (docs/design.md § More of time, Now). The day fixed is not the day
    // the tests run on, which the reader would otherwise take.
    let mut r = Room::new("now");
    r.app.reason.day = Some((2025, 6, 30));
    r.items(&[
        "The lead of Well-3 is 12 now.",
        "The lead of Well-3 was 18.",
        "What is the lead of Well-3 now?",
        "What is the lead of Well-3 in 2024?",
        "What is the lead of Well-3 in 2026?",
    ]);
    r.app.idle();
    r.app.evaluate().unwrap();
    assert_eq!(answer(&r, "Well-3 now?"), "→ 12");
    assert_eq!(answer(&r, "in 2024?"), "→ 18");
    assert_eq!(answer(&r, "in 2026?"), "→ none");
    r.app.flush();
    let again = support::replayed(&r.dir);
    let read = facts(&again);
    for f in [
        "holds_at(lead(well_3, 12), date(2025, 6, 30))",
        "holds_at(lead(well_3, 18), span(open, date(2025, 6, 30)))",
    ] {
        assert!(read.iter().any(|g| g == f), "{f}: {read:#?}");
    }
}

#[test]
fn a_sentence_in_the_past_is_read_at_a_past_time() {
    // Catches the past tense left unread through the memex, or read as
    // the present, with no time, or at a time other than before the day
    // it is read on (docs/design.md § Time, The past tense; § More of
    // time, Now).
    let mut r = Room::new("time-past");
    r.app.reason.day = Some((2025, 6, 30));
    r.items(&["The lead of Well-3 was 18."]);
    r.app.idle();
    let held = facts(&r.app);
    assert!(held.iter().any(|f| f == "lead(well_3, 18)"), "{held:?}");
    let before = "holds_at(lead(well_3, 18), span(open, date(2025, 6, 30)))";
    assert!(held.iter().any(|f| f == before), "{held:?}");
}

#[test]
fn questions_ask_of_time() {
    // Catches a question about time unread, answered from a reading of
    // another time, "when" answered with no time, or "the latest" taken by
    // value, not by time (docs/design.md § Time).
    let mut r = Room::new("time-questions");
    r.items(&[
        "The lead of Well-3 is 18 in 2024.",
        "The lead of Well-3 is 12 in 2025.",
        "What was the lead of Well-3 in 2024?",
        "When is the lead of Well-3 12?",
        "What is the latest lead of Well-3?",
    ]);
    r.app.idle();
    r.app.evaluate().unwrap();
    let lines = r.lines_at(120, 30);
    let outline: Vec<&str> = lines
        .iter()
        .map(|l| l.split('│').next().unwrap_or_default())
        .collect();
    let under = |q: &str| {
        let at = outline.iter().position(|l| l.contains(q)).expect(q);
        outline[at + 1].trim().to_string()
    };
    assert_eq!(under("in 2024?"), "→ 18", "{lines:#?}");
    assert_eq!(under("When is"), "→ 2025", "{lines:#?}");
    assert_eq!(under("latest lead"), "→ 12", "{lines:#?}");
}

#[test]
fn a_rule_holds_at_each_time() {
    // Catches a rule that combines facts whatever their times: a repair of
    // 2024 and a survey of 2025 give no cost; given one year, the cost
    // holds in it, and a question of that year finds it (docs/design.md
    // § Rules over time).
    let costing = |name: &str, survey: &str| {
        let mut r = Room::new(name);
        r.items(&[
            "The repair is 1200 in 2024.",
            survey,
            "If the repair is X and the survey is Y then the cost is X + Y.",
            "What is the cost?",
            "What is the cost in 2024?",
        ]);
        r.app.idle();
        r.app.evaluate().unwrap();
        r
    };
    let apart = costing("rule-times-apart", "The survey is 400 in 2025.");
    assert_eq!(answer(&apart, "What is the cost?"), "→ none");
    assert_eq!(answer(&apart, "cost in 2024?"), "→ none");
    let same = costing("rule-times-same", "The survey is 400 in 2024.");
    assert_eq!(answer(&same, "What is the cost?"), "→ 1600");
    assert_eq!(answer(&same, "cost in 2024?"), "→ 1600");
}

/// The answer drawn on the line under the item that holds a question.
fn answer(r: &Room, question: &str) -> String {
    let lines = r.lines_at(120, 30);
    let outline: Vec<&str> = lines
        .iter()
        .map(|l| l.split('│').next().unwrap_or_default())
        .collect();
    let at = outline.iter().position(|l| l.contains(question));
    let at = at.unwrap_or_else(|| panic!("{question}: {lines:#?}"));
    outline[at + 1].trim().to_string()
}

/// Seal each entry of the journal at a date, as the sealer would
/// (docs/design.md § Seals and keys).
fn seal_all(r: &Room, date: &str) {
    use format::record::{EntryId, SEALS, Seal, Stamp};
    use std::io::Write;
    let mut file = std::fs::File::create(r.dir.join(SEALS)).unwrap();
    for e in r.app.journal().entries() {
        let id = EntryId {
            seq: e.seq,
            hash: e.hash.clone(),
        };
        let stamp = Stamp::new(date, &"a".repeat(64), &"b".repeat(128));
        let line = Seal::new(id, stamp, None).unwrap().to_line().unwrap();
        writeln!(file, "{line}").unwrap();
    }
}

#[test]
fn each_phrase_is_read_on_the_day_its_words_were_sealed() {
    // Catches a seal's date not taken as the day its entry's words were
    // written, the words of an entry not yet sealed not read today, or
    // one day taken for all the words of an item that two entries wrote,
    // in a sentence or in the prose beside Prolog (docs/design.md
    // § Granules of time). The seals are at noon UTC on Thursday 12
    // November 2026, the 11th, 12th or 13th in any zone, so "on Tuesday"
    // is the 10th wherever the tests run; today is fixed as the 19th, a
    // day already past when this was written, and its "on Tuesday" is the
    // 17th.
    let mut r = Room::new("sealed-days");
    r.app.reason.day = Some((2026, 11, 19));
    r.items(&[
        "The lead of Well-3 was 18 on Tuesday.",
        "The lead of Well-4 was 9.",
        "The lead of Well-5 was 7 on Tuesday",
        "The lead of Well-6 was 5.",
        "The lead of Well-7 was 3 on Tuesday. `depth(well_7, 40).`",
    ]);
    seal_all(&r, "2026-11-12T12:00:00Z");
    let items = r.outline().in_order();
    r.put_cursor(items[2]);
    r.tap(&[Key::End]);
    r.typ(".");
    r.app.flush();
    r.put_cursor(items[1]);
    r.tap(&[Key::End, Key::Backspace]);
    r.typ(" on Tuesday.");
    r.app.flush();
    r.app.idle();
    let held = facts(&r.app);
    for fact in [
        "holds_at(lead(well_3, 18), date(2026, 11, 10))",
        "holds_at(lead(well_4, 9), date(2026, 11, 17))",
        "holds_at(lead(well_5, 7), date(2026, 11, 10))",
        "holds_at(lead(well_7, 3), date(2026, 11, 10))",
        "depth(well_7, 40)",
    ] {
        assert!(held.iter().any(|f| f == fact), "{fact} not in {held:?}");
    }
    let before = |d: i64| format!("holds_at(lead(well_6, 5), span(open, date(2026, 11, {d})))");
    assert!(
        held.iter().any(|f| [11, 12, 13].map(before).contains(f)),
        "{held:?}"
    );
}
