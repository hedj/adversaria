//! Commands that move along the journal's history and between worlds
//! (docs/guide.md, § 2.4, Worlds and history).

use crate::app::{App, Mode, TakeBack};
use crate::notebook::Notebook;
use crate::reason::{Contradicted, direct_conflicts};
use crate::worlds::{ACTUAL, WorldId};
use format::bodies::{Common, Redo, Retract, State, Undo, View, World};
use format::terms::{self, Term};

impl App {
    pub(crate) fn cmd_undo(&mut self, _: &[&str], _: u64) -> Result<String, String> {
        let t = self.undoable().ok_or("nothing to undo on this branch")?;
        let what = self.notebook.said_of(t);
        let common = Common::default();
        self.write(self.notebook.parent_of(t), Undo { undoes: t, common })?;
        self.read_changed();
        Ok(format!("undid entry {t}: {what}"))
    }

    /// The entry undo would undo: the last on this branch that changed
    /// content, unless it is the journal's first.
    /// A text edit and its reading are one change: undo takes back both.
    fn undoable(&self) -> Option<u64> {
        let t = self
            .notebook
            .content_tip(self.notebook.tip)
            .filter(|t| *t > 1)?;
        Some(self.notebook.read_from(t).unwrap_or(t))
    }

    pub(crate) fn cmd_redo(&mut self, _: &[&str], _: u64) -> Result<String, String> {
        let Some(&t) = self.notebook.redo.last() else {
            return Err("nothing to redo".into());
        };
        let common = Common::default();
        self.write(Some(t), Redo { redoes: t, common })?;
        self.read_changed();
        Ok(format!("redid entry {t}: {}", self.notebook.said_of(t)))
    }

    /// Ask before retracting an entry, listing what depends on it: the
    /// entry named, or, with none named, the target's own last entry that
    /// can still be retracted (an adoption, a fact or a layer of it).
    pub(crate) fn cmd_retract(&mut self, words: &[&str], _: u64) -> Result<String, String> {
        self.ask_to_take_back(words, TakeBack::Retract)
    }

    /// Ask before taking back an entry, for a command: `retract`, or
    /// `dismiss change`.
    pub(crate) fn ask_to_take_back(
        &mut self,
        words: &[&str],
        asked: TakeBack,
    ) -> Result<String, String> {
        let t = match words.is_empty() {
            true => self.targets_last().ok_or(
                "the target has nothing to retract: no adoption, fact or layer of its own",
            )?,
            false => entry_number(words)
                .ok_or("retract (entry) seq, or retract alone for the target's last")?,
        };
        let dependents = self.retractable(t)?;
        self.ask_retract(t, dependents, asked);
        Ok(String::new())
    }

    /// The target's last entry that can be retracted, by its number: what
    /// `retract` takes back by default.
    pub(crate) fn last_retractable(&self, _: u64) -> Option<String> {
        self.targets_last().map(|seq| seq.to_string())
    }

    /// The target's own last entry on this branch that can still be
    /// retracted: an adoption of its claims, a fact stated on it (not one
    /// its text was read as, which its text keeps), or a layer of its view.
    fn targets_last(&self) -> Option<u64> {
        let item = self.cursor();
        let path = self.notebook.path(self.notebook.tip);
        let own = path.iter().rev().filter(|e| self.notebook.owns(item, e));
        own.map(|e| e.seq).find(|s| self.retractable(*s).is_ok())
    }

    fn ask_retract(&mut self, target: u64, dependents: Vec<u64>, asked: TakeBack) {
        self.session.message.clear();
        self.session.mode = Mode::ConfirmRetract {
            target,
            dependents,
            asked,
        };
    }

    /// The target's text, if the memex reads it as statements: what
    /// `suppose` supposes by default.
    pub(crate) fn statement_of(&self, target: u64) -> Option<String> {
        let outline = &self.notebook.outline;
        outline.has_meaning(target).then(|| outline.text(target))
    }

    /// Suppose a statement as the Suppose key does (App::suppose_text).
    pub(crate) fn cmd_suppose(&mut self, words: &[&str], _: u64) -> Result<String, String> {
        let text = words.join(" ");
        if text.is_empty() {
            return Err("suppose (that) a statement, or a name for the world".into());
        }
        self.session.mode = self.suppose_text(text, None);
        Ok(String::new())
    }

    /// Return to the world the supposition was supposed in, as it was;
    /// the supposition stays in the journal.
    pub(crate) fn cmd_close(&mut self, _: &[&str], _: u64) -> Result<String, String> {
        let (name, parent) = self.supposed()?;
        self.leave_world(parent, World::closed)?;
        let back = self.back_in();
        Ok(format!(
            "dismissed the world “{name}”; it stays in the journal{back}"
        ))
    }

    /// Make the supposed world the one it was supposed in.
    pub(crate) fn cmd_commit(&mut self, _: &[&str], _: u64) -> Result<String, String> {
        let (name, _) = self.supposed()?;
        self.leave_world(self.notebook.tip, World::committed)?;
        Ok(match self.reason.supposition.as_ref() {
            None => format!("adopted the world “{name}”: it is now the actual world"),
            Some(s) => format!("adopted the world “{name}” into the world “{}”", s.name),
        })
    }

    /// Go to the world the last supposition of this name opened, the world
    /// shown staying open; a world adopted is in the one it was supposed in.
    pub(crate) fn go_named_world(&mut self, name: &str) -> Result<String, String> {
        let found = self.notebook.worlds.named(name);
        let (world, sprout) = found.ok_or(format!("no world is named “{name}”"))?;
        if let Some(by) = sprout.merged {
            return Err(format!(
                "the world “{name}” was adopted, by entry {by}: its changes are in the world it was supposed in"
            ));
        }
        self.go_world(world)
    }

    /// Go to a world, by a `world` view entry after its head now; the world
    /// shown stays open.
    pub(crate) fn go_world(&mut self, world: WorldId) -> Result<String, String> {
        let left = self.notebook.worlds.world_of(self.notebook.tip);
        if world == left {
            return Err(format!("already in {}", self.world_called(world)));
        }
        self.stop_interrogating();
        self.flush_text();
        let worlds = &self.notebook.worlds;
        let head = worlds.head(world).ok_or("that world has no entries")?;
        let opened = worlds.sprout(world).map_or(0, |s| s.opened);
        let gone = World::gone_to(opened, self.view_state());
        self.write(Some(head), View::World(gone))?;
        let open = match left {
            ACTUAL => String::new(),
            _ => format!("; {} stays open", self.world_called(left)),
        };
        let since = match world {
            ACTUAL => String::new(),
            _ => self.since_left(world, opened)?,
        };
        Ok(format!("in {}{open}{since}", self.world_called(world)))
    }

    /// On going back to a supposition, what changed since in the world it
    /// reads through, as it concerns it (docs/design.md § Many worlds, the
    /// model's point 3): each belief gained there that directly
    /// contradicts the supposition is set aside here, as the supposition is
    /// the more entrenched, by retractions the memex writes on its own; and
    /// changes of its own whose items were deleted there no longer apply.
    /// What it says of them.
    fn since_left(&mut self, world: WorldId, opened: u64) -> Result<String, String> {
        let theirs = |a: &App, t: u64| a.notebook.worlds.world_of(t) != world;
        let by = Common::by_the_memex();
        let (set_aside, left) = self.set_aside_conflicts(opened, &by, theirs)?;
        let places: Vec<String> = set_aside.iter().map(|t| self.fact_place(*t)).collect();
        let mut said = String::new();
        if !places.is_empty() {
            said += &format!(
                "; set aside here, changed since where it was supposed: {}",
                places.join(", ")
            );
        }
        let failed = self.notebook.replay(self.notebook.tip, None).failed;
        let own: Vec<String> = failed
            .into_iter()
            .filter(|s| self.notebook.worlds.world_of(*s) == world)
            .map(|s| format!("entry {s}"))
            .collect();
        if !own.is_empty() {
            said += &format!(
                "; no longer applies, its item deleted where it was supposed: {}",
                own.join(", ")
            );
        }
        Ok(with_left(said, &left))
    }

    /// A world as the memex names it: the actual world, or the world “X”.
    fn world_called(&self, world: WorldId) -> String {
        match self.notebook.worlds.sprout(world) {
            Some(s) => format!("the world “{}”", s.name),
            None => "the actual world".into(),
        }
    }

    /// Where leaving a world left the user, when it is not the actual one.
    fn back_in(&self) -> String {
        let sup = self.reason.supposition.as_ref();
        sup.map(|s| format!("; back in the world “{}”", s.name))
            .unwrap_or_default()
    }

    /// The open supposition's name, and the head of the world it was
    /// supposed in.
    fn supposed(&self) -> Result<(String, u64), String> {
        self.reason
            .supposition
            .as_ref()
            .map(|s| (s.name.clone(), s.parent))
            .ok_or("no supposition is open".into())
    }

    /// Write the view entry that ends a supposition, after an entry.
    fn leave_world(&mut self, parent: u64, how: fn(State) -> World) -> Result<(), String> {
        self.stop_interrogating();
        self.flush_text();
        let world = how(self.view_state());
        self.write(Some(parent), View::World(world))?;
        Ok(())
    }

    fn stop_interrogating(&mut self) {
        self.session.view.interrogate = None;
    }
}

/// An entry's sequence number, as written after retract: "entry 12"
/// (docs/concepts.md, decision 7), or as before, "12" or "#12".
pub(crate) fn entry_number(words: &[&str]) -> Option<u64> {
    let words = words.strip_prefix(&["entry"]).unwrap_or(words);
    match words {
        [n] => n.trim_start_matches('#').parse().ok(),
        _ => None,
    }
}

impl App {
    /// Sprout a world in which `fact` holds; then set aside, in that world
    /// only, each belief it directly contradicts (the supposition is
    /// entrenched over them). See `direct_conflicts` for what "directly"
    /// means; a violation it leaves is shown, for the user to resolve.
    pub(crate) fn suppose(
        &mut self,
        name: &str,
        fact: &Term,
        english: Option<String>,
    ) -> Result<String, String> {
        let f = terms::encode(fact).map_err(|e| e.0)?;
        let body = crate::keys::supposed_body(name, english, Some(f));
        let s = self.write_here(body)?;
        let (set_aside, left) = self.set_aside_conflicts(s.seq, &Common::default(), |_, _| true)?;
        self.evaluate()?;
        let places: Vec<String> = set_aside.iter().map(|t| self.fact_place(*t)).collect();
        Ok(with_left(supposed(&places), &left))
    }

    /// Retract, round by round, five at most, each belief that the fact of
    /// an entry directly contradicts and that `may` allows, each retraction
    /// with what `common` says of who wrote it: those set aside, and the
    /// violations left.
    fn set_aside_conflicts(
        &mut self,
        seq: u64,
        common: &Common,
        may: impl Fn(&App, u64) -> bool,
    ) -> Result<(Vec<u64>, Vec<String>), String> {
        let mut set_aside = Vec::new();
        let mut left = Vec::new();
        for _ in 0..5 {
            let mut targets;
            (targets, left) = self.retractable_conflicts(seq)?;
            targets.retain(|(t, _)| may(self, *t));
            if targets.is_empty() {
                break;
            }
            self.retract_all_as(&targets, common)?;
            set_aside.extend(targets.into_iter().map(|(t, _)| t));
        }
        Ok((set_aside, left))
    }

    /// After reasoning again, the beliefs that the fact of an entry directly
    /// contradicts and that can be retracted, and the violations left.
    fn retractable_conflicts(
        &mut self,
        seq: u64,
    ) -> Result<(Vec<Contradicted>, Vec<String>), String> {
        self.evaluate()?;
        let eval = self.reason.eval[0].as_ref().ok_or("no evaluation")?;
        let (mut targets, left) = direct_conflicts(&eval.constraints, seq);
        targets.retain(|(t, _)| self.retractable(*t).is_ok());
        Ok((targets, left))
    }

    /// The readings of a typed supposition. A fact written as Prolog is
    /// exact: it is its only reading, or it has none when the world holds
    /// it already. Other text is read through the world's own facts
    /// (reason::readings).
    pub(crate) fn suppose_readings(&mut self, facts: &[(u64, Term)], text: &str) -> Vec<Term> {
        let Some(typed) = self.typed_fact(text) else {
            return crate::reason::readings(facts, text);
        };
        let held = facts.iter().any(|(_, f)| *f == typed);
        if held { vec![] } else { vec![typed] }
    }

    /// The compound fact a text is, if it is written as one: a name, then
    /// its arguments in brackets. English such as "food is 900" is Prolog
    /// too (is(food, 900)), so the form is checked first.
    fn typed_fact(&mut self, text: &str) -> Option<Term> {
        let text = text.trim().trim_end_matches('.');
        let (name, _) = text.split_once('(')?;
        let named = name.starts_with(|c: char| c.is_ascii_lowercase())
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !named || !text.ends_with(')') {
            return None;
        }
        self.parse_fact(text).ok()
    }

    /// Retract each belief, naming the constraints it was contradicted
    /// under, so that a world can say which constraint each answered.
    pub(crate) fn retract_all(&mut self, targets: &[Contradicted]) -> Result<(), String> {
        self.retract_all_as(targets, &Common::default())
    }

    /// Retract each belief, as retract_all does, with what `common` says of
    /// who wrote each retraction.
    fn retract_all_as(&mut self, targets: &[Contradicted], common: &Common) -> Result<(), String> {
        for (t, constraints) in targets {
            let body = Retract {
                constraints: Some(constraints.clone()),
                common: common.clone(),
                ..Retract::of(*t)
            };
            self.write_here(body)?;
        }
        Ok(())
    }
}

/// What a supposition says it set aside, at these places.
fn supposed(places: &[String]) -> String {
    if places.is_empty() {
        return "supposed; nothing set aside".into();
    }
    format!("supposed; set aside in this world: {}", places.join(", "))
}

/// A reply, and the violations left for the user, if any are.
pub(crate) fn with_left(said: String, left: &[String]) -> String {
    if left.is_empty() {
        return said;
    }
    format!("{said}; left for you: {}", left.join(", "))
}

impl Notebook {
    /// The entry before an entry in its world's reading, which an undo of
    /// it follows: its parent; for a supposition, the head of the world it
    /// was supposed in, as that world is now.
    fn parent_of(&self, seq: u64) -> Option<u64> {
        self.entry(seq).and_then(|e| self.worlds.prior(e))
    }

    /// Whether an entry is an item's own: an adoption of its claims, a
    /// fact stated on it and not read from its text, or a layer of it.
    fn owns(&self, item: u64, e: &format::record::Entry) -> bool {
        let outline = &self.outline;
        let own = outline.states_own(item, e.seq) || outline.is_layer_of(item, e.seq);
        own || crate::actions::adopts(e, item)
    }
}
