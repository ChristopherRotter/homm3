"""The Kingdom Overview recorded and compared (E24 L10, `map-client-sub1`;
docs/epics/E24-design-last.md §9.106; the runbook's "The Kingdom Overview"): `h3map.py overview` and
its part of `h3map.py drawn`. Its runs' list and situations are clients/map/overview/ (set.toml,
drawn.txt: ours' digests), the captures' folder clients/out/overview (local). A run stages one
situation, opens the window and gives its steps, each `shot:<name>` a recording. `m` is the h3map
module that runs it (its helpers: the stage, the clock's settling, the digests)."""

import re
import struct
import sys
import time
import tomllib
from pathlib import Path

import numpy as np

import h3adv
import h3cap
import h3drive
import h3mem

OVERVIEW = Path(__file__).resolve().parents[1] / "map/overview"
OUT = Path(__file__).resolve().parents[1] / "out/overview"
RUN_KEYS = {"id", "situation", "open", "steps", "why"}
# The window's items by the steps' names, then a shown row's (`<row>:<name>` or `<row>:<name>:<k>`,
# the row 0 to 3): the executable's ids, a row's in its family (200 each).
ITEMS = {"heroes": 195, "towns": 196, "exit": 0x7800, "flag-first": 12, "flag-last": 13,
         "flag-back": 15, "flag-on": 16, "income": 28}
INDEXED = {"mine": 29, "flag": 40, "resource": 1009}
ROW, ROWS = 200, 4
ROW_ITEMS = {"slot": 1, "portrait": 103, "equipped": 128, "misc": 129, "backpack": 138, "luck": 187,
             "morale": 188, "experience": 189, "mana": 191, "specialty": 193, "back": 194, "on": 195,
             "town": 4, "visitor": 48, "hall": 51, "fort": 52, "garrison-hero": 53, "portal-grown": 99,
             "portal": 101}
ROW_INDEXED = {"army": 105, "worn": 119, "carried": 130, "skill": 158, "primary": 182, "garrison": 5,
               "sold": 19, "visiting": 54, "grown": 69}
# What shows over it: a box's and the creature dialog's OK, the dialog's Dismiss and Upgrade, its
# question's Yes and No.
OVER = {"ok": 0x7802, "dismiss": 30723, "upgrade": 300, "yes": 30725, "no": 30726}
# The keys as xdotool names them, by ours' (`h3_sdl::Key::name`).
KEYS = {"Return": "Return", "Escape": "Escape", "H": "h", "T": "t", "Home": "Home", "End": "End",
        "PageUp": "Prior", "PageDown": "Next"}
POINTED = ("hover", "click", "press", "rpress")
ALONE = {"release", "rrelease", "reopen", "park"}
# The creature dialog's box over it.
CREATURE_BOX = [119, 20, 298, 311]
# The frozen clock stepped at a close (the fades out and in): in steps of 10 ms.
CLOSE_STEPS = 60


def item(spot):
    """The id of the item a step's `spot` names; None for a point or no item."""
    parts = spot.split(":")
    if spot in ITEMS or spot in OVER:
        return ITEMS.get(spot, OVER.get(spot))
    if re.fullmatch(r"#\d+", spot):
        return int(spot[1:])
    if len(parts) == 2 and parts[0] in INDEXED and parts[1].isdigit():
        return INDEXED[parts[0]] + int(parts[1])
    if parts[0].isdigit() and int(parts[0]) < ROWS and len(parts) in (2, 3):
        family = ROW * (int(parts[0]) + 1)
        if len(parts) == 2 and parts[1] in ROW_ITEMS:
            return family + ROW_ITEMS[parts[1]]
        if len(parts) == 3 and parts[1] in ROW_INDEXED and parts[2].isdigit():
            return family + ROW_INDEXED[parts[1]] + int(parts[2])
    return None


def is_point(spot):
    return re.fullmatch(r"\d+,\d+", spot) is not None


def entries(only=None):
    """The runs of clients/map/overview/set.toml (or the one `only`), checked."""
    found = tomllib.loads((OVERVIEW / "set.toml").read_text())["run"]
    names = set()
    for e in found:
        if set(e) - RUN_KEYS or e.get("open", "button") not in ("button", "key"):
            raise ValueError(f"{e['id']}: unknown keys {sorted(set(e) - RUN_KEYS)}, or no such open")
        shots = []
        for step in e["steps"]:
            verb, _, arg = step.partition(":")
            if verb == "shot" and arg:
                shots.append(arg)
            elif not (step in ALONE or (verb == "key" and arg in KEYS)
                      or (verb in POINTED and (is_point(arg) or item(arg) is not None))):
                raise ValueError(f"{e['id']}: `{step}` is no step")
        if not shots or len(set(shots)) != len(shots) or set(shots) != set(e["why"]):
            raise ValueError(f"{e['id']}: its shots {shots} and their reasons {sorted(e['why'])}")
        if e["id"] in names:
            raise ValueError(f"{e['id']}: twice")
        names.add(e["id"])
    if only:
        found = [e for e in found if e["id"] == only]
        if not found:
            sys.exit(f"no run `{only}` in clients/map/overview/set.toml")
    return found


def is_open(mem):
    return (mem.dialog() or {}).get("vtable") == h3adv.KINGDOM_VTABLE


def opened(game, mem, how, ident):
    """The window opened by the panel's button or its key, its fade in over, the clock frozen."""
    if how == "key":
        game.key("k", 0.5)
    else:
        game.click(*h3adv.item_centre(mem, h3adv.KINGDOM_BUTTON), 0.5)
    h3adv.wait_for(lambda: is_open(mem), lambda: f"{ident}: the overview ({mem.dialog()})",
                   limit=15.0)
    time.sleep(1.0)
    game.clock("freeze")


def pictured(m, mem, before):
    """The items of the creatures shown over the window: its creature dialog's, the hire's cards';
    those `before` while a question or a description covers them, none on the window itself."""
    top = mem.dialog() or {}
    if top.get("box") == CREATURE_BOX:
        wanted = [m.CREATURE_PICTURE]
    elif top.get("vtable") == h3mem.RECRUIT_DIALOG:
        wanted = [m.RECRUIT_CREATURES + k for k in range(4)]
    elif top.get("vtable") == h3adv.KINGDOM_VTABLE:
        return []
    else:
        return before
    items = {i["id"]: i["at"] for i in mem.dialog_items()}
    return [items[i] for i in wanted if i in items]


def pictures_at(m, mem, items):
    """The group and frame of each of `items`; None for none."""
    return [[mem.i32(at + m.CREATURE_GROUP), mem.i32(at + m.CREATURE_FRAME)]
            for at in items] or None


def left_to(mem):
    """Where a closed window left to, as ours' `answer` line: the map, or the shown town's place."""
    screen = mem.town_screen()
    return "answer map" if screen is None else f"answer town {screen['place']}"


def capture(m, entry, out):
    """One run: the situation staged, the window opened, each step given and the frozen clock
    stepped after it. Yields each shot: its name, the screen (None once closed), the pointer, a
    creatures' pictures' groups and frames (None without one), and where the window left to (None
    open)."""
    game, mem, _, _ = m.stage(OVERVIEW / f"{entry['situation']}.toml", out)
    buttons = []
    how = entry.get("open", "button")
    try:
        opened(game, mem, how, entry["id"])
        pointer, creatures = m.CREATURE_PARK, []
        game.move(*pointer)
        m.creature_settle(game)
        for step in entry["steps"]:
            verb, _, arg = step.partition(":")
            if verb == "shot":
                if left_shown(mem):
                    yield arg, None, None, None, left_to(mem)
                    continue
                cap = game.settled()
                path = out / f"{arg}.xwd"
                game.dump(path)
                if not np.array_equal(h3drive.xwd565(path.read_bytes()), cap):
                    raise RuntimeError("the screen changed at the frozen clock")
                yield arg, cap, pointer, pictures_at(m, mem, creatures), None
                continue
            if verb == "reopen":
                game.clock("run")
                opened(game, mem, how, entry["id"])
                pointer = m.CREATURE_PARK
                game.move(*pointer)
            elif verb == "park" or verb in POINTED:
                pointer = m.CREATURE_PARK if verb == "park" else point(mem, arg)
                game.move(*pointer)
                time.sleep(0.2)
                if verb == "click":
                    h3drive.run("xdotool", "click", "1")
                elif verb in ("press", "rpress"):
                    button = "1" if verb == "press" else "3"
                    h3drive.run("xdotool", "mousedown", button)
                    buttons.append(button)
            elif verb in ("release", "rrelease"):
                button = "1" if verb == "release" else "3"
                h3drive.run("xdotool", "mouseup", button)
                buttons.remove(button)
            else:
                game.key(KEYS[arg])
            m.creature_settle(game)
            creatures = pictured(m, mem, creatures)
            if left_shown(mem):
                for _ in range(CLOSE_STEPS // m.CREATURE_SETTLE):
                    m.creature_settle(game)
    finally:
        for button in buttons:
            h3drive.run("xdotool", "mouseup", button)
        game.stop()


def left_shown(mem):
    """Whether the window is gone: the map's or the town's screen shows topmost."""
    return h3adv.screen_kind(mem) in ("map", "town")


def point(mem, spot):
    """The screen's point of a step's `spot` in the original's topmost dialog."""
    if is_point(spot):
        x, y = (int(v) for v in spot.split(","))
        return x, y
    wanted = item(spot)
    return h3adv.item_centre(mem, wanted)


def ours_steps(m, steps):
    """The steps as `h3-map-view overview` takes them, the pointer parked first."""
    park = f"hover:{m.CREATURE_PARK[0]},{m.CREATURE_PARK[1]}"
    given = [park]
    for step in steps:
        verb, _, arg = step.partition(":")
        if step == "park":
            given.append(park)
        elif step == "reopen":
            given += ["reopen", park]
        elif verb in POINTED and not is_point(arg):
            given.append(f"{verb}:#{item(arg)}")
        else:
            given.append(step)
    return given


def pairs_text(pairs):
    """`<group>,<frame>;...`, as the command and drawn.txt write the creatures' pictures."""
    return ";".join(f"{group},{frame}" for group, frame in pairs)


def ours(m, entry, out, pictures):
    """Ours of the run `entry` into `out` (a PNG a shot), its shots' creatures at `pictures`: each
    shot's lines by its name."""
    args = [str(OVERVIEW / f"{entry['situation']}.toml"), "--out", str(out)]
    for step in ours_steps(m, entry["steps"]):
        args += ["--input", step]
    for name, shown in pictures.items():
        if shown is not None:
            args += ["--shown", f"{name}:{pairs_text(shown)}"]
    shots, name = {}, None
    for line in m.run(m.MAP_VIEW, "overview", *args).splitlines():
        if line.startswith("shot "):
            name = line[len("shot "):]
            shots[name] = []
        else:
            shots[name].append(line)
    return shots


def closed(lines):
    return next((line for line in lines if line.startswith("answer ")), None)


def digest(m, png, lines, pointer):
    """The digest of ours' shot: the screen (the cursor's square masked), or where it left to."""
    if closed(lines):
        return closed(lines).replace("answer ", "to-").replace(" ", "-")
    return m.creature_digest(m.split_masked(h3cap.png565(png), pointer), [[0, 0, 800, 600]])


def kept_digests():
    """drawn.txt's: `(digest, pointer, picture)` by `<run>/<shot>`."""
    path = OVERVIEW / "drawn.txt"
    if not path.exists():
        return {}

    def pair(text):
        return None if text == "-" else [int(v) for v in text.split(",")]

    lines = [line.split() for line in path.read_text().splitlines()
             if line and not line.startswith("#")]
    def pairs(text):
        return None if text == "-" else [pair(one) for one in text.split(";")]

    return {ident: (d, pair(pointer), pairs(shown)) for ident, d, pointer, shown in lines}


def write_digests(digests):
    lines = ["# Ours of each shot of the Kingdom Overview's runs (h3map.py overview --record): the",
             "# digest of the whole screen (the cursor's square at the pointer masked) or, once closed,",
             "# where it left to; the pointer and the creatures' pictures' groups and frames (`-`: none).",
             "# `<run>/<shot> <sha256, 16 digits> <x>,<y>|- <group>,<frame>[;<group>,<frame>]|-`."]

    def text(pair):
        return "-" if pair is None else f"{pair[0]},{pair[1]}"

    for ident, (d, pointer, shown) in sorted(digests.items()):
        lines.append(f"{ident} {d} {text(pointer)} {pairs_text(shown) if shown else '-'}")
    (OVERVIEW / "drawn.txt").write_text("\n".join(lines) + "\n")


def shots_of(entry):
    return [s[len("shot:"):] for s in entry["steps"] if s.startswith("shot:")]


def drawn(m, base, record, only=None):
    """Every run (or `only`) drawn by ours alone against drawn.txt (no Wine); with `record` the
    digests written again. Returns the count not the same and the count not drawn."""
    digests = kept_digests()
    failed = broken = 0
    for e in entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        kept = {name: digests.get(f"{e['id']}/{name}") for name in shots_of(e)}
        try:
            if None in kept.values():
                raise RuntimeError(f"not recorded: `overview --only {e['id']} --record`")
            shots = ours(m, e, out, {name: k[2] for name, k in kept.items()})
        except (RuntimeError, OSError) as err:
            print(f"overview {e['id']}: not drawn ({m.last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        for name, (was, pointer, shown) in kept.items():
            now = digest(m, out / f"{name}.png", shots[name], pointer)
            failed += now != was
            print(f"overview {e['id']}/{name}: {'same' if now == was else 'CHANGED'}", flush=True)
            digests[f"{e['id']}/{name}"] = (now, pointer, shown)
    if record and not broken:
        write_digests(digests)
    return failed, broken


def recorded(m, e, out):
    """The run `e` shown in the original and drawn by ours: each shot's verdict (`ok`, `CHANGED`)
    and its digest's entry, by its name."""
    for attempt in (1, 2):
        try:
            taken = list(capture(m, e, out))
            break
        except (TimeoutError, RuntimeError, OSError, struct.error) as err:
            if attempt == 2:
                raise
            print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr, flush=True)
    shots = ours(m, e, out, {name: shown for name, _, _, shown, _ in taken})
    found = {}
    for name, cap, pointer, shown, left in taken:
        lines, png = shots[name], out / f"{name}.png"
        n, where = 0, ""
        if cap is None or closed(lines):
            same = closed(lines) == left
        else:
            np.save(out / f"{name}.npy", cap)
            mine = m.split_masked(h3cap.png565(png), pointer)
            differ = m.split_masked(cap, pointer) != mine
            n = int(differ.sum())
            same = n == 0
            if n:
                ys, xs = np.nonzero(differ)
                where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        print(f"{e['id']}/{name}: {n} differing{where}, left {left}, {lines}", flush=True)
        entry = (digest(m, png, lines, pointer), pointer and list(pointer), shown)
        found[name] = ("ok" if same else "CHANGED", entry)
    return found


def run(m, rest):
    """`overview`: every run of the set (or `--only` one) shown in the original and drawn by ours,
    its shots compared whole. `--record` writes the digests of the shots found the same
    (drawn.txt); `--drawn` compares ours alone with them, without Wine."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT
    if "--drawn" in rest:
        return 1 if drawn(m, base, False, only)[0] else 0
    digests = kept_digests()
    failed = 0
    for e in entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            found = recorded(m, e, out)
        except Exception as err:  # noqa: BLE001 (any failure fails this run alone)
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            failed += 1
            continue
        for name, (verdict, entry) in found.items():
            failed += verdict != "ok"
            print(f"{e['id']}/{name}: {verdict}", flush=True)
            if verdict == "ok":
                digests[f"{e['id']}/{name}"] = entry
    if "--record" in rest:
        write_digests(digests)
    return 1 if failed else 0
