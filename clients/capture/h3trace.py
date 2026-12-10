#!/usr/bin/env python3
"""The computer player's trace (E31 T2k, *provisional*; docs/epics/E31-design.md §1, traces T-A
and, since E31 T3g, T-C, since E31 T5h T-B with experiment X1; clients/capture/README.md, "The computer's trace (E31 T2k)"): the
original's computer player Tan plays a trace map's first days under Wine while Red and Blue (hot
seat) only end their turns;
xdd.dll's H3AI hooks (xdd.c section 12) log Tan's turns, which the memory cannot be polled
during; the log is parsed into the same structure `h3 ai trace` prints for the engine, and the two
are compared.

  h3trace.py run [--trace a|b|c] [--map <h3m>] [--engine <jsonl>] [--days <n>] [--out <dir>]
                [--seed <n>] [--no-grail-cost] [--no-ai-bonus] [--noise <jsonl>]
                            the original's run of trace `--trace` (TRACES: a, the default, T-A at
                            Normal for 7 days into target/e31-t2k; c, T-C at Hard for 7 days into
                            target/e31-t3g; b, T-B at Expert for 7 days into target/e31-t5h, the
                            Grail's place checked in memory): the map (default experiments/out/E31-trace-<t>.h3m,
                            compiled from experiments/specs/E31-trace-<t>.toml when missing) in hot
                            seat at the trace's difficulty, the starting bonuses Gold; since E31
                            T3g, where the engine's start record has them, also Tan's treasury,
                            every player's tavern offers with their heroes' armies, experience,
                            primary skills and spell points, the towns' guild slots and the
                            merchants' stock written as the engine's, and before each of Tan's
                            turns its offers again (a hire draws the next on each side); at Red's
                            day 1 the start
                            state read and the setup's draws made the engine's (`--engine`, its
                            start record; default: `h3 ai trace` run now into
                            <target>/engine/trace.jsonl): Tan's heroes' primary skills,
                            spell points (the level seeds stay), the chests' contents; the days
                            played; <dir>/trace.json (default <target>/original/run1);
                            `--seed` (default 1; 0 none) seeds the game's generator before Begin
                            (h3drive's `seed`): two runs of one seed log the same turns;
                            `--no-grail-cost` (a diagnostic) zeroes the Grail building's cost,
                            which only the original's demand counts (diff.md, day 1);
                            `--no-ai-bonus` (a diagnostic, E31 T5h) leaves out the computer's
                            movement bonus above Hard (+75, +50 for ai_type 2: 0x4E4B85's jle
                            made jmp), which the engine does not have yet;
                            `--noise` an engine trace whose noise draws (its searches' `draws`,
                            every day in order) the original's noise returns instead of its own
                            (H3AINOISE, xdd.c section 12; <dir>/noise.txt), each logged forced,
                            then real once they are used up; the start state keeps the 28 bytes
                            at 0x6A8BB8 (superseded_buildings' first row: the Conflux's Grail
                            building's cost as building_cost 0x5C1080 reads it) as seven i32
  h3trace.py parse <ai.log> [--out <trace.json>]
                            the H3AI log alone into the turns' records
  h3trace.py diff <original trace.json> <engine trace.jsonl> [--other <trace.json>]
                            [--out <diff.md>] [--notes <notes.json>]
                            the comparison, a table a day (diff.md, default <target>/diff.md of
                            the run's trace; since E31 T3g with the middle's resources and mean
                            weight, each town's buildings standing and creatures available, each
                            hero's kit and the tavern offers kept or drawn;
                            per search its noise's draw count (`.draws`, the tiles one side alone
                            scored named) and, when the original's draws were all forced, a
                            noise-bound destination compared in full: equal (forced) or different;
                            `--other` a second original run, whose agreement is checked first;
                            `--notes` each different row's class and reading, {row: [class,
                            reading]}, default notes.json beside diff.md; `--diagnostic` a
                            second original run, e.g. `--no-grail-cost`'s, compared after it;
                            since E31 T5h each turn start's Grail target, its refreshes, the
                            digs, the Grail building and X1: the rand seed each
                            player_puzzle_target call left against the reading's)

The traces are original output (ADR-0009): they stay in target/, never in git.
"""

import json
import os
import struct
import subprocess
import sys
from collections import Counter
from pathlib import Path

import h3adv
import h3mem
from h3drive import ROOT, Game

MAP = ROOT / "experiments" / "out" / "E31-trace-a.h3m"
SPEC = ROOT / "experiments" / "specs" / "E31-trace-a.toml"
TARGET = ROOT / "target" / "e31-t2k"
# The traces (E31 design §1): T-A (T2k; seven days with its fights since T4e2) and T-C (T3g, the
# towns: Hard, seven days).
TRACES = {
    "a": {"name": "T-A", "task": "E31 T2k", "map": MAP, "spec": SPEC, "target": TARGET,
          "difficulty": "normal", "days": 7},
    "c": {"name": "T-C", "task": "E31 T3g",
          "map": ROOT / "experiments" / "out" / "E31-trace-c.h3m",
          "spec": ROOT / "experiments" / "specs" / "E31-trace-c.toml",
          "target": ROOT / "target" / "e31-t3g", "difficulty": "hard", "days": 7},
    # E31 T5h: T-A's map at Expert with a Grail (its place checked in memory) and two Obelisks;
    # seven days since the pieces' covered tiles (the engine's Grail building stands on day 6).
    "b": {"name": "T-B", "task": "E31 T5h",
          "map": ROOT / "experiments" / "out" / "E31-trace-b.h3m",
          "spec": ROOT / "experiments" / "specs" / "E31-trace-b.toml",
          "target": ROOT / "target" / "e31-t5h", "difficulty": "expert", "days": 7,
          "grail": [3, 10, 0]},
}
HUMANS = ["Red", "Blue"]
TAN = 2
# xdd.c section 12's table (the quick battle's since E31 T4e2; the Grail's target, its refreshes
# and the dig since E31 T5h)
AI_HOOKS = 15
# superseded_buildings' first row, which building_cost 0x5C1080 reads as the Conflux's Grail
# building's cost (past the last faction's rows of special_building_costs 0x6A82DC).
SUPERSEDED_ROW = 0x6A8BB8
# The hooked calls' sites (xdd.c section 12): ai_hero_turn's first pass (the second's 526194) and
# ai_hero_destination's replan in the walk.
FIRST_PASS, REPLAN = "525F9F", "430359"
# E31 T5h: player_puzzle_target_refresh's calls (xdd.c section 12): a computer's Obelisk visit
# (visit_obelisk_case) and hero_dig's, each colour not out.
REFRESHES = {"4A9930": "obelisk", "40F153": "dig"}
# E31 T5h's diagnostic (`--no-ai-bonus`): hero_max_land_movement 0x4E4990's test of the
# difficulty for a computer owner's +75 (+50 more for ai_type 2, player +0x34), `jle` over both
# made `jmp` (the engine's ADV-MOV-001 has no such bonus yet).
AI_BONUS_JUMP, AI_BONUS_BYTES = 0x4E4B85, (b"\x7E\x21", b"\xEB\x21")


# -- the engine's side ------------------------------------------------------------------------
def engine_trace(map_path, out, days, seed=1, difficulty="normal"):
    """`h3 ai trace`'s lines for the map (run now into `out`) at `difficulty`: a list of records."""
    out.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cargo", "run", "-q", "--release", "-p", "h3-cli", "--", "ai", "trace",
                    "--map", str(map_path), "--days", str(days), "--seed", str(seed),
                    "--difficulty", str(h3mem.DIFFICULTIES.index(difficulty)),
                    "--out", str(out)], cwd=ROOT, check=True)
    return read_lines(out)


def read_lines(path):
    return [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]


# -- the original's state ---------------------------------------------------------------------
def absolute_day(day, week, month):
    return (month - 1) * 28 + (week - 1) * 7 + day


def army_of(hero):
    """A decoded hero's army as `h3 ai trace` prints it: [slot, creature, count] per stack."""
    return [[slot, t, c] for slot, (t, c) in enumerate(hero["slots"]) if t >= 0 and c > 0]


def plan_of(hero):
    """A decoded hero's kept plan (+0x35 to +0x43) as `h3 ai trace` prints it; None for none."""
    x, y, z = hero["destination"]
    if x < 0:
        return None
    return {"destination": [x, y, z], "beyond": hero["beyond"], "must_go": bool(hero["must_go"])}


def hero_point(hero):
    """A decoded hero at a point of the turn, as `h3 ai trace`'s `hero_json`."""
    return {"hero": hero["index"], "at": hero["tile"], "points": hero["points"],
            "plan": plan_of(hero), "army": army_of(hero), "experience": hero["experience"]}


def resources_of(player):
    return [player["resources"][r] for r in h3mem.RESOURCES]


def read_state(mem):
    """The state at a human's turn: the date, the players' resources, every hero on the map
    (decoded), Tan's towns and every map object with its word, class and owner."""
    date = mem.date()
    heroes = [mem.hero(i) for i in range(h3mem.HERO_COUNT)]
    owners = {tuple(m["entrance"]): m["owner"] for m in mem.mines()}
    objects = []
    for o in mem.objects():
        x, y, z = o["anchor"]
        at = mem.object_at(x, y, z)
        objects.append({"anchor": o["anchor"], "picture": o["picture"], "class": o["class"],
                        "subclass": o["subclass"], "entrance": at["tile"],
                        "word": at["word"], "now": at["class"],
                        "owner": owners.get(tuple(at["tile"]))})
    return {
        "date": date,
        "resources": {c: resources_of(mem.player(c)) for c in range(3)},
        "heroes": [hero_point(h) | {"primary": h["primary"], "mana": h["spell_points"],
                                    "level": h["hero_level"], "seed": h["seed"],
                                    "skills": [[h3mem.SKILLS.index(n), v]
                                               for n, v in h["skill_order"]],
                                    "max_points": h["day_points"], "owner": h["owner"],
                                    # E31 T3g: the kit (spells, worn by position, backpack)
                                    "spells": h["spells"], "worn": h["positions"],
                                    "backpack": h["backpack"]}
                   for h in heroes if h["owner"] >= 0],
        "towns": [t for t in mem.towns() if t["owner"] == TAN],
        "objects": objects,
        "offers": mem.player(TAN)["offers"],
    }


def buildings_now(mem, town):
    """What `town_buildable_now` 0x5C0F20 reads for a town (E31 T2k, the demand's buildings): per
    building 0 to 43 of its faction its requirement mask (u64, 0x697798 + 8 x (faction x 44 +
    building), filled at the game's start), its bit (0x66CD98 + 8 x building) and its cost
    (`building_cost` 0x5C1080: 0x6A80F8 + 28 x building below 17, 0x6A82DC + 28 x (9 x faction +
    building - 17) below 30, else 0x6A9818 + 28 x (14 x faction + building - 30)); the town's
    every-built (+0x158), buildable (+0x160) and boat spot (+0x8)."""
    record = mem.read(town["at"], h3mem.TOWN_SIZE)
    faction = town["faction"]
    out = {"every_built": struct.unpack_from("<Q", record, 0x158)[0],
           "buildable": struct.unpack_from("<Q", record, 0x160)[0], "spot": record[8],
           "buildings": []}
    for b in range(44):
        requires = struct.unpack("<Q", mem.read(0x697798 + 8 * (faction * 44 + b), 8))[0]
        bit = struct.unpack("<Q", mem.read(0x66CD98 + 8 * b, 8))[0]
        if b < 17:
            at = 0x6A80F8 + 28 * b
        elif b < 30:
            at = 0x6A82DC + 28 * (9 * faction + b - 17)
        else:
            at = 0x6A9818 + 28 * (14 * faction + b - 30)
        out["buildings"].append({"building": b, "requires": requires, "bit": bit,
                                 "cost": list(struct.unpack("<7i", mem.read(at, 28)))})
    return out


def chest_word(word, chest):
    """A Treasure Chest's word holding the engine's draw `chest` (its gold in 500s at bits 11-14,
    or its artifact at bits 0-9 with bit 10; clients/capture/README.md, "Rewards on the map")."""
    if chest.get("artifact") is not None:
        return (word & ~0x7FF) | (1 << h3mem.CHEST_ARTIFACT_BIT) | chest["artifact"]
    gold = chest["gold"] // 500
    word &= ~(1 << h3mem.CHEST_ARTIFACT_BIT)
    return (word & ~(0xF << 11)) | (gold & 0xF) << 11


def sync(mem, engine_start):
    """Makes the original's setup draws the engine's: Tan's heroes' primary skills (drawn by their
    levels at load from the level seed, GAM-SET-002) and spell points (full at the setup, 10 x
    knowledge), the chests' words (ADV-PIK-005). The level seeds stay (the engine does not show
    its; no level-up comes in the trace's days). Returns the notes: what was written, and what
    differs and was not (each a line)."""
    notes = []
    # E31 T5h: Tan's kind (player +0x34, GAM-SET-005: new_game_heroes 0x4C0214's draw, 0 to 2)
    # and the day's points it gives Tan's heroes (ADV-MOV-014: +75 above Hard, +50 more for kind
    # 2, hero_max_land_movement 0x4E4990), both drawn or computed before the first turn: the
    # engine's written, the points left and the day's maximum (+0x4D, +0x49) with it.
    kind = next((p.get("kind") for p in engine_start["players"] if p["colour"] == TAN), None)
    if kind is not None:
        address = mem.game() + h3mem.PLAYERS + h3mem.PLAYER_SIZE * TAN + h3mem.PLAYER_KIND
        ours = mem.i32(address)
        if ours != kind:
            mem.write_u32(address, kind)
            notes.append(f"Tan: kind {ours} written {kind}")
    for theirs in engine_start["heroes"]:
        if theirs is None or theirs["owner"] != TAN:
            continue
        if kind is not None:
            record = mem.hero_record(theirs["hero"])
            for offset, value, what in ((h3mem.HERO_POINTS, theirs["points"], "points"),
                                        (h3mem.HERO_DAY_POINTS, theirs["max_points"],
                                         "day's points")):
                ours_value = mem.i32(record + offset)
                if ours_value != value:
                    mem.write_u32(record + offset, value)
                    notes.append(f"hero {theirs['hero']}: {what} {ours_value} written {value} "
                                 "(Tan's kind)")
        index = theirs["hero"]
        ours = mem.hero(index)
        record = mem.hero_record(index)
        if ours["owner"] != TAN:
            notes.append(f"hero {index}: not Tan's in the original ({ours['owner']})")
            continue
        if ours["primary"] != theirs["primary"]:
            mem.write_bytes(record + h3mem.PRIMARY, struct.pack("<4b", *theirs["primary"]))
            notes.append(f"hero {index}: primary {ours['primary']} written {theirs['primary']}")
        if ours["spell_points"] != theirs["mana"]:
            mem.write_mana(index, theirs["mana"])
            notes.append(f"hero {index}: spell points {ours['spell_points']} written "
                         f"{theirs['mana']}")
        skills = [[h3mem.SKILLS.index(n), v] for n, v in ours["skill_order"]]
        for what, a, b in (("tile", ours["tile"], theirs["at"]),
                           ("points", ours["points"], theirs["points"]),
                           ("day's points", ours["day_points"], theirs["max_points"]),
                           ("experience", ours["experience"], theirs["experience"]),
                           ("level", ours["hero_level"], theirs["level"]),
                           ("skills", skills, theirs["skills"]),
                           ("army", army_of(ours), theirs["army"])):
            if a != b:
                notes.append(f"hero {index}: {what} {a} in the original, {b} in the engine "
                             "(not written)")
    notes += sync_towns(mem, engine_start)
    for chest in engine_start["chests"]:
        x, y, z = chest["anchor"]
        at = mem.object_at(x, y, z)
        word = chest_word(at["word"], chest)
        if word != at["word"]:
            tile = at["tile"]
            game = mem.game()
            side = mem.i32(game + h3mem.MAP_SIDE)
            address = mem.u32(game + h3mem.TILES) + h3mem.TILE_SIZE * (
                (tile[2] * side + tile[1]) * side + tile[0])
            mem.write_u32(address, word)
            notes.append(f"chest {chest['anchor']}: word {at['word']:#x} written {word:#x} "
                         f"({chest})")
    return notes


def sync_towns(mem, engine_start):
    """E31 T3g (trace T-C): the towns' setup draws made the engine's, where its start record has
    them: Tan's treasury (the engine starts every player on the human row, GAM-RES-002; the
    original a computer on its own), each player's tavern offers with their heroes' records
    (`sync_offers`), each town's mage guild slots (drawn at the new game; the map's town order on
    both sides) and the Artifact Merchants' stock (game +0x1F664). Returns the notes."""
    notes = []
    players = {p["colour"]: p for p in engine_start.get("players", [])}
    if "taverns" not in engine_start:
        return notes
    theirs = players.get(TAN, {}).get("resources")
    ours = resources_of(mem.player(TAN))
    if theirs and ours != theirs:
        address = mem.game() + h3mem.PLAYERS + h3mem.PLAYER_SIZE * TAN + 0x9C
        mem.write_bytes(address, struct.pack("<7i", *theirs))
        notes.append(f"Tan's treasury {ours} written {theirs}")
    for tavern in engine_start["taverns"]:
        notes += sync_offers(mem, tavern["colour"], tavern["offers"])
    towns = mem.towns()
    for index, levels in enumerate(engine_start.get("guilds", [])):
        if index >= len(towns):
            notes.append(f"town {index}: none in the original")
            continue
        town = towns[index]
        mine = town["guild_slots"]
        if mine != levels:
            for level, slots in enumerate(levels):
                mem.write_bytes(town["at"] + h3mem.TOWN_GUILD_SPELLS + 24 * level,
                                struct.pack("<6i", *slots))
            notes.append(f"town {index}: guild slots {mine} written {levels}")
    stock = engine_start.get("stock")
    if stock is not None and mem.stock() != stock:
        notes.append(f"the merchants' stock {mem.stock()} written {stock}")
        mem.write_bytes(mem.game() + h3mem.STOCK, struct.pack("<7i", *stock))
    return notes


def sync_offers(mem, colour, offers):
    """A player's two tavern offers (player +0x28, +0x2C) made the engine's `offers` (its trace's
    records: each the type, experience, primary skills, spell points and army, or None), the pool
    kept (game +0x4DF18: a type no longer offered free again, an offered one reserved, 0x40), each
    offered hero's record written: its army (the seven slots), experience, primary skills and
    spell points; its skills and spells (the type's) only compared. Returns the notes."""
    notes = []
    player = mem.player(colour)
    pool = mem.pool()
    record = mem.game() + h3mem.PLAYERS + h3mem.PLAYER_SIZE * colour + h3mem.PLAYER_OFFERS
    for slot, offer in enumerate(offers):
        mine = player["offers"][slot]
        ty = -1 if offer is None else offer["hero"]
        if mine != ty:
            if mine >= 0 and pool[mine] == h3mem.POOL_RESERVED and mine not in [
                    o and o["hero"] for o in offers]:
                mem.write_pool_state(mine, -1)
            if ty >= 0:
                mem.write_pool_state(ty, h3mem.POOL_RESERVED)
            mem.write_bytes(record + 4 * slot, struct.pack("<i", ty))
            notes.append(f"colour {colour} slot {slot}: offer {mine} written {ty}")
        if offer is None or "army" not in offer:
            continue
        hero = mem.hero(ty)
        at = mem.hero_record(ty)
        types, counts = [-1] * 7, [0] * 7
        for s, creature, count in offer["army"]:
            types[s], counts[s] = creature, count
        if hero["slots"] != [[t, c] for t, c in zip(types, counts)]:
            mem.write_bytes(at + h3mem.ARMY, struct.pack("<7i", *types))
            mem.write_bytes(at + h3mem.ARMY + 28, struct.pack("<7i", *counts))
            notes.append(f"hero {ty}: army {hero['army']} written {offer['army']}")
        if "experience" not in offer:
            continue
        if hero["experience"] != offer["experience"]:
            mem.write_experience(ty, offer["experience"])
            notes.append(f"hero {ty}: experience {hero['experience']} written "
                         f"{offer['experience']}")
        if hero["primary"] != offer["primary"]:
            mem.write_bytes(at + h3mem.PRIMARY, struct.pack("<4b", *offer["primary"]))
            notes.append(f"hero {ty}: primary {hero['primary']} written {offer['primary']}")
        if hero["spell_points"] != offer["mana"]:
            mem.write_mana(ty, offer["mana"])
            notes.append(f"hero {ty}: spell points {hero['spell_points']} written "
                         f"{offer['mana']}")
        skills = sorted([h3mem.SKILLS.index(n), v] for n, v in hero["skill_order"])
        for what, a, b in (("level", hero["hero_level"], offer["level"]),
                           ("skills", skills, sorted(offer["skills"])),
                           ("spells", hero["spells"], sorted(offer["spells"]))):
            if a != b:
                notes.append(f"hero {ty}: {what} {a} in the original, {b} in the engine "
                             "(not written)")
    return notes


# -- the run ----------------------------------------------------------------------------------
def grail_cost_address(faction):
    """The Grail building's (26) cost in `building_cost` 0x5C1080's faction table."""
    return 0x6A82DC + 28 * (9 * faction + 26 - 17)


def noise_values(engine):
    """The engine trace's noise draws (its searches' `draws`), every computer turn in order."""
    return [d[3] for line in read_lines(engine) if line.get("kind") == "turn"
            for e in line["events"] if e["event"] == "search" for d in e.get("draws", [])]


def run(map_path=None, engine=None, days=None, out=None, seed=1, no_grail_cost=False,
        noise=None, trace="a", no_ai_bonus=False):
    settings = TRACES[trace]
    difficulty = settings["difficulty"]
    days = days or settings["days"]
    out = Path(out or settings["target"] / "original" / "run1")
    out.mkdir(parents=True, exist_ok=True)
    map_path = Path(map_path or settings["map"])
    if not map_path.exists():
        map_path.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["cargo", "run", "-q", "--release", "-p", "h3-experiment", "--",
                        str(settings["spec"]), "--install", str(ROOT / "original-data" / "install"),
                        "--map", str(map_path), "--template",
                        str(settings["target"] / "template.md")], cwd=ROOT, check=True)
    lines = (read_lines(engine) if engine
             else engine_trace(map_path, settings["target"] / "engine" / "trace.jsonl", days,
                               difficulty=difficulty))
    engine_start = lines[0]
    engine_turns = [line for line in lines if line.get("kind") == "turn"]
    game = Game(out)
    os.environ["H3AI"] = "1"
    forced = None
    if noise:
        values = noise_values(noise)
        queue = (out / "noise.txt").resolve()
        queue.write_text("".join(f"{v}\n" for v in values))
        os.environ["H3AINOISE"] = "Z:" + str(queue).replace("/", "\\")
        forced = {"engine": str(noise), "values": len(values)}
    try:
        game.start(map_path)
        h3adv.to_hot_seat(game, HUMANS, difficulty, gold=3, seed=seed)
        mem = h3mem.Mem()
        if mem.difficulty() != difficulty:
            raise RuntimeError(f"the game's difficulty is {mem.difficulty()}, not {difficulty}")
        hooked = game.ack(need=True)[18]
        if hooked != AI_HOOKS:
            raise RuntimeError(f"xdd.dll placed {hooked} of the {AI_HOOKS} computer hooks "
                               "(H3AI, xdd.c section 12): a stale xdd.dll? run setup.sh")
        grail = mem.grail()
        if "grail" in settings and (grail["tile"], grail["exists"]) != (settings["grail"], 1):
            # E31 T5h (T-B): the map's Grail, radius 0, must lie where the engine's does.
            raise RuntimeError(f"the Grail is {grail} in memory, not at {settings['grail']}")
        before = read_state(mem)
        before["grail"] = grail
        before["buildings_now"] = [buildings_now(mem, t) for t in before["towns"]]
        before["superseded_row"] = list(struct.unpack("<7i", mem.read(SUPERSEDED_ROW, 28)))
        notes = sync(mem, engine_start)
        if no_grail_cost:
            # A diagnostic (E31 T2k's diff): the Grail building's cost, which the original's
            # demand counts (town_buildable_now 0x5C0F20 holds building 26) and the engine's
            # does not, zeroed in each Tan town's faction table, so that the comparison goes on
            # past that difference.
            for town in before["towns"]:
                mem.write_bytes(grail_cost_address(town["faction"]), bytes(28))
                notes.append(f"diagnostic: the Grail building's cost of faction "
                             f"{town['faction']} zeroed")
        if no_ai_bonus:
            # A diagnostic (E31 T5h, trace T-B at Expert): the computer's movement bonus left
            # out, so that the comparison goes past it; Tan's turn start sets its heroes' points
            # again (0x4C6FE0).
            if mem.read(AI_BONUS_JUMP, 2) != AI_BONUS_BYTES[0]:
                raise RuntimeError(f"0x{AI_BONUS_JUMP:X} holds {mem.read(AI_BONUS_JUMP, 2).hex()}, "
                                   "not hero_max_land_movement's jle")
            mem.write_bytes(AI_BONUS_JUMP, AI_BONUS_BYTES[1])
            notes.append(f"diagnostic: the computer's movement bonus left out (0x{AI_BONUS_JUMP:X} "
                         "jle made jmp)")
        states = [read_state(mem)]
        for day in range(days):
            h3adv.end_turn(game, mem)  # Red
            h3adv.end_turn(game, mem)  # Blue, then Tan plays
            states.append(read_state(mem))
            # E31 T3g: a hire draws the next offer on each side; the engine's written again
            # before Tan's next turn (its offers at this turn's end).
            if day + 1 < days and day < len(engine_turns) and "offers" in engine_turns[day]["end"]:
                again = sync_offers(mem, TAN, engine_turns[day]["end"]["offers"])
                notes += [f"before day {day + 2}: {n}" for n in again]
                states[-1]["offers"] = mem.player(TAN)["offers"]
        log = game.clock_dir / "ai.log"
        turns = parse(log.read_text())
    finally:
        game.stop()
        os.environ.pop("H3AI", None)
        os.environ.pop("H3AINOISE", None)
    attach_objects(turns, states)
    trace = {"map": str(map_path), "trace": trace, "seed": seed, "before_sync": before,
             "sync": notes, "states": states, "turns": turns, "noise": forced}
    (out / "trace.json").write_text(json.dumps(trace, indent=1))
    (out / "ai.log").write_text(log.read_text())
    print(f"{out / 'trace.json'}: {len(turns)} turns of Tan; the sync: "
          + ("; ".join(notes) or "nothing to write")
          + f"; 0x{SUPERSEDED_ROW:X}: {before['superseded_row']}; draws "
          + ", ".join(f"day {t['day']}: {draw_counts(t)}" for t in turns))
    return trace


def attach_objects(turns, states):
    """Each turn's objects before (the human's read before it) and after (the next one's); since
    E31 T3g Tan's heroes' kits after it (the next read: a new day changes no spell or artifact)
    and Tan's tavern offers before and after it."""
    for t, turn in enumerate(turns):
        if t + 1 < len(states):
            turn["end"]["objects"] = objects_now(states[t + 1])
            turn["objects_before"] = objects_now(states[t])
            if "offers" in states[t + 1]:
                turn["end"]["kits"] = [{"hero": h["hero"], "spells": h["spells"],
                                        "worn": h["worn"], "backpack": h["backpack"]}
                                       for h in states[t + 1]["heroes"] if h["owner"] == TAN]
                turn["offers_before"] = states[t]["offers"]


# The classes a visit takes off the map (the piles 79, the Treasure Chest 101; since E31 T4e2 a
# monster 54 beaten): another object leaves its class on its entrance tile, unless a hero stands
# there (class 34).
TAKEN_CLASSES = (54, 79, 101)


def objects_now(state):
    """The map's objects as `h3 ai trace` prints their state: removed (the class on the
    entrance tile no longer the object's) and the owner (mines)."""
    return [{"anchor": o["anchor"], "picture": o["picture"],
             "removed": o["class"] in TAKEN_CLASSES and o["now"] != o["class"],
             "owner": o["owner"] if o["owner"] is not None and o["owner"] >= 0 else None}
            for o in state["objects"]]


# -- the log ----------------------------------------------------------------------------------
def unhex(text):
    return bytes.fromhex(text)


def army_slots(raw):
    """An army as the game keeps it (seven creature ids, then seven counts, i32 each: 56 bytes)
    summed by creature, ascending: [[creature, count]] (E31 T4e2: a fight's guards, as `h3 ai
    trace` prints them)."""
    values = struct.unpack("<14i", raw[:56])
    total = Counter()
    for t, c in zip(values[:7], values[7:]):
        if t >= 0 and c > 0:
            total[t] += c
    return [[t, total[t]] for t in sorted(total)]


def candidate_of(raw):
    """An `ai_candidate` (0x10 bytes, structs.toml): the tile (None for a column of -1), value,
    cost, near, must-go."""
    packed, value, cost = struct.unpack_from("<Iii", raw, 0)
    x, y, z = h3mem.unpack(packed)
    return {"chosen": None if x < 0 else [x, y, z], "value": value, "cost": cost,
            "near": bool(raw[0xC]), "must_go": bool(raw[0xD])}


def plan_bytes(raw):
    """The hero's +0x35 to +0x43 (15 bytes) as a kept plan."""
    x, y = struct.unpack_from("<ii", raw, 0)
    z = struct.unpack_from("<h", raw, 8)[0]
    if x < 0:
        return None
    return {"destination": [x, y, z], "beyond": struct.unpack_from("<H", raw, 0xC)[0],
            "must_go": bool(raw[0xE])}


def target_of(packed):
    """A player's +0x39 (the computer's Grail target, packed): [x, y, level], None for none
    (column 0x3FF)."""
    x, y, z = h3mem.unpack(packed)
    return None if x < 0 else [x, y, z]


def puzzle_fields(parts):
    """A `puzzle` or `refresh` line's fields (xdd.c section 12, E31 T5h): the colour, the rand
    seed before and after the call, set_random_seed's global, the target, the Obelisks the
    colour visited and the map's, the player's +0x38, the Grail's place and present byte."""
    colour, before, after, seed_set = (int(v) for v in parts[2:6])
    visited, obelisks, bonus = (int(v) for v in parts[7:10])
    x, y, level, _, present = struct.unpack("<2h3B", unhex(parts[10]))
    return {"colour": colour, "site": parts[1], "seed_before": before, "seed_after": after,
            "seed_set": seed_set, "target": target_of(int(parts[6], 16)), "visited": visited,
            "obelisks": obelisks, "bonus": bonus, "grail": [x, y, level], "present": present}


def parse(text):
    """The H3AI log (xdd.c section 12) into the turns' records, in `h3 ai trace`'s structure:
    per computer turn its day, the start's records, the events (each hero's turn, its searches
    and walks, the town visits, the middle) and the end state; since E31 T5h the start's Grail
    target, its refreshes (`grail` events) and the digs, and experiment X1's seeds (`x1`: the
    turn start's call, then the turn's refreshes)."""
    turns, turn, walks, player, draws, battles = [], None, {}, None, [], {}
    digs = {}
    for line in text.splitlines():
        parts = line.split()
        if not parts:
            continue
        event, site = parts[0], parts[1]
        if event == "turn":
            colour, day, week, month = map(int, parts[2:6])
            player = h3mem.decode_player(unhex(parts[6]), colour)
            turn = {"kind": "turn", "day": absolute_day(day, week, month), "player": colour,
                    "start": {"resources": resources_of(player)}, "events": [],
                    "end": {"heroes": [], "towns": []}}
            turns.append(turn)
        elif turn is None:
            continue
        elif event in ("puzzle", "refresh"):
            # E31 T5h: the Grail target after player_puzzle_target (the turn start) or its
            # refresh; a refresh after a dig is logged for every colour not out: the turn's own.
            fields = puzzle_fields(parts)
            if fields["colour"] != turn["player"]:
                continue
            grail = {"target": fields["target"], "visited": fields["visited"]}
            if event == "puzzle":
                turn["start"]["grail"] = grail
            else:
                turn["events"].append({"event": "grail", "after": REFRESHES.get(site, site),
                                       **grail})
            turn.setdefault("x1", []).append({"event": event, **fields})
        elif event in ("dig", "dig-end"):
            # E31 T5h: ai_hero_walk's hero_dig: the hero, the tile, whether the Grail was
            # taken (present before, not after).
            index = int(parts[2])
            if event == "dig":
                digs[index] = [int(v) for v in parts[3:6]]
                continue
            turn["events"].append({"event": "dig", "hero": index, "at": digs.pop(index, None),
                                   "found": parts[4] == "1" and parts[5] == "0",
                                   "result": int(parts[3])})
        elif event == "start":
            record = h3mem.decode_ai_record(unhex(parts[3]))
            turn["start"].update({k: record[k] for k in ("eyes", "reserve", "means", "demand",
                                                         "weight_bits")})
        elif event in ("hero", "hero-end"):
            hero = h3mem.decode_hero(unhex(parts[3]), int(parts[2]))
            if event == "hero":
                turn["events"].append({"event": "hero",
                                       "pass": 1 if site == FIRST_PASS else 2,
                                       "hero": hero_point(hero),
                                       "ai_experience": hero["ai_experience"]})
                turn["start"].setdefault("experience", [])
                # A hero hired in the middle first plays in the second pass, its weight not one
                # of the turn start's (E31 T3g).
                if site == FIRST_PASS and not any(
                        h == hero["index"] for h, _ in turn["start"]["experience"]):
                    turn["start"]["experience"].append([hero["index"], hero["ai_experience"]])
        elif event in ("middle", "middle-end"):
            middle = h3mem.decode_player(unhex(parts[3]), int(parts[2]))
            if event == "middle":
                # The player's +0x160 at the middle's start: the start's, or the last payment's
                # with trades (CPU-TRD-005; E31 T3g), compared with the engine's middle event.
                turn["start"].update({"artifacts": middle["artifacts"],
                                      "player_weight_bits": middle["weight_bits"]})
                turn["events"].append({"event": "middle", "resources": resources_of(middle),
                                       "mean": middle["mean"]})
            else:
                turn["middle_after"] = resources_of(middle)
        elif event == "town":
            turn["events"].append({"event": "town", "hero": int(parts[2]),
                                   "town": int(parts[3])})
        elif event == "noise":
            # A draw of the noise (before its search's end): [x, y, level, value] as the
            # engine's `draws`, and whether it was forced.
            draws.append(([*h3mem.unpack(int(parts[4], 16)), int(parts[2])],
                          parts[3] == "forced"))
        elif event == "search-end":
            hero, budget, rate, score = map(int, parts[2:6])
            found = candidate_of(unhex(parts[6]))
            turn["events"].append({"event": "search", "hero": hero, "replan": site == REPLAN,
                                   "budget": budget, "rate": rate, "score": score, **found,
                                   "plan": plan_bytes(unhex(parts[7])),
                                   "draws": [d for d, _ in draws],
                                   "forced": sum(f for _, f in draws)})
            draws = []
        elif event in ("walk", "walk-end"):
            index = int(parts[2])
            hero = h3mem.decode_hero(unhex(parts[3]), index)
            owner = h3mem.decode_player(unhex(parts[4]), hero["owner"])
            if event == "walk":
                walks[index] = (hero, owner)
                continue
            before, was = walks.pop(index, (hero, owner))
            turn["events"].append({
                "event": "walk", "hero": index, "from": before["tile"], "to": hero["tile"],
                "points_before": before["points"], "points_after": hero["points"],
                "resources_before": resources_of(was), "resources_after": resources_of(owner),
                "experience_before": before["experience"],
                "experience_after": hero["experience"], "army_before": army_of(before),
                "army_after": army_of(hero), "plan_after": plan_of(hero),
                "morale_after": hero["morale_bonus"], "luck_after": hero["luck_bonus"]})
        elif event in ("battle", "battle-end"):
            # E31 T4e2: a battle without a human side (ai_quick_battle): the attacker and the
            # defending army before, the result and both after; one fight event at its end.
            index = int(parts[2])
            if event == "battle":
                hero = h3mem.decode_hero(unhex(parts[4]), index)
                battles[index] = (hero, army_slots(unhex(parts[5])) if len(parts) > 5 else [])
                continue
            hero = h3mem.decode_hero(unhex(parts[4]), index)
            before, guards = battles.pop(index, (hero, []))
            turn["events"].append({
                "event": "fight", "hero": index, "at": None, "guards": guards,
                "won": parts[3] == "1", "army_before": army_of(before),
                "army_after": army_of(hero), "experience_before": before["experience"],
                "experience_after": hero["experience"],
                "guards_after": army_slots(unhex(parts[5])) if len(parts) > 5 else []})
        elif event == "hero-final":
            turn["end"]["heroes"].append(hero_point(h3mem.decode_hero(unhex(parts[3]),
                                                                      int(parts[2]))))
        elif event == "town-final":
            town = h3mem.town_fields(int(parts[2]), 0, unhex(parts[3]))
            turn["end"]["towns"].append({
                "index": town["index"],
                "anchor": None, "place": town["place"], "garrison_hero": town["garrison_hero"],
                "visitor": town["visiting_hero"],
                "garrison": [[t, c] for t, c in town["army"] if t >= 0 and c > 0],
                "built": town["built"], "recruits": town["recruits"]})
        elif event == "turn-end":
            player = h3mem.decode_player(unhex(parts[4]), int(parts[2]))
            record = h3mem.decode_ai_record(unhex(parts[5]))
            turn["end"]["resources"] = resources_of(player)
            turn["end"]["ai"] = {k: record[k] for k in ("means", "demand", "weight_bits")}
            # E31 T3g: the towns in their records' order (the map's, the engine's TownId order;
            # the player's list +0x40 has its own), the tavern offers (+0x28, +0x2C) at the turn's
            # end (a read at the next human turn comes after a new week's draws).
            turn["end"]["towns"].sort(key=lambda t: t["index"])
            turn["end"]["offers"] = list(struct.unpack_from("<2i", unhex(parts[4]),
                                                            h3mem.PLAYER_OFFERS))
            if draws:  # never: a draw is a search's
                turn["stray_draws"] = [d for d, _ in draws]
            turn, draws = None, []
    return turns


def draw_counts(turn):
    """A turn's noise draws: how many, and of the original's how many forced (or real)."""
    searches = [e for e in turn["events"] if e["event"] == "search"]
    n = sum(len(e.get("draws", [])) for e in searches)
    if not any("forced" in e for e in searches):
        return f"{n}"
    forced = sum(e["forced"] for e in searches)
    return f"{n} ({forced} forced, {n - forced} real)"


# -- the diff ----------------------------------------------------------------------------------
NOISE = (100, 76)  # E31-design.md §1: a best score more than 100/76 times the second's is no noise
RESOURCE_NAMES = h3mem.RESOURCES


def noise_bound(search):
    """Whether the engine's search is noise-bound: its two best rates before the noise (the
    record's `scored`) within 100/76 of each other, so that the draw may reorder them."""
    rates = sorted((r for *_, r in search.get("scored", []) if r > 0), reverse=True)
    return len(rates) >= 2 and rates[0] * NOISE[1] <= rates[1] * NOISE[0]


def tile_text(tile):
    return "none" if tile is None else f"({tile[0]}, {tile[1]})"


def plan_text(plan):
    if plan is None:
        return "none"
    return (f"{tile_text(plan['destination'])} +{plan['beyond']}"
            + (" must-go" if plan["must_go"] else ""))


def delta_text(before, after):
    gained = [f"{b - a:+} {RESOURCE_NAMES[i]}" for i, (a, b) in enumerate(zip(before, after))
              if a != b]
    return ", ".join(gained) or "nothing"


def search_text(e):
    return (f"{tile_text(e['chosen'])} rate {e['rate']} value {e['value']} cost {e['cost']}"
            + (" near" if e["near"] else "") + (" must-go" if e["must_go"] else "")
            + f"; budget {e['budget']}")


def walk_text(e):
    return (f"{tile_text(e['from'])} to {tile_text(e['to'])}, points {e['points_before']} to "
            f"{e['points_after']}; {delta_text(e['resources_before'], e['resources_after'])}"
            + (f", {e['experience_after'] - e['experience_before']:+} experience"
               if e["experience_after"] != e["experience_before"] else ""))


def fight_text(e):
    guards = " ".join(f"{c}x{n}" for c, n in e["guards"])
    army = " ".join(f"{c}x{n}" for _, c, n in e["army_after"])
    return (f"{guards} {'won' if e['won'] else 'lost'}"
            + (f" at {tile_text(e['at'])}" if e.get("at") else "")
            + f", army after {army}, {e['experience_after'] - e['experience_before']:+} experience")


def hero_text(h):
    army = " ".join(f"{c}x{n}" for _, c, n in h["army"])
    return (f"{tile_text(h['at'])} {h['points']} pts, plan {plan_text(h['plan'])}, "
            f"army {army}, {h['experience']} xp")


def hero_turns(turn):
    """A turn's events grouped by hero turn: [(the hero event, [its searches and walks])]."""
    groups = []
    for e in turn["events"]:
        if e["event"] == "hero":
            groups.append((e, []))
        elif e["event"] == "middle":
            groups.append(({"event": "middle"}, []))
        elif e["event"] in ("search", "walk", "town", "command", "fight") and groups:
            groups[-1][1].append(e)
    return [g for g in groups if g[0]["event"] == "hero"]


def middle_commands(turn):
    """The engine's commands of a turn's middle (after its middle event, before the next hero
    turn): their texts."""
    out, inside = [], False
    for e in turn["events"]:
        if e["event"] == "middle":
            inside = True
        elif e["event"] == "hero":
            inside = False
        elif inside and e["event"] == "command":
            out.append(e["text"])
    return out


class Table:
    def __init__(self, notes):
        self.rows, self.notes, self.first = [], notes, None

    def add(self, key, what, ours, theirs, result=None):
        result = result or ("equal" if ours == theirs else "different")
        note = self.notes.get(key)
        if result == "different" and self.first is None:
            self.first = key
        self.rows.append((key, what, ours, theirs, result, note))

    def counts(self):
        out = {"equal": 0, "equal (forced)": 0, "noise-bound": 0, "different": 0}
        for row in self.rows:
            out[row[4]] = out.get(row[4], 0) + 1
        return out


def forced_search(search):
    """Whether the original's search drew its noise from the engine's draws alone."""
    return bool(search.get("draws")) and search.get("forced") == len(search["draws"])


def draws_cells(a, b):
    """The two sides' noise draws of a search: their counts (the original's forced ones), the
    tiles of the candidates only one side scored (or, the same ones, in another order); and
    whether they are equal: the same candidates drawn for in the same order."""
    order = lambda e: [tuple(d[:3]) for d in e["draws"]]
    ta, tb = Counter(order(a)), Counter(order(b))
    same = order(a) == order(b)

    def cell(e, only):
        text = f"{len(e['draws'])} draws" + (f" ({e['forced']} forced)" if "forced" in e else "")
        if only:
            text += "; only here: " + ", ".join(
                tile_text(t) + (f" x{n}" if n > 1 else "") for t, n in sorted(only.items()))
        elif not same:
            text += "; in another order"
        return text
    return cell(a, ta - tb), cell(b, tb - ta), same


def compare_turn(day, ours, theirs, notes, difficulty=1):
    """The table of one day's computer turn: the original's `ours`, the engine's `theirs` (at
    the trace's `difficulty`, an index: X1's share)."""
    t = Table(notes)
    so, st = ours["start"], theirs["start"]
    for field in ("means", "demand", "reserve", "eyes", "artifacts"):
        t.add(f"d{day}.start.{field}", f"start: {field}", so.get(field), st.get(field))
    t.add(f"d{day}.start.weights", "start: resource weights (f64 bits)",
          so.get("weight_bits"), st.get("weight_bits"))
    xo = {h: b for h, b in so.get("experience", [])}
    xt = {h: b for h, b in st.get("experience", [])}
    t.add(f"d{day}.start.experience", "start: heroes' experience weights (f32 bits)",
          {h: xo[h] for h in sorted(xo)}, {h: xt[h] for h in sorted(xt)})
    if "grail" in st or "x1" in ours:
        compare_grail(t, day, ours, theirs, difficulty)
    go, gt = hero_turns(ours), hero_turns(theirs)
    t.add(f"d{day}.order", "the heroes' turns in order (hero/pass)",
          " ".join(f"{e['hero']['hero']}/{e['pass']}" for e, _ in go),
          " ".join(f"{e['hero']['hero']}/{e['pass']}" for e, _ in gt))
    # Each hero's k-th turn of the day against the other side's k-th turn of the same hero.
    heroes = list(dict.fromkeys([e["hero"]["hero"] for e, _ in go + gt]))
    pairs = []
    for hero in heroes:
        mine = [g for g in go if g[0]["hero"]["hero"] == hero]
        other = [g for g in gt if g[0]["hero"]["hero"] == hero]
        for k in range(max(len(mine), len(other))):
            pairs.append((hero, k, mine[k] if k < len(mine) else (None, []),
                          other[k] if k < len(other) else (None, [])))
    for hero, k, (eo, xs), (et, ys) in pairs:
        name = f"d{day}.h{hero}.{k + 1}"
        t.add(name, f"hero {hero}'s turn {k + 1}: pass, at its start",
              eo and f"pass {eo['pass']}, {hero_text(eo['hero'])}",
              et and f"pass {et['pass']}, {hero_text(et['hero'])}")
        so_, st_ = [e for e in xs if e["event"] == "search"], [e for e in ys if e["event"] == "search"]
        noisy = None  # the row of a noise-bound search whose destinations differ, and theirs
        for j in range(max(len(so_), len(st_))):
            a = so_[j] if j < len(so_) else None
            b = st_[j] if j < len(st_) else None
            kind = "replan" if (a or b)["replan"] else "search"
            key = f"{name}.s{j + 1}"
            if a is None or b is None:
                t.add(key, f"  {kind} {j + 1}", a and search_text(a), b and search_text(b))
                continue
            result, follows = None, ""
            if forced_search(a) and noise_bound(b):
                # The original drew the engine's noise: the choice compares in full.
                result = "equal (forced)" if a["chosen"] == b["chosen"] else "different"
            elif a["chosen"] != b["chosen"] and noisy and (a["chosen"], b["chosen"]) == noisy[1:]:
                # Each side kept its own destination of a noise-bound choice before (the kept
                # destination's score × 1.5 + 20, CPU-PLN-005).
                result, follows = "noise-bound", f" (kept: follows {noisy[0]})"
            elif a["chosen"] != b["chosen"] and noise_bound(b):
                members = [c for c in b.get("candidates", [])]
                result = "noise-bound" if a["chosen"] in members else "different"
                if result == "noise-bound":
                    noisy = (key, a["chosen"], b["chosen"])
            t.add(key, f"  {kind} {j + 1}: destination", search_text(a) + f"; plan {plan_text(a['plan'])}",
                  search_text(b) + f"; plan {plan_text(b['plan'])}"
                  + (" (noise-bound)" if noise_bound(b) else "") + follows,
                  result or ("equal" if a["chosen"] == b["chosen"] else "different"))
            if a.get("draws") is not None and b.get("draws") is not None:
                mine, theirs_, same = draws_cells(a, b)
                t.add(f"{key}.draws", f"  {kind} {j + 1}: the noise's draws", mine, theirs_,
                      "equal" if same else "different")
        wo, wt = [e for e in xs if e["event"] == "walk"], [e for e in ys if e["event"] == "walk"]
        for j in range(max(len(wo), len(wt))):
            a = wo[j] if j < len(wo) else None
            b = wt[j] if j < len(wt) else None
            same = (a is not None and b is not None
                    and (a["to"], a["points_after"]) == (b["to"], b["points_after"])
                    and [y - x for x, y in zip(a["resources_before"], a["resources_after"])]
                    == [y - x for x, y in zip(b["resources_before"], b["resources_after"])]
                    and a["experience_after"] - a["experience_before"]
                    == b["experience_after"] - b["experience_before"]
                    and [s[1:] for s in a["army_after"]] == [s[1:] for s in b["army_after"]])
            t.add(f"{name}.w{j + 1}", "  walk: end, points after, the visit",
                  a and walk_text(a), b and walk_text(b), "equal" if same else "different")
        # E31 T4e2: each fight (the original's quick battle, the engine's fought battle): the
        # guards, the result, the army after and the experience gained.
        fo, ft = [e for e in xs if e["event"] == "fight"], [e for e in ys if e["event"] == "fight"]
        for j in range(max(len(fo), len(ft))):
            a = fo[j] if j < len(fo) else None
            b = ft[j] if j < len(ft) else None
            key = lambda e: (e["guards"], e["won"], [s[1:] for s in e["army_after"]],
                             e["experience_after"] - e["experience_before"])
            t.add(f"{name}.f{j + 1}", "  fight: guards, won, army after, experience",
                  a and fight_text(a), b and fight_text(b),
                  "equal" if a is not None and b is not None and key(a) == key(b)
                  else "different")
        town_o = [e for e in xs if e["event"] == "town"]
        commands = [e["text"] for e in ys if e["event"] == "command"]
        if town_o or commands:
            # For reading (E31 T3g): the original's visits (ai_town_visit's calls) and the
            # engine's town and army commands of the hero's turn; their effects are compared in
            # the end state's rows.
            t.add(f"{name}.town", "  town visits; the engine's commands",
                  ", ".join(f"town {e['town']}" for e in town_o) or "none",
                  "; ".join(commands) or "none", "info")
    eo = {h["hero"]: h for h in ours["end"]["heroes"]}
    et = {h["hero"]: h for h in theirs["end"]["heroes"]}
    for h in sorted(set(eo) | set(et)):
        t.add(f"d{day}.end.hero{h}", f"end: hero {h}", eo.get(h) and hero_text(eo[h]),
              et.get(h) and hero_text(et[h]))
    mo = next((e["resources"] for e in ours["events"] if e["event"] == "middle"), None)
    mt = next((e["resources"] for e in theirs["events"] if e["event"] == "middle"), None)
    if mt is not None:
        t.add(f"d{day}.middle", "the middle: resources at its start", mo, mt)
        meano = next((e.get("mean") for e in ours["events"] if e["event"] == "middle"), None)
        meant = next((e.get("mean") for e in theirs["events"] if e["event"] == "middle"), None)
        t.add(f"d{day}.middle.mean", "the middle: the mean weight at its start (+0x160)",
              meano, meant)
        commands = middle_commands(theirs)
        if commands:
            t.add(f"d{day}.middle.commands", "the middle: the engine's commands",
                  "(the end state's rows)", "; ".join(commands), "info")
    t.add(f"d{day}.end.resources", "end: resources", ours["end"].get("resources"),
          theirs["end"].get("resources"))
    town = lambda towns: [(x["garrison_hero"], x["visitor"], x["garrison"]) for x in towns]
    t.add(f"d{day}.end.town", "end: town (garrison hero, visitor, garrison)",
          town(ours["end"]["towns"]), town(theirs["end"]["towns"]))
    if "kits" in theirs["end"]:
        compare_towns(t, day, ours, theirs)
    objects = lambda objs: sorted((tuple(o["anchor"]), o["removed"], o["owner"]) for o in objs
                                  if not o.get("picture", "").lower().startswith("ah"))
    eng = [o for o in theirs["end"].get("objects", []) if o.get("type") != "base:town"]
    org = [o for o in ours["end"].get("objects", []) if o.get("picture") != "AVCcast0.def"]
    ob = {a: (r, w) for a, r, w in objects(org)}
    eb = {a: (r, w) for a, r, w in objects(eng)}
    changed = lambda d: {a: v for a, v in d.items() if v != (False, None)}
    t.add(f"d{day}.end.objects", "end: objects taken or owned (anchor: taken, owner)",
          changed(ob), changed({a: v for a, v in eb.items() if a in ob}))
    return t


# -- the Grail (E31 T5h, trace T-B) and experiment X1 ----------------------------------------------
# puzzle_ai_thresholds 0x6822C8: the share of pieces puzzle_map_compute 0x52C9B0 needs, by
# difficulty.
PUZZLE_THRESHOLDS = (1.1, 0.5, 0.25, 0.0, 0.0)
GRAIL_BUILDING = 26


def f32(value):
    return struct.unpack("<f", struct.pack("<f", value))[0]


def crt_rand(seed):
    """MSVC's rand() step (crt_rand 0x617E5C): the per-thread seed's next state."""
    return (seed * 214013 + 2531011) & 0xFFFFFFFF


def pieces(visited, obelisks, bonus):
    """puzzle_pieces_revealed 0x4BAF00's count: trunc((48 - n)(r + 1)r/2 + v) in f32 with
    r = v / n, 48 when v = n, plus the player's +0x38, at most 48; 0 on a map without
    Obelisks."""
    if obelisks <= 0:
        return 0
    if visited >= obelisks:
        count = 48
    else:
        r = f32(visited / obelisks)
        count = int(f32(f32(f32(f32((48 - obelisks) * f32(r + 1.0)) * r) / 2.0) + visited))
    return min(48, count + bonus)


def expected_seed(fields, difficulty):
    """Experiment X1 (E31-design.md §2): the rand seed `player_puzzle_target` (or its refresh)
    leaves, from the reading of puzzle_map_compute 0x52C9B0: (the case, the seed). Below the
    difficulty's share, or without a Grail present (game +0x1F690 below 0, +0x1F696 clear), no
    reseed: the seed before. No piece uncovered: the reseed at 0x4BB072, colour x 424909 +
    423869, and no draw. Pieces uncovered: the pieces' draws from that reseed, then puzzle_origin
    0x4CEA70's reseed at 0x4CEAEF (row x 81901 + column x 67843 + 79451 of the Grail's tile)
    and its two random_between(-2, 2), one rand() each; nothing draws after them."""
    c = pieces(fields["visited"], fields["obelisks"], fields["bonus"])
    if PUZZLE_THRESHOLDS[difficulty] > c / 48:
        return f"{c} pieces, below the share: no reseed", fields["seed_before"]
    x, y, _ = fields["grail"]
    if x < 0 or not fields["present"]:
        return "no Grail present: no reseed", fields["seed_before"]
    colour = fields["colour"]
    if c == 0:
        return (f"no piece: {colour} x 424909 + 423869",
                (colour * 424909 + 423869) & 0xFFFFFFFF)
    seed = (y * 81901 + x * 67843 + 79451) & 0xFFFFFFFF
    return (f"{c} pieces: ({x}, {y}): {y} x 81901 + {x} x 67843 + 79451 = {seed}, two rand()",
            crt_rand(crt_rand(seed)))


def grail_text(g):
    if g is None:
        return None
    return f"target {tile_text(g['target'])}, {g['visited']} visited"


def dig_text(e):
    return f"hero {e['hero']} at {tile_text(e['at'])}" + (", found" if e["found"] else "")


def compare_grail(t, day, ours, theirs, difficulty):
    """E31 T5h's rows (trace T-B): the turn start's Grail target and Obelisks visited (the
    original's +0x39 against the engine's record), each refresh in order, each dig, the Grail
    building (26) standing at the end; X1: the seed each player_puzzle_target call of the turn
    left against the reading's (`expected_seed`), equal or different."""
    t.add(f"d{day}.start.grail", "start: the Grail target (+0x39), the Obelisks visited",
          grail_text(ours["start"].get("grail")), grail_text(theirs["start"].get("grail")))
    go = [e for e in ours["events"] if e["event"] == "grail"]
    gt = [e for e in theirs["events"] if e["event"] == "grail"]
    for k in range(max(len(go), len(gt))):
        a = go[k] if k < len(go) else None
        b = gt[k] if k < len(gt) else None
        t.add(f"d{day}.grail{k + 1}", "  the target's refresh (after what): target, visited",
              a and f"after {a['after']}: {grail_text(a)}",
              b and f"after {b['after']}: {grail_text(b)}")
    do = [e for e in ours["events"] if e["event"] == "dig"]
    dt = [e for e in theirs["events"] if e["event"] == "dig"]
    for k in range(max(len(do), len(dt))):
        a = do[k] if k < len(do) else None
        b = dt[k] if k < len(dt) else None
        t.add(f"d{day}.dig{k + 1}", "  the dig: hero, tile, found", a and dig_text(a),
              b and dig_text(b))
    built = lambda towns: [GRAIL_BUILDING in (x.get("built") or []) for x in towns]
    t.add(f"d{day}.end.grail_building", "end: the Grail building (26) standing, by town",
          built(ours["end"]["towns"]), built(theirs["end"]["towns"]))
    for k, x in enumerate(ours.get("x1", [])):
        case, seed = expected_seed(x, difficulty)
        what = ("X1: the seed after the turn start's player_puzzle_target" if x["event"] == "puzzle"
                else f"X1: the seed after the refresh at {x['site']}")
        t.add(f"d{day}.x1" + ("" if k == 0 else f".r{k}"), what,
              f"{x['seed_after']} (before {x['seed_before']}, set {x['seed_set']})",
              f"{seed} ({case})", "equal" if seed == x["seed_after"] else "different")


# The Catapult (artifact 3): every hero of the original wears one (position 16), the engine's
# too since E24 M6 T3b3 (at its own position; a siege's catapult is the battle's): left out of
# both sides' kits.
CATAPULT = 3


def kit_of(kit):
    """A hero's kit as both sides compare it: its spells ascending, the artifacts it wears
    ascending (by id: the positions are numbered apart, the engine's book at 18 and the
    original's at 17; the Catapult left out) and its backpack in order."""
    worn = kit["worn"]
    worn = worn.values() if isinstance(worn, dict) else worn
    return {"spells": sorted(kit["spells"]),
            "worn": sorted(a for a in worn if a >= 0 and a != CATAPULT),
            "backpack": list(kit["backpack"])}


def offers_pattern(before, after):
    """A turn's tavern offers as both sides compare them: per slot the type kept, or "drawn"
    when the slot changed in the turn (a hire's draw is each side's own, written again before
    the next turn)."""
    return [a if a == b else "drawn" for b, a in zip(before, after)]


def compare_towns(t, day, ours, theirs):
    """E31 T3g's rows: each town's buildings standing (original ids) and creatures available, each
    hero's kit, the tavern offers kept or drawn."""
    to, tt = ours["end"]["towns"], theirs["end"]["towns"]
    for i in range(max(len(to), len(tt))):
        a = to[i] if i < len(to) else None
        b = tt[i] if i < len(tt) else None
        t.add(f"d{day}.end.town{i}.built", f"end: town {i}'s buildings standing",
              a and a.get("built"), b and b.get("built"))
        t.add(f"d{day}.end.town{i}.recruits", f"end: town {i}'s creatures available",
              a and a.get("recruits"), b and b.get("recruits"))
    ko = {k["hero"]: kit_of(k) for k in ours["end"].get("kits", [])}
    kt = {k["hero"]: kit_of(k) for k in theirs["end"].get("kits", [])}
    for h in sorted(set(ko) | set(kt)):
        t.add(f"d{day}.end.kit{h}", f"end: hero {h}'s spells, artifacts and backpack",
              ko.get(h), kt.get(h))
    if "offers_before" in ours and "offers_before" in theirs:
        mine = offers_pattern(ours["offers_before"], ours["end"]["offers"])
        other = offers_pattern(theirs["offers_before"],
                               [o["hero"] if o else -1 for o in theirs["end"]["offers"]])
        t.add(f"d{day}.end.offers", "end: Tan's tavern offers (kept, or drawn by a hire)",
              mine, other)


def agreement(first, second):
    """Whether two original runs logged the same turns; the first difference else. X1's seeds
    (`x1`) are left out: a seed before the first reseed is the run's own."""
    strip = lambda turn: {k: v for k, v in turn.items() if k != "x1"}
    for a, b in zip(map(strip, first["turns"]), map(strip, second["turns"])):
        if a != b:
            for x, y in zip(a["events"], b["events"]):
                if x != y:
                    return f"day {a['day']}: {x} against {y}"
            return f"day {a['day']}: the turn's start or end differs"
    if len(first["turns"]) != len(second["turns"]):
        return "a different number of turns"
    return None


def cell(value):
    text = "–" if value is None else str(value)
    return text.replace("|", "/")


def comparison(ours, theirs, notes, prefix=""):
    """The tables of each day's computer turn, the original's `ours` (trace.json) against the
    engine's turn records `theirs`: the lines and each day's counts. Each row is equal,
    noise-bound or different; a different row's reading is its note (`notes`, by the row's key
    with `prefix`: [class, reading]), else it follows the last root before it: a noise-bound
    choice whose destinations differ, or a different row with a note."""
    text, summary, root = [], [], None
    difficulty = h3mem.DIFFICULTIES.index(TRACES[ours.get("trace", "a")]["difficulty"])
    for theirs_turn in theirs:
        ours_turn = next((t for t in ours["turns"] if t["day"] == theirs_turn["day"]), None)
        if ours_turn is None:
            continue
        day = theirs_turn["day"]
        table = compare_turn(day, ours_turn, theirs_turn,
                             {k[len(prefix):]: v for k, v in notes.items() if k.startswith(prefix)},
                             difficulty)
        c = table.counts()
        summary.append((day, c))
        text += [f"### Day {day}", "",
                 f"{c['equal']} equal, {c['equal (forced)']} equal (forced), "
                 f"{c['noise-bound']} noise-bound, {c['different']} different. The noise's "
                 f"draws: the original {draw_counts(ours_turn)}, the engine "
                 f"{draw_counts(theirs_turn)}.",
                 "", "| row | what | original | engine | result |", "|---|---|---|---|---|"]
        readings = []
        for key, what, a, b, result, note in table.rows:
            if result == "noise-bound" and "follows" not in str(b):
                root = f"{prefix}{key} (noise-bound)"
            if result == "different":
                if note and note[0] != "cascade":
                    root = f"{prefix}{key}"
                else:
                    note = note or (("cascade", f"follows `{root}`") if root
                                    else ("?", "not read yet"))
                readings.append((key, note))
            mark = f"**{result}**" if result == "different" else result
            if note:
                mark += f" ({note[0]})"
            text.append(f"| {prefix}{key} | {what} | {cell(a)} | {cell(b)} | {mark} |")
        roots = [(k, n) for k, n in readings if n[0] != "cascade"]
        cascades = [k for k, n in readings if n[0] == "cascade"]
        if roots:
            text += ["", "Readings of the differences that do not follow an earlier one:", ""]
            text += [f"- `{prefix}{key}`: ({note[0]}) {note[1]}" for key, note in roots]
        if cascades:
            text += ["", f"{len(cascades)} different rows follow an earlier difference or "
                     "noise-bound choice (their state or destination already differed): "
                     + ", ".join(f"`{prefix}{k}`" for k in cascades) + "."]
        text.append("")
    return text, summary


def counts_table(summary):
    return (["| day | equal | equal (forced) | noise-bound | different |", "|---|---|---|---|---|"]
            + [f"| {d} | {c['equal']} | {c['equal (forced)']} | {c['noise-bound']} | "
               f"{c['different']} |" for d, c in summary] + [""])


def loaded(path):
    """An original run's trace.json, its turns' objects taken from its states again (so that a
    change of `objects_now` reads an old run alike)."""
    trace = json.loads(Path(path).read_text())
    log = Path(path).with_name("ai.log")
    if log.exists():
        trace["turns"] = parse(log.read_text())
    attach_objects(trace["turns"], trace.get("states", []))
    return trace


# The core packs whose `[[creature]]` tables number the engine's creatures in order (E31 T4e2);
# their `# original id N` comments give the original's ids.
CREATURE_PACKS = ("packs/base/core.toml", "packs/ab/core.toml")


def original_creatures():
    """The engine's creature ids to the original's (E31 T4e2): the core packs' `[[creature]]`
    tables in order, base then ab (AB's creatures follow the base's 123, so a Peasant, the
    original's 139, is the engine's 140)."""
    out, engine = {}, 0
    for pack in CREATURE_PACKS:
        section = ""
        for line in (ROOT / pack).read_text().splitlines():
            line = line.strip()
            if line.startswith("["):
                section = line
            elif section == "[[creature]]" and line.startswith('id = "'):
                comment = line.split("#", 1)[1] if "#" in line else ""
                if comment.strip().startswith("original id "):
                    out[engine] = int(comment.strip()[len("original id "):])
                engine += 1
    return out


def as_original(turns, creatures):
    """The engine's turns with their creature ids the original's: the armies of the heroes, the
    walks and the fights, and the fights' guards (E31 T4e2)."""
    to = lambda c: creatures.get(c, c)
    army = lambda stacks: [[s[0], to(s[1]), s[2]] for s in stacks]
    for turn in turns:
        for e in turn["events"]:
            if e["event"] == "hero":
                e["hero"]["army"] = army(e["hero"]["army"])
            if e["event"] in ("walk", "fight"):
                e["army_before"], e["army_after"] = army(e["army_before"]), army(e["army_after"])
            if e["event"] == "fight":
                e["guards"] = sorted([to(c), n] for c, n in e["guards"])
        for h in turn["end"]["heroes"]:
            h["army"] = army(h["army"])
    return turns


def diff(original, engine, other=None, out=TARGET / "diff.md", notes_path=None,
         diagnostic=None):
    """diff.md: the original's run `original` (and its agreement with `other`) against the
    engine's trace `engine`, a table a day; with `diagnostic` a second original run compared the
    same way after it (its rows' keys prefixed `x.`)."""
    ours = loaded(original)
    lines = read_lines(engine)
    theirs = as_original([l for l in lines if l.get("kind") == "turn"], original_creatures())
    # E31 T3g: Tan's offers before each turn (the start's, then the turn before's end).
    before = next(([o["hero"] if o else -1 for o in tv["offers"]]
                   for tv in lines[0].get("taverns", []) if tv["colour"] == TAN), None)
    for turn in theirs:
        if before is not None and "offers" in turn["end"]:
            turn["offers_before"] = before
            before = [o["hero"] if o else -1 for o in turn["end"]["offers"]]
    settings = TRACES[ours.get("trace", "a")]
    notes_path = Path(notes_path or Path(out).with_name("notes.json"))
    notes = json.loads(notes_path.read_text()) if notes_path.exists() else {}
    head = notes.get("head", [])
    text = [f"# Trace {settings['name']}: the original against the engine ({settings['task']})", "",
            f"Original: `{original}`" + (f" (seed {ours['seed']})" if ours.get("seed") else "")
            + f"; engine: `{engine}`.", ""] + head
    if other:
        found = agreement(ours, loaded(other))
        text += ["", f"**The two original runs** (`{original}`, `{other}`): "
                 + ("they agree, event for event." if found is None else f"they differ: {found}."),
                 ""]
    text += ["**The setup's draws made equal** (at Red's day 1, before any computer turn): "
             + ("; ".join(ours.get("sync", [])) or "nothing to write") + ".", ""]
    if ours.get("noise"):
        text += [f"**The noise forced**: the original's draws at 0x42FBE9 returned the engine's "
                 f"(`{ours['noise']['engine']}`, {ours['noise']['values']} values, every day in "
                 "order; H3AINOISE), each logged forced, then real once used up.", ""]
    row = ours.get("before_sync", {}).get("superseded_row")
    if row:
        text += [f"**0x{SUPERSEDED_ROW:X}** (superseded_buildings' first row: the Conflux's "
                 f"Grail building's cost as building_cost 0x5C1080 reads it), seven i32: {row}.",
                 ""]
    body, summary = comparison(ours, theirs, notes)
    text += ["## The comparison", ""] + counts_table(summary) + body
    totals = [summary]
    if diagnostic:
        extra = loaded(diagnostic)
        body, more = comparison(extra, theirs, notes, "x.")
        text += [f"## Diagnostic: `{diagnostic}`", ""] + notes.get("diagnostic", []) + [
            "", "**Its setup** : " + ("; ".join(extra.get("sync", [])) or "nothing") + ".",
            ""] + counts_table(more) + body
        totals.append(more)
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    Path(out).write_text("\n".join(text) + "\n")
    x1 = [(t["day"], x["event"], x["seed_after"], *expected_seed(x, h3mem.DIFFICULTIES.index(
        settings["difficulty"]))) for t in ours["turns"] for x in t.get("x1", [])]
    if x1:
        print("X1: " + "; ".join(f"day {d} {e}: {seen} against {want} ({case}): "
                                 + ("equal" if seen == want else "different")
                                 for d, e, seen, case, want in x1))
    for summary in totals:
        print(f"{out}: " + "; ".join(
            f"day {d}: {c['equal']} equal, {c['equal (forced)']} equal (forced), "
            f"{c['noise-bound']} noise-bound, {c['different']} different" for d, c in summary))


# -- the command line ---------------------------------------------------------------------------
def options(args, known):
    opts = dict(zip(args[0::2], args[1::2]))
    if len(args) % 2 or set(opts) - set(known):
        sys.exit(__doc__)
    return opts


def main(args):
    if args and args[0] == "run":
        flags = [a for a in args[1:] if a in ("--no-grail-cost", "--no-ai-bonus")]
        opts = options([a for a in args[1:] if a not in flags],
                       {"--map", "--engine", "--days", "--out", "--seed", "--noise", "--trace"})
        run(opts.get("--map"), opts.get("--engine"), int(opts.get("--days", 0)) or None,
            opts.get("--out"), int(opts.get("--seed", 1)) or None, "--no-grail-cost" in flags,
            opts.get("--noise"), opts.get("--trace", "a"), "--no-ai-bonus" in flags)
    elif len(args) >= 2 and args[0] == "parse":
        opts = options(args[2:], {"--out"})
        turns = parse(Path(args[1]).read_text())
        text = json.dumps({"turns": turns}, indent=1)
        if "--out" in opts:
            Path(opts["--out"]).write_text(text)
        else:
            print(text)
    elif len(args) >= 3 and args[0] == "diff":
        opts = options(args[3:], {"--other", "--out", "--notes", "--diagnostic"})
        trace = json.loads(Path(args[1]).read_text()).get("trace", "a")
        diff(args[1], args[2], opts.get("--other"),
             opts.get("--out", TRACES[trace]["target"] / "diff.md"), opts.get("--notes"),
             opts.get("--diagnostic"))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
