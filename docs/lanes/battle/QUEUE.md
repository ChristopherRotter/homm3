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

- 2026-12-29 (the wog lane, E35 T2c3; **yours: a SoD detail of BAT-TRN-005**): a Troll's or Wight's own
  regeneration is capped at 50 hit points as the Elixir's is: `stack_turn_start` jumps for the creatures 60, 61
  and 144 to the same code (`Heroes3.exe` 0x446F0B to 0x446F1C: the smaller of what is lost and 50). The rule
  gives them all of it back; the two differ only for a Troll above 50 hit points (the Elixir's 54) that has lost
  more than 50. ERA's own amount (20 %, or 40 % of the level-7 average) is a switch's, at E35 increment 3.

- 2026-12-29 (the hota lane, E34 M2 T2e; **M4, HotA's rules in battle**; **not to start before the user releases it at M2's checkpoint**):
  with the `hota` pack its new creatures, towns and battlefields fight by SoD's rules, and what is not
  built is named in the pack.
  - **Read already** (survey §3, "Read at M2 T2e"): luck (HT-52), the Shackles of War (HT-54), the double
    damage. They are switches (`battle.luck`, `battle.shackles`; `E35-wog.md` §5.2 has ERA's variants
    beside HotA's): your part's registry, then the `[[switch]]` row, variant `hota`.
  - **Rules, leads only:** shooters in a melee (HT-51), the Arrow Tower and Accurate Shot (HT-53), the
    hit-and-run ban and the Cyclopes at the gate (HT-54), machines guarded by their skills (HT-55), Slow,
    Armageddon and the summons (HT-38), the battle halves of the skills' numbers (HT-40; Ballistics at
    Expert always hits a wall: `HotA.lod`'s `ballist.txt`).
  - **What the pack names and has no term for:** the creatures' abilities (HT-7, HTA-STUB-1), the Cannon at
    walls (HT-8, HTA-STUB-2), Interference, Runes, Freezing (HT-15 to HT-17, HTA-STUB-3), artifacts
    (HT-14, HTA-STUB-4), the Firebird, two Devils' auras (HT-36, HTA-STUB-10), Forgetfulness' `mass`
    and 2.5 creatures a power (HTA-STUB-11), the obstacles' own draw (HT-29, HTA-STUB-8), the Electric
    Tower (HT-3), guards in named places (HTA-STUB-7), battles on ships (HT-30).
  - Each item is one of the survey's (`docs/rules/surveys/E34-hota.md` §6 names them, §1 to §3 hold what is known, "Read at …" what was read in code); the data are in `packs/hota/`, `docs/exe/hota-map.toml` names what `HotA.dll` changes in each function, and `docs/lanes/hota/TRAPS.md` says how to read it.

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
