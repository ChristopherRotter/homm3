R='/home/claude/homm3/'
def ed(p,pairs):
    s=open(R+p,encoding='utf-8').read()
    for a,b in pairs:
        assert s.count(a)==1,(p,s.count(a),a[:70]); s=s.replace(a,b)
    open(R+p,'w',encoding='utf-8').write(s)
ed('docs/epics/E24-map-client.md',[("""T6d3 and T6d4's, T6c3b's visit, T6c4's, the ally's
hero, and the calls below that are other than the original's.
""","""T6d3 and T6d4's, T6c3b's visit, T6c4's and
the ally's hero.
""")])
ed('docs/epics/E24-design-m7.md',[
("""the samples at the effects' volume
  (no volume in `Cue::Effect`; the original's press at 64). Built at T9 (§7.89 to §7.91): the press""","""the samples at the effects' volume
  (no volume in `Cue::Effect`; the original's press at 64): the press's own since T9, §7.102. Built at T9 (§7.89 to §7.91): the press"""),
("""*Provisional:* the walk's terrain track asked before its last tile's visit (the
  original's after it).""","""The walk's terrain track, asked before its last tile's visit here, comes after
  it since T9, as the original's (§7.102)."""),
("""`hero_select`; seen in `gate-jump`'s local frames after the close). *Not built:* in that second""","""`hero_select`; seen in `gate-jump`'s local frames after the close). *Built since at T9 (§7.98), but
  for `MCL-STUB-212`'s one case:* in that second"""),
("""(M6's `hero::of`, `hero::quick` take an own
  garrison hero, its list frame on row 0, *provisional*)""","""(M6's `hero::of`, `hero::quick` take an own
  garrison hero, its list frame on row 0; none since T9, §7.97)"""),
("""- **Left:** the hero screen of an ally's garrison hero (mode 4 over the ally's portrait: play's
  hero screen is the viewer's, M6's);""","""- **Left:** the hero screen of an ally's garrison hero (mode 4 over the ally's portrait: play's
  hero screen is the viewer's, M6's; built at T9, §7.93);"""),
])
ed('docs/lanes/map-client/TRAPS.md',[("""- **A new worktree records only with `original-data/wine`** (E24 M7 T9): `rec` sets `H3_RUN` to the
  main checkout's, the harness still looks under its own tree: symlink it (gitignored).
""","")])
p='docs/lanes/map-client/sub2/HANDOFF.md'
s=open(R+p,encoding='utf-8').read()
a=s.index("- **The harness:** play's town games"); b=s.index("- **Original data:** staged")
s=s[:a]+"""- **The harness:** a recording needs `clients/capture/setup.sh` and a ballast for the game's disk
  check (the lane's TRAPS), play and ours `cargo build --release -p h3-map-client`, play `xdotool`
  and `x11-utils`. `h3map.py town` records the town screen's stills (the runbook's "The town screen's
  stills"; about 25 s a still), a sequence costs about 125 ms a millisecond: one `--only` a run.
"""+s[b:]
s=s.replace("(`town-frames --only <id>`, all in `drawn`)","(all in `drawn`)")
open(R+p,'w',encoding='utf-8').write(s); print(len(s.encode()))
p='docs/lanes/town/QUEUE.md'
s=open(R+p,encoding='utf-8').read()
m="## Inbox\n\n"; assert s.count(m)==1
s=s.replace(m,m+"""- 2026-12-23 (`map-client-sub2`, E24 M7 T9, `map-client/e24-m7-t9`; **a fact asked of the engine, small,
  with your next protocol step; nothing blocks**): **the order of a player's town list** (`MCL-STUB-216`,
  MCL-Q38 (a), design-m7 §7.92), as `hero_list` tells the heroes' (GAM-HER-003). The original's list
  (the player record's +0x40): at the new game the towns by their entrances' tiles, level by level, row
  by row (`setup_towns` 0x4CAA70), a town taken later at its end (`town_change_owner` 0x4C61E0), closing
  over one lost (`town_remove_from_owner` 0x5BE2D0). The client orders by the tiles alone
  (`h3_map_view::engine::viewer_towns`), so a town taken moves from the end to its tile's place at the
  next view. Needed: the list kept per player and the viewer's own told in its observation. Beside it,
  for your review, `cross-lane` (the user, 2026-12-22): TWN-VEW-009, an ally's hero on a town's bars
  told with the town screen's facts (`town/screen.rs`; §7.93), and a test of the guild's book sold to
  an ally's visitor (`tests/book.rs`).

""")
open(R+p,'w',encoding='utf-8').write(s)
