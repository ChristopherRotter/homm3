import re
P='/home/claude/homm3/docs/epics/E24-map-client.md'
s=open(P,encoding='utf-8').read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a[:80])
    s=s.replace(a,b)

# the status paragraph
rep("""the user); **M5 closed** (2026-12-05, T8: five hand tests on the user's machine, the review
list accepted); each lane's and sub-lane's next task in its `QUEUE.md`.
""","""the user); **M5 closed** (2026-12-05, T8: five hand tests on the user's machine, the review
list accepted); **M7 built** (2026-12-23, T9: its known differences made the original's; open: the
user's hand test, one item that waits for E31); each lane's and sub-lane's next task in its `QUEUE.md`.
""")
# M7's section
rep("""the army's exchange and split on the bars, the hero screen); the inbox's
  notes for them (this sub-lane's queue). **Not in M7:** the Castle Gate (E09's increment 8: its
  click keeps a notice until the engine builds it; the Grail's building joined T6a once E09 T83
  built it, the user, 2026-12-09), the Kingdom
  Overview (unplaced, M6 T0), a siege (the battle client's), live play (M8).
""","""the army's exchange and split on the bars, the hero screen); the inbox's
  notes for them (this sub-lane's queue). **Not in M7:** the Kingdom Overview (unplaced, M6 T0), a
  siege (the battle client's), live play (M8); the Grail's building and the Castle Gate, left out at
  T0, joined it once the engine had them (T6a, T6e4; the user).
""")
rep("""§7.86, protocol v158); left: the user's hand test of the last kit `m7c` (M7 closes when it
  passes). Done tasks in
  full:""","""§7.86, protocol v158); T9 the review list's known differences made the original's (the user,
  2026-12-22: thirteen items and the nine never compared; four workers, `cross-lane` town and
  server) **done** but for item 13 2026-12-23 (the log's four "M7 T9" entries): the press, design
  §7.89 to §7.92 (the buttons the mouse holds, boxes by their buttons, a show's wait for its sound,
  the town list by the towns' tiles: MCL-Q38 (a), `MCL-STUB-216`); an ally's hero, §7.93 to §7.96
  (his bars, his garrison hero's screen, the guild's book, his visit's boxes: TWN-VEW-009, protocol
  v162, MCL-Q325 (b), Q330, Q331, `MCL-STUB-219` to `-221`); the comparisons, §7.97 to §7.101
  (MCL-Q334, Q335); the press's volume and the terrain's track, §7.102; fifteen recordings exact;
  **left:** the user's hand test of the last kit `m7c` (M7 closes when it passes), item 13 (a
  computer's style in the Thieves' Guild, MCL-Q310: waits for E31's, `TWN-STUB-18`), the split
  dialog's typed digits (the queue). Done tasks in
  full:""")

# the review list
a=s.index("**M7's** (queued for its closure, T8).")
b=s.index("**M8's** (queued for its closure, T9;")
L=s[a:b]
items=re.split(r'\n(?=- )',L)
head,items=items[0],[i.strip('\n') for i in items[1:]]
print(len(items))
key=lambda t:[i for i,x in enumerate(items) if x.startswith(t)]
def one(t):
    k=key(t); assert len(k)==1,(t,k); return k[0]
gone=["- The town's Tavern and the University on","- The market's windows over","- The Castle Gate (M7","- The review's fixes (M7's","- The Upgrade's offers told",
"- A build's visit (M7 T7c1","- The town-only windows drawn","- The hall's popup and its","- The town screen's closure fixes","- The panel's picture after","- The garrison hero's hero screen","- A specialist's Upgrade"]
G=[one(t) for t in gone]
new={
"- The press sample and":"""- A show's wait for its sound (M7 T9, *provisional*, not recorded; design §7.91): the recordings run
  silent, so it is the code's, heard once in play. The entry's other points, the press's volume, the
  held buttons, the Transformer's sound and the walk's terrain track, built as the original's
  (§7.89 to §7.91, §7.102).""",
"- A turn's first selection":"""- A turn's first selection (M7 T8b; design §7.63, §7.97): a new game with no hero selects the player's
  own first town, the original the game's first, whoever's (read; **MCL-Q334**).""",
"- The town screen in play":"""- The town screen in play (M7 T3a1, *provisional*; design §7.20): `town::shown::TownShown` (the
  facts the drawing and the model read, a still's or the view's), `town::played`, `h3-map-view`'s new
  dependency `h3-towns` (the engine's derivations); `town_screen::Kit` shared with `town-frames`;
  `town_play` hosted as a `dialogs::Dialog` (`busy`, `music` new); the timeline's `town_asked` and
  `close_town` (`Closing::select`); `Notice::TownWindow`'s text (the client's words). Built as the
  original's since: the heroes' own portraits and the list's order (§7.92; a town taken later
  `MCL-STUB-216`), presses, OK boxes and the input a switch holds up (§7.89, §7.90), the right button
  (§7.62), the learning at a switch (§7.56), no track asked at the close (§7.63).""",
"- The town screen's heroes' moves":"""- The town screen's heroes' moves in play (M7 T3b2b, *provisional*; design §7.24): the close's
  `TownAfter` from the engine's views at the opening and the close (`engine::town_after`), given
  at every town screen's close; a come hero's facing and sleep the original's since T8b and T8c
  (§7.63, §7.64); play's ids noting a come hero as the newest map hero on its tile; a refused
  heroes' move's box in play by the error's name.""",
"- The fort's window and":"""- The fort's window and the guild in play (M7 T5d1, *provisional*; design §7.35): no spell book's
  offer in an ally's town (the engine sells an ally's visitor nothing, TD-11; the original offers it;
  the user's, R1), an ally's visitor of an own town offered it as the original's (§7.94); the guild's
  spells the engine's draw, the fort's rows' groups from the viewer's own generator seeded by the
  time, a refused purchase told with the guild opened all the same.""",
"- The hires in play":"""- The hires in play (M7 T5d2, *provisional*; design §7.36): M6's recruit dialog split from its
  session (`recruit_play::Recruit`, the map's `Hosted` around it) and hosted by the town screen,
  its cards stepped at the screen's shared deadline from the viewer's own generator seeded by the
  time; a town's dialog closed after a purchase by the engine (MCL-Q308, §7.56); a horde's `Recruit`
  tried before its level's dwelling (the replay's order); no room its box, the dialog staying open
  (§7.63), any other refusal or a dialog that does not lay out told in the report only.""",
"- The town-only windows in play":"""- The town-only windows in play (M7 T6a4, *provisional*; design §7.40): the Blacksmith's Buy
  tested on the view (as the book's offer), its facts after a purchase at its box's close; the
  Skeleton Transformer's work sent at Cancel (the original converts at Convert; the user's, R2) as
  the engine's commands in the agent's order (each given slot transformed in place, then the stacks
  gathered and placed, a `Split` exchanging two stacks of one creature).""",
"- The Thieves' Guild (M7":"""- The Thieves' Guild (M7 T6b3 and T6b4, *provisional*; design §7.43, §7.44): the layout's
  `[thieves]` format, the window's facts' shape and the client's ids for the fill's id −1 items
  (`town::thieves`); in play the Den's window asked at its box's close and hosted over the map
  (`thieves_play`), a fact the view lacks closing it (told in the report). A computer's style is
  still an empty line: MCL-Q310, T9's item 13, waits for the engine (`TWN-STUB-18`, E31's).""",
"- M6's dialogs over the town":"""- M6's dialogs over the town screen (M7 T6d3 and T6d4, *provisional*; design §7.52 to §7.55): the
  replay's engine game begun with the kept facts (the replay host alone); a level given at once laid
  out from the view after the command; `close_levels`' default kept only for a level-up the screen
  could not lay out and for a screen that did not open. The luck under the Hourglass, the selection
  after a held window, a disabled Dismiss and two level-ups in a row the original's, §7.97; the
  Upgrade's offer the engine's, §7.85, its price on another player's turn the viewer's own treasury's
  (**MCL-Q335**).""",
"- A hero's visit at the opening":"""- A visit's boxes (M7 T3a2; design §7.21): each to the player it is for, built as the original's, §7.84
  and §7.95 (MCL-Q325 (b)); left: a hot seat's ally's hero in a town an event builds in
  (`MCL-STUB-219`).""",
"- A building's visit at a town":"""- A building's visit at a town event's build (M7 T6c3b, *provisional*; design §7.48), the recordings'
  replay alone (play reads the engine's events, §7.49): the hero's marks and spell points not
  weighed, the Academy's experience its record's (the hero's Learning not applied), no garrison hero
  read; a timed event's box adding its resources as it opens (`Told::Before`).""",
"- The town events' boxes (M7 T6c3a":"""- The town events' boxes (M7 T6c3a, *provisional*; design §7.47, `town::events::EventTowns`), the
  recordings' replay alone too: the Grail's building never forbidden (it changes no box, §7.63); a
  standard set's level-2 dwelling not drawn (the situations' sets are chosen ones).""",
"- The town events' boxes in a single":"""- The town events' boxes in a single game (M7 T6c3b, *provisional*; design §7.48): the start's
  selection the original's since T8b (§7.63); the first box adding no resources when the facts were
  read under it (`Told::Before`, `turn-town-visit`'s adds none).""",
"- An ally's hero visiting":"""- An ally's hero on the bars (M7 T8, R3-3, and T9; design §7.93 to §7.96): a visitor's quick view and
  stacks' dialogs, the guild's book for him, an ally's garrison hero's screen built as the original's.
  Not so: that screen changes nothing (**MCL-Q330**, `MCL-STUB-221`) and its Quest Log opens nothing
  (**MCL-Q331**, `MCL-STUB-220`). Not recorded: the close selects no hero for an ally's visitor.""",
}
for t,v in new.items():
    items[one(t)]=v
def sub(t,a,b):
    i=one(t); assert items[i].count(a)==1,(t,items[i].count(a),a); items[i]=items[i].replace(a,b)
sub("- The town screen's boxes (M7 T2c2a","""with the week's total the kept cell's; the
  Statue's and the Legion's shares none until T3 takes the engine's `GrowthInputs`)""","""with the week's total the kept cell's; the
  Statue's and the Legion's shares the engine's since §7.56)""")
sub("- The bars' selection, Space","""every bar the screen player's: the owner tests not built)""","""the owner tests since §7.30 and §7.93)""")
sub("- The bars' selection, Space","""the end at +250, inputs during it refused)""","""the end at +250, inputs during it queued since T9, §7.89)""")
sub("- The hall over the town screen","""the town's hover at the hall's end only where the mouse moved;""","""the town's hover at the hall's end only where the mouse moved (a button's release moves it, §7.89);""")
for i in sorted(G,reverse=True): del items[i]
head="""**M7's** (queued for its closure, T8). Read with the user 2026-12-16 (design §7.63): the list accepted,
R1 and R2 each by itself, R3 to R9 fixed (T8b, R6). Its known differences built as the original's at
T9 (2026-12-22 to 23, design §7.89 to §7.102). What is *provisional* below is inner structure, or
was never recorded; no known difference is.

- **Settled, their entries gone:** the closure's fixes, the hall's keys and held popup, the panel's
  picture after a build, a build's visit, the town-only windows' keys and right presses, the garrison
  hero's list frame (§7.97); the town's Tavern, the University, the market, the Castle Gate and the
  review's fixes of 2026-12-22 (§7.97 to §7.99); a specialist's Upgrade and the offers told (§7.85).
- **Other than the original's by the user's word:** an ally's visitor served by none of an own town's
  trades (E10 decision 24) and by its Castle Gate only in the original's profile (`TWN-QUIRK-29`), no
  book in an ally's town (R1), the Transformer at Cancel (R2), and MCL-Q302, Q306, Q309 (b), Q313 (c),
  Q314 (b), Q320 (b), Q321 (a), Q326 (a) (`docs/lanes/map-client/QUESTIONS-ANSWERED.md`).
- **Held by a question:** MCL-Q301 (the Mana Vortex's first second), Q330, Q331, Q334, Q335; **by a
  stub:** `MCL-STUB-212` (a sent hero's old arrows on the map), `-216`, `-219`, `-220`, `-221`.
- **Left to build:** a computer's style in the Thieves' Guild (T9's item 13) and, found at T9's join, on
  no list before: the split dialog over the town screen takes no typed digits
  (`town_play::input_of`), as the original's and the army dialog's do (the queue).

The entries:"""
s=s[:a]+head+"\n\n"+"\n".join(items)+"\n\n"+s[b:]
open(P,'w',encoding='utf-8').write(s)
