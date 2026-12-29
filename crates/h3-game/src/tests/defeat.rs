//! Tests of a defeated player's steps and of the loops it leaves (GAM-END-003; E10 T4, E10's
//! increment 1's design note §11; survey `E10-teams.md` §3): its mine and garrison neutral and
//! told, its heroes off the map from the last of its list into the pool, its tavern offers freed;
//! the day's income, the week's tavern fill, the Thieves' Guild and the market's recipients
//! without it. On the town tests' game (red's T0 on (1, 1), blue's T1 on (3, 0), red's hero on
//! (0, 0), blue's on (2, 2)) with a third player, green, so that red's defeat leaves two enemies
//! and no verdict; the defeat is set alone ([`GameState::set_defeated`]) and its steps run by
//! [`GameState::defeat_steps`], without the check.

use h3_adventure::{
    AdventureEvent, AdventureEventKind, Holds, ObjectSetup, Pos, TileMask, Viewers,
};
use h3_content::{ArtifactTypeId, ResourceId};
use h3_heroes::{ArtifactInstance, max_mana};

use super::decisions::play;
use super::markets::{at_market_with, market, market_rules, refused, view};
use super::*;
use crate::end::{Defeat, DefeatReason};
use crate::town::pool::HeroStatus;
use crate::town::tests::{towns_rules, towns_setup};
use crate::town::thieves::{DEN_LEVEL, thieves_guild_at};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const GREEN: PlayerId = PlayerId::new(2);
const GOLD: ResourceId = ResourceId::from_raw(0);
/// Red's gold mine.
const MINE: Pos = Pos::new(2, 0, 0);
/// Red's map garrison.
const GARRISON: Pos = Pos::new(1, 3, 0);

/// An object of the part's type `k` on `at`, a single tile its entrance, `owner`'s, holding
/// `holds`.
fn object(rules: &GameRuleset, k: &str, at: Pos, owner: PlayerId, holds: Holds) -> ObjectSetup {
    ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor: at,
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key(k),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds,
        owner: Some(owner),
    }
}

/// The garrison's army.
fn garrison_army() -> Vec<ArmyStack> {
    vec![ArmyStack {
        slot: 1,
        creature: IMP,
        count: 4,
    }]
}

/// [`towns_setup`] with green (colour 2, its own team, no town) and its loner on (3, 2), red's
/// second hero, a sage, on (0, 3) (each with 3 imps), red's gold mine on [`MINE`] and its
/// garrison on [`GARRISON`].
fn three_setup(rules: &GameRuleset) -> GameSetup {
    let mut setup = towns_setup(rules);
    setup.players.push(PlayerSetup {
        colour: 2,
        human: true,
        team: 2,
        start: Default::default(),
        bonus: None,
        handicap: Default::default(),
    });
    let hero = |k: &str, owner: PlayerId, pos: Pos| GameHeroSetup {
        hero_type: rules.core().hero_type_by_key(k),
        owner,
        pos,
        army: HeroArmy::Custom(vec![ArmyStack {
            slot: 0,
            creature: IMP,
            count: 3,
        }]),
        formation: Formation::Loose,
        details: HeroDetailsSetup::default(),
        patrol: None,
    };
    setup.heroes.push(hero("t:sage", RED, Pos::new(0, 3, 0)));
    setup.heroes.push(hero("t:loner", GREEN, Pos::new(3, 2, 0)));
    setup.map.objects.extend([
        object(rules, "t:mine", MINE, RED, Holds::Nothing),
        object(
            rules,
            "t:garrison",
            GARRISON,
            RED,
            Holds::Garrison {
                army: garrison_army(),
                removable: true,
            },
        ),
    ]);
    setup
}

/// The game of [`three_setup`], made endless (E10 decision 26): no check defeats a player but
/// these tests' own defeats.
fn three(rules: &GameRuleset) -> GameState {
    GameState::new(rules, &three_setup(rules), 11)
        .unwrap()
        .endless()
}

/// `player` defeated at the game's day, with its steps: their events.
fn defeat(rules: &GameRuleset, game: &mut GameState, player: PlayerId) -> Vec<GameEvent> {
    let day = game.day();
    game.set_defeated(
        player,
        Some(Defeat {
            day,
            why: DefeatReason::NoHeroNoTown,
        }),
    );
    let mut events = Vec::new();
    game.defeat_steps(rules, player, &mut events);
    events
}

fn end_turn(rules: &GameRuleset, game: &mut GameState, player: PlayerId) {
    apply(
        game,
        rules,
        Actor::Player(player),
        GameCommand::EndTurn,
        &mut Vec::new(),
    )
    .unwrap();
}

/// The adventure's events among `events`.
fn adventure(events: &[GameEvent]) -> Vec<AdventureEvent> {
    events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Adventure(event) => Some(*event),
            _ => None,
        })
        .collect()
}

/// The players that have explored `pos`, `owner` among them (ADV-FOG-004).
fn seers_of(game: &GameState, owner: PlayerId, pos: Pos) -> Viewers {
    [RED, BLUE, GREEN]
        .into_iter()
        .filter(|&p| p == owner || game.adventure().is_explored(p, pos))
        .fold(Viewers::NONE, Viewers::with)
}

// covers: GAM-END-003, ADV-OWN-004
#[test]
fn a_defeated_player_s_mine_and_garrison_go_neutral_told_to_their_viewers() {
    let rules = towns_rules();
    let mut game = three(&rules);
    // The two objects [`three_setup`] adds last.
    let count = game.adventure().map().objects().len();
    let (mine, garrison) = (count - 2, count - 1);
    let before = game.clone();
    let events = defeat(&rules, &mut game, RED);
    let freed: Vec<AdventureEvent> = adventure(&events)
        .into_iter()
        .filter(|e| matches!(e.kind, AdventureEventKind::ObjectFreed { .. }))
        .collect();
    let told = |k: &str, anchor: Pos| AdventureEvent {
        kind: AdventureEventKind::ObjectFreed {
            object_type: rules.adventure().object_type_by_key(k).unwrap(),
            anchor,
        },
        seen_by: seers_of(&before, RED, anchor),
    };
    // The mine (step 4) before the garrison (step 6), each to its viewers and red.
    assert_eq!(freed, [told("t:mine", MINE), told("t:garrison", GARRISON)]);
    let adventure_state = game.adventure();
    assert_eq!(adventure_state.owner(mine), None);
    assert_eq!(adventure_state.owner(garrison), None);
    // Its army kept; its town untouched (a defeated player owns none: survey §2).
    assert_eq!(adventure_state.garrison_army(garrison), garrison_army());
    assert_eq!(
        adventure_state.owner(adventure_state.map().towns()[0]),
        Some(RED)
    );
    // The garrison's view told to every player that sees it, its owner none, after the frees.
    let changed: Vec<(usize, PlayerId)> = events
        .iter()
        .enumerate()
        .filter_map(|(at, e)| match *e {
            GameEvent::GarrisonChanged {
                player,
                anchor,
                owner,
                ..
            } => {
                assert_eq!((anchor, owner), (GARRISON, None));
                Some((at, player))
            }
            _ => None,
        })
        .collect();
    let viewers: Vec<PlayerId> = changed.iter().map(|&(_, p)| p).collect();
    let seers = seers_of(&before, RED, GARRISON);
    let expected: Vec<PlayerId> = [RED, BLUE, GREEN]
        .into_iter()
        .filter(|&p| seers.contains(p))
        .collect();
    assert_eq!(viewers, expected);
    let last_freed = events
        .iter()
        .rposition(|e| matches!(e, GameEvent::Adventure(a) if matches!(a.kind, AdventureEventKind::ObjectFreed { .. })))
        .unwrap();
    assert!(changed.iter().all(|&(at, _)| at > last_freed));
    // Not touched: its treasury.
    assert_eq!(game.treasury(RED), before.treasury(RED));
}

// covers: GAM-END-003, TWN-TAV-006
#[test]
fn a_defeated_player_s_heroes_leave_from_the_last_of_its_list_into_the_pool() {
    let rules = towns_rules();
    let mut game = three(&rules);
    let listed = game.adventure().hero_list(RED);
    assert_eq!(listed.len(), 2);
    let scroll = ArtifactTypeId::from_index(0)
        .map(ArtifactInstance::from)
        .unwrap();
    for &hero in &listed {
        game.set_backpack(hero, vec![scroll]);
        game.set_mana(hero, 0);
    }
    let before = game.clone();
    let events = defeat(&rules, &mut game, RED);
    // Each told as its removal, the last of the list first, to red and the players that see it.
    let removed: Vec<AdventureEvent> = adventure(&events)
        .into_iter()
        .filter(|e| matches!(e.kind, AdventureEventKind::HeroRemoved { .. }))
        .collect();
    let expected: Vec<AdventureEvent> = listed
        .iter()
        .rev()
        .map(|&hero| {
            let pos = before.adventure().hero(hero).unwrap().pos;
            AdventureEvent {
                kind: AdventureEventKind::HeroRemoved { hero, pos },
                seen_by: seers_of(&before, RED, pos),
            }
        })
        .collect();
    assert_eq!(removed, expected);
    assert!(game.adventure().hero_list(RED).is_empty());
    assert!(game.adventure().heroes().iter().all(|h| h.owner != RED));
    // Each in the pool: its type free, its record kept with its artifacts and full spell points,
    // its away army one creature of its type's first starting stack.
    for &hero in &listed {
        let details = game.hero(hero).unwrap();
        let hero_type = details.hero_type;
        assert_eq!(game.hero_status(hero_type), Some(HeroStatus::Free));
        assert_eq!(game.hero_record(hero_type), Some(hero));
        assert_eq!(details.backpack, [scroll]);
        assert_eq!(details.mana, max_mana(details, rules.core()));
        let first = rules.core().hero_type(hero_type).unwrap().army[0].creature;
        let away = game.pool().away(hero_type).unwrap();
        assert_eq!(
            away.army,
            [ArmyStack {
                slot: 0,
                creature: first,
                count: 1,
            }]
        );
    }
    // The others' heroes stay.
    assert!(game.adventure().heroes().iter().any(|h| h.owner == BLUE));
    assert!(game.adventure().heroes().iter().any(|h| h.owner == GREEN));
}

// covers: GAM-END-003
#[test]
fn a_defeated_player_s_tavern_offers_go_to_the_pool_a_returned_hero_too() {
    let rules = towns_rules();
    let mut game = three(&rules);
    let offered = game.player_tavern(RED).unwrap().slots;
    assert!(offered[0].is_some());
    // Slot 0 as a hero its retreat returned (its returning mark): it goes to the pool too.
    game.set_returning(RED, 0);
    let blue = *game.player_tavern(BLUE).unwrap();
    let events = defeat(&rules, &mut game, RED);
    let tavern = game.player_tavern(RED).unwrap();
    assert_eq!(tavern.slots, [None; 2]);
    assert_eq!(tavern.returning, [false; 2]);
    for hero_type in offered.into_iter().flatten() {
        assert_eq!(game.hero_status(hero_type), Some(HeroStatus::Free));
        // Its record and away record kept, for a later draw.
        assert!(game.hero_record(hero_type).is_some());
        assert!(game.pool().away(hero_type).is_some());
    }
    assert_eq!(*game.player_tavern(BLUE).unwrap(), blue);
    // Told to red alone, each slot emptied, last of the steps.
    let told: Vec<GameEvent> = events
        .iter()
        .copied()
        .filter(|e| matches!(e, GameEvent::TavernOffered { .. }))
        .collect();
    let emptied: Vec<GameEvent> = (0..)
        .zip(offered)
        .filter(|(_, held)| held.is_some())
        .map(|(slot, _)| GameEvent::TavernOffered {
            player: RED,
            slot,
            hero: None,
        })
        .collect();
    assert_eq!(told, emptied);
    assert_eq!(events[events.len() - told.len()..], told[..]);
    assert_eq!(project(&told[0], Viewer::Player(BLUE)), None);
    // Nothing more to free, nothing told.
    let mut again = Vec::new();
    game.defeat_steps(&rules, RED, &mut again);
    assert!(again.is_empty());
}

// covers: GAM-END-003
#[test]
fn a_defeated_player_s_steps_are_deterministic() {
    let rules = towns_rules();
    let game = three(&rules);
    let (mut one, mut two) = (game.clone(), game);
    let first = defeat(&rules, &mut one, RED);
    let second = defeat(&rules, &mut two, RED);
    assert_eq!(first, second);
    assert_eq!(one.state_hash(), two.state_hash());
    assert_eq!(one, two);
    // A sink that keeps nothing changes the state alike.
    let mut quiet = three(&rules);
    quiet.set_defeated(RED, one.defeated(RED));
    quiet.defeat_steps(&rules, RED, &mut NoopSink);
    assert_eq!(quiet.state_hash(), one.state_hash());
}

// covers: GAM-END-003, GAM-RES-003, TWN-TAV-002
#[test]
fn a_defeated_player_leaves_the_day_s_income_and_the_week_s_tavern_fill() {
    let rules = towns_rules();
    let mut game = three(&rules);
    while game.day() < 7 {
        for player in [RED, BLUE, GREEN] {
            end_turn(&rules, &mut game, player);
        }
    }
    // Red is defeated after its turn of day 7; the others end theirs: the week's first day.
    end_turn(&rules, &mut game, RED);
    defeat(&rules, &mut game, RED);
    let red = game.treasury(RED).unwrap().to_vec();
    let blue = game.treasury(BLUE).unwrap()[GOLD.index()];
    // Red still owns its town (the steps leave towns), whose income it would take.
    assert!(game.day_income(&rules, RED, false)[GOLD.index()] > 0);
    end_turn(&rules, &mut game, BLUE);
    end_turn(&rules, &mut game, GREEN);
    assert_eq!(game.day(), 8);
    assert_eq!(game.treasury(RED).unwrap(), red);
    assert!(game.treasury(BLUE).unwrap()[GOLD.index()] > blue);
    // The week's fill skips it: its slots stay empty, the others' first slots are filled.
    assert_eq!(game.player_tavern(RED).unwrap().slots, [None; 2]);
    for player in [BLUE, GREEN] {
        let slots = game.player_tavern(player).unwrap().slots;
        assert!(slots[0].is_some(), "{player:?}");
    }
}

// covers: GAM-END-003, TWN-TAV-008
#[test]
fn a_defeated_player_leaves_the_thieves_guild_s_rows() {
    let rules = towns_rules();
    let mut game = three(&rules);
    let all = thieves_guild_at(&game, &rules, DEN_LEVEL);
    assert_eq!(all.of, [RED, BLUE, GREEN]);
    defeat(&rules, &mut game, BLUE);
    let guild = thieves_guild_at(&game, &rules, DEN_LEVEL);
    assert_eq!(guild.of, [RED, GREEN]);
    assert_eq!(guild.players.len(), 2);
    assert!(guild.rows.iter().all(|row| row.places.len() == 2));
    // The parts name red and green alone, in id order.
    let named: Vec<PlayerId> = guild
        .parts()
        .map(|part| match part {
            GuildPart::Place { of, .. } | GuildPart::Player { of, .. } => of,
        })
        .collect();
    assert!(named.iter().all(|&of| of != BLUE));
    assert_eq!(named[..2], [RED, GREEN]);
}

// covers: GAM-END-003, ADV-MKT-004
#[test]
fn a_defeated_player_is_no_market_recipient() {
    let rules = market_rules();
    let mut setup = setup();
    setup.players.push(PlayerSetup {
        colour: 2,
        human: true,
        team: 2,
        start: Default::default(),
        bonus: None,
        handicap: Default::default(),
    });
    let mut green = setup.heroes[1].clone();
    green.owner = GREEN;
    green.pos = Pos::new(3, 0, 0);
    setup.heroes.push(green);
    let (mut state, _) = at_market_with(&rules, setup, "t:post");
    assert_eq!(view(&state, &rules).recipients, [BLUE, GREEN]);
    state.set_defeated(
        BLUE,
        Some(Defeat {
            day: 1,
            why: DefeatReason::NoHeroNoTown,
        }),
    );
    assert_eq!(view(&state, &rules).recipients, [GREEN]);
    let give = |to| {
        market(MarketAnswer::Transfer {
            resource: GOLD,
            amount: 10,
            to,
        })
    };
    assert_eq!(
        play(&mut state, &rules, RED, give(BLUE)),
        refused(MarketError::Recipient)
    );
    assert!(play(&mut state, &rules, RED, give(GREEN)).is_ok());
}
