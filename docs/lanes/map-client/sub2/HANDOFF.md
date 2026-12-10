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
  buildings): **T5 done** (its entry in `QUEUE-ARCHIVE.md`). **T6** written in full 2026-12-09
  at its start and cut by the user by window (the queue: T6a the town-only windows and the
  description boxes, the Grail's building's added; T6b the Thieves' Guild; T6c the town events'
  boxes; T6d M6's merged dialogs, the market's, the Tavern's, the Shipyard's and the University's
  notices kept until M6 merges them). **T6a** taken whole for one session, stopped at the seam
  after T6a2: **T6a1 done** (design §7.37: the Blacksmith's and the Transformer's dialogs, the
  description OK boxes read), **T6a2 done** (design §7.38: ten town sequences recorded). **T6a3
  done** (taken whole by the user; design §7.39: `town::smith`, `town::transformer`, the left
  click's boxes, the screen's `sequence::services`; the ten sequences exact). **Next: T6a4** (in
  play: both windows' facts through the session, `BuyWarMachine`, `Transform` with the holding area
  mapped onto it, the creature type's dialog over the Transformer; `town-frames --engine` for the
  Transformer's end; ask an MCL-Q where the holding area cannot be the original's).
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
- **Open pull requests:** T6a3's **#1602** (`map-client/e24-m7-t6a3`, label `cross-lane`); watch it
  until it merges. #1595 (T6a1,
  T6a2) merged.
- **The hall's sequences** (since T4c2): `town-frames hall-<id>` asks the engine for the hall's
  facts and the build (the runbook's "The town screen's sequences"); seconds each, no Wine.
- **The town-only windows' sequences** (since T6a2): `town-frames --only <id>` of `smith-*`,
  `transformer*` and `describe-*` (about two minutes each under Wine); ours since T6a3 by
  `drawn_town_sequences` (seconds each, no Wine).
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

- **2026-12-10, M7 T6a3** (offered cut at the Blacksmith with the boxes against the Transformer;
  the user took it whole). #1595 found merged; the originals staged from the user's machine at the
  start (it went offline as announced); the ten sequences recorded again locally for their pixels;
  the VM restarted twice (nothing lost). Drew the left click's boxes, the Blacksmith's dialog and
  the Skeleton Transformer's over the town screen (design §7.39), the replay's host answering them
  from the engine; all ten exact, the other 50 town sequences the same. Tests (the new modules at
  100 %), the thirteen town games, `check.sh`, the scoped verify; JKTEXT listed in the client
  lane's catalogue test (`cross-lane`, the user's consent; its inbox told); PR #1602 opened,
  `master` merged in after #1598, #1599 and #1601.

- **2026-12-09 (late), M7 T6a1 and T6a2** (T6 written in full and cut by the user by window; T6a
  taken whole for one session, stop at a seam if it grows; the Grail's building added to T6a; M6's
  four dialogs left as notices). #1589 (T5d2) found merged; the originals staged from the user's
  machine at the start (it went offline mid-session as announced). Read the Blacksmith's and the
  Transformer's dialogs and the description OK boxes (design §7.37; VCMI compared); set up the
  capture harness (the VM restarted once before it), added the kinds `smith` and `transformer`,
  six situations and ten sequences, each recorded twice (design §7.38). Stopped at the seam after
  T6a2: T6a3 (drawing) and T6a4 (play) are each a session. Docs and harness only; PR #1595 opened.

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
