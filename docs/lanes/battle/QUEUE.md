# Battle lane — QUEUE

Pre-refined tasks of the battle lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E23, the original's battle AI, is **closed** (2026-10-24; `docs/epics/E23-original-battle-ai.md`, its log's "T7 — the closure"; the cuts of its tasks: OPEN-QUESTIONS BAT-Q52 to BAT-Q61 and the epic file). E04b closed on 2026-10-12, E04c on 2026-10-16 (their epic files and logs; their cuts: OPEN-QUESTIONS BAT-Q10 to BAT-Q27, BAT-Q37 to BAT-Q50).

E26, the fair system actor, is **closed** (2026-11-30 at increment 1, the user at its checkpoint; `docs/epics/E26-fair-system-actor.md`, its log's "T6"): BAT-STUB-18 cut as the walker's, a refused cast chosen again, increment 2 (the guess) left as a sketch.

**Paused** (the user, 2026-11-30): the lane filed its inbox and did its code items, then paused. Restart it with E11 (the historical rules of RoE and AB, refined 2026-10-24, Q58; `docs/epics/E11-historical-rules.md`: T1 with the user's original media) or the user's choice. The tasks below came out of the inbox on 2026-12-28; new inbox notes wait below them.

### BAT-2i — Batch 2i, BAT-Q58 and the candidates never staged, played by an agent

- **Needs:** the original game under Wine (`clients/capture/README.md`), so the staged original files.
- **Scope:** `docs/experiments/README.md`, "Batch 2i" (24 rows, three maps) and "Candidates for the next batch" to
  "From E04c". An agent writes the specs and plays them in hot seat, both sides commanded, as 2g and 2h were
  (`experiments/agent/ai.py`); nothing is left for the user to play. **OV-2 first:** BAT-Q27 (the Orb of
  Vulnerability lifts the Unicorns' aura) rests on batch 2e, played with plain HD, against the code (0x5A8592).
  BAT-Q58 needs a computer hero who casts Hypnotize (batch 4b's set-up).
- **Forced draws:** the README's "The capture harness and what is not staged": KC-1 (`curse`, 0x44070C, a site to add
  to `xdd.c`), the Rust Dragon (`acid`, there), TU-4 (0x445490, to map), FD-1 to FD-3 (0x447510, to map), TU-2 (b)
  (the Magic Mirror's chance, to map). The other rows need none.
- **Acceptance:** `experiments/results/E04b-batch-2i.md`, and each question the rows decide put to the user with its
  result (BAT-Q28, BAT-Q32, BAT-Q58, BAT-Q66 to BAT-Q73, BAT-Q75).

## Inbox

- 2026-12-29 (the client lane, E29 M1; notes and one check; `docs/rules/surveys/E29-hd.md` §1, §4):
  - **BAT-Q73, a third reading:** HD+ measures a berserk shooter's target to the nearer hex of a two-hex stack, both ways
    (0x445490), and shoots at the nearer of its hexes, a draw between equal ones (0x4457DD; HR-3).
  - **To check (HR-14):** HD's page says a quick combat under HD+ gives what Auto Combat without spells gives on the screen (read: a human's
    hero is not cast for, 0x422DA0); whether our two agree is not tested.
  - **The experiments' records:** HD on the user's Complete does not run its `Heroes3.exe` (4.0) but HD's own copy of SoD 3.2. Batches noted
    "SoD 4.0 Complete, plain HD" or "through the HD Mod launcher" most likely ran that (the launcher's check read in 5.8, *inferred* for
    5.6). The two are the same source and no result is known to depend on it; the notes in the catalog and `experiments/` name the wrong build.
  - Any lane: `E29-hd-places.tsv` says whether HD touches a function.

- 2026-12-29 (the map client's sub-lane 1, E24's last task, `map-client/e24-last`, `cross-lane` with the user's consent; **nothing to do**):
  your map battles' own obstacles (BAT-GEO-004, #1846) show in the client: the recorded battle sequences are compared with them again (the task's
  log, "The first pull request").

- 2026-12-29 (the wog lane, E35 T2c3; **yours: a SoD detail of BAT-TRN-005**): a Troll's or Wight's own
  regeneration is capped at 50 hit points as the Elixir's is: `stack_turn_start` jumps for the creatures 60, 61
  and 144 to the same code (`Heroes3.exe` 0x446F0B to 0x446F1C: the smaller of what is lost and 50). The rule
  gives them all of it back; the two differ only for a Troll above 50 hit points (the Elixir's 54) that has lost
  more than 50. ERA's own amount (20 %, or 40 % of the level-7 average) is a switch's, at E35 increment 3.

- 2026-12-29 (the hota lane; **released by the user**, E34 decision 13, HTA-Q5; **batch B, start now**): HotA's rules and content in battle, B1 to B8 of
  `docs/epics/E34-hota.md`, in that order, one checkpoint at its end. This restarts the lane. **Merge early:** B2 (the
  client lane's button), B6 (the town lane's Runes buildings), B7 (the adventure sub-lane 2's battles on ships). B8 waits for the hota lane's H1. Before it: the epic's "Working side by side", `docs/lanes/hota/TRAPS.md` (reading `HotA.dll`), HotA's staging set (`docs/rules/surveys/E34-installation.md` §7).

- 2026-12-01 (the wog lane, E35 T1f, WOG-Q5; **yours: SoD battle bugs ERA fixes, a check for
  `faithful`**): the Ballista's and the Dread Knight's double damage; the damage against a low
  Defense (Q-0005's staging); a counter-strike's active side; a two-hex creature's step back;
  Berserk's saved extra round; clones in the battle's results and Vampirism on a clone. ERA 2.304
  fixes each (survey `docs/rules/surveys/E35-wog.md` §4.3's first groups, §5.3 "New flags"); no
  ledger holds them. Check whether the engine reproduces SoD's behaviour for each; where `faithful`
  should keep it, add a flag (on in `faithful`, off in `strict-fixed`; E35's increment 3 adds the
  two ERA profiles' columns, both off), else record the engine's behaviour in the ledger; an
  ambiguous class is the user's. ERA's wording: its `CHANGELOG.md` (the `game bug fixes
  extended.dll` entries), on the PC in `original-data/wog/era-2.304/` (read for facts only, E35
  decision 7). No deadline; before E35's increment 3.
  **Prepared 2026-12-01 (119th session; ERA's `CHANGELOG.md` read, the user's answers):** each item
  with ERA's wording (version), the engine and the next step.
  (1) "fix for double damage for Ballista shots and 'Double Damage' skill like Death Knights"
  (2.204): SoD and the engine add +100 % to the bonus sum (BAT-WAR-006, death blow: the base
  damage doubled, the wiki's formula). **The user: an ERA rule, not a SoD bug** (as its luck
  rewrite, 2.205): a battle switch with an `era` variant, built in E35; no `faithful` flag (the
  wog lane told).
  (2) "Fixed damage calculation for units with low defence" (2.153): the hook not located yet;
  read it against BAT-DMG-002's staging (`installation.md` §7.10, Q-0005): if it is Q-0005's
  staging, Q-0005's entry says ERA fixes it; else a new flag.
  (3) "Fixed the active side of the battle during a counterattack in close combat" (2.200):
  **corrected 2026-12-28** (the coordinator's reading of `Heroes3.exe`; `installation.md` §7.63 has the swap): SoD
  does swap the acting side +0x132C0 for the counter-strike (melee_attack 0x441E2F to 0x441E35) and back (0x441E4C to
  0x441E52). What it does not swap is the last activated stack, +0x132B8 and +0x132BC: cast_spell (0x5A0116) and the
  creature cast's log line (0x5A902D) take the caster from it, so a Dragon Fly's Weakness cast in a counter-strike
  should be logged under the attacker's name (read, not observed; medium confidence). Whether ERA's fix means that is
  not settled.
  (4) "backward movement for two-hex creatures" (2.300): to read (the hook's site, then the
  engine's two-hex steps, BAT-MOV-*).
  (5) "fixed saving of extra berserk round and defense on unit" (2.205; and later "Berserk cast as
  a result of a retaliatory strike or shot will no longer reset at the end of its duration"): to
  read against BAT-MAG-025.
  (6) "fixed possibility of vampirism when attacking clones" (2.205): the engine drains from every
  living target, a clone too, as SoD: a fix-optional flag (on in `faithful`), new
  `BAT-QUIRK-31`; the registry is shared (a `shared/` PR first) and a flag re-hashes the faithful
  replays' headers (`TRAPS.md`, "Packs, replays").
  (7) clones in the battle's results: no changelog line (2.200 has "a bug with cloning monsters
  when reaching the monster limit"); the survey's grouping likely comes from the plugin's hook
  names (E35 survey §3.3): read its debug map (`original-data/wog/era-2.304/DebugMaps/`).
  Next (the user: findings now, the build next session): the code reading of (2) to (5) and (7)
  with `scripts/exe.py` and the plugin's map, then one checkpoint with the flags proposed, then a
  `shared/` PR for the registry and the battle PR.
  **Open 2026-12-28:** still waits for ERA's change log and debug maps and the other points' reading, then the
  user's checkpoint.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
