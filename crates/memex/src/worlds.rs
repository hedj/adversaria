//! Which world each entry is in, and what each world reads through to
//! (docs/design.md § Many worlds). A supposition sprouts a world from the
//! world it was supposed in, and reads through to that world as it is
//! now, so that world's later changes reach it; adopting the supposition
//! merges it there, and it then reads that world as it was when merged. A
//! supposition written after an entry that was not then its world's head
//! sprouts from that entry, and keeps the past as it stood. Every other
//! entry is in the world of the entry it follows, its parent.

use format::bodies::{Body, View};
use format::record::{Entry, EntryKind};
use std::collections::HashMap;

/// A world, by its place: the actual world is 0, and the world the nth
/// supposition opened is n.
pub type WorldId = usize;

pub const ACTUAL: WorldId = 0;

/// A world a supposition opened.
#[derive(Debug, Clone, PartialEq)]
pub struct Sprout {
    pub name: String,
    /// The suppose entry that opened it.
    pub opened: u64,
    /// The world it was supposed in.
    pub parent: WorldId,
    /// The entry that adopted it into the world it was supposed in, if
    /// one did.
    pub merged: Option<u64>,
    /// Whether it reads through to that world as it is now: it was
    /// written at that world's head. Else it sprouted from an entry.
    pub reads_through: bool,
    /// Whether it was left closed: dismissed, or its supposition undone.
    /// Going to it opens it again.
    pub closed: bool,
}

/// The worlds of a journal, its entries applied in order.
#[derive(Debug, Default, Clone)]
pub struct Worlds {
    /// The world of each entry, by its place, seq - 1.
    of: Vec<WorldId>,
    /// Each world's entries, oldest first, the actual world's first: the
    /// last written before a moment is its head at that moment.
    entries: Vec<Vec<u64>>,
    /// The supposed worlds, the nth at place n - 1.
    sprouts: Vec<Sprout>,
    /// The world each suppose entry opened, by the entry.
    opened: HashMap<u64, WorldId>,
}

impl Worlds {
    /// The worlds of these entries, applied in order.
    pub fn of_entries(entries: &[Entry]) -> Worlds {
        let mut worlds = Worlds::default();
        for e in entries {
            worlds.apply(e, Body::of(e).as_ref());
        }
        worlds
    }

    /// Apply the next entry of the journal.
    pub fn apply(&mut self, e: &Entry, body: Option<&Body>) {
        let parent = e.parent_seq().map_or(ACTUAL, |p| self.world_of(p));
        let world = match (e.kind(), body) {
            (EntryKind::Suppose, _) => self.open(e, body, parent),
            (_, Some(Body::View(View::World(w)))) if w.commit == Some(true) => {
                self.merge(e.seq, parent)
            }
            (_, Some(Body::View(View::World(w)))) if w.close == Some(true) => {
                self.set_closed(self.world_of(e.seq - 1), true);
                parent
            }
            (_, Some(Body::Undo(u))) => {
                self.set_closed(self.opened(u.undoes), true);
                parent
            }
            _ => parent,
        };
        self.set_closed(world, false);
        self.place(e.seq, world);
    }

    /// The world a suppose entry opened; the actual world for any other.
    fn opened(&self, seq: u64) -> WorldId {
        self.opened.get(&seq).copied().unwrap_or(ACTUAL)
    }

    fn set_closed(&mut self, world: WorldId, closed: bool) {
        if let Some(s) = world.checked_sub(1).and_then(|i| self.sprouts.get_mut(i)) {
            s.closed = closed;
        }
    }

    /// A new world, opened by a suppose entry in a world.
    fn open(&mut self, e: &Entry, body: Option<&Body>, parent: WorldId) -> WorldId {
        let name = match body {
            Some(Body::Suppose(s)) => s.name.clone(),
            _ => None,
        };
        let reads_through = self.read_at(parent, e.seq) == e.parent_seq();
        self.sprouts.push(Sprout {
            name: name.unwrap_or_else(|| "supposed".into()),
            opened: e.seq,
            parent,
            merged: None,
            reads_through,
            closed: false,
        });
        let world = self.sprouts.len();
        self.opened.insert(e.seq, world);
        world
    }

    /// A world adopted into the world it was supposed in, by an entry,
    /// which is in that world.
    fn merge(&mut self, seq: u64, world: WorldId) -> WorldId {
        let Some(sprout) = world.checked_sub(1).and_then(|i| self.sprouts.get_mut(i)) else {
            return world;
        };
        sprout.merged = Some(seq);
        sprout.parent
    }

    fn place(&mut self, seq: u64, world: WorldId) {
        self.of.resize(seq as usize - 1, ACTUAL);
        self.of.push(world);
        if self.entries.len() <= world {
            self.entries.resize(world + 1, vec![]);
        }
        self.entries[world].push(seq);
    }

    /// The world an entry is in.
    pub fn world_of(&self, seq: u64) -> WorldId {
        let at = (seq as usize).wrapping_sub(1);
        self.of.get(at).copied().unwrap_or(ACTUAL)
    }

    /// A supposed world, by its place; none for the actual world.
    pub fn sprout(&self, world: WorldId) -> Option<&Sprout> {
        world.checked_sub(1).and_then(|i| self.sprouts.get(i))
    }

    /// The entry before this one in its world's reading: its parent; or,
    /// for a suppose entry that reads through, the head of the world it was
    /// supposed in, as that world is now, or as it was when this world was
    /// adopted into it.
    pub fn prior(&self, e: &Entry) -> Option<u64> {
        if e.kind() != EntryKind::Suppose {
            return e.parent_seq();
        }
        let sprout = self.opened.get(&e.seq).and_then(|w| self.sprout(*w));
        let Some(sprout) = sprout.filter(|s| s.reads_through) else {
            return e.parent_seq();
        };
        self.read_at(sprout.parent, sprout.merged.unwrap_or(u64::MAX))
            .or(e.parent_seq())
    }

    /// The head of a world as it stood before an entry: the last of its
    /// own written before it; or, once the world was adopted into its
    /// parent, the parent's, as its changes are there.
    pub fn read_at(&self, world: WorldId, before: u64) -> Option<u64> {
        if let Some(s) = self
            .sprout(world)
            .filter(|s| s.merged.is_some_and(|m| m < before))
        {
            return self.read_at(s.parent, before);
        }
        let own = self.entries.get(world)?;
        let ahead = own.partition_point(|s| *s < before);
        ahead.checked_sub(1).map(|i| own[i])
    }

    /// The head of a world now.
    pub fn head(&self, world: WorldId) -> Option<u64> {
        self.read_at(world, u64::MAX)
    }

    /// A world and those it was supposed in, outermost first; the actual
    /// world is not among them.
    pub fn line(&self, world: WorldId) -> Vec<WorldId> {
        let mut line = vec![];
        let mut at = world;
        while let Some(s) = self.sprout(at) {
            line.push(at);
            at = s.parent;
        }
        line.reverse();
        line
    }

    /// The world the last supposition of this name opened.
    pub fn named(&self, name: &str) -> Option<(WorldId, &Sprout)> {
        let found = self.sprouts.iter().enumerate().rev();
        found.map(|(i, s)| (i + 1, s)).find(|(_, s)| s.name == name)
    }

    /// The worlds open: not closed, not adopted, each by its place.
    pub fn open_worlds(&self) -> Vec<WorldId> {
        let open = |(_, s): &(usize, &Sprout)| !s.closed && s.merged.is_none();
        let worlds = self.sprouts.iter().enumerate().filter(open);
        worlds.map(|(i, _)| i + 1).collect()
    }

    /// Whether a world was supposed in another, at any remove.
    pub fn descends(&self, world: WorldId, from: WorldId) -> bool {
        match from {
            ACTUAL => world != ACTUAL,
            _ => world != from && self.line(world).contains(&from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use format::record::Entry;
    use serde_json::{Value, json};

    /// An entry of a kind and a body after a parent, at its place.
    fn entry(seq: u64, parent: Option<u64>, kind: EntryKind, body: Value) -> Entry {
        let hash = "0".repeat(64);
        Entry::new(seq, parent.map(|p| (p, hash.as_str())), kind, body).unwrap()
    }

    /// The worlds of entries, each given as (parent, kind, body).
    fn worlds(given: &[(Option<u64>, EntryKind, Value)]) -> (Worlds, Vec<Entry>) {
        let entries: Vec<Entry> = given
            .iter()
            .enumerate()
            .map(|(i, (p, k, b))| entry(i as u64 + 1, *p, *k, b.clone()))
            .collect();
        (Worlds::of_entries(&entries), entries)
    }

    fn edit() -> Value {
        json!({"op": "create", "under": 0, "add": "x", "spans": [[0, 0, 1]]})
    }

    #[test]
    fn a_supposition_reads_its_world_as_that_world_is_now() {
        // Catches a supposition that reads the world it was supposed in as
        // it was when supposed: entry 5, made there later, is passed by.
        let (w, e) = worlds(&[
            (None, EntryKind::Edit, json!({"op": "init", "version": 3})),
            (Some(1), EntryKind::Edit, edit()),
            (Some(2), EntryKind::Suppose, json!({"name": "a"})),
            (Some(3), EntryKind::Edit, edit()),
            (Some(2), EntryKind::Edit, edit()),
        ]);
        assert_eq!(
            [1, 2, 3, 4, 5].map(|s| w.world_of(s)),
            [ACTUAL, ACTUAL, 1, 1, ACTUAL]
        );
        assert_eq!(w.prior(&e[2]), Some(5), "the suppose entry reads entry 5");
        assert_eq!(w.prior(&e[3]), Some(3));
        assert_eq!(w.head(ACTUAL), Some(5));
        assert_eq!(w.head(1), Some(4));
    }

    #[test]
    fn an_adopted_world_reads_its_world_as_it_was_when_adopted() {
        // Catches an adopted world that reads on past its adoption, which
        // would read its own adoption, and loop.
        let (w, e) = worlds(&[
            (None, EntryKind::Edit, json!({"op": "init", "version": 3})),
            (Some(1), EntryKind::Suppose, json!({"name": "a"})),
            (Some(2), EntryKind::Edit, edit()),
            (
                Some(3),
                EntryKind::View,
                json!({"op": "world", "commit": true}),
            ),
            (Some(4), EntryKind::Edit, edit()),
        ]);
        assert_eq!([3, 4, 5].map(|s| w.world_of(s)), [1, ACTUAL, ACTUAL]);
        assert_eq!(w.prior(&e[1]), Some(1));
        assert_eq!(w.sprout(1).unwrap().merged, Some(4));
        assert_eq!(w.head(1), Some(5), "its changes are in the actual world");
    }

    #[test]
    fn a_supposition_after_an_entry_that_was_not_its_worlds_head_keeps_the_past() {
        // Catches a supposition sprouted from an earlier entry that read
        // on to its world's head, entry 2, which it never held.
        let (w, e) = worlds(&[
            (None, EntryKind::Edit, json!({"op": "init", "version": 3})),
            (Some(1), EntryKind::Edit, edit()),
            (Some(1), EntryKind::Suppose, json!({"name": "a"})),
        ]);
        assert!(!w.sprout(1).unwrap().reads_through);
        assert_eq!(w.prior(&e[2]), Some(1));
    }

    #[test]
    fn a_world_supposed_in_a_world_has_a_line_and_descends_from_both() {
        // Catches a line that leaves out the world between, or the actual
        // world counted among the line.
        let (w, _) = worlds(&[
            (None, EntryKind::Edit, json!({"op": "init", "version": 3})),
            (Some(1), EntryKind::Suppose, json!({"name": "a"})),
            (Some(2), EntryKind::Suppose, json!({"name": "b"})),
            (Some(1), EntryKind::Suppose, json!({})),
        ]);
        assert_eq!(w.line(2), [1, 2]);
        assert!(w.descends(2, 1) && w.descends(2, ACTUAL));
        assert!(!w.descends(1, 2) && !w.descends(3, 1) && !w.descends(1, 1));
        assert_eq!(w.sprout(3).unwrap().name, "supposed");
    }
}
