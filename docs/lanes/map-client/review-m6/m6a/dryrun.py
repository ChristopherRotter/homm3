#!/usr/bin/env python3
"""The kit m6a's parts played in the sandbox (E24 M6's closure): play started exactly as the kit's
.cmd starts it (attended: no --check, no --by-hand), driven by xdotool as `h3play.py` does, with two
verbs it lacks: `hold <key> <s>` (a key kept down, the X server's auto-repeat on) and
`drag <x1> <y1> <x2> <y2>` (the left button). The command files are the sheet's steps.

  dryrun.py <commands> --capture <repo>/clients/capture --out <dir> [--display :105]
            -- <program and arguments>
      Starts the display, runs the program (its working directory the caller's), plays the file,
      waits for play's end, checks the file's `expect` lines against what it printed. Exit 0: every
      line played, play ended by itself with status 0, every `expect` met and nothing else amiss.
"""
import argparse
import subprocess
import sys
import time
from pathlib import Path


def main():
    argv = sys.argv[1:]
    cut = argv.index("--")
    p = argparse.ArgumentParser()
    p.add_argument("commands")
    p.add_argument("--capture", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--display", default=":105")
    p.add_argument("--report", help="the file the program writes itself (a .cmd's log), read in place of its output")
    p.add_argument("--start", type=float, default=120.0, help="seconds to wait for the window")
    o = p.parse_args(argv[:cut])
    sys.path.insert(0, o.capture)
    import h3play as h

    h.DISPLAY = o.display
    h.VERBS.update(hold=2, drag=4)
    out = Path(o.out).resolve()
    out.mkdir(parents=True, exist_ok=True)

    def command(line):
        verb, args = h.parse(line)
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
            h.command(line, out)

    h.display_up()
    log = out / "play.txt"
    env = h.env()
    with open(log, "w", encoding="utf-8") as f:
        play = subprocess.Popen(argv[cut + 1:], env=env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT)
        status, why = 0, None
        lines = Path(o.commands).read_text(encoding="utf-8").splitlines()
        try:
            h.window(o.start)
            time.sleep(3)
            for k, line in enumerate(lines, 1):
                parsed = h.parse(line)
                if parsed is None or parsed[0] == "expect":
                    continue
                if play.poll() is not None:
                    raise RuntimeError(f"play ended before line {k}: {line}")
                command(line)
            status = play.wait(timeout=60)
        except Exception as e:  # every failure ends the run told
            why = str(e)
            play.kill()
            play.wait()
    text = Path(o.report or log).read_text(encoding="utf-8", errors="replace").splitlines()
    print("\n".join(text[-14:]))
    amiss = h.unmet(h.expects(lines), text)
    print(f"dryrun: status {status}, {why or 'every line played'}; {len(h.expects(lines))} expected, {len(amiss)} amiss")
    print("\n".join(amiss))
    sys.exit(1 if status or why or amiss else 0)


main()
