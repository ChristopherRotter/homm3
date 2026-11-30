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
