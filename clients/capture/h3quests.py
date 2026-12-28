"""The quest log recorded and compared (E24 L9, `map-client-sub1`; docs/epics/E24-design-last.md
§9.94; the runbook's "The quest log"): `h3map.py quest-log` and its part of `h3map.py drawn`. Its
recordings' list and situations are clients/map/quest-log/ (set.toml, drawn.txt: ours' digests), the
captures' folder clients/out/quest-log (local). `m` is the h3map module that runs it (its helpers:
the stage, the hero screen and the meeting, the digests)."""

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
import h3lod
import h3mem

QUESTS = Path(__file__).resolve().parents[1] / "map/quest-log"
OUT = Path(__file__).resolve().parents[1] / "out/quest-log"
# The dialog (`quest_log_vtable`) and its box; its items by the inputs' names (h3-map-view
# quest-log's): the OK, a row by `row:<i>`.
VTABLE = 0x640648
BOX = [205, 32, 389, 535]
OK, FIRST_ROW = 0x7802, 1
KEYS = {"enter": "Return", "escape": "Escape", "q": "q"}
VERBS = ("hover", "click", "press", "rpress", "release", "rrelease", "key")
# How an entry opens it: the adventure screen's button (item 5) or its key after Red's selected hero
# visited the situation's first quest object by `step` (its box closed: the visit's end enables the
# button), the hero screen's button (item 128), the meeting's first hero's (item 85).
FROM = ("panel", "key", "hero", "meeting")
PANEL_BUTTON, HERO_BUTTON, MEETING_BUTTON = (695, 244), 128, 85
ENTRY_KEYS = {"id", "situation", "from", "step", "inputs", "pointer", "expired", "differing",
              "closed", "why"}
# A quest's deadline (i32, the day's number; -1 none) and variant; a hut's record's seer.
DEADLINE, VARIANT, SEER = 0x3C, 0x38, 0x11


def entries(only=None):
    """The recordings of clients/map/quest-log/set.toml (or the one `only`), checked."""
    found = tomllib.loads((QUESTS / "set.toml").read_text())["log"]
    for e in found:
        extra = set(e) - ENTRY_KEYS
        if extra or e["from"] not in FROM or (e["from"] == "hero") == ("step" in e):
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, or `from` and `step`")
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
            sys.exit(f"no quest log `{only}` in clients/map/quest-log/set.toml")
    return found


def point(mem, spot):
    """The screen's point of an input's `spot` in the original's log: an item's centre by name or
    row, or `x,y` from its corner."""
    if spot == "ok":
        return h3adv.item_centre(mem, OK)
    if spot.startswith("row:"):
        return h3adv.item_centre(mem, FIRST_ROW + int(spot[4:]))
    x, y = (int(v) for v in spot.split(","))
    return BOX[0] + x, BOX[1] + y


def records(mem):
    """The original's quest objects by their anchor: the record's address and class."""
    game = mem.game()
    side = mem.i32(game + h3mem.MAP_SIDE)
    templates, classes = mem.template_bytes(), mem.map_templates()
    found = {}
    for x, y, level, template, _ in mem.map_objects():
        cls = classes[template][1]
        if cls not in (83, 215):
            continue
        at = h3mem.entrance_cell(templates, side, x, y, template)
        tile = mem.u32(game + h3mem.TILES) + h3mem.TILE_SIZE * (
            (level * side + at[1]) * side + at[0])
        if struct.unpack("<i", mem.read(tile + 0x1E, 4))[0] == h3mem.HERO_OBJECT:
            tile = mem.hero_record(mem.u32(tile)) + h3mem.HERO_UNDER_WORD
        vector, size = h3mem.QUEST_VECTORS[0 if cls == 83 else 1]
        found[(x, y)] = (mem.u32(game + vector) + size * mem.u32(tile), cls)
    return found


def write_words(mem, words, expired):
    """The engine's draws written into the original's quests (its own differ): each `(x, y)`'s text
    variant and a hut's seer; with `expired` every quest's deadline the day 0, passed."""
    found = records(mem)
    for (x, y), (variant, seer) in words.items():
        record, cls = found[(x, y)]
        if (cls == 83) != (seer is not None):
            raise RuntimeError(f"the quest object at {(x, y)} of class {cls}, its seer {seer}")
        mem.write_bytes(mem.u32(record) + VARIANT, struct.pack("<i", variant))
        if seer is not None:
            mem.write_bytes(record + SEER, bytes([seer]))
    if expired:
        for record, _ in found.values():
            if quest := mem.u32(record):
                mem.write_bytes(quest + DEADLINE, struct.pack("<i", 0))


def clear():
    """The box's pixels the background leaves clear (`QuestLog.pcx`'s index 0, its torn edge: what
    lies under the log shows there), as a mask of the box."""
    raw = h3lod.entry("QuestLog.pcx")
    _, width, height = struct.unpack_from("<3I", raw, 0)
    if [width, height] != BOX[2:]:
        raise RuntimeError(f"QuestLog.pcx is {width} x {height}")
    return np.frombuffer(raw, np.uint8, width * height, 12).reshape(height, width) == 0


def shown(mem):
    """The topmost dialog's vtable, 0 for none."""
    return (mem.dialog() or {}).get("vtable", 0)


def opened(m, game, mem, entry):
    """The original's log opened as `entry` asks, the clock running; what lies under it (the
    vtable of the screen the close returns to)."""
    player = mem.player(mem.current_player())
    name = mem.hero(player["heroes"][0])["name"]
    way = entry["from"]
    if way == "hero":
        h3adv.open_hero_screen(game, mem, name)
        under, button = shown(mem), HERO_BUTTON
    else:
        h3adv.select(game, mem, name)
        game.move(*m.CREATURE_PARK)
        under = shown(mem)
        game.key(m.ARMY_STEPS[entry["step"]], 0.5)
        h3adv.wait_for(lambda: shown(mem) != under,
                       lambda: f"{entry['id']}: nothing at the step", limit=15.0)
        if way == "meeting":
            if shown(mem) != m.MEETING_VTABLE:
                raise RuntimeError(f"{entry['id']}: not the meeting ({mem.dialog()})")
            under, button = m.MEETING_VTABLE, MEETING_BUTTON
        else:
            # The quest's box, its OK; the visit's end lights the button.
            game.key("Return", 0.5)
            h3adv.wait_for(lambda: shown(mem) == under,
                           lambda: f"{entry['id']}: the quest's box stays", limit=15.0)
            time.sleep(0.5)
            button = None
    if way == "key":
        game.key("q", 0.5)
    else:
        game.click(*(PANEL_BUTTON if button is None else h3adv.item_centre(mem, button)), 0.5)
    h3adv.wait_for(lambda: shown(mem) == VTABLE,
                   lambda: f"{entry['id']}: the quest log ({mem.dialog()})", limit=15.0)
    return under


def capture(m, entry, out, words):
    """One recording: the situation staged (its `visits` the visitors' bits), the engine's `words`
    written, the log opened, the clock frozen, the pointer parked; each input given and the frozen
    clock stepped after it. Returns the screen (dumped, `quest-log.xwd`), its box (None once
    closed) and the pointer kept over it (None when parked)."""
    game, mem, _, _ = m.stage(QUESTS / f"{entry['situation']}.toml", out)
    buttons = []
    try:
        write_words(mem, words, entry.get("expired", False))
        under = opened(m, game, mem, entry)
        time.sleep(0.5)
        game.clock("freeze")
        game.move(*m.CREATURE_PARK)
        m.creature_settle(game)
        pointer = None
        for step in entry.get("inputs", []):
            verb, _, arg = step.partition(":")
            if verb in ("hover", "click", "press", "rpress"):
                pointer = point(mem, arg)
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
        if not buttons and (entry.get("pointer", "park") == "park" or pointer is None):
            game.move(*m.CREATURE_PARK)
            pointer = None
            m.creature_settle(game)
        top = shown(mem)
        if entry.get("closed"):
            if top != under:
                raise RuntimeError(f"{entry['id']}: not closed onto what it lay over ({top:#x})")
        elif top != VTABLE:
            raise RuntimeError(f"{entry['id']}: another dialog on top ({mem.dialog()})")
        cap = game.settled()
        game.dump(out / "quest-log.xwd")
        if not np.array_equal(h3drive.xwd565((out / "quest-log.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
        box = None if entry.get("closed") else mem.dialog()["box"]
    finally:
        for button in buttons:
            h3drive.run("xdotool", "mouseup", button)
        game.stop()
    return cap, box, pointer


def ours(m, entry, png):
    """Ours of `entry` (`h3-map-view quest-log`, from the engine's view) into `png`: its box (none
    once closed) and its lines."""
    args = [str(QUESTS / f"{entry['situation']}.toml"), "--out", str(png)]
    inputs = entry.get("inputs", [])
    for step in inputs:
        args += ["--input", m.recruit_ours_input(step, BOX[:2])]
    held = sum((s.split(":")[0] in ("press", "rpress")) - (s in ("release", "rrelease"))
               for s in inputs)
    if entry.get("pointer", "park") == "park" and not held and not entry.get("closed"):
        args += ["--input", f"hover:{m.CREATURE_PARK[0]},{m.CREATURE_PARK[1]}"]
    lines = m.run(m.MAP_VIEW, "quest-log", *args).splitlines()
    boxes = [[int(v) for v in line.split()[1:]] for line in lines if line.startswith("box ")]
    return boxes, [line for line in lines if not line.startswith("box ")]


def words_of(lines):
    """The engine's draws of ours' `quest <x> <y> <variant> <seer or ->` lines, by anchor."""
    found = {}
    for line in lines:
        if line.startswith("quest "):
            x, y, variant, seer = line.split()[1:]
            found[(int(x), int(y))] = (int(variant), None if seer == "-" else int(seer))
    return found


def digest(m, screen, boxes, lines, pointer):
    """The digest of ours: the pixels inside its box (the cursor's square masked), or its `answer`
    line once closed."""
    if boxes:
        return m.creature_digest(m.split_masked(screen, pointer), boxes)
    text = "\n".join(line for line in lines if line.startswith("answer "))
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def kept_digests():
    """drawn.txt's: `(digest, pointer)` by id."""
    path = QUESTS / "drawn.txt"
    if not path.exists():
        return {}
    lines = [line.split() for line in path.read_text().splitlines()
             if line and not line.startswith("#")]
    return {ident: (d, None if pointer == "-" else [int(v) for v in pointer.split(",")])
            for ident, d, pointer in lines}


def write_digests(digests):
    lines = ["# Ours of each quest log recorded (h3map.py quest-log --record): the digest of the",
             "# pixels inside its box (the cursor's square at a kept pointer masked) or, once closed,",
             "# of its `answer` line; the pointer kept (`-`: parked).",
             "# `<id> <sha256, 16 digits> <x>,<y>|-`."]
    for ident, (d, pointer) in sorted(digests.items()):
        lines.append(f"{ident} {d} {'-' if pointer is None else f'{pointer[0]},{pointer[1]}'}")
    (QUESTS / "drawn.txt").write_text("\n".join(lines) + "\n")


def drawn_one(m, e, kept, out):
    """Ours of entry `e` against its kept digest: `same` or `CHANGED`, and the digest."""
    boxes, lines = ours(m, e, out / "ours.png")
    if bool(e.get("closed")) != (not boxes):
        return "CHANGED", None
    now = digest(m, h3cap.png565(out / "ours.png"), boxes, lines, kept[1])
    return ("same" if now == kept[0] else "CHANGED"), now


def drawn(m, base, record, only=None):
    """Every recording (or `only`) drawn by ours alone against drawn.txt (no Wine); with `record`
    the digests written again. Returns the count not the same and the count not drawn."""
    digests = kept_digests()
    failed = broken = 0
    for e in entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        kept = digests.get(e["id"])
        try:
            if kept is None:
                raise RuntimeError(f"not recorded: `quest-log --only {e['id']} --record`")
            verdict, now = drawn_one(m, e, kept, out)
        except (RuntimeError, OSError) as err:
            print(f"quest-log {e['id']}: not drawn ({m.last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        failed += verdict != "same"
        print(f"quest-log {e['id']}: {verdict}", flush=True)
        if now is not None:
            digests[e["id"]] = (now, kept[1])
    if record and not broken:
        write_digests(digests)
    return failed, broken


def recorded(m, e, out):
    """`e` drawn by ours, then shown in the original with the engine's draws (`run`): its verdict
    (`ok`, `CHANGED`, `new`) and, the box or the close the same, its digest's entry."""
    boxes, lines = ours(m, e, out / "ours.png")
    for attempt in (1, 2):
        try:
            cap, box, pointer = capture(m, e, out, words_of(lines))
            break
        except (TimeoutError, RuntimeError, OSError, struct.error) as err:
            if attempt == 2:
                raise
            print(f"{e['id']}: not shown ({err}); shown again", file=sys.stderr, flush=True)
    np.save(out / "cap.npy", cap)
    told = [line for line in lines if not line.startswith("quest ")]
    if e.get("closed"):
        same = not boxes
        print(f"{e['id']}: closed, ours {told}", flush=True)
        entry = (digest(m, None, [], lines, None), None)
        return ("ok" if same else "CHANGED"), (entry if same else None)
    drawn_png = h3cap.png565(out / "ours.png")
    mine, theirs = m.split_masked(drawn_png, pointer), m.split_masked(cap, pointer)
    x, y, w, h = BOX
    # Where the background is clear and ours drew nothing, the original shows what lies under.
    under = clear() & (mine[y:y + h, x:x + w] == 0)
    differ = (theirs != mine)[y:y + h, x:x + w] & ~under
    n = int(differ.sum())
    same = boxes == [BOX] and list(box) == BOX
    where = ""
    if n:
        ys, xs = np.nonzero(differ)
        where = f" in ({x + xs.min()}, {y + ys.min()}) to ({x + xs.max()}, {y + ys.max()})"
    print(f"{e['id']}: {n} differing{where}, box {box}{'' if same else f' (ours {boxes})'}, {told}",
          flush=True)
    wanted = e.get("differing")
    verdict = "new" if wanted is None else "ok" if n == wanted and same else "CHANGED"
    entry = (digest(m, drawn_png, boxes, lines, pointer), pointer and list(pointer))
    return verdict, (entry if same else None)


def run(m, rest):
    """`quest-log`: every recording of the set (or `--only` one) shown in the original and drawn by
    ours: open, the box and the differing pixels inside against the entry's `differing`; closed,
    back on what it lay over. `--record` writes ours' digests (drawn.txt); `--drawn` compares ours
    alone with them, without Wine."""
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
