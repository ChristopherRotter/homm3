# Worker "gate": E24 M7 T6e4, the Inferno's Castle Gate over the town screen

Checkout `/home/claude/wt-gate`, branch `map-client/e24-m7-t6e4` (made, at `master` b500055c5).
Design §7.78 to §7.81, log "M7 T6e4", ids MCL-Q320 to Q324, MCL-STUB-212 to -214.

The user chose to include it (2026-12-22). A click on an Inferno's building 22 opens the town list
dialog M6 built shared for Town Portal, in place of `Notice::TownWindow`:
- sub2/QUEUE.md's inbox entry of 2026-12-15 (`h3_ui::town_gate`, `Caller::CastleGate`, its layout
  `[town_gate]`, what the gate needs: JKTEXT 40 and 41 with keys of their own, the rows, Cancel, OK,
  no visitor's GENRLTXT 127) and the one of 2026-12-11 with design-m8 §8.25's table (another
  player's turn: OK never enabled); design-m6 §6.28 (its last point) and `cast_play`/wherever M6
  hosts it for Town Portal.
- Read in the executable: `town_screen_proc`'s building 22 case for an Inferno,
  `town_castle_gate_click`, `town_castle_gate` 0x5D8480 whole (the visitor relocated, the screen's
  town changed: which redraws, fades, music, the arriving town's visit boxes and level-ups
  0x5D8686, 0x5D86B3, the town list's selection), `town_gate_dialog_create` 0x5C1AB0 and its proc.
- The engine: `TownCommand::CastleGate { town, target }` (E09 design §145, TWN-CGT-001,
  `TWN-QUIRK-29`), its events (`HeroTeleported`, the arrival's learning and visits, `Switch`'s
  learning since T90). The listing of targets is the engine's or the view's: no client rule table.
- design-m7 §7.65 to §7.72 for how a service window is modelled (`town::sequence`), hosted
  (`town_play::Hosted`), replayed (`town_frames`), recorded (situations, `sequences.toml`, the
  runbook) and played (`h3play.py`); §7.13, §7.19, §7.20 and §7.56 for the switch between towns;
  §7.21, §7.55 for a visit's boxes and level-ups; §7.23, §7.24 for telling the map at the close
  where the screen's heroes are (a hero that left by the gate must stand at the other town's
  entrance on the map).
- Record: the dialog with two or more target towns (rows selected, scrolled if the count allows,
  Cancel, Escape), a jump with the hero shown in the other town, the no-visitor box; each twice with
  the same timeline. Then ours exact, then a play game (`town-gate`) and installation-gated play
  tests, another player's turn, `Hosted::cancel`.

Another worker builds the market's screens on `map-client/e24-m7-t6e3` beside you in the same
files (`town_play.rs`, `town/sequence*.rs`, `town_frames*`): keep your additions in own modules
where the code's shape allows (for example `town_play/gate.rs`), so that only `match` arms meet.
