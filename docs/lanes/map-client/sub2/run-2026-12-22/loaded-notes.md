# loaded: notes
- Shape settled: the ENGINE lets the system's HandOver/TakeOver past another player's level-up hold (h3-game command.rs `apply`/`held_as`), as QuickCombat already passes it. Session's queue rejected (would need a journaled pending seat).
- Session: saving.rs `hands` loses its Answer loop; game.rs `due` under hold hands over any overdue seat; clock.sync must not restart the hold's time at a hand-over. `forsaken` keeps its answer (comment fixed).
- Client: Resign no more refused WaitingForLevelUp -> `Linked::Held` dead (map-client leave.rs, h3-map-view clock.rs, clients/text map.gone.held).
- Stale shared docs to report: ADR-0017 lines ~517,637,665; 06-security ~580,666,845,850.
- Fixtures: P0's own level-up `rewards-stone-guard-s1` cmd 1; P1's in P0's turn `garrisons-won-s1` cmd 12, `builds-siege-s1` 15.
- groups are single-player in built games: no battle/trade open under another's hold.
## Done
- tests written (h3-game level_ups, h3-protocol game_loaded/leave/clock), engine one seen failing
- engine (command.rs passes_hold) + session (saving, due, clock) built; next: h3-protocol lib tests, h3-map end property, server test, client Linked::Held removal, docs/catalog
- server test in h3-server/src/tests/loads.rs written; run it
- committed 1 (engine, session, server test, catalog); client dead branch removed (clients check ok), uncommitted; next: clippy both workspaces, tests, coverage, docs
- commit 2 pushed (client). running: llvm-cov h3-game+h3-protocol (/tmp/cov.log, /tmp/cov.json); then h3-server tests, h3-cli replays, clients tests, cargo check workspace, xtask checks, docs (design-m8 8.63, log-m8, server QUEUE)
- commit 3 pushed (docs). coverage h3-game/h3-protocol: no uncovered merged segment. running /tmp/g1.sh: server, cli replays, h3-map, sim/files, clients tests, xtask checks; then report
- all gates green; report next
