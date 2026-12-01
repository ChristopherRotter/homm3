# E18 — HotA and WoG playable together: the extension shape

Status: **done** (refined 2026-12-01, Q60; ADR-0031 accepted, Q61; T1 to T6 done, closed with the user 2026-12-01) · Lane: **shared** (a `shared/` session per task;
the owning lanes build their parts from their inboxes) · Builds on: ADR-0006 (tiers, packs,
overrides), ADR-0007 (profiles and quirk flags), the requirements of E34's survey
(`docs/rules/surveys/E34-hota.md` §6, items (1) to (8)) and E35's (`docs/rules/surveys/E35-wog.md`
§5, W1 to W19), the wog lane's ADR draft (`docs/lanes/wog/adr-drafts/wog-extension.md`) ·
Unblocks: E34's M2, E35's increment 2, E11's edition mechanism

## Goal

The shape every extension is built on, and the game that enables both: a game may enable `hota`,
`wog` or both on `sod`. HotA alone stays truthful to plain HotA 1.8.1 (E34 decision 2), WoG alone
to ERA 2.304 + WoG 3.9.20 (E35 decision 8); with both, it plays WoG's features on HotA's content,
a game with no original, settled here. E18 defines what an extension may add (content, counts,
tier-3 primitives, state) and change (content by overrides, rules by switches), and builds the
shared core of it (the packs' ranking, the switches, the game options) before any extension's
content.

## Decisions

The user, 2026-12-01 (Q60), all four as recommended:

1. **WoG's features are absent on HotA's content at first.** Where WoG's per-town and
   per-creature tables have no rows for HotA's content (Commanders and 8th levels for Cove,
   Factory, Bulwark; stack experience for HotA's 50 creatures; WoGification's lists for HotA's
   objects; W19), the feature does not apply there. Authored data, labelled as neither original's
   (a source kind of its own), may fill the gaps later, in E35's increment 14; no generic fallback
   rule.
2. **A switch's toggles are game options, chosen at setup.** Each toggle is a game option of the
   declaring pack (the same registry as WoG's options, W3), with the default the declaring pack's
   original plays; the game's creator may change it. **Profiles stay about bugs** (quirk flags
   only, ADR-0007): they set no toggles. This settles E35 decision 14 and amends the wog draft's
   points 3 and 5 ("off in the game's profile" becomes "off in the game's options").
3. **One mechanism for editions and extensions.** E11's edition differences (RoE, AB, SoD) are
   switches too, with the variants `base`, `ab`, `sod` beside `hota` and `era`; E11's planned ADR
   draft (its T4) folds into E18's ADR, and E11 builds its differences as switches.
4. **The ADR and the shared core now; the counts alongside the base game.** A shared session
   writes the ADR and builds the packs' ranking, the switches and the options on synthetic test
   packs now; the counts and closed matches found by the audit go to each owning lane's inbox, to
   be fixed as part of their current work. Extension content still waits for the base game's
   epics (E34 decision 4, E35's).

Already settled before this refinement, and kept:

5. **The packs' precedence** (E35 decision 14, HTA-Q2): of two enabled packs that change the same
   aspect, the one applied last wins; a variant whose toggle is off yields to the next lower
   pack's, finally to the base's. **The ranking of packs that do not depend on each other is the
   setup's choice** (W16), recorded with the game, replacing ADR-0006's tie-break by pack id for
   them (a game with one extension has nothing to rank).
6. **Keys keep the extensions apart.** Content is keyed `pack:name` with dense handles in load
   order (ADR-0006); the original numbers HotA and WoG both claim (creatures from 150, artifacts
   from 141, object classes, the formats 0x20 and 0x33) are only the import's and the harvest's:
   one number-to-key table per edition and format (W18).
7. **No Tier 4.** No ERM, no Lua (E35 decision 2); new behaviour is compiled-in rules and new
   variants of the closed primitive sets (ADR-0006).

The user, 2026-12-01 (Q61): ADR-0031 accepted as drafted, with the agent defaults below and the
audit's proposals (O1 to O4, its points 7 and 9); T3 and T4 in parallel, then T5, against the
design note (deleted at T6; its content is in the log and the code's docs); T4 may record the options in other lanes' files
(`cross-lane`):

- **The primitives are always compiled in** (no Cargo feature per extension): one binary, one test
  matrix; an extension's primitive is a variant of the owning context's closed set, added by the
  owning lane, inert unless a pack's data uses it. "Off costs nothing" (W15) is met by data, and
  checked by the bench gate and unchanged hashes.
- **Options are declared in pack data** (a pack's `options.toml`: key, kind, range, default,
  dependencies), so the wog lane adds one without a shared pull request; a rule binds to an
  option by key once, at its ruleset part's compile, and reads it by handle. The switches'
  registry (the aspects and their variants) is code, per context, since a variant is code.
- **Ranking and options are ruleset values:** in the ruleset hash, the replay header and the
  server's manifest, encoded so that a ruleset with no extension, no options and every switch at
  its base keeps today's hash (the wog draft's point 4).

## Scope

- **The ADR** (ADR-0031, the extension shape): what an extension may add and change; the packs'
  ranking; overrides of one entity by two independent packs (by rank, field by field); switches
  (aspects, variants, toggles, resolution, a variant subsuming a quirk flag, editions); game
  options (registry, setup, validation, hashing, recording); new per-stack and per-participant
  state through the seams (W6, W7: the shape, built by their epics); counts as parameters (the
  guardrails restated with both surveys' counts); format versions and number-to-key tables (HT-65,
  W13, W18); map objects made and buildings removed during play (W9); the combination's rules
  (decision 1). It amends ADR-0006 and ADR-0007, takes the wog draft's shared points and E11's
  edition mechanism; the wog draft keeps WoG's own points.
- **The packs' ranking** built in the core compile and the game's setup, recorded.
- **The switches' registry** and its resolution, with E11's edition variants in view.
- **The game options' registry**: typed (on/off, one of n, bounded integer), declared by packs,
  validated at setup, hashed, recorded; on the wire through the server lane's inbox.
- **The counts audit**: both surveys' counts (towns 9 → 12, creatures to 200, levels to 8,
  heroes, classes, artifacts, skills 28 → 30, terrains, spells, war machines, map sizes to G,
  specialty kinds, banks, object classes) and every closed `match`, fixed array or narrow id type
  in the crates that would stop them; each finding to its lane's inbox.

## Non-goals

- Any HotA or WoG content, rule or pack (E34, E35); the switches' rules themselves (the owning
  lanes, as their variants are built).
- Authored data for WoG's features on HotA's content (E35 increment 14, decision 1).
- Map scripting itself (HotA's event system: E34's M3 on the ADR's shape); ERM.
- Per-stack experience, the Commander participant, WoGification's stage: shaped in the ADR, built
  by E35's increments.
- The clients' side of extensions (their archives at run time, W17; E34's M5, E35's increment 12).

## Tasks

- **T1 — The counts audit**: done 2026-12-01 (`shared/e18-t1-t2`): survey
  `docs/rules/surveys/E18-extensions.md`, 118 findings (47 hard, 48 soft, 23 a port's), the town
  tree's shape, the open points O1 to O4 for the ADR and L1 to L9 for the lanes; log.
- **T2 — The ADR draft**: done 2026-12-01 (`shared/e18-t1-t2`, `shared/e18-design`): ADR-0031
  accepted at the checkpoint Q61; the design note for T3 to T5 (deleted at T6); log.
- **T3 — The packs' ranking**: done 2026-12-01 (`shared/e18-t3`, PR #1280): `RulesetSetup` with
  the ranking, `compile_setup`, the load order with it, three setup errors, `Ruleset::overlaps()`;
  every existing order and hash unchanged; log.
- **T4 — The game options**: done 2026-12-01 (`shared/e18-t4`, `cross-lane`): `options.toml`
  (`h3_pack::parse_options`), the registry with its compile checks, `RulesetSetup::with_options`
  and the setup's checks, the dense values, the hash section only when declared; the replay
  headers and files record the ranking and the options that differ; `h3-files` compiles the core
  once from the setup; every hash and golden replay unchanged; log.
- **T5 — The switches**: done 2026-12-01 (`shared/e18-t5`): `SwitchRegistry` per context (the
  core's empty), `[[switch]]` rows in `core.toml`, resolution by name in load order with toggles
  as the pack's bool options, the parts' helper (`for_registry`, `effective_quirks`), the hash
  section only when provided; the parts' registries and the editions' rows are the lanes'; log.
- **T6 — Closure**: done 2026-12-01 (`shared/e18-t5`): ADR-0006 and ADR-0007 amended; the inboxes
  of the eight lanes (the counts, the profile-only compiles, the scenario fields, E11 and the wog
  draft to ADR-0031, the hota and wog blocks lifted); the README's and BACKLOG's rows; the design
  note deleted; the user's closing checkpoint; log.

## Exit criteria

1. ADR-0031 accepted; ADR-0006 and ADR-0007 amended; the wog draft and E11 point to it.
2. Ranking, options and switches built and tested on synthetic packs, at 100 % coverage.
3. Every game without an extension unchanged: ruleset and state hashes, golden replays.
4. Every count finding in its lane's inbox; E34's M2 and E35's increment 2 no longer blocked by
   E18.
5. Full `cargo xtask verify` green on CI.

## Leads and risks

- E11 is refined but not started: its battle-lane T4 now waits for ADR-0031; tell the battle
  lane at T2.
- ERA's own copies of HotA's objects (`wog_HotaObjects`, `wog_HotaCreatureBanks`, E35 survey
  §1.4, §1.8) are a lead for the number-to-key tables of a combined map.
- Two independent packs overriding one SoD entity is new (ADR-0006 allows overrides only inside
  the dependency closure): HotA and WoG both change SoD's creatures; the ranking decides field by
  field, and the audit lists the overlaps.
- About 210 options in one game: the setup's validation and the manifest must stay small; a
  replay header records only the options that differ from their defaults.
