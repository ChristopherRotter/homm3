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
    MCL-Q314, MCL-Q315 with `MCL-STUB-209`).
  - **T6e4** the Castle Gate (the user, 2026-12-22: included): **done** 2026-12-22 (the log's "M7
    T6e4", design §7.78 to §7.81; MCL-Q320, MCL-Q321, `MCL-STUB-212`).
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
    and T6e2 (eleven findings, ten fixed; T6E-3 is MCL-Q326 with `MCL-STUB-215`): **done**
    2026-12-22 (the log's "M7 leftovers", design §7.82 to §7.84; MCL-Q325 open).
  - **The last kit, `m7c`** (built 2026-12-22 with T6e's windows, `m7b`'s parts 2 and 7, the hall's
    bar's boxes and the bars' Upgrade): the user's hand test; its findings fixed; M7 closes when it
    passes (then: the epic's M7 section to the archive, the README's row, the sub-lane's end as
    `docs/08-work-process.md` says).

## Inbox

- 2026-12-22 (`map-client-sub1`, E24 M6 T6h, `map-client/e24-m6-t6h`, **#1785**; **for your T6e3
  and the town's bars; nothing to change now**): (1) a creature dialog's morale and luck text held
  by the right button over it is ready for the town screen's bars (`MCL-STUB-126`):
  `h3_map_view::creature::Open`'s `describe` (the text and picture under a point), `hold` (the box
  laid out by `h3-map-client`'s `creature::popup`) and `right_release`; the step missing is
  `town_play::Over::step`'s (design-m6 §6.49, the pattern `army_play`). (2) SoD's combination
  question after a purchase from the Artifact Merchants comes with the market window you host
  (`crate::market_play`, `market::Answer::Asked`; design-m6 §6.48): its yes is `Manage::Assemble`
  once the market's decision is closed.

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
