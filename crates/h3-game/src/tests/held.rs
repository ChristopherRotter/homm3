//! Tests of the held artifact's read (GAM-HER-004, HER-ART-001, -005; E24 M6 T9, design note
//! `docs/epics/E24-design-m6.md` §6.61): the hero without it, where it goes, what refuses it, of the
//! player's own heroes and onto its open meeting's ally's alone; and of the command that carries it
//! through several drops (HER-ART-009, §6.68).

use h3_heroes::{ArtifactPlace, CombineError, HeldStep, MoveError, Position, wearing};
use proptest::prelude::*;

use super::allies::{meet, setup_of};
use super::manage::{
    BLUE, BLUE_HERO, RED, RED_HERO, SECOND, art, artifact_move, game, manage_error, manage_rules,
    manage_setup, refused, run,
};
use super::*;

const fn worn(at: usize) -> ArtifactPlace {
    ArtifactPlace::Worn(Position(at))
}

const fn carried(at: usize) -> ArtifactPlace {
    ArtifactPlace::Backpack(at)
}

// covers: GAM-HER-004, HER-ART-001, HER-ART-005
#[test]
fn a_held_artifact_is_off_its_hero_and_goes_where_its_moves_do() {
    let rules = manage_rules();
    let state = game(&rules);
    let before = state.state_hash();
    let hero = |id| state.hero(id).unwrap();
    // The worn ring: off, its position takes it again, and it goes back there.
    let ring = held_artifact(&state, &rules, RED, (RED_HERO, worn(2)), RED_HERO, &[]).unwrap();
    assert_eq!(hero(RED_HERO).worn[2], Some(art(&rules, "t:ring")));
    assert_eq!(ring.details[0].1.worn[2], None);
    assert_eq!(ring.details[0].1.backpack, hero(RED_HERO).backpack);
    assert_eq!((ring.refusal, ring.back), (None, worn(2)));
    assert!(ring.takes.windows(2).all(|pair| pair[0] < pair[1]));
    // A carried one closes up, and is taken by the backpack it is off, full or not.
    let band = held_artifact(&state, &rules, RED, (RED_HERO, carried(0)), RED_HERO, &[]).unwrap();
    assert_eq!(band.details[0].1.backpack, hero(RED_HERO).backpack[1..]);
    assert_eq!(band.refusal, None);
    // Onto the player's other hero: its places, what it does without it.
    let other = held_artifact(&state, &rules, RED, (RED_HERO, carried(1)), SECOND, &[]).unwrap();
    assert_eq!(other.details[0].1.backpack, hero(RED_HERO).backpack[..1]);
    assert_eq!(other.refusal, None);
    // What the player sees of its heroes changes with it alone.
    let facts = observe(&state, &rules, Viewer::Player(RED));
    for (changed, now) in &ring.facts {
        let seen = facts.heroes.iter().find(|info| info.id == *changed);
        assert_ne!(seen.and_then(|info| info.facts.as_ref()), Some(now));
    }
    // Nothing there, no place at all, a hero not the player's, none such.
    let foreign = HeroId::new(1);
    let nobody = HeroId::new(99);
    for (off, onto) in [
        ((RED_HERO, worn(1)), RED_HERO),
        ((RED_HERO, worn(99)), RED_HERO),
        ((RED_HERO, carried(2)), RED_HERO),
        ((foreign, worn(2)), RED_HERO),
        ((nobody, worn(2)), RED_HERO),
        ((RED_HERO, worn(2)), foreign),
        ((RED_HERO, worn(2)), nobody),
    ] {
        assert_eq!(held_artifact(&state, &rules, RED, off, onto, &[]), None);
    }
    assert_eq!(state.state_hash(), before);
}

// covers: HER-ART-005, GAM-TEM-003
#[test]
fn a_held_artifact_goes_onto_a_combination_by_two_moves() {
    // E24 M6 T9 (design note §6.57): red's hero wears the ring and the band, its other hero the
    // pair, whose second position the band's stays worn on red's: the pair goes to a backpack
    // first, the wearer's, else the other's when that one is full, else in hand.
    let rules = manage_rules();
    let most = usize::from(rules.core().hero_params().unwrap().backpack);
    let full = vec![art(&rules, "t:charm"); most];
    let lifted = |bags: [&[_]; 2], met: bool| {
        let mut setup = if met {
            setup_of(&rules, true)
        } else {
            manage_setup(&rules)
        };
        let worn = [vec!["t:ring", "t:band"], vec!["t:pair"]];
        for (hero, (worn, bag)) in [0, 2].into_iter().zip(worn.iter().zip(bags)) {
            let worn: Vec<_> = worn.iter().map(|key| art(&rules, key)).collect();
            setup.heroes[hero].details.artifacts = Some(HeroArtifactsSetup {
                worn: wearing(rules.core(), &worn),
                backpack: bag.to_vec(),
            });
        }
        let mut state = GameState::new(&rules, &setup, 1)
            .unwrap()
            .endless_if_one_team();
        if met {
            meet(&mut state, &rules);
        }
        let held = held_artifact(
            &state,
            &rules,
            RED,
            (RED_HERO, worn_at(&state)),
            SECOND,
            &[],
        )
        .unwrap();
        (held.takes, held.lifts)
    };
    let at = Position(2);
    let one = &full[..1];
    let lift = |bag, index| {
        vec![HeldLift {
            at,
            to: Some((bag, index)),
        }]
    };
    assert_eq!(lifted([one, one], false), (vec![], lift(SECOND, 1)));
    assert_eq!(lifted([one, &full], false), (vec![], lift(RED_HERO, 1)));
    // Both full: in hand until it has a place (HER-ART-009).
    let in_hand = vec![HeldLift { at, to: None }];
    assert_eq!(lifted([&full, &full], false), (vec![], in_hand));
    // Nothing goes off the met ally's hero.
    assert_eq!(lifted([one, one], true), (vec![], vec![]));
}

/// Where red's hero wears the ring.
fn worn_at(state: &GameState) -> ArtifactPlace {
    let hero = state.hero(RED_HERO).unwrap();
    worn(hero.worn.iter().position(Option::is_some).unwrap())
}

// covers: GAM-HER-004, GAM-TEM-003, HER-ART-005
#[test]
fn a_held_artifact_is_given_to_the_met_ally_and_a_full_backpack_refuses_it() {
    let rules = manage_rules();
    let most = usize::from(rules.core().hero_params().unwrap().backpack);
    let machine = art(&rules, "t:cart_art");
    for full in [false, true] {
        let mut setup = setup_of(&rules, true);
        let red = setup.heroes[0].details.artifacts.as_mut().unwrap();
        red.worn = wearing(rules.core(), &[machine]);
        if full {
            let artifacts = setup.heroes[2].details.artifacts.as_mut().unwrap();
            artifacts.backpack = vec![art(&rules, "t:charm"); most];
        }
        let mut state = GameState::new(&rules, &setup, 1)
            .unwrap()
            .endless_if_one_team();
        let off = (RED_HERO, carried(1));
        let asked = |state: &GameState| held_artifact(state, &rules, RED, off, SECOND, &[]);
        assert_eq!(asked(&state), None);
        meet(&mut state, &rules);
        let held = asked(&state).unwrap();
        assert_eq!(held.refusal, full.then_some(HeldRefusal::Full));
        // A war machine no backpack carries, its hero's own neither; its position takes it.
        for (onto, full) in [(SECOND, full), (RED_HERO, false)] {
            let off = (RED_HERO, worn(1));
            let held = held_artifact(&state, &rules, RED, off, onto, &[]).unwrap();
            let refusal = if full {
                HeldRefusal::Full
            } else {
                HeldRefusal::Large
            };
            assert_eq!(held.refusal, Some(refusal));
            // Its own place is no move (HER-ART-005): its screen's own to light.
            let takes = if onto == SECOND {
                vec![Position(1)]
            } else {
                vec![]
            };
            assert_eq!((held.takes, held.back), (takes, worn(1)));
        }
        // Nothing is taken off the ally's hero.
        let theirs = (SECOND, carried(0));
        assert_eq!(
            held_artifact(&state, &rules, RED, theirs, RED_HERO, &[]),
            None
        );
    }
}

// covers: GAM-TEM-005, GAM-TEM-003
#[test]
fn a_trade_s_other_player_sees_the_acting_one_s_hero_without_what_it_holds() {
    let rules = manage_rules();
    let mut state = trades::met(&rules);
    let hash = state.state_hash();
    let (ring, bag) = (worn(2), carried(0));
    // Red acts: its hero without the artifact, its facts as red reads them itself.
    for place in [ring, bag] {
        let seen = trade_held(&state, &rules, RED, place, &[]).unwrap();
        let own = held_artifact(&state, &rules, RED, (RED_HERO, place), RED_HERO, &[]).unwrap();
        assert_eq!((seen.hero, &seen.details), (RED_HERO, &own.details[0].1));
        let now = hero_facts_of(&state, &rules, RED_HERO);
        let without = own.facts.into_iter().find(|(hero, _)| *hero == RED_HERO);
        assert_eq!(seen.facts, without.map(|(_, facts)| facts).or(now));
    }
    // Nothing there; blue, who waits; then red, the action passed.
    assert_eq!(trade_held(&state, &rules, RED, worn(1), &[]), None);
    let blues = carried(0);
    assert!(!state.hero(SECOND).unwrap().backpack.is_empty());
    assert_eq!(trade_held(&state, &rules, BLUE, blues, &[]), None);
    trades::pass(&mut state, &rules, RED);
    let seen = trade_held(&state, &rules, BLUE, blues, &[]).unwrap();
    assert_eq!(seen.hero, SECOND);
    assert_eq!(
        seen.details.backpack,
        state.hero(SECOND).unwrap().backpack[1..]
    );
    assert_eq!(trade_held(&state, &rules, RED, ring, &[]), None);
    // The band put on the ring's position, the ring in hand: the hero so, as the original's record of
    // it; nothing for steps that leave nothing in hand or name the other's hero.
    let on = drop_on(SECOND, worn(2));
    let seen = trade_held(&state, &rules, BLUE, blues, &[on]).unwrap();
    let mut now = state.hero(SECOND).unwrap().clone();
    now.worn[2] = Some(now.backpack.remove(0));
    assert_eq!(seen.details, now);
    for last in [drop_on(SECOND, worn(3)), drop_on(RED_HERO, worn(2))] {
        let seen = trade_held(&state, &rules, BLUE, blues, &[on, last]);
        assert_eq!(seen, None, "{last:?}");
    }
    trades::pass(&mut state, &rules, BLUE);
    assert_eq!(state.state_hash(), hash);
    // No trade: the same two heroes met on one machine.
    let mut alone = game(&rules);
    assert_eq!(trade_held(&alone, &rules, RED, ring, &[]), None);
    alone = GameState::new(&rules, &setup_of(&rules, true), 1).unwrap();
    meet(&mut alone, &rules);
    assert_eq!(trade_held(&alone, &rules, RED, ring, &[]), None);
}

// covers: GAM-SPL-002, GAM-HER-004
#[test]
fn a_book_over_a_window_lists_what_the_hero_wears_there() {
    // E24 M6 T9 (`altar_worn_click` 0x5632A0): the ring grants a spell. Worn, off the hero its spell is
    // gone, on its other position there still; carried, put on it is there.
    let rules = manage::manage_rules_edited(&[], |pack| {
        let ring = pack.artifacts.iter_mut().find(|a| a.key == key("t:ring"));
        let grant = h3_content::SpellGrant::Spell(key("t:gate"));
        ring.unwrap().effects = vec![HeroEffect::Spells { grant }];
    });
    let book = |state: &GameState, moved: &[(ArtifactPlace, Option<Position>)]| {
        let book = book_with(state, &rules, RED, RED_HERO, moved)?;
        Some(book.iter().map(|s| s.spell).collect::<Vec<_>>())
    };
    let gate = vec![rules.core().spell_by_key("t:gate").unwrap()];
    let off = |place| (place, None);
    let on = |place, at| (place, Some(Position(at)));
    let mut state = game(&rules);
    let hash = state.state_hash();
    let (ring, band, charm) = (worn(2), carried(0), carried(1));
    assert_eq!(book(&state, &[]), Some(gate.clone()));
    assert_eq!(book(&state, &[off(ring)]), Some(vec![]));
    assert_eq!(book(&state, &[off(band)]), Some(gate.clone()));
    let both = [on(band, 2), on(ring, 3)];
    assert_eq!(book(&state, &both), Some(gate.clone()));
    // The charm, carried after the band, off with it: each by its own place.
    let all = [off(band), off(charm), off(ring)];
    assert_eq!(book(&state, &all), Some(vec![]));
    // Refused whole: nothing there, one named twice, more than it has, a position that does not
    // take it or is taken, another player's hero or none.
    let many = vec![off(band); 99];
    for moved in [
        &[off(worn(1))][..],
        &[off(carried(2))],
        &[off(ring), off(ring)],
        &many,
        &[on(band, 0)],
        &[on(band, 2)],
        &[on(band, 99)],
        &[on(worn(1), 3)],
    ] {
        assert_eq!(book(&state, moved), None, "{moved:?}");
    }
    for hero in [HeroId::new(1), HeroId::new(99)] {
        assert_eq!(book_with(&state, &rules, RED, hero, &[off(ring)]), None);
    }
    assert_eq!(state.state_hash(), hash);
    // The same as with the moves made, as the Altar's leave does; then the ring put on from there.
    let command = artifact_move((RED_HERO, ring), (RED_HERO, carried(2)));
    let before = book(&state, &[off(ring)]);
    run(&mut state, &rules, Actor::Player(RED), command).unwrap();
    assert_eq!(book(&state, &[]), before);
    assert_eq!(book(&state, &[on(carried(2), 3)]), Some(gate));
}

const RED_ACTOR: Actor = Actor::Player(RED);

const fn drop_on(hero: HeroId, at: ArtifactPlace) -> HeldStep {
    HeldStep::Drop { hero, at }
}

const fn held(from: (HeroId, ArtifactPlace), steps: Vec<HeldStep>) -> GameCommand {
    GameCommand::Manage(Manage::Held { from, steps })
}

/// Red's two heroes met, both backpacks full: the first wears the ring and the band, the second the
/// pair, which needs both ring positions.
fn full_meeting(rules: &GameRuleset) -> GameState {
    let most = usize::from(rules.core().hero_params().unwrap().backpack);
    let mut setup = manage_setup(rules);
    for (hero, worn) in [(0, vec!["t:ring", "t:band"]), (2, vec!["t:pair"])] {
        let worn: Vec<_> = worn.iter().map(|key| art(rules, key)).collect();
        setup.heroes[hero].details.artifacts = Some(HeroArtifactsSetup {
            worn: wearing(rules.core(), &worn),
            backpack: vec![art(rules, "t:charm"); most],
        });
    }
    let mut state = GameState::new(rules, &setup, 1)
        .unwrap()
        .endless_if_one_team();
    meet(&mut state, rules);
    state
}

// covers: HER-ART-009, HER-ART-005, GAM-HER-004
#[test]
fn three_artifacts_change_places_by_one_command_with_both_backpacks_full() {
    // The original's presses (`swap_worn_click` 0x5AF590): the ring onto the pair, the pair onto the
    // band, the band beside the ring. The read shows each of them, the game changes at the last.
    let rules = manage_rules();
    let mut state = full_meeting(&rules);
    let hash = state.state_hash();
    let from = (RED_HERO, worn(2));
    let steps = [
        drop_on(SECOND, worn(2)),
        drop_on(RED_HERO, worn(3)),
        drop_on(SECOND, worn(3)),
    ];
    let read = |state: &GameState, onto, n: usize| {
        held_artifact(state, &rules, RED, from, onto, &steps[..n])
    };
    let at = |places: &[usize]| places.iter().copied().map(Position).collect::<Vec<_>>();
    // The ring in hand: onto the pair, which has no place then.
    let first = read(&state, SECOND, 0).unwrap();
    let in_hand = HeldLift {
        at: Position(2),
        to: None,
    };
    assert_eq!((first.takes, first.lifts), (at(&[]), vec![in_hand]));
    // The pair in hand: back, or where the band is; no backpack.
    let kinds = |held: &HeldArtifact, hero: HeroId| {
        let (_, details) = held.details.iter().find(|(id, _)| *id == hero).unwrap();
        [2, 3].map(|at| details.worn[at])
    };
    let [ring, band, pair] = ["t:ring", "t:band", "t:pair"].map(|key| Some(art(&rules, key)));
    for (onto, takes) in [(SECOND, at(&[2])), (RED_HERO, at(&[3]))] {
        let held = read(&state, onto, 1).unwrap();
        assert_eq!((&held.takes, &held.lifts), (&takes, &vec![]), "{onto:?}");
        assert_eq!(held.refusal, Some(HeldRefusal::Full));
        // Given to either it would go into a backpack that is full (the original loses it there).
        let end = carried(state.hero(onto).unwrap().backpack.len());
        assert_eq!(held.back, end);
        assert_eq!(kinds(&held, RED_HERO), [None, band]);
        assert_eq!(kinds(&held, SECOND), [ring, None]);
        assert!(
            held.facts
                .iter()
                .all(|(hero, _)| [RED_HERO, SECOND].contains(hero))
        );
    }
    // The band in hand: back onto the pair's, onto the ring or beside it.
    let last = read(&state, SECOND, 2).unwrap();
    assert_eq!((last.takes, last.back), (at(&[2, 3]), worn(3)));
    assert_eq!(read(&state, RED_HERO, 2).unwrap().takes, at(&[3]));
    // Nothing in hand: nothing to show; nothing changed so far.
    assert_eq!(read(&state, SECOND, 3), None);
    assert_eq!(state.state_hash(), hash);
    let short = held(from, steps[..2].to_vec());
    let error = manage_error(ManageError::InHand);
    assert_eq!(refused(&mut state, &rules, RED_ACTOR, short), error);
    let events = run(&mut state, &rules, RED_ACTOR, held(from, steps.to_vec())).unwrap();
    assert!(
        events
            .iter()
            .all(|event| matches!(event, GameEvent::HeroChanged { player: RED, .. }))
    );
    assert_eq!(events.len(), 6);
    let on = |hero| [2, 3].map(|at| state.hero(hero).unwrap().worn[at]);
    assert_eq!((on(RED_HERO), on(SECOND)), ([None, pair], [ring, band]));
}

// covers: HER-ART-009, GAM-MAN-001, GAM-MAN-002
#[test]
fn a_held_artifact_s_command_is_checked_whole_and_never_listed() {
    let rules = manage_rules();
    let mut state = full_meeting(&rules);
    let ring = (RED_HERO, worn(2));
    let on = drop_on(SECOND, worn(2));
    let own = drop_on(RED_HERO, worn(2));
    let build = |hero, at| HeldStep::Assemble {
        hero,
        at: Position(at),
    };
    let refuses = |state: &mut GameState, from, steps: Vec<HeldStep>| {
        refused(state, &rules, RED_ACTOR, held(from, steps))
    };
    let artifact = |error| manage_error(ManageError::Artifact(error));
    let apart = manage_error(ManageError::NotTogether);
    for (from, steps, error) in [
        (ring, vec![], manage_error(ManageError::InHand)),
        (ring, vec![on; 65], manage_error(ManageError::TooManySteps)),
        (
            (RED_HERO, worn(1)),
            vec![on],
            artifact(MoveError::NoArtifact(worn(1))),
        ),
        // The first two drops hold, the third does not: none is made.
        (
            ring,
            vec![on, drop_on(RED_HERO, worn(3)), drop_on(SECOND, worn(0))],
            artifact(MoveError::CannotPlace(worn(0))),
        ),
        (
            ring,
            vec![on, build(SECOND, 0)],
            manage_error(ManageError::Combine(CombineError::NoArtifact(Position(0)))),
        ),
        // Blue's hero, and one the game does not have.
        (ring, vec![on, drop_on(BLUE_HERO, worn(2))], apart),
        (ring, vec![drop_on(HeroId::new(99), worn(2))], apart),
        (
            (BLUE_HERO, worn(2)),
            vec![on],
            manage_error(ManageError::NotYourHero(BLUE_HERO)),
        ),
    ] {
        assert_eq!(refuses(&mut state, from, steps.clone()), error, "{steps:?}");
    }
    let blue = refused(
        &mut state,
        &rules,
        Actor::Player(BLUE),
        held(ring, vec![own]),
    );
    assert_eq!(blue, GameCommandError::NotYourTurn(BLUE));
    let read = |onto, steps: &[HeldStep]| held_artifact(&state, &rules, RED, ring, onto, steps);
    assert_eq!(read(SECOND, &vec![on; 65]), None);
    assert_eq!(read(BLUE_HERO, &[on]), None);
    assert_eq!(read(SECOND, &[drop_on(BLUE_HERO, worn(2))]), None);
    assert_eq!(read(SECOND, &[drop_on(SECOND, worn(0))]), None);
    assert!(
        [RED_HERO, SECOND]
            .into_iter()
            .flat_map(|hero| legal_management(&state, &rules, RED_ACTOR, hero))
            .all(|command| !matches!(command, Manage::Held { .. }))
    );
    // With no meeting open one hero's own alone.
    let mut alone = game(&rules);
    let error = refuses(&mut alone, ring, vec![drop_on(SECOND, worn(2))]);
    assert_eq!(error, apart);
    let own = vec![drop_on(RED_HERO, worn(3))];
    run(&mut alone, &rules, RED_ACTOR, held(ring, own)).unwrap();
    assert_eq!(
        alone.hero(RED_HERO).unwrap().worn[3],
        Some(art(&rules, "t:ring"))
    );
}

// covers: HER-ART-009, GAM-TEM-003, GAM-TEM-005
#[test]
fn nothing_of_an_ally_s_hero_is_taken_through_the_hand() {
    // MCL-Q214 (a): on one machine and in a trade, whoever acts, what is in hand is given to the
    // met ally's hero as by a move (an empty position, its backpack), and nothing is taken of it.
    let rules = manage_rules();
    let mut one = GameState::new(&rules, &setup_of(&rules, true), 1)
        .unwrap()
        .endless_if_one_team();
    meet(&mut one, &rules);
    let mut trade = trades::met(&rules);
    trades::pass(&mut trade, &rules, RED);
    for (mut state, player, own, theirs) in [
        (one, RED, RED_HERO, SECOND),
        (trades::met(&rules), RED, RED_HERO, SECOND),
        (trade, BLUE, SECOND, RED_HERO),
    ] {
        let actor = Actor::Player(player);
        let ally = GameCommandError::AllyHero(theirs);
        // The band onto its own ring, the ring in hand: the ally's wears one beside a free position.
        let band = (own, carried(0));
        let on = drop_on(own, worn(2));
        let build = |at| HeldStep::Assemble { hero: theirs, at };
        let part = |at| HeldStep::Disassemble { hero: theirs, at };
        for (from, steps) in [
            (
                band,
                vec![on, drop_on(theirs, worn(2)), drop_on(own, worn(3))],
            ),
            (band, vec![on, build(Position(2)), drop_on(own, worn(3))]),
            (band, vec![on, part(Position(2)), drop_on(own, worn(3))]),
            ((theirs, carried(0)), vec![drop_on(own, carried(0))]),
            ((theirs, carried(0)), vec![drop_on(theirs, carried(0))]),
        ] {
            let error = refused(&mut state, &rules, actor, held(from, steps.clone()));
            assert_eq!(error, ally, "{player:?} {steps:?}");
            for onto in [own, theirs] {
                let read = held_artifact(
                    &state,
                    &rules,
                    player,
                    from,
                    onto,
                    &steps[..2.min(steps.len())],
                );
                assert_eq!(read, None, "{player:?} {steps:?}");
            }
        }
        let read = held_artifact(&state, &rules, player, band, theirs, &[on]).unwrap();
        // The original lights the ring's position too (its window takes nothing there).
        assert_eq!(read.takes, [Position(2), Position(3)]);
        assert_eq!(read.details.len(), 1);
        assert_eq!((read.back, read.refusal), (worn(3), None));
        for to in [worn(3), carried(2)] {
            let [mut moved, mut given] = [state.clone(), state.clone()];
            for command in [
                artifact_move(band, (own, worn(2))),
                artifact_move((own, carried(0)), (theirs, to)),
            ] {
                run(&mut moved, &rules, actor, command).unwrap();
            }
            let events = run(
                &mut given,
                &rules,
                actor,
                held(band, vec![on, drop_on(theirs, to)]),
            );
            assert_eq!(moved.state_hash(), given.state_hash());
            let of = |event: &GameEvent| matches!(event, GameEvent::HeroChanged { hero, .. } if *hero == theirs);
            assert!(events.unwrap().iter().any(of));
        }
        let end = state.hero(own).unwrap().backpack.len() - 1;
        let turned = vec![drop_on(own, carried(end))];
        run(&mut state, &rules, actor, held(band, turned)).unwrap();
    }
    // The visited hero's owner's other hero is not the trade's.
    let mut state = trades::met(&rules);
    trades::pass(&mut state, &rules, RED);
    let other = held(
        (BLUE_HERO, carried(0)),
        vec![drop_on(BLUE_HERO, carried(0))],
    );
    let error = refused(&mut state, &rules, Actor::Player(BLUE), other);
    assert_eq!(error, GameCommandError::NotYourTurn(BLUE));
}

/// A step for the property, of red's heroes and now and then of blue's.
fn any_step() -> impl Strategy<Value = HeldStep> {
    let hero = || prop_oneof![4 => Just(RED_HERO), 4 => Just(SECOND), 1 => Just(BLUE_HERO)];
    let place = prop_oneof![6 => (0usize..5).prop_map(worn), 1 => (0usize..3).prop_map(carried)];
    let at = || (0usize..5).prop_map(Position);
    prop_oneof![
        6 => (hero(), place).prop_map(|(hero, at)| HeldStep::Drop { hero, at }),
        1 => (hero(), at()).prop_map(|(hero, at)| HeldStep::Assemble { hero, at }),
        1 => (hero(), at()).prop_map(|(hero, at)| HeldStep::Disassemble { hero, at }),
    ]
}

proptest! {
    // Any list, the full backpacks' meeting and one with room: refused, the state as it was; taken,
    // no artifact lost or doubled (the pair as its two parts), the same again from the same state,
    // and the read before the last drop had shown its place.
    // covers: HER-ART-009
    #[test]
    fn a_held_artifact_s_command_is_all_of_it_or_nothing(
        full in any::<bool>(),
        from in (prop_oneof![Just(RED_HERO), Just(SECOND)], (0usize..5).prop_map(worn)),
        steps in proptest::collection::vec(any_step(), 0..5),
    ) {
        let rules = manage_rules();
        let mut state = if full {
            full_meeting(&rules)
        } else {
            let mut state = game(&rules);
            meet(&mut state, &rules);
            state
        };
        let kinds = |state: &GameState| {
            let heroes = [RED_HERO, SECOND].map(|hero| state.hero(hero).unwrap());
            let all = heroes.into_iter().flat_map(|d| d.worn.iter().flatten().chain(&d.backpack));
            let pair = art(&rules, "t:pair").artifact;
            let parts = ["t:ring", "t:band"].map(|key| art(&rules, key).artifact);
            let mut kinds: Vec<_> = all
                .flat_map(|item| if item.artifact == pair { parts.to_vec() } else { vec![item.artifact] })
                .collect();
            kinds.sort_unstable();
            kinds
        };
        let (before, held_before) = (state.clone(), kinds(&state));
        let command = held(from, steps.clone());
        let mut events = Vec::new();
        let taken = apply(&mut state, &rules, RED_ACTOR, command.clone(), &mut events);
        if taken.is_err() {
            prop_assert_eq!(&state, &before);
            prop_assert!(events.is_empty());
        } else {
            prop_assert_eq!(kinds(&state), held_before);
            let mut again = before.clone();
            apply(&mut again, &rules, RED_ACTOR, command, &mut NoopSink).unwrap();
            prop_assert_eq!(again.state_hash(), state.state_hash());
            // The last drop, and what was built after it.
            let last = steps.iter().rposition(|step| matches!(step, HeldStep::Drop { .. })).unwrap();
            if let (HeldStep::Drop { hero, at: ArtifactPlace::Worn(at) }, true) = (steps[last], last > 0) {
                let shown = held_artifact(&before, &rules, RED, from, hero, &steps[..last]).unwrap();
                prop_assert!(shown.takes.contains(&at));
            }
        }
    }
}

// covers: HER-ART-009
#[test]
fn one_drop_through_the_hand_is_the_move() {
    let rules = manage_rules();
    let ring = (RED_HERO, worn(2));
    for to in [(RED_HERO, worn(3)), (RED_HERO, carried(1))] {
        let [mut moved, mut dropped] = [game(&rules), game(&rules)];
        run(&mut moved, &rules, RED_ACTOR, artifact_move(ring, to)).unwrap();
        let command = held(ring, vec![drop_on(to.0, to.1)]);
        run(&mut dropped, &rules, RED_ACTOR, command).unwrap();
        assert_eq!(moved.state_hash(), dropped.state_hash());
    }
}
