# ADR-0017 amendment (draft): a hero's route to a tile, past today's reach (F4, MCL-Q88)

- **Status:** Proposed (F4, 2026-12-05; the user's checkpoint before the build). Amends ADR-0017
  (a new point 12) and, for the wire, ADR-0018 point 10's game queries (the server lane's,
  `cross-lane` with the user's consent: F4 whole).

## Context

The original shows a path to any tile a hero can reach, today's steps in green, the rest in red,
and over the destination a cursor with the days to it (1 to 4). Play asks the engine for today's
reach only (`GameQuery::Moves`, `h3_adventure::Reach`), so a click beyond it shows nothing
(MCL-Q88). The user (2026-12-02): the engine answers, no client search (M5 T0); (2026-12-05, F4's
start) a query per destination, a day for each step, the destination kept by the client and saved
with a single-player or hot-seat game, F4 in one pull request.

## Decision

1. **The route** (ADV-MOV-012): `h3_adventure::AdventureState::route(core, part, heroes, hero,
   to) -> Option<Route>` runs the original's mouse search, `movement_calculations_mouse` 0x4194A0
   into `pathfinder_run` 0x56B440 in its **mode 0**, as the computer's port runs the others
   (`search.rs`, CPU-PTH-001: two nodes a tile, the score's order, the open list, an unpayable step
   from a place starting a new day at the hero's whole land or sea maximum), from the hero's tile
   with its points left, stopped once `to`'s place node is reached; the path is that node's chain
   back to the hero (`pathfinder_build_path` 0x56A0D0). None when `to` is the hero's tile, is no
   place or is not reached. A query: no state changes, nothing drawn. The reach (ADV-MOV-008) and
   its loop stay as they are, `MoveHero` takes one day's steps as before, the env's action stays a
   reach tile.
2. **Each step's day**: the original's cursor count (0x40E98F) over the step's node: 0 while its
   cost is within the hero's points left, which are exactly `make_hero_path` 0x418DD0's green
   arrows; else `(cost − points − 1) / max + 1` with `max` the hero's day maximum (`+0x49`,
   `HeroOnMap::max_movement`). Not capped (the cursor's cap at 3 is the client's drawing).
3. **The game's query**: `h3_game::legal_route(state, rules, actor, hero, to)`, under
   `legal_moves`' conditions (the actor's turn, no open decision, its own hero on the map).
4. **The wire** (protocol v111): `GameQuery::Route { hero, to }` answered by
   `GameAnswer::Route { hero, to, route: Option<Route> }`, `Route { origin, steps, days }`: each
   step a direction (`DIRECTIONS`, as `Moves`' tree), each its day.
5. **The fog as the reach's** (ADV-MOV-008, `ADV-QUIRK-15`'s setting): `faithful` the original's
   human branch (a flight over a hidden tile, never a place there; rock refused),
   `strict-fixed` the compromise (a hidden tile an assumed pass, `StaticTile::HIDDEN`), a third
   `SearchFog`. A route shows nothing of a hidden tile the reach does not.
6. **The mouse search's slips as read, in every profile** (recommended): the run stops at the
   destination's first find, not always its cheapest (0x56BC7E, MCL-Q19); the open list at 500
   entries drops its best (E31 #74); a new day's first step is not taken off the node's points
   (#75); no diagonal exception past the first day (#76). A route is a suggestion that `MoveHero`
   checks step by step and no rule reads; ledger entries `ADV-QUIRK-71` (the first find) and
   `ADV-QUIRK-72` (the cap for a human's route), harmless and accepted. The alternative, a flag
   each (`strict-fixed`: the cheapest route, no cap), is a shared change (`h3-content`'s registry,
   `core.toml`'s profiles, the core ruleset hash).
7. **The destination is the client's** (the user): play keeps a hero's chosen tile and asks for
   its route again when it needs it; single-player and hot-seat saves keep it (the client's
   `[save]` table: the client and map client lanes' inboxes). No engine state, no hash, replay or
   observation change.

## Consequences

- `h3-adventure`'s search gains mode 0 and the compromise's fog. Its loop is the computer's: the
  modes' `bench-check` workloads are measured against `master` (skill `homm3-bench-regression`),
  and a route workload is added on the XL map. The reach's module is not touched.
- A route to a tile of today's reach can differ from `Moves`' path where the original's first find
  is not the cheapest (MCL-Q19): the client draws the route's; `Moves` stays the reach.
- Protocol v111 (`h3-protocol`, `cross-lane`); the server and map client lanes' inboxes; the client
  lane's for the saves' destinations.

## Alternatives considered

- `Moves` widened to every tile over all days: a whole-map search and answer at every selection
  (rejected, the user).
- Each later day by walking the path again at each day's maximum: more exact for days 2 on than
  the original's cursor, but not the original's count (rejected: the cursor's count).
- The destination as engine state on the hero (the original's `+0x35`): no rule reads it for a
  human; a hash and replay change (rejected, the user).

## Design (working detail, pruned as F4 builds it)

Mode 0's branches, from the port's readings (E31 T2i0, survey `E31-computer-player.md` §1.11) and
E08 T55a4: the human fog test (0x4B25E8; not mode 3); `pathfinder_pass_through` 0x56AB40 answers no
for every class but 33 (a garrison of the team) and 212 (a border gate with the key), so a route
never goes on past a stop; below mode 4 a guarded node steps only onto its guard (0x4B2401), a
flying node skips the guard test (0x56BBCE); no teleporters or Castle Gate (below mode 3), no jumps,
no danger (no tile buffer), no boarding (case 8 below mode 4): a route ends at a boat, a hero, a
town's or an object's entrance as the reach's tiles do. To read in the build:
`movement_calculations_mouse` 0x4194A0's arguments (the bound, the boat flag) and the stop's test
at 0x56BC7E. Tests: a route to each reach tile ends there with every day 0; its day-0 steps are a
path `MoveHero` accepts; days never fall; a two-day route on a fixture map; both fogs; none for
another's hero, the hero's tile, an unexplored or unreached tile.
