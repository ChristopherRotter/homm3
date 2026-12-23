//! What the fair player's own visits left (E31 T7c; CPU-TRN-007): the list itself and its
//! encoding, the object values that read it, and the fair variant's weeks on a map of one object,
//! which it no longer visits again before the week turns; its weeks on a map whose puzzle leads it
//! to tiles with events it is not shown (E31 T7f3, AI-Q98).

use alloc::boxed::Box;
use alloc::vec;

use h3_adventure::{AdventureCommand, EventSetup, Holds, ObjectSetup, Scenery, TileMask};
use h3_content::TerrainId;
use h3_contracts::{HeroId, PlayerId};
use h3_kernel::{Rng, StreamId};

use super::*;
use crate::computer::grail::tests::{self as grail, GRAIL};
use crate::computer::memory::{Memory, Turn};
use crate::computer::objects::tests::{Case, game, object, play, rules};
use crate::computer::start::Record;
use crate::computer::{Variant, choose_fair, turn};
use crate::{Actor, GameCommand, GameEvent, GameRuleset, GameState, apply, legal_commands};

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
    assert_eq!(left.visits, [(near, vec![]), (far, vec![3, 0])]);
    // The tiles it was refused a dig on, each once; no visit's.
    assert!(!left.refuses(far));
    for pos in [far, near, far] {
        left.refuse(pos);
    }
    assert_eq!(left.refused, [near, far]);
    assert!(left.refuses(near) && left.refuses(far) && !left.refuses(AT));
    assert_eq!(left.at(near), Some(&[][..]));
    // Its one encoding; cut short, or the refused tiles out of order or twice, none.
    let mut bytes = Vec::new();
    left.encode(&mut bytes);
    assert_eq!(Left::decode(&mut Reader(&bytes)), Some(left));
    for end in 0..bytes.len() {
        assert_eq!(Left::decode(&mut Reader(&bytes[..end])), None);
    }
    for refused in [vec![far, near], vec![near, near]] {
        let mut bytes = Vec::new();
        let left = Left {
            refused,
            ..Left::default()
        };
        left.encode(&mut bytes);
        assert_eq!(Left::decode(&mut Reader(&bytes)), None);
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
        record.left.refuse(AT);
        let turn = Turn {
            record,
            ..turn::start(&state, &rules, RED, None, &mut rng)
        };
        let last_turn = Some(Turn { day: last, ..turn });
        let turn = turn::start(&state, &rules, RED, last_turn, &mut rng);
        assert_eq!(turn.record.left.at(AT).is_some(), kept, "{last}");
        assert_eq!(turn.record.left.refuses(AT), kept, "{last}");
    }
}

/// Red's hero.
const HERO: HeroId = HeroId::new(0);

/// The covered tile nearest to the place the puzzle leads to on [`grail`]'s map, on no coast: the
/// fair player's Grail target there, one step nearer than the Grail's own tile.
const NEAREST: Pos = Pos::new(3, 6, 0);

/// [`grail`]'s rules with the covered piece's picture over [`NEAREST`] and [`GRAIL`] alone.
fn dig_rules() -> GameRuleset {
    grail::rules_covering(vec![vec![0, 0x10, 0, 0, 0x04], vec![0x1E; 5]])
}

/// [`grail`]'s game after red's first Obelisk, with an event that fires for blue alone on each of
/// `events`: red is shown none of them.
fn dig_game(rules: &GameRuleset, events: &[Pos]) -> GameState {
    let event = |at: &Pos| ObjectSetup {
        holds: Holds::Event(Box::new(EventSetup {
            colours: 2,
            ..EventSetup::default()
        })),
        ..grail::placed(rules, Some("t:event"), (at.x, at.y), (0, 1), Scenery::Other)
    };
    let mut state = grail::game(rules, 1, |setup| {
        setup.map.objects.extend(events.iter().map(event));
        // The other Obelisk behind rock: no second piece.
        for x in [88, 98] {
            setup.map.tiles[x].terrain = TerrainId::from_raw(1);
        }
    });
    grail::visit(rules, &mut state);
    state
}

/// Red's hero's tile.
fn at(state: &GameState) -> Pos {
    state.adventure().hero(HERO).unwrap().pos
}

/// Whether `command` is a dig.
fn is_dig(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Adventure(AdventureCommand::Dig { .. })
    )
}

/// Red's first `count` days on [`dig_game`]'s map with `events` played by `variant`, blue's passed,
/// every command one the game accepts: the tile its hero stood on as each began, the digs (the
/// day and the tile) and its memory.
fn days(
    rules: &GameRuleset,
    events: &[Pos],
    variant: Variant,
    count: u32,
) -> (Vec<Pos>, Vec<(u32, Pos)>, Memory) {
    let mut state = dig_game(rules, events);
    let (mut memory, mut rng) = (Memory::new(), Rng::for_stream(9, StreamId::AGENT));
    let (mut stood, mut dug) = (vec![at(&state)], Vec::new());
    while state.day() <= count {
        let command = variant.choose(&state, rules, RED, &mut memory, &mut rng);
        let command = command.unwrap();
        assert_eq!(Memory::decode(&memory.encode()).as_ref(), Ok(&memory));
        dug.extend(is_dig(&command).then(|| (state.day(), at(&state))));
        let ends = command == GameCommand::EndTurn;
        play(&mut state, rules, command);
        if ends {
            let mut told: Vec<GameEvent> = Vec::new();
            let blue = Actor::Player(BLUE);
            apply(&mut state, rules, blue, GameCommand::EndTurn, &mut told).unwrap();
            stood.push(at(&state));
        }
    }
    (stood, dug, memory)
}

// covers: CPU-TRN-007, CPU-WLK-012, CPU-STA-009
#[test]
fn a_tile_the_fair_player_is_refused_a_dig_on_is_no_grail_target_until_the_week_turns() {
    let rules = dig_rules();
    // No event: it digs on the nearest covered tile, then on the next.
    let (_, dug, memory) = days(&rules, &[], Variant::Fair, 5);
    assert_eq!(dug, [(2, NEAREST), (4, GRAIL)]);
    assert_eq!(memory.last_record().unwrap().left, Left::default());
    // One on the nearest: a day's points there show no dig, so none is given; the next tile the
    // same day.
    let (stood, dug, memory) = days(&rules, &[NEAREST], Variant::Fair, 5);
    assert_eq!((stood[1], stood[2]), (NEAREST, GRAIL));
    assert_eq!(dug, [(3, GRAIL)]);
    let left = &memory.last_record().unwrap().left;
    assert_eq!(left.refused, [NEAREST]);
    // One on both: neither again before the week turns, on its eighth day; then each once more.
    let (stood, dug, memory) = days(&rules, &[NEAREST, GRAIL], Variant::Fair, 14);
    assert_eq!(dug, []);
    assert_eq!((stood[1], stood[8]), (NEAREST, NEAREST));
    assert_eq!(stood[2..8], [GRAIL; 6]);
    assert_eq!(stood[9..15], [GRAIL; 6]);
    let left = &memory.last_record().unwrap().left;
    assert_eq!(left.refused, [NEAREST, GRAIL]);
    // The faithful player reads the event: it never stands there, and remembers nothing.
    let (stood, dug, memory) = days(&rules, &[NEAREST], Variant::Faithful, 5);
    assert!(!stood.contains(&NEAREST), "{stood:?}");
    assert_eq!(dug, [(2, GRAIL)]);
    assert_eq!(memory.last_record().unwrap().left, Left::default());
}

// covers: CPU-TRN-007
#[test]
fn an_event_is_known_to_the_fair_player_as_its_hero_s_listing_shows_it_and_not_before() {
    // Two games, one with an event where the puzzle leads: one listing, one command, one memory
    // and one stream until red's hero stands on it with its day's points; then the listings differ
    // by the dig, and so do the commands.
    let rules = dig_rules();
    let mut games = [&[][..], &[NEAREST]].map(|events| dig_game(&rules, events));
    let mut seats = [(); 2].map(|()| (Memory::new(), Rng::for_stream(9, StreamId::AGENT)));
    let mut commands = 0;
    loop {
        let listed = [0, 1].map(|n| legal_commands(&games[n], &rules, Actor::Player(RED)));
        let [bare, hidden] = [0, 1].map(|n| {
            let (memory, rng) = &mut seats[n];
            choose_fair(&games[n], &rules, RED, memory, rng).unwrap()
        });
        if listed[0] != listed[1] {
            let hero = games[1].adventure().hero(HERO).unwrap();
            assert_eq!((hero.pos, hero.movement), (NEAREST, hero.max_movement));
            let digs = listed.map(|listed| listed.iter().any(is_dig));
            assert_eq!(digs, [true, false]);
            assert!(is_dig(&bare) && !is_dig(&hidden), "{bare:?} {hidden:?}");
            break;
        }
        assert_eq!(bare, hidden);
        assert_eq!(seats[0], seats[1]);
        commands += 1;
        for game in &mut games {
            play(game, &rules, bare.clone());
            if bare == GameCommand::EndTurn {
                let mut told: Vec<GameEvent> = Vec::new();
                let blue = Actor::Player(BLUE);
                apply(game, &rules, blue, GameCommand::EndTurn, &mut told).unwrap();
            }
        }
    }
    assert!(commands > 5, "{commands}");
}
