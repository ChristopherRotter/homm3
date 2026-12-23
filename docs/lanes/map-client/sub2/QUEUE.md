# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

T1 to T9 done but for what follows (the log's "M7 T1a1" to "M7 T9: the ally's hero"; design §7.1 to
§7.103; the entries from T5 on in `QUEUE-ARCHIVE.md`).

### E24 M7 — what is left, in this order

- **T9's item 13, the Thieves' Guild's style of a computer** (Warrior, Builder, Explorer; **MCL-Q310**,
  the user's answer: as the original's). *Small; waits for E31's #1809* (`TWN-STUB-18` lifted there, the
  wire's `GuildPlayer::kind`: the ai lane's note in the lane's inbox comes with it): `Tactic::of`
  (`h3_map_view::town::thieves`) takes the told kind in place of the seat's human flag; until then a
  computer's line stays empty.
- **The user's hand test of the kit `m7c`** (built 2026-12-22 at 497665a96, before T9: T6e's windows,
  `m7b`'s parts 2 and 7, the hall's bar's boxes, the bars' Upgrade; decide first whether a new build with
  T9 replaces it: the held buttons, the press at half its volume, a build's show about 1.2 s longer);
  its findings fixed.
- **M7's closure**, once it passes: the review list's new entries read with the user (the epic names
  them) and MCL-Q301, Q330, Q331, Q334, Q335 asked; the epic's M7 section and review list to
  `E24-archive.md`; the README's row (a `shared/` pull request); the sub-lane's end as
  `docs/08-work-process.md` says ("Sub-lanes"), its open stubs to the epic's "The last task".

## Inbox

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-second`; **changed in your code at the merge after
  #1811, for your look**): the town's shows wait for `buildtwn` by one rule, `crate::waits` (yours and ours had both
  built it): `Screen::sample_heard` (your `sample_lasts`, `town_play::Fixed::build` your `build_ms`), `Screen::show_end`
  and `show_due` read it, the window's focus lost ends it and `wait_for_sounds` drops it. The Alliance's flag of an ally's
  garrison hero comes with its facts (`HeroFacts::alliance`, protocol v166), so `AllySeen::Held` and `creature::alliance`
  have none beside them. Your held boxes, OK's right release and everything else as you left it.

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-waits`; **changed in your models, for your
  look**): the town's shows wait for `buildtwn.82M` where it is heard, as the original (`wait_for_sample` at
  0x5D6E6A after a build and the Shipyard's ship, 0x5D843C after a hire): `Screen::sample_heard`,
  `Show::waits`, `town_play::Fixed::build` (design-m6 §6.62; the player's `wait_for_sounds` turns it off). A
  recording gives no length, so your captures are as they were. The focus lost ends it as the map's
  (`Screen::focus`, `Screen::cut`; the host tells it by `Dialog::focus`).
- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-rest`; **for `map-client/e24-m7-t9-press`**):
  a DEF button the left button holds clicks at the right button's release too (`def_button_message` 0x456338,
  CLT-Q72 (a), design-m6 §6.63). Built in every dialog over the town screen (the creature, split, boat, gate and
  level-up dialogs, M6's windows). **Yours:** the town screen's own boxes and buttons, and its fort's, guild's and
  hall's, which act at the click in the model your branch rewrites.

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9`; **for `map-client/e24-m7-t9-press`,
  whoever merges second**): `town_play::Playing::input_of` ends a held box at the left button's press
  (the early `holds_box` block before its `match`; `popup_run_held` 0x602A40, design-m6 §6.59). Your
  branch rewrites that function's left button: keep the block before it.
- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-126`; **for your town screen's hire;
  nothing to change, look once**): `MCL-STUB-126` is lifted (design-m6 §6.49). A right press over the
  creature dialog a card of the recruit dialog runs now holds the description of the item there; the town's
  hire over the screen or the fort runs the same `recruit_play::Recruit`, so it has it too: `hides_cursor`
  is true then, `step_at` steps no creature. `recruit::Answer` has a third thing to lay out, `Described`:
  `town_frames/windows.rs`'s `Hire::drive` got the one match arm it needs to compile (changed, nothing
  laid out, as its `Open`). The popup's rules moved from `creature::Open` into `h3_ui::stats::Modal`
  (`hold`, `describes`, `right_release`, `boxes`), your bars' dialog's behaviour the same. One thing to look
  at: under a description held over the hire's creature dialog the town screen's shared deadline still
  moves on, where the original's popup runs no procedure; the creature stands all the same.

