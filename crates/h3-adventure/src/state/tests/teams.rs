//! The teams in the adventure (GAM-TEM-001, GAM-TEM-002; E10 T3a, E10 design note §1 to §3): the
//! seats' teams checked dense, `allied` by state, one explored layer a team.

use h3_contracts::PlayerId;

use super::{allies, build, error, setup};
use crate::army::Beside;
use crate::setup::{Pos, SetupError};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

// covers: GAM-TEM-001
#[test]
fn the_seats_teams_must_be_dense() {
    // A team at or past the number of players.
    assert_eq!(error(|s| s.seats[1].team = 2), SetupError::Team(2));
    // A team below the highest used that no seat holds.
    assert_eq!(
        error(|s| {
            s.seats[0].team = 1;
            s.seats[1].team = 1;
        }),
        SetupError::Team(0)
    );
    // One team for both, or each its own, builds.
    assert!(build(&allies(setup())).is_ok());
    let mut swapped = setup();
    swapped.seats[0].team = 1;
    swapped.seats[1].team = 0;
    assert!(build(&swapped).is_ok());
}

// covers: GAM-TEM-001
#[test]
fn players_of_one_team_are_allies() {
    let state = build(&allies(setup())).unwrap();
    assert!(state.allied(RED, BLUE) && state.allied(BLUE, RED));
    assert_eq!(state.map().team(BLUE), Some(0));
    let apart = build(&setup()).unwrap();
    assert!(!apart.allied(RED, BLUE));
    assert!(apart.allied(BLUE, BLUE));
    assert_eq!(apart.map().team(BLUE), Some(1));
    // A player past the game's has no team and is allied with itself alone.
    let past = PlayerId::new(5);
    assert_eq!(apart.map().team(past), None);
    assert!(apart.allied(past, past));
    assert!(!apart.allied(past, RED) && !apart.allied(RED, past));
    assert!(!apart.allied(PlayerId::new(9), RED));
    assert_eq!(apart.explored(past), None);
    assert_eq!(apart.explored(PlayerId::new(9)), None);
}

// covers: GAM-TEM-002
#[test]
fn a_team_shares_one_explored_layer() {
    // Blue's hero underground, Red's on the surface: each start reveals its own level.
    let mut apart_setup = setup();
    apart_setup.heroes[0].pos = Pos::new(0, 0, 1);
    let below = Pos::new(0, 0, 1);
    let above = Pos::new(0, 0, 0);
    let apart = build(&apart_setup).unwrap();
    assert!(apart.is_explored(BLUE, below) && !apart.is_explored(RED, below));
    assert!(apart.is_explored(RED, above) && !apart.is_explored(BLUE, above));
    let shared = build(&allies(apart_setup)).unwrap();
    // The team's layer holds each member's reveals, and each member reads it.
    assert_eq!(shared.explored(RED), shared.explored(BLUE));
    for player in [RED, BLUE] {
        assert!(shared.is_explored(player, below) && shared.is_explored(player, above));
    }
    // Each viewer test walks its team's layer.
    let layers: alloc::vec::Vec<_> = shared.layers().collect();
    assert_eq!(layers.len(), 2);
    assert!(core::ptr::eq(layers[0].0, layers[1].0));
    assert!(!core::ptr::eq(
        apart.layers().next().unwrap().0,
        apart.layers().nth(1).unwrap().0
    ));
    // The layers and the teams are state (adventure state hash v31).
    assert_ne!(shared.state_hash(), apart.state_hash());
}

/// The army command `command` of red on `state` (no group), the state unchanged when refused.
fn manage(
    state: &mut crate::AdventureState,
    command: crate::ArmyCommand,
) -> Result<(), crate::ArmyCommandError> {
    manage_beside(state, command, Beside::Nothing)
}

/// [`manage`] with what red's open decision puts beside its armies.
fn manage_beside(
    state: &mut crate::AdventureState,
    command: crate::ArmyCommand,
    beside: Beside<&mut alloc::vec::Vec<h3_contracts::ArmyStack>>,
) -> Result<(), crate::ArmyCommandError> {
    let before = state.clone();
    let result = state.manage_army(&crate::testing::rules().1, RED, &command, beside);
    if result.is_err() {
        assert_eq!(*state, before);
    }
    result
}

// covers: GAM-TEM-003, ADV-GAR-003, ADV-ARM-002
#[test]
fn a_command_s_target_may_be_an_ally_s_hero_onto_its_empty_slots_alone() {
    use crate::{ArmyCommand, ArmyCommandError, ArmyRef, ArmySlot};
    use h3_contracts::HeroId;

    use super::{GOG, IMP, stack};
    // Red's hero 1 with imps in slot 0 and gogs in slot 1, blue's hero 5 with imps in slot 0, of
    // the rules' three slots. E10 T3b1: blue on red's team, its hero is a bar not red's, so a
    // command onto it is a gift into an empty slot (the one owner rule); the game holds the
    // meeting that names it.
    let (red, blue) = (HeroId::new(1), HeroId::new(5));
    let at = |hero, slot| ArmySlot {
        army: ArmyRef::Hero(hero),
        slot,
    };
    let armies = |mut setup: crate::setup::AdventureSetup| {
        setup.heroes[0].army = alloc::vec![stack(0, IMP, 12)];
        setup.heroes[1].army = alloc::vec![stack(0, IMP, 5), stack(1, GOG, 2)];
        setup
    };
    let ally = allies(armies(setup()));
    let army = |state: &crate::AdventureState, hero| state.hero(hero).unwrap().army.clone();
    let mut state = build(&ally).unwrap();
    let give = ArmyCommand::Move {
        from: at(red, 1),
        to: at(blue, 1),
    };
    manage(&mut state, give).unwrap();
    assert_eq!(army(&state, red), [stack(0, IMP, 5)]);
    assert_eq!(army(&state, blue), [stack(0, IMP, 12), stack(1, GOG, 2)]);
    // Red's last stack never leaves (ADV-ARM-002).
    let last = ArmyCommand::Move {
        from: at(red, 0),
        to: at(blue, 2),
    };
    assert_eq!(manage(&mut state, last), Err(ArmyCommandError::LastStack));
    // A split into an empty slot gives too.
    let mut state = build(&ally).unwrap();
    let split = ArmyCommand::Split {
        from: at(red, 0),
        to: at(blue, 2),
        count: 2,
    };
    manage(&mut state, split).unwrap();
    assert_eq!(army(&state, red), [stack(0, IMP, 3), stack(1, GOG, 2)]);
    assert_eq!(army(&state, blue), [stack(0, IMP, 12), stack(2, IMP, 2)]);
    // Onto an occupied slot of another creature (a swap), or a split onto one: `OnlyEmpty`. Onto
    // one of the same creature a move merges (E24 M6 T4b3b: the original's `swap_army_move`
    // merges before its owner test), never red's last stack (ADV-ARM-002). From blue's hero, or a
    // dismissal there: not red's hero.
    let mut state = build(&ally).unwrap();
    let swap = ArmyCommand::Move {
        from: at(red, 1),
        to: at(blue, 0),
    };
    assert_eq!(manage(&mut state, swap), Err(ArmyCommandError::OnlyEmpty));
    let merge = ArmyCommand::Move {
        from: at(red, 0),
        to: at(blue, 0),
    };
    manage(&mut state, merge).unwrap();
    assert_eq!(army(&state, red), [stack(1, GOG, 2)]);
    assert_eq!(army(&state, blue), [stack(0, IMP, 17)]);
    let mut state = build(&ally).unwrap();
    manage(&mut state, give).unwrap();
    assert_eq!(manage(&mut state, merge), Err(ArmyCommandError::LastStack));
    let mut state = build(&ally).unwrap();
    let onto = ArmyCommand::Split {
        from: at(red, 0),
        to: at(blue, 0),
        count: 1,
    };
    assert_eq!(manage(&mut state, onto), Err(ArmyCommandError::OnlyEmpty));
    for command in [
        ArmyCommand::Move {
            from: at(blue, 0),
            to: at(red, 2),
        },
        ArmyCommand::Dismiss { at: at(blue, 0) },
    ] {
        assert_eq!(
            manage(&mut state, command),
            Err(ArmyCommandError::NotYourHero(blue))
        );
    }
    // The split's range: into an empty slot of blue's, none onto a stack of it.
    let part = crate::testing::rules().1;
    assert_eq!(
        state.split_range(&part, RED, (at(red, 0), at(blue, 1)), Beside::Nothing),
        Some(1..=4)
    );
    assert_eq!(
        state.split_range(&part, RED, (at(red, 0), at(blue, 0)), Beside::Nothing),
        None
    );
    // The listed commands onto blue's army are the moves into its two empty slots and the merge
    // onto its imps (E24 M6 T4b3b).
    let listed = state.army_commands(
        &part,
        RED,
        (ArmyRef::Hero(red), Some(ArmyRef::Hero(blue))),
        Beside::Nothing,
    );
    let onto_blue: alloc::vec::Vec<_> = listed
        .iter()
        .filter_map(|command| match *command {
            ArmyCommand::Move { from, to } if to.army == ArmyRef::Hero(blue) => {
                Some((from.slot, to.slot))
            }
            _ => None,
        })
        .collect();
    assert_eq!(onto_blue, [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2)]);
    // Not allied: blue's hero is no target at all.
    let mut apart = build(&armies(setup())).unwrap();
    assert_eq!(
        manage(&mut apart, give),
        Err(ArmyCommandError::NotYourHero(blue))
    );
}

/// The team's knowledge (ADV-VIS-006, E10 T3b2; E10's increment 1's design note §6): what a
/// visit teaches its team (the original's tile bits, `tile_mark_visited_by_team` 0x4FBF90), each
/// ally told part by part (`ObjectKnown`); the visitor's owner's own (the original's player
/// record or dialog) stays its own.
mod knowledge {
    use std::vec;
    use std::vec::Vec;

    use h3_heroes::HeroDetails;

    use super::super::draws::object;
    use super::super::rewards::{
        AT, BLUE, GOLD, GUST, HERO, RED, RING, Rules, draw, full, hero, rules, setup_of, store,
        type_of,
    };
    use super::super::*;
    use crate::observe::{Known, KnownObject, KnownPart};
    use crate::setup::Holds;
    use crate::state::Resolved;
    use crate::testing::{LOGISTICS, started, stream};

    /// A game of the object of type `k` at [`AT`] drawn as `resolved`, red and blue allies when
    /// `team`.
    fn game(rules: &Rules, k: &str, resolved: Resolved, team: bool) -> AdventureState {
        let holds = match k {
            "t:shrine" => Holds::Spell(None),
            "t:hut" => Holds::Skills(None),
            _ => Holds::Nothing,
        };
        let setup = setup_of(vec![object(rules, AT.x, k, holds)]);
        let setup = if team { allies(setup) } else { setup };
        let mut state = started(rules, &setup).unwrap();
        draw(&mut state, 0, resolved, &[]);
        state
    }

    /// The parts `events` tell of the object at [`AT`], each with its viewers.
    fn told(rules: &Rules, k: &str, events: &[AdventureEvent]) -> Vec<(KnownPart, Viewers)> {
        let ty = type_of(rules, k);
        events
            .iter()
            .filter_map(|e| match e.kind {
                AdventureEventKind::ObjectKnown {
                    object_type,
                    anchor,
                    part,
                } => {
                    assert_eq!((object_type, anchor), (ty, AT));
                    Some((part, e.seen_by))
                }
                _ => None,
            })
            .collect()
    }

    /// Red's hero steps toward [`AT`], its details `details`: the outcome and the events.
    fn visit(
        rules: &Rules,
        state: &mut AdventureState,
        details: HeroDetails,
    ) -> (AdventureOutcome, Vec<AdventureEvent>) {
        let command = AdventureCommand::MoveHero {
            hero: HERO,
            path: vec![AT],
        };
        let mut events = Vec::new();
        let outcome = state
            .apply(
                &rules.0,
                &rules.1,
                &store(details),
                (RED, Weekday::FIRST, &mut stream()),
                &command,
                &mut events,
            )
            .unwrap();
        (outcome, events)
    }

    /// Red accepts the offer of `kind` of the object of type `k`, its hero's details `details`:
    /// the events.
    fn accept(
        rules: &Rules,
        state: &mut AdventureState,
        (k, kind): (&str, OfferKind),
        details: HeroDetails,
    ) -> Vec<AdventureEvent> {
        let offer = Offer {
            hero: HERO,
            object_type: type_of(rules, k),
            anchor: AT,
            kind,
        };
        let heroes = store(details);
        let mut events = Vec::new();
        state.accept_offer((&rules.0, &rules.1, &heroes), RED, &offer, &mut events);
        events
    }

    /// What `player` knows of the objects, as its observation shows it.
    fn known(rules: &Rules, state: &AdventureState, player: PlayerId) -> Vec<KnownObject> {
        state.observe(&rules.0, &rules.1, &[], player).known
    }

    /// The object of type `k` at [`AT`] known as `known`.
    fn entry(rules: &Rules, k: &str, known: Known) -> KnownObject {
        KnownObject {
            object_type: type_of(rules, k),
            anchor: AT,
            known,
        }
    }

    // covers: ADV-VIS-006
    #[test]
    fn an_ally_learns_a_shrine_s_spell_a_witch_hut_s_skill_and_the_tree_s_price() {
        let rules = rules(true);
        let blue = Viewers::NONE.with(BLUE);
        let cases = [
            (
                "t:shrine",
                Resolved::Spell(GUST),
                [KnownPart::Spell(Some(GUST))],
            ),
            ("t:shrine", Resolved::Nothing, [KnownPart::Spell(None)]),
            (
                "t:hut",
                Resolved::Skill(LOGISTICS),
                [KnownPart::Skill(Some(LOGISTICS))],
            ),
            ("t:hut", Resolved::Nothing, [KnownPart::Skill(None)]),
            (
                "t:tree",
                Resolved::Price(1),
                [KnownPart::Price(Some((GOLD, 2000)))],
            ),
            ("t:tree", Resolved::Price(0), [KnownPart::Price(None)]),
        ];
        for (k, resolved, parts) in cases {
            let mut s = game(&rules, k, resolved.clone(), true);
            let (_, events) = visit(&rules, &mut s, hero());
            // Blue alone is told, part by part, and knows it as red does.
            let expected: Vec<_> = parts.iter().map(|&part| (part, blue)).collect();
            assert_eq!(told(&rules, k, &events), expected, "{k}");
            assert!(s.knows(RED, 0) && s.knows(BLUE, 0));
            assert_eq!(known(&rules, &s, BLUE), known(&rules, &s, RED));
            assert_eq!(known(&rules, &s, BLUE).len(), 1);
            // A second visit tells nothing anew.
            let (_, again) = visit(&rules, &mut s, hero());
            assert_eq!(told(&rules, k, &again), [], "{k}");
            // An enemy learns nothing, and a game without allies tells nothing.
            let mut apart = game(&rules, k, resolved, false);
            let (_, events) = visit(&rules, &mut apart, hero());
            assert_eq!(told(&rules, k, &events), [], "{k}");
            assert!(apart.knows(RED, 0) && !apart.knows(BLUE, 0));
            assert_eq!(known(&rules, &apart, BLUE), []);
        }
        // An ally that learned it first leaves the visitor nothing to tell.
        let mut s = game(&rules, "t:shrine", Resolved::Spell(GUST), true);
        s.learn(BLUE, 0);
        let (_, events) = visit(&rules, &mut s, hero());
        assert_eq!(told(&rules, "t:shrine", &events), []);
        assert!(s.knows(RED, 0));
    }

    // covers: ADV-VIS-006
    #[test]
    fn an_ally_learns_a_wagon_s_tomb_s_or_pyramid_s_emptying_as_the_visit_left_it() {
        let rules = rules(true);
        let blue = Viewers::NONE.with(BLUE);
        // The Wagon: its resources taken, emptied.
        let mut s = game(&rules, "t:wagon", Resolved::Nothing, true);
        let (_, events) = visit(&rules, &mut s, hero());
        assert_eq!(
            told(&rules, "t:wagon", &events),
            [(KnownPart::Emptied(true), blue)]
        );
        assert_eq!(
            known(&rules, &s, BLUE),
            [entry(&rules, "t:wagon", Known::Emptied(true))]
        );
        // The Tomb after its question: a full backpack leaves its artifact, not emptied.
        let tomb = ("t:tomb", OfferKind::Search);
        let mut s = game(&rules, "t:tomb", Resolved::Artifact(RING), true);
        let (outcome, events) = visit(&rules, &mut s, hero());
        assert!(outcome.offer.is_some());
        assert_eq!(told(&rules, "t:tomb", &events), []);
        assert!(!s.knows(BLUE, 0));
        let events = accept(&rules, &mut s, tomb.clone(), full(hero()));
        assert_eq!(
            told(&rules, "t:tomb", &events),
            [(KnownPart::Emptied(false), blue)]
        );
        // Searched again with room: emptied, which the ally did not know yet (R-l5-3): told, as
        // the observation shows it.
        let events = accept(&rules, &mut s, tomb, hero());
        assert_eq!(
            told(&rules, "t:tomb", &events),
            [(KnownPart::Emptied(true), blue)]
        );
        assert_eq!(
            known(&rules, &s, BLUE),
            [entry(&rules, "t:tomb", Known::Emptied(true))]
        );
        // The Pyramid after its question: guarded, not emptied yet; looted, emptied.
        let pyramid = ("t:pyramid", OfferKind::SearchPyramid);
        for (emptied, part) in [
            (false, KnownPart::Emptied(false)),
            (true, KnownPart::Emptied(true)),
        ] {
            let mut s = game(&rules, "t:pyramid", Resolved::Spell(GUST), true);
            if emptied {
                s.visits_mut().empty(0);
            }
            let events = accept(&rules, &mut s, pyramid.clone(), hero());
            assert_eq!(told(&rules, "t:pyramid", &events), [(part, blue)]);
            assert!(s.knows(BLUE, 0));
        }
    }

    // covers: ADV-VIS-006
    #[test]
    fn the_corpse_s_the_lean_to_s_and_the_university_s_knowledge_is_the_visitor_s_own() {
        let rules = rules(true);
        let cases = [
            ("t:corpse", Resolved::Nothing),
            ("t:lean_to", Resolved::Nothing),
            ("t:university", Resolved::Skills(vec![LOGISTICS])),
        ];
        for (k, resolved) in cases {
            let mut s = game(&rules, k, resolved, true);
            let (_, events) = visit(&rules, &mut s, hero());
            assert_eq!(told(&rules, k, &events), [], "{k}");
            assert!(s.knows(RED, 0) && !s.knows(BLUE, 0), "{k}");
            assert_eq!(known(&rules, &s, BLUE), [], "{k}");
        }
    }
}

// covers: GAM-TEM-003, ADV-GAR-003, ADV-ARM-002
#[test]
fn an_ally_s_hero_a_computer_s_meeting_takes_from_counts_as_its_own_but_for_a_dismissal() {
    use crate::{ArmyCommand, ArmyCommandError, ArmyRef, ArmySlot};
    use h3_contracts::HeroId;

    use super::{GOG, IMP, stack};
    // E12 T41 (`ADV-QUIRK-90`): red's hero 1 with imps in slot 0 and gogs in slot 1, blue's hero
    // 5, an ally's, with imps in slot 0 and gogs in slot 2 (of the rules' three); the game names blue's hero beside.
    let (red, blue) = (HeroId::new(1), HeroId::new(5));
    let at = |hero, slot| ArmySlot {
        army: ArmyRef::Hero(hero),
        slot,
    };
    let mut armed = setup();
    armed.heroes[0].army = alloc::vec![stack(0, IMP, 12), stack(2, GOG, 3)];
    armed.heroes[1].army = alloc::vec![stack(0, IMP, 5), stack(1, GOG, 2)];
    let ally = allies(armed.clone());
    let army = |state: &crate::AdventureState, hero| state.hero(hero).unwrap().army.clone();
    let part = crate::testing::rules().1;
    let to = |from, to| ArmyCommand::Move { from, to };
    let split = |from, to, count| ArmyCommand::Split { from, to, count };
    // Each on a fresh state: a stack taken into an empty slot, a swap from either side, a merge,
    // a part taken, a stack moved and one merged within blue's own army.
    for (command, reds, blues) in [
        (
            to(at(blue, 2), at(red, 2)),
            &[stack(0, IMP, 5), stack(1, GOG, 2), stack(2, GOG, 3)][..],
            &[stack(0, IMP, 12)][..],
        ),
        (
            to(at(red, 1), at(blue, 0)),
            &[stack(0, IMP, 5), stack(1, IMP, 12)],
            &[stack(0, GOG, 2), stack(2, GOG, 3)],
        ),
        (
            to(at(blue, 0), at(red, 1)),
            &[stack(0, IMP, 5), stack(1, IMP, 12)],
            &[stack(0, GOG, 2), stack(2, GOG, 3)],
        ),
        (
            to(at(blue, 0), at(red, 0)),
            &[stack(0, IMP, 17), stack(1, GOG, 2)],
            &[stack(2, GOG, 3)],
        ),
        (
            split(at(blue, 0), at(red, 2), 4),
            &[stack(0, IMP, 5), stack(1, GOG, 2), stack(2, IMP, 4)],
            &[stack(0, IMP, 8), stack(2, GOG, 3)],
        ),
        (
            split(at(red, 0), at(blue, 0), 13),
            &[stack(0, IMP, 4), stack(1, GOG, 2)],
            &[stack(0, IMP, 13), stack(2, GOG, 3)],
        ),
        (
            to(at(blue, 0), at(blue, 1)),
            &[stack(0, IMP, 5), stack(1, GOG, 2)],
            &[stack(1, IMP, 12), stack(2, GOG, 3)],
        ),
    ] {
        let mut state = build(&ally).unwrap();
        manage_beside(&mut state, command, Beside::Ally(blue)).unwrap();
        assert_eq!(
            (&army(&state, red)[..], &army(&state, blue)[..]),
            (reds, blues),
            "{command:?}"
        );
    }
    // Blue's last stack never leaves it (ADV-ARM-002) but by a swap, and no stack of it is
    // dismissed.
    let mut state = build(&ally).unwrap();
    manage_beside(&mut state, to(at(blue, 2), at(red, 1)), Beside::Ally(blue)).unwrap();
    let last = to(at(blue, 0), at(red, 2));
    assert_eq!(
        manage_beside(&mut state, last, Beside::Ally(blue)),
        Err(ArmyCommandError::LastStack)
    );
    let mut state = build(&ally).unwrap();
    let dismiss = ArmyCommand::Dismiss { at: at(blue, 0) };
    assert_eq!(
        manage_beside(&mut state, dismiss, Beside::Ally(blue)),
        Err(ArmyCommandError::NotOwn)
    );
    // Listed from blue's hero: its two stacks onto every other slot of its army and onto every
    // slot of red's, no dismissal.
    let armies = (ArmyRef::Hero(blue), Some(ArmyRef::Hero(red)));
    let listed = state.army_commands(&part, RED, armies, Beside::Ally(blue));
    let moves: alloc::vec::Vec<_> = [0, 2]
        .into_iter()
        .flat_map(|from| {
            let within = (0..3)
                .filter(move |&to| to != from)
                .map(move |to| (blue, to));
            within
                .chain((0..3).map(|to| (red, to)))
                .map(move |(hero, slot)| to(at(blue, from), at(hero, slot)))
        })
        .collect();
    assert_eq!(listed, moves);
    // The splits' ranges both ways: into an empty slot, onto a stack of the creature.
    let range = |from, to| state.split_range(&part, RED, (from, to), Beside::Ally(blue));
    assert_eq!(range(at(blue, 0), at(red, 2)), Some(1..=11));
    assert_eq!(range(at(blue, 0), at(red, 0)), Some(1..=16));
    assert_eq!(range(at(red, 0), at(blue, 0)), Some(1..=16));
    assert_eq!(range(at(blue, 0), at(red, 1)), None);
    // Only the hero named, and only an ally's: another beside, and blue on another team, leave
    // blue's hero not red's.
    let mut other = build(&ally).unwrap();
    let mut apart = build(&armed).unwrap();
    let take = to(at(blue, 2), at(red, 2));
    let refused = Err(ArmyCommandError::NotYourHero(blue));
    let red_named = Beside::Ally(red);
    assert_eq!(manage_beside(&mut other, take, red_named), refused);
    assert_eq!(manage_beside(&mut apart, take, Beside::Ally(blue)), refused);
    assert_eq!(
        apart.army_commands(&part, RED, armies, Beside::Ally(blue)),
        []
    );
}
