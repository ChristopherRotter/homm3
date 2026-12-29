# ADR (draft): WoG as an extension — the `wog` pack, the ERA profiles, WoG's bugs and state, on ADR-0031's shape

- Status: Proposed (E35 T1e, 2026-11-30; folded into ADR-0031's shape 2026-12-04); to be accepted
  at increment 2's checkpoint (the user, 2026-12-04), E35 exit criterion 2
- Date: 2026-11-30 (folded 2026-12-04)
- Deciders: the user (E35 decisions 1 to 15, WOG-Q1 to WOG-Q4: the review of this draft), the
  wog lane's T1e session; the fold: the 2026-12-04 session (E18's closure, PR #1284's inbox item)

<!-- Over the 80-line aim: it covers what the epic gives T1e that ADR-0031 does not (the pack,
     the profiles, the WoG ledger, the state, the split, the maps, ERM, randomness). E18's
     requirements and the switch table are working detail: survey `docs/rules/surveys/E35-wog.md`
     §5. Points keep their numbers: ADR-0031 and E18's records cite them. -->

## Context

E35 builds In the Wake of Gods truthful to **ERA 2.304 + WoG 3.9.20** as installed (decision 8): a
core of 17 features (three XL: stack experience, Commanders, the new creatures) and 233 WoGify
option numbers (208 WoG rules, 88 on by default), ERA's fixes of SoD's bugs and ERA's changes to
SoD rules (survey §4). The user decided: the scripts ported natively, no ERM (decision 2); ERA's
SoD fixes in ERA profiles (decisions 9, 12); flags for the WoG bugs ERA fixed (decision 13); ERA's
rule changes optional switches that take ERA's or HotA's variant, resolved by the packs'
precedence (decisions 10, 14); the core, then every option (decision 11).

**E18 is done** (2026-12-01, Q61): **ADR-0031** holds the shape every extension shares (what an
extension adds and changes, the packs' ranking, switches with toggles, game options declared in
pack data, counts as parameters, new state through the seams, number-to-key tables, HotA with
WoG). Its points 4 to 6 replace this draft's points 2 to 4 and the registries of point 8; point
5's toggles in profiles fell (Q60 decision 2: profiles set flags only). This draft keeps what is
WoG's own.

## Decision

1. **The `wog` pack** (`packs/wog/`) depends on `sod`; it is harvested from the oracle's tables as
   the game reads them (`ZCrTrait.txt`, not `crtraits.txt`; records end at CRLF), one file per
   context like the other packs (ADR-0006, E08 amendment): WoG's new content (creatures 150 to
   196, artifacts, the Commanders' tables, banks, objects, the experience tables) and its
   overrides of SoD's entities, its options (point 2) and its switch variants (point 3). What only
   WoG has a model for (the Commanders, the stack experience: `h3-wog`'s, point 8) is in the
   context's own file, `wog.toml` (E35 decision 25). Numbers and names only (Q13). Its data compile into the core and the parts of the contexts that read
   them; there is no parallel WoG ruleset. WoG's original numbers (creatures from 150, artifacts
   from 141) are WoG's number-to-key table's, for the harvest and the 0x33 import only (ADR-0031
   point 9); on HotA's content WoG's features are absent until authored data (ADR-0031 point 11,
   increment 14).
2. **WoG's options are ADR-0031's game options** (point 5): declared in `packs/wog/options.toml`
   with the key `option.wog.<name>` (WoG's number beside it in the harvest's table), the kind (on
   and off, one of n, a bounded integer: 5 has four choices, 229 eight), the dialog's single-player
   "On" as the default and the dependencies as `requires` (51 needs 3, 231 needs 900, …). One set
   per game, chosen at setup; a map's ERM cannot set them (point 9). The 18 interface-only options
   are client settings, not options; cheats and ERM's switches are not built.
3. **ERA's rule changes are ADR-0031's switches** (point 4): each an `era` variant provided by the
   `wog` pack behind a toggle of its own (a bool option of `wog`, default on: ERA plays it); a WoG
   option that changes a SoD rule is a `wog` variant behind that option (options 7 and 8 for the
   map dwellings' aspect). A variant that fixes a SoD quirk names the flags it subsumes. The
   switches and their variants: survey §5.2.
4. **Options and switches as ruleset values:** ADR-0031 point 6 (hashed, recorded by key and value
   with the ranking, a base game's ruleset keeping its hash).
5. **Two ERA profiles** (decisions 9, 12), beside `faithful` and `strict-fixed`, in `base` (any
   pack set): **`era-base`**, ERA 2.304 as it plays: each SoD bug ERA fixes off (fixed), the
   bugs it keeps (SoD's, WoG's, its own) on; **`era-fixed`**, `era-base` with ERA's and WoG's own
   bugs (point 6) also off. Every ledger entry gains both defaults (unknown: as `faithful`, until
   read). Where ERA fixes a SoD bug no ledger holds, the owning lane adds a flag (`faithful` on,
   `strict-fixed` and both ERA profiles off) and builds SoD's behaviour behind it; a flag bundling
   several slips (BAT-QUIRK-25) is split where ERA fixes only some. Exploits stay fixed in every
   profile. The profiles set flags only (ADR-0031 point 5); `wog` sets none. **The oracle's
   configuration** for observation: `base` to `wog`, `base:era-base`, ERA's toggles at their
   defaults (on), the options as chosen.
6. **WoG's own bugs get flags** (decision 13, replacing decision 8's "no flag"), in a WoG ledger
   (`docs/rules/quirks-wog.md`, `WOG-QUIRK-<n>`): a bug of 3.58f that ERA fixed is on in
   `faithful` (3.58f's behaviour, read from 3.58f's code and ERA's changelog) and off in both ERA
   profiles; a bug ERA 2.304 still has (WoG's or ERA's, found while building) is on in
   `faithful` and `era-base`, off in `era-fixed`; all are off in `strict-fixed`. Exploits are
   fixed in every profile. The rest of 3.58f's differences stay unbuilt (decision 8).
7. **WoG's state**, in ADR-0031 point 8's shape (through the seams, hashed only when present, no
   new field in the battle's hot loop when off; the bench gate from the first build that touches
   per-stack data or a step):
   - *Stack experience:* an experience count per army stack, in the seam's `ArmyStack` and every
     army of the adventure and town state. `h3-wog` derives ranks, merging and gains from the
     ruleset. The battle receives a stack's rank effects as derived facts in `BattleSetup` (stat
     changes and abilities of the closed primitive set, as `BattleHero` carries the hero's,
     ADR-0013 point 2) and never reads the experience tables; the gain after a battle is the
     orchestrator's, from `BattleOutcome` (ADR-0013 point 5).
   - *Commanders:* state of their hero (class, level, skills, artifacts, alive or dead) in the
     store of heroes; their battle facts derived once and passed in `BattleSetup` as a
     participant of its own (a new `StackOrigin`); `BattleOutcome` reports their fate; hiring
     and revival are the town's.
   - *The rest* (the Emissaries' weekly gains, blessings and curses, left stacks and artifacts as
     map objects made during play, demolished buildings, the towers' weeks) lives in the context
     that owns the thing.
8. **Who builds what.**

   | Part | Lane | Where |
   |---|---|---|
   | The `wog` pack, WoG's harvest | wog | `packs/wog/`, a `wog` module of `h3-harvest` |
   | WoG's own model: ranks, merging, gains; the Commander's classes, skills, levels, battle facts; WoGification's replacement | wog | a new pure crate `h3-wog` (shared layer like `h3-heroes`: used by the adventure, towns and game; never by the battle) |
   | The ERA profiles' columns, the seam's new fields | shared | `h3-content`, `h3-contracts`: a `shared/` pull request in the increment that needs it (3, 4, 5, 7); the registries are E18's, built |
   | The new creatures' and ranks' abilities, the Commander in battle, the battle options | battle | its crates and pack format |
   | Objects, banks, left stacks, Emissaries, the Sphinx, map dwellings, the map options; the 0x33 import; WoGification in the game's build | adventure | `h3-adventure`, `h3-game`, `h3-map` |
   | Demolition, the 8th level, the Commander's hire and revival, the towers' weeks, the town options | town | `h3-towns` |
   | Option 229, ERA's computer fixes | ai | ADR-0030's crates |
   | Options and switches on the wire, the new commands | server | `h3-protocol` |
   | WoG's art and screens, the interface options | client, map-client | `clients/` |
   | ERA's new flags, each switch's variants | each owning lane | its ledger, its rules |

   The split is the user's (decision 15). The wog lane keeps the epic, the survey, the WoG ledger
   and the order; each increment's items go to the lanes' inboxes at its first task (decision 17).
9. **WoG maps.** `h3_map` reads format 0x33 (its layout read at the import's build) through WoG's
   number-to-key table; the map's ERM is dropped with a warning (decision 2); such a map needs
   `wog`. WoGification (option 5, page 3) is a stage after the import and before the game is
   built, drawing from the setup stream.
10. **No ERM, no Lua**: ADR-0006's Tier 4 stays out; each script is native rules behind its option.
11. **Randomness:** WoG's draws use the engine's stream of the drawing context (ADR-0003) at the
    oracle's draw points and counts; WoG's own random stream is not reproduced (`01-vision.md`'s
    non-goal; E14's generator stays the only exception). Where WoG only worked around SoD's executable, its
    content comes in the natural way instead (E35 decision 24): its artifacts are in the regular draws.
12. **Sources** (decision 7): done, ADR-0009 amendment 4 (2026-11-30). WoG's rules cite the build
    (ERA 2.304 + WoG 3.9.20) in their sources.
13. **The vision:** done, `01-vision.md` (WoG and HotA after the base game, on E18's shape).

## Consequences

- Shared changes, done: ADR-0031 and E18's core (the ranking, the options, the switches; ADR-0006
  and ADR-0007 amended), ADR-0009 amendment 4, the vision. Still to come, each in the increment
  that needs it: `lanes.toml` (`packs/wog/`, `h3-wog`, the harvest module, the WoG ledger and
  catalog; T2a), the rule context `wog` (T2a), `arch.toml` (`h3-wog`, a forbidden edge from
  `h3-battle`; increment 4), the two ERA columns (increment 3), the seam's fields (increments 4,
  5, 7), the replay header's and the wire's part for WoG's state.
- Every lane gets WoG work in its inbox; a WoG rule is tested with and without `wog` and under each
  option it depends on; a switch under each variant. Rule ids stay per context (`BAT-`, `ADV-`, …);
  `h3-wog`'s own in `wog.toml` (`WOG-<AREA>-<NNN>`).
- The ledgers gain two columns; ERA's new flags put SoD bugs into `faithful` that the engine does
  not yet reproduce, found while building the ERA profiles. WoG's flags make 3.58f's bugs work to
  read and build (decision 13), one per bug ERA fixed.

## Alternatives considered

- An ERM interpreter: decision 2. Options, switches and their alternatives: ADR-0031's.
- One ERA profile: ERA's own bugs, once found, need a choice (decision 12). The profiles in
  `wog`: unusable without it. Fixing ERA's SoD fixes whenever `wog` is on: the user chose
  profiles. ERA's fixes of WoG's bugs without flags (decision 8's first reading): no way to
  replay 3.58f's bug (decision 13).
- Experience in a side table outside the armies: every army operation must keep it in step.
- All of WoG in its own crates with hooks into every context: a plugin system ADR-0006 does not
  have. All of WoG by the owning lanes (HotA's way): WoG's own model (ranks, Commanders,
  WoGification) has no home in SoD's contexts.
