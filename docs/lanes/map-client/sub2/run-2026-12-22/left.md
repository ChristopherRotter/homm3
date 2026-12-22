# Worker "left": E24 M7's leftovers: MCL-STUB-206, MCL-STUB-207, R8 (a)

Checkout `/home/claude/wt-left`, branch `map-client/e24-m7-leftovers` (made, at `master` b500055c5).
Design §7.82 to §7.84, log "M7 leftovers", ids MCL-Q325 to Q329, MCL-STUB-215 to -217.

In this order, each its own commit(s):
1. **MCL-STUB-206**: the hall's kingdom resource bar's boxes (its block in `docs/stubs.toml`;
   design-m7 §7.8, §7.25, §7.28, §7.62): `hall_dialog_proc` shows a resource's area's Help.txt long
   text as an OK box at a left press and a held box at a right press. Read it, record a sequence
   with both over the hall (place, cursor, the hall's status bar, press and release), twice; draw
   them exact (`Screen::hall_input`, `Kit::compose_hall`), in play too with a test and, if cheap,
   the press in an existing play game; lift the stub (marker and block).
2. **MCL-STUB-207**: the replay's `--engine` build's visit (its block; §7.59, §7.60): the engine
   game's setup holds the garrison hero in the town's garrison (`town_frames::heroes`), and the
   replay gives the visit from the build's events as play does (`town_play::levels::visiting`):
   `hall-build-scholars --engine` and `hall-build-stables --engine` exact or with every difference
   explained; `played_town_sequences` takes them; lift the stub.
3. **R8 (a)** (sub2/QUEUE.md, T8's "Left"; §7.21, §7.63's "Open"): at an opening the original gives
   the Vortex's box to the town's owner and the other visit boxes to the hero's owner, each when
   that player is human here (every human in a hot seat); ours the viewer's own hero's alone. Read
   it again, build the original's rule from the engine's events as far as the viewer is told them
   (never leak what the view hides); what the view cannot tell is an `MCL-Q<n>` with a
   recommendation. Tests.
4. **The review's findings** of T6e1 and T6e2 (a reviewer reads them beside you): the runner sends
   them to you by message when they are ready; fix the confirmed ones, or say why not.

Two other workers build the market (T6e3) and the Castle Gate (T6e4) beside you in `town_play.rs`,
`town/sequence*.rs` and `town_frames*`: keep your changes local. The first day's boxes
(`town::fired`) and the Upgrade's offer belong to a fourth worker (R6): leave them alone.
