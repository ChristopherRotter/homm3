# T9's reports, what the integrator needs

## compare (map-client/e24-m7-t9-compare, 2ddde1cdd)
Built: town luck under the Hourglass 0, the town's own garrison the Fountain's +2, descriptions with the Tavern, Brotherhood, Fountain; a Dismiss disabled on another's turn leaves nothing drawn; a garrison hero has no list frame (`hero.rs`: `Screen::place` an `Option`); a right press on a disabled Transformer button; its modal type dialog's clock; mouse moves during a switch at its end (`Switch::moves`); the hover before a held description; the sent hero's path, Sleep and Cast buttons (`MCL-STUB-212` narrowed).
Play situation `conflux-play`. Recorded: `build-keys` 39/39, `transformer-right` 18/18, `rampart-luck` 33/33, `tavern-hire-visit` 24/24, `list-arrow-switch` 20/20 (its two runs differ by 1 ms of input delivery: TRAPS).
Played: `--engine` 71 exact, 18 expected, 0 unexpected. Not repeated after its last two switch-end changes: `town-university`, `town-gate`, `town-dialogs`; not run: coverage, check.sh.
Q334 (a start without a hero), Q335 (the Upgrade's price on the current player's treasury): ours kept for hidden information.
Conflicts: press: `sequence.rs` (a switch's end: press's queue holds the other inputs, its `Switch::moves` the mouse's), `services.rs`, `town_play.rs`, `town_frames.rs`; ally: `hero.rs` (`Screen::place` is an `Option` in both), `town_play.rs`; all: `sequences.toml`, `drawn.txt`, `map.toml`, the ends of design-m7 and log-m7.
Review list: the four 2026-12-22 bullets go (§7.99); 7-3, 7-4, 7-19, 7-24, 7-25, 7-29, 7-30, 7-31, 7-33 "settled, §7.97".

## sound (map-client/e24-m7-t9-sound, eb55a5f71, from master 54e5d3738)
`h3_ui::press::VOLUME` (64), `Cue::Effect { name, volume }`, `Cue::effect(name)`; `Loop::before_visit`, `Loop::walk_end_music` at every end of a visit; a key's step the reverse. Design §7.102.
Conflicts: press: `audio.rs`, `dialogs.rs` (its `.map(Cue::Effect)` becomes `.map(Cue::effect)`), `sound.rs`, their tests, `play/tests/town.rs`, `sounds.toml`; M6's and M8's branches in `master` since: `timeline.rs`, `timeline/tests.rs`, `timeline/defend.rs` (`self.again = false` is now `self.due = Due::None`).
Not run: `battle-won`, `battle-mine`, `seat-human-hero`, `seat-human-town`, `seat-defend-town` drawn (they need `h3` and `h3-server` in the root's `target/debug`: build them, run them), coverage, `h3-client`'s tests.
Review list: the press volume's and the terrain track's bullets "built as the original's, §7.102".

## ally (map-client/e24-m7-t9-ally, b418c9efd, cross-lane; protocol v160 to renumber)
An ally's garrison hero's screen read-only while you visit his town, an ally's visitor selected only; the book offered to an ally's visitor; a hot seat's ally's boxes and level-ups (MCL-Q325 (b)); a garrison hero without a list frame (`hero_play`: `Screen::place` an `Option`, as compare's). TWN-VEW-009. Q330/STUB-221, Q331/STUB-220, STUB-219.
Recorded: `ally-hero` 29/29, `ally-garrison` 23/23, `ally-book` 12/12, `garrison-hero-screen` 11/11, guild still `castle-ally`. Games `town-allies`, `town-ally-garrison` (`--humans 0,1`, `PLAY_LIMIT=600`). `town-ally` not run.
Conflicts: `book_play.rs`, `hero_play.rs`, `tests/town_played.rs`, `h3-game/src/town/screen.rs`, in h3-protocol `lib.rs`, `map/game.rs`, `map/game/query.rs`, `wire/game.rs`, `wire/game/query.rs`, `tests/wire.rs`, `tests/game_query.rs`; docs: OPEN-QUESTIONS, QUESTIONS-ANSWERED, design-m7, log-m7, `town.toml`, `stubs.toml`, sub2's HANDOFF, the server's QUEUE.

## press (map-client/e24-m7-t9-press, b32343853)
Held buttons (`town/sequence/held.rs`), boxes by their own buttons, the hero's own portrait, the show's wait for `buildtwn` (2.41 s, at most 4 s), the Transformer's sound cut (`Cue::EffectEnd`), the town list by the towns' tiles (item 12, `viewer_towns`; `MCL-STUB-216` a town taken later). Beside the list: buildings, bar, hall and Transformer slots act at the press; input during a switch or a show is queued; a hover after every release.
Recorded: `hold-list`, `-hall`, `-split`, `-smith`, `-transformer`, `-fort`, all exact. Item 12 moved Ashford (`castle-hall`, `ship-play`, `visit-play`) and Fenhollow (`levels-play`) to the second list slot: five game scripts changed; compare's and ally's own new games and sequences made before it may click the old slot.
Conflicts: ally: `played.rs`, `town_played.rs`, `sequences.toml`, `stubs.toml`; compare: `sequence.rs` merges without a marker but both act at a switch's end (check by hand); master: `audio.rs`, `play/tests/town.rs`, `sound/tests.rs`, `h3-protocol`.
Review list: 7-1 (held buttons, the show's wait, the Transformer's sound) built §7.89 to §7.91; 7-11 (portraits, OK boxes) built; 7-30's split mode void; T3a1's "taken at the release as a click" and "a press over an OK box its OK" no longer hold.
