//! The outline, or a section, edited in the user's own text editor.
//! `edit FILE [NUMBER]` writes it as a bullet list (crate::bullets). Each
//! save there is applied here at once, as the user's own edits, closed by
//! a `saved` record, so undo takes a save back whole. If the items changed
//! here too since the memex last wrote or read the file, the file's
//! version opens as a supposed world instead, to adopt or dismiss. When the
//! items change here and the file has not, the memex writes it again.

use crate::actions::delete;
use crate::app::{App, Spot};
use crate::bullets::{self, Bullet};
use crate::documents::{Stack, file_name_of};
use crate::outline::TOP;
use format::bodies::{Common, Create, Edit, Export, Move, Saved, Suppose, View};
use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// How long a file stays unchanged before its save is read, so that one
/// an editor writes in parts is not read half-written.
const SETTLE: Duration = Duration::from_millis(500);

/// A file the user edits in their own editor.
pub struct Edited {
    path: PathBuf,
    scope: Scope,
    /// What the file held when the memex last wrote or read it; nothing,
    /// if it held what the memex did not write.
    base: Vec<Line>,
    /// The file's time of change and size then.
    seen: Option<(SystemTime, u64)>,
    /// The journal's tip when the items were last compared with `base`.
    at: u64,
    /// Whether the editor said it saved the file (crate::lsp), so the save
    /// is read at once, not when it has settled.
    told: bool,
}

/// What a file holds: the whole outline, or the branches of some items
/// under one item.
enum Scope {
    All,
    Under { home: u64, roots: Vec<u64> },
}

/// An item as a line of a file: the item, its depth there, its text.
#[derive(Debug, Clone, PartialEq)]
struct Line {
    item: u64,
    depth: usize,
    text: String,
}

/// What a save changed, counted, and the items whose text it wrote.
#[derive(Default)]
struct Counts {
    edited: usize,
    added: usize,
    moved: usize,
    deleted: usize,
    written: Vec<u64>,
}

impl App {
    /// Edit the outline, or one section, in a file in the user's own
    /// editor: write it there, unless it holds those items already, and
    /// apply each save. A file that holds something else is read as a
    /// save made while the memex did not know it.
    pub(crate) fn cmd_edit(&mut self, words: &[&str], _: u64) -> Result<String, String> {
        let (file, section) = self.export_args(words)?;
        if file.is_empty() {
            return Err("edit (in) a file, and an item number for one section".into());
        }
        let path = PathBuf::from(file);
        let name = file_name_of(&path.to_string_lossy());
        let scope = self.scope_of(section);
        let lines = self.lines_of(&scope);
        let held = held(&path)?;
        if held.is_none() {
            write_lines(&path, &lines)?;
        }
        self.write_view(|state| {
            View::Export(Export {
                file: Some(name.clone()),
                items: Some(lines.len() as u64),
                sources: None,
                state,
                common: Common::default(),
            })
        });
        self.session.edited.retain(|e| e.path != path);
        let mut edited = Edited {
            seen: stamp_of(&path),
            path,
            scope,
            base: lines.clone(),
            at: self.notebook.tip,
            told: false,
        };
        // A file that holds something else is read now, as a save made
        // while the memex did not know it: no editor is writing it.
        let said = match held {
            Some(b) if !same(&b, &lines) => {
                edited.base = vec![];
                self.apply_save(&mut edited, &name, &b)?
            }
            _ => None,
        };
        self.session.edited.push(edited);
        Ok(said.unwrap_or(format!("editing {name}: each save there applies here")))
    }

    /// Look at each file edited: apply a save, or write the file again if
    /// its items changed here and it did not. Whether there is anything
    /// to say, which the session then says.
    pub fn check_edited(&mut self) -> bool {
        let said = self.check_all();
        if !said.is_empty() {
            self.session.message = said.join("; ");
        }
        !said.is_empty()
    }

    /// What looking at each file edited says. A file that can no longer be
    /// edited is no longer looked at.
    fn check_all(&mut self) -> Vec<String> {
        let mut edited = std::mem::take(&mut self.session.edited);
        let mut said = vec![];
        edited.retain_mut(|e| match self.check(e) {
            Ok(s) => {
                said.extend(s);
                true
            }
            Err(s) => {
                said.push(s);
                false
            }
        });
        self.session.edited = edited;
        said
    }

    /// One file edited, in the actual world only: a save in it applied,
    /// once it has settled; else the file written again if its items
    /// changed here. What it says; an error ends the editing of it.
    fn check(&mut self, e: &mut Edited) -> Result<Option<String>, String> {
        if self.reason.world() != "actual" {
            return Ok(None);
        }
        let name = file_name_of(&e.path.to_string_lossy());
        let gone = || format!("stopped editing {name}: the file is gone");
        let stamp = stamp_of(&e.path).ok_or_else(gone)?;
        if Some(stamp) != e.seen {
            if !settled(stamp.0) && !e.told {
                return Ok(None);
            }
            e.seen = Some(stamp);
            e.told = false;
            let saved = held(&e.path)?.ok_or_else(gone)?;
            return self.apply_save(e, &name, &saved);
        }
        if self.notebook.tip != e.at {
            self.write_again(e)?;
        }
        Ok(None)
    }

    /// The file written again, if its items changed here since the memex
    /// last wrote or read it.
    fn write_again(&mut self, e: &mut Edited) -> Result<(), String> {
        let now = self.lines_of(&e.scope);
        if !same_lines(&now, &e.base) {
            write_lines(&e.path, &now)?;
            e.seen = stamp_of(&e.path);
        }
        e.base = now;
        e.at = self.notebook.tip;
        Ok(())
    }

    /// A save applied: at once, if the items are as the file last had
    /// them; else in a supposed world. What it did.
    fn apply_save(
        &mut self,
        e: &mut Edited,
        name: &str,
        saved: &[Bullet],
    ) -> Result<Option<String>, String> {
        self.flush();
        let now = self.lines_of(&e.scope);
        if same(saved, &now) {
            e.base = now;
            e.at = self.notebook.tip;
            return Ok(None);
        }
        if saved.is_empty() {
            return Ok(Some(format!(
                "{name} is empty: nothing applied, its items stay"
            )));
        }
        let both = !same_lines(&now, &e.base);
        if both {
            self.write_here(Suppose {
                name: Some(format!("edit of {name}")),
                english: None,
                common: Common::default(),
            })?;
        }
        let first = self.notebook.next_seq();
        let (counts, roots) = self.write_save(&e.scope, &now, saved)?;
        self.write_here(Edit::Saved(Saved {
            file: name.to_string(),
            of: first,
            common: Common::by_the_memex(),
        }))?;
        if let Scope::Under { roots: r, .. } = &mut e.scope {
            *r = roots;
        }
        e.base = self.lines_of(&e.scope);
        e.at = self.notebook.tip;
        // Read as typed text is, from the save's first entry, so that undo
        // takes the save and its readings back together.
        for &item in &counts.written {
            self.will_read(item, first);
        }
        Ok(Some(match both {
            true => format!(
                "{name} and the notebook both changed: the file's version is in the supposed world “edit of {name}”; adopt world keeps it, dismiss world drops it"
            ),
            false => format!("saved {name}: {}", counts.said()),
        }))
    }

    /// A save's changes written, in the file's order: an item a bullet
    /// keeps moved where the bullet is, if it is elsewhere, and its text
    /// changed, if it differs; a new bullet a new item; and the items no
    /// bullet keeps deleted, those under a kept one after it is moved out.
    /// What it changed, and the items at the file's top level.
    fn write_save(
        &mut self,
        scope: &Scope,
        now: &[Line],
        saved: &[Bullet],
    ) -> Result<(Counts, Vec<u64>), String> {
        let (kept, dropped) = plan(now, saved);
        let (home, before) = self.place_of(scope, now);
        self.write_deleted(&dropped)?;
        let mut stack = Stack::at(home, before);
        let mut counts = Counts::default();
        let mut roots = vec![];
        for (b, keep) in saved.iter().zip(kept) {
            let spot = stack.spot(b.depth);
            let id = match keep {
                Some(id) => self.write_kept_item(id, b, spot, &mut counts)?,
                None => self.write_added(b, spot, &mut counts)?,
            };
            if b.depth == 0 {
                roots.push(id);
            }
            stack.push(b.depth, id);
        }
        self.write_deleted(&dropped)?;
        let outline = &self.notebook.outline;
        counts.deleted = dropped.iter().filter(|o| !outline.contains(**o)).count();
        Ok((counts, roots))
    }

    /// An item a bullet keeps, moved to the bullet's place and given its
    /// text, as needed.
    fn write_kept_item(
        &mut self,
        id: u64,
        b: &Bullet,
        spot: Spot,
        counts: &mut Counts,
    ) -> Result<u64, String> {
        let outline = &self.notebook.outline;
        let place = (outline.parent_or_top(id), outline.before(id));
        if place != (spot.under, spot.after) {
            self.write_here(Edit::Move(Move {
                item: id,
                under: spot.under,
                after: spot.after,
                common: Common::default(),
            }))?;
            counts.moved += 1;
        }
        if self.notebook.outline.text(id) != b.text {
            let text: Vec<char> = b.text.chars().collect();
            self.write_text(id, &text)?;
            counts.edited += 1;
            counts.written.push(id);
        }
        Ok(id)
    }

    /// A new bullet, as a new item of the user's own where it is.
    fn write_added(&mut self, b: &Bullet, spot: Spot, counts: &mut Counts) -> Result<u64, String> {
        let n = b.text.chars().count() as u64;
        let spans = if n == 0 { vec![] } else { vec![[0, 0, n]] };
        let e = self.write_here(Edit::Create(Create {
            under: spot.under,
            after: spot.after,
            add: b.text.clone(),
            spans,
            style: None,
            import: None,
            common: Common::default(),
        }))?;
        counts.added += 1;
        counts.written.push(e.seq);
        Ok(e.seq)
    }

    /// Delete each item dropped whose whole branch is dropped: one that
    /// still holds a kept item waits until that is moved out.
    fn write_deleted(&mut self, dropped: &[u64]) -> Result<(), String> {
        let all: HashSet<u64> = dropped.iter().copied().collect();
        for &o in dropped {
            let outline = &self.notebook.outline;
            if outline.contains(o) && outline.branch_within(o, &all) {
                self.write_here(delete(o))?;
            }
        }
        Ok(())
    }

    /// What a file of a section holds: the section's branch, under its
    /// parent; of no section, the whole outline.
    fn scope_of(&self, section: Option<u64>) -> Scope {
        match section {
            Some(root) => Scope::Under {
                home: self.notebook.outline.parent_or_top(root),
                roots: vec![root],
            },
            None => Scope::All,
        }
    }

    /// Where a file's top-level items go: under the parent of its first
    /// item, after the item before it; of the whole outline, at its top.
    fn place_of(&self, scope: &Scope, now: &[Line]) -> (u64, Option<u64>) {
        let Scope::Under { home, .. } = scope else {
            return (TOP, None);
        };
        let outline = &self.notebook.outline;
        match now.first() {
            Some(l) => (outline.parent_or_top(l.item), outline.before(l.item)),
            None => (*home, None),
        }
    }

    /// The items a file holds, in order, each at its depth under its top
    /// item, once.
    fn lines_of(&self, scope: &Scope) -> Vec<Line> {
        let outline = &self.notebook.outline;
        let roots: Vec<u64> = match scope {
            Scope::All => outline.top.clone(),
            Scope::Under { roots, .. } => self.run_of(roots),
        };
        let mut seen = HashSet::new();
        let mut lines = vec![];
        for root in roots {
            let base = outline.depth_of(root);
            for item in outline.branch(root) {
                if seen.insert(item) {
                    let depth = outline.depth_of(item) - base;
                    let text = outline.text(item);
                    lines.push(Line { item, depth, text });
                }
            }
        }
        lines
    }
}

impl App {
    /// The editor said it saved a file: if the memex edits it, its save
    /// is read now. Whether it does.
    pub(crate) fn told_saved(&mut self, path: &Path) -> bool {
        let edited = self
            .session
            .edited
            .iter_mut()
            .find(|e| same_file(&e.path, path));
        edited.map(|e| e.told = true).is_some()
    }

    /// The bullets of a text an editor holds of a file the memex edits,
    /// each with the item it keeps, matched as a save would be; none, if
    /// the memex does not edit that file.
    pub(crate) fn edited_items(
        &self,
        path: &Path,
        text: &str,
    ) -> Option<Vec<(Bullet, Option<u64>)>> {
        let e = self
            .session
            .edited
            .iter()
            .find(|e| same_file(&e.path, path))?;
        let saved = bullets::read(text);
        let (kept, _) = plan(&self.lines_of(&e.scope), &saved);
        Some(saved.into_iter().zip(kept).collect())
    }

    /// A file's top-level items as they stand: the siblings from the first
    /// of them to the last, so an item added here between them is the
    /// file's too; those still there, if they are siblings no longer.
    fn run_of(&self, roots: &[u64]) -> Vec<u64> {
        let outline = &self.notebook.outline;
        let alive: Vec<u64> = roots
            .iter()
            .copied()
            .filter(|r| outline.contains(*r))
            .collect();
        let Some(&first) = alive.first() else {
            return alive;
        };
        let siblings = outline.siblings(first);
        let at = |r: &u64| siblings.iter().position(|s| s == r);
        let Some(places) = alive.iter().map(at).collect::<Option<Vec<usize>>>() else {
            return alive;
        };
        match (places.iter().min(), places.iter().max()) {
            (Some(&lo), Some(&hi)) => siblings[lo..=hi].to_vec(),
            _ => alive,
        }
    }
}

impl Counts {
    /// What a save changed, in words.
    fn said(&self) -> String {
        let parts = [
            (self.edited, "edited"),
            (self.added, "added"),
            (self.moved, "moved"),
            (self.deleted, "deleted"),
        ];
        let said: Vec<String> = parts
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, what)| format!("{n} {what}"))
            .collect();
        match said.is_empty() {
            true => "nothing changed".into(),
            false => said.join(", "),
        }
    }
}

/// The item each bullet of a save keeps, if any, and the items none keeps.
/// First, texts alike in the same order; then a text alike out of order,
/// which is a move; then the rest, each a text changed in its place.
fn plan(now: &[Line], saved: &[Bullet]) -> (Vec<Option<u64>>, Vec<u64>) {
    let old: Vec<&str> = now.iter().map(|l| l.text.as_str()).collect();
    let new: Vec<&str> = saved.iter().map(|b| b.text.as_str()).collect();
    let mut kept: Vec<Option<usize>> = vec![None; new.len()];
    let mut used = vec![false; old.len()];
    for (o, n) in crate::docs::align(&old, &new) {
        kept[n] = Some(o);
        used[o] = true;
    }
    for n in 0..new.len() {
        let alike = (0..old.len()).find(|&o| kept[n].is_none() && !used[o] && old[o] == new[n]);
        if let Some(o) = alike {
            kept[n] = Some(o);
            used[o] = true;
        }
    }
    pair_in_place(&mut kept, &mut used);
    let items = kept.iter().map(|k| k.map(|o| now[o].item)).collect();
    let dropped = (0..old.len()).filter(|&o| !used[o]).map(|o| now[o].item);
    (items, dropped.collect())
}

/// Each run of bullets that keep no item, paired in order with the items
/// none keeps that stood where the run stands: after the item kept just
/// before it, and before the first item after that one which a bullet
/// after the run keeps. An item moved to an earlier place bounds nothing.
fn pair_in_place(kept: &mut [Option<usize>], used: &mut [bool]) {
    let mut n = 0;
    while n < kept.len() {
        if kept[n].is_some() {
            n += 1;
            continue;
        }
        let start = n;
        while n < kept.len() && kept[n].is_none() {
            n += 1;
        }
        let lo = start
            .checked_sub(1)
            .and_then(|p| kept[p])
            .map_or(0, |o| o + 1);
        let later = kept[n..].iter().flatten().filter(|&&o| o >= lo);
        let hi = later.min().copied().unwrap_or(used.len());
        let olds: Vec<usize> = (lo..hi).filter(|&o| !used[o]).collect();
        for (k, o) in (start..n).zip(olds) {
            kept[k] = Some(o);
            used[o] = true;
        }
    }
}

/// Whether two paths name one file: the same path, or the same file once
/// each is resolved.
fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}

/// Whether bullets hold the items' texts at their depths.
fn same(saved: &[Bullet], lines: &[Line]) -> bool {
    saved.len() == lines.len()
        && saved
            .iter()
            .zip(lines)
            .all(|(b, l)| b.depth == l.depth && b.text == l.text)
}

/// Whether two lists of items have the same texts at the same depths.
fn same_lines(a: &[Line], b: &[Line]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.depth == y.depth && x.text == y.text)
}

/// What a file holds, as bullets; nothing, if there is no file.
fn held(path: &Path) -> Result<Option<Vec<Bullet>>, String> {
    let name = file_name_of(&path.to_string_lossy());
    match std::fs::read(path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => Ok(Some(bullets::read(&text))),
            Err(_) => Err(format!("{name} is not UTF-8 text")),
        },
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot read {name}: {e}")),
    }
}

/// Write items to a file as bullets.
fn write_lines(path: &Path, lines: &[Line]) -> Result<(), String> {
    let items: Vec<(usize, &str)> = lines.iter().map(|l| (l.depth, l.text.as_str())).collect();
    std::fs::write(path, bullets::write(&items)).map_err(|e| {
        let name = file_name_of(&path.to_string_lossy());
        format!("cannot write {name}: {e}")
    })
}

/// A file's time of change and size, if it is there.
fn stamp_of(path: &Path) -> Option<(SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

/// Whether a file changed at this time has stayed unchanged long enough
/// to read; a time to come, as a clock set wrong gives, is long enough.
fn settled(changed: SystemTime) -> bool {
    SystemTime::now()
        .duration_since(changed)
        .map_or(true, |d| d >= SETTLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(item: u64, depth: usize, text: &str) -> Line {
        let text = text.to_string();
        Line { item, depth, text }
    }

    fn bullet(depth: usize, text: &str) -> Bullet {
        let (text, lines) = (text.to_string(), (0, 0));
        Bullet { depth, text, lines }
    }

    fn kept(now: &[Line], saved: &[&str]) -> Vec<Option<u64>> {
        let saved: Vec<Bullet> = saved.iter().map(|t| bullet(0, t)).collect();
        plan(now, &saved).0
    }

    #[test]
    fn a_save_keeps_each_item_whose_bullet_moved_or_changed() {
        // Catches a moved bullet read as a deletion and a new item, which
        // would lose the item's links and facts, or a changed text
        // paired with the wrong item, whichever texts the alignment keeps
        // in order when two choices are as long.
        let now = [
            line(1, 0, "A"),
            line(2, 0, "B"),
            line(3, 0, "C"),
            line(4, 0, "D"),
        ];
        let both = [Some(3), Some(1), Some(2), Some(4)];
        assert_eq!(kept(&now, &["C", "A", "B, changed", "E"]), both);
        assert_eq!(kept(&now, &["C", "A", "B2", "D"]), both);
        assert_eq!(
            kept(&now, &["A", "B2", "C", "D"]),
            [Some(1), Some(2), Some(3), Some(4)]
        );
        assert_eq!(
            kept(&now, &["D", "C", "B", "A"]),
            [Some(4), Some(3), Some(2), Some(1)]
        );
    }

    #[test]
    fn what_no_bullet_keeps_is_dropped_and_a_new_text_is_new() {
        // Catches an item kept with no bullet, or a new bullet given an
        // item that was not there.
        let now = [line(1, 0, "A"), line(2, 1, "B")];
        let (kept, dropped) = plan(&now, &[bullet(0, "A")]);
        assert_eq!((kept, dropped), (vec![Some(1)], vec![2]));
        let (kept, dropped) = plan(&[], &[bullet(0, "new")]);
        assert_eq!((kept, dropped), (vec![None], vec![]));
    }
}
