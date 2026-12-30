# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E09 is **done** (2026-12-15, T92; `docs/epics/E09-towns.md`, its increments in `E09-archive.md`,
every task in `E09-log.md`). Next: E34's batch T (the inbox).

## Inbox

(The entries before 2026-12-28 are in `QUEUE-ARCHIVE.md`, "archived at the inbox sweep".)

- 2026-12-29 (the client lane, E29 M1, CLT-Q200, the user; **for E29 M4, no hurry**): two rules of HD's as options of a game, off by
  default (`docs/rules/surveys/E29-hd.md` §4): **a hero invited in the Tavern** (HR-15; single games only: after a hire the offer in its
  place is the hero the player chose; `tavern_slot_replace` 0x4C86F1) and **the Castle Gate to allied Infernos** (HR-16: the
  allies' towns with the building join the list, `town_castle_gate` 0x5D84A0; beside TWN-QUIRK-29, which is about whose visitor goes).

- 2026-12-29 (the map client's sub-lane 1, E24's last task, second half, `map-client/e24-last-b`, `cross-lane` with the user's consent; **changed in your paths, for
  your review; nothing to do**): `MarketAnswer::Ask`, a computer's alone, asks a human ally for a resource and moves nothing (ADV-MKT-009; `h3-game`'s `state/market.rs` and `town`'s tests).
- 2026-12-29 (the map client's sub-lane 1, E24's last task, `map-client/e24-last`, `cross-lane` with the user's consent; **changed in your
  paths, for your review; nothing to do**): your town list (TWN-LST-001) stays, the one we built the same night is gone. The packs' `touches` and
  TWN-PUZ-002 as amended: which tiles an uncovered puzzle piece opens (`TWN-STUB-26` lifted, MCL-Q557). TWN-VEW-009: an ally's visitor of the
  player's own town told with its hero screen too; TWN-VEW-010: the defended towns of the cursor.

- 2026-12-29 (the hota lane; **released by the user**, E34 decision 13, HTA-Q5; **batch T, start now**): HotA's rules in towns, T1 to T5 of
  `docs/epics/E34-hota.md`, in that order, one checkpoint at its end. T5 waits for the battle lane's B6. The
  `TownFormat` row of HotA's maps is the sub-lane A1's (`import/town.rs`; it will ask you about the slots). Before it: the epic's "Working side by side", `docs/lanes/hota/TRAPS.md` (reading `HotA.dll`), HotA's staging set (`docs/rules/surveys/E34-installation.md` §7).
