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
  faithful first). **T1 to T5 done**. **T6** cut by the user by window (`QUEUE.md`): **T6a** (the
  town-only windows), **T6b** (the Thieves' Guild) and **T6c** (the town events' boxes: read,
  recorded, drawn, and since T6c4 in play, §7.49) **done**. **T6d** (M6's dialogs over the town
  screen) cut by the user by phase: **T6d1** read (§7.50), **T6d2** recorded (§7.51) and **T6d3**
  drawn (§7.52, §7.53: the four sequences and `castle-morale` exact) **done**; **next: T6d4** in
  play (the queue's entry, with what T6d3 left for it), then T7, T8; the inbox's E09 T90 read-in (the town screen's v139 facts and `TownCommand::Switch`,
  lifting `stub: MCL-Q303`) is a small job beside them. Each done task: `docs/epics/E24-log-m7.md`;
  the design: `E24-design-m7.md` (§7).
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub1` (M6,
  refined at its T0: the army's parts and the recruit dialog first). The dialogs the town screen
  shares with M6's windows are M6's (confirmed at both T0s): the town's own parts first, M6's
  hosted once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q313**, **MCL-STUB-205**;
  protocol **v122** since T4d1. Open: MCL-Q308 (built at E09 T87: the inbox's entry, the client's
  close to drop; a small job for a session's spare time), MCL-Q309 (the guild's best hero by its
  type), MCL-Q310 (the tactic line; both the town lane's, its inbox told; (a) built at T6b3),
  MCL-STUB-201 (a visit's level-ups not over the town screen in play), -202 (the creature
  dialog's Upgrade in play: the replay offers it since T6d3, play passes no treasury).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T6d3's (`map-client/e24-m7-t6d3`: the map client, its view, the
  harness's data; not cross-lane); watch it until it merges. T6d1 and T6d2's #1664 merged.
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
  `town-events-seat` (the same map, a hot seat): the turn start's boxes.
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

- **2026-12-14/15, M7 T6d3** (offered cut in three, the hero screen and the right presses /
  the Upgrade / the level-ups; taken whole by the user; the originals staged from the user's
  machine at the start; a sandbox of two cores; two server stops, the second worker resumed from
  its transcript; the disk filled by `clients/target` and the ballast). #1664 found merged. Built
  by two worker agents: part A (§7.52) the hero screen from a portrait and the bars' right presses
  (quick view, the held creature dialog with the town), the replay's engine game given the kept
  armies and experience; part B (§7.53) the Upgrade's offer (the engine's `town_upgrades` and
  `upgrade_price`), its question and Yes, the visit's level-ups from the recording's offers.
  MCL-Q312 (the user: record it now): `castle-morale` recorded, the Brotherhood supersedes the
  Tavern (the engine's). `master` merged in twice. Tests, check.sh (coverage 0 missed), `drawn`
  (65 town sequences exact), the scoped verify; the PR.

- **2026-12-14 (evening), M7 T6d1 and T6d2** (T6d cut by the user by phase as T6b and T6c, T6d1 and T6d2
  taken for one session; the originals staged from the user's machine at the start; the VM
  restarted once, the setup's baseline lost). #1658 found merged. Read (§7.50: the hero screen's
  close without a redraw, the right presses on the bars, the Upgrade's question, the Academy's
  level-ups; one map site), recorded (§7.51: `castle-upgrade`, `dungeon-levels`; four sequences
  twice, the same timelines; the harness's `hero_over_items`). Docs, the harness and its data;
  the PR.

- **2026-12-14, M7 T6c4** (cut by the agent by game, T6c4a a single game's start / T6c4b a hot
  seat's cover; taken whole by the user, who agreed it lifts the lane's `MCL-STUB-8`; the
  originals staged from the user's machine at the start). #1646 found merged. The boxes read from
  the record's events (`town::fired`, `Played::fired`), laid out as a recording's
  (`town::events::of_fired`, `Painter::played_starts`), over a hot seat's cover too; the first
  day not told (MCL-Q311 (a): the server's and town lane's inboxes; `MCL-STUB-8` narrowed).
  `h3play.py run --humans`; `castle-events` and two play games exact; `judgement-day.window.txt`
  closes the timed events' boxes (Blue's day 1, day 8's); `Loop::ai_end` opens them after a
  computer's turn in sight too. Tests, check.sh (coverage 100 %), `drawn` (0 not the same), the
  scoped verify; `master` merged in twice; #1658.
