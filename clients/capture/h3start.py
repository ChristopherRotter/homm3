"""A new game's artifact bonus that completes a combination, recorded and compared (E24 M6 T9,
`map-client-sub1`, MCL-STUB-148; docs/epics/E24-design-m6.md §6.48; the runbook's "The start's
combination"): `h3map.py start` and its part of `h3map.py drawn`. Its list and situation are
clients/map/start/ (set.toml, drawn.txt: ours' digests), the captures' folder clients/out/start
(local). `m` is the h3map module that runs it."""

import hashlib
import sys
import tomllib
from pathlib import Path

import numpy as np

import h3adv
import h3cap
import h3drive
import h3mem

START = Path(__file__).resolve().parents[1] / "map/start"
OUT = Path(__file__).resolve().parents[1] / "out/start"
ENTRY_KEYS = {"id", "situation", "held", "answer", "differing", "why"}
ANSWERS = {"yes": "Return", "no": "Escape"}
# The pointer's place over the question's screen (its square masked), and the viewer's seed.
POINTER = (700, 300)
SEED = 1


def entries(only=None):
    """The recordings of clients/map/start/set.toml (or the one `only`), checked."""
    found = tomllib.loads((START / "set.toml").read_text())["start"]
    for e in found:
        extra = set(e) - ENTRY_KEYS
        if extra or e.get("answer", "yes") not in ANSWERS or ("answer" in e) == ("differing" in e):
            raise ValueError(f"{e['id']}: unknown keys {sorted(extra)}, or not one of an answer "
                             "(yes, no) and `differing`")
    if only:
        found = [e for e in found if e["id"] == only]
        if not found:
            sys.exit(f"no start `{only}` in clients/map/start/set.toml")
    return found


def worn(mem, index):
    """The hero `index`'s worn artifacts, as ours' `worn` line writes them."""
    return ",".join(str(a) for a in sorted(mem.hero(index)["worn"].values()))


def capture(m, entry, out):
    """One recording: the situation's map written, a single scenario begun on it with Red's
    bonus Artifact and the others' Gold, the clock frozen at Begin: the original asks over its
    loading screen. Open: the screen (dumped, `start.xwd`), Enter held with `held`, and the
    question's combination; answered: the adventure map waited for, the first hero's worn
    artifacts."""
    out.mkdir(parents=True, exist_ok=True)
    situation = START / f"{entry['situation']}.toml"
    sit = tomllib.loads(situation.read_text())
    m.write_map(situation, sit, out / "map.h3m")
    colours = sorted({h.get("owner", 0) for h in sit["heroes"]})
    starts = [{"colour": h3drive.COLOUR_NAMES[c], "bonus": "gold" if c else "artifact"}
              for c in colours]
    game = h3drive.Game(out / "run")
    game.start(out / "map.h3m")
    held = False
    try:
        game.wait("main_menu", 90)
        game.click(640, 75, 1.0)  # New Game
        game.wait("new_game_menu")
        game.click(640, 75, 1.0)  # Single Scenario
        game.wait("scenario_list")
        h3drive.choose_starts(game, starts)
        game.seed(SEED)
        game.clock("freeze")
        game.click(*h3adv.BEGIN, 0.0)
        mem = h3mem.Mem()

        def asked():
            try:
                return mem.message_box()
            except (OSError, RuntimeError, ValueError):  # the dialog not built whole yet
                return None

        h3adv.wait_for(lambda: asked() is not None, lambda: f"{entry['id']}: the question",
                       limit=60.0)
        whole = asked()["pictures"][0][1]
        if "answer" in entry:
            game.clock("run")
            game.key(ANSWERS[entry["answer"]])
            game.wait("adventure_map", 60)
            return None, whole, worn(mem, mem.player(0)["heroes"][0])
        game.move(*POINTER)
        game.clock("step 100")
        if entry.get("held"):
            h3drive.run("xdotool", "keydown", "Return")
            held = True
            game.clock("step 10")
        cap = game.settled()
        game.dump(out / "start.xwd")
        if not np.array_equal(h3drive.xwd565((out / "start.xwd").read_bytes()), cap):
            raise RuntimeError("the screen changed at the frozen clock")
        return cap, whole, None
    finally:
        if held:
            h3drive.run("xdotool", "keyup", "Return")
        game.stop()


def ours(m, entry, png):
    """Ours of `entry` (`h3-map-view start`) into `png`: its combination and its worn artifacts
    after an answer (None before one)."""
    args = ["start", str(START / f"{entry['situation']}.toml"), "--out", str(png)]
    args += ["--held"] if entry.get("held") else []
    args += ["--answer", entry["answer"]] if "answer" in entry else []
    lines = dict(line.split(" ", 1) for line in m.run(m.MAP_VIEW, *args).splitlines())
    return int(lines["asks"]), lines.get("worn")


def digest(m, png, whole, after):
    """The digest of ours: the screen with the pointer's square masked, or what is worn after."""
    if after is not None:
        return hashlib.sha256(f"{whole} {after}".encode()).hexdigest()[:16]
    screen = m.split_masked(h3cap.png565(png), POINTER)
    return hashlib.sha256(screen.tobytes()).hexdigest()[:16]


def kept_digests():
    """drawn.txt's digests by id."""
    path = START / "drawn.txt"
    if not path.exists():
        return {}
    return dict(line.split() for line in path.read_text().splitlines()
                if line and not line.startswith("#"))


def write_digests(digests):
    lines = ["# Ours of each start recorded (h3map.py start --record): the digest of the screen (the",
             "# pointer's square masked) or, answered, of the combination and what the hero wears.",
             "# `<id> <sha256, 16 digits>`."]
    lines += [f"{ident} {d}" for ident, d in sorted(digests.items())]
    (START / "drawn.txt").write_text("\n".join(lines) + "\n")


def drawn(m, base, record, only=None):
    """Every recording (or `only`) drawn by ours alone against drawn.txt (no Wine); with `record`
    the digests written again. Returns the count not the same and the count not drawn."""
    digests = kept_digests()
    failed = broken = 0
    for e in entries(only):
        out = base / e["id"]
        out.mkdir(parents=True, exist_ok=True)
        try:
            if e["id"] not in digests:
                raise RuntimeError(f"not recorded: `start --only {e['id']} --record`")
            now = digest(m, out / "ours.png", *ours(m, e, out / "ours.png"))
        except (RuntimeError, OSError) as err:
            print(f"start {e['id']}: not drawn ({m.last_lines(err)})", flush=True)
            failed += 1
            broken += 1
            continue
        same = now == digests[e["id"]]
        failed += not same
        print(f"start {e['id']}: {'same' if same else 'CHANGED'}", flush=True)
        digests[e["id"]] = now
    if record and not broken:
        write_digests(digests)
    return failed, broken


def recorded(m, e, out):
    """`e` shown in the original and drawn by ours: whether as listed, and ours' digest."""
    cap, whole, after = capture(m, e, out)
    mine, wears = ours(m, e, out / "ours.png")
    if cap is None:
        print(f"{e['id']}: combination {whole} (ours {mine}), worn {after} (ours {wears})",
              flush=True)
        same = (whole, after) == (mine, wears)
    else:
        differ = m.split_masked(cap, POINTER) != m.split_masked(h3cap.png565(out / "ours.png"),
                                                               POINTER)
        n = int(differ.sum())
        where = ""
        if n:
            ys, xs = np.nonzero(differ)
            where = f" in ({xs.min()}, {ys.min()}) to ({xs.max()}, {ys.max()})"
        print(f"{e['id']}: combination {whole} (ours {mine}), {n} differing{where}", flush=True)
        same = whole == mine and n == e["differing"]
    return same, digest(m, out / "ours.png", mine, wears)


def run(m, rest):
    """`start`: every recording of the set (or `--only` one) shown in the original and drawn by
    ours: the question over the loading screen, its differing pixels against the entry's
    `differing`; answered, what the hero wears once the map shows. `--record` writes ours'
    digests (drawn.txt); `--drawn` compares ours alone with them, without Wine."""
    only = rest[rest.index("--only") + 1] if "--only" in rest else None
    base = Path(rest[rest.index("--out") + 1]) if "--out" in rest else OUT
    if "--drawn" in rest:
        return 1 if drawn(m, base, False, only)[0] else 0
    digests = kept_digests()
    failed = 0
    for e in entries(only):
        try:
            same, now = recorded(m, e, base / e["id"])
        except Exception as err:  # noqa: BLE001 (any failure fails this recording alone)
            print(f"{e['id']}: FAILED ({type(err).__name__}: {err})", flush=True)
            failed += 1
            continue
        failed += not same
        print(f"{e['id']}: {'ok' if same else 'CHANGED'}", flush=True)
        if same:
            digests[e["id"]] = now
    if "--record" in rest:
        write_digests(digests)
    return 1 if failed else 0
