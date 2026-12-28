#!/usr/bin/env python3
"""Writes data.js, the one data set of round 2 (E21, the design rounds); grown from round 1's.

Players, tables, results and ratings are invented (a fixed seed); the wiki's facts are read from
this repository's packs, rule catalog and quirks ledger. Run from anywhere: python3 make_data.py
"""
import datetime, json, math, pathlib, random, re, tomllib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[4]
rnd = random.Random(21)

FACTIONS = ["Castle", "Rampart", "Tower", "Inferno", "Necropolis", "Dungeon", "Stronghold",
            "Fortress", "Conflux"]
THRESHOLD = 150  # a deviation above it: unranked (the brief's example)
# The hall's operator sets both (the user, 2026-12-28); these are the defaults. The lowest tier has no floor.
BANDS = [("platinum", 1800), ("gold", 1500), ("silver", 1200), ("bronze", 0)]
START = 1200


def tier(rating, deviation):
    if deviation > THRESHOLD:
        return "unranked"
    return next((name for name, low in BANDS if rating >= low), "unranked")


NAMES = [("Quillon", 0), ("ckpt-41", 1), ("mossback", 0), ("Ostrakon", 0), ("nullmove", 0),
         ("Halberdine", 0), ("vell", 0), ("Saltmarsh", 0), ("ckpt-7", 1), ("Tarn", 0),
         ("Ivory Gambit", 0), ("kestrel_9", 0), ("Brack", 0), ("third-from-left", 0),
         ("Marrow Lane", 0), ("Pell", 0), ("oubliette", 0), ("Fenwright", 0), ("random", 1),
         ("Sable & Sons", 0), ("Dunmarrow", 0), ("lowtide", 0), ("Orchard", 0), ("Wick", 0)]
RATINGS = [1838, 1764, 1683, 1588, 1524, 1487, 1441, 1392, 1358, 1317, 1284, 1246, 1203, 1168,
           1121, 1094, 1047, 1002, 951, 893, 842, 788, 1268, 1049]
DEVS = [48, 31, 55, 62, 44, 71, 58, 66, 33, 80, 59, 74, 91, 63, 88, 70, 97, 84, 35, 102, 118, 126,
        182, 180]
AGES = ["4 min", "16 min", "38 min", "2 h", "2 h", "5 h", "yesterday", "yesterday", "11 min",
        "3 h", "yesterday", "2 days", "2 days", "6 h", "3 days", "3 days", "4 days", "5 days",
        "11 min", "6 days", "8 days", "12 days", "1 h", "yesterday"]


# Games of this season. Every game has two players, so they sum to twice the ladder's games.
OPEN_FIELD = 1284
raw = [(45 / d) ** 1.5 * (2.2 if bot else 1) for (_, bot), d in zip(NAMES, DEVS)]
GAMES = [7 if d > THRESHOLD else round(x * (2 * OPEN_FIELD - 14) / sum(x for x, d in zip(raw, DEVS) if d <= THRESHOLD)) for x, d in zip(raw, DEVS)]
GAMES[0] += 2 * OPEN_FIELD - sum(GAMES)


def player(i):
    (name, bot), rating, dev = NAMES[i], RATINGS[i], DEVS[i]
    games = GAMES[i]
    draws = games // 40
    share = 0.5 + (rating - START - 50) / 1850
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


def balance(rows):
    """Every win on a ladder is somebody's loss: the surplus goes back to all, by the games they decided."""
    if sum(r["draws"] for r in rows) % 2:
        most = max(rows, key=lambda r: r["wins"])
        most["draws"], most["wins"] = most["draws"] + 1, most["wins"] - 1
    over = (sum(r["wins"] for r in rows) - sum(r["losses"] for r in rows)) // 2
    decided = sum(r["wins"] + r["losses"] for r in rows)
    shift = [round(over * (r["wins"] + r["losses"]) / decided) for r in rows]
    shift[max(range(len(rows)), key=lambda i: rows[i]["wins"])] += over - sum(shift)
    for r, d in zip(rows, shift):
        r["wins"], r["losses"] = r["wins"] - d, r["losses"] + d


players = [player(i) for i in range(len(NAMES))]
balance(players)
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
         online=23, games=12, protocol=168, vouched="this server"),
    dict(name="Kitchen Sink", here=False, address="wss://sink.example", key="40aa 71fe 0c93 b1e6",
         online=8, games=3, protocol=168, vouched="vouched for by The Long Table"),
    dict(name="Nordlicht", here=False, address="wss://nordlicht.example", key="e92b 5d07 c418 3a6f",
         online=41, games=19, protocol=167, vouched="vouched for by Kitchen Sink, 2 steps away"),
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

# ---- round 2: what the other screens need ----------------------------------------------------
TODAY = datetime.date(2026, 12, 28)
SEASON_3 = datetime.date(2026, 12, 18)


def day(back):
    return (TODAY - datetime.timedelta(days=back)).isoformat()


def clamp(v, lo, hi):
    return max(lo, min(hi, v))


for p in players:  # a ladder's battle fixes both armies: a side says something, a faction does not
    p.pop("faction"), p.pop("share")
    p["since"] = day(rnd.randint(40, 85))
    p["since"] = {"ckpt-7": day(52), "ckpt-41": day(6)}.get(p["name"], p["since"])  # as LINEAGE says
    # A closed season's end: the ratings carry over, the deviations go back to 350.
    span = (TODAY - datetime.date.fromisoformat(p["since"])).days
    points, now, target = [], float(START), p["rating"]
    n = 44
    for k in range(n):
        back = round(span * (1 - k / (n - 1)))
        date = TODAY - datetime.timedelta(days=back)
        t = k / (n - 1)
        now = START + (target - START) * (1 - (1 - t) ** 1.7) + rnd.uniform(-1, 1) * 46 * (1 - t ** 3)
        since_reset = (date - (SEASON_3 if date >= SEASON_3 else datetime.date.fromisoformat(p["since"]))).days
        dev = p["deviation"] + (350 - p["deviation"]) * math.exp(-since_reset / 2.6)
        points.append([date.isoformat(), round(now), round(dev)])
    points[-1] = [TODAY.isoformat(), p["rating"], p["deviation"]]
    points = [q for q, after in zip(points, points[1:] + [None]) if not after or after[0] != q[0]]  # a day's last
    p["history"] = points
    best = max((q for q in points if q[2] <= THRESHOLD), key=lambda q: q[1], default=points[-1])
    p["peak"] = [best[0], max(best[1], p["rating"] if p["tier"] != "unranked" else best[1])]
    for q in points:  # a rating the hall did not believe yet is no peak, and must not look like one
        q[1] = min(q[1], p["peak"][1])
    attack = round(p["games"] * rnd.uniform(.46, .54))
    aw = clamp(round(attack * (p["wins"] / p["games"] + rnd.uniform(.01, .06))), 0, min(attack, p["wins"]))
    p["sides"] = dict(attack=[aw, attack], defend=[p["wins"] - aw, p["games"] - attack])

by_name = {p["name"]: p for p in players}
ENDS = [("army wiped out", 71), ("retreat", 14), ("surrender", 11), ("clock ran out", 4)]


def battle_result(a, b):
    e = 1 / (1 + 10 ** ((by_name[b]["rating"] - by_name[a]["rating"]) / 400))
    return "D" if rnd.random() < .03 else "W" if rnd.random() < e else "L"


def games_of(p, n=14):
    out, back = [], 0.0
    pool = [q for q in players if q is not p]
    for k in range(n):
        q = min(rnd.sample(pool, 5), key=lambda q: abs(q["rating"] - p["rating"]))
        r = p["last"]["result"] if k == 0 else battle_result(p["name"], q["name"])
        o = p["last"]["opponent"] if k == 0 else q["name"]
        gap = by_name[o]["rating"] - p["rating"]
        gain = clamp(round(12 + gap / 40), 3, 24)
        out.append(dict(id=4180 - k * 7 - p["rating"] % 7, date=day(int(back)), opponent=o,
                        ladder=rnd.choice(["Open Field"] * 3 + ["Siege"]), side=rnd.choice(["attack", "defend"]),
                        result=r, rounds=rnd.randint(4, 19), end=rnd.choices(*zip(*ENDS))[0],
                        change=p["last"]["change"] if k == 0 else gain if r == "W" else 0 if r == "D" else -clamp(24 - gain, 3, 24),
                        rules="base:faithful"))
        back += rnd.choice([0, 0, 0, 1, 1, 2])
    return out[:p["games"]]


for p in players:
    p["log"] = games_of(p)
    near = sorted((q for q in players if q is not p), key=lambda q: abs(q["rating"] - p["rating"]))[:9]
    rows = []
    for q in rnd.sample(near, 5):
        n = rnd.randint(4, 31)
        e = 1 / (1 + 10 ** ((q["rating"] - p["rating"]) / 400))
        w = clamp(round(n * (e + rnd.uniform(-.12, .12))), 0, n)
        rows.append([q["name"], w, n])
    fits = min(1, p["games"] * .7 / sum(r[2] for r in rows))
    p["opponents"] = sorted(([q, min(round(w * fits), max(1, round(n * fits))), max(1, round(n * fits))] for q, w, n in rows), key=lambda r: -r[2])
    ends = [round(p["games"] * share / 100) for _, share in ENDS]
    p["ends"] = [[name, v] for (name, _), v in zip(ENDS, ends)]
LINEAGE = [dict(name="ckpt-7", date=day(52), rating=1358, note="learned to wait"),
           dict(name="ckpt-19", date=day(33), rating=1512, note="stopped shooting its own Unicorns"),
           dict(name="ckpt-33", date=day(18), rating=1662, note="found the corner"),
           dict(name="ckpt-41", date=day(6), rating=1764, note="current")]

STANDINGS = {"open-field": None}  # its players are DATA.ladder
for ladder, count, shift, total in (("siege", 17, 34, 602), ("small-stacks", 9, -60, 88)):
    rows = []
    picked = rnd.sample([q for q in players if q["tier"] != "unranked"], count)
    part = [4 + p["games"] for p in picked]  # two players a game, so the rows sum to twice the ladder's games
    part = [round(x * 2 * total / sum(part)) for x in part]
    part[0] += 2 * total - sum(part)
    for p, games in zip(picked, part):
        rating = p["rating"] + rnd.randint(-120, 90) - shift
        dev = clamp(p["deviation"] + rnd.randint(4, 60), 38, 200)
        rnd.uniform(.12, .5)
        draws = games // 45
        wins = round((games - draws) * clamp(.5 + (rating - START) / 1850, .1, .9))
        res = [("W" if rnd.random() < .5 + (rating - START) / 1850 else "L") for _ in range(5)]
        rows.append(dict(name=p["name"], bot=p["bot"], rating=rating, deviation=dev, tier=tier(rating, dev),
                         games=games, wins=wins, losses=games - draws - wins, draws=draws, form=res,
                         delta=rnd.randint(5, 13) * (1 if res[-1] == "W" else -1), move=rnd.choice([0, 0, 1, -1, 2]),
                         last=dict(opponent=rnd.choice(NAMES)[0], result=res[-1], age=rnd.choice(AGES), change=0)))
    balance(rows)
    rows.sort(key=lambda r: -r["rating"])
    n = 0
    for r in rows:
        r["last"]["change"] = r["delta"]
        if r["tier"] == "unranked":
            r["rank"], r["move"] = None, 0
        else:
            n += 1
            r["rank"] = n
    STANDINGS[ladder] = rows
for ladder in LADDERS:
    ladder["players"] = len(players) if ladder["id"] == "open-field" else len(STANDINGS.get(ladder["id"], []))

SEASONS = [dict(ladder="Open Field", number=2, start="2026-11-06", end="2026-12-17", games=2874, players=21,
                hash="91d2f07ab3c4e811", top=[["ckpt-33", 1698, 34], ["Quillon", 1690, 41], ["Ostrakon", 1627, 58]],
                note="Closed when the ruleset's hash changed. Its replays still verify against the old rules."),
           dict(ladder="Open Field", number=1, start="2026-10-05", end="2026-11-05", games=1106, players=16,
                hash="5e80c3d1207f9a46", top=[["mossback", 1561, 66], ["Quillon", 1554, 63], ["Halberdine", 1508, 71]],
                note="Sixteen players and one bot that always waited.")]


def shares(total, weights):
    s = sum(weights)
    v = [round(total * w / s) for w in weights]
    v[0] += total - sum(v)
    return v


GAPS = ["0-50", "50-100", "100-200", "200-300", "300+"]
STATS = dict(
    updated="4 min ago", threshold=100,
    ladders={
        "open-field": dict(games=1284, rules="base:faithful", hash="c33936950aebe30c", attacker=[663, 1248], draws=36,
                           rounds=dict(zip(["1-3", "4-6", "7-9", "10-12", "13-15", "16-20", "21+"], shares(1284, [2, 14, 27, 25, 17, 11, 4]))),
                           ends=dict(zip([e for e, _ in ENDS], shares(1284, [w for _, w in ENDS]))),
                           favourite=[[g, f, w, n] for g, f, w, n in zip(GAPS, [54, 60, 69, 81, 91], [171, 158, 214, 169, 162], [318, 266, 309, 211, 180])]),
        "siege": dict(games=602, rules="base:faithful", hash="c33936950aebe30c", attacker=[251, 594], draws=8,
                      rounds=dict(zip(["1-3", "4-6", "7-9", "10-12", "13-15", "16-20", "21+"], shares(602, [1, 7, 18, 26, 23, 18, 7]))),
                      ends=dict(zip([e for e, _ in ENDS], shares(602, [64, 21, 9, 6]))),
                      favourite=[[g, f, w, n] for g, f, w, n in zip(GAPS, [54, 60, 69, 81, 91], [66, 71, 101, 84, 70], [131, 127, 148, 109, 79])]),
        "small-stacks": dict(games=88, rules="sod:strict-fixed", hash="7e10b2c4415d09aa", attacker=[45, 86], draws=2,
                             rounds=dict(zip(["1-3", "4-6", "7-9", "10-12", "13-15", "16-20", "21+"], shares(88, [18, 41, 24, 11, 4, 2, 0]))),
                             ends=dict(zip([e for e, _ in ENDS], shares(88, [88, 4, 6, 2]))),
                             favourite=[[g, f, w, n] for g, f, w, n in zip(GAPS, [54, 60, 69, 81, 91], [12, 13, 15, 12, 9], [22, 20, 21, 14, 9])]),
    },
    days=[[day(27 - k), h, b, c] for k in range(28)
          for h, b, c in [(rnd.randint(9, 20) + (9 if (k + 1) % 7 in (5, 6) else 0) + (14 if k >= 17 else 0),
                           rnd.randint(14, 28) + (8 if k >= 17 else 0), rnd.randint(20, 34))]])

# The days since season 3 opened hold exactly the games the three ladders count.
season = [d for d in STATS["days"] if d[0] >= SEASON_3.isoformat()]
total, have = sum(l["games"] for l in STATS["ladders"].values()), sum(sum(d[1:]) for d in season)
for d in season:
    d[1:] = [round(v * total / have) for v in d[1:]]
season[-1][3] += total - sum(sum(d[1:]) for d in season)

# The faction matrix needs ranked whole games, which do not exist yet: every number is invented.
strength = dict(zip(FACTIONS, [2.4, 1.1, -1.5, -2.8, 4.6, 1.9, 0.4, -4.4, -1.7]))
usage = dict(zip(FACTIONS, [15, 13, 11, 7, 16, 13, 12, 5, 8]))
matrix = {}
for i, a in enumerate(FACTIONS):
    for b in FACTIONS[i + 1:]:
        n = round(usage[a] * usage[b] * rnd.uniform(.5, 1.1))
        w = clamp(round(n * (.5 + (strength[a] - strength[b]) / 100 * 1.6 + rnd.gauss(0, .5 / math.sqrt(n)))), 0, n)
        matrix.setdefault(a, {})[b], matrix.setdefault(b, {})[a] = [w, n], [n - w, n]
STATS["matrix"], STATS["usage"] = matrix, usage


def replay(id, back, clock, ladder, a, b, result, rounds, rules="base:faithful", hash="c33936950aebe30c", **more):
    return dict(id=id, date=day(back), time=clock, ladder=ladder, attacker=a, defender=b, result=result,
                rounds=rounds, rules=rules, hash=hash, kb=rnd.randint(9, 58), minutes=max(3, round(rounds * rnd.uniform(1.1, 2.1))),
                verified=True, **more)


REPLAYS = [
    replay(4183, 0, "21:47", "Open Field", "Quillon", "Ostrakon", "attacker", 9, rating=[1832, 1596], change=[6, -8]),
    replay(4179, 0, "21:35", "Open Field", "ckpt-41", "random", "attacker", 6),
    replay(4176, 0, "21:12", "Open Field", "mossback", "ckpt-41", "defender", 14),
    replay(4171, 0, "19:50", "Siege", "nullmove", "Halberdine", "defender", 17),
    replay(4170, 0, "19:41", "Small Stacks", "vell", "Tarn", "attacker", 5, rules="sod:strict-fixed", hash="7e10b2c4415d09aa"),
    replay(4166, 0, "18:22", "Open Field", "Orchard", "Wick", "attacker", 11),
    replay(4159, 1, "23:58", "Open Field", "Saltmarsh", "Ivory Gambit", "draw", 30),
    replay(4152, 1, "22:14", "Siege", "Quillon", "vell", "attacker", 12),
    replay(4148, 1, "20:03", "Open Field", "kestrel_9", "ckpt-7", "defender", 8),
    replay(4140, 2, "21:19", "Open Field", "Brack", "third-from-left", "attacker", 10),
    replay(4133, 3, "17:45", "Open Field", "Marrow Lane", "Pell", "defender", 7),
    replay(4121, 4, "22:30", "Siege", "oubliette", "Fenwright", "defender", 21),
    replay(3608, 12, "20:11", "Open Field", "ckpt-33", "Quillon", "attacker", 13, hash="91d2f07ab3c4e811"),
    replay(3599, 13, "19:27", "Open Field", "Ostrakon", "mossback", "attacker", 9, hash="91d2f07ab3c4e811"),
]
# One replay in full: what each side's army is still worth after every round.
REPLAY = dict(REPLAYS[0], start=[41200, 40850],
              worth=[[41200, 40850], [40100, 39400], [38650, 34900], [35200, 33100], [34800, 27600], [29900, 24200],
                     [28700, 15100], [27350, 9800], [26900, 3900], [26400, 0]],
              moments=[[2, "defender", "The Sharpshooters meet the Griffins on their own half of the field."],
                       [4, "attacker", "Both Griffin stacks strike back twice. Nobody expected the second time."],
                       [5, "defender", "A Chain Lightning, three links, the last one into its own Pikemen."],
                       [6, "attacker", "The Archangels are resurrected before they are missed."],
                       [9, "attacker", "The last stack falls: 11 Zealots, shooting to the end."]],
              checks=214, settings="grass, 11 obstacles, seed 0x5b1e09")

for name, side, result, change in (("Quillon", "attack", "W", 6), ("Ostrakon", "defend", "L", -8)):  # both logs know the replay
    p = by_name[name]
    p["log"][0].update(id=4183, date=day(0), opponent="Ostrakon" if name == "Quillon" else "Quillon", ladder="Open Field", side=side,
                       result=result, rounds=9, end="army wiped out", change=change)

taken, number = {r["id"] for r in REPLAYS}, 4182  # every logged game has a number of its own, newer above older
for g in sorted((g for p in players for g in p["log"] if g["id"] != 4183), key=lambda g: g["date"], reverse=True):
    while number in taken:
        number -= 1
    g["id"], number = number, number - 1

NEWS = [
    dict(type="release", date="2026-12-19", title="Ruleset 0xc339…e30c: the human route slips again",
         by="the project", lead=True,
         text="A hero routed by hand now takes the detours the original takes. We measured them. They are not shorter.",
         changes=[["added", "route slips, on in base:faithful"], ["added", "Fly and Water Walk stop where the original stops them"],
                  ["changed", "ruleset hash, so season 3 begins"], ["fixed", "a Ballista counted as a survivor. It was flattered."],
                  ["known gap", "Visions still sees less than it says"]],
         body=["The original plans a computer player's route and a human's route with two different routines. The second one "
               "rounds early. A hero sent across a map by hand can therefore take a road the computer would laugh at, if it laughed.",
               "Until this week our heroes did not. They do now, square by square, compared over the routes we could observe. "
               "The flag is quirk.adventure.route_slips: on in base:faithful, off in base:strict-fixed.",
               "A ruleset's hash covers every number and every flag, so the hash changed, and with it every ladder that plays "
               "base:faithful starts a season. Old replays keep the old hash and still verify against it."]),
    dict(type="event", date="2026-12-18", title="Open Field, season 3", by="The Long Table",
         text="Ratings carry over, certainty does not: every deviation is back at 350.", changes=[], runs=["2026-12-18", "2027-01-31"]),
    dict(type="event", date="2026-12-14", title="The Turn of the Year, a casual evening", by="The Long Table",
         text="31 December, eight chairs, one map, no ranking. Bring a client and something to drink.", changes=[],
         runs=["2026-12-31", "2026-12-31"]),
    dict(type="dev log", date="2026-12-11", title="Why Halflings are proud of a luck they never had", by="the project",
         text="+1 luck, printed on the card since 1999, and not one lucky strike without a hero.", changes=[]),
    dict(type="release", date="2026-12-04", title="Protocol 160: a whole game can be left and found again", by="the project",
         text="Close the client in week three and it waits in week three.", changes=[["added", "network saves of whole games"],
         ["fixed", "a retreat that arrived after the retreat"]]),
    dict(type="dev log", date="2026-11-27", title="The Chain Lightning that hits its own side", by="the project",
         text="It is not a bug in ours. It is not even a bug in theirs.", changes=[]),
]
RULESETS = [dict(hash="c33936950aebe30c", date="2026-12-19", what="route slips"), dict(hash="91d2f07ab3c4e811", date="2026-11-06", what="siege walls by level"),
            dict(hash="5e80c3d1207f9a46", date="2026-10-05", what="the first ranked rules")]

# A busy night, for the hall's size: 200 tables, most of them running.
FORMATS = [("1v1", [1, 1])] * 11 + [("2v2", [2, 2])] * 3 + [("Free for all", [1] * 4), ("Free for all", [1] * 6),
           ("Free for all", [1] * 8), ("3v3", [3, 3]), ("2v2v2", [2, 2, 2])]
FIRST = ["Ash", "Bram", "Cinder", "Dorn", "Elke", "Fen", "Gorse", "Holt", "Iven", "Jory", "Kest", "Lark", "Moss", "Nane", "Osk",
         "Pim", "Quill", "Rusk", "Sorrel", "Tace", "Ulm", "Vane", "Wend", "Yarrow", "Zell"]
TITLES = ["One more week", "No Diplomacy, please", "Slow and thorough", "Rampart mirror", "Bring your own boat", "First Monday",
          "The usual", "Learning Tower", "Fast turns only", "Two towns each", "No Necropolis", "Yes Necropolis", "Late shift"]
BUSY = []
for k in range(200):
    fmt, teams = rnd.choice(FORMATS)
    seats = sum(teams)
    ranked_table = fmt == "1v1" and rnd.random() < .62
    state = "running" if ranked_table or rnd.random() < .66 else "waiting"
    if ranked_table and rnd.random() < .07:
        state = "starting"
    who = [rnd.choice(FIRST) + rnd.choice(["", "", "_" + str(rnd.randint(2, 99)), "let", "wick", "son"]) for _ in range(seats)]
    if state == "starting":
        who = [""] * seats
    elif state == "waiting":
        for s in rnd.sample(range(1, seats), rnd.randint(1, seats - 1)):
            who[s] = None
    name = rnd.choice(["Open Field", "Open Field", "Siege", "Small Stacks"]) if ranked_table else rnd.choice(TITLES)
    where = f"battle · round {rnd.randint(1, 18)}" if ranked_table else ("whole game · " + (f"day {rnd.randint(2, 160)}" if state == "running" else rnd.choice(["72×72", "108×108", "144×144"])))
    BUSY.append(table(900 - k, "ranked" if ranked_table else "casual", fmt, teams, name, state, where, "base:faithful" if ranked_table else "sod:faithful",
                      who, rnd.choice([0, 0, 1, 2, 5]) if state == "running" else 0, minutes=rnd.randint(1, 190), countdown_s=rnd.randint(4, 28)))

# ---- the library ------------------------------------------------------------------------------
FAMILIES = [("battle", "Battle", "Turns, strikes, spells, sieges"), ("adventure", "Adventure map", "Movement, visits, sight, weeks"),
            ("town", "Towns", "Buildings, growth, markets"), ("heroes", "Heroes", "Skills, levels, specialties"),
            ("game", "The game", "Setup, turns, victory"), ("computer", "The computer player", "What it knows and what it wants"),
            ("rmg", "Map generator", "Zones, roads, treasure"), ("kernel", "Kernel", "Chance and arithmetic")]
index = {f: [[r["id"], r["title"]] for r in load(f"docs/rules/catalog/{f}.toml")["rule"]] for f, _, _ in FAMILIES}
towns = {f["id"]: f["name"] for f in core["faction"]} | {"conflux": "Conflux"}
bestiary = {}
for c in core["creature"] + load("packs/ab/core.toml")["creature"]:
    f = str(c.get("faction", "")).split(":")[-1]
    bestiary.setdefault(towns.get(f, "Neutral"), []).append([c["id"], c["name"], c["level"], bool(c.get("upgrades"))])
spells = [[s["id"], s["name"], s["level"], s.get("schools", ["all"]), s["category"]] for s in core["spell"]]
quirks = []
for path, area in (("quirks-ledger", "battle"), ("quirks-adventure", "adventure"), ("quirks-town", "town"), ("quirks-ai", "computer"), ("quirks-rmg", "rmg")):
    for block in re.split(r"^### ", (ROOT / f"docs/rules/{path}.md").read_text(), flags=re.M)[1:]:
        m = re.match(r"(\S+) — (.+)", block)
        if not m or m[1] == "Q-NNNN":  # the ledger's template
            continue
        get = lambda k: (re.search(rf"^- {k}[^:]*:\s*(.+)", block, re.M) or [None, ""])[1]
        d = get("Defaults")
        quirks.append([m[1], m[2].replace("`", ""), get("Class").split()[0] if get("Class") else "", area,
                       "faithful = on" in d, "strict-fixed = on" in d])


def tests_of(id):
    out = []
    for f in sorted((ROOT / "crates/h3-battle/src/tests").glob("*.rs")):
        lines = f.read_text().splitlines()
        for n, l in enumerate(lines):
            m = re.match(r"\s*fn (\w+)\(\)", l)
            if m and any(id in x for x in lines[max(0, n - 7):n]):
                out.append(f"tests::{f.stem}::{m[1]}")
    return out


FULL = ["BAT-TRN-003", "BAT-RET-001", "BAT-RET-002", "BAT-RET-003", "BAT-LCK-002", "BAT-ATK-001", "BAT-DMG-007"]
WIKI["rules"] = [dict(rule("battle", i), tests=tests_of(i)) for i in FULL]
q3 = next(b for b in re.split(r"^### ", (ROOT / "docs/rules/quirks-ledger.md").read_text(), flags=re.M) if b.startswith("Q-0003"))
WIKI["quirk"].update(
    original="Creatures of a side without a hero never get lucky strikes, although their luck is shown. Morale is not affected.",
    intended="Luck works as for any other stack. Horn of the Abyss fixed it.", impact="gameplay-altering, small", rule="BAT-LCK-002",
    test=re.search(r"Regression test: `([^`]+)`", q3)[1], decided="2026-10-01",
    urls=re.findall(r"https://[^\s,;)]+", q3))
WIKI.update(families=[dict(id=f, name=n, about=a, rules=len(index[f])) for f, n, a in FAMILIES], index=index, bestiary=bestiary,
            spells=spells, quirks=quirks,
            guides=[["Change a creature's numbers", "4 min"], ["Make a creature", "15 min"], ["The pack format, all of it", "reference"],
                    ["Turn a quirk on or off", "2 min"], ["Run a hall of your own", "20 min"]])
counts = {f: len(v) for f, v in index.items()}

DATA = dict(
    note="Players, tables and results are invented. Rules, quirks and creature numbers are the project's.", today=TODAY.isoformat(),
    server=SERVERS[0], servers=SERVERS, bands=[dict(tier=n, low=l) for n, l in reversed(BANDS)], threshold=THRESHOLD, start=dict(rating=START, deviation=350),
    factions=FACTIONS, ladders=LADDERS, ladder=ranked, unranked=unranked, standings=STANDINGS, lineage=LINEAGE, seasons=SEASONS,
    tables=TABLES, busy=BUSY, stats=STATS, replays=REPLAYS, replay=REPLAY, news=NEWS, rulesets=RULESETS, wiki=WIKI, rule_counts=counts,
)
(HERE / "data.js").write_text(
    "// Made by make_data.py; do not edit. Players and results are invented.\nwindow.DATA = "
    + json.dumps(DATA, ensure_ascii=False, separators=(",", ":")) + ";\n")
print(len(ranked), "ranked,", len(unranked), "unranked,", len(TABLES), "tables,", sum(counts.values()), "rules,", len(quirks), "quirks,",
      sum(map(len, bestiary.values())), "creatures,", (HERE / "data.js").stat().st_size // 1024, "KB;", {r["id"]: len(r["tests"]) for r in WIKI["rules"]})
