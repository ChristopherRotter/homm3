P='/home/claude/homm3/docs/lanes/map-client/sub2/HANDOFF.md'
s=open(P,encoding='utf-8').read()
def rep(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:70]); s=s.replace(a,b)
a=s.index("- **2026-12-22, M7's rest in parallel**"); b=s.index("- **2026-12-21 (night) to 22, M7 T6e2")
s=s[:a]+"""- **2026-12-21 (night) to 22, M7 T6e2 and `MCL-STUB-208`** on `map-client/e24-m7-t6e2`, taken whole by
  the user: one worker recorded, drew and played the town's Tavern and laid the University out
  read-only on another player's turn; the lead re-ran M6's map Tavern and built MCL-Q313 (c).
"""
rep('(the user: "in parallel with subagents, you only\n  coordinate"; then, of the audit\'s known differences: "build them like the original"). First T6e3,\n  T6e4,',
 '(the user: "in parallel with subagents, Opus 5.6\n  everywhere, you only coordinate"; then the audit\'s known differences built like the original). T6e3,\n  T6e4,')
# the sequences' lines, shorter
a=s.index("- **M6's dialogs' sequences** (since T6d2)"); b=s.index("- **The Thieves' Guild's stills** (since T6b2)")
s=s[:a]+"""- **The town screen's sequences** (the runbook's "The town screen's sequences"): the original's by
  `h3map.py town-frames --only <id>` (two to four minutes each under Wine), ours by
  `drawn_town_sequences` and, with play's facts, `played_town_sequences` (seconds each, no Wine).
  With a wrinkle: `hall-<id>` ask the engine for the hall's facts and the build; `tavern-*` need the
  situation's `tavern = true` and `setup.sh` with `H3_VIDEOS` naming `tavern-videos.vid` (the TRAPS);
  the replay takes the kept armies, experience and level-up offers of `hero-screen`, `hero-right`,
  `castle-upgrade`, `dungeon-levels`, `castle-morale` into its engine game (§7.52, §7.53).
- **The town events' sequences:** `h3map.py frames --only <id> --no-check` of `seat-town-event`,
  `-many`, `-start` and `turn-town-visit` (three to eight minutes each under Wine, nothing compiling
  beside: the TRAPS), then `frames --reuse --only <id>` after each change of the viewer (seconds).
- **Play's town games** (`clients/map/games/town-*.window.txt`, `h3play.py run` on the release build;
  each names its situation at its head; the runbook's "A game by hand in play"): about a minute each,
  the whole `town-game` (`game-play`, to day 9) about 25; `rclick`, `rdown` and `rup` for the right
  button; `town-events` with `--humans 0` (a single game).
"""+s[b:]
open(P,'w',encoding='utf-8').write(s)
print(len(s.encode()))
