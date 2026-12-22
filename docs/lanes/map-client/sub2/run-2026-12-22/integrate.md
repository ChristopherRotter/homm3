# Integrator: E24 M7's branches merged, the whole gates, one pull request's branch

You are the integrator of this run (read COMMON.md for the machine, the wrappers and the rules; its
"Do not run check.sh …" is lifted for you). Checkout `/home/claude/wt-gate`, branch
`map-client/e24-m7-t6e` (made from `map-client/e24-m7-t6e4`). Merge, in this order, each its own merge
commit, keeping both sides' meaning:
1. `origin/map-client/e24-m7-leftovers` (MCL-STUB-206, -207, R8 (a), the review's fixes);
2. `origin/map-client/e24-m7-t6e3` (the market) **when the runner tells you it is finished** (its last
   confirming recordings run now); merge what is there at once if you reach this step earlier, and
   the rest after;
3. `origin/map-client/e24-m7-r6` (pull request #1782, engine and protocol; the runner merges
   `master` into it now) or `origin/master` once #1782 is merged; then `origin/master` as it stands.

The reports to merge by are in `/home/claude/briefs/reports.md` (each worker's expected conflicts and
what the others must follow). Points that need thought, not only conflict markers:
- `Hosted::given` notes the mouse for every hosted window (leftovers): the market's and the gate's
  own noting goes.
- The gate's two fixes to every switch (`Screen::mouse_over`, `shown_place`, no hover at a load,
  Split off) hold for the market's windows too; which hero counts (`student`'s way: the selected bar,
  portrait included; the viewer's own hero alone) must be one rule for the University, the
  Transformer and the three trades where the original's is one.
- R6: `Hosted::facts_after` after every change of the treasury or a bar's army (the market's trades,
  sales and purchases, the gate's jump, the hire, the boat), so the next Upgrade offer is not stale;
  `town::fired` without `before_start` against the leftovers' changed `visit::boxes`.
- `poll_screen` waits for every pending show or window of all four.
- `drawn.txt`, `sequences.toml`, `keys.toml`, `sounds.toml`, `stubs.toml`, `OPEN-QUESTIONS.md`: both
  sides, in id order; `drawn.txt`'s digests recorded again by the harness, only if every sequence is
  exact; wip files (`tmp-*`) gone. `MCL-STUB-7`'s reason: add the narrowings the reports name
  (market, gate) in one short passage each, in the line's own style.
- The docs' §7.73 to §7.86 in number order at the design's end; the log's entries in the order T6e3,
  T6e4, leftovers, R6.

Then the gates, one after another, each once unless something is fixed after it:
1. fmt, clippy, tests of `h3-ui`, `h3-map-view`, `h3-map-client` (gated ones run: the data is there);
2. a release build; every drawn town sequence exact (`h3map.py drawn`, the town's and M6's sets your
   merge can move: market, tavern, shipyard, university, recruit, hero); `played_town_sequences
   --engine` with nothing unexpected; the play games `town-market`, `town-guild`, `town-merchants` (or
   as the market named them), `town-gate`, `town-build`, `town-tavern`, `town-shipyard`,
   `town-university`, `town-dialogs`, `town-list-three`, `town-heroes`, and once `town-game`
   (about 25 minutes);
3. `clients/scripts/check.sh` whole (coverage 100 % of regions on `h3-map-view`: write the missing
   tests); its target `llvm-cov-target` is large: free disk first (`df -h /`; you may delete
   `target/debug` test binaries, `incremental` and, once unused, `target/release/deps`);
4. `cargo build -p h3-cli -p h3-server` in the root if the scripted drawn ones need them, then
   `cargo xtask verify --scope map-client --summary --with-original-data`;
5. `scripts/exe.py sounds --check docs/exe/sounds.toml`, `exe.py check`, the harness's Python tests,
   `cargo xtask check-lane` (without `--cross-lane` once #1782 is in `master`; say which you used).
Fix what fails at its cause; a fault of a worker's design you cannot settle: say so in the report.

Do not write the HANDOFFs, QUEUEs or the epic file, open no pull request: the runner does. Push after
every merge and fix. Notes in `/home/claude/briefs/integrate-notes.md`. Usage is tight: long waits,
small outputs, no polish. Report under 60 lines: the head, each gate with its result, what you
changed beyond conflicts, new questions or stubs, what is not checked.
