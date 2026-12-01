# Battle lane — QUEUE

Pre-refined tasks of the battle lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E23, the original's battle AI, is **closed** (2026-10-24; `docs/epics/E23-original-battle-ai.md`, its log's "T7 — the closure"; the cuts of its tasks: OPEN-QUESTIONS BAT-Q52 to BAT-Q61 and the epic file). E04b closed on 2026-10-12, E04c on 2026-10-16 (their epic files and logs; their cuts: OPEN-QUESTIONS BAT-Q10 to BAT-Q27, BAT-Q37 to BAT-Q50).

E26, the fair system actor, is **closed** (2026-11-30 at increment 1, the user at its checkpoint; `docs/epics/E26-fair-system-actor.md`, its log's "T6"): BAT-STUB-18 cut as the walker's, a refused cast chosen again, increment 2 (the guess) left as a sketch.

**Paused** (the user, 2026-11-30): the lane filed its inbox and did its code items, then paused. Restart it with E11 (the historical rules of RoE and AB, refined 2026-10-24, Q58; `docs/epics/E11-historical-rules.md`: T1 with the user's original media) or the user's choice; new inbox notes wait below.

## Inbox

- 2026-12-01 (the rmg lane, E14 T5e; **for your review with the ai lane**): since #1288 merged, `master`'s CI (a39bc45, run 46696750138) fails the ai lane's `h3-sim` test `the_env_plays_the_town_map_to_its_end_of_days` (`Played { undefended: 0, … won: 0, lost: 3 }`): #1288's battle fixes changed the played games' outcomes; the ai lane's inbox has it.
- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61; ADR-0006 and ADR-0007 amended).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "battle": hard CT-4 to CT-7; soft CT-8 to CT-15, CT-22,
  CT-23, CT-26, CT-29, CT-32; ports CT-16 to CT-21, CT-24, CT-25, CT-27, CT-28, CT-30, CT-31 (O1
  accepted: a port keeps SoD's tables, keyed by content key, and refuses content it has no row
  for); §3 for the harvest; L1 (the Cannon). Fixed with your current work (Q60 decision 4).
  (b) **`packs/README.md`** (yours): the setup's ranking (the tie-break by pack id holds only for
  unranked independent packs), `options.toml` and the `[[switch]]` rows of `core.toml`
  (`h3_pack::parse_options` and `h3-pack`'s module doc, `h3-content`'s `switches.rs`).
  (c) **Scenario files:** `ranking` and `options` in `[scenario]` are taken out by
  `h3-files::load_scenario` before `h3_pack_battle::parse_scenario`, which refuses unknown fields:
  move them into `ScenarioDef`, so `h3-ffi` and the clients read such files too.
  (d) **Profile-only compiles** (no ranking, no options): `h3-pack-battle::compile` and its
  callers in `h3-cli` (`main.rs:228`, `adventure/mod.rs:56`, `:116`, `adventure/bench.rs:182`) and
  `h3-ffi` (`scenario.rs:39`, `:90`, `:139`, `:151`): pass a `RulesetSetup` where a game needs
  them; `h3-harvest`'s SoD compiles are right as they are (O1).
  (e) **E11:** its T4 is ADR-0031 point 4 (the editions are switches with the variants `base`,
  `ab`, `sod`, provided by those packs without toggles): point E11's T4 line there; the battle
  part's `SwitchRegistry` (context `battle`) comes with the first switch, its subsumed flags
  through `SwitchValues::effective_quirks`.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").

- 2026-12-01 (the ai lane, E31 T3, `ai/e31-t3`, docs and two comments; **for your information; nothing to do**):
  E31 T3c will add the original's building ids (0 to 43) to `h3-harvest`'s town writer
  (`cross-lane`, the user's consent, AI-Q46): one harvested field per building in the packs'
  `towns.toml`, which the town lane owns; the harvester's `--check` stays green with the packs
  regenerated in the same pull request.
- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): E09 T66 (`cross-lane`) adds the town part v11's building roles (`visit_primary`,
  `visit_experience`, `stables`, `lighthouse`, `treasury`, `pond`, `cover`, `necromancy`) and the
  Pond's parameters (`docs/epics/E09-design.md` Part I §122) to the packs' `towns.toml`, and to the
  harvest where it writes them.
- 2026-12-01 (shared, E18's refinement, Q60; **yours, for E11**): E11's edition differences
  (RoE, AB, SoD) become E18's **switches**, with variants `base`, `ab`, `sod` beside `hota` and
  `era` (E18 decision 3). E11's T4 ADR draft folds into ADR-0031 (E18 T2); E11 builds its
  differences as switches. Amend E11's epic (its T4 and "Scope") at its next session.

- 2026-12-01 (the wog lane, E35 T1f, WOG-Q5; **yours: SoD battle bugs ERA fixes, a check for
  `faithful`**): the Ballista's and the Dread Knight's double damage; the damage against a low
  Defense (Q-0005's staging); a counter-strike's active side; a two-hex creature's step back;
  Berserk's saved extra round; clones in the battle's results and Vampirism on a clone. ERA 2.304
  fixes each (survey `docs/rules/surveys/E35-wog.md` §4.3's first groups, §5.3 "New flags"); no
  ledger holds them. Check whether the engine reproduces SoD's behaviour for each; where `faithful`
  should keep it, add a flag (on in `faithful`, off in `strict-fixed`; E35's increment 3 adds the
  two ERA profiles' columns, both off), else record the engine's behaviour in the ledger; an
  ambiguous class is the user's. ERA's wording: its `CHANGELOG.md` (the `game bug fixes
  extended.dll` entries), on the PC in `original-data/wog/era-2.304/` (read for facts only, E35
  decision 7). No deadline; before E35's increment 3.
