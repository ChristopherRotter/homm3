#!/usr/bin/env bash
# Whether a person must approve before a job of the environment `release` starts (E22 M3; the
# epic's decision 7):
#
#   packaging/release/environment.sh <owner/repository>
#
# GitHub creates an environment that a workflow names and nobody has set up, without any
# protection, and starts the job at once: a release would go out unasked. So release.yml asks this
# before the job that publishes, and that job asks again before it does anything. Exit code 0 only
# if the environment is there and requires a reviewer. It needs `gh` with a token that reads the
# repository's actions.
set -euo pipefail

repository=${1:?usage: packaging/release/environment.sh <owner/repository>}
settings="https://github.com/$repository/settings/environments"

fail() {
    echo "$*" >&2
    exit 1
}

environment=$(gh api "repos/$repository/environments/release" 2> /dev/null) ||
    fail "there is no environment \`release\` (or it cannot be read): create it with a required reviewer, $settings"
reviewers=$(jq '[.protection_rules[]? | select(.type == "required_reviewers") | .reviewers[]?] | length' <<< "$environment")
[ "$reviewers" -gt 0 ] ||
    fail "the environment \`release\` has no required reviewer, so nobody would be asked: add one, $settings"
branches=$(jq -r '.deployment_branch_policy | if . == null then "every branch may ask" else "only chosen branches may ask" end' <<< "$environment")
echo "the environment \`release\` asks a reviewer ($reviewers named; $branches)"
