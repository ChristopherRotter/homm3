# t9-ally notes
- Read so far: 0x5D4F0B (mode 4: no owner test), hero_screen_* (no owner test; only player_is_human_both(current) for pick-ups and refresh's disabling), view_only 0x6AA9D8 = 0 in the town screen (init), 1 after the fort's window until its close 0x5D3667.
- Design: item 9 = TownScreen query's answer gets the ally's hero(es) told (details, facts, army, formation, tactics); read-only in ours (MCL-Q330; precedent MCL-Q214 (a), GAM-TEM-003), book query for him too.
- Item 10: engine already sells it (TWN-GLD-007, any visitor in an own town); only the view's offer is missing (needs his artifacts: item 9's facts).
- Item 11: hot seat host lends the ally's own events.
- Engine done (uncommitted at first): h3-game town/screen.rs AllyHeroView + allies, facts.rs hero_facts_of garrison too, cast.rs book_spells shown_ally; wire v160 AllyHero in query.rs (TownScreen.allies). Rule id TWN-VEW-009 (new), tests to write: town/tests/screen/ally.rs, book.rs ally visitor.
- Client plan: `played::with_allies(view, town, screen)` folds told ally into the view (HeroInfo details/facts, garrison_heroes for an ally's garrison hero -> upper portrait shown); hero::told; hero_play open_ally with waiting (read-only); town_play uses folded view; hot seat: Session::lent(player) events of the last command for item 11.
- Recording: situation castle-ally (castle-book's town, Blue's hero on [18,20], teams [0,0,1..], Tan far) + sequences ally-hero, ally-book.
