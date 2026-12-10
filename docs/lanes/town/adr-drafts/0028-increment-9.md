# ADR-0028 amendment draft: increment 9, the inbox's other town rules (E09 T86)

- Status: **accepted** at `TWN-Q52` (the user, 2026-12-10; E09 decision 331), with the design note's
  Part K (`docs/epics/E09-design.md` §161 to §176) and the survey `docs/rules/surveys/E09-last-rules.md`.
  T87's `shared/` pull request moves it into `docs/adr/0028-town-context.md` (points, header,
  revision history) and deletes this file.
- Amends with it: ADR-0017 (`0017-increment-9.md`), ADR-0015 (`0015-increment-9.md`).

<!-- Decisions only; the readings are the survey's, the build's detail the design note's. -->

## Point 2 (a town's record)

- "the map's name if it gives one (an unnamed town's name is the client's: the original's lists
  are text)" becomes: **the town's name**, `TownName`: the map's text (kept, an empty one too), else
  **a place in its faction's list of the town part** (the record and the index), drawn once when the
  game is built (ADR-0017 point 4: the setup stream's last draws), else none (a part without lists).
  The lists are harvested names (Q13, as the heroes' and the buildings'; decision 321); the text is
  the part's, the state holds the place. Every viewer sees the one name; nothing changes it. When
  every list is used up, every list starts again (`TWN-QUIRK-37`, fix, no flag).
- **The day's build** stays one a day for every player in each of its towns (TWN-BLD-004): the
  engine never asks whether a builder is a computer (decision 324: the original computer's second
  day below Hard is its policy). A capture keeps the day's mark, but under
  `quirk.town.capture_clears_for_human` (`TWN-QUIRK-42`, fix-optional, `faithful` on) a team with a
  human taking a town from a team without one clears it, the original's test by teams.
- **The dwellings by line and step** (decision 330; ADR-0031 point 7): a town's creatures, growth,
  hordes, `week_of` and the hire's and the upgrade's indexes by a line and a step, the counts
  indexed from the part (`line − 1 + lines × step`); for SoD's records the bytes of the old level
  and `upgraded`, so the town state hash does not move for the tree.

## Point 5 (the town ruleset part)

- Each record's **`names`** (a list of harvested names; the compile refuses an empty name, a name
  repeated in one record, more than 256); `[[town_override]]` leaves them; an extension's record
  gives its own.
- `TownParams::castle_gate_computer_points` (100 in the base packs; §166).
- **The tree:** a record's creature lines, each a base and its upgrades (steps), the bounds (the
  most lines and steps of an enabled record) from the part; `TownPatch` gains line and building
  appends; the part's hash encodes a line as base, count of upgrades, each upgrade, so SoD's bytes
  stay (v12 kept for the tree).

## Point 6 (seams and crossings)

- **The original computer's rules** are keyed on its player's setup (`PlayerSetup::human` false,
  `GameState::human`), never on a seat's controller (decision 331's call 1). Each is a slip under
  AI-QUIRK-1's `quirk.computer.original_ai_slips` or a matter of fairness with a flag of its own
  (decision 323):
  - **slips** (`TWN-QUIRK-38`): at a town's market window whose player is a computer, its own lot
    (`market_trade_factor`, f64, against it; its sales for gold at 75 and 150 one gold short) and
    its Artifact Merchants' price trunc(cost / rate) (the window's trader, ADV-MKT-002's
    `computer_*` beside the human's, `cross-lane`); its Castle Gate jump between its own towns costs
    `castle_gate_computer_points` and makes no learning or visit at the arrival;
  - **fairness** (`TWN-QUIRK-40`, `quirk.town.computer_town_exchange`): above Easy, its own town's
    visitor (with points left) and garrison hero may move artifacts both ways by `Manage::Artifact`
    outside a meeting; `TWN-QUIRK-42` above.
  - Never built: the ally's treasury paying for a computer's gate (`TWN-QUIRK-39`, exploit-fix);
    the computer's trades inside a hire (decision 325: its policy trades before the visit).
- **The town screen's facts** are asked, not told: `GameQuery::TownScreen` answers the ship on the
  boat spot and the growth's map parts for the town's owner (ADR-0017).
- **`TownCommand::Switch { town }`**: the town screen's switch teaches the town's heroes the guild's
  spells without the buildings' visit (MCL-Q304).
- `h3_adventure::AdventureState::merged_visitor` (a pure public read of a siege's merged defending
  army; `AI-STUB-40`).

## Point 9 (versions and flags)

- Town part **v13** (the names, `castle_gate_computer_points`; T88), town state hash **v6** (the
  name; T88); the tree moves neither (§169).
- The quirk registry gains `QuirkFlag(87)` `quirk.town.computer_town_exchange` and `QuirkFlag(88)`
  `quirk.town.capture_clears_for_human` (T89's `shared/` pull request; `faithful` on, `strict-fixed`
  off); `TWN-QUIRK-38` reads AI-QUIRK-1's existing flag (its scope widened to the computer's own
  computations of a human's action, the ai lane's ledger told).

## Header, Consequences, Alternatives

- Header: "Amends with it" gains increment 9's (E09 T87 `shared/`; `TWN-Q52`, decisions 320 to 331).
- Consequences: every town is named by the engine (the clients' picks retire); the computer's rules
  are two kinds with two kinds of flag; the town paths carry no SoD count but the port tables.
- Alternatives: the place only, the text the client's (decision 321's (b)); a flag per computer
  rule; the build day as an engine rule with a part parameter (T86's draft, decision 324); view
  fields told by events for the ship and the growth (decision 327's (b)); a second core constant for
  CT-1 (decision 330).
