# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 7 closed (T10, T20, T30, T41, T51, T61, T72; `E09-archive.md`,
  design notes Parts A to I). **Increment 8** (travel and the Grail: Town Portal, the Castle Gate,
  the Obelisks with the puzzle map, the Grail's place, the dig, the Grail's building; `TWN-Q42`
  to `TWN-Q45`, decisions 270 to 291, design note Part J §141 to §160) in rounds, the map side
  `cross-lane` with the user's consent per task. **T73** the survey, **T74** the design, **T75**
  batch TWN-8 (survey §13.1: the Grail leaves the game with its defeated carrier, T-40 does not
  arise; T-35 confirmed), **T76** `shared/` (the ADRs amended, the drafts gone; the glossary, the
  security section; the core's `grail` flag, `Ruleset::grail_artifact`; `TWN-QUIRK-29`'s flag at
  `QuirkFlag(83)`; the goldens re-hashed), **T77a** the town part v12 (TWN-HBL-002: the roles
  `castle_gate`, `owner_morale`, `owner_luck`, decision 297; each `[[town]]`'s puzzle; the
  parameters' puzzle, the view 592 × 544, 19 × 17 tiles), **T77b** the adventure part v29 (Town
  Portal bound, not castable until T78, `ADV-STUB-20`; the kind `Obelisk`, the cap 48) and the
  map import v34 (`MapSetup::grail`, class 57 typed; decisions 298, 299). **Next T78** (Town Portal;
  `cross-lane`; its queue entry has T77b's hand-over); T81 has T77a's point on the half-shown
  column. **Increment 9** (decision 272): the
  inbox's other town rules, refined at T85; E09 closes with it. Waiting elsewhere: `TWN-STUB-8`
  (the battle lane's inbox), `-13`, `-2`, `-16`, `-17`, `-18`, `-23` (a pack's type-6 specialty).
- **Open pull requests:** T77b's #1488 (`shared/e09-t77b`: ADR-0015's and -0016's Grail field;
  docs only; merges first) and `town/e09-t77b` (`cross-lane`): watch both until they merge.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v12**: T77a; the goldens' town hash
  0xdef45c515bcabb29), both in `h3-towns`; the adventure lane's (game state hash **v47** since
  E24 M6 T3a, replay format **v36** since F5, map import **v34** and adventure part **v29** since
  T77b, adventure state hash **v32** since T68c), the env's action encoding (**v27** by T70) and
  the protocol's (**v114**, E24 M6 T3a) are bumped `cross-lane`. Shared: core ruleset hash **v55** (T76; base `faithful`
  0xd9bdf146153776a6), pack format **v54** (T76), the quirk registry's 84 positions
  (`TWN-QUIRK-29`'s flag at 83).
- **Ids** (next): questions `TWN-Q49`; decisions 300; quirks `TWN-QUIRK-28` (`-28` to `-33`
  planned for T-34 to T-39, entered by their build tasks; `-34` unused); stubs `TWN-STUB-25`
  (planned, registered by T80); experiment batch `TWN-9`; disputes `TD-49`; quirk candidates
  `T-42`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-06 — T77b: the adventure part v29 and the map import v34

Baseline 9cfd33e (#1483; T77a's #1480 and #1482 merged before the start). 57 files staged from the
PC at the start (it went offline mid-session). `TWN-Q47`: T77b whole (298; the agent's seam, Town
Portal's data moved to T78, not chosen); `TWN-Q48`: `MapSetup::grail`, the ADRs fixed (299, #1488). Built: `AdventureSpell::TownPortal` bound but not built
(`built`, `bound_spell`, outside `ALL`), `portal_points`, `ObjectKind::Obelisk` last in base,
`obelisks`; `MapSetup::grail`, class 57 typed (import v34, v33 the map-client sub-lane's). The 169
goldens re-recorded by a throwaway test (TRAPS), the bots' records' engine line.

### 2026-12-06 — T77a: the town part v12

Baseline cb730cd (#1477; the setup's baseline lost to a VM restart, CI's green run on `master`'s
code stands). 63 files staged from the PC at the start. `TWN-Q46`: T77a whole (296); the owner's
roles named `owner_morale` and `owner_luck` (297), the ADRs' names fixed by `shared/e09-t77a`.
Read `puzzle_map_show` whole (the view's rectangle). Built: `h3-towns`' roles, `PuzzleParams`,
`Puzzle`, the checks, hash v12; the pack format; `h3-formats`' puzzle tables and `h3-harvest`'s
pictures, gap-fill and output (`cross-lane`); `packs/base`, `packs/ab` harvested; the 169
replays' town hash patched and verified.

### 2026-12-06 — T76: `shared/`, increment 8's ADRs and the core's flags

Baseline f23aec5 (#1471; the setup's baseline lost to a VM restart, CI's runs on `master` stand).
17 files staged from the PC at the start. Decision 295 (T76 whole, the user; the seam offered).
Built: the five ADRs from the drafts with TWN-8's verdicts (two sub-agents), the glossary, the
security section, the `grail` flag (core hash v55, pack format v54), `TWN-QUIRK-29`'s flag; the
goldens re-hashed. `master` merged once (F5 took position 82): the flag renumbered, regenerated.
