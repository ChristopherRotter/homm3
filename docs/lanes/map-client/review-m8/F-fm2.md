# F-fm2: the others' turns, the grafts, the screens on another's turn, the view's clock

Branch `map-client/e24-m8-t9-turns`; design-m8 §8.51 "fm2"; log "M8 T9 fm2". Commits by subject:
**A** "a graft lays the record against the live part at 0; a walk's battles in order", **B** "the
screens as the turn passes, …", **C** "R4-4 left to M6's closure".

| Finding | Outcome |
|---|---|
| R4-1 | fixed A (`play::tests::graft::the_others_turns_graft_on_after_the_view_drew_…`; fails without either half: the objects, the facings) |
| R4-2 | fixed B (`play::tests::screens::a_town_lost_under_a_waiting_town_screen_ends_it`) |
| R4-3 | fixed B (`run_outs::a_day_s_towns_are_its_own_…`, `…a_day_whose_selection_…`, engine `a_viewer_s_turn_tells_its_towns_choices`) |
| R4-4 | not fixed here: M6's `f8b1e8bba` (branch `e24-m6-t8-host`, unmerged) fixes it whole, the town screen, the hero screen and the host's dialogs too; mine taken out again (C). Open on this branch until M6's is merged |
| R4-5 | fixed B, in the window (no unit test: `window::run`) |
| R4-6 | fixed B (`screens::a_town_lost_…` for the town, `tests/hero.rs` `of_type`, the asks in `clicks`, `notices`, `waiting`) |
| R4-7 | fixed B (`run_outs::a_hotkey_held_as_the_time_runs_out_…`) |
| R4-8 | fixed B (doc) |
| R5-2 | fixed B (`graft::a_find_the_view_never_closed_…`, engine `what_the_viewer_s_own_commands_took_…`, `flags::a_find_s_marks_…_as_the_time_runs_out_…`) |
| R5-3 | fixed B (`run_outs::a_turn_run_out_before_the_view_began_it_…`: the loop's half; the window's telling has no unit test) |
| R5-7 | fixed B: the runner, RUNNER |
| R6-2 | fixed A (`defends::a_network_game_s_attacker_attacks_again_in_the_same_walk`, one graft and two) |
| R6-4 | fixed B in the window (`run_outs::the_time_left_is_the_running_timer_s`; the seek has no unit test) |
| R6-5 | fixed B (`a_hidden_battle_s_question_over_the_wire_…` extended) |
| Item 14 | MCL-Q167 (the expiry's box over the next turn), MCL-Q168 (time spent before the view began the turn); built as before |
