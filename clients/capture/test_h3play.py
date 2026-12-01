"""Checks of h3play.py's command files that need no game and no display (E24 M5 T7b). From
clients/capture/: `python3 -m unittest test_h3play`."""

import unittest
from pathlib import Path

import h3play

GAMES = Path(__file__).resolve().parent.parent / "map/games"


class CommandFiles(unittest.TestCase):
    def test_a_line_reads_as_its_verb(self):
        self.assertEqual(h3play.parse("click 304 248  # a walk"), ("click", ["304", "248"]))
        self.assertEqual(h3play.parse("key Return"), ("key", ["Return"]))
        self.assertEqual(h3play.parse("quit"), ("quit", []))
        self.assertIsNone(h3play.parse("   # a comment"))
        self.assertIsNone(h3play.parse(""))
        for bad in ("click 800 10", "click 1", "wait -1", "press 3 4", "key"):
            with self.assertRaises(ValueError):
                h3play.parse(bad)

    def test_the_kept_games_read(self):
        # Every kept command file reads whole and ends in quit (play's end, its replay written).
        files = sorted(GAMES.glob("*.window.txt"))
        self.assertTrue(files)
        for path in files:
            lines = [h3play.parse(l) for l in path.read_text(encoding="utf-8").splitlines()]
            verbs = [l[0] for l in lines if l]
            self.assertEqual(verbs[-1], "quit", path.name)
            self.assertEqual(verbs.count("quit"), 1, path.name)


if __name__ == "__main__":
    unittest.main()
