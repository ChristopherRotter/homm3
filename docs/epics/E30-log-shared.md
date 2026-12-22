## T2b, the shared part — ADR-0032, the stream, the lab in the verify (2026-12-21, increment 2)

- **The pull request** `shared/e30-objective-generator` (allowed at RMG-Q5), label `cross-lane`: the
  draft's move out of `docs/lanes/rmg/adr-drafts/` and its repointed path touch five files of this
  lane, so plain `check-lane` refuses the branch, as it did ADR-0029's (E14 T2a).
- **Built:** ADR-0032 (the draft's ten points unchanged; its index row, ADR-0003's revision history);
  `StreamId::MAP_LAYOUT` (10), in KER-RNG-001's list and the kernel's two distinct-streams tests;
  `packs/{ab,sod,synthetic}/rmg-presets.toml` in `lanes.toml`; E30's rows in the README (1/7), the
  backlog and the global HANDOFF; AGENTS.md's rmg reading list (the current epic file, ADR-0032 while
  E30 runs).
- **The verify's clippy** runs twice where the scope holds `h3-pack-rmg`: the packages as before, then
  `-p h3-rmg -p h3-pack-rmg --all-targets --features h3-pack-rmg/lab` (xtask's `clippy_runs`, its test
  `clippy_builds_the_lab_where_the_scope_holds_it`). The second run rechecks what depends on `h3-rmg`
  (`h3-map`, `h3-game`): 53 s on the shared sandbox. No CI job changes: `clippy` stays one step.
- **The inbox** emptied (branch `e30/inbox`): RMG-QUIRK-32's "Game side" corrected from the survey
  `E09-last-rules.md` §2. Agent decisions, change freely: its "Original behavior" lost the claim that a
  single player's choice reaches the original's generator (the design note `E09-design.md` §163 says
  that holds for `h3 rmg generate` only), and its regression test's name follows E09 T87's rename.
- **Open:** `TRAPS.md`, "E30's lab", still says that no gate builds the lab: false once the pull
  request is merged (the rule never to turn the feature on in a manifest stays). The lane HANDOFF's
  "Owed in T2b's shared" is then done, and its "Owns" lacks the presets' files.
