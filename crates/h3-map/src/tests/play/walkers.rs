//! A terrain walker bought (ADV-MOV-003, ADV-MOV-018; E24 M6 T9): the plans' hire oracle
//! ([`check_hire`]) reads here what a dwelling's sale tells the buyer of its hero's movement. AB's
//! Nomads walk sand as dirt, so on Cursed Ground's sand, where the terrain's own price counts, a
//! hero whose points cover a step from dirt alone can move again once they join. A walk leaves no
//! such points (ADV-MOV-006's drop), so the hero came with Nomads and lost them on the tile:
//! dismissed, given away or killed. No plan's draw has met it;
//! [`a_terrain_walker_bought_lets_its_hero_move_again`] is the case itself.

use super::visions::{dwelling, grass_map};
use super::*;
use crate::writer as w;

/// What `actor` is told of its hero's movement when `creature` joins `target`'s army
/// (ADV-MOV-018), from `before` to `after` the purchase: nothing, but where the creature is a
/// terrain walker, the hero's first, that lets it move again, `MovementChanged` with the same
/// points and day's maximum. It does so only on a ground that takes the native price away, on the
/// walker's terrain and without a road, for a hero with points left. (Never a town's garrison or
/// its garrison hero: no town sells a terrain walker.)
pub(super) fn moves_again(
    (before, after): (&GameState, &GameState),
    rules: &GameRuleset,
    (actor, target): (PlayerId, HireTarget),
    creature: CreatureTypeId,
) -> Result<Vec<GameEvent>, TestCaseError> {
    let walkers = rules.adventure().terrain_walkers();
    let walker = walkers.iter().find(|w| w.creature == creature);
    let (HireTarget::Hero(hero), Some(walker)) = (target, walker) else {
        return Ok(Vec::new());
    };
    if (hire_army(before, target).iter()).any(|s| s.creature == creature) {
        return Ok(Vec::new());
    }
    let (was, is) = (
        movement(before, rules, (actor, hero)),
        movement(after, rules, (actor, hero)),
    );
    if was == is {
        return Ok(Vec::new());
    }
    let (points, most, _) = was;
    prop_assert!(points > 0, "{:?}", was);
    prop_assert_eq!((was, is), ((points, most, false), (points, most, true)));
    let adventure = before.adventure();
    let pos = adventure.hero(hero).unwrap().pos;
    let ground = adventure.map().tile(pos).unwrap();
    prop_assert!(ground.no_native && ground.road.is_none(), "{:?}", ground);
    prop_assert_eq!(ground.terrain, walker.terrain);
    Ok(vec![changed((actor, hero), is)])
}

/// `hero`'s points left, its day's maximum and whether it can still move, as `player`, its owner,
/// sees them.
fn movement(
    state: &GameState,
    rules: &GameRuleset,
    (player, hero): (PlayerId, HeroId),
) -> (u32, u32, bool) {
    let seen = observe(state, rules, Viewer::Player(player)).adventure;
    let view = seen.heroes.iter().find(|h| h.id == hero).unwrap();
    let own = view.own.as_ref().unwrap();
    (own.movement, own.max_movement, own.can_move)
}

/// `hero`'s movement told to `player`, its owner.
fn changed(
    (player, hero): (PlayerId, HeroId),
    (movement, max_movement, can_move): (u32, u32, bool),
) -> GameEvent {
    GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::MovementChanged {
            hero,
            movement,
            max_movement,
            can_move,
        },
        seen_by: Viewers::NONE.with(player),
    })
}

/// The map of the fixed case: Red's hero with `army` on grass below his Nomad Tent's entrance
/// (10, 10), which lies on sand under Cursed Ground; Blue's hero far away.
fn tent_map(army: &[(u16, u16)]) -> RawMap {
    use super::super::towns_map::with_army;

    const TENT: &str = "AVGnomd.def 001111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 011111111 17 77 0 0";
    const CURSED_GROUND: &str = "AVXcg5.def 111111111111111111111111111111111111111111111111 \
        000000000000000000000000000000000000000000000000 111111111 011111111 223 0 0 1";
    let sand = w::Patch {
        terrain: w::Terrain::Sand,
        from: (8, 8),
        to: (11, 10),
    };
    let objects = vec![
        w::MapObject::Hero(with_army((10, 11), 0, 0, army)),
        w::MapObject::Hero(with_army((30, 30), 1, 0, &[(0, 5)])),
        dwelling(TENT, (10, 10)),
        w::MapObject::Ground(w::Ground {
            tile: (10, 10),
            template: w::ObjectTemplate::from_objects_txt(CURSED_GROUND).unwrap(),
        }),
    ];
    grass_map("Tent", vec![sand], objects)
}

// covers: ADV-MOV-018, ADV-MOV-003, ADV-MOV-006, ADV-HIR-002
#[test]
fn a_terrain_walker_bought_lets_its_hero_move_again() {
    /// Pikemen's creature code.
    const PIKEMAN: u16 = 0;
    let rules = &*FAITHFUL;
    let red = PlayerId::new(0);
    // Red's hero walks up and down before the tent, then onto it from beside with 119 of his 1560
    // points left if they do not drop; he declines, `dismisses` his Nomads or not, visits again
    // and opens the dialog. The purchase of every Nomad passes the plans' oracle. Returned: his
    // movement before it, and what is told after the dialog's close.
    let buy = |army: &[(u16, u16)], dismisses: bool| {
        let mut state = start_on(&tent_map(army), rules, 1);
        let heroes = state.adventure().heroes();
        let hero = heroes.iter().find(|h| h.owner == red).unwrap().id;
        let to = |x, y| {
            let path = vec![TilePos::new(x, y, 0)];
            GameCommand::Adventure(AdventureCommand::MoveHero { hero, path })
        };
        let at = ArmySlot {
            army: ArmyRef::Hero(hero),
            slot: 1,
        };
        let paces = (0..6).flat_map(|_| [to(10, 12), to(10, 11)]);
        let mut commands: Vec<GameCommand> = paces.collect();
        commands.extend([to(11, 11), to(10, 10), ANSWERS[1].clone()]);
        if dismisses {
            let dismiss = Manage::Army(ArmyCommand::Dismiss { at });
            commands.push(GameCommand::Manage(dismiss));
        }
        let again = AdventureCommand::Revisit { hero };
        commands.extend([GameCommand::Adventure(again), ANSWERS[0].clone()]);
        for command in commands {
            let sink = &mut Vec::new();
            apply(&mut state, rules, Actor::Player(red), command, sink).unwrap();
        }
        let before = movement(&state, rules, (red, hero));
        let view = hire_view(&state, rules, red).unwrap();
        let answers = hire_answers(&state, rules, red);
        check_hire(&state, rules, (red, &view), &answers).unwrap();
        let mut events = Vec::new();
        let purchase = answers[0].clone();
        apply(&mut state, rules, Actor::Player(red), purchase, &mut events).unwrap();
        unglance(&mut events);
        let closed = GameEvent::DecisionClosed { player: red };
        let close = events.iter().position(|e| *e == closed).unwrap();
        (hero, before, events.split_off(close + 1))
    };

    // Come with Nomads, dismissed there: 119 points cover no step from sand (150), one from dirt
    // (100) they do.
    let with = [(PIKEMAN, 5), (NOMADS, 1)];
    let (hero, before, told) = buy(&with, true);
    assert_eq!(before, (119, 1560, false));
    assert_eq!(told, [changed((red, hero), (119, 1560, true))]);

    // More Nomads to a hero who has some: he could move all along.
    let (_, before, told) = buy(&with, false);
    assert_eq!((before, told), ((119, 1560, true), vec![]));

    // Come without: his points dropped to 0 on the sand, and no creature gives them back.
    let (_, before, told) = buy(&with[..1], false);
    assert_eq!((before, told), ((0, 1560, false), vec![]));
}
