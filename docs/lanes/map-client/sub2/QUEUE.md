# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

T1 to T7 done (the log's "M7 T1a1" to "M7 T7c2 and T7c3"; design §7.1 to §7.60; T5's, T6's and
T7's entries in `QUEUE-ARCHIVE.md`).

### E24 M7 T6e and T8 (T8 taken whole 2026-12-16; T6e written in full and cut at its start)

- **T6e** M6's market, Tavern, Shipyard and University over the town screen (the user,
  2026-12-09), gated on another player's turn as the inbox's 2026-12-11 entry reads. **Cut by the
  user at its start (2026-12-21):**
  - **T6e1** the town's Shipyard and the Conflux's Magic University: **done** 2026-12-21 (the
    log's "M7 T6e1", design §7.65 to §7.68; `MCL-STUB-208` the University on another player's
    turn).
  - **T6e2** the town's Tavern with its Thieves' Guild button, taken whole by the user with
    `MCL-STUB-208`: **done** 2026-12-22 (the log's "M7 T6e2 and MCL-STUB-208", design §7.69 to
    §7.72; MCL-Q313 answered (c); `MCL-STUB-208` lifted: the University on another player's turn
    read-only from the view).
  - **T6e3** the market's screens over the town screen (the Marketplace, the Freelancer's Guild, the
    Artifact Merchants): **done** 2026-12-22 (the log's "M7 T6e3", design §7.73 to §7.77;
    MCL-Q314 (b), built).
  - **MCL-Q315 (a)** (the user, 2026-12-22): the Artifact Merchants' stock told with the town screen's
    facts, their window read-only on another player's turn: **done** 2026-12-22 (design §7.88,
    protocol v159, `MCL-STUB-209` lifted).
  - **T6e4** the Castle Gate (the user, 2026-12-22: included): **done** 2026-12-22 (the log's "M7
    T6e4", design §7.78 to §7.81; MCL-Q320 (b), MCL-Q321 (a), `MCL-STUB-212`).
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test (taken whole by
  the user 2026-12-16; T6e after it). **The reviewers and their fixes done** 2026-12-16 (the
  log's "M7 T8", design §7.62). **The checkpoint done** 2026-12-16 evening: the user's hand test
  of `m7a` (parts 3 to 5 good), M7's review list read with the user (the structural items, R1 and
  R2 accepted; R3 to R9 to fix), the findings triaged (design §7.63); **M7 stays open until a
  kit `m7b` passes** (the user). **T8b** (the findings' fixes, the user: "distribute the work
  across subagents") **done** 2026-12-16/17 on `map-client/e24-m7-t8b` (the log's "M7 T8b"): the
  press sample of every map dialog, the town's `buildtwn`, the Transformer's and the level-up's
  samples, the music at the close, the map's clicks on an own town and its entrance's hero, a
  turn's first selection, play's wake at the town's deadline, the screen's dead clicks, the
  Portal's hire, a hero out of the garrison, an event's Shipyard. **Left of T8:**
  - **R6** (the Upgrade's offer asked of the engine) with the first day's facts and a first day's
    dwelling's base: **done** 2026-12-22 (the log's "M7 R6", design §7.85, §7.86).
  - **R8 (a)** (the Vortex's box to the town's owner), `MCL-STUB-206`, `-207` and the review of T6e1
    and T6e2 (eleven findings, ten fixed; T6E-3 is MCL-Q326 (a): the guild's button
    disabled on another's turn): **done**
    2026-12-22 (the log's "M7 leftovers", design §7.82 to §7.84; MCL-Q325 open).
  - **The last kit, `m7c`** (built 2026-12-22 with T6e's windows, `m7b`'s parts 2 and 7, the hall's
    bar's boxes and the bars' Upgrade): the user's hand test; its findings fixed; M7 closes when it
    passes (then: the epic's M7 section to the archive, the README's row, the sub-lane's end as
    `docs/08-work-process.md` says).

### E24 M7 T9 — the review list's known differences made the original's (the user, 2026-12-22)

From the audit of 2026-12-22 by the rule "Faithful to the original" (`docs/08-work-process.md`); its tables with the evidence: `docs/lanes/map-client/review-m6/AUDIT-M7-M8.md` on the branch `map-client/e24-m6-t8-review` (not for merging). M7's list was accepted as a
whole on 2026-12-16 without these being spelled out; the user, 2026-12-22 19:31: **build them like the
original**. M7 closes with them built (or stubbed with what they wait for). Per item settle the original's
first (code or a recording), then build it; each checked in the code before work starts.

1. **The press sample's volume:** `button.wav` at volume 64, about half; ours full in every map and town
   dialog (`Cue::Effect` carries no volume; §7.63; the ledger's 0x4568B8).
2. **Buttons held by the mouse** on the town screen go down under it, up as it leaves, with the sample again on
   coming back; ours draws none pressed (§7.20, §7.63; `Screen::down`).
3. **An OK box over the town screen** closes by its OK button or keys alone; ours at a press anywhere (§7.20,
   §7.35; `town_play::input_of`).
4. **The bars' hero portraits:** the hero's own, a map's repainted one too (§7.20; `town/played.rs`).
5. **A build's show** waits for `buildtwn` to end (at most 4 s) before the restore; the Tavern's hire and the
   ship's show the same (§7.25 step 5, §7.63, §7.69).
6. **The Transformer's sound** is cut when its window closes (§7.63).
7. **The terrain's music** is asked for after the last tile's visit at a walk's end, not before (0x408153, §7.63).
8. **The split mode after a switch:** a select draws the frame of its place alone (0x5D4C79, §7.62).
9. **An ally's hero's portrait** in the town opens his hero screen (his details are not on the wire; §7.30).
10. **The guild's spell book offered to an ally's hero** visiting your town, for your gold (engine and wire; R1
    was about an ally's town; §7.35, §7.62).
11. **A visit's boxes** go to the player they are for when he sits at this machine (R8 (a); engine; §7.21).
12. **A new game's town list** in the original's order (Hoard's Red: the Fortress before the Castle; **MCL-Q38**).
    *Small, after a reading* of how the list is built (`setup_towns` 0x4CAA70 or the turn's start).
13. **The Thieves' Guild's style of a computer** (Warrior, Builder, Explorer; **MCL-Q310**). *Small, waits for the
    engine*: E31 gives the computers a style (`TWN-STUB-18`, the ai lane's inbox); until then the line stays empty.

12 and 13 are the user's answers of 2026-12-22, 20:46, to the open questions (`../QUESTIONS-ANSWERED.md`).

Never compared (record or read, then the same): the audit's table (d) for M7, nine items.

## Inbox

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-second`; **for `map-client/e24-m7-t9`, #1811**):
  it goes in before yours and takes protocol **v165**, so yours is **v166**. Conflicts to expect when you merge
  `master`: `book_play.rs` (its `Shown` serves the Altar too, `Shown::open` takes the hero's moved artifacts),
  `dialogs.rs`, `play.rs`, `play/tests/town.rs`, `town_play.rs`, `window.rs`, `creature.rs`, `panels.rs`,
  `town/sequence/hall.rs`, `h3-protocol`'s `lib.rs`, `map/game.rs`, `wire/game.rs`, `wire/game/query.rs` (`GameQuery` is
  no longer `Copy`) and its `tests/game_query.rs`, three docs. Keep both: your held boxes (`holds_box`), the town's
  waits and OK's right release; our `Session::book(hero, moved)`, `Rumour::Map`'s text and the waits' `Dialog::focus`.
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

- 2026-12-10 (`map-client-sub1`, E24 M6 T4b4, `map-client/e24-m6-t4b4`; **for the town screen's
  two heroes' meeting, when you take it; nothing to change now**): the meeting is hosted in play
  (design-m6 §6.20): `crate::meeting_play::Hosted` over the session's `Decision::Meeting`, drawn
  with `hero_play::Fixed` (`no_dismiss` for its portraits' screens). `Session::artifact_held`
  (`Host::artifact_held`) now takes two heroes, `(off, onto)`: the hero the held artifact is off
  and the one dropped on (the hero screen's `(hero, hero)`). A session without the reads leaves
  `meeting::Open::with_artifact_moves` off.

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`; **for your town
  screen, when you draw a hero's name or portrait**): protocol v114's
  `GameObservation::hero_looks` (`HeroLooks::of(hero, hero_type)`: the map's own name and
  portrait, none the type's) and an own hero's `HeroFacts::primary` (with its artifacts'),
  `morale`, `luck` (its own, unclamped) and `mana_max`: no map text or client table for them in
  play (design-m6 §6.5).
