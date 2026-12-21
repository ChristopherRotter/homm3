# Web lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E21** (the web portal; `docs/epics/E21-web-portal.md`, decisions 1 to 14): **M0, the design, in progress**. M1 the open portal (T1 to T7, refined), M2 a ranked match through the web, M3 the operator's page, M4 the library, M5 the records (sketched). No product code yet.
- **The design:** `design/BRIEF.md` binds every round (the user's brief `design/brief-2026-10-23.md` joined with the epic, WEB-Q2). **Round 1** is in `design/round-1/` (README, six directions, `data.js` made by `make_data.py`, the gallery `index.html`, online for the user at https://claude.ai/artifact/PBVmAVMcsHf47k5peHXXon); built and reviewed, the user's choice is open. The art is drawn (vector) for now: the user, 2026-12-21, put generated pictures off (the key's billing).
- **Next:** the user's choice from round 1, then round 2. Beside it M1 **T1**, the skeleton, and T2 do not depend on the design (`QUEUE.md`): T1's CI job in a `shared/` pull request first.
- **Open pull requests:** none.
- **Owns** (`lanes.toml`): `web/` (made at T1), E21's epic files, this folder.
- **Versions:** none yet. The portal is of its server's version (decision 8).
- **Ids:** questions `WEB-Q<n>` (next 3), quirks `WEB-QUIRK-<n>`, stubs `WEB-STUB-<n>` (next 1 each).
- **Waiting on other lanes:** the server lane for M1 T4 (its queue and inbox); T5's replay page and the ranked tables' anonymity need it.
- **Working agreement** (a default; the user confirms it at T1): as the client lanes, a checkpoint with the user per milestone after a fresh reviewer agent, the agent deciding the inner structure; a dependency that ships, a change to another lane's paths and anything about keys or logins stops the line.

## Recent sessions

### 2026-12-21 — The brief joined to the epic, design round 1 (`claude/eager-fermat-qew505`)

The user's design brief against the epic: four questions (WEB-Q2), decisions 9 to 14, M0, M4 and M5 added. Round 1 built by six agents from one data set, reviewed (`design/round-1/README.md`, "The review") and shown to the user. Open with the user: the direction(s) for round 2, the tier bands (Glicko-2 starts at 1500, the example's Gold), billing for the image key.

### 2026-12-21 — E21's refinement (`claude/tender-volta-vs07os`, #1754)

In a cloud clone, docs only: one of four sketches refined in the same session (with E22, E28, E32). The wire and the server read for what a page can use and what it lacks; four questions (WEB-Q1). The lane opened: `lanes.toml`, this folder.
