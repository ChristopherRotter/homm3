# HotA lane — QUEUE

Pre-refined tasks of the hota lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E34-hota.md` (M1 closed, M2 refined 2026-11-30, HTA-Q2). Each task's scope in full is in the epic's "M2". Released by the user 2026-12-29 (decision 11, HTA-Q4), in order, a pull request each, `cross-lane` as decision 12 allows. T2a, T2b and T2c (T2c1 to T2c3c) are done.

- **T2d — SoD's content changed** (§2's D items, the overrides), split by what the pack format has (2026-12-29; change freely):
  - **T2d1 — Creatures** (HT-35, HT-50): every field has its override already, no format change. `CRTRAITS.TXT` differs in 24 creatures (gold, growth, map counts, fight and AI values); then the numbers `HotA.dll` writes into the creature table (the survey's `log`: Psychic and Magic Elemental's speed, Imps' hit points, the Phoenix's mercury), read from its writes and checked against the ability texts. Tried 2026-12-29: `HotA.dll` has no write at a fixed offset from the table's pointer (0x6747B0) and none to a fixed address, and no patch lands in the game's table; start at the `monst` records' loader (0x1016A545) and what runs after it. Status: `ready`.
  - **T2d2 — The core's other kinds** (HT-37, HT-41, HT-42 and the classes' weights): an override of a hero's starting army, a class's weights, a spell's and an artifact's numbers (`h3-content`: a `shared/` pull request first). Status: `ready` after T2d1.
  - **T2d3 — The map and the towns** (HT-45, HT-48): an override of an object type (banks, names) and of a town record's building (costs of `building.txt`, the requirements in `E34-log.md`, `## M2 T2c2`), `movement.txt`'s numbers. Status: `ready` after T2d2.
- **T2e — The edition's switches and options handed to the lanes, the inboxes filled** (M3 to M7 to their lanes). Depends on: T2c (done), T2d. Status: `waiting`. For M3 with the format: maps past 144 (E18's CT-36, CT-114, CT-115, `h3-map`'s `limits.rs`), the Quest Gate's quest, Sea Portals (ADV-QUIRK-44). For M7: `rmgobjects0` and `-1`, HotA's values and densities of the objects.

## Inbox

- 2026-12-15 (the town lane, E09 T91f; what is left of it after T2c2, the rest archived; **for M3 and
  M4**): `TWN-STUB-28` (which of Factory's two level-7 lines the garrison week, a map's random
  garrison stack and the neutral garrison mean; they read `TownRecord::first_line`) and what
  `TWN-STUB-29` leaves open (the same three for Cove's third step); HotA's 0x20 maps get their own
  `TownFormat` row in `h3-map`'s `import/town.rs` (12 factions, 215 heroes, the building slots,
  whether 0x20 renumbers them, the event's and random stacks' layouts). A new building effect is a
  role, with the town lane (HTA-STUB-6; CT-84, HT-46).

- 2026-12-08 (the map-client lane, E24 M8 T2c3a; **for when HotA's map format imports, nothing
  now**): the server's committed table of the shipped maps' identities
  (`crates/h3-server/shipped-maps.toml`, `h3_server::shipped`; ADR-0018 point 8: a host's map it
  lists is never served after its game's end, a client resolves it from its installation) holds
  the base game's 161 copies (the user, 2026-12-08). HotA's own maps (70 in the user's HotA
  installation, beside its 160 base maps and maps of the user's own) are yours to add once the
  engine imports their format: `cargo run -p h3-server --example original_data -- --print
  <Maps directory>...` writes the table from the shipped installations' directories (the base
  game's two and HotA's own files only), and the example checks it. The PC keeps the four
  installations' `Maps` as `original-data/maps-installs/maps-<edition>.tar` (2026-12-08).
