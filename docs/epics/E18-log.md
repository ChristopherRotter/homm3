# E18 log

The full record of each done task (the epic file keeps one line per task).

## T1 — The counts audit (2026-12-01, `shared/e18-t1-t2`)

- **Done:** `docs/rules/surveys/E18-extensions.md`. Every count of E34's survey (§6) and E35's
  (§5.1) against every core crate (`clients/` out, E18's non-goals): 118 findings, CT-1 to CT-118,
  by lane — shared 3, battle 29 (the harvest, formats and tools among them), adventure 33, town 20,
  rmg 13, ai 10, server 10; 47 hard (13 of them silent), 48 soft, 23 a port's (SoD's harvest, the
  ported generator, SoD's writer, the measuring tools: right for SoD, to refuse what they cannot
  read). The town tree (HotA's (4), WoG's W10) needs lines and steps in place of (level,
  upgraded) in every context and on the wire (§3); TWN-GRO-001 indexes 7 levels.
- **How:** seven read-only sub-agents by lane (Sonnet for the six grep audits, Opus for the town's
  tree), at most three at once, each to one brief (`/home/claude/e18-audit/BRIEF.md` in the
  session's sandbox: the counts, the patterns, a fixed report table); the shared core read by the
  session; six hard rows spot-checked against the code. One agent's hash fix was corrected (a list
  whose length the ruleset fixes is hashed without a length, so SoD's hashes stay: CT-73).
- **Open points:** O1 to O4 go into ADR-0031 (points 7 and 9) for T2's checkpoint; L1 to L9 are
  the lanes' when they build (the Cannon, Factory's and Cove's lines, WoG's 8th level, the
  search's `u16` cost, the random level-7 dwelling, a vehicle record, the encounter sampler, the
  creature embedding's capacity).
- **Inboxes:** at T6 (the user, 2026-12-01: as the epic plans), each lane's section of §2 with §3
  and its L points; the survey's §6 lists the rows per lane.

## T2 — The ADR draft (2026-12-01, `shared/e18-t1-t2`, `shared/e18-design`)

- `docs/adr/0031-extensions.md`, Proposed: eleven points (what an extension adds and changes; the
  ranking; overrides by independent packs field by field; switches with variants, toggles,
  subsumed flags and the editions; game options in pack data; ranking, options and switches as
  ruleset values with today's hash kept; counts as parameters with the town's lines and steps and
  the ports' rule; new state through the seams; number-to-key tables per edition and format; always
  compiled in; the combination). The wog draft's points 3, 4 and the registries of point 8 and
  E11's T4 fold into it.
- **Checkpoint Q61 (the user, 2026-12-01):** all as recommended: the ADR accepted, the agent
  defaults confirmed, O1 to O4 accepted; T3 and T4 in parallel by sub-agents, then T5; T4 may
  touch `h3-sim`'s replay headers and `h3-files` (`cross-lane`). ADR-0031 is Accepted; ADR-0006
  and ADR-0007 are amended at T6.
- **Design note** `docs/epics/E18-design.md`, written before T3 and T4 so that they do not
  collide: the setup's input (`RulesetSetup`), the load order with a ranking (a ranked pack waits
  for the packs ranked before it; the empty ranking is today's order), the overlaps, the hash
  (the ranking through the packs' load order; options and switches as trailing sections only
  when present), `options.toml`, the switches' data and resolution by name, and who touches what.

## T3 — The packs' ranking (2026-12-01, `shared/e18-t3`, PR #1280)

- **Done** (a worker sub-agent, the design note §1 to §4): `h3-content/src/setup.rs`
  (`RulesetSetup::new(profile).with_ranking(ids)`), `Ruleset::compile_setup` and
  `compile_setup_with`; `compile` and `compile_with` delegate with no ranking, so every order and
  hash stays. `load_order`: a ranked pack is ready once every pack ranked before it is loaded,
  the smallest ready id first; errors `UnknownRankedPack`, `PackRankedTwice`,
  `RankingContradictsDependencies` (a dead end is the dependencies' cycle when they alone have
  one). `overlap.rs`: `Ruleset::overlaps()`, one row per (key, field, kind) set by override in
  two or more enabled packs, packs in load order; a definition is no overlap, a gated override
  that does not apply sets nothing; field names are the pack format's
  (`abilities_outside_battle`).
- **Tests** (`setup::tests`): `ext-a`/`ext-b` fixtures on the hero tests' base; the empty ranking
  equals `compile`; the two rankings swap the winner field by field for a creature, a hero, a
  class and a slot; a whole-order ranking reproduces it; the three errors and their messages;
  all 326 rankings of five packs respect the dependencies or are refused.
- **Notes:** a pack ranked alone orders nothing (unranked packs keep the order by id), as §2
  says. `packs/README.md` ("ties broken by pack id") is still true; the ranking's sentence goes
  to the battle lane's inbox at T6 (`packs/` is theirs).

## T4 — The game options (2026-12-01, `shared/e18-t4`, `cross-lane`)

- **Done** (a worker sub-agent in two phases, the design note §4 and §5): `h3-content`'s
  `options.rs` (`OptionDecl`, `OptionKind`, `OptionValue`, `GameOption`, the registry in load
  order then declaration order, dense `i32` values), `ContentPack.options`,
  `h3_pack::parse_options` for `options.toml`; the compile's checks (a default that does not fit,
  a requirement that does not fit or names an option outside the closure, invalid names,
  duplicate choices) and the setup's (`RulesetSetup::with_options`: unknown, a pack not enabled,
  wrong kind, out of range, twice, a broken requirement), mostly as eight new `CompileError`
  variants, some reusing `DuplicateKey`, `UnknownReference`, `ReferenceOutsideDependencies`,
  `TooManyEntries`. `Ruleset::option`, `option_value`, `options_differing` (typed, key order).
  The hash's trailing section only when an option is declared.
- **Recording** (cross-lane, Q61): both `ReplayHeader`s carry `options` (compared in `check`);
  the replay files write `[replay.options]` only when an option differs, so every file written
  before reads and writes byte-identically; reading passes the header's pack order as the
  ranking. Scenario files take optional `ranking` and `options` in `[scenario]`;
  `h3-files::load_scenario` takes them out before `h3_pack_battle::parse_scenario` (which refuses
  unknown fields: the battle lane's inbox). `h3-files` compiles the core once from the setup
  (`load_ruleset_setup`, `adventure::load_rules_setup`) and the parts on it with their public
  `parse_*` and `compile(core, …)`; the profile-only `load_ruleset` and `load_rules` stay as
  wrappers. `h3-files` now depends on `h3-pack` and `h3-towns` (`arch.toml`).
- **Callers still compiling with a profile only** (through the `h3-pack-*` adapters): the
  server's new games and replay load (`h3-server` `record.rs`, `game.rs`, `whole.rs`), `h3-cli`'s
  new games and benches, `h3-ffi`'s scenarios, the clients, `h3-harvest`; and test fixtures.
  They play no ranking and no options until their lanes pass a `RulesetSetup` (T6's inboxes).

## T5 — The switches (2026-12-01, `shared/e18-t5`)

- **Done** (a worker sub-agent in two phases, the design note §6): `h3-content`'s `switches.rs`:
  `SwitchRegistry` (a closed list per context, index = position; entries `<context>.<name>` with
  variants by source name, the first the default, each with the quirk flags it subsumes;
  `SWITCH_CONTEXTS` = content, battle, adventure, town, rmg), `CORE_SWITCHES` (context `content`,
  empty). `ContentPack.switches` from `[[switch]]` rows of `core.toml` (`switch`, `variant`,
  optional `toggle`). The core resolves by name: of the enabled packs providing a variant, the
  last in load order whose toggle is on (or that has none) wins, else the default; a toggle must
  be a bool option of the providing pack (T4's registry; its value the setup's choice or the
  default). `Ruleset::switches()` (`ResolvedSwitches`: rows, `variant(key)`,
  `for_registry(&registry) -> SwitchValues` with dense ids and `effective_quirks`); the core
  reads its own quirks through `CORE_SWITCHES` (a no-op while it is empty), `Ruleset::quirks()`
  and the hash keep the profile's bits. Errors: `InvalidSwitchKey`, `SwitchProvidedTwice`,
  `ToggleOutsidePack`, `ToggleNotBool`, `UnknownSwitch`, `UnknownSwitchVariant`. The hash's
  trailing section after the options' only when a variant is provided.
- **Notes:** `for_registry` checks every provision of its prefix, not only the winner's, so a bad
  name behind a toggle that is off is refused too; rows of a context with no registry yet pass
  the core unchecked until its lane adds one. The options now compile right after the profile's
  quirks (before the content), so an option error is reported before a content error.
- **Tests:** editions `base`/`ab`/`sod` (the last loaded wins); `ext-a`/`ext-b` with `hota`/`era`
  decided by the ranking; a subsumed flag reads off under its variant; toggles off leave the
  switch to a lower pack or the default; a toggle must be a bool option of the pack's own; every
  compile error; the hash unchanged without switches; `h3-pack`'s `[[switch]]` with an
  `options.toml`.

## T6 — Closure (2026-12-01, `shared/e18-t5`)

- **ADR-0006 amended** (the setup's ranking, overrides by independent packs, game options,
  switches, always compiled in) and **ADR-0007** (profiles set flags only; a variant subsumes
  flags). ADR-0031's working-detail comment points to the code's docs.
- **The inboxes** (one item per lane): battle (its count rows, `packs/README.md` for the
  ranking, `options.toml` and `[[switch]]`, the scenario's `ranking` and `options` into
  `ScenarioDef`, its profile-only compiles in `h3-cli` and `h3-ffi`, E11's T4 to ADR-0031 point
  4), adventure, town (CT-1 with CT-66 as a `shared/` PR), rmg, ai, server (the protocol's part
  of point 6: the ranking and the options in the manifest and the lobby, `h3-server`'s
  profile-only compiles), hota and wog (E18's block lifted; the wog draft amended by the lane).
  Exit criterion 1's "the wog draft and E11 point to it" is theirs, from these items.
- **The design note** `docs/epics/E18-design.md` is deleted: what was built is in this log and
  the code's docs (`h3_pack::parse_options`, `h3-pack`'s module doc, `h3-content`'s
  `switches.rs`, `options.rs`, `setup.rs`); what is unbuilt (the parts' registries, the editions'
  rows) is in the lanes' items.
- **The process:** T3 and T4 ran in parallel as worker sub-agents against the design note, T5
  stacked on both; each PR squash-merged in turn, the next rebased with `--onto` past the
  squashed commits. Two catches: the clients' lockfile (`h3-files`' new dependencies; CI's
  Clients job) and the parts' adapters compiling the core from a profile only (resolved by
  `h3-files` compiling the core once).
- **Closing checkpoint** (the user, 2026-12-01): E18 closes with this pull request.

