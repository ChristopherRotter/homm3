# E34 — HotA 1.8.1's installation, archives and patches (M1 T1a)

The reading's map for E34 (HotA's content): what the user's HotA installation is, how its archives
are laid out, and what `HotA.dll` changes in the game's code. Read 2026-11-30 from
`D:\Heroes3\HoMM 3 HotA` (read-only) and the copies staged into `original-data/hota/install/`.
Nothing of HotA's is committed here: sizes, hashes, layouts, counts, addresses and our names only
(decision 1 of `docs/epics/E34-hota.md`).

Addresses: `0x` + six digits are the GOG `Heroes3.exe`'s, the build `docs/exe/map.toml` describes.
**`h3hota.exe`'s addresses are written `H:` + six digits** (no `0x`), because `check-exe-map` reads
every `0x` + six digits as a GOG address. `HotA.dll`'s are eight digits (`0x10170DD0`).

## 1. The files

`HotA_Setup.ini`: "Main Version=1.8.1". The installation also holds HD 5.8.0 (E29), whose own
copies of `HotA.dll`, `HotA.dat` and `hota_me.dll` sit in `_HD3_Data/` (the root's are plain
HotA's).

| File | Bytes | SHA-256 |
|---|---:|---|
| `HotA.dll` | 2 589 696 | `1fa9ad209e756d55e9578b290c4fe6c9ba030d3b52af2085e530416a61ac10c2` |
| `HotA.dat` | 394 985 | `da6f506f1ab7b499d23f2c99c8f25d13f5f1ec852cc71f9bd3b56c6aa2a390af` |
| `h3hota.exe` | 2 932 736 | `b5f2f793af0986050fb41df7209c25d861ae0f837af52bb3bd6864ba4de84f41` |
| `h3hota HD.exe` | 2 932 736 | `5aaab925f06cccf23bb09814767590a95b84a557eb33d244800520be4f1f18de` |
| `hota_me.dll` | 2 749 440 | `365eb0c5c01adbeaec6a46e12d49ba2c710150270600ace496496eb432dea240` |
| `HotA_Update.dll` | 324 608 | `e7be8fbcc4052307a2020931117bfbd5dfc95e20f1e7517779ae9e8014b4480f` |
| `HotA_launcher.exe` | 373 248 | `831d55439670563a5666a1a8d0759e946fa1c6666f8c4fd5f962b14466266376` |
| `h3hota_maped.exe` | 2 772 992 | `ccf1e8424d913aa409ecc168f87fb20edd64c3a56d412f2878065fc261bc6113` |
| `h3hota_cmped.exe` | 1 711 616 | `0385d94534bfa407ec3053218c6edf8922cf4db74644189a7204cea0affd7ddb` |
| `h3hota_tmpled.exe` | 2 211 328 | `bbcd479a9fc4a8f657ba589dba653c4bc1bdacfaa9d8031725fcca6062b40a3c` |
| `HotA_Data/hota_te.dll` | 1 626 112 | `bb7a17743e4eeb050b3a705f226c0c065a5750ef64fa68b0e86c73cf19cc651c` |
| `Data/HotA.lod` | 111 378 616 | `3797f706f5a9aa7a3e8f0309f3d19823f28992ae656f5e6a89eeb7a35dc52847` |
| `Data/HotA_lng.lod` | 9 008 325 | `0004afa10a7337099056e6fd776fc2fb40f9f732b6d52133fcc20b962b882972` |
| `Data/HotA.snd` | 12 662 668 | `bf3606a7d7ae5e9722bdb6a5b8e59253ee7d5c367f82929d85c46426a051086e` |
| `Data/HotA_lng.snd` | 178 530 | `67df3918cfe4151f350f152cf6c8340b5d656614740306bcfafe6027b590239e` |
| `Data/HotA.vid` | 120 093 844 | `bf9939b0933a4854e611263db56934d77c681ca0d056107de15c83023dfae1a4` |
| `Data/HotA_ext.lod`, `HotA_l_ext.lod` | 92 each | `54965747b0d19e7dbbdecbff274dec48f3e667bf575a928baea96fd151502996` (empty LODs) |
| `Heroes3.exe` | 2 732 032 | `aac39e8c…` (the GOG build of `installation.md` §1, unused by HotA) |

`HotA.dll`'s link time is 2026-10-01; HotA's launcher can replace it (`TRAPS.md`).

### The reference executable is `h3hota.exe`, laid out as SoD 3.2

**HotA does not run on the GOG `Heroes3.exe`** the repo's map describes. `h3hota.exe` is the game
in SoD 3.2's layout, the build whose addresses H3API uses (`docs/exe/h3api.toml`'s `h3api_va`),
with a loader stub at its entry (in `.text`'s slack, past the code) that loads `hota.dll`, calls
its export `MainProc` and jumps to the game's own entry, its imports renamed (`nullmss`, `KeRNeL32.dll`) and a link time of
0x31313131. Every address `HotA.dll` patches is an `h3hota.exe` address: H3API's `H3Lod::Load`
is at H:4FAF30 there with the same code as GOG's at H3API's port. The two builds' functions match
almost one to one: of `h3hota.exe`'s 7 742 functions (`scripts/exe.py`'s bounds), 7 304 have the
same instructions as a GOG function (addresses aside) and 395 more pair with one by position
between them; the hook reader (§6) carries an address across that way.

## 2. `HotA.dat`

A plain container (no compression, no encryption), little-endian:

| Field | Type |
|---|---|
| magic | `HDAT` |
| version | u32, 2 (the reader accepts no other) |
| count | u32, 433 |
| entries | `count` × entry |

Entry: a key (u32 length + bytes, `monst150`), a path (the same, `Monsters\monster150.str`, empty
for 271 entries), u32 n (9 in every entry) and n strings (art names, names, descriptions or whole
embedded text tables), u8 has-record and, when 1, u32 length + a record, then u32 m and m i32
(4 values, 8 for heroes).

| Path folder | Entries | Record |
|---|---:|---|
| `Monsters\` | 50 | 116 bytes, the game's creature record (`installation.md` §5's layout) |
| `Heroes\` | 59 | 92 bytes, the game's hero record (§7.1's layout) |
| `Classes\` | 6 | 64 bytes, a hero class |
| `Castles\` | 45 | 17 to 648 bytes: a town's tables (costs, dwellings, buildings' coordinates, defs and order, hordes, spells, the siege's art) |
| `Artifacts\`, `Banks\` | 1 each | none (text: an artifact's cost and slot, a bank's guards) |
| (none) | 271 | none: text tables (`misc`, `editor`, `objects`, `object_subclass`, `mapeddescr`, `rmgobjects`, …) |

So HotA's new creatures, heroes, classes and town are records in the game's own layouts, in
`HotA.dat`, not rows of `CRTRAITS.TXT` and its siblings. It holds flavour text (descriptions,
biographies): read for the harvest, never committed.

## 3. `HotA_lng.lod`

A plain LOD (`installation.md` §3), kind 200, 225 entries: 60 text tables, 92 DEFs, 22 PCXs,
40 MSKs and 11 campaigns (`.h3c`). Its tables against `H3bitmap.lod`'s (SoD's) of the same name:

- **59 are SoD's tables**, 24 of them byte for byte (`ArtSlots`, `CastInfo`, `CrGen4`, `CrGenerc`,
  `Garrison`, `HallInfo`, `HeroScrn`, `MINEEVNT`, `MineName`, `Overview`, `PlColors`, `PriSkill`,
  `RESTYPES`, `SkillLev`, `TCommand`, `TentColr`, `TownName`, `TownType`, `TvrnInfo`, `lcdesc`,
  `randsign`, `regions`, `turndur`, `vcdesc`).
- **35 changed.** More rows: `HCTRAITS` (40 → 45, widest row 51 → 56 fields), `HOTRAITS`
  (159 → 161), `HeroSpec` (160 → 161), `artraits` (362 → 363), `SeerHut` (99 → 119, 7 → 10),
  `EDITRCMD` (115 → 125), `randtvrn` (355 → 357), `Help` (641 → 642). The same shape:
  `CRTRAITS` (186 × 25), `SPTRAITS`, `SSTRAITS`, `CrBanks`, `BldgSpec`, `BldgNeut`, `Dwelling`,
  `ObjNames`, `ARRAYTXT`, `GENRLTXT` and the rest: changed values or wording, read by T1b.
- **1 is new**: `NEWTUT.TXT` (28 rows).

## 4. `HotA.lod`: a hashed directory, plain data

`HotA.lod` is **not encrypted**. Its data are the usual zlib streams; only its directory is
obfuscated. Read from `HotA.dll`'s hooks on the archive functions (`archive_search` 0x4FA660,
`archive_find` 0x4FAA70, the entry reader and the size readers: `docs/exe/hota-map.toml`'s lines
with area "resources") and checked on the whole file:

- The header is a plain LOD's (`LOD\0`, kind 200, count 5 232) with a **key `k`** in the u32 at
  offset 12, where a plain LOD has 0. `k` = 0xB5A4D744 here. HotA treats an archive whose `k` is
  0 or 0x7E0213 as plain. The other 76 header bytes are filler.
- Each 32-byte entry is reordered: u32 **FNV-1a 32 of the name in lower case** (no name is
  stored), u32 offset ⊕ `k`, u32 size ⊕ `k`, u32 compressed size ⊕ `k` (0: stored), u8 3 when
  compressed (0 when stored), and 15 bytes the game never reads.
- The game looks a name up by hashing it and scanning the entries; HotA's low hooks in the game's
  readers take size and offset from the new places.
- The 5 232 entries tile the file exactly (the directory, then the data, to its last byte); all
  3 869 compressed ones inflate to their stated size.

There is no secret: the only key is in the file. What is lost is the names.
The engine's reader is `h3_harvest::hota::lod` (M2 T2a1, the tool's reading half ported);
`cargo xtask verify --with-original-data` checks it on the staged file (`hota::check_installation`):
the 5 232 hashes are all distinct, and each entry's flag byte is 3 exactly when it is compressed.
`HotA.dat`'s reader is `h3_harvest::hota::dat` (§2; its record flags are all 0 or 1). The
naming below is `h3_harvest::hota::names` (M2 T2a2, the tool's naming half ported; the same
listing and the same decoded bytes on 1.8.1): `cargo run -p h3-harvest --example hota_list --
lod|decode …` with the tool's `--names` and `--scan`, and `check_installation` names with the
recipe below when `original-data/hota/scan/` is staged.
**`docs/lanes/hota/tools/hota_lod.py`** (our code; it reads the user's archive and writes only into
`original-data/hota/`) lists the entries and rewrites the archive as a plain LOD. It recovers
names by hashing candidates: SoD's and `HotA_lng.lod`'s entry names, the names the maps mention,
names and bare tokens (tried with each extension) in `HotA.dat`, `HotA.dll`, `hota_me.dll`,
`HD_HOTA.dll`, `h3hota_maped.exe` and `HotA_lng.lod`, the archive's own text entries, and each
found name with its numbers varied and, since T1d, under every town's two-letter code (`tbcsback`
gives Cove's `tbcvback`; the codes `cv`, `fa`, `bu` read off the siege backgrounds). **4 180 of
5 232 entries are named** (80 %; T1a's 4 096 and 84 of the three towns' screens); the rest keep
`#<hash>.<kind>` (947 PCXs, mostly 96 × 64 and 32 × 32 pictures, 31 DEFs, 24 MSKs, 50 others).

**Checked** with the repo's readers (`h3_formats::lod::LodArchive`, `h3-assets`' DEF, PCX and MSK
decoders, `h3_formats::text::TextTable`), the rewritten archive opens and its entries decode:
1 783 DEFs (every frame), 1 946 PCXs, 1 106 MSKs, 13 text tables. Not yet readable by them:

- **265 `P32F` pictures and 25 `D32F` DEFs**, 32-bit formats (their first four bytes) that SoD has
  not;
- **30 DEFs whose frame sizes count the frame's 32-byte header** (SoD's do not), so the last
  frame reads 32 bytes past the file's end in a decoder that trusts the size.

These are the client lanes' concern when E34's M5 draws HotA's art (a trap in the lane's
`TRAPS.md` until then).

## 5. Maps and templates

- `Maps/` holds 243 maps: 49 RoE (0x0E), 55 AB (0x15), 70 SoD (0x1C) and **69 HotA**: format
  **0x20**, then a u32 **sub-version 10** (HotA 1.8.1's). About 28 bytes of HotA's fields follow
  before the SoD header's "any player" byte and map size (offset 37; 36, 72 and 180 in the
  first maps, so HotA's larger sizes too). `random_maps/` holds 29 files the user's earlier HotA generated: 26 of
  format 0x20 sub-version **6**, 1 SoD, 2 empty.
- VCMI 1.6.5 reads HotA maps up to sub-version 3 only (`MapFeaturesH3M.cpp`, `getFeaturesHOTA`:
  a higher one is refused), so 1.8.1's fields have no reader to port: E34's M3 reads them from
  `HotA.dll`'s map loader.
- `HotA_RMGTemplates/` holds **35 `.h3t` templates**, 3.4 KB to 3.6 MB (6.2 MB in all): **text**,
  tab-separated, starting with `Pack` and tabs, like SoD's generator tables. Read in full by
  E34's M7.

## 6. `HotA.dll`'s patches

`HotA.dll` (base 0x10000000, imports only KERNEL32, USER32, ADVAPI32 and SHELL32; export
`MainProc`) patches the game in memory through **`patcher_x86.dll`** (loaded by name, its
`_GetPatcherX86@0`), through a wrapper of its own. Each patch is set up by its own small
installer function (2 419 of them, 8 067 call sites) that records a patch object; the target
address, the handler and the hook's options are **encoded** at the call site (a per-installer
constant, a subtraction and an xor) and decoded only when the object is applied; handlers are
reached through generated stubs (`mov eax, …; sub eax, …; xor eax, …; jmp eax`). An anti-tamper
measure, not a format: nothing of it reaches the game's rules.

**The hook reader** (`docs/lanes/hota/tools/hota_hooks.sh`, our code; Python with capstone,
pefile and unicorn) finds every installer call site, recovers its arguments, runs the installer
and its apply method under emulation against a stand-in patcher that records the decoded call,
and carries each target from `h3hota.exe` to the GOG build (§1). Its result, by our names, is
**`docs/exe/hota-map.toml`** (one line per patched GOG function: its `h3hota.exe` start, name,
area, patch count by kind, handler addresses). 8 066 of 8 067 sites decode (one target is
computed at run time):

| Kind (`patcher_x86`) | Patches |
|---|---:|
| low hook (HotA code runs before an instruction; `WriteLoHookEx`) | 3 922 |
| dword written (`WriteDword`: a value, a call's target, a table's address) | 1 818 |
| high hook (a call or a whole function replaced; `WriteHiHook`) | 949 |
| data patch from a format (`CreateDataPatchVA`) | 818 |
| byte written | 471 |
| jump | 57 |
| assembled code (`CreateAsmHookVA`, `CreateAsmPatchVA`) | 31 |

**42 more, found at M2 T2e** (`skip`: the code from one instruction to a later one left out): their
installer (0x10049850) is called without the patcher object, so the first reading missed them; the
luck's resets are among them. `hota-map.toml` has them (8 108 patches, 1 693 functions); the counts
here are the first reading's.

7 963 targets fall in the GOG build's code (7 899 at the same instruction of an identical
function, 59 aligned inside a changed one, 5 approximate) in **1 692 functions**; 103 fall in
data or are computed at run time (`[[data]]`, `h3hota.exe` addresses only).

**By area** (inferred from the function's name or its nearest named neighbour, a first sort for
T1b, not a reading):

| Area | Functions | Patches | Handlers |
|---|---:|---:|---:|
| adventure (map, heroes, objects, turns) | 551 | 2 600 | 1 232 |
| battle | 305 | 1 818 | 1 005 |
| screens | 260 | 1 147 | 550 |
| towns | 193 | 1 005 | 403 |
| computer player | 144 | 574 | 415 |
| generator | 129 | 478 | 314 |
| resources (archives, art, sound) | 90 | 250 | 125 |
| network, other | 20 | 91 | 58 |

HotA touches about a fifth of the game's 7 741 functions; its own handlers number about 4 000.
T1b starts from this table: a rule difference the data and the wiki leave open is looked up by
area, then read at its handler.

## 7. The staging set (cloud sandbox)

Into `original-data/hota/install/` (gitignored), from the installation: `HotA.dll`, `HotA.dat`,
`h3hota.exe`, `hota_me.dll`, `HotA_Setup.ini`, `Data/HotA.lod`, `Data/HotA_lng.lod`,
`Data/HotA_ext.lod`, `Data/HotA_l_ext.lod`; for more names `HD_HOTA.dll` and `h3hota_maped.exe`. For the harness
(T1c, `clients/capture/hota-setup.sh`) also `patcher_x86.dll`, `patcher_x86.ini`, `nullmss.dll`,
`binkw32new.dll`, `HotA_Settings.ini`, `HotA_Data/` (`mss32.dll`, `mp3dec.asi`, `zlib.dll`,
`msvcp120.dll`, `msvcr120.dll`), `Data/HotA.snd`, `Data/HotA_lng.snd`, `Data/HotA.vid` (one
call each for `HotA.lod` and `HotA.vid`) and the maps a recipe plays (`Maps/[HotA] Face To
Face.h3m`), with the GOG game's staging set in `original-data/install/` (`setup.sh`'s). For the
survey (T1b) `docs/lanes/hota/tools/hota_dat.py unpack` and `hota_tables.py` (SoD's tables from
`original-data/extracted.tar`).
The GOG `Heroes3.exe` into `original-data/install/` (`docs/exe/README.md`, "Setup"). On the
user's computer, `docs/lanes/hota/tools/scan_install.py <installation> <repo>/original-data/hota/scan`
lists SoD's archive names, the maps' names and formats, the templates and the text tables'
comparison without staging SoD's archives; stage its four outputs. Then:

    pip install capstone pefile unicorn
    docs/lanes/hota/tools/hota_lod.py decode original-data/hota/install/Data/HotA.lod \
        original-data/hota/HotA.decoded.lod --names original-data/hota/scan/{sod_names,map_defs}.txt \
        --scan original-data/hota/install/{HotA.dat,HotA.dll,hota_me.dll,HD_HOTA.dll,h3hota_maped.exe} \
        original-data/hota/install/Data/HotA_lng.lod                       # about 15 s
    docs/lanes/hota/tools/hota_hooks.sh                                   # about 20 s

The same naming in Rust (M2 T2a2): `cargo run -p h3-harvest --example hota_list -- decode` with
the same arguments (about 28 s in a debug build). For the readers' check alone
(`hota::check_installation`) the recipe's files suffice: `HotA.dat`, `HotA.dll`, `hota_me.dll`,
`HD_HOTA.dll`, `h3hota_maped.exe`, `Data/HotA.lod`, `Data/HotA_lng.lod` and the two lists.
