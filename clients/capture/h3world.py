"""`h3map.py world` (E24 M6 T6g, `docs/epics/E24-design-m6.md` §6.46; the runbook's "The view of
the world"): the recordings of clients/map/world/set.toml, each a situation of that folder staged
as a still, the view of the world opened over it (by View Earth or View Air cast from the spell
book, or by V, the plain view), its inputs given at the frozen clock, and the whole screen compared
with ours (`h3-map-view world`), drawn from the original's live part read then."""

import json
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
import h3map
import h3mem

WORLD = h3map.CLIENTS / "map/world"
OUT_WORLD = h3map.CLIENTS / "out/world"
KEPT = WORLD / "kept"
# The window's dialog (`view_world_run` 0x5FBF90, its vtable 0x643C54) and its fields: the shown
# part's corner packed as a tile (+0x6C) and its columns and rows (+0x70, +0x74).
VTABLE = 0x643C54
CORNER, COLUMNS = 0x6C, 0x70
# What a cast reveals (0x5FBFE4 on), a byte each.
FLAGS = {"mines": 0x6AAB68, "ground": 0x6AAB78, "piles": 0x6AAB79, "artifacts": 0x6AAC08,
         "towns": 0x6AAC14, "heroes": 0x6AAC30}
EARTH, AIR = 3, 5
KEY_NAMES = {"id", "situation", "hero", "spell", "mastery", "by", "inputs", "differing", "why"}
VERBS = ("move", "press", "release", "click", "key", "keydown")
# The window's buttons and the minimap's corner by their names in an input.
SPOTS = {"x1": (638, 234), "x2": (701, 234), "x4": (765, 234), "puzzle": (645, 554),
         "level": (702, 554), "ok": (759, 554)}
MINIMAP = (630, 26)
# Where the pointer waits: on the date, an item without a hint, off the edges that scroll the view.
PARK = (700, 580)
# The hotkeys: xdotool's names and the original's scan codes.
KEYS = {"1": ("1", 2), "2": ("2", 3), "4": ("4", 5), "p": ("p", 0x19), "enter": ("Return", 0x1C),
        "escape": ("Escape", 1)}


def reveals(spell, mastery):
    """The flags a cast sets (0x5FBFE4 to 0x5FC03C), by name."""
    if spell == EARTH:
        return {"piles", *(["mines"] if mastery >= 2 else []), *(["ground"] if mastery >= 3 else [])}
    if spell == AIR:
        return {"artifacts", *(["heroes"] if mastery >= 2 else []),
                *(["towns"] if mastery >= 3 else [])}
    return set()


def spot(text):
    """An input's point: a button's name, `map:<x>,<y>` from the minimap's corner, or `<x>,<y>`."""
    if text in SPOTS:
        return SPOTS[text]
    base = (0, 0)
    if text.startswith("map:"):
        base, text = MINIMAP, text[4:]
    x, y = (int(v) for v in text.split(","))
    return base[0] + x, base[1] + y


def split_input(step):
    """An input's verb and its point or key."""
    verb, _, arg = step.partition(":")
    if verb not in VERBS:
        raise ValueError(f"`{step}` is no input")
    if verb == "release":
        if arg:
            raise ValueError(f"`{step}`: a release has no point")
        return verb, None
    if verb.startswith("key"):
        if arg not in KEYS:
            raise ValueError(f"`{step}` is no key of the window's")
        return verb, arg
    return verb, spot(arg)


def entries(only=None):
    """The recordings of set.toml (or the one `only`), checked."""
    found = tomllib.loads((WORLD / "set.toml").read_text())["world"]
    for e in found:
        extra = set(e) - KEY_NAMES
        if extra:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}")
        if ("spell" in e) != ("mastery" in e) or e.get("spell", EARTH) not in (EARTH, AIR):
            raise ValueError(f"{e['id']}: a spell (3 or 5) with its mastery")
        if e.get("by", "book") not in ("book", "flags") or ("by" in e and "spell" not in e):
            raise ValueError(f"{e['id']}: `by` is book or flags, with a spell")
        for step in e.get("inputs", []):
            split_input(step)
    if len({e["id"] for e in found}) != len(found):
        raise ValueError("an id twice")
    if only:
        found = [e for e in found if e["id"] == only]
        if not found:
            sys.exit(f"no view of the world `{only}` in clients/map/world/set.toml")
    return found


def ours_input(step):
    """An input as `h3-map-view world` takes it."""
    verb, arg = split_input(step)
    if arg is None:
        return verb
    if verb.startswith("key"):
        return f"{verb}:{KEYS[arg][1]}"
    return f"{verb}:{arg[0]},{arg[1]}"


def shown(mem):
    """The window's address while it is on top, else None."""
    top = mem.dialog()
    return top["at"] if top and top["vtable"] == VTABLE else None


def part(mem, at):
    """The part of the map the window shows, as ours prints it: `<columns> <rows> <x> <y> <z>`."""
    x, y, z = h3mem.unpack(mem.u32(at + CORNER))
    columns, rows = struct.unpack("<2i", mem.read(at + COLUMNS, 8))
    return f"{columns} {rows} {x} {y} {z}"


def give(game, step):
    """An input given at the frozen clock."""
    verb, arg = split_input(step)
    if verb == "move":
        game.move(*arg)
    elif verb == "press":
        game.move(*arg)
        time.sleep(0.2)
        h3drive.run("xdotool", "mousedown", "1")
    elif verb == "release":
        h3drive.run("xdotool", "mouseup", "1")
    elif verb == "click":
        game.click(*arg, 0.4)
    elif verb == "key":
        game.key(KEYS[arg][0], 0.4)
    else:
        h3drive.run("xdotool", "keydown", KEYS[arg][0])
    time.sleep(0.4)


def opened(game, mem, entry):
    """The window opened over the staged situation at the frozen clock: V's plain view, or the
    entry's spell cast from the book of Red's hero `hero`."""
    cast = "spell" in entry and entry.get("by", "book") == "book"
    if cast:
        player = mem.player(mem.current_player())
        index = player["heroes"][entry.get("hero", 0)]
        h3adv.select(game, mem, mem.hero(index)["name"])
        game.move(*PARK)
        time.sleep(0.3)
        game.key("c", 0.5)
        h3adv.wait_for(mem.spell_book, lambda: f"{entry['id']}: the spell book ({mem.dialog()})",
                       limit=15.0)
        time.sleep(0.5)
    else:
        # The pointer taken before the clock stops.
        game.move(*PARK)
        h3adv.wait_for(lambda: tuple(mem.cursor()[2:]) == PARK,
                       lambda: f"the cursor parked ({mem.cursor()})")
        time.sleep(0.5)
    now = game.clock("freeze")
    h3adv.wait_for(lambda: mem.map_due()[0] > now,
                   lambda: f"the palette tick past the frozen clock at {now} ({mem.map_due()})")
    if cast:
        places = mem.book_spells()
        if entry["spell"] not in places:
            raise RuntimeError(f"{entry['id']}: spell {entry['spell']} not on the page {places}")
        game.click(*h3drive.book_place(places.index(entry["spell"])), 0.4)
    else:
        game.key("v", 0.4)
    h3adv.wait_for(lambda: shown(mem), lambda: f"{entry['id']}: the view of the world "
                                               f"({mem.dialog()})", limit=15.0)
    flags = {name for name, at in FLAGS.items() if mem.read(at, 1)[0]}
    wanted = reveals(entry["spell"], entry["mastery"]) if cast else set()
    if flags != wanted:
        raise RuntimeError(f"{entry['id']}: the cast reveals {sorted(flags)}, not {sorted(wanted)}")
    if entry.get("by") == "flags":
        # The spell's flags written, the zoom's button clicked: the same part drawn again.
        for name in reveals(entry["spell"], entry["mastery"]):
            mem.write_bytes(FLAGS[name], b"\1")
        game.click(*SPOTS["x2"], 0.4)
    time.sleep(0.5)


def capture(entry, out):
    """One recording: the screen, the part the window shows (None once it closed) and what is read
    after a close. Writes `world.xwd` and the live part (`live.toml`)."""
    path = WORLD / f"{entry['situation']}.toml"
    game, mem, sit, turn = h3map.stage(path, out)
    held = {}
    try:
        def read():
            return mem.player(mem.current_player())["heroes"], \
                [mem.hero(i)["spell_points"] for i in mem.player(mem.current_player())["heroes"]], \
                mem.explored_rows(mem.current_player())

        before = read()
        opened(game, mem, entry)
        for step in entry.get("inputs", []):
            verb, arg = split_input(step)
            if verb == "press":
                held["mouse"] = "1"
            elif verb == "release":
                held.pop("mouse", None)
            elif verb == "keydown":
                held["key"] = KEYS[arg][0]
            give(game, step)
        at = shown(mem)
        said = part(mem, at) if at else None
        if at is None:
            h3adv.wait_for(lambda: mem.dialog() is None or mem.dialog()["vtable"] != VTABLE,
                           lambda: f"{entry['id']}: the window closed ({mem.dialog()})")
            # The pointer back where the live part has it (OK's click moved it): its item's hint.
            game.move(*PARK)
            time.sleep(0.5)
        elif "mouse" not in held:
            game.move(*PARK)
            time.sleep(0.5)
        k, k_rivers = h3map.cycle_step(mem)
        cap = game.settled()
        game.dump(out / "world.xwd")
        if not np.array_equal(h3drive.xwd565((out / "world.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
        sit = {**sit, "view": [*mem.view(), mem.view_level()]}
        live = h3map.live_part(mem, sit, turn, k, k_rivers)
        if at or "spell" not in entry:
            # The window draws with the objects' step as it is, no redraw having counted since; the
            # plain view's close alike (a cast's counts one after it).
            live = re.sub(r"^frames = .*$", f"frames = {mem.frame_steps()}", live, flags=re.M)
        (out / "live.toml").write_text("# The original's live part under the view of the world "
                                       "(h3map.py world).\n" + live)
        after = read()
    finally:
        if "mouse" in held:
            h3drive.run("xdotool", "mouseup", "1")
        if "key" in held:
            h3drive.run("xdotool", "keyup", held["key"])
        game.stop()
    facts = {"mana": [before[1], after[1]], "explored_same": before[2] == after[2]}
    return cap, said, facts


def ours(entry, map_path, live_path, png):
    """Ours of `entry` drawn with a live part read; the lines it printed."""
    x, y, z = tomllib.loads(Path(live_path).read_text())["view"]
    closed = entry.get("inputs", []) and closes(entry)
    args = [h3map.MAP_VIEW, "render" if closed else "world", map_path, "--view", f"{x},{y},{z}",
            "--live", live_path, "--bugs", "original", "--out", png]
    if not closed:
        if "spell" in entry:
            args += ["--spell", str(entry["spell"]), "--mastery", str(entry["mastery"])]
        for step in entry.get("inputs", []):
            args += ["--input", ours_input(step)]
    return h3map.run(*args).splitlines()


def closes(entry):
    """Whether the entry's last input closes the window."""
    last = entry.get("inputs", [""])[-1:]
    return last and last[0] in ("click:ok", "key:enter", "key:escape")


def drawn_digests():
    """drawn.txt's digests by id."""
    path = WORLD / "drawn.txt"
    if not path.exists():
        return {}
    return dict(line.split()[:2] for line in path.read_text().splitlines()
                if line and not line.startswith("#"))


def write_digests(digests):
    lines = ["# Ours of each view of the world recorded (h3map.py world --record), drawn with the "
             "live part", "# its last recording kept (kept/<id>.toml): the digest of the whole "
             "screen", "# (h3drive.png_digest), `<id> <sha1, 16 digits>`."]
    lines += [f"{i} {d}" for i, d in sorted(digests.items())]
    (WORLD / "drawn.txt").write_text("\n".join(lines) + "\n")


def draw(entry, out, live_path):
    """Ours of `entry` into `out`: its lines and digest."""
    path = WORLD / f"{entry['situation']}.toml"
    sit = tomllib.loads(path.read_text())
    h3map.write_map(path, sit, out / "map.h3m")
    lines = ours(entry, out / "map.h3m", live_path, out / "ours.png")
    return lines, h3drive.png_digest(out / "ours.png", h3map.panel_rects())


def stale(entry):
    """Why the entry's kept live part cannot draw it (none kept, another staging's), else None."""
    kept = KEPT / f"{entry['id']}.toml"
    if not kept.exists():
        return f"no kept live part (`world --only {entry['id']} --record`)"
    sit = tomllib.loads((WORLD / f"{entry['situation']}.toml").read_text())
    view = tomllib.loads(kept.read_text())["view"]
    if tomllib.loads(kept.read_text()).get("situation") != h3map.situation_digest(
            {**sit, "view": view}):
        return "STALE (the situation changed since its recording)"
    return None


def drawn(base, record):
    """`drawn` over the recordings: ours of each with its kept live part, its digest against the
    one kept; with `record` the digests written again. Returns the count not the same and the
    count not drawn."""
    digests, failed, broken = drawn_digests(), 0, 0
    for e in entries():
        ident, why = e["id"], stale(e)
        if why is None and ident not in digests:
            why = f"not recorded (`world --only {ident} --record`)"
        if why is None:
            out = base / ident
            out.mkdir(parents=True, exist_ok=True)
            try:
                _, digest = draw(e, out, KEPT / f"{ident}.toml")
            except (RuntimeError, OSError) as err:
                why = f"the viewer failed ({h3map.last_lines(err)})"
        if why is not None:
            print(f"world {ident}: {why}", flush=True)
            failed += 1
            broken += 1
            continue
        verdict = "same" if digest == digests[ident] else "CHANGED"
        failed += verdict != "same"
        print(f"world {ident}: {verdict}", flush=True)
        digests[ident] = digest
    if record and not broken:
        write_digests(digests)
    return failed, broken


def captured(entry, out):
    """[`capture`], tried twice, kept in `out` (`captured.json` beside the screen's dump)."""
    ident = entry["id"]
    for attempt in (1, 2):
        try:
            cap, said, facts = capture(entry, out)
            break
        except (TimeoutError, RuntimeError, OSError, struct.error) as err:
            if attempt == 2:
                raise
            print(f"{ident}: not shown ({err}); shown again", file=sys.stderr, flush=True)
    (out / "captured.json").write_text(json.dumps({"entry": entry, "part": said, "facts": facts}))
    return cap, said, facts


def reused(entry, out):
    """The original's side of an entry's last capture in `out`, taken with the same inputs."""
    kept = json.loads((out / "captured.json").read_text())
    drawing = {"id", "differing", "why"}
    if {k: v for k, v in kept["entry"].items() if k not in drawing} != {
            k: v for k, v in entry.items() if k not in drawing}:
        raise RuntimeError("captured with other inputs")
    cap = h3drive.xwd565((out / "world.xwd").read_bytes())
    return cap, kept["part"], kept["facts"]


def recorded(entry, out, digests, options):
    """One recording shown in the original and drawn by ours; whether it is as recorded."""
    ident = entry["id"]
    cap, said, facts = (reused if "--reuse" in options else captured)(entry, out)
    if "--capture" in options:
        print(f"{ident}: captured, part {said}, {facts['mana']}", flush=True)
        return True
    record = "--record" in options
    lines, digest = draw(entry, out, out / "live.toml")
    (out / "facts.txt").write_text(json.dumps(facts) + "\n" + "\n".join(lines) + "\n")
    mask = h3map.masked_for(cap.shape)
    n, where = h3cap.compare(cap, h3cap.png565(out / "ours.png"), mask, out / "diff.png")
    parts = [line[5:] for line in lines if line.startswith("part ")]
    # The window's part is ours' last; a close has none, spends the cast's cost and tells nothing.
    same = said == (parts[-1] if parts else None) and facts["explored_same"]
    known = entry.get("differing")
    verdict = "CHANGED" if not same or (known is not None and n != known) else (
        "new" if known is None else "ok")
    spent = f", mana {facts['mana'][0]} to {facts['mana'][1]}" if closes(entry) else ""
    print(f"{ident}: {n} differing{where}, part {said}"
          f"{'' if same else f' (ours {parts[-1:]}, explored same {facts["explored_same"]})'}"
          f"{spent}: {verdict}", flush=True)
    if record and verdict != "CHANGED":
        KEPT.mkdir(exist_ok=True)
        # Without the mouse-over's facts, which the pointer on the panel never asks for.
        live = (out / "live.toml").read_text().split("\n[hover]\n")[0]
        (KEPT / f"{ident}.toml").write_text(live.rstrip("\n") + "\n")
        digests[ident] = digest
    return verdict == "ok"


def run_world(rest):
    """`world` (E24 M6 T6g): every recording of clients/map/world/set.toml (or one) shown in the
    original and drawn by ours, the whole screen and the part shown compared; with `--record`
    ours' digests and the live parts written. With `--drawn` ours alone (no Wine), `--capture`
    the original alone, `--reuse` ours against the original's side captured last."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_WORLD
    if "--drawn" in rest:
        failed, _ = drawn(base, "--record" in rest)
        return 1 if failed else 0
    digests, failed = drawn_digests(), 0
    for e in entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            failed += not recorded(e, out, digests, rest)
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
    if "--record" in rest:
        write_digests(digests)
    return 1 if failed else 0
