# Map client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E24** (`docs/epics/E24-map-client.md`; log `E24-log.md`, design `E24-design.md`): **M1** to
  **M7** closed and archived (`E24-archive.md`; M6 the hero's screens and M7 the town screen on 2026-12-23: `E24-log-m6.md`,
  `-m7.md`, `E24-design-m6.md`, `-m7.md`; M7's rest: the queue); M5's rules bind what follows: **the engine and
  the server the only authority**, **the shell on top**, **no freeze for loading content** (the
  epic's decisions). The crates `clients/crates/h3-map-view` (pure) and `h3-map-client` (its
  adapters, play and the `h3-map-view` binary); 56 situations and every sequence and scripted game
  as recorded (a viewer change runs `h3map.py drawn` first: the runbook, "Which captures a change
  needs"; the scripted ones need `h3` and `h3-server` in the root's `target/debug`). **Hand
  tests** (the user, 2026-12-05): kept to a minimum; a reported issue reproduced and its fix
  verified here before another kit. **M8** (live play against the server; the epic's M8 section,
  design `E24-design-m8.md`, log `E24-log-m8.md`): **all its tasks built**
  (T1 to T8; design-m8 §8.2 to §8.50; the runners `clients/map/games/*.online*.sh`): two players set a
  game up from the main menu over a local `h3-server` and play it to its end. **Protocol v167**, game
  state hash v51, the whole journal's format 3. **The hand test** of the kit `m8a` played to its end by the user
  (2026-12-22, the log), its findings fixed (design-m8 §8.52 to §8.55), and **T10** built, the known differences made
  the original's (§8.55 to §8.60). **Next:** the user's second look at the kit, his answers (below), the kit `m8-net`,
  then M8's archive.
  `SRV-STUB-10` deferred by the user until a view needs it; `[limits] host_map_file_bytes` 1 MiB since T2c3b. The pictures' and
  texts' conversion copies: `BACKLOG.md`'s refactoring target (T3b's `shared/`).
- **After M8's rest** (T11, the look of the hand test, `m8-net`): the epic closes with **"The last task"** (the epic, the
  queue). By the user's rule it is the first finisher's, M7's sub-lane `map-client-sub2`; both sub-lanes have ended, so a
  new session takes it on a sub-lane of that name, beside this lane. Ids: this lane's MCL-Q94 to Q199, MCL-STUB-27 to -99,
  MCL-QUIRK-1 to -99, and since M6's end what it left free: MCL-Q266 to Q269, Q292 to Q299, MCL-STUB-155 to -199,
  MCL-QUIRK-101 to -199; M7's are retired. Quirks: `docs/rules/quirks-map-client.md`.
- **Open questions:** MCL-Q29, Q31 to Q35, Q59, Q64, Q68 to Q74, Q76, Q77, Q79, Q80, Q86, Q109; **M8's**, each in
  the review list: Q122 to Q125, Q127 (T7c), Q130 (T7d), Q174 (T8), Q180, Q187, Q191, Q196. **43 answered 2026-12-22** (20:46; with M7's
  Q302, Q310): 29 to build (M8's T10 and M7's T9, done; the epic's "The last task"), 14 stay ours.
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4` (a record's days left), `-5`, `-7`, `-8`, `-11` to
  `-16`, `-20` to `-26`, `-36` (the chat's cheat codes, line check and wrapped lines' count), `-40` (a
  hot seat's hidden question in no record), `-50`
  (Random Map in a network game), `-54` (the transfer's shares), `-55` (a monster's own tile, the
  inbox), `-70`, `-71` (objects added in play), `-82`, `-83` (the sound's), `-85`, `-86`, `-90`, `-93`, `-96` (T10's rest, the queue), `-212`, `-216`,
  `-219`, `-220` (M7's rest, the queue); M6's nine (`-7`, `-102`, `-103`, `-108`, `-121`, `-125`, `-146`, `-152`, `-154`: the
  last task). Free ids: **MCL-Q179, Q181, Q189, Q193, Q198, Q199**, **MCL-STUB-84, -88, -89, -97**, then M6's.
- **Open pull requests** (2026-12-23): `map-client/e24-m6-start-question` (`cross-lane` client), then `shared/e24-m6-close`
  and `map-client/e24-m6-close` (M6 closes with the last of them); M8's own branches (`…-m8-look2…`): their session's. The review
  branches `map-client/e24-m3-t7-review`, `-m4-t6-review`, `-m5-t8-review`, `-m6-t9-review` (M6's kits too; `-m6-t8-review` is in it), `-m7-t8-review`, `-m8-t9-review` and the scratch branches
  `map-client/fm1-cov-tmp`, `-scratch-win-net` are not for merging; merged branches are the user's to delete.
- **Ownership** (`lanes.toml`): this lane's crates in the client workspace (`clients/crates/h3-map…`: `h3-map-view`, `h3-map-client`), its data folder `clients/map/`, `docs/epics/E24*` and this folder; branches `map-client/<task>`; ids `MCL-Q<n>`, `MCL-QUIRK-<n>` (asset fixes), `MCL-STUB-<n>`; ADR drafts in `adr-drafts/`. **Common** with the client lane: the foundation (`h3-assets`, `h3-render`, `h3-sdl`, `h3-ui`, the workspace's `Cargo.toml`, `deny.toml`, `.gitignore`, `README.md`, `scripts/`, the string catalogue `clients/text/`, kept common by the user at T0) and the capture harness `clients/capture/` (the adventure lane changes it too): an additive change freely, a change in behaviour noted in the client lane's inbox. The rest of `clients/` is the client lane's (`h3-view` included).
- **The writer:** this lane adds what its situations need to `h3_map::writer` (the adventure lane's) in additive `cross-lane` pull requests, noted in that lane's inbox (`docs/formats/h3m.md`). It refuses an owner that is no player: a situation gives each owning colour a hero.
- **From E17** (`clients/README.md`; ADR-0020, ADR-0024): the decoders, the compositor, the SDL 3 adapter, the string catalogue, the gate, the harness (the original under Wine, `h3mem.py`, `h3map.py`: the runbook `clients/capture/README.md`).
- **The engine side:** `h3_map::parse` gives the raw map with every picture (`h3_map_view::art` reads it); the import keeps none; a view's objects come in tile order without an index (found in the file by type and anchor, `h3_map_view::engine`); `h3-server record` writes a whole game's record per player (protocol v76, record format 5); every shipped map imports (E09).
- **Checkpoints** per milestone (the autonomy contract below): fresh reviewers (one per area), the user's review list, a hand test on the user's machine where the window changed (`clients/out/win/`: a `.cmd` with the checks on screen, a notes file).

## Autonomy contract (agreed by the user, 2026-10-12, for the client lane; this lane's since the split, 2026-10-23)

- **Agent decides, marked provisional:** the inner structure of the client crates, names, test layout, CLI flags, caching, debug output; asset fixes whose source is a code reading or a reference frame (each an entry with its id). Mark it `provisional` (code comment or epic log).
- **Queue for the milestone review:** choices with a lasting cost that stay inside the lane: a light dependency (`png`, an MP3 decoder), the asset tables' and layouts' formats, what the original shows where neither a recording nor its code can tell (a **known** difference never: it is built, or a stub, or an open question; `docs/08-work-process.md`, "Faithful to the original"). List them in the epic's review list and go on.
- **Ask as an open question** (the user, 2026-10-22): every oddity of the original a reading or a recording finds becomes an `MCL-Q<n>` in the same task (copy, fix with the original's for the comparisons only, or an option; a recommendation); build it as the original's meanwhile.
- **Stop the line:** a change to an engine crate or another lane's paths (CLT-Q1 was one; a change to the client lane's paths, `h3-view` included), shared paths (CI, `lanes.toml`: a `shared/` PR), heavy dependencies (the window/audio library, a GPU stack, a UI framework, a video codec), licence questions (reading MMArchive's, homm3-unpacker's or DDrawCompat's code included), committing anything taken from the original beyond identifiers and numbers (ADR-0009), anything that would write into the installation. Write the question (`MCL-Q<n>`), stop that task and take the next independent one.

## Standing traps

Moved to `TRAPS.md`: the gate's and `h3map.py`'s staged files, a template's class in memory, `STALE` situations, one game at a time; the client lane's traps apply to the foundation and the harness (`docs/lanes/client/TRAPS.md`).

## Asset notes

The user's dictation (2026-10-12): `docs/lanes/client/ASSET-NOTES.md`; this lane's research items: `ASSET-NOTES.md` here.

## Recent sessions

- **2026-12-23, E24 M6 closed** (one worker): the kit `m6b` passed; the start's combination asked in the game (the user's
  decision there, design-m6 §6.70); M6 and its review list archived, the sub-lane's folder gone (its queue's archive at the
  end of `QUEUE-ARCHIVE.md`). **Worth keeping:** before a milestone closes, read the inbox once for facts told after the
  window was built: the specialists' Upgrade had been told there and stood on no list. The log's "M6's closure".
- **2026-12-23, E24 M7 closed** (docs only, one worker, after the user's five answers on the same branch): the kit
  `m7d` passed; M7 and its review list archived, the sub-lane's folder gone (its queue's archive at the end of
  `QUEUE-ARCHIVE.md`). The log's "M7's closure".
- **2026-12-22 evening, the hand test's findings and T10's start** (a lead, three fixers, then T10's builders, by
  the user's instruction in parallel): #1788, #1790, #1795, #1800, then T10 by six builders in four hours of the night. **Worth keeping:** a
  fault only real Windows shows can be proved on GitHub's `windows-2025` runner by a scratch workflow; a hand-test
  sheet's steps must not depend on where the user happens to leave a hero; read his log files before the notes.
