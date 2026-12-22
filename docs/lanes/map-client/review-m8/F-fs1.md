# F-fs1: a host's map on the server (R2)

Branch `map-client/e24-m8-t9-store`; code in 33b51af (h3-protocol's texts) and 0500ed5 (h3-server).
No wire change (protocol v151). **The whole journal's format is 3** (1 and 2 still read).

- R2-1: fixed 0500ed5 (tests `a_map_of_the_same_content_hash_takes_no_other_games_file`,
  `a_journal_and_a_store_of_format_2_restore_and_no_upload_takes_the_file`,
  `a_journal_whose_game_starts_as_another_is_void`, `key::tests`). Confirmed by a real pair: a second
  file of a given content hash takes half a second to compute. Named by SHA-256 now.
- R2-2: fixed 0500ed5 on the server, the import unchanged (test
  `a_map_of_more_heroes_or_towns_than_a_game_has_is_refused_before_its_import`).
- R2-3: fixed 33b51af, 0500ed5 (test `a_games_texts_are_kept_as_far_as_they_are_told`).
- R2-4: fixed 0500ed5 (test `an_uploads_pieces_are_paced_outside_the_message_rates_and_its_time_runs_out`).
- R2-5: fixed 0500ed5 (tests `an_upload_that_brings_no_piece_ends_and_leaves_the_lobbys_deadline`,
  the places' in `net`).
- R2-6: fixed 0500ed5 (test `a_journal_that_does_not_read_keeps_every_stored_map`).
- R2-7: fixed 0500ed5 (tests `a_replacement_that_fails_leaves_no_part_and_what_was_there`,
  `a_stop_and_the_start_remove_the_stored_maps_no_journal_names`). The sync of a new `maps/` has no
  test: only a power loss shows it.
- R2-8: fixed 0500ed5 (tests `a_map_is_judged_as_the_game_it_then_is`,
  `a_stored_map_whose_start_fails_at_another_seed_still_gives_its_game_back`,
  `an_offered_maps_game_that_does_not_start_is_told_and_gone`). An operator's `[[map]]` is still
  checked at the seed 0 alone; a game of it that then does not start is logged now, its creator
  still hears `Goodbye { Shutdown }`.
- R2-9: fixed in part 0500ed5, `[limits] replay_maps_bytes` (test
  `the_oldest_replays_lose_their_maps_past_the_bytes_kept_and_stay`); review-list for the rest.

Ids used: none (no question, no stub).

## Review list (visible provisional choices)

- A host's map: at most 256 towns; inflated 4 MiB by default (was 16 MiB).
- An upload that brings no piece for 10 s ends (`host_map_piece_ms`).
- The maps beside the archived replays: 1 GiB for the listed and 1 GiB for the closed; beyond, the
  oldest replays lose theirs and stay. A client can still push other players' replays out of the
  archive by its count (`replays_kept`), and nothing bounds `<data>/void/` (the README says so).

## Lines for the shared documents (not written by me)

`docs/06-security.md`, "A host's map":
- "inflated within `host_map_bytes` (16 MiB)" -> "(4 MiB by default; at most `h3_map::Limits`' 16)".
- "paced by `host_map_upload_rate` (1 MiB a second: ...)" -> add ", each piece a whole `max_frame`
  whatever it holds"; "the whole within `host_map_upload_ms` (60 s)" -> add ", each piece within
  `host_map_piece_ms` (10 s) of the last; an upload that ends without a game leaves the lobby's
  deadline as it was".
- after "Any refusal ... tells the kind, not the reason.": "A map of more heroes than the rules have
  hero types, or of more than 256 towns, is refused before its import, whose cost grows with their
  product; the game that must start is the one its players then get, its seeds drawn before."
- "An accepted map is stored by its content hash and its journal names it" -> "An accepted map is
  stored under its SHA-256 (the content hash is FNV-1a, which a client can collide) and its journal
  names it so; a restore checks the game's first state hash before the re-run"; "the file goes with
  the last journal that names it" -> add ", never while a journal does not read".
- "the archive keeps the file beside the replay and drops it with it" -> add ", or past
  `replay_maps_bytes`".

`docs/adr/0018-server-and-protocol.md`, point 12, after its amendment of 2026-12-05: "*Amended
2026-12-22 (E24 M8 T9, review R2-1):* the stored file and the journal name the map by the SHA-256 of
its bytes (the whole journal's format 3); a journal of format 2 still reads its map under the
content hash. The content hash stays the map's identity in replays and on the wire. A restore
compares the rebuilt game's state hash with its journal's first line before the re-run."

## Gates (on the merge with `master` b500055; only docs changed since)

- `heavy cargo xtask verify --scope server --summary --with-original-data`: PASS fmt, clippy,
  check-arch, check-rules, check-stubs, check-docs, check-exe-map, clients-lock, test, coverage,
  bench-check, doc-drift, original-data; SKIP deny (CI's), determinism, ffi-smoke; FAIL check-lane,
  by design on a cross-lane branch.
- `cargo xtask check-lane --cross-lane`: ok. `b cargo check --workspace --all-targets`: ok.
- Not run: `cargo deny` (`sha2` is MIT OR Apache-2.0 and was in Cargo.lock through ed25519-dalek).
- Not measured: the old import's time for 32 768 heroes and 32 768 towns (the finding's is an
  estimate); the bound makes it unreachable for a host's map.

## What the others must know

- **fs2, t8a, whoever tests the store:** `host::file(data, Key::of(&bytes))` in place of the content
  hash; `registry::accept_host_map(shared, (rules, computers), bytes)`; `host::accept` takes
  `(bytes, computers)`. `host::begin` and `begin_host_map` are unchanged.
- **A test that rewrites a whole game's journal** (another seed, difficulty or players) must set the
  first line's `final_hash` to the new start's state hash, or the restore voids it
  (`tests::whole::reseeded` shows how).
- **Clients:** no change needed. An upload must send its next piece within 10 s, in full pieces to
  be fast; a host whose map is refused keeps the lobby's first deadline (60 s from its hello), so a
  refusal late in it is followed by `Goodbye { IdleTimeout }`.
- **Operators:** journals of format 3 do not read on an older server. A configuration whose
  `host_map_upload_rate` only just fitted `host_map_upload_ms` is refused at the start now (about a
  third more at the default frame); `host_map_bytes` is 4 MiB unless set.
- **Shared files touched:** `Cargo.toml` and `arch.toml` (`sha2`), one entry each.
- **The server lane's HANDOFF** should name the journal's format 3 and the two new limits.
- **Trap:** the tests' data directories are all `/tmp/h3-server-*`, every builder's alike: never
  remove them by that pattern while others test; remove your own by name.
