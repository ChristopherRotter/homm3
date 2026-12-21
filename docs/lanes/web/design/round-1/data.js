// Made by make_data.py; do not edit. Players and results are invented.
window.DATA = {
 "note": "Players, tables and results are invented. Rules and creature numbers are the project's.",
 "server": {
  "name": "The Long Table",
  "here": true,
  "address": "wss://longtable.example",
  "key": "b7e1 09c4 5f2a 88d3",
  "online": 23,
  "games": 12,
  "protocol": 150,
  "vouched": "this server"
 },
 "servers": [
  {
   "name": "The Long Table",
   "here": true,
   "address": "wss://longtable.example",
   "key": "b7e1 09c4 5f2a 88d3",
   "online": 23,
   "games": 12,
   "protocol": 150,
   "vouched": "this server"
  },
  {
   "name": "Kitchen Sink",
   "here": false,
   "address": "wss://sink.example",
   "key": "40aa 71fe 0c93 b1e6",
   "online": 8,
   "games": 3,
   "protocol": 150,
   "vouched": "vouched for by The Long Table"
  },
  {
   "name": "Nordlicht",
   "here": false,
   "address": "wss://nordlicht.example",
   "key": "e92b 5d07 c418 3a6f",
   "online": 41,
   "games": 19,
   "protocol": 149,
   "vouched": "vouched for by Kitchen Sink, 2 steps away"
  }
 ],
 "bands": [
  {
   "tier": "bronze",
   "low": 1000
  },
  {
   "tier": "silver",
   "low": 1200
  },
  {
   "tier": "gold",
   "low": 1500
  },
  {
   "tier": "platinum",
   "low": 1800
  }
 ],
 "threshold": 150,
 "factions": [
  "Castle",
  "Rampart",
  "Tower",
  "Inferno",
  "Necropolis",
  "Dungeon",
  "Stronghold",
  "Fortress",
  "Conflux"
 ],
 "ladders": [
  {
   "id": "open-field",
   "name": "Open Field",
   "format": "1v1 battle",
   "season": 3,
   "players": 24,
   "waiting": 2,
   "rules": "base:faithful",
   "hash": "c33936950aebe30c",
   "accept_s": 30,
   "bot_after_s": 60,
   "live": true
  },
  {
   "id": "siege",
   "name": "Siege",
   "format": "1v1 battle",
   "season": 3,
   "players": 17,
   "waiting": 1,
   "rules": "base:faithful",
   "hash": "c33936950aebe30c",
   "accept_s": 30,
   "bot_after_s": 60,
   "live": true
  },
  {
   "id": "small-stacks",
   "name": "Small Stacks",
   "format": "1v1 battle",
   "season": 1,
   "players": 9,
   "waiting": 0,
   "rules": "sod:strict-fixed",
   "hash": "7e10b2c4415d09aa",
   "accept_s": 30,
   "bot_after_s": 60,
   "live": true
  },
  {
   "id": "whole-duel",
   "name": "Whole Game Duel",
   "format": "1v1 whole game",
   "season": 0,
   "players": 0,
   "waiting": 0,
   "rules": "sod:faithful",
   "hash": null,
   "live": false
  },
  {
   "id": "whole-2v2",
   "name": "Alliance",
   "format": "2v2 whole game",
   "season": 0,
   "players": 0,
   "waiting": 0,
   "rules": "sod:faithful",
   "hash": null,
   "live": false
  }
 ],
 "ladder": [
  {
   "rank": 1,
   "name": "Quillon",
   "bot": false,
   "rating": 2014,
   "deviation": 48,
   "tier": "platinum",
   "games": 236,
   "wins": 187,
   "losses": 44,
   "draws": 5,
   "form": [
    "W",
    "D",
    "W",
    "W",
    "W"
   ],
   "trend": [
    1922,
    1933,
    1939,
    1952,
    1967,
    1979,
    1979,
    1996,
    2008,
    2014
   ],
   "delta": 6,
   "move": -1,
   "faction": "Rampart",
   "share": 59,
   "last": {
    "opponent": "Ostrakon",
    "result": "W",
    "age": "4 min",
    "change": 6
   }
  },
  {
   "rank": 2,
   "name": "ckpt-41",
   "bot": true,
   "rating": 1968,
   "deviation": 31,
   "tier": "platinum",
   "games": 1362,
   "wins": 1036,
   "losses": 292,
   "draws": 34,
   "form": [
    "W",
    "W",
    "W",
    "W",
    "W"
   ],
   "trend": [
    1873,
    1881,
    1892,
    1901,
    1913,
    1927,
    1940,
    1954,
    1961,
    1968
   ],
   "delta": 7,
   "move": -1,
   "faction": "Dungeon",
   "share": 54,
   "last": {
    "opponent": "Halberdine",
    "result": "W",
    "age": "16 min",
    "change": 7
   }
  },
  {
   "rank": 3,
   "name": "mossback",
   "bot": false,
   "rating": 1911,
   "deviation": 55,
   "tier": "platinum",
   "games": 192,
   "wins": 140,
   "losses": 48,
   "draws": 4,
   "form": [
    "L",
    "D",
    "W",
    "W",
    "L"
   ],
   "trend": [
    1875,
    1864,
    1875,
    1886,
    1902,
    1894,
    1894,
    1910,
    1918,
    1911
   ],
   "delta": -7,
   "move": -1,
   "faction": "Castle",
   "share": 43,
   "last": {
    "opponent": "Saltmarsh",
    "result": "L",
    "age": "38 min",
    "change": -7
   }
  },
  {
   "rank": 4,
   "name": "Ostrakon",
   "bot": false,
   "rating": 1846,
   "deviation": 62,
   "tier": "platinum",
   "games": 160,
   "wins": 110,
   "losses": 46,
   "draws": 4,
   "form": [
    "W",
    "L",
    "L",
    "W",
    "L"
   ],
   "trend": [
    1840,
    1853,
    1836,
    1854,
    1842,
    1860,
    1847,
    1840,
    1854,
    1846
   ],
   "delta": -8,
   "move": 0,
   "faction": "Necropolis",
   "share": 46,
   "last": {
    "opponent": "Tarn",
    "result": "L",
    "age": "2 h",
    "change": -8
   }
  },
  {
   "rank": 5,
   "name": "nullmove",
   "bot": false,
   "rating": 1803,
   "deviation": 44,
   "tier": "platinum",
   "games": 268,
   "wins": 177,
   "losses": 85,
   "draws": 6,
   "form": [
    "L",
    "W",
    "W",
    "W",
    "L"
   ],
   "trend": [
    1770,
    1778,
    1788,
    1801,
    1786,
    1773,
    1785,
    1800,
    1811,
    1803
   ],
   "delta": -8,
   "move": -1,
   "faction": "Conflux",
   "share": 65,
   "last": {
    "opponent": "Saltmarsh",
    "result": "L",
    "age": "2 h",
    "change": -8
   }
  },
  {
   "rank": 6,
   "name": "Halberdine",
   "bot": false,
   "rating": 1777,
   "deviation": 71,
   "tier": "gold",
   "games": 131,
   "wins": 85,
   "losses": 43,
   "draws": 3,
   "form": [
    "W",
    "W",
    "W",
    "L",
    "W"
   ],
   "trend": [
    1769,
    1761,
    1761,
    1743,
    1743,
    1756,
    1772,
    1778,
    1770,
    1777
   ],
   "delta": 7,
   "move": 0,
   "faction": "Inferno",
   "share": 35,
   "last": {
    "opponent": "Tarn",
    "result": "W",
    "age": "5 h",
    "change": 7
   }
  },
  {
   "rank": 7,
   "name": "vell",
   "bot": false,
   "rating": 1741,
   "deviation": 58,
   "tier": "gold",
   "games": 177,
   "wins": 110,
   "losses": 63,
   "draws": 4,
   "form": [
    "L",
    "W",
    "L",
    "L",
    "D"
   ],
   "trend": [
    1718,
    1727,
    1744,
    1752,
    1767,
    1749,
    1761,
    1754,
    1741,
    1741
   ],
   "delta": 0,
   "move": -1,
   "faction": "Fortress",
   "share": 66,
   "last": {
    "opponent": "kestrel_9",
    "result": "D",
    "age": "yesterday",
    "change": 0
   }
  },
  {
   "rank": 8,
   "name": "Saltmarsh",
   "bot": false,
   "rating": 1702,
   "deviation": 66,
   "tier": "gold",
   "games": 146,
   "wins": 88,
   "losses": 55,
   "draws": 3,
   "form": [
    "W",
    "W",
    "L",
    "L",
    "W"
   ],
   "trend": [
    1664,
    1680,
    1691,
    1698,
    1709,
    1718,
    1729,
    1710,
    1695,
    1702
   ],
   "delta": 7,
   "move": 0,
   "faction": "Tower",
   "share": 34,
   "last": {
    "opponent": "third-from-left",
    "result": "W",
    "age": "yesterday",
    "change": 7
   }
  },
  {
   "rank": 9,
   "name": "ckpt-7",
   "bot": true,
   "rating": 1688,
   "deviation": 33,
   "tier": "gold",
   "games": 1242,
   "wins": 733,
   "losses": 478,
   "draws": 31,
   "form": [
    "W",
    "L",
    "W",
    "W",
    "W"
   ],
   "trend": [
    1671,
    1662,
    1649,
    1660,
    1648,
    1660,
    1651,
    1664,
    1676,
    1688
   ],
   "delta": 12,
   "move": 0,
   "faction": "Stronghold",
   "share": 30,
   "last": {
    "opponent": "kestrel_9",
    "result": "W",
    "age": "11 min",
    "change": 12
   }
  },
  {
   "rank": 10,
   "name": "Tarn",
   "bot": false,
   "rating": 1654,
   "deviation": 80,
   "tier": "gold",
   "games": 109,
   "wins": 62,
   "losses": 45,
   "draws": 2,
   "form": [
    "L",
    "W",
    "W",
    "L",
    "L"
   ],
   "trend": [
    1683,
    1694,
    1686,
    1676,
    1658,
    1643,
    1655,
    1671,
    1660,
    1654
   ],
   "delta": -6,
   "move": 0,
   "faction": "Rampart",
   "share": 61,
   "last": {
    "opponent": "third-from-left",
    "result": "L",
    "age": "3 h",
    "change": -6
   }
  },
  {
   "rank": 11,
   "name": "Ivory Gambit",
   "bot": false,
   "rating": 1631,
   "deviation": 59,
   "tier": "gold",
   "games": 173,
   "wins": 96,
   "losses": 73,
   "draws": 4,
   "form": [
    "L",
    "W",
    "W",
    "L",
    "L"
   ],
   "trend": [
    1626,
    1614,
    1622,
    1610,
    1627,
    1617,
    1634,
    1649,
    1640,
    1631
   ],
   "delta": -9,
   "move": 3,
   "faction": "Dungeon",
   "share": 53,
   "last": {
    "opponent": "Pell",
    "result": "L",
    "age": "yesterday",
    "change": -9
   }
  },
  {
   "rank": 12,
   "name": "kestrel_9",
   "bot": false,
   "rating": 1598,
   "deviation": 74,
   "tier": "gold",
   "games": 123,
   "wins": 66,
   "losses": 54,
   "draws": 3,
   "form": [
    "D",
    "L",
    "W",
    "W",
    "L"
   ],
   "trend": [
    1604,
    1587,
    1607,
    1619,
    1604,
    1604,
    1595,
    1605,
    1611,
    1598
   ],
   "delta": -13,
   "move": 0,
   "faction": "Castle",
   "share": 51,
   "last": {
    "opponent": "Fenwright",
    "result": "L",
    "age": "2 days",
    "change": -13
   }
  },
  {
   "rank": 13,
   "name": "Brack",
   "bot": false,
   "rating": 1566,
   "deviation": 91,
   "tier": "gold",
   "games": 90,
   "wins": 47,
   "losses": 41,
   "draws": 2,
   "form": [
    "L",
    "L",
    "L",
    "W",
    "L"
   ],
   "trend": [
    1615,
    1599,
    1620,
    1641,
    1618,
    1596,
    1575,
    1568,
    1578,
    1566
   ],
   "delta": -12,
   "move": 1,
   "faction": "Necropolis",
   "share": 45,
   "last": {
    "opponent": "Pell",
    "result": "L",
    "age": "2 days",
    "change": -12
   }
  },
  {
   "rank": 14,
   "name": "third-from-left",
   "bot": false,
   "rating": 1540,
   "deviation": 63,
   "tier": "gold",
   "games": 156,
   "wins": 78,
   "losses": 75,
   "draws": 3,
   "form": [
    "W",
    "W",
    "W",
    "W",
    "D"
   ],
   "trend": [
    1467,
    1476,
    1493,
    1484,
    1496,
    1506,
    1520,
    1531,
    1540,
    1540
   ],
   "delta": 0,
   "move": -1,
   "faction": "Conflux",
   "share": 55,
   "last": {
    "opponent": "Fenwright",
    "result": "D",
    "age": "6 h",
    "change": 0
   }
  },
  {
   "rank": 15,
   "name": "Marrow Lane",
   "bot": false,
   "rating": 1507,
   "deviation": 88,
   "tier": "gold",
   "games": 95,
   "wins": 46,
   "losses": 47,
   "draws": 2,
   "form": [
    "L",
    "L",
    "L",
    "W",
    "L"
   ],
   "trend": [
    1574,
    1557,
    1563,
    1546,
    1566,
    1554,
    1536,
    1521,
    1530,
    1507
   ],
   "delta": -23,
   "move": 1,
   "faction": "Inferno",
   "share": 67,
   "last": {
    "opponent": "Sable & Sons",
    "result": "L",
    "age": "3 days",
    "change": -23
   }
  },
  {
   "rank": 16,
   "name": "Pell",
   "bot": false,
   "rating": 1489,
   "deviation": 70,
   "tier": "silver",
   "games": 134,
   "wins": 63,
   "losses": 68,
   "draws": 3,
   "form": [
    "L",
    "W",
    "L",
    "W",
    "W"
   ],
   "trend": [
    1483,
    1495,
    1475,
    1469,
    1477,
    1462,
    1473,
    1454,
    1473,
    1489
   ],
   "delta": 16,
   "move": 0,
   "faction": "Fortress",
   "share": 70,
   "last": {
    "opponent": "lowtide",
    "result": "W",
    "age": "3 days",
    "change": 16
   }
  },
  {
   "rank": 17,
   "name": "oubliette",
   "bot": false,
   "rating": 1452,
   "deviation": 97,
   "tier": "silver",
   "games": 82,
   "wins": 37,
   "losses": 43,
   "draws": 2,
   "form": [
    "L",
    "L",
    "W",
    "L",
    "L"
   ],
   "trend": [
    1524,
    1509,
    1489,
    1465,
    1481,
    1474,
    1462,
    1482,
    1459,
    1452
   ],
   "delta": -7,
   "move": 1,
   "faction": "Tower",
   "share": 42,
   "last": {
    "opponent": "Sable & Sons",
    "result": "L",
    "age": "4 days",
    "change": -7
   }
  },
  {
   "rank": 18,
   "name": "Fenwright",
   "bot": false,
   "rating": 1418,
   "deviation": 84,
   "tier": "silver",
   "games": 101,
   "wins": 43,
   "losses": 56,
   "draws": 2,
   "form": [
    "W",
    "L",
    "W",
    "L",
    "L"
   ],
   "trend": [
    1455,
    1464,
    1484,
    1470,
    1453,
    1462,
    1448,
    1456,
    1436,
    1418
   ],
   "delta": -18,
   "move": 2,
   "faction": "Stronghold",
   "share": 66,
   "last": {
    "opponent": "lowtide",
    "result": "L",
    "age": "5 days",
    "change": -18
   }
  },
  {
   "rank": 19,
   "name": "random",
   "bot": true,
   "rating": 1391,
   "deviation": 35,
   "tier": "silver",
   "games": 1137,
   "wins": 465,
   "losses": 644,
   "draws": 28,
   "form": [
    "W",
    "W",
    "L",
    "L",
    "L"
   ],
   "trend": [
    1377,
    1371,
    1383,
    1393,
    1399,
    1409,
    1417,
    1408,
    1402,
    1391
   ],
   "delta": -11,
   "move": 0,
   "faction": "Rampart",
   "share": 66,
   "last": {
    "opponent": "Wick",
    "result": "L",
    "age": "11 min",
    "change": -11
   }
  },
  {
   "rank": 20,
   "name": "Sable & Sons",
   "bot": false,
   "rating": 1344,
   "deviation": 102,
   "tier": "silver",
   "games": 76,
   "wins": 29,
   "losses": 46,
   "draws": 1,
   "form": [
    "L",
    "W",
    "L",
    "L",
    "L"
   ],
   "trend": [
    1387,
    1408,
    1391,
    1383,
    1407,
    1383,
    1396,
    1376,
    1350,
    1344
   ],
   "delta": -6,
   "move": 1,
   "faction": "Dungeon",
   "share": 38,
   "last": {
    "opponent": "ckpt-41",
    "result": "L",
    "age": "6 days",
    "change": -6
   }
  },
  {
   "rank": 21,
   "name": "Dunmarrow",
   "bot": false,
   "rating": 1290,
   "deviation": 118,
   "tier": "silver",
   "games": 61,
   "wins": 21,
   "losses": 39,
   "draws": 1,
   "form": [
    "D",
    "W",
    "W",
    "L",
    "W"
   ],
   "trend": [
    1270,
    1270,
    1257,
    1249,
    1255,
    1255,
    1278,
    1290,
    1262,
    1290
   ],
   "delta": 28,
   "move": 2,
   "faction": "Castle",
   "share": 66,
   "last": {
    "opponent": "Wick",
    "result": "W",
    "age": "8 days",
    "change": 28
   }
  },
  {
   "rank": 22,
   "name": "lowtide",
   "bot": false,
   "rating": 1236,
   "deviation": 126,
   "tier": "silver",
   "games": 55,
   "wins": 17,
   "losses": 37,
   "draws": 1,
   "form": [
    "L",
    "L",
    "L",
    "D",
    "L"
   ],
   "trend": [
    1323,
    1353,
    1339,
    1309,
    1301,
    1275,
    1268,
    1257,
    1257,
    1236
   ],
   "delta": -21,
   "move": 3,
   "faction": "Necropolis",
   "share": 44,
   "last": {
    "opponent": "ckpt-41",
    "result": "L",
    "age": "12 days",
    "change": -21
   }
  }
 ],
 "unranked": [
  {
   "rank": null,
   "name": "Orchard",
   "bot": false,
   "rating": 1561,
   "deviation": 182,
   "tier": "unranked",
   "games": 7,
   "wins": 4,
   "losses": 3,
   "draws": 0,
   "form": [
    "W",
    "L",
    "W",
    "W",
    "W"
   ],
   "trend": [
    1440,
    1469,
    1450,
    1486,
    1498,
    1536,
    1503,
    1532,
    1541,
    1561
   ],
   "delta": 20,
   "move": 0,
   "faction": "Conflux",
   "share": 30,
   "last": {
    "opponent": "Ostrakon",
    "result": "W",
    "age": "1 h",
    "change": 20
   }
  },
  {
   "rank": null,
   "name": "Wick",
   "bot": false,
   "rating": 1210,
   "deviation": 180,
   "tier": "unranked",
   "games": 7,
   "wins": 2,
   "losses": 5,
   "draws": 0,
   "form": [
    "L",
    "L",
    "L",
    "L",
    "L"
   ],
   "trend": [
    1293,
    1317,
    1332,
    1303,
    1330,
    1315,
    1279,
    1250,
    1233,
    1210
   ],
   "delta": -23,
   "move": 0,
   "faction": "Inferno",
   "share": 31,
   "last": {
    "opponent": "Halberdine",
    "result": "L",
    "age": "yesterday",
    "change": -23
   }
  }
 ],
 "tables": [
  {
   "id": 418,
   "kind": "ranked",
   "format": "1v1",
   "teams": [
    1,
    1
   ],
   "name": "Open Field",
   "state": "starting",
   "where": "battle · grass, 11 obstacles",
   "rules": "base:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": null
    },
    {
     "team": 1,
     "taken": true,
     "name": null
    }
   ],
   "spectators": null,
   "countdown_s": 12
  },
  {
   "id": 417,
   "kind": "ranked",
   "format": "1v1",
   "teams": [
    1,
    1
   ],
   "name": "Open Field",
   "state": "running",
   "where": "battle · snow, round 7",
   "rules": "base:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "ckpt-41"
    },
    {
     "team": 1,
     "taken": true,
     "name": "Halberdine"
    }
   ],
   "spectators": 14,
   "minutes": 9
  },
  {
   "id": 416,
   "kind": "ranked",
   "format": "1v1",
   "teams": [
    1,
    1
   ],
   "name": "Siege",
   "state": "running",
   "where": "siege · Tower walls, round 3",
   "rules": "base:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "Quillon"
    },
    {
     "team": 1,
     "taken": true,
     "name": "nullmove"
    }
   ],
   "spectators": 31,
   "minutes": 4
  },
  {
   "id": 415,
   "kind": "casual",
   "format": "2v2",
   "teams": [
    2,
    2
   ],
   "name": "Tuesday, but on a Monday",
   "state": "waiting",
   "where": "whole game · 108×108, two levels",
   "rules": "sod:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "Pell"
    },
    {
     "team": 0,
     "taken": true,
     "name": "Wick"
    },
    {
     "team": 1,
     "taken": true,
     "name": "Orchard"
    },
    {
     "team": 1,
     "taken": false,
     "name": null
    }
   ],
   "spectators": 0,
   "minutes": 6
  },
  {
   "id": 414,
   "kind": "casual",
   "format": "Free for all",
   "teams": [
    1,
    1,
    1,
    1,
    1,
    1
   ],
   "name": "Six chairs, one crown",
   "state": "waiting",
   "where": "whole game · 144×144, islands",
   "rules": "sod:strict-fixed",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "Brack"
    },
    {
     "team": 1,
     "taken": true,
     "name": null
    },
    {
     "team": 2,
     "taken": false,
     "name": null
    },
    {
     "team": 3,
     "taken": false,
     "name": null
    },
    {
     "team": 4,
     "taken": true,
     "name": "lowtide"
    },
    {
     "team": 5,
     "taken": false,
     "name": null
    }
   ],
   "spectators": 0,
   "minutes": 2
  },
  {
   "id": 413,
   "kind": "casual",
   "format": "1v1",
   "teams": [
    1,
    1
   ],
   "name": "Learning Fortress, be kind",
   "state": "waiting",
   "where": "whole game · 72×72",
   "rules": "base:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "Dunmarrow"
    },
    {
     "team": 1,
     "taken": false,
     "name": null
    }
   ],
   "spectators": 0,
   "minutes": 1
  },
  {
   "id": 412,
   "kind": "casual",
   "format": "3v3",
   "teams": [
    3,
    3
   ],
   "name": "Three of each",
   "state": "running",
   "where": "whole game · day 38",
   "rules": "sod:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "Tarn"
    },
    {
     "team": 0,
     "taken": true,
     "name": "vell"
    },
    {
     "team": 0,
     "taken": true,
     "name": null
    },
    {
     "team": 1,
     "taken": true,
     "name": "Saltmarsh"
    },
    {
     "team": 1,
     "taken": true,
     "name": "Fenwright"
    },
    {
     "team": 1,
     "taken": true,
     "name": "oubliette"
    }
   ],
   "spectators": 6,
   "minutes": 141
  },
  {
   "id": 411,
   "kind": "casual",
   "format": "2v2v2",
   "teams": [
    2,
    2,
    2
   ],
   "name": "Triangle",
   "state": "waiting",
   "where": "whole game · 144×144",
   "rules": "sod:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "mossback"
    },
    {
     "team": 0,
     "taken": false,
     "name": null
    },
    {
     "team": 1,
     "taken": true,
     "name": "Ostrakon"
    },
    {
     "team": 1,
     "taken": false,
     "name": null
    },
    {
     "team": 2,
     "taken": false,
     "name": null
    },
    {
     "team": 2,
     "taken": false,
     "name": null
    }
   ],
   "spectators": 0,
   "minutes": 11
  },
  {
   "id": 410,
   "kind": "casual",
   "format": "1v1",
   "teams": [
    1,
    1
   ],
   "name": "Rematch, allegedly",
   "state": "paused",
   "where": "whole game · day 112, resumes tomorrow",
   "rules": "sod:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "Ivory Gambit"
    },
    {
     "team": 1,
     "taken": true,
     "name": "third-from-left"
    }
   ],
   "spectators": null,
   "minutes": 403
  },
  {
   "id": 409,
   "kind": "ranked",
   "format": "1v1",
   "teams": [
    1,
    1
   ],
   "name": "Small Stacks",
   "state": "running",
   "where": "battle · lava, round 11",
   "rules": "sod:strict-fixed",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "Sable & Sons"
    },
    {
     "team": 1,
     "taken": true,
     "name": "random"
    }
   ],
   "spectators": 2,
   "minutes": 13
  },
  {
   "id": 408,
   "kind": "casual",
   "format": "1v1",
   "teams": [
    1,
    1
   ],
   "name": "Black Dragons only",
   "state": "waiting",
   "where": "battle · custom armies",
   "rules": "sod:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": null
    },
    {
     "team": 1,
     "taken": false,
     "name": null
    }
   ],
   "spectators": 0,
   "minutes": 18
  },
  {
   "id": 407,
   "kind": "casual",
   "format": "Free for all",
   "teams": [
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1
   ],
   "name": "Full house",
   "state": "running",
   "where": "whole game · day 9",
   "rules": "ab:faithful",
   "seats": [
    {
     "team": 0,
     "taken": true,
     "name": "kestrel_9"
    },
    {
     "team": 1,
     "taken": true,
     "name": "Marrow Lane"
    },
    {
     "team": 2,
     "taken": true,
     "name": null
    },
    {
     "team": 3,
     "taken": true,
     "name": null
    },
    {
     "team": 4,
     "taken": true,
     "name": "Pell"
    },
    {
     "team": 5,
     "taken": true,
     "name": null
    },
    {
     "team": 6,
     "taken": true,
     "name": "Orchard"
    },
    {
     "team": 7,
     "taken": true,
     "name": null
    }
   ],
   "spectators": 3,
   "minutes": 52
  }
 ],
 "news": [
  {
   "type": "release",
   "date": "2026-12-19",
   "title": "Ruleset 0xc339…e30c: the human route slips again",
   "text": "A hero routed by hand now takes the detours the original takes. We measured them. They are not shorter.",
   "changes": [
    [
     "added",
     "route slips, on in base:faithful"
    ],
    [
     "changed",
     "ruleset hash, so season 3 begins"
    ],
    [
     "known gap",
     "Visions still sees less than it says"
    ]
   ]
  },
  {
   "type": "event",
   "date": "2026-12-18",
   "title": "Open Field, season 3",
   "text": "Ratings carry over, certainty does not: every deviation is back at 350.",
   "changes": []
  },
  {
   "type": "dev log",
   "date": "2026-12-11",
   "title": "Why Halflings are proud of a luck they never had",
   "text": "+1 luck, printed on the card since 1999, and not one lucky strike without a hero.",
   "changes": []
  }
 ],
 "wiki": {
  "griffin": {
   "id": "griffin",
   "name": "Griffin",
   "plural": "Griffins",
   "faction": "castle",
   "level": 3,
   "attack": 8,
   "defense": 8,
   "damage": [
    3,
    6
   ],
   "hit_points": 25,
   "speed": 6,
   "growth": 7,
   "cost": {
    "gold": 200
   },
   "fight_value": 324,
   "ai_value": 351,
   "flags": [
    "two_hex",
    "flying",
    "alive"
   ],
   "abilities": [
    {
     "kind": "extra_retaliations",
     "count": 1
    }
   ]
  },
  "royal_griffin": {
   "id": "royal_griffin",
   "name": "Royal Griffin",
   "plural": "Royal Griffins",
   "faction": "castle",
   "level": 3,
   "attack": 9,
   "defense": 9,
   "damage": [
    3,
    6
   ],
   "hit_points": 25,
   "speed": 9,
   "growth": 7,
   "cost": {
    "gold": 240
   },
   "fight_value": 364,
   "ai_value": 448,
   "flags": [
    "two_hex",
    "flying",
    "alive"
   ],
   "abilities": [
    {
     "kind": "unlimited_retaliations"
    }
   ]
  },
  "rules": [
   {
    "id": "BAT-RET-001",
    "title": "Retaliation",
    "status": "implemented",
    "summary": "After the first melee attack (BAT-ATK-001/002), the target retaliates if both stacks are still alive, the attacker allows retaliation (BAT-RET-002) and the target has a retaliation left this round (BAT-RET-003); the retaliation is a normal attack of the target's remaining creatures against the attacker, with its full attack pattern (BAT-ATK-003) and abilities (BAT-DMG-007..009) but no jousting. Shots are never retaliated (BAT-RNG-001). Retaliations reset at the start of each round (BAT-TRN-003). Scope: blind/paralyze effects and first strike are E04. With quirk BAT-QUIRK-29 (fix-optional, on in faithful) a striker its target's Fire Shield killed is retaliated at all the same: the retaliation is spent and strikes nothing, so the round's next attacker is not struck back (0x441DD4 to 0x441E01; batch 2g FS; survey S-23).",
    "quirks": [
     "BAT-QUIRK-29"
    ],
    "sources": [
     {
      "kind": "wiki",
      "ref": "Retaliation - Heroes 3 wiki: 'the counterattack of a stack that has been the target of a melee attack', once per combat round",
      "url": "https://heroes.thelazy.net/index.php/Retaliation",
      "confidence": "high"
     },
     {
      "kind": "vcmi",
      "ref": "lib/battle/CUnitState.cpp ableToRetaliate (alive and retaliation left); server/battles/BattleActionProcessor.cpp strike-retaliate order",
      "url": "https://github.com/vcmi/vcmi/blob/1.7.5/lib/battle/CUnitState.cpp",
      "confidence": "high"
     },
     {
      "kind": "wiki",
      "ref": "Horn of the Abyss changelog 1.7.1: \"Fixed a bug: when attacking stack died from Fire Shield, retaliation strike into nowhere still happened\" (disagrees: the original strikes back at a striker the reflection killed, survey S-23, BAT-Q28 row 4)",
      "url": "https://heroes.thelazy.net/index.php/Horn_of_the_Abyss_(Changelog)",
      "confidence": "medium"
     },
     {
      "kind": "observation",
      "ref": "experiments/results/E04b-batch-2g.md FS (SoD 4.0 Complete, the capture harness under Wine, no HD mod, 2026-10-24): an Archangel with 15 hit points left strikes 20 Efreet Sultans for 87 and dies of the reflection; the Sultans' retaliations left (+0x454) fall to 0 in its action; the Royal Griffins attacking next lose only their reflection (BAT-QUIRK-29)",
      "url": null,
      "confidence": "high"
     }
    ]
   },
   {
    "id": "BAT-RET-003",
    "title": "Retaliations per round",
    "status": "implemented",
    "summary": "A stack has one retaliation per round; extra_retaliations (count n) gives 1 + n (Griffins: 2), unlimited_retaliations removes the limit (Royal Griffins). Each retaliation uses one; at 0 the stack does not retaliate until the next round (BAT-TRN-003).",
    "quirks": [],
    "sources": [
     {
      "kind": "wiki",
      "ref": "Griffin - Heroes 3 wiki: Griffins 'retaliate twice', Royal Griffins have 'unlimited retaliations'",
      "url": "https://heroes.thelazy.net/index.php/Griffin",
      "confidence": "high"
     },
     {
      "kind": "wiki",
      "ref": "Retaliation - Heroes 3 wiki: one retaliation per combat round, with the Griffin exceptions",
      "url": "https://heroes.thelazy.net/index.php/Retaliation",
      "confidence": "high"
     },
     {
      "kind": "vcmi",
      "ref": "lib/battle/CUnitState.cpp CRetaliations::total (1 + ADDITIONAL_RETALIATION), UNLIMITED_RETALIATIONS, ableToRetaliate",
      "url": "https://github.com/vcmi/vcmi/blob/1.7.5/lib/battle/CUnitState.cpp",
      "confidence": "high"
     }
    ]
   },
   {
    "id": "BAT-LCK-002",
    "title": "Lucky strike",
    "status": "implemented",
    "summary": "Every attack (melee attack, second attack, retaliation, shot) of a stack with positive luck l rolls once, before the death blow (BAT-DMG-007): with chance good_luck_chances[l] / luck_dice (original: 1, 2, 3 out of 24) its strike on the attacked stack adds +100 % to the bonus sum, i.e. doubles the base damage (HotA doubles the total instead). Secondary targets of the attack get no luck (Q18). Strike flag LUCKY. Quirk Q-0003 (quirk.battle.no_luck_without_hero, on in faithful): a side that is not led by a hero (no BattleSetup.heroes entry, BAT-HER-001) never gets lucky strikes.",
    "quirks": [
     "Q-0003"
    ],
    "sources": [
     {
      "kind": "wiki",
      "ref": "Luck - Heroes 3 wiki: lucky creatures 'deal double total base damage'; +1 1/24, +2 1/12, +3 1/8; 'originally, luck never worked for creatures without a hero'",
      "url": "https://heroes.thelazy.net/index.php/Luck",
      "confidence": "high"
     },
     {
      "kind": "wiki",
      "ref": "Cerberus - Heroes 3 wiki: a lucky strike 'applies only to the creature that directly attacks, and has no effect on other creatures'",
      "url": "https://heroes.thelazy.net/index.php/Cerberus",
      "confidence": "high"
     },
     {
      "kind": "vcmi",
      "ref": "server/battles/BattleActionProcessor.cpp makeAttack: rollGoodLuck once per attack (also counterattacks), before DOUBLE_DAMAGE_CHANCE; lib/battle/DamageCalculator.cpp getAttackLuckFactor = +1.0",
      "url": "https://github.com/vcmi/vcmi/blob/1.7.5/server/battles/BattleActionProcessor.cpp",
      "confidence": "high"
     }
    ]
   }
  ],
  "griffin_text": "Strikes back twice a round. Everyone else gets one retaliation and has to make it count; the Griffin has one to spare. The upgrade never runs out.",
  "override": "[[creature_override]]\ntarget = \"base:griffin\"\nhit_points = 30\nabilities = [{ kind = \"extra_retaliations\", count = 2 }]",
  "quirk": {
   "id": "Q-0003",
   "title": "No luck without a hero",
   "stance": "differs by profile",
   "text": "In the original, creatures without a hero never get lucky strikes, although the screen shows their luck. base:faithful keeps this. base:strict-fixed does not.",
   "flag": "quirk.battle.no_luck_without_hero",
   "faithful": true,
   "strict_fixed": false
  }
 },
 "rule_counts": {
  "battle": 196,
  "adventure": 202,
  "town": 115,
  "heroes": 65,
  "game": 110,
  "computer": 159,
  "rmg": 148,
  "kernel": 6
 }
};
