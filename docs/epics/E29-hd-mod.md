# E29 — The HD mod's content: layouts, interface extras and fix toggles

Status: **M1 closed** (2026-12-29, with the user, CLT-Q200): plain HD surveyed and running in the capture
harness; **M2 in progress: T2 done** (2026-12-29); T1 starts once E24's last task is merged (decisions 10, 12); M3, M4 sketched.
Refined 2026-11-30 (M0).
Lanes: **client** and **map-client**, split by screen (decision 6); the epic file is the client
lane's. Follows E17, E24 and E27 (the compositor, the layouts as data, the capture harness under
Wine). The modern graphics options of the old sketch moved to E32 (decision 4).

## Goal

What the HoMM3 HD mod (baratorch's, version 5.8.0 at the refinement) adds to the plain game,
recreated truthfully: its resolutions and layouts, its interface extras and its toggles for the
original's bugs that the engine does not offer yet. Plain HD is the reference, checked to the
pixel under Wine as the original is at 800 × 600; the original's look at 800 × 600 stays the
default.

## Decisions

The user, 2026-11-30 (M0):

1. **The scope is HD's content but two families.** Layouts, the client's interface extras and the
   bug-fix toggles the engine does not offer yet are E29's. HD's **simultaneous turns** and its
   **tournament features** (HD+: the PvP options, the Tournament Rules, the timers, the coin flip,
   the bans) follow in E33; HD's online lobby is not built (the project's own server, E16, E28,
   E21). A comprehensive survey at the start (M1 T1) establishes the differences between plain
   HD and the original, feature by feature.
2. **The reference is plain HD** (`Heroes3.exe` with HD, HD's pack `#com_en`), recorded by the
   capture harness under Wine at chosen resolutions; an HD layout is checked to the pixel as the
   original's screens are. HD under HotA (`h3hota HD.exe`) is not a reference: `HotA.dll` draws
   part of what it shows.
3. **HD's own art is read from an HD installation when one is configured**, at run time like the
   original's archives, never committed (ADR-0009); without one, the client builds what HD's art
   would show from the original's pieces (the wider frames) or draws its own (the new buttons).
   The client works without HD installed.
4. **The modern graphics options split off** into E32 (a sketch): a modern shadow, maybe a
   24-bit frame, the ADR-0020 amendment with the first option (`lanes/client/NOTES.md`,
   "Options and layouts"). They are not HD content.
5. **HD is read as the base game is** (`docs/exe/README.md`): its DLLs may be read where
   observation leaves a question, under the same rules (addresses, our names, layouts and findings
   in our own words are committed; never HD's binaries, a listing or decompiled code). Its ini
   files, strings and art are data read from the installation, never committed.
6. **The lanes split by screen** if the survey finds roughly equal shares: the battle screen and
   the shell's screens to the client lane, the adventure screen and the screens play opens from it
   (hero, town, kingdom, exchange, the dialogs over the map) to the map-client lane. If one side
   holds most of the work, that lane takes the epic whole once its other work runs out. Either
   way **the base game is finished first**: E29 starts after E27 (client) and E24 (map-client).
   M1 T1's count settles it, at M1's checkpoint with the user.
7. **HD's features that work only under HotA are E29's too** (the health bars in battle, the
   adventure map's grid, the town's info delay, skipping the Scholar's messages), as options of
   the SoD game, **unless one depends on HotA's content**; those go to E34 (HotA's content, a
   sketch).

The user, 2026-12-29 (M1 T3, CLT-Q200), on the survey:

8. **The reference is HD with HD+ off**, as the user plays it: HD's layouts and extras without HD+'s gameplay
   fixes, the PvP options, "More Options" and the chat's button. A capture turns HD+ on only for a feature that
   exists only with it (the replayed quick combat). What HD+ shows for simultaneous turns, the timers and the
   tournament is E33's to record and compare, HD+ on (its lane told). Not chosen: HD+ on, HD's default.
   *Decision 2's executable corrected by the survey:* HD on the Complete runs its own copy of SoD 3.2.
9. **The lanes split by screen** (decision 6): the client lane builds the foundation first (the size, the origins, the
   frame, the darkened map), then each lane its own screens. The count: 21 entries client, 42 map-client, 8 both. Not
   chosen: one lane takes the epic.
10. **M2 starts after E24's last task**, and does not wait for E32's full-colour frame (E32's M3 said before): moving the
    screens does not depend on the pixel's format. Not chosen: after both; now, beside E24.
11. **Four rules of HD's become options of a game** (M4), off by default: the quick combat replayed by hand (HR-13), a hero
    invited in the Tavern (HR-15), the Castle Gate to allied Infernos (HR-16), random map templates of one's own with the
    roads' kinds chosen (HR-17). The other 14 of the survey's §4 are in the engine already or go to their lanes as notes.

12. **T2 before E24's last task is merged** (the user, 2026-12-29, CLT-Q201), since it is the harness alone; T1 waits as decision 10 says.
    Not chosen: T1 at once, on E24's branch or on `master` (55 files changed alike).

## M1 — The survey and the reference (closed 2026-12-29)

`docs/rules/surveys/E29-hd.md` (80 features HD-1 to HD-80, the layouts' formulas, the rules HR-1 to HR-18, the count),
`E29-hd-places.tsv` (every function HD changes); plain HD in the harness, group `hd`, 23 shots recorded twice (three of them the
same stuck screen, found and replaced by M2 T2; `clients/capture/README.md`, "HD"). The scope and the refinement's facts: `E29-archive.md`; the record: `E29-log.md`.

## M2 — The layouts (refined 2026-12-29)

Scope: HD-1 to HD-13 and HD-81. The client at any size from 800 × 600 to 4000 × 4000, each screen where HD puts it; 800 × 600 stays
the default and **bit-identical** (every kept digest of `drawn` the same after each task). None of HD's extras yet: a button,
list or panel row that only an extra fills (HD-14's buttons, the queue) stays empty or away: the recordings have HD's extras off where
HD has a switch, the others masked. A
layout option is the client's own setting, never a game's. *Sounds:* none new; a screen moved keeps its presses.

- **T1 — The size a value** (client; foundation). The frame's width and height a value from the settings (`[screen]`, a
  `--size` flag) through `h3-sdl`, `h3-view`'s and `h3-map-view`'s compositors and the two windows (800 and 600 stand in
  about 25 files of `clients/crates`); an origin per screen in the layout format; mouse and dialogs by the origin; fades and
  dissolves over the whole screen (HD-12). *Acceptance:* `drawn` unchanged at 800 × 600; at 1024 × 768 every screen at the
  survey's place on black. *Depends on:* E24's last task merged.
- **T2 — Ours beside HD's** (client; harness): **done 2026-12-29** (`E29-log.md`). The group `hd` at 800 × 600, 1024 × 768, 1180 × 664 and
  1920 × 1080 on a map without draws, HD's extras off or masked; `drawn` compares ours at 800 × 600 today. What HD draws otherwise at any
  size: the survey's §3.1. *Left to T1:* `drawn` gives the viewer a recipe's `size` (`drawn_command` leaves the others out until then).
- **T3 — The full-screen class** (client): HD-2, the frame and the leather behind the menus, the scenario screen, campaign,
  loading, scores, credits, clips; the windows' frame line and shadow (HD-7's look, a piece both lanes use) and the darkened map
  behind a screen (HD-8, HD-10's look). *Mind:* the scenario screen has a place of its own, at 800 × 600 too (survey §3): there ours stays
  the original's. *Depends on:* T1, T2.
- **T4 — The battle** (client): HD-10, HD-11: the window at its place, from 664 lines the original's row of buttons and the log with the
  hint line under it (800 × 622); no fade at its opening on a larger screen (400 ms, survey §3). The two-row panel comes with
  the queue alone (HD-45: M3), so it is M3's. *Depends on:* T3.
- **T5 — The adventure screen** (map-client): HD-3 to HD-6, HD-13: the grown view and frame, the resource bar, from 664 lines
  the long lists and the two-column buttons, the view of the world, the puzzle's window and view, the minimap's box. *Depends on:* T3.
- **T6 — The windows over the map** (map-client): HD-7 to HD-9: town, hero, exchange (its small form; the large one is
  HD-31, M3), kingdom, Thieves' Guild, dialogs; on a larger screen their resource bar above the hint line, no date (HD-81).
  *Depends on:* T3; beside T4 and T5.
- **T7 — HD's art when it is there** (client): the HD installation's folder in the settings, its `.bmp` pictures read, never
  written; without it the pieces cut from the original's (decision 3). *Depends on:* T3 to T6.
- **T8 — The closure:** a fresh reviewer agent, a hand-test kit at the user's 1180 × 664, the checkpoint, M3 refined.

Exit: every screen of HD-1 to HD-13 at three sizes against HD's recordings, exact but for the extras' masks; 800 × 600
unchanged.

## M3 and M4 — Sketched

- **M3 — The interface extras** (survey §2.2 to §2.6, class X: 56 entries), each an option of the client, off reproducing the
  original; by lane and screen: the battle (HD-45 to HD-54, HD-77; the two-row panel with the queue), the shell and files (HD-55 to HD-64, HD-84), the adventure screen (HD-14 to
  HD-25, HD-78 to HD-80), army and artifacts (HD-26 to HD-31, HD-44), town and dialogs (HD-32 to HD-42), the corrected assets
  (HD-43, HD-65, HD-66, HD-82). The place in the options for `wait_for_sounds` (HD-70).
- **M4 — The rules as options** (decision 11), built by the engine's lanes from their inboxes (adventure HR-13, town HR-15 and
  HR-16, rmg HR-17), then offered by the client: a game's setup, the Tavern's button, the templates and
  roads of the random map's setup (HD-57, whose screen is M3's).

## Later (other epics)

- E32: the modern graphics options (decision 4).
- E33: HD's simultaneous turns, its timers and its tournament features (decision 1), surveyed by itself
  (`docs/rules/surveys/E33-hd-multiplayer.md`), recorded with HD+ on (decision 8).
- E34: HotA's content, with HD's features that depend on it (decision 7).
