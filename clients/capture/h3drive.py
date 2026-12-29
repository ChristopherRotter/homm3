#!/usr/bin/env python3
"""The capture driver (E17 M2 T1, *provisional*; clients/capture/README.md): runs the original
under Wine (after setup.sh), steers it through its menus by fixed coordinates, recognises each
screen by a few probe pixels instead of screenshots, and controls the game's clock through our
xdd.dll (xdd.c: freeze, step, run), so that every frame is taken at an exact game time.

  h3drive.py shot <out.xwd>                 dump the display now (a game must be running)
  h3drive.py learn <screen> [--in x0,y0,x1,y1] [--avoid x0,y0,x1,y1]... [--also <dump.xwd>]...
                                            record the probes of the screen shown now into
                                            screens.toml (numbers only: positions and 5-6-5
                                            values, ADR-0009), from the part of the screen that
                                            tells it from the others (--in, default all), each
                                            probe the same in every --also dump (the screen in
                                            its other states)
  h3drive.py set [<set.toml>] [--out <dir>] [--only <id>]
                                            the situation set (default clients/situations/set.toml)
                                            unattended: for each situation its map (h3-view
                                            situation), its frames in the original, our render
                                            and the masked diff of each frame against the
                                            recorded count; prints one line per frame, writes
                                            <dir>/frames.sha1 (the pixels' digests: two runs
                                            agree when these do), exits 1 on any change
                                            (default <dir>: clients/out/set)
  h3drive.py battle <map.h3m> <out-dir> [--frames <ms,...>] [--key <key>] [--keep]
                                            the common use: start a single scenario on the map,
                                            step the selected hero into the enemy with <key>
                                            (default Right), freeze the clock, find the battle's
                                            opening and dump a frame at each time (milliseconds
                                            after the opening, default 0)

  h3drive.py sequence <map.h3m> <out-dir> [--pre <ms>] [--action <a>]... [--ms <n>] [--screen]
                    [--hot-seat] [--heroes] [--screens] [--fail <roll>]... [--key <key>]
                                            a sequence frame by frame (M2 T3): the opening, the
                                            clock stepped <pre> ms, the actions at the frozen
                                            clock (hex:<n> clicks a hex, click:x,y, move:x,y,
                                            key:<name>, step:<ms>, cast:<k>[:<hex>] casts the
                                            spell at the hero's book's place k, M3 T7a-2a;
                                            aim:<k>:<n> leaves its aim under way, M5 T3b;
                                            roll:<roll>[:fail] forces the roll's next draw to
                                            make it fall or fail, M3 T7b-2b-1, the runbook's
                                            "Forced rolls"; at:<ms> steps 1 ms at a time,
                                            each step read, up to <ms> after the opening before
                                            the actions after it: a battle in progress, M3 T1a;
                                            turn:<side>.<record> steps so until that stack's turn
                                            starts, its time written to <out>/turns.txt),
                                            then <n> steps of 1 ms; after each, the stacks'
                                            animation state read from the game's memory
                                            (h3mem.py) and with --screen a digest of the screen;
                                            writes <out>/states.jsonl and the changes,
                                            <out>/timeline.txt; --hot-seat starts the map in hot
                                            seat (both sides played by the actions, M3 T1a);
                                            --heroes adds the heroes' changes to the timeline
                                            (a hero's cast, M3 T7a-2a); --screens the screen's
                                            changes (where the screen differs from the step
                                            before: the magic animations memory does not show,
                                            M3 T7a-2b); --fail makes every other draw of the
                                            roll fail it (M3 T7b-2b-1); --key steps the hero
                                            into the battle (default Right; Up into a siege's
                                            town, E17 M4 T2b)
  h3drive.py sequences [<sequences.toml>] [--out <dir>] [--only <id>]
                                            the recorded sequences (default
                                            clients/situations/sequences.toml) unattended: each
                                            one's timeline against its recorded one; exits 1 on
                                            any change (default <dir>: clients/out/sequences)
  h3drive.py frames [<sequences.toml>] [--out <dir>] [--only <id>] [--reuse]
                                            the frame check (runbook); `frames` and `set` keep
                                            their kept frames' numbers in situations/kept/
  h3drive.py drawn [--out <dir>] [--only <id>] [--record]
                                            the viewer's frames of every sequence and situation
                                            at the times last kept, without the original (no
                                            Wine): each one's pixels outside its comparison's
                                            fixed masks and, for a sequence, what its other
                                            masks depend on (E17 M6 T6a) against
                                            situations/kept/drawn.txt
                                            (`same`, `CHANGED`, `new`); exits 1 on a
                                            change; --record writes the digests (runbook, "Which
                                            captures a change needs"; default <dir>:
                                            clients/out/drawn)

Library use: `Game` (start, wait, click, key, clock, settled, step_until, dump, stop), the
recipes (`to_scenario`, `into_battle`, `hex_point`), `capture` and `sequence`. Needs numpy,
xdotool, xwd, Xvfb and Wine.
"""

import os
import re
import shutil
import struct
import subprocess
import sys
import time
import tomllib
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
# The instance (E17 M5 T8a): H3_RUN, H3_DISPLAY and WINEPREFIX choose another run directory,
# display and prefix (setup.sh with the same three), so that two captures run side by side;
# without them the one instance as before. Each run ends any game in its own prefix only.
# E17 M5 T8b1, R7-3: the run directory absolute (a relative H3_RUN made a broken drive D:), and
# H3_RUN refused without WINEPREFIX (`instance_fault`): the default prefix is the other
# instance's, so its game would be ended and its drive D: moved here.
GAME_DIR = (Path(os.environ.get("H3_RUN") or ROOT / "original-data" / "wine") / "game").resolve()
# The executable the run starts (E34 M1 T1c): HotA's `h3hota.exe` in its own instance
# (`hota-setup.sh`; the runbook, "HotA"); the GOG `Heroes3.exe` otherwise.
EXE = os.environ.get("H3_EXE", "Heroes3.exe")
# Plain HD (E29 M1 T2, *provisional*; `hd-setup.sh`; the runbook, "HD"): HD's launcher starts, in
# place of the GOG executable, HD's own copy of SoD 3.2 with the pack's name as its argument
# (HD reads its settings file by it). Without the network: HD's crash window sends a report home.
HD_EXE = "_HD3_Data\\Heroes3.exe"
HD_PACK = "<#com_en>"
HD = EXE.lower() == HD_EXE.lower()
COMMAND = ["unshare", "-n", "wine", EXE, HD_PACK] if HD else ["wine", EXE]
SCREENS = HERE / "screens.toml"
DISPLAY = os.environ.get("H3_DISPLAY", ":99")
# The game's own environment (E14 T3a, *provisional*; docs/lanes/rmg/ORACLE.md, "The memory
# record"): with H3_FIXED_ENV set, every Wine command gets only these variables and the
# harness's own H3* ones, PATH fixed, and the game its clock folder by a link of a fixed length
# (CLOCK_LINK). The original's heap layout follows its environment block's size, and a
# sandbox's environment differs per session (its PATH holds a session's folder): that moved the
# random map generator's uninitialised bytes, so the oracle (h3rmg.py) runs with it set.
FIXED_ENV = ("HOME", "TZ", "WINEPREFIX", "WINEDEBUG", "DISPLAY", "ALSA_CONFIG_PATH")
FIXED_PATH = "/usr/local/bin:/usr/bin:/bin"
CLOCK_LINK = GAME_DIR.parent / "clock"
# The clients the harness starts read the player's folder where the working directory has no file
# (E22 M4, `h3_battle_client::folder`): never the settings, keys or saves of whoever runs it, but
# this empty one. The original gets it not (`env`): its environment stays as recorded.
os.environ.setdefault("H3_PLAYER_DIR", str(ROOT / "clients" / "out" / "player"))
# The display's size: the original's, or H3_SIZE's (E29 M1 T2: HD's resolutions, `1024x768`).
WIDTH, HEIGHT = (int(v) for v in os.environ.get("H3_SIZE", "800x600").split("x"))
# Where the battle's recipes park the mouse: the game draws its own cursor, so in the panel, off
# the battlefield, beside the log's item (the layout's [log], compared since M3 T4b-2b-1) and
# below its scroll arrows, more than 50 px from the probes; hovering nothing that shows a hint.
PARK = (618, 593)
# The rolls the harness forces (M3 T7b-2b-1; xdd.c's `sites`, the runbook's "Forced rolls"): by
# name, the draw that makes the roll fall and the one that makes it fail. Each draw happens for
# every stack at its moment, whatever its morale or luck: a forced one goes to the next.
# The draws xdd.dll logs without forcing them (E17 M3 T7c-3, its `logged` sites): Chain
# Lightning's rays turning (`ray_aim`), kept for the frame check (`ray_draws`); since E09 T23
# (batch TWN-3) a neutral town's garrison week (its chance with and without a Fort, the level's
# three draws, the upgrade's) and the Portal of Summoning's draws (the dwelling, its creature),
# read by a recipe's `draws` (h3adv.py; xdd.dll's file `draws`, `name value` per line).
LOGGED = ("ray_aim", "garrison_chance_fort", "garrison_chance", "garrison_sum_1",
          "garrison_sum_2", "garrison_sum_3", "garrison_upgrade", "portal_dwelling",
          "portal_creature",
          # E09 T34 (batch TWN-4): the taverns' draws, each line `name value low high` (the
          # bounds of its random_between): a tavern draw's class and type, a returning hero's slot.
          "tavern_class", "tavern_type", "leave_slot")

ROLLS = {
    "good_morale": (1, 24),  # random(1, 24) <= morale after an action: another turn
    "bad_morale": (1, 12),   # random(1, 12) <= -morale at a pick: the stack freezes
    "fear": (0, 1),          # rand() mod 10 = 0 at a pick, beside Azure Dragons: frightened
    "luck": (1, 24),         # random(1, 24) <= luck as a melee strike starts: a lucky strike
    "shot_luck": (1, 24),    # the same for a shot
    "death_stare": (1, 100),  # random(1, 100) <= 10 per Mighty Gorgon: one creature killed
    "thunderbird": (1, 100),  # random(1, 100) <= 20: the Thunderbird's bolt
    "acid": (1, 100),        # random(1, 100) <= 20: the Rust Dragon's acid damage
    "poison": (1, 100),      # random(1, 100) <= 30: the Wyvern Monarch's Poison
    "stone_gaze": (1, 100),  # random(1, 100) <= 20: the Medusas' and Basilisks' Stone Gaze
    "death_blow": (1, 100),  # random(1, 100) <= 20: the Dread Knights' Death Blow
    # The wall shots' (E17 M4 T2b, design §10.2): a `roll:<name>:<n>` action forces the draw n.
    "wall_damage": (100, 1),  # random(1, 100) against the chances for 0, 1, 2: 100 the most
    "wall_hit": (1, 100),     # random(1, 100) <= the target kind's chance: the aimed one hit
    "wall_miss_tie": (1, 100),  # a miss between two walls equally near: <= 50 the later
    "wall_retarget_tie": (1, 100),  # the next shot's target once its own fell: <= 50 the later
    "catapult_tie": (1, 1),   # random(1, k): the k-th of the weakest walls (automatic aim)
    # Earthquake's (E17 M4 T2c-2): random(1, k) per hit, the k-th standing target with hit points
    # left; `roll:quake_target:<a>,<b>,...` forces one hit's draw after the other.
    "quake_target": (1, 1),
    # The adventure map's weekly and monthly draws (E09 T23, batch TWN-3; survey E09-growth.md
    # §2, §3), forced by a recipe's `roll` and `rolls` (h3adv.py): random(1, 4) = 1 makes the
    # coming week a creature's; its creature rand() mod the eligible count (a value only);
    # random(1, 10) the month's kind (6 to 9 a creature's, 10 the Plague: `falls`); its
    # creature month_creatures[random(0, 11)] (a value only: 1 the Griffin).
    "week_chance": (1, 2),
    "week_creature": (0, 0),
    "month_kind": (10, 1),
    "month_creature": (0, 0),
    # E24 M4 T1a: the names of a normal week and month, random(0, 14) and random(0, 9) (values
    # only: the k-th name of ArrayTxt's records 43 to 57, 32 to 41).
    "week_name": (0, 0),
    "month_name": (0, 0),
}
# How long `turn:` waits for the stack's turn (M3 T7a-2a): a human's stack waiting for an action
# would keep the clock stepping for ever.
TURN_LIMIT = 30000
# The most values `roll:<name>:<a>,<b>,...` queues (xdd.c's QUEUE).
QUEUE = 8
# The fields of xdd.dll's ack (xdd.c's `control`; `Game.ack`).
ACK_FIELDS = 20


class Unreadable(RuntimeError):
    """The display dumped no 5-6-5 screen at any of `xwd_bytes`' tries."""


def xwd565(data):
    """The pixels of an XWD dump of a 16-bit TrueColor display (bytes), as 5-6-5 values; a
    `ValueError` naming the header's fields for any other dump."""
    if len(data) < 100:
        raise ValueError(f"a dump of {len(data)} bytes")
    head = struct.unpack(">25I", data[:100])
    header_size, depth, width, height = head[0], head[3], head[4], head[5]
    byte_order, bytes_per_line, colours = head[7], head[12], head[19]
    if depth != 16 or byte_order != 0 or head[14:17] != (0xF800, 0x7E0, 0x1F):
        masks = " ".join(f"{m:#x}" for m in head[14:17])
        raise ValueError(f"not a little-endian 5-6-5 dump (depth {depth}, byte order "
                         f"{byte_order}, masks {masks}, {width} × {height})")
    start = header_size + 12 * colours
    if len(data) < start + height * bytes_per_line:
        raise ValueError(f"a dump of {len(data)} bytes for {width} × {height} "
                         f"({start + height * bytes_per_line} needed)")
    rows = np.frombuffer(data, np.uint8, height * bytes_per_line, start)
    rows = rows.reshape(height, bytes_per_line)[:, : 2 * width]
    return rows.copy().view("<u2").astype(np.uint16)


def instance_fault():
    """Why this instance must not run (E17 M5 T8b1, R7-3), or None: H3_RUN without WINEPREFIX
    (setup.sh refuses it alike)."""
    if os.environ.get("H3_RUN") and not os.environ.get("WINEPREFIX"):
        return ("H3_RUN is set without WINEPREFIX: the default prefix ~/.wine-h3 is the other "
                "instance's (its game would be ended); set both, as for setup.sh")
    return None


# The game's own disk check (E24 M4 T1a, E27 M2 T7; docs/lanes/map-client/TRAPS.md and the client
# lane's): the main menu's first pass compares the drive's free space with 0x500000 (5 MiB) and
# below it shows GENRLTXT 708 and ends the game (main_menu_proc 0x4FB710, read); the free space
# is read in 32 bits, signed (free_disk_space 0x50C7A0, not read: observed, a disk's free bytes
# between 2 and 4 GiB modulo 4 GiB failed every run). So the free bytes modulo 4 GiB must lie in
# [DISK_CHECK_LOW, DISK_CHECK_HIGH).
DISK_CHECK_LOW, DISK_CHECK_HIGH = 0x500000, 2 ** 31


def disk_check_fault(path=None):
    """Why the game's disk check would end the game, or None (E24 M4 T6, the reviewer's R6-6: a
    run failed only at `main_menu did not appear`, which said nothing of why): the free bytes of
    `path`'s file system (the run directory, the game's drive D: and working directory; which
    drive the game asks is not read), as `df -B1` gives them (statvfs's available blocks), modulo
    4 GiB outside [5 MiB, 2 GiB). The message names a ballast's size that brings them to 1 GiB.
    H3_NO_DISK_CHECK=1 leaves the check out (where the reading would be wrong)."""
    if os.environ.get("H3_NO_DISK_CHECK") == "1":
        return None
    path = GAME_DIR if path is None else Path(path)
    st = os.statvfs(path)
    free = st.f_bavail * st.f_frsize
    read = free % 2 ** 32
    if DISK_CHECK_LOW <= read < DISK_CHECK_HIGH:
        return None
    ballast = (read - 2 ** 30) % 2 ** 32
    fix = (f"a ballast file of {ballast} bytes (`fallocate -l {ballast} <file>` outside the run "
           "directory) brings them to 1 GiB" if ballast < free
           else "free some space (a ballast cannot bring them into the band)")
    return (f"the game's disk check would end the game: {free} free bytes on {path} read as "
            f"{read - 2 ** 32 if read >= 2 ** 31 else read} (32 bits, signed), not from 5 MiB "
            f"to 2 GiB modulo 4 GiB: {fix} (docs/lanes/map-client/TRAPS.md)")


def env():
    # No Wine command of a refused instance runs (E17 M5 T8b1, R7-3).
    fault = instance_fault()
    if fault:
        raise RuntimeError(fault)
    e = dict(os.environ)
    # Wine 9's 32-bit loader crashes at its start where TMPDIR is set (E27 M3 T3b2: the sandbox's
    # TMPDIR=/tmp; `free(): invalid pointer` or a segfault in libc), so no Wine command takes it.
    e.pop("TMPDIR", None)
    e.pop("H3_PLAYER_DIR", None)
    e.setdefault("WINEPREFIX", str(Path.home() / ".wine-h3"))
    # H3_WINEDEBUG (E24 M8 T7a): Wine's channels for a probe's trace (the game's `wine.log` in
    # the run's out folder), e.g. `+dplay,+dplayx,+dpwsockx`; none by default.
    e["WINEDEBUG"] = os.environ.get("H3_WINEDEBUG", "-all")
    e["DISPLAY"] = DISPLAY
    if os.environ.get("H3_FIXED_ENV"):
        e = {k: v for k, v in sorted(e.items()) if k in FIXED_ENV or k.startswith("H3")}
        e["PATH"] = FIXED_PATH
    return e


def run(*args, **kw):
    return subprocess.run(args, env=env(), check=True, **kw)


# The panel's hotkeys over the battle, which a `key-down:` may hold (E17 M7 T1c: the viewer's
# still takes only these; `h3_view::keys::BUTTONS`), by xdotool's names.
PANEL_HOTKEYS = ("s", "r", "o", "a", "c", "w", "d", "space")


def let_go(keys, buttons):
    """The keys (xdotool's names) and the mouse buttons (1 left, 3 right) released on the display,
    in that order, whatever the release meets (E17 M7 T4, R1-2: what a failed or killed run
    left down stays down for the next game on the display, as h3map.py's). xdotool's failures are
    ignored: with no display yet nothing is held."""
    for name in keys:
        subprocess.run(["xdotool", "keyup", name], env=env(), check=False, capture_output=True)
    for button in buttons:
        subprocess.run(["xdotool", "mouseup", str(button)], env=env(), check=False,
                       capture_output=True)


# The settings key (setup.sh's): its name holds the registered sign in Windows-1252 (0xAE).
SETTINGS_KEY = ("HKEY_LOCAL_MACHINE\\SOFTWARE\\New World Computing\\"
                "Heroes of Might and Magic\xae III\\1.0")
# The effects volume of a `sound` run (E17 M5 T5b2): any but 0 (play_sample 0x59A210 plays
# nothing at 0); the music's stays 0 (play_music 0x59ACB0 then asks for nothing).
SOUND_VOLUME = 5
# How long `sound_settings` waits for the prefix's wineserver to end (E17 M5 T8b1, R7-9,
# *provisional*: it ends a few seconds after regedit).
WINESERVER_WAIT = 60


def sound_settings(on):
    """The game's effects volume and Wine's audio driver for a run with sound or without (E17 M5
    T5b2): without, setup.sh's (no driver, volume 0), as every capture before."""
    volume = SOUND_VOLUME if on else 0
    reg = GAME_DIR.parent / "sound.reg"
    reg.write_bytes((
        "REGEDIT4\r\n\r\n"
        f"[{SETTINGS_KEY}]\r\n"
        f'"Sound Volume"=dword:{volume:08x}\r\n"Last Sound Volume"=dword:{volume:08x}\r\n\r\n'
        "[HKEY_CURRENT_USER\\Software\\Wine\\Drivers]\r\n"
        f'"Audio"="{"alsa" if on else ""}"\r\n'
    ).encode("cp1252"))
    subprocess.run(["wine", "regedit", str(reg)], env=env(), check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    # At most WINESERVER_WAIT seconds, then this prefix's wineserver is ended (E17 M5 T8b1,
    # R7-9: a process left in the prefix kept the wait going for ever); it saves the registry as
    # it ends.
    try:
        subprocess.run(["wineserver", "-w"], env=env(), check=False, timeout=WINESERVER_WAIT)
    except subprocess.TimeoutExpired:
        print(f"(the prefix's wineserver had not ended {WINESERVER_WAIT} s after the sound "
              "settings: ended with `wineserver -k`)", file=sys.stderr)
        subprocess.run(["wineserver", "-k"], env=env(), check=False)


# Creature Info's level (E17 M6 T4b2b1, design §12.15): the setting's value name (settings_names
# 0x63FF74; option_army_info_level 0x6987C8, 0 to 2). setup.sh leaves it unset (0 at a first run,
# `Settings::CAPTURE`'s); a situation's `army_info` writes it before its run and puts the
# prefix's value back after (`Game.start`, `Game.stop`).
ARMY_INFO = "Combat Army Info Level"

# The grid and the shadows (E17 M6 T4c, design §12.16): an entry's key (0 or 1), the setting's
# value name (settings_names 0x63FF74: Show Combat Grid 0x6987BC, Show Combat Mouse Hex 0x6987C0,
# Combat Shade Level 0x6987C4) and the key that toggles it in a battle (F6 to F8, which the game
# saves at once, as an aim with both shadows on saves the movement shadow off and on again).
# setup.sh leaves them unset (0); an entry's values are written before its run and the prefix's
# put back after (`Game.start`, `Game.stop`), as Creature Info's level.
SHADES = {
    "grid": ("Show Combat Grid", "key:F6"),
    "cursor_shadow": ("Show Combat Mouse Hex", "key:F7"),
    "movement_shadow": ("Combat Shade Level", "key:F8"),
}

# The Auto Combat options a sequence runs at (E17 M6 T5b1, design §12.18): an entry's key (0 or 1)
# and the setting's value name (settings_names 0x63FF74: Combat Auto Creatures 0x698794, Combat
# Auto Spells 0x698798). setup.sh sets Creatures to 1 and leaves Spells unset (0); an entry's
# values are written before its run and the prefix's put back after (`Game.start`, `Game.stop`),
# as the grid's; the viewer reads them from `sequences.toml` (`AutoBoxes`).
AUTO = {
    "auto_creatures": "Combat Auto Creatures",
    "auto_spells": "Combat Auto Spells",
}


def setting_dword(name):
    """A dword of the game's settings key as the prefix's registry holds it (`system.reg`, which
    the wineserver saves as it ends: read after `wineserver -w` or `-k`), or None when it is unset
    (E17 M6 T4b2b1)."""
    reg = Path(env()["WINEPREFIX"]) / "system.reg"
    # Wine writes the key relative to HKLM, each backslash doubled and a character above 0x7F as
    # `\x<hex>`.
    path = SETTINGS_KEY.split("\\", 1)[1].replace("\\", "\\\\").replace("\xae", "\\xae")
    head = f"[{path}]".lower()
    inside = False
    for line in reg.read_text(encoding="utf-8", errors="replace").splitlines():
        if line.startswith("["):
            inside = line.split("]", 1)[0].lower() + "]" == head
        elif inside and line.startswith(f'"{name}"=dword:'):
            return int(line.split(":", 1)[1], 16)
    return None


def set_setting_dword(name, value):
    """Writes a dword of the game's settings key into the prefix's registry, or removes it when
    `value` is None (E17 M6 T4b2b1: Creature Info's level put back as it was), waits for the
    prefix's wineserver to save it, as `sound_settings` does, and reads it back."""
    reg = GAME_DIR.parent / "setting.reg"
    line = f'"{name}"=-' if value is None else f'"{name}"=dword:{value:08x}'
    reg.write_bytes(f"REGEDIT4\r\n\r\n[{SETTINGS_KEY}]\r\n{line}\r\n\r\n".encode("cp1252"))
    subprocess.run(["wine", "regedit", str(reg)], env=env(), check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        subprocess.run(["wineserver", "-w"], env=env(), check=False, timeout=WINESERVER_WAIT)
    except subprocess.TimeoutExpired:
        subprocess.run(["wineserver", "-k"], env=env(), check=False)
    held = setting_dword(name)
    if held != value:
        raise RuntimeError(f"the prefix's registry holds {name} = {held}, not {value} as written")


def view(args):
    """Runs `h3-view` (`args`, the binary first); its own message on a failure (E17 M3 T9b, the
    reviewer: a non-zero exit said no more)."""
    done = subprocess.run(args, capture_output=True, text=True)
    if done.returncode != 0:
        said = (done.stdout + done.stderr).strip().splitlines()[-3:]
        raise RuntimeError(f"`h3-view {args[1]}` failed ({done.returncode}): {' / '.join(said)}")
    return done


def xwd_bytes(check=True):
    """An XWD dump of the display; with `check`, one that reads as a 5-6-5 screen (`xwd565`).
    A dump right after the display starts can fail once (seen in M3 T2's set runs), or come back
    as no 5-6-5 dump (twice in one set run in M3 T5b-2a, between two situations): five tries
    half a second apart, then `Unreadable` naming the last try's fault. A game's first screens
    wait longer (`Game.wait`, M3 T9b-1)."""
    fault = None
    for attempt in range(5):
        if attempt:
            time.sleep(0.5)
        try:
            data = run("xwd", "-root", "-silent", capture_output=True).stdout
        except subprocess.CalledProcessError as err:
            fault = f"xwd exited with {err.returncode}"
            continue
        if not check:
            return data
        try:
            shape = xwd565(data).shape
        except ValueError as err:
            fault = str(err)
            continue
        if shape == (HEIGHT, WIDTH):
            return data
        fault = f"a dump of {shape[1]} × {shape[0]}, not {WIDTH} × {HEIGHT}"
    raise Unreadable(f"the display dumped no 5-6-5 screen in five tries: {fault}")


def load_screens():
    return tomllib.loads(SCREENS.read_text()) if SCREENS.exists() else {}


class Game:
    """One run of the original under Wine with our clock."""

    def __init__(self, out, sound=False, army_info=None, shades=None, frozen=None):
        self.out = Path(out)
        self.out.mkdir(parents=True, exist_ok=True)
        self.clock_dir = self.out / "clock"
        self.seq = 0
        self.screens = load_screens()
        self.proc = None
        # E17 M5 T5b2: the game plays its sounds (an audio device, an effects volume, xdd.dll's
        # samples on the virtual clock), so it waits for them as on a computer with sound.
        self.sound = sound
        # E17 M6 T4b2b1: Creature Info's level the run writes into the registry (`ARMY_INFO`; None
        # leaves it), and the prefix's value `stop` puts back (`army_info_before`, None: unset).
        self.army_info = army_info
        self.army_info_before = None
        self.army_info_set = False
        # E17 M6 T4c: the grid's and the shadows' values the run writes (`shade_values`), and the
        # prefix's that `stop` puts back; E17 M6 T5b1: a sequence's Auto Combat options too
        # (`registry_values`).
        self.shades = dict(shades or {})
        self.shades_before = {}
        # E17 M7 T4 (R1-2): the keys a `key-down:` holds and the buttons a `right:` or a `down:`
        # holds (`act`), which `stop` lets go if the run left them down.
        self.keys_held = set()
        self.right_held = self.left_held = False
        # E27 M1 T2 (h3shell.py): the clock's time from the game's first read, frozen there
        # (xdd.dll's H3FROZEN), or None: real time until the first command, as before.
        self.frozen = frozen

    # -- the process ------------------------------------------------------------------------
    def start(self, map_path=None):
        # The instance checked before anything runs (E17 M5 T8b1, R7-3): H3_RUN with its own
        # prefix (`env` refuses it otherwise), whose drive D: is this run directory (setup.sh's
        # link; else the game would run another instance's directory).
        prefix = Path(env()["WINEPREFIX"])
        drive = prefix / "dosdevices" / "d:"
        if Path(os.path.realpath(drive)) != GAME_DIR:
            said = os.readlink(drive) if drive.is_symlink() else "no link"
            raise RuntimeError(f"the prefix {prefix}'s drive D: is {said}, not the run directory "
                               f"{GAME_DIR}: run setup.sh with the same H3_RUN and WINEPREFIX")
        # The game's disk check before anything runs (E24 M4 T6, the reviewer's R6-6): a run it
        # would end fails here, saying why, not at the main menu's wait.
        # HD switches that check off (E29 M1 T1: its `free_disk_space` hook).
        fault = None if HD else disk_check_fault()
        if fault:
            raise RuntimeError(fault)
        # The display's own Xvfb, its number matched whole (E17 M5 T8b1, R7-4: `:9` matched
        # `:99`'s).
        xvfb = f"(^|/)Xvfb {re.escape(DISPLAY)}( |$)"
        # `-noreset` (E27 M5 T7): an X server resets when its last client leaves, so a run's
        # first `xdotool` right after `wineserver -k` ended the last game could find the display
        # resetting ("Can't open display", five recipes of a closure's replay after a VM restart).
        if subprocess.run(["pgrep", "-f", xvfb], capture_output=True).returncode:
            subprocess.Popen(
                ["Xvfb", DISPLAY, "-screen", "0", f"{WIDTH}x{HEIGHT}x16", "-nolisten", "tcp",
                 "-noreset"],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            time.sleep(1)
        if map_path:
            maps = GAME_DIR / "Maps"
            for old in maps.iterdir():
                if old.is_file():
                    old.unlink()
            # E10 T16 (batch GAM-3-3): a list of maps puts them all into Maps/ (the scenario
            # list's selection then picks one, h3drive.select_map).
            for one in ([map_path] if isinstance(map_path, (str, Path)) else map_path):
                shutil.copy(one, maps / Path(one).name)
        # A game left running (an earlier run's `--keep`, an interrupted batch) takes the display
        # and makes the dumps unreadable: end it first (E17 H2).
        subprocess.run(["wineserver", "-k"], env=env(), check=False)
        # The panel's hotkeys and the buttons a killed run left down (E17 M7 T4, R1-2; as
        # h3map.py's): let go before the game starts, which sees none of it.
        let_go(PANEL_HOTKEYS, (3, 1))
        if self.clock_dir.exists():
            shutil.rmtree(self.clock_dir)
        self.clock_dir.mkdir()
        e = env()
        clock = self.clock_dir.resolve()
        if os.environ.get("H3_FIXED_ENV"):
            # One length whatever the run's out folder (H3_FIXED_ENV, above).
            CLOCK_LINK.unlink(missing_ok=True)
            CLOCK_LINK.symlink_to(clock)
            clock = CLOCK_LINK
        e["H3CLOCK"] = "Z:" + str(clock).replace("/", "\\")
        if self.frozen is not None:
            e["H3FROZEN"] = str(self.frozen)
        sound_settings(self.sound)
        if self.army_info is not None:
            # Read after `sound_settings` waited for the wineserver (the registry saved).
            self.army_info_before = setting_dword(ARMY_INFO)
            self.army_info_set = True
            set_setting_dword(ARMY_INFO, self.army_info)
        for name, value in self.shades.items():
            self.shades_before[name] = setting_dword(name)
            set_setting_dword(name, value)
        if self.sound:
            # Wine's ALSA driver over ALSA's null sink (no sound card in a sandbox): Miles opens
            # its digital driver, so the game plays and waits for its samples (xdd.dll's 6.).
            null = self.clock_dir / "null.conf"
            null.write_text("pcm.!default { type null }\nctl.!default { type hw card 0 }\n")
            e["ALSA_CONFIG_PATH"] = f"/usr/share/alsa/alsa.conf:{null.resolve()}"
            e["H3SOUND"] = "1"
        log = open(self.out / "wine.log", "w")
        if os.environ.get("H3_FIXED_ENV"):
            e = dict(sorted(e.items()))
        self.proc = subprocess.Popen(
            COMMAND, cwd=GAME_DIR, env=e, stdout=log, stderr=log
        )

    def stop(self):
        if instance_fault():  # nothing ran (`env` refused it), and nothing is ended (R7-3)
            return
        subprocess.run(["wineserver", "-k"], env=env(), check=False)
        if self.proc:
            # One `wineserver -k` did not end is killed, not left running, and the error that
            # stopped the run is not hidden (E17 M3 T9b, the reviewer).
            try:
                self.proc.wait(timeout=30)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=30)
        # What the actions left down (E17 M7 T4, R1-2: a capture that failed between a
        # `key-down:` and its `key-up:`, or before `capture` let the buttons go), let go once the
        # game is gone: the display is the next game's. Nothing on a run that ended as it should.
        buttons = [b for b, held in ((3, self.right_held), (1, self.left_held)) if held]
        let_go(sorted(self.keys_held), buttons)
        self.keys_held, self.right_held, self.left_held = set(), False, False
        # Creature Info's level put back as the prefix held it (E17 M6 T4b2b1): also over a
        # `key:F5`, which the game saves into the registry at once (0x475902).
        if self.army_info_set:
            self.army_info_set = False
            set_setting_dword(ARMY_INFO, self.army_info_before)
        # The grid's and the shadows' as the prefix held them (E17 M6 T4c).
        for name, before in self.shades_before.items():
            set_setting_dword(name, before)
        self.shades_before = {}

    # -- the screen ---------------------------------------------------------------------------
    def pixels(self):
        return xwd565(xwd_bytes())

    def dump(self, path):
        data = xwd_bytes()
        Path(path).write_bytes(data)
        return xwd565(data)

    def matches(self, name, pix=None):
        pix = self.pixels() if pix is None else pix
        probes = self.screens[name]["probes"]
        if not probes:  # E17 M3 T9b, the reviewer: `all([])` matched any screen
            raise ValueError(f"the screen `{name}` has no probes (screens.toml)")
        return all(int(pix[y, x]) == v for x, y, v in probes)

    def wait(self, name, timeout=60.0):
        """Waits until the screen `name`'s probes all match (the clock running). A display that
        dumps no 5-6-5 screen counts as the screen not there yet: a game started right after
        another stopped can dump so for longer than `xwd_bytes`' tries (M3 T9a: `set` stopped
        so at a game's first screen; T9b-1). Such a wait says so on stderr; the timeout names
        the last such fault."""
        end = time.monotonic() + timeout
        fault = earlier = None
        while time.monotonic() < end:
            # A game that exited never shows it (E17 M3 T9b, the reviewer).
            if self.proc is not None and self.proc.poll() is not None:
                raise RuntimeError(f"the game exited ({self.proc.returncode}) before the screen "
                                   f"`{name}` (its log: {self.out / 'wine.log'})")
            try:
                matched = self.matches(name)
            except Unreadable as err:
                fault = earlier = err
            else:
                fault = None
                if matched:
                    if earlier:
                        print(f"(the screen `{name}` came after an unreadable display: "
                              f"{earlier})", file=sys.stderr)
                    return
            time.sleep(0.1)
        bad = self.out / f"not-{name}.xwd"
        try:
            bad.write_bytes(xwd_bytes(check=False))
        except Unreadable as err:
            bad = f"none: {err}"
        also = f"; {fault}" if fault else ""
        raise TimeoutError(f"the screen `{name}` did not appear (the display: {bad}{also})"
                           f"{self.crash_note()}")

    def crash_note(self):
        """The game's crash, if Wine logged one, for a timeout's message (E17 M5 T8b1: a crash
        in `rumour_pick_text` 0x4CCF8C on the new-game screen left Wine's crash dialog, which the
        timeout named only as a display of depth 24)."""
        try:
            text = (self.out / "wine.log").read_text(errors="replace")
        except OSError:
            return ""
        for line in text.splitlines():
            if "Unhandled" in line:
                return f"; the game crashed: {line.strip()} (its log: {self.out / 'wine.log'})"
        return ""

    # -- input --------------------------------------------------------------------------------
    def click(self, x, y, settle=0.3):
        run("xdotool", "mousemove", str(x), str(y))
        time.sleep(0.1)
        run("xdotool", "click", "1")
        time.sleep(settle)

    def move(self, x, y):
        run("xdotool", "mousemove", str(x), str(y))

    def key(self, name, settle=0.2):
        run("xdotool", "key", name)
        time.sleep(settle)

    # -- the clock ----------------------------------------------------------------------------
    def ack(self, need=False):
        """xdd.dll's acknowledgement: the command's seq, the clock's time, the game's reads since,
        and (M3 T7b-2b-1) the draws forced, the forced draws pending and the calls redirected, and
        (E17 M4 T3a) the roll commands and forced values it refused, (E17 M5 T4b2b) 1 when the
        clips' clock is the virtual one, (E17 M5 T5b2) the Miles imports hooked and (E17 M5
        T8b1, R7-5) the sample calls the hooks could not follow, (E27 M1 T2) 1 when the Smacker
        clips' clock is the virtual one too, the clips' reads since the command and 1 when
        BinkGetSummary goes through xdd.dll's guard, (E27 M2 T5b2) with sound the clips' sound
        hooks (3: SmackSoundUseMSS and SMACKW32's two timers) and Bink's Miles functions answered
        (11 once the sound started), (E24 M4 T1b1) the generator's seeds set (`seed`),
        (E14 T1b1) the date imports hooked (2 with `H3TIME`, xdd.c's 9.), (E14 T1b2) the
        generator's hooks placed (19 with `H3RMG`, xdd.c's 10.), (E31 T2k) the computer's hooks
        placed (9 with `H3AI`, xdd.c's 12.), (E24 M7 T1b2b) 1 when play_music's entry is
        hooked (with `H3MUSIC`, xdd.c's 13.): ACK_FIELDS, padded with 0; None
        before the first. With `need` (a check reads it once so, R7-10) an error instead of None,
        and one naming a stale xdd.dll (built before xdd.c's last field) for fewer fields."""
        try:
            fields = [int(v) for v in (self.clock_dir / "ack").read_text().split()]
        except (OSError, ValueError):
            fields = []
        if need and len(fields) < 3:
            raise RuntimeError(f"no acknowledgement from xdd.dll in {self.clock_dir}")
        if need and len(fields) < ACK_FIELDS:
            raise RuntimeError(f"xdd.dll acknowledges {len(fields)} fields, not {ACK_FIELDS}: a "
                               f"stale xdd.dll in {GAME_DIR} (setup.sh builds it from xdd.c)")
        return tuple(fields + [0] * (ACK_FIELDS - len(fields))) if len(fields) >= 3 else None

    def seed(self, value, timeout=10.0):
        """Seeds the game's random generator with `value` (E24 M4 T1b1; xdd.c's 8.): the main
        thread's C library seed, set at its next clock read; waits until xdd.dll set it."""
        if not 0 <= value < 2 ** 32:
            raise ValueError(f"a seed of 32 bits, not {value}")
        before = (self.ack(need=True))[15]
        self.seq += 1
        tmp = self.clock_dir / "ctl.tmp"
        tmp.write_text(f"{self.seq} seed {value}\n")
        tmp.replace(self.clock_dir / "ctl")
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            a = self.ack()
            if a and a[0] == self.seq and a[15] > before:
                return
            time.sleep(0.002)
        raise TimeoutError(f"the seed {value} was not set (ack {self.ack()})")

    def roll(self, name, falls=True, count=1, value=None):
        """Forces the next `count` draws of the roll `name` (ROLLS) to make it fall, or fail (M3
        T7b-2b-1), or (E17 M4 T2b) to return `value`; a list of values (E17 M4 T2c-2) forces
        the next draws to return them in order."""
        if isinstance(value, list):
            command = f"roll {name} {','.join(map(str, value))} {len(value)}"
        else:
            draw = ROLLS[name][0 if falls else 1] if value is None else value
            command = f"roll {name} {draw} {count}"
        # A command xdd.dll refuses stops here (E17 M4 T3a): it would force nothing.
        before = (self.ack() or (0,) * ACK_FIELDS)[6]
        self.clock(command)
        if self.ack(need=True)[6] > before:
            raise RuntimeError(f"xdd.dll refused `{command}`")

    def rolls_fail(self, name):
        """Every other draw of the roll `name` fails it (M3 T7b-2b-1)."""
        self.clock(f"rolls {name} {ROLLS[name][1]}")

    def clock(self, command, settle_reads=20, timeout=10.0):
        """Sends a clock command and waits until the game read the clock `settle_reads` times
        after it (idle at the new time). With sound (E17 M5 T5b2) the main thread's reads alone
        count (xdd.dll's 6.) and they must go on growing over three acknowledgements in a row:
        the game's sound thread holds the sound manager's lock in real time, and a main thread
        waiting for it had read the clock 20 times already (`machines`' heal read before its
        first frame was set). Returns the clock's time."""
        self.seq += 1
        tmp = self.clock_dir / "ctl.tmp"
        tmp.write_text(f"{self.seq} {command}\n")
        tmp.replace(self.clock_dir / "ctl")
        end = time.monotonic() + timeout
        need, seen, last = (3 if self.sound else 1), 0, -1
        while time.monotonic() < end:
            a = self.ack()
            if a and a[0] == self.seq:
                # Reads gone back (a Miles call set them to 0) count again from none (E17 M5
                # T8b1, R7-7): three acknowledgements in a row.
                if a[2] < last:
                    seen, last = 0, -1
                if a[2] >= settle_reads and a[2] > last:
                    seen, last = seen + 1, a[2]
                    if seen >= need:
                        return a[1]
            time.sleep(0.002)
        raise TimeoutError(f"the clock did not settle after `{command}` (ack {self.ack()})")

    def settled(self):
        """The display once two dumps in a row agree (Wine may draw a moment after the game)."""
        last = self.pixels()
        for _ in range(20):
            time.sleep(0.02)
            pix = self.pixels()
            if np.array_equal(pix, last):
                return pix
            last = pix
        raise TimeoutError("the display does not settle")

    def step_until(self, name, step_ms=10, limit_ms=20000):
        """Steps the frozen clock by `step_ms` until the screen `name` (or one of a tuple of
        names) shows; returns its time."""
        names = (name,) if isinstance(name, str) else name
        t = None
        for _ in range(limit_ms // step_ms):
            t = self.clock(f"step {step_ms}")
            pix = self.settled()
            if any(self.matches(n, pix) for n in names):
                return t
        bad = self.out / f"not-{names[0]}.xwd"
        self.dump(bad)
        raise TimeoutError(f"the screen `{name}` did not appear within {limit_ms} ms (the display: "
                           f"{bad}){self.crash_note()}")


# -- recipes: the common uses, by fixed coordinates (the menus never move) --------------------
# The scenario list's Show Advanced Options, and its Starting Bonus column's right arrow on the
# first player's row (one row a player, 50 px apart; E17 M5 T8a, read on the screen).
ADVANCED_OPTIONS = (513, 518)
BONUS_RIGHT = (383, 146, 50)


def gold_bonus(game, players=2):
    """Sets the first `players` players' starting bonus to Gold in the scenario list's advanced
    options (E17 M5 T8a, M4's review item 15): a random bonus can give a hero an artifact that
    changes its luck, morale or primary skills for one run (M4 T3b-2's `luck`, `morale`, `bolt`).
    The right arrow goes Random, Artifact, Gold (then Resource where the town allows one); the
    computer's rows change as the human's. Gold changes nothing in a battle.

    The choice is checked in the game's memory (E17 M5 T8b2, R7-8: `h3mem.starting_bonuses`):
    exactly `players` rows Gold and none Artifact or Resource, else the run stops (a lost click
    would have left Artifact). Since E08 T110 (batch E12b's Blue, a town and no hero: no Artifact
    in its row, so Random, Gold, Resource) each row's arrow is clicked until the memory reads
    Gold, at most four times (since E24 M4 T3b1 until the rows read Gold number one more: a row's
    value sits in either of the two arrays)."""
    import h3mem

    game.click(*ADVANCED_OPTIONS, 1.0)
    x, y, step = BONUS_RIGHT
    mem = h3mem.Mem()
    for row in range(players):
        for _ in range(4):
            game.click(x, y + step * row, 0.5)
            # The rows' Gold so far (E24 M4 T3b1: a row's value may sit in either array, a
            # writer's map with three players showed Blue's in the second).
            if h3mem.starting_bonuses(mem).count(h3mem.BONUS_GOLD) == row + 1:
                break
    bonuses = h3mem.starting_bonuses(mem)
    wrong = {h3mem.BONUS_ARTIFACT, h3mem.BONUS_RESOURCE} & set(bonuses)
    if bonuses.count(h3mem.BONUS_GOLD) != players or wrong:
        raise RuntimeError(f"the starting bonuses read {bonuses} (1 Gold, 0 Artifact, 2 Resource, "
                           f"3 Random), not Gold for {players} players: a click was lost")


# E10 T16 (batch GAM-3): the hot seat's handicap on the first row (clients/layouts/shell.toml
# `[scenario.advanced]` `handicap`, id 207 at [110, 151], size [50, 24]: its centre; a row's step
# BONUS_RIGHT's), the scenario list's Show Available Scenarios and its first row's point with the
# rows' step (the shell's `adv-single-maps` recipe, shell/advanced.toml).
HANDICAP_BUTTON = (135, 163, 50)
SCENARIOS_BUTTON = (514, 91)
LIST_ROW = (216, 135, 25)
COLOUR_NAMES = ("red", "blue", "tan", "green", "orange", "purple", "teal", "pink")


def parse_starts(starts):
    """E10 T16: a recipe's or spec's `start` entries (`[[map.start]]`'s shape: `colour`, `bonus`
    "artifact", "gold", "resource" or "random", `handicap` "none", "mild" or "severe", at least
    one of them; a colour named once) as {colour index: {"bonus": code, "handicap": code}} by the
    game's codes (h3mem.BONUS_NAMES, HANDICAP_NAMES)."""
    import h3mem

    found = {}
    for start in starts or []:
        colour = str(start.get("colour", "")).lower()
        if colour not in COLOUR_NAMES:
            raise ValueError(f"start: unknown colour {start.get('colour')!r}")
        if set(start) - {"colour", "bonus", "handicap"}:
            raise ValueError(f"start: unknown keys {sorted(set(start) - {'colour', 'bonus', 'handicap'})}")
        index = COLOUR_NAMES.index(colour)
        if index in found:
            raise ValueError(f"start: {colour} named twice")
        want = {}
        for part, names in (("bonus", h3mem.BONUS_NAMES), ("handicap", h3mem.HANDICAP_NAMES)):
            if part in start:
                if str(start[part]).lower() not in names:
                    raise ValueError(f"start: {colour}'s unknown {part} {start[part]!r}")
                want[part] = names.index(str(start[part]).lower())
        if not want:
            raise ValueError(f"start: {colour} chooses no bonus or handicap")
        found[index] = want
    return found


def choose_starts(game, starts, opened=False):
    """E10 T16 (batch GAM-3): each named colour's starting bonus and handicap pressed in the
    scenario list's advanced options (opened first unless `opened`), generalising `gold_bonus`:
    the colour's row is its place among the colours that play in the selected map
    (`h3mem.scenario_selected`); its bonus's right arrow is clicked until its record reads the
    bonus (at most four clicks: the arrows step modulo 4, skipping Artifact for a colour without a
    hero and Resource under a Random town), its handicap's caption button until it reads the
    handicap (at most three: none, mild, severe; enabled in the hot seat and network play only).
    Every click must change that colour's record and no other's (a disabled button or another
    colour's row stops the run), and every choice is checked in memory at the end
    (`h3mem.scenario_records`). Returns the eight colours' records as read then."""
    import h3mem

    wanted = parse_starts(starts)
    mem = h3mem.Mem()
    if not opened:
        game.click(*ADVANCED_OPTIONS, 1.0)
    rows = h3mem.scenario_selected(mem)["colours"]
    for colour, want in wanted.items():
        name = COLOUR_NAMES[colour]
        if colour not in rows:
            raise RuntimeError(f"start: {name} does not play in the selected map (its colours: "
                               f"{', '.join(COLOUR_NAMES[c] for c in rows)})")
        row = rows.index(colour)
        for part, (x, y, step), at, tries in (("bonus", BONUS_RIGHT, 0, 4),
                                               ("handicap", HANDICAP_BUTTON, 1, 3)):
            if part not in want:
                continue
            for _ in range(tries):
                now = h3mem.scenario_records(mem)
                if now[colour][at] == want[part]:
                    break
                game.click(x, y + step * row, 0.5)
                after = h3mem.scenario_records(mem)
                changed = [c for c in range(8) if after[c] != now[c]]
                if changed != [colour]:
                    raise RuntimeError(
                        f"start: {name}'s {part} button (row {row}) changed "
                        f"{', '.join(COLOUR_NAMES[c] for c in changed) or 'nothing'}: a disabled "
                        "button, a lost click or another colour's row")
    got = h3mem.scenario_records(mem)
    for colour, want in wanted.items():
        read = dict(zip(("bonus", "handicap"), got[colour]))
        if any(read[part] != code for part, code in want.items()):
            raise RuntimeError(f"start: {COLOUR_NAMES[colour]} reads {starts_text({colour: got[colour]})}"
                               f", not {', '.join(f'{p} {code_name(p, c)}' for p, c in want.items())}"
                               " (the arrows skip Artifact without a hero, Resource under a Random "
                               "town)")
    return got


def code_name(part, code):
    """E10 T16: a bonus's or handicap's name by its code (the code itself when out of range)."""
    import h3mem

    names = h3mem.BONUS_NAMES if part == "bonus" else h3mem.HANDICAP_NAMES
    return names[code] if 0 <= code < len(names) else str(code)


def starts_text(records, colours=None):
    """E10 T16: scenario records ({colour: (bonus, handicap)}) as `red bonus artifact, handicap
    none; blue …`, the given colours only (default all of them)."""
    return "; ".join(f"{COLOUR_NAMES[c]} bonus {code_name('bonus', records[c][0])}, handicap "
                     f"{code_name('handicap', records[c][1])}"
                     for c in (records if colours is None else colours))


def select_map(game, file_name):
    """E10 T16 (batch GAM-3-3): selects the map `file_name` in the scenario list: the list shown
    (Show Available Scenarios), its rows clicked from the first until the selected record's shown
    name or file name is the file's (its stem, case ignored; at most eight rows: the run's Maps/
    holds a few), then the advanced options shown (the list hidden). Returns the selection
    (`h3mem.scenario_selected`)."""
    import h3mem

    mem = h3mem.Mem()
    stem = Path(file_name).stem.lower()
    game.click(*SCENARIOS_BUTTON, 1.0)
    x, y, step = LIST_ROW
    seen = []
    for row in range(8):
        game.click(x, y + step * row, 0.6)
        found = h3mem.scenario_selected(mem)
        seen.append(found["name"])
        if stem in ((found["name"] or "").lower(), Path(found["file"] or "").stem.lower()):
            game.click(*ADVANCED_OPTIONS, 1.0)
            return found
    raise RuntimeError(f"select: no row of the scenario list is {file_name} (seen: {seen})")


def to_scenario(game, gold=False, seed=None):
    """From the start to the adventure map of the only map in Maps/ (a single scenario); with
    `gold` (the battle recipes, E17 M5 T8a) every player's starting bonus Gold, else random (a
    number: that many players' rows, E24 M4 T3b1; true: two); with `seed` (E24 M4 T1b1) the
    random generator seeded so just before Begin, so that the new game draws its armies, heroes
    and objects alike in every run."""
    game.wait("main_menu", 90)
    game.click(640, 75, 1.0)  # New Game
    game.wait("new_game_menu")
    game.click(640, 75, 1.0)  # Single Scenario
    game.wait("scenario_list")
    if gold:
        gold_bonus(game, players=2 if gold is True else gold)
    if seed is not None:
        game.seed(seed)
    game.click(497, 553, 1.0)  # Begin
    game.move(700, 300)  # away from the edges: a cursor there scrolls the adventure map
    game.wait("adventure_map", 60)


def hex_point(hex_id):
    """A battle hex's point to click: its box (layouts/battle.toml: left 14 + 44 c, 22 more on
    even rows, top 86 + 42 r), 22 right and 26 down."""
    row, col = divmod(hex_id, 17)
    return 14 + 44 * col + (22 if row % 2 == 0 else 0) + 22, 86 + 42 * row + 26


def sounds(game):
    """The samples xdd.dll saw start (E17 M5 T5b2): (time, channel, length ms, loops) each."""
    try:
        text = (game.clock_dir / "sounds").read_text()
    except OSError:
        return []
    return [tuple(int(v) for v in line.split()) for line in text.splitlines() if line.strip()]


def music(game):
    """The music xdd.dll saw asked for (E24 M7 T1b2b; xdd.c's 13., with `H3MUSIC` in the game's
    environment): (time, name, loops, stop the effects) each, in order; every request, also one
    play_music drops or, without the music's volume, answers with nothing."""
    try:
        text = (game.clock_dir / "music").read_text()
    except OSError:
        return []
    out = []
    for line in text.splitlines():
        t, name, loops, stop = line.split()
        out.append((int(t), name, int(loops), int(stop)))
    return out


def sound_end(sample):
    """When a logged sample (`sounds`) stops playing (E17 M5 T8b1, R7-1): its start plus its
    length times its loops. One that loops until ended (0) counts its first pass, *provisional*:
    the log holds no end (the game ends it) and nothing waits for it to end on its own."""
    t, _, ms, loops = sample
    return t + ms * max(loops, 1)


def sounds_settled(game, quiet=1.5, limit=60.0):
    """Waits, the clock running, until every sample started has played out (`sound_end`) and
    none started for `quiet` seconds (E17 M5 T5b2): with sound the adventure map's turn start
    (hot seat's new day) waits for its samples, and a key pressed meanwhile is lost once the
    clock stops."""
    end, since, seen = time.monotonic() + limit, time.monotonic(), None
    while time.monotonic() < end:
        started = sounds(game)
        ack = game.ack()
        playing = ack is not None and any(sound_end(s) > ack[1] for s in started)
        if playing or len(started) != seen:
            since, seen = time.monotonic(), len(started)
        elif time.monotonic() - since >= quiet:
            return
        time.sleep(0.1)
    raise TimeoutError("the game's sounds never settled")


def after_start_sound(game, shown, heard):
    """The battle's opening with sound (E17 M5 T5b2): `battle_start` shows the battlefield, then
    waits while its start sound plays, at most 10 s (`wait_for_sample` 0x46304B), and only then
    starts its clocks (0x463093); the viewer's time 0 is there, as without sound (no wait). Steps
    the clock to the start sound's end and returns that time. The start sound (E17 M5 T8b1,
    R7-1): of the samples logged after the first `heard` (the log's length before the step into
    the battle), the last started by the screen `shown` that still plays then (`sound_end`), its
    loops counted; none is an error (an earlier sample, the new day's or the walk's, was taken
    for it before), and so is one that loops until ended (the wait then ends at its limit)."""
    ack = game.ack(need=True)
    if ack[8] != 9:
        raise RuntimeError(f"xdd.dll hooked {ack[8]} of Miles' 9 sample imports")
    if ack[9]:
        raise RuntimeError(f"xdd.dll could not follow {ack[9]} sample calls (a file not read as "
                           "a WAV, a handle past its table): their lengths are Miles' own")
    playing = [s for s in sounds(game)[heard:] if s[0] <= shown and sound_end(s) > shown]
    if not playing:
        log = game.clock_dir / "sounds"
        raise RuntimeError(f"no start sound played at the battle's show ({shown}): no sample "
                           f"started since the step into the battle plays then ({log})")
    start = playing[-1]
    if start[3] == 0:
        raise RuntimeError(f"the start sound {start} loops until ended: its end is not logged")
    return game.clock(f"step {sound_end(start) - shown}")


def at_result(mem, states=()):
    """Whether the battle is over, its result window open (E17 M5 T8b1, R7-2): decided in a
    state of `states` or now, or a side retreated or surrendered (the manager's flags)."""
    if any(s["clocks"].get("decided") for s in states):
        return True
    if not mem.manager():
        return False
    outcome = mem.battle_outcome()
    return bool(mem.globals()["decided"] or outcome["retreated"] is not None
                or outcome["surrendered"] is not None)


def check_clips(where):
    """A capture that reached the result window (`at_result`) played its clip from the run's
    `Data/VIDEO.VID` (E17 M5 T8b1, R7-2): setup.sh's empty stand-in (4 bytes) plays none, which
    the viewer draws; an error then, naming `where` (the capture's files)."""
    vid = GAME_DIR / "Data" / "VIDEO.VID"
    size = vid.stat().st_size if vid.exists() else 0
    if size <= 4:
        raise RuntimeError(f"the battle reached its result window, but {vid} holds no clips "
                           f"({size} bytes: setup.sh found no battle-videos.vid; H3_VIDEOS names "
                           f"another); {where}")


def afloat(scenario):
    """Which sides fight from a boat in the scenario file `scenario` (E17 M6 T6b1, CLT-Q5; `h3-view
    situation`'s `afloat`): [False, True] on a ship's deck (Red attacks from the shore), [True,
    True] between two boats, None on land."""
    field = tomllib.loads(Path(scenario).read_text())["scenario"].get("battlefield") or ""
    return {"deck": [False, True], "boats": [True, True]}.get(field.split(":")[-1])


def board(game, boarding):
    """The heroes of a water battlefield board their boats (E17 M6 T6b1, CLT-Q5), in hot seat on
    `h3-view situation`'s map, where each such hero stands south of its empty boat: Red's turn
    (its hero boards when `boarding[0]`), Blue's (when `boarding[1]`), each walking north onto its
    boat (`h3adv.walk`: the boat takes the day's points), then Red's day 2, its hero selected and
    the view centred on it. Returns the tile Red attacks, Blue's, east of Red's: `into_battle`
    clicks it, as batch E8b's E8-11 (observed: the arrow key toward the boat starts no battle
    from the shore; the key's check 0x408ED5, survey `E08-sea.md` §13)."""
    import h3adv
    import h3mem

    mem = h3mem.Mem()
    for side in (0, 1):
        if mem.current_player() != side:
            raise RuntimeError(f"player {side}'s turn expected, not {mem.current_player()}'s")
        name = mem.hero(mem.player(side)["heroes"][0])["name"]
        if boarding[side]:
            x, y, z = mem.hero_named(name)["tile"]
            obs = h3adv.walk(game, mem, name, [x, y - 1, z])
            if not obs["arrived"] or not mem.hero_named(name)["status"] & h3mem.IN_BOAT:
                raise RuntimeError(f"{name} did not board its boat at {(x, y - 1)}")
        h3adv.end_turn(game, mem)
    if mem.current_player() != 0:
        raise RuntimeError("Red's day 2 expected after Blue's turn")
    red = h3adv.select(game, mem, mem.hero(mem.player(0)["heroes"][0])["name"])
    h3adv.centre(game, mem, *red["tile"])
    x, y, z = red["tile"]
    return x + 1, y, z


def into_battle(game, key="Right", walls=None, click=None):
    """From the adventure map: freezes the clock, moves the selected hero with `key` into the
    enemy, or with `click` (E17 M6 T6b1: a tile in the view, the enemy's) by two clicks on it (the
    path, then the walk), and steps the clock to the battle screen (`battle_book` when the acting
    hero's spell book lights its button, M3 T7a-2a). Returns the clock's time at the opening.
    With `walls` (E17 M4 T1b: a siege's `parts`, its 18 picture states, and `gate`) they are
    written into the game's memory once the siege's setup has set its parts' states (some above 0)
    and before the battle screen shows, so that its first frame draws them
    (`h3mem.write_walls`)."""
    game.clock("freeze")
    # The clips' clock is the virtual one (E17 M5 T8b1, R7-2: xdd.dll's 5., the ack's eighth
    # field): else the result window's clip runs in real time while the clock stands.
    if game.ack(need=True)[7] != 1:
        raise RuntimeError("xdd.dll did not point BINKW32.DLL's timeGetTime at the virtual clock "
                           "(the ack's eighth field 0): a clip would run in real time")
    if click is None:
        game.key(key)
    else:
        import h3adv
        import h3mem

        mem = h3mem.Mem()
        for _ in range(2):
            game.click(*h3adv.hover(game, mem, *click), 0.3)
    game.move(*PARK)
    if walls is None:
        return game.step_until(("battle", "battle_book"), 10)
    import h3mem

    mem = None
    for _ in range(2000):
        t = game.clock("step 10")
        pix = game.settled()
        shown = game.matches("battle", pix) or game.matches("battle_book", pix)
        if mem is None:
            mem = h3mem.Mem()
        if any(mem.walls()[0]):
            if shown:
                raise RuntimeError("the battle showed before its walls could be written")
            mem.write_walls(walls["parts"], walls["gate"])
            return game.step_until(("battle", "battle_book"), 10)
    raise TimeoutError("the siege's walls were never set up")


def main(args):
    if not args:
        sys.exit(__doc__)
    if args[0] == "shot" and len(args) == 2:
        Path(args[1]).write_bytes(xwd_bytes())
    elif args[0] == "learn" and len(args) >= 2 and len(args) % 2 == 0:
        boxes = {"--in": [], "--avoid": [], "--also": []}
        for flag, value in zip(args[2::2], args[3::2]):
            if flag == "--also":
                boxes[flag].append(xwd565(Path(value).read_bytes()))
            else:
                boxes[flag].append(tuple(map(int, value.split(","))))
        inside = boxes["--in"][0] if boxes["--in"] else (0, 0, WIDTH - 1, HEIGHT - 1)
        learn(args[1], inside, boxes["--avoid"], boxes["--also"])
    elif args[0] == "battle" and len(args) >= 3:
        battle(args[1], args[2], args[3:])
    elif args[0] == "set":
        sys.exit(run_set(args[1:]))
    elif args[0] == "sequence" and len(args) >= 3:
        sequence_command(args[1], args[2], args[3:])
    elif args[0] == "sequences":
        sys.exit(run_sequences(args[1:]))
    elif args[0] == "frames":
        sys.exit(run_frames(args[1:]))
    elif args[0] == "drawn":
        sys.exit(run_drawn(args[1:]))
    else:
        sys.exit(__doc__)


def learn(name, inside, avoid, also=()):
    """Probes: 12 points of a grid that keep their value over three seconds, away from `avoid`
    and from the cursor (a box around the pointer: the game draws its own cursor)."""
    pointer = run("xdotool", "getmouselocation", "--shell", capture_output=True, text=True)
    pos = dict(line.split("=") for line in pointer.stdout.split())
    px, py = int(pos["X"]), int(pos["Y"])
    avoid = list(avoid) + [(px - 50, py - 50, px + 50, py + 50)]
    shots = []
    for _ in range(4):
        shots.append(xwd565(xwd_bytes()))
        time.sleep(1)
    a = shots[0]
    shots += list(also)
    probes = []
    x0, y0, x1, y1 = inside
    step = max(4, int(((x1 - x0) * (y1 - y0) / 150) ** 0.5))
    for y in range(y0 + step // 2, y1, step):
        for x in range(x0 + step // 2, x1, step):
            if any(ax0 <= x <= ax1 and ay0 <= y <= ay1 for ax0, ay0, ax1, ay1 in avoid):
                continue
            if all(s[y, x] == a[y, x] for s in shots):
                probes.append((x, y, int(a[y, x])))
    # Spread over the screen, preferring distinct values.
    probes.sort(key=lambda p: p[2])
    pick = probes[:: max(1, len(probes) // 12)][:12]
    if len(pick) < 12:  # E17 M3 T9b, the reviewer: a screen of few probes matches others
        sys.exit(f"{name}: {len(pick)} probes found, 12 needed (a larger --in, fewer --avoid)")
    screens = load_screens()
    screens[name] = {"probes": pick}
    write_screens(screens)
    print(f"{name}: {len(pick)} probes")


def write_screens(screens):
    lines = [
        "# The screens the capture driver recognises (E17 M2 T1, *provisional*; h3drive.py learn):",
        "# a screen shows when every probe [x, y, 5-6-5 value] matches. Numbers only (ADR-0009).",
        "# [button.<name>] (M2 T6, h3adv.py learn-button): a button found anywhere on the screen,",
        "# its probes relative to its top-left corner, `size` its width and height.",
    ]
    for name in sorted(screens):
        if name == "button":
            continue
        lines.append(f"\n[{name}]\nprobes = [")
        lines += [f"    [{x}, {y}, {v}]," for x, y, v in screens[name]["probes"]]
        lines.append("]")
    for name, button in sorted(screens.get("button", {}).items()):
        lines.append(f"\n[button.{name}]\nsize = {list(button['size'])}\nprobes = [")
        lines += [f"    [{x}, {y}, {v}]," for x, y, v in button["probes"]]
        lines.append("]")
    SCREENS.write_text("\n".join(lines) + "\n")


def capture(game, map_path, out, frames, key="Right", stacks=None, hot_seat=False, mouse=None,
            walls=None, actions=(), boarding=None):
    """The battle of the map: its opening, then a dump at each time in `frames` (ms after the
    opening, ascending); returns the dumps' paths. With `stacks` (a list; M3 T1b-2) the stacks
    the game's memory holds at each dump (h3mem: the fidgets) are appended to it. With
    `hot_seat` (M3 T3b) the map starts in hot seat, Red and Blue both humans, so that a faster
    stack of Blue's opens idle. With `mouse` (M3 T6c-1) the mouse moves there at the opening, the
    clock frozen, after the first turn started (its cursor, the status line's hint, a stack it
    marks: design §9.9). With `walls` (M4 T1b) a siege's wall states, written before its first
    frame (`into_battle`). With `actions` (E17 M5 T3a: the spell book's stills) the actions after
    the mouse's move, at the frozen clock (`act`). With `boarding` (E17 M6 T6b1: a water
    battlefield's, `afloat`) its heroes board their boats first, in hot seat (`board`)."""
    game.start(map_path)
    if hot_seat:
        import h3adv

        h3adv.to_hot_seat(game, ["Red", "Blue"], gold=True)
    else:
        to_scenario(game, gold=True)
    target = None if boarding is None else board(game, boarding)
    if game.sound:  # E17 M7 T1c: a still with sound, opened as a sequence's (runbook, "Sound")
        sounds_settled(game)
        heard = len(sounds(game))
    t0 = into_battle(game, key, walls, click=target)
    if game.sound:
        t0 = after_start_sound(game, t0, heard)
    if mouse is not None:
        game.move(*mouse)
        time.sleep(0.3)
    for action in actions:
        act(game, action)
    mem = None
    if stacks is not None:
        import h3mem

        mem = h3mem.Mem()
    now, paths = t0, []
    for ms in sorted(frames):
        # At most 100 ms a step (M3 T3a): the game runs one idle step for a longer one (its next
        # time moves to now, 0x496820), so a frame far on would show too few (the outline's
        # pulse, the flags).
        while ms > now - t0:
            now = game.clock(f"step {min(100, ms - (now - t0))}")
        game.settled()
        path = Path(out) / f"t{ms:05d}.xwd"
        game.dump(path)
        paths.append(path)
        if mem is not None:
            stacks.append(mem.stacks())
    # The samples started from the opening to the last frame (E17 M7 T1c): `[ms after the
    # opening, length ms, loops]` each, numbers only.
    if game.sound:
        game.samples = [[t - t0, length, loops] for t, _, length, loops in sounds(game)[heard:]
                        if t >= t0]
        if game.ack(need=True)[9]:
            raise RuntimeError("xdd.dll could not follow a sample call (a file not read as a WAV, "
                               f"a handle past its table; the frames: {out})")
    # The right button an action held (E17 M6 T2a2b1) let go, then the left one a `down:` held
    # (E17 M7 T2: the right's release ends a DEF button's own loop first, clicking it over it).
    if getattr(game, "right_held", False):
        run("xdotool", "mouseup", "3")
        game.right_held = False
    if getattr(game, "left_held", False):
        run("xdotool", "mouseup", "1")
        game.left_held = False
    # A result window reached played its clip (E17 M5 T8b1, R7-2; read with the stacks: every
    # `set` run).
    if mem is not None and at_result(mem):
        check_clips(f"the frames: {out}")
    return paths


def run_set(rest):
    import hashlib

    import h3cap

    opts = {"set": str(ROOT / "clients" / "situations" / "set.toml")}
    if rest and not rest[0].startswith("--"):
        opts["set"], rest = rest[0], rest[1:]
    opts.update(zip(rest[::2], rest[1::2]))
    set_path = Path(opts["set"])
    out = Path(opts.get("--out", ROOT / "clients" / "out" / "set"))
    situations = tomllib.loads(set_path.read_text())["situation"]
    if "--only" in opts:
        situations = [s for s in situations if s["id"] == opts["--only"]]
        only_one(situations, opts["--only"], set_path)
    h3view = str(h3cap.H3VIEW)
    failed, digests = 0, []
    for sit in situations:
        sid, scenario = sit["id"], set_path.parent / sit["scenario"]
        here = out / sid
        here.mkdir(parents=True, exist_ok=True)
        map_path = here / f"{sid}.h3m"
        tile = ["--tile", ",".join(map(str, sit["tile"]))] if "tile" in sit else []
        hot_seat = ["--hot-seat"] if sit.get("hot_seat") else []
        view([h3view, "situation", str(scenario), "--out", str(map_path), *tile, *hot_seat])
        frames = {f["at"]: f for f in sit.get("frame", [])} or {0: {"at": 0}}
        # Where the mouse rests (M3 T6c-1): the situation's point, else the parked one; the
        # viewer draws its cursor and hint there.
        mouse = tuple(sit.get("mouse", PARK))
        walled = walls_args(sit)  # checked before the game starts (E17 M4 T3a)
        level = army_info_level(sit)
        shades = shade_values(sit)
        game, stacks = Game(here, sit.get("sound", False), army_info=level, shades=shades), []
        try:
            # The step into the battle (E17 M4 T1b): a siege's attacker stands south of the
            # town's entrance (`key = "Up"`), any other west of the defender.
            # The actions after the mouse's move (E17 M5 T3a: the spell book opened, a tab or a
            # corner clicked, the mouse over a place).
            # A water battlefield's heroes board their boats first (E17 M6 T6b1).
            paths = capture(game, map_path, here, list(frames), key=sit.get("key", "Right"),
                            stacks=stacks, hot_seat=bool(hot_seat), mouse=mouse,
                            walls=sit.get("walls"), actions=sit.get("actions", ()),
                            boarding=afloat(scenario))
        finally:
            game.stop()
        # Our frame at each time (M3 T1b-2): the battle's idle steps (the outline's pulse) on the
        # original's clock, the original's fidgets taken from its memory, as the frame check does.
        kept = [{"t": at, "frame": p.name, "stacks": st}
                for at, p, st in zip(sorted(frames), paths, stacks)]
        (here / "frames.toml").write_text(frames_toml(kept, mouse, actions=sit.get("actions", ()),
                                                      army_info=level or 0, shades=sit))
        ours = here / "ours.png"  # its record: ours.jsonl (the count boxes' masks)
        # Whose record (E17 M4 T1b): a side's shows its hidden objects (a Tower's mines on the
        # defender's turn in hot seat), a spectator's by default.
        seat = ["--seat", sit["seat"]] if "seat" in sit else []
        view([h3view, "render", str(scenario), "--out", str(ours), "--frames", str(here), *seat,
              *walled])
        changed = False
        for (at, frame), path in zip(sorted(frames.items()), paths):
            # The pixels' digest: an XWD file's colour map holds bytes the X server leaves unset.
            pixels = xwd565(path.read_bytes()).tobytes()
            digests.append(f"{hashlib.sha1(pixels).hexdigest()}  {sid}/{path.name}")
            n = h3cap.diff(path, here / "ours" / f"{path.stem}.png", ours.with_suffix(".jsonl"),
                           sit.get("mask", []), here / f"diff-t{at:05d}.png", quiet=True)
            expected = frame.get("differing")
            verdict = "ok" if n == expected else "CHANGED" if expected is not None else "new"
            failed += verdict != "ok"
            changed |= verdict == "CHANGED"
            print(f"{sid} t={at}: {n} differing (recorded {expected}) {verdict}", flush=True)
        if sit.get("sound"):
            # E17 M7 T1c: the samples a sound still's actions started, against the entry's.
            heard, expected = game.samples, sit.get("samples")
            verdict = "ok" if heard == expected else "CHANGED" if expected is not None else "new"
            failed += verdict != "ok"
            changed |= verdict == "CHANGED"
            print(f"{sid} samples: {heard} (recorded {expected}) {verdict}", flush=True)
        kept_or_not(set_path, "set", sid, here / "frames.toml", changed)
    (out / "frames.sha1").write_text("\n".join(digests) + "\n")
    print(f"set: {len(situations)} situations, {failed} not as recorded; digests {out / 'frames.sha1'}")
    return 1 if failed else 0


def battle(map_path, out, rest):
    frames, key, keep = [0], "Right", False
    i = 0
    while i < len(rest):
        if rest[i] == "--frames":
            frames = [int(t) for t in rest[i + 1].split(",")]
            i += 2
        elif rest[i] == "--key":
            key = rest[i + 1]
            i += 2
        elif rest[i] == "--keep":
            keep, i = True, i + 1
        else:
            sys.exit(__doc__)
    game = Game(out)
    try:
        capture(game, map_path, out, frames, key)
        print(f"battle: frames {sorted(frames)} after the opening in {out}")
    finally:
        if not keep:
            game.stop()


def book_place(k):
    """The screen's centre of the spell book's place k (0 to 11; M3 T7a-2a, design §7.16): row by
    row, the left page first, 78 x 65 each from the dialog's (117, 89) and (333, 89) at (90, 2)."""
    return (246 + 86 * (k % 2) + 216 * (k // 6), 123 + 96 * (k % 6 // 2))


def act(game, action):
    """One action at the frozen clock: hex:<n>, click:x,y, move:x,y, key:<name>, step:<ms>,
    right:x,y (E17 M6 T2a2b1: the right button held down there through the frames),
    right-click:x,y (E17 M6 T4b2b1: the right button pressed there and released), look:x,y and
    cast-button:x,y:<n> (clicks: a stack's stats dialog, its cast button), key-down:<name> and
    key-up:<name> (E17 M7 T1c: a key held across the actions between them), down:x,y (E17 M7
    T2: the left button held down there across the actions after it, let go after the frames),
    cast:<k>[:<hex>] (M3 T7a-2a: the hero's spell book by its key C, its place k, then the target
    hex if the spell takes one), aim:<k>:<n> (E17 M5 T3b: the book's place k, the aim of its
    spell, numbered n in the original, left under way), roll:<name>[:fail|:<n>][:<count>] (M3 T7b-2b-1: the roll's
    next draw falls, or fails; E17 M4 T2b: or is n; its next <count> draws so; ROLLS; E17 M4
    T2c-2: roll:<name>:<a>,<b>,... its next draws a, b, ... in order)."""
    kind, _, arg = action.partition(":")
    if kind == "roll":
        name, _, rest = arg.partition(":")
        how, _, count = rest.partition(":")
        values = how.split(",") if "," in how else None
        if values is not None:
            # At most xdd.c's QUEUE values (E17 M4 T3a).
            if (name not in ROLLS or count or len(values) > QUEUE
                    or not all(v.isdigit() for v in values)):
                raise ValueError(f"`{action}`: the rolls are {', '.join(ROLLS)}; `:<a>,<b>,...` "
                                 f"(at most {QUEUE}) and no count")
            game.roll(name, value=[int(v) for v in values])
            return
        if (name not in ROLLS or not (how in ("", "fail") or how.isdigit())
                or not (count == "" or count.isdigit() and int(count) > 0)):
            raise ValueError(f"`{action}`: the rolls are {', '.join(ROLLS)}; `:fail`, `:<n>` or "
                             "nothing, then `:<count>` (at least 1) or nothing")
        game.roll(name, falls=how != "fail", count=int(count or 1),
                  value=int(how) if how.isdigit() else None)
    elif kind == "aim":
        # E17 M5 T3b: the book's place k clicked, its spell's aim started where the place is (the
        # spell's number after it is the viewer's); the mouse stays there.
        place, _, _ = arg.partition(":")
        if not 0 <= int(place) < 12:
            raise ValueError(f"`{action}`: the book has the places 0 to 11")
        game.key("c", 0.5)
        game.move(*book_place(int(place)))
        time.sleep(0.3)
        game.click(*book_place(int(place)), settle=0.5)
    elif kind == "cast":
        place, _, target = arg.partition(":")
        if not 0 <= int(place) < 12:
            raise ValueError(f"`{action}`: the book has the places 0 to 11")
        game.key("c", 0.5)
        game.move(*book_place(int(place)))
        time.sleep(0.3)
        game.click(*book_place(int(place)), settle=0.5)
        if target:
            game.move(*hex_point(int(target)))
            time.sleep(0.3)
            game.click(*hex_point(int(target)))
        game.move(*PARK)
        time.sleep(0.3)
    elif kind == "hex":
        game.move(*hex_point(int(arg)))
        time.sleep(0.3)
        game.click(*hex_point(int(arg)))
        game.move(*PARK)
        time.sleep(0.3)
    elif kind in ("click", "move", "look", "cast-button"):
        # E17 M6 T2a2b1: `look:x,y` a press on a stack to look at (its stats dialog) and
        # `cast-button:x,y:<n>` the dialog's cast button (n the spell's number, the viewer's) are
        # clicks too.
        x, y = map(int, arg.split(":")[0].split(","))
        (game.move if kind == "move" else game.click)(x, y)
        time.sleep(0.3)
        if kind != "move":
            game.move(*PARK)
            time.sleep(0.3)
    elif kind == "right":
        # E17 M6 T2a2b1: the mouse moved there, then the right button held down through the frames
        # (a popup shows while it is held); `capture` releases it after the last.
        x, y = map(int, arg.split(","))
        game.move(x, y)
        time.sleep(0.3)
        run("xdotool", "mousedown", "3")
        game.right_held = True
        time.sleep(0.5)
    elif kind == "down":
        # E17 M7 T2 (CLT-Q72): the mouse moved there, then the left button held down across the
        # actions after it (a DEF button there runs its own loop while it is held); `capture`
        # lets it go after the last frame, after the right button.
        x, y = map(int, arg.split(","))
        game.move(x, y)
        time.sleep(0.3)
        run("xdotool", "mousedown", "1")
        game.left_held = True
        time.sleep(0.5)
    elif kind == "right-click":
        # E17 M6 T4b2b1 (design §12.15): the mouse moved there, the right button pressed (a hero's
        # window shows while it is held) and released; the mouse stays there.
        x, y = map(int, arg.split(","))
        game.move(x, y)
        time.sleep(0.3)
        run("xdotool", "mousedown", "3")
        time.sleep(0.5)
        run("xdotool", "mouseup", "3")
        time.sleep(0.5)
    elif kind == "key":
        game.key(arg, 0.3)
    elif kind in ("key-down", "key-up"):
        # E17 M7 T1c (CLT-Q71): a key held down across the actions after it, then let go (the
        # display's key repeat off first, so the game sees one key down).
        if kind == "key-down":
            run("xset", "r", "off")
        run("xdotool", "keydown" if kind == "key-down" else "keyup", arg)
        # Noted, so that `Game.stop` lets go of a key the run leaves down (E17 M7 T4, R1-2).
        if kind == "key-down":
            game.keys_held.add(arg)
        else:
            game.keys_held.discard(arg)
        time.sleep(0.3)
    elif kind == "step":
        game.clock(f"step {int(arg)}")
    else:
        raise ValueError(f"unknown action `{action}`")


def union(a, b):
    """The smallest box `[x0, y0, x1, y1]` (x1, y1 exclusive) holding boxes a and b (None: none)."""
    if a is None or b is None:
        return a or b
    return [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]


def changed_box(before, after):
    """The box of the pixels that differ between two screens (None: none)."""
    ys, xs = np.nonzero(before != after)
    if len(xs) == 0:
        return None
    return [int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1]


def timeline(states, heroes=False):
    """The changes of the stacks' group, frame and hex: lines `<ms> <side>.<record> g<group>
    f<frame> h<hex>`, the first state of each stack at the sequence's start; after a time's
    stacks, a change of the magic animation drawn (M3 T3b, design §7.15): `<ms> magic <number>
    f<frame> <side>.<record>...` over the stacks that show it, `<ms> magic -` once none does.
    With `heroes` (M3 T7a-2a: a hero's cast, design §7.16) before the magic line each change of
    a hero's group or frame, `<ms> hero <side> g<group> f<frame>`. A state read with the screen's
    changes (`screens`, M3 T7a-2b) ends its time with `<ms> screen <x0>,<y0>,<x1>,<y1>`, the box
    of the pixels that differ from the step before (x1, y1 exclusive): what memory does not show
    (the at-hex and Armageddon players, the projectiles, design §7.16), numbers only. Before it,
    `<ms> end` once the battle is decided (M3 T8, design §8.2: the result's tune starts then).
    In a siege (E17 M4 T2b, design §10.2), after the heroes, each change of a turret's pose,
    `<ms> turret <k> g<group> f<frame> d<facing>` (k: 0 the keep, 1 the lower tower, 2 the upper),
    and of the walls' picture states, `<ms> walls <18 states> gate <state>`."""
    lines, last, magic, box, ended = [], {}, None, None, False
    for i, state in enumerate(states):
        box = union(box, state.get("changed"))
        if i + 1 < len(states) and states[i + 1]["t"] == state["t"]:
            continue  # a later state at the same time (actions between them) shows instead
        for st in state["stacks"]:
            key = (st["side"], st["record"])
            now = (st["group"], st["frame"], st["hex"])
            if last.get(key) != now:
                lines.append(f"{state['t']} {key[0]}.{key[1]} g{now[0]} f{now[1]} h{now[2]}")
                last[key] = now
        for hero in state["heroes"] if heroes else ():
            key, now = ("hero", hero["side"]), (hero["group"], hero["frame"])
            if last.get(key) != now:
                lines.append(f"{state['t']} hero {hero['side']} g{now[0]} f{now[1]}")
                last[key] = now
        siege = state.get("siege")
        for k, pose in enumerate(siege["turrets"] if siege else ()):
            key = ("turret", k)
            if pose is not None and last.get(key) != pose:
                facing, group, frame = pose
                lines.append(f"{state['t']} turret {k} g{group} f{frame} d{facing}")
                last[key] = pose
        if siege and last.get("walls") != (siege["walls"], siege["gate"]):
            last["walls"] = (siege["walls"], siege["gate"])
            lines.append(f"{state['t']} walls {','.join(map(str, siege['walls']))} "
                         f"gate {siege['gate']}")
        over = [f"{st['side']}.{st['record']}" for st in state["stacks"] if st.get("magic")]
        drawn = state["clocks"].get("magic")
        if over and drawn:
            line = f"magic {drawn[0]} f{drawn[1]} " + " ".join(over)
        else:
            line = "magic -" if magic else None  # erased, or none yet
        if line != magic:
            lines.append(f"{state['t']} {line}")
            magic = line
        if state["clocks"].get("decided") and not ended:
            lines.append(f"{state['t']} end")
            ended = True
        if box is not None:
            lines.append(f"{state['t']} screen " + ",".join(map(str, box)))
            box = None
    return lines


def sequence(game, map_path, out, pre=0, actions=(), ms=1000, screen=False, frames=False,
             hot_seat=False, heroes=False, screens=False, fail=(), key="Right", experience=None,
             wait_idle=False):
    """The battle of the map: its opening, `pre` ms on, the actions, then `ms` steps of 1 ms,
    each followed by the game's state (h3mem); returns the states (times in ms after the
    opening, the clocks relative to it). An action `at:<ms>` (M3 T1a) steps 1 ms at a time, each
    step read, until `<ms>` after the opening, and the actions after it act then: a battle in
    progress; an action `turn:<side>.<record>` steps so until that stack's turn starts (the game
    names it the active stack), the times written to `<out>/turns.txt`. With `hot_seat` the map starts in hot seat, Red and Blue both humans, so the
    actions play both sides. With `frames` (M2 T4b-1) every distinct screen the steps show is
    kept: `<out>/frames/t<ms>.npz` (the whole screen, 5-6-5), its first time and its state in
    `<out>/frames.jsonl`. A screen is distinct by its battlefield and, since M3 T6b, its panel
    (the log's lines and the buttons change there alone), since M3 T6c-2 its cursor too (the
    viewer draws it). With `heroes` (M3 T7a-2a) the timeline has the heroes' changes too; with
    `screens` (M3 T7a-2b) each state the box where the screen changed since the step before
    (`changed`), which the timeline lists. With `fail` (M3 T7b-2b-1) every draw of those rolls
    (ROLLS) fails them but those a `roll:` action forces; a forced draw no roll took fails the
    sequence. `key` steps the hero into the battle (E17 M4 T2b: `Up` into a siege's town). Each
    state holds the hovered dialog item (E17 M4 T3b, `h3mem.Mem.hovered_item`). `experience`
    (E17 M6 T5b2a, `scenario_experience`) maps a player's colour to its hero's experience,
    written into the game's memory on the adventure map before the battle (the map gives none:
    the original would level the hero up for it as the game starts). With `wait_idle` (E17 M6
    T5b2a, an entry's `wait_idle = true`) each action at the frozen clock is followed by a wait
    until the game has read the stopped clock 500 times (idle again): a computer's decision longer
    than the action's settle (Auto Combat's retreat test over 3000 Wolf Riders, its question's
    box drawn after the state was read) is over before the next state is read."""
    import hashlib
    import json

    import h3mem

    # An earlier run's frames are no `--reuse`'s once this one starts (E17 M3 T9b, the reviewer):
    # the new list is written only when the run passed its checks, below.
    if frames:
        (Path(out) / "frames.jsonl").unlink(missing_ok=True)
    game.start(map_path)
    if hot_seat:
        import h3adv

        h3adv.to_hot_seat(game, ["Red", "Blue"], gold=True)
    else:
        to_scenario(game, gold=True)
    if experience:
        write_experience(experience)
    if game.sound:
        sounds_settled(game)
        heard = len(sounds(game))  # the samples before the step into the battle (R7-1)
    t0 = into_battle(game, key)
    if game.sound:
        t0 = after_start_sound(game, t0, heard)
    mem = h3mem.Mem()
    # xdd.dll redirected every roll's and logged draw's call (M3 T7b-2b-1), each checked against
    # the bytes it replaces: the executable is the one read, before the harness writes into its
    # memory or forces a roll (E17 M3 T9b, the reviewer: checked only with forced rolls, after
    # the write).
    rolls = bool(fail) or any(a.startswith("roll:") for a in actions)
    sites = len(ROLLS) + len(LOGGED)
    redirected = game.ack(need=True)[5]
    if redirected != sites:
        raise RuntimeError(f"xdd.dll redirected {redirected} of the {sites} rolls' and "
                           "logged draws' calls (another Heroes3.exe?)")
    # The mouse poll's grid from the opening (M3 T6c-2): the cursor moves at the same times in
    # every run.
    mem.align_mouse_poll(t0)
    for name in fail:
        if name not in ROLLS:
            raise ValueError(f"`fail`: {name}: the rolls are {', '.join(ROLLS)}")
        game.rolls_fail(name)
    now = game.clock(f"step {pre}") if pre else t0
    kept = Path(out) / "frames"
    if frames:
        shutil.rmtree(kept, ignore_errors=True)
        kept.mkdir(parents=True)
    last, before = [None], [None]

    def state(t):
        clocks = mem.globals()
        for k in ("frame_deadline", "idle_step_time"):
            clocks[k] -= t0
        s = {"t": t - t0, "clocks": clocks, "stacks": mem.stacks(), "heroes": mem.battle_heroes()}
        siege = mem.siege()  # E17 M4 T2b: the turrets' poses and the walls' states
        if siege is not None:
            s["siege"] = siege
        # The log's item and entries (M3 T6b): what the frame check compares the viewer's with.
        s["log"] = mem.battle_log()
        if s["log"] is not None:
            s["log"]["at"] -= t0
        # The dialog item the mouse last entered (E17 M4 T3b): which one a move inside it writes
        # no hint for (design §10.2, the status line at a human turn), in `states.jsonl` and
        # `frames.jsonl` only.
        s["hovered"] = mem.hovered_item()
        if screen or frames or screens:
            pix = game.settled()
            s["screen"] = hashlib.sha1(pix.tobytes()).hexdigest()[:12]
            if screens:
                s["changed"] = None if before[0] is None else changed_box(before[0], pix)
                before[0] = pix
            if frames and s["screen"] != last[0]:
                name = f"t{t - t0:05d}.npz"
                if (kept / name).exists():  # the actions changed it at the same time
                    name = f"t{t - t0:05d}b.npz"
                np.savez_compressed(kept / name, screen=pix)
                s["kept"] = name
            last[0] = s["screen"]
        return s

    def step():
        # 500 reads, not 20: under load the computer's turn can start after 20 reads at the new
        # time (its draw read a step late, the runbook's "Traps"); 500 cost about 3 ms a step.
        return game.clock("step 1", settle_reads=500)

    states, turns, stalled = [state(now)], [], None
    for a in actions:
        kind, _, arg = a.partition(":")
        if kind in ("at", "turn"):
            states.append(state(now))  # the state after the actions so far, at their time
            # A turn: the stack named is the active one. (The game names a striker again while
            # it turns back after its attack, before the next stack's turn: M3 T1a.)
            whose = [int(n) for n in arg.split(".")] if kind == "turn" else None
            since = now
            while (states[-1]["clocks"]["active"] != whose if whose
                   else now - t0 < int(arg)):
                if whose and now - since > TURN_LIMIT:  # M3 T7a-2a: another stack waits
                    stalled = (f"`{a}`: no such turn in {TURN_LIMIT} ms; the active stack "
                               f"{states[-1]['clocks']['active']}")
                    break
                now = step()
                states.append(state(now))
            if stalled:
                break
            turns.append(now - t0)
        else:
            act(game, a)
            if wait_idle:
                game.clock("step 0", settle_reads=500, timeout=60.0)
    if not stalled:
        states.append(state(now))
        for _ in range(ms):
            now = step()
            states.append(state(now))
    out = Path(out)
    with open(out / "states.jsonl", "w") as f:
        for s in states:
            f.write(json.dumps(s) + "\n")
    (out / "timeline.txt").write_text("\n".join(timeline(states[1:], heroes)) + "\n")
    (out / "turns.txt").write_text("".join(f"{t}\n" for t in turns))
    if stalled:  # M3 T7a-2b: the files above show how far it came
        raise RuntimeError(f"{stalled} (the states so far: {out / 'states.jsonl'})")
    ack = game.ack(need=True)  # read once for the checks (E17 M5 T8b1, R7-10)
    if rolls and ack[4]:
        raise RuntimeError(f"{ack[4]} forced draws no roll took (the states: "
                           f"{out / 'states.jsonl'})")
    # A forced value outside its call's range was refused, the call's own draw taken (E17 M4
    # T3a): not the sequence asked for.
    if rolls and ack[6]:
        raise RuntimeError(f"xdd.dll refused {ack[6]} forced values or commands (the "
                           f"states: {out / 'states.jsonl'})")
    # A sample the hooks could not follow played for Miles' own length (E17 M5 T8b1, R7-5).
    if game.sound and ack[9]:
        raise RuntimeError(f"xdd.dll could not follow {ack[9]} sample calls (a file not read as "
                           f"a WAV, a handle past its table; the states: {out / 'states.jsonl'})")
    if at_result(mem, states):  # its clip played (R7-2)
        check_clips(f"the states: {out / 'states.jsonl'}")
    if frames:
        with open(out / "frames.jsonl", "w") as f:
            for s in states:
                if "kept" in s:
                    f.write(json.dumps({"frame": s.pop("kept"), **s}) + "\n")
    return states


def scenario_experience(set_path, entry):
    """The experience of each side's hero by its player's colour (E17 M6 T5b2a, design §12.19):
    the scenario's retreat facts (`[scenario.attacker_retreat]`, Red's hero;
    `[scenario.defender_retreat]`, Blue's), those above 0, for `sequence`'s `experience`. A
    sequence on a water battlefield is refused (E17 M6 T6b1: `sequence` boards no boats; the
    capture set's `board` only)."""
    path = set_path.parent / entry["scenario"]
    if afloat(path) is not None:
        raise ValueError(f"{entry['id']}: a ship's deck or two boats are the capture set's only "
                         "(`set`: its heroes board their boats)")
    scenario = tomllib.loads(path.read_text())["scenario"]
    found = {}
    for colour, side in enumerate(("attacker", "defender")):
        value = scenario.get(f"{side}_retreat", {}).get("experience", 0)
        if value:
            found[colour] = value
    return found


def write_experience(experience):
    """Each player's hero's experience (`sequence`'s `experience`, E17 M6 T5b2a), checked: the
    player of a colour has one hero (the situations' maps)."""
    import h3mem

    mem = h3mem.Mem()
    for colour, value in sorted(experience.items()):
        owned = [h for h in mem.heroes() if h["owner"] == colour]
        if len(owned) != 1:
            raise RuntimeError(f"player {colour} has {len(owned)} heroes, not one: no experience "
                               "written")
        mem.write_experience(owned[0]["index"], value)
        if mem.hero(owned[0]["index"])["experience"] != value:
            raise RuntimeError(f"player {colour}'s hero's experience not written")


def sequence_command(map_path, out, rest):
    opts = {"--pre": "0", "--ms": "1000", "--key": "Right"}
    actions, screen, frames, hot_seat, heroes, screens, i = [], False, False, False, False, False, 0
    fail = []
    while i < len(rest):
        if rest[i] == "--action":
            actions.append(rest[i + 1])
            i += 2
        elif rest[i] == "--fail":
            fail.append(rest[i + 1])
            i += 2
        elif rest[i] == "--screen":
            screen, i = True, i + 1
        elif rest[i] == "--hot-seat":
            hot_seat, i = True, i + 1
        elif rest[i] == "--heroes":
            heroes, i = True, i + 1
        elif rest[i] == "--screens":
            screens, i = True, i + 1
        elif rest[i] == "--frames":
            frames, i = True, i + 1
        elif rest[i] in opts:
            opts[rest[i]] = rest[i + 1]
            i += 2
        else:
            sys.exit(__doc__)
    Path(out).mkdir(parents=True, exist_ok=True)
    game = Game(out)
    try:
        sequence(game, map_path, out, int(opts["--pre"]), actions, int(opts["--ms"]), screen,
                 frames, hot_seat, heroes, screens, fail, opts["--key"])
    finally:
        game.stop()
    print(f"sequence: {out}/timeline.txt")


def walls_args(entry):
    """`h3-view render`'s `--walls` for a situation's wall states (E17 M4 T1b): the 18 parts'
    picture states, then the gate's, as the harness writes them into the original; checked
    first (E17 M4 T3a): the original reads a part's picture by its state, so one past its five
    reads another part's or no picture at all."""
    walls = entry.get("walls")
    if walls is None:
        return []
    parts, gate = walls.get("parts"), walls.get("gate")
    if (not isinstance(parts, list) or len(parts) != 18
            or not all(isinstance(p, int) and 0 <= p <= 4 for p in parts)
            or not (isinstance(gate, int) and 0 <= gate <= 3)):
        raise ValueError(f"walls: 18 parts' states 0 to 4 and the gate's 0 to 3, not {walls}")
    return ["--walls", ",".join(map(str, [*parts, gate]))]


def only_one(selected, ident, where):
    """Stops when `--only <ident>` selected nothing (E17 M3 T9b, the reviewer: a typo passed)."""
    if not selected:
        sys.exit(f"--only {ident}: no such entry in {where}")


def situation_args(h3view, set_path, entry, map_path):
    """`h3-view situation`'s command line for a sequence's map (Blue a human too in hot seat)."""
    args = [h3view, "situation", str(set_path.parent / entry["scenario"]), "--out", str(map_path)]
    return args + (["--hot-seat"] if entry.get("hot_seat") else [])


def run_sequences(rest):
    opts = {"set": str(ROOT / "clients" / "situations" / "sequences.toml")}
    if rest and not rest[0].startswith("--"):
        opts["set"], rest = rest[0], rest[1:]
    opts.update(zip(rest[::2], rest[1::2]))
    set_path = Path(opts["set"])
    out = Path(opts.get("--out", ROOT / "clients" / "out" / "sequences"))
    entries = tomllib.loads(set_path.read_text())["sequence"]
    if "--only" in opts:
        entries = [e for e in entries if e["id"] == opts["--only"]]
        only_one(entries, opts["--only"], set_path)
    h3view = str(ROOT / "clients" / "target" / "release" / "h3-view")
    failed = 0
    for e in entries:
        here = out / e["id"]
        here.mkdir(parents=True, exist_ok=True)
        map_path = here / f"{e['id']}.h3m"
        view(situation_args(h3view, set_path, e, map_path))
        game = Game(here, e.get("sound", False), shades=registry_values(e))
        try:
            sequence(game, map_path, here, e.get("pre", 0), e.get("actions", []), e["ms"],
                     hot_seat=e.get("hot_seat", False), heroes=e.get("heroes", False),
                     screens=e.get("screens", False), fail=e.get("fail", ()),
                     key=e.get("key", "Right"), experience=scenario_experience(set_path, e),
                     wait_idle=e.get("wait_idle", False))
        finally:
            game.stop()
        recorded = set_path.parent / e["timeline"]
        got = (here / "timeline.txt").read_text()
        if not recorded.exists():
            verdict = "new"
        else:
            want = recorded.read_text()
            if not e.get("screens"):  # recorded with them in casts.toml (M3 T7b-2b-1: `resist`)
                want = "".join(line for line in want.splitlines(keepends=True)
                               if " screen " not in line)
            verdict = "ok" if got == want else "CHANGED"
        failed += verdict != "ok"
        print(f"{e['id']}: {len(got.splitlines())} changes in {e['ms']} ms {verdict}", flush=True)
    print(f"sequences: {len(entries)}, {failed} not as recorded; timelines under {out}")
    return 1 if failed else 0


def ray_draws(clock_dir):
    """The draws Chain Lightning's rays turned by in the run (E17 M3 T7c-3): `xdd.dll`'s log of
    the `ray_aim` site, in order (numbers only)."""
    path = Path(clock_dir) / "draws"
    if not path.exists():
        return []
    return [int(line.split()[1]) for line in path.read_text().splitlines()
            if line.startswith("ray_aim ")]


def army_info_level(entry):
    """Creature Info's level a situation runs at (E17 M6 T4b2b1): its `army_info` (0 to 2, checked
    before the game starts), else 0 when an action is `key:F5` (the game saves the level it cycles
    to at once: `Game.stop` puts the prefix's back), else None (the prefix's level untouched:
    setup.sh's unset, 0)."""
    level = entry.get("army_info")
    if level is None:
        return 0 if "key:F5" in entry.get("actions", ()) else None
    if level not in (0, 1, 2):
        raise ValueError(f"{entry['id']}: army_info is 0, 1 or 2, not {level}")
    return level


def shade_values(entry):
    """The grid's and the shadows' registry values an entry runs at (E17 M6 T4c, `SHADES`): each
    of its `grid`, `cursor_shadow` and `movement_shadow` (0 or 1, checked before the game starts),
    else 0 when an action presses the option's key (the game saves it at once: `Game.stop` puts
    the prefix's back), else left (the prefix's: setup.sh's unset, 0)."""
    out = {}
    for key, (name, press) in SHADES.items():
        value = entry.get(key)
        if value is None:
            if press in entry.get("actions", ()):
                out[name] = 0
            continue
        if value not in (0, 1):
            raise ValueError(f"{entry['id']}: {key} is 0 or 1, not {value}")
        out[name] = value
    return out


def auto_values(entry):
    """The Auto Combat options' registry values an entry runs at (E17 M6 T5b1, `AUTO`): each of its
    `auto_creatures` and `auto_spells` (0 or 1, checked before the game starts), else left (the
    prefix's: setup.sh's Creatures 1, Spells unset)."""
    out = {}
    for key, name in AUTO.items():
        value = entry.get(key)
        if value is None:
            continue
        if value not in (0, 1):
            raise ValueError(f"{entry['id']}: {key} is 0 or 1, not {value}")
        out[name] = value
    return out


def registry_values(entry):
    """Every registry value an entry's run writes before the game starts and puts back after: the
    grid's and the shadows' (`shade_values`), and a sequence's Auto Combat options
    (`auto_values`, E17 M6 T5b1)."""
    return {**shade_values(entry), **auto_values(entry)}


def frames_toml(kept, mouse=None, rays=(), actions=(), army_info=0, shades=None):
    """The kept frames for `h3-view sequences --frames`: each one's time, file and the stacks the
    original shows fidgeting (group 1: the viewer draws none of its own in a check), and, where
    the original's memory was read for them (the frame check, M3 T3a), its heroes' groups and
    frames (their defeats and victories are drawn from its generator; the flags are the
    viewer's); a situation's mouse first (M3 T6c-1: `h3-view render --frames` draws its cursor,
    hint and marked stack); a sequence's frame the point the original's cursor is drawn at (M3
    T6c-2: its memory, `cursor_at`; the game reads the mouse on a 33 ms grid of its own, design
    §9.10); a frame that replaced another within its millisecond the heroes that one showed
    (`before`, M3 T7c-3); the draws its Chain Lightning's rays turned by (M3 T7c-3: `h3-view
    sequences --frames` draws the same rays); a situation's actions after its mouse's move
    (E17 M5 T3a: the viewer plays them into the spell book); and Creature Info's level it ran at
    when not 0 (E17 M6 T4b2b1: `army_info`, the viewer's default 0), and the grid's and the
    shadows' options of the entry `shades` when not 0 (E17 M6 T4c: `grid`, `cursor_shadow`,
    `movement_shadow`)."""
    out = ["# The original's kept frames (h3drive.py frames): numbers only.", ""]
    if army_info:
        out += [f"army_info = {army_info}", ""]
    for key in SHADES:
        if (shades or {}).get(key):
            out += [f"{key} = {shades[key]}", ""]
    if mouse is not None:
        out += [f"mouse = [{mouse[0]}, {mouse[1]}]", ""]
    if actions:
        out += [f"actions = [{', '.join(repr(a).replace(chr(39), chr(34)) for a in actions)}]", ""]
    if rays:
        out += [f"rays = [{', '.join(str(r) for r in rays)}]", ""]
    for k in kept:
        fidgets = ", ".join(f"[{st['side']}, {st['record']}, {st['group']}, {st['frame']}]"
                            for st in k["stacks"] if st["group"] == 1 and st["count"] > 0)
        out += ["[[frame]]", f"t = {k['t']}", f'file = "{k["frame"]}"', f"fidgets = [{fidgets}]"]
        for field in ("heroes", "before"):
            if field in k:
                heroes = ", ".join(f"[{h['side']}, {h['group']}, {h['frame']}]" for h in k[field])
                out.append(f"{field} = [{heroes}]")
        at = (k.get("clocks") or {}).get("cursor_at")
        if at is not None:
            out.append(f"cursor = [{at[0]}, {at[1]}]")
        out.append("")
    return "\n".join(out)


def run_frames(rest):
    """The frame check (M2 T4b-1, design §7.9): for each recorded sequence, every distinct
    battlefield the original shows (its frames kept by `sequence`), the viewer's frame at the
    same time (`h3-view sequences --frames`) and the masked diff of each pair against the counts
    recorded in the sequence's `frames` file (a line `<ms> <differing> <redraw artifacts>`, then
    ` n<side>.<record>` for each count box masked as its count is not the original's: T5b);
    exits 1 when one changed."""
    import json

    import h3cap

    opts = {"set": str(ROOT / "clients" / "situations" / "sequences.toml")}
    if rest and not rest[0].startswith("--"):
        opts["set"], rest = rest[0], rest[1:]
    reuse = "--reuse" in rest
    rest = [r for r in rest if r != "--reuse"]
    opts.update(zip(rest[::2], rest[1::2]))
    set_path = Path(opts["set"])
    out = Path(opts.get("--out", ROOT / "clients" / "out" / "frames"))
    entries = tomllib.loads(set_path.read_text())["sequence"]
    if "--only" in opts:
        entries = [e for e in entries if e["id"] == opts["--only"]]
        only_one(entries, opts["--only"], set_path)
    h3view = str(ROOT / "clients" / "target" / "release" / "h3-view")
    failed = 0
    for e in entries:
        # A sequence without engine commands (`hover`) is the opening's battle with the mouse
        # over it (M3 T6c-2: the viewer plays it too).
        here = out / e["id"]
        here.mkdir(parents=True, exist_ok=True)
        if not (reuse and (here / "frames.jsonl").exists()):
            map_path = here / f"{e['id']}.h3m"
            view(situation_args(h3view, set_path, e, map_path))
            game = Game(here, e.get("sound", False), shades=registry_values(e))
            try:
                sequence(game, map_path, here, e.get("pre", 0), e.get("actions", []), e["ms"],
                         frames=True, hot_seat=e.get("hot_seat", False), fail=e.get("fail", ()),
                         key=e.get("key", "Right"), experience=scenario_experience(set_path, e),
                     wait_idle=e.get("wait_idle", False))
            finally:
                game.stop()
        kept = [json.loads(line) for line in (here / "frames.jsonl").read_text().splitlines()]
        # A screen the actions replaced within its millisecond (a wait or a defend passes the
        # turn at once: `t<ms>b`) is compared, not the one before it: the viewer draws one
        # moment per millisecond (M3 T1a).
        # Its heroes as the replaced screen showed them go with it (`before`, M3 T7c-3: a cast's
        # first frame is in memory a deadline before the screen shows it).
        for i in range(len(kept) - 1):
            if kept[i + 1]["t"] == kept[i]["t"] and "heroes" in kept[i]:
                kept[i + 1]["before"] = kept[i]["heroes"]
        kept = [k for i, k in enumerate(kept) if i + 1 == len(kept) or kept[i + 1]["t"] != k["t"]]
        (here / "frames.toml").write_text(frames_toml(kept, rays=ray_draws(here / "clock")))
        view([h3view, "sequences", e["id"], "--frames", str(out), "--out", str(here)])
        observation = h3cap.snapshot(here / f"{e['id']}.jsonl")
        # The poses the viewer drew (its `ours.txt`): the count boxes are masked where they show.
        drawn, boxed, texts = ours_drawn(here)
        shutil.rmtree(here / "diff", ignore_errors=True)
        (here / "diff").mkdir()
        # Each line `<ms> <differing> <redraw artifacts among them>` (M3 T1c, h3cap.redraws).
        lines, differing, only_redraws, earlier = [], 0, 0, []
        for k in kept:
            stem = Path(k["frame"]).stem
            cap = np.load(here / "frames" / k["frame"])["screen"]
            ours = h3cap.png565(here / "ours" / f"{stem}.png")
            masked = h3cap.mask(compared_masks("sequences", e, k["t"]), shape=cap.shape)
            # The count boxes masked where the drawn poses show them and where the viewer drew
            # them, unless the entry compares them (`boxes`, E17 M3 T5a): then only those whose
            # count is not the one the original shows (its memory: +0x50 while it is not -1,
            # else +0x4C; design §4.3), the engine's damage being rolled otherwise; listed
            # (` n<side>.<record>`, T5b).
            if e.get("boxes"):
                theirs = {f"{st['side']}.{st['record']}":
                          st["count"] if st.get("shown", -1) == -1 else st["shown"]
                          for st in k["stacks"]}
                other = [(box, record) for box, n, record in boxed[k["t"]]
                         if theirs.get(record) != n]
                boxes, listed = [box for box, _ in other], [record for _, record in other]
            else:
                boxes = (h3cap.boxes_at(observation, drawn[k["t"]])
                         + [box for box, _, _ in boxed[k["t"]]])
                listed = []
            # The log's item (E17 M3 T6b): compared where the original's shows the text the
            # viewer drew (its memory: the item's string), else, where its pixels differ, masked
            # and listed (` log`): a status line's hint (T6c) or a line whose numbers the engine
            # rolled otherwise. (The memory can lag the screen by a step as a turn starts: the
            # pixels then agree, and nothing is listed.)
            theirs_text = (k.get("log") or {}).get("text")
            x, y, w, h = h3cap.log_item()
            log_listed = ((texts.get(stem) is None or texts.get(stem) != theirs_text)
                          and bool((cap[y:y + h, x:x + w] != ours[y:y + h, x:x + w]).any()))
            if log_listed:
                boxes = boxes + [(x, y, x + w, y + h)]
            for x0, y0, x1, y1 in boxes:
                masked[max(y0, 0):max(y1, 0), max(x0, 0):max(x1, 0)] = True
            differ = (cap != ours) & ~masked
            redrawn = h3cap.redraws(cap, ours, differ, earlier)
            n, a = int(differ.sum()), int(redrawn.sum())
            if n:
                h3cap.compare(cap, ours, masked, here / "diff" / f"{stem}.png", redrawn)
                differing += 1
                only_redraws += a == n
            lines.append(f"{k['t']} {n} {a}" + "".join(f" n{r}" for r in listed)
                         + (" log" if log_listed else ""))
            earlier.append(ours)
        got = "\n".join(lines) + "\n"
        (here / "frames.txt").write_text(got)
        recorded = set_path.parent / e.get("frames", f"timelines/{e['id']}-frames.txt")
        if not recorded.exists():
            verdict = "new"
        else:
            verdict = "ok" if got == recorded.read_text() else "CHANGED"
        failed += verdict != "ok"
        print(f"{e['id']}: {len(kept)} frames, {differing} differ outside the masks "
              f"({only_redraws} only by redraw artifacts) {verdict}", flush=True)
        kept_or_not(set_path, "sequences", e["id"], here / "frames.toml", verdict == "CHANGED")
    print(f"frames: {len(entries)} sequences, {failed} not as recorded; under {out}")
    return 1 if failed else 0


def ours_drawn(here):
    """What the viewer drew into a sequence's frames besides their pixels, which the frame check's
    masks depend on: from its `ours.txt`, each frame's poses by its time ({stack id: (group, hex,
    mirrored)}) and the count boxes it drew (E17 M3 T5a: hidden through walks and flights, placed
    by the stacks holding their hexes then), each ((x0, y0, x1, y1), its count, its stack's
    `<side>.<record>`, T5b); from its `ours-log.json`, the log item's text in each frame by the
    frame's name (M3 T6b)."""
    import json

    import h3cap

    drawn, boxed = {}, {}
    for line in (here / "ours.txt").read_text().splitlines():
        poses = re.findall(r"(\d+):g(\d+)f\d+h(\d+)(m?)", line)
        drawn[int(line.split()[0])] = {int(i): (int(g), int(h), m == "m")
                                       for i, g, h, m in poses}
        boxed[int(line.split()[0])] = [
            ((int(x), int(y), int(x) + h3cap.COUNT_BOX[0], int(y) + h3cap.COUNT_BOX[1]),
             int(n), record)
            for x, y, n, record in re.findall(r" box(-?\d+),(-?\d+)n(\d+)@?(\d+\.\d+)?", line)]
    ours_log = here / "ours-log.json"
    texts = json.loads(ours_log.read_text()) if ours_log.exists() else {}
    return drawn, boxed, texts


def mask_inputs(entry, drew, t, stem):
    """What a sequence frame's masks depend on besides its pixels and the fixed masks (E17 M6 T6a,
    the review's R4-2), as the text `drawn` adds to the frame's digest: from what the viewer drew
    ([`ours_drawn`]), the count boxes as `run_frames` masks them and its log item's text. With
    `boxes` (every sequence since M3 T5a) each box's place, count and stack (masked where its
    count is not the original's); without, the poses and the boxes' places (masked where the
    poses show them, `h3cap.boxes_at`, and where the viewer drew them). A change there changes
    what the frame check masks or compares, so the recorded count no longer holds although the
    pixels are the same. (The rest those masks read is fixed by the entry and by the capture
    `kept/` was taken from, whose `frames.jsonl` holds them and which [`kept_or_not`] keeps only
    when its counts were as recorded: the original's counts and log text, the scenario's stacks
    and obstacles; `kept/` itself holds only the times, fidgets and heroes, E17 M6 T7b, R11-6.)"""
    drawn, boxed, texts = drew
    if entry.get("boxes"):
        boxes = boxed.get(t, [])
    else:
        boxes = (sorted(drawn.get(t, {}).items()), [box for box, _, _ in boxed.get(t, [])])
    return repr((boxes, texts.get(stem)))


def compared_masks(kind, entry, t):
    """The fixed masks a comparison applies to a frame at `t` ms: a sequence's none (its panel
    compared since E17 M3 T6b, its cursor since T6c-2), a situation's its `mask` list. (A
    sequence's count boxes and its log's item are masked besides, by the original's counts and
    text: not fixed.)"""
    if kind == "sequences":
        return []
    return entry.get("mask", [])


def png_digest(path, boxes, extra=""):
    """The digest of a viewer's PNG (8-bit RGB, unfiltered rows: h3_render::png) with the pixels in
    `boxes` (each x0, y0, x1, y1) blanked: what a comparison with those masks sees (E17 M3 T6a);
    with `extra`, the text of what the masks depend on besides ([`mask_inputs`], E17 M6 T6a)."""
    import hashlib
    import zlib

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
    raw = bytearray(zlib.decompress(idat))
    stride = 1 + 3 * width
    if any(raw[y * stride] for y in range(height)):
        sys.exit(f"{path}: a filtered row (not h3_render::png's)")
    for x0, y0, x1, y1 in boxes:
        x0, x1 = max(x0, 0), min(x1, width)
        for y in range(max(y0, 0), min(y1, height)):
            if x1 > x0:
                raw[y * stride + 1 + 3 * x0:y * stride + 1 + 3 * x1] = bytes(3 * (x1 - x0))
    return hashlib.sha1(bytes(raw) + extra.encode()).hexdigest()[:16]


def kept_or_not(set_path, kind, ident, frames, changed):
    """Keeps a capture's `frames.toml` ([`keep`]) unless it is not as recorded (E17 M3 T9b, the
    reviewer: a capture that differed became the kept state, so `drawn` vouched for counts no
    capture gave): once its counts are recorded, `frames --only <id> --reuse` (or `set --only
    <id>` again) keeps it."""
    if changed:
        print(f"{kind}/{ident}: not as recorded, `kept/` left as it was ({frames} not kept)",
              flush=True)
    else:
        keep(set_path, kind, ident, frames)


def keep(set_path, kind, ident, frames):
    """Keeps a capture's `frames.toml` (its frames' times, the fidgets and heroes the original's
    memory showed: numbers only, ADR-0009) in `situations/kept/<kind>/<id>.toml`, beside the set
    it ran from, so that `drawn` can draw the viewer's frames without the original."""
    kept = set_path.parent / "kept" / kind / f"{ident}.toml"
    kept.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(frames, kept)


def run_drawn(rest):
    """The viewer's frames without the original (runbook, "Which captures a change needs"): for
    each recorded sequence and each situation of the capture set, the
    viewer draws its frames at the times the harness last kept frames of the original
    (`situations/kept/`, written by `frames` and `set`); each frame's digest (of its pixels
    outside the fixed masks its comparison applies, `compared_masks`: a change only under them
    leaves the recorded count true; E17 M3 T6a; for a sequence also of what its other masks
    depend on, `mask_inputs`: E17 M6 T6a) is compared with `situations/kept/drawn.txt`. One
    line per sequence or situation (`same`, `CHANGED (<n> of <m> frames, the first at <ms>)`,
    `new`, or the viewer's own timeline check failing); exits 1 unless every one is the same.
    With `--record` it writes the digests instead (those not run kept). Needs the release
    `h3-view` and the user's original files only."""
    import h3cap

    situations = ROOT / "clients" / "situations"
    kept_dir = situations / "kept"
    record = "--record" in rest
    rest = [r for r in rest if r != "--record"]
    opts = dict(zip(rest[::2], rest[1::2]))
    out = Path(opts.get("--out", ROOT / "clients" / "out" / "drawn"))
    h3view = str(ROOT / "clients" / "target" / "release" / "h3-view")
    items = [("sequences", e["id"], e)
             for e in tomllib.loads((situations / "sequences.toml").read_text())["sequence"]]
    items += [("set", s["id"], s)
              for s in tomllib.loads((situations / "set.toml").read_text())["situation"]]
    if "--only" in opts:
        items = [i for i in items if i[1] == opts["--only"]]
        only_one(items, opts["--only"], situations)
    digests_path = kept_dir / "drawn.txt"
    recorded = {}
    if digests_path.exists():
        for line in digests_path.read_text().splitlines():
            if line and not line.startswith("#"):
                name, stem, digest = line.split()
                recorded.setdefault(name, {})[stem] = digest
    got, failed, broken = {}, 0, 0
    for kind, ident, entry in items:
        name = f"{kind}/{ident}"
        kept = kept_dir / kind / f"{ident}.toml"
        if not kept.exists():
            command = "frames" if kind == "sequences" else "set"
            print(f"{name}: no kept frames (capture it: `{command} --only {ident}`)", flush=True)
            failed += 1
            broken += 1
            continue
        here = out / kind / ident
        shutil.rmtree(here, ignore_errors=True)
        here.mkdir(parents=True)
        shutil.copy(kept, here / "frames.toml")
        if kind == "sequences":
            args = [h3view, "sequences", ident, "--frames", str(out / kind), "--out", str(here)]
        else:
            args = [h3view, "render", str(situations / entry["scenario"]), "--out",
                    str(here / "ours.png"), "--frames", str(here)]
            args += ["--seat", entry["seat"]] if "seat" in entry else []
            args += walls_args(entry)
        run_result = subprocess.run(args, capture_output=True, text=True)
        if run_result.returncode != 0:
            last = (run_result.stdout + run_result.stderr).strip().splitlines()[-1:]
            print(f"{name}: the viewer failed ({' '.join(last)})", flush=True)
            failed += 1
            broken += 1
            continue
        listed = tomllib.loads(kept.read_text())["frame"]
        frames = [Path(f["file"]).stem for f in listed]
        # A sequence's masks depend on what the viewer drew besides (R4-2); a situation's are
        # fixed (none since M3 T6c-1).
        drew = ours_drawn(here) if kind == "sequences" else None
        got[name] = {}
        for f in listed:
            stem = Path(f["file"]).stem
            extra = mask_inputs(entry, drew, f["t"], stem) if drew else ""
            got[name][stem] = png_digest(here / "ours" / f"{stem}.png",
                                         h3cap.mask_boxes(compared_masks(kind, entry, f["t"])),
                                         extra)
        before = recorded.get(name)
        if before is None:
            verdict = "new"
        elif before == got[name]:
            verdict = "same"
        else:
            differ = [stem for stem in frames if before.get(stem) != got[name][stem]]
            gone = [stem for stem in before if stem not in got[name]]
            first = (differ or gone)[0].lstrip("t").rstrip("b").lstrip("0") or "0"
            verdict = (f"CHANGED ({len(differ) + len(gone)} of {len(frames)} frames, the first "
                       f"at {first})")
        failed += verdict != "same"
        print(f"{name}: {len(frames)} frames {verdict}", flush=True)
    if record:
        recorded.update(got)
        lines = ["# The viewer's frames at the times last kept (h3drive.py drawn --record): each",
                 "# frame's digest outside its comparison's fixed masks (h3drive.py png_digest),",
                 "# a sequence's with what its other masks depend on (mask_inputs),",
                 "# `<kind>/<id> <frame> <sha1, 16 digits>`."]
        lines += [f"{name} {stem} {digest}" for name in sorted(recorded)
                  for stem, digest in recorded[name].items()]
        digests_path.write_text("\n".join(lines) + "\n")
        print(f"drawn: {len(got)} recorded in {digests_path}"
              + (f"; {broken} not drawn, their digests left as they were" if broken else ""))
        return 1 if broken else 0
    print(f"drawn: {len(items)} sequences and situations, {failed} not the same; under {out}")
    return 1 if failed else 0


if __name__ == "__main__":
    main(sys.argv[1:])
