"""The Hill Fort's window recorded and compared (E24 M6 T6e, `map-client-sub1`;
docs/epics/E24-design-m6.md §6.41; the runbook's "The Hill Fort"): `h3map.py hill-fort` and its part
of `h3map.py drawn`. Its recordings' list and situations are clients/map/hill-fort/ (set.toml,
drawn.txt: ours' digests), the captures' folder clients/out/hill-fort (local). `m` is the h3map
module that runs it (its helpers: the stage, the inputs' keys, the digests)."""

import hashlib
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

FORT = Path(__file__).resolve().parents[1] / "map/hill-fort"
OUT = Path(__file__).resolve().parents[1] / "out/hill-fort"
# Its items by the inputs' names (h3-map-view hill-fort's): the topmost box's `ok` (a box's and the
# creature dialog's OK have the window's id), All, the hero's portrait, the title, the status line;
# by slot (`row:<i>` and the like) its button, creature, count, gold's and second resource's text;
# the sum's resource (`sum:<r>`).
ITEMS = {"ok": 0x7802, "all": 204, "portrait": 203, "title": 202, "status": 201}
INDEXED = {"row": 261, "creature": 205, "count": 212, "gold": 226, "second": 240, "sum": 254}
KEYS = {"enter": "Return", "escape": "Escape", "a": "a", **{str(k): str(k) for k in range(1, 8)}}
VERBS = ("hover", "click", "press", "rpress", "release", "rrelease", "key")
ENTRY_KEYS = {"id", "situation", "step", "inputs", "pointer", "differing", "closed", "why"}
# A creature's dialog over the window (centred), its picture's group and frame read for ours.
CREATURE_BOX = [251, 144, 298, 311]


def entries(m, only=None):
    """The recordings of clients/map/hill-fort/set.toml (or the one `only`), checked."""
    found = tomllib.loads((FORT / "set.toml").read_text())["window"]
    for e in found:
        extra = set(e) - ENTRY_KEYS
        if extra or e["step"] not in m.ARMY_STEPS:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, or no such step")
        for step in e.get("inputs", []):
            verb, _, arg = step.partition(":")
            alone = verb in ("release", "rrelease")
            if verb not in VERBS or alone != (step == verb) or (verb == "key" and arg not in KEYS):
                raise ValueError(f"{e['id']}: `{step}` is no input")
        if e.get("pointer", "park") not in ("park", "keep"):
            raise ValueError(f"{e['id']}: `pointer` is park or keep")
    if only:
        found = [e for e in found if e["id"] == only]
        if not found:
            sys.exit(f"no Hill Fort `{only}` in clients/map/hill-fort/set.toml")
    return found


def point(mem, corner, spot):
    """The screen's point of an input's `spot` in the original's window at `corner`: an item's
    centre by name or slot (the topmost dialog's), or `x,y` from the window's corner."""
    if spot in ITEMS:
        return h3adv.item_centre(mem, ITEMS[spot])
    family, _, index = spot.partition(":")
    if family in INDEXED and index.isdigit():
        return h3adv.item_centre(mem, INDEXED[family] + int(index))
    x, y = (int(v) for v in spot.split(","))
    return corner[0] + x, corner[1] + y


def after_of(mem, index):
    """The hero `index`'s army and Red's treasury in the original's game, as ours' `army hero` and
    `treasury` lines write them."""
    army = " ".join(f"{k}:{t}:{c}" for k, (t, c) in enumerate(mem.hero(index)["slots"]) if t >= 0)
    held = mem.player(mem.current_player())["resources"].values()
    return {"army": army, "treasury": " ".join(str(v) for v in held)}


def ours_after(lines):
    """Ours' army and treasury once closed, as [`after_of`] writes the original's."""
    found = {}
    for line in lines:
        if line.startswith("army hero"):
            found["army"] = line[len("army hero"):].strip()
        if line.startswith("treasury "):
            found["treasury"] = line[len("treasury "):]
    return found


def states(mem):
    """The rows' states of the original's window and the whole's, as ours' `rows` line."""
    fort = mem.hill_fort()
    if fort is None:
        return None
    slots = ["-" if r["creature"] < 0 else str(r["state"]) for r in fort["rows"]]
    return " ".join([*slots, str(fort["whole"])])


def capture(m, entry, out):
    """One recording: the situation staged, Red's one hero stepped by the arrow key onto the Hill
    Fort, the clock frozen once its window shows, the pointer parked; each input given and the
    frozen clock stepped after it. Returns the screen (dumped, `hill-fort.xwd`), the topmost box
    (None once closed), the pointer kept over it (None when parked), a creature's dialog's
    picture's group and frame (None without one), once closed the hero's army and the treasury
    after, the window's corner and its rows' states as they show (None while a box covers it or
    closed)."""
    game, mem, _, _ = m.stage(FORT / f"{entry['situation']}.toml", out)
    buttons = []
    try:
        player = mem.player(mem.current_player())
        if len(player["heroes"]) != 1:
            raise ValueError(f"{entry['id']}: Red has {len(player['heroes'])} heroes, not one")
        index = player["heroes"][0]
        game.move(*m.CREATURE_PARK)
        game.key(m.ARMY_STEPS[entry["step"]], 0.5)
        h3adv.wait_for(lambda: mem.hill_fort() is not None,
                       lambda: f"{entry['id']}: the Hill Fort ({mem.dialog()})", limit=15.0)
        time.sleep(0.5)
        game.clock("freeze")
        m.creature_settle(game)
        corner = mem.dialog()["box"][:2]
        pointer, picture = None, None
        for step in entry.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb in ("hover", "click", "press", "rpress"):
                pointer = point(mem, corner, arg)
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
            # A creature's dialog's picture while it shows, a description held over it too (E24 M6
            # T9: MCL-STUB-126's).
            shown = mem.dialog() or {}
            if shown.get("box") == CREATURE_BOX:
                picture = next((i["at"] for i in mem.dialog_items()
                                if i["id"] == m.CREATURE_PICTURE), None)
            elif shown.get("box", [0, 0])[:2] == corner:
                picture = None
        if not buttons and (entry.get("pointer", "park") == "park" or pointer is None):
            game.move(*m.CREATURE_PARK)
            pointer = None
            m.creature_settle(game)
        top = mem.dialog() or {}
        after, kind = None, None
        if entry.get("closed"):
            if mem.hill_fort() is not None:
                raise RuntimeError(f"{entry['id']}: the Hill Fort did not close ({top})")
            after = after_of(mem, index)
        elif not top:
            raise RuntimeError(f"{entry['id']}: the Hill Fort closed")
        elif picture is not None:
            kind = [mem.i32(picture + m.CREATURE_GROUP), mem.i32(picture + m.CREATURE_FRAME)]
        cap = game.settled()
        game.dump(out / "hill-fort.xwd")
        if not np.array_equal(h3drive.xwd565((out / "hill-fort.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
        rows = states(mem)
    finally:
        for button in buttons:
            h3drive.run("xdotool", "mouseup", button)
        game.stop()
    box = None if entry.get("closed") else top["box"]
    return cap, box, pointer, kind, after, corner, rows


def ours(m, entry, corner, png, kind=None):
    """Ours of `entry` (`h3-map-view hill-fort`, from the engine's view) into `png`, its inputs'
    points from `corner` (the original's window's), a creature's dialog's picture at `kind`: its
    boxes (none once closed) and its lines."""
    args = [str(FORT / f"{entry['situation']}.toml"), "--step", entry["step"], "--out", str(png)]
    if kind is not None:
        args += ["--type-shown", f"{kind[0]},{kind[1]}"]
    inputs = entry.get("inputs", [])
    for step in inputs:
        args += ["--input", m.recruit_ours_input(step, corner)]
    held = sum((s.split(":")[0] in ("press", "rpress")) - (s in ("release", "rrelease"))
               for s in inputs)
    if entry.get("pointer", "park") == "park" and not held and not entry.get("closed"):
        args += ["--input", f"hover:{m.CREATURE_PARK[0]},{m.CREATURE_PARK[1]}"]
    lines = m.run(m.MAP_VIEW, "hill-fort", *args).splitlines()
    boxes = [[int(v) for v in line.split()[1:]] for line in lines if line.startswith("box ")]
    return boxes, [line for line in lines if not line.startswith("box ")]


def digest(m, screen, boxes, lines, pointer):
    """The digest of ours: the pixels inside `boxes` in order (the cursor's square masked), or
    the army and the treasury once closed."""
    if boxes:
        return m.creature_digest(m.split_masked(screen, pointer), boxes)
    text = "\n".join(line for line in lines if line.startswith(("army ", "treasury ")))
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def kept_digests():
    """drawn.txt's: `(digest, corner, pointer, picture)` by id."""
    path = FORT / "drawn.txt"
    if not path.exists():
        return {}

    def pair(text):
        return None if text == "-" else [int(v) for v in text.split(",")]

    lines = [line.split() for line in path.read_text().splitlines()
             if line and not line.startswith("#")]
    return {ident: (d, pair(corner), pair(pointer), pair(kind))
            for ident, d, corner, pointer, kind in lines}


def write_digests(digests):
    lines = ["# Ours of each Hill Fort's window recorded (h3map.py hill-fort --record): the digest of",
             "# the pixels inside its boxes (the cursor's square at a kept pointer masked) or, once",
             "# closed, of the hero's army and the treasury; the original's window's corner the",
             "# inputs' points are from, the pointer kept (`-`: parked) and a creature's dialog's",
             "# picture's group and frame (`-`: none).",
             "# `<id> <sha256, 16 digits> <x>,<y> <x>,<y>|- <group>,<frame>|-`."]

    def text(pair):
        return "-" if pair is None else f"{pair[0]},{pair[1]}"

    for ident, (d, corner, pointer, kind) in sorted(digests.items()):
        lines.append(f"{ident} {d} {text(corner)} {text(pointer)} {text(kind)}")
    (FORT / "drawn.txt").write_text("\n".join(lines) + "\n")


def drawn_one(m, e, kept, out):
    """Ours of entry `e` against its kept digest: `same` or `CHANGED`, and the digest."""
    boxes, lines = ours(m, e, kept[1], out / "ours.png", kept[3])
    if bool(e.get("closed")) != (not boxes):
        return "CHANGED", None
    now = digest(m, h3cap.png565(out / "ours.png"), boxes, lines, kept[2])
    return ("same" if now == kept[0] else "CHANGED"), now


def drawn(m, base, record, only=None):
    """Every recording (or `only`) drawn by ours alone against drawn.txt (no Wine); with `record`
    the digests written again. Returns the count not the same and the count not drawn."""
    digests = kept_digests()
    failed = broken = 0
    for e in entries(m, only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        kept = digests.get(e["id"])
        try:
            if kept is None:
                raise RuntimeError(f"not recorded: `hill-fort --only {e['id']} --record`")
            verdict, now = drawn_one(m, e, kept, out)
        except (RuntimeError, OSError) as err:
            print(f"hill-fort {e['id']}: not drawn ({m.last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        failed += verdict != "same"
        print(f"hill-fort {e['id']}: {verdict}", flush=True)
        if now is not None:
            digests[e["id"]] = (now, *kept[1:])
    if record and not broken:
        write_digests(digests)
    return failed, broken


def recorded(m, e, out):
    """`e` shown in the original and drawn by ours (`run`): its verdict (`ok`, `CHANGED`, `new`)
    and, the boxes or the after-state the same, its digest's entry."""
    for attempt in (1, 2):
        try:
            cap, top, pointer, kind, after, corner, rows = capture(m, e, out)
            break
        except (TimeoutError, RuntimeError, OSError, struct.error) as err:
            if attempt == 2:
                raise
            print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr, flush=True)
    boxes, lines = ours(m, e, corner, out / "ours.png", kind)
    np.save(out / "cap.npy", cap)
    if e.get("closed"):
        same = not boxes and ours_after(lines) == after
        print(f"{e['id']}: after {after}, ours {lines}", flush=True)
        entry = (digest(m, None, [], lines, None), corner, None, None)
        return ("ok" if same else "CHANGED"), (entry if same else None)
    drawn_png = h3cap.png565(out / "ours.png")
    mine, theirs = m.split_masked(drawn_png, pointer), m.split_masked(cap, pointer)
    inside = np.zeros(cap.shape, dtype=bool)
    for x, y, w, h in boxes:
        inside[y:y + h, x:x + w] = True
    differ = (theirs != mine) & inside
    n = int(differ.sum())
    told = next((line[len("rows "):] for line in lines if line.startswith("rows ")), None)
    same = bool(boxes) and boxes[0][:2] == corner and boxes[-1] == top and rows in (None, told)
    where = ""
    if n:
        ys, xs = np.nonzero(differ)
        where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
    print(f"{e['id']}: {n} differing{where}, top box {top}, rows {rows}"
          f"{'' if same else f' (ours {boxes})'}, {lines}", flush=True)
    wanted = e.get("differing")
    verdict = "new" if wanted is None else "ok" if n == wanted and same else "CHANGED"
    entry = (digest(m, drawn_png, boxes, lines, pointer), corner, pointer and list(pointer), kind)
    return verdict, (entry if same else None)


def run(m, rest):
    """`hill-fort`: every recording of the set (or `--only` one) shown in the original and drawn by
    ours: open, the boxes, the rows' states and the differing pixels inside against the entry's
    `differing`; closed, the hero's army and the treasury after. `--record` writes ours' digests
    (drawn.txt); `--drawn` compares ours alone with them, without Wine."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT
    if "--drawn" in rest:
        return 1 if drawn(m, base, False, only)[0] else 0
    digests = kept_digests()
    failed = 0
    for e in entries(m, only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            verdict, entry = recorded(m, e, out)
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            verdict, entry = f"FAILED ({type(err).__name__}: {err})", None
        failed += verdict != "ok"
        print(f"{e['id']}: {verdict}", flush=True)
        if entry is not None:
            digests[e["id"]] = entry
    if "--record" in rest:
        write_digests(digests)
    return 1 if failed else 0
