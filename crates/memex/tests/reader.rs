//! One reader for every line (docs/concepts-next.md § How far, move 4;
//! crate::actions::reader): a Command line whose first word names no
//! command is read by its form. These tests need APE: run them in the Nix
//! shell, which sets APE_HOME.

mod support;

use memex::app::{Key, Mode, Quasi};
use support::Room;

/// An item, and a belief that Buran flew in 1988.
fn buran(name: &str) -> Room {
    let mut r = Room::new(name);
    r.items(&["flight"]);
    r.command("fact date(buran_flight, 1988)");
    r
}

/// Command latched, a line typed, and Enter.
fn entered(r: &mut Room, line: &str) {
    r.tap(&[Key::Quasi(Quasi::Command)]);
    r.typ(line);
    r.tap(&[Key::Enter]);
}

/// The Command line typed, if Command is open and latched.
fn kept(r: &Room) -> Option<String> {
    match &r.app.session.mode {
        Mode::Quasi(a) if a.latched() => Some(a.input.clone()),
        _ => None,
    }
}

#[test]
fn a_statement_typed_with_no_command_offers_its_readings() {
    // Catches a statement refused as no command, so it needed `suppose`
    // before it.
    let mut r = buran("reader-statement");
    entered(&mut r, "the flight was in 1989");
    let offered = matches!(&r.app.session.mode, Mode::ConfirmSuppose { .. });
    assert!(
        offered,
        "{:?} {}",
        r.app.session.mode, r.app.session.message
    );
    r.tap(&[Key::Enter]);
    assert!(r.app.reason.world().contains("the flight was in 1989"));
}

#[test]
fn a_question_typed_with_no_command_is_answered_once() {
    let mut r = Room::new("reader-question");
    r.items(&["The rent is 1200."]);
    r.app.idle();
    let entries = r.entry_count();
    entered(&mut r, "What is the rent?");
    assert_eq!(r.app.session.message, "1 answer: Answer = 1200");
    assert_eq!(r.entry_count(), entries, "nothing written");
}

#[test]
fn a_line_with_no_reading_is_refused_and_kept_and_makes_no_world() {
    // Catches a mistyped command supposed as the name of a world, as
    // `suppose` before it would make one.
    let mut r = buran("reader-refused");
    let entries = r.entry_count();
    entered(&mut r, "xyzzy plugh");
    let said = &r.app.session.message;
    assert!(
        said.starts_with("no command “xyzzy”, and it has no reading"),
        "{said}"
    );
    assert_eq!(
        kept(&r).as_deref(),
        Some("xyzzy plugh"),
        "kept to be mended"
    );
    assert_eq!(r.entry_count(), entries, "nothing written");
    assert_eq!(r.app.reason.world(), "actual");
}

#[test]
fn a_statement_believed_already_is_refused_and_says_so() {
    let mut r = buran("reader-believed");
    entered(&mut r, "the flight was in 1988");
    let said = &r.app.session.message;
    assert!(said.contains("it is believed already"), "{said}");
}

#[test]
fn a_sentence_that_starts_a_is_no_adopt() {
    // Catches "A" taken for adopt, which it alone starts, so a sentence
    // adopted the target's claims.
    let mut r = buran("reader-article");
    r.hold(Quasi::Command, "A flight was in 1989");
    let reads = matches!(&r.app.session.mode, Mode::Quasi(a) if a.reads());
    assert!(reads, "{:?}", r.app.session.mode);
    assert!(
        r.shows("no command, so read as a statement"),
        "{:#?}",
        r.lines()
    );
}

#[test]
fn a_command_named_first_is_run_whatever_follows() {
    // Catches a command line read as a sentence: a command's name, or a
    // start of two letters, always wins.
    let mut r = buran("reader-command");
    entered(&mut r, "go 1");
    assert_eq!(kept(&r), None);
    entered(&mut r, "fi flight");
    assert!(r.shows("MATCHES OF “flight”"), "{:#?}", r.lines());
}

#[test]
fn tab_mends_a_line_read_by_its_form_in_place() {
    // Catches the repair put after the line's first word, as after a
    // verb, so the mended line began with a word of the old one.
    let mut r = buran("reader-mend");
    r.hold(Quasi::Command, "The flight was in 1989");
    r.tap(&[Key::Tab]);
    let line = match &r.app.session.mode {
        Mode::Quasi(a) => a.input.clone(),
        other => format!("{other:?}"),
    };
    assert_eq!(line, "The flight is in 1989");
}

/// An item whose text, a sentence, is not ACE but has a repair, written
/// and read, the cursor on it.
fn unread(name: &str, text: &str) -> Room {
    let mut r = Room::new(name);
    r.items(&[text]);
    r.app.idle();
    r
}

#[test]
fn each_item_not_read_keeps_why_and_the_notebook_offers_each_mend() {
    // Catches one reason kept for the session, the last item's: the UX
    // review found the first of two sentences silent once the second was
    // typed (finding 7).
    let mut r = Room::new("reader-each-unread");
    r.items(&["The flight happen in 1989.", "Nemo swim."]);
    r.app.idle();
    r.command("go 1");
    let first = "not read: did you mean “The flight happens in 1989.”? adopt fix mends it";
    assert!(r.shows(first), "{:#?}", r.lines());
    assert!(
        r.shows("NOT READ · 1"),
        "in the inspector: {:#?}",
        r.lines_at(160, 40)
    );
    let mends = r.app.open_offers();
    let mended: Vec<&str> = mends
        .iter()
        .filter(|o| o.kind == "mend")
        .map(|o| o.what.as_str())
        .collect();
    assert_eq!(mended.len(), 2, "{mended:?}");
}

#[test]
fn an_item_not_read_offers_its_repair_and_adopt_fix_takes_it() {
    // Catches "Do you mean …?" kept to the Command line, so an item that
    // does not read said why but not how to mend it.
    let mut r = unread("reader-item-mend", "The flight happen in 1989.");
    let line = "not read: did you mean “The flight happens in 1989.”? adopt fix mends it";
    assert!(r.shows(line), "{:#?}", r.lines());
    r.command("adopt fix");
    assert_eq!(
        r.app.session.message,
        "mended: “The flight happens in 1989.”"
    );
    assert_eq!(r.text(r.app.cursor()), "The flight happens in 1989.");
}

#[test]
fn a_mended_text_is_read() {
    // Catches adopt fix writing the mend and leaving it unread until the
    // next edit, so that its statements never come (found 2 December
    // 2026, while Claude's rewrites were built on adopt fix).
    let mut r = unread("reader-mend-read", "Nemo swim.");
    r.command("adopt fix");
    r.app.idle();
    let facts = memex::store::facts(r.app.journal().entries(), r.app.notebook.tip).unwrap();
    let shown: Vec<String> = facts.iter().map(|(_, f)| memex::reason::show(f)).collect();
    assert!(shown.contains(&"swim(nemo)".to_string()), "{shown:?}");
}

#[test]
fn the_right_click_offers_the_repair_too() {
    let mut r = unread("reader-item-menu", "The flight happen in 1989.");
    let at = r.find("The flight happen");
    let hits = r.hits();
    r.app.right_click(&hits, at, "flight", false);
    let offers = match &r.app.session.mode {
        Mode::Menu(m) => m.offers.iter().map(|o| o.label.clone()).collect(),
        _ => vec![],
    };
    assert!(
        offers.contains(&"mend it to “The flight happens in 1989.”".to_string()),
        "{offers:#?}"
    );
}

#[test]
fn a_heading_is_offered_no_repair_and_adopt_fix_says_there_is_none() {
    // Catches a heading, not meant to be read, offered a mended sentence.
    let mut r = unread("reader-item-heading", "The flight was in 1989");
    assert!(!r.shows("did you mean"), "{:#?}", r.lines());
    r.refused("adopt fix");
    assert!(
        r.app.session.message.starts_with("nothing to fix"),
        "{}",
        r.app.session.message
    );
}

/// The foot of the screen, as drawn at 160 by 40: its last four rows,
/// each without the spaces after its end.
fn foot(r: &Room) -> String {
    let rows = r.lines_at(160, 40);
    let rows: Vec<&str> = rows[36..].iter().map(|l| l.trim_end()).collect();
    rows.join(" ")
}

#[test]
fn a_line_refused_says_why_and_how_to_leave_it() {
    // Catches a refusal set but not drawn: a mistyped command stayed open,
    // latched, its foot saying only what the line would do, with no way
    // out named (the UX review, finding 3).
    let mut r = Room::new("refused-drawn");
    r.items(&["Paper #draft"]);
    r.refused("fnd draft");
    assert_eq!(kept(&r).as_deref(), Some("fnd draft"));
    let refused = foot(&r);
    assert!(refused.contains("no command “fnd”"), "{refused}");
    assert!(refused.contains("Esc cancels"), "{refused}");
    r.typ("s");
    let typed = foot(&r);
    assert!(!typed.contains("no command “fnd”"), "{typed}");
    assert!(typed.contains("Esc cancels"), "{typed}");
}

#[test]
fn a_command_that_prompts_says_why() {
    // Catches the reason a command prompts set but not drawn: move alone,
    // with no jump to follow, opened its prompt without saying so.
    let mut r = Room::new("prompt-says-why");
    r.items(&["Paper", "Notes"]);
    r.command("move");
    let prompted = foot(&r);
    assert!(
        prompted.contains("no jump came from another item"),
        "{prompted}"
    );
}

#[test]
fn a_quasimode_entered_shows_its_guide_not_the_last_message() {
    // Catches a message left from before a quasimode drawn in place of its
    // guide.
    let mut r = Room::new("guide-not-message");
    r.items(&["Paper"]);
    r.app.session.message = "an earlier message".into();
    r.hold(Quasi::Command, "");
    let held = foot(&r);
    assert!(!held.contains("an earlier message"), "{held}");
    assert!(
        held.contains("release now to type without holding"),
        "{held}"
    );
}

#[test]
fn a_mistyped_command_is_offered_and_tab_puts_it_right() {
    // Catches a mistyped command refused with no way to put it right, a
    // Tab that does not take the command offered, or one that takes it
    // after the line has changed.
    let mut r = Room::new("mistyped-mended");
    r.items(&["Paper #draft"]);
    r.refused("fnd draft");
    let refused = foot(&r);
    assert!(
        refused.contains("did you mean “find”? Tab mends"),
        "{refused}"
    );
    r.tap(&[Key::Tab]);
    assert_eq!(kept(&r).as_deref(), Some("find draft"));
    r.tap(&[Key::Escape]);
    r.refused("fnd draft");
    r.typ("s");
    r.tap(&[Key::Tab]);
    assert_eq!(
        kept(&r).as_deref(),
        Some("fnd drafts"),
        "offered for the line refused"
    );
}
