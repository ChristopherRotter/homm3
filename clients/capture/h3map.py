#!/usr/bin/env python3
"""The adventure map's stills (E24 M1 T3b2, *provisional*; clients/capture/README.md, "The map's
stills"): a situation (clients/map/situations/) shown in the original and drawn by the viewer,
compared pixel for pixel outside the masks of what the viewer does not draw yet.

  h3map.py still <situation.toml> [--out <dir>] [--keep]
      builds the situation's map (`h3-map-view situation`), or takes the shipped map it names
      whole (`map`, from the installation copy's Maps: E24 M1 T4b), loads it in the original as a
      single scenario (the scenario list's first human player, Red on the built maps), walks the
      heroes the situation walks (by play, E24 M1 T5a), writes that player's explored tiles as
      the situation gives them (every tile but its `hidden` rectangles; with `explored = "start"`
      none, E24 M1 T5b2), centres the view by the minimap so that its top-left is the
      situation's `view`, shows the path of the hero the situation gives one (T5b2), writes the
      heroes' and boats' facings and the boarded boats' flag colours it gives, parks the mouse,
      freezes the clock, steps it to the next moment both
      the palette tick and the view's redraw come (so the screen shows the palettes memory
      holds) and dumps the screen (`still.xwd`);
      reads the palette cycles' step k from the cycling DEFs' palettes in memory and writes it
      with the view, the objects' frame step the screen shows, the viewing player, every
      object's anchor and phase and its template in memory (what a random object became), the
      heroes and boats the view draws, the owners, the viewer's explored tiles and the path's
      arrows (`live.toml`); draws ours (`h3-map-view render --bugs original --live live.toml`,
      `ours.png`) and prints the pixels that differ outside the masks (`diff.png`: differing
      pixels red, masked ones blue); exit 1 if any differ. <dir> defaults to
      clients/out/map/<situation>.
  h3map.py set [--only <id>] [--out <dir>]
      every situation of clients/map/situations/set.toml (or one), each count against the one
      recorded; exit 1 if any changed, is new, failed or the viewer refused its live part (each
      said, the others still run). Each capture as recorded or new keeps its live.toml as
      clients/map/situations/kept/<id>.toml (E24 M1 T6a), with the digest of the situation it
      showed (T6b).
  h3map.py drawn [--only <id>] [--out <dir>] [--record]
      without the original: ours drawn with each situation's kept live part, the digest of its
      pixels outside the masks against kept/drawn.txt (`same`, `CHANGED`, `new`; `STALE` when the
      situation changed since its capture: its staging is no longer what was kept, T6b); exit 1
      unless every one is the same; --record writes the digests (E24 M1 T6a; the runbook, "Which
      captures a change needs"). Since E24 M2 T2 the recorded sequences too: each one's frames
      drawn by the viewer from its kept live part (timelines/<id>-live.toml) at the times its
      screen changes (`h3-map-view sequences <id> --frames`, which also checks its timeline), the
      digests against clients/map/timelines/drawn.txt; the walks too since E24 M2 T3b; a
      sequence with a `script` played from its engine record since E24 M4 T4a2 (`scripted`, as
      `frames`). Since E24 M6 T1b1 the creature dialog's recordings too (without --only:
      `creature --drawn`'s, clients/map/creature/drawn.txt), since T1b2 the split dialog's
      (`split --drawn`'s, clients/map/split/drawn.txt), since T1c1 the army dialog's (`army
      --drawn`'s, clients/map/army/drawn.txt), since T2a the recruit dialog's (`recruit
      --drawn`'s, clients/map/recruit/drawn.txt). <dir> defaults to clients/out/map-drawn.
  h3map.py engine [--only <id>] [--out <dir>]
      without the original (E24 M4 T3b1, design §5.10): each situation of set.toml with an
      `engine` entry, its map gzip-compressed, the engine's start of it recorded (the root
      workspace's `target/debug/h3 adventure run` and `h3-server record`; H3_ENGINE names
      another directory of the two) and drawn by the viewer over its kept live part
      (`render --record`): its `--check` against the kept live part and its pixels against ours
      at the kept live part (exact there, `set`), outside the masks; each as `engine` expects
      (`differs`: render's differences, `pixels`: the differing count), else said; exit 1 unless
      every one is. <dir> defaults to clients/out/map-engine.
  h3map.py frames [--only <id>] [--out <dir>] [--reuse] [--sequences <file>] [--no-check]
          [--sparse]
      every sequence of clients/map/sequences.toml (or of <file>: E24 M4 T1b1, the sequences
      recorded before the viewer plays them, with --no-check leaving out the frame check; or
      one; E24 M2 T1a1): its situation staged
      as `still` stages it, its 0 set to the next millisecond (the palette tick's, the redraw's
      and the mouse poll's next times written there), then 1-ms steps to its `ms`, each screen
      whose view changed kept with the state memory holds; its timeline (the changes of the
      view, the objects' steps, the palette steps and where the screen changed) against
      clients/map/timelines/<id>.txt (`ok`, `CHANGED`, `new`), and the viewer's frame at 0
      drawn with the live part read then against the original's; exit 1 unless each is as
      recorded and exact at 0. A run as recorded or new and exact at 0 keeps that live part
      (timelines/<id>-live.toml; since E24 M4 T6 a sequence of sequences.toml only, the others'
      staying under <dir>/<id>/; a sound run's too since E24 M5 T5 part three). Since E24 M2 T1a2 a sequence's options (the
      scroll and hero speeds) are written once it is staged and its inputs (keys pressed and released, the
      pointer moved) given at their milliseconds; the timeline has the cursor too. Since E24 M2
      T2 the frame check: the viewer's frames at the times the original's screen changed
      (`h3-map-view sequences <id> --frames`), each against the original's outside the panels,
      the counts (`frames.txt`) against clients/map/timelines/<id>-frames.txt; a walk's is M2
      T3's. Since E24 M4 T4a2 a sequence with a `script` (the engine's commands of the same game)
      is played by the viewer from its engine record (the root workspace's `target/debug/h3
      adventure run` and `h3-server record`, H3_ENGINE another directory: `sequences <id>
      --record <r.jsonl> --record-map <map.h3m>`), its timeline's differences from the recorded
      one the gaps listed in clients/map/timelines/<id>-gaps.txt. Since E24 M5 T5 a hot seat
      (`hot_seat`, its names; `duration`; `start`, its 0 the game's first cover: the runbook's
      "A hot seat"). --sparse (E24 M5 T5 part four, the clock's long idle sequences) dumps the
      screen only in a millisecond whose state in memory changed, an input's and the one after
      it. --reuse keeps the original's
      run of an earlier `frames` (its screens, its live part) and only compares again. <dir>
      defaults to clients/out/map-frames.
  h3map.py town [--only <id>] [--out <dir>] [--keep]
      the town screen's stills (E24 M7 T1b1; clients/map/town/set.toml; the runbook's "The town
      screen's stills"): each entry's situation (clients/map/town/situations/) staged as `still`
      stages one, the clock frozen, the town clicked open in Red's town list, the clock stepped
      10 ms at a time through the opening's fades to the screen's first frame step at or past
      1 000 ms from the click, the pointer parked over the panel; the screen dumped
      (`town.xwd`) and its live part written (`town.toml`: the town's record, the pieces with
      their counters, the panel's items, the bars, the list); its digest against the one
      recorded (`ok`, `CHANGED`, `new`), the live part kept as clients/map/town/kept/<id>.toml
      when as recorded or new; exit 1 if any changed, is new or failed. Nothing of ours is drawn
      yet (M7 T2). <dir> defaults to clients/out/town.
  h3map.py town-frames [--only <id>] [--out <dir>] [--full]
      the town screen's sequences (E24 M7 T1b2a; clients/map/town/sequences.toml; the runbook's
      "The town screen's sequences"): each staged as a still, then the town clicked open at the
      frozen clock (the sequence's 0) and the clock stepped 1 ms at a time to its `ms`, its
      inputs (the pointer, either button, the screen's keys) given at their milliseconds; the
      timeline (`timeline.txt`, numbers and labels only: the topmost dialog, the cursor, the
      frame steps' times and the pieces' counters, the hovered building, the panel's items and
      the status bar's text, a held box's items, the screen's changed boxes and digests) against
      clients/map/town/timelines/<id>.txt (`ok`, `CHANGED`, `new`), the live part at the
      opening's first frame step kept as timelines/<id>-live.toml when as recorded or new; exit
      1 if any changed, is new or failed. `--full` dumps every millisecond's screen (else every
      one in the opening and later only where the state or an input says it may have changed).
      <dir> defaults to clients/out/town-frames.
  h3map.py hall [--only <id>] [--out <dir>] [--keep]
      the town hall and a building's dialog as stills (E24 M7 T4b1; clients/map/town/hall.toml;
      the runbook's "The hall's stills"): each staged and its town opened as a town still, the
      hall opened by a click on its building at the frozen clock, the hall's `hovers` read (each
      point's status text), then with `slot` that building's dialog opened (a left click; with
      `right` a right press held: the popup) and its `dialog_hovers` read; the pointer at
      `pointer` (else parked off the slots), the screen dumped and its digest against the
      entry's (`ok`, `CHANGED`, `new`), the live part (the hall's and the dialog's items, the
      town's sets and day's mark, the resources, the hovers' texts as labels) kept as
      map/town/kept/hall-<id>.toml when as recorded or new; exit 1 if any changed, is new or
      failed. <dir> defaults to clients/out/hall.
  h3map.py thieves [--only <id>] [--out <dir>] [--keep]
      the Thieves' Guild's window as stills (E24 M7 T6b2; clients/map/town/thieves.toml; the
      runbook's "The Thieves' Guild's stills"): each staged with its seed, the window opened from
      the Den of Thieves (Red's one hero's step onto it, the Den's box closed) or a town's Tavern
      (its tavern dialog's button), the clock frozen; the guild read as it shows, the `hovers`
      read, a `press` (`right` held) and what it opened, the pointer at `pointer` (else the
      park), the screen dumped and its digest against the entry's, the live part (the guild, the
      players, the window's items, the press's box or dialog) kept as
      map/town/kept/thieves-<id>.toml when as recorded or new; exit 1 if any changed, is new or
      failed. <dir> defaults to clients/out/thieves.
  h3map.py creature [--only <id>] [--out <dir>] [--record] [--drawn]
      the map's creature dialog over the original's hero screen (E24 M6 T1b1;
      clients/map/creature/set.toml; the runbook's "The creature dialog"): each recording's
      situation staged, Red's one hero's hero screen opened, the clock frozen, the stack's dialog
      opened (two left clicks, or a right press held), the pointer parked off it, then the
      Dismiss clicked (its question) or a right press held on morale's or luck's picture (its
      description); the screen dumped and compared, inside the boxes shown, with ours from the
      engine's facts (`h3-map-view creature` at the creature's group and frame the original
      showed): the boxes the same and the differing pixels the entry's `differing` (`ok`,
      `CHANGED`, `new`); `--record` writes ours' digests (drawn.txt); `--drawn` compares ours
      alone with them, without Wine (`drawn` runs it too). <dir> defaults to
      clients/out/creature.

  h3map.py split [--only <id>] [--out <dir>] [--record] [--drawn]
      the map's split dialog over the original's hero screen (E24 M6 T1b2;
      clients/map/split/set.toml; the runbook's "The split dialog"): each recording's situation
      staged, Red's one hero's hero screen opened, the clock frozen, the source slot selected, the
      split button pressed and the target slot clicked (the dialog), the pointer parked off it,
      then the entry's inputs (`h3-map-view split`'s: hover, click, press, move, release, type,
      key; a point from the dialog's corner), the frozen clock stepped after each. Open at the
      end: the screen dumped and compared, inside the dialog's box (the cursor's square masked
      when the entry keeps the pointer), with ours (`h3-map-view split` with the same inputs):
      the box the same and the differing pixels the entry's `differing`; closed: the hero's army
      read and compared with ours after the engine's command (`army`). `ok`, `CHANGED`, `new`;
      `--record` writes ours' digests (drawn.txt); `--drawn` compares ours alone with them,
      without Wine (`drawn` runs it too). <dir> defaults to clients/out/split.

  h3map.py army [--only <id>] [--out <dir>] [--record] [--drawn] [--original]
      the map's army dialog (E24 M6 T1c1; clients/map/army/set.toml; the runbook's "The army
      dialog"): each recording's situation staged, Red's one hero stepped by the arrow key onto
      an own mine (Leave Guards) or an event whose creatures find no room (its box closed by
      Enter), the clock frozen at the dialog, then the entry's inputs (`h3-map-view army`'s:
      hover, click, down, up; a point from the dialog's corner), the frozen clock stepped after
      each, the pointer parked or kept. The screen dumped and compared inside the dialog's box
      (the cursor's square masked when kept) with ours (`h3-map-view army` with the same inputs
      and the parked pointer's hover): the box the same and the differing pixels the entry's
      `differing`. `ok`, `CHANGED`, `new`; `--record` writes ours' digests (drawn.txt);
      `--drawn` compares ours alone with them, without Wine (`drawn` runs it too); `--original`
      shows the original's alone (its screen kept as cap.png). <dir> defaults to clients/out/army.

  h3map.py recruit [--only <id>] [--out <dir>] [--record] [--drawn]
      the map's recruit dialog (E24 M6 T2a; clients/map/recruit/set.toml; the runbook's "The
      recruit dialog"): each recording's situation staged, Red's one hero stepped by the arrow
      key onto a source (a dwelling), its hire question accepted by Enter, the clock frozen at the
      dialog, then the entry's inputs (`h3-map-view recruit`'s: hover, click, press, move,
      release, type, key; a point from the dialog's corner, an item's name or `card:<i>`), the
      frozen clock stepped after each, the pointer parked or kept. The screen dumped and compared
      inside the dialog's box (the cursor's square masked when kept) with ours (`h3-map-view
      recruit` with the same inputs, each card's creature at the original's group and frame):
      the box the same and the differing pixels the entry's `differing`. `ok`, `CHANGED`, `new`;
      `--record` writes ours' digests (drawn.txt); `--drawn` compares ours alone with them,
      without Wine (`drawn` runs it too). <dir> defaults to clients/out/recruit.
  h3map.py university [--only <id>] [--out <dir>] [--record] [--drawn]
      the map's University (E24 M6 T6b; clients/map/university/set.toml; the runbook's "The
      University"): each recording's situation staged, the engine's four skills (ours' first
      line) written into the original's University, Red's one hero stepped by the arrow key onto
      its entrance, the clock frozen at the dialog, then the entry's inputs (`h3-map-view
      university`'s: hover, click, press, rpress, release, rrelease, key; a point from the
      dialog's corner, an item's name or `icon:<i>`), the frozen clock stepped after each, the
      pointer parked or kept. Open: the screen compared inside the boxes with ours (the cursor's
      square masked when kept); closed: the hero's skills and the treasury after. `ok`,
      `CHANGED`, `new`; `--record` and `--drawn` as recruit's. <dir> defaults to
      clients/out/university.
  h3map.py quest-log [--only <id>] [--out <dir>] [--record] [--drawn]
      the quest log (E24 L9; clients/map/quest-log/set.toml; h3quests.py; the runbook's "The quest
      log"): each recording's situation staged, the engine's draws (ours' first lines: each
      quest's text variant and seer) written into the original's quests, the log opened from the
      adventure screen's button or key (after a real visit, which lights it), the hero screen or
      the meeting, the clock frozen, then the entry's inputs (`h3-map-view quest-log`'s; a spot
      `ok`, `row:<i>` or a point from the box's corner). The screen compared inside the box but
      where the background is clear; closed: back on what it lay over. `--record` and `--drawn` as
      recruit's. <dir> defaults to clients/out/quest-log.
  h3map.py hill-fort [--only <id>] [--out <dir>] [--record] [--drawn]
      a Hill Fort's window (E24 M6 T6e; clients/map/hill-fort/set.toml; h3hillfort.py; the
      runbook's "The Hill Fort"): each recording's situation staged, Red's one hero stepped by
      the arrow key onto it, the clock frozen at the window, then the entry's inputs
      (`h3-map-view hill-fort`'s: hover, click, press, rpress, release, rrelease, key; a point
      from the window's corner, an item's name, `row:<i>` and the like). Open: the screen
      compared inside the boxes, the rows' states too; closed: the hero's army and the treasury
      after. `--record` and `--drawn` as recruit's. <dir> defaults to clients/out/hill-fort.
  h3map.py overview [--only <id>] [--out <dir>] [--record] [--drawn]
      the Kingdom Overview (E24 L10; clients/map/overview/set.toml; h3overview.py; the runbook's
      "The Kingdom Overview"): each run's situation staged, the window opened by the panel's
      button or its key, the clock frozen, then the run's steps (`h3-map-view overview`'s inputs,
      an item by its name, `<row>:<name>[:<k>]` a shown row's), each `shot:<name>` compared whole
      (the cursor's square masked); once closed, where it left to. `--record` writes the digests
      of the shots found the same (drawn.txt); `--drawn` compares ours alone with them, without
      Wine. <dir> defaults to clients/out/overview.
  h3map.py start [--only <id>] [--out <dir>] [--record] [--drawn]
      every recording of clients/map/start/set.toml (or one; E24 M6 T9, h3start.py; the
      runbook's "The start's combination"): a new game begun with Red's bonus an artifact that
      completes a combination: the original's question over its loading screen against ours
      (`h3-map-view start`), and what the hero wears after either answer. `--record` and
      `--drawn` as recruit's. <dir> defaults to clients/out/start.
  h3map.py altar [--only <id>] [--out <dir>] [--record] [--drawn]
      every recording of clients/map/altar/set.toml (or one; E24 M6 T6f, h3altar.py): the
      Altar of Sacrifice's window in the original against ours (`h3-map-view altar`)
  h3map.py market [--only <id>] [--out <dir>] [--record] [--drawn]
      the map's Trading Post's window (E24 M6 T6d1) and Freelancer's Guild's (T6d2;
      clients/map/market/set.toml; the runbook's "The market"): each recording's situation
      staged (a Black Market's seven written as ours' draw), Red's one hero stepped by the arrow
      key onto the market, the clock frozen at the
      window's first screen, then the entry's inputs (`h3-map-view market`'s: hover, click,
      press, rpress, release, rrelease, key; a point from the window's corner, an item's name,
      `give:<r>`, `take:<r>`, `player:<k>`, `slot:<k>`, `bar-left`, `bar-right`), the frozen
      clock stepped after each, the pointer parked or kept. Open: the screen compared inside the
      boxes with ours (the cursor's square masked when kept; a held creature dialog's box last);
      closed: Red's treasury after, each colour's change and at a guild the hero's army. `ok`,
      `CHANGED`, `new`; `--record` and `--drawn` as recruit's. <dir> defaults to
      clients/out/market.
  h3map.py tavern [--only <id>] [--out <dir>] [--record] [--drawn]
      the map's tavern dialog (E24 M6 T6c1b; clients/map/tavern/set.toml; the runbook's "The
      tavern"): each recording's situation staged, the engine's two offers (ours' first lines)
      written into Red's tavern and their heroes' records (`missing` emptying one), the clock
      frozen, Red's one hero stepped by the arrow key onto a Tavern's entrance one millisecond
      at a time until the dialog shows; then the entry's inputs and shots at their milliseconds
      after the opening (`h3-map-view tavern`'s inputs; a spot an item's name or `x,y` on the
      screen). Each shot compared with ours inside its boxes (the cursor's squares at the points
      visited masked) and by the status line as the dialog holds it; ours given the original's
      rumour. `ok`, `CHANGED`, `new`; `--record` and `--drawn` as recruit's (with rumours.txt). <dir>
      defaults to clients/out/tavern.
  h3map.py hero [--only <id>] [--out <dir>] [--record] [--drawn]
      the map's hero screen as it opens (E24 M6 T3b1; clients/map/hero/set.toml; the runbook's
      "The hero screen"): each recording's situation staged, Red's hero `hero` (default 0)
      selected and its hero screen opened by a click on it on the map (`open = "map"`) or on its
      portrait in the hero list (`"list"`), the clock frozen, the pointer parked off the screen;
      the screen dumped and compared, inside the screen's box, with ours from the engine's view
      (`h3-map-view hero`): the box the same and the differing pixels the entry's `differing`
      (`ok`, `CHANGED`, `new`); `--record` writes ours' digests (drawn.txt); `--drawn` compares
      ours alone with them, without Wine (`drawn` runs it too). <dir> defaults to
      clients/out/hero.
  h3map.py meeting [--only <id>] [--out <dir>] [--record] [--drawn]
      the meeting's exchange screen as it opens (E24 M6 T4b1; clients/map/meeting/set.toml; the
      runbook's "The meeting"): each recording's situation staged, Red's hero `hero` (default 0)
      selected and stepped by the arrow key `step` onto the hero beside it (Red's other, since
      T4b3b an ally's), the clock frozen
      at the screen, the mouse moved over it (`inputs`); the screen dumped and compared, inside
      its box (the whole screen), with ours from the engine's view (`h3-map-view meeting`): the
      box the same and the differing pixels the entry's `differing` (`ok`, `CHANGED`, `new`);
      `--record` writes ours' digests (drawn.txt); `--drawn` compares ours alone with them,
      without Wine (`drawn` runs it too). <dir> defaults to clients/out/meeting.
  h3map.py book [--only <id>] [--out <dir>] [--record] [--drawn]
      the map's spell book opened by the cast button (E24 M6 T5c1; clients/map/book/set.toml; the
      runbook's "The spell book on the map"): each recording's situation staged, Red's hero `hero`
      (default 0) selected and C pressed (the book, kind 1), the clock frozen, the inputs given
      (`inputs`, points from the book's corner); the screen dumped and compared, inside the book's
      box and a box over it, with ours from the engine's facts (`h3-map-view book`): the boxes and
      the book's places the same, the differing pixels the entry's `differing` (`ok`, `CHANGED`,
      `new`); `--record` writes ours' digests (drawn.txt); `--drawn` compares ours alone with
      them, without Wine (`drawn` runs it too). <dir> defaults to clients/out/book.
  h3map.py screens [--only <id>] [--out <dir>] [--record] [--drawn] [--capture] [--reuse]
      the Adventure Options window and the puzzle map (E24 L8; `h3screens.py`;
      clients/map/screens/set.toml; the runbook's "The adventure options and the puzzle map"): each
      recording's situation staged as a still, the window opened over it at the frozen clock by its
      key, a puzzle's Obelisks marked before, its inputs given, the whole screen compared with ours
      (`h3-map-view options` or `puzzle`, from the original's live part). --record writes ours'
      digests and the live parts; --drawn draws ours alone, --capture the original alone, --reuse
      compares with what was captured last. <dir> defaults to clients/out/screens.
  h3map.py world [--only <id>] [--out <dir>] [--record] [--drawn] [--capture] [--reuse]
      the view of the world (E24 M6 T6g; `h3world.py`; clients/map/world/set.toml; the runbook's
      "The view of the world"): each recording's situation staged as a still, the window opened at
      the frozen clock by View Earth or View Air cast from the spell book, or by V, the entry's
      inputs given (`click`, `press`, `move`, `release`, `key`, `keydown`); the whole screen and
      the part of the map it shows compared with ours (`h3-map-view world`, from the original's
      live part read then), after a close the adventure screen, the hero's spell points and the
      explored tiles. `ok`, `CHANGED`, `new`; `--record` keeps the live parts (kept/<id>.toml) and
      writes ours' digests (drawn.txt); `--drawn` compares ours alone with them, without Wine
      (`drawn` runs it too); `--capture` the original's side alone, `--reuse` ours against the one
      captured last. <dir> defaults to clients/out/world.
Needs `clients/capture/setup.sh` and `cargo build --release -p h3-map-client` (from clients/).
"""

import functools
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import time
import tomllib
import zlib
from pathlib import Path

import numpy as np

import h3adv
import h3cap
import h3drive
import h3hillfort
import h3overview
import h3lod
import h3mem

CLIENTS = Path(__file__).resolve().parents[1]
MAP_VIEW = CLIENTS / "target/release/h3-map-view"
SITUATIONS = CLIENTS / "map/situations"
TABLES = CLIENTS / "map/assets/base.toml"
OUT = CLIENTS / "out/map"
SHIPPED = CLIENTS.parent / "original-data/install/Maps"
SPRITES = "H3sprite.lod"
# The manager's DEF fields of a terrain and a river by their .h3m code (design §1.3).
TERRAIN_FIELD, RIVER_FIELD = h3mem.TERRAIN_DEFS, h3mem.RIVER_DEFS
# What the viewer does not draw yet (E24 M1; since E24 M3 T2a `clients/map/masks.toml`, which the
# viewer's `sequences` reads too): its rectangles (x0, y0, x1, y1), the last two excluded.
# `panels`: what M3's tasks have not drawn of the adventure screen's panels (none since T6a1), the
# situations' and the sequences' (since E24 M3 T4b one list again: T4a's `stills` left the lists
# out for the situations alone). The status bar's hint is compared everywhere since M3 T7a (its
# `hint` mask and `hinted` list, T6a1's, gone).
MASKS = {name: [tuple(r) for r in rects]
         for name, rects in tomllib.loads((CLIENTS / "map/masks.toml").read_text()).items()}
# The towns' own names the staged situation gives (E24 M4 T3b1; `stage` sets them).
OWN_TOWN_NAMES = set()
# What `lists` writes into a situation's hero's record (E24 M3 T4a, T5b1).
HERO_WRITES = {"points", "mana", "skills", "morale", "luck", "army", "diplomacy", "secondary",
               "tight", "doors", "disguise", "visions"}
# Diplomacy's index among the secondary skills (SSTRAITS.TXT's fifth: `h3mem.DIPLOMACY`'s byte).
DIPLOMACY_SKILL = 4
# The status window's kinds the viewer draws (E24 M3 T5b1: a hero's and a town's, design §4.8;
# T5b2 the date's and the kingdom's, §4.9).
STATUS_DRAWN = (1, 2, 3, 4)
# How long a situation's kind asked lasts (E24 M3 T5b2): far past any still.
STATUS_LONG = 10_000_000


def run(*args):
    done = subprocess.run([str(a) for a in args], capture_output=True, text=True)
    if done.returncode:
        raise RuntimeError(f"{' '.join(map(str, args))}: {done.stderr.strip() or done.stdout.strip()}")
    return done.stdout


def hidden_test(rectangles):
    """explored(x, y): every tile but those of the rectangles (corners inclusive)."""
    boxes = [(min(a, c), min(b, d), max(a, c), max(b, d)) for a, b, c, d in rectangles]

    def explored(x, y):
        return not any(x0 <= x <= x1 and y0 <= y <= y1 for x0, y0, x1, y1 in boxes)
    return explored


def pack565(rgb):
    r, g, b = rgb
    return (r >> 3) << 11 | (g >> 2) << 5 | b >> 3


@functools.cache
def def_palette565(name):
    """A DEF's palette from the run directory's sprite archive, in 5-6-5 (the executable's
    conversion 0x5226D0 truncates each channel). Read once a run (E24 M5 T5 part four: with
    `cycling` it was half of a sequence's step), as its file is the same throughout."""
    offset, size, packed = h3lod.directory(SPRITES)[name.lower()]
    with open(h3lod.DATA / SPRITES, "rb") as f:
        f.seek(offset)
        raw = f.read(packed or size)
    data = zlib.decompress(raw) if packed else raw
    return [pack565(data[16 + 3 * i:19 + 3 * i]) for i in range(256)]


# The kinds of cycling DEFs, in the order the manager loads them (design §1.6).
KINDS = ("terrain", "river")


@functools.cache
def cycling():
    """The cycling DEFs of the map's tables: (kind, manager field, DEF, ranges); read once a
    run, as `def_palette565`."""
    tables = tomllib.loads(TABLES.read_text())
    found = []
    for kind, field in zip(KINDS, (TERRAIN_FIELD, RIVER_FIELD)):
        for entry in tables[kind]:
            if entry.get("cycles"):
                found.append((kind, field + 4 * entry["code"], entry["def"], entry["cycles"]))
    return found


def range_fits(mem):
    """Each cycling DEF's ranges and the steps k (mod 36) each fits in memory (design §1.6): the
    range is its file's colours rotated up by k. Each (kind, DEF, first entry, steps)."""
    found = []
    for kind, field, name, ranges in cycling():
        held, original = mem.def_palette(field), def_palette565(name)
        for first, last in ranges:
            n = last - first + 1
            found.append((kind, name, first, {k for k in range(36) if all(
                held[first + j] == original[first + (j - k) % n] for j in range(n))}))
    return found


def cycle_fits(mem):
    """The palette cycles' steps k (mod 36) every range of every cycling DEF of each kind fits:
    (the terrains', the rivers')."""
    fits = {kind: set(range(36)) for kind in KINDS}
    for kind, _, _, ks in range_fits(mem):
        fits[kind] &= ks
    return tuple(fits[kind] for kind in KINDS)


def cycle_step(mem, tries=20):
    """The palette cycles' steps at the frozen clock, the terrains' and the rivers': the smallest
    k of each kind that fits, once two reads 0.1 s apart fit the same. A read can meet the tick's
    rotation half done (`palette16_rotate` moves the entries one by one; E24 M1 T3b2 saw one such
    read in 22): it is read again. The rivers' can be a step behind the terrains' for the whole
    game (E24 M1 T6a, design §1.6: the map's load runs the tick through its progress bar between
    the terrains' DEFs and the rivers', so a tick due then rotates the terrains alone); any other
    difference is no state the reading knows."""
    last = None
    for _ in range(tries):
        fits = cycle_fits(mem)
        if all(fits) and fits == last:
            terrains, rivers = (min(ks) for ks in fits)
            if (terrains - rivers) % 36 not in (0, 1):
                raise RuntimeError(f"the rivers' palettes at step {rivers}, the terrains' at "
                                   f"{terrains}: no tick between their loads explains it")
            return terrains, rivers
        last = fits
        time.sleep(0.1)
    each = "; ".join(f"{name} {first}: {sorted(ks)[:4]}" for _, name, first, ks in range_fits(mem))
    raise RuntimeError(f"the palettes in memory are no steady rotation of the files' ({last}; "
                       f"{each})")


def masked(names, shape=(600, 800)):
    m = np.zeros(shape, dtype=bool)
    for name in names:
        for x0, y0, x1, y1 in MASKS[name]:
            m[y0:y1, x0:x1] = True
    return m


def panel_rects():
    """The panels' mask of every situation and sequence: `panels` (E24 M3 T6a1 to T6b3 added the
    status bar's hint but for the items `hinted` listed; T7a compares it everywhere)."""
    return MASKS["panels"]


def masked_for(shape=(600, 800)):
    """`panel_rects()` as a mask of `shape`."""
    return masked(["panels"], shape)


def to_shipped(game, timeout=120.0, gold=0):
    """From the start to a shipped map's adventure screen (a single scenario, as
    h3drive.to_scenario), closing the messages its first day shows (a timed event's: E24 M1 T4b's
    Divided Loyalties) by their OK. The screen is `adventure`: `adventure_map`'s probes hold the
    level button greyed, as a map without an underground shows it (since E24 M3 T6b2 a writer's map
    with an underground starts this way too: no message closes then). With `gold` (E24 M4 T6,
    the reviewer's R6-1: it was taken and dropped) that many players' starting bonus Gold before
    Begin, as `h3drive.to_scenario` sets it (`h3drive.gold_bonus`): no artifact."""
    game.wait("main_menu", 90)
    game.click(640, 75, 1.0)  # New Game
    game.wait("new_game_menu")
    game.click(640, 75, 1.0)  # Single Scenario
    game.wait("scenario_list")
    if gold:
        h3drive.gold_bonus(game, players=gold)
    game.click(497, 553, 1.0)  # Begin
    game.move(*h3adv.PARK)
    # As `Game.wait` (E24 M1 T6b, the reviewer's R3-4): a game that exits says so, a display that
    # dumps no screen is waited through, a timeout raises.
    end = time.monotonic() + timeout
    fault = None
    while True:
        if game.proc is not None and game.proc.poll() is not None:
            raise RuntimeError(f"the game exited ({game.proc.returncode}) before the map showed")
        try:
            pix = game.pixels()
        except h3drive.Unreadable as err:
            fault = err
        else:
            if game.matches("adventure", pix) or h3adv.find_button(game, "ok", pix):
                break
        if time.monotonic() > end:
            raise TimeoutError("the shipped map's adventure screen did not show"
                               + (f" ({fault})" if fault else ""))
        time.sleep(0.2)
    h3adv.dismiss(game)


def started(map_path, run_dir, shipped=False, tries=2, seed=None, sound=False, gold=0,
            hot_seat=None):
    """The original on the map's adventure screen (a single scenario). A game that crashes on its
    way there is started once more: the original's tavern rumour at a new game reads one entry past
    its table about once in 800 games (rumour_pick_text 0x4CCF20; E24 M1 T4a saw it). So is one
    whose Wine exits at once, before the main menu, writing nothing (E24 M1 T4b saw it once in a
    set run, right after the game before it stopped). With `seed` (E24 M4 T1b1, a writer's
    map only) the random generator seeded just before Begin (`h3drive.to_scenario`). With `sound`
    (E24 M4 T1b2) the game plays its sounds (h3drive's `sound`). With `gold` (E24 M4 T3b1; a
    shipped map's and an underground's too since T6, the reviewer's R6-1) that many players'
    starting bonus Gold (`h3drive.gold_bonus`): no artifact. With `hot_seat` (E24 M5 T5, design
    §5.31: a table of `names`, `duration` and `begin`, `h3adv.to_hot_seat`'s) a hot seat's new
    game, its first human's start box closed (with `begin` false: on the scenario list before
    Begin)."""
    if shipped and seed is not None and not hot_seat:
        raise ValueError(f"{map_path}: a seed for a shipped map's start")
    for attempt in range(1, tries + 1):
        game = h3drive.Game(run_dir, sound=sound)
        game.start(map_path)
        try:
            if hot_seat:
                h3adv.to_hot_seat(game, hot_seat["names"], gold=gold, seed=seed,
                                  duration=hot_seat.get("duration"),
                                  begin=hot_seat.get("begin", True))
                # With sound the start box's OK holds the start while its NewWeek.wav plays
                # (`wait_for_sample`, at most 4 s; design §5.31): a click meanwhile is lost.
                if sound and hot_seat.get("begin", True):
                    h3drive.sounds_settled(game)
            elif shipped:
                to_shipped(game, gold=gold)
            else:
                h3drive.to_scenario(game, gold=gold, seed=seed)
            return game
        except BaseException as err:
            # Any other failure on the way stops the game too, so that no later `Mem()` reads it
            # (E24 M1 T6b, the reviewer's R3-8).
            if not isinstance(err, (TimeoutError, RuntimeError)):
                game.stop()
                raise
            log = run_dir / "wine.log"
            text = log.read_text(errors="replace") if log.exists() else ""
            crashed = isinstance(err, TimeoutError) and "Unhandled page fault" in text
            vanished = isinstance(err, RuntimeError) and "main_menu" in str(err) and not text
            game.stop()
            if not (crashed or vanished) or attempt == tries:
                raise
            why = "crashed on its way to the map" if crashed else "exited before its menu"
            print(f"{map_path}: the original {why}; started again", file=sys.stderr, flush=True)


def game_mem(game):
    """The started game's memory, before any write into it (E24 M1 T6b, the reviewer's R3-1; as
    `h3drive.sequence` checks it): xdd.dll redirected every roll's and logged draw's call, each
    checked against the bytes it replaces, so the executable is the one the readings are of; and
    the process `Mem` reads is the one `game` started (its clock directory)."""
    sites = len(h3drive.ROLLS) + len(h3drive.LOGGED)
    ack = game.ack()
    if not ack or ack[5] != sites:
        raise RuntimeError(f"xdd.dll redirected {ack and ack[5]} of the {sites} rolls' and logged "
                           "draws' calls (another Heroes3.exe?)")
    mem = h3mem.Mem()
    clock = "H3CLOCK=Z:" + str(game.clock_dir.resolve()).replace("/", "\\")
    environ = Path(f"/proc/{mem.pid}/environ").read_bytes().split(b"\0")
    if clock.encode() not in environ:
        raise RuntimeError(f"the Heroes3.exe read (pid {mem.pid}) is not the game started")
    return mem


# The keys a situation that loads a shipped map whole may have (E24 M1 T4b, T5b2): the Rust
# parser sees only the writer's situations (E24 M1 T6b, the reviewer's R3-11). Since E24 M4 T3b2
# the engine's starts' staging too: the starting bonus Gold for the map's `players` (its rows of
# the advanced options), the resources written and shown by a selection, the pointer.
SHIPPED_KEYS = {"map", "view", "explored", "hidden", "bonus", "players", "resources", "select",
                "reselect", "pointer"}


def check_situation(situation_path, sit, sequence=False):
    """What the harness stages that the viewer's parser does not check (E24 M1 T6b, the
    reviewer's R3-3, R3-11): a shipped map's situation only its keys (no heroes or boats to
    stage), `explored` only "start"; a boat's facing only on a boat no hero ends on (a boarded
    boat faces as its hero). Since E24 M4 T6 (the reviewer's R6-1, R6-4, R6-5, R6-13): a shipped
    map's `bonus` only "gold" and with `players` (its rows of the advanced options; none without
    it), `players` only with it; `reselect` only after a `select` (`lists` has nothing to choose
    back from otherwise); a hero's `diplomacy` and a Diplomacy in its `secondary` not both (two
    levels for one skill); with `sequence` no `pointer` (the sequence's 0 parks the pointer,
    `look_over_view`, so a still's pointer would only come back after a battle)."""
    if "map" in sit:
        extra = set(sit) - SHIPPED_KEYS
        if extra:
            raise ValueError(f"{situation_path}: a shipped map's situation has no "
                             f"{', '.join(sorted(extra))}")
        players = sit.get("players")
        if "bonus" in sit and (sit["bonus"] != "gold" or not isinstance(players, int)
                               or isinstance(players, bool) or not 1 <= players <= 8):
            raise ValueError(f"{situation_path}: a shipped map's `bonus` is \"gold\" with its "
                             f"`players` (1 to 8): {sit['bonus']!r}, {players!r}")
        if "players" in sit and "bonus" not in sit:
            raise ValueError(f"{situation_path}: `players` without `bonus`")
    if "reselect" in sit and not sit.get("select"):
        raise ValueError(f"{situation_path}: `reselect` without a `select`")
    for hero in sit.get("heroes", []):
        # E24 M7 T3b: a hero that `enter`s a garrison is off the map after its walk: nothing is
        # written into it or shown by its tile there.
        if hero.get("enter") and (not hero.get("walk")
                                  or set(hero) & (HERO_WRITES | {"facing", "path"})):
            raise ValueError(f"{situation_path}: the hero at {hero['at']}: `enter` needs a `walk` "
                             "and takes no writes, `facing` or `path`")
        if "diplomacy" in hero and any(s[0] == DIPLOMACY_SKILL for s in hero.get("secondary", [])):
            raise ValueError(f"{situation_path}: the hero at {hero['at']}: `diplomacy` and a "
                             "Diplomacy in its `secondary`")
    if sequence and "pointer" in sit:
        raise ValueError(f"{situation_path}: a sequence's situation has no `pointer` (its 0 "
                         "parks the pointer: an input moves it)")
    if sit.get("explored", "start") != "start":
        raise ValueError(f"{situation_path}: `explored` is \"start\" or not given")
    ends = {tuple((h.get("walk") or [h["at"]])[-1]) for h in sit.get("heroes", [])}
    for boat in sit.get("boats", []):
        if "facing" in boat and tuple(boat["at"]) in ends:
            raise ValueError(f"{situation_path}: the boat at {boat['at']} is boarded: its "
                             "facing is its hero's")


def hero_at(mem, x, y):
    """The record of the player's hero on (x, y) of the surface; a situation's hero not there is
    the harness's failure (E24 M1 T6b, the reviewer's R3-2: not a TypeError)."""
    index = mem.hero_on(x, y)
    if index is None:
        raise RuntimeError(f"no hero of a player stands on {(x, y)}")
    return mem.hero(index)


def town_index(mem, at):
    """The index (of the game's towns) of the town anchored on `at` of the surface (E24 M3 T4a;
    the record's place +0x5 is its entrance, two columns left of its anchor: design §4.5)."""
    first, end = (mem.u32(mem.game() + h3mem.TOWNS + i) for i in (0, 4))
    for index in range((end - first) // h3mem.TOWN_SIZE):
        if mem.town(index)["place"] == [at[0] - 2, at[1], 0]:
            return index
    raise RuntimeError(f"no town is anchored on {tuple(at)}")


def lists(game, mem, sit):
    """The lists' writes and selection a situation gives (E24 M3 T4a; design §4.5): Red's
    heroes' points and mana and Red's towns' day written into their records, then the hero or
    town it selects chosen from its list, which scrolls that list to show it and redraws both
    (hero_select 0x417B20, town_select 0x417830). A selection the turn's start made already would
    redraw nothing: refused. Since M3 T5a Red's resources and the game's date written before it
    too: a hero's selection draws the resource bar again (0x417F48; the viewer's parser asks for
    one with them). Since M3 T5b1 what the status window shows (design §4.8): Red's heroes'
    primary skills, morale and luck bonuses and armies, Red's towns' garrisons and garrison
    heroes (a hero of Red's standing elsewhere: only the window reads it), written before the
    selection builds the window again."""
    for hero in sit.get("heroes", []):
        if set(hero) & HERO_WRITES:
            x, y = (hero.get("walk") or [hero["at"]])[-1]
            index = hero_at(mem, x, y)["index"]
            if "points" in hero:
                mem.write_points(index, hero["points"])
            if "mana" in hero:
                mem.write_mana(index, hero["mana"])
            # The status window's (E24 M3 T5b1; design §4.8).
            if "skills" in hero:
                mem.write_skills(index, hero["skills"])
            if "morale" in hero or "luck" in hero:
                mem.write_bonuses(index, hero.get("morale", 0), hero.get("luck", 0))
            # An empty army or garrison writes nothing, as the parser counts it (E24 M3 T7b2,
            # F5-6: seven empty slots were written while the parser saw nothing written).
            if hero.get("army"):
                mem.write_army(mem.hero_record(index) + h3mem.ARMY, hero["army"])
            # The map's tight formation (E24 M6 T3b1): the original resets every placed hero to
            # loose (ADV-QUIRK-8, fixed in every profile: the engine keeps the map's), so its bit
            # (+0x48 bit 0) is written to hold the engine's.
            if hero.get("tight"):
                flags = mem.hero_record(index) + h3mem.FLAGS
                mem.write_bytes(flags, bytes([mem.read(flags, 1)[0] | 1]))
            # A level-up's offers (E24 M4 T2c, design §5.5): its secondary skills as given. First:
            # it clears every level, Diplomacy's too (E24 M4 T6, the reviewer's R6-5).
            if "secondary" in hero:
                mem.write_secondary(index, hero["secondary"])
            # A monster's offer to join for gold (E24 M4 T2b1, design §5.4).
            if "diplomacy" in hero:
                mem.write_diplomacy(index, hero["diplomacy"])
            # The day's Dimension Doors cast (E24 M6 T5e, design-m6 §6.27: i8 +0x10D, which
            # adventure_spell_cast 0x41D090 tests against the mastery's count, GENRLTXT 339);
            # nothing draws it, so it needs no selection.
            if "doors" in hero:
                mem.write_bytes(mem.hero_record(index) + h3mem.DOORS_CAST,
                                struct.pack("<b", hero["doors"]))
            # The day's Disguise's and Visions' levels (E24 M6 T9, design-m6 §6.58): what its
            # popup shows and what its selected hero's right press tells; nothing draws them.
            for key, at in (("disguise", h3mem.DISGUISE_LEVEL), ("visions", h3mem.VISIONS_LEVEL)):
                if key in hero:
                    mem.write_bytes(mem.hero_record(index) + at, struct.pack("<i", hero[key]))
    for town in sit.get("towns", []):
        if town.get("built"):
            mem.write_town_built(town_index(mem, town["at"]))
        if town.get("garrison") or "garrison_hero" in town:
            record = mem.town(town_index(mem, town["at"]))["at"]
            if town.get("garrison"):
                mem.write_army(record + h3mem.TOWN_ARMY, town["garrison"])
            if "garrison_hero" in town:
                hero = hero_at(mem, *town["garrison_hero"])["index"]
                mem.write_bytes(record + h3mem.TOWN_GARRISON_HERO, struct.pack("<i", hero))
    if "resources" in sit:
        mem.write_resources(0, sit["resources"])
    if "date" in sit:
        mem.write_date(*sit["date"])
    select = sit.get("select")
    if not select:
        return
    colour = mem.current_player()
    before = mem.kingdom(colour)["selected"]
    if "hero" in select:
        h3adv.select(game, mem, hero_at(mem, *select["hero"])["name"])
    else:
        h3adv.select_town(game, mem, town_index(mem, select["town"]))
    if mem.kingdom(colour)["selected"] == before:
        raise RuntimeError(f"the selection {select} is the turn start's: the lists not redrawn")
    # `reselect` (E24 M4 T3b1): the turn start's hero chosen back, so that the writes show with
    # the start's selection (the engine's start's).
    if "reselect" in sit:
        h3adv.select(game, mem, hero_at(mem, *sit["reselect"])["name"])
        if mem.kingdom(colour)["selected"] != before:
            raise RuntimeError(f"`reselect` {sit['reselect']} is not the turn start's selection")


def check_staged(sit, turn, heroes, boats):
    """The facings and boats' colours the still staged are what memory holds at it (E24 M1 T6b,
    the reviewer's R3-3): a write that did not stick, or turned another record, fails the
    still."""
    on = {(b[0], b[1]): ("boat", b[4], None) for b in boats}
    on.update({(h[0], h[1]): ("hero", h[4], h[7]) for h in heroes})
    for x, y, facing in turn:
        held = on.get((x, y))
        if held is None or held[1] != facing:
            raise RuntimeError(f"the facing staged on {(x, y)}: {facing}, memory {held}")
    for boat in sit.get("boats", []):
        if "colour" in boat:
            held = on.get(tuple(boat["at"]))
            if held is None or held[0] != "hero" or held[2] != boat["colour"]:
                raise RuntimeError(f"the boat's colour staged on {boat['at']}: {boat['colour']}, "
                                   f"memory {held}")


def situation_digest(sit):
    """A digest of what a situation gives (its parsed keys, comments left out): `drawn` tells a
    kept live part of another staging by it (E24 M1 T6b, the reviewer's R3-10)."""
    text = json.dumps(sit, sort_keys=True, separators=(",", ":"))
    return hashlib.sha1(text.encode()).hexdigest()[:16]


def arrange(game, mem, sit):
    """The heroes' walks a situation gives, by play (E24 M1 T5a: Red's heroes, each to its tiles in
    turn; a hero boards a boat by walking onto it), each checked to arrive; returns the facings to
    write [(x, y, facing)]: a hero's on its last tile, a boat's on its own."""
    turn = []
    for hero in sit.get("heroes", []):
        x, y = hero["at"]
        walk = hero.get("walk", [])
        for n, target in enumerate(walk):
            # E24 M7 T3b (design-m7 §7.22): `enter` moves the hero into the town's garrison on
            # the town screen its last step opens (its portrait, then the garrison's: the game's
            # own move 7, `h3adv.hero_into_garrison`): a garrison hero no write makes.
            actions = [{"hero_in": True}] if hero.get("enter") and n == len(walk) - 1 else None
            obs = h3adv.walk(game, mem, hero_at(mem, x, y)["name"], target, actions=actions)
            if not obs["arrived"]:
                raise RuntimeError(f"the hero from {(x, y)} did not arrive at {target}: {obs}")
            if actions and not obs["town_screen"]:
                raise RuntimeError(f"the hero from {(x, y)} entered no town at {target}: {obs}")
            x, y = target
        if "facing" in hero:
            turn.append((x, y, hero["facing"]))
    turn += [(*boat["at"], boat["facing"]) for boat in sit.get("boats", []) if "facing" in boat]
    return turn


def set_view(game, mem, vx, vy, vz):
    """The view's top-left at (vx, vy, vz) from a minimap click on the tile it puts at CENTRE;
    another view first when it is there already, so that the click redraws it."""
    cx, cy = h3adv.CENTRE
    if mem.view() == (vx, vy):
        # Two tiles over, towards the map's middle (a click past the minimap's right edge would
        # miss it: E24 M1 T6b, the reviewer).
        side = mem.i32(mem.game() + h3mem.MAP_SIDE)
        dx = 2 if vx + cx + 2 < side else -2
        h3adv.centre(game, mem, vx + cx + dx, vy + cy, vz)
    h3adv.centre(game, mem, vx + cx, vy + cy, vz)
    game.move(*h3adv.PARK)


# A point over the minimap (E24 M3 T7a): another item than the parked button.
MINIMAP_POINT = (700, 80)


def show_path(game, mem, sit, view):
    """The path a situation's hero shows (E24 M1 T5b2; design §2.10): the hero selected (the hero
    list centres the view on it), the view set again, the path's tile clicked once (as
    `h3adv.walk`'s first click), the mouse parked; checked to show an arrow on that tile; since M3
    T7a the mouse over the minimap and parked again, so that the status bar shows the parked
    button's hint."""
    for hero in sit.get("heroes", []):
        if "path" not in hero:
            continue
        x, y = (hero.get("walk") or [hero["at"]])[-1]
        tx, ty = hero["path"]
        h3adv.select(game, mem, hero_at(mem, x, y)["name"])
        set_view(game, mem, *view)
        game.click(*h3adv.hover(game, mem, tx, ty, view[2]), 0.3)
        game.move(*h3adv.PARK)
        h3adv.wait_for(lambda: [tx, ty, view[2]] in [a[:3] for a in mem.path_arrows()],
                       lambda: f"the path to {(tx, ty)} shown ({mem.path_arrows()})")
        # The status bar (E24 M3 T7a, the hint compared): the staging's redraws (the selection's
        # lists, MCL-Q22; the path's) leave it empty with the parked button the item looked at
        # last, so a move back to the parking alone shows no text (`path-objects`, `path-edge`).
        # Over the minimap and back, the parked button's hint shows, as in every other still.
        game.move(*MINIMAP_POINT)
        time.sleep(0.5)
        game.move(*h3adv.PARK)
        time.sleep(0.5)


def write_map(situation_path, sit, map_path):
    """A situation's map: the shipped one it names, or the writer's (`h3-map-view situation`)."""
    if "map" in sit:
        shutil.copy(SHIPPED / sit["map"], map_path)
    else:
        run(MAP_VIEW, "situation", situation_path, "--out", map_path)


def draw_ours(map_path, sit, live_path, png):
    """Ours at a situation's view and hidden rectangles, with the original's live part
    (`live_path`) and its drawing bugs."""
    vx, vy, vz = sit["view"]
    args = [MAP_VIEW, "render", map_path, "--view", f"{vx},{vy},{vz}", "--live", live_path,
            "--bugs", "original", "--out", png]
    for rect in sit.get("hidden", []):
        args += ["--hidden", ",".join(map(str, rect))]
    run(*args)


def still(situation_path, out=None, keep=False):
    """Shows and draws one situation; returns the differing pixels, the compared ones and where
    the differing lie (text)."""
    situation_path = Path(situation_path)
    out = Path(out or OUT / situation_path.stem)
    cap = capture(situation_path, out, keep)
    return compare(situation_path, out, cap)


def check_hot_seat(mem, sit, hot_seat):
    """A hot seat begun as asked (E24 M5 T5, design §5.31): the situation's colours with a hero,
    from red on, human for each name and computers after them, the game begun with that many
    humans (`begin_humans`) and the turn's duration asked (10 Unlimited when none)."""
    colours = sorted({h.get("owner", 0) for h in sit.get("heroes", [])})
    names = hot_seat["names"]
    if len(colours) < len(names):
        raise ValueError(f"{len(names)} names for the hot seat's {len(colours)} colours")
    humans = [c for c in colours if mem.is_human(c)]
    if humans != colours[:len(names)] or mem.begin_humans() != len(names):
        raise RuntimeError(f"the hot seat's humans {humans} (begun with {mem.begin_humans()}), "
                           f"not the colours {colours[:len(names)]}")
    duration = hot_seat.get("duration", h3adv.DURATION_UNLIMITED)
    if mem.turn_duration() != duration:
        raise RuntimeError(f"the turn's duration {mem.turn_duration()}, not {duration}: a click "
                           "on the bar was lost")


def map_and_bonus(situation_path, sit, out):
    """A situation's map written to `out` (`map.h3m`) and the starting bonus Gold's players
    (`stage`'s; E24 M5 T5 `stage_start`'s too)."""
    # The towns' own names the situation writes into its map (E24 M4 T3b1): `status_toml` keeps
    # them as text, the situation's own (never the original's: ADR-0009).
    OWN_TOWN_NAMES.clear()
    OWN_TOWN_NAMES.update(t["name"] for t in sit.get("towns", []) if "name" in t)
    map_path = out / "map.h3m"
    write_map(situation_path, sit, map_path)
    # `bonus = "gold"` (E24 M4 T3b1): every player's starting bonus Gold, none an artifact (the
    # engine has no starting bonus yet, E10's; the situation writes the resources).
    colours = {h.get("owner", 0) for h in sit.get("heroes", [])}
    gold = sit.get("players", len(colours)) if sit.get("bonus") == "gold" else 0
    return map_path, gold


# What a hot seat's start (E24 M5 T5, `stage_start`) cannot stage: the situation's keys and its
# heroes' that `stage` plays or writes after the first human's start box.
STAGED_KEYS = {"select", "reselect", "choose", "visits", "status", "teams", "date", "resources",
               "hidden", "pointer"}
STAGED_HERO_KEYS = {"walk", "path", "facing", "enter", *HERO_WRITES}


def start_staged(sit):
    """What a situation asks that a hot seat's start cannot stage (`stage_start`), sorted: its
    keys and its heroes', boats' and towns' that `stage` plays or writes after the first human's
    start box, a shipped map (its start is `to_shipped`'s) or an underground (its level button
    `adventure`'s wait); [] when none."""
    staged = (set(sit) & (STAGED_KEYS | {"map", "underground"})
              | {k for h in sit.get("heroes", []) for k in h} & STAGED_HERO_KEYS
              | {k for b in sit.get("boats", []) for k in b} & {"facing", "colour"}
              | {k for t in sit.get("towns", []) for k in t if t.get(k)}
              & {"built", "garrison", "garrison_hero"})
    return sorted(staged)


def stage_start(situation_path, out, seed=None, sound=False, hot_seat=None):
    """A hot seat's start (E24 M5 T5, design §5.31: `seat-start`): its map written, the hot seat
    set up as `hot_seat` asks up to the scenario list, the clock frozen there and Begin clicked:
    the map loaded on the frozen clock (its own draws need no time), up to the first human's
    cover and its start box, which waits. Returns as `stage` (no facings), and the samples
    started before Begin (`mem.heard`): the cover's start among the run's. A situation for it
    stages nothing after the start (STAGED_KEYS, STAGED_HERO_KEYS: refused) and keeps the
    start's explored tiles."""
    out.mkdir(parents=True, exist_ok=True)
    sit = tomllib.loads(situation_path.read_text())
    check_situation(situation_path, sit, sequence=True)
    staged = start_staged(sit)
    if staged:
        raise ValueError(f"{situation_path}: a hot seat's start stages nothing ({staged})")
    map_path, gold = map_and_bonus(situation_path, sit, out)
    game = started(map_path, out / "run", seed=seed, sound=sound, gold=gold,
                   hot_seat={**hot_seat, "begin": False})
    try:
        heard = len(h3drive.sounds(game))
        game.clock("freeze")
        game.click(*h3adv.BEGIN, 0.0)
        game.move(*h3adv.PARK)
        # The load needs no clock time (the shell's recipes step it, `until`, to the same end):
        # wait for the start box in real time, then step 10 ms at a time should it not come.
        end, stepped = time.monotonic() + 60, 0

        def shown():
            try:
                return game.matches("turn_dialog", game.pixels())
            except h3drive.Unreadable:  # a display not dumped whole yet
                return False

        while not shown():
            if game.proc is not None and game.proc.poll() is not None:
                raise RuntimeError(f"the game exited ({game.proc.returncode}) before its start")
            if time.monotonic() > end:
                if stepped >= 2000:
                    raise TimeoutError("the hot seat's start box did not show")
                game.clock("step 10")
                stepped += 10
            time.sleep(0.2)
        mem = game_mem(game)
        mem.heard, mem.start_stepped = heard, stepped
        # The first human's selected hero is lifted off its tile under the cover (its start's
        # `hero_select`; E24 M5 T5 part three): the live part's heroes and the mouse-over's
        # facts hold it on its record's tile, as the start puts it back.
        mem.lifted_standing = True
        check_hot_seat(mem, sit, hot_seat)
    except BaseException:
        game.stop()
        raise
    return game, mem, sit, []


def stage(situation_path, out, seed=None, sound=False, sequence=False, hot_seat=None):
    """Shows one situation in the original, up to its moment (E24 M2 T1a1: `capture`'s and
    `sequence`'s common part): its map written to `out` (`map.h3m`), the game started on it, the
    heroes walked, the explored tiles written, the view set, the path shown, the facings and the
    boats' colours written; the clock still running. Returns the game (the caller stops it; a
    failure here stops it first), its memory, the situation and the facings written
    (`arrange`). With `seed` (E24 M4 T1b1) the new game starts from that seed (`started`). With
    `sequence` (E24 M4 T6) a sequence's situation (`check_situation`'s). With `hot_seat` (E24 M5
    T5, design §5.31: `names` and `duration`) a hot seat's new game (`started`, checked by
    `check_hot_seat`), staged on its first human's (Red's) turn as a single scenario's."""
    out.mkdir(parents=True, exist_ok=True)
    sit = tomllib.loads(situation_path.read_text())
    check_situation(situation_path, sit, sequence=sequence)
    map_path, gold = map_and_bonus(situation_path, sit, out)
    vx, vy, vz = sit["view"]
    hidden = sit.get("hidden", [])
    # `explored = "start"` (E24 M1 T5b2): the explored tiles as the new game left them, not written.
    start = sit.get("explored") == "start"
    if start and hidden:
        raise ValueError(f"{situation_path}: `hidden` with the start's explored tiles")
    # A map with an underground shows the level button enabled (E24 M3 T6b2): `adventure`'s wait.
    game = started(map_path, out / "run", shipped="map" in sit or "underground" in sit,
                   seed=seed, sound=sound, gold=gold, hot_seat=hot_seat)
    try:
        mem = game_mem(game)
        if hot_seat:
            check_hot_seat(mem, sit, hot_seat)
            # A timed turn (E24 M5 T5, for §5.32's clock): Red's timer started after its start
            # box, in real time; paused through the staging (no warning, no expiry: the poll and
            # the expiry test a pause, +0x10) and restarted at the sequence's 0 (`sequence`).
            if hot_seat.get("duration", h3adv.DURATION_UNLIMITED) != h3adv.DURATION_UNLIMITED:
                timer = mem.turn_timer()
                if not timer["start"] or timer["paused"]:
                    raise RuntimeError(f"the timed hot seat's timer at Red's start: {timer}")
                mem.write_turn_timer(paused=timer["start"])
        turn = arrange(game, mem, sit)
        lists(game, mem, sit)
        if not start:
            mem.write_explored(vz, hidden_test(hidden), mem.current_player())
            # E24 M3 T6b2: a situation's underground level explored whole (`hidden` is the
            # surface's).
            for z in range(mem.levels()):
                if z != vz:
                    mem.write_explored(z, lambda x, y: True, mem.current_player())
        set_view(game, mem, vx, vy, vz)
        show_path(game, mem, sit, (vx, vy, vz))
        # What choosing each hero and town shows (E24 M3 T6b1; design §4.13), when the situation
        # asks: each chosen in turn, then the staging's selection, lists and view again.
        if sit.get("choose"):
            choose_each(game, mem, (vx, vy, vz))
        # After the view moved: the selected hero is back on its tile (hero_on). The redraws
        # after this show the facings and the boats' colours.
        for x, y, facing in turn:
            mem.write_facing(x, y, 0, facing)
        for boat in sit.get("boats", []):
            if "colour" in boat:
                mem.write_boat_colour(*boat["at"], 0, boat["colour"])
        # The status window's (E24 M3 T5b2; design §4.9): the teams the kingdom's window reads,
        # then the kind asked, built by the next view draw.
        if "teams" in sit:
            mem.write_bytes(mem.game() + h3mem.TEAMS, bytes(sit["teams"]))
        # The visit marks a situation gives (E24 M3 T6a2a; design §4.11), for the hero selected
        # as staged: the hint reads them at each change of the tile under the pointer; since
        # T6a2b (§4.12) the selected hero's own and a mine's or a bank's guards too.
        for visit in sit.get("visits", []):
            # E24 M4 T2b1 (design §5.4): the words the load drew, written first.
            fields = {k: visit[k] for k in h3mem.WORD_FIELDS if k in visit}
            if fields:
                mem.write_fields(*visit["at"], fields)
            if set(visit) - {"at", *fields}:
                mem.write_visit(mem.current_player(), *visit["at"], visit.get("known", False),
                                visit.get("visited"), visit.get("hero"), visit.get("guards"),
                                visit.get("resource"))
        if "status" in sit:
            ask_status(mem, sit["status"], max(mem.map_due()) + STATUS_LONG)
            h3adv.wait_for(lambda: mem.status_shown() == sit["status"],
                           lambda: f"the status window's kind {sit['status']} built "
                                   f"({mem.status_shown()} shown)")
        # A still's pointer over the view (E24 M4 T3b2, design §5.11): the selected hero's cost
        # of its tile read first (`look_over_view`: the pathfinder stops at the tile looked at),
        # then the mouse moved there last, its hint and cursor shown.
        if "pointer" in sit:
            point = tuple(sit["pointer"])
            # Off the scroll zones, and where the original's tile (the screen's point by 32) is
            # the drawn one's (MCL-Q18: the last 8 pixel rows and columns of a drawn tile differ).
            if (not over_view(point) or in_scroll_zone(point)
                    or point[0] % 32 < 8 or point[1] % 32 < 8):
                raise ValueError(f"{situation_path}: the pointer {point} is not inside a drawn "
                                 "tile of the view off the scroll zones")
            look_over_view(game, mem, sit, [point])
            tile = (vx + point[0] // 32, vy + point[1] // 32)
            game.move(*point)
            h3adv.wait_for(lambda: mem.mouse_tile()[:2] == tile,
                           lambda: f"the mouse over the view's tile {tile}")
            time.sleep(0.5)
    except BaseException:
        game.stop()
        raise
    return game, mem, sit, turn


def choose_each(game, mem, view):
    """What choosing each of Red's heroes and towns shows (E24 M3 T6b1; design §4.13), kept as
    `mem.chosen` for `live_part`'s `[chosen]`: each one chosen from its list in turn (h3adv's
    `select` and `select_town`, which scroll the list as they need), its status window read once
    it is built (`status_toml`), a hero's path shown (its destination's, `make_hero_path`) and its
    tile; then the staging's selection chosen again, each list's first slot and the view set back
    as they were, the path checked to be the one shown before. The clock runs."""
    colour = mem.current_player()
    before = mem.kingdom(colour)
    path = mem.path_arrows()
    heroes = mem.player(colour)["heroes"]
    towns = mem.town_list(colour)
    chosen = {"heroes": [], "towns": []}
    for hero in heroes:
        record = mem.hero(hero)
        h3adv.select(game, mem, record["name"])
        # The window's own name item, not the selection (E24 M3 T7b2, F5-4: the selected hero
        # is set before the window is built, so a slow rebuild mixed two heroes' facts).
        h3adv.wait_for(lambda: mem.status_shown() == 3 and mem.status_name() == record["name"],
                       lambda: f"hero {hero}'s status window ({mem.status_shown()} shown, "
                               f"named {mem.status_name()!r})")
        chosen["heroes"].append({"tile": record["tile"], "status": status_toml(mem, colour),
                                 "path": mem.path_arrows()})
    for town in towns:
        h3adv.select_town(game, mem, town)
        name = mem.town_name(town)
        # As a hero's (F5-4): the town before showed kind 4 already.
        h3adv.wait_for(lambda: mem.status_shown() == 4 and mem.status_name() == name,
                       lambda: f"town {town}'s status window ({mem.status_shown()} shown, "
                               f"named {mem.status_name()!r})")
        chosen["towns"].append({"at": list(mem.town(town)["place"]),
                                "status": status_toml(mem, colour)})
    # The staging's selection again (a hero's makes its path again), then the lists' first slots
    # by their arrows and the view.
    kind, place = before["selected"]
    if kind == 1:
        h3adv.select(game, mem, mem.hero(heroes[place])["name"])
    elif kind == 2:
        h3adv.select_town(game, mem, towns[place])
    for list_index, (up, down) in enumerate([(h3adv.LIST_UP, h3adv.LIST_DOWN),
                                             (h3adv.TOWN_UP, h3adv.TOWN_DOWN)]):
        for _ in range(16):
            top = mem.kingdom(colour)["tops"][list_index]
            want = before["tops"][list_index]
            if top == want:
                break
            game.click(*(up if top > want else down), 0.4)
    game.move(*h3adv.PARK)
    set_view(game, mem, *view)
    after = mem.kingdom(colour)
    if after["selected"] != before["selected"] or after["tops"] != before["tops"]:
        raise RuntimeError(f"the staging's lists not set back: {after} after {before}")
    if sorted(mem.path_arrows()) != sorted(path):
        raise RuntimeError(f"the path {mem.path_arrows()} after choosing each, {path} before")
    mem.chosen = chosen


def chosen_toml(mem, heroes):
    """`mem.chosen` as `render --live`'s `[chosen]` table's lines (E24 M3 T6b1): each hero's
    index among the live part's `heroes` (rows [x, y, level, ...]), its status and its path; each
    town's place and status."""
    tiles = [h[:3] for h in heroes]
    rows = []
    for hero in mem.chosen["heroes"]:
        if hero["tile"] not in tiles:
            raise RuntimeError(f"a chosen hero on {hero['tile']} is not among the live part's")
        rows.append(f"{{ hero = {tiles.index(hero['tile'])}, status = {hero['status']}, "
                    f"path = {json.dumps(hero['path'])} }}")
    towns = [f"{{ at = {json.dumps(t['at'])}, status = {t['status']} }}"
             for t in mem.chosen["towns"]]
    return ("\n[chosen]\nheroes = [" + ", ".join(rows) + "]\ntowns = [" + ", ".join(towns)
            + "]\n")


def ask_status(mem, kind, end, rebuild=False):
    """Asks the status window for `kind` until the clock time `end` (E24 M3 T5b2; design §4.9),
    the selection's window read first unless a kind asked before read it (`mem.selection`, the
    live part's `selection`: what a timed kind's end builds again); with `rebuild` the window
    built afresh by the next view draw."""
    if not getattr(mem, "selection", None):
        mem.selection = status_toml(mem, mem.current_player())
    mem.ask_status(kind, end, rebuild)


def over_view(point):
    """Whether a point of the screen lies over the view's item (8, 8, 592 x 544)."""
    return 8 <= point[0] < 600 and 8 <= point[1] < 552


def in_scroll_zone(point):
    """Whether a point over the view lies in a scroll zone, within 16 pixels of the screen's
    left or top side (edge_scroll 0x419820; the right and bottom zones lie outside the view)."""
    return point[0] < 16 or point[1] < 16


def status_bar_text(mem):
    """The status bar's text (the adventure dialog's item 200, E24 M3 T6a1), None when empty."""
    return next((i["text"] for i in mem.dialog_items() if i["id"] == 200), None)


def look_over_view(game, mem, sit, points):
    """The selected hero's costs of the view's tiles under `points` (E24 M3 T6a1; design §4.10):
    the pointer moved over each in turn (`adventure_mouse_move` runs the pathfinder for the
    selected hero to the tile under it, `movement_calculations_mouse` 0x4194A0, which stops once
    that tile is reached: its node holds the cost the cursor's days read), each one's cost read
    (`Mem.node_cost`; one the run did not reach left out, as a tile the cursor finds no path to),
    kept as `mem.reach` for `live_part`; then the pointer over the kingdom overview's button and
    back to the parking (its item looked at again: the status bar's hint as before), the view's
    column and row forgotten (the manager's +0xEC and +0xF0 -1, as after a walk), so that a
    sequence's first move over the view looks at its tile. With `points` the clock is left
    stepped (its `step 0`), else as it was."""
    vx, vy, vz = sit["view"]
    reach = {}
    for x, y in points:
        tile = (vx + x // 32, vy + y // 32)
        # Past the map's edge (E24 L3: a popup's press there) no tile is looked at.
        if not all(0 <= v < sit["size"] for v in tile):
            continue
        game.move(x, y)
        h3adv.wait_for(lambda: mem.mouse_tile()[:2] == tile,
                       lambda: f"the mouse over the view's tile {tile}")
        game.clock("step 0", settle_reads=200)
        cost = mem.node_cost(*tile, vz)
        if cost is not None:
            reach[tile] = cost
    mem.reach = reach
    # Each looked at before the next (E24 M6 T9: a busy machine lost the second): the bar names
    # another item than right before the move. It may name the point's already: the minimap's hint
    # still standing where the stage ended before the game looked at the parking, or the parking's
    # come late, at the first point's (E24 L1: either order was met); so three seconds with no
    # other hint are an answer too.
    for point in ((690, 212), h3adv.PARK):
        shown = status_bar_text(mem)
        game.move(*point)
        if points:
            game.clock("step 0", settle_reads=500)
        try:
            h3adv.wait_for(lambda: status_bar_text(mem) != shown, "another hint", 3)
        except TimeoutError:
            pass
    manager = mem.u32(h3mem.ADVENTURE_MANAGER_POINTER)
    mem.write_u32(manager + 0xEC, 0xFFFFFFFF)
    mem.write_u32(manager + 0xF0, 0xFFFFFFFF)


def live_part(mem, sit, turn, k, k_rivers, kingdom=None):
    """The live part the screen shows right after a redraw at the frozen clock (the palette steps
    `k`, `k_rivers` read by `cycle_step`), as `render --live` takes it: `live.toml`'s lines. The
    redraw drew with the manager's +0x100 before it grew it (design §1.6): the screen shows the
    step before the one memory holds. The objects in the map's order: their anchors (the viewer
    checks them against its map's) and phases. Each object's template in memory: a random one's
    is the copy a new game made (design §2.7), whose DEF, class and subclass the viewer draws it
    as; a random dwelling's the dwelling's it became, a town's its picture by its buildings
    (§2.9). Each object's owner as the view finds it (T5b1). The viewer's explored tiles and the
    path shown (T5b2). The viewer's kingdom the panels show, move hero's and next hero's states as
    the original last set them and the mouse's point, where the cursor is drawn (M3 T2a); the
    kingdom as `kingdom` gives it when the panels show another than memory's (M3 T4b: a
    sequence's `points` written after the hero list was drawn); the status window shown (M3
    T5b1) and, when a kind was asked, the selection's window read before (M3 T5b2,
    `ask_status`). Checks the heroes and boats against what the situation staged."""
    objects, templates = mem.map_objects(), mem.map_templates()
    heroes, boats = mem.map_heroes(sit["view"][2])
    live = {"view": list(mem.view()) + [mem.view_level()], "cycles": k,
            "river_cycles": k_rivers,
            "frames": mem.frame_steps() - 1, "viewer": mem.current_player(),
            "anchors": [list(o[:3]) for o in objects],
            "phases": [o[4] for o in objects],
            "defs": json.dumps([templates[o[3]][0] for o in objects]),
            "classes": [list(templates[o[3]][1:]) for o in objects],
            "heroes": heroes, "boats": boats, "owners": mem.map_owners(),
            "explored": json.dumps(mem.explored_rows(mem.current_player())),
            "path": mem.path_arrows(),
            "kingdom": kingdom_toml(kingdom or mem.kingdom(mem.current_player())),
            "status": status_toml(mem, mem.current_player()),
            **({"selection": mem.selection} if getattr(mem, "selection", None) else {}),
            # The kingdom's window as memory would build it (E24 M3 T6b2, design §4.14): what a
            # click on the status window shows.
            "realm": "{ " + ", ".join(f"{key} = {value}" for key, value
                                      in {"kind": 2, **mem.realm(mem.current_player())}.items())
                     + " }",
            "buttons": mem.buttons(),
            "pointer": mem.cursor()[2:],
            "situation": json.dumps(situation_digest(sit))}
    check_staged(sit, turn, heroes, boats)
    # The game's facts the mouse-over reads (E24 M3 T6a1; design §4.10), a table of its own last.
    hover = mem.hover(mem.current_player(), ids_from("HOTRAITS.TXT", 2),
                      ids_from("TownName.txt", 0), sit["view"][2], getattr(mem, "reach", None))
    if sit.get("quest_checks"):  # E24 L9b: a quest object's visit's facts.
        hover["quest_checks"] = mem.quest_checks(mem.current_player(), hover["words"])
    # What choosing each hero and town shows (E24 M3 T6b1), a table before the last.
    chosen = chosen_toml(mem, heroes) if getattr(mem, "chosen", None) else ""
    return ("".join(f"{key} = {value}\n" for key, value in live.items()) + chosen
            + "\n[hover]\n"
            + "".join(f"{key} = {json.dumps(value)}\n" for key, value in hover.items()))


def kingdom_toml(kingdom):
    """`Mem.kingdom` as `render --live`'s `kingdom`, an inline TOML table (E24 M3 T2a)."""
    return "{ " + ", ".join(f"{key} = {value}" for key, value in kingdom.items()) + " }"


def ids_from(table, first):
    """A text table's first fields of its non-blank records from `first`, in order: the original
    ids' records as the catalogue's families count them (`h3_ui::text::keys`)."""
    return [r[0] for r in h3lod.table(table)[first:] if any(f.strip() for f in r)]


def status_toml(mem, colour, other=False):
    """`Mem.status` as `render --live`'s `status`, an inline TOML table (E24 M3 T5b1; design
    §4.8): a town's name as its record in `TownName.txt` (the catalogue's `town-name` family: the
    harness keeps numbers, never the text, ADR-0009); a hero's `own_name` 1 when its record's name
    is not its type's (a shipped map's hero: the viewer takes the map's). A town whose name the
    table lacks is the harness's failure unless the situation gives it (E24 M4 T3b1: then its
    text, the situation's own, never the original's), as is a kind the viewer does not draw yet (another player's turn, a message's: M4's), since the status
    window is compared. The date's and the kingdom's (M3 T5b2) as `Mem.status` gives them. With
    `other` (E24 M4 T1b1: a `[[turn]]` table's) another player's turn's too, kind 5 with its
    crest's, sand's and glass's frames (`Mem.other_turn`; the viewer draws it from T1b2)."""
    status = mem.status(colour)
    if status["kind"] not in STATUS_DRAWN and not (other and status["kind"] == h3mem.STATUS_OTHER):
        raise RuntimeError(f"the status window shows the kind {status['kind']}: not drawn yet")
    if status["kind"] == 3:
        name = mem.hero(status["hero"])["name"]
        status = {"kind": 3, "hero": status["hero"],
                  "own_name": int(ids_from("HOTRAITS.TXT", 2)[status["hero"]] != name),
                  **{k: v for k, v in status.items() if k not in ("kind", "hero")}}
    elif status["kind"] == 4:
        names = ids_from("TownName.txt", 0)
        if status["name"] in OWN_TOWN_NAMES:
            # A name the situation gives (E24 M4 T3b1), its own text.
            status["name"] = json.dumps(status["name"])
        elif status["name"] not in names:
            raise RuntimeError("a town's name is not in TownName.txt")
        else:
            status["name"] = names.index(status["name"])
    return "{ " + ", ".join(f"{key} = {value}" for key, value in status.items()) + " }"


def capture(situation_path, out, keep=False):
    """Shows one situation in the original: its screen (`still.xwd`, the array returned) and its
    live part (`live.toml`) in `out`."""
    game, mem, sit, turn = stage(situation_path, out)
    try:
        game.clock("step 100")
        now = game.clock("freeze")
        # The moment: the idle step redraws the view only once the clock reaches the frame
        # deadline (every 180 ms), the tick rotates the palettes once it reaches its time (every
        # 200 ms, polled from many sites), so memory can be a step ahead of the screen (E24 M1
        # T3b2). Stepped to the later of the two, the redraw's own opening tick rotates first:
        # the screen shows the palettes memory holds. A deadline the frozen clock already passed
        # is met at the main loop's next idle step (each then lies ahead of it again): wait for
        # that first, or the steps counted below hold an extra redraw (E24 M1 T4b saw it once).
        h3adv.wait_for(lambda: min(mem.map_due()) > now,
                       lambda: f"the deadlines past the frozen clock at {now} ({mem.map_due()})")
        tick, redraw = mem.map_due()
        steps = mem.frame_steps()
        now = game.clock(f"step {max(tick, redraw) - now}")
        # The clock's 20 reads can come before the main loop's idle step has run: wait for both.
        # A second redraw at the same time can come too (E24 M1 T4b: once in eleven, the redraw
        # due before the tick): the screen then shows the last, whose step memory holds as well.
        h3adv.wait_for(lambda: mem.frame_steps() > steps and mem.map_due()[0] > tick,
                       lambda: f"the redraw and the tick at {now} ({tick}, {redraw}; now "
                               f"{mem.map_due()}, {mem.frame_steps()} steps)")
        k, k_rivers = cycle_step(mem)
        cap = game.settled()
        game.dump(out / "still.xwd")
        # The file kept is the screen compared (E24 M1 T6b, the reviewer's R3-7).
        if not np.array_equal(h3drive.xwd565((out / "still.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
        if cycle_step(mem) != (k, k_rivers):
            raise RuntimeError("the palettes changed at the frozen clock")
        if k != k_rivers:
            print(f"{situation_path.stem}: the rivers' palettes a step behind the terrains' (a "
                  "tick between their loads, design §1.6)", file=sys.stderr, flush=True)
        (out / "live.toml").write_text("# The original's live part at the still (h3map.py "
                                       "still).\n" + live_part(mem, sit, turn, k, k_rivers))
    finally:
        if not keep:
            game.stop()
    return cap


def compare(situation_path, out, cap):
    """Ours drawn with the live part `capture` read, compared with its screen `cap`: the
    differing pixels, the compared ones and where the differing lie (text). The viewer's refusal
    of the live part raises `Refused`."""
    sit = tomllib.loads(situation_path.read_text())
    try:
        draw_ours(out / "map.h3m", sit, out / "live.toml", out / "ours.png")
    except RuntimeError as err:
        raise Refused(last_lines(err)) from err
    ours = h3cap.png565(out / "ours.png")
    mask = masked_for(cap.shape)
    n, where = h3cap.compare(cap, ours, mask, out / "diff.png")
    return n, int((~mask).sum()), where


# The recorded sequences (E24 M2 T1a1; the epic's M2 decision): their list, timelines and the live
# part each starts from.
SEQUENCES = CLIENTS / "map/sequences.toml"
TIMELINES = CLIENTS / "map/timelines"
OUT_FRAMES = CLIENTS / "out/map-frames"


def cycle_now(mem, tries=10):
    """The palette cycles' steps (the terrains', the rivers') at a settled clock (`cycle_step`
    without its waits: a step's 500 clock reads come after the tick's whole rotation); read again
    a few times if a read fits no step."""
    for _ in range(tries):
        fits = cycle_fits(mem)
        if all(fits):
            return tuple(min(ks) for ks in fits)
        time.sleep(0.01)
    raise RuntimeError(f"the palettes in memory are no steady rotation of the files' ({fits})")


def view_changed(before, after):
    """The box `[x0, y0, x1, y1]` (x1, y1 exclusive) of the pixels that differ between two
    screens outside the panels' mask (since E24 M3 T2a the whole screen but the panels' mask,
    `panel_rects`; None: none)."""
    keep = ~masked_for(before.shape)
    return h3drive.changed_box(np.where(keep, before, 0), np.where(keep, after, 0))


def map_timeline(states):
    """The changes over a sequence (E24 M2 T1a1), one line each, numbers only: `<ms> view <x>
    <y> <level>` (the view's top-left tile), `<ms> objects <n>` (the objects' frame steps memory
    holds, the manager's +0x100, counted from the sequence's 0), `<ms> cycles <terrains>
    <rivers>` (the palette steps memory holds, each kind's ticks counted from 0), since T1a2
    `<ms> cursor <type> <frame> <x> <y>` (the cursor's DEF type and frame and the point it is
    drawn at, `Mem.cursor`), since M3 T2a `<ms> buttons <move> <next>` (move hero's and next
    hero's states, 1 enabled: `Mem.buttons`), since M3 T4b `<ms> points <n>` (the selected hero's
    movement points, its record's +0x4D: `Mem.points`; none without one) and `<ms> screen
    <x0>,<y0>,<x1>,<y1>` (where the screen outside the panels' mask changed since the screen kept
    before: each such screen is kept; x1, y1 exclusive).
    The first state, at 0, gives the view, the objects, the cycles, the cursor, the buttons and
    the points; its screen is
    always kept, without a line. Since T1b the walk's lines, only where they change (at 0 they are
    the situation's: the selected hero standing on its tile, the offset 0, its path's arrows):
    `<ms> hero <x> <y> <level> <facing>` (the current player's selected hero, `Mem.selected`),
    `<ms> walk <group> <frame> <x> <y>` (the moving hero's group and the frame pass 9 draws next,
    the view's pixel offset: `Mem.walk`) and `<ms> arrows <x>,<y>,<level>,<arrow> ...` (the path's
    arrows left, `Mem.path_arrows`' order; nothing after `arrows` once none is left).
    Since E24 M4 T1a `<ms> date <month> <week> <day>` and `<ms> player <colour>` where they
    change; since T1b1 `<ms> other <crest> <sand> <glass>` (kind 5's frames, `Mem.other_turn`)
    where they change while kind 5 is shown, `<ms> other` once it is not. Since E24 M4 T2d3
    `<ms> book 1` where the spell book comes on top and `<ms> book 0` where it leaves (design
    §5.8; no screen is kept while it shows). Since E24 M4 T5a `<ms> battle <winner>` where a
    battle's screen first shows whole (0 the attacker won, 1 the defender, -1 neither): the battle
    played then takes none of the sequence's time, its next millisecond the result window's;
    from there until the map is the active manager again (the result window, the battle's fade
    out) no line (design §5.19). Since E24 M5 T5 (design §5.31) a hot seat's `<ms> shown <colour>`
    (the colour the screen is shown for, `shown_player`), `<ms> covered <0 or 1>` (the covered
    draw's flag) and `<ms> timer <started> <paused>` (the turn timer's start and pause set, 1 or 0)
    where they change; a single human's sequence has none of them. Since E24 M5 T5 part four
    (design §5.32), a hot seat's too, `<ms> warning <next>` in each millisecond the turn timer
    gave a warning (its last warning's time moved, its start not; `next` the time to the next
    one, its +0xC, 0 none) and `<ms> chat <n> <drawn> ...` where the screen chat changes: its `n`
    lines, oldest first, each by the millisecond of its first draw (-1 not drawn yet); their texts
    are the live part's `[[chat]]` tables."""
    lines, last = [], {}
    for state in states:
        t = state["t"]
        if "away" in state:
            continue  # a battle's span (E24 M4 T5a): the battle client's
        for key in ("view", "objects", "cycles", "cursor", "buttons", "points"):
            if key in state and last.get(key) != state[key]:
                lines.append(f"{t} {key} " + " ".join(map(str, state[key])))
                last[key] = state[key]
        for key in ("hero", "walk", "date", "player", "other", "book", "shown", "covered",
                    "timer", "chat"):
            if key not in state:
                continue
            if key in last and last[key] != state[key]:
                # No hero selected (E24 M3 T6b1: a town chosen): the line without numbers.
                lines.append(f"{t} {key} {' '.join(map(str, state[key]))}".rstrip())
            last[key] = state[key]
        if "warning" in state:
            lines.append(f"{t} warning {state['warning'][0]}")
        if "battle" in state:
            lines.append(f"{t} battle " + " ".join(map(str, state["battle"])))
        if "arrows" in last and last["arrows"] != state["arrows"]:
            lines.append(f"{t} arrows" + "".join(" " + ",".join(map(str, a))
                                                 for a in state["arrows"]))
        last["arrows"] = state["arrows"]
        if state.get("changed"):
            lines.append(f"{t} screen " + ",".join(map(str, state["changed"])))
    return lines


# A sequence's options (E24 M2 T1a2, design §3.4): written into the game's settings once its
# situation is staged (both are read where they act: the scroll speed at each scroll), with the
# values the original holds (the registry's, settings_read 0x50B7B0; its own check of them,
# 0x50B260, the ranges).
# T1b: `points`, the selected hero's movement points (its record's +0x4D, as if it had walked;
# `None` for the address: written by `Mem.write_points`), so that a walk stops on the way or a hero
# that boarded a boat (which takes the day's points) sails.
# E24 M4 T1a: `move_reminder`, Move Reminder's setting (1: End Turn asks while a hero can move;
# the harness's settings keep it off).
# E24 M4 T1b1: `computer_speed` (Computer Walk Speed, 2 to 5; the harness's settings keep 3, the
# first run's) and `blackout` (Blackout Computer, 0 or 1), a computer player's turn's options
# (design §5.2), each written alone (the system options set Blackout with speed 5).
# E24 M8 T6c: `quick_combat`, Quick Combat's setting (1: the human's battle hidden, its result
# window over the map; design-m8 §8.39's reference).
OPTIONS = {"scroll_speed": (h3mem.SCROLL_SPEED, range(0, 3)),
           "hero_speed": (h3mem.WALK_SPEED, range(1, 5)),
           "points": (None, range(0, 4000)),
           "move_reminder": (h3mem.MOVE_REMINDER, range(0, 2)),
           "computer_speed": (h3mem.COMPUTER_WALK_SPEED, range(2, 6)),
           "blackout": (h3mem.BLACKOUT_COMPUTER, range(0, 2)),
           "quick_combat": (h3mem.QUICK_COMBAT, range(0, 2))}
# A sequence's inputs (T1a2), each at a millisecond of the sequence: a key pressed or released
# (xdotool's names, X keysyms, `ctrl+` holding the Control key with it: `ctrl+Up` presses both,
# releases both) and the pointer moved to a point of the screen (800 x 600); since T1b a left
# click at a point (the pointer moved there, the button pressed and released: a tile clicked
# shows the selected hero's path to it, clicked again it walks).
# Since E24 M3 T6b1 the left button pressed and released apart (`press`, `release`: a panel's
# button held down between them). Since E24 M6 T5e (design-m6 §6.27) the right button's
# (`rpress`, `rrelease`: the pointer moved there, then the button's own message; a cast's target
# dialog closes at the press, cancelled).
INPUTS = ("keydown", "keyup", "pointer", "click", "press", "release", "rpress", "rrelease")
# The keys a sequence may press (M2 T6a, the reviewer's R3-7: xdotool only warns about a name it
# does not know and exits 0, so a typo recorded a sequence without its input): the eight
# direction keys, as `h3_map_view::sequence`'s DIRECTION_KEYS, with or without `ctrl+`; since
# E24 M3 T6b1 the panels' buttons' hotkeys (`h3_map_view::timeline::Hotkey`'s letters); since
# T6b3 Space (`space`: the selected hero chosen again, its tile visited); since E24 M4 T1a a
# message box's Enter and Escape (`Return`, `Escape`: its OK's and Cancel's hotkeys); since E24
# M4 T2c the digits 1 and 2 (the level-up dialog's left and right offers, design §5.5); since
# E24 M8 T5b2c4b the chat edit's (design-m8 §8.30): Tab opens it, F1 to F8 whisper, BackSpace and
# Delete edit, and the letters and digits typed (CHAT_LETTERS: lower case, as xdotool names them).
# The adventure manager's state (E24 M4 T5a, design §5.19): 1 while it is the active manager,
# 2 while manager_run 0x4B0C70 runs another (a battle) over it.
MANAGER_STATE = 0x34
DIRECTION_KEYS = ("Up", "Prior", "Right", "Next", "Down", "End", "Left", "Home")
HOTKEYS = ("k", "u", "q", "z", "w", "m", "c", "a", "o", "h", "e")
OTHER_KEYS = ("space", "Return", "Escape", "1", "2")
CHAT_KEYS = ("Tab", "BackSpace", "Delete", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8")
CHAT_LETTERS = tuple("abcdefghijklmnopqrstuvwxyz0123456789")


def force_rolls(game, name, value):
    """Every draw of the roll `name` returns `value` (E24 M4 T1a; README "Forced rolls"); fails
    when xdd.dll refused it."""
    command = f"rolls {name} {value}"
    before = (game.ack() or (0,) * h3drive.ACK_FIELDS)[6]
    game.clock(command)
    if game.ack(need=True)[6] > before:
        raise RuntimeError(f"xdd.dll refused `{command}`")


def turn_toml(mem, t):
    """A turn's start in a sequence (E24 M4 T1a, design §5), a `[[turn]]` table of the live part:
    its millisecond, the current player, its kingdom as the panels show it (`Mem.kingdom`), the
    status window shown, and the week's and the month's kinds and names (`Mem.calendar`: the
    week's message); since E24 M4 T1b1 the heroes and boats standing on the view's level as the
    live part's (`Mem.map_heroes`: a computer player's moves out of sight, or before, show there;
    the selected hero is lifted, the timeline's `hero` line's)."""
    player = mem.current_player()
    calendar = mem.calendar()
    heroes, boats = mem.map_heroes(mem.view_level())
    return (f"\n[[turn]]\nat = {t}\nplayer = {player}\n"
            f"kingdom = {kingdom_toml(mem.kingdom(player))}\n"
            f"status = {status_toml(mem, player, other=True)}\n"
            f"week = {calendar['week']}\nmonth = {calendar['month']}\n"
            f"heroes = {heroes}\nboats = {boats}\n")


def seat_toml(mem, t):
    """A hot seat's hand-over in a sequence (E24 M5 T5, design §5.31), a `[[seat]]` table of the
    live part (after the `[[turn]]` tables), in each millisecond the colour shown (`shown_player`
    0x69778C) changes: its millisecond, the colour `shown` and the `current` player, the humans
    the game began with, the shown colour's kingdom as memory holds it (`Mem.kingdom`) and its
    explored tiles (as the live part's `explored`): what its turn's start shows after the cover,
    none of it drawn under the cover."""
    shown = mem.shown_player()
    return (f"\n[[seat]]\nat = {t}\nshown = {shown}\ncurrent = {mem.current_player()}\n"
            f"humans = {mem.begin_humans()}\nkingdom = {kingdom_toml(mem.kingdom(shown))}\n"
            f"explored = {json.dumps(mem.explored_rows(shown))}\n")


def chat_added(before, after):
    """The lines the screen chat took between two of its states (E24 M5 T5 part four), each
    [text, system], oldest first: those after the longest end of `before` that `after` begins
    with (the chat loses its oldest lines from the front: an expiry, a 21st line)."""
    for k in range(len(before) + 1):
        if after[:len(before) - k] == before[k:]:
            return after[len(before) - k:]
    return after


def chat_toml(line, t, own=()):
    """A line the screen chat took in a sequence (E24 M5 T5 part four, design §5.32), a
    `[[chat]]` table of the live part (after the `[[seat]]` tables, among the boxes' in time):
    its millisecond, its text by its records (`labels`: the original's texts never kept) and
    `system` (1 a system line: a turn's warning, GENRLTXT 54 before it)."""
    text, system = line
    label, values = chat_label(text, own)
    return (f"\n[[chat]]\nat = {t}\ntext = {json.dumps(label)}\nvalues = {json.dumps(values)}\n"
            f"system = {system}\n")


def chat_label(text, own=()):
    """A chat line by its records (E24 M5 T5 part four): a system line is two records joined
    ("%s%s", GENRLTXT 54 and the warning: design §5.32), which `labels` alone would not find, so
    the first split whose head is one record and whose rest labels whole gives both; and the
    numbers the rest shows (the warning's seconds or minutes, as strings), which a label drops.
    Without such a split the line labelled whole, no numbers."""
    for k in range(1, len(text)):
        head = h3lod.label(text[:k], own)
        if not re.fullmatch(r"\[[A-Z][A-Z0-9]*:\d+\]", head):
            continue
        rest = h3lod.label(text[k:], own)
        if re.fullmatch(r"\[[A-Z][A-Z0-9]*:\d+(?:\+\d+)?\]", rest):
            return head + rest, re.findall(r"\d+(?:\.\d+)?", text[k:])
    return labels([text], own)[0], []


def own_texts(sit):
    """The texts a situation gives itself (its `text` and `message` strings, at any depth: a
    guard's question, an event's message), which a kept text names `[the map's text]`."""
    if isinstance(sit, dict):
        return [t for k, v in sit.items()
                for t in ([v] if k in ("text", "message") and isinstance(v, str)
                          else [w for w in v if w] if k == "texts"  # A quest's three (E24 L9b).
                          else own_texts(v))]
    if isinstance(sit, list):
        return [t for v in sit for t in own_texts(v)]
    return []


def labels(texts, own=()):
    """A box's texts as the records they were made of (`h3lod.label`; the labels task, ADR-0009:
    the original's texts never kept)."""
    return [h3lod.label(text, own) for text in texts]


def message_toml(box, t, own=()):
    """A message box opened in a sequence (E24 M4 T2a1, design §5.3), a `[[message]]` table of
    the live part (after the `[[turn]]` tables): its millisecond, its place (x, y, width,
    height), its texts (the text, then the pictures' captions), its pictures ([DEF, frame,
    caption]) and its buttons' ids, as memory holds them (`Mem.message_box`): what the box the
    viewer lays out from a find's facts is checked against (Part B: the engine's events). Since
    E24 M4 T2b1 (design §5.4) its `style`, the picture `chosen` (0x7809 or 0x780A in styles 7
    and 10, -1 none) and its `marks`, each button's and choice frame's [id, x, y, width, height,
    state]: a choice or a button enabled appends a table of its own. Since the labels task the
    texts and the captions by their records (`labels`, with the situation's `own` texts)."""
    pictures = [[*p[:2], *labels(p[2:], own)] for p in box["pictures"]]
    return (f"\n[[message]]\nat = {t}\nbox = {box['box']}\n"
            f"texts = {json.dumps(labels(box['texts'], own))}\n"
            f"pictures = {json.dumps(pictures)}\nbuttons = {box['buttons']}\n"
            f"style = {box['style']}\nchosen = {box['chosen']}\nmarks = {box['marks']}\n")


def level_up_toml(box, t, own=()):
    """The level-up dialog opened in a sequence (E24 M4 T2c, design §5.5), a `[[level_up]]`
    table of the live part beside the `[[message]]` tables: its millisecond, the `hero` (the
    selected one; since E24 M5 T6c another player's winner of a battle, `level_up_of`) and its
    new `level`, its place, its texts and pictures in item order, the
    picture arguments it keeps (`offers`: the left and the right secskill.def frame, -1 none),
    the offer `chosen` (0x7DA, 0x7DB, 0 none) and its `marks`, the two frames' and the OK's [id,
    x, y, width, height, state] (`Mem.level_up_box`): a choice or the OK's state changed appends
    a table of its own. The viewer takes a level-up's facts from it (the hero, the level, the
    primary skill and the offers: the original's draws), as Part B takes them from the engine's
    `LevelUpView`. Since the labels task the texts by their records (`labels`)."""
    return (f"\n[[level_up]]\nat = {t}\nhero = {box['hero']}\nlevel = {box['level']}\n"
            f"box = {box['box']}\ntexts = {json.dumps(labels(box['texts'], own))}\n"
            f"pictures = {json.dumps(box['pictures'])}\noffers = {box['offers']}\n"
            f"chosen = {box['chosen']}\nmarks = {box['marks']}\n")


def level_up_of(mem, won=None):
    """The level-up dialog on top (`Mem.level_up_box`), its `hero` and `level` the leveller's
    (E24 M5 T6c, design §5.34; TRAPS "A level-up in another player's turn names the wrong
    hero"): the box takes the current player's selected hero (the dialog keeps none), so after
    a battle the sequence played and a hero of another player's won (`won`, its index in the
    game's heroes: a defender's in a computer's turn) the dialog is that hero's, with its record's
    level (+0x55, already the new one). Provisional: read from the battle, not from the dialog
    (no address of the dialog's own hero is known; the portrait PCX it shows names the same
    hero), and only a defender's win can level another player's hero in a turn."""
    box = mem.level_up_box()
    if box is None or won is None:
        return box
    hero = mem.hero(won)
    if hero["owner"] == mem.current_player():
        return box
    return {**box, "hero": won, "level": hero["hero_level"]}


def found_toml(found, t, own=()):
    """The status window of a resource found built in a sequence (kind 6; E24 M4 T2a1, design
    §5.3), a `[[found]]` table of the live part: its millisecond, the resource, the amount and
    the text (`Mem.found`; since the labels task by its records, `h3lod.label`)."""
    return (f"\n[[found]]\nat = {t}\nresource = {found['resource']}\n"
            f"amount = {found['amount']}\ntext = {json.dumps(h3lod.label(found['text'], own))}\n")


# The records of a monster's answers under Visions (GENRLTXT, `monster_quick_view_create` 0x52FB90),
# by the answer's number.
POPUP_ANSWERS = {"246": 0, "247": 1, "244": 2, "245": 3}


def quick_view_toml(mem, popup, index):
    """A town's or a map garrison's popup (E24 L3, design-last §9.31) as `popup_toml` writes it, of
    the game's town or garrison `index`: a `town`'s `window` (`status_toml`'s keys; below the level 3
    no silo and no income), its `picture`'s frame, its `level` and the colour of its background (its
    owner's, a neutral town's the viewer's); a `garrison`'s `army` packed and its `level`."""
    if popup["of"] == "garrison":
        army = [s for s in mem.garrisons()[index]["army"] if s[0] >= 0]
        return f"garrison = {{ army = {army}, level = {popup['level']} }}\n"
    town = mem.town_record(index)
    names = ids_from("TownName.txt", 0)
    name = mem.c_string(mem.u32(town["at"] + h3mem.TOWN_NAME), 64)
    if name in OWN_TOWN_NAMES:
        name = json.dumps(name)
    elif name in names:
        name = names.index(name)
    else:
        raise RuntimeError("a town's name is not in TownName.txt")
    hero = town["garrison_hero"]
    army = [list(s) for s in (mem.hero(hero)["slots"] if hero >= 0 else town["army"])]
    whole = popup["level"] == 3
    income = next((int(text) for i, text in zip(popup["ids"], popup["labels"])
                   if i == h3mem.STATUS_INCOME), 0) if whole else 0
    owner = town["owner"] if town["owner"] >= 0 else mem.shown_player()
    return (f"town = {{ window = {{ kind = 4, name = {name}, buildings = {town['built']}, "
            f"garrison = {int(hero >= 0)}, army = {army}, "
            f"silo = {popup['silo'] if whole else []}, income = {income} }}, "
            f"picture = {popup['picture']}, level = {popup['level']}, owner = {owner} }}\n")


def held_text_toml(text, level, picture=None):
    """A right press's text (style 4, E24 L3) as `popup_toml` writes it: `text`, whether GENRLTXT
    331 (the ground can be dug) stands in it; over a level-up's dialog (`level`) the offer it
    describes, `skill = [skill, level]`, SSTRAITS.TXT's row and column; over a message box the
    `picture` it tells of, its type and subtype."""
    if picture is not None:
        return f"picture = [{picture[0]}, {picture[1]}]\n"
    if level:
        for row, fields in enumerate(h3lod.table("SSTRAITS.TXT")):
            for column in (1, 2, 3):
                if len(fields) > column and fields[column] == text:
                    return f"skill = [{row - 2}, {column}]\n"
        raise RuntimeError("a level-up's description is no secondary skill's")
    dug = h3lod.table("GENRLTXT.TXT")[331][0] in text
    return f"text = {{ diggable = {'true' if dug else 'false'} }}\n"


def popup_toml(mem, popup, t, pointer=None):
    """A popup a right press on the map holds (E24 M6 T9, design-m6 §6.58), a `[[popup]]` table of the
    live part: its millisecond, the view's `cell` under the mouse and what it was built of, as memory
    holds it: a `monster`'s creature and count (its tile's word) and, under the selected hero's
    Visions, its `answer` ([0 it would flee, 1 fight, 2 join, 3 join for gold, the price]: the second
    line's record); a `hero`'s `window` (`Mem.status`'s keys; its army the popup's stacks in their
    order, each with its count, 0 where its Disguise hides it), its `portrait`, `mana`, the `level` it
    shows at (2 with its primary skills) and its `owner`. The viewer lays the popup out from them and
    its pixels are compared."""
    column, row = popup["cell"]
    (x, y), level = mem.view(), mem.view_level()
    out = f"\n[[popup]]\nat = {t}\ncell = [{column}, {row}]\n"
    if pointer is not None:
        out += f"point = [{pointer[0]}, {pointer[1]}]\n"
    if popup["of"] == "text":
        return out + held_text_toml(popup["texts"][0], popup["level"], popup["picture"])
    # Over a list's row (E24 L3) the row's hero or town, else the pressed tile's.
    listed = None if pointer is None or pointer[0] < 608 else (pointer[1] - 212) // 32
    tops = [0, 0] if listed is None else mem.kingdom(mem.shown_player())["tops"]
    if popup["of"] in ("town", "garrison"):
        index = (mem.town_list(mem.shown_player())[tops[1] + listed]
                 if listed is not None else mem.tile_word(x + column, y + row, level)["word"])
        return out + quick_view_toml(mem, popup, index)
    if listed is not None:
        heroes = mem.hero_list(mem.shown_player())
        found = {"hero": heroes[tops[0] + listed]}
    else:
        found = mem.tile_word(x + column, y + row, level)
    if popup["of"] == "monster":
        out += f"monster = [{found['subclass']}, {found['word'] & 0xFFF}]\n"
        if len(popup["texts"]) > 1:
            text = popup["texts"][1]
            record = re.search(r"GENRLTXT:(\d+)", h3lod.label(text))
            if record is None or record[1] not in POPUP_ANSWERS:
                raise RuntimeError(f"a monster's answer is no record of its own: {h3lod.label(text)}")
            answer = POPUP_ANSWERS[record[1]]
            price = int("".join(re.findall(r"\d", text)) or 0) if answer == 3 else 0
            out += f"answer = [{answer}, {price}]\n"
        return out
    index = found["hero"] if "hero" in found else mem.selected()[0]
    hero = mem.hero(index)
    record = mem.hero_record(index)
    whole = h3mem.POPUP_SKILL in popup["ids"]
    counts = [n for c, n in hero["slots"] if c >= 0]
    if mem.i32(record + h3mem.DISGUISE_LEVEL) >= 2:
        counts = [0] * len(counts)
    army = [list(s) for s in zip(popup["stacks"], counts, strict=True)]
    army += [[-1, 0]] * (len(hero["slots"]) - len(army))
    frames = popup["bonuses"] if whole else [0, 0]
    own = int(ids_from("HOTRAITS.TXT", 2)[index] != hero["name"])
    mana, = struct.unpack("<h", mem.read(record + h3mem.SPELL_POINTS, 2))
    return out + (f"hero = {{ window = {{ kind = 3, hero = {index}, own_name = {own}, "
                  f"skills = {hero['primary']}, morale = {frames[0]}, luck = {frames[1]}, "
                  f"army = {army} }}, "
                  f"portrait = {mem.read(record + h3mem.HERO_PORTRAIT, 1)[0]}, mana = {mana}, "
                  f"level = {2 if whole else 1}, owner = {hero['owner']} }}\n")


def cast_toml(mem, casting, t):
    """A cast through the spell book in a sequence (E24 M4 T2d3, design §5.8), a `[[cast]]` table
    of the live part: `at` the millisecond the book left, the `spell` it answered (0 to 69, 0x7801
    closed), `spent` the millisecond the hero's mana changed (-1: not before the sequence's end),
    the hero's `mana` then, and the `boats` the cast moved or made since the book opened, each
    `[from x, y, level, to x, y, level, type, facing]` by its record (from -1, -1, -1 for a record
    not in use before). Since E24 M6 T5d1 (design-m6 §6.23) `told`, the GENRLTXT record of the
    first message box shown from the book's close on (`told_record`; -1 none). Since E24 M6
    T5d2b1 (design-m6 §6.25: Town Portal's landing) `to`, the selected hero's tile then (-1, -1,
    -1 without one), and `revealed`, the tiles the current player explored since the book opened
    ([x, y, level] each, by level, row and column). Since E24 M6 T5e (design-m6 §6.27: Scuttle
    Boat) `scuttled`, the boats in use as the book opened and no longer ([x, y, level] each); since
    T5e part B (design-m6 §6.28) `gate`, Town Portal's town list from Advanced as it opened
    (`gate_towns`; absent: none opened)."""
    before = {b["index"]: b for b in casting["boats"]}
    boats = []
    for b in mem.boats():
        was = before.get(b["index"])
        if not b["used"] or (was is not None and was["used"] and was["tile"] == b["tile"]):
            continue
        start = was["tile"] if was is not None and was["used"] else [-1, -1, -1]
        boats.append([*start, *b["tile"], b["type"], b["facing"]])
    # E24 M6 T5e (design-m6 §6.27): Scuttle Boat's boat, in use as the book opened and no more.
    used = {b["index"] for b in mem.boats() if b["used"]}
    scuttled = [b["tile"] for b in casting["boats"] if b["used"] and b["index"] not in used]
    hero = casting["hero"]
    to = mem.selected()[1][:3] or [-1, -1, -1]
    return (f"\n[[cast]]\nat = {casting['at']}\nspell = {casting['spell']}\n"
            f"spent = {-1 if t is None else t}\n"
            f"mana = {mem.mana(hero) if hero >= 0 else 0}\nboats = {json.dumps(boats)}\n"
            f"told = {casting.get('told', -1)}\nto = {json.dumps(to)}\n"
            f"revealed = {json.dumps(newly_explored(casting.get('explored'), explored_now(mem)))}\n"
            f"scuttled = {json.dumps(scuttled)}\n"
            + (f"gate = {json.dumps(casting['gate'])}\n" if "gate" in casting else ""))


def gate_towns(mem, towns):
    """The towns of Town Portal's list (`Mem.town_gate`'s game town indices, in its order; E24 M6
    T5e part B, design-m6 §6.28), each `[x, y, level, name]`: its entrance and its name as its
    record in `TownName.txt` (the catalogue's `town-name` family), or as the situation's own text
    (OWN_TOWN_NAMES, never the original's); a name the table lacks otherwise is the harness's
    failure, as `status_toml`'s."""
    names = ids_from("TownName.txt", 0)
    listed = []
    for index in towns:
        name = mem.town_name(index)
        if name not in OWN_TOWN_NAMES:
            if name not in names:
                raise RuntimeError("a listed town's name is not in TownName.txt")
            name = names.index(name)
        listed.append([*mem.town(index)["place"], name])
    return listed


def leapt(was, now):
    """Whether the selected hero stands elsewhere at once: `was` and `now` its index and tile a
    millisecond apart (`Mem.selected`), more than a step away or on the other level (E24 L1)."""
    (index, here), (after, there) = was, now
    return bool(index == after and here and there
                and (here[2] != there[2] or max(abs(a - b) for a, b in zip(here[:2], there)) > 1))


def leap_toml(mem, to, explored, t):
    """A teleporter's jump of the selected hero in a sequence (E24 L1, design-last §9.17), the
    `[[leap]]` table of the live part: `at` the millisecond it stands on its exit `to`, `revealed`
    the tiles explored since the sequence's 0 (`explored`), as a cast's, its `army` there ([type,
    count] a slot, -1 none: a Whirlpool's losses)."""
    army = struct.unpack("<14i", mem.read(
        mem.game() + h3mem.HEROES + h3mem.HERO_SIZE * mem.selected()[0] + h3mem.ARMY, 56))
    army = [list(slot) for slot in zip(army[:7], army[7:])]
    return (f"\n[[leap]]\nat = {t}\nto = {json.dumps(to[:3])}\narmy = {json.dumps(army)}\n"
            f"revealed = {json.dumps(newly_explored(explored, explored_now(mem)))}\n")


def freed_toml(mem, known, t):
    """The hero a Prison's visit put on the map in a sequence (E24 L1, design-last §9.16), the
    `[[freed]]` table of the live part, written in the millisecond the player's list holds one more
    than the `known` (their indexes): `at`, its row among the live part's `heroes` (`hero`), its
    `id`, whether its name is its own (`own_name`) and the `kingdom` with it."""
    colour = mem.current_player()
    came = [h for h in mem.heroes() if h["owner"] == colour and h["index"] not in known]
    if len(came) != 1:
        raise RuntimeError(f"{len(came)} heroes come at {t}, not the prisoner alone")
    hero = came[0]
    rows = [r for r in mem.map_heroes(hero["tile"][2])[0] if r[:3] == hero["tile"]]
    own = int(ids_from("HOTRAITS.TXT", 2)[hero["index"]] != hero["name"])
    return (f"\n[[freed]]\nat = {t}\nhero = {json.dumps(rows[0])}\nid = {hero['index']}\n"
            f"own_name = {own}\nkingdom = {kingdom_toml(mem.kingdom(colour))}\n")


def explored_now(mem):
    """The current player's explored bits of every tile (`Mem.explored_rows`: a row's string per
    row of each level in turn) for a cast's `revealed` (E24 M6 T5d2b1)."""
    return mem.explored_rows(mem.current_player())


def newly_explored(before, after):
    """The tiles explored in `after` and not in `before` (`explored_now`'s rows; none without
    `before`), [x, y, level] each by level, row and column (E24 M6 T5d2b1)."""
    if before is None:
        return []
    side = len(after[0]) if after else 0
    return [[x, k % side, k // side] for k, (was, now) in enumerate(zip(before, after))
            for x, (a, b) in enumerate(zip(was, now)) if a == "0" and b == "1"]


def clicked_spell(given, spells):
    """The spell of the book's place a `click` among `given` (a millisecond's inputs) fell on
    (E24 M6 T5d1: `h3drive.book_place`'s centres, 78 x 65 each), from `spells`, the open book's
    twelve (`Mem.book_spells` while it showed); -1 for none."""
    for kind, value in given:
        if kind != "click" or not spells:
            continue
        for k, spell in enumerate(spells):
            cx, cy = h3drive.book_place(k)
            if abs(value[0] - cx) <= 39 and abs(value[1] - cy) <= 32:
                return spell
    return -1


def told_record(box, own=()):
    """The GENRLTXT record of a box a cast shows (E24 M6 T5d1, design-m6 §6.23: the `[[cast]]`
    table's `told`), by its text's label (`h3lod.label`: `[GENRLTXT:<n>]`, the hero's name in
    334 and 337 a conversion of it); -2 for a text of another kind."""
    text = labels(box["texts"][:1], own)[0] if box["texts"] else ""
    m = re.fullmatch(r"\[GENRLTXT:(\d+)\]", text)
    return int(m.group(1)) if m else -2


def known_key(name):
    """Whether `name` is a key a sequence may press: a direction key, `ctrl+` before it or not,
    a hotkey's letter, or one of OTHER_KEYS (Space, a message box's Return and Escape, the
    level-up's offers 1 and 2); since E24 M8 T5b2c4b the chat's (CHAT_KEYS, CHAT_LETTERS)."""
    return (name.removeprefix("ctrl+") in DIRECTION_KEYS or name in HOTKEYS
            or name in OTHER_KEYS or name in CHAT_KEYS or name in CHAT_LETTERS)


def sequence_inputs(entry):
    """A sequence's options and inputs, checked (T1a2): the options among `OPTIONS` in their
    ranges; each input one of `INPUTS` at a millisecond from 1 to `ms` (0 is the still the frame
    check compares), in order of time, a key released only once pressed, the button likewise (no
    press or click while it is held: E24 M3 T7b2, F5-7), a pointer inside the screen. Returns the options [(address, value)] and the inputs by time {t: [(kind, value)]}."""
    # `script` (E24 M4 T4a1, design §5.12): a scripted game's engine commands, the viewer's (a
    # string per command as `h3 adventure run --script` reads them).
    unknown = set(entry) - {"id", "situation", "ms", "why", "inputs", "status", "rolls",
                            "seed", "sound", "script", "engine_seed", "battle", "hot_seat",
                             "duration", "start", "drawn", "offers", "stepped", "drew",
                             "battle_seed", *OPTIONS}
    battle_plans(entry)
    battle_seed(entry)
    hot_seat_of(entry)
    script = entry.get("script", [])
    if not (isinstance(script, list) and all(isinstance(c, str) and c.strip() for c in script)):
        raise ValueError(f"{entry['id']}: `script` is a list of engine commands: {script!r}")
    # `engine_seed` (E24 M4 T4b1): the engine's seed of a scripted game (`h3 adventure run
    # --seed`), one whose draws are the original's under `seed`; 1 (the engine's) without it.
    engine_seed = entry.get("engine_seed", 1)
    if (not isinstance(engine_seed, int) or isinstance(engine_seed, bool) or engine_seed < 0
            or "engine_seed" in entry and not script):
        raise ValueError(f"{entry['id']}: `engine_seed` is a whole number of a scripted "
                         f"sequence: {engine_seed!r}")
    if unknown:
        raise ValueError(f"{entry['id']}: unknown keys {sorted(unknown)}")
    # The rolls a sequence forces (E24 M4 T1a: the week's and the month's), every draw of each
    # (`rolls <name> <value>`, README "Forced rolls").
    for name, value in entry.get("rolls", {}).items():
        if name not in h3drive.ROLLS or not isinstance(value, int) or isinstance(value, bool):
            raise ValueError(f"{entry['id']}: the roll `{name} = {value!r}`: a roll of "
                             f"h3drive.ROLLS and a whole number")
    # The engine's offers in Red's tavern (E24 M6 T9, design-m6 §6.59: a map Tavern's hire).
    if not isinstance(entry.get("offers", False), bool):
        raise ValueError(f"{entry['id']}: `offers` is true or false: {entry['offers']!r}")
    # The points a step left before its visit took them in the same millisecond (E24 M8, MCL-Q92
    # (a)): the viewer's, which memory read once a millisecond never shows.
    stepped = entry.get("stepped", [1, 0])
    if not (isinstance(stepped, list) and len(stepped) == 2
            and all(isinstance(n, int) and not isinstance(n, bool) and n >= 0 for n in stepped)):
        raise ValueError(f"{entry['id']}: `stepped` is [ms, points]: {stepped!r}")
    # What the original's generator drew, for the viewer alone (E24 L9b): a pickup's sound among the
    # seven, an empty Seer's Hut's message among the three.
    drew = entry.get("drew", {})
    if not (isinstance(drew, dict) and set(drew) <= {"pickup", "empty"}
            and all(isinstance(n, int) and not isinstance(n, bool) and 0 <= n < most
                    for n, most in ((drew.get("pickup", 0), 7), (drew.get("empty", 0), 3)))):
        raise ValueError(f"{entry['id']}: `drew` is {{ pickup = 0 to 6, empty = 0 to 2 }}: {drew!r}")
    # The status window's kind asked at 0 and its end (E24 M3 T5b2; design §4.9).
    if "status" in entry:
        status = entry["status"]
        if not (len(status) == 2 and status[0] in (1, 2) and 1 <= status[1] <= 600_000):
            raise ValueError(f"{entry['id']}: `status` is [1 or 2, an end from 1 to 600000 ms]: "
                             f"{status}")
    options = []
    for name, (address, values) in OPTIONS.items():
        if name in entry:
            if entry[name] not in values:
                raise ValueError(f"{entry['id']}: `{name}` {entry[name]} not in {values}")
            options.append((address, entry[name]))
    inputs, down, held, right, last = {}, set(), False, False, 1
    for i in entry.get("inputs", []):
        kinds = [k for k in INPUTS if k in i]
        if len(kinds) != 1 or set(i) != {"at", kinds[0]}:
            raise ValueError(f"{entry['id']}: an input is `at` and one of {INPUTS}: {i}")
        kind, value, t = kinds[0], i[kinds[0]], i["at"]
        if kind in ("keydown", "keyup") and not known_key(value):
            raise ValueError(f"{entry['id']}: the key `{value}` at {t}: not one of {DIRECTION_KEYS} "
                             f"(with `ctrl+` or not), {HOTKEYS}, {OTHER_KEYS}, {CHAT_KEYS} or a letter or digit")
        if not last <= t <= entry["ms"]:
            raise ValueError(f"{entry['id']}: an input at {t}: out of order or outside 1 to "
                             f"{entry['ms']}")
        if kind == "release" and not held:
            raise ValueError(f"{entry['id']}: the button released at {t}, never pressed")
        if kind in ("press", "click") and held:
            raise ValueError(f"{entry['id']}: the button pressed at {t} while it is held")
        if kind in ("press", "release"):
            held = kind == "press"
        if kind == "rrelease" and not right:
            raise ValueError(f"{entry['id']}: the right button released at {t}, never pressed")
        if kind == "rpress" and right:
            raise ValueError(f"{entry['id']}: the right button pressed at {t} while it is held")
        if kind in ("rpress", "rrelease"):
            right = kind == "rpress"
        if kind == "keydown":
            down.add(value)
        elif kind == "keyup":
            if value not in down:
                raise ValueError(f"{entry['id']}: `{value}` released at {t}, never pressed")
            down.discard(value)
        elif not (len(value) == 2 and 0 <= value[0] < h3drive.WIDTH
                  and 0 <= value[1] < h3drive.HEIGHT):
            raise ValueError(f"{entry['id']}: the {kind} at {value}: off the screen")
        inputs.setdefault(t, []).append((kind, value))
        last = t
    return options, inputs


# A hot seat's names (E24 M5 T5): typed into the hot-seat dialog's fields by xdotool, so letters
# and digits only, as the dialog takes them (at most its field's 15 characters, read nowhere: a
# name the harness keeps short).
HOT_SEAT_NAME = re.compile(r"[A-Za-z0-9]{1,12}")


def hot_seat_of(entry):
    """A sequence's hot seat (E24 M5 T5, design §5.31), None without one: `hot_seat`, the humans'
    names from Red on (two to eight: the hot-seat dialog takes no fewer; the situation's other
    colours with a hero the computers), `duration` the turn's (turndur.txt's record 0 to 10, 10
    Unlimited: the new game's default) and `start` (true: the sequence's 0 is the first human's
    cover at the game's start, `stage_start`, not its staged turn). Returns `started`'s table."""
    names = entry.get("hot_seat")
    if names is None:
        if "duration" in entry or "start" in entry:
            raise ValueError(f"{entry['id']}: `duration` or `start` without a `hot_seat`")
        return None
    if not (isinstance(names, list) and 2 <= len(names) <= 8
            and all(isinstance(n, str) and HOT_SEAT_NAME.fullmatch(n) for n in names)):
        raise ValueError(f"{entry['id']}: `hot_seat` is two to eight names of letters and "
                         f"digits: {names!r}")
    duration = entry.get("duration", h3adv.DURATION_UNLIMITED)
    if (not isinstance(duration, int) or isinstance(duration, bool)
            or duration not in range(h3adv.DURATION_UNLIMITED + 1)):
        raise ValueError(f"{entry['id']}: `duration` is turndur.txt's record, 0 to "
                         f"{h3adv.DURATION_UNLIMITED}: {duration!r}")
    start = entry.get("start", False)
    if not isinstance(start, bool):
        raise ValueError(f"{entry['id']}: `start` is true or false, not {start!r}")
    if start and (entry.get("status") or entry.get("script") or entry.get("battle")):
        raise ValueError(f"{entry['id']}: a hot seat's `start` asks no status window, script or "
                         "battle")
    return {"names": names, "duration": duration, "start": start}


def battle_plans(entry):
    """A sequence's battles (E24 M4 T5a, design §5.19): `battle`, one plan of `h3adv.fight` (
    "auto", "retreat", a table) or a list of them, one per battle in the order they open; none
    without it. `fight` checks each plan's words when its battle opens."""
    plans = entry.get("battle", [])
    plans = plans if isinstance(plans, list) else [plans]
    if not plans and "battle" in entry or not all(isinstance(p, (str, dict)) for p in plans):
        raise ValueError(f"{entry['id']}: `battle` is a battle plan or a list of them: "
                         f"{entry['battle']!r}")
    return plans


def battle_seed(entry):
    """The seed the generator takes again at each battle's result window (E24 L4, `battle_seed`:
    the clock frozen there), so that what is drawn after the battle (a level-up's offers) is the
    same however many draws the battle took; None without it. It asks a `battle`."""
    seed = entry.get("battle_seed")
    if seed is not None and (not isinstance(seed, int) or isinstance(seed, bool) or seed < 0
                             or not entry.get("battle")):
        raise ValueError(f"{entry['id']}: `battle_seed` is a whole number of a sequence with a "
                         f"`battle`: {seed!r}")
    return seed


def battle_toml(record, t):
    """A battle the sequence played (E24 M4 T5a, design §5.19), numbers only: the millisecond its
    screen first showed whole (`at`), its winning side (0 the attacker, 1 the defender, -1 none),
    the side that retreated or surrendered (-1 none) and the stacks at its start and its end
    (`[side, creature, count, hex]` each, `h3adv.stacks`)."""
    side = lambda s: -1 if s is None else s  # noqa: E731
    rows = lambda stacks: "[" + ", ".join(  # noqa: E731
        "[" + ", ".join(map(str, s)) + "]" for s in stacks) + "]"
    return (f"\n[[battle]]\nat = {t}\nwinner = {record['winner']}\n"
            f"retreated = {side(record['retreated'])}\n"
            f"surrendered = {side(record['surrendered'])}\n"
            f"start = {rows(record['start'])}\nend = {rows(record['end'])}\n")


def give_input(game, kind, value):
    """One input to the original (T1a2): xdotool's `keydown`, `keyup` or `mousemove`; since T1b
    a click (`mousemove`, then the left button's `click`, no wait between: the clock stands)."""
    if kind == "pointer":
        game.move(*value)
    elif kind == "click":
        game.move(*value)
        h3drive.run("xdotool", "click", "1")
    elif kind in ("press", "release"):
        # E24 M3 T6b1: the move, then the button's own message.
        game.move(*value)
        h3drive.run("xdotool", "mousedown" if kind == "press" else "mouseup", "1")
    elif kind in ("rpress", "rrelease"):
        # E24 M6 T5e: the right button's likewise.
        game.move(*value)
        h3drive.run("xdotool", "mousedown" if kind == "rpress" else "mouseup", "3")
    else:
        h3drive.run("xdotool", kind, value)


def sequence(entry, out, sparse=False):
    """One sequence in the original (E24 M2 T1a1): its situation staged as `still` stages it, the
    clock frozen once both the palette tick and the view's redraw lie ahead of it; then the
    sequence's 0 set to the next millisecond: the tick's and the redraw's next times written
    there, and the mouse poll's (the harness's own timers, as E17's `align_mouse_poll`: the
    original's phase between them is the map's load's real time, so a run starts like every
    other; the scroll's last time is the clock's while the pointer is parked). Its options (T1a2: the speeds; T1b: the selected hero's
    points) are written before. Then `ms` + 1 steps of 1 ms (0 to `ms`), each followed by the
    inputs at that millisecond (T1a2; the game then reads the frozen clock 500 times more: it
    handles them at that time)
    and the state memory holds and the screen: every screen whose view (outside the panels)
    changed is kept
    (`<out>/frames/t<ms>.npz`, local), its state in `<out>/frames.jsonl` (every step's in
    `states.jsonl`, with the tick's and the redraw's next times, `due`). Writes the timeline
    (`<out>/timeline.txt`, `map_timeline`), the live part the screen shows at 0
    (`<out>/live.toml`, `live_part`) and the viewer's frame at 0 drawn with it against the
    original's (`<out>/ours.png`, `diff.png`); returns the states and that frame's differing
    pixels. With `sparse` (E24 M5 T5 part four, `frames --sparse`: the clock's long idle
    sequences) the screen is dumped only in a millisecond whose state read from memory differs
    from the one before (any of its values, the due times among them, the box or the level-up
    dialog on top, the status window's kind) and in an input's millisecond and the one after it:
    the same screens kept at the same times, the steps several times faster."""
    situation_path = SITUATIONS / f"{entry['situation']}.toml"
    options, inputs = sequence_inputs(entry)
    plans = battle_plans(entry)
    if sparse and plans:
        raise ValueError(f"{entry['id']}: `--sparse` records no battle (its screen is found by "
                         "the dump of every millisecond)")
    # An earlier run's files go first (M2 T6a, the reviewer's R3-3): a run that failed midway
    # left them beside its own partial screens, and `--reuse` took the mix as one run.
    kept = out / "frames"
    shutil.rmtree(kept, ignore_errors=True)
    for name in ("frames.jsonl", "states.jsonl", "live.toml", "timeline.txt", "ours.png",
                 "diff.png", *(p.name for p in out.glob("result*.npz")),
                 *(p.name for p in out.glob("turn*.npz"))):
        (out / name).unlink(missing_ok=True)
    # Keys and the button a killed run left down stay down on the display (M2 T6a, the
    # reviewer's R3-4: Control would turn the walks' keys into scrolls), released before the
    # staging's own clicks (E24 M3 T7b2, F5-1: the hotkeys and the button too). With no display
    # yet (its Xvfb starts with the game) nothing is held, and xdotool's failure is harmless.
    subprocess.run(["xdotool", "keyup", "ctrl", *DIRECTION_KEYS, *OTHER_KEYS, *HOTKEYS,
                    *CHAT_KEYS, *CHAT_LETTERS],
                   env=h3drive.env(), check=False, capture_output=True)
    subprocess.run(["xdotool", "mouseup", "1"], env=h3drive.env(), check=False,
                   capture_output=True)
    # The generator's seed (E24 M4 T1b1, design §5.2): the new game's draws and a computer
    # player's turn's the same in every run (xdd.c's 8.: set before Begin and again at 0).
    seed = entry.get("seed")
    if seed is not None and (not isinstance(seed, int) or isinstance(seed, bool)
                             or not 0 <= seed < 2 ** 32):
        raise ValueError(f"{entry['id']}: the seed `{seed!r}`: a whole number of 32 bits")
    # A sound run (E24 M4 T1b2, MCL-Q30): the game plays its sounds as h3drive's sequences do
    # (an audio driver over the null sink, the effects at volume 5, xdd.dll's samples on the
    # virtual clock), the map's own sounds played out before the clock is frozen; each sample
    # started is listed in `<out>/sounds.txt`. Its waits for samples move the timeline, so a
    # sound run is a sequence of its own, never one recorded silent.
    sound = entry.get("sound", False)
    if not isinstance(sound, bool):
        raise ValueError(f"{entry['id']}: `sound` is true or false, not `{sound!r}`")
    (out / "sounds.txt").unlink(missing_ok=True)
    # A hot seat (E24 M5 T5, design §5.31): begun with its humans' names and turn duration, staged
    # on Red's turn; with `start` its 0 is the first human's cover at the game's start (the clock
    # frozen from Begin: `stage_start`), where nothing is staged, compared or waited for.
    hot = hot_seat_of(entry)
    opening = bool(hot and hot["start"])
    if opening:
        game, mem, sit, turn = stage_start(situation_path, out, seed=seed, sound=sound,
                                           hot_seat=hot)
    else:
        game, mem, sit, turn = stage(situation_path, out, seed=seed, sound=sound, sequence=True,
                                     hot_seat=hot)
    if entry.get("offers"):
        town_tavern_offers(mem, situation_path)
    own = own_texts(sit)
    down = set()
    # Where the sequence holds the pointer (E24 M4 T5a): `h3adv.fight` parks it over the battle's
    # panel, and the map's mouse-over is redone where it stands once the map is back (0x419570).
    # At 0 parked (`look_over_view` below; a sequence's situation has no `pointer`: E24 M4 T6,
    # the reviewer's R6-4), then the last input's.
    pointer = h3adv.PARK
    try:
        kept.mkdir(parents=True)
        # The objects' phases fixed (T1b): the load gives each a random one (design §1.6), and
        # where an object's frames repeat a picture the screen's changed box at a redraw moved
        # with it from run to run (the frame steps too: below). The live part at 0 reads them.
        mem.write_phases(0)
        # The kingdom as the panels show it (E24 M3 T4b, design §4.5): the hero list was drawn
        # before the selected hero's `points` are written, and nothing draws it again until a
        # step's end or a lift that centres the view; the live part at 0 keeps it as shown, the
        # timeline's `points` give memory's.
        shown = mem.kingdom(mem.current_player())
        for name, value in entry.get("rolls", {}).items():
            force_rolls(game, name, value)
        for address, value in options:
            if address is None:
                index, _ = mem.selected()
                if index < 0:
                    raise RuntimeError("`points` without a selected hero")
                mem.write_points(index, value)
            else:
                mem.write_u32(address, value)
        # The reach of the tiles the pointer visits, for the points written (E24 M3 T6a1).
        # A point in a scroll zone left out (E24 M3 T7b2, F5-5): the view scrolls there while the
        # clock runs, and its tile is looked at only after the scroll anyway.
        look_over_view(game, mem, sit, [v for t in sorted(inputs) for k, v in inputs[t]
                                        if k in ("pointer", "click") and over_view(v)
                                        and not in_scroll_zone(v)])
        # The display's own key repeat is off (T1a2): it repeats a held key in real time, which
        # a step of the virtual clock spans many times over; the original repeats nothing itself
        # (a key held is one press, design §3.4).
        h3drive.run("xset", "r", "off")
        if sound and not opening:
            # The look's `step 0` left the clock stepped (E24 M4 T2d3: `cast-boat`'s click over
            # the view): let it run, or the samples never reach their ends.
            game.clock("run")
            h3drive.sounds_settled(game)
        # A hot seat's start (E24 M5 T5): its cover's samples started on the frozen clock at
        # Begin, before the 0 (counted from there: negative); the clock stays where it froze.
        heard = mem.heard if opening else len(h3drive.sounds(game))
        if not opening:
            game.clock("step 100")
        now = game.clock("freeze")
        if seed is not None:
            game.seed(seed)
        # As `capture`: a deadline the frozen clock passed is met at the next idle step first
        # (none under a hot seat's start box: the box's loop runs no idle step).
        if not opening:
            h3adv.wait_for(lambda: min(mem.map_due()) > now,
                           lambda: f"the deadlines past the frozen clock at {now} "
                                   f"({mem.map_due()})")
        t0 = now + 1
        # Each battle played (E24 M4 T5a): the clock when its screen showed whole, the clock when
        # it was frozen again at the result window, and the sequence's millisecond of both.
        t0_first, jumps = t0, []
        # The objects' frame steps 0 (T1b): with the phases (above) an object's frame at the
        # redraw at 0 is the same in every run; the count since the load is its real time's.
        mem.write_frame_steps(0)
        mem.write_u32(h3mem.PALETTE_TICK_TIME, t0)
        mem.write_u32(h3mem.FRAME_DEADLINE, t0)
        # The scroll's last time is not written (M2 T6a, the reviewer's R3-10): with the pointer
        # parked outside the edge zones `edge_scroll` sets it to the clock at every call
        # (0x419978), so the 70 ms run from the millisecond the pointer enters a zone.
        mem.align_mouse_poll(t0)
        # The status window's kind a sequence asks (E24 M3 T5b2; design §4.9): until its end
        # after 0, built afresh by the redraw at 0 (the date's from its first picture).
        if "status" in entry:
            kind, end = entry["status"]
            ask_status(mem, kind, t0 + end, rebuild=True)
        if game.clock("step 1", settle_reads=500) != t0:
            raise RuntimeError("the clock did not step to the sequence's 0")
        # A timed hot seat staged on Red's turn (E24 M5 T5): its timer, paused since its start
        # (`stage`), restarted at 0 as `turn_timer_start` starts it (the start and the last
        # warning now; the next warning's interval as the start set it), the pause ended last.
        # Only once the clock stands at 0: a start ahead of the clock reads as expired (the
        # time since it, unsigned, past any limit: the expiry's box at once).
        if hot and not opening and hot["duration"] != h3adv.DURATION_UNLIMITED:
            mem.write_turn_timer(last=t0, start=t0)
            mem.write_turn_timer(paused=0)
        # The tick and the redraw came at 0 (each moved its next time on), so the screen shows
        # the live part read now (a still's moment, as `capture` steps to). Not under a hot
        # seat's start box (E24 M5 T5): its cover is the screen at 0, and the box's loop runs
        # no redraw.
        if not opening:
            h3adv.wait_for(lambda: mem.map_due() == (t0 + 200, t0 + 180),
                           lambda: f"the tick and the redraw at the sequence's 0 ({t0}: next "
                                   f"{mem.map_due()})")
        # The date's window steps its picture at the view's draws from when it was built: one
        # built before 0 steps at times the viewer does not know (E24 M3 T5b2). The start's
        # cover builds it (E24 M5 T5), kept as a frame of the sequence.
        shown_kind = mem.status_shown()
        if shown_kind == 1 and entry.get("status", [0])[0] != 1 and not opening:
            raise RuntimeError("the date's status window at 0 without the sequence's `status`")
        if "status" in entry and shown_kind != entry["status"][0]:
            raise RuntimeError(f"the status window's kind {shown_kind} at 0, not the one asked")
        base = {"objects": mem.frame_steps(), "cycles": cycle_now(mem)}
        counted = {"cycles": base["cycles"], "ticks": (0, 0)}
        live = live_part(mem, sit, turn, *base["cycles"], kingdom=shown)

        def state(t, pix, before, span=False):
            # `span` (E24 M4 T5a, design §5.19): after a battle played until the map is the
            # active manager again (its result window, the battle's fade out): the battle
            # client's screens, kept by none and in no timeline line, its palette's steps
            # followed but not counted (they follow the battle's real-time run).
            k = cycle_now(mem)
            if span:
                counted["cycles"] = k
            else:
                ticks = tuple(n + (now_k - was) % 36 for n, now_k, was
                              in zip(counted["ticks"], k, counted["cycles"]))
                counted.update(cycles=k, ticks=ticks)
            index, hero = mem.selected()
            s = {"t": t - t0, "view": list(mem.view()) + [mem.view_level()],
                 "date": list(mem.date()), "player": [mem.current_player()],
                 "objects": [mem.frame_steps() - base["objects"]], "cycles": list(counted["ticks"]),
                 "cursor": mem.cursor(), "due": [d - t0 for d in mem.map_due()],
                 "hero": hero, "walk": mem.walk(), "arrows": mem.path_arrows(),
                 "buttons": mem.buttons(), "other": mem.other_turn(),
                 # E24 M4 T2d3 (design §5.8): the spell book on top; its screens are M5's, so
                 # none is kept while it shows (the next kept one is compared with the last
                 # kept before it).
                 "book": [int(mem.spell_book())]}
            if index >= 0:
                s["points"] = [mem.points(index)]
            if hot:
                # E24 M5 T5 (design §5.31): the colour shown and the covered draw's flag, a hot
                # seat's only (a single human's sequences hold neither).
                s["shown"] = [mem.shown_player()]
                s["covered"] = [mem.covered_view()]
                timer = mem.turn_timer()
                s["timer"] = [int(timer["start"] != 0), int(timer["paused"] != 0)]
                # E24 M5 T5 part four (design §5.32): a warning given in this millisecond (the
                # timer's last warning moved, its start not: `turn_timer_poll`), with the time
                # to the next one (+0xC, 0 none); the screen chat's lines, oldest first, each by
                # its first draw (-1 not yet drawn).
                was, clock_timer[0] = clock_timer[0], timer
                if (was is not None and timer["start"] and timer["start"] == was["start"]
                        and timer["last"] != was["last"]):
                    s["warning"] = [timer["next"]]
                lines = mem.chat()
                s["chat"] = [len(lines)] + [at - t0 if at else -1 for _, at, _ in lines]
                s["chat_lines"] = [[text, system] for text, _, system in lines]
            if span:
                s["away"] = [1]
            if pix is not None:
                keep_screen(s, pix, before)
            return s

        def keep_screen(s, pix, before):
            box = (None if before is None or s["book"][0] or "away" in s
                   else view_changed(before, pix))
            if before is None or box:
                s["changed"] = box
                s["frame"] = f"t{s['t']:05d}.npz"
                np.savez_compressed(kept / s["frame"], screen=pix)

        clock_timer = [None]

        first = game.settled()
        states, last = [state(t0, first, None)], first
        on_top_was = None if not sparse else (mem.message_box(), mem.level_up_box(),
                                               mem.status_shown())
        # Each turn's start the sequence reaches (E24 M4 T1a, design §5): its facts as memory
        # holds them in the millisecond the current player or the date changed.
        turns, seats, selecting = [], [], None
        # Each message box opened and each status window of a resource found built (E24 M4
        # T2a1, design §5.3): their facts in the millisecond they first show, after the turns'.
        shown_box, shown_found, finds = None, mem.status_shown() == 6, []
        shown_frames = []
        shown_popup = False
        shown_level_up = None
        # The hero who won the last battle played (E24 M5 T6c: `level_up_of`), None for none.
        won = None
        shown_book, casting, boats_before, book_spells, mana_before = False, None, [], None, 0
        explored_before = None
        battle_shown = battle_span = False
        # E24 L1: the selected hero where it stands and the tiles explored at 0 (a teleporter's
        # jump), the player's heroes before a prisoner freed (a situation's with `prisons`).
        stood, explored_first, cast = mem.selected(), explored_now(mem), False
        jailed = ({h["index"] for h in mem.heroes() if h["owner"] == mem.current_player()}
                  if sit.get("prisons") else None)
        # E24 L9b: the Quest Log's button, set at a visit's end (a situation's with `quest_checks`).
        lit = mem.quest_log_lit() if sit.get("quest_checks") else None
        for i in range(entry["ms"]):
            t = game.clock("step 1", settle_reads=500)
            # Each step one millisecond (M2 T6a, the reviewer's R3-6): an input at a skipped one
            # would be lost unseen.
            if t != t0 + i + 1:
                raise RuntimeError(f"the clock stepped to {t - t0}, not {i + 1}")
            for kind, value in inputs.get(t - t0, []):
                give_input(game, kind, value)
                if kind in ("pointer", "click", "press", "release", "rpress", "rrelease"):
                    pointer = tuple(value)
                if kind in ("keydown", "keyup"):
                    (down.add if kind == "keydown" else down.discard)(value)
                elif kind in ("press", "release"):
                    (down.add if kind == "press" else down.discard)("button")
                    game.clock("step 0", settle_reads=500)
                elif kind in ("rpress", "rrelease"):
                    (down.add if kind == "rpress" else down.discard)("right")
                    game.clock("step 0", settle_reads=500)
                elif kind == "click":
                    # The click handled before the next input (T1b): a walk at hero speed 4 ends
                    # in it and reads the pointer (GetCursorPos) at its end, which a pointer
                    # input given at once would race.
                    game.clock("step 0", settle_reads=500)
            if t - t0 in inputs:
                game.clock("step 0", settle_reads=500)
            # E24 M4 T5a (design §5.19): while another manager runs (a battle: manager_run
            # 0x4B0C70 holds the adventure manager's +0x34 at 2 until the map is back) its dialogs
            # are not the map's boxes; after a battle played, the battle's span until then.
            away = mem.manager_field(MANAGER_STATE) != 1
            battle_span = battle_span and away
            if sparse:
                # `frames --sparse` (E24 M5 T5 part four): the memory first, the screen only
                # where it or an input says the game may have drawn.
                s = state(t, None, last, battle_span)
                on_top = None if away else (mem.message_box(), mem.level_up_box(),
                                            mem.status_shown())
                before = {k: v for k, v in states[-1].items()
                          if k not in ("t", "changed", "frame", "warning")}
                now_s = {k: v for k, v in s.items() if k not in ("t", "warning")}
                pix = None
                if (now_s != before or on_top != on_top_was or t - t0 in inputs
                        or t - t0 - 1 in inputs):
                    pix = game.settled()
                    keep_screen(s, pix, last)
                on_top_was = on_top
                states.append(s)
            else:
                pix = game.settled()
                states.append(state(t, pix, last, battle_span))
            if "frame" in states[-1]:
                last = pix
            if [states[-1][k] for k in ("date", "player")] != [states[-2][k]
                                                                 for k in ("date", "player")]:
                turns.append(turn_toml(mem, t - t0))
            # E24 L1 (design-last §9.16, §9.17): a teleporter's jump, a prisoner freed.
            cast = cast or casting is not None or shown_book
            stands = mem.selected()
            if not cast and leapt(stood, stands):
                finds.append(leap_toml(mem, stands[1], explored_first, t - t0))
            stood = stands
            if jailed is not None and len(mem.player(mem.current_player())["heroes"]) > len(jailed):
                finds.append(freed_toml(mem, jailed, t - t0))
                jailed = None
            if lit is not None and (now_lit := mem.quest_log_lit()) != lit:
                lit = now_lit
                finds.append(f"\n[[quest_log]]\nat = {t - t0}\nlit = {lit}\n")
            # A hot seat's hand-over (E24 M5 T5): the new colour shown, its kingdom and explored
            # tiles as memory holds them in that millisecond (what its start will show).
            if hot and states[-1]["shown"] != states[-2]["shown"]:
                seats.append(seat_toml(mem, t - t0))
                selecting = mem.shown_player()
            # E24 M5 T5 part three: the shown colour's selection's window (its hero's or its
            # town's) as its start's date window first gives way to it, the seat's `selection`
            # (what the viewer's chooser builds then; none when the run ends before).
            if hot and seats and selecting is not None and not away \
                    and mem.status_shown() in (3, 4) and mem.shown_player() == selecting:
                seats[-1] += f"selection = {status_toml(mem, selecting)}\n"
                selecting = None
            # E24 M5 T5 part four (design §5.32): each line the screen chat took in this
            # millisecond (a turn's warning), a `[[chat]]` table, before the box's.
            if hot:
                finds.extend(chat_toml(line, t - t0, own) for line
                             in chat_added(states[-2]["chat_lines"], states[-1]["chat_lines"]))
            box = None if away else mem.message_box()
            # A right press's text (E24 L3) is a popup's table, no box told.
            text = box if box is not None and box["style"] == h3mem.POPUP_STYLE else None
            box = box if text is None else None
            # E24 M4 T2b1: a choice made or a button's state changed is a table of its own.
            key = None if box is None else (box["box"], box["texts"], box["pictures"],
                                            box["chosen"], box["marks"])
            opened = None
            if key is not None and key != shown_box:
                finds.append(message_toml(box, t - t0, own))
                opened = box
            # Under a picture's text (E24 L3) the box stands as it was.
            if text is None:
                shown_box, shown_frames = key, [] if box is None else box["frames"]
            # E24 M6 T9 (design-m6 §6.58): a popup a right press holds, a table as it opens.
            popup = None if away else mem.popup()
            if text is not None:
                over = [f[1:] for f in shown_frames
                        if all(a <= p < a + n for a, n, p in zip(f[0][:2], f[0][2:], pointer))]
                popup = {"of": "text", "cell": list(mem.view_cell()), "texts": text["texts"],
                         "level": shown_level_up is not None, "picture": (over + [None])[0]}
            if popup is not None and not shown_popup:
                finds.append(popup_toml(mem, popup, t - t0, pointer))
            shown_popup = popup is not None
            # E24 M4 T2c (design §5.5): the level-up dialog, a table at its build and at each
            # change of its choice or its OK; since E24 M5 T6c its hero the last battle's winner
            # when that is another player's (`level_up_of`).
            level_up = None if away else level_up_of(mem, won)
            key = None if level_up is None else (level_up["box"], level_up["texts"],
                                                 level_up["pictures"], level_up["chosen"],
                                                 level_up["marks"])
            if key is not None and key != shown_level_up:
                finds.append(level_up_toml(level_up, t - t0, own))
            # Under an offer's description (E24 L3) the dialog stands as it was.
            if text is None:
                shown_level_up = key
            found = not away and mem.status_shown() == 6
            if found and not shown_found:
                finds.append(found_toml(mem.found(), t - t0, own))
            shown_found = found
            # E24 M4 T2d3 (design §5.8): a cast through the spell book, from the millisecond
            # the book leaves (its answer, the hero's mana and the boats then) to the one its
            # cost is spent (the boats again): a `[[cast]]` table then, or at the end.
            book = states[-1]["book"][0]
            if book and not shown_book:
                # The boats as the book opens (nothing moves them while it shows): a cast that
                # moves or makes one without a first dissolve does so in the click's millisecond.
                boats_before = mem.boats()
                # E24 M6 T5d1: and the hero's mana, which a cast with no dissolve (Fly's, Water
                # Walk's) spends in the click's millisecond.
                selected = mem.selected()[0]
                mana_before = mem.mana(selected) if selected >= 0 else 0
                # E24 M6 T5d2b1 (design-m6 §6.25): and the explored tiles, which Town Portal's
                # landing reveals in the click's millisecond (its dissolve under way as the state
                # is read), for its `revealed`.
                explored_before = explored_now(mem)
            if book:
                book_spells = mem.book_spells() or book_spells
            if shown_book and not book:
                hero = mem.selected()[0]
                # E24 M6 T5d1: a box the cast opens in the click's millisecond holds the window
                # manager's answer (-1 while it shows), so the spell is then the clicked place's.
                # E24 M6 T5e (design-m6 §6.27): a target dialog on top is its spell's (its moves
                # write the answer: 0 off the view).
                spell = BOOK_TARGETS.get((mem.dialog() or {}).get("vtable"), mem.modal_answer())
                if not 0 <= spell < 70:
                    spell = clicked_spell(inputs.get(t - t0, []), book_spells)
                casting = {"at": t - t0, "spell": spell, "hero": hero,
                           "mana": mana_before, "boats": boats_before,
                           "explored": explored_before}
            # E24 M6 T5d1 (design-m6 §6.23): the first box the cast shows (a refusal's, a
            # failure's), in the book's close's millisecond or after it.
            if casting and opened is not None and "told" not in casting:
                casting["told"] = told_record(opened, own)
            # E24 M6 T5e part B (design-m6 §6.28): Town Portal's town list from Advanced, the
            # towns it lists as it opens (nothing changes them while it shows).
            if casting and "gate" not in casting:
                gate = mem.town_gate()
                if gate is not None:
                    casting["gate"] = gate_towns(mem, gate["towns"])
            if casting and casting["hero"] >= 0 and mem.mana(casting["hero"]) != casting["mana"]:
                finds.append(cast_toml(mem, casting, t - t0))
                casting = None
            shown_book = book
            # E24 M4 T5a (design §5.19): a battle's screen shown whole, past its fade in. The
            # battle is played with the clock running (`h3adv.fight`, its result window left
            # open), the clock frozen again, the pointer put back where the sequence had it, and
            # the sequence's time goes on as if the battle took none: its next millisecond the
            # result window's, the inputs after it given from there. The battle's own screens are
            # the battle client's (E17); its screen stays on until its fade out darkens it.
            # `--sparse`: a millisecond not dumped changed nothing (its screen the last one).
            battle_now = battle_shown if pix is None else h3adv.in_battle(game, pix)
            if battle_now and not battle_shown:
                if not plans:
                    raise RuntimeError(f"a battle at {t - t0} that the sequence does not plan")
                at, opened = t - t0, t
                # The palette's next step (palette_tick_time 0x6989B4, one for the map and the
                # battle: set to now + 200, or 110 in a battle, when it fires, never caught up)
                # put back after the battle as far ahead as it stood here: otherwise its phase
                # back on the map follows the battle's real-time run, run to run.
                tick_ahead = mem.u32(h3mem.PALETTE_TICK_TIME) - opened
                # Each side's hero (E24 M5 T6c: the battle manager's, set once its screen shows
                # whole), the winner's kept for a level-up after it (`level_up_of`).
                fighters = [mem.battle_hero(side) for side in (0, 1)]
                game.clock("run")
                h3adv.TURN_SCREENS = []
                try:
                    record = h3adv.fight(game, mem, plans.pop(0), close=False)
                finally:
                    shots, h3adv.TURN_SCREENS = h3adv.TURN_SCREENS, None
                # E24 M5 T6b (design §5.34): each turn a plan ordered, its screen as the order
                # was given (`<out>/turn<ms>-<k>-<side>.npz`: the battle's millisecond, the turn's
                # number, its side), apart from the kept frames and never compared: the panel's
                # colours per acting side in a battle of two humans.
                for k, (side, _, screen) in enumerate(shots):
                    np.savez_compressed(out / f"turn{at:05d}-{k}-{side}.npz", screen=screen)
                # The pointer back before the clock stops: a move on the frozen clock is taken
                # only some milliseconds later (the first run's cursor at the battle's panel).
                game.move(*pointer)
                h3adv.wait_for(lambda: tuple(mem.cursor()[2:]) == pointer,
                               lambda: f"the cursor back at {pointer} ({mem.cursor()})", 10)
                now = game.clock("freeze")
                # E24 M5 T6b (design §5.34): the result window's screen as the clock froze at
                # it, apart from the kept frames and never compared (`<out>/result<ms>.npz`, the
                # battle's millisecond): whose colours a defended battle's window takes.
                np.savez_compressed(out / f"result{at:05d}.npz", screen=game.settled())
                mem.write_u32(h3mem.PALETTE_TICK_TIME, now + tick_ahead)
                if battle_seed(entry) is not None:
                    game.seed(battle_seed(entry))
                jumps.append((opened, now, at))
                t0 = now - at
                states[-1]["battle"] = [record["winner"]]
                won = fighters[record["winner"]] if record["winner"] in (0, 1) else None
                finds.append(battle_toml(record, at))
                battle_span = True
            battle_shown = battle_now
        if casting:
            finds.append(cast_toml(mem, casting, None))
        if plans:
            raise RuntimeError(f"the battles planned never opened: {plans}")

        def at_ms(c):
            # A clock's millisecond of the sequence's (E24 M4 T5a): before a battle's screen as
            # it was, during the battle none, after it from the time the battle took off.
            base = t0_first
            for opened, back, at in jumps:
                if c <= opened:
                    return c - base
                if c <= back:
                    return None
                base = back - at
            return c - base

        if sound:
            # `<ms> <channel> <length ms> <loops>` from the sequence's 0, each sample started
            # since the map's own sounds settled (the channel: xdd.dll's numbering of the game's
            # sample handles, so two starts on two channels sound together). A battle's own
            # samples, played while its clock ran (E24 M4 T5a), are the battle client's: left out.
            (out / "sounds.txt").write_text("".join(
                f"{at_ms(t)} {channel} {length} {loops}\n"
                for t, channel, length, loops in h3drive.sounds(game)[heard:]
                if at_ms(t) is not None))
    finally:
        # A key left down stays down on the display for the next game (T1a2); the game stopped
        # whatever the release meets (M2 T6a, the reviewer's R3-4).
        try:
            for value in down:
                if value in ("button", "right"):
                    h3drive.run("xdotool", "mouseup", "1" if value == "button" else "3")
                else:
                    h3drive.run("xdotool", "keyup", value)
            game.move(*h3adv.PARK)
        finally:
            game.stop()
    (out / "live.toml").write_text("# The original's live part at the sequence's 0 (h3map.py "
                                   "frames).\n" + live + "".join(turns) + "".join(seats)
                                   + "".join(finds))
    with open(out / "states.jsonl", "w") as f, open(out / "frames.jsonl", "w") as g:
        for s in states:
            f.write(json.dumps(s) + "\n")
            if "frame" in s:
                g.write(json.dumps(s) + "\n")
    (out / "timeline.txt").write_text("\n".join(map_timeline(states)) + "\n")
    if opening:
        # A hot seat's start (E24 M5 T5): its 0 is the cover, which the viewer does not draw
        # yet (design §5.31's part three): not compared.
        return states, None
    draw_ours(out / "map.h3m", sit, out / "live.toml", out / "ours.png")
    n, _ = h3cap.compare(first, h3cap.png565(out / "ours.png"),
                         masked_for(first.shape), out / "diff.png")
    return states, n


def ours_frames(ident, here, live, record=()):
    """The viewer's frames of a sequence (E24 M2 T2): `h3-map-view sequences <id> --frames
    <here> --live <live>` writes `<here>/ours/t<ms>.png` at every time its screen changed and
    every time `<here>/frames/` holds one of the original's, and its timeline (`ours.txt`); its
    own verdict on the timeline is its first line. Returns that line. `record`: a scripted
    sequence's arguments to play it from its engine record (`scripted`; E24 M4 T4a2: its gaps
    from the recorded timeline in `gaps.txt`)."""
    shutil.rmtree(here / "ours", ignore_errors=True)
    done = subprocess.run([str(MAP_VIEW), "sequences", ident, "--frames", str(here),
                           "--live", str(live), *record], capture_output=True, text=True)
    said = (done.stdout.strip() or done.stderr.strip()).splitlines()
    if done.returncode not in (0, 1) or not said:
        raise RuntimeError(f"h3-map-view sequences {ident}: {done.stderr.strip()}")
    return said[0]


# The viewer's verdicts on a sequence's timeline that pass: as recorded, or played from a record
# with its gaps from the recorded timeline as listed (`timelines/<id>-gaps.txt`, E24 M4 T4a2).
VIEWER_SAME = ("as recorded", "gaps as listed")


def frame_check(entry, here):
    """The frame check (E24 M2 T2; the epic's M2 decision): the viewer's frames at the times the
    original kept a screen (`ours_frames` with this run's live part at 0), each against the
    original's outside the panels: `frames.txt`, a line `<ms> <differing pixels>` per kept
    screen, `diff/t<ms>.png` for one that differs (red the differing pixels, blue the masked
    ones), against `timelines/<id>-frames.txt` (`ok`, `CHANGED`, `new`: a new one is copied there
    by hand once a second run gives the same). Returns the verdict, the viewer's line on its
    timeline, the frames and how many differ."""
    said = ours_frames(entry["id"], here, here / "live.toml", scripted(entry, here / "engine"))
    diffs = here / "diff"
    shutil.rmtree(diffs, ignore_errors=True)
    lines, differ = [], 0
    for npz in sorted((here / "frames").glob("t*.npz")):
        cap = np.load(npz)["screen"]
        png = here / "ours" / f"{npz.stem}.png"
        if not png.exists():
            raise RuntimeError(f"the viewer drew no frame at {npz.stem}")
        ours = h3cap.png565(png)
        mask = masked_for(cap.shape)
        n, _ = h3cap.compare(cap, ours, mask)
        if n:
            diffs.mkdir(exist_ok=True)
            h3cap.compare(cap, ours, mask, diffs / f"{npz.stem}.png")
            differ += 1
        lines.append(f"{int(npz.stem[1:])} {n}")
    text = "\n".join(lines) + "\n"
    (here / "frames.txt").write_text(text)
    recorded = TIMELINES / f"{entry['id']}-frames.txt"
    verdict = ("new" if not recorded.exists()
               else "ok" if recorded.read_text() == text else "CHANGED")
    return verdict, said, len(lines), differ


def reused(entry, here):
    """An earlier run's states and its frame at 0 compared again (`--reuse`, E24 M2 T2): the
    original's screens, states and live part at 0 as that run kept them under `here`."""
    if not all((here / name).exists() for name in ("states.jsonl", "live.toml",
                                                     "frames/t00000.npz")):
        raise RuntimeError(f"no whole earlier run under {here} (run `frames --only "
                           f"{entry['id']}`)")
    sit = tomllib.loads((SITUATIONS / f"{entry['situation']}.toml").read_text())
    # The situation as that run staged it (M2 T6a, the reviewer's R3-3).
    if tomllib.loads((here / "live.toml").read_text()).get("situation") != situation_digest(sit):
        raise RuntimeError(f"STALE: the situation changed since the run under {here} (run "
                           f"`frames --only {entry['id']}`)")
    states = [json.loads(line) for line in (here / "states.jsonl").read_text().splitlines()]
    (here / "timeline.txt").write_text("\n".join(map_timeline(states)) + "\n")
    if entry.get("start"):
        return states, None  # a hot seat's start: its cover not compared (E24 M5 T5)
    first = np.load(here / "frames" / "t00000.npz")["screen"]
    draw_ours(here / "map.h3m", sit, here / "live.toml", here / "ours.png")
    n, _ = h3cap.compare(first, h3cap.png565(here / "ours.png"),
                         masked_for(first.shape), here / "diff.png")
    return states, n


def run_frames(rest):
    """`frames [--only <id>] [--out <dir>] [--reuse] [--sequences <file>] [--no-check]
    [--sparse]`: each
    sequence of `clients/map/sequences.toml` (or of `<file>`, E24 M4 T1b1; or one) recorded
    (`sequence`); its timeline against the one recorded in
    `clients/map/timelines/<id>.txt` (`ok`, `CHANGED`, `new`), and the viewer's frame at 0 against
    the original's (the live part at 0 is a still's: exact, as the capture set). A run as recorded
    or new and exact at 0 keeps its live part at 0 as `timelines/<id>-live.toml` (for the frame
    check, M2 T2), a sequence of `sequences.toml` only (E24 M4 T6, R6-7: the others' stays under
    `<out>/<id>/`; a sound run's too since E24 M5 T5 part three). Exit 1 unless every sequence is as recorded, its frame at
    0 exact, its frames as recorded and the viewer's timeline as recorded."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_FRAMES
    reuse = "--reuse" in rest
    # E24 M5 T5 part four: the screen dumped only where memory or an input says it may change
    # (`sequence`'s `sparse`), for the clock's long idle sequences.
    sparse = "--sparse" in rest
    # E24 M4 T1b1: sequences recorded before the viewer plays them (`--sequences <file>`; T1b1's
    # in map/to-record.toml until T1b2 moved them), their frame check left out (`--no-check`).
    listed = (Path(rest[rest.index("--sequences") + 1]) if "--sequences" in rest
              else SEQUENCES)
    committed = listed.resolve() == SEQUENCES.resolve()
    check = "--no-check" not in rest
    entries = tomllib.loads(listed.read_text())["sequence"]
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no sequence `{only}` in {listed.name}")
    # The frame check of a scripted sequence plays the engine's record (E24 M4 T6, the reviewer's
    # R6-12): the binaries checked before any recording, not after it.
    if check and any(e.get("script") for e in entries):
        try:
            check_engine()
        except RuntimeError as err:
            sys.exit(f"frames: {err} (or `--no-check`)")
    failed = 0
    for e in entries:
        here = base / e["id"]
        try:
            states, n = reused(e, here) if reuse else sequence(e, here, sparse)
        except Exception as err:  # noqa: BLE001 (any failure fails this sequence alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        got = (here / "timeline.txt").read_text()
        recorded = TIMELINES / f"{e['id']}.txt"
        verdict = ("new" if not recorded.exists()
                   else "ok" if got == recorded.read_text() else "CHANGED")
        frames = sum("frame" in s for s in states)
        # A hot seat's start (E24 M5 T5): its 0 the cover, not compared (n None), its live part
        # never kept.
        at_0 = "not compared (the start's cover)" if n is None else f"{n} differing"
        print(f"{e['id']}: {len(got.splitlines())} changes, {frames} screens kept in {e['ms']} ms "
              f"{verdict}; the frame at 0: {at_0}", flush=True)
        failed += verdict != "ok" or n not in (0, None)
        if verdict == "CHANGED" or n not in (0, None):
            # Only a run exact at 0 keeps its live part (M2 T6a, the reviewer's R3-5): `drawn`
            # takes it as its reference. A hot seat's start (E24 M5 T5 part three) keeps its own:
            # its cover at 0 is the frame check's (the viewer draws it since).
            why = "not as recorded" if verdict == "CHANGED" else "its frame at 0 not exact"
            print(f"{e['id']}: {why}, its live part not kept ({here})", flush=True)
        elif not committed:
            # A scratch file's sequence (E24 M4 T6, the reviewer's R6-7): no `drawn` visits its
            # kept part, so it stays with the run. A sound run of `sequences.toml` keeps its own
            # since E24 M5 T5 part three (the hot seat's: `drawn` visits them).
            print(f"{e['id']}: not of {SEQUENCES.name}, its live part stays at "
                  f"{here / 'live.toml'}", flush=True)
        else:
            TIMELINES.mkdir(exist_ok=True)
            shutil.copy(here / "live.toml", TIMELINES / f"{e['id']}-live.toml")
        # The frame check (T2; the walks since T3b): every kept screen against the viewer's at
        # its time; none for a sequence the viewer does not draw (E24 M6 T9: `drawn = false`).
        if not check or not e.get("drawn", True):
            continue
        try:
            checked, said, frames, differ = frame_check(e, here)
        except Exception as err:  # noqa: BLE001 (any failure fails this sequence alone)
            failed += 1
            print(f"{e['id']}: the frame check FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        print(f"{e['id']}: the viewer: {said}", flush=True)
        print(f"{e['id']}: the frame check: {frames} frames, {differ} differing, {checked} "
              f"({here / 'frames.txt'})", flush=True)
        # The viewer's own timeline counts too (M2 T6a, the reviewer's R3-1): as recorded, or
        # with a record's gaps as listed (E24 M4 T4a2).
        failed += checked != "ok" or not said.endswith(VIEWER_SAME)
    print(f"frames: {len(entries)} sequences, {failed} not as recorded; under {base}")
    return 1 if failed else 0


class Refused(RuntimeError):
    """The viewer refused a live part the original gave (E24 M1 T6b, the reviewer's R3-2): the
    situation fails, the set goes on."""


def last_lines(err, n=3):
    """The last lines of a failed command's message (E24 M1 T6b, the reviewer's R3-6: a Rust
    panic's last line is its backtrace note)."""
    return " | ".join(str(err).strip().splitlines()[-n:])


def run_set(rest):
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT
    entries = tomllib.loads((SITUATIONS / "set.toml").read_text())["situation"]
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no situation `{only}` in set.toml")
    changed = 0
    for e in entries:
        # A situation the harness fails to show (the game, the clock or a read gave up: E24 M1
        # T4b saw three such in its runs, each passing alone) is shown once more, and says so. A
        # second failure, or any other, fails the situation alone, as the viewer's refusal of
        # the live part does (E24 M1 T6b, the reviewer's R3-2): the set goes on.
        path, out = SITUATIONS / f"{e['id']}.toml", base / e["id"]
        try:
            for attempt in (1, 2):
                try:
                    cap = capture(path, out)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            n, compared, where = compare(path, out, cap)
        except Refused as err:
            changed += 1
            print(f"{e['id']}: REFUSED by the viewer ({err})", flush=True)
            continue
        except Exception as err:  # noqa: BLE001 (any failure fails this situation alone)
            changed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        recorded = e.get("differing")
        verdict = "new" if recorded is None else ("ok" if n == recorded else "CHANGED")
        changed += verdict != "ok"
        print(f"{e['id']}: {n} differing of {compared} (recorded {recorded}) {verdict}{where}",
              flush=True)
        keep_live(e["id"], base / e["id"] / "live.toml", verdict == "CHANGED")
    return 1 if changed else 0


def keep_live(ident, live_path, changed):
    """Keeps a still's `live.toml` (the original's live part: numbers and the DEFs' names only,
    ADR-0009) as `kept/<id>.toml` beside the set, so that `drawn` draws ours without the
    original (E24 M1 T6a). Only a capture as recorded or new (E17 M3 T9b, the reviewer: one that
    differed would let `drawn` vouch for a count no capture gave): once its count is recorded,
    `set --only <id>` again keeps it."""
    if changed:
        print(f"{ident}: not as recorded, `kept/` left as it was", flush=True)
        return
    kept = SITUATIONS / "kept" / f"{ident}.toml"
    kept.parent.mkdir(exist_ok=True)
    shutil.copy(live_path, kept)


def run_drawn(rest):
    """Ours without the original (runbook, "Which captures a change needs"; E24 M1 T6a): each
    situation of the set drawn with the live part its last capture kept (`kept/<id>.toml`, written
    by `set`), the digest of its pixels outside the masks (`h3drive.png_digest`: a change only
    under them leaves the recorded count true) compared with `kept/drawn.txt`. One line per
    situation (`same`, `CHANGED`, `new`, or no kept live part); exits 1 unless every one is the
    same. With `--record` it writes the digests instead (those not drawn kept). Needs the release
    `h3-map-view` and the user's original files only (the archives, the shipped maps)."""
    record = "--record" in rest
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT.parent / "map-drawn"
    entries = tomllib.loads((SITUATIONS / "set.toml").read_text())["situation"]
    towns = [e["id"] for e in tomllib.loads((TOWN / "set.toml").read_text())["still"]]
    town_sequences = [e["id"] for e in
                      tomllib.loads((TOWN / "sequences.toml").read_text())["sequence"]]
    halls = [f"hall-{e['id']}" for e in tomllib.loads(HALL_SET.read_text())["still"]]
    windows = [f"{kind}-{e['id']}" for kind, path in (("fort", FORT_SET), ("guild", GUILD_SET),
                                                       ("thieves", THIEVES_SET))
               for e in tomllib.loads(path.read_text())["still"]]
    if only:
        entries = [e for e in entries if e["id"] == only]
        sequences = [e["id"] for e in tomllib.loads(SEQUENCES.read_text())["sequence"]]
        if (not entries and only not in sequences and only not in towns
                and only not in town_sequences and only not in halls and only not in windows):
            sys.exit(f"no situation, sequence, town still, town sequence, hall, fort, guild or "
                     f"Thieves' Guild still `{only}` (set.toml, sequences.toml, town/set.toml, "
                     "town/sequences.toml, town/hall.toml as hall-<id>, town/fort.toml, "
                     "town/guild.toml and town/thieves.toml as fort-<id>, guild-<id> and "
                     "thieves-<id>)")
    digests_path = SITUATIONS / "kept" / "drawn.txt"
    recorded = {}
    if digests_path.exists():
        for line in digests_path.read_text().splitlines():
            if line and not line.startswith("#"):
                ident, digest = line.split()
                recorded[ident] = digest
    got, failed, broken = {}, 0, 0
    for e in entries:
        ident = e["id"]
        kept = SITUATIONS / "kept" / f"{ident}.toml"
        if not kept.exists():
            print(f"{ident}: no kept live part (capture it: `set --only {ident}`)", flush=True)
            failed += 1
            broken += 1
            continue
        here = base / ident
        shutil.rmtree(here, ignore_errors=True)
        here.mkdir(parents=True)
        situation_path = SITUATIONS / f"{ident}.toml"
        sit = tomllib.loads(situation_path.read_text())
        # A kept live part of another staging than the situation's (E24 M1 T6b, R3-10).
        shown = tomllib.loads(kept.read_text()).get("situation")
        if shown != situation_digest(sit):
            print(f"{ident}: STALE (the situation changed since its capture: `set --only "
                  f"{ident}`)", flush=True)
            failed += 1
            broken += 1
            continue
        try:
            write_map(situation_path, sit, here / "map.h3m")
            draw_ours(here / "map.h3m", sit, kept, here / "ours.png")
        except (RuntimeError, OSError) as err:  # OSError: the viewer missing (R6-12)
            print(f"{ident}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        got[ident] = h3drive.png_digest(here / "ours.png", panel_rects())
        before = recorded.get(ident)
        verdict = "new" if before is None else ("same" if before == got[ident] else "CHANGED")
        failed += verdict != "same"
        print(f"{ident}: {verdict}", flush=True)
    seq_failed, seq_broken = drawn_sequences(rest, base, record)
    failed += seq_failed
    broken += seq_broken
    # The creature dialog's recordings (E24 M6 T1b1 part two), the split dialog's (T1b2) and the
    # army dialog's (T1c1), since T2a the recruit dialog's, since T3b1 the hero screen's and
    # since T4b1 the meeting's: ours against drawn.txt.
    if only is None:
        cr_failed, cr_broken = drawn_creature(base / "creature", record)
        failed += cr_failed
        broken += cr_broken
        sp_failed, sp_broken = drawn_split(base / "split", record)
        failed += sp_failed
        broken += sp_broken
        ar_failed, ar_broken = drawn_army(base / "army", record)
        failed += ar_failed
        broken += ar_broken
        rc_failed, rc_broken = drawn_recruit(base / "recruit", record)
        failed += rc_failed
        broken += rc_broken
        un_failed, un_broken = drawn_university(base / "university", record)
        failed += un_failed
        broken += un_broken
        hf_failed, hf_broken = h3hillfort.drawn(sys.modules[__name__], base / "hill-fort", record)
        failed += hf_failed
        broken += hf_broken
        import h3quests  # E24 L9: the quest log (h3quests.py)
        ql_failed, ql_broken = h3quests.drawn(sys.modules[__name__], base / "quest-log", record)
        failed += ql_failed
        broken += ql_broken
        ov_failed, ov_broken = h3overview.drawn(sys.modules[__name__], base / "overview", record)
        failed += ov_failed
        broken += ov_broken
        import h3start  # E24 M6 T9: a new game's artifact bonus (h3start.py)
        st_failed, st_broken = h3start.drawn(sys.modules[__name__], base / "start", record)
        failed += st_failed
        broken += st_broken
        mk_failed, mk_broken = drawn_market(base / "market", record)
        failed += mk_failed
        broken += mk_broken
        import h3altar  # E24 M6 T6f: the Altar of Sacrifice's window (h3altar.py)
        al_failed, al_broken = h3altar.drawn_altar(base / "altar", record)
        failed += al_failed
        broken += al_broken
        tv_failed, tv_broken = drawn_tavern(base / "tavern", record)
        failed += tv_failed
        broken += tv_broken
        he_failed, he_broken = drawn_hero(base / "hero", record)
        failed += he_failed
        broken += he_broken
        me_failed, me_broken = drawn_meeting(base / "meeting", record)
        failed += me_failed
        broken += me_broken
        bk_failed, bk_broken = drawn_book(base / "book", record)
        failed += bk_failed
        broken += bk_broken
        # The adventure options' and the puzzle map's (E24 L8).
        import h3screens

        sc_failed, sc_broken = h3screens.drawn(base / "screens", record)
        failed += sc_failed
        broken += sc_broken
        # The view of the world's (E24 M6 T6g).
        import h3world

        wo_failed, wo_broken = h3world.drawn(base / "world", record)
        failed += wo_failed
        broken += wo_broken
    # The town screen's stills (E24 M7 T2a, T2b): ours' whole screen against the original's.
    if only is None or only in towns:
        t_failed, t_broken = drawn_town(base / "town", only, record)
        failed += t_failed
        broken += t_broken
    # The hall's stills (E24 M7 T4c1): ours' whole screen against the original's.
    if only is None or only in halls:
        h_failed, h_broken = drawn_hall(base / "hall", only, record)
        failed += h_failed
        broken += h_broken
    # The fort's and the guild's stills (E24 M7 T5c1): ours' whole screen against the original's.
    if only is None or only in windows:
        w_failed, w_broken = drawn_windows(base, only, record)
        failed += w_failed
        broken += w_broken
    # The town screen's sequences (E24 M7 T2c1): ours' frames against the recorded screens.
    if only is None or only in town_sequences:
        f_failed, f_broken = drawn_town_sequences(base / "town-frames", only, record)
        failed += f_failed
        broken += f_broken
    if record:
        if got:
            recorded.update(got)
            lines = ["# Ours at each situation's last kept live part (h3map.py drawn --record): "
                     "the",
                     "# digest of its pixels outside the masks (h3drive.png_digest, h3map.MASKS),",
                     "# `<id> <sha1, 16 digits>`."]
            lines += [f"{ident} {recorded[ident]}" for ident in sorted(recorded)]
            digests_path.write_text("\n".join(lines) + "\n")
        print(f"drawn: {len(got)} situations recorded in {digests_path}"
              + (f"; {broken} not drawn, their digests left as they were" if broken else ""))
        return 1 if broken else 0
    print(f"drawn: {len(entries)} situations and the sequences, {failed} not the same; under "
          f"{base}")
    return 1 if failed else 0


def drawn_sequences(rest, base, record):
    """`drawn` over the recorded sequences (E24 M2 T2): each one's frames drawn by the viewer from
    its kept live part (`timelines/<id>-live.toml`, written by `frames` from a run as recorded or
    new) at the times its own screen changes (`ours_frames`: `h3-map-view sequences` without the
    original's frames, which also checks the timeline against the recorded one), each frame's
    digest outside the panels against `timelines/drawn.txt` (`<id> t<ms> <digest>`), the walks
    too since M2 T3b. `--only` names a situation or a sequence. Returns how many are not the same and how
    many could not be drawn (with `--record`, the digests of those drawn are written)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    entries = [e for e in tomllib.loads(SEQUENCES.read_text())["sequence"]
               if only in (None, e["id"])]
    digests_path = TIMELINES / "drawn.txt"
    recorded = {}
    if digests_path.exists():
        for line in digests_path.read_text().splitlines():
            if line and not line.startswith("#"):
                ident, frame, digest = line.split()
                recorded[(ident, frame)] = digest
    # The engine's binaries checked once for the scripted ones (E24 M4 T6, the reviewer's R6-12):
    # without them those are not drawn, said once; the others are.
    engine_fault = None
    if any(e.get("script") for e in entries):
        try:
            check_engine()
        except RuntimeError as err:
            engine_fault = str(err)
            print(f"sequences: the scripted ones not drawn: {engine_fault}", flush=True)
    got, failed, broken = {}, 0, 0
    for e in entries:
        ident = e["id"]
        # E24 M7 T6c2: a sequence recorded before the viewer draws what it shows (`drawn =
        # false`, the town sequences' rule) is passed by, neither drawn nor failed.
        if not e.get("drawn", True):
            print(f"sequences/{ident}: not drawn yet", flush=True)
            continue
        if engine_fault and e.get("script"):
            print(f"sequences/{ident}: not drawn (no engine binaries: above)", flush=True)
            failed += 1
            broken += 1
            continue
        kept = TIMELINES / f"{ident}-live.toml"
        sit = tomllib.loads((SITUATIONS / f"{e['situation']}.toml").read_text())
        if not kept.exists() or tomllib.loads(kept.read_text()).get("situation") != \
                situation_digest(sit):
            why = "no kept live part" if not kept.exists() else "STALE (the situation changed)"
            print(f"sequences/{ident}: {why}: `frames --only {ident}`", flush=True)
            failed += 1
            broken += 1
            continue
        here = base / "sequences" / ident
        shutil.rmtree(here, ignore_errors=True)
        here.mkdir(parents=True)
        try:
            said = ours_frames(ident, here, kept, scripted(e, here / "engine"))
        except (RuntimeError, OSError) as err:  # OSError: a binary missing (R6-12)
            print(f"sequences/{ident}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        mine = {(ident, png.stem): h3drive.png_digest(png, panel_rects())
                for png in sorted((here / "ours").glob("t*.png"))}
        before = {k: v for k, v in recorded.items() if k[0] == ident}
        verdict = ("new" if not before else "same" if before == mine else "CHANGED")
        timeline_same = said.endswith(VIEWER_SAME)
        failed += verdict != "same" or not timeline_same
        print(f"sequences/{ident}: {len(mine)} frames {verdict}; the viewer: {said}", flush=True)
        # A viewer's run not as recorded, or one that failed partway, is not recorded (M2 T6a,
        # the reviewer's R3-2): its digests stay as they were.
        if timeline_same:
            got.update(mine)
        else:
            broken += 1
    if record and got:
        kept_ids = {ident for ident, _ in got}
        recorded = {k: v for k, v in recorded.items() if k[0] not in kept_ids}
        recorded.update(got)
        lines = ["# Ours at each sequence's kept live part at the times its screen changes",
                 "# (h3map.py drawn --record; E24 M2 T2): the digest of each frame's pixels",
                 "# outside the panels (h3drive.png_digest), `<id> t<ms> <sha1, 16 digits>`."]
        lines += [f"{i} {f} {recorded[(i, f)]}" for i, f in sorted(recorded)]
        digests_path.write_text("\n".join(lines) + "\n")
        print(f"drawn: {len(got)} frames of {len(kept_ids)} sequences recorded in {digests_path}")
    return failed, broken


# The engine's two binaries `engine` and a scripted sequence run (E24 M4 T3b1, T4a2).
ENGINE_BINARIES = ("h3", "h3-server")


def engine_dir():
    """Where the engine's binaries are: the root workspace's `target/debug`, or H3_ENGINE."""
    return Path(os.environ.get("H3_ENGINE", CLIENTS.parent / "target/debug"))


def check_engine(sources=None):
    """The engine's binaries checked once, before a command needs them (E24 M4 T6, the reviewer's
    R6-12: a missing one stopped `drawn` and `engine` at their first use, a stale one showed as a
    gap CHANGED): a missing one raises, saying how to build them; one older than the newest
    source of the root workspace's crates (`sources`, its `.rs` and `Cargo.toml` files: a merge
    of `master` or an edit since the build) is said on stderr, and the run goes on."""
    where = engine_dir()
    missing = [n for n in ENGINE_BINARIES if not (where / n).is_file()]
    if missing:
        raise RuntimeError(f"the engine's {' and '.join(f'`{n}`' for n in missing)} not in "
                           f"{where}: build them first (from the repo's root, `cargo build "
                           "--locked -p h3-cli -p h3-server`; H3_ENGINE names another folder)")
    sources = CLIENTS.parent / "crates" if sources is None else Path(sources)
    built = min((where / n).stat().st_mtime for n in ENGINE_BINARIES)
    newest = max((p for pattern in ("*.rs", "Cargo.toml") for p in sources.rglob(pattern)),
                 key=lambda p: p.stat().st_mtime, default=None)
    if newest is not None and newest.stat().st_mtime > built:
        print(f"warning: the engine's binaries in {where} are older than {newest}: build them "
              "again if the engine changed (a stale record shows as a gap or a start CHANGED)",
              file=sys.stderr, flush=True)


def humans_of(entry):
    """The humans of a scripted sequence `entry` by their colours' indexes, for `h3 adventure run
    --humans` (E24 L12, MCL-Q83 (a)): its hot seat's players, else Red alone, as the original's
    menu makes them; every other player of its map is a computer whose moves the script plays."""
    colours = ["Red", "Blue", "Tan", "Green", "Orange", "Purple", "Teal", "Pink"]
    return ",".join(str(colours.index(name)) for name in entry.get("hot_seat") or ["Red"])


def engine_game(here, script, name, seed=1, humans=None):
    """The engine's whole game of `script` (its commands, one per line as `h3 adventure run
    --script` reads them) on `here/map.h3m` under the engine's `seed` (E24 M4 T4b1; 1 the
    engine's own) with the colours `humans` its humans (`humans_of`; none: the map's), recorded
    (`<name>.toml`) and turned into the players' records by `h3-server record` (the root
    workspace's `target/debug`, or H3_ENGINE: `engine_dir`): returns the viewer's
    (`<name>.player-0.jsonl`; E24 M4 T3b1, T4a2)."""
    engine = engine_dir()
    packs = CLIENTS.parent / "packs"
    (here / f"{name}.txt").write_text("".join(f"{line}\n" for line in script))
    # A replay names its map relative to its root: both run in `here`.
    for args in [[engine / "h3", "adventure", "run", "--map", "map.h3m", "--packs-dir",
                  packs, "--script", f"{name}.txt", "--record", f"{name}.toml",
                  "--seed", str(seed), *(["--humans", humans] if humans else [])],
                 [engine / "h3-server", "record", f"{name}.toml", "--packs-dir", packs,
                  "--root", ".", "--out", "."]]:
        done = subprocess.run([str(a) for a in args], capture_output=True, text=True, cwd=here)
        if done.returncode:
            raise RuntimeError(f"{args[0]}: {done.stderr.strip() or done.stdout.strip()}")
    return here / f"{name}.player-0.jsonl"


def engine_map(situation_path, sit, here):
    """A situation's map written for the engine under `here` (`raw.h3m` as the writer gives
    it, `map.h3m` gzip-compressed with no name or time in its header: `h3_map::read` reads
    only gzip; a shipped map is gzip already, E24 M4 T3b2)."""
    import gzip

    write_map(situation_path, sit, here / "raw.h3m")
    raw = (here / "raw.h3m").read_bytes()
    (here / "map.h3m").write_bytes(raw if raw[:2] == b"\x1f\x8b" else gzip.compress(raw, mtime=0))


def scripted(entry, here):
    """The viewer's arguments to play a scripted sequence from its engine record (E24 M4 T4a2,
    design §5.13): its situation's map and its `script`'s game made under `here`, then
    `--record <the viewer's record> --record-map <map.h3m>`; none for a sequence without a
    `script`."""
    if not entry.get("script"):
        return []
    situation_path = SITUATIONS / f"{entry['situation']}.toml"
    shutil.rmtree(here, ignore_errors=True)
    here.mkdir(parents=True)
    engine_map(situation_path, tomllib.loads(situation_path.read_text()), here)
    record = engine_game(here, entry["script"], "game", entry.get("engine_seed", 1),
                         humans_of(entry))
    return ["--record", str(record), "--record-map", str(here / "map.h3m")]


def run_engine(rest):
    """`h3map.py engine` (the docstring's; E24 M4 T3b1, design §5.10): the engine's starts of the
    set's situations with an `engine` entry against their kept live parts and ours there."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT.parent / "map-engine"
    entries = [e for e in tomllib.loads((SITUATIONS / "set.toml").read_text())["situation"]
               if "engine" in e and (only is None or e["id"] == only)]
    if only and not entries:
        sys.exit(f"no situation `{only}` with an `engine` entry (set.toml)")
    try:
        check_engine()
    except RuntimeError as err:
        sys.exit(f"engine: {err}")
    failed = 0
    for e in entries:
        ident, expected = e["id"], e["engine"]
        kept = SITUATIONS / "kept" / f"{ident}.toml"
        situation_path = SITUATIONS / f"{ident}.toml"
        sit = tomllib.loads(situation_path.read_text())
        if not kept.exists():
            print(f"{ident}: no kept live part (`set --only {ident}`)", flush=True)
            failed += 1
            continue
        if tomllib.loads(kept.read_text()).get("situation") != situation_digest(sit):
            print(f"{ident}: STALE (`set --only {ident}`)", flush=True)
            failed += 1
            continue
        here = base / ident
        shutil.rmtree(here, ignore_errors=True)
        here.mkdir(parents=True)
        # A failure fails this start alone (E24 M4 T6, the reviewer's R6-12): the others run.
        try:
            engine_map(situation_path, sit, here)
            record = engine_game(here, [], "start")
            vx, vy, vz = sit["view"]
            common = [MAP_VIEW, "render", here / "map.h3m", "--view", f"{vx},{vy},{vz}",
                      "--live", kept, "--record", record]
            check = subprocess.run([*map(str, common), "--check"], capture_output=True,
                                   text=True)
            text = (check.stdout + check.stderr).strip()
            differs = [] if check.returncode == 0 else text.split(f"{kept}: ", 1)[-1].split("; ")
            hidden = [a for rect in sit.get("hidden", [])
                      for a in ("--hidden", ",".join(map(str, rect)))]
            run(*common, "--bugs", "original", *hidden, "--out", here / "engine.png")
            draw_ours(here / "raw.h3m", sit, kept, here / "ours.png")
            pixels = differing_pixels(here / "engine.png", here / "ours.png", panel_rects())
        except (RuntimeError, OSError) as err:
            print(f"{ident}: FAILED ({type(err).__name__}: {last_lines(err)})", flush=True)
            failed += 1
            continue
        got = {"differs": differs, "pixels": pixels}
        want = {"differs": expected.get("differs", []), "pixels": expected.get("pixels", 0)}
        verdict = "as expected" if got == want else f"NOT as expected (want {want})"
        failed += got != want
        said = "; ".join(differs) if differs else "its live part as the capture's"
        print(f"{ident}: {pixels} differing pixels; {said}; {verdict}", flush=True)
    print(f"engine: {len(entries)} starts, {failed} not as expected; under {base}")
    return 1 if failed else 0


def differing_pixels(a, b, boxes):
    """How many pixels of two viewer PNGs (the same size) differ outside `boxes`."""
    import zlib

    import numpy as np

    def pixels(path):
        data = Path(path).read_bytes()
        at, idat, width, height = 8, b"", 0, 0
        while at < len(data):
            length, kind = struct.unpack(">I4s", data[at:at + 8])
            body = data[at + 8:at + 8 + length]
            if kind == b"IHDR":
                width, height = struct.unpack(">II", body[:8])
            elif kind == b"IDAT":
                idat += body
            at += 12 + length
        rows = np.frombuffer(zlib.decompress(idat), np.uint8).reshape(height, 1 + 3 * width)
        return rows[:, 1:].reshape(height, width, 3)

    first, second = pixels(a), pixels(b)
    differ = (first != second).any(axis=2)
    for x0, y0, x1, y1 in boxes:
        differ[max(y0, 0):y1, max(x0, 0):x1] = False
    return int(differ.sum())


# The town screen's stills (E24 M7 T1b1; docs/epics/E24-design-m7.md §7.12; the runbook's "The
# town screen's stills"): their list and situations, the live parts kept, the captures' folder.
TOWN = CLIENTS / "map/town"
TOWN_SITUATIONS = TOWN / "situations"
OUT_TOWN = CLIENTS / "out/town"
# The pointer parked over the panel's picture (item 0x94) between the creature panel and the bars:
# no item's hover text, no building hovered (design §7.8).
TOWN_PARK = (233, 470)
# The frozen clock's step from the opening's click (ms), the still's moment (its first frame step
# at or past it, ms after the click) and the opening's limit.
TOWN_STEP, TOWN_STILL_AT, TOWN_OPEN_LIMIT = 10, 1000, 2000
# The town dialog's items a still keeps (design §7.5: the panel's ids, Exit, the resource bar's);
# the buildings' areas 0 to 43 are the pieces'.
TOWN_ITEMS = range(0x64, 0x8000)
# Its DEF items, whose +0x34 is their frame (design §7.5 to §7.7: the crest, the bars' slots and
# frames, the town's picture, the list's arrows, slots and frame, the split, the icons, the cells,
# Exit); another item's +0x34 is no frame (-1 kept).
TOWN_DEF_ITEMS = {0x64, *range(0x65, 0x6C), *range(0x73, 0x7A), 0x7B, 0x7D, *range(0x7E, 0x85),
                  *range(0x8C, 0x93), 0x96, 0x98, 0x99, 0x9A, 0x9B, 0x9C, 0x9D, 0x9E, 0x9F, 0xA3,
                  *range(0xA4, 0xAC), 0x7800}


def town_digest(cap):
    """A town still's digest: its 5-6-5 screen's SHA-256, the first 16 hexadecimal digits."""
    return hashlib.sha256(np.ascontiguousarray(cap, dtype="<u2").tobytes()).hexdigest()[:16]


# The town's view: the screen's top 374 rows (design §7.1), the panel below them.
TOWN_VIEW_ROWS = 374


def town_view_digest(cap):
    """A town still's view digest (E24 M7 T2a): `town_digest` of its screen with the panel's rows
    (`TOWN_VIEW_ROWS` on) set to 0, what ours is compared over while it draws the view alone."""
    pix = np.array(cap, dtype="<u2", copy=True)
    pix[TOWN_VIEW_ROWS:] = 0
    return town_digest(pix)


def town_open(game, mem, index):
    """The town `index` (Red's, selected) opened at the frozen clock (E24 M7 T1b1): its row of
    the town list clicked again (h3adv.open_town_screen's click), the pointer parked; then the
    clock stepped TOWN_STEP at a time through the opening's fades (window_manager_state's three
    50 ms steps out and in, design §7.9) until the town screen's first frame step ran (its
    deadline past the one init set, the town dialog the topmost); the pointer moved off and back
    so that the screen's hover runs over the park (the status bar emptied, no building hovered).
    Returns the opening's time on the clock (the click's) and the clock's time now."""
    t0 = town_click(game, mem, index)
    now = t0
    while True:
        town = mem.town_screen()
        if (town and town["town"] == index and h3adv.screen_kind(mem) == "town"
                and mem.map_due()[1] > t0 + 150):
            break
        if now - t0 > TOWN_OPEN_LIMIT:
            raise TimeoutError(f"town {index}: its screen not shown {now - t0} ms after the click "
                               f"({h3adv.screen_kind(mem)}, {town and town['town']})")
        now = game.clock(f"step {TOWN_STEP}")
    game.move(TOWN_PARK[0] + 1, TOWN_PARK[1])
    time.sleep(0.2)
    game.move(*TOWN_PARK)
    h3adv.wait_for(lambda: mem.town_screen()["hovered"] == -1 and town_status(mem) == "",
                   lambda: f"the town screen's hover over the park ({mem.town_screen()['hovered']}, "
                           f"{town_status(mem)!r})")
    return t0, now


def town_click(game, mem, index, fixed=False):
    """The click that opens the town `index` (Red's, selected) at the frozen clock (E24 M7 T1b1,
    T1b2a): its row of the town list clicked again (h3adv.open_town_screen's click), the pointer
    parked (TOWN_PARK). `fixed` (a sequence's, T1b2a): before the click the map's objects' frame
    steps 0, its palette tick and redraw due at the click's time and run there, the mouse poll's
    grid from it (as `frames` fixes a map sequence's 0: the map's last screen, faded out by the
    opening, and the cursor's times the same in every run). Returns the click's time."""
    colour = mem.current_player()
    towns = mem.town_list(colour)
    lx, ly, step, rows = h3adv.TOWN_LIST
    row = towns.index(index)
    if mem.kingdom(colour)["selected"] != [2, row]:
        raise RuntimeError(f"town {index} is not the selected one")
    # The selected town's row as select_town leaves the list (scrolled down to it when the list
    # is longer than its rows).
    t0 = game.clock("freeze")
    if fixed:
        h3adv.wait_for(lambda: min(mem.map_due()) > t0,
                       lambda: f"the deadlines past the frozen clock at {t0} ({mem.map_due()})")
        mem.write_frame_steps(0)
        mem.write_u32(h3mem.PALETTE_TICK_TIME, t0)
        mem.write_u32(h3mem.FRAME_DEADLINE, t0)
        mem.align_mouse_poll(t0)
        h3adv.wait_for(lambda: min(mem.map_due()) > t0,
                       lambda: f"the tick and the redraw at the click's {t0} ({mem.map_due()})")
    game.click(lx, ly + step * (min(row, rows - 1) if len(towns) > rows else row), 0.3)
    game.move(*TOWN_PARK)
    return t0


def town_status(mem):
    """The town screen's status bar's text (item 0x97), "" for none."""
    item = next((i for i in mem.dialog_items() if i["id"] == 0x97), None)
    return (item and item["text"]) or ""


def town_capture(entry, out, keep=False):
    """One town still (E24 M7 T1b1): the situation staged (`stage`), its town selected
    (h3adv.select_town), opened at the frozen clock (`town_open`), the clock stepped TOWN_STEP at a
    time to the first frame step at or past TOWN_STILL_AT after the click (the pieces' counters
    read before it: the screen shows those), the screen dumped (`town.xwd`) and checked unchanged,
    the live part written (`town.toml`). Returns the screen and the live part's text."""
    path = TOWN_SITUATIONS / f"{entry['situation']}.toml"
    game, mem, sit, _ = stage(path, out)
    try:
        x, y = entry["town"]
        town = mem.town_at(x - 2, y, 0)
        if town is None or town["owner"] != mem.current_player():
            raise ValueError(f"{entry['id']}: no town of Red's anchored at {entry['town']}")
        h3adv.select_town(game, mem, town["index"])
        game.clock("step 100")
        t0, now = town_open(game, mem, town["index"])
        while True:
            due = mem.map_due()[1]
            if due - t0 >= TOWN_STILL_AT and now + TOWN_STEP >= due:
                shown = mem.town_screen()
                now = game.clock(f"step {TOWN_STEP}")
                h3adv.wait_for(lambda: mem.map_due()[1] > now,
                               lambda: f"the frame step at {now} ({mem.map_due()[1]})")
                break
            now = game.clock(f"step {TOWN_STEP}")
        cap = game.settled()
        game.dump(out / "town.xwd")
        if not np.array_equal(h3drive.xwd565((out / "town.xwd").read_bytes()), cap):
            raise RuntimeError("the town screen changed at the frozen clock")
        live = town_live(mem, sit, town["index"], shown, now - t0, town_digest(cap),
                         view=town_view_digest(cap))
        (out / "town.toml").write_text(live)
    finally:
        if not keep:
            game.stop()
    return cap, live


def town_live(mem, sit, index, shown, at, digest, what="the still (h3map.py town)", view=None):
    """A town still's live part (E24 M7 T1b1; numbers and labels only, ADR-0009): the still's
    time after the click and digest (with `view`, its view's digest too: `town_view_digest`, E24
    M7 T2a); the town's record (owner, faction, the buildings standing and
    every built, the garrison and its heroes, the visitor, the boat's spot, the Portal's creature,
    the external dwellings; since E24 M7 T2c2b the available creatures and the Mystic Pond's draw);
    the screen as the manager held it before the step the screen shows (`shown`: the
    pieces [building, shown, frames, counter, x, y] with the counters that step drew, the hovered
    building, the list's top and the shown town's place, the cells' creatures, the split mode) and
    the pieces' counters after it; the bars' armies by slot; the town dialog's items from 0x64
    by id ([id, state, frame, label]: a DEF item's frame, -1 another's; h3lod.label of a text
    with the situation's own names); the pointer."""
    record = mem.town_record(index)
    after = mem.town_screen()
    names = [t["name"] for t in sit.get("towns", []) if "name" in t]

    def hero_army(hero):
        return mem.army_slots(mem.hero_record(hero) + h3mem.ARMY) if hero >= 0 else []

    garrison_hero, visitor = record["garrison_hero"], record["visiting_hero"]
    items = sorted([i["id"], i["state"], i["frame"] if i["id"] in TOWN_DEF_ITEMS else -1,
                    h3lod.label(i["text"], own=names) if i["text"] else ""]
                   for i in mem.dialog_items() if i["id"] in TOWN_ITEMS)
    live = {"at": at, "digest": json.dumps(digest),
            **({"view": json.dumps(view)} if view is not None else {}), "town": index,
            "owner": record["owner"], "faction": record["faction"],
            "standing": record["built"], "every_built": record["every_built"],
            "garrison": record["army"], "garrison_hero": garrison_hero,
            "garrison_hero_army": hero_army(garrison_hero), "visitor": visitor,
            "visitor_army": hero_army(visitor), "spot": record["spot"], "portal": record["portal"],
            "dwellings": record["dwellings"],
            # E24 M7 T2c2b (design §7.18): a dwelling's popup's available count (i16[14] +0x16 by
            # the creature's index) and the Mystic Pond's week line ([amount, resource]).
            "recruits": record["recruits"], "pond": record["pond"],
            "pieces": json.dumps(shown["pieces"]),
            "stepped": [p[3] for p in after["pieces"]],
            "hovered": shown["hovered"], "top": shown["top"], "place": shown["place"],
            "cells": shown["cells"], "split": shown["split"],
            "items": json.dumps(items), "pointer": mem.cursor()[2:]}
    return (f"# The original's town screen at {what}.\n"
            + "".join(f"{key} = {value}\n" for key, value in live.items()))


def run_town(rest):
    """`town` (E24 M7 T1b1): every still of clients/map/town/set.toml (or one), as `set` runs the
    map's: a failure shown once more, each digest against the one recorded, the live part kept
    when as recorded or new."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_TOWN
    entries = tomllib.loads((TOWN / "set.toml").read_text())["still"]
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no town still `{only}` in clients/map/town/set.toml")
    changed = 0
    for e in entries:
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            for attempt in (1, 2):
                try:
                    cap, _ = town_capture(e, out, "--keep" in rest)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
        except Exception as err:  # noqa: BLE001 (any failure fails this still alone)
            changed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        digest, recorded = town_digest(cap), e.get("digest")
        verdict = "new" if recorded is None else ("ok" if digest == recorded else "CHANGED")
        changed += verdict != "ok"
        print(f"{e['id']}: {digest} (recorded {recorded}) {verdict}", flush=True)
        if verdict == "CHANGED":
            print(f"{e['id']}: not as recorded, `kept/` left as it was", flush=True)
            continue
        kept = TOWN / "kept" / f"{e['id']}.toml"
        kept.parent.mkdir(exist_ok=True)
        shutil.copy(out / "town.toml", kept)
    return 1 if changed else 0


# E24 M7 T4b1 (design §7.25, §7.26): the hall and a building's dialog as stills. Their items are
# DEF pictures (the bars 400 + k, the pictures 700 + k, the marks 800 + k, the build dialog's
# picture 2 and its resources) and DEF buttons (Exit 0x7800, Build 0x7802, Cancel 0x7801): their
# frames kept. The status texts: the hall's item 502, the build dialog's 7. The hall's park, off
# every slot (the background: "Hall Options"), and the dialog's, beside it (its own hover: none).
HALL_SET = TOWN / "hall.toml"
OUT_HALL = CLIENTS / "out/hall"
HALL_DEF_VTABLES = {h3mem.PICTURE_VTABLE, 0x63BB54}
# E24 M7 T6a2 (design §7.37): the town's services' dialogs keep the frames of the Transformer's
# slots (transformer_slot_vtable) and of their buttons (a custom button's vtable) too; the
# Blacksmith's machine (its item 6) steps on the frame deadline as the fort's creatures do.
SERVICE_DEF_VTABLES = {*HALL_DEF_VTABLES, 0x64165C, 0x63BBBC}
SMITH_MACHINE = 6
# E24 M7 T6e1: the Shipyard's boat dialog's boat (`h3_ui::shipyard::BOAT`).
SHIPYARD_BOAT = 6
HALL_STATUS, BUILD_STATUS = 502, 7
HALL_PARK, BUILD_PARK = (790, 300), (100, 300)
HALL_HOVER_WAIT = 0.4
HALL_POINTER_STEP, HALL_POINTER_STEPS = 10, 20


HALL_KEYS = {"id", "situation", "town", "digest", "hovers", "slot", "right", "dialog_hovers",
             "pointer"}


def check_hall_entry(entry):
    """A hall still's mistakes refused (E24 M7 T4b1): an unknown key, `right` or `dialog_hovers`
    without `slot`, `dialog_hovers` or `pointer` with `right` (the popup holds the pointer over
    the slot), a point off the screen."""
    unknown = set(entry) - HALL_KEYS
    if unknown:
        raise ValueError(f"{entry.get('id')}: unknown keys {sorted(unknown)}")
    if ("right" in entry or "dialog_hovers" in entry) and "slot" not in entry:
        raise ValueError(f"{entry['id']}: `right` and `dialog_hovers` need a `slot`")
    if entry.get("right") and ("dialog_hovers" in entry or "pointer" in entry):
        raise ValueError(f"{entry['id']}: the popup holds the pointer over its slot")
    points = [*entry.get("hovers", []), *entry.get("dialog_hovers", []),
              *([entry["pointer"]] if "pointer" in entry else [])]
    if any(not (0 <= x < 800 and 0 <= y < 600) for x, y in points):
        raise ValueError(f"{entry['id']}: a point off the screen")


def hall_items(items, own):
    """A dialog's items as the hall's stills keep them (numbers and labels only, ADR-0009), in
    the dialog's order: [id, state, frame, label, x, y, width, height], a DEF item's frame (a
    picture or a button, HALL_DEF_VTABLES), -1 another's; a text's `hall_label`."""
    return [[i["id"], i["state"], i["frame"] if i["vtable"] in HALL_DEF_VTABLES else -1,
             hall_label(i["text"], own) if i["text"] else "", *i["box"]] for i in items]


def hall_label(text, own=()):
    """A hall's or a build dialog's text as a label (E24 M7 T4b1): `h3lod.label` with HallInfo's
    lines among the formats and the buildings' names among the pieces (`h3lod.label`'s `hall`)."""
    return h3lod.label(text, own=own, hall=True)


def hall_status(mem, item):
    """The text of the topmost dialog's status item `item`, "" for none."""
    found = next((i for i in mem.dialog_items() if i["id"] == item), None)
    return (found and found["text"]) or ""


def hall_hovers(game, mem, points, item, own):
    """Each point's status text (E24 M7 T4b1): the pointer moved there, the text read after
    HALL_HOVER_WAIT; [x, y, label] each."""
    out = []
    for point in points:
        game.move(*point)
        time.sleep(HALL_HOVER_WAIT)
        out.append([*point, hall_label(hall_status(mem, item), own)])
    return out


def hall_pointer(game, mem, point):
    """The pointer at `point` and drawn there (E24 M7 T4b1): the hover answers the move at once,
    but the cursor is drawn at the mouse poll's (a 33 ms grid of the clock, its x even), so the
    frozen clock is stepped HALL_POINTER_STEP at a time until the cursor stands there (nothing in
    the hall or a building's dialog runs on the clock)."""
    game.move(*point)
    want = [point[0] & ~1, point[1]]
    for _ in range(HALL_POINTER_STEPS):
        if mem.cursor()[2:] == want:
            break
        game.clock(f"step {HALL_POINTER_STEP}")
        time.sleep(0.05)
    else:
        raise RuntimeError(f"the cursor not drawn at {point} ({mem.cursor()[2:]})")
    time.sleep(HALL_HOVER_WAIT)


def hall_capture(entry, out, keep=False):
    """One hall still (E24 M7 T4b1): the situation staged and its town opened as a town still
    (`town_open`), the hall opened at the frozen clock (h3adv.open_hall), its `hovers` read; with
    `slot` the building's dialog opened (h3adv.open_slot; with `right` a right press held over
    the slot's picture: the popup) and its `dialog_hovers` read; the pointer moved to `pointer`
    (else the park), the screen dumped (`hall.xwd`) and checked unchanged, the live part written
    (`hall.toml`); a held press released. Returns the screen and the live part's text."""
    check_hall_entry(entry)
    path = TOWN_SITUATIONS / f"{entry['situation']}.toml"
    game, mem, sit, _ = stage(path, out)
    held = False
    try:
        x, y = entry["town"]
        town = mem.town_at(x - 2, y, 0)
        if town is None or town["owner"] != mem.current_player():
            raise ValueError(f"{entry['id']}: no town of Red's anchored at {entry['town']}")
        own = [t["name"] for t in sit.get("towns", []) if "name" in t]
        h3adv.select_town(game, mem, town["index"])
        game.clock("step 100")
        t0, _ = town_open(game, mem, town["index"])
        h3adv.open_hall(game, mem)
        hall_dialog = mem.dialog()
        hovers = hall_hovers(game, mem, entry.get("hovers", []), HALL_STATUS, own)
        dialog_hovers = []
        park = HALL_PARK
        if "slot" in entry:
            if entry.get("right"):
                slot = h3adv.hall_slot(mem, entry["slot"])
                if slot is None:
                    raise RuntimeError(f"{entry['id']}: no slot shows {entry['slot']}")
                point = h3adv.item_centre(mem, h3adv.HALL_SLOT + slot)
                give_town_input(game, "rpress", point)
                held = True
                h3adv.wait_for(lambda: h3adv.screen_kind(mem) == "build",
                               lambda: f"{entry['id']}: the popup of {entry['slot']} "
                                       f"({h3adv.screen_kind(mem)})", 5.0)
                hall_pointer(game, mem, point)
            else:
                h3adv.open_slot(game, mem, entry["slot"])
                dialog_hovers = hall_hovers(game, mem, entry.get("dialog_hovers", []),
                                            BUILD_STATUS, own)
                park = BUILD_PARK
        if not held:
            hall_pointer(game, mem, entry.get("pointer", park))
        cap = game.settled()
        game.dump(out / "hall.xwd")
        if not np.array_equal(h3drive.xwd565((out / "hall.xwd").read_bytes()), cap):
            raise RuntimeError("the hall's screen changed at the frozen clock")
        record = mem.town_record(town["index"])
        player = mem.player(mem.current_player())
        build = ([] if "slot" not in entry
                 else hall_items(mem.dialog_items(), own))
        hall = hall_items(mem.dialog_items(hall_dialog) if build else mem.dialog_items(), own)
        live = {"digest": json.dumps(town_digest(cap)), "town": town["index"],
                "owner": record["owner"], "faction": record["faction"],
                "standing": record["built"], "every_built": record["every_built"],
                "mark": record["mark"], "spot": record["spot"],
                "resources": list(player["resources"].values()), "hall": json.dumps(hall),
                "build": json.dumps(build), "hovers": json.dumps(hovers),
                "dialog_hovers": json.dumps(dialog_hovers), "pointer": mem.cursor()[2:]}
        text = ("# The original's hall at the still (h3map.py hall).\n"
                + "".join(f"{key} = {value}\n" for key, value in live.items()))
        (out / "hall.toml").write_text(text)
    finally:
        if held:
            h3drive.run("xdotool", "mouseup", "3")
        if not keep:
            game.stop()
    return cap, text


def run_hall(rest):
    """`hall` (E24 M7 T4b1): every still of clients/map/town/hall.toml (or one), as `town` runs
    the town screen's: a failure shown once more, each digest against the one recorded, the live
    part kept as kept/hall-<id>.toml when as recorded or new."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_HALL
    entries = tomllib.loads(HALL_SET.read_text())["still"]
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no hall still `{only}` in clients/map/town/hall.toml")
    changed = 0
    for e in entries:
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            for attempt in (1, 2):
                try:
                    cap, _ = hall_capture(e, out, "--keep" in rest)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
        except Exception as err:  # noqa: BLE001 (any failure fails this still alone)
            changed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        digest, recorded = town_digest(cap), e.get("digest")
        verdict = "new" if recorded is None else ("ok" if digest == recorded else "CHANGED")
        changed += verdict != "ok"
        print(f"{e['id']}: {digest} (recorded {recorded}) {verdict}", flush=True)
        if verdict == "CHANGED":
            print(f"{e['id']}: not as recorded, `kept/` left as it was", flush=True)
            continue
        shutil.copy(out / "hall.toml", TOWN / "kept" / f"hall-{e['id']}.toml")
    return 1 if changed else 0

# E24 M7 T5b (design §7.31, §7.32): the fort's window and the Mage Guild's as stills, opened by a
# click on their building over a town still's screen. Their status items (the fort's 138, the
# guild's 3), their parks off every row, label and scroll (the title; the background under the
# first level's scrolls: both hover empty). The fort's rows' creatures are DEF items without an id
# that its procedure steps (the window's +0x68 to +0x84: their group +0x38 and frame +0x34 kept).
FORT_SET, GUILD_SET = TOWN / "fort.toml", TOWN / "guild.toml"
OUT_FORT, OUT_GUILD = CLIENTS / "out/fort", CLIENTS / "out/guild"
WINDOW_STATUS = {"fort": 138, "guild": 3}
WINDOW_PARK = {"fort": (400, 10), "guild": (400, 525)}
FORT_CREATURES, FORT_PORTAL_CREATURE, FORT_ROWS_FLAG = 0x68, 0x84, 0x60
CREATURE_GROUP = 0x38
WINDOW_PRESS_WAIT = 3.0
WINDOW_KEYS = {"id", "situation", "town", "digest", "opens", "sequence", "hovers", "press", "right",
               "press_opens", "pointer", "seed"}


def check_window_entry(entry, kind):
    """A fort's or guild's still's mistakes refused (E24 M7 T5b): an unknown key, `opens` neither
    the window nor a message (the guild's book offer), `right` or `press_opens` without `press`,
    `pointer` with `right` (the held press holds the pointer), hovers or a press over a message,
    a point off the screen."""
    unknown = set(entry) - WINDOW_KEYS
    if unknown:
        raise ValueError(f"{entry.get('id')}: unknown keys {sorted(unknown)}")
    if entry.get("opens", kind) not in (kind, "message"):
        raise ValueError(f"{entry['id']}: `opens` is `{kind}` or `message`")
    if ("right" in entry or "press_opens" in entry) and "press" not in entry:
        raise ValueError(f"{entry['id']}: `right` and `press_opens` need a `press`")
    if entry.get("right") and "pointer" in entry:
        raise ValueError(f"{entry['id']}: the held press holds the pointer")
    if entry.get("opens", kind) != kind and ("hovers" in entry or "press" in entry):
        raise ValueError(f"{entry['id']}: hovers and a press are the window's")
    points = [*entry.get("hovers", []), *([entry["press"]] if "press" in entry else []),
              *([entry["pointer"]] if "pointer" in entry else [])]
    if any(not (0 <= x < 800 and 0 <= y < 600) for x, y in points):
        raise ValueError(f"{entry['id']}: a point off the screen")


def window_label(text, own=()):
    """A fort's or guild's text as a label (E24 M7 T5b): `h3lod.label` with the hall's records,
    CastInfo's lines and the spells' descriptions (`h3lod.label`'s `hall = "window"`)."""
    return h3lod.label(text, own=own, hall="window")


def window_items(items, own):
    """A window's items as its stills keep them (numbers and labels only, ADR-0009), in the
    dialog's order: [id, state, frame, label, x, y, width, height] as `hall_items`, a text's
    `window_label`."""
    return [[i["id"], i["state"], i["frame"] if i["vtable"] in HALL_DEF_VTABLES else -1,
             window_label(i["text"], own) if i["text"] else "", *i["box"]] for i in items]


def window_hovers(game, mem, points, item, own):
    """Each point's status text over a window (E24 M7 T5b): as `hall_hovers`, `window_label`."""
    out = []
    for point in points:
        game.move(*point)
        time.sleep(HALL_HOVER_WAIT)
        found = next((i for i in mem.dialog_items() if i["id"] == item), None)
        out.append([*point, window_label((found and found["text"]) or "", own)])
    return out


def fort_creatures(mem, dialog):
    """The fort's rows' creature DEF items (E24 M7 T5b; design §7.31: the window's +0x68 to +0x80,
    and +0x84 with eight rows, the window's byte +0x60): [group, frame] each, in the rows' order."""
    at = dialog["at"]
    rows = 8 if mem.read(at + FORT_ROWS_FLAG, 1)[0] else 7
    items = [mem.u32(at + FORT_CREATURES + 4 * k) for k in range(7)]
    if rows == 8:
        items.append(mem.u32(at + FORT_PORTAL_CREATURE))
    return [[mem.i32(item + CREATURE_GROUP), mem.i32(item + h3mem.PICTURE_FRAME)]
            for item in items]


def window_capture(entry, out, kind, keep=False):
    """One fort's or guild's still (E24 M7 T5b): the situation staged and its town opened as a
    town still (`town_open`), the window opened by a click on its building at the frozen clock
    (h3adv.open_window; `opens = "message"`: the guild's spell book offer, a box over the town
    screen; `seed` the new game's, the guild's spells the start's draw), its `hovers` read (the status item, WINDOW_STATUS); with `press` a left click there
    (`right`: a right press held) and what it opened (`press_opens`, checked when given: the hire
    over the fort, a spell's box over the guild); the pointer at `pointer` (else the park), the
    screen dumped (`window.xwd`) and checked unchanged, the live part written (`window.toml`); a
    held press released. Returns the screen and the live part's text."""
    check_window_entry(entry, kind)
    path = TOWN_SITUATIONS / f"{entry['situation']}.toml"
    # `seed` the new game's generator's: the guild's spells are the start's draw.
    game, mem, sit, _ = stage(path, out, seed=entry.get("seed"))
    held = False
    try:
        x, y = entry["town"]
        town = mem.town_at(x - 2, y, 0)
        if town is None or town["owner"] != mem.current_player():
            raise ValueError(f"{entry['id']}: no town of Red's anchored at {entry['town']}")
        own = [t["name"] for t in sit.get("towns", []) if "name" in t]
        h3adv.select_town(game, mem, town["index"])
        game.clock("step 100")
        town_open(game, mem, town["index"])
        opens = entry.get("opens", kind)
        h3adv.open_window(game, mem, kind, opens)
        window = mem.dialog() if opens == kind else None
        hovers = window_hovers(game, mem, entry.get("hovers", []), WINDOW_STATUS[kind], own)
        pressed = None
        if "press" in entry:
            point = entry["press"]
            if entry.get("right"):
                give_town_input(game, "rpress", point)
                held = True
            else:
                game.click(*point, 0.3)
            end = time.monotonic() + WINDOW_PRESS_WAIT
            while time.monotonic() < end and h3adv.screen_kind(mem) == kind:
                time.sleep(0.1)
            h3adv.quiet_screen(game)
            pressed = h3adv.screen_kind(mem)
            if "press_opens" in entry and pressed != entry["press_opens"]:
                raise RuntimeError(f"{entry['id']}: the press opened {pressed}, "
                                   f"{entry['press_opens']} expected")
        if not held:
            hall_pointer(game, mem, entry.get("pointer", WINDOW_PARK[kind] if window
                                              else h3adv.PARK))
        cap = game.settled()
        game.dump(out / "window.xwd")
        if not np.array_equal(h3drive.xwd565((out / "window.xwd").read_bytes()), cap):
            raise RuntimeError(f"the {kind}'s screen changed at the frozen clock")
        record = mem.town_record(town["index"])
        player = mem.player(mem.current_player())
        over_kind = h3adv.screen_kind(mem)
        over = ([] if window is not None and over_kind == kind
                else window_items(mem.dialog_items(), own))
        items = ([] if window is None
                 else window_items(mem.dialog_items(window) if over else mem.dialog_items(), own))
        live = {"digest": json.dumps(town_digest(cap)), "town": town["index"],
                "owner": record["owner"], "faction": record["faction"],
                "standing": record["built"], "every_built": record["every_built"],
                "recruits": record["recruits"], "portal": record["portal"],
                "guild_level": record["guild_level"], "guild_counts": record["guild_counts"],
                "guild_slots": json.dumps(record["guild_slots"]),
                "garrison_hero": record["garrison_hero"], "visitor": record["visiting_hero"],
                "resources": list(player["resources"].values()), "window": json.dumps(items),
                **({"creatures": json.dumps(fort_creatures(mem, window))}
                   if kind == "fort" and window is not None else {}),
                "hovers": json.dumps(hovers),
                **({"pressed": json.dumps(pressed)} if pressed is not None else {}),
                "over_kind": json.dumps(over_kind if over else ""), "over": json.dumps(over),
                "over_pictures": json.dumps([[p["def"], p["frame"],
                                              window_label(p["text"], own) if p["text"] else ""]
                                             for p in mem.dialog_pictures()] if over else []),
                "pointer": mem.cursor()[2:]}
        text = (f"# The original's {kind} window at the still (h3map.py {kind}).\n"
                + "".join(f"{key} = {value}\n" for key, value in live.items()))
        (out / "window.toml").write_text(text)
    finally:
        if held:
            h3drive.run("xdotool", "mouseup", "3")
        if not keep:
            game.stop()
    return cap, text


def run_window(rest, kind):
    """`fort`, `guild` (E24 M7 T5b): every still of clients/map/town/<kind>.toml (or one), as
    `hall` runs the hall's: a failure shown once more, each digest against the one recorded, the
    live part kept as kept/<kind>-<id>.toml when as recorded or new."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = (Path(rest[rest.index("--out") + 1]) if "--out" in rest
            else OUT_FORT if kind == "fort" else OUT_GUILD)
    path = FORT_SET if kind == "fort" else GUILD_SET
    entries = tomllib.loads(path.read_text())["still"]
    for e in entries:
        check_window_entry(e, kind)
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no {kind} still `{only}` in clients/map/town/{kind}.toml")
    changed = 0
    for e in entries:
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            for attempt in (1, 2):
                try:
                    cap, _ = window_capture(e, out, kind, "--keep" in rest)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
        except Exception as err:  # noqa: BLE001 (any failure fails this still alone)
            changed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        digest, recorded = town_digest(cap), e.get("digest")
        verdict = "new" if recorded is None else ("ok" if digest == recorded else "CHANGED")
        changed += verdict != "ok"
        print(f"{e['id']}: {digest} (recorded {recorded}) {verdict}", flush=True)
        if verdict == "CHANGED":
            print(f"{e['id']}: not as recorded, `kept/` left as it was", flush=True)
            continue
        shutil.copy(out / "window.toml", TOWN / "kept" / f"{kind}-{e['id']}.toml")
    return 1 if changed else 0



# E24 M7 T6b2 (docs/epics/E24-design-m7.md §7.41, §7.42): the Thieves' Guild's window as stills,
# opened from the map's Den of Thieves (`opens = "den"`: Red's one hero stepped onto it by an arrow
# key, `step`, ADVEVENT 142's box closed by Enter: the window at 99) or from a town's Tavern
# (`opens = "tavern"`: the town at `town` opened as a fort's still opens it, its Tavern clicked
# where the hover names it and the tavern dialog's button 11: the window at Red's taverns' count);
# since E24 M6 T6c2b (docs/epics/E24-design-m6.md §6.36) from a map Tavern (`opens =
# "map-tavern"`: Red's one hero stepped onto its entrance by `step`, the tavern dialog's button 11:
# the window at Red's taverns' count too, which a map Tavern does not add to).
# `seed` the new game's (the computers' tactics are its draws). Its status item 41; its park over
# the window's resource bar (the hover empty). Its texts labelled with the services' set
# (JKTEXT's records, ArrayTxt's tactics and skills' descriptions, the names).
THIEVES_SET, OUT_THIEVES = TOWN / "thieves.toml", CLIENTS / "out/thieves"
THIEVES_STATUS, THIEVES_PARK, THIEVES_BUTTON = 41, (400, 590), 11
# The players out of the game (game +0x1F636 by colour, a byte each: thieves_guild_fill hides
# their columns; an absent colour is out).
THIEVES_OUT_OF_GAME = 0x1F636
THIEVES_OPENS = ("den", "tavern", "map-tavern")
# What a press over the window may open (`press_opens`): nothing (another player's column, a
# left press), a skill's description held (`message`), the own best hero's screen held (`hero`),
# the own best creature's dialog held (`creature`).
THIEVES_PRESS_OPENS = ("thieves", "message", "hero", "creature")
THIEVES_KEYS = {"id", "situation", "opens", "step", "town", "seed", "hovers", "press", "right",
                "press_opens", "pointer", "digest", "engine_seed", "drawn_rows"}


def check_thieves_entry(entry):
    """A Thieves' Guild still's mistakes refused (E24 M7 T6b2): an unknown key, `opens` not one
    of THIEVES_OPENS, a Den or a map Tavern without its `step` (an arrow) or with a `town`, a
    town's Tavern without its `town` or with a `step`, `right` or `press_opens` without `press`, a
    `press_opens` the window cannot open, `pointer` with `right` (the held press holds the
    pointer), a point off the screen; ours' keys (E24 M7 T9): an `engine_seed` not a whole number,
    `drawn_rows` not rows of the window (0 to 8)."""
    unknown = set(entry) - THIEVES_KEYS
    if unknown:
        raise ValueError(f"{entry.get('id')}: unknown keys {sorted(unknown)}")
    opens = entry.get("opens")
    if opens not in THIEVES_OPENS:
        raise ValueError(f"{entry.get('id')}: `opens` is one of {', '.join(THIEVES_OPENS)}")
    if opens in ("den", "map-tavern") and (entry.get("step") not in ARMY_STEPS
                                           or "town" in entry):
        raise ValueError(f"{entry['id']}: a Den or a map Tavern takes a `step` "
                         f"({', '.join(ARMY_STEPS)}), no `town`")
    if opens == "tavern" and ("town" not in entry or "step" in entry):
        raise ValueError(f"{entry['id']}: a Tavern takes its `town`, no `step`")
    if ("right" in entry or "press_opens" in entry) and "press" not in entry:
        raise ValueError(f"{entry['id']}: `right` and `press_opens` need a `press`")
    if entry.get("press_opens", "thieves") not in THIEVES_PRESS_OPENS:
        raise ValueError(f"{entry['id']}: `press_opens` is one of "
                         f"{', '.join(THIEVES_PRESS_OPENS)}")
    if entry.get("right") and "pointer" in entry:
        raise ValueError(f"{entry['id']}: the held press holds the pointer")
    if not (type(entry.get("engine_seed", 0)) is int and entry.get("engine_seed", 0) >= 0):
        raise ValueError(f"{entry['id']}: `engine_seed` is a whole number")
    if any(type(row) is not int or not 0 <= row < 9 for row in entry.get("drawn_rows", [])):
        raise ValueError(f"{entry['id']}: `drawn_rows` are rows of the window (0 to 8)")
    points = [*entry.get("hovers", []), *([entry["press"]] if "press" in entry else []),
              *([entry["pointer"]] if "pointer" in entry else [])]
    if any(not (0 <= x < 800 and 0 <= y < 600) for x, y in points):
        raise ValueError(f"{entry['id']}: a point off the screen")


def thieves_label(text, own=()):
    """A Thieves' Guild's text as a label (E24 M7 T6b2): `h3lod.label` with the services' set
    (JKTEXT's records among the formats)."""
    return h3lod.label(text, own=own, hall="services")


def thieves_items(mem, items, own):
    """A Thieves' Guild window's items as its stills keep them (numbers and labels only,
    ADR-0009), in the dialog's order: [id, state, frame, picture, label, x, y, width, height]:
    a DEF picture's or button's frame (else -1), a DEF's or PCX's name (else ""), a text's
    `thieves_label`."""
    return [[i["id"], i["state"], i["frame"] if i["vtable"] in HALL_DEF_VTABLES else -1,
             h3adv.def_name(mem, i),
             thieves_label(i["text"], own) if i["text"] else "", *i["box"]] for i in items]


def thieves_guild_parts(guild):
    """The guild as `h3adv.guild_state` read it, as a still keeps it (TOML arrays): `columns` the
    columns' colours; `rows` [row, place, [colour, …]] by row and place, the colours in the
    dialog's item order (the reverse of their drawing); `parts` per column [colour, hero type
    (-1 none), [attack, defense, power, knowledge] (none: []), the tactic's record ("" none), the
    creature (-1 none)]."""
    rows = [[int(row), int(place), colours] for row, places in guild["rows"].items()
            for place, colours in places.items()]
    parts = [[p["colour"], -1 if p.get("hero") is None else p["hero"],
              [int(k) for k in p.get("skills", [])], p.get("tactic", ""),
              p.get("creature", -1)] for p in guild["parts"]]
    return {"columns": json.dumps(guild["columns"]), "rows": json.dumps(sorted(rows)),
            "parts": json.dumps(parts)}


def thieves_open_tavern(game, mem):
    """E24 M7 T6b2: on the town screen, the shown Tavern (5, or the Castle's Brotherhood 22 over
    it) clicked where its hover names it (`h3adv.hovered_point`), the tavern dialog waited for,
    then its Thieves' Guild button (11) clicked at its box's middle (`thieves_guild_button`)."""
    shown = [i for i in mem.dialog_items() if i["id"] in h3adv.TAVERN_BUILDINGS
             and i["state"] & 0x6 == 0x6]
    if len(shown) != 1:
        raise RuntimeError(f"the town screen shows {len(shown)} Taverns")
    point = h3adv.hovered_point(game, mem, shown[0]["id"], shown[0]["box"])
    h3adv.town_click(game, mem, point, "tavern", f"the Tavern {shown[0]['id']} (at {point})")
    thieves_guild_button(game, mem)


def thieves_guild_button(game, mem):
    """E24 M7 T6b2 (since E24 M6 T6c2b apart, the map Tavern's way too): the tavern dialog's
    Thieves' Guild button (11) clicked at its box's middle, the pointer parked."""
    button = next((i for i in mem.dialog_items() if i["id"] == THIEVES_BUTTON), None)
    if button is None:
        raise RuntimeError("the tavern dialog has no Thieves' Guild button")
    x, y, width, height = button["box"]
    game.click(x + width // 2, y + height // 2, 0.5)
    game.move(*h3adv.PARK)


def thieves_capture(entry, out, keep=False):
    """One Thieves' Guild still (E24 M7 T6b2): the situation staged, the window opened from the
    Den or the Tavern (THIEVES_OPENS), the clock frozen once it shows; the guild as it shows
    (`h3adv.guild_state`: each row's places with their flags' colours in the window's order, the
    columns' colours, each column's parts) and the players in the game read; its `hovers` read (the
    status item, THIEVES_STATUS); with `press` a left press there (`right`: a right press held)
    and what it opened (`press_opens`, checked when given); the pointer at `pointer` (else the
    park), the screen dumped (`thieves.xwd`) and checked unchanged, the live part written
    (`thieves.toml`): the guild, the players, the window's items (and, over it, the box or dialog
    the press opened); a held press released. Returns the screen and the live part's text."""
    check_thieves_entry(entry)
    path = TOWN_SITUATIONS / f"{entry['situation']}.toml"
    game, mem, sit, _ = stage(path, out, seed=entry.get("seed"))
    held = False
    try:
        own = ([t["name"] for t in sit.get("towns", []) if "name" in t]
               + [h["name"] for h in sit.get("heroes", []) if "name" in h])
        if entry["opens"] in ("den", "map-tavern"):
            player = mem.player(mem.current_player())
            if len(player["heroes"]) != 1:
                raise ValueError(f"{entry['id']}: Red has {len(player['heroes'])} heroes, not one")
            game.move(*h3adv.PARK)
            game.key(ARMY_STEPS[entry["step"]], 0.5)
            shows = "message" if entry["opens"] == "den" else "tavern"
            h3adv.wait_for(lambda: h3adv.screen_kind(mem) == shows,
                           lambda: f"{entry['id']}: the {shows} ({h3adv.screen_kind(mem)})",
                           limit=15.0)
            time.sleep(0.5)
            if entry["opens"] == "den":
                game.key("Return", 0.5)
            else:
                # E24 M6 T6c2b: the map Tavern's dialog, its button 11 (its clip running).
                thieves_guild_button(game, mem)
        else:
            x, y = entry["town"]
            town = mem.town_at(x - 2, y, 0)
            if town is None or town["owner"] != mem.current_player():
                raise ValueError(f"{entry['id']}: no town of Red's anchored at {entry['town']}")
            h3adv.select_town(game, mem, town["index"])
            game.clock("step 100")
            town_open(game, mem, town["index"])
            thieves_open_tavern(game, mem)
        h3adv.wait_for(lambda: h3adv.screen_kind(mem) == "thieves",
                       lambda: f"{entry['id']}: the Thieves' Guild ({h3adv.screen_kind(mem)})",
                       limit=15.0)
        game.clock("freeze")
        h3adv.quiet_screen(game)
        window = mem.dialog()
        guild = h3adv.guild_state(mem)
        out_of_game = mem.read(mem.game() + THIEVES_OUT_OF_GAME, 8)
        players = [c for c in range(8) if not out_of_game[c]]
        hovers = []
        for point in entry.get("hovers", []):
            game.move(*point)
            time.sleep(HALL_HOVER_WAIT)
            found = next((i for i in mem.dialog_items() if i["id"] == THIEVES_STATUS), None)
            hovers.append([*point, thieves_label((found and found["text"]) or "", own)])
        pressed = None
        if "press" in entry:
            point = entry["press"]
            if entry.get("right"):
                give_town_input(game, "rpress", point)
                held = True
            else:
                game.click(*point, 0.3)
            end = time.monotonic() + WINDOW_PRESS_WAIT
            while time.monotonic() < end and h3adv.screen_kind(mem) == "thieves":
                time.sleep(0.1)
            h3adv.quiet_screen(game)
            pressed = h3adv.screen_kind(mem)
            if "press_opens" in entry and pressed != entry["press_opens"]:
                raise RuntimeError(f"{entry['id']}: the press opened {pressed}, "
                                   f"{entry['press_opens']} expected")
        if not held:
            hall_pointer(game, mem, entry.get("pointer", THIEVES_PARK))
        cap = game.settled()
        game.dump(out / "thieves.xwd")
        if not np.array_equal(h3drive.xwd565((out / "thieves.xwd").read_bytes()), cap):
            raise RuntimeError("the Thieves' Guild's screen changed at the frozen clock")
        over_kind = h3adv.screen_kind(mem)
        over = [] if over_kind == "thieves" else thieves_items(mem, mem.dialog_items(), own)
        items = thieves_items(mem, mem.dialog_items(window) if over else mem.dialog_items(), own)
        live = {"digest": json.dumps(town_digest(cap)), "opens": json.dumps(entry["opens"]),
                "viewer": mem.current_player(), "players": players,
                **thieves_guild_parts(guild), "window": json.dumps(items),
                "hovers": json.dumps(hovers),
                **({"pressed": json.dumps(pressed)} if pressed is not None else {}),
                "over_kind": json.dumps(over_kind if over else ""), "over": json.dumps(over),
                "pointer": mem.cursor()[2:]}
        text = ("# The original's Thieves' Guild at the still (h3map.py thieves).\n"
                + "".join(f"{key} = {value}\n" for key, value in live.items()))
        (out / "thieves.toml").write_text(text)
    finally:
        if held:
            h3drive.run("xdotool", "mouseup", "3")
        if not keep:
            game.stop()
    return cap, text


def run_thieves(rest):
    """`thieves` (E24 M7 T6b2): every still of clients/map/town/thieves.toml (or one), as `fort`
    runs the fort's: a failure shown once more, each digest against the one recorded, the live
    part kept as kept/thieves-<id>.toml when as recorded or new."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_THIEVES
    entries = tomllib.loads(THIEVES_SET.read_text())["still"]
    for e in entries:
        check_thieves_entry(e)
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no Thieves' Guild still `{only}` in clients/map/town/thieves.toml")
    changed = 0
    for e in entries:
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            for attempt in (1, 2):
                try:
                    cap, _ = thieves_capture(e, out, "--keep" in rest)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
        except Exception as err:  # noqa: BLE001 (any failure fails this still alone)
            changed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        digest, recorded = town_digest(cap), e.get("digest")
        verdict = "new" if recorded is None else ("ok" if digest == recorded else "CHANGED")
        changed += verdict != "ok"
        print(f"{e['id']}: {digest} (recorded {recorded}) {verdict}", flush=True)
        if verdict == "CHANGED":
            print(f"{e['id']}: not as recorded, `kept/` left as it was", flush=True)
            continue
        shutil.copy(out / "thieves.toml", TOWN / "kept" / f"thieves-{e['id']}.toml")
    return 1 if changed else 0

def town_drawn_digests():
    """Ours' digests of the town stills as last recorded (`town/kept/drawn.txt`): {id: digest}."""
    path = TOWN / "kept" / "drawn.txt"
    if not path.exists():
        return {}
    return dict(line.split() for line in path.read_text().splitlines()
                if line and not line.startswith("#"))


def drawn_town(base, only, record):
    """`drawn` over the town screen's stills (E24 M7 T2a, T2b; the runbook's "The town screen's
    stills"): each drawn by ours from its kept live part (`h3-map-view town`, which fails when its
    pieces or its panel's items are not the ones the original held), its whole screen's digest
    (`town_digest`) against the original's (the live part's `digest`; T2a compared the view's
    alone, `view`): `exact`, else `not the original's` (with the differing pixels and their box
    when the still's capture is in out/town/<id>/town.xwd); and ours' digest against
    town/kept/drawn.txt (`same`, `CHANGED`, `new`); with `record` those written. Returns the count
    not exact or not the same and the count not drawn."""
    digests = town_drawn_digests()
    entries = tomllib.loads((TOWN / "set.toml").read_text())["still"]
    failed = broken = 0
    for e in entries:
        ident = e["id"]
        if only is not None and ident != only:
            continue
        kept = TOWN / "kept" / f"{ident}.toml"
        original = tomllib.loads(kept.read_text()).get("digest") if kept.exists() else None
        if original is None:
            print(f"town {ident}: no live part kept (capture it: `town --only {ident}`)",
                  flush=True)
            failed += 1
            broken += 1
            continue
        out = base / ident
        out.mkdir(parents=True, exist_ok=True)
        try:
            run(MAP_VIEW, "town", kept, "--out", out / "ours.png")
        except (RuntimeError, OSError) as err:
            print(f"town {ident}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        ours = h3cap.png565(out / "ours.png")
        digest = town_digest(ours)
        verdict = "exact" if digest == original else "not the original's"
        cap_path = OUT_TOWN / ident / "town.xwd"
        if verdict != "exact" and cap_path.exists():
            cap = h3drive.xwd565(cap_path.read_bytes())
            verdict += (f": {int((cap != ours).sum())} pixels in "
                        f"{h3drive.changed_box(cap, ours)}")
        before = digests.get(ident)
        same = "new" if before is None else ("same" if before == digest else "CHANGED")
        failed += not (verdict == "exact" and same == "same")
        print(f"town {ident}: {verdict}; ours {same}", flush=True)
        digests[ident] = digest
    if record and not broken:
        write_town_drawn(digests)
    return failed, broken


def drawn_hall(base, only, record):
    """`drawn` over the hall's stills (E24 M7 T4c1; the runbook's "The hall's stills"): each drawn
    by ours from its kept live part (`h3-map-view hall kept/hall-<id>.toml`, which fails when the
    engine's town or the items are not the original's), its whole screen's digest (`town_digest`)
    against the original's (the live part's `digest`): `exact`, else `not the original's` (with
    the differing pixels and their box when the still's capture is in out/hall/<id>/hall.xwd);
    and ours' digest against town/kept/drawn.txt as `hall-<id>` (`same`, `CHANGED`, `new`); with
    `record` those written (beside the town stills'). Returns the count not exact or not the same
    and the count not drawn."""
    digests = town_drawn_digests()
    entries = tomllib.loads(HALL_SET.read_text())["still"]
    failed = broken = 0
    for e in entries:
        ident = f"hall-{e['id']}"
        if only is not None and ident != only:
            continue
        kept = TOWN / "kept" / f"{ident}.toml"
        original = tomllib.loads(kept.read_text()).get("digest") if kept.exists() else None
        if original is None:
            print(f"{ident}: no live part kept (capture it: `hall --only {e['id']}`)", flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            run(MAP_VIEW, "hall", kept, "--out", out / "ours.png")
        except (RuntimeError, OSError) as err:
            print(f"{ident}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        ours = h3cap.png565(out / "ours.png")
        digest = town_digest(ours)
        verdict = "exact" if digest == original else "not the original's"
        cap_path = OUT_HALL / e["id"] / "hall.xwd"
        if verdict != "exact" and cap_path.exists():
            cap = h3drive.xwd565(cap_path.read_bytes())
            verdict += (f": {int((cap != ours).sum())} pixels in "
                        f"{h3drive.changed_box(cap, ours)}")
        before = digests.get(ident)
        same = "new" if before is None else ("same" if before == digest else "CHANGED")
        failed += not (verdict == "exact" and same == "same")
        print(f"{ident}: {verdict}; ours {same}", flush=True)
        digests[ident] = digest
    if record and not broken:
        write_town_drawn(digests)
    return failed, broken


def drawn_windows(base, only, record):
    """`drawn` over the fort's and the guild's stills (E24 M7 T5c1; the runbook's "The fort's and
    the guild's stills") and since T6b3 the Thieves' Guild's ("The Thieves' Guild's stills"): each
    drawn by ours from its kept live part (`h3-map-view fort kept/fort-<id>.toml`, `guild
    kept/guild-<id>.toml`, `thieves kept/thieves-<id>.toml`, which fail when the engine's town or
    the items are not the original's), its whole screen's digest (`town_digest`) against the
    original's (the live part's `digest`): `exact`, else `not the original's` (with the differing
    pixels and their box when the still's capture is in out/<fort|guild>/<id>/window.xwd or
    out/thieves/<id>/thieves.xwd); and ours' digest against town/kept/drawn.txt as
    `<fort|guild|thieves>-<id>` (`same`, `CHANGED`, `new`);
    with `record` those written (beside the town stills'). A still whose box opens over the town
    screen (`opens`: the guild's book) is drawn since T5c2 by the town sequence of its situation
    (design §7.34). Returns the count not exact or not the same and the count not drawn."""
    digests = town_drawn_digests()
    failed = broken = 0
    for kind, path, out_dir, screen in (("fort", FORT_SET, OUT_FORT, "window.xwd"),
                                        ("guild", GUILD_SET, OUT_GUILD, "window.xwd"),
                                        ("thieves", THIEVES_SET, OUT_THIEVES, "thieves.xwd")):
        for e in tomllib.loads(path.read_text())["still"]:
            ident = f"{kind}-{e['id']}"
            if only is not None and ident != only:
                continue
            kept = TOWN / "kept" / f"{ident}.toml"
            original = tomllib.loads(kept.read_text()).get("digest") if kept.exists() else None
            if original is None:
                print(f"{ident}: no live part kept (capture it: `{kind} --only {e['id']}`)",
                      flush=True)
                failed += 1
                broken += 1
                continue
            out = base / kind / e["id"]
            out.mkdir(parents=True, exist_ok=True)
            try:
                run(MAP_VIEW, kind, kept, "--out", out / "ours.png")
            except (RuntimeError, OSError) as err:
                print(f"{ident}: the viewer failed ({last_lines(err)})", flush=True)
                failed += 1
                broken += 1
                continue
            ours = h3cap.png565(out / "ours.png")
            digest = town_digest(ours)
            verdict = "exact" if digest == original else "not the original's"
            cap_path = out_dir / e["id"] / screen
            if verdict != "exact" and cap_path.exists():
                cap = h3drive.xwd565(cap_path.read_bytes())
                verdict += (f": {int((cap != ours).sum())} pixels in "
                            f"{h3drive.changed_box(cap, ours)}")
            before = digests.get(ident)
            same = "new" if before is None else ("same" if before == digest else "CHANGED")
            failed += not (verdict == "exact" and same == "same")
            print(f"{ident}: {verdict}; ours {same}", flush=True)
            digests[ident] = digest
    if record and not broken:
        write_town_drawn(digests)
    return failed, broken


def write_town_drawn(digests):
    """town/kept/drawn.txt from `digests` {id: digest} (the town stills' and, as `hall-<id>`, the
    hall's)."""
    lines = ["# Ours at each town still's kept live part (h3map.py drawn --record): the",
             "# whole screen's digest (town_digest of its 5-6-5 pixels), `<id> <16 digits>`;",
             "# the hall's stills as `hall-<id>` (E24 M7 T4c1), the fort's and the guild's as",
             "# `fort-<id>` and `guild-<id>` (T5c1), the Thieves' Guild's as `thieves-<id>`",
             "# (T6b3)."]
    lines += [f"{ident} {digests[ident]}" for ident in sorted(digests)]
    (TOWN / "kept" / "drawn.txt").write_text("\n".join(lines) + "\n")


def town_screen_at(screens, t):
    """The recorded screen's digest in effect at `t` (E24 M7 T2c1): the last `screen` line's at or
    before it, `screens` [(ms, digest)] in order; None before the first."""
    found = None
    for at, digest in screens:
        if at > t:
            break
        found = digest
    return found


def town_frames_digests():
    """Ours' digests of the town sequences' frames as last recorded (`town/timelines/drawn.txt`):
    {(id, ms): digest}."""
    path = TOWN_TIMELINES / "drawn.txt"
    if not path.exists():
        return {}
    out = {}
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            ident, at, digest = line.split()
            out[(ident, int(at.removeprefix("t")))] = digest
    return out


def drawn_town_sequences(base, only, record):
    """`drawn` over the town screen's sequences (E24 M7 T2c1; the runbook's "The town screen's
    sequences"): each sequence with `drawn` (true when left out) replayed by ours (`h3-map-view
    town-frames`, which fails when the numbers its timeline holds are not the recorded ones),
    each frame ours writes (every millisecond from the load where ours changed or the timeline
    holds a screen, to the screen's end) its whole screen's digest (`town_digest`) against the
    recorded screen in effect then (`town_screen_at`: `exact`, else the milliseconds not) and
    against town/timelines/drawn.txt (`same`, `CHANGED`, `new`); with `record` those written. The
    sequences not drawn yet are named. Returns the count not exact or not the same and the count
    not drawn."""
    digests = town_frames_digests()
    entries = tomllib.loads((TOWN / "sequences.toml").read_text())["sequence"]
    failed = broken = 0
    for e in entries:
        ident = e["id"]
        if only is not None and ident != only:
            continue
        if not e.get("drawn", True):
            print(f"town-frames {ident}: not drawn yet", flush=True)
            continue
        out = base / ident
        shutil.rmtree(out, ignore_errors=True)
        out.mkdir(parents=True)
        try:
            run(MAP_VIEW, "town-frames", ident, "--out", out)
        except (RuntimeError, OSError) as err:
            print(f"town-frames {ident}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        timeline = (TOWN_TIMELINES / f"{ident}.txt").read_text().splitlines()
        screens = [(int(p[0]), p[6]) for p in (line.split() for line in timeline)
                   if len(p) == 7 and p[1] == "screen"]
        frames = sorted((out / "ours").glob("t*.png"))
        known = {at for (i, at) in digests if i == ident}
        wrong, changed = [], 0
        for frame in frames:
            at = int(frame.stem[1:])
            digest = town_digest(h3cap.png565(frame))
            if digest != town_screen_at(screens, at):
                wrong.append(at)
            before = digests.get((ident, at))
            changed += before != digest
            digests[(ident, at)] = digest
        drawn_now = {int(f.stem[1:]) for f in frames}
        for gone in known - drawn_now:
            del digests[(ident, gone)]
        verdict = (f"{len(frames)} screens exact" if not wrong else
                   f"{len(wrong)} of {len(frames)} screens not the original's: {wrong[:8]}")
        same = "same" if not changed and known == drawn_now else (
            "new" if not known else "CHANGED")
        failed += bool(wrong) or same != "same"
        print(f"town-frames {ident}: {verdict}; ours {same}", flush=True)
    if record and not broken:
        lines = ["# Ours at each town sequence's frames (h3map.py drawn --record): the whole",
                 "# screen's digest (town_digest of its 5-6-5 pixels), `<id> t<ms> <16 digits>`."]
        lines += [f"{ident} t{at} {digests[(ident, at)]}" for ident, at in sorted(digests)]
        (TOWN_TIMELINES / "drawn.txt").write_text("\n".join(lines) + "\n")
    return failed, broken


def played_town_sequences(base, only):
    """Play's facts against the original's recordings (E24 M7 T3a2; the runbook's "The town
    screen's sequences"): each sequence (`only` one, else every one) replayed by ours with play's
    facts and the visit's boxes taken from an engine game of its situation (`h3-map-view
    town-frames <id> --engine`: Red's `Open` played, the facts from Red's view after it as play
    builds them, the boxes from the events Red was told), its inputs the recording's; each frame
    against the recorded screen in effect then, as `drawn_town_sequences` compares ours. Since E24
    M7 T8 (R4-2) gated: a sequence is exact when the viewer replays it, every frame is exact and no
    fact of play's differs from the kept part's (the replay's `facts` notes, told on its error's
    `notes:` line too); its `engine` key in sequences.toml names why play's is known not to be the
    original's (`played_town_reasons`), "; " between two. Prints each sequence's outcome, then the
    counts and each reason with its sequences. Returns the count of unexpected outcomes: a sequence
    not exact without an `engine` key, or exact with one (its key to drop)."""
    entries = tomllib.loads((TOWN / "sequences.toml").read_text())["sequence"]
    exact, expected, unexpected = 0, {}, []
    for e in entries:
        ident = e["id"]
        if only is not None and ident != only:
            continue
        if not e.get("drawn", True):
            # E24 M7 T5b: ours does not draw it yet (the fort's and the guild's until T5c).
            print(f"town-frames {ident}: not played yet", flush=True)
            continue
        out = base / ident
        shutil.rmtree(out, ignore_errors=True)
        out.mkdir(parents=True)
        try:
            said = run(MAP_VIEW, "town-frames", ident, "--engine", "--out", out)
        except (RuntimeError, OSError) as err:
            said = str(err).strip().split(f"town-frames {ident}: ", 1)[-1]
            lines = [line.strip() for line in said.splitlines()]
            noted = [line.removeprefix("notes: ") for line in lines if line.startswith("notes: ")]
            failure = " | ".join([line for line in lines if not line.startswith("notes: ")][-3:])
            verdict, notes, same = f"the viewer failed ({failure})", noted, False
        else:
            timeline = (TOWN_TIMELINES / f"{ident}.txt").read_text().splitlines()
            screens = [(int(p[0]), p[6]) for p in (line.split() for line in timeline)
                       if len(p) == 7 and p[1] == "screen"]
            frames = sorted((out / "ours").glob("t*.png"))
            wrong = [int(f.stem[1:]) for f in frames
                     if town_digest(h3cap.png565(f)) != town_screen_at(screens, int(f.stem[1:]))]
            verdict = (f"{len(frames)} screens exact" if not wrong else
                       f"{len(wrong)} of {len(frames)} screens not the original's: {wrong[:8]}")
            notes = said.strip().split("; ", 2)[2:] if isinstance(said, str) else []
            facts = any(n.startswith("facts ") for n in "; ".join(notes).split("; "))
            same = not wrong and not facts
        reasons = played_town_reasons(e)
        unknown = [r for r in reasons if r not in TOWN_ENGINE_REASONS]
        if unknown:
            unexpected.append(ident)
            outcome = f"UNEXPECTED: no such reason {unknown}"
        elif same and not reasons:
            exact += 1
            outcome = "exact"
        elif same:
            unexpected.append(ident)
            outcome = "UNEXPECTED: exact, its `engine` to drop"
        elif reasons:
            for reason in reasons:
                expected.setdefault(reason, []).append(ident)
            outcome = "expected: " + "; ".join(reasons)
        else:
            unexpected.append(ident)
            outcome = "UNEXPECTED: not exact"
        print(f"town-frames {ident} --engine: {verdict}" + "".join(f"; {n}" for n in notes)
              + f" [{outcome}]", flush=True)
    failing = len({i for ids in expected.values() for i in ids})
    print(f"played: {exact} exact, {failing} expected, {len(unexpected)} unexpected"
          + (f" ({', '.join(unexpected)})" if unexpected else ""), flush=True)
    for reason in sorted(expected):
        print(f"  {reason}: {', '.join(expected[reason])}", flush=True)
    return len(unexpected)


# Why `town-frames --engine` is known not to replay a town sequence as the original did (E24 M7
# T8, R4-2: a sequence's `engine` key in sequences.toml, whose header tells each): the facts the
# harness writes into the original's game that no engine's game of the situation holds, and play's
# known gaps by their question's or stub's id.
TOWN_ENGINE_REASONS = (
    "the harness's written heroes",
    "the harness's written treasury",
    "the visitor's random starting army",
)


def played_town_reasons(entry):
    """The reasons a town sequence's `engine` key gives (E24 M7 T8, R4-2): why `town-frames
    --engine` is known not to replay it as the original did (TOWN_ENGINE_REASONS), "; " between
    two; none without the key."""
    why = entry.get("engine", "")
    return [reason.strip() for reason in why.split(";") if reason.strip()]


# The town screen's sequences (E24 M7 T1b2a; docs/epics/E24-design-m7.md §7.13; the runbook's
# "The town screen's sequences"): their list (`sequences.toml` beside the stills'), the timelines
# and live parts kept, the captures' folder (local: the screens, never in git).
TOWN_TIMELINES = TOWN / "timelines"
OUT_TOWN_FRAMES = CLIENTS / "out/town-frames"
# A town sequence's inputs, each at a millisecond after the opening's click: the map sequences'
# (`give_input`: the pointer moved, the left button's click, press and release, a key down or up)
# and the right button's press and release (`rpress`, `rrelease`: a held box, design §7.3, §7.8).
TOWN_INPUTS = ("pointer", "click", "press", "release", "rpress", "rrelease", "keydown", "keyup")
# The keys it may press (design §7.8: the town list's Up and Down, Space, Exit's Enter and
# Escape), xdotool's names.
TOWN_KEYS = ("Up", "Down", "space", "Return", "Escape")
# `visit` (E24 M7 T3a2): the visit's boxes ours shows at the opening (the recording's own come by
# themselves: `town_visit_buildings` at `town_screen_init`'s end); `build_visit` (E24 M7 T7c1) a
# build's from the hall (`town_build_effects` inside the build's show), ours alone too.
# `tavern` (E24 M7 T6e2): the engine's tavern offers and rumour written into the original's game
# at the staging (`town_tavern_offers`: a town's Tavern shows ours').
# `merchants` (E24 M7 T6e3): the engine's stock of the Artifact Merchants written into the
# original's game at the staging (`town_merchants_stock`: the new game draws its own).
TOWN_SEQUENCE_KEYS = {"id", "situation", "town", "ms", "why", "inputs", "outlines", "every",
                      "music", "drawn", "visit", "build_visit", "refused", "seed", "generator",
                      "engine_seed",
                      "engine", "tavern", "merchants"}
TOWN_SEQUENCE_LIMIT = 20_000
# Every millisecond's screen is dumped until the opening is over (the fades change the screen
# with nothing in memory: design §7.9); after it only where the state read or an input says the
# game may have drawn (`--full`: every millisecond's, to check that the two agree).
TOWN_OPENING_FULL = 400
# The real time (s) an input is given to arrive before its millisecond's clock reads are counted.
TOWN_INPUT_WAIT = 0.1
# The rounds of 500 reads more a millisecond waits while the town screen's frame step is overdue
# (`town_overdue`; T1b2b: the step after a switch's fades). During the fades nothing runs it, so
# those milliseconds wait them all (about 0.1 s each, 100 ms a switch).
TOWN_OVERDUE_SETTLES = 4


def town_sequence_inputs(entry):
    """A town sequence's options and inputs, checked (E24 M7 T1b2a): its keys TOWN_SEQUENCE_KEYS;
    `ms` from 1 to TOWN_SEQUENCE_LIMIT; `outlines` (Town Outlines, 0 or 1; 1, the first run's,
    when left out: the harness writes it in every sequence); `every` (T1b2b) spans [from, to] of
    milliseconds whose every screen is dumped (a switch's or the closing's fades, which change the
    screen with nothing in memory), each inside 1 to `ms`; `music` (T1b2b) true or false; `drawn`
    (T2c1) true or false, false for a sequence ours does not draw yet (`drawn` passes it by);
    `seed` (E24 M7 T5b) the new game's, a whole number (the fort's creatures' draws); `generator`
    (E24 M7 T5c2) ours alone, the original's generator's state at the fort's window (searched from
    its recorded draws: design §7.34), below 2**32, passed by here; `engine_seed` (E24 M7's
    leftovers) ours alone, the engine game's seed with `--engine` (searched from the recorded
    level-ups' draws: design-m7 §7.83), a whole number, passed by here; `engine` (E24 M7 T8) ours
    alone, why play's replay is known not to be the original's (`played_town_reasons`), passed by
    here; each input one of TOWN_INPUTS at a
    millisecond from 1 to `ms`, in order of time, a key one of TOWN_KEYS released only once
    pressed and not pressed again while down, each button likewise (a click is the left's), a
    point inside the screen. Returns the options [(address, value)] and the inputs by time
    {t: [(kind, value)]}; `town_every` reads `every`."""
    name = entry.get("id", "?")
    unknown = set(entry) - TOWN_SEQUENCE_KEYS
    if unknown:
        raise ValueError(f"{name}: unknown keys {sorted(unknown)}")
    ms = entry.get("ms")
    if not (isinstance(ms, int) and not isinstance(ms, bool) and 1 <= ms <= TOWN_SEQUENCE_LIMIT):
        raise ValueError(f"{name}: `ms` from 1 to {TOWN_SEQUENCE_LIMIT}: {ms!r}")
    outlines = entry.get("outlines", 1)
    if outlines not in (0, 1) or isinstance(outlines, bool):
        raise ValueError(f"{name}: `outlines` is 0 or 1: {outlines!r}")
    if not isinstance(entry.get("music", False), bool):
        raise ValueError(f"{name}: `music` is true or false: {entry['music']!r}")
    if not isinstance(entry.get("drawn", True), bool):
        raise ValueError(f"{name}: `drawn` is true or false: {entry['drawn']!r}")
    seed = entry.get("seed", 0)
    if not (isinstance(seed, int) and not isinstance(seed, bool) and seed >= 0):
        raise ValueError(f"{name}: `seed` is a whole number: {seed!r}")
    generator = entry.get("generator", 0)
    if not (isinstance(generator, int) and not isinstance(generator, bool)
            and 0 <= generator < 2 ** 32):
        raise ValueError(f"{name}: `generator` is a whole number below 2**32: {generator!r}")
    engine_seed = entry.get("engine_seed", 0)
    if not (isinstance(engine_seed, int) and not isinstance(engine_seed, bool)
            and 0 <= engine_seed < 2 ** 63):
        raise ValueError(f"{name}: `engine_seed` is a whole number: {engine_seed!r}")
    for span in entry.get("every", []):
        if not (isinstance(span, list) and len(span) == 2
                and all(isinstance(v, int) and not isinstance(v, bool) for v in span)
                and 1 <= span[0] <= span[1] <= ms):
            raise ValueError(f"{name}: an `every` span is [from, to] inside 1 to {ms}: {span!r}")
    inputs, keys, buttons, last = {}, set(), set(), 1
    for i in entry.get("inputs", []):
        kinds = [k for k in TOWN_INPUTS if k in i]
        if len(kinds) != 1 or set(i) != {"at", kinds[0]}:
            raise ValueError(f"{name}: an input is `at` and one of {TOWN_INPUTS}: {i}")
        kind, value, t = kinds[0], i[kinds[0]], i["at"]
        if not (isinstance(t, int) and not isinstance(t, bool) and last <= t <= ms):
            raise ValueError(f"{name}: an input at {t!r}: out of order or outside 1 to {ms}")
        if kind in ("keydown", "keyup"):
            if value not in TOWN_KEYS:
                raise ValueError(f"{name}: the key `{value}` at {t}: not one of {TOWN_KEYS}")
            if (kind == "keydown") == (value in keys):
                raise ValueError(f"{name}: `{value}` {'pressed' if kind == 'keydown' else 'released'}"
                                 f" at {t} while it is {'down' if value in keys else 'up'}")
            (keys.add if kind == "keydown" else keys.discard)(value)
        else:
            if not (isinstance(value, list) and len(value) == 2
                    and all(isinstance(v, int) and not isinstance(v, bool) for v in value)
                    and 0 <= value[0] < h3drive.WIDTH and 0 <= value[1] < h3drive.HEIGHT):
                raise ValueError(f"{name}: the {kind} at {value!r}: not a point of the screen")
            button = "right" if kind in ("rpress", "rrelease") else "left"
            if kind in ("press", "rpress", "click") and button in buttons:
                raise ValueError(f"{name}: the {button} button pressed at {t} while it is held")
            if kind in ("release", "rrelease") and button not in buttons:
                raise ValueError(f"{name}: the {button} button released at {t}, never pressed")
            if kind in ("press", "rpress"):
                buttons.add(button)
            elif kind in ("release", "rrelease"):
                buttons.discard(button)
        inputs.setdefault(t, []).append((kind, value))
        last = t
    return [(h3mem.TOWN_OUTLINES, outlines)], inputs


def town_every(entry):
    """The milliseconds of a town sequence's `every` spans (E24 M7 T1b2b), a set."""
    return {t for a, b in entry.get("every", []) for t in range(a, b + 1)}


def give_town_input(game, kind, value):
    """One input of a town sequence (E24 M7 T1b2a): the right button's press or release (the
    move, then the button's own message), else `give_input`'s."""
    if kind in ("rpress", "rrelease"):
        game.move(*value)
        h3drive.run("xdotool", "mousedown" if kind == "rpress" else "mouseup", "3")
    else:
        give_input(game, kind, value)


def hall_over_items(items, own):
    """The hall's or a building's dialog's items as a town sequence keeps them over the town
    screen (E24 M7 T4b2): {id: [state, frame, label]} as `town_items`, a DEF picture's or button's
    frame (HALL_DEF_VTABLES), a text's `hall_label`; an id two items share (the build dialog's
    cost, 65535) left out (the hall's stills keep them, in order); a label's newlines written as
    spaces (a timeline is a line per change: the requirements' wrap is the stills')."""
    ids = [i["id"] for i in items]
    return {i["id"]: [i["state"], i["frame"] if i["vtable"] in HALL_DEF_VTABLES else -1,
                      hall_label(i["text"], own).replace("\n", " ") if i["text"] else ""]
            for i in items if ids.count(i["id"]) == 1}


def hero_over_items(items, own):
    """The hero screen's items over the town screen as a town sequence keeps them (E24 M7 T6d2):
    `town_items`' labels, a DEF frame only for a picture's or a button's (HALL_DEF_VTABLES): the
    screen's ids share the town dialog's (TOWN_DEF_ITEMS), so its texts there have no frame."""
    return {i["id"]: [i["state"], i["frame"] if i["vtable"] in HALL_DEF_VTABLES else -1,
                      h3lod.label(i["text"], own=own) if i["text"] else ""] for i in items}


def town_items(items, own):
    """A dialog's items as a town sequence keeps them (numbers and labels only, ADR-0009):
    {id: [state, frame, label]}, a DEF item's frame (TOWN_DEF_ITEMS), -1 another's; a text's
    record label (`h3lod.label`, the situation's own names `[the map's text]`), "" for none."""
    return {i["id"]: [i["state"], i["frame"] if i["id"] in TOWN_DEF_ITEMS else -1,
                      h3lod.label(i["text"], own=own) if i["text"] else ""] for i in items}


def town_state(mem, t0, own):
    """What a town sequence's timeline follows at a millisecond (E24 M7 T1b2a; numbers and labels
    only): `top` the topmost dialog's kind (`h3adv.screen_kind`; `none`) and vtable; `cursor`
    (`Mem.cursor`); while the town screen's manager holds its dialog (`Mem.town_screen`) its next
    frame step's time after the click (`due`), the pieces' counters and shown flags in the drawing
    order, the hovered building, the list's top and the shown town's place, the split mode; while
    the town dialog is the topmost its items from 0x64 by id (`town_items`: the status bar 0x97's
    text among them); while another dialog is (a held box, the quick view) its box, its items
    (`over`, `town_items` of every item) and its pictures (`Mem.dialog_pictures`: the DEF's name,
    the frame, the caption's label)."""
    shown = mem.dialog()
    kind = h3adv.screen_kind(mem) or "none"
    s = {"top": [kind, f"{shown['vtable']:x}" if shown else "0"], "cursor": mem.cursor()}
    town = mem.town_screen()
    if town:
        s["due"] = mem.map_due()[1] - t0
        s["counters"] = [p[3] for p in town["pieces"]]
        s["shown"] = [p[1] for p in town["pieces"]]
        s["hovered"] = town["hovered"]
        s["list"] = [town["top"], town["place"]]
        s["split"] = town["split"]
    if kind == "town":
        s["items"] = town_items([i for i in mem.dialog_items() if i["id"] in TOWN_ITEMS], own)
    elif shown and kind != "map":
        # E24 M7 T4b2: the hall and a building's dialog keep their DEF items' frames and the
        # hall's labels (`hall_over_items`); since T5b the fort's and the guild's windows theirs
        # with the windows' labels (`window_over_items`), the fort's creatures apart (`creatures`,
        # [group, frame] by row: they step every 100 ms) and out of its pictures.
        stepped = set()
        if kind == "fort":
            stepped = fort_creature_items(mem, shown)
            s["creatures"] = [c for pair in fort_creatures(mem, shown) for c in pair]
        items = mem.dialog_items()
        if kind == "smith":
            # E24 M7 T6a2: the machine's frame apart (it steps every 100 ms).
            s["machine"] = [i["frame"] for i in items if i["id"] == SMITH_MACHINE]
            items = [i for i in items if i["id"] != SMITH_MACHINE]
        if kind == "boat":
            # E24 M7 T6e1: the Shipyard's boat dialog over the town screen, its boat's frame apart
            # (it steps every 100 ms on the town's frame deadline, as the Blacksmith's machine).
            s["boat"] = [i["frame"] for i in items if i["id"] == SHIPYARD_BOAT]
            stepped = {i["at"] for i in items if i["id"] == SHIPYARD_BOAT}
            items = [i for i in items if i["id"] != SHIPYARD_BOAT]
        if kind == "gate":
            # E24 M7 T6e4: the Castle Gate's town list: its first row's place, the selected one
            # (-1 none) and the count of its towns.
            gate = mem.town_gate()
            s["gate"] = [gate["scroll"], gate["selected"], len(gate["towns"])]
        # E24 M7 T6e1: the University's items share the town dialog's ids (from 100), so a DEF
        # frame is kept for a picture's or a button's alone, as the hero screen's. E24 M7 T6e2:
        # the tavern dialog's and the Thieves' Guild's (their ids from 0) the services' labels; T6e4:
        # the Castle Gate's town list's too.
        # E24 M7 T6e3: the market window's too, its shown items alone (its screens hold up to 110:
        # M6's `market` recordings keep the hidden ones' states).
        if kind == "market":
            items = [i for i in items if i["state"] & 0x4]
        over = (hall_over_items(items, own) if kind in ("hall", "build")
                else window_over_items(items, own) if kind in ("fort", "guild")
                else service_over_items(items, own)
                if kind in ("smith", "transformer", "boat", "tavern", "thieves", "gate", "market")
                else hero_over_items(items, own)
                if kind in ("hero", "university", "university_buy")
                else town_items(items, own))
        # E24 M7 T6d2: a label's newlines written as spaces (a timeline is a line per change:
        # the level-up dialog's captions, "%s\n%s").
        over = {k: [v[0], v[1], v[2].replace("\n", " ")] for k, v in over.items()}
        s["over"] = {"box": shown["box"], "items": over,
                     "pictures": [[p["def"], p["frame"],
                                   h3lod.label(p["text"], own=own) if p["text"] else ""]
                                  for p in mem.dialog_pictures() if p.get("at") not in stepped]}
    return s


def window_over_items(items, own):
    """A fort's or guild's window's items as a town sequence keeps them (E24 M7 T5b):
    `hall_over_items` with `window_label`."""
    ids = [i["id"] for i in items]
    return {i["id"]: [i["state"], i["frame"] if i["vtable"] in HALL_DEF_VTABLES else -1,
                      window_label(i["text"], own).replace("\n", " ") if i["text"] else ""]
            for i in items if ids.count(i["id"]) == 1}


def service_over_items(items, own):
    """The Blacksmith's or the Transformer's dialog's items as a town sequence keeps them (E24 M7
    T6a2): `hall_over_items` with their DEF frames (SERVICE_DEF_VTABLES) and the services'
    labels (`h3lod.label`'s `hall = "services"`)."""
    ids = [i["id"] for i in items]
    return {i["id"]: [i["state"], i["frame"] if i["vtable"] in SERVICE_DEF_VTABLES else -1,
                      h3lod.label(i["text"], own=own, hall="services").replace("\n", " ")
                      if i["text"] else ""]
            for i in items if ids.count(i["id"]) == 1}


def fort_creature_items(mem, dialog):
    """The fort's rows' creature DEF items' addresses (E24 M7 T5b; `fort_creatures`)."""
    at = dialog["at"]
    rows = 8 if mem.read(at + FORT_ROWS_FLAG, 1)[0] else 7
    return {mem.u32(at + FORT_CREATURES + 4 * k) for k in range(7)} | (
        {mem.u32(at + FORT_PORTAL_CREATURE)} if rows == 8 else set())


def town_lines(t, before, now):
    """A town sequence's timeline lines at the millisecond `t` (E24 M7 T1b2a): one per value of
    `now` (`town_state`) that differs from `before` (the last value of each key; a key a state
    leaves out keeps its last; `town_sequence` forgets `over` once no other dialog shows, so that
    each box is told whole), the town dialog's items whole at their first millisecond (`items`,
    `<id>:<state>:<frame>` each, then each item's label on its own `label` line where it has one)
    and one `item` line per changed item after it; another dialog's box and items whole at each
    change (`over`, then `over-item` and `over-picture` lines)."""
    lines = []
    for key, value in now.items():
        old = before.get(key)
        if value == old:
            continue
        if key == "items" and old is not None:
            for ident in sorted(set(value) | set(old)):
                if value.get(ident) != old.get(ident):
                    state, frame, label = value.get(ident, [-1, -1, ""])
                    lines.append(f"{t} item {ident} {state} {frame} {label}".rstrip())
        elif key == "items":
            lines.append(f"{t} items " + " ".join(f"{i}:{v[0]}:{v[1]}"
                                                  for i, v in sorted(value.items())))
            lines += [f"{t} label {i} {v[2]}" for i, v in sorted(value.items()) if v[2]]
        elif key == "over":
            lines.append(f"{t} over " + " ".join(map(str, value["box"])))
            lines += [f"{t} over-item {i} {v[0]} {v[1]} {v[2]}".rstrip()
                      for i, v in sorted(value["items"].items())]
            lines += [f"{t} over-picture {d} {f} {c}".rstrip() for d, f, c in value["pictures"]]
        else:
            flat = value if isinstance(value, list) else [value]
            lines.append(f"{t} {key} " + " ".join(map(str, flat)))
    return lines


def town_tavern_offers(mem, path):
    """E24 M7 T6e2 (design-m7 §7.70): the engine's two tavern offers and its rumour of the
    situation `path` (ours' `tavern --offers`, the game begun as the replay begins it) written into
    the original's game: the offers into Red's tavern and their heroes' records
    (`tavern_write_offers`: the original's own draw differs), the rumour's text (RandTvrn.txt's
    row; none an empty one) into game +0x4E419; another kind of rumour fails the staging."""
    lines = run(MAP_VIEW, "tavern", str(path), "--offers").splitlines()
    tavern_write_offers(mem, tavern_offers(lines), None)
    told = next((line.split(" ", 1)[1] for line in lines if line.startswith("rumour ")), "None")
    row = re.fullmatch(r"Some\(Text \{ row: (\d+) \}\)", told)
    if told == "None":
        text = b""
    elif row:
        rows = [r[0] if r else "" for r in h3lod.table("RANDTVRN.TXT")]
        text = rows[int(row[1])].encode("cp1252")
    else:
        raise RuntimeError(f"{path.stem}: the engine's rumour {told} is no text rumour")
    mem.write_bytes(mem.game() + TAVERN_RUMOUR, text + b"\0")


def town_merchants_stock(mem, path, town, out):
    """E24 M7 T6e3 (design-m7 §7.74): the engine's seven of the Artifact Merchants in the situation
    `path` (ours' `market --town`'s `stock` line: the town anchored at `town` with a visitor, the
    game begun as the replay begins it) written into the original's game (game +0x1F664), whose
    new game drew its own."""
    x, y = town
    lines = run(MAP_VIEW, "market", str(path), "--town", f"{x},{y}", "--out",
                str(out / "stock.png")).splitlines()
    stock = market_stock(lines)
    if stock is None:
        raise RuntimeError(f"{path.stem}: the engine's market shows no stock: {lines}")
    mem.write_stock(stock)


def town_overdue(mem, t0, i):
    """Whether the town screen's next frame step is due by the millisecond `i` after the click
    while its dialog is the topmost (E24 M7 T1b2b): the game has yet to run it."""
    # E24 M7 T5b: the fort's window steps its creatures on the same deadline (frame_deadline).
    # E24 M7 T6a2: the Blacksmith's machine too.
    # E24 M7 T6e1: the Shipyard's boat dialog its boat too.
    if not mem.town_screen() or h3adv.screen_kind(mem) not in ("town", "fort", "smith", "boat"):
        return False
    return mem.map_due()[1] - t0 <= i


def town_music(game, t0, asked):
    """A town sequence's `music` lines (E24 M7 T1b2b): each request xdd.dll logged after the
    first `asked`, `<ms> music <name> <loops> <stop>` (its time after the click)."""
    return [f"{t - t0} music {name} {loops} {stop}"
            for t, name, loops, stop in h3drive.music(game)[asked:]]


def changed_box(before, after):
    """The box (x0, y0, x1, y1, the last two excluded) where two screens differ, None for none."""
    differ = before != after
    if not differ.any():
        return None
    ys, xs = np.nonzero(differ)
    return [int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1]


def town_facts_key(mem):
    """What a town sequence's live parts follow (E24 M7 T2c3): the shown town's index, its
    garrison hero and visitor, the garrison's army and the heroes' armies (`town_live`'s)."""
    index = mem.screen_town()
    record = mem.town_record(index)

    def hero_army(hero):
        return mem.army_slots(mem.hero_record(hero) + h3mem.ARMY) if hero >= 0 else []

    garrison_hero, visitor = record["garrison_hero"], record["visiting_hero"]
    return (index, garrison_hero, visitor, record["army"], hero_army(garrison_hero),
            hero_army(visitor))


def town_sequence(entry, out, full=False):
    """One town sequence (E24 M7 T1b2a; design §7.13): the situation staged (`stage`), the map's
    objects' phases 0, Town Outlines written (`outlines`), the town selected with the clock
    running; then the clock frozen and the town's row clicked again at its 0 (`town_click`,
    fixed), and 1-ms steps to `ms` (each waits for 500 clock reads), the inputs of a millisecond
    given after its step (each given 0.1 s of real time to arrive, then handled before the next:
    another 500 reads), then the state read
    (`town_state`) and the screen dumped (every millisecond until TOWN_OPENING_FULL, after it
    where the state changed or an input came in this millisecond or the last; `full`: every
    millisecond). Writes `timeline.txt` (`town_lines`, and `<ms> screen x0 y0 x1 y1 <digest>`
    where the screen changed: its box and the whole screen's `town_digest`, `-` for the map's
    screens before the town dialog is first the topmost and, T1b2b, once the town screen's
    manager no longer holds its dialog: the closing's fade out and the map after it), the
    milliseconds of `every` dumped too (T1b2b: a switch's and the closing's fades), with `music`
    (T1b2b) the game run with `H3MUSIC` and each request xdd.dll logged from the click on
    (`town_music`, `<ms> music <name> <loops> <stop>`), the changed screens
    (`frames/t<ms>.npz`, local) and the live part at the first frame step after the opening
    (`live.toml`, `town_live` with the pieces as that step drew them); since E24 M7 T2c3 again at
    the first frame step after each change of the town or its heroes (`town_facts_key`) whose
    screen shows that town (`live-<n>.toml`, n from 2). Returns the timeline."""
    options, inputs = town_sequence_inputs(entry)
    every = town_every(entry)
    path = TOWN_SITUATIONS / f"{entry['situation']}.toml"
    frames = out / "frames"
    if frames.exists():
        shutil.rmtree(frames)
    frames.mkdir(parents=True)
    # T1b2b: the music asked for (xdd.c's 13.), through the game's environment (h3drive's `env`).
    music = entry.get("music", False)
    if music:
        os.environ["H3MUSIC"] = "1"
    try:
        # E24 M7 T5b: `seed` the new game's generator's (the fort's creatures draw their groups).
        game, mem, sit, _ = stage(path, out, seed=entry.get("seed"))
    finally:
        os.environ.pop("H3MUSIC", None)
    own = [t["name"] for t in sit.get("towns", []) if "name" in t]
    try:
        if music and game.ack(need=True)[19] != 1:
            raise RuntimeError("xdd.dll did not hook play_music (a stale xdd.dll? setup.sh)")
        if entry.get("tavern"):
            town_tavern_offers(mem, path)
        if entry.get("merchants"):
            town_merchants_stock(mem, path, entry["town"], out)
        x, y = entry["town"]
        town = mem.town_at(x - 2, y, 0)
        if town is None or town["owner"] != mem.current_player():
            raise ValueError(f"{entry['id']}: no town of Red's anchored at {entry['town']}")
        mem.write_phases(0)
        for address, value in options:
            mem.write_u32(address, value)
        h3drive.run("xset", "r", "off")
        h3adv.select_town(game, mem, town["index"])
        game.clock("step 100")
        asked = len(h3drive.music(game))
        t0 = town_click(game, mem, town["index"], fixed=True)
        last = game.settled()
        before = town_state(mem, t0, own)
        lines = town_lines(0, {}, before)
        # The map's screens (until the town dialog is the topmost: the map faded out) keep their
        # boxes, not their digests: the map's palettes' phase is the load's real time (the map
        # sequences' `cycles`), the map client's to draw.
        # T1b2b: and so do the map's screens after the closing (the town screen's manager gone:
        # its fade out over the map's screen, then the map's own).
        seen = before["top"][0] == "town"
        lines.append(f"0 screen 0 0 {h3drive.WIDTH} {h3drive.HEIGHT} "
                     f"{town_digest(last) if seen else '-'}")
        if music:
            lines += town_music(game, t0, asked)
            asked = len(h3drive.music(game))
        np.savez_compressed(frames / "t00000.npz", pix=last)
        held, live, first_due, prior = set(), None, None, None
        facts, kept = None, 1
        for stale in out.glob("live-*.toml"):
            stale.unlink()
        for i in range(1, entry["ms"] + 1):
            t = game.clock("step 1", settle_reads=500)
            if t != t0 + i:
                raise RuntimeError(f"the clock stepped to {t - t0}, not {i}")
            for kind, value in inputs.get(i, []):
                give_town_input(game, kind, value)
                # The X event reaches the game in real time: a busy machine delivered a right
                # press after the 500 reads below (the popup a millisecond late). The clock stands.
                time.sleep(TOWN_INPUT_WAIT)
                if kind in ("keydown", "press", "rpress"):
                    held.add(value if kind == "keydown" else kind)
                elif kind in ("keyup", "release", "rrelease"):
                    held.discard(value if kind == "keyup" else kind[:-7] + "press")
                game.clock("step 0", settle_reads=500)
            # T1b2b: a frame step due by now with the town dialog the topmost is run before the
            # state is read: after a switch's fades the load's end ran past the 500 reads, and
            # the step at T+250 fell at T+250 in one run and T+251 in the other.
            for _ in range(TOWN_OVERDUE_SETTLES):
                if not town_overdue(mem, t0, i):
                    break
                game.clock("step 0", settle_reads=500)
            now = town_state(mem, t0, own)
            seen = seen or now["top"][0] == "town"
            moved = {k: v for k, v in now.items() if k != "cursor"} != {
                k: v for k, v in before.items() if k != "cursor" and k in now}
            pix = None
            if full or i <= TOWN_OPENING_FULL or i in every or moved \
                    or now["cursor"] != before.get("cursor") or i in inputs or i - 1 in inputs:
                pix = game.settled()
                box = changed_box(last, pix)
                if box:
                    digest = town_digest(pix) if seen and "due" in now else "-"
                    lines.append(f"{i} screen " + " ".join(map(str, box)) + f" {digest}")
                    np.savez_compressed(frames / f"t{i:05}.npz", pix=pix)
                    last = pix
            lines += town_lines(i, before, now)
            if music:
                lines += town_music(game, t0, asked)
                asked = len(h3drive.music(game))
            # The live part at the opening's first frame step: its pieces as that step drew them
            # (the state of the millisecond before), its screen the step's.
            if "due" in now:
                if first_due is None:
                    first_due = now["due"]
                elif live is None and now["due"] != first_due and now["top"][0] == "town":
                    pix = game.settled() if pix is None else pix
                    live = town_live(mem, sit, town["index"], prior, i, town_digest(pix),
                                     f"the first frame step of the sequence {entry['id']} "
                                     "(h3map.py town-frames)")
                    (out / "live.toml").write_text(live)
                    facts = town_facts_key(mem)
                elif (live is not None and now["due"] != before.get("due")
                      and now["top"][0] == "town" and town_facts_key(mem) != facts
                      and prior is not None and prior["town"] == mem.screen_town()):
                    # E24 M7 T2c3: the shown town or its heroes changed (a switch, Space): the
                    # live part again at the first frame step after it, `live-<n>.toml` (n from
                    # 2), the facts ours takes then as play takes the engine's view. A switch at
                    # a step's millisecond (Up's and Down's release) changes the town after that
                    # step: its part waits for a step with the new town's screen before it.
                    facts = town_facts_key(mem)
                    pix = game.settled() if pix is None else pix
                    kept += 1
                    (out / f"live-{kept}.toml").write_text(town_live(
                        mem, sit, facts[0], prior, i, town_digest(pix),
                        f"the frame step after the change {kept - 1} of the sequence "
                        f"{entry['id']} (h3map.py town-frames)"))
            prior = mem.town_screen()
            before = {**before, **now}
            if "over" not in now:
                # A box closed: the next one shown whole, even when the same.
                before.pop("over", None)
        for name in held:
            # A key or a button left down at the end (the next run's staging would find it so).
            if name in ("press", "rpress"):
                h3drive.run("xdotool", "mouseup", "1" if name == "press" else "3")
            else:
                h3drive.run("xdotool", "keyup", name)
        if live is None:
            raise RuntimeError("no frame step of the town screen within the sequence")
    finally:
        game.stop()
    timeline = "\n".join(lines) + "\n"
    (out / "timeline.txt").write_text(timeline)
    return timeline


def run_town_frames(rest):
    """`town-frames` (E24 M7 T1b2a): every sequence of clients/map/town/sequences.toml (or one,
    `--only`), each run once (a failure shown once more); its timeline against the one recorded
    (`timelines/<id>.txt`: `ok`, `CHANGED`, `new`); the live part kept (`timelines/<id>-live.toml`,
    since E24 M7 T2c3 with those after each change, `<id>-live-<n>.toml`) when as recorded or new.
    `--full` dumps every millisecond's screen."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_TOWN_FRAMES
    entries = tomllib.loads((TOWN / "sequences.toml").read_text())["sequence"]
    for e in entries:
        town_sequence_inputs(e)
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no town sequence `{only}` in clients/map/town/sequences.toml")
    changed = 0
    for e in entries:
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            for attempt in (1, 2):
                try:
                    timeline = town_sequence(e, out, "--full" in rest)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
        except Exception as err:  # noqa: BLE001 (any failure fails this sequence alone)
            changed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        recorded = TOWN_TIMELINES / f"{e['id']}.txt"
        verdict = ("new" if not recorded.exists()
                   else "ok" if recorded.read_text() == timeline else "CHANGED")
        changed += verdict != "ok"
        print(f"{e['id']}: {len(timeline.splitlines())} lines {verdict}", flush=True)
        if verdict == "CHANGED":
            print(f"{e['id']}: not as recorded, the kept live part left as it was", flush=True)
            continue
        TOWN_TIMELINES.mkdir(exist_ok=True)
        shutil.copy(out / "live.toml", TOWN_TIMELINES / f"{e['id']}-live.toml")
        # E24 M7 T2c3: the live parts after each change of the town or its heroes.
        for stale in TOWN_TIMELINES.glob(f"{e['id']}-live-*.toml"):
            stale.unlink()
        for later in sorted(out.glob("live-*.toml")):
            shutil.copy(later, TOWN_TIMELINES / f"{e['id']}-{later.name}")
    return 1 if changed else 0


# The map's creature dialog over the original's hero screen (E24 M6 T1b1 part two,
# `map-client-sub1`; docs/epics/E24-design-m6.md §6.1; the runbook's "The creature dialog"): its
# recordings' list and situations, the digests of ours, the captures' folder (local).
CREATURE = CLIENTS / "map/creature"
OUT_CREATURE = CLIENTS / "out/creature"
# The pointer parked off the hero screen (64 to 735 wide) and every box: no item hovered, no
# cursor over what is compared.
CREATURE_PARK = (790, 595)
# How an entry opens its stack's dialog (the hero screen's army slot: two left clicks, the first
# selecting it, run modal by `creature_dialog_run` 0x5F47F0; a right press, held by
# `dialog_show_held`) and what it presses then (the Dismiss: its question; a right press held on
# morale's or luck's picture: its description).
CREATURE_OPENS = ("left", "right")
CREATURE_PRESSES = ("dismiss", "morale", "luck")
CREATURE_ITEMS = {"dismiss": 30723, "morale": 219, "luck": 220}
# The creature's picture (item 201, `creature_dialog_create` 0x5F3B50's 0x5F5060): its group at
# +0x38, its frame at +0x34 (read live: group 2's frame 0 while the clock stays frozen from the
# hero screen's opening on).
CREATURE_PICTURE, CREATURE_GROUP, CREATURE_FRAME = 201, 0x38, 0x34
# The frozen clock stepped after each input (20 steps of 10 ms): the original draws the moved
# cursor only as its loop runs on, so the pointer parked off the boxes shows there (on the clock
# frozen from the hero screen's opening on, the cursor stayed where the slot's clicks left it).
CREATURE_SETTLE, CREATURE_SETTLE_MS = 20, 10
CREATURE_KEYS = {"id", "situation", "slot", "open", "press", "differing", "why"}


def creature_entries(only=None):
    """The recordings of clients/map/creature/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((CREATURE / "set.toml").read_text())["dialog"]
    for e in entries:
        extra = set(e) - CREATURE_KEYS
        if extra or not 0 <= e["slot"] <= 6:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)} or a slot past 6")
        if e.get("open", "left") not in CREATURE_OPENS:
            raise ValueError(f"{e['id']}: `open` is one of {CREATURE_OPENS}")
        if e.get("press") not in (None, *CREATURE_PRESSES) or (
                e.get("press") and e.get("open", "left") != "left"):
            raise ValueError(f"{e['id']}: `press` is one of {CREATURE_PRESSES}, after a left open")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no creature dialog `{only}` in clients/map/creature/set.toml")
    return entries


def creature_capture(entry, out):
    """One recording (E24 M6 T1b1): the situation staged (`stage`), Red's one hero's hero screen
    opened (a click on it on the map), the clock frozen, its stack's dialog opened as the entry
    says, the pointer parked off it, the entry's press given; the screen dumped
    (`creature.xwd`). Returns the screen, the boxes shown over the hero screen (the creature
    dialog's first, then a question or a description held over it) and the creature's group and
    frame shown (read at the capture: ours draws it so; it steps as the clock is stepped on)."""
    path = CREATURE / f"{entry['situation']}.toml"
    game, mem, _, _ = stage(path, out)
    held = []
    try:
        player = mem.player(mem.current_player())
        if len(player["heroes"]) != 1:
            raise ValueError(f"{entry['id']}: Red has {len(player['heroes'])} heroes, not one")
        h3adv.open_hero_screen(game, mem, mem.hero(player["heroes"][0])["name"])
        game.clock("freeze")
        slot = h3adv.item_centre(mem, h3adv.SCREEN_ITEMS["hero"]["army"] + entry["slot"])
        right = entry.get("open", "left") == "right"
        if right:
            game.move(*slot)
            time.sleep(0.2)
            h3drive.run("xdotool", "mousedown", "3")
            held.append(3)
        else:
            game.click(*slot, 0.5)
            game.click(*slot, 0.5)
            game.move(*CREATURE_PARK)
        h3adv.wait_for(lambda: h3adv.screen_kind(mem) == "creature" or (
            right and mem.dialog()["box"][2:] == [298, 311]),
                       lambda: f"{entry['id']}: the creature dialog ({mem.dialog()})")
        creature_settle(game)
        boxes = [mem.dialog()["box"]]
        picture = next(i for i in mem.dialog_items() if i["id"] == CREATURE_PICTURE)["at"]
        press = entry.get("press")
        if press:
            x, y = h3adv.item_centre(mem, CREATURE_ITEMS[press])
            if press == "dismiss":
                game.click(x, y, 0.5)
                game.move(*CREATURE_PARK)
                h3adv.wait_for(lambda: h3adv.screen_kind(mem) == "message",
                               lambda: f"{entry['id']}: the Dismiss's question")
            else:
                game.move(x, y)
                time.sleep(0.2)
                h3drive.run("xdotool", "mousedown", "3")
                held.append(3)
                h3adv.wait_for(lambda: mem.dialog()["box"] != boxes[0],
                               lambda: f"{entry['id']}: the {press}'s description")
            creature_settle(game)
            boxes.append(mem.dialog()["box"])
        shown = [mem.i32(picture + CREATURE_GROUP), mem.i32(picture + CREATURE_FRAME)]
        cap = game.settled()
        game.dump(out / "creature.xwd")
        if not np.array_equal(h3drive.xwd565((out / "creature.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
        if [mem.i32(picture + CREATURE_GROUP), mem.i32(picture + CREATURE_FRAME)] != shown:
            raise RuntimeError("the creature stepped at the frozen clock")
    finally:
        for button in held:
            h3drive.run("xdotool", "mouseup", str(button))
        game.stop()
    return cap, boxes, shown


def creature_settle(game):
    """The frozen clock stepped on CREATURE_SETTLE times (CREATURE_SETTLE_MS each)."""
    time.sleep(0.2)
    for _ in range(CREATURE_SETTLE):
        game.clock(f"step {CREATURE_SETTLE_MS}")


def creature_ours(entry, shown, png):
    """Ours of `entry` (`h3-map-view creature`, from the engine's facts) at the creature's
    `shown` group and frame into `png`: the boxes it drew."""
    args = [str(CREATURE / f"{entry['situation']}.toml"), "--slot", str(entry["slot"]),
            "--shown", f"{shown[0]},{shown[1]}", "--out", str(png)]
    if entry.get("open", "left") == "right":
        args.append("--held")
    if entry.get("press"):
        args += ["--press", entry["press"]]
    done = run(MAP_VIEW, "creature", *args)
    return [[int(v) for v in line.split()[1:]] for line in done.splitlines()
            if line.startswith("box ")]


def creature_digest(screen, boxes):
    """The digest of a 5-6-5 screen's pixels inside `boxes` (each x, y, width, height), in order:
    SHA-256, the first 16 hexadecimal digits."""
    h = hashlib.sha256()
    for x, y, w, height in boxes:
        h.update(np.ascontiguousarray(screen[y:y + height, x:x + w], dtype="<u2").tobytes())
    return h.hexdigest()[:16]


def creature_drawn_digests():
    path = CREATURE / "drawn.txt"
    if not path.exists():
        return {}
    lines = [line.split() for line in path.read_text().splitlines()
             if line and not line.startswith("#")]
    return {ident: (digest, [int(v) for v in shown.split(",")]) for ident, digest, shown in lines}


def write_creature_digests(digests):
    lines = ["# Ours of each creature dialog recorded (h3map.py creature --record): the digest of",
             "# the pixels inside its boxes (h3map.creature_digest) at the creature's group and",
             "# frame the original showed, `<id> <sha256, 16 digits> <group>,<frame>`."]
    lines += [f"{i} {d} {s[0]},{s[1]}" for i, (d, s) in sorted(digests.items())]
    (CREATURE / "drawn.txt").write_text("\n".join(lines) + "\n")


def drawn_creature(base, record):
    """`drawn` over the creature dialog's recordings (E24 M6 T1b1): each drawn by ours at the
    creature's group and frame drawn.txt keeps, its digest against the one kept (`same`,
    `CHANGED`, or not recorded); with `record` the digests written again. Returns the count not
    the same and the count not drawn."""
    digests = creature_drawn_digests()
    failed = broken = 0
    for e in creature_entries():
        kept = digests.get(e["id"])
        if kept is None:
            print(f"creature {e['id']}: not recorded (`creature --only {e['id']} --record`)",
                  flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            boxes = creature_ours(e, kept[1], out / "ours.png")
        except (RuntimeError, OSError) as err:
            print(f"creature {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        digest = creature_digest(h3cap.png565(out / "ours.png"), boxes)
        verdict = "same" if digest == kept[0] else "CHANGED"
        failed += verdict != "same"
        print(f"creature {e['id']}: {verdict}", flush=True)
        digests[e["id"]] = (digest, kept[1])
    if record and not broken:
        write_creature_digests(digests)
    return failed, broken


def run_creature(rest):
    """`creature` (E24 M6 T1b1): every recording of clients/map/creature/set.toml (or one) shown
    in the original and drawn by ours; the boxes the same, the differing pixels inside them
    against the entry's `differing`; with `--record` ours' digests written (drawn.txt). With
    `--drawn` ours alone against drawn.txt (no Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_CREATURE
    drawn_only, record = "--drawn" in rest, "--record" in rest
    digests = creature_drawn_digests()
    failed = 0
    for e in creature_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept = digests.get(e["id"])
                if kept is None:
                    print(f"{e['id']}: not recorded (`creature --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                boxes = creature_ours(e, kept[1], out / "ours.png")
                digest = creature_digest(h3cap.png565(out / "ours.png"), boxes)
                verdict = "same" if digest == kept[0] else "CHANGED"
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            for attempt in (1, 2):
                try:
                    cap, boxes, shown = creature_capture(e, out)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            ours_boxes = creature_ours(e, shown, out / "ours.png")
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        ours = h3cap.png565(out / "ours.png")
        np.save(out / "cap.npy", cap)
        differ = np.zeros(cap.shape, bool)
        for x, y, w, h in boxes:
            differ[y:y + h, x:x + w] |= cap[y:y + h, x:x + w] != ours[y:y + h, x:x + w]
        n = int(differ.sum())
        same_boxes = ours_boxes == boxes
        recorded = e.get("differing")
        verdict = ("new" if recorded is None else
                   "ok" if n == recorded and same_boxes else "CHANGED")
        failed += verdict != "ok"
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        print(f"{e['id']}: {n} differing{where}, boxes {boxes}"
              f"{'' if same_boxes else f' (ours {ours_boxes})'}, creature {shown}: {verdict}",
              flush=True)
        if record and same_boxes:
            digests[e["id"]] = (creature_digest(ours, boxes), shown)
    if record:
        write_creature_digests(digests)
    return 1 if failed else 0


# The map's split dialog over the original's hero screen (E24 M6 T1b2, `map-client-sub1`;
# docs/epics/E24-design-m6.md §6.2; the runbook's "The split dialog"): its recordings' list and
# situations, the digests of ours, the captures' folder (local).
SPLIT = CLIENTS / "map/split"
OUT_SPLIT = CLIENTS / "out/split"
# The split dialog's vtable (split_dialog_create 0x449790) and box.
SPLIT_VTABLE = 0x63B8F8
SPLIT_PLACE = [177, 20]
# Its creatures (items 2 and 3): group +0x38, frame +0x34 (no idle tick: group 2's frame 0).
SPLIT_CREATURES = (2, 3)
# Its items by the inputs' names (h3-map-view split's), the bar (6) for its arrows.
SPLIT_ITEMS = {"source": 4, "target": 5, "ok": 30722, "cancel": 30721, "background": 0}
SPLIT_BAR = 6
# The xdotool names of the inputs' keys.
SPLIT_KEYS = {"backspace": "BackSpace", "home": "Home", "end": "End", "left": "Left",
              "right": "Right", "delete": "Delete", "enter": "Return", "escape": "Escape"}
SPLIT_VERBS = ("hover", "click", "press", "move", "release", "type", "key")
# The cursor's square around the pointer kept over the dialog (`pointer = "keep"`: from 8 above and
# left of it, 48 wide): masked from the comparison and the digest (the original draws its cursor
# into the screen; ours none).
SPLIT_CURSOR, SPLIT_CURSOR_FROM = 48, 8
SPLIT_KEY_NAMES = {"id", "situation", "from", "to", "inputs", "pointer", "differing", "why"}


def split_entries(only=None):
    """The recordings of clients/map/split/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((SPLIT / "set.toml").read_text())["dialog"]
    for e in entries:
        extra = set(e) - SPLIT_KEY_NAMES
        if extra or not (0 <= e["from"] <= 6 and 0 <= e["to"] <= 6) or e["from"] == e["to"]:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, or a slot past 6 or twice")
        for step in e.get("inputs", []):
            verb = step.split(":", 1)[0]
            if verb not in SPLIT_VERBS or (verb == "release") != (step == "release"):
                raise ValueError(f"{e['id']}: `{step}` is no input")
            if verb == "key" and step.split(":", 1)[1] not in SPLIT_KEYS:
                raise ValueError(f"{e['id']}: `{step}`: no such key")
        if e.get("pointer", "park") not in ("park", "keep"):
            raise ValueError(f"{e['id']}: `pointer` is park or keep")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no split dialog `{only}` in clients/map/split/set.toml")
    return entries


def split_point(mem, corner, spot):
    """The screen's point of an input's `spot` in the original's split dialog at `corner`: an
    item's centre by name, the bar's arrows' (its first and last 16 pixels), or `x,y` from the
    dialog's corner."""
    if spot in SPLIT_ITEMS:
        return h3adv.item_centre(mem, SPLIT_ITEMS[spot])
    if spot in ("left", "right"):
        x, y, w, h = next(i["box"] for i in mem.dialog_items() if i["id"] == SPLIT_BAR)
        return (x + 8 if spot == "left" else x + w - 8), y + h // 2
    x, y = (int(v) for v in spot.split(","))
    return corner[0] + x, corner[1] + y


def split_ours_input(step, corner):
    """An input as h3-map-view split takes it: a point from the dialog's corner on the screen."""
    verb, _, spot = step.partition(":")
    if verb in ("hover", "click", "press", "move") and "," in spot:
        x, y = (int(v) for v in spot.split(","))
        return f"{verb}:{corner[0] + x},{corner[1] + y}"
    return step


def split_capture(entry, out):
    """One recording (E24 M6 T1b2): the situation staged, Red's one hero's hero screen opened (a
    click on it on the map), the clock frozen, the `from` slot selected, the split button pressed
    and the `to` slot clicked, the pointer parked off the hero screen; each input given and the
    frozen clock stepped after it. Returns the screen (dumped, `split.xwd`), the dialog's box (None
    once closed), the pointer kept over it (None when parked), the creatures' [group, frame] and
    the hero's army after (`slot:creature:count`, its non-empty slots)."""
    path = SPLIT / f"{entry['situation']}.toml"
    game, mem, _, _ = stage(path, out)
    held = []
    try:
        player = mem.player(mem.current_player())
        if len(player["heroes"]) != 1:
            raise ValueError(f"{entry['id']}: Red has {len(player['heroes'])} heroes, not one")
        index = player["heroes"][0]
        h3adv.open_hero_screen(game, mem, mem.hero(index)["name"])
        game.clock("freeze")
        army = h3adv.SCREEN_ITEMS["hero"]["army"]
        game.click(*h3adv.item_centre(mem, army + entry["from"]), 0.5)
        game.click(*h3adv.item_centre(mem, h3adv.SCREEN_ITEMS["hero"]["split"]), 0.5)
        game.click(*h3adv.item_centre(mem, army + entry["to"]), 0.5)
        game.move(*CREATURE_PARK)
        h3adv.wait_for(lambda: (mem.dialog() or {}).get("vtable") == SPLIT_VTABLE,
                       lambda: f"{entry['id']}: the split dialog ({mem.dialog()})")
        creature_settle(game)
        box = mem.dialog()["box"]
        corner = box[:2]
        pointer = None
        for step in entry.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb in ("hover", "click", "press", "move"):
                pointer = split_point(mem, corner, arg)
                game.move(*pointer)
                time.sleep(0.2)
                if verb == "click":
                    h3drive.run("xdotool", "click", "1")
                elif verb == "press":
                    h3drive.run("xdotool", "mousedown", "1")
                    held.append(1)
            elif verb == "release":
                h3drive.run("xdotool", "mouseup", "1")
                held.remove(1)
            elif verb == "type":
                for c in arg:
                    game.key(c)
            else:
                game.key(SPLIT_KEYS[arg])
            creature_settle(game)
        if entry.get("pointer", "park") == "park" or pointer is None:
            game.move(*CREATURE_PARK)
            pointer = None
            creature_settle(game)
        shown = (mem.dialog() or {}).get("vtable") == SPLIT_VTABLE
        creatures = []
        if shown:
            items = {i["id"]: i["at"] for i in mem.dialog_items()}
            creatures = [[mem.i32(items[i] + CREATURE_GROUP), mem.i32(items[i] + CREATURE_FRAME)]
                         for i in SPLIT_CREATURES]
        after = " ".join(f"{k}:{t}:{c}" for k, (t, c) in enumerate(mem.hero(index)["slots"])
                         if t >= 0)
        cap = game.settled()
        game.dump(out / "split.xwd")
        if not np.array_equal(h3drive.xwd565((out / "split.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
    finally:
        for button in held:
            h3drive.run("xdotool", "mouseup", str(button))
        game.stop()
    return cap, (box if shown else None), pointer, creatures, after


def split_ours(entry, corner, png):
    """Ours of `entry` (`h3-map-view split`, from the engine's view) into `png`, its inputs'
    points from `corner` (the original's dialog's): its box (None once closed) and army line."""
    args = [str(SPLIT / f"{entry['situation']}.toml"), "--from", str(entry["from"]),
            "--to", str(entry["to"]), "--out", str(png)]
    for step in entry.get("inputs", []):
        args += ["--input", split_ours_input(step, corner)]
    done = run(MAP_VIEW, "split", *args)
    box, army = None, None
    for line in done.splitlines():
        if line.startswith("box "):
            box = [int(v) for v in line.split()[1:]]
        elif line.startswith("army"):
            army = line[len("army"):].strip()
    return box, army


def split_masked(screen, pointer):
    """`screen` with the cursor's square at `pointer` (none: as it is) made 0."""
    if pointer is None:
        return screen
    screen = screen.copy()
    x, y = (v - SPLIT_CURSOR_FROM for v in pointer)
    screen[max(y, 0):y + SPLIT_CURSOR, max(x, 0):x + SPLIT_CURSOR] = 0
    return screen


def split_digest(screen, box, army, pointer):
    """The digest of ours: the pixels inside `box` (the cursor's square masked), or the army
    line once closed."""
    if box is None:
        return hashlib.sha256(army.encode()).hexdigest()[:16]
    return creature_digest(split_masked(screen, pointer), [box])


def split_drawn_digests():
    path = SPLIT / "drawn.txt"
    if not path.exists():
        return {}
    digests = {}
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            ident, digest, corner, pointer = line.split()
            digests[ident] = (digest, [int(v) for v in corner.split(",")],
                              None if pointer == "-" else [int(v) for v in pointer.split(",")])
    return digests


def write_split_digests(digests):
    lines = ["# Ours of each split dialog recorded (h3map.py split --record): the digest of the",
             "# pixels inside its box (the cursor's square at a kept pointer masked) or, once closed,",
             "# of the hero's army line; the original's dialog corner the inputs' points are from and",
             "# the pointer kept (`-`: parked). `<id> <sha256, 16 digits> <x>,<y> <x>,<y>|-`."]
    for ident, (digest, corner, pointer) in sorted(digests.items()):
        kept = "-" if pointer is None else f"{pointer[0]},{pointer[1]}"
        lines.append(f"{ident} {digest} {corner[0]},{corner[1]} {kept}")
    (SPLIT / "drawn.txt").write_text("\n".join(lines) + "\n")


def split_drawn_one(e, kept, out):
    """Ours of entry `e` against its kept digest: `same` or `CHANGED`."""
    box, army = split_ours(e, kept[1], out / "ours.png")
    ours = h3cap.png565(out / "ours.png")
    digest = split_digest(ours, box, army, kept[2])
    return ("same" if digest == kept[0] else "CHANGED"), digest


def drawn_split(base, record):
    """`drawn` over the split dialog's recordings (E24 M6 T1b2): each drawn by ours with the
    original's corner drawn.txt keeps, its digest against the one kept (`same`, `CHANGED`, or not
    recorded); with `record` the digests written again. Returns the count not the same and the
    count not drawn."""
    digests = split_drawn_digests()
    failed = broken = 0
    for e in split_entries():
        kept = digests.get(e["id"])
        if kept is None:
            print(f"split {e['id']}: not recorded (`split --only {e['id']} --record`)", flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            verdict, digest = split_drawn_one(e, kept, out)
        except (RuntimeError, OSError) as err:
            print(f"split {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        failed += verdict != "same"
        print(f"split {e['id']}: {verdict}", flush=True)
        digests[e["id"]] = (digest, kept[1], kept[2])
    if record and not broken:
        write_split_digests(digests)
    return failed, broken


def run_split(rest):
    """`split` (E24 M6 T1b2): every recording of clients/map/split/set.toml (or one) shown in the
    original and drawn by ours; open, the boxes the same and the differing pixels inside against
    the entry's `differing`; closed, the armies the same; with `--record` ours' digests written
    (drawn.txt). With `--drawn` ours alone against drawn.txt (no Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_SPLIT
    drawn_only, record = "--drawn" in rest, "--record" in rest
    digests = split_drawn_digests()
    failed = 0
    for e in split_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept = digests.get(e["id"])
                if kept is None:
                    print(f"{e['id']}: not recorded (`split --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                verdict, _ = split_drawn_one(e, kept, out)
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            for attempt in (1, 2):
                try:
                    cap, box, pointer, creatures, after = split_capture(e, out)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            corner = (box or [*SPLIT_PLACE, 0, 0])[:2]
            ours_box, ours_army = split_ours(e, corner, out / "ours.png")
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        ours = h3cap.png565(out / "ours.png")
        np.save(out / "cap.npy", cap)
        recorded = e.get("differing")
        if box is None:
            same = ours_box is None and ours_army == after
            n = 0 if same else 1
            print(f"{e['id']}: closed, army {after!r}"
                  f"{'' if same else f' (ours {ours_army!r}, box {ours_box})'}", flush=True)
        else:
            mine, theirs = split_masked(ours, pointer), split_masked(cap, pointer)
            x, y, w, h = box
            differ = theirs[y:y + h, x:x + w] != mine[y:y + h, x:x + w]
            n = int(differ.sum())
            same = ours_box == box
            where = ""
            if n:
                ys, xs = np.nonzero(differ)
                where = f" in ({x + xs.min()}, {y + ys.min()}) to ({x + xs.max()}, {y + ys.max()})"
            print(f"{e['id']}: {n} differing{where}, box {box}"
                  f"{'' if same else f' (ours {ours_box})'}, creatures {creatures}, army "
                  f"{after!r}", flush=True)
        verdict = ("new" if recorded is None else
                   "ok" if n == recorded and same else "CHANGED")
        failed += verdict != "ok"
        print(f"{e['id']}: {verdict}", flush=True)
        if record and same:
            digests[e["id"]] = (split_digest(ours, ours_box, ours_army, pointer), corner,
                                pointer and list(pointer))
    if record:
        write_split_digests(digests)
    return 1 if failed else 0


# The map's army dialog (E24 M6 T1c1, `map-client-sub1`; docs/epics/E24-design-m6.md §6.3; the
# runbook's "The army dialog"): its recordings' list and situations, the digests of ours, the
# captures' folder (local).
ARMY = CLIENTS / "map/army"
OUT_ARMY = CLIENTS / "out/army"
# The army dialog's vtable (army_full_dialog_create 0x5D0B40) and box (garrison_dialog_create
# 0x5CE830's place and size). Since E24 M6 T4a a garrison's exchange too, the same dialog's
# (garrison_exchange_create 0x5D0E00, its vtable 0x643890).
ARMY_VTABLE = 0x643854
EXCHANGE_VTABLE = 0x643890
ARMY_VTABLES = (ARMY_VTABLE, EXCHANGE_VTABLE)
# A message box (framed_dialog_vtable) before it, and how many are closed at most.
ARMY_MESSAGE, ARMY_BOXES = 0x63DB40, 3
ARMY_BOX = [125, 102, 549, 392]
# Its items by the inputs' names: the slots' selection frames (the hover's ids), the lower bar's
# portrait, the crest, Split, OK, the background.
# Since E24 M6 T1c2 the topmost box's too (a window over the dialog: the creature dialog's
# Dismiss, its question's yes and no, the split dialog's Cancel and edits; `ok` any box's OK;
# since T6h the creature dialog's morale and luck, whose descriptions a right press holds).
ARMY_ITEMS = {"portrait": 0x7C, "crest": 0x64, "split": 0x9A, "ok": 0x7802, "background": 0x94,
              "dismiss": 0x7803, "yes": 0x7805, "no": 0x7806, "cancel": 0x7801, "source": 4,
              "target": 5, "morale": 219, "luck": 220}
ARMY_BARS = {"upper": 0x73, "lower": 0x8C}
ARMY_STEPS = {"up": "Up", "down": "Down", "left": "Left", "right": "Right"}
ARMY_HELD = {"shift": "Shift_L"}
# E24 M6 T1c2: a press, a move and a release apart (the split dialog's bar), the right button
# pressed and held (`rpress`) and released, typed text and keys (the split dialog's, a box's).
ARMY_VERBS = ("hover", "click", "press", "move", "release", "rpress", "rrelease", "down", "up",
              "type", "key", "step")
# A step's walk on the map (`step:<dir>` after the OK: the hero walked off the mine and on
# again): the clock run until the dialog opens again, or this long without one.
ARMY_STEP_WAIT = 3.0
ARMY_KEYS = {"backspace": "BackSpace", "d": "d", "enter": "Return", "escape": "Escape"}
# The creature dialog's box over the army dialog (`creature_dialog` at (119, 20)): its picture
# read at the capture while it shows, under a question too.
ARMY_CREATURE_BOX = [119, 20, 298, 311]
ARMY_KEY_NAMES = {"id", "situation", "step", "inputs", "pointer", "differing", "closed", "why"}


def army_entries(only=None):
    """The recordings of clients/map/army/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((ARMY / "set.toml").read_text())["dialog"]
    for e in entries:
        extra = set(e) - ARMY_KEY_NAMES
        if extra or e["step"] not in ARMY_STEPS:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, or no such step")
        for step in e.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb not in ARMY_VERBS or (verb in ("down", "up") and arg not in ARMY_HELD) or (
                    verb == "key" and arg not in ARMY_KEYS) or (
                    verb == "step" and arg not in ARMY_STEPS):
                raise ValueError(f"{e['id']}: `{step}` is no input")
        if e.get("pointer", "park") not in ("park", "keep"):
            raise ValueError(f"{e['id']}: `pointer` is park or keep")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no army dialog `{only}` in clients/map/army/set.toml")
    return entries


def army_point(mem, corner, spot):
    """The screen's point of an input's `spot` in the original's army dialog at `corner` (an item
    the topmost box's; since T1c2 the split dialog's bar's arrows, `left` and `right`)."""
    if spot in ARMY_ITEMS:
        return h3adv.item_centre(mem, ARMY_ITEMS[spot])
    if spot in ("left", "right"):
        x, y, w, h = next(i["box"] for i in mem.dialog_items() if i["id"] == SPLIT_BAR)
        return (x + 8 if spot == "left" else x + w - 8), y + h // 2
    bar, _, slot = spot.partition(":")
    if bar in ARMY_BARS:
        return h3adv.item_centre(mem, ARMY_BARS[bar] + int(slot))
    x, y = (int(v) for v in spot.split(","))
    return corner[0] + x, corner[1] + y


def army_ours_input(step, corner):
    """An input as h3-map-view army takes it: a point from the dialog's corner on the screen."""
    verb, _, spot = step.partition(":")
    if verb in ("hover", "click", "press", "move", "rpress") and "," in spot:
        x, y = (int(v) for v in spot.split(","))
        return f"{verb}:{corner[0] + x},{corner[1] + y}"
    return step


def army_capture(entry, out):
    """One recording (E24 M6 T1c1): the situation staged, Red's one hero stepped by the arrow key
    onto the mine or the event (the dialog, its vtable 0x643854; since T4a onto a garrison, its
    exchange's 0x643890), the clock frozen, the pointer
    parked; each input given and the frozen clock stepped after it. Since T1c2 the inputs may
    open windows over the dialog (the creature dialog, its question, the split dialog, the held
    creature dialog) or close it (`closed`: its OK). Returns the screen (dumped, `army.xwd`), the
    topmost box (None once closed), the pointer kept over it (None when parked), the creature
    dialog's picture's [group, frame] while it shows (None else), and once closed the armies
    after (`slot:creature:count`: the hero's, and the mine's guards of an own mine or since T4a
    the situation's one garrison's army)."""
    path = ARMY / f"{entry['situation']}.toml"
    game, mem, _, _ = stage(path, out)
    held, buttons = [], []
    try:
        player = mem.player(mem.current_player())
        if len(player["heroes"]) != 1:
            raise ValueError(f"{entry['id']}: Red has {len(player['heroes'])} heroes, not one")
        index = player["heroes"][0]
        game.move(*CREATURE_PARK)
        game.key(ARMY_STEPS[entry["step"]], 0.5)
        # An event's box before the dialog (its message, empty: the find's box) closed by Enter.
        for _ in range(ARMY_BOXES + 1):
            h3adv.wait_for(lambda: (mem.dialog() or {}).get("vtable") in (*ARMY_VTABLES,
                                                                         ARMY_MESSAGE),
                           lambda: f"{entry['id']}: the army dialog ({mem.dialog()})",
                           limit=15.0)
            if mem.dialog()["vtable"] in ARMY_VTABLES:
                break
            time.sleep(0.5)
            game.key("Return", 0.5)
        else:
            raise RuntimeError(f"{entry['id']}: more than {ARMY_BOXES} boxes before the dialog")
        time.sleep(0.5)
        game.clock("freeze")
        creature_settle(game)
        box = mem.dialog()["box"]
        corner = box[:2]
        pointer, picture = None, None
        for step in entry.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb in ("hover", "click", "press", "move", "rpress"):
                pointer = army_point(mem, corner, arg)
                game.move(*pointer)
                time.sleep(0.2)
                if verb == "click":
                    h3drive.run("xdotool", "click", "1")
                elif verb in ("press", "rpress"):
                    button = "1" if verb == "press" else "3"
                    h3drive.run("xdotool", "mousedown", button)
                    buttons.append(button)
            elif verb in ("release", "rrelease"):
                button = "1" if verb == "release" else "3"
                h3drive.run("xdotool", "mouseup", button)
                buttons.remove(button)
            elif verb == "type":
                for c in arg:
                    game.key(c)
            elif verb == "key":
                game.key(ARMY_KEYS[arg])
            elif verb == "step":
                # The map's clock runs for the walk; frozen again at the dialog it opens, or once
                # the walk is done.
                game.clock("run")
                game.key(ARMY_STEPS[arg], 0.5)
                end = time.monotonic() + ARMY_STEP_WAIT
                while time.monotonic() < end and (mem.dialog() or {}).get("vtable") not in ARMY_VTABLES:
                    time.sleep(0.1)
                time.sleep(0.5)
                game.clock("freeze")
                pointer = None
            elif verb == "down":
                h3drive.run("xdotool", "keydown", ARMY_HELD[arg])
                held.append(ARMY_HELD[arg])
            else:
                h3drive.run("xdotool", "keyup", ARMY_HELD[arg])
                held.remove(ARMY_HELD[arg])
            creature_settle(game)
            # The creature dialog's picture while it shows (a question may come over it).
            shown = mem.dialog() or {}
            if shown.get("box") == ARMY_CREATURE_BOX:
                picture = next((i["at"] for i in mem.dialog_items()
                                if i["id"] == CREATURE_PICTURE), None)
            elif shown.get("vtable") in ARMY_VTABLES:
                picture = None
        if not buttons and (entry.get("pointer", "park") == "park" or pointer is None):
            game.move(*CREATURE_PARK)
            pointer = None
            creature_settle(game)
        top = mem.dialog() or {}
        after = None
        if entry.get("closed"):
            if top.get("vtable") in (*ARMY_VTABLES, ARMY_MESSAGE):
                raise RuntimeError(f"{entry['id']}: the army dialog did not close ({top})")
            hero = " ".join(f"{k}:{t}:{c}" for k, (t, c) in enumerate(mem.hero(index)["slots"])
                            if t >= 0)
            mines = [m for m in mem.mines() if m["owner"] == 0]
            def listed(army):
                return " ".join(f"{k}:{t}:{c}" for k, (t, c) in enumerate(army) if t >= 0)
            guards = listed(mines[0]["guards"]) if len(mines) == 1 else None
            # E24 M6 T4a: an exchange's garrison (a situation's one) after it, as the upper bar.
            garrisons = mem.garrisons() if guards is None else []
            if len(garrisons) == 1:
                guards = listed(garrisons[0]["army"])
            after = {"hero": hero, "guards": guards, "paid": resources_after(path, mem)}
        elif not top:
            raise RuntimeError(f"{entry['id']}: the army dialog closed")
        creature = None
        if picture is not None and not entry.get("closed"):
            creature = [mem.i32(picture + CREATURE_GROUP), mem.i32(picture + CREATURE_FRAME)]
        cap = game.settled()
        game.dump(out / "army.xwd")
        if not np.array_equal(h3drive.xwd565((out / "army.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
    finally:
        for key in held:
            h3drive.run("xdotool", "keyup", key)
        for button in buttons:
            h3drive.run("xdotool", "mouseup", button)
        game.stop()
    return cap, (None if entry.get("closed") else top["box"]), pointer, creature, after, corner


def army_ours(entry, corner, png, creature=None):
    """Ours of `entry` (`h3-map-view army`, from the engine's view) into `png`, its inputs'
    points from `corner` (the original's dialog's), the creature dialog's picture at `creature`
    ([group, frame]): its boxes (the dialog's first) and lines."""
    args = [str(ARMY / f"{entry['situation']}.toml"), "--step", entry["step"], "--out", str(png)]
    for step in entry.get("inputs", []):
        args += ["--input", army_ours_input(step, corner)]
    if creature is not None:
        args += ["--shown", f"{creature[0]},{creature[1]}"]
    # The pointer parked off the dialog moves the mouse there too (the hover over nothing), unless
    # a button is held (a right press's held dialog: its pointer kept).
    held = sum(1 if s.split(":")[0] in ("press", "rpress") else -1 if s in ("release", "rrelease")
               else 0 for s in entry.get("inputs", []))
    if entry.get("pointer", "park") == "park" and not held and not entry.get("closed"):
        args += ["--input", f"hover:{CREATURE_PARK[0]},{CREATURE_PARK[1]}"]
    done = run(MAP_VIEW, "army", *args)
    boxes = [[int(v) for v in line.split()[1:]] for line in done.splitlines()
             if line.startswith("box ")]
    return boxes, done.splitlines()


def army_digest(screen, boxes, pointer):
    """The digest of ours: the pixels inside `boxes` in order (the dialog's, then each window over
    it), the cursor's square masked."""
    return creature_digest(split_masked(screen, pointer), boxes)


def army_lines_digest(lines):
    """The digest of ours once closed (E24 M6 T1c2): its army lines (`army ...`), in order."""
    text = "\n".join(line for line in lines if line.startswith("army "))
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def army_drawn_digests():
    path = ARMY / "drawn.txt"
    if not path.exists():
        return {}
    digests = {}
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            ident, digest, corner, pointer, *creature = line.split()
            digests[ident] = (digest, [int(v) for v in corner.split(",")],
                              None if pointer == "-" else [int(v) for v in pointer.split(",")],
                              [int(v) for v in creature[0].split(",")] if creature else None)
    return digests


def write_army_digests(digests):
    lines = ["# Ours of each army dialog recorded (h3map.py army --record): the digest of the pixels",
             "# inside its boxes (the cursor's square at a kept pointer masked; once closed, of its",
             "# army lines); the original's dialog corner the inputs' points are from, the pointer",
             "# kept (`-`: parked) and the creature dialog's picture's group and frame, if it shows.",
             "# `<id> <sha256, 16 digits> <x>,<y> <x>,<y>|- [<group>,<frame>]`."]
    for ident, (digest, corner, pointer, creature) in sorted(digests.items()):
        kept = "-" if pointer is None else f"{pointer[0]},{pointer[1]}"
        shown = "" if creature is None else f" {creature[0]},{creature[1]}"
        lines.append(f"{ident} {digest} {corner[0]},{corner[1]} {kept}{shown}")
    (ARMY / "drawn.txt").write_text("\n".join(lines) + "\n")


def army_drawn_one(e, kept, out):
    """Ours of entry `e` against its kept digest: `same` or `CHANGED`."""
    boxes, lines = army_ours(e, kept[1], out / "ours.png", kept[3])
    if e.get("closed"):
        digest = army_lines_digest(lines)
    elif not boxes:
        return "CHANGED", None
    else:
        digest = army_digest(h3cap.png565(out / "ours.png"), boxes, kept[2])
    return ("same" if digest == kept[0] else "CHANGED"), digest


def drawn_army(base, record):
    """`drawn` over the army dialog's recordings (E24 M6 T1c1): each drawn by ours with the
    original's corner drawn.txt keeps, its digest against the one kept (`same`, `CHANGED`, or not
    recorded); with `record` the digests written again. Returns the count not the same and the
    count not drawn."""
    digests = army_drawn_digests()
    failed = broken = 0
    for e in army_entries():
        kept = digests.get(e["id"])
        if kept is None:
            print(f"army {e['id']}: not recorded (`army --only {e['id']} --record`)", flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            verdict, digest = army_drawn_one(e, kept, out)
        except (RuntimeError, OSError) as err:
            print(f"army {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        failed += verdict != "same"
        print(f"army {e['id']}: {verdict}", flush=True)
        if digest is not None:
            digests[e["id"]] = (digest, kept[1], kept[2], kept[3])
    if record and not broken:
        write_army_digests(digests)
    return failed, broken


def army_line(lines, prefix):
    """The rest of ours' line that starts with `prefix`, None without one."""
    return next((line[len(prefix):].strip() for line in lines if line.startswith(prefix)), None)


def run_army(rest):
    """`army` (E24 M6 T1c1): every recording of clients/map/army/set.toml (or one) shown in the
    original and drawn by ours; the boxes the same and the differing pixels inside against the
    entry's `differing`; with `--record` ours' digests written (drawn.txt). Since T1c2 a window
    over the dialog compared inside its box too, and an entry `closed` by its OK compared by the
    armies after (the hero's, and an own mine's guards: ours' at the OK). With `--drawn` ours
    alone against drawn.txt (no Wine); with `--original` the original's alone (its screen kept,
    `cap.png`; ours not drawn)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_ARMY
    drawn_only, record = "--drawn" in rest, "--record" in rest
    original_only = "--original" in rest
    digests = army_drawn_digests()
    failed = 0
    for e in army_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept = digests.get(e["id"])
                if kept is None:
                    print(f"{e['id']}: not recorded (`army --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                verdict, _ = army_drawn_one(e, kept, out)
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            for attempt in (1, 2):
                try:
                    cap, top, pointer, creature, after, corner = army_capture(e, out)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            np.save(out / "cap.npy", cap)
            if original_only:
                h3drive.run("convert", str(out / "army.xwd"), str(out / "cap.png"))
                print(f"{e['id']}: box {top}, pointer {pointer}, creature {creature}, "
                      f"after {after}", flush=True)
                continue
            boxes, lines = army_ours(e, corner, out / "ours.png", creature)
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        if e.get("closed"):
            hero, upper = army_line(lines, "army hero"), army_line(lines, "army upper")
            paid = after_lines(lines, after["paid"], ()) == after["paid"]
            same = (hero == after["hero"] and paid
                    and (after["guards"] is None or upper == after["guards"]))
            print(f"{e['id']}: the hero's {after['hero']!r} (ours {hero!r}), the guards "
                  f"{after['guards']!r} (ours {upper!r}), {after['paid']}{'' if paid else ' NOT OURS'}",
                  flush=True)
            verdict = "ok" if same else "CHANGED"
            failed += verdict != "ok"
            print(f"{e['id']}: {verdict}", flush=True)
            if record and same:
                digests[e["id"]] = (army_lines_digest(lines), corner, None, None)
            continue
        ours = h3cap.png565(out / "ours.png")
        mine, theirs = split_masked(ours, pointer), split_masked(cap, pointer)
        inside = np.zeros(cap.shape, dtype=bool)
        for x, y, w, h in boxes:
            inside[y:y + h, x:x + w] = True
        differ = (theirs != mine) & inside
        n = int(differ.sum())
        same = bool(boxes) and boxes[0] == ARMY_BOX and boxes[-1] == top
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        print(f"{e['id']}: {n} differing{where}, top box {top}"
              f"{'' if same else f' (ours {boxes})'}", flush=True)
        recorded = e.get("differing")
        verdict = "new" if recorded is None else "ok" if n == recorded and same else "CHANGED"
        failed += verdict != "ok"
        print(f"{e['id']}: {verdict}", flush=True)
        if record and same:
            digests[e["id"]] = (army_digest(ours, boxes, pointer), corner,
                                pointer and list(pointer), creature)
    if record and not original_only:
        write_army_digests(digests)
    return 1 if failed else 0



# The map's recruit dialog (E24 M6 T2a, `map-client-sub1`; docs/epics/E24-design-m6.md §6.4; the
# runbook's "The recruit dialog"): its recordings' list and situations, the digests of ours, the
# captures' folder (local).
RECRUIT = CLIENTS / "map/recruit"
OUT_RECRUIT = CLIENTS / "out/recruit"
# The hire question before it (a message box, framed_dialog_vtable), accepted by Enter.
RECRUIT_QUESTION = 0x63DB40
# Its cards' creatures (items 534 + i, the window's +0x5C + 4i): group +0x38, frame +0x34.
RECRUIT_CREATURES = 534
# Its items by the inputs' names (h3-map-view recruit's), the bar (559) for its arrows, a card's
# frame (538 + i) by `card:<i>`.
RECRUIT_ITEMS = {"max": 532, "recruit": 30722, "cancel": 30721, "amount": 526, "background": 0,
                 "ok": 30722}
RECRUIT_BAR, RECRUIT_CARDS = 559, 538
RECRUIT_KEYS = {"backspace": "BackSpace", "home": "Home", "end": "End", "enter": "Return",
                "escape": "Escape", "m": "m"}
RECRUIT_VERBS = ("hover", "click", "press", "move", "release", "rpress", "rrelease", "type",
                 "key")
RECRUIT_KEY_NAMES = {"id", "situation", "step", "inputs", "pointer", "differing", "closed", "camp",
                     "why"}
# E24 M6 T2b: a card's creature dialog's box (`creature_type_dialog_create` 0x5F4210 at (119, 32),
# 298 x 311) and a Refugee Camp's class (its creature written into the game, `recruit_camp`).
RECRUIT_TYPE_BOX = [119, 32, 298, 311]
RECRUIT_CAMP_CLASS = 78


def recruit_entries(only=None):
    """The recordings of clients/map/recruit/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((RECRUIT / "set.toml").read_text())["dialog"]
    for e in entries:
        extra = set(e) - RECRUIT_KEY_NAMES
        if extra or e["step"] not in ARMY_STEPS:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, or no such step")
        for step in e.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb not in RECRUIT_VERBS or (verb in ("release", "rrelease")) != (
                    step in ("release", "rrelease")) or (verb == "key" and arg not in RECRUIT_KEYS):
                raise ValueError(f"{e['id']}: `{step}` is no input")
        if e.get("pointer", "park") not in ("park", "keep"):
            raise ValueError(f"{e['id']}: `pointer` is park or keep")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no recruit dialog `{only}` in clients/map/recruit/set.toml")
    return entries


def recruit_point(mem, corner, spot):
    """The screen's point of an input's `spot` in the original's recruit dialog at `corner`: an
    item's centre by name, the topmost box's (`ok` a box's over the dialog; a card's frame by
    `card:<i>`), the bar's arrows' (its first and last 16 pixels), or `x,y` from the dialog's
    corner."""
    if spot in RECRUIT_ITEMS:
        return h3adv.item_centre(mem, RECRUIT_ITEMS[spot])
    if spot.startswith("card:"):
        return h3adv.item_centre(mem, RECRUIT_CARDS + int(spot[5:]))
    if spot in ("left", "right"):
        x, y, w, h = next(i["box"] for i in mem.dialog_items() if i["id"] == RECRUIT_BAR)
        return (x + 8 if spot == "left" else x + w - 8), y + h // 2
    x, y = (int(v) for v in spot.split(","))
    return corner[0] + x, corner[1] + y


def recruit_camp(mem, camp):
    """A Refugee Camp's creature and count written into the original's game (E24 M6 T2b: the
    engine's, `camp` [number, count] as ours drew them at the map's start): the one class-78
    object's entrance tile's word (the count) and subclass (the creature)."""
    anchors = [o["anchor"] for o in mem.objects() if o["class"] == RECRUIT_CAMP_CLASS]
    if len(anchors) != 1:
        raise ValueError(f"{len(anchors)} Refugee Camps, not one")
    mem.write_camp(*anchors[0], creature=camp[0], count=camp[1])


def recruit_capture(entry, out, camp=None):
    """One recording (E24 M6 T2a): the situation staged (since T2b a Refugee Camp's creature and
    count `camp` written), Red's one hero stepped by the arrow key onto the source, its hire
    question accepted by Enter, the clock frozen once the dialog shows (its window's vtable
    0x640C4C), the pointer parked; each input given and the frozen clock stepped after it. Since
    T2b the inputs may open windows over the dialog (a card's creature dialog, modal or held; the
    no-room box) or close it (`closed`: the purchase of a source of one creature, Cancel).
    Returns the screen (dumped, `recruit.xwd`), the topmost box (None once closed), the pointer
    kept over it (None when parked), each card's creature's [group, frame], the creature dialog's
    picture's [group, frame] while it shows (None else), once closed the hero's army
    (`slot:creature:count`) and the treasury after (seven amounts), and the dialog's corner."""
    path = RECRUIT / f"{entry['situation']}.toml"
    game, mem, _, _ = stage(path, out)
    buttons = []
    try:
        player = mem.player(mem.current_player())
        if len(player["heroes"]) != 1:
            raise ValueError(f"{entry['id']}: Red has {len(player['heroes'])} heroes, not one")
        index = player["heroes"][0]
        if camp is not None:
            recruit_camp(mem, camp)
        game.move(*CREATURE_PARK)
        game.key(ARMY_STEPS[entry["step"]], 0.5)
        h3adv.wait_for(lambda: (mem.dialog() or {}).get("vtable") in (RECRUIT_QUESTION,
                                                                     h3mem.RECRUIT_DIALOG),
                       lambda: f"{entry['id']}: the hire question ({mem.dialog()})", limit=15.0)
        if mem.dialog()["vtable"] == RECRUIT_QUESTION:
            time.sleep(0.5)
            game.key("Return", 0.5)
        h3adv.wait_for(lambda: (mem.dialog() or {}).get("vtable") == h3mem.RECRUIT_DIALOG,
                       lambda: f"{entry['id']}: the recruit dialog ({mem.dialog()})", limit=15.0)
        time.sleep(0.5)
        game.clock("freeze")
        creature_settle(game)
        window = mem.dialog()
        box = window["box"]
        corner = box[:2]
        pointer, picture = None, None
        for step in entry.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb in ("hover", "click", "press", "move", "rpress"):
                pointer = recruit_point(mem, corner, arg)
                game.move(*pointer)
                time.sleep(0.2)
                if verb == "click":
                    h3drive.run("xdotool", "click", "1")
                elif verb in ("press", "rpress"):
                    button = "1" if verb == "press" else "3"
                    h3drive.run("xdotool", "mousedown", button)
                    buttons.append(button)
            elif verb in ("release", "rrelease"):
                button = "1" if verb == "release" else "3"
                h3drive.run("xdotool", "mouseup", button)
                buttons.remove(button)
            elif verb == "type":
                for c in arg:
                    game.key(c)
            else:
                game.key(RECRUIT_KEYS[arg])
            creature_settle(game)
            # A card's creature dialog's picture while it shows.
            top = mem.dialog() or {}
            if top.get("box") == RECRUIT_TYPE_BOX:
                picture = next((i["at"] for i in mem.dialog_items()
                                if i["id"] == CREATURE_PICTURE), None)
            elif top.get("vtable") == h3mem.RECRUIT_DIALOG:
                picture = None
        if not buttons and (entry.get("pointer", "park") == "park" or pointer is None):
            game.move(*CREATURE_PARK)
            pointer = None
            creature_settle(game)
        top = mem.dialog() or {}
        creatures, kind, after = [], None, None
        if entry.get("closed"):
            if top.get("vtable") in (h3mem.RECRUIT_DIALOG, RECRUIT_QUESTION):
                raise RuntimeError(f"{entry['id']}: the recruit dialog did not close ({top})")
            hero = " ".join(f"{k}:{t}:{c}" for k, (t, c) in enumerate(mem.hero(index)["slots"])
                            if t >= 0)
            treasury = " ".join(str(v) for v in
                                mem.player(mem.current_player())["resources"].values())
            after = {"hero": hero, "treasury": treasury}
        else:
            if not top:
                raise RuntimeError(f"{entry['id']}: the recruit dialog closed")
            # The cards' creatures of the dialog under what shows over it (its loop or the held
            # popup's runs no procedure of the dialog's: they stand).
            items = {i["id"]: i["at"] for i in mem.dialog_items(window)}
            for k in range(4):
                at = items.get(RECRUIT_CREATURES + k)
                if at:
                    creatures.append([mem.i32(at + CREATURE_GROUP), mem.i32(at + CREATURE_FRAME)])
            if picture is not None:
                kind = [mem.i32(picture + CREATURE_GROUP), mem.i32(picture + CREATURE_FRAME)]
        cap = game.settled()
        game.dump(out / "recruit.xwd")
        if not np.array_equal(h3drive.xwd565((out / "recruit.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
    finally:
        for button in buttons:
            h3drive.run("xdotool", "mouseup", button)
        game.stop()
    return (cap, (None if entry.get("closed") else top["box"]), pointer, creatures, kind, after,
            corner)


def recruit_ours_input(step, corner):
    """An input as h3-map-view recruit takes it: a point from the dialog's corner on the screen."""
    verb, _, spot = step.partition(":")
    if verb in ("hover", "click", "press", "move", "rpress") and "," in spot:
        x, y = (int(v) for v in spot.split(","))
        return f"{verb}:{corner[0] + x},{corner[1] + y}"
    return step


def recruit_ours(entry, corner, png, creatures, kind=None):
    """Ours of `entry` (`h3-map-view recruit`, from the engine's view) into `png`, its inputs'
    points from `corner` (the original's dialog's), each card's creature at `creatures'` [group,
    frame], the creature dialog's picture at `kind`: its boxes (the dialog's first; none once
    closed) and its lines."""
    args = [str(RECRUIT / f"{entry['situation']}.toml"), "--step", entry["step"],
            "--out", str(png)]
    for group, frame in creatures:
        args += ["--shown", f"{group},{frame}"]
    if kind is not None:
        args += ["--type-shown", f"{kind[0]},{kind[1]}"]
    for step in entry.get("inputs", []):
        args += ["--input", recruit_ours_input(step, corner)]
    held = sum(1 if s.split(":")[0] in ("press", "rpress") else -1 if s in ("release", "rrelease")
               else 0 for s in entry.get("inputs", []))
    if entry.get("pointer", "park") == "park" and not held and not entry.get("closed"):
        args += ["--input", f"hover:{CREATURE_PARK[0]},{CREATURE_PARK[1]}"]
    done = run(MAP_VIEW, "recruit", *args)
    boxes = [[int(v) for v in line.split()[1:]] for line in done.splitlines()
             if line.startswith("box ")]
    return boxes, [line for line in done.splitlines() if not line.startswith("box ")]


def recruit_camp_of(entry, out):
    """The Refugee Camp's creature and count the engine drew for `entry` (ours' first card, E24
    M6 T2b: `card 0 <number> <count>`), None for an entry without `camp`."""
    if not entry.get("camp"):
        return None
    _, lines = recruit_ours({**entry, "inputs": []}, [143, 16], out / "camp.png", [])
    card = next((line.split() for line in lines if line.startswith("card 0 ")), None)
    if card is None:
        raise RuntimeError(f"{entry['id']}: ours drew no card")
    return [int(card[2]), int(card[3])]


def recruit_lines_digest(lines):
    """The digest of ours once closed (E24 M6 T2b): its army and treasury lines, in order."""
    text = "\n".join(line for line in lines if line.startswith(("army ", "treasury ")))
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def recruit_digest(screen, boxes, lines, pointer):
    """The digest of ours: the pixels inside `boxes` in order (the cursor's square masked), or its
    army and treasury lines once closed."""
    if not boxes:
        return recruit_lines_digest(lines)
    return creature_digest(split_masked(screen, pointer), boxes)


def recruit_drawn_digests():
    path = RECRUIT / "drawn.txt"
    if not path.exists():
        return {}
    digests = {}
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            ident, digest, corner, pointer, creatures, *kind = line.split()
            digests[ident] = (digest, [int(v) for v in corner.split(",")],
                              None if pointer == "-" else [int(v) for v in pointer.split(",")],
                              [] if creatures == "-" else
                              [[int(v) for v in c.split(",")] for c in creatures.split(";")],
                              [int(v) for v in kind[0].split(",")] if kind else None)
    return digests


def write_recruit_digests(digests):
    lines = ["# Ours of each recruit dialog recorded (h3map.py recruit --record): the digest of the",
             "# pixels inside its boxes (the cursor's square at a kept pointer masked) or, once",
             "# closed, of its army and treasury lines; the original's dialog corner the inputs'",
             "# points are from, the pointer kept (`-`: parked), each card's creature's group and",
             "# frame as the original showed it and a card's creature dialog's picture's, if it",
             "# shows. `<id> <sha256, 16 digits> <x>,<y> <x>,<y>|- <g>,<f>;...|- [<g>,<f>]`."]
    for ident, (digest, corner, pointer, creatures, kind) in sorted(digests.items()):
        kept = "-" if pointer is None else f"{pointer[0]},{pointer[1]}"
        cards = ";".join(f"{g},{f}" for g, f in creatures) or "-"
        shown = "" if kind is None else f" {kind[0]},{kind[1]}"
        lines.append(f"{ident} {digest} {corner[0]},{corner[1]} {kept} {cards}{shown}")
    (RECRUIT / "drawn.txt").write_text("\n".join(lines) + "\n")


def recruit_drawn_one(e, kept, out):
    """Ours of entry `e` against its kept digest: `same` or `CHANGED`."""
    boxes, lines = recruit_ours(e, kept[1], out / "ours.png", kept[3], kept[4])
    if bool(e.get("closed")) != (not boxes):
        return "CHANGED", None
    ours = h3cap.png565(out / "ours.png")
    digest = recruit_digest(ours, boxes, lines, kept[2])
    return ("same" if digest == kept[0] else "CHANGED"), digest


def drawn_recruit(base, record):
    """`drawn` over the recruit dialog's recordings (E24 M6 T2a): each drawn by ours with the
    original's corner and creatures drawn.txt keeps, its digest against the one kept (`same`,
    `CHANGED`, or not recorded); with `record` the digests written again. Returns the count not
    the same and the count not drawn."""
    digests = recruit_drawn_digests()
    failed = broken = 0
    for e in recruit_entries():
        kept = digests.get(e["id"])
        if kept is None:
            print(f"recruit {e['id']}: not recorded (`recruit --only {e['id']} --record`)",
                  flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            verdict, digest = recruit_drawn_one(e, kept, out)
        except (RuntimeError, OSError) as err:
            print(f"recruit {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        failed += verdict != "same"
        print(f"recruit {e['id']}: {verdict}", flush=True)
        if digest is not None:
            digests[e["id"]] = (digest, kept[1], kept[2], kept[3], kept[4])
    if record and not broken:
        write_recruit_digests(digests)
    return failed, broken


def run_recruit(rest):
    """`recruit` (E24 M6 T2a): every recording of clients/map/recruit/set.toml (or one) shown in
    the original and drawn by ours; open, the boxes the same and the differing pixels inside
    against the entry's `differing`; with `--record` ours' digests written (drawn.txt). Since
    T2b a window over the dialog compared inside its box too, an entry `closed` compared by the
    hero's army and the treasury after, and an entry's `camp` the engine's Refugee Camp written
    into the original's game first. With `--drawn` ours alone against drawn.txt (no Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_RECRUIT
    drawn_only, record = "--drawn" in rest, "--record" in rest
    digests = recruit_drawn_digests()
    failed = 0
    for e in recruit_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept = digests.get(e["id"])
                if kept is None:
                    print(f"{e['id']}: not recorded (`recruit --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                verdict, _ = recruit_drawn_one(e, kept, out)
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            camp = recruit_camp_of(e, out)
            for attempt in (1, 2):
                try:
                    cap, top, pointer, creatures, kind, after, corner = recruit_capture(
                        e, out, camp)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            boxes, lines = recruit_ours(e, corner, out / "ours.png", creatures, kind)
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        np.save(out / "cap.npy", cap)
        if e.get("closed"):
            hero, treasury = army_line(lines, "army hero"), army_line(lines, "treasury")
            same = not boxes and hero == after["hero"] and treasury == after["treasury"]
            print(f"{e['id']}: the hero's {after['hero']!r} (ours {hero!r}), the treasury "
                  f"{after['treasury']!r} (ours {treasury!r}), {lines}", flush=True)
            verdict = "ok" if same else "CHANGED"
            failed += verdict != "ok"
            print(f"{e['id']}: {verdict}", flush=True)
            if record and same:
                digests[e["id"]] = (recruit_lines_digest(lines), corner, None, [], None)
            continue
        ours = h3cap.png565(out / "ours.png")
        mine, theirs = split_masked(ours, pointer), split_masked(cap, pointer)
        inside = np.zeros(cap.shape, dtype=bool)
        for x, y, w, h in boxes:
            inside[y:y + h, x:x + w] = True
        differ = (theirs != mine) & inside
        n = int(differ.sum())
        same = bool(boxes) and boxes[0][:2] == corner and boxes[-1] == top
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        print(f"{e['id']}: {n} differing{where}, top box {top}"
              f"{'' if same else f' (ours {boxes})'}, creatures {creatures}, kind {kind}, "
              f"{lines}", flush=True)
        recorded = e.get("differing")
        verdict = "new" if recorded is None else "ok" if n == recorded and same else "CHANGED"
        failed += verdict != "ok"
        print(f"{e['id']}: {verdict}", flush=True)
        if record and same:
            digests[e["id"]] = (recruit_digest(ours, boxes, lines, pointer), corner,
                                pointer and list(pointer), creatures, kind)
    if record:
        write_recruit_digests(digests)
    return 1 if failed else 0


# The map's University (E24 M6 T6b, `map-client-sub1`; docs/epics/E24-design-m6.md §6.32; the
# runbook's "The University"): its recordings' list and situations, the digests of ours, the
# captures' folder (local).
UNIVERSITY = CLIENTS / "map/university"
OUT_UNIVERSITY = CLIENTS / "out/university"
# Its items by the inputs' names (h3-map-view university's): OK, Buy, Cancel, gold's picture, the
# purchase's icon, the background, the OK of a box over it; a slot's icon by `icon:<i>`.
UNIVERSITY_ITEMS = {"ok": 116, "buy": 124, "cancel": 125, "gold": 122, "chosen": 119,
                    "background": 100, "box": 30722}
UNIVERSITY_ICONS = 104
UNIVERSITY_KEYS = {"enter": "Return", "escape": "Escape"}
UNIVERSITY_VERBS = ("hover", "click", "press", "rpress", "release", "rrelease", "key")
UNIVERSITY_KEY_NAMES = {"id", "situation", "step", "inputs", "pointer", "differing", "closed",
                        "why"}
# The University's class (its object's, `university_skills` read through its entrance).
UNIVERSITY_CLASS = 104


def university_entries(only=None):
    """The recordings of clients/map/university/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((UNIVERSITY / "set.toml").read_text())["dialog"]
    for e in entries:
        extra = set(e) - UNIVERSITY_KEY_NAMES
        if extra or e["step"] not in ARMY_STEPS:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, or no such step")
        for step in e.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb not in UNIVERSITY_VERBS or (verb in ("release", "rrelease")) != (
                    step in ("release", "rrelease")) or (
                    verb == "key" and arg not in UNIVERSITY_KEYS):
                raise ValueError(f"{e['id']}: `{step}` is no input")
        if e.get("pointer", "park") not in ("park", "keep"):
            raise ValueError(f"{e['id']}: `pointer` is park or keep")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no University `{only}` in clients/map/university/set.toml")
    return entries


def university_point(mem, corner, spot):
    """The screen's point of an input's `spot` in the original's University at `corner`: an item's
    centre by name (the topmost box's: `box` a box's OK over the dialog), a slot's icon by
    `icon:<i>`, or `x,y` from the dialog's corner."""
    if spot in UNIVERSITY_ITEMS:
        return h3adv.item_centre(mem, UNIVERSITY_ITEMS[spot])
    if spot.startswith("icon:"):
        return h3adv.item_centre(mem, UNIVERSITY_ICONS + 3 * int(spot[5:]))
    x, y = (int(v) for v in spot.split(","))
    return corner[0] + x, corner[1] + y


def university_write(mem, skills):
    """The engine's four skills of the situation's one University written into the original's
    game (its own draw differs)."""
    anchors = [o["anchor"] for o in mem.objects() if o["class"] == UNIVERSITY_CLASS]
    if len(anchors) != 1:
        raise ValueError(f"{len(anchors)} Universities, not one")
    mem.write_university(*anchors[0], skills=skills)


def university_capture(entry, out, skills):
    """One recording (E24 M6 T6b): the situation staged, the engine's four `skills` written into
    the original's University, Red's one hero stepped by the arrow key onto its entrance, the
    clock frozen once the dialog shows (its vtable 0x643BD8), the pointer parked; each input given
    and the frozen clock stepped after it. Returns the screen (dumped, `university.xwd`), the
    topmost box (None once closed), the pointer kept over it (None when parked), once closed the
    hero's skills (`<number>:<level>` in its list's order) and the treasury after, and the
    dialog's corner."""
    game, mem, _, _ = stage(UNIVERSITY / f"{entry['situation']}.toml", out)
    buttons = []
    try:
        player = mem.player(mem.current_player())
        if len(player["heroes"]) != 1:
            raise ValueError(f"{entry['id']}: Red has {len(player['heroes'])} heroes, not one")
        index = player["heroes"][0]
        university_write(mem, skills)
        game.move(*CREATURE_PARK)
        game.key(ARMY_STEPS[entry["step"]], 0.5)
        h3adv.wait_for(lambda: (mem.dialog() or {}).get("vtable") == h3mem.UNIVERSITY_DIALOG,
                       lambda: f"{entry['id']}: the University ({mem.dialog()})", limit=15.0)
        time.sleep(0.5)
        game.clock("freeze")
        creature_settle(game)
        corner = mem.dialog()["box"][:2]
        pointer = None
        for step in entry.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb in ("hover", "click", "press", "rpress"):
                pointer = university_point(mem, corner, arg)
                game.move(*pointer)
                time.sleep(0.2)
                if verb == "click":
                    h3drive.run("xdotool", "click", "1")
                elif verb in ("press", "rpress"):
                    button = "1" if verb == "press" else "3"
                    h3drive.run("xdotool", "mousedown", button)
                    buttons.append(button)
            elif verb in ("release", "rrelease"):
                button = "1" if verb == "release" else "3"
                h3drive.run("xdotool", "mouseup", button)
                buttons.remove(button)
            else:
                game.key(MARKET_KEYS[arg])
            creature_settle(game)
        if not buttons and (entry.get("pointer", "park") == "park" or pointer is None):
            game.move(*CREATURE_PARK)
            pointer = None
            creature_settle(game)
        top = mem.dialog() or {}
        after = None
        if entry.get("closed"):
            if top.get("vtable") == h3mem.UNIVERSITY_DIALOG:
                raise RuntimeError(f"{entry['id']}: the University did not close ({top})")
            hero = mem.hero(index)
            skills_after = " ".join(f"{h3mem.SKILLS.index(name)}:{level}"
                                    for name, level in hero["skill_order"])
            treasury = " ".join(str(v) for v in
                                mem.player(mem.current_player())["resources"].values())
            after = {"skills": skills_after, "treasury": treasury}
        elif not top:
            raise RuntimeError(f"{entry['id']}: the University closed")
        cap = game.settled()
        game.dump(out / "university.xwd")
        if not np.array_equal(h3drive.xwd565((out / "university.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
    finally:
        for button in buttons:
            h3drive.run("xdotool", "mouseup", button)
        game.stop()
    return cap, (None if entry.get("closed") else top["box"]), pointer, after, corner


def university_ours(entry, corner, png):
    """Ours of `entry` (`h3-map-view university`, from the engine's view) into `png`, its inputs'
    points from `corner` (the original's dialog's): its boxes (none once closed) and its lines."""
    args = [str(UNIVERSITY / f"{entry['situation']}.toml"), "--step", entry["step"],
            "--out", str(png)]
    for step in entry.get("inputs", []):
        args += ["--input", recruit_ours_input(step, corner)]
    held = sum(1 if s.split(":")[0] in ("press", "rpress") else -1 if s in ("release", "rrelease")
               else 0 for s in entry.get("inputs", []))
    if entry.get("pointer", "park") == "park" and not held and not entry.get("closed"):
        args += ["--input", f"hover:{CREATURE_PARK[0]},{CREATURE_PARK[1]}"]
    done = run(MAP_VIEW, "university", *args)
    boxes = [[int(v) for v in line.split()[1:]] for line in done.splitlines()
             if line.startswith("box ")]
    return boxes, [line for line in done.splitlines() if not line.startswith("box ")]


def university_skills(entry, out):
    """The engine's four skills of `entry`'s University (ours' first line, `university <n> ...`)."""
    _, lines = university_ours({**entry, "inputs": [], "closed": True}, [167, 106],
                               out / "skills.png")
    line = next((line.split() for line in lines if line.startswith("university ")), None)
    if line is None or len(line) != 5:
        raise RuntimeError(f"{entry['id']}: ours drew no University ({lines})")
    return [int(v) for v in line[1:]]


def university_lines_digest(lines):
    """The digest of ours once closed: its skills and treasury lines, in order."""
    text = "\n".join(line for line in lines if line.startswith(("skills ", "treasury ")))
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def university_digest(screen, boxes, lines, pointer):
    """The digest of ours: the pixels inside `boxes` in order (the cursor's square masked), or its
    skills and treasury lines once closed."""
    if not boxes:
        return university_lines_digest(lines)
    return creature_digest(split_masked(screen, pointer), boxes)


def university_drawn_digests():
    path = UNIVERSITY / "drawn.txt"
    if not path.exists():
        return {}
    digests = {}
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            ident, digest, corner, pointer = line.split()
            digests[ident] = (digest, [int(v) for v in corner.split(",")],
                              None if pointer == "-" else [int(v) for v in pointer.split(",")])
    return digests


def write_university_digests(digests):
    lines = ["# Ours of each University recorded (h3map.py university --record): the digest of the",
             "# pixels inside its boxes (the cursor's square at a kept pointer masked) or, once",
             "# closed, of its skills and treasury lines; the original's dialog corner the inputs'",
             "# points are from and the pointer kept (`-`: parked).",
             "# `<id> <sha256, 16 digits> <x>,<y> <x>,<y>|-`."]
    for ident, (digest, corner, pointer) in sorted(digests.items()):
        kept = "-" if pointer is None else f"{pointer[0]},{pointer[1]}"
        lines.append(f"{ident} {digest} {corner[0]},{corner[1]} {kept}")
    (UNIVERSITY / "drawn.txt").write_text("\n".join(lines) + "\n")


def university_drawn_one(e, kept, out):
    """Ours of entry `e` against its kept digest: `same` or `CHANGED`."""
    boxes, lines = university_ours(e, kept[1], out / "ours.png")
    if bool(e.get("closed")) != (not boxes):
        return "CHANGED", None
    ours = h3cap.png565(out / "ours.png")
    digest = university_digest(ours, boxes, lines, kept[2])
    return ("same" if digest == kept[0] else "CHANGED"), digest


def drawn_university(base, record):
    """`drawn` over the University's recordings (E24 M6 T6b): each drawn by ours with the
    original's corner drawn.txt keeps, its digest against the one kept; with `record` the
    digests written again. Returns the count not the same and the count not drawn."""
    digests = university_drawn_digests()
    failed = broken = 0
    for e in university_entries():
        kept = digests.get(e["id"])
        if kept is None:
            print(f"university {e['id']}: not recorded (`university --only {e['id']} --record`)",
                  flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            verdict, digest = university_drawn_one(e, kept, out)
        except (RuntimeError, OSError) as err:
            print(f"university {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        failed += verdict != "same"
        print(f"university {e['id']}: {verdict}", flush=True)
        if digest is not None:
            digests[e["id"]] = (digest, kept[1], kept[2])
    if record and not broken:
        write_university_digests(digests)
    return failed, broken


def run_university(rest):
    """`university` (E24 M6 T6b): every recording of clients/map/university/set.toml (or one)
    shown in the original (the engine's four skills written into its University first) and drawn
    by ours: open, the boxes the same and the differing pixels inside against the entry's
    `differing`; closed, the hero's skills and the treasury after. With `--record` ours' digests
    written (drawn.txt); with `--drawn` ours alone against drawn.txt (no Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_UNIVERSITY
    drawn_only, record = "--drawn" in rest, "--record" in rest
    digests = university_drawn_digests()
    failed = 0
    for e in university_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept = digests.get(e["id"])
                if kept is None:
                    print(f"{e['id']}: not recorded (`university --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                verdict, _ = university_drawn_one(e, kept, out)
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            skills = university_skills(e, out)
            for attempt in (1, 2):
                try:
                    cap, top, pointer, after, corner = university_capture(e, out, skills)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            boxes, lines = university_ours(e, corner, out / "ours.png")
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        np.save(out / "cap.npy", cap)
        if e.get("closed"):
            skills_after = army_line(lines, "skills hero")
            treasury = army_line(lines, "treasury")
            same = (not boxes and skills_after == after["skills"]
                    and treasury == after["treasury"])
            print(f"{e['id']}: the hero's skills {after['skills']!r} (ours {skills_after!r}), "
                  f"the treasury {after['treasury']!r} (ours {treasury!r}), {lines}", flush=True)
            verdict = "ok" if same else "CHANGED"
            failed += verdict != "ok"
            print(f"{e['id']}: {verdict}", flush=True)
            if record and same:
                digests[e["id"]] = (university_lines_digest(lines), corner, None)
            continue
        ours = h3cap.png565(out / "ours.png")
        mine, theirs = split_masked(ours, pointer), split_masked(cap, pointer)
        inside = np.zeros(cap.shape, dtype=bool)
        for x, y, w, h in boxes:
            inside[y:y + h, x:x + w] = True
        differ = (theirs != mine) & inside
        n = int(differ.sum())
        same = bool(boxes) and boxes[0][:2] == corner and boxes[-1] == top
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        print(f"{e['id']}: {n} differing{where}, top box {top}"
              f"{'' if same else f' (ours {boxes})'}, {lines}", flush=True)
        recorded = e.get("differing")
        verdict = "new" if recorded is None else "ok" if n == recorded and same else "CHANGED"
        failed += verdict != "ok"
        print(f"{e['id']}: {verdict}", flush=True)
        if record and same:
            digests[e["id"]] = (university_digest(ours, boxes, lines, pointer), corner,
                                pointer and list(pointer))
    if record:
        write_university_digests(digests)
    return 1 if failed else 0

# The market window of a map Trading Post (E24 M6 T6d1, `map-client-sub1`; docs/epics/
# E24-design-m6.md §6.37; the runbook's "The market"), since E24 M6 T6d2 a Freelancer's Guild's
# (§6.38), since E24 M6 T6d3a a Black Market's (§6.39), since E24 M6 T6d3b a town's screen 3
# (§6.40, `town`: the town's Marketplace, then its screens 2 and 3): its recordings' list and
# situations, the digests of ours, the captures' folder (local).
MARKET = CLIENTS / "map/market"
OUT_MARKET = CLIENTS / "out/market"
# Its items by the inputs' names (h3-map-view market's): Trade, Max, OK, the screens' buttons, the
# background; `give:<r>` the left panel's frame of resource r, `take:<r>` screens 0's and 4's
# right one's (screen 2's entry k's, T6d3a), `player:<k>` screen 1's recipient k, `slot:<k>`
# screen 4's slot k (T6d2), `place:<p>` screen 3's place p's frame (T6d3b); `bar-left` and
# `bar-right` the bar's arrows; screen 3's backpack's arrows (T6d3b).
MARKET_ITEMS_BY_NAME = {"trade": 5, "max": 7, "ok": 0x7802, "resources": 16, "transfer": 17,
                        "to-artifacts": 18, "to-sale": 19, "backpack-left": 130,
                        "backpack-right": 131, "background": 0}
MARKET_INDEXED = {"give": 28, "take": 63, "player": 70, "slot": 139, "place": 107}
MARKET_KEY_NAMES = {"id", "situation", "step", "town", "inputs", "pointer", "differing",
                    "closed", "told", "why"}
# Its keys (T6d3b: Left and Right screen 3's arrows' hotkeys).
MARKET_KEYS = {**UNIVERSITY_KEYS, "left": "Left", "right": "Right"}
# The town's Marketplace (its building id, the town screen's item), screen 0's button to screen
# 2 and screen 2's to screen 3 (T6d3b: screen 3 is reached through screen 2 alone).
MARKET_PLACE, MARKET_TO_SCREENS = 14, ((18, 2), (19, 3))


def market_entries(only=None):
    """The recordings of clients/map/market/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((MARKET / "set.toml").read_text())["window"]
    for e in entries:
        extra = set(e) - MARKET_KEY_NAMES
        opened = e.get("step") in ARMY_STEPS if "town" not in e else (
            "step" not in e and len(e["town"]) == 2)
        if extra or not opened:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, or no such step or town")
        for step in e.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb not in UNIVERSITY_VERBS or (verb in ("release", "rrelease")) != (
                    step in ("release", "rrelease")) or (
                    verb == "key" and arg not in MARKET_KEYS):
                raise ValueError(f"{e['id']}: `{step}` is no input")
        if e.get("told") and e.get("closed"):
            raise ValueError(f"{e['id']}: a box over a closed window")
        if e.get("pointer", "park") not in ("park", "keep"):
            raise ValueError(f"{e['id']}: `pointer` is park or keep")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no market `{only}` in clients/map/market/set.toml")
    return entries


def market_point(mem, corner, spot):
    """The screen's point of an input's `spot` in the original's market window at `corner`: an
    item's centre by name, a panel's, a recipient's or a slot's frame by `give:<r>`, `take:<r>`,
    `player:<k>`, `slot:<k>`, the bar's arrows (`bar-left`, `bar-right`: 8 in from its ends), or
    `x,y` from the window's corner."""
    if spot in MARKET_ITEMS_BY_NAME:
        return h3adv.item_centre(mem, MARKET_ITEMS_BY_NAME[spot])
    name, _, index = spot.partition(":")
    if name in MARKET_INDEXED and index.isdigit():
        return h3adv.item_centre(mem, MARKET_INDEXED[name] + int(index))
    if spot in ("bar-left", "bar-right"):
        x, y, width, height = next(i["box"] for i in mem.dialog_items()
                                   if i["id"] == h3mem.MARKET_SLIDER)
        return (x + width - 8 if spot == "bar-right" else x + 8), y + height // 2
    x, y = (int(v) for v in spot.split(","))
    return corner[0] + x, corner[1] + y


def market_treasuries(mem, colours):
    """Each of `colours`' treasuries in the original's game, `<seven amounts>` by colour."""
    return {c: " ".join(str(v) for v in mem.player(c)["resources"].values()) for c in colours}


def market_army(mem, hero):
    """The original's hero `hero`'s army (its record's index) as ours' `army` line writes it:
    seven `<creature>x<count>` or `-` (E24 M6 T6d2)."""
    slots = mem.hero(hero)["slots"]
    return " ".join("-" if t < 0 else f"{t}x{c}" for t, c in slots)


def market_artifacts(mem, hero):
    """The original's hero `hero`'s artifacts (its record's index) as ours' `artifacts` line
    writes them (E24 M6 T6d3a): the worn ones' ids in ascending order, then the backpack's in its
    order, each comma-separated or `-`."""
    record = mem.hero(hero)
    worn, backpack = sorted(record["positions"].values()), record["backpack"]
    listed = [",".join(str(a) for a in ids) if ids else "-" for ids in (worn, backpack)]
    return " ".join(listed)


def market_stock(lines):
    """Ours' Black Market's seven as it opened (`stock` and seven ids, -1 sold), None without
    one (E24 M6 T6d3a)."""
    for line in lines:
        parts = line.split()
        if parts[:1] == ["stock"] and len(parts) == 8:
            return [int(v) for v in parts[1:]]
    return None


def market_town_open(game, mem, entry):
    """A town's market opened (E24 M6 T6d3b): the town anchored at `town` (Red's) selected and
    opened at the frozen clock as a fort's still opens it (`town_open`), its Marketplace clicked
    (screen 0, `town_marketplace_trade` 0x5E9FE0), then screen 0's button 18 and screen 2's 19
    (screen 3), each screen waited for."""
    x, y = entry["town"]
    town = mem.town_at(x - 2, y, 0)
    if town is None or town["owner"] != mem.current_player():
        raise ValueError(f"{entry['id']}: no town of Red's anchored at {entry['town']}")
    h3adv.select_town(game, mem, town["index"])
    game.clock("step 100")
    town_open(game, mem, town["index"])
    h3adv.open_building(game, mem, MARKET_PLACE, "market")
    for button, screen in ((None, 0), *MARKET_TO_SCREENS):
        if button is not None:
            game.click(*h3adv.item_centre(mem, button), 0.3)
        h3adv.wait_for(lambda s=screen: (mem.market() or {}).get("shown") == s,
                       lambda s=screen: f"{entry['id']}: the market's screen {s} "
                                        f"({mem.market() and mem.market()['shown']})", limit=15.0)


def market_capture(entry, out, colours, stock=None):
    """One recording (E24 M6 T6d1): the situation staged, Red's one hero stepped by the arrow key
    onto the market, the clock frozen once its window shows (its first screen's dialog), the
    pointer parked; each input given and the frozen clock stepped after it. Returns the screen
    (dumped, `market.xwd`), the topmost box (None once closed: a right press's held dialog's
    while it is held, T6d2), the pointer kept over it (None when parked), `colours`' treasuries
    before the inputs and once closed after them (with the hero's army after, `army`, at a window
    of screen 4; its artifacts after, `artifacts`, at a window of screen 2 or 3), and the window's
    corner. With `stock` (E24 M6 T6d3a: ours' draw) the map's one Black Market's seven are
    written before the step. With `town` (E24 M6 T6d3b) the town's market opened instead of the
    step (`market_town_open`: screen 3); with `told` the topmost box an OK box over it."""
    game, mem, _, _ = stage(MARKET / f"{entry['situation']}.toml", out)
    buttons = []
    try:
        player = mem.player(mem.current_player())
        if len(player["heroes"]) != 1:
            raise ValueError(f"{entry['id']}: Red has {len(player['heroes'])} heroes, not one")
        if stock is not None and "town" not in entry:
            if mem.black_market_count() != 1:
                raise ValueError(f"{entry['id']}: {mem.black_market_count()} Black Markets")
            mem.write_black_market(0, stock)
        game.move(*CREATURE_PARK)
        if "town" in entry:
            market_town_open(game, mem, entry)
        else:
            game.key(ARMY_STEPS[entry["step"]], 0.5)
        h3adv.wait_for(lambda: (mem.market() or {}).get("shown") is not None,
                       lambda: f"{entry['id']}: the market ({mem.dialog()})", limit=15.0)
        time.sleep(0.5)
        game.clock("freeze")
        creature_settle(game)
        corner = mem.dialog()["box"][:2]
        opened = mem.market()
        before = market_treasuries(mem, colours)
        pointer = None
        for step in entry.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb in ("hover", "click", "press", "rpress"):
                pointer = market_point(mem, corner, arg)
                game.move(*pointer)
                time.sleep(0.2)
                if verb == "click":
                    h3drive.run("xdotool", "click", "1")
                elif verb in ("press", "rpress"):
                    button = "1" if verb == "press" else "3"
                    h3drive.run("xdotool", "mousedown", button)
                    buttons.append(button)
            elif verb in ("release", "rrelease"):
                button = "1" if verb == "release" else "3"
                h3drive.run("xdotool", "mouseup", button)
                buttons.remove(button)
            else:
                game.key(MARKET_KEYS[arg])
            creature_settle(game)
        if not buttons and (entry.get("pointer", "park") == "park" or pointer is None):
            game.move(*CREATURE_PARK)
            pointer = None
            creature_settle(game)
        top = mem.dialog() or {}
        after = None
        if entry.get("closed"):
            if mem.market() is not None:
                raise RuntimeError(f"{entry['id']}: the market did not close ({top})")
            after = market_treasuries(mem, colours)
            if opened["shown"] == 4:
                after["army"] = market_army(mem, opened["hero"])
            if opened["shown"] in (2, 3):
                after["artifacts"] = market_artifacts(mem, opened["hero"])
        elif mem.market() is None and "3" not in buttons and not entry.get("told"):
            # A right press's held dialog is the topmost while it is held (T6d2), screen 3's OK
            # box while it shows (T6d3b).
            raise RuntimeError(f"{entry['id']}: the market closed")
        cap = game.settled()
        game.dump(out / "market.xwd")
        if not np.array_equal(h3drive.xwd565((out / "market.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
    finally:
        for button in buttons:
            h3drive.run("xdotool", "mouseup", button)
        game.stop()
    return cap, (None if entry.get("closed") else top["box"]), pointer, (before, after), corner


def market_ours(entry, corner, png):
    """Ours of `entry` (`h3-map-view market`, from the engine's view) into `png`, its inputs'
    points from `corner` (the original's window's): its boxes (none once closed) and its lines."""
    args = [str(MARKET / f"{entry['situation']}.toml"), "--out", str(png)]
    if "town" in entry:
        # The town's market opens on screen 0; screen 3 through screen 2 (T6d3b).
        args += ["--town", ",".join(str(v) for v in entry["town"]),
                 "--input", "click:to-artifacts", "--input", "click:to-sale"]
    else:
        args += ["--step", entry["step"]]
    for step in entry.get("inputs", []):
        args += ["--input", recruit_ours_input(step, corner)]
    held = sum(1 if s.split(":")[0] in ("press", "rpress") else -1 if s in ("release", "rrelease")
               else 0 for s in entry.get("inputs", []))
    if entry.get("pointer", "park") == "park" and not held and not entry.get("closed"):
        args += ["--input", f"hover:{CREATURE_PARK[0]},{CREATURE_PARK[1]}"]
    done = run(MAP_VIEW, "market", *args)
    boxes = [[int(v) for v in line.split()[1:]] for line in done.splitlines()
             if line.startswith("box ")]
    return boxes, [line for line in done.splitlines() if not line.startswith("box ")]


def market_lines(lines, word):
    """Ours' treasuries of `word` (`before` or `treasury`): `<seven amounts>` by colour; with
    `treasury` and an `army` line (T6d2), the hero's army after as `army`, with an `artifacts`
    line (T6d3a) its artifacts after as `artifacts`."""
    found = {}
    for line in lines:
        parts = line.split()
        if parts[:1] == [word] and len(parts) == 9:
            found[int(parts[1])] = " ".join(parts[2:])
        if word == "treasury" and parts[:1] in (["army"], ["artifacts"]):
            found[parts[0]] = " ".join(parts[1:])
    return found


def market_delta(before, after):
    """`after` less `before`, each `<seven amounts>` by colour, as lists (the army and the
    artifacts left out)."""
    return {c: [int(a) - int(b) for a, b in zip(after[c].split(), before[c].split())]
            for c in after if c not in ("army", "artifacts")}


def market_lines_digest(lines):
    """The digest of ours once closed: its before, treasury and (T6d2) army lines, in order;
    since T6d3a its stock and artifacts lines too."""
    text = "\n".join(line for line in lines
                     if line.startswith(("before ", "treasury ", "army ", "stock ",
                                         "artifacts ")))
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def market_digest(screen, boxes, lines, pointer):
    """The digest of ours: the pixels inside `boxes` in order (the cursor's square masked), or its
    treasuries once closed."""
    if not boxes:
        return market_lines_digest(lines)
    return creature_digest(split_masked(screen, pointer), boxes)


def market_drawn_digests():
    path = MARKET / "drawn.txt"
    if not path.exists():
        return {}
    digests = {}
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            ident, digest, corner, pointer = line.split()
            digests[ident] = (digest, [int(v) for v in corner.split(",")],
                              None if pointer == "-" else [int(v) for v in pointer.split(",")])
    return digests


def write_market_digests(digests):
    lines = ["# Ours of each market window recorded (h3map.py market --record): the digest of the",
             "# pixels inside its box (the cursor's square at a kept pointer masked) or, once",
             "# closed, of its treasuries' lines; the original's window corner the inputs' points",
             "# are from and the pointer kept (`-`: parked).",
             "# `<id> <sha256, 16 digits> <x>,<y> <x>,<y>|-`."]
    for ident, (digest, corner, pointer) in sorted(digests.items()):
        kept = "-" if pointer is None else f"{pointer[0]},{pointer[1]}"
        lines.append(f"{ident} {digest} {corner[0]},{corner[1]} {kept}")
    (MARKET / "drawn.txt").write_text("\n".join(lines) + "\n")


def market_drawn_one(e, kept, out):
    """Ours of entry `e` against its kept digest: `same` or `CHANGED`."""
    boxes, lines = market_ours(e, kept[1], out / "ours.png")
    if bool(e.get("closed")) != (not boxes):
        return "CHANGED", None
    ours = h3cap.png565(out / "ours.png")
    digest = market_digest(ours, boxes, lines, kept[2])
    return ("same" if digest == kept[0] else "CHANGED"), digest


def drawn_market(base, record):
    """`drawn` over the market's recordings (E24 M6 T6d1): each drawn by ours with the original's
    corner drawn.txt keeps, its digest against the one kept; with `record` the digests written
    again. Returns the count not the same and the count not drawn."""
    digests = market_drawn_digests()
    failed = broken = 0
    for e in market_entries():
        kept = digests.get(e["id"])
        if kept is None:
            print(f"market {e['id']}: not recorded (`market --only {e['id']} --record`)",
                  flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            verdict, digest = market_drawn_one(e, kept, out)
        except (RuntimeError, OSError) as err:
            print(f"market {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        failed += verdict != "same"
        print(f"market {e['id']}: {verdict}", flush=True)
        if digest is not None:
            digests[e["id"]] = (digest, kept[1], kept[2])
    if record and not broken:
        write_market_digests(digests)
    return failed, broken


def market_closed(e, lines, before, after):
    """A closing recording's verdict: Red's treasury after the same as ours, each other colour's
    change the same as ours (a computer's start is the difficulty's, the original's and ours
    alike or not: the change is the market's); since T6d2 the hero's army after the same as ours
    at a window of screen 4, since T6d3a its artifacts after at a window of screen 2."""
    ours_before, ours_after = market_lines(lines, "before"), market_lines(lines, "treasury")
    same = (set(ours_after) == set(after) and ours_after.get(0) == after.get(0)
            and ours_after.get("army") == after.get("army")
            and ours_after.get("artifacts") == after.get("artifacts")
            and market_delta(ours_before, ours_after) == market_delta(before, after))
    print(f"{e['id']}: the treasuries before {before} after {after} (ours before {ours_before} "
          f"after {ours_after}), {lines}", flush=True)
    return same


def run_market(rest):
    """`market` (E24 M6 T6d1): every recording of clients/map/market/set.toml (or one) shown in
    the original and drawn by ours: open, the boxes the same and the differing pixels inside
    against the entry's `differing`; closed, Red's treasury after and every colour's change. With
    `--record` ours' digests written (drawn.txt); with `--drawn` ours alone against drawn.txt (no
    Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_MARKET
    drawn_only, record = "--drawn" in rest, "--record" in rest
    digests = market_drawn_digests()
    failed = 0
    for e in market_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept = digests.get(e["id"])
                if kept is None:
                    print(f"{e['id']}: not recorded (`market --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                verdict, _ = market_drawn_one(e, kept, out)
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            _, first = market_ours({**e, "inputs": [], "closed": True}, list(h3_market_place()),
                                   out / "colours.png")
            colours = sorted(market_lines(first, "before"))
            stock = market_stock(first)
            for attempt in (1, 2):
                try:
                    cap, top, pointer, (before, after), corner = market_capture(e, out, colours,
                                                                                 stock)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            boxes, lines = market_ours(e, corner, out / "ours.png")
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        np.save(out / "cap.npy", cap)
        if e.get("closed"):
            same = not boxes and market_closed(e, lines, before, after)
            verdict = "ok" if same else "CHANGED"
            failed += verdict != "ok"
            print(f"{e['id']}: {verdict}", flush=True)
            if record and same:
                digests[e["id"]] = (market_lines_digest(lines), corner, None)
            continue
        ours = h3cap.png565(out / "ours.png")
        mine, theirs = split_masked(ours, pointer), split_masked(cap, pointer)
        inside = np.zeros(cap.shape, dtype=bool)
        for x, y, w, h in boxes:
            inside[y:y + h, x:x + w] = True
        differ = (theirs != mine) & inside
        n = int(differ.sum())
        same = bool(boxes) and boxes[0][:2] == corner and boxes[-1] == top
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        print(f"{e['id']}: {n} differing{where}, top box {top}"
              f"{'' if same else f' (ours {boxes})'}, {lines}", flush=True)
        recorded = e.get("differing")
        verdict = "new" if recorded is None else "ok" if n == recorded and same else "CHANGED"
        failed += verdict != "ok"
        print(f"{e['id']}: {verdict}", flush=True)
        if record and same:
            digests[e["id"]] = (market_digest(ours, boxes, lines, pointer), corner,
                                pointer and list(pointer))
    if record:
        write_market_digests(digests)
    return 1 if failed else 0


def h3_market_place():
    """The market window's place (h3_ui::market::PLACE: (100, 3))."""
    return (100, 3)


# The tavern dialog of a map Tavern (E24 M6 T6c1b, `map-client-sub1`; docs/epics/E24-design-m6.md
# §6.34; the runbook's "The tavern"): its recordings' list and situations, the digests of ours,
# the captures' folder (local).
TAVERN = CLIENTS / "map/tavern"
OUT_TAVERN = CLIENTS / "out/tavern"
# Its items by the inputs' names (h3-map-view tavern's): Recruit, the Thieves' Guild, Cancel, the
# price's area, the offers' portraits, the title, the rumour, "Heroes for Hire", the description,
# the background.
TAVERN_ITEMS = {"recruit": 12, "thieves": 11, "cancel": 0x7800, "gold": 15, "offer:0": 5,
                "offer:1": 6, "title": 1, "rumour": 2, "heroes": 3, "description": 7,
                "background": 0}
TAVERN_KEYS = {"enter": "Return", "escape": "Escape", "t": "t"}
TAVERN_VERBS = ("hover", "click", "press", "rpress", "release", "rrelease", "key")
TAVERN_KEY_NAMES = {"id", "situation", "step", "inputs", "shots", "missing", "differing",
                    "closed", "why"}
# The game's rumour (game +0x4E419, 300 bytes; design-m6 §6.33), the status line's item and the
# held hero screen's vtable (`hero_screen_show` 0x4E1800's window, held from the dialog).
TAVERN_RUMOUR, TAVERN_STATUS, TAVERN_HERO_VTABLE = 0x4E419, 14, 0x63EAE8
# The frozen clock's step between two events: one millisecond, as the game's own clock runs
# (design-m6 §6.34).
TAVERN_STEP_MS = 1
# The seconds an input is given to reach the game at the frozen clock before the clock steps on.
TAVERN_INPUT_WAIT = 0.4
# The clock reads a step of the opening waits for (the sequences' 500: the step's millisecond
# done, its loading included).
TAVERN_OPEN_READS = 500
# Where the clip's first change is looked for, in milliseconds after the dialog showed (frame 1
# at the opening's 133; the dialog shows in the clip's first millisecond or its second), and the
# earliest input (after it).
TAVERN_CLIP_FIRST, TAVERN_FIRST_INPUT = (130, 136), 140


def tavern_input(text):
    """An input `<ms>:<verb>[:<spot>]` as (ms, verb, spot or key)."""
    at, _, rest = text.partition(":")
    verb, _, arg = rest.partition(":")
    return int(at), verb, arg


def tavern_entries(only=None):
    """The recordings of clients/map/tavern/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((TAVERN / "set.toml").read_text())["dialog"]
    for e in entries:
        extra = set(e) - TAVERN_KEY_NAMES
        if extra or e["step"] not in ARMY_STEPS or not e.get("shots"):
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, no such step or no shots")
        last = 0
        for step in e.get("inputs", []):
            try:
                at, verb, arg = tavern_input(step)
            except ValueError:
                raise ValueError(f"{e['id']}: `{step}` is no input") from None
            if (verb not in TAVERN_VERBS or at < max(last, TAVERN_FIRST_INPUT)
                    or (verb in ("release", "rrelease")) != (arg == "")
                    or (verb == "key" and arg not in TAVERN_KEYS)):
                raise ValueError(f"{e['id']}: `{step}` is no input (or out of order)")
            last = at
        if sorted(e["shots"]) != e["shots"] or e.get("missing", 0) not in (0, 1):
            raise ValueError(f"{e['id']}: shots out of order, or `missing` not 0 or 1")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no tavern recording `{only}` in clients/map/tavern/set.toml")
    return entries


def tavern_point(mem, spot):
    """The screen's point of an input's `spot`: an item's centre by name, or `x,y` on the
    screen."""
    if spot in TAVERN_ITEMS:
        return h3adv.item_centre(mem, TAVERN_ITEMS[spot])
    x, y = (int(v) for v in spot.split(","))
    return x, y


def tavern_offers(lines):
    """The engine's offers of ours' first lines (`offer <slot> <type> <experience> <mana>
    <slot>:<creature>:<count>...`, `offer <slot> none`): by slot, None or (type, experience,
    mana, the army's [slot, creature, count])."""
    offers = [None, None]
    for line in lines:
        words = line.split()
        if words[:1] != ["offer"] or words[2:3] == ["none"]:
            continue
        army = [[int(v) for v in s.split(":")] for s in words[5:]]
        offers[int(words[1])] = (int(words[2]), int(words[3]), int(words[4]), army)
    return offers


def tavern_write_offers(mem, offers, missing):
    """The engine's `offers` written into Red's tavern and their heroes' records (their own draw
    differs): each slot's type (-1 for none and for the entry's `missing` slot), each hero's
    experience, spell points and army."""
    base = mem.game() + h3mem.PLAYERS + h3mem.PLAYER_OFFERS
    for slot, offer in enumerate(offers):
        kind = -1 if offer is None or slot == missing else offer[0]
        mem.write_bytes(base + 4 * slot, struct.pack("<i", kind))
        if offer is None:
            continue
        kind, experience, mana, army = offer
        mem.write_experience(kind, experience)
        mem.write_mana(kind, mana)
        slots = [[-1, 0] for _ in range(7)]
        for at, creature, count in army:
            slots[at] = [creature, count]
        mem.write_army(mem.hero_record(kind) + h3mem.ARMY, slots)


def tavern_rumour(mem):
    """The original's rumour as ours takes it: `text:<row>` of RandTvrn.txt's rows, `none` for
    none; its text."""
    raw = mem.read(mem.game() + TAVERN_RUMOUR, 300).split(b"\0")[0].decode("cp1252")
    if not raw:
        return "none", raw
    rows = [r[0] if r else "" for r in h3lod.table("RANDTVRN.TXT")]
    if raw not in rows:
        raise RuntimeError(f"the rumour {raw!r} is no text rumour")
    return f"text:{rows.index(raw)}", raw


def tavern_status(mem):
    """The status line's text as the dialog holds it (item 14's; '' for none)."""
    item = next((i for i in mem.dialog_items() if i["id"] == TAVERN_STATUS), None)
    return (item or {}).get("text") or ""


def tavern_capture(entry, out, offers):
    """One recording (E24 M6 T6c1b): the situation staged, the engine's `offers` written into
    Red's tavern (the entry's `missing` slot emptied), the pointer parked and the clock frozen,
    Red's one hero stepped by the arrow key onto the Tavern's entrance one millisecond at a time
    until the dialog shows (its vtable 0x643980), the clip's first change found (the opening's 0
    its 133 ms before); then each input and shot at its millisecond after the opening, the
    frozen clock stepped there one millisecond at a time. Returns the
    rumour as ours takes it and its text, each shot's screen (dumped, `t<ms>.npy`), top box (the
    held hero screen's, else the dialog's; None once closed), status line and pointer, and the
    top dialog's vtable after the last input."""
    game, mem, _, _ = stage(TAVERN / f"{entry['situation']}.toml", out)
    shots, buttons = {}, []
    try:
        player = mem.player(mem.current_player())
        if not player["heroes"]:
            raise ValueError(f"{entry['id']}: Red has no hero")
        tavern_write_offers(mem, offers, entry.get("missing"))
        mem.write_u32(h3mem.WALK_SPEED, 4)
        game.move(*CREATURE_PARK)
        time.sleep(0.3)
        game.clock("freeze")
        key = ARMY_STEPS[entry["step"]]
        h3drive.run("xdotool", "keydown", key)
        for _ in range(3000):
            # The step's millisecond done before the test (its modal loop reading the clock: the
            # dialog's assets load first): read a step late, the opening's 0 was a millisecond
            # late (the clip a millisecond early in most of the first runs).
            game.clock("step 1", settle_reads=TAVERN_OPEN_READS)
            if (mem.dialog() or {}).get("vtable") == h3adv.TAVERN_VTABLE:
                break
        else:
            raise RuntimeError(f"{entry['id']}: no tavern dialog ({mem.dialog()})")
        h3drive.run("xdotool", "keyup", key)
        time.sleep(TAVERN_INPUT_WAIT)
        rumour = tavern_rumour(mem)

        def shot(at, cap=None):
            top = mem.dialog() or {}
            cap = game.settled() if cap is None else cap
            np.save(out / f"t{at}.npy", cap)
            box = top.get("box") if top.get("vtable") in (h3adv.TAVERN_VTABLE,
                                                         TAVERN_HERO_VTABLE) else None
            status = tavern_status(mem) if top.get("vtable") == h3adv.TAVERN_VTABLE else None
            shots[at] = (cap, box, status, list(visited))

        # The clip's first change found (frame 1 at the opening's 133): the opening's 0 is the
        # clip's start, which the dialog's showing may follow by a millisecond (the game held at
        # the step's millisecond after the clip began: the dialog read a millisecond late).
        visited, first = [], game.settled()
        dumps, now = {0: first}, 0
        clip = (slice(104, 224), slice(272, 528))
        while True:
            game.clock("step 1")
            now += 1
            if now < TAVERN_CLIP_FIRST[0]:
                continue
            dumps[now] = game.settled()
            if not np.array_equal(dumps[now][clip], first[clip]):
                break
            if now >= TAVERN_CLIP_FIRST[1]:
                raise RuntimeError(f"{entry['id']}: the clip did not change by {now} ms")
        offset = now - 133
        print(f"{entry['id']}: the clip's frame 1 at {now} ms after the dialog showed", flush=True)
        for at in entry["shots"]:
            if at + offset <= now:
                shot(at, dumps.get(max(at + offset, 0), first))
        events = sorted([(tavern_input(i)[0], 0, i) for i in entry.get("inputs", [])]
                        + [(s, 1, None) for s in entry["shots"] if s + offset > now],
                        key=lambda e: e[:2])
        pointer = None
        for at, _, step in events:
            while now < at + offset:
                d = min(at + offset - now, TAVERN_STEP_MS)
                game.clock(f"step {d}")
                now += d
            if step is None:
                shot(at)
                continue
            _, verb, arg = tavern_input(step)
            if verb in ("hover", "click", "press", "rpress"):
                pointer = tavern_point(mem, arg)
                if pointer not in visited and pointer != CREATURE_PARK:
                    visited.append(pointer)
                game.move(*pointer)
                time.sleep(0.2)
                if verb == "click":
                    h3drive.run("xdotool", "click", "1")
                elif verb in ("press", "rpress"):
                    button = "1" if verb == "press" else "3"
                    h3drive.run("xdotool", "mousedown", button)
                    buttons.append(button)
            elif verb in ("release", "rrelease"):
                button = "1" if verb == "release" else "3"
                h3drive.run("xdotool", "mouseup", button)
                buttons.remove(button)
            else:
                h3drive.run("xdotool", "key", TAVERN_KEYS[arg])
            time.sleep(TAVERN_INPUT_WAIT)
        after = (mem.dialog() or {}).get("vtable")
    finally:
        for button in buttons:
            h3drive.run("xdotool", "mouseup", button)
        game.stop()
    return rumour, shots, after


def tavern_ours(entry, rumour, out):
    """Ours of `entry` (`h3-map-view tavern`, from the engine's view) into `out/ours-<ms>.png`,
    the original's `rumour` given: its lines."""
    args = [str(TAVERN / f"{entry['situation']}.toml"), "--step", entry["step"],
            "--out", str(out), "--rumour", rumour]
    if "missing" in entry:
        args += ["--missing", str(entry["missing"])]
    for step in entry.get("inputs", []):
        args += ["--input", step]
    for shot in entry["shots"]:
        args += ["--shot", str(shot)]
    return run(MAP_VIEW, "tavern", *args).splitlines()


def tavern_shots(lines):
    """Ours' shots by millisecond: (boxes, status line) or None once closed, and while the Thieves'
    Guild's window shows (E24 M6 T9: a full screen of its own, `h3map.py thieves`')."""
    shots, current = {}, None
    for line in lines:
        words = line.split(" ", 2)
        if words[0] == "shot":
            current = int(words[1])
            shots[current] = None if words[2:] in (["closed"], ["guild"]) else ([], None)
        elif words[0] == "box" and shots.get(current):
            shots[current][0].append([int(v) for v in line.split()[1:]])
        elif words[0] == "status" and shots.get(current):
            text = line[len("status "):].replace("\\n", "\n")
            shots[current] = (shots[current][0], text)
    return shots


def tavern_digest(out, entry, lines):
    """The digest of ours: each shot's pixels inside its boxes (the cursor's squares at the points
    visited masked), its status line, or `closed`, in the shots' order; and the closing answer."""
    h = hashlib.sha256()
    ours = tavern_shots(lines)
    for at in entry["shots"]:
        shot = ours.get(at)
        if shot is None:
            h.update(f"{at} closed\n".encode())
            continue
        boxes, status = shot
        screen = h3cap.png565(out / f"ours-{at}.png")
        h.update(f"{at} {status}\n".encode())
        h.update(creature_digest(tavern_masked(screen, tavern_pointers(entry, at)), boxes).encode())
    h.update(("\n".join(line for line in lines if line.startswith("answer "))).encode())
    return h.hexdigest()[:16]


def tavern_pointers(entry, at):
    """The points an entry's inputs moved the pointer to up to `at`, the park's left out: the
    cursor's squares masked (the original's cursor may stay drawn where the pointer was while the
    clock stands: `hints`' first run)."""
    visited = []
    for step in entry.get("inputs", []):
        t, verb, arg = tavern_input(step)
        if t > at:
            break
        if verb in ("hover", "click", "press", "rpress"):
            point = TAVERN_POINTS.get(arg) or tuple(int(v) for v in arg.split(","))
            if point not in visited and point != CREATURE_PARK:
                visited.append(point)
    return visited


def tavern_masked(screen, points):
    """`screen` with the cursor's square at each of `points` made 0."""
    for point in points:
        screen = split_masked(screen, point)
    return screen


# The items' centres on the screen (the dialog at (202, 48); `tavern_dialog_create` 0x5D70B0's
# places): the inputs' named spots, for the masks of ours alone.
TAVERN_POINTS = {"recruit": (522, 430), "thieves": (256, 491), "cancel": (544, 491),
                 "gold": (522, 360), "offer:0": (303, 379), "offer:1": (393, 379),
                 "title": (399, 83), "rumour": (400, 276), "heroes": (347, 334),
                 "description": (348, 440), "background": (399, 300)}


def tavern_drawn_digests():
    path = TAVERN / "drawn.txt"
    if not path.exists():
        return {}
    return dict(line.split() for line in path.read_text().splitlines()
                if line and not line.startswith("#"))


def write_tavern_digests(digests):
    lines = ["# Ours of each tavern recording (h3map.py tavern --record): the digest of each shot's",
             "# pixels inside its boxes (the cursor's squares at the points visited masked) and status line,",
             "# a closed shot's word, and the closing answer; `<id> <sha256, 16 digits>`."]
    lines += [f"{ident} {digest}" for ident, digest in sorted(digests.items())]
    (TAVERN / "drawn.txt").write_text("\n".join(lines) + "\n")


def tavern_rumour_of(entry):
    """The rumour a recording's ours is given once recorded: the one kept in drawn's rumours."""
    path = TAVERN / "rumours.txt"
    if not path.exists():
        return None
    kept = dict(line.split() for line in path.read_text().splitlines()
                if line and not line.startswith("#"))
    return kept.get(entry["id"])


def write_tavern_rumours(rumours):
    lines = ["# The original's rumour of each tavern recording as ours takes it (h3map.py tavern",
             "# --record): `<id> <text:<row> | none>`."]
    lines += [f"{ident} {r}" for ident, r in sorted(rumours.items())]
    (TAVERN / "rumours.txt").write_text("\n".join(lines) + "\n")


def tavern_drawn_one(e, kept, rumour, out):
    """Ours of entry `e` against its kept digest: `same` or `CHANGED`."""
    lines = tavern_ours(e, rumour, out)
    digest = tavern_digest(out, e, lines)
    return ("same" if digest == kept else "CHANGED"), digest


def drawn_tavern(base, record):
    """`drawn` over the tavern's recordings (E24 M6 T6c1b): each drawn by ours with its kept
    rumour, its digest against the one kept; with `record` the digests written again. Returns the
    count not the same and the count not drawn."""
    digests = tavern_drawn_digests()
    failed = broken = 0
    for e in tavern_entries():
        kept, rumour = digests.get(e["id"]), tavern_rumour_of(e)
        if kept is None or rumour is None:
            print(f"tavern {e['id']}: not recorded (`tavern --only {e['id']} --record`)",
                  flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            verdict, digest = tavern_drawn_one(e, kept, rumour, out)
        except (RuntimeError, OSError) as err:
            print(f"tavern {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        failed += verdict != "same"
        print(f"tavern {e['id']}: {verdict}", flush=True)
        digests[e["id"]] = digest
    if record and not broken:
        write_tavern_digests(digests)
    return failed, broken


def tavern_compare(e, out, rumour, shots, after, lines):
    """The original's shots against ours': the boxes the same, the pixels inside them (the cursor's
    square at the pointer masked) differing by none, the status lines the same, a closed shot
    closed in both; the closing answer's and the top dialog after. Returns (verdict text, ok)."""
    ours = tavern_shots(lines)
    notes, ok = [], True
    for at in e["shots"]:
        cap, box, status, points = shots[at]
        mine = ours.get(at, "missing")
        if box is None or mine is None or mine == "missing":
            same = box is None and mine is None
            ok &= same
            notes.append(f"{at}: {'closed' if same else f'original {box}, ours {mine}'}")
            continue
        boxes, ours_status = mine
        screen = h3cap.png565(out / f"ours-{at}.png")
        inside = np.zeros(cap.shape, dtype=bool)
        for x, y, w, h in boxes:
            inside[y:y + h, x:x + w] = True
        differ = (tavern_masked(cap, points) != tavern_masked(screen, points)) & inside
        n = int(differ.sum())
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        same = boxes[-1] == list(box) and (status is None or status == ours_status)
        ok &= same and n == e.get("differing", 0)
        notes.append(f"{at}: {n} differing{where}"
                     f"{'' if same else f', box {box} status {status!r} (ours {boxes} {ours_status!r})'}")
    answered = any(line.startswith("answer ") for line in lines)
    closed = after != h3adv.TAVERN_VTABLE
    if closed != answered or (e.get("closed") is not None) != closed:
        ok = False
        notes.append(f"closed {closed}, ours' answer {answered}, expected {e.get('closed')}")
    return "; ".join(notes), ok


def run_tavern(rest):
    """`tavern` (E24 M6 T6c1b): every recording of clients/map/tavern/set.toml (or one) shown in
    the original (the engine's offers written into Red's tavern first) and drawn by ours with the
    original's rumour: each shot's boxes, pixels and status line, a closing. With `--record`
    ours' digests (drawn.txt) and the rumours (rumours.txt) written; with `--drawn` ours alone
    against drawn.txt (no Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_TAVERN
    drawn_only, record = "--drawn" in rest, "--record" in rest
    digests, failed = tavern_drawn_digests(), 0
    rumours = {}
    path = TAVERN / "rumours.txt"
    if path.exists():
        rumours = dict(line.split() for line in path.read_text().splitlines()
                       if line and not line.startswith("#"))
    for e in tavern_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept, rumour = digests.get(e["id"]), rumours.get(e["id"])
                if kept is None or rumour is None:
                    print(f"{e['id']}: not recorded (`tavern --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                verdict, _ = tavern_drawn_one(e, kept, rumour, out)
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            offers = tavern_offers(tavern_ours({**e, "inputs": [], "shots": []}, "none", out))
            for attempt in (1, 2):
                try:
                    (rumour, text), shots, after = tavern_capture(e, out, offers)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            lines = tavern_ours(e, rumour, out)
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        notes, ok = tavern_compare(e, out, rumour, shots, after, lines)
        recorded = e.get("differing")
        verdict = "new" if recorded is None else "ok" if ok else "CHANGED"
        failed += verdict != "ok"
        print(f"{e['id']}: the rumour {rumour} ({text!r}); {notes}", flush=True)
        print(f"{e['id']}: {verdict}", flush=True)
        if record and ok:
            digests[e["id"]] = tavern_digest(out, e, lines)
            rumours[e["id"]] = rumour
    if record:
        write_tavern_digests(digests)
        write_tavern_rumours(rumours)
    return 1 if failed else 0


# The map's hero screen as it opens (E24 M6 T3b1, `map-client-sub1`; docs/epics/E24-design-m6.md
# §6.6; the runbook's "The hero screen"): its recordings' list and situations, the digests of
# ours, the captures' folder (local).
HERO = CLIENTS / "map/hero"
OUT_HERO = CLIENTS / "out/hero"
# The screen's box (`sub_4DE710`'s window: (64, 7), 672 x 586).
HERO_BOX = [64, 7, 672, 586]
# The pointer parked off the screen's box: no item hovered, no cursor over what is compared.
HERO_PARK = (790, 595)
# The modal creature dialog's corner over the screen (`creature_dialog` from 0x4DDA3F; T3c1).
HERO_CREATURE_AT = (119, 20)
# How an entry opens the screen: a click on the hero on the map, or on its portrait in the hero
# list once it is selected.
HERO_OPENS = ("map", "list")
HERO_KEY_NAMES = {"id", "situation", "hero", "open", "step", "inputs", "pointer", "differing",
                  "why"}
# Since T3b2a an entry's inputs: `hover:<x>,<y>`, the mouse moved to a point from the box's corner;
# since T3b2b1 (design §6.8) a press last: `click:<x>,<y>` (the left button pressed and released
# there: its OK box) or `rpress:<x>,<y>` (the right button pressed there and held to the capture).
# Since T3c2b1 `rclick:<x>,<y>` (the right button pressed and released there: a question's box
# stays, modal). Since T9 (design §6.59) `press:<x>,<y>` and `release:<x>,<y>`, the left button's
# down and up apart. An entry's `step`, an arrow, first steps the hero onto an object beside it (an
# event, a Spell Scroll), its message box closed by Enter.
HERO_VERBS = ("hover", "click", "sclick", "rpress", "rclick", "press", "release", "key")
HERO_PRESSES = ("click", "sclick", "rpress", "rclick")
# The keys a `key:<name>` input presses (E24 M6 T3c1: Exit's Enter and Escape, the buttons'
# hotkeys).
HERO_KEYS = {"enter": "Return", "escape": "Escape", "l": "l", "t": "t", "b": "b", "d": "d",
             "q": "q", "a": "a", "c": "c", "left": "Left", "right": "Right", "up": "Up",
             "down": "Down"}
# How long a press's box is waited for (none: the press shows nothing).
HERO_BOX_WAIT = 3.0
# The cursor's type while an artifact is held on it (`mouse_set_cursor` with 4: `artifact.def`),
# drawn centred on the pointer: since T3c2b2 ours draws it at the kept pointer too (`--pointer`),
# so it is compared (until then its square was masked).
HELD_CURSOR_TYPE = 4
# The inputs that close the screen (Exit's keys): the cursor is the map's after them, and no box is
# compared (the after-state alone).
HERO_CLOSES = ("key:enter", "key:escape")
# The after-state lines compared (T3c1: the army and flags; T3c2a: the artifacts, the cursor).
HERO_AFTER = ("army", "formation", "tactics", "artifacts", "bag", "cursor", "places")


def hero_point(step):
    """An input's point on the screen (`<verb>:<x>,<y>`, from the screen's box's corner)."""
    _, _, spot = step.partition(":")
    x, y = (int(v) for v in spot.split(","))
    return HERO_BOX[0] + x, HERO_BOX[1] + y


def hero_pointer(entry):
    """The pointer kept over the screen after `entry`'s inputs (`pointer = "keep"`: the last
    pointing input's point, the cursor's square masked), else None (parked off the screen, or
    held by a right press: a held box hides the mouse). Since T3b2b2 a right press keeps it too: a
    question's modal box (style 2) shows the cursor where a held popup hides it."""
    points = [s for s in entry.get("inputs", []) if not s.startswith("key:")]
    if entry.get("pointer", "park") == "keep" and points:
        return hero_point(points[-1])
    return None


def hero_masked(screen, entry, facts):
    """`screen` with the cursor's square masked where `entry` keeps the pointer (`hero_pointer`):
    the default cursor's (`split_masked`). An artifact held on it (ours' `facts` say `cursor
    artifact`) is compared since T3c2b2: ours draws it at the kept pointer (T3c2a masked it)."""
    pointer = hero_pointer(entry)
    if pointer is not None and any(f.startswith("cursor artifact") for f in facts):
        return screen
    return split_masked(screen, pointer)


def hero_held(entry):
    """Whether `entry`'s last input is a right press, held to the capture (T3b2b1)."""
    inputs = entry.get("inputs", [])
    return bool(inputs) and inputs[-1].startswith("rpress:")


def held_over(boxes):
    """Whether the last of `boxes` shows over the modal creature dialog (E24 M6 T6h: the
    description a right press holds over it)."""
    return any(b[:2] == list(HERO_CREATURE_AT) for b in boxes[:-1])


def hero_parks(entry):
    """Whether the pointer is parked off the screen after `entry`'s inputs: the default after
    moves alone or a click (its box's cursor then off the boxes); never while a right press
    holds its box."""
    return bool(entry.get("inputs")) and entry.get("pointer", "park") == "park" and \
        not hero_held(entry)


def resources_after(path, mem):
    """Red's treasury after a window's inputs as ours prints it (E24 M6, design §6.71: an Upgrade
    paid), in a list; empty for a situation without `resources` (the two games' starts differ)."""
    if "resources" not in tomllib.loads(Path(path).read_text()):
        return []
    held = mem.player(mem.current_player())["resources"].values()
    return ["treasury " + " ".join(str(v) for v in held)]


def after_lines(facts, after, names):
    """Ours' after lines among its `facts` whose names are in `names`, in order: the treasury too
    where the original's `after` holds it ([`resources_after`])."""
    if any(line.startswith("treasury ") for line in after):
        names = (*names, "treasury")
    return [f for f in facts if f.startswith(tuple(f"{name} " for name in names)) or f in names]


def hero_entries(only=None):
    """The recordings of clients/map/hero/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((HERO / "set.toml").read_text())["screen"]
    for e in entries:
        extra = set(e) - HERO_KEY_NAMES
        if (extra or e.get("open", "map") not in HERO_OPENS
                or e.get("step", "up") not in ARMY_STEPS):
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, `open` not one of "
                             f"{HERO_OPENS} or no such `step`")
        steps = e.get("inputs", [])
        for k, step in enumerate(steps):
            verb, _, spot = step.partition(":")
            if verb not in HERO_VERBS or (spot not in HERO_KEYS if verb == "key"
                                          else len(spot.split(",")) != 2):
                raise ValueError(f"{e['id']}: `{step}` is no input")
            # Since T3c1 clicks and keys anywhere; the right press held to the capture last.
            if verb == "rpress" and k + 1 != len(steps):
                raise ValueError(f"{e['id']}: `{step}`: a right press comes last")
        if e.get("pointer", "park") not in ("park", "keep"):
            raise ValueError(f"{e['id']}: `pointer` is park or keep")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no hero screen `{only}` in clients/map/hero/set.toml")
    return entries


def hero_capture(entry, out):
    """One recording (E24 M6 T3b1): the situation staged (`stage`), Red's hero `hero` selected and
    its screen opened as the entry says, the clock frozen, the pointer parked off the screen and
    the frozen clock stepped on; since T3b2a each input given (the mouse moved to its point) and
    the frozen clock stepped after it, then the pointer parked again unless it is kept; since
    T3b2b1 a press last (a click, or the right button pressed and held), the box it shows waited
    for (none: the press shows nothing); the screen dumped (`hero.xwd`). Returns the screen and
    the boxes (the screen's, then the press's box when it shows one)."""
    path = HERO / f"{entry['situation']}.toml"
    game, mem, _, _ = stage(path, out)
    held = []
    try:
        player = mem.player(mem.current_player())
        index = player["heroes"][entry.get("hero", 0)]
        name = mem.hero(index)["name"]
        if "step" in entry:
            h3adv.select(game, mem, name)
            hero_stepped(game, mem, entry)
        if entry.get("open", "map") == "map":
            h3adv.open_hero_screen(game, mem, name)
        else:
            h3adv.select(game, mem, name)
            x, y, step, rows = h3adv.HERO_LIST
            row = mem.player(mem.current_player())["heroes"].index(index)
            if row >= rows:
                raise ValueError(f"{entry['id']}: the hero's row {row} past the list's {rows}")
            game.click(x, y + step * row, 0.5)
            game.wait("hero_screen", 10)
        game.clock("freeze")
        game.move(*HERO_PARK)
        creature_settle(game)
        box = list(mem.dialog()["box"])
        if box != HERO_BOX:
            raise RuntimeError(f"{entry['id']}: the screen's box {box}, not {HERO_BOX}")
        boxes = [box]
        picture = None
        steps = entry.get("inputs", [])
        for k, step in enumerate(steps):
            verb, _, arg = step.partition(":")
            before = list(mem.dialog()["box"])
            if verb == "key":
                game.key(HERO_KEYS[arg], 0.5)
            else:
                x, y = hero_point(step)
                game.move(x, y)
                creature_settle(game)
            if verb == "click":
                game.click(x, y, 0.5)
            elif verb == "sclick":
                h3drive.run("xdotool", "keydown", "shift")
                try:
                    game.click(x, y, 0.5)
                finally:
                    h3drive.run("xdotool", "keyup", "shift")
            elif verb == "rpress":
                h3drive.run("xdotool", "mousedown", "3")
                held.append(3)
            elif verb == "rclick":
                h3drive.run("xdotool", "click", "3")
                time.sleep(0.5)
            elif verb in ("press", "release"):
                h3drive.run("xdotool", "mousedown" if verb == "press" else "mouseup", "1")
                (held.append if verb == "press" else held.remove)(1)
                time.sleep(0.5)
            if verb == "hover":
                continue
            if k + 1 == len(steps):
                # The last press: its box waited for (none: the press shows nothing).
                ends = time.monotonic() + HERO_BOX_WAIT
                while time.monotonic() < ends and list(mem.dialog()["box"]) == before:
                    time.sleep(0.1)
            creature_settle(game)
            # The boxes shown as a stack: one closed drops those over it (T3c1).
            top = list(mem.dialog()["box"])
            if top in boxes:
                del boxes[boxes.index(top) + 1:]
            else:
                boxes.append(top)
            # The modal creature dialog's picture while it shows (a question may come over it).
            if top[:2] == list(HERO_CREATURE_AT):
                picture = next((i["at"] for i in mem.dialog_items()
                                if i["id"] == CREATURE_PICTURE), None)
            elif not any(b[:2] == list(HERO_CREATURE_AT) for b in boxes):
                picture = None
        if hero_parks(entry):
            game.move(*HERO_PARK)
            creature_settle(game)
        creature = None
        # A right press's own box drew it once; one held over the modal dialog (T6h) leaves it shown.
        if picture is not None and (not hero_held(entry) or held_over(boxes)):
            creature = [mem.i32(picture + CREATURE_GROUP), mem.i32(picture + CREATURE_FRAME)]
        hero = mem.hero(index)
        # Since T3c2a the hero's artifacts (by worn position in the original's order, then the
        # backpack in its order; an artifact held on the cursor is off the hero) and the cursor
        # (`held_artifact`'s type 4 and frame, else the default's 0:0) while the screen shows.
        worn = hero["worn"]
        shown = not any(step in HERO_CLOSES for step in entry.get("inputs", []))
        kind, frame = mem.cursor()[:2]
        cursor = f"artifact {frame}" if shown and kind == HELD_CURSOR_TYPE else "default"
        after = [
            "army " + " ".join(f"{k}:{t}:{c}" for k, (t, c) in enumerate(hero["slots"])
                               if t >= 0),
            f"formation {'tight' if hero['flags'] & 1 else 'loose'}",
            f"tactics {'on' if hero['flags'] & 2 else 'off'}",
            "artifacts " + " ".join(f"{p}:{worn[name]}"
                                    for p, name in enumerate(h3mem.ARTIFACT_SLOTS)
                                    if name in worn),
            "bag " + " ".join(str(a) for a in hero["backpack"]),
            f"cursor {cursor}",
        ]
        # Since E24 M6 T5c1 the spell book's places while it shows over the screen.
        places = book_places(mem)
        if places:
            after.append(places)
        after += resources_after(path, mem)
        cap = game.settled()
        game.dump(out / "hero.xwd")
        if not np.array_equal(h3drive.xwd565((out / "hero.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
    finally:
        for button in held:
            h3drive.run("xdotool", "mouseup", str(button))
        game.stop()
    return cap, boxes, creature, after


def hero_stepped(game, mem, entry):
    """The selected hero stepped by the entry's arrow (T9, design §6.59) onto an object beside it,
    each message box it shows closed by Enter, until none has shown for a second."""
    game.key(ARMY_STEPS[entry["step"]], 0.5)
    last, boxes = time.monotonic(), 0
    while time.monotonic() < last + 1:
        if mem.message_box() is not None:
            game.key("Return", 0.5)
            last, boxes = time.monotonic(), boxes + 1
        time.sleep(0.1)
    if not boxes:
        raise RuntimeError(f"{entry['id']}: the step showed no box")


def hero_ours(entry, png, creature=None):
    """Ours of `entry` (`h3-map-view hero`, from the engine's view) into `png`: its boxes (the
    screen's, then a press's box) and the facts it printed. Since T3b2a its inputs given as points
    on the screen, the park's move after them when the pointer is parked after moves alone (the
    hover over no item: TRAPS, "A parked pointer is an input too"); since T3b2b1 a press last (a
    box over the screen takes the park's move: the status line keeps the press's hint)."""
    args = [str(HERO / f"{entry['situation']}.toml"), "--hero", str(entry.get("hero", 0)),
            "--out", str(png)]
    if "step" in entry:
        args += ["--step", entry["step"]]
    steps = entry.get("inputs", [])
    for step in steps:
        if step.startswith("key:"):
            args += ["--input", step]
            continue
        x, y = hero_point(step)
        args += ["--input", f"{step.partition(':')[0]}:{x},{y}"]
    if creature is not None:
        args += ["--shown", f"{creature[0]},{creature[1]}"]
    # Since T3c2b2 the kept pointer: an artifact held on the cursor drawn there.
    pointer = hero_pointer(entry)
    if pointer is not None:
        args += ["--pointer", f"{pointer[0]},{pointer[1]}"]
    # Since T3c1 the park's move after any last input but a right press: over a box it changes
    # nothing (a box's own hover), over the screen it empties the line as the original's does.
    if hero_parks(entry):
        args += ["--input", f"hover:{HERO_PARK[0]},{HERO_PARK[1]}"]
    done = run(MAP_VIEW, "hero", *args)
    lines = done.splitlines()
    boxes = [[int(v) for v in line.split()[1:]] for line in lines if line.startswith("box ")]
    return boxes, [line for line in lines if not line.startswith("box ")]


def hero_drawn_digests():
    """drawn.txt's digests by id: `(digest, creature)`, the modal creature dialog's picture's
    [group, frame] at the capture where one shows (T3c1), else None."""
    path = HERO / "drawn.txt"
    if not path.exists():
        return {}
    digests = {}
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            ident, digest, *creature = line.split()
            digests[ident] = (digest, [int(v) for v in creature] if creature else None)
    return digests


def write_hero_digests(digests):
    lines = ["# Ours of each hero screen recorded (h3map.py hero --record): the digest of the",
             "# pixels inside its boxes (h3map.creature_digest), `<id> <sha256, 16 digits>`;",
             "# since T3c1 the modal creature dialog's picture's group and frame at the capture",
             "# after it where one shows."]
    for i, (d, creature) in sorted(digests.items()):
        tail = f" {creature[0]} {creature[1]}" if creature else ""
        lines.append(f"{i} {d}{tail}")
    (HERO / "drawn.txt").write_text("\n".join(lines) + "\n")


def hero_digest_of(entry, out, creature=None):
    """Ours of `entry` drawn into `out` and its digest inside its boxes (the cursor's square
    masked where the pointer is kept), the creature dialog's picture at `creature`."""
    boxes, facts = hero_ours(entry, out / "ours.png", creature)
    return creature_digest(hero_masked(h3cap.png565(out / "ours.png"), entry, facts), boxes)


def drawn_hero(base, record):
    """`drawn` over the hero screen's recordings (E24 M6 T3b1): each drawn by ours, its digest
    against the one kept (`same`, `CHANGED`, or not recorded); with `record` the digests written
    again. Returns the count not the same and the count not drawn."""
    digests = hero_drawn_digests()
    failed = broken = 0
    for e in hero_entries():
        kept, creature = digests.get(e["id"], (None, None))
        if kept is None:
            print(f"hero {e['id']}: not recorded (`hero --only {e['id']} --record`)", flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            digest = hero_digest_of(e, out, creature)
        except (RuntimeError, OSError) as err:
            print(f"hero {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        verdict = "same" if digest == kept else "CHANGED"
        failed += verdict != "same"
        print(f"hero {e['id']}: {verdict}", flush=True)
        digests[e["id"]] = (digest, creature)
    if record and not broken:
        write_hero_digests(digests)
    return failed, broken


def run_hero(rest):
    """`hero` (E24 M6 T3b1): every recording of clients/map/hero/set.toml (or one) shown in the
    original and drawn by ours; the boxes the same, the differing pixels inside the box against
    the entry's `differing`; with `--record` ours' digests written (drawn.txt). With `--drawn`
    ours alone against drawn.txt (no Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_HERO
    drawn_only, record = "--drawn" in rest, "--record" in rest
    digests = hero_drawn_digests()
    failed = 0
    for e in hero_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept, creature = digests.get(e["id"], (None, None))
                if kept is None:
                    print(f"{e['id']}: not recorded (`hero --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                verdict = "same" if hero_digest_of(e, out, creature) == kept else "CHANGED"
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            for attempt in (1, 2):
                try:
                    cap, boxes, creature, after = hero_capture(e, out)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            ours_boxes, facts = hero_ours(e, out / "ours.png", creature)
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        ours = hero_masked(h3cap.png565(out / "ours.png"), e, facts)
        cap = hero_masked(cap, e, facts)
        # Since T3c2a a close (Exit's keys) compares the after-state alone: ours shows no box.
        if any(step in HERO_CLOSES for step in e.get("inputs", [])):
            boxes = []
        np.save(out / "cap.npy", cap)
        inside = np.zeros(cap.shape, dtype=bool)
        for x, y, w, h in boxes:
            inside[y:y + h, x:x + w] = True
        differ = (cap != ours) & inside
        n = int(differ.sum())
        same_box = ours_boxes == boxes
        # Since T3c1 the hero's army and flags after the inputs: the engine's as the original's;
        # since T3c2a its artifacts and the cursor too.
        ours_after = after_lines(facts, after, HERO_AFTER)
        same_after = ours_after == after
        recorded = e.get("differing")
        verdict = ("new" if recorded is None and same_after else
                   "ok" if n == recorded and same_box and same_after else "CHANGED")
        failed += verdict != "ok"
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        (out / "facts.txt").write_text("\n".join(facts) + "\n")
        shown = boxes[0] if len(boxes) == 1 else boxes
        print(f"{e['id']}: {n} differing{where}, box {shown}"
              f"{'' if same_box else f' (ours {ours_boxes})'}"
              f"{'' if same_after else f', after {after} (ours {ours_after})'}: {verdict}",
              flush=True)
        if record and same_box:
            digests[e["id"]] = (creature_digest(ours, boxes), creature)
    if record:
        write_hero_digests(digests)
    return 1 if failed else 0


# The meeting's exchange screen as it opens (E24 M6 T4b1; design §6.16; the runbook's "The
# meeting"): clients/map/meeting/set.toml's recordings, each a situation of that folder whose
# Red's hero `hero` (default 0, the hero list's order) steps by the arrow key `step` onto another
# of Red's heroes, since T4b3b (§6.19) or an ally's (`visit_hero` 0x4A2800: the exchange screen,
# its vtable 0x642428, the whole screen). The pointer waits off the step at CREATURE_PARK (over the screen's OK) as the screen
# opens; then `inputs` (`hover:<x>,<y>`, a point on the screen) in order, the frozen clock stepped
# after each; `pointer` "keep" leaves it at the last point (its cursor's square masked), else
# parked again (CREATURE_PARK).
MEETING = CLIENTS / "map/meeting"
OUT_MEETING = CLIENTS / "out/meeting"
MEETING_BOX = [0, 0, 800, 600]
MEETING_VTABLE = 0x642428
MEETING_KEY_NAMES = {"id", "situation", "hero", "step", "inputs", "pointer", "differing", "closed",
                     "why"}
# Since T4b2a (design §6.17) the hero screen's verbs: a press's box, or a portrait's hero screen
# (its box HERO_BOX over the meeting's), and the keys that close a box; since T4b2b (§6.18) Shift's
# click (`sclick`) too.
MEETING_VERBS = ("hover", "click", "sclick", "rpress", "rclick", "press", "release", "key")
MEETING_KEYS = {"enter": "Return", "escape": "Escape", "tab": "Tab", "f1": "F1", "f2": "F2"}
# Since M6 T9 (design-m6 §6.61) the chat's: `type:<text>` (letters, digits and spaces typed one by
# one) and `wait:<ms>` (the frozen clock stepped).
MEETING_WORDS = {"key": lambda arg: arg in MEETING_KEYS,
                 "type": lambda arg: bool(re.fullmatch(r"[a-z0-9 ]+", arg)),
                 "wait": lambda arg: arg.isdigit()}
# Since T4b2b ours' lines of both heroes after the inputs, compared with the original's records.
MEETING_AFTER = tuple(f"{side} {what}" for side in ("left", "right")
                      for what in ("army", "artifacts", "bag")) + ("cursor",)


def meeting_after_lines(facts):
    """Ours' after lines among its `facts` (T4b2b), in order."""
    return [f for f in facts if f.startswith(MEETING_AFTER)]


def meeting_entries(only=None):
    """The recordings of clients/map/meeting/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((MEETING / "set.toml").read_text())["screen"]
    for e in entries:
        extra = set(e) - MEETING_KEY_NAMES
        if extra or e.get("step") not in ARMY_STEPS:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)} or `step` not one of "
                             f"{sorted(ARMY_STEPS)}")
        steps = e.get("inputs", [])
        for k, step in enumerate(steps):
            verb, _, spot = step.partition(":")
            fits = MEETING_WORDS.get(verb, lambda arg: len(arg.split(",")) == 2)
            if verb not in (*MEETING_VERBS, *MEETING_WORDS) or not fits(spot):
                raise ValueError(f"{e['id']}: `{step}` is no input")
            if verb == "rpress" and k + 1 != len(steps):
                raise ValueError(f"{e['id']}: `{step}`: a right press comes last")
        if e.get("pointer", "park") not in ("park", "keep"):
            raise ValueError(f"{e['id']}: `pointer` is park or keep")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no meeting `{only}` in clients/map/meeting/set.toml")
    return entries


def meeting_points(entry):
    """`entry`'s pointing inputs' points on the screen, in order (its keys and words left out)."""
    return [tuple(int(v) for v in s.partition(":")[2].split(","))
            for s in entry.get("inputs", []) if s.partition(":")[0] not in MEETING_WORDS]


def meeting_held(entry):
    """Whether `entry`'s last input is a right press, held to the capture (T4b2a): the box it
    holds hides the cursor."""
    inputs = entry.get("inputs", [])
    return bool(inputs) and inputs[-1].startswith("rpress:")


def meeting_pointer(entry):
    """The pointer kept after `entry`'s inputs (`pointer = "keep"`: the last point), else None."""
    points = meeting_points(entry)
    if entry.get("pointer", "park") == "keep" and points:
        return points[-1]
    return None


def meeting_parks(entry):
    """Whether the pointer is parked again after `entry`'s inputs: after any but a right press held
    to the capture, unless it is kept."""
    return bool(entry.get("inputs")) and entry.get("pointer", "park") == "park" and \
        not meeting_held(entry)


def meeting_at(entry):
    """Where the pointer is after `entry`'s inputs: the kept point, else none while a right press
    holds its box (the cursor hidden), else the park (CREATURE_PARK lies over the screen, which
    covers the whole display)."""
    pointer = meeting_pointer(entry)
    if pointer is not None:
        return pointer
    return None if meeting_held(entry) else CREATURE_PARK


def meeting_mask(entry, facts=()):
    """Where the cursor shows after `entry`'s inputs, its square masked (`meeting_at`); since
    T4b2b none while an artifact is held on it (ours' `facts` say `cursor artifact`): ours draws it
    at the pointer, as the original shows it."""
    if any(f.startswith("cursor artifact") for f in facts):
        return None
    return meeting_at(entry)


def meeting_capture(entry, out):
    """One recording (E24 M6 T4b1): the situation staged, Red's hero `hero` selected, the pointer
    at CREATURE_PARK, the arrow key `step` pressed (the meeting's screen waited for: its vtable),
    the clock frozen; each input given (the mouse moved to its point) and the frozen clock stepped
    after it; since T4b2a a press (`click`, `rclick`, `rpress` held to the capture) or a key, the
    box or hero screen the last one shows waited for, the boxes kept as a stack; then the pointer
    parked again unless it is kept or held; the screen dumped (`meeting.xwd`). Returns the screen
    and its boxes (the meeting's, then each over it)."""
    path = MEETING / f"{entry['situation']}.toml"
    game, mem, _, _ = stage(path, out)
    held = []
    try:
        player = mem.player(mem.current_player())
        index = player["heroes"][entry.get("hero", 0)]
        # Since T4b2b the visited hero; since T4b3b the hero beside the visitor that way, Red's
        # other or an ally's (`meeting-ally`).
        visited = meeting_visited(mem, index, entry["step"])
        h3adv.select(game, mem, mem.hero(index)["name"])
        game.move(*CREATURE_PARK)
        time.sleep(0.3)
        game.key(ARMY_STEPS[entry["step"]], 0.5)
        h3adv.wait_for(lambda: (mem.dialog() or {}).get("vtable") == MEETING_VTABLE,
                       lambda: f"{entry['id']}: the meeting's screen ({mem.dialog()})",
                       limit=15.0)
        time.sleep(0.5)
        game.clock("freeze")
        creature_settle(game)
        box = list(mem.dialog()["box"])
        if box != MEETING_BOX:
            raise RuntimeError(f"{entry['id']}: the screen's box {box}, not {MEETING_BOX}")
        boxes = [box]
        picture = None
        steps = entry.get("inputs", [])
        for k, step in enumerate(steps):
            verb, _, arg = step.partition(":")
            before = list(mem.dialog()["box"])
            if verb == "key":
                game.key(MEETING_KEYS[arg], 0.5)
            elif verb == "type":
                for c in arg:
                    game.key("space" if c == " " else c, 0.05)
            elif verb == "wait":
                game.clock(f"step {arg}")
            else:
                x, y = (int(v) for v in arg.split(","))
                game.move(x, y)
                creature_settle(game)
            if verb == "click":
                game.click(x, y, 0.5)
            elif verb == "sclick":
                h3drive.run("xdotool", "keydown", "shift")
                try:
                    game.click(x, y, 0.5)
                finally:
                    h3drive.run("xdotool", "keyup", "shift")
            elif verb == "rpress":
                h3drive.run("xdotool", "mousedown", "3")
                held.append(3)
            elif verb == "rclick":
                h3drive.run("xdotool", "click", "3")
                time.sleep(0.5)
            elif verb in ("press", "release"):
                h3drive.run("xdotool", "mousedown" if verb == "press" else "mouseup", "1")
                (held.append if verb == "press" else held.remove)(1)
                time.sleep(0.5)
            if verb == "hover":
                continue
            if entry.get("closed") and k + 1 == len(steps):
                # Since T4b2b OK's close: the screen gone, compared by the heroes after it.
                h3adv.wait_for(lambda: (mem.dialog() or {}).get("vtable") != MEETING_VTABLE,
                               lambda: f"{entry['id']}: the meeting still shows", limit=10.0)
                break
            if k + 1 == len(steps):
                # The last press: its box waited for (none: the press shows nothing).
                ends = time.monotonic() + HERO_BOX_WAIT
                while time.monotonic() < ends and list(mem.dialog()["box"]) == before:
                    time.sleep(0.1)
            creature_settle(game)
            # The boxes shown as a stack: one closed drops those over it.
            top = list(mem.dialog()["box"])
            if top in boxes:
                del boxes[boxes.index(top) + 1:]
            else:
                boxes.append(top)
            # Since T4b2b the modal creature dialog's picture while it shows.
            if top[:2] == list(HERO_CREATURE_AT):
                picture = next((i["at"] for i in mem.dialog_items()
                                if i["id"] == CREATURE_PICTURE), None)
            elif not any(b[:2] == list(HERO_CREATURE_AT) for b in boxes):
                picture = None
        if entry.get("closed"):
            after = meeting_after(mem, (index, visited), shown=False)
            return None, [], None, after + resources_after(path, mem)
        if meeting_parks(entry):
            game.move(*CREATURE_PARK)
            creature_settle(game)
        creature = None
        if picture is not None and (not meeting_held(entry) or held_over(boxes)):
            creature = [mem.i32(picture + CREATURE_GROUP), mem.i32(picture + CREATURE_FRAME)]
        after = meeting_after(mem, (index, visited), shown=True) + resources_after(path, mem)
        cap = game.settled()
        game.dump(out / "meeting.xwd")
        if not np.array_equal(h3drive.xwd565((out / "meeting.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
    finally:
        for button in held:
            h3drive.run("xdotool", "mouseup", str(button))
        game.stop()
    return cap, boxes, creature, after


# The arrow keys' steps on the map (T4b3b: the visited hero's tile).
MEETING_STEP_BY = {"up": (0, -1), "down": (0, 1), "left": (-1, 0), "right": (1, 0)}


def meeting_visited(mem, index, step):
    """The hero the visitor `index` steps onto by `step` (T4b3b): the hero of any colour on the
    tile beside it that way (Red's other hero, or an ally's)."""
    x, y, level = mem.hero(index)["tile"]
    dx, dy = MEETING_STEP_BY[step]
    for colour in range(8):
        try:
            heroes = mem.player(colour)["heroes"]
        except struct.error:  # a colour out of the game
            continue
        for other in heroes:
            if other != index and mem.hero(other)["tile"] == [x + dx, y + dy, level]:
                return other
    raise RuntimeError(f"no hero beside hero {index} by `{step}`")


def meeting_after(mem, heroes, shown):
    """Both heroes' after-state as ours prints it (T4b2b): each side's army slot by slot, its
    worn artifacts by position in the original's order and its backpack (an artifact held on the
    cursor is off its hero), then the cursor (`held_artifact`'s type 4 and frame while the screen
    shows, else the default)."""
    lines = []
    for side, index in zip(("left", "right"), heroes):
        hero = mem.hero(index)
        worn = hero["worn"]
        lines += [
            f"{side} army " + " ".join(f"{k}:{t}:{c}" for k, (t, c) in enumerate(hero["slots"])
                                       if t >= 0),
            f"{side} artifacts " + " ".join(f"{p}:{worn[name]}"
                                            for p, name in enumerate(h3mem.ARTIFACT_SLOTS)
                                            if name in worn),
            f"{side} bag " + " ".join(str(a) for a in hero["backpack"]),
        ]
    kind, frame = mem.cursor()[:2]
    lines.append(f"cursor {f'artifact {frame}' if shown and kind == HELD_CURSOR_TYPE else 'default'}")
    return lines


def meeting_ours(entry, png, creature=None):
    """Ours of `entry` (`h3-map-view meeting`, from the engine's view) into `png`: its boxes and
    the facts it printed; its inputs given as on the screen, the park's move after them when the
    pointer is parked (over a box or the hero screen it is theirs). Since T4b2b the pointer's
    place after them (an artifact held drawn there) and the modal creature dialog's picture at
    `creature`."""
    args = [str(MEETING / f"{entry['situation']}.toml"), "--hero", str(entry.get("hero", 0)),
            "--step", entry["step"], "--out", str(png)]
    for step in entry.get("inputs", []):
        args += ["--input", step]
    if meeting_parks(entry) and not entry.get("closed"):
        args += ["--input", f"hover:{CREATURE_PARK[0]},{CREATURE_PARK[1]}"]
    at = meeting_at(entry)
    if at is not None:
        args += ["--pointer", f"{at[0]},{at[1]}"]
    if creature is not None:
        args += ["--shown", f"{creature[0]},{creature[1]}"]
    done = run(MAP_VIEW, "meeting", *args)
    lines = done.splitlines()
    boxes = [[int(v) for v in line.split()[1:]] for line in lines if line.startswith("box ")]
    return boxes, [line for line in lines if not line.startswith("box ")]


def meeting_drawn_digests():
    """drawn.txt's digests by id: `(digest, creature)`, since T4b2b the modal creature dialog's
    picture's [group, frame] at the capture where one shows, else None."""
    path = MEETING / "drawn.txt"
    if not path.exists():
        return {}
    digests = {}
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            ident, digest, *creature = line.split()
            digests[ident] = (digest, [int(v) for v in creature] if creature else None)
    return digests


def write_meeting_digests(digests):
    lines = ["# Ours of each meeting's screen recorded (h3map.py meeting --record): the digest of",
             "# the pixels inside its box (h3map.creature_digest), `<id> <sha256, 16 digits>`;",
             "# since T4b2b once closed of its after lines (`left ...`, `right ...`), and the",
             "# modal creature dialog's picture's group and frame at the capture after it where",
             "# one shows."]
    for i, (d, creature) in sorted(digests.items()):
        tail = f" {creature[0]} {creature[1]}" if creature else ""
        lines.append(f"{i} {d}{tail}")
    (MEETING / "drawn.txt").write_text("\n".join(lines) + "\n")


def meeting_lines_digest(facts):
    """The digest of ours once closed (T4b2b): both heroes' after lines, in order."""
    text = "\n".join(meeting_after_lines(facts))
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def meeting_digest_of(entry, out, creature=None):
    """Ours of `entry` drawn into `out` and its digest inside the meeting's box (the whole screen;
    the cursor's square masked where the pointer shows, `meeting_mask`); once closed (T4b2b) of
    its after lines."""
    boxes, facts = meeting_ours(entry, out / "ours.png", creature)
    if entry.get("closed"):
        return meeting_lines_digest(facts)
    screen = split_masked(h3cap.png565(out / "ours.png"), meeting_mask(entry, facts))
    return creature_digest(screen, boxes[:1])


def drawn_meeting(base, record):
    """`drawn` over the meeting's recordings (E24 M6 T4b1): each drawn by ours, its digest against
    the one kept (`same`, `CHANGED`, or not recorded); with `record` the digests written again.
    Returns the count not the same and the count not drawn."""
    digests = meeting_drawn_digests()
    failed = broken = 0
    for e in meeting_entries():
        kept, creature = digests.get(e["id"], (None, None))
        if kept is None:
            print(f"meeting {e['id']}: not recorded (`meeting --only {e['id']} --record`)",
                  flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            digest = meeting_digest_of(e, out, creature)
        except (RuntimeError, OSError) as err:
            print(f"meeting {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        verdict = "same" if digest == kept else "CHANGED"
        failed += verdict != "same"
        print(f"meeting {e['id']}: {verdict}", flush=True)
        digests[e["id"]] = (digest, creature)
    if record and not broken:
        write_meeting_digests(digests)
    return failed, broken


def run_meeting(rest):
    """`meeting` (E24 M6 T4b1): every recording of clients/map/meeting/set.toml (or one) shown in
    the original and drawn by ours; the box the same, the differing pixels inside it against the
    entry's `differing`; with `--record` ours' digests written (drawn.txt). With `--drawn` ours
    alone against drawn.txt (no Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_MEETING
    drawn_only, record = "--drawn" in rest, "--record" in rest
    digests = meeting_drawn_digests()
    failed = 0
    for e in meeting_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept, creature = digests.get(e["id"], (None, None))
                if kept is None:
                    print(f"{e['id']}: not recorded (`meeting --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                verdict = "same" if meeting_digest_of(e, out, creature) == kept else "CHANGED"
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            for attempt in (1, 2):
                try:
                    cap, boxes, creature, after = meeting_capture(e, out)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            ours_boxes, facts = meeting_ours(e, out / "ours.png", creature)
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        (out / "facts.txt").write_text("\n".join(facts) + "\n")
        # Since T4b2b both heroes' armies and artifacts and the cursor after the inputs: the
        # engine's as the original's records.
        ours_after = after_lines(facts, after, MEETING_AFTER)
        same_after = ours_after == after
        recorded = e.get("differing")
        if e.get("closed"):
            verdict = "ok" if same_after else "CHANGED"
            failed += verdict != "ok"
            print(f"{e['id']}: closed{'' if same_after else f', after {after} (ours {ours_after})'}"
                  f": {verdict}", flush=True)
            if record and same_after:
                digests[e["id"]] = (meeting_lines_digest(facts), None)
            continue
        pointer = meeting_mask(e, facts)
        ours = split_masked(h3cap.png565(out / "ours.png"), pointer)
        cap = split_masked(cap, pointer)
        np.save(out / "cap.npy", cap)
        box = boxes[0]
        x, y, w, h = box
        inside = np.zeros(cap.shape, dtype=bool)
        inside[y:y + h, x:x + w] = True
        differ = (cap != ours) & inside
        n = int(differ.sum())
        same_box = ours_boxes == boxes
        verdict = ("new" if recorded is None and same_after else
                   "ok" if n == recorded and same_box and same_after else "CHANGED")
        failed += verdict != "ok"
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        print(f"{e['id']}: {n} differing{where}, boxes {boxes}"
              f"{'' if same_box else f' (ours {ours_boxes})'}"
              f"{'' if same_after else f', after {after} (ours {ours_after})'}: {verdict}",
              flush=True)
        if record and same_box:
            digests[e["id"]] = (creature_digest(ours, [box]), creature)
    if record:
        write_meeting_digests(digests)
    return 1 if failed else 0


# The spell book on the map opened by the cast button (E24 M6 T5c1, `map-client-sub1`;
# docs/epics/E24-design-m6.md §6.21; the runbook's "The spell book on the map"):
# clients/map/book/set.toml's recordings, each a situation of that folder whose Red's hero `hero`
# (default 0, the hero list's order) is selected, the pointer parked at BOOK_PARK and C pressed
# (the cast button's hotkey: `adventure_cast_open` 0x41C2F0, the book of kind 1), the book waited
# for (its vtable 0x641DCC, `Mem.spell_book`), the clock frozen. Then `inputs` in order as the hero
# screen's (`hover:`, `click:`, `rpress:` last alone, `rclick:` at a point from the book's corner
# (90, 2); `key:<name>`), the frozen clock stepped after each; `pointer` "keep" leaves it at the
# last point (its cursor's square masked), else it is parked again. Since E24 M6 T9 (design-m6
# §6.58) `animated = true` turns the option Animate SpellBook on (0x698788, off in the harness):
# a turn plays its clip (PgTrnLft, PgTrnRgh), and the clock is stepped by `wait:<ms>` alone, 10 ms a
# step; `pointer = "hidden"`: not parked, nothing masked (the clip hides the cursor).
BOOK = CLIENTS / "map/book"
OUT_BOOK = CLIENTS / "out/book"
# The book's box (`spell_book_dialog` 0x59BDF0: (90, 2), 620 x 595).
BOOK_BOX = [90, 2, 620, 595]
# The pointer parked off the book: no item under it.
BOOK_PARK = (790, 595)
BOOK_KEY_NAMES = {"id", "situation", "hero", "inputs", "pointer", "animated", "differing", "why"}
BOOK_VERBS = ("hover", "click", "rpress", "rclick", "key", "wait")
# The book's keys (`spell_book_proc` 0x59D1B4): Enter and Escape close, A and C the bookmarks, the
# arrows the pages and tabs; with the book closed C opens it again (the map's hotkey).
BOOK_KEYS = {"enter": "Return", "escape": "Escape", "a": "a", "c": "c", "left": "Left",
             "right": "Right", "up": "Up", "down": "Down"}
# The spells whose cast opens a target dialog at once (E08 T139a: Dimension Door's
# `door_target_create` 0x4916F0, Scuttle Boat's `scuttle_target_create` 0x491AF0), by its vtable:
# it sets the book's answer (+0x38) to -1 as it opens (observed, `cast-door`). Since E24 M6 T5e
# part B (design-m6 §6.28) Town Portal's town list from Advanced (`town_gate_dialog_create`
# 0x5C1AB0), whose answer is written only at its OK or Cancel.
BOOK_TARGETS = {h3mem.DOOR_TARGET_VTABLE: 8, h3mem.SCUTTLE_TARGET_VTABLE: 1,
                h3mem.TOWN_GATE_VTABLE: 9}


def book_point(step):
    """An input's point on the screen (`<verb>:<x>,<y>`, from the book's corner)."""
    _, _, spot = step.partition(":")
    x, y = (int(v) for v in spot.split(","))
    return BOOK_BOX[0] + x, BOOK_BOX[1] + y


def book_held(entry):
    """Whether `entry`'s last input is a right press, held to the capture: its box hides the
    cursor."""
    inputs = entry.get("inputs", [])
    return bool(inputs) and inputs[-1].startswith("rpress:")


def book_pointer(entry):
    """The pointer kept after `entry`'s inputs (`pointer = "keep"`: the last point on the screen),
    its cursor's square masked; else None."""
    points = [s for s in entry.get("inputs", []) if not s.startswith(("key:", "wait:"))]
    if entry.get("pointer", "park") == "keep" and points:
        return book_point(points[-1])
    return None


def book_parks(entry):
    """Whether the pointer is parked again after `entry`'s inputs: after any but a right press held
    to the capture, unless it is kept."""
    return bool(entry.get("inputs")) and entry.get("pointer", "park") == "park" and \
        not book_held(entry)


def book_entries(only=None):
    """The recordings of clients/map/book/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((BOOK / "set.toml").read_text())["book"]
    for e in entries:
        extra = set(e) - BOOK_KEY_NAMES
        if extra:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}")
        steps = e.get("inputs", [])
        for k, step in enumerate(steps):
            verb, _, spot = step.partition(":")
            if verb == "wait":
                if not e.get("animated") or not spot.isdigit() or int(spot) % 10:
                    raise ValueError(f"{e['id']}: `{step}`: an animated entry's wait, tens of ms")
                continue
            if verb not in BOOK_VERBS or (spot not in BOOK_KEYS if verb == "key"
                                          else len(spot.split(",")) != 2):
                raise ValueError(f"{e['id']}: `{step}` is no input")
            if verb == "rpress" and k + 1 != len(steps):
                raise ValueError(f"{e['id']}: `{step}`: a right press comes last")
        if e.get("pointer", "park") not in ("park", "keep", "hidden"):
            raise ValueError(f"{e['id']}: `pointer` is park, keep or hidden")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no spell book `{only}` in clients/map/book/set.toml")
    return entries


def book_dialog(mem):
    """The open spell book's dialog: the topmost or one under it (a box over the book, the book
    over the hero screen; H3API's lastDlg, the dialog's +0xC, `Mem.dialog_under`), None once it
    closed."""
    shown = mem.dialog()
    at = shown["at"] if shown else 0
    for _ in range(4):
        if not at:
            return None
        if mem.u32(at) == h3mem.SPELL_BOOK_VTABLE:
            return at
        at = mem.u32(at + 0xC)
    return None


def book_top(mem):
    """The topmost dialog's box while the book shows (the book's, or a box's over it), None once
    the book closed (the map's own dialog on top, or what a cast opened)."""
    if book_dialog(mem) is None:
        return None
    return list(mem.dialog()["box"])


def book_places(mem):
    """The open book's places' spells as ours prints them (`places <spell or -> ...`: the dialog's
    +0x7C, E08 T139a; under a box over it too), None once it closed."""
    at = book_dialog(mem)
    if at is None:
        return None
    spells = struct.unpack(f"<{h3mem.BOOK_PLACES}i",
                           mem.read(at + h3mem.BOOK_PLACE_SPELLS, 4 * h3mem.BOOK_PLACES))
    return "places " + " ".join("-" if s < 0 else str(s) for s in spells)


def book_capture(entry, out):
    """One recording (E24 M6 T5c1): the situation staged, Red's hero `hero` selected, the pointer
    at BOOK_PARK and C pressed: the book waited for, the clock frozen; each input given (the mouse
    moved to its point) and the frozen clock stepped after it, a press's or a key's box waited for
    after the last (none: it shows nothing), C's reopening waited for; the boxes kept as a stack
    (the book's, then a box over it; none while the book is closed); then the pointer parked
    again unless it is kept or held; the screen dumped (`book.xwd`). Returns the screen, its boxes
    and the after lines (each spell a click closed the book on, `cast <spell>`; the book's places
    while it shows)."""
    path = BOOK / f"{entry['situation']}.toml"
    game, mem, _, _ = stage(path, out)
    held = []
    try:
        player = mem.player(mem.current_player())
        index = player["heroes"][entry.get("hero", 0)]
        h3adv.select(game, mem, mem.hero(index)["name"])
        game.move(*BOOK_PARK)
        time.sleep(0.3)
        game.key("c", 0.5)
        h3adv.wait_for(mem.spell_book, lambda: f"{entry['id']}: the spell book ({mem.dialog()})",
                       limit=15.0)
        time.sleep(0.5)
        game.clock("freeze")
        creature_settle(game)
        box = book_top(mem)
        if box != BOOK_BOX:
            raise RuntimeError(f"{entry['id']}: the book's box {box}, not {BOOK_BOX}")
        boxes, casts = [box], []
        steps = entry.get("inputs", [])
        animated = entry.get("animated", False)
        if animated:
            mem.write_u32(h3mem.ANIMATE_SPELLBOOK, 1)
        for k, step in enumerate(steps):
            verb, _, arg = step.partition(":")
            if verb == "wait":
                for _ in range(int(arg) // 10):
                    game.clock("step 10")
                continue
            before = book_top(mem)
            if verb == "key":
                game.key(BOOK_KEYS[arg], 0.5)
                if before is None and arg == "c":
                    # The map's C: the book opened again.
                    h3adv.wait_for(mem.spell_book,
                                   lambda: f"{entry['id']}: the book again ({mem.dialog()})",
                                   limit=10.0)
            else:
                x, y = book_point(step)
                game.move(x, y)
                if animated:
                    time.sleep(0.3)
                else:
                    creature_settle(game)
            if verb == "click":
                game.click(x, y, 0.5)
            elif verb == "rpress":
                h3drive.run("xdotool", "mousedown", "3")
                held.append(3)
            elif verb == "rclick":
                h3drive.run("xdotool", "click", "3")
                time.sleep(0.5)
            if verb == "hover" or animated:
                # (An animated entry's clock steps by its waits alone.)
                continue
            if k + 1 == len(steps):
                # The last press's or key's box waited for (none: it shows nothing).
                ends = time.monotonic() + HERO_BOX_WAIT
                while time.monotonic() < ends and book_top(mem) == before:
                    time.sleep(0.1)
            creature_settle(game)
            top = book_top(mem)
            if verb == "click" and before is not None and top is None:
                # The book closed by the click: a spell it answered (the window manager's +0x38,
                # which a cast's target dialog sets to -1 as it opens: then the spell whose target
                # dialog is on top) or its close (0x7801).
                answer = BOOK_TARGETS.get((mem.dialog() or {}).get("vtable"),
                                          mem.modal_answer())
                if 0 <= answer < 70:
                    casts.append(f"cast {answer}")
            if top is None:
                boxes = []
            elif top in boxes:
                del boxes[boxes.index(top) + 1:]
            else:
                boxes.append(top)
        if book_parks(entry):
            game.move(*BOOK_PARK)
            if animated:
                game.clock("step 10")
            else:
                creature_settle(game)
        # The screen settled first: after a clip's last step the page's spells follow its drawing.
        cap = game.settled()
        places = book_places(mem)
        after = casts + ([places] if places else [])
        game.dump(out / "book.xwd")
        if not np.array_equal(h3drive.xwd565((out / "book.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
    finally:
        for button in held:
            h3drive.run("xdotool", "mouseup", str(button))
        game.stop()
    return cap, boxes, after


def book_ours(entry, png):
    """Ours of `entry` (`h3-map-view book`, the engine's facts) into `png`: its boxes and the
    lines it printed; its inputs given as points on the screen, the park's move after them when
    the pointer is parked (over a box it is the box's)."""
    args = [str(BOOK / f"{entry['situation']}.toml"), "--hero", str(entry.get("hero", 0)),
            "--out", str(png)]
    if entry.get("animated"):
        args.append("--animated")
    for step in entry.get("inputs", []):
        if step.startswith(("key:", "wait:")):
            args += ["--input", step]
            continue
        x, y = book_point(step)
        args += ["--input", f"{step.partition(':')[0]}:{x},{y}"]
    if book_parks(entry):
        args += ["--input", f"hover:{BOOK_PARK[0]},{BOOK_PARK[1]}"]
    lines = run(MAP_VIEW, "book", *args).splitlines()
    boxes = [[int(v) for v in line.split()[1:]] for line in lines if line.startswith("box ")]
    return boxes, [line for line in lines if not line.startswith("box ")]


def book_drawn_digests():
    """drawn.txt's digests by id."""
    path = BOOK / "drawn.txt"
    if not path.exists():
        return {}
    return dict(line.split()[:2] for line in path.read_text().splitlines()
                if line and not line.startswith("#"))


def write_book_digests(digests):
    lines = ["# Ours of each spell book recorded (h3map.py book --record): the digest of the",
             "# pixels inside its boxes (h3map.creature_digest; the cursor's square masked where",
             "# the pointer is kept), `<id> <sha256, 16 digits>`."]
    lines += [f"{i} {d}" for i, d in sorted(digests.items())]
    (BOOK / "drawn.txt").write_text("\n".join(lines) + "\n")


def book_digest_of(entry, out):
    """Ours of `entry` drawn into `out` and its digest inside its boxes."""
    boxes, _ = book_ours(entry, out / "ours.png")
    screen = split_masked(h3cap.png565(out / "ours.png"), book_pointer(entry))
    return creature_digest(screen, boxes)


def drawn_book(base, record):
    """`drawn` over the spell book's recordings (E24 M6 T5c1): each drawn by ours, its digest
    against the one kept (`same`, `CHANGED`, or not recorded); with `record` the digests written
    again. Returns the count not the same and the count not drawn."""
    digests = book_drawn_digests()
    failed = broken = 0
    for e in book_entries():
        kept = digests.get(e["id"])
        if kept is None:
            print(f"book {e['id']}: not recorded (`book --only {e['id']} --record`)", flush=True)
            failed += 1
            broken += 1
            continue
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            digest = book_digest_of(e, out)
        except (RuntimeError, OSError) as err:
            print(f"book {e['id']}: the viewer failed ({last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        verdict = "same" if digest == kept else "CHANGED"
        failed += verdict != "same"
        print(f"book {e['id']}: {verdict}", flush=True)
        digests[e["id"]] = digest
    if record and not broken:
        write_book_digests(digests)
    return failed, broken


def run_book(rest):
    """`book` (E24 M6 T5c1): every recording of clients/map/book/set.toml (or one) shown in the
    original and drawn by ours; the boxes the same, the differing pixels inside them against the
    entry's `differing`, the book's places the same; with `--record` ours' digests written
    (drawn.txt). With `--drawn` ours alone against drawn.txt (no Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_BOOK
    drawn_only, record = "--drawn" in rest, "--record" in rest
    digests = book_drawn_digests()
    failed = 0
    for e in book_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if drawn_only:
                kept = digests.get(e["id"])
                if kept is None:
                    print(f"{e['id']}: not recorded (`book --only {e['id']} --record`)",
                          flush=True)
                    failed += 1
                    continue
                verdict = "same" if book_digest_of(e, out) == kept else "CHANGED"
                failed += verdict != "same"
                print(f"{e['id']}: {verdict}", flush=True)
                continue
            for attempt in (1, 2):
                try:
                    cap, boxes, after = book_capture(e, out)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            ours_boxes, facts = book_ours(e, out / "ours.png")
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        (out / "facts.txt").write_text("\n".join(facts) + "\n")
        pointer = book_pointer(e)
        ours = split_masked(h3cap.png565(out / "ours.png"), pointer)
        cap = split_masked(cap, pointer)
        np.save(out / "cap.npy", cap)
        inside = np.zeros(cap.shape, dtype=bool)
        for x, y, w, h in boxes:
            inside[y:y + h, x:x + w] = True
        differ = (cap != ours) & inside
        n = int(differ.sum())
        same_box = ours_boxes == boxes
        ours_after = [f for f in facts if f.startswith(("places ", "cast "))]
        same_after = ours_after == after
        recorded = e.get("differing")
        verdict = ("new" if recorded is None and same_after else
                   "ok" if n == recorded and same_box and same_after else "CHANGED")
        failed += verdict != "ok"
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        print(f"{e['id']}: {n} differing{where}, boxes {boxes}"
              f"{'' if same_box else f' (ours {ours_boxes})'}"
              f"{'' if same_after else f', after {after} (ours {ours_after})'}: {verdict}",
              flush=True)
        if record and same_box:
            digests[e["id"]] = creature_digest(ours, boxes)
    if record:
        write_book_digests(digests)
    return 1 if failed else 0


def help_of(name):
    """What this module's text says of the subcommand `name`; all of it for none of its own."""
    head, *parts = __doc__.split("\n  h3map.py ")
    own = [p for p in parts if p.split(None, 1)[0] == name]
    return "\n".join("  h3map.py " + p for p in own) if own else __doc__


def main(args):
    # Asked before any subcommand, which takes its ids by hand: `meeting --help` ran its whole set.
    if "-h" in args or "--help" in args:
        print(help_of(args[0]))
        return 0
    if args[:1] == ["still"] and len(args) >= 2:
        out = args[args.index("--out") + 1] if "--out" in args else None
        n, compared, where = still(args[1], out, "--keep" in args)
        print(f"differing: {n} of {compared} unmasked pixels{where}")
        return 1 if n else 0
    if args[:1] == ["set"]:
        return run_set(args[1:])
    if args[:1] == ["drawn"]:
        return run_drawn(args[1:])
    if args[:1] == ["frames"]:
        return run_frames(args[1:])
    if args[:1] == ["engine"]:
        return run_engine(args[1:])
    if args[:1] == ["town"]:
        return run_town(args[1:])
    if args[:1] == ["town-frames"]:
        return run_town_frames(args[1:])
    if args[:1] == ["hall"]:
        return run_hall(args[1:])
    if args[:1] in (["fort"], ["guild"]):
        return run_window(args[1:], args[0])
    if args[:1] == ["thieves"]:
        return run_thieves(args[1:])
    if args[:1] == ["creature"]:
        return run_creature(args[1:])
    if args[:1] == ["split"]:
        return run_split(args[1:])
    if args[:1] == ["army"]:
        return run_army(args[1:])
    if args[:1] == ["recruit"]:
        return run_recruit(args[1:])
    if args[:1] == ["university"]:
        return run_university(args[1:])
    if args[:1] == ["hill-fort"]:
        return h3hillfort.run(sys.modules[__name__], args[1:])
    if args[:1] == ["quest-log"]:  # E24 L9 (h3quests.py)
        import h3quests
        return h3quests.run(sys.modules[__name__], args[1:])
    if args[:1] == ["overview"]:  # E24 L10 (h3overview.py)
        return h3overview.run(sys.modules[__name__], args[1:])
    if args[:1] == ["start"]:  # E24 M6 T9 (h3start.py)
        import h3start
        return h3start.run(sys.modules[__name__], args[1:])
    if args[:1] == ["market"]:
        return run_market(args[1:])
    if args[:1] == ["altar"]:  # E24 M6 T6f (h3altar.py)
        import h3altar
        return h3altar.run_altar(args[1:])
    if args[:1] == ["tavern"]:
        return run_tavern(args[1:])
    if args[:1] == ["hero"]:
        return run_hero(args[1:])
    if args[:1] == ["meeting"]:
        return run_meeting(args[1:])
    if args[:1] == ["book"]:
        return run_book(args[1:])
    if args[:1] == ["screens"]:
        import h3screens  # E24 L8: a module of its own, which reads this one

        return h3screens.run_screens(args[1:])
    if args[:1] == ["world"]:
        import h3world  # E24 M6 T6g: a module of its own, which reads this one

        return h3world.run_world(args[1:])
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
