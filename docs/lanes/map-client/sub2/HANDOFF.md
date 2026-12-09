# Map client sub-lane 2 (`map-client-sub2`, E24 M7) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m7-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M7** (the town screen: the epic's M7 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the full town; the static facts from the engine's ruleset;
  faithful first). **T1 to T4 done** (the epic's M7 task list and the log `E24-log-m7.md` hold
  each part; design §7.1 to §7.30): the code readings and recordings (28 stills, 18 sequences,
  the hall's 31 stills and eight sequences, all exact), the screen in play (the list, the map and
  a hero's entry, the bars' and heroes' moves, the hall and its builds), the map told at every
  close (the heroes, since T4d2 a build's town picture, the list's portraits and the resource
  bar), since T4d2 an ally's town at its visit (outside the list, the bars' owner tests, the hall
  greyed: MCL-Q306; the visitor's gift into its garrison: MCL-Q307 `cross-lane`). **T5** (the
  fort's window and the Mage Guild) written in full 2026-12-08 at its start (T5a the code read,
  T5b recorded, T5c drawn, T5d in play; the queue): **T5a done** (taken whole by the user; design
  §7.31: the fort's window, its rows, clock, hover and presses, the dwellings' hire, the guild's
  window and its boxes, the book's offer; VCMI compared). **T5b done** (taken whole by the user;
  design §7.32: `h3map.py fort` and `guild`, 25 and 18 stills, twelve sequences, each twice; the
  reading settled throughout, the fort's right press opening the hire among it). **T5c** cut by
  the user at its start: **T5c1 done** (the stills; design §7.33: `town::fort`, `town::guild`,
  `h3-map-view fort` and `guild`, 41 of 43 exact). **T5c2 done** (taken whole by the user; design
  §7.34: the twelve sequences and the book's two stills exact; `town::sequence`'s windows, the
  hire hosted in the replay, the fort's `generator`). **T5d** cut by the user at its start:
  **T5d1 done** (design §7.35: both windows in play from the view, the book bought through
  `BuySpellBook`, the question's buttons). **T5d2 done** (taken whole by the user; design §7.36:
  every hire of the town screen through M6's recruit dialog, split from its session as
  `recruit_play::Recruit`, MCL-Q308's close in play too; `MCL-STUB-7` narrowed to T6's
  buildings): **T5 done** (its entry in `QUEUE-ARCHIVE.md`). **Next: T6** (the town-only windows,
  the Thieves' Guild, the town events' boxes, M6's dialogs hosted; the queue's outline), written in
  full and cut with the user at its start.
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub1` (M6,
  refined at its T0: the army's parts and the recruit dialog first). The dialogs the town screen
  shares with M6's windows are M6's (confirmed at both T0s): the town's own parts first, M6's
  hosted once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q309**, **MCL-STUB-204**
  (MCL-Q305 answered at T4d1, MCL-Q306 and -Q307 at T4d2; protocol **v122** since T4d1; open:
  MCL-Q308, the engine keeps a town's hire open after a purchase, built (a) the client's close in
  the replay and in play)
  (open: MCL-STUB-201, a visit's level-ups not over the town screen; -202, the creature dialog's
  upgrade over it; -203 lifted by T3b2b).
  Done tasks in full: `docs/epics/E24-log-m7.md`; the design: `E24-design-m7.md` (§7).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T5d2's **#1589** (`map-client/e24-m7-t5d2`); watch it until it merges.
  T5d1's #1583 merged.
- **The hall's sequences** (since T4c2): `town-frames hall-<id>` asks the engine for the hall's
  facts and the build (the runbook's "The town screen's sequences"); seconds each, no Wine.
- **The hall in play** (since T4d1): `map/games/town-build.window.txt` on `castle-hall`'s map
  (`h3play.py run`, the release build; the runbook's "A game by hand in play"), about a minute;
  since T4d2 `town-fort.window.txt` (the same map) and `town-ally.window.txt` (`ally-play`); since
  T5d1 `town-windows.window.txt` (`castle-mixed`) and `town-book.window.txt` (`castle-book`); since
  T5d2 the hires': `town-hire` and `town-fort-hire` (`castle-mixed`), `town-horde`
  (`castle-horde`), `town-portal` (`dungeon-portal`); `h3play.py`'s `rclick` for the right button.
- **The fort's and the guild's stills** (since T5b): `h3map.py fort` and `guild` (the runbook's
  "The fort's and the guild's stills"; about 30 s a still under Wine, the 43 about 25 minutes),
  `seed = 1` for every guild still (its spells the start's draw); their sequences in
  `town-frames` with `seed`, `drawn = false` until T5c2. Ours since T5c1: `h3-map-view fort` and
  `guild kept/<fort|guild>-<id>.toml` (the release build), `drawn --only fort-<id>`, seconds a
  still, no Wine; ours' digests in `town/kept/drawn.txt`. Since T5c2 their sequences are drawn
  (`drawn = false` none), the book's stills by the town sequence of their situation; a fort
  sequence's `generator` the original's state found from its draws (the runbook).
- **The hall's stills** (since T4c1): `h3-map-view hall kept/hall-<id>.toml` (the debug build
  with `--install`, the release one by `drawn`), `h3map.py drawn --only hall-<id>`; ours'
  digests in `town/kept/drawn.txt` as `hall-<id>`. Seconds a still, no Wine.
- **The harness:** play's town games (`map/games/town-*.window.txt`, `h3play.py run` with a
  situation's map; since T3b2b `town-heroes` on `castle-pair`): the release build, `xdotool` and
  `x11-utils`, no Wine. `h3map.py town` records the town screen's stills (the runbook's "The town
  screen's stills"; about 25 s a still under Wine here), `h3map.py town-frames` its sequences
  ("The town screen's sequences"; about 125 ms a millisecond, the ten about 50 minutes a round:
  one `--only` per run from a loop). Needs `clients/capture/setup.sh`, `cargo build --release -p
  h3-map-client` and a ballast for the game's disk check (the lane's TRAPS). Ours: `h3-map-view
  town-frames <id>` and `h3map.py drawn` (since T2c1; `drawn_town_sequences` alone from Python
  for the town's sequences without the map's sets); play's facts against them: `town-frames <id>
  --engine`, `h3map.played_town_sequences` (since T3a2; seconds, no Wine).
- **Original data:** staged in the session's sandbox at T0 (the LODs, executables, sounds,
  videos, maps, the MP3s); a new sandbox stages them again (`docs/08-work-process.md`, "Cloud
  sandbox").

## Recent sessions

- **2026-12-09 (night), M7 T5d2** (offered whole or cut at the town screen's hires against the
  fort's; the user took it whole). #1583 (T5d1) found merged; the originals staged from the user's
  machine at the start; the VM restarted during the setup (CI's fingerprint on the base stands).
  Split M6's recruit dialog from its session (`recruit_play::Recruit`, the map's `Hosted` around
  it), hosted it over the town screen and the fort (`Recruit` through the session, the shared
  deadline, MCL-Q308's close, the facts after a purchase), the right button over the fort and the
  guild, `h3play.py rclick`. Played the four hire games exact, `town-windows` without its notices
  and the earlier town games. Judgement Day's pinned hash moved on `master` by E12 T14a (local
  only: CI skips it): pinned again, as the lane's M8 T4c did (the merge took `master`'s).
  `check.sh`, the scoped verify; PR #1589 opened, `master` merged again after E31 T5g, M8 T4c
  and E12 T14b.

- **2026-12-09 (evening), M7 T5d1** (T5d offered whole or cut; the user cut it at the windows
  against the hires). #1577 (T5c2) found merged; the originals staged from the user's machine at
  the start; the VM restarted during the setup's baseline (CI's green Clients run on the base
  stands). Built the windows' facts from the view (`played::fort`, `guild`, `book_offer`;
  `fort::view_rows` shared with the stills), their hosting in play's town screen, `BuySpellBook`
  through the session, the question's buttons; a hire's click keeps its notice. Played
  `town-windows` and `town-book` exact, the seven earlier town games too. Unit tests, `check.sh`,
  the scoped verify; PR #1583 opened.

- **2026-12-09 (afternoon), M7 T5c2** (offered cut at the hire against the guild, or in three; the
  user took it whole). #1571 (T5c1) found merged; the originals staged from the user's machine at
  the start; the capture harness set up here to see the original's frames (four recordings, each
  `ok`, and the book still). Built the windows over the town screen in `town::sequence`, the hire
  hosted in the replay, `town_frames::book_still`; searched the fort's generator state (203 for
  `castle-mixed`); the twelve sequences and the two book stills exact, ours' digests recorded;
  MCL-Q308 asked. Unit tests, `check.sh`, the scoped verify; PR #1577 opened.
