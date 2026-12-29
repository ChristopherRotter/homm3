//! What a computer's turn shows the others (E24 L6): the heroes it selects, its hourglass.

use super::super::memory::ZEROED;
use super::*;

/// The turn fixture's frame of the first day's first pass with `spent` set aside.
fn frame_with(game: &GameState, spent: Vec<(HeroId, u32)>) -> Turn {
    Turn {
        day: game.day(),
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
        record: sample_record(),
        selected: None,
        spent,
        walk: None,
        errand: None,
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    }
}

/// Red's two heroes on the map (Blue's lies between them by its id).
fn reds(game: &GameState) -> [HeroId; 2] {
    let heroes = game.adventure().heroes().iter();
    let ids: Vec<HeroId> = (heroes.filter(|hero| hero.owner == RED))
        .map(|hero| hero.id)
        .collect();
    ids.try_into().unwrap()
}

// covers: CPU-WLK-010
#[test]
fn the_heroes_a_shown_turn_selects_are_kept_whether_they_do_anything_or_not() {
    // Red's two heroes find no destination: the turn's one command is its End Turn, and both had
    // their turn.
    let (rules, start) = town_game(|setup| red_hero(setup, Pos::new(0, 3, 0), 5));
    let mut memory = Memory::new();
    memory.show(true);
    let mut game = start.clone();
    assert_eq!(turn(&mut game, &rules, &mut memory), [GameCommand::EndTurn]);
    assert_eq!(memory.take_selected(), reds(&game));
    assert_eq!(memory.take_selected(), []);
    // Not shown (the default, a decoded memory's too), none is kept; the game is the same.
    let mut hidden = Memory::new();
    let mut game = start;
    assert_eq!(turn(&mut game, &rules, &mut hidden), [GameCommand::EndTurn]);
    assert_eq!(hidden.take_selected(), []);
    assert_eq!(hidden, memory);
    assert_eq!(hidden.encode(), memory.encode());
}

// covers: CPU-TRN-008
#[test]
fn the_hourglass_tells_the_share_of_the_movement_used_up() {
    let (rules, game) = town_game(|setup| red_hero(setup, Pos::new(0, 3, 0), 5));
    let points: Vec<u32> = (game.adventure().heroes().iter())
        .filter(|hero| hero.owner == RED)
        .map(|hero| hero.movement)
        .collect();
    assert_eq!(points.len(), 2);
    assert!(points.iter().all(|&points| points > 0));
    let value = 1000 + points.iter().sum::<u32>();
    let level = |left: u32| u8::try_from((value - left) * 9 / value).unwrap();
    // At its start 1 000 of the value is used up already: it counts more than the heroes have.
    let mut glass = Hourglass::new(&game, &rules, RED);
    assert_eq!(glass.level(), level(points[0] + points[1]));
    // A step as its event tells it, then another.
    let [first, second] = reds(&game);
    glass.stepped(first, points[0] - 100);
    assert_eq!(glass.level(), level(points[0] + points[1] - 100));
    glass.stepped(first, 0);
    assert_eq!(glass.level(), level(points[1]));
    // A hero that is not the player's moves nothing.
    glass.stepped(HeroId::new(40), 0);
    assert_eq!(glass.level(), level(points[1]));
    // A hero the turn is done with has no points left, whatever the state holds (CPU-WLK-011); the
    // frame of another day sets nothing aside.
    let spent = vec![(first, ZEROED), (second, 200)];
    let memory = holding(frame_with(&game, spent.clone()));
    glass.read(&game, RED, Some(&memory));
    assert_eq!(glass.level(), level(points[1] - 200));
    let earlier = holding(Turn {
        day: game.day() + 1,
        ..frame_with(&game, spent)
    });
    glass.read(&game, RED, Some(&earlier));
    assert_eq!(glass.level(), level(points[0] + points[1]));
    // Every point used: the highest level; without a hero the value is used up as well.
    glass.stepped(first, 0);
    glass.stepped(second, 0);
    assert_eq!(glass.level(), HOURGLASS_LEVELS);
    let nobody = Hourglass::new(&game, &rules, PlayerId::new(7));
    assert_eq!(nobody.level(), HOURGLASS_LEVELS);
}
