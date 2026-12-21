#!/usr/bin/env python3
"""Writes data.js, the one data set of every round-1 direction (E21, the design rounds).

Players, tables, results and ratings are invented (a fixed seed); the wiki's facts are read from
this repository's packs, rule catalog and quirks ledger. Run from anywhere: python3 make_data.py
"""
import json, pathlib, random, tomllib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[4]
rnd = random.Random(21)

FACTIONS = ["Castle", "Rampart", "Tower", "Inferno", "Necropolis", "Dungeon", "Stronghold",
            "Fortress", "Conflux"]
THRESHOLD = 150  # a deviation above it: unranked (the brief's example)
BANDS = [("platinum", 1800), ("gold", 1500), ("silver", 1200), ("bronze", 1000)]


def tier(rating, deviation):
    if deviation > THRESHOLD:
        return "unranked"
    return next((name for name, low in BANDS if rating >= low), "unranked")


NAMES = [("Quillon", 0), ("ckpt-41", 1), ("mossback", 0), ("Ostrakon", 0), ("nullmove", 0),
         ("Halberdine", 0), ("vell", 0), ("Saltmarsh", 0), ("ckpt-7", 1), ("Tarn", 0),
         ("Ivory Gambit", 0), ("kestrel_9", 0), ("Brack", 0), ("third-from-left", 0),
         ("Marrow Lane", 0), ("Pell", 0), ("oubliette", 0), ("Fenwright", 0), ("random", 1),
         ("Sable & Sons", 0), ("Dunmarrow", 0), ("lowtide", 0), ("Orchard", 0), ("Wick", 0)]
RATINGS = [2014, 1968, 1911, 1846, 1803, 1777, 1741, 1702, 1688, 1654, 1631, 1598, 1566, 1540,
           1507, 1489, 1452, 1418, 1391, 1344, 1290, 1236, 1561, 1210]
DEVS = [48, 31, 55, 62, 44, 71, 58, 66, 33, 80, 59, 74, 91, 63, 88, 70, 97, 84, 35, 102, 118, 126,
        182, 180]
AGES = ["4 min", "16 min", "38 min", "2 h", "2 h", "5 h", "yesterday", "yesterday", "11 min",
        "3 h", "yesterday", "2 days", "2 days", "6 h", "3 days", "3 days", "4 days", "5 days",
        "11 min", "6 days", "8 days", "12 days", "1 h", "yesterday"]


def player(i):
    (name, bot), rating, dev = NAMES[i], RATINGS[i], DEVS[i]
    games = max(7, int(260 * (45 / dev) ** 1.5)) if dev <= THRESHOLD else 7
    if bot:
        games *= 3
    draws = games // 40
    share = 0.5 + (rating - 1520) / 1600
    wins = round((games - draws) * share)
    # The last nine games walk back from the rating: a win raises it, a loss lowers it.
    results = [("D" if rnd.random() < 0.05 else "W" if rnd.random() < share else "L")
               for _ in range(9)]
    trend, now = [rating], rating
    for r in reversed(results):
        step = 0 if r == "D" else rnd.randint(6, 9 + dev // 6)
        now -= step if r == "W" else -step
        trend.append(now)
    trend.reverse()
    fav = FACTIONS[(i * 4 + 1) % 9]
    other = NAMES[(i + 3 + i % 4) % len(NAMES)][0]
    return dict(rank=0, name=name, bot=bool(bot), rating=rating, deviation=dev,
                tier=tier(rating, dev), games=games, wins=wins, losses=games - draws - wins,
                draws=draws, form=results[-5:], trend=trend, delta=trend[-1] - trend[-2],
                # The change of the rank's number: below zero is up.
                move=rnd.choice([0, 0, 1, 2, -1, -2, 0, 3, -1]), faction=fav,
                share=rnd.randint(28, 71), last=dict(opponent=other, result=results[-1],
                                                     age=AGES[i], change=trend[-1] - trend[-2]))


players = [player(i) for i in range(len(NAMES))]
ranked = sorted((p for p in players if p["tier"] != "unranked"), key=lambda p: -p["rating"])
for n, p in enumerate(ranked, 1):
    p["rank"] = n
unranked = [p for p in players if p["tier"] == "unranked"]
for p in unranked:
    p["rank"], p["move"] = None, 0

LADDERS = [
    dict(id="open-field", name="Open Field", format="1v1 battle", season=3, players=len(players),
         waiting=2, rules="base:faithful", hash="c33936950aebe30c", accept_s=30, bot_after_s=60,
         live=True),
    dict(id="siege", name="Siege", format="1v1 battle", season=3, players=17, waiting=1,
         rules="base:faithful", hash="c33936950aebe30c", accept_s=30, bot_after_s=60, live=True),
    dict(id="small-stacks", name="Small Stacks", format="1v1 battle", season=1, players=9,
         waiting=0, rules="sod:strict-fixed", hash="7e10b2c4415d09aa", accept_s=30,
         bot_after_s=60, live=True),
    dict(id="whole-duel", name="Whole Game Duel", format="1v1 whole game", season=0, players=0,
         waiting=0, rules="sod:faithful", hash=None, live=False),
    dict(id="whole-2v2", name="Alliance", format="2v2 whole game", season=0, players=0, waiting=0,
         rules="sod:faithful", hash=None, live=False),
]


def table(id, kind, fmt, teams, name, state, where, rules, taken, spectators, **more):
    """taken: per seat a display name, "" for a taken seat without a name, None for a free one."""
    seats, n = [], 0
    for team, size in enumerate(teams):
        for _ in range(size):
            seats.append(dict(team=team, taken=taken[n] is not None, name=taken[n] or None))
            n += 1
    return dict(id=id, kind=kind, format=fmt, teams=teams, name=name, state=state, where=where,
                rules=rules, seats=seats, spectators=spectators, **more)


W, R = "waiting", "running"
TABLES = [
    table(418, "ranked", "1v1", [1, 1], "Open Field", "starting", "battle · grass, 11 obstacles",
          "base:faithful", ["", ""], None, countdown_s=12),
    table(417, "ranked", "1v1", [1, 1], "Open Field", R, "battle · snow, round 7",
          "base:faithful", ["ckpt-41", "Halberdine"], 14, minutes=9),
    table(416, "ranked", "1v1", [1, 1], "Siege", R, "siege · Tower walls, round 3",
          "base:faithful", ["Quillon", "nullmove"], 31, minutes=4),
    table(415, "casual", "2v2", [2, 2], "Tuesday, but on a Monday", W, "whole game · 108×108, two levels",
          "sod:faithful", ["Pell", "Wick", "Orchard", None], 0, minutes=6),
    table(414, "casual", "Free for all", [1] * 6, "Six chairs, one crown", W,
          "whole game · 144×144, islands", "sod:strict-fixed",
          ["Brack", "", None, None, "lowtide", None], 0, minutes=2),
    table(413, "casual", "1v1", [1, 1], "Learning Fortress, be kind", W, "whole game · 72×72",
          "base:faithful", ["Dunmarrow", None], 0, minutes=1),
    table(412, "casual", "3v3", [3, 3], "Three of each", R, "whole game · day 38",
          "sod:faithful", ["Tarn", "vell", "", "Saltmarsh", "Fenwright", "oubliette"], 6,
          minutes=141),
    table(411, "casual", "2v2v2", [2, 2, 2], "Triangle", W, "whole game · 144×144",
          "sod:faithful", ["mossback", None, "Ostrakon", None, None, None], 0, minutes=11),
    table(410, "casual", "1v1", [1, 1], "Rematch, allegedly", "paused",
          "whole game · day 112, resumes tomorrow", "sod:faithful",
          ["Ivory Gambit", "third-from-left"], None, minutes=403),
    table(409, "ranked", "1v1", [1, 1], "Small Stacks", R, "battle · lava, round 11",
          "sod:strict-fixed", ["Sable & Sons", "random"], 2, minutes=13),
    table(408, "casual", "1v1", [1, 1], "Black Dragons only", W, "battle · custom armies",
          "sod:faithful", ["", None], 0, minutes=18),
    table(407, "casual", "Free for all", [1] * 8, "Full house", R, "whole game · day 9",
          "ab:faithful", ["kestrel_9", "Marrow Lane", "", "", "Pell", "", "Orchard", ""], 3,
          minutes=52),
]

SERVERS = [
    dict(name="The Long Table", here=True, address="wss://longtable.example", key="b7e1 09c4 5f2a 88d3",
         online=23, games=12, protocol=150, vouched="this server"),
    dict(name="Kitchen Sink", here=False, address="wss://sink.example", key="40aa 71fe 0c93 b1e6",
         online=8, games=3, protocol=150, vouched="vouched for by The Long Table"),
    dict(name="Nordlicht", here=False, address="wss://nordlicht.example", key="e92b 5d07 c418 3a6f",
         online=41, games=19, protocol=149, vouched="vouched for by Kitchen Sink, 2 steps away"),
]

NEWS = [
    dict(type="release", date="2026-12-19", title="Ruleset 0xc339…e30c: the human route slips again",
         text="A hero routed by hand now takes the detours the original takes. We measured them. "
              "They are not shorter.", changes=[["added", "route slips, on in base:faithful"],
                                               ["changed", "ruleset hash, so season 3 begins"],
                                               ["known gap", "Visions still sees less than it says"]]),
    dict(type="event", date="2026-12-18", title="Open Field, season 3",
         text="Ratings carry over, certainty does not: every deviation is back at 350.", changes=[]),
    dict(type="dev log", date="2026-12-11", title="Why Halflings are proud of a luck they never had",
         text="+1 luck, printed on the card since 1999, and not one lucky strike without a hero.",
         changes=[]),
]


def load(path):
    return tomllib.loads((ROOT / path).read_text())


core, battle = load("packs/base/core.toml"), load("packs/base/battle.toml")


def creature(id):
    c = next(c for c in core["creature"] if c["id"] == id)
    b = next(c for c in battle["creature"] if c["id"] == id)
    return dict(id=id, name=c["name"], plural=c["plural"], faction=c["faction"], level=c["level"],
                attack=b["attack"], defense=b["defense"], damage=b["damage"],
                hit_points=b["hit_points"], speed=c["speed"], growth=c["growth"],
                cost=c["cost"], fight_value=c["fight_value"], ai_value=c["ai_value"],
                flags=c["flags"], abilities=b["abilities"])


def rule(file, id):
    r = next(r for r in load(f"docs/rules/catalog/{file}.toml")["rule"] if r["id"] == id)
    return dict(id=id, title=r["title"], status=r["status"], summary=r["summary"],
                quirks=r.get("quirks", []),
                sources=[dict(kind=s["kind"], ref=s["ref"], url=s.get("url"),
                              confidence=s.get("confidence")) for s in r["source"]])


WIKI = dict(
    griffin=creature("griffin"), royal_griffin=creature("royal_griffin"),
    rules=[rule("battle", i) for i in ("BAT-RET-001", "BAT-RET-003", "BAT-LCK-002")],
    griffin_text="Strikes back twice a round. Everyone else gets one retaliation and has to make "
                 "it count; the Griffin has one to spare. The upgrade never runs out.",
    override='[[creature_override]]\ntarget = "base:griffin"\nhit_points = 30\n'
             'abilities = [{ kind = "extra_retaliations", count = 2 }]',
    quirk=dict(id="Q-0003", title="No luck without a hero", stance="differs by profile",
               text="In the original, creatures without a hero never get lucky strikes, although "
                    "the screen shows their luck. base:faithful keeps this. base:strict-fixed "
                    "does not.", flag="quirk.battle.no_luck_without_hero", faithful=True,
               strict_fixed=False),
)
counts = {f: len(load(f"docs/rules/catalog/{f}.toml")["rule"]) for f in
          ("battle", "adventure", "town", "heroes", "game", "computer", "rmg", "kernel")}

DATA = dict(
    note="Players, tables and results are invented. Rules and creature numbers are the project's.",
    server=SERVERS[0], servers=SERVERS, bands=[dict(tier=n, low=l) for n, l in reversed(BANDS)],
    threshold=THRESHOLD, factions=FACTIONS, ladders=LADDERS, ladder=ranked, unranked=unranked,
    tables=TABLES, news=NEWS, wiki=WIKI, rule_counts=counts,
)
(HERE / "data.js").write_text(
    "// Made by make_data.py; do not edit. Players and results are invented.\nwindow.DATA = "
    + json.dumps(DATA, ensure_ascii=False, indent=1) + ";\n")
print(len(ranked), "ranked,", len(unranked), "unranked,", len(TABLES), "tables,", sum(counts.values()), "rules")
