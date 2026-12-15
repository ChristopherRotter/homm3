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
  faithful first). **T1 to T7 done** (T6 cut by the user by window: T6a the town-only windows,
  T6b the Thieves' Guild, T6c the town events' boxes, T6d M6's dialogs over the town screen) and
  the inbox's **E09 T90 read-in** (§7.56). **T7** (a whole hot-seat game, cut by the user at its
  start 2026-12-15) **done** 2026-12-15: T7a headless (§7.57: `game-play`, `town-game.txt`),
  T7b by hand (§7.58: `town-game.window.txt`), T7c the build's visit (T7c1 recorded and drawn,
  §7.59; T7c2 and T7c3 together, §7.60: play's host gives it, `MCL-STUB-205` lifted, the play
  game `town-build-visit`, the town game to **day 9**, final hash 0x706739a290168ae9, pinned by
  `script::tests::the_town_game_plays_to_day_9…`). **Next: T8** (M7's closure: the reviewers,
  the review list, the kit `m7a`, a hand test) and **T6e** (M6's market, Tavern, Shipyard and
  University over the town screen once M6's T6 merges them; the user's call at T8's start
  whether before or after it), each written in full and cut with the user at its start. Each
  done task: `docs/epics/E24-log-m7.md`; the design: `E24-design-m7.md` (§7).
- **Beside it:** the lane (M8) and `map-client-sub1` (M6). The dialogs both screens show are
  M6's (both T0s): hosted here once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q313**, **MCL-STUB-206**;
  protocol **v142** (E12 T28b's `DaySpells`; the town screen's query and `Switch` since v139).
  Open: MCL-Q310 (the tactic line; the town lane's, its inbox told; (a) built at T6b3).
  MCL-Q309 answered (b) and built by the town lane at E09 T92b; MCL-STUB-205 lifted at T7c2.
  MCL-Q300, -Q303, -Q304, -Q308 answered at the T90 read-in.
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** the inbox's E09 T92d read-in (`TWN-STUB-23`), #1707
  (`map-client/e24-m7-twn-stub-23`, not cross-lane); watch it until it merges, then correct this
  line. T7c2 and T7c3's #1706 merged.
- **M6's dialogs' sequences** (since T6d2): `town-frames --only <id>` of `hero-screen`,
  `hero-right`, `castle-upgrade` (about four minutes each under Wine), `dungeon-levels` (two) and
  since T6d3 `castle-morale` (MCL-Q312's); all five in `drawn` since T6d3 (the replay takes the
  kept armies, experience and level-up offers into its engine game: `town_frames/heroes.rs`,
  `levels.rs`, §7.52, §7.53).
- **The town events' sequences** (since T6c2): `h3map.py frames --only <id> --no-check` of
  `seat-town-event`, `-many`, `-start` and `turn-town-visit` (about eight minutes each under Wine,
  `turn-town-visit` three; nothing compiling beside: the TRAPS), then `frames --reuse --only <id>`
  after each change of the viewer (seconds); all four in `drawn` since T6c3b.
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
  `town-transformer` (`necropolis-transformer`); `h3play.py`'s `rclick` for the right button; since
  T6b4 `town-thieves` (`den-four`: the Den's window), `rdown` and `rup` to hold the right button;
  since T6c4 `town-events` (`castle-events`, `h3play.py run --humans 0`: a single game) and
  `town-events-seat` (the same map, a hot seat): the turn start's boxes; since T6d4 `town-dialogs`
  (`castle-upgrade`: the bars' dialogs) and `town-levels` (`levels-play`, a play situation: an
  entry's and an opening's level-ups); since T7c2 `town-build-visit` (`build-visit-play`: a
  build's visit, both heroes' boxes and level-ups); `town-game` (`game-play`, to day 9 since
  T7c3, about 25 minutes).
- **The Thieves' Guild's stills** (since T6b2): `h3map.py thieves [--only <id>]`
  (`map/town/thieves.toml`, about 20 s a still under Wine; the Den's and the Tavern's ways in);
  ours since T6b3: `h3-map-view thieves kept/thieves-<id>.toml`, `drawn --only thieves-<id>`
  (seconds a still, no Wine).
- **The fort's and the guild's stills** (since T5b): `h3map.py fort` and `guild` (the runbook's
  "The fort's and the guild's stills"; about 30 s a still under Wine), `seed = 1` for every guild
  still; ours: `h3-map-view fort` and `guild kept/<fort|guild>-<id>.toml`, `drawn --only
  fort-<id>`, seconds a still; a fort sequence's `generator` the original's state (the runbook).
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

- **2026-12-16 (night), M7 T8, in progress** (the user: T8 kept whole, sub-agents used
  efficiently; T6e after T8, M7 open until it; `TWN-STUB-23` beside it, #1707). The originals
  staged from the user's machine at the start; the baseline's light gates passed (CI green on
  `master` 0692fda). Reviewers one at a time on a read-only worktree (`/home/claude/wt-review`),
  their findings in `/home/claude/review-m7/R<n>.md` (to go onto the review branch
  `map-client/e24-m7-t8-review`); then fixers on `map-client/e24-m7-t8`; then the gates, the kit
  `m7a`, the review list for the user.

- **2026-12-15 (night), M7 T7c2 and T7c3** (offered cut in two; kept together by the user, the
  town game's line as Red's day 9, the user's pick; the originals staged at the start). #1699
  found merged; the VM restarted during the baseline (CI green on `master` f138751 stood for it).
  By the session: `Hosted::build` gives the build's visit from the events, `MCL-STUB-205`
  lifted; the test, the play game `town-build-visit`; the town game's day 9 (Red's day-3 event's
  wood 5 to 15, the session's call), re-pinned, its window file run again byte for byte; three
  play games again exact; the gates (the log's "M7 T7c2 and T7c3"). Slip: `git log`/`status`
  ran in the user's repo folder **again** (no new lock).

- **2026-12-15 (evening), M7 T7c1** (the build's visit, `MCL-STUB-205`, cut by the user at its
  start: T7c1 now; T7c2 play's host and T7c3 the town game's line later, together; the
  originals staged from the user's machine at the start). #1694 found merged; the VM restarted
  during the setup (CI green on `master` f33eb08 stood for the baseline). One worker: both
  builds recorded twice under Wine (the boxes at Build over the show's first draw, the garrison
  hero's first, each Academy box's level-up after it; the dissolve from the last close; no hover
  at the show's end after a visit), `Screen::build_visit`, the replay's `build_visit` and kept
  bars; check.sh whole, 67 drawn town sequences exact. Slip at the start: `git log`/`status`/
  `branch` ran in the user's repo folder **again** (no new lock).

- **2026-12-15 (late afternoon to evening), M7 T7a and T7b** (T7 cut at its start by the user
  as M5's T7, the four recommendations taken; T7b kept whole; the originals staged from the
  user's machine at the start; the baseline `check.sh` green; the VM restarted once between).
  T7a by the session: `game-play.toml`, `town-game.txt` written by trial against the engine's
  refusals, the test with each seat's view the engine's after every line; #1688 merged. T7b by one worker: `town-game.window.txt` (721 lines), no script line re-made,
  replay and records byte for byte; the worker's hover finding fixed and tested by the session.
  `git status`/`log` ran in the user's repo folder at the start (checked later: no new lock).
