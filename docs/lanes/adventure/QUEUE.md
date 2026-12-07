# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increment 1** (the class rule, the Sign and the Sanctuary) is refined: T3 to T11 in the epic file, T3 to T5 done (T5's checkpoint ADV-Q71, 2026-12-07: E12 decisions 36 to 40, the design note `E12-design.md`); T6 to T11 below, in rounds (design note §15): T6 and T7, then T8, then T9 and T9b, T10, T11. E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

**E12 T6 — the drafts applied** (`shared/e12-t6`; decision 36). **Scope:** the three accepted
drafts (`adr-drafts/0015-`, `0016-`, `0029-e12-increment-1.md`) into ADR-0015 point 4, ADR-0016
point 4 and ADR-0029's consequences, each with its revision line, the drafts then deleted (the
design note keeps the reading); `docs/03-domain.md`'s terms (Sign, Sanctuary, scenery);
`docs/06-security.md`'s lines (design note §14). Docs only; the rmg lane told (ADR-0029 is its
decision). **Depends on:** nothing. **Status:** ready.

**E12 T7 — the Sign and the landing's points** (ADV-OBJ-009; decision 29 (a); design note §1,
§11). **Scope:** `base:sign` (`message = {}`) in `packs/base/adventure.toml`; class 91 at subclass
0 in the import's table (map import v35); its visit's tests (entered, not from above, a
`Revisit`, the one on water, a computer's hero); the writer's round trip; the rule's catalog row;
`Search::landed`'s points once a query (a `OnceCell`), measured against `master` first
(`homm3-bench-regression`: `reach-sea-xl-144` about −7 %, re-set down); the replays' headers
(`homm3-rerecord-replays`); the map-client lane told (`MessageRead` for 91, the empty text by
column). **Depends on:** nothing (T6 may come first). **Status:** ready.

**E12 T8 — the Sanctuary whole** (ADV-OBJ-010, -011; decisions 7, 22, 39; design note §2 to §6).
**Scope:** the kind `Sanctuary` (tag 54, adventure part v30), `Effect::Sanctuary` and its
`MessageRead`; `base:sanctuary`, class 80 typed (map import v36); `AdventureState::refuge`; the
refusal in `check_step` (`Blocked`) and `passage` (a flight's pass, `NoStop`); the walking reach's
closed tiles (measured at the first build); the computer's search (0x4B2842 every mode, 0x4B263F
in `Threat`), the step-off and class 80 in the computer's mapping, `AI-STUB-23` narrowed to the
Quest Guard (`cross-lane`, the ai lane told); the reach's property with Sanctuaries; new replays
(§13); the bots' reports. **Depends on:** nothing. **Status:** ready.

**E12 T9 — the import's class rule** (ADV-OBJ-012; decisions 23 to 25, 38, 40; design note §7 to
§10). **Scope:** `scenery = [[114, 161], [165, 211]]` in `packs/base/adventure.toml` (top-level
ranges, each pack's added; adventure part v31), checked against 0x63A854 by `h3-pack-adventure`'s
`original_data`; `AdventureRuleset::scenery`; the five listed blockers (`ADV-STUB-24`);
`ImportError::Class`; CT-60's line in E18's survey; `h3-map`'s `original_data` census gate and the
rule's tests; the rmg lane's `census` once (any refusal a finding for it); map import v37; the rmg
lane told. **Depends on:** T8 (80 typed first). **Status:** ready after T8.

**E12 T9b — `SystemCommand::TakeOver`** (GAM-END-009; decision 37; design note §12). **Scope:**
the host's command, the hand-over's reverse (a computer colour made human, `PlayerTakenOver` to
every player, refused for a defeated or human player), its tests and replay; `h3-protocol`'s
mapping (the next protocol version, `cross-lane`); the client, map-client and server lanes told.
**Depends on:** nothing. **Status:** ready.

**E12 T10 — batch MOB-1** (decision 11; survey §6.2, rows 1 to 6). **Scope:** T10a the maps and
recipes (row 6: an ally's hero stepping toward a hero on a Sanctuary; the writer's Sanctuary),
T10b the run on the capture harness with the user's PC, each outcome into its rule (row 6 into
ADV-OBJ-011: the team test if the ally meets). **Depends on:** T8 for row 6's map. **Status:**
T10a ready after T8.

**E12 T11 — increment 1's audit** (design note §16). **Scope:** the exit criteria checked, the ADRs
and the security doc as built (`shared/`), the README's row, increment 1 to `E12-archive.md`,
increment 2's cut queued. **Depends on:** T6 to T10. **Status:** waits.

## Inbox

- 2026-12-07 (the town lane, E09 T79a, `town/e09-t79`, `cross-lane` with the user's consent (E09
  decision 301); **for your review, nothing to do**; the pull request opens with T79b): the
  Castle Gate. In your paths: `state/jumps.rs`' `arrival` is `pub(crate)` (the gate's move,
  `town/gate.rs`' `AdventureState::castle_gate`, the lane's); `h3-files`' word `town gate <town>
  <target>` and the replay format **v37** (`h3-sim`'s `REPLAY_FORMAT_VERSION`, every golden's
  `format` line, nothing else moved); `h3-map`'s plans: `town_builds` probes the gate to each town
  and one past them, `check_town_gate` reads a listed one.
