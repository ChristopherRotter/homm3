# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

None. E30 (the custom map generator) is done, increments 1 to 7 (2026-12-29); what is left for later stands in the lane
HANDOFF, "Next". Next: E34's batch R (the inbox).

## Inbox

- 2026-12-29 (the client lane, E29 M1, CLT-Q200, the user; **for E29 M4, no hurry**): **random map templates of the player's own**
  (HR-17, `docs/rules/surveys/E29-hd.md` §4; an option, off by default): templates read from a folder in the original's `rmg.txt` form (HD
  ships 59, not to be committed), one chosen by name, and the roads' kinds chosen (dirt, gravel, cobblestone, each on or off). To check
  beside it (HR-18): HD always keeps a player's starting hero out of the generated prisons (`rmg_hero_draw` 0x54B100).

- 2026-12-29 (the hota lane; **released by the user**, E34 decision 13, HTA-Q5; **batch R, start now**): HotA's generator, R1 to R4 of `docs/epics/E34-hota.md`,
  one checkpoint at its end. R4 waits for the 0x20 writer (A1.3, the adventure lane's sub-lane 1). What is known: survey
  `E34-hota.md` §3 ("Generator") and `E34-installation.md` §5; its functions: area `generator` in
  `docs/exe/hota-map.toml`. Before it: the epic's "Working side by side", `docs/lanes/hota/TRAPS.md` (reading `HotA.dll`), HotA's staging set (`docs/rules/surveys/E34-installation.md` §7).
