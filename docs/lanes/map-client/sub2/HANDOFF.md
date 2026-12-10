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
  faithful first). **T1 to T5 done** (the epic's M7 task list and the log `E24-log-m7.md` hold
  each part; design §7.1 to §7.36): the code readings and recordings, the screen in play (the
  list, the map, a hero's entry, the bars' and heroes' moves, the hall and its builds, an ally's
  town at its visit: MCL-Q306, -Q307), the fort's window and the Mage Guild (the book bought), every
  hire through M6's recruit dialog (MCL-Q308's close). **T6** written in full 2026-12-09 at its
  start and cut by the user by window (the queue: T6a the town-only windows and the description
  boxes, the Grail's building's added; T6b the Thieves' Guild; T6c the town events' boxes; T6d
  M6's merged dialogs, the market's, the Tavern's, the Shipyard's and the University's notices
  kept until M6 merges them). **T6a done**: T6a1 read (design §7.37), T6a2 recorded (§7.38), T6a3
  drawn (§7.39), **T6a4 in play** (taken whole by the user; §7.40: the Blacksmith's facts from the
  view, `BuyWarMachine`; the Transformer's holding area as the engine's `Transform`, army moves and
  splits at its Cancel, `Transformer::work`; `MCL-STUB-7` narrowed). **T6b** (the Thieves' Guild)
  written in full 2026-12-10 (the queue: T6b1 read, T6b2 recorded, T6b3 drawn, T6b4 in play; T6b1
  and T6b2 taken for one session): **T6b1 done** (design §7.41: the window's items, the flags'
  places and order, the hover, the right presses, the Den's visit; MCL-Q309, -Q310), **T6b2 done**
  (§7.42: `h3map.py thieves`, eleven stills from the Den and the Tavern). **Next: T6b3** (drawn),
  then T6b4 (in play), each cut with the user at its start.
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub1` (M6,
  refined at its T0: the army's parts and the recruit dialog first). The dialogs the town screen
  shares with M6's windows are M6's (confirmed at both T0s): the town's own parts first, M6's
  hosted once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q311**, **MCL-STUB-204**;
  protocol **v122** since T4d1. Open: MCL-Q308 (decided (b) by the town lane, built at E09 T87;
  meanwhile the client's close), MCL-Q309 (the guild's best hero by its type), MCL-Q310 (the
  tactic line; both the town lane's, its inbox told), MCL-STUB-201 (a visit's level-ups not over the town
  screen), -202 (the creature dialog's upgrade over it).
  Done tasks in full: `docs/epics/E24-log-m7.md`; the design: `E24-design-m7.md` (§7).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T6b1 and T6b2's **#1613** (`map-client/e24-m7-t6b`, the map client's
  docs and the harness, not cross-lane); watch it until it merges. T6a4's #1606 merged.
- **The hall's sequences** (since T4c2): `town-frames hall-<id>` asks the engine for the hall's
  facts and the build (the runbook's "The town screen's sequences"); seconds each, no Wine.
- **The town-only windows' sequences** (since T6a2): `town-frames --only <id>` of `smith-*`,
  `transformer*` and `describe-*` (about two minutes each under Wine); ours since T6a3 by
  `drawn_town_sequences` (seconds each, no Wine); the Transformer's with play's facts since T6a4
  (`played_town_sequences`; the Blacksmith's visitor's random army is no engine's).
- **The hall in play** (since T4d1): `map/games/town-build.window.txt` on `castle-hall`'s map
  (`h3play.py run`, the release build; the runbook's "A game by hand in play"), about a minute;
  since T4d2 `town-fort.window.txt` (the same map) and `town-ally.window.txt` (`ally-play`); since
  T5d1 `town-windows.window.txt` (`castle-mixed`) and `town-book.window.txt` (`castle-book`); since
  T5d2 the hires': `town-hire` and `town-fort-hire` (`castle-mixed`), `town-horde`
  (`castle-horde`), `town-portal` (`dungeon-portal`); since T6a4 `town-smith` (`castle-smith`) and
  `town-transformer` (`necropolis-transformer`); `h3play.py`'s `rclick` for the right button.
- **The Thieves' Guild's stills** (since T6b2): `h3map.py thieves [--only <id>]`
  (`map/town/thieves.toml`, about 20 s a still under Wine; the Den's and the Tavern's ways in).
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

- **2026-12-10, M7 T6b1 and T6b2** (T6b written in full, offered cut T6b1 + T6b2 and taken; the
  originals staged from the user's machine at the start, it went offline as announced; the VM
  restarted during the setup's baseline, CI's green Clients run on `master` stands). **T6b1 done**
  (design §7.41, MCL-Q309, -Q310, the town lane's inbox told). **T6b2 done** (§7.42: the window's
  states as stills, `h3map.py thieves`, eleven recorded twice; the resource bar found; a seeded new
  game draws differently one run in ten, a TRAPS line). The scoped verify; PR #1613.

- **2026-12-10, M7 T6a4** (offered cut at the Blacksmith against the Transformer; the user took
  it whole). #1602 found merged; the originals staged from the user's machine at the start (it
  went offline as announced); the VM restarted during the setup's baseline (CI's green Clients run
  on the base stands). Hosted the Blacksmith (its facts from the view, `BuyWarMachine`, the bar at
  the purchase's box's close) and the Transformer (its work at Cancel as the engine's commands:
  each given slot transformed in place, then the stacks gathered and placed, a split for one
  creature's two stacks); no question needed. `town-frames --engine` of the Transformer's three
  sequences exact; the two new play games and the thirteen earlier ones read back exact;
  `check.sh`, the scoped verify; PR #1606 opened.

- **2026-12-10, M7 T6a3** (offered cut at the Blacksmith with the boxes against the Transformer;
  the user took it whole). #1595 found merged; the originals staged from the user's machine at the
  start (it went offline as announced); the ten sequences recorded again locally for their pixels;
  the VM restarted twice (nothing lost). Drew the left click's boxes, the Blacksmith's dialog and
  the Skeleton Transformer's over the town screen (design §7.39), the replay's host answering them
  from the engine; all ten exact, the other 50 town sequences the same. Tests (the new modules at
  100 %), the thirteen town games, `check.sh`, the scoped verify; JKTEXT listed in the client
  lane's catalogue test (`cross-lane`, the user's consent; its inbox told); PR #1602 opened,
  `master` merged in after #1598, #1599 and #1601.
