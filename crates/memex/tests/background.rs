//! Reasoning off the keypress path (docs/design.md § Many worlds, the
//! author's decision of 1 December 2026): a key asks the background, and
//! what it finds is taken in later.

mod support;

use memex::background::Background;
use support::Room;

/// A rent of 1200, a rule that a box holds one value, and the background
/// that reasons over it, with nothing asked yet.
fn rent(name: &str) -> (Room, Background) {
    let mut r = Room::new(name);
    r.items(&["rent"]);
    r.command("fact box(rent, 1200)");
    r.command("constraint one value: false :- box(C, A), box(C, B), A \\= B.");
    r.app.evaluate().unwrap();
    (r, Background::start(|| {}))
}

/// The violations the world shown has, as last taken in.
fn violations(r: &Room) -> Vec<String> {
    let eval = r.app.reason.eval[0].as_ref();
    eval.map(|e| e.observed().0).unwrap_or_default()
}

#[test]
fn a_key_asks_the_background_and_what_it_finds_is_taken_in_after() {
    // Catches a key that waits for reasoning, or findings that never come
    // in from the background, or come in otherwise than reasoning here
    // finds them.
    let (mut r, mut bg) = rent("background-taken-in");
    r.command("fact box(rent, 1300)");
    r.app.reason_in_background(&mut bg);
    assert!(r.app.reason.waiting, "asked, not waited for");
    assert!(r.shows("reasoning…"), "{:#?}", r.lines());
    assert!(r.app.wait_for_background(&mut bg));
    assert!(!r.app.reason.waiting);
    let found = violations(&r);
    assert_eq!(found.len(), 1, "{found:?}");
    r.app.evaluate().unwrap();
    assert_eq!(violations(&r), found, "as reasoning here finds");
}

#[test]
fn an_ask_the_journal_has_moved_past_is_passed_over() {
    // Catches findings of a place the journal has left taken in as if
    // they were of where it is: the second fact makes the violation.
    let (mut r, mut bg) = rent("background-moved-past");
    r.command("fact box(food, 1)");
    r.app.reason_in_background(&mut bg);
    r.command("fact box(rent, 1300)");
    r.app.reason_in_background(&mut bg);
    assert!(r.app.wait_for_background(&mut bg));
    assert_eq!(violations(&r).len(), 1, "{:?}", violations(&r));
    r.app.reason_in_background(&mut bg);
    assert!(!r.app.reason.waiting, "nothing left to ask");
}

#[test]
fn an_answer_older_than_what_reasoning_here_found_is_dropped() {
    // Catches an answer from the background shown over findings that
    // reasoning here made since, of a later place.
    let (mut r, mut bg) = rent("background-older");
    r.command("fact box(rent, 1300)");
    r.app.reason_in_background(&mut bg);
    r.command("fact box(food, 1)");
    r.app.evaluate().unwrap();
    let here = r.app.reason.eval[0].clone();
    assert!(r.app.wait_for_background(&mut bg));
    assert_eq!(r.app.reason.eval[0], here);
}
