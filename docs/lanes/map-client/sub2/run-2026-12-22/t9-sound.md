# Worker "t9-sound": T9's items 1 and 7 (the press sample's volume; the terrain's track at a walk's end)

Checkout `/home/claude/homm3`, branch `map-client/e24-m7-t9-sound`, from `origin/master` 54e5d3738 (M8's sound
work, #1800, is in it: design-m8 §8.53, `audio.rs`, `h3_map_view::sound`). Design-m7 §7.102, log "M7 T9: the
volumes", ids MCL-Q344 to Q346, MCL-STUB-230, -231.
1. `button.wav` plays at volume 64 of 127 in the original (0x4568B8; the battle client has 0x40): ours at
   full in every map and town dialog, because `Cue::Effect` carries no volume. Look first what #1800
   already changed. Give a sample its volume in the cue (every `button_press` of the ledger; look in
   the executable whether other samples these dialogs play have a volume of their own and take those
   too), through the setting as #1800's volumes; the reports and cue files keep their readable form;
   the drawn captures and play games do not move.
7. At a walk's end the terrain's track is asked for **after** the last tile's visit (0x408153), ours
   before (design-m7 §7.63, §7.64; T8c's `Cue::Again`). Settle it in the code once more (a visit that
   opens a town, a dialog, a battle), build it, and check that T8c's case (a walked-in town's quick
   close keeps the town's track) still holds.
Rows of `docs/exe/sounds.toml`; `exe.py sounds --check`. Tests of both. The review list's lines are
the runner's. Set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` for every build; disk is tight (about
15 GB for all): keep your target under 8 GB. Three other T9 workers finish now and use the slots.
