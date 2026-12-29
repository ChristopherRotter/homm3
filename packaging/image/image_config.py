#!/usr/bin/env python3
"""The archive's `server.toml` as the image and its compose example use it (E22 M3).

    packaging/image/image_config.py <server.toml> > <the image's>

The same file but for two settings, each replaced with the comment above it: in a container the
server listens on every address of the container, and the proxy it trusts is the compose file's
network. A setting that is not there exactly once is an error, so that the two files cannot drift.
"""

import sys
from pathlib import Path

# The network of compose.yaml (packaging/tests/test_image.py compares them): its IPv4 range, and the
# IPv6 one an operator may switch on there. A range nobody uses may be trusted.
NETWORKS = ["172.31.78.0/24", "fdb9:325b:eb35::/64"]

SETTINGS = {
    "bind": """\
# Every address of the container; who reaches it, the container's network decides. It speaks
# without encryption: on the internet only the TLS proxy may reach it, so publish no port of this
# container (compose.yaml does not).
bind = "0.0.0.0:7878"
""",
    "trusted_proxies": f"""\
# The proxy's network (compose.yaml, `networks`): whoever connects from it names each player's own
# address, which the limits count. So nothing but the proxy may be in it. The second range is for
# the network's IPv6, which compose.yaml leaves off.
trusted_proxies = [{", ".join(f'"{network}"' for network in NETWORKS)}]
""",
}

HEADER = """\
# The configuration of a server in a container (compose.yaml): the archive's `server.toml` with
# another `bind` and `trusted_proxies`. The lines marked TO DO are what a public server needs.
#
# Paths are taken from this file's folder, /opt/hommage-server in the container: a map or a scenario
# of yours is mounted beside it. `example.toml` there shows nearly all settings with their meaning.
"""


def comment_above(lines, at):
    """The first line of the comment that ends right above line `at`."""
    while at > 0 and lines[at - 1].startswith("#"):
        at -= 1
    return at


def configure(text):
    """`text` with the header and the two settings replaced."""
    lines = text.splitlines(keepends=True)
    for name, new in SETTINGS.items():
        found = [i for i, line in enumerate(lines) if line.startswith(f"{name} =")]
        if len(found) != 1:
            raise ValueError(f"`{name}` is set {len(found)} times, not once")
        start = comment_above(lines, found[0])
        lines[start : found[0] + 1] = [new]
    first = next((i for i, line in enumerate(lines) if not line.startswith("#")), None)
    if not first:
        raise ValueError("it does not begin with a comment")
    return HEADER + "".join(lines[first:])


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: packaging/image/image_config.py <server.toml>")
    try:
        sys.stdout.write(configure(Path(sys.argv[1]).read_text(encoding="utf-8")))
    except (OSError, ValueError) as error:
        sys.exit(f"image_config: {sys.argv[1]}: {error}")
