# Findings: E24 M7 T6e1 (#1741, with T8c) and T6e2 (#1762), read at b500055c5

Read-only review: nothing was built, run or recorded. `file:line` is at b500055c5. Paths: `mv/` =
`clients/crates/h3-map-view/src/`, `mc/` = `clients/crates/h3-map-client/src/`. "Confirmed" = both
sides read (our code, and the original by `scripts/exe.py` or our engine).

## Play sends the wrong thing, or nothing

**T6E-1 (high, confirmed): the University teaches the wrong hero when the garrison hero's portrait is selected.**
- Where: `mv/town/sequence/windows.rs:610` (`Screen::student`).
- Case: own Conflux, a garrison hero and a visitor. Click the garrison hero's portrait, then the University. Ours sends `University { hero: visitor }`, and Buy teaches the visitor for 2 000 gold.
- Why: `student` tests `self.selected` (a stack) only; a portrait's select clears it and sets `self.portrait`.
- Original: the garrison hero. `town_university_open` 0x5D2E10 to 0x5D2E22 compares +0x12C (the selected bar) with +0x11C and never reads the slot. A portrait's hover sets +0x124 to the bar and +0x128 to -1 (0x5C79A9 to 0x5C79B5), and the select copies both to +0x12C and +0x130 (0x5D4C2B to 0x5D4C50).
- Fix: also true when `self.portrait == Some(Bar::Upper)`; add the case to `windows/tests.rs:921`. Correct "a stack selected" in §7.65 and in `map.toml`'s 0x5D2DA0 entry.
- Same fault outside this review: `mv/town/sequence/services.rs:252` (`transformer_bar`, T6a4; the original's 0x5D2FF0 to 0x5D3005 is the same test). There it picks the wrong army.

**T6E-2 (medium, confirmed): Split's mode stays on after a tavern hire.**
- Where: `mv/town/sequence/hall.rs:634` (`hire_show`).
- Case: no visitor, a garrison stack selected, Split clicked, then the Tavern and Recruit. Ours keeps `self.split`. The bars show Split's frames, and a click on an empty slot of the hired hero opens the split dialog instead of moving the stack.
- Original: +0x1C4 cleared at 0x5D83DE, before the dissolve. `map.toml`'s `town_tavern_click` entry says so too.
- Fix: in `hire_show`, `if self.split { self.split = false; self.line("split", "0") }`, the selection kept; a unit test.

**T6E-3 (medium, confirmed): on another player's turn the tavern's Thieves' Guild button does nothing.**
- Where: `mc/tavern_play.rs`, `ask_guild` (its "none answered, nothing opens" path).
- Case: a server's game, another player's turn, own town, Tavern, Thieves' Guild (or T). The engine answers `GameQuery::ThievesGuild` only while the viewer is acting (`crates/h3-game/src/town/thieves.rs`, `guild_level`: `is_acting`; `docs/06-security.md`, "answered only in the viewer's turn"). The answer is none, and only play's report says so.
- Original: the button opens the guild with no turn test (0x5D7BE0 to 0x5D7C2C).
- Docs: §7.69 ("The guild as on the own turn") and design-m8 §8.25's row claim the opposite of what happens.
- Fix: the gate is the town lane's (E09 decision 119) and a security rule, so record an `MCL-Q` and a stub and correct §7.69. Do not work around it in the client.

**T6E-4 (medium-low, confirmed): with an ally's hero in the town, the University's click can be dead although the viewer's own hero could study.**
- Where: `mv/town/sequence/windows.rs:610`; `mc/town_play.rs:2236` (refusal only told in the report).
- Case A: own Conflux, an ally's hero visiting, own garrison hero. Ours asks for the ally's hero.
- Case B: an ally's Conflux at the viewer's visit, a stack of the ally's upper bar selected, an ally's garrison hero. Ours asks for the ally's garrison hero.
- Both are refused with `NotTownHero` (`crates/h3-game/src/town/university.rs`), so nothing opens. The engine would take the viewer's own hero in both.
- Original: opens in both, for the ally's hero. The engine deliberately does not (E10 decision 24, E10's design note §7).
- Fix: `student` skips a hero of a `facts.foreign(bar)` bar. With no own hero left it needs a visible answer (for example the no-student box); provisional.

**T6E-5 (medium-low, confirmed): after the University or the Tavern closes, a right press without a mouse move shows the wrong popup.**
- Where: `mc/town_play.rs:2321` (`university_input`) and `:2446` (`tavern_input`): neither updates `self.mouse`; `hero_input` does.
- Case: click the Tavern at (28, 293), then Cancel at (544, 491), then press the right button without moving. `input_of` sends `RightPress(self.mouse)` with (28, 293): the Tavern's description shows, and the model's hover goes there too.
- Original: a press uses its own message's point (0x5D3489 to 0x5D34A5).
- Fix: set `self.mouse` from `Pointer` and `Click` in both, and in `hire_input` (`:2104`, T5d2), which has the same fault. `university_open` should also give the dialog the mouse's point: it starts at [0, 0], so a right press before any move does nothing.

## Facts shown at the wrong time

**T6E-6 (low, confirmed; a server's game only): the Shipyard's price shows before the ship's show ends.**
- Where: `mc/town_play.rs:3503` (`poll_screen`).
- Case: Build over a server. `boat` asks the town screen's facts, whose answer comes a pass later. `poll_screen` waits for `bar_after_box` but not for `after_show`, finds `ship` changed, and replaces `self.facts` with the paid view during the dissolve. A hot seat is right, since its answer comes at once.
- Original: the price is taken after `town_screen_show_build` returns (0x5D37AE, then 0x5D37C9 to 0x5D3813).
- Fix: return early while `after_show` or `after_hire` is set.

**T6E-7 (low, confirmed): play's resource bar shows the hire's price one dissolve step (33 ms) late.**
- Where: `mc/town_play.rs:2529` (`hire_hero`, `after_hire`) and `:3683` (the bar drawn from `self.facts.bar`).
- Original: at once (`town_screen_refresh` 0x5D8301; `tavern-hire` at 1 700). The replay does it at the close, so the exact recording does not cover play here.
- Docs: `TRAPS.md:171` and §7.69 say "at the close" and "at once"; play does not.
- Fix: take the new facts' `bar` at the close and only the panel at the first step.

**T6E-8 (low, by reading; the visit is not recorded): after a hired hero's visit the case's refresh is missing.**
- Where: `mv/town/sequence/hall.rs:812` (`hire_clock` returns after `visit_next`); the end is then `sequence.rs:1634` (`hide`) or the level-up's close.
- Case: a hire in a town with Stables. After the last box there is no view redraw, and `hide` hovers even when Enter closed it; after a level-up there is no hover at all.
- Original: `town_visit_buildings` returns, then `town_screen_refresh` (0x5D36AA) and 0x5D4217.
- Docs: §7.71 claims "then the refresh, the hover and the steps due".
- Fix: a flag that runs `hire_clock`'s tail when the visit's last step closes.

## Tests, rules, docs

**T6E-9 (low, confirmed): play's tests pass without testing what they say.**
- `mc/play.rs:5446` to `:5457`: "on another player's turn Recruit disabled" runs after the hire, so the hired hero is the visitor and refuses Recruit anyway. Dropping `!waiting` at `mc/tavern_play.rs:321` would still pass. Fix: run Blue's turn before the hire, or on a fresh game.
- The same part never presses the Thieves' Guild on Blue's turn, which would have shown T6E-3.
- `mc/play.rs:5222`: the Shipyard's "then the price" is checked in the engine's view only; nothing checks when the bar changes (T6E-6, T6E-7).
- The Shipyard on Blue's turn never opens its dialog, because the ship stands over it. The comment admits it; play's `waiting` to Build disabled is untested.

**T6E-10 (low, confirmed; no effect with today's price): the town's boat price is a client constant.**
- Where: `mv/shipyard.rs:172` to `:187` (`town`: `PRICE`, gold 6 and wood 0).
- The engine charges the ruleset's `boat_price` (`TownParams`, `check_boat`). With another ruleset the dialog shows a wrong price and enables or disables Build wrongly. The Tavern reads its price from the rules.
- Fix: pass the price from `rules.towns().params()`.

**T6E-11 (trivial, confirmed): `docs/epics/E24-log-m7.md:1674`** still says the disabled Recruit's hint is "the status line's last text"; the code and MCL-Q313 (c) give an empty line.

## Seen, not counted

The boat built in a town has no "Boat" hint and no boarding cursor until the next view:
`Loop::put_boats` does not reach the mouse-over's boats. `timeline.rs:111` already lists this as not
built, and a map Shipyard's boat has the same gap. A click does not depend on the cursor there.

## Checked, no finding

`Hosted::cancel` (all new state cleared, nothing sent); a refused `BuildBoat`, `Hire` or purchase;
closes by key against by mouse in the model; `due()` with the clip paused; press samples and
`buildtwn`; T8c's `placed`, `town_after` and `Cue::Again`; the boat's and the hired hero's way to
the map; the read-only University sending nothing.

## Not read

- The recordings' timelines, the `*-live.toml` parts and `drawn.txt`, beyond a few lines of `tavern-hire`.
- `town_frames.rs`, `h3map.py` and `tavern.rs` outside the two diffs; most of `thieves_play.rs`, `window.rs` and `timeline.rs`.
- `h3-ui`'s University, message and input modules; the server's own code beyond the query mapping.
- `docs/06-security.md` beyond the tavern, guild and town screen lines; the lanes' QUEUE archives.
- No test, play game or recording was run.
