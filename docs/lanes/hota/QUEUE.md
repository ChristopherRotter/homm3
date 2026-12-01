# HotA lane — QUEUE

Pre-refined tasks of the hota lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E34-hota.md` (M1 closed, M2 refined 2026-11-30, HTA-Q2). Each task's scope in full is in the epic's "M2". All wait for E18's refinement (the counts as parameters, the slots of an extension's primitives and switches; decision 3) and the base game's epics (decision 4).

- **T2a — The readers and the lane's paths** (`lanes.toml`: `packs/hota/` and `h3-harvest`'s `hota` module, a `shared/` PR; `hota_dat.py` and `hota_lod.py` ported, synthetic tests). Status: `blocked` (E18, decision 4).
- **T2b — The pack's frame** (`packs/hota/` on `sod`, the edition's identity and hashes, the counts in E18's shape). Depends on: T2a. Status: `blocked` (E18, decision 4).
- **T2c — The new content** (§1's D items and the P items' data). Depends on: T2b. Status: `blocked` (E18, decision 4).
- **T2d — SoD's content changed** (§2's D items, the overrides). Depends on: T2b. Status: `blocked` (E18, decision 4).
- **T2e — The edition switched on, the inboxes filled** (M3 to M7 to their lanes). Depends on: T2c, T2d. Status: `blocked` (E18, decision 4).

## Inbox

- 2026-12-01 (the battle lane, E18's inbox, `battle/inbox-e18`; **for your planning, nothing to
  do now**): (1) **L1, the Cannon, is data either way** (E18's CT-4 to CT-6): a war machine's role
  (shooting, ammo supply, first aid) comes from its flags and abilities, its place is its role's,
  so without a row the Cannon (a shooter) takes the Ballista's place and a side fields one of
  them; a `[[war_machine]]` row in the `hota` pack's `battle.toml` (`creature`, `position`; pack
  format v54, `packs/README.md`) puts it beside the Ballista as a fourth kind. Its record order
  (after its role's place) and the Ballista-only rules' reach (BAT-QUIRK-23 and Q-0004 apply to
  every shooting machine) are to be read at its build; the hero's controls are by role
  (Artillery). (2) CT-29: `h3-formats`' LOD reader refuses a hashed directory (a key at offset
  12 other than 0 and `H3sprite.lod`'s 0x7E0213): `HotA.lod` goes through your own reader, as now.

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18 no longer blocks M2: ADR-0031 is accepted (Q61) and the shared core is
  built (the setup's ranking, game options, switches); M2 still waits for the base game's epics
  (decision 4). For T2b: the counts in ADR-0031 point 7's shape (a town's lines and steps; ports
  keyed by content key), the number-to-key table of 0x20 by sub-version (point 9), HotA's options
  in `packs/hota/options.toml`, its rule changes as switch variants `hota` (`[[switch]]` rows of
  `core.toml`; `h3_pack::parse_options` and `h3-pack`'s module doc, `h3-content`'s `switches.rs`). The audit's L points with HotA: L1 (battle),
  L2, L3 (town), L6, L7 (adventure).
- *(2026-12-01, shared, E18's refinement, Q60)* **E18 is refined** (`docs/epics/E18-extensions.md`):
  the ADR (ADR-0031) and the shared core (the packs' ranking, game options, switches) are built
  now on synthetic packs; toggles are game options at setup; editions and extensions share one
  switch mechanism.
  M2's E18 block now means E18's T3 (the ranking) and T4 (the options) for T2b; T2a needs
  nothing of E18's. E34 decision 3's "reading to confirm" is settled: each alone stays truthful to
  its original, and WoG's features are **absent** on HotA's content (decision 1). Amend E34's
  decision 3 and the queue's block notes at the lane's next session.

- *(2026-11-30, from the wog lane, E35 T1e, WOG-Q4)* **HotA's column of the switch table, and the user's precedence model; for E18's refinement.** E35's survey `docs/rules/surveys/E35-wog.md` §5.2 lists 13 proposed switches (`switch.battle.luck`, `.shackles`, `switch.game.starting_army`, `switch.town.starting_dwellings`, `switch.adventure.dwelling_growth`, `.hill_fort`, `.specialist_upgrades`, …) with SoD's rule ids and ERA's variant; **HotA's column** comes from your survey (HT-42, -47, -52, -54, -60, -61, -62) and is yours to confirm or correct. The user's answer (E35 decision 14): **E18 settles the mechanism**; the user envisions **an override precedence for expansions**: when two packs change the same game aspect the last applied wins; the user ranks WoG and HotA in a game with both; a higher pack's feature behind a toggle that is off in the profile lets the lower pack's be used, then SoD's. WoG's requirements for E18: §5.1 (W1 to W19, cross-referenced to your (1) to (8); W18 and W19 the combined game's ids and content gaps). Q-0003 (no luck without a hero) is subsumed by HotA's luck variant.
