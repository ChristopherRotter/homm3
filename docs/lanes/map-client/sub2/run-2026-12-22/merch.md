# MCL-Q315 (a): the Artifact Merchants' stock told on any turn, their window read-only on another's

The user's answer (2026-12-22): **(a)**, cross-lane consent for the town, adventure and server lanes'
paths it needs. Read `docs/OPEN-QUESTIONS.md` MCL-Q315, `MCL-STUB-209` in `docs/stubs.toml`,
design-m7 §7.73 to §7.77 (the market over the town screen; the guild's read-only window,
`h3_map_view::market::waiting`, `open_waiting`) and your own §7.85.

Checkout `/home/claude/wt-merch`, branch `map-client/e24-m7-merchants`, made from
`map-client/e24-m7-t6e` (the integrator adds a few commits to it meanwhile: merge it at your end).
1. `GameQuery::TownScreen`'s answer tells the merchants' stock of an own (or, by the same rule as the
   screen's other facts, a visited ally's) town whose Artifact Merchants stand with the asker's
   visitor there, on any turn; with the prices by the engine's own rates on it, exactly what the
   asker's own `Decision::Market` would show: one derivation for both. A property or table test: on
   the asker's own turn the told stock and prices equal the decision's. Nothing told where the
   decision would not tell it but for the turn (no visitor, not standing, another's town).
   Protocol: the next after `master`'s (v158 now).
2. The client: on another player's turn the merchants' click opens their window read-only as the
   guild's does (Trade disabled, the screens and picks browsable as far as the guild's are; OK,
   Enter, Escape close; nothing sent); `MCL-STUB-209` lifted; `Hosted::cancel` drops it. Tests on a
   fresh game, one that fails if the turn's test is removed.
3. Docs: design-m7 §7.88, a log entry at the end ("M7, MCL-Q315"), the question moved to the lane's
   `QUESTIONS-ANSWERED.md`, short inbox entries for the server and town lanes (the town's inbox
   may name it as asked: note it answered). `docs/06-security.md`'s line is shared: give me its text.
Gates: as for R6 (fmt, clippy of both workspaces' changed crates, tests of the changed crates,
`check-arch`, `check-stubs`, `check-docs`, `check-rules`, `check-lane --cross-lane`, both `cargo check
--workspace --all-targets`). No long verify, no coverage run: say which new regions of `h3-map-view`
are covered by which test. Set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`; disk is tight.
Push at every step, open no pull request. Report under 30 lines.
