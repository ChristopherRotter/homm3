# HotA lane — QUEUE archive

Finished tasks moved out of `QUEUE.md`, verbatim, newest first. Nothing here is a task.

## Finished

- *(handed on at T2e, 2026-12-29, to the town's and the adventure's inboxes)* 2026-12-15 (the town lane, E09 T91f; what is left of it after T2c2, the rest archived; **for M3 and
  M4**): `TWN-STUB-28` (which of Factory's two level-7 lines the garrison week, a map's random
  garrison stack and the neutral garrison mean; they read `TownRecord::first_line`) and what
  `TWN-STUB-29` leaves open (the same three for Cove's third step); HotA's 0x20 maps get their own
  `TownFormat` row in `h3-map`'s `import/town.rs` (12 factions, 215 heroes, the building slots,
  whether 0x20 renumbers them, the event's and random stacks' layouts). A new building effect is a
  role, with the town lane (HTA-STUB-6; CT-84, HT-46).

- *(settled at T2c2, 2026-12-29, but the stubs' open halves and the `TownFormat` row, which stay in the inbox)* 2026-12-15 (the town lane, E09 T91f, `town/e09-t91f`; **for E34's town records, nothing now**):
  E18's town tree is built (ADR-0031 point 7; E09 design note §169; the survey's CT-66 to CT-85
  marked). A HotA pack's records are lines and steps (`creatures = [[base, upgrade, ...]]`,
  `dwelling = [line, step]`, `horde = [line, step]`, `week_of = line`) within the engine's
  capacities (15 lines, 4 steps, 32 indexes, 8 growth levels; past one the compile's
  `TownCompileError::Capacity`). **Yours to decide:** `TWN-STUB-28` (L2, Factory's two level-7
  lines: the garrison week's level, a map's random garrison stack and the neutral garrison's rows
  read a level's first line, `TownRecord::first_line`) and `TWN-STUB-29` (L3, the Sea Dog: a
  line's steps are a chain, each above the lower; a branch needs a supersede relation of its
  own); L6 is the adventure lane's (CT-35). HotA's 0x20 maps get their own `TownFormat` row in
  `h3-map`'s `import/town.rs` (12 factions, 215 heroes, the building slots, whether 0x20
  renumbers them, the event's and random stacks' layouts). The harvest writes the tree's shape
  (CT-19). A new building effect is a role (CT-84, HT-46; ADR-0006 tier 3, with the town lane);
  a change to a base record goes through `[[town_override]]`, which since T91f also appends lines
  and buildings (`h3-pack-towns`' format doc).
- *(settled at T2c2, 2026-12-29: `casrndname`'s sixteen names each)* 2026-12-10 (the town lane, E09 T88; **for when E34 builds the Cove's record, nothing now**): a
  town record holds its faction's list of names (`[[town]] names = [...]`, TWN-NAM-001: the names
  an unnamed town draws at the new game; `h3-harvest` reads SoD's `TownName.txt`, sixteen rows a
  faction). The Cove's record gives its own list from HotA's (`HotA.dll` or its text tables; not
  read yet, survey `E09-last-rules.md` §1.6); a record without one draws another record's names.
- *(done 2026-12-05, `hota/e34-t2a2`; record in `docs/epics/E34-log.md`, `## M2 T2a2`)* **T2a2 — The names** (`hota_lod.py`'s naming ported into `h3_harvest::hota`; `hota_list` prints the names; acceptance: `hota_lod.py list` whole on 1.8.1). Status: `ready` (next).
- *(T2a1 done 2026-12-04, `hota/e34-t2a1`; record in `docs/epics/E34-log.md`; T2a2 queued)* **T2a — The readers and the lane's paths** (`lanes.toml`: `packs/hota/` and `h3-harvest`'s `hota` module, a `shared/` PR; `hota_dat.py` and `hota_lod.py` ported, synthetic tests). Status: `blocked` (E18, decision 4).
- *(settled at T2a1, 2026-12-04: (1) into T2c's scope, the Cannon's `[[war_machine]]` row; (2) CT-29 answered by `h3_harvest::hota::lod`)* 2026-12-01 (the battle lane, E18's inbox, `battle/inbox-e18`; **for your planning, nothing to
  do now**): (1) **L1, the Cannon, is data either way** (E18's CT-4 to CT-6): a war machine's role
  (shooting, ammo supply, first aid) comes from its flags and abilities, its place is its role's,
  so without a row the Cannon (a shooter) takes the Ballista's place and a side fields one of
  them; a `[[war_machine]]` row in the `hota` pack's `battle.toml` (`creature`, `position`; pack
  format v54, `packs/README.md`) puts it beside the Ballista as a fourth kind. Its record order
  (after its role's place) and the Ballista-only rules' reach (BAT-QUIRK-23 and Q-0004 apply to
  every shooting machine) are to be read at its build; the hero's controls are by role
  (Artillery). (2) CT-29: `h3-formats`' LOD reader refuses a hashed directory (a key at offset
  12 other than 0 and `H3sprite.lod`'s 0x7E0213): `HotA.lod` goes through your own reader, as now.

- *(settled at T2a1, 2026-12-04: E18's shape for T2b written into T2b's scope in the epic; the audit's L points stay in the domain lanes' inboxes)* 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18 no longer blocks M2: ADR-0031 is accepted (Q61) and the shared core is
  built (the setup's ranking, game options, switches); M2 still waits for the base game's epics
  (decision 4). For T2b: the counts in ADR-0031 point 7's shape (a town's lines and steps; ports
  keyed by content key), the number-to-key table of 0x20 by sub-version (point 9), HotA's options
  in `packs/hota/options.toml`, its rule changes as switch variants `hota` (`[[switch]]` rows of
  `core.toml`; `h3_pack::parse_options` and `h3-pack`'s module doc, `h3-content`'s `switches.rs`). The audit's L points with HotA: L1 (battle),
  L2, L3 (town), L6, L7 (adventure).
- *(settled at T2a1, 2026-12-04: E34 decision 3 amended, the queue's block notes updated)* *(2026-12-01, shared, E18's refinement, Q60)* **E18 is refined** (`docs/epics/E18-extensions.md`):
  the ADR (ADR-0031) and the shared core (the packs' ranking, game options, switches) are built
  now on synthetic packs; toggles are game options at setup; editions and extensions share one
  switch mechanism.
  M2's E18 block now means E18's T3 (the ranking) and T4 (the options) for T2b; T2a needs
  nothing of E18's. E34 decision 3's "reading to confirm" is settled: each alone stays truthful to
  its original, and WoG's features are **absent** on HotA's content (decision 1). Amend E34's
  decision 3 and the queue's block notes at the lane's next session.

- *(settled at T2a1, 2026-12-04: E18 settled the mechanism (Q60); confirming HotA's column is in T2e's scope)* *(2026-11-30, from the wog lane, E35 T1e, WOG-Q4)* **HotA's column of the switch table, and the user's precedence model; for E18's refinement.** E35's survey `docs/rules/surveys/E35-wog.md` §5.2 lists 13 proposed switches (`switch.battle.luck`, `.shackles`, `switch.game.starting_army`, `switch.town.starting_dwellings`, `switch.adventure.dwelling_growth`, `.hill_fort`, `.specialist_upgrades`, …) with SoD's rule ids and ERA's variant; **HotA's column** comes from your survey (HT-42, -47, -52, -54, -60, -61, -62) and is yours to confirm or correct. The user's answer (E35 decision 14): **E18 settles the mechanism**; the user envisions **an override precedence for expansions**: when two packs change the same game aspect the last applied wins; the user ranks WoG and HotA in a game with both; a higher pack's feature behind a toggle that is off in the profile lets the lower pack's be used, then SoD's. WoG's requirements for E18: §5.1 (W1 to W19, cross-referenced to your (1) to (8); W18 and W19 the combined game's ids and content gaps). Q-0003 (no luck without a hero) is subsumed by HotA's luck variant.
- *(done 2026-11-30, `hota/e34-t1d`; record in `docs/epics/E34-log.md`)* **T1d — The checkpoint with the user** (M2 refined, E18's HotA requirements handed over: `docs/rules/surveys/E34-hota.md` §6). Depends on: T1b, T1c (done). Status: `ready` (next; needs the user).
- *(handled at T1d, 2026-11-30: survey §6 requirement 8)* *(2026-11-30, from the wog lane, E35 T1d, WOG-Q3)* **ERA's rule changes become switches that also take HotA's variant** (E35 decision 10): ERA changes SoD rules in its bug-fix plugin (luck: negative luck halves the damage, positive doubles all of it; every hero starts with three stacks; a town with a fort starts with two dwelling levels; the computer takes the loser's artifacts and experience; poison blocks Dispel; Shackles of War only between two heroes; list in `docs/rules/surveys/E35-wog.md` §4.3, fifth group). The user expects HotA to change several of the same rules: the engine is to plug in either's behaviour. Your survey's §3 already shows the overlap (negative luck halving, a lucky strike on every target, Shackles of War between two heroes, starting towns with two dwellings, accumulating external dwellings = WoG's options 7 and 8). **For T1d:** hand E18 the requirement that such a rule is one switch with a value per variant (SoD, HotA, ERA), not a boolean per extension; E35's T1e does the same from WoG's side.
- *(done 2026-11-30, `hota/e34-t1b-t1c`; record in `docs/epics/E34-log.md`)* **T1b — The survey** `docs/rules/surveys/E34-hota.md`. Depends on: T1a (done: start from `docs/rules/surveys/E34-installation.md` §6's areas and `docs/exe/hota-map.toml`). Status: `ready` (next).
- *(done 2026-11-30, `hota/e34-t1b-t1c`; record in `docs/epics/E34-log.md`)* **T1c — The harness under HotA** (plain `h3hota.exe` under Wine). Depends on: T1a (done; the staging set in `E34-installation.md` §7). Status: `ready`.
- *(done 2026-11-30, `hota/e34-t1a`; record in `docs/epics/E34-log.md`)* **T1a — The installation and the reading's map.** Scope: HotA 1.8.1's identity in `installation.md`; `HotA.dat`'s layout, `HotA_lng.lod`'s tables against SoD's, `HotA.lod`'s encryption read from `HotA.dll` with a local decoder into `original-data/hota/` (its form shown at T1d), the map and `.h3t` formats listed; `HotA.dll`'s map (the patched `Heroes3.exe` functions, its own by area; the DLL's address file a `shared/` change). Acceptance: every HotA archive's entries listed locally; the decoder's output opens as LOD entries the game shows (a DEF, a PCX, a text table). Status: `ready` (next).
