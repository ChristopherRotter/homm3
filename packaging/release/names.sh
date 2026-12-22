#!/usr/bin/env bash
# Are the names a published client leaves on a player's machine decided (E22's decision 4: before a
# client is published)? A later name strands its players' folders and links.
#
#   packaging/release/names.sh [<docs>]
#
# The user's answer decides them: Q2 (the project's name) and CLT-Q190 (the links' scheme, the
# player's folder). A question stands under a heading of its own in OPEN-QUESTIONS.md while it is
# open; answered, its entry `- *(<where>, <id>; <when>)* …` stands in an archive
# (adr/answered-questions.md, lanes/*/QUESTIONS-ANSWERED.md). One that is in neither place was
# renamed or lost, and says nothing about an answer.
#
# Exit code 0: decided. 1: one is open, or cannot be found. 2: the check itself is broken: no file
# of questions, or neither id anywhere. What is wrong goes to standard output, a line each.
set -euo pipefail

docs=${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/docs}
questions=$docs/OPEN-QUESTIONS.md
if [ ! -f "$questions" ]; then
    echo "no file $questions: packaging/release/names.sh looks in the wrong place"
    exit 2
fi

ids=(Q2 CLT-Q190)
open=()
lost=()
for id in "${ids[@]}"; do
    if grep -qE "^#{3,4} $id " "$questions"; then
        open+=("$id")
    elif ! grep -qsE "^- \*\(([^)]*[ (])?${id}[,;) ]" \
        "$docs/adr/answered-questions.md" "$docs"/lanes/*/QUESTIONS-ANSWERED.md; then
        lost+=("$id")
    fi
done
if [ ${#lost[@]} -eq ${#ids[@]} ]; then
    echo "neither open nor answered: ${lost[*]}; packaging/release/names.sh asks for questions that are not there"
    exit 2
fi
[ ${#open[@]} -eq 0 ] || echo "the names a published client keeps are not decided: ${open[*]} (OPEN-QUESTIONS.md)"
[ ${#lost[@]} -eq 0 ] || echo "neither open nor answered: ${lost[*]}, about the names a published client keeps"
[ $((${#open[@]} + ${#lost[@]})) -eq 0 ]
