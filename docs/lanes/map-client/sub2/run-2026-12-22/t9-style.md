# Worker "t9-style": T9's item 13, the Thieves' Guild's style of a computer

Checkout `/home/claude/homm3`, branch `map-client/e24-m7-t9-style`, from `map-client/e24-m7-t9` bf8f759de (#1811 with
`master`'s #1808 to #1810 merged). Design-m7 §7.104, log "M7 T9: the guild's style", ids MCL-Q336, MCL-STUB-222.
E31's #1809 put the fact on the wire: `GuildPlayer::kind` (`wire::game::PlayerKind`: `Warrior`, `Builder`,
`Explorer`, `Human`; the lane's QUEUE.md inbox entry about it, `docs/06-security.md` GAM-SET-005), the
Thieves' Guild's tactic line of each player shown, from level 3. The client draws `Tactic::of` (design-m7
§7.38 on: grep "MCL-Q310"): Human for a human, a computer's empty until now. Draw the three words from
the original's text (which rows, read in the executable where the window writes them), in the town's
guild window, the Tavern's, the map's, and the replay's engine game; the recordings with a computer in
them (`castle-ally`, the guild sets) exact, with whatever the harness must write or the engine must be
seeded with for the original's kind to match; a unit test per kind; one line in a play game's check if it
shows without more. `MCL-Q310` and the inbox entry closed in the docs (the lane's inbox entry moves to
its archive); sub2 HANDOFF, QUEUE (item 13 leaves it) and the epic's line are yours too this time.
Set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`; the integrator runs the long gates of #1811 beside you:
one slot is yours, disk is tight (target under 8 GB). No pull request. Report under 20 lines.
