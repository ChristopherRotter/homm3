# Worker "kit": the last hand-test kit of E24 M7, `m7c`

Read COMMON.md for the machine and wrappers. Checkout for you: `/home/claude/wt-r6`: detach it at
`origin/map-client/e24-m7-t6e` (the integrator's branch, whose gates run in `/home/claude/wt-gate`;
never touch that one). The user's PC is offline: the kit is built and packed here.

The user tests on Windows by hand, in the earlier kits' way: `/mnt/user-data/uploads/homm3/clients/out/win/`
has `m7b.cmd`, `m7b-notes.txt` (his notes filled in: parts 1, 6, 8 run; 2 had no command; 3 to 5
and 7 not run) and `m7b.txt`; `m7b/maps/` its maps. sub2/HANDOFF.md and the project's rule: hand
tests kept to a minimum. The kit's build: the note "Kits" (cargo build --release --target
x86_64-pc-windows-gnu -p h3-map-client --bin h3-map-view -p h3-client --bin h3-client, about 14
minutes; mingw-w64 from apt after switching ubuntu.sources to https with Acquire::https::Proxy =
$HTTPS_PROXY; `x86_64-w64-mingw32-strip`); the kit's folder `m7c/` holds
`clients/{assets,map,layouts,text,scenarios,situations,bin}`, `packs/` and `maps/`, beside it
`m7c.cmd` and `m7c-notes.txt`. How `m7b` was made: the log's "M7 T8b"/"M7 T8c", `clients/README.md`,
grep "kit" in the lane's docs.

1. Now, with little CPU: the toolchain; the parts and their maps (from situations, by the release
   `h3-map-view situation`: use `/home/claude/wt-gate/clients/target/release/h3-map-view` if it is
   newer than the merge, else build later); `m7c.cmd` (every part has a command; what `m7b` part 2
   lacked) and `m7c-notes.txt`. Parts, short, each a few minutes with what to do and what should
   happen, a line for "ok / not ok, what":
   1. the market in a Dungeon or Tower (trade, the Artifact Merchants bought from and sold to), and a
      Stronghold's Freelancer's Guild;
   2. the Castle Gate (the list, a jump, the hero on the map at the other town);
   3. Shipyard, University (with the garrison hero's portrait selected: that hero learns), Tavern
      with the Thieves' Guild;
   4. `m7b`'s part 2 (a build's visit) and 5. its part 7 (the first day's boxes, with a day-1 event's
      creatures if a map has one), never run by hand;
   6. the hall's resource bar's boxes, an Upgrade on the bars;
   Say at the top which of these no earlier kit tested, and that parts 3 to 5 of `m7b` need no
   second run. Plain words, English, for the player's eyes: no task ids beyond the title.
2. When `/home/claude/done/gates` exists (the runner makes it): `git fetch`, detach at the branch's
   head again, the Windows build with `bld`, strip, pack `m7c.zip` (the exe names and layout as
   m7b's), check: the zip opens, every path of `m7c.cmd` exists in it, the maps load headless in
   the Linux release build (`h3-map-view play <map> --headless` or as m7b's check was), nothing of
   the original's files in it (ADR-0009: no LOD, SND, VID, DEF, PCX, MP3; `find` and say so).
   Put `m7c.zip`, `m7c.cmd`, `m7c-notes.txt` into `/mnt/user-data/outputs/`.
Wait for that file with long waits only after part 1 is done; if it is not there after 30 minutes,
report part 1 as done and stop: the runner resumes you. Commit nothing; notes in
`/home/claude/briefs/kit-notes.md`. Report under 25 lines.
