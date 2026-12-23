# T9's reports, what the integrator needs

## compare (map-client/e24-m7-t9-compare, 2ddde1cdd)
Built: town luck under the Hourglass 0, the town's own garrison the Fountain's +2, descriptions with the Tavern, Brotherhood, Fountain; a Dismiss disabled on another's turn leaves nothing drawn; a garrison hero has no list frame (`hero.rs`: `Screen::place` an `Option`); a right press on a disabled Transformer button; its modal type dialog's clock; mouse moves during a switch at its end (`Switch::moves`); the hover before a held description; the sent hero's path, Sleep and Cast buttons (`MCL-STUB-212` narrowed).
Play situation `conflux-play`. Recorded: `build-keys` 39/39, `transformer-right` 18/18, `rampart-luck` 33/33, `tavern-hire-visit` 24/24, `list-arrow-switch` 20/20 (its two runs differ by 1 ms of input delivery: TRAPS).
Played: `--engine` 71 exact, 18 expected, 0 unexpected. Not repeated after its last two switch-end changes: `town-university`, `town-gate`, `town-dialogs`; not run: coverage, check.sh.
Q334 (a start without a hero), Q335 (the Upgrade's price on the current player's treasury): ours kept for hidden information.
Conflicts: press: `sequence.rs` (a switch's end: press's queue holds the other inputs, its `Switch::moves` the mouse's), `services.rs`, `town_play.rs`, `town_frames.rs`; ally: `hero.rs` (`Screen::place` is an `Option` in both), `town_play.rs`; all: `sequences.toml`, `drawn.txt`, `map.toml`, the ends of design-m7 and log-m7.
Review list: the four 2026-12-22 bullets go (§7.99); 7-3, 7-4, 7-19, 7-24, 7-25, 7-29, 7-30, 7-31, 7-33 "settled, §7.97".
