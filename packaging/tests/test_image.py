"""The image's files (E22 M3): packaging/image/, what can be checked without docker.

    python3 -m unittest discover --start-directory packaging/tests
"""

import re
import sys
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
IMAGE = ROOT / "packaging" / "image"
sys.path.insert(0, str(IMAGE))

import image_config  # noqa: E402

SERVER = """\
# The archive's words.
#
#   ./h3-server server.toml

[server]
# Loopback.
# Two lines.
bind = "127.0.0.1:7878"

# public_url = "wss://h3.example.org"

# The proxy.
trusted_proxies = ["127.0.0.1"]

data = "data"

[content]
packs = "packs"
"""


class Image(unittest.TestCase):
    def test_the_configuration_differs_in_two_settings(self):
        text = image_config.configure(SERVER)
        value, before = tomllib.loads(text), tomllib.loads(SERVER)
        self.assertEqual(value["server"].pop("bind"), "0.0.0.0:7878")
        self.assertEqual(value["server"].pop("trusted_proxies"), [image_config.NETWORK])
        del before["server"]["bind"], before["server"]["trusted_proxies"]
        self.assertEqual(value, before)
        self.assertIn('\n# public_url = "wss://h3.example.org"\n', text)
        for gone in ("The archive's words", "Loopback", "Two lines", "# The proxy.\n"):
            self.assertNotIn(gone, text)

    def test_a_setting_that_is_not_there_once_is_an_error(self):
        for text in (SERVER.replace("bind", "bound"), SERVER + 'bind = "x"\n', "a = 1\n" + SERVER):
            with self.assertRaises(ValueError):
                image_config.configure(text)

    def test_the_archives_own_file(self):
        file = ROOT / "packaging/server/server.toml"
        text = image_config.configure(file.read_text(encoding="utf-8"))
        self.assertEqual(tomllib.loads(text)["server"]["trusted_proxies"], [image_config.NETWORK])
        self.assertRegex(text, r"(?m)^# public_url = ", "try-compose.sh and the operator change it")

    def test_the_compose_example_fits(self):
        text = (IMAGE / "compose.yaml").read_text(encoding="utf-8")
        self.assertEqual(re.findall(r"subnet: (\S+)", text), [image_config.NETWORK])
        version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
        version = version["workspace"]["package"]["version"]
        images = re.findall(r"(?m)^ +image: (\S+)$", text)
        self.assertEqual(images[0], f"ghcr.io/christopherrotter/homm3-server:{version}")
        self.assertRegex(images[1], r"^caddy:[0-9.]+-alpine@sha256:[0-9a-f]{64}$")
        # Only the proxy is reached from outside.
        ports = re.findall(r'(?m)^ +- "(\d+:\d+)"', text)
        self.assertEqual(ports, ["80:80", "443:443"])

    def test_what_the_image_is_made_from_is_pinned(self):
        text = (IMAGE / "Containerfile").read_text(encoding="utf-8")
        bases = re.findall(r"(?m)^FROM (\S+)", text)
        self.assertEqual(bases[-1], "scratch")
        for base in bases[:-1]:
            self.assertRegex(base, r"@sha256:[0-9a-f]{64}$")
        self.assertNotRegex(text, r"(?m)^(RUN|ADD) ")


if __name__ == "__main__":
    unittest.main()
