# HotA lane — QUEUE

Pre-refined tasks of the hota lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E34-hota.md` (M1 closed, M2 refined 2026-11-30, HTA-Q2). Each task's scope in full is in the epic's "M2". E18 is done (2026-12-01). T2a ran ahead of the base game (decision 10, HTA-Q3; done 2026-12-05); T2b to T2e wait for the base game's epics (decision 4): no task is ready.

- **T2b — The pack's frame** (`packs/hota/` on `sod`, the edition's identity and hashes, the counts in E18's shape). Depends on: T2a (done). Status: `blocked` (decision 4).
- **T2c — The new content** (§1's D items and the P items' data). Depends on: T2b. Status: `blocked` (decision 4).
- **T2d — SoD's content changed** (§2's D items, the overrides). Depends on: T2b. Status: `blocked` (decision 4).
- **T2e — The edition switched on, the inboxes filled** (M3 to M7 to their lanes). Depends on: T2c, T2d. Status: `blocked` (decision 4).

## Inbox

- 2026-12-15 (the town lane, E09 T91f, `town/e09-t91f`; **for E34's town records, nothing now**):
  E18's town tree is built (ADR-0031 point 7; E09 design note §169; the survey's CT-66 to CT-85
  marked). A HotA pack's records are lines and steps (`creatures = [[base, upgrade, ...]]`,
  `dwelling = [line, step]`, `horde = [line, step]`, `week_of = line`) within the engine's
  capacities (15 lines, 4 steps, 32 indexes, 8 growth levels; past one the compile's
  `TownCompileError::Capacity`). **Yours to decide:** `TWN-STUB-28` (L2, Factory's two level-7
  lines: the garrison week's level, a map's random garrison stack and the neutral garrison's rows
  read a level's first line, `TownRecord::first_line`) and `TWN-STUB-29` (L3, the Sea Dog: a
  line's steps are a chain, each above the lower; a branch needs a supersede relation of its
  own); L6 is the adventure lane's (CT-35). HotA's 0x20 maps get their own `TownFormat` row in
  `h3-map`'s `import/town.rs` (12 factions, 215 heroes, the building slots, whether 0x20
  renumbers them, the event's and random stacks' layouts). The harvest writes the tree's shape
  (CT-19). A new building effect is a role (CT-84, HT-46; ADR-0006 tier 3, with the town lane);
  a change to a base record goes through `[[town_override]]`, which since T91f also appends lines
  and buildings (`h3-pack-towns`' format doc).

- 2026-12-10 (the town lane, E09 T88; **for when E34 builds the Cove's record, nothing now**): a
  town record holds its faction's list of names (`[[town]] names = [...]`, TWN-NAM-001: the names
  an unnamed town draws at the new game; `h3-harvest` reads SoD's `TownName.txt`, sixteen rows a
  faction). The Cove's record gives its own list from HotA's (`HotA.dll` or its text tables; not
  read yet, survey `E09-last-rules.md` §1.6); a record without one draws another record's names.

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
