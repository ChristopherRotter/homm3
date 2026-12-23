"""The Altar of Sacrifice's window recorded and compared (E24 M6 T6f, `map-client-sub1`;
docs/epics/E24-design-m6.md §6.43 to §6.45; the runbook's "The Altar of Sacrifice"):
`h3map.py altar`, clients/map/altar/set.toml's recordings, each a situation of that folder whose
Red's one hero steps by `step` onto an Altar; then `inputs` (`hover`, `click`, `press`, `rpress`
a spot, `release`, `rrelease`, `key`), the frozen clock stepped after each, and among them the
**shots**: `shot` the pointer parked off the window first, `look` left where it is (the cursor's
square masked). One game shows a whole recording, each shot compared with ours drawn after the
same inputs.

Compared at each: open, the boxes (the window's, then what shows over it: a box, a held popup,
the creature dialog, a level-up) and the pixels inside them; what the window holds (its screen,
total, places, cursor, amounts, selected slot, slider, status line: `h3mem.altar`, while it is
topmost) and the hero as the original's record holds it with the window open (its worn artifacts
and backpack: what lies on the altar is off it); closed, the hero after. A level-up's facts (its
primary skill and offers) are the original's own draw: read from its dialog and given to ours
(`--level-up`), the engine's answers going on with its own."""
import hashlib
import json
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

ALTAR = h3map.CLIENTS / "map/altar"
OUT_ALTAR = h3map.CLIENTS / "out/altar"
ALTAR_VERBS = ("hover", "click", "press", "rpress", "release", "rrelease", "key", "shot", "look")
ALTAR_LONE = ("release", "rrelease", "shot", "look")  # the inputs without a spot or a key
ALTAR_KEYS = {"enter": "Return", "escape": "Escape", "1": "1", "2": "2", "left": "Left",
              "right": "Right"}
ALTAR_KEY_NAMES = {"id", "situation", "step", "inputs", "differing", "why"}
# The spots by name: the window's items (altar_dialog_create 0x55FDD0's ids) and a box's.
ALTAR_ITEMS = {
    "background": 100, "arrow-left": 144, "arrow-right": 145, "held": 191, "held-text": 190,
    "from-backpack": 192, "all": 193, "to-creatures": 194, "picked": 245, "picked-text": 244,
    "given": 247, "given-text": 246, "bar": 248, "max": 249, "all-creatures": 250,
    "to-artifacts": 251, "sacrifice": 256, "done": 257, "box": 30722, "offer-left": 2010,
    "offer-right": 2011, "book-close": 0x7801,
}
# The spots by index: the first item and the step to the next.
ALTAR_INDEXED = {"worn": (102, 2), "backpack": (139, 1), "place": (147, 2),
                 "place-text": (146, 2), "slot": (204, 3), "slot-text": (202, 3),
                 "side": (225, 3), "side-text": (223, 3)}
ALTAR_BAR = 248
ALTAR_CREATURE_SIZE = [298, 311]  # a creature type's dialog's (creature_type_dialog_create)
# The lines both sides give: the window's (while it is topmost), the hero's (always).
WINDOW_FACTS = ("altar", "places", "amounts")
HERO_FACTS = ("artifacts", "bag", "army", "experience")


def altar_entries(only=None):
    """The recordings of clients/map/altar/set.toml (or the one `only`), checked."""
    entries = tomllib.loads((ALTAR / "set.toml").read_text())["window"]
    for e in entries:
        extra = set(e) - ALTAR_KEY_NAMES
        if extra or e["step"] not in h3map.ARMY_STEPS:
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, or no such step")
        for step in e.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb not in ALTAR_VERBS or (verb in ALTAR_LONE) != (step in ALTAR_LONE) or (
                    verb == "key" and arg not in ALTAR_KEYS) or (
                    verb in ALTAR_VERBS[:4] and not altar_spot(arg)):
                raise ValueError(f"{e['id']}: `{step}` is no input")
        if not e["inputs"] or e["inputs"][-1] not in ("shot", "look"):
            raise ValueError(f"{e['id']}: the last input is a shot")
    if only:
        entries = [e for e in entries if e["id"] == only]
        if not entries:
            sys.exit(f"no Altar `{only}` in clients/map/altar/set.toml")
    return entries


def altar_spot(spot):
    """Whether `spot` is one: an item's name, `<part>:<index>`, `bar-left`, `bar-right` or
    `x,y` from the window's corner."""
    part, _, index = spot.partition(":")
    return (spot in ALTAR_ITEMS or spot in ("bar-left", "bar-right")
            or (part in ALTAR_INDEXED and index.isdigit())
            or [v.lstrip("-").isdigit() for v in spot.split(",")] == [True, True])


def altar_point(mem, corner, spot):
    """The screen's point of `spot` in the original's window at `corner`: an item's centre (the
    topmost dialog's), the bar's arrows (8 in from its ends) or `x,y` from the corner."""
    if spot in ALTAR_ITEMS:
        return h3adv.item_centre(mem, ALTAR_ITEMS[spot])
    part, _, index = spot.partition(":")
    if part in ALTAR_INDEXED and index:
        first, step = ALTAR_INDEXED[part]
        return h3adv.item_centre(mem, first + step * int(index))
    if spot in ("bar-left", "bar-right"):
        x, y, width, height = next(i["box"] for i in mem.dialog_items() if i["id"] == ALTAR_BAR)
        return (x + width - 8 if spot == "bar-right" else x + 8), y + height // 2
    x, y = (int(v) for v in spot.split(","))
    return corner[0] + x, corner[1] + y


def altar_facts(mem, index):
    """The original's lines as ours' (`h3-map-view altar`): the window's while it is topmost,
    then the hero's (`HERO_FACTS`)."""
    facts = []
    state = mem.altar()
    if state:
        status = next((i["text"] for i in mem.dialog_items() if i["id"] == 258), None) or ""
        most = "-" if state["most"] is None else state["most"]
        # The slot and the amounts are the creatures' screen's (not written before it shows).
        given = state["screen"] == "creatures"
        selected = state["selected"] if given else "-"
        facts.append(f"altar {state['screen']} total {state['total']} held {state['held']} "
                     f"selected {selected} most {most} status {status}".rstrip())
        facts.append(" ".join(["places"] + [f"{p['place']}:{p['artifact']}"
                                            for p in state["places"]]))
        facts.append(" ".join(["amounts"] + [str(a) for a in state["amounts"] if given]))
    hero = mem.hero(index)
    worn = hero["worn"]
    facts.append(" ".join(["artifacts"] + [f"{p}:{worn[name]}"
                                           for p, name in enumerate(h3mem.ARTIFACT_SLOTS)
                                           if name in worn]))
    facts.append(" ".join(["bag"] + [str(a) for a in hero["backpack"]]))
    facts.append(" ".join(["army"] + [f"{k}:{t}:{c}" for k, (t, c) in enumerate(hero["slots"])
                                      if t >= 0]))
    # The original counts a level before its dialog, the engine at its answer.
    level = "-" if mem.level_up_box() else hero["hero_level"]
    facts.append(f"experience {hero['experience']} level {level}")
    return facts


def altar_level_up(box):
    """A level-up dialog's facts as ours takes them: `<level>:<primary>:<left>,<right>` (the
    primary skill the third picture from the end, the offers `secskill.def`'s frames, -1 none)."""
    return f"{box['level']}:{box['pictures'][-3][1]}:{box['offers'][0]},{box['offers'][1]}"


def altar_picture(mem, boxes, was):
    """The creature's item (201, which its idle ticks step) in the creature type's dialog on top;
    `was`, the one before, while a description is held over that dialog (E24 M6 T9: it is among
    `boxes`), None without one."""
    top = mem.dialog()
    if top and top["box"][2:] == ALTAR_CREATURE_SIZE:  # other dialogs have an item 201 too
        return next(i["at"] for i in mem.dialog_items() if i["id"] == h3map.CREATURE_PICTURE)
    return was if any(box[2:] == ALTAR_CREATURE_SIZE for box in boxes) else None


def altar_creature(mem, picture):
    """The group and frame of a creature type's dialog's creature `picture` (None without one)."""
    if picture is None:
        return None
    return [mem.i32(picture + h3map.CREATURE_GROUP), mem.i32(picture + h3map.CREATURE_FRAME)]


def altar_capture(entry, out):
    """One recording: the situation staged, the pointer parked, Red's hero stepped onto the Altar,
    the clock frozen once its window shows; each input given and the frozen clock stepped after
    it. Returns the window's corner, the level-up dialogs' facts in their order and the shots,
    each `{cap, boxes, pointer, facts, cursor, shown}`: the screen (dumped, `<n>.xwd`), the boxes
    as a stack (one closed dropping those over it), the pointer kept (None parked), the facts, the
    cursor's type and frame, a creature type's dialog's creature's group and frame."""
    game, mem, _, _ = h3map.stage(ALTAR / f"{entry['situation']}.toml", out)
    buttons, shots = [], []
    try:
        player = mem.player(mem.current_player())
        if len(player["heroes"]) != 1:
            raise ValueError(f"{entry['id']}: Red has {len(player['heroes'])} heroes, not one")
        index = player["heroes"][0]
        game.move(*h3map.CREATURE_PARK)
        game.key(h3map.ARMY_STEPS[entry["step"]], 0.5)
        h3adv.wait_for(lambda: (mem.dialog() or {}).get("vtable") == h3mem.ALTAR_VTABLE,
                       lambda: f"{entry['id']}: the Altar ({mem.dialog()})", limit=15.0)
        time.sleep(0.5)
        game.clock("freeze")
        h3map.creature_settle(game)
        corner = mem.dialog()["box"][:2]
        boxes, ups, pointer, picture = [mem.dialog()["box"]], [], None, None

        def shown():
            """The boxes as a stack and a level-up's facts, after an input."""
            top = mem.dialog()
            # Closed: the map's own dialog, the whole screen's.
            if top is None or not boxes or top["box"][2:] == [800, 600]:
                boxes.clear()
            elif top["box"] in boxes:
                del boxes[boxes.index(top["box"]) + 1:]
            else:
                boxes.append(top["box"])
            up = mem.level_up_box()
            facts = altar_level_up(up) if up else None
            if facts and (not ups or ups[-1] != facts):
                ups.append(facts)

        for step in entry["inputs"]:
            verb, _, arg = step.partition(":")
            if verb in ALTAR_LONE[2:]:
                if verb == "shot":
                    game.move(*h3map.CREATURE_PARK)
                    pointer = None
                    h3map.creature_settle(game)
                cap = game.settled()
                game.dump(out / f"{len(shots)}.xwd")
                dumped = h3drive.xwd565((out / f"{len(shots)}.xwd").read_bytes())
                if not np.array_equal(dumped, cap):
                    raise RuntimeError("the screen changed at the frozen clock")
                shots.append({"cap": cap, "boxes": list(boxes), "pointer": pointer,
                              "facts": altar_facts(mem, index), "cursor": mem.cursor()[:2],
                              "shown": altar_creature(mem, picture)})
                continue
            if verb in ALTAR_VERBS[:4]:
                pointer = altar_point(mem, corner, arg)
                game.move(*pointer)
                time.sleep(0.2)
                if verb == "click":
                    h3drive.run("xdotool", "click", "1")
                elif verb in ("press", "rpress"):
                    button = "1" if verb == "press" else "3"
                    h3drive.run("xdotool", "mousedown", button)
                    buttons.append(button)
            elif verb in ALTAR_LONE:
                button = "1" if verb == "release" else "3"
                h3drive.run("xdotool", "mouseup", button)
                buttons.remove(button)
            else:
                game.key(ALTAR_KEYS[arg])
            h3map.creature_settle(game)
            shown()
            picture = altar_picture(mem, boxes, picture)
    finally:
        for button in buttons:
            h3drive.run("xdotool", "mouseup", button)
        game.stop()
    return corner, ups, shots


def altar_shots(entry):
    """Each shot of `entry`: the inputs before it as ours takes them (an earlier `shot`'s park a
    move of the pointer off the window, a `look` nothing), its own park among them."""
    park = "hover:{},{}".format(*h3map.CREATURE_PARK)
    given, shots = [], []
    for step in entry["inputs"]:
        if step == "shot":
            given.append(("park", park))
        elif step != "look":
            given.append(("input", step))
        if step in ("shot", "look"):
            shots.append(list(given))
    return shots


def altar_ours(entry, given, corner, ups, png, shown=None):
    """Ours of `entry` after the inputs `given` (`h3-map-view altar`, from the engine's view) into
    `png`, their points from `corner` (the original's window's), its level-ups' dialogs drawn with
    the original's facts `ups` and a creature type's dialog's creature at the original's `shown`:
    its boxes (none once closed) and its other lines."""
    args = [str(ALTAR / f"{entry['situation']}.toml"), "--step", entry["step"],
            "--out", str(png)]
    for up in ups:
        args += ["--level-up", up]
    if shown:
        args += ["--shown", "{},{}".format(*shown)]
    for kind, step in given:
        verb, _, spot = step.partition(":")
        if kind == "input" and "," in spot:
            x, y = (int(v) for v in spot.split(","))
            step = f"{verb}:{corner[0] + x},{corner[1] + y}"
        args += ["--input", step]
    done = h3map.run(h3map.MAP_VIEW, "altar", *args)
    boxes = [[int(v) for v in line.split()[1:]] for line in done.splitlines()
             if line.startswith("box ")]
    return boxes, [line for line in done.splitlines() if not line.startswith("box ")]


def altar_told(lines, closed=False):
    """The lines of `lines` both sides give, in their order (once `closed` the hero's alone)."""
    words = HERO_FACTS if closed else WINDOW_FACTS + HERO_FACTS
    return [line for line in lines if line.split(" ", 1)[0] in words]


def altar_masked(screen, pointer, lines):
    """`screen` with the cursor's square at the kept `pointer` masked: the default cursor's, or
    the held artifact's (`artifact.def`'s 44 x 44 centred on it), ours drawing none."""
    if pointer is None:
        return screen
    screen = h3map.split_masked(screen, pointer)
    x, y = (v - 24 for v in pointer)
    if any(line.startswith("cursor artifact") for line in lines):
        screen[max(y, 0):y + 48, max(x, 0):x + 48] = 0
    return screen


def altar_digest(screen, boxes, lines, pointer):
    """The digest of a shot of ours: the pixels inside `boxes` (the cursor's square masked) and
    the lines both sides give; once closed the lines alone."""
    h = hashlib.sha256("\n".join(altar_told(lines, not boxes)).encode())
    if boxes:
        h.update(h3map.creature_digest(altar_masked(screen, pointer, lines), boxes).encode())
    return h.hexdigest()[:16]


def altar_pair(text):
    """Two numbers of a shot in drawn.txt, `-` none."""
    return None if text == "-" else [int(v) for v in text.split(",")]


def altar_kept():
    """drawn.txt's recordings by id: `{corner, ups, shots: [(digest, pointer, shown)]}`."""
    path = ALTAR / "drawn.txt"
    if not path.exists():
        return {}
    kept = {}
    for line in path.read_text().splitlines():
        if line and not line.startswith("#"):
            ident, corner, ups, *shots = line.split()
            kept[ident] = {
                "corner": [int(v) for v in corner.split(",")],
                "ups": [] if ups == "-" else ups.split(";"),
                "shots": [(digest, *map(altar_pair, rest))
                          for digest, *rest in (shot.split("@") for shot in shots)]}
    return kept


def write_altar_kept(kept):
    lines = ["# Ours of each Altar's window recorded (h3map.py altar --record): the original's",
             "# window's corner, its level-ups' facts (h3altar.altar_level_up, `-` none), then each",
             "# shot's digest of the pixels inside its boxes (the cursor's square at a kept pointer",
             "# masked) and of the lines both sides give (once closed the hero's alone), and the",
             "# pointer kept (`-`: parked) and the group and frame of a creature type's dialog's",
             "# creature (`-` none).",
             "# `<id> <x>,<y> <level>:<primary>:<left>,<right>[;...]|- <16 digits>@<x>,<y>|-@<g>,<f>|- ...`."]
    for ident, e in sorted(kept.items()):
        shots = ["@".join([digest] + ["{},{}".format(*two) if two else "-" for two in rest])
                 for digest, *rest in e["shots"]]
        lines.append(" ".join([ident, "{},{}".format(*e["corner"]), ";".join(e["ups"]) or "-",
                               *shots]))
    (ALTAR / "drawn.txt").write_text("\n".join(lines) + "\n")


def altar_drawn_one(entry, kept, out):
    """Ours of `entry`'s shots against what drawn.txt keeps: the numbers of those changed, and
    the shots' digests."""
    changed, digests = [], []
    given = altar_shots(entry)
    for n, inputs in enumerate(given):
        digest, pointer, shown = kept["shots"][n] if n < len(kept["shots"]) else (None,) * 3
        boxes, lines = altar_ours(entry, inputs, kept["corner"], kept["ups"], out / f"{n}.png",
                                  shown)
        now = altar_digest(h3cap.png565(out / f"{n}.png"), boxes, lines, pointer)
        digests.append((now, pointer, shown))
        if now != digest:
            changed.append(n)
    if len(given) != len(kept["shots"]):
        changed.append(len(given))
    return changed, digests


def drawn_altar(base, record, only=None):
    """`drawn` over the Altar's recordings (or `only` one): each drawn by ours against drawn.txt;
    with `record` the digests written again. Returns the count not the same and the count not
    drawn."""
    kept = altar_kept()
    failed = broken = 0
    for e in altar_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        if e["id"] not in kept:
            print(f"altar {e['id']}: not recorded (`altar --only {e['id']} --record`)", flush=True)
            failed += 1
            broken += 1
            continue
        try:
            changed, digests = altar_drawn_one(e, kept[e["id"]], out)
        except (RuntimeError, OSError) as err:
            print(f"altar {e['id']}: the viewer failed ({h3map.last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        failed += bool(changed)
        print(f"altar {e['id']}: {f'CHANGED (shots {changed})' if changed else 'same'}",
              flush=True)
        kept[e["id"]]["shots"] = digests
    if record and not broken:
        write_altar_kept(kept)
    return failed, broken


def altar_compared(entry, given, shot, corner, ups, png):
    """One shot of the original against ours after `given`: whether all agrees with no pixel
    inside the boxes differing (`entry`'s `differing`), ours' digest, and what to print."""
    cap, boxes, pointer = shot["cap"], shot["boxes"], shot["pointer"]
    shown = shot.get("shown")
    mine_boxes, lines = altar_ours(entry, given, corner, ups, png, shown)
    ours = h3cap.png565(png)
    inside = np.zeros(cap.shape, dtype=bool)
    for x, y, w, h in boxes:
        inside[y:y + h, x:x + w] = True
    mine, theirs = (altar_masked(s, pointer, lines) for s in (ours, cap))
    differ = (theirs != mine) & inside
    n = int(differ.sum())
    closed = not boxes
    told, facts = altar_told(lines, closed), altar_told(shot["facts"], closed)
    # The cursor's type 4 is the held artifact's (h3map.HELD_CURSOR_TYPE), compared while the
    # window shows.
    kind, frame = shot["cursor"]
    hand = f"cursor artifact {frame}" if kind == h3map.HELD_CURSOR_TYPE else "cursor default"
    where = ""
    if n:
        ys, xs = np.nonzero(differ)
        where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
    text = [f"{n} differing{where}, boxes {boxes}"
            f"{'' if mine_boxes == boxes else f' (ours {mine_boxes})'}"]
    text += [f"    original {a!r}\n        ours {b!r}" for a, b in zip(facts, told) if a != b]
    if len(facts) != len(told):
        text.append(f"    original's lines {facts}\n        ours {told}")
    if not closed and hand not in lines:
        text.append(f"    the original's {hand}, ours {lines[-1]!r}")
    same = (mine_boxes == boxes and facts == told and (closed or hand in lines)
            and n == entry.get("differing", 0))
    digest = altar_digest(ours, mine_boxes, lines, pointer)
    return same, (digest, pointer and list(pointer), shown), "\n".join(text)


def run_altar(rest):
    """`altar`: every recording of clients/map/altar/set.toml (or `--only` one) shown in the
    original and drawn by ours, shot by shot; with `--record` ours' digests written (drawn.txt)
    where every shot agrees; with `--drawn` ours alone against drawn.txt (no Wine)."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT_ALTAR
    if "--drawn" in rest:
        return 1 if drawn_altar(base, "--record" in rest, only)[0] else 0
    kept, failed = altar_kept(), 0
    for e in altar_entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            for attempt in (1, 2):
                try:
                    corner, ups, shots = altar_capture(e, out)
                    break
                except (TimeoutError, RuntimeError, OSError, struct.error) as err:
                    if attempt == 2:
                        raise
                    print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr,
                          flush=True)
            (out / "shots.json").write_text(json.dumps({
                "corner": corner, "ups": ups,
                "shots": [{k: v for k, v in shot.items() if k != "cap"} for shot in shots]}))
            for n, shot in enumerate(shots):
                np.save(out / f"{n}.npy", shot["cap"])
            digests, wrong = [], 0
            for n, (given, shot) in enumerate(zip(altar_shots(e), shots)):
                same, drawn, text = altar_compared(e, given, shot, corner, ups, out / f"{n}.png")
                digests.append(drawn)
                wrong += not same
                if not same or "--verbose" in rest:
                    print(f"{e['id']} shot {n} ({given[-1][1] if given else '-'}): {text}",
                          flush=True)
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            failed += 1
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            continue
        failed += bool(wrong)
        print(f"{e['id']}: {len(shots)} shots, level-ups {ups or '-'}: "
              f"{f'{wrong} CHANGED' if wrong else 'ok'}", flush=True)
        if "--record" in rest and not wrong:
            kept[e["id"]] = {"corner": corner, "ups": ups, "shots": digests}
            write_altar_kept(kept)
    return 1 if failed else 0
