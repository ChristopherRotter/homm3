# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increments 1 to 3** closed by T11, T20 and T35 (2026-12-08, -11, -21; `E12-archive.md`). E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

Increment 4's design note is `docs/epics/E12-design.md` Part G (§54 to §72), its decisions 81 to 90 in the epic. Each rule is keyed on the server's mark of the seat, tested for a computer's and a human's seat in both profiles; `cross-lane` for T37 to T41 and T44 given (decisions 88, 89). T38 to T41 each bench `computer-turns-towns-36` once against `master` and sweep the maps their rule was met on. T45 last.

- **E12 T37** the drafts and the flags (`shared/e12-t37`, `cross-lane`; first). `adr-drafts/0016-`, `0017-e12-increment-4.md` into ADR-0016, -0017, -0030; §69's lines but the index's into `06-security.md`; the glossary (patrol, flight stop); `QuirkFlag(94)`, `(95)` or the next free (§68), `faithful` re-hashed: every golden's `ruleset_hash`, the bots' `engine.core`, the server's pin (as T23, `E12-log.md`; skill `homm3-rerecord-replays`); ledger rows `ADV-QUIRK-89` to `-93`, `-8`'s open point closed. **Status:** ready.
- **E12 T38** the computer's moves into the fog and its free Dimension Door (§55, §58; decisions 82, 84; ADV-MOV-015, ADV-SPL-007): `plan_move`'s check for such a seat, the listing and the reach unmoved; the Door's computer form as `town::travel::computer_portal`; `Walk::stretch`, `door`; `AI-STUB-25` closed, `-24` narrowed. **Depends on:** T37.
- **E12 T39** `AdventureCommand::FlyTo` (§56; decision 83; ADV-MOV-016): its plan's end as `walk_stopped`, protocol and replay format v42, the clients' matches, the walk's use and its `ending`; §57's test (no hero left in mid-flight); a golden; `AI-STUB-24` closed. **Depends on:** T37.
- **E12 T40** the patrol (§61; decision 86; GAM-HER-007): map import v42 (`HeroSetup`, `PrisonerSetup`; the model's comment on the byte is wrong: `0xFF` is none, `h3m.md`), the static map's table (hashed only when not empty), `OwnHeroView::patrol` and its wire, the player's world, the policy's five places; `adventures-of-jared-haret-s1` re-recorded; `AI-STUB-5` closed. **Depends on:** T37.
- **E12 T41** the ally's hero, the loose side, the Black Market's price (§62 to §64; decisions 85, 87): the ally's bar in `check_bar_owners` and `check_gift` with the listing, `Meeting::start`; `start_battle`'s formations; `Trader::Computer` at a Black Market alone; GAM-TEM-003's text on the split (decision 90); `AI-STUB-39` closed. **Depends on:** T37.
- **E12 T42** the layered step's tuning (§67; decision 29 (b); skill `homm3-bench-regression`, one narrow side task): the common cases of `expand_layered` inline, no replay moved; the aims in §67, under half of them closed with its numbers. **Depends on:** T38, T39.
- **E12 T44** the exchange without an index (§66; decision 88): `ArmyRef::MapGarrison` a unit, the index in the game's decision alone, handed to the adventure's `manage`; `DecisionView::Exchange`, `ExchangeOpened`, the wire, the replay's `m:<slot>` (format v43, nine goldens' files to look at), the policy's `Bar` and its memory's encoding, `choose_fair`'s mapping, the map client's `Whose`; `06-security.md`'s line. **Depends on:** T39.
- **E12 T45** the audit (§71): increment 4's and E12's exit criteria, the sweep over the 160 maps again, the ADRs and the security doc as built, both archived, the README and the backlog (`shared/`). **Depends on:** all.

## Inbox

Nothing open.
