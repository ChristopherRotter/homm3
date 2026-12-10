#!/usr/bin/env python3
"""The adventure map in the capture harness (E17 M2 T6, *provisional*; clients/capture/README.md,
"Experiments on the adventure map"): agents play the domain lanes' experiment batches in the
original themselves (docs/experiments/README.md). A hot-seat game with every player human, heroes
selected from the hero list, tiles clicked twice (the first click shows the path, the second
walks), turns ended; what the batch asks is read from the game's memory (h3mem.py), never from
the screen.

  h3adv.py batch <recipe.toml> [--map <map.h3m>] [--out <dir>]
                            plays a batch: compiles its spec (h3-experiment) into the map and the
                            blank results template unless --map is given, checks the map's stamp,
                            starts the map in hot seat and runs the recipe's steps; writes
                            <dir>/<batch>.md (the template filled in), <dir>/steps.jsonl (every
                            step's observation) (default <dir>: clients/out/batches/<batch>)
  h3adv.py compare <ours.md> <theirs.md>
                            the record lines of two filled templates side by side: each field
                            and table row the same or different
  h3adv.py learn-button <name> <x0,y0,x1,y1> [<dump.xwd>]
                            records the button shown in the box now (or in the dump) as
                            [button.<name>] in screens.toml: 12 probes relative to its top-left
                            corner (numbers only)

A recipe (clients/capture/batches/): `spec` (the batch's spec, from the repository's root),
`players` (the hot-seat names, one per human colour from red on) and `[[step]]`s, each either
`end_turn = true` or a hero's: `encounter` (the template's section), `hero` (its name on the map),
`walk = [x, y]` (click the tile twice: a walk, or a visit to what stands there), `equip = {
"<artifact>" = "<slot>" }` (put on from the backpack in the hero screen, E08 T37a) or `screen =
"hero"` (E08 T47a; without any of them the step only reads), `actions = [{ click = [<item>, …] |
right = "<item>" | slider = "max", answer, record, note }]` (E08 T47a: played in the hero
screen, or in the exchange or army dialog a walk opens; items by name, SCREEN_ITEMS), `record = { "<field, table row or `<row> | <column>`>" =
"<observation>" }` and `expect = { marks = <n>, path = "green" | "red" }` (a difference goes into
the encounter's "anything odd"). Observations (the README's table): arrived, moved (yes/no), mark
(the target's mark at the first click: green, red or none), marks (their number), points (the
points left), points_if_moved, resource:<name>, explored:x,y[:colour] (E08 T37a), hero:<detail>, …
Since E08 T57 (batch E7): `choice` (a choice between two pictures: left or right), `once` (the
first click only), `days` (wait for the hero's next turns), `each` with `walk = "each"` and
`select` (a grid of tiles), a list of observations per field, `+<field>`, `[[require]]` (a new game
started again until its draws hold an artifact in each grid), and the observations word:x,y,
object:x,y, choice, message_pictures, level_up_dialogs, treasury, offering:<skill>, map_kind,
opening:rows, morale:start, luck:start (the README's "Rewards on the map"). Since E08 T68a
(batch E8a): `key` (a key pressed for the selected hero), `again_if = { marks = <n> }` (the second
click only after that many marks), `only_if = "aboard"`, and the observations boat, boat[<hero>],
boat:x,y, boats:used, drawn, opening:field, battlefield:ship, blocked, again, key and a Flotsam's
object:x,y (the README's "Boats and the sea"). Since E08 T79b (batch E9b): `gold = true` (the
starting bonus Gold), an end-turn step's `record` and `note` (the new turn's messages), a repeated
row label `<label>#<n>`, and the observations income, gardens, growth:x,y, gain and the weekly
objects' object:x,y, through a hero on the entrance (the README's "The day's start"). Since E09
T3b (batch TWN-1): `new_game = true` (the map started anew), a battle table's list of creatures,
a literal ending in `: ` labelling the value after it, the town screen (noted and closed), and
the observations town:x,y:<part>, towns:every_vs_built, towns:owned_garrisons,
hero:slot:<n>, opening:slot:<n>:<side>, town_screen and unknown_screens (the README's "Towns").
Since E08 T90 (batches E10a, E10b): the hire dialog as a screen (`click = ["max", "recruit"]`,
`amount = <n>`), a step's `hint = [x, y]` and `popup = [x, y]`, a computer player's turn waited out
by `end_turn`, and the observations dwelling:x,y, teams, objects:x0,y0:x1,y1, access:x0,y0:x1,y1,
camp:x,y, hire[:opening|after][:<part>], hint, popup, hint:raw, opening:defender and ai_turns (the
README's "Dwellings, the hire dialog and a computer player's turn"). Since E08 T100a (batch E11a):
a step's `replay` (Replay Opponent Turn on the frozen clock) and `at_opening`, `only_if = { at =
[x, y] }`, `again_if = { marks = "any" }`, a `key` step's `answer` and `battle`, and the
observations replay, replay:views, replay:watched, replay:options, view:before, view:after,
view:size, explored:x0,y0..x1,y1, at_opening:<observation>, battles, exchange, army:rows and
hero:in_boat (the README's "Teleporters and Replay Opponent Turn"). Since E09 T14b (batch TWN-2):
a walk's `actions` on the town screen, the actions `hall = true` and `slot = <building id>`, the
hall and a building's dialog as screens (`click = ["build"]`), and the observations
town:x,y:mark, hall:slot:<id>, build:button, build:text and screen (the README's "Towns").
Since E08 T110 (batches E12a, E12b): a garrison's exchange as a screen (`garrison`), an action's
`row:` and `+` fields, the battle plan `{ book = "<spell>", then }`, a step's `cast`, a list of
`hint` tiles, `skip_quietly`, an end-turn step's `to_day`, the hero screen's `morale` and `luck`,
and the observations garrison:x,y[:part], garrison_dialogs, bar:selected[:before], bar:clicks,
creature_windows, anti_magic, book:<side>, fountain:x,y, spring:x,y, hero:bit:<n>,
hero:word:<offset>, cast, hints, popup:lines and dialog:items|boxes (the README's "Garrisons and
the bonus visitables"). Since E08 T120 (batch E13): a `[[require]]`'s `bank`, a recipe's `starts`,
a step's `walk = "pick"` with `pick`, the battle plan `{ shoot, then }`, `only_if`'s
`points_at_least`, and the observations bank:x,y[:part], starts, pick, order, order:rows,
questions:at, opening:cover, opening:cover_rows, opening:machines, opening:shots, shoot[:part],
hero:backpack:classes and hero:artifacts:classes (the README's "Creature banks"). Since E08
T139a (batch E15): a `cast`'s spell found by name in the book (`button`, `hover`, `target`,
`targets`, `cancel`: a target dialog played, its cursor, tile and accept flag read), a list of
`popup` tiles, and the observations cast:<part>, hero:facing, hero:doors, hero:fly,
hero:water_walk, hero:scrolls, hero:name, hero:byte:<offset>, path_order, explored_in and popups
(the README's "Casts on the adventure map"). Since E08 T139a (batch E15c): a recipe's `boats` (the
boats by name), the steps `save = "<name>"` and `load = "<name>"` (a save from play and its load
in one batch), and the observations boat:<name>[:<part>], boats, boats:beside, saved and loaded
(the README's "Casts on the adventure map"). Since E09 T64 (batch TWN-7): the creature dialog's
`upgrade` and the observations hero:visited_towns, town:x,y:pond, town:x,y:index,
explored_disc:x,y,r, movement_table, message_numbers and creature:upgrade (the README's reads
table); the town screen's bars' stacks, the step `screen = "kingdom"` (the Kingdom Overview), a
step's `marks` write, and the observations message_gains, question_pictures, creature:dismiss,
creature:offered and item:<id> (the README's "The town's upgrade and the Kingdom Overview").
Since E10 T11 (batch GAM-2f to -2l): one player's name plays a single scenario, a `new_game`
step's own `players`, `difficulty` and `gold`, the steps `info = "<name>"` (the scenario's
information) and `score = "<name>"` (the score screen and the high score's entry), a step's
`grail` write, `walk = "hero:<name>"`, and the observations game:conditions, game:grail, score,
info:marks, info:texts, info:vtable and info:dump (the README's "The conditions, the scenario's
information and the score"). Since E09 T75 (batch TWN-8b): the puzzle window (a first obelisk
visit's, after ADVEVENT 96) read and closed in a walk, a hero step's `puzzle = true` (the
Adventure Options' Puzzle Map, read and closed), and the observations obelisks[:count|marks],
obelisks:visited[:<colour>], game:factions, puzzle[:<part>], puzzles, puzzle_mask and
puzzle_bonus[:<colour>] (the README's "The Obelisks and the puzzle map"). Since E09 T75 (batch
TWN-8c): a hero step's `dig = true` (the Adventure Options' Dig) or `dig = "key"` (D), and the
observations dig, dig:hole_before, hole[:x,y[,level]], tile_objects:x,y[,level] (a tile's draw
list), shown:morale and shown:luck (the hero screen's pictures) and held_artifact; a morale or
luck window's line of a building (BLDGSPEC) named in popup:lines, the find's boxes by their
records (GENRLTXT 59 with the name appended, the ARTRAITS description) and a tavern offer clicked
by its hero's name (`offer:<hero>`) (the README's "The dig and the Grail").

Library use: to_hot_seat, dismiss, end_turn, select, centre, hover, walk, observe,
open_hero_screen, equip; since E08 T47a screen_kind, click_item, right_click, run_actions,
hero_screen; since E08 T57 object_text, held_artifact, choice_sides, pictures_text, expand. Needs a game
set up by setup.sh (Show Route on), numpy, xdotool and the rights to read the game's memory.
"""

import gzip
import json
import re
import struct
import subprocess
import sys
import time
import tomllib
import zlib
from datetime import date
from pathlib import Path

import numpy as np

import h3drive
import h3lod
import h3mem
from h3drive import ROOT, Game

# -- coordinates (800 x 600; the README's table) --------------------------------------------------
MULTIPLAYER = (640, 185)  # new game menu
HOT_SEAT = (580, 152)  # the multiplayer dialog's first button
NAME_FIELDS = (400, 186, 30)  # the hot-seat names: x, the first field's y, the step
NAMES_OK = (340, 444)
BEGIN = (497, 553)  # scenario list
# The advanced options' turn duration (E24 M5 T5; E27 design §3.13): the bar's left arrow, and
# its value at a new game's start (turndur.txt's record 10, Unlimited).
DURATION_LEFT, DURATION_UNLIMITED = (66, 565), 10
DIFFICULTY_BUTTONS = (521, 478, 32)  # the scenario list's player difficulty: Easy's centre, the step
PARK = (700, 300)  # over the right panel: no edge scrolls, no tile hovered
HERO_LIST = (638, 227, 32, 5)  # the hero list's portraits: x, the first one's y, the step, rows
LIST_UP, LIST_DOWN = (638, 203), (638, 379)  # the hero list's arrows (E17 H2)
TOWN_LIST = (771, 227, 32, 5)  # the town list's pictures (E24 M3 T4a), as HERO_LIST
TOWN_UP, TOWN_DOWN = (771, 203), (771, 379)  # the town list's arrows
MAP_AREA = (8, 8, 18, 17)  # the map's screen area: its top-left, the tiles across and down
TILE = 32
RADAR = (630, 26, 144)  # the minimap: its top-left and side in pixels
LEVEL_BUTTON = (725, 211)  # the panel's surface/underground button (E17 H2)
CENTRE = (9, 8)  # a minimap click puts the clicked tile here in the view
QUIET = 1.5  # seconds without a change: a walk or a visit is over
AI_TURN_LIMIT = 240  # seconds a computer player's turn may take before the batch stops (E08 T90)
STRANGE = 30  # seconds on an unknown screen without a dialog: the batch stops
ENDED_QUIET = 3  # E10 T5a: seconds off the map once the scenario ended: the step ends there
ENDED_SKIP = "not played: the scenario ended"  # E10 T11: the steps after the end (a new game's
# step plays again)


def stamp(spec_path):
    """The spec's stamp (h3_experiment::stamp): the CRC-32 of its text, Windows line endings made
    Unix ones."""
    text = Path(spec_path).read_bytes().replace(b"\r\n", b"\n")
    return f"{zlib.crc32(text) & 0xFFFFFFFF:08x}"


# -- screens and buttons ---------------------------------------------------------------------------
def find_button(game, name, pix=None):
    """The top-left corners of every place the button `name` shows (screens.toml, [button])."""
    probes = game.screens["button"][name]["probes"]
    pix = game.pixels() if pix is None else pix
    dx0, dy0, v0 = probes[0]
    ys, xs = np.nonzero(pix == v0)
    height, width = pix.shape
    found = []
    for y, x in zip(ys - dy0, xs - dx0):
        if all(0 <= y + dy < height and 0 <= x + dx < width and pix[y + dy, x + dx] == v
               for dx, dy, v in probes):
            found.append((int(x), int(y)))
    return found


def click_button(game, name, at):
    width, height = game.screens["button"][name]["size"]
    game.click(at[0] + width // 2, at[1] + height // 2, 0.5)
    game.move(*PARK)


def dismiss(game, quiet=1.5, limit=60.0, mem=None, events=None):
    """Clicks every dialog's OK until none shows for `quiet` seconds on the adventure map;
    returns how many it clicked. With `mem` and `events` (E08 T79b, batch E9b's timed events at a
    turn's start) each message's record and pictures go into events["messages"] and
    events["message_pictures"] before its OK."""
    clicked, since, end = 0, time.monotonic(), time.monotonic() + limit
    known = since  # E10 T11: the last time the map showed (scenario_over)
    while time.monotonic() < end:
        pix = game.settled()
        found = find_button(game, "ok", pix)
        if found and events is not None and mem is not None and mem.scenario_end()[0] \
                and screen_kind(mem) != "message":
            found = None  # E10 T11: the shell's won or lost screen is not clicked
        on_map = game.matches("adventure", pix)
        if on_map:
            known = time.monotonic()
        if found:
            if events is not None and mem.dialog():
                events["messages"].append(message_record(mem))
                events["message_pictures"].append(pictures_text(mem))
            click_button(game, "ok", found[0])
            clicked, since = clicked + 1, time.monotonic()
        elif not on_map:
            since = time.monotonic()
            # E10 T11 (batch GAM-2): a goal met at a turn's start ends the scenario there.
            if events is not None and mem is not None and scenario_over(game, mem, events, known):
                return clicked
        elif time.monotonic() - since >= quiet:
            return clicked
        time.sleep(0.1)
    bad = game.out / "not-dismissed.xwd"
    game.dump(bad)  # E08 T57: what showed, for the record
    raise TimeoutError(f"dialogs keep coming or the adventure map does not show (the display: "
                       f"{bad})")


# -- the game's start and turns ----------------------------------------------------------------
def to_hot_seat(game, names, difficulty="normal", gold=False, seed=None, duration=None,
                begin=True, starts=None, pick=None, shipped=False):
    """From the start to the first human's adventure map of the only map in Maps/, every name a
    human player (hot seat, at least two; colours from red on, as the map allows them), the
    players' difficulty chosen in the scenario list (E17 H1; its default Normal); with `gold`
    (the battle recipes, E17 M5 T8a) the named players' starting bonus Gold, else random (since
    E24 M5 T5 a number: that many players' rows, as `h3drive.to_scenario`'s). Since E24 M5 T5
    (design §5.31, the map's hot-seat sequences): `seed` seeds the game's generator just before
    Begin (as `h3drive.to_scenario`'s), `duration` is the turn's duration (turndur.txt's record
    0 to 10, the advanced options' bar: its left arrow pressed from 10, Unlimited, the new game's
    default; the game's +0x1F843 holds it once begun, `Mem.turn_duration`), and with `begin`
    false it stops on the scenario list before Begin (the caller begins). Since E10 T16 (batch
    GAM-3): `pick` selects maps in the scenario list in turn, each with its own `start` pressed
    (`scenario_picks`), `starts` presses each named colour's bonus and handicap
    (`h3drive.choose_starts`; `[[map.start]]`'s shape) after the difficulty, the choices read
    before Begin kept (CHOSEN), and `shipped` (a shipped map) clicks its first boxes away."""
    if duration is not None and duration not in range(DURATION_UNLIMITED + 1):
        raise ValueError(f"a turn duration from 0 to {DURATION_UNLIMITED}, not {duration!r}")
    if len(names) == 1:
        # E10 T11 (batch GAM-2f to -2l): one name plays a single scenario (the hot seat's OK
        # waits for two names, E27 design §2.7): its human the first colour a human may play
        # (red), the others the computer's; no turn box at its start.
        if duration is not None or seed is not None or not begin:
            raise ValueError("a single scenario takes no `duration`, `seed` or `begin`")
        single_scenario(game, difficulty, gold, starts, pick, shipped)
        return
    game.wait("main_menu", 90)
    game.click(640, 75, 1.0)  # New Game
    game.wait("new_game_menu")
    game.click(*MULTIPLAYER, 1.0)
    game.wait("multiplayer")
    game.click(*HOT_SEAT, 1.0)
    game.wait("hotseat_names")
    x, y, step = NAME_FIELDS
    for i, name in enumerate(names):
        if i:
            game.click(x, y + step * i, 0.3)
        h3drive.run("xdotool", "type", "--delay", "50", name)
    game.click(*NAMES_OK, 1.0)
    game.wait("scenario_list")
    opened = scenario_choices(game, difficulty, gold, len(names), starts, pick)
    if duration is not None and duration != DURATION_UNLIMITED:
        if not opened:  # gold_bonus or the starts opened the advanced options already
            game.click(*h3drive.ADVANCED_OPTIONS, 1.0)
        for _ in range(DURATION_UNLIMITED - duration):
            game.click(*DURATION_LEFT, 0.4)
    if seed is not None:
        game.seed(seed)
    if not begin:
        return
    game.click(*BEGIN, 1.0)
    game.move(*PARK)
    game.wait("turn_dialog", 60)
    dismiss(game)


# E10 T16 (batch GAM-3): the scenario screen's choices as read right before Begin, the last
# game's (`start:chosen`): the selected map's names and colours, every colour's records.
CHOSEN = [None]


def scenario_choices(game, difficulty, gold, players, starts=None, pick=None):
    """E10 T16: the scenario list's choices before Begin: each `pick` entry's map selected
    (`h3drive.select_map`) and its own `start` pressed (batch GAM-3-3: Arrogance on Artifact,
    then Rebellion), the difficulty, `gold` (`h3drive.gold_bonus`, its rows; not with `pick` or
    `starts`) or the `starts` (`h3drive.choose_starts`); the records read then kept (CHOSEN).
    Returns whether the advanced options are shown."""
    if gold and (starts or pick):
        raise ValueError("`gold` with `start` or `pick`: name the gold in `start` instead")
    opened = False
    for entry in pick or []:
        if set(entry) - {"map", "start"} or "map" not in entry:
            raise ValueError(f"a `pick` entry {entry!r}: `map` and, optional, `start`")
        h3drive.select_map(game, entry["map"])  # ends with the advanced options shown
        opened = True
        if entry.get("start"):
            h3drive.choose_starts(game, entry["start"], opened=True)
    x, y, step = DIFFICULTY_BUTTONS
    game.click(x + step * h3mem.DIFFICULTIES.index(difficulty), y, 0.6)
    if gold:
        h3drive.gold_bonus(game, players if gold is True else gold)
        opened = True
    if starts:
        h3drive.choose_starts(game, starts, opened=opened)
        opened = True
    CHOSEN[0] = None
    if starts or pick:
        mem = h3mem.Mem()
        CHOSEN[0] = {**h3mem.scenario_selected(mem), "records": h3mem.scenario_records(mem)}
        mem.file.close()
    return opened


def single_scenario(game, difficulty, gold, starts=None, pick=None, shipped=False):
    """E10 T11: New Game, Single Scenario, the scenario list's difficulty, with `gold` the human's
    starting bonus Gold (its row, the first), Begin, the adventure map (h3drive.to_scenario's
    clicks with the difficulty chosen). Since E10 T16 (batch GAM-3) the maps `pick` selects and
    the `starts` pressed as to_hot_seat's (scenario_choices), and a shipped map's first boxes
    clicked away (`shipped`: its opening message, a day-1 event)."""
    game.wait("main_menu", 90)
    game.click(640, 75, 1.0)  # New Game
    game.wait("new_game_menu")
    game.click(640, 75, 1.0)  # Single Scenario
    game.wait("scenario_list")
    scenario_choices(game, difficulty, gold, 1, starts, pick)
    game.click(*BEGIN, 1.0)
    game.move(*PARK)
    if shipped:
        wait_for(lambda: game.matches("adventure_map", game.settled())
                 or find_button(game, "ok"), "the adventure map or a box", 60.0)
        dismiss(game)
    else:
        game.wait("adventure_map", 60)
    time.sleep(1.0)


def scenario_over(game, mem, events, known):
    """E10 T11 (batch GAM-2): the scenario's end outside a walk (an End Turn's, a turn start's, a
    town step's), as a walk notes it (E10 T5a): the end flag 0x6972B8 set and the map gone for
    ENDED_QUIET s since `known` (the last time it showed): the screen dumped (`ended.xwd`) and
    events["ended"] noted (`result <n> (the display: …)`). Whether it ended."""
    if time.monotonic() - known <= ENDED_QUIET or not mem.scenario_end()[0]:
        return False
    game.dump(game.out / "ended.xwd")
    events["ended"] = f"result {mem.scenario_end()[1]} (the display: <out>/ended.xwd)"
    return True


def map_or_end(game, mem, events, limit=10.0):
    """E10 T11 (batch GAM-2): after a screen closed outside a walk (a town step's): waits for the
    adventure map; a box that comes is recorded (`messages`, `order`: pass_dialogs) and its OK
    clicked; the scenario's end (scenario_over) ends the wait too. Whether it ended."""
    end, known = time.monotonic() + limit, time.monotonic()
    while time.monotonic() < end:
        kind = screen_kind(mem)
        if kind == "message":
            pass_dialogs(game, mem, events, "no", None)
            known = time.monotonic()
            continue
        if kind == "map" and game.matches("adventure", game.pixels()):
            return False
        if scenario_over(game, mem, events, known):
            return True
        time.sleep(0.1)
    bad = game.out / "not-adventure.xwd"
    game.dump(bad)
    raise TimeoutError(f"neither the adventure map nor the scenario's end in {limit} s (the "
                       f"display: {bad})")


def end_turn(game, mem, events=None, battle=None):
    """Ends the current player's turn (key e) and passes the dialogs up to the next human's map;
    returns the new current player. With `events` (E08 T79b) the messages of the new turn's start
    are recorded there (dismiss); since E10 T5a (batch GAM-1) also those of the turn's end and of
    a computer's turn, before its OK (`end_messages`, `end_message_pictures`: GENRLTXT 7 at a
    player's first End Turn without a town), and a battle a computer's hero opens against a human
    side (batch GAM-1e's siege) is played as `battle` says (fight; its record in
    events["battles"], a battle without a plan stops the batch)."""

    def ok(pix):
        """Plays a battle on the screen or clicks a box's OK (its record kept); whether it
        acted."""
        if in_battle(game, pix):
            if battle is None or events is None:
                raise RuntimeError("a battle in a computer's turn the step does not plan "
                                   "(`battle`)")
            events.setdefault("battles", []).append(fight(game, mem, battle))
            return True
        found = find_button(game, "ok", pix)
        if not found:
            return False
        if events is not None and mem.dialog():
            events.setdefault("end_messages", []).append(message_record(mem))
            events.setdefault("end_message_pictures", []).append(pictures_text(mem))
        click_button(game, "ok", found[0])
        return True

    # E10 T5a (batch GAM-1a): with one human left, End Turn comes back to it on the next day (the
    # computer's turn played inside, its colour never current): the date's change ends the wait.
    player, today = mem.current_player(), absolute_day(mem)
    game.key("e", 0.5)
    end, known = time.monotonic() + 60, time.monotonic()
    while mem.current_player() == player and absolute_day(mem) == today:
        if time.monotonic() > end:
            raise TimeoutError("the turn did not end")
        pix = game.pixels()
        # E10 T11 (batch GAM-2): a goal met at the turn's end ends the scenario there: its boxes
        # passed (`end_messages`), the won or lost screen noted (`ended`, scenario_over); once
        # the end flag is set only a message box's OK is clicked (never the shell's screens').
        if game.matches("adventure", pix) or in_battle(game, pix):
            known = time.monotonic()
        elif events is not None and scenario_over(game, mem, events, known):
            return mem.current_player()
        if events is not None and mem.scenario_end()[0] and screen_kind(mem) != "message":
            time.sleep(0.02)
            continue
        if ok(pix):
            end = time.monotonic() + 60
        time.sleep(0.02)
    # E08 T90 (batch E10a's Tan): a computer player's turn is played by the game, which can take
    # less than a poll of 0.2 s; the harness polls every 0.02 s, notes each computer colour it
    # saw as the current player (events["ai_turns"], with the seconds it was) and goes on at the
    # next human's turn.
    end, passed, began = time.monotonic() + AI_TURN_LIMIT, None, time.monotonic()
    while True:
        current = mem.current_player()
        if passed is not None and passed != current and events is not None:
            events["ai_turns"][-1]["seconds"] = round(time.monotonic() - began, 2)
        if mem.is_human(current):
            break
        if time.monotonic() > end:
            raise TimeoutError(f"the computer player {current}'s turn does not end "
                               f"in {AI_TURN_LIMIT} s")
        if passed != current:
            passed, began = current, time.monotonic()
            if events is not None:
                events.setdefault("ai_turns", []).append({"player": passed})
        ok(game.pixels())
        time.sleep(0.02)
    dismiss(game, mem=mem, events=events)
    return mem.current_player()


# -- the map: the view, tiles, heroes ------------------------------------------------------------
def select(game, mem, name):
    """Selects the current player's hero `name` from the hero list. With more than five heroes
    (E17 H2) the list is scrolled to its top first (three clicks on its up arrow: eight heroes at
    most), then down until the hero's row shows; the selection is checked in memory."""
    hero = mem.hero_named(name)
    player = mem.player(mem.current_player())
    if hero["owner"] != player["colour"]:
        raise ValueError(f"{name} is not the current player's hero")
    if player["selected"] == hero["index"]:
        return hero
    x, y, step, rows = HERO_LIST
    row = player["heroes"].index(hero["index"])
    if len(player["heroes"]) > rows:
        for _ in range(len(player["heroes"]) - rows):
            game.click(*LIST_UP, 0.4)
        for _ in range(max(0, row - rows + 1)):
            game.click(*LIST_DOWN, 0.4)
        row = min(row, rows - 1)
    game.click(x, y + step * row, 0.6)
    game.move(*PARK)
    wait_for(lambda: mem.player(player["colour"])["selected"] == hero["index"], f"select {name}")
    return hero


def select_town(game, mem, index):
    """Selects the current player's town `index` (of the game's towns) from the town list, as
    `select` a hero (E24 M3 T4a): with more than five towns the list is scrolled to its top first,
    then down until the town's row shows; the selection is checked in memory (the player's +0x3F;
    town_select 0x417830 sets the selected hero to none). A town selected already is not clicked
    again (a click on it opens its screen)."""
    colour = mem.current_player()
    towns = mem.town_list(colour)
    if index not in towns:
        raise ValueError(f"town {index} is not the current player's ({towns})")
    if mem.player(colour)["selected"] < 0 and mem.kingdom(colour)["selected"] == [
            2, towns.index(index)]:
        return
    x, y, step, rows = TOWN_LIST
    row = towns.index(index)
    if len(towns) > rows:
        for _ in range(len(towns) - rows):
            game.click(*TOWN_UP, 0.4)
        for _ in range(max(0, row - rows + 1)):
            game.click(*TOWN_DOWN, 0.4)
        row = min(row, rows - 1)
    game.click(x, y + step * row, 0.6)
    game.move(*PARK)
    wait_for(lambda: mem.kingdom(colour)["selected"] == [2, towns.index(index)],
             f"select town {index}")


def wait_for(test, what, limit=3.0):
    """Waits until `test()` holds; a timeout raises with `what`, or with `what()` when it is a
    function (E24 M1 T6b, the reviewer's R3-9: a message naming the state at the timeout, not at
    the start)."""
    end = time.monotonic() + limit
    while not test():
        if time.monotonic() > end:
            raise TimeoutError(what() if callable(what) else what)
        time.sleep(0.05)


def show_level(game, mem, level):
    """Shows the surface (0) or the underground (1) by the panel's level button (E17 H2)."""
    if mem.view_level() == level:
        return
    if level >= mem.levels():
        raise ValueError(f"the map has no level {level}")
    game.click(*LEVEL_BUTTON, 0.5)
    game.move(*PARK)
    wait_for(lambda: mem.view_level() == level, f"the view on level {level}")


def centre(game, mem, x, y, level=0):
    """Centres the view on tile (x, y) of a level by a click on the minimap (which shows the level
    the view shows)."""
    show_level(game, mem, level)
    left, top, size = RADAR
    side = mem.i32(mem.game() + h3mem.MAP_SIDE)
    scale = size / side
    game.click(left + int((x + 0.5) * scale), top + int((y + 0.5) * scale), 0.5)
    game.move(*PARK)
    want = (x - CENTRE[0], y - CENTRE[1])
    wait_for(lambda: mem.view() == want, lambda: f"the view at {want} (it is at {mem.view()})")


def tile_point(mem, x, y):
    """The screen point of tile (x, y)'s centre; the tile must be in the view."""
    vx, vy = mem.view()
    left, top, across, down = MAP_AREA
    if not (0 <= x - vx < across and 0 <= y - vy < down):
        raise ValueError(f"tile {(x, y)} is outside the view at {(vx, vy)}")
    return left + TILE * (x - vx) + TILE // 2, top + TILE * (y - vy) + TILE // 2


def hover(game, mem, x, y, level=0):
    """Puts the mouse on tile (x, y) of the level the view shows and waits until the game sees it
    there."""
    point = tile_point(mem, x, y)
    game.move(*point)
    try:
        wait_for(lambda: mem.mouse_tile() == (x, y, level), f"the mouse on {(x, y, level)}")
    except TimeoutError:
        # E08 T57 (batch E7b's E7-23): the game finds the tile under the mouse again only when the
        # mouse enters another of the view's cells, so after the view moved under a mouse that
        # stays in the same cell it keeps the tile it saw before. The mouse goes to the next cell
        # (inside the view) and back.
        vx, _ = mem.view()
        game.move(*tile_point(mem, x + 1 if x + 1 - vx < MAP_AREA[2] else x - 1, y))
        time.sleep(0.5)
        game.move(*point)
        wait_for(lambda: mem.mouse_tile() == (x, y, level),
                 lambda: f"the mouse on {(x, y, level)} (the game sees {mem.mouse_tile()})")
    return point


def observe(mem, index):
    """The hero by index (its type, which stays when it leaves the map) and every player's
    resources: what a step waits on and records."""
    hero = mem.hero(index)
    return {"tile": hero["tile"], "points": hero["points"], "owner": hero["owner"],
            "resources": {colour: mem.player(colour)["resources"] for colour in range(8)
                          if mem.player(colour)["heroes"] or colour == hero["owner"]}}


# -- questions and battles (E17 H1) -----------------------------------------------------------
# A question's kind by the record its text was written from (ADVEVENT.TXT; survey E08-battles §3.2):
# the monster's offer to join for free, to join for gold (one record, or two together), to flee.
KINDS = {"ADVEVENT:86": "join", "ADVEVENT:88": "join for gold", "ADVEVENT:89+90": "join for gold",
         "ADVEVENT:91": "flee",
         # E08 T90 (batch E10a): a dwelling's guards' question (GENRLTXT 422) and its hire question
         "GENRLTXT:422": "guards", "ADVEVENT:35": "hire", "ADVEVENT:36": "hire"}
BATTLE_PARK = (420, 580)  # over the battle's panel, off the battlefield
SIDES = ("attacker", "defender")
BATTLE_KEYS = {"retreat": "r", "surrender": "s"}
# The level-up dialog's two offered skills from its OK's corner, the OK disabled until one is
# chosen (E17 H2, `[button.ok_disabled]`): a step's `level_up`, default the left one.
LEVEL_UP_CHOICES = {"left": (-150, -64), "right": (-52, -64)}
LEVEL_UP_OK = 0x7802  # E08 T129b: the level-up dialog's own OK item (h3mem.LEVEL_UP_MARKS)


def size_word(record, mem):
    """E08 T90 (batch E10a, E10-1): the quantity word of a guards' question (GENRLTXT 422's
    second conversion, ARRAYTXT's lower-case rows from 176: `a few` 176, `several` 179, `a pack
    of` 182, ...) as {"size_word": 182}, named by its row, never its text (ADR-0009); {} for
    any other question."""
    if record != "GENRLTXT:422":
        return {}
    text, rows = mem.dialog_text(), h3lod.table("ARRAYTXT.TXT")
    found = [n for n in range(176, 215) if n < len(rows) and rows[n] and rows[n][0].strip()
             and rows[n][0] == rows[n][0].lower()
             and re.search(r"(?<![A-Za-z])" + re.escape(rows[n][0]) + r"(?![A-Za-z])", text)]
    return {"size_word": max(found, key=lambda n: len(rows[n][0])) if found else None}


def reply(answer, kind):
    """The step's answer to a question of `kind`: `answer` itself ("yes", "no") or its entry for
    the kind (`other` for any other); None when it has none."""
    if isinstance(answer, dict):
        return answer.get(kind, answer.get("other"))
    return answer


def stacks(mem):
    """The battle's stacks: [side, creature, count, hex] in the records' order."""
    return [[s["side"], s["creature"], s["count"], s["hex"]] for s in mem.stacks()]


def auto_combat(game, mem, end, stall=10.0):
    """Turns auto combat on once the battle takes orders: a key before a stack is active is lost
    (a game's first battle starts more slowly: E08 T22a3, every run of batch E3b). The key goes
    again when the same stack stays active with every stack unchanged for `stall` seconds (auto
    combat's computer acts in the same millisecond); never while auto combat runs, which a
    second key would stop."""
    while True:
        if find_button(game, "battle_ok"):
            # E09 T34 (batch TWN-4b's loss to 30 Black Dragons): over before a human stack's
            # turn, the last active stack still in memory.
            return
        while mem.globals()["active"] is None:
            if find_button(game, "battle_ok"):
                return  # over before any stack's turn
            if time.monotonic() > end:
                raise TimeoutError("no stack's turn for auto combat")
            time.sleep(0.1)
        game.key("a", 0.5)
        state = (mem.globals()["active"], stacks(mem))
        quiet = time.monotonic() + stall
        while (mem.globals()["active"], stacks(mem)) == state:
            if time.monotonic() > quiet:
                break  # the key was lost: press it again
            if time.monotonic() > end:
                game.dump(game.out / "auto-stalled.xwd")
                raise TimeoutError("auto combat does not start")
            time.sleep(0.2)
        else:
            return


# The war machines (145 Catapult to 149 Arrow Tower): they act by themselves (no Artillery, no
# Ballistics, no First Aid: the computer aims them), so the plans never give them orders.
MACHINES = range(145, 150)
CATAPULT = 145  # E09 T3b: a siege's; without Ballistics it acts by itself
# Where an attack on a hex is clicked: right of its centre (h3drive.hex_point), so the attacker
# comes from the right (E4-9: the Ballista stands on the attacker's first two columns).
ATTACK_FROM_RIGHT = 14
TURN_SETTLE = 0.5  # seconds between a stack's turn showing in memory and its order
# E24 M5 T6b (design §5.34): a list while h3map's sequence plays a battle, to which each turn a
# plan orders (play_turns) appends its side, creature and the screen as the order is given (the
# panel in the acting side's colours in a battle of two humans); None otherwise.
TURN_SCREENS = None


def active_creature(mem, active):
    """E09 T3b: the creature of the active stack (`[side, record]`), None when none stands so."""
    return next((s["creature"] for s in mem.stacks() if [s["side"], s["record"]] == active), None)


def hex_distance(a, b):
    """Steps between two battle hexes (17 a row, the even rows half a hex to the right)."""
    def cube(h):
        row, col = divmod(h, 17)
        q = col - (row + (row & 1)) // 2
        return q, row, -q - row
    return max(abs(u - v) for u, v in zip(cube(a), cube(b)))


def approach(game, mem, board, goal, active):
    """The active stack cannot attack its target this turn: it moves to the free hex nearest
    `goal` within its speed (hex steps: a flyer's reach; the first and last columns hold no
    creature; a two-hex stack's other hex, behind it, free too). Returns what it did."""
    stack = next(s for s in mem.stacks() if [s["side"], s["record"]] == active)
    own = {h["hex"] for h in board if h["stack"] == active}
    free = {h["hex"] for h in board if (h["stack"] is None or h["hex"] in own)
            and not h["flags"] & 0x2 and h["hex"] % 17 not in (0, 16)}
    behind = (1 if active[0] == 1 else -1) if len(own) == 2 else 0
    reach = [h for h in free if (h + behind) in free and h // 17 == (h + behind) // 17
             and h not in own and hex_distance(stack["hex"], h) <= stack["speed"]]
    if not reach:
        raise RuntimeError(f"no free hex in reach of {stack['hex']} (speed {stack['speed']})")
    to = min(reach, key=lambda h: (hex_distance(h, goal), h))
    game.click(*h3drive.hex_point(to), 0.5)
    return f"moves to hex {to} (toward hex {goal}; speed {stack['speed']})"


def neighbour(h, direction):
    """The hex next to `h` in a direction (right, left, up-right, up-left, down-right,
    down-left), None off the field (the even rows lie half a hex right of the odd ones)."""
    row, col = divmod(h, 17)
    shift = 1 if row % 2 == 0 else 0
    dr, dc = {"right": (0, 1), "left": (0, -1), "up-right": (-1, shift),
              "up-left": (-1, shift - 1), "down-right": (1, shift),
              "down-left": (1, shift - 1)}[direction]
    row, col = row + dr, col + dc
    return row * 17 + col if 0 <= row < 11 and 0 <= col < 17 else None


# Where a click on a hex points the attack: off its centre toward the side the attacker comes
# from (the game's cursor takes the direction from the mouse's place in the hex).
# The combat cursor (the mouse manager's type 2, design §9.9) shows a melee attack as one of
# its sword frames, each a direction (CRCOMBAT.DEF's frames 7 to 14): an attack is clicked only
# where it shows one, after the mouse rested over the point (the game reads the mouse on a 33 ms
# grid of its clock).
COMBAT_CURSOR, MELEE_FRAMES, HOVER = 2, range(7, 15), 0.25
STRIKE_PASSES, STRIKE_PAUSE = 4, 1.0
STRIKE_OFFSETS = {"right": (14, 0), "left": (-14, 0), "up-right": (8, -14), "up-left": (-8, -14),
                  "down-right": (8, 14), "down-left": (-8, 14)}


def strike(game, mem, active, aim):
    """The active stack attacks the stack `aim` if it can this turn (the pathfinder's mark on
    the target's hexes): the mouse over the target's hexes, off the centre toward each free
    neighbour in turn (nearest first), until the cursor shows a melee attack, clicked there; else
    it moves toward it (approach). Returns what it did."""
    board = mem.hexes()
    stack = next(s for s in mem.stacks() if [s["side"], s["record"]] == active)
    own = {h["hex"] for h in board if h["stack"] == active}
    hexes = [h["hex"] for h in board if h["stack"] == [aim["side"], aim["record"]]]
    nearest = min(hexes, key=lambda h: (hex_distance(stack["hex"], h), h))
    if not any(board[h]["attackable"] for h in hexes):
        return approach(game, mem, board, nearest, active)
    sides = []
    for target in hexes:
        for direction in STRIKE_OFFSETS:
            n = neighbour(target, direction)
            if n is not None and n % 17 not in (0, 16) and (board[n]["stack"] is None or n in own) \
                    and not board[n]["flags"] & 0x2:
                sides.append((hex_distance(stack["hex"], n), target, direction))
    seen = []
    # Several passes (E08 T32b2): a turn the memory already gives a stack may not take input yet
    # (seen once in E4-9, every position the plain pointer, frame 6: a good morale's extra turn
    # shows its animation first).
    for attempt in range(STRIKE_PASSES):
        if attempt:
            time.sleep(STRIKE_PAUSE)
        for _, target, direction in sorted(sides):
            x, y = h3drive.hex_point(target)
            dx, dy = STRIKE_OFFSETS[direction]
            game.move(x + dx, y + dy)
            time.sleep(HOVER)
            cursor = mem.globals()["cursor"]
            seen.append(cursor[1] if cursor else None)
            if cursor and cursor[0] == COMBAT_CURSOR and cursor[1] in MELEE_FRAMES:
                game.click(x + dx, y + dy, 0.2)
                late = f", pass {attempt + 1}" if attempt else ""
                return (f"attacks {mem.creature_name(aim['creature'])} at hex {target} from the "
                        f"{direction} (cursor frame {cursor[1]}{late})")
    game.dump(game.out / "no-attack-cursor.xwd")
    raise RuntimeError(f"no attack cursor over hexes {hexes} (cursor frames {seen}; the display: "
                       f"{game.out / 'no-attack-cursor.xwd'})")


def play_turns(game, mem, order, done, end, what):
    """E08 T32b1 (E4-9): plays the battle's turns until `done()` or its end: on each turn of a
    stack that is not a war machine (they act by themselves), `order(stack)` names the stack to
    attack (strike) or None to defend. `what` names the phase in the errors."""
    while not done():
        if time.monotonic() > end:
            raise TimeoutError(f"{what}: the battle goes on")
        if find_button(game, "battle_ok"):
            return
        active = mem.globals()["active"]
        if active is None:
            time.sleep(0.1)
            continue
        stack = next((s for s in mem.stacks() if [s["side"], s["record"]] == active), None)
        if stack is None or stack["creature"] in MACHINES:
            time.sleep(0.1)
            continue
        time.sleep(TURN_SETTLE)  # an order right at the turn's start may be lost
        if mem.globals()["decided"]:
            # E08 T110 (batch E12a's third run: a retaliation ended the battle, the dead
            # attacker still named active until the result window opened): decided, no order.
            time.sleep(0.1)
            continue
        if mem.globals()["active"] != active:
            # E09 T3b (batch TWN-1's 3b, the Archangels' blow that killed the Griffins): the
            # striker named the active stack again while it turns back after its attack (the
            # README's trap), the next stack's turn begun within the settle: read the turn again
            # (an order then went to the Swordsman's turn: the cursor's query over it, frame 5).
            continue
        aim = order(stack)
        if TURN_SCREENS is not None:
            TURN_SCREENS.append((active[0], stack["creature"], game.pixels()))
        if aim is None:
            game.key("d", 0.3)
            action = "defends"
        else:
            action = strike(game, mem, active, aim)
        print(f"plan: {SIDES[active[0]]} {mem.creature_name(stack['creature'])} (hex "
              f"{stack['hex']}) {action}", file=sys.stderr, flush=True)
        game.move(*BATTLE_PARK)
        try:
            wait_for(lambda a=active: mem.globals()["active"] != a or find_button(game, "battle_ok"),
                     "the next stack's turn", 30)
        except TimeoutError:
            game.dump(game.out / "plan-stalled.xwd")
            raise


def living(mem, side=None, creature=None):
    """The living stacks (of a side, of a creature by name)."""
    return [s for s in mem.stacks() if s["count"] > 0 and (side is None or s["side"] == side)
            and (creature is None or mem.creature_name(s["creature"]) == creature)]


def nearest_enemy(mem, stack):
    """The other side's living stack nearest to `stack`, creatures before war machines."""
    enemies = living(mem, 1 - stack["side"])
    return min(enemies, key=lambda s: (s["creature"] in MACHINES,
                                       hex_distance(stack["hex"], s["hex"]), s["record"]),
               default=None)


def attack_until_gone(game, mem, side, creature, end):
    """E4-9's first phase: while the other side has a living stack of `creature`, each of
    `side`'s stacks attacks it on its turn and every other stack defends."""
    if not living(mem, 1 - side, creature):
        raise RuntimeError(f"no stack of {creature} on the other side")
    play_turns(game, mem,
               lambda s: (living(mem, 1 - side, creature) or [None])[0] if s["side"] == side
               else None,
               lambda: not living(mem, 1 - side, creature), end, f"{creature} still stands")


def attack_to_the_end(game, mem, end):
    """Every stack attacks the other side's nearest one until the battle ends (two human sides:
    auto combat does not play a battle between two human players in hot seat, E08 T32b1)."""
    play_turns(game, mem, lambda s: nearest_enemy(mem, s), lambda: False, end, "attack")


def auto_again(game, mem, end, stall=8.0, settle_on=3.0, refused=3):
    """E08 T79a (batch E9a's E9-2: who plays an owned mine's guards): auto combat, turned on
    again at each stop. Auto combat is on when the battle manager's flag says so (+0x132C4), so
    the key is pressed only while it is off (a second press would stop it); each time it is
    found off again after it was on, a stop is recorded (the active stack's side, creature and
    count). When the key leaves it off `refused` times in a row (the first run: a battle between
    two human players in hot seat, as E08 T32b1 found), or it is on and the same stack stays
    active with every stack unchanged for `stall` seconds, that stop is recorded and the rest is
    played by `play_waiting` (every stack attacks the nearest enemy, each turn recorded as
    waiting for an order or not). Returns the stops: [{side, creature, count, auto}]."""
    stops, pressed, presses, state, since = [], False, 0, None, time.monotonic()
    while not find_button(game, "battle_ok"):
        if time.monotonic() > end:
            game.dump(game.out / "auto-again-stalled.xwd")
            raise TimeoutError("the battle does not end")
        active = mem.globals()["active"]
        now = (active, stacks(mem))
        if now != state:
            state, since = now, time.monotonic()
        if active is None:
            time.sleep(0.1)
            continue
        stack = next((s for s in mem.stacks() if [s["side"], s["record"]] == active), None)
        if stack is None:
            time.sleep(0.1)
            continue
        stop = {"side": SIDES[active[0]], "creature": stack["creature"], "count": stack["count"]}
        if not mem.auto_combat_on():
            if presses >= refused:
                stops.append({**stop, "auto": f"the key left auto combat off {presses} times"})
                stops += play_waiting(game, mem, end)
                break
            if pressed:
                stops.append({**stop, "auto": "off again: turned on again"})
                pressed = False
            game.key("a", 0.5)
            presses += 1
            try:
                wait_for(lambda: mem.auto_combat_on() or find_button(game, "battle_ok"),
                         "auto combat on", settle_on)
                pressed, presses = True, 0
            except TimeoutError:
                pass  # lost (before the stack took orders) or refused: pressed again
            state, since = None, time.monotonic()
            continue
        if time.monotonic() - since > stall:
            stops.append({**stop, "auto": "on, the stack waits"})
            game.key("a", 0.5)  # auto combat off before the orders
            stops += play_waiting(game, mem, end)
            break
        time.sleep(0.2)
    return stops


def play_waiting(game, mem, end, patience=2.0):
    """E08 T79a: plays the rest of a battle as attack_to_the_end does, but first waits up to
    `patience` seconds at each turn: a stack the computer plays acts by itself (recorded `acted
    without an order`), one that waits for its player's order is recorded (`waited for an
    order`) and attacks the nearest enemy (strike). Returns the turns' records."""
    turns = []
    while not find_button(game, "battle_ok"):
        if time.monotonic() > end:
            raise TimeoutError("play_waiting: the battle goes on")
        active = mem.globals()["active"]
        stack = next((s for s in mem.stacks() if [s["side"], s["record"]] == active), None) \
            if active else None
        if stack is None or stack["creature"] in MACHINES:
            time.sleep(0.1)
            continue
        turn = {"side": SIDES[active[0]], "creature": stack["creature"], "count": stack["count"]}
        try:
            wait_for(lambda a=active: mem.globals()["active"] != a
                     or find_button(game, "battle_ok"), "an action without an order", patience)
            turns.append({**turn, "auto": "acted without an order"})
            continue
        except TimeoutError:
            pass
        aim = nearest_enemy(mem, stack)
        action = strike(game, mem, active, aim) if aim else (game.key("d", 0.3) or "defends")
        turns.append({**turn, "auto": f"waited for an order: {action}"})
        game.move(*BATTLE_PARK)
        try:
            wait_for(lambda a=active: mem.globals()["active"] != a or find_button(game, "battle_ok"),
                     "the next stack's turn", 30)
        except TimeoutError:
            game.dump(game.out / "plan-stalled.xwd")
            raise
    return turns


# E08 T110 (batch E12a's E12-4): the spell book in a battle of two humans. The book's key C is
# its button's (hero_book_button 0x59E900 behind both, E17 design §7.16), which refuses with a
# message without a hero, after the round's cast, at an anti-magic garrison (+0x53C4) or with the
# Orb of Inhibition; else the book dialog (0x59BDF0, 620 x 595 at (90, 2)) opens over the battle.
BOOK_KEY, BOOK_WAIT, CAST_WAIT = "c", 1.0, 6.0
DEBUG_DUMPS = False  # True: each book turn's screen after its cast, <out>/book-<side>.xwd


def spell_id(mem, name):
    """A spell's id by its name in the game's spell table (E08 T110)."""
    for k in range(70):
        if mem.spell_name(k) == name:
            return k
    raise ValueError(f"no spell named {name!r}")


def book_turn(game, mem, active, stack, spell, place):
    """At the active stack's turn (E08 T110): the spell book's key; a refusal's message noted and
    closed; an open book's place `place` clicked and its spell aimed at the active stack's own hex
    (Bless's target), the cast waited for; then Defend. Returns the turn's record: the creature
    and count, the book (`opened`, `refused` with the message's record, `nothing`), the cast
    (`made`, `refused` with its record, `not tried`), the side's hero's spell points before and
    after, the spells on the stack after."""
    side = active[0]
    hero = mem.battle_hero(side)
    points = (lambda: mem.hero(hero)["spell_points"]) if hero is not None else (lambda: None)
    record = {"creature": stack["creature"], "count": stack["count"], "hero": hero,
              "points_before": points(), "cast": "not tried"}
    game.key(BOOK_KEY, BOOK_WAIT)
    kind = screen_kind(mem)
    if kind == "message":
        record["book"] = f"refused: {message_record(mem)}"
        click_item(game, mem, "ok", {})
    elif kind == "battle":
        record["book"] = "nothing (no dialog)"
    else:
        shown = mem.dialog()
        record["book"] = f"opened ({kind if kind != 'other' else hex(shown['vtable'])})"
        game.move(*h3drive.book_place(place))
        time.sleep(0.3)
        game.click(*h3drive.book_place(place), settle=0.8)
        kind = screen_kind(mem)
        if kind == "message":
            record["cast"] = f"refused: {message_record(mem)}"
            click_item(game, mem, "ok", {})
            if screen_kind(mem) not in ("battle", None):
                game.key("Escape", 0.8)  # the book left open after the refusal
        elif kind != "battle":
            record["cast"] = f"the book stays open ({kind})"
            game.key("Escape", 0.8)
        else:
            x, y = h3drive.hex_point(stack["hex"])
            game.move(x, y)
            time.sleep(0.4)
            game.click(x, y, 0.5)
            target = [stack["side"], stack["record"]]
            try:
                wait_for(lambda: spell in next(s["spells"] for s in mem.stacks()
                                               if [s["side"], s["record"]] == target)
                         or points() != record["points_before"], "the cast", CAST_WAIT)
            except TimeoutError:
                pass
            # The cast's animation (a stack's +0x20 set while it plays; E17 design §7.15).
            settled = time.monotonic() + CAST_WAIT
            while time.monotonic() < settled and (mem.globals()["active"] is None
                                                  or any(s["magic"] for s in mem.stacks())):
                time.sleep(0.1)
            time.sleep(0.5)
            record["cast"] = "made" if points() != record["points_before"] else "not made"
            if DEBUG_DUMPS:
                game.dump(game.out / f"book-{SIDES[side]}.xwd")
    record["points_after"] = points()
    record["spells"] = next((s["spells"] for s in mem.stacks()
                             if [s["side"], s["record"]] == [stack["side"], stack["record"]]), {})
    if screen_kind(mem) == "message":
        record["cast"] += f"; then {message_record(mem)}"
        click_item(game, mem, "ok", {})
    game.move(*BATTLE_PARK)
    time.sleep(0.3)
    if mem.globals()["active"] == active:
        game.key("d", 0.3)
        record["then"] = "defends"
    else:
        record["then"] = "its turn over"
    return record


def book_turns(game, mem, plan, end):
    """E08 T110 (batch E12a's E12-4, both sides human): at each side's first stack's turn (not a
    war machine) book_turn with the plan's `book` spell (its place in the book `place`, default 0:
    the hero's only spell), every later stack of a side already done defending, until both sides
    had theirs or the battle ends. Returns {side: the turn's record}."""
    spell = spell_id(mem, plan["book"])
    done = {}
    while len(done) < 2 and not find_button(game, "battle_ok"):
        if time.monotonic() > end:
            raise TimeoutError("the book's turns: the battle goes on")
        active = mem.globals()["active"]
        stack = next((s for s in mem.stacks() if [s["side"], s["record"]] == active), None) \
            if active else None
        if stack is None or stack["creature"] in MACHINES:
            time.sleep(0.1)
            continue
        time.sleep(TURN_SETTLE)
        if mem.globals()["active"] != active:
            continue
        if active[0] in done:
            game.key("d", 0.3)
        else:
            done[active[0]] = book_turn(game, mem, active, stack, spell, int(plan.get("place", 0)))
            print(f"book: {SIDES[active[0]]} {done[active[0]]}", file=sys.stderr, flush=True)
        try:
            wait_for(lambda a=active: mem.globals()["active"] != a or find_button(game, "battle_ok"),
                     "the next stack's turn", 30)
        except TimeoutError:
            game.dump(game.out / "book-stalled.xwd")
            raise
    return done


def book_text(mem, turn):
    """A side's spell-book turn (E08 T110): `10 Archangels: the book opened (0x...); cast made;
    spell points 20 then 15; Bless on it (1 round)`; `no turn`."""
    if turn is None:
        return "no turn"
    spells = ", ".join(f"{mem.spell_name(k)} ({r} round{'s' if r != 1 else ''})"
                       for k, r in sorted(turn["spells"].items())) or "no spell"
    return (f"{turn['count']} {mem.creature_name(turn['creature'], turn['count'])}: the book "
            f"{turn['book']}; cast {turn['cast']}; spell points {turn['points_before']} then "
            f"{turn['points_after']}; on the stack after: {spells}; then {turn['then']}")


def end_tactics_phase(game, mem, end):
    """Ends a battle's tactics phase (E08 T47a): the message that opens it (GENRLTXT 373) closed
    with its OK, then the battle's Start button (item 30722, "Start Combat") clicked, until the
    phase's flag clears."""
    while mem.tactics_phase():
        if time.monotonic() > end:
            raise TimeoutError("the tactics phase does not end")
        kind = screen_kind(mem)
        if kind in ("message", "battle"):
            click_item(game, mem, "ok" if kind == "message" else "start", {})
        time.sleep(0.2)
    game.move(*BATTLE_PARK)


# The combat cursor's shot frames (CRCOMBAT.DEF: 3 a shot, 15 a shot at half damage; VCMI's
# Cursor::Combat SHOOT and SHOOT_PENALTY), beside its sword frames 7 to 14 (MELEE_FRAMES).
SHOT_FRAMES = (3, 15)


def adjacent_enemy(mem, active):
    """E08 T120 (batch E13's E13-9): the other side's living stack beside the active stack's
    hexes (the nearest record first), None for none: a shooter beside one shoots no more."""
    board = mem.hexes()
    own = {h["hex"] for h in board if h["stack"] == active}
    near = {n for h in own for d in STRIKE_OFFSETS if (n := neighbour(h, d)) is not None}
    found = sorted({tuple(board[n]["stack"]) for n in near
                    if board[n]["stack"] is not None and board[n]["stack"][0] != active[0]})
    alive = {(s["side"], s["record"]): s for s in living(mem)}
    return next((alive[f] for f in found if f in alive), None)


def shoot(game, mem, active, aim):
    """E08 T120 (batch E13's E13-3, E13-9): the active stack shoots the stack `aim`: the mouse on
    each of the target's hexes until the combat cursor shows a shot (SHOT_FRAMES), clicked there.
    Returns what it did."""
    board, seen = mem.hexes(), []
    hexes = [h["hex"] for h in board if h["stack"] == [aim["side"], aim["record"]]]
    for attempt in range(STRIKE_PASSES):
        if attempt:
            time.sleep(STRIKE_PAUSE)
        for target in hexes:
            x, y = h3drive.hex_point(target)
            game.move(x, y)
            time.sleep(HOVER)
            cursor = mem.globals()["cursor"]
            seen.append(cursor[1] if cursor else None)
            if cursor and cursor[0] == COMBAT_CURSOR and cursor[1] in SHOT_FRAMES:
                game.click(x, y, 0.2)
                return (f"shoots {aim['count']} {mem.creature_name(aim['creature'], aim['count'])}"
                        f" at hex {target} (cursor frame {cursor[1]})")
    game.dump(game.out / "no-shot-cursor.xwd")
    raise RuntimeError(f"no shot cursor over hexes {hexes} (cursor frames {seen}; the display: "
                       f"{game.out / 'no-shot-cursor.xwd'})")


def guards_by_slot(mem, side=1):
    """E08 T120: a side's stacks by army slot as they stand (`slot 0: 18 Imps, ...`)."""
    return ", ".join(f"slot {s['army_slot']}: {s['count']} "
                     f"{mem.creature_name(s['creature'], s['count'])}"
                     for s in sorted(mem.stacks(), key=lambda s: (s["army_slot"], s["record"]))
                     if s["side"] == side and s["creature"] not in MACHINES) or "none"


def shoot_turn(game, mem, plan, end):
    """E08 T120 (batch E13's E13-3, E13-9): the plan `{ shoot = "<creature>", then }` for the
    attacker: every other attacking stack defends until the shooter's first turn; at it the
    shooter's shots are read, the other side's stacks, then it shoots the nearest of them (or,
    with one beside it, attacks that one: strike), and its shots are read again once its turn is
    over. At the attacker's next turn, with `then = "retreat"`, the defender's stacks are read by
    slot and it retreats (the confirmation's OK clicked); with `auto` `fight` turns auto combat
    on there. Returns {shots_before,
    shots_after, action, before (the defender's stacks as the shooter's turn came), after (as it
    ended), before_retreat, retreated}."""
    done = {}
    while True:
        if time.monotonic() > end:
            raise TimeoutError(f"no turn of the {plan['shoot']}")
        if find_button(game, "battle_ok"):
            return done
        active = mem.globals()["active"]
        stack = next((s for s in mem.stacks() if [s["side"], s["record"]] == active), None)
        if active is None or stack is None or stack["creature"] in MACHINES or active[0] != 0:
            time.sleep(0.1)
            continue
        time.sleep(TURN_SETTLE)
        if mem.globals()["active"] != active or mem.globals()["decided"]:
            continue
        if mem.creature_name(stack["creature"]) != plan["shoot"] and not done:
            game.key("d", 0.3)
            print(f"plan: attacker {mem.creature_name(stack['creature'])} defends",
                  file=sys.stderr, flush=True)
        elif not done:
            done["shots_before"] = stack["shots"]
            done["before"] = guards_by_slot(mem)
            near = adjacent_enemy(mem, active)
            aim = near or nearest_enemy(mem, stack)
            done["action"] = (strike(game, mem, active, aim) + " (beside the shooter)") if near \
                else shoot(game, mem, active, aim)
            game.move(*BATTLE_PARK)
            # The next stack's turn, not the shot's animation: the active stack reads none while
            # the shot plays, and the shots drop after it (stack_shot 0x43FA03, unless the side's
            # hero wears the Ammo Cart: hero_wears_artifact(5) at 0x43F9FA; E08 T120's first run
            # read the drop's moment too early).
            # A good morale's turn again (the stack active again after none): over too.
            seen_none, until = False, time.monotonic() + 30
            while time.monotonic() < until and not find_button(game, "battle_ok"):
                now = mem.globals()["active"]
                seen_none |= now is None
                if now is not None and (now != active or seen_none):
                    break
                time.sleep(0.1)
            else:
                if time.monotonic() >= until:
                    done["note"] = "no other stack's turn within 30 s of the shot"
            time.sleep(0.5)
            after = next((s for s in mem.stacks() if [s["side"], s["record"]] == active), None)
            done["shots_after"] = after["shots"] if after else None
            done["after"] = guards_by_slot(mem)
            print(f"plan: attacker {plan['shoot']} {done['action']}; shots "
                  f"{done['shots_before']} then {done['shots_after']}", file=sys.stderr,
                  flush=True)
            continue
        elif plan["then"] == "auto":
            # The attacker's next turn: auto combat's key then (a key during the computer's
            # turn may be lost while the turn's own change looks like auto combat started:
            # batch E13's third run waited out the battle at the Archangels' next turn).
            return done
        else:
            done["before_retreat"] = guards_by_slot(mem)
            game.key(BATTLE_KEYS["retreat"], 1.0)
            found = find_button(game, "ok")
            if not found:
                raise RuntimeError("no confirmation after the retreat key")
            click_button(game, "ok", found[0])
            game.move(*BATTLE_PARK)
            done["retreated"] = True
            return done
        game.move(*BATTLE_PARK)
        wait_for(lambda a=active: mem.globals()["active"] != a or find_button(game, "battle_ok"),
                 "the next stack's turn", 30)


def fight(game, mem, plan, limit=300.0, close=True):
    """Plays the battle on the screen as `plan` says and returns its record: the stacks at the
    start and the end, the outcome and how it was played. `plan`: "auto" (auto combat: the
    computer plays every human side; setup.sh's `Combat Auto Creatures`), or "retreat" or
    "surrender", optionally "defender retreat" or "defender surrender" (default the attacker):
    every other stack defends until one of that side's stacks acts, which then retreats or
    surrenders; the confirmation's OK is clicked. Since E08 T32b1: "attack" (every stack attacks
    the other side's nearest stack, moving toward it when out of reach, until the battle ends:
    auto combat does not play a battle between two human players in hot seat), or a table `{
    attack = "<creature>", by = "attacker" | "defender", then = "attack" | "auto" }` (E4-9): each
    stack of that side attacks the other side's stack of that creature while it stands and every
    other stack defends, then `then` plays the rest; the war machines act by themselves. Since
    E08 T79a "auto again" (auto combat turned on again at each stop: auto_again, its `stops`
    recorded). The record holds the battlefield at the start (`field`: h3mem.battlefield) and
    since E08 T79a each side's owner and controllers (`sides`: h3mem.battle_sides). Since E09
    T3b (batch TWN-1's siege won) the table's `attack` may be a list of creatures, attacked in
    turn while every other stack defends (one not standing when its turn comes passed over), and
    in a retreat or surrender the side's Catapult (a siege's; it acts by itself without
    Ballistics) is waited out: the side's first stack that is not a machine retreats. Since E24
    M4 T5a `close=False` returns with the result window open (h3map's sequences close it on
    their frozen clock, so that the screens back to the map are recorded)."""
    if plan is None:
        raise RuntimeError("a battle the step does not plan (`battle`)")
    if isinstance(plan, dict) and "shoot" in plan:
        # E08 T120 (batch E13's E13-3, E13-9): `{ shoot = "<creature>", then = "auto" |
        # "retreat" }` (shoot_turn).
        if set(plan) != {"shoot", "then"} or plan["then"] not in ("auto", "retreat"):
            raise ValueError(f"unknown battle plan `{plan}`")
        action, side = "shoot", 0
    elif isinstance(plan, dict) and "book" in plan:
        # E08 T110 (batch E12a's E12-4): `{ book = "Bless", then = "attack" }`, optionally
        # `place = <k>` (book_turns).
        if set(plan) - {"book", "then", "place"} or plan.get("then") not in ("auto", "attack"):
            raise ValueError(f"unknown battle plan `{plan}`")
        action, side = "book", 0
    elif isinstance(plan, dict):
        if set(plan) != {"attack", "by", "then"} or plan["by"] not in SIDES \
                or plan["then"] not in ("auto", "attack") \
                or not isinstance(plan["attack"], (str, list)) or plan["attack"] == []:
            raise ValueError(f"unknown battle plan `{plan}`")
        action, side = "first", SIDES.index(plan["by"])
    else:
        words = plan.split()
        if plan == "auto again":
            words = ["again"]  # E08 T79a: auto combat, on again at each stop (auto_again)
        action, side = words[-1], SIDES.index(words[0]) if len(words) == 2 else 0
        if action not in ("auto", "attack", "again", *BATTLE_KEYS) or len(words) > 2:
            raise ValueError(f"unknown battle plan `{plan}`")
    game.move(*BATTLE_PARK)
    wait_for(lambda: mem.stacks(), "the battle's stacks", 10)
    time.sleep(0.5)
    record = {"plan": plan, "field": mem.battlefield(), "start": stacks(mem),
              # E08 T68a: the hexes an obstacle blocks at the opening (batch E8's openings).
              "blocked": mem.obstacle_hexes(),
              # E08 T79a: each side's owner and whether a human (here) controls it (E9-2).
              "sides": mem.battle_sides(), "stops": [],
              # E08 T57: every stack's record at the opening (army slot, morale, luck, ...).
              "opening": [{k: st[k] for k in ("side", "army_slot", "hex", "creature", "count",
                                                "morale", "luck", "shots")}
                          for st in mem.stacks()]}
    # E08 T120 (batch E13's E13-4): every hex each stack covers at the opening (a two-hex
    # stack's two: the hex records' stack reference, h3mem.hexes).
    cover = {}
    for h in mem.hexes():
        if h["stack"] is not None:
            cover.setdefault(tuple(h["stack"]), []).append(h["hex"])
    for st, raw in zip(record["opening"], mem.stacks()):
        st["hexes"] = cover.get((raw["side"], raw["record"]), [])
    end = time.monotonic() + limit
    # E08 T47a (batch E6's E6-6): a tactics phase (battle manager +0x13D68 at the start) is ended
    # at once, as the templates say: its message's OK, then its Start button.
    record["tactics"] = mem.tactics_phase()
    if record["tactics"]:
        end_tactics_phase(game, mem, end)
    if action == "shoot":
        record["shoot"] = shoot_turn(game, mem, plan, end)
        if find_button(game, "battle_ok"):
            pass
        elif plan["then"] == "auto":
            auto_combat(game, mem, end)
    elif action == "book":
        record["books"] = book_turns(game, mem, plan, end)
        if find_button(game, "battle_ok"):
            pass
        elif plan["then"] == "auto":
            auto_combat(game, mem, end)
        else:
            attack_to_the_end(game, mem, end)
    elif action == "first":
        if isinstance(plan["attack"], str):
            attack_until_gone(game, mem, side, plan["attack"], end)
        for creature in plan["attack"] if isinstance(plan["attack"], list) else []:
            # E09 T3b: the creatures in turn, one gone (or never there) passed over.
            if living(mem, 1 - side, creature) and not find_button(game, "battle_ok"):
                attack_until_gone(game, mem, side, creature, end)
        if find_button(game, "battle_ok"):
            pass
        elif plan["then"] == "auto":
            auto_combat(game, mem, end)
        else:
            attack_to_the_end(game, mem, end)
    elif action == "attack":
        attack_to_the_end(game, mem, end)
    elif action == "again":
        record["stops"] = auto_again(game, mem, end)
    elif action == "auto":
        auto_combat(game, mem, end)
    else:
        while True:
            if time.monotonic() > end:
                raise TimeoutError(f"no stack of the {SIDES[side]} acted")
            active = mem.globals()["active"]
            if active is None or find_button(game, "battle_ok"):
                time.sleep(0.1)
                if find_button(game, "battle_ok"):
                    break  # over before that side acted
                continue
            if active[0] == side and active_creature(mem, active) == CATAPULT:
                # E09 T3b (batch TWN-1's 3a): a siege's Catapult acts by itself; its turn passes.
                time.sleep(0.1)
                continue
            if active[0] == side:
                game.key(BATTLE_KEYS[action], 1.0)
                found = find_button(game, "ok")
                if not found:
                    raise RuntimeError(f"no confirmation after the {action} key")
                click_button(game, "ok", found[0])
                game.move(*BATTLE_PARK)
                break
            game.key("d", 0.3)
            wait_for(lambda a=active: mem.globals()["active"] != a, "the next stack's turn", 30)
    while not find_button(game, "battle_ok"):
        if time.monotonic() > end:
            raise TimeoutError("the battle does not end")
        time.sleep(0.2)
    time.sleep(0.3)
    record["end"] = stacks(mem)
    record.update(mem.battle_outcome())
    if close:
        click_button(game, "battle_ok", find_button(game, "battle_ok")[0])
    return record


def in_battle(game, pix):
    """The battle screen, whether the acting human hero has a spell book or not: the `battle`
    probes lie on the panel's book button, which a hero with a book lights (`battle_book`, E17
    M3 T7a-2a; accepted since E08 T32b1: batch E4's magic heroes carry books)."""
    return game.matches("battle", pix) or game.matches("battle_book", pix)


def level_up_record(mem, shown):
    """A level-up dialog's record (E08 T32b1): the hero whose name its text holds (the longest
    such name of the heroes on the map) with its level (the new one: hero_level_up 0x4DA720
    raises it before the dialog), the primary skill raised and the offers left and right
    (h3mem.level_up_dialog)."""
    text = mem.dialog_text()
    named = sorted((h for h in mem.heroes() if h["name"] and h["name"] in text),
                   key=lambda h: -len(h["name"]))
    hero = named[0] if named else None
    return {"hero": hero["name"] if hero else None, "level": hero["hero_level"] if hero else None,
            **shown}


def offer_text(offer):
    """An offer as the templates take it: the skill's name (the level it would reach follows from
    the hero's skills), "none" for none."""
    return offer[0] if offer else "none"


def side_of(choice, shown):
    """A level-up choice's side: `left` or `right` as given, or a skill by name (E08 T37b, batch
    E5e's forced offers: the seed byte decides its side) on whichever side offers it, else the
    left (the dialog's record shows what was offered and taken); since E08 T57 `not <skill>`, the
    side that does not offer it (the left if neither does)."""
    if choice in LEVEL_UP_CHOICES:
        return choice
    if choice.startswith("not ") and choice[4:] in h3mem.SKILLS:
        # E08 T57 (batch E7's E7-4): the offer that is not that skill, the left if neither is.
        return "right" if (shown["left"] or [None])[0] == choice[4:] else "left"
    if choice not in h3mem.SKILLS:
        raise ValueError(f"`level_up = {choice!r}`: left, right or a secondary skill's name")
    return next((side for side in ("left", "right") if (shown[side] or [None])[0] == choice),
                "left")


def settle(game, mem, index, answer=None, battle=None, level_up="left", actions=None,
           choice=None, opening=None):
    """Waits until the hero, its points and the players' resources stay the same for QUIET
    seconds on the adventure map (the walk and any visit over), on the way answering each question
    as `answer` says, playing each battle as `battle` says and clicking any other dialog's OK;
    returns the observation and what happened: the dialogs passed, the questions (record, kind,
    answer), the battles (fight's records), the level-ups (the choice made, for each dialog with
    two offers: `level_up`, one choice or a list of them in order, the last one repeated) and
    since E08 T32b1 every level-up dialog's record (`level_up_dialogs`: hero, level, primary skill,
    offers, the one taken) and the records of the other dialogs closed with their OK
    (`messages`: `GENRLTXT:<n>` from h3lod, `?` for a text not identified). Since E08 T47a an
    exchange screen (a meeting) or an army dialog (a join without room) that opens plays the
    step's `actions` (run_actions; once) and is then closed if they left it open (its close or
    OK: no change); `screens` lists them. Since E08 T57 a message box whose OK waits for one of
    its pictures (a Treasure Chest's gold or experience) takes the side `choice` says (`left`,
    `right`, or a list of them, one per such box in order, the last one repeated), then its OK
    (`choices`: what each side showed and the side taken), and a message closed with its OK
    keeps its pictures with their captions (`message_pictures`, parallel to `messages`). Since
    E09 T3b the town screen (kind `town`, TOWN_SCREEN_VTABLE) is noted (`town_screen`) and
    closed (`town_screen_closed`: how), every unknown screen's vtable noted
    (`unknown_screens`)."""
    events = {"dialogs": 0, "questions": [], "battles": [], "level_ups": [],
              "level_up_dialogs": [], "messages": [], "screens": [], "actions": [],
              "choices": [], "message_pictures": [], "town_screen": False,
              "unknown_screens": [], "order": []}
    choices = [level_up] if isinstance(level_up, str) else list(level_up)
    picks = [] if choice is None else [choice] if isinstance(choice, str) else list(choice)
    last, since, known = None, time.monotonic(), time.monotonic()
    end = time.monotonic() + 600
    while time.monotonic() < end:
        kind = screen_kind(mem)
        if kind in ("exchange", "army", "garrison", "boat", "hire", "market", "altar",
                    "hill_fort"):
            # E08 T79a (batch E9a): also a mine's Leave Guards (the army dialog) and a
            # Shipyard's boat dialog. E08 T90 (batches E10a, E10b): the hire dialog, read as it
            # opens (`hires`: `opening`, before any click) and as the actions leave it (`after`,
            # None when they closed it), then closed by its Close.
            events["screens"].append(kind)
            # E08 T120 (batch E13's E13-6): every dialog in the order it came (`order`), an army
            # dialog with both bars as it opened (army_bars).
            events["order"].append(f"army dialog ({army_bars(mem, index)})" if kind == "army"
                                   else market_order(mem) if kind == "market"
                                   else service_order(mem, kind) if kind in SERVICES
                                   else f"{kind} screen")
            if kind == "hire":
                events.setdefault("hires", []).append({"opening": mem.recruit_dialog()})
            if kind == "market":
                # E08 T129a (batch E14): the trade window read as it opens (`markets`:
                # `opening`, with the hero's tile and points then) and as the actions leave it
                # (`after`, None when they closed it), then closed by its OK.
                hero = mem.hero(index)
                events.setdefault("markets", []).append(
                    {"opening": mem.market(), "at": (hero["tile"], hero["points"])})
            if kind in SERVICES:
                # E08 T129b (batch E14): the Altar's or the Hill Fort's dialog read as it opens
                # (`altars`, `hill_forts`: `opening`, with the hero's tile and points then) and as
                # the actions leave it (`after`, None when they closed it), then closed (Done, OK).
                hero = mem.hero(index)
                events.setdefault(SERVICES[kind], []).append(
                    {"opening": service_state(mem, kind), "at": (hero["tile"], hero["points"])})
            if kind == "exchange":
                # E08 T100a (batch E11a's E11-6): whom the meeting shows, read as it opens (the
                # swap manager's +0x40, +0x44: left the visitor, right the visited).
                shows = screen_heroes(mem, kind, index)
                events.setdefault("exchanges", []).append(
                    {side: mem.hero(shows[side])["name"] for side in ("left", "right")})
            if kind == "garrison":
                # E08 T110 (batch E12a): where the hero stands as a garrison's exchange opens and
                # both bars then (the record by that entrance, the hero's army).
                hero = mem.hero(index)
                found = garrison_at(mem, *hero["tile"])
                events.setdefault("garrison_dialogs", []).append(
                    {"at": hero["tile"], "upper": found["army"] if found else None,
                     "lower": hero["slots"]})
            if actions and not events["actions"]:
                events["actions"] = run_actions(game, mem, index, actions, level_up)
            if kind == "hire":
                events["hires"][-1]["after"] = mem.recruit_dialog()
            if kind == "market":
                events["markets"][-1]["after"] = mem.market()
            if kind in SERVICES:
                events[SERVICES[kind]][-1]["after"] = service_state(mem, kind)
            if (now := screen_kind(mem)) in ("exchange", "army", "garrison", "boat", "hire",
                                             "market", "altar", "hill_fort"):
                close_screen(game, mem, now, screen_heroes(mem, now, index))
            last, since, known = None, time.monotonic(), time.monotonic()
            continue
        # E09 T3b (batch TWN-1): the town screen noted and closed; an unknown screen's vtable
        # noted.
        if kind == "town":
            events["town_screen"] = True
            events["screens"].append(kind)
            # E09 T44 (batch TWN-5's TWN-5-5, observed under Wine): a message the opening brings
            # comes over the screen a moment after it shows (the Mana Vortex's, GENRLTXT 580:
            # town_screen_init's building visits): recorded and its OK clicked before the actions.
            quiet_screen(game)
            if screen_kind(mem) == "message":
                pass_dialogs(game, mem, events, answer, None)
            # E09 T14b (batch TWN-2): the step's `actions` played on the town screen once (the
            # hall, a slot, Build); a building's dialog or a hall they left open closed (Cancel,
            # the hall's close: nothing built) before the town screen.
            if actions and not events["actions"]:
                events["actions"] = run_actions(game, mem, index, actions)
                close_left(game, mem, index)  # E09 T34: the guild and the tavern too
            events["town_screen_closed"] = close_town_screen(game, mem)
            # E10 T11: a goal met in the town screen ends the scenario there (the loop notes it).
            if events["town_screen_closed"] == "open" and not mem.scenario_end()[0]:
                game.dump(game.out / "town-screen.xwd")
                raise RuntimeError("the town screen does not close (its item 30720, "
                                   f"TOWN_SCREEN_KEY; the display: {game.out / 'town-screen.xwd'})")
            last, since, known = None, time.monotonic(), time.monotonic()
            continue
        if kind == "thieves":
            # E09 T34 (batch TWN-4: the Den of Thieves): the Thieves' Guild window read as it
            # shows (`guilds`: guild_state) and closed.
            events["screens"].append(kind)
            events["order"].append("guild window")
            events.setdefault("guilds", []).append(guild_state(mem))
            click_item(game, mem, "close", {"": index})
            last, since, known = None, time.monotonic(), time.monotonic()
            continue
        if kind == "puzzle":
            # E09 T75 (batch TWN-8b): a first obelisk visit's puzzle window read as it shows
            # (`puzzles`: puzzle_state) and closed by its OK.
            quiet_screen(game, 1.0)
            state = puzzle_state(mem)
            events.setdefault("puzzles", []).append(state)
            events["screens"].append(kind)
            events["order"].append(f"puzzle ({len(state['ranks'])} pieces)")
            if close_puzzle(game, mem) == "open":
                raise RuntimeError("the puzzle window does not close")
            last, since, known = None, time.monotonic(), time.monotonic()
            continue
        if (vtable := unknown_vtable(mem)) and vtable not in events["unknown_screens"]:
            events["unknown_screens"].append(vtable)
        pix = game.pixels()
        if game.matches("adventure", pix) or in_battle(game, pix):
            known = time.monotonic()
        elif time.monotonic() - known > ENDED_QUIET and mem.scenario_end()[0]:
            # E10 T5a (batch GAM-1's GAM-1-5, GAM-1-6): the scenario ended (0x6972B8) and its
            # boxes are passed: the won or lost screen shows (the shell's, E27): the step ends
            # there, the screen dumped (`ended`; the recipe's last step).
            game.dump(game.out / "ended.xwd")
            ended, result = mem.scenario_end()
            events["ended"] = f"result {result} (the display: <out>/ended.xwd)"
            return observe(mem, index), events
        elif time.monotonic() - known > STRANGE:
            bad = game.out / "not-adventure.xwd"
            game.dump(bad)
            # E09 T3b: the topmost dialog's vtable named, for a screen to be learned.
            raise TimeoutError(f"neither the adventure map, a battle nor a dialog for {STRANGE} s "
                               f"(the game over?; the display: {bad}; the topmost dialog: "
                               f"{unknown_vtable(mem) or kind})")
        if in_battle(game, pix):
            # E08 T68b (batch E8b's E8-13, E8-14): the hero's tile as the battle opens.
            at = mem.hero(index)["tile"]
            # E08 T100a (batch E11a's E11-7): the step's `at_opening` observations, read from
            # the game's memory as the first battle opens (tiles explored before it is fought).
            if opening and "at_opening" not in events:
                events["at_opening"] = {w: value({"after": {}}, w, mem) for w in opening}
            events["battles"].append({**fight(game, mem, battle), "hero_tile": at})
            events["order"].append(f"battle (the hero on {tile_name(at)})")
            # E09 T3b: the screen known up to the battle's end (a long battle left `known` stale
            # for the screen checks above).
            last, since, known = None, time.monotonic(), time.monotonic()
            continue
        waiting = find_button(game, "ok_disabled", pix)
        oks = find_button(game, "ok", pix)
        shown = mem.level_up_dialog() if waiting or oks else None
        if shown is not None:
            # A level-up dialog (E08 T32b1): two offers wait for a choice (the OK disabled), one
            # or none only for the OK. Recorded once: the dialog object is the same local of
            # hero_level_up for each level, so a dialog is known by its hero and level.
            record = level_up_record(mem, shown)
            known_dialogs = events["level_up_dialogs"]
            if not known_dialogs or (known_dialogs[-1]["hero"], known_dialogs[-1]["level"]) != (
                    record["hero"], record["level"]):
                if waiting:
                    choice = side_of(choices[min(len(events["level_ups"]), len(choices) - 1)],
                                     shown)
                    dx, dy = LEVEL_UP_CHOICES[choice]
                    game.click(waiting[0][0] + dx, waiting[0][1] + dy, 0.5)
                    game.move(*PARK)
                    events["level_ups"].append(choice)
                    record["taken"] = f"{choice} ({offer_text(shown[choice])})"
                else:
                    record["taken"] = offer_text(shown["left"])
                known_dialogs.append(record)
                events["order"].append(f"level-up ({record['hero']}, level {record['level']})")
            elif oks and not waiting:
                click_button(game, "ok", oks[0])
                events["dialogs"] += 1
            last, since, known = None, time.monotonic(), time.monotonic()
            continue
        if waiting:
            # E08 T57: a message box whose OK waits for one of its pictures (a chest's gold or
            # experience: chest_gold_or_experience 0x4A6440), the side clicked, then its OK.
            sides = choice_sides(mem)
            if not sides:
                raise RuntimeError("a dialog whose OK waits for a choice, neither a level-up's "
                                   "nor a choice between pictures")
            if not picks:
                raise RuntimeError(f"a choice ({sides}) the step does not make (`choice`)")
            pick = picks[min(len(events["choices"]), len(picks) - 1)]
            if pick not in ("left", "right"):
                raise ValueError(f"`choice = {pick!r}`: left or right")
            click_item(game, mem, pick, None)
            wait_for(lambda: find_button(game, "ok"), "the choice's OK", 5)
            click_button(game, "ok", find_button(game, "ok")[0])
            events["choices"].append({**sides, "taken": pick})
            last, since, known = None, time.monotonic(), time.monotonic()
            continue
        cancels = find_button(game, "cancel", pix)
        if oks or cancels:
            known = time.monotonic()
        if oks and cancels:
            record = h3lod.identify(asked := mem.dialog_text())
            if record in (None, "GENRLTXT:16"):
                record = seer_record(asked) or record  # E12 T10: a Seer's question
            kind = KINDS.get(record, "other")
            said = reply(answer, kind)
            if said not in ("yes", "no"):
                raise RuntimeError(f"a question ({record or 'its text not identified'}, {kind}) "
                                   "the step does not answer (`answer`)")
            # E08 T120 (batch E13's E13-11): where the hero stands as the question shows.
            hero = mem.hero(index)
            events["questions"].append({"record": record, "kind": kind, "answer": said,
                                        "tile": hero["tile"], "points": hero["points"],
                                        **size_word(record, mem)})
            events["order"].append(f"question {record or '?'} ({said})")
            click_button(game, *(("ok", oks[0]) if said == "yes" else ("cancel", cancels[0])))
            last, since = None, time.monotonic()
            continue
        if oks:
            events["order"].append(f"message {message_record(mem)}")
            events["messages"].append(message_record(mem))
            events["message_pictures"].append(pictures_text(mem))
            note_gains(mem, events)  # E09 T64
            click_button(game, "ok", oks[0])
            events["dialogs"] += 1
            if events["messages"][-1] == PUZZLE_MESSAGE:
                # E09 T75: the puzzle window comes after it (drawn and dissolved first: its OK
                # shows before it is the topmost dialog); waited for, not clicked as a message.
                try:
                    wait_for(lambda: screen_kind(mem) == "puzzle", "the puzzle window",
                             PUZZLE_WAIT)
                except TimeoutError:
                    events["order"].append("no puzzle window after ADVEVENT 96")
            last, since = None, time.monotonic()
            continue
        now = observe(mem, index)
        if now != last or not game.matches("adventure", pix):
            last, since = now, time.monotonic()
        elif time.monotonic() - since >= QUIET:
            return now, events
        time.sleep(0.05)
    raise TimeoutError(f"hero {index} does not come to rest")


def approach_target(game, mem, name, target, days=0):
    """Walks the hero toward a target its player has not explored (E08 T57, batch E7's rounds of
    visits across a wide grid: the original's pathfinder finds no path onto an unexplored tile),
    as a player would: to the open tile (h3mem.open_tiles: explored, empty, not guarded) nearest
    the target, again until the target is explored; each walk may wait for the hero's next turn
    (`days`). Since E08 T68b a hero in a boat sails to open water tiles only (sea_only: batch E8b's
    legs over the water). Returns the tiles walked to and the days waited."""
    x, y, z = (*target, 0) if len(target) == 2 else target
    walked, waited = [], 0
    while True:
        hero = mem.hero_named(name)
        here = tuple(hero["tile"][:2])
        if mem.explored(x, y, z, hero["owner"]):
            return walked, waited

        def far(t, to):
            return max(abs(t[0] - to[0]), abs(t[1] - to[1]))
        open_ = mem.open_tiles(hero["owner"], z, sea_only(hero)) - {here}
        if not open_:
            raise RuntimeError(f"{name} has no open tile toward {target}")
        best = min(open_, key=lambda t: (far(t, (x, y)), far(t, here), t[1], t[0]))
        if far(best, (x, y)) >= far(here, (x, y)):
            raise RuntimeError(f"{name} at {here} comes no nearer to {target} (unexplored)")
        waited += ready(game, mem, name, [*best, z], days)["days_waited"]
        obs = walk(game, mem, name, [*best, z])
        if not obs["arrived"]:
            raise RuntimeError(f"{name} did not reach {best} on the way to {target}")
        walked.append(list(best))


def sea_only(hero):
    """True for a hero in a boat (status bit 18; E08 T68b): its open tiles are water tiles only
    (h3mem.open_tiles' `water`); None (any tile) for another."""
    return True if hero["status"] & h3mem.IN_BOAT else None


def view_both(game, mem, hero, x, y, z):
    """The view on both ends when they share a level and fit in it, else on the target alone
    (E17 H2; E08 T57: batch E7's visits 18 columns apart)."""
    x0, y0, z0 = hero["tile"]
    mid = ((x0 + x) // 2, (y0 + y) // 2)
    across, down = MAP_AREA[2:]
    fits = z == z0 and 0 <= x - mid[0] + CENTRE[0] < across and 0 <= y - mid[1] + CENTRE[1] < down
    centre(game, mem, *(mid if fits else (x, y)), z)


def ready(game, mem, name, target, days=0, near=False):
    """Gets a walk ready before its step reads anything (E08 T57, batch E7's rounds of visits):
    with `near` an unexplored target is approached first (approach_target); with `days` the
    target is clicked once and, while its path's mark is red (beyond today's points), the turns
    end until the hero's player's next one, at most `days` times (each new day the route is set
    anew: a click beside the hero, then on the target). Returns
    {approached, days_waited, clicked}: with `clicked` the walk's first click walks at once."""
    approached, waited = approach_target(game, mem, name, target, days) if near else ([], 0)
    done = {"approached": approached, "days_waited": waited, "clicked": False}
    if not days:
        return done
    x, y, z = (*target, 0) if len(target) == 2 else target
    hero = select(game, mem, name)
    view_both(game, mem, hero, x, y, z)
    game.click(*hover(game, mem, x, y, z), 0.3)
    game.move(*PARK)
    time.sleep(0.3)
    done["clicked"] = True
    while mem.path().get((x, y, z)) == "red" and done["days_waited"] < days + waited:
        while end_turn(game, mem) != hero["owner"]:
            pass
        done["days_waited"] += 1
        # The route anew for the new day's points: a click on an open tile beside the hero (a
        # route there, no walk), then one on the target (a click on the set destination walks).
        hero = select(game, mem, name)
        hx, hy, _ = hero["tile"]
        beside = sorted(t for t in mem.open_tiles(hero["owner"], z, sea_only(hero))
                        if max(abs(t[0] - hx), abs(t[1] - hy)) == 1 and t != (x, y))
        if not beside:
            raise RuntimeError(f"{name} has no open tile beside it to set its route anew")
        centre(game, mem, *beside[0], z)
        game.click(*hover(game, mem, *beside[0], z), 0.3)
        view_both(game, mem, hero, x, y, z)
        game.click(*hover(game, mem, x, y, z), 0.3)
        game.move(*PARK)
        time.sleep(0.3)
    return done


def walk(game, mem, name, target, answer=None, battle=None, level_up="left", actions=None,
         choice=None, once=False, again_if=None, opening=None):
    """Selects the hero, clicks the target tile once (the path shows: its marks are read) and
    again (the hero goes, or not, or visits what stands there), waits until it rests, answering
    questions and playing battles on the way (settle); returns the observation. With `once`
    (E08 T57, batch E7's E7-23) only the first click: the path is read and the hero stays. With
    `again_if = { marks = <n> }` (E08 T68a, batch E8a's E8-4) the second click only when the first
    showed that many marks (`again`: yes or no)."""
    hero = select(game, mem, name)
    index = hero["index"]
    x, y, z = (*target, 0) if len(target) == 2 else target
    view_both(game, mem, hero, x, y, z)
    before = observe(mem, index)
    point = hover(game, mem, x, y, z)
    # E08 T79a (batch E9a's E9-5): the cursor over the target before the first click (its type
    # and frame: an own Shipyard's tile shows cradvntr.DEF frame 6, survey E08-economy §5.3).
    time.sleep(0.1)
    cursor = mem.cursor()[:2]
    game.click(*point, 0.3)
    game.move(*PARK)
    time.sleep(0.3)
    path = mem.path()
    # The game walks on a click on the hero's current destination: a path to this tile set
    # before makes the first click walk.
    first_walked = observe(mem, index) != before
    # E08 T100a (batch E11a's E11-1, E11-13): `again_if = { marks = "any" }` clicks again when
    # the first click showed a path at all.
    wanted = None if again_if is None else again_if["marks"]
    again = not once and (wanted is None or (len(path) > 0 if wanted == "any"
                                             else len(path) == wanted))
    if not first_walked and again:
        game.click(*hover(game, mem, x, y, z), 0.3)
        game.move(*PARK)
    after, events = settle(game, mem, index, answer, battle, level_up, actions, choice, opening)
    colours = sorted(set(path.values()))
    return {
        "hero": name, "index": index, "from": before["tile"], "target": list(target),
        "tile": after["tile"], "marks": len(path), "mark": path.get((x, y, z), "none"),
        "path": colours, "tiles": sorted(path, key=lambda t: (t[2], t[1], t[0])),
        "arrived": after["tile"] == [x, y, z],
        "moved": after["tile"] != before["tile"], "points_before": before["points"],
        "points": after["points"], "first_click_walked": first_walked,
        "again": "yes" if again else "no", "cursor": cursor, **events,
    }


def press(game, mem, name, key, answer=None, battle=None, level_up="left", actions=None):
    """Selects the hero, centres the view on it and presses `key` once (E08 T68a, batch E8a's
    E8-7: the arrow key that steps the selected hero), waiting until it rests (settle); returns
    the observation: `key` says whether the hero stepped, the view scrolled or nothing moved.
    Since E08 T100a (batch E11a's E11-19: Space on a monolith, a visit again) the step's `answer`,
    `battle` and `level_up` play what the key brings, as a walk's do; since E08 T129b (batch E14's
    E14-16 at the War Machine Factory) its `actions` in a screen the key opens."""
    hero = select(game, mem, name)
    index = hero["index"]
    centre(game, mem, *hero["tile"])
    game.move(*PARK)
    time.sleep(0.3)
    before, view = observe(mem, index), mem.view()
    game.key(key, 0.5)
    after, events = settle(game, mem, index, answer, battle, level_up, actions)
    moved = after["tile"] != before["tile"]
    return {"hero": name, "index": index, "from": before["tile"], "tile": after["tile"],
            "key": "stepped" if moved else "scrolled" if mem.view() != view else "nothing",
            "moved": moved, "points_before": before["points"], "points": after["points"],
            **events}


# -- A key again and again (E08 T100b: batch E11b's E11-15 to E11-17) ----------------------------
PRESSES_LIMIT = 60  # presses at most in one step
# The events of each press gathered into the step's (`messages`, `battles`, … read as a walk's).
PRESS_EVENTS = ("messages", "message_pictures", "questions", "battles", "level_ups",
                "level_up_dialogs", "screens", "exchanges", "choices", "order")


def presses(game, mem, name, key, plan, answer=None, battle=None, level_up="left"):
    """A key pressed again and again (E08 T100b, batch E11b: Space on a monolith or a Whirlpool,
    a jump each): a step's `repeat = { most = <n>, first = <k>, until = { with = "<hero>" } }`
    presses `key` at most n times (PRESSES_LIMIT), each one as `press` does (the hero selected,
    the view centred, the key, what it brings played by `answer`, `battle` and `level_up`, the
    rest), read after it rests: the hero's tile before and after, its points and army, the press's
    messages, questions and battles. With `until` it stops before a press once the step's hero
    stands on the tile of the hero `with` names, also before the first (no press then). `first`
    numbers the first press's row (default 1: a table whose first row is the step onto the
    entrance starts the presses at 2). The step's observation: `presses`, `presses:<columns>`,
    `presses:changed`."""
    until = plan.get("until")
    most = plan.get("most")
    if set(plan) - {"most", "first", "until"} or not isinstance(most, int) \
            or not 0 < most <= PRESSES_LIMIT or (until is not None and set(until) != {"with"}):
        raise ValueError(f"`repeat = {plan!r}`: {{ most = <1 to {PRESSES_LIMIT}>, first = <row>, "
                         "until = { with = \"<hero>\" } }")
    first = plan.get("first", 1)
    index = mem.hero_named(name)["index"]

    def met():
        return until is not None and (mem.hero_named(until["with"])["tile"]
                                      == mem.hero(index)["tile"])

    done, events = [], {k: [] for k in PRESS_EVENTS}
    while len(done) < most and not met():
        army = mem.hero(index)["slots"]
        got = press(game, mem, name, key, answer, battle, level_up)
        for k in PRESS_EVENTS:
            events[k].extend(got.get(k, []))
        done.append({"n": first + len(done), "from": got["from"], "tile": got["tile"],
                     "key": got["key"], "points_before": got["points_before"],
                     "points": got["points"], "army_before": army,
                     "army": mem.hero(index)["slots"], "messages": got["messages"],
                     "questions": [q["record"] or "?" for q in got["questions"]],
                     "battles": len(got["battles"])})
    if until is None:
        stop = f"{len(done)} presses"
    elif met():
        stop = (f"on {until['with']}'s tile after {len(done)} presses" if done
                else f"on {until['with']}'s tile at the start: no press")
    else:
        stop = f"not on {until['with']}'s tile after {len(done)} presses"
    tile = mem.hero(index)["tile"]
    return {"hero": name, "index": index, "presses": done, "stop": stop,
            "from": done[0]["from"] if done else tile, "tile": tile, "moved": bool(done) and (
                done[0]["from"] != tile), **events}


def presses_value(obs, what, mem):
    """A `repeat` step's observations (E08 T100b): `presses` how it ended (`60 presses`, `on
    E11-17's tile after 7 presses`, `… at the start: no press`); `presses:<columns>` one table row
    per press, the columns named by `n` (the row's number), `from`, `to` (the places, place_name),
    `tile` (the tile after), `points`, `army` and `messages`; `presses:changed` the presses after
    which the points or the army differ from before, or that showed a message, a question or a
    battle (`none`)."""
    done = obs.get("presses")
    if done is None:
        raise ValueError(f"`{what}`: the step presses no key again (`repeat`)")
    if what == "presses":
        return obs["stop"]
    if what == "presses:changed":
        out = []
        for p in done:
            said = []
            if p["points"] != p["points_before"]:
                said.append(f"points {p['points_before']} to {p['points']}")
            if p["army"] != p["army_before"]:
                said.append(f"army {slots_text(mem, p['army_before'])} to "
                            f"{slots_text(mem, p['army'])}")
            said += [f"message {m}" for m in p["messages"]]
            said += [f"question {q}" for q in p["questions"]]
            said += [f"{p['battles']} battle(s)"] if p["battles"] else []
            if said:
                out.append(f"press {p['n']}: " + ", ".join(said))
        return "; ".join(out) or "none"
    columns = what.split(":", 1)[1].split(",")
    cell = {"n": lambda p: str(p["n"]), "from": lambda p: place_name(p["from"]),
            "to": lambda p: place_name(p["tile"]),
            "tile": lambda p: tile_name(p["tile"]),
            "points": lambda p: str(p["points"]), "army": lambda p: slots_text(mem, p["army"]),
            "messages": lambda p: ", ".join(p["messages"]) or "none"}
    if unknown := [c for c in columns if c not in cell]:
        raise ValueError(f"`{what}`: unknown column(s) {unknown} (of {', '.join(cell)})")
    return [[cell[c](p) for c in columns] for p in done]


def off_tile(mem, name):
    """The tile a step `walk = "off"` goes to (E08 T100b, batch E11b's E11-16: a step off a
    shared tile): the first of the hero's eight neighbours, the four straight ones first (north,
    east, south, west, then north-east, south-east, south-west, north-west), that its player may
    walk to without visiting or meeting anything (h3mem.open_tiles: explored, no object's class,
    not closed, outside every guard), of water for a hero in a boat and of land for one on foot."""
    hero = mem.hero_named(name)
    x, y, z = hero["tile"]
    open_ = mem.open_tiles(hero["owner"], z, water=bool(hero["status"] & h3mem.IN_BOAT))
    for dx, dy in ((0, -1), (1, 0), (0, 1), (-1, 0), (1, -1), (1, 1), (-1, 1), (-1, -1)):
        if (x + dx, y + dy) in open_:
            return [x + dx, y + dy] + ([z] if z else [])
    raise RuntimeError(f"{name} on {x},{y},{z}: no open neighbour to step off to")


# -- Replay Opponent Turn (E08 T100a: batch E11a's E11-18) ----------------------------------------
# adventure_command 0x409A70's control 9 (its switch 0x409AB4) runs adventure_options_run
# 0x41AB00: the modal dialog of 0x4051D0 (AdvOpts.pcx) with View World 1 (AdvView.def), the Puzzle
# Map 2 (AdvPuz.def), the scenario's information 3 (AdvInfo.def), Dig 4 (AdvDig.def), Replay
# Opponent Turn 5 (AdvTurn.def, enabled by 0x49DA70) and OK 30722 (iOk6432.def); its result 5
# calls turn_records_replay 0x49D7A0, which holds the byte 0x696A04 at 1 while it plays the
# turn's records back (read in the code, E08 T100a). The panel's button is the map dialog's
# item 9 (observed under Wine).
OPTIONS_BUTTON, REPLAY_ITEM, OPTIONS_OK = 9, 5, 30722
DIG_ITEM, DIG_KEY = 4, "d"  # E09 T75 (batch TWN-8c): the dig (dig_step)
REPLAYING = 0x696A04
REPLAY_LIMIT = 300  # seconds a replay may take before the batch stops


# -- The Obelisks and the puzzle map (E09 T75: batch TWN-8b) ---------------------------------------
# A human's first Obelisk visit shows ADVEVENT 96, then puzzle_map_show 0x41A7F0 (visit_obelisk_case
# 0x4A9872): the shown mask filled for the viewing player (puzzle_pieces_revealed 0x4BAF00, flag
# 0), the dialog built (puzzle_dialog_construct 0x52C1E0, vtable h3mem.PUZZLE_DIALOG) and, with
# obelisks, the map drawn and the pieces dissolved before it runs modal: the window is read while
# it is the topmost dialog (puzzle_state) and closed by its OK (item 30722; Enter, its hot key).
# The Adventure Options' item 2 (AdvPuz.def, adventure_options_run 0x41AB00) opens it on purpose
# (puzzle_view). After ADVEVENT 96's OK the walk waits for the window (PUZZLE_WAIT s), so that the
# pieces drawn under the dissolve are not taken for a message's OK.
PUZZLE_ITEM, PUZZLE_OK, PUZZLE_MESSAGE, PUZZLE_WAIT = 2, 30722, "ADVEVENT:96", 10.0
# The factions by number (game +0x1F6B0, puzzle_faction_codes 0x681880's order).
FACTION_NAMES = ("castle", "rampart", "tower", "inferno", "necropolis", "dungeon", "stronghold",
                 "fortress", "conflux")


def faction_name(faction):
    """E09 T75: a faction's name by number (FACTION_NAMES), the number itself outside 0 to 8."""
    return FACTION_NAMES[faction] if 0 <= faction < len(FACTION_NAMES) else str(faction)


def puzzle_state(mem):
    """E09 T75: the puzzle window as it shows (the topmost dialog, h3mem.Mem.puzzle_dialog): the
    viewer (the current player: in the hot seat viewing_player 0x4CEA20's), the dialog's faction
    (+0x128), the uncovered ranks (puzzle_shown_mask, ascending) and their pieces in that order
    (puzzle_piece_order of the faction), the viewer's bonus byte (+0x38) and its obelisk marks
    (how many hold its bit) of the count."""
    shown = mem.puzzle_dialog()
    if shown is None:
        raise RuntimeError("the puzzle window is not the topmost dialog")
    viewer, faction = mem.current_player(), shown["faction"]
    ranks = mem.puzzle_mask()
    order = mem.piece_order(faction) if 0 <= faction < h3mem.PUZZLE_FACTIONS else None
    held = mem.obelisks()
    return {"viewer": viewer, "faction": faction, "ranks": ranks,
            "pieces": [order[r] for r in ranks] if order else None,
            "bonus": mem.puzzle_bonus(viewer) if 0 <= viewer < 8 else None,
            "visited": sum(1 for m in held["marks"] if 0 <= viewer < 8 and m >> viewer & 1),
            "count": held["count"]}


def close_puzzle(game, mem):
    """E09 T75: the puzzle window closed by its OK (item 30722), Enter when it stays; how it
    closed (`ok`, `Return`), `open` when it did not."""
    for how in ("ok", "Return"):
        if screen_kind(mem) != "puzzle":
            break
        if how == "ok":
            game.click(*item_centre(mem, PUZZLE_OK), 0.3)
            game.move(*PARK)
        else:
            game.key(how, 0.5)
        try:
            wait_for(lambda: screen_kind(mem) != "puzzle", "the puzzle window closed", 5)
            quiet_screen(game)
            return how
        except TimeoutError:
            pass
    return "open" if screen_kind(mem) == "puzzle" else "closed"


def puzzle_view(game, mem, name):
    """A step `puzzle = true` (E09 T75, batch TWN-8b: the puzzle before any visit): with the step's
    hero selected, the panel's Adventure Options (the map's item 9), its Puzzle Map (item 2), the
    window read as it shows (puzzle_state) and closed. Returns the observation (`puzzles`)."""
    select(game, mem, name)
    game.move(*PARK)
    quiet_screen(game)
    if screen_kind(mem) != "map":
        raise RuntimeError(f"the puzzle map from the {screen_kind(mem)} screen")
    shown = mem.dialog()["at"]
    game.click(*item_centre(mem, OPTIONS_BUTTON), 0.3)
    game.move(*PARK)
    wait_for(lambda: (mem.dialog() or {}).get("at") != shown, "the Adventure Options dialog", 5)
    quiet_screen(game)
    if PUZZLE_ITEM not in {i["id"] for i in mem.dialog_items()}:
        raise RuntimeError(f"the dialog (vtable {mem.dialog()['vtable']:#x}) has no item "
                           f"{PUZZLE_ITEM}")
    game.click(*item_centre(mem, PUZZLE_ITEM), 0.3)
    game.move(*PARK)
    wait_for(lambda: screen_kind(mem) == "puzzle", "the puzzle window", PUZZLE_WAIT)
    quiet_screen(game, 1.0)
    state = puzzle_state(mem)
    closed = close_puzzle(game, mem)
    if closed == "open":
        raise RuntimeError("the puzzle window does not close")
    game.wait("adventure", 10)
    return {"hero": name, "puzzles": [state], "puzzle_closed": closed, "messages": [],
            "message_pictures": [], "order": [f"puzzle ({len(state['ranks'])} pieces)"]}


def puzzle_text(state, part=None):
    """E09 T75: a puzzle window's read in one line: `red, castle (0): 6 pieces; ranks 0, 2, …;
    pieces 17, 3, …` (the pieces by rank, through the faction's order table), or one part
    (`count`, `ranks`, `pieces`, `viewer`, `faction`, `bonus`, `visited`: the viewer's marks of
    the obelisks' count); `none` without a window."""
    if state is None:
        return "none"
    texts = {"count": str(len(state["ranks"])),
             "ranks": ", ".join(map(str, state["ranks"])) or "none",
             "pieces": ("none" if not state["ranks"] else
                        ", ".join(map(str, state["pieces"])) if state["pieces"] is not None
                        else "no order table"),
             "viewer": colour_name(state["viewer"]),
             "faction": f"{faction_name(state['faction'])} ({state['faction']})",
             "bonus": str(state["bonus"]),
             "visited": f"{state['visited']} of {state['count']}"}
    if part:
        return texts[part]
    return (f"{texts['viewer']}, {texts['faction']}: {texts['count']} pieces; ranks "
            f"{texts['ranks']}; pieces {texts['pieces']}")


def puzzles_text(states):
    """E09 T75: every puzzle window of a step: `1 window: 6 pieces`; `none`."""
    if not states:
        return "none"
    return (f"{len(states)} window{'s' if len(states) > 1 else ''}: "
            + ", ".join(f"{len(s['ranks'])} pieces" for s in states))


def obelisks_text(held, part=None):
    """E09 T75: the obelisks as the game holds them (h3mem.Mem.obelisks): `count 5; 0 (8,10):
    none, 1 (11,10): red, …`, each map Obelisk by its index with its entrance and its mark's
    colours (a mark byte beyond the map's obelisks that is not 0 listed too, `index 7 (no
    obelisk): red`), or one part (`count`, `marks`)."""
    by_index = {o["index"]: o for o in held["obelisks"]}
    out = []
    for o in sorted(held["obelisks"], key=lambda o: o["index"]):
        mark = held["marks"][o["index"]] if 0 <= o["index"] < h3mem.OBELISK_LIMIT else 0
        colours = ", ".join(colour_name(c) for c in h3mem.mark_colours(mark)) or "none"
        out.append(f"{o['index']} ({tile_name(o['tile'])}): {colours}")
    for k, mark in enumerate(held["marks"]):
        if mark and k not in by_index:
            colours = ", ".join(colour_name(c) for c in h3mem.mark_colours(mark))
            out.append(f"index {k} (no obelisk): {colours}")
    marks = "; ".join(out) or "none"
    if part == "count":
        return str(held["count"])
    if part == "marks":
        return marks
    return f"count {held['count']}; {marks}"


def factions_text(mem):
    """E09 T75: each colour's faction at the setup (game +0x1F6B0, i32 a colour): `red castle (0),
    blue castle (0); the others -1`; every colour listed when the others differ."""
    got = [mem.start_record(c)["faction"] for c in range(8)]
    named = [f"{COLOURS[c]} {faction_name(f)} ({f})" for c, f in enumerate(got) if 0 <= f < 9]
    rest = [f for f in got if not 0 <= f < 9]
    if rest and len(set(rest)) == 1:
        return ", ".join(named) + f"; the others {rest[0]}"
    return ", ".join(named + [f"{COLOURS[c]} {f}" for c, f in enumerate(got) if not 0 <= f < 9])


# -- The dig and the tiles' objects (E09 T75: batch TWN-8c) ----------------------------------------
# The dig of the selected hero on its own tile (hero_dig 0x40EC90; survey E09-travel-grail.md §7):
# the Adventure Options' Dig (item DIG_ITEM, AdvDig.def; adventure_options_run 0x41AB00) or the key
# D. Its refusals and its results are messages (GENRLTXT 57 the points not the day's maximum, 248
# a full backpack, 61 water, 98 not diggable, 59 the Grail found, 60 nothing), closed by their OK as
# a walk's (settle: `messages`, `order`); a dig that passes places a Hole (class 124) in the tile's
# draw list (h3mem.Mem.tile_objects: `hole`, `tile_objects:x,y`) and sets the points to 0.
def dig_step(game, mem, name, how=True):
    """A step `dig = true` (or `"options"`: the panel's Adventure Options, the map's item 9, then
    its Dig, item 4) or `dig = "key"` (the key D; E09 T75, batch TWN-8c): with the step's hero
    selected and the view on it, the dig asked once, then the step waits as a walk's (settle: the
    message's OK clicked, its record kept). A Dig item whose click leaves the dialog open (the
    item disabled) is noted and the dialog closed by its OK. Returns the observation: `dig` how
    (`options (Dig state 0x6)`, `key D`), the points before and after, the Hole on the tile
    before (`hole_before`) and the messages."""
    if how not in (True, "options", "key"):
        raise ValueError(f"`dig = {how!r}`: true, \"options\" or \"key\" (E09 T75)")
    hero = select(game, mem, name)
    index, (x, y, z) = hero["index"], hero["tile"]
    centre(game, mem, x, y, z)
    game.move(*PARK)
    quiet_screen(game)
    if screen_kind(mem) != "map":
        raise RuntimeError(f"a dig from the {screen_kind(mem)} screen")
    before = observe(mem, index)
    hole_before = hole_text(mem, x, y, z)
    if how in (True, "options"):
        shown = mem.dialog()["at"]
        game.click(*item_centre(mem, OPTIONS_BUTTON), 0.3)
        game.move(*PARK)
        wait_for(lambda: (mem.dialog() or {}).get("at") != shown, "the Adventure Options dialog", 5)
        quiet_screen(game)
        options = mem.dialog()
        items = {i["id"]: i for i in mem.dialog_items()}
        if DIG_ITEM not in items:
            raise RuntimeError(f"the dialog (vtable {options['vtable']:#x}) has no item {DIG_ITEM}")
        done = f"options (Dig state {items[DIG_ITEM]['state']:#x})"
        game.click(*item_centre(mem, DIG_ITEM), 0.3)
        game.move(*PARK)
        try:
            wait_for(lambda: (mem.dialog() or {}).get("at") != options["at"],
                     "the Adventure Options closed", 5)
        except TimeoutError:
            done += ": the dialog stayed open, closed by its OK"
            game.click(*item_centre(mem, OPTIONS_OK), 0.3)
            game.move(*PARK)
    else:
        game.key(DIG_KEY, 0.5)
        done = "key D"
    after, events = settle(game, mem, index)
    return {"hero": name, "index": index, "dig": done, "from": before["tile"],
            "tile": after["tile"], "moved": after["tile"] != before["tile"],
            "points_before": before["points"], "points": after["points"],
            "hole_before": hole_before, **events}


def tile_objects_text(mem, x, y, z=0):
    """E09 T75: the objects a tile's draw list holds, bottom to top (h3mem.Mem.tile_objects):
    `object 3 class 36.0 (AVZgrail.def; anchor 30,30, cell 0,0, layer 0)`, joined by `; `;
    `none`."""
    found = mem.tile_objects(x, y, z)
    return "; ".join(
        f"object {o['object']} class {o['class']}.{o['subclass']} ({o['picture'] or '?'}; anchor "
        f"{tile_name(o['anchor']) if o['anchor'] else '?'}, cell {o['cell'][0]},{o['cell'][1]}, "
        f"layer {o['layer']})" for o in found) or "none"


def hole_text(mem, x, y, z=0):
    """E09 T75: whether a tile's draw list holds a Hole (class 124, as tile_diggable 0x4FCCF0
    tests): `yes (object 41)`, `no`."""
    found = [o["object"] for o in mem.tile_objects(x, y, z) if o["class"] == h3mem.HOLE_CLASS]
    return f"yes (object {', '.join(map(str, found))})" if found else "no"


def mood_text(mem, part):
    """E09 T75 (batch TWN-8c): the hero screen's morale or luck as it shows them (its pictures 116
    and 117, imrl42.def and ilck42.def: the frame the value + 3, as the status window's
    hero_morale + 3, status_hero_create 0x451AB0): `+1 (frame 4)`; `no hero screen`."""
    if screen_kind(mem) != "hero":
        return "no hero screen"
    wanted = SCREEN_ITEMS["hero"][part]
    item = next((i for i in mem.dialog_items() if i["id"] == wanted), None)
    if item is None:
        return f"no item {wanted}"
    shown = item["frame"] - 3
    return f"{shown:+d} (frame {item['frame']})" if shown else f"0 (frame {item['frame']})"


# -- The scenario's information and the won scenario's score (E10 T11: batch GAM-2f to -2l) -------
# I on the adventure map (adventure_key_down's case for the scan code 0x17, 0x4094CB; the same
# as Adventure Options' item 3, adventure_options_run 0x41ABAC) runs the scenario's information
# (0x513740: the modal dialog 0x567290 builds; its texts drawn as the scenario screen's,
# E27 design §3.5). The won scenario's score screen (scenario_score_screen 0x4F3AB0, E27 §5.5)
# ends at a left press; then the new entry's dialog (high_score_entry 0x4E91D0, vtable 0x63EBBC:
# the name's edit 501, at most 40 characters, its text not an item string the harness reads;
# Enter its OK) makes the entry in the scenarios' table (h3mem.Mem.newest_score).
INFO_KEY, SCORE_ENTRY_VTABLE, SCORE_NAME_LIMIT = "i", 0x63EBBC, 40
# The conditions' marks (E27 design §3.5: the victory's frame its code, 11 none; the loss's its
# kind, 3 none).
INFO_MARKS = ("scnrvict.def", "scnrloss.def")
CONDITION_TEXTS = range(225, 236)  # GENRLTXT 225 to 235: the conditions' texts (234: "also")
SCORE_PRESS = (60, 60)  # on the score screen, outside where the entry's dialog will stand


def info_label(text, victories, losses, word_or, also=""):
    """E10 T11: a text of the scenario's information as the records it was made of: a victory
    text (vcdesc.txt's record n, `[VCDESC:n]`), a loss text (`[LCDESC:n]`), a special victory and
    the standard joined by GENRLTXT 5 (`[VCDESC:6] [GENRLTXT:5] [VCDESC:0]`, E27 design §3.5);
    a text ending in `also` (GENRLTXT 234, the standard allowed too: observed, run GAM-2g) its
    head's label and `[GENRLTXT:234]`; a text one of the conditions' records formats
    (CONDITION_TEXTS: GENRLTXT 230 with the hero's name); else h3lod.label's (the map's name
    and description, the players' names: `[other: n characters]`). `victories` and `losses`
    are the tables' texts by record."""
    if h3lod.LABELLED.fullmatch(text):
        return text  # numbers and punctuation
    plain = " ".join(text.split())
    if also and plain.endswith(also) and plain != also:
        head = plain[:-len(also)].strip()
        return f"{info_label(head, victories, losses, word_or)} [GENRLTXT:234]"

    def one(part):
        for name, rows in (("VCDESC", victories), ("LCDESC", losses)):
            if part in rows:
                return f"[{name}:{rows.index(part)}]"
        return None

    if (got := one(plain)) is not None:
        return got
    sep = f" {word_or} "
    if word_or and sep in plain:
        left, right = plain.split(sep, 1)
        if one(left) and one(right):
            return f"{one(left)} [GENRLTXT:5] {one(right)}"
    found = [n for n in h3lod.matches("GENRLTXT.TXT", plain) if n.isdigit()
             and int(n) in CONDITION_TEXTS]
    if found:
        return f"[GENRLTXT:{found[0]}]"
    return h3lod.label(text)


def scenario_info(game, mem, dump):
    """A step `info = "<name>"` (E10 T11, batch GAM-2f's GAM-2-3): I pressed on the adventure map,
    the scenario's information read while it shows (its vtable; the conditions' marks,
    INFO_MARKS: the DEF and its frame; its texts labelled by info_label: observed under Wine,
    run GAM-2f, the victory's text GENRLTXT 235 and the loss's 228 for the standard ones) and
    the screen dumped (`<out>/<name>.xwd`, for an agent to look at), then closed by Enter
    (Escape when it stays). Returns the observation."""
    game.move(*PARK)
    quiet_screen(game)
    shown = mem.dialog()["at"]
    game.key(INFO_KEY, 0.5)
    wait_for(lambda: (mem.dialog() or {}).get("at") != shown, "the scenario's information", 5)
    quiet_screen(game, 1.0)
    info = mem.dialog()
    tables = [[row[0].strip() for row in h3lod.table(n)] for n in ("VCDESC.TXT", "LCDESC.TXT")]
    general = h3lod.table("GENRLTXT.TXT")
    word_or, also = general[5][0].strip(), " ".join(general[234][0].split())
    marks, texts = [], []
    for item in mem.dialog_items():
        if item["vtable"] == h3mem.PICTURE_VTABLE and item["def"]:
            name = mem.c_string(item["def"] + h3mem.DEF_NAME, 13).lower()
            if name in INFO_MARKS:
                marks.append(f"{name} frame {item['frame']}")
        elif item["text"] and item["text"].strip():
            texts.append(info_label(item["text"], *tables, word_or, also))
    path = game.out / f"{dump}.xwd"
    game.dump(path)
    for key in ("Return", "Escape"):
        if (mem.dialog() or {}).get("at") == shown:
            break
        game.key(key, 1.0)
    if (mem.dialog() or {}).get("at") != shown:
        raise RuntimeError("the scenario's information does not close")
    quiet_screen(game)
    return {"info": {"vtable": f"{info['vtable']:#x}", "marks": marks, "texts": texts,
                     "dump": f"<out>/{path.name}"},
            "messages": [], "message_pictures": []}


def score_step(game, mem, name, dump):
    """A step `score = "<dump>"` after the won screen (E10 T11, batch GAM-2l): the score screen
    dumped (`<out>/<dump>.xwd`), a left press, the new entry's dialog's name cleared and typed
    (`name`: the step's `name`, default "Red"), Enter; the entry the game made then
    (h3mem.Mem.newest_score: its row, the final score and the days). Returns the
    observation."""
    obs = {"score": True, "messages": [], "message_pictures": []}
    path = game.out / f"{dump}.xwd"
    game.dump(path)
    obs["score_dump"] = str(path)
    end = time.monotonic() + 30
    while (mem.dialog() or {}).get("vtable") != SCORE_ENTRY_VTABLE:
        if time.monotonic() > end:
            raise TimeoutError("the high score's entry did not show")
        game.click(*SCORE_PRESS, 0.3)
        try:
            wait_for(lambda: (mem.dialog() or {}).get("vtable") == SCORE_ENTRY_VTABLE, "", 5.0)
        except TimeoutError:
            pass
    time.sleep(1.0)  # the clip stopped (E27 §5.5); no settle: a frame may still come
    for _ in range(SCORE_NAME_LIMIT):
        game.key("BackSpace", 0.02)
    h3drive.run("xdotool", "type", "--delay", "50", name)
    game.key("Return", 1.0)
    wait_for(lambda: (mem.dialog() or {}).get("vtable") != SCORE_ENTRY_VTABLE,
             "the high score's entry closed", 10.0)
    obs["score_entry"] = mem.newest_score()
    return obs


def score_text(entry):
    """E10 T11: the new high score entry (h3mem.Mem.newest_score) in one line: `score 285; days
    22`, `none` while the game made none (its row, which the earlier entries of the run
    directory's HiScore.dat decide, is the observation's only)."""
    if entry is None:
        return "none"
    return f"score {entry['score']}; days {entry['days']}"


def conditions_text(c, hero_name):
    """E10 T11: the game's conditions (h3mem.decode_conditions) in one line: `victory 5 (standard 1,
    computers 0, hero GAM-2-3b); met no; loss 255 (none)`; 255 the standard alone. `hero_name`
    names a hero type."""
    def colour(c):
        return COLOURS[c] if 0 <= c < len(COLOURS) else str(c)

    code, loss = c["victory"], c["loss"]
    text = f"victory {code}" + (" (the standard alone)" if code == 255 else
                                f" (standard {c['standard']}, computers {c['computers']}"
                                + (f", hero {hero_name(c['hero'])}" if code == 5 else "") + ")")
    text += f"; met {'by ' + colour(c['met_by']) if c['met'] else 'no'}"
    text += f"; loss {loss}" + (" (none)" if loss == 255 else
                                f" (hero {hero_name(c['loss_hero'])})" if loss == 1 else "")
    if loss != 255:
        text += f"; loss met {'by ' + colour(c['loss_met_by']) if c['loss_met'] else 'no'}"
    return text


def grail_text(g):
    """E10 T11: the Grail's place, the finder and the conquest flag (h3mem.Mem.grail) in one line:
    `at 12,17,0 (present 1); finder red; conquest 0`."""
    finder = COLOURS[g["finder"]] if 0 <= g["finder"] < len(COLOURS) else "none"
    return (f"at {','.join(map(str, g['tile']))} (present {g['exists']}); finder {finder}; "
            f"conquest {g['conquest']}")


def view_holds(corner, box):
    """Whether the view at `corner` (x, y, level) holds a tile of `box` ([x0, y0, x1, y1], the
    surface; MAP_AREA's whole tiles)."""
    x, y, z = corner
    x0, y0, x1, y1 = box
    across, down = MAP_AREA[2:]
    return z == 0 and x <= x1 and x0 < x + across and y <= y1 and y0 < y + down


def replay(game, mem, name, plan):
    """Replay Opponent Turn (E08 T100a, batch E11a's E11-18): with the step's hero selected, the
    panel's Adventure Options button (the map's item 9), then the dialog's Replay Opponent Turn
    (item 5), on the frozen clock: stepped 20 ms at a time (`Game.clock`), the replay's flag
    (0x696A04) and the view's top-left tile and level are read after each step, each new view
    kept in order with its time (ms from the click) and the screen, once it rests, dumped there
    (at most `dumps`, default 60: `<out>/replay-<ms>.xwd`; a dump taken without the frozen clock
    showed the view before, the first run's; `dumps = "every"` after every step, at most 150);
    `watch = [x0, y0, x1, y1]` names the surface tiles
    whose views are listed apart. A replay that does not start in 5 s of the game's time (the
    item disabled: nothing plays) leaves the dialog by its OK. Returns the observation."""
    plan = plan if isinstance(plan, dict) else {}
    hero = select(game, mem, name)
    game.move(*PARK)
    quiet_screen(game)
    if screen_kind(mem) != "map":
        raise RuntimeError(f"Replay Opponent Turn from the {screen_kind(mem)} screen")
    obs = {"hero": name, "index": hero["index"], "replay_views": [], "replay_dumps": [],
           "view_before": [*mem.view(), mem.view_level()], "watch": plan.get("watch")}
    shown = mem.dialog()["at"]
    game.click(*item_centre(mem, OPTIONS_BUTTON), 0.3)
    game.move(*PARK)
    wait_for(lambda: (mem.dialog() or {}).get("at") != shown, "the Adventure Options dialog", 5)
    quiet_screen(game)
    options = mem.dialog()
    items = {i["id"]: i for i in mem.dialog_items()}
    if REPLAY_ITEM not in items:
        raise RuntimeError(f"the dialog (vtable {options['vtable']:#x}) has no item {REPLAY_ITEM}")
    obs["options"] = {"vtable": f"{options['vtable']:#x}", "replay_state": items[REPLAY_ITEM]["state"],
                      "items": sorted(items)}
    point = item_centre(mem, REPLAY_ITEM)
    game.clock("freeze")
    game.click(*point, 0)
    game.move(*PARK)
    ms, step = 0, 20
    while not mem.read(REPLAYING, 1)[0] and ms < 5000:
        game.clock(f"step {step}")
        ms += step
    if not mem.read(REPLAYING, 1)[0]:
        game.clock("run")
        obs["replay"] = "not started"
        if (mem.dialog() or {}).get("at") == options["at"]:
            obs["replay"] = "not started: the dialog stayed open (the item disabled?)"
            game.click(*item_centre(mem, OPTIONS_OK), 0.3)
            game.move(*PARK)
        quiet_screen(game)
        obs["view_after"] = [*mem.view(), mem.view_level()]
        return obs
    began, last = ms, None
    every = plan.get("dumps") == "every"
    limit = 150 if every else plan.get("dumps", 60)
    try:
        while mem.read(REPLAYING, 1)[0]:
            if ms - began > REPLAY_LIMIT * 1000:
                raise TimeoutError(f"the replay does not end in {REPLAY_LIMIT} s of its time")
            corner = [*mem.view(), mem.view_level()]
            new = corner != last
            if new:
                last = corner
                obs["replay_views"].append({"corner": corner, "ms": ms})
            if (new or every) and len(obs["replay_dumps"]) < limit:
                game.settled()
                path = game.out / f"replay-{ms:05d}.xwd"
                game.dump(path)
                obs["replay_dumps"].append({"dump": path.name, "corner": corner, "ms": ms})
                if new:
                    obs["replay_views"][-1]["dump"] = path.name
            game.clock(f"step {step}")
            ms += step
    finally:
        game.clock("run")
    obs["replay"] = f"played ({ms - began} ms of the game's time, from {began} ms after the click)"
    quiet_screen(game, 1.0)
    obs["view_after"] = [*mem.view(), mem.view_level()]
    return obs


def replay_value(obs, what):
    """The observations of a `replay` step (E08 T100a): `replay` (played and how long, or not
    started), `replay:views` (each new view's top-left tile and level in order, `x,y,level`, `→`
    between), `replay:watched` (the views holding a tile of the step's `watch`, with their
    dumps; `none`), `replay:options` (the dialog's vtable, the item's state, its item ids),
    `view:before`, `view:after` (the view's corner before the dialog and after the replay) and
    `view:size` (MAP_AREA's whole tiles across and down)."""
    if what == "view:size":
        return f"{MAP_AREA[2]} x {MAP_AREA[3]} (the map area's whole tiles)"
    if "replay" not in obs:
        return "no replay"
    if what == "replay":
        return obs["replay"]
    if what == "replay:views":
        return " → ".join(",".join(map(str, v["corner"])) for v in obs["replay_views"]) or "none"
    if what == "replay:watched":
        box = obs.get("watch")
        if not box:
            raise ValueError("`replay:watched` needs the step's `replay = { watch = [...] }`")
        held = [v for v in obs["replay_views"] if view_holds(v["corner"], box)]
        return ", ".join(",".join(map(str, v["corner"])) + (f" ({v['dump']})" if "dump" in v
                                                              else "") for v in held) or "none"
    if what == "replay:options":
        o = obs["options"]
        return (f"vtable {o['vtable']}, item {REPLAY_ITEM} state {o['replay_state']:#x}, items "
                + " ".join(map(str, o["items"])))
    if what in ("view:before", "view:after"):
        return ",".join(map(str, obs[what.replace(":", "_")]))
    raise ValueError(f"unknown replay observation `{what}`")


# -- the hero screen (E08 T37a: batch E5's E5-3b and E5-10b) --------------------------------------
# The hero screen's artifact places (800 x 600; the README's table): the backpack's five visible
# places from the left, and each worn slot's place, by h3mem.ARTIFACT_SLOTS' names (centres of
# 44 x 44 places). Checked in the original under Wine (E08 T37a): the backpack's, the feet's and misc
# 1's; since E08 T47a every one against its item's box in memory (worn position p is item 2 + p,
# backpack place k item 40 + k: SCREEN_ITEMS), each within a pixel of the box's centre.
BACKPACK_PLACES = (425, 387, 46, 5)  # the first place's centre, the step, the places shown
SLOT_PLACES = {
    "head": (531, 52), "shoulders": (590, 264), "neck": (531, 102), "right hand": (405, 91),
    "left hand": (584, 206), "torso": (531, 153), "right ring": (453, 91),
    "left ring": (632, 206), "feet": (537, 317), "misc 1": (405, 165), "misc 2": (421, 215),
    "misc 3": (437, 265), "misc 4": (453, 315), "misc 5": (403, 318),
}


def spell_id(mem, name):
    """A spell's id by its name in the game's spell table (E08 T139a)."""
    for spell in range(h3mem.SPELL_COUNT):
        if mem.spell_name(spell) == name:
            return spell
    raise ValueError(f"no spell named {name!r}")


def cast_entry(entry):
    """A cast's `hover` or `targets` entry (E08 T139a): [x, y], [x, y, dx, dy] (the pointer dx, dy
    pixels from the drawn tile's top-left corner, else its centre) or { at = [x, y], offset = [dx,
    dy], record, note } (read right after it): (tile, offset or None, record, note)."""
    if isinstance(entry, dict):
        return (list(entry["at"]), entry.get("offset"), entry.get("record", {}),
                entry.get("note", {}))
    return list(entry[:2]), (list(entry[2:4]) if len(entry) == 4 else None), {}, {}


def cast_point(mem, tile, offset):
    """The screen point for a tile of the view (E08 T139a): its centre, or `offset` pixels from
    its drawn top-left corner (E15-16's pointer in a tile's lower 8 pixel rows, which pick the row
    below: tiles are drawn from y 8 + 32 j but picked at y / 32, survey E08-spells.md §8.2)."""
    x, y = tile_point(mem, *tile)
    return (x, y) if offset is None else (x - TILE // 2 + offset[0], y - TILE // 2 + offset[1])


def target_read(game, mem, point):
    """The mouse to `point` over a target dialog and what the dialog made of it (E08 T139a;
    door_target_proc 0x491900): the cell it saw (the manager's +0xEC, +0xF0: the point / 32), the
    tile that cell picks (the view's corner plus the cell, view_cell_tile 0x407B10), the cursor
    (type, frame) and the accept flag (the window manager's +0x38). The mouse goes to the cell
    beside first, so that the point's cell is a new one (the dialog reads a tile only then)."""
    cell = (point[0] // TILE, point[1] // TILE)
    away = (point[0] - TILE, point[1]) if point[0] - TILE >= MAP_AREA[0] else (point[0] + TILE,
                                                                               point[1])
    game.move(*away)
    wait_for(lambda: mem.view_cell() == (away[0] // TILE, away[1] // TILE),
             lambda: f"the target dialog's cell at {away} (it holds {mem.view_cell()})")
    game.move(*point)
    wait_for(lambda: mem.view_cell() == cell,
             lambda: f"the target dialog's cell at {point} (it holds {mem.view_cell()})")
    time.sleep(0.3)
    vx, vy = mem.view()
    return {"point": list(point), "cell": list(cell), "picked": [vx + cell[0], vy + cell[1]],
            "cursor": mem.cursor()[:2], "accept": mem.modal_answer()}


def cast_quiet(game, mem, obs, index, limit=30.0):
    """After a cast's book or target dialog (E08 T139a): each message's record kept (in order, in
    obs["messages"]) and its OK clicked, any screen but the map, the book and a target dialog
    (a spell's view: View Earth's) closed by Escape, until the map shows with the hero's tile,
    points and spell points unchanged for QUIET seconds (a door's dissolve over); returns early
    while the book or a target dialog shows."""
    last, since, end = None, time.monotonic(), time.monotonic() + limit
    while time.monotonic() < end:
        kind = screen_kind(mem)
        if kind == "message":
            obs["messages"].append(message_record(mem))
            click_item(game, mem, "ok", None)
            last = None
            continue
        if kind == "target" or mem.spell_book():
            return
        if kind not in ("map", None):
            game.key("Escape", 1.0)
            game.move(*PARK)
            last = None
            continue
        hero = mem.hero(index)
        now = (tuple(hero["tile"]), hero["points"], hero["spell_points"])
        if now != last:
            last, since = now, time.monotonic()
        elif time.monotonic() - since >= QUIET:
            game.settled()
            return
        time.sleep(0.1)
    game.dump(game.out / "cast-stuck.xwd")
    raise RuntimeError(f"the cast does not end (the display: {game.out / 'cast-stuck.xwd'})")


def cast_reads(mem, obs, first, index, record, note, messages=()):
    """An entry's `record` and `note` of a cast (E08 T139a), read right after it as an action's
    (run_actions): the step's hero before the step and now, the entry's messages."""
    now = {"before": first, "after": snapshot(mem, index), "messages": list(messages),
           "cast": obs["cast"]}
    obs["actions"].append({
        "record": {field: record_value(now, field, what, mem) for field, what in record.items()},
        "notes": [f"{label}: {got}" for label, what in note.items()
                  if (got := value(now, what, mem)) != "none"]})


def target_play(game, mem, plan, obs, first, index):
    """A target dialog's part of a cast (E08 T139a, batch E15; survey E08-spells.md §8.2, §6):
    the mouse over each `hover` entry in turn (target_read: the cursor, the tile picked, the
    accept flag), then a left click on each `targets` entry (`target` one) while the dialog
    shows (an entry after it closed: `not clicked`), each click's messages and how it left the
    dialog kept; a dialog still open after them cancelled (`cancel`: "escape", the default, or
    "right", a right click where the mouse is)."""
    cast = obs["cast"]
    for entry in plan.get("hover", []):
        tile, offset, record, note = cast_entry(entry)
        cast["hovers"].append({"tile": tile, **target_read(game, mem, cast_point(mem, tile,
                                                                                 offset))})
        if record or note:
            cast_reads(mem, obs, first, index, record, note)
    targets = plan.get("targets", [plan["target"]] if "target" in plan else [])
    for entry in targets:
        tile, offset, record, note = cast_entry(entry)
        click, heard = {"tile": tile, "messages": []}, len(obs["messages"])
        if mem.target_dialog() is None:
            click["result"] = "not clicked: the dialog had closed"
        else:
            click.update(target_read(game, mem, cast_point(mem, tile, offset)))
            game.click(*click["point"], 0.8)
            if mem.target_dialog() is not None:
                click["result"] = "the dialog stays open"
            else:
                game.move(*PARK)
                cast_quiet(game, mem, obs, index)
                click["result"] = "the dialog closed"
            click["messages"] = obs["messages"][heard:]
        cast["clicks"].append(click)
        if record or note:
            cast_reads(mem, obs, first, index, record, note, click["messages"])
    if mem.target_dialog() is not None:
        how = plan.get("cancel", "escape")
        if how == "right":
            h3drive.run("xdotool", "click", "3")
            time.sleep(0.8)
        elif how == "escape":
            game.key("Escape", 0.8)
        else:
            raise ValueError(f"`cancel = {how!r}`: \"escape\" or \"right\"")
        heard = len(obs["messages"])
        game.move(*PARK)
        cast_quiet(game, mem, obs, index)
        cast["cancel"] = {"how": how, "closed": mem.target_dialog() is None,
                          "messages": obs["messages"][heard:]}


def target_text(read):
    """A target dialog's reading (target_read; E08 T139a): `cursor 0/41, picks 17,19 (cell 9,17),
    accept 1`."""
    return (f"cursor {read['cursor'][0]}/{read['cursor'][1]}, picks {tile_name(read['picked'])} "
            f"(cell {read['cell'][0]},{read['cell'][1]}), accept {read['accept']}")


def cast_text(cast, part, mem):
    """A cast step's part (E08 T139a; `cast:<part>`): `book` (opened, refused: <record>, nothing),
    `button` (the cast button's state before its click), `listed` (the book page's spells and
    their places: `Dimension Door (place 0)`; `none`), `place`, `view` (what the book's click
    showed), `dialog` (the target dialog: `door (0x63db9c)`, `none`), `hovers`, `hover:<n>` (from
    1; target_text), `clicks`, `click:<n>` (the tile, target_text, how the dialog was left, the
    messages after it), `cancel`, `spell_points` (`20 then 8`)."""
    if not cast:
        return "no cast"
    if part in ("book", "dialog"):
        return cast[part]
    if part in ("button", "view", "town_gate", "town_gate_items"):
        # E10 T5a: Town Portal's town list (`town_gate`: its texts, labelled; its items' ids).
        return cast.get(part, "none")
    if part == "listed":
        if "listed" not in cast:
            return "the book did not open"
        return ", ".join(f"{mem.spell_name(s)} (place {k})" for k, s in cast["listed"]) or "none"
    if part == "place":
        return str(cast.get("place", "none"))
    if part == "spell_points":
        return f"{cast['before']} then {cast['after']}"

    def clicked(c):
        messages = ", ".join(c["messages"]) or "no message"
        return (f"{tile_name(c['tile'])}: " + (f"{target_text(c)}; " if "cursor" in c else "")
                + f"{c['result']}; {messages}")
    if part == "hovers":
        return "; ".join(f"{tile_name(h['tile'])}: {target_text(h)}"
                         for h in cast["hovers"]) or "none"
    if part == "clicks":
        return "; ".join(clicked(c) for c in cast["clicks"]) or "none"
    if m := re.match(r"(hover|click):(\d+)$", part):
        got, n = cast[m.group(1) + "s"], int(m.group(2))
        if not 1 <= n <= len(got):
            return (f"no {m.group(1)}: no target dialog" if cast["dialog"] == "none"
                    else f"no {m.group(1)} {n}")
        return target_text(got[n - 1]) if m.group(1) == "hover" else clicked(got[n - 1])
    if part == "cancel":
        cancel = cast.get("cancel")
        if not cancel:
            return "none"
        return (f"by {cancel['how']}: the dialog {'closed' if cancel['closed'] else 'stays'}; "
                + (", ".join(cancel["messages"]) or "no message"))
    raise ValueError(f"unknown cast part `{part}`")


def cast_on_map(game, mem, name, plan):
    """E08 T110 (batch E12b's E12-14, E12-9): the selected hero's spell book on the adventure map
    (its key C, the panel's book button's), the book's place `place` (default 0: the hero's only
    adventure spell) clicked, the view the spell opens (View Earth's) closed with Escape, every
    message's OK clicked (its record kept). `plan`: the spell's name, or { spell, place }.
    Returns the observation: the book (`opened`, `refused` with the message's record), the screen
    the cast showed, the spell points before and after.

    Since E08 T139a (batch E15) the spell's place is found by its name among the book's page's
    places (the dialog's +0x7C + 4k; `place` still chooses one), the page's spells kept
    (`listed`), `button = true` clicks the panel's cast button (item 8; its state kept) instead of
    the key, every message of the cast kept in order (`messages`), and a target spell's dialog
    (Dimension Door's, Scuttle Boat's: kind `target`) played by target_play (`hover`, `target`
    or `targets`, `cancel`); the hero's points, spell points, day marks and tile are the step's
    `before` and `after`. Since E09 T75 (batch TWN-8a) Town Portal's town list is kept (the
    observation's `gate`: `gate:list`) and the plan's `town` (a place's name or [x, y(,
    level)]; "cancel") chooses its entry (gate_choose) instead of the Escape."""
    plan = {"spell": plan} if isinstance(plan, str) else dict(plan)
    spell = plan["spell"]
    index = mem.hero_named(name)["index"]
    first = snapshot(mem, index)
    cast = {"spell": spell, "before": first["hero"]["spell_points"], "hovers": [], "clicks": [],
            "dialog": "none"}
    obs = {"hero": name, "messages": [], "cast": cast, "actions": []}
    game.move(*PARK)
    if plan.get("button"):
        state = mem.item_states([h3mem.CAST_BUTTON]).get(h3mem.CAST_BUTTON)
        cast["button"] = "not found" if state is None else (
            f"{'disabled' if state & h3mem.DISABLED else 'enabled'} (state {state:#x})")
        game.click(*item_centre(mem, h3mem.CAST_BUTTON), BOOK_WAIT)
        game.move(*PARK)
    else:
        game.key(BOOK_KEY, BOOK_WAIT)
    kind = screen_kind(mem)
    if kind == "message":
        cast["book"] = f"refused: {message_record(mem)}"
        obs["messages"].append(message_record(mem))
        click_item(game, mem, "ok", None)
    elif kind in ("map", None):
        cast["book"] = "nothing (no dialog)"
    elif not mem.spell_book():
        cast["book"] = f"another screen ({kind}, {mem.dialog()['vtable']:#x})"
    else:
        cast["book"] = "opened"
        places = mem.book_spells()
        cast["listed"] = [[k, s] for k, s in enumerate(places) if s >= 0]
        place = plan.get("place")
        if place is None:
            wanted = spell_id(mem, spell)
            place = places.index(wanted) if wanted in places else None
        if place is None:
            cast["place"] = "not listed"
            game.key("Escape", 1.0)
        else:
            cast["place"] = place
            game.move(*h3drive.book_place(place))
            time.sleep(0.3)
            game.click(*h3drive.book_place(place), settle=1.5)
            shown = mem.dialog()
            kind = screen_kind(mem)
            # The town list keeps its vtable's name (`0x642e30`, as before E09 T75 named it).
            cast["view"] = (kind if kind not in ("other", "gate", None) else
                            hex(shown["vtable"]) if shown else "none")
            if shown and shown["vtable"] == TOWN_GATE_VTABLE:
                # E10 T5a (batch GAM-1c's GAM-1-4): Town Portal's town list
                # (town_gate_dialog_create 0x5C1AB0, observed vtable 0x642E30): its texts by
                # line, labelled (a town's name `[TOWNNAME:n]`, ADR-0009), its items' ids, and
                # the screen dumped, before the harness closes it (Escape: no cast).
                cast["town_gate"] = " / ".join(
                    h3lod.label(line) or "''" for line in mem.dialog_text().split("\n")) or "none"
                cast["town_gate_items"] = ", ".join(
                    str(item["id"]) for item in mem.dialog_items())
                game.dump(game.out / "town-gate.xwd")
                # E09 T75 (batch TWN-8a's TWN-8-3c, -3d): the list's entries kept (`gate:list`)
                # and, with the plan's `town` (a place's name or [x, y(, level)]), its row
                # chosen and OK clicked (gate_choose; "cancel" its cancel); without it the list
                # is closed by Escape as before (cast_quiet).
                if "town" in plan:
                    obs["gate"] = {"opened": "the list", **gate_choose(game, mem, plan["town"])}
                else:
                    obs["gate"] = {"opened": "the list", "list": mem.town_gate()["towns"],
                                   "chosen": "closed by Escape"}
    game.move(*PARK)
    for _ in range(6):
        cast_quiet(game, mem, obs, index)
        if mem.target_dialog() is not None:
            cast["dialog"] = f"{mem.target_dialog()} ({mem.dialog()['vtable']:#x})"
            target_play(game, mem, plan, obs, first, index)
        elif mem.spell_book():
            # The book still open (a refusal's message closed: GENRLTXT 207): closed.
            game.key("Escape", 1.0)
            game.move(*PARK)
        else:
            break
    if screen_kind(mem) not in ("map", None):
        game.dump(game.out / "cast-stuck.xwd")
        raise RuntimeError(f"the cast's view does not close (the display: "
                           f"{game.out / 'cast-stuck.xwd'})")
    cast["after"] = mem.hero(index)["spell_points"]
    return obs


def open_hero_screen(game, mem, name):
    """Selects the hero and opens its hero screen by a click on it on the map."""
    hero = select(game, mem, name)
    x, y, z = hero["tile"]
    centre(game, mem, x, y, z)
    game.click(*hover(game, mem, x, y, z), 0.5)
    game.wait("hero_screen", 10)
    return hero


def equip(game, mem, name, moves):
    """Puts artifacts on from the backpack in the hero's screen (E08 T37a): for each artifact (by
    name, in `moves`' order) a click on its place in the backpack (the first five shown; the
    cursor takes it) and one on the slot (`moves`: {artifact: slot}), checked in the game's
    memory; then the screen closed (Enter) and the adventure map back. The original's own
    equipping (hero_equip_artifact 0x4E2A00) runs, as a player's would."""
    index = open_hero_screen(game, mem, name)["index"]
    for artifact, slot in moves.items():
        hero = mem.hero(index)
        names = [mem.artifact_name(a) for a in hero["backpack"]]
        if artifact not in names:
            raise ValueError(f"{name}'s backpack holds no {artifact} ({', '.join(names)})")
        place = names.index(artifact)
        x0, y0, step, shown = BACKPACK_PLACES
        if place >= shown:
            raise ValueError(f"{artifact} is the backpack's {place + 1}th: not shown")
        if slot not in SLOT_PLACES:
            raise ValueError(f"unknown slot `{slot}` ({', '.join(SLOT_PLACES)})")
        if slot in hero["worn"]:
            raise ValueError(f"{name}'s {slot} holds {mem.artifact_name(hero['worn'][slot])}")
        game.click(x0 + step * place, y0, 0.5)
        game.click(*SLOT_PLACES[slot], 0.5)
        game.move(*PARK)
        wanted = hero["backpack"][place]
        wait_for(lambda: mem.hero(index)["worn"].get(slot) == wanted,
                 f"{artifact} on {name}'s {slot}")
    game.key("Return", 0.5)
    game.wait("adventure", 10)
    return {"hero": name, "equipped": dict(moves)}


# -- screens and their items (E08 T47a: batch E6) --------------------------------------------
# The topmost dialog's kind by its vtable (h3mem.dialog), observed under Wine (E08 T47a): what a
# click lands on is found by the dialog's items in memory (their ids and boxes), never by fixed
# coordinates or probes. The adventure map and the battle are dialogs too.
SCREEN_KINDS = {0x63A5E4: "map", 0x63D528: "battle", 0x63EAE8: "hero", 0x642428: "exchange",
                0x643854: "army", 0x643C14: "creature", 0x63B8F8: "split", 0x63DB40: "message",
                0x643908: "boat", 0x63FE60: "level_up"}
# E09 T3b (batch TWN-1): the town screen, its vtable 0x64372C (town_dialog_create 0x5C34D0, the
# town manager's dialog +0x118), read live under Wine with a town opened from the town list: an
# 800 x 600 dialog whose exit button (the check mark, bottom right) is item 30720, as the hero
# screen's close. A walk notes it (`town_screen`) and closes it by that item, else the key
# TOWN_SCREEN_KEY (Return and Escape close it too); every other unknown screen's vtable is noted
# (`unknown_screens`). The level-up dialog's vtable 0x63FE60 (level_up_dialog 0x4F8880 sets it;
# noted unknown by TWN-1-3b's first runs) is named `level_up`.
TOWN_SCREEN_VTABLE = 0x64372C
# E10 T5a (batch GAM-1c): Town Portal's town list (town_gate_dialog_create 0x5C1AB0), observed.
TOWN_GATE_VTABLE = 0x642E30
TOWN_SCREEN_KEY = "Return"
SCREEN_KINDS[TOWN_SCREEN_VTABLE] = "town"
# E09 T75 (batch TWN-8a; survey E09-travel-grail.md §2, §3): the town list, Town Portal's at
# Advanced and Expert and the Castle Gate's (the same dialog, h3mem.TOWN_GATE_VTABLE), named
# `gate`: its rows the items 4 to 12 (`row:<n>`, n from 0 at the top), OK 30722 (0x7802,
# disabled until a row is selected), cancel 30721 (0x7801); h3mem.Mem.town_gate its entries.
# The Castle Gate is the town screen's building 22 (the Inferno's, town_castle_gate_click
# 0x5D3B6D); its click opens the list, or GENRLTXT 127 without a visitor.
SCREEN_KINDS[TOWN_GATE_VTABLE] = "gate"
# E24 M7 T6a2 (design-m7 §7.37): the town screen's Blacksmith's dialog (blacksmith_dialog_create
# 0x5D1360, the Ballista Yard's too) and the Skeleton Transformer's (transformer_dialog_create
# 0x5654F0), by their vtables.
SMITH_VTABLE, TRANSFORMER_VTABLE = 0x6438CC, 0x641694
SCREEN_KINDS[SMITH_VTABLE] = "smith"
SCREEN_KINDS[TRANSFORMER_VTABLE] = "transformer"
CASTLE_GATE = 22
GATE_OPENS = 5.0  # seconds a Castle Gate's click is given to open its list or a message
GATE_ARRIVAL = 15.0  # seconds a gate's choice is given to rebuild the town screen for the town
GATE_LATE = 1.5  # seconds a message of the arrival (the destination's buildings) may come after
# E08 T90 (batches E10a, E10b): the hire dialog of a dwelling or Refugee Camp (H3RecruitMgr,
# manager vtable 0x640C70, recruit_dialog_init 0x551350; `read`, docs/exe/map.toml; the dialog
# itself 0x640C4C, observed). Its items: Max 532, Recruit 30722, Close 30721
# (recruit_dialog_proc 0x550940, `read`) and the slider 559 (observed; the amount's text 530, the
# Available's 521, the cost's 512), all listed by `hire:items`.
SCREEN_KINDS[h3mem.RECRUIT_DIALOG] = "hire"
# E09 T14b (batch TWN-2): the hall (hall_dialog_fill 0x461190, hall_dialog_proc 0x461AB0; the
# dialog's vtable 0x6437A0) and a building's dialog (build_dialog_run 0x5D5F30; 0x643944), read
# live under Wine. The town screen's buildings are its items, each id a building id, its box the
# picture's (shown: state 0x6); a click on the hall's (the shown one of 10 to 13) opens the hall,
# the panel's hall picture (item 158) does not. The hall's slot k: its picture 700 + k (its frame
# the building the slot shows), its name 600 + k, the bar under it 400 + k (frame 0 built, 1
# buildable, 2 not now, 3 never; a red cross 800 + k drawn with 2 and 3), close 30720. The
# building's dialog: Build 30722 (state 0x6 when it builds; 0x8 or 0x20 set, greyed: a click does
# nothing), Cancel 30721, the requirements' text item 5; Build closes the hall too.
HALL_VTABLE, BUILD_VTABLE = 0x6437A0, 0x643944
SCREEN_KINDS[HALL_VTABLE] = "hall"
SCREEN_KINDS[BUILD_VTABLE] = "build"
# E24 M7 T5b (docs/epics/E24-design-m7.md §7.31): the fort's window (fort_dialog_create 0x5D86F0,
# opened by the Fort, Citadel or Castle, the shown one of 7 to 9) and the Mage Guild's
# (mage_guild_dialog_create 0x5CC980, a guild level 0 to 4; a hero without a spell book is offered
# one first, a message box), both read; their Exit 0x7800.
FORT_VTABLE, GUILD_VTABLE = 0x6439BC, 0x6437DC
SCREEN_KINDS[FORT_VTABLE] = "fort"
SCREEN_KINDS[GUILD_VTABLE] = "guild"
FORT_BUILDINGS, GUILD_BUILDINGS = range(7, 10), range(5)
# E08 T110 (batch E12a): a garrison's exchange (garrison_exchange_create 0x5D0E00 writes the vtable
# 0x643890 over garrison_dialog_create 0x5CE830, the army dialog's base, `read`): the garrison's
# army the upper bar, the hero's the lower, the army dialog's items (garrison_dialog_create builds
# them for both). A walk plays the step's `actions` in it and closes it with its OK, as the army
# dialog's; `garrison_dialogs` notes the bars as it opened.
GARRISON_VTABLE = 0x643890
SCREEN_KINDS[GARRISON_VTABLE] = "garrison"
HALL_BUILDINGS, HALL_SLOT, HALL_BAR = range(10, 14), 700, 400
HALL_LOOKS = ("built", "buildable", "not now", "never")
# E09 T23 (batch TWN-3): the town screen's two portraits' boxes' top-left corners (58 x 64), the
# lower bar's (the visitor: item 124, its selection frame 125) and the upper's (the garrison hero
# 122 with its frame 123, or the town's flag 100), read live under Wine.
TOWN_PORTRAITS = ((241, 483), (241, 387))
TOWN_VISITOR_FRAME, TOWN_STATUS = 125, 151  # the visitor's selection frame; the status line
# E09 T23: the week's and the month's kinds and creatures (docs/exe/map.toml's globals).
WEEK_KIND, WEEK_CREATURE, MONTH_KIND, MONTH_CREATURE = 0x697750, 0x6983FC, 0x698834, 0x697748
BUILD_TEXT, BUILD_GREYED = 5, 0x28
# Each screen's items by name (survey E08-army §1.1, §2.3, §3.1-§3.4, §4, §5.1: the procedures'
# item ids; checked under Wine, E08 T47a). A name `<part>:<n>` is the part's n-th (an army slot
# from 0 at the left, a worn position by its number 0-18, a backpack place from 0 at the left of
# the five shown); a range's first id here. The hero screen (`hero_screen_proc` 0x4DD2D0): army
# slots 68-74, worn positions 2-20, backpack places 40-44, its arrows 77 (left: the last becomes
# the first) and 78 (right: the first becomes the last), loose 122, tight 124, the tactics
# formation 126, split 127, close 30720; since E08 T110 the morale and luck pictures 116 and 117
# (observed under Wine: 44 x 44 at (246, 191) and (304, 191), frame 3 neutral; a right click
# shows their lists). The exchange (`swap_manager_proc` 0x5AFDF0; left the
# visitor, right the visited): armies 13-19 and 20-26, worn positions 27-45 and 46-64, backpack
# places 89-93 and 94-98, their arrows 99 and 101, 100 and 102, the split buttons 103 and 104,
# close 30720. The army dialog (0x5D0910): the group's slots (upper) 115-121, the hero's army
# (lower) 140-146, split 154, OK 30722. The creature dialog (0x4C6C50): dismiss 30723, OK 30722.
# The split dialog (0x449E90): OK 30722, cancel 30721, the slider 6, the counts 4 (the source)
# and 5 (the target). A message: OK 30722; a question: yes 30725, no 30726; since E08 T57 a
# choice's two pictures' frames left 30729 (0x7809) and right 30730 (0x780A). The battle: the
# tactics phase's Start 30722. Since E08 T79a (batch E9a) the boat dialog of a Shipyard
# (shipyard_dialog_create 0x5D1EF0, its vtable 0x643908): build 30722 (iBUY30.def, the result
# 0x7802 that builds), cancel 30721 (iCancel.def). The army dialog is also a mine's Leave Guards
# (army_dialog_with 0x5D12B0: the mine's guards upper, the hero's army lower).
SCREEN_ITEMS = {
    "hero": {"army": 68, "worn": 2, "backpack": 40, "backpack left": 77, "backpack right": 78,
             "loose": 122, "tight": 124, "tactics": 126, "split": 127, "close": 30720,
             "morale": 116, "luck": 117},
    "exchange": {"left army": 13, "right army": 20, "left worn": 27, "right worn": 46,
                 "left backpack": 89, "right backpack": 94, "left backpack left": 99,
                 "left backpack right": 101, "right backpack left": 100,
                 "right backpack right": 102, "left split": 103, "right split": 104,
                 "close": 30720},
    "army": {"upper": 115, "lower": 140, "split": 154, "ok": 30722},
    "garrison": {"upper": 115, "lower": 140, "split": 154, "ok": 30722},
    # E09 T64: the upgrade 300 (0x12C, creature_dialog_upgrade_button 0x5F6AE0; a town's only).
    "creature": {"dismiss": 30723, "ok": 30722, "upgrade": 300},
    "split": {"ok": 30722, "cancel": 30721},
    "message": {"ok": 30722, "yes": 30725, "no": 30726, "left": 30729, "right": 30730},
    "battle": {"start": 30722},
    "boat": {"build": 30722, "cancel": 30721},
    "town": {"close": 30720},
    "hall": {"close": 30720},
    "build": {"build": 30722, "cancel": 30721},
    "hire": {"max": 532, "recruit": 30722, "close": 30721, "slider": 559},
    # E09 T34 (batch TWN-4): the tavern dialog and the Thieves' Guild window (below).
    "tavern": {"offer": 5, "guild": 11, "recruit": 12, "close": 30720},
    "guild": {"close": 30720},
    "thieves": {"close": 30720},  # E24 M7 T6b2: the Thieves' Guild's own kind
    # E09 T75 (batch TWN-8a): the town list of Town Portal and the Castle Gate.
    "gate": {"row": h3mem.TOWN_GATE_FIRST_ROW, "ok": 30722, "cancel": 30721},
}
SCREEN_ITEMS["hero"]["dismiss"] = 129  # E09 T34: hero_screen_proc's button 129 (GENRLTXT 23)
# The counts each screen shows under its army slots (text items, first id): the hero screen's
# 61-67, the exchange's 65-71 and 72-78, the army dialog's 108-114 and 133-139.
SHOWN_COUNTS = {("hero", "army"): 61, ("exchange", "left army"): 65,
                ("exchange", "right army"): 72, ("army", "upper"): 108, ("army", "lower"): 133,
                ("garrison", "upper"): 108, ("garrison", "lower"): 133}
# E09 T64 (batch TWN-7's TWN-7-9), read live under Wine: the town screen's two bars, the upper
# (the garrison's) its stacks' pictures 101-107 (their counts 108-114, selection frames 115-121),
# the lower (the visitor's) 126-132 (133-139, 140-146); a stack clicked twice, each click after
# its hover (town_hover: the click acts in the mode the hover set), opens its creature dialog
# (town_garrison_click 0x5D4C10's mode 1). `garrison:<n>`, `visitor:<n>`; `shown:garrison`,
# `shown:visitor` the counts the bars show.
SCREEN_ITEMS["town"].update(garrison=101, visitor=126)
SHOWN_COUNTS.update({("town", "garrison"): 108, ("town", "visitor"): 133})
TOWN_BARS = ("garrison", "visitor")
# E09 T64: the Kingdom Overview (kingdom_overview_proc 0x521960 at slot 9 of its vtable 0x640320,
# read in the executable's table and seen live), opened by the adventure dialog's item 3
# (adventure_command's 3). Its items, read live under Wine: the pages' buttons 195 (the heroes,
# shown first) and 196 (the towns), close 30720; on the towns page the town of row k (0 to 3,
# the viewing player's town list in order) from KINGDOM_ROW x (k + 1): its garrison's stacks'
# pictures + 5 to + 11 (counts + 12 to + 18), the visitor's portrait + 48, its stacks' pictures +
# 54 to + 60 (counts + 61 to + 67). A left click on a stack opens its creature dialog
# (kingdom_overview_click 0x51EE50: the town's upgrade offered).
KINGDOM_VTABLE, KINGDOM_BUTTON, KINGDOM_ROW, KINGDOM_ROWS = 0x640320, 3, 200, 4
SCREEN_KINDS[KINGDOM_VTABLE] = "kingdom"
SCREEN_ITEMS["kingdom"] = {"heroes": 195, "towns": 196, "close": 30720, "garrison": 5,
                           "visitor": 54}
SPLIT_SLIDER, SPLIT_COUNTS = 6, (4, 5)
TAVERN_CLOSE = 3.0  # E09 T64: the seconds a hire's Recruit is given to close the tavern dialog
SHOWN = 0x4  # an item's state bit while it is drawn (an empty slot's count, an empty place: clear)
QUESTION = (30725, 30726)  # a message's yes and no
EXCHANGE_MANAGER, EXCHANGE_HEROES = 0x6A3D30, 0x40  # swap_manager_create 0x5AE500: this
SCREEN_ACTIONS = ("click", "right", "slider", "amount", "hall", "slot", "hero_in", "building",
                  "tavern", "hover", "pixel", "gate")
# E09 T34 (batch TWN-4; survey docs/rules/surveys/E09-tavern.md §3, §6, §13), read live under
# Wine. The tavern dialog (tavern_dialog 0x5D7EC0, its procedure 0x5D7B30; vtable 0x643980, the
# dialog at 0x6AA9EC): the offers' portraits 5 and 6 (a click selects one: the dialog's +0x60
# the slot), their selection frames 8 and 9 (shown, state 0x6, around the selected), the
# Thieves' Guild button 11, Recruit 12 (state 0x6 enabled; disabled with 0x8 or 0x20 set),
# close 30720, the description 7, the status line 14 (tavern_dialog_hint 0x5D7920: Recruit's
# refusal text while the mouse is over it). It opens from the town screen's Tavern (building 5,
# or the Castle's Brotherhood of the Sword 22 over it).
TAVERN_VTABLE, TAVERN_SELECTED, TAVERN_STATUS = 0x643980, 0x60, 14
TAVERN_FRAMES, TAVERN_BUILDINGS = (8, 9), (5, 22)
SCREEN_KINDS[TAVERN_VTABLE] = "tavern"
# The Thieves' Guild window (thieves_guild_new 0x5C8190, thieves_guild_fill 0x5DDA10; vtable
# 0x643764, 800 x 600): its columns' colours at +0x60 (i32 each, the players in the game in
# colour order); the flags (itgflags.def, id 65535, frame the colour) at (253 + 66 x place +
# offset, 41 + 32 x row), place 0 the first; per column c the best hero's portrait 750 + c (its
# small portrait, HPS*.pcx), its Attack, Defense, Power and Knowledge 1 + c, 10 + c, 20 + c,
# 30 + c (text), the tactic a text item (id 65535) at (251 + 66 x c, 452), the best creature
# 850 + c (twcrport.def, frame the creature + 2); close 30720. The rows: 0 towns, 1 heroes, 2
# gold, 3 wood and ore, 4 the rare resources, 5 obelisks, 6 artifacts, 7 army strength, 8 income.
# E24 M7 T6b2 (docs/epics/E24-design-m7.md §7.42): the window's kind `thieves`, its own (it was
# `guild`, the name the Mage Guild's window took at E24 M7 T5b, below the same constant's earlier
# value); E09's reads (`guild`, `guilds`) keep their names.
THIEVES_VTABLE, GUILD_COLUMNS = 0x643764, 0x60
# The item kinds by vtable (observed): a DEF's frame (h3mem.PICTURE_VTABLE, H3DlgDef), a PCX
# picture (H3DlgPcx), a text (h3mem.TEXT_VTABLE).
DEF_ITEM, PICTURE_ITEM, TEXT_ITEM = h3mem.PICTURE_VTABLE, 0x63BA94, h3mem.TEXT_VTABLE
SCREEN_KINDS[THIEVES_VTABLE] = "thieves"
GUILD_ROWS = ("towns", "heroes", "gold", "wood and ore", "rare resources", "obelisks",
              "artifacts", "army", "income")
GUILD_X, GUILD_PLACE, GUILD_Y, GUILD_ROW = 253, 66, 41, 32
GUILD_HERO, GUILD_SKILLS, GUILD_CREATURE, GUILD_TACTIC_Y = 750, (1, 10, 20, 30), 850, 452
# E08 T129a (batch E14's markets; survey docs/rules/surveys/E08-trades.md §3 to §7, the
# procedures read, the items observed under Wine): the trade window's screens (h3mem.
# MARKET_SCREENS), one kind `market`. Their items: the given (screen 0, 1) or paying (2)
# resources 28-34 (wood to gold; their pictures 21-27, the treasury's counts 35-41), the wanted
# resources 63-69 (0, 4) or the seven entries (2; their pictures 56-62, the frame the artifact),
# the hero's slots 139-145 (4; the portraits 132-138, the counts 35-41), the recipients 70-76 (1;
# their flags 49-55, the colours' names 77-83), Trade 5, Max 7 (not on screen 2), the slider 6,
# the screens' buttons 16 (to 0), 17 (to 1), 18 (to 2), 19 (to 3), 20 (to 4), shown by kind (a
# Freelancer's Guild none, a Black Market none, a Trading Post 17 on screen 0 and 16 on 1), OK
# 30722 (the window's end). A selected item's state 0x6, a selectable one 0x2; Trade, Max and the
# slider 0xE until a pair is chosen.
SCREEN_KINDS.update({vtable: "market" for vtable in h3mem.MARKET_SCREENS})
MARKET_ITEMS = {"give": 28, "pay": 28, "want": 63, "entry": 63, "player": 70, "slot": 139,
                "trade": 5, "max": 7, "resources": 16, "transfer": 17, "artifacts": 18,
                "creatures": 20, "close": 30722}
# E09 T54 (batch TWN-6; survey docs/rules/surveys/E09-trades.md §2.4): screen 3, the artifacts
# sold: `sell` its button 19 (from screen 2), `position:<n>` its place n's frame 107 + n (0 to 17
# the worn positions, 18 to 22 the backpack's five places), the backpack's arrows 130 and 131.
# Observed under Wine (TWN-6-3, six artifacts): 131, the right one, moves the offset 0x6AAA70
# from 0 to 1 (the places show the backpack's entries 1 to 5), as the hero screen's right arrow.
MARKET_ITEMS.update({"sell": 19, "position": 107, "backpack left": 130, "backpack right": 131})
SCREEN_ITEMS["market"] = MARKET_ITEMS
MARKET_SCREEN_BUTTONS = {"resources": 0, "transfer": 1, "artifacts": 2, "sell": 3,
                         "creatures": 4}
MARKET_SCREEN_NAMES = {0: "resources for resources", 1: "the transfer", 2: "artifacts bought",
                       3: "artifacts sold", 4: "creatures sold"}
MARKET_KIND_NAMES = {0: "a town's", 1: "a Trading Post", 2: "a Black Market",
                     3: "a Freelancer's Guild"}
# E08 T129b (batch E14's services; survey docs/rules/surveys/E08-trades.md §12 to §14, the items
# observed under Wine): the Altar of Sacrifice's dialog (h3mem.ALTAR_VTABLE; both screens one
# dialog), kind `altar`. Its artifacts' screen: the hero's worn positions 102 + 2 x position (each
# over its picture 101 + 2 x position; the frame the artifact), the backpack's five places
# 139-143 and their arrows 144 (left) and 145 (right), the altar's 22 places 147 + 2 x place
# (their experience's texts 146 + 2 x place), the cursor's artifact 191, the backpack's button
# 192, all 193, the creatures' screen 194. Its creatures' screen: the hero's army slots 203 + 3 x
# slot (the counts 202 + 3 x slot, the selection frames 204 + 3 x slot), the altar's side
# 223-243, the slider 248, max 249, all 250, the artifacts' screen 251. Both: Sacrifice 256, Done
# 257. `all` names the screen's own.
ALTAR_ITEMS = {"worn": 102, "backpack": 139, "backpack left": 144, "backpack right": 145,
               "place": 147, "from backpack": 192, "all": 193, "creatures": 194, "slot": 203,
               "max": 249, "artifacts": 251, "sacrifice": 256, "done": 257}
ALTAR_STEPS = {"worn": 2, "place": 2, "slot": 3}  # the ids from a part's n-th to its next
ALTAR_CREATURES_ALL = 250
SCREEN_KINDS[h3mem.ALTAR_VTABLE] = "altar"
# E08 T139a (batch E15): an adventure spell's target dialog (Dimension Door's 0x63DB9C, Scuttle
# Boat's 0x63DBD8; h3mem.TARGET_VTABLES), played by a cast (target_play).
SCREEN_KINDS.update({vtable: "target" for vtable in h3mem.TARGET_VTABLES})
SCREEN_ITEMS["altar"] = ALTAR_ITEMS
# The Hill Fort's dialog (h3mem.HILL_FORT_VTABLE), kind `hill_fort`: each row's button 261 + slot
# and All 204 (hill_fort_dialog_proc 0x4E8850, read), OK 30722; the creatures' pictures 205-211,
# their counts 212-218, the prices' texts 226-232 (the gold) and 240-246 (a second resource), the
# whole's 254-260 (observed).
SCREEN_KINDS[h3mem.HILL_FORT_VTABLE] = "hill_fort"
SCREEN_ITEMS["hill_fort"] = {"row": 261, "all": 204, "ok": 30722}
HILL_FORT_STATES = {0: "no upgrade", 1: "affordable", 2: "not affordable"}
# The hire dialog's creatures (E08 T129b; a War Machine Factory offers three): the n-th's
# portrait frame 538 + n selects it (observed).
SCREEN_ITEMS["hire"]["creature"] = 538
# E09 T54 (batch TWN-6's TWN-6-7; survey docs/rules/surveys/E09-trades.md §6.3, §6.4): the Magic
# University's dialog (university_dialog 0x5EF500, vtable 0x643BD8), read live under Wine at a
# Conflux. Its slot k (0 to 3: Fire, Air, Water, Earth Magic) is the skill's picture 104 + 3k
# (secskill.def, frame 3 x skill + 3), the banners under its name and its `Basic` 105 + 3k and
# 106 + 3k (frame 1 green: learnable; 0 gold: disabled), close 116 (the check mark), the status
# line 126 (a hovered slot's state: GENRLTXT 605 known, 606 cannot learn, 607 no more skills, 608
# learnable with its 2000). A learnable slot's click shows the purchase box in the same dialog
# (kind `university_buy`: its background 117 shown, the slots' 100 hidden): the skill's name 118,
# picture 119, `Basic` 120, the tuition 121 (GENRLTXT 609), the gold's picture 122 and 123, buy
# 124 (hovered GENRLTXT 610; state 0x6, 0x26 below 2000 gold: pressed, nothing happens) and
# cancel 125 (GENRLTXT 258). A purchase or a cancel hides the box; the slots are evaluated again.
UNIVERSITY_VTABLE, UNIVERSITY_BOX, UNIVERSITY_STATUS = 0x643BD8, 117, 126
UNIVERSITY_SLOT, UNIVERSITY_STEP, UNIVERSITY_BANNER, UNIVERSITY_BUY = 104, 3, 105, 124
UNIVERSITY_SCHOOLS = {"fire": 14, "air": 15, "water": 16, "earth": 17}  # h3mem.SKILLS' ids
UNIVERSITY_STATES = {"GENRLTXT:605": "known", "GENRLTXT:606": "cannot learn",
                     "GENRLTXT:607": "no more skills", "GENRLTXT:608": "learnable"}
SCREEN_KINDS[UNIVERSITY_VTABLE] = "university"
SCREEN_ITEMS["university"] = {"slot": UNIVERSITY_SLOT, "close": 116}
SCREEN_ITEMS["university_buy"] = {"buy": UNIVERSITY_BUY, "cancel": 125}
# E09 T75 (batch TWN-8b): the puzzle window (puzzle_dialog_construct 0x52C1E0: vtable 0x640600,
# its OK 30722 iOkay32.def; read in the code): a walk reads and closes it (settle, puzzle_state).
SCREEN_KINDS[h3mem.PUZZLE_DIALOG] = "puzzle"
SCREEN_ITEMS["puzzle"] = {"ok": PUZZLE_OK}


# A message box's pictures by their DEF (E08 T57; observed at a Treasure Chest under Wine): a
# resource (resour82.def, frame the resource), a primary skill or experience (pskill.def, frames
# 0-3 the skills, 4 experience, 5 spell points), an artifact (artifact.def, frame the id), a
# secondary skill (secskill.def, frame 3 x skill + 3 + level - 1), a spell (spells.def), a scroll
# (spellscr.def), morale and luck (imrl82.def, ilck82.def: their frames as shown).
PSKILL_FRAMES = (*h3mem.PRIMARY_SKILLS, "experience", "spell points")


class MessageRecord(str):
    """E09 T64 (batch TWN-7): a message's record (message_record's text) that also keeps the
    numbers the message's text showed (`numbers`, as strings in their order: ADR-0009 keeps
    numbers, never the original's words), for `message_numbers`."""

    def __new__(cls, record, text):
        made = super().__new__(cls, record)
        made.numbers = tuple(re.findall(r"\d+", text))
        return made


def numbers_text(messages):
    """E09 T64: messages with the numbers each showed (`GENRLTXT:584 (1150), GENRLTXT:678 (no
    numbers)`; a record kept without them `(not kept)`), `none` for none."""
    def one(m):
        numbers = getattr(m, "numbers", None)
        if numbers is None:
            return f"{m} (not kept)"
        return f"{m} ({', '.join(numbers) or 'no numbers'})"
    return ", ".join(map(one, messages)) or "none"


# E09 T64 (batch TWN-7's TWN-7-1: whose gain each message is): the current player's heroes'
# primary skills and points by name as the step started or the last message showed (note_gains).
GAINS = {}
GAIN_FIELDS = (*h3mem.PRIMARY_SKILLS, "points", "day points")


def primaries(mem):
    """E09 T64: the current player's heroes' primary skills (+0x476), points left (+0x4D) and
    day's points (+0x49) by name, in GAIN_FIELDS' order: every hero record it owns (+0x22), the
    garrison heroes too (the player's list of heroes leaves them out: observed under Wine, batch
    TWN-7a's first run)."""
    colour = mem.current_player()
    return {h["name"]: (*h["primary"], h["points"], h["day_points"])
            for h in mem.all_heroes() if h["owner"] == colour}


def primary_changes(was, now):
    """E09 T64: the fields that differ between two primaries() reads, by hero then field
    (`TWN-7-1b knowledge 1 to 2`, `TWN-7-1e points 1200 to 1600`), a hero only the second holds
    with its primary skills (`Cuthbert new 1/0/2/3`: a hire), `no gain` for none."""
    changed = [f"{name} {field} {a} to {b}" for name in sorted(set(was) & set(now))
               for field, a, b in zip(GAIN_FIELDS, was[name], now[name]) if a != b]
    changed += [f"{name} new {'/'.join(map(str, now[name][:4]))}"
                for name in sorted(set(now) - set(was))]
    return ", ".join(changed) or "no gain"


def note_gains(mem, obs):
    """E09 T64: as a message shows (before its OK), what changed in the heroes' primary skills
    and points since the step's start or the last message (GAINS), kept parallel to `messages`
    (`message_gains`)."""
    now = primaries(mem)
    obs.setdefault("message_gains", []).append(primary_changes(GAINS, now))
    GAINS.clear()
    GAINS.update(now)


def gains_text(obs, mem):
    """E09 T64: each message with what changed as it showed (`GENRLTXT:582 (TWN-7-1b knowledge
    1 to 2), …`), then what changed after the last one (`; after: …`, left out for no gain);
    `none` for no message."""
    shown = ", ".join(f"{m} ({g})" for m, g in zip(obs.get("messages", []),
                                                   obs.get("message_gains", [])))
    after = primary_changes(GAINS, primaries(mem)) if GAINS else "no gain"
    return (shown or "none") + ("" if after == "no gain" else f"; after: {after}")


def message_record(mem):
    """The record a message box's text was written from (h3lod.identify: `ADVEVENT:86`, since E08
    T68b also `RANDSIGN:24`, a sign's or Ocean Bottle's default text), or first, since E08 T68b,
    `the map's text "..."` when it is the text one of the map's message records holds (batch
    E8b's E8-9: the map's own text, never the original's, ADR-0009; identify would name a text
    with " the " in it GENRLTXT:16, `%s the %s`); `?` for neither. Since E08 T79b also a text
    of the batch's spec (OWN_TEXTS: its timed events' and events' messages, batch E9b's E9-11),
    which the game keeps in records the harness does not read. Since E09 T64 a MessageRecord, the
    text's numbers kept with it."""
    text = mem.dialog_text()
    return MessageRecord(message_name(mem, text), text)


def message_name(mem, text):
    """message_record's record of a message's `text`."""
    lines = [" ".join(line.split()) for line in [text, *text.split("\n")]]
    for has_text, own in mem.messages():
        if has_text and " ".join(own.split()) in lines:
            return f'the map\'s text "{own}"'
    for own in OWN_TEXTS:
        if " ".join(own.split()) in lines:
            return f'the map\'s text "{own}"'
    found = h3lod.identify(text) or "?"
    if found in ("?", "GENRLTXT:16") and (seer := seer_record(text)):
        return seer  # E12 T10: a Seer's Hut's default text
    if found in ("?", "GENRLTXT:16") and (lead := appended_record(mem, text)):
        return lead  # E09 T75: a record the game extends (APPENDED)
    if found in ("?", "GENRLTXT:16") and (told := artifact_description(text)):
        return told  # E09 T75: the find's second box
    if found == "GENRLTXT:16":
        # E08 T90 (batch E10b): the week's message (`%s the %s`): the creature it names, by the
        # game's creature table (ids 0 to 144, plural, then singular), never its text (ADR-0009).
        names = []
        for creature in range(145):
            try:
                names += [mem.creature_name(creature, 2), mem.creature_name(creature, 1)]
            except (OSError, IndexError, UnicodeDecodeError):
                pass
        hits = sorted({n for n in names if n and n in text}, key=len, reverse=True)
        found += f" [names {hits[0]}]" if hits else f" [other: {len(text.strip())} characters]"
    return found


# E09 T75 (batch TWN-8c): the records the game extends by appending to their text rather than by a
# conversion: GENRLTXT 59, the dig's find (hero_dig 0x40EC90: the artifact's name and its
# description after it; identify named the box GENRLTXT 16, `%s the %s`, GAM-2's observation).
APPENDED, ARTIFACT_IDS = (("GENRLTXT.TXT", 59),), range(144)


def seer_record(text):
    """E12 T10 (batch MOB-1c): the SEERHUT.TXT cell a Seer's Hut's default text formats, whole or
    a run of its lines (`SEERHUT:23.2`: row 23, variant column 2; identify reads only a record's
    first field, and SEERHUT's rows hold their variants in fields 1 to 6), the most literal one
    with more than 15 literal characters; None for none."""
    lines = text.strip().split("\n")
    runs = {" ".join(" ".join(lines[i:j]).split()) for i in range(len(lines))
            for j in range(i + 1, len(lines) + 1)}
    try:
        rows = h3lod.table("SEERHUT.TXT")
    except (KeyError, OSError):
        return None
    found = []
    for n, row in enumerate(rows):
        for c, cell in enumerate(row[1:], 1):
            literal = len(re.sub(r"%[-+ #0]*\d*(?:\.\d+)?[a-zA-Z]|\s+", "", cell))
            if literal > 15 and any(h3lod.pattern(cell).fullmatch(run) for run in runs):
                found.append((literal, -n, -c))
    if not found:
        return None
    literal, n, c = max(found)
    return f"SEERHUT:{-n}.{-c}"


def appended_record(mem, text):
    """E09 T75: the APPENDED record a message's text starts with, with the artifact named right
    after it (the longest artifact name the rest starts with; a name, ADR-0009) and how many
    characters follow: `GENRLTXT:59 [then The Grail, 120 more characters]`; None for none."""
    flat = " ".join(text.split())
    for name, record in APPENDED:
        try:
            lead = " ".join(h3lod.table(name)[record][0].split())
        except (KeyError, OSError, IndexError):
            continue
        if not lead or not flat.startswith(lead):
            continue
        rest = flat[len(lead):].lstrip()
        names = []
        for artifact in ARTIFACT_IDS:
            try:
                names.append(mem.artifact_name(artifact))
            except (OSError, IndexError, UnicodeDecodeError):
                pass
        hits = sorted({n for n in names if n and rest.startswith(n)}, key=len, reverse=True)
        after = rest[len(hits[0]):].strip() if hits else rest
        return (f"{name.split('.')[0]}:{record} [then {hits[0] if hits else '?'}, "
                f"{len(after)} more characters]")
    return None


def artifact_description(text):
    """E09 T75 (batch TWN-8c): the ARTRAITS.TXT record whose description (its last field; the
    artifact id's row + 2) a message's text is, whole or without its `{title}`: the dig's find
    shows it in a second box (`ARTRAITS:4.22 (The Grail's description)`); None for none."""
    flat = " ".join(text.split())
    try:
        rows = h3lod.table("ARTRAITS.TXT")
    except (KeyError, OSError):
        return None
    for k, row in enumerate(rows[2:], 2):
        if len(row) < 2 or not row[-1].strip():
            continue
        told = row[-1]
        if flat in (" ".join(told.split()), " ".join(re.sub(r"^\s*\{[^}]*\}", "", told).split())):
            return f"ARTRAITS:{k}.{len(row) - 1} ({row[0]}'s description)"
    return None


# The batch's own message texts (E08 T79b; batch sets them from its spec): message_record names a
# message with one of them `the map's text "..."`.
OWN_TEXTS = []

# The recipe's named places (E08 T100b, batch E11b; batch sets them from its `[places]`): a name
# for a tile (`M1 = [26, 4]`) or a box of tiles (`W1 = [22, 15, 24, 16]`), each with an optional
# level last (`[x, y, level]`, `[x0, y0, x1, y1, level]`); `hero:place` and the presses' rows
# name a tile by the first that holds it.
PLACES = {}


def place_name(tile):
    """The name of the recipe's first place holding `tile` ([x, y] or [x, y, level]), else the
    tile itself (`x,y`, `x,y,level` underground)."""
    x, y, z = (*tile, 0)[:3]
    for name, where in PLACES.items():
        if len(where) in (2, 3):
            if [x, y, z] == [*where, 0][:3]:
                return name
        elif len(where) in (4, 5):
            x0, y0, x1, y1, level = [*where, 0][:5]
            if z == level and x0 <= x <= x1 and y0 <= y <= y1:
                return name
        else:
            raise ValueError(f"place {name} = {where}: [x, y(, level)] or "
                             "[x0, y0, x1, y1(, level)]")
    return tile_name(tile)


def tile_name(tile):
    """A tile as the records write it: `x,y` on the surface, `x,y,level` underground."""
    x, y, z = (*tile, 0)[:3]
    return f"{x},{y}" + (f",{z}" if z else "")


def own_texts(spec):
    """The messages a spec's map shows that are its own (E08 T79b): its timed events'
    `message`s and its events' `text`s (`h3-experiment`'s fields; E10 T11: an event's own box
    was labelled by the nearest GENRLTXT record while only `message` was read)."""
    found = tomllib.loads(Path(spec).read_text()).get("map", {})
    return [e.get("message") or e.get("text") for kind in ("timed_event", "event")
            for e in found.get(kind, []) if e.get("message") or e.get("text")]


def picture_text(mem, picture):
    """A message box's picture as the templates take it: its caption and what it shows (`1000
    gold`, `525 experience`, `Centaurs Axe`, `Advanced Wisdom`), else its caption and DEF."""
    name, frame, text = picture["def"], picture["frame"], " ".join(picture["text"].split())
    if any(c.isalpha() for c in text):
        return text  # a caption that names what it shows (`500 Spell Points`, `Advanced Wisdom`)
    if name == "resour82.def" and 0 <= frame < len(h3mem.RESOURCES):
        return f"{text} {h3mem.RESOURCES[frame]}".strip()
    if name == "pskill.def" and 0 <= frame < len(PSKILL_FRAMES):
        return f"{text} {PSKILL_FRAMES[frame]}".strip()
    if name == "artifact.def":
        return mem.artifact_name(frame)
    if name == "spells.def":
        return mem.spell_name(frame)
    if name == "spellscr.def":
        return f"Spell Scroll ({mem.spell_name(frame)})"
    if name in ("imrl82.def", "ilck82.def"):
        kind = "morale" if name.startswith("imrl") else "luck"
        return f"{text} {kind} (frame {frame})".strip()
    if name in ("secskill.def", "secsk82.def") and frame >= 3:
        skill, level = divmod(frame - 3, 3)
        return text or f"{LEVELS[level + 1].capitalize()} {h3mem.SKILLS[skill]}"
    return f"{text} ({name} {frame})".strip()


def pictures_text(mem):
    """The topmost dialog's pictures (h3mem.dialog_pictures), `none` for none."""
    return ", ".join(picture_text(mem, p) for p in mem.dialog_pictures()) or "none"


def choice_sides(mem):
    """A choice's two sides (E08 T57): {left, right: what each picture shows}, {} for a dialog
    without a choice's pictures."""
    sides = {}
    for picture in mem.dialog_pictures():
        side = {h3mem.CHOICE_FIRST: "left", h3mem.CHOICE_FIRST + 1: "right"}.get(
            picture["choice"])
        if side:
            sides[side] = picture_text(mem, picture)
    return sides if set(sides) == {"left", "right"} else {}


def screen_kind(mem):
    """The kind of the topmost dialog (SCREEN_KINDS), `other` for an unknown one, None for none;
    since E09 T54 the University's purchase box `university_buy` (its dialog's item 117 shown)."""
    shown = mem.dialog()
    kind = SCREEN_KINDS.get(shown["vtable"], "other") if shown else None
    if kind == "university" and (item_state(mem, UNIVERSITY_BOX) or 0) & SHOWN:
        return "university_buy"
    return kind


def hero_index(mem, pointer):
    return (pointer - mem.game() - h3mem.HEROES) // h3mem.HERO_SIZE


def screen_heroes(mem, kind, step_hero):
    """Whose screen it is (E08 T47a): the hero screen's and the army dialog's the step's hero,
    the exchange's left the visitor and right the visited (its manager +0x40, +0x44)."""
    if kind == "exchange":
        manager = mem.u32(EXCHANGE_MANAGER)
        left, right = (mem.u32(manager + EXCHANGE_HEROES + 4 * k) for k in range(2))
        return {"left": hero_index(mem, left), "right": hero_index(mem, right)}
    return {"": step_hero}


def item_id(mem, kind, name, heroes):
    """The id of the item `name` on a screen of `kind`: `<part>` or `<part>:<n>`, where for a worn
    position or a backpack place n may be an artifact's name (the position that holds it, or the
    place that shows it: the backpack's first five entries; E08 T47a)."""
    items = SCREEN_ITEMS.get(kind, {})
    part, _, arg = name.partition(":")
    if part not in items:
        raise ValueError(f"no item `{name}` on the {kind} screen ({', '.join(items)})")
    # E08 T129b: the Altar's parts by their steps (ALTAR_STEPS), its `all` the screen's own.
    step = ALTAR_STEPS.get(part, 1) if kind == "altar" else 1
    step = UNIVERSITY_STEP if (kind, part) == ("university", "slot") else step  # E09 T54
    if kind == "university" and part == "slot" and arg in UNIVERSITY_SCHOOLS:
        # E09 T54 (batch TWN-6's TWN-6-7): `slot:fire` the slot whose picture shows the school.
        found = [i["id"] for i in mem.dialog_items() if i["id"] in range(
            UNIVERSITY_SLOT, UNIVERSITY_SLOT + 4 * step, step)
            and (i["frame"] - 3) // 3 == UNIVERSITY_SCHOOLS[arg]]
        if not found:
            raise ValueError(f"`{name}`: no slot of the University shows {arg} magic")
        return found[0]
    if kind == "kingdom" and part in TOWN_BARS:
        return kingdom_stack_item(mem, part, arg)  # E09 T64
    if not arg:
        if kind == "altar" and part == "all" and (mem.altar() or {}).get("screen") == "creatures":
            return ALTAR_CREATURES_ALL
        return items[part]
    if arg.lstrip("-").isdigit():
        return items[part] + int(arg) * step
    if kind == "tavern" and part == "offer":
        # E09 T75 (batch TWN-8c): `offer:<hero>` the slot whose offer is that hero (the current
        # player's two offers, player +0x28 and +0x2C).
        offers = mem.player(mem.current_player())["offers"]
        found = [k for k, t in enumerate(offers) if t >= 0 and mem.hero(t)["name"] == arg]
        if not found:
            raise ValueError(f"`{name}`: no offer of the current player's is {arg}")
        return items[part] + found[0]
    if kind == "market" and part in ("give", "pay", "want") and arg in h3mem.RESOURCES:
        return items[part] + h3mem.RESOURCES.index(arg)  # E08 T129a: `give:wood`
    if kind == "market" and part == "player" and arg in COLOURS:
        # E08 T129a: the transfer's recipient by colour, at its place among the flags shown.
        offered = mem.market()["recipients"]
        if COLOURS.index(arg) not in offered:
            raise ValueError(f"`{name}`: the transfer offers "
                             f"{', '.join(COLOURS[c] for c in offered) or 'nobody'}")
        return items[part] + offered.index(COLOURS.index(arg))
    side = part.split()[0] if kind == "exchange" else ""
    hero = mem.hero(heroes[side])
    names = {a: mem.artifact_name(a) for a in [*hero["positions"].values(), *hero["backpack"]]}
    if part.endswith("worn"):
        found = [p for p, a in hero["positions"].items() if names[a] == arg]
    elif part.endswith("backpack"):
        found = [k for k, a in enumerate(hero["backpack"][:5]) if names[a] == arg]
    else:
        raise ValueError(f"`{name}`: only a worn position or a backpack place takes a name")
    if not found:
        raise ValueError(f"`{name}`: {hero['name']} shows no {arg} there")
    return items[part] + found[0] * step


def item_centre(mem, wanted):
    for item in mem.dialog_items():
        if item["id"] == wanted:
            x, y, width, height = item["box"]
            return x + width // 2, y + height // 2
    raise RuntimeError(f"the topmost dialog has no item {wanted}")


def kingdom_stack_item(mem, part, arg):
    """E09 T64 (batch TWN-7's TWN-7-9): the overview's towns page's stack `<x>,<y>:<slot>` (or
    `<x>,<y>,<level>:<slot>`) of the town whose entrance is that tile: its row the town's place
    in the current player's town list (the page as it opens: rows 0 to 3), the item KINGDOM_ROW x
    (row + 1) + 5 (`garrison`) or + 54 (`visitor`) + the slot."""
    m = re.match(r"(\d+),(\d+)(?:,(\d))?:([0-6])$", arg)
    if not m:
        raise ValueError(f"`{part}:{arg}`: the overview's stacks are `{part}:<x>,<y>:<slot>`")
    town = mem.town_at(int(m.group(1)), int(m.group(2)), int(m.group(3) or 0))
    towns = mem.town_list(mem.current_player())
    if town is None or town["index"] not in towns:
        raise ValueError(f"`{part}:{arg}`: no town of the current player's there")
    row = towns.index(town["index"])
    if row >= KINGDOM_ROWS:
        raise ValueError(f"`{part}:{arg}`: the town's row {row} is past the page's first four")
    return KINGDOM_ROW * (row + 1) + SCREEN_ITEMS["kingdom"][part] + int(m.group(4))


def town_stack_click(game, mem, name, heroes):
    """E09 T64: a left click on a stack of the town screen's bars (`garrison:<n>`,
    `visitor:<n>`) once the hover ran over it (town_hover), the mouse parked after it."""
    x, y = item_centre(mem, item_id(mem, "town", name, heroes))
    town_hover(game, mem, x, y)
    game.click(x, y, 0.5)
    game.move(*PARK)
    quiet_screen(game)


def quiet_screen(game, pause=0.4):
    time.sleep(pause)
    game.settled()


def click_item(game, mem, name, heroes):
    """A left click on the item `name` of the screen showing (its box's centre); the mouse
    parked after it."""
    kind = screen_kind(mem)
    game.click(*item_centre(mem, item_id(mem, kind, name, heroes)), 0.3)
    game.move(*PARK)
    quiet_screen(game)


def question_record(mem):
    """A question showing (a message with yes and no): the record its text was written from (or
    `?`); None when none shows."""
    if screen_kind(mem) != "message":
        return None
    ids = {i["id"] for i in mem.dialog_items()}
    if not set(QUESTION) <= ids:
        return None
    return h3lod.identify(mem.dialog_text()) or "?"


def answer_question(game, mem, answer, heroes):
    """Answers the question showing with `answer` (yes or no); returns its record."""
    record = question_record(mem)
    if answer not in ("yes", "no"):
        raise RuntimeError(f"a question ({record}) the action does not answer (`answer`)")
    click_item(game, mem, answer, heroes)
    return record


# E08 T110 (batch E12b's E12-11: the hero screen's morale and luck windows): the lines of the
# last right click's window, each by the records that format it (popup_lines).
LAST_POPUP = []
LINE_TABLES = ("ARRAYTXT.TXT", "GENRLTXT.TXT")


def popup_lines(text):
    """A window's text line by line, each named by the records of LINE_TABLES that format it
    (`ARRAYTXT:96`; several `ARRAYTXT:68|93`), else `[other: n characters]` (ADR-0009: names,
    not the text). Since E12 T10 (batch MOB-1d) a line of digits (a hero quick view's skills,
    spell points and counts, `12k` from 10 000) is kept as it is."""
    out = []
    for line in (line.strip() for line in text.split("\n")):
        if not line:
            continue
        if re.fullmatch(r"\d+k?", line):
            out.append(line)
            continue
        found = []
        for name in LINE_TABLES:
            try:
                hits = h3lod.matches(name, line)
            except (KeyError, OSError):
                continue
            if hits:
                found.append(f"{name.split('.')[0]}:{'|'.join(hits)}")
        out.append(", ".join(found) or building_line(line) or f"[other: {len(line)} characters]")
    return out


def building_line(line):
    """E09 T75 (batch TWN-8c): a morale or luck window's line `<a building's name> <+n>`
    (hero_morale_description 0x4DC320's and hero_luck_description 0x4DCAC0's "\\n%s +2" for the
    owner's first Castle with the Colossus, Rampart with the Spirit Guardian) by the BLDGSPEC.TXT
    record naming it (11 a faction: buildings 17 to 26, then the Resource Silo 15) and the change:
    `BLDGSPEC:9 (castle 26) +2`; None for another line (ADR-0009: the record, not the name)."""
    m = re.fullmatch(r"(.+?) ([+-]\d+)", line.strip())
    if not m:
        return None
    try:
        rows = h3lod.table("BLDGSPEC.TXT")
    except (KeyError, OSError):
        return None
    found = [k for k, row in enumerate(rows) if row and row[0].strip() == m.group(1).strip()]
    if not found:
        return None
    named = ", ".join(f"{faction_name(k // 11)} {17 + k % 11 if k % 11 < 10 else 15}"
                      for k in found)
    return f"BLDGSPEC:{'|'.join(map(str, found))} ({named}) {m.group(2)}"


def right_click(game, mem, name, heroes, answer):
    """A right click on the item `name` (E08 T47a): the button held while the screen is read. A
    question (the assembly's, GENRLTXT 733) stays after the release and is answered; a window
    shown while the button is held (an artifact's or a creature's) goes with it. Returns what
    opened: `question <record>`, `window <record>` (`?` for a text not identified) or `none`, and
    the question's record if one came."""
    kind = screen_kind(mem)
    before = mem.dialog()["at"]
    game.move(*item_centre(mem, item_id(mem, kind, name, heroes)))
    time.sleep(0.1)
    h3drive.run("xdotool", "mousedown", "3")
    time.sleep(0.6)
    shown = mem.dialog()
    opened = shown is not None and shown["at"] != before
    record = (h3lod.identify(mem.dialog_text()) or "?") if opened else None
    # E08 T110 (batch E12b's E12-11): the window's text line by line (popup_lines).
    LAST_POPUP[:] = popup_lines(mem.dialog_text()) if opened else []
    asked = question_record(mem) if opened else None
    h3drive.run("xdotool", "mouseup", "3")
    game.move(*PARK)
    quiet_screen(game)
    if asked is not None:
        answer_question(game, mem, answer, heroes)
        return f"question {asked}", asked
    return (f"window {record}" if opened else "none"), None


def slider_max(game, mem):
    """The split dialog's slider to its maximum (toward the target): its right arrow clicked until
    the counts stop changing (E08 T47a; the arrow moves one creature a click)."""
    x, y, width, height = next(i["box"] for i in mem.dialog_items() if i["id"] == SPLIT_SLIDER)
    arrow = (x + width - height // 2, y + height // 2)
    last, same = split_counts(mem), 0
    for _ in range(100000):
        game.click(*arrow, 0.05)
        now = split_counts(mem)
        same = same + 1 if now == last else 0
        if same >= 2:
            break
        last = now
    game.move(*PARK)
    quiet_screen(game)


def hire_amount(game, mem, wanted):
    """The hire dialog's amount set to `wanted` by its slider (E08 T90, E10-8's 2): a click on
    the slider's right end adds one, on its left end takes one (observed: `h3mem.SLIDER_VTABLE`,
    id 559); the amount read from the dialog's manager (+0xB8) after each click. Fails when the
    amount cannot be reached (it stops at the most)."""
    for _ in range(1000):
        state = mem.recruit_dialog()
        if state is None:
            raise RuntimeError("no hire dialog shows (`amount`)")
        if state["amount"] == wanted:
            break
        if state["slider"] is None:
            raise RuntimeError("the hire dialog has no slider item")
        x, y, width, height = next(i["box"] for i in state["items"] if i["id"] == state["slider"])
        end = x + width - height // 2 if state["amount"] < wanted else x + height // 2
        before = state["amount"]
        game.click(end, y + height // 2, 0.15)
        if mem.recruit_dialog()["amount"] == before:
            raise RuntimeError(f"the amount stays at {before} (the most is {state['most']}) "
                               f"short of {wanted}")
    game.move(*PARK)
    quiet_screen(game)


def market_amount(game, mem, wanted):
    """The trade window's amount set to `wanted` by its slider (E08 T129a, batch E14): a click on
    the slider's right end adds one, on its left end takes one, the amount read from its global
    (h3mem.MARKET_GLOBALS) after each click. Fails when the amount cannot be reached (it stops at
    the most)."""
    for _ in range(1000):
        state = mem.market()
        if state is None:
            raise RuntimeError("no trade window shows (`amount`)")
        if state["amount"] == wanted:
            break
        x, y, width, height = next(i["box"] for i in mem.dialog_items()
                                   if i["id"] == h3mem.MARKET_SLIDER)
        end = x + width - height // 2 if state["amount"] < wanted else x + height // 2
        before = state["amount"]
        game.click(end, y + height // 2, 0.12)
        if mem.market()["amount"] == before:
            raise RuntimeError(f"the amount stays at {before} (the most is {state['most']}) "
                               f"short of {wanted}")
    game.move(*PARK)
    quiet_screen(game)


def altar_amount(game, mem, wanted):
    """The Altar's amount of the selected army slot set to `wanted` by its slider (E08 T129b,
    batch E14's E14-10, E14-17): a click on the slider's right end adds one, on its left end
    takes one (as the hire dialog's), the amount read from the dialog (h3mem.altar) after each
    click. Fails without a selected slot or when the amount cannot be reached (it stops at the
    most)."""
    for _ in range(1000):
        state = mem.altar()
        if state is None or state["selected"] < 0:
            raise RuntimeError("no Altar slot selected (`amount`)")
        have = state["amounts"][state["selected"]]
        if have == wanted:
            break
        x, y, width, height = next(i["box"] for i in mem.dialog_items()
                                   if i["vtable"] == h3mem.SLIDER_VTABLE)
        end = x + width - height // 2 if have < wanted else x + height // 2
        game.click(end, y + height // 2, 0.12)
        if mem.altar()["amounts"][state["selected"]] == have:
            raise RuntimeError(f"the amount stays at {have} (the most is {state['most']}) "
                               f"short of {wanted}")
    game.move(*PARK)
    quiet_screen(game)


def market_screen_changed(mem, name):
    """E08 T129a: after a click on the trade window's screen button `name` (MARKET_SCREEN_BUTTONS),
    waits until that screen's dialog shows."""
    want = MARKET_SCREEN_BUTTONS[name]
    wait_for(lambda: (mem.market() or {}).get("shown") == want, f"the trade window's screen {want}")


def split_counts(mem):
    """The split dialog's two counts as it shows them, `<source> : <target>`."""
    if screen_kind(mem) != "split":
        raise RuntimeError("no split dialog shows")
    texts = {i["id"]: i["text"] for i in mem.dialog_items()}
    return " : ".join((texts.get(k) or "").strip() for k in SPLIT_COUNTS)


def shown_counts(mem, part, heroes=None):
    """The counts a screen shows under the army slots `part` (SHOWN_COUNTS): `slot: count` for
    each slot that shows one (`none`)."""
    kind = screen_kind(mem)
    if (kind, part) not in SHOWN_COUNTS:
        raise ValueError(f"the {kind} screen shows no counts of `{part}`")
    first = SHOWN_COUNTS[(kind, part)]
    texts = {i["id"]: i["text"] for i in mem.dialog_items() if i["state"] & SHOWN}
    shown = [(k, (texts.get(first + k) or "").strip()) for k in range(7)]
    return ", ".join(f"{k}: {t}" for k, t in shown if t) or "none"


CREATURES = 150  # the creature table's records (structs.toml: 0x6703B8, 150 of them)


def army_bars(mem, index):
    """E08 T120 (batch E13's E13-6): the army dialog's two bars as it shows them: each slot's
    count (SHOWN_COUNTS); the lower bar's creatures the hero's army's (its slots), the upper bar's
    named by the dialog's title (army_full_dialog_create 0x5D0B40: GENRLTXT 36 with the first
    stack's creature; its record by h3lod.identify, the creature by the longest of the game's
    creature names in it; the bars' pictures are no portraits' frames: E08 T120's first run):
    `the title GENRLTXT:36 (Angels); upper 0: 4; lower 0: 10 Archangels, ...`."""
    items = {i["id"]: i for i in mem.dialog_items()}
    texts = {k: (v.get("text") or "").strip() for k, v in items.items() if v["state"] & SHOWN}
    title = mem.dialog_text() or ""
    names = {mem.creature_name(c, n): c for c in range(CREATURES) for n in (1, 2)}
    named = max((n for n in names if n and n in title), key=len, default=None)
    hero = mem.hero(index)
    out = [f"the title {h3lod.identify(title) or '?'} ({named or 'no creature named'})"]
    for part, count in (("upper", 108), ("lower", 133)):
        for k in range(7):
            shown = texts.get(count + k)
            if not shown:
                continue
            creature = hero["slots"][k][0] if part == "lower" else -1
            out.append(f"{part} {k}: {shown}"
                       + (f" {mem.creature_name(creature, 2)}" if creature >= 0 else ""))
    return "; ".join(out)


def shown_backpack(mem):
    """The hero screen's five backpack places as it shows them, left to right (their pictures'
    frames: the artifacts' ids), `empty` for an empty place."""
    if screen_kind(mem) != "hero":
        raise RuntimeError("the hero screen does not show")
    frames = {i["id"]: i["frame"] for i in mem.dialog_items()
              if i["vtable"] == h3mem.PICTURE_VTABLE and i["state"] & SHOWN}
    first = SCREEN_ITEMS["hero"]["backpack"]
    hero_items = [frames.get(first + k, -1) for k in range(5)]
    return ", ".join(mem.artifact_name(a) if a > 0 else "empty" for a in hero_items)


# E08 T110 (batch E12a's E12-3, observed under Wine): the army dialog's and a garrison exchange's
# bar slots (upper 115-121, lower 140-146) have the state 0x2, a selected (highlighted) slot 0x6;
# a click on a stack selects it, a move clears it, a refused move or take leaves it.
BAR_SELECTED = 0x4


def bar_selection(mem):
    """The bar slot a garrison exchange or army dialog shows selected (E08 T110): `upper 0`,
    `lower 1`, `none`; None on another screen."""
    kind = screen_kind(mem)
    if kind not in ("army", "garrison"):
        return None
    items = SCREEN_ITEMS[kind]
    states = {i["id"]: i["state"] for i in mem.dialog_items()}
    found = [f"{part} {k}" for part in ("upper", "lower") for k in range(7)
             if states.get(items[part] + k, 0) & BAR_SELECTED]
    return ", ".join(found) or "none"


def run_actions(game, mem, step_hero, actions, level_up="left"):
    """Plays a step's `actions` in the screens showing (E08 T47a): each action one `click` (a list
    of item names, clicked in order on whichever screen shows at each), `right` (an item's name)
    or `slider = "max"` (the split dialog's) or, since E08 T90, `amount = <n>` (the hire dialog's
    slider set to n; since E08 T129a the trade window's), since E09 T14b `hall = true` (the town screen's hall opened) and `slot =
    <building id>` (the hall's slot showing it clicked: the building's dialog), since E09 T23
    `hero_in = true` (the town screen's visitor moved into the garrison: its portrait, then the
    garrison's) and `building = <building id>` (the town screen's building clicked: a dwelling's
    hire dialog), since E09 T34 `tavern = true` (the town screen's Tavern: the tavern dialog) and
    `hover = "<item>"` (the mouse over the item until the screen's status line changes: its
    record, `hovered`), since E09 T75 `gate = <town> | "cancel"` (the town screen's Castle
    Gate: its list played, castle_gate), or none (only reads); a question that comes is
    answered with the action's `answer`, a message's OK clicked (its record kept), since E08
    T129b a level-up dialog passed as the step's `level_up` (or the action's) says
    (pass_level_up; `order` the dialogs in order, `level_up_dialogs`). `record` and
    `note` read right after the action, as a step's do (the step's hero before and after it).
    Returns each action's observation: what it clicked, the questions' and messages' records,
    what a right click opened, the screen showing after it, its records and notes."""
    done = []
    for action in actions:
        kinds = [k for k in SCREEN_ACTIONS if k in action]
        if len(kinds) > 1 or set(action) - {*SCREEN_ACTIONS, "answer", "record", "note",
                                            "level_up", "opens"}:
            raise ValueError(f"an action does one of {', '.join(SCREEN_ACTIONS)}: {action}")
        chosen = action.get("level_up", level_up)
        obs = {"action": action, "questions": [], "messages": [], "order": [],
               "level_up_dialogs": [],
               "before": snapshot(mem, step_hero),
               # E08 T110 (batch E12a's E12-3): the bars' selected slot before the clicks.
               "selected_before": bar_selection(mem), "creature_windows": []}
        names = action.get("click", [])
        names = [names] if isinstance(names, str) else names
        for k, name in enumerate(names):
            heroes = screen_heroes(mem, screen_kind(mem), step_hero)
            was = screen_kind(mem)
            if was == "hire" and name.startswith("creature:") \
                    and mem.recruit_dialog()["index"] == int(name.partition(":")[2]):
                # E08 T129b (batch E14's E14-15): the hire dialog's creature already selected is
                # not clicked (a click on it opens the creature's window, as a player's second).
                obs.setdefault("selected_already", []).append(name)
                continue
            treasury = mem.player(mem.current_player())["resources"]
            if was == "town" and name.partition(":")[0] in TOWN_BARS:
                town_stack_click(game, mem, name, heroes)  # E09 T64: after its hover
            else:
                click_item(game, mem, name, heroes)
            if (was, name) == ("boat", "build") and screen_kind(mem) == "town":
                # E09 T54 (batch TWN-6's TWN-6-6, observed under Wine: the first run read the
                # treasury untouched): the town's Shipyard shows the ship's build before it takes
                # the price (survey E09-trades.md §5.2), so the payment is awaited (at most
                # BOAT_PAYMENT seconds: none comes when the game takes nothing).
                end = time.monotonic() + BOAT_PAYMENT
                while time.monotonic() < end and \
                        mem.player(mem.current_player())["resources"] == treasury:
                    time.sleep(0.1)
                quiet_screen(game)
            if (was, name) == ("tavern", "recruit"):
                # E09 T64 (batch TWN-7a's second hire, observed under Wine): a hire closes the
                # tavern dialog a moment after the click and a message (the Wall of Knowledge's)
                # may follow; read at once, the tavern still showed and the next action failed.
                end = time.monotonic() + TAVERN_CLOSE
                while time.monotonic() < end and screen_kind(mem) == "tavern":
                    time.sleep(0.1)
                quiet_screen(game)
            if was == "market" and name in MARKET_SCREEN_BUTTONS:
                market_screen_changed(mem, name)  # E08 T129a: another screen's dialog
            pass_dialogs(game, mem, obs, action.get("answer"), heroes, chosen)
            if was in ("army", "garrison"):
                obs.setdefault("clicks", []).append((name, bar_selection(mem)))
            following = names[k + 1].partition(":")[0] if k + 1 < len(names) else None
            if was in ("army", "garrison") and screen_kind(mem) == "creature" \
                    and following not in SCREEN_ITEMS["creature"]:
                # E08 T110 (batch E12a's E12-3): a second click on a selected stack opens the
                # creature's window: noted (after which click) and closed with its OK, unless the
                # action's next click is the window's own (the harness check's dismissal).
                obs["creature_windows"].append(name)
                click_item(game, mem, "ok", heroes)
        if "right" in action:
            heroes = screen_heroes(mem, screen_kind(mem), step_hero)
            obs["shown"], asked = right_click(game, mem, action["right"], heroes,
                                              action.get("answer"))
            obs["popup_lines"] = list(LAST_POPUP)  # E08 T110
            if asked is not None:
                obs["questions"].append({"record": asked, "kind": "other",
                                         "answer": action["answer"]})
            pass_dialogs(game, mem, obs, action.get("answer"), heroes)
        if action.get("hall"):
            open_hall(game, mem)  # E09 T14b
        if "slot" in action:
            open_slot(game, mem, int(action["slot"]))  # E09 T14b
        if action.get("hero_in"):
            # E09 T23 (batch TWN-3): the visitor's portrait, then the garrison's
            heroes = screen_heroes(mem, screen_kind(mem), step_hero)
            hero_into_garrison(game, mem)
            pass_dialogs(game, mem, obs, action.get("answer"), heroes)
        if "building" in action:
            # E09 T23: a dwelling's hire; since E09 T54 (batch TWN-6) what `opens` names, a
            # message recorded and its OK clicked.
            heroes = screen_heroes(mem, screen_kind(mem), step_hero)
            obs["opened"] = open_building(game, mem, int(action["building"]),
                                          action.get("opens", "hire"))
            pass_dialogs(game, mem, obs, action.get("answer"), heroes)
        if "pixel" in action:
            heroes = screen_heroes(mem, screen_kind(mem), step_hero)  # E09 T54 (TWN-6-6)
            obs["opened"] = town_pixel(game, mem, action["pixel"], action.get("opens", "nothing"))
            pass_dialogs(game, mem, obs, action.get("answer"), heroes)
        if action.get("tavern"):
            open_tavern(game, mem)  # E09 T34: the town screen's Tavern
        if "gate" in action:
            obs["gate"] = castle_gate(game, mem, action["gate"], obs)  # E09 T75
        if "hover" in action:
            obs["hovered"] = hover_status(game, mem, action["hover"])  # E09 T34
        if "amount" in action and screen_kind(mem) == "market":
            market_amount(game, mem, int(action["amount"]))  # E08 T129a: the trade window's
        elif "amount" in action and screen_kind(mem) == "altar":
            altar_amount(game, mem, int(action["amount"]))  # E08 T129b: the selected slot's
        elif "amount" in action:
            hire_amount(game, mem, int(action["amount"]))  # E08 T90: the hire dialog's slider
        if "slider" in action:
            if action["slider"] != "max":
                raise ValueError(f"`slider = {action['slider']!r}`: only \"max\"")
            slider_max(game, mem)
        reads = observations([*action.get("record", {}).values(),
                              *action.get("note", {}).values()])
        if "university" in reads and screen_kind(mem) == "university":
            obs["university"] = university_slots(game, mem)  # E09 T54: hovered, so read here
        obs["screen"] = screen_kind(mem)
        obs["after"] = snapshot(mem, step_hero)
        # E08 T110 (batch E12a's E12-3): a `row:<table>` field adds a table row (record_value).
        obs["record"] = {field: record_value(obs, field, what, mem)
                         for field, what in action.get("record", {}).items()}
        obs["notes"] = [f"{label}: {got}" for label, what in action.get("note", {}).items()
                        if (got := value(obs, what, mem)) != "none"]
        done.append(obs)
    return done


def open_hall(game, mem):
    """E09 T14b (batch TWN-2): on the town screen, a click on the hall's building (the shown one of
    the items 10 to 13, its box's centre); the hall must open."""
    if screen_kind(mem) != "town":
        raise RuntimeError(f"`hall`: no town screen shows ({screen_kind(mem)})")
    shown = [i for i in mem.dialog_items() if i["id"] in HALL_BUILDINGS and i["state"] == 0x6]
    if len(shown) != 1:
        raise RuntimeError(f"`hall`: the town screen shows {len(shown)} hall buildings")
    x, y, width, height = shown[0]["box"]
    at = hall_point(game, mem, shown[0]["id"], (x, y, width, height))
    game.click(*at, 0.5)
    game.move(*PARK)
    wait_for(lambda: screen_kind(mem) == "hall", lambda: "`hall`: the hall did not open "
             f"({screen_kind(mem)}; the town screen's building {shown[0]['id']} clicked at "
             f"{at})", 5.0)
    quiet_screen(game)


def hall_point(game, mem, building, box):
    """E09 T44 (batch TWN-5's TWN-5-3: a Tower with Mage Guild 5, whose hall's box centre the
    guild's picture covers): the point of the hall building's box (x, y, width, height) to click,
    the first of its centre, then a grid 8 pixels apart from its middle out, where the town
    screen's status line (item 151) names the building (BLDGNEUT.TXT's hall names, the same for
    every faction; h3lod.building_names); the centre when none does (the click then fails as
    before)."""
    x, y, width, height = box
    name = h3lod.building_names(0).get(building, "")
    middle = (x + width // 2, y + height // 2)
    grid = sorted(((px, py) for px in range(x + 4, x + width - 3, 8)
                   for py in range(y + 4, y + height - 3, 8)),
                  key=lambda p: ((p[0] - middle[0]) ** 2 + (p[1] - middle[1]) ** 2, p))
    for point in [middle, *grid]:
        game.move(*point)
        time.sleep(0.15)
        if name and name in (item_text(mem, TOWN_STATUS) or ""):
            return point
    return middle


def hall_slot(mem, building):
    """E09 T14b: the hall's slot (from 0) whose picture shows `building`, None for none."""
    return next((i["id"] - HALL_SLOT for i in mem.dialog_items()
                 if HALL_SLOT <= i["id"] < HALL_SLOT + 100 and i["frame"] == building), None)


def open_slot(game, mem, building):
    """E09 T14b (batch TWN-2): in the hall, a click on the slot that shows `building`; its
    building's dialog must open."""
    if screen_kind(mem) != "hall":
        raise RuntimeError(f"`slot = {building}`: no hall shows ({screen_kind(mem)})")
    slot = hall_slot(mem, building)
    if slot is None:
        raise RuntimeError(f"`slot = {building}`: no slot of the hall shows that building")
    game.click(*item_centre(mem, HALL_SLOT + slot), 0.5)
    game.move(*PARK)
    wait_for(lambda: screen_kind(mem) == "build", lambda: f"`slot = {building}`: its dialog "
             f"did not open ({screen_kind(mem)})", 5.0)
    quiet_screen(game)


def open_window(game, mem, kind, opens=None):
    """E24 M7 T5b: on the town screen, a click on the building that opens `kind`'s window (the
    shown one of FORT_BUILDINGS for `fort`, of GUILD_BUILDINGS for `guild`), where the status line
    names it (building_point), and what it opens: `opens` (TOWN_OPENS; `kind` by default, a
    `message` for the guild's spell book offer). Returns the screen kind showing."""
    if screen_kind(mem) != "town":
        raise RuntimeError(f"`{kind}`: no town screen shows ({screen_kind(mem)})")
    ids = FORT_BUILDINGS if kind == "fort" else GUILD_BUILDINGS
    shown = [i for i in mem.dialog_items() if i["id"] in ids and i["state"] & 0x6 == 0x6]
    if len(shown) != 1:
        raise RuntimeError(f"`{kind}`: the town screen shows {len(shown)} of its buildings")
    point = hovered_point(game, mem, shown[0]["id"], shown[0]["box"])
    return town_click(game, mem, point, opens or kind,
                      f"`{kind}`: the building {shown[0]['id']} (at {point})")


def hovered_point(game, mem, building, box):
    """E24 M7 T5b: the point of a town screen building's box (x, y, width, height) where the
    screen's hover names it (the town manager's hovered building, `Mem.town_screen`; the Rampart's
    Mage Guild 5's status text did not match its name for building_point): the centre first, then
    a grid 8 pixels apart from its middle out; the centre when none does."""
    x, y, width, height = box
    middle = (x + width // 2, y + height // 2)
    grid = sorted(((px, py) for px in range(x + 4, x + width - 3, 8)
                   for py in range(y + 4, y + height - 3, 8)),
                  key=lambda p: ((p[0] - middle[0]) ** 2 + (p[1] - middle[1]) ** 2, p))
    for point in [middle, *grid]:
        game.move(*point)
        time.sleep(0.08)
        if mem.town_screen()["hovered"] == building:
            return point
    return middle


def hero_into_garrison(game, mem):
    """E09 T23 (batch TWN-3; survey E09-growth.md §9, move 7): on the town screen, the visitor's
    portrait (the lower bar's, TOWN_PORTRAITS) selected and the garrison's (the upper bar's: the
    garrison hero's or the town's flag) clicked; a message that comes (a refusal) is left for the
    caller. Read live under Wine: the lower portrait is item 124 (its selection frame 125, shown
    once selected), the upper the flag 100 or the garrison hero's portrait 122 (its frame 123),
    each 58 x 64; a click acts in the mode the mouse's hover set (`town_hero_hover` 0x5C7250), so
    each click waits until the screen's status line (item 151) shows the hover's text (a click
    right after one move was lost: the hover not yet run)."""
    if screen_kind(mem) != "town":
        raise RuntimeError(f"`hero_in`: no town screen shows ({screen_kind(mem)})")
    lower, upper = ((x + 29, y + 32) for x, y in TOWN_PORTRAITS)
    town_hover(game, mem, *lower)
    game.click(*lower, 0.5)
    # E09 T34 (batch TWN-4a: after the tavern dialog closed) the frame's state read 0x7 (bit 0x1
    # set besides): shown is enough.
    wait_for(lambda: (item_state(mem, TOWN_VISITOR_FRAME) or 0) & SHOWN,
             "`hero_in`: the visitor's portrait was not selected", 3.0)
    town_hover(game, mem, *upper)
    game.click(*upper, 1.0)
    game.move(*PARK)
    quiet_screen(game)


def town_hover(game, mem, x, y, limit=5.0):
    """E09 T23: the mouse moved onto (x, y) of the town screen (from its middle, a pixel either way
    in turn) until the status line (item 151) changes: the hover ran."""
    game.move(400, 300)
    time.sleep(0.3)
    before = item_text(mem, TOWN_STATUS)
    end, k = time.monotonic() + limit, 0
    while time.monotonic() < end:
        game.move(x + k % 2, y)
        k += 1
        time.sleep(0.25)
        if (text := item_text(mem, TOWN_STATUS)) and text != before:
            return
    raise RuntimeError(f"the town screen's status line did not change over ({x}, {y})")


def item_state(mem, item):
    """E09 T23: the topmost dialog's item's state, None without it."""
    return next((i["state"] for i in mem.dialog_items() if i["id"] == item), None)


def item_text(mem, item):
    """E09 T23: the topmost dialog's text item's text, None without it."""
    return next((i["text"] for i in mem.dialog_items() if i["id"] == item), None)


# E09 T54 (batch TWN-6): what a town screen's click (a building's, a pixel's) may open, by the
# screen kind it waits for (`nothing`: the town screen still shows OPENS_NOTHING seconds later).
TOWN_OPENS = ("hire", "market", "message", "boat", "university", "nothing",
              "gate",  # E09 T75: the Castle Gate's list
              "fort", "guild",  # E24 M7 T5b: the fort's and the Mage Guild's windows
              "tavern")  # E24 M7 T6b2: the tavern dialog (the Thieves' Guild's way in)
OPENS_NOTHING = 1.5
BOAT_PAYMENT = 8.0  # E09 T54: the longest wait for a town's boat's price (run_actions)


def open_building(game, mem, building, opens="hire"):
    """E09 T23 (batch TWN-3): on the town screen, a click on the building `building` (its item, id
    the building id, shown: state 0x6; at its box's centre) and the hire dialog it opens (a
    dwelling's or a horde's: survey E09-growth.md §8). Since E09 T54 (batch TWN-6) clicked where
    the status line names it (building_point: the town's faction's names, the centre first: the
    click goes by the screen's word map, survey E09-trades.md §5.8) and waits for what `opens`
    names (TOWN_OPENS; town_click). Returns the screen that showed after it."""
    if screen_kind(mem) != "town":
        raise RuntimeError(f"`building = {building}`: no town screen shows ({screen_kind(mem)})")
    shown = [i for i in mem.dialog_items() if i["id"] == building and i["state"] & 0x6 == 0x6]
    if len(shown) != 1:
        raise RuntimeError(f"`building = {building}`: the town screen shows it {len(shown)} times")
    point = building_point(game, mem, building, shown[0]["box"])
    return town_click(game, mem, point, opens, f"`building = {building}` (at {point})")


def building_point(game, mem, building, box):
    """E09 T54: the point of a town screen building's box (x, y, width, height) where the status
    line (item 151) names it: the centre first, then a grid 8 pixels apart from its middle out
    (as hall_point); the centre when none does or the town's names are not known."""
    town = mem.screen_town()
    names = h3lod.building_names(mem.town_record(town)["faction"]) if town is not None else {}
    x, y, width, height = box
    middle = (x + width // 2, y + height // 2)
    name = names.get(building, "")
    if not name:
        return middle
    grid = sorted(((px, py) for px in range(x + 4, x + width - 3, 8)
                   for py in range(y + 4, y + height - 3, 8)),
                  key=lambda p: ((p[0] - middle[0]) ** 2 + (p[1] - middle[1]) ** 2, p))
    for point in [middle, *grid]:
        game.move(*point)
        time.sleep(0.15)
        if name in (item_text(mem, TOWN_STATUS) or ""):
            return point
    return middle


def town_pixel(game, mem, pixel, opens):
    """E09 T54 (batch TWN-6's TWN-6-6: the Fortress's dock at (233, 341), the one pixel of the
    Shipyard the ship does not cover, survey E09-trades.md §5.8): a click on the town screen at
    exactly that pixel, after the status line changed over it (the hover run: a click right after
    one move was lost under Wine, hero_into_garrison), waiting for what `opens` names."""
    if screen_kind(mem) != "town":
        raise RuntimeError(f"`pixel = {pixel}`: no town screen shows ({screen_kind(mem)})")
    x, y = pixel
    game.move(400, 300)
    time.sleep(0.3)
    before = item_text(mem, TOWN_STATUS)
    game.move(x, y)
    end = time.monotonic() + 3.0
    while time.monotonic() < end and item_text(mem, TOWN_STATUS) == before:
        time.sleep(0.1)
    return town_click(game, mem, (x, y), opens, f"`pixel = {pixel}`")


def town_click(game, mem, point, opens, what):
    """E09 T54: a click on the town screen at `point` and what it opens: the screen kind `opens`
    (TOWN_OPENS), waited for 5 s (`nothing`: still the town screen OPENS_NOTHING seconds after);
    another kind stops the batch, named. Returns the kind showing."""
    if opens not in TOWN_OPENS:
        raise ValueError(f"{what}: `opens = {opens!r}`, one of {', '.join(TOWN_OPENS)}")
    game.click(*point, 0.5)
    game.move(*PARK)
    if opens == "nothing":
        time.sleep(OPENS_NOTHING)
    else:
        wait_for(lambda: screen_kind(mem) != "town", lambda: f"{what}: nothing opened, "
                 f"{opens} expected", 5.0)
        quiet_screen(game)
    kind = screen_kind(mem)
    if kind != ("town" if opens == "nothing" else opens):
        raise RuntimeError(f"{what}: {kind} opened, {opens} expected "
                           f"({unknown_vtable(mem) or 'a known screen'})")
    return kind


def gate_tile(choice):
    """E09 T75: a town a recipe names for a town list: a place's name (the recipe's `[places]`)
    or [x, y] / [x, y, level], its entrance."""
    if isinstance(choice, str):
        if choice not in PLACES or len(PLACES[choice]) not in (2, 3):
            raise ValueError(f"`{choice}`: no place of one tile of that name in `[places]`")
        choice = PLACES[choice]
    return [*choice, 0][:3]


def town_entry_text(mem, index):
    """E09 T75: a game town by its index as the town lists' records write it: its place's name
    (or its entrance) and the index, `TR (town 1)`."""
    return f"{place_name(mem.town_record(index)['place'])} (town {index})"


def gate_choose(game, mem, choice):
    """E09 T75 (batch TWN-8a; survey E09-travel-grail.md §2, §3): the town list on top
    (h3mem.Mem.town_gate: Town Portal's at Advanced and Expert, the Castle Gate's): its entries
    kept (`list`, the game towns' indices in order; `scroll`), then `choice` played: "cancel" its
    cancel (0x7801); a town (gate_tile) its row clicked (item 4 + its entry less the scroll; the
    selection +0x74 read back, the click tried three times), the OK's state kept (`ok`), then OK
    (0x7802); a town not listed is noted and the list cancelled. Returns the record; `chosen` the
    town's index, "cancel" or what was not listed."""
    shown = mem.town_gate()
    if shown is None:
        raise RuntimeError(f"no town list shows ({screen_kind(mem)})")
    record = {"list": shown["towns"], "scroll": shown["scroll"],
              "selected_before": shown["selected"]}
    if choice == "cancel":
        record["chosen"] = "cancel"
        click_item(game, mem, "cancel", None)
        return record
    tile = gate_tile(choice)
    town = mem.town_at(*tile)
    if town is None:
        raise ValueError(f"`{choice}`: no town's entrance on {tile_name(tile)}")
    if town["index"] not in shown["towns"]:
        record["chosen"] = f"{town_entry_text(mem, town['index'])} not listed: cancelled"
        click_item(game, mem, "cancel", None)
        return record
    entry = shown["towns"].index(town["index"])
    row = entry - shown["scroll"]
    if not 0 <= row < h3mem.TOWN_GATE_ROWS:
        raise RuntimeError(f"`{choice}`: entry {entry} is off the list's rows (scroll "
                           f"{shown['scroll']}); the list's scrolling is not played")
    for clicks in range(1, 4):
        click_item(game, mem, f"row:{row}", None)
        if (mem.town_gate() or {}).get("selected") == entry:
            break
    else:
        raise RuntimeError(f"`{choice}`: the row {row}'s click selects nothing "
                           f"({mem.town_gate()})")
    state = item_state(mem, SCREEN_ITEMS["gate"]["ok"])
    record["ok"] = ("no button" if state is None else f"{button_text(state)} (state {state:#x})"
                    + (f" after {clicks} clicks on the row" if clicks > 1 else ""))
    record["chosen"] = town["index"]
    click_item(game, mem, "ok", None)
    return record


def castle_gate(game, mem, choice, obs):
    """E09 T75 (batch TWN-8a's TWN-8-4; survey E09-travel-grail.md §3): an action `gate =
    <town> | "cancel"` on the town screen: a click on the Castle Gate (building 22, the
    Inferno's: town_castle_gate_click 0x5D3B6D) where the status line names it (building_point),
    and what opened kept (`opened`: `the list`, a message's record, its OK clicked: GENRLTXT 127
    without a visitor; `nothing`); the list played by gate_choose; after a town chosen, the
    town screen's rebuild for it awaited (the town manager's town, h3mem.Mem.screen_town; or a
    message first) and the messages of the arrival passed (the destination's buildings,
    town_visit_buildings), into `obs` (`messages`, `order`). Returns the record, with the
    screen's town before and after (`screen_before`, `screen_after`)."""
    if screen_kind(mem) != "town":
        raise RuntimeError(f"`gate = {choice!r}`: no town screen shows ({screen_kind(mem)})")
    record = {"screen_before": mem.screen_town()}
    shown = [i for i in mem.dialog_items()
             if i["id"] == CASTLE_GATE and i["state"] & 0x6 == 0x6]
    if len(shown) != 1:
        raise RuntimeError(f"`gate = {choice!r}`: the town screen shows building "
                           f"{CASTLE_GATE} {len(shown)} times")
    point = building_point(game, mem, CASTLE_GATE, shown[0]["box"])
    game.click(*point, 0.5)
    game.move(*PARK)
    end = time.monotonic() + GATE_OPENS
    while time.monotonic() < end and screen_kind(mem) == "town":
        time.sleep(0.1)
    quiet_screen(game)
    kind = screen_kind(mem)
    if kind == "message":
        record["opened"] = f"a message {message_record(mem)}"
        pass_dialogs(game, mem, obs, None, None)
        record["screen_after"] = mem.screen_town()
        return record
    if kind != "gate":
        record["opened"] = ("nothing" if kind == "town"
                            else f"another screen ({kind}, {unknown_vtable(mem) or 'known'})")
        record["screen_after"] = mem.screen_town()
        return record
    record["opened"] = "the list"
    record.update(gate_choose(game, mem, choice))
    end = time.monotonic() + GATE_ARRIVAL
    if isinstance(record["chosen"], int):
        while time.monotonic() < end and screen_kind(mem) != "message" and not (
                screen_kind(mem) == "town" and mem.screen_town() == record["chosen"]):
            time.sleep(0.1)
        late = time.monotonic() + GATE_LATE
        while time.monotonic() < late and screen_kind(mem) != "message":
            time.sleep(0.1)
    else:
        while time.monotonic() < end and screen_kind(mem) != "town":
            time.sleep(0.1)
    quiet_screen(game)
    pass_dialogs(game, mem, obs, None, None)
    record["screen_after"] = mem.screen_town()
    return record


def gate_text(mem, record, part=None):
    """E09 T75: a town list's record (gate_choose, castle_gate; a cast's or an action's
    `gate`): `opened` (`the list`, `a message GENRLTXT:127`, `nothing`), `list` (its entries in
    order, town_entry_text: `I2 (town 4)`; `empty`), `chosen` (the town, `cancelled`, or the
    town not listed), `ok` (the OK's state after the row's click), `screen` (the town screen's
    town before and after: the Castle Gate's); none: the whole in one line; `no list` without
    a record."""
    if not record:
        return "no list"
    listed = ", ".join(town_entry_text(mem, t) for t in record.get("list", [])) or "empty"
    chosen = record.get("chosen")
    chosen = ("none" if chosen is None else "cancelled" if chosen == "cancel"
              else town_entry_text(mem, chosen) if isinstance(chosen, int) else chosen)
    screen = record.get("screen_before"), record.get("screen_after")
    parts = {"opened": record["opened"],
             "list": listed if "list" in record else "none",
             "chosen": chosen, "ok": record.get("ok", "none"),
             "screen": " to ".join("none" if t is None else town_entry_text(mem, t)
                                   for t in screen) if "screen_before" in record else "none"}
    if part:
        if part not in parts:
            raise ValueError(f"unknown part `gate:{part}` ({', '.join(parts)})")
        return parts[part]
    if "list" not in record:
        return parts["opened"]
    return (f"{parts['opened']}: {listed}; "
            + ("cancelled" if chosen == "cancelled"
               else f"{chosen} chosen (OK {parts['ok']})" if "ok" in record else chosen))


def towns_list_text(mem):
    """E09 T75 (batch TWN-8a): every town in the game's order (h3mem.Mem.towns: its index,
    which the town lists and a hero's marks go by), `<index> <place> (<entrance>) <owner>,
    visitor <name>`, `; ` between: `0 TB (46,34) blue, visitor none; 8 U (12,24,1) red, visitor
    TWN-8-3b`. The visitor is the record's +0x10; while it reads none, a hero on the entrance is
    added (`none (TWN-8-3 on the entrance)`: the selected hero's town reads none, README "Towns");
    a record whose own index (+0x0) is not its place in the vector says so."""
    heroes = mem.heroes()
    out = []
    for town in mem.towns():
        place, tile = place_name(town["place"]), tile_name(town["place"])
        owner = "neutral" if town["owner"] < 0 else colour_name(town["owner"])
        visitor = town["visiting_hero"]
        if visitor >= 0:
            seen = mem.hero(visitor)["name"]
        else:
            on = [h["name"] for h in heroes if list(h["tile"]) == town["place"]]
            seen = f"none ({on[0]} on the entrance)" if on else "none"
        number = "" if town["number"] == town["index"] else f" (its index {town['number']})"
        out.append(f"{town['index']}{number} {place}" + (f" ({tile})" if place != tile else "")
                   + f" {owner}, visitor {seen}")
    return "; ".join(out) or "none"


def open_tavern(game, mem):
    """E09 T34 (batch TWN-4): on the town screen, a click on the Tavern (building 5, or the
    Castle's Brotherhood of the Sword 22 drawn over it: the shown one) and the tavern dialog it
    opens."""
    if screen_kind(mem) != "town":
        raise RuntimeError(f"`tavern`: no town screen shows ({screen_kind(mem)})")
    # The state 0x6 (shown, active), bit 0x1 aside (read 0x7 after a portrait's click: E09 T34's
    # first run); the Castle's Brotherhood item stands at 0x4 while not built.
    shown = [i for i in mem.dialog_items() if i["id"] in TAVERN_BUILDINGS
             and i["state"] & 0x6 == 0x6]
    if len(shown) != 1:
        raise RuntimeError(f"`tavern`: the town screen shows {len(shown)} Taverns "
                           f"({[(i['id'], hex(i['state'])) for i in mem.dialog_items() if i['id'] in TAVERN_BUILDINGS]})")
    x, y, width, height = shown[0]["box"]
    game.click(x + width // 2, y + height // 2, 0.5)
    game.move(*PARK)
    wait_for(lambda: screen_kind(mem) == "tavern", lambda: "`tavern`: no tavern dialog opened "
             f"({screen_kind(mem)}; building {shown[0]['id']} clicked)", 5.0)
    quiet_screen(game)


# E09 T34: each screen's status line (its text item) for `hover`, and the tables its texts come
# from before h3lod's (the tavern's: TvrnInfo.txt, tavern_dialog_hint's 0x6A5E40 to 0x6A5E48).
STATUS_ITEMS = {"tavern": TAVERN_STATUS, "town": TOWN_STATUS,
                "university": UNIVERSITY_STATUS, "university_buy": UNIVERSITY_STATUS}  # E09 T54
STATUS_TABLES = {"tavern": ("TVRNINFO.TXT",)}


def hover_status(game, mem, name, limit=5.0):
    """E09 T34 (batch TWN-4: the tavern's Recruit): the mouse moved onto the item `name` of the
    screen showing (from the screen's middle, a pixel either way in turn) until the screen's
    status line (STATUS_ITEMS) changes; its text as the record it was written from (the screen's
    STATUS_TABLES first, then h3lod.identify; `[other: n characters]`, ADR-0009: never the
    text)."""
    kind = screen_kind(mem)
    if kind not in STATUS_ITEMS:
        raise RuntimeError(f"`hover = {name!r}`: no status line known on the {kind} screen")
    x, y = item_centre(mem, item_id(mem, kind, name, {"": None}))
    shown = mem.dialog()["box"]
    game.move(shown[0] + 8, shown[1] + 8)
    time.sleep(0.4)
    before = item_text(mem, STATUS_ITEMS[kind])
    end, k, text = time.monotonic() + limit, 0, None
    while time.monotonic() < end:
        game.move(x + k % 2, y)
        k += 1
        time.sleep(0.25)
        if (text := item_text(mem, STATUS_ITEMS[kind])) and text != before:
            break
    game.move(*PARK)
    if not text or text == before:
        return "unchanged"
    for name in STATUS_TABLES.get(kind, ()):
        if hits := h3lod.matches(name, text):
            return f"{name.split('.')[0]}:{hits[0]}"
    return h3lod.identify(text) or f"[other: {len(text)} characters]"


def university_slots(game, mem):
    """E09 T54 (batch TWN-6's TWN-6-7): the University's four slots as shown, each `Fire Magic:
    learnable (GENRLTXT:608; banner 1)`: the school its picture shows (frame 3 x skill + 3), the
    state its hovered status line gives (hover_status: the record the text was written from,
    UNIVERSITY_STATES; ADR-0009: never the text) and its banners' frame (1 learnable, 0 not)."""
    items = {i["id"]: i for i in mem.dialog_items()}
    slots = []
    for k in range(4):
        at = UNIVERSITY_SLOT + UNIVERSITY_STEP * k
        record = hover_status(game, mem, f"slot:{k}")
        banners = sorted({items[at + j]["frame"] for j in (1, 2)})
        slots.append(f"{h3mem.SKILLS[(items[at]['frame'] - 3) // 3]}: "
                     f"{UNIVERSITY_STATES.get(record, 'other')} ({record}; banner "
                     f"{'/'.join(map(str, banners))})")
    return "; ".join(slots)


def university_value(mem, what, obs):
    """E09 T54 (batch TWN-6's TWN-6-7): `university` the four slots an action's record read
    (university_slots, read in run_actions while the dialog shows: `no University` without one);
    `university:buy` the purchase box's buy button (`enabled (state 0x6)`, `disabled (state
    0x26)`; `no purchase box`). None when `what` is neither."""
    if what == "university":
        return obs.get("university") or "no University"
    if what == "university:buy":
        if screen_kind(mem) != "university_buy":
            return "no purchase box"
        return recruit_text(item_state(mem, UNIVERSITY_BUY))
    return None


def def_name(mem, item):
    """E09 T34: the resource name of a picture item's or a DEF item's object (+0x4: `itgflags.def`,
    `HPS000Kn.pcx`), lower case; empty for other items."""
    if item["vtable"] not in (PICTURE_ITEM, DEF_ITEM) or item["def"] < 0x10000:
        return ""
    return mem.c_string(item["def"] + 4, 16).lower()


def tavern_state(mem):
    """E09 T34 (batch TWN-4): the tavern dialog showing, None without it: the offers it shows
    (the slots whose portraits 5, 6 show), the slot selected (its +0x60 and the selection frame
    shown), Recruit's state."""
    if screen_kind(mem) != "tavern":
        return None
    items = {i["id"]: i for i in mem.dialog_items()}
    recruit = items.get(SCREEN_ITEMS["tavern"]["recruit"])
    return {"shown": [k for k in (0, 1) if items.get(5 + k, {}).get("state", 0) & SHOWN],
            "selected": mem.i32(mem.dialog()["at"] + TAVERN_SELECTED),
            "framed": [k for k, f in enumerate(TAVERN_FRAMES)
                       if items.get(f, {}).get("state", 0) & SHOWN],
            "recruit": None if recruit is None else recruit["state"]}


def recruit_text(state):
    """E09 T34: Recruit's look (`enabled (state 0x6)`, `disabled (state 0x2e)`, `hidden`)."""
    if state is None:
        return "no Recruit"
    if not state & SHOWN:
        return f"hidden (state {state:#x})"
    return f"{'disabled' if state & BUILD_GREYED else 'enabled'} (state {state:#x})"


def guild_state(mem):
    """E09 T34 (batch TWN-4; survey E09-tavern.md §6, §13): the Thieves' Guild window showing, None
    without it: each row's places (the flags' colours by place, from the first; the rows without
    flags not shown), the columns' colours (+0x60, as many as the shown places' headers 800 to
    807) and per column its parts as shown: the best hero (its portrait's type), the four primary
    skills (text), the tactic (its text's record) and the best creature (twcrport's frame - 2)."""
    if screen_kind(mem) != "thieves":
        return None
    shown = mem.dialog()
    x0, y0 = shown["box"][:2]
    items = mem.dialog_items()
    by_id = {i["id"]: i for i in items if i["id"] != 0xFFFF}
    columns = sum(1 for i in items if 800 <= i["id"] < 808 and i["state"] & SHOWN)
    colours = [mem.i32(shown["at"] + GUILD_COLUMNS + 4 * c) for c in range(columns)]
    rows = {}
    for item in items:
        if item["vtable"] == DEF_ITEM and def_name(mem, item) == "itgflags.def" \
                and item["state"] & SHOWN:
            x, y = item["box"][0] - x0, item["box"][1] - y0
            row, place = (y - GUILD_Y) // GUILD_ROW, (x - GUILD_X) // GUILD_PLACE
            rows.setdefault(row, {}).setdefault(place, []).append(item["frame"])
    portraits = None
    parts = []
    for c, colour in enumerate(colours):
        part = {"colour": colour}
        hero = by_id.get(GUILD_HERO + c)
        if hero and hero["state"] & SHOWN and def_name(mem, hero).startswith("hps"):
            portraits = portraits or mem.portrait_types()
            part["hero"] = portraits.get(def_name(mem, hero))
        skills = [by_id.get(k + c) for k in GUILD_SKILLS]
        if all(i and i["vtable"] == TEXT_ITEM and i["state"] & SHOWN for i in skills):
            part["skills"] = [i["text"] for i in skills]
        tactic = [i for i in items if i["id"] == 0xFFFF and i["vtable"] == TEXT_ITEM
                  and i["state"] & SHOWN and i["box"][1] - y0 == GUILD_TACTIC_Y
                  and abs(i["box"][0] - x0 - (GUILD_X - 2 + GUILD_PLACE * c)) <= 4]
        if tactic:
            part["tactic"] = h3lod.identify(tactic[0]["text"] or "") or \
                f"[other: {len(tactic[0]['text'] or '')} characters]"
        creature = by_id.get(GUILD_CREATURE + c)
        if creature and creature["state"] & SHOWN and def_name(mem, creature) == "twcrport.def":
            part["creature"] = creature["frame"] - 2
        parts.append(part)
    return {"columns": colours, "rows": {r: rows[r] for r in sorted(rows)}, "parts": parts}


def guild_text(mem, state, part="all"):
    """E09 T34: the guild's record (guild_state): `rows` (`towns: 1st red, blue; heroes: 1st red,
    2nd blue`), `parts` (`red: hero TWN-4-7s (Orrin), skills 5 5 1 1, tactic GENRLTXT:n,
    creature Archangel; blue: ...`), `all` both (`2 rows: ...; parts: ...`); `no guild`."""
    if state is None:
        return "no guild"
    places = ("1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th")
    rows = "; ".join(
        f"{GUILD_ROWS[r] if 0 <= r < len(GUILD_ROWS) else f'row {r}'}: " + ", ".join(
            f"{places[p] if 0 <= p < 8 else p} " + "+".join(COLOURS[c] if 0 <= c < 8 else str(c)
                                                          for c in colours)
            for p, colours in sorted(state["rows"][r].items()))
        for r in state["rows"])
    shown = []
    for part in state["parts"]:
        got = []
        if "hero" in part:
            t = part["hero"]
            got.append("hero none" if t is None else
                       f"hero {mem.hero(t)['name']} (type {t})")
        if "skills" in part:
            got.append("skills " + " ".join(part["skills"]))
        if "tactic" in part:
            got.append(f"tactic {part['tactic']}")
        if "creature" in part:
            got.append(f"creature {mem.creature_name(part['creature'], 1)}")
        colour = COLOURS[part["colour"]] if 0 <= part["colour"] < 8 else str(part["colour"])
        shown.append(f"{colour}: {', '.join(got) or 'nothing'}")
    parts = "; ".join(shown) or "none"
    if part == "rows":
        return rows or "none"
    if part == "parts":
        return parts
    return f"{len(state['rows'])} rows: {rows or 'none'}; parts: {parts}"


def open_town_screen(game, mem, entrance, obs=None):
    """E09 T34 (batch TWN-4: a town's tavern without a visitor): the current player's town whose
    entrance is `entrance` ([x, y] or [x, y, level]) selected from the town list (select_town) and
    its row clicked again: its screen. Since E09 T44 (batch TWN-5's TWN-5-5) a message the opening
    brings over the screen (the Mana Vortex's, GENRLTXT 580, a moment after the screen shows) is
    recorded in `obs` (`messages`, `order`: pass_dialogs) and its OK clicked."""
    x, y, z = [*entrance, 0][:3]
    colour = mem.current_player()
    town = mem.town_at(x, y, z)
    if town is None or town["owner"] != colour:
        raise ValueError(f"`town = {entrance}`: no town of the current player's there")
    select_town(game, mem, town["index"])
    towns = mem.town_list(colour)
    lx, ly, step, rows = TOWN_LIST
    row = towns.index(town["index"])
    game.click(lx, ly + step * (min(row, rows - 1) if len(towns) > rows else row), 1.0)
    game.move(*PARK)
    wait_for(lambda: screen_kind(mem) in ("town", "message"), lambda: f"`town = {entrance}`: "
             f"its screen did not open ({screen_kind(mem)})", 5.0)
    quiet_screen(game)  # the message comes a moment after the screen shows (observed)
    if screen_kind(mem) == "message":
        pass_dialogs(game, mem, obs if obs is not None else {"messages": [], "questions": []},
                     "no", None)
        wait_for(lambda: screen_kind(mem) == "town", lambda: f"`town = {entrance}`: its screen "
                 f"did not open after the message ({screen_kind(mem)})", 5.0)
    quiet_screen(game)


def kingdom_step(game, mem, actions):
    """E09 T64 (batch TWN-7's TWN-7-9): a step `screen = "kingdom"` (no hero): the Kingdom
    Overview opened by the adventure dialog's item 3, the step's `actions` played there
    (run_actions: `click = ["towns"]` its towns page, `["garrison:<x>,<y>:<slot>"]` and
    `["visitor:<x>,<y>:<slot>"]` a town's stack, its creature dialog), a creature dialog left open
    closed by its OK, the overview by its close."""
    if screen_kind(mem) != "map":
        raise RuntimeError(f"`screen = \"kingdom\"`: the map does not show ({screen_kind(mem)})")
    game.click(*item_centre(mem, KINGDOM_BUTTON), 1.0)
    game.move(*PARK)
    wait_for(lambda: screen_kind(mem) == "kingdom",
             lambda: f"the Kingdom Overview did not open ({screen_kind(mem)})", 5.0)
    quiet_screen(game)
    done = run_actions(game, mem, None, actions)
    close_left(game, mem, None)
    close_screen(game, mem, "kingdom", {"": None})
    game.wait("adventure", 10)
    return {"kingdom": True, "actions": done, "screens": ["kingdom"], "messages": [],
            "message_pictures": []}


def town_step(game, mem, entrance, actions):
    """E09 T34 (batch TWN-4): a step `town = [x, y]` (no hero): the current player's town opened
    from the town list (open_town_screen), the step's `actions` played on its screen
    (run_actions), what they left open closed (CLOSE_AFTER), the town screen closed."""
    opened = {"messages": [], "questions": []}
    open_town_screen(game, mem, entrance, opened)
    done = run_actions(game, mem, None, actions)
    close_left(game, mem, None)
    closed = close_town_screen(game, mem)
    if closed == "open" and not mem.scenario_end()[0]:
        raise RuntimeError("the town screen does not close")
    # E10 T11 (batch GAM-2): a box after the close recorded, or the scenario's end noted
    # (`ended`), instead of the map.
    map_or_end(game, mem, opened)
    return {"town": entrance, "actions": done, "town_screen": True, "town_screen_closed": closed,
            "screens": ["town"], "messages": opened["messages"], "message_pictures": [],
            "message_gains": opened.get("message_gains", []), "order": opened.get("order", []),
            **({"ended": opened["ended"]} if "ended" in opened else {})}


# E09 T34: what a town screen's actions may leave open, closed in this order before the town
# screen (a building's dialog by its Cancel, the hall by its close: nothing built; the guild
# window, then the tavern dialog: nothing hired); since E09 T54 the trade window by its OK, the
# boat dialog by its Cancel and the University's purchase box by its cancel, then its dialog.
# E09 T75: the town list (the Castle Gate's) by its cancel, first (nobody travels).
CLOSE_AFTER = (("gate", "cancel"), ("creature", "ok"), ("guild", "close"), ("thieves", "close"),
               ("tavern", "close"),
               ("build", "cancel"), ("hall", "close"),
               ("hire", "close"), ("market", "close"), ("boat", "cancel"),
               ("university_buy", "cancel"), ("university", "close"))


def close_left(game, mem, index):
    for left, item in CLOSE_AFTER:
        if screen_kind(mem) == left:
            click_item(game, mem, item, {"": index})


def hall_text(obs, what, mem):
    """E09 T14b (batch TWN-2), read live: `hall:slot:<id>` the look of the hall's slot showing
    building <id> (`built`, `buildable`, `not now`, `never`, `bar <frame>`; `no slot`, `no hall`);
    `build:button` the building's dialog's Build (`enabled (state 0x6)`, `greyed (state 0x26)`);
    `build:text` its requirements' text as the record it was written from and the building ids
    it names (`GENRLTXT:53, names 38`; h3lod.building_names of the town the step's hero visits:
    the names stay out of the record), `no dialog` without one."""
    if what.startswith("hall:"):
        if screen_kind(mem) != "hall":
            return "no hall"
        slot = hall_slot(mem, int(what.split(":")[2]))
        if slot is None:
            return "no slot"
        frame = next(i["frame"] for i in mem.dialog_items() if i["id"] == HALL_BAR + slot)
        return HALL_LOOKS[frame] if 0 <= frame < len(HALL_LOOKS) else f"bar {frame}"
    if screen_kind(mem) != "build":
        return "no dialog"
    items = {i["id"]: i for i in mem.dialog_items()}
    if what == "build:button":
        state = items[SCREEN_ITEMS["build"]["build"]]["state"]
        return f"{'greyed' if state & BUILD_GREYED else 'enabled'} (state {state:#x})"
    text = items[BUILD_TEXT]["text"] or ""
    record = h3lod.identify(text) or "?"
    hero = obs["before"]["hero"]["index"]
    town = next((t for t in mem.towns() if t["visiting_hero"] == hero), None)
    names = {} if town is None else h3lod.building_names(town["faction"])
    named = [part.strip() for line in text.split("\n")[1:] for part in line.split(",")]
    ids = sorted(b for b, n in names.items() if n in named)
    unknown = [n for n in named if n and n not in names.values()]
    return record + (f", names {', '.join(map(str, ids))}" if ids else "") + (
        f", {len(unknown)} names not known" if unknown else "")


def pass_dialogs(game, mem, obs, answer, heroes, level_up="left"):
    """After a click: answers each question that shows (`answer`) and clicks each message's OK,
    keeping their records in `obs`; since E08 T129b passes each level-up dialog as `level_up`
    says (pass_level_up) and notes every dialog in `order`."""
    while (kind := screen_kind(mem)) in ("message", "level_up"):
        if kind == "level_up":
            pass_level_up(game, mem, obs, level_up)
        elif (asked := question_record(mem)) is not None:
            shown = pictures_text(mem)  # E09 T64: the question's pictures (an upgrade's price)
            answer_question(game, mem, answer, heroes)
            obs["questions"].append({"record": asked, "kind": "other", "answer": answer,
                                     "pictures": shown})
            obs.setdefault("order", []).append(f"question {asked} ({answer})")
        else:
            obs["messages"].append(message_record(mem))
            obs.setdefault("order", []).append(f"message {obs['messages'][-1]}")
            note_gains(mem, obs)  # E09 T64
            click_item(game, mem, "ok", heroes)


def pass_level_up(game, mem, obs, choice="left"):
    """E08 T129b (batch E14's E14-17: a level reached by a sacrifice, its dialog over the
    Altar's): a level-up dialog an action brought, recorded as a walk's (level_up_record) with
    the dialog under it (`under`: its kind by h3mem.dialog_under, the level-up's +0xC; the screen
    dumped as `level-up-<hero>-<level>.xwd` beside the batch's output), its offer taken as
    `choice` says (side_of: the dialog's OK waits for one of two), then its OK (the item 30722
    of the level-up dialog itself: the Altar's Done looks the same)."""
    shown = mem.level_up_dialog()
    record = level_up_record(mem, shown)
    under = mem.dialog_under()
    record["under"] = SCREEN_KINDS.get(under, f"{under:#x}") if under else "none"
    game.dump(game.out / f"level-up-{record['hero']}-{record['level']}.xwd")
    waiting = find_button(game, "ok_disabled")
    if waiting:
        side = side_of(choice, shown)
        dx, dy = LEVEL_UP_CHOICES[side]
        game.click(waiting[0][0] + dx, waiting[0][1] + dy, 0.5)
        game.move(*PARK)
        record["taken"] = f"{side} ({offer_text(shown[side])})"
    else:
        record["taken"] = offer_text(shown["left"])
    obs.setdefault("level_up_dialogs", []).append(record)
    obs.setdefault("order", []).append(f"level-up ({record['hero']}, level {record['level']}) "
                                       f"over the {record['under']} dialog")
    wait_for(lambda: not find_button(game, "ok_disabled"), "the level-up's OK enabled", 5)
    game.click(*item_centre(mem, LEVEL_UP_OK), 0.5)
    game.move(*PARK)
    wait_for(lambda: screen_kind(mem) != "level_up", "the level-up dialog closed", 5)
    quiet_screen(game)


def close_screen(game, mem, kind, heroes):
    """Closes a hero screen, exchange or army dialog an action left open (its close or OK; since
    E08 T79a a boat dialog by its cancel: nothing built; since E08 T129b the Altar's dialog by
    Done, every artifact taken returned, and the Hill Fort's by OK)."""
    if screen_kind(mem) == kind:
        click_item(game, mem, {"army": "ok", "garrison": "ok", "boat": "cancel", "altar": "done",
                               "hill_fort": "ok"}.get(kind, "close"), heroes)


def close_town_screen(game, mem):
    """E09 T3b (batch TWN-1): closes the town screen: a click on its exit button (item 30720),
    then, while the same dialog stays on top, the key TOWN_SCREEN_KEY. Returns how it closed:
    `click`, `key` or `open` (neither did)."""
    shown = (mem.dialog() or {}).get("at")
    game.click(*item_centre(mem, SCREEN_ITEMS["town"]["close"]), 1.0)
    game.move(*PARK)
    if (mem.dialog() or {}).get("at") != shown:
        return "click"
    game.key(TOWN_SCREEN_KEY, 1.0)
    return "key" if (mem.dialog() or {}).get("at") != shown else "open"


def unknown_vtable(mem):
    """E09 T3b: the topmost dialog's vtable in hex when SCREEN_KINDS does not know it, else None."""
    shown = mem.dialog()
    return f"{shown['vtable']:#x}" if shown and shown["vtable"] not in SCREEN_KINDS else None


def hero_screen(game, mem, name, actions):
    """A step's `screen = "hero"` (E08 T47a): the hero's screen opened (a click on it on the map),
    the actions played, the screen closed (if an action did not) and the map back."""
    index = open_hero_screen(game, mem, name)["index"]
    wait_for(lambda: screen_kind(mem) == "hero", f"{name}'s hero screen")
    done = run_actions(game, mem, index, actions)
    close_screen(game, mem, "hero", {"": index})
    game.wait("adventure", 10)
    return {"hero": name, "index": index, "actions": done}


# -- a batch ---------------------------------------------------------------------------------
COLOURS = ("red", "blue", "tan", "green", "orange", "purple", "teal", "pink")
LEVELS = ("none", "basic", "advanced", "expert")


def snapshot(mem, index):
    """What a step's record may read before and after it: the hero by index and every player's
    resources by colour; since E09 T34 (a `town` step: no hero) `index` may be None (no hero,
    the players with heroes or towns)."""
    hero = None if index is None else mem.hero(index)
    players = {COLOURS[c]: mem.player(c)["resources"] for c in range(8) if mem.player(c)["heroes"]
               or (hero and c == hero["owner"]) or (hero is None and mem.town_list(c))}
    return {"hero": hero, "resources": players}


def army_text(mem, army):
    return ", ".join(f"{count} {mem.creature_name(creature, count)}" for creature, count in army
                     if count) or "none"


def slot_text(mem, creature, count):
    """E09 T3b: an army slot as memory holds it: `5 Pikemen`, `empty` (creature -1, count 0), a
    count without a creature `5 (no creature)`."""
    if creature < 0:
        return f"{count} (no creature)" if count else "empty"
    return f"{count} {mem.creature_name(creature, count)}"


def slots_text(mem, slots):
    """E09 T3b: an army's slots that hold something (`slot 0: 12 Goblins, slot 2: 5 Wolf
    Riders`), `empty` for none."""
    return ", ".join(f"slot {k}: {slot_text(mem, t, c)}" for k, (t, c) in enumerate(slots)
                     if t >= 0 or c) or "empty"


def hero_value(mem, hero, field):
    """A hero's detail (`hero:<field>`): experience, level, primary (attack/defense/power/
    knowledge), army, skill:<name> (none, basic, advanced, expert), on_map (yes/no), tile; since
    E08 T32b1 skills (`Leadership expert, Wisdom basic` in the hero's order, `none`), seed,
    wisdom_offer, school_offer (hero +0x8F, +0x90, +0x3F), artifacts (worn: `Ballista (war
    machine 1), …` in slot order, `none`) and backpack (in its order, `none`); since E08 T32b2
    equipment (the worn artifacts but the war machines and the spell book); since E09 T3b
    slot:<n> (one army slot)."""
    if field == "experience":
        return str(hero["experience"])
    if field == "level":
        return str(hero["hero_level"])
    if field == "primary":
        return "/".join(map(str, hero["primary"]))
    if field == "army":
        return army_text(mem, hero["army"])
    if field.startswith("skill:"):
        name = field.split(":", 1)[1]
        if name not in h3mem.SKILLS:
            raise ValueError(f"unknown secondary skill `{name}`")
        return LEVELS[hero["skills"].get(name, 0)]
    if field == "on_map":
        return {True: "yes", False: "no"}[hero["owner"] >= 0]
    if field == "tile":
        return ",".join(map(str, hero["tile"]))
    if field == "travel":
        # E09 T75 (batch TWN-8a): where a hero stands and what it can still spend: its tile
        # with the level, its points (+0x4D), the day's maximum (+0x49), its spell points (+0x18).
        return (f"tile {','.join(map(str, hero['tile']))}; points {hero['points']}, the day's "
                f"maximum {hero['day_points']}; spell points {hero['spell_points']}")
    # E08 T32b1 (batch E4).
    if field == "skills":
        return ", ".join(f"{name} {LEVELS[level]}" for name, level in hero["skill_order"]) \
            or "none"
    if field in ("seed", "wisdom_offer", "school_offer"):
        return str(hero[field])
    if field == "artifacts":
        return ", ".join(f"{mem.artifact_name(a)} ({slot})" for slot, a in hero["worn"].items()) \
            or "none"
    if field == "backpack":
        return ", ".join(mem.artifact_name(a) for a in hero["backpack"]) or "none"
    # E08 T120 (batch E13's E13-7): the backpack in its order with each artifact's class.
    if field == "backpack:classes":
        return ", ".join(f"{mem.artifact_name(a)} ({mem.artifact_class(a)})"
                         for a in hero["backpack"]) or "none"
    if field == "artifacts:classes":
        return ", ".join(f"{mem.artifact_name(a)} ({slot}; {mem.artifact_class(a)})"
                         for slot, a in hero["worn"].items()
                         if not slot.startswith("war machine") and slot != "spell book") or "none"
    # E08 T32b2: the worn artifacts but the war machines and the spell book (every hero wears a
    # Catapult): what a starting bonus can give.
    if field == "equipment":
        return ", ".join(f"{mem.artifact_name(a)} ({slot})" for slot, a in hero["worn"].items()
                         if not slot.startswith("war machine") and slot != "spell book") or "none"
    # E08 T37a (batch E5): the points left (hero +0x4D) and the day's points (+0x49, the movement
    # bar's length), read without a walk: at a turn start, the points the turn start set.
    if field in ("points", "day_points"):
        return str(hero[field])
    # E08 T47a (batch E6): the army slot by slot, as memory holds it (`0: 10 Pikemen, 4: -25536
    # Peasants`; a count without a creature `2: -25536 (no creature)`), the worn artifacts by
    # position number (`9: Wizard's Well, 16: Catapult`), the flags (+0x48: `2 (loose, tactics
    # formation on)`) and the learned spells (+0x3EA, in the spells' order).
    if field == "slots":
        return ", ".join(f"{k}: {c} " + (mem.creature_name(t, c) if t >= 0 else "(no creature)")
                         for k, (t, c) in enumerate(hero["slots"]) if t >= 0 or c) or "none"
    # E09 T3b (batch TWN-1): one army slot (`slot:<n>`, 0 to 6: `4 Swordsmen`, `empty`).
    if m := re.match(r"slot:([0-6])$", field):
        return slot_text(mem, *hero["slots"][int(m.group(1))])
    if field == "positions":
        return ", ".join(f"{p}: {mem.artifact_name(a)}" for p, a in hero["positions"].items()) \
            or "none"
    if field == "flags":
        flags = hero["flags"]
        return (f"{flags} ({'tight' if flags & 1 else 'loose'}, tactics formation "
                f"{'on' if flags & 2 else 'off'})")
    if field == "spells":
        return ", ".join(mem.spell_name(s) for s in hero["spells"]) or "none"
    # E08 T57 (batch E7): the spell points (+0x18), the morale and luck bonuses until the next
    # battle's end (+0x11A, +0x11B, signed), the status flags (+0x105, hex: bit 21 0x200000 a
    # Warrior's Tomb's penalty taken, bit 12 0x1000 a looted Pyramid's) and the backpack's count
    # (+0x3D4).
    if field in ("spell_points", "morale_bonus", "luck_bonus", "backpack_count"):
        return str(hero[field])
    if field == "backpack_last":
        # E08 T129a (batch E14's E14-4): the backpack's last entry (where a 65th would go).
        return mem.artifact_name(hero["backpack"][-1]) if hero["backpack"] else "none"
    if field == "status":
        return f"{hero['status']:#x}"
    # E08 T110 (batch E12b): one bit of the status (`bit:<n>`: set, clear) and a u32 of the
    # record read live (`word:<offset>`, hex: the School of War bits +0x7B).
    if m := re.match(r"bit:(\d+)$", field):
        return "set" if hero["status"] >> int(m.group(1)) & 1 else "clear"
    # E08 T139a (batch E15): the facing (+0x47), the day's Dimension Doors (+0x10D), Fly's and
    # Water Walk's levels today (+0x112, +0x116: -1 not cast), and a signed byte of the record
    # read live (`byte:<offset>`).
    if field in ("facing", "doors", "fly", "water_walk"):
        return str(hero[field])
    if field == "name":
        return f"{hero['name']} (type {hero['index']})"
    if field == "scrolls":
        return ", ".join(f"{slot}: {mem.spell_name(spell)}"
                         for slot, spell in hero["scrolls"].items()) or "none"
    if m := re.match(r"byte:(0x[0-9a-fA-F]+|\d+)$", field):
        offset = int(m.group(1), 0)
        got = mem.read(mem.game() + h3mem.HEROES + h3mem.HERO_SIZE * hero["index"] + offset, 1)[0]
        return str(got - 256 if got > 127 else got)
    if m := re.match(r"word:(0x[0-9a-fA-F]+|\d+)$", field):
        offset = int(m.group(1), 0)
        address = mem.game() + h3mem.HEROES + h3mem.HERO_SIZE * hero["index"] + offset
        return f"{mem.u32(address):#010x}"
    # E08 T100a (batch E11a): whether the hero is in a boat (status bit 18, h3mem.IN_BOAT).
    if field == "in_boat":
        return "yes" if hero["status"] & h3mem.IN_BOAT else "no"
    # E08 T100b (batch E11b): the recipe's place the hero stands on (place_name: `W2`, else the
    # tile) and its tile as a table's cell (`x,y`; tile_name).
    if field == "place":
        return place_name(hero["tile"])
    if field == "at":
        return tile_name(hero["tile"])
    # E09 T34 (batch TWN-4): the class (+0x30, its name from the game's table), whether it is a
    # returning offer (status bit 17), the owner (`red`, `none`), and an offer's summary (`offer`:
    # name and class, army, points left of the day's, spell points, the artifacts' count worn
    # but the war machines and the spell book and in the backpack, returning).
    if field == "class":
        return f"{mem.class_name(hero['class'])} ({hero['class']})"
    if field == "returning":
        return "yes" if hero["status"] & h3mem.RETURNING_BIT else "no"
    if field == "owner":
        return COLOURS[hero["owner"]] if 0 <= hero["owner"] < 8 else "none"
    if field == "offer":
        worn = sum(1 for slot in hero["worn"]
                   if not slot.startswith("war machine") and slot != "spell book")
        return (f"{hero['name']} ({mem.class_name(hero['class'])}, type {hero['index']}): "
                f"{army_text(mem, hero['army'])}; points {hero['points']} of "
                f"{hero['day_points']}; spell points {hero['spell_points']}; artifacts worn "
                f"{worn}, backpack {len(hero['backpack'])}"
                + ("; returning" if hero["status"] & h3mem.RETURNING_BIT else ""))
    # E09 T64 (batch TWN-7; survey E09-hero-buildings.md §2.2): the towns the hero holds the mark
    # of (+0x121, bitset<48> by the town's index +0x0), each with its entrance (`town 0 (7, 7),
    # town 3 (20, 61, 1)`; `town 5 (no such town)`; `none`).
    if field == "visited_towns":
        return visited_text(mem, hero["visited_towns"])
    raise ValueError(f"unknown hero detail `{field}`")


CREATURE_DIALOG_STACK, CREATURE_DIALOG_UPGRADE = 0x60, 0x90  # creature_dialog_create 0x5F3B50


def creature_dialog_text(mem, at):
    """E09 T64: the creature dialog at `at`: its stack (+0x60 the creature, +0x64 the count) and
    the upgrade it offers (+0x90, with the u8 +0x94 1: the button made; observed under Wine, 2
    Angels in a Castle with the upgraded dwelling 7: 13 and 1), `none` without one."""
    creature, count = struct.unpack("<2i", mem.read(at + CREATURE_DIALOG_STACK, 8))
    upgrade, button = struct.unpack("<iB", mem.read(at + CREATURE_DIALOG_UPGRADE, 5))
    offered = mem.creature_name(upgrade) if button == 1 and upgrade >= 0 else "none"
    return f"{count} {mem.creature_name(creature, count)}; offers {offered}"


def visited_text(mem, marks):
    """E09 T64: a hero's marks of the towns (h3mem.decode_hero's `visited_towns`) by index and the
    entrance of the town of that index (town +0x0, h3mem.towns), `none` for none."""
    if not marks:
        return "none"
    entrances = {t["number"]: t["place"] for t in mem.towns()}

    def named(index):
        if index not in entrances:
            return f"town {index} (no such town)"
        x, y, z = entrances[index]
        return f"town {index} ({x}, {y}" + (f", {z})" if z else ")")
    return ", ".join(map(named, marks))


POOL_STATES = {-1: "free", h3mem.POOL_RESERVED: "reserved", h3mem.POOL_PRISONER: "a prisoner's"}


def pool_state_text(state):
    """E09 T34: a hero type's pool state (game +0x4DF18): `free`, `reserved`, `red`, …"""
    if 0 <= state < 8:
        return COLOURS[state]
    return POOL_STATES.get(state, f"{state:#x}")


def tavern_value(mem, what, obs):
    """E09 T34 (batch TWN-4; survey E09-tavern.md §2 to §6): `offers:<colour>` the player's two
    offers (player +0x28, +0x2C: `slot 0: Christian (Knight), slot 1: Kalt (Planeswalker)`,
    `empty`); `offer:<colour>:<slot>[:<detail>]` the hero record in that slot (hero_value: the
    default `offer`); `pool:<name>` a hero's type's pool state, `pool` the states' counts; the
    tavern dialog showing (`tavern`: the shown offers, the selected slot, Recruit;
    `tavern:recruit`); the Thieves' Guild (`guild`, `guild:rows`, `guild:parts`: the window
    showing, else the step's last one, a Den's); `hovered` an action's `hover` record. None when
    `what` is none of these."""
    if m := re.match(r"offers:([a-z]+)$", what):
        offers = mem.player(COLOURS.index(m.group(1)))["offers"]
        return ", ".join(f"slot {k}: " + ("empty" if t < 0 else
                                         f"{mem.hero(t)['name']} "
                                         f"({mem.class_name(mem.hero(t)['class'])})")
                         for k, t in enumerate(offers))
    if m := re.match(r"offer:([a-z]+):([01])(?::(.+))?$", what):
        t = mem.player(COLOURS.index(m.group(1)))["offers"][int(m.group(2))]
        if t >= 0 and m.group(3) == "pool":
            # E10 T5a (batch GAM-1b's GAM-1-3): the offered type's pool state (a defeated
            # player's offers freed, survey E10-teams.md §3 step 8).
            return pool_state_text(mem.pool()[t])
        return "empty" if t < 0 else hero_value(mem, mem.hero(t), m.group(3) or "offer")
    if m := re.match(r"heroes:(" + "|".join(COLOURS) + r")$", what):
        # The player's heroes on the map (player +0x1, the list: a garrison hero is off it).
        heroes = mem.player(COLOURS.index(m.group(1)))["heroes"]
        return f"{len(heroes)}: " + ", ".join(mem.hero(h)["name"] for h in heroes) \
            if heroes else "0"
    if what.startswith("pool:"):
        return pool_state_text(mem.pool()[any_hero_named(mem, what[5:])["index"]])
    if what == "pool":
        counts = {}
        for state in mem.pool():
            counts[pool_state_text(state)] = counts.get(pool_state_text(state), 0) + 1
        return ", ".join(f"{k} {v}" for k, v in sorted(counts.items()))
    if what in ("tavern", "tavern:recruit"):
        state = tavern_state(mem)
        if state is None:
            return "no tavern"
        if what == "tavern:recruit":
            return recruit_text(state["recruit"])
        return (f"offers shown {', '.join(map(str, state['shown'])) or 'none'}; selected "
                f"{state['selected']} (framed {', '.join(map(str, state['framed'])) or 'none'}); "
                f"Recruit {recruit_text(state['recruit'])}")
    if what in ("guild", "guild:rows", "guild:parts"):
        state = guild_state(mem)
        if state is None and obs.get("guilds"):
            state = obs["guilds"][-1]
        return guild_text(mem, state, what.partition(":")[2] or "all")
    if what == "hovered":
        return obs.get("hovered", "none")
    return None


def pool_experience(mem):
    """The experience of the heroes off the map (E3-7: the start's draws): their number, the
    lowest and the highest, and how many hold each of these."""
    found = [h["experience"] for h in mem.all_heroes() if h["owner"] < 0]
    if not found:
        return "none"
    low, high = min(found), max(found)
    return (f"{len(found)} heroes: {low} to {high}; {found.count(low)} at {low}, "
            f"{found.count(high)} at {high}")


def stacks_text(mem, stacks, side=None):
    """A battle's stacks by side (`attacker 20 Archangels | defender 3 Pikemen, 2 Halberdiers`),
    or one side's."""
    sides = [side] if side is not None else [0, 1]
    parts = []
    for s in sides:
        text = army_text(mem, [(c, n) for sd, c, n, _ in stacks if sd == s])
        parts.append(text if side is not None else f"{SIDES[s]} {text}")
    return " | ".join(parts)


def signed(bits, width):
    return bits - (1 << width) * (bits >> (width - 1) & 1)


def held_artifact(tile):
    """The artifact a Treasure Chest, Corpse, Wagon or Warrior's Tomb holds by its word (E08 T57;
    visit_treasure_chest 0x4A6520, visit_corpse 0x4A5480, visit_wagon 0x4A69B0,
    visit_warriors_tomb 0x4A7C30), None for none or another class. Since E08 T68b a Sea Chest's
    (82: the kind in bits 0-2 2, the artifact in bits 3-12; visit_sea_chest 0x4A5030) and a
    Shipwreck Survivor's (86: the word; 0x4A52A0), survey E08-sea.md §8.3, §8.4."""
    kind, word = tile["class"], tile["word"]
    if kind == 101 and word >> 10 & 1:
        return word & 0x3FF
    if kind == 22 and word >> 16 & 1:
        return word >> 6 & 0x3FF
    if kind == 105 and word >> 13 & 3 == 3:
        return word >> 15 & 0x3FF
    if kind == 108 and word & 1:
        return word >> 13 & 0x3FF
    if kind == 82 and word & 7 == 2:
        return word >> 3 & 0x3FF
    if kind == 86:
        return word & 0x3FF
    return None


# A Flotsam's gains by its word (E08 T68a; survey E08-sea.md §8.2: the visit's switch 0x4A2470).
FLOTSAM = {0: "nothing", 1: "5 wood", 2: "5 wood, 200 gold", 3: "10 wood, 500 gold"}


def boat_text(mem, boat):
    """A boat's record (E08 T68a; structs.toml "boat"): `tile 20,4,0; in use 1; type 0; facing 2;
    owner red; captain E8-1; aboard 1` (the owner `none` for -1, the captain by its hero's name
    among the 156, `none` for -1)."""
    captain, colour = boat["hero"], boat["colour"]
    return (f"tile {','.join(map(str, boat['tile']))}; in use {boat['used']}; type {boat['type']}; "
            f"facing {boat['facing']}; owner {COLOURS[colour] if 0 <= colour < 8 else 'none'}; "
            f"captain {mem.hero(captain)['name'] if 0 <= captain < h3mem.HERO_COUNT else 'none'}"
            f"; aboard {boat['aboard']}")


# E08 T139a (batch E15c): the recipe's boats by name (`boats = { B1 = [38, 55, 1], … }`), each the
# index of the record in use on its tile at the game's start (name_boats). The records keep their
# order, so a boat summoned elsewhere or sunk (in use 0) keeps its name; a load keeps the names
# (the save's records in their order: load_game compares them with the save's).
BOAT_NAMES = {}
BOAT_PARTS = ("tile", "in_use", "type", "facing", "owner", "captain", "aboard")


def name_boats(recipe, mem):
    """Names the recipe's boats (BOAT_NAMES) by the record in use on each tile: one, or the
    batch stops."""
    BOAT_NAMES.clear()
    boats = mem.boats()
    for name, tile in recipe.get("boats", {}).items():
        tile = [*tile, 0][:3]
        found = [b["index"] for b in boats if b["used"] and b["tile"] == tile]
        if len(found) != 1:
            raise RuntimeError(f"the recipe's boat {name}: {len(found)} boats in use on "
                               f"{tile_name(tile)}, not one")
        BOAT_NAMES[name] = found[0]


def boat_named(mem, boat):
    """A record with its name (`B1: tile 38,55,1; …`; an unnamed one by its index, `#3: …`)."""
    names = {index: name for name, index in BOAT_NAMES.items()}
    return f"{names.get(boat['index'], '#' + str(boat['index']))}: {boat_text(mem, boat)}"


def boat_part(mem, boat, part):
    """One field of a boat's record (`boat:<name>:<part>`, BOAT_PARTS): a table's cell."""
    if part not in BOAT_PARTS:
        raise ValueError(f"`boat:…:{part}`: one of {', '.join(BOAT_PARTS)}")
    captain, colour = boat["hero"], boat["colour"]
    return {"tile": tile_name(boat["tile"]), "in_use": str(boat["used"]),
            "type": str(boat["type"]), "facing": str(boat["facing"]),
            "owner": COLOURS[colour] if 0 <= colour < 8 else "none",
            "captain": (mem.hero(captain)["name"] if 0 <= captain < h3mem.HERO_COUNT
                        else "none"),
            "aboard": str(boat["aboard"])}[part]


def boat_value(mem, hero, what):
    """`boat` (the boat in use whose captain is the step's hero, the one aboard first, else the
    last: E08 T68a), `boat[<hero>]` the same for a hero named, `boat:x,y[,z]` the boat in use
    whose record stands on the tile, `boats:used` how many are in use; `none` for no boat. Since
    E08 T68b `boat_record:x,y[,z]` every record on the tile, in use or not (batch E8b's E8-11 and
    E8-12: a beaten hero's boat freed), ` | ` between them. Since E08 T139a (batch E15c) the
    recipe's boats by name (BOAT_NAMES): `boat:<name>` its record in use or not, `boat:<name>:
    <part>` one field (BOAT_PARTS), `boats` every record with its name (an unnamed one `#<index>`),
    `boats:beside` those in use on the step's hero's tile and its eight neighbours."""
    boats = mem.boats()
    if what == "boats:used":
        return str(sum(1 for b in boats if b["used"]))
    if what == "boats":
        return " | ".join(boat_named(mem, b) for b in boats) or "none"
    if what == "boats:beside":
        if hero is None:
            raise ValueError("`boats:beside` reads the step's hero: a step without one has none")
        x, y, z = hero["tile"]
        return " | ".join(boat_named(mem, b) for b in boats if b["used"] and b["tile"][2] == z
                          and max(abs(b["tile"][0] - x), abs(b["tile"][1] - y)) <= 1) or "none"
    if m := re.match(r"boat:([A-Za-z]\w*)(?::(\w+))?$", what):
        if m.group(1) not in BOAT_NAMES:
            raise ValueError(f"`{what}`: no boat {m.group(1)} in the recipe's `boats`")
        found = [b for b in boats if b["index"] == BOAT_NAMES[m.group(1)]]
        if not found:
            return "none"
        return boat_text(mem, found[0]) if m.group(2) is None else boat_part(mem, found[0],
                                                                             m.group(2))
    if m := re.match(r"boat_record:(\d+),(\d+)(?:,(\d))?$", what):
        tile = [int(m.group(1)), int(m.group(2)), int(m.group(3) or 0)]
        return " | ".join(boat_text(mem, b) for b in boats if b["tile"] == tile) or "none"
    if m := re.match(r"boat:(\d+),(\d+)(?:,(\d))?$", what):
        tile = [int(m.group(1)), int(m.group(2)), int(m.group(3) or 0)]
        found = [b for b in boats if b["used"] and b["tile"] == tile]
    else:
        found = sorted((b for b in boats if b["used"] and b["hero"] == hero["index"]),
                       key=lambda b: b["aboard"])
    return boat_text(mem, found[-1]) if found else "none"


def drawn_text(mem, hero):
    """How the view draws the hero (E08 T68a, batch E8a-water's E8-5), by h3mem.map_heroes' rule
    read from the hero's record (the original lifts its selected hero off its tile at a turn's
    start, so the tile shows no hero then): `in a boat (type t, flag c)` when its status has bit
    18 and a boat in use names it aboard, `in a boat (no boat record)` for the bit alone, else
    `on foot`."""
    if not hero["status"] & h3mem.IN_BOAT:
        return "on foot"
    found = [b for b in mem.boats() if b["used"] and b["hero"] == hero["index"] and b["aboard"]]
    if not found:
        return "in a boat (no boat record)"
    return f"in a boat (type {found[0]['type']}, flag {found[0]['colour']})"


def colour_name(colour):
    return COLOURS[colour] if 0 <= colour < len(COLOURS) else "none"


def mine_text(mem, x, y, z=0):
    """A mine's or Lighthouse's record by its entrance (E08 T79a, batch E9a; h3mem.mines):
    `record 3; owner red; resource crystal; abandoned 0; guards 0: 150 Troglodytes` (a
    Lighthouse's resource `Lighthouse (100)`; the guards slot by slot, `none`); `none` without a
    record there."""
    found = [m for m in mem.mines() if m["entrance"] == [x, y, z]]
    if not found:
        return "none"
    mine = found[0]
    kind = mine["resource"]
    resource = ("Lighthouse (100)" if kind == h3mem.LIGHTHOUSE else h3mem.RESOURCES[kind]
                if 0 <= kind < len(h3mem.RESOURCES) else str(kind))
    guards = ", ".join(f"{k}: {c} " + (mem.creature_name(t, c) if t >= 0 else "(no creature)")
                       for k, (t, c) in enumerate(mine["guards"]) if t >= 0 or c) or "none"
    return (f"record {mine['index']}; owner {colour_name(mine['owner'])}; resource {resource}; "
            f"abandoned {mine['abandoned']}; guards {guards}")


def bonus_word_text(mem, kind, x, y, z=0):
    """E08 T110 (batch E12b): a Fountain of Fortune's tile word, `value +2; team bits none (word
    0x00004000)` (its bits 13 to 16 signed, survey E08-garrisons-bonuses §10.6; the team bits 5 to
    12 by colour), or a Magic Spring's entrance, `full (bit 6 set; word 0x00000040)`; ` (under
    <hero>)` when a hero stands there (the word under it)."""
    tile = mem.tile_word(x, y, z)
    word = tile["under_word"] if "hero" in tile else tile["word"]
    under = f" (under {mem.hero(tile['hero'])['name']})" if "hero" in tile else ""
    if kind == "spring":
        return (f"{'full (bit 6 set' if word >> 6 & 1 else 'emptied (bit 6 clear'}; word "
                f"{word:#010x}){under}")
    value = word >> 13 & 0xF
    value -= 16 * (value > 7)
    teams = ", ".join(COLOURS[k] for k in range(8) if word >> (5 + k) & 1) or "none"
    return f"value {value:+d}; team bits {teams} (word {word:#010x}){under}"


def garrison_at(mem, x, y, z=0):
    """E08 T110 (batch E12a): the garrison's record whose entrance is (x, y, z) (h3mem.garrisons),
    None for none."""
    return next((g for g in mem.garrisons() if g["entrance"] == [x, y, z]), None)


def army_slots_text(mem, slots):
    """An army's slots as a bar shows them, slot by slot (`0: 2 Pikemen, 1: 10 Archangels`; a
    count without a creature `2: 5 (no creature)`), `empty` for none (E08 T110)."""
    return ", ".join(f"{k}: {c} " + (mem.creature_name(t, c) if t >= 0 else "(no creature)")
                     for k, (t, c) in enumerate(slots) if t >= 0 or c) or "empty"


def garrison_text(mem, x, y, z=0, part=None):
    """A garrison's record by its entrance (E08 T110, batch E12a; h3mem.garrisons, game +0x4E3AC):
    `record 2; owner red; stacks 0: 5 Pikemen; removable 0; entrance 29,6` (`stacks empty`);
    `garrison:x,y[,level]:owner|stacks|removable|entrance|index` one field of it; `none` without
    a record there."""
    found = garrison_at(mem, x, y, z)
    if found is None:
        return "none"
    fields = {"index": str(found["index"]), "owner": colour_name(found["owner"]),
              "stacks": army_slots_text(mem, found["army"]),
              "removable": str(found["removable"]), "entrance": tile_name(found["entrance"])}
    if part:
        return fields[part]
    return (f"record {fields['index']}; owner {fields['owner']}; stacks {fields['stacks']}; "
            f"removable {fields['removable']}; entrance {fields['entrance']}")


def bank_at(mem, x, y, z=0):
    """E08 T120 (batch E13): the creature bank whose entrance is (x, y, z): its record
    (h3mem.bank) by the entrance's word (bits 13-24 the index), with the word, the class and the
    hero standing there (the word under it, h3mem.tile_word); None for no bank's entrance."""
    tile = mem.tile_word(x, y, z)
    kind, word, hero = tile["class"], tile["word"], None
    if "hero" in tile:
        kind, word, hero = tile["under_class"], tile["under_word"], mem.hero(tile["hero"])["name"]
    if kind not in h3mem.BANK_CLASSES:
        return None
    return {**mem.bank(word >> 13 & 0xFFF), "word": word, "class": kind, "hero": hero}


def bank_text(mem, x, y, z=0, part=None):
    """A creature bank's record by its entrance (E08 T120, batch E13's E13-1; bank_at): `record
    4; guards 0: 4 Cyclopes, ...; resources 4 wood, ..., 0 gold; creature none; artifacts none;
    word 0x00008000 (visited none, looted no)`; `bank:x,y[,level]:<part>` one of `index`,
    `guards`, `resources`, `creature`, `artifacts` (`Angel Wings (relic), ...`, in the vector's
    order), `bits` (the word's visited marks by colour, bits 5-12, and the looted bit 25; the
    word in hex) or `word`; `(under <hero>)` when a hero stands on the entrance; `none` without a
    bank there."""
    found = bank_at(mem, x, y, z)
    if found is None:
        return "none"
    word = found["word"]
    visited = [COLOURS[c] for c in range(8) if word >> 5 + c & 1]
    fields = {
        "index": str(found["index"]),
        "guards": army_slots_text(mem, found["guards"]),
        "resources": ", ".join(f"{n} {k}" for k, n in zip(h3mem.RESOURCES, found["resources"])),
        "creature": (f"{found['count']} {mem.creature_name(found['creature'], found['count'])}"
                     if found["creature"] >= 0 else "none"),
        "artifacts": ", ".join(f"{mem.artifact_name(a)} ({mem.artifact_class(a)})"
                               for a in found["artifacts"]) or "none",
        "bits": (f"visited {', '.join(visited) or 'none'}, looted "
                 f"{'yes' if word & h3mem.BANK_LOOTED else 'no'} (word {word:#010x})"),
        "word": f"{word:#010x}",
    }
    under = f" (under {found['hero']})" if found["hero"] else ""
    if part:
        return fields[part] + under
    return (f"record {fields['index']}; guards {fields['guards']}; resources "
            f"{fields['resources']}; creature {fields['creature']}; artifacts "
            f"{fields['artifacts']}; {fields['bits']}{under}")


def aggression_meets(found, bounds):
    """E10 T11 (batch GAM-2c): whether a monster's tile record (h3mem.Mem.monster: its
    `aggression`, -4 to 10) lies within `bounds` = [lowest, highest], both included; no monster
    never does."""
    lowest, highest = bounds
    return found is not None and lowest <= found["aggression"] <= highest


def bank_meets(mem, tile, need):
    """E08 T120 (batch E13's draws): whether the bank whose entrance is `tile` meets `need`:
    `gold = <n>` its reward's gold, `relics_below = <n>` fewer relics among its artifacts."""
    found = bank_at(mem, *tile)
    if found is None:
        raise ValueError(f"no creature bank's entrance at {tile_name(tile)}")
    for key, want in need.items():
        if key == "gold":
            if found["resources"][6] != want:
                return False
        elif key == "relics_below":
            if sum(mem.artifact_class(a) == "relic" for a in found["artifacts"]) >= want:
                return False
        else:
            raise ValueError(f"`bank = {need}`: gold or relics_below")
    return True


def bank_pick(mem, pick):
    """E08 T120 (batch E13's E13-7, E13-10): a step's `pick = { among = [[x, y], ...], bank = {
    ... } }`: the first tile whose bank meets `bank` (bank_meets), else the first; returns the
    tile and its account (`14,21 (the first that meets gold = 1000)`)."""
    among = [list(t) for t in pick["among"]]
    for tile in among:
        if bank_meets(mem, tile, pick["bank"]):
            return tile, f"{tile_name(tile)} (the first that meets {pick['bank']})"
    return among[0], f"{tile_name(among[0])} (none meets {pick['bank']}: the first)"


def dwelling_text(mem, x, y, z=0, part=None):
    """A dwelling's record by its entrance (E08 T90, batches E10a, E10b; h3mem.dwellings, game
    +0x4E39C): `record 3; class 20.1; owner none; creatures 0: 14 Pikemen (the slots with a
    creature); guards 0: 3 Green Dragons, 1: ...` (`guards none`); `none` without a record there."""
    found = mem.dwelling_at(x, y, z)
    if found is None:
        return "none"
    creatures = ", ".join(f"{k}: {c} " + mem.creature_name(t, c)
                          for k, (t, c) in enumerate(zip(found["creatures"], found["counts"]))
                          if t >= 0) or "none"
    guards = ", ".join(f"{k}: {c} " + (mem.creature_name(t, c) if t >= 0 else "(no creature)")
                       for k, (t, c) in enumerate(found["guards"]) if t >= 0 or c) or "none"
    # E08 T90 (batch E10a): `dwelling:x,y:owner|creatures|guards` is one field of the record.
    if part:
        return {"owner": colour_name(found["owner"]), "creatures": creatures,
                "guards": guards}[part]
    return (f"record {found['index']}; class {found['class']}.{found['subclass']}; "
            f"owner {colour_name(found['owner'])}; creatures {creatures}; guards {guards}")


def teams_text(mem):
    """The players' team bytes (E08 T90; game +0x1F879, by colour): `red 0, blue 0, tan 2, ...`."""
    return ", ".join(f"{COLOURS[c]} {t}" for c, t in enumerate(mem.teams()))


def player_text(mem, colour, part=None):
    """A player's standing (E10 T5a, batch GAM-1; h3mem.player_standing): `heroes 1; towns 0; days 7;
    out 0; human 1`, or one part's number."""
    got = mem.player_standing(colour)
    if part:
        return str(got[part])
    return "; ".join(f"{k} {got[k]}" for k in ("heroes", "towns", "days", "out", "human"))


def objects_text(mem, x0, y0, x1, y1, z=0):
    """The map's objects anchored in a rectangle (E08 T90, E10-7; h3mem.objects): `12,30 class
    17 subclass 3` for each, in the map's order; `none`."""
    found = [o for o in mem.objects() if o["anchor"][2] == z
             and x0 <= o["anchor"][0] <= x1 and y0 <= o["anchor"][1] <= y1]
    return "; ".join(f"{o['anchor'][0]},{o['anchor'][1]} class {o['class']} subclass "
                     f"{o['subclass']}" for o in found) or "none"


def access_text(mem, x0, y0, x1, y1, z=0):
    """The tiles of a rectangle whose access byte has the blocked bit (0x01) and those with the
    visitable bit (0x10), E08 T90, E10-7 (h3mem.access): `blocked 12,30 13,30; visitable 13,30`."""
    blocked, visitable = [], []
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            found = mem.access(x, y, z)
            if found["blocked"]:
                blocked.append(f"{x},{y}")
            if found["visitable"]:
                visitable.append(f"{x},{y}")
    return f"blocked {' '.join(blocked) or 'none'}; visitable {' '.join(visitable) or 'none'}"


def camp_text(mem, x, y, z=0):
    """A Refugee Camp's words (E08 T90, E10-9; h3mem.camp): `tile 19,10,0; creature 14
    (Pikemen); count word 7` (the tile's subclass +0x22 and word +0x0, on the entrance)."""
    found = mem.camp(x, y, z)
    try:
        name = f" ({mem.creature_name(found['creature'], found['word'])})"
    except (OSError, IndexError, UnicodeDecodeError):
        name = ""
    return (f"tile {','.join(map(str, found['tile']))}; creature {found['creature']}{name}; "
            f"count word {found['word']}")


def hire_text(state, part=None, mem=None):
    """The hire dialog as `h3mem.recruit_dialog` read it (E08 T90): `most 3; amount 0; ally 0;
    selected 0 of 14 (counts 14, 0, 0, 0); max enabled, recruit enabled, close enabled`; `closed`
    for None; part `items` lists every item (`532:0x4/0x..`, id and state), a part from
    most, amount, ally, enabled and counts one field; since E09 T23 (batch TWN-3) `creatures`
    each creature it offers with the count it reads (`14 Halberdiers, 14 Pikemen`), the one
    selected first; since E08 T129b `creature` the one selected, `cost` its gold cost and
    `available` the count the dialog shows for it."""
    if state is None:
        return "closed"
    if part == "creatures":
        return ", ".join(slot_text(mem, t, c) for c, t in zip(state["counts"], state["types"])
                         if t >= 0) or "none"
    if part == "items":
        return ", ".join(f"{i['id']}:{i['state']:#x}" for i in state["items"])
    if part == "enabled":
        return ", ".join(f"{k} {'enabled' if v else 'disabled'}" for k, v in state["enabled"].items())
    if part == "counts":
        return ", ".join(str(c) for c, t in zip(state["counts"], state["types"]) if t >= 0)
    # E08 T129b (batch E14's War Machine Factory): the creature selected, its gold cost.
    if part == "creature":
        return mem.creature_name(state["type"], 1) if state["type"] >= 0 else "none"
    if part == "cost":
        return str(state["gold_cost"])
    if part:
        return str(state[part])
    return (f"most {state['most']}; amount {state['amount']}; ally {state['ally']}; selected "
            f"{state['index']} (counts {hire_text(state, 'counts')}); {hire_text(state, 'enabled')}")


def market_goods(mem, state, which):
    """E08 T129a: what the trade window's `given` or `wanted` names on its screen (h3mem.market):
    a resource, the hero's slot (`slot 0 (10 Pixies)`), an entry (`entry 0 (Centaurs Axe)`), a
    recipient (`blue`); `none` for -1."""
    k, screen = state[which], state["shown"]
    if k < 0:
        return "none"
    if screen == 4 and which == "given":
        creature, count = mem.hero(state["hero"])["slots"][k] if state["hero"] is not None \
            else (-1, 0)
        return f"slot {k} ({slot_text(mem, creature, count)})"
    if screen == 2 and which == "wanted":
        entry = state["artifacts"][k] if k < len(state["artifacts"]) else -1
        return f"entry {k} ({mem.artifact_name(entry) if entry >= 0 else 'empty'})"
    if screen == 3 and which == "given":
        # E09 T54 (batch TWN-6's TWN-6-3): a place by its number and the artifact drawn there.
        return f"position {k} ({market_place(mem, k)})"
    if screen == 1 and which == "wanted":
        offered = state["recipients"]
        return COLOURS[offered[k]] if k < len(offered) else f"place {k}"
    return h3mem.RESOURCES[k] if k < len(h3mem.RESOURCES) else str(k)


def market_unit(mem, state, which, amount):
    """E08 T129a: `amount` of what `given` or `wanted` names, in words (`17 gold`, `1 Pixie`,
    `1 Centaurs Axe`)."""
    k, screen = state[which], state["shown"]
    if screen == 4 and which == "given" and state["hero"] is not None:
        return slot_text(mem, mem.hero(state["hero"])["slots"][k][0], amount)
    if screen == 2 and which == "wanted":
        return f"{amount} {mem.artifact_name(state['artifacts'][k])}"
    if screen == 3 and which == "given":
        return f"{amount} {market_place(mem, k)}"  # E09 T54: the artifact drawn at the place
    return f"{amount} {h3mem.RESOURCES[k]}"


def market_place(mem, place):
    """E09 T54 (batch TWN-6): the artifact screen 3 draws at its place (the picture 84 + place,
    its frame the artifact; `empty` when not shown)."""
    item = next((i for i in mem.dialog_items() if i["id"] == h3mem.MARKET_PICTURES + place), None)
    if item is None or not item["state"] & SHOWN or item["frame"] < 0:
        return "empty"
    return mem.artifact_name(item["frame"])


def market_text(mem, state, part=None):
    """The trade window as `h3mem.market` read it (E08 T129a, batch E14): `screen 4 (creatures
    sold); kind 3 (a Freelancer's Guild); count 5; pair slot 0 (10 Pixies) for gold; rate 1 Pixie
    for 17 gold; most 10; amount 0`; `closed` for None. Parts: `screen`, `kind`, `count`, `pair`,
    `rate` (`per_unit` 1: one given for `rate` wanted, else `rate` given for one; the transfer
    1 : 1; `none` without a pair), `most`, `amount`, `slider` (what it counts: `given`, `wanted`),
    `recipients` (the transfer's colours offered), `entries` (the seven for sale, `empty` a sold
    one), `buttons` (the screens' buttons shown, 16-20, and Trade's, Max's state)."""
    if state is None:
        return "closed"
    screen = state["shown"]
    paired = state["given"] >= 0 and state["wanted"] >= 0
    if screen == 1 and paired:
        rate = f"{market_unit(mem, state, 'given', 1)} for 1 to {market_goods(mem, state, 'wanted')}"
    elif paired and state["per_unit"]:
        rate = (f"{market_unit(mem, state, 'given', 1)} for "
                f"{market_unit(mem, state, 'wanted', state['rate'])}")
    elif paired:
        rate = (f"{market_unit(mem, state, 'given', state['rate'])} for "
                f"{market_unit(mem, state, 'wanted', 1)}")
    else:
        rate = "none"
    shown = [k for k in range(16, 21) if state["items"].get(k, 0) & SHOWN]
    fields = {
        "screen": f"{screen} ({MARKET_SCREEN_NAMES.get(screen, '?')})",
        "kind": f"{state['kind']} ({MARKET_KIND_NAMES.get(state['kind'], '?')})",
        "count": str(state["count"]),
        "pair": (f"{market_goods(mem, state, 'given')} "
                 f"{'to' if screen == 1 else 'for'} {market_goods(mem, state, 'wanted')}"),
        "rate": rate,
        "most": str(state["most"]) if paired else "none",
        "amount": str(state["amount"]) if paired else "none",
        "slider": ("given" if state["per_unit"] else "wanted") if paired else "none",
        "recipients": ", ".join(COLOURS[c] for c in state["recipients"]) or "none",
        "entries": ", ".join(mem.artifact_name(a) if a >= 0 else "empty"
                             for a in state["artifacts"]) or "none",
        "buttons": (f"screens {', '.join(map(str, shown)) or 'none'}; trade "
                    f"{'enabled' if not state['items'].get(5, 0) & 0x8 else 'disabled'}"),
        # E09 T54 (batch TWN-6's TWN-6-3): screen 3's five backpack places as drawn and the
        # backpack offset (market_backpack_offset 0x6AAA70).
        "places": (", ".join(f"{p}: {market_place(mem, p)}" for p in range(18, 23))
                   if screen == 3 else "none"),
        "offset": str(state["offset"]),
    }
    if part:
        return fields[part]
    return "; ".join(f"{k} {fields[k]}" for k in ("screen", "kind", "count", "pair", "rate",
                                                     "most", "amount"))


def market_order(mem):
    """E08 T129a: the trade window in a visit's `order` (`trade window (screen 4, creatures
    sold; kind 3, a Freelancer's Guild)`)."""
    state = mem.market()
    return (f"trade window (screen {state['shown']}, {MARKET_SCREEN_NAMES.get(state['shown'])}; "
            f"kind {state['kind']}, {MARKET_KIND_NAMES.get(state['kind'])})")


# E08 T129b (batch E14's services): the two dialogs read as `market`'s is, each by its kind.
SERVICES = {"altar": "altars", "hill_fort": "hill_forts"}


def service_state(mem, kind):
    """The Altar's or the Hill Fort's dialog now (h3mem.altar, h3mem.hill_fort), None closed."""
    return mem.altar() if kind == "altar" else mem.hill_fort()


def service_order(mem, kind):
    """E08 T129b: how `order` names the Altar's or the Hill Fort's dialog as it opens (`Altar's
    dialog (the artifacts' screen; allowed artifacts, creatures)`, `Hill Fort's dialog (the
    whole 1, affordable)`)."""
    state = service_state(mem, kind)
    if kind == "altar":
        return (f"Altar's dialog (the {state['screen']}' screen; allowed "
                f"{', '.join(state['allowed']) or 'none'})")
    return f"Hill Fort's dialog (the whole {hill_fort_state_text(state['whole'])})"


def button_text(state):
    """A button's state as the reads give it: `enabled`, `disabled` (bit 0x8 or 0x20), `hidden`
    (not drawn: bit 0x4 clear)."""
    if not state & SHOWN:
        return "hidden"
    return "disabled" if state & h3mem.DISABLED else "enabled"


def artifact_text(mem, artifact, word=-1):
    """An artifact's name, a Spell Scroll's with its spell (`Spell Scroll (Magic Arrow)`)."""
    name = mem.artifact_name(artifact)
    return f"{name} ({mem.spell_name(word)})" if artifact == 1 and word >= 0 else name


def altar_text(mem, state, part=None):
    """The Altar's dialog as `h3mem.altar` read it (E08 T129b, batch E14): `the artifacts'
    screen (allowed artifacts, creatures; the creatures' button enabled); total 1050; lacking
    1000; on the altar 0: Mystic Orb of Mana (the backpack, 1050); held none; Sacrifice
    enabled`, `closed` for None; or one part: `screen`, `allowed`, `other` (the other screen's
    button), `total`, `lacking`, `places` (each taken place: its artifact, where it came from, its
    experience), `held` (the cursor's artifact), `amounts` (`0: 3, 1: 1`; `none`), `selected`,
    `most`, `sacrifice` (Sacrifice's state), `buttons` (every button's)."""
    if state is None:
        return "closed"
    other = "creatures" if state["screen"] == "artifacts" else "artifacts"
    parts = {
        "screen": state["screen"],
        "allowed": ", ".join(state["allowed"]) or "none",
        "other": f"the {other}' button {button_text(state['buttons'].get(other, 0))}",
        "total": str(state["total"]),
        "lacking": str(state["lacking"]),
        "places": ", ".join(f"{p['place']}: {artifact_text(mem, p['artifact'], p['word'])} "
                            f"(from {place_source(p)}, {p['experience']})"
                            for p in state["places"]) or "none",
        "held": artifact_text(mem, state["held"]) if state["held"] >= 0 else "none",
        "amounts": ", ".join(f"{s}: {a}" for s, a in enumerate(state["amounts"]) if a) or "none",
        "selected": str(state["selected"]) if state["selected"] >= 0 else "none",
        "most": str(state["most"]) if state["most"] is not None else "none",
        "sacrifice": button_text(state["buttons"].get("sacrifice", 0)),
        "buttons": ", ".join(f"{name} {button_text(b)}" for name, b in state["buttons"].items()
                             if b & SHOWN) or "none",
    }
    if part:
        return parts[part]
    text = (f"the {state['screen']}' screen (allowed {parts['allowed']}; {parts['other']}); "
            f"total {parts['total']}; lacking {parts['lacking']}")
    if state["screen"] == "artifacts":
        return f"{text}; on the altar {parts['places']}; held {parts['held']}; Sacrifice " \
               f"{parts['sacrifice']}"
    return (f"{text}; amounts {parts['amounts']}; selected {parts['selected']} (most "
            f"{parts['most']}); Sacrifice {parts['sacrifice']}")


def place_source(place):
    """Where an artifact on the altar came from: `the backpack` (19) or `worn <position>`."""
    return "the backpack" if place["from"] == 19 else f"worn {place['from']}"


def hill_fort_state_text(state):
    return f"{state}, {HILL_FORT_STATES.get(state, '?')}"


def price_text(price):
    """A price by resource as the reads give it (`2000 gold, 2 gems`; `0`)."""
    return ", ".join(f"{n} {r}" for n, r in zip(price, h3mem.RESOURCES) if n) or "0"


def hill_fort_row_text(mem, row, part=None):
    """One Hill Fort row (E08 T129b): `stack` (`20 Pikemen`), `price` (`125 gold`; a row whose
    price is not computed shows a word instead: `0 (shown GENRLTXT:345)`), `state` (`1,
    affordable`); all three in one line."""
    if row["creature"] < 0:
        return "empty"
    shown = row["text"]
    digits = shown.replace(",", "").isdigit()
    parts = {"stack": slot_text(mem, row["creature"], row["count"]),
             "price": price_text(row["price"]) + ("" if digits else
                                                  f" (shown {h3lod.identify(shown) or '?'})"),
             "state": hill_fort_state_text(row["state"])}
    if part:
        return parts[part]
    return f"{parts['stack']}: {parts['price']}, state {parts['state']}"


def hill_fort_text(mem, state, part=None):
    """The Hill Fort's dialog as `h3mem.hill_fort` read it (E08 T129b, batch E14): `rows 0: 20
    Pikemen: 0 (shown GENRLTXT:345), state 1, affordable; ...; the whole 2243 gold, 2 gems,
    state 1, affordable`, `closed` for None; or one part: `rows`, `row:<slot>[:stack|price|state]`,
    `whole` (the whole's price and state), `buttons` (the rows' and All's states)."""
    if state is None:
        return "closed"
    rows = state["rows"]
    if part and (m := re.match(r"row:(\d)(?::(stack|price|state))?$", part)):
        return hill_fort_row_text(mem, rows[int(m.group(1))], m.group(2))
    texts = {
        "rows": "; ".join(f"{k}: {hill_fort_row_text(mem, r)}" for k, r in enumerate(rows)
                          if r["creature"] >= 0) or "none",
        "whole": f"{price_text(state['sum'])}, state {hill_fort_state_text(state['whole'])}",
        "buttons": ", ".join(f"{'all' if k == 204 else f'row {k - 261}'} {button_text(b)}"
                             for k, b in sorted(state["buttons"].items())),
    }
    if part:
        return texts[part]
    return f"rows {texts['rows']}; the whole {texts['whole']}"


def service_text(mem, kind, state, part=None):
    return altar_text(mem, state, part) if kind == "altar" else hill_fort_text(mem, state, part)


def artifact_classes(mem, artifacts):
    """E09 T54: the classes of the artifacts held (-1 left out), counted: `3 treasures, 3 minors,
    1 major`, `none`."""
    classes = [mem.artifact_class(a) for a in artifacts if a >= 0]
    return ", ".join(f"{classes.count(c)} {c}{'' if classes.count(c) == 1 else 's'}"
                     for c in ("treasure", "minor", "major", "relic", "special")
                     if c in classes) or "none"


def stock_text(mem, part=None):
    """E09 T54 (batch TWN-6; survey E09-trades.md §3): the Artifact Merchants' seven (game
    +0x1F664, h3mem.stock) in order, `Centaur's Axe (treasure), …`, a bought entry `empty`;
    `classes` their classes counted (artifact_classes)."""
    stock = mem.stock()
    if part == "classes":
        return artifact_classes(mem, stock)
    return ", ".join(f"{mem.artifact_name(a)} ({mem.artifact_class(a)})" if a >= 0 else "empty"
                     for a in stock)


def black_market_text(mem, x, y, z=0, part=None):
    """A Black Market's record by its entrance (E08 T129a, batch E14's E14-3): the record its
    object word names (h3mem.black_market; under a hero standing there, the word under it):
    `record 0; Centaurs Axe (treasure), ..., Sword of Hellfire (major); word 0x00000000`, a sold
    entry `empty`; parts `index`, `artifacts`, `classes` (`3 treasures, 3 minors, 1 major`),
    `word`; `none` without a Black Market there."""
    tile = mem.tile_word(x, y, z)
    kind, word, under = tile["class"], tile["word"], ""
    if "hero" in tile:
        kind, word = tile["under_class"], tile["under_word"]
        under = f" (under {mem.hero(tile['hero'])['name']})"
    if kind != h3mem.BLACK_MARKET_CLASS:
        return "none"
    record = mem.black_market(word)
    if record is None:
        return f"no record {word} (of {mem.black_market_count()}){under}"
    classes = [mem.artifact_class(a) for a in record if a >= 0]
    counts = [f"{classes.count(c)} {c}{'' if classes.count(c) == 1 else 's'}"
              for c in ("treasure", "minor", "major", "relic", "special") if c in classes]
    fields = {"index": str(word),
              "artifacts": ", ".join(f"{mem.artifact_name(a)} ({mem.artifact_class(a)})"
                                     if a >= 0 else "empty" for a in record),
              "classes": ", ".join(counts) or "none",
              "word": f"{word & 0xFFFFFFFF:#010x}"}
    if part:
        return fields[part] + under
    return f"record {fields['index']}; {fields['artifacts']}; word {fields['word']}{under}"


# A hint or popup's pieces (E08 T90, E10-10): never the original's text, only which of the names
# the game holds it was made of.
TEXT_REST = re.compile(r"[\s\-,.():%\d]*")


def text_parts(mem, text, tile):
    """A hint's or popup's text described by what it holds (E08 T90, E10-10; ADR-0009: the
    harness names, it does not reproduce): the names the game holds for the object on `tile`
    (its class's name, a dwelling's name by CrGen1 or CrGen4's row, the owner's "Owned by"
    text) replaced by `[label]`, numbers and punctuation kept, any other text `[other: n
    characters]`. `none` for an empty text."""
    if not text:
        return "none"
    x, y, z = tile
    found = mem.object_at(x, y, z)
    pieces = [(f"class {found['class']} name", mem.object_name(found["class"]))]
    dwelling = mem.dwelling_at(x, y, z)
    if dwelling is not None:
        table = "CRGEN1.TXT" if dwelling["class"] == 17 else "CRGEN4.TXT"
        try:
            rows = h3lod.table(table)
            pieces.append((f"{table[:6]} row {dwelling['subclass']} name",
                           rows[dwelling["subclass"]][0]))
        except (KeyError, OSError, IndexError):
            pass
        pieces.append((f"owner {colour_name(dwelling['owner'])} \"owned by\"",
                       mem.owned_name(dwelling["owner"])))
    for colour in range(8):
        pieces.append((f"owned-by text of {COLOURS[colour]}", mem.owned_name(colour)))
    # E08 T120 (batch E13; survey E08-banks.md §7, creature_bank_hint 0x40D3F0): a creature
    # bank's hint by its parts: the kinds' names (CRBANKS.TXT's rows), the army size words
    # (ARRAYTXT 174 to 201), GENRLTXT 44 (several creatures), 203 ("guarded by") and the
    # creatures' plural names. (Under a hero standing on the entrance: its class, object_tile.)
    bank = object_tile(mem, x, y, z)
    if bank["class"] in h3mem.BANK_CLASSES:
        try:
            rows = h3lod.table("CRBANKS.TXT")
            pieces += [(f"CRBANKS row {k} name", r[0]) for k, r in enumerate(rows)
                       if k >= 2 and r and r[0].strip()]
            sizes = h3lod.table("ARRAYTXT.TXT")
            pieces += [(f"ARRAYTXT {k}", sizes[k][0]) for k in range(174, 202) if k < len(sizes)]
            general = h3lod.table("GENRLTXT.TXT")
            pieces += [(f"GENRLTXT {k}", general[k][0]) for k in (44, 203)]  # 203 "guarded by"
        except (KeyError, OSError, IndexError):
            pass
        # Every creature's plural (a tile beside the entrance holds no record's index: batch
        # E13's second run read I1's guards by a wrong one).
        pieces += [(f"creature {c} plural", mem.creature_name(c, 2)) for c in range(CREATURES)]
    # E08 T110 (batch E12b's E12-16, E12-17): the visit marks (GENRLTXT 353 visited, 354 not
    # visited) and the bonus lines (XTRAINFO's records, E24 design §4.11) by their records.
    for name, rows in (("GENRLTXT", (353, 354)), ("XTRAINFO", None)):
        try:
            found = h3lod.table(f"{name}.TXT")
        except (KeyError, OSError):
            continue
        for row in range(len(found)) if rows is None else rows:
            if row < len(found) and found[row]:
                pieces.append((f"{name} {row}", found[row][0]))
    pieces = [(label, piece.strip()) for label, piece in pieces if piece and piece.strip()]
    out, rest = [], text
    while rest:
        hits = [(rest.find(piece), -len(piece), label, piece) for label, piece in pieces
                if piece in rest]
        if not hits:
            break
        at, _, label, piece = min(hits)
        out.append(rest[:at])
        out.append(f"[{label}]")
        rest = rest[at + len(piece):]
    out.append(rest)
    return "".join(part if TEXT_REST.fullmatch(part) or part.startswith("[")
                   else f"[other: {len(part.strip())} characters]"
                   for part in out).replace("\n", " / ")


HINT_WAIT = 3.0


def hint_at(game, mem, x, y, level=0):
    """The status bar's hint with the mouse on tile (x, y) (E08 T90, E10-10; h3mem.status_bar,
    the adventure dialog's item 200 and the message buffer 0x6973D8), after the clock's quiet
    pause: {bar, buffer, parts}, parts by `text_parts`."""
    # E08 T110 (batch E12b's first run: one hint read empty, one the tile before's): the mouse
    # parked first, then the text read until it is not empty and two reads 0.3 s apart agree (at
    # most HINT_WAIT seconds).
    game.move(*PARK)
    time.sleep(0.3)
    try:
        hover(game, mem, x, y, level)
    except ValueError:
        centre(game, mem, x, y, level)
        hover(game, mem, x, y, level)
    quiet_screen(game, 0.5)
    shown, end = mem.status_bar(), time.monotonic() + HINT_WAIT
    while time.monotonic() < end:
        time.sleep(0.3)
        again = mem.status_bar()
        if again == shown and (again["bar"] or again["buffer"]):
            break
        shown = again
    text = shown["bar"] if shown["bar"] else shown["buffer"] or ""
    if not mem.explored(x, y, level):
        # E08 T110 (batch E12b's E12-16: the Mermaids' entrance before): over a tile the current
        # player has not explored the mouse-over shows no hint (adventure_mouse_move 0x40E360:
        # the arrow alone), so the bar keeps the text before.
        return {**shown, "parts": "the tile is not explored: no hint (the bar kept the text "
                                  f"before: {text_parts(mem, text, (x, y, level))})"}
    return {**shown, "parts": text_parts(mem, text, (x, y, level))}


def popup_at(game, mem, x, y, level=0, dump=None):
    """The text of the window a right click on tile (x, y) shows (E08 T90, E10-10; the button
    held while the screen is read, then released, as `right_click`): {opened, record, parts}:
    whether a dialog opened over the map, the record h3lod identifies its text as (`?`) and
    `text_parts`. A message left after the release is closed by its OK. Since E10 T5a (batch
    GAM-1c: a hero's popup draws its army's counts outside its text items) `dump` names the
    screen dumped while the window shows (`<out>/<dump>.xwd`, for an agent to look at). Since E12
    T10 (batch MOB-1d) also `lines` (popup_lines) and `army`, a hero quick view's shown stacks
    (quick_view_army)."""
    try:
        hover(game, mem, x, y, level)
    except ValueError:
        centre(game, mem, x, y, level)
        hover(game, mem, x, y, level)
    before = (mem.dialog() or {}).get("at")
    h3drive.run("xdotool", "mousedown", "3")
    time.sleep(0.8)
    shown = mem.dialog()
    opened = shown is not None and shown["at"] != before
    text = mem.dialog_text() if opened else ""
    record = (h3lod.identify(text) or "?") if opened else None
    army = quick_view_army(mem) if opened else []
    if dump:
        game.dump(game.out / f"{dump}.xwd")
    h3drive.run("xdotool", "mouseup", "3")
    game.move(*PARK)
    quiet_screen(game)
    if screen_kind(mem) == "message":
        click_item(game, mem, "ok", None)
    return {"opened": opened, "record": record, "parts": text_parts(mem, text, (x, y, level)),
            "lines": popup_lines(text) if opened else [], "army": army}


def quick_view_army(mem):
    """E12 T10 (batch MOB-1d): the stacks the topmost window shows as a hero's quick view does
    (hero_displayed_army 0x52EAD0: a cprsmall.def picture per filled slot from item 2011, its
    frame the creature + 2; Disguise shows other types there), in item order (`2011: Angel`);
    [] for a window without them. The counts are text items (popup_lines: the stacks' from the
    last slot back, then the spell points and the skills from Knowledge back; level 1 words)."""
    shown = []
    for item in mem.dialog_items():
        if item["vtable"] != h3mem.PICTURE_VTABLE or not item["def"]:
            continue
        try:
            name = mem.c_string(item["def"] + h3mem.DEF_NAME, 13).lower()
        except OSError:
            continue
        if name == "cprsmall.def":
            shown.append(f"{item['id']}: {mem.creature_name(item['frame'] - 2)}")
    return shown


GUILD_DRAWN = (6, 5, 4, 3, 2)  # E09 T44: the slots the start draws a level (5, 4, 3, 2, 1 + 1)


def town_text(mem, x, y, z, part):
    """E09 T3b (batch TWN-1): a part of the record of the town whose entrance is (x, y, z)
    (h3mem.town_at; docs/exe/structs.toml "town"): `owner` (+0x1: `red`, …, `neutral`),
    `visitor` (+0x10: the hero's name, `none`), `built` and `every` (+0x150, +0x158: the building
    ids ascending, `5, 7, 10, 30`, `none`), since E09 T14b `mark` (+0x2, the day's mark: `0`, `1`),
    `garrison` (+0xE0: `slot 0: 12 Goblins, slot 2: 5
    Wolf Riders`, `empty`) or `slot:<n>` (`5 Pikemen`, `empty`); `no town` without one there."""
    town = mem.town_at(x, y, z)
    if town is None:
        return "no town"
    if part == "owner":
        return "neutral" if town["owner"] < 0 else colour_name(town["owner"])
    if part == "visitor":
        hero = town["visiting_hero"]
        return mem.hero(hero)["name"] if hero >= 0 else "none"
    if part in ("built", "every"):
        return ", ".join(map(str, town["built" if part == "built" else "every_built"])) or "none"
    if part == "mark":
        return str(town["mark"])  # E09 T14b: the day's mark (+0x2)
    if part == "garrison":
        return slots_text(mem, town["army"])
    # E09 T23 (batch TWN-3): the available creatures (+0x16) and the external dwellings' counts
    # (+0x118) by the faction's index (`base 14, 9, 0, 0, 0, 0, 0; upgraded 0, …`), one index
    # (`count:<i>`), the Portal's creature and count (+0x3C, +0x40: `3 Troglodytes`, `none
    # (count 0)`) and the garrison hero (+0xC: its name, `none`).
    if part in ("counts", "dwellings"):
        n = town["recruits" if part == "counts" else "dwellings"]
        return (f"base {', '.join(map(str, n[:7]))}; upgraded {', '.join(map(str, n[7:]))}")
    if part.startswith("count:"):
        return str(town["recruits"][int(part.split(":")[1])])
    if part == "portal":
        creature, count = town["portal"]
        return slot_text(mem, creature, count) if creature >= 0 else f"none (count {count})"
    if part == "garrison_hero":
        hero = town["garrison_hero"]
        return mem.hero(hero)["name"] if hero >= 0 else "none"
    # E09 T34 (batch TWN-4): a detail of the visitor or the garrison hero (`visitor:<detail>`,
    # hero_value: a hired hero's `spells`, `tile`, `offer`), and the spells the guild shows
    # (+0x44, six slots a level, as many as +0xBC counts for each built level).
    # E09 T44 (batch TWN-5's TWN-5-4): the hero standing on the entrance (`standing`, its name;
    # `standing:<detail>`), found by the heroes' tiles: the visitor field reads -1 while its hero
    # is the selected one (a turn's start selects the player's first hero).
    if part == "standing" or part.startswith("standing:"):
        on = [h for h in mem.heroes() if tuple(h["tile"]) == (x, y, z)]
        if not on:
            return "none"
        return on[0]["name"] if part == "standing" else hero_value(mem, on[0],
                                                                   part.split(":", 1)[1])
    if part.startswith(("visitor:", "garrison_hero:")):
        who, detail = part.split(":", 1)
        hero = town["visiting_hero" if who == "visitor" else "garrison_hero"]
        return hero_value(mem, mem.hero(hero), detail) if hero >= 0 else "none"
    if part == "guild_spells":
        return ", ".join(mem.spell_name(sp) for sp in town["guild_spells"]) or "none"
    if part == "spot":
        # E09 T54 (batch TWN-6's TWN-6-6): the boat spot (+0x8, +0x9), `none` for 0xFF.
        column, row = town["spot"]
        return "none" if 0xFF in (column, row) else f"{column},{row}"
    # E09 T44 (batch TWN-5): the guild level by level, each level's count and its slots as drawn
    # (GUILD_DRAWN: `guild_spell_slots[L] + 1` a level, survey E09-guild.md §3.2; the record's
    # six past them hold other data), the shown ones first (`level 1 shows 5: Bless, Haste, Cure,
    # Shield, Slow | spare Curse; …`, `empty` for a slot of -1), the guild level (+0x14) and the
    # Mana Vortex's week flag (+0x33).
    if part == "guild":
        def level_text(level):
            slots = [mem.spell_name(sp) if 0 <= sp < 70 else "empty" if sp == -1
                     else f"slot value {sp}"
                     for sp in town["guild_slots"][level][:GUILD_DRAWN[level]]]
            count = town["guild_counts"][level]
            return (f"level {level + 1} shows {count}: " + (", ".join(slots[:count]) or "none")
                    + " | spare " + (", ".join(slots[count:]) or "none"))
        return "; ".join(level_text(level) for level in range(5))
    if part in ("guild_level", "week_flag"):
        return str(town[part])
    # E09 T64 (batch TWN-7's TWN-7-5; survey E09-hero-buildings.md §4.2): the Mystic Pond's draw
    # of the week (+0x34 the amount, +0x38 the resource: `3 sulfur`, `none` for 0 and -1, else
    # both raw: `amount 0, resource 3`) and the town's index (+0x0, the bit of a hero's mark).
    if part == "pond":
        return pond_text(*town["pond"])
    if part == "index":
        return str(town["number"])
    return slot_text(mem, *town["army"][int(part.split(":")[1])])


def pond_text(amount, resource):
    """E09 T64: a town's Mystic Pond fields as `town:x,y:pond` gives them."""
    if amount == 0 and resource == -1:
        return "none"
    if amount > 0 and 0 <= resource < len(h3mem.RESOURCES):
        return f"{amount} {h3mem.RESOURCES[resource]}"
    return f"amount {amount}, resource {resource}"


def towns_text(mem, what):
    """E09 T3b (batch TWN-1): over every town (h3mem.towns), by entrance: `every_vs_built` the
    towns whose every-built set (+0x158) is not their built one (+0x150), `(7, 7): every {5, 7,
    10, 30} built {5, 10, 30}; …` (`none`); `owned_garrisons` the owned towns' garrisons (+0xE0):
    `all 25 empty`, or `1 of 25 with a stack: (20, 61): slot 0: 1 Cavalier, …; …`."""
    def at(town):
        x, y, z = town["place"]
        return f"({x}, {y}" + (f", {z})" if z else ")")

    found = mem.towns()
    if what == "every_vs_built":
        return "; ".join(f"{at(t)}: every {{{', '.join(map(str, t['every_built']))}}} built "
                         f"{{{', '.join(map(str, t['built']))}}}" for t in found
                         if t["every_built"] != t["built"]) or "none"
    owned = [t for t in found if t["owner"] >= 0]
    held = [t for t in owned if any(c >= 0 or n for c, n in t["army"])]
    if not held:
        return f"all {len(owned)} empty"
    return (f"{len(held)} of {len(owned)} with a stack: "
            + "; ".join(f"{at(t)}: {slots_text(mem, t['army'])}" for t in held))


SHIPYARD_CLASS = 87


def shipyard_word(word):
    """A Shipyard tile's word (survey E08-economy §2.1, §5.1): the owner in its low byte (signed,
    0xFF none), the boat tile's column and row in its next two (0xFF 0xFF none)."""
    owner = word & 0xFF
    column, row = word >> 8 & 0xFF, word >> 16 & 0xFF
    tile = "none" if (column, row) == (0xFF, 0xFF) else f"{column},{row}"
    return f"owner {colour_name(owner - 256 if owner > 127 else owner)}, boat tile {tile}"


def tile_text(mem, x, y, z=0):
    """A tile's own word and class (E08 T79a, batch E9a's E9-5: each of a Shipyard's three
    tiles; h3mem.tile_word): `0xffff32ff class 87.0 (owner red, boat tile 50,31)`; a hero's tile
    names the hero and the word and class under it (its record's +0x14, +0xC)."""
    tile = mem.tile_word(x, y, z)
    word, kind = tile["word"], tile["class"]
    text = f"{word:#010x} class {kind}.{tile['subclass']}"
    if kind == SHIPYARD_CLASS:
        text += f" ({shipyard_word(word)})"
    if "hero" in tile:
        under, below = tile["under_word"], tile["under_class"]
        text += (f"; hero {mem.hero(tile['hero'])['name']}, under it {under:#010x} class "
                 f"{below}" + (f" ({shipyard_word(under)})" if below == SHIPYARD_CLASS else ""))
    return text


def object_text(mem, x, y, z=0):
    """What the object anchored at (x, y, z) holds, from its word (E08 T57, batch E7; survey
    E08-rewards.md and map.toml's visit functions): an artifact's name (5, the subclass); a
    chest's `artifact <name>` or `<n> gold` (bit 10, bits 0-9; bits 11-14 in 500s); a Corpse's
    `artifact <name>` or `empty` (bit 16, bits 6-15); a Wagon's `artifact <name>`, `<n>
    <resource>` (bits 0-4, bits 25-28) or `empty` (bit 13 clear; bit 14, bits 15-24); a Warrior's
    Tomb's `artifact <name>` or `empty` (bit 0, bits 13-22); a Shrine's spell (88-90, bits 13-22
    signed); a Witch Hut's skill (113, bits 13-19 signed); a University's four skills (104, the
    game's Universities at bits 13-24); a Pyramid's `guarded` or `looted` and its spell (63, bit 0,
    bits 13-20); `Pandora's Box`, `event`, `Spell Scroll`; `none` without an object (class 0).
    Since E08 T68a a Flotsam's gains (29, the word 0-3: survey E08-sea.md §8.2); since E08 T68b
    a Sea Chest's (82: `Sea Chest: nothing`, `1500 gold` or `artifact <name>, 1000 gold` by the
    kind in bits 0-2, §8.3), a Survivor's artifact (86, §8.4) and an Ocean Bottle's message (59:
    `the map's text "..."` or `no text`, by its record, §8.5) and `none (class 3: the coast)` for
    a coastal tile without an object. Since E08 T79b (batch E9b; survey E08-economy.md §9) a
    Windmill's (112: `Windmill: 4 sulfur` or `empty (sulfur)`, bits 13-16 and 0-3), a Water
    Wheel's (109: `500 gold` or `empty`, bits 0-4 in 500s) and a Mystical Garden's (55: `Garden 0:
    full, 5 gems` or `empty (500 gold)`, bit 10, bits 6-9, the index bits 0-4), each with its visited
    marks (bits 5-12, the teams; the Garden's are the players' masks, `gardens`); and an object a
    hero stands on is read through the hero's record (object_tile: `... (under E9-8)`)."""
    tile = object_tile(mem, x, y, z)
    text = object_word_text(mem, tile)
    return f"{text} (under {tile['hero']})" if "hero" in tile else text


def object_tile(mem, x, y, z=0):
    """mem.object_at, and when a hero stands on the object's entrance the class and word under it
    from the hero's record (+0xC, +0x14; E08 T79b, batch E9b's E9-8: a hero left on a Windmill's
    entrance until the week's start), with the hero's name; the subclass is then unknown (-1)."""
    tile = mem.object_at(x, y, z)
    if tile["class"] == h3mem.HERO_OBJECT:
        under = mem.tile_word(*tile["tile"])
        if "hero" in under:
            tile = {**tile, "class": under["under_class"], "word": under["under_word"],
                    "subclass": -1, "hero": mem.hero(under["hero"])["name"]}
    return tile


# The weekly objects' classes (E08 T79b; survey E08-economy.md §9).
WINDMILL, WATER_WHEEL, GARDEN = 112, 109, 55


def object_word_text(mem, tile):
    """What an object holds by its class and word (object_text)."""
    kind, word = tile["class"], tile["word"]
    artifact = held_artifact(tile)
    if kind in (0, -1):
        return "none"
    if kind == 3:
        # E08 T68b (batch E8b's E8-11): a coastal tile without an object (the land a boat lands
        # on, and a shore's water tile once its boat left: tile_refresh_object 0x505610).
        return "none (class 3: the coast)"
    if kind == 5:
        return mem.artifact_name(tile["subclass"])
    if kind in (22, 101, 105, 108) and artifact is not None:
        return f"artifact {mem.artifact_name(artifact)}"
    if kind == 101:
        return f"{500 * (word >> 11 & 0xF)} gold"
    if kind == 105 and word >> 13 & 1:
        return f"{word & 0x1F} {h3mem.RESOURCES[word >> 25 & 0xF]}"
    if kind in (22, 105, 108):
        return "empty"
    if kind in (88, 89, 90):
        spell = signed(word >> 13 & 0x3FF, 10)
        return mem.spell_name(spell) if spell >= 0 else "none"
    if kind == 113:
        skill = signed(word >> 13 & 0x7F, 7)
        return h3mem.SKILLS[skill] if 0 <= skill < len(h3mem.SKILLS) else "none"
    if kind == 104:
        found = mem.universities()
        index = word >> 13 & 0xFFF
        if index >= len(found):
            return f"no University {index}"
        return ", ".join(h3mem.SKILLS[k] for k in found[index])
    if kind == 63:
        return f"{'guarded' if word & 1 else 'looted'}, {mem.spell_name(word >> 13 & 0xFF)}"
    if kind == 29:
        return "Flotsam: " + FLOTSAM.get(word, f"word {word} (nothing)")
    if kind in (WINDMILL, WATER_WHEEL, GARDEN):
        marks = f"marks {word >> 5 & 0xFF:#04x}"
        if kind == WINDMILL:
            drawn = signed(word & 0xF, 4)
            resource = h3mem.RESOURCES[drawn] if 0 <= drawn < 7 else f"resource {drawn}"
            amount = word >> 13 & 0xF
            return f"Windmill: {f'{amount} {resource}' if amount else f'empty ({resource})'}; {marks}"
        if kind == WATER_WHEEL:
            gold = 500 * (word & 0x1F)
            return f"Water Wheel: {f'{gold} gold' if gold else 'empty'}; {marks}"
        resource = word >> 6 & 0xF
        gain = {5: "5 gems", 6: "500 gold"}.get(resource, f"resource {resource}")
        return f"Garden {word & 0x1F}: {'full, ' + gain if word >> 10 & 1 else f'empty ({gain})'}"
    if kind == 82:
        chest = word & 7
        if chest == 2:
            return f"Sea Chest: artifact {mem.artifact_name(artifact)}, 1000 gold"
        return "Sea Chest: " + {0: "nothing", 1: "1500 gold"}.get(chest, f"kind {chest}")
    if kind == 86:
        return f"Survivor: artifact {mem.artifact_name(artifact)}"
    if kind == 59:
        found = mem.messages()
        if not 0 <= word < len(found):
            return f"Ocean Bottle: no message record {word}"
        has_text, text = found[word]
        return f'Ocean Bottle: the map\'s text "{text}"' if has_text else "Ocean Bottle: no text"
    return {6: "Pandora's Box", 26: "event", 93: "Spell Scroll"}.get(kind, f"class {kind}")


# The observations read from the game's memory as it stands, not from a step's snapshot: under
# `before:` they are read right before the step (E08 T57: `pre_read`), else they would show the
# state after it.
LIVE_READS = ("explored", "word", "object", "monster", "aggression", "never_flees", "boat",
              "boats", "drawn", "boat_record", "mine", "tile", "income", "gardens", "growth",
              "town", "towns",  # E09 T3b: the towns' records
              "dwelling", "teams", "objects", "access", "camp", "hire",  # E08 T90
              "bank",  # E08 T120
              "explored_in",  # E08 T139a
              "market", "black_market",  # E08 T129a
              "altar", "hill_fort",  # E08 T129b
              "explored_disc", "movement_table",  # E09 T64
              "tile_objects", "hole")  # E09 T75


def explored_colour(name, after, what):
    """The player an `explored` read is for: the colour named, else the step's hero's owner."""
    if name is not None and name not in COLOURS:
        raise ValueError(f"unknown colour `{name}`")
    colour = COLOURS.index(name) if name else after["hero"]["owner"]
    if colour < 0:
        raise ValueError(f"`{what}`: the step's hero is off the map; name the player")
    return colour


def movement_text(table):
    """E09 T64: the movement table (h3mem.Mem.movement_table) in one line: `land 1000, …, 2000;
    sea 1500, 2250, 3000, 3750; gloves 300, boots 600, necklace 1000, wings 600, stables 400,
    lighthouse 500`."""
    return (f"land {', '.join(map(str, table['land']))}; sea {', '.join(map(str, table['sea']))}; "
            + ", ".join(f"{name} {table[name]}" for name, _ in h3mem.MOVEMENT_BONUSES))


def observations(what):
    """The observations a record's value names: one, a list of them, a `row:` field's cells (a
    cell itself one or a list) and a grid's rows (`{ rows = [...] }`; E08 T68b)."""
    if isinstance(what, dict):
        what = what.get("rows", [])
    if isinstance(what, list):
        return [w for item in what for w in observations(item)]
    return [what]


def record_value(obs, field, what, mem):
    """A record field's value from the step's observation (value); for a `row:<table>` field
    (E08 T68b) the rows it adds to that table (fill), each a list of cells: one row, or a grid's
    rows (`{ rows = [...] }`, expand)."""
    if not field.startswith("row:"):
        return value(obs, what, mem)
    if isinstance(what, str):
        # E08 T79a (batch E9a's E9-1): an observation that gives rows itself (`opening:slots:`).
        got = value(obs, what, mem)
        return got if isinstance(got, list) else [[got]]
    rows = what["rows"] if isinstance(what, dict) else [what]
    return [[value(obs, cell, mem) for cell in row] for row in rows]


def pre_read(step, before, mem):
    """The step's `before:` observations (its `record`'s and `note`'s), read right before the
    step from its snapshot and the game's memory as it stands (E08 T57: an object's word before a
    visit)."""
    wanted = [w for what in [*step.get("record", {}).values(), *step.get("note", {}).values()]
              for w in observations(what) if w.startswith("before:")]
    obs = {"before": before, "after": before}
    return {w: value(obs, w.split(":", 1)[1], mem) for w in wanted}


def opening_rows(mem, battle):
    """A battle's stacks at its opening (E08 T57: batch E7's E7-16 and E7-22): side, army slot,
    hex, creature and count, a row each in the records' order."""
    return [[SIDES[s["side"]], str(s["army_slot"]), str(s["hex"]),
             mem.creature_name(s["creature"], s["count"]), str(s["count"])]
            for s in battle["opening"]]


def value(obs, what, mem):
    """A record's value from a step's observation (the game's memory right after the step for
    `monster:`, `aggression:` and another hero's details)."""
    yes = {True: "yes", False: "no"}
    if isinstance(what, str) and what.startswith("text:"):
        return what[5:]  # E08 T68b: a literal (a row's tile)
    if isinstance(what, list):
        # E08 T57: several observations in one field, joined by `; `; since E09 T3b a literal
        # ending in `: ` labels the value after it (`["text:game 1: ", "towns:every_vs_built"]`:
        # `game 1: none`).
        out = ""
        for k, w in enumerate(what):
            label = k > 0 and isinstance(what[k - 1], str) and what[k - 1].startswith("text:") \
                and what[k - 1].endswith(": ")
            out += ("" if k == 0 or label else "; ") + value(obs, w, mem)
        return out
    if what in obs.get("pre", {}):
        return obs["pre"][what]  # E08 T57: read right before the step (`pre_read`)
    if what.startswith("before:"):
        # E09 T3b: another hero's details (`hero[<name>]:`) are read live too.
        if what.split(":")[1] in LIVE_READS or what.split(":")[1].startswith("hero["):
            # The snapshot holds no tiles: the read would be the state after the step.
            raise ValueError(f"`{what}`: read a tile before a step in a step of its own")
        return value({"before": obs["before"], "after": obs["before"]}, what.split(":", 1)[1], mem)
    after = obs.get("after")  # E08 T79b: an end-turn step has no hero
    if what in ("arrived", "moved"):
        return yes[obs[what]]
    if what == "points" and "points" not in obs:
        return str(after["hero"]["points"])
    if what in ("mark", "marks", "points"):
        return str(obs[what])
    if what == "points_if_moved":
        return str(obs["points"]) if obs["moved"] else ""
    # E08 T139a (batch E15b): the path's marked tiles in walking order, chained from the hero's
    # tile by neighbours (`31,12 32,12 …`); tiles no single neighbour chain reaches listed after.
    if what == "path_order":
        left, at, order = set(map(tuple, obs.get("tiles", []))), tuple(obs["from"]), []
        while left:
            near = [t for t in left
                    if t[2] == at[2] and max(abs(t[0] - at[0]), abs(t[1] - at[1])) == 1]
            if len(near) != 1:
                break
            at = near[0]
            order.append(at)
            left.discard(at)
        rest = sorted(left, key=lambda t: (t[2], t[1], t[0]))
        return (" ".join(tile_name(t) for t in order)
                + (f" (not chained: {' '.join(tile_name(t) for t in rest)})" if rest else "")
                ).strip() or "none"
    # E08 T37b (batch E5b's E5-11): the tiles the path's marks lay on at the first click, by row
    # then column (`31,12 31,13 31,14 31,15`), or those of one row (`path_tiles:14`); `none`.
    if m := re.match(r"path_tiles(?::(\d+))?$", what):
        row = m.group(1)
        return " ".join(f"{x},{y}" + (f",{z}" if z else "") for x, y, z in obs["tiles"]
                        if row is None or y == int(row)) or "none"
    if what.startswith("resource:"):
        _, name, *colour = what.split(":")
        owner = colour[0] if colour else COLOURS[obs["before"]["hero"]["owner"]]
        return str(after["resources"][owner][name])
    if what == "difficulty":
        return mem.difficulty()
    if what == "map_kind":
        return mem.map_kind()  # E08 T57: RoE, AB or SoD (game +0x1F698)
    if what == "movement_table":
        return movement_text(mem.movement_table())  # E09 T64: MOVEMENT.TXT as loaded
    # E08 T139a (batch E15c): a `save` step's file and messages, a `load` step's file and whether
    # the loaded boats' records are the save's.
    if what == "saved":
        return f"{', '.join(obs['files'])} ({', '.join(obs['messages']) or 'no message'})"
    if what == "loaded":
        return (f"{', '.join(obs['files'])}; the boats' records as saved: "
                f"{yes[obs['boats_as_saved']]}")
    if what == "date":
        return "month {}, week {}, day {}".format(*mem.date())
    if what in ("draws", "turn_draws", "start_draws") \
            or what.startswith(("draws:", "turn_draws:", "start_draws:")):
        return draws_text(obs, what)  # E09 T23 (batch TWN-3); E09 T34 the start's
    if (got := tavern_value(mem, what, obs)) is not None:
        return got  # E09 T34 (batch TWN-4)
    if (got := university_value(mem, what, obs)) is not None:
        return got  # E09 T54 (batch TWN-6)
    if what == "kinds":
        # E09 T23 (batch TWN-3): the week's and the month's kinds and creatures as the game holds
        # them (week_kind 0x697750, week_creature 0x6983FC, month_kind 0x698834, month_creature
        # 0x697748; survey E09-growth.md §2, §3: 0 normal, 1 a creature's, 2 the Deity's or the
        # Plague; a normal one's creature its name index).
        week, month = mem.i32(WEEK_KIND), mem.i32(MONTH_KIND)
        week_c, month_c = mem.i32(WEEK_CREATURE), mem.i32(MONTH_CREATURE)
        def named(kind, creature):
            return (f"{kind} ({mem.creature_name(creature, 1)})" if kind == 1 and creature >= 0
                    else f"{kind} (name {creature})" if kind == 0 else str(kind))
        return f"week {named(week, week_c)}, month {named(month, month_c)}"
    if what == "level_ups":
        return str(len(obs.get("level_up_dialogs", [])))
    # E08 T32b1: the n-th level-up dialog of the step (from 1): level, primary, left, right, taken.
    if m := re.match(r"level_up:(\d+):(level|primary|left|right|taken|hero)$", what):
        dialogs = obs.get("level_up_dialogs", [])
        n, part = int(m.group(1)), m.group(2)
        if not 1 <= n <= len(dialogs):
            return "no dialog"
        dialog = dialogs[n - 1]
        if part in ("left", "right"):
            return offer_text(dialog[part])
        return str(dialog[part])
    if what == "messages":
        return ", ".join(obs.get("messages", [])) or "none"
    if what == "question_pictures":
        # E09 T64 (batch TWN-7's TWN-7-9): each question an action answered with its pictures
        # and captions (`GENRLTXT:208: 6000 gold, 3 gems`; `none`).
        return "; ".join(f"{q['record']}: {q['pictures']}" for q in obs.get("questions", [])
                         if "pictures" in q) or "none"
    if what == "message_gains":
        # E09 T64 (batch TWN-7's TWN-7-1): each message with the primary skills that changed as
        # it showed (note_gains), then after the last one.
        return gains_text(obs, mem)
    if what == "message_numbers":
        # E09 T64 (batch TWN-7's TWN-7-2, TWN-7-5): each message's record with the numbers its
        # text showed (MessageRecord), the record alone kept in `messages`.
        return numbers_text(obs.get("messages", []))
    # E10 T5a (batch GAM-1): an end-turn step's messages before the next human's turn (the
    # turn's end's and the computer players' turns'), with their pictures.
    if what == "end_messages":
        return ", ".join(obs.get("end_messages", [])) or "none"
    if what == "ended":
        # E10 T5a: a walk that ended the scenario (settle's ENDED_QUIET): its result.
        return obs.get("ended", "no")
    if what == "end_message_pictures":
        return "; ".join(f"{m}: {p}" for m, p in zip(obs.get("end_messages", []),
                                                     obs.get("end_message_pictures", []))
                         if p != "none") or "none"
    # E08 T57: the step's level-up dialogs in one line (`level 2: Wisdom or Logistics, took left
    # (Wisdom)`), a player's treasury (`30 wood, …, 30900 gold`) and how many of the game's
    # Universities offer a skill (`offering:Necromancy`: `2 of 30`).
    if what == "level_up_dialogs":
        return "; ".join(f"level {d['level']}: {offer_text(d['left'])} or "
                         f"{offer_text(d['right'])}, took {d['taken']}"
                         for d in obs.get("level_up_dialogs", [])) or "none"
    if what == "treasury_changed":
        # E08 T68b (batch E8b's E8-9): whether the step changed the hero's player's treasury.
        owner = COLOURS[obs["before"]["hero"]["owner"]]
        return yes[obs["before"]["resources"][owner] != after["resources"][owner]]
    if m := re.match(r"treasury(?::([a-z]+))?$", what):
        owner = m.group(1) or COLOURS[obs["before"]["hero"]["owner"]]
        return ", ".join(f"{n} {k}" for k, n in after["resources"][owner].items())
    if m := re.match(r"offering:(.+)$", what):
        found = mem.universities()
        skill = h3mem.SKILLS.index(m.group(1))
        return f"{sum(skill in u for u in found)} of {len(found)}"
    # E08 T57 (batch E7): each message's pictures with their captions (`ADVEVENT:175: 1000
    # experience, Expert Learning`), and the choices made between two pictures (`1000 gold or
    # 525 experience: right`; `choice:left`, `choice:right` what a side showed, `choice:taken`).
    if what == "message_pictures":
        return "; ".join(f"{m}: {p}" for m, p in zip(obs.get("messages", []),
                                                     obs.get("message_pictures", []))
                         if p != "none") or "none"
    if m := re.match(r"choice(?::(left|right|taken))?$", what):
        made = obs.get("choices", [])
        if not made:
            return "none"
        if m.group(1):
            return ", ".join(c[m.group(1)] for c in made)
        return ", ".join(f"{c['left']} or {c['right']}: {c['taken']}" for c in made)
    if m := re.match(r"(word|object):(\d+),(\d+)(?:,(\d))?$", what):
        x, y, z = int(m.group(2)), int(m.group(3)), int(m.group(4) or 0)
        if m.group(1) == "word":
            # E08 T79b: through a hero on the entrance (object_tile).
            tile = object_tile(mem, x, y, z)
            return f"{tile['word']:#010x}" + (f" (under {tile['hero']})" if "hero" in tile else "")
        return object_text(mem, x, y, z)
    if what == "heroes:experience":
        return pool_experience(mem)
    if what == "question":
        return ", ".join(q["kind"] for q in obs.get("questions", [])) or "none"
    if what == "questions":
        return ", ".join(q["record"] or "?" for q in obs.get("questions", [])) or "none"
    if what == "starts":
        # E08 T120 (batch E13's E13-1): the new games started for the recipe's `require`.
        return STARTS_TEXT[0] or "1"
    if what == "order":
        # E08 T120 (batch E13's E13-6): the step's dialogs in the order they came; as table rows
        # (`order:rows`: the number, the dialog).
        return "; ".join(obs.get("order", [])) or "none"
    if what == "order:rows":
        return [[str(k), d] for k, d in enumerate(obs.get("order", []), 1)]
    if what == "questions:at":
        # E08 T120 (batch E13's E13-11): each question with the hero's tile and points then.
        return ", ".join(f"{q['record'] or '?'} ({q['answer']}) on {tile_name(q['tile'])} with "
                         f"{q['points']}" for q in obs.get("questions", [])) or "none"
    if what == "answers":
        # E08 T100b (batch E11b's E11-14): each question's record with the answer given.
        return ", ".join(f"{q['record'] or '?'}: {q['answer']}"
                         for q in obs.get("questions", [])) or "none"
    # E08 T90 (batch E10a): the guards' questions' size words by their ARRAYTXT row.
    if what == "size_words":
        return ", ".join(f"ARRAYTXT:{q['size_word']}" if q["size_word"] is not None else
                         "no ARRAYTXT row from 176 found" for q in obs.get("questions", [])
                         if "size_word" in q) or "none"
    battles = obs.get("battles", [])
    if what == "battle":
        return yes[bool(battles)]
    # E08 T100a (batch E11a's E11-19: which guard a step and a jump met, in order): every battle
    # of the step, the hero's tile as it opened, the defender's stacks and the winner.
    if what == "battles":
        return "; ".join(
            f"{k}. at {','.join(map(str, b['hero_tile']))}: defender "
            f"{stacks_text(mem, b['start'], 1)}, winner "
            f"{'none' if b.get('winner') is None or b['winner'] < 0 else SIDES[b['winner']]}"
            for k, b in enumerate(battles, 1)) or "none"
    # E08 T32b1: the last battle's field (its special field, `none`; or its terrain) and whether
    # a creature's stack that was there at its start was gone at its end (a destroyed machine).
    if what in ("battlefield", "battlefield:terrain"):
        if not battles:
            return "no battle"
        field = battles[-1]["field"]
        return field["terrain"] if what.endswith("terrain") else field["special"] or "none"
    if m := re.match(r"destroyed:(.+)$", what):
        if not battles:
            return "no battle"
        fought = battles[-1]
        names = {c for _, c, _, _ in fought["start"] if mem.creature_name(c) == m.group(1)}
        if not names:
            return "not there"
        alive = any(c in names and n > 0 for _, c, n, _ in fought["end"])
        return yes[not alive]
    if what.split(":")[0] in ("stacks", "hexes", "winner", "retreated", "surrendered"):
        if not battles:
            return "no battle"
        fought = battles[-1]
        kind, *rest = what.split(":")
        if kind in ("winner", "retreated", "surrendered"):
            # A winner of -1 is none (E17 M3 T6c-2: it read `defender`, SIDES[-1]).
            # Not named `value`: a local of that name made every `before:` read above fail
            # (UnboundLocalError; E08 T32b1).
            got = fought[kind]
            return "none" if got is None or got < 0 else SIDES[got]
        moment, side = rest[0], SIDES.index(rest[1]) if len(rest) > 1 else None
        if kind == "stacks":
            return stacks_text(mem, fought[moment], side)
        return ", ".join(str(h) for sd, _, _, h in fought[moment] if side in (None, sd))
    # E08 T47a (batch E6): whether the last battle opened in its tactics phase (battle manager
    # +0x13D68 at its start); an action's right click (what opened); the screen showing and the
    # record of the topmost dialog's text (a title: GENRLTXT 36); the split dialog's counts; the
    # counts a screen shows under an army's slots; the hero screen's five backpack places.
    if what == "tactics":
        return yes[battles[-1]["tactics"]] if battles else "no battle"
    # E08 T120 (batch E13): the last battle's stacks at its opening with every hex each covers
    # (`opening:cover[:<side>]`: `attacker slot 0: 10 Archangels 57 | defender slot 0: 10
    # Griffins 14-15`; `opening:cover_rows:<side>` as table rows: slot, creature, count, hexes),
    # its war machines (`opening:machines`: `attacker Ballista at 52`, `none`), each shooter's
    # shots (`opening:shots`), and the `shoot` plan's turn (`shoot[:<part>]`).
    if m := re.match(r"opening:(cover|cover_rows)(?::(attacker|defender))?$", what):
        if not battles:
            return "no battle" if m.group(1) == "cover" else []
        side = SIDES.index(m.group(2)) if m.group(2) else None
        found = sorted((s for s in battles[-1]["opening"] if side in (None, s["side"])),
                       key=lambda s: (s["side"], s["army_slot"], s["hex"]))
        span = lambda s: "-".join(map(str, sorted(s["hexes"]))) or "none"  # noqa: E731
        if m.group(1) == "cover_rows":
            return [[str(s["army_slot"]), mem.creature_name(s["creature"], s["count"]),
                     str(s["count"]), span(s)] for s in found]
        return " | ".join(
            f"{SIDES[k]} " + ", ".join(f"slot {s['army_slot']}: {s['count']} "
                                     f"{mem.creature_name(s['creature'], s['count'])} {span(s)}"
                                     for s in found if s["side"] == k)
            for k in (0, 1) if any(s["side"] == k for s in found))
    if what == "opening:machines":
        if not battles:
            return "no battle"
        return ", ".join(f"{SIDES[s['side']]} {mem.creature_name(s['creature'], 1)} at "
                         f"{'-'.join(map(str, sorted(s['hexes'])))}"
                         for s in battles[-1]["opening"] if s["creature"] in MACHINES) or "none"
    if what == "opening:shots":
        if not battles:
            return "no battle"
        return ", ".join(f"{SIDES[s['side']]} {s['count']} "
                         f"{mem.creature_name(s['creature'], s['count'])} {s['shots']}"
                         for s in battles[-1]["opening"] if s["shots"] > 0) or "none"
    if m := re.match(r"shoot(?::(shots_before|shots_after|action|before|after|before_retreat))?$",
                     what):
        turn = next((b["shoot"] for b in reversed(battles) if "shoot" in b), None)
        if turn is None:
            return "no shot"
        if m.group(1):
            return str(turn.get(m.group(1), "none"))
        return (f"shots {turn.get('shots_before')} then {turn.get('shots_after')}; "
                f"{turn.get('action')}; the defender before {turn.get('before')}, after "
                f"{turn.get('after')}")
    # E08 T57 (batch E7): the last battle's stacks at its opening as table rows (side, slot, hex,
    # creature, count: a record of `rows`), and their morale or luck as set at the start
    # (`morale:start[:<side>]`: `20 Pikemen -3, 10 Centaurs -3`).
    if what == "opening:rows":
        return opening_rows(mem, battles[-1]) if battles else []
    # E08 T79a (batch E9a): a side's stacks at the last battle's opening, as table rows (army
    # slot, creature, count) or in one line (`slot 0: 50 Troglodytes, slot 1: ...`).
    if m := re.match(r"opening:(slots|stacks):(attacker|defender)$", what):
        side = SIDES.index(m.group(2))
        found = [s for s in battles[-1]["opening"] if s["side"] == side] if battles else []
        if m.group(1) == "slots":
            return [[str(s["army_slot"]), mem.creature_name(s["creature"], s["count"]),
                     str(s["count"])] for s in found]
        return ", ".join(f"slot {s['army_slot']}: {s['count']} "
                         f"{mem.creature_name(s['creature'], s['count'])}" for s in found) \
            or ("no battle" if not battles else "none")
    # E09 T3b (batch TWN-1's merge): the last battle's opening stack of a side whose army slot is
    # n (`opening:slot:<n>:<side>`: `4 Swordsmen`, `none`).
    if m := re.match(r"opening:slot:(\d+):(attacker|defender)$", what):
        if not battles:
            return "no battle"
        side, slot = SIDES.index(m.group(2)), int(m.group(1))
        found = [s for s in battles[-1]["opening"] if s["side"] == side and s["army_slot"] == slot]
        return ", ".join(f"{s['count']} {mem.creature_name(s['creature'], s['count'])}"
                         for s in found) or "none"
    if m := re.match(r"(morale|luck):start(?::(attacker|defender))?$", what):
        if not battles:
            return "no battle"
        side = SIDES.index(m.group(2)) if m.group(2) else None
        return ", ".join(f"{s['count']} {mem.creature_name(s['creature'], s['count'])} "
                         f"{s[m.group(1)]}" for s in battles[-1]["opening"]
                         if side in (None, s["side"]) and s["count"] > 0) or "none"
    if what == "shown":
        return obs.get("shown", "none")
    if what == "screen":
        return screen_kind(mem) or "none"
    if what == "dialog":
        return (h3lod.identify(mem.dialog_text()) or "?") if mem.dialog() else "none"
    if what == "split:counts":
        return split_counts(mem)
    # E08 T110 (batch E12a's E12-3): the bars' selected slot after an action (`bar:selected`) and
    # before its clicks (`bar:selected:before`), the creature windows its clicks opened.
    if what in ("bar:selected", "bar:selected:before"):
        got = obs.get("selected_before") if what.endswith("before") else bar_selection(mem)
        return got or "no bars"
    if what == "popup:lines":
        # E08 T110: the lines of an action's right-click window, each by its records.
        return " / ".join(obs.get("popup_lines", [])) or "none"
    if what == "popup:army":
        # E12 T10 (batch MOB-1d): a `popup` step's hero quick view stacks (quick_view_army).
        found = obs.get("popup")
        if not found:
            return "none"
        return "; ".join(found.get("army", [])) or ("no stacks" if found["opened"]
                                                     else "no window")
    if what == "bar:clicks":
        # E08 T110: each click of the action with the slot selected after it (`lower:1: lower 1
        # selected, upper:1: none selected`).
        return ", ".join(f"{n}: {sel} selected" for n, sel in obs.get("clicks", [])) or "none"
    if what == "creature_windows":
        return ", ".join(f"after the click on {n} (closed with its OK)"
                         for n in obs.get("creature_windows", [])) or "none"
    if m := re.match(r"dialog:(items|boxes)(?::(\d+)-(\d+))?$", what):
        # E08 T110: the topmost dialog's items (`id:state:frame`; `boxes` also each box and
        # vtable), those of an id range only: a probe for a new screen's items.
        low, high = (int(m.group(2)), int(m.group(3))) if m.group(2) else (0, 1 << 16)
        return " ".join(f"{i['id']}:{i['state']:#x}:{i['frame']}"
                        + (f":{i['box']}:{i['vtable']:#x}" if m.group(1) == "boxes" else "")
                        for i in mem.dialog_items() if low <= i["id"] <= high) or "none"
    if what == "shown:backpack":
        return shown_backpack(mem)
    if what in ("shown:morale", "shown:luck"):
        return mood_text(mem, what.split(":")[1])  # E09 T75: the hero screen's pictures
    if what == "held_artifact":
        # E09 T75 (batch TWN-8c): the artifact on the cursor (h3mem.Mem.held_artifact), `none`.
        held = mem.held_artifact()
        return mem.artifact_name(held) if held >= 0 else "none"
    if what.startswith("shown:"):
        return shown_counts(mem, what.split(":", 1)[1])
    if what.startswith("hero:"):
        return hero_value(mem, after["hero"], what.split(":", 1)[1])
    if m := re.match(r"hero\[(.+)\]:(.+)$", what):
        found = [h for h in mem.all_heroes() if h["name"] == m.group(1)]
        if len(found) != 1:
            raise ValueError(f"{len(found)} heroes named {m.group(1)!r}")
        return hero_value(mem, found[0], m.group(2))
    # E08 T100a (batch E11a's E11-6, E11-7, E11-18): the tiles of a box, `explored:x0,y0..x1,y1`
    # (and `,level`, `:colour` as below), row by row: `43,29 no, 44,29 no, …`.
    if m := re.match(r"explored:(\d+),(\d+)\.\.(\d+),(\d+)(,\d)?(:[a-z]+)?$", what):
        x0, y0, x1, y1 = map(int, m.groups()[:4])
        rest = (m.group(5) or "") + (m.group(6) or "")
        return ", ".join(f"{x},{y} " + value(obs, f"explored:{x},{y}{rest}", mem)
                         for y in range(y0, y1 + 1) for x in range(x0, x1 + 1))
    # E08 T139a (batch E15b's E15-8): the explored tiles of a box, row by row (`16,10 17,10`;
    # `none`), the player as below.
    if m := re.match(r"explored_in:(\d+),(\d+)\.\.(\d+),(\d+)(,\d)?(:[a-z]+)?$", what):
        x0, y0, x1, y1 = map(int, m.groups()[:4])
        rest = (m.group(5) or "") + (m.group(6) or "")
        return " ".join(f"{x},{y}" for y in range(y0, y1 + 1) for x in range(x0, x1 + 1)
                        if value(obs, f"explored:{x},{y}{rest}", mem) == "yes") or "none"
    # E09 T64 (batch TWN-7's TWN-7-7; survey E09-hero-buildings.md §6): of a disc's tiles on the
    # map (√(dx² + dy²) ≤ r + 0.5, the Cover of Darkness's and a town's sight's; h3mem.disc_tiles)
    # how many the player has explored (`1313 of 1313` for 20 whole), the player as below.
    if m := re.match(r"explored_disc:(\d+),(\d+),(\d+)(?:,(\d))?(?::([a-z]+))?$", what):
        x, y, r, z = (int(g or 0) for g in m.groups()[:4])
        got, tiles = mem.explored_disc(x, y, r, z, explored_colour(m.group(5), after, what))
        return f"{got} of {tiles}"
    # E08 T37a (batch E5's E5-9, E5-10, E5-11): whether a player has explored a tile, its bit in
    # the tile's vision word; the player the step's hero's owner unless named.
    if m := re.match(r"explored:(\d+),(\d+)(?:,(\d))?(?::([a-z]+))?$", what):
        colour = explored_colour(m.group(4), after, what)
        return yes[mem.explored(int(m.group(1)), int(m.group(2)), int(m.group(3) or 0), colour)]
    # E08 T68a (batch E8a): the boats' records (boat_value), what the view draws on a hero's
    # tile, the last battle's opening (terrain, special field, ship flag, the obstacles' hexes),
    # whether a walk's second click was made (`again_if`) and what an arrow key did (`key`).
    # E08 T139a (batch E15c): the recipe's boats by name, every record, those beside the hero.
    if what in ("boat", "boats", "boats:used", "boats:beside") \
            or re.match(r"boat(:\d+,\d+(,\d)?|\[.+\]|:[A-Za-z]\w*(:\w+)?)$", what) \
            or re.match(r"boat_record:\d+,\d+(,\d)?$", what):
        hero = after.get("hero")  # E08 T139a: none in a step without a hero (a load's)
        if m := re.match(r"boat\[(.+)\]$", what):
            hero, what = mem.hero_named(m.group(1)), "boat"
        return boat_value(mem, hero, what)
    if what == "drawn":
        return drawn_text(mem, after["hero"])
    # E08 T110 (batch E12a's E12-4): the last battle's anti-magic flag at its opening (+0x53C4:
    # `set (1)`, `clear (0)`) and a side's spell-book turn (`book:attacker`, `book:defender`:
    # book_text).
    if what == "anti_magic":
        if not battles:
            return "no battle"
        flag = battles[-1]["field"]["anti_magic"]
        return f"{'set' if flag else 'clear'} ({flag})"
    if m := re.match(r"book:(attacker|defender)$", what):
        if not battles:
            return "no battle"
        return book_text(mem, battles[-1].get("books", {}).get(SIDES.index(m.group(1))))
    if what in ("opening:field", "battlefield:ship", "blocked"):
        if not battles:
            return "no battle"
        fought = battles[-1]
        field, blocked = fought["field"], ", ".join(map(str, fought["blocked"])) or "none"
        if what == "battlefield:ship":
            return str(field["ship"])
        if what == "blocked":
            return blocked
        return (f"terrain {field['terrain']}, special field {field['special'] or 'none'}, "
                f"ship flag {field['ship']}, blocked hexes {blocked}")
    if what in ("again", "key"):
        return obs.get(what, "none")
    # E08 T100b (batch E11b): a `repeat` step's presses (presses_value), the Whirlpools' list in
    # its order (`16 tiles: 22,15 23,15 …`), a walk's target (the tile `walk = "off"` chose) and
    # the current player's selected hero (`none`).
    if what.startswith("presses"):
        return presses_value(obs, what, mem)
    if what == "whirlpools":
        found = mem.whirlpools()
        return f"{len(found)} tiles: " + " ".join(tile_name(t) for t in found)
    if what == "target":
        return tile_name(obs["target"]) if "target" in obs else "none"
    if what == "selected":
        chosen = mem.player(mem.current_player())["selected"]
        return mem.hero(chosen)["name"] if chosen >= 0 else "none"
    # E08 T100b: `tile:` over a box (`tile:x0,y0..x1,y1[,level]`, row by row, each `x,y` and its
    # tile_text), on the step's hero's tile before the step (`tile:from`) or after it
    # (`tile:here`), or on another hero's tile now (`tile:hero[<name>]`), each `x,y: <tile_text>`.
    if m := re.match(r"tile:(\d+),(\d+)\.\.(\d+),(\d+)(?:,(\d))?$", what):
        x0, y0, x1, y1 = map(int, m.groups()[:4])
        z = int(m.group(5) or 0)
        return ", ".join(f"{x},{y} {tile_text(mem, x, y, z)}"
                         for y in range(y0, y1 + 1) for x in range(x0, x1 + 1))
    if m := re.match(r"tile:(from|here|hero\[(.+)\])$", what):
        if m.group(1) == "from":
            tile = obs["before"]["hero"]["tile"]
        elif m.group(1) == "here":
            tile = after["hero"]["tile"]
        else:
            tile = mem.hero_named(m.group(2))["tile"]
        return f"{tile_name(tile)}: {tile_text(mem, *tile)}"
    # E08 T100a (batch E11a): the meetings a step opened (the heroes the exchange showed), the
    # step's hero's army slot by slot before and after it as table rows (slot, creature, count
    # before, count after; the slots that held something), a replay's observations.
    if what == "exchange":
        return "; ".join(f"{e['left']} (left, the visitor) and {e['right']} (right)"
                         for e in obs.get("exchanges", [])) or "none"
    if what == "army:rows":
        old, new = obs["before"]["hero"]["slots"], after["hero"]["slots"]
        return [[str(k), mem.creature_name(o[0] if o[0] >= 0 else n[0], 2), str(o[1]), str(n[1])]
                for k, (o, n) in enumerate(zip(old, new)) if o[0] >= 0 or n[0] >= 0]
    if what.startswith("replay") or what.startswith("view:"):
        return replay_value(obs, what)
    if what.startswith("at_opening:"):
        return obs.get("at_opening", {}).get(what.split(":", 1)[1], "no battle (or not read)")
    if what == "battle:tile":
        # E08 T68b: the step's hero's tile as the last battle opened (batch E8b's E8-13, E8-14).
        return ",".join(map(str, battles[-1]["hero_tile"])) if battles else "no battle"
    if m := re.match(r"(monster|aggression|never_flees):(\d+),(\d+)(?:,(\d))?$", what):
        found = mem.monster(int(m.group(2)), int(m.group(3)), int(m.group(4) or 0))
        if found is None:
            return "none"
        if m.group(1) == "monster":
            return army_text(mem, [(found["creature"], found["count"])])
        return str(found["aggression"]) if m.group(1) == "aggression" else yes[found["never_flees"]]
    # E08 T79a (batch E9a): a mine's or Lighthouse's record by its entrance (`mine:x,y[,level]`),
    # a tile's own word (`tile:x,y[,level]`), the cursor over a walk's target before its first
    # click, the screens a step's walk opened, the last battle's sides at its opening (owner,
    # human, human here) and the stops of `battle = "auto again"`.
    if m := re.match(r"(mine|tile):(\d+),(\d+)(?:,(\d))?$", what):
        x, y, z = int(m.group(2)), int(m.group(3)), int(m.group(4) or 0)
        return mine_text(mem, x, y, z) if m.group(1) == "mine" else tile_text(mem, x, y, z)
    # E08 T90 (batches E10a, E10b): a dwelling's record by its entrance (`dwelling:x,y[,level]`),
    # the players' team bytes (`teams`), the map's objects anchored in a rectangle with their
    # class and subclass (`objects:x0,y0:x1,y1[,level]`) and its tiles' blocked and visitable
    # bits (`access:x0,y0:x1,y1[,level]`), a Refugee Camp's words (`camp:x,y[,level]`), the hire
    # dialog now (`hire`, `hire:<most|amount|ally|enabled|counts|items>`) and as the step's
    # settle saw it open and after the actions (`hire:opening[:<part>]`, `hire:after[:<part>]`,
    # the last one; `none` when no hire dialog opened), the status bar's hint and the popup of a
    # right click on a tile the step read (`hint`, `popup`: `text_parts`, `hint:raw` whether
    # the bar and the buffer agree), the battle's defending side's owner
    # (`opening:defender`) and the computer players' turns an end-turn step passed (`ai_turns`).
    if m := re.match(r"dwelling:(\d+),(\d+)(?:,(\d))?(?::(owner|creatures|guards))?$", what):
        return dwelling_text(mem, int(m.group(1)), int(m.group(2)), int(m.group(3) or 0),
                             m.group(4))
    if what == "teams":
        return teams_text(mem)
    # E09 T75 (batch TWN-8a): every town in the game's order (towns_list_text), the town screen's
    # town (the town manager's +0x38; the last screen's while none shows: noted) and a town
    # list's record of the step or action (gate_text: `gate`, `gate:<part>`).
    if what == "towns:list":
        return towns_list_text(mem)
    if what == "screen:town":
        town, kind = mem.screen_town(), screen_kind(mem)
        shown = "none" if town is None else town_entry_text(mem, town)
        return shown if kind == "town" else f"{shown} (on top: {kind or 'nothing'})"
    if what == "gate" or what.startswith("gate:"):
        return gate_text(mem, obs.get("gate"), what.partition(":")[2] or None)
    # E10 T5a (batch GAM-1): a player's record (`player:<colour>[:<part>]`: the heroes on the map
    # +0x1, the towns +0x3E, the days without a town +0x3D, out of the game, the human flag),
    # the current player and whether the scenario ended (with its result).
    if m := re.match(r"player:([a-z]+)(?::(heroes|towns|days|out|human))?$", what):
        return player_text(mem, COLOURS.index(m.group(1)), m.group(2))
    # E10 T16 (batch GAM-3): the scenario screen's choices before Begin, a colour's starting
    # records once begun (the drawn bonus, the handicap, the faction, the first hero) and its
    # treasury read live (a colour without a hero too).
    if what == "start:chosen":
        return chosen_text(CHOSEN[0])
    if m := re.match(r"start:([a-z]+)(?::(bonus|handicap|faction|first_hero))?$", what):
        return start_text(mem, COLOURS.index(m.group(1)), m.group(2))
    if m := re.match(r"resources:([a-z]+)$", what):
        found = mem.player(COLOURS.index(m.group(1)))["resources"]
        return ", ".join(f"{n} {k}" for k, n in found.items())
    # E10 T16 (batch GAM-3-2): a player's hero list in its order (player +0x8), by name.
    if m := re.match(r"hero_list:([a-z]+)$", what):
        return ", ".join(mem.hero(i)["name"]
                         for i in mem.player(COLOURS.index(m.group(1)))["heroes"]) or "none"
    if what == "current":
        current = mem.current_player()
        return COLOURS[current] if 0 <= current < len(COLOURS) else str(current)
    if what == "game:ended":
        ended, result = mem.scenario_end()
        return f"yes (result {result})" if ended else "no"
    # E10 T11 (batch GAM-2f to -2k): the conditions as the game holds them, the Grail (its place,
    # the finder, the conquest flag), a `score` step's entry, an `info` step's reads.
    if what == "game:conditions":
        return conditions_text(mem.conditions(), lambda t: (
            mem.hero(t)["name"] if 0 <= t < h3mem.HERO_COUNT else str(t)))
    if what == "game:grail":
        return grail_text(mem.grail())
    # E09 T75 (batch TWN-8b): the obelisks (their count, each one's index by its entrance and its
    # mark's colours), a colour's marks (`obelisks:visited[:<colour>]`, the current player's by
    # default), each colour's faction at the setup, the step's puzzle windows (the last one's
    # read, or a part of it; `puzzles` every one), the shown mask live and a bonus byte.
    if m := re.match(r"obelisks(?::(count|marks))?$", what):
        return obelisks_text(mem.obelisks(), m.group(1))
    if m := re.match(r"obelisks:visited(?::([a-z]+))?$", what):
        colour = COLOURS.index(m.group(1)) if m.group(1) else mem.current_player()
        held = mem.obelisks()
        return f"{sum(1 for k in held['marks'] if k >> colour & 1)} of {held['count']}"
    if what == "game:factions":
        return factions_text(mem)
    if m := re.match(r"puzzle(?::(count|ranks|pieces|viewer|faction|bonus|visited))?$", what):
        return puzzle_text((obs.get("puzzles") or [None])[-1], m.group(1))
    if what == "puzzles":
        return puzzles_text(obs.get("puzzles", []))
    if what == "puzzle_mask":
        return ", ".join(map(str, mem.puzzle_mask())) or "none"
    if m := re.match(r"puzzle_bonus(?::([a-z]+))?$", what):
        colour = COLOURS.index(m.group(1)) if m.group(1) else mem.current_player()
        return str(mem.puzzle_bonus(colour))
    if what == "score":
        return score_text(obs.get("score_entry")) if obs.get("score") else "not played"
    if what in ("info:vtable", "info:marks", "info:texts", "info:dump"):
        got = obs["info"][what[5:]]
        return " / ".join(got) if isinstance(got, list) else got
    # E08 T110 (batch E12b): a Fountain of Fortune's tile word (`fountain:x,y`: the value, bits
    # 13 to 16 signed, and the team bits 5 to 12) and a Magic Spring's entrance (`spring:x,y`:
    # bit 6 full), each the tile's own word (h3mem.tile_word; under a hero standing there).
    if m := re.match(r"(fountain|spring):(\d+),(\d+)(?:,(\d))?$", what):
        return bonus_word_text(mem, m.group(1), int(m.group(2)), int(m.group(3)),
                               int(m.group(4) or 0))
    # E08 T110 (batch E12a): a garrison's record by its entrance (`garrison:x,y[,level][:part]`,
    # garrison_text), live; the bars of each garrison exchange the step's walk opened, as it
    # opened (`at 8,3: upper 0: 2 Pikemen; lower 0: 10 Archangels`).
    # E08 T120 (batch E13): a creature bank's record and word by its entrance
    # (`bank:x,y[,level][:part]`, bank_text), live; the step's `pick` (bank_pick).
    if m := re.match(r"bank:(\d+),(\d+)(?:,(\d))?(?::(index|guards|resources|creature|"
                     r"artifacts|bits|word))?$", what):
        return bank_text(mem, int(m.group(1)), int(m.group(2)), int(m.group(3) or 0),
                         m.group(4))
    if what == "pick":
        return obs.get("pick", "none")
    if m := re.match(r"garrison:(\d+),(\d+)(?:,(\d))?(?::(owner|stacks|removable|entrance|"
                     r"index))?$", what):
        return garrison_text(mem, int(m.group(1)), int(m.group(2)), int(m.group(3) or 0),
                             m.group(4))
    if what == "garrison_dialogs":
        return "; ".join(f"at {tile_name(d['at'])}: upper "
                         f"{'no record' if d['upper'] is None else army_slots_text(mem, d['upper'])}"
                         f"; lower {army_slots_text(mem, d['lower'])}"
                         for d in obs.get("garrison_dialogs", [])) or "none"
    if m := re.match(r"(objects|access):(\d+),(\d+):(\d+),(\d+)(?:,(\d))?$", what):
        x0, y0, x1, y1 = (int(m.group(k)) for k in range(2, 6))
        return (objects_text if m.group(1) == "objects" else access_text)(
            mem, x0, y0, x1, y1, int(m.group(6) or 0))
    # E09 T75 (batch TWN-8c): the objects a tile's draw list holds (`tile_objects:x,y[,level]`),
    # whether it holds a Hole (`hole:x,y[,level]`; `hole` the step's hero's tile after the step),
    # how a `dig` step dug and the Hole on the hero's tile before it (`dig`, `dig:hole_before`).
    if m := re.match(r"(tile_objects|hole):(\d+),(\d+)(?:,(\d))?$", what):
        return (tile_objects_text if m.group(1) == "tile_objects" else hole_text)(
            mem, int(m.group(2)), int(m.group(3)), int(m.group(4) or 0))
    if what == "hole":
        return hole_text(mem, *after["hero"]["tile"])
    if what in ("dig", "dig:hole_before"):
        return obs.get("dig" if what == "dig" else "hole_before", "no dig")
    if m := re.match(r"camp:(\d+),(\d+)(?:,(\d))?$", what):
        return camp_text(mem, int(m.group(1)), int(m.group(2)), int(m.group(3) or 0))
    # E08 T129a (batch E14): the trade window now (`market[:<part>]`, market_text), as the
    # step's walk or key saw it open and as its actions left it (`market:opening[:<part>]`,
    # `market:after[:<part>]`; the last window of the step), the hero's tile and points as it
    # opened (`market:at`: `5,8 with 1360 points`), the windows in order (`markets`); a Black
    # Market's record by its entrance (`black_market:x,y[,level][:<part>]`, black_market_text),
    # live.
    if m := re.match(r"market(?::(opening|after))?(?::([a-z]+))?$", what):
        which, part = m.group(1), m.group(2)
        markets = obs.get("markets", [])
        if part == "at" and which is None:
            return (f"{tile_name(markets[-1]['at'][0])} with {markets[-1]['at'][1]} points"
                    if markets else "none")
        if which is None:
            return market_text(mem, mem.market(), part)
        return market_text(mem, markets[-1][which], part) if markets else "none"
    # E08 T129b (batch E14's services): the Altar's or the Hill Fort's dialog now
    # (`altar[:<part>]`, `hill_fort[:<part>]`: altar_text, hill_fort_text), as the step's walk or
    # key saw it open and as its actions left it (`altar:opening[:<part>]`, `altar:after[:<part>]`;
    # the last of the step), the hero's tile and points as it opened (`altar:at`).
    if m := re.match(r"(altar|hill_fort)(?::(opening|after|at))?(?::(.+))?$", what):
        kind, which, part = m.groups()
        if which is None:
            return service_text(mem, kind, service_state(mem, kind), part)
        seen = obs.get(SERVICES[kind], [])
        if which == "at":
            return (f"{tile_name(seen[-1]['at'][0])} with {seen[-1]['at'][1]} points"
                    if seen else "none")
        return service_text(mem, kind, seen[-1][which], part) if seen else "none"
    if what == "markets":
        return "; ".join(market_text(mem, k["opening"], "screen") + ", "
                         + market_text(mem, k["opening"], "kind")
                         for k in obs.get("markets", [])) or "none"
    if what == "black_markets":
        return f"{mem.black_market_count()}"
    if what in ("stock", "stock:classes"):
        return stock_text(mem, what.partition(":")[2] or None)  # E09 T54 (batch TWN-6)
    if m := re.match(r"black_market:(\d+),(\d+)(?:,(\d))?(?::(index|artifacts|classes|word))?$",
                     what):
        return black_market_text(mem, int(m.group(1)), int(m.group(2)), int(m.group(3) or 0),
                                 m.group(4))
    if m := re.match(r"hire(?::(opening|after))?(?::([a-z]+))?$", what):
        which, part = m.group(1), m.group(2)
        if which is None:
            return hire_text(mem.recruit_dialog(), part, mem)
        hires = obs.get("hires", [])
        return hire_text(hires[-1][which], part, mem) if hires else "none"
    if what in ("hint", "popup"):
        if what not in obs:
            return "none"
        found = obs[what]
        return found["parts"] if what == "hint" else (
            f"{found['record']}: {found['parts']}" if found["opened"] else "no window")
    if what == "cast":
        # E08 T110 (batch E12b): a `cast` step's book and spell points (`the book opened; View
        # Earth: the view 0x...; spell points 20 then 18`).
        cast = obs.get("cast")
        if not cast:
            return "none"
        view = f"; the view {cast['view']}" if "view" in cast else ""
        return (f"the book {cast['book']}; {cast['spell']}{view}; spell points {cast['before']} "
                f"then {cast['after']}")
    if what.startswith("cast:"):
        return cast_text(obs.get("cast"), what[5:], mem)
    if what == "popups":
        # E08 T139a (batch E15a): each popup of the step's list, `x,y: <record>: <parts>`.
        return "; ".join(f"{tile_name(p['tile'])}: " + (f"{p['record']}: {p['parts']}"
                                                          if p["opened"] else "no window")
                         for p in obs.get("popups", [])) or "none"
    if what == "hints":
        # E08 T110 (batch E12b): each hint of the step's list, `x,y: <parts>`.
        return "; ".join(f"{tile_name(h['tile'])}: {h['parts']}"
                         for h in obs.get("hints", [])) or "none"
    if what == "hint:raw":
        found = obs.get("hint")
        return "none" if not found else ("same" if found["bar"] == found["buffer"]
                                         else f"bar {found['bar'] is not None}, buffer "
                                              f"{found['buffer'] is not None}, differ")
    if what == "opening:defender":
        if not battles:
            return "no battle"
        side = battles[-1]["sides"][1]
        return f"{colour_name(side['owner'])} (human {side['human']}, here {side['here']})"
    if what == "ai_turns":
        return "; ".join(f"{COLOURS[t['player']]} ({t.get('seconds', 0)} s)"
                         for t in obs.get("ai_turns", [])) or "none"
    if what == "cursor":
        cursor = obs.get("cursor")
        return f"type {cursor[0]}, frame {cursor[1]}" if cursor else "none"
    if what == "screens":
        return ", ".join(obs.get("screens", [])) or "none"
    if what == "opening:sides":
        if not battles:
            return "no battle"
        return "; ".join(f"{SIDES[k]} {colour_name(side['owner'])} (human {side['human']}, "
                         f"here {side['here']})" for k, side in enumerate(battles[-1]["sides"]))
    if what == "stops":
        if not battles:
            return "no battle"
        return "; ".join(f"{stop['side']} {stop['count']} "
                         f"{mem.creature_name(stop['creature'], stop['count'])} ({stop['auto']})"
                         for stop in battles[-1]["stops"]) or "none"
    # E08 T79b (batch E9b): a player's day's income (+0x108: `0 wood, 5 mercury, ...`), its
    # Mystical Gardens' mask (+0xB8: `0x00000001 (Gardens 0)`), a monster's count with its
    # sixteenths (bits 27-30: `47 Pikemen and 4/16 (756 sixteenths), grows`) and what the step
    # changed in its hero's player's treasury (`+4 sulfur, +500 gold`; `none`). The player is
    # the step hero's owner or, in an end-turn step, the new current player, unless named.
    if m := re.match(r"(income|gardens)(?::([a-z]+))?$", what):
        colour = player_colour(obs, m.group(2), mem)
        found = mem.player(colour)
        if m.group(1) == "income":
            return ", ".join(f"{n} {k}" for k, n in found["income"].items())
        mask = found["gardens"]
        bits = ", ".join(str(b) for b in range(32) if mask >> b & 1)
        return f"{mask:#010x} ({f'Gardens {bits}' if bits else 'none'})"
    if m := re.match(r"growth:(\d+),(\d+)(?:,(\d))?$", what):
        found = mem.monster(int(m.group(1)), int(m.group(2)), int(m.group(3) or 0))
        if found is None:
            return "none"
        count, part = found["count"], found["sixteenths"]
        return (f"{count} {mem.creature_name(found['creature'], count)} and {part}/16 "
                f"({16 * count + part} sixteenths), "
                + ("does not grow" if found["fixed_count"] else "grows"))
    if m := re.match(r"gain(?::([a-z]+))?$", what):
        owner = COLOURS[player_colour(obs, m.group(1), mem)]
        was, now = obs["before"]["resources"][owner], after["resources"][owner]
        return ", ".join(f"{now[k] - was[k]:+d} {k}" for k in now if now[k] != was[k]) or "none"
    # E09 T3b (batch TWN-1): a town's record by its entrance (`town:x,y[,level]:<part>`: owner,
    # visitor, built, every, garrison, slot:<n>; town_text), read live (`before:` right before
    # the step); over every town the every-built sets that differ from the built ones and the
    # owned towns' garrisons (towns_text).
    if m := re.match(r"town:(\d+),(\d+)(?:,(\d))?:(owner|visitor|built|every|mark|garrison|"
                     r"slot:[0-6]|counts|count:\d+|portal|garrison_hero|dwellings|guild_spells|guild|"
                     r"guild_level|week_flag|standing|standing:.+|spot|pond|index|"
                     r"(?:visitor|garrison_hero):.+)$", what):
        return town_text(mem, int(m.group(1)), int(m.group(2)), int(m.group(3) or 0), m.group(4))
    if what in ("towns:every_vs_built", "towns:owned_garrisons"):
        return towns_text(mem, what.split(":")[1])
    # E09 T14b (batch TWN-2): the hall's slots and the building's dialog, live (hall_text); the
    # screen an action left (`screen`: town, hall, build, …).
    if re.match(r"hall:slot:\d+$", what) or what in ("build:button", "build:text"):
        return hall_text(obs, what, mem)
    # E09 T64 (batch TWN-7's TWN-7-9; survey E09-hero-buildings.md §8): the creature dialog's
    # Upgrade, live (`enabled (state 0x6)`, `disabled (state 0xe)`: bit 0x8 short of a resource,
    # survey §8.3; `no button` without a town's upgrade; `no creature dialog`).
    if m := re.match(r"item:(\d+)$", what):
        # E09 T64 (batch TWN-7a's dismissal at a town's entrance): an item of the topmost
        # dialog as a button reads (`enabled (state 0x6)`, `disabled (state 0xe)`, `no item`).
        state = item_state(mem, int(m.group(1)))
        return "no item" if state is None else f"{button_text(state)} (state {state:#x})"
    if what in ("creature:upgrade", "creature:dismiss"):
        if screen_kind(mem) != "creature":
            return "no creature dialog"
        state = item_state(mem, SCREEN_ITEMS["creature"][what.partition(":")[2]])
        return "no button" if state is None else f"{button_text(state)} (state {state:#x})"
    # E09 T64 (batch TWN-7's TWN-7-9): the creature dialog's stack and the creature its Upgrade
    # offers, live (creature_dialog_create 0x5F3B50: +0x60 creature, +0x64 count, +0x90 the
    # upgrade, u8 +0x94 1 with the button): `2 Angels; offers Archangel`, `…; offers none`.
    if what == "creature:offered":
        if screen_kind(mem) != "creature":
            return "no creature dialog"
        return creature_dialog_text(mem, mem.dialog()["at"])
    if what == "screen":
        return obs.get("screen") or "none"
    if what == "town_screen_closed":
        return obs.get("town_screen_closed", "none")  # E09 T14b: click, key or open
    # E09 T3b (batch TWN-1's TWN-1-3b, TWN-1-4): whether the town screen opened during the step
    # (settle), and the unknown screens' vtables the step met.
    if what == "town_screen":
        return "yes" if obs.get("town_screen") else "no"
    if what == "unknown_screens":
        return ", ".join(obs.get("unknown_screens", [])) or "none"
    raise ValueError(f"unknown observation `{what}`")


def absolute_day(mem):
    """The game's day from 1 (E08 T110): (month - 1) x 28 + (week - 1) x 7 + the day."""
    month, week, day = mem.date()
    return (month - 1) * 28 + (week - 1) * 7 + day


def player_colour(obs, named, mem):
    """The colour index an observation names (`red`, …), else the step's hero's owner, else (an
    end-turn step) the current player (E08 T79b)."""
    if named is not None:
        if named not in COLOURS:
            raise ValueError(f"unknown colour `{named}`")
        return COLOURS.index(named)
    hero = (obs.get("before") or {}).get("hero")
    return hero["owner"] if hero else mem.current_player()


def oddities(obs, expect):
    notes = []
    if "marks" in expect and obs.get("marks") != expect["marks"]:
        notes.append(f"the path to {obs['target']} had {obs['marks']} marks, not {expect['marks']}")
    if "path" in expect and obs.get("path") != [expect["path"]]:
        notes.append(f"the path to {obs['target']} was {'/'.join(obs['path']) or 'not shown'}, "
                     f"not all {expect['path']}")
    if obs.get("dialogs") and not expect.get("dialogs"):
        # E08 T120: a key step's (Space on a bank: its reward's message) names the key.
        notes.append(f"{obs['dialogs']} dialog(s) after the walk to {obs['target']}" if "target"
                     in obs else f"{obs['dialogs']} dialog(s) after the key")
    if obs.get("days_waited"):
        notes.append(f"the walk to {obs['target']} waited {obs['days_waited']} day(s) before its "
                     "step: beyond the day's points")
    if obs.get("first_click_walked"):
        notes.append(f"the first click on {obs['target']} walked (a path to it was set before)")
    if "question" in expect:
        asked = ", ".join(q["kind"] for q in obs.get("questions", [])) or "none"
        if asked != expect["question"]:
            notes.append(f"the questions were {asked}, not {expect['question']}")
    if "battle" in expect and bool(obs.get("battles")) != expect["battle"]:
        notes.append(f"{'a' if obs.get('battles') else 'no'} battle")
    return notes


TABLE_RULE = re.compile(r"\|(\s*-+\s*\|)+")


def table_cells(line):
    """A table row's cells, as written between its bars (None if the line is no row)."""
    line = line.strip()
    return line[1:-1].split("|") if len(line) > 1 and line[0] == line[-1] == "|" else None


def repeated(seen, label):
    """A table row's label as its cells' keys name it (E08 T79b): the label itself the first time
    the table has it, `<label>#<n>` the n-th time (`seen` counts them per table)."""
    seen[label] = seen.get(label, 0) + 1
    return label if seen[label] == 1 else f"{label}#{seen[label]}"


def cell_key(section, label, columns, j):
    """The record key of a row's j-th cell: its label in a table of one value column, `<label> |
    <column>` in a wider one (E08 T37a: batch E5's probes, walks and heroes by column)."""
    return (section, label if len(columns) <= 2 else f"{label} | {columns[j].strip()}")


def fill(template, values, notes, header):
    """The template with each section's fields and table rows filled in: an empty cell by its
    row's label, in a table of more than one value column by `<label> | <column>` (E08 T37a).
    Since E08 T57 a section's `rows` (a list of rows, opening:rows) fill its table's rows without
    a label in order, with more rows added after the last when they are not enough; since E08
    T68b a section's `rows:<first column>` fill the table whose first column is named so (a
    section with several tables without labels: batch E8b's E8-8); since E08 T79a the n-th such
    table of a section (n from 2) by `rows:<first column>#<n>` (batch E9a's E9-1: two tables of
    slots); since E08 T79b a row whose label an earlier row of its table has by `<label>#<n>`
    (n from 2: batch E9b's two rows a day, `1 | wood` and `1#2 | wood`); since E09 T64 a field
    whose label an earlier field of its section has by `<label>#<n>` too (batch TWN-7e's two
    `after yes: …` of TWN-7-9c)."""
    lines, section, out, columns, rows = template.splitlines(), None, [], [], []
    tables, seen, fields = {}, {}, {}
    for line in lines:
        m = re.match(r"## (\S+) ", line)
        if m:
            section, columns, tables, fields = m.group(1), [], {}, {}
            rows = list(values.pop((section, "rows"), []))
        cells = table_cells(line)
        if rows and cells is None and columns and out and table_cells(out[-1]) is not None:
            out += ["| " + " | ".join(r) + " |" for r in rows]  # the table ended first
            rows = []
        if rows and cells is not None and len(cells) == len(columns) > 1 \
                and not any(c.strip() for c in cells):
            out.append("| " + " | ".join(rows.pop(0)) + " |")
            continue
        if section is not None:
            m = re.match(r"- (.+): ?$", line)
            if m and m.group(1) == "anything odd" and (section, m.group(1)) in values \
                    and notes.get(section):
                # E08 T110: a recipe's own `+anything odd` lines and the notes, both kept.
                line = (f"- anything odd: {values.pop((section, m.group(1)))}; "
                        f"{'; '.join(notes.pop(section))}")
            elif m and (section, field := repeated(fields, m.group(1))) in values:
                line = f"- {m.group(1)}: {values.pop((section, field))}"
            elif m and m.group(1) == "anything odd" and notes.get(section):
                line = f"- anything odd: {'; '.join(notes.pop(section))}"
            cells = table_cells(line)
            if cells is not None and TABLE_RULE.fullmatch(line.strip()) and out:
                columns, seen = table_cells(out[-1]) or [], {}
                first = columns[0].strip() if columns else None
                tables[first] = tables.get(first, 0) + 1
                key = (section, f"rows:{first}" + (f"#{tables[first]}" if tables[first] > 1
                                                   else ""))
                if columns and key in values:
                    rows = list(values.pop(key))
            elif cells is not None and len(cells) == len(columns) > 1:
                label = repeated(seen, cells[0].strip())
                for j in range(1, len(cells)):
                    key = cell_key(section, label, columns, j)
                    if not cells[j].strip() and key in values:
                        cells[j] = f" {values.pop(key)} "
                line = "|" + "|".join(cells) + "|"
        out.append(line)
        if line.startswith("# ") and header:
            out += ["", header]
            header = None
    if values:
        raise ValueError(f"fields the template does not have: {sorted(values)}")
    return "\n".join(out) + "\n"


def shown(path):
    """A path as the repository names it (absolute outside it)."""
    return path.relative_to(ROOT) if path.is_relative_to(ROOT) else path


def compile_spec(spec, out, name):
    """The batch's map and blank template, compiled from its spec by h3-experiment."""
    map_path, template = out / f"{name}.h3m", out / f"{name}-template.md"
    subprocess.run(["cargo", "run", "-q", "--release", "-p", "h3-experiment", "--", str(spec),
                    "--install", str(ROOT / "original-data" / "install"), "--map", str(map_path),
                    "--template", str(template)], cwd=ROOT, check=True)
    return map_path, template


def each_tiles(spec):
    """The tiles of a step's `each = { from = [x, y], to = [x, y], step = [dx, dy] }` (E08 T57),
    by row then column."""
    (x0, y0), (x1, y1) = spec["from"], spec["to"]
    dx, dy = spec.get("step", [1, 1])
    return [(x, y) for y in range(y0, y1 + 1, dy) for x in range(x0, x1 + 1, dx)]


def nearest_first(start, tiles):
    """The tiles in the order a hero at `start` visits them nearest first (by the larger of the
    two distances, ties by row then column)."""
    left, order, at = list(tiles), [], start
    while left:
        nxt = min(left, key=lambda t: (max(abs(t[0] - at[0]), abs(t[1] - at[1])), t[1], t[0]))
        left.remove(nxt)
        order.append(nxt)
        at = nxt
    return order


def substitute(item, x, y):
    """`{x}` and `{y}` replaced in a recipe's strings, lists and tables."""
    if isinstance(item, str):
        return item.replace("{x}", str(x)).replace("{y}", str(y))
    if isinstance(item, list):
        return [substitute(i, x, y) for i in item]
    if isinstance(item, dict):
        return {substitute(k, x, y): substitute(v, x, y) for k, v in item.items()}
    return item


def chosen_tiles(chosen, tiles, mem, start):
    """The tiles a step's `select` keeps (E08 T57; T68b), in the order the hero visits them,
    nearest first (nearest_first): those whose object holds an artifact by its word (`holds =
    "artifact"`, held_artifact) or whose object_text starts with `is` (or any object), the `count`
    nearest of them (default all); then the `controls` nearest whose object holds none; then for
    each text of `then` the nearest whose object_text starts with it (batch E8b's E8-6: every
    artifact chest, then one of kind 1 and one of kind 0)."""
    unknown = set(chosen) - {"holds", "is", "count", "controls", "then"}
    if unknown or chosen.get("holds", "artifact") != "artifact" or (
            "holds" in chosen and "is" in chosen):
        raise ValueError(f"`select = {chosen}`: holds = \"artifact\" or is = \"<object text>\", "
                         "count, controls, then")
    texts = {t: object_text(mem, *t) for t in tiles}
    if "holds" in chosen:
        wanted = [t for t in tiles if held_artifact(mem.object_at(*t)) is not None]
    else:
        wanted = [t for t in tiles if texts[t] != "none"
                  and texts[t].startswith(chosen.get("is", ""))]
    picked = nearest_first(start, wanted)[:chosen.get("count", len(wanted))]
    if chosen.get("controls"):
        others = [t for t in tiles if t not in wanted and texts[t] != "none"]
        picked += nearest_first(picked[-1] if picked else start, others)[:chosen["controls"]]
    for text in chosen.get("then", []):
        left = [t for t in tiles if t not in picked and texts[t].startswith(text)]
        if left:
            picked += nearest_first(picked[-1] if picked else start, left)[:1]
    return picked


def expand(step, mem):
    """A step over a grid of tiles (E08 T57, batch E7): `each` names the tiles; a step without a
    walk reads its `record` at each (one step), one with `walk = "each"` walks to each in turn.
    `select` keeps some of the tiles, in the order the hero visits them (chosen_tiles), read when
    the step comes. A record's `row:<table>` field (E08 T68b) reads one table row per tile; a
    step without a walk reads its `note` at each tile too (E08 T68b: E8-6's chests at the
    start).

    E10 T11 (batch GAM-2h): `walk = "hero:<name>"` walks onto that hero's tile as it stands when
    the step comes (hero_target; a computer's hero that moved in its turn)."""
    if "each" not in step:
        return [hero_target(step, mem)]
    tiles = each_tiles(step["each"])
    rest = {k: v for k, v in step.items() if k not in ("each", "select")}
    if "walk" not in step:
        merged = dict(rest)
        merged["record"] = {}
        for x, y in tiles:
            for k, v in substitute(step.get("record", {}), x, y).items():
                if k.startswith("row:"):
                    merged["record"].setdefault(k, {"rows": []})["rows"].append(v)
                else:
                    merged["record"][k] = v
        merged["note"] = {k: v for x, y in tiles
                          for k, v in substitute(step.get("note", {}), x, y).items()}
        return [merged]
    if step["walk"] != "each":
        raise ValueError("a step with `each` walks to each tile (`walk = \"each\"`) or none")
    if "select" in step:
        start = tuple(mem.hero_named(step["hero"])["tile"][:2])
        tiles = chosen_tiles(step["select"], tiles, mem, start)
    return [{**substitute(rest, x, y), "walk": [x, y]} for x, y in tiles]


def hero_target(step, mem):
    """E10 T11: a step whose `walk` is `hero:<name>` with that hero's tile (`[x, y]`, `[x, y, 1]`
    underground) as the hero list holds it now; the step as it is when the hero is on no tile
    (the scenario over: the step is not played)."""
    walk = step.get("walk")
    if not (isinstance(walk, str) and walk.startswith("hero:")):
        return step
    try:
        x, y, z = mem.hero_named(walk[5:])["tile"]
    except KeyError:
        return step
    return {**step, "walk": [x, y] + ([z] if z else [])}


def unmet(recipe, mem):
    """The recipe's `[[require]]` entries the game does not meet (E08 T57, the spec's restart
    rule): each `{ each = {...}, holds = "artifact" }` needs one of its tiles' objects to hold
    an artifact by its word; since E08 T120 (batch E13's draws) each `{ any = [[x, y], ...], bank
    = { gold = <n> | relics_below = <n> } }` one of its banks to meet it (bank_meets)."""
    missing = []
    for need in recipe.get("require", []):
        if "bank" in need:
            if set(need) - {"any", "bank", "what"}:
                raise ValueError(f"`require = {need}`: any, bank and what")
            if not any(bank_meets(mem, t, need["bank"]) for t in need["any"]):
                missing.append(need.get("what", f"{need['any']}: {need['bank']}"))
            continue
        if "monster" in need:
            # E10 T11 (batch GAM-2c): a monster's aggression in a range (its answer: a join for
            # gold needs it above Sy + L + 1, survey E08-battles.md §3.2).
            if set(need) - {"monster", "aggression", "what"}:
                raise ValueError(f"`require = {need}`: monster, aggression and what")
            if not aggression_meets(mem.monster(*[*need["monster"], 0][:3]), need["aggression"]):
                missing.append(need.get("what", f"{need['monster']}: {need['aggression']}"))
            continue
        if need.get("holds") != "artifact":
            raise ValueError(f"`require = {need}`: only holds = \"artifact\", a bank's or a "
                             "monster's")
        if not any(held_artifact(mem.object_at(*t)) is not None for t in each_tiles(need["each"])):
            missing.append(need.get("what", str(need["each"])))
    return missing


RESTARTS = 20  # new games at most until the `require` entries are met
STARTS_TEXT = [""]  # E08 T120: the starts the last start_game took, with each one's misses


def new_game_recipe(recipe, step):
    """E10 T11: the recipe a `new_game` step starts its game by: the recipe's, with the step's
    own `players`, `difficulty` and `gold` over it (since E10 T16 also `start` and `pick`)."""
    return {**recipe, **{k: step[k] for k in ("players", "difficulty", "gold", "start", "pick")
                         if k in step}}


def start_game(game, map_path, recipe, restarts):
    """Starts the map in hot seat as the recipe says (its `players`, `difficulty`, `gold`; the
    difficulty checked in memory) and returns the game's memory (a fresh h3mem.Mem); since E08
    T57 again, up to RESTARTS times in all, until its draws meet the recipe's `require` (each
    new game that misses added to `restarts`). The batch's first start and, since E09 T3b, each
    `new_game` step. Since E08 T120 (batch E13: "at most five starts, then go on with the last")
    a recipe's `starts = <n>` plays the n-th start whatever its draws (its misses noted too)."""
    difficulty = recipe.get("difficulty", "normal")
    while True:
        game.start(map_path)
        # E08 T79b: `gold = true` gives each player the starting bonus Gold (E17 M5 T8a).
        # E10 T16 (batch GAM-3): `start` each colour's bonus and handicap, `pick` the maps
        # selected in turn, `maps` the shipped maps (their first boxes clicked away).
        to_hot_seat(game, recipe["players"], difficulty, gold=recipe.get("gold", False),
                    starts=recipe.get("start"), pick=recipe.get("pick"),
                    shipped=bool(recipe.get("maps")))
        mem = h3mem.Mem()
        if mem.difficulty() != difficulty:
            raise RuntimeError(f"the game's difficulty is {mem.difficulty()}, not {difficulty}")
        check_handicaps(mem)
        # E08 T57: a new game whose draws miss what the recipe requires is started again.
        missing = unmet(recipe, mem)
        tries = [m for m in restarts]
        STARTS_TEXT[0] = (f"{len(tries) + 1}" + (" (" + "; ".join(
            f"start {k}: {', '.join(m)} missing" for k, m in enumerate(tries, 1)) + ")"
            if tries else ""))
        if not missing:
            return mem
        restarts.append(missing)
        if "starts" in recipe and len(restarts) >= int(recipe["starts"]):
            restarts[-1] = [*missing, "played all the same (the recipe's `starts`)"]
            STARTS_TEXT[0] += f"; start {len(restarts)}: {', '.join(missing)} missing, played"
            return mem
        if len(restarts) >= RESTARTS:
            raise RuntimeError(f"{RESTARTS} new games, none met the recipe's `require`")
        game.stop()


def check_handicaps(mem):
    """E10 T16 (batch GAM-3): the handicaps pressed before Begin (CHOSEN) are the game's once
    begun (game +0x1F6A8, a byte a colour), every colour that plays; nothing without CHOSEN."""
    if not CHOSEN[0]:
        return
    for colour in CHOSEN[0]["colours"]:
        chosen, held = CHOSEN[0]["records"][colour][1], mem.start_record(colour)["handicap"]
        if held != chosen:
            raise RuntimeError(f"{COLOURS[colour]}'s handicap reads {held} in the game, "
                               f"{chosen} in the scenario screen before Begin")


def start_text(mem, colour, part=None):
    """E10 T16 (batch GAM-3): a colour's starting records once begun (h3mem.Mem.start_record):
    `bonus gold (1); handicap mild (1); faction 0; first hero Orrin`, or one part (`bonus`,
    `handicap`, `faction`, `first_hero`); the first hero by name, `none (-1)`."""
    got = mem.start_record(colour)
    hero = got["first_hero"]
    texts = {"bonus": f"{h3drive.code_name('bonus', got['bonus'])} ({got['bonus']})",
             "handicap": f"{h3drive.code_name('handicap', got['handicap'])} ({got['handicap']})",
             "faction": str(got["faction"]),
             "first_hero": mem.hero(hero)["name"] if 0 <= hero < h3mem.HERO_COUNT
             else f"none ({hero})"}
    if part:
        return texts[part]
    return "; ".join(f"{k.replace('_', ' ')} {v}" for k, v in texts.items())


def chosen_text(chosen):
    """E10 T16: the scenario screen's choices read before Begin (CHOSEN): `Rebellion
    (Rebellion.h3m): red bonus artifact, handicap none; …`, the colours that play; `none` when
    the recipe chose nothing."""
    if not chosen:
        return "none"
    return (f"{chosen['name']} ({chosen['file'] or 'no file name'}): "
            + h3drive.starts_text(chosen["records"], chosen["colours"]))


def shipped_template(recipe, name):
    """E10 T16 (batch GAM-3-1, -3-3): the blank results template of a recipe played on shipped
    maps (`maps`, no spec: h3-experiment builds writer maps only), in the specs' templates'
    shape: the title, the maps, the difficulty, the starting choices, then per `[[encounter]]`
    (`id`, `title`, `questions`, `procedure`, `record`: the fields) its section with the
    procedure's steps and the record's fields, `anything odd` last."""
    lines = [f"# {recipe.get('title', name)} — results", "",
             "Maps: the shipped " + ", ".join(f"`{m}`" for m in recipe["maps"])
             + " (the installation's `Maps`; no stamp: not a writer's map). Fill in the blanks "
             "below and keep this file; an agent records the results (`docs/experiments/README.md`).",
             "", f"**Difficulty: {recipe.get('difficulty', 'normal').capitalize()}.** Choose it in "
             "the scenario list before you start.", ""]
    for k, step in enumerate(recipe.get("instructions", []), 1):
        lines.append(f"{k}. {step}")
    for enc in recipe.get("encounter", []):
        questions = ", ".join(enc.get("questions", []))
        lines += ["", f"## {enc['id']} — {enc['title']}" + (f" ({questions})" if questions else ""),
                  ""]
        lines += [f"{k}. {step}" for k, step in enumerate(enc.get("procedure", []), 1)]
        lines += ["", "**Record**", ""]
        lines += [f"- {field}: " for field in [*enc.get("record", []), "anything odd"]]
    return "\n".join(lines) + "\n"


# E08 T139a (batch E15c's save 2): a save from play and its load, in one batch. The main menu's
# Load Game and the load menu's Multiplayer (the shell's recipes' points, shell/advanced.toml);
# the load menu's probes are the shell's (shell/menus.screens.toml).
LOAD_GAME, LOAD_MULTIPLAYER = (645, 192), (649, 180)
SAVED = {}  # a save's name: the day, the current player and the boats' records at the save


def save_game(game, mem, name):
    """A `save = "<name>"` step (E08 T139a, batch E15c): the system options (O) and their Save
    (S; game_save_dialog 0x418160), the name typed over the field's, Return; the message after
    it (GENRLTXT 351) kept and closed. An earlier run's save of that name is removed from the
    run's Games/ first (no overwrite question). Returns the step's observation."""
    games = h3drive.GAME_DIR / "Games"
    for old in games.glob(f"{name}.*"):
        old.unlink()
    game.move(*PARK)
    game.key("o", 1.0)
    game.key("s", 1.5)
    for _ in range(30):
        game.key("BackSpace", 0.02)
    h3drive.run("xdotool", "type", "--delay", "50", name)
    game.key("Return", 1.0)
    obs = {"save": name, "messages": []}
    wait_for(lambda: screen_kind(mem) == "message", "the save's message", 20.0)
    while screen_kind(mem) == "message":
        obs["messages"].append(message_record(mem))
        click_item(game, mem, "ok", None)
        time.sleep(0.5)
    dismiss(game)
    obs["files"] = sorted(p.name for p in games.glob(f"{name}.*"))
    if not obs["files"]:
        raise RuntimeError(f"the save {name} left no file in {games}")
    SAVED[name] = {"day": absolute_day(mem), "player": mem.current_player(),
                   "boats": [boat_text(mem, b) for b in mem.boats()]}
    return obs


def load_game(game, mem, recipe, name):
    """A `load = "<name>"` step (E08 T139a, batch E15c): the game stopped and started again (the
    map left in Maps/), the main menu's Load Game, Multiplayer, Hot Seat with the recipe's names,
    the list's Load (the run's Games/ must hold that save alone: the list's selection is not
    read), the turn's dialogs passed. The save's day, current player and boats' records are
    compared with the loaded game's. Returns the new memory and the step's observation."""
    games = h3drive.GAME_DIR / "Games"
    held = sorted(p.name for p in games.iterdir() if p.is_file())
    if name not in SAVED or [p.split(".")[0] for p in held] != [name]:
        raise RuntimeError(f"`load = {name!r}`: the run's Games/ holds {held or 'nothing'}; a "
                           "load needs the batch's own save of that name alone")
    mem.file.close()
    game.stop()
    game.start(None)
    if "load_game_menu" not in game.screens:
        game.screens.update(tomllib.loads((Path(__file__).parent / "shell" /
                                           "menus.screens.toml").read_text()))
    game.wait("main_menu", 90)
    game.click(*LOAD_GAME, 1.0)
    game.wait("load_game_menu")
    game.click(*LOAD_MULTIPLAYER, 1.0)
    game.wait("multiplayer")
    game.click(*HOT_SEAT, 1.0)
    game.wait("hotseat_names")
    x, y, step = NAME_FIELDS
    for i, player in enumerate(recipe["players"]):
        if i:
            game.click(x, y + step * i, 0.3)
        h3drive.run("xdotool", "type", "--delay", "50", player)
    game.click(*NAMES_OK, 2.0)
    game.move(*PARK)
    time.sleep(1.0)
    game.click(*BEGIN, 1.0)  # the list's Load, where the new game's Begin is
    game.move(*PARK)
    game.wait("turn_dialog", 60)
    dismiss(game)
    mem = h3mem.Mem()
    force_draws(game, recipe.get("rolls"))
    saved = SAVED[name]
    same = [boat_text(mem, b) for b in mem.boats()] == saved["boats"]
    if (absolute_day(mem), mem.current_player()) != (saved["day"], saved["player"]):
        raise RuntimeError(f"the load of {name}: day {absolute_day(mem)}, player "
                           f"{mem.current_player()}, not the save's {saved['day']}, "
                           f"{saved['player']}")
    return mem, {"load": name, "files": held, "messages": [], "boats_as_saved": same}


def prepare(mem, step):
    """E09 T34 (batch TWN-4): what a step writes into the game before it plays: `resources = {
    <colour> = [wood, mercury, ore, sulfur, crystal, gems, gold] }` (player +0x9C), `mana = {
    "<hero>" = <n> }` (a hero's spell points, +0x18: a fugitive's kept points told apart from a
    refill) and `narrow_pool = true` (every free hero type of the pool, game +0x4DF18 -1, marked
    reserved, 0x40, as a map that allows no other: a type freed later is the only one a draw
    finds; survey E09-tavern.md §9's "a map with few free types"; a list of heroes' names leaves
    their types free). Since E09 T64 (batch TWN-7's TWN-7-1) `marks = { "<hero>" = [<town
    index>, …] }` sets a hero's marks of the towns (+0x121) to exactly those ([] clears them).
    Since E10 T11 (batch GAM-2k) `grail = [x, y]` places the Grail there (h3mem.Mem.write_grail:
    a dig on that tile finds it)."""
    if "grail" in step:
        mem.write_grail(*[*step["grail"], 0][:3])
    for name, marks in step.get("marks", {}).items():
        mem.write_visited_towns(any_hero_named(mem, name)["index"], [int(m) for m in marks])
    for colour, amounts in step.get("resources", {}).items():
        if len(amounts) != 7:
            raise ValueError(f"`resources.{colour}`: seven amounts, wood to gold")
        mem.write_resources(COLOURS.index(colour), amounts)
    for name, mana in step.get("mana", {}).items():
        mem.write_mana(any_hero_named(mem, name)["index"], int(mana))
    if narrow := step.get("narrow_pool"):
        # `narrow_pool = ["<name>", ...]` leaves those heroes' types free.
        kept = {any_hero_named(mem, name)["index"] for name in narrow} \
            if isinstance(narrow, list) else set()
        for t, state in enumerate(mem.pool()):
            if state == -1 and t not in kept:
                mem.write_pool_state(t, h3mem.POOL_RESERVED)


def any_hero_named(mem, name):
    """E09 T34: the hero record named `name` among all 156, on the map or not (a hero in a tavern
    or out of the game keeps its record); exactly one."""
    found = [h for h in mem.all_heroes() if h["name"] == name]
    if len(found) != 1:
        raise KeyError(f"{len(found)} hero records named {name!r}")
    return found[0]


def force_draws(game, rolls=None, roll=None):
    """E09 T23 (batch TWN-3): the adventure map's draws forced through xdd.dll (h3drive.ROLLS; the
    runbook's "Forced rolls"): `rolls = { <name> = <value> | "natural" }` makes every later draw
    of each return the value (or be drawn again), `roll = { <name> = <value> | [<a>, <b>, ...] }`
    its next draw (or draws, in order). A command xdd.dll refuses stops the batch."""
    for name, value in (rolls or {}).items():
        if name not in h3drive.ROLLS:
            raise ValueError(f"`rolls`: {name}: the rolls are {', '.join(h3drive.ROLLS)}")
        before = (game.ack() or (0,) * h3drive.ACK_FIELDS)[6]
        game.clock(f"rolls {name} {value}")
        if game.ack(need=True)[6] > before:
            raise RuntimeError(f"xdd.dll refused `rolls {name} {value}`")
    for name, value in (roll or {}).items():
        if name not in h3drive.ROLLS:
            raise ValueError(f"`roll`: {name}: the rolls are {', '.join(h3drive.ROLLS)}")
        game.roll(name, value=value)


def logged_draws(game):
    """E09 T23 (batch TWN-3): the draws xdd.dll logged since the game started (its file `draws`,
    `name value` per line; h3drive.LOGGED), as (name, value) pairs in order; since E09 T34 (batch
    TWN-4) a draw logged with its range (`name value low high`: the taverns' draws) as (name,
    `value of low-high`)."""
    path = Path(game.clock_dir) / "draws"
    if not path.exists():
        return []
    found = []
    for line in path.read_text().splitlines():
        words = line.split()
        if len(words) == 2:
            found.append((words[0], int(words[1])))
        elif len(words) == 4:
            found.append((words[0], f"{words[1]} of {words[2]}-{words[3]}"))
    return found


# E09 T23: the draws logged during the batch's last end-turn step (`turn_draws`).
TURN_DRAWS = []
# E09 T34 (batch TWN-4): the draws logged before the batch's first step (`start_draws`: the
# game's start, its taverns' first fill among them).
START_DRAWS = []


def draws_text(obs, what):
    """E09 T23 (batch TWN-3): the draws logged during the step (`draws`: `garrison_chance_fort 37,
    garrison_sum_1 0, …`, `none`), or those whose name starts with a prefix (`draws:portal`);
    `turn_draws[:<prefix>]` those of the batch's last end-turn step (a later step's record)."""
    prefix = what.split(":", 1)[1] if ":" in what else ""
    drawn = TURN_DRAWS if what.startswith("turn_draws") else START_DRAWS \
        if what.startswith("start_draws") else obs.get("draws", [])
    return ", ".join(f"{n} {v}" for n, v in drawn if n.startswith(prefix)) or "none"


def batch(recipe_path, map_path=None, out=None):
    recipe_path = Path(recipe_path).resolve()
    recipe = tomllib.loads(recipe_path.read_text())
    if recipe.get("maps"):
        # E10 T16 (batch GAM-3-1, -3-3): shipped maps (`maps`, from the installation's Maps/,
        # all copied into the run's Maps/), no spec: the template is the recipe's own.
        if "spec" in recipe or map_path:
            raise SystemExit("a recipe with `maps` (shipped maps) has no `spec` and no --map")
        name = recipe_path.stem
        out = Path(out).resolve() if out else ROOT / "clients" / "out" / "batches" / name
        out.mkdir(parents=True, exist_ok=True)
        return play(recipe, recipe_path, name, out, None,
                    [shipped_map(m) for m in recipe["maps"]], None)
    spec = ROOT / recipe["spec"]
    name = spec.stem
    out = Path(out).resolve() if out else ROOT / "clients" / "out" / "batches" / name
    out.mkdir(parents=True, exist_ok=True)
    # E10 T16 (batch GAM-3): the spec's `[[map.start]]` (each colour's bonus and handicap) are
    # pressed unless the recipe names its own `start`.
    starts = tomllib.loads(spec.read_text()).get("map", {}).get("start")
    if starts and "start" not in recipe:
        recipe["start"] = starts
    if map_path:
        map_path, template = Path(map_path).resolve(), None
    else:
        map_path, template = compile_spec(spec, out, name)
    want = stamp(spec)
    if f"Stamp {want}.".encode() not in gzip.decompress(map_path.read_bytes()):
        raise SystemExit(f"{map_path} is not a build of {spec} (stamp {want}): compile it again")
    beside = map_path.with_name(f"{name}-template.md")
    if template is None and beside.exists() and f"**Stamp `{want}`.**" in beside.read_text():
        # E09 T3b: the template h3-experiment wrote beside the given map, of the same stamp, is
        # the one filled (no build: the engine's workspace may be busy or absent).
        template = beside
    if template is None:
        template = out / f"{name}-template.md"
        compile_spec(spec, out, name)  # the template; the given map stays the one played
    return play(recipe, recipe_path, name, out, spec, map_path, template)


def shipped_map(file_name):
    """E10 T16: a shipped map's path by its file name (the installation's Maps/)."""
    path = ROOT / "original-data" / "install" / "Maps" / file_name
    if not path.is_file():
        raise SystemExit(f"no shipped map {file_name} in {path.parent}")
    return path


def play(recipe, recipe_path, name, out, spec, map_path, template):
    """The batch played (`batch`'s second half, E10 T16): the map (or, a shipped part, the
    maps), its steps, the template filled; a shipped part's template the recipe's own
    (shipped_template)."""
    if template is None:
        template = out / f"{name}-template.md"
        template.write_text(shipped_template(recipe, name))
    values, notes, steps = {}, {}, []
    # E08 T79b: the map's own messages by their text (none known of a shipped map)
    OWN_TEXTS[:] = own_texts(spec) if spec else []
    PLACES.clear()
    PLACES.update(recipe.get("places", {}))  # E08 T100b: the recipe's named places
    log = open(out / "steps.jsonl", "w")
    game = Game(out)
    try:
        restarts = []
        mem = start_game(game, map_path, recipe, restarts)
        name_boats(recipe, mem)  # E08 T139a: the recipe's boats by name
        force_draws(game, recipe.get("rolls"))  # E09 T23: the recipe's, at each new game
        START_DRAWS[:] = logged_draws(game)  # E09 T34
        # The generator reads `mem` at each step's expansion (a closure over this function's
        # variable, not its value at the start): after a `new_game` step the next steps expand
        # with the new game's memory (E09 T3b).
        over = False  # E10 T11: a step ended the scenario (`ended`); none plays until a new game
        for step in (s for step in recipe["step"] for s in expand(step, mem)):
            # E10 T11 (batch GAM-2): after the scenario's end (the won or lost screen) the steps
            # up to the next `new_game` are not played (their fields `not played: the scenario
            # ended`): a reading that ends the game earlier than another leaves them unplayed.
            # E10 T11 (batch GAM-2k): a `score` step plays only after the end (the score screen).
            gone = over and not step.get("new_game") and not step.get("score")
            # E09 T23 (batch TWN-3): a step's forced draws (`rolls`, `roll`) and the date it
            # writes (`date = [month, week, day]`: game +0x1F63E) before it plays, and the draws
            # xdd.dll logs while it plays (`draws`); a new game's after it started.
            if not step.get("new_game") and not gone:
                force_draws(game, step.get("rolls"), step.get("roll"))
                if "date" in step:
                    mem.write_date(*step["date"])
                prepare(mem, step)  # E09 T34: resources, spell points, the narrowed pool
            GAINS.clear()
            GAINS.update(primaries(mem))  # E09 T64: message_gains from the step's start
            drawn = len(logged_draws(game))
            if gone:
                obs = {"skipped": ENDED_SKIP}
            elif step.get("score"):
                # E10 T11 (batch GAM-2k): the won scenario's score screen and the high score's
                # entry (score_step); not played while the scenario goes on.
                if "hero" in step:
                    raise ValueError("a `score` step has no `hero`")
                obs = (score_step(game, mem, step.get("name", "Red"), step["score"]) if over
                       else {"skipped": "not played: the scenario did not end"})
            elif "info" in step:
                # E10 T11 (batch GAM-2f): the scenario's information (scenario_info).
                if "hero" in step:
                    raise ValueError("an `info` step has no `hero`")
                obs = scenario_info(game, mem, step["info"])
                obs["after"] = {"resources": {COLOURS[c]: mem.player(c)["resources"]
                                              for c in range(8) if mem.player(c)["heroes"]}}
            elif step.get("new_game"):
                # E09 T3b (batch TWN-1's games 2 and 3): the game stopped and the map started
                # anew as at the batch's start (a new game, not a load: its draws made again);
                # `record` and `note` as an end-turn step's.
                game.stop()
                mem.file.close()
                # E10 T11 (batch GAM-2h, -2i): a `new_game` step's own `players`, `difficulty`
                # or `gold` start that game so (one name: a single scenario, to_hot_seat).
                mem = start_game(game, map_path, new_game_recipe(recipe, step), restarts)
                name_boats(recipe, mem)
                force_draws(game, recipe.get("rolls"))
                force_draws(game, step.get("rolls"), step.get("roll"))
                if "date" in step:
                    mem.write_date(*step["date"])
                drawn = 0
                obs = {"new_game": True, "player": mem.current_player()}
                if {"players", "difficulty"} & set(step):
                    started = new_game_recipe(recipe, step)
                    obs["started"] = {"players": started["players"],
                                      "difficulty": started.get("difficulty", "normal")}
                obs["after"] = {"resources": {COLOURS[c]: mem.player(c)["resources"]
                                              for c in range(8) if mem.player(c)["heroes"]}}
            elif "save" in step or "load" in step:
                # E08 T139a (batch E15c's save 2): a save from play (save_game) or its load
                # (load_game: the game started again, a new memory); `record` and `note` as an
                # end-turn step's.
                if "hero" in step or ("save" in step and "load" in step):
                    raise ValueError("a `save` or `load` step has no `hero` and does one of them")
                if "save" in step:
                    obs = save_game(game, mem, step["save"])
                else:
                    mem, obs = load_game(game, mem, recipe, step["load"])
                    drawn = 0
                obs["player"] = mem.current_player()
                obs["after"] = {"resources": {COLOURS[c]: mem.player(c)["resources"]
                                              for c in range(8) if mem.player(c)["heroes"]}}
            elif step.get("end_turn"):
                # E08 T79b: the new turn's messages (`messages`, `message_pictures`) and every
                # player's resources after it, for the step's `record` and `note`.
                obs = {"end_turn": True, "messages": [], "message_pictures": []}
                # E10 T5a (batch GAM-1d's GAM-1-7): `only_if = { current = "<colour>" }` ends the
                # turn only while that colour plays (a player eliminated in its own turn: the
                # turn passed at once, or End Turn alone left); else its fields read `not played`.
                only = step.get("only_if")
                if only is not None and (not isinstance(only, dict) or set(only) != {"current"}):
                    raise ValueError(f"an end-turn step's `only_if = {only!r}`: "
                                     "{ current = \"<colour>\" }")
                if only and mem.current_player() != COLOURS.index(only["current"]):
                    obs["skipped"] = (f"not played: {COLOURS[mem.current_player()]} plays, "
                                      f"not {only['current']}")
                    obs["player"] = mem.current_player()
                else:
                    obs["player"] = end_turn(game, mem, obs, step.get("battle"))
                # E08 T110 (batch E12b): `to_day = <n>` ends turns until the recipe's first
                # player's turn of the game's day n (from 1; month, week and day: 28 a month);
                # the messages of every turn passed kept.
                first = COLOURS.index(recipe["players"][0].lower())
                while step.get("to_day") and not obs.get("ended") and not (
                        obs["player"] == first and absolute_day(mem) == int(step["to_day"])):
                    if absolute_day(mem) > int(step["to_day"]):
                        raise RuntimeError(f"`to_day = {step['to_day']}`: day "
                                           f"{absolute_day(mem)} passed it")
                    obs["player"] = end_turn(game, mem, obs)
                obs["after"] = {"resources": {COLOURS[c]: mem.player(c)["resources"]
                                              for c in range(8) if mem.player(c)["heroes"]}}
            elif step.get("screen") == "kingdom":
                # E09 T64 (batch TWN-7's TWN-7-9): the Kingdom Overview (no hero), its `actions`
                # played there; `record` and `note` as a town step's.
                if "hero" in step:
                    raise ValueError("a `screen = \"kingdom\"` step has no `hero`")
                obs = kingdom_step(game, mem, step.get("actions", []))
                obs["after"] = {"resources": {COLOURS[c]: mem.player(c)["resources"]
                                              for c in range(8) if mem.player(c)["heroes"]}}
            elif "town" in step:
                # E09 T34 (batch TWN-4): a town's screen from the town list (no hero), its
                # `actions` played there; `record` and `note` as an end-turn step's, the actions'
                # read right after each.
                if "hero" in step:
                    raise ValueError("a `town` step has no `hero`: it opens the town from the list")
                obs = town_step(game, mem, step["town"], step.get("actions", []))
                obs["after"] = {"resources": {COLOURS[c]: mem.player(c)["resources"]
                                              for c in range(8) if mem.player(c)["heroes"]}}
            elif step.get("read"):
                # E10 T16 (batch GAM-3-1: Rebellion's Red has no hero): nothing clicked, the
                # step's live reads only; `record` and `note` as an end-turn step's.
                if "hero" in step:
                    raise ValueError("a `read` step has no `hero`: it clicks nothing")
                obs = {"read": True, "messages": [], "message_pictures": [],
                       "player": mem.current_player()}
                obs["after"] = {"resources": {COLOURS[c]: mem.player(c)["resources"]
                                              for c in range(8) if mem.player(c)["heroes"]}}
            elif step.get("look"):
                # E08 T100b (batch E11b's E11-16: a turn's start, before a hero is selected): the
                # view centred on a hero's tile by the minimap (nothing selected, nothing else
                # clicked), for the step's live reads and its `dump`; `record` and `note` as an
                # end-turn step's.
                if "hero" in step:
                    raise ValueError("a `look` step has no `hero`: it selects nobody")
                # Its `before:` reads are read before the view moves (a scroll redraws the view:
                # whether it changes a tile's record is what they and the reads after show).
                pre = pre_read(step, {}, mem)
                centre(game, mem, *mem.hero_named(step["look"])["tile"])
                obs = {"look": step["look"], "messages": [], "message_pictures": [], "pre": pre}
                obs["after"] = {"resources": {COLOURS[c]: mem.player(c)["resources"]
                                              for c in range(8) if mem.player(c)["heroes"]}}
            else:
                prepared = None
                if "walk" in step and (step.get("days") or step.get("near")):
                    prepared = ready(game, mem, step["hero"], step["walk"], step.get("days", 0),
                                     step.get("near", False))
                index = select(game, mem, step["hero"])["index"]
                before = snapshot(mem, index)
                pre = pre_read(step, before, mem)
                acts = ("walk", "equip", "screen", "key", "replay", "cast", "puzzle", "dig")
                if sum(k in step for k in acts) > 1 or (
                        ("hint" in step or "popup" in step) and any(k in step for k in acts)):
                    raise ValueError("a step walks, equips, opens a screen, presses a key "
                                     "(E08 T37a, T47a, T68a), reads a hint or popup (E08 T90) "
                                     "or replays the opponents' turn (E08 T100a) or opens the "
                                     "puzzle map or digs (E09 T75)")
                # E08 T68a (batch E8a's E8-3): `only_if = "aboard"` plays the step only while its
                # hero is in a boat (status bit 18); else its fields read `not played`.
                # E08 T100a (batch E11a): `only_if = { at = [x, y] or [x, y, level] }` plays it
                # only while its hero stands there (a row's branch after a jump).
                # E08 T100b (batch E11b's E11-16: W1's tile taken or not): with `at`, `empty =
                # [x, y]` plays it only while no hero stands on that tile (its class not 34),
                # `occupied = [x, y]` only while one does.
                skip, only = None, step.get("only_if")
                if only not in (None, "aboard") and not (
                        isinstance(only, dict) and "at" in only
                        and set(only) <= {"at", "empty", "occupied", "points_at_least"}):
                    raise ValueError(f"`only_if = {only!r}`: \"aboard\" or {{ at = [x, y] }}, "
                                     "with empty = [x, y], occupied = [x, y] or "
                                     "points_at_least = <n>")
                if only == "aboard" and not before["hero"]["status"] & h3mem.IN_BOAT:
                    skip = f"not played: {step['hero']} is not in a boat"
                if isinstance(only, dict):
                    at = [*only["at"], 0][:3]
                    if list(before["hero"]["tile"]) != at:
                        skip = (f"not played: {step['hero']} stands on "
                                f"{','.join(map(str, before['hero']['tile']))}, not "
                                f"{','.join(map(str, at))}")
                    # E08 T120 (batch E13's E13-7): `points_at_least = <n>` plays it only while
                    # the hero has that many points left (a walk the day may not pay).
                    if "points_at_least" in only and not skip \
                            and before["hero"]["points"] < int(only["points_at_least"]):
                        skip = (f"not played: {step['hero']} has {before['hero']['points']} "
                                f"points, fewer than {only['points_at_least']}")
                    for want in ("empty", "occupied"):
                        if want in only and not skip:
                            tile = [*only[want], 0][:3]
                            taken = mem.tile(*tile)["class"] == h3mem.HERO_OBJECT
                            if taken == (want == "empty"):
                                skip = (f"not played: a hero stands on {tile_name(tile)}"
                                        if taken else f"not played: no hero on {tile_name(tile)}")
                if "repeat" in step and "key" not in step:
                    raise ValueError("`repeat` presses a step's `key` again (E08 T100b)")
                if "actions" in step and not {"walk", "screen", "key"} & set(step):
                    # E08 T129b: also a `key` (Space on a War Machine Factory: its hire dialog).
                    raise ValueError("`actions` play in a screen a walk, `screen` or `key` opens")
                if skip:
                    obs = {"hero": step["hero"], "skipped": skip}
                elif "walk" in step:
                    # E08 T100b (batch E11b's E11-16): `walk = "off"` steps onto the hero's first
                    # open neighbour (off_tile), chosen as the step starts.
                    target = off_tile(mem, step["hero"]) if step["walk"] == "off" else step["walk"]
                    picked = None
                    if step["walk"] == "pick":
                        # E08 T120 (batch E13's E13-7, E13-10): the bank the draws chose.
                        target, picked = bank_pick(mem, step["pick"])
                    obs = walk(game, mem, step["hero"], target, step.get("answer"),
                               step.get("battle"), step.get("level_up", "left"),
                               step.get("actions"), step.get("choice"), step.get("once", False),
                               step.get("again_if"), step.get("at_opening"))
                    if picked:
                        obs["pick"] = picked
                    if prepared:
                        # E08 T57: the route set by `ready` makes the first click walk.
                        obs["first_click_walked"] &= not prepared.pop("clicked")
                        obs.update({k: v for k, v in prepared.items() if v})
                elif "hint" in step or "popup" in step:
                    # E08 T90 (batch E10b's E10-10): the mouse on a tile (`hint = [x, y]`: the
                    # status bar's text) and a right click on a tile (`popup = [x, y]`: the
                    # window it shows), in that order; the observations `hint` and `popup`.
                    obs = {"hero": step["hero"]}
                    if "hint" in step and isinstance(step["hint"][0], list):
                        # E08 T110 (batch E12b): several tiles' hints in order (`hints`).
                        obs["hints"] = [{**hint_at(game, mem, *tile), "tile": tile}
                                        for tile in step["hint"]]
                        obs["hint"] = obs["hints"][0]
                    elif "hint" in step:
                        obs["hint"] = hint_at(game, mem, *step["hint"])
                        obs["hints"] = [{**obs["hint"], "tile": step["hint"]}]
                    if "popup" in step and isinstance(step["popup"][0], list):
                        # E08 T139a (batch E15a): several tiles' popups in order (`popups`).
                        obs["popups"] = [{**popup_at(game, mem, *tile), "tile": tile}
                                         for tile in step["popup"]]
                        obs["popup"] = obs["popups"][0]
                    elif "popup" in step:
                        obs["popup"] = popup_at(game, mem, *step["popup"],
                                                dump=step.get("popup_dump"))
                        obs["popup_lines"] = obs["popup"]["lines"]  # E12 T10: `popup:lines`
                elif "key" in step and "repeat" in step:
                    # E08 T100b (batch E11b): the key again and again, a row each (presses).
                    obs = presses(game, mem, step["hero"], step["key"], step["repeat"],
                                  step.get("answer"), step.get("battle"),
                                  step.get("level_up", "left"))
                elif "key" in step:
                    obs = press(game, mem, step["hero"], step["key"], step.get("answer"),
                                step.get("battle"), step.get("level_up", "left"),
                                step.get("actions"))
                elif "replay" in step:
                    obs = replay(game, mem, step["hero"], step["replay"])
                elif "puzzle" in step:
                    # E09 T75 (batch TWN-8b): the Adventure Options' Puzzle Map (puzzle_view).
                    if step["puzzle"] is not True:
                        raise ValueError("`puzzle = true` opens the puzzle map (E09 T75)")
                    obs = puzzle_view(game, mem, step["hero"])
                elif "dig" in step:
                    # E09 T75 (batch TWN-8c): the Adventure Options' Dig or the key D (dig_step).
                    obs = dig_step(game, mem, step["hero"], step["dig"])
                elif "cast" in step:
                    obs = cast_on_map(game, mem, step["hero"], step["cast"])  # E08 T110
                elif "equip" in step:
                    obs = equip(game, mem, step["hero"], step["equip"])
                elif "screen" in step:
                    if step["screen"] != "hero":
                        raise ValueError(f"`screen = {step['screen']!r}`: only \"hero\"")
                    obs = hero_screen(game, mem, step["hero"], step.get("actions", []))
                else:
                    obs = {"hero": step["hero"]}
                obs.update(before=before, after=snapshot(mem, index), pre=pre)
            obs["encounter"] = step.get("encounter")
            obs["draws"] = logged_draws(game)[drawn:]
            if step.get("end_turn"):
                TURN_DRAWS[:] = obs["draws"]
            if step.get("dump"):
                # E08 T68a: the screen after the step (`dump = "<name>"`: <out>/<name>.xwd), for an
                # agent to look at (batch E8a-water's E8-5: what the view draws under the hero).
                game.dump(out / f"{step['dump']}.xwd")
                obs["dump"] = str(out / f"{step['dump']}.xwd")
            # E08 T47a: an action's records and notes were read right after it; the step's
            # after the step.
            obs["record"] = {}
            for done in obs.get("actions", []):
                for field, got in done["record"].items():
                    # E08 T110: the actions' rows of one table all kept, in order, and a `+`
                    # field's values joined.
                    if field.startswith("row:") and field in obs["record"]:
                        obs["record"][field] = obs["record"][field] + got
                    elif field.startswith("+") and field in obs["record"]:
                        obs["record"][field] = f"{obs['record'][field]}; {got}"
                    else:
                        obs["record"][field] = got
                notes.setdefault(step["encounter"], []).extend(done["notes"])
            # E08 T110 (batch E12a's E12-1): a step `skip_quietly = true` that is not played
            # records nothing (a branch of a row that rarely plays).
            quiet = obs.get("skipped") and step.get("skip_quietly")
            for field, got in ({} if quiet else {
                    field: ([[obs["skipped"]]] if field.startswith("row:") else obs["skipped"])
                    if obs.get("skipped") else record_value(obs, field, what, mem)
                    for field, what in step.get("record", {}).items()}).items():
                # E10 T11 (batch GAM-2e): a step's `+` field joins its actions' same field (read
                # in the window, then after the screen closed), as the actions' join each other.
                if field.startswith("+") and field in obs["record"] and not obs.get("skipped"):
                    got = f"{obs['record'][field]}; {got}"
                obs["record"][field] = got
            over = bool(obs.get("ended")) or (over and not step.get("new_game"))
            steps.append(obs)
            log.write(json.dumps(obs) + "\n")
            log.flush()
            print(json.dumps(obs), flush=True)
            for field, got in obs["record"].items():
                # E09 T34 (batch TWN-4a): `<encounter>|<field>` fills another encounter's field
                # (one step's reads serving two rows).
                encounter, plus = step["encounter"], "+" if field.startswith("+") else ""
                # E09 T34: `<encounter>|<field>` fills another encounter's field; since E08
                # T129a only with no space before the `|`, so that a wide table's cell `<row> |
                # <column>` (E08 T37a) stays the step's encounter's (the harness check's).
                head = field[len(plus):].partition("|")[0]
                if "|" in field and not field.startswith("row:") and not head.endswith(" "):
                    encounter, field = field[len(plus):].split("|", 1)
                    field = plus + field
                if obs.get("skipped") and not field.startswith(("row:", "+")) \
                        and (encounter, field) in values:
                    # E08 T100a (batch E11a's E11-8: two branches of a row, one played): a skipped
                    # step leaves a field another step filled.
                    continue
                if field.startswith("row:"):
                    # E08 T68b: rows added to the table whose first column is named so.
                    values.setdefault((encounter, "rows:" + field[4:]), []).extend(got)
                    continue
                if field.startswith("+"):
                    # E08 T57: a field several steps add to, `; ` between (`none` left out).
                    key = (encounter, field[1:])
                    if got != "none" or key not in values:
                        values[key] = got if values.get(key, "none") == "none" \
                            else f"{values[key]}; {got}"
                    continue
                values[(encounter, field)] = got
            for note in ([] if gone else oddities(obs, step.get("expect", {}))):
                notes.setdefault(step["encounter"], []).append(note)
            # E08 T32b2: `note` reads like `record`, under "anything odd" unless it reads `none`
            # (batch E4: a worn artifact, the starting bonus's trap).
            for label, what in ({} if quiet or gone else step.get("note", {})).items():
                if (got := value(obs, what, mem)) != "none":
                    notes.setdefault(step["encounter"], []).append(f"{label}: {got}")
    finally:
        game.stop()
        log.close()
    played = [m for m in restarts if m and m[-1].startswith("played all the same")]
    again = [m for m in restarts if m not in played]
    if played:
        again = again + played[:-1] if len(played) > 1 else again
    header = (f"> Played by the capture harness on {date.today().isoformat()} "
              f"(`clients/capture/h3adv.py batch {shown(recipe_path)}`): "
              "the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; "
              # E10 T11: one player's name plays a single scenario (to_hot_seat).
              + ("a single scenario (Red human, the others the computer's), "
                 if len(recipe["players"]) == 1 else "hot seat, ")
              + f"difficulty {recipe.get('difficulty', 'normal').capitalize()}, "
              # E10 T16: the colours' starting options pressed (`start`, `pick`), shipped maps.
              + (f"the starting options {starts_note(recipe)}" if recipe.get("start")
                 or recipe.get("pick") else
                 f"the starting bonus {'gold' if recipe.get('gold') else 'random'}")
              + ", Show Route on; read from the game's memory."
              + (f" The shipped map(s) {', '.join(recipe['maps'])} (the run's Maps/ holding "
                 "them all)." if recipe.get("maps") else "")
              + (f" Started again {len(again)} time(s) for the recipe's `require` "
                 f"({'; '.join(', '.join(m) for m in again)} missing)." if again else "")
              # E08 T120: the last start the recipe's `starts` played though it missed.
              + (f" The last start missed {', '.join(played[-1][:-1])} too and was played all "
                 "the same (the recipe's `starts`)." if played else "")
              # E09 T3b: the new games the recipe's steps started (batch TWN-1's games 2, 3).
              + (f" The map started anew {games} more time(s) by the recipe's `new_game` steps "
                 "(new games, no save loaded)."
                 if (games := sum(1 for s in steps if s.get("new_game"))) else "")
              # E10 T11: a `new_game` step's own players or difficulty.
              + "".join(f" Game {k + 2}: " + ("a single scenario" if len(g["players"]) == 1
                                              else "hot seat") + f", {g['difficulty']}."
                        for k, g in enumerate(s["started"] for s in steps if s.get("new_game")
                                              and "started" in s))
              # E08 T139a: the saves and loads the recipe's steps made (batch E15c's save 2).
              + (" Saved and loaded again in the batch by the recipe's `save` and `load` steps ("
                 + ", ".join(f"{'saved' if 'save' in s else 'loaded'} {s.get('save', s.get('load'))}"
                             for s in steps if "save" in s or "load" in s) + ")."
                 if any("save" in s or "load" in s for s in steps) else ""))
    filled = fill(Path(template).read_text(), values, notes, header)
    result = out / f"{name}.md"
    result.write_text(filled)
    print(f"batch: {len(steps)} steps; {result}")
    return result


def starts_note(recipe):
    """E10 T16: the header's words for a recipe's `pick` and `start` (each colour's choices)."""
    def one(starts):
        return ", ".join(f"{s['colour']} " + " and ".join(
            f"{s[p]} {'bonus' if p == 'bonus' else 'handicap'}" for p in ("bonus", "handicap")
            if p in s) for s in starts)
    picks = [f"{p['map']} selected" + (f" with {one(p['start'])}" if p.get("start") else "")
             for p in recipe.get("pick", [])]
    return "; then ".join([*picks, *([one(recipe["start"])] if recipe.get("start") else [])])


def records(text):
    """A filled template's record lines: {(section, field or row label): value}, a cell of a
    table of more than one value column under `<label> | <column>` (E08 T37a), a repeated label
    as fill keys it (`<label>#<n>`, E08 T79b)."""
    found, section, recording, columns, seen = {}, None, False, [], {}
    lines = text.splitlines()
    for i, line in enumerate(lines):
        m = re.match(r"## (\S+) ", line)
        cells = table_cells(line)
        if m:
            section, recording, columns = m.group(1), False, []
        elif line.strip() == "**Record**":
            recording = True
        elif recording and (m := re.match(r"- (.+?): ?(.*)$", line)):
            found[(section, m.group(1))] = m.group(2).strip()
        elif recording and cells is not None:
            if i + 1 < len(lines) and TABLE_RULE.fullmatch(lines[i + 1].strip()):
                columns, seen = cells, {}  # the header
            elif not TABLE_RULE.fullmatch(line.strip()) and len(cells) == len(columns) > 1:
                label = repeated(seen, cells[0].strip())  # E08 T79b: as fill keys it
                for j in range(1, len(cells)):
                    found[cell_key(section, label, columns, j)] = cells[j].strip()
    return found


def compare(ours, theirs):
    a, b = records(Path(ours).read_text()), records(Path(theirs).read_text())
    keys = [k for k in a if k in b and (a[k] or b[k])]
    same = 0
    for key in keys:
        if a[key] == b[key]:
            same += 1
            print(f"same      {key[0]} | {key[1]}: {a[key]}")
        else:
            print(f"DIFFERENT {key[0]} | {key[1]}: {a[key]!r} against {b[key]!r}")
    print(f"compare: {same} of {len(keys)} filled records the same")


def learn_button(name, box, dump=None):
    """12 probes on a grid inside the box, relative to its top-left corner; the button must show
    exactly once (on the screen now, or in the dump)."""
    x0, y0, x1, y1 = box
    game = Game(ROOT / "clients" / "out" / "learn")
    pix = h3drive.xwd565(Path(dump).read_bytes()) if dump else game.pixels()
    probes = [(dx, dy, int(pix[y0 + dy, x0 + dx]))
              for dy in np.linspace(4, y1 - y0 - 4, 3).astype(int)
              for dx in np.linspace(6, x1 - x0 - 6, 4).astype(int)]
    screens = h3drive.load_screens()
    screens.setdefault("button", {})[name] = {"size": [x1 - x0, y1 - y0], "probes": probes}
    game.screens = screens
    found = find_button(game, name, pix)
    if found != [(x0, y0)]:
        raise SystemExit(f"the probes find the button at {found}, not only at {(x0, y0)}")
    h3drive.write_screens(screens)
    print(f"button {name}: {len(probes)} probes")


def main(args):
    if len(args) >= 2 and args[0] == "batch":
        opts = dict(zip(args[2::2], args[3::2]))
        if set(opts) - {"--map", "--out"} or len(args) % 2:
            sys.exit(__doc__)
        batch(args[1], opts.get("--map"), opts.get("--out"))
    elif len(args) == 3 and args[0] == "compare":
        compare(args[1], args[2])
    elif len(args) in (3, 4) and args[0] == "learn-button":
        learn_button(args[1], tuple(map(int, args[2].split(","))), *args[3:])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
