# Web lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E21** (the web portal; `docs/epics/E21-web-portal.md`, decisions 1 to 15): **M0, the design, in progress**. M1 the open portal (T1 to T7, refined), M2 a ranked match through the web, M3 the operator's page, M4 the library, M5 the records (sketched). No product code yet.
- **The design:** `design/BRIEF.md` binds every round (the user's brief `design/brief-2026-10-23.md` joined with the epic, WEB-Q2). **Round 1** is in `design/round-1/` (README, six directions, `data.js` made by `make_data.py`, the gallery `index.html`, online for the user at https://claude.ai/artifact/PBVmAVMcsHf47k5peHXXon); the user chose on 2026-12-28 (the verdict: `design/round-2/README.md`). The art is drawn (vector) for now: the user, 2026-12-21, put generated pictures off (the key's billing). **Round 2** is in `design/round-2/` (README with the review; online at https://claude.ai/artifact/GEAGCNv4CtbhcKNLmEjyyJ), the user chose on 2026-12-28 (the lobby opens with the match, the ladder is to scale) and it is refined in place: one design over every screen, `floodlight` as the base with `floor`'s hex hall, emblems and plain tables, `liquid`'s glass and table list, `altitude`'s vertical ladder; `core.js`/`core.css` are the foundation, one file pair per group of screens.
- **Next:** the user's word on the refined design (what still to change, or M0's end), and on the queue's rules. Beside it M1 **T1**, the skeleton, and T2 do not depend on the design (`QUEUE.md`): T1's CI job in a `shared/` pull request first.
- **Open pull requests:** none.
- **Owns** (`lanes.toml`): `web/` (made at T1), E21's epic files, this folder.
- **Versions:** none yet. The portal is of its server's version (decision 8).
- **Ids:** questions `WEB-Q<n>` (next 4), quirks `WEB-QUIRK-<n>`, stubs `WEB-STUB-<n>` (next 1 each).
- **Waiting on other lanes:** the server lane for M1 T4 (its queue and inbox); T5's replay page and the ranked tables' anonymity need it.
- **Working agreement** (a default; the user confirms it at T1): as the client lanes, a checkpoint with the user per milestone after a fresh reviewer agent, the agent deciding the inner structure; a dependency that ships, a change to another lane's paths and anything about keys or logins stops the line.

## Recent sessions

### 2026-12-28 — Round 1 judged, round 2 (`claude/eager-fermat-qew505`)

`master` merged (protocol v168; the server lane's inbox kept from both sides). The user's verdict recorded in `design/BRIEF.md` and `design/round-2/README.md`. Round 2: the data (`make_data.py`) and the foundation made and checked, then five builder agents, one per file pair (`lobby`, `ladder`, `records`, `wiki`, `states`). All 24 screens built, reviewed in both themes at three widths, shown to the user. A republish needs the artifact's live version (`get_artifact`) and leaves `make_data.py` and the README out. The user's answer: "Match first, to scale"; the other versions removed, the player's page, the phone ladder and the 200-table hall reworked. The tier bands and the start became the operator's (WEB-Q3, decision 15): the pages read both from the data, the sample hall starts at 1200. Open with the user: the numbers round 2 invented (its README, the last paragraph).

### 2026-12-21 — The brief joined to the epic, design round 1 (`claude/eager-fermat-qew505`)

The user's design brief against the epic: four questions (WEB-Q2), decisions 9 to 14, M0, M4 and M5 added. Round 1 built by six agents from one data set, reviewed (`design/round-1/README.md`, "The review") and shown to the user. Open with the user: the direction(s) for round 2, the tier bands (Glicko-2 starts at 1500, the example's Gold), billing for the image key.

### 2026-12-21 — E21's refinement (`claude/tender-volta-vs07os`, #1754)

In a cloud clone, docs only: one of four sketches refined in the same session (with E22, E28, E32). The wire and the server read for what a page can use and what it lacks; four questions (WEB-Q1). The lane opened: `lanes.toml`, this folder.
