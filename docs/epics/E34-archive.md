# E34 — archive: closed milestones

Moved out of `E34-hota.md` verbatim when a milestone closes, so that the epic file holds what is
open and the decisions that apply to the whole epic. Each task's full record is in `E34-log.md`
(grep its id).

## M1 — The reading, the survey and the reference (closed 2026-11-30 at T1d, HTA-Q2)

Scope: what HotA 1.8.1 changes and adds over SoD, measured and placed. The only code is the
harness's and the readers' local tools. Nothing is decrypted into the repository.

- **T1a — The installation and the reading's map.** **Done** 2026-11-30
  (`docs/rules/surveys/E34-installation.md`, `docs/exe/hota-map.toml`, the tools in
  `docs/lanes/hota/tools/`; the record in `E34-log.md`). The facts went into the lane's survey
  file, not `installation.md` (the battle lane's).
- **T1b — The survey.** **Done** 2026-11-30 (`docs/rules/surveys/E34-hota.md`: 72 items, HT-1 to
  HT-72, by lane and class; the tools `hota_dat.py`, `hota_tables.py`; the record in `E34-log.md`).
  HotA 1.8.1 has **three** new towns: Bulwark (1.8.0) besides Cove and Factory.
- **T1c — The harness under HotA.** **Done** 2026-11-30 (`clients/capture/hota-setup.sh`, the
  runbook's "HotA", the `hota` recipes recorded twice, identical; the record in `E34-log.md`).
  Wine refused HotA only through a Wine 9 bug, fixed in the harness's `xdd.dll`.
- **T1d — The checkpoint with the user.** **Done** 2026-11-30 (HTA-Q2: decision 3 corrected,
  decisions 6 to 9, M2 refined; the decoder shown, naming 4 180 entries; the record in
  `E34-log.md`).

Exit: the survey with every difference classed and placed; HotA's archives readable locally (the
decoder's output checked against what the game shows); one HotA screen per class recorded twice
under Wine, identical; E18's HotA requirements written; M2 refined with the user.

