//! Tests of the town screen's opening (E09 T49a2, design note `E09-design.md` §90; TWN-GLD-006):
//! `TownCommand::Open` gives the Mana Vortex to the garrison hero, then the visitor, then teaches
//! the visitor, then the garrison hero (with or without a visitor, decision 178); each refusal
//! changes nothing; an opening that changes nothing is accepted and changes nothing; the legal
//! commands list it only where it would change something, after the town's hires and before its
//! hero moves. Since E09 T90b (design §168.3; TWN-GLD-005) the town screen's switch
//! (`TownCommand::Switch`): with a visitor the visitor, then the garrison hero, learn, without one
//! nothing; never the Vortex; listed right after the opening where it would teach. On
//! [`super::learn`]'s game: red's T0 on (1, 1) and blue's T1 on (3, 0), each built by its setup's
//! slots only; the part's Vortex factor 2.

use alloc::vec::Vec;

use h3_adventure::Pos;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::HeroChange;
use h3_towns::{TownCommand, TownCommandError, TownHeroChange};

use super::command::{BLUE, RED, T0, T1, run};
use super::learn::{
    GUILD_SLOT, RED_HERO, TAVERN_SLOT, VORTEX_SLOT, game, level_1, rules, setup, taught,
    town_command,
};
use crate::{Actor, GameCommand, GameCommandError, GameEvent, GameRuleset, GameState};

fn open(town: TownId) -> GameCommand {
    town_command(TownCommand::Open { town })
}

fn enter() -> GameCommand {
    town_command(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    })
}

/// Twice `hero`'s maximum spell points (the part's Vortex factor 2; HER-MAN-001).
fn twice(rules: &GameRuleset, game: &GameState, hero: HeroId) -> u16 {
    2 * h3_heroes::max_mana(game.hero(hero).unwrap(), rules.core())
}

/// The spell points `events` set, as (owner, hero, points) in order.
fn given(events: &[GameEvent]) -> Vec<(PlayerId, HeroId, u16)> {
    events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::HeroChanged {
                player,
                hero,
                change: HeroChange::SetSpellPoints(points),
            } => Some((player, hero, points)),
            _ => None,
        })
        .collect()
}

/// Whether `player`'s legal commands list `town`'s opening.
fn listed(rules: &GameRuleset, game: &GameState, player: PlayerId, town: TownId) -> bool {
    crate::legal_commands(game, rules, Actor::Player(player)).contains(&open(town))
}

/// The opening with nothing to give: accepted, no event, the state's hash unchanged.
fn changes_nothing(rules: &GameRuleset, game: &mut GameState, town: TownId) {
    let before = game.state_hash();
    assert_eq!(run(rules, game, RED, open(town)).unwrap(), []);
    assert_eq!(game.state_hash(), before);
}

// covers: TWN-GLD-006, TWN-GLD-009, TWN-GLD-005, TWN-VEW-004
#[test]
fn an_opening_gives_the_vortex_to_the_garrison_hero_first_then_teaches_the_visitor_then_it() {
    let rules = rules();
    let mut game = game(
        &rules,
        &setup(&rules, &[GUILD_SLOT, TAVERN_SLOT, VORTEX_SLOT]),
    );
    let [slot, _] = level_1(&game, T0);
    // Red's hero into the garrison, a hired visitor (the hire takes the week's Vortex and
    // teaches both); then the week's flag set again, both drained and knowing no spell.
    run(&rules, &mut game, RED, enter()).unwrap();
    run(
        &rules,
        &mut game,
        RED,
        town_command(TownCommand::Hire { town: T0, slot: 0 }),
    )
    .unwrap();
    let hired = game.adventure().town_visitor(T0).unwrap();
    game.towns_mut().start_week();
    for hero in [RED_HERO, hired] {
        game.set_mana(hero, 0);
        game.set_spells(hero, Vec::new());
    }
    let garrison = twice(&rules, &game, RED_HERO);
    assert!(listed(&rules, &game, RED, T0));
    let events = run(&rules, &mut game, RED, open(T0)).unwrap();
    // The Vortex to the garrison hero alone, then the cleared flag told to red, then the
    // visitor's learning, then the garrison hero's.
    assert_eq!(given(&events), [(RED, RED_HERO, garrison)]);
    assert_eq!(taught(&events), [(RED, hired, slot), (RED, RED_HERO, slot)]);
    let set = events
        .iter()
        .position(|e| matches!(e, GameEvent::HeroChanged { .. }))
        .unwrap();
    let told = events
        .iter()
        .position(|e| matches!(e, GameEvent::TownChanged { .. }))
        .unwrap();
    assert!(set < told, "{events:?}");
    assert!(
        matches!(
            events[told],
            GameEvent::TownChanged { player: RED, town: T0, buildings: Some(b), .. } if !b.vortex
        ),
        "{events:?}"
    );
    // The town's view told whole (its parts after its `TownChanged`), then the learning last.
    let learns = |e: &GameEvent| {
        matches!(
            e,
            GameEvent::HeroChanged {
                change: HeroChange::LearnSpell(_),
                ..
            }
        )
    };
    let learned = events.iter().position(learns).unwrap();
    assert!(told < learned, "{events:?}");
    assert!(events[learned..].iter().all(learns), "{events:?}");
    assert_eq!(game.hero(RED_HERO).unwrap().mana, garrison);
    assert_eq!(game.hero(hired).unwrap().mana, 0);
    assert!(!game.towns().get(T0).unwrap().vortex());
    // Again: nothing left to give, nothing listed, the opening still accepted.
    assert!(!listed(&rules, &game, RED, T0));
    changes_nothing(&rules, &mut game, T0);
}

// covers: TWN-GLD-006, TWN-GLD-005
#[test]
fn an_opening_teaches_a_garrison_hero_alone_and_a_town_without_a_guild_nothing() {
    let rules = rules();
    let mut game = game(&rules, &setup(&rules, &[GUILD_SLOT]));
    let [slot, _] = level_1(&game, T0);
    // Into the garrison: no visitor stands, nothing taught by the move (TWN-GLD-005).
    assert_eq!(taught(&run(&rules, &mut game, RED, enter()).unwrap()), []);
    assert!(game.adventure().town_visitor(T0).is_none());
    // The opening teaches the garrison hero with no visitor there (decision 178).
    let events = run(&rules, &mut game, RED, open(T0)).unwrap();
    assert_eq!(taught(&events), [(RED, RED_HERO, slot)]);
    assert_eq!(events.len(), 1, "{events:?}");
    // Without a guild nothing is taught, nothing listed: the opening is accepted all the same.
    let mut bare = self::game(&rules, &setup(&rules, &[TAVERN_SLOT]));
    assert!(!listed(&rules, &bare, RED, T0));
    changes_nothing(&rules, &mut bare, T0);
}

// covers: TWN-GLD-006
#[test]
fn each_refusal_of_an_opening_changes_nothing() {
    let rules = rules();
    let mut game = game(&rules, &setup(&rules, &[GUILD_SLOT]));
    let town = |error| Err(GameCommandError::Town(error));
    // A town the store lacks; another player's town (TD-11's rule).
    assert_eq!(
        run(&rules, &mut game, RED, open(TownId::new(9))),
        town(TownCommandError::UnknownTown)
    );
    assert_eq!(
        run(&rules, &mut game, RED, open(T1)),
        town(TownCommandError::NotOwner)
    );
    // Another player's turn (`check_ready`).
    assert!(matches!(
        run(&rules, &mut game, BLUE, open(T1)),
        Err(GameCommandError::NotYourTurn(_))
    ));
    // Red's own opening still teaches its visitor afterwards.
    let [slot, _] = level_1(&game, T0);
    let events = run(&rules, &mut game, RED, open(T0)).unwrap();
    assert_eq!(taught(&events), [(RED, RED_HERO, slot)]);
}

// covers: TWN-GLD-006, TWN-GLD-009
#[test]
fn the_legal_commands_list_an_opening_only_where_it_would_change_something() {
    let rules = rules();
    let mut setup = setup(&rules, &[GUILD_SLOT, VORTEX_SLOT]);
    let mut game = game(&rules, &setup);
    // A placed visitor that has learned nothing: listed after the town's builds and
    // recruitments, before its hero moves.
    let legal = crate::legal_commands(&game, &rules, Actor::Player(RED));
    let at = legal.iter().position(|c| *c == open(T0)).unwrap();
    let town = |c: &GameCommand, t: fn(&TownCommand) -> bool| matches!(c, GameCommand::Town(command) if t(command));
    assert!(
        legal[..at]
            .iter()
            .all(|c| !town(c, |t| matches!(t, TownCommand::Heroes { .. })))
    );
    assert!(legal[at + 1..].iter().all(|c| !town(c, |t| matches!(
        t,
        TownCommand::Build { .. } | TownCommand::Recruit { .. } | TownCommand::Hire { .. }
    ))));
    assert!(
        legal[at + 1..]
            .iter()
            .any(|c| town(c, |t| matches!(t, TownCommand::Heroes { .. })))
    );
    // Nothing in blue's town, which no hero stands in, nor in another player's turn.
    assert!(!listed(&rules, &game, RED, T1));
    assert!(!listed(&rules, &game, BLUE, T1));
    // Once opened: the spells learned, the Vortex taken, nothing listed.
    run(&rules, &mut game, RED, open(T0)).unwrap();
    assert!(!listed(&rules, &game, RED, T0));
    // The week's flag again: listed while the hero is below twice its maximum, not at it.
    game.towns_mut().start_week();
    game.set_mana(RED_HERO, 0);
    assert!(listed(&rules, &game, RED, T0));
    let full = twice(&rules, &game, RED_HERO);
    game.set_mana(RED_HERO, full);
    assert!(!listed(&rules, &game, RED, T0));
    game.set_mana(RED_HERO, full - 1);
    assert!(listed(&rules, &game, RED, T0));
    // Each listed opening is one `apply` accepts; a hero beside the town lists none.
    run(&rules, &mut game, RED, open(T0)).unwrap();
    setup.heroes[0].pos = Pos::new(0, 1, 0);
    let away = self::game(&rules, &setup);
    assert!(!listed(&rules, &away, RED, T0));
}

fn switch(town: TownId) -> GameCommand {
    town_command(TownCommand::Switch { town })
}

/// Whether `player`'s legal commands list a switch to `town` (E09 T90b).
fn switch_listed(rules: &GameRuleset, game: &GameState, player: PlayerId, town: TownId) -> bool {
    crate::legal_commands(game, rules, Actor::Player(player)).contains(&switch(town))
}

/// The switch with nothing to teach: accepted, no event, the state's hash unchanged (E09 T90b).
fn switches_to_nothing(rules: &GameRuleset, game: &mut GameState, town: TownId) {
    let before = game.state_hash();
    assert_eq!(run(rules, game, RED, switch(town)).unwrap(), []);
    assert_eq!(game.state_hash(), before);
}

// covers: TWN-GLD-005, TWN-GLD-006
#[test]
fn a_switch_teaches_the_visitor_then_the_garrison_hero_and_gives_no_vortex() {
    let rules = rules();
    let mut game = game(
        &rules,
        &setup(&rules, &[GUILD_SLOT, TAVERN_SLOT, VORTEX_SLOT]),
    );
    let [slot, _] = level_1(&game, T0);
    // As the opening's test: red's hero in the garrison, a hired visitor, the week's flag set
    // again, both drained and knowing no spell.
    run(&rules, &mut game, RED, enter()).unwrap();
    run(
        &rules,
        &mut game,
        RED,
        town_command(TownCommand::Hire { town: T0, slot: 0 }),
    )
    .unwrap();
    let hired = game.adventure().town_visitor(T0).unwrap();
    game.towns_mut().start_week();
    for hero in [RED_HERO, hired] {
        game.set_mana(hero, 0);
        game.set_spells(hero, Vec::new());
    }
    assert!(switch_listed(&rules, &game, RED, T0));
    let mut opened = game.clone();
    let events = run(&rules, &mut game, RED, switch(T0)).unwrap();
    // The visitor's learning, then the garrison hero's, and nothing else: no spell points, the
    // week's flag kept (no `TownChanged`).
    assert_eq!(taught(&events), [(RED, hired, slot), (RED, RED_HERO, slot)]);
    assert_eq!(events.len(), 2, "{events:?}");
    assert_eq!(given(&events), []);
    assert_eq!(game.hero(RED_HERO).unwrap().mana, 0);
    assert!(game.towns().get(T0).unwrap().vortex());
    // Nothing left to teach: not listed, still accepted; the opening still listed for the Vortex,
    // which it gives as it would have before the switch, teaching nothing more.
    assert!(!switch_listed(&rules, &game, RED, T0));
    switches_to_nothing(&rules, &mut game, T0);
    assert!(listed(&rules, &game, RED, T0));
    let garrison = twice(&rules, &game, RED_HERO);
    let events = run(&rules, &mut game, RED, open(T0)).unwrap();
    assert_eq!(given(&events), [(RED, RED_HERO, garrison)]);
    assert_eq!(taught(&events), []);
    // The opening from the switch's state gives the same heroes and town.
    run(&rules, &mut opened, RED, open(T0)).unwrap();
    assert_eq!(game.heroes(), opened.heroes());
    assert_eq!(game.towns(), opened.towns());
}

// covers: TWN-GLD-005
#[test]
fn a_switch_without_a_visitor_teaches_nothing() {
    let rules = rules();
    let mut game = game(&rules, &setup(&rules, &[GUILD_SLOT]));
    // Into the garrison: no visitor stands, the garrison hero has learned nothing.
    assert_eq!(taught(&run(&rules, &mut game, RED, enter()).unwrap()), []);
    assert!(game.adventure().town_visitor(T0).is_none());
    // The opening is listed (it teaches the garrison hero alone, decision 178), the switch is not
    // and changes nothing (the bars' test, `town_screen_bars`).
    assert!(listed(&rules, &game, RED, T0));
    assert!(!switch_listed(&rules, &game, RED, T0));
    switches_to_nothing(&rules, &mut game, T0);
    // Out again as the visitor: the move itself teaches (TWN-GLD-005), so nothing is left.
    let leave = town_command(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Leave,
    });
    let [slot, _] = level_1(&game, T0);
    let events = run(&rules, &mut game, RED, leave).unwrap();
    assert_eq!(taught(&events), [(RED, RED_HERO, slot)]);
    assert!(!switch_listed(&rules, &game, RED, T0));
    switches_to_nothing(&rules, &mut game, T0);
}

// covers: TWN-GLD-005
#[test]
fn each_refusal_of_a_switch_changes_nothing() {
    let rules = rules();
    let mut game = game(&rules, &setup(&rules, &[GUILD_SLOT]));
    let town = |error| Err(GameCommandError::Town(error));
    let before = game.state_hash();
    // A town the store lacks; another player's town (the town screen's list holds the player's
    // own).
    assert_eq!(
        run(&rules, &mut game, RED, switch(TownId::new(9))),
        town(TownCommandError::UnknownTown)
    );
    assert_eq!(
        run(&rules, &mut game, RED, switch(T1)),
        town(TownCommandError::NotOwner)
    );
    // Another player's turn (`check_ready`).
    assert!(matches!(
        run(&rules, &mut game, BLUE, switch(T1)),
        Err(GameCommandError::NotYourTurn(_))
    ));
    assert_eq!(game.state_hash(), before);
    // Red's own switch still teaches its placed visitor afterwards.
    let [slot, _] = level_1(&game, T0);
    let events = run(&rules, &mut game, RED, switch(T0)).unwrap();
    assert_eq!(taught(&events), [(RED, RED_HERO, slot)]);
}

// covers: TWN-GLD-005
#[test]
fn the_legal_commands_list_a_switch_after_its_opening_where_it_would_teach() {
    let rules = rules();
    let mut game = game(&rules, &setup(&rules, &[GUILD_SLOT, VORTEX_SLOT]));
    // A placed visitor that has learned nothing: the switch right after the town's opening.
    let legal = crate::legal_commands(&game, &rules, Actor::Player(RED));
    let at = legal.iter().position(|c| *c == open(T0)).unwrap();
    assert_eq!(legal.get(at + 1), Some(&switch(T0)));
    // Nothing in blue's town, which no hero stands in, nor in another player's turn.
    assert!(!switch_listed(&rules, &game, RED, T1));
    assert!(!switch_listed(&rules, &game, BLUE, T1));
    // Switched: the spells learned, the opening still listed for the Vortex alone.
    run(&rules, &mut game, RED, switch(T0)).unwrap();
    assert!(!switch_listed(&rules, &game, RED, T0));
    assert!(listed(&rules, &game, RED, T0));
    // A spell forgotten: listed again; a hero beside the town lists none.
    game.set_spells(RED_HERO, Vec::new());
    assert!(switch_listed(&rules, &game, RED, T0));
    let mut away = setup(&rules, &[GUILD_SLOT, VORTEX_SLOT]);
    away.heroes[0].pos = Pos::new(0, 1, 0);
    let away = self::game(&rules, &away);
    assert!(!switch_listed(&rules, &away, RED, T0));
}
