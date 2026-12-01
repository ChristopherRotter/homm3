# ADR-0031: The extension shape — what an extension adds and changes, the packs' ranking, switches, game options

- Status: Accepted (the user, 2026-12-01, Q61: as drafted, with the agent defaults of points 5, 6
  and 10 and the audit's proposals in points 7 and 9)
- Date: 2026-12-01
- Deciders: the user (Q60, E18 decisions 1 to 7; Q61), the E18 T2 session

<!-- Longer than the 80-line aim: the epic's scope names eleven points. Working detail: the
     counts audit's rows in the survey `docs/rules/surveys/E18-extensions.md`; the pack syntax of
     options and switch rows in `h3-pack`'s docs (`parse_options`, the module doc), the switches'
     and the hash sections' working detail in `h3-content` (`switches.rs`, `options.rs`,
     `Ruleset::hash_into`); E18's log. -->

## Context

HotA 1.8.1 (E34) and WoG as ERA 2.304 plays it (E35) come after the base game as packs on `sod`,
each truthful to its original alone, and playable **together** (HTA-Q2, Q60), a game with no
original. E11's edition differences (RoE, AB, SoD) need the same mechanism (Q60 decision 3). Both
surveys list what they need (E34 §6 items (1) to (8), E35 §5 W1 to W19); E18 T1's counts audit
lists what in the crates stops them. ADR-0006 knows only overrides inside a dependency closure,
a load order tied by pack id and Tier-2 parameters; ADR-0007 knows only quirk flags.

## Decision

1. **An extension is a pack** (or a family of packs) in ADR-0006's dependency graph. It may
   **add** content (Tier 1, keyed `pack:name`), counts (point 7), Tier-3 primitives (new variants
   of the owning context's closed sets, added by the owning lane; point 10), game options
   (point 5), switch variants (point 4) and state through the seams (point 8). It may **change**
   content only by overrides (point 3) and rules only by switches (point 4). Nothing else: no
   Tier 4, no ERM, no Lua (E35 decision 2).
2. **The packs' ranking.** The load order stays a topological order of the enabled packs. Between
   two packs that do not depend on each other, the **setup's ranking** decides (a list of pack
   ids, the later applied last), recorded with the game; packs it leaves out keep ADR-0006's
   tie-break by pack id, so an empty ranking is today's order. A ranking that names a pack not
   enabled, names one twice or contradicts the dependencies is a setup error.
3. **Overrides by independent packs.** A pack still overrides only entities of its dependency
   closure. Two packs that override the same entity both apply, in load order, **field by
   field**: a field set by both takes the later pack's value; a list field is one field. The
   compile lists the fields two enabled packs both set (the combination's overlaps), for the
   tests and the docs.
4. **Switches.** A *switch* is an aspect of a rule that an edition or extension changes, in a
   closed registry per context in code (index = position, never reordered, like the quirk
   registry); each has **variants** named by their source (`base`, `ab`, `sod`, `hota`, `era`,
   `wog`, …), each a code path. A pack *provides* a variant of a switch in its data, optionally
   behind a **toggle** (a boolean game option of that pack, point 5; default: what the pack's
   original plays). **Resolution:** of the enabled packs providing a variant, the last in load
   order whose toggle is on wins; else the switch's default (the engine's plain rule). The resolved variants are
   compiled into the owning context's ruleset part as dense values; a rule reads its switch by
   handle at the decision point. **A variant may subsume quirk flags:** it names the flags it
   makes meaningless, which are then read only under the variants that have the bug (HotA's
   luck without a hero, Q-0003). A SoD rule that HotA and ERA both change is one switch with a
   variant each (E35 decision 10). **Editions are switches too:** E11's differences have the
   variants `base`, `ab`, `sod`, provided by those packs without toggles (the edition follows the
   packs, E11 decision 4); E11's T4 ADR draft folds into this point.
5. **Game options.** A closed, typed registry declared in **pack data** (a pack's options file:
   key `option.<pack>.<name>`, kind — on/off, one of n named choices, a bounded integer —,
   default, dependencies on other options' values), so a lane adds one without a shared pull
   request. **One set per game, chosen at setup** by the game's creator; the setup refuses an
   unknown option, one of a pack not enabled, a value out of range and a broken dependency.
   Compiled into the core ruleset as dense values; a rule binds an option by key once, at its
   ruleset part's compile, and reads it by handle; an option of a pack not enabled reads as its
   rule's absence. A switch's toggle is an option (point 4).
   **Profiles stay about bugs** (ADR-0007): they set quirk flags only, never options or toggles.
6. **Ranking, options and resolved switches are ruleset values:** in the ruleset hash, the replay
   header and the server's manifest, encoded so that a ruleset with no extension, no options and
   every switch at its default keeps today's hash; a replay header records the ranking and
   only the options that differ from their defaults (about 210 options in a WoG game). The
   protocol's part is the server lane's.
7. **Counts are data or ruleset parameters** (ADR-0006's guardrails, restated with both
   surveys): towns (9 → 12), creatures (to 200 original numbers), **creature levels (7 → 8)**,
   heroes (156 → 215), classes (18 → 24), specialty kinds, artifacts (to 171), secondary skills
   (28 → 30), terrains (10 → 12), spells (to 82), war machines (4 → 5), map sides (to 252), banks,
   object classes, battlefields, vehicles. No fixed array, bit set, closed enum, validation bound
   or encoding size may be bounded by SoD's count. Where performance needs a fixed capacity (a
   `Copy` type, a bit set), it is an **engine capacity** with room for the known extensions, and
   a pack that exceeds it is a compile error, never a silent truncation. A count that grows keeps
   SoD's hashes: a list whose length the ruleset fixes is hashed without a length.
   - **A town's dwellings are lines and steps:** a line is a creature and its upgrades (its level
     the creature's, several lines a level), a step its place in the line; dwellings, hordes,
     counts, the wire and the encodings address (line, step), never (level, upgraded); the town
     part's line and step counts come from the enabled records (7 × 2 under SoD).
   - **Ports of one original** (the harvest of SoD's tables, the ported map generator, the
     computer player, SoD's map writer, the measuring tools) keep that original's tables; an
     extension's original gets its own reader, tables or port. A port keys its tables by content
     key, never by a handle's position, and refuses content it has no row for (or gives it a
     documented default) instead of misreading it.
   - The audit's findings (`docs/rules/surveys/E18-extensions.md`, 118 rows) go to the owning
     lanes' inboxes at T6 and are fixed with their current work (Q60 decision 4).
8. **New state goes through the seams, in the context that owns the thing** (W6, W7, W9):
   per-stack state (stack experience) in the seam's `ArmyStack` and every army of the
   adventure and town; a side's second participant (the Commander) as a participant of its own
   in `BattleSetup` and `BattleOutcome` with a `StackOrigin` of its own, its facts derived
   outside the battle; map objects made during play (handles appended, never reused) and town
   buildings removed (a built set that may shrink). Shaped here, built by their epics (E35's
   increments). Such state is hashed only when present, so games without the extension keep
   their state hashes and replays; no new field in the battle's hot loop when it is off.
9. **Original numbers are the import's and the harvest's only** (W18): one number-to-key table
   per edition and map format (SoD's for 0x0E, 0x15, 0x1C; HotA's for 0x20 by sub-version;
   WoG's for 0x33), carried by the pack that owns the format; a map format is a code and a
   sub-version, each with its layout. A map needs the packs its format's table names; an
   unknown object class or format is refused, never skipped.
10. **Always compiled in:** an extension's primitives, switch variants and rules are in the one
    binary, inert unless a pack's data uses them; no Cargo feature per extension (replaces
    ADR-0006's "Cargo features/registration"). "Off costs nothing" (W15) is met by data and
    checked by the bench gate and unchanged hashes.
11. **The combination** (HotA with WoG, Q60 decision 1): both packs on `sod`, ranked by the setup;
    their overlaps resolved by points 3 and 4. WoG's features apply where WoG's tables have rows;
    on HotA's content (Cove, Factory, Bulwark, HotA's 50 creatures and its objects) they are
    absent, until authored data, labelled with a source kind of its own, fills them (E35
    increment 14). No generic fallback rule.

## Consequences

- Amends ADR-0006 (the load order's tie-break, overrides by independent packs, options beside
  Tier 2, compiled in without features) and ADR-0007 (profiles set flags only; a switch's variant
  subsumes flags). The wog draft's points 3, 4 and the registries of point 8 are replaced by
  points 4 to 6 here; its point 5's "the toggles of point 3" falls (decision 2); E11's T4 is
  point 4's edition variants.
- Shared work (E18 T3 to T5): the ranking, the options' registry, the switches' registry and
  resolution, on synthetic packs (`ext-a`, `ext-b`), the base game's hashes unchanged. The
  owning lanes build each switch's variants with its rule, each primitive with its content, and
  the counts audit's fixes from their inboxes.
- Every rule an extension changes is tested under each variant; every option under its values;
  the combination's overlaps are listed by the compile and tested.

## Alternatives considered

- A boolean per extension for each changed rule: HotA and ERA collide on the same rule (E35
  decision 10). A free choice of any variant at setup: the user chose the packs' precedence with
  toggles (E35 decision 14).
- Toggles in profiles: mixes features with bugs (Q60 decision 2). Options read by name at run
  time: the hot path and typos. Options declared in code: a shared pull request for each of
  WoG's ~210.
- A Cargo feature per extension: a test matrix per feature set for a gain the data already gives.
- A generic fallback for WoG's features on HotA's content (by level, by town alignment): no
  original plays it (Q60 decision 1).
- One global number-to-key table: HotA and WoG claim the same numbers from 141 and 150.
