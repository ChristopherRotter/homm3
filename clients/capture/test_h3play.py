"""Checks of h3play.py's command files that need no game and no display (E24 M5 T7b). From
clients/capture/: `python3 -m unittest test_h3play`."""

import argparse
import contextlib
import io
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np

import h3play

GAMES = Path(__file__).resolve().parent.parent / "map/games"


class CommandFiles(unittest.TestCase):
    def test_a_line_reads_as_its_verb(self):
        self.assertEqual(h3play.parse("click 304 248  # a walk"), ("click", ["304", "248"]))
        self.assertEqual(h3play.parse("key Return"), ("key", ["Return"]))
        # E24 M7 T5d2: the right button's click (a fort's row's hire).
        self.assertEqual(h3play.parse("rclick 100 60"), ("rclick", ["100", "60"]))
        # E24 M7 T6b4: the right button held, then released (what a right press holds open).
        self.assertEqual(h3play.parse("rdown 284 376"), ("rdown", ["284", "376"]))
        self.assertEqual(h3play.parse("drag 640 40 760 150 12"),
                         ("drag", ["640", "40", "760", "150", "12"]))
        self.assertEqual(h3play.parse("rup"), ("rup", []))
        self.assertEqual(h3play.parse("quit"), ("quit", []))
        self.assertIsNone(h3play.parse("   # a comment"))
        self.assertIsNone(h3play.parse(""))
        # E24 M8 T5c3: a word typed into the focused window (the chat's text).
        self.assertEqual(h3play.parse("type hello  # the chat"), ("type", ["hello"]))
        for bad in ("drag 640 40 800 150 12", "drag 640 40 760 150 0", "drag 640 40 760 150",
                    "click 800 10", "click 1", "rclick 0 600", "rdown 1", "rup 3 4", "wait -1",
                    "press 3 4", "key", "type", "type two words"):
            with self.assertRaises(ValueError):
                h3play.parse(bad)

    def test_an_await_reads_its_point_colour_and_timeout(self):
        # E24 M5 T8 (F6, R6-8): the kept file's waits for a pixel.
        self.assertEqual(h3play.parse("await 179 578 FFF7DE 120  # Auto Combat enabled"),
                         ("await", ["179", "578", "FFF7DE", "120"]))
        for bad in ("await 179 578 fff7de", "await 800 578 fff7de 5", "await 1 2 #fff7d 5",
                    "await 1 2 fff7dg 5", "await 1 2 fff7de 0", "await 1 2 fff7de x"):
            with self.assertRaises(ValueError, msg=bad):
                h3play.parse(bad)

    def test_an_expect_reads_the_rest_of_its_line(self):
        # E24 M6 T8 (R7-8): a text of play's report, spaces kept, its comment not.
        self.assertEqual(h3play.parse("expect the market dialog hosted  # the window"),
                         ("expect", ["the market dialog hosted"]))
        with self.assertRaises(ValueError):
            h3play.parse("expect  # nothing")
        self.assertEqual(h3play.expects(["key c", "expect the spell book opened", "# a", "",
                                         "expect it closed"]),
                         ["the spell book opened", "it closed"])

    def test_the_report_is_checked_in_order_and_for_what_went_amiss(self):
        # E24 M6 T8 (R7-8): the scripted games passed with a window that did not open.
        report = ["colour 0's view:", "  90 ms: the market window opened",
                  "  95 ms: the market window's Trade taken", "  99 ms: the market window opened",
                  "  120 ms: the market window's Buy refused: NoRoom", "read back: 9 of 9 exact"]
        met = ["window opened", "Trade taken", "window opened", "Buy refused: NoRoom"]
        self.assertEqual(h3play.unmet(met, report), [])
        # A third opening is not there; the refusal is named by none.
        self.assertEqual(len(h3play.unmet(["window opened"] * 3, report)), 2)
        # A file that expects nothing says so, and fails nothing.
        self.assertFalse(h3play.verdict([], report)[1])
        self.assertIn("nothing", h3play.verdict([], report)[0][0])
        self.assertEqual(h3play.verdict(met, report), (["expect: 4 of the report, 0 amiss"], False))
        said, amiss = h3play.verdict(["window opened"] * 3, report)
        self.assertTrue(amiss)
        self.assertEqual(len(said), 3)
        why = h3play.unmet(["Trade taken", "Trade taken"], report)
        self.assertEqual(len(why), 2)
        self.assertIn("from its line 4 on: Trade taken", why[0])
        self.assertIn("not expected: 120 ms", why[1])
        # A file that expects nothing is not checked.
        self.assertEqual(h3play.unmet([], report), [])

    def test_the_two_windows_game_reads(self):
        # E24 M8 T7e: each line for a window (`red`, `blue`), or for one way in (`blue@search`).
        path = GAMES / "begin.online.windows.txt"
        for line in path.read_text(encoding="utf-8").splitlines():
            text = line.split("#", 1)[0].split(maxsplit=1)
            if text and text[0] == "files":
                self.assertIn(text[1].strip(), ("swap", "back"))
            elif text:
                seat, _, way = text[0].partition("@")
                self.assertIn((seat, way), {(s, w) for s in ("red", "blue")
                                            for w in ("", "list", "search")})
                h3play.parse(text[1].replace("{address}", "127.0.0.1:1"))

    def test_the_kept_games_read(self):
        # Every kept command file reads whole and ends in quit (play's end, its replay written), or
        # in over (E24 M8 T8b: the game ended in its lines).
        files = sorted(GAMES.glob("*.window.txt"))
        self.assertTrue(files)
        for path in files:
            # One whose runner plays several programs of it (`computers-saved.window.sh`), each of its
            # `== <part>`s one: the runner knows their ends.
            text = path.read_text(encoding="utf-8")
            kept = re.sub(r"(?m)^== .*$", "", text)
            lines = [h3play.parse(l) for l in kept.splitlines()]
            if kept != text:
                continue
            verbs = [l[0] for l in lines if l]
            # What it expects of the report may follow the quit.
            played = [v for v in verbs if v != "expect"]
            self.assertIn(played[-1], ("quit", "over"), path.name)
            self.assertEqual(played.count("quit") + played.count("over"), 1, path.name)

    def test_a_game_over_in_its_lines_may_expect_after_it(self):
        over = ["over", "", "# its report", "expect play ended: Load"]
        self.assertTrue(h3play.at_over(over))
        self.assertFalse(h3play.at_over(["wait 2", *over]))
        self.assertFalse(h3play.at_over(["quit", "expect play ended"]))

    def test_the_games_in_parts_read(self):
        # The files a script of the same name plays in parts, `== <part>` the head of each: every
        # line of a part is one of the commands.
        files = sorted(GAMES.glob("*.parts.txt"))
        self.assertTrue(files)
        for path in files:
            text = path.read_text(encoding="utf-8")
            before, *parts = re.split(r"^== \w+$", text, flags=re.M)
            self.assertFalse(any(h3play.parse(l) for l in before.splitlines()), path.name)
            self.assertTrue(parts, path.name)
            for part in parts:
                self.assertTrue(any([h3play.parse(l) for l in part.splitlines()]), path.name)

    def test_the_seats_games_read(self):
        # The files `games/seats.sh` drives several windows by: a seat and its command (`report`,
        # `joins` and `journal` the script's own).
        files = [p for p in sorted(GAMES.glob("*.windows.txt"))
                 if p.name != "begin.online.windows.txt"]
        self.assertTrue(files)
        for path in files:
            for line in path.read_text(encoding="utf-8").splitlines():
                text = line.split("#", 1)[0].split(maxsplit=1)
                if text and text[1].split()[0] not in ("report", "joins", "journal"):
                    self.assertIn(text[0], ("red", "blue", "purple"), path.name)
                    self.assertTrue(h3play.parse(text[1]), path.name)


class Runs(unittest.TestCase):
    def test_play_s_paths_are_the_caller_s(self):
        # E24 M5 T8 (F6, R6-3): play runs in clients/, so a relative --out, --map or --install is
        # resolved from the caller's folder first; the records and the replay go with the report.
        opts = argparse.Namespace(map="m.h3m", install="install", out="out", seconds=60)
        args, out = h3play.play_args(Path("/bin/play"), opts)
        here = Path.cwd()
        self.assertEqual(out, here / "out")
        self.assertEqual(args[:3], ["/bin/play", "play", str(here / "m.h3m")])
        self.assertEqual(args[args.index("--install") + 1], str(here / "install"))
        self.assertEqual(args[args.index("--records") + 1], str(here / "out"))
        self.assertEqual(args[args.index("--replay") + 1], str(here / "out/game.toml"))
        self.assertEqual(args[args.index("--check") + 1], "60")
        # E24 L2: nobody plays the computers' colours unless told.
        self.assertEqual(args[args.index("--computers") + 1], "idle")
        opts.computers = "fair"
        args, _ = h3play.play_args(Path("/bin/play"), opts)
        self.assertEqual(args[args.index("--computers") + 1], "fair")
        # E24 M5's follow-up: --measure times the frames without reading them back.
        opts.measure = True
        args, _ = h3play.play_args(Path("/bin/play"), opts)
        self.assertNotIn("--check", args)
        self.assertEqual(args[args.index("--measure") + 1], "60")
        # E24 M6 T3c2b2: --drawn-cursor draws the cursor into the frames read back.
        self.assertNotIn("--drawn-cursor", args)
        opts.drawn_cursor = True
        args, _ = h3play.play_args(Path("/bin/play"), opts)
        self.assertEqual(args[-1], "--drawn-cursor")
        # E24 M7 T6c4: --humans names play's humans.
        self.assertNotIn("--humans", args)
        opts.humans = "0"
        args, _ = h3play.play_args(Path("/bin/play"), opts)
        self.assertEqual(args[-2:], ["--humans", "0"])
        # E24 M6 T8: --duration times play's turns.
        self.assertNotIn("--duration", args)
        opts.duration = 0
        args, _ = h3play.play_args(Path("/bin/play"), opts)
        self.assertEqual(args[-2:], ["--duration", "0"])
        # E24 M6 T9: --bonus the humans' starting bonus.
        self.assertNotIn("--bonus", args)
        opts.bonus = "artifact"
        args, _ = h3play.play_args("play", opts)
        self.assertEqual(args[-2:], ["--bonus", "artifact"])
        # E24 M6 T9: --sound plays on the dummy driver, not muted.
        self.assertIn("--mute", args)
        opts.sound = True
        args, _ = h3play.play_args(Path("/bin/play"), opts)
        self.assertNotIn("--mute", args)
        # E24 M6 T9: the engine's seed and the original's slips.
        self.assertFalse({"--seed", "--bugs"} & set(args))
        opts.seed, opts.bugs = 1, "original"
        args, _ = h3play.play_args(Path("/bin/play"), opts)
        self.assertEqual(args[-4:], ["--seed", "1", "--bugs", "original"])

    def test_a_seat_s_window_is_connect_s_with_play_s_window_flags(self):
        # E24 M8 T5c3: `run --connect` runs a server's seat in a window: connect's own arguments
        # as given (shell-split), then the window's flags as play's, the install absolute.
        opts = argparse.Namespace(connect="ws://127.0.0.1:7979 --upload 'Judgement Day.h3m' "
                                  "--player 0 --drop 2", install="install", out="out",
                                  seconds=300)
        args, out = h3play.connect_args(Path("/bin/view"), opts)
        here = Path.cwd()
        self.assertEqual(out, here / "out")
        self.assertEqual(args[:8], ["/bin/view", "connect", "ws://127.0.0.1:7979", "--upload",
                                    "Judgement Day.h3m", "--player", "0", "--drop"])
        self.assertEqual(args[8:], ["2", "--window", "--install", str(here / "install"),
                                    "--mute", "--scale", "1", "--check", "300"])
        opts.measure, opts.drawn_cursor = True, True
        args, _ = h3play.connect_args(Path("/bin/view"), opts)
        self.assertNotIn("--check", args)
        self.assertEqual(args[-3:], ["--measure", "300", "--drawn-cursor"])

    def test_our_moment_is_a_number_or_the_close_after_the_longest_pause(self):
        # E24 M6 T9: the map shows no frame under a window.
        times = [0, 180, 360, 4100, 4280]
        self.assertEqual(h3play.our_moment("360", times), 360)
        self.assertEqual(h3play.our_moment("close", times), 4100)
        self.assertEqual(h3play.our_moment("close+180", times), 4280)
        with self.assertRaises(SystemExit):
            h3play.our_moment("close", [0])

    def test_play_s_frames_against_a_recording_s(self):
        # E24 M6 T9 (design-m6 §6.59): aligned at a moment of each, compared at every change of
        # either after it: the same content the same, a pixel off or a change missed told.
        with tempfile.TemporaryDirectory() as tmp:
            ours, theirs = Path(tmp) / "ours", Path(tmp) / "theirs"
            (theirs / "frames").mkdir(parents=True)
            ours.mkdir()
            grey, red = np.full((4, 6), 0x8410, np.uint16), np.full((4, 6), 0xF800, np.uint16)
            wide = {0x8410: 0x848284, 0xF800: 0xFF0000}
            for t, screen in ((100, grey), (165, red), (230, grey)):
                np.savez_compressed(theirs / "frames" / f"t{t:05d}.npz", screen=screen)
            for t, colour in ((7100, 0x8410), (7165, 0xF800), (7230, 0x8410)):
                np.full((4, 6), wide[colour], "<u4").tofile(ours / f"t{t:07d}.xrgb")
            opts = argparse.Namespace(frames=str(ours), recording=str(theirs), at="100:7100",
                                      ms=None, mask=None)
            with contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertEqual(h3play.against(opts), 0)
            self.assertIn("+65: 0 differing", said.getvalue())
            # A change passed over; outside a mask nothing differs.
            (ours / "t0007165.xrgb").unlink()
            with contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertEqual(h3play.against(opts), 1)
            self.assertIn("+65: 24 differing in (0, 0) to (5, 3)", said.getvalue())
            opts.mask = ["0,0,6,4"]
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(h3play.against(opts), 0)

    def test_two_replays_are_one_game_with_a_window_s_walks_folded(self):
        # E24 L7: a window's walk is a `walk` and its host's steps, a script's one `move`.
        def said(one, other, hashes=("0x1", "0x1")):
            with tempfile.TemporaryDirectory() as folder:
                paths = [Path(folder) / name for name in ("one.toml", "other.toml")]
                for path, commands, final in zip(paths, (one, other), hashes):
                    path.write_text(f"commands = {json.dumps(commands)}\n"
                                    f"[result]\nfinal_hash = \"{final}\"\n", encoding="utf-8")
                with contextlib.redirect_stdout(io.StringIO()) as out:
                    differ = h3play.same(argparse.Namespace(replays=paths))
                return differ, out.getvalue()

        script = ["0 move 3 5,7,0 6,8,0", "0 move 3 7,8,0", "0 end-turn"]
        window = ["0 walk 3 5,7,0 6,8,0", "system for 0 step", *script[1:]]
        self.assertEqual(said(window, script), (False, "same: 3 commands, one game\n"))
        # One its player stopped, a command more, another end.
        stopped = [window[0], "0 answer stop", *script[1:]]
        differ, line = said(stopped, script)
        self.assertTrue(differ)
        self.assertIn("command 2 differs: 0 answer stop | 0 move 3 7,8,0", line)
        self.assertIn("command 3 differs: 0 end-turn | None", said(window, script[:2])[1])
        self.assertIn("[result] differs", said(window, script, ("0x1", "0x2"))[1])

    def test_a_play_that_outlasts_its_time_is_killed_and_fails(self):
        # E24 M5 T8 (F6, R6-3): a run that hung exits 1, not 0 (`kill` sets no status).
        quick = subprocess.Popen([sys.executable, "-c", "raise SystemExit(3)"])
        self.assertEqual(h3play.ended(quick, 30), 3)
        hung = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"])
        self.assertEqual(h3play.ended(hung, 0.2), 1)
        self.assertIsNotNone(hung.returncode)


if __name__ == "__main__":
    unittest.main()
