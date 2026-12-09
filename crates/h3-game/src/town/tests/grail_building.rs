//! Tests of the Grail's building and of the Grail at a battle's end through the game (E09 T83a;
//! the town epic's design note §150, §151; TWN-GRB-001, TWN-GRB-003, TWN-SET-003's ban): the
//! build takes the town's hero's Grail (its visitor, else its garrison hero), free and on any day,
//! listed and offered only then; a Grail victory elsewhere forbids it from the start; a side that
//! did not win loses its hero's Grail first. On the learning tests' game (`learn.rs`): T0 on
//! (1, 1) and T1 on (3, 0), red's hero on T0's entrance, blue's on (2, 2); the town pack's Grail's
//! building `b9`.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::Pos;
use h3_content::{ArtifactClass, ArtifactDef, ContentKey};
use h3_contracts::{
    Army, BattleOutcome, BattleResult, BattleSide, HeroId, HeroOutcome, PlayerId, TownId,
};
use h3_heroes::{ArtifactInstance, ArtifactPlace, HeroChange, wearing};
use h3_towns::{BuildingId, TownCommand, TownCommandError, TownHeroChange};

use super::command::{BLUE, RED, T0, T1, run};
use super::learn::{BLUE_HERO, ENTRANCE, RED_HERO, game, rules_with, setup};
use crate::conditions::{Goal, Victory};
use crate::town::grail::carrier;
use crate::{
    Actor, GameCommand, GameCommandError, GameEvent, GameRuleset, GameSetup, GameState,
    HeroArtifactsSetup, legal_commands,
};

/// The town pack's Grail's building (`b9`) and its Town Hall (`b1`, free).
const GRAIL: usize = 9;
const TOWN_HALL: usize = 1;

/// The learning tests' rules with the core's Grail (`t:grail`, carried in the backpack only);
/// `TWN-QUIRK-36`'s flag off, as the test pack's profile has it.
fn rules() -> GameRuleset {
    rules_flagged(false)
}

/// [`rules`] with `TWN-QUIRK-36`'s flag `quirk.town.grail_any_visitor` on (the original's, as
/// `faithful` has it) or off.
fn rules_flagged(any_visitor: bool) -> GameRuleset {
    rules_with(
        |core| {
            if any_visitor {
                let profile = core
                    .profiles
                    .iter_mut()
                    .find(|p| p.key == crate::tests::key("t:faithful"));
                let quirk = ("quirk.town.grail_any_visitor".into(), true);
                profile.unwrap().quirks.push(quirk);
            }
            core.artifacts.push(ArtifactDef {
                key: ContentKey::parse("t:grail").unwrap(),
                name: "Grail".into(),
                class: ArtifactClass::Relic,
                cost: Vec::new(),
                slot: None,
                war_machine: None,
                needs_skill: None,
                effects: Vec::new(),
                parts: Vec::new(),
                grail: true,
            });
        },
        |_| {},
        |_| {},
    )
}

fn grail(rules: &GameRuleset) -> ArtifactInstance {
    rules.core().grail_artifact().unwrap().into()
}

fn id(index: usize) -> BuildingId {
    BuildingId::from_index(index).unwrap()
}

fn build(town: TownId, building: usize) -> GameCommand {
    GameCommand::Town(TownCommand::Build {
        town,
        building: id(building),
    })
}

/// The learning tests' setup with no building but the Village Hall, the setup's hero `hero`
/// carrying the Grail in its backpack.
fn carrying(rules: &GameRuleset, hero: usize) -> GameSetup {
    let mut setup = setup(rules, &[]);
    setup.heroes[hero].details.artifacts = Some(HeroArtifactsSetup {
        worn: wearing(rules.core(), &[]),
        backpack: vec![grail(rules)],
    });
    setup
}

/// Whether `hero` of `game` carries the Grail.
fn carries(rules: &GameRuleset, game: &GameState, hero: HeroId) -> bool {
    let details = game.hero(hero).unwrap();
    details.backpack.contains(&grail(rules))
}

/// The place in `events` of the first one `find` matches.
fn place(events: &[GameEvent], find: impl Fn(&GameEvent) -> bool) -> Option<usize> {
    events.iter().position(find)
}

/// `player`'s Grail taken from `hero`'s backpack at 0.
fn taken(player: PlayerId, hero: HeroId) -> GameEvent {
    GameEvent::HeroChanged {
        player,
        hero,
        change: HeroChange::RemoveArtifact(ArtifactPlace::Backpack(0)),
    }
}

// covers: TWN-GRB-001, TWN-BLD-004
#[test]
fn the_grails_building_takes_the_visitors_grail_free_on_any_day() {
    let rules = rules();
    let mut game = game(&rules, &carrying(&rules, 0));
    // Offered and listed with the Grail at hand, beside the rest; a Town Hall marks the day.
    let offer = game.town_offer(&rules, RED, T0).unwrap();
    assert!(offer.buildable.contains(id(GRAIL)) && offer.payable.contains(id(GRAIL)));
    run(&rules, &mut game, RED, build(T0, TOWN_HALL)).unwrap();
    let offer = game.town_offer(&rules, RED, T0).unwrap();
    assert_eq!(offer.payable.iter().collect::<Vec<_>>(), [id(GRAIL)]);
    let legal = legal_commands(&game, &rules, Actor::Player(RED));
    let builds: Vec<&GameCommand> = legal
        .iter()
        .filter(|c| matches!(c, GameCommand::Town(TownCommand::Build { .. })))
        .collect();
    assert_eq!(builds, [&build(T0, GRAIL)]);
    let treasury = game.treasury(RED).unwrap().to_vec();
    let events = run(&rules, &mut game, RED, build(T0, GRAIL)).unwrap();
    // The Grail taken from the visitor first, then the build told; nothing paid.
    let built = GameEvent::TownBuilt {
        player: RED,
        town: T0,
        building: id(GRAIL),
        event: None,
    };
    let at_take = place(&events, |e| *e == taken(RED, RED_HERO));
    let at_build = place(&events, |e| *e == built);
    assert!(at_take.is_some() && at_take < at_build, "{events:?}");
    assert!(!carries(&rules, &game, RED_HERO));
    assert!(game.towns().get(T0).unwrap().built().contains(id(GRAIL)));
    assert_eq!(game.treasury(RED).unwrap(), &treasury[..]);
    // Built once.
    assert_eq!(
        run(&rules, &mut game, RED, build(T0, GRAIL)),
        Err(GameCommandError::Town(TownCommandError::Built))
    );
}

// covers: TWN-GRB-001, TWN-SET-003
#[test]
fn without_the_towns_heroes_grail_or_where_a_grail_victory_names_another_town_it_is_refused() {
    let rules = rules();
    let refused = Err(GameCommandError::Town(TownCommandError::NoGrail));
    // Nobody carries it; then blue's hero does, but blue's hero is not T0's.
    for setup in [setup(&rules, &[]), carrying(&rules, 1)] {
        let mut game = game(&rules, &setup);
        let offer = game.town_offer(&rules, RED, T0).unwrap();
        assert!(!offer.buildable.contains(id(GRAIL)));
        assert!(!legal_commands(&game, &rules, Actor::Player(RED)).contains(&build(T0, GRAIL)));
        assert_eq!(run(&rules, &mut game, RED, build(T0, GRAIL)), refused);
    }
    // A Grail victory naming T1: T0's building forbidden from the start (the ban), T1's not;
    // "any town" bans nothing.
    let named = |town| Victory::Special {
        goal: Goal::Grail { town },
        standard_also: true,
        computers_too: false,
    };
    let mut banned = carrying(&rules, 0);
    banned.victory = named(Some(T1));
    let mut game = game(&rules, &banned);
    let forbidden = |game: &GameState, town| game.towns().get(town).unwrap().forbidden();
    assert!(forbidden(&game, T0).contains(id(GRAIL)));
    assert!(!forbidden(&game, T1).contains(id(GRAIL)));
    assert!(
        !game
            .town_offer(&rules, RED, T0)
            .unwrap()
            .buildable
            .contains(id(GRAIL))
    );
    assert_eq!(
        run(&rules, &mut game, RED, build(T0, GRAIL)),
        Err(GameCommandError::Town(TownCommandError::Forbidden))
    );
    let mut any = carrying(&rules, 0);
    any.victory = named(None);
    let mut game = self::game(&rules, &any);
    assert!(!forbidden(&game, T0).contains(id(GRAIL)));
    run(&rules, &mut game, RED, build(T0, GRAIL)).unwrap();
}

// covers: TWN-GRB-001
#[test]
fn the_garrison_heroes_grail_when_no_visitor_stands_there() {
    let rules = rules();
    let mut game = game(&rules, &carrying(&rules, 0));
    let enter = GameCommand::Town(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    });
    run(&rules, &mut game, RED, enter).unwrap();
    assert_eq!(game.adventure().town_visitor(T0), None);
    let events = run(&rules, &mut game, RED, build(T0, GRAIL)).unwrap();
    assert!(events.contains(&taken(RED, RED_HERO)), "{events:?}");
    assert!(!carries(&rules, &game, RED_HERO));
}

// covers: TWN-GRB-001
#[test]
fn the_visitor_hides_the_garrison_heroes_grail_and_an_allys_gives_its_own() {
    let rules = rules();
    let core = rules.core();
    // Red's hero carries the Grail; blue's, standing in for a visitor of red's town, does not.
    let game = game(&rules, &carrying(&rules, 0));
    let adventure = game.adventure();
    let (red, blue) = (adventure.hero(RED_HERO), adventure.hero(BLUE_HERO));
    let red_s = Some((RED_HERO, RED, ArtifactPlace::Backpack(0)));
    // The original's: the visitor whoever owns it, that hero alone tested.
    assert_eq!(carrier(&game, core, (blue, red), (RED, true)), None);
    assert_eq!(carrier(&game, core, (red, None), (RED, true)), red_s);
    assert_eq!(carrier(&game, core, (None, red), (RED, true)), red_s);
    assert_eq!(carrier(&game, core, (None, None), (RED, true)), None);
    // Without `TWN-QUIRK-36`: another player's visitor is passed over for the garrison hero.
    assert_eq!(carrier(&game, core, (blue, red), (RED, false)), red_s);
    assert_eq!(carrier(&game, core, (blue, None), (RED, false)), None);
    // Through the game with the flag on (the original's, `faithful`'s): an ally's hero visiting
    // red's T0 gives up its Grail to red's build, told to its owner.
    let mut allied = carrying(&rules, 1);
    allied.players[1].team = 0;
    allied.heroes[0].pos = Pos::new(2, 2, 0);
    allied.heroes[1].pos = ENTRANCE;
    let on = rules_flagged(true);
    let mut game = self::game(&on, &allied);
    assert_eq!(game.adventure().town_visitor(T0), Some(BLUE_HERO));
    assert!(
        game.town_offer(&on, RED, T0)
            .unwrap()
            .buildable
            .contains(id(GRAIL))
    );
    let events = run(&on, &mut game, RED, build(T0, GRAIL)).unwrap();
    assert!(events.contains(&taken(BLUE, BLUE_HERO)), "{events:?}");
    assert!(!carries(&on, &game, BLUE_HERO));
    // With it off (`strict-fixed`'s): the ally's visitor is passed over, and with no garrison
    // hero nothing is offered or built; the ally keeps its Grail.
    let mut game = self::game(&rules, &allied);
    assert!(
        !game
            .town_offer(&rules, RED, T0)
            .unwrap()
            .buildable
            .contains(id(GRAIL))
    );
    let listed = legal_commands(&game, &rules, Actor::Player(RED));
    assert!(!listed.contains(&build(T0, GRAIL)));
    assert_eq!(
        run(&rules, &mut game, RED, build(T0, GRAIL)),
        Err(GameCommandError::Town(TownCommandError::NoGrail))
    );
    assert!(carries(&rules, &game, BLUE_HERO));
}

/// A battle red's hero (the attacker) and blue's fought, ended by `result`: the winner keeps its
/// army (both keep theirs after a draw's survivors, read by nobody), every hero its spell points.
fn outcome(game: &GameState, result: BattleResult) -> BattleOutcome {
    let army = |hero| Army {
        stacks: game.adventure().hero(hero).unwrap().army.clone(),
    };
    let mana = |hero| game.hero(hero).unwrap().mana;
    BattleOutcome {
        result,
        survivors: [army(RED_HERO), army(BLUE_HERO)],
        war_machines: [vec![], vec![]],
        stacks: [vec![], vec![]],
        surrender_cost: None,
        heroes: [RED_HERO, BLUE_HERO].map(|hero| {
            Some(HeroOutcome {
                mana: mana(hero),
                learned: vec![],
            })
        }),
        rounds: 1,
    }
}

// covers: TWN-GRB-003, HER-ART-004
#[test]
fn a_side_that_did_not_win_loses_its_heroes_grail_first() {
    let rules = rules();
    let mut both = carrying(&rules, 0);
    both.heroes[1].details = carrying(&rules, 1).heroes[1].details.clone();
    let start = game(&rules, &both);
    let sides = (
        [Some(RED), Some(BLUE)],
        [Some(RED_HERO), Some(BLUE_HERO)],
        Pos::new(2, 2, 0),
    );
    let attacker = BattleSide::Attacker;
    let defender = BattleSide::Defender;
    for (result, lost) in [
        (BattleResult::Victory(attacker), &[(BLUE, BLUE_HERO)][..]),
        (BattleResult::Victory(defender), &[(RED, RED_HERO)]),
        (BattleResult::Retreat(defender), &[(BLUE, BLUE_HERO)]),
        (BattleResult::Surrender(attacker), &[(RED, RED_HERO)]),
        (BattleResult::Draw, &[(RED, RED_HERO), (BLUE, BLUE_HERO)]),
    ] {
        let mut game = start.clone();
        let mut events = Vec::new();
        let outcome = outcome(&game, result);
        game.end_battle(&rules, sides, None, &outcome, &mut events);
        // The losers' Grails taken before anything else is told of the heroes, the attacker's
        // first; the winner never takes one, and keeps its own.
        let changes: Vec<&GameEvent> = events
            .iter()
            .filter(|e| matches!(e, GameEvent::HeroChanged { .. }))
            .collect();
        let expected: Vec<GameEvent> = lost.iter().map(|&(p, h)| taken(p, h)).collect();
        let first: Vec<GameEvent> = changes.iter().take(lost.len()).map(|&&e| e).collect();
        assert_eq!(first, expected, "{result:?}: {events:?}");
        for hero in [RED_HERO, BLUE_HERO] {
            let lost_it = lost.iter().any(|&(_, h)| h == hero);
            assert_eq!(carries(&rules, &game, hero), !lost_it, "{result:?}");
            let none: &[ArtifactInstance] = &[];
            if lost_it {
                assert_eq!(game.hero(hero).unwrap().backpack, none, "{result:?}");
            }
        }
    }
}
