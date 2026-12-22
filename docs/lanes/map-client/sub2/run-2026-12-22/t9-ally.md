# Worker "t9-ally": T9's items 9, 10, 11 (an ally's hero in the town; engine, wire, client)

Checkout `/home/claude/wt-ally`, branch `map-client/e24-m7-t9-ally`. Design-m7 §7.93 to §7.96, log "M7 T9:
the ally's hero", ids MCL-Q330 to Q333, MCL-STUB-219 to -221. `cross-lane` (town, adventure, server):
the user's decision to build these three like the original is the consent.
9. An ally's hero's portrait, visiting or in the garrison, opens his hero screen in the original;
   ours nothing (his details are not on the wire; §7.30).
10. The guild offers the spell book to an ally's hero visiting your town, for your gold (§7.35, §7.62;
    `played.rs`, `book_offer`): the engine's `BuySpellBook` and the view.
11. A visit's boxes go to the player they are for when he sits at this machine (R8 (a), §7.84,
    MCL-Q325's (b): the hot seat's host lends the ally's own events; a server's seat never). MCL-Q325
    is answered by the T9 decision: build (b), move the question to the answered ones.
Each first in the original's code (which facts the screen shows of an ally's hero, who pays), then in
the engine with its own tests (rule ids, sources, the catalog), then the wire, then the client.
**Security:** an ally's hero's details told to his team are a change of `docs/06-security.md` (a shared
path): tell only what the original's screen shows and only while the hero stands in a town the asker
may open; give me the doc's exact lines for a `shared/` pull request. If something would tell more
than that (an enemy's facts, a live feed), stop at it with an MCL-Q and a stub.
E12's and the adventure lane's `Glances`, `HeroInfo`; M6's `origin/map-client/e24-m6-t9-network` gives a
visited hero's stacks in a meeting (MCL-Q256): read its diff of the wire once, so the two do not
invent the same fact twice.
Protocol: the next after this branch's v159; the runner renumbers. Gates as for a cross-lane change
(COMMON.md's list plus the root workspace's: check-arch, -stubs, -docs, -rules, check-lane
--cross-lane, the changed crates' tests and clippy, `cargo check --workspace --all-targets` in both).
Set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` for every build.
