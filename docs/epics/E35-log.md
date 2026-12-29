# E35 — log

The record of E35's tasks: what each read, found and decided, beyond the one line in the epic file.

## T1a — the catalogue of the installed ERA build (2026-11-30, increment 1)

**Scope, as refined** (verbatim from the epic):

- **T1a The catalogue of the installed ERA build.** Copy the WoG mod, WoG Scripts, `h3era.exe`,
  `era.dll`, the plugins, the AfterWoG patches and the debug maps into `original-data/wog/era-2.304/`.
  A catalogue (the survey's §1, `docs/rules/surveys/E35-wog.md`; the build's identity lines for
  `installation.md` go to the battle lane's inbox): every
  file with size and SHA-256, the archives' layouts (`hmm35wog.pac` and the others), the text
  tables that differ from SoD's and the new ones with their columns, the scripts with their
  WoGify option numbers (`zsetup00.txt`), the plugins and which are on. `h3-formats` reads the
  `.pac` archives already (LOD); anything it cannot is noted for the battle lane's inbox.

**Done** in one session (the user: "continue work on E35"), no sub-agent.

- **Copied** on the PC (its shell, `cp -r --parents`, the installation only read) into the
  repo's gitignored `original-data/wog/era-2.304/`: `Mods/WoG`, `Mods/WoG Scripts`,
  `Mods/list.txt`, `DebugMaps/`, `Help/`, ERA's 15 top-level files (and Complete's `EULA/`).
  *Agent's call, beyond the scope:* also `Mods/Era Erm Framework` (WoG Scripts' `mod.json`
  requires it; its `9999 era - consts.erm` defines the option constants half the scripts read)
  and `Mods/WoG Fix Lite` (active, below WoG Scripts in the load order; for decision 3). 560
  files, 159 MB. Packed for staging as `original-data/wog/era-2.304.tar` (the first 528) and
  `era-2.304-extra.tar` (the two mods); staged with `extracted.tar` and `install/Heroes3.exe`.
- **Hashed** on the PC: the whole WoG installation (`install-era-2.304.sha256`, `.sizes`: 2 284
  files) and Complete's (`install-complete.sha256`: 291), beside the copy. Every copied file's
  hash equals the installation's. Committed: `docs/rules/surveys/E35-wog-era-2.304-files.tsv`
  (hash, size, path of the 560).
- **Listed** (scratch Python, not committed; listings in `original-data/wog/listings/`): every
  LOD (`.pac`), SND, VID and ZIP entry, each LOD entry inflated and hashed; the 80 TXT entries
  extracted. The tables compared with SoD's (`extracted/H3bitmap`) field by field with a port of
  `h3_formats::text::Table::parse`; the port gives the crate's record counts exactly (17 404 in
  `hmm35wog.pac`, 1 321 in `wog scripts.pac`).
- **`h3-formats` checked** with a throwaway example (removed): `lod::LodArchive` reads all 15
  `.pac` archives, every entry; `text::TextTable` parses all 80 tables. Nothing for the battle
  lane's inbox but the identity lines; ZIP (texts in `wog_lang.zip`) is not read by our crates,
  needed only if T1d's harvest wants those texts.
- **The scripts' options:** each script's `UN:P` reads, numbers or `!#DC` constants resolved
  through the script, `9000 wog - consts.erm` and Era Erm Framework's consts (three loops over a
  variable stay unresolved by design), against `zsetup01.txt`'s ERM column. The dialog's
  `Script` column is classic 3.58's script number (by the headers), so ERA's renumbering is
  matched at T1c, not guessed here.
- **The executable:** `h3era.exe`'s VERSIONINFO names `H3WOG.EXE`; its first four sections have
  `Heroes3.exe`'s RVAs and sizes but other code. H3API's 325 ported functions: 290 begin with the
  same six bytes at H3API's (3.2) address in `h3era.exe` as at ours (4.0) in `Heroes3.exe`, 6 at
  ours. So `h3era.exe` is WoG's patched SoD 3.2 build, unencrypted (the battle lane's inbox: a
  lead for E11).

**Findings** (survey §1): ERA 2.304 with the WoG mod 3.9.20 (the kernel 3.9.31 by the
changelog); all of Complete's files present byte for byte but `SMACKW32.DLL`; the load order's
rule (lower in `Mods/list.txt` wins) makes WoG Scripts' 231-row `zsetup01.txt` the dialog's,
and ten community mods add scripts or plugins to every game (an oracle needs a cut mod list in a
copy); 39 of WoG's 78 tables equal SoD's, 14 change (47 creatures, Centaurs shoot, 27 artifacts,
Mithril, Resurrection out of Necropolis guilds, the generator's tables), 25 are new (stack
experience, Commanders, banks, demolition, dwellings, the dialog); 216 options, 182 read by a
script, 20 through the map rules' loop, 14 by none (code); 27 plugins (26 on), 33 binary patches (21 on).

**Corrections to the refinement's first look** (epic, "What the first look found"): 27 plugins
in `EraPlugins`, not 25 (corrected there); 12 of the 33 patches are off.

**Not done, as scoped:** no reading of what a plugin or patch does (T1c), no feature list (T1d).

**Problems met:** the PC's shell kills a background job when its call ends (the first hashing
run died; done in foreground calls of under 30 s each instead). Deleting is not allowed in the
PC's connected folders by default: two partial hash files were moved to
`original-data/wog/_to_delete/` for the user to delete (gitignored, harmless).

## T1b — sourcing WoG 3.58f (2026-11-30, increment 1)

**Scope, as refined** (verbatim from the epic):

- **T1b Sourcing WoG 3.58f** (with the user). The user provides the installer (their media or
  the official 3.58f release); it is installed into a folder of its own, its files hashed and
  copied into `original-data/wog/3.58f/`; whether it runs on the user's machine (or under Wine)
  is recorded: it decides whether experiments can be played in it. The released WoG source:
  where it is, which licence; stop and ask before reading it (licence doubt, AGENTS.md).
  **Stop for the user.**

**Done** in the same session as T1a, with the user at two points.

- **The sources.** The user named `ERA-Projects/era-project-eng` (MIT) as ERA's source. Read
  through GitHub's pages and raw files: it is ERA's packaged build (binaries, mods, data; no
  source), its tag `2.304` (`233993be`) byte-identical to the installation (`ERA_Project.ini`,
  `era.dll`, `h3era.exe`, `hmm35wog.pac` fetched and hashed); its MIT notice is "Copyright (c)
  2023 ERA-Projects". The sources proper: `ethernidee/era` (with `vfs`, `b2`, `era-modern`) and
  `GrayFace/wog` (WoG 3.59 alpha), neither with a licence. **WOG-Q2** (interactive): read all of
  them for facts only, as `Heroes3.exe` under ADR-0009 amendment 3 (decision 7); 3.58f is
  sourced (decision 1 stands). Nothing of the sources was read beyond their front pages, file
  lists and headers.
- **The installer.** The user installed onto a Complete 4.0 copy (Windows 10) and SoD 3.2
  (Windows 7): both failed after its language notice. The user then unpacked
  `allinone_358f.exe` beside a fresh Complete copy (`D:\Heroes3\HoMM 3 WoG 358f`, connected) and
  the package was catalogued without an installation: `unar` reported checksum failures in
  `main2`/`main4`, `unrar` (Ubuntu's `unrar` package) tests every part intact and unpacks it.
  The installer's own scripts (`ACTION.TXT`, `H3BITMAP.TXT`, `H3SPRITE.TXT`) give the
  installation's result exactly (survey §2.3).
- **Copied** to the PC's `original-data/wog/3.58f/package/` (14 files, hashes in
  `package.sha256`; the folder's own hashes beside); unpacked in the sandbox to
  `original-data/wog/3.58f-x/` (3 877 files, 96 MB; not on the PC, re-made with `unrar`).
  Committed: `E35-wog-3.58f-files.tsv` (the package and the 283 non-asset files).
- **Measured:** `h3wog.exe` against `h3era.exe` section by section and at H3API's 325 functions;
  the 38 tables against SoD's and ERA's (the scratch tools of T1a, a port of
  `h3_formats::text`); the 78 scripts against ERA's dialog's classic numbers.

**Findings** (survey §2): `h3wog.exe` and `h3era.exe` share SoD 3.2's patched base byte for
byte; WoG's own code section was rebuilt by ERA (0x7E366 → 0x835FB bytes). 3.58f's 38 tables:
10 change SoD's, 28 are WoG's; against ERA 21 equal, 14 differ, 3 are 3.58f's only; ERA alone
changed `arraytxt`, `credits`, `Rmg.txt`, `Rand_trn.txt` and grew `sptraits.txt`. 3.58f's
`zsetup01.txt` does not parse under the engine's reader. Scripts 00 to 77; ERA's dialog lacks
0, 22, 24, 62, 63, 77 and adds 253. The package bundles no original game file (the AB files
are 1-byte placeholders). Documentation inside: `patch358f_hard_coded_changes.txt`,
`patch358f_script_changes.txt` (for T1c and T1d).

**Not done, as scoped:** no installation; whether 3.58f must run follows T1d's oracle choice.
The cause of the installer's failure is not established (a guess: its registry lookup).

## T1c — the diff (2026-11-30, increment 1)

**Scope, as refined** (verbatim from the epic):

- **T1c The diff** (next). Text tables field by field (3.58f against ERA, each against SoD); the
  scripts script by script (same, changed, new, removed; ERA's `ScriptsToEra260` conversions
  noted); the code: where WoG's code lives in each build (patched executable, DLLs, plugins),
  matched against SoD's map where the build allows. The output's listings stay out of git, a
  committed summary in the survey.

**Done** in a cloud sandbox without the user (no input needed, as queued).

- **Staged** from the PC: `era-2.304.tar`, `era-2.304-extra.tar`, `extracted.tar` and 3.58f's
  `main1` to `main5` (`main5` carries `ZCmpMus.txt`, the 38th table); every file checked against
  `E35-wog-era-2.304-files.tsv` and `E35-wog-3.58f-files.tsv`, the parts unpacked with `unrar`.
- **Read for facts** (decision 7): the released source `GrayFace/wog` (`T1` only, a sparse clone):
  the tracing macro's id (`file × 10⁶ + line`) and the file numbers, the hook tables' layout
  (`Callers`, `Accessers`, `Copiers` in `_B1.cpp`), `LoadCrTraits`, the option names in `erm.h`;
  the header of `Tools/ScriptsToEra260` in the user's installation (read on the PC, not copied).
- **Scratch tools** (Python with `pefile` and `capstone`, kept with the listings, not in git): a
  port of `h3_formats::text` reading records at CRLF only; a field-by-field table differ; the
  object-template comparison; the script pairing; the function match (normalised bodies, exact
  then similar); the hook-table and binary-patch decoders; the debug maps' hook names.
- **Listings** (in the PC's `original-data/wog/listings/`, `t1c-listings.tar`): the three builds'
  tables, `diff-358f-era/` and `diff-sod-358f/` (every changed field), `objects-358f-era.txt`,
  `zsetup01-358f-era.txt`, `scripts-final-pairs.tsv`, `code/code-match.tsv` (every function,
  its partner and ratio), `code/hooks-*.tsv`, `afterwog-patches.txt`, `plugin-hooks.txt`.

**Findings** (survey §3): WoG's tables end records at CRLF only; the game plays `ZCrTrait.txt`,
never `crtraits.txt`, and reads `ZObjcts.txt` (the generator `ZAObjts.txt`, the editor
`ZEObjts.txt`). Of the 14 differing tables only `zcrtrait` (four new creatures' values),
`crexpbon` (two Fearless bonuses removed) and the object lists change numbers; the rest is text,
placeholders and the dialog (224 options against 216; texts to JSON; one default off). ERA's
script number is 78 − the classic one; 3 classic scripts removed, 17 ERA files added, 5 kept, 21
edited, 49 rewritten by the command measures. Both builds hook the same 326 SoD sites (ERA 13
more); WoG's own code matches 685 functions identically and 319 closely of 1 215; `zvslib1.dll`
is the same code. Options 7 and 8 have no direct read in ERA's section. `game bug fixes
extended.dll` names 120 hook handlers (decision 3's list).

**Corrections to §1 and §2:** §1.5's record counts of `zcrexp`, `znpc00`, `zmess00` were LF
splits; §2.6's "0, 24, 77 missing" are files ERA keeps under 78, 54 and 1.

**Not done, as scoped:** no semantic reading of each script pair, function or plugin (T1d's, per
feature); the ratios measure code and command shape, not behaviour. The ERA CHANGELOG's per-script
history was not read (a source for T1d).

## T1d — the survey of every feature and ERA fix, the checkpoint (2026-11-30, increment 1)

**Scope, as refined** (verbatim from the epic):

- **T1d The survey** (next; `docs/rules/surveys/E35-wog.md`). One entry per feature: the core
  (Commanders, stack experience, the new creatures and their abilities, the artifacts, the
  heroes' specialties, the objects) and each WoGify option: what it does, the rules and lanes it
  touches, its sources (the script, the code, `wog features.html`, `ERM-Help.chm`, the wiki),
  its difference between the builds, its random draws, a size estimate, and its classification
  (WoG rule, ERA fix, slip, interface only). The ERA fixes listed with a proposed
  classification. **Stop for the user:** the oracle (decision 1), the mod set and each fix's
  class (decision 3), which features are built and in what order.

**Done** in a cloud sandbox with the user present for the checkpoint.

- **Staged** from the PC: `era-2.304.tar`, `t1c-listings.tar` and 3.58f's `main1` to `main5`
  (checked against `package.sha256`, unpacked with `unrar`).
- **Read for facts** (decision 7): `wog features.html` (byte-identical to 3.58f's `WoG
  Features.htm`: it describes 3.58f), split by section, the core's sections read; the dialog's
  texts of both builds compared option by option (word similarity of the descriptions); every
  ERA script's header (its change notes since 2004); ERA's `CHANGELOG.md`, its `game bug fixes
  extended.dll` entries (about 150 bullets) and a keyword filter of its WoG entries (264 lines);
  the AfterWoG `fix towers damage` patch disassembled (a reversed division made a
  multiplication, in the arrow tower's target choice and the battle's end test).
- **Counted** with scratch tools (in `/home/claude/t1d`, not kept: an options table from both
  dialogs, the scripts' command and random-draw counts per pair, the generator of §4.2's tables
  from hand-written annotations): 233 option numbers, 207 in both builds.
- **Cross-referenced** ERA's fixes with the ledgers: BAT-QUIRK-5, -13, -17, -20, -22, -25, -29,
  ADV-QUIRK-18, -46, -54, the Dimension Door entries, AI-QUIRK-2 and -4, TWN-QUIRK-18.

**Findings** (survey §4): the core is 17 entries, three XL (stack experience, Commanders, the
new creatures); the options are 208 WoG rules (88 on by default), 5 ERA rules, 18 interface, 2
out; their 82 rule scripts weigh 10 L, 32 M, 40 S. ERA's fixes fall into seven groups: SoD's
battle, adventure and computer bugs (many already in the ledgers), WoG's own bugs, ERA's rule
changes shipped as fixes (luck, starting armies, the first dwellings, the computer's spoils,
poison and Dispel, Shackles of War), the battle's random stream, and interface or crashes. Of 33
AfterWoG patches four touch rules among the 21 on; the 12 off are not in the oracle.

**The checkpoint** (WOG-Q3, one `AskUserQuestion` round of four, a recommendation each):

1. The oracle: **ERA 2.304 + WoG 3.9.20** (recommended) — decision 8.
2. ERA's fixes of SoD's bugs: the user's own answer, **an ERA profile** that, when used, sets the
   relevant bugs' flags to fixed — decision 9 (over "fixed whenever WoG is on", recommended).
3. ERA's rule changes: the user's own answer, **optional switches** built so that the engine can
   plug in ERA's or HotA's behaviour, as the two will overlap or collide — decision 10 (over
   "rules of the wog set", recommended).
4. The build: **the core, then every option** (recommended) — decision 11.

**Handed on:** the hota lane's inbox (decision 10: HotA's changes to the same SoD rules are the
other variant of each switch). T1e takes decisions 9 and 10 into the ADR draft and E18's
requirements.

**Not done, as scoped:** no rule written to the catalog; each feature's full reading (its
script pair line by line, its functions, `ERM-Help.chm`, the wiki) is its build's. A source for
later: ERA's changelog links the plugins' sources (`daemon1995/h3era_plugins`), not read
(decision 7 applies; its licence to note when read).

## T1e — the ADR draft, WoG's requirements for E18, the review (2026-11-30, increment 1)

**Scope, as refined** (from the epic): the ADR draft in `docs/lanes/wog/adr-drafts/` (the `wog`
pack and its options registry, their place in the ruleset hashes and the replay header, Commanders
and stack experience as state, the seams with each lane and who builds what, the import of a WoG
map, ERM's exclusion, the vision's amendment, the ERA profile, the switches that take ERA's or
HotA's variant); WoG's requirements for E18 beside E34's. Stop for the user's review.

**Done** in a cloud sandbox with the user present; docs only, no original data staged.

- **Read:** ADR-0006, -0007, -0009; the packs' profiles (`base:faithful`, `base:strict-fixed`;
  `Ruleset::compile`'s `pack:name` key, unlisted flags off); `GameRuleset`, `GameSetup`, the
  adventure replay header, `h3-contracts`' `ArmyStack` and `BattleOutcome`, `arch.toml`'s
  `h3-heroes` (shared layer, the battle's forbidden edge); E11's decision 4 (the edition follows
  the packs); E34's survey §3 and §6 (HotA's requirements (1) to (7)); the ledgers' entries §4.3
  names (classes, flags, defaults); the catalog's rules behind the switches (BAT-LCK-001, -002,
  BAT-FLE-001, HER-BAT-006, GAM-SET-001, TWN-SET-003, ADV-HFT-001, BAT-MAG-044, TWN-GRO-001).
- **Wrote:** the draft `wog-extension.md` (13 points); the survey's §5: W1 to W19 (WoG's
  requirements, cross-referenced to HotA's), 13 switches with their SoD, ERA and HotA variants and
  rule ids, the ERA profiles' flags (five off, four to compare, BAT-QUIRK-25's bundle split, seven
  already fixed everywhere, about 20 new flags by lane) and WoG's flags.

**Findings for the build:** profiles are flag lists in `base` (`base:<name>`), so a profile placed
in `wog` could not be chosen without it; `original_ai_slips` bundles every slip of the original
computer (BAT-Q55) while ERA fixes two, so the ERA profiles need it split; Q-0003 (no luck
without a hero) is subsumed by HotA's luck variant; the town's dwelling index (TWN-GRO-001: 7
levels and their upgrades) does not hold WoG's 8th level or HotA's second upgrade; the starting
army's chances are already data (GAM-SET-001), so its switch can be a gated override.

**The review** (WOG-Q4, one `AskUserQuestion` round of four after the draft was sent):

1. Where the ERA profile lives (`base:era` recommended): the user's own answer, **two profiles**,
   `era-base` (SoD's quirks ERA fixes) and `era-fixed` (also ERA's own issues, as found) —
   decision 12; the session kept them in `base`.
2. Who sets a switch (the edition's default, any variant at setup, recommended): the user's own
   answer, **E18 settles it**, leaning to the recommendation, with **the packs' precedence**
   (the last applied wins, the user ranks WoG and HotA, a toggle that is off yields to the lower
   pack) — decision 14.
3. Who builds: **the split with `h3-wog`** (recommended) — decision 15.
4. ERA's fixes of WoG's bugs: **flags** (over the oracle without a flag, recommended), so a
   profile can replay 3.58f's bug — decision 13. The session's reading of the answer "Flags, era
   on": both ERA profiles have ERA's fix (flag off), `faithful` the bug (flag on); to correct at
   T1f if meant otherwise.

The draft and §5 were revised to the answers; the hota lane's inbox got the switch table and
decision 14. **E34's checkpoint merged meanwhile** (HTA-Q2, #1258): E18 now also makes HotA and
WoG playable together in one game; its note in this lane's inbox was taken into §5.1 (W16; W18,
the original numbers both claim, creatures from 150 and artifacts from 141; W19, WoG's per-town
and per-creature tables lacking HotA's content) and the draft's points 1 and 3, then archived
(`docs/lanes/wog/QUEUE-ARCHIVE.md`). **Shared:** `shared/e35-t1e` (ADR-0009 amendment 4, decision 7; the vision's
non-goal). **Not done, as scoped:** the draft stays Proposed until E18's shape (exit criterion 2);
no registry, flag or ledger written; `lanes.toml` and `arch.toml` change when increment 2 is cut.

## T1f — the cut of increments 2 onwards, the checkpoint (2026-12-01, increment 1)

**Scope, as refined** (from the epic): the cut of increments 2 onwards, each with its owner, rules,
ledger entries and exit; a checkpoint with the user. Its inputs: the ADR draft's point 8 (who
builds what), the survey's §4.5 (the order) and §5 (E18's requirements, the switches, the
profiles' flags).

**Done** in a cloud sandbox with the user present; docs only, no original data staged. Start:
#1261 and #1262 merged, the scoped verify passing, CI green on `master`.

- **Read:** the epic, the ADR draft, the survey's §4.1, §4.2 (parsed: 191 table rows and page 5's
  42 bans), §4.3, §4.5 and §5; E34's M2 and M3 to M7 (the model for a refined increment and a
  sketch); `lanes.toml`, `arch.toml`'s layers, the catalog's contexts (`xtask/src/rules.rs`).
- **The placement of the 233 options** (each once): the core increments 3 to 8 take 33 (3: 7, 8;
  4: 900, 229, 231, 245, 742; 5: 3, 6, 66, 76, 186, 253; 6: 0, 9; 7: 1, 2, 4, 10, 902; 8: 5, 137
  to 143, 165, 195, 196, 242, 252): the core switches and the options that only parametrize a core
  feature. Options I takes the 68 other rule options on by default (adventure 43, battle 16, town
  1, the setup 8: page 4's switch 101 and the seven bans on by default), options II the 112 others
  (page 4's 22 rules and page 5's other bans as one batch each); the 18 interface options go to the
  clients (12); 184 and 903 are out. The survey's lanes split the options I by their first lane;
  the hero skills (35, 103, 217) and the enhanced skills' hero-level parts sit in `h3-heroes`
  (the adventure lane's).
- **Wrote:** the epic's "How the building is cut" (what holds for every increment: E18 first, the
  tests with and without `wog`, the rules' homes with a new catalog `wog.toml` for `h3-wog`, the
  WoG ledger, the wire, the inboxes), increment 2 refined (T2a the paths and the readers, T2b the
  frame, T2c WoG's content, T2d SoD's content changed, T2e the options, T2f the harness under
  ERA), increments 3 to 14 cut (needs, owners, options, rules, ledger entries, exit); increment 1
  and the refinement's first look moved to `E35-archive.md`; the survey's §5.3 notes the inbox
  notes.

**Findings for the build:** a new rule context `wog` needs `xtask/src/rules.rs` and the catalog's
README (shared, T2a); `packs/` is the battle lane's but a pack's own folder can move to its lane
(`packs/hota/` at E34's T2a); `h3-heroes` is the adventure lane's, so the hero-level parts of WoG's
skill options are that lane's; VCMI implements Commanders and stack experience, a second source to
compare (`04-rules-and-sources.md` §2); the Sphinx's riddles are flavour text, not harvested (Q13),
so increment 8 decides how an answer is checked; T2a's readers and T2f's harness need nothing of
E18's shape.

**The checkpoint** (WOG-Q5, one `AskUserQuestion` round of four after the cut was sent):

1. ERA's layer: **right after the pack** (recommended), over after the core and last — decision
   16.
2. The lanes' items: **per increment, the SoD bugs ERA fixes now** (recommended), over nothing now
   and everything now marked blocked — decision 17. The notes went to the battle, adventure, rmg
   and ai inboxes (survey §5.3's "New flags": 7, 5, 1 and 3 items).
3. "Flags, era on": **confirmed as T1e read it** (recommended), over ERA's fix in every profile
   — decision 18.
4. The later layers (multi-select): **all three** — the computer player (11), the generator (13),
   WoG with HotA (14) — decision 19.

**Shared:** `shared/e35-t1f` (the README's and BACKLOG's E35 rows: increment 1 closed, 2 refined,
3 to 14 cut; `lanes.toml`'s comment: the paths join at T2a). **Not done, as scoped:** no code, no
pack, no inbox item for increments 2 onwards (decision 17); the ADR draft stays Proposed until
E18's shape.

## E18's fold and T2a1 — the draft and the epic on ADR-0031, the lane's paths (2026-12-04, increment 2)

With the user, in a cloud sandbox, docs and `xtask` only. E18 closed on 2026-12-01 (ADR-0031,
Q61) and left two items in the inbox: fold its shape into the draft and the epic. WOG-Q6 at the
start (one `AskUserQuestion` round of two): the fold and T2a's shared part this session, the
readers next (decision 20); the draft stays Proposed until increment 2's checkpoint (decision 21).

**The fold.** The draft keeps its 13 points' numbers (ADR-0031 and E18's log cite them): points 2
to 4 now point to ADR-0031's points 5, 4 and 6 and keep only WoG's use (the keys, the dialog's
defaults, the `requires`, ERA's variants behind `wog`'s toggles, on by default); point 5's
profiles set flags only; point 7's shape is ADR-0031 point 8; point 8's shared row is the ERA
columns and the seam's fields, a `shared/` pull request in the increment that needs them; points
12 and 13 are done (ADR-0009 amendment 4, the vision). The epic: decision 14's note; "How the
building is cut" maps W1 to W19 to ADR-0031's points and names what each increment still waits for
(the base game's epics, the counts audit's `CT-` fixes); increment 2's T2a cut in two, T2b's counts
and tables on ADR-0031 points 7 and 9, T2e rewritten as the options' table (an option declared in
`options.toml` is one the setup accepts, so each is declared by the increment that builds it, and an
undeclared one is refused by name as unknown: *agent's reading, to confirm at T2e*); increment 4
takes `arch.toml`'s `h3-wog` (`arch.toml` declares workspace members only); increment 14 on
ADR-0031 point 11. The battle lane's note of 2026-12-01 applied: the Ballista's and the Dread
Knight's double damage is a switch (`switch.battle.double_damage`, survey §5.2, now 14 switches),
no longer a "New flags" item of §5.3.

**T2a1** (`shared/e35-t2a1`, #1420): `lanes.toml` gives the lane `packs/wog/`,
`crates/h3-harvest/src/wog*`, `crates/h3-wog/`, `docs/rules/catalog/wog.toml` and
`docs/rules/quirks-wog.md`; `xtask/src/rules.rs` takes the context `wog` (`WOG-`, a test); the
catalog's README and `04-rules-and-sources.md` name it; README's, BACKLOG's and the global
HANDOFF's rows. `check-lane` (shared: 7), `check-rules`, `check-docs`, `cargo test -p xtask` (77),
fmt and clippy pass. **Finding for T2a2:** the `wog` module sits in the battle lane's crate, so the
lane's scoped verify builds no package of its own: `h3-harvest`'s tests and clippy run by hand.

## T2a2 — the readers (2026-12-04, increment 2)

With the user, in a cloud sandbox, the same session as the fold. WOG-Q7: the module's two lines
in the battle lane's files (`lib.rs`, `examples/original_data.rs`) go in the wog pull request,
labelled `cross-lane` (decision 22). Staged from the PC: `era-2.304.tar`, `era-2.304-extra.tar`,
T1c's listings, `install/Data/H3bitmap.lod` and `H3ab_bmp.lod`.

**Built** (`crates/h3-harvest/src/wog.rs`, `wog/original.rs`, `wog/tests.rs`):
`parse_mod_list` and `mods_in_order` (`Mods/list.txt`, the lower the higher; the oracle's mods
`ORACLE_MODS` in the list's order, an unlisted one refused); `Archive` (a `.pac` in memory with
its parsed directory, entries inflated on demand), `Layer` (a mod's `Data/*.pac`, sorted by file
name; a name in two archives of one layer refused) and `Resources` (the mods' layers over SoD's
`H3bitmap.lod`: `find` serves a name from the highest layer that holds it; `names_with_extension`
lists every name with its serving layer and archive); `parse_table`, the engine's text rules with
records at CRLF only, as T1c's reader. Twelve tests on synthetic archives and folders.
*Agent's calls, change freely:* names looked up ignoring ASCII case; loose files not resolved
(none at the top of the oracle mods' `Data/`, which the check asserts); `String` errors as the
crate's.

**The check** (`wog::original::check`, run by `examples/original_data.rs` beside the rmg check,
each skipped on its own when its data are missing): the mods' order WoG, Era Erm Framework, WoG
Scripts; the six archives' sizes as the catalogue's (a unit test ties the constants to the TSV)
and their entries by kind as §1.4's (925, 79, 25, 20, 34, 2: equal); no loose table; the layers
serve 77 (WoG), 2 (WoG Scripts) and 18 (SoD) tables, 97 in all; every mod table parses by CRLF;
`artraits` 173 records (two header rows, artifacts 0 to 170), `zcrexp` 457, `zcrtrait` 232,
`zmess00` 242, `znpc00` 258, as T1c's reader gave. **Passes** on ERA's copy. By CRLF the mods'
tables hold 16 026 records (the engine's reader 18 706): the bare-LF tables are `artraits`,
`zcrexp`, `zeditr`, `zmess00`, `znpc00`, `znpc00a`, `zredits`, `zsetup00`, `zsphinx0`; SoD's own
`editor.txt` reads 889 records by CRLF and 885 by the engine's reader, as WoG's `zeditr` (noted
only: the editor's texts are not harvested).

**Survey corrected:** §1.5's "the 32 SoD tables it lacks" is 18 (SoD's 71 less the 53 WoG
carries; 32 was 71 − 39); `H3ab_bmp.lod` holds no table name `H3bitmap.lod` lacks.
**Verified:** `cargo test -p h3-harvest` (44 + the doc tests), clippy of all targets, fmt, the
example on the original data, `check-lane --cross-lane` (battle 2, wog 3), the scoped verify.

## T2b, T2c1 — the pack's frame and WoG's creatures (2026-12-28/29, increment 2)

The user: "resume work on E35". Decision 4's epics are done, so T2b was taken (decision 23), and with it
the first table of T2c, the creatures, with T2d's changes to SoD's: a frame without content would have
nothing to load. In a cloud sandbox; staged ERA's two tars, T1c's listings, the four LODs,
`Heroes3.exe`, `extracted.tar`, `maps.tar`.

**Built** (`crates/h3-harvest/src/wog/`):
- `edition.rs`: six files pinned by SHA-256 (a test ties them to the catalogue's TSV); another edition is
  refused. The hash is the module's own 60 lines (FIPS 180-4), over a dependency for a tool.
- `creatures.rs`: `ZCrTrait.txt` (197 rows, `creature_rows_of`), the records of `h3era.exe` (SoD's
  checked against Complete's), the plugin's eight flag changes, the two abilities SoD's code gives by a
  flag alone, the row differences of SoD's creatures as overrides (Centaur and Centaur Captain: 12 shots).
- `pack.rs`: the inputs, the pack's text split into `core.toml` and `battle.toml`, compiled on SoD's
  packs in both profiles before it is written; SoD's keys by original number from what its packs record.
- `h3-harvest --wog <ERA's copy>` writes it; `wog::original::check` compares the committed files byte
  for byte (`verify --with-original-data`). `packs/wog/adventure.toml` is hand-written: no creature of
  WoG's is a random monster.
- The pack's version is the edition (`era-2.304`), so a game's record says which WoG it played.

**Cross-lane, small:** `h3-harvest`'s `lib.rs` (`creature_rows` for any row count, `casts` a `u16`) and
`main.rs` (battle); a test in `h3-files` that loads a game with `wog`, plays a day and replays it
(adventure); `packaging/archive_files.py` leaves `packs/wog/*` out of the server's download while no
rule of it is played (server); `packs/README.md`'s table (battle).

**Findings** (survey §5.4): no creature of WoG's is of level 8 (W1 corrected); ERA's plugin sets the
flags its changelog names; the random draws keep SoD's 145; the Ghost's record has no undead bit.
**First reading corrected on the way:** "only `MA:L` writes a level" rested on a listing cut at 70 lines;
the full one showed two more writes, which turned out to be that command's own clamp to level 7.

**Left out, registered** (`WOG-STUB-1`): the abilities, the area shots' kind, the Emissaries, the Santa
Gremlin's casts. The Commanders are T2c3's.

**Verified:** `cargo test -p h3-harvest` (76), the `h3-files` test; clippy of both; SoD's packs
regenerated unchanged; a separate script (no code of the harvester's) against T1c's listing and the raw
records: 150 comparisons, none different.

## T2c2 — WoG's artifacts (2026-12-29, increment 2)

The user: "You are tasked to continue work on E35". #1843 (T2b, T2c1) had merged (fec3fa5). In a cloud
sandbox; staged ERA's two tars, T1c's listings, the four LODs, `Heroes3.exe`, `extracted.tar`, `maps.tar`.

**The reading first** (survey §5.5): which of WoG's artifacts the random draws hand out. None: the draw keeps
its 144 records and 141 to 143 stay disabled; the eleven bounds raised to 160, T2b's lead, are bit sets and
the map's bans. WoGify swaps them in afterwards (option 143). Checked for other writers: ERA's plugins (the
JSON overrides alone write the table, and the oracle's files give them texts alone; the dialogs and the
generator's plugin read it; the banks' plugin leaves the draw to SoD's code and its file names no artifact),
the `AfterWoG` patches, WoG's own code (the scripts' `UN:A` and a loaded game write the table; no script
clears a disabled mark).

**The question and the answer** (WOG-Q9, decision 24): asked how to keep them out as ERA does, the user chose
to mix them into the regular pool. So no change in the adventure lane: an artifact in the pack is in the draws
by its class.

**Built** (`crates/h3-harvest/src/wog/artifacts.rs`): 18 artifacts from `artraits.txt`, SoD's 141 checked
unchanged; the Crimson Shield's +2 Defense and the Barbarian Lord's Axe's four parts from the code;
`IN_THE_DRAWS`, the classes and costs the pool needs and the table lacks. Without a cost an artifact of a
merchant's stock could not be bought. `WOG-STUB-2` for the effects.

**Verified:** `cargo test -p h3-harvest --lib` (106), clippy, the original-data check (the committed pack is
the harvest's), the `h3-files` test of a game with `wog`; SoD's and AB's packs regenerated unchanged; a
separate script against T1c's listing and the executable's bytes: 75 comparisons, none different. A
throwaway count over 400 new games: WoG's artifacts in the merchants' stocks by their share of each class
(minor 358 of 1 200, major 24 of 400, treasure 33 of 1 200), none without the pack.

**Found on the way, for later increments** (written into the epic's 8, 13 and 14): an SoD map's default bans
of 141 to 143 must not reach WoG's three; the generator's quest artifacts; the Axe and HotA's Ironfist share
their four parts, which the core refuses, so `wog` and `hota` do not compile together until increment 14.

## T2c3, T2c4 — the Commanders and the stack experience (2026-12-29, increment 2)

The user: "You are tasked to continue work on E35"; asked at T2c3's design, they took T2c3 and T2c4 together and
allowed `h3-harvest`'s `main.rs` and `packs/README.md` cross-lane. #1866 (T2c2) had merged (18c2288e1). In a cloud
sandbox; staged ERA's two tars, T1c's listings, the four LODs, `Heroes3.exe`, `extracted.tar`, `maps.tar`; WoG's
released source cloned outside the repo, read for facts only (decision 7).

**Built:** `packs/wog/wog.toml` (decision 25), read by nothing yet, by two modules of `h3_harvest::wog`:
- `commanders.rs` (`WOG-STUB-3`): nine classes, six skills, 15 combined ones, ten artifacts, the 75 levels, the
  computer's weights for 18 hero classes, 156 names. The three tables are read from `h3era.exe`; numbers inside its
  code are constants with their address.
- `experience.rs` (`WOG-STUB-4`): the ranks, 23 scales, 782 bonuses in 176 entries under names of the pack's own
  for WoG's letters; a letter, modifier or number it does not know is refused.
- `Pack::files` names the harvested files; `main.rs` and the original-data check go by it.

**Findings** (survey §5.6, §5.7): the row −8 of `crexpbon.txt` is for every creature (T2b had read it as a level's);
ERA's regeneration, which the popup's "100 HP" only hints at, changes SoD's Trolls and Elixir of Life too and was
missing among the switches (§5.2, now 15); Slava's Ring as ERA's plugin corrects it; two rows with a lost `#`.
For the battle lane: SoD caps a Troll's regeneration at 50 hit points as well (`Heroes3.exe` 0x446F0B), where
BAT-TRN-005 gives all of them back.

**Verified:** `cargo test -p h3-harvest` (128), clippy, the original-data check (the committed pack is the
harvest's); SoD's and AB's packs, `core.toml` and `battle.toml` regenerated unchanged; a separate script without
the harvester's code: 1 105 comparisons, none different (each constant at its address in the three binaries, the
popup texts' numbers, every row of the three tables turned back from the pack).

## T2c5 — the map: dwellings, banks, objects, specialties (2026-12-29, increment 2)

The user: "You are tasked to continue work on E35." #1878 (T2c3, T2c4) had merged, `master`'s CI green on 9788e5e14.
In a cloud sandbox; staged ERA's two tars, T1c's listings, the four LODs, `Heroes3.exe`, `extracted.tar`,
`maps.tar`; WoG's released source cloned outside the repo, read for facts only (decision 7).

**Built:** `h3_harvest::wog::objects`, two outputs.
- **`packs/wog/adventure.toml`**, now generated (its hand-written part moved to `crates/h3-harvest/src/wog/adventure.toml`,
  as `hota`'s): 21 dwellings, 10 creature banks, SoD's Naga Bank as WoG changes it, the two-way monoliths' channels
  8 to 15, 30 objects of WoG's own as each is without its option.
- **`wog.toml`:** the footprints and options of the 30 objects, the 8th level's guards and the town creature each is
  offered with, the two specialties.
- The banks' creatures are read from the code that writes them (41 `mov`s), the dwellings' from the patch table.
- Stubs `WOG-STUB-5` (what the dwellings and the Emissaries' banks do), `-6` (the objects), `-7` (the specialties).

**The templates:** `zobjcts.txt` adds 265 to SoD's; a map carries the template of each of its objects, so only the
footprints a rule will place by are harvested (WoGification's, increment 8). The rest are a table of the survey for
the import.

**Findings** (survey §5.8):
- **A town has no dwelling of the 8th level:** the survey, the epic's increment 6 and the town lane's note assumed one.
  The map's dwelling gives its owner a creature a week, offered by the town's upgraded dwelling of level 7.
- WoG changes the Naga Bank (gems for sulfur); T1c had compared tables of equal names only.
- Where ERA reads options 7 and 8 (§4.1's open lead): the week's growth.
- The darkness' radius is a count of halvings, not the popup's formula; a Darkness Dragon has it too.
- Mithril and the new chests are SoD's without their options.

**Verified:** `cargo test -p h3-harvest` (132), clippy, the original-data check (the committed pack is the harvest's);
SoD's and AB's packs, `core.toml` and `battle.toml` regenerated unchanged; a game with `wog` loads, plays a day and
replays (`h3-files`). A separate script without the harvester's code: 598 comparisons with the raw tables, the
executable, ERA's object file and the guide, two different, both names the guide has otherwise (Antichrist, Hell Rift).

## Decision 27 — WoG's creatures in the random draws (2026-12-29, increment 2, after T2c5)

The user asked whether the creatures' list `not_random_monsters` had the same reason as the artifacts' (WOG-Q9), and
agreed to one pool for the random monsters and the Refugee Camps (WOG-Q10's first half). The list is gone, and with it
`adventure.toml`'s hand-written part; a test holds that each of the 25 creatures has a level, counts for the map, a
growth and a price. In the engine's own pools (`AdventureRuleset::random_monsters`, `faithful`; a throwaway test) WoG has
3 of 23 creatures at level 3, 1 of 19 at 4, 3 of 23 at 5, 7 of 26 at 6 and 11 of 29 at 7. No other lane's file changed.
