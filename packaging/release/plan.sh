#!/usr/bin/env bash
# The checks before a release's builds (E22 M3; `.github/workflows/release.yml`, job `plan`):
#
#   packaging/release/plan.sh <version> [--publish] [--out DIR]
#
# Always: the version is three numbers and the one both Cargo.toml and clients/Cargo.toml say, no tag
# and no release has it, the changelog has an entry for it, and it is high enough for what moved
# since the last release (versions.py). What is only a warning without --publish, since a trial may
# come before it: the commit is master's and unchanged, CI has verified this very code
# (ci-green.sh), the changelog's entry has its date, SECURITY.md no longer says that there are no
# releases, the names a client leaves on a player's machine are decided, and the environment
# `release` asks a person first (environment.sh).
#
# It names every problem, not only the first, exits with 1 if there is one, and writes into DIR
# (default target/release-plan) versions.json, this release's for the next one's check, and
# upgrade.txt, what the release means for the last one's hosts.
#
# It reads GitHub with `gh` (GH_TOKEN; repository and branch: GITHUB_REPOSITORY, GITHUB_REF) and
# writes nothing there.
set -euo pipefail

version=
publish=
out=
while [ $# -gt 0 ]; do
    case "$1" in
        --publish) publish=1 ;;
        --out)
            [ $# -ge 2 ] || { echo "plan: --out needs a directory" >&2; exit 2; }
            out=$2
            shift
            ;;
        -*) echo "plan: unknown option $1" >&2; exit 2 ;;
        *)
            [ -z "$version" ] || { echo "plan: one version at a time" >&2; exit 2; }
            version=$1
            ;;
    esac
    shift
done
[ -n "$version" ] || { echo "usage: packaging/release/plan.sh <version> [--publish] [--out DIR]" >&2; exit 2; }
repository=${GITHUB_REPOSITORY:?the repository, as owner/name}

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
cd "$root"
out=${out:-target/release-plan}
mkdir -p "$out"

# A line for the log, and on GitHub an annotation of the run. The text comes from the scripts here
# and from checked input alone; a line break in it would begin another command.
problems=0
problem() {
    echo "::error title=Release::${1//$'\n'/%0A}"
    problems=$((problems + 1))
}
before_publishing() {
    if [ -n "$publish" ]; then
        problem "$1"
    else
        echo "::warning title=A release would stop here::${1//$'\n'/%0A}"
    fi
}
good() {
    echo "ok: $1"
}

# Everything below uses the version in names and addresses: nothing goes on without its form.
if ! [[ $version =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    problem "not a release's version: three numbers, as 0.1.0"
    exit 1
fi
commit=$(git rev-parse --verify HEAD)
echo "homm3 $version from $commit${publish:+, to be published}"

for manifest in Cargo.toml clients/Cargo.toml; do
    here_version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' "$manifest")
    if [ "$here_version" = "$version" ]; then
        good "$manifest says $version"
    else
        problem "$manifest says $here_version, not $version: raise it in a pull request first"
    fi
done

if [ -z "$(git status --porcelain --untracked-files=no)" ]; then
    good "no local changes"
else
    before_publishing "this checkout has local changes"
fi

# A release that was published keeps its name for good, also after its tag or itself is gone from
# the list: a tag with a release, a tag alone and a release alone all count. Drafts are not
# visible to a token that only reads; publish.sh looks for them.
tags=$(gh api --paginate "repos/$repository/git/matching-refs/tags/v" --jq '.[].ref')
releases=$(gh api --paginate "repos/$repository/releases?per_page=100" \
    --jq '.[] | select(.draft | not) | .tag_name')
if grep -qxF "refs/tags/v$version" <<< "$tags" || grep -qxF "v$version" <<< "$releases"; then
    problem "v$version exists already"
else
    good "v$version is new"
fi

if entry=$("$here/changelog.py" "$version" 2>&1); then
    good "CHANGELOG.md has an entry"
    if ! "$here/changelog.py" "$version" --dated > /dev/null 2>&1; then
        before_publishing "CHANGELOG.md: the entry for $version has no date yet"
    fi
else
    problem "$entry"
fi

if tr -s '[:space:]' ' ' < SECURITY.md | grep -qi 'no releases yet'; then
    before_publishing "SECURITY.md says that there are no releases yet: say which releases get fixes"
else
    good "SECURITY.md speaks of releases"
fi

# E22's decision 4: before a client is published. A later name strands its players' folders and links.
names=$(grep -oE '^#{3,4} (Q2|CLT-Q190) ' docs/OPEN-QUESTIONS.md | grep -oE '[A-Z][A-Z0-9-]*' | paste -sd ' ' || true)
if [ -n "$names" ]; then
    before_publishing "docs/OPEN-QUESTIONS.md: the names a published client keeps are not decided ($names)"
else
    good "the names are decided"
fi

# The last release: the highest version among the published ones.
last=$(grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' <<< "$releases" | sort -V | tail -n 1 || true)
"$here/versions.py" show > "$out/versions.json"
against=()
if [ -n "$last" ]; then
    rm -f "$out/last.json"
    if gh release download "$last" --repo "$repository" --pattern versions.json --output "$out/last.json"; then
        against=(--last "$out/last.json")
    else
        problem "the last release, $last, has no versions.json to compare with"
        against=(--none)
    fi
fi
if [ "${against[*]}" != --none ]; then
    if "$here/versions.py" check "${against[@]}" > "$out/upgrade.txt" 2> "$out/refused.txt"; then
        good "$(head -n 1 "$out/upgrade.txt")"
    else
        problem "$(cat "$out/refused.txt")"
    fi
    rm -f "$out/refused.txt"
fi

if [ "${GITHUB_REF:-}" = refs/heads/master ]; then
    good "the branch is master"
else
    before_publishing "a release is made from master, not from ${GITHUB_REF:-a branch without a name}"
fi

if verified=$("$here/ci-green.sh" "$repository" 2>&1); then
    good "$verified"
else
    before_publishing "$verified"
fi

if guarded=$("$here/environment.sh" "$repository" 2>&1); then
    good "$guarded"
else
    before_publishing "$guarded"
fi

if [ "$problems" -gt 0 ]; then
    echo "plan: $problems problem(s), nothing is built" >&2
    exit 1
fi
