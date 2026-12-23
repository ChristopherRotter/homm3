#!/usr/bin/env python3
"""The kit m6b's parts played in the sandbox (E24 M6's last hand test): the programs started exactly
as the kit's .cmd starts them (attended: no --check, no --by-hand), driven by xdotool as
`h3play.py` does. A command file's line is h3play's, or one of three verbs more: `hold <key> <s>`,
`drag <x1> <y1> <x2> <y2>`, `say <word>...` (typed into the window as it stands, spaces too).
In a file of two windows each line begins with the window's name (`red click 10 10`), as the user
goes from one to the other: the two stand side by side on one display.

  Two windows need a window manager on the display (openbox): Wine keeps its own order and places.

  dryrun.py <commands> --capture <repo>/clients/capture --out <dir> [--display :105]
            [--two] [--report <file>]... -- <program and arguments>
      Starts the display, runs the program (its working directory the caller's), plays the file,
      waits for the end, checks the file's `expect` lines against what was printed (--report: the
      files the program writes itself, in place of its output; with --two the first is red's, the
      second blue's, `red expect <text>`). Exit 0: every line played, the end by itself with status
      0, every `expect` met and nothing else amiss.
"""
import argparse
import subprocess
import sys
import time
from pathlib import Path

# The two windows' titles (Red's names its map, Blue's its game) and where each stands.
SEATS = {"red": ("connect .*Red", 0), "blue": ("connect .*game 1", 800)}


def main():
    argv = sys.argv[1:]
    cut = argv.index("--")
    p = argparse.ArgumentParser()
    p.add_argument("commands")
    p.add_argument("--capture", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--display", default=":105")
    p.add_argument("--two", action="store_true")
    p.add_argument("--report", action="append", default=[])
    p.add_argument("--start", type=float, default=180.0, help="seconds to wait for a window")
    p.add_argument("--enter", action="store_true", help="the .cmd waits for a key at its end: sent")
    o = p.parse_args(argv[:cut])
    sys.path.insert(0, o.capture)
    import h3play as h

    h.DISPLAY = o.display
    h.VERBS.update(hold=2, drag=4)
    out = Path(o.out).resolve()
    out.mkdir(parents=True, exist_ok=True)

    def words(line):
        """The line's window (none with one window alone) and the rest."""
        line = line.split("#")[0].strip() if "expect" not in line else line.strip()
        if not o.two or not line or line.startswith("#"):
            return None, line
        seat, _, rest = line.partition(" ")
        if seat in ("wait", "shot"):
            return None, line
        if seat not in SEATS:
            raise ValueError(f"no window named: {line}")
        return seat, rest.strip()

    front = [None]

    def command(line):
        seat, rest = words(line)
        if seat:
            h.TITLE = SEATS[seat][0]
            if front[0] != seat:
                w = h.window(o.start)
                h.xdo("windowactivate", "--sync", w)
                front[0] = seat
                time.sleep(0.4)
        if rest.startswith("say "):
            h.xdo("windowfocus", h.window(), check=False)
            h.xdo("type", "--delay", "90", rest[4:])
            time.sleep(0.3)
            return
        verb, args = h.parse(rest)
        if verb == "hold":
            h.xdo("windowfocus", h.window(), check=False)
            h.xdo("keydown", args[0])
            time.sleep(float(args[1]))
            h.xdo("keyup", args[0])
            time.sleep(0.3)
        elif verb == "drag":
            x1, y1, x2, y2 = (int(a) for a in args)
            w = h.window()
            h.xdo("mousemove", "--window", w, str(x1), str(y1))
            time.sleep(0.2)
            h.xdo("mousedown", "1")
            for k in range(1, 11):
                h.xdo("mousemove", "--window", w, str(x1 + (x2 - x1) * k // 10), str(y1 + (y2 - y1) * k // 10))
                time.sleep(0.05)
            h.xdo("mouseup", "1")
            time.sleep(0.3)
        else:
            h.command(rest, out)

    h.display_up()
    log = out / "play.txt"
    env = h.env()
    with open(log, "w", encoding="utf-8") as f:
        play = subprocess.Popen(argv[cut + 1:], env=env, stdin=subprocess.PIPE if o.enter else subprocess.DEVNULL,
                                stdout=f, stderr=subprocess.STDOUT)
        status, why = 0, None
        lines = Path(o.commands).read_text(encoding="utf-8").splitlines()
        try:
            for seat, (title, x) in SEATS.items() if o.two else [(None, (h.TITLE, 0))]:
                h.TITLE = title
                h.window(o.start)
            time.sleep(3)
            for title, x in SEATS.values() if o.two else []:
                h.TITLE = title
                h.xdo("windowmove", "--sync", h.window(), str(x), "24")
            if o.two:
                places = [h.xdo("getwindowgeometry", h.window()).stdout.split()[3] for h.TITLE, _ in SEATS.values()]
                print("dryrun: the windows at", *places)
            for k, line in enumerate(lines, 1):
                _, rest = words(line)
                if not rest or rest.startswith(("expect ", "#")):
                    continue
                if play.poll() is not None:
                    raise RuntimeError(f"play ended before line {k}: {line}")
                try:
                    command(line)
                except Exception as e:
                    raise RuntimeError(f"line {k} ({line}): {e}") from e
            if o.enter:
                time.sleep(3)
                play.stdin.write(b"\r\n")
                play.stdin.close()
            status = play.wait(timeout=60)
        except Exception as e:  # every failure ends the run told
            why = str(e)
            subprocess.run(["import", "-window", "root", str(out / "failed.png")], env=env, check=False)
            play.kill()
            play.wait()
    amiss, wanted = [], 0
    for name, report in zip(SEATS if o.two else [None], o.report or [log]):
        path = Path(report)
        text = path.read_text(encoding="utf-8", errors="replace").splitlines() if path.exists() else []
        print(f"-- {name or 'play'}: {report}")
        print("\n".join(text[-14:]))
        mine = [r for s, r in map(words, lines) if s == name and r.startswith("expect ")]
        want = h.expects(mine)
        wanted += len(want)
        amiss += [f"{name or 'play'}: {a}" for a in h.unmet(want, text)]
    print(f"dryrun: status {status}, {why or 'every line played'}; {wanted} expected, {len(amiss)} amiss")
    print("\n".join(amiss))
    sys.exit(1 if status or why or amiss else 0)


main()
