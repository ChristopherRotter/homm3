#!/usr/bin/env python3
"""The text of SOURCE.txt: where the source of a program handed out in binary form is (E22 M1 T4;
GPL version 3, section 6).

    packaging/source.py --target x86_64-unknown-linux-musl --release v0.1.0 --out SOURCE.txt
    packaging/source.py --target x86_64-unknown-linux-musl --out -

With `--release TAG` the binary belongs to that release of the repository, whose assets hold the
complete source beside it as `hommage-<version>-source.tar.gz`: the release workflow attaches it, or
the text is not true. Without, the text says that the build is a trial and has no such archive.

The commit is git's HEAD and the version the manifest's, unless `--commit` and `--version` name
them. A checkout with local changes says so, and is refused for a release. Python 3.11 or later.
"""

import argparse
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import notices

REPOSITORY = "https://github.com/ChristopherRotter/homm3"


def text(data, program, target, version, commit, release=None, changed=False):
    """SOURCE.txt; its first line names the build and one indented line of its own the commit."""
    facts = data["program"][program]
    if target not in facts["targets"]:
        raise notices.Problem(f"no target of {facts['package']}: {target}")
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise notices.Problem(f"not a whole commit id: {commit}")
    if release and changed:
        raise notices.Problem("a release is not built from a checkout with local changes")
    out = [f"HoMMage {program} {version} for {target}"]
    out += ["An unofficial rules engine for Heroes III.", ""]
    out += [*notices.statement(data), ""]
    out += notices.paragraphs(
        "You may have its complete source, change it, and pass both on under version 3 of that "
        "licence. The source of this very build is the commit"
    )
    out += [
        "",
        f"    {commit}",
        "",
        f"of {REPOSITORY}, with the scripts that build it (packaging/).",
    ]
    if release:
        out += [
            "",
            *notices.paragraphs(
                f"It lies beside this package, in the release {release}, with the sources of the "
                f"libraries built in, as hommage-{version}-source.tar.gz:"
            ),
        ]
        out += ["", f"    {REPOSITORY}/releases/tag/{release}", ""]
        out += notices.paragraphs(
            "It stays there for as long as the package does. Who passes the package on owes the "
            "source too (section 6 of the licence): pass that file on with it."
        )
    else:
        out += [
            "",
            *notices.paragraphs(
                "This is a trial build and belongs to no release: no archive of its source lies "
                "beside it. Who passes it on owes the source too (section 6 of the licence), the "
                "libraries' with it."
            ),
        ]
    if changed:
        out += [
            "",
            *notices.paragraphs(
                "LOCAL CHANGES: it was built from a changed copy of that commit, whose source is "
                "not there."
            ),
        ]
    out += ["", "Each source by itself:", ""]
    out += ["- the program, at this commit:", f"  {REPOSITORY}/archive/{commit}.tar.gz"]
    out += notices.wrap(
        "the Rust packages: Cargo.lock names each one built in with its version and checksum, "
        "NOTICES.txt with its licence and home; its source is",
        "- ",
    )
    out.append("  https://static.crates.io/crates/NAME/NAME-VERSION.crate")
    channel = data["rust"]["channel"]
    parts = [(f"Rust's standard library {channel}", data["rust"]["archive"])]
    for component in data["component"]:
        if notices.applies(component, target):
            name = f"{component['name']} {component.get('version', '')}".rstrip()
            name += component.get("apart", "")
            parts.append((name, component.get("archive", component["source"])))
    for name, url in parts:
        out += [*notices.wrap(f"{name}:", "- "), f"  {url}"]
    return "\n".join(out) + "\n"


def git(*arguments):
    return subprocess.run(
        ("git", *arguments), cwd=notices.ROOT, check=True, capture_output=True, text=True
    ).stdout.strip()


def main(arguments):
    parser = argparse.ArgumentParser(prog="source.py", description=__doc__.split("\n\n")[0])
    parser.add_argument("--bin", default="server", help="the program: server (default) or client")
    parser.add_argument("--target", required=True, help="the target's triple")
    parser.add_argument("--release", help="the release's tag")
    parser.add_argument("--commit", help="the commit built (git's HEAD)")
    parser.add_argument("--version", help="the version (the manifest's)")
    parser.add_argument("--out", required=True, help="the file to write, `-` for standard output")
    options = parser.parse_args(arguments)
    data = tomllib.loads(notices.DATA.read_text("utf-8"))
    if options.bin not in data["program"]:
        parser.error(f"no program {options.bin}: {', '.join(data['program'])}")
    manifest = tomllib.loads(
        (notices.ROOT / data["program"][options.bin]["manifest"]).read_text("utf-8")
    )
    version = options.version or manifest["workspace"]["package"]["version"]
    commit = options.commit or git("rev-parse", "--verify", "HEAD")
    # A commit named by the caller is the caller's word: no checkout is compared.
    changed = not options.commit and bool(git("status", "--porcelain", "--untracked-files=no"))
    result = text(data, options.bin, options.target, version, commit, options.release, changed)
    if options.out == "-":
        sys.stdout.write(result)
    else:
        Path(options.out).write_text(result, encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except notices.Problem as problem:
        print(f"source: {problem}", file=sys.stderr)
        sys.exit(1)
