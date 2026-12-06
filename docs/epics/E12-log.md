# E12 — the log of done tasks

The record of each E12 task, newest last (`docs/08-work-process.md`, "Keeping the start-of-session
reading small": grep the task's id, never read whole). The epic file keeps one line per task.

## Before the increments

### T1, the survey of every family, whole (2026-12-06, `adventure/e12-t1`)

**The cut** (the user at T1's start, asked whether to split it given its size: quests alone; the
three reading families; quests and information objects; or none): **whole, as decision 5**.

**Setup.** `master` 951a1d8 (F5's #1473 merged; CI's run on it green, the setup's duplicate
baseline stopped). Staged at the start from the user's repo folder: the four LODs, `Heroes3.exe`
(SHA-256 equal), `h3maped.exe`, the five DLLs, `maps.tar`, `extracted.tar`. VCMI 1.7.5 cloned. A
throwaway census project outside the repo (`h3-map` as a path dependency) shared by the families.

**How** (decision 5; AGENTS.md, "Token efficiency"): one general-purpose sub-agent per family, one
after another, each from a common brief (the rules of code reading and sources, the tools, the
section's shape, a report of at most 30 lines) plus a family brief of about ten points; each wrote
its own section and its `docs/exe/map.toml` and `structs.toml` entries, `check-exe-map` passing; the
runner committed each section, then wrote §6 and §7 from the sections' "For the cut".

| Family | Section | Size | Ids | Sub-agent tokens |
|---|---|---|---|---|
| (a) the quests | §1 | 24 KB | D-95, A-68, A-69, MOB-1-1, -2 | 357 k |
| (b) the information objects and the four spells | §2 | 18 KB | D-96, D-97, A-70, A-71, MOB-1-3 to -5 | 323 k |
| (c) the Sign, the Sanctuary, every class left | §3 | 13 KB | none | 232 k |
| (d) the inbox sorted | §4 | 12 KB | none (45 notes) | 203 k |
| (e) the performance notes | §5 | 7 KB | none | 252 k |

**Measurements** (family (e), on `master`'s code): `cargo xtask bench-check` of
`build-gates-xl-144`, `month-start-xl-144`, `reach-xl-144`, `reach-lifted-xl-144`,
`reach-sea-xl-144`, `random-play-duel-36`, `random-play-sea-36` (each within +1.01 % of its
baseline), per function with `callgrind_annotate`; CI's coverage job's logs of runs 47635795526
and 47443452385. Numbers: survey §5.

**Findings worth keeping beside the survey:** CT-60 is mis-described (an untyped class is kept as
a blocker, not dropped; §3); the scenery rule is the original's decoration flag 0x63A854; WoG's
class-63 objects would import as Pyramids today (§3, E35's); `h3_map`'s tests left CI's coverage
job with #1430 (§5); `cover_of_darkness_hide` 0x4C7BA0 is the Necropolis building's, the object's
visit is `visit_hide_area` 0x4A14B0 (§2).

**Ids:** disputes D-95 to D-97 (next 98), quirk candidates A-68 to A-71 (next 72), batch MOB-1's
rows 1 to 5 (next 6), ADV-Q70 (T2's questions, next 71). No code; no version moved.

### T2, the cut (2026-12-06, `adventure/e12-t2`)

**The cut of T2 itself:** none (docs only, one session; the runner's call, told to the user at the
start). **Setup.** `master` 9cfd33e (#1481, T1, merged); the originals staged at the start (the
four LODs, `Heroes3.exe` SHA-256 equal, `h3maped.exe`, the five DLLs, `maps.tar`, `extracted.tar`)
for the increment's later tasks; the PC left during the session. No code, no verify beyond the
docs checks.

**The questions** (ADV-Q70, `AskUserQuestion`, five rounds of four, the survey's §6.4 in its
order, each self-contained with the recommendation first): 16 as recommended; A-69 always fixed
(against `fix-optional`); three answers of the user's own: D-97 a `fix-optional` quirk if
MOB-1-4 confirms the reading; Visions' monster view a query naming the selected hero; the
Sanctuary's ally a batch row (MOB-1-6, the owner test meanwhile). Decisions 10 to 29; decision 30
the agent's calls.

**The epic:** the four increments' table; increment 1's scope and tasks T3 to T11 (the small
fixes and the ledger task first, needing no design; then the design note and drafts at ADV-Q71,
the `shared/` task, three build tasks, batch MOB-1 with its six rows, the audit); increments 2 to
4 sketched. Batch MOB-1 gains row 6 (next row 7).

**The inbox** (48 notes: the survey's 47 and the map-client sub-lane 1's E24 M6 T3a note of
2026-12-06, informational: game state hash v47, map import v33): every note left the queue,
verbatim to `QUEUE-ARCHIVE.md` ("Inbox notes placed by E12 T2"), each with its place (the survey's
§4 table and decision 30). Handed on: the town lane (E09 T74's question answered; the two coverage
modules), the ai lane (decision 27; `AI-STUB-24`, `-25` re-pointed), the map-client lane
(MCL-Q203's answer; decision 28's list of ids). The queue from 46.5 KB to about 9 KB.
