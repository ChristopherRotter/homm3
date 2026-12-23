D='/home/claude/homm3/docs/lanes/map-client/sub2/'
q=open(D+'QUEUE.md',encoding='utf-8').read()
ar=open(D+'QUEUE-ARCHIVE.md',encoding='utf-8').read()
i0=q.index("### E24 M7 T6e and T8"); i1=q.index("### E24 M7 T9"); i2=q.index("## Inbox"); 
t68=q[i0:i1].rstrip('\n'); t9=q[i1:i2].rstrip('\n'); inbox=q[i2+len("## Inbox"):].strip('\n')
j=t9.index("13. **The Thieves' Guild's style"); j2=t9.index("12 and 13 are the user's answers")
item13=t9[j:j2].rstrip('\n')
moved="""## Done 2026-12-23 (M7 T6e, T8 and T9, but for what `QUEUE.md` keeps; T9's record: the log's four "M7 T9" entries, design §7.89 to §7.102; its item 8 void since MCL-Q321 (a))

"""+t68+"\n\n"+t9[:j].rstrip('\n')+"\n\n"+t9[j2:]+"""

## The inbox's finished items (moved 2026-12-23, M7 T9: `hero_looks` read by the bars since item 4; the town screen opens no meeting: the exchange screen's one caller is `visit_hero`)

"""+inbox+"\n\n"
k=ar.index("## The inbox's finished items (moved 2026-12-22, M7 T6e3 and T6e4")
ar=ar[:k]+moved+ar[k:]
q=q[:i0].replace("""T1 to T7 done (the log's "M7 T1a1" to "M7 T7c2 and T7c3"; design §7.1 to §7.60; T5's, T6's and
T7's entries in `QUEUE-ARCHIVE.md`).
""","""T1 to T9 done but for what follows (the log's "M7 T1a1" to "M7 T9: the ally's hero"; design §7.1 to
§7.102; the entries from T5 on in `QUEUE-ARCHIVE.md`).
""")+"""### E24 M7 — what is left, in this order

- **T9's item 13, the Thieves' Guild's style of a computer** (Warrior, Builder, Explorer; **MCL-Q310**,
  the user's answer: as the original's). *Small; waits for E31's #1809* (`TWN-STUB-18` lifted there, the
  wire's `GuildPlayer::kind`: the ai lane's note in the lane's inbox comes with it): `Tactic::of`
  (`h3_map_view::town::thieves`) takes the told kind in place of the seat's human flag; until then a
  computer's line stays empty.
- **The split dialog over the town screen takes no typed digits** (found at T9's join, 2026-12-23, on no
  list before; `town_play::input_of`, `Child::Split`): the original's edits take them, as ours do over
  the army dialog and the meeting (`crate::army_play`; design-m6 §6.3). *Small.* Built, or a stub of its
  own if it waits.
- **The user's hand test of the kit `m7c`** (built 2026-12-22 at 497665a96, before T9: T6e's windows,
  `m7b`'s parts 2 and 7, the hall's bar's boxes, the bars' Upgrade; decide first whether a new build with
  T9 replaces it: the held buttons, the press at half its volume, a build's show about 1.2 s longer);
  its findings fixed.
- **M7's closure**, once it passes: the review list's new entries read with the user (the epic names
  them) and MCL-Q301, Q330, Q331, Q334, Q335 asked; the epic's M7 section and review list to
  `E24-archive.md`; the README's row (a `shared/` pull request); the sub-lane's end as
  `docs/08-work-process.md` says ("Sub-lanes"), its open stubs to the epic's "The last task".

"""+"""## Inbox

(empty)
"""
open(D+'QUEUE.md','w',encoding='utf-8').write(q); open(D+'QUEUE-ARCHIVE.md','w',encoding='utf-8').write(ar)
# every old line held by one of the two
import subprocess
old=subprocess.run(['git','show','HEAD:docs/lanes/map-client/sub2/QUEUE.md'],cwd='/home/claude/homm3',capture_output=True,text=True).stdout.split('\n')
both=set(q.split('\n'))|set(ar.split('\n'))
print([l for l in old if l not in both])
