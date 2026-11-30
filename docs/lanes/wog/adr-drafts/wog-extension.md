# ADR (draft): WoG as an extension — the `wog` pack, game options, rule switches, the ERA profile, WoG's state

- Status: Proposed (E35 T1e, 2026-11-30); accepted within E18's shape (E35 exit criterion 2)
- Date: 2026-11-30
- Deciders: the user (E35 decisions 1 to 11, WOG-Q1 to WOG-Q3; the review of this draft), the wog
  lane's T1e session

<!-- Longer than the 80-line aim: it covers the scope the epic gives T1e (pack, options, hashes,
     state, seams, import, ERM, sources, vision, profile, switches). E18's requirements and the
     switch table are working detail: survey `docs/rules/surveys/E35-wog.md` §5. -->

## Context

E35 builds In the Wake of Gods truthful to **ERA 2.304 + WoG 3.9.20** as installed (decision 8): a
core of 17 features (three XL: stack experience, Commanders, the new creatures) and 233 WoGify
option numbers (208 WoG rules, 88 on by default), ERA's fixes of SoD's bugs and ERA's changes to
SoD rules (survey §4). The user decided: the scripts ported natively, no ERM (decision 2); ERA's
SoD fixes an ERA profile not tied to `wog` (decision 9); ERA's rule changes optional switches that
take ERA's or HotA's variant (decision 10); the core, then every option (decision 11). E18 (the
extension shape for HotA and WoG) is not refined: this draft states WoG's side and what it needs
from E18; where E18 decides otherwise, E18 wins and this draft is amended.

## Decision

1. **The `wog` pack** (`packs/wog/`) depends on `sod`; it is harvested from the oracle's tables as
   the game reads them (`ZCrTrait.txt`, not `crtraits.txt`; records end at CRLF), one file per
   context like the other packs (ADR-0006, E08 amendment): WoG's new content (creatures 150 to
   196, artifacts, the Commanders' tables, banks, objects, the experience tables) and its
   overrides of SoD's entities. Numbers and names only (Q13). Its data compile into the core and
   the parts of the contexts that read them; there is no parallel WoG ruleset.
2. **WoG's options are game options**: a closed, typed registry (on/off, one of n, a bounded
   integer), each option with our key (`option.wog.<name>`, WoG's number beside), its declaring
   pack, its default (the dialog's single-player "On") and its dependencies (51 needs 3, 231
   needs 900, …). **One set per game**, chosen at the game's setup by its creator (WoG keeps one
   array per game; a map's ERM cannot set them, point 9). An unknown option, one of a pack not
   enabled, a value out of range or a broken dependency is a setup error. The 18 interface-only
   options are client settings, not options; cheats and ERM's switches are not built.
3. **Rule switches** (decision 10): a closed registry of SoD rules another edition changes; each
   switch has variants named by their source (`sod`, `hota`, `era`; `wog` where a WoG option
   changes the same rule, as options 7 and 8 do the map dwellings), default `sod`. An edition's
   pack sets its switches' default (`hota` → `hota`: the edition follows the packs, E11
   decision 4); the game's setup may choose any variant in any game (the user's "plug either
   in"). A switch acts in code (the rule reads the value) or in data (an override gated by the
   variant, as ADR-0007's content flags). Where a variant fixes a SoD quirk (HotA's luck without
   a hero, Q-0003), the flag is read under `sod` only; each switch names the flags it subsumes.
4. **Options and switches are ruleset values**: compiled into the core ruleset as dense values,
   read by rules at the decision point by handle, never by name; covered by the ruleset hash,
   encoded so that a ruleset without options and with every switch on `sod` keeps its hash;
   recorded by key and value in the replay header and the server's game manifest, keeping the
   base game's recorded replays valid.
5. **The ERA profile `base:era`** (decision 9), beside `faithful` and `strict-fixed`, in any game
   with or without `wog`: `faithful`'s flags with each SoD bug ERA 2.304 fixes turned off. Every
   ledger entry gains an `era` default (unknown: SoD's, until read). Where ERA fixes a SoD bug no
   ledger holds, the owning lane adds a flag (`faithful` on, `strict-fixed` off, `era` off) and
   builds SoD's behaviour behind it; a flag bundling several slips (BAT-QUIRK-25) is split where
   ERA fixes only some. Exploits stay fixed in every profile. `era` sets flags only; `wog` sets
   none. **The oracle's configuration** for observation: `base` to `wog`, `base:era`, ERA's
   switches on `era`, the options as chosen.
6. **ERA's fixes of WoG's own bugs are the oracle's behaviour**: no flag; 3.58f's bugs are not
   built (decision 8's reading).
7. **WoG's state.**
   - *Stack experience:* an experience count per army stack, in the seam's `ArmyStack`
     (`h3-contracts`) and every army of the adventure and town state. WoG's code derives ranks,
     merging and gains from the ruleset. The battle receives a stack's rank effects as derived
     facts in `BattleSetup` (stat changes and abilities of the closed primitive set, as
     `BattleHero` carries the hero's, ADR-0013 point 2) and never reads the experience tables;
     the gain after a battle is the orchestrator's, from `BattleOutcome` (ADR-0013 point 5).
   - *Commanders:* state of their hero (class, level, skills, artifacts, alive or dead) in the
     store of heroes; their battle facts derived once and passed in `BattleSetup` as a
     participant of its own (a new `StackOrigin`); `BattleOutcome` reports their fate; hiring
     and revival are the town's.
   - *The rest* (the Emissaries' weekly gains, blessings and curses, left stacks and artifacts as
     map objects made during play, demolished buildings, the towers' weeks) lives in the context
     that owns the thing.
   - *Cost when off:* no new per-stack field in the battle's hot loop; WoG's state is hashed only
     when its option is on, so games without `wog` keep their state hashes and replays (exit
     criterion 4); the bench gate from the first build that touches per-stack data or a step.
8. **Who builds what.**

   | Part | Lane | Where |
   |---|---|---|
   | The `wog` pack, WoG's harvest | wog | `packs/wog/`, a `wog` module of `h3-harvest` |
   | WoG's own model: ranks, merging, gains; the Commander's classes, skills, levels, battle facts; WoGification's replacement | wog | a new pure crate `h3-wog` (shared layer like `h3-heroes`: used by the adventure, towns and game; never by the battle) |
   | The registries (options, switches), the `era` column, the seam's new fields | shared | `h3-content`, `h3-contracts` (E18's shared changes) |
   | The new creatures' and ranks' abilities, the Commander in battle, the battle options | battle | its crates and pack format |
   | Objects, banks, left stacks, Emissaries, the Sphinx, map dwellings, the map options; the 0x33 import; WoGification in the game's build | adventure | `h3-adventure`, `h3-game`, `h3-map` |
   | Demolition, the 8th level, the Commander's hire and revival, the towers' weeks, the town options | town | `h3-towns` |
   | Option 229, ERA's computer fixes | ai | ADR-0030's crates |
   | Options and switches on the wire, the new commands | server | `h3-protocol` |
   | WoG's art and screens, the interface options | client, map-client | `clients/` |
   | ERA's new flags | each owning lane | its ledger |

   The wog lane keeps the epic, the survey and the order (T1f cuts each lane's inbox items).
9. **WoG maps.** `h3_map` reads format 0x33 (its layout read at the import's build); the map's ERM
   is dropped with a warning (decision 2); such a map needs `wog`. WoGification (option 5, page 3)
   is a stage after the import and before the game is built, drawing from the setup stream.
10. **No ERM, no Lua**: ADR-0006's Tier 4 stays out; each script is native rules behind its option.
11. **Randomness:** WoG's draws use the engine's stream of the drawing context (ADR-0003) at the
    oracle's draw points and counts; WoG's own random stream is not reproduced (`01-vision.md`'s
    non-goal; E14's generator stays the only exception).
12. **Sources** (decision 7), carried into **ADR-0009 as amendment 4**: WoG's and ERA's sources,
    scripts, binaries and package are read for facts only, as `Heroes3.exe` (amendment 3):
    findings in our own words, addresses and names as pointers, none of their code copied,
    translated or ported; the package's MIT notice is not taken to cover the works bundled in it.
    WoG's rules cite the build (ERA 2.304 + WoG 3.9.20) in their sources.
13. **The vision:** `01-vision.md`'s non-goal "Fan-made extensions (WoG, HotA)" becomes a goal
    after the base game, on E18's shape (E34, E35).

## Consequences

- Shared changes before WoG's building: the registries and the `era` column (amending ADR-0006's
  Tier 2 and ADR-0007's profiles), the seam's fields (ADR-0013, ADR-0018 point 5's trap), the
  replay header, `lanes.toml` (`packs/wog/`, `h3-wog`, the harvest module), `arch.toml` (`h3-wog`,
  a forbidden edge from `h3-battle`), ADR-0009 amendment 4, the vision.
- Every lane gets WoG work in its inbox; a WoG rule is tested with and without `wog` and under each
  option it depends on; a switch under each variant. Rule ids stay per context (`BAT-`, `ADV-`, …).
- About 210 options in one registry: its home must let the wog lane add one without a shared
  pull request each (E18's call, survey §5).
- The ledgers gain a column; ERA's new flags put SoD bugs into `faithful` that the engine does not
  yet reproduce, found while building the `era` profile.

## Alternatives considered

- Options as quirk flags: booleans only, and fixes mixed with features. Options read by name at
  run time: the hot path and typos. An ERM interpreter: decision 2.
- A boolean per extension for each switch: HotA and ERA collide on the same rule (decision 10).
  Switches set by the packs only: no choice for ERA's (decision 10's "optional").
- The profile as `wog:era`: tied to `wog` (decision 9). Fixing ERA's SoD fixes whenever `wog` is
  on: the user's answer chose the profile.
- Experience in a side table outside the armies: every army operation must keep it in step.
- All of WoG in its own crates with hooks into every context: a plugin system ADR-0006 does not
  have. All of WoG by the owning lanes (HotA's way): WoG's own model (ranks, Commanders,
  WoGification) has no home in SoD's contexts.
