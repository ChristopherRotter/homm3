# E35 — In the Wake of Gods (WoG)

Status: **refined** 2026-11-30 (WOG-Q1); increment 1 closed 2026-12-01 at T1f (WOG-Q5: the
oracle ERA 2.304, the ADR draft reviewed, the building cut); increment 2 refined, 3 to 14 cut;
E18's shape (ADR-0031) folded in 2026-12-04; increment 2 started 2026-12-04 with T2a (WOG-Q6),
T2b and WoG's content (T2c1 to T2c5: creatures, artifacts, Commanders, stack experience,
the map) done 2026-12-29 · Lane: **wog** (code
`WOG`, opened at this refinement) · Builds on: the `sod` pack and every lane's rules; E12 (map
objects) for WoG's objects; **E18** (the extension shape for HotA and WoG, HTA-Q1): this epic's
survey writes WoG's requirements for it, as E34's writes HotA's, and the building rests on it

## Goal

A game can be played with WoG's rules and content, truthful to one pinned WoG build, as a pack
set on top of `base` + `ab` + `sod`: WoG's core (Commanders, stack experience, the new creatures,
artifacts, heroes' specialties and objects) and its optional WoGify scripts, the scripts ported
natively as ruleset options rather than interpreted. Which WoG build is the oracle, and which
fixes count as WoG, is settled by increment 1's survey, not assumed.

## What the first look found

Moved to `E35-archive.md` at T1f (the refinement's first look at the user's installation); the
survey's §1 has it in full.

## Decisions at the refinement (the user, 2026-11-30, WOG-Q1)

1. **The oracle is settled by a survey, not now.** Increment 1 compares classic **WoG 3.58f**
   with the installed **ERA 2.304 + WoG 3.9.20** and the user chooses at its checkpoint (one of
   them, or one pinned with the other's differences as a profile). Whatever is chosen is pinned
   by hashes; ERA's later releases are not followed.
2. **The WoGify scripts are ported natively** as ruleset options, each a rule with an id, a
   source and a test. **No ERM interpreter**: ADR-0006's Tier 4 stays out. A map's own ERM
   scripts do not run; such a map imports without them, with a warning.
3. **The mod set leans to WoG core + WoG Scripts + ERA's fixes**, settled at the same
   checkpoint as decision 1 (each fix classified like the quirks ledger: a slip `faithful`
   keeps, a `fixed` profile, or an exploit always fixed). The bundled HotA objects and the
   community mods are out.
4. **A lane of its own**, `wog` (code `WOG`), opened now for the reading; increment 1 writes
   only new files (no rule code). The building waits for the base game's epics the features
   rest on (E10, E12) and for E18's shape; its split between the wog lane's own crates and the
   owning lanes' queues is the ADR draft's (T1e).
5. **A checkpoint with the user per increment** (the domain lanes' way), and inside increment 1
   at T1b (sourcing), T1d (the survey: decisions 1 and 3) and T1e (the ADR).
6. **The installations are read-only** (AGENTS.md, extended to every folder the user connects:
   `HoMM 3 WoG`, `HoMM 3 SoD`, `HoMM 3 HotA`, `HoMM 3 Complete`). What is needed is copied
   into `original-data/wog/` (gitignored); nothing original is committed (ADR-0009). WoG's
   harvested gameplay data and names go into a `wog` pack (Q13's rule).

**Decision at T1b** (the user, 2026-11-30, WOG-Q2):

7. **WoG's and ERA's sources are read for facts only**, as `Heroes3.exe` is (ADR-0009
   amendment 3): the released WoG source (`GrayFace/wog`, 3.59 alpha), ERA's engine
   (`ethernidee/era`, `vfs`, `b2`), the ERM scripts and the ERA package
   (`ERA-Projects/era-project-eng`, MIT, "Copyright (c) 2023 ERA-Projects", binaries only) are
   read for insight; what is committed is findings in our own words and numbers, with addresses,
   file and function names as pointers; no code of theirs is copied, translated or ported. The
   two source repositories carry no licence; the package's MIT notice is not taken to cover the
   WoG team's, Berserker's or 3DO's work bundled in it. T1e's ADR draft carries the rule into
   ADR-0009. Decision 1 stands: 3.58f is sourced (the user provides its installer).

**Decisions at T1d** (the user, 2026-11-30, WOG-Q3; the survey's §4):

8. **The oracle is ERA 2.304 + WoG 3.9.20 as installed**, pinned by the catalogue's hashes
   (survey §1, `E35-wog-era-2.304-files.tsv`). 3.58f's differences stay recorded in the survey
   (§3, §4.4), not built; its 17 options of its own are not built. Observation runs in a copy of
   the installation with the mod list cut to WoG, WoG Scripts and Era Erm Framework (decision 6).
   ERA's fixes of WoG's own bugs are therefore simply the oracle's behaviour (no flag; agent's
   reading, to confirm at T1e). *T1e: replaced by decision 13 (flags).*
9. **ERA's fixes of SoD's own bugs are an ERA profile** (the user's own answer, over "fixed
   whenever WoG is on", keeping SoD's profiles, and a flag per fix): a named profile that, when
   chosen, sets each SoD bug ERA fixes to fixed, through the base game's quirk flags (new flags
   where the ledgers hold none; survey §4.3's first three groups). `faithful` and `strict-fixed`
   keep their meaning with or without `wog`; the `wog` pack switches no flag by itself.
10. **ERA's rule changes shipped as fixes are optional switches** (the user's own answer, over
    rules always on with `wog` and leaving them out): luck, the starting armies, the towns' first
    dwellings, the computer's spoils, poison and Dispel, Shackles of War and the rest of §4.3's
    fifth group. They will overlap or collide with HotA's changes to the same SoD rules, so a
    switch is built so that **either ERA's or HotA's behaviour can be plugged in** (a value per
    variant, not a WoG-only boolean): a requirement for E18's shape, handed over at T1e beside
    E34's.
11. **The build: the core, then every WoGify option**: the pack and the options registry; stack
    experience; Commanders; the new creatures with the 8th level and their dwellings; the
    artifacts, banks and objects (after E12); then the options by lane, the 88 on by default
    first. The 18 interface-only options go to the clients' queues; exploits are always fixed;
    interface, crashes, ERM and ERA's platform stay out (§4.3).

**Decisions at T1e** (the user, 2026-11-30, WOG-Q4; the review of the ADR draft
`docs/lanes/wog/adr-drafts/wog-extension.md` and the survey's §5):

12. **Two ERA profiles** (the user's own answer, refining decision 9): **`era-base`** fixes the SoD
    bugs ERA fixes and keeps the bugs ERA 2.304 has (SoD's, WoG's, its own); **`era-fixed`** also
    fixes ERA's and WoG's own bugs as they are found. Both in `base` beside `faithful` and
    `strict-fixed` (the session's placement: any pack set).
13. **ERA's fixes of WoG's own bugs get flags** (over the oracle without a flag, recommended), in a
    WoG ledger (`WOG-QUIRK-<n>`): `faithful` replays 3.58f's bug, both ERA profiles have ERA's fix,
    `strict-fixed` fixes it; exploits fixed in every profile. Replaces decision 8's last sentence.
14. **The switches' mechanism is E18's** (the user leans to the edition's default with a choice
    at setup) and the user's model is **the packs' precedence**: when two packs change the same
    game aspect, the last applied wins; the user ranks WoG and HotA; a higher pack's variant
    behind a toggle that is off in the profile yields to the lower pack's (then SoD's). Handed to
    E18 (survey §5.1 W4, W16) and the hota lane's inbox. *E18 (ADR-0031 point 4, Q60 decision
    2): the user's model as stated, its toggles game options chosen at setup, never profile
    values.*
15. **The split** (recommended): the wog lane builds `packs/wog/`, WoG's harvest (a `wog` module
    of `h3-harvest`) and a pure crate `h3-wog` (ranks, merging, gains, the Commander's model,
    WoGification; the shared layer like `h3-heroes`, never used by the battle); the owning lanes
    build their rules from their inboxes; the shared parts (registries, seam fields) are E18's.
    The session's proposals of the refinement (the pack, options as a closed registry, the new
    state with the bench gate, the vision's amendment, E18's shape) are in the ADR draft.

**Decisions at T1f** (the user, 2026-12-01, WOG-Q5; the cut, "How the building is cut" below):

16. **The building is cut by feature** in decision 11's order, with **ERA's layer right after the
    pack** (increment 3; recommended, over after the core and last): ERA's SoD rules (luck alone
    changes every battle the oracle plays) exist before WoG's features are compared with ERA, and
    the switches are built beside HotA's.
17. **The lanes' items go out per increment**, at its first task (recommended, E34's way; over
    every lane's items now, marked blocked): lane queues are read at every start. **The SoD bugs
    ERA fixes that no ledger holds go now** (survey §5.3, "New flags") to the battle, adventure,
    rmg and ai lanes as checks for `faithful`: they concern SoD alone.
18. **Decision 13's defaults confirmed** (T1e's reading of "Flags, era on"): `faithful` replays
    3.58f's bug, both ERA profiles have ERA's fix, `strict-fixed` fixes it.
19. **The later layers are in the cut** (all three chosen): the computer player in WoG games (11),
    the generator (13) and WoG with HotA (14), each scoped at its start.

**Decisions at E18's fold and T2a2** (the user, 2026-12-04, WOG-Q6, WOG-Q7; E18 done, ADR-0031):

20. **T2a is released** (recommended, over keeping it blocked and over all of T2a in one session),
    cut in two: **T2a1** the shared pull request (`lanes.toml`'s paths, the rule context `wog`),
    then **T2a2** the readers. Decision 4 still holds for T2b onwards.
21. **The ADR draft stays Proposed** (recommended, over accepting it now as an ADR), slimmed to
    WoG's own points on ADR-0031's shape; accepted at increment 2's checkpoint.
22. **T2a2's wiring is cross-lane** (the user, 2026-12-04, WOG-Q7; recommended, over the battle
    lane wiring it): `h3-harvest`'s `lib.rs` declares the `wog` module and its `original_data`
    example runs the WoG check, both in the wog lane's pull request labelled `cross-lane`.

**At T2b** (2026-12-28; the user: "resume work on E35"):

23. **T2b onwards is released:** the epics decision 4 names are done (E10, E12, E18; also E14, E27
    and E31). Of the counts' fixes a `wog` pack meets, the core's, the battle's and the town's are done;
    the adventure's by creature level are not needed (no creature of WoG's is of level 8: survey §5.4),
    its import's tables are increment 8's. *Agent's reading, to confirm at the checkpoint.*

**At T2c2** (the user, 2026-12-29, WOG-Q9):

24. **WoG's artifacts are in the regular random draws** (the user's own answer, over a list that keeps them
    out as ERA's draw does): WoG left SoD's draw alone and swaps its artifacts in by WoGify because that
    was easier than changing the executable. "We are not bound to those constraints", so **WoG's content
    comes in the most seamless, natural way**. A deliberate difference from the oracle. What it needs is
    the agent's, to confirm at the checkpoint: the Commanders' artifacts are minor ones and Slava's Ring a
    major one, as WoGify makes them (the table has relics), at 5 000 gold, a third of the Battle Academy's
    price; the four that WoG prices nowhere cost the middle of SoD's class (survey §5.5). Whether the
    creatures and WoGify's own swaps follow: WOG-Q10 (the creatures do: decision 27).

**At T2c3** (the user, 2026-12-29):

25. **The harvest writes a third file, `wog.toml`:** the data of WoG's own context (the Commanders, the stack
    experience), one file per context as ADR-0006 has it; what reads it comes with increments 4 and 5. *The
    file and its shape are the agent's, to confirm at the checkpoint.* `h3-harvest`'s `main.rs` writes whatever
    files the pack returns, and `packs/README.md` names them: `cross-lane` (the user; recommended, over an
    example of the wog lane's own).

**At T2c5** (2026-12-29):

26. **WoG's map content is in `adventure.toml` as object types**, as E34's is: an object whose visit is not
    built is there as it is without its option. `wog.toml` has what the adventure part has no term for. *The
    agent's, to confirm at the checkpoint, with a correction of the plan:* a town has **no dwelling of
    the 8th level**; its upgraded dwelling of level 7 offers the creature that the player's dwellings on
    the map give each week (survey §5.8), so increment 6 builds that and appends no line to a town.

**After T2c5** (the user, 2026-12-29, WOG-Q10's first half):

27. **WoG's creatures are in the regular random draws too**, the random monsters' and the Refugee Camps', by
    decision 24's principle: ERA's draw leaves them out because WoG did not change it, and WoGify swaps them in. A
    deliberate difference from the oracle. WoGify's option 139 then decides whether they are in the pool (built at
    increment 8), in place of its swap. SoD's own list of six creatures never drawn stays.

## Scope

- Sourcing and cataloguing the WoG builds (ERA 2.304 as installed; WoG 3.58f from the user's
  media or the official release).
- A diff between them: text tables field by field, scripts script by script, code by
  function where the executables allow it.
- A survey of every WoG feature (core and each WoGify option): what it changes, which lane's
  rules, its sources, its differences between the two builds, a size estimate; each ERA fix
  classified.
- An ADR draft: WoG as packs and options, its new state, its seams with each lane, ERM's
  exclusion, WoG's requirements for E18.
- Then, cut at T1f (increments 2 to 14 below): the `wog` pack and the options; ERA's layer;
  stack experience; Commanders; the new creatures; the artifacts and the town's core; the objects
  and WoGification (after E12); the WoGify options in two batches; the computer player, the
  clients, the generator and WoG with HotA.

**Non-goals:** an ERM interpreter or Lua; maps' own ERM scripts; ERA's platform (mod manager,
plugin API, its UI framework); HotA content (E34); the community mods; ERA 3.0
and later; WoG campaigns (E20's, if ever); WoG's map editor; HD Mod features (E29); training the
AI on WoG (a later AI epic, after the pack set exists).

## Closed increments

Scope, tasks and exit verbatim in `E35-archive.md`; each task's record in `E35-log.md`.

| Increment | Closed | What it gave |
|---|---|---|
| 1 — The reading, the oracle, the survey | 2026-12-01 (T1f, WOG-Q5) | ERA 2.304 and 3.58f catalogued and diffed, the survey (17 core entries, 233 options, ERA's fixes), the oracle and the mod set (decisions 8 to 11), the ADR draft (decisions 12 to 15), the cut (decisions 16 to 19) |

## How the building is cut (T1f)

By feature, in decision 11's order (decisions 16, 19): the pack and the options (2), ERA's layer
(3), the core (4 to 8), the options (9, 10), then the layers that wait for other epics (11 to 14).
Each increment names its owners (decision 15: the wog lane its pack, harvest and `h3-wog`; the
owning lanes their rules), the options it builds (the survey's numbers, §4.2; every one of the 233
placed once: 213 rule options, 18 interface options to the clients, 2 out), its rules' homes, its
ledger entries and its exit. **For every increment:**

- **E18 is done** (2026-12-01, ADR-0031; folded 2026-12-04): survey §5.1's requirements are
  ADR-0031's points (W1 counts point 7, W3 options point 5, W4 and W16 switches and the ranking
  points 2 and 4, W5 profiles set flags only point 5, W6, W7 and W9 the new state point 8, W8,
  W13 and W18 maps and numbers point 9, W15 off costs nothing points 6, 8 and 10, W19 point 11;
  W2, W10, W11 and W14 the owning lanes' primitives and switch variants, points 1, 4 and 10; W12
  the server's, W17 the clients'). The registries are built; the seam's new state and the ERA
  columns are built by the increment that needs them, through a `shared/` pull request. **Each
  increment waits for** the base game's epics it names (decision 4) and for the counts audit's
  fixes its content meets (the owning lanes' `CT-` rows, `docs/rules/surveys/E18-extensions.md`
  §2; levels 1 to 8 meet CT-1 and the town's and battle's rows).
- **Tests:** each WoG rule with and without `wog`, with its option on and off and under the
  options it depends on; each switch under each variant; SoD's replays and hashes unchanged (exit
  criterion 4); the bench gate from the first build that touches per-stack data or a step (W15).
- **Rules:** in the catalog of the context they change (`BAT-`, `ADV-`, `TWN-`, `HER-`, `GAM-`,
  `CPU-`, `RMG-`); `h3-wog`'s own model in a new catalog `wog.toml` (context `wog`,
  `WOG-<AREA>-<NNN>`, as `RMG-` and `CPU-`; T2a). Sources cite the build (ERA 2.304 + WoG 3.9.20),
  read for facts only (decision 7); where VCMI implements a feature (Commanders, stack experience)
  it is the second source to compare (`04-rules-and-sources.md` §2).
- **Ledgers:** the WoG ledger `docs/rules/quirks-wog.md` (`WOG-QUIRK-<n>`) opens with its first
  entry (decision 13): each 3.58f bug ERA fixed is on in `faithful`, off in both ERA profiles and
  `strict-fixed`; ERA's own bugs, found while building, on in `faithful` and `era-base`. Exploits
  are fixed in every profile, no flag.
- **The wire:** a new command, event or observed field is mapped by the server lane in the same
  pull request (`docs/HANDOFF.md`, "Engine types on the wire").
- **Inboxes:** an increment's items go to its lanes' inboxes when it starts (its first task;
  decision 17).

## Increment 2 — The `wog` pack, the options, the harness (refined)

Refined 2026-12-01 at T1f (WOG-Q5); E18's shape folded in 2026-12-04: the options' registry, the
packs' ranking and the switches are built (E18 T3 to T5), the counts are ADR-0031 point 7's
parameters, their fixes in the owning lanes' inboxes. T2a, T2b and T2c are done; the
rest is released (decision 23). Owner: the wog lane (decision 15), the shared parts by `shared/` pull
requests.

Scope: ERA 2.304 + WoG 3.9.20's gameplay data harvested from the user's installation into
`packs/wog/`, a pack on `sod` (ADR draft point 1); the options' table (point 2); the harness
under ERA. No rule is built (increments 3 onwards) and no map read (increment 8). Nothing of WoG's
is committed but numbers and names (decision 6, Q13); the readers' tests use synthetic archives.

- **T2a — The lane's paths and the readers.** Cut in two (decision 20):
  - **T2a1 — The paths.** A `shared/` pull request: `lanes.toml` gives the wog lane `packs/wog/`,
    `h3-harvest`'s `wog` module (`crates/h3-harvest/src/wog*`), `crates/h3-wog/`,
    `docs/rules/quirks-wog.md` and `docs/rules/catalog/wog.toml`; `check-rules`, the catalog's
    README and `04-rules-and-sources.md` take the context `wog` (`WOG-`). `arch.toml`'s `h3-wog`
    moves to increment 4, which creates the crate (`arch.toml` declares workspace members only).
    *Done 2026-12-04 (#1420; log "E18's fold and T2a1").*
  - **T2a2 — The readers.** The `wog` module reads `hmm35wog.pac` and `wog scripts.pac`, the
    tables by WoG's record rule (CRLF only: `TRAPS.md`, "The tables") and the mods' precedence
    (`Mods/list.txt`: WoG Scripts over WoG). Acceptance: with original data, the readers list what
    T1a's catalogue lists, entry for entry, and parse every table the pack takes. The module sits
    in the battle lane's crate: the wog lane's scoped verify builds no package of its own, so run
    `h3-harvest`'s tests and clippy by hand (CI's full verify runs them).
    *Done 2026-12-04 (`h3_harvest::wog`, its check `wog::original`; decision 22; log "T2a2").*
- **T2b — The pack's frame.** `packs/wog/` on `sod`: the edition's identity (ERA 2.304, WoG
  3.9.20; the hashes of `h3era.exe`, `era.dll`, `hmm35wog.pac` and `wog scripts.pac` pinned from
  `E35-wog-era-2.304-files.tsv`), the counts as ADR-0031 point 7's parameters (creatures 0 to 196,
  levels 1 to 8, the artifacts, banks, object classes and specialty kinds of W1; the owning lanes'
  `CT-` fixes they meet first), WoG's number-to-key tables for the harvest and the 0x33 import
  (ADR-0031 point 9). Acceptance: a game with `wog` loads; every SoD replay's hash unchanged.
  *Done 2026-12-29 (log "T2b, T2c1"): `h3-harvest --wog`, the pinned edition, the pack on `sod`. The
  counts are the content's own (no parameter to declare; levels 1 to 7, not 8: survey §5.4); each entry
  records its number (`# original id N`), the harvest's table and what the 0x33 import's is made of.*
- **T2c — WoG's content.** Creatures 150 to 196 (`ZCrTrait.txt`: numbers and names; the abilities
  named for increments 4 to 6), the artifacts (WoG's rows, the ten Commander artifacts), the
  Commanders' tables (`znpc00`, `znpc01`), the experience tables (`crexpbon`, `crexpmod`,
  `zcrexp`), the banks (`zcrbank`, ERA's `wog_CreatureBanks.json`), the objects' templates
  (`ZObjcts.txt`), the 8th-level dwellings (`zdwell8`), the specialties (`herospec`). Each table
  with its source label and a check against the installation. Flavour texts are not harvested
  (Q13): the Sphinx's riddles (`zsphinx0`) wait for increment 8, which decides how an answer is
  checked. Split by table:
  - **T2c1 — The creatures** (with T2d's changes to SoD's creatures). *Done 2026-12-29: 25 of the 47
    (`WOG-STUB-1`; the Commanders are T2c3's), the Centaurs' shots; survey §5.4.*
  - **T2c2 — The artifacts** 141 to 143 and 146 to 160. *Done 2026-12-29: 18 artifacts (`WOG-STUB-2`:
    their effects), in the regular random draws (decision 24); survey §5.5.*
  - **T2c3 — The Commanders:** `znpc00`, `znpc01`, the creatures 174 to 182. *Done 2026-12-29: `wog.toml`
    (decision 25; `WOG-STUB-3`), the numbers from the executable; survey §5.6.*
  - **T2c4 — The experience tables:** `crexpbon`, `crexpmod`, `zcrexp`. *Done 2026-12-29: 782 of the 918 bonuses,
    the rest of creatures no pack has (`WOG-STUB-4`); survey §5.7.*
  - **T2c5 — The map's:** the banks, the objects' templates, the 8th level's dwellings, the specialties. *Done
    2026-12-29: 21 dwellings, 10 banks and SoD's Naga Bank changed, 8 monoliths, 30 objects (decision 26;
    `WOG-STUB-5` to `-7`); the templates only as footprints of what WoG's rules place; survey §5.8.*
- **T2d — SoD's content changed.** WoG's overrides of SoD's entities: creatures (`ZCrTrait.txt`
  against `crtraits.txt`), spells (`sptraits.txt`), artifacts, heroes, objects; each override
  traced to its table; ERA's values where the builds differ (survey §3.1: four creatures, two
  Fearless bonuses). *The creatures' are done (T2c1). Left: Resurrection's chance in Necropolis' guild
  (10 → 0; a guild weights' patch, with the town lane), the object names; no artifact of SoD's changes a
  number (its text table compared at T2c1).*
- **T2e — The options' table.** The registry is ADR-0031 point 5's (E18 T4): an option declared
  in `packs/wog/options.toml` is one the setup accepts, so each is declared by the increment that
  builds its rule (its `requires` declared first or with it), and a toggle with its switch's
  variant (a `[[switch]]` row). T2e writes the table the increments declare from: the 213 rule
  options (208 WoG, 5 ERA) with the key `option.wog.<name>`, WoG's number, kind and range, the
  single-player default, the dependencies (§4.2) and the increment that builds each (below); the
  toggles of ERA's switches (§5.2) with their increment; the 18 interface options listed for the
  clients; the 2 out not listed. Acceptance: a game with `wog` sets up; an option not yet declared
  is refused by name as unknown; a declared one is recorded in the replay header and the manifest
  (ADR-0031 point 6, built). *Agent's reading at the fold, to confirm at T2e:* declaring every
  option at once with an "unbuilt" mark needs a shared change to `h3-pack` and the setup; the
  table's home (harvest-side data beside the pack, or the survey) is T2e's call.
- **T2f — The harness under ERA.** ERA 2.304 in an instance of its own under Wine, as E34's under
  HotA (`clients/capture/README.md`, "HotA"): the installation's copy with the mod list cut to
  WoG, WoG Scripts and Era Erm Framework (decision 8) and the oracle's configuration (ADR draft
  point 5); a battle and an adventure day recorded; ERA's battle stream (§4.3: the presentation's
  draws removed) accounted for. If ERA does not run under Wine, the finding and the fallback
  (observation on the user's computer, by hand) are recorded. Acceptance: a battle and a day
  recorded and read back.

Exit: a game with `wog` loads WoG's content and overrides and sets up with its options (none yet
built); SoD's games unchanged (replays and hashes); every harvested value traced to its source; the
harness records ERA (or its absence and the fallback are recorded).

## Increments 3 to 14 — cut (T1f)

**3 — ERA's layer: the two ERA profiles, ERA's SoD fixes, ERA's switches.** *Needs:* E18 (W4, W5,
W14), increment 2. *Owners:* battle (the profiles in `base` and its ledger), each owning lane its
ledger's columns, flags and switches; wog (the pack's toggles, the oracle's configuration).
*Builds:* `base:era-base` and `base:era-fixed` (ADR draft point 5); two more defaults in every
ledger entry; §5.3's flags (five off, four compared, BAT-QUIRK-25 split); the new flags for the SoD
bugs ERA fixes that no ledger holds (§5.3; the lanes check them from T1f's notes, decision 17); the
15 switches' `era` variants (§5.2; regeneration found at T2c3): luck, double damage, Shackles of War, poison and Dispel, a
monster's spell power, innate resistance (battle); the starting army, the map dwellings' growth with WoG's options 7
and 8, the Hill Fort, specialists' upgrades, the spells after Town Portal (adventure); the starting
dwellings (town); the computer's spoils (ai); the Crypts' limit (rmg). *Options:* 7, 8. *Rules:*
each `era` variant beside SoD's rule (BAT-LCK, BAT-FLE, GAM-SET, TWN-SET, ADV-HFT, …). *Ledgers:*
the battle, adventure, town, rmg and ai ledgers' columns and new flags (`faithful` on;
`strict-fixed`, `era-base`, `era-fixed` off). *Exit:* both ERA profiles chosen at setup; each
switch's `era` variant built and tested under every variant built so far (HotA's where E34's M4 has
built it); a game without `wog` under `faithful` and `strict-fixed` unchanged; the harness plays the
oracle's configuration as the engine does.

**4 — Stack experience.** *Needs:* E18 (W2, W6, W15), increment 2 (3 for comparing with the
oracle). *Owners:* wog (creates `h3-wog`: ranks 0 to 10, the bonus table, merging, the gain, the
computer's stacks by difficulty, the gain switched off (906)); battle (the ranks' effects as derived
facts in `BattleSetup`, their abilities in the closed primitive set or new primitives, the bench
gate); adventure (every army operation keeps experience: merge, split, exchange, recruit, upgrade,
losses; the gain after a battle in `h3-game`; neutral stacks); town (recruiting, upgrading and
garrisons in `h3-towns`); shared (the seam's per-stack experience, ADR-0031 point 8; also
`arch.toml`'s `h3-wog` beside `h3-heroes` with the battle's forbidden edge, moved from T2a). *Options:* 900, 229,
231, 245, 742. *Rules:* `WOG-EXP`; `BAT-`, `ADV-`, `TWN-`. *Ledger (WoG):* 3.58f's rank, overflow,
merging and out-of-battle gains; the computer's losses on upgrades, purchases and exchanges.
*Exit:* stacks earn, keep and use experience as ERA's do, under 900 and each option it carries;
900 off or without `wog`, the state and ruleset hashes unchanged; the battle's bench inside its
gate; the harness agrees on recorded battles.

**5 — Commanders.** *Needs:* E18 (W7), increment 2. *Owners:* wog (`h3-wog`: the nine classes, the
primary skills' five levels, the 15 secondary skills from pairs, levels with the hero, the ten
artifacts, the battle facts); battle (a participant of its own origin per side, its ability, spell
and fate in `BattleOutcome`); adventure (the Commander with its hero in the store of heroes, its
choices and artifacts as commands, the Witch Huts (66) and the Sanctuary (76)); town (hiring (6),
revival). *Options:* 3, 6, 66, 76, 186, 253. *Rules:* `WOG-CMD`; `BAT-`, `ADV-`, `TWN-`. *Ledger
(WoG):* war machines summoned in banks and at walled towns, the Inferno Commander, the double melee
attack, the Brute's gold. *Exit:* a Commander hired, levelled, equipped, fought, killed and revived
as ERA's; 3 off or without `wog` unchanged; the bench inside its gate.

**6 — The new creatures and the 8th level.** *Needs:* E18 (W2, W10, W11), increments 2 and 4 (the
new creatures' ranks). *Owners:* battle (their abilities: a Ghost's kills rise, the full moon, the
Santa Gremlin's gift and summoned guards, the Messengers, Gorynych, the War Zealot, the
Sharpshooters, Nightmare, Sorceress, Hell Steed, Dracolich, the 8th levels; attack modes); town
(the 8th level's creature offered by the upgraded dwelling of level 7, decision 26; the Skeleton Transformer); adventure (their map
dwellings, ERA's types 17 and 20; the Emissaries' weekly gains; the Sylvan Centaurs). *Options:*
0, 9. *Rules:* `BAT-`, `TWN-`, `ADV-`. *Ledger (WoG):* the Werewolf's, Hell Steed's, Sorceress' and
Dracolich's attacks and flags; the Ghosts' and Messengers' fire immunity; the War Zealot's double
shot; the 8th level's and specialists' upgrades; `skeleton transformer fix`. *Exit:* each new
creature fights, grows, upgrades and is recruited as ERA's, the 8th level from its dwellings on the
map and in the towns (survey §5.8); without `wog` unchanged.

**7 — The artifacts, demolition, the towers, left troops, the specialties.** *Needs:* E18 (W9),
increments 2 and 5 (the Commanders' artifacts). *Owners:* battle (the new artifacts in battle, the
towers' weeks in a siege); adventure (the artifacts on the map, Dragonheart's summoning, the Gate
Key; a stack or an artifact left on a tile as an object made in play; Nagash's moving Veil of
Darkness); town (demolition and the town rebuilt from its ashes, the towers' weeks, Jeddite's
Builder). *Options:* 1, 2, 4, 10, 902. *Rules:* `BAT-`, `ADV-`, `TWN-`, `HER-`. *Ledger (WoG):*
Slava's Ring on a Commander. *Exit:* each artifact, demolition, the towers and left troops as
ERA's; without `wog` unchanged. *Lead (T2c5):* the darkness' radius is not the popup's, and a Darkness
Dragon in the army gives it too (survey §5.8).

**8 — The objects, the banks, WoGification, WoG's maps.** *Needs:* E12 (map objects), E18 (W8, W12,
W13), increments 6 and 7 (what WoGification places). *Owners:* adventure (WoG's map objects, the six
banks, the Sphinx's blessings and curses with a typed answer, WoGification as a stage between the
import and the game's build, the 0x33 import with its ERM dropped and a warning); battle (the banks'
battles where they differ). *Options:* 5, 137 to 143, 165, 195, 196, 242, 252. *Rules:* `ADV-`.
*Ledger:* ERA's bugs as found. *Exit:* a WoG map imports; WoGification draws at the oracle's draw
points and counts (ADR draft point 11); each object and bank as ERA's; without `wog` unchanged.
*Leads (T2c2):* the artifacts are in the draws already (decision 24), so option 143's swap is WOG-Q10's; the
creatures too (decision 27: option 139 decides whether they are in the pool; 242, the Ghosts', to settle with it); an SoD
map bans 141 to 143 by default (the editor's bits for SoD's unused three), which must not ban WoG's Magic
Wand, Gold Tower Arrow and Monster's Power. *(T2c5)* The new pictures of SoD's classes and what each is:
survey §5.8's table; the footprints of what WoGification places: `wog.toml`; a Lost Bottle's battle at sea.

**9 — The options I: on by default (68).** *Needs:* the core features each option extends
(increments 4 to 8). *Owners:* adventure (43: the objects 11 to 18, 21, 26, 28 to 32, 43, 44, 52,
60, 70, 104, 107 to 110, 145; Week of Monsters 20, 134, 136, 200; Mithril 36, 170, 171; 58, 65, 132,
133, 181, 192, 225; the hero skills 35, 103, 217 in `h3-heroes`); battle (16: the enhanced skills
201 to 206 and 208 to 214, their hero-level parts in `h3-heroes`; 33, 34, 102); town (105); the
setup's (the map rules' page 101; the bans on by default 146 to 148, 150, 151, 197, 224). A script's
options that are off may come with it where they share its code. *Rules:* in the catalog of the
context each changes. *Exit:* every option on by default built and tested on and off.

**10 — The options II: the rest (112).** *Owners:* adventure, battle and town by lane; the map
rules (page 4: 111 to 130, 239) and the bans (page 5) each as one batch. *Exit:* every rule option
built and declared; the options' table (T2e) holds no undeclared rule option.

**11 — The computer player in WoG games.** *Needs:* E31 (the original's computer player), the
core. *Owner:* ai. *Builds:* a reading of what WoG and ERA change in the original computer (their
hooks into E31's ranges, `ai sod radius`), then its port: the computer with experience,
Commanders, WoG's objects and the options; ERA's computer fixes are increment 3's flags. *Ledger
(WoG):* `ai sod radius`. *Exit:* cut at its start from the reading.

**12 — The clients.** *Needs:* E27 and E24 (the clients), each feature's rules. *Owners:* client,
map-client (split by screen, as E29's). *Builds:* WoG's art, sounds and clips read from the
installation at run time (W17); the screens (the options at setup, the Commander, a stack's
experience, demolition, the Sphinx's answer, the new objects); the 18 interface options as client
settings (22, 24, 25, 68, 75, 149, 169, 179, 180, 182, 183, 185, 187, 230, 233, 240, 244, 248).
*Exit:* checked against ERA in the harness.

**13 — The generator.** *Needs:* E14 (the original's generator). *Owner:* rmg. *Builds:* WoG's
generator tables (`Rmg.txt` +310 objects, `Rand_trn.txt` rescored, `ZAObjts.txt` +53) and WoG's
objects, banks and dwellings in generated maps (the extenders' generation, §4.3). ERA's generator
plugins (`RMG_CustomizeObjectProperties`, `XXL`, `Extended Object Limits`) and the HD templates
stay out. *Exit:* cut at its start. *Lead (T2c2):* the generator's quest artifacts are drawn among the
treasure ones, the Warlord's Banner now among them (decision 24). *Lead (decision 27):* its guards come from
a table of SoD's 145 creatures (`h3-rmg`'s `GUARD_CREATURES`); by the same principle WoG's belong in it.

**14 — WoG with HotA.** *Needs:* E34's M4, increments 4 to 8. *Owners:* wog with hota and the
owning lanes. *Builds:* E18's answer to W19 (ADR-0031 point 11: WoG's features absent on HotA's
content until authored data, labelled with a source kind of its own): WoG's per-town and
per-creature tables for HotA's content (Commander classes and 8th levels for Cove, Factory and
Bulwark, experience rows for HotA's creatures, WoGification's lists), and the numbers both claim at
the import (W18, ADR-0031 point 9). *Exit:* cut at its start. *Lead (T2c2):* the Barbarian Lord's Axe and
HotA's Ironfist of the Ogre are combinations of the same four artifacts; a part belongs to one combination
in the core, so the two packs do not compile together until this increment lets it belong to two.

## Exit criteria

1. The oracle pinned by hashes in the catalogue; the mod set and each fix's class decided.
2. The ADR accepted (within E18's shape); every feature the user chose is a rule with its source, built and tested
   with and without `wog`, under each option it depends on.
3. The `wog` pack harvested from the oracle's data; nothing original committed.
4. Games without `wog` unchanged (replays' hashes untouched by WoG's code paths).
5. Full `cargo xtask verify` green, including `--with-original-data` with WoG's data staged.

## Leads and risks

- **A moving target.** ERA changes WoG release by release (3.0.0 rewrites it all). Pinning by
  hashes is the only defence; a later ERA is a new decision, not an update.
- **Where the code is.** Classic WoG patches the executable; ERA spreads it over `h3era.exe`,
  `era.dll`, plugins (Delphi and C++) and binary patches. A function-level diff against SoD's map
  may cover only part of it; the scripts and the documentation are then the main sources, and
  observation (experiments in the oracle) settles conflicts.
- **SoD 3.2 and SafeDisc.** Classic WoG was built on SoD 3.2; E11 found SoD 3.2's retail
  executable SafeDisc-encrypted (`docs/lanes/battle/e11-sod32-findings.md`). WoG's executable may
  be unprotected or not: T1b finds out, and E11's T1 may share the finding. *T1b:* neither
  `h3wog.exe` nor `h3era.exe` is protected; both carry SoD 3.2's code readable (survey §1.1, §2.4).
- **Licence.** The WoG source's licence is unknown here; ERA's components may each carry their
  own. Nothing is read or ported before the user answers (ADR-0009). *T1b:* no source carries a
  licence but ERA's package (MIT); the user's answer is decision 7 (read for facts only).
- **Scale.** 92 scripts and a large core: the survey's estimates and T1d's choice keep the build
  to what the user wants. Options interact (Enhanced Commanders with Commanders, Karmic Battles
  with Creature Relationships); the survey records each dependency.
- **Truthful randomness.** ERM scripts draw from WoG's own random stream; reproducing a script's
  outcome means reproducing its draws in order, as E14 does for the generator.
- **The hot path.** Stack experience and Commanders add per-stack and per-side data to the
  battle; the bench gate applies from the first build, and a game without `wog` must not slow.
- **Per-player options.** The WoGify dialog is per player and saved per setup; who decides a
  game's options (the host, the map, the server) is the ADR's.
