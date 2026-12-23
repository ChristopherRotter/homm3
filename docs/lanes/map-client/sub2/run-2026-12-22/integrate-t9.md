# Integrator of E24 M7 T9: four branches and `master` merged, the whole gates

Read COMMON.md (machine, wrappers, rules; its "Do not run check.sh …" is lifted for you),
t9-COMMON.md, and `/home/claude/briefs/reports-t9.md` (each worker's report: expected conflicts, what
the others must follow). Checkout `/home/claude/wt-gate`, branch `map-client/e24-m7-t9` (the runner made
it from `origin/master`). Merge, each its own commit, both sides' meaning kept:
1. `origin/map-client/e24-m7-t9-press`, 2. `origin/map-client/e24-m7-t9-compare`,
3. `origin/map-client/e24-m7-t9-sound`, 4. `origin/map-client/e24-m7-t9-ally` (engine and wire;
`cross-lane`: the user's consent of 2026-12-22 covers it), then `origin/master` as it stands.
`master` has M6's closure and T9 (the network meeting, protocol v160 or later), M8's hand-test fixes
(sound, battle time and chat): our protocol version is the next after `master`'s; renumber with
`python3 /home/claude/briefs/r6-renumber.py <old> <new>`.
Points that need thought:
- press and compare both let what comes during a switch or a show wait for its end (press: the other
  inputs; compare: `Switch::moves`, the moves in order): one queue in the end, as the recordings of
  both show.
- `drawn.txt`, `sequences.toml`, `h3map.py`'s lists, `sounds.toml`, `stubs.toml`, `map.toml`,
  `OPEN-QUESTIONS.md`: both sides in id order; no `tmp-*`; digests recorded again only when exact.
- The docs' §7.89 to §7.102 in number order; the log's entries: press, comparisons, volumes, ally.
- `docs/08-work-process.md`, "Faithful to the original": no known difference may stay a
  *provisional* mark in §7.73 to §7.102: each built, stubbed, or answered (cite which).

Then the gates, each once unless something is fixed after it:
1. fmt, clippy of both workspaces' changed crates, the tests of `h3-ui`, `h3-map-view`, `h3-map-client`,
   `h3-game`, `h3-towns`, `h3-adventure`, `h3-protocol`, `h3-server`;
2. release build; `h3map.py drawn` whole; `played_town_sequences --engine` with nothing unexpected; every
   `town-*` play game, M6's `market`, `guild`, `black`, `windows-game`, once `town-game`;
3. `clients/scripts/check.sh` whole (coverage 100 %); free disk first (`df -h /`), delete old targets of
   yours; 4. `cargo xtask verify --scope map-client --summary --with-original-data`, and `check-arch`,
   `check-stubs`, `check-docs`, `check-rules`, `check-lane --cross-lane`; coverage of the root crates' new
   lines if the disk allows; 5. `exe.py sounds --check`, `exe.py check`, the harness's Python tests.
Fix what fails at its cause. Do not write the HANDOFFs, QUEUEs, the epic or the README; open no pull
request. Push after every merge and fix; notes in `/home/claude/briefs/integrate-t9-notes.md`. When the
code will not change any more: `touch /home/claude/done/gates-t9`. Report under 60 lines: the head, each gate
and its result, what you changed beyond conflicts, questions or stubs, what is not checked, and the
sentences the review list needs (which bullets are settled now).
