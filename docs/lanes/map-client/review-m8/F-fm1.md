# F-fm1 — the running map and its seat's told facts (E24 M8 T9)

Branch `map-client/e24-m8-t9-map`, head **8d8666298**, green on CI. It holds fm2's
`map-client/e24-m8-t9-turns` up to a8f0b23a5. Record: design-m8 §8.51 "fm1", the log's fm1 entry.
The fixes came in one commit (a66a7d343: they share one packet, `Sighted`); later commits fix what
its first runs showed.

## Per finding

- R3-1: fixed a66a7d343 (tests `an_ally_s_walk_opens_the_viewer_s_map`, `a_new_day_and_the_viewer_s_own_turn_tell_what_no_walk_shows`, `the_host_s_facts_show_once_the_viewer_s_map_waits`)
- R3-2: fixed a66a7d343 (test `another_s_capture_hire_and_a_defeat_show_on_the_viewer_s_map`)
- R3-3: fixed a66a7d343 (the same test, `another_s_turn_tells_its_captures_hires_and_reveals_at_their_place`)
- R3-4, client half: fixed a66a7d343 (test `two_grounds_on_one_anchor_are_both_in_view`)
- R3-5: fixed a66a7d343 (tests `a_hero_sighted_where_another_was_last_seen_is_its_own`, `a_hero_sighted_again_or_where_another_stood_is_its_own`)
- R3-6: fixed a66a7d343 (tests `a_hero_that_boards_out_of_sight_comes_back_in_its_boat`, `a_hero_comes_into_sight_in_the_boat_it_is_told_in`)
- R3-7: fixed a66a7d343 (tests `a_week_s_growth_and_a_creature_month_s_monsters_show`, `a_view_that_starts_with_an_object_added_in_play_shows_it`) | stubbed MCL-STUB-70 (a record drawn on its map's file does not draw an object added in play) and MCL-STUB-71 (an object neither pictured nor drawn from the templates is left out; before, the view was refused; none known)
- R3-8: fixed a66a7d343 (the month's test above)
- R3-9: fixed a66a7d343 (`clients/crates/h3-map-client/src/paint/running.rs`: the running map against its folded view after every turn, whole and grafted message by message; Judgement Day's eight days, scripted games, a loopback server)
- Review list item 5: confirmed, fixed a66a7d343 (tests `a_sign_a_bottle_and_an_event_say_their_texts_in_play`, `a_sign_a_bottle_and_an_event_tell_their_texts`) | stubbed MCL-STUB-14, narrowed: a guarded event's text and rewards (it needs a fight that opens a box before its switch and the rewards' boxes after its return)
- Found on the way: a town revealed or changed in play had its template's picture (fixed, test `a_town_a_reveal_shows_first_is_drawn_by_its_view`); what a battle against the viewer changed was shown before the battle began (fixed in `Loop::ai_on`; no test of the order itself, only of the counts it rests on, `a_record_s_battles_the_viewer_defends`)

Only R3-1, R3-2 and R3-3 were seen failing before their fix. The tests of the others were first run with the fixes in.

No question asked (MCL-Q163 to Q166 free), MCL-STUB-72 free.

## Gates

- CI, clients workflow run 50969396858 on 8d8666298: success (fmt, clippy, every test, cargo-deny, coverage 100 % lines and regions).
- With the installation, by hand: `paint::running` and fm2's two graft tests: 9 of 10 on 753049cbd; the tenth, the texts', was a fault of its script and its set-up, fixed, passed alone on the code of 8d8666298.
- `h3map.py drawn --only`, the 20 recordings played from an engine record (`game-*`, `battle-*`, `seat-*`): every frame the same.
- check-docs, check-stubs, check-exe-map, check-lane: ok.
- **Not run:** `drawn` in full, `verify-once.sh`, the scoped verify (the lead's), and **every window runner**: the new code in `window.rs` never ran in a window.

## What to look at in the runs on the merged branch

- `judgement-day.online.window.sh`: "the headless loop's check of the whole view the same" in Red's report: it runs the view again from its start with the facts given in between (`Hosted::learnt`). A difference there points at the block before "The host's dialog asked" in `window.rs`, or at `Loop::learn_now`.
- `defend`, `battle`, `duel`, `levelup`, `quick` `.online.window.sh`: another player's battle against the viewer begins before its flags and lost heroes show; its mark counts the new ends (`Defended::moves` can be one higher than before).
- `town-build.window.txt`, `town-ship.window.txt`, `town-portal.window.txt`: tiles opened by a build or a cast appear once the town screen closed or the hero landed.
- `drawn` in full: the situations of finds and events (`rewards` now shows a text without a picture in a box of its own) and any with a town newly in sight. Expected: nothing changes.

## For the other builders

- `NextTurn` and `End` have a field `told`; `Minimap` and `Draw` a field `fogged`, `Draw` also `added`; `Owners` holds `Option<u8>` (none: no owner). A struct literal without them does not compile.
- Any new told fact goes into `timeline::Sighted` (`engine::changes::object_told` for an event), nowhere else. fm2's `own_event` and `ToldArt::holds` are gone: R5-2 is carried by that packet; fm2's tests adapted.
- A command of another player's with no step in sight is an end of its own in its turn, no longer the next table's.
- `Hover::laid`, not `Hover::base`, where a visit is laid out on an object that may have been added in play.
- A situation's sign, bottle or event takes `message = "…"`.

## Gaps of the engine's facts

- An ally's hero that comes out of its town's garrison is missing from the viewer's observation (seen by a probe: Red's view without hero 1 after its ally's `town heroes 0 leave`). `h3_adventure`'s `leave` and `swap` (`town/rows.rs`) tell `HeroSighted` only to those not named, and `GarrisonLeft` in `fold.rs` places a hero only from the viewer's own garrison heroes. Needed: for a named viewer that is not the owner, the `HeroSighted` and `HeroStepped` the others are told. Not in any lane's inbox yet.

## Left behind

- `map-client/fm1-cov-tmp` on GitHub: my scratch branch (a changed `check.sh` that printed the uncovered regions). Deleting it was refused (HTTP 403) and I did not try another way: someone with the right must delete it. It must not be merged.
