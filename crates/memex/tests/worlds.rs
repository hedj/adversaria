//! Supposing: a world sprouted from the actual one, and what it sets aside
//! there (docs/plan.md, Milestone 4).

mod support;

use format::record::EntryKind;
use memex::app::{Key, Mode, Quasi};
use ratatui::style::Modifier;
use support::Room;

/// Suppose a text, held in the Suppose quasimode, and take the reading
/// "do you mean?" offers first.
fn suppose(r: &mut Room, text: &str) {
    r.hold(Quasi::Suppose, text);
    r.release(Quasi::Suppose);
    r.tap(&[Key::Enter]);
}

/// A room with an ant dated 1, and a sentence supposed in it by a way
/// given: what it asked before Enter, what it said after, and the facts
/// of the world it opened.
fn supposed_by(name: &str, by: impl Fn(&mut Room)) -> (bool, String, Vec<String>) {
    let mut r = Room::new(name);
    r.items(&["ants"]);
    r.command("fact date(ant, 1)");
    by(&mut r);
    let asked = matches!(r.app.session.mode, Mode::ConfirmSuppose { .. });
    r.tap(&[Key::Enter]);
    r.app.evaluate().unwrap();
    (asked, r.app.session.message.clone(), supposed_facts(&r))
}

#[test]
fn the_suppose_command_does_what_the_suppose_key_does() {
    // Catches the command opening an empty world named by the sentence,
    // where the key reads the sentence against the facts and asks which
    // reading is meant.
    let key = supposed_by("suppose-by-key", |r| {
        r.hold(Quasi::Suppose, "the ant 2");
        r.release(Quasi::Suppose);
    });
    assert!(key.0, "the key asks");
    let command = supposed_by("suppose-by-command", |r| r.command("suppose the ant 2"));
    assert_eq!(command, key);
    let that = supposed_by("suppose-by-that", |r| r.command("suppose that the ant 2"));
    assert_eq!(that, key, "the guide word that is no part of the sentence");
}

#[test]
fn a_supposition_that_contradicts_nothing_sets_nothing_aside() {
    let mut r = Room::new("aside-nothing");
    r.items(&["ants"]);
    r.command("fact date(ant, 1)");
    suppose(&mut r, "the ant 2");
    assert_eq!(r.app.session.message, "supposed; nothing set aside");
}

#[test]
fn a_supposition_that_cannot_be_written_says_why() {
    let mut r = Room::new("aside-fails");
    r.items(&["ants"]);
    r.command("fact date(ant, 1)");
    std::fs::remove_dir_all(&r.dir).unwrap();
    suppose(&mut r, "the ant 2");
    assert!(
        r.app.session.message.contains("os error"),
        "{}",
        r.app.session.message
    );
}

#[test]
fn a_statement_with_no_reading_starts_a_named_world_and_says_so() {
    // Catches the world started in silence, under whatever an earlier
    // action said.
    let mut r = Room::new("no-reading");
    r.items(&["Notes"]);
    r.refused("outdent");
    r.hold(Quasi::Suppose, "zzz qqq");
    r.release(Quasi::Suppose);
    assert_eq!(r.app.reason.world(), "zzz qqq");
    let said = "no reading of “zzz qqq”: a world of that name, with nothing supposed";
    assert_eq!(r.app.session.message, said);
}

#[test]
fn supposing_what_is_believed_starts_a_world_with_nothing_changed() {
    // Catches the world started under "no reading of", though the
    // statement reads as a belief: there is a reading, and it is so.
    let mut r = Room::new("believed");
    r.items(&["Buran"]);
    r.command("fact date(buran_flight, 1988)");
    r.command("fact label(buran_flight, \"Buran's flight\")");
    let before = r.facts();
    r.hold(Quasi::Suppose, "the flight was in 1988");
    r.release(Quasi::Suppose);
    assert_eq!(r.app.reason.world(), "the flight was in 1988");
    let said =
        "“the flight was in 1988” is believed already: a world of that name, with nothing changed";
    assert_eq!(r.app.session.message, said);
    assert_eq!(r.facts(), before);
}

#[test]
fn only_a_belief_both_named_and_numbered_is_believed_already() {
    // Catches a statement taken for a belief by its number alone, or by
    // its words alone.
    let mut r = Room::new("not-believed");
    r.items(&["Buran"]);
    r.command("fact date(buran_flight, 1988)");
    for text in ["it was in 1988", "the flight was early"] {
        r.hold(Quasi::Suppose, text);
        r.release(Quasi::Suppose);
        assert!(r.app.session.message.starts_with("no reading"), "{text}");
        r.command("close");
    }
}

#[test]
fn the_foot_says_what_holding_suppose_does() {
    // Catches the foot asking for a world's name, where Suppose reads a
    // statement and offers its readings, or leaving out that `?` lists
    // what may come next (guide § 2.3, § 3.2).
    let mut r = Room::new("suppose-foot");
    r.items(&["Notes"]);
    r.hold(Quasi::Suppose, "");
    let said = "or type a statement and release Suppose for its readings, or a world of that name if none · ? lists what may come next";
    assert!(r.shows(said), "{:?}", r.lines_at(160, 40).last());
}

#[test]
fn a_derived_text_that_cannot_answer_says_so_in_both_worlds() {
    // Catches the worlds' rows filled from answers alone: the item showed
    // the text typed into it.
    let mut r = Room::new("worlds-cannot-answer");
    r.items(&["rent", "broken"]);
    r.command("derive {N} broken where box(rent, R), N is R + foo");
    r.leap(Quasi::LeapUp, "rent");
    r.command("fact box(rent, 1200)");
    r.app.evaluate().unwrap();
    suppose(&mut r, "box(food, 300)");
    r.app.evaluate().unwrap();
    let rows = r.lines_at(160, 10);
    let row = rows
        .iter()
        .find(|l| l.contains("{N} broken"))
        .expect("a row");
    assert_eq!(row.matches("(cannot answer: type_error").count(), 2);
}

/// A room of rent and food, the sum they make, and a chart of them, with
/// rent supposed to be 1300.
fn rent_supposed(name: &str) -> Room {
    let mut r = Room::new(name);
    r.items(&["rent", "food", "chart", "spent"]);
    r.command("derive Spent: {S} where box(rent, R), box(food, F), S is R + F");
    r.leap(Quasi::LeapUp, "chart");
    r.command("layer bar(x(C), y(V)) where box(C, V)");
    r.leap(Quasi::LeapUp, "food");
    r.command("fact box(food, 300)");
    r.leap(Quasi::LeapUp, "rent");
    r.command("fact box(rent, 1200)");
    r.command("constraint one value: false :- box(C, A), box(C, B), A \\= B.");
    r.app.evaluate().unwrap();
    suppose(&mut r, "box(rent, 1300)");
    r.app.evaluate().unwrap();
    r
}

/// The lines of one world's column, by its place, on a wide screen.
fn column(r: &Room, k: usize) -> Vec<String> {
    let half = |l: &String| l.chars().skip(80 * k).take(79).collect::<String>();
    r.lines_at(160, 40).iter().map(half).collect()
}

#[test]
fn a_row_that_differs_is_bold_in_the_supposed_world_alone() {
    // Catches the bold mark put on a row that is the same in both worlds,
    // or left off one that differs.
    let r = rent_supposed("worlds-bold");
    let bold = |text: &str| r.style_of(text).add_modifier.contains(Modifier::BOLD);
    assert!(bold("Spent: 1600"));
    assert!(!bold("Spent: 1500"));
    let food = column(&r, 1).iter().position(|l| l.trim_end() == "2. food");
    let food = r.screen(160, 40)[(80, food.expect("a row of food") as u16)].style();
    assert!(!food.add_modifier.contains(Modifier::BOLD));
}

#[test]
fn each_row_and_view_is_drawn_once_in_each_world() {
    // Catches a row of both worlds drawn twice, or each item drawn as a
    // view.
    let r = rent_supposed("worlds-once");
    for k in 0..2 {
        let lines = column(&r, k);
        let count = |text: &str| lines.iter().filter(|l| l.trim_end() == text).count();
        assert_eq!((count("2. food"), count("chart")), (1, 1), "world {k}");
    }
}

#[test]
fn a_view_in_each_world_is_drawn_from_that_worlds_facts() {
    // Catches each world's view drawn from the other's facts.
    let r = rent_supposed("worlds-views");
    let shows = |k, text: &str| column(&r, k).iter().any(|l| l.starts_with(text));
    assert!(shows(0, "  1200 │") && !shows(0, "  1300 │"));
    assert!(shows(1, "  1300 │") && !shows(1, "  1200 │"));
}

#[test]
fn each_fact_set_aside_is_marked_on_its_own_row() {
    // Catches the mark given only to a row that holds every fact set
    // aside: with two, on two items, neither was marked.
    let mut r = Room::new("worlds-two-aside");
    r.items(&["rent", "rent again"]);
    r.command("fact box(rent, 1250)");
    r.leap(Quasi::LeapUp, "rent");
    r.command("fact box(rent, 1200)");
    r.command("constraint one value: false :- box(C, A), box(C, B), A \\= B.");
    r.app.evaluate().unwrap();
    suppose(&mut r, "box(rent, 1300)");
    r.app.evaluate().unwrap();
    let marked = column(&r, 1)
        .iter()
        .filter(|l| l.contains("set aside here)"))
        .count();
    assert_eq!(marked, 2, "{}", r.app.session.message);
}

/// A room where rent is 1200 under "one value", the rent's item stating
/// these facts too, with 1300 supposed.
fn rent_alone_supposed(name: &str, more: &[&str]) -> Room {
    let mut r = Room::new(name);
    r.items(&["rent"]);
    r.command("fact box(rent, 1200)");
    more.iter().for_each(|f| r.command(&format!("fact {f}")));
    r.command("constraint one value: false :- box(C, A), box(C, B), A \\= B.");
    r.app.evaluate().unwrap();
    suppose(&mut r, "box(rent, 1300)");
    r.app.evaluate().unwrap();
    r
}

#[test]
fn the_supposed_world_shows_what_it_supposes_first_with_the_actual_beside_it_blank() {
    // Catches a supposed world with no row for the supposition itself:
    // the second review saw the fact set aside, and not the fact supposed
    // in its place. The actual side keeps a blank row, so the worlds stay
    // row for row.
    let r = rent_alone_supposed("worlds-supposed-row", &[]);
    let (actual, supposed) = (column(&r, 0), column(&r, 1));
    let at = supposed
        .iter()
        .position(|l| l.trim_end() == "supposed: box(rent, 1300)");
    let at = at.unwrap_or_else(|| panic!("{supposed:#?}"));
    assert_eq!(actual[at].trim(), "", "{actual:#?}");
    assert!(
        supposed[at + 1].starts_with("1. rent  (1 set aside here)"),
        "{supposed:#?}"
    );
    let (x, y) = r.find("supposed: box(rent, 1300)");
    let style = r.screen(160, 40)[(x + 10, y)].style().add_modifier;
    assert!(
        style.contains(Modifier::BOLD | Modifier::UNDERLINED),
        "{style:?}"
    );
}

#[test]
fn in_a_supposition_the_foot_says_how_to_leave_it_above_the_message() {
    // Catches a supposed world with no word of how to get out of it: the
    // second review did not know that close returns and commit keeps.
    let leave = "go actual leaves it open · dismiss world (F9) drops it · adopt world keeps it";
    let mut r = rent_alone_supposed("worlds-leave-hint", &[]);
    let rows = r.lines_at(160, 40);
    assert!(rows[38].starts_with(leave), "{rows:#?}");
    assert!(
        rows[39].starts_with("supposed;"),
        "the message stays: {rows:#?}"
    );
    r.command("close");
    assert!(!r.shows(leave), "{:#?}", r.lines_at(160, 40));
}

#[test]
fn a_row_all_of_whose_facts_are_set_aside_is_struck_through() {
    let r = rent_alone_supposed("worlds-struck-whole", &[]);
    let row = "rent  (1 set aside here)";
    assert!(
        column(&r, 1).iter().any(|l| l.contains(row)),
        "{:#?}",
        column(&r, 1)
    );
    let struck = r.style_of("rent  (1 set aside here)").add_modifier;
    assert!(struck.contains(Modifier::CROSSED_OUT), "{struck:?}");
}

#[test]
fn a_row_that_keeps_a_fact_names_what_is_set_aside_and_is_not_struck() {
    // Catches the whole row struck through, though the item states more
    // than the fact set aside: the second review read the label sentence
    // of 1.1 as set aside too.
    let r = rent_alone_supposed("worlds-struck-part", &["due(rent, monthly)"]);
    let row = "rent  (1 set aside here: box(rent, 1200))";
    assert!(
        column(&r, 1).iter().any(|l| l.contains(row)),
        "{:#?}",
        column(&r, 1)
    );
    let kept = r.style_of(row).add_modifier;
    assert!(!kept.contains(Modifier::CROSSED_OUT), "{kept:?}");
}

#[test]
fn a_fact_typed_for_an_entity_the_world_lacks_is_supposed_as_typed() {
    // Catches a typed fact read as another entity's: "box(fuel, 80)",
    // where only rent and food have boxes, was offered as "the cell of
    // rent is 80" and "the cell of food is 80", never as typed.
    let mut r = Room::new("worlds-typed-fact");
    r.items(&["rent", "food"]);
    r.command("fact box(food, 300)");
    r.leap(Quasi::LeapUp, "rent");
    r.command("fact box(rent, 1200)");
    r.app.evaluate().unwrap();
    suppose(&mut r, "box(fuel, 80)");
    r.app.evaluate().unwrap();
    let said = &r.app.session.message;
    assert_eq!(said, "supposed; nothing set aside");
    assert!(supposed_facts(&r).contains(&"box(fuel, 80)".to_string()));
}

#[test]
fn a_typed_fact_already_held_is_believed_already() {
    // Catches a typed fact that is held read as another entity's: with
    // rent at 1200 and food at 300, "box(rent, 1200)" was offered as "the
    // cell of food is 1200".
    let mut r = Room::new("worlds-typed-held");
    r.items(&["rent", "food"]);
    r.command("fact box(food, 300)");
    r.leap(Quasi::LeapUp, "rent");
    r.command("fact box(rent, 1200)");
    r.app.evaluate().unwrap();
    r.hold(Quasi::Suppose, "box(rent, 1200)");
    r.release(Quasi::Suppose);
    let said = &r.app.session.message;
    assert!(said.contains("is believed already"), "{said}");
}

#[test]
fn english_with_brackets_is_read_through_the_worlds_facts() {
    // Catches English taken as a typed fact because Prolog reads it too:
    // "rent is f(1300)" is is(rent, f(1300)), which no one meant.
    let mut r = Room::new("worlds-english-brackets");
    r.items(&["rent"]);
    r.command("fact box(rent, 1200)");
    r.app.evaluate().unwrap();
    suppose(&mut r, "rent is f(1300)");
    r.app.evaluate().unwrap();
    let facts = supposed_facts(&r);
    assert!(facts.contains(&"box(rent, 1300)".to_string()), "{facts:?}");
}

/// The facts of the world shown first, as text.
fn supposed_facts(r: &Room) -> Vec<String> {
    let facts = &r.app.reason.eval[0].as_ref().unwrap().facts;
    facts.iter().map(|(_, f)| memex::reason::show(f)).collect()
}

#[test]
fn a_fact_set_aside_is_named_on_the_line_of_its_constraint_alone() {
    // Catches every fact set aside named on every constraint line: with
    // food supposed at 900, the old food value is set aside under "one
    // value", but "within income", still violated, said it too.
    let mut r = Room::new("worlds-aside-by-constraint");
    r.items(&["income", "rent", "food"]);
    r.command("fact box(food, 400)");
    r.leap(Quasi::LeapUp, "rent");
    r.command("fact box(rent, 1200)");
    r.leap(Quasi::LeapUp, "income");
    r.command("fact box(income, 2000)");
    r.command("constraint one value: false :- box(C, A), box(C, B), A \\= B.");
    r.command(
        "constraint within income: false :- box(income, I), box(rent, R), box(food, F), R + F > I.",
    );
    r.app.evaluate().unwrap();
    suppose(&mut r, "box(food, 900)");
    r.app.evaluate().unwrap();
    let lines = column(&r, 1);
    assert!(
        block(&lines, "Constraint one value:").contains("set aside here"),
        "{lines:#?}"
    );
    assert!(
        !block(&lines, "Constraint within income:").contains("set aside here"),
        "{lines:#?}"
    );
}

/// A constraint's block in a column: its name's line and the set-in lines
/// under it, joined.
fn block(lines: &[String], name: &str) -> String {
    let from = lines.iter().position(|l| l.starts_with(name));
    let rest = from.map_or(&[][..], |i| &lines[i..]);
    let set_in = rest.iter().skip(1).take_while(|l| l.starts_with("  "));
    rest.iter().take(1).chain(set_in).cloned().collect()
}

#[test]
fn a_fact_retracted_by_hand_is_named_on_a_line_of_its_own() {
    // Catches a retraction that records no constraint named on every
    // constraint line, or not at all: no constraint asked for it.
    let mut r = Room::new("worlds-aside-by-hand");
    r.items(&["food"]);
    r.command("fact box(food, 400)");
    let fact = r.last(EntryKind::Edit);
    r.command("constraint one value: false :- box(C, A), box(C, B), A \\= B.");
    r.app.evaluate().unwrap();
    suppose(&mut r, "plan b");
    r.command(&format!("retract {fact}"));
    r.tap(&[Key::Enter]);
    r.app.evaluate().unwrap();
    let lines = column(&r, 1);
    let on_constraint = lines
        .iter()
        .any(|l| l.trim_end().ends_with("set aside here"));
    let own = lines
        .iter()
        .filter(|l| l.starts_with("Retracted here: "))
        .count();
    assert_eq!((on_constraint, own), (false, 1), "{lines:#?}");
}

/// A room in the supposition "the ant 2", with an item typed only there.
fn typed_in_a_supposition(name: &str) -> Room {
    let mut r = Room::new(name);
    r.items(&["ants"]);
    r.command("fact date(ant, 1)");
    suppose(&mut r, "the ant 2");
    r.items(&["", "only in the supposition"]);
    r
}

#[test]
fn redo_after_close_does_not_bring_the_supposition_back() {
    // Catches the redo list kept across `close`: an edit undone in the
    // supposition was redone after it, onto the supposition's branch,
    // and the actual world showed it (the code review, D-B3).
    let mut r = typed_in_a_supposition("redo-after-close");
    r.command("undo");
    r.command("close");
    r.app.run_command("redo");
    assert_eq!(r.app.reason.world(), "actual");
    assert!(!r.shows("only in the supposition"), "{:#?}", r.lines());
}

#[test]
fn undoing_a_supposition_leaves_its_world_and_redo_returns() {
    // Catches the supposition kept open when its suppose entry was
    // undone: the bar still named it, and a later close dropped what was
    // typed meanwhile from the actual world (the code review, D-B4).
    let mut r = Room::new("undo-suppose");
    r.items(&["ants"]);
    r.command("fact date(ant, 1)");
    suppose(&mut r, "the ant 2");
    r.command("undo");
    assert_eq!(r.app.reason.world(), "actual");
    r.command("redo");
    assert_eq!(r.app.reason.world(), "the ant 2", "redo opens it again");
    r.command("undo");
    r.items(&["", "typed after the undo"]);
    r.app.run_command("close");
    assert_eq!(r.app.reason.world(), "actual");
    assert!(r.shows("typed after the undo"), "{:#?}", r.lines());
}

#[test]
fn adopt_world_makes_the_supposition_actual_with_what_was_typed_in_it() {
    // Catches a world that only `commit` acts on: adopt holds anything
    // offered, a world too (docs/concepts.md).
    let mut r = typed_in_a_supposition("adopt-world");
    r.command("adopt world");
    assert_eq!(r.app.reason.world(), "actual");
    assert!(r.shows("only in the supposition"), "{:#?}", r.lines());
}

#[test]
fn dismiss_world_returns_to_the_actual_world_without_what_was_typed() {
    // Catches a world that only `close` acts on: dismiss sets aside
    // anything offered, a world too (docs/concepts.md).
    let mut r = typed_in_a_supposition("dismiss-world");
    r.command("dismiss world");
    assert_eq!(r.app.reason.world(), "actual");
    assert!(!r.shows("only in the supposition"), "{:#?}", r.lines());
}

#[test]
fn f9_dismisses_a_supposed_world_and_is_refused_out_of_one() {
    // Catches a world left only by typing a command or opening a menu, or
    // F9 writing something out of a world.
    let mut r = rent_alone_supposed("worlds-f9", &[]);
    r.tap(&[Key::F(9)]);
    assert_eq!(r.app.reason.world(), "actual");
    let before = r.entry_count();
    r.tap(&[Key::F(9)]);
    assert_eq!(r.app.session.message, "no supposition is open");
    assert_eq!(r.entry_count(), before);
}

/// Rent supposed at 1300 in a world, and then, in that world, at 1400.
fn nested(name: &str) -> Room {
    let mut r = rent_alone_supposed(name, &[]);
    suppose(&mut r, "box(rent, 1400)");
    r.app.evaluate().unwrap();
    r
}

/// The rent the world at the tip states.
fn rents(r: &Room) -> Vec<String> {
    let facts = r.facts().into_iter();
    facts.filter(|f| f.starts_with("box(rent")).collect()
}

#[test]
fn a_world_supposed_in_a_world_is_shown_beside_that_world() {
    // Catches a world supposed in another shown beside a column called
    // the actual world, which held the other supposition.
    let r = nested("worlds-nested-shown");
    assert_eq!(r.app.reason.world(), "box(rent, 1400)");
    assert_eq!(r.app.reason.parent_world(), "box(rent, 1300)");
    let top = "worlds suppose: box(rent, 1300) | suppose: box(rent, 1400)";
    assert!(r.shows(top), "{:#?}", r.lines_at(160, 40));
    assert!(column(&r, 0)[1].starts_with("WORLD · SUPPOSE BOX(RENT, 1300)"));
    let leave = "dismiss world (F9) returns to “box(rent, 1300)”";
    assert!(r.shows(leave), "{:#?}", r.lines_at(160, 40));
}

#[test]
fn dismissing_a_world_supposed_in_a_world_returns_to_that_world() {
    // Catches the supposition left the actual world: dismissing the
    // inner world said "world actual", and the rent stayed at the outer
    // world's 1300, supposed and never adopted.
    let mut r = nested("worlds-nested-dismiss");
    r.command("dismiss world");
    assert_eq!(r.app.reason.world(), "box(rent, 1300)");
    assert!(
        r.app
            .session
            .message
            .ends_with("back in the world “box(rent, 1300)”")
    );
    assert_eq!(rents(&r), ["box(rent, 1300)"]);
    r.command("dismiss world");
    assert_eq!(r.app.reason.world(), "actual");
    assert_eq!(rents(&r), ["box(rent, 1200)"]);
    let again = support::replayed(&r.dir);
    assert_eq!(again.reason.world(), "actual", "the same, replayed");
}

#[test]
fn adopting_a_world_supposed_in_a_world_keeps_it_in_that_world() {
    // Catches the inner world adopted as the actual world, over the
    // world it was supposed in.
    let mut r = nested("worlds-nested-adopt");
    r.command("adopt world");
    let into = "adopted the world “box(rent, 1400)” into the world “box(rent, 1300)”";
    assert_eq!(r.app.session.message, into);
    assert_eq!(r.app.reason.world(), "box(rent, 1300)");
    assert_eq!(rents(&r), ["box(rent, 1400)"]);
    r.command("dismiss world");
    assert_eq!(rents(&r), ["box(rent, 1200)"]);
}

#[test]
fn undoing_a_world_supposed_in_a_world_returns_to_that_world() {
    // Catches an undo of the inner supposition that left both worlds.
    let mut r = rent_alone_supposed("worlds-nested-undo", &[]);
    suppose(&mut r, "box(food, 400)");
    assert_eq!(r.app.reason.world(), "box(food, 400)");
    r.command("undo");
    assert_eq!(r.app.reason.world(), "box(rent, 1300)");
    r.command("redo");
    assert_eq!(r.app.reason.world(), "box(food, 400)");
    assert_eq!(r.app.reason.parent_world(), "box(rent, 1300)");
}

/// Whether the world at the tip states a fact, as shown.
fn states(r: &Room, fact: &str) -> bool {
    r.facts().iter().any(|f| f == fact)
}

#[test]
fn going_to_the_actual_world_leaves_a_supposition_open_reading_what_changes_there() {
    // Catches a world closed by going elsewhere, or one that holds the
    // actual world as it was when supposed: the food stated there later
    // is missing.
    let mut r = rent_alone_supposed("worlds-go", &[]);
    r.command("go actual");
    assert_eq!(r.app.reason.world(), "actual");
    assert_eq!(rents(&r), ["box(rent, 1200)"]);
    assert_eq!(r.app.notebook.worlds.open_worlds(), [1]);
    r.command("fact box(food, 300)");
    r.command("go world box(rent, 1300)");
    assert_eq!(r.app.reason.world(), "box(rent, 1300)");
    assert_eq!(rents(&r), ["box(rent, 1300)"]);
    assert!(states(&r, "box(food, 300)"), "{:?}", r.facts());
    let again = support::replayed(&r.dir);
    assert_eq!(
        again.reason.world(),
        "box(rent, 1300)",
        "the same, replayed"
    );
}

#[test]
fn going_to_a_world_writes_the_record_the_format_names() {
    // Catches a writer whose record has a field the golden shape of
    // crates/format/tests/bodies.jsonl lacks, or lacks one it has.
    let mut r = rent_alone_supposed("worlds-go-record", &[]);
    r.command("go actual");
    let gone = r.body_of(r.last(EntryKind::View) - 1);
    let gone = [gone, r.body_of(r.last(EntryKind::View))];
    let gone = gone
        .iter()
        .find(|b| b["op"] == "world")
        .expect("a world record");
    let mut keys: Vec<&str> = gone
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    keys.sort();
    let shape = [
        "focus",
        "folded",
        "go",
        "inspects",
        "interrogate",
        "op",
        "panes",
        "pos",
    ];
    assert_eq!(keys, shape);
    assert_eq!(gone["go"], 0, "the actual world");
}

#[test]
fn undoing_a_supposition_after_its_world_changed_keeps_the_change() {
    // Catches an undo of the suppose entry written after the entry the
    // supposition followed when made, which drops what the actual world
    // gained since.
    let mut r = Room::new("worlds-go-undo");
    r.items(&["ants"]);
    r.command("fact date(ant, 1)");
    suppose(&mut r, "box(food, 400)");
    r.command("go actual");
    r.command("fact date(bee, 2)");
    r.command("go world box(food, 400)");
    r.command("undo");
    assert_eq!(r.app.reason.world(), "actual");
    assert!(states(&r, "date(bee, 2)"), "{:?}", r.facts());
    assert!(r.app.notebook.worlds.open_worlds().is_empty(), "undone");
}

#[test]
fn a_dismissed_world_opens_again_by_going_to_it() {
    // Catches a dismissed world that cannot be reached again.
    let mut r = rent_alone_supposed("worlds-reopen", &[]);
    r.command("dismiss world");
    assert!(r.app.notebook.worlds.open_worlds().is_empty());
    r.command("go world box(rent, 1300)");
    assert_eq!(r.app.reason.world(), "box(rent, 1300)");
    assert_eq!(rents(&r), ["box(rent, 1300)"]);
    assert_eq!(r.app.notebook.worlds.open_worlds(), [1]);
}

#[test]
fn going_to_no_world_an_adopted_one_or_the_one_shown_is_refused() {
    // Catches a go that writes a record for nothing, or opens an adopted
    // world, whose changes are in the world it was supposed in.
    let mut r = rent_alone_supposed("worlds-go-refused", &[]);
    assert!(r.refused("go world nowhere").contains("no world is named"));
    assert!(
        r.refused("go world box(rent, 1300)")
            .starts_with("already in")
    );
    r.command("adopt world");
    assert!(r.refused("go actual").starts_with("already in"));
    assert!(
        r.refused("go world box(rent, 1300)")
            .contains("was adopted")
    );
}

#[test]
fn a_supposition_keeps_its_own_when_its_world_changes_the_same_thing_and_says_so() {
    // Catches a supposed world that shows its own value beside the value
    // its world gave since, a violation no one made; or one that loses its
    // own; or one that does not say why.
    let mut r = rent_alone_supposed("worlds-own-wins", &[]);
    r.command("go actual");
    r.command("set box(rent, 1250)");
    assert_eq!(rents(&r), ["box(rent, 1250)"]);
    r.command("go world box(rent, 1300)");
    assert_eq!(rents(&r), ["box(rent, 1300)"]);
    let said = &r.app.session.message;
    assert!(
        said.contains("set aside here, changed since where it was supposed: 1"),
        "{said}"
    );
    assert_eq!(r.body_of(r.last(EntryKind::Retract))["by"], "memex");
    r.command("go actual");
    assert_eq!(
        rents(&r),
        ["box(rent, 1250)"],
        "the actual world keeps its own"
    );
}

#[test]
fn a_change_whose_item_its_world_deleted_since_is_named_on_return() {
    // Catches a change of a supposed world that stops applying, its item
    // deleted where it was supposed, and is dropped unseen.
    let mut r = Room::new("worlds-own-gone");
    r.items(&["rent", "food"]);
    suppose(&mut r, "box(food, 400)");
    r.command("go 2");
    r.typ(" pie");
    r.app.flush();
    assert_eq!(r.text(r.app.cursor()), "food pie");
    r.command("go actual");
    r.command("go 2");
    r.command("delete");
    r.command("go world box(food, 400)");
    let said = &r.app.session.message;
    let gone = "no longer applies, its item deleted where it was supposed: entry";
    assert!(said.contains(gone), "{said}");
}

#[test]
fn a_belief_of_the_supposed_world_itself_is_not_set_aside_on_return() {
    // Catches the memex setting aside, on return, what the supposed world
    // said itself: only what its world gained since gives way.
    let mut r = Room::new("worlds-own-kept");
    r.items(&["food"]);
    r.command("constraint one value: false :- box(C, A), box(C, B), A \\= B.");
    suppose(&mut r, "box(food, 400)");
    r.command("fact box(food, 450)");
    r.command("go actual");
    r.command("go world box(food, 400)");
    assert!(states(&r, "box(food, 450)"), "{:?}", r.facts());
    assert!(states(&r, "box(food, 400)"), "{:?}", r.facts());
}
