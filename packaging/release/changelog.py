#!/usr/bin/env python3
"""A release's entry in CHANGELOG.md, for its notes (E22 M3).

    packaging/release/changelog.py <version> [--dated]

Prints the text below `## <version> (…)`. Fails if there is no such heading, or more than one, or
nothing below it; with `--dated` also unless the heading holds the day of the release,
`## 0.1.0 (2026-12-31)`.
"""

import re
import sys
from pathlib import Path

CHANGELOG = Path(__file__).resolve().parents[2] / "CHANGELOG.md"


def entry(text, version, dated=False):
    """The text of `version`'s entry; `ValueError` says what is wrong with it."""
    sections = re.split(r"^## +", text, flags=re.MULTILINE)[1:]
    found = [section for section in sections if re.match(re.escape(version) + r"(?![0-9.])", section)]
    if len(found) != 1:
        raise ValueError(f"CHANGELOG.md has {len(found)} entries for {version}, not one")
    heading, _, body = found[0].partition("\n")
    if not body.strip():
        raise ValueError(f"CHANGELOG.md says nothing about {version}")
    if dated and not re.fullmatch(re.escape(version) + r" \([0-9]{4}-[0-9]{2}-[0-9]{2}\)", heading.strip()):
        raise ValueError(f"CHANGELOG.md: `## {heading}` has no date: `## {version} (2026-12-31)`")
    return body.strip()


if __name__ == "__main__":
    arguments = [a for a in sys.argv[1:] if a != "--dated"]
    if len(arguments) != 1:
        sys.exit("usage: packaging/release/changelog.py <version> [--dated]")
    try:
        print(entry(CHANGELOG.read_text(encoding="utf-8"), arguments[0], "--dated" in sys.argv[1:]))
    except (OSError, ValueError) as error:
        sys.exit(str(error))
