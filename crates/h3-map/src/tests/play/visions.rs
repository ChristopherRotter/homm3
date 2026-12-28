//! Visions' reach told after a purchase (TWN-VEW-003, ADV-GAR-006; E12 T30): the plans' hire
//! oracle ([`check_hire`]) reads here what a dwelling's sale tells the buyer after its own events.
//! A Visions creature (AB's Rogue) that joins an army without one raises its hero's level to
//! Expert (ADV-INF-005), so the towns and map garrisons its reach now holds show their top level,
//! each told after the dialog's close. The inbox's case of 2026-12-22 and #1833's CI met it by
//! random cases; [`a_visions_creature_bought_tells_the_towns_and_garrisons_in_its_reach`] is the
//! case itself, whatever the plans' draws.

use h3_game::OWNER_LEVEL;

use super::*;
use crate::writer as w;

/// Tower's faction code.
const TOWER: u32 = 2;

/// Whether `creature` joining `target`'s army on `state` gives its hero Visions' reach
/// (ADV-INF-005): a Visions creature, the hero's first. Never a town's garrison or its garrison
/// hero, who is not on the map (`h3_game::visions`' seers are the heroes on it).
pub(super) fn raises(
    state: &GameState,
    rules: &GameRuleset,
    target: HireTarget,
    creature: CreatureTypeId,
) -> bool {
    let sees = rules.adventure().visions_creatures();
    matches!(target, HireTarget::Hero(_))
        && sees.contains(&creature)
        && (hire_army(state, target).iter()).all(|s| !sees.contains(&s.creature))
}

/// What `viewer` is told when its Visions' reach alone changed from `before` to `after`, as its two
/// observations differ (TWN-VEW-003, ADV-GAR-006): each town's view that changed, in `TownId`
/// order, then each map garrison's, in object order. Every one of them is another team's, below
/// the top level before and at it after; no town or garrison enters or leaves the view. (The
/// levels the reach gives are `view.rs`' `check_town_views`', from the heroes' armies.)
pub(super) fn sights(
    (before, after): (&GameState, &GameState),
    rules: &GameRuleset,
    viewer: PlayerId,
) -> Result<Vec<GameEvent>, TestCaseError> {
    let player = viewer;
    let was = observe(before, rules, Viewer::Player(viewer));
    let is = observe(after, rules, Viewer::Player(viewer));
    let mut told = Vec::new();
    prop_assert_eq!(was.towns.len(), is.towns.len());
    for (was, is) in was.towns.iter().zip(&is.towns).filter(|(a, b)| a != b) {
        let (town, garrison) = (is.town, &is.garrison);
        prop_assert_eq!(was.town, town);
        prop_assert!(was.garrison.level < OWNER_LEVEL, "{:?}", was);
        prop_assert_eq!(garrison.level, OWNER_LEVEL, "{:?}", is);
        prop_assert!(garrison.army.is_none() && is.buildings.is_none(), "{is:?}");
        let facts = is.owner_facts.as_ref();
        let facts = facts.ok_or_else(|| fail(format!("{is:?} without the top level's facts")))?;
        told.push(GameEvent::TownChanged {
            player,
            town,
            owner: is.owner,
            fort: is.fort,
            capitol: is.capitol,
            built_today: is.built_today,
            level: OWNER_LEVEL,
            slots: false,
            hall: Some(facts.hall),
            garrison_hero: facts.garrison_hero,
            buildings: None,
        });
        told.extend(
            (garrison.stacks.iter()).map(|&stack| GameEvent::TownStackSeen {
                player,
                town,
                stack,
                slot: None,
            }),
        );
        told.extend(
            (facts.income.iter()).map(|&(resource, amount)| GameEvent::TownIncomeSeen {
                player,
                town,
                resource,
                amount,
            }),
        );
    }
    prop_assert_eq!(was.garrisons.len(), is.garrisons.len());
    let garrisons = was.garrisons.iter().zip(&is.garrisons);
    for (was, is) in garrisons.filter(|(a, b)| a != b) {
        let (object_type, anchor) = (is.object_type, is.anchor);
        prop_assert_eq!((was.object_type, was.anchor), (object_type, anchor));
        prop_assert!(was.garrison.level < OWNER_LEVEL, "{:?}", was);
        prop_assert_eq!(is.garrison.level, OWNER_LEVEL, "{:?}", is);
        prop_assert!(
            is.garrison.army.is_none() && is.removable.is_none(),
            "{is:?}"
        );
        told.push(GameEvent::GarrisonChanged {
            player,
            object_type,
            anchor,
            owner: is.owner,
            level: OWNER_LEVEL,
            slots: false,
            removable: None,
        });
        let stacks = is.garrison.stacks.iter();
        told.extend(stacks.map(|&stack| GameEvent::GarrisonStackSeen {
            player,
            object_type,
            anchor,
            stack,
            slot: None,
        }));
    }
    Ok(told)
}

/// A SoD map of a fixed case, 36 × 36 of grass but for `patches`, with `objects`: red and blue,
/// a person or the computer each, of Tower.
pub(super) fn grass_map(name: &str, patches: Vec<w::Patch>, objects: Vec<w::MapObject>) -> RawMap {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for player in &mut players[..2] {
        *player = Some(w::Player {
            human: true,
            computer: true,
            towns: 1 << TOWER,
        });
    }
    let map = w::Map {
        name: name.into(),
        description: "A purchase at a dwelling".into(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches,
        roads: Vec::new(),
        players,
        objects,
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    };
    crate::read(&w::gzip(&w::write(&map).unwrap()), &Limits::default()).unwrap()
}

/// The dwelling of `Objects.txt`'s line `line` entered on `tile`, red's.
pub(super) fn dwelling(line: &str, tile: (u8, u8)) -> w::MapObject {
    w::MapObject::Owned(w::OwnedObject {
        tile,
        template: w::ObjectTemplate::from_objects_txt(line).unwrap(),
        body: w::OwnedBody::Owner(Some(0)),
    })
}

/// The map of the fixed case: SoD, 36 × 36 of grass; Red's hero with Power 2 (Visions' radius
/// 3 × 2: squared distances below 36) and `army` below his Rogue Cavern's entrance (10, 10); Blue's Tower
/// entered on (15, 10), five tiles away, and Blue's garrison on (10, 15), as far, both in reach; a
/// second Tower of Blue's entered on (4, 10), six tiles away: seen, out of reach.
fn cavern_map(army: &[(u16, u16)]) -> RawMap {
    use super::super::garrisons_bonuses::{GARRISONS, garrison};
    use super::super::towns_map::{town, with_army};

    const CAVERN: &str = "AVGrog.def 001111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 011111111 17 78 0 0";
    let mut hero = with_army((10, 11), 0, 0, army);
    hero.primary = Some([1, 1, 2, 1]);
    let objects = vec![
        w::MapObject::Hero(hero),
        dwelling(CAVERN, (10, 10)),
        w::MapObject::AnyTown(town((17, 10), Some(TOWER), Some(1))),
        w::MapObject::AnyTown(town((6, 10), Some(TOWER), Some(1))),
        garrison((11, 15), GARRISONS[0], Some(1), &[(0, 10), (2, 5)], false),
    ];
    grass_map("Cavern", Vec::new(), objects)
}

// covers: TWN-VEW-003, ADV-GAR-006, ADV-INF-005, ADV-HIR-002
#[test]
fn a_visions_creature_bought_tells_the_towns_and_garrisons_in_its_reach() {
    /// Pikemen's and Rogues' creature codes.
    const PIKEMAN: u16 = 0;
    const ROGUE: u16 = 143;
    let rules = &*FAITHFUL;
    let red = PlayerId::new(0);
    // Red's hero steps onto the cavern and opens its dialog; the purchase of every Rogue passes
    // the plans' oracle, and the events after the dialog's close are returned with the levels Red
    // saw before it.
    let buy = |army: &[(u16, u16)]| {
        let mut state = start_on(&cavern_map(army), rules, 1);
        let heroes = state.adventure().heroes();
        let hero = heroes.iter().find(|h| h.owner == red).unwrap().id;
        let path = vec![TilePos::new(10, 10, 0)];
        let step = GameCommand::Adventure(AdventureCommand::MoveHero { hero, path });
        for command in [step, ANSWERS[0].clone()] {
            apply(
                &mut state,
                rules,
                Actor::Player(red),
                command,
                &mut Vec::new(),
            )
            .unwrap();
        }
        let seen = observe(&state, rules, Viewer::Player(red));
        let levels: Vec<u8> = (seen.towns.iter().map(|t| t.garrison.level))
            .chain(seen.garrisons.iter().map(|g| g.garrison.level))
            .collect();
        let view = hire_view(&state, rules, red).unwrap();
        let answers = hire_answers(&state, rules, red);
        check_hire(&state, rules, (red, &view), &answers).unwrap();
        let mut events = Vec::new();
        let purchase = answers[0].clone();
        apply(&mut state, rules, Actor::Player(red), purchase, &mut events).unwrap();
        unglance(&mut events);
        let closed = GameEvent::DecisionClosed { player: red };
        let close = events.iter().position(|e| *e == closed).unwrap();
        (levels, events.split_off(close + 1))
    };

    // The first Rogues: Red's view of the near Tower, then of the garrison, rises to the top.
    let (levels, told) = buy(&[(PIKEMAN, 5)]);
    assert_eq!(levels, [0, 0, 0]);
    let raised: Vec<_> = (told.iter())
        .filter_map(|e| match *e {
            GameEvent::TownChanged { town, level, .. } => Some((Some(town), level)),
            GameEvent::GarrisonChanged { level, .. } => Some((None, level)),
            _ => None,
        })
        .collect();
    let near = TownId::new(0);
    assert_eq!(raised, [(Some(near), OWNER_LEVEL), (None, OWNER_LEVEL)]);

    // More Rogues to a hero who has some: he saw both already, and nothing follows the close.
    let (levels, told) = buy(&[(ROGUE, 1)]);
    assert_eq!(levels, [OWNER_LEVEL, 0, OWNER_LEVEL]);
    assert_eq!(told, []);
}
