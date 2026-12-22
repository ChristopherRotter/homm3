# kit notes (worker "kit", hand-test kit m7c)
- 15:58 checkout wt-r6 detached at 34fc1073c; toolchain install started (/home/claude/kit-tool.log)
- toolchain done (mingw gcc+g++ posix, strip, zip, rust windows-gnu target). apt sources copy in /home/claude/kit/apt (system file untouched). Work dir /home/claude/kit; kit-only situations go to /home/claude/kit/situations (never committed)
- m7b part 2: started, 0 commands in 109 s (notes didn't guide him); m7c notes step by step
- 16:05 six kit situations + maps written (/home/claude/kit/situations, maps, headless ok); window games in /home/claude/kit/games (run.sh, bld, :87). wt-gate's 14:16 binary refuses the merged layout ([altar]): checks now with its own older data in kit/old via a wrapper in wt-r6/clients/target/release; REDO all with the new build. wt-r6/original-data symlink: remove at the end
- 16:20 wt-gate's release of 34fc1073c copied to wt-r6/clients/target/release; games run with it
- 16:30 markets, services, first-day played ok (all exact) and sheets looked at; changes: Blue gets a town in first-day, services game v2 (quick exit music, swap facing); run2 (gates, build-visit, hall-upgrade) running -> out/run2.log. m7c.cmd drafted in kit/m7c.cmd; notes next
- 16:40 all six games played exact with 34fc1073c's release; notes drafted kit/m7c-notes.txt (@@DATE@@ @@HEAD@@ to fill), checking wording against shots; next: verify hall names, Catapult box, then wait for done/gates (30 min), else report part 1
- 17:00 part 1 DONE: notes, cmd, maps, all six games exact; pack.sh written (kit/pack.sh, after the Windows build). Waiting for /home/claude/done/gates; then: fetch, detach, bld cargo build --release --target x86_64-pc-windows-gnu -p h3-map-client --bin h3-map-view -p h3-client --bin h3-client in wt-r6/clients; pack.sh; checks (Wine headless with own WINEPREFIX /home/claude/kit/wp)
- 17:12 notes got the morale text (integrator's 9631a48cb, design 7.87); redo hall-upgrade's game with it after the build
- 17:26 user's MCL-Q320 (b) in the notes (part 2 b: the list's frame moves to Briarwood): CHECK it in the gates game after the build. done/gates not there after 30 min (integrator builds the user's answers, then gates again): reported part 1, stopped. NEXT = part 2 from "Waiting for" above; wt-r6/original-data is a symlink of mine (remove at the end)
- 19:03 resumed: done/gates exists; wt-r6 detached at the final head; part 2 running
- 19:15 gates, hall-upgrade replayed exact on 86c2166a0's Linux release (the head differs in net.rs alone); services got a Marketplace + merchants in Ivybrook (kit situation), its game run again; Windows build in kit/winbuild.log
- 19:30 all six games exact on the new Linux release; notes final; waiting for the Windows build's end, then pack.sh + zip checks + Wine
Tue Dec 22 19:31:15 CET 2026
- packed kit/m7c.zip, checking in kit/chk
- 19:52 three files copied to outputs; chk.sh (Linux + Wine headless + m7c.cmd in a window) queued behind two long cargo runs -> out/chk.log
- 20:00 DONE: outputs hold m7c.zip/.cmd/-notes.txt (497665a96); symlink removed; Wine needs 'unset TMPDIR'
