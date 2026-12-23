//! Tests of a player's world of the towns (E31 T6e3, `world.rs`; ADR-0030 point 14,
//! `docs/epics/E31-design.md` §5): each town reads the facts its viewer is shown as the game's
//! does, two stores that show the viewer the same give one world, the world of a world is that
//! world; the towns' slots, the static parts and the guessed sets.

extern crate std;

use std::format;
use std::vec;
use std::vec::Vec;

use h3_content::{CreatureTypeId, ResourceId, SpellId};

use super::*;
use crate::fixture::{
    AURORA, BROTHERHOOD, CAPITOL, CASTLE, CITADEL, CITY_HALL, DWELLING_1, DWELLING_2, FORT, GRAIL,
    KEEP, LIBRARY, LOOKOUT, MAGE_GUILD_1, MARSH, SILO, TAVERN, TOWN_HALL, VILLAGE_HALL, empty_part,
    guild_keep, part_eight_lines, part_with_keep, set, town, town_of,
};
use crate::guild::{GuildSlots, SpellSet, has_aurora};
use crate::name::TownName;
use crate::pond::PondDraw;
use crate::record::{Summoned, TownEvent};
use crate::ruleset::MAX_CREATURE_INDEXES;
use crate::view::Counts;

/// Every level a viewer may be shown a town at, owned and neutral.
const LEVELS: [TownShown; 8] = [
    TownShown::Object { owned: false },
    TownShown::Object { owned: true },
    TownShown::Seen { owned: false },
    TownShown::Seen { owned: true },
    TownShown::Top { owned: false },
    TownShown::Top { owned: true },
    TownShown::Buildings { vortex: false },
    TownShown::Buildings { vortex: true },
];

/// What a viewer shown `town` at `level` reads of it (the game's town views, TWN-VEW-001 to
/// -004): its faction; from its view its fort level, Capitol and day's mark; from the top level
/// its hall level and day's income; from its buildings' view the view's fields.
#[derive(Debug, PartialEq, Eq)]
struct Facts {
    faction: FactionId,
    view: Option<(FortLevel, bool, bool)>,
    top: Option<(u8, Vec<(ResourceId, u32)>)>,
    buildings: Option<Buildings>,
}

/// The buildings' view's fields (`h3_game::TownBuildingsView`'s, but the boat spot).
type Buildings = (
    (BuildingSet, BuildingSet),
    Counts,
    Option<Summoned>,
    GuildSlots,
    (bool, bool, Option<PondDraw>),
);

fn facts(town: &Town, part: &TownRuleset, level: TownShown) -> Facts {
    let (view, top, buildings) = match level {
        TownShown::Object { .. } => (false, false, false),
        TownShown::Seen { .. } => (true, false, false),
        TownShown::Top { .. } => (true, true, false),
        TownShown::Buildings { .. } => (true, true, true),
    };
    // The Mana Vortex's flag: its owner's and a visiting ally's.
    let vortex = level == TownShown::Buildings { vortex: true } && town.vortex();
    Facts {
        faction: town.faction(),
        view: view.then(|| {
            (
                fort_level(town, part),
                standing_capitol(town, part).is_some(),
                town.built_today(),
            )
        }),
        top: top.then(|| (hall_level(town, part), daily_income(town, part))),
        buildings: buildings.then(|| {
            (
                (town.built(), town.forbidden()),
                Counts::of(town.counts(), part.indexes()),
                town.portal(),
                shown_slots(town.guild(), town, part),
                (has_aurora(town, part), vortex, town.pond()),
            )
        }),
    }
}

fn spell(raw: u16) -> SpellId {
    SpellId::from_raw(raw)
}

/// A static part named `name` on the map, with one event and an Aurora set of one spell.
fn town_static(name: &str) -> TownStatic {
    TownStatic {
        name: TownName::Map(name.into()),
        events: vec![TownEvent::default()],
        aurora: SpellSet::EMPTY.with(spell(1)),
    }
}

/// The store of `towns`, each named by its place, counting `part`'s creature indexes.
fn store_of(towns: &[Town], part: &TownRuleset) -> Towns {
    let towns = (towns.iter().enumerate())
        .map(|(at, town)| (town.clone(), town_static(&format!("T{at}"))))
        .collect();
    Towns::new(towns, part.indexes()).unwrap()
}

/// The Keep's towns of every fact a view shows, and the Marsh's, whose Silo pays gold.
fn towns() -> Vec<Town> {
    let guild = GuildSlots::EMPTY
        .with(0, 0, spell(1))
        .with(0, 1, spell(2))
        .with(1, 0, spell(3));
    vec![
        town(&[VILLAGE_HALL]),
        town(&[VILLAGE_HALL, FORT, TAVERN, BROTHERHOOD]),
        town(&[VILLAGE_HALL, FORT, CITADEL, DWELLING_2])
            .rebuilt(set(&[VILLAGE_HALL, FORT, CITADEL, DWELLING_2]), true),
        town(&[VILLAGE_HALL, FORT, CITADEL, CASTLE, LOOKOUT]),
        town(&[
            VILLAGE_HALL,
            TOWN_HALL,
            CITY_HALL,
            CAPITOL,
            FORT,
            CITADEL,
            CASTLE,
        ]),
        town(&[VILLAGE_HALL, TOWN_HALL, SILO]),
        town(&[
            VILLAGE_HALL,
            TOWN_HALL,
            CITY_HALL,
            GRAIL,
            MAGE_GUILD_1,
            LIBRARY,
        ])
        .with_guild(guild),
        town(&[VILLAGE_HALL, SILO, GRAIL, AURORA, DWELLING_1])
            .with_available(0, 12)
            .with_available(7, 3)
            .with_portal(Some(Summoned {
                creature: CreatureTypeId::from_raw(4),
                count: 9,
            }))
            .with_vortex(false)
            .with_pond(Some(PondDraw {
                resource: ResourceId::from_raw(0),
                amount: 2,
            })),
        town_of(MARSH, &[0]),
        town_of(MARSH, &[0, 1, 2]),
    ]
}

// covers: TWN-VEW-001, TWN-VEW-002, TWN-VEW-003, TWN-VEW-004
#[test]
fn a_world_reads_what_its_viewer_is_shown_and_is_its_own_world() {
    let part = part_with_keep(guild_keep);
    let towns = towns();
    let store = store_of(&towns, &part);
    for level in LEVELS {
        let shown = |_| Some(level);
        let world = store.world(&part, &shown);
        assert_eq!(world.len(), store.len(), "{level:?}");
        for at in 0..towns.len() {
            let id = TownId::new(u16::try_from(at).unwrap());
            let (game, kept) = (store.get(id).unwrap(), world.get(id).unwrap());
            assert_eq!(
                facts(kept, &part, level),
                facts(game, &part, level),
                "{level:?} {at}"
            );
            let name = world.town_static(id).unwrap().name.text(&part);
            let expected = match level {
                TownShown::Object { .. } => "",
                _ => store.town_static(id).unwrap().name.text(&part),
            };
            assert_eq!(name, expected, "{level:?} {at}");
        }
        assert!(world.world(&part, &shown) == world, "{level:?}");
    }
}

/// `game` and `other` show a viewer at `level` the same, and give it one world.
fn one_world(part: &TownRuleset, level: TownShown, game: &Towns, other: &Towns) {
    let id = TownId::new(0);
    let read = |towns: &Towns| facts(towns.get(id).unwrap(), part, level);
    assert_eq!(read(other), read(game), "{level:?}");
    let shown = |_| Some(level);
    assert!(
        other.world(part, &shown) == game.world(part, &shown),
        "{level:?}"
    );
}

// covers: TWN-VEW-001, TWN-VEW-003, TWN-VEW-004
#[test]
fn what_its_viewer_is_not_shown_never_changes_a_world() {
    let part = part_with_keep(guild_keep);
    let one = |town: Town, name: &str, aurora: u16| {
        let kept = TownStatic {
            name: TownName::Map(name.into()),
            events: vec![TownEvent::default(); usize::from(aurora)],
            aurora: SpellSet::EMPTY.with(spell(aurora)),
        };
        Towns::new(vec![(town, kept)], part.indexes()).unwrap()
    };
    let rich = town(&[
        VILLAGE_HALL,
        TOWN_HALL,
        CITY_HALL,
        CAPITOL,
        FORT,
        CITADEL,
        SILO,
    ])
    .rebuilt(
        set(&[VILLAGE_HALL, TOWN_HALL, CITY_HALL, CAPITOL, FORT]),
        true,
    )
    .with_available(1, 5);
    // Its object alone: another fort, Capitol, mark and name.
    let level = TownShown::Object { owned: true };
    one_world(
        &part,
        level,
        &one(rich, "A", 1),
        &one(town(&[VILLAGE_HALL]), "B", 2),
    );
    // Its view: the same fort, Capitol and mark, another hall, Silo, Grail, dwellings, guild,
    // counts, Portal, Pond and Vortex; another Aurora set and other events.
    let seen = town(&[
        VILLAGE_HALL,
        TOWN_HALL,
        FORT,
        SILO,
        DWELLING_2,
        MAGE_GUILD_1,
    ])
    .with_guild(GuildSlots::EMPTY.with(0, 0, spell(2)))
    .with_available(0, 7)
    .with_portal(Some(Summoned {
        creature: CreatureTypeId::from_raw(4),
        count: 1,
    }))
    .with_vortex(false);
    let other = town(&[VILLAGE_HALL, FORT, GRAIL, TAVERN]).with_pond(Some(PondDraw {
        resource: ResourceId::from_raw(1),
        amount: 1,
    }));
    let level = TownShown::Seen { owned: true };
    one_world(&part, level, &one(seen, "A", 1), &one(other, "A", 2));
    // The top level: the same hall and income, other dwellings, Tavern, guild and Lookout.
    let top = town(&[VILLAGE_HALL, TOWN_HALL, TAVERN, DWELLING_1, MAGE_GUILD_1]);
    let other = town(&[VILLAGE_HALL, TOWN_HALL, LOOKOUT]);
    let level = TownShown::Top { owned: false };
    one_world(&part, level, &one(top, "A", 1), &one(other, "A", 2));
    // Its buildings: the guild's slots its level does not show (a level above, the spare without
    // a Library), other events.
    let guild = |spare| {
        let first = (0..5).fold(GuildSlots::EMPTY, |slots, slot| {
            slots.with(0, slot, spell(u16::try_from(slot).unwrap() + 1))
        });
        town(&[VILLAGE_HALL, MAGE_GUILD_1]).with_guild(first.with(0, 5, spell(spare)).with(
            1,
            0,
            spell(spare),
        ))
    };
    let level = TownShown::Buildings { vortex: true };
    let other = one(guild(7), "A", 1);
    let events = TownStatic {
        events: Vec::new(),
        ..town_static("A")
    };
    let events = Towns::new(vec![(guild(7), events)], part.indexes()).unwrap();
    one_world(&part, level, &other, &events);
    // Its buildings to the rest of its owner's team (MCL-Q195): the Mana Vortex's flag too.
    let level = TownShown::Buildings { vortex: false };
    let flag = |set| one(guild(7).with_vortex(set), "A", 1);
    one_world(&part, level, &flag(true), &flag(false));
}

// covers: TWN-VEW-004
#[test]
fn a_world_keeps_the_views_counts_and_none_past_the_part() {
    // E09 T91e: the view shows every index of the part (here 16, past SoD's 14), none past it.
    let part = part_eight_lines();
    let last = part.indexes() - 1;
    assert!(last >= 14 && part.indexes() < MAX_CREATURE_INDEXES);
    let counted = town(&[VILLAGE_HALL])
        .with_available(2, 4)
        .with_available(last, 5);
    let past = counted.with_available(MAX_CREATURE_INDEXES - 1, 6);
    let one = |town: &Town| Towns::new(vec![(town.clone(), TownStatic::default())], part.indexes());
    let (counted, past) = (one(&counted).unwrap(), one(&past).unwrap());
    let shown = |_| Some(TownShown::Buildings { vortex: true });
    let world = past.world(&part, &shown);
    assert!(world == counted.world(&part, &shown));
    let kept = world.get(TownId::new(0)).unwrap();
    let at = |index| kept.available(index);
    assert_eq!((at(2), at(last), at(MAX_CREATURE_INDEXES - 1)), (4, 5, 0));
}

// covers: TWN-VEW-001
#[test]
fn a_world_keeps_the_towns_slots_up_to_the_highest_shown() {
    let part = part_with_keep(guild_keep);
    let towns = towns();
    let store = store_of(&towns, &part);
    let shown = |town: TownId| match town.raw() {
        1 => Some(TownShown::Seen { owned: true }),
        3 => Some(TownShown::Object { owned: false }),
        7 => Some(TownShown::Buildings { vortex: true }),
        _ => None,
    };
    let world = store.world(&part, &shown);
    assert_eq!(world.len(), 8);
    assert_eq!(world.indexes(), store.indexes());
    // Below the highest shown, a placeholder of the first record's faction, neutral, no fort.
    let placeholder = world.get(TownId::new(0)).unwrap();
    assert_eq!(placeholder.faction(), KEEP);
    assert_eq!(
        placeholder.built(),
        set(&[VILLAGE_HALL, DWELLING_1, DWELLING_2])
    );
    assert_eq!(world.get(TownId::new(5)).unwrap(), placeholder);
    assert_eq!(
        world.town_static(TownId::new(0)),
        Some(&TownStatic::default())
    );
    // The static parts: a name where the view shows it, an Aurora set where the buildings show,
    // no events.
    let kept = |at: u16| world.town_static(TownId::new(at)).unwrap();
    assert_eq!(kept(1).name, TownName::Map("T1".into()));
    assert_eq!((kept(1).aurora, kept(1).events.len()), (SpellSet::EMPTY, 0));
    assert_eq!(kept(3), &TownStatic::default());
    assert_eq!(kept(7).aurora, SpellSet::EMPTY.with(spell(1)));
    assert!(kept(7).events.is_empty());
    // An own town's record as its view shows it already is shared.
    let (game, world_towns) = (store.parts().0, world.parts().0);
    assert!(Arc::ptr_eq(&game[7], &world_towns[7]));
    // None shown: no town.
    assert!(store.world(&part, &|_| None).is_empty());
    // A part without records: the placeholder of the first faction with nothing built.
    let bare = Towns::new(
        vec![
            (town(&[VILLAGE_HALL]), TownStatic::default()),
            (town(&[VILLAGE_HALL]), TownStatic::default()),
        ],
        0,
    )
    .unwrap();
    let shown = |town: TownId| (town.raw() == 1).then_some(TownShown::Top { owned: true });
    let world = bare.world(&empty_part(), &shown);
    for at in 0..2 {
        let kept = world.get(TownId::new(at)).unwrap();
        assert_eq!((kept.faction(), kept.built()), (KEEP, BuildingSet::EMPTY));
    }
}

// covers: TWN-SET-003, TWN-INC-001, TWN-INC-002, TWN-SIE-003
#[test]
fn a_guessed_town_is_its_factions_standard_set_with_the_facts_shown() {
    let part = part_with_keep(guild_keep);
    let guess = |town: &Town, level| {
        let store = Towns::new(vec![(town.clone(), TownStatic::default())], 0).unwrap();
        store
            .world(&part, &|_| Some(level))
            .get(TownId::new(0))
            .unwrap()
            .built()
    };
    let castle = town(&[
        VILLAGE_HALL,
        TOWN_HALL,
        CITY_HALL,
        CAPITOL,
        FORT,
        CITADEL,
        CASTLE,
    ]);
    let seen = |owned| TownShown::Seen { owned };
    let top = |owned| TownShown::Top { owned };
    // A neutral town's two dwellings, an owned one's Tavern, its level-1 dwelling with a fort.
    let plain = town(&[VILLAGE_HALL, LOOKOUT]);
    assert_eq!(
        guess(&plain, seen(false)),
        set(&[VILLAGE_HALL, DWELLING_1, DWELLING_2])
    );
    assert_eq!(guess(&plain, seen(true)), set(&[VILLAGE_HALL, TAVERN]));
    let citadel = town(&[VILLAGE_HALL, FORT, CITADEL]);
    assert_eq!(
        guess(&citadel, seen(true)),
        set(&[VILLAGE_HALL, TAVERN, DWELLING_1, FORT, CITADEL])
    );
    // Its object alone: no fort, no Capitol.
    let object = TownShown::Object { owned: true };
    assert_eq!(guess(&castle, object), set(&[VILLAGE_HALL, TAVERN]));
    // A Capitol and a Castle from its view.
    assert_eq!(
        guess(&castle, seen(true)),
        set(&[
            VILLAGE_HALL,
            TOWN_HALL,
            CITY_HALL,
            CAPITOL,
            TAVERN,
            DWELLING_1,
            FORT,
            CITADEL,
            CASTLE
        ])
    );
    // The top level's hall, and the Grail and the Silo its income implies.
    let rich = town(&[VILLAGE_HALL, TOWN_HALL, CITY_HALL, SILO, GRAIL, LOOKOUT]);
    let halls = [VILLAGE_HALL, TOWN_HALL, CITY_HALL];
    let with = |more: &[usize]| set(&[&halls[..], more].concat());
    assert_eq!(
        guess(&rich, top(false)),
        with(&[DWELLING_1, DWELLING_2, SILO, GRAIL])
    );
    let grail = town(&[VILLAGE_HALL, TOWN_HALL, CITY_HALL, GRAIL]);
    assert_eq!(guess(&grail, top(true)), with(&[TAVERN, GRAIL]));
    let silo = town(&[VILLAGE_HALL, TOWN_HALL, CITY_HALL, SILO]);
    assert_eq!(guess(&silo, top(true)), with(&[TAVERN, SILO]));
    assert_eq!(guess(&silo, seen(true)), set(&[VILLAGE_HALL, TAVERN]));
    // The Marsh's Silo pays gold: read by the income, not by its gold alone; its Citadel alone.
    let marsh = town_of(MARSH, &[0, 1, 2]);
    assert_eq!(guess(&marsh, top(true)), town_of(MARSH, &[0, 1, 2]).built());
    assert_eq!(guess(&marsh, seen(true)), town_of(MARSH, &[0, 2]).built());
}
