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
| R5-7 | fixed B: the runner tells the time left (59348, 59125, 45468 ms) and Blue's line, both seen in a window; the runner as a whole still fails or is unproven, see Gates |
| R6-2 | fixed A (`defends::a_network_game_s_attacker_attacks_again_in_the_same_walk`, one graft and two) |
| R6-4 | fixed B in the window (`run_outs::the_time_left_is_the_running_timer_s`; the seek has no unit test) |
| R6-5 | fixed B (`a_hidden_battle_s_question_over_the_wire_…` extended) |
| Item 14 | MCL-Q167 (the expiry's box over the next turn), MCL-Q168 (time spent before the view began the turn); built as before |

## Gates

- GitHub `clients.yml` run 50951852241 on `a8f0b23a5`: success (fmt, clippy, tests, cargo-deny, coverage 100 %).
- Local, with the original data: `h3-map-client` 208 passed, 0 failed (after `master` b500055c5 was merged in).
- `h3map.py drawn --only`, release build of `a8f0b23a5`: game-walk, -day, -week, -finds, -asks, -level, -flags,
  -boats, -ai, -ai-boat, seat-defend-hero, -town, -level: every frame the same.
- Window runners: `quick.online` and `defend.online` pass; `judgement-day.online`: **failed** at `a8f0b23a5`, not through this branch: Red's
  day-1 walks and chat line never happened. The map's day-1 event's box (M7 T8b, `b5f67e4b4`, 2026-12-17) opens Red's
  turn and takes the inputs; the command file is older. An Enter added in the commit after `a8f0b23a5`; **that fix has
  not been run** (my queued run was dropped as the lead asked). `map-client/e24-m8-t8a2` at 5c3ca01a7 has the old file.
- Not run, as the lead asked: `verify-once.sh`, `check.sh`, the full `drawn`, the scoped verify.
- No unit test (they sit in `window::run`): R4-5, R5-3's telling, R6-4's seek and the hot seat's held timer. No
  runner has a hidden battle in a *timed* game, so the held timer was not seen in a window either.

## What the other builders must know

- `Steps::defend` (an `Option`) is now `Steps::defends` (a list); `AiTurn::defends`, `Mark::defended` with it.
- New fields: `NextTurn::towns`, `Played::towns`, `TownAsked::door`, `HeroAsked::id`. New on `Session`: `towns`,
  `hidden_battle`. New script line: `<player> say <text>` (`Step::Say`), headless `connect` only.
- A live record is laid on `Painter::at_0`, never on the live part as last drawn (worth a TRAPS line).
- When one graft tells two battles only the first is loaded ahead (T8a's queue of fights).
- Merging M6's `e24-m6-t8-host` (`git merge-tree` against 7b18e5276): small conflicts in `play.rs` (keep both mod
  lines), `play/tests/town.rs` (keep `with_drawn` as the base, `with_game` on it), `town_play.rs` `tick` (M6's, with
  the tavern pass and my `list_moved` check kept), `docs/stubs.toml`. `e24-m6-t8-map`: import lines only.
- Seen, not fixed: a town the viewer takes in its own turn cannot be chosen from its slot until its next day.
- Provisional: a waiting town screen ends when *any* of the viewer's towns is lost (the original not read).
