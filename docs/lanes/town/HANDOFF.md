# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 6 closed (T10, T20, T30, T41, T51, T61; `E09-archive.md`,
  design notes Parts A to H). **Increment 7** (the buildings for heroes and the map with the
  town's creature upgrade) refined at T61 (`TWN-Q38`), surveyed at T62, designed at T63 (Part I
  §121 to §140), batch TWN-7 at T64, its drafts applied at T65 (`QuirkFlag(73)`), the town part
  v11 at T66, T67a the visit (TWN-ONC-001, TWN-STB-001), T67b T-29's refusal and fallback
  (`TWN-QUIRK-25`, map import v31) and the Thieves' Guild's tie, **T67c** the view oracles' waiting
  level-ups (decision 260: T68 in three), **T68a** the Treasury (TWN-TRS-001, `TWN-QUIRK-27`),
  **T68b** the Pond (TWN-PND-001, decision 261), **T68c** the Lighthouse (TWN-LHT-001,
  `TWN-QUIRK-24`, decision 262), **T69a** the Lookout's reveal at the build and the Necromancy's
  towns part (TWN-SGT-001, TWN-NEC-001; decisions 264, 265: T69 in two), **T69b** the Cover of
  Darkness (TWN-COV-001, decision 266: whole; protocol v99), **T70** the creature upgrade
  (TWN-UPG-001, `TWN-QUIRK-26`, `TWN-STUB-23`; decision 267: whole; protocol v101, replay format
  v34, encoding v27), **T71a** the census and **T71b** the plans' properties (decision 268: T71 in
  three; no version). **Next T71c** (the hero buildings' map, its replays, the goldens' counts, a
  workload; cut at its start), then T72 (design §138, `QUEUE.md`). In the inbox:
  E18's counts rows (CT-66 to CT-85, with the current work), AI-Q47's faithful quirk, E10's
  sources, MCL-Q67, E14 T1c2's. Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`,
  `-2`, `-16`, `-17`, `-18`, `-23` (a pack's type-6 specialty).
- **Open pull requests:** T71a and T71b's **#1384** (`town/e09-t71ab`, `cross-lane`; `master`
  merged in after #1383, T70's bench follow-up): watch it until it merges.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v11**: T66; the goldens' town hash
  0x6aa94436113460aa), both in `h3-towns`; the adventure lane's (game state hash **v45** since
  T68b, replay format **v34** since T70, map import v32 since E10 T10a1, adventure part v27,
  adventure state hash **v32** since T68c), the env's action encoding (**v27** by T70) and the
  protocol's (**v101** since T70) are bumped `cross-lane`.
  Shared: core ruleset hash v53 (`faithful` 0x4d623c166cba313d since T65), pack format v53, the
  quirk registry's 74 positions (`TWN-QUIRK-24` at 73).
- **Ids** (next): questions `TWN-Q42`; decisions 269; quirks `TWN-QUIRK-28` (`-24` to `-27`
  entered); stubs `TWN-STUB-25` (`-23`, `-24` registered); experiment batch `TWN-8`; disputes `TD-37`; quirk
  candidates `T-34`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but
  TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-04 — T71a, T71b: the census of the buildings for heroes; the plans meet them

Baseline 3ce078d (#1379 merged; the setup's baseline stopped in coverage, CI's run on `master`
for the rest). 63 files staged from the PC at the start; the VM restarted twice, nothing lost.
Decision 268 (T71 in three, T71a and T71b in one pull request). Built: the census
(`built_hero_buildings`, 76 pinned counts; three survey slips corrected), eight hero towns in
`SERVICE_TOWNS` and the cover test `the_plans_use_the_hero_buildings`; two oracle gaps of T67a's
visit closed (`accepted_builds`, `check_town_open`) and the hygiene's never-seen tiles made the
tiles ever explored (a Cover's hide, `master`'s gap). No engine change. No sub-agents.

### 2026-12-03 — T70: the town's creature upgrade

Baseline b089bdf (#1363 merged; the setup's light gates, CI's fingerprint on `master`); #1366
(v100) merged mid-session and merged in. 64 files staged from the PC at the start. Decision 267
(T70 whole). Built: `h3_towns::town_upgrades`, `upgrade_price`; `TownCommand::Upgrade` in
`town/upgrade.rs` (`NotOwner`, `EmptySlot`, `NoUpgrade`, `CannotPay`), listed with the services;
the wire, the word, the env's 14 entries. TWN-UPG-001 `verified`. `legal-towns-36` +0.83 % on
`master`'s games after a design pass; `fork-towns-36` re-baselined (the games). No sub-agents.

### 2026-12-03 — T69b: the Cover of Darkness

Baseline 0fcd072 (#1354 merged; the setup's baseline lost to a VM restart at its coverage step,
every earlier step passed). 10 files staged from the PC at the start. Decision 266 (T69b whole).
Built: `h3_towns::cover_radius`, `sight_radius`; `AdventureState::hide_covered` (`fog::hide`, the
re-reveal, `TilesHidden { count }` per team) from `advance_day` before the income; the reveal's lost
parts on the wire (`GameReveal::lost`, protocol v99), dropped by the fold. TWN-COV-001 `verified`.
No state version, no golden moved. `h3-map`'s oracles take the hide. No sub-agents.
