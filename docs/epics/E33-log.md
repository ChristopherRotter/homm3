# E33 — log

The full records of E33's done tasks (`E33-simultaneous-turns.md` keeps a line each). Grep a task's id.

## T1 to T3 — HD 5.8 read (2026-12-29, `adventure/e33-m1-t1`; docs only)

**Result:** `docs/rules/surveys/E33-hd-multiplayer.md`, §1 (simultaneous turns), §2 (timers), §3 (Tournament
Rules, start options, what the communities play by).

**How.** The five DLLs staged from `D:\Heroes3\HoMM 3 HotA` into `original-data/hd/` (sizes and SHA-256 in the
survey's §0). `docs/lanes/adventure/tools/hd/hd_read.py` finds strings, references and calls, decodes HD's hidden
text keys and names the game's functions in Ghidra's pseudocode; `DumpSet.java` makes that pseudocode without
Ghidra's full analysis, which hangs on an interpreter of about 450 KB in `HD_HOTA.dll` (stopped after 15 minutes;
800 functions without it take two). Each deciding place was read again in the disassembly.

**Refinements and agent's calls (change freely):**
- **The hooks of the simultaneous turns are hidden** (their targets worked out by that interpreter at load), so
  which game function a handler stands before is *inferred* there from its arguments; for two of ten the return
  address names it. Running the interpreter under emulation, as the hota lane does for `HotA.dll`
  (`docs/lanes/hota/tools/hooks/emu.py`), would settle the one *open* place (reason 5, the action in an ally's
  town window); not done, since the bound of decision 7 covers the case whatever the action is.
- **The merge** was read for its rule alone (whose side a record comes from, what counts as a conflict), as the
  epic says; the fields it takes without a test were not listed.
- **`HW_SOD.dll` and `HW_HOTA.dll` patch SoD 3.2's layout**, not the GOG build's: addresses go through the hota
  lane's map.
- T3's form: one option `Tournament Rules` that turns on a switch per rule (ADR-0031 points 4 and 5); T6 confirms.
- One source from the web answered (`h3hota.com/en/rules`); the HeroesWorld forum's thread redirects, so its rules
  are quoted from a search's excerpt and marked so.

**Found on the way:** the original's day plays all humans, then all computers; the engine does not (GAM-TRN-001,
known since E08 T6b, no stub registered): ADV-Q83.
