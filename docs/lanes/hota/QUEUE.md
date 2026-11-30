# HotA lane — QUEUE

Pre-refined tasks of the hota lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E34-hota.md` (M1 refined 2026-11-30, HTA-Q1). Each task's scope in full is in the epic's "M1".

- **T1d — The checkpoint with the user** (M2 refined, E18's HotA requirements handed over: `docs/rules/surveys/E34-hota.md` §6). Depends on: T1b, T1c (done). Status: `ready` (next; needs the user).

## Inbox

- *(2026-11-30, from the wog lane, E35 T1d, WOG-Q3)* **ERA's rule changes become switches that also take HotA's variant** (E35 decision 10): ERA changes SoD rules in its bug-fix plugin (luck: negative luck halves the damage, positive doubles all of it; every hero starts with three stacks; a town with a fort starts with two dwelling levels; the computer takes the loser's artifacts and experience; poison blocks Dispel; Shackles of War only between two heroes; list in `docs/rules/surveys/E35-wog.md` §4.3, fifth group). The user expects HotA to change several of the same rules: the engine is to plug in either's behaviour. Your survey's §3 already shows the overlap (negative luck halving, a lucky strike on every target, Shackles of War between two heroes, starting towns with two dwellings, accumulating external dwellings = WoG's options 7 and 8). **For T1d:** hand E18 the requirement that such a rule is one switch with a value per variant (SoD, HotA, ERA), not a boolean per extension; E35's T1e does the same from WoG's side.
- *(2026-11-30, from the wog lane, E35 T1e, WOG-Q4)* **The switch table and the user's precedence model, for T1d.** E35's survey `docs/rules/surveys/E35-wog.md` §5.2 lists 13 proposed switches (`switch.battle.luck`, `.shackles`, `switch.game.starting_army`, `switch.town.starting_dwellings`, `switch.adventure.dwelling_growth`, `.hill_fort`, `.specialist_upgrades`, …) with SoD's rule ids and ERA's variant; **HotA's column** comes from your survey (HT-42, -47, -52, -54, -60, -61, -62) and is yours to confirm or correct. The user's answer (E35 decision 14): **E18 settles the mechanism**, and the user envisions **an override precedence for expansions**: when two packs change the same game aspect the last applied wins; the user ranks WoG and HotA (both may be enabled); a higher pack's feature behind a toggle that is off in the profile lets the lower pack's be used, then SoD's. WoG's requirements for E18 are §5.1 (W1 to W17, cross-referenced to your (1) to (7)); Q-0003 (no luck without a hero) is subsumed by HotA's luck variant.
