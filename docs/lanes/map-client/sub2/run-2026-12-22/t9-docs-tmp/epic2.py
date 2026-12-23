import re,textwrap
P='/home/claude/homm3/docs/epics/E24-map-client.md'
s=open(P,encoding='utf-8').read()
def rep(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:80]); s=s.replace(a,b)
a=s.index("**M7's** (queued for its closure, T8)."); b=s.index("- **Settled, their entries gone:**")
s=s[:a]+"""**M7's** (queued for its closure, T8). Read with the user 2026-12-16 (design §7.63): accepted but for
the entries named next, R1 and R2 each by itself, R3 to R9 fixed since (T8b, R6, R8). Its known
differences built as the original's at T9 (2026-12-22 to 23, design §7.89 to §7.102). What is
*provisional* below is inner structure, or was never recorded; no known difference is. **Still to
be read with him:** a show's wait, play's wake, T6d3 and T6d4's, T6c3b's visit, T6c4's, the ally's
hero, and the calls below that are other than the original's.

"""+s[b:]
rep("""an ally's garrison hero's screen built as the original's.
  Not so: that screen changes nothing (**MCL-Q330**, `MCL-STUB-221`) and its Quest Log opens nothing
  (**MCL-Q331**, `MCL-STUB-220`). Not recorded:""","""an ally's garrison hero's screen built as the original's,
  but that the screen changes nothing (**MCL-Q330**, `MCL-STUB-221`) and its Quest Log opens nothing
  (**MCL-Q331**, `MCL-STUB-220`). Not recorded:""")
# wrap the paragraphs with a line over 101 characters inside M7's list
a=s.index("**M7's** (queued for its closure, T8)."); b=s.index("**M8's** (queued for its closure, T9;")
L=s[a:b]
parts=re.split(r'(\n(?=- )|\n\n)',L)
out=[]
for p in parts:
    if any(len(l)>102 for l in p.split('\n')):
        ind='  ' if p.startswith('- ') else ''
        p=textwrap.fill(' '.join(x.strip() for x in p.split('\n')),100,subsequent_indent=ind,break_long_words=False,break_on_hyphens=False)
    out.append(p)
s=s[:a]+''.join(out)+s[b:]
open(P,'w',encoding='utf-8').write(s)
