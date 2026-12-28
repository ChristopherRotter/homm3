# Design round 2 — one hall, every screen

Epic E21, M0. Round 1 (`../round-1/`) had six directions; the user chose from it on 2026-12-28.
Round 2 is **one** design over every screen, in one page (`index.html`). It began with two versions of
the lobby and of the ladder; the user chose one of each, and the page is refined in place since then
("The user's verdict on round 2"). What binds it: `../BRIEF.md`.

## The user's verdict on round 1

| Direction | Verdict | What round 2 takes |
|---|---|---|
| `floodlight` | the best first impression, professional; the theme suits the lobby and, surprisingly, the wiki: it stages the creature; an understated kit that lifts the whole | **the base**: the two beams, the lobby's opening, the wiki's staging, the griffin, the restraint |
| `floor` | the hex hall fits the game; the reachable cells on the creature page; data simple but effective ("readability matters"); **the best emblems by far**; a lean kit | the hall from above, the reach grid, the plain tables, **the emblems**, the seat hexes |
| `liquid` | a refined, elevated kit; the lobby's table presentation is neat and effective; the moving background is a bit much | the glass (rim, bend, depth), the glass tables as the hall's list view |
| `altitude` | the vertical ladder works very well; the kit is alright; **the dial is a total miss** | the vertical rating axis |
| `window` | out: distracting, hard to read | nothing |
| `reeded` | out: not inspiring enough | nothing |

So, for every later round: **nothing moves behind text unless something happened; no dial, gauge or
ring; readability before atmosphere wherever data stands.**

## The user's verdict on round 2 (2026-12-28)

"Match first, to scale": the lobby **opens with the featured match**, the hall comes below it; the ladder
is **true to scale**. The other versions (the hall as the page, even rows) are gone from the code; the
commit `db13d964` still has them. Refined after it:

- **A player's page** speaks the design's own forms below the history: the emblems of the ladders played,
  every game as a hexagon in two armies that face each other (attacking, defending; filled is won, both
  at one scale), the opponents as tallies of hexagons. No bars, no percentage column.
- **The ladder on a phone** has a beam under every name: long and narrow is sure, short and wide is
  doubtful, by the same formula as on the mast.
- **The hall with 200 tables** fits a window from 1200 px: its five blocks stand side by side, and the
  floor is as high as the window allows.

## The design in four sentences

1. **Light.** Two floodlights, warm from the left (the attacker's side) and cold from the right (the
   defender's), are the only light. They point at what the page is about, move when that changes,
   and then stand still.
2. **Floor.** What can be occupied is a hexagon: a seat, a table's middle, a battlefield cell, a
   tier's emblem. Taken is lit, free is dark glass with a rim.
3. **Glass.** What floats over the hall is smoked glass with a thickness: its rim takes the colour
   of the lamp it faces and bends what passes behind it. Data lies on the quiet, nearly opaque kind.
4. **Height.** A rating is always vertical: the ladder's mast, a player's history, the tiers.

**Corners:** what announces has its top right corner cut by the beam's angle; what holds data is
square; what you press is round; what you can sit on is a hexagon.

## Screens

| Hash | Screen | File |
|---|---|---|
| `#lobby` | the hall: the opening, the ranked queue, the tables from above or as a list | `lobby.js` |
| `#queue` | the wait, the match found, start, declined, result | `lobby.js` |
| `#ladder` | the standings on a mast, true to scale | `ladder.js` |
| `#player/<name>` | a player: standings per ladder, history, record, games, opponents; a bot's lineage | `ladder.js` |
| `#tiers`, `#season` | what the emblems mean; a closed season's archive | `ladder.js` |
| `#stats` | the numbers of a server's games; the faction matrix | `records.js` |
| `#replays`, `#replay/<id>` | the archive and one replay | `records.js` |
| `#servers`, `#news`, `#post/<n>` | the halls nearby, the feed, a post | `states.js` |
| `#wiki` | the library's index and search | `wiki.js` |
| `#creature/griffin`, `#rule/<id>`, `#quirk/<id>` | the three page types | `wiki.js` |
| `#down`, `#full`, `#version`, `#key`, `#lost`, `#allow` | the server is away, is full, speaks another protocol, has another key; no such page; allowing this browser | `states.js` |
| `#kit` | the foundation: emblems, seats, glass, buttons, colours, type | `kit.js` |

`core.css` and `core.js` are the foundation every screen stands on; `data.js` is made by
`make_data.py` (players and results invented, rules and creatures read from this repository).

## How a screen is built

- A screen registers with `H.screen(id, { title, theme, light, lightPhone, versions, html(arg), ready(main, arg) })`
  in its file; `html` returns the page, `ready` wires it and may return a function called on
  leaving (stop every timer there). Listen on `main.firstElementChild` or on own elements, not on
  `main`: it lives on. `H.render()` draws the screen again and keeps the scroll place.
- Its style goes in the file of the same name, every rule under a class of its own prefix
  (`lo-`, `la-`, `re-`, `wi-`, `st-`). `core.css` and `core.js` belong to all; `kit.js` shows them.
- **Use the foundation:** `.page`, `.top`, `.glass` (`.cut`, `.soft`, `.pill`), `.quiet`, `.btn`,
  `.btn.go` (one a screen), `.seg`, `.sw`, `.field`, `.code`, `H.emblem`, `H.seat`, `H.name`,
  `H.rating`, `H.form`, `H.move`, `H.delta`, `H.icon`, `H.date`, `H.handover`, `H.dialog`, `H.foot`.
- **Light:** `H.light` points the beams at what the page is about. Text never stands bare where the
  beams cross: aim beside it or put it on glass. Where a crossing helps nothing, give the cold lamp
  its own aim (`cold: { at, dim }`): a page with a picture on the left keeps its text dark that way.
  The light rests when nothing happens; it sinks as the page is scrolled.
- **Glass:** at most a dozen `.glass` surfaces a screen, never one per row. Data lies on `.quiet`.
- Everything played is handed over to the client (`H.handover`). A ranked table that has not
  started shows "Player".
- Every percentage stands beside its number of games. Numbers are `.num`, spaces by `H.num`.

## The review

Online for the user (private): https://claude.ai/artifact/GEAGCNv4CtbhcKNLmEjyyJ. The black strip on top
is the prototype's: screen, a quiet or a busy night, theme (and a version, where a screen has two).

**Checked** (Chromium): every screen in dark and light at 390, 1024 and 1440 px, no script error, nothing
wider than the window; every inner link leads to a page; search, join, create, the queue's seven steps;
contrast of all page text against what lies behind it (the canvas of the hall is not measured).
**Not checked:** Firefox, Safari, a screen reader, a real phone, a real graphics card (the hall with 200
tables is drawn in software here).

**Known weak spots:** the small distance numbers on the dark griffin page (about 3.4:1 without their
outline); the 28 days of `#stats` are the plainest part; one replay, one post and one creature are
written out, the others say so.

**The operator's numbers** (WEB-Q3): the tier bands and the starting rating are read from `data.js`
(`bands`, `start`), nowhere else. Checked with other ones (bands 1400, 1600, 1800, a start of 1500): the
masts, the tiers' page, the charts, the queue and the texts follow. The sample hall starts at 1200; one
of its 22 ranked players stands in Platinum, nine in Bronze.

**Invented here, to be decided before they are built:** the queue's rating window (±100, 50 more every
10 s, at most ±350); what happens after a declined or missed match; a rank from ±150 on.
