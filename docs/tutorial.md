# Tutorial: a first session

This tutorial takes about forty minutes (an estimate), in four parts, in
one session. docs/introduction.md says in a page what the notebook is
for; this is the same, done.

The notes are about lead in the water of Kestrel Vale. A lab has tested
a well and found lead above the town's action level; the council says
the water is fine. You keep the lab's reading, the council's claim and a story about
both, and the notebook checks one against another. The town, the
council, the lab and every number are invented. The same steps serve a
scientist with results and a paper, a journalist with sources and a
story, an engineer with figures and a budget, and an author with a
draft and an editor.

Part A is all you need for a first day. It teaches five ideas, each
used before the next:

- an **item**, a line of your outline, which keeps its place and its
  address;
- a **statement**, a sentence the notebook reads and can reason with;
- a **claim**, what a source says, kept apart from what you believe
  until you adopt it;
- a **finding**, a line under an item that says what one of your rules
  found there;
- a **world**, a "what if" beside the actual one.

and a few keys: typing, Enter and Tab; Shift with an arrow to select;
Left Ctrl for a command, with `?` to list and Esc to cancel; F3 to adopt
and F4 to take back; Super to suppose. Left Ctrl with Z undoes, as Ctrl+Z
does in any program (the right Ctrl key does not).
Every command has one shape, a verb and then what it acts on:
`adopt world`, `dismiss change 61`, `go link 1`, `show as chart`. Typed
alone, a verb takes what you have selected, or the defaults the foot
shows, and asks for what it lacks.

- A. A claim, checked (about ten minutes): you write the lab's reading,
  record what the council said against it, and set a limit. The
  notebook catches the conflict and the reading over the limit. You
  question the council's claim, try adopting it, and try what follows
  if the council were right, without changing what you believe.
- B. Your documents: you import a draft of the story, take in an
  editor's revision change by change, find words anywhere in your
  notes, and catch a quotation that no longer says what its source
  says.
- C. Boxes that compute: a small budget for the repair, written in
  sentences, that answers questions and checks itself every time a
  number changes.
- D. Time, views, and leaving: the budget as a chart that shows what
  breaks a rule; the council's figure given the year it was said, so
  that two readings become a change, not a conflict; the readings drawn
  over the years; and why the record is signed.

The rest of the notebook, such as link types, labels as addresses and
the view's marks, is listed where you need it: press `?` in Command, or
right-click what is on the screen.

The key names are the defaults; if you have changed them
(docs/guide.md, § 4.3 Configuration), use yours.

## A. A claim, checked

### 1. Start

You need a desktop under X11 or Wayland; the notebook opens a window of
its own. Then, from the repository:

```bash
./dev-shell
```

```bash
make run JOURNAL=$HOME/adversaria-tutorial \
  KEY=$HOME/.adversaria-tutorial.key
```

The first run makes a signing key and a new journal. The journal is
permanent: nothing you do is ever erased from it. That is why this tutorial
uses its own journal, which you can delete when you are done.

**If your desktop takes Super.** Some keys start a kind of input:
Left Ctrl a command, Alt a leap, and Super (the Windows or Command key)
a supposition. Many desktops open a launcher or an overview when Super
is pressed, and then the notebook never sees it. Before you start, tap
Super once. If the foot of the window then shows `COMMAND (latched)
suppose (that)`, the notebook has the key: press Esc to close that line,
and go on below the configuration. If anything happens outside the
window instead, give Suppose another key: press Esc if the foot shows a
command line, quit the notebook (F10), make the directory for its
configuration,

```bash
mkdir -p ~/.config/adversaria
```

and put these lines in `~/.config/adversaria/config.toml`:

```toml
[quasimodes]
suppose = ["RightControl"]
```

Right Ctrl has no other job, so it is free for this. Start the notebook again,
and use **Right Ctrl** wherever this tutorial says Super. (If you set
`XDG_CONFIG_HOME`, the file goes there instead; docs/guide.md,
§ 4.3 Configuration, says where else it may be, and lists every key
name.)

**If Right Alt is AltGr.** On many keyboard layouts (UK, most of
Europe), Right Alt is AltGr: a letter typed while it is held becomes
another character, so Leap down finds nothing. Hold Left Alt wherever
this tutorial says Right Alt: it leaps up, and wraps round the outline,
so it reaches the same items. (Read from the code and the layouts; not
tried on a keyboard.)

The window is the memex, the notebook. It has a top bar, your outline on
the left, and a second pane on the right. The outline says:

    Type to write the first item.

and, under it, the keys to know, which this tutorial takes in turn.


### 2. A fact, and a note

*Why: a fact is a sentence the notebook can check against what others
say, and compute from. Everything else is a note for you.*

Type `The wells`, press Enter for a new item, and press Tab to put it
under the first. Type the lab's reading of Well 3, in parts per
billion, with the year it was taken:

`The lead of Well-3 is 18 in 2024. The label of Well-3 is "Well 3".`

Press Enter and type an ordinary note:

`The lab found 18 parts per billion in Well 3 in March 2024.`

Stop typing for a second. There is no Save: what you type is kept a
second after you stop. The outline shows:

    ▼ 1. The wells

The first item under it has turned cyan: the notebook has read it as two
facts. It reads Attempto Controlled English (ACE), English with one
meaning per sentence. `Well-3`, with a capital and a hyphen, is the name
of one thing; its label is how the notebook will write it in words. The
sentence leaves out the unit; you know that 18 is parts per billion.
`in 2024` gives the reading its time: a reading of lead is true of a
time, not for ever, and the notebook keeps the year beside it.

The note stays in the usual colour. It is not ACE, so it stays prose,
and a dim line at the cursor says where the parser stopped:

    prose: not ACE, it stops at The lab <> found 18 parts per billion in Well 3 in March 2024.

The parser reads the note as you wrote it, and ACE itself has only the
present tense. The notebook reads a plain sentence in the past (16.
Time, below), but not this one: ACE has no units such as parts per
billion, and writes a month of a year as 2024-03. Nothing is wrong:
most of a notebook is prose. Only short, plain sentences such as the
first become facts.

Press Up to put the cursor on the fact. The right pane is the
inspector: it shows what is known about the item the cursor is on, and
follows the cursor. Here it shows, under `READ AS`, what the notebook
read, in Prolog, the language it reasons in:

    fact  lead(well_3, 18)
    fact  holds_at(lead(well_3, 18), 2024)
    fact  label(well_3, "Well 3")

You need not read Prolog. It is there so you can see that the notebook
understood you. Press Down to go back to the note.

### 3. A claim, and the rules that catch it

*Why: notes mix what you checked with what someone told you. Here the
notebook keeps them apart, and notices when they disagree, or when what
you checked breaks a limit.*

Press Enter and type what the council said, which you have not checked:

`Council says that the lead of Well-3 is 9.`

This is a claim: what a source, Council, says. It is kept apart from
what you believe until you adopt it. It gives no year, so for all the
notebook knows it is of the same time as the lab's. Now say what must
never happen: one well with two readings at once. Press Enter and type

`Nothing has more than 1 lead.`

Stop for a second. The notebook reads it as a rule, a constraint, and
says:

    constraint Nothing has more than 1 lead kept: it fires on a planted violation

Before keeping a rule, the notebook tries it on a made-up case that
should break it (a "planted violation"). A rule that could never fire
would give false comfort, so such a rule is refused. This one fires, so
it is kept.

The top bar now says `1 disagreement between sources`, and under your
fact is a finding, a line that says what the rule found there:

    ? sources disagree under constraint 1.4: 18 here; 9 in 1.3

Items are addressed by number, and each shows its address before its
text: 1.3 is the third item under item 1, the claim, and constraint 1.4
is the rule you just wrote. It is a disagreement, not a constraint
violation, because 9 is only a claim. You wrote the rule once; it now
checks every reading in the notebook, those you add later and those
that arrive from documents and sources.

Now the limit. Say the action level in Kestrel Vale, above which the
water must be treated, is 15 parts per billion. Press Enter and type

`The lead of Well-3 is not greater than 15.`

and stop for a second. The notebook says

`constraint The lead of Well-3 is not greater than 15 kept: it fires on a planted violation`

and the top bar says

    1 constraint violation · 1 disagreement between sources

A second, louder finding is under your fact:

    ‼ breaks constraint 1.5: lead(well_3, 18) here

This one is a violation: two things you believe, the reading and the
limit, cannot both hold. Here that is the news, not a fault in your
notes, and the finding stays until the reading or the limit changes.

### 4. Question the claim, adopt it, take it back

*Why: before you rely on a claim, you want to know who else makes it,
and what it would break.*

Move the mouse pointer over the claim. It is underlined, and the foot
says what the mouse does there:

    click: go to 1.3 · right-click for: adopt its claims; adopt them instead of what they contradict; the verbs that apply to it

What the screen shows stands for your notes themselves, so the mouse
acts on them: a right-click offers what can be done with this claim.
The keys do the same. Press Up twice to put the cursor on the claim.
The inspector shows the constraint the claim's finding comes from, then
five questions about the claim:

    CLAIMS OF 1.3 · WHO SAYS THEM

It shows who else claims it, `who claims the contrary` (your reading),
its source, the source's record, and what adopting it would do:

    adopting it would raise 1 violation of Nothing has more than 1 lead

Press **F3** to adopt the claim. It is now a belief, with its source kept.
The top bar says `2 constraint violations · 1 disagreement between
sources`, and a loud finding appears above the first:

    ‼ breaks constraint 1.4: 18 here; 9 in 1.3

Two beliefs now conflict. Press **F4** to take the adoption back:
`retract`, the item's last entry. The foot asks first,
`Enter retracts it · Esc keeps it`; press Enter. The notebook says the
adoption is retracted, the top bar says
`1 constraint violation · 1 disagreement between sources` again, and
the conflict between the beliefs is gone.
Because the source is kept with every adoption, you can take back what
rests on a source if it proves wrong; the adoption and its retraction
both stay in the journal.

### 5. Suppose

*Why: when you do not yet know which source is right, try each without
changing what you believe.*

Tap **Super** (the Windows or Command key; if your desktop takes it,
see "If your desktop takes Super" in step 1): press it and let go, with
nothing typed between. Super opens a command line with `suppose`
already typed: a supposition is a command, `suppose`, and the key saves
you typing it. A tap keeps the line open until you press Enter. The foot
of the screen says:

    COMMAND (latched)  suppose (that) ‹text› [Council says that the lead of Well-3 is 9.]

The claim under the cursor, in square brackets, is the default: what you
type replaces it. Under it is what to do:

    type a statement · ? lists what may come next · Esc cancels · Enter, or tap again, offers its readings, or a world of that name if none

Type `the lead was 9`. The foot now says:

    not ACE: the lead <> was 9. · Tab: was → is (or was → wads, was → wags) · Enter, or tap again, offers its readings

That is not a mistake. `not ACE` means the sentence is not in the
controlled English the notebook reads exactly, which has no past
tense; Tab would mend it by changing a word. Leave it as it is, and
press Enter. The notebook reads your sentence against the facts
instead, finds the reading it is about, and asks, naming the well by
its label:

    Do you mean: Suppose that the lead of Well 3 is 9.  Enter: yes · Esc: no

Press Enter. A second world opens beside the actual one, row for row:

    WORLD · SUPPOSE THE LEAD WAS 9

and the top bar says `worlds actual | suppose: the lead was 9`.
The supposed world's first row is what it supposes, as the notebook
reads it: `supposed: lead(well_3, 9)`.

In the supposed world the lab's 18 is set aside, so neither rule is
broken; the notebook says `set aside in this world: 1.1`. Item 1.1 also
states the well's label, which stays, so its row is not struck through;
it is marked `(1.1 set aside here: lead(well_3, 18))`, the fact set
aside, as the notebook reads it. Under each rule the supposed world
counts `0 violations, 0 disagreements`; the actual world, beside it,
still counts `1 disagreement` under the first and
`1 violation, 0 disagreements` under the limit. A count or a row that
differs between the worlds is bold and underlined. Your actual world is
untouched.

While a supposition is open, the foot says how to leave it:

    go actual leaves it open · dismiss world (F9) drops it · adopt world keeps it

Now run a command. Tap **Left Ctrl**, type `dismiss world`, and press Enter:
what you type after the tap is a command, shown at the foot of the
screen. A command is a verb and then what it acts on: `dismiss` sets
something aside, here the world, and `adopt` holds it, as F3 held the
claim. You are back in the actual world. The supposition stays in the
journal; the notebook says so: `it stays in the journal`. (`adopt world`
would instead make the supposed world the actual one, and `go actual`
would leave it open, to return to with `go world the lead was 9`.)
Next time, there
are quicker ways: F9 dismisses a supposed world at once, as the foot
says; a command the foot suggests is a click, so you can click `dismiss
world` there; and the Menu key (or Shift+F10) offers each way to leave
the world.

While Command is on, `?` lists the commands that match what you have
typed, and Tab completes a command's name; Esc, or Backspace on an
empty line, leaves without running anything. For a few letters you may instead
hold the key while you type and let go to finish. The foot says which you are in: `COMMAND (latched)`
after a tap, and while you hold the key before you press another,
`release now to type without holding`. Every "run the command" below
means either way.

## B. Your documents

### 6. Import a draft

*Why: a draft and its sources belong in one place, where the same rules
check both.*

Run the command

`import document docs/tutorial/draft/story.md`

(the path is from the repository, where `make run` started; Word,
OpenDocument, LaTeX and HTML documents import the same way). The
notebook says `imported story.md: 6 items; losses: none`, and the story
is in your outline, its headings as levels:

    ▼ 2. Lead in Kestrel Vale

The last item says `The council said the water was safe.`

### 7. An editor's revision

*Why: when someone sends a new version, you want to see each change
and choose, not just receive the new text.*

Your editor has revised the story. Import their version, under the
same file name:

`import document docs/tutorial/revised/story.md`

The notebook compares it with what you imported before, and opens the
changes in a world of their own, one entry each:

    WORLD · REVISION OF STORY.MD

    change 61  changed 2.2.1: “The council said the water was safe.” → “The council has shown that the water is safe.”
       from the revision of story.md
    change 62  added: “The council will test every well again in June.”
       from the revision of story.md

The council said the water was safe; it has shown nothing. Dismiss that
change: right-click it, and the menu offers `dismiss this change`; or
run, by its number, `dismiss change 61`. The foot of the screen says
`nothing depends on it · Enter dismisses it · Esc keeps it`; press Enter,
and it says `dismissed change 61` and what the change did. Then run
`adopt world` to keep the rest. The story keeps
`The council said the water was safe.` and gains
`The council will test every well again in June.` If your numbers
differ (they count every entry, so a typo adds one), use the numbers on
your screen.

### 8. Leap

*Why: an outline soon grows past a screen. Leap moves by what you
remember, not by arrowing.*

Hold **Right Alt** (Leap down), type `exceeded the action level`, and
release. As you type, the cursor goes to the next item holding what you
have typed so far, past the end and round to the top, and stays when
you let go: on the lab's report. Left Alt leaps up; `?` while holding
lists every match. If no item holds what you typed, Enter makes an item
of it; when an item holds something a letter or two away, the first
Enter only warns, and names it.

To see every item that holds a word, select it and run `find`. Press
Left once, then hold Shift and press Left five times: `level` is drawn
reversed, selected. (A drag of the mouse selects too.) Run `find`:
typed alone, a command takes what is selected, so the inspector's place
beside the outline now lists the items that hold it, numbered, under
`MATCHES OF “level”`, each a click away. Typed in full, `find level`
does the same. `find` also lists the items that link to a page, by a
label or a `[[link]]` (`find #draft`), and those that a rule's findings
mark (`find violations`). Run `find` alone, with nothing selected, to
have the inspector back.

### 9. A quotation checked

*Why: a quotation retyped, shortened or edited can stop saying what its
source says, and no one notices.*

Change the quotation as a careless edit might. With the cursor on it
(leap to `exceeded the action level` again if it has moved), press End,
erase `exceeded the action level.` with Backspace, and type
`neared the action level.` Then run

`check quote`

The notebook compares the item with the document it came from, as it
was imported, and says `quote check: misquoted`. Put the words back:
leap to `neared the action level`, press End, erase
`neared the action level.` and type `exceeded the action level.`, and
run `check quote` again: `quote check: quoted`.

(`check source`, on an item that states a paper's DOI, asks Crossref
whether the paper exists, is what you claim, or has been retracted. It
needs the network, so this tutorial does not run it.)

### 10. A note linked, followed, and back

*Why: a note is worth more beside what it is about, and you want to get
there and back without losing your place.*

With the cursor on the lab's report, press End, then Enter, for a new
item after it, and type `Check this against [[Lead`. While the text
cursor is in an open `[[`, a dim line under the item lists the items
whose names fit what you have typed:

    [[ Lead in Kestrel Vale · Tab completes

Press Tab: the name is completed, and the link closed with `]]`. At the
pause the note links to the story's heading. The right pane shows the
selected item's links, under its address:

    LINKS OF 2.1.3
    link →
      2. Lead in Kestrel Vale  1

Run `go link 1` (or click that line). The cursor goes to the heading,
and the inspector lists your note among the items that link to it:

    link this ←
      2.1.3. Check this against [[Lead in Kestrel Vale]]  1

Press **F7** (`go back`; a mouse's back button does the same): the
cursor returns to your note. F8 (`go forward`) goes forward again.

On the heading again, right-click its row in the outline. After what
the heading offers, the menu lists the verbs that apply to it, each
saying what it will do: `link it to 2.1.3, the item you came from`,
`move it after 2.1.3, the item you came from`,
`delete it and its branch`, and the rest. (The Menu key, or Shift+F10,
opens the same menu at the cursor.) Press Esc, and do the same with a
command: hold Left Ctrl and type `link`. The foot shows what the link
would take:

    link (from 2) (to) ‹item› [2.1.3] (as) ‹word› [link]

Each part in square brackets is a default: here, the item you last
jumped from, your note. Let go, and the heading links back to it. A verb
typed alone takes its defaults; for a part with none, it asks, and
waits until you type it or point at it. Press F7 to return to your
note.
`go`, Leap and a click on a link are jumps, which `go back` retraces;
arrow keys are not. `go` takes every way of moving: an address
(`go 2.1`), a link (`go link 1`), the trail (`go back`), or the
outline's structure (`go next`, `go parent`, also Left Ctrl with an arrow).

## C. Boxes that compute

*Why: a spreadsheet computes, but does not check itself, and a what-if
overwrites the real numbers. Here rules are checked every time a number
changes, and a what-if sits beside the original.*

### 11. Boxes, rules and a question

Say the council has a fund for the fix, and you are costing it, in
thousands: the repair of Well 3, and a survey of the other wells.

Leap to `greater than 15` (the limit of part A), press Enter for a new
item, and Shift-Tab to bring it to the top level. Type `Budget`. Press
Enter, then Tab to put the new item under Budget, and write one
sentence per item, pressing Enter between them:

- `The fund is 2000.`
- `The repair is 1200.`
- `The survey is 400.`
- `If the repair is X and the survey is Y then the cost is X + Y.`
- `If the fund is X and the cost is Y then the rest is X - Y.`
- `What is the rest?`

Stop for a second. Every item turns cyan. "The fund", with no owner, is
a box: a value with a name. The cost and the rest are not boxes you
set; rules compute them. The question is answered on the line under it:

    → 400

A question written in an item stays, and its answer follows the facts.
To ask once without keeping it, type the question itself on the Command
line: tap Left Ctrl, type `What is the cost?`, and press Enter. A line
whose first word is no command is read by its form, and a question is
answered (`find What is the cost?` does the same). The foot says
`1 answer: Answer = 1600`, and nothing is written.

### 12. Rules between the boxes

The cost must not exceed the fund, and a box holds one value. Press
Enter and type

`The cost is not greater than the fund.`

and stop for a second. As in step 3, it is tried on a made-up case
before it is kept:

    constraint The cost is not greater than the fund kept: it fires on a planted violation

Press Enter, type `Nothing has more than 1 value.` and stop. The
notebook says
`constraint Nothing has more than 1 value kept: it fires on a planted violation`.
It says of boxes what step 3 said of readings.

### 13. Change a value

To change a value, change its sentence. Leap to `survey is 4`, press
End, erase `400.` with Backspace, type `900.`, and stop for a second.
The old survey value is taken back and the new one read. The answer
follows, `→ -100`, and the top bar says
`2 constraint violations · 1 disagreement between sources` (the
disagreement, and the reading over the limit, are part A's), with a
finding under each box involved. The notebook does not choose how to
repair it (a cheaper repair? a smaller survey?); that is yours. Leap to
`survey is 9`, and in the same way make it `500.` Now `→ 300`, and the
top bar says `1 constraint violation · 1 disagreement between sources`:
the budget's violation is gone, and part A's remain.

### 14. What if

Say a contractor quotes 1600 for the repair. Tap Left Ctrl, type
`repair is 1600`, and press Enter. A statement typed with no command
first is supposed, as Super supposes one (step 5); the foot says so,
`no command, so read as a statement`, before you press Enter. The
notebook asks:

    Do you mean: Suppose that the repair is 1600.  Enter: yes · Esc: no · Tab next reading

Tab would show the other reading; this first one is right. Press Enter.
The two worlds are shown side by side, row for row. In the supposed one
the old repair is struck through and marked `(2.2 set aside here)`, the
answer is `→ -100`, and the cost rule counts
`1 violation, 0 disagreements`. The notebook says:

    supposed; set aside in this world: 2.2; left for you: 1 violation of The cost is not greater than the fund

The old repair is set aside, because a box holds one value. The fund
and the survey stay: with them, the new repair breaks the cost rule,
but any of the three could be the one to change, so the notebook leaves
that to you.

Run `dismiss world`; the actual budget still says `→ 300`.

## D. Time, views, and leaving

*Why: a chart drawn from your facts changes as they do, and shows what
breaks a rule; and most of what you record is true of a time, not for
ever.*

### 15. A chart of the boxes

Leap to `what is the rest`, press Enter, and Shift-Tab to the top level.
Type `Spending chart`. Then run two commands, which draw it in layers, a
mark for each answer to a query:

- `show as chart`, which writes the layer `bar(x(C), y(V)) where box(C, V)`
- `show refline(y(I)) where box(fund, I)`

The first draws a bar for each box, as high as its value; the second, a
line across the chart at the fund. (`show` alone would draw the first:
a chart is its default.) The chart is drawn under the item,
and the right pane says `VIEW · 2 LAYERS`. These are Prolog queries;
docs/guide.md, § 3.3 has recipes to copy for line charts, tables, Gantt
charts and flowcharts.

Leap to `survey is 5` and make it `900.` again. The survey bar rises,
and the values above the three bars, `900`, `2000` and `1200`, turn red:
the cost rule's violation rests on the fund, the repair and the survey,
and so does every bar. Leap to `survey is 9` and make it `500.` to put
it back.

### 16. Time

*Why: two readings that disagree may both be right, if they were taken
at different times. A notebook that knows the times tells a change from
a conflict.*

The council's 9 comes from a statement of 2023, a year before the lab's
test. Say so. Leap to `lead of Well-3 is 9`, which leaves the text
cursor at the end of the item. Hold Shift and press Home to select its
text, and type over it:

`Council said in 2023 that the lead of Well-3 was 9.`

A time between the verb and `that` is when the source said it. What the
source said holds at that time, in the past tense as in the present.
Under `READ AS`, the inspector shows the council's claim
`holds_at(lead(well_3, 9), 2023)`, a 9 in 2023, and your own fact
`said_at("Council", lead(well_3, 9), 2023)`: when the council spoke is
your fact, not the council's claim. Stop for a second. The
disagreement is gone: the top bar says `1 constraint violation` (the
lab's 18, over the limit) and no longer
`1 disagreement between sources`. A reading of 2023 and one of 2024 are
a change, not a conflict: the rule that a well has one reading holds at
each time, not over all time. A reading with no time, as the council's
was, may be of any time, so it still conflicts.

Now a later reading. Leap to `the lab found 18`, press Enter, and type

`The lead of Well-3 is 12 in 2025.`

It turns cyan, and nothing disagrees: 2024 and 2025 are apart. A time
may be a year, a month (`in 2025-03`), a day (`on 2025-03-15`) or a
minute (`at 2PM on 2025-03-15`), and each is all of its time: `on
2025-03-15` is the whole day. `now`, `today`, `on Tuesday`, `in March`
and `at 2PM` are read on the day you wrote them (docs/guide.md, § 3.1).
Press Enter and type a sentence with a blank, `{D}`, and, between backticks,
the Prolog that fills it (all one item):

`` The lead of Well-3 fell by {D} from 2024 to 2025. `holds_at(lead(well_3, A), 2024), holds_at(lead(well_3, B), 2025), D is A - B` ``

The part in backticks is a query: `holds_at` is how the notebook keeps
a fact's time, and the query finds the two readings by their years and
their difference. Stop for a second. The item now shows text computed
from the facts:

    The lead of Well-3 fell by 6 from 2024 to 2025. [derived]

If a reading changes, the sentence changes with it; in a supposition,
each world shows its own. Prolog in backticks is how to say what
controlled English cannot; a fact, a rule or a constraint can be written
that way too. To run a query once, run `` find `holds_at(lead(W, V), Y)` ``.
It finds every reading the notebook believes, with its year, and says:

    2 answers: W = well_3, V = 18, Y = 2024 · W = well_3, V = 12, Y = 2025

Last, draw them. Press Enter, type `Lead over time`, then run:

`show line(x(Y), y(V)) where holds_at(lead(well_3, V), Y)`

The readings are drawn as a line across the years, 18 in 2024 down to
12 in 2025. The council's 9 of 2023 is not drawn: it is a claim, not a
belief, and a view draws only what you believe. Adopt it (F3, on the
council's item) and it would be.

### 17. Leave

Press **F10** to quit. What was pending is written first.

The sealer, started by `make run`, signs and dates every entry within a
fraction of a second. So you can show that a note existed, unchanged, on
a date: for a lab notebook, to show priority, or to trust your own
record. To check the whole journal, its chain, signatures and stored
files:

```bash
cargo run -q -p check -- $HOME/adversaria-tutorial
```

It prints `ok:` with counts of entries, seals, keys and blobs, or the
first fault it finds.

When you are done, delete `$HOME/adversaria-tutorial` and
`$HOME/.adversaria-tutorial.key` if you no longer want them.

## Where next

docs/guide.md describes every command, the files the notebook keeps, the
tools around it, and how to change the keys. Things this tutorial did not
show: links made by command, with a type (`link to 2 as supports`);
labels, `#draft` in an item's text, which link to the page `draft` as
`[[draft]]` does, and which `find #draft` lists (`go draft` reaches the
page's item, or the one item that links to it); a table or a graph
of your notes (`show as table`, `show as graph`); the marks a view is
drawn with, for timelines, Gantt charts and flowcharts (docs/guide.md,
§ 3.3); splitting an item into sentences (right-click it); Wikidata as
a public source to check dates against; results from a Python
analysis, which are marked when their input data changes (§ 4.1); and
your notes edited in your own text editor (`edit notes.md`), with the
memex as a language server that shows findings there (§ 4.2, Your own
editor).

A test performs every step above and checks most of the screen texts
quoted here (`crates/memex/tests/tutorial.rs`); a quoted line passes when
the screen holds it, so what follows it on the screen is not checked. If
the notebook changes and this tutorial does not, that test fails.
Limits of this tutorial:

- The test performs the steps through the memex's own key events, not
  its window. A separate test (`tests/memex_in_a_window.py`) types into
  the window under Xvfb (X11) and a headless sway (Wayland). Neither is a
  real desktop or keyboard.
- The test pauses by calling what the window calls after a second without
  keys; it does not wait a second.
- In part C the boxes are an outline, not a grid, and only whole numbers
  can be supposed.
- Views are drawn in characters, on the window's grid; they are not yet
  images.
- The `check` command above is not performed by the tutorial test; the
  acceptance tests check journals made by the memex.
- The tutorial test does not run on a desktop, so it cannot tell whether
  yours takes Super; step 1 says how to tell, and what to do.
