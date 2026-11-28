//! Editing in the user's own text editor: `edit FILE [NUMBER]` writes the
//! items as a Markdown list, and each save there applies here.

mod support;

use format::record::EntryKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use support::Room;

/// A room of these items, editing the whole outline in a file of its own.
fn editing(name: &str, items: &[&str]) -> (Room, PathBuf) {
    let mut room = Room::new(name);
    room.items(items);
    let file = room.dir.with_extension("md");
    let _ = std::fs::remove_file(&file);
    room.command(&format!("edit {}", file.display()));
    (room, file)
}

/// A file saved, as an editor saves it, long enough ago to have settled.
fn save(file: &Path, text: &str) {
    std::fs::write(file, text).unwrap();
    let f = std::fs::File::options().write(true).open(file).unwrap();
    f.set_modified(SystemTime::now() - Duration::from_secs(2))
        .unwrap();
}

fn top(room: &Room) -> Vec<u64> {
    room.outline().top.clone()
}

fn texts(room: &Room) -> Vec<String> {
    let o = room.outline();
    o.in_order().iter().map(|i| o.text(*i)).collect()
}

#[test]
fn edit_writes_the_outline_as_a_list_and_a_look_with_no_save_writes_nothing() {
    // Catches the file not written, or a look at an unchanged file taken
    // for a save.
    let (mut room, file) = editing("edit-written", &["Alpha", "Beta"]);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "- Alpha\n- Beta\n");
    let before = room.entry_count();
    assert!(!room.app.check_edited());
    assert_eq!(room.entry_count(), before);
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_save_that_changes_a_text_edits_that_item_and_says_so() {
    // Catches the item replaced by a new one, which would lose its links
    // and facts, or the save not closed by its record.
    let (mut room, file) = editing("edit-text", &["Alpha", "Beta"]);
    let ids = top(&room);
    let first = room.entry_count() as u64 + 1;
    save(&file, "- Alpha\n- Beta, edited\n");
    assert!(room.app.check_edited());
    assert_eq!(top(&room), ids);
    assert_eq!(room.outline().text(ids[1]), "Beta, edited");
    assert_eq!(said(&room, &file), "1 edited");
    let saved = room.body_of(room.last(EntryKind::Edit));
    assert_eq!(
        (saved["op"].as_str(), saved["of"].as_u64()),
        (Some("saved"), Some(first))
    );
    assert_eq!(
        saved["by"], "memex",
        "the record is the memex's, not an action"
    );
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_bullet_moved_or_indented_moves_its_item() {
    // Catches a moved bullet read as a deletion and a new item.
    let (mut room, file) = editing("edit-move", &["Alpha", "Beta", "Gamma"]);
    let [a, b, g] = top(&room)[..] else { panic!() };
    save(&file, "- Gamma\n- Alpha\n  - Beta\n");
    room.app.check_edited();
    assert_eq!(top(&room), [g, a]);
    assert_eq!(room.outline().children(a), [b]);
    std::fs::remove_file(&file).unwrap();
}

/// What the memex said of the last save, without the file's name.
fn said(room: &Room, file: &Path) -> String {
    let name = file.file_name().unwrap().to_string_lossy();
    room.app
        .session
        .message
        .replace(&format!("saved {name}: "), "")
}

#[test]
fn a_bullet_gone_deletes_its_item_and_moves_no_other() {
    // Catches an item left that the file no longer holds, or the item
    // after it moved because the deleted one still stood before it.
    let (mut room, file) = editing("edit-delete", &["Alpha", "Beta", "Gamma"]);
    save(&file, "- Alpha\n- Gamma\n");
    room.app.check_edited();
    assert_eq!(texts(&room), ["Alpha", "Gamma"]);
    assert_eq!(said(&room, &file), "1 deleted");
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_new_bullet_is_a_new_item_where_it_stands() {
    // Catches a new bullet put in the wrong place, or taken for an edit
    // of an item that is still there.
    let (mut room, file) = editing("edit-add", &["Alpha", "Beta"]);
    save(&file, "- Alpha\n  - under Alpha\n- Beta\n- Delta\n");
    room.app.check_edited();
    assert_eq!(texts(&room), ["Alpha", "under Alpha", "Beta", "Delta"]);
    let a = top(&room)[0];
    assert_eq!(room.outline().children(a).len(), 1);
    assert_eq!(said(&room, &file), "2 added");
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn one_undo_takes_a_whole_save_back() {
    // Catches a save undone one entry at a time.
    let (mut room, file) = editing("edit-undo", &["Alpha", "Beta"]);
    save(&file, "- Alpha, edited\n- Gamma\n- Delta\n");
    room.app.check_edited();
    assert_eq!(texts(&room), ["Alpha, edited", "Gamma", "Delta"]);
    room.command("undo");
    assert_eq!(texts(&room), ["Alpha", "Beta"]);
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_change_here_writes_the_file_again_when_it_has_not_changed() {
    // Catches the file left behind the notebook, so the next save there
    // would seem to undo what was done here.
    let (mut room, file) = editing("edit-again", &["Alpha"]);
    room.tap(&[memex::app::Key::Enter]);
    room.typ("Beta");
    room.app.flush();
    room.app.check_edited();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "- Alpha\n- Beta\n");
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_save_after_a_change_here_opens_as_a_supposed_world() {
    // Catches the file's version applied over a change made here since,
    // which it never saw.
    let (mut room, file) = editing("edit-both", &["Alpha", "Beta"]);
    room.tap(&[memex::app::Key::Enter]);
    room.typ("Gamma");
    room.app.flush();
    save(&file, "- Alpha\n- Beta, edited\n");
    room.app.check_edited();
    let name = file.file_name().unwrap().to_string_lossy().to_string();
    assert_eq!(room.app.reason.world(), format!("edit of {name}"));
    room.command("dismiss world");
    assert_eq!(texts(&room), ["Alpha", "Beta", "Gamma"]);
    room.app.check_edited();
    let held = std::fs::read_to_string(&file).unwrap();
    assert_eq!(
        held, "- Alpha\n- Beta\n- Gamma\n",
        "dismissed: the file holds the notebook's"
    );
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn an_empty_save_applies_nothing() {
    // Catches a file an editor emptied, or wrote in part, deleting every
    // item.
    let (mut room, file) = editing("edit-empty", &["Alpha", "Beta"]);
    save(&file, "");
    room.app.check_edited();
    assert_eq!(texts(&room), ["Alpha", "Beta"]);
    assert!(
        room.app.session.message.contains("is empty"),
        "{}",
        room.app.session.message
    );
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_file_that_holds_something_else_opens_as_a_supposed_world() {
    // Catches a file the memex did not write overwritten, or applied over
    // the notebook unseen.
    let mut room = Room::new("edit-other");
    room.items(&["Alpha"]);
    let file = room.dir.with_extension("md");
    std::fs::write(&file, "- Something else\n").unwrap();
    room.command(&format!("edit {}", file.display()));
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "- Something else\n"
    );
    assert!(room.app.reason.world().starts_with("edit of "));
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_section_s_file_holds_its_branch_and_a_new_top_bullet_stays_in_it() {
    // Catches a section's file holding the rest of the outline, or a top
    // bullet added there dropped from the file when it is written again.
    let mut room = Room::new("edit-section");
    room.items(&["Alpha", "Beta"]);
    let [_, b] = top(&room)[..] else { panic!() };
    let file = room.dir.with_extension("md");
    let _ = std::fs::remove_file(&file);
    room.command(&format!("edit {} 2", file.display()));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "- Beta\n");
    save(&file, "- Beta\n- Gamma\n");
    room.app.check_edited();
    assert_eq!(texts(&room), ["Alpha", "Beta", "Gamma"]);
    let g = top(&room)[2];
    room.put_cursor(b);
    room.tap(&[memex::app::Key::Enter]);
    room.typ("after Beta");
    room.app.flush();
    room.app.check_edited();
    let held = std::fs::read_to_string(&file).unwrap();
    assert_eq!(
        held, "- Beta\n- after Beta\n- Gamma\n",
        "gamma {g} stays in the file"
    );
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_file_gone_is_no_longer_edited() {
    // Catches a file deleted in the editor left watched, or its items
    // deleted with it.
    let (mut room, file) = editing("edit-gone", &["Alpha"]);
    std::fs::remove_file(&file).unwrap();
    assert!(room.app.check_edited());
    assert!(room.app.session.message.contains("the file is gone"));
    assert_eq!(texts(&room), ["Alpha"]);
    assert!(!room.app.check_edited());
}

#[test]
fn a_text_a_save_writes_is_read_as_typed_text_is() {
    // Catches a new bullet's text, or a text changed from prose, left
    // unread, so that what it states never holds.
    let (mut room, file) = editing("edit-read", &["Alpha"]);
    save(&file, "- `box(a, 1)`\n- `box(b, 2)`\n");
    room.app.check_edited();
    room.app.idle();
    let outline = room.outline();
    for item in outline.in_order() {
        let read = outline.readings.get(&item).map(|r| r.said.len());
        assert_eq!(read, Some(1), "item {item}: {}", outline.text(item));
    }
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn one_undo_takes_a_save_back_after_the_pause_has_read_it() {
    // Catches the reading of a save's texts closing only the save's
    // record, so that undo took back the record and left the edits.
    let (mut room, file) = editing("edit-undo-read", &["Alpha", "Beta"]);
    save(&file, "- `box(a, 1)`\n- Beta\n- `box(c, 3)`\n");
    room.app.check_edited();
    room.app.idle();
    room.command("undo");
    assert_eq!(texts(&room), ["Alpha", "Beta"]);
    std::fs::remove_file(&file).unwrap();
}
