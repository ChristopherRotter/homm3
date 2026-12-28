# E11 — Historical rules of RoE and AB

Status: **refined** 2026-10-24 (Q58), amended 2026-12-01 (Q60: the editions are ADR-0031's switches), not started · Opens after E23's closure and one battle-lane
session on its inbox's leftovers (the user, 2026-10-24), with the user's original media (T1) ·
The battle lane leads (the executable's tools, `installation.md`, `h3-harvest`, the packs); each
difference is built by the lane that owns its rule (BACKLOG).

## Goal

A game plays the rules of the edition its packs make up, as that edition's own executable plays
them: `base` alone plays The Restoration of Erathia's rules at its latest patch, `base` + `ab`
Armageddon's Blade's at its latest patch, all three The Shadow of Death's (Complete 4.0, today's
only source). Content already follows the packs (Q15: historical, latest patches). Until now the
rules came from the SoD executable only, so an RoE-only game had RoE's content but SoD's
rules. E11 reads the two older executables where they differ from the SoD one. It then puts
each difference that matters into the packs as data, so the enabled packs decide it, and builds
it.

## Decisions at the refinement (2026-10-24, the user, Q58)

1. **"AB and SoD completeness" is folded, like E07.** The sketch's content and rules were built
   epic by epic: the `ab` and `sod` packs (E02, E04a, E04c), the AB/SoD creature abilities that
   E03 deferred here (built in E04b), the combinations' battle effects (E04a), RoE/AB/SoD maps
   (E08 increment 1), the expansions as the game's configuration (E08 decision 104). The rule
   from now on: **every epic covers RoE, AB and SoD for what it builds.** The leftovers have
   owners: the combinations' assembly and the fifth misc position (E08 increment 6), Conflux as
   a town and the moat that differs by expansion (E09), the AB/SoD map objects (E12), the AB and
   SoD campaigns (E20). A test matrix over the pack sets (`base`, `base`+`ab`, all three) is a
   shared inbox item (BACKLOG).
2. **E11 is re-scoped to the historical rules** (the user: "historical rules, and we find a way
   to source truthful executables"): an RoE-only or AB-only game reproduces that edition's
   executable, not SoD's engine with fewer packs.
3. **The latest patch of each edition** (matches Q15's packs): two more executables, RoE's and
   AB's at their latest official patches. Earlier patch levels are no profiles of their own.
4. **The edition follows the enabled packs** (E08 decision 104 extended): no separate setting,
   no combination the original never had (SoD content under RoE rules). A difference is data
   that the `ab` and `sod` packs override; a rule reads only the compiled ruleset. The quirk
   profiles (`faithful`, `strict-fixed`) stay orthogonal: each edition's slips get classified
   like SoD's. **Amended 2026-12-01 (Q60 decision 3, ADR-0031 point 4):** a difference is a
   **switch** of the owning context with the variants `base`, `ab`, `sod`, which those packs
   provide without toggles (`[[switch]]` rows, `packs/README.md`); the plain rule is SoD's, the
   default.
5. **The sources are the user's own original media** (Q58): discs or installers the user owns.
   Where an installation is older than the latest patch, the publisher's official patch is
   applied to it. Everything is installed in a folder of its own, never into the GOG
   installation (read-only, AGENTS.md). The copies live in the gitignored `original-data/`;
   nothing original is committed (ADR-0009). A build counts as "truthful" when its version
   resource, link date and size match the edition and patch it claims and its hashes are
   recorded in `installation.md`.
6. **The battle lane leads.** It owns `h3-formats`, `h3-harvest`, the packs and `installation.md`
   (the executable's address tools are shared), so the sourcing, the diff, the survey and the
   ADR draft are its tasks. A difference in another lane's rule goes into that lane's queue as
   a task after T3's checkpoint.

## Starting point

- **One executable today:** `Heroes3.exe` 4.0, SoD (`installation.md` §1; SHA-256 `aac39e8c…`).
  `scripts/exe.py` refuses any other build, and `docs/exe/map.toml` (about 1 150 addresses) names
  SoD's addresses only.
- **Content is historical already:** `base` is RoE at its latest patch, read from the Complete
  edition's tables plus the gap-fill's labelled facts (`crates/h3-harvest/data/gapfill.toml`:
  RoE patch 1.3's Lizardmen and Dragon Flies, SoD's Angel and Cerberus changes). RoE's own
  tables would replace gap-fill facts with original data.
- **Rules are SoD's:** every code reading (`installation.md` §7, the battle and adventure
  catalogs) is SoD's. Experiments run in SoD only (Q28), so no RoE- or AB-only behaviour has been
  observed.
- **Where a pack set reaches the rules today:** the SoD pack's combinations and fifth misc
  position (E08 decision 104), the AB/SoD overrides of creatures (the elementals, Cerberus).

## Scope

- Sourcing and cataloguing the RoE and AB executables and data at their latest patches.
- A function-level diff of each against the SoD executable and its map, and a diff of their
  static tables and text tables.
- A survey of every changed function that touches a rule the engine has (battle, heroes,
  adventure, game), classified as an edition difference, a patch fix, a slip or irrelevant
  (interface, campaign, network). The wiki's "in RoE …" notes are cross-checked against it.
- ~~An ADR draft: how an edition difference is data in the packs and how the rule reads it.~~
  Settled by ADR-0031 point 4 (E18, Q60 decision 3, Q61): an edition difference is a switch with
  the variants `base`, `ab`, `sod`; E11 builds its differences as switches.
- Re-harvesting `base` and `ab` from their own editions' data where that replaces gap-fill
  facts.
- The differences built, each a rule with the old executable's reading as its source and a test
  per pack set.

**Non-goals:** earlier patch levels; HotA, WoG and HD; a game's map edition as an input
(decision 104); campaigns (E20); the original's random map generator (an AB feature: E14's
refinement decides whether to port it, Q58); interface-only differences.

## Tasks (outline; refined task by task, a user checkpoint at T1 and T3)

- **T1 Sourcing and catalogue** (with the user). The user lists their media. Each edition is
  installed into a folder of its own and patched with official patches to its latest level. The
  executables, the map editor and the data archives are copied into `original-data/roe/` and
  `original-data/ab/`. `installation.md` gains a section per edition: distribution, version
  resource, link date, sizes, SHA-256, archive layout. Each claim is checked against labelled
  public version lists. The user also says whether those editions run on their machine, which
  decides whether experiment batches can be played in RoE and AB as well as SoD (Q28). Stop for
  the user.
- **T2 The diff.** `scripts/exe.py` learns to read the other builds (by hash; a `--build` choice;
  a shared change). A matching of functions from SoD's map to each old build: the same compiler
  family, so normalised instruction sequences and the call graph are expected to match most
  functions. T2 settles the method on a sample first. Output, kept out of git as the listings
  are: unchanged, changed, missing and new functions per build, plus a committed summary by
  address and our names. The executables' static tables (creatures, heroes, artifacts, spells,
  skills) and the text tables are diffed field by field.
- **T3 The survey** (`docs/rules/surveys/E11-editions.md`). Every changed function that a rule of
  the catalogs rests on, or that a planned epic will need, is read and classified (decision 4 for
  slips). The wiki's edition notes and VCMI's (it models SoD only, as far as known) are
  cross-checked. Each difference gets an owner lane and an estimate. Stop for the user: which
  differences to build, and how each slip is classified.
- **T4 ADR draft: folded into ADR-0031 point 4** (E18 T2, accepted 2026-12-01, Q61): the editions
  are switches with the variants `base`, `ab`, `sod`, provided by those packs without toggles;
  resolved switches are ruleset values (point 6: a ruleset with every switch at its default keeps
  its hash). What remains of T4 is per difference, at its build: the owning context's
  `SwitchRegistry` gets the switch (the battle part's registry, context `battle`, comes with the
  first battle switch; a quirk flag a variant makes meaningless is subsumed through
  `SwitchValues::effective_quirks`), and its effect on the import (an RoE map played with only
  `base`) and on the AI lane's encounters (SoD stays their default) is noted in the survey.
- **T5 Re-harvest** `base` from RoE's own tables and executable, `ab` from AB's. Gap-fill facts
  that original data now answers are retired, and Q15's version balance is confirmed or
  corrected (a checkpoint if any value changes).
- **T6 onwards: the differences built**, battle first in this lane, the others as queue entries of
  their lanes. Refined after T3's checkpoint.

## Leads for T3 (from the lanes' inboxes)

- **The adventure map's space key** (the adventure lane, E08 T98a2, 2026-11-06): it revisits the
  entered object under a hero at no points in SoD's executable, with no version test; the wiki
  says it does not work in RoE (survey `docs/rules/surveys/E08-teleporters.md` §11).
- **The walled Stronghold's natural obstacles** (the town lane's `TWN-STUB-8`; survey S-29): under
  RoE or AB rules a Stronghold with a Citadel or Castle draws the usual obstacles in a siege, its
  anchors kept left of their row's wall hex (`installation.md` §7.27, "The Stronghold's branch in
  the placement", read 2026-11-15). The engine's draw knows no walls: the siege-aware draw is
  the last lead below.

Moved verbatim from the battle lane's inbox on 2026-11-30 (its triage before the lane paused):

- 2026-11-21 (the map-client lane, E24 M4 T5b2, MCL-Q49; **for E11 or later, nothing blocks**):
  a map battle's obstacles are the engine's own draw, not the original's: `battle-won`'s
  wandering Peasants on (5, 4) give the original a pond, rocks and a stump (`monster_battle`
  0x4AC580 seeds from the tile) where the engine's battle has a ridge and rocks; the stacks and
  hexes agree. The map viewer's switch fades the record's first frame in, so its three frames
  differ (`docs/OPEN-QUESTIONS.md`, MCL-Q49). *Answered by the user 2026-12-22: the original's, the
  obstacles only; the battle lane's task BAT-OBS (its `QUEUE.md`).*
- 2026-11-19 (the adventure lane, E08 T130, `adventure/e08-t130`, docs only; **a lead for E11
  T1's observation route; nothing to do now**): this build's game version (`map_kind`, game
  +0x1F698) is the scenario dialog's, the highest format every player slot's edition allows, never
  the map's format (`scenario_version_from_slots` 0x58E700; `docs/exe/structs.toml` `map_kind`):
  every single-player and hot-seat game plays at 2 (SoD) whatever the map's format (batches E7a and
  E14 on RoE-format maps); 0 or 1 only in an RoE or AB campaign (by its index, 0x4BFF24) or beside
  a network peer of an older edition. So the rules this executable keeps behind `map_kind` (the
  moat, the Stronghold's obstacles, the elementals' faction and upgrades) are observed in RoE's
  and AB's campaigns or in the older executables only. The engine follows the enabled packs (E08
  decisions 104, 378; E09 decision 14); survey `E08-trades.md` §21.
- 2026-11-15 (the town lane, E09 T32, `town/e09-t32`; **a lead for E11 T1's
  catalogue**): `tavern_hero_draw` 0x4BB5E0 keeps the Conflux classes (16, 17) out of a
  non-Conflux player's tavern offers while other heroes are free, but only when `map_kind`
  (+0x1F698) is at least 2 **and the edition number is 2** (`edition` 0x67F554); this build's is 3
  and never written, so the rule never runs here. A rule of the build whose edition is 2 (likely the
  SoD retail edition, `e11-sod32-findings.md`'s media; not checked), for E11's list beside RoE's tavern differences (the wiki: the
  map's Taverns had other heroes, every hire a full army). Survey `docs/rules/surveys/E09-tavern.md`
  §2.2.
- **For E11, when RoE and AB rules are played** (from the town lane's `TWN-STUB-8`, 2026-11-05;
  the branch read 2026-11-15): a siege-aware obstacle draw for the base pack's walled Stronghold
  (TWN-SIE-005, `h3_towns::siege_obstacles`), which the game then calls (`h3_game`'s
  `town::siege_setup`). The original (`installation.md` §7.27, "The Stronghold's branch in the
  placement"): every obstacle hex off a blocked hex (the 11 wall hexes have the bit), and the
  anchor plus the type's width below its row's wall hex less 2 (row 5's 96 taken as 93), checked
  on the anchor's row only. The engine's draw is VCMI's (BAT-GEO-004) and places none at a fort
  (`generate_setup_obstacles`), while `BattleState::start` refuses an obstacle on a wall hex
  (`SetupError::InvalidSiege`): the wall hexes and the gate row's exception as the siege field's
  data, a draw that keeps to them, and a test per row.
- **A readable SoD 3.2 build** (the wog lane, E35 T1a, 2026-11-30, from its note to the battle
  lane): ERA's `h3era.exe` (`installation.md` §1, the WoG installation's table) carries SoD 3.2's
  code unencrypted in its first four sections (290 of H3API's 325 ported functions start with the
  same bytes at their 3.2 address as `Heroes3.exe` at its 4.0 one), with WoG's hooks patched in: a
  3.2 build to read beside the SafeDisc-protected retail one (`e11-sod32-findings.md`), if T1
  wants one. The copy is on the user's PC in `original-data/wog/era-2.304/`.

## Exit criteria

1. Both builds catalogued with hashes; `scripts/exe.py` reads all three.
2. Every changed function the diff found is classified in the survey.
3. Every difference the user chose to build is a rule with its source (the old
   executable's reading or an observation), built, and tested with each pack set it differs in.
4. `base` and `ab` harvested from their own editions where they have data; the gap-fill's
   remaining facts still labelled.
5. Full `cargo xtask verify` green, including `--with-original-data` for all three editions.

## Risks

- **Sourcing.** The user's media may be at an older patch, and official patches may be hard to
  find. Old installers may not run on Windows 10. T1 may extract files with an archive tool
  instead of running the installer. Only official files are used, never a cracked or modified
  executable.
- **Changed behaviour for `base`-only games.** Tests that compile `base` alone (`h3-ffi`'s
  scenarios, some ruleset tests) will change once a difference is built: each change goes
  through the owning lane's checkpoint. The AI lane trains on SoD, which stays as it is.
- **Cost.** Two more executables multiply the code reading. Decision 3 and T2's diff keep the
  reading to what changed. T3's checkpoint keeps the build to what matters.
