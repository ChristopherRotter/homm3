"""`h3map.py screens` (E24 L8, `docs/epics/E24-design-last.md` §9.80, §9.82; the runbook's "The
adventure options and the puzzle map"): the recordings of clients/map/screens/set.toml, each a
situation of that folder staged as a still, the Adventure Options window or the puzzle map opened
over it at the frozen clock by its key, its inputs given, and the whole screen compared with ours
(`h3-map-view options` or `puzzle`), drawn from the original's live part read then. A puzzle's marks
are written over the map's first Obelisks for Red; ours are the engine's, of the game the same map
begins, after Red's hero 0 walked onto as many of them."""

import gzip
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

SCREENS = h3map.CLIENTS / "map/screens"
OUT_SCREENS = h3map.CLIENTS / "out/screens"
KEPT = SCREENS / "kept"
# The two dialogs' vtables (0x4051D0's, puzzle_dialog_construct 0x52C1E0's) and the keys that open
# them on the map.
VTABLES = {"options": 0x63A610, "puzzle": 0x640600}
KEYS_OF = {"options": "a", "puzzle": "p"}
# A dissolve's step (0x41AA00) and its steps (screen_dissolve 0x602DC0).
STEP_MS, STEPS = 220, 8
# The Obelisks' marks (game +0x4E3E9, a byte each), the item the options last had entered.
MARKS, HOVERED = 0x4E3E9, 0x65F46C
# Each colour's faction at the setup (game +0x1F6B0, an i32 each), whose puzzle it is.
FACTIONS = 0x1F6B0
KEY_NAMES = {"id", "situation", "window", "visited", "step", "faction", "inputs",
             "differing", "why"}
VERBS = ("move", "press", "release", "click", "right", "rightup", "key", "keydown")
# The options' buttons and OK, the puzzle map's OK by their names in an input.
SPOTS = {"world": (300, 150), "puzzle": (300, 208), "dig": (300, 266), "scenario": (300, 324),
         "replay": (300, 382), "back": (480, 430), "ok": (700, 552)}
# Where the pointer waits: on the date, off both the options' window and the puzzle map's OK.
PARK = (700, 580)
KEYS = {"v": ("v", 0x2F), "p": ("p", 0x19), "i": ("i", 0x17), "d": ("d", 0x20), "r": ("r", 0x13),
        "enter": ("Return", 0x1C), "escape": ("Escape", 1)}


def split_input(step):
    """An input's verb and its point or key."""
    verb, _, arg = step.partition(":")
    if verb not in VERBS:
        raise ValueError(f"`{step}` is no input")
    if verb in ("release", "rightup"):
        if arg:
            raise ValueError(f"`{step}`: a release has no point")
        return verb, None
    if verb.startswith("key"):
        if arg not in KEYS:
            raise ValueError(f"`{step}` is no key of the windows'")
        return verb, arg
    if arg in SPOTS:
        return verb, SPOTS[arg]
    x, y = (int(v) for v in arg.split(","))
    return verb, (x, y)


def entries(only=None):
    """The recordings of set.toml (or the one `only`), checked."""
    found = tomllib.loads((SCREENS / "set.toml").read_text())["screen"]
    for e in found:
        extra = set(e) - KEY_NAMES
        if extra:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}")
        if e["window"] not in VTABLES:
            raise ValueError(f"{e['id']}: a window is options or puzzle")
        if e["window"] == "options" and extra_puzzle(e):
            raise ValueError(f"{e['id']}: {extra_puzzle(e)} is a puzzle's")
        if not 0 <= e.get("step", STEPS) <= STEPS:
            raise ValueError(f"{e['id']}: a step from 0 to {STEPS}")
        for step in e.get("inputs", []):
            split_input(step)
    if len({e["id"] for e in found}) != len(found):
        raise ValueError("an id twice")
    if only:
        found = [e for e in found if e["id"] == only]
        if not found:
            sys.exit(f"no recording `{only}` in clients/map/screens/set.toml")
    return found


def extra_puzzle(entry):
    """The puzzle's own keys an entry has."""
    return sorted(set(entry) & {"visited", "step", "faction"})


def ours_input(step):
    """An input as `h3-map-view options` and `puzzle` take it."""
    verb, arg = split_input(step)
    if arg is None:
        return verb
    if verb.startswith("key"):
        return f"{verb}:{KEYS[arg][1]}"
    return f"{verb}:{arg[0]},{arg[1]}"


def closes(entry):
    """What the entry's last input chooses or closes: `closed`, `chosen <name>`, else None."""
    last = (entry.get("inputs") or [""])[-1]
    names = {"key:v": "world", "key:p": "puzzle", "key:i": "scenario", "key:d": "dig",
             "key:r": "replay"}
    if entry["window"] == "options" and last in names:
        return f"chosen {names[last]}"
    done = ("key:enter", "key:escape", "click:back" if entry["window"] == "options" else "click:ok")
    return "closed" if last in done else None


def give(game, step):
    """An input given at the frozen clock."""
    verb, arg = split_input(step)
    if verb == "move":
        game.move(*arg)
    elif verb in ("press", "right"):
        game.move(*arg)
        time.sleep(0.2)
        h3drive.run("xdotool", "mousedown", "1" if verb == "press" else "3")
    elif verb in ("release", "rightup"):
        h3drive.run("xdotool", "mouseup", "1" if verb == "release" else "3")
    elif verb == "click":
        game.click(*arg, 0.4)
    elif verb == "key":
        game.key(KEYS[arg][0], 0.4)
    else:
        h3drive.run("xdotool", "keydown", KEYS[arg][0])
    time.sleep(0.4)


def shown(mem, window):
    """Whether the entry's window is on top."""
    top = mem.dialog()
    return bool(top) and top["vtable"] == VTABLES[window]


# The Obelisks ours' hero walks onto a day, for the engine's marks (the window's date is the
# still's).
VISITS_A_DAY = 2


def order(sit):
    """The situation's Obelisks as the game numbers them (by level, row, column)."""
    found = [tuple(o["at"]) for o in sit.get("objects", []) if o["def"].lower().startswith("avxobl")]
    return sorted(found, key=lambda at: (at[1], at[0]))


def grail(sit):
    """The situation's Grail's tile."""
    return next(tuple(o["at"]) for o in sit["objects"] if o["def"].lower() == "avzgrail.def")


def origin(at):
    """The puzzle's view's first tile on the map for the Grail's (`puzzle_origin` 0x4CEA70): its
    column less 9 and its row less 8, each shifted by random_between(-2, 2) with the C runtime's
    generator seeded by the tile."""
    seed = (at[0] * 67843 + at[1] * 81901 + 79451) & 0xFFFFFFFF
    shifted = []
    for v, middle in zip(at, (9, 8)):
        seed = (seed * 0x343FD + 0x269EC3) & 0xFFFFFFFF
        shifted.append(v - middle - 2 + (seed >> 16 & 0x7FFF) % 5)
    return tuple(shifted)


def opened(game, mem, entry, sit):
    """The window opened over the staged situation at the frozen clock, its last entered item
    none; the puzzle's marks written before. The palette cycles' steps (the terrains', the
    rivers') and the objects' frame step the puzzle's view was drawn with; None where it draws
    none."""
    game.move(*PARK)
    h3adv.wait_for(lambda: tuple(mem.cursor()[2:]) == PARK,
                   lambda: f"the cursor parked ({mem.cursor()})")
    time.sleep(0.5)
    window = entry["window"]
    if window == "options":
        mem.write_bytes(HOVERED, struct.pack("<i", -1))
    else:
        marks = entry.get("visited", 0)
        if marks > len(order(sit)):
            raise ValueError(f"{entry['id']}: {marks} marks of {len(order(sit))} Obelisks")
        count = mem.obelisks()["count"]
        if count != len(order(sit)):
            raise RuntimeError(f"{entry['id']}: the map numbers {count} Obelisks")
        bit = 1 << mem.current_player()
        for k in range(marks):
            mem.write_bytes(mem.game() + MARKS + k, bytes([bit]))
        mem.write_bytes(mem.game() + FACTIONS + 4 * mem.current_player(),
                        struct.pack("<i", entry.get("faction", 0)))
    now = game.clock("freeze")
    h3adv.wait_for(lambda: mem.map_due()[0] > now,
                   lambda: f"the palette tick past the frozen clock at {now} ({mem.map_due()})")
    game.key(KEYS_OF[window], 0.6)
    step = entry.get("step", STEPS)
    drawn_at = None
    if window == "puzzle" and entry.get("visited", 0):
        # The puzzle's view was drawn as the window opened, before the dissolve moves the clock.
        drawn_at = (*h3map.cycle_step(mem), mem.frame_steps())
        # The dissolve holds the clock: each step 220 ms, the window's loop after the last.
        for _ in range(step):
            game.clock(f"step {STEP_MS}", settle_reads=200)
        if step < STEPS:
            return drawn_at
    h3adv.wait_for(lambda: shown(mem, window),
                   lambda: f"{entry['id']}: the window ({mem.dialog()})", limit=15.0)
    time.sleep(0.5)
    return drawn_at


def capture(entry, out):
    """One recording: the screen, whether the window still shows. Writes `screen.xwd` and the live
    part (`live.toml`)."""
    path = SCREENS / f"{entry['situation']}.toml"
    game, mem, sit, turn = h3map.stage(path, out)
    held = {}
    try:
        drawn_at = opened(game, mem, entry, sit)
        for step in entry.get("inputs", []):
            verb, arg = split_input(step)
            if verb == "press":
                held["1"] = "mouseup"
            elif verb == "right":
                held["3"] = "mouseup"
            elif verb == "release":
                held.pop("1", None)
            elif verb == "rightup":
                held.pop("3", None)
            elif verb == "keydown":
                held[KEYS[arg][0]] = "keyup"
            give(game, step)
        on = shown(mem, entry["window"])
        k, k_rivers = h3map.cycle_step(mem)
        cap = game.settled()
        game.dump(out / "screen.xwd")
        if not np.array_equal(h3drive.xwd565((out / "screen.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
        sit = {**sit, "view": [*mem.view(), mem.view_level()]}
        frames = None
        if drawn_at and closes(entry) is None:
            k, k_rivers, frames = drawn_at
        live = h3map.live_part(mem, sit, turn, k, k_rivers)
        if frames is not None:
            live = re.sub(r"^frames = .*$", f"frames = {frames}", live, flags=re.M)
        (out / "live.toml").write_text("# The original's live part under the window "
                                       "(h3map.py screens).\n" + live)
        cursor = mem.cursor()
    finally:
        for what, up in held.items():
            h3drive.run("xdotool", up, what)
        game.stop()
    return cap, on, {"cursor": list(cursor)}


def ours(entry, out, live_path, png):
    """Ours of `entry` drawn with a live part read; the lines it printed."""
    path = SCREENS / f"{entry['situation']}.toml"
    sit = tomllib.loads(path.read_text())
    x, y, z = tomllib.loads(Path(live_path).read_text())["view"]
    # A game begins on a gzip-compressed map alone (a puzzle's), as every shipped one is.
    packed = out / "map.gz"
    packed.write_bytes(gzip.compress((out / "map.h3m").read_bytes(), mtime=0))
    args = [h3map.MAP_VIEW, entry["window"], packed, "--view", f"{x},{y},{z}",
            "--live", live_path, "--bugs", "original", "--out", png]
    if entry["window"] == "options":
        args += ["--dig"]
    else:
        script = []
        for k, (x, y) in enumerate(order(sit)[:entry.get("visited", 0)]):
            if k and k % VISITS_A_DAY == 0:
                script += ["0 end-turn", "1 end-turn"]
            script.append(f"0 to 0 {x},{y},0")
        (out / "script.txt").write_text("\n".join(script) + "\n")
        args += ["--script", out / "script.txt", "--step", str(entry.get("step", STEPS))]
        args += ["--faction", str(entry.get("faction", 0))]
        # What the engine tells no player: the original's mark, and the objects' own phases.
        (gx, gy), (x, y) = grail(sit), origin(grail(sit))
        args += ["--mark", f"{gx - x},{gy - y}", "--origin", f"{x},{y}"]
    for step in entry.get("inputs", []):
        verb, arg = split_input(step)
        if verb in ("press", "right", "click"):
            # The mouse comes there first, as the harness moves it.
            args += ["--input", f"move:{arg[0]},{arg[1]}"]
        args += ["--input", ours_input(step)]
    return h3map.run(*args).splitlines()


def drawn_digests():
    """drawn.txt's digests by id."""
    path = SCREENS / "drawn.txt"
    if not path.exists():
        return {}
    return dict(line.split()[:2] for line in path.read_text().splitlines()
                if line and not line.startswith("#"))


def write_digests(digests):
    lines = ["# Ours of each window recorded (h3map.py screens --record), drawn with the live part",
             "# its last recording kept (kept/<id>.toml): the digest of the whole screen",
             "# (h3drive.png_digest), `<id> <sha1, 16 digits>`."]
    lines += [f"{i} {d}" for i, d in sorted(digests.items())]
    (SCREENS / "drawn.txt").write_text("\n".join(lines) + "\n")


def draw(entry, out, live_path):
    """Ours of `entry` into `out`: its lines and digest."""
    path = SCREENS / f"{entry['situation']}.toml"
    sit = tomllib.loads(path.read_text())
    h3map.write_map(path, sit, out / "map.h3m")
    lines = ours(entry, out, live_path, out / "ours.png")
    return lines, h3drive.png_digest(out / "ours.png", h3map.panel_rects())


def stale(entry):
    """Why the entry's kept live part cannot draw it (none kept, another staging's), else None."""
    kept = KEPT / f"{entry['id']}.toml"
    if not kept.exists():
        return f"no kept live part (`screens --only {entry['id']} --record`)"
    sit = tomllib.loads((SCREENS / f"{entry['situation']}.toml").read_text())
    live = tomllib.loads(kept.read_text())
    if live.get("situation") != h3map.situation_digest({**sit, "view": live["view"]}):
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
            why = f"not recorded (`screens --only {ident} --record`)"
        if why is None:
            out = base / ident
            out.mkdir(parents=True, exist_ok=True)
            try:
                _, digest = draw(e, out, KEPT / f"{ident}.toml")
            except (RuntimeError, OSError) as err:
                why = f"the viewer failed ({h3map.last_lines(err)})"
        if why is not None:
            print(f"screens {ident}: {why}", flush=True)
            failed += 1
            broken += 1
            continue
        verdict = "same" if digest == digests[ident] else "CHANGED"
        failed += verdict != "same"
        print(f"screens {ident}: {verdict}", flush=True)
        digests[ident] = digest
    if record and not broken:
        write_digests(digests)
    return failed, broken


def captured(entry, out):
    """[`capture`], tried twice, kept in `out` (`captured.json` beside the screen's dump)."""
    ident = entry["id"]
    for attempt in (1, 2):
        try:
            cap, on, facts = capture(entry, out)
            break
        except (TimeoutError, RuntimeError, OSError, struct.error) as err:
            if attempt == 2:
                raise
            print(f"{ident}: not shown ({err}); shown again", file=sys.stderr, flush=True)
    (out / "captured.json").write_text(json.dumps({"entry": entry, "on": on, "facts": facts}))
    return cap, on, facts


def reused(entry, out):
    """The original's side of an entry's last capture in `out`, taken with the same inputs."""
    kept = json.loads((out / "captured.json").read_text())
    drawing = {"id", "differing", "why"}
    if {k: v for k, v in kept["entry"].items() if k not in drawing} != {
            k: v for k, v in entry.items() if k not in drawing}:
        raise RuntimeError("captured with other inputs")
    cap = h3drive.xwd565((out / "screen.xwd").read_bytes())
    return cap, kept["on"], kept["facts"]


def recorded(entry, out, digests, options):
    """One recording shown in the original and drawn by ours; whether it is as recorded."""
    ident = entry["id"]
    cap, on, facts = (reused if "--reuse" in options else captured)(entry, out)
    if "--capture" in options:
        print(f"{ident}: captured, the window {'shown' if on else 'gone'}, {facts}", flush=True)
        return True
    lines, digest = draw(entry, out, out / "live.toml")
    (out / "facts.txt").write_text(json.dumps(facts) + "\n" + "\n".join(lines) + "\n")
    mask = h3map.masked_for(cap.shape)
    n, where = h3cap.compare(cap, h3cap.png565(out / "ours.png"), mask, out / "diff.png")
    # The window gone in both, by the choice the entry names.
    said = next((line for line in lines if line == "closed" or line.startswith("chosen ")), None)
    # Not on top: the window before its loop, one under the help it holds, one closed.
    dissolving = entry["window"] == "puzzle" and entry.get("step", STEPS) < STEPS
    helped = (entry.get("inputs") or [""])[-1].startswith("right:")
    same = said == closes(entry) and (dissolving or on == (said is None and not helped))
    known = entry.get("differing")
    verdict = "CHANGED" if not same or (known is not None and n != known) else (
        "new" if known is None else "ok")
    print(f"{ident}: {n} differing{where}, {said or 'shown'}{'' if same else f' (not so: {on})'}: "
          f"{verdict}", flush=True)
    if "--record" in options and verdict != "CHANGED":
        KEPT.mkdir(exist_ok=True)
        live = (out / "live.toml").read_text().split("\n[hover]\n")[0]
        (KEPT / f"{ident}.toml").write_text(live.rstrip("\n") + "\n")
        digests[ident] = digest
    return verdict == "ok"


def run_screens(rest):
    """`screens` (E24 L8): every recording of clients/map/screens/set.toml (or one) shown in the
    original and drawn by ours, the whole screen compared; with `--record` ours' digests and the
    live parts written. With `--drawn` ours alone (no Wine), `--capture` the original alone,
    `--reuse` ours against the original's side captured last."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_SCREENS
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
