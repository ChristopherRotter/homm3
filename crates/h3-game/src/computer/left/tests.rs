//! What the fair player's own visits left (E31 T7c; CPU-TRN-007): the list itself and its
//! encoding, the object values that read it, and the fair variant's weeks on a map of one object,
//! which it no longer visits again before the week turns.

use alloc::vec;

use h3_adventure::{AdventureCommand, ObjectSetup, TileMask};
use h3_contracts::PlayerId;
use h3_kernel::{Rng, StreamId};

use super::*;
use crate::computer::memory::{Memory, Turn};
use crate::computer::objects::tests::{Case, game, object, play, rules};
use crate::computer::start::Record;
use crate::computer::{Variant, turn};
use crate::{Actor, GameCommand, GameEvent, GameRuleset, apply};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The tile the object stands on, two steps from red's hero.
const AT: Pos = Pos::new(2, 2, 0);

// covers: CPU-TRN-007
#[test]
fn a_visit_empties_what_the_world_shows_full_again_and_a_dialog_says_what_is_left() {
    let (near, far) = (Pos::new(1, 5, 0), Pos::new(4, 2, 1));
    let mut left = Left::default();
    assert_eq!(left.at(near), None);
    for class in [
        Class::Dwelling,
        Class::MagicSpring,
        Class::MysticalGarden,
        Class::SeerHut,
        Class::WaterWheel,
        Class::Windmill,
    ] {
        let mut left = Left::default();
        left.visited(far, class);
        assert_eq!(left.at(far), Some(&[][..]), "{class:?}");
    }
    // Every other object's visit shows in the world.
    left.visited(far, Class::Arena);
    assert_eq!(left, Left::default());
    left.visited(far, Class::Dwelling);
    left.keep(far, vec![3, 0]);
    left.visited(near, Class::Windmill);
    assert_eq!(left.at(far), Some(&[3, 0][..]));
    assert_eq!(left, Left(vec![(near, vec![]), (far, vec![3, 0])]));
    // Its one encoding; cut short, none.
    let mut bytes = Vec::new();
    left.encode(&mut bytes);
    assert_eq!(Left::decode(&mut Reader(&bytes)), Some(left));
    for end in 0..bytes.len() {
        assert_eq!(Left::decode(&mut Reader(&bytes[..end])), None);
    }
}

// covers: CPU-TRN-007
#[test]
fn an_object_the_player_emptied_is_worth_what_it_left() {
    let rules = rules();
    let state = game(
        &rules,
        [
            "t:windmill",
            "t:mystic",
            "t:spring",
            "t:seer",
            "t:pair_dwelling",
        ]
        .into_iter()
        .zip(3..)
        .map(|(k, x)| object(&rules, k, Pos::new(x, 5, 0)))
        .collect(),
        |_| {},
    );
    let mut case = Case::new(&state, &rules);
    let worth = |case: &Case<'_>, x| case.value(Pos::new(x, 5, 0), 0).0;
    let full = worth(&case, 7);
    for x in 3..8 {
        assert!(worth(&case, x) > 0, "{x}");
        case.record.left.keep(Pos::new(x, 5, 0), vec![]);
        assert_eq!(worth(&case, x), 0, "{x}");
    }
    // The dwelling's gogs and imps: fewer left are worth less, all of them the week's.
    let week = state.adventure().dwelling_counts(4).unwrap().to_vec();
    case.record.left.keep(Pos::new(7, 5, 0), week.clone());
    assert_eq!(worth(&case, 7), full);
    case.record.left.keep(Pos::new(7, 5, 0), vec![0, week[1]]);
    let some = worth(&case, 7);
    assert!(0 < some && some < full, "{some} {full}");
}

/// The days of red's first six on which its hero stepped onto [`AT`], once for each step, played by
/// `variant` on the map with the object `k` there, blue's hero shut in the far corner.
fn visits(rules: &GameRuleset, k: &str, variant: Variant) -> Vec<u32> {
    let mut objects = vec![object(rules, k, AT)];
    objects.extend([(10, 10), (10, 11), (11, 10)].map(|(x, y)| ObjectSetup {
        object_type: None,
        visitable: TileMask::default(),
        ..object(rules, k, Pos::new(x, y, 0))
    }));
    let mut state = game(rules, objects, |s| {
        s.heroes[1].pos = Pos::new(11, 11, 0);
    });
    let (mut memory, mut rng) = (Memory::new(), Rng::for_stream(9, StreamId::AGENT));
    let mut days = Vec::new();
    // On the seventh a player without a town is out.
    while state.day() < 7 {
        let day = state.day();
        let command = variant.choose(&state, rules, RED, &mut memory, &mut rng);
        let command = command.unwrap();
        if let GameCommand::Adventure(AdventureCommand::MoveHero { path, .. }) = &command {
            days.extend((path.last() == Some(&AT)).then_some(day));
        }
        let ends = command == GameCommand::EndTurn;
        play(&mut state, rules, command);
        // One encoding holds what is left.
        assert_eq!(Memory::decode(&memory.encode()).as_ref(), Ok(&memory));
        if ends {
            let mut events: Vec<GameEvent> = Vec::new();
            let blue = Actor::Player(BLUE);
            apply(&mut state, rules, blue, GameCommand::EndTurn, &mut events).unwrap();
        }
    }
    days
}

// covers: CPU-TRN-007
#[test]
fn the_fair_player_visits_what_it_emptied_once_a_week() {
    // Both variants visit each object once: the faithful one reads the emptied object, the fair
    // one, whose world shows it full, remembers (without it, each day until its points are spent),
    // in its own time: without a town it looks for one first.
    let rules = rules();
    for k in [
        "t:windmill",
        "t:mystic",
        "t:hut_dwelling",
        "t:pair_dwelling",
    ] {
        for variant in [Variant::Fair, Variant::Faithful] {
            let days = visits(&rules, k, variant);
            assert_eq!(days.len(), 1, "{variant:?} {k}: {days:?}");
        }
    }
}

// covers: CPU-TRN-007
#[test]
fn a_new_week_forgets_what_the_last_one_s_visits_left() {
    let rules = rules();
    let state = game(&rules, vec![], |_| {});
    assert_eq!(state.day(), 1);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    for (last, kept) in [(1, true), (0, false)] {
        let mut record = Record::default();
        record.left.visited(AT, Class::Windmill);
        let turn = Turn {
            record,
            ..turn::start(&state, &rules, RED, None, &mut rng)
        };
        let last_turn = Some(Turn { day: last, ..turn });
        let turn = turn::start(&state, &rules, RED, last_turn, &mut rng);
        assert_eq!(turn.record.left.at(AT).is_some(), kept, "{last}");
    }
}
