# Adversaria: working design

11 November 2026. Exported from the living Claude Doc of the design.

## 1. Purpose

The project is named **Adversaria**, after the notebooks in which scholars kept their observations, excerpts and drafts. A web search found no clashing software (a search cannot prove absence; no trademark registry was searched). Its prototype moves to a repository of its own; this document still calls the system “the memex” where it describes its design.

The memex is a cognitive augment for its one user, in the sense of Bush's memex (1945) and Engelbart's NLS (1968). It holds the user's own material, links it, finds it fast and shows it many ways. Reasoning over it in English comes later, through the translator in [Complex Koopman Reservoir: a local English–Prolog translator](https://claude.ai/artifact/K7iZLMRqHUyunZdX6wSyLS).

This is a working document, kept alongside the design conversation. Figures are estimates unless marked as measured; history is recalled from memory unless a source is linked.

The design does not depend on a platform. Its prototype runs on a PC: a program written in Rust with a window of its own, SWI-Prolog as its reasoning engine in a child process, split at the query protocol, and a separate sealer process that dates and signs journal entries (see The PC prototype). Hardware that might run the memex is out of scope here.

### A user story

A morning's work on an essay about how Buran's flight software was reviewed. The screens are mock-ups, not software. The flight dates are real; the talk notes, sources 7 and 9, and the counts of actions are invented for the story.

#### 1. Finding your place: Leap

You hold Leap and type “dra”. Three matches appear as you type, with the guide line beneath. You release Leap and land on the DRAKON section; nothing was opened, saved or chosen from a menu. The right pane shows the selected item's links: what it supports, what cites it, and where it is transcluded.

![Mock-up: Leap held, “dra” typed, three matches listed above the guide line](design/s1.png)

#### 2. The memex notices a conflict: a constraint

You record a claim from a conference talk, attributed to its speaker: “the 1989 flight was the only one”. It is a claim, not a belief of yours, so the memex reports a disagreement between sources, not a broken fact: your source says 1988, the talk says 1989, and both items get a highlighted mark naming the other. The right pane shows the rule, a Prolog denial, the disagreement, and what depends on the date. A fading hint suggests trying the other date with Suppose.

![Mock-up: two items highlighted by the constraint one date per event, with the rule and its violation in the right pane](design/s2.png)

#### 3. Trying the other date: Suppose, and “do you mean?”

You hold Suppose and type “the flight was in 1989”. The translator restates it in controlled English, “Suppose that the date of Buran's flight is 1989”, and you press Enter. A second world opens beside the actual one, joined line by line. In it, the derived sentence changes from “a year” to “two years” after Energia's first launch, the timeline's point moves, and the constraint has no violation, because your source's date is retracted there. Your actual world is untouched. You decide the talk notes were wrong, and close the supposition.

![Mock-up: the actual world and the supposed world side by side, with the restatement in the guide line](design/s3.png)

#### 4. Building the argument: a diagram, Command, and where the work went

You switch the section to an argument map. The thesis and its supports run straight down one vertical; objections sit to the right in a notched shape, and sources are rounded. One objection is highlighted: it cites no source. You hold Command and type “link 3.2 source 9”; the noise word “(to)” fills itself in, and on release the edge appears without moving a pinned node. On the right, the journal's count of today's 482 actions shows searching as the largest share, mostly for dates: Licklider's point, measured on your own work.

![Mock-up: an argument map with the main path on one vertical, and the journal's count of actions by kind](design/s4.png)

### Glossary

| Term | Meaning |
| --- | --- |
| Journal | the append-only record of every change; described below |
| Sealer | a separate process that dates and signs each journal entry, and alone holds the private key; described under The journal |
| World | a branch of the journal's undo tree, after VPRI's Worlds: it reads through to its parent and keeps its own changes, so suppositions, undone work and versions do not disturb the original; Suppose names one |
| Quasimode | a state kept only while a key is held, after Raskin; described under The outline model |
| Controlled English | a subset of English with one meaning per sentence; here ACE |
| ACE | Attempto Controlled English, a controlled English that its parser turns into logic |
| APE | the Attempto Parsing Engine: parses ACE and restates a parse in ACE |
| s(CASP) | a Prolog-based reasoner used here for counterfactual questions |
| Predictive editor | an editor that offers only the words the grammar accepts next |
| Mechanism IDs | N (NLS/Augment), X (Xanadu), J (notebooks), L (live simulation); listed under Mechanisms considered |

### Features

The core is a store of items with permanent addresses, typed links and named trails through them, fast search, views, and an append-only journal of every change. NLS had the addresses and the journal, and Bush's memex had the trails. Priorities 1–4 order the work.

| Feature | From | What it needs | Priority |
| --- | --- | --- | --- |
| Items with permanent addresses, down to a paragraph or statement | NLS: every statement had an address | addresses in the append-only journal, which never change (adopted: X3, N2) | 1 |
| An append-only journal of every change, which can be cited | NLS's Journal | each edit a committed world (Worlds); entries ordered by sequence number, and dated and signed by the sealer | 1 |
| Typed links from any item or span to any other | Bush's associative linking; NLS links | a plain link table (from, to, type), also held as Prolog facts (`supports(A, B)`, `cites(A, B)`), so Prolog can follow them | 1 |
| Search by words and by structure | NLS content filters | an inverted index over text and the link table, answering within the 0.1 s limit (L6); Prolog over links | 1 |
| Views: the same structure as outline, levels or filtered | NLS view specs | views as queries over the store, rendered without copying; content filters in Prolog | 2 |
| Several panes side by side | Bush's twin screens; NLS windows | two or more views at once, for comparing and linking | 2 |
| Named trails: ordered paths through items | Bush: trails named, recalled and copied for a colleague | a trail is a named list of links | 2 |
| Annotation: marginal notes attached to a span | Bush's marginal notes; NLS comments | anchors to character ranges that survive edits | 2 |
| Sharing trails | Bush | exported as a signed bundle (see Signed entries and exchanging journals) | 3 |
| Capture beyond typing | Bush: dictation and a camera | import of files and pages from the network; mail, calendars and web pages as well (see Mail, calendars and the web) | 3 |
| An interface for a trained user | Engelbart's chord keyset | keyboard commands and typed controlled English, with the predictive editor to teach it | 3 |
| Reasoning over the store | beyond Bush and Engelbart | items and links as facts, so "what if" and "do you mean?" work on the user's own knowledge | 4 |

### Decisions and open questions

#### Decisions

##### Project and process

| Decision | Reason |
| --- | --- |
| License the project under GPL-3.0 | the author's decision (12 November 2026); Clex is GPL-3.0 and APE LGPL-3.0, so both can ship with it |
| The prototype is a program in Rust with SWI-Prolog as a child process, joined by the query protocol over a pipe; no web interface | the author's decision (12 November 2026), replacing the browser client and the websocket chosen earlier that day; SWI-Prolog keeps the reasoning, since the milestone 0 spikes showed its incremental tabling does the dataflow engine's work |
| All of the project's own code outside Prolog is Rust, the reference checker included | the author's decision (12 November 2026); one language. The cost, noted when it was chosen: the checker no longer comes from an independent implementation of the format |
| The memex runs in a window of its own (winit, egui, wgpu) on X11 and Wayland, not in a terminal | the author's decision (17 November 2026), reversing that of 12 November, which required a terminal with kitty's keyboard and graphics protocols; a standard UI library needs no particular terminal, and winit reports key releases, so quasimodes stay true. ratatui still lays the screen out, in cells held in memory, which egui paints |
| Stage A starts from Wikidata subset D, the pocket base | the author's decision (12 November 2026); small enough to build and load quickly while the suggestions are tested |
| Name the project Adversaria, with the prototype in a repository of its own | the author's decision; “memex” is taken |
| Imported content is a claim, never a fact; adopting and interrogating a claim take one click or key. The PC prototype is the version for others; purges keep the chain checkable; mail, calendars and the web are imported; quasimodes can be latched and a command palette offers every command; trails and maps export as read-only HTML | the author's decisions, after an outside review of the design's fit for general knowledge workers |
| Count the user's actions by kind from the journal; run constraints as dataflow nodes whose values are their violations | the author's decision, after Licklider's "Man-Computer Symbiosis" (1960): measure where the work goes, and let the machine expose flaws during formulation |
| Build the memex as a PC prototype, split at the query protocol | the author's decision; the memex is in use early, and each half can be replaced on its own. Its form, first a browser client, was then a terminal program in Rust, and is now a program in Rust with a window of its own (above) |
| Adopt J5: workspaces as items in the journal | a layout is just another view of the store, so the journal keeps it with no Save |
| What reasoning shows is journaled as `view` entries (`observed`, `offer`), so the measures report reads the journal alone | made when milestone 7 was built (12 November 2026), after § The journal, rule 6 |
| From version 3, the journal records what reasoning found after an action, not what the screen drew: each suggestion made, in its words, and the findings, with no view | the author's decision, 26 November 2026, after a design review found that drawing wrote the journal: the record is of the language suggested and adopted, not of screens; an offer of version 2 counted only suggestions drawn |
| From version 3, entry 1 names the journal's version; a reader refuses a header that disagrees with it, or an entry 1 that names none, and entry 1 is not purged | the author's decision, 26 November 2026, over a rule that refused only a disagreement and so left a journal whose entry 1 named nothing open to a changed header: an acceptance test found that a header changed from 3 to 2 still checked, as the seals sign the entries and not the header |

##### The record

| Decision | Reason |
| --- | --- |
| Numbers in hashed records are JSON numbers, serialised by RFC 8785 in full, not decimal strings | the author's decision (12 November 2026), declining the plan's proposal; the format stays plain JSON, and the server and the checker must both implement RFC 8785's number rules, under test |
| In journal terms, a float is written `{"float": text}` with one canonical text | the author's decision (12 November 2026); RFC 8785 writes 1.0 and 1 alike, so without a tag a float would come back from the journal as an integer |
| The memex normalises text to Unicode NFC before writing it, and refuses an object whose keys become equal once normalised | the author's decision (12 November 2026); the format requires NFC, and normalising spares the user an error for text that looks the same |
| The interface replays from the journal: every change of state goes through applying an entry, live and in replay; navigation is journaled as `view` entries | made when milestone 3 was built (12 November 2026); the plan requires replay to reproduce the screen, and Licklider's count of searching and following links needs those actions recorded |
| Journal bodies carry facts as `"facts"`; a retract names its target; a world's store is its path's facts less those retracted | made precise when milestone 2 was built (12 November 2026), so that facts replay from the journal |
| Format version 1, revised again 17 November 2026: a supposition entry whose name, a sentence of ACE, was mended in Suppose from free English records that free English in `"english"`: a confirmed pair, which the memory of confirmed pairs reads (`docs/translator.md`). The version stays 1: the field is optional and a reader ignores fields it does not know | the author's choice (17 November 2026) of pairs of free English and ACE, as the design's conversational loop logs them, over pairs of text and fact, which the journal already held but which hold no ACE |
| Format version 1, revised 17 November 2026: a retraction that Suppose or `set` writes records, in `"constraints"`, the constraints its target was directly contradicted under. The version stays 1: the field is optional, a reader ignores fields it does not know (§ The journal format), and a retraction without it is one whose reason was not recorded | the author's decision (17 November 2026). The worlds view named every fact set aside on every constraint line, since nothing recorded which constraint each answered; a new header version would have made older builds refuse journals they read correctly |
| Format version 3, revised 28 November 2026: edit `{"op":"saved","file":f,"of":e,"by":"memex"}` closes a save of file f, edited in the user's own editor, which began at entry e, so that one undo takes the save back; the file is named without its directory. The record is the memex's own, as a relink is; the save's edits are the user's writing, and the measures report counts saves apart, since what the user searched or navigated in that editor is not recorded. The version stays 3, as relink, make and split were added to version 1: a build from before it leaves the record out, and says so on opening, but applies each edit of the save | the author's choice (28 November 2026), over a version 4 with a migration, which would write every entry again, change every hash and need the journal sealed again, and over no record, with which undo would take a save back one entry at a time |
| Format version 1 is fixed in detail: seals name the entry's hash `entry_hash`; an entry's hash leaves out its body, which `body_hash` stands for; one root per journal; purge bodies, key records and the key file as § The journal format states | made precise when milestone 1 was built (12 November 2026); the design named two fields of a seal `hash`, and left the rest open |
| Format version 2 (24 November 2026): the journal's header declares what its entries mean as well as how they are written; the memex migrates a journal of version 1 on opening, into a new file, and keeps the old one with its seals in `v1/`; seals and keys stay at version 1 | the author's decision: one declaration in the header, not one in each session's start entry; the seals sign each entry's hash, so a migration that rewrote the file in place would leave seals that no longer verify |
| Entries are signed by the sealer with the author's key; journals are exchanged as verified bundles that arrive as worlds | the author's decision; collaborators share the record itself, with authorship kept, and no state is shared while they edit |
| The journal's format is open: JSON Lines with canonical JSON (RFC 8785) hashed by SHA-256, a separate log of seals (dates and signatures) by the sealer, and blobs named by their hashes | the author's decision; a scientific record must outlive the tools that made it |
| The sealer alone writes the dates and signatures and alone holds the key; the memex reads the dates | the author's decision; the record is dated and signed by a process the memex cannot impersonate, and reading the dates lets the memex show them and answer questions by date |
| Journal entries are hash-chained and dated by the sealer | the author's decision; a scientific record must be unaltered and dated |
| Retract, don't rewind: an earlier decision is reversed by a new entry on the current branch; branches come only from Suppose and from undoing then editing | the author's decision, after the literature on selective undo; it keeps most work on one branch and adds no concept, since retracting generalises unadopting |
| A history pane shows the undo tree over the journal | the author's decision; the user tracks, searches and reverses decisions, adoptions above all |
| Undo and redo form a tree over the journal; adoptions of suggestions are marked and searchable | the author's decision; it limits the risk of adopting without checking, and keeps the user's decisions traceable and searchable |
| Adopt the mechanisms an append-only journal gives almost free: X3, X4, N2, N8, J4 | one rule (nothing overwritten) yields all five |

##### Reasoning

| Decision | Reason |
| --- | --- |
| Die on a garbled message header, at either end; no restart | the author's decision (12 November 2026); a stream out of step cannot be trusted again |
| Constraints are matched against beliefs and claims together; a solution resting on a claim is a disagreement, shown dimmed, apart from violations | made when milestone 4 was built (12 November 2026), as § Claims and beliefs asks |
| A supposition sets aside, in its world only, the beliefs that break a constraint together with it | made when milestone 4 was built; the supposition is the more entrenched, after the translator document's revision loop |
| Revised: it sets aside only beliefs it directly contradicts (a violation resting on it and one other belief); other violations are left and named | the author's decision (12 November 2026). Supposing food is 900 in a budget set aside income and rent too, because with food they broke "spending within income"; every formula then had no answer, and commit removed them. A violation with one other belief has one repair; with more, the choice belongs to the user |
| Without APE, Suppose reads English through the world's own facts and offers readings to choose with Tab | made when milestone 4 was built; the plan makes APE's restatement optional here |
| Wikidata's statements are claims read through adopted links (`same_as`) and property mappings (`wd_property`); the subset is a blob imported with its provenance | made when milestone 5 was built (12 November 2026), as § Claims and beliefs asks |
| Suggestions are ranked by a score from their evidence; a suggestion is known, for dismissal, by what it proposes and its evidence, and, for its place in the pane, by what it proposes alone | made when milestone 5 was built; a dismissed suggestion returns only if its evidence changes, and one never moves under the pointer as its evidence grows |
| Results arrive as an exchange file with W3C PROV provenance and input hashes, written by a Python helper; values are claims of the analysis | made when milestone 6 was built, as § Importing results asks |
| Query protocol version 1: big-endian words, tags and message types numbered, BLOBs typed by their first byte, ATOM\_IS naming atoms, answers as one term per variable, DONE with a status; queries as SWI-Prolog engines | made precise when milestone 2 was built (12 November 2026); the design left these open, and ATOM\_IS could not name an atom the server introduced |
| Measure the falsifiability of formal claims: compatible, independent, refutable, characteristic number, needed premises, comparative strength, immunisation; relative to a declared observation vocabulary | the author's decision; Popper's measures, carried from Lean to Prolog through s(CASP)'s abduction |
| Test claims by the cheapest check that could refute them: quote, source, provenance, weakest link, open parameters, independence, gaps shown, planted faults | the author's decision, adopting what transfers from the Popper project's judges of paper claims |
| Support uncertainty: intervals, the GUM's propagation, Monte Carlo, weighted worlds and fuzzy degrees, kept apart and chosen by one rule | the author's decision; a measured value without its uncertainty is half a fact |
| The model suggests references, chosen only from works in the store | the author's decision; finding sources is clerical work, and choosing among existing works rules out invented references |
| References are facts: a source is an item described by Wikidata's properties; import from BibTeX and CSL-JSON, export to CSL-JSON | the author's decision; no separate reference manager, and questions about sources become queries and constraints |
| Import results from analysis tools as facts with provenance | the author's decision; the memex sits beside the scientist's analysis tools, not in their place |
| A world is a branch of the undo tree; Suppose names one | the author's decision: undoing is a decision too, so one concept of alternative state serves both |
| Reasoning over the worlds shown runs in a thread of its own, with engines of its own: a key is handled and drawn at once, within 0.1 s, and its findings follow, within 1 s, the limit for a query (L6); until they come the top bar says `reasoning…`, and the findings shown are of the place before. A command that needs findings at once still reasons in place. Reasoning is then to be made incremental, so that findings come sooner and scale further | the author's decision (1 December 2026), of both, in that order, after the timing test was made to press a key that changes a fact a rule reads (034a1d4) and failed: such a key took 176-263 ms, and reasoning after it 115-129 ms, against a limit it would have to fit in about 25 ms. It replaces the rule of 24 November 2026 that reasoning stays on the key's path (docs/log.md, Keys within 0.1 s) |
| `check english` asks Claude, through the Messages API, to rewrite an item's text that did not read into the notebook's English; each rewrite is read before it is offered as the item's mend | the author's decision (2 December 2026): the translator was planned to meet the main risk, that the user will not write facts; Claude stands in for it, on request (§ Claude's rewrites) |
| A fact may hold at a time, `holds_at(F, T)` beside F; a constraint that a thing has one value holds at each time; the reader reads time phrases and the simple past; a rule, and every body the reasoner proves, holds at each time | the author's decision (2 December 2026): not every fact is eternal; some are about a point in time (§ Time) |
| A supposition reads through to the world it was supposed in, as that world is now, and keeps its own changes; a branch sprouted from an entry keeps the past as it stood; an edit lands in the world it was made in; the journal stays at version 3, revised; facts that relate worlds come later | the author's decisions (30 November 2026) on § Many worlds, which keeps every requirement made of worlds before and adds five |
| The model runs all the time and offers a pane of suggestions, adopted by a click and taken back by `retract` | the author's decision; adoption is a journal entry, so undo, worlds and dataflow apply unchanged |
| The translator's model also suggests facts, rules and constraints for the user to accept | the author's decision; the main risk is that the user will not write facts and constraints, and Wikidata covers only the public world |
| Adopt the query protocol: terms as 32-bit tagged cells in prefix order, answers on demand, a reserved field in the header | the author's decision; one decoding loop on each side instead of a term reader and writer |
| Adopt L6: response-time limits of 0.1 s, 1 s and 10 s on the dataflow graph | live interaction depends on them |
| Adopt dataflow over the journal, merging L1–L5 | five candidates are one mechanism seen from different sides |
| "Do you mean?" starts without a model: predictive editor, repair hints, memory of pairs | they teach the controlled English, and cost almost nothing |
| The translator's model is a late fallback | its value depends on how much free English the cheaper methods miss |
| The translator is English ↔ Prolog only | the memex's facts, rules and queries are Prolog |
| "What if" works by counterfactual revision in Worlds, with s(CASP) run with `--forall=sasp` | its default algorithm has an open bug, s(CASP) issue #13 (github.com/SWI-Prolog/sCASP/issues/13), reproduced in the translator document's trial |
| The outline is offered to goals as item_text/2 and item_under/2, not stored as facts | a diagram of the user's own notes needs them; computed from the outline, they stay out of the stated facts that Suppose reads |
| Rules are refused if recursive | the reasoner proves rules by plain recursion, which would not end; tabling them is left open |

##### Interface

| Decision | Reason |
| --- | --- |
| An item whose preceding sibling is gone is placed first; only a missing parent makes an edit fail | made when milestone 3 was built; otherwise retracting an item would also remove unrelated items written after it |
| Documents map onto the outline by style, with Markdown for inline content; losses are counted by kind and kept in the import entry; a re-import is a world of changes | made when milestone 6 was built (12 November 2026), as § Documents in and out asks |
| Import and export of documents are a primary feature, through Pandoc's document tree; re-import is A/B comparison | the author's decision; a scientist's work arrives and leaves as documents |
| The interface supports A/B comparison of worlds: juxtaposed, superposed, and as a table of differences | the author's decision; science compares states that differ in one thing, and worlds already hold those states |
| First-rate support for diagrams, with keyboard and mouse; no pen | the author's decision; pens are awkward for language input, and a diagram as a view over items and links reuses the journal, queries and dataflow |
| No modes: quasimodes (Leap, Command; Suppose opens Command) choose the target, then a command acts on it | a held key cannot be forgotten, so mode errors cannot occur; after Raskin |
| Scope removed: `delete word` deletes the word at the cursor, and Right Ctrl is free | the author's decision (21 November 2026), after a review of what a learner must hold: Scope took a quasimode and a key for one command, `delete`, at three levels that acted as two (statement and branch deleted alike); NLS's editing by entity (N7) can return with a command that needs it |
| Add TOPS-20's recognition on Escape, guide words, and help on "?" to the outline model's aids | they teach commands and argument order in place; guide words name the slots of the verb frames |
| The Suppose key opens Command with `suppose ` typed, not a quasimode of its own; a Command line that starts `suppose ` or `ace ` gets the sentence aids Suppose had (the line checking it as ACE, `?` listing what may come next, Tab mending, earlier pairs recalled) | the author's decision (21 November 2026), after the same review: Suppose was a third kind of input with its own keys and foot for what is one command; two kinds remain, Leap and Command, and `ace` gains the aids |
| `retract` with no number takes back the target's own last entry (an adoption, a fact given it, a layer), after a confirmation; F4 runs it, and `unadopt` is gone | the author's decision (21 November 2026), after the same review: five verbs took things back; retracting already generalised unadopting, so one verb does both |
| `fold` hides the target's branch, or shows it if it is hidden; `unfold` is gone | the author's decision (21 November 2026), after the same review: two commands for one switch, where outliners have one toggle |
| The moves (go, follow, back, forward and the six by structure) have their own group, Moving; Shift with an arrow, Home or End makes the six by structure, and a quasimode may not use those keys | the author's decision (21 November 2026), after the same review: the six had no key, and were listed among the edits; Shift with a key is two keys, and a quasimode on one would stay held if Shift were let go first |
| Recognition is on Tab, not Escape; Esc cancels everywhere | the author's decision (21 November 2026), after a review of what a learner must hold: Esc completed in Command, Leap, Suppose and `[[`, but cancelled in menus and confirmations, while in shells, editors and every desktop program Tab completes and Esc cancels |
| Adopt N1, N4 and N7 as the outline model, with onscreen aids to learning | NLS's structure gave experts speed; the aids address its known difficulty of learning |
| Adopt views, references and anchors (merging N3, N5, N6, X1, X2, X5, J3); merge executable content (J1, J2, J6) into reactive documents; drop N9, N10, X6; J7 is implicit | each group did one job in several systems; the dropped ones concern practice, collaboration or licensing, not mechanism |
| Keys are configured in a TOML file; a name given replaces its default, and a file the memex would have to guess at is refused | the author asked to adjust key bindings (12 November 2026); TOML is a standard format with a maintained Rust parser, and refusing a wrong file is safer than starting with keys the user did not choose |
| The mouse is on by default, off by `[mouse] enabled = false` or `--no-mouse`; `--mouse` overrides the file | the author's decision (19 November 2026), reversing that of 12 November: the memex now runs in a window with no text selection of its own, and the mouse selects text and right-clicks to plumb it. Off by default had been chosen while the memex ran in a terminal, whose own selection the mouse got in the way of |
| A right-click plumbs the selection, or the word under the pointer: a menu offers every command whose rule matches | after Plan 9's plumber (Pike, "Plumbing and Other Utilities"; plumb(6)), generalised by the author's request: Plan 9 runs the first rule that matches, and Pike's planned menu of overrides was not built; here every match is offered, in rule order, each command line once. A rule is a regular expression the whole text must match, an optional test (a file that exists, as Plan 9's isfile; an item that the text names), and a command line with $0 to $9. The defaults are written in the same `[[plumb]]` tables as the user's, which come first. Not done: Plan 9's expansion of a click by each rule (the longest match that holds the click); a click takes the word under it instead |
| What the screen draws is presented, after Genera's Dynamic Windows and CLIM: each drawn object is recorded with the model object it stands for, a gesture on it acts on that object, and a command's argument can be typed or pointed at | the author's decision (20 November 2026), chosen over Model-View-Presenter's passive view: the screen then is a record of the model's objects, which the user can talk about by pointing (see Presentations) |
| Views are layers of marks over goals, with no chart types; charts, grids, timelines and diagrams emerge from marks over the user's facts and rules | the author's decision (12 November 2026): spreadsheets and charts should emerge from boxes and rules the user makes; after the grammar of graphics, Vega-Lite and Observable Plot |
| Views are drawn in characters first | no new dependency when made. In the window egui can draw shapes and images with no rasteriser crate, but views as images are not built |

##### The grammar

The author's rule (22 November 2026), and docs/concepts-next.md: a
command is a verb and nouns; the first is the selection, and the memex
prompts for the rest, with defaults.

| Decision | Reason |
| --- | --- |
| Shift with an arrow, Home or End selects; Ctrl with one, held as Command with nothing typed, makes the six moves by structure | the author's decision (22 November 2026), with the grammar of docs/concepts-next.md: a command takes the selection for its first noun, so a key must select, and Shift selects in every desktop program; Ctrl with an arrow moves by a larger unit there too. Command held with nothing typed had no job, so Ctrl with an arrow needs no new key. The selection is the session's and no entry records it, so the journal format is unchanged |
| The other Leap key, pressed while one is held, selects the items from where that Leap began to the item it reached; a drag of the mouse selects the text it covers, for a command, and Backspace and Delete do not erase it | the author's rule names three ways to select: the mouse, the keys and a quasimode; the proposal (docs/concepts-next.md) has a span leapt over, to one end and then the other. A drag selects cells of the screen, not a place in an item's text, so a key that erases would have to guess what to erase |
| A verb typed alone takes its nouns' defaults, shown in the foot as it is typed (`move (after) ‹item› [3]`); a noun with no default now is asked for, Command latched with the verb typed, and the message says why there is none. Typed with words, a command runs as before | the author's rule (22 November 2026): "Following arguments are prompted for, with defaults", and "it prompts for unfilled arguments". Defaults only for a verb alone keep every line typed in full, every bound key and every journal of old commands as they were |
| Typed alone, a command takes the selection for its first noun if it is of that noun's kind: `delete` the items selected, each top-most one with its branch, or the characters selected in one item; a command with no target whose first noun is text or an address (`find`, `go`, `suppose`, `import`) the text selected. With several items selected, a command that acts on one item refuses | the author's rule: "the first noun is replaced with the target if one is selected"; the author's choice that the cursor's item is a selection that fills only a noun of its kind (22 November 2026), so the cursor's item never fills a text. Each item deleted is an entry of its own, since the journal has no entry that deletes several: undo takes them back one at a time, and the message says so |

##### Editing by habit

docs/concepts-next.md, § How far, move 2: keys every desktop program
gives these jobs.

| Decision | Reason |
| --- | --- |
| Backspace in an empty item with nothing under it deletes the item; Ctrl+C, Ctrl+X and Ctrl+V copy, cut and paste text and items, through the chords Ctrl+Z uses; a cut marks its items until they are pasted, and the paste moves them | docs/concepts-next.md, move 2, after the grammar was built (22 November 2026): the keys are habits from every desktop program, so `new`, `move`, `copy`, `undo` and `redo` need not be recalled. A cut that deleted at once would make a new item at the paste, losing the item's identity and its entries; a spreadsheet's cut marks instead. What is cut or copied is the session's, so the journal format is unchanged |
| `edit FILE [NUMBER]` writes the outline, or a section, as a Markdown bullet list, one bullet an item, two spaces a level, and applies each save there at once as the user's own edits, closed by a `saved` record. If the items changed here too since the memex last wrote or read the file, the file's version opens as a supposed world, “edit of FILE”. A file unchanged there is written again when its items change here. A save is read once the file has stood unchanged for half a second; an empty save applies nothing | the author's choice (28 November 2026), from "people like their text editors", of saves applied at once and no markers in the file. The export goes through Pandoc, which changed 3 of 21 texts tried (`_x_` to `*x*`, a trailing space, `\slash` read as LaTeX and lost) and writes `[[links]]` escaped; and it writes the user's items as headings, which cannot say that a leaf after a deeper branch is its parent's. The list says the nesting exactly and keeps each text as it is (`crates/memex/src/bullets.rs`). With no markers, a save is matched to the items by text: alike in order, then alike out of order (a move), then the rest where they stand (a text changed). An item both moved and rewritten in one save is not followed: it is deleted and made anew, or the item that stood where it now stands takes its text, and either way its links and facts stay behind |
| While it is open, the memex is a language server (the Language Server Protocol, 3.17) for the files it edits: each finding on an item a diagnostic on the item's lines, placed by the text the editor holds, saved or not; a hover with the item's number, what the memex read in its text and its findings, and why it was not read; a save the editor reports read at once. Only lines are used, so the encoding of columns does not matter. An editor runs `memex lsp DIR`, which joins its standard input and output to a Unix socket the memex listens on, in `$XDG_RUNTIME_DIR` (else the temporary directory), named by the journal directory's path | the author's choice (28 November 2026) of a language server, so findings show where the user writes; the protocol is the one most editors speak. The memex holds the journal's lock and the reasoning, so the server is the open memex, not a second process; the socket is not in the journal directory, which holds the journal's files alone. The messages are JSON-RPC, written with serde_json, which the memex has: a crate of the protocol's types was not added for the seven messages answered. Why a text was not read is in the hover, not a diagnostic: in Neovim it marked every line of prose |

##### Object first

docs/concepts-next.md, § How far, move 1: the right-click is the
gesture, and the menu teaches what acts on a thing.

| Decision | Reason |
| --- | --- |
| On an item's text or a link, the right-click's menu ends with the verbs that apply to that item now, after its own offers and plumbing's; each runs as the verb typed alone does, and its words name the default it takes or end in an ellipsis where it asks | the author's decision (23 November 2026): the right-click exists and is held already, so the verbs need no new gesture. A finding keeps its own menu, since it presents a constraint, not the item; the documentation line names the verbs without listing them, since finding which apply reads the journal |
| A plumbing rule's item test holds only for an item other than the cursor's | going to the item the cursor is on, linking it to itself or showing it in its own place does nothing, and a right-click on an item's own name offered all three |
| The Menu key, or Shift+F10, opens the same menu at the cursor's item, unless the key is bound | the keyboard reaches every offer, as change 12 asked; Shift+F10 is the keyboard's right-click on Windows and the Linux desktops, and it was read as F10, which quits |

##### One reader

docs/concepts-next.md, § How far, move 4: a line is read by its form.

| Decision | Reason |
| --- | --- |
| A Command line of two words or more whose first word names no command is read by its form: a question is answered once, a statement supposed with its readings offered; a line with no reading is refused and kept open, latched | the author's decision (23 November 2026). Refused, not made a world of that name as `suppose` makes one, since a mistyped command would make a world; kept, so that Tab can mend it |
| A command's whole name, or a start of two letters or more, always wins; one letter starts a command only on a line of one word, and a line of one word is never read by its form | "A" alone starts `adopt`, and starts many sentences; a word still being typed must keep the list of the commands it may start |
| An item whose text, a sentence, is not ACE is offered APE's first repair, under it and on the right-click, and `adopt fix` takes it where the item has no `[[links]]` to make | "Do you mean …?" served only the Command line. The repair is asked for only for the item just written, as the note of why is kept for it alone, so an import costs no more; a heading, which is not meant to be read, is offered none |

##### Seven concepts

docs/concepts-seven.md: move 3, seven concepts in place of twelve. The
author took its five recommendations (23 November 2026).

| Decision | Reason |
| --- | --- |
| A label's page with no item of its own is virtual: no entry, and no change to the journal's format; an item may still be made for it by hand | a page made an item at each label's first use would be a revision of the format, and most labels never need one |
| The screen keeps claim, suggestion and finding as the kinds of offer, each named for its source | the concept the learner holds is offer; the kind tells where an offer came from, which deciding needs |
| `[[name]]` to nothing becomes a virtual page, as `#name` does; its hint shows only while the text cursor is in the link | one rule for both spellings of a link, and a typo is still seen as it is typed |
| A document's first import imports its items at once, as now | an import is asked for, so a second question would only slow it; the claims it brings are offers already |
| Changes 1 to 3 (the notebook's inspector, one row for an offer, the history) are built first; the words of the guide and the screen for claim, suggestion, finding, document and revision change to offer only after the journal shows whether learners treat a claim and a finding as one kind of thing | the first three serve seven concepts or the middle path of nine alike; so does change 4, labels as links, which joins link and label, not the kinds of offer, and so waits for nothing |

#### Open questions

- [ ] How fast does the journal grow in real use, and how are span lists compacted?
- [x] Does SWI-Prolog's incremental tabling work as recalled? Yes (milestone 0's spike; milestone 4's nodes), with shared tables. Open: how s(CASP)'s untabled queries join the dataflow graph.
- [x] At what granularity are dependencies recorded? Per call variant, by SWI-Prolog (milestone 4). Open: what recording costs at scale.
- [ ] Which keys of a standard keyboard fall under the thumbs for Leap, Command and Suppose, and which of them do the operating system and the desktop take?
- [ ] How large a diagram must layout handle within 0.1 s?
- [ ] Which timestamping service, and how often?

## 2. The record

### The journal

One append-only journal carries five adopted mechanisms at once: permanent span addresses (X3), every version kept with branches (X4), named statements (N2), who changed what (N8), and a log of computation (J4). Nothing in it is ever overwritten, so each follows from one rule.

1. Every change is an entry with a sequence number, its author, and its operation: text appended, structure changed, a name set, a link made, or a query run with its answer, unless the user has switched off the journalling of queries.
2. Text is appended once and never rewritten. The address of a span is its position in the journal, so it never changes and is never reused (X3).
3. A statement is a list of spans plus its place in the outline. An edit writes a new list as a new entry; the old one stays, so every version is kept. A branch is a world sprouted from any entry (X4).
4. A name is an entry mapping it to a statement, so links that use names survive restructuring (N2).
5. Each statement's latest entry names its author and sequence number, so "who changed this, and since which entry" is a query. The sealer dates each entry, and the memex reads the dates to show them (N8).
6. A query and its answer are journal entries, recording the world they ran in, so any result can be run again on the same state (J4).

Two more follow without extra mechanism. Annotation anchors on span addresses survive edits, because surviving characters keep their addresses. Transclusion (X1) becomes a list of spans that points into another statement's text; it is adopted under References.

The cost is growth: the journal is never shortened, so span lists need compacting, and a true deletion, for privacy or by law, is a purge: it removes an entry's content and keeps its hash, so the chain still checks (see The journal format).

The journal also measures the user's own work, as Licklider's 1957 study of himself did: he found about 85% of his "thinking" time went to getting into a position to think, by searching, plotting and transforming ("Man-Computer Symbiosis", 1960, §3.1). A view over the journal counts the user's actions by kind (searching, following links, transforming, writing, deciding), so the memex shows where the work goes and which clerical steps to remove next. It counts actions, not seconds: an entry's date says when it was sealed, not how long its work took.

As built (milestone 7): the memex records what reasoning shows as `view` entries, as rule 6 asks of a query and its answer: `observed` (the current world's violations and disagreements, when they change; and, in the actual world, `gone`: each violation it showed when last evaluated and shows no longer, with `why`: `rule`, its rule no longer stands; `deleted`, an item its facts came from is deleted; `unread`, such an item's text no longer reads as anything; or `corrected`; an observation is written when only `gone` is new, as when adopting a supposed world takes a violation away; 24 November 2026, version 2: the report counted every violation that went as corrected, though its rule may have been deleted or its text made unread, and could not tell which without replaying the journal) and `offer` (each suggestion reasoning makes, the first time, by its key and in its words; 26 November 2026, version 3: before, an offer recorded the suggestions drawn, in the suggestions pane or among the offers the notebook's inspector lists, so its count hung on which panes were open; 24 November 2026, version 2: the notebook's inspector, built on 23 November, lists suggestions and recorded none of them, so the measures report undercounted what was offered). Neither holds a view: each says what reasoning found after an action, not what the screen showed (version 3). The user's verdict on a finding is a `view` entry too, op `verdict`, from a right-click on the finding or the `verdict` command: `verdict` is `error` (a real error), `rule` (the rule is wrong), `misread` (the text was misread) or `known` (known already); `rule` is the constraint's entry, `under` the item the finding is marked under, and `findings` names each finding of that rule marked there, as `observed` names it, so the two can be matched. A verdict changes nothing shown (24 November 2026, version 2, by the author's choice of a right-click over asking at each correction: stage 1 must show whether constraints find real errors, and a finding that went away did not say whether it was one). `crates/tools`' `measures` program reads only the journal. It counts:

* each entry as an action of one kind (writing, searching, following links, navigating, deciding, checking, importing, exporting), as an observation, as written by the memex on its own (`"by": "memex"`, version 2), as a view where writing left the cursor (`written`, version 2), or as unclassified;
* the clerical share: searching, following links and navigating;
* suggestions offered, adopted, dismissed, and adopted then retracted;
* violations seen, those later gone in the actual world, and why each went, as the observation that found it gone records: corrected; its rule changed or deleted; an item under it deleted; its text no longer read; or not recorded, as in version 1;
* disagreements seen;
* the findings given each verdict (version 2), a finding judged more than once counting by its last.

`make measures JOURNAL=…` runs it.

Undo has two forms, after the literature on selective undo (Berlage 1994; Prakash and Knister 1994; Yoon and Myers 2015, where selective undo made programmers about twice as fast). Plain undo and redo move along the current branch, as everyone expects. To reverse one earlier decision, such as an adoption, the user **retracts** it instead of rewinding to it: a retraction is a new entry that reverses the old one and keeps everything done since, and before it is confirmed the dataflow graph lists what depended on it. Retracting is unadopting, generalised to any entry, so it adds no concept. Every adoption of a suggestion is an entry marked as one, with the suggestion's evidence, so an adoption made without checking can be found and retracted later, the user can see the path of their decisions, and, since entries are facts, a query searches them (“every suggestion I adopted this week”, “what did I decide about Buran's date”).

Undoing and then editing starts a new branch instead of discarding the old one, so undo and redo form a tree, as in Emacs and Vim; the journal stays append-only, and the tree is a view over it. A history pane shows the tree; it is described below. A world and a branch of the tree are one concept: each is an alternative state of the store chosen by a decision, and undoing is a decision too. Branches come only from Suppose and from undoing and then editing, and each is named by its first change, which the user may rename. A branch always keeps its own state, so moving between worlds asks nothing and loses nothing, as in Gitless (Perez De Rosso and Jackson 2013). The actual world is the branch the user works on; closing a supposition leaves its branch in the tree, to be found, compared and reopened; and worlds open side by side, after Parallel Paths and subjunctive interfaces (Terry and Mynatt 2004; Lunzer and Hornbæk 2008), where an edit lands in the world it was made in (the author's decision, 30 November 2026, § Many worlds). Because retraction keeps most work on one branch, most users meet the tree only in the history pane.

The journal is a scientific record, so its entries are dated and chained. These are obligations, not preferences: research-integrity codes, funders and journals expect a record that is attributable, unaltered and dated, as a bound lab notebook's dated pages are.

1. **Hash-chained.** Each entry holds the SHA-256 hash of the entry it follows, so the journal is a chain of hashes along each branch and a tree of them across branches, as Git's commits are. Changing or removing any entry breaks every hash after it, which anyone can check from the journal alone.
2. **Dated by the sealer.** A separate process, the sealer, alone holds the private key and alone writes `seals.jsonl`. As each entry commits, the sealer stamps it with the date from the system clock, in a log of seals of its own whose records are hash-chained too, each binding an entry's hash to a date and to its author's signature. If the clock says a time before the last seal's date, the sealer writes no seal and stops, since a reader refuses a seal dated before the seal before it (§ The journal format); the entries wait, unsealed, until the clock is right and the sealer runs again. The memex never writes a seal and never holds a key, so it cannot date or sign an entry. It reads the dates, to show each one beside its entry and to answer questions by date (“what did I decide last week”).
3. **Anchored outside.** From time to time the hash at the head of each branch can be sent to an external timestamping service (RFC 3161), which proves that the record existed by that date without revealing its content.

#### The journal format

The journal must outlive the memex, so its format is open, plain and documented, and readable with common tools. One format serves for storage and export; the query protocol's tagged cells are only how terms cross between the client and the server.

##### Files and records

| Part | Specification |
| --- | --- |
| Files | each journal is a directory: `journal.jsonl`, written only by the memex; `seals.jsonl`, written only by the sealer; `keys.jsonl`, the public keys of the authors whose entries the journal holds; and `blobs/`, holding images, figures and imported files, each named by the SHA-256 of its content |
| Lines | JSON Lines: UTF-8 text, strings and object keys in Unicode NFC (the memex normalises text to NFC before it writes; a reader refuses a line with text not in NFC), one JSON object per line, never rewritten except by a purge, which replaces one entry's `body` with null, or a migration, which keeps the old file. The first line of each file is a header: `{"format": "memex-journal", "version": 3}`, or `"memex-seals"` or `"memex-keys"` at version 1. A journal of version 1 or 2 is read, and migrated when the memex opens it (Versions, below) |
| The private key | one line, the 32-byte Ed25519 secret in hexadecimal, in a file readable by its owner only (mode 600), which only the sealer reads |
| Checking | a reference checker, a small Rust program, is published with the format; it verifies both chains, every signature against `keys.jsonl`, and every blob's name, and needs nothing from the memex. It also lists each entry whose body does not read as its kind (an `op` the version does not know, a field of another type, or a field it needs missing), with the reason, as the memex leaves such an entry out; a journal that holds one still checks, as its record is whole (27 November 2026) |
| Pinned by tests | `crates/format/tests/known_answers.rs` works out an entry's and a seal's hash from literal canonical JSON written in the test, not from the code that writes them, so a change to the hash rule fails even when writer and reader change together. `crates/memex/tests/fixtures/version1/journal.jsonl` is a journal the memex wrote at version 1 (24 November 2026, after the rule that an entry's facts hold while its items do), with each kind of entry it writes, and `version2/journal.jsonl` one it wrote at version 2, with each record version 2 adds; `crates/memex/tests/fixtures.rs` checks that each passes the checker and replays, version 1 migrated, to the same outline and facts, and that the migration keeps the old journal and marks what it infers; the acceptance tests pin the measures report of version 2's, counted by hand. A change that fails them changes what a journal already written means: it needs a new version, a migration and a reason, and the fixtures stay |

##### Entries

| Part | Specification |
| --- | --- |
| An entry | `seq`, its sequence number, 1 for the first entry and one more on each line; `parent`, the `seq` of the entry it follows, null only for entry 1; `prev`, the hash of that entry, null exactly when `parent` is; `kind`, one of edit, link, adopt, retract, suppose, name, import, purge, undo, redo, view; `body`, a JSON object whose fields the kind defines, or null once purged; `body_hash`, the SHA-256 of the body's canonical JSON; `hash`, the entry's own hash |
| A term | a JSON integer, at most 2^53 − 1 in magnitude, for an integer; `{"float": text}` for a float; a JSON string for a Prolog string; `{"a": name}` for an atom; `{"v": n}` for a variable; `{"f": name, "args": [...]}` for a compound term. A float's text is canonical: ECMAScript's shortest form (as RFC 8785 writes numbers), with `.0` added when it would read as an integer, and `-0.0` for negative zero; NaN and infinities are refused. Floats are tagged because RFC 8785 writes 1.0 and 1 alike, and Prolog tells them apart. Format version 1 (decided 12 November 2026, before any journal was written) |
| The hash | SHA-256, in lowercase hexadecimal, of the canonical JSON (RFC 8785) of the record without its `hash` field and, for an entry, without its `body`: the entry's `body_hash` stands for the body, so a purged body leaves every hash checkable. Fields a reader does not know are kept and covered by the hash. Every line is itself the canonical JSON of its record, so changing any byte of a line breaks its form or its hash |
| Facts | a body may carry `"facts": [term, ...]`, facts the entry adds; a retract entry's body is `{"target": seq}`, naming an earlier entry on the same branch whose facts it removes; a retraction that Suppose or `set` writes adds `"constraints": [seq, ...]`, the entries of the constraints under which the target was directly contradicted (version 1, revised 17 November 2026). A world's store is the facts of the entries on the path from its head back to the root, in order, less those retracted on that path; a purged entry's facts are gone. A retraction of a retraction is refused: adopt the facts again instead. Where a supposition was written at the head of the world it was supposed in, the path runs from the supposition through that world's head now, not through the entry it was written after; one written after an entry that was not then its world's head keeps that entry, as it sprouted from it. A world's retraction of an entry of the world it reads through does nothing once that world has retracted the entry, or undone it (version 3 revised, 30 November 2026, by the author's decision that a supposition reads through to the world it was supposed in, § Many worlds; in every journal written before, that world could not change while the supposition was open, and the golden journals of versions 1 to 3 replay to the same outlines and facts) |

##### Seals and keys

| Part | Specification |
| --- | --- |
| A seal record | `seq` and `entry_hash`, the sequence number and hash of the entry it seals (seal n seals entry n); `date` in ISO 8601 UTC to the second, as `2026-11-12T09:30:00Z`; `author`, the fingerprint of the author's key; `sig`, the author's Ed25519 signature (RFC 8032) over the 32 bytes of the entry's hash, in hexadecimal; `prev`, the hash of the previous seal record, null for the first; and its own `hash`. (Version 1 names the entry's hash `entry_hash`, since the record's own hash is `hash`.) No seal is dated before the seal before it; seals in one second share a date (version 1 revised, by the author's decision of 18 November 2026: a clock that went back makes the record's dates untrustworthy, so a reader refuses the journal, naming the seal) |
| A key record | `alg`, `"ed25519"`; `key`, the 32-byte public key in hexadecimal; `fingerprint`, the SHA-256 of those 32 bytes; and its own `hash` |

##### Kinds and bodies

| Part | Specification |
| --- | --- |
| Kinds that carry more | a supposition carries its name, the fact supposed, if any, and, if its name is ACE mended from free English, that free English (`english`, version 1 revised); adopt carries the suggestion and its evidence (support, exceptions, violations); retract names the entry it reverses; import carries its provenance as W3C PROV-JSON and refers to its files in `blobs/` by hash; a document's import names in `file` the document it is a version of and in `source` the file read, which differ when a revision under another name was imported `as` an item of it (version 1 revised, by the author's request of 21 November 2026: a reader takes `file` as the document, as it did, so earlier journals read as before) |
| The outline's bodies | edit `{"op":"init","version":3}` is entry 1, which the memex writes when it opens a journal with no entries; it names the journal's version where the seals cover it, as the header is not sealed, and a reader refuses a journal of version 3 or later whose header names another version or whose entry 1 names none (version 3; versions 1 and 2 wrote `{"op":"init"}`). edit `{"op":"create","under":p,"after":s,"add":text,"spans":[[seq,start,len],...]}` makes an item, known by its seq, under p (0 is the top) after sibling s, or first if s is null or gone; `{"op":"text","item":i,"add":text,"spans":[...]}` gives it new text; `{"op":"move",...}` and `{"op":"delete","item":i}`. Text is appended once in `add`; an item's text is the list of spans, and span seq 0 means the entry itself, so surviving characters keep their addresses and a span into another item's text is a transclusion. link `{"from":a,"to":b,"type":t,"facts":[t(a,b)]}`, with `"suggestion"` (as an adoption has) when it adopts a suggested link for an unlinked mention, and with `"inline": true` when a `[[link]]` in item a's text keeps it, so that it is taken back when the text no longer has it (version 1 revised, by the author's decision of 19 November 2026 to take links typed in text from personal knowledge management tools); name `{"name":n,"item":i}`; suppose `{"name":n}`. edit `{"op":"derive","item":i,"template":t,"names":[n,...],"facts":[query_def(i, Goal)]}` makes item i show text computed from the goal, the template's `{N}` filled with the value of the goal's variable N (the names in the goal's order); with `"under": true` the text is drawn under the item's own text, not in its place, as a question's answer is (version 1 revised, by the author's decision of 19 November 2026 that the memex answers questions written in English: the item keeps the question as written). edit `{"op":"relink","name":n,"of":e,"items":[i,...]}` closes the links remade for the items whose `[[links]]` use name n, after the name entry e gave it (or moved it), so undo takes the name and its links back together (version 1 revised, by the author's request of 19 November 2026 that a name given later link the links that use it). edit `{"op":"make","item":i,"of":e,"made":[m,...]}` closes the making of the items that item i's `[[links]]` name, which started at entry e, so undo takes it back whole (version 1 revised, by the author's decision of 19 November 2026 that a link to no item makes nothing without asking). edit `{"op":"split","item":i,"of":e,"parts":[p,...]}` closes a split of item i into its sentences, which started at entry e and made the items listed; like a reading, it names where it began, so undo takes the whole split back (version 1 revised, by the author's decision of 19 November 2026 to split notes into atomic ones, from personal knowledge management tools). edit `{"op":"saved","file":f,"of":e,"by":"memex"}` closes a save of file f in the user's own editor, which began at entry e: its text changes, moves, new items and deletions, as the user's own; undo takes the whole save back (version 3 revised, by the author's choice of 28 November 2026 to edit notes in their own editor). An entry's facts hold only while each item it names, by `item`, or as a link's `from` and `to`, and the item whose text's reading wrote it (a reading's record lists its entries), is in the outline of its world, and a rule read from an item's text is evaluated only while the item is there: deleting an item takes out the facts it states, the beliefs adopted from its claims, its layers, its derived values and the links to and from it, and undoing the deletion puts them back (version 1 revised, 24 November 2026, by the author's choice of the cleaner of two fixes for a fault a review found: a deleted item's facts stayed in force, unseen; a journal written before reads under this rule too, so facts of items it deleted no longer hold). edit `{"op":"read","item":i,"of":e,"text":t,"entries":[seq,...],"said":[[kind,prolog],...]}` records that item i's text t, written by entry e, was read as the statements of the entries listed (none if it was not read), and each statement as the reader wrote it in Prolog, by its kind ("fact", "claim of Talk-notes", "rule", "constraint", "question"; `said` added in version 1 revised, by the author's request of 19 November 2026 to see the Prolog form of what was read; a record without it shows none); it is written only when the reading changes, and undo takes it back with entry e (version 1 revised, by the author's decision of 18 November 2026 that the memex reads what the user writes: the reading must be in the record, or a reopened journal would not know which text has a formal meaning) |
| Undo and redo | undo `{"undoes":seq}` has as parent the entry before the one it undoes, in its world's reading (for a supposition that reads through, the head of the world it was supposed in, now; version 3 revised, 30 November 2026), so the state at any entry is the replay of its path; redo `{"redoes":seq}` has the redone entry as parent; an edit after an undo starts a branch. A view entry is below. Undo and redo were added to version 1 for milestone 3, before any journal was kept |
| A purge | first a purge entry, whose body is `{"reason": text, "target": seq}`, naming an earlier entry that is not a purge and not entry 1, which names the version (version 3); then that entry's `body` becomes null. A body is null exactly when one purge entry names it |
| A body that does not read | a body is read whole, as its kind: an edit or a view by its `op`, and each field as this section gives it; a field the reader does not know is kept and ignored. A body that does not read as its kind (an `op` the version does not know, a field of another type, or a field it needs missing) is left out: the memex applies its entry as one with no body, as it does a purged one, and opening the journal says which entries it left out, the first with its reason. No body of the fixtures of versions 1, 2 and 3 is one, nor any of the 74 shapes the memex's writers wrote in its tests (`crates/format/tests/bodies.jsonl`: 72 found by a hook in `App::write`, and the `saved` and `world` with `go` records written by hand from their writers). A journal written by a build between the fixtures, or by another program, may hold one; an entry edited by hand fails its hash, and the memex refuses the journal at its line. The journal keeps such an entry as it is (27 November 2026, by the author's choice of a body read whole over each field read alone, which applied the fields that read; and, after a review found that entries were left out and nothing said so, opening says it) |

Text costs space: a JSON entry takes several times the bytes of its tagged cells (an estimate). The format's version number allows later kinds and fields; a reader ignores fields it does not know.

##### What a view entry shows

A view entry records what is shown (panes, cursor, text position, folds) in full, and in `op` the action: move, leap (with its pattern and what it found), follow, go, back, forward, fold, pane. Until 21 November 2026 it also recorded `scope`, and `op` could be `scope`; a reader ignores both (version 1 revised, with Scope's removal). A jump (follow, leap, go, back, forward) records `from` and `to`, the item the cursor left and the one it reached, so the trail that back and forward walk is the journal's (version 1 revised, by the author's request of 21 November 2026 for back and forward: the fields are optional, a reader ignores fields and values it does not know, and a jump written without `from` is not on the trail). A pane's kind may be `matches`, the items that hold the last Leap's pattern (version 1 revised, 21 November 2026; a reader that does not know it shows the outline there). The `op` may be `find`, with `filter` the words found by: a text, a `#label`, `violations` or `disagreements`; the `matches` pane then lists what they find in place of the last Leap's matches, and an empty `filter` leaves the list as it was (version 1 revised, 22 November 2026, by the author's decision of 22 November 2026 that one verb, find, serves every list (docs/concepts.md, decision 4); a reader that does not know the op shows the last Leap's matches). A view entry also records `inspects`: the item whose claims' questions the pane beside the outline shows, or null. That pane shows them at any item that states a claim, with no command, so the measures report counts a `move` that ends on one as checking, as it counts `interrogate` (version 1 revised, 22 November 2026, by the same decision; replay ignores the field, which it can compute).

Cursor moves and typing are merged into one entry until another kind of action, or a second without keys. Added to version 1 for milestone 3, before any journal was kept.

##### What a view entry records of an action

A session's start: the first entry each session writes follows a view entry of op `start`, which records `build`, the git commit of the memex that wrote the session (twelve hexadecimal digits, with `-dirty` if the tree held changes not committed; `unknown` without git). Opening a journal alone writes nothing. From version 2, an entry the memex writes on its own, not at a command or a key, carries `"by": "memex"` in its body: the start entry; a reading of a text, its facts, its retractions of an earlier reading's, and the links made or taken back when a text is read or an item is made; the relinking after a name is given; and `observed` and `offer`. An entry without it is the user's: the edit, the command or the key that wrote it (24 November 2026: the measures report counted the memex's readings as the user's writing, so the clerical share it reports was wrong; a review found that nothing recorded which build wrote a journal, nor where sessions began).

The `op` may also be `world`, with `close` or `commit` true, which leaves the open supposition, or with `go`, the suppose entry of the world gone to (0 for the actual world), which leaves the world shown open (version 3 revised, 30 November 2026, § Many worlds; an older build reads it as leaving the supposition, and shows the world gone to as if it were the actual one); `dismiss`, with the `key` of the suggestion dismissed, which stays dismissed; `interrogate`, the start of an interrogation; `export`, with the `file` name and the counts of `items` and `sources` written; `observed` and `offer`, below (milestone 7); `verdict`, below (version 2); and `written` (version 2), the view as writing left it: the text cursor where typing put it, the cursor on an item just made, or off one just deleted. `move` is kept for the user's own moves, an arrow key or a click; when both happen before one pause, the entry is a `move` (24 November 2026: every burst of typing wrote a `move`, which the measures report counted as navigating; all 14 moves of the version-1 fixture were of this kind). The memex wrote these before they were listed here; a code review found them unlisted, and `world` and `dismiss` change replayed state (version 1 revised, 22 November 2026, to list what was written, not to change it).

##### Versions and migration

The journal's header declares the version its entries are in, what they mean as well as how they are written. Version 1 is what entries meant until 24 November 2026, as this section described them then. Version 3 (26 November 2026) records `observed` and `offer` when reasoning runs after an action, not when the screen is drawn, and with no view: an `offer` names each suggestion reasoning makes, the first time, by its `keys` (what an adoption names) and its `said`, the words the memex gives it, whether or not a pane shows it; applying either changes nothing shown. The memex migrates a journal of version 2 as it does one of version 1, below, keeping the old one in `v2/`; each offer of version 1 or 2 is marked `"drawn": true`, as those versions recorded a suggestion only once drawn, so they count fewer than were made, and the measures report says how many offers it counts are of that kind, counting so each offer of a journal of version 1 or 2 not migrated. From version 3, entry 1 names the version (The outline's bodies, above): a header changed from 3 to 2, which no seal covers, was read as version 2 and migrated, where the checker now refuses it at the header's line. A journal of version 1 or 2 whose entry 1 is purged is not migrated, as its entry 1 could not name the version. Version 2 adds the `by` mark, `written`, offers from the notebook's inspector, `verdict`, and `gone`, each described in this section, and drops the `schema` field that a session's start held for a day. A reader reads both. The memex migrates a journal of version 1 when it opens one: it writes every entry again, converted, so every hash changes, the parents staying by number; entry 1 records `migrated_from`, the version and the hash of the last entry of the journal it came from. What version 2 records and version 1 did not is inferred from the entries (`crates/memex/src/inferred.rs`): the `by` mark on a reading's record and the statements it lists, a `relink` record, `observed` and `offer`, an inline link the user's `make` did not write, and a retraction of a statement or an inline link within a run that ends in a `read` or `relink` record (a retraction that Suppose wrote stays the user's); and `written` for a `move` right after the `create` of the item it puts the cursor on, or after the `text` of that item. A move of the text cursor in the item just typed into, before the pause, is taken for writing too, and a view after Backspace erased an empty item stays a move: the inference errs there. On the version-1 fixture it marks 12 entries and finds 14 views `written`, and the clerical share the report gives falls from 39.7% to 26.5% (measured). Since seal n signs entry n's hash and the memex holds no key, the old journal, its seals and a copy of the public keys are kept unchanged in `v1/` beside the new journal, where they still check; the new journal is sealed again, dated then. A torn last line is set aside first, the old journal keeping its own header. Opening the migrated journal again changes nothing (24 November 2026, by the author's choice: the version in the header, and a migration on opening, over a schema recorded in each session's start entry, which the author judged too clever; and a new file with the old one kept, over a rewrite in place, which would leave seals that no longer verify).

##### Boxes

A box is stored as `box(Name, Value)`. Until 22 November 2026 it was stored as `cell(Name, Value)`, the name the grid mark of a view has too; the memex reads a `cell/2` term in a journal's facts, rules and constraints as `box/2`, except as a layer's mark, where `cell` is the mark (version 1 revised, 22 November 2026, by the author's decision 7 of docs/concepts.md, to end the collision).

#### The history pane

The history pane draws the undo tree by the rules for diagrams:

1. **The current branch is the main path.** It runs straight down one vertical, newest at the foot; branches left by undoing sit to its right, as DRAKON puts exceptions to the right.
2. **Entries are grouped.** A run of edits to one item becomes one node, named by the item, so the pane stays within the size limits for diagrams; a node opens on request to its entries.
3. **Kinds are told apart by shape.** An adoption of a suggestion, a supposition, an import and an ordinary edit each have their own shape, and an adoption shows the evidence it was offered with.
4. **A query filters it.** The pane can show only adoptions, only one item's history, or the result of any query over the journal; Leap moves through it like any other view.
5. **Pointing previews, choosing compares.** Pointing at a node previews the store as it stood there; choosing it opens that state in a second pane, side by side with the present, never animated between them. Choosing an earlier decision offers to retract it and keep all later work; moving the current state to the node instead is an ordinary undo or redo, itself a journal entry.

### Signed entries and exchanging journals

Collaborators can share the record itself, not only documents made from it. Real-time co-editing stays out: each journal has one user, and all sharing goes through export and import. The mechanisms below are proposed.

1. **Every entry is signed.** The sealer holds each user's private key, in a file that only it reads, and, as it seals an entry, signs the entry's hash with Ed25519 (RFC 8032) beside the date. The memex never holds a key, so it cannot sign for anyone. A signature says who wrote an entry; the hash chain says it is unaltered; the date says when.
2. **An entry is known by its hash.** Sequence numbers are local to a journal; across journals an entry is named by its hash, as Git names commits, so the same entry held by two people is recognised as one.
3. **A bundle carries a branch.** Exporting for a collaborator writes a bundle: the entries of chosen branches or sections, their seal records, the public keys of their authors, and the blobs they refer to. Sensitive blobs are left out, or sent encrypted to the recipient's key.
4. **Import checks, then offers a world.** On import the memex verifies every hash, chain and signature, and refuses a bundle that fails. A verified bundle arrives as a world, rooted where it shares history with the user's journal, or as a separate root where it does not. The A/B comparison shows what the collaborator changed.
5. **Adoption keeps authorship.** Adopting a collaborator's entry writes an adopt entry in the user's journal that names the original by its hash and author, so the record always shows who wrote what and who accepted it. Retracting works as for any adoption.
6. **Trust is a fact.** The keys the user trusts, and for what, are facts in the journal; a constraint flags entries signed by an unknown key.

A bundle travels as a file, by any means. Bundles answer asynchronous collaboration; editing together in real time is left out on purpose, since each journal has one user.

### Storage

On a PC the journal's directory and the Wikidata subset are local files.

- Indexes and link tables are B-trees or sorted runs in whole blocks: a search costs one or two reads of the disk after the cached top levels.
- The journal is append-only, so writes are sequential, nothing is overwritten, and old versions stay citable at no cost.
- Opening an item or following a trail loads its neighbourhood (linked items, annotations) into memory.
- Plain text is small: 100,000 pages of about 5 KB is about 0.5 GB, plus an index of about 30–100%.

### Input that could act

Everything imported is a claim: data, never instructions. The principle covers more than belief. No imported file, fetched record or fact may make the memex read another file, run a program, make network requests it was not asked to make, or stop. As built (12 November 2026, after an audit that found each hole below by trying it):

| Boundary | Hole found | Rule |
| --- | --- | --- |
| Pandoc, reading | a LaTeX `\input` or `\include` copied any readable file, such as the signing key, into the journal | imports run Pandoc with `--sandbox`; a path that starts with `-` is passed as `./-…` |
| Pandoc, writing | text that read as Markdown became markup: `<script>` ran in HTML, `\input` was raw LaTeX, `![x](/file)` embedded a local file in a .docx | export goes Markdown → tree (sandboxed) → tree without images, raw blocks or links of other schemes than http, https, mailto, doi → the format |
| Crossref | curl read `[1-5]` and `{a,b}` in a DOI as patterns, one request each | the DOI is percent-encoded; curl runs with `--globoff`, `--proto =http,https`, `--max-filesize` |
| Wikidata file | any `wd/3`, `wd_label/2`, `wd_constraint/2` term was kept, variables and deep terms included | only ground facts of the shapes the tool writes; checked before the import is written |
| Query protocol | a term 1,000 deep overflowed the client's stack | terms nest at most 256 deep, refused at both ends (§ Query protocol) |
| The reasoner | built-ins were called unchecked, so `shell/1` in a constraint ran during the planted check, and a believed `node_def` ran on evaluation | built-ins only from a list that reads and computes, with `\+`, `;`, `->`, `findall` and `forall` checked inside; the server stores only plain facts of the user's own predicates (and `node_def/2`); `fact`, `claim` and `adopt` refuse `node_def` and `rule_def` |
| Results file | an input path that was a pipe blocked the memex forever | only regular files are hashed |

What stays open: a user's own definition can still run long (arithmetic on huge numbers, `between/3` over a huge range); the results check reads any regular file a results file names, so it reveals whether that file changed; a file checked and then swapped before it is read; and anything not yet built (mail, web pages, exchanged journals) will need the same treatment. Tests: `crates/memex/tests/hostile.rs`.

## 3. Reasoning

### Dataflow

The memex is a dataflow graph over the journal, in the spreadsheet model. This one mechanism replaces five candidates (L1–L5), so a reader holds one concept instead of five.

| Former candidate | Its place in the graph |
| --- | --- |
| L1 Recomputation by dependency | the engine: a change recomputes only its dependents |
| L2 Reactive documents, with executable content (J1, J2, J6) | an item holds prose, runnable Prolog queries (each a node, kept apart from the engine that runs it), their live results, and controls, so the reader changes assumptions in place. The notebook weakness of hidden state from cells run out of order cannot arise, because every node is a pure query over a committed world |
| L3 Ladder of abstraction | the graph evaluated over a range of one input, then one case selected |
| L4 Parameters as controls | source nodes that the user sets with a slider, menu or checkbox |
| L5 Named scenarios compared | one instance of the graph per named world, with a live comparison |

1. Nodes are items, parameters and queries. A query is pure Prolog over one world.
2. Edges are the facts and parameters a query read, recorded when it runs.
3. A new journal entry marks every direct and indirect dependent as dirty, and only those are recomputed, in dependency order. A cycle is an error.
4. A control is a source node in an item's text. Each value it takes is a world with one fact changed. While a control is dragged, those worlds are not journalled; the value at release is one journal entry.
5. A sweep evaluates the graph over a range of one parameter as sibling worlds; pointing at one result selects that world.
6. A scenario is a named world. A table comparing scenarios is a query across worlds, so it stays live; Excel's scenario reports, by contrast, are not recalculated.

It holds three properties by structure. Nodes are pure queries over committed worlds, so there is no hidden state. No node reads the clock or calls a volatile function: a query about dates, such as “last week”, takes the present date as a parameter that its journal entry records, so the same inputs always give the same values. Any value can be rebuilt from the journal, so caching values is an optimisation, not a source of truth.

SWI-Prolog's incremental tabling, recalled from memory and not checked, records which facts each tabled answer depends on and recomputes only what a change invalidates: the engine of rule 3 above, built in. s(CASP) is not tabled, so how its counterfactual queries join the graph is open.

Constraints are nodes too, so the memex turns up flaws without being asked, as Licklider wanted computers to do in trial-and-error thinking. A constraint is a Prolog denial over one world, such as two items that claim the same date for different events, or a claim that cites a retracted source. Its node's value is the list of violations, recomputed on every change like any other node, and each violation shows beside the items it names. The user need not write them all: the translator's model suggests constraints, facts and rules, each shown with the violations or exceptions it would raise, and each entering the journal only when accepted (see the translator document). The model runs all the time and keeps a pane of suggestions; one click adopts a suggestion and `retract` takes it back, each an ordinary journal entry under universal undo.

#### Response time (adopted L6)

The graph must update within the limits that keep interaction direct (Nielsen, 1993, updated 2014, citing Miller 1968 and Card, Robertson and Mackinlay 1991):

| Interaction | Limit | Why | On a PC |
| --- | --- | --- | --- |
| Navigating and editing the outline, a Leap, following a link (the findings an edit causes follow within 1 s, in the background, by the author's decision of 1 December 2026) | 0.1 s | "the limit for having the user feel that the system is reacting instantaneously" | an index lookup and a redisplay (estimate) |
| Dragging a control, changing a view that runs a Prolog filter | 0.1 s | the limit for direct manipulation | SWI-Prolog: s(CASP) queries took 2–66 ms on small tests (measured), so only small models stay live |
| A query, a parse with its restatement, a "do you mean?" proposal | 1 s | keeps "the user's flow of thought" | a parse and its restatement in about 3.6 ms (measured); a model's proposal sets the time of a round |
| A long simulation or search | 10 s | keeps attention; beyond it, show progress and allow interruption | most work, with a progress indicator |

#### Prolog timings

Every Prolog timing in either document comes from this table.

| Operation | Measured on a 4-core Xeon (SWI-Prolog) |
| --- | --- |
| APE parse of one sentence | about 2.5 ms (tokenise 0.96, parse 1.52, anaphora 0.03) |
| APE restatement | about 1.1 ms |
| Parse and restatement together | about 3.6 ms |
| s(CASP) counterfactual or simulation query (small tests) | 2–66 ms |

Sources: [Response Times: The 3 Important Limits](https://www.nngroup.com/articles/response-times-3-important-limits/), [Observable runtime](https://github.com/observablehq/runtime), [Explorable Explanations](http://worrydream.com/ExplorableExplanations/), [Up and Down the Ladder of Abstraction](http://worrydream.com/LadderOfAbstraction/), [Manipulate](https://reference.wolfram.com/language/ref/Manipulate.html), [Excel recalculation](https://learn.microsoft.com/en-us/office/client-developer/excel/excel-recalculation), [Introduction to What-If Analysis](https://support.microsoft.com/en-us/office/introduction-to-what-if-analysis-22bffa5f-e891-4acc-bf7a-e4645c446fb4).

#### Query protocol

Text, Prolog terms written and read as ASCII, costs no bandwidth that matters. Its cost is code: a term reader and writer, with operators, quoting and escapes, on each side. The protocol sends terms as 32-bit tagged cells, in prefix order, so each side decodes in one pass of a small loop, and a Prolog system can copy the cells straight into its heap. Erlang's external term format and SWI-Prolog's `fast_term_serialized` apply the same idea in bytes (recalled, not checked).

A message is a header word, a request number, and cells. The header holds the type (8 bits), a reserved field (8 bits, written as zero) and the length in words (16 bits).

| Cell tag (3 bits) | Value (29 bits) | Followed by |
| --- | --- | --- |
| VAR | the variable's number within the message, from 0 | nothing |
| INT | a signed integer | nothing |
| ATOM | the atom's number | nothing |
| STRUCT | arity (8 bits) and the functor's atom number (21 bits) | its arguments, in prefix order |
| BLOB | length in bytes | the bytes, four to a word: strings, large integers, floats |

Lists are `'.'/2` structures, and three tags are spare. `supports(X, item42)` takes 3 cells (12 bytes) against 19 bytes of text, so the saving is in code, not bandwidth.

| Message | Direction | Body |
| --- | --- | --- |
| QUERY | to the server | the goal |
| NEXT | to the server | n: send up to n more answers |
| CANCEL | to the server | nothing; the server drops the query's choice points |
| ASSERT, RETRACT | to the server | the fact, and its journal sequence number |
| ATOM | to the server | a name, as a BLOB |
| ANSWER | to the client | one term for each VAR of the query, in the order of their numbers |
| DONE | to the client | a status: 0 no more answers (none at all is failure) or done, 1 error and the error term, 2 cancelled |
| ATOM\_IS | to the client | the atom's number, as an ATOM cell, and its name, as a BLOB; sent in reply to ATOM, and before any message that uses an atom the client has not been told |

Answers come only when NEXT asks for them, so the server backtracks lazily and no buffer on either side grows without bound. The prototype sends these messages over a pipe between the Rust program and SWI-Prolog, its child process, with an encoder and decoder in Prolog of an estimated 100–200 lines and one in Rust.

##### The protocol as built (version 1, 12 November 2026)

Milestone 2 fixed what the text above left open. `prolog/protocol.pl` and `crates/protocol` implement it.

| Point | Rule |
| --- | --- |
| Words | 32 bits, big-endian. The header is type (top 8 bits), reserved (8 bits, zero), and the number of words after the header (16 bits), so the request number is always present and a message holds at most 65,534 cells |
| Message types | QUERY 1, NEXT 2, CANCEL 3, ASSERT 4, RETRACT 5, ATOM 6, ANSWER 7, DONE 8, ATOM\_IS 9 |
| Tags | VAR 0, INT 1, ATOM 2, STRUCT 3, BLOB 4; 5 to 7 spare |
| INT | two's complement in 29 bits: −2^28 to 2^28 − 1; anything wider is a BLOB |
| BLOB | the length counts a first byte that names the content: `s` a string in UTF-8, `i` an integer as decimal text, `f` a float as the shortest decimal text that reads back exactly. Padding bytes are zero |
| Atoms | 0 is `[]` and 1 is `.`, fixed; the server numbers the rest per connection. A STRUCT's functor must be below 2^21. SWI-Prolog's list cell `'[|]'/2` crosses as `.`/2; its distinct atom `'[]'`, its compound `'.'/2` and a STRUCT `[|]`/2 have no lossless form and are refused |
| Variables | numbered within each message by first appearance, from 0; a decoder refuses numbers that skip |
| Requests | the client numbers them; replies carry the number. Each query runs in a SWI-Prolog engine, which computes an answer only when NEXT asks; CANCEL destroys the engine |
| Errors | a well-framed but wrong request gets DONE 1 with the error, and the server carries on; an error term it cannot encode goes back as its printed text. A garbled or cut header means the stream is out of step and nothing after it can be trusted, so the receiving side dies: the server says why and exits with status 1; the client kills the server, and every later call fails with the reason. Nothing restarts it. A clean end of input ends the server with status 0 |
| Output | the server sends the protocol on its standard output; goals that print, to the current output or to `user_output`, go to standard error instead |
| Rust's limits | Rust holds integers in 64 bits, and refuses wider ones from Prolog |
| Depth | a term nests at most 256 compounds deep: an argument is one level below its compound, a list's elements one level below the list however long it is. The server refuses to send a deeper term (DONE 1, `nested_deeper_than(256)`), and the client refuses to decode one. Added 12 November 2026, after a term 1,000 deep from the server overflowed the client's stack; the journal's JSON reader already stops near 60 term levels |

### Claims and beliefs

Nothing that comes from outside is trusted as a fact. An imported document, a web page, a mail, a collaborator's entry, a Wikidata statement, an analysis's result and a model's suggestion all enter as claims: `claims(Source, P)`, the source with its provenance, never `P` itself. The user's own beliefs are what the user has written or adopted. This answers the reviewers' point that knowledge workers deal mostly in who claimed what.

1. **Constraints run on beliefs.** A constraint broken by the user's beliefs is a violation. A constraint broken among claims, or between a claim and a belief, is a disagreement between sources, shown apart and less loudly: it is information, not an error.
2. **Adopting is one click.** Adopting a claim writes an adopt entry that names the claim and its source, so the belief keeps its evidence; retracting is one click too. A suggestion is a claim whose source is the model, so suggestions and claims share one mechanism.
3. **Interrogating is one key.** On any claim, a single key opens questions answered at once from the store: who else claims it, and who claims the contrary; what follows if it is adopted, previewed as a world; where it came from, with its provenance; how this source's earlier claims fared, adopted or retracted; and what the model can find to support or oppose it, among works already in the store.
4. **Sources build a record.** Each adoption or retraction of a source's claim is a fact about that source, so how reliable a source has been is a query, not an impression.

#### As built (milestone 4)

* **Facts on items.** An item states facts (`fact date(buran_flight, 1988)`), or a source's claims (`claim date(buran_flight, 1989) from my notes, conference talk`), stored as `claims(Source, P)`. Adopting (F3) writes an `adopt` entry naming the claim, its item and its source, with P as a belief; F4 retracts the last adoption. Interrogating (F2) answers the five questions above from the store, with the preview of adoption computed in a spare engine.
* **Constraints and derived items are dataflow nodes**, defined by `node_def` facts in the journal and computed by an incrementally tabled `node/2` in `prolog/dataflow.pl`. A constraint's body is matched against beliefs and claims together: a solution resting on beliefs alone is a violation (shown loudly), one resting on a claim a disagreement between sources (shown dimmed). The tables must be shared: the server runs each query in its own engine, and private tables were rebuilt for every query.
* **Dependencies are per call variant**, as milestone 0's spike found: a node is recomputed only when a changed fact unifies with a call it made. A sentence that reads the dates of two named events is not recomputed when a third event gets a date.
* **The planted violation**: before a constraint is kept, its variables are given distinct integers, in every order until its built-ins hold, the other literals are planted as facts, and the constraint is run over them. Failing those, its variables are given values near the body's own numbers (each, one less and one more; from 16 November 2026, since a limit such as `R > 1000` held for none of the small integers, and was refused though it could fire). A constraint that cannot fire is refused.
* **Suppose without APE**: the readings are the world's own facts with one number changed to a number in the text, ranked by how many words name the fact's other arguments, and restated through a generic frame and `label` facts ("the date of Buran's flight is 1989"); Tab gives the next reading. A fact typed as Prolog (a name, then its arguments in brackets) is its own only reading, or has none when the world holds it; read through the world's facts, `cell(fuel, 80)` had become the cell of rent or of food (fixed 17 November 2026). Then revision: each belief that breaks a constraint together with the supposition is retracted in the supposed world only (the supposition is the more entrenched). Revised 12 November 2026: only a belief the supposition directly contradicts, one that breaks a constraint with it and nothing else, is retracted. A violation resting on two or more other beliefs is left in the supposed world, named in the message, because giving up any one of them would repair it and the choice is the user's.
* **Worlds**: a supposition shows the actual world and the supposed one side by side, row for row; `close` returns to the actual world by a `view` entry whose parent is the actual head, keeping the branch; `commit` makes the supposed world actual. A supposition made in a supposed world is shown beside that world, and leaving it, either way, returns to that world: the head it returns to is the parent of its suppose entry, as before, and the memex now knows that head is a supposed world's (30 November 2026: it took it for the actual world's, so dismissing the inner world left the outer world's supposition standing as if it were actual, and named the outer world "actual" in the column beside).
* **The fading hint** to try Suppose on a marked item stops once Suppose has been used four times.

#### Reading controlled English

The author's decision (18 November 2026): the memex reads what the user writes, so that no statement is written twice, once in English and again in Prolog. An item whose text is ACE is read as the statements it makes, as written, with no step to confirm; its text is drawn so that the user sees which text has a formal meaning to the memex. An item whose text is not ACE stays prose, with a quiet hint, at the cursor, of where APE stopped. Facts, claims, rules and constraints are all read.

The reader (`prolog/ace_read.pl`) maps APE's logical form (its DRS) to the notebook's statements. A discourse referent stands for its value: a noun phrase is a goal on it ("the date of X" is `date(X, R)`; "the income", with no owner, is the box `box(income, R)` when R stands for a value: it is a number, a string, a sum or a variable, or it is compared; any other referent is a thing, and its noun the thing's kind, so "Nemo is a fish" is `fish(nemo)`), and "is" makes two values one, or computes one ("R is A + B"). So a fact, a rule's body and a constraint's body come from one mapping. A text is read whole or not at all: every condition of the DRS must be one the mapping knows, so a reading never states less than the text says. A rule concludes one goal, with the sums that give its value, about what its condition names: "Every fish has a fin" (some fin for each fish) is not read, nor is a fact about a thing with no name, such as "A fish is an animal" (one fish, unnamed).

| ACE | Read as |
| --- | --- |
| The date of Buran-flight is 1988. (Buran-flight's date is 1988.) | the fact `date(buran_flight, 1988)` |
| The income is 2000. | the fact `box(income, 2000)`, a box |
| Buran is a:reusable. · Buran-flight follows Energia-launch. | the facts `reusable(buran)` · `follow(buran_flight, energia_launch)` |
| Nemo is a fish. | the fact `fish(nemo)`, a kind |
| Every fish is an animal. (Every fish swims.) | the rule `animal(A) :- fish(A)` (`swim(A) :- fish(A)`) |
| No fish is a bird. | the constraint `false :- fish(A), bird(A)` |
| Talk-notes says that the date of Buran-flight is 1989. (claims, states, believes, reports) | the claim `claims("Talk-notes", date(buran_flight, 1989))` |
| If the income is X and the rent is Y then the rest is X - Y. | the rule `rest(A) :- box(income, B), box(rent, C), A is B-C` |
| If the rent is X and the food is Y and the income is Z then X + Y =< Z. | the constraint `false :- box(rent, A), box(food, B), box(income, C), \+ A+B =< C` |
| It is false that the rent is greater than the income. | the constraint `false :- box(rent, A), box(income, B), A > B` |
| The lead of Well-3 is not 18. (The owner of Well-3 does not swim.) | the constraint `false :- lead(well_3, 18)` (`false :- owner(well_3, A), swim(A)`), as "It is false that the lead of Well-3 is 18." reads |
| Nothing has more than 1 date. | the constraint `false :- date(A, B), date(A, C), B \== C`: one date at each time (§ Time) |
| Nothing has more than 1 value. | the constraint `false :- box(A, B), box(A, C), B \== C`: a box holds one value at each time, since "the value of X" is the box `box(X, R)` |
| What was the lead of Well-3 in 2024? · When is the lead of Well-3 12? · What is the latest lead of Well-3? | questions about time: `lead(well_3, A), holds_at(lead(well_3, A), 2024)` · `lead(well_3, 12), holds_at(lead(well_3, 12), T)`, answered by T · `lead(well_3, A), latest(lead(well_3, A))` (§ Time) |
| The lead of Well-3 is 18 in March. (in 2024, on 2024-03-15) | the facts `lead(well_3, 18)` and `holds_at(lead(well_3, 18), march)` (`2024`, `date(2024, 3, 15)`); a claim's time is claimed with it (§ Time) |
| What is an animal? (Who swims? Which animals swim? What is the date of Buran-flight?) | a question: every answer, each by its label if it has one, sorted, or none: `findall(N, (animal(A), (label(A, L) -> N = L ; atomic(A) -> atom_string(A, N) ; N = A)), Ns), sort(Ns, S), (S == [] -> Answer = none ; atomic_list_concat(S, ', ', Answer))` |
| Is Nemo an animal? (Does Nemo swim?) | a question of whether: `animal(nemo) -> Answer = yes ; Answer = no` |

A proper name is an entity: its letters in lower case and its hyphens made underscores (Buran-flight is `buran_flight`), as the notebook's names are; a name the notebook gives through APE's user lexicon (`lexicon_of`) comes back as the entity it names. Each statement goes to the memex as the text of the command that states it (`fact`, `claim`, `rule`, `constraint`), so a statement read is checked as one typed is: a constraint read is still tried against a planted violation, and the memex says what the commands said (a constraint kept, a statement refused, and why).

A question is answered under its item, and its answer follows the facts as derived text does; the item keeps the question as written. ACE gives "the" and "a" alike, so a question of a noun that is a box of the world ("What is the income?") asks for the box's value, `box(income, A)`; the memex gives the reader the world's box names as it gives its rule names. In a question, a plural ("Which animals swim?") asks of its kind as the singular does. ACE has no plural after "are", so a question APE rejects is tried once more with each plural after "are" made singular ("Which things are animals?" as "Which things are an animal?", which asks the same, since each thing asked of must be one); a statement is not, as "Nemo and Dory are an animal" says they are one animal together. "Thing" asks of anything: it is no kind.

A rule's value has a name of its own. "If the income is X and the rent is Y then the rest is X - Y" defines `rest(A)`, not the box `box(rest, A)`, because a rule may not read what it defines (a rule for `cell` that reads `cell` is recursive, and refused). So "the rest" is read as `rest(A)` wherever a rule of one argument named `rest` is in the world, or in the same text; elsewhere it is the box.

The memex reads an item's text when the user pauses, not at the keystroke, because APE takes about 1.4 s to start (measured). After a second with no event, the window takes the pause a step at a time (`App::pause_step`): it writes what is pending, sends a part of APE's user lexicon, or reads one item's text. It stops at the next event, so a key waits for one step at most, and text is read only while the user pauses; it takes the rest at the next pause, and all of it when it closes (`App::idle`). The window starts APE as it opens (`App::start_parser`), and writing text starts it otherwise, so it is ready by the pause. A lexicon of 10,000 names takes about 28 steps of under 50 ms each, and a key pressed during a step took under 90 ms in all (measured, 24 November 2026). A reading is recorded by an `edit` entry of op `read` (§ The journal format); when the text changes, the entries of its last reading are retracted and the text is read again, and an undo or a redo reads again each item whose text it changed. An item whose text is read is drawn in cyan. Only text typed is read: an imported document is a source's claims.

As built (18 November 2026): the reader and its tests (`prolog/tests/test_ace_read.pl`); `Ace::read_with`; the memex's reading (`crates/memex/src/actions/reading.rs`) and its tests (`crates/memex/tests/reading.rs`). Not done: text written and not yet read when the memex crashes waits until it is edited again.

#### Testing claims

A claim is tested by the cheapest check that could refute it. These checks come from the author's “Popper” project, which routes each claim of a physics paper to such a judge; it has 105 passing tests but no measured rate of catching errors yet. The mechanisms below are proposed.

| Check | How | Rulings |
| --- | --- | --- |
| **The quote** | every imported claim keeps the verbatim span it came from and the hash of the source; the check ignores spaces, hyphens and case | quoted, or misquoted when the span is not in the source |
| **The source** | the memex fetches the source itself by its identifier (a DOI through Crossref, or an address), never trusting a copy that came with the claim, and records the hash of what it read | quoted, misattributed, not found, unavailable, or retracted |
| **The provenance** | a claim counts as evidence for a belief only if its source rules quoted; a source's support for its own claims, such as a paper's own data, counts as weak | gated, with the reason shown |
| **The weakest link** | every premise of a derived belief names its origin: a source, a constant, or an assumption with its reason. The belief takes the weakest ruling of its premises and lists every assumption it rests on | the weakest ruling, with the assumptions |
| **What is left open** | a relation that depends on a parameter the source does not state is tested over that parameter's range, as a family of worlds | holds, fails, or underdetermined, with the range over which each holds |
| **Independence** | corroboration counts only from sources independent by provenance: not the same author, data or upstream source | independent, or not |
| **Gaps shown** | each kind of claim routes to the checks that can test it; a kind that no check covers, such as an interpretation, shows as unchecked, never as passed | unchecked |
| **The checks themselves** | every constraint the user adopts is tried against a planted violation, to show that it fires | fires, or broken |

The rulings are facts about claims, so they are queried, shown and compared like any others, and each records the hash of what it examined. Uncertain values follow the Uncertainty section, which keeps a bound and a standard deviation apart as Popper's judges do.

As built (milestone 6), two checks of the table above:

* **The quote check** (`check quote`): an imported item's text, as plain text, must appear in the plain text of the document it came from, ignoring spaces, hyphens and case. It rules `quoted` or `misquoted`.
* **The source check** (`check source`): the DOI an item states (`doi(E, "10.…")`) is fetched from Crossref by the memex itself. It rules:
  * `not_found` for a 404;
  * `unavailable` when nothing usable came back;
  * `retracted` when Crossref lists a retraction in `updated-by`;
  * `misattributed` when the item states a title (`title(E, "…")`) that differs, beyond spaces, hyphens and case;
  * else `found`.

Each ruling is a fact `ruling(Item, Check, Ruling, Hash)`, with the hash of what was examined.

#### Falsifiability of formal claims

A claim written in Prolog, by hand or through APE, can be measured for how it could be refuted, after Popper's *Logic of Scientific Discovery*. This section is written for an implementer. The measures are proposed; none is built or measured.

**Notation.** H is the program of the user's beliefs: rules, facts and constraints (denials, `false :- ...`). C is the claim, a goal. An observation is a ground atom of an observable predicate. O is a finite set of observations, and k is its size.

**1. Declare the observation vocabulary first.** Prolog's closed world makes every unproved atom false, so without open predicates every claim looks decided. Each predicate is therefore declared, as an adopted fact, to be one of:

- *observable*: the world supplies its facts, as `observable(p/2)`;
- *theoretical*: open, but not observed directly, as `theoretical(q/1)`;
- *closed*: defined by H alone.

Each argument of an open predicate has a domain: a finite list of values, an integer range, or the reals, as `domain(p/2, 1, colour)` with `colour` enumerated. The declarations are claims about the world in their own right, and the rulings below hold only relative to them. A tool generates one `#abducible` line of s(CASP) for each open predicate.

**2. Restrict to one model where possible.** A program without negation through a cycle (a *stratified* program) has one model, so “C fails” means the same in every model. The measures below assume H is stratified, which a static check of the predicate dependency graph establishes. For an unstratified H, s(CASP) finds a model in which C fails, not that C fails in all, and the ruling must say “in some model”.

**3. The measures.**

| Measure | Definition | Procedure | Result |
| --- | --- | --- | --- |
| Compatible | some O consistent with H lets C hold | query `?- C.` with open predicates abducible | compatible, incompatible, or unknown within the budget |
| Independent | some O over the open predicates, observable or theoretical, consistent with H, makes C fail | query `?- not C.` with all open predicates abducible; s(CASP) returns the abduced atoms in its justification. Confirm by adding them as facts, turning abduction off, and checking that `?- C.` fails | independent, or entailed by H (the claim restates its premises) |
| Refutable | the same, with O over observable predicates only | as above, with only observable predicates abducible | refutable, or not empirical relative to the vocabulary (only theoretical facts could refute it) |
| Characteristic number k | the size of the smallest refuting O; Popper's dimension is k − 1 | iterative deepening on n = 1, 2, …: enumerate sets of n observations, only over atoms that C depends on through the dependency graph; for each, add it to H, reject it if a denial fires, and test that C fails, with SWI-Prolog's tabling for speed. Stop at the first falsifier or at the budget | k = n with its falsifier; or k > n, exhausted, for finite domains; or unknown above n |
| Numeric dimension | for a law with real parameters, the number p of parameters a fit can adjust; then k = p + 1 | outside Prolog, in the analysis tools: sample points, and take the numerical rank of the law's Jacobian with respect to its parameters | p and k, marked as a numerical estimate |
| Needed premises | each premise h of H that C's justification uses matters | for each such h: recompute compatibility and k with H without h | needed, or idle |
| Comparative strength | claim A is at least as falsifiable as B when every falsifier of B also refutes A, which holds when A entails B under H | query `?- A, not B.` with abduction; no model means A entails B | stronger, weaker, equivalent, or incomparable |
| Immunisation | adopting hypothesis h rescues claim C from a falsifier found before | every falsifier found is kept as a fact; when h is adopted, re-test C against the stored falsifiers under H with h | the falsifiers that h defeats, shown beside the adoption |

**4. Records.** Each result is a fact, `falsifiability(Claim, Measure, Result, Bound, Budget, Engine)`, citing the hash of the part of H it used, so the dataflow graph recomputes it when that part changes. A falsifier opens as a world, “suppose these observations”, in which the user sees the claim fail. Searches run in the background with a budget, outside the 0.1 s limit; a result arrives when it is ready, and a bound is always shown as a bound.

**5. Engine notes.** Run s(CASP) with `--forall=sasp` until its issue #13 is fixed. Use SWI-Prolog with tabling for the enumerations of stratified programs; reserve s(CASP) for abduction and for unstratified programs. The general problem is undecidable, since Prolog is Turing-complete, so every procedure is bounded by its domain and its budget.

**6. Tests to build first.** Each has a known answer and a planted fault.

1. A claim that restates a fact of H is ruled entailed, not independent.
2. “All swans are white”, with `swan/1` and `black/1` observable over a domain of three birds, has k = 2: one bird that is a swan and black. Making `black/1` closed and empty makes the claim not refutable.
3. A claim that mentions only theoretical predicates is independent but not refutable.
4. A premise that the claim's justification never uses is ruled idle.
5. A straight line through points with small integer coordinates has k = 3; adding a third parameter makes k = 4.
6. After the black swan is observed, adopting “black birds are not swans” is flagged as defeating that falsifier.
7. Each test is also run with its procedure broken on purpose, as Popper's judges are, to show that the test fails.

#### Uncertainty

A measured value without its uncertainty is half a fact. The memex holds four kinds of not-knowing, and keeps them apart, because each is a different question: how far off a number may be, how likely each alternative is, which alternatives exist, and how far a vague word applies. The mechanisms below are proposed; they follow the Guide to the Expression of Uncertainty in Measurement (GUM, JCGM 100:2008) and its supplement on Monte Carlo (JCGM 101:2008), the standards that metrology uses.

| Kind | Held as | Propagated by | Answers |
| --- | --- | --- | --- |
| A bound | `interval(Low, High, Unit)` | interval arithmetic, relational as in CLP(BNR), which SWI-Prolog offers as a pack (recalled) | guaranteed bounds; wide, because intervals forget that two inputs are the same quantity |
| A measurement | `measured(Value, StandardUncertainty, Unit)`, with degrees of freedom and covariances where known | the GUM's first-order law of propagation, when the model is nearly linear | a value and its standard uncertainty, as journals expect |
| A distribution | `distribution(Kind, Parameters, Unit)`, or samples in a blob | Monte Carlo, after the GUM's supplement: a fixed number of samples from a seed kept in the journal, so a run repeats exactly | intervals and probabilities for models far from linear |
| Competing alternatives | worlds, each with a weight | weighted worlds, as probabilistic logic programming weighs facts (ProbLog; recalled) | the probability of a claim across alternatives |
| A vague term | a membership function for a predicate such as “early” or “large” | fuzzy logic: degrees of truth combined by its connectives | how far a vague claim holds; never read as a probability |

1. **One rule chooses the method.** Bounds alone give interval arithmetic; measurements through a nearly linear model give the GUM's law; anything else numerical gives Monte Carlo; discrete alternatives give weighted worlds; vague terms give fuzzy degrees. The choice is shown with each result, so the reader knows what an interval means.
2. **Correlation is kept.** Inputs that share a cause carry their covariance, or come from one sampled source, since ignoring correlation is the commonest error in propagating uncertainty.
3. **Constraints become three-valued.** A constraint over uncertain values is satisfied for every value, violated for every value, or possibly violated, the last with its probability where one is known. A possible violation shows in outline, a certain one filled, both in a highlight colour.
4. **Charts show it.** Error bars and intervals on a common scale; a distribution as a small density curve; in an A/B comparison, the overlap of two worlds' distributions.
5. **Imports carry it.** Results from Python, R or Julia bring their uncertainties and covariances, or their samples as a blob.

Large Monte Carlo runs belong in the analysis tools, whose samples are then imported; the memex runs small models only.

#### Time (decided 2 December 2026)

The author's decision: not every fact holds for all time; some are about a point in time, and the notebook must say which. Until now every fact was timeless. So two readings of one well, taken a year apart, broke "Nothing has more than 1 lead" as if they were two values at once (the tutorial's own example: the council's 9 of 2023 against the lab's 18 of 2024).

**What has a time.**

| Kind | Example | Its time |
| --- | --- | --- |
| Timeless | `Every fish is an animal.`, a label | none |
| A state | the lead of Well 3 is 18 | when it holds; often known only at a point, as a reading is |
| An event | the lab tests Well 3 | when it happens |
| A claim | Council says that the lead of Well 3 is 9 | two: when it was said, and when what it says holds |

The record has a time of its own: when something was written. The journal and the sealer keep it, and it is not a fact's time, since a reading written today may be of last March. Databases with time keep the two apart, as valid time and transaction time (Snodgrass; recalled). Worlds are another axis again: a world is an alternative, and time runs inside each world.

**How a time is stated.** A fact's time is a second fact beside it, `holds_at(F, T)`: `lead(well_3, 18)` with `holds_at(lead(well_3, 18), march)`. The fact is unchanged, so every query, rule, view and constraint that reads it still does; the time adds to it and never replaces it. The name is the Event Calculus's (Kowalski and Sergot 1986; recalled). A fact with no `holds_at` is timeless, as every fact was before. A claim's time is part of what is claimed: `claims("Council", holds_at(lead(well_3, 9), 2023))`.

| Time | Written | Example |
| --- | --- | --- |
| A year | an integer of four digits | `2024` |
| A month, of no year given | its name, in lower case | `march` |
| A day | `date(Y, M, D)`, as views write dates | `date(2024, 3, 15)` |
| Some time before the text was written | `past` | from the past tense, below |

Two times are **apart** when they cannot overlap: two different years, two different months, two different days, a year and a day of another year, a month and a day in another month. Any other two times may coincide: a year and a month (March of which year?), and `past` with anything.

**Constraints over time.** A constraint that a thing has one value ("Nothing has more than 1 lead") holds at each time, not over all time: two readings at times that are apart are a change, not a conflict. Every constraint holds at each time, as every body the reasoner proves does (§ Rules over time): a reading above the limit breaks "It is false that the lead of Well-3 is greater than 15" whenever it was taken. From 2 to 4 December 2026 the reader wrote the one-value constraint with a guard, `coincide(F, G)`, which holds when F and G may hold at one time: one of them has no time, or some time of F and some time of G are not apart. Rules over time made the guard redundant, and the reader no longer writes it. `coincide/2` stays the reasoner's own (`prolog/dataflow.pl`), as a journal keeps the constraints read with it, and a constraint written in Prolog may still use it.

A timed fact against a timeless one may coincide, and stays a conflict, as before. § Uncertainty's three-valued constraints would call it a possible violation; they are not built, so until they are it shows as a violation or a disagreement.

**Reading time.** ACE already parses a time phrase on a verb: "The lead of Well-3 is 18 in March." gives `modifier_pp(A, in, named('March'))` on the state A (measured, APE 6.7). The reader reads three such phrases: a month (`in March`), a year (`in 2024`), and a day written as ISO 8601 (`on 2024-03-15`, which APE reads as the subtraction 2024 − 3 − 15; after `on`, the reader reads that shape as the day). A time phrase on a verb gives a `holds_at` for each fact that verb states. Any other phrase, such as `in Kestrel-Vale`, is still not read, and so neither is its text. "In March 2024" and a time phrase at the start of a sentence are not ACE (measured).

**The past tense.** ACE has only the present tense (measured: APE refuses "tested", "will test", "has tested"). A sentence in the simple past is read as the same sentence in the present, with the time `past` on each fact its past verb states, unless the sentence names a time of its own: "The lead of Well-3 was 18 in March." is `lead(well_3, 18)` at `march`, and "Nemo swam." is `swim(nemo)` at `past`. The memex respells each past form APE stops at as the present, and asks APE again, as the reader already does for plurals in questions; APE itself is unchanged. The future, the perfect and the past progressive are not read.

**Questions about time.** A question may name a time ("What was the lead of Well-3 in 2024?"), ask for one ("When is the lead of Well-3 12?", answered by the time), or ask for the latest reading ("What is the latest lead of Well-3?"), which APE reads as the superlative of "late". A question in the past with no time of its own ("What was the lead of Well-3?") asks of a fact at any time. "The latest" is a goal of the reasoner's, `latest(F)`: F holds at a time, and no fact of its slot (its name and each argument but its last) holds at a time known to be later. It reads beliefs, as a question's answer does. Years and days are ordered, a year before a day of a later year; a month with no year, and `past`, are not, so two such readings are each the latest. "The latest" is read only in a question: stated, it would store a fact named `latest`.

**Not built.** The time of a claim's saying ("Council says in 2023 that …" gives the time of what is said, not of the saying); when a state stops holding; a rule whose condition has a time phrase ("If the lead of X is Y in 2024 then …", not read); a negation at a time (a negation reads its goal at any time); "now" (not ACE); and imported documents, which are not read at all (§ Reading controlled English), so the past tense of their prose gives no claims until they are.

**The journal.** Unchanged: a `holds_at` fact is a term in the existing `facts` bodies, and `coincide/2` and `time_ref/4` are the reasoner's, as `fact_ref/3` is. A constraint keeps the body it was read as: one read from 2 to 4 December 2026 has the guard, and any other has not. Each holds at each time (§ Rules over time), and the two differ only as that section says.

As built (2 December 2026), step 2: `holds_at` facts, `coincide/2` and `times_apart/2` in `prolog/dataflow.pl` (the months in `prolog/calendar.pl`, which the reader shares); the reader's time phrases and its guarded one-value constraint (`prolog/ace_read.pl`); Suppose offers no reading that changes a time (`crates/memex/src/reason.rs`, `is_meta`). Tests: `prolog/tests/test_server.pl` (unit `time`), `prolog/tests/test_ace_read.pl`, and `crates/memex/tests/reading.rs` (`readings_at_different_times_are_a_change_not_a_disagreement`).

As built (2 December 2026), step 3: `prolog/past.pl` respells a past form APE stops at as its verb's present forms, the singular first, and keeps the one after which APE reads further; each text tried is parsed once, at most ten verbs a text. A past form is an irregular past from a list of common English verbs (recalled; a test checks that each is a verb of the lexicon, which found three that are not: awake, become, strive), a past participle of the lexicon (`tv_pp/2`, the past of every regular transitive verb), or a regular past of a verb of the lexicon (an intransitive one, as "arrived"). The reader marks each respelled verb `past` unless it has a time phrase, and does not read the text if a respelled verb states no fact: a negation ("did not", which is not respelled), a passive ("was tested by"), a rule or a question in the past stays unread, never read as the present. A verb of saying ("said") is respelled but marks nothing, as the time of the saying is not stated. Each mark names the verb by its sentence and token, as APE numbers them in the DRS. Until 5 December 2026 it named the sentence and the verb's lemma alone, so a verb of the same lemma in the present in that sentence was read as past too: "The lead of Well-3 was 18 and the lead of Well-4 is 12." gave the 12 the time `past`, and a past rule with a time of its own, "If Nemo swam in 2024 then Dory swims.", was not read (measured). Measured, one run each: "The lead of Well-3 was 18." reads in 18 ms (the present, 2 ms); six sentences each in the past, 66 ms; a sentence still not ACE after respelling, 21 ms. Reading is one step of a pause, so a key waits for it.

As built (2 December 2026), step 5: questions about time, as above; `latest/1` and `time_before/2` in `prolog/dataflow.pl`; the reader's questions (`prolog/ace_read.pl`). Tests: `prolog/tests/test_ace_read.pl` (a question asks of a time; the latest is asked, not stated), `prolog/tests/test_server.pl` (the latest reading is the one no other follows), and `crates/memex/tests/reading.rs` (`questions_ask_of_time`).

**Order of work**, each step a commit with its tests: (1) this section; (2) `holds_at`, `coincide/2` and the reading of time phrases; (3) the past tense; (4) Claude's suggested rewrites of free English into this English (§ Claims and beliefs, item 2, and `docs/translator.md`); (5) questions about time; (6) rules over time.

#### Rules over time (decided 3 December 2026)

The author's decision: a rule holds at each time, as a constraint does. Its conclusion holds at a time at which every one of its conditions holds, and a condition with no time holds at every time. So, with "If the repair is X and the survey is Y then the cost is X + Y.", a repair of 1200 in 2024 and a survey of 400 in 2024 give a cost of 1600 in 2024; a survey of 400 in 2025 gives no cost, since no time is known at which both hold; a survey of 400 with no time gives a cost of 1600 in 2024. A rule whose conditions all have no time concludes a fact with no time, as before. Databases with time call this sequenced semantics: a query is answered as if at each time on its own (Snodgrass; recalled).

The same holds for every body the reasoner proves: a constraint's, a question's, a view layer's, and a goal that `find` asks. Its conditions must hold at one time. So "It is false that the cost is greater than the fund" compares a cost and a fund of one time. Before this change it compared a cost of 2024 with a fund of 2025, so the sentence of § Time, that every other constraint holds at each time, was false of a constraint with two conditions.

**The time of a proof.** A fact holds at the times its own source states for it: a belief at the times the user holds (`holds_at`), a claim at the times the same source claims, and a fact with none at every time. A conjunction holds at the times its two parts share: the narrowest time that lies within both, as a day lies within its year and its month, and any time within `past`. A year and a month (March of which year?) share both, which are kept as the two. Times that are apart share none, and the proof fails. A negation, `findall/3` and `forall/2` read their goals at any time, and add no time.

**A conclusion's time.** A fact that a rule concludes holds at the times of the proof that concludes it. `holds_at(F, T)` is proved of a concluded F as of a stated one, so "What is the cost in 2024?", which the reader reads as `cost(A), holds_at(cost(A), 2024)` (measured), is answered, and `latest/1` and `coincide/2` see a concluded fact's times. A fact both stated and concluded has the times of each.

A `holds_at` fact has no time of its own, so a body that names times may compare them: the tutorial's `holds_at(lead(well_3, A), 2024), holds_at(lead(well_3, B), 2025)` compares two years. A body that also names the facts themselves, `lead(well_3, A), holds_at(lead(well_3, A), 2024), lead(well_3, B), holds_at(lead(well_3, B), 2025)`, asks for both readings at one time, and fails. To compare times, name the times alone.

**How it is built.** Each of the reasoner's three provers (`prove`, by which `beliefs` also proves, `holds_all` and `proved`, in `prolog/dataflow.pl`) carries the times of a proof beside it. A fact's times are found by a hash of the fact, in an index (`time_ref/4`) that the server keeps as it stores and erases each `holds_at` that the user holds or a source claims. Finding them among every fact took 0.5 ms a fact with 20,000 timed facts, as SWI-Prolog's index on an argument does not reach inside compounds of different functors; by the hash, 3 µs a fact (measured, one run each, SWI-Prolog 9.2.9, the Nix shell's; 9.0.4 gave 0.53 ms and 2 µs).

The guard `coincide/2` that the reader writes for the one-value constraint is now implied: two readings at times that are apart share no time, so the proof fails. The guard differs only in that it reads every source's times of a fact, where a proof reads the fact's own source. So a reading with no time of its own holds at every time and conflicts with one of 2023, even when another source gives the first a time of 2024; the guard passed it. The reader stopped writing the guard on 4 December 2026, at the author's request.

As built (3 December 2026): the provers' times, `times_shared/3`, `meet/3` and the index `time_ref/4` in `prolog/dataflow.pl`; `prolog/server.pl` keeps the index as it stores and erases each fact. Tests: `prolog/tests/test_server.pl` (unit `rules_over_time`, 12 tests, of which 11 failed before the change; the twelfth, that a negation reads its goal at any time, records a choice the code before made too) and `crates/memex/tests/reading.rs` (`a_rule_holds_at_each_time`).

`beliefs/1` was a fourth copy of the same interpreter, which this change had to edit with the other three; it is now a proof by `prove/3` whose seqs are not wanted (a commit of its own, after the change).

As built (4 December 2026): the reader writes the one-value constraint without the guard (`prolog/ace_read.pl`). Tests: `prolog/tests/test_ace_read.pl`; `prolog/tests/test_server.pl` (unit `time`, which checks each of its cases with and without the guard, and `a_reading_has_the_times_of_its_own_source`, the case where they differ); and `crates/memex/tests/reading.rs` (`a_reading_has_the_times_of_its_own_source`, which failed before the change).

**Not** (5 December 2026). "The lead of Well-3 is not 18." reads as "It is false that the lead of Well-3 is 18." does, the author's request: "It is false that" is not how people write. APE reads the first as "There is a lead X1 of Well-3. It is false that X1 is 18.", which the reader read as nothing before (measured), since the noun stands outside the negation. The reader now moves into a negation the nouns it uses, and the nouns those use. It moves none where a verb outside uses them too: "The owner of Well-3 swims and the owner of Well-3 is not Nemo." is not read, as its constraint would drop that the owner swims. For the same reason "The lead of Well-3 is 12. The lead of Well-3 is not 18." is not read: APE reads the second lead as the first (measured). A time phrase reads as in any negation: "The lead of Well-3 was not 18 in 2024." is `false :- lead(well_3, 18), during(2024)`. A negation of a name, "Nemo does not swim.", read before and reads as it did. Two readings differ from what a reader might expect. "A ball is not red." reads as "No ball is red.", as "It is false that a ball is red." does; APE's own reading is that some ball is not red, which the notebook cannot state, as it states no fact of a thing with no name. "The lead of Well-3 was not 18.", with no time of its own, is not read, as "It is false that the lead of Well-3 was 18." is not. The author decided (5 December 2026) that this is right: such a sentence is about one reading, and is refused unless it names that reading's date. The memex says why: `not read: it is in the past and names no date; say when, as in "in 2024" or "on 2024-03-15"`. It says the same of any text in the past that names no time where the notebook reads none, if the text reads in the present, as a rule in the past ("If Nemo swam then Dory swims.") does; with a date, such a text reads. "Did not" reads the same way: it is respelled as "does not" or "do not", and the verb after it is marked past, as any past form's verb is (§ Time, as built, step 3, which until 5 December 2026 left "did not" not ACE). "Nemo did not swim in 2024." is `false :- swim(nemo), during(2024)`. "Nemo did not swim." is not read, so it never says that Nemo never swims. APE reads "doesn't" and "isn't", but not "didn't" or "wasn't" (measured).

#### More of time (decided 4 December 2026)

The author's decisions, for the five parts of time that § Time left unbuilt. Each is measured against APE 6.7 where it says what APE parses.

**When a state starts and stops.** A time may be a span, `span(From, Until)`: it starts at the start of From and stops as Until begins; either may be `open`. The reader reads four phrases that APE parses and reads nothing of today (measured): "from 2024" is `span(2024, open)`; "until 2025" and "before 2025" are `span(open, 2025)`; "after 2024" is `span(2025, open)`, and "after 2024-03-15" `span(date(2024, 3, 16), open)`. "From 2024 until 2025" is `span(2024, 2025)`: all of 2024. A span's ends are years and days; a month of no year has no order, so a span with one is not read. "To" is not read, as "from 2024 to 2025" may or may not include 2025; "since", "now" and "today" are not ACE (measured; "now" is below). Nothing persists: a reading with no span holds at the time it states and no other, as before. So a repair of 2024 and a survey of 2025 still give no cost, and adding a fact never takes an answer away. The author chose this over the Event Calculus's inertia, under which a reading holds until the next one of its slot begins, and the repair of 2024 would give a cost in 2025.

Each year, day and span covers a run of days. Two such times are apart when their runs do not overlap, one lies within another when its run lies inside the other's, and two meet in their overlap, written as the narrowest time: 2024 and `span(2023, 2026)` meet in 2024, and `span(2024, 2026)` and `span(2025, 2027)` in 2025. One is before another when its run ends before the other's starts, so "the latest" orders spans too. A month of no year is apart from no span, and `past` from nothing, as before.

**A time phrase in a body.** In a rule's condition or conclusion, a constraint, a question or a negation, a time phrase reads as the goal `during(T)`, which holds at T and at no other time. With § Rules over time, the conditions then hold at a time within T, and so does the conclusion. "If the lead of a well is greater than 15 in 2024 then the well is unsafe." is `unsafe(A) :- well(A), lead(A, B), B > 15, during(2024)`: the well is unsafe in 2024, or on the day in 2024 that a reading names. A time phrase on the conclusion joins the body the same way, and a time named twice is one goal (measured: the three placings give one rule). Two conditions at times apart share no time, so such a rule could conclude nothing (the author's decision). The reader does not read it, and marks it as unread, rather than keep a rule that never holds; APE also reads a second "the lead of Well-3" as the first lead, so "If the lead of Well-3 is A and the lead of Well-3 is B then the fall is A - B." is `fall(A) :- lead(well_3, B), A is B - B` (measured). To compare two years, name the times in Prolog, as the tutorial's `holds_at(lead(well_3, A), 2024), holds_at(lead(well_3, B), 2025)` does. "It is false that the lead of Well-3 is 18 in 2024." is the constraint `false :- lead(well_3, 18), during(2024)`. "What was the lead of Well-3 in 2024?" becomes `lead(well_3, A), during(2024)`. A reading of 2024 answers it, as before, but now so does a reading of a day in 2024, a span over 2024, or a reading with no time. Before, only a reading stated at 2024 itself did. "When is the lead of Well-3 12?" still asks for the times stated.

**A negation at a time.** A negation in a body is read at the times of the goals before it: `\+ G` holds at each of their times at which no proof of G holds. So `tested(W), \+ unsafe(W)` holds in 2024 for a well tested in 2024 and unsafe in 2025. A negation first in a body is read at every time, as before. `findall/3` and `forall/2` still read their goals at any time. The reader reads no negation in a rule's condition, with or without a time (measured), so a negation at a time is written in Prolog, where the writer puts its goals in order: `tested(W), during(2024), \+ unsafe(W)` asks of 2024 alone.

As built (step 3): `prolog/dataflow.pl` proves `during/1` in each of its three provers, and proves a conjunction goal by goal at the times the goals before it leave. `times_apart/2` moved to `prolog/calendar.pl`, since the reader now uses it too. A question or constraint read before keeps its goals: `holds_at` is still proved as before.

**Now.** "Now" and "today" are not ACE (measured). The memex replaces each with the day it reads the text, before APE, in a statement and a question alike: "The lead of Well-3 is 12 now." written on 4 December 2026 is read as "… on 2026-12-04.", and "until now" as "until 2026-12-04". A reading is kept in the journal as it was read, so replay gives the same findings; to ask again on a later day, edit the question (the author's decision). The day is the computer's local date. The past tense is then read as before that day, `span(open, date(2026, 12, 4))`, in place of `past`; a reading kept with `past` keeps it.

As built (step 4): `prolog/now.pl` respells "now" and "today" in lower case and outside strings; a name such as Now-1 is left as it is. "Now" at the start of a sentence is not read, since "On 2026-12-04 the lead of Well-3 is 12." is not ACE (measured). The memex gives the reader the day it reads on (`Reasoning::day`, which tests fix); with none, the reader takes the computer's local date from Prolog. A question in the past still asks of any time stated, and a rule in the past is still not read.

**When a claim was said.** "Council says in 2023 that the lead of Well-3 is 9." is not ACE: APE fails at "2023" (measured). The memex takes the time phrase out from between the verb of saying and "that", reads the rest, and gives the claim that time. Each fact the claim states then holds at 2023 unless it names its own time (the author's decision): `claims("Council", holds_at(lead(well_3, 9), 2023))`. A past tense in it holds at the saying too: "Council said in 2023 that the lead of Well-3 was 18." gives 2023. The author decided this on 18 December 2026: "If I say something holds from 2023 to 2024 that does not mean it holds before 2023!" On 4 December this sentence said that a past holds before the saying, `span(open, 2023)`. The saying is kept as the user's fact `said_at("Council", lead(well_3, 9), 2023)`, since the user is the one who states when the council spoke. A claim with no time of saying stays as before.

As built (step 5, 17 December 2026): `prolog/said.pl` takes the phrase out where APE stops, in the loop of `prolog/past.pl` that respells a past form, as one text may need both: in "Council said in 2023 that the lead of Well-3 was 18." APE stops at "said", then at "2023", then at "was" (measured). The verb of saying gets the conditions APE gives the same phrase in "Someone says something in 2023.", so the reader reads the time with the grammar it reads every time with, and any phrase it reads after a verb works here: a year, a month of a year, a day, a clock time, a weekday, a month, now, and a span. APE does not stop at the same place for each verb: after "says in" it stops at the time, but it reads "reports on 2023-03-15" and stops at "that" (measured). So the verb is found in APE's own echo of the sentence, which numbers the tokens as the DRS does: it is the last verb of saying before the stop with a preposition after it. Each claimed fact with no time of its own is claimed at the time of saying too, and each claimed fact gives the user's fact `said_at/3`, the fact as the claim states it. A fact in the past is claimed at the time of saying too: "from 2023 until 2024" gives `span(2023, 2024)`. As first built it held before the saying, as the decision of 4 December said, and before a span's start, or before its end where the span had no start. The author first kept those two choices for spans, then found them wrong the same day (18 December 2026), and the reader now holds every past at the time of saying. A phrase that is not one time is not read: a place ("in Room-1") or two times ("in 2023 in 2024"). A phrase that APE reads as more than phrases on the verb is left in place, so the text stays not ACE: taken out, "in 2023 and Lab-2 swims" would drop that Lab-2 swims (checked by breaking the guard). A claim within a claim ("Council says in 2023 that Lab-2 says that Nemo swims.") is not read, as it was not with no time. The paraphrase is of the text with the phrase taken out, as it is of the past respelled as the present: "Council says that a lead of Well-3 is 18." Measured, the mean of five runs each: "Council says in 2023 that the lead of Well-3 is 9." reads in 7.2 ms, against 2.4 ms with no time of saying; with a past in each, 12.8 ms against 10.4 ms. The loop's export was renamed from `respelled_past/4` to `respelled/4`, and the reader's `marked_past/3` to `marked/3`, as each now does more than the past. Tests: `prolog/tests/test_ace_read.pl` (three new tests, and the box rule's), `crates/memex/tests/reading.rs` (`a_claim_holds_at_the_time_it_was_said`), and Claude's grammar test, which reads the new form. Found while building, older than this change, and fixed the same day: a time phrase that names a thing gave the reader the thing's referent, which is unbound when it is read, as a time. "Nemo swims on a day." read as 1000-01-01, the first time the chain of hyphens matched, and stated `day(1000 - 1 - 1)` as a fact; "from a year" and "until a day" read as spans from and until 1000; and "in a year" raised an instantiation error, which the memex drops, leaving the item as it was (measured at 4fefcc8; the memex's part read from `crates/memex/src/actions/reading.rs`, not run). Such a phrase is now no time, so its text is not read. The first report of this, in the message of the commit that built step 5, said the reader did not end; that was wrong: the error left the test script at Prolog's prompt, waiting for input.

**The journal.** The format is unchanged: `span/2`, `during/1` and `said_at/3` are terms in the existing `facts` bodies. A text read before keeps its reading: a question with a time keeps its `holds_at` goal, and a past its `past`.

**Order of work**, each step a commit with its tests: (1) this section; (2) spans; (3) a time phrase in a body, and a negation at a time; (4) now; (5) when a claim was said; (6) the guide, the tutorial and the log.

#### Granules of time (decided 17 December 2026)

The author's rule: "All measurements have a span. The span is the length of time that keeps the description of the time constant at the level given." So "on Tuesday" is all of that Tuesday, and "at 12PM on Tuesday" is the minute from 12:00 to 12:01. Years, days and spans already read this way (measured, 17 December 2026). "The lead of Well-3 was not 18 in 2026." is broken by a reading of 18 on 2026-12-15, and "… on 2026-12-15." by a reading of 18 in 2026, as the reasoner proves a body at the times its goals share (§ Rules over time). "Until 2025" rules out all of the span before 2025. A state stated for a span holds over all of it, so a reading of the day and a negation at a minute of that day conflict.

What the rule adds, with the author's decisions of 17 December 2026:

- **Clock times.** "At 12PM", "at 12:30 PM", "at 14:30" and "at 14:30:15" are not ACE: APE fails at "12 PM" and at "12 : 0" (measured). The memex reads a clock time as its minute, or as its second when the seconds are written, in the computer's local time. 12AM is the first minute of its day, and 12PM is noon. Its day is the one written with it: "at 12PM on 2026-12-15", "on 2026-12-15 at 12PM", "at 12PM on Tuesday" or "at 12PM today". With no day, it is the day its words were written (below). A minute is `date(Y, M, D, H, Min)` and a second `date(Y, M, D, H, Min, S)`, beside the day `date(Y, M, D)`. "At noon" is not ACE (measured) and is not read.
- **Weekdays.** "On Tuesday" is the latest Tuesday on or before the day its words were written: written on Thursday 17 December 2026, it is 15 December 2026. Written on a Tuesday, it is that day.
- **Months.** "In December" is the latest December that starts on or before the day its words were written: written on 17 December 2026, it is December 2026; written on 3 March 2026, December 2025. A month of a year is `date(Y, M)`, and "in 2026-12" (ISO 8601) reads as it. Until now a month with no year was that month of any year. A reading kept in the journal keeps its month, and a text read on no day still reads so.
- **The day the words were written.** The author decided (4 December 2026) that "now" is the day the text is written. Step 4 of § More of time built it as the day the memex reads the text. The two are the same for a text read as it is typed. They differ for an older text that is read again: after an edit to another part of it, an undo or a redo, the memex reads the whole text on the day of the reading (checked by reading `read_changed` and `Reasoning::day`, not measured). Now each phrase that needs a day takes the day its own words were written: "now", "today", a weekday, a month and a clock time with no day. That day is the date, in the computer's local time, of the seal of the entry that wrote the words (§ Seals and keys). The memex does not read the seals today (checked: no code of `crates/memex` reads `seals.jsonl`), so it starts to. An entry with no seal yet takes today's date. This assumes that the sealer seals each entry soon after it is written: in a journal that was not sealed on the day it was written, an older word read again would take the wrong day. The past holds before the latest day on which a word of its text was written. That is never false, but it can be wider than the day its verb was written, as the reader marks the verb by its token, not by its place in the text.

Each year, month, day, minute, second and span covers a run of seconds, from its first second up to, and not including, the first second after it. Times are ordered and compared by these runs, as they were by runs of days: two times are apart when their runs do not overlap, and meet in their overlap.

**The journal.** The format is unchanged: `date/2`, `date/5` and `date/6` are terms in the existing `facts` bodies. A text read before keeps its reading.

**Order of work**, each step a commit with its tests: (1) this section; (2) runs of seconds, clock times with a day, and months of a year; (3) weekdays, months and clock times on a day; (4) the day each word was written, from the seals; (5) the guide, the tutorial, Claude's grammar and the log.

As built (step 2): `prolog/calendar.pl` gives each time its run of seconds, and `prolog/dataflow.pl` puts a time of any granule within its month of no year. `prolog/clock.pl` joins a clock time to the day written before or after it, before APE reads the text: "at 12PM on 2026-12-15" becomes "on 2026-12-15-12-0". The reader (`prolog/ace_read.pl`) reads that chain as `date(2026, 12, 15, 12, 0)`, a month of a year after "in", and a day, a minute or a second after "on"; a field out of its range is not a time. The paraphrase shows the chain as APE reads it, `( ( ( ( 2026 - 12 ) - 15 ) - 12 ) - 0 )`, as it shows a day. The memex says a minute as "at 12:00 on 2026-12-15" (`crates/memex/src/reason.rs`, `when`). A day that does not exist, such as 2024-02-30, is still read, as before, and covers the run of the day its fields carry to (1 March); that is unchanged and not yet refused.

As built (step 3), on the day the memex reads the text, which step 4 makes the day its words were written: `prolog/now.pl` respells a weekday after "on", "from", "until", "before" or "after" as its day, and a month's name after "in" or one of those four as its month of a year, before APE reads the text; on Thursday 17 December 2026 "on Friday" is 2026-12-11 and "in March" 2026-03 (measured). A weekday or a month as a name ("Tuesday swims", "the lead of March") is not respelled, nor one in lower case, which is not ACE (measured). `prolog/clock.pl` gives a clock time with no day the day of the reading, and "from 9AM until 5PM on 2026-12-15", or "on 2026-12-15 from 9AM until 5PM", that day for both ends. A clock time written apart from its day by anything else ("on 2026-12-15, at 12PM") is of the day of the reading, a fault of this rule that no test has met in use. Read on no day (`ace_read/2` and `/3`), a weekday and a clock time with no day are not read, and a month is of no year, as before. A text read before keeps its reading: the Claude rewrite test's "in March" was `march`, and read on 17 December 2026 is now `date(2026, 3)`. A text that is not ACE once its times are respelled is told in its own words: APE's message echoed the respelled text, so the tutorial's prose line said "in 2026 - 3 2024" for "in March 2024" (measured, caught by `crates/memex/tests/tutorial.rs`), and "now" was echoed as the day from 4 December 2026. The reader now reads such a text again as written and gives that reading's messages, which doubles the time to read it: 18 ms against 9 ms for "The lab found 18 parts per billion in Well 3 in March 2024." (measured, the mean of five runs). "In March 2024" is still not ACE.

As built (step 4), in place of the day of reading of § More of time: the memex sends the reader each run of an item's characters that one entry wrote, with the day that entry was written: the date of its seal, on the computer's local day, or today for an entry not yet sealed (`crates/memex/src/seals.rs`, `ace::WrittenOn`). Each "now", "today", weekday, month and clock time with no day is read on the latest day of its own characters, and the past ends at the latest day of the whole text. Checked by a test on a notebook whose entries were sealed at noon UTC on Thursday 12 November 2026, read with today fixed as Thursday 19 November: "on Tuesday" in a sealed sentence is the 10th; the same phrase added today to a sealed sentence is the 17th; a full stop added today to a sealed "on Tuesday" leaves it the 10th; and so does the prose beside backticked Prolog, which keeps the entry of each of its characters (`crates/memex/tests/reading.rs`). A question asked and a sentence that Claude rewrites are read on today, as both are written now. The memex reads the seals and writes none. `tests/memex_holds_no_key.sh` refused any memex source that named the seals file; the author narrowed it on 17 December 2026 to the rule of § Seals and keys, that the memex never writes it: only `crates/memex/src/seals.rs` names the file, and the guard fails if that file calls one of the standard library's ways to write a file (checked by breaking it). The memex reads only the lines added since it last read, a line without its newline waits until it is whole, and a line that is not a seal is passed over, as the checker judges seals. The test writes its seals with `format::record::Seal`, as the sealer writes them; it does not run the sealer. Both tests pass 14 and 12 hours east of UTC and 12 and 8 hours west (checked). `make test-prolog` runs the reader's tests a second time 14 hours east (`TZ=KIR-14`), as a seal read on its day in UTC, not its local day, passes on a computer in UTC (measured). The zone is a POSIX string because the Nix shell has no zone data: there, `TZ=Pacific/Auckland` is UTC (measured). The reader refuses runs that do not start at 0, which it took before (found while breaking the wiring: runs from 1 gave "abc" two days). Not measured: the time that reading the seals adds. Found, not fixed: the test helper `Room::put_cursor` drops an edit that is not yet flushed, where a move by key keeps it (measured); I did not check a move by mouse.

#### Claude's rewrites (decided 2 December 2026)

The author's decision: the notebook may call out to Claude to suggest a rewrite of free English into the English it reads, as extended by § Time. It meets the main risk the translator was planned for (§ Decisions, Reasoning: that the user will not write facts and constraints), now, while the translator's own model (`docs/translator.md`) is unbuilt.

1. **Asked, never sent unasked.** `check english`, on an item whose text was written in this session and did not read, sends that text, and up to 200 names of the predicates and things the world's facts use, so that Claude reuses them. Nothing else leaves the machine, and nothing leaves it without the command. The key is `ANTHROPIC_API_KEY` from the environment; without it the command is refused.
2. **Off the keypress path.** The request runs in a thread of its own (`crates/memex/src/claude.rs`); the top bar says `asking Claude…` until the answer comes, and the window takes it in when it does. One question at a time.
3. **The request.** The Messages API, version `2026-10-21`, model `claude-opus-5-5` (or `ANTHROPIC_MODEL`), effort `medium`, an answer constrained to a JSON schema of candidates (at most three), and the server-side fallback, which reruns a request a safety classifier declines on another model. It goes as curl posts it, as the source check does, with the key on curl's standard input, not among its arguments. A refusal, an error the API names and an answer cut short are said, not offered.
4. **Checked before offered.** Each candidate is read as typed text is (§ Reading controlled English); the first that reads becomes the item's mend, in place of APE's repair, its source shown as Claude and the model. A candidate that does not read is never offered. An answer about a text changed since the question is passed over.
5. **Recorded as a suggestion.** The offer is an `offer` view entry, its key `rewrite(Item) | Rewrite | Model`; `adopt fix` writes the new text with `suggestion` set to a mark of kind `rewrite`. So the measures report counts Claude's rewrites among the suggestions offered and adopted, and stage A's second question asks of them too. The journal's format does not change.

Not built: a second request carrying APE's reasons when no candidate reads (the translator's check-and-resample loop); more than one candidate offered; rewrites of imported text, which is not read; the time a request takes, measured, which needs a key and the network.

### Sources and imports

#### Sources and references

Reference management needs no tool of its own: a source is an item, and what is known of it is facts. Wikidata already describes tens of millions of scholarly works (its WikiCite effort; recalled, not counted), with properties that serve as the schema. The property numbers below were checked against Wikidata's own labels on 12 November 2026.

| Need | Facts |
| --- | --- |
| What the source is | Wikidata's own: DOI (P356), author (P50), title, published in (P1433), publication date (P577) |
| What cites what | cites work (P2860), between sources; `cites(Item, Source)` from the user's items |
| Whether it still stands | is retracted by (P5824), and the retraction data that Crossref took over from Retraction Watch and opened (2023, recalled) |
| The file | a PDF in `blobs/`, named by its hash, linked from the source's item |

This makes questions about sources ordinary queries: which claims rest on a single source; which cite a retracted work; which sources of a section cite each other. The constraint “a claim cites a retracted source” is the one the user story already shows. Sources the knowledge base lacks come in by DOI from Wikidata or Crossref over the network, or from a library in BibTeX or CSL-JSON, each as an import with provenance. For a paper, the memex writes CSL-JSON, which Pandoc and the common reference managers read. The translator's model also suggests references for a claim in its pane of suggestions, choosing only among works already in the store, so it cannot invent one; each suggestion shows why it was offered (see the translator document). The Wikidata subsets may leave out scholarly works to save space; which subset keeps them is an open question.

##### As built (milestone 5)

* **The subset** is made by `crates/tools`' `wikidata` program, from the query service: each item's truthy statements without external identifiers, English labels, and its properties' constraints from P2302, as Prolog facts `wd/3`, `wd_label/2`, `wd_constraint/2`. `import wikidata <file>` copies the file into `blobs/` under its hash and writes an `import` entry with its provenance (derived from Wikidata, CC0, made by the tool). The memex loads it into each world whose path holds the entry.
* **Wikidata's statements are claims.** A user predicate is read against Wikidata through two adopted facts: `same_as(Entity, Q)` and `wd_property(Predicate, P)`. Then `P(E, Y)` is Wikidata's claim when Q's property P has value Y (for a date, its year). Constraints see these claims like any other, so a disagreement names "Wikidata" as its source.
* **Suggestions without a model**, from `prolog/dataflow.pl`:
  * entity links, from the label index: the whole name, or one word of it, ranked by Wikidata's dates near the user's;
  * property mappings, where a linked entity's Wikidata date sits beside the user's;
  * Wikidata's single-value constraints, for mapped properties, tried against a planted violation before they are kept;
  * rules mined from the beliefs, `Q(X, Y) :- P(X, Y)`, with support of at least 2 and confidence of at least 0.8, shown with their exceptions; an adopted rule is a `rule_def` fact the reasoner uses;
  * references, chosen only among works in the store (entities linked to a scholarly article), by main subject (P921) and citations (P2860) among stored works.
* **The pane's rules**:
  * it never takes the keyboard: `accept N` and `dismiss N`; while it has focus, an unbound key does nothing but say so, as in a links pane, so no key edits the outline unseen;
  * it shows at most five, ranked by score;
  * while it has focus, suggestions that remain keep their order and new ones go last;
  * a dismissal is a journal entry, and the suggestion returns only if its evidence changes.
* **Found on Wikidata**: P606 (first flight) has no single-value constraint; P619 (UTC date of spacecraft launch) has one. No scholarly article in Wikidata has the Buran spaceplane or programme as its main subject.

#### Importing results

The memex is not a tool for analysing data; Python, R and Julia are. It takes their results in as facts that carry their provenance, so a claim built on a number can be traced to the data and the code that made it. The mechanisms below are proposed.

1. **One exchange file per run.** The analysis writes its results as rows (CSV or JSON) and a provenance record in the W3C PROV model: the script and its version-control commit, the command, the tool and library versions, and a content hash of each input file. A small helper library in each language writes it, so the analysis changes by one call.
2. **An import is a journal entry.** It adds the results as facts, each citing the import; the history pane shows it in the shape for imports. A figure comes in as an image, shown beside the facts it plots.
3. **Values carry units.** A result declares its unit, and constraints check units and ranges as they check anything else: a probability above 1, or a length added to a time, is a violation.
4. **Re-running is comparing.** Importing a new run of the same analysis starts a world beside the old one, so the A/B comparison shows which results changed and which claims depend on them; adopting the new run is a decision like any other, and retracting it restores the old.
5. **Reproducible by construction.** The provenance record holds what is needed to run the analysis again; the memex marks a result whose inputs no longer match their hashes.

The helper writes the file where the memex reads it.

As built (milestone 6): `helpers/python/memex_results.py` writes the exchange file (`format: memex-results`). It holds results as name, value, standard uncertainty and unit, and provenance as W3C PROV terms: the script, its commit, the command, the Python version, and the SHA-256 of each input file. `import results` makes an item for the run and one per result, each stating `claims("script@commit", result(Name, measured(Value, Uncertainty, Unit)))`. A result whose input file no longer matches its recorded hash is marked "input changed since".

#### Documents in and out

A scientist's work arrives as documents and leaves as documents: drafts from co-authors in Word or LaTeX, papers as PDF, and manuscripts, reports and theses to journals and examiners. Import and export are therefore a primary feature, not an accessory. The mechanisms below are proposed.

1. **One boundary format.** Every document crosses into the memex as Pandoc's document tree in JSON, and leaves the same way. Pandoc converts between that tree and Markdown, LaTeX, Word, OpenDocument, HTML, EPUB and JATS, the XML that journals use. The memex reads and writes only the tree, and runs Pandoc itself to convert it.
2. **A document maps onto the outline.** Headings become outline levels; paragraphs, lists and block quotes become items; citations become `cites` facts against sources; mathematics stays as LaTeX in its own items; figures and attached files go to `blobs/`; tables become items holding rows. Comments become annotations anchored to their spans.
3. **Re-import is comparison.** When a co-author returns a revised draft, importing it starts a world beside the current one. The A/B comparison shows each change, and the user adopts or retracts them one by one; tracked changes in a Word file arrive as suggestions in the pane. This is a merge that leaves a record: who changed what, and what the user decided.
4. **Export is a view.** A section of the outline, in one world, is exported as a manuscript: Markdown or LaTeX through Pandoc, with citations written as CSL-JSON and formatted to the journal's style. An exported document records the hashes of the entries it was made from, so a published text traces back to the record.
5. **Scholarly PDF is the hard case.** A PDF holds layout, not structure. GROBID, which extracts the structure of scholarly papers (title, sections, references) as TEI XML, converts it as a separate service; the result is imported with its provenance, and references are matched to works by DOI. Imperfect extraction is expected, so the import is a world to be checked before adoption.
6. **Read-only pages for colleagues.** A trail, an argument map or a section exports as plain HTML, with the hashes of its entries, for readers who do not run the memex; they can read it, and check it against a shared bundle, but not change it.

Round trips lose what the outline does not hold: page layout, fonts, and a journal's template. These belong to the export's style, not to the record.

##### As built (milestone 6)

* **The mapping**:
  * a heading is an item at its level;
  * a paragraph, list item, block quote, code block, display formula (kept as LaTeX) or table is an item with that style;
  * a table's body rows are items under it, their cells joined by " | ";
  * an item's text is Markdown for its inline content, so emphasis, links, inline mathematics and citations survive;
  * a citation `[@key]` is also a `cites(Item, key)` fact. Keys are read from the text too, so citations survive Word, which carries them as text.
* **Losses are counted, not hidden**: each kind the outline does not hold (footnote, image, figure, raw block, definition list, and an identifier or attribute Pandoc would not make again) is counted, reported on import, and kept in the import entry.
* **Export** writes Markdown from the outline and runs Pandoc for the format asked. The document's metadata lists `source-entries`, the hashes of the entries its text came from.
* **Re-import** of a file already imported aligns its blocks with the items of the earlier imports (longest common subsequence on style and text). It writes the changes in a supposed world, one entry each: changed text, added items, deleted items, and (from 16 November 2026) kept items moved under the block the new version puts them under, since the alignment keeps order and only a parent can be wrong. The world shows the table of changes; `retract N` drops one, and `commit` makes the rest real.
* In the format: a create body may carry `style` and `import` (the import entry that made the item). An `import` body names its `blob`, `format` (`document`, `memex-results`, `wikidata-subset`), source, provenance, and for a document its `losses`.

#### Mail, calendars and the web

Most of a knowledge worker's week passes in mail, meetings and the web, so these come in through the same import path as documents, each as claims with provenance. The mechanisms below are proposed.

1. **Mail** from mbox or `.eml` files: each message an item, its sender the source, its thread a trail, its attachments blobs.
2. **Calendars** from iCalendar (`.ics`) files: each event an item with its people and its date; a deadline is a fact.
3. **Web pages**, clipped as their text and an image of the page, with the address and the hash of what was fetched.
4. **Due dates are shown by the memex.** It compares each deadline with the present date, read from the system clock for this pane only, and lists what is due and overdue in a pane of its own; choosing an item there moves to it. No dataflow node reads the clock (see Dataflow).

The memex does not send mail or keep a calendar: it imports them to be thought about, and leaves sending and scheduling to the tools that do them.

### Worlds and comparison

#### Many worlds (decided 30 November 2026)

Proposed on 30 November 2026, and its four questions decided by the author the same day (Decided, below). Nothing in this section is built unless it says so. The author asked for worlds general enough to rebuild a large fiction's many universes and keep each one consistent, and said that no requirement above is dropped: these are added to them.

**Kept.** What this document already asks of worlds:

| Requirement | Where |
| --- | --- |
| A world is a branch of the undo tree; undoing is a decision too, so one concept serves both; Suppose names one | Glossary; Decisions, Reasoning; The journal |
| A world reads through to its parent and keeps its own changes | Glossary |
| A supposition sets aside, in its world only, the beliefs it directly contradicts: it is the more entrenched | Decisions, Reasoning |
| A branch can sprout from any entry | The journal, rule 3 |
| Moving between worlds asks nothing and loses nothing; a world set aside can be found, compared and reopened | The journal; Quasimodes, not modes |
| Worlds open side by side, and an edit applies to all of them unless it is the variable under test | The journal; A/B comparison, rule 6 |
| A named scenario is a world, with an instance of the dataflow graph for each; a table comparing scenarios is a live query across worlds | Dataflow, L5 and rule 6 |
| Families of sibling worlds: a sweep over a parameter, a supposition over a range, a parameter a source leaves open tested over its range | Dataflow, rule 5; Testing claims; A/B comparison, rule 7 |
| Weighted worlds, and the probability of a claim across them | Uncertainty |
| Worlds that arrive: a re-import, a re-run of an analysis, a PDF's extraction, a falsifier, a collaborator's bundle | Documents in and out; Importing results; Falsifiability of formal claims; Signed entries |
| A comparison is an item that names two or more worlds, shown juxtaposed, superposed, or as a table of differences | A/B comparison |
| A query records the world it ran in | The journal, rule 6 |

**Added.**

1. Worlds within worlds, to any depth. Built on 30 November 2026, under the path rule: a supposition made in a supposed world stands beside that world, and leaving it returns there (Claims and beliefs, As built (milestone 4)).
2. Many worlds open at once, each kept until the user decides, which the user need never do.
3. Every open world kept consistent: its constraints checked whether it is shown or not, and the user told which worlds a change broke.
4. Statements about worlds: a query or a constraint that names several ("in every scenario, savings stay above zero"), and facts that relate worlds.
5. Hundreds of worlds, found by name and seen as a tree.

**Where this document disagrees with itself.** While one world was open at a time, the world a supposition was made in could not change while it was open, so these never met:

| Conflict | Proposed |
| --- | --- |
| A world reads through to its parent (Glossary), but a world's store is the path from its head back to the root (§ Entries, Facts) | read-through for a world supposed in a world; the path rule for a branch sprouted from an entry (the model, 1 and 2) |
| An edit applies to all the worlds (A/B comparison, rule 6), but commands act in the sprouted world (Quasimodes, not modes) | an edit lands in the world where it was made (Where an edit lands, below) |
| A query is over one world (Dataflow, rule 1), but a table compares scenarios across worlds (rule 6), and weights span worlds (Uncertainty) | a query is over one world unless it names others; one that names worlds reads each (the model, 6) |
| One root per journal (Decisions, The record), but a bundle may arrive as a separate root (Signed entries, rule 4) | a world sprouted from entry 1 holds nothing of the actual world, so a separate history needs no second root |

**The model.**

1. *A world is a branch, as now.* (Built with point 2, 30 November 2026: `crates/memex/src/worlds.rs`.) It reads through to where it sprouted. A supposition sprouts from a world, which can move on: that world's later changes reach it, except where it changed the same thing itself. A branch left by undoing, or sprouted from an entry chosen in the history pane, sprouts from that entry, which cannot move: it keeps the past as it stood. One concept and one rule; which kind a branch is follows from how it was made.
2. *Its store.* The store of a world supposed in world P is P's store now, then the facts of the world's own entries, less those its own entries retract. P's store is found the same way, down to the actual world, whose store is its path. A branch sprouted from an entry keeps the path rule of § Entries.
3. *Its own changes win, and say so.* (Built 30 November 2026, at the moment the user goes back to the world, the only time P can have changed under it: the memex then writes, as its own, the retractions in the world of what P gained that directly contradicts the supposition, and says what it set aside and which of the world's own changes no longer apply; it says so in its message, which stays until the next, not as a finding that stays.) Where P later changes what the world changed itself (a box's value, an item's text), the world keeps its own, as a supposition is the more entrenched, and shows a finding: the world it was supposed in has changed this since. An edit of its own to an item P has since deleted applies to nothing, and shows the same way. Nothing is dropped unseen.
4. *Leaving asks nothing.* (Built 30 November 2026, but the merge's check of the other worlds, which waits for step 4.) `go` to another world, or to the actual one, leaves a world open. `dismiss world` closes it; it stays listed and can be opened again. `adopt world` merges it into the world it was supposed in; the other worlds supposed there then read its changes through, and are checked again.
5. *The list is the tree.* The history pane's tree, filtered to worlds, shows each world under the one it was supposed in, with its name, what it supposes, and its counts of violations and disagreements, or "not yet checked". A world is named by its supposition, and can be renamed (The journal). `find` finds a world by its name.
6. *Facts by world.* The reasoner holds the open worlds together, each fact marked with the worlds it holds in, so a fact that a hundred worlds share is held once, and a change to it is one change. A query or a constraint may name a world, or every world of a kind, so a table comparing scenarios, a probability across weighted worlds, and "in every scenario …" are each one query.

**Where an edit lands.** Where it was made: in the world shown, as Suppose has it now, and in a comparison of several worlds, in the world of the pane it was made in (the author's decision, 30 November 2026). An edit that should reach several worlds is made in the world they were supposed in, which they read through. A/B comparison's rule 6 changes with it: an edit no longer applies to all the worlds compared.

**Reasoning off the keypress path.** (Built for the worlds shown on 1 December 2026, by the author's decision: `crates/memex/src/background.rs`, a thread with engines of its own; the worlds not shown are to be checked by the same means. What follows is what was proposed.) The world shown is reasoned over as now, on the keypress path, within the 0.1 s limit: reasoning after a change on 10,000 items took about 40-50 ms, and keys with it 42-83 ms (measured on 24 November 2026, docs/log.md, Keys within 0.1 s). By that measure the limit holds about two such worlds, not hundreds (an estimate, and a wrong one: those keys change no fact a rule reads. Timed by phase on 30 November 2026, a world reasoned over after a date changed, on the same items with the rule that one thing has one date, took 166-196 ms in the world shown and 150-200 ms as a check of a world not shown: the rule read again 66-104 ms, the engine loaded 28-53 ms, the outline's 30,000 facts made 16-32 ms, the store's facts 6-13 ms; after an Enter, 54-59 ms, the rule 1.2-1.4 ms. The limit holds less than one such world.) The worlds not shown need no answer before the next key, so their checks leave the keypress path: first into the pauses, a step at a time, as the reading of text is (§ Reading controlled English); and, by the author's direction of 30 November 2026, into a concurrent process if the pauses cannot hold them. That process is a second SWI-Prolog, beside the one that answers the screen, sent the same entries; it checks the worlds not shown and sends back each world's findings when they are done. No key waits on it. The list shows a world it has not finished as "not yet checked", never an old count as if current. Each result is recorded as an `observed` entry for its world when it arrives, since it says what reasoning found; § What a view entry records of an action has `observed` record the current world alone, so this widens it. Measured on 30 November 2026 (`make measure-worlds`, a release build, one run): on 10,000 dated items and a rule, each world supposing a date of its own, a world not shown took a median of 172-202 ms to check in the spare engine, and the first about 4 s, as the engine started; 10, 100 and 1,000 worlds took 5.8 s, 21.6 s and 212 s in all. A check is longer than a pause step (under 50 ms), so the pauses cannot hold it: it goes to the concurrent process. The same journals took 0.89 s, 5.5 s and 50.1 s to open, against 0.43-0.52 s with no worlds: each return to the actual world replayed the outline from the root. Once the outline a supposition leaves was kept, and a `go` no longer dropped those kept below it, they took 0.54 s, 0.91 s and 4.9 s, and a check 146-166 ms.

**The journal.** Read-through changes how a supposed world's store is read, not what is written. In every journal written so far, the world a supposition was made in could not change while it was open, so every state that was shown reads the same under both rules: an argument, to be checked by replaying the fixtures under both. One act needs a record: going to another world while the one left stays open, a `world` view with `go`, the suppose entry of the world gone to. A supposition sprouted from an entry needs none: it is one written after an entry that was not then the head of its world, which the journal already shows (built 30 November 2026, in place of the `"from": "entry"` first proposed). The version stays 3, revised, as `saved` was added (the author's decision, 30 November 2026): an older build ignores `go`, and reads a journal without it as this one does. Facts that relate worlds, such as a thing in two worlds or one that moves between them, come later (the author's decision, 30 November 2026), and are not designed here.

**Decided** (the author, 30 November 2026):

1. Read-through as in the model, with the path rule kept for a branch sprouted from an entry: yes.
2. Where an edit lands in a comparison: where it was made.
3. The journal: version 3, revised.
4. Facts that relate worlds: later.

**Order of work**, each step a commit with its tests:

1. Read-through (built 30 November 2026). The findings of the model's point 3 come with `go`, since only a world left open can see the world it reads through change.
2. `go`, and the list of worlds with their counts, and the findings of the model's point 3.
3. Measure the cost of checking many worlds. (First in the order proposed; moved here, since there are many open worlds to measure only once `go` leaves them open.)
4. Every open world checked, off the keypress path, in the pauses or a concurrent process as the measure says.
5. Queries and constraints that name worlds.
6. A comparison of any two worlds.
7. The guide, the tutorial, and the concept of a world in docs/concepts-seven.md.

#### A/B comparison

Science compares: two states that differ in one thing, seen under the same questions. Worlds give the states; the interface makes comparing them direct. Gleicher et al. found that every design for visual comparison is built from three parts: juxtaposition, superposition and explicit encoding of the differences (“Visual comparison for information visualization”, 2011). The mechanisms below are proposed.

1. **A comparison is an item.** It names its worlds (A and B, or more) and the views to compare. Like any item it is kept in the journal, linked and searched, so a comparison made last month reopens as it was.
2. **One variable at a time.** The comparison states what differs between its worlds, computed from their own changes (“A and B differ in: the date of Buran's flight”), and marks it in a highlight colour when more than one thing differs.
3. **Juxtapose.** Each world in its own pane, side by side, rows aligned by item and joined by lines where they correspond. Charts in every pane share one scale, since position on a common scale is judged best (Cleveland and McGill).
4. **Superpose.** For two worlds, one chart or diagram holds both: A in the ordinary colours and B in a highlight colour.
5. **Encode the difference.** A table of only what differs: facts added and removed, derived values with their change, constraint violations gained and lost.
6. **Linked panes.** Scrolling, selecting and Leap move every pane together. An edit applies to the world of the pane it was made in (the author's decision, 30 November 2026, § Many worlds); it applied to all the worlds unless it was the variable under test, after subjunctive interfaces (Lunzer and Hornbæk 2008).
7. **More than two.** A supposition over a range (“suppose the date is 1987 to 1990”) makes a family of worlds, shown as small multiples on one scale; up to about four panes side by side, the span of working memory, and more as small multiples.
8. **A result can become a claim.** The outcome of a comparison can be adopted as an item, citing the comparison as its evidence.

#### Views, references and anchors

Four adopted mechanisms: three merge candidates that did the same job in different systems, and workspaces (J5) stands alone. All three rest on the journal's permanent addresses, and every view is a dataflow node, so it stays live.

| Mechanism | Merged from | How it works here |
| --- | --- | --- |
| Views | N5 view specs, N6 freezing, J3 synchronised views, X5 side-by-side versions | A view is a query over the store: an outline level, a truncation, and a content filter written in Prolog. Views open in panes, and a pane can be frozen in place. Two panes can show versions or worlds side by side, with lines joining spans that share journal addresses. |
| References | X1 transclusion, J6 code blocks called as functions, J3 mirrored output | Content is defined once and used elsewhere by reference: a span (transclusion), a query called with arguments, or a result shown in another place. A reference is resolved through permanent addresses and shows its origin, so the same content appears "knowably" in more than one place. |
| Anchors | N3 markers, X2 links that cannot break | A named point or span is anchored on journal addresses. Links attach to anchors, can be followed from either end, and stay attached through edits; only deleted characters drop out. |
| Workspaces | J5 saved workspaces | The open panes, their views and their layout form an item in the journal, kept as the user works with no Save. A workspace is restored or switched by name, and any earlier state of it can be reopened from the journal. |

NLS reported that a skilled user changes view settings "several times in as many seconds", so views must meet the 0.1 s limit (L6). Xanadu never shipped as a product, and Nelson's paper "Xanalogical structure" (2000, listed in the sources) admits "difficulty delivering product": only the parts that the append-only journal makes cheap are adopted.

## 4. Interface

### The outline model

The store is an explicit outline that the user moves through and edits by its parts, as in NLS (N1, N4, N7), with onscreen aids that address NLS's known weakness: it "was not designed to be easy to learn", made "heavy use of program modes" and used "cryptic mnemonic codes" (Wikipedia, NLS).

| Part | Adopted from | How it works here |
| --- | --- | --- |
| Explicit hierarchy | N1 | Text is held as statements at outline levels; the structure is data, not formatting. NLS found that "after an initial period of negative reaction … one comes to prefer it". |
| Structural navigation | N4 | Jump to the successor, predecessor, head or tail of a list, the statement above, or the first one below. |
| Editing by entity | N7 | Delete, Insert, Replace, Move and Copy act on a character, word, statement, branch or group, chosen as the target by a quasimode, then named by a command (below); "DW" survives as an abbreviation that recognition completes. |

Onscreen aids to learning (this design's own proposals, not tested):

1. Visible structure: indentation and level marks always shown, with names and statement boundaries on request, as a view.
2. Recognition, after TOPS-20: Escape (Tab, as built since 21 November 2026) completes a command or name as far as it is unambiguous, so "DW" becomes "Delete Word" on screen; full names are accepted too.
3. A command bar for the current selection, listing the operations valid for its kind of entity, each with its short form, so the bar teaches the shortcuts.
4. No modes at all, only quasimodes (below): the selected target and any command in progress are always on screen.
5. A preview before every operation: its target is highlighted, and a Move or Copy shows its destination.
6. Safe experiment: every edit is a journal entry, so any of them can be undone by returning to an earlier entry.
7. Navigation hints: the structural neighbours of the current statement are labelled with their keys.
8. Hints that fade: aids the user no longer needs grow quieter, so learning does not cost expert speed.
9. Guide words, after TOPS-20: a completed field is followed by a parenthesised noise word naming the next argument, as in "Copy (from) report (to) archive". Each guide word names one slot of the verb's frame, so the fixed argument order is shown, not memorised.
10. Help on "?", after TOPS-20: typing "?" anywhere in a command, or in controlled English, lists what may come next with a line of help, without losing what was typed. It is the predictive editor, on demand.

TOPS-20's command parser (the COMND monitor call) typed guide words in parentheses after an Escape, filled in a default, and answered "?" with a help string or the list of possible completions ([COMND guide](https://pdp-10.trailing-edge.com/decuslib20-01/01/decus/20-0002/comnd.mss.html), [Pascal COMND interface](https://pdp-10.trailing-edge.com/decuslib10-07/01/43,50433/pascmd.mac.html), [question marks help](https://pdp-10.trailing-edge.com/BB-PBQUC-BM_1990/01/help/question-marks.hlp.html), [recognition help](https://pdp-10.trailing-edge.com/BB-PBQUC-BM_1990/01/help/recognition.hlp.html); taken from search excerpts of these archived pages).

#### Quasimodes, not modes

The interface has no modes, only quasimodes, after Jef Raskin: a state that lasts "only through some constant action", such as a held key, so the user "cannot forget that they are in that mode". Raskin called modes "a significant source of errors, confusion, unnecessary restrictions, and complexity". Quasimodes choose the target of a command; the command then acts on it, noun before verb.

| Quasimode | While held | On release | Origin |
| --- | --- | --- | --- |
| Leap down, Leap up (Leap forward and back until 22 November 2026) | type a pattern; the cursor moves to the next or previous match as each letter is typed | the cursor stays; leaping from one end of a span to the other selects it | Raskin's LEAP, meant to "turn cursor positioning into a reflex" |
| Command | type a command name, with recognition, guide words and help on "?"; the effect is previewed on the target | the command runs on the target, as one journal entry that can be undone | Raskin's command quasimode, with TOPS-20's aids |
| Suppose | commands act in a sprouted world, not in reality | the differences are shown; a Commit command makes them real, and anything else sets the world aside, kept in the journal so that it can be reopened | this design: the shell's dry run and counterfactuals |

Raskin's further rules, adopted:

- Monotony: one command for each atomic task, so that it becomes habit. An abbreviation and the full name are the same command, which recognition shows identically. Leap moves by content and the structural keys by structure, so they serve different tasks.
- No Save and universal undo: every action is a journal entry, so nothing is lost and no warning dialogs are needed. Archy had the same: "This eliminates the need for, and the concept of, saving a document."
- A command applies wherever its target is, with no separate applications.

Limits:

- Holding Leap while typing "has been criticized as uncomfortable" (Wikipedia, Archy); the held keys should fall under the thumbs, as on the Canon Cat's two large Leap keys.
- Quasimodes need key-down and key-up events. The memex reads them from the window system through winit, with each key's place on the keyboard, so Right Alt and Left Alt are told apart. The operating system and the desktop still take some keys.
- A key released while another window has the keyboard is not reported, so a quasimode cannot wait for that release. When the window loses focus, a quasimode held with nothing else pressed (Alt for Alt+Tab is one) is left without acting; one held while keys were pressed stays open, latched, so nothing typed is lost and nothing acts until the user ends it. Ending it on focus loss would act on a Leap or a command the user never ended; taking focus loss as the key's release would latch the first kind, since a press and release with nothing between is a tap.
- The zooming interface of THE and Archy is not adopted; Archy's prototype "did not include code for zooming".

As built (milestone 3, provisional): Leap forward is Right Alt and Leap back Left Alt, the keys nearest the thumbs on most keyboards; Command is Left Ctrl, Suppose Super (which the operating system may take); Right Ctrl, Scope's until 21 November 2026, is free. A press and release with no other key between them latches the quasimode: it stays until Enter or a second tap, and a second tap of an empty latched Leap repeats the last Leap. F1 opens the command palette; F6 switches panes; F10 quits. The keys are checked only through scripts that type into the window (xdotool under X11, the tools crate's keyboard program under Wayland, by evdev codes as a real keyboard sends them), not on real keyboards. These are the defaults: a configuration file can move any quasimode or binding (docs/guide.md, § Configuration).

Conventional shortcuts sit beside the quasimodes, for laptops without thumb keys and for accessibility: each quasimode can be latched by tapping its key instead of holding it, and a command palette offers every command by name with recognition. Holding remains the fast path; nothing needs it.

Sources: [The Humane Interface](https://en.wikipedia.org/wiki/The_Humane_Interface), [Archy](<https://en.wikipedia.org/wiki/Archy_(software)>), [Mode (user interface)](<https://en.wikipedia.org/wiki/Mode_(user_interface)>).

#### Presentations

The screen is a record of presented objects, as in Genera's Dynamic
Windows (Genera 7, 1986) and its successor CLIM: whatever the drawing
code writes that stands for an object of the model is recorded with that
object and the place it was drawn (crate::present; crate::ui::Presentations).
The drawing code reads the model as it presents it; there is no separate
description of the screen, unlike Model-View-Presenter's passive view.

As built (20 November 2026), each presentation has a type: an item, a
fact a view's mark draws, a constraint a mark names, a layer, a
revision's change, a suggestion, or a hint's command. The record is
used four ways:

1. A click does its type's default: put the cursor on an item (the item,
   or the item that states the fact, the rule or the view), or run a
   command (accept a suggestion, a hint's command); a change has none
   (Presentation::clicked).
2. A right-click offers the commands that apply to the object as it is
   now, by its type (CLIM's presentation translators; crate::translators),
   then plumbing's offers for the word or the selection (above), which
   apply to the user's text: an item's, or text that presents nothing.
   One menu, the object's commands first.
3. A command's argument can be typed or pointed at (CLIM's `accept`): a
   command's slots say what they take (actions::Slot: an item, an entry,
   a suggestion, a word, text), and while the Command line waits for a
   slot, a click on a presentation of its type types the argument in.
4. The presentation under the pointer is underlined when a click on it
   would do something now, and the foot says what each button does
   there (Genera's mouse documentation line), on a row cut to its width,
   so the layout does not move with the pointer.

Not adopted: output recording for redisplay. The screen is drawn whole
from the model on each change, which has been fast enough (an
impression, not measured).

Sources: Symbolics, *Programming the User Interface* (Genera 8);
LispWorks, *CLIM 2.0 User Guide*, ch. 6, Presentation Types; E.
Ciccarelli, *Presentation Based User Interfaces*, MIT AI-TR-794 (1984),
cited, not read.

### Views

As built (12 November 2026). A view is an item with layers; a layer is a mark drawn for each solution of a goal (`layer MARK where GOAL`). There are no chart types: a chart, a timeline, a spreadsheet grid, a Gantt chart, a flowchart or a tree is marks over the user's own facts and rules. The author asked that such things emerge from boxes and rules the user makes, not be built in.

Sources, read for this: Wickham, *A Layered Grammar of Graphics* (2010); Satyanarayan, Moritz, Wongsuphasawat and Heer, *Vega-Lite: A Grammar of Interactive Graphics* (2017); Bostock, *Thinking with Joins* (2012) and D3's *What is D3?*; Observable Plot's documentation (what Plot is, marks, transforms, scales, interactions) and Observable Framework's *Reactivity*. Wilkinson's book itself was not read; it is known here through Wickham's comparison.

| Idea | Source | In the memex |
| --- | --- | --- |
| A graphic is layers of marks, each mapping data to visual channels, with shared scales; no chart types | Wickham; Plot ("Plot doesn't have chart types; instead, you construct charts by layering marks") | ten marks (dot, bar, line, rule, text, tick, span, cell, node, edge), each with named channels; a view's layers share their scales |
| Data is tidy: one row per observation | Wickham; Plot | a goal's solutions are rows by construction |
| Keep data manipulation out of the graphic (Wickham dropped Wilkinson's DATA, TRANS and algebra because R does it) | Wickham | goals and the user's rules shape the data; the view only maps it |
| Scales are inferred from the values, and invertible for guides | Wickham; Plot | numbers and dates on a line, anything else a category; axes drawn from the scales |
| A unit view composed by layering | Vega-Lite (`unit := (data, transforms, mark-type, encodings)`; layer, concat, facet, repeat) | layering only; a supposition shows each view in both worlds, side by side, as a facet by world |
| Selections as predicates over the data | Vega-Lite | not built: a click goes to the item behind a mark (below) |
| The data join: declare the relationship between data and marks, with a key | Bostock | a layer declares it; a mark's provenance (the facts it rests on) is its key and leads back to the item |
| Reactivity in topological order, only what is downstream of a change | Observable Framework ("runs like a spreadsheet") | each layer is a node in the existing dataflow graph |

Drawing is in characters, on the window's grid of cells. The marks choose a frame: any node or edge makes a graph, laid out in layers by a simplified Sugiyama method (cycles broken by depth-first search, layers by longest path, dummy nodes on long edges, barycentre sweeps against crossings, ports spread along each box, orthogonal edges, a cycle's closing edge looped round the right); cells alone make a grid; anything else, a plot. A mark resting on a fact in a violation is drawn loudly, so constraints show on views as they do beside items.

Supporting elements built with it: `rule`, so a computation is written once and used in views, constraints and derived text; rules work under negation, disjunction, findall and forall; a violation found through a rule rests on the facts under it; the outline is offered to goals as `item_text/2` and `item_under/2`, so a view can draw the user's own notes; the planted check tries zero, negative and mixed values.

Not built: interactive selections (Vega-Lite's), editing through a view (dragging a bar to `set` its fact), colour, images, facets other than worlds, stats such as binning inside a view (a rule with findall does it), and recursive rules (so a view cannot follow paths of any length).

### Diagrams

The memex supports diagrams first-rate, with the keyboard and mouse and no pen: pens are awkward for language, and most input here is language. Studies of diagramming by pen and by mouse conflict (Apte and Kimura 1993; Forsberg et al. 2008), so a diagram earns its quality from structure and layout, not from freehand drawing.

1. **A diagram is a view.** Its nodes are items and its edges are links, held as facts, so one structure shows as an outline or as a diagram, and queries, constraints and the dataflow graph see it unchanged. There is no separate drawing format.
2. **The memex lays it out.** Layered layout for directed graphs, trees for hierarchies, and charts for data. The user pins a node by dragging it with the mouse; the pin is a fact in the journal, and layout keeps every pinned node (see Requirements and mechanisms below).
3. **Editing is ordinary editing.** A new node is a new item, typed; a new edge is a link, made with the Command quasimode and recognition on Tab. Each edit is a journal entry, so undo, versions and side-by-side comparison of two versions apply to diagrams as to text.
4. **Diagrams are live.** A diagram over a query redraws when the facts change, and each constraint's violations show on the nodes they name.

As built (12 November 2026): diagrams are views (§ Views): node and edge marks over the user's facts, laid out in layers. The five diagram kinds in the table below are not built as kinds; a flowchart, tree or argument map is node and edge layers over the facts that hold its steps or links. Adjacency matrices are cell marks. The layout follows the table's first rows (fewest crossings, straight paths); pins, size limits and splitting into linked diagrams are not built.

#### Requirements and mechanisms

The requirements come from the literature on diagrams; the mechanisms are proposed. The evidence column says how firmly each requirement stands.

| Requirement | Source | Evidence | Proposed mechanism |
| --- | --- | --- | --- |
| Minimise edge crossings; they matter far more than bends or symmetry | Purchase 1997 | strong; symmetry inconclusive | layout's first objective is fewest crossings (layered layout with median ordering of each layer), then straight paths, then bends; symmetry is not an objective |
| Keep paths continuous and straight, and nodes on them few-branched | Ware, Purchase, Colpoys and McGill 2002 | measured; weights not confirmed | long edges run straight through their layers; the path the user follows (a trail, or the main path of a flowchart) lies on one vertical line |
| Put related things together, so the reader need not search | Larkin and Simon 1987 | foundational theory | every label sits on or beside its node, with no legend; an item's annotations and constraint violations show beside it; lines join a node to its item in an outline pane |
| One symbol for each concept, easy to tell apart, suggestive of its meaning, few in number, with text beside the graphics | Moody 2009 | design theory; four of its nine principles confirmed, five from memory | a fixed set of node shapes and line styles, one for each kind of item or link, told apart by shape and line style rather than colour; every symbol carries a text label |
| Manage complexity by splitting into linked diagrams | Moody 2009; DRAKON's silhouette | design theory and practice | a diagram over a size limit splits along the outline hierarchy into linked sub-diagrams, joined by Leap, at the size limits below |
| Fit the notation to the task | Moody 2009 (cognitive fit) | design theory | five diagram kinds, each with its own layout: flowchart, argument map (supports and opposes), tree, chart, and adjacency matrix |
| Charts: position on a common scale is judged most accurately, then length, angle and area, with colour last | Cleveland and McGill 1984; replicated by Heer and Bostock | strong | dot and bar charts on a common baseline; no pie charts; no quantity encoded in colour or brightness |
| Flowcharts: vertical flow, right angles only, no crossings, the main path straight down, exceptions to the right, branches ordered left to right | DRAKON | practitioner rules, untested alone; agrees with Purchase on crossings | the flowchart kind follows DRAKON's rules: main path on one vertical, worse outcomes further right, right-angle routing |
| Avoid meaning carried by layout alone, viscosity and hidden dependencies | Green and Petre 1996 | analytic framework | position carries no meaning the facts lack, so no edit forces a manual re-layout; dependencies are links, shown on request |
| Keep a changing diagram stable | Archambault and Purchase 2011–2013 | weak: helped navigation only; side-by-side views beat animation | pins and minimal change when the user navigates a diagram; versions compared side by side, not animated |

These limits bound a diagram's size; none is the often-quoted 7 ± 2, which misreads Miller.

| Limit | Value | Source | Mechanism |
| --- | --- | --- | --- |
| Local: elements related in one reading step | about 4 chunks (3–5) | Cowan 2001, 2010: the span of working memory | along the path a reader follows, a node branches to at most about 4; more branches are grouped under one node that opens on request |
| Whole diagram, node-link | about 50 nodes when dense, about 100 when sparse | Yoghourdjian et al. 2020: shortest-path tasks, 25–175 nodes, with EEG | a diagram over the limit splits into linked sub-diagrams; the limits are starting values, to be measured on the memex's own diagrams |
| Whole diagram, other tasks | above about 20 nodes, an adjacency matrix beats a node-link diagram on most tasks except finding paths | Ghoniem, Fekete and Castagliola 2004; weaker at 50 nodes in a replication | a large graph read for anything but paths can also be shown as an adjacency matrix |

Time and errors understate load: the same performance can cost different mental effort (Huang, Eades and Hong 2009), so a measurement of these limits records effort as well. Sources: [Cowan 2001](https://memory.psych.missouri.edu/assets/doc/articles/2001/cowan-bbs-2001.pdf), [Cowan 2010](https://pmc.ncbi.nlm.nih.gov/articles/PMC2864034), [Yoghourdjian et al. 2020](https://arxiv.org/pdf/2008.07944), [Ghoniem et al. 2004](https://ieeexplore.ieee.org/document/1382886), [Huang, Eades and Hong 2009](https://dblp.org/rec/journals/ivs/HuangEH09).

Sources: [Purchase 1997](https://link.springer.com/doi/10.1007/3-540-63938-1_67), [Ware et al. 2002](https://research.monash.edu/en/publications/cognitive-measurements-of-graph-aesthetics/), [Larkin and Simon 1987](https://mechanism.ucsd.edu/bill/teaching/F12/cs200/Readings/larkin.whyadiagramissometimesworth.1987.pdf), [Moody 2009](https://ieeexplore.ieee.org/document/5353439), [Cleveland and McGill, summary](https://www.cs.ubc.ca/~tmm/courses/533-09/slides/percep.pdf), [DRAKON rules](https://drakon-editor.sourceforge.net/language.html), [Green and Petre 1996](https://www.academia.edu/3050347/Usability_Analysis_of_Visual_Programming_Environments_a_cognitive_dimensions_framework), [Archambault and Purchase 2011](https://research.monash.edu/en/publications/animation-small-multiples-and-the-effect-of-mental-map-preservati/), [Archambault and Purchase, navigation](https://eprints.gla.ac.uk/66915).

### The PC prototype

The prototype is a program in Rust, with a window of its own, and SWI-Prolog, split at one interface, the query protocol below, which is fixed first. Rust holds the interface, the store, the journal writer and the format's tools; SWI-Prolog, run as a child process, holds the facts, rules, constraints and the dataflow engine (incremental tabling), and runs s(CASP) and APE. There is no web interface. It puts the memex in use early: journal, outline, quasimodes, dataflow, s(CASP). Each side can be replaced on its own.

The interface is laid out with ratatui in a grid of cells held in memory, and painted by egui through wgpu, in a window that winit opens under X11 or Wayland. winit gives key releases, for quasimodes (see Quasimodes, not modes), and each key's place on the keyboard. Images in place (figures and files from `blobs/`, charts and diagrams drawn as images) are not built; egui can draw them. Until 17 November 2026 the memex ran in a terminal with kitty's keyboard and graphics protocols. The prototype is also the version for others: a PC is what other people and their organisations can run.

#### Estimate for the PC prototype

These are estimates by judgement, not measurements. They were made for a browser client and are not yet revised for the program in Rust; they assume a client talking to SWI-Prolog over the query protocol, APE and s(CASP) as they are, no trained model, and one experienced developer; the second column has Claude writing the code while the author directs and reviews.

| Part | Weeks, by hand | Weeks, with Claude | Why |
| --- | --- | --- | --- |
| Query protocol, journal, panes, count of actions | 6–10 | 1–2 | well specified and routine |
| Outline editor: items, transclusion, links | 3–5 | 1–2 | editing behaviour needs many rounds of trial |
| Quasimodes: Leap, Command with noise words, recognition, ?, Suppose | 2–3 | 1–2 | their feel is judged by hand; the window system reports key releases, but the system takes some keys |
| Dataflow, constraints and worlds on SWI's incremental tabling | 4–8 | 2–4 | the most uncertain part: incremental tabling is unchecked, and s(CASP) is not tabled |
| Diagrams: layered layout, DRAKON flowcharts, argument maps, matrices, charts, pins | 4–8 | 2–3 | layout code compresses; DRAKON's routing and the look need review |
| “Do you mean?” through APE's restatement and Clex | 1–2 | 0.5–1 | APE already runs |
| Undo tree, retraction and the history pane | 2–4 | 1–2 | the journal already holds the entries; the pane follows the rules for diagrams |
| A/B comparison | 3–5 | 1–2 | linked panes, superposition and the difference table |
| Importing results with provenance | 2–3 | 1–2 | helpers for Python, R and Julia, and the reader |
| Hash chains, dates and the open journal format | 1–2 | 0.5–1 | standard parts: SHA-256, canonical JSON, JSON Lines |
| Documents in and out through Pandoc's tree | 2–4 | 1–2 | mapping the tree to the outline both ways; re-import reuses A/B comparison |
| Uncertainty: intervals, GUM propagation, Monte Carlo, weighted worlds, fuzzy degrees | 3–6 | 1–3 | existing libraries for intervals and sampling; the choice of method and the three-valued constraints are new |
| Signed entries and journal exchange | 2–4 | 1–2 | standard signatures; bundles reuse import, worlds and A/B comparison |
| Integration and daily use | 2–4 | 1–2 | the author's use sets the pace |
| **Total** | **36–68** | **13–28** | overlapping parts shorten the second column |

A scripted demonstration of the user story's four scenes takes about 4–6 weeks by hand, or 1–2 with Claude. Published evidence on speed-ups from AI is mixed (recalled, not checked): about 56% faster on one small, well-defined task with Copilot (Peng et al. 2023), and about 19% slower for experienced developers in large codebases they knew (METR 2025). This prototype is new code with a written design, nearer the first case, so the second column assumes the gain falls mainly on writing code, not on the loops of design and feel. The prototype answers whether the interaction works and how much of SWI-Prolog the memex uses.

#### Mechanisms considered

Every candidate from NLS/Augment, Xanadu, notebook environments and live simulation has been settled. Adopted: X3, X4, N2, N8 and J4 under The journal; L1–L6, with J1, J2 and J6, under Dataflow; N3, N5, N6, X1, X2, X5, J3 and J5 under Views, references and anchors; N1, N4 and N7 under The outline model. J7 is implicit in treating everything imported as a claim (see Claims and beliefs). N9, N10 and X6 were dropped. The sources are listed below.

| ID | Mechanism | Source | Outcome |
| --- | --- | --- | --- |
| N1 | Explicit statement hierarchy | NLS | adopted: The outline model |
| N2 | Named statements and links | NLS | adopted: The journal |
| N3 | Markers | NLS | adopted: anchors |
| N4 | Structural navigation | NLS | adopted: The outline model |
| N5 | View specs | NLS | adopted: views |
| N6 | Freezing | NLS | adopted: views |
| N7 | Editing by entity | NLS | adopted: The outline model |
| N8 | Who changed what, and when | NLS | adopted: The journal |
| N9 | Bootstrapping | NLS | dropped |
| N10 | Shared-screen conferencing | NLS | dropped |
| X1 | Transclusion | Xanadu | adopted: references |
| X2 | Links that cannot break | Xanadu | adopted: anchors |
| X3 | Permanent addresses for every span | Xanadu | adopted: The journal |
| X4 | Every version kept, with branches | Xanadu | adopted: The journal |
| X5 | Side-by-side versions | Xanadu | adopted: views |
| X6 | Transcopyright | Xanadu | dropped |
| J1 | Cells mixing prose, code and output | JupyterLab | adopted: Dataflow, reactive documents |
| J2 | Document separate from the engine | JupyterLab | adopted: Dataflow, reactive documents |
| J3 | Synchronised views and mirrored output | JupyterLab | adopted: views and references |
| J4 | A log of computation | JupyterLab | adopted: The journal |
| J5 | Saved workspaces | JupyterLab | adopted: workspaces |
| J6 | Code blocks as functions | Org-mode Babel | adopted: references; Dataflow |
| J7 | Untrusted output until trusted | JupyterLab | implicit: imports are claims |
| L1 | Recomputation by dependency | Excel, Observable | adopted: Dataflow |
| L2 | Reactive documents | Bret Victor | adopted: Dataflow |
| L3 | Up and down the ladder of abstraction | Bret Victor | adopted: Dataflow |
| L4 | Parameters as controls | Mathematica | adopted: Dataflow |
| L5 | Named scenarios compared | Excel | adopted: Dataflow |
| L6 | Response-time limits | Nielsen | adopted: Response time |

Sources: [NLS (Wikipedia)](<https://en.wikipedia.org/wiki/NLS_(computer_system)>), [The Mother of All Demos](https://en.wikipedia.org/wiki/The_Mother_of_All_Demos), [About NLS/Augment](https://www.dougengelbart.org/content/view/155/), [Engelbart 1968 paper](http://dougengelbart.org/content/view/140/), [Augmenting Human Intellect](https://www.dougengelbart.org/content/view/138/), [Project Xanadu](https://en.wikipedia.org/wiki/Project_Xanadu), [Transclusion](https://en.wikipedia.org/wiki/Transclusion), [Xanalogical structure](https://xanadu.com.au/ted/XUsurvey/xuDation.html), [Transcopyright](https://xanadu.com/xuTco.html), [Enfilade](<https://en.wikipedia.org/wiki/Enfilade_(Xanadu)>), [JupyterLab overview](https://jupyterlab.readthedocs.io/en/latest/getting_started/overview.html), [JupyterLab notebooks](https://jupyterlab.readthedocs.io/en/latest/user/notebook.html), [JupyterLab documents and kernels](https://jupyterlab.readthedocs.io/en/latest/user/documents_kernels.html), [Project Jupyter](https://en.wikipedia.org/wiki/Project_Jupyter), [Org-mode Babel](https://orgmode.org/worg/org-contrib/babel/intro.html).
