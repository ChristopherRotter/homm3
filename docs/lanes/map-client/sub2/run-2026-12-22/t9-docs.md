# Worker "t9-docs": the closing docs of E24 M7 T9

Checkout `/home/claude/homm3`, branch `map-client/e24-m7-t9-docs`, made from `map-client/e24-m7-t9` (all four T9
branches and `master` merged; the integrator runs the gates on that branch in `/home/claude/wt-gate`
and changes code only). Docs only; no cargo but `cargo xtask check-docs` and `check-stubs` through `bld`.
Read AGENTS.md's end-of-session checklist and `docs/08-work-process.md` "Keeping the start-of-session
reading small", "Faithful to the original"; `/home/claude/briefs/reports-t9.md` (what each worker built, the
ids, the sentences for the review list); the log's T9 entries. Write:
1. `docs/epics/E24-map-client.md`: M7's section (T9 done but item 13, in the task line's own style; what is
   left: the user's hand test of `m7c`, item 13 waiting for E31's styles) and **M7's review list**: every
   bullet a T9 item settled says so in a clause with its § ("built as the original's, §7.89") or goes
   where it says nothing more; no known difference stays *provisional*; the four bullets of 2026-12-22
   settled by §7.99 go; the open ones name their question or stub. Keep the list's order. Shorten rather
   than lengthen. The status paragraph at its head brought up to date.
2. `docs/lanes/map-client/sub2/HANDOFF.md`: "Current state" (position, next step, open pull requests:
   `#1807` shared, T9's own "this branch's"; protocol version as in the code; next ids: the first unused
   question and stub after those in use in `docs/OPEN-QUESTIONS.md`, `QUESTIONS-ANSWERED.md` and
   `docs/stubs.toml`; open: MCL-Q301, Q330, Q331, Q334, Q335 with a clause each; open stubs), the new
   sequences and play games in a line each where the file lists such things, "Recent sessions": this
   one entry (2026-12-22 to 23: M7's rest and T9 in parallel, about 12 lines), at most three in all; aim
   under 9 500 bytes.
3. `docs/lanes/map-client/sub2/QUEUE.md`: T9's done items leave it (their text to `QUEUE-ARCHIVE.md`),
   item 13 stays with what it waits for; the T6e and T8 blocks likewise shortened to what is left (the
   hand test, M7's closure steps); the inbox's finished entries to the archive.
4. Other lanes' inboxes only where someone must act: the town lane for `MCL-STUB-216` (a player's town
   order, like `hero_list`), if the ally or press worker has not told it; check first.
Commit and push at every step. Report under 15 lines, with anything you found contradictory.
