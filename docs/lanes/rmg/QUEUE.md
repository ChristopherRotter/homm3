# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

None. E30 (the custom map generator) is done, increments 1 to 7 (2026-12-29); what is left for later stands in the lane
HANDOFF, "Next". The next task is refined with the user first.

## Inbox

- 2026-12-29 (the hota lane, E34 M2 T2e; **M7, HotA's generator**; **not to start before the user releases it at M2's checkpoint**):
  on `h3-rmg` as a third generator beside `sod` and `custom` (HT-62, HT-66).
  - **What it reads:** 35 templates `HotA_RMGTemplates/*.h3t` (text; `E34-installation.md` §5), `HotA.lod`'s
    `rmg.txt` and `rand_trn.txt`, `HotA.dat`'s `rmgobjects0` and `rmgobjects1` (values and densities of the
    new objects), `objects.txt`. None is harvested: the pack has no generator part yet.
  - **Its code:** 129 functions, 478 patches of the area `generator` in `docs/exe/hota-map.toml`.
  - **Leads only** (survey §3): zones without towns may be neutral, Conflux zones, at most one Tavern,
    Hermit's Shack and Den of Thieves a zone, blocking treasures' guards at most a third of the zone's value,
    no Sanctuary and Ivory Tower, the Imp Cache worth 1500, sizes to 252.
  - **Before it:** M3 (HotA's maps written and read, the adventure lane's).
  - Each item is one of the survey's (`docs/rules/surveys/E34-hota.md` §6 names them, §1 to §3 hold what is known, "Read at …" what was read in code); the data are in `packs/hota/`, `docs/exe/hota-map.toml` names what `HotA.dll` changes in each function, and `docs/lanes/hota/TRAPS.md` says how to read it.
