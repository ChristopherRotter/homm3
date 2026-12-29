# HotA lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E34** (HotA's content, HotA 1.8.1 as its own edition): M1 and M2 closed (`docs/epics/E34-archive.md`): the `hota` pack is in, what is not built is named in it (HTA-STUB-1 to -12). **M3 to M7 released 2026-12-29** (decision 13, HTA-Q5): a batch per lane in two waves (`docs/epics/E34-hota.md`).
- **Next:** **H1** (`QUEUE.md`): the skills' numbers and the override they need; the battle lane and the adventure's sub-lane 2 wait for it at their batches' ends.
- **Open pull requests:** `shared/e34-release` (the release, `cross-lane`). **A squashed or rebased pull request makes those stacked on it conflict with their own changes:** merge `master` up the stack with `git merge-tree --write-tree --merge-base=<the merged branch's head>`.
- **Owns** (`lanes.toml`): E34's epic, surveys and experiments, this folder (with the reading tools in `tools/`), `crates/h3-harvest/src/hota*` and `crates/h3-harvest/examples/hota*` (decision 9). HotA's rules and clients are built by the domain lanes (decision 4); `docs/exe/`'s files for `HotA.dll` are shared, the capture harness, `packs/hota/`, its gap-fill file and the survey common.
- **Versions:** the pack's `version` is `harvest-1`.
- **Ids:** questions `HTA-Q<n>` (next 6), quirks `HTA-QUIRK-<n>` (next 1), stubs `HTA-STUB-<n>` (next 13), decisions next 14, survey items `HT-<n>` (next 73).
- **Waiting on other lanes:** nothing for H1; H2 for every batch.
- **Working agreement:** a checkpoint with the user per batch; tokens first; HotA's installation `D:\Heroes3\HoMM 3 HotA` read-only; nothing of HotA's committed but findings, addresses, our names and harvested numbers (decision 1). Read in the cloud sandbox (staging set: `E34-installation.md` §7) or on the user's computer (`device_bash`; the Python tools run there in seconds).

## Recent sessions

### 2026-12-29 — M2 closed, M3 to M7 released (`shared/e34-release`)

The user's word after merging #1870 to #1875. The batches cut by what waits for what; two adventure sub-lanes; the pack and what is written with it common paths; the lanes' inbox entries now pointers to the epic. T2e's entries had the town screens at the client lane: they are the map-client lane's.

### 2026-12-29 — M2 T2e: the rules listed, the inboxes filled (#1875)

Same session as T2d. HotA's column of E35's switch table read in `HotA.dll` (survey §3, "Read at M2 T2e"); the pack lists 21 changed rules by their proposed switches (HTA-STUB-12); seven inboxes. The hook reader missed 42 patches of a kind (`skip`), found and in `hota-map.toml` now (`TRAPS.md`).

### 2026-12-29 — M2 T2d: SoD's content changed (#1870 to #1872, #1874)

In a cloud clone, one session. `hota::creatures` and `hota::changes` compare HotA's tables of the game's names with what the packs below give (`hota::game`) and write the differences as overrides; what code changes is in the gap-fill file, read in the start-up routine that writes every table of the game (survey §2). Two leads of the survey were taken back by HotA itself. `hota::parts` does the same for the towns and the map's objects, on two new override kinds of their parts. HTA-STUB-10, -11. Records: `E34-log.md`.
