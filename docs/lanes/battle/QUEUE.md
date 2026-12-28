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

### BAT-OBS — The original's obstacle generator for a map battle (MCL-Q49, `ADV-QUIRK-5`)

- **Blocked by one reading** (needs `Heroes3.exe`): every `rand()` between the seed at 0x463A08 (`battle_side_setup`)
  and `battle_obstacles` 0x466290, in the order of the battle's start 0x462A20, for a battle with and without heroes.
  Write it into `docs/formats/installation.md` §7.66, "Draw-exactness". The rest below is ready.
- **Scope:** beside `terrain::generate_setup_obstacles`, a generator fed a `h3_kernel::rng::CrtRand` that draws as
  0x466290 does (§7.26's review re-read, §7.66): random(5, 12); random(1, 100) at most 40 for an absolute obstacle;
  the sampler over the 34 absolute records; the sampler over the usual types 0 to 90, set up once; for each tried type
  a sampler over the anchors 18 to 168. A sampler (0x50C6E0, 0x50C740) draws `rand() % n` over the values not drawn
  yet, nothing for the last. `terrain::placement`'s tests stay; the packs' obstacle order must equal the
  executable's tables (test it). Two boats, a siege and a creature bank place as today.
- **Seam:** `h3-game`'s battle start (`state/battle.rs`, where `OBSTACLES_FROM_TILE` picks the seed) passes the
  generator seeded from the tile under the quirk, today's `Rng` without it; `cross-lane` with the adventure lane.
  The obstacles only, never the battle's dice (the user, MCL-Q49 (a)). `strict-fixed` and the battle env unchanged.
- **Acceptance:** BAT-GEO-004, GAM-BAT-001 and `ADV-QUIRK-5` amended; a unit test of the samplers' draws against
  hand-computed `rand()` values; the oracle: `battle-won`'s Peasants on (5, 4) give a pond, rocks and a stump. It moves
  every `faithful` game replay with a map battle (`fixtures/replays/adventure/original/` needs the user's maps).
- **Size:** about 300 lines.

### BAT-LCK — Luck is 0 under the Hourglass of the Evil Hour, a negative one too

- **Finding (2026-12-28):** `stack_luck` 0x43DF20 returns 0 at once when either hero wears it (0x43DF2B to 0x43DF5E,
  `docs/formats/installation.md` §7.26): no Fortune, no Misfortune, no Halflings' minimum. The engine's cap comes
  last (BAT-LCK-001), which gives the same for a luck of 0 or more; a luck below 0 (Misfortune, Devils) stays negative
  in `unclamped_luck`. No roll reads that. The stats dialog shows it, and the computer's Fortune value reads it
  (`h3_battle::computer::luck`).
- **Scope:** `morale::stat`: a luck cap of 0 gives 0 whatever the sum; other caps stay as they are. BAT-LCK-001 and
  BAT-HER-003 say so, with a test under Misfortune.
- **Why it waits:** it can change the computer's choices, so it bumps `h3_battle_ai::POLICY_VERSION` and regenerates
  the AI lane's two bot reports (`cross-lane`). Do it with the next change that bumps the policy.

## Inbox

- 2026-12-22 (the map-client lane, `map-client/e24-questions-answered`, docs only; **MCL-Q49 answered by the user:
  the original's**): a map battle's obstacles are to be the original's for the tile, the obstacles only, never the
  dice: the original's generator under `ADV-QUIRK-5` (`docs/formats/installation.md` §7.66, "Draw-exactness"; about 300
  lines, its oracle `battle-won`'s pond, rocks and stump). E24's last task waits for it. The note kept in
  `docs/epics/E11-historical-rules.md` is answered with it.
  **Open 2026-12-28:** exactness needs the draws between the seed 0x463A08 and `battle_obstacles` 0x466290, which
  nobody has read; that needs `Heroes3.exe`. The rest is cut as task BAT-OBS above.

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
  (3) "Fixed the active side of the battle during a counterattack in close combat" (2.200): SoD
  keeps the acting side (+0x132C0) the attacker's during a retaliation; list its readers inside a
  strike (the area handler's casting hero 0x5A4970, §7.13; others) and compare: the engine reads
  each stack's own side, so it likely plays ERA's behaviour (a missing quirk).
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
  **Open 2026-12-28:** still waits for that reading (`Heroes3.exe`, ERA's files), then the user's checkpoint.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
