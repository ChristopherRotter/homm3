# Map client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E24** (`docs/epics/E24-map-client.md`; log `E24-log.md`, design `E24-design.md`): **M1** to
  **M5** closed and archived (`E24-archive.md`); M5's rules bind what follows: **the engine and
  the server the only authority**, **the shell on top**, **no freeze for loading content** (the
  epic's decisions). The crates `clients/crates/h3-map-view` (pure) and `h3-map-client` (its
  adapters, play and the `h3-map-view` binary); 56 situations and every sequence and scripted game
  as recorded (a viewer change runs `h3map.py drawn` first: the runbook, "Which captures a change
  needs"; the scripted ones need `h3` and `h3-server` in the root's `target/debug`). **Hand
  tests** (the user, 2026-12-05): kept to a minimum; a reported issue reproduced and its fix
  verified here before another kit. **M8** (live play against the server; the epic's M8 section,
  design `E24-design-m8.md`, log `E24-log-m8.md`): **T1** to **T4 done** (design-m8 §8.2 to
  §8.18: the seam, the host's map and its pictures, the wire's gaps up to protocol v132, a
  headless client of a whole game with its re-join and record). **T5** (the window's live play)
  cut in three by the user (2026-12-09; the queue; **the queries asynchronous**): **T5a**, **T5b1**, the user's addition **T5b3**, **T5b2b** and **T5b2a done**
  (design-m8 §8.19 to §8.23; the queue's entries); T5b2c cut in four by the user (2026-12-10;
  MCL-Q101 (b), Q102 (a)): **T5b2c1 done** (the map's own input on another's turn in a server's
  view, `Hosted::others`; design-m8 §8.24), **T5b2c2 done** (the screens' own gates and the
  network's hold while a dialog runs read, docs; design-m8 §8.25; MCL-Q103 (a), Q104 (b) answered), T5b2c3 cut in three by
  the user (2026-12-10): **T5b2c3a done** (the hero screen on another's turn, its changes
  disabled; design-m8 §8.26), **T5b2c3b done** (the town screen likewise, a hire read-only from
  the view; design-m8 §8.27; MCL-Q105), **T5b2c3c done** (a kept message closes the screens and
  the map's boxes with their cancel, MCL-Q104 (b); design-m8 §8.28): **T5b2c3 done**; **next
  T5b2c4** (the chat over the server, `cross-lane`), then T5c (the server's clock, a re-join, the
  runner).
  Battles over the wire and Auto Combat (MCL-Q98) are T6's (`MCL-STUB-31`, `-33`). `SRV-STUB-10` deferred by the
  user until a view needs it; `[limits] host_map_file_bytes` 1 MiB since T2c3b. The pictures' and
  texts' conversion copies: `BACKLOG.md`'s refactoring target (T3b's `shared/`).
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q63, Q64, Q67 to Q74, Q76 to Q83,
  Q85 to Q88, Q92, Q93, Q95, Q96, Q100, Q105 (none blocks); MCL-Q87 and Q88 asked of the engine lanes.
  Answered lately: Q103 (a) and Q104 (b) (T5b2c3), Q101 (b) (built by T5b2c1), Q102 (a) (T5b2c4), Q98 (T3's cut: the server plays
  Auto Combat one action at a time; T6).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`, `-31` (Auto Combat over the wire only since T4b), `-32` (a re-join inside a battle, T8),
  `-33` (the window's battles over the wire, T6).
  Next ids **MCL-Q106**, **MCL-STUB-36**.
- **Open pull requests** (2026-12-11): T5b2c3c's (`map-client/e24-m8-t5b2c3c`, the map client
  only): watch it until it merges. (T5b2c3b's #1638 merged.)
  The review branches `map-client/e24-m3-t7-review`, `-m4-t6-review`, `-m5-t8-review` are not for
  merging. Merged branches are the user's to delete (the proxy refuses it).
- **Ownership** (`lanes.toml`): this lane's crates in the client workspace (`clients/crates/h3-map…`: `h3-map-view`, `h3-map-client`), its data folder `clients/map/`, `docs/epics/E24*` and this folder; branches `map-client/<task>`; ids `MCL-Q<n>`, `MCL-QUIRK-<n>` (asset fixes), `MCL-STUB-<n>`; ADR drafts in `adr-drafts/`. **Common** with the client lane: the foundation (`h3-assets`, `h3-render`, `h3-sdl`, `h3-ui`, the workspace's `Cargo.toml`, `deny.toml`, `.gitignore`, `README.md`, `scripts/`, the string catalogue `clients/text/`, kept common by the user at T0) and the capture harness `clients/capture/` (the adventure lane changes it too): an additive change freely, a change in behaviour noted in the client lane's inbox. The rest of `clients/` is the client lane's (`h3-view` included).
- **The writer:** this lane adds what its situations need to `h3_map::writer` (the adventure lane's) in additive `cross-lane` pull requests, noted in that lane's inbox (`docs/formats/h3m.md`). It refuses an owner that is no player: a situation gives each owning colour a hero.
- **From E17** (`clients/README.md`; ADR-0020, ADR-0024): the decoders, the compositor, the SDL 3 adapter, the string catalogue, the gate, the harness (the original under Wine, `h3mem.py`, `h3map.py`: the runbook `clients/capture/README.md`).
- **The engine side:** `h3_map::parse` gives the raw map with every picture (`h3_map_view::art` reads it); the import keeps none; a view's objects come in tile order without an index (found in the file by type and anchor, `h3_map_view::engine`); `h3-server record` writes a whole game's record per player (protocol v76, record format 5); every shipped map imports (E09).
- **Checkpoints** per milestone (the autonomy contract below): fresh reviewers (one per area), the user's review list, a hand test on the user's machine where the window changed (`clients/out/win/`: a `.cmd` with the checks on screen, a notes file).

## Autonomy contract (agreed by the user, 2026-10-12, for the client lane; this lane's since the split, 2026-10-23)

- **Agent decides, marked provisional:** the inner structure of the client crates, names, test layout, CLI flags, caching, debug output; asset fixes whose source is a code reading or a reference frame (each an entry with its id). Mark it `provisional` (code comment or epic log).
- **Queue for the milestone review:** choices with a lasting cost that stay inside the lane: a light dependency (`png`, an MP3 decoder), the asset tables' and layouts' formats, a visual deviation from the original without a reference. List them in the epic's review list and go on.
- **Ask as an open question** (the user, 2026-10-22): every oddity of the original a reading or a recording finds becomes an `MCL-Q<n>` in the same task (copy, fix with the original's for the comparisons only, or an option; a recommendation); build it as the original's meanwhile.
- **Stop the line:** a change to an engine crate or another lane's paths (CLT-Q1 was one; a change to the client lane's paths, `h3-view` included), shared paths (CI, `lanes.toml`: a `shared/` PR), heavy dependencies (the window/audio library, a GPU stack, a UI framework, a video codec), licence questions (reading MMArchive's, homm3-unpacker's or DDrawCompat's code included), committing anything taken from the original beyond identifiers and numbers (ADR-0009), anything that would write into the installation. Write the question (`MCL-Q<n>`), stop that task and take the next independent one.

## Standing traps

Moved to `TRAPS.md`: the gate's and `h3map.py`'s staged files, a template's class in memory, `STALE` situations, one game at a time; the client lane's traps apply to the foundation and the harness (`docs/lanes/client/TRAPS.md`).

## Asset notes

The user's dictation (2026-10-12): `docs/lanes/client/ASSET-NOTES.md`; this lane's research items: `ASSET-NOTES.md` here.

## Recent sessions

- **2026-12-11, E24 M8 T5b2c3c** (kept whole by the user; the original data staged before the PC
  left; the VM restarted in the setup's baseline). On another's turn the hero screen, the town
  screen, the host's dialogs and the map's notice boxes read the session on and close with their
  cancel at a kept message (`KeptMessage`: the viewer's turn, a battle of its own, the game's
  end, the player in turn handed over); run by hand with two windows. Next T5b2c4.

- **2026-12-11, E24 M8 T5b2c3b** (kept whole by the user; the original data staged before the PC
  left). The town screen asked on another's turn by the selected town's tile and its slot
  (`TownAsked::waiting`), no `Open`; `Screen::wait` gates the garrison's moves, Space, the
  Marketplace, Build, the book's offer, Buy and the Transformer; the creature dialog's Dismiss
  off; a hire read-only from the view (`played::hire`). MCL-Q105 (the hall's marks). Next T5b2c3c.

- **2026-12-10, E24 M8 T5b2c3a** (T5b2c3 cut in three by the user, a taken; the same sandbox as
  T5b2c2's, its data staged). The hero screen asked on another's turn by the selected hero's tile
  and its slot (`HeroAsked::waiting`), its army, Split, Dismiss, formation, Tactics and arrows off,
  no pick-up, a combination's right press its description (MCL-Q103 (a)); its close passes no
  `after` (a trap). Next T5b2c3b.
