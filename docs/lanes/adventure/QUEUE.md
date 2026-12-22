# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

None queued. **E12 is done** (closed 2026-12-22, T45; `docs/epics/E12-map-objects.md`, `E12-archive.md`, `E12-log.md`), as E08, E10 and F1 to F5 before it (`E08-log.md`, `E10-archive.md`, `QUEUE-ARCHIVE.md`); the lane's next work is the user's to name. Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`).

## Inbox

- 2026-12-22 (`map-client-sub1`, E24 M6 T6h, `map-client/e24-m6-t6h`, **#1785**; **a difference
  from the original for you to weigh; nothing changed in your crates**): in SoD the original's
  **computer heroes build a completed combination at once at every gift with the question's flag**
  (`hero_give_artifact` 0x4E3070: a hero whose player is a computer and whose equipped part
  completes a combination gets `hero_build_combination` 0x4DBF30, every time, the player's asked
  bit not tested): pickups, guarded artifacts, banks, rewards, a beaten hero's spoils, the
  computer's own purchases (the callers: design-m6 §6.48). The engine never does: a gain assembles
  nothing (`E08-rewards.md` §8.3), and only `Manage::Assemble` builds.

- 2026-12-22 (`map-client-sub1`, E24 M6 T6g, `map-client/e24-m6-t6g`, **#1779**; **a fact the view of
  the world lacks, for you with the server lane; nothing changed in your crates**): play now shows
  View Earth's and View Air's window (`MCL-STUB-109` lifted). Its minimap in the original
  (`minimap_redraw` 0x412BC0 with the cast's flags) colours **every tile an unexplored mine,
  abandoned mine or town is recorded on**; `WorldSight` (`h3_adventure`, ADV-INF-010, -011) names the
  entrance, the kind and the owner alone, so ours colours one tile (`MCL-STUB-120`). Needed:
  `WorldSight` of `SightKind::Mine`, `AbandonedMine` and `Town` with the object's **blocked and
  visitable masks and its anchor**, as `FlatObject` has them (nothing for a pile, an artifact or a
  hero). Then the client colours them and lifts the stub. Read: design-m6 §6.46.
