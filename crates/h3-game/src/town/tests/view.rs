//! Tests of what a viewer sees of the towns (E09 T8c1, the town epic's design note §12, §17):
//! the towns it sees a tile of, linked from their objects, with their public facts (TWN-VEW-001),
//! the garrison by the viewer's level (TWN-VEW-002: its towns with a Tavern, at most two) and the
//! owner's team's facts (TWN-VEW-003), which a hero's Visions at Expert also shows (E09 T8c2; on
//! the adventure part's Visions since E12 T29b); since E09
//! T18b2a the day's mark and the owner's buildings (TWN-VEW-004; since E24 M8 its team's, `team`),
//! and each viewer's changed views told (SRV-Q26).

use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::num::NonZeroU16;

use h3_adventure::{
    AdventureSpell, AdventureSpellDef, Holds, ObjectSetup, Pos, Scenery, SpellParams, TileMask,
    TileSetup,
};
use h3_content::{CreatureTypeId, ProfileDef, ResourceId, Ruleset, SpellDef, SpellId, TerrainId};
use h3_contracts::{ArmyStack, FortLevel, PlayerId, TownId};
use h3_towns::{
    BuildingDef, BuildingId, BuildingRoles, BuildingsSetup, Counts, GarrisonCreature,
    GarrisonStack, SlotSet, TownCommand, TownFaction,
};

use super::{
    CAPITOL_SLOT, SILO_SLOT, faction, rules_edited, rules_of, telling, town_object, town_pack,
    towns_core, towns_core_pack, towns_rules, towns_setup,
};
use crate::tests::key;
use crate::town::view::named;
use crate::{
    Actor, BitGrid, GameCommand, GameEvent, GameRuleset, GameSetup, GameState, GarrisonStackView,
    GarrisonView, GuildSlots, HeroArmy, NoopSink, OWNER_LEVEL, TownBuildingsView, TownOwnerView,
    TownView, Viewer, apply, observe, project, reveal,
};

mod team;
mod visions;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const T0: TownId = TownId::new(0);
const T1: TownId = TownId::new(1);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const GOLD: ResourceId = ResourceId::from_raw(0);
/// The map slot of [`tavern_rules`]' Tavern (the h3m's).
const TAVERN_SLOT: u8 = 5;

/// [`towns_rules`] whose town record has a Tavern, which the standard set builds in an owned
/// town (TWN-SET-003).
fn tavern_rules() -> GameRuleset {
    let mut towns = town_pack(false);
    towns.towns[0].buildings.push(BuildingDef {
        key: "tavern".to_string(),
        name: "Tavern".into(),
        slot: Some(TAVERN_SLOT),
        original_id: None,
        supersedes: vec![],
        forbidden_with: None,
        auto_with: vec![],
        requires: vec![],
        cost: vec![],
        roles: BuildingRoles {
            tavern: true,
            ..BuildingRoles::default()
        },
        war_machine: None,
    });
    rules_of(towns_core(false), &towns, false, 4)
}

/// [`towns_setup`] with blue's town holding 12 imps in slot 0 and 4 gogs in slot 1 (the test
/// part's two).
fn garrisoned(rules: &GameRuleset) -> GameSetup {
    let mut setup = towns_setup(rules);
    setup.towns[1].garrison = Some(
        [(0, IMP, 12), (1, GOG, 4)]
            .map(|(slot, creature, count)| GarrisonStack {
                slot,
                creature: GarrisonCreature::Creature(creature),
                count,
            })
            .to_vec(),
    );
    setup
}

/// A town of `t:town` with the standard set owned by `owner` at `(x, y)`, added to `setup`.
fn add_town(rules: &GameRuleset, setup: &mut GameSetup, (x, y): (u16, u16), owner: u8) {
    setup
        .map
        .objects
        .push(town_object(rules, (x, y), Some(owner)));
    setup
        .towns
        .push(super::town(TownFaction::Fixed(faction(rules, "t:town"))));
}

/// What `viewer` sees of the towns of the game `setup` builds.
fn towns_seen(rules: &GameRuleset, setup: &GameSetup, viewer: PlayerId) -> Vec<TownView> {
    let game = GameState::new(rules, setup, 7).unwrap();
    crate::tests::world::holds(&game, rules);
    observe(&game, rules, Viewer::Player(viewer)).towns
}

/// Blue's garrison as its stacks show at `level` to a viewer of another team.
fn shown(level: u8) -> GarrisonView {
    let stack = |creature, word| GarrisonStackView {
        creature,
        count_word: (level >= 2).then_some(word),
        count: None,
    };
    GarrisonView {
        level,
        stacks: if level == 0 {
            vec![]
        } else {
            vec![stack(IMP, 2), stack(GOG, 0)]
        },
        army: None,
    }
}

// covers: TWN-VEW-001, TWN-VEW-003, TWN-VEW-004
#[test]
fn a_viewer_sees_each_town_with_its_public_facts_and_its_own_with_the_owners() {
    let rules = towns_rules();
    let mut setup = garrisoned(&rules);
    setup.towns[0].name = Some("Steadwick".into());
    setup.towns[0].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY.with(CAPITOL_SLOT).with(SILO_SLOT),
        forbidden: SlotSet::EMPTY,
    };
    let castle = faction(&rules, "t:town");
    let game = GameState::new(&rules, &setup, 7).unwrap();
    let record = game.towns().get(T0).unwrap();
    let red = observe(&game, &rules, Viewer::Player(RED));
    // The 4 × 4 map is all explored: both towns, linked from their objects, in `TownId` order.
    let linked: Vec<_> = red.adventure.objects.iter().map(|o| o.town).collect();
    assert_eq!(linked, [Some(T0), Some(T1)]);
    // Its own: the Capitol without a fort, every fact of the owner's team.
    assert_eq!(
        red.towns[0],
        TownView {
            town: T0,
            anchor: Pos::new(1, 1, 0),
            owner: Some(RED),
            faction: castle,
            name: "Steadwick".into(),
            listed: None,
            fort: FortLevel::None,
            capitol: true,
            built_today: false,
            garrison: GarrisonView {
                level: OWNER_LEVEL,
                stacks: vec![],
                army: Some(vec![]),
            },
            owner_facts: Some(TownOwnerView {
                hall: 4,
                income: vec![(GOLD, 4001)],
                garrison_hero: false,
            }),
            // No dwelling stands, no Portal (E09 T26b).
            // No mage guild stands (E09 T47b): nothing shown; the Vortex's flag set at the build.
            // No Pond's week before a week's first day (E09 T68b).
            buildings: Some(TownBuildingsView {
                built: record.built(),
                forbidden: record.forbidden(),
                // E09 T91e: the part's indexes listed.
                available: Counts::of(&[], rules.towns().indexes()),
                portal: None,
                guild: GuildSlots::EMPTY,
                aurora: false,
                vortex: true,
                pond: None,
                water: false,
            }),
        }
    );
    // TWN-VEW-004: its owner's sets, the Capitol among them.
    let capitol = rules
        .towns()
        .town(castle)
        .unwrap()
        .building_by_key("b3")
        .unwrap();
    assert!(record.built().contains(capitol));
    // Blue's: the standard set with its Fort, unnamed; red has no Tavern, so no garrison.
    assert_eq!(
        red.towns[1],
        TownView {
            town: T1,
            anchor: Pos::new(3, 0, 0),
            owner: Some(BLUE),
            faction: castle,
            // The test part has no list of names (E09 T88): none.
            name: "".into(),
            listed: None,
            fort: FortLevel::Fort,
            capitol: false,
            built_today: false,
            garrison: shown(0),
            owner_facts: None,
            buildings: None,
        }
    );
    // Blue sees its own garrison by slot with its counts and words, and red's town's public
    // facts.
    let blue = observe(&game, &rules, Viewer::Player(BLUE));
    let stack = |creature, count_word, count| GarrisonStackView {
        creature,
        count_word: Some(count_word),
        count: Some(count),
    };
    assert_eq!(
        blue.towns[1].garrison,
        GarrisonView {
            level: OWNER_LEVEL,
            stacks: vec![stack(IMP, 2, 12), stack(GOG, 0, 4)],
            army: Some(vec![
                ArmyStack {
                    slot: 0,
                    creature: IMP,
                    count: 12,
                },
                ArmyStack {
                    slot: 1,
                    creature: GOG,
                    count: 4,
                },
            ]),
        }
    );
    assert_eq!(
        blue.towns[1].owner_facts,
        Some(TownOwnerView {
            hall: 1,
            income: vec![(GOLD, 500)],
            garrison_hero: false,
        })
    );
    let public = TownView {
        garrison: GarrisonView {
            level: 0,
            stacks: vec![],
            army: None,
        },
        owner_facts: None,
        buildings: None,
        ..red.towns[0].clone()
    };
    assert_eq!(blue.towns[0], public);
}

// covers: TWN-VEW-002
#[test]
fn the_garrisons_level_is_the_viewers_towns_with_a_tavern_at_most_two() {
    let rules = tavern_rules();
    // One red town with a Tavern: the creatures; two: their words too; three: still two.
    let mut setup = garrisoned(&rules);
    assert_eq!(towns_seen(&rules, &setup, RED)[1].garrison, shown(1));
    add_town(&rules, &mut setup, (1, 3), 0);
    assert_eq!(towns_seen(&rules, &setup, RED)[1].garrison, shown(2));
    add_town(&rules, &mut setup, (0, 3), 0);
    assert_eq!(towns_seen(&rules, &setup, RED)[1].garrison, shown(2));
    // A custom set without a Tavern counts for nothing; another player's Tavern neither.
    let mut setup = garrisoned(&rules);
    setup.towns[0].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY,
        forbidden: SlotSet::EMPTY,
    };
    add_town(&rules, &mut setup, (1, 3), 1);
    assert_eq!(towns_seen(&rules, &setup, RED)[1].garrison, shown(0));
    // A Tavern of a town red does not own: blue's view of red's empty garrison is by blue's two.
    let blue = &towns_seen(&rules, &setup, BLUE)[0].garrison;
    assert_eq!(
        (blue.level, blue.stacks.len(), blue.army.as_ref()),
        (2, 0, None)
    );
    // The stacks are packed: the gogs alone in slot 1 are the only stack, their slot unsaid.
    let mut setup = garrisoned(&rules);
    setup.towns[1].garrison.as_mut().unwrap().remove(0);
    let red = towns_seen(&rules, &setup, RED);
    let gogs = GarrisonStackView {
        creature: GOG,
        count_word: None,
        count: None,
    };
    assert_eq!(red[1].garrison.stacks, [gogs]);
}

// covers: TWN-VEW-002, TWN-VEW-003
#[test]
fn a_neutral_town_is_nobodys_team() {
    let rules = tavern_rules();
    let mut setup = garrisoned(&rules);
    setup.map.objects[1].owner = None;
    setup.towns[1] = super::town(TownFaction::Fixed(faction(&rules, "t:town")));
    setup.towns[1].garrison = garrisoned(&rules).towns[1].garrison.clone();
    for viewer in [RED, BLUE] {
        let town = &towns_seen(&rules, &setup, viewer)[1];
        assert_eq!(town.owner, None);
        assert_eq!(town.owner_facts, None);
        // Red's Tavern shows it the creatures; blue owns no town.
        assert_eq!(town.garrison, shown(if viewer == RED { 1 } else { 0 }));
    }
}

/// The town tests' rules on a 16 × 16 map whose profile shows objects on the fringe
/// (ADV-QUIRK-1, `faithful`'s).
fn fringe_rules() -> GameRuleset {
    let mut pack = towns_core_pack(false);
    pack.profiles.push(ProfileDef {
        key: key("t:fringe"),
        quirks: vec![("quirk.adventure.fringe_shows_objects".to_string(), true)],
    });
    let core = Ruleset::compile(&[pack], "t:fringe").unwrap();
    rules_of(core, &town_pack(false), false, 16)
}

/// [`towns_setup`] on a 16 × 16 map, blue's town at `blue`.
fn wide(rules: &GameRuleset, blue: Pos) -> GameSetup {
    let mut setup = towns_setup(rules);
    setup.map.width = 16;
    setup.map.height = 16;
    setup.map.tiles = vec![
        TileSetup {
            terrain: TerrainId::from_raw(0),
            road: None,
            river: None,
            coast: false,
        };
        256
    ];
    setup.map.objects[1].anchor = blue;
    setup
}

// covers: TWN-VEW-001
#[test]
fn a_town_no_tile_of_which_the_viewer_has_explored_is_not_shown() {
    let rules = fringe_rules();
    let far = Pos::new(14, 14, 0);
    let game = GameState::new(&rules, &wide(&rules, far), 7).unwrap();
    let red = observe(&game, &rules, Viewer::Player(RED));
    let blue = observe(&game, &rules, Viewer::Player(BLUE));
    // Red's town's reveal and its hero's do not reach blue's town; blue's hero's reaches red's.
    assert!(!red.adventure.is_explored(far));
    let towns = |towns: &[TownView]| towns.iter().map(|t| t.town).collect::<Vec<_>>();
    assert_eq!(towns(&red.towns), [T0]);
    assert_eq!(towns(&blue.towns), [T0, T1]);
    crate::tests::world::holds(&game, &rules);
    let linked = |view: &crate::GameObservation| {
        view.adventure
            .objects
            .iter()
            .map(|o| o.town)
            .collect::<Vec<_>>()
    };
    assert_eq!(linked(&red), [Some(T0)]);
    // On red's fringe the profile shows blue's town as an object, linked, but gives no view: the
    // popup reads an explored tile only.
    let fringe = (0..16)
        .map(|x| Pos::new(x, 1, 0))
        .find(|&pos| red.adventure.is_fringe(pos))
        .unwrap();
    let game = GameState::new(&rules, &wide(&rules, fringe), 7).unwrap();
    let red = observe(&game, &rules, Viewer::Player(RED));
    assert!(red.adventure.is_fringe(fringe));
    assert_eq!(linked(&red), [Some(T0), Some(T1)]);
    assert_eq!(towns(&red.towns), [T0]);
    crate::tests::world::holds(&game, &rules);
}

// covers: TWN-VEW-001
#[test]
fn a_town_explored_since_a_grid_is_revealed_with_its_view() {
    // SRV-Q26 (a), the adventure lane's reveal (`cross-lane`): a town comes into a viewer's view
    // by exploring with no event; the reveal names it with its view, and under the quirk its
    // object, which the older grid's fringe showed, is not new.
    for faithful in [false, true] {
        let rules = if faithful {
            fringe_rules()
        } else {
            rules_of(towns_core(false), &town_pack(false), false, 16)
        };
        let far = Pos::new(14, 14, 0);
        let game = GameState::new(&rules, &wide(&rules, far), 7).unwrap();
        let red = observe(&game, &rules, Viewer::Player(RED));
        let near = (3..16)
            .map(|x| Pos::new(x, 3, 0))
            .rfind(|&pos| red.adventure.is_explored(pos))
            .unwrap();
        let game = GameState::new(&rules, &wide(&rules, near), 7).unwrap();
        let red = observe(&game, &rules, Viewer::Player(RED));
        let grid = game.adventure().explored(RED).unwrap();
        let same = reveal(&game, &rules, Viewer::Player(RED), grid);
        assert_eq!((same.towns, same.adventure.towns), (vec![], vec![]));
        // Since the grid without blue's town's tile: that tile, the town and its view.
        let mut since = grid.clone();
        since.set(near, false);
        let newly = reveal(&game, &rules, Viewer::Player(RED), &since);
        assert_eq!(newly.adventure.towns, [T1]);
        let blues: Vec<TownView> = red.towns.iter().filter(|t| t.town == T1).cloned().collect();
        assert_eq!(newly.towns, blues);
        assert!(
            newly
                .adventure
                .tiles
                .iter()
                .any(|t| t.pos == near && t.explored)
        );
        let objects: Vec<_> = newly.adventure.objects.iter().map(|o| o.town).collect();
        assert_eq!(objects, if faithful { vec![] } else { vec![Some(T1)] });
        // Since nothing: every town red sees, and every hero but its own with its type.
        let all = reveal(&game, &rules, Viewer::Player(RED), &BitGrid::new(16, 16, 1));
        assert_eq!(all.towns, red.towns);
        let others: Vec<_> = red
            .heroes
            .iter()
            .filter(|h| red.adventure.hero(h.id).is_some_and(|v| v.owner != RED))
            .cloned()
            .collect();
        assert_eq!(all.heroes, others);
    }
}

/// The town tests' rules on a 16 × 16 map whose adventure part binds Visions to `t:sight` (an
/// adventure spell of the original's effects 1, 1, 2 and `expert` at Expert), names the gog a
/// Visions creature (as the AB pack names the Rogue: Expert without a cast) and gives Visions'
/// least radius `least` (ADV-INF-005; the adventure part's data since E12 T29b, the town part's
/// factor and least radius before).
fn visions_rules(expert: u16, least: u8) -> GameRuleset {
    let mut core = towns_core_pack(false);
    let gate = core.spells.iter().find(|s| s.key == key("t:gate")).unwrap();
    core.spells.push(SpellDef {
        key: key("t:sight"),
        effect: [1, 1, 2, expert],
        ..gate.clone()
    });
    let core = Ruleset::compile(&[core], "t:faithful").unwrap();
    rules_edited(core, &town_pack(false), false, 16, |pack| {
        pack.spells.push(AdventureSpellDef {
            spell: key("t:sight"),
            effect: AdventureSpell::Visions,
        });
        pack.params.as_mut().unwrap().spells = Some(SpellParams {
            door_points: [300, 300, 300, 200],
            portal_points: [300, 300, 300, 200],
            target_range: [9, 8],
            boats_most: NonZeroU16::new(64).unwrap(),
            visions_min_radius: least,
        });
        pack.visions = vec![key("t:gog")];
    })
}

/// [`wide`] with blue's town on (4, 0), its entrance, garrisoned as [`garrisoned`]'s, and red's
/// hero on `(x, y)` with Power `power` and one of each of `army`.
fn seer(rules: &GameRuleset, (x, y): (u16, u16), power: u8, army: &[CreatureTypeId]) -> GameSetup {
    let mut setup = wide(rules, Pos::new(4, 0, 0));
    setup.towns[1].garrison = garrisoned(rules).towns[1].garrison.clone();
    let hero = &mut setup.heroes[0];
    hero.pos = Pos::new(x, y, 0);
    hero.army = HeroArmy::Custom(
        army.iter()
            .zip(0..)
            .map(|(&creature, slot)| ArmyStack {
                slot,
                creature,
                count: 1,
            })
            .collect(),
    );
    hero.details.primary = Some([0, 0, power, 1]);
    setup
}

// covers: TWN-VEW-003
#[test]
fn a_heros_visions_creature_shows_another_teams_town_at_the_top_level_within_its_radius() {
    let rules = visions_rules(3, 3);
    let stack = |creature, count_word, count| GarrisonStackView {
        creature,
        count_word: Some(count_word),
        count: Some(count),
    };
    // The popup's top level: the counts and the owner's facts, never the garrison by slot.
    let top = TownView {
        garrison: GarrisonView {
            level: OWNER_LEVEL,
            stacks: vec![stack(IMP, 2, 12), stack(GOG, 0, 4)],
            army: None,
        },
        owner_facts: Some(TownOwnerView {
            hall: 1,
            income: vec![(GOLD, 500)],
            garrison_hero: false,
        }),
        ..towns_seen(&rules, &seer(&rules, (0, 0), 1, &[IMP]), RED)[1].clone()
    };
    let sees = |at, power, army: &[CreatureTypeId]| {
        let town = towns_seen(&rules, &seer(&rules, at, power, army), RED).remove(1);
        if town == top {
            true
        } else {
            // Unseen: red has no Tavern, so nothing of the garrison.
            assert_eq!((town.garrison, town.owner_facts), (shown(0), None));
            false
        }
    };
    // From (0, 0) the entrance (4, 0) is 4 away: Expert's 3 × Power 2 reaches it, × Power 1 does
    // not.
    assert!(sees((0, 0), 2, &[IMP, GOG]));
    assert!(!sees((0, 0), 1, &[IMP, GOG]));
    // The squared distance below the radius's: 3 away is out of 3, √5 in.
    assert!(!sees((1, 0), 1, &[GOG]));
    assert!(sees((2, 1), 1, &[GOG]));
    // Without the creature no Visions, whatever the Power.
    assert!(!sees((0, 0), 9, &[IMP]));
    // A neutral town too: nobody's team.
    let mut neutral = seer(&rules, (2, 1), 1, &[GOG]);
    neutral.map.objects[1].owner = None;
    neutral.towns[1] = super::town(TownFaction::Fixed(faction(&rules, "t:town")));
    neutral.towns[1].garrison = garrisoned(&rules).towns[1].garrison.clone();
    let town = &towns_seen(&rules, &neutral, RED)[1];
    assert_eq!((town.owner, town.garrison.level), (None, OWNER_LEVEL));
    assert!(town.garrison.army.is_none() && town.owner_facts.is_some());
    // The least radius: Expert's 1 × Power 2 is below 4, which reaches 3 away but not 4.
    let rules = visions_rules(1, 4);
    let level = |at| {
        towns_seen(&rules, &seer(&rules, at, 2, &[GOG]), RED)[1]
            .garrison
            .level
    };
    assert_eq!(level((1, 0)), OWNER_LEVEL);
    assert_eq!(level((0, 0)), 0);
}

/// E09 T31 (decision 101): the players a garrison move names are those that see the town's
/// garrison hero, its view's top level: the owner's team, and a player whose hero sees the town
/// by Visions within reach (as above); a neutral town's those alone; nobody for a sink that keeps
/// nothing.
// covers: TWN-VEW-003
#[test]
fn a_garrison_move_names_the_owners_team_and_the_heroes_whose_visions_reach_it() {
    let rules = visions_rules(3, 3);
    let names = |setup: &GameSetup, town| {
        let game = GameState::new(&rules, setup, 7).unwrap();
        assert_eq!(
            named::<NoopSink>(&game, &rules, TownId::new(town)),
            h3_adventure::Viewers::NONE
        );
        named::<Vec<GameEvent>>(&game, &rules, TownId::new(town))
    };
    let (none, blue) = (
        h3_adventure::Viewers::NONE,
        h3_adventure::Viewers::NONE.with(BLUE),
    );
    assert_eq!(
        names(&seer(&rules, (0, 0), 2, &[IMP, GOG]), 1),
        blue.with(RED)
    );
    assert_eq!(names(&seer(&rules, (0, 0), 1, &[IMP, GOG]), 1), blue);
    assert_eq!(names(&seer(&rules, (0, 0), 9, &[IMP]), 1), blue);
    let neutral = |army: &[CreatureTypeId]| {
        let mut setup = seer(&rules, (2, 1), 1, army);
        setup.map.objects[1].owner = None;
        setup.towns[1] = super::town(TownFaction::Fixed(faction(&rules, "t:town")));
        setup
    };
    // Red by its Visions alone (blue's hero there sees it by its own).
    assert!(names(&neutral(&[GOG]), 1).contains(RED));
    assert!(!names(&neutral(&[IMP]), 1).contains(RED));
    // A town the map does not have names nobody.
    assert_eq!(names(&neutral(&[GOG]), 9), none);
}

// covers: TWN-VEW-003
#[test]
fn visions_measure_from_the_towns_entrance() {
    let rules = visions_rules(3, 3);
    // Blue's town as the original's: its anchor on (6, 0), blocked over three columns, its
    // entrance two left of the anchor, on (4, 0).
    let level = |at| {
        let mut setup = seer(&rules, at, 1, &[GOG]);
        let town = &mut setup.map.objects[1];
        town.anchor = Pos::new(6, 0, 0);
        town.blocked = TileMask::from_bits(0b111);
        town.visitable = TileMask::from_bits(0b100);
        towns_seen(&rules, &setup, RED)[1].garrison.level
    };
    // √5 from the entrance and √17 from the anchor; √2 from the anchor and √10 from the entrance.
    assert_eq!(level((2, 1)), OWNER_LEVEL);
    assert_eq!(level((7, 1)), 0);
}

// covers: TWN-VEW-003
#[test]
fn only_the_viewers_own_heroes_see_by_visions() {
    let rules = visions_rules(3, 3);
    // Blue's hero beside red's town with gogs and Power 9: red's town is blue's to see by it,
    // and red sees blue's town by its own heroes only (its hero has none).
    let mut setup = seer(&rules, (0, 0), 9, &[IMP]);
    let blue = &mut setup.heroes[1];
    blue.army = HeroArmy::Custom(vec![ArmyStack {
        slot: 0,
        creature: GOG,
        count: 1,
    }]);
    blue.details.primary = Some([0, 0, 9, 1]);
    let red = towns_seen(&rules, &setup, RED);
    assert_eq!((red[1].garrison.level, &red[1].owner_facts), (0, &None));
    let blue = towns_seen(&rules, &setup, BLUE);
    assert_eq!(blue[0].garrison.level, OWNER_LEVEL);
    assert!(blue[0].garrison.army.is_none() && blue[0].owner_facts.is_some());
    // Blue's own town keeps its garrison by slot.
    assert!(blue[1].garrison.army.is_some());
}

fn build(town: TownId, building: BuildingId) -> GameCommand {
    GameCommand::Town(TownCommand::Build { town, building })
}

/// `player`'s `command`, applied; its events.
fn run(
    rules: &GameRuleset,
    game: &mut GameState,
    player: PlayerId,
    command: GameCommand,
) -> Vec<GameEvent> {
    let mut events = Vec::new();
    apply(game, rules, Actor::Player(player), command, &mut events).unwrap();
    events
}

// covers: TWN-VEW-002, TWN-VEW-004
#[test]
fn a_build_tells_each_viewer_its_changed_view_and_a_new_tavern_its_owners_raised_levels() {
    let rules = tavern_rules();
    let mut setup = garrisoned(&rules);
    setup.towns[0].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY,
        forbidden: SlotSet::EMPTY,
    };
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    let record = rules.towns().town(faction(&rules, "t:town")).unwrap();
    let tavern = record.building_by_key("tavern").unwrap();
    let before = towns_seen(&rules, &setup, RED);
    assert_eq!(before[1].garrison, shown(0));
    let events = run(&rules, &mut game, RED, build(T0, tavern));
    // After the build's `TownBuilt` (free: nothing paid): red's view of its town (the mark, its
    // buildings), then of blue's (red's first Tavern: the creatures, TWN-VEW-002), then blue's
    // view of red's town (the mark, public).
    let seen = |viewer| observe(&game, &rules, Viewer::Player(viewer)).towns;
    let (red, blue) = (seen(RED), seen(BLUE));
    assert!(red[0].built_today && blue[0].built_today);
    assert_eq!(red[1].garrison, shown(1));
    let mut told = vec![GameEvent::TownBuilt {
        player: RED,
        town: T0,
        building: tavern,
        event: None,
    }];
    told.extend(telling(RED, &red[0]));
    told.extend(telling(RED, &red[1]));
    told.extend(telling(BLUE, &blue[0]));
    assert_eq!(events, told);
    // Each to its viewer alone.
    for event in &events[1..] {
        let to = |viewer| project(event, Viewer::Player(viewer)).is_some();
        assert_ne!(to(RED), to(BLUE), "{event:?}");
    }
    // A town without a Tavern reads its owner's views of every town, and tells only the changed:
    // blue's Fort in its town without one, blue still without a Tavern.
    let fort = record.building_by_key("b4").unwrap();
    let mut setup = garrisoned(&rules);
    setup.towns[1].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY,
        forbidden: SlotSet::EMPTY,
    };
    let mut other = GameState::new(&rules, &setup, 7).unwrap();
    end_turn(&rules, &mut other, RED);
    let events = run(&rules, &mut other, BLUE, build(T1, fort));
    let towns = |events: &[GameEvent]| {
        events
            .iter()
            .filter_map(|e| match *e {
                GameEvent::TownChanged { player, town, .. } => Some((player, town)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    // Blue had no Tavern: its view of red's town is read again but did not change.
    assert_eq!(towns(&events), [(RED, T1), (BLUE, T1)]);
    // A town with a standing Tavern reads its town's views alone: red's silo in its standard set.
    let silo = record.building_by_key("b10").unwrap();
    let mut game = GameState::new(&rules, &garrisoned(&rules), 7).unwrap();
    let events = run(&rules, &mut game, RED, build(T0, silo));
    assert_eq!(towns(&events), [(RED, T0), (BLUE, T0)]);
}

/// Ends `player`'s turn.
fn end_turn(rules: &GameRuleset, game: &mut GameState, player: PlayerId) -> Vec<GameEvent> {
    run(rules, game, player, GameCommand::EndTurn)
}

// covers: TWN-VEW-004
#[test]
fn the_days_start_tells_each_viewer_the_marks_it_cleared() {
    let rules = tavern_rules();
    let mut setup = garrisoned(&rules);
    setup.towns[0].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY,
        forbidden: SlotSet::EMPTY,
    };
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    let record = rules.towns().town(faction(&rules, "t:town")).unwrap();
    run(
        &rules,
        &mut game,
        RED,
        build(T0, record.building_by_key("b1").unwrap()),
    );
    end_turn(&rules, &mut game, RED);
    let events = end_turn(&rules, &mut game, BLUE);
    let seen = |viewer| observe(&game, &rules, Viewer::Player(viewer)).towns;
    let (red, blue) = (seen(RED), seen(BLUE));
    assert!(!red[0].built_today && !blue[0].built_today);
    // After the day's start, before the income: each viewer's view of the town built in
    // yesterday, the only one told.
    let day = events
        .iter()
        .position(|e| matches!(e, GameEvent::DayStarted { .. }))
        .unwrap();
    let mut told = telling(RED, &red[0]);
    told.extend(telling(BLUE, &blue[0]));
    assert_eq!(events[day + 1..day + 1 + told.len()], told);
    assert!(
        !events[day + 1 + told.len()..]
            .iter()
            .any(|e| matches!(e, GameEvent::TownChanged { .. }))
    );
}

/// The guild tests' rules (`super::guild::guild_packs`: level 1's spells gust and spark, level
/// 3's gate) with one slot a level and `t:town`'s mage guild of level 1, Library and Aurora
/// Borealis (E09 T47b; no map slot, so not in the standard set): level 1 draws its slot and its
/// spare, gust and spark in the draw's order.
fn guild_view_rules() -> GameRuleset {
    let (core, mut towns) = super::guild::guild_packs();
    let building = |k: &str, roles| BuildingDef {
        key: k.to_string(),
        name: "Building".into(),
        slot: None,
        original_id: None,
        supersedes: vec![],
        forbidden_with: None,
        auto_with: vec![],
        requires: vec![],
        cost: vec![],
        roles,
        war_machine: None,
    };
    let guild = BuildingRoles {
        guild: Some(1),
        ..BuildingRoles::default()
    };
    let library = BuildingRoles {
        library: true,
        ..BuildingRoles::default()
    };
    let aurora = BuildingRoles {
        aurora: true,
        ..BuildingRoles::default()
    };
    towns.towns[0].buildings.extend([
        building("guild", guild),
        building("library", library),
        building("aurora", aurora),
    ]);
    towns.params.as_mut().unwrap().guild_slots = [1; 5];
    rules_of(
        Ruleset::compile(&[core], "t:faithful").unwrap(),
        &towns,
        false,
        4,
    )
}

/// The views of `town` the `TownChanged` events of `events` tell, by viewer, in order.
fn told_buildings(events: &[GameEvent], at: TownId) -> Vec<(PlayerId, Option<TownBuildingsView>)> {
    events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::TownChanged {
                player,
                town,
                buildings,
                ..
            } if town == at => Some((player, buildings)),
            _ => None,
        })
        .collect()
}

// covers: TWN-VEW-004, TWN-GLD-003
#[test]
fn the_owner_sees_what_its_guild_shows_told_at_each_build_and_another_player_nothing() {
    let rules = guild_view_rules();
    let mut setup = towns_setup(&rules);
    setup.towns[0].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY,
        forbidden: SlotSet::EMPTY,
    };
    let mut game = GameState::new(&rules, &setup, 9).unwrap();
    let record = rules.towns().town(faction(&rules, "t:town")).unwrap();
    let [guild, library, aurora] =
        ["guild", "library", "aurora"].map(|k| record.building_by_key(k).unwrap());
    let drawn: Vec<SpellId> = game
        .towns()
        .get(T0)
        .unwrap()
        .guild()
        .level(1)
        .flatten()
        .collect();
    assert_eq!(drawn.len(), 2);
    let owners = |game: &GameState| {
        observe(game, &rules, Viewer::Player(RED)).towns[0]
            .buildings
            .unwrap()
    };
    let shown = |view: TownBuildingsView, level| -> Vec<SpellId> {
        view.guild.level(level).flatten().collect()
    };
    // No guild stands: nothing shown, though its slots are drawn; the Vortex's flag set.
    let before = owners(&game);
    assert_eq!(
        (before.guild, before.aurora, before.vortex),
        (GuildSlots::EMPTY, false, true)
    );
    // The mage guild: level 1's slot, not its spare, nor level 3's gate; told after the build to
    // its owner, blue told only the public mark, never the guild.
    let events = run(&rules, &mut game, RED, build(T0, guild));
    let seen = owners(&game);
    assert_eq!(shown(seen, 1), drawn[..1]);
    assert!((2..=5).all(|level| shown(seen, level).is_empty()));
    assert!(!seen.aurora);
    assert_eq!(
        told_buildings(&events, T0),
        [(RED, Some(seen)), (BLUE, None)]
    );
    assert_eq!(
        observe(&game, &rules, Viewer::Player(BLUE)).towns[0].buildings,
        None
    );
    // The next day the Library: the spare shown at once, told once.
    end_turn(&rules, &mut game, RED);
    end_turn(&rules, &mut game, BLUE);
    let events = run(&rules, &mut game, RED, build(T0, library));
    let seen = owners(&game);
    assert_eq!(shown(seen, 1), drawn);
    assert_eq!(
        told_buildings(&events, T0),
        [(RED, Some(seen)), (BLUE, None)]
    );
    // The day after the Aurora Borealis: its mark, the guild as it was.
    end_turn(&rules, &mut game, RED);
    end_turn(&rules, &mut game, BLUE);
    let events = run(&rules, &mut game, RED, build(T0, aurora));
    let after = owners(&game);
    assert_eq!((after.guild, after.aurora), (seen.guild, true));
    assert_eq!(
        told_buildings(&events, T0),
        [(RED, Some(after)), (BLUE, None)]
    );
}

// covers: TWN-VEW-001, TWN-VEW-004
#[test]
fn a_viewer_that_does_not_see_the_town_is_told_nothing_and_a_sink_that_keeps_nothing_reads_no_view()
{
    let rules = fringe_rules();
    let far = Pos::new(14, 14, 0);
    let mut setup = wide(&rules, far);
    setup.towns[1].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY,
        forbidden: SlotSet::EMPTY,
    };
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    let mut quiet = game.clone();
    end_turn(&rules, &mut game, RED);
    let fort = rules
        .towns()
        .town(faction(&rules, "t:town"))
        .unwrap()
        .building_by_key("b4")
        .unwrap();
    let events = run(&rules, &mut game, BLUE, build(T1, fort));
    // Red has not explored blue's town: blue alone is told its view.
    let viewers: Vec<PlayerId> = events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::TownChanged { player, .. } => Some(player),
            _ => None,
        })
        .collect();
    assert_eq!(viewers, [BLUE]);
    // The same game with a sink that keeps nothing: the same state.
    let actor = |player| Actor::Player(player);
    apply(
        &mut quiet,
        &rules,
        actor(RED),
        GameCommand::EndTurn,
        &mut NoopSink,
    )
    .unwrap();
    apply(
        &mut quiet,
        &rules,
        actor(BLUE),
        build(T1, fort),
        &mut NoopSink,
    )
    .unwrap();
    assert_eq!(quiet.state_hash(), game.state_hash());
}

/// A map garrison of the test part's `t:garrison` on `(x, y)`, its entrance, `owner`'s, holding
/// [`garrisoned`]'s 12 imps and 4 gogs, removable (E08 T114b, the adventure lane's).
fn map_garrison(rules: &GameRuleset, (x, y): (u16, u16), owner: Option<u8>) -> ObjectSetup {
    let army = [(0, IMP, 12), (1, GOG, 4)].map(|(slot, creature, count)| ArmyStack {
        slot,
        creature,
        count,
    });
    ObjectSetup {
        scenery: Scenery::default(),
        class: 0,
        anchor: Pos::new(x, y, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:garrison"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Garrison {
            army: army.to_vec(),
            removable: true,
        },
        owner: owner.map(PlayerId::new),
    }
}

// covers: ADV-GAR-006, TWN-VEW-002, TWN-VEW-003
#[test]
fn a_map_garrison_shows_at_a_towns_levels_and_a_new_tavern_tells_its_raised_level() {
    // E08 T114b (the adventure lane's, `cross-lane`): a map garrison's army by the levels of a
    // town's garrison: the viewer's Taverns, a hero's Visions from its entrance; a Tavern's build
    // tells its owner's raised view after the towns' (one `Told` for both).
    let rules = tavern_rules();
    let mut setup = garrisoned(&rules);
    setup.towns[0].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY,
        forbidden: SlotSet::EMPTY,
    };
    setup
        .map
        .objects
        .push(map_garrison(&rules, (0, 3), Some(1)));
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    let seen = |game: &GameState, viewer| observe(game, &rules, Viewer::Player(viewer)).garrisons;
    assert_eq!(seen(&game, RED)[0].garrison, shown(0));
    let record = rules.towns().town(faction(&rules, "t:town")).unwrap();
    let tavern = record.building_by_key("tavern").unwrap();
    let events = run(&rules, &mut game, RED, build(T0, tavern));
    let red = seen(&game, RED);
    assert_eq!(red[0].garrison, shown(1));
    let (object_type, anchor) = (red[0].object_type, Pos::new(0, 3, 0));
    let stack_seen = |creature| GameEvent::GarrisonStackSeen {
        player: RED,
        object_type,
        anchor,
        stack: GarrisonStackView {
            creature,
            count_word: None,
            count: None,
        },
        slot: None,
    };
    let told = [
        GameEvent::GarrisonChanged {
            player: RED,
            object_type,
            anchor,
            owner: Some(BLUE),
            level: 1,
            slots: false,
            removable: None,
        },
        stack_seen(IMP),
        stack_seen(GOG),
    ];
    assert_eq!(events[events.len() - 3..], told);
    // Blue's own view (by slot, its flag) did not change: told to red alone.
    assert!(
        events
            .iter()
            .all(|e| !matches!(e, GameEvent::GarrisonChanged { player: BLUE, .. }))
    );
    // Visions from the garrison's entrance: within the radius the counts, never the army by slot
    // nor the flag; beyond it red's Taverns (none here).
    let rules = visions_rules(3, 3);
    let mut setup = seer(&rules, (8, 8), 1, &[GOG]);
    setup
        .map
        .objects
        .push(map_garrison(&rules, (9, 9), Some(1)));
    setup
        .map
        .objects
        .push(map_garrison(&rules, (11, 8), Some(1)));
    // A third red has explored no tile of: no view (as a town's, TWN-VEW-001).
    let far = Pos::new(15, 0, 0);
    setup
        .map
        .objects
        .push(map_garrison(&rules, (15, 0), Some(1)));
    let game = GameState::new(&rules, &setup, 7).unwrap();
    assert!(!game.adventure().is_explored(RED, far));
    let views = observe(&game, &rules, Viewer::Player(RED)).garrisons;
    assert_eq!(views.len(), 2);
    let counts: Vec<Option<u32>> = views[0].garrison.stacks.iter().map(|s| s.count).collect();
    assert_eq!(
        (views[0].garrison.level, counts, &views[0].garrison.army),
        (OWNER_LEVEL, vec![Some(12), Some(4)], &None)
    );
    assert_eq!(views[0].removable, None);
    assert_eq!(views[1].garrison, shown(0));
}
