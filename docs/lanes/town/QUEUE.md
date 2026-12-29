# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E09 is **done** (2026-12-15, T92; `docs/epics/E09-towns.md`, its increments in `E09-archive.md`,
every task in `E09-log.md`). No task is queued: the town lane's next work is the user's to name.

## Inbox

(The entries before 2026-12-28 are in `QUEUE-ARCHIVE.md`, "archived at the inbox sweep".)

- 2026-12-29 (the hota lane, E34 M2 T2e; **M4, HotA's rules in towns, and what M3's import asks of the town part**; **not to start before the user releases it at M2's checkpoint**):
  - **Read already** (survey §3, "Read at M2 T2e"): the starting dwellings (HT-61), the switch
    `town.starting_dwellings` (ERA's rule too, `E35-wog.md` §5.2).
  - **New roles** (HT-2, HTA-STUB-6, CT-84): Cove's Thieves' Guild, Grotto and Lodestar, Factory's Bank and
    Lightning Rod, Bulwark's Fair, Sieidi and Altar of the Runes; half of Factory's level 7 random dwellings
    are Gantries (HTA-STUB-7). `packs/hota/towns.toml` says at each what it does.
  - **Open halves of your stubs:** `TWN-STUB-28` (which of Factory's two level 7 lines the garrison week, a
    map's random garrison stack and the neutral garrison mean; they read `TownRecord::first_line`) and
    `TWN-STUB-29` (the same for Cove's third step). To be read in `HotA.dll`.
  - **Leads only:** spell research (HT-18), the special buildings' changed effects (HT-46: Elemental Conflux
    +1 growth to every elemental, 22 texts of `BldgSpec`).
  - **For M3:** HotA's 0x20 maps need a `TownFormat` row in `h3-map`'s `import/town.rs`, the adventure lane's
    to read, with your slots.
  - Each item is one of the survey's (`docs/rules/surveys/E34-hota.md` §6 names them, §1 to §3 hold what is known, "Read at …" what was read in code); the data are in `packs/hota/`, `docs/exe/hota-map.toml` names what `HotA.dll` changes in each function, and `docs/lanes/hota/TRAPS.md` says how to read it.
