#!/usr/bin/env bash
# Whether CI has verified the code of this checkout's commit (E22 M3):
#
#   packaging/release/ci-green.sh <owner/repository>
#
# CI verifies each state of the code once and records its fingerprint as the commit status
# `verified (ubuntu-24.04)`, on the head of a pull request or on master (.github/workflows/ci.yml,
# jobs `plan` and `record`), so a commit of master often has none of its own. This looks where CI
# does: on the commit, on the last ten of its branch, and on the pull requests those merged. Only
# a status CI itself wrote counts, not one from a person or a sandbox (scripts/verify-once.sh takes
# those too). It needs `gh` with a token that reads statuses and pull requests, and ten commits of
# history.
set -euo pipefail

repository=${1:?usage: packaging/release/ci-green.sh <owner/repository>}
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$root"
context="verified (ubuntu-24.04)"
code=$(scripts/verify-once.sh engine --fingerprint)
[[ $code =~ ^[0-9a-f]{40}$ ]] || { echo "no fingerprint of the code: $code" >&2; exit 1; }

# Whether CI recorded this code on commit `$1`.
recorded() {
    local count
    count=$(gh api "repos/$repository/commits/$1/statuses?per_page=100" --jq "[.[]
        | select(.context == \"$context\" and .state == \"success\"
                 and .description == \"code $code\"
                 and .creator.login == \"github-actions[bot]\")] | length") || return 1
    [ "$count" -gt 0 ]
}

for commit in $(git rev-list --first-parent -n 10 HEAD); do
    merged=$(gh api "repos/$repository/commits/$commit/pulls" --jq '.[].head.sha' || true)
    for candidate in $commit $merged; do
        if recorded "$candidate"; then
            echo "CI verified this code (fingerprint $code, on $candidate)"
            exit 0
        fi
    done
done
echo "CI has not verified this code (fingerprint $code): wait for its run on master, or start one by hand (the workflow CI)" >&2
exit 1
