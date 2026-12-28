#!/usr/bin/env python3
"""The version guard of a release (E22 M3; the epic's decisions 6 and 9).

A release `0.x.y` tells its hosts and players by `x` whether it ends the games in progress, shuts out
the last release's clients and leaves their saved games behind: from one `0.x` to the next it may,
from one `y` to the next it does not. A game's journal, and a client's save, is void when a format,
a state hash's version or the content differs, so none of these may move while only `y` is raised.

    packaging/release/versions.py show
        This checkout's versions, as the JSON file every release carries (`versions.json`).
    packaging/release/versions.py check [--last FILE]
        Compares this checkout with the last release's file and refuses (exit code 1, each value
        that moved named) a version that is not higher, or that raises too little for what moved.
        Without `--last` nothing is released yet: there is nothing to compare, and the file of this
        release is the first. What it says is for the release's page, which counts the golden
        replays; which ones they are goes to standard error, for the run's log.

What is recorded: the protocol's version, the formats of the journals, of the records and replays
in them and of the client's saved games, the state hashes' and the rulesets' hash versions (constants of the code, read
from its text: one that is gone or renamed is an error here, not a pass), each pack's content
without its comments, and the golden replays. A replay recorded again means that the engine plays its
commands differently, also where no version was raised for it; so may one that is gone, since a new
recording can come under another name.

The formats of the server's logs (the accounts, the ladders' ratings) are recorded too, but refuse
nothing: a server reads every older format, so a step ends no game and shuts nobody out. The last
release does not read the new one, so the page says that the way back needs the backup from before.

What it cannot see: a changed rule no golden replay plays and no version was raised for. The
changelog is read by a person for that.
"""

import argparse
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# What a server or a client of another version cannot go on with, each a constant of the code. The
# computers' policies are not among them: their commands are in the journals.
CONSTANTS = {
    "protocol": ("crates/h3-protocol/src/lib.rs", "PROTOCOL_VERSION"),
    "record_format": ("crates/h3-protocol/src/lib.rs", "RECORD_FORMAT_VERSION"),
    "battle_journal": ("crates/h3-server/src/journal.rs", "JOURNAL_FORMAT_VERSION"),
    "game_journal": ("crates/h3-server/src/journal/whole.rs", "GAME_JOURNAL_FORMAT_VERSION"),
    "battle_replay": ("crates/h3-sim/src/replay.rs", "REPLAY_FORMAT_VERSION"),
    "game_replay": ("crates/h3-sim/src/adventure/replay.rs", "REPLAY_FORMAT_VERSION"),
    "client_save": ("clients/crates/h3-client/src/save.rs", "VERSION"),
    "battle_state_hash": ("crates/h3-battle/src/state.rs", "BATTLE_STATE_HASH_VERSION"),
    "game_state_hash": ("crates/h3-game/src/lib.rs", "GAME_STATE_HASH_VERSION"),
    "adventure_state_hash": ("crates/h3-adventure/src/lib.rs", "ADVENTURE_STATE_HASH_VERSION"),
    "town_state_hash": ("crates/h3-towns/src/lib.rs", "TOWN_STATE_HASH_VERSION"),
    "ruleset_hash": ("crates/h3-content/src/ruleset.rs", "RULESET_HASH_VERSION"),
    "battle_ruleset_hash": (
        "crates/h3-content-battle/src/ruleset.rs",
        "BATTLE_RULESET_HASH_VERSION",
    ),
    "adventure_ruleset_hash": ("crates/h3-adventure/src/lib.rs", "ADVENTURE_RULESET_HASH_VERSION"),
    "town_ruleset_hash": ("crates/h3-towns/src/lib.rs", "TOWN_RULESET_HASH_VERSION"),
    "map_import": ("crates/h3-map/src/lib.rs", "MAP_IMPORT_VERSION"),
    "random_numbers": ("crates/h3-kernel/src/rng.rs", "RNG_VERSION"),
    "hash": ("crates/h3-kernel/src/hash.rs", "HASH_VERSION"),
}

# What a newer server reads on and an older one stops at (crates/h3-server/src/logs.rs).
LOGS = {
    "ladder_log": ("crates/h3-server/src/ladders.rs", "LADDER_LOG_FORMAT_VERSION"),
    "player_log": ("crates/h3-server/src/players.rs", "PLAYER_LOG_FORMAT_VERSION"),
}
LOG_NAMES = {"ladder_log": "the ladders' logs", "player_log": "the player log"}

VERSION = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")


class Refused(Exception):
    """Why a release does not go out."""


def numbers(version):
    """`0.1.2` as three numbers; nothing else is a release's version."""
    match = VERSION.fullmatch(version)
    if not match:
        raise Refused(f"`{version}` is no release's version: three numbers, as 0.1.0")
    return tuple(int(part) for part in match.groups())


def workspace_version(root):
    """The version the workspace's crates are built as."""
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    return cargo["workspace"]["package"]["version"]


def constant(root, file, name):
    text = (root / file).read_text(encoding="utf-8")
    found = re.findall(rf"^pub const {name}: (?:u32|i64) = ([0-9_]+);", text, re.MULTILINE)
    if len(found) != 1:
        raise Refused(f"{file} has no single `pub const {name}`, a number: was it moved? "
                      "Correct CONSTANTS in packaging/release/versions.py")
    return int(found[0])


def content(file, without=()):
    """The hash of what a TOML file says: its comments, layout and tables' order left out."""
    value = tomllib.loads(file.read_text(encoding="utf-8"))
    for key in without:
        value.pop(key, None)
    text = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def tree(root):
    """What `versions.json` holds for the checkout at `root`."""
    versions = {name: constant(root, *place) for name, place in CONSTANTS.items()}
    # Neither the scenarios below a pack (offers: a journal holds its own setup) nor the map
    # generator's part (a map once made is a file) are rules of a running game.
    packs = {
        file.relative_to(root / "packs").as_posix(): content(file)
        for file in sorted((root / "packs").glob("*/*.toml"))
        if file.name != "rmg.toml"
    }
    # `engine` is the version that recorded it.
    replays = {
        file.relative_to(root / "fixtures/replays").as_posix(): content(file, ["engine"])
        for file in sorted((root / "fixtures/replays").glob("**/*.toml"))
    }
    if not packs or not replays:
        raise Refused(f"{root} has no packs or no golden replays")
    return {
        "version": workspace_version(root),
        "versions": versions,
        "logs": {name: constant(root, *place) for name, place in LOGS.items()},
        "packs": packs,
        "replays": replays,
    }


def moved(last, now):
    """Each value that differs between the two files in a way that ends a game or shuts a client
    out, as a line."""
    lines = []
    for name in sorted(last["versions"].keys() | now["versions"].keys()):
        before, after = last["versions"].get(name), now["versions"].get(name)
        if before != after:
            lines.append(f"{name}: {before} -> {after}")
    for file in sorted(last["packs"].keys() | now["packs"].keys()):
        if last["packs"].get(file) != now["packs"].get(file):
            lines.append(f"packs/{file}: another content")
    # A replay added says nothing about the rules, nor does the same one under another name.
    here = set(now["replays"].values())
    for file, before in sorted(last["replays"].items()):
        if file not in now["replays"]:
            if before not in here:
                lines.append(f"fixtures/replays/{file}: gone, so nothing shows that it still plays")
        elif before != now["replays"][file]:
            lines.append(f"fixtures/replays/{file}: recorded again")
    return lines


def way_back(last, now):
    """What a host must know before the upgrade where a log's format moved: a paragraph, or none."""
    steps = [
        f"{LOG_NAMES[name]} ({last['logs'].get(name)} -> {format_})"
        for name, format_ in sorted(now["logs"].items())
        if last["logs"].get(name) != format_
    ]
    if not steps:
        return []
    return ["", f"The way back to {last['version']} needs the backup from before the upgrade: "
                f"{now['version']} writes a format it does not read in {' and '.join(steps)}."]  # fmt: skip


def compare(last, now):
    """What a release of `now` after `last` says of itself; `Refused` if its version does not."""
    before, after = numbers(last["version"]), numbers(now["version"])
    if after <= before:
        raise Refused(f"{now['version']} is not higher than the last release, {last['version']}")
    # The engine's identity: `0.x` before 1.0, the major number alone from then on.
    kept = before[0] == after[0] and (before[0] > 0 or before[1] == after[1])
    lines = moved(last, now)
    if lines and kept:
        needed = f"{after[0]}.{after[1] + 1}.0" if after[0] == 0 else f"{after[0] + 1}.0.0"
        raise Refused(
            f"{now['version']} promises the hosts and players of {last['version']} that their games "
            f"go on, but {len(lines)} of the values that void a journal or a save or refuse a client moved. Release it "
            f"as {needed}:\n" + "\n".join(f"  {line}" for line in lines)
        )
    back = way_back(last, now)
    if kept:
        return [f"{now['version']} goes on with the games, the saves and the clients of {last['version']}.", *back]
    head = f"{now['version']} ends the games in progress on {last['version']} and may not load its saves"
    if lines:
        return [f"{head}; moved since then:"] + [f"  {line}" for line in lines] + back
    return [f"{head}, though none of the compared values moved.", *back]


def page(lines):
    """What `compare` says as the release's page has it: the golden replays counted, not listed."""
    places = [i for i, line in enumerate(lines) if line.startswith("  fixtures/replays/")]
    replays = [lines[i] for i in places]
    if replays:
        # They are the last of what moved.
        count = (f"  {len(replays)} of the golden replays: the engine plays their commands differently, "
                 "or nothing shows that it does not")  # fmt: skip
        lines = lines[: places[0]] + [count] + lines[places[-1] + 1 :]
    return lines, replays


def main(arguments):
    parser = argparse.ArgumentParser(description="The version guard of a release.")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("show", help="this checkout's versions, as JSON")
    check = commands.add_parser("check", help="refuse a version that raises too little")
    check.add_argument("--last", type=Path, help="the last release's versions.json")
    options = parser.parse_args(arguments)
    try:
        now = tree(ROOT)
        numbers(now["version"])
        if options.command == "show":
            print(json.dumps(now, indent=1, sort_keys=True))
        elif options.last is None:
            print(f"{now['version']} is the first release: nothing to compare.")
        else:
            last = json.loads(options.last.read_text(encoding="utf-8"))
            lines, replays = page(compare(last, now))
            print("\n".join(lines))
            print("".join(f"{line}\n" for line in replays), end="", file=sys.stderr)
    except (Refused, OSError, ValueError, KeyError) as error:
        print(f"versions: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
