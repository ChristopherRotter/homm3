"""Checks of `h3screens.py` (E24 L8) without the game: the set as it stands, its inputs and what
they choose, ours' arguments. `python3 -m unittest test_h3screens` from here."""

import unittest
from pathlib import Path
from unittest import mock

import h3map
import h3screens


class Screens(unittest.TestCase):
    """The set and its inputs."""

    def test_the_set_reads(self):
        found = h3screens.entries()
        self.assertGreater(len(found), 20)
        for e in found:
            self.assertTrue((h3screens.SCREENS / f"{e['situation']}.toml").exists(), e["id"])
        self.assertEqual([e["id"] for e in h3screens.entries("puzzle-six")], ["puzzle-six"])

    def test_the_inputs(self):
        self.assertEqual(h3screens.split_input("click:dig"), ("click", (300, 266)))
        self.assertEqual(h3screens.split_input("move:4,5"), ("move", (4, 5)))
        self.assertEqual(h3screens.split_input("rightup"), ("rightup", None))
        self.assertEqual(h3screens.ours_input("key:enter"), "key:28")
        self.assertEqual(h3screens.ours_input("right:replay"), "right:300,382")
        self.assertEqual(h3screens.ours_input("release"), "release")
        for bad in ("wave:1,2", "release:1,2", "key:q"):
            with self.assertRaises(ValueError):
                h3screens.split_input(bad)

    def test_what_the_last_input_says(self):
        def said(window, *inputs):
            return h3screens.closes({"window": window, "inputs": list(inputs)})

        self.assertEqual(said("options", "key:p"), "chosen puzzle")
        self.assertEqual(said("options", "key:enter"), "closed")
        self.assertEqual(said("puzzle", "click:ok"), "closed")
        self.assertIsNone(said("puzzle", "press:ok"))
        self.assertIsNone(said("options"))

    def test_the_obelisks_are_the_game_s_order(self):
        sit = {"objects": [{"def": "AvXOblG.def", "at": [9, 3]}, {"def": "AVZgrail.def", "at": [1, 1]},
                           {"def": "AvXOblB.def", "at": [4, 3]}, {"def": "AvXOblG.def", "at": [7, 2]}]}
        self.assertEqual(h3screens.order(sit), [(7, 2), (4, 3), (9, 3)])

    def test_the_view_s_place_is_the_game_s_shift_of_the_grail_s(self):
        # Less (9, 8), each side shifted by at most two tiles, the same for the same tile.
        self.assertEqual([h3screens.origin(at) for at in ((30, 20), (2, 1), (33, 34))],
                         [(21, 13), (-7, -7), (23, 26)])
        for x in range(0, 36, 5):
            left, top = h3screens.origin((x, 35 - x))
            self.assertLessEqual(max(abs(left - x + 9), abs(top - 35 + x + 8)), 2)

    def test_ours_walks_onto_the_marked_ones(self):
        entry = next(e for e in h3screens.entries() if e["id"] == "puzzle-one")
        with self.subTest("the arguments"), mock.patch.object(
                h3map, "run", return_value="puzzle 1 of 8, 6\n") as run:
            import tempfile
            with tempfile.TemporaryDirectory() as out:
                live = Path(out) / "live.toml"
                live.write_text("view = [3, 52, 0]\n")
                (Path(out) / "map.h3m").write_bytes(b"a map")
                lines = h3screens.ours(entry, Path(out), live, Path(out) / "ours.png")
                self.assertEqual((Path(out) / "script.txt").read_text(), "0 to 0 10,58,0\n")
            args = [str(a) for a in run.call_args.args]
            self.assertEqual(args[1], "puzzle")
            self.assertEqual(args[args.index("--view") + 1], "3,52,0")
            self.assertEqual(args[args.index("--step") + 1], "8")
            # The Grail's place in the view and the view's on the map, as the game shifts it.
            self.assertEqual(args[args.index("--mark") + 1], "9,7")
            self.assertEqual(args[args.index("--origin") + 1], "21,13")
            self.assertEqual(lines, ["puzzle 1 of 8, 6"])


if __name__ == "__main__":
    unittest.main()
