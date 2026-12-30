"""Checks of h3shell.py's parts that need no game, no Wine and no display (E27 M1 T2). From
clients/capture/: `python3 -m unittest test_h3shell` (numpy, as the harness)."""

import gzip
import re
import tempfile

import numpy as np
import tomllib
import unittest
from pathlib import Path
from unittest import mock

import h3drive
import h3shell

KEY = h3drive.SETTINGS_KEY
SETUP_REG = (
    "REGEDIT4\r\n\r\n"
    f"[{KEY}]\r\n"
    '"AppPath"="D:\\\\"\r\n"Show Intro"=dword:00000000\r\n"Main Game Full Screen"=dword:00000001\r\n'
    "\r\n[HKEY_CURRENT_USER\\Software\\Wine\\Drivers]\r\n\"Audio\"=\"\"\r\n"
)


def known_verbs():
    """The steps `Run.do` takes: its `verb == "…"` and `verb in (…)` tests."""
    src = Path(h3shell.__file__).read_text()
    known = set(re.findall(r'verb == "([a-z-]+)"', src))
    for group in re.findall(r"verb in \(([^)]*)\)", src):
        known |= set(re.findall(r'"([a-z-]+)"', group))
    return known


class Settings(unittest.TestCase):
    """A run's settings: the key removed, setup.sh's values, the base's, the recipe's last."""

    def written(self, values):
        with tempfile.TemporaryDirectory() as tmp:
            game = Path(tmp) / "game"
            game.mkdir()
            (Path(tmp) / "h3.reg").write_bytes(SETUP_REG.encode("cp1252"))
            with mock.patch.object(h3drive, "GAME_DIR", game):
                return h3shell.registry_file(values).decode("cp1252")

    def test_the_key_is_removed_before_it_is_written(self):
        text = self.written({})
        self.assertLess(text.index(f"[-{KEY}]"), text.index(f"[{KEY}]"))
        self.assertTrue(text.startswith("REGEDIT4\r\n\r\n"))

    def test_a_recipe_value_comes_after_setups_so_it_wins(self):
        text = self.written({"Show Intro": 1})
        section = text[text.index(f"[{KEY}]"):].split("\r\n\r\n", 1)[0]
        lines = section.split("\r\n")
        self.assertEqual(lines[-1], '"Show Intro"=dword:00000001')
        self.assertLess(lines.index('"Show Intro"=dword:00000000'), len(lines) - 1)
        # The base settings come before the recipe's, which may override them.
        self.assertIn('"First Time"=dword:00000000', lines)
        self.assertIn('"Bink Video"=dword:00000001', lines)

    def test_the_recipe_overrides_a_base_setting(self):
        section = self.written({"Bink Video": 0}).split(f"[{KEY}]", 1)[1].split("\r\n\r\n")[0]
        self.assertEqual(section.rstrip("\r\n").split("\r\n")[-1], '"Bink Video"=dword:00000000')

    def test_the_other_keys_stay(self):
        self.assertIn("[HKEY_CURRENT_USER\\Software\\Wine\\Drivers]", self.written({}))


class ViewerSettings(unittest.TestCase):
    """The viewer's settings file (E27 M5 T2b1): the registry a run starts from, as the client's
    `[battle]` and `[system]` tables."""

    def tables(self, recipe):
        return tomllib.loads(h3shell.viewer_settings(recipe))

    def test_setup_s_values_with_the_effects_at_0(self):
        t = self.tables({"id": "x"})
        self.assertEqual(t["battle"]["music_volume"], 0)
        self.assertEqual(t["battle"]["sound_volume"], 0)
        self.assertEqual(t["battle"]["animate_spellbook"], 0)
        self.assertEqual(t["system"]["show_route"], 1)
        self.assertEqual(t["system"]["bink_video"], 1)
        # A value the registry lacks is left out (the reader's 0).
        self.assertNotIn("walk_speed", t["system"])
        self.assertNotIn("show_intro", t["system"])

    def test_the_recipe_s_registry_wins_but_the_effects(self):
        t = self.tables({"id": "x", "registry": {"Walk Speed": 3, "Music Volume": 5,
                                                 "Sound Volume": 7, "Town Outlines": 1}})
        self.assertEqual((t["system"]["walk_speed"], t["system"]["town_outlines"]), (3, 1))
        self.assertEqual((t["battle"]["music_volume"], t["battle"]["sound_volume"]), (5, 0))

    def test_a_sound_recipe_has_h3drive_s_volume(self):
        t = self.tables({"id": "x", "sound": True})
        self.assertEqual(t["battle"]["sound_volume"], h3drive.SOUND_VOLUME)
        self.assertEqual(t["battle"]["last_sound_volume"], h3drive.SOUND_VOLUME)


class Kept(unittest.TestCase):
    def test_a_shot_and_a_clip(self):
        self.assertEqual(h3shell.kept_line("m", ("menu", "shot", 10, "ab")), "m menu t10 ab")
        clip = ("logo", "clip", 0, (3, 0, 140, "cd"))
        self.assertEqual(h3shell.kept_line("s", clip), "s logo clip 3@0-140 cd")
        entry = h3shell.clip_entry([(0, "aa"), (40, "bb")])
        self.assertEqual(entry[:3], (2, 0, 40))

    def test_a_sample(self):
        sample = ("sound1", "sound", 120, (2, 87, 1))
        self.assertEqual(h3shell.kept_line("m", sample), "m sound1 t120 ch2 87ms x1")

    def test_a_voice(self):
        # E27 M2 T5b2: a clip's sound, its end empty while it still played.
        self.assertEqual(h3shell.kept_line("r", ("voice1", "voice", 10, ("smacker", 2000, 70))),
                         "r voice1 smacker t10-2000 v70")
        self.assertEqual(h3shell.kept_line("r", ("voice2", "voice", 5493, ("bink", None, 127))),
                         "r voice2 bink t5493- v127")

    def test_the_clips_sound_log_gives_each_voice_once(self):
        # xdd.dll's 7.: a Smacker clip's buffer (its Play from the service, its Stop and Release
        # at SmackClose), a Bink clip's sample (its first load, a pause at a skip, its release),
        # one closed before it played (no voice); the times from the frozen start.
        at = h3shell.FROZEN_AT
        log = [f"{at} use 0 0", f"{at} create 45056 88200", f"{at} timer 75 65561",
               f"{at} pan -7 0", f"{at} volume -517 0", f"{at + 10} play 0 1",
               f"{at + 5000} play 0 1", f"{at + 5343} timer-killed 1 0",
               f"{at + 5343} stop 40348 0", f"{at + 5343} release 0 0",
               f"{at + 5493} bink-minimum 2048 22050", f"{at + 5493} bink-allocate 0 0",
               f"{at + 5493} bink-volume 127 0", f"{at + 5493} bink-load 0 2048",
               f"{at + 5493} bink-play 0 88200", f"{at + 5560} bink-load 1 2048",
               f"{at + 12000} bink-stop 0 0", f"{at + 12000} bink-release 0 0",
               f"{at + 13000} create 45056 88200", f"{at + 13000} stop 0 0",
               f"{at + 13000} release 0 0", "a torn line"]
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "clipsound"
            path.write_text("".join(line + "\n" for line in log))
            self.assertEqual(h3shell.clip_voices(path),
                             [("smacker", 10, 5343, 70), ("bink", 5493, 12000, 127)])
            self.assertEqual(h3shell.clip_voices(Path(tmp) / "none"), [])

    def test_a_volume_index_inverts_smackw32s_table(self):
        self.assertEqual(h3shell.volume_index(-517), 70)
        self.assertEqual(h3shell.volume_index(0), 127)
        self.assertEqual(h3shell.volume_index(-6), 126)
        self.assertEqual(h3shell.volume_index(-10000), 0)
        self.assertEqual(h3shell.volume_index(1), "unknown1")

    def test_a_mask_leaves_its_box_out_of_the_digest(self):
        a = np.zeros((600, 800), dtype=np.uint16)
        b = a.copy()
        b[100, 400] = 0xFFFF
        self.assertNotEqual(h3shell.digest(a), h3shell.digest(b))
        box = h3shell.mask_box("180,96,620,124")
        self.assertEqual(h3shell.digest(a, [box]), h3shell.digest(b, [box]))
        self.assertEqual(b[100, 400], 0xFFFF)  # the frame itself left as it was
        for bad in ("1,2,3", "5,0,5,9", "0,9,5,9", "a,0,5,9"):
            with self.assertRaises(ValueError, msg=bad):
                h3shell.mask_box(bad)

    def test_the_masks_follow_the_steps(self):
        steps = ["shot:a", "mask:0,0,1,1", "shot:b", "clip:c:100", "mask:2,2,3,3", "shot:d",
                 "unmask", "clip-until:e:main_menu"]
        self.assertEqual(h3shell.shot_masks(steps), {
            "a": [], "b": [(0, 0, 1, 1)], "c": [(0, 0, 1, 1)],
            "d": [(0, 0, 1, 1), (2, 2, 3, 3)], "e": []})

    def test_a_viewer_line_matches_either_run_of_the_original(self):
        self.assertEqual(h3shell.originals("m a t10 ab"), ["m a t10 ab"])
        self.assertEqual(h3shell.originals("s clips clip 3@0-9 ab differs clip 3@0-8 cd"),
                         ["s clips clip 3@0-9 ab", "s clips clip 3@0-8 cd"])
        self.assertEqual(h3shell.compared("m", "a", None, "m a t10 ab"), "not drawn")
        self.assertEqual(h3shell.compared("m", "a", "m a t10 ab", "m a t10 ab"), "exact")
        self.assertEqual(h3shell.compared("m", "a", "m a t20 ab", "m a t10 ab"),
                         "the original's pixels at t20, not t10")
        self.assertTrue(h3shell.compared("m", "zz-none", "m a t10 cd", "m a t10 ab")
                        .startswith("not the original's"))
        # E27 M2 T6a: a press's sample is compared as a line, its fields named.
        self.assertEqual(h3shell.compared("m", "sound1", "m sound1 t0 ch1 151ms x1",
                                          "m sound1 t0 ch0 151ms x1"),
                         "not the original's (t0 ch0 151ms x1: the viewer's t0 ch1 151ms x1)")

    def test_two_runs_that_differ_keep_both(self):
        a, b = ("menu", "shot", 10, "ab"), ("menu", "shot", 20, "ab")
        self.assertEqual(h3shell.kept_line("m", a, b), "m menu t10 ab differs t20 ab")
        self.assertEqual(h3shell.kept_line("m", a, a), "m menu t10 ab")

    def test_every_recipe_parses_and_its_ids_are_unique(self):
        recipes = h3shell.all_recipes()
        self.assertTrue(recipes)
        verbs = known_verbs()
        for r in recipes:
            for step in r["steps"]:
                self.assertIn(step.split(":")[0], verbs, f"{r['id']}: {step}")
            names = [s.split(":")[1] for s in r["steps"]
                     if s.split(":")[0] in ("shot", "box", "clip", "clip-until")]
            self.assertEqual(len(names), len(set(names)), f"{r['id']}: a shot's name twice")

    def test_every_verb_is_in_the_steps_doc(self):
        for verb in known_verbs():
            self.assertRegex(h3shell.STEPS, rf"(?m)(^  |\| ){re.escape(verb)}\b", verb)

    def test_every_screen_a_recipe_waits_for_has_probes(self):
        known = h3shell.screens()
        for r in h3shell.all_recipes():
            for step in r["steps"]:
                verb, _, arg = step.partition(":")
                if verb in ("until", "check"):
                    for name in arg.split(":")[0].split("|"):
                        self.assertIn(name, known, f"{r['id']}: {step}")
                elif verb == "clip-until":
                    for name in arg.split(":")[1].split("|"):
                        self.assertIn(name, known, f"{r['id']}: {step}")

    def test_the_viewers_record_names_only_recipes(self):
        ids = {r["id"] for r in h3shell.all_recipes()}
        for ident, _ in h3shell.read_drawn():
            self.assertIn(ident, ids)

    def test_the_kept_files_name_only_recipes_of_their_group(self):
        for path in h3shell.KEPT.glob("*.txt"):
            ids = {r["id"] for r in h3shell.load_group(path.stem)}
            for line in path.read_text().splitlines():
                if line and not line.startswith("#"):
                    self.assertIn(line.split(" ", 1)[0], ids, f"{path.name}: {line}")

    def test_every_made_game_is_its_makers(self):
        # E27 M4 T4a: a recipe's `made_games` name a maker recipe and one of its `makes`; a made
        # save's name has no space (the kept lines and steps split on it).
        by_id = {r["id"]: r for r in h3shell.all_recipes()}
        for r in by_id.values():
            for name in r.get("makes", []):
                self.assertNotIn(" ", name, r["id"])
            for made in r.get("made_games", []):
                self.assertIn(made["by"], by_id, r["id"])
                self.assertIn(made["file"], by_id[made["by"]].get("makes", []), r["id"])

    def test_a_made_game_is_made_again_when_its_recipe_changed(self):
        maker = {"id": "maker", "group": "g", "makes": ["a.GM1"], "steps": []}
        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(h3shell, "MADE_GAMES", Path(tmp)), \
                mock.patch.object(h3shell, "all_recipes", return_value=[maker]), \
                mock.patch.object(h3shell, "Run") as run:
            folder = Path(tmp) / "maker"

            def made(*_):
                folder.mkdir(exist_ok=True)
                (folder / "a.GM1").write_bytes(b"save")
                (folder / "made.txt").write_text(h3shell.recipe_digest(maker) + "\n")

            run.return_value.play.side_effect = made
            path = h3shell.made_game({"by": "maker", "file": "a.GM1"})
            self.assertEqual(path, folder / "a.GM1")
            self.assertEqual(run.call_count, 1)
            # Made by this recipe: taken as it is.
            h3shell.made_game({"by": "maker", "file": "a.GM1"})
            self.assertEqual(run.call_count, 1)
            # The recipe changed (its group left out of the digest): made again.
            (folder / "made.txt").write_text("another\n")
            h3shell.made_game({"by": "maker", "file": "a.GM1"})
            self.assertEqual(run.call_count, 2)
            self.assertEqual(h3shell.recipe_digest(maker),
                             h3shell.recipe_digest({**maker, "group": "other"}))
            with self.assertRaises(RuntimeError):
                h3shell.made_game({"by": "maker", "file": "b.GM1"})

    def test_the_groups_screens_files_parse(self):
        for path in h3shell.SHELL.glob("*.screens.toml"):
            for name, entry in tomllib.loads(path.read_text()).items():
                if name != "button":
                    self.assertEqual(len(entry["probes"]), 12, f"{path.name}: {name}")


class HdSettings(unittest.TestCase):
    """HD's settings file of a run (E29 M1 T2)."""

    DEFAULTS = "\r\n".join(["<Version> = 1", "<HD+> = 1", "<HD+.Settings>", "<Quick Combat>",
                            "<UI.Battle.Queue> = 1  {0, 1}", ""])

    def test_each_value_takes_its_own_line(self):
        out = h3shell.hd_settings(self.DEFAULTS, {"HD+": 0, "Quick Combat": 1, "UI.Battle.Queue": 0})
        self.assertEqual(out.split("\r\n"), [
            "<Version> = 1", "<HD+> = 0", "<HD+.Settings>", "<Quick Combat> = 1",
            "<UI.Battle.Queue> = 0", "", "<HD.QuickCombat>"])

    def test_hd_plus_s_own_switch_is_added(self):
        out = h3shell.hd_settings(self.DEFAULTS, {"HD.QuickCombat": 0})
        self.assertTrue(out.endswith("\r\n<HD.QuickCombat> = 0"))

    def test_a_key_hd_does_not_know_is_refused(self):
        with self.assertRaisesRegex(RuntimeError, "0 lines of <Quick Combt>"):
            h3shell.hd_settings(self.DEFAULTS, {"Quick Combt": 1})

    def test_the_hd_recipes_name_their_instance(self):
        for recipe in h3shell.load_group("hd"):
            with self.subTest(recipe["id"]):
                self.assertEqual(recipe["exe"], h3drive.HD_EXE)
                self.assertIn(recipe["size"], ("800x600", "1024x768", "1180x664", "1920x1080"))
                given = [k for k in ("maps", "situation", "map_situation") if k in recipe]
                self.assertEqual(len(given), 1, given)

    def test_the_extras_are_off_unless_a_recipe_wants_them(self):
        # Every key HD's defaults know (`hd_settings` refuses another), the switch off or as it is.
        text = "\r\n".join(f"<{k}> = 1" for k in h3shell.HD_EXTRAS_OFF)
        out = h3shell.hd_settings(text, h3shell.HD_EXTRAS_OFF)
        self.assertEqual(out.count(" = 0"), len(h3shell.HD_EXTRAS_OFF))
        self.assertFalse(set(h3shell.HD_EXTRAS_OFF) & set(h3shell.HD_SETTINGS))


class Sizes(unittest.TestCase):
    """A recipe at several sizes, its points placed by what they stand on (E29 M2 T2; the rules
    and the numbers: docs/rules/surveys/E29-hd.md, section 3)."""

    def test_every_anchor_is_the_original_s_place_at_the_original_s_size(self):
        for kind in ("", "c", "b", "g", "r", "h"):
            self.assertEqual(h3shell.anchor(kind, (800, 600)), (0, 0), kind)
        with self.assertRaisesRegex(ValueError, "no anchor `q`"):
            h3shell.anchor("q", (800, 600))

    def test_the_survey_s_places(self):
        at = {(1024, 768): {"c": (112, 84), "b": (112, 64), "g": (80, 60), "r": (224, 0),
                            "h": (96, 64)},
              (1180, 664): {"c": (190, 32), "b": (190, 12), "g": (154, 12), "r": (380, 0),
                            "h": (192, 32)},
              (1920, 1080): {"c": (560, 240), "b": (560, 220), "g": (500, 207), "r": (1120, 0),
                             "h": (544, 224)}}
        for size, places in at.items():
            for kind, place in places.items():
                self.assertEqual(h3shell.anchor(kind, size), place, f"{kind} at {size}")
        # Below the threshold the battle's window is the original's, centred.
        self.assertEqual(h3shell.anchor("b", (1024, 663)), h3shell.anchor("c", (1024, 663)))

    def test_a_step_s_point_or_box_is_placed_and_nothing_else(self):
        size = (1024, 768)
        for step, there in (("click:c643,75", "click:755,159"), ("move:560,40", "move:560,40"),
                            ("click-wait:c497,553:3000", "click-wait:609,637:3000"),
                            ("mask:r679,228,743,292", "mask:903,228,967,292"),
                            ("box:hero:c64,7,736,593", "box:hero:176,91,848,677"),
                            ("click:h208,280", "click:304,344"), ("step:200:50", "step:200:50"),
                            ("shot:c1", "shot:c1"), ("up", "up"), ("unmask", "unmask")):
            self.assertEqual(h3shell.placed(step, size), there)
        for step in ("click:c643", "move:c1,2,3", "click:C1,2", "mask:"):
            with self.assertRaises(ValueError, msg=step):
                h3shell.placed(step, size)

    def test_a_recipe_stands_for_one_a_size(self):
        recipe = {"id": "a", "group": "g", "sizes": ["800x600", "1180x664"],
                  "steps": ["click:c1,2", "tall:mask:r0,0,1,1", "shot:s"]}
        small, tall = h3shell.sized(recipe)
        self.assertEqual((small["id"], small["size"], small["base"]), ("a@800x600", "800x600", "a"))
        self.assertEqual(small["steps"], ["click:1,2", "shot:s"])
        self.assertEqual(tall["steps"], ["click:191,34", "mask:380,0,381,1", "shot:s"])
        self.assertNotIn("sizes", tall)
        for only, found in ((None, True), ({"a"}, True), ({"a@1180x664"}, True),
                            ({"a@800x600"}, False), ({"b"}, False)):
            self.assertEqual(h3shell.chosen(tall, only, None), found, only)
        self.assertFalse(h3shell.chosen(tall, None, ["other"]))
        plain = {"id": "b", "group": "g", "steps": []}
        self.assertEqual(h3shell.sized(plain), [plain])

    def test_a_box_is_cut_with_its_masks(self):
        pix = np.arange(12, dtype=np.uint16).reshape(3, 4) + 1
        cut = h3shell.boxed(pix, (1, 0, 3, 2), [(2, 1, 4, 3)])
        self.assertEqual(cut.tolist(), [[2, 3], [6, 0]])
        self.assertEqual(pix[1, 2], 7)
        with self.assertRaisesRegex(ValueError, "leaves the 4 x 3 screen"):
            h3shell.boxed(pix, (1, 0, 5, 2))
        self.assertEqual(h3shell.shot_boxes(["shot:a", "box:b:1,2,3,4"]), {"b": (1, 2, 3, 4)})
        self.assertEqual(h3shell.shot_masks(["mask:0,0,1,1", "box:b:1,2,3,4"]), {"b": [(0, 0, 1, 1)]})

    def test_hd_only_moves_a_box_s_window_between_its_sizes(self):
        kept = h3shell.read_kept("hd")
        boxes = {}
        for recipe in h3shell.load_group("hd"):
            for name in h3shell.shot_boxes(recipe["steps"]):
                line = kept[(recipe["id"], name)]
                if recipe["size"] != "800x600":
                    boxes.setdefault(name, set()).add(line.split()[-1])
        self.assertTrue(boxes)
        for name, digests in boxes.items():
            self.assertEqual(len(digests), 1, f"{name}: {digests}")

    def test_a_viewer_s_install_has_the_recipe_s_map_alone(self):
        with tempfile.TemporaryDirectory() as tmp:
            staged = Path(tmp) / "install"
            (staged / "Maps").mkdir(parents=True)
            (staged / "Maps" / "Other.h3m").write_bytes(b"other")
            (staged / "Heroes3.exe").write_bytes(b"exe")
            own = Path(tmp) / "situation.h3m"
            own.write_bytes(b"own")
            with mock.patch.object(h3shell, "SHIPPED_MAPS", staged / "Maps"):
                made = h3shell.viewer_install(own, Path(tmp) / "viewer")
            self.assertEqual([p.name for p in (made / "Maps").iterdir()], ["situation.h3m"])
            self.assertEqual((made / "Heroes3.exe").read_bytes(), b"exe")
            self.assertEqual((staged / "Maps" / "Other.h3m").read_bytes(), b"other")

    def test_a_recipe_s_own_map_is_compressed_alike_each_time(self):
        def view(args):
            Path(args[args.index("--out") + 1]).write_bytes(b"a plain map")

        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(h3drive, "view", side_effect=view) as made:
            recipe = {"map_situation": "hd.toml"}
            first = h3shell.situation_map(recipe, Path(tmp)).read_bytes()
            self.assertEqual(first, h3shell.situation_map(recipe, Path(tmp)).read_bytes())
            self.assertEqual(gzip.decompress(first), b"a plain map")
            self.assertEqual(made.call_args.args[0][0], str(h3shell.H3MAPVIEW))
            h3shell.situation_map({"situation": "grass.toml"}, Path(tmp))
            self.assertIn("h3-view", made.call_args.args[0][0])


if __name__ == "__main__":
    unittest.main()
