# Reviewer: E24 M7 T6e1 and T6e2 (merged as #1741 and #1762), read-only

Checkout `/home/claude/wt-left` for reading (another worker edits it: read with `git show
b500055c5:<path>` or `git diff`, never write there, run no cargo, no Wine, no git write).

Review the two pull requests' code as a fresh reviewer: `git log --oneline --first-parent` finds the
merges 7d5d2a8eb (#1762) and #1741's; diff each against its first parent, clients/ and docs/ only.
Design-m7 §7.64 to §7.72, design-m8 §8.25 (another player's turn), `docs/06-security.md` for what a
client may show. Look for real defects in this order: (1) play sending a command the original would
not, not sending one it would, or state left wrong after a refusal, a cancel (`Hosted::cancel`), a
close by key against by mouse, a server's kept message, a switch of town; (2) facts shown that the
engine did not give, or stale after a purchase or hire (resource bar, bars, the map at the close,
the hero list, the boat); (3) a hot seat, an ally's town, another player's turn; (4) the dialogs'
keys, held right presses, cursor, timers (`due()`), samples (`sounds()`); (5) harness and tests that
pass without testing what they say; (6) a claim in the docs the code does not keep. Check a claim
about the original in the executable with `python3 scripts/exe.py` when a finding rests on it.

Report at most 12 findings, most severe first, each: id (T6E-1 …), file:line, the concrete case
(input, state) and what goes wrong, what the original does with its address or recording if it
matters, the smallest fix, and how sure you are (confirmed by reading both sides, or suspected).
No style remarks. Say which parts you did not read.
