# E34 — archive: closed milestones

Moved out of `E34-hota.md` verbatim when a milestone closes, so that the epic file holds what is
open and the decisions that apply to the whole epic. Each task's full record is in `E34-log.md`
(grep its id).

## M2 — The `hota` pack (closed 2026-12-29, HTA-Q5)

Refined 2026-11-30 at M1's checkpoint (HTA-Q2). E18 is done (2026-12-01, ADR-0031): its shape
is in. **T2a done** 2026-12-05 (decision 10), **T2b done** 2026-12-29 (decision 11), T2c, T2d and T2e done.

Scope: HotA 1.8.1's gameplay data, harvested by the hota lane (decision 9) from the user's
installation into `packs/hota/`, a pack on `sod` (decision 2): the new content (the survey's D
items of §1 and the data parts of its P items), the overrides of SoD's content (§2's D items) and
the edition switched on (each R item's switch set to HotA's value, in E18's shape). No rule is
built here (M4) and no map read (M3). Nothing of HotA's is committed but numbers and names
(decision 1); the readers' tests use synthetic archives.

- **T2a — The readers and the lane's paths** (done 2026-12-05). `lanes.toml` gives the hota lane `packs/hota/` and
  `h3-harvest`'s `hota` module (a `shared/` pull request, `cross-lane`). `HotA.dat`'s container
  (`hota_dat.py`) and the hashed LOD (`hota_lod.py`, names by hashing candidates) ported into
  that module, tested on synthetic archives. Acceptance: on the user's installation (with
  original data) the Rust readers list what the tools list, entry for entry. Split (decision 10):
  - **T2a1 — done** 2026-12-04 (`E34-log.md`, `## M2 T2a1`): the paths; `h3_harvest::hota`'s
    `dat` and `lod` readers; `check_installation` in `verify --with-original-data`;
    `examples/hota_list.rs` equal to both tools on 1.8.1 (columns 1 to 5 of `hota_lod.py`).
  - **T2a2 — done** 2026-12-05 (`E34-log.md`, `## M2 T2a2`): `h3_harvest::hota::names` names
    the entries in the tool's four rounds; `hota_list lod` equals `hota_lod.py list` whole on
    1.8.1 (4 180 named), `hota_list decode` its `decode` byte for byte, and the plain LOD reads
    in `h3_formats::lod` as the hashed one; `check_installation` names when the lists are staged.
- **T2b — The pack's frame** (done 2026-12-29, `E34-log.md`, `## M2 T2b`). `packs/hota/` on `sod`:
  the edition pinned by its files' hashes, `core.toml` (HotA's terrains and factions) and
  `numbers.toml` (the content's original numbers under format 0x20, ADR-0031 point 9) harvested and
  checked, `adventure.toml` (since T2c3a a hand-written part and a harvested one); a game with `hota` loads and
  plays. The counts follow the content (T2c). **HotA's options and switches come with their rules**
  (M4): no context has a switch yet, a `[[switch]]` row of an unknown one is an error, and an option
  no rule reads would lie; T2e hands the lanes the list.
- **T2c — The new content.** Creatures 150 to 199 (HT-6, `HotA.dat`'s records), classes and heroes
  (HT-10, HT-43), the three towns (HT-1, HT-4, HT-5), artifacts (HT-13), the skill and spell
  counts (HT-19), banks, warehouses and objects (HT-20 to HT-22, HT-25), terrains and battlefields
  (HT-27, HT-29), map sizes (HT-31); the P items' data parts with them. The Cannon (L1) a
  `[[war_machine]]` row of the pack's `battle.toml` (`creature`, `position`; pack format v54;
  the battle lane's E18 note). Each table with its source label and a check against the
  installation. Split by content:
  - **T2c1 — done** 2026-12-29 (`E34-log.md`, `## M2 T2c1`): creatures 150 to 199, skills 28 and
    29, spell 81, classes 18 to 23, heroes 156 to 214, artifacts 141 to 165 (HT-6, HT-10, HT-13,
    HT-19; the data of HT-7, HT-8, HT-11, HT-14 to HT-17), what the engine has no term for named in
    the pack (HTA-STUB-1 to -5).
  - **T2c2 — done** 2026-12-29 (`E34-log.md`, `## M2 T2c2`): the three towns (HT-1 to HT-3, HT-5;
    trees, costs, hordes, guilds, names, Taverns, puzzles, sieges with Bulwark's stronger walls),
    Conflux's Vault of Ashes (HT-4); what eight buildings do is named in the pack (HTA-STUB-6),
    the Electric Tower's use is M4's.
  - **T2c3 — The map's content** (HT-9, HT-20 to HT-22, HT-25, HT-29, HT-31), split:
    - **T2c3a — done** 2026-12-29 (`E34-log.md`, `## M2 T2c3a`): 27 dwellings (HT-9, HT-25), the 12
      banks (HT-20), the 7 warehouses (HT-21), the towns' random dwellings, the classes' aggression;
      what is left out is HTA-STUB-7.
    - **T2c3b — done** 2026-12-29 (`E34-log.md`, `## M2 T2c3b`): the three special battlefields with
      their grounds and 47 of the 60 obstacles (HT-29; thirteen are placed by no battle's start; the
      draw's own order is HTA-STUB-8).
    - **T2c3c — done** 2026-12-29 (`E34-log.md`, `## M2 T2c3c`): 29 other objects, ten in the
      game's terms and nineteen named (HTA-STUB-9), the monoliths' channels to 11 and 24, the largest
      map 252 (HT-22, HT-25, HT-31; the data of HT-23).
- **T2d — SoD's content changed** (done 2026-12-29)**.** The overrides from `HotA_lng.lod`'s 35 changed tables and
  `HotA.dat`: creatures' numbers (HT-35), spells' numbers (HT-37), artifacts (HT-41), starting
  armies (HT-42), banks (HT-45), renames (HT-48), fight and AI values (HT-50). Split by what the
  pack format has:
  - **T2d1 — done** 2026-12-29 (`E34-log.md`, `## M2 T2d1`): 27 creatures (HT-35, HT-50, the data of
    HT-36); two abilities without a term are HTA-STUB-10.
  - **T2d2 — done** 2026-12-29 (`E34-log.md`, `## M2 T2d2`): pack format v57's overrides (#1871); 8
    spells (HT-37), 147 heroes' armies (HT-42), ten classes' weights, four artifacts (HT-41); what
    three spells do beyond their numbers is HTA-STUB-11.
  - **T2d3 — done** 2026-12-29 (`E34-log.md`, `## M2 T2d3`): the parts' overrides; seven towns' costs and
    requirements (HT-46's data), two banks (HT-45), dwelling names (HT-48), the Stables.
- **T2e — The edition switched on, the inboxes filled** (done 2026-12-29, `E34-log.md`, `## M2 T2e`; no
  switch exists yet, so the pack lists the 21 rules, HTA-STUB-12)**.** The pack sets each R item's switch to
  HotA's value (E18's shape), HotA's column of E35's switch table confirmed or corrected
  (`docs/rules/surveys/E35-wog.md` §5.2; the survey's HT-42, -47, -52, -54, -60, -61, -62); the items of M3 to M7 go to their lanes' inboxes (battle, adventure,
  town, rmg, ai, client, map-client) with the survey's ids. Acceptance: M2's exit holds.

Exit: a game with `hota` loads HotA's content and overrides and names HotA's rules as switched on
(each to be built in M4); SoD's games unchanged (replays and hashes); every harvested value traced
to its source; M3 to M7 in the owning lanes' inboxes.

## M1 — The reading, the survey and the reference (closed 2026-11-30 at T1d, HTA-Q2)

Scope: what HotA 1.8.1 changes and adds over SoD, measured and placed. The only code is the
harness's and the readers' local tools. Nothing is decrypted into the repository.

- **T1a — The installation and the reading's map.** **Done** 2026-11-30
  (`docs/rules/surveys/E34-installation.md`, `docs/exe/hota-map.toml`, the tools in
  `docs/lanes/hota/tools/`; the record in `E34-log.md`). The facts went into the lane's survey
  file, not `installation.md` (the battle lane's).
- **T1b — The survey.** **Done** 2026-11-30 (`docs/rules/surveys/E34-hota.md`: 72 items, HT-1 to
  HT-72, by lane and class; the tools `hota_dat.py`, `hota_tables.py`; the record in `E34-log.md`).
  HotA 1.8.1 has **three** new towns: Bulwark (1.8.0) besides Cove and Factory.
- **T1c — The harness under HotA.** **Done** 2026-11-30 (`clients/capture/hota-setup.sh`, the
  runbook's "HotA", the `hota` recipes recorded twice, identical; the record in `E34-log.md`).
  Wine refused HotA only through a Wine 9 bug, fixed in the harness's `xdd.dll`.
- **T1d — The checkpoint with the user.** **Done** 2026-11-30 (HTA-Q2: decision 3 corrected,
  decisions 6 to 9, M2 refined; the decoder shown, naming 4 180 entries; the record in
  `E34-log.md`).

Exit: the survey with every difference classed and placed; HotA's archives readable locally (the
decoder's output checked against what the game shows); one HotA screen per class recorded twice
under Wine, identical; E18's HotA requirements written; M2 refined with the user.

