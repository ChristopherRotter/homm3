# ADR-0009: License and reference-material policy

- Status: Accepted
- Date: 2026-09-30
- Deciders: user (OPEN-QUESTIONS Q1, answered 2026-09-30), recorded by the E01 session

## Context

The user originally wanted the license to be as open and permissive as possible, and said VCMI may be consulted because it is open source. VCMI's code is GPL-2+ ([Debian copyright file](https://metadata.ftp-master.debian.org/changelogs/contrib/v/vcmi/oldstable_copyright)). Code copied or translated from GPL code makes the result a derivative that must be GPL-licensed, so "permissive" and "port VCMI code" cannot both hold (options in OPEN-QUESTIONS Q1). Separately, the original game's assets and text are proprietary; the user supplies their own legitimate copy.

On 2026-09-30 the user chose option (a): **GPL-2.0-or-later for the whole project**.

## Decision

1. **Project license: GPL-2.0-or-later.** The license text is in `LICENSE` (GPL version 2); every crate declares `license = "GPL-2.0-or-later"` via the workspace manifest.
2. **VCMI may be read, and its code may be ported or adapted**, because VCMI is GPL-2+ and therefore compatible. Conditions:
   - Ported or closely adapted code carries a comment naming the origin: `// Derived from VCMI <path> @ <commit or tag>, GPL-2.0-or-later, (c) VCMI authors`.
   - The behavior still gets a rule-catalog entry with `kind = "vcmi"` provenance (repo URL + commit/tag). Porting code does not replace the rule/source/test discipline (ADR-0007, ADR-0010).
   - Ported code must still satisfy our architecture: purity, determinism and the numeric model (ADR-0003; VCMI uses platform floats, `std` RNGs and unordered containers in places), the command/validation model (ADR-0004) and the bounded contexts (ADR-0005). In practice most VCMI logic is re-expressed rather than transliterated.
   - VCMI is a strong but fallible source: it deviates from the original in places (see the source hierarchy in `docs/04-rules-and-sources.md`). Where it disagrees with other sources, the conflict rule applies.
   - VCMI may also be run as a separate process for differential (oracle) tests.
3. **Dependencies must be compatible with GPL version 2.** `cargo deny` allows only GPLv2-compatible permissive licenses (MIT, BSD, ISC, Zlib, …; see `deny.toml`). Apache-2.0-*only* crates are rejected because Apache-2.0 is compatible with GPLv3 but not GPLv2; dual-licensed `MIT OR Apache-2.0` crates are accepted under MIT. Adding a copyleft or Apache-only dependency needs a new decision. (Amendment 5: the programs are passed on under version 3 for the sake of one file; this bar stays.) Dev-dependencies (test/benchmark tooling that is never distributed, e.g. `criterion`, which pulls in the Apache-2.0-only `ciborium`) are excluded from the license check (`exclude-dev = true` in `deny.toml`) and reviewed by hand via `arch.toml`.
4. **No original assets or text in the repo.** Game data is imported at setup from the user's install by an adapter. CI and tests use synthetic content packs. Base fact tables are import-only too (Q9, decided 2026-09-30; see the amendment below).
5. Wiki/community knowledge is used as facts with labelled, linked sources; no text is copied from them into the repo beyond short, attributed identifiers/titles.
6. Project naming avoids implying endorsement by the trademark owner (Q2).

## Consequences

- Faster bootstrap of fidelity knowledge: VCMI code can be consulted and adapted directly, with attribution.
- Downstream users (clients, tools, anyone embedding the engine, including through the C ABI) are bound by the GPL when they distribute a combined work. Closed or commercial clients linking the engine are not possible without a license change, and relicensing to a permissive license later would require removing any VCMI-derived code and the agreement of all contributors.
- The dependency policy is slightly stricter than the Rust ecosystem default (no Apache-2.0-only crates).

## Alternatives considered

- Permissive (MIT/Apache-2.0) with VCMI as a behavioral reference and black-box oracle only (the previously recommended option (b)): maximum downstream freedom, but no VCMI code reuse.
- Split: permissive core, GPL adapters/clients (option (c)): more complex boundary management.
- Permissive with copied VCMI code: a license violation.

## Amendment — original data handling (2026-09-30, user decision on Q9)

- Point 4 is decided: **import-only**. Agents may copy files from the user's installation into the repo's `original-data/` directory for inspection and import; that directory is gitignored, and `cargo xtask check-arch` fails if any file under it is tracked. Nothing derived verbatim from the original game (assets, text, data tables) is committed; CI uses synthetic packs.
- The installation itself (on the user's machine, connected to sessions as a folder the user cannot make read-only) is **read-only by rule**: no edits, creations, moves or deletions, and no delete permission requests for it (AGENTS.md).

## Amendment 2 — harvested configuration is committed (2026-09-30, user decision Q13, revises Q9)

- Point 4 and the first amendment are revised: the original text tables (plus, where they lack data, the executable's static tables) are **harvested once** by a tool that lives in this repo; the tool's clean output — TOML packs `base`, `ab`, `sod` under `packs/` — **is committed** and is the configuration the engine uses. Gaps are filled from labelled wiki/VCMI sources.
- **Committed:** gameplay data (numbers, flags, levels, factions, costs, growth, …) and English names used as display names. **Not committed:** flavor text (ability descriptions, hero biographies, event texts), graphics, sound, video, and the original files themselves. The original files stay in the gitignored `original-data/` directory (`check-arch` still fails if anything there is tracked).
- Tests and CI may now use the committed packs; synthetic packs remain for tests that need controlled numbers.
- The installation stays read-only by rule.
- Consequence to watch: the committed packs contain facts and names from a trademarked game. Q2 (project naming) and any public release should keep this in mind; the user owns that decision.

## Amendment 3 — the executable's code and H3API (2026-10-08, user decisions Q29 and Q57)

- **Code reading** of the user's `Heroes3.exe` is allowed for insight (Q29) and, since Q57, preferred to a new experiment when a reliable reading settles a rule (`docs/04-rules-and-sources.md` §2). Nothing of the executable's code is committed: no listings, no decompiled code, no tool output. What is committed: addresses, our names, record layouts and findings in our own words and numbers (`docs/exe/`, `docs/formats/installation.md`).
- **H3API** (https://github.com/RoseKavalier/H3API, MIT, (c) 2021 RoseKavalier) may be used as a source of names and record layouts for the executable. Its names are ported onto this build as guesses (`docs/exe/h3api.toml`, generated, carrying H3API's copyright and permission notice) and point to where to read; they are not a source for a rule on their own. H3API code is not ported into the engine (doing so would need the MIT notice and an origin comment, as point 2 asks for VCMI).

## Amendment 4 — WoG's and ERA's sources (2026-11-30, the user's decision WOG-Q2; E35 decision 7)

- **WoG's and ERA's sources are read for facts only**, as the executable's code is (amendment 3):
  the released WoG source (`GrayFace/wog`, 3.59 alpha), ERA's engine (`ethernidee/era` and its
  libraries), the ERM scripts, ERA's plugins and patches, and ERA's package
  (`ERA-Projects/era-project-eng`). What is committed: findings in our own words and numbers,
  with addresses, file and function names as pointers. Nothing of theirs is copied, translated or
  ported into the engine; none of their files is committed.
- **Licences:** the two source repositories carry none; the package's MIT notice ("Copyright (c)
  2023 ERA-Projects") is not taken to cover the WoG team's, its other authors' or 3DO's work
  bundled in it. Porting any of it would need a new decision.
- WoG's harvested gameplay data and names go into a `wog` pack under amendment 2's rule (E35
  decision 6). HotA's files are read under the same terms by E34's decision 1 (HTA-Q1).

## Amendment 5 — the programs are passed on under GPL version 3 (2026-12-22, decided by the user, SRV-Q43)

- **The source stays GPL-2.0-or-later** (point 1): `LICENSE`, every manifest, every contribution.
- **The programs built from it are passed on under GPL version 3** (`GPL-3.0-only`): every archive of
  the server and the client, for every target, and the image. "Or later" of ours, VCMI's and
  FFmpeg's (LGPL-2.1-or-later, its section 3) allows it. One rule for all, though not every program
  holds the file that is the reason. Each package holds both texts, `LICENSE-GPL-3.txt` (the
  program's) and `LICENSE-GPL-2.txt` (its source's), and says so in the words of
  `packaging/notices.toml`'s `[licence]`.
- **The reason is one file**: `src/low/x86_64/sha3_keccak_f1600.rs` of the TLS library graviola, the
  SHA-3 of its post-quantum key exchange, under Apache-2.0 alone. Version 3 goes with that licence,
  version 2 does not (point 3).
- **Point 3 stands for all else: the bar for a new dependency is still GPL version 2.** That one file is
  its one exception, by name (`decided` in `packaging/notices.toml`); `deny.toml` allows what it
  allowed. Another crate, or another file in one, under Apache-2.0 alone is a new decision of the
  user's. So our source stays usable under version 2, by whoever builds it with another TLS library.
- **Nothing under GPL version 2 alone (`GPL-2.0-only`) may come in**, as a crate, ported code, C code or a
  runtime library: version 3 does not go with it, and the programs could not be passed on at all.
  `notices.py --check` refuses it (`[licence]`, `goes_with`), in the allowlist too.
- **What version 3 asks for that version 2 does not**, by its text, and how it is met:
  - *The source* (section 6, d): from the same place as the program, or from another server with "clear
    directions next to the object code". The release's source archive lies beside the archives;
    the image names it in its description and in `SOURCE.txt`. It stays as long as they do.
  - *What need not be in it* (section 1): "System Libraries", what comes with a compiler or a major part of
    the system and serves only to use the program with it. Our reading: GCC's runtime in the
    programs and glibc's start files are such; `SOURCE.txt` names them. The source of Rust's standard
    library, musl and MinGW-w64's runtime is given all the same.
  - *Installation Information* (section 6) is asked for a program passed on with, or for, a consumer
    product that changes hands with it. A download is no part of such a sale: nothing is owed.
  - *Appropriate Legal Notices* (section 5, d) in each interactive interface of a work based on another's
    GPL program, unless that program's own have none. Version 2 has a like rule (section 2, c). Both
    programs' usage has it, `h3-client`'s version and start too (`LEGAL_NOTICE`), in words that are
    true of a build from the source as well.
  - *Patents and locks* (sections 11, 10 and 3): an author who puts a program under it grants its users
    a licence to any patent of the author's that the program needs, may not sue over one, and gives
    up the right to forbid getting around a technical lock.

## Amendment 6 — the player's own copy of the game's files (2026-12-28, asked for by the user, E22 M4 T8)

- **The client may copy the original's files, unchanged, from the player's installation into the program's
  own folder on the player's machine, when the player says so.** The user's reason: nothing done later
  can then change or delete the installation. It is offered, never needed: "Read in place" stays.
- **Point 4 stands:** nothing of it is committed, packed or passed on. A package holds none of these
  files, and none of its lists may name their folder.
- The installation is only read, during the copy too (`h3_battle_client::writes`).
- **Who passes a used install on passes the original's files on too.** What to pass on is the download;
  the package's `README.txt` says so.
- Detail: `clients/README.md`, "The player's program, its folders and its package".

## Revision history

- 2026-09-30: Proposed (recommended permissive option (b), interim rule "do not copy or translate VCMI code").
- 2026-09-30: Accepted with the user's decision for GPL-2.0-or-later (option (a)); interim rule lifted; dependency policy narrowed to GPLv2-compatible licenses.
- 2026-09-30: Amended: Q9 answered (import-only, gitignored `original-data/`, installation read-only by rule).
- 2026-09-30: Amended (E02 T1): Q13 revises Q9 — harvested gameplay data and names are committed as packs; original files and flavor text are not.
- 2026-10-08: Amendment 3 (`shared/exe-map`): code reading and H3API (Q29, Q57).
- 2026-11-30: Amendment 4 (`shared/e35-t1e`): WoG's and ERA's sources read for facts only (WOG-Q2, E35 decision 7).
- 2026-12-22: Amendment 5 (`e22-gpl3`): the programs are passed on under GPL version 3, the source stays GPL-2.0-or-later (SRV-Q43).
- 2026-12-28: Amendment 6 (`e22-first-start`): the client may copy the original's files into its own folder on the player's machine, when the player says so (the user, E22 M4 T8).
