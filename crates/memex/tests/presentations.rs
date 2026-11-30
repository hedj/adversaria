//! Presentations (docs/design.md, Presentations): what the screen draws
//! that stands for an object of the model is recorded with that object,
//! where it is drawn, and a click on it does that object's default.

mod support;

use format::record::EntryKind;
use memex::app::{Key, Quasi};
use memex::present::Presentation;
use support::Room;

/// What is presented where a text starts on the screen.
fn presented_at(r: &Room, text: &str) -> Option<Presentation> {
    let (x, y) = r.find(text);
    r.hits().at(x, y).cloned()
}

/// A click where a text starts.
fn click_on(r: &mut Room, text: &str) {
    let (x, y) = r.find(text);
    let hits = r.hits();
    r.app.click_at(&hits, (x, y));
}

/// Two dates for one flight, one a claim, and a rule an item states.
fn dated(name: &str) -> Room {
    let mut r = Room::new(name);
    r.items(&[
        "The date of Buran-flight is 1988.",
        "Talk-notes says that the date of Buran-flight is 1989.",
        "Nothing has more than 1 date.",
    ]);
    r.app.idle();
    r.app.evaluate().unwrap();
    r
}

#[test]
fn a_mark_presents_its_constraint_and_a_click_goes_to_the_rule() {
    // Catches a mark line presenting nothing, or its item, or a click on
    // it going anywhere but the item whose text states the rule.
    let mut r = dated("present-mark");
    let rule = r.app.notebook.outline.in_order()[2];
    let mark = presented_at(&r, "? sources disagree");
    assert!(
        matches!(mark, Some(Presentation::Constraint { item: Some(i), .. }) if i == rule),
        "{mark:?}"
    );
    click_on(&mut r, "? sources disagree");
    assert_eq!(r.here(), "Nothing has more than 1 date.");
}

#[test]
fn the_constraint_pane_presents_its_constraint() {
    // Catches the right pane's heading drawn but not presented.
    let mut r = dated("present-pane");
    let first = r.app.notebook.outline.in_order()[0];
    r.put_cursor(first);
    let heading = presented_at(&r, "CONSTRAINT · NOTHING HAS MORE");
    assert!(
        matches!(heading, Some(Presentation::Constraint { .. })),
        "{heading:?}"
    );
}

#[test]
fn a_link_presents_the_item_at_its_other_end() {
    // Catches a link in the right pane that a click cannot follow.
    let mut r = Room::new("present-link");
    r.items(&["Buran", "Energia"]);
    let items = r.outline().in_order();
    let (buran, energia) = (items[0], items[1]);
    r.put_cursor(buran);
    r.command("link to 2");
    let link = presented_at(&r, "Energia  1");
    assert_eq!(link, Some(Presentation::Link { to: energia }));
    click_on(&mut r, "Energia  1");
    assert_eq!(r.app.cursor(), energia);
}

#[test]
fn a_layer_presents_itself_with_its_view() {
    // Catches a view's layer in the right pane presenting nothing.
    let mut r = Room::new("present-layer");
    r.items(&["chart"]);
    r.command("fact box(rent, 1200)");
    r.command("layer bar(x(C), y(V)) where box(C, V)");
    r.app.evaluate().unwrap();
    let view = r.app.notebook.outline.in_order()[0];
    let layer = presented_at(&r, "layer bar(x(C), y(V))");
    assert!(
        matches!(layer, Some(Presentation::Layer { view: v, .. }) if v == view),
        "{layer:?}"
    );
}

#[test]
fn a_revisions_change_presents_its_entry_and_a_click_does_nothing() {
    // Catches a change presenting nothing, or a click on it acting: what
    // to do with a change (retract it) is offered, never done by a click.
    let mut r = Room::new("present-change");
    let file = r.dir.join("a.md");
    std::fs::write(&file, "# A\n\nOne.\n").unwrap();
    r.command(&format!("import document {}", file.display()));
    std::fs::write(&file, "# A\n\nTwo.\n").unwrap();
    r.command(&format!("import document {}", file.display()));
    let change = presented_at(&r, "changed");
    let Some(Presentation::Change(entry)) = change else {
        panic!("{change:?}: {:#?}", r.lines());
    };
    let offers = right_click_on(&mut r, "changed");
    assert!(offers.contains(&"dismiss world".to_string()), "{offers:?}");
    r.tap(&[Key::Escape]);
    let before = r.entry_count();
    click_on(&mut r, "changed");
    assert_eq!(r.entry_count(), before, "entry {entry} untouched");
}

/// A right-click where a text starts, on the word there, as the window
/// makes it: the menu's offers, by command line.
fn right_click_on(r: &mut Room, text: &str) -> Vec<String> {
    let at = r.find(text);
    let worded = |w: &&str| w.chars().any(char::is_alphanumeric);
    let word = text.split_whitespace().find(worded).unwrap_or("");
    let hits = r.hits();
    r.app.right_click(&hits, at, word, false);
    offered(r)
}

/// The open menu's offers, by command line.
fn offered(r: &Room) -> Vec<String> {
    match &r.app.session.mode {
        memex::app::Mode::Menu(m) => m.offers.iter().map(|o| o.line.clone()).collect(),
        _ => vec![],
    }
}

#[test]
fn a_claim_offers_what_applies_to_it_first() {
    // Catches an item's commands not offered, offered where they do not
    // apply (taking back an adoption it does not have), or after plumbing's.
    let mut r = dated("translate-claim");
    let offers = right_click_on(&mut r, "Talk-notes says");
    assert_eq!(offers[..2], ["adopt", "adopt instead"], "{offers:?}");
    let takes_back = |o: &Vec<String>| o.iter().any(|l| l.starts_with("retract "));
    assert!(!takes_back(&offers), "{offers:?}");
    assert_eq!(
        r.here(),
        "Talk-notes says that the date of Buran-flight is 1989."
    );
    r.tap(&[memex::app::Key::Char('2')]);
    let offers = right_click_on(&mut r, "Talk-notes says");
    assert!(takes_back(&offers), "adopted: {offers:?}");
}

#[test]
fn a_menu_names_the_key_bound_to_an_offer() {
    // Catches a menu that runs adopt without saying F3 does it too, so
    // the mouse never teaches the keyboard; or a key named for an offer
    // no key runs.
    let mut r = dated("menu-keys");
    right_click_on(&mut r, "Talk-notes says");
    assert!(
        r.shows("adopt its claims  (F3)"),
        "{:#?}",
        r.lines_at(160, 40)
    );
    let rows = r.lines_at(160, 40);
    let find = rows.iter().find(|l| l.contains("find Talk-notes")).unwrap();
    assert!(!find.contains("find Talk-notes  ("), "{find}");
}

#[test]
fn a_mark_offers_its_rule_and_retracting_its_constraint() {
    // Catches a constraint's commands missing, or the menu acting on the
    // item the mark is under rather than on the constraint.
    let mut r = dated("translate-mark");
    let offers = right_click_on(&mut r, "? sources disagree");
    assert_eq!(offers[0], "go 3", "{offers:?}");
    assert!(offers[1].starts_with("retract "), "{offers:?}");
    let verdicts = offers[2..].iter().all(|o| o.starts_with("verdict "));
    assert!(verdicts, "then the verdicts on the finding: {offers:?}");
    assert_eq!(offers.len(), 6, "no word of the mark plumbed: {offers:?}");
    assert!(
        r.shows("act on “Nothing has more than 1 date”"),
        "{:#?}",
        r.lines()
    );
    r.tap(&[memex::app::Key::Enter]);
    assert_eq!(r.here(), "Nothing has more than 1 date.");
}

#[test]
fn a_mark_under_a_claim_offers_the_claims_actions_first_on_its_item() {
    // Catches a mark that offers only its rule, though it is a finding
    // about the item it is under: the second review right-clicked a
    // mark under a claim and could not act on the claim from it.
    let mut r = dated("mark-claim-menu");
    let offers = right_click_on(&mut r, "1989 here");
    assert!(offers[3].starts_with("retract entry "), "{offers:?}");
    let rule = offers[3].trim_start_matches("retract entry ");
    let verdict = |w: &str| format!("verdict {w} entry {rule}");
    assert_eq!(
        offers,
        [
            "adopt",
            "adopt instead",
            "go 3",
            &offers[3],
            &verdict("error"),
            &verdict("rule"),
            &verdict("misread"),
            &verdict("known"),
        ],
        "the claim's (disputed, so adopting it instead), then the rule's, then the verdicts"
    );
    assert!(
        r.here().starts_with("Talk-notes says"),
        "the cursor on the claim"
    );
}

#[test]
fn a_change_offers_rejecting_it_which_asks_first() {
    // Catches a revision's change offering nothing, or rejecting it
    // without the question retract asks.
    let mut r = Room::new("translate-change");
    let file = r.dir.join("a.md");
    std::fs::write(&file, "# A\n\nOne.\n").unwrap();
    r.command(&format!("import document {}", file.display()));
    std::fs::write(&file, "# A\n\nTwo.\n").unwrap();
    r.command(&format!("import document {}", file.display()));
    let offers = right_click_on(&mut r, "changed");
    assert!(offers[0].starts_with("dismiss change "), "{offers:?}");
    assert_eq!(offers[1], "adopt world");
    r.tap(&[memex::app::Key::Enter]);
    let asks = matches!(r.app.session.mode, memex::app::Mode::ConfirmRetract { .. });
    assert!(asks, "{:?}", r.app.session.mode);
}

#[test]
fn a_selection_is_plumbed_whatever_is_presented_under_it() {
    // Catches a selection's text ignored for the object under the pointer.
    let mut r = dated("translate-selected");
    let (at, hits) = (r.find("Talk-notes says"), r.hits());
    r.app.right_click(&hits, at, "1989", true);
    assert_eq!(offered(&r), ["find 1989"]);
}

/// Command on, latched, with a line typed.
fn command_line(r: &mut Room, line: &str) {
    r.tap(&[memex::app::Key::Quasi(memex::app::Quasi::Command)]);
    r.typ(line);
}

/// The Command line typed so far, if Command is on.
fn line_now(r: &Room) -> String {
    match &r.app.session.mode {
        memex::app::Mode::Quasi(a) => a.input.clone(),
        other => format!("{other:?}"),
    }
}

#[test]
fn pointing_at_an_item_supplies_it_to_the_line() {
    // Catches a click while a line waits for an item doing nothing, or
    // moving the cursor, rather than typing the item's address.
    let mut r = Room::new("accept-item");
    r.items(&["Buran", "Energia"]);
    let items = r.outline().in_order();
    r.put_cursor(items[0]);
    command_line(&mut r, "link to ");
    click_on(&mut r, "Energia");
    assert_eq!(line_now(&r), "link to 2 ");
    assert!(r.shows("link (from 1) (to) 2"), "the guide word shown once");
    assert_eq!(r.app.cursor(), items[0], "the cursor stays");
    r.tap(&[memex::app::Key::Enter]);
    assert_eq!(r.outline().links_of(items[0]).0.len(), 1);
}

#[test]
fn pointing_at_a_layer_supplies_its_entry_and_another_type_nothing() {
    // Catches an entry slot filled from a presentation of another type,
    // or not filled from a layer.
    let mut r = Room::new("accept-entry");
    r.items(&["chart"]);
    r.command("fact box(rent, 1200)");
    r.command("layer bar(x(C), y(V)) where box(C, V)");
    r.app.evaluate().unwrap();
    let view = r.outline().in_order()[0];
    let layer = r.outline().views[&view][0].seq;
    command_line(&mut r, "retract ");
    click_on(&mut r, "chart");
    assert_eq!(line_now(&r), "retract ", "an item is no entry");
    click_on(&mut r, "layer bar(x(C), y(V))");
    assert_eq!(line_now(&r), format!("retract {layer} "));
}

#[test]
fn the_pointer_shows_what_a_click_would_act_on_now() {
    // Catches the presentation under the pointer not shown, shown broken
    // at each space, or shown where a click would do nothing: an item,
    // while the line waits for an entry.
    let mut r = Room::new("pointed");
    r.items(&["Buran", "Energia"]);
    r.app.session.pointer = Some(r.find("2. Energia"));
    assert!(underlined(&r, "2. Energia", 0));
    assert!(underlined(&r, "2. Energia", 2), "unbroken at the space");
    assert!(
        !underlined(&r, "1. Buran", 0),
        "only what is under the pointer"
    );
    command_line(&mut r, "retract ");
    assert!(
        !underlined(&r, "2. Energia", 0),
        "an item supplies no entry"
    );
    r.app.session.pointer = None;
    r.tap(&[memex::app::Key::Escape, memex::app::Key::Escape]);
    assert!(!underlined(&r, "2. Energia", 0));
}

/// Whether the cell so many columns into a text, where it is first
/// drawn, is underlined.
fn underlined(r: &Room, text: &str, into: u16) -> bool {
    let (x, y) = r.find(text);
    let cell = &r.screen(160, 40)[(x + into, y)];
    cell.modifier.contains(ratatui::style::Modifier::UNDERLINED)
}

/// The screen's last two rows: the foot.
fn foot(r: &Room) -> Vec<String> {
    let lines = r.lines_at(160, 40);
    lines[38..]
        .iter()
        .map(|l| l.trim_end().to_string())
        .collect()
}

#[test]
fn the_foot_says_what_the_mouse_does_over_what_is_under_it() {
    // Catches no word of what a click and a right-click do over what the
    // pointer is on, or the message hidden to say it.
    let mut r = dated("document-normal");
    r.app.session.message = "a message stays".into();
    r.app.session.pointer = Some(r.find("Talk-notes says"));
    let said = foot(&r);
    assert_eq!(
        said[0],
        "click: go to 2 · right-click for: adopt its claims; adopt them instead of what they contradict; the verbs that apply to it"
    );
    assert_eq!(said[1], "a message stays");
    r.app.session.pointer = None;
    assert!(!foot(&r)[0].starts_with("click:"), "nothing pointed at");
}

#[test]
fn in_a_menu_or_a_command_the_foot_says_what_a_click_does_there() {
    // Catches the line naming the object's own commands where a click
    // would choose an offer, or type an argument.
    let mut r = dated("document-modes");
    right_click_on(&mut r, "? sources disagree");
    r.app.session.pointer = Some(r.find("go to the item that states the rule"));
    assert_eq!(foot(&r)[1], "click: go to the item that states the rule, 3");
    r.tap(&[memex::app::Key::Escape]);
    command_line(&mut r, "link to ");
    r.app.session.pointer = Some(r.find("3. Nothing has"));
    assert_eq!(foot(&r)[1], "click: type “3” into the line");
}

#[test]
fn the_pointer_underlines_the_one_place_it_is_on() {
    // Catches every place an object is drawn underlined at once (both
    // marks of a constraint, and the pane's heading), or a wrapped line's
    // later rows left out.
    let mut r = dated("pointed-once");
    let first = r.outline().in_order()[0];
    r.put_cursor(first);
    r.app.session.pointer = Some(r.find("? sources disagree"));
    let marks: Vec<(u16, u16)> = {
        let lines = r.lines_at(160, 40);
        let rows = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.contains("? sources disagree"));
        rows.map(|(y, l)| {
            (
                l.find('?').map_or(0, |b| l[..b].chars().count()) as u16,
                y as u16,
            )
        })
        .collect()
    };
    assert_eq!(marks.len(), 2, "two marks of one constraint");
    let buf = r.screen(160, 40);
    let under = |(x, y): (u16, u16)| {
        buf[(x, y)]
            .modifier
            .contains(ratatui::style::Modifier::UNDERLINED)
    };
    assert!(under(marks[0]), "the mark pointed at");
    assert!(!under(marks[1]), "not the other mark");
    assert!(
        !under(r.find("CONSTRAINT · NOTHING")),
        "not the pane's heading"
    );
}

#[test]
fn a_wrapped_line_under_the_pointer_is_underlined_on_every_row() {
    // Catches only the row under the pointer underlined.
    let mut r = Room::new("pointed-wrapped");
    let long = "word ".repeat(40);
    r.items(&[long.trim(), "Next"]);
    r.app.session.pointer = Some(r.find("• 1. word"));
    let (x, y) = r.find("• 1. word");
    let buf = r.screen(160, 40);
    let under = |at: (u16, u16)| {
        buf[at]
            .modifier
            .contains(ratatui::style::Modifier::UNDERLINED)
    };
    assert!(under((x + 5, y)) && under((x + 5, y + 1)), "both rows");
}

#[test]
fn the_foot_names_a_right_clicks_offers_as_choices() {
    // Catches the offers run together with commas, so that the address in
    // "go to the item that states the rule, 3" reads as a third command.
    let mut r = dated("document-choices");
    r.app.session.pointer = Some(r.find("? sources disagree"));
    let said = foot(&r)[0].clone();
    assert_eq!(
        said,
        "click: go to 3 · right-click for: go to the item that states the rule, 3; retract the constraint; verdict: a real error; 3 more"
    );
}

#[test]
fn a_right_click_on_a_finding_records_a_verdict_naming_it() {
    // Catches a finding with no verdict offered, or a verdict that names
    // no finding the measures can match to what reasoning showed.
    let mut r = dated("verdict-menu");
    let Some(Presentation::Constraint {
        entry,
        under: Some(under),
        ..
    }) = presented_at(&r, "? sources disagree")
    else {
        panic!("the test needs a finding's mark");
    };
    let offers = right_click_on(&mut r, "? sources disagree");
    for which in ["error", "rule", "misread", "known"] {
        let line = format!("verdict {which} entry {entry}");
        assert!(offers.contains(&line), "{line} not in {offers:?}");
    }
    r.app.click(&Presentation::Command(format!(
        "verdict known entry {entry}"
    )));
    assert_eq!(r.app.session.message, "recorded: known already");
    let v = r.body_of(r.last(EntryKind::View));
    assert_eq!(
        (v["op"].as_str(), v["verdict"].as_str()),
        (Some("verdict"), Some("known"))
    );
    assert_eq!(
        (v["rule"].as_u64(), v["under"].as_u64()),
        (Some(entry), Some(under))
    );
    assert_eq!(v.get("by"), None, "the user's verdict");
    let shown = observed(&r);
    let named = v["findings"].as_array().unwrap();
    assert!(!named.is_empty(), "{v}");
    for f in named {
        assert!(shown.contains(f), "{f} not among {shown:?}");
    }
}

#[test]
fn a_verdict_typed_takes_the_one_rule_marked_under_the_target() {
    // Catches a verdict recorded where no finding is marked, or one typed
    // alone that does not find the rule.
    let mut r = dated("verdict-typed");
    let [first, _, rule_item] = r.outline().in_order()[..] else {
        panic!("three items");
    };
    r.put_cursor(rule_item);
    let before = r.entry_count();
    r.refused("verdict error");
    assert_eq!(r.entry_count(), before, "no finding under the rule's item");
    let said = &r.app.session.message;
    assert!(said.starts_with("no rule's finding is marked"), "{said}");
    r.put_cursor(first);
    r.command("verdict error");
    let v = r.body_of(r.last(EntryKind::View));
    assert_eq!(v["op"], "verdict", "{}", r.app.session.message);
    assert_eq!(v["under"].as_u64(), Some(first));
    assert!(!v["findings"].as_array().unwrap().is_empty(), "{v}");
}

/// The findings the last `observed` entry names: violations and
/// disagreements.
fn observed(r: &Room) -> Vec<serde_json::Value> {
    let bodies = r.app.journal().entries().iter().filter_map(|e| e.body());
    let last = bodies.rev().find(|b| b["op"] == "observed");
    let last = last.expect("observed");
    let both = ["violations", "disagreements"].map(|k| last[k].as_array().cloned());
    both.into_iter().flatten().flatten().collect()
}

#[test]
fn a_verdict_names_a_finding_once_though_it_is_of_both_kinds() {
    // Catches a finding named twice when an adopted claim makes the same
    // two facts both a violation and a disagreement.
    let mut r = dated("verdict-once");
    let claim = r.outline().in_order()[1];
    r.put_cursor(claim);
    r.command("adopt");
    r.app.evaluate().unwrap();
    r.command("verdict known");
    let v = r.body_of(r.last(EntryKind::View));
    assert_eq!(v["op"], "verdict", "{}", r.app.session.message);
    let named = v["findings"].as_array().unwrap();
    assert_eq!(named.len(), 1, "{named:?}");
}

/// A room in a supposed world, the foot saying how to leave it.
fn supposing(name: &str) -> Room {
    let mut r = Room::new(name);
    r.items(&["The flight was in 1988."]);
    r.tap(&[Key::Quasi(Quasi::Suppose)]);
    r.typ("the flight was in 1989");
    r.tap(&[Key::Enter]);
    r.tap(&[Key::Enter]);
    assert_ne!(r.app.reason.world(), "actual");
    r
}

#[test]
fn a_command_the_foot_suggests_is_a_click_that_runs_it() {
    // Catches a command named in the foot that the mouse cannot run, so
    // that leaving a world means typing it.
    let mut r = supposing("present-foot");
    let adopt = presented_at(&r, "adopt world keeps");
    assert_eq!(adopt, Some(Presentation::Command("adopt world".into())));
    click_on(&mut r, "dismiss world (F9) drops");
    assert_eq!(r.app.reason.world(), "actual");
}

#[test]
fn a_click_on_go_actual_in_the_foot_leaves_the_world_open() {
    // Catches the foot's first suggestion, the one way to keep a world
    // and leave it, not run by a click, or run so that the world closes.
    let mut r = supposing("present-foot-go");
    click_on(&mut r, "go actual leaves");
    assert_eq!(r.app.reason.world(), "actual");
    assert_eq!(r.app.notebook.worlds.open_worlds().len(), 1);
}

#[test]
fn pointing_at_a_command_in_the_foot_leaves_its_row_to_be_read() {
    // Catches the mouse documentation drawn over the row it documents.
    let mut r = supposing("present-foot-pointed");
    r.app.session.pointer = Some(r.find("dismiss world (F9) drops"));
    let lines = r.lines_at(160, 40);
    assert!(
        lines.iter().any(|l| l.contains("dismiss world (F9) drops")),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|l| l.contains("click: run dismiss world")),
        "{lines:#?}"
    );
}
