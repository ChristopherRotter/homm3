//! Tests of the original computer's artifact exchange in its own town (TWN-ROW-006; `TWN-QUIRK-40`,
//! E09 T89a; design note §167): with `quirk.town.computer_town_exchange` on, a player that is not
//! human moves artifacts between its town's visitor (with points left) and the town's garrison
//! hero outside a decision, above Easy, either way, each hero's changes told to it; every other
//! case is `NotTogether`, and the listing names exactly the moves `apply` admits. On the growth
//! tests' game: red's T0 on (1, 1), its visitor wearing the Legs and the Statue, red's second
//! hero on (0, 0).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{AdventureCommand, Pos};
use h3_contracts::HeroId;
use h3_heroes::{ArtifactPlace, Position};
use h3_towns::{TownCommand, TownHeroChange};

use super::command::{RED, run};
use super::growth::{T0, built, setup};
use crate::tests::key;
use crate::{
    Actor, GameCommand, GameCommandError, GameEvent, GameRuleset, GameSetup, GameState, Manage,
    ManageError, legal_management,
};

/// T0's entrance.
const ENTRANCE: Pos = Pos::new(1, 1, 0);

/// The growth tests' rules, with `TWN-QUIRK-40`'s flag on (the original's, `faithful`'s) when
/// `on`; the test pack's profile has it off (`strict-fixed`'s).
fn rules(on: bool) -> GameRuleset {
    super::growth::rules_with(
        [1, 0, 0],
        |core| {
            if on {
                let profile = core
                    .profiles
                    .iter_mut()
                    .find(|p| p.key == key("t:faithful"));
                let quirk = ("quirk.town.computer_town_exchange".into(), true);
                profile.unwrap().quirks.push(quirk);
            }
        },
        |_| {},
    )
}

/// The growth tests' setup with a second hero of red's on (0, 0), red human or not, at
/// `difficulty`.
fn two_heroes(rules: &GameRuleset, human: bool, difficulty: u8) -> GameSetup {
    let mut setup = setup(rules);
    let mut second = setup.heroes[0].clone();
    second.pos = Pos::new(0, 0, 0);
    second.details = crate::HeroDetailsSetup::default();
    setup.heroes.push(second);
    setup.players[0].human = human;
    setup.difficulty = difficulty;
    setup
}

/// Red's two heroes: T0's visitor, which entered its garrison (the garrison hero), and the
/// other, stepped onto T0's entrance (the visitor) when `visits`.
fn paired(rules: &GameRuleset, setup: &GameSetup, visits: bool) -> (GameState, [HeroId; 2]) {
    let mut game = built(rules, setup);
    let held = game.adventure().town_visitor(T0).unwrap();
    let other = game
        .adventure()
        .heroes()
        .iter()
        .find(|h| h.owner == RED && h.id != held)
        .unwrap()
        .id;
    let enter = TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    };
    run(rules, &mut game, RED, GameCommand::Town(enter)).unwrap();
    if visits {
        run(rules, &mut game, RED, step(other, ENTRANCE)).unwrap();
        assert_eq!(game.adventure().town_visitor(T0), Some(other));
    }
    assert_eq!(game.adventure().town_hero(T0).map(|h| h.id), Some(held));
    (game, [held, other])
}

fn step(hero: HeroId, to: Pos) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero {
        hero,
        path: vec![to],
    })
}

/// `hero` walked between T0's entrance and the tiles beside it until it stands on the entrance
/// with no movement points left (ADV-MOV-006's drop): a search over single steps.
fn exhausted(rules: &GameRuleset, game: &GameState, hero: HeroId) -> GameState {
    let mut open = vec![game.clone()];
    let mut seen = Vec::new();
    while let Some(game) = open.pop() {
        let on = game.adventure().hero(hero).unwrap();
        if on.pos == ENTRANCE && on.movement == 0 {
            return game;
        }
        if seen.contains(&(on.pos, on.movement)) {
            continue;
        }
        seen.push((on.pos, on.movement));
        for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let mut next = game.clone();
            if run(rules, &mut next, RED, step(hero, Pos::new(x, y, 0))).is_ok() {
                open.push(next);
            }
        }
    }
    panic!("no walk leaves the hero on the entrance without points");
}

/// Every artifact move from a place of `from` onto a place of `to` (its positions, its backpack's
/// indices up to its length), the cross moves of the two heroes one way.
fn cross(game: &GameState, (from, to): (HeroId, HeroId)) -> Vec<Manage> {
    let places = |hero: HeroId, extra: usize| {
        let details = game.hero(hero).unwrap();
        (0..details.worn.len())
            .map(|p| ArtifactPlace::Worn(Position(p)))
            .chain((0..details.backpack.len() + extra).map(ArtifactPlace::Backpack))
            .collect::<Vec<_>>()
    };
    let targets = places(to, 1);
    places(from, 0)
        .into_iter()
        .flat_map(|at| {
            targets.iter().map(move |&onto| Manage::Artifact {
                from: (from, at),
                to: (to, onto),
            })
        })
        .collect()
}

/// Checks the listing against `apply` over every cross move of the pair both ways: listed exactly
/// when admitted; returns how many were.
fn listed_iff_admitted(rules: &GameRuleset, game: &GameState, [a, b]: [HeroId; 2]) -> usize {
    let mut admitted = 0;
    for (from, to) in [(a, b), (b, a)] {
        let listed = legal_management(game, rules, Actor::Player(RED), from);
        for command in cross(game, (from, to)) {
            let applied = run(
                rules,
                &mut game.clone(),
                RED,
                GameCommand::Manage(command.clone()),
            );
            assert_eq!(listed.contains(&command), applied.is_ok(), "{command:?}");
            admitted += usize::from(applied.is_ok());
        }
    }
    admitted
}

/// Checks that no cross move of the pair is listed and each is refused `NotTogether`.
fn refused(rules: &GameRuleset, game: &GameState, pair: [HeroId; 2]) {
    assert_eq!(listed_iff_admitted(rules, game, pair), 0);
    let [held, other] = pair;
    for command in cross(game, (held, other)) {
        assert_eq!(
            run(rules, &mut game.clone(), RED, GameCommand::Manage(command)),
            Err(GameCommandError::Manage(ManageError::NotTogether))
        );
    }
}

// covers: TWN-ROW-006, GAM-MAN-001, GAM-MAN-002, HER-ART-005
#[test]
fn twn_quirk_40_a_computer_exchanges_artifacts_between_its_town_s_two_heroes() {
    let rules = rules(true);
    let (mut game, [held, visitor]) = paired(&rules, &two_heroes(&rules, false, 1), true);
    // Listed exactly when admitted, both ways (the garrison hero's worn artifacts onto the
    // visitor's positions and backpack).
    assert!(listed_iff_admitted(&rules, &game, [held, visitor]) > 0);
    // The garrison hero's Legs onto the visitor, then back: each hero's changes told to red.
    let legs = rules.core().artifact_by_key("t:legs").unwrap();
    let worn = |game: &GameState, hero| {
        let details = game.hero(hero).unwrap();
        details
            .worn
            .iter()
            .position(|a| a.is_some_and(|a| a.artifact == legs))
    };
    let at = ArtifactPlace::Worn(Position(worn(&game, held).unwrap()));
    let give = Manage::Artifact {
        from: (held, at),
        to: (visitor, at),
    };
    let events = run(&rules, &mut game, RED, GameCommand::Manage(give)).unwrap();
    for hero in [held, visitor] {
        assert!(
            events.iter().any(|e| matches!(
                *e,
                GameEvent::HeroChanged { player: RED, hero: h, .. } if h == hero
            )),
            "{events:?}"
        );
    }
    assert_eq!(worn(&game, held), None);
    assert!(worn(&game, visitor).is_some());
    // The other way, into the garrison hero's backpack.
    let back = Manage::Artifact {
        from: (visitor, at),
        to: (held, ArtifactPlace::Backpack(0)),
    };
    run(&rules, &mut game, RED, GameCommand::Manage(back)).unwrap();
    assert_eq!(worn(&game, visitor), None);
    assert_eq!(game.hero(held).unwrap().backpack.len(), 1);
    // And from the backpack onto the visitor's position.
    let worn_again = Manage::Artifact {
        from: (held, ArtifactPlace::Backpack(0)),
        to: (visitor, at),
    };
    run(&rules, &mut game, RED, GameCommand::Manage(worn_again)).unwrap();
    assert!(worn(&game, visitor).is_some());
    assert!(listed_iff_admitted(&rules, &game, [held, visitor]) > 0);
}

// covers: TWN-ROW-006, GAM-MAN-001, GAM-MAN-002
#[test]
fn every_other_town_pair_is_not_together() {
    // A human red (the human's screen moves none), Easy, the flag off (`strict-fixed`), the
    // visitor without points, a hero beside the town rather than on its entrance.
    let on = rules(true);
    let off = rules(false);
    let cases = [
        (&on, two_heroes(&on, true, 1), true),
        (&on, two_heroes(&on, false, 0), true),
        (&off, two_heroes(&off, false, 1), true),
        (&on, two_heroes(&on, false, 1), false),
    ];
    for (rules, setup, visits) in cases {
        let (game, pair) = paired(rules, &setup, visits);
        refused(rules, &game, pair);
    }
    // The visitor walked down to no points: refused; the computer's pair with points admitted.
    let (game, pair) = paired(&on, &two_heroes(&on, false, 1), true);
    assert!(listed_iff_admitted(&on, &game, pair) > 0);
    let tired = exhausted(&on, &game, pair[1]);
    assert_eq!(tired.adventure().town_visitor(T0), Some(pair[1]));
    refused(&on, &tired, pair);
}
