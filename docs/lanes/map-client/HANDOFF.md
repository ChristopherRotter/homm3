# Map client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E24** (`docs/epics/E24-map-client.md`; log `E24-log.md`, design `E24-design.md`): **M1** to
  **M7** closed and archived (`E24-archive.md`; M6 the hero's screens on 2026-12-28, M7 the town screen on 2026-12-23: `E24-log-m6.md`,
  `-m7.md`, `E24-design-m6.md`, `-m7.md`; their rest: the last task); M5's rules bind what follows: **the engine and
  the server the only authority**, **the shell on top**, **no freeze for loading content** (the
  epic's decisions). The crates `clients/crates/h3-map-view` (pure) and `h3-map-client` (its
  adapters, play and the `h3-map-view` binary); 56 situations and every sequence and scripted game
  as recorded (a viewer change runs `h3map.py drawn` first: the runbook, "Which captures a change
  needs"; the scripted ones need `h3` and `h3-server` in the root's `target/debug`). **Hand
  tests** (the user, 2026-12-05): kept to a minimum; a reported issue reproduced and its fix
  verified here before another kit. **M8** (live play against the server; the epic's M8 section,
  design `E24-design-m8.md`, log `E24-log-m8.md`): **all its tasks built**
  (T1 to T8; design-m8 §8.2 to §8.50; the runners `clients/map/games/*.online*.sh`): two players set a
  game up from the main menu over a local `h3-server` and play it to its end. **Protocol v172**, game
  state hash v51, the whole journal's format 3. **The hand test** of the kit `m8a` played to its end by the user
  (2026-12-22, the log), its findings fixed (design-m8 §8.52 to §8.55), and **T10** built, the known differences made
  the original's (§8.55 to §8.60); the second look's points (§8.62, §8.63), **T11** (§8.64) and his answers of 2026-12-28 and -29 built
  (§8.62, §8.64, §8.68).
  **Next:** the third look (kit 6 from 7b8aa0c38 in his `clients\out\win` since 2026-12-29 00:42: without an ally's meeting and §8.68, which it does not show), the kit `m8-net`,
  M8's archive.
  `SRV-STUB-10` lifted by the last task's L5; `[limits] host_map_file_bytes` 1 MiB since T2c3b. The pictures' and
  texts' conversion copies: `BACKLOG.md`'s refactoring target (T3b's `shared/`).
- **Sub-lane** (the user, 2026-12-28; `docs/08-work-process.md`, "Sub-lanes"): **`map-client-sub1`** goes on after M6 with
  **"The last task"** (the epic: what is open of E24 and no milestone holds, L1 to L12), a new session's, beside this lane's M8
  (`sub1/HANDOFF.md`, `QUEUE.md`; branches `map-client/e24-last-…`). M7's ended. E24 closes after both. Ids by range: this lane
  MCL-Q94 to Q199, then Q400 to Q499, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to Q299, then Q500 to Q599,
  MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; M7's are retired. This queue's inbox stays the one inbox: what
  belongs to the last task is the sub-lane's to take. Quirks: `docs/rules/quirks-map-client.md`.
- **E34's batch MC** (HotA) is released for after C1 and A1.2, best after E24 (the inbox).
- **Open questions:** MCL-Q29, Q31 to Q35, Q59, Q64, Q68 to Q74, Q76, Q77, Q79, Q80, Q86, Q109; **M8's**, each in
  the review list: Q122 to Q125, Q127 (T7c), Q130 (T7d), Q174 (T8), Q187, Q191. **43 answered 2026-12-22** (20:46; with M7's
  Q302, Q310): 29 to build (M8's T10 and M7's T9, done; the epic's "The last task"), 14 stay ours.
  **Stubs** (`docs/stubs.toml`), M8's: `MCL-STUB-36` (the chat's cheat codes, line check and wrapped lines' count), `-40` (a
  hot seat's hidden question in no record), `-50` (Random Map in a network game), `-54` (the transfer's shares), `-83` (the sound's),
  `-86`, `-88`, `-89`, `-93` (T10's rest, the queue), `-97` (the network load's); every other is the last task's. Free ids: **MCL-Q400**,
  **MCL-STUB-84**.
- **Open pull requests** (2026-12-30): `map-client/e24-m8-look3` (the third look's points, §8.69 and §8.70; protocol v172, `cross-lane`; the fourth look, kit 7,
  passed without an issue) and `shared/e24-m8-look3-security`. In work: `map-client/e24-m8-close` (M8's last small answers and its closure). The review branches
  `map-client/e24-m3-t7-review`, `-m4-t6-review`, `-m5-t8-review`, `-m6-t9-review` (M6's kits too), `-m7-t8-review`, `-m8-t9-review` and the scratch branches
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

- **2026-12-29, two answers more** (a lead, two builders): an ally's meeting opens after the walks missed, as an attack (§8.64); no step is ever
  left out, and a battle's, a level-up's and a meeting's clock wait up to 15 s for their player's screen (`ScreenBegun`, §8.68).
- **2026-12-28, E24 M7's two review fixes joined** (one worker; `map-client/e24-m7-choices`, ready for its pull
  request): no choice of a player's is made for him any more, a run-out's rest and a hidden battle's question included,
  and the last computer's crest under a turn's first boxes; the town's play games say how far they came. The log's "M7's
  join"; what is left of it: the epic's "The last task" (L6, L11).
- **2026-12-28, M8's answers** (a lead, two builders): #1830's red CI was a gap of `h3-map`'s play property (a bonus visit after a
  battle decided in the same command); then MCL-Q189 (a) (a step not paid takes the points left, `cross-lane` adventure) and
  MCL-Q193 (attacked while waiting: the walks missed so far before the battle), the log's two entries.
