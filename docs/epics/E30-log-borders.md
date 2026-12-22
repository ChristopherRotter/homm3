# E30 — log: the borders after a layout is chosen (increment 3's research)

## Borders — step 2's borders moved toward the objectives (2026-12-22, increment 3's research)

- **The question:** does changing step 2's borders, once a layout is chosen, win on the layout
  objectives, and what of it should increment 3 port.
- **The answer:** yes, by more than any search did. A repair of the finished fills, cell by cell and in
  integers, takes the sizes from @@SIZE@@ off to @@SIZE2@@ and the cost from @@COST@@ to @@COST2@@ on the
  lab's 592 cases. The biased borders win little, the weighted diagram no more than the repair does.
- **Built,** all of it behind `h3-rmg`'s feature `lab`:
  - **The hooks:** `Trace::redraw` (after step 2's fills and after step 3's coasts: every cell's zone and
    land, to be changed), `Trace::bend` (a border's middle pushed aside before its jags) and
    `Trace::sites` (a weight per site of the triangulation). `partition/lab.rs` holds them; without the
    feature step 2, step 3 and the triangulation are the code they were.
  - **`examples/lab/repair.rs`:** the repair, integers only, as a port would have it.
  - **`examples/lab/borders.rs`:** the styles a variant takes after a `+`: `input`, `bias`, `repair`,
    `meet`, `gate`, `coast`, `level`, `sea`, `power`, and `all` = `repair+gate+coast`.
  - **`examples/lab/aimed.rs`, `power.rs`:** the searches `aimed` (sizes weigh little, since the repair
    mends them) and `power` (annealing over power diagrams), and the weights of a diagram whose cells have
    given areas.
  - **`examples/lab/outline.rs`:** the borders' look beside the original's, with T4a's statistics
    (`examples/look/borders.rs`, `shape.rs`, copied unchanged from `e30/look`).

### The repair, as it is

1. **Regions.** Per level the zones by zone generator and one region for the cells of no zone (step 2's
   points; with normal water, the sea). What a fill left in pieces is made whole first (`tidy`): each piece
   but the zone's largest goes to the neighbour with the longest border.
2. **Targets.** The level's land shared out by the zones' base sizes, as `size` measures it
   (RMG-AIM's shares). The cells of no zone keep their number, or get the sea's target.
3. **A flow.** How many cells each border hands over: least squares over the graph of touching regions, the
   depth taken along each border weighed by its length (potentials in 1/256 of a layer, Gauss–Seidel, at
   most 200 rounds over at most 40 regions). A zone short of land so draws on zones that are not its
   neighbours, through those between.
4. **The cells.** Each border gives its cells from the line it has, layer by layer, from a heap keyed by
   layer, a smooth noise (up to 5 layers, drawn at every fifth cell), a grain per cell (up to 1 layer: the
   teeth) and a small pull toward cells the taker surrounds. The line it had therefore stays the pattern
   of the line it gets. Flow and cells run at most four times, until every zone is within 1 %.
5. **What a cell may not do:** cut its zone in two (the eight cells around it decide), take a border under
   the length its connection needs (6 cell sides between zones, 12 to a junction's), or leave a gate's
   common ground.
6. **The gates' ground (`gate`).** Two zones joined across the levels get about 60 cells that are theirs on
   both levels, where they are within 8 cells of it; refused where it would cut a zone or take an eighth
   of one. Then the flow once more.
7. **The islands' coasts (`coast`),** after step 3: islets go to the sea, each island grows or is worn down
   to its share, two cells or more from the next zone.

@@REST@@
