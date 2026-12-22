# F-fs2: the setup phase and the session, server side (M8 T9)

Branch `map-client/e24-m8-t9-setup` (worktree fs2); protocol **v152**; design-m8 §8.51, "fs2".

| Finding | Outcome |
|---|---|
| R7-1 | fixed 51159e88b (the session), 9b7cfc0e3 (tests `what_waits_behind_the_file_is_the_whole_games_to_answer`; `game_seats`) |
| R7-2 | fixed 9b7cfc0e3 (`a_game_in_setup_begins_and_its_slots_play_it`: a line and a change on their way as Begin is asked) |
| R7-3 | fixed 51159e88b (`a_players_record_goes_with_it_when_its_colour_changes_hands`) |
| R7-4 | fixed 9b7cfc0e3 (`the_host_begins_on_the_originals_conditions`, `a_begin_ends_with_a_slot_or_its_host`: size 0 and no map is `NoSelection`) |
| R7-5 | fixed 9b7cfc0e3 (`[limits] lobby_listing_ms`; `a_connection_without_a_hello_or_a_game_is_cut_off`) |
| R7-6 | fixed 51159e88b: (1) `SetupLook` and `last`, (2) `MapGameInfo::setup`, (3) `SetupColours`, (4) the line in §8.51 and `wire/setup.rs` (not in the epic: not mine to write) |
| R7-7 | fixed 51159e88b (`a_request_after_the_selection_sends_its_heroes_no_more`) |
| R7-8 | fixed 9b7cfc0e3 (the inbox behind the file; a stop and restart after Begin; the expiry in a server of its own) |
| R7-9 | review-list: names are their players' word, an account's too; a host cannot empty a slot. No per-address slot bound: an address has at most 8 connections already, and fewer slots would refuse a household |
| R7-10 | fixed 9e799cd95 (the first duration: `the_host_sets_the_options_and_its_panel`, `a_rules_turn_is_a_record_of_the_durations`); review-list: a begun game takes no spectators and its replay is never listed; the operator's turn is no ceiling |
| R6-3 | fixed 9e799cd95 (`a_setting_during_a_level_up_does_not_give_its_time_again`) |
| R6-6 (server) | fixed 9e799cd95 (`a_turn_run_out_in_its_battle_tells_no_turn_for_the_level_up_after_it`) |
| R6-8 | fixed 9e799cd95 (`a_hidden_battles_commands_leave_the_chess_clocks_as_they_were`) |
| R5-5 (server) | fixed 9b7cfc0e3 (`[limits] lines_per_second` 3, `Refusal::TooManyLines`; `a_connections_lines_are_bounded`) |
| R3-4 (server) | fixed 9e799cd95 (`two_grounds_on_one_anchor_are_each_told_with_their_picture`, the world view's test). **The client's half is open**: `sighted_told` in `h3-map-view/src/engine.rs` (told to the lead) |
| R1-9 (server) | not a bug: the server's numbers saturate (`Viewer::post`), 2^32 messages away |

The four tests of 9e799cd95's session fixes were seen to fail with the fixes taken out.
No questions, no stubs (MCL-Q156 to Q159, MCL-STUB-66 and -67 unused).

## Gates

- `ci run ci` on 09740bd6e, run 50955299683: **success** (gates, coverage, replays, bench). One before
  it on 4f8fe8ca9 failed at `check-arch` alone (a field named `sort`; now `SetupLook::key`).
- `cargo xtask verify --scope server --summary --with-original-data --only original-data` on 09740bd6e:
  PASS (93.6 s). `xtask check-lane --cross-lane`: ok.
- **Not run:** `clients/`, by the lead's word. This branch changes two fixtures there
  (`h3-map-client/src/remote/tests.rs`, `setup: None`), never compiled here.
- The head after it is docs only (§8.51's wording, the log), checked with `check-docs` here.
- fs1's 82bb140f6 and `master` b500055 are merged in.

## For the other builders

- Clients: `Refused { TooManyLines }` answers a line past 3 a second; a second `SetupBegin` is
  `SetupBeginning` (not `UploadOpen`); a first list with no selection before it, or a further piece,
  is answered by a state to the host alone, so a guest hears the list or the heroes without one.
- Heroes: hold them apart; `first` replaces, else adds; a state without a selection drops them.
- `SetupColours` names every slot: build it from the last state, or a joiner's colour is taken.
- A run-out turn is told no `GameTurn` after its battle: do not wait for one.
- The web lane's TRAPS.md says a connection in no game closes after 60 s "whatever it sends": since
  v152 `ListGames` puts that off, up to an hour. For its inbox.
- The server lane's HANDOFF names `PROTOCOL_VERSION` 150: now 152; two new `[limits]`.

## `docs/06-security.md` (a shared path: the lead's pull request)

1. In "Bounds, all configured", after the lobby's deadline: "a connection in no game that keeps
   asking for the games stays longer than `lobby_timeout_ms`, to `lobby_listing_ms` (an hour; E24 M8
   T9): it holds one of its address's places meanwhile, as one that dials again would; chat lines
   passed on per connection (`lines_per_second`, 3), one beyond refused (`TooManyLines`)".
2. In "The chat", its last sentence: "The connection's message rate bounds it, and since v152 a rate
   of its own (`[limits] lines_per_second`, 3; `TooManyLines`), kept by the connection's task before
   the game has the line, in a game in setup too."
3. In "The setup phase": the head's "protocol v150 and v151" becomes "v150 to v152" and "§8.42 to
   §8.44" gains "and §8.51"; then:
   - for "(the slots, the records by colour, …) told whole to every slot at each change": "(the
     slots, each with its own record, the computers' records by colour, the difficulty and duration,
     the selection, the list's look) told whole to every slot at each change, and to its sender alone
     when an accepted request changes nothing";
   - for "a colour given to a slot": "the slots' colours (all eight in one request, judged whole)";
     after it: "at a selection and a join the server gives the colours itself";
   - after "a refusal changes nothing and tells nobody else": "**What a small request draws:** the
     host's list and the selected map's heroes are told once, when the host sends them and to a
     joiner, never with a state; a state is under 3 KB with
     every slot held and its name at its bound, eight at most a request";
   - in "Begin": "the setup's own conditions are judged before the upload's; a join that waited
     behind the judged file is refused by the game it became (`NoSuchGame`) and its connection
     unbound";
   - to the tests: "`a_request_after_the_selection_sends_its_heroes_no_more`,
     `what_waits_behind_the_file_is_the_whole_games_to_answer`, `a_connections_lines_are_bounded`".
