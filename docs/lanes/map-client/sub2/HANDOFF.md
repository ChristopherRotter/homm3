# Map client sub-lane 2 (`map-client-sub2`, E24 M7) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m7-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M7** (the town screen: the epic's M7 section): **every task is done**, T9 (the review list's
  known differences made the original's, the user, 2026-12-22) but for its item 13; each in
  `docs/epics/E24-log-m7.md`, the design `E24-design-m7.md` §7 (T9: §7.89 to §7.102). **Next: the
  user's hand test of the kit `m7c`** (built before T9, at 497665a96) and its fixes; item 13 (a
  computer's style in the Thieves' Guild) once E31's #1809 merged; the split dialog's typed digits;
  then M7's closure (`QUEUE.md`). No building's window of the town screen is a notice any more.
- **Sounds** (the user, 2026-12-16): every client task names its sounds and sets its rows in
  `docs/exe/sounds.toml` (`docs/08-work-process.md`, "Sounds"); the town's rows are this
  sub-lane's (`owner = "map-client-sub2 (E24 M7)"`).
- **Beside it:** the lane (M8) and `map-client-sub1` (M6), whose shared dialogs are hosted here.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q336**, **MCL-STUB-222**
  (numbers skipped below them stay unused). Protocol **v162** (TWN-VEW-009); M6's #1808 and E31's
  #1809 say v162 too: whoever merges later takes the next number.
- **Open questions**, each built as recommended meanwhile but Q301 and Q331: MCL-Q301 (the Mana
  Vortex's first second with the fifth guild: the original's slip drawn, the start at 10 recommended),
  Q330 (an ally's garrison hero's screen at a visit changes nothing), Q331 (its Quest Log: nothing
  built), Q334 (a new game without a hero: the
  player's own first town), Q335 (the Upgrade's price on another's turn: the viewer's treasury).
- **Open stubs:** `MCL-STUB-212` (a sent hero's old arrows left on the map), `-216` (a town taken later
  last in the list: the town lane asked), `-219` (an ally's hero's boxes at a town event's build),
  `-220` (Q331), `-221` (Q330).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T9's, this branch's (`map-client/e24-m7-t9`, `cross-lane`: town, server), and
  **#1807** (shared: `docs/06-security.md`'s lines for an ally's hero): watch both until they merge.
- **T9's sequences** (all in `drawn`): `hold-list`, `-hall`, `-split`, `-smith`, `-transformer`,
  `-fort` (a held button on, off, on); `build-keys`, `transformer-right`, `rampart-luck`,
  `list-arrow-switch`, `tavern-hire-visit`; `ally-hero`, `ally-garrison`,
  `ally-book`, `garrison-hero-screen`. Play games: `town-allies`, `town-ally-garrison`
  (`h3play.py run --humans 0,1`, `PLAY_LIMIT=600`); `town-university` on `conflux-play`.
- **The town screen's sequences** (the runbook's "The town screen's sequences"): the original's by
  `h3map.py town-frames --only <id>` (two to four minutes each under Wine), ours by
  `drawn_town_sequences` and, with play's facts, `played_town_sequences` (seconds each, no Wine).
  With a wrinkle: `hall-<id>` ask the engine for the hall's facts and the build; `tavern-*` need the
  situation's `tavern = true` and `setup.sh` with `H3_VIDEOS` naming `tavern-videos.vid` (the TRAPS);
  the replay takes the kept armies, experience and level-up offers of `hero-screen`, `hero-right`,
  `castle-upgrade`, `dungeon-levels`, `castle-morale` into its engine game (§7.52, §7.53).
- **The town events' sequences:** `h3map.py frames --only <id> --no-check` of `seat-town-event`,
  `-many`, `-start` and `turn-town-visit` (three to eight minutes each under Wine, nothing compiling
  beside: the TRAPS), then `frames --reuse --only <id>` after each change of the viewer (seconds).
- **Play's town games** (`clients/map/games/town-*.window.txt`, `h3play.py run` on the release build;
  each names its situation at its head; the runbook's "A game by hand in play"): about a minute each,
  the whole `town-game` (`game-play`, to day 9) about 25; `rclick`, `rdown` and `rup` for the right
  button; `town-events` with `--humans 0` (a single game).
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
- **The harness:** a recording needs `clients/capture/setup.sh` and a ballast for the game's disk
  check (the lane's TRAPS), play and ours `cargo build --release -p h3-map-client`, play `xdotool`
  and `x11-utils`. `h3map.py town` records the town screen's stills (the runbook's "The town screen's
  stills"; about 25 s a still), a sequence costs about 125 ms a millisecond: one `--only` a run.
- **Original data:** staged in the session's sandbox at T0 (the LODs, executables, sounds,
  videos, maps, the MP3s); a new sandbox stages them again (`docs/08-work-process.md`, "Cloud
  sandbox").

## Recent sessions

- **2026-12-22 to 23, M7's rest and T9 in parallel** (the user: "in parallel with subagents, Opus 5.6
  everywhere, you only coordinate"; then the audit's known differences built like the original). T6e3,
  T6e4, the leftovers and R6 (four workers, a reviewer, an integrator; #1793), MCL-Q315 (a) (#1797),
  the kit `m7c`. Then T9: four workers in worktrees (the press; an ally's hero, `cross-lane`; the
  comparisons; the volumes), one integrator, this docs branch. Fifteen new recordings, each twice, ours
  exact; the audit's item 9 found half wrong by its first recording (an ally's visitor's portrait
  opens nothing); the presses acting at the release and a switch's dropped input found beside the
  list. Two CPUs: builds in two slots, recordings alone, one play game at a time, by three wrappers
  (the branch `map-client/e24-m7-run-notes`, not for merging: briefs, notes, wrappers). The VM and the
  weekly limit stopped the workers; they resumed from their notes. Gates: the integrator's on the
  merged tree, in T9's pull request.

- **2026-12-21 (night) to 22, M7 T6e2 and `MCL-STUB-208`** on `map-client/e24-m7-t6e2`, taken whole by
  the user: one worker recorded, drew and played the town's Tavern and laid the University out
  read-only on another player's turn; the lead re-ran M6's map Tavern and built MCL-Q313 (c).
