P='/home/claude/homm3/docs/lanes/map-client/sub2/HANDOFF.md'
s=open(P,encoding='utf-8').read()
a=s.index("## Current state"); b=s.index("- **M6's dialogs' sequences** (since T6d2)")
s=s[:a]+"""## Current state

- **E24 M7** (the town screen: the epic's M7 section): **every task is done**, T9 (the review list's
  known differences made the original's, the user, 2026-12-22) but for its item 13; each in
  `docs/epics/E24-log-m7.md`, the design `E24-design-m7.md` §7 (T9: §7.89 to §7.102). **Next: the
  user's hand test of the kit `m7c`** (built before T9, at 497665a96) and its fixes; item 13 (a
  computer's style in the Thieves' Guild) once E31's #1809 merged; the split dialog's typed digits;
  then M7's closure (`QUEUE.md`). No building's window of the town screen is a notice any more.
- **Sounds** (the user, 2026-12-16): every client task names its sounds and sets its rows in
  `docs/exe/sounds.toml` (`docs/08-work-process.md`, "Sounds"); the town's rows are this
  sub-lane's (`owner = "map-client-sub2 (E24 M7)"`).
- **Beside it:** the lane (M8) and `map-client-sub1` (M6), whose shared dialogs are hosted here.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q336**, **MCL-STUB-222**
  (numbers skipped below them stay unused). Protocol **v162** (TWN-VEW-009); M6's #1808 and E31's
  #1809 say v162 too: whoever merges later takes the next number.
- **Open questions**, each built as recommended meanwhile but Q331: MCL-Q301 (the Mana Vortex's first
  second with the fifth guild: the original's slip drawn), Q330 (an ally's garrison hero's screen at a
  visit changes nothing), Q331 (its Quest Log: nothing built), Q334 (a new game without a hero: the
  player's own first town), Q335 (the Upgrade's price on another's turn: the viewer's treasury).
- **Open stubs:** `MCL-STUB-212` (a sent hero's old arrows left on the map), `-216` (a town taken later
  last in the list: the town lane asked), `-219` (an ally's hero's boxes at a town event's build),
  `-220` (Q331), `-221` (Q330).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T9's, this branch's (`map-client/e24-m7-t9`, `cross-lane`: town, server), and
  **#1807** (shared: `docs/06-security.md`'s lines for an ally's hero): watch both until they merge.
- **T9's sequences** (`town-frames --only <id>`, all in `drawn`): `hold-list`, `-hall`, `-split`,
  `-smith`, `-transformer`, `-fort` (a held button on, off, on); `build-keys`, `transformer-right`,
  `rampart-luck`, `list-arrow-switch`, `tavern-hire-visit`; `ally-hero`, `ally-garrison`,
  `ally-book`, `garrison-hero-screen`. Play games: `town-allies`, `town-ally-garrison`
  (`h3play.py run --humans 0,1`, `PLAY_LIMIT=600`); `town-university` on `conflux-play`.
"""+s[b:]
# "Recent sessions": this entry first, the two before it kept
c=s.index("## Recent sessions\n")
rest=s[c+len("## Recent sessions\n"):].lstrip("\n")
s=s[:c]+"""## Recent sessions

- **2026-12-22 to 23, M7's rest and T9 in parallel** (the user: "in parallel with subagents, you only
  coordinate"; then, of the audit's known differences: "build them like the original"). First T6e3,
  T6e4, the leftovers and R6 (four workers, a reviewer, an integrator; #1793), MCL-Q315 (a) (#1797),
  the kit `m7c`. Then T9: four workers in worktrees (the press; an ally's hero, `cross-lane`; the
  comparisons; the volumes), one integrator, this docs branch. Fifteen new recordings, each twice, ours
  exact; the audit's item 9 found half wrong by its first recording (an ally's visitor's portrait
  opens nothing); the presses acting at the release and a switch's dropped input found beside the
  list. Two CPUs: builds in two slots, recordings alone, one play game at a time, by three wrappers
  (the branch `map-client/e24-m7-run-notes`, not for merging: briefs, notes, wrappers). The VM and the
  weekly limit stopped the workers; they resumed from their notes. Gates: the integrator's on the
  merged tree, in T9's pull request.

"""+rest
open(P,'w',encoding='utf-8').write(s)
print(len(s.encode()))
