#!/usr/bin/env python3
"""A game played by hand in play's window (E24 M5 T7b, *provisional*; the runbook, "A game by hand
in play"): `h3-map-view play` under Xvfb with --check and --by-hand, driven by xdotool from a
command file, as a player's mouse and keys would drive it; since E24 M8 T5c3 also a server's seat's
window (`h3-map-view connect --window`, `run --connect`).

  h3play.py run <commands> [--map <map.h3m>] [--install <dir>] [--out <dir>] [--seconds <s>]
                [--upto <n>] [--keep] [--measure] [--drawn-cursor] [--humans <colours>]
                [--quick-combat] [--duration <n>] [--bonus artifact|gold|resource|random]
                [--computers idle|fair|faithful]
                [--sound] [--frames <dir>]
                [--seed <n>] [--bugs fixed|original]
                [--connect "<connect's arguments>"]
      Starts the display (its own Xvfb), then play on the map (default the shipped `Judgement
      Day.h3m` of original-data/install) with `--mute --scale 1 --check <s> --by-hand --records
      <out> --replay <out>/game.toml` (the release build of clients/), its report in
      <out>/play.txt (default clients/out/play; local, never in git); waits for its window and
      plays the command file's lines in order (up to line <n> with --upto). Relative paths are
      the caller's (E24 M5 T8, F6, R6-3: resolved before play, which runs in clients/). Without
      --keep it waits for play's end (the file's last `quit`, or the run's seconds: play then
      killed, the exit status 1), prints the report's last lines and stops the display; a line
      that fails stops play and the display too. With --keep play and the display are left
      running for `do` (after a failing line too) until `stop`. With --measure play runs with
      `--measure <s>` in place of `--check <s>`: no frame read back, how late each is reported
      (E24 M5's follow-up). With --drawn-cursor play draws the cursor into its frames in place of
      the hardware cursor (E24 M6 T3c2b2: the frames read back then hold it, a held artifact's
      too). With --humans play's humans are those colours (`0`: a single game of Red's; `0,1`),
      else the map's own (E24 M7 T6c4). With --quick-combat play's machine has Quick Combat on
      from the start (E24 M8 T6c: the hot seat's battles hidden). With --duration play's turns are
      timed (E24 M6 T8: the turn timer's setting, 0 a minute). With --bonus every human has that
      starting bonus (E24 M6 T9). --computers says who plays the
      colours no human holds (E24 L2): nobody (idle, the default: the games kept from before the
      computers played), or the computer player, fair or faithful. With --sound play runs without
      --mute on SDL's `dummy` audio driver (E24 M6 T9: heard by nobody, but a cast waits for its
      sound as in play). With --frames play writes each frame of its map as it shows into <dir>
      (E24 M6 T9, for `against`); --seed is the engine's (a Tavern's offers), --bugs original
      draws the original's slips the client mends. With --connect "<connect's arguments>" (E24 M8 T5c3) the
      window is a server's seat's in place of play's: `h3-map-view connect <arguments> --window
      --install <dir> --mute --scale 1 --check <s>` (the arguments shell-split: the server's
      address and the seat's, its --drop and --record among them; --map and --humans are play's),
      its window open once the seat's game runs (the other humans joined), its report the same
      <out>/play.txt, Escape and Enter (`quit`) its end with the report and the record's check.
  h3play.py do <command> [--append <commands>]
      One command's line played in the running play's window (the next step found by looking at
      it), and with --append written at the end of the command file.
  h3play.py shot <name> [--out <dir>]
      The display's screen as <out>/<name>.png.
  h3play.py against <play's frames> <recording> --at <original's ms>:<ours> [--ms <n>]
                    [--mask <x0>,<y0>,<x1>,<y1>]...
      Play's frames (`run --frames`, `--drawn-cursor`) against the screens a recording of the
      original kept (`h3map.py frames`' `<out>/<id>`), aligned at a millisecond of each (E24 M6
      T9, design-m6 §6.59). Ours may be `close`, the map's first frame after its longest pause: a
      window's close (the map shows no frame under a window, and <out>/play.txt names the ask); with
      `close+<ms>` so much later. At every change of either up to <n> ms after it (default the
      recording's last), the pixels that differ outside the masks and their box; exit 1 where any
      does. The flags and the animated objects step at each redraw (180 ms, eight steps a round):
      where they alone differ, their phase does; run again, or a still map from `close+180`,
      `close+360` and on.
  h3play.py same <replay> <replay>
      Whether two games' replays (`run`'s <out>/game.toml, a script's `--replay`) are one game (E24 L7):
      the same map, players, rules and final hash, and the same commands once a window's walks are
      folded: its walk of two tiles and more is a `walk` and the `step`s its host took, a script's one
      `move`. A walk its player stopped is another game's. Exit 1 where they differ, the first
      command that does said.
  h3play.py stop
      Play and the display stopped.

H3PLAY_DISPLAY names another display than :77 and H3PLAY_TITLE another window's title: `do` and
`shot` then drive a window a runner opened itself (E24 M8 T7e: the shell's, two at once,
`map/games/begin.online.window.sh`).

A command file's line (`#` starts a comment to the line's end; blank lines skipped):
  click <x> <y>    the pointer moved to the window's point (x, y) at scale 1, then the left
                   button pressed and released (SDL takes no synthetic click: `mousemove
                   --window`, then a plain `mousedown`/`mouseup`, TRAPS "Driving the window")
  rclick <x> <y>   the same with the right button (E24 M7 T5d2: a fort's row's hire)
  rdown <x> <y>    the pointer moved there, then the right button pressed and held (E24 M7 T6b4:
                   what a right press holds open, shot before `rup`)
  rup              the right button released
  drag <x0> <y0> <x1> <y1> <n>
                   the left button pressed at the first point, the pointer moved to the second in n
                   moves 10 ms apart, a fifth of a second's rest, then released (E24 L11: the
                   minimap dragged)
  move <x> <y>     the pointer moved there only
  key <name>       the key (xdotool's name) held 0.3 s
  type <word>      the window focused, then the word typed a key each 0.12 s (E24 M8 T5c3: the
                   chat's text; SDL's text input takes typed text only with the focus, TRAPS
                   "Driving the window")
  wait <s>         that many seconds (a walk's steps, a box's opening, a hand-over's fade)
  await <x> <y> <rrggbb> <s>
                   until the window's point shows that colour, at most <s> seconds (an end the
                   file cannot time: Auto Combat's button enabled, a battle's result window)
  shot <name>      the screen as <out>/<name>.png
  quit             Escape, then Enter, each held 0.3 s: play's quit (MainMenu) with no box open
  over             nothing: the last line of a game that ends in its lines, its view left by itself
                   (E24 M8 T8b)
  expect <text>    checked once play ended (E24 M6 T8): a line of play's report holds the text (the
                   rest of the line), after the line the expect before it found. A file with one
                   is checked whole: a line of the report that says something did not go as asked
                   (AMISS: a command refused, a window that did not open or was shut by an error)
                   is one an expect names, else the run fails, exit status 1. The frames read
                   back are the map's alone, so a window's game says here what its windows did.

Each command finds the window again first: play opens a new one for each view (TRAPS, "Driving
the window"). Times are a player's: each line waits for what it starts to end before the next
(the file's `wait`s), so a slower machine needs longer waits, never other commands.
"""

import argparse
import os
import re
import shlex
import shutil
import subprocess
import sys
import time
import tomllib
from itertools import zip_longest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CLIENTS = HERE.parent
# The display (E24 M8 T7e: a runner of two windows drives each on a display of its own).
DISPLAY = os.environ.get("H3PLAY_DISPLAY", ":77")
# Play's window (`h3-map-view play — <map>`) and a server's seat's (`h3-map-view connect — <map>`,
# E24 M8 T5c3): one window on the display at a time; the shell's by H3PLAY_TITLE (E24 M8 T7e).
TITLE = os.environ.get("H3PLAY_TITLE", "h3-map-view")
STATE = Path("/tmp/h3play.state")


def env():
    e = dict(os.environ)
    e["DISPLAY"] = DISPLAY
    # Never the player's folder of whoever runs it (E22 M4; h3drive.py's).
    e.setdefault("H3_PLAYER_DIR", str(CLIENTS / "out" / "player"))
    return e


def xdo(*args, check=True):
    return subprocess.run(["xdotool", *args], env=env(), check=check, capture_output=True,
                          text=True)


def window(timeout=60.0):
    """The window of play's current view: the last one of play's title on the display."""
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        found = xdo("search", "--onlyvisible", "--name", TITLE, check=False).stdout.split()
        if found:
            return found[-1]
        time.sleep(0.5)
    raise RuntimeError(f"no window `{TITLE}` on {DISPLAY} after {timeout} s")


def display_up():
    if subprocess.run(["xdpyinfo"], env=env(), capture_output=True).returncode == 0:
        return
    # (`-noreset`: the look below, its one client gone, resets the display, and a window made meanwhile
    # found none.)
    subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1024x768x24", "-nolisten", "tcp", "-noreset"],
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    for _ in range(50):
        if subprocess.run(["xdpyinfo"], env=env(), capture_output=True).returncode == 0:
            return
        time.sleep(0.2)
    raise RuntimeError(f"Xvfb {DISPLAY} did not start")


# Each verb and its arguments' count.
VERBS = {"click": 2, "rclick": 2, "rdown": 2, "rup": 0, "move": 2, "key": 1, "type": 1,
         "drag": 5, "wait": 1, "await": 4, "shot": 1, "quit": 0, "over": 0,
         "expect": None}

# What play's report says of a command or a window that did not go as asked (`h3_map_client`'s hosts
# and its window: the words of their lines), in a file with an `expect`.
AMISS = ("refused", "did not open", "not opened", "not laid out", "not drawn", "not decoded",
         "in no archive", "not closed", "before the view began it")


def parse(line):
    """A command file's line as (verb, arguments), none for a blank or comment line; a point
    outside the 800 × 600 window, a bad number or an unknown verb refused (ValueError)."""
    text = line.split("#", 1)[0].strip()
    if not text:
        return None
    verb, *args = text.split()
    if verb == "expect" and args:
        return verb, [text.split(None, 1)[1]]
    if verb == "expect" or VERBS.get(verb) != len(args):
        raise ValueError(f"`{text}`: the verbs are {', '.join(VERBS)} with their arguments")
    if verb in ("click", "rclick", "rdown", "move"):
        x, y = (int(a) for a in args)
        if not (0 <= x < 800 and 0 <= y < 600):
            raise ValueError(f"`{text}`: outside the window")
    if verb == "drag":
        x0, y0, x1, y1, n = (int(a) for a in args)
        if not (all(0 <= x < 800 for x in (x0, x1)) and all(0 <= y < 600 for y in (y0, y1))
                and n > 0):
            raise ValueError(f"`{text}`: two points of the window and a count of moves")
    if verb == "wait" and float(args[0]) < 0:
        raise ValueError(f"`{text}`: a negative wait")
    if verb == "await":
        x, y = (int(a) for a in args[:2])
        if not (0 <= x < 800 and 0 <= y < 600 and len(args[2]) == 6 and float(args[3]) > 0):
            raise ValueError(f"`{text}`: a point, a colour rrggbb and a timeout")
        int(args[2], 16)
    return verb, args


def expects(lines):
    """The texts the command file's `lines` expect in play's report, in order (E24 M6 T8)."""
    parsed = (parse(line) for line in lines)
    return [p[1][0] for p in parsed if p and p[0] == "expect"]


def unmet(texts, report):
    """What the lines of play's `report` lack of the expected `texts` (each on a line after the one
    before it was found on), and its lines of [`AMISS`] that no expected text names; none of either
    for a file that expects nothing."""
    if not texts:
        return []
    why, at = [], 0
    for text in texts:
        found = next((k for k in range(at, len(report)) if text in report[k]), None)
        if found is None:
            why.append(f"expected and not in the report from its line {at + 1} on: {text}")
        else:
            at = found + 1
    why += [f"not expected: {line.strip()}" for line in report
            if any(a in line for a in AMISS) and not any(text in line for text in texts)]
    return why


def verdict(texts, report):
    """The lines that say whether play's `report` holds what the file expects (`texts`, [`unmet`]),
    and whether something is amiss. A file that expects nothing is told so: its frames can be exact
    and its keys out of step from the first day on (E24 M7's review: `town-events-seat`)."""
    if not texts:
        return ["expect: nothing: how far the game came its last shot and its replay's line tell"], False
    why = unmet(texts, report)
    return [f"expect: {len(texts)} of the report, {len(why)} amiss", *why], bool(why)


def pixel(x, y):
    """The window's pixel at (x, y) as `rrggbb` (ImageMagick's `import` of one pixel)."""
    out = subprocess.run(["import", "-window", window(), "-crop", f"1x1+{x}+{y}", "-depth", "8",
                          "txt:-"], env=env(), capture_output=True, text=True).stdout
    found = re.search(r"#([0-9A-Fa-f]{6})", out)
    return found.group(1).lower() if found else None


def command(line, out):
    """One command file's line played; whether it was one (not blank)."""
    parsed = parse(line)
    if parsed is None:
        return False
    verb, args = parsed
    text = " ".join([verb, *args])
    if verb in ("click", "rclick", "rdown", "move"):
        x, y = (int(a) for a in args)
        xdo("mousemove", "--window", window(), str(x), str(y))
        time.sleep(0.2)
        if verb == "rdown":
            xdo("mousedown", "3")
            time.sleep(0.2)
        elif verb != "move":
            button = "1" if verb == "click" else "3"
            xdo("mousedown", button)
            time.sleep(0.1)
            xdo("mouseup", button)
            time.sleep(0.2)
    elif verb == "over":
        pass
    elif verb == "drag":
        # One xdotool for the whole of it: the moves come at their pace, no process between.
        x0, y0, x1, y1, n = (int(a) for a in args)
        w = window()
        moves = [("mousemove", "--window", w, str(x0 + (x1 - x0) * k // n),
                  str(y0 + (y1 - y0) * k // n), "sleep", "0.01") for k in range(1, n + 1)]
        xdo("mousemove", "--window", w, str(x0), str(y0), "sleep", "0.2", "mousedown", "1",
            "sleep", "0.05", *(a for move in moves for a in move), "sleep", "0.2", "mouseup", "1")
        time.sleep(0.2)
    elif verb == "rup":
        xdo("mouseup", "3")
        time.sleep(0.2)
    elif verb in ("key", "quit"):
        w = window()
        # Quit's Escape asks (the original's question, play's since E24's last task); Enter is its OK.
        for name in args[:1] if verb == "key" else ("Escape", "Return"):
            xdo("keydown", "--window", w, name)
            time.sleep(0.3)
            # Quit's window is gone by its release: the release goes to the display.
            if xdo("keyup", "--window", w, name, check=False).returncode != 0:
                xdo("keyup", name, check=False)
            time.sleep(0.2)
    elif verb == "type":
        # E24 M8 T5c3: SDL's text input (the chat's edit) takes the typed text only with the
        # window focused, the keys then sent to the display (TRAPS "Driving the window").
        xdo("windowfocus", "--sync", window())
        xdo("type", "--delay", "120", args[0])
        time.sleep(0.2)
    elif verb == "wait":
        time.sleep(float(args[0]))
    elif verb == "await":
        # Until the window's point shows the colour (a button enabled, a result window open): an
        # end whose time is not the file's to know (Auto Combat's battle, a computer's turns).
        x, y, colour, timeout = int(args[0]), int(args[1]), args[2].lower(), float(args[3])
        end = time.monotonic() + timeout
        while pixel(x, y) != colour:
            if time.monotonic() > end:
                raise RuntimeError(f"({x}, {y}) not #{colour} after {timeout} s")
            time.sleep(0.5)
    elif verb == "expect":
        # Checked against the report once play ended (`unmet`).
        pass
    elif verb == "shot":
        out.mkdir(parents=True, exist_ok=True)
        subprocess.run(["import", "-window", "root", str(out / f"{args[0]}.png")], env=env(),
                       check=True)
    return True


def play_args(binary, opts):
    """Play's command line for `run`'s options: its paths absolute (play runs in clients/, the
    caller's relative paths are the caller's) and the output folder."""
    out = Path(opts.out).resolve()
    # `--measure` (E24 M5's follow-up, design §5.56): the frames' times without reading them
    # back, for a measurement of how late they are.
    run = "--measure" if getattr(opts, "measure", False) else "--check"
    args = [str(binary), "play", str(Path(opts.map).resolve()), "--install",
            str(Path(opts.install).resolve()), "--scale", "1", run,
            str(opts.seconds), "--by-hand", "--records", str(out), "--replay",
            str(out / "game.toml")]
    # E24 L2: who plays the colours no human holds; nobody unless the caller says so.
    args += ["--computers", getattr(opts, "computers", None) or "idle"]
    # E24 M6 T9: SDL's `dummy` driver plays the sound (`run`'s environment).
    if not getattr(opts, "sound", False):
        args.append("--mute")
    # E24 M6 T3c2b2: the cursor drawn into the frames, so that reading them back checks it.
    if getattr(opts, "drawn_cursor", False):
        args.append("--drawn-cursor")
    # E24 M7 T6c4: the humans by colour (`0` a single game of Red's), else the map's own.
    if getattr(opts, "humans", None):
        args += ["--humans", opts.humans]
    # E24 M6 T8: play's turns timed.
    if getattr(opts, "duration", None) is not None:
        args += ["--duration", str(opts.duration)]
    # E24 M6 T9: the humans' starting bonus (an artifact's combination asked before the map).
    if getattr(opts, "bonus", None):
        args += ["--bonus", opts.bonus]
    # E24 M8 T6c: the machine's Quick Combat on (play lends no system options).
    if getattr(opts, "quick_combat", False):
        args.append("--quick-combat")
    # E24 M6 T9: the map's frames written as they show (`against`), the engine's seed (a Tavern's
    # offers), the original's slips drawn as its own.
    if getattr(opts, "frames", None):
        args += ["--frames", str(Path(opts.frames).resolve())]
    for name in ("seed", "bugs"):
        if getattr(opts, name, None) is not None:
            args += [f"--{name}", str(getattr(opts, name))]
    return args, out


def connect_args(binary, opts):
    """A server's seat's window's command line for `run --connect` (E24 M8 T5c3): connect's own
    arguments as given (shell-split), then the window's flags as play's: its install absolute,
    the frames read back for the run's seconds (or timed only, --measure), and the output
    folder."""
    out = Path(opts.out).resolve()
    run = "--measure" if getattr(opts, "measure", False) else "--check"
    args = [str(binary), "connect", *shlex.split(opts.connect), "--window", "--install",
            str(Path(opts.install).resolve()), "--mute", "--scale", "1", run, str(opts.seconds)]
    if getattr(opts, "drawn_cursor", False):
        args.append("--drawn-cursor")
    return args, out


def frame_ms(folder, suffix):
    """The frames of a folder by their milliseconds (`t<ms>.<suffix>`), in order."""
    return sorted((int(p.name[1:].split(".")[0]), p) for p in Path(folder).glob(f"t*.{suffix}"))


def our_moment(told, times):
    """Play's millisecond of `against --at`: a number, or `close` (`close+<ms>`), the first of the
    map's frames' `times` after their longest pause."""
    if not told.startswith("close"):
        return int(told)
    if len(times) < 2:
        raise SystemExit("no pause between fewer than two of the map's frames")
    _, closed = max(zip(times, times[1:]), key=lambda two: two[1] - two[0])
    return closed + int(told[len("close"):] or 0)


def shown_at(frames, ms):
    """The frame showing at `ms`: the last at or before it; none before the first."""
    return next((p for t, p in reversed(frames) if t <= ms), None)


def against(opts):
    """`against`: see the module's documentation. Returns how many moments differ."""
    import numpy as np

    theirs = frame_ms(Path(opts.recording) / "frames", "npz")
    ours = frame_ms(opts.frames, "xrgb")
    at, mine = opts.at.split(":")
    at, mine = int(at), our_moment(mine, [t for t, _ in ours])
    last = theirs[-1][0] - at if opts.ms is None else opts.ms
    moments = sorted({t - at for t, _ in theirs} | {t - mine for t, _ in ours})
    differ = 0
    for d in (d for d in moments if 0 <= d <= last):
        one, other = shown_at(theirs, at + d), shown_at(ours, mine + d)
        if one is None or other is None:
            raise SystemExit(f"no frame {d} ms after the moment")
        screen = np.load(one)["screen"].astype(np.uint32)
        x = np.fromfile(other, dtype="<u4").reshape(screen.shape)
        # The window's 8 bits a channel back to the original's 5-6-5.
        x = (x >> 19 & 31) << 11 | (x >> 10 & 63) << 5 | x >> 3 & 31
        off = screen != x
        for mask in opts.mask or []:
            x0, y0, x1, y1 = (int(v) for v in mask.split(","))
            off[y0:y1, x0:x1] = False
        n = int(off.sum())
        differ += n > 0
        ys, xs = np.nonzero(off)
        where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})" if n else ""
        print(f"+{d}: {n} differing{where}")
    print(f"against: {differ} moments differ")
    return differ


def folded(commands):
    """A replay's `commands` with each walk its host took to its end as one `move` (see `same`)."""
    out = []
    for command in commands:
        if not re.fullmatch(r"system for \d+ step", command):
            out.append(re.sub(r"^(\d+) walk ", r"\1 move ", command))
    return out


def same(opts):
    """`same`: see the module's documentation. Returns whether the two replays differ."""
    one, other = (tomllib.loads(Path(p).read_text(encoding="utf-8")) for p in opts.replays)
    ours, theirs = folded(one.pop("commands")), folded(other.pop("commands"))
    for k, (a, b) in enumerate(zip_longest(ours, theirs)):
        if a != b:
            print(f"same: command {k + 1} differs: {a} | {b}")
            return True
    for part in sorted(one.keys() | other.keys()):
        if one.get(part) != other.get(part):
            print(f"same: [{part}] differs: {one.get(part)} | {other.get(part)}")
            return True
    print(f"same: {len(ours)} commands, one game")
    return False


def ended(play, timeout):
    """Play's exit status once it ends, or 1 once killed after `timeout` seconds (a run that
    hung is no success)."""
    try:
        return play.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        play.kill()
        play.wait()
        return 1


def at_over(lines):
    """Whether nothing but `over` is left to play of `lines` (what the file expects may follow it)."""
    left = [p for p in map(parse, lines) if p and p[0] != "expect"]
    return left == [("over", [])]


def run(opts):
    binary = CLIENTS / "target/release/h3-map-view"
    if not binary.exists():
        sys.exit(f"{binary}: build it first (cargo build --release -p h3-map-client)")
    lines = Path(opts.commands).read_text(encoding="utf-8").splitlines()
    if opts.upto:
        lines = lines[: opts.upto]
    if getattr(opts, "connect", None) and getattr(opts, "humans", None):
        sys.exit("--humans is play's: a server's seat's game names its players itself")
    connected = bool(getattr(opts, "connect", None))
    args, out = connect_args(binary, opts) if connected else play_args(binary, opts)
    out.mkdir(parents=True, exist_ok=True)
    display_up()
    report = open(out / "play.txt", "w", encoding="utf-8")
    audio = {"SDL_AUDIO_DRIVER": "dummy"} if getattr(opts, "sound", False) else {}
    play = subprocess.Popen(args, env={**env(), **audio}, stdout=report, stderr=subprocess.STDOUT,
                            cwd=CLIENTS, start_new_session=True)
    STATE.write_text(f"{play.pid}\n{out}\n", encoding="utf-8")

    def fail(why):
        # Play and the display left running only for `do` (--keep).
        if not opts.keep:
            stop(opts)
        sys.exit(why)

    try:
        # A server's seat's window opens once its game runs: the other humans joined (E24 M8
        # T5c3), so it waits for them too.
        window(300.0 if connected else 120.0)
    except RuntimeError as e:
        fail(str(e))
    time.sleep(3.0)
    for k, line in enumerate(lines, 1):
        # Nothing to play: what the file expects of the report may follow its quit.
        if (parse(line) or ("expect",))[0] == "expect":
            continue
        if play.poll() is not None:
            if at_over(lines[k - 1:]):
                break
            fail(f"play ended before line {k}: {out / 'play.txt'}")
        try:
            command(line, out)
        except Exception as e:
            fail(f"line {k} `{line}`: {e}")
    if opts.keep:
        print(f"play left running (pid {play.pid}); `h3play.py do <command>`, `h3play.py stop`")
        return
    # A server's seat's check and its record's after the window (E24 M8 T5c3): the headless
    # loop over the whole view and a round trip to the server.
    status = ended(play, opts.seconds + (180 if connected else 60))
    report.close()
    stop(opts)
    text = (out / "play.txt").read_text(encoding="utf-8").splitlines()
    print("\n".join(text[-25:]))
    said, amiss = verdict(expects(lines), text)
    print("\n".join(said))
    sys.exit(status or int(amiss))


def do(opts):
    if not command(" ".join(opts.command), Path(opts.out)):
        return
    if opts.append:
        with open(opts.append, "a", encoding="utf-8") as f:
            f.write(" ".join(opts.command) + "\n")


def stop(_opts):
    if STATE.exists():
        pid = int(STATE.read_text(encoding="utf-8").split()[0])
        STATE.unlink()
        try:
            os.killpg(pid, 15)
        except ProcessLookupError:
            pass
    # The display's own Xvfb, its arguments matched whole (no `pkill -f`: it matches callers), waited
    # for: a game begun right after one took the dying display for its own (E24 M7's review).
    for tries in range(50):
        ps = subprocess.run(["ps", "-eo", "pid=,args="], capture_output=True, text=True).stdout
        found = [int(pid) for pid, _, args in (line.strip().partition(" ") for line in ps.splitlines())
                 if args.split()[:2] == ["Xvfb", DISPLAY]]
        if not found:
            break
        if tries == 0:
            for pid in found:
                os.kill(pid, 15)
        time.sleep(0.1)


def main():
    install = ROOT / "original-data/install"
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="what", required=True)
    r = sub.add_parser("run")
    r.add_argument("commands")
    r.add_argument("--map", default=str(install / "Maps/Judgement Day.h3m"))
    r.add_argument("--install", default=str(install))
    r.add_argument("--out", default=str(CLIENTS / "out/play"))
    r.add_argument("--seconds", type=int, default=7200)
    r.add_argument("--upto", type=int)
    r.add_argument("--keep", action="store_true")
    r.add_argument("--measure", action="store_true")
    r.add_argument("--drawn-cursor", action="store_true")
    r.add_argument("--humans")
    r.add_argument("--quick-combat", action="store_true")
    r.add_argument("--duration", type=int)
    r.add_argument("--bonus", choices=("artifact", "gold", "resource", "random"))
    r.add_argument("--computers", default="idle", choices=("idle", "fair", "faithful"))
    r.add_argument("--sound", action="store_true")
    r.add_argument("--frames")
    r.add_argument("--seed", type=int)
    r.add_argument("--bugs", choices=["fixed", "original"])
    r.add_argument("--connect")
    d = sub.add_parser("do")
    d.add_argument("command", nargs="+")
    d.add_argument("--append")
    d.add_argument("--out", default=str(CLIENTS / "out/play"))
    s = sub.add_parser("shot")
    s.add_argument("name")
    s.add_argument("--out", default=str(CLIENTS / "out/play"))
    a = sub.add_parser("against")
    a.add_argument("frames")
    a.add_argument("recording")
    a.add_argument("--at", required=True)
    a.add_argument("--ms", type=int)
    a.add_argument("--mask", action="append")
    e = sub.add_parser("same")
    e.add_argument("replays", nargs=2)
    sub.add_parser("stop")
    opts = parser.parse_args()
    if opts.what == "against":
        sys.exit(against(opts) > 0)
    if opts.what == "same":
        sys.exit(same(opts))
    if opts.what == "shot":
        command(f"shot {opts.name}", Path(opts.out))
    else:
        {"run": run, "do": do, "stop": stop}[opts.what](opts)


if __name__ == "__main__":
    if shutil.which("xdotool") is None or shutil.which("Xvfb") is None:
        sys.exit("h3play.py needs xdotool and Xvfb")
    main()
