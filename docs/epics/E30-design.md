# E30 design notes: the input project

The user's generator project, read at E30's refinement (2026-12-03, RMG-Q4), so later sessions need
not open it. It lives on the user's PC (`C:\Users\Christopher\Source\Repos\Heroes3\
Heroes3MapGenerator`, a session's connected folder when needed), not in this repository. It is a
partial toy: E30 borrows its approach and ideas, not its code as is (the user, RMG-Q4).

## 1 What it holds

A Rust workspace (edition 2024): `map-generator` (about 2 700 lines), `h3m-parser`, `map-analyzer`
(an obstruction map of an `.h3m`) and `map-utilities` (PNG output). Dependencies of the generator:
`nalgebra` (vectors, a symmetric eigen solver), `voronoice` (Voronoi cells), `rand` (`StdRng`),
`rayon`, `rustc-hash`, `serde`, `csv`. Everything is `f32`. The engine already has its own `.h3m`
reader and writer, `rmg.txt` harvest, template model and terrain painter (E14), so only the
generator's layout, borders, obstacles and viewer are of interest.

Its run (`main.rs`): `rmg.txt`'s template `8XM12` on an XL two-level map with 2 humans and 6
computers; the template validated (spawn conditions per zone and connection, a matching start
zone's native terrain); the zones placed (§2); the overworld's Voronoi cells fractalised and
rasterised (§3); a terrain per zone (§4); an obstruction mask (§5); the placement's history as
JSON for a d3 page and PNGs of the zone, terrain and obstruction maps (§6).

## 2 Zone placement (`zones/placement.rs`, `forceSimulation.rs`, `initialization.rs`)

**Radii.** Each zone a disc: r = size × sqrt(A / (π Σ size²)), A the map's area (side², doubled with
two levels). A zone's target area is π r², so areas go as size squared.

**Levels.** With two levels, a zone whose allowed terrains force a level keeps it; the others are
split by the sign of the Fiedler vector (the eigenvector of the template graph's Laplacian with the
second-least eigenvalue: a bisection cutting few connections).

**Start.** Uniform random positions on each level.

**Stage 1, connectivity** (per zone; each term normalised by the side, the zone count or the
connection count, then weighted):

| Term | Measure | Weight |
|---|---|---|
| distance | connected discs' gap beyond touching | 0 (off) |
| overlap | penetration depth of every same-level pair | 0.25 |
| adjacency miss | +1 per same-level connection whose Voronoi cells are not neighbours; +0.5 per cross-level connection whose centres are farther apart than half the touching distance | 0.25 |
| cross-level | connections between the two levels | 0.25 |
| level balance | 1 − min/max of the two levels' disc areas, spread over the zones | 0.25 |

Moves per iteration: with probability 0.5 a swap of two zones' positions and levels (the first
drawn weighted by its cost, the partner by its cost plus a bias toward near zones; across levels
only for a zone allowed on both), with probability 0.25 a zone allowed on both levels moved to the
other (drawn weighted by its cost), then 20 steps of the force simulation.

**Stage 2, size and shape:** area mismatch 1 − min(A, T)/max(A, T) per zone (weight 0.75) and
Polsby–Popper compactness 4πA/P² (weight 0.25; the code adds the size mismatch again instead, a
slip); moves: 2 force steps at a tenth of the temperature, no swaps, attraction a fifth of stage 1's.

**Forces:** connected pairs beyond touching pulled by k √gap (same level) or k ln gap (across);
overlapping same-level pairs pushed apart in proportion to the penetration; a push off the map's
border; mass the disc's area; velocity damped by 0.98 − 0.1 (1 − T) and capped at 0.05 side −
0.025 (1 − T); positions clamped to the map; k = 5 × zones / connections.

**Annealing:** the temperature from 1 to 0.01, multiplied by 1 − 0.00033 per iteration (about
14 000 iterations a stage), each iteration rebuilding every level's Voronoi diagram to score. The
best solution is kept. The acceptance as written is inverted: an improving move is reverted to the
best when a uniform draw is at least exp(−Δ/T), and a worsening move is always kept. E30 uses a
proper Metropolis rule.

## 3 Borders (`zones/geometry.rs`)

The level's Voronoi polygons, six rounds of midpoint subdivision displaced along the edge's normal;
segments on the map's edge stay straight. The first round is biased by area: per shared edge the
two zones' normalised area deficits ((target − area) / target, clamped to ±1), the net deficit ×
0.67 plus noise in ±0.15, clamped to ±0.5, times half the edge's length, so a zone short of its
target bulges into its neighbour; later rounds are random (±0.5 × half the length). Scanline
rasterisation; a cell no polygon covers takes the nearest covered cell's zone (ties drawn).

## 4 Terrain (`zones/terrainAssignment.rs`, `terrain/`)

A random allowed terrain per zone (a matching start zone with a preset faction: its native one),
redrawn when not allowed on the level. The terrain painter (`terrain/`) is a stub.

## 5 Obstacles (`obstacles/`)

Gray–Scott reaction–diffusion on a wrapping grid, the "labyrinth" preset (diffusion 1 and 0.55,
feed 0.055, kill 0.062), seeds at density 0.001 with radius 1, 3 000 steps at the map's side and
3 000 at twice the side (then averaged down); a cell is blocked when the two B concentrations sum
to 0.35 or more. About 3 000 × side² × 5 grid updates (heavy for training's budget). Its mask is
blobby and maze-like; `map-analyzer`'s mask of a map the original generated shows thin, branching
walls (step 6's jagged lanes): a first, visual hint for phase 2's measure of the look.

## 6 The viewer (`visualization/`)

About 100 snapshots of the annealing (discs, Voronoi cells coloured by their cost, connections, the
fractalised result) written as JSON and played by a d3 page with step, seek and layer toggles.

## 7 What E30 takes, refines and leaves

| Piece | E30 |
|---|---|
| Two stages (connectivity, then size and shape), per-zone costs steering the moves, force relaxation inside the annealing, swaps and level changes | taken (decision 3): prototyped in the lab, then ported deterministic |
| The costs and weights | refined: named objectives with a unit, a normalisation, a weight and an optional bound, configurable (decision 2); measured on the ported steps' output (cells, connections made), not only on the discs |
| Acceptance | a proper Metropolis rule; in the port an integer acceptance table (no `exp`) |
| Fiedler split | the idea taken; the port an integer bisection (Kernighan–Lin or similar), the lab may compare both |
| Voronoi by `voronoice` | the ported integer Delaunay (`h3-rmg`'s triangulation, RMG-ZON-009) for adjacency; the ported step 2 draws the borders |
| Cross-level adjacency (a TODO there) | an objective: a gate needs the two zones' boxes to overlap (RMG-CON-016), a miss falls back to monoliths |
| Area-biased borders | a phase 1 variation for the lab (increment 3) |
| Reaction–diffusion obstacles | a phase 2 candidate, measured against the look and the budget |
| The viewer | a dump of the lab and of `h3 rmg` (SVG or JSON), not a client |
| `f32`, `nalgebra`, `voronoice`, `rayon`, `rand` | the lab only (decision 4); none in `h3-rmg` |
| Its `rmg.txt` reader, template model, terrain choice and painter, `.h3m` parser | left: the engine's (E14) |
