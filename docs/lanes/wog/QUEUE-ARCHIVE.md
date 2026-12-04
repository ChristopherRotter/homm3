# WoG lane — queue archive

Done or informational inbox items, verbatim, newest first (`docs/08-work-process.md`, "Queues and long runs").

- *(done 2026-12-04 at E18's fold: survey §5.2's `switch.battle.double_damage` row added, §5.3's "New flags" without it; the switch's `era` variant is increment 3's)* 2026-12-01 (the battle lane, WOG-Q5's battle items, `battle/inbox-e18`; **for E35's ERA layer,
  nothing to do now**): the user classed ERA 2.204's "fix for double damage for Ballista shots and
  'Double Damage' skill like Death Knights" as an **ERA rule, not a SoD bug** (SoD adds +100 % to
  the bonus sum, the base damage doubled; ERA doubles the whole damage, as its luck rewrite of
  2.205): a battle switch with an `era` variant in E35, no `faithful` flag; §5.3's "New flags" row
  loses it. The other six are prepared in the battle lane's `QUEUE.md` (WOG-Q5's entry).
- *(done 2026-12-04 at E18's fold, WOG-Q6: the draft slimmed to WoG's own points on ADR-0031, the epic's decision 14 note, increment 2 and T2e amended)* 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18 no longer blocks increment 2: ADR-0031 is accepted (Q61) and the shared
  core is built (the setup's ranking, game options, switches); the building still waits for the
  base game's epics (decision 4). **Amend the draft** `adr-drafts/wog-extension.md`: its points 3,
  4 and the registries of point 8 are ADR-0031's points 4 to 6, point 5's toggles fall (Q60
  decision 2). For T2e: the options in `packs/wog/options.toml` (bool, choice, bounded int,
  `requires`), ERA's toggles as toggles of `era` or `wog` switch variants (`h3_pack::parse_options` and `h3-pack`'s module doc, `h3-content`'s `switches.rs`). L4 (WoG's 8th level as a line) is the town lane's.
- *(done 2026-12-04 at E18's fold, with the item above)* *(2026-12-01, shared, E18's refinement, Q60)* **E18 is refined** (`docs/epics/E18-extensions.md`):
  the ADR (ADR-0031) and the shared core (the packs' ranking, game options, switches) are built
  now on synthetic packs; toggles are game options at setup; editions and extensions share one
  switch mechanism.
  **Toggles are game options, not profile values** (decision 2): amend the ADR draft's points
  3 and 5 (profiles set no toggles) and E35 decision 14's note; WoG's features are **absent** on
  HotA's content at first, authored data later in increment 14 (decision 1, W19); options are
  declared in pack data (`options.toml`, an agent default for ADR-0031's checkpoint). The draft's
  shared points (3, 4, the registries of 8) fold into ADR-0031 (E18 T2). Amend the epic and the
  draft at the lane's next session; T2a and T2f need nothing of E18's.
- *(done at E35 T1e, 2026-11-30: survey §5.1 W16, W18, W19 and the ADR draft's points 1 and 3)* *(2026-11-30, from the hota lane, E34 T1d, HTA-Q2)* **E18's aim corrected: HotA and WoG playable together in one game** (E34 decision 3, the user's choice over "the extension shape only"): a game may enable `hota`, `wog` or both, and with both it plays WoG's features on HotA's content; each alone stays truthful to its own original (the hota session's reading, to confirm at E18's refinement). **For T1e:** WoG's requirements for E18 include the combination: the ids both extensions claim (creatures, artifacts, objects) and the rules both change (one switch with a value per variant, which E34's survey §6 now hands E18 as its requirement 8); ERA's own HotA objects (`wog_HotaObjects`, survey §1) are a lead.
