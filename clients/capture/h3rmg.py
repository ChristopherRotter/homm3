#!/usr/bin/env python3
"""The original's random map generator as an oracle (E14 T1b1, *provisional*;
docs/lanes/rmg/ORACLE.md).

Runs the original under Wine as the shell's recipes run it (h3shell.py: a fresh start, the clock
frozen from the game's first read), with its date fixed (xdd.dll's H3TIME, xdd.c's 9.: the
generator's seed is time() in seconds), sets the scenario screen's Random Map tab to a case's
choices (none Random: a Random choice draws from the game's earlier state, survey §1.1), presses
Begin and keeps the map the generator wrote into the run's random_maps/ (gzip). The map is the
original's output: it stays in <out> (default clients/out/rmg; local, never in git, ADR-0009);
only its digests and the choices that made it are kept (rmg/kept.txt).

  h3rmg.py one --seed <s> [--size S|M|L|XL] [--levels 1|2] [--players <n>] [--teams <t>]
               [--computers <c>] [--computer-teams <t>] [--water none|normal|islands]
               [--monsters weak|normal|strong] [--version roe|ab|sod] [--towns <c>:<t>,...]
               [--before "<step>;..."] [--again] [--phases] [--sandbox-env] [--out <dir>]
      One case: the map's digests, its seed and template as its description names them.
      --version and --towns (E14 T7e) set the generator's version (the screen's is SoD's) and
      colours' town choices (colour 0 red to 7, town -1 Random to 8 Conflux) past the screen
      (xdd.dll's H3RMGVERSION and H3RMGTOWN, xdd.c's 10.), as a case's `version` and `towns`;
      the map's format is checked against the version.
      --before plays h3shell steps on the main menu first (another history before the
      generation, for the memory-dependent draws; survey §2.6); --again generates a second map
      in the same game (the system options' Main Menu, then the same choices again);
      --sandbox-env gives the game the sandbox's environment, not the fixed one (h3drive's
      H3_FIXED_ENV, E14 T3a: the generator's uninitialised bytes follow it); --phases
      (E14 T1b2) runs the phase oracle as well (xdd.dll's H3RMG, xdd.c's 10.): every draw of
      the generation logged with its site, the cells dumped after each step, the memory record
      (E14 T3a: the x87 control word, the zones as rmg_zone_generator_init finds them; E14
      T3c: the zone generators after each step), in
      <out>/clock (rmg<g>.draws, rmg<g>-<step>.cells, rmg<g>.memory), and their digests printed.
  h3rmg.py corpus [--only <id>,...] [--twice] [--again] [--phases] [--record] [--sandbox-env]
                  [--out <dir>]
      Each case of rmg/corpus.toml, against rmg/kept.txt: `ok` (as kept), `CHANGED`, `new`;
      --twice runs each case again from a fresh start, --again makes a second map in the same
      game, and either fails on a difference; --phases runs the phase oracle and compares the
      log's and the dumps' digests with rmg/phases.txt too; --record writes the kept lines (the
      first map's; with --phases its phases', step 2's zone bytes, rmg/zones.txt, and the zone
      generators after step 1, rmg/layout.txt, and those step 2 appended or changed,
      rmg/water.txt, as well).
  h3rmg.py phases [--only <id>,...] [--runs] [--out <dir>]
      The phase oracle's logs (a `corpus --phases` run's first maps) against survey §2.6: per
      phase, each site that drew, in how many cases and how often, marked `NOT IN §2.6` when
      the survey's row for that phase does not list it (its "any object made" sites count in
      every phase), and whether 0x532A5B draws in step 2. --runs prints each case's log per
      phase as its sites in order, a repeat of one site as `site×n`.
  h3rmg.py memory [--only <id>,...] [--against <dir>] [--out <dir>]
      The memory records of a `corpus --phases` run (E14 T3a; RMG-QUIRK-1): per case, run and
      map the control word and step 2's zones (temporary or water, their set town types; above
      0 the constructor draws 0x532A5B); --against another run's output names the zone fields
      (zones.txt's) that differ there.
  h3rmg.py read [--out <dir>]
      Each case's first map in <out> read by h3_map's reader, imported and validated in a game
      of its players (h3-map's original-data check, `cargo run -p h3-map --example
      original_data`, over a folder of them): how many were read, each one refused and why, the
      import by outcome. Its counts against the shipped maps' surveys do not apply and are left
      out. Exits 1 unless every map was read.
  h3rmg.py templates
      The template each case's seed draws, predicted from either archive's rmg.txt (the staged
      original-data/extracted/<archive>/Rmg.txt) by the survey's reading (§1.4, §1.5, §2.1: the
      templates kept for the size index and the players, then the first rand() after
      srand(seed) modulo their count; none of the corpus's water is Random), against the one
      kept.txt names. Exits 1 unless SoD's table (H3bitmap.lod's, the one the game reads:
      ORACLE.md) predicts every kept case.

Exits 1 when a case failed, changed or differed between its runs.
"""
import argparse
import csv
import gzip
import hashlib
import io
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import time
import tomllib
from pathlib import Path

import h3drive
import h3shell

HERE = Path(__file__).resolve().parent
RMG = HERE / "rmg"
CORPUS = RMG / "corpus.toml"
KEPT = RMG / "kept.txt"
OUT = h3shell.ROOT / "clients" / "out" / "rmg"
# A map of the scenario list (the screen needs one; the random map is chosen over it).
LIST_MAP = "Arrogance.h3m"

# The tab's buttons at 800 x 600 (E27 design §3.16; the shell's `adv-random` recipe): a choice's
# point by its value.
SIZES = {"S": 183, "M": 230, "L": 277, "XL": 324}
SIZE_Y = 97
LEVELS = (371, 97)  # toggles one level and two
WATER = {"none": 111, "normal": 196, "islands": 281}
WATER_Y = 435
MONSTERS = {"weak": 111, "normal": 196, "strong": 281}
MONSTERS_Y = 501
BEGIN = (497, 555)
TAB = (514, 115)
PARK = "move:790,300"
# The levels the tab shows at its first opening in a fresh start (observed, ORACLE.md).
DEFAULT_LEVELS = 2
# How long a generation may take in real time (2 to 3 s whatever the size, ORACLE.md; a wide
# bound).
GENERATION_LIMIT = 120.0
# After this long without a file, an OK box means the original refused the choices (GENRLTXT 750
# to 752, survey §1.2), looked for every REFUSAL_EVERY seconds.
REFUSAL_AFTER = 5.0
REFUSAL_EVERY = 5.0
# The path from the adventure map back to the main menu (--again; seen, ORACLE.md): the panel's
# System Options button, their Main Menu, the question's OK.
TO_MAIN_MENU = ["click:727,309", "click:565,437", "press:ok"]
# The game's clock moved on after a map's start, before the first input there (in 100 ms steps).
SETTLE_STEPS = 30
# The description's words for the choices (survey §1.6): the size in tiles, the monster strength
# 2 to 4 (the dialog's 0 to 2 plus 2, §1.2).
SIZE_TILES = {"S": 36, "M": 72, "L": 108, "XL": 144}
STRENGTH = {"weak": 2, "normal": 3, "strong": 4}

CHOICES = ("size", "levels", "players", "teams", "computers", "computer_teams", "water",
           "monsters")
DEFAULTS = {"size": "M", "levels": 1, "players": 2, "teams": 0, "computers": 0,
            "computer_teams": 0, "water": "normal", "monsters": "normal"}


# The generator's version and the colours' town choices set past the scenario screen (E14 T7e;
# xdd.c's 10., ORACLE.md "The versions and the town choices"): a case's `version` (the screen's
# is SoD's) as H3RMGVERSION and the format the map must have; its `towns` ("<colour>:<town>",
# comma-separated; colour 0 red to 7, town -1 Random to 8 Conflux) as H3RMGTOWN.
VERSIONS = {"roe": (0, 0x0E), "ab": (1, 0x15), "sod": (2, 0x1C)}
TOWN_CHOICES = re.compile(r"[0-7]:(-1|[0-8])(,[0-7]:(-1|[0-8]))*")


def parameters(case):
    """The case's parameters set past the scenario screen: the environment's variables for
    xdd.dll (none for a case without `version` and `towns`)."""
    env = {}
    version = case.get("version")
    if version is not None:
        if version not in VERSIONS:
            raise ValueError(f"version {version}")
        env["H3RMGVERSION"] = str(VERSIONS[version][0])
    towns = case.get("towns")
    if towns is not None:
        if not isinstance(towns, str) or not TOWN_CHOICES.fullmatch(towns):
            raise ValueError(f"towns {towns!r}")
        env["H3RMGTOWN"] = towns
    return env


def validate(case):
    """The case's choices, none Random, each within the tab's caps (a disabled button takes no
    press, so a choice past its cap would be the tab's earlier value)."""
    c = {**DEFAULTS, **{k: case[k] for k in CHOICES if k in case}}
    if c["size"] not in SIZES or c["levels"] not in (1, 2):
        raise ValueError(f"size {c['size']}, levels {c['levels']}")
    if not 1 <= c["players"] <= 8 or not 0 <= c["teams"] < max(c["players"], 1):
        raise ValueError(f"players {c['players']}, teams {c['teams']}")
    if not 0 <= c["computers"] <= 8 - c["players"]:
        raise ValueError(f"computers {c['computers']} with {c['players']} players")
    if c["computers"] and not 0 <= c["computer_teams"] < c["computers"]:
        raise ValueError(f"computer teams {c['computer_teams']} of {c['computers']}")
    if c["players"] + c["computers"] < 2:
        raise ValueError("fewer than two players in all (the generator makes them 1 and 1)")
    if c["water"] not in WATER or c["monsters"] not in MONSTERS:
        raise ValueError(f"water {c['water']}, monsters {c['monsters']}")
    return c


def tab_steps(c, levels=DEFAULT_LEVELS):
    """h3shell steps from the scenario list to the tab set to the choices `c`, the tab showing
    `levels` before (its toggle)."""
    steps = [f"click:{TAB[0]},{TAB[1]}", PARK,
             f"click:{SIZES[c['size']]},{SIZE_Y}", PARK]
    if c["levels"] != levels:
        steps += [f"click:{LEVELS[0]},{LEVELS[1]}", PARK]
    steps += [f"click:{85 + 32 * (c['players'] - 1)},169", PARK,
              f"click:{85 + 32 * c['teams']},235", PARK,
              f"click:{85 + 32 * c['computers']},301", PARK]
    if c["computers"]:
        steps += [f"click:{85 + 32 * c['computer_teams']},367", PARK]
    steps += [f"click:{WATER[c['water']]},{WATER_Y}", PARK,
              f"click:{MONSTERS[c['monsters']]},{MONSTERS_Y}", PARK, "shot:tab"]
    return steps


TO_LIST = ["click:643,70", "check:new_game_menu", "click:649,65", PARK, "until:scenario_list"]


def header(raw):
    """The map's format, size, levels, name and description (docs/formats/h3m.md, the header)."""
    fmt, _, size, levels = struct.unpack_from("<IBIB", raw, 0)
    at = 10
    texts = []
    for _ in range(2):
        (n,) = struct.unpack_from("<I", raw, at)
        texts.append(raw[at + 4:at + 4 + n].decode("latin-1"))
        at += 4 + n
    return fmt, size, levels + 1, texts[0], texts[1]


def head_end(raw):
    """Where a generated map's template table starts: after its header and its cells (survey
    `docs/rules/surveys/E14-generator.md` §2.5, "The file"; E14 T7c1). `kept.txt`'s `head=` digests
    the bytes before it. Refuses what the generator never writes (a victory or loss condition, a
    placeholder, disposed hero, rumour or customised hero)."""
    fmt, _, size, levels = struct.unpack_from("<IBIB", raw, 0)
    ab, sod = fmt >= 0x15, fmt >= 0x1C
    at = 10
    for _ in range(2):  # the name and the description
        (n,) = struct.unpack_from("<I", raw, at)
        at += 4 + n
    at += 1 + ab  # the difficulty, AB's level limit
    for _ in range(8):
        human, computer = raw[at], raw[at + 1]
        at += 2
        if not (human or computer):
            at += 13 if sod else 12 if ab else 6
            continue
        at += 1 + sod + (2 if ab else 1) + 1  # the tactic, SoD's town choice, the towns, random
        has_main = raw[at]
        at += 1
        if has_main:
            at += 2 * ab + 3  # AB's generate-hero and type bytes, the position
        at += 1  # a random hero
        hero = raw[at]
        at += 1
        if hero != 0xFF:
            at += 1
            (n,) = struct.unpack_from("<I", raw, at)
            at += 4 + n
        if ab:
            (heroes,) = struct.unpack_from("<I", raw, at + 1)
            if heroes:
                raise RuntimeError("a generated map's colour with heroes")
            at += 5
    if raw[at] != 0xFF or raw[at + 1] != 0xFF:
        raise RuntimeError("a generated map with a victory or loss condition")
    at += 2
    teams = raw[at]
    at += 1 + (8 if teams else 0)
    at += 20 if ab else 16  # the allowed heroes
    if ab:
        if struct.unpack_from("<I", raw, at)[0]:
            raise RuntimeError("a generated map with hero placeholders")
        at += 4
    if sod:
        if raw[at]:
            raise RuntimeError("a generated map with disposed heroes")
        at += 1
    at += 31 + (18 if sod else 17 if ab else 0) + (13 if sod else 0)
    if struct.unpack_from("<I", raw, at)[0]:
        raise RuntimeError("a generated map with rumours")
    at += 4
    if sod:
        if any(raw[at:at + 156]):
            raise RuntimeError("a generated map with customised heroes")
        at += 156
    return at + size * size * (levels + 1) * 7


def described(description):
    """The template and seed a generated map's description names (survey §1.6: "Template was
    <name>, Random seed was <seed>, ...")."""
    m = re.search(r"Template was (.*?), Random seed was (\d+)", description, re.DOTALL)
    if not m:
        raise RuntimeError("the map's description names no template and seed")
    return m.group(1), int(m.group(2))


class Generation(h3shell.Run):
    """A run whose steps end on the tab set; then Begin, the generator's file awaited and kept
    (and with `again` a second generation in the same game)."""

    def __init__(self, recipe, out, choices, again=False, phases=False, params=False):
        super().__init__(recipe, out)
        self.choices = choices
        self.again = again
        self.phases = phases
        self.params = params  # the parameters' hook expected (H3RMGVERSION, H3RMGTOWN)
        self.maps = []

    def made(self):
        folder = h3drive.GAME_DIR / "random_maps"
        self.maps.append(self.begin(folder, 1))
        if self.again:
            # The map's start reached, back to the main menu by the system options.
            self.idle()
            for _ in range(SETTLE_STEPS):
                self.tick("step 100")
            # The tab shows its first opening's levels again (seen: ORACLE.md); every choice is
            # pressed anew, and `facts` checks them against the description.
            for step in [*TO_MAIN_MENU, "until:main_menu", *TO_LIST, *tab_steps(self.choices)]:
                self.do(step)
            self.maps.append(self.begin(folder, 2))

    def begin(self, folder, count):
        """Begin pressed; waits for a new file in random_maps/ that stopped growing and is a whole
        gzip stream, copied to the run's out/ as map<count>.h3m."""
        g = self.game
        hooked = g.ack(need=True)[16]
        if hooked != 2:
            raise RuntimeError(f"xdd.dll hooked {hooked} of the 2 date imports (H3TIME, xdd.c's "
                               "9.)")
        hooks = (PHASE_HOOKS if self.phases else 0) + (1 if self.params else 0)
        if hooks and g.ack(need=True)[17] != hooks:
            raise RuntimeError(f"xdd.dll placed {g.ack(need=True)[17]} of the {hooks} "
                               "generator hooks (H3RMG, H3RMGVERSION, H3RMGTOWN; xdd.c's 10.)")
        before = {p.name for p in folder.iterdir()}
        g.click(*BEGIN, settle=0.1)
        start = time.monotonic()
        end = start + GENERATION_LIMIT
        last = None
        looked = start
        while time.monotonic() < end:
            time.sleep(1.0)
            new = sorted(p for p in folder.iterdir() if p.name not in before)
            if not new:
                if g.proc and g.proc.poll() is not None:
                    raise RuntimeError(f"the game ended before a map was written{g.crash_note()}")
                now = time.monotonic()
                if now - start >= REFUSAL_AFTER and now - looked >= REFUSAL_EVERY:
                    looked = now
                    if self.buttons("ok"):
                        g.dump(self.out / "refused.xwd")
                        raise RuntimeError("the original refused the choices: an OK box and no "
                                           "map (GENRLTXT 750 to 752; refused.xwd)")
                continue
            path = new[-1]
            size = path.stat().st_size
            if size and size == last:
                try:
                    gzip.decompress(path.read_bytes())
                except (EOFError, OSError, gzip.BadGzipFile):
                    continue
                kept = self.out / f"map{count}.h3m"
                shutil.copy(path, kept)
                if self.phases:
                    ended(g.clock_dir / f"rmg{count}.draws", end)
                return kept
            last = size
        raise TimeoutError(f"no whole map in random_maps/ within {GENERATION_LIMIT} s")


def recipe_for(ident, choices, before=()):
    steps = ["move:400,300", "until:main_menu", *before, *TO_LIST, *tab_steps(choices)]
    return {"id": ident, "what": "E14 T1b1: a random map generated", "maps": [LIST_MAP],
            "steps": steps}


def generate(ident, case, out, again=False, phases=False):
    """One case generated: a list of (path, facts) per map (with `again` two); with `phases` the
    facts hold the phase oracle's too (`phase_facts`)."""
    choices = validate(case)
    params = parameters(case)
    seed = int(case["seed"])
    folder = h3drive.GAME_DIR / "random_maps"
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir()
    os.environ["H3TIME"] = str(seed)
    if phases:
        os.environ["H3RMG"] = "1"
    os.environ.update(params)
    if not SANDBOX_ENV:
        fault = fixed_env_fault()
        if fault:
            raise RuntimeError(fault)
        os.environ["H3_FIXED_ENV"] = "1"  # the game's environment fixed (h3drive.FIXED_ENV)
    run = Generation(recipe_for(ident, choices, case.get("before", [])), out, choices, again,
                     phases, bool(params))
    try:
        run.play()
    finally:
        for name in ("H3TIME", "H3RMG", "H3_FIXED_ENV", "H3RMGVERSION", "H3RMGTOWN"):
            os.environ.pop(name, None)
    made = []
    for g, path in enumerate(run.maps, 1):
        f = facts(path, seed, choices, case.get("version", "sod"))
        if phases:
            f["phases"] = phase_facts(run.game.clock_dir, g)
        made.append((path, f))
    return made


def facts(path, seed, choices, version="sod"):
    gz = path.read_bytes()
    raw = gzip.decompress(gz)
    fmt, size, levels, _name, description = header(raw)
    if fmt != VERSIONS[version][1]:
        raise RuntimeError(f"{path}: the format is 0x{fmt:X}, not {version}'s "
                           f"0x{VERSIONS[version][1]:X} (xdd.dll's H3RMGVERSION)")
    template, said = described(description)
    if said != seed:
        raise RuntimeError(f"{path}: the description's seed is {said}, not {seed} (the date "
                           "not fixed? xdd.dll's H3TIME)")
    m = re.search(r"size (\d+), levels (\d+), humans (\d+), computers (\d+), water (\w+), "
                  r"monsters (\d+)", description)
    told = m and (int(m.group(1)), int(m.group(2)), int(m.group(3)), int(m.group(4)),
                  m.group(5).lower(), int(m.group(6)))
    wanted = (SIZE_TILES[choices["size"]], choices["levels"], choices["players"],
              choices["computers"], choices["water"], STRENGTH[choices["monsters"]])
    if told != wanted:
        raise RuntimeError(f"{path}: the description gives {told}, the case {wanted}")
    return {"template": template, "seed": said, "format": fmt, "size": size, "levels": levels,
            "bytes": len(raw), "head": hashlib.sha256(raw[:head_end(raw)]).hexdigest()[:16],
            "h3m": hashlib.sha256(raw).hexdigest()[:16],
            "gz": hashlib.sha256(gz).hexdigest()[:16]}


def kept_line(ident, f):
    # The template's name quoted as JSON: names hold spaces and, as rmg.txt gives one, a line
    # break ("Meeting \nin Muzgob").
    return (f"{ident} seed={f['seed']} template={json.dumps(f['template'])} "
            f"format=0x{f['format']:X} size={f['size']} levels={f['levels']} bytes={f['bytes']} "
            f"head={f['head']} h3m={f['h3m']} gz={f['gz']}")


# -- the phase oracle (E14 T1b2; ORACLE.md, "The phase oracle") ----------------------------------
PHASES = RMG / "phases.txt"
# xdd.dll's hooks with H3RMG (xdd.c's 10.): rand's entry, 18 of the generator's calls and the
# three calls of rmg_zone_generator_init (E14 T3a, the memory record).
PHASE_HOOKS = 22
ZONES = RMG / "zones.txt"
# The zone generators after step 1 (E14 T3c): the layout, each zone's town types and terrain.
LAYOUT = RMG / "layout.txt"
# The zone generators after step 2 that step 1 did not leave so (E14 T3d): the water zones.
WATER_ZONES = RMG / "water.txt"
# The game's environment the sandbox's own (`--sandbox-env`, as before E14 T3a), not fixed.
SANDBOX_ENV = False
# The fixed environment's paths as the record was made (E14 T3a): its block's size moves the
# original's heap (ORACLE.md, "The memory record and the fixed environment"), so another clone
# folder, home or prefix would give other maps; such a run is refused.
FIXED_PATHS = {"clock link": "/home/claude/homm3/original-data/wine/clock", "HOME": "/root",
               "WINEPREFIX": "/root/.wine-h3"}


def fixed_env_fault():
    """Why the fixed environment would differ from the record's in size, or None."""
    have = {"clock link": str(h3drive.CLOCK_LINK), "HOME": h3drive.env()["HOME"],
            "WINEPREFIX": h3drive.env()["WINEPREFIX"]}
    wrong = [f"{k} {have[k]} (the record's {v})" for k, v in FIXED_PATHS.items() if have[k] != v]
    return ("the fixed environment differs from the record's in size: " + "; ".join(wrong)
            + " (clone to /home/claude/homm3, or --sandbox-env)") if wrong else None
# How long after the map's file the log may take to end (rmg_write_map's return).
LOG_LIMIT = 30.0
# Survey §2.6's sites by phase (the C library's rand calls of the generator's range and of the
# writer, as T1a2 placed them; a range written "0x53EEFF to 0x53EF43" holds
# rmg_islet_heightmap's five calls). The "any object made" row's sites draw in any phase.
SURVEY = {
    "setup": {0x537C89},
    "template": {0x549975},
    1: {0x532A5B, 0x53BB5F, 0x532B00, 0x53BFC0},
    2: {0x532A5B, 0x53C0F2},
    3: {0x53CE1D},
    4: {0x545492, 0x544DEC, 0x544E22, 0x545174},
    5: {0x545492, 0x544DEC, 0x544E22, 0x545174},
    6: {0x543EB8, 0x54403E, 0x53F745, 0x53F794, 0x53EFE4, 0x53EEFF, 0x53EF0C, 0x53EF19,
        0x53EF2E, 0x53EF43, 0x546154, 0x541B78, 0x541D6C, 0x5421BC, 0x542387, 0x54146B,
        0x542A8F, 0x541673, 0x540C61, 0x540CCE, 0x540CD8},
    7: {0x5444B4},
    8: {0x545AA8, 0x54591A, 0x540C61, 0x540CCE, 0x540CD8, 0x546154, 0x545D0C},
    9: {0x546154},
    10: {0x546771, 0x546154, 0x546489, 0x535B31, 0x540C61, 0x540CCE, 0x540CD8, 0x5353B9,
         0x5472F0, 0x54B511, 0x54B366, 0x54B382},
    11: set(),
    12: set(),
    13: {0x5376AA},
    14: {0x54829B},
    15: {0x54876F, 0x549153},
    "write": {0x54ABA6},
}
ANY_OBJECT = {0x54B136, 0x534F06, 0x546154}
PHASE_ORDER = ["setup", "template", *range(1, 16), "generated", "write"]


def ended(path, end):
    """Waits until the phase oracle's log `path` ends ("end ..."; xdd.c's 10.: rmg_write_map
    returned), at most until `end` (monotonic) + LOG_LIMIT."""
    limit = max(end, time.monotonic()) + LOG_LIMIT
    while time.monotonic() < limit:
        try:
            lines = path.read_text().splitlines()
        except OSError:
            lines = []
        if lines and lines[-1].startswith("end "):
            return
        time.sleep(0.2)
    raise TimeoutError(f"{path}: no end line within {LOG_LIMIT} s of the map")


def phase_log(path):
    """A phase oracle's log: (the draws by phase in order: [(phase, [(site, value), ...])], the
    end line's draws and other threads' draws)."""
    phases, draws, ending = [], None, None
    for line in path.read_text().splitlines():
        word, *rest = line.split()
        if word == "seed":
            phases.append(("setup", []))
        elif word == "generate":
            phases.append(("template", []))
        elif word == "step":
            phases.append((int(rest[0]), []))
        elif word in ("generated", "write"):
            phases.append((word, []))
        elif word == "end":
            ending = (int(rest[0]), int(rest[1]))
        else:
            phases[-1][1].append((int(word, 16), int(rest[0])))
    draws = sum(len(d) for _, d in phases)
    if ending is None or ending[0] != draws:
        raise RuntimeError(f"{path}: {draws} draws, its end line {ending}")
    return phases, ending[1]


def phase_facts(clock, g):
    """Generation `g`'s log and dumps in the clock folder `clock`: the draws, the log's digest
    and each dump's by its step."""
    log = clock / f"rmg{g}.draws"
    phases, elsewhere = phase_log(log)
    if elsewhere:
        raise RuntimeError(f"{log}: {elsewhere} draws of other threads inside the generation")
    dumps = sorted((int(p.stem.split("-")[1]), p) for p in clock.glob(f"rmg{g}-*.cells"))
    words, zones = read_memory(clock / f"rmg{g}.memory")
    generators = read_generators(clock / f"rmg{g}.memory")
    fields = [zone_fields(site, zone, generator) for site, _, zone, generator in zones
              if site in STEP2_ZONES]
    # The record checked against the log: per step, as many zones with a set town type as
    # draws of 0x532A5B (the constructor draws once for each, survey §2.6).
    for phase, draws in phases:
        drawn = sum(1 for site, _ in draws if site == TOWN_TYPE_DRAW)
        made = sum(1 for _, step, zone, _ in zones
                   if str(step) == str(phase) and any(zone[0x41:0x4A]))
        if drawn != made:
            raise RuntimeError(f"{log}: step {phase} draws 0x532A5B {drawn} times, its memory "
                               f"record has {made} zones with a set town type")
    return {"draws": sum(len(d) for _, d in phases),
            "log": hashlib.sha256(log.read_bytes()).hexdigest()[:16],
            "steps": phase_digests(phases),
            "cw": control_words(words),
            "zones": fields,
            "zones_digest": zones_digest(fields),
            "layout": generators.get(1, []),
            "water": generators.get(2, []),
            "cells": [(k, hashlib.sha256(p.read_bytes()).hexdigest()[:12]) for k, p in dumps],
            "files": dict(dumps)}


def phase_digests(phases):
    """Per phase of the log (`phase_log`'s, in order): its name, its draws and the digest of its
    draw lines as the log prints them ("<site> <value>\\n", the site in upper-case hex), so that
    a port of steps 1 to k compares its draws without the later ones (E14 T3a)."""
    out = []
    for phase, draws in phases:
        text = "".join(f"{site:X} {value}\n" for site, value in draws)
        out.append((str(phase), len(draws), hashlib.sha256(text.encode()).hexdigest()[:12]))
    return out


# -- step 6's obstacle plan (E14 T4c) -------------------------------------------------------------
PLAN = RMG / "plan.txt"
# The sites of step 6's obstacle plan (survey §2.3's draw table, §2.7.5): the lanes, the islets and
# the terrain painter's five picture sites (islets and sealed shores). 0x546154 (a pending Border
# Guard crossed by a carved path) is left out: no guard is pending before the connections.
PLAN_SITES = frozenset({0x543EB8, 0x54403E, 0x53F745, 0x53F794, 0x53EFE4, 0x53EEFF, 0x53EF0C,
                        0x53EF19, 0x53EF2E, 0x53EF43, 0x5B38B9, 0x5B38D3, 0x5B3912, 0x5B3AB6,
                        0x5B3B2D})
# The lanes' two sites (`rmg_free_lanes_draw`, the plan's first part).
LANE_SITES = frozenset({0x543EB8, 0x54403E})
# The connections' first draw sites (survey §2.3): by land, by shipyard, by gates, by monoliths.
CONNECTION_SITES = frozenset({0x54146B, 0x541B78, 0x5421BC, 0x542A8F})


def prefix(draws, sites):
    """The length of the longest prefix of `draws` drawn at `sites`."""
    return next((k for k, (site, _) in enumerate(draws) if site not in sites), len(draws))


def plan_prefix(phases):
    """Step 6's obstacle plan in a log's phases (`phase_log`'s): the draws of step 6 before its
    first draw at a site not of the plan (PLAN_SITES), their lines' digest as `phase_digests`
    makes it, and the next site (None when the plan is the whole step); first the same for the
    lanes alone (LANE_SITES). A next site that is not a connection's first draw is an error: the
    plan's sites or the survey's order are wrong."""
    draws = next((d for phase, d in phases if phase == 6), None)
    if draws is None:
        raise RuntimeError("no step 6 in the log")
    n = prefix(draws, PLAN_SITES)
    nxt = draws[n][0] if n < len(draws) else None
    if nxt is not None and nxt not in CONNECTION_SITES:
        raise RuntimeError(f"step 6's plan ends at draw {n} with {nxt:X}, not a connection's")
    (_, lanes, lanes_digest), (_, count, digest) = phase_digests(
        [("lanes", draws[:prefix(draws, LANE_SITES)]), (6, draws[:n])])
    return (lanes, lanes_digest), (count, digest), nxt


def plan_line(ident, phases):
    (lanes, lanes_digest), (count, digest), nxt = plan_prefix(phases)
    return (f"{ident} lanes={lanes}:{lanes_digest} draws={count} digest={digest} "
            f"next={'none' if nxt is None else f'{nxt:X}'}")


def plan_command(args):
    """Step 6's obstacle plan per case from a `corpus --phases` run's first maps (E14 T4c):
    against plan.txt, or written to it with --record."""
    only = set(args.only.split(",")) if args.only else None
    out = Path(args.out or OUT)
    cases = [c["id"] for c in tomllib.loads(CORPUS.read_text())["case"]]
    kept = dict(line.split(" ", 1) for line in PLAN.read_text().splitlines()
                if line and not line.startswith("#")) if PLAN.exists() else {}
    # The kept lines of the cases not run stay (--only; E14 T7e).
    lines, differ = {i: f"{i} {rest}" for i, rest in kept.items()}, 0
    for ident in cases:
        if only and ident not in only:
            continue
        log = out / ident / "run1" / "clock" / "rmg1.draws"
        if not log.exists():
            print(f"{ident}: no log (run `corpus --phases` first)")
            return 1
        line = plan_line(ident, phase_log(log)[0])
        rest = line.split(" ", 1)[1]
        verdict = "ok" if kept.get(ident) == rest else ("CHANGED" if ident in kept else "new")
        differ += verdict != "ok"
        print(f"{line}: {verdict}")
        lines[ident] = line
    lines = [lines[i] for i in cases if i in lines]
    if args.record:
        PLAN.write_text("# Step 6's obstacle plan by case (h3rmg.py plan --record, E14 T4c): the "
                        "lanes' draws (h3rmg.LANE_SITES) and\n# the draws of step 6 before its first "
                        "draw at a site not of the plan (h3rmg.PLAN_SITES), each with its lines'\n"
                        "# digest as phases.txt's, the next site (a connection's first draw, or "
                        "none).\n" + "\n".join(lines) + "\n")
        print(f"wrote {PLAN}")
        return 0
    return 1 if differ else 0


def read_memory(path):
    """A memory record (xdd.c's 10., E14 T3a): the x87 control word by phase ("seed", then each
    step's number as text), and per call of rmg_zone_generator_init (0x5329E0) its site, the
    step, the zone's 0xD4 bytes and the zone generator's first 0x44, as memory held them."""
    words, zones, ending = {}, [], False
    for line in path.read_text().splitlines():
        word, *rest = line.split()
        if word == "cw":
            words[rest[0]] = int(rest[1], 16)
        elif word == "zone":
            zones.append((int(rest[0], 16), int(rest[1]), bytes.fromhex(rest[2]),
                          bytes.fromhex(rest[3])))
        elif word == "end":
            ending = True
    if not ending:
        raise RuntimeError(f"{path}: no end line")
    return words, zones


def read_generators(path):
    """A memory record's zone generators (xdd.c's 10., E14 T3c): by step, after it ran, per zone
    generator its words +0x4 to +0x2C (11 signed numbers)."""
    out = {}
    for line in path.read_text().splitlines():
        word, *rest = line.split()
        if word == "generators":
            values = [int(v) for v in rest[2:]]
            if len(values) != 11 * int(rest[1]):
                raise RuntimeError(f"{path}: step {rest[0]}'s generators are cut short")
            out[int(rest[0])] = [tuple(values[k:k + 11]) for k in range(0, len(values), 11)]
    return out


# layout.txt's fields of a zone generator's words +0x4 to +0x1C (survey §2.2, step 1).
LAYOUT_FIELDS = ("town", "town2", "terrain", "x", "y", "z", "size")


def layout_lines(ident, p):
    """A case's layout.txt lines: per zone generator after step 1, in order, its index and
    fields (the box +0x20 to +0x2C is the constructor's then)."""
    return [f"{ident} {k} " + " ".join(f"{n}={v}" for n, v in zip(LAYOUT_FIELDS, words))
            for k, words in enumerate(p["layout"])]


def water_lines(ident, p):
    """A case's water.txt lines (E14 T3d): per zone generator after step 2 that is not as step 1
    left it (the water zones step 2 appends; none changed as read), its index and layout.txt's
    fields but town2: a water zone's +0x8 is the heap's, its value not the same in two fresh
    starts (RMG-QUIRK-1)."""
    before = p["layout"]
    return [f"{ident} {k} " + " ".join(f"{n}={v}" for n, v in zip(LAYOUT_FIELDS, words)
                                       if n != "town2")
            for k, words in enumerate(p["water"])
            if k >= len(before) or before[k][:len(LAYOUT_FIELDS)] != words[:len(LAYOUT_FIELDS)]]


def read_layout(path=LAYOUT):
    """layout.txt's (or water.txt's) lines by case."""
    lines = {}
    if path.exists():
        for line in path.read_text().splitlines():
            if line and not line.startswith("#"):
                lines.setdefault(line.split()[0], []).append(line)
    return lines


def control_words(words):
    """The control words as phases.txt's cw= gives them: one value when every phase saw it,
    else each phase's."""
    values = set(words.values())
    if len(values) == 1:
        return f"{values.pop():04X}"
    return ",".join(f"{k}:{v:04X}" for k, v in words.items()) or "none"


# rmg_zone_generator_init's draw of the zone's town type (rmg_zone_town_type_draw).
TOWN_TYPE_DRAW = 0x532A5B
# Step 2's calls of rmg_zone_generator_init (rmg_level_zones_partition 0x53E050): the temporary
# zone on the stack (per level that tests positions) and each water zone (operator new).
STEP2_ZONES = {0x53E149: "temporary", 0x53E45C: "water"}


def zone_fields(site, zone, generator):
    """RMG-QUIRK-1's fields of a step 2 zone, which no code before the call writes (survey §2.2;
    the ledger), in the form two fresh starts agree on (T3a: the bytes' values differ between
    them, whether each is 0 does not): the town types +0x41..+0x49 as a mask of those not 0
    (bit k for +0x41 + k; `set` of them: the constructor draws 0x532A5B, `rand() % set`, when
    above 0, and takes the r-th set one), +0x40, +0x84 and +0x94 as 0 or 1. The values, the
    position limits +0xC..+0x1B and the zone generator's +8 (a water zone's a heap value that
    differs between fresh starts, l1-4p-b's) stay in the record only."""
    towns = zone[0x41:0x4A]
    return {"kind": STEP2_ZONES[site], "set": sum(1 for b in towns if b),
            "mask": f"{sum(1 << k for k, b in enumerate(towns) if b):03X}",
            "same": int(bool(zone[0x40])), "m84": int(bool(zone[0x84])),
            "m94": int(bool(zone[0x94]))}


def zone_text(f):
    return (f"{f['kind']} set={f['set']} mask={f['mask']} same={f['same']} m84={f['m84']} "
            f"m94={f['m94']}")


def zones_digest(fields):
    """phases.txt's zones=: the digest of a case's zones.txt lines without their id."""
    if not fields:
        return "none"
    text = "".join(f"{k} {zone_text(f)}\n" for k, f in enumerate(fields, 1))
    return hashlib.sha256(text.encode()).hexdigest()[:12]


def zone_lines(ident, p):
    """A case's zones.txt lines: per step 2 zone in the call order, its number and fields."""
    return [f"{ident} {k} {zone_text(f)}" for k, f in enumerate(p["zones"], 1)]


# The cell bits no step-0 code sets (rmg_map_cell_init, rmg_map_cell_reset 0x530F10: they keep
# +0x14, +0x18, bits 30-31 of +0x24, bit 24 of +0x28 and bits 1-31 of +0x2C from the heap), by
# the cell's offset: what an earlier generation in the same game can leave there.
MEMORY_BITS = {0x14: 0xFFFFFFFF, 0x18: 0xFFFFFFFF, 0x24: 0xC0000000, 0x28: 0x01000000,
               0x2C: 0xFFFFFFFE}


def read_cells(path):
    """A dump of xdd.c's 10. (format 1): (step, width, height, levels, the cells' 12 words each,
    the objects' 6 words each, the further places' 3 words each)."""
    raw = path.read_bytes()
    if raw[:8] != b"H3RMGCEL" or struct.unpack_from("<i", raw, 8)[0] != 1:
        raise RuntimeError(f"{path}: not a cell dump of format 1")
    step, width, height, levels = struct.unpack_from("<4i", raw, 12)
    at = 28
    cells = [struct.unpack_from("<12I", raw, at + 48 * k) for k in range(width * height * levels)]
    at += 48 * len(cells)

    def table(width_words):
        nonlocal at
        (n,) = struct.unpack_from("<i", raw, at)
        rows = [struct.unpack_from(f"<{width_words}i", raw, at + 4 + 4 * width_words * k)
                for k in range(n)]
        at += 4 + 4 * width_words * n
        return rows
    return step, width, height, levels, cells, table(6), table(3)


def cells_differences(a, b):
    """Two dumps of one step compared: ({what: cells}, whether every difference lies in
    MEMORY_BITS). `what` is a cell offset (+0x14 ...; +0x0 the objects on it) or "objects"."""
    _, wa, ha, la, ca, oa, ea = read_cells(a)
    _, wb, hb, lb, cb, ob, eb = read_cells(b)
    if (wa, ha, la) != (wb, hb, lb):
        return {"size": 1}, False
    found, memory = {}, True
    for x, y in zip(ca, cb):
        for j in range(12):
            if x[j] == y[j]:
                continue
            offset = 0x10 + 4 * (j - 4) if j >= 4 else 0
            found[f"+0x{offset:X}"] = found.get(f"+0x{offset:X}", 0) + 1
            memory &= not ((x[j] ^ y[j]) & ~MEMORY_BITS.get(offset, 0))
    if oa != ob or ea != eb:
        found["objects"] = 1
        memory = False
    return found, memory


def compared(first, other, fresh=True):
    """`other` against `first` (each a `facts`): "same", or what differs; and whether the
    difference fails the comparison (only memory bits in the cells do not, nor in a second map
    of the same game, not `fresh`, step 2's zone bytes when the log is the same)."""
    plain = [{k: v for k, v in f.items() if k != "phases"} for f in (first, other)]
    if plain[0] != plain[1] or ("phases" in first) != ("phases" in other):
        return f"DIFFERS ({kept_line('map', other)})", True
    if "phases" not in first:
        return "same", False
    pa, pb = first["phases"], other["phases"]
    if (pa["draws"], pa["log"]) != (pb["draws"], pb["log"]):
        return f"DIFFERS (log: {pb['draws']} draws, {pb['log']})", True
    note, failing = "", False
    if pa["cw"] != pb["cw"]:
        note, failing = f"; control word DIFFERS ({pb['cw']})", True
    if pa["zones"] != pb["zones"]:
        n = sum(1 for a, b in zip(pa["zones"], pb["zones"]) if a != b)
        n += abs(len(pa["zones"]) - len(pb["zones"]))
        note += f"; zone bytes {'DIFFER' if fresh else 'differ'} ({n} zones)"
        failing |= fresh
    if pa["cells"] == pb["cells"]:
        return "same" + note, failing
    if [k for k, _ in pa["cells"]] != [k for k, _ in pb["cells"]]:
        return "DIFFERS (other steps dumped)", True
    groups = []  # [steps, what differs] for runs of steps alike
    cells_fail = False
    for (k, da), (_, db) in zip(pa["cells"], pb["cells"]):
        found, memory = ({}, True) if da == db else cells_differences(pa["files"][k],
                                                                       pb["files"][k])
        cells_fail |= not memory
        said = " ".join(f"{w} {n}" for w, n in sorted(found.items())) or "same"
        if groups and groups[-1][1] == said:
            groups[-1][0].append(k)
        else:
            groups.append([[k], said])
    notes = "; ".join(f"{g[0][0]}" + (f"-{g[0][-1]}" if len(g[0]) > 1 else "") + f": {said}"
                      for g, said in ((g, g[1]) for g in groups))
    what = "only memory bits" if not cells_fail else "DIFFERS"
    return f"map and log same, cells {what} (steps {notes}){note}", failing or cells_fail


def phase_line(ident, p):
    steps = ",".join(f"{k}:{n}:{d}" for k, n, d in p["steps"])
    cells = ",".join(f"{k}:{d}" for k, d in p["cells"])
    return (f"{ident} draws={p['draws']} log={p['log']} cw={p['cw']} zones={p['zones_digest']} "
            f"steps={steps} cells={cells}")


def read_phases():
    lines = {}
    if PHASES.exists():
        for line in PHASES.read_text().splitlines():
            if line and not line.startswith("#"):
                lines[line.split()[0]] = line
    return lines


def read_zones():
    """zones.txt's lines by case."""
    lines = {}
    if ZONES.exists():
        for line in ZONES.read_text().splitlines():
            if line and not line.startswith("#"):
                lines.setdefault(line.split()[0], []).append(line)
    return lines


def read_kept():
    lines = {}
    if KEPT.exists():
        for line in KEPT.read_text().splitlines():
            if line and not line.startswith("#"):
                lines[line.split()[0]] = line
    return lines


def one_command(args):
    case = {k: getattr(args, k) for k in CHOICES if getattr(args, k) is not None}
    case["seed"] = args.seed
    if args.version:
        case["version"] = args.version
    if args.towns:
        case["towns"] = args.towns
    if args.before:
        case["before"] = args.before.split(";")
    out = Path(args.out or OUT / "one")
    for k, (path, f) in enumerate(generate("one", case, out, args.again, args.phases), 1):
        print(kept_line(f"one-{k}", f), path)
        if args.phases:
            print(phase_line(f"one-{k}", f["phases"]), out / "clock")
    return 0


def corpus_command(args):
    cases = tomllib.loads(CORPUS.read_text())["case"]
    only = set(args.only.split(",")) if args.only else None
    kept = read_kept()
    lines = dict(kept)
    kept_phases = read_phases()
    phase_lines = dict(kept_phases)
    zones = read_zones()
    kept_layout = read_layout()
    layout = dict(kept_layout)
    kept_water = read_layout(WATER_ZONES)
    water = dict(kept_water)
    failed = 0
    for case in cases:
        ident = case["id"]
        if only and ident not in only:
            continue
        out = Path(args.out or OUT) / ident
        try:
            # (what, facts): the first map, the same game's second, a fresh start's.
            runs = [(f"{'again' if k else 'first'}", f)
                    for k, (_, f) in enumerate(generate(ident, case, out / "run1", args.again,
                                                        args.phases))]
            if args.twice:
                runs.append(("twice", generate(ident, case, out / "run2",
                                               phases=args.phases)[0][1]))
        except Exception as e:  # noqa: BLE001 (a case's failure is reported, the rest go on)
            print(f"{ident}: FAILED: {e}")
            failed += 1
            continue
        line = kept_line(ident, runs[0][1])
        verdict = "ok" if kept.get(ident) == line else ("CHANGED" if ident in kept else "new")
        if args.phases:
            # The phase oracle's digests (E14 T1b2), against phases.txt.
            phase = phase_line(ident, runs[0][1]["phases"])
            verdict += "; phases " + ("ok" if kept_phases.get(ident) == phase else
                                      "CHANGED" if ident in kept_phases else "new")
            phase_lines[ident] = phase
            zones[ident] = zone_lines(ident, runs[0][1]["phases"])
            layout[ident] = layout_lines(ident, runs[0][1]["phases"])
            verdict += "; layout " + ("ok" if kept_layout.get(ident) == layout[ident] else
                                      "CHANGED" if ident in kept_layout else "new")
            water[ident] = water_lines(ident, runs[0][1]["phases"])
            verdict += "; water " + ("ok" if kept_water.get(ident, []) == water[ident] else
                                     "CHANGED" if ident in kept_water else "new")
        failing = "CHANGED" in verdict
        for what, f in runs[1:]:
            said, fails = compared(runs[0][1], f, fresh=what == "twice")
            verdict += f", {what} {said}"
            failing |= fails
        if failing:
            failed += 1
        print(f"{line}  {verdict}")
        if args.phases:
            print(f"  {phase}")
        lines[ident] = line
    if args.record:
        order = [c["id"] for c in cases]
        body = [lines[i] for i in order if i in lines]
        KEPT.write_text("# The oracle's maps (h3rmg.py corpus --record; ORACLE.md): digests only, "
                        "never the maps.\n" + "\n".join(body) + "\n")
        if args.phases:
            body = [phase_lines[i] for i in order if i in phase_lines]
            PHASES.write_text(
                "# The phase oracle's digests (h3rmg.py corpus --phases --record; ORACLE.md, "
                "\"The phase oracle\"):\n# the draws logged, the log's digest, the x87 control "
                "word, step 2's zone bytes' digest (zones.txt's lines),\n# per phase its draws "
                "and their lines' digest (phase:draws:digest), each step's cells' (step:digest);\n"
                "# a step that never ran has neither (E14 T3a).\n"
                + "\n".join(body) + "\n")
            body = [line for i in order for line in zones.get(i, [])]
            ZONES.write_text(
                "# Step 2's zone bytes as rmg_zone_generator_init 0x5329E0 finds them (h3rmg.py "
                "corpus --phases --record; ORACLE.md,\n# \"The memory record\"; RMG-QUIRK-1): "
                "per case and zone in the call order, the temporary zone (per level) or a\n"
                "# water zone, its town types +0x41..+0x49 not 0 (set, mask: bit k for +0x41 + k), "
                "+0x40, +0x84, +0x94 not 0.\n"
                + "\n".join(body) + "\n")
            body = [line for i in order for line in layout.get(i, [])]
            LAYOUT.write_text(
                "# The zone generators after step 1, rmg_zones_lay_out 0x53BCB0 (h3rmg.py corpus "
                "--phases --record; ORACLE.md,\n# \"The memory record\"; E14 T3c): per case and "
                "zone generator in order, its town types +4 and +8, terrain,\n# position "
                "(scaled to the map) and size.\n"
                + "\n".join(body) + "\n")
            body = [line for i in order for line in water.get(i, [])]
            WATER_ZONES.write_text(
                "# The zone generators after step 2 that step 1 did not leave so, "
                "rmg_level_zones_partition 0x53E050 (h3rmg.py\n# corpus --phases --record; "
                "ORACLE.md, \"The memory record\"; E14 T3d): the water zones step 2 appends, "
                "per case\n# and zone generator, layout.txt's fields but town2 (the heap's, "
                "not the same in two fresh starts).\n"
                + "\n".join(body) + "\n")
    return 1 if failed else 0


def runs_of(draws):
    """A phase's sites in order, a repeat of one site as `site×n`."""
    out, last, n = [], None, 0
    for site, _ in draws:
        if site == last:
            n += 1
            continue
        if last is not None:
            out.append(f"{last:X}" + (f"×{n}" if n > 1 else ""))
        last, n = site, 1
    if last is not None:
        out.append(f"{last:X}" + (f"×{n}" if n > 1 else ""))
    return " ".join(out)


def phases_command(args):
    """The logs of a `corpus --phases` run's first maps against survey §2.6 (SURVEY)."""
    only = set(args.only.split(",")) if args.only else None
    out = Path(args.out or OUT)
    logs = sorted(p for p in out.glob("*/run1/clock/rmg1.draws")
                  if not only or p.parents[2].name in only)
    if not logs:
        print(f"no logs in {out} (run `corpus --phases` first)")
        return 1
    # (phase, site) -> [cases, draws]
    seen = {}
    step2 = []
    for log in logs:
        ident = log.parents[2].name
        phases, _ = phase_log(log)
        if args.runs:
            print(f"{ident}:")
        for phase, draws in phases:
            if args.runs and draws:
                print(f"  {phase}: {runs_of(draws)}")
            counts = {}
            for site, _ in draws:
                counts[site] = counts.get(site, 0) + 1
            for site, n in counts.items():
                entry = seen.setdefault((phase, site), [0, 0])
                entry[0] += 1
                entry[1] += n
            if phase == 2 and 0x532A5B in counts:
                step2.append(f"{ident} ({counts[0x532A5B]})")
    print(f"{len(logs)} logs: per phase, each site drawing (cases, draws), and whether survey "
          "§2.6 lists it there")
    unlisted = 0
    for phase in PHASE_ORDER:
        sites = sorted(site for (p, site) in seen if p == phase)
        if not sites:
            continue
        row = []
        for site in sites:
            cases, n = seen[(phase, site)]
            listed = site in SURVEY.get(phase, set()) or site in ANY_OBJECT
            unlisted += not listed
            row.append(f"{site:X} ({cases}, {n})" + ("" if listed else " NOT IN §2.6"))
        name = f"step {phase}" if isinstance(phase, int) else phase
        print(f"  {name}: " + ", ".join(row))
    print(f"0x532A5B draws in step 2 in {len(step2)} of {len(logs)} cases"
          + (f": {', '.join(step2)}" if step2 else ""))
    print(f"{unlisted} (phase, site) pairs not in survey §2.6")
    return 0


def memory_of(out, only=None):
    """The memory records of a `corpus --phases` run in `out`: {(case, run, generation): (the
    control words, the step 2 zones' fields)}."""
    found = {}
    for path in sorted(out.glob("*/run*/clock/rmg*.memory")):
        ident, run = path.parents[2].name, path.parents[1].name
        if only and ident not in only:
            continue
        words, zones = read_memory(path)
        found[(ident, run, int(path.stem[3:]))] = (
            words, [zone_fields(site, z, g) for site, _, z, g in zones if site in STEP2_ZONES])
    return found


def zones_summary(fields):
    """A case's step 2 zones in order, runs of alike kinds and counts as `kind set×n`."""
    out, last, n = [], None, 0
    for f in fields:
        key = f"{f['kind']} set={f['set']}"
        if key == last:
            n += 1
            continue
        if last:
            out.append(last + (f"×{n}" if n > 1 else ""))
        last, n = key, 1
    if last:
        out.append(last + (f"×{n}" if n > 1 else ""))
    return ", ".join(out) or "none"


def memory_command(args):
    """The memory records (E14 T3a): per case, run and generation the control word and step 2's
    zones (their set town types: a draw of 0x532A5B when above 0); with --against another
    `corpus --phases` output, which zone fields differ there."""
    only = set(args.only.split(",")) if args.only else None
    found = memory_of(Path(args.out or OUT), only)
    if not found:
        print(f"no memory records in {args.out or OUT} (run `corpus --phases` first)")
        return 1
    other = memory_of(Path(args.against), only) if args.against else {}
    words = {}
    drawing = 0
    for (ident, run, g), (w, fields) in found.items():
        for value in w.values():
            words[value] = words.get(value, 0) + 1
        drawing += sum(1 for f in fields if f["set"])
        line = f"{ident} {run} map{g}: cw={control_words(w)}; {zones_summary(fields)}"
        if args.against:
            theirs = other.get((ident, run, g))
            if theirs is None:
                line += "; not in --against"
            elif theirs[1] == fields:
                line += "; zones same"
            else:
                keys = sorted({k for a, b in zip(fields, theirs[1]) for k in a if a[k] != b[k]})
                count = "" if len(fields) == len(theirs[1]) else (
                    f" {len(fields)} zones there {len(theirs[1])}")
                line += f"; zones DIFFER ({', '.join(keys)}{count}): {zones_summary(theirs[1])}"
        print(line)
    print(f"{len(found)} records; control words " + ", ".join(
        f"{v:04X} ({n})" for v, n in sorted(words.items())) + f"; {drawing} step 2 zones with a "
        "set town type (0x532A5B drawn)")
    return 0


def read_command(args):
    out = Path(args.out or OUT)
    maps = sorted(out.glob("*/run1/map1.h3m"))
    folder = out / "read"
    if folder.exists():
        shutil.rmtree(folder)
    (folder / "Maps").mkdir(parents=True)
    for path in maps:
        shutil.copy(path, folder / "Maps" / f"{path.parent.parent.name}.h3m")
    r = subprocess.run(["cargo", "run", "-q", "-p", "h3-map", "--example", "original_data", "--",
                        str(folder)], cwd=h3shell.ROOT, capture_output=True, text=True, check=False)
    lines = r.stdout.splitlines()
    read = None
    for line in lines:
        m = re.match(r"h3-map: (\d+) of (\d+) maps read", line)
        if m:
            read = int(m.group(1))
            print(line)
        elif re.match(r"h3-map: [^ ]+\.h3m: ", line):
            print(line)
    at = next((k for k, line in enumerate(lines) if "the import by outcome" in line), None)
    if at is None:
        print(r.stderr[-2000:])
        return 1
    print("h3-map: the import by outcome:")
    print("\n".join(lines[at + 1:]))
    return 0 if read == len(maps) and maps else 1


# The two template tables (survey §1.4), extracted from the archives (installation.md).
TABLES = {"ab": h3shell.DATA / "extracted" / "H3ab_bmp" / "Rmg.txt",
          "sod": h3shell.DATA / "extracted" / "H3bitmap" / "Rmg.txt"}


def templates_of(path):
    """rmg.txt's templates in row order (survey §2.1, "rmg.txt's columns"): name, least and
    greatest size index, and per zone (type, least and most human positions, least and most
    total). Tab-separated cells, a quoted one holding line breaks as the game reads it."""
    def is_set(row, k):
        return k < len(row) and row[k] != "" and not row[k].startswith(" ")

    def number(row, k):
        return int(row[k]) if is_set(row, k) else 0

    rows = list(csv.reader(io.StringIO(path.read_text(encoding="latin-1")), delimiter="\t"))
    found = []
    for row in rows[3:]:
        if is_set(row, 0) and len(row) >= 2:
            found.append((row[0], number(row, 1), number(row, 2), []))
        if found and len(row) >= 76 and is_set(row, 3):
            kind = 2  # none set: a treasure zone; the last set wins
            for k, t in ((4, 0), (5, 1), (6, 2), (7, 3)):
                if is_set(row, k):
                    kind = t
            found[-1][3].append((kind, *(number(row, k) for k in (9, 10, 11, 12))))
    return found


def drawn_template(templates, c, seed):
    """The template the seed draws for the choices `c` (no Random one), with the count kept."""
    side = SIZE_TILES[c["size"]]
    index = side * side * c["levels"] // 1296
    if c["water"] == "islands":
        index = max(index // 2, 1)
    players, total = c["players"], c["players"] + c["computers"]
    kept = []
    for name, least, most, zones in templates:
        if not least <= index <= most:
            continue
        fit = [z for z in zones if z[1] <= players <= z[2] and z[3] <= total <= z[4]]
        if (sum(1 for z in fit if z[0] == 0) >= players
                and sum(1 for z in fit if z[0] in (0, 1)) >= total):
            kept.append(name)
    state = (seed * 214013 + 2531011) & 0xFFFFFFFF  # the C library's rand() after srand(seed)
    return (kept[((state >> 16) & 0x7FFF) % len(kept)] if kept else None), len(kept)


def templates_command(_args):
    tables = {k: templates_of(p) for k, p in TABLES.items()}
    kept = read_kept()
    misses = 0
    for case in tomllib.loads(CORPUS.read_text())["case"]:
        ident = case["id"]
        m = re.search(r'template=("(?:[^"\\]|\\.)*")', kept.get(ident, ""))
        told = json.loads(m.group(1)) if m else None
        line = [f"{ident}: kept {json.dumps(told)}"]
        for k, templates in tables.items():
            name, count = drawn_template(templates, validate(case), int(case["seed"]))
            same = "=" if name == told else "differs"
            line.append(f"{k} {json.dumps(name)} of {count} {same}")
            if k == "sod" and name != told:
                misses += 1
        print("; ".join(line))
    print(f"SoD's table predicts {'every' if not misses else 'not every'} kept case"
          + (f" ({misses} missed)" if misses else ""))
    return 1 if misses else 0


def main(argv):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = p.add_subparsers(dest="command", required=True)
    one = sub.add_parser("one")
    one.add_argument("--seed", type=int, required=True)
    one.add_argument("--size")
    one.add_argument("--levels", type=int)
    one.add_argument("--players", type=int)
    one.add_argument("--teams", type=int)
    one.add_argument("--computers", type=int)
    one.add_argument("--computer-teams", dest="computer_teams", type=int)
    one.add_argument("--water")
    one.add_argument("--monsters")
    one.add_argument("--version", choices=sorted(VERSIONS))
    one.add_argument("--towns")
    one.add_argument("--before")
    one.add_argument("--again", action="store_true")
    one.add_argument("--phases", action="store_true")
    one.add_argument("--sandbox-env", dest="sandbox_env", action="store_true")
    one.add_argument("--out")
    memory = sub.add_parser("memory")
    memory.add_argument("--only")
    memory.add_argument("--against")
    memory.add_argument("--out")
    corpus = sub.add_parser("corpus")
    corpus.add_argument("--only")
    corpus.add_argument("--twice", action="store_true")
    corpus.add_argument("--again", action="store_true")
    corpus.add_argument("--phases", action="store_true")
    corpus.add_argument("--record", action="store_true")
    corpus.add_argument("--sandbox-env", dest="sandbox_env", action="store_true")
    corpus.add_argument("--out")
    phases = sub.add_parser("phases")
    phases.add_argument("--only")
    phases.add_argument("--runs", action="store_true")
    phases.add_argument("--out")
    plan = sub.add_parser("plan")
    plan.add_argument("--only")
    plan.add_argument("--record", action="store_true")
    plan.add_argument("--out")
    read = sub.add_parser("read")
    read.add_argument("--out")
    sub.add_parser("templates")
    args = p.parse_args(argv)
    global SANDBOX_ENV
    SANDBOX_ENV = getattr(args, "sandbox_env", False)
    return {"one": one_command, "corpus": corpus_command, "phases": phases_command,
            "plan": plan_command,
            "memory": memory_command, "read": read_command,
            "templates": templates_command}[args.command](args)


if __name__ == "__main__":
    os.chdir(HERE)
    sys.exit(main(sys.argv[1:]))
