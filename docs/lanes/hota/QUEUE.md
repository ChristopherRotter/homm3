# HotA lane — QUEUE

Pre-refined tasks of the hota lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E34-hota.md` (M1 and M2 closed; M3 to M7 released, decision 13). This lane's batch is **H**:

- **H1 — The skills' numbers.** *Scope:* a `shared/` pull request with the pack format's next version (`[[secondary_skill_override]]`: `basic`, `advanced`, `expert`, in `h3-content`, `h3-pack`, `packs/README.md`, as T2d2's #1871); then the numbers of HT-40's sixteen skills read in `HotA.dll` (the skill tables behind the getters `hero_*` in `docs/exe/map.toml`, 0x63E9C8 to 0x63EA98), compared with `SSTRAITS` and the wiki, harvested as overrides. What is no number of a term the engine has becomes an `[[unbuilt]]` row for B8 or A2.7. *Acceptance:* the pack matches the installation, SoD's hashes stay. *Status:* `ready`, **first: two lanes wait for it**.
- **H2 — The closure of E34.** *Scope:* the epic's. *Depends on:* every batch. *Status:* waiting.
- **While the batches run:** `docs/exe/hota-map.toml` written anew when a reading finds a gap; the epic's batch table kept up to date (a batch's state, its merged pull requests); questions of the other lanes about `HotA.dll` answered in the survey.

## Inbox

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
