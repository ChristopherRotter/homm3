//! How the original random map generator lays out what the writer writes (E14 T7b, the rmg
//! lane's `cross-lane` change; survey `docs/rules/surveys/E14-generator.md` §3.3.3, "The
//! writer's gaps" 1 to 5 and 7 to 9): one object list in the caller's order with the identifiers
//! given, the template table as given, a Seer's Hut's reward, the banned artifacts as a set, a
//! colour's main town whatever its owner and an unused colour's allowed towns.
//! [`write_laid_out`](super::write_laid_out) writes them; [`Layout::default`] is the writer's own
//! layout, byte for byte what [`write_with`](super::write_with) and [`write_in`](super::write_in)
//! write. The RoE and AB layouts (the survey's item 6, E14 T7b W2) are the writer's own, by the
//! format: a layout holds in each.

use std::borrow::Cow;
use std::collections::BTreeMap;

use super::extras::SEER_HUT_OBJECT;
use super::town::{self, HeaderTown};
use super::{
    AnyObject, Codes, Extras, Map, MapObject, ObjectTemplate, PLAYERS, RANDOM_TOWN_OBJECT,
    RESOURCE_COUNT, SPELL_COUNT, TOWN_OBJECT, WriteError, len32, object_template, out_of_range,
    templates,
};
use crate::model::Reward;

/// The primary skills a Seer's Hut's reward may raise (attack, defense, power, knowledge).
const PRIMARY_SKILLS: u8 = 4;

/// How the original random map generator lays out what the writer writes (E14 T7b, survey
/// `docs/rules/surveys/E14-generator.md` §3.3.3). `Layout::default()` is the writer's own layout:
/// byte for byte what [`write_with`](super::write_with) and [`write_in`](super::write_in) wrote
/// before.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Layout {
    /// The written object list (E14 T7b, survey items 1, 2 and 8): empty, the writer's own (the
    /// placed objects, the surface's then the underground's, then [`Extras::objects`]); otherwise every
    /// placed object and every extra object exactly once, written in this order, each with its
    /// template index, position and body. An extra object keeps [`Extras`]' position limits
    /// (past the right and bottom edges) wherever it stands, a placed one its own (on the map).
    pub order: Vec<Slot>,
    /// The template table (E14 T7b, survey item 3): empty, the writer's own (the placed objects'
    /// templates in first use, then the extra objects', the written order aside); otherwise
    /// written exactly as given, each object naming the first entry equal to its template. An
    /// entry no object names is written all the same (the generator's first two).
    pub templates: Vec<ObjectTemplate>,
    /// The reward of the Seer's Hut (class 83) at an index of [`Extras::objects`], written after
    /// its quest of [`Extras::quests`] in place of nothing (E14 T7b, survey item 4); the
    /// reader's model.
    pub rewards: BTreeMap<usize, Reward>,
    /// The banned artifacts as a set (E14 T7b, survey item 5): `None`, the writer's (the
    /// editor's, SoD's 127 to 143 and AB's 127 and 128, with [`Map::banned_artifacts`]); `Some`,
    /// exactly these codes, below the format's artifact count (AB's 129, SoD's 144), with
    /// [`Map::banned_artifacts`] empty (one source for the set). An RoE map holds none.
    pub banned_artifacts: Option<Vec<u16>>,
    /// Each colour's main town as the header names it (E14 T7b, survey item 7): `None`, the
    /// writer's (the colour's own [`AnyTown`](super::AnyTown) with [`main`](super::AnyTown::main));
    /// `Some`, the given town whatever its owner (RMG-QUIRK-23), for a colour that plays and has
    /// no main town of its own. RoE's header has no generate-hero or type byte (E14 T7b W2): the
    /// type is not written there, a town that does not generate its hero is refused.
    pub main_towns: [Option<GivenMainTown>; PLAYERS],
    /// The allowed towns of each colour nobody plays (E14 T7b, survey item 9), written in its
    /// unused bytes (SoD's bytes 4 and 5 of 15, AB's 3 and 4 of 14, RoE's byte 3 of 8: eight
    /// factions) where the writer writes 0; 0 for a colour that plays (its towns are
    /// [`Player::towns`](super::Player::towns)).
    pub unused_towns: [u16; PLAYERS],
    /// Whether an RoE map holds a Conflux town (class 98, subclass 8) as the original random map
    /// generator writes one (E14 T7e, RMG-QUIRK-32: a colour's Conflux choice taken as given):
    /// its subclass as given, RoE's town body (no required spells or alignment); the header's
    /// allowed towns stay eight factions. `false`, the writer's: refused, as
    /// [`write_in`](super::write_in) refuses it. AB and SoD hold it either way.
    pub roe_conflux: bool,
}

/// One object of [`Layout::order`] (E14 T7b, survey items 1 and 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// The object.
    pub object: ObjectRef,
    /// Its identifier (the generator's serial): `Some`, written where the body has one (a hero, a
    /// monster, a town, a random hero, a prison; an extra object's monster or town body) and
    /// unused on a body without one; `None`, the writer's (the written index plus one).
    pub identifier: Option<u32>,
}

/// An object of a map and its extras (E14 T7b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectRef {
    /// The placed object at this index of the placed objects in the writer's order: the
    /// surface's ([`Map::objects`]), then the underground's
    /// ([`Underground::objects`](super::Underground::objects)).
    Placed(usize),
    /// The object at this index of [`Extras::objects`].
    Extra(usize),
}

/// A colour's main town as given (E14 T7b, survey item 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GivenMainTown {
    /// The town: a [`MapObject::Town`], a [`MapObject::AnyTown`] or an extra object of class
    /// 77 or 98, whatever its owner, its entrance on the map. The header names its entrance (the
    /// template's first visitable tile) and level.
    pub town: ObjectRef,
    /// The header's generate-hero flag (the generator's 1).
    pub generates_hero: bool,
    /// The header's town-type byte (the generator's `0xFF`).
    pub town_type: u8,
}

/// An object of the written list.
#[derive(Debug, Clone, Copy)]
pub(super) enum Written<'a> {
    /// A placed object with its level.
    Placed(u8, &'a MapObject),
    /// An extra object with its index in [`Extras::objects`].
    Extra(usize, &'a AnyObject),
}

/// An object as written: its template's index in the table and its identifier.
#[derive(Debug, Clone, Copy)]
pub(super) struct Entry<'a> {
    /// The object.
    pub(super) object: Written<'a>,
    /// Its template's index in [`Plan::templates`].
    pub(super) template: u32,
    /// The identifier its body writes, if it has one.
    pub(super) identifier: u32,
}

/// What a checked [`Layout`] writes.
#[derive(Debug)]
pub(super) struct Plan<'a> {
    /// The template table.
    pub(super) templates: Cow<'a, [ObjectTemplate]>,
    /// The objects in the written order.
    pub(super) objects: Vec<Entry<'a>>,
    /// The given main towns' header records, by colour.
    pub(super) main_towns: [Option<HeaderTown>; PLAYERS],
}

/// The object `object` names, if any.
fn resolve<'a>(
    placed: &[(u8, &'a MapObject)],
    extras: &'a Extras,
    object: ObjectRef,
) -> Option<Written<'a>> {
    match object {
        ObjectRef::Placed(index) => placed
            .get(index)
            .map(|&(level, object)| Written::Placed(level, object)),
        ObjectRef::Extra(index) => extras
            .objects
            .get(index)
            .map(|object| Written::Extra(index, object)),
    }
}

/// Checks `layout` against the map and its extras (checked before) and plans the write: the
/// object list, the template table, the main towns; refuses what the format cannot hold.
pub(super) fn plan<'a>(
    map: &'a Map,
    extras: &'a Extras,
    layout: &'a Layout,
    codes: &Codes,
) -> Result<Plan<'a>, WriteError> {
    let placed: Vec<(u8, &MapObject)> = map.placed().collect();
    let order = order(&placed, extras, layout)?;
    let templates: Cow<'a, [ObjectTemplate]> = if layout.templates.is_empty() {
        Cow::Owned(templates(map, extras))
    } else {
        Cow::Borrowed(&layout.templates)
    };
    let objects = order
        .into_iter()
        .enumerate()
        .map(|(index, (object, identifier))| {
            let found = match object {
                Written::Placed(_, placed) => {
                    let template = object_template(placed);
                    templates.iter().position(|t| *t == template)
                }
                Written::Extra(_, extra) => templates.iter().position(|t| *t == extra.template),
            };
            let Some(template) = found else {
                return Err(out_of_range(
                    "object template (in no entry of the table; written index)",
                    index,
                ));
            };
            Ok(Entry {
                object,
                template: len32(template),
                identifier: identifier.unwrap_or_else(|| len32(index).saturating_add(1)),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    for (&index, reward) in &layout.rewards {
        if !extras.quests.contains_key(&index) {
            return Err(out_of_range("seer's reward without a quest (index)", index));
        }
        let class = extras.objects.get(index).map(|o| o.template.class);
        if class != Some(SEER_HUT_OBJECT) {
            return Err(out_of_range(
                "seer's reward of an object not a Seer's Hut (index)",
                index,
            ));
        }
        validate_reward(reward, codes)?;
    }
    if let Some(set) = &layout.banned_artifacts {
        if !map.banned_artifacts.is_empty() {
            return Err(out_of_range(
                "banned artifacts given twice (the map's count)",
                map.banned_artifacts.len(),
            ));
        }
        if let Some(&code) = set.iter().find(|&&c| usize::from(c) >= codes.artifacts) {
            return Err(out_of_range("banned artifact", code));
        }
        if let Some(&code) = set.first() {
            codes.since_ab("banned artifact in an RoE map", code)?;
        }
    }
    for (colour, &towns) in layout.unused_towns.iter().enumerate() {
        if towns == 0 {
            continue;
        }
        if map.players[colour].is_some() {
            return Err(out_of_range(
                "allowed towns of an unused colour (the colour plays)",
                colour,
            ));
        }
        if towns >> 8 != 0 {
            codes.since_ab("allowed towns in an RoE map (eight factions)", towns)?;
        }
    }
    Ok(Plan {
        templates,
        objects,
        main_towns: main_towns(map, extras, &placed, layout, codes)?,
    })
}

/// The written objects with their given identifiers: the writer's order, or the layout's checked
/// (every placed and extra object exactly once).
fn order<'a>(
    placed: &[(u8, &'a MapObject)],
    extras: &'a Extras,
    layout: &Layout,
) -> Result<Vec<(Written<'a>, Option<u32>)>, WriteError> {
    if layout.order.is_empty() {
        let typed = placed
            .iter()
            .map(|&(level, object)| (Written::Placed(level, object), None));
        let extra = (extras.objects.iter().enumerate())
            .map(|(index, object)| (Written::Extra(index, object), None));
        return Ok(typed.chain(extra).collect());
    }
    let total = placed.len() + extras.objects.len();
    let mut named = vec![false; total];
    let mut list = Vec::with_capacity(total);
    for (position, slot) in layout.order.iter().enumerate() {
        let Some(object) = resolve(placed, extras, slot.object) else {
            return Err(match slot.object {
                ObjectRef::Placed(index) => {
                    out_of_range("object list (a placed object past the map's)", index)
                }
                ObjectRef::Extra(index) => {
                    out_of_range("object list (an extra object past the extras)", index)
                }
            });
        };
        let key = match slot.object {
            ObjectRef::Placed(index) => index,
            ObjectRef::Extra(index) => placed.len() + index,
        };
        if std::mem::replace(&mut named[key], true) {
            return Err(out_of_range(
                "object list (an object named twice; its place)",
                position,
            ));
        }
        list.push((object, slot.identifier));
    }
    if list.len() < total {
        return Err(out_of_range(
            "object list (objects left out)",
            total - list.len(),
        ));
    }
    Ok(list)
}

/// Checks a Seer's Hut's reward: the codes the format may name (a resource, a primary skill, a
/// secondary skill and its level, an artifact, a spell, a creature stack).
fn validate_reward(reward: &Reward, codes: &Codes) -> Result<(), WriteError> {
    match *reward {
        Reward::Resource { resource, .. } if u32::from(resource) >= RESOURCE_COUNT => {
            Err(out_of_range("reward resource", resource))
        }
        Reward::PrimarySkill { skill, .. } if skill >= PRIMARY_SKILLS => {
            Err(out_of_range("reward primary skill", skill))
        }
        Reward::SecondarySkill { skill, level } => codes.skill(skill, level),
        Reward::Artifact(artifact) => codes.artifact(artifact),
        Reward::Spell(spell) if spell >= SPELL_COUNT => Err(out_of_range("reward spell", spell)),
        Reward::Creatures(stack) => codes.stack(stack.creature, stack.count),
        _ => Ok(()),
    }
}

/// The given main towns' header records: each for a colour that plays and has no main town of
/// its own, a town (fixed or random, placed or extra) whose entrance lies on the map; in RoE one
/// that generates its hero.
fn main_towns(
    map: &Map,
    extras: &Extras,
    placed: &[(u8, &MapObject)],
    layout: &Layout,
    codes: &Codes,
) -> Result<[Option<HeaderTown>; PLAYERS], WriteError> {
    let mut headers = [None; PLAYERS];
    for (colour, given) in layout.main_towns.iter().enumerate() {
        let Some(given) = given else {
            continue;
        };
        if map.players[colour].is_none() {
            return Err(out_of_range("main town of a colour nobody plays", colour));
        }
        if town::has_main_town(map, u8::try_from(colour).unwrap_or(u8::MAX)) {
            return Err(out_of_range(
                "main town given for a colour with its own",
                colour,
            ));
        }
        let (template, tile, level) = match resolve(placed, extras, given.town) {
            Some(Written::Placed(level, MapObject::Town(town))) => {
                (&town.template, town.tile, level)
            }
            Some(Written::Placed(level, MapObject::AnyTown(town))) => {
                (&town.template, town.tile, level)
            }
            Some(Written::Extra(_, object))
                if matches!(object.template.class, TOWN_OBJECT | RANDOM_TOWN_OBJECT) =>
            {
                (&object.template, object.tile, object.level)
            }
            _ => return Err(out_of_range("main town (not a town; colour)", colour)),
        };
        let header = town::header_town(
            template,
            tile,
            level,
            map.size,
            given.generates_hero,
            given.town_type,
        );
        let Some(header) = header else {
            return Err(out_of_range(
                "main town's entrance (off the map; colour)",
                colour,
            ));
        };
        if !given.generates_hero {
            codes.since_ab("main town without its hero in an RoE map", colour)?;
        }
        headers[colour] = Some(header);
    }
    Ok(headers)
}

#[cfg(test)]
mod tests {
    use super::super::tests::smoke_like_map;
    use super::super::{
        AnyTown, Format, MainTown, Pile, Terrain, Town, TownBuildings, Underground, write_in,
        write_laid_out,
    };
    use super::*;
    use crate::model::{
        Body, MainTown as ReadMainTown, Mission, Pos, Quest, SeerTask, Stack, Template, Text,
    };
    use crate::{Limits, RawMap, parse};

    /// `Objects.txt`'s lines of a Castle (98 0) and a random town (77 0): entered two columns
    /// left of the position.
    const CASTLE: &str = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
                          001000000000000000000000000000000000000000000000 011111111 \
                          011111111 98 0 1 0";
    const RANDOM: &str = "AVCranx0.def 000001110000011110001111111111111111111111111111 \
                          001000000000000000000000000000000000000000000000 011111111 \
                          011111111 77 0 1 0";

    fn template(class: u32, subclass: u32) -> ObjectTemplate {
        ObjectTemplate {
            def: format!("o{class}s{subclass}.def"),
            passable: [0xff, 0xff, 0xff, 0xff, 0xff, 0x7f],
            visitable: [0, 0, 0, 0, 0, 0x80],
            terrains: 0x1ff,
            menu: 0x1ff,
            class,
            subclass,
            group: 0,
            priority: 0,
        }
    }

    fn object(level: u8, tile: (u8, u8), template: ObjectTemplate) -> AnyObject {
        AnyObject {
            level,
            tile,
            template,
            owner: None,
        }
    }

    fn error(what: &'static str, value: u64) -> Result<Vec<u8>, WriteError> {
        Err(WriteError::OutOfRange { what, value })
    }

    fn laid(map: &Map, extras: &Extras, layout: &Layout) -> Result<Vec<u8>, WriteError> {
        write_laid_out(map, extras, layout, Format::Sod)
    }

    fn read(bytes: Result<Vec<u8>, WriteError>) -> RawMap {
        parse(&bytes.unwrap(), &Limits::default()).unwrap()
    }

    fn slot(object: ObjectRef, identifier: Option<u32>) -> Slot {
        Slot { object, identifier }
    }

    fn town(tile: (u8, u8), owner: Option<u8>) -> Town {
        Town {
            tile,
            template: ObjectTemplate::from_objects_txt(CASTLE).unwrap(),
            owner,
            garrison: None,
            tight_formation: false,
            buildings: TownBuildings::Standard { fort: true },
        }
    }

    /// The smoke map (a hero 0 and a monster 1 on the surface) with a neutral Castle (2) and a
    /// pile below (3).
    fn four_placed() -> Map {
        let mut map = smoke_like_map();
        map.objects.push(MapObject::Town(town((16, 12), None)));
        map.underground = Some(Underground {
            terrain: Terrain::Subterranean,
            patches: vec![],
            objects: vec![MapObject::Pile(Pile {
                tile: (6, 7),
                template: template(79, 0),
                amount: 0,
                guards: None,
            })],
        });
        map
    }

    /// Survey item 1, 2 and 8: the objects in the given order with the given identifiers (the
    /// written index plus one where none is given), a decoration past the right and bottom edges
    /// between typed objects.
    #[test]
    fn objects_are_written_in_the_given_order_with_the_given_identifiers() {
        let map = four_placed();
        let mut extra_town = object(
            0,
            (30, 30),
            ObjectTemplate::from_objects_txt(RANDOM).unwrap(),
        );
        extra_town.owner = Some(1);
        let extras = Extras {
            tiles: vec![],
            objects: vec![
                object(0, (41, 38), template(118, 0)),
                object(0, (22, 22), template(54, 3)),
                extra_town,
            ],
            quests: BTreeMap::new(),
            biographies: BTreeMap::new(),
        };
        let layout = Layout {
            order: vec![
                slot(ObjectRef::Placed(1), Some(5000)),
                slot(ObjectRef::Extra(0), None),
                slot(ObjectRef::Placed(0), Some(3000)),
                slot(ObjectRef::Extra(1), Some(4000)),
                slot(ObjectRef::Placed(3), Some(9)),
                slot(ObjectRef::Extra(2), Some(7000)),
                slot(ObjectRef::Placed(2), None),
            ],
            ..Layout::default()
        };
        let m = read(laid(&map, &extras, &layout));
        let written: Vec<_> = (m.objects.iter())
            .map(|o| {
                let class = m.templates[o.template as usize].class;
                ((o.pos.x, o.pos.y, o.pos.z), class)
            })
            .collect();
        assert_eq!(
            written,
            [
                ((20, 20, 0), 54),
                ((41, 38, 0), 118),
                ((11, 10, 0), 34),
                ((22, 22, 0), 54),
                ((6, 7, 1), 79),
                ((30, 30, 0), 77),
                ((16, 12, 0), 98),
            ]
        );
        let identifier = |index: usize| match &m.objects[index].body {
            Body::Monster(monster) => monster.identifier,
            Body::Hero(hero) => hero.identifier,
            Body::Town(town) => town.identifier,
            body => panic!("no identifier: {body:?}"),
        };
        assert_eq!(
            [0, 2, 3, 5, 6].map(identifier),
            [Some(5000), Some(3000), Some(4000), Some(7000), Some(7)]
        );
        assert_eq!(m.objects[1].body, Body::None);
        // The writer's own table, whatever the order: the placed objects' templates, then the
        // extra objects'.
        let classes: Vec<_> = m.templates.iter().map(|t| t.class).collect();
        assert_eq!(classes, [34, 54, 98, 79, 118, 54, 77]);
        // An extra object keeps the extras' limits wherever it stands.
        let mut past = extras.clone();
        past.objects[0].tile = (43, 38);
        assert_eq!(
            laid(&map, &past, &layout),
            error("object tile (past the edges)", 43 << 8 | 38)
        );
    }

    /// Survey items 1 and 2: an order must name every object exactly once.
    #[test]
    fn an_order_that_does_not_name_every_object_once_is_refused() {
        let map = four_placed();
        let extras = Extras {
            objects: vec![object(0, (41, 38), template(118, 0))],
            ..Extras::default()
        };
        let all = || {
            let mut order: Vec<_> = (0..4).map(|i| slot(ObjectRef::Placed(i), None)).collect();
            order.push(slot(ObjectRef::Extra(0), None));
            order
        };
        let with = |order: Vec<Slot>| Layout {
            order,
            ..Layout::default()
        };
        assert!(laid(&map, &extras, &with(all())).is_ok());
        assert_eq!(
            laid(&map, &extras, &with(all())),
            laid(&map, &extras, &Layout::default())
        );
        let mut order = all();
        order.pop();
        assert_eq!(
            laid(&map, &extras, &with(order)),
            error("object list (objects left out)", 1)
        );
        let mut order = all();
        order[4] = slot(ObjectRef::Placed(1), Some(3));
        assert_eq!(
            laid(&map, &extras, &with(order)),
            error("object list (an object named twice; its place)", 4)
        );
        let mut order = all();
        order.push(slot(ObjectRef::Extra(0), None));
        assert_eq!(
            laid(&map, &extras, &with(order)),
            error("object list (an object named twice; its place)", 5)
        );
        let mut order = all();
        order[0] = slot(ObjectRef::Placed(4), None);
        assert_eq!(
            laid(&map, &extras, &with(order)),
            error("object list (a placed object past the map's)", 4)
        );
        let mut order = all();
        order[4] = slot(ObjectRef::Extra(1), None);
        assert_eq!(
            laid(&map, &extras, &with(order)),
            error("object list (an extra object past the extras)", 1)
        );
    }

    /// The template as the reader reads it back.
    fn written(t: &Template) -> ObjectTemplate {
        ObjectTemplate {
            def: String::from_utf8(t.def.0.clone()).unwrap(),
            passable: t.passable,
            visitable: t.visitable,
            terrains: t.terrains,
            menu: t.editor_terrains,
            class: t.class,
            subclass: t.subclass,
            group: t.group,
            priority: t.priority,
        }
    }

    /// Survey item 3: the table as given, entries no object names included, each object naming
    /// the first entry equal to its template; an object whose template is in none is refused.
    #[test]
    fn a_given_template_table_is_written_as_given() {
        let map = smoke_like_map();
        let MapObject::Monster(pikeman) = &map.objects[1] else {
            panic!("the smoke map's second object is a monster")
        };
        let pikeman = pikeman.template.clone();
        let extras = Extras {
            objects: vec![object(0, (5, 5), template(118, 0))],
            ..Extras::default()
        };
        let table = vec![
            template(71, 0),
            template(124, 0),
            pikeman.clone(),
            ObjectTemplate::hero(0),
            pikeman,
            template(118, 0),
        ];
        let layout = Layout {
            templates: table.clone(),
            ..Layout::default()
        };
        let m = read(laid(&map, &extras, &layout));
        assert_eq!(m.templates.iter().map(written).collect::<Vec<_>>(), table);
        let named: Vec<_> = m.objects.iter().map(|o| o.template).collect();
        assert_eq!(named, [3, 2, 5]);
        let mut short = layout.clone();
        short.templates.pop();
        assert_eq!(
            laid(&map, &extras, &short),
            error(
                "object template (in no entry of the table; written index)",
                2
            )
        );
        let mut first = layout;
        first.order = vec![
            slot(ObjectRef::Extra(0), None),
            slot(ObjectRef::Placed(1), None),
            slot(ObjectRef::Placed(0), None),
        ];
        first.templates.remove(3);
        assert_eq!(
            laid(&map, &extras, &first),
            error(
                "object template (in no entry of the table; written index)",
                2
            )
        );
    }

    /// The eleven rewards, each with its codes at the format's top.
    fn rewards() -> [Reward; 11] {
        [
            Reward::Nothing,
            Reward::Experience(600),
            Reward::Mana(25),
            Reward::Morale(-2),
            Reward::Luck(3),
            Reward::Resource {
                resource: 6,
                amount: 5000,
            },
            Reward::PrimarySkill {
                skill: 3,
                amount: 2,
            },
            Reward::SecondarySkill {
                skill: 27,
                level: 3,
            },
            Reward::Artifact(143),
            Reward::Spell(69),
            Reward::Creatures(Stack {
                creature: 144,
                count: 7,
            }),
        ]
    }

    /// Survey item 4: a Seer's Hut's reward after its quest, every kind; a seer without one
    /// gives nothing, a Quest Guard after them reads as written.
    #[test]
    fn a_seer_s_reward_follows_its_quest() {
        let map = smoke_like_map();
        let mut extras = Extras::default();
        let mut layout = Layout::default();
        for (i, reward) in rewards().into_iter().enumerate() {
            let x = u8::try_from(2 * i).unwrap();
            extras.objects.push(object(0, (x, 10), template(83, 0)));
            extras.quests.insert(i, Mission::Artifacts(vec![7]));
            layout.rewards.insert(i, reward);
        }
        extras.objects.push(object(0, (30, 12), template(83, 0)));
        extras.quests.insert(11, Mission::Artifacts(vec![9]));
        extras.objects.push(object(0, (32, 12), template(215, 0)));
        extras.quests.insert(12, Mission::KillCreature(2));
        let m = read(laid(&map, &extras, &layout));
        let quest = |mission| Quest {
            mission,
            deadline: -1,
            first_visit: Text::default(),
            next_visit: Text::default(),
            completed: Text::default(),
        };
        let seers = &m.objects[2..];
        for (read, reward) in seers.iter().zip(rewards()) {
            let task = SeerTask {
                quest: quest(Mission::Artifacts(vec![7])),
                reward,
            };
            assert_eq!(read.body, Body::SeerHut(Some(task)));
        }
        let nothing = SeerTask {
            quest: quest(Mission::Artifacts(vec![9])),
            reward: Reward::Nothing,
        };
        assert_eq!(seers[11].body, Body::SeerHut(Some(nothing)));
        assert_eq!(
            seers[12].body,
            Body::QuestGuard(Some(quest(Mission::KillCreature(2))))
        );
    }

    /// Survey item 4: a reward without a quest, of an object not a Seer's Hut, or naming a code
    /// the format cannot hold is refused.
    #[test]
    fn a_reward_the_format_cannot_hold_is_refused() {
        let map = smoke_like_map();
        let mut extras = Extras::default();
        extras.objects.push(object(0, (5, 5), template(83, 0)));
        extras.quests.insert(0, Mission::Artifacts(vec![7]));
        extras.objects.push(object(0, (7, 5), template(215, 0)));
        extras.quests.insert(1, Mission::Level(3));
        extras.objects.push(object(0, (9, 5), template(83, 0)));
        let with = |index: usize, reward: Reward| Layout {
            rewards: BTreeMap::from([(index, reward)]),
            ..Layout::default()
        };
        let experience = Reward::Experience(1);
        assert!(laid(&map, &extras, &with(0, experience)).is_ok());
        assert_eq!(
            laid(&map, &extras, &with(2, experience)),
            error("seer's reward without a quest (index)", 2)
        );
        assert_eq!(
            laid(&map, &extras, &with(3, experience)),
            error("seer's reward without a quest (index)", 3)
        );
        assert_eq!(
            laid(&map, &extras, &with(1, experience)),
            error("seer's reward of an object not a Seer's Hut (index)", 1)
        );
        let refused = [
            (Reward::Artifact(144), error("artifact", 144)),
            (
                Reward::Creatures(Stack {
                    creature: 145,
                    count: 1,
                }),
                error("creature", 145),
            ),
            (
                Reward::Creatures(Stack {
                    creature: 0,
                    count: 0,
                }),
                error("stack size", 0),
            ),
            (Reward::Spell(70), error("reward spell", 70)),
            (
                Reward::SecondarySkill {
                    skill: 28,
                    level: 1,
                },
                error("secondary skill", 28),
            ),
            (
                Reward::SecondarySkill { skill: 0, level: 0 },
                error("secondary skill level", 0),
            ),
            (
                Reward::Resource {
                    resource: 7,
                    amount: 1,
                },
                error("reward resource", 7),
            ),
            (
                Reward::PrimarySkill {
                    skill: 4,
                    amount: 1,
                },
                error("reward primary skill", 4),
            ),
        ];
        for (reward, refusal) in refused {
            assert_eq!(laid(&map, &extras, &with(0, reward)), refusal, "{reward:?}");
        }
    }

    /// The smoke map in the RoE format (no hero primary skills).
    fn roe_map() -> Map {
        let mut map = smoke_like_map();
        if let MapObject::Hero(hero) = &mut map.objects[0] {
            hero.primary = None;
        }
        map
    }

    /// Survey item 5: a given set is written exactly (the editor's 141 to 143 not with it); one
    /// past the format's artifacts, a set given with the map's own, a set in an RoE map are
    /// refused.
    #[test]
    fn the_banned_artifacts_are_written_as_a_set() {
        let map = smoke_like_map();
        let extras = Extras::default();
        let with = |set: Vec<u16>| Layout {
            banned_artifacts: Some(set),
            ..Layout::default()
        };
        let generator: Vec<u16> = (127..=140).collect();
        let m = read(laid(&map, &extras, &with(generator.clone())));
        assert_eq!(m.banned_artifacts.bytes().len(), 18);
        for code in 0..144 {
            assert_eq!(
                m.banned_artifacts.get(code),
                (127..=140).contains(&code),
                "{code}"
            );
        }
        let m = read(laid(&map, &extras, &with(vec![])));
        assert_eq!(m.banned_artifacts.bytes(), [0; 18]);
        let m = read(laid(&map, &extras, &Layout::default()));
        assert!((127..144).all(|code| m.banned_artifacts.get(code)));
        assert_eq!(
            laid(&map, &extras, &with(vec![3, 144])),
            error("banned artifact", 144)
        );
        let mut banning = map.clone();
        banning.banned_artifacts = vec![3, 4];
        assert_eq!(
            laid(&banning, &extras, &with(vec![])),
            error("banned artifacts given twice (the map's count)", 2)
        );
        let roe = roe_map();
        assert_eq!(
            write_laid_out(&roe, &extras, &with(vec![1, 2]), Format::RoE),
            error("banned artifact in an RoE map", 1)
        );
        // RoE's artifacts end before 127.
        assert_eq!(
            write_laid_out(&roe, &extras, &with(generator), Format::RoE),
            error("banned artifact", 127)
        );
        assert_eq!(
            write_laid_out(&roe, &extras, &with(vec![]), Format::RoE),
            write_in(&roe, Format::RoE)
        );
    }

    /// Survey item 7: a colour's main town as given, whatever its owner, placed or extra, on
    /// either level; the other colour keeps its own.
    #[test]
    fn a_colour_s_main_town_is_given_whatever_its_owner() {
        let mut map = four_placed();
        let mut blue = AnyTown::from(&town((25, 12), Some(1)));
        blue.main = Some(MainTown {
            generates_hero: false,
        });
        map.objects.push(MapObject::AnyTown(blue));
        let random = ObjectTemplate::from_objects_txt(RANDOM).unwrap();
        let extras = Extras {
            objects: vec![
                object(1, (30, 30), random.clone()),
                object(0, (41, 38), template(118, 0)),
                object(0, (1, 5), random.clone()),
                object(0, (40, 5), random),
                // A town without a visitable tile.
                object(
                    0,
                    (5, 5),
                    ObjectTemplate {
                        visitable: [0; 6],
                        ..template(98, 0)
                    },
                ),
            ],
            ..Extras::default()
        };
        let with = |colour: usize, town: ObjectRef, generates_hero, town_type| {
            let mut layout = Layout::default();
            layout.main_towns[colour] = Some(GivenMainTown {
                town,
                generates_hero,
                town_type,
            });
            layout
        };
        let main_town = |m: &RawMap, colour: usize| {
            m.players[colour]
                .details
                .as_ref()
                .and_then(|details| details.main_town)
        };
        let at = |x, y, z| Pos { x, y, z };
        let m = read(laid(
            &map,
            &extras,
            &with(0, ObjectRef::Placed(2), true, 0xff),
        ));
        assert_eq!(
            main_town(&m, 0),
            Some(ReadMainTown {
                generate_hero: true,
                town_type: 0xff,
                pos: at(14, 12, 0),
            })
        );
        assert_eq!(
            main_town(&m, 1),
            Some(ReadMainTown {
                generate_hero: false,
                town_type: 0,
                pos: at(23, 12, 0),
            })
        );
        let m = read(laid(&map, &extras, &with(0, ObjectRef::Extra(0), false, 3)));
        assert_eq!(
            main_town(&m, 0),
            Some(ReadMainTown {
                generate_hero: false,
                town_type: 3,
                pos: at(28, 30, 1),
            })
        );
        // Blue's own main town as Red's too.
        let m = read(laid(
            &map,
            &extras,
            &with(0, ObjectRef::Placed(3), true, 0xff),
        ));
        let blue = main_town(&m, 1).map(|town| town.pos);
        assert_eq!(main_town(&m, 0).map(|town| town.pos), blue);
        // Refused: a colour nobody plays, a colour with its own, an object not a town, a town
        // entered off the map.
        let placed = ObjectRef::Placed(2);
        assert_eq!(
            laid(&map, &extras, &with(2, placed, true, 0xff)),
            error("main town of a colour nobody plays", 2)
        );
        assert_eq!(
            laid(&map, &extras, &with(1, placed, true, 0xff)),
            error("main town given for a colour with its own", 1)
        );
        for town in [
            ObjectRef::Placed(0),
            ObjectRef::Placed(5),
            ObjectRef::Extra(1),
            ObjectRef::Extra(5),
        ] {
            assert_eq!(
                laid(&map, &extras, &with(0, town, true, 0xff)),
                error("main town (not a town; colour)", 0),
                "{town:?}"
            );
        }
        for town in [
            ObjectRef::Extra(2),
            ObjectRef::Extra(3),
            ObjectRef::Extra(4),
        ] {
            assert_eq!(
                laid(&map, &extras, &with(0, town, true, 0xff)),
                error("main town's entrance (off the map; colour)", 0),
                "{town:?}"
            );
        }
    }

    /// Survey item 9: an unused colour's allowed towns in its unused bytes (SoD's 4 and 5 of
    /// 15, RoE's 3 of 8); refused for a colour that plays, past eight factions in RoE.
    #[test]
    fn an_unused_colour_writes_its_allowed_towns() {
        let mut map = roe_map();
        map.players = Default::default();
        map.objects.clear();
        let extras = Extras::default();
        let mut layout = Layout::default();
        layout.unused_towns[1] = 0x1ff;
        layout.unused_towns[7] = 0x0101;
        let bytes = laid(&map, &extras, &layout).unwrap();
        // The header before the colours: version, players, size, levels, name, description,
        // difficulty, level limit.
        let header = 4 + 1 + 4 + 1 + (4 + 4) + (4 + 10) + 1 + 1;
        for (colour, towns) in layout.unused_towns.iter().enumerate() {
            let [low, high] = towns.to_le_bytes();
            let at = header + 15 * colour;
            assert_eq!(
                bytes[at..at + 15],
                [0, 0, 0, 0, low, high, 0, 0, 0, 0xff, 0, 0, 0, 0, 0],
                "{colour}"
            );
        }
        read(Ok(bytes));
        let mut roe = Layout::default();
        roe.unused_towns[3] = 0xff;
        let bytes = write_laid_out(&map, &extras, &roe, Format::RoE).unwrap();
        let at = header - 1 + 8 * 3;
        assert_eq!(bytes[at..at + 8], [0, 0, 0, 0xff, 0, 0, 0, 0xff]);
        roe.unused_towns[3] = 0x100;
        assert_eq!(
            write_laid_out(&map, &extras, &roe, Format::RoE),
            error("allowed towns in an RoE map (eight factions)", 0x100)
        );
        // Beside played colours: the players read as before.
        let smoke = smoke_like_map();
        let mut unused = Layout::default();
        unused.unused_towns[5] = 0x1ff;
        let before = read(laid(&smoke, &extras, &Layout::default()));
        assert_eq!(read(laid(&smoke, &extras, &unused)).players, before.players);
        unused.unused_towns[0] = 1;
        assert_eq!(
            laid(&smoke, &extras, &unused),
            error("allowed towns of an unused colour (the colour plays)", 0)
        );
    }

    /// E14 T7b W2 (survey `docs/rules/surveys/E14-generator.md` §3.3.3 item 6): the RoE and AB
    /// layouts, written with a [`Layout`] and read back by the crate's reader.
    mod versions {
        use super::*;
        use crate::model::{
            Artifacts, Bits, Buildings, EventBody, HeroBody, Message as ReadMessage, MonsterBody,
            MonsterTreasure, RandomDwelling, Rewards, TimedEvent as ReadTimedEvent, TownBody,
            TownEvent as ReadTownEvent, Version,
        };
        use crate::writer::{
            ARMY_SLOTS, Event, Ground, Guards, Hero, Message, Monster, OwnedBody, OwnedObject,
            Plain, Player, Prison, RandomHero, RewardBody, RewardObject, Teams, TimedEvent,
            TownEvent, TownSpells, Treasure, random_stack,
        };

        /// An extra object: its level, position, class, subclass and owner.
        type Kind = (u8, (u8, u8), u32, u32, Option<u8>);
        /// A change to a map, its extras and its layout.
        type Change<'a> = &'a dyn Fn(&mut Map, &mut Extras, &mut Layout);

        /// The format's last artifact and creature codes: RoE's 126 and 117 (one byte), AB's 128
        /// and 144 (two).
        fn tops(format: Format) -> (u16, u16) {
            match format {
                Format::RoE => (126, 117),
                _ => (128, 144),
            }
        }

        fn army(stacks: &[(u16, u16)]) -> [Option<(u16, u16)>; ARMY_SLOTS] {
            let mut army = [None; ARMY_SLOTS];
            for (slot, &stack) in army.iter_mut().zip(stacks) {
                *slot = Some(stack);
            }
            army
        }

        /// An army as the reader reads it.
        fn read_army(stacks: &[(u16, u16)]) -> Vec<Option<Stack>> {
            let stack =
                |s: Option<(u16, u16)>| s.map(|(creature, count)| Stack { creature, count });
            army(stacks).into_iter().map(stack).collect()
        }

        fn text(s: &str) -> Text {
            Text(s.as_bytes().to_vec())
        }

        fn reward(tile: (u8, u8), class: u32, subclass: u32, body: RewardBody) -> MapObject {
            let template = template(class, subclass);
            MapObject::Reward(RewardObject {
                tile,
                template,
                body,
            })
        }

        fn owned(tile: (u8, u8), class: u32, subclass: u32, body: OwnedBody) -> MapObject {
            let template = template(class, subclass);
            MapObject::Owned(OwnedObject {
                tile,
                template,
                body,
            })
        }

        /// A Pandora's Box's rewards, its artifact and creature at the format's top.
        fn pandora(format: Format) -> Rewards {
            let (artifact, creature) = tops(format);
            Rewards {
                experience: 100,
                mana: 5,
                morale: 1,
                luck: -1,
                resources: [1, 0, 0, 0, 0, 0, 500],
                primary: [1, 0, 0, 0],
                skills: vec![(3, 2)],
                artifacts: vec![artifact, 1],
                spells: vec![10],
                creatures: vec![Stack { creature, count: 4 }],
            }
        }

        /// Red's main town: a Castle with a name, a random stack, custom buildings, an event and
        /// its spells (AB's required ones).
        fn haven(format: Format) -> AnyTown {
            AnyTown {
                tile: (25, 12),
                template: ObjectTemplate::from_objects_txt(CASTLE).unwrap(),
                owner: Some(0),
                alignment: None,
                main: Some(MainTown {
                    generates_hero: true,
                }),
                name: Some("Haven".into()),
                garrison: Some([
                    random_stack(3, true).map(|code| (code, 12)),
                    Some((1, 25)),
                    None,
                    None,
                    None,
                    None,
                    None,
                ]),
                tight_formation: true,
                buildings: TownBuildings::Custom {
                    built: [0x58, 0, 0x04, 0, 0, 0x01],
                    forbidden: [0, 1, 0, 0, 0, 0],
                },
                events: vec![TownEvent {
                    event: TimedEvent {
                        name: "Harvest".into(),
                        players: 1,
                        human: true,
                        first_day: 3,
                        ..TimedEvent::default()
                    },
                    buildings: [0b1001, 0, 0, 0, 0, 0],
                    creatures: [10, 0, 0, 0, 0, 0, 1],
                }],
                spells: TownSpells {
                    required: if format == Format::Ab {
                        vec![0, 69]
                    } else {
                        Vec::new()
                    },
                    banned: vec![8],
                },
            }
        }

        /// The extra objects: (level, position, class, subclass, owner), one of every class the
        /// editor's bodies give that `format` holds; a Seer's Hut with a quest at 3, without at 4,
        /// a Quest Guard with one at 20, without at 21.
        fn extra_kinds(format: Format) -> Vec<Kind> {
            let mut kinds = vec![
                (0, (20, 30), 26, 0, None),
                (1, (21, 30), 54, 3, None),
                (0, (22, 30), 91, 0, None),
                (0, (23, 30), 83, 0, None),
                (0, (24, 30), 83, 0, None),
                (0, (25, 30), 113, 0, None),
                (0, (26, 30), 81, 0, None),
                (0, (27, 30), 33, 0, Some(1)),
                (0, (28, 30), 5, 3, None),
                (0, (29, 30), 93, 0, None),
                (0, (30, 32), 79, 6, None),
                (0, (20, 33), 98, 2, Some(0)),
                (0, (26, 33), 77, 0, None),
                (0, (28, 33), 53, 1, Some(1)),
                (0, (29, 33), 53, 7, None),
                (0, (30, 33), 17, 0, None),
                (0, (31, 33), 216, 0, None),
                (0, (20, 35), 88, 0, None),
                (0, (21, 35), 6, 0, None),
                (0, (22, 35), 36, 0, None),
                (0, (23, 35), 215, 0, None),
                (0, (24, 35), 215, 0, None),
                (0, (41, 38), 118, 0, None),
            ];
            if format == Format::Ab {
                kinds.extend([
                    (0, (25, 35), 219, 0, None),
                    (0, (26, 35), 220, 7, None),
                    (0, (27, 35), 217, 2, None),
                    (0, (28, 35), 218, 4, None),
                ]);
            }
            kinds
        }

        /// A map of every typed object kind `format` (RoE or AB) holds, on two levels, with extras
        /// of every class the editor's bodies give there and a layout with every field set: the
        /// objects in reverse with given identifiers (every other one the written index plus one),
        /// a table with an unused first entry, a Seer's reward, the banned set, Blue's main town (a
        /// neutral town of the map), an unused colour's allowed towns.
        fn rich(format: Format) -> (Map, Extras, Layout) {
            let ab = format == Format::Ab;
            let (artifact, creature) = tops(format);
            let mut map = smoke_like_map();
            if ab {
                map.level_limit = 10;
            }
            if ab && let Some(blue) = &mut map.players[1] {
                blue.towns |= 1 << 8;
            }
            map.teams = Some(Teams {
                count: 2,
                of_player: [0, 1, 0, 0, 0, 0, 0, 0],
            });
            map.events = vec![TimedEvent {
                name: "Rain".into(),
                message: "Wet".into(),
                resources: [1, 0, 0, 0, 0, 0, -5],
                players: 3,
                human: true,
                computer: true,
                first_day: 2,
                interval: 7,
            }];
            if let MapObject::Hero(hero) = &mut map.objects[0] {
                hero.primary = None;
                hero.army = Some(army(&[(2, 20), (0, 10), (creature, 1)]));
                if let Some(artifacts) = &mut hero.artifacts {
                    artifacts.backpack = vec![artifact];
                }
            }
            if let MapObject::Monster(monster) = &mut map.objects[1] {
                monster.treasure = Some(Treasure {
                    text: "Loot".into(),
                    resources: [0, 0, 0, 0, 0, 0, 300],
                    artifact: Some(artifact),
                });
            }
            // A Stronghold in RoE, AB's Conflux.
            let fixed = Town {
                template: ObjectTemplate {
                    subclass: if ab { 8 } else { 6 },
                    ..ObjectTemplate::from_objects_txt(CASTLE).unwrap()
                },
                garrison: Some(army(&[(creature, 5)])),
                ..town((16, 12), None)
            };
            let guarded = Message {
                text: "Take".into(),
                guards: Some(army(&[(creature, 2)])),
            };
            let event = Event {
                message: Some(Message {
                    text: "Ev".into(),
                    guards: None,
                }),
                rewards: Rewards {
                    experience: 7,
                    ..Rewards::default()
                },
                players: 3,
                computer: true,
                removed_after_visit: false,
            };
            let garrison = OwnedBody::Garrison {
                owner: Some(1),
                army: army(&[(creature, 9)]),
                removable: true,
            };
            map.objects.extend([
                MapObject::Pile(Pile {
                    tile: (7, 9),
                    template: template(79, 0),
                    amount: 5,
                    guards: Some(Guards {
                        army: army(&[(creature, 3)]),
                        question: "Q".into(),
                    }),
                }),
                MapObject::Ground(Ground {
                    tile: (5, 5),
                    template: template(21, 0),
                }),
                MapObject::Plain(Plain {
                    tile: (30, 30),
                    template: template(13, 1),
                }),
                MapObject::Town(fixed),
                MapObject::AnyTown(haven(format)),
                reward(
                    (3, 20),
                    5,
                    u32::from(artifact),
                    RewardBody::Artifact(Some(guarded)),
                ),
                reward(
                    (4, 20),
                    93,
                    0,
                    RewardBody::Scroll {
                        message: None,
                        spell: 69,
                    },
                ),
                reward((5, 20), 88, 0, RewardBody::Shrine(Some(3))),
                reward(
                    (6, 20),
                    113,
                    0,
                    RewardBody::WitchHut(ab.then_some([1, 0, 0, 0])),
                ),
                reward(
                    (7, 20),
                    6,
                    0,
                    RewardBody::Pandora {
                        message: None,
                        rewards: pandora(format),
                    },
                ),
                reward((8, 20), 26, 0, RewardBody::Event(event)),
                reward((9, 20), 91, 0, RewardBody::Sign("Hi".into())),
                owned((10, 22), 53, 0, OwnedBody::Owner(Some(0))),
                owned((11, 22), 42, 0, OwnedBody::Owner(None)),
                owned((12, 22), 53, 7, OwnedBody::Resources(0x7e)),
                owned((13, 22), 33, 0, garrison),
                MapObject::Prison(Prison {
                    tile: (18, 24),
                    prisoner: Hero {
                        tile: (0, 0),
                        owner: 0,
                        hero_type: 7,
                        class: 3,
                        name: Some("Jailed".into()),
                        experience: Some(500),
                        skills: Some(vec![(1, 1)]),
                        army: Some(army(&[(creature, 2)])),
                        tight_formation: true,
                        artifacts: None,
                        spells: None,
                        primary: None,
                    },
                }),
            ]);
            if ab {
                let random_dwelling = OwnedBody::RandomDwelling {
                    owner: Some(0),
                    factions: Some(0x1ff),
                    levels: Some((0, 6)),
                };
                let vertical = OwnedBody::Garrison {
                    owner: None,
                    army: [None; ARMY_SLOTS],
                    removable: false,
                };
                map.objects.extend([
                    MapObject::Plain(Plain {
                        tile: (31, 30),
                        template: template(213, 0),
                    }),
                    MapObject::RandomHero(RandomHero {
                        tile: (22, 14),
                        owner: 1,
                        experience: Some(500),
                        army: Some(army(&[(creature, 3)])),
                        tight_formation: false,
                    }),
                    owned((14, 22), 219, 1, vertical),
                    owned((15, 22), 220, 7, OwnedBody::Resources(0x40)),
                    owned((16, 22), 216, 0, random_dwelling),
                ]);
            }
            map.underground = Some(Underground {
                terrain: Terrain::Subterranean,
                patches: vec![],
                objects: vec![
                    MapObject::Monster(Monster {
                        tile: (6, 7),
                        template: template(71, 0),
                        count: 0,
                        disposition: 2,
                        never_flees: false,
                        fixed_count: false,
                        treasure: None,
                    }),
                    MapObject::Hero(Hero {
                        tile: (3, 4),
                        owner: 0,
                        hero_type: 9,
                        class: 4,
                        name: None,
                        experience: None,
                        skills: None,
                        army: None,
                        tight_formation: false,
                        artifacts: None,
                        spells: None,
                        primary: None,
                    }),
                ],
            });
            let objects = extra_kinds(format)
                .into_iter()
                .map(|(level, tile, class, subclass, owner)| AnyObject {
                    owner,
                    ..object(level, tile, template(class, subclass))
                })
                .collect();
            let (seer, guard) = if ab {
                let army = vec![Stack { creature, count: 4 }];
                (Mission::Army(army), Mission::Artifacts(vec![artifact, 0]))
            } else {
                let army = vec![Stack { creature, count: 2 }];
                (Mission::Artifacts(vec![artifact]), Mission::Army(army))
            };
            let extras = Extras {
                tiles: vec![],
                objects,
                quests: BTreeMap::from([(3, seer), (20, guard)]),
                biographies: BTreeMap::new(),
            };
            let placed = map.placed().count();
            let mut all: Vec<ObjectRef> = (0..placed).map(ObjectRef::Placed).collect();
            all.extend((0..extras.objects.len()).map(ObjectRef::Extra));
            let order = (all.into_iter().rev().enumerate())
                .map(|(k, object)| slot(object, (k % 2 == 0).then(|| 5000 + len32(k))))
                .collect();
            let mut table = vec![template(118, 99)];
            table.extend(templates(&map, &extras).into_iter().rev());
            let seer_reward = if ab {
                Reward::Artifact(artifact)
            } else {
                Reward::Creatures(Stack { creature, count: 3 })
            };
            let mut layout = Layout {
                order,
                templates: table,
                rewards: BTreeMap::from([(3, seer_reward)]),
                banned_artifacts: Some(if ab { vec![5, 127, 128] } else { vec![] }),
                ..Layout::default()
            };
            layout.main_towns[1] = Some(GivenMainTown {
                town: ObjectRef::Placed(5),
                generates_hero: true,
                town_type: 0xff,
            });
            layout.unused_towns[5] = if ab { 0x1ff } else { 0xff };
            (map, extras, layout)
        }

        /// What the reader reads of [`rich`]'s objects, in the writer's own order (the placed
        /// objects, the surface's then the underground's, then the extras): position, class and
        /// body, an identifier `Some(0)` where the format writes one.
        fn expected(format: Format) -> Vec<(Pos, u32, Body)> {
            let ab = format == Format::Ab;
            let (artifact, creature) = tops(format);
            let at = |x, y, z| Pos { x, y, z };
            let id = ab.then_some(0);
            let hero = |owner, hero_type| HeroBody {
                identifier: id,
                owner,
                hero_type,
                patrol: 0xff,
                sex: 0xff,
                spell: ab.then_some(0xfe),
                ..HeroBody::default()
            };
            let hero_body = |body: HeroBody| Body::Hero(Box::new(body));
            let mut worn = vec![None; 18];
            worn[3] = Some(7);
            worn[13] = Some(4);
            let spells = |codes: &[u8]| Bits(town::spell_bits(codes).to_vec());
            let town_body = |body: TownBody| Body::Town(Box::new(body));
            let empty_town = TownBody {
                identifier: id,
                buildings: Buildings::Standard { fort: true },
                required_spells: ab.then(|| spells(&[])),
                banned_spells: spells(&[]),
                alignment: 0xff,
                ..TownBody::default()
            };
            let random = if ab { 0xfff9 } else { 0xf9 };
            let mut list = vec![
                (
                    at(11, 10, 0),
                    34,
                    hero_body(HeroBody {
                        name: Some(text("Red")),
                        experience: Some(0),
                        secondary_skills: Some(vec![(1, 2), (23, 1)]),
                        army: Some(read_army(&[(2, 20), (0, 10), (creature, 1)])),
                        artifacts: Some(Artifacts {
                            worn,
                            backpack: vec![Some(artifact)],
                        }),
                        ..hero(0, 0)
                    }),
                ),
                (
                    at(20, 20, 0),
                    54,
                    Body::Monster(MonsterBody {
                        identifier: id,
                        count: 10,
                        disposition: 4,
                        treasure: Some(MonsterTreasure {
                            text: text("Loot"),
                            resources: [0, 0, 0, 0, 0, 0, 300],
                            artifact: Some(artifact),
                        }),
                        never_flees: true,
                        no_growth: true,
                    }),
                ),
                (
                    at(7, 9, 0),
                    79,
                    Body::Resource {
                        message: Some(ReadMessage {
                            text: text("Q"),
                            guards: Some(read_army(&[(creature, 3)])),
                        }),
                        amount: 5,
                    },
                ),
                (at(5, 5, 0), 21, Body::None),
                (at(30, 30, 0), 13, Body::None),
                (
                    at(16, 12, 0),
                    98,
                    town_body(TownBody {
                        owner: 0xff,
                        garrison: Some(read_army(&[(creature, 5)])),
                        ..empty_town.clone()
                    }),
                ),
                (
                    at(25, 12, 0),
                    98,
                    town_body(TownBody {
                        owner: 0,
                        name: Some(text("Haven")),
                        garrison: Some(read_army(&[(random, 12), (1, 25)])),
                        formation: 1,
                        buildings: Buildings::Custom {
                            built: [0x58, 0, 0x04, 0, 0, 0x01],
                            forbidden: [0, 1, 0, 0, 0, 0],
                        },
                        required_spells: ab.then(|| spells(&[0, 69])),
                        banned_spells: spells(&[8]),
                        events: vec![ReadTownEvent {
                            event: ReadTimedEvent {
                                name: text("Harvest"),
                                players: 1,
                                human: true,
                                first_day: 3,
                                ..ReadTimedEvent::default()
                            },
                            buildings: [0b1001, 0, 0, 0, 0, 0],
                            creatures: [10, 0, 0, 0, 0, 0, 1],
                        }],
                        ..empty_town.clone()
                    }),
                ),
                (
                    at(3, 20, 0),
                    5,
                    Body::Artifact(Some(ReadMessage {
                        text: text("Take"),
                        guards: Some(read_army(&[(creature, 2)])),
                    })),
                ),
                (
                    at(4, 20, 0),
                    93,
                    Body::Scroll {
                        message: None,
                        spell: 69,
                    },
                ),
                (at(5, 20, 0), 88, Body::Shrine { spell: 3 }),
                (
                    at(6, 20, 0),
                    113,
                    Body::WitchHut(Bits(if ab { vec![1, 0, 0, 0] } else { vec![] })),
                ),
                (
                    at(7, 20, 0),
                    6,
                    Body::Pandora {
                        message: None,
                        rewards: pandora(format),
                    },
                ),
                (
                    at(8, 20, 0),
                    26,
                    Body::Event(EventBody {
                        message: Some(ReadMessage {
                            text: text("Ev"),
                            guards: None,
                        }),
                        rewards: Rewards {
                            experience: 7,
                            ..Rewards::default()
                        },
                        players: 3,
                        computer: true,
                        remove_after_visit: false,
                    }),
                ),
                (at(9, 20, 0), 91, Body::Sign(text("Hi"))),
                (at(10, 22, 0), 53, Body::Mine { owner: 0 }),
                (at(11, 22, 0), 42, Body::Owned { owner: 0xff }),
                (
                    at(12, 22, 0),
                    53,
                    Body::AbandonedMine(Bits(vec![0x7e, 0, 0, 0])),
                ),
                (
                    at(13, 22, 0),
                    33,
                    Body::Garrison {
                        owner: 1,
                        army: read_army(&[(creature, 9)]),
                        removable: true,
                    },
                ),
                (
                    at(18, 24, 0),
                    62,
                    hero_body(HeroBody {
                        name: Some(text("Jailed")),
                        experience: Some(500),
                        secondary_skills: Some(vec![(1, 1)]),
                        army: Some(read_army(&[(creature, 2)])),
                        formation: 1,
                        ..hero(0xff, 7)
                    }),
                ),
            ];
            if ab {
                list.extend([
                    (at(31, 30, 0), 213, Body::None),
                    (
                        at(23, 14, 0),
                        70,
                        hero_body(HeroBody {
                            experience: Some(500),
                            army: Some(read_army(&[(creature, 3)])),
                            ..hero(1, 0xff)
                        }),
                    ),
                    (
                        at(14, 22, 0),
                        219,
                        Body::Garrison {
                            owner: 0xff,
                            army: read_army(&[]),
                            removable: false,
                        },
                    ),
                    (
                        at(15, 22, 0),
                        220,
                        Body::AbandonedMine(Bits(vec![0x40, 0, 0, 0])),
                    ),
                    (
                        at(16, 22, 0),
                        216,
                        Body::RandomDwelling(RandomDwelling {
                            owner: 0,
                            faction: Some((0, Some(Bits(vec![0xff, 0x01])))),
                            levels: Some((0, 6)),
                        }),
                    ),
                ]);
            }
            let random_monster = MonsterBody {
                identifier: id,
                disposition: 2,
                ..MonsterBody::default()
            };
            list.extend([
                (at(6, 7, 1), 71, Body::Monster(random_monster.clone())),
                (
                    at(4, 4, 1),
                    34,
                    hero_body(HeroBody {
                        experience: Some(0),
                        ..hero(0, 9)
                    }),
                ),
            ]);
            let quest = |mission| Quest {
                mission,
                deadline: -1,
                first_visit: Text::default(),
                next_visit: Text::default(),
                completed: Text::default(),
            };
            let (seer, guard, reward) = if ab {
                let army = vec![Stack { creature, count: 4 }];
                (
                    Mission::Army(army),
                    Mission::Artifacts(vec![artifact, 0]),
                    Reward::Artifact(artifact),
                )
            } else {
                let army = vec![Stack { creature, count: 2 }];
                let reward = Reward::Creatures(Stack { creature, count: 3 });
                (
                    Mission::Artifacts(vec![artifact]),
                    Mission::Army(army),
                    reward,
                )
            };
            let all_factions = if ab { vec![0xff, 0x01] } else { vec![0xff] };
            let mut bodies = vec![
                Body::Event(EventBody {
                    players: 0xff,
                    remove_after_visit: true,
                    ..EventBody::default()
                }),
                Body::Monster(random_monster),
                Body::Sign(Text::default()),
                Body::SeerHut(Some(SeerTask {
                    quest: quest(seer),
                    reward,
                })),
                Body::SeerHut(None),
                Body::WitchHut(Bits(if ab {
                    vec![0xbf, 0xef, 0xff, 0x0f]
                } else {
                    vec![]
                })),
                Body::Scholar { kind: -1, code: 0 },
                Body::Garrison {
                    owner: 1,
                    army: read_army(&[]),
                    removable: true,
                },
                Body::Artifact(None),
                Body::Scroll {
                    message: None,
                    spell: 0,
                },
                Body::Resource {
                    message: None,
                    amount: 0,
                },
                town_body(TownBody {
                    owner: 0,
                    ..empty_town.clone()
                }),
                town_body(TownBody {
                    owner: 0xff,
                    ..empty_town
                }),
                Body::Mine { owner: 1 },
                Body::AbandonedMine(Bits(vec![0x7e, 0, 0, 0])),
                Body::Owned { owner: 0xff },
                Body::RandomDwelling(RandomDwelling {
                    owner: 0xff,
                    faction: Some((0, Some(Bits(all_factions)))),
                    levels: Some((0, 6)),
                }),
                Body::Shrine { spell: 0xff },
                Body::Pandora {
                    message: None,
                    rewards: Rewards::default(),
                },
                Body::Grail { radius: 0 },
                Body::QuestGuard(Some(quest(guard))),
                Body::QuestGuard(None),
                Body::None,
            ];
            if ab {
                bodies.extend([
                    Body::Garrison {
                        owner: 0xff,
                        army: read_army(&[]),
                        removable: true,
                    },
                    Body::AbandonedMine(Bits(vec![0x7e, 0, 0, 0])),
                    Body::RandomDwelling(RandomDwelling {
                        owner: 0xff,
                        faction: Some((0, Some(Bits(vec![0xff, 0x01])))),
                        levels: None,
                    }),
                    Body::RandomDwelling(RandomDwelling {
                        owner: 0xff,
                        faction: None,
                        levels: Some((0, 6)),
                    }),
                ]);
            }
            for ((level, (x, y), class, _, _), body) in extra_kinds(format).into_iter().zip(bodies)
            {
                list.push((at(x, y, level), class, body));
            }
            list
        }

        /// `body` with the identifier `identifier` where it has one.
        fn identified(mut body: Body, identifier: u32) -> Body {
            match &mut body {
                Body::Hero(hero) if hero.identifier.is_some() => hero.identifier = Some(identifier),
                Body::Monster(monster) if monster.identifier.is_some() => {
                    monster.identifier = Some(identifier);
                }
                Body::Town(town) if town.identifier.is_some() => town.identifier = Some(identifier),
                _ => {}
            }
            body
        }

        /// [`rich`]'s map written in `format` and read back: the version, the header (the level
        /// limit, the players with their allowed towns, main towns and heroes, an unused colour's
        /// towns, the teams, the allowed heroes, AB's placeholders, the banned sets), every
        /// object's position, template, identifier and body in the given order, the timed events.
        fn reads_back_as_written(format: Format, version: Version) {
            let ab = format == Format::Ab;
            let (map, extras, layout) = rich(format);
            let bytes = write_laid_out(&map, &extras, &layout, format).unwrap();
            let m = read(Ok(bytes.clone()));
            assert_eq!(m.header.version, version);
            assert_eq!(m.header.level_limit, if ab { 10 } else { 0 });
            let at = |x, y, z| Pos { x, y, z };
            let details = |colour: usize| m.players[colour].details.clone().unwrap();
            let red = details(0);
            assert_eq!((m.players[0].human, m.players[0].computer), (true, true));
            assert_eq!((red.town_choice, red.allowed_towns), (0, 1));
            assert_eq!(
                red.main_town,
                Some(ReadMainTown {
                    generate_hero: true,
                    town_type: 0,
                    pos: at(23, 12, 0),
                })
            );
            assert_eq!(red.main_hero.map(|hero| hero.hero_type), Some(0));
            let heroes: Vec<u8> = red.heroes.iter().map(|hero| hero.hero_type).collect();
            assert_eq!(heroes, if ab { vec![0, 9] } else { vec![] });
            assert_eq!(red.unknown, 0);
            let blue = details(1);
            assert_eq!((m.players[1].human, m.players[1].computer), (false, true));
            assert_eq!(blue.allowed_towns, if ab { 0x140 } else { 0x40 });
            // The given main town, a neutral Stronghold (AB: a Conflux) as the generator's: RoE
            // writes no generate-hero or type byte (read as true and 0).
            assert_eq!(
                blue.main_town,
                Some(ReadMainTown {
                    generate_hero: true,
                    town_type: if ab { 0xff } else { 0 },
                    pos: at(14, 12, 0),
                })
            );
            assert!(m.players[2..].iter().all(|p| p.details.is_none()));
            // The unused colours 2 to 7, colour 5's allowed towns in its bytes.
            let unused = |towns: u16| -> Vec<u8> {
                let [low, high] = towns.to_le_bytes();
                if ab {
                    vec![0, 0, 0, low, high, 0, 0, 0, 0xff, 0, 0, 0, 0, 0]
                } else {
                    vec![0, 0, 0, low, 0, 0, 0, 0xff]
                }
            };
            let colours = [0, 0, 0, layout.unused_towns[5], 0, 0].map(unused).concat();
            assert!(bytes.windows(colours.len()).any(|w| w == colours));
            assert_eq!(m.teams, map.teams);
            // Every hero type but the prisoner's (7); AB's the editor's default too.
            let mut allowed = if ab {
                let mut bytes = vec![0xef];
                bytes.extend([0xff; 17]);
                bytes.extend([0x01, 0]);
                bytes
            } else {
                vec![0xff; 16]
            };
            allowed[0] &= !0x80;
            assert_eq!(m.allowed_heroes.bytes(), allowed);
            assert!(m.placeholders.is_empty() && m.disposed_heroes.is_empty());
            let banned = if ab {
                let mut bytes = vec![0x20];
                bytes.extend([0; 14]);
                bytes.extend([0x80, 0x01]);
                bytes
            } else {
                vec![]
            };
            assert_eq!(m.banned_artifacts.bytes(), banned);
            assert_eq!(
                (m.banned_spells.bytes(), m.banned_skills.bytes()),
                (&[][..], &[][..])
            );
            assert!(m.custom_heroes.is_empty());
            // The table as given, every object in the given order with its template, position,
            // identifier (none in RoE) and body.
            let table: Vec<ObjectTemplate> = m.templates.iter().map(written).collect();
            assert_eq!(table, layout.templates);
            let expected = expected(format);
            let placed = map.placed().count();
            assert_eq!(m.objects.len(), expected.len());
            for (k, (object, slot)) in m.objects.iter().zip(&layout.order).enumerate() {
                let index = match slot.object {
                    ObjectRef::Placed(index) => index,
                    ObjectRef::Extra(index) => placed + index,
                };
                let (pos, class, body) = expected[index].clone();
                let identifier = slot.identifier.unwrap_or(len32(k) + 1);
                let template = &m.templates[object.template as usize];
                let first = table.iter().position(|t| *t == written(template));
                assert_eq!(first, Some(object.template as usize), "{k}");
                assert_eq!(
                    (object.pos, template.class, &object.body),
                    (pos, class, &identified(body, identifier)),
                    "{k}: {:?}",
                    slot.object
                );
            }
            assert_eq!(
                m.events,
                [ReadTimedEvent {
                    name: text("Rain"),
                    message: text("Wet"),
                    resources: [1, 0, 0, 0, 0, 0, -5],
                    players: 3,
                    human: true,
                    computer: true,
                    first_day: 2,
                    interval: 7,
                }]
            );
            // The writer's own layout in the format: the same objects in the writer's order.
            let own = read(write_laid_out(&map, &extras, &Layout::default(), format));
            assert_eq!(own.objects.len(), expected.len());
            let read_in = read(write_in(&map, format));
            assert_eq!(read_in.objects.len(), placed);
        }

        #[test]
        fn an_roe_map_holds_every_object_roe_can() {
            reads_back_as_written(Format::RoE, Version::RoE);
        }

        #[test]
        fn an_ab_map_holds_every_object_ab_can() {
            reads_back_as_written(Format::Ab, Version::Ab);
        }

        /// The smoke map with a Castle, Red's main town, and an extra Seer's Hut (0) and Quest
        /// Guard (1), written in `format` with `f`'s changes.
        fn with(format: Format, f: Change<'_>) -> Result<Vec<u8>, WriteError> {
            let mut map = roe_map();
            let mut castle = AnyTown::from(&town((25, 12), Some(0)));
            castle.main = Some(MainTown {
                generates_hero: true,
            });
            map.objects.push(MapObject::AnyTown(castle));
            let mut extras = Extras {
                objects: vec![
                    object(0, (5, 5), template(83, 0)),
                    object(0, (7, 5), template(215, 0)),
                ],
                ..Extras::default()
            };
            extras.quests.insert(0, Mission::Artifacts(vec![7]));
            let mut layout = Layout::default();
            f(&mut map, &mut extras, &mut layout);
            write_laid_out(&map, &extras, &layout, format)
        }

        /// The map's Castle.
        fn castle(map: &mut Map) -> &mut AnyTown {
            match &mut map.objects[2] {
                MapObject::AnyTown(town) => town,
                _ => unreachable!("the Castle"),
            }
        }

        fn red(map: &mut Map) -> &mut Hero {
            match &mut map.objects[0] {
                MapObject::Hero(hero) => hero,
                _ => unreachable!("the smoke map's hero"),
            }
        }

        /// What only SoD holds is refused in AB with the RoE refusals' messages (banned skills and
        /// spells, a hero's spells, primary skills and fifth miscellaneous slot, an event without
        /// human players), and AB's new one, a town's alignment; codes past AB's 129 artifacts and
        /// 145 creatures.
        #[test]
        fn an_ab_map_refuses_what_only_sod_holds() {
            let ab = |f: Change<'_>| with(Format::Ab, f);
            assert!(ab(&|_, _, _| {}).is_ok());
            let refused: [(Change<'_>, _); 12] = [
                (
                    &|m, _, _| m.banned_skills = vec![3],
                    error("banned skill in an RoE map", 3),
                ),
                (
                    &|m, _, _| m.banned_spells = vec![4],
                    error("banned spell in an RoE map", 4),
                ),
                (
                    &|m, _, _| red(m).spells = Some([0; 9]),
                    error("hero spells in an RoE map", 0),
                ),
                (
                    &|m, _, _| red(m).primary = Some([1; 4]),
                    error("hero primary skills in an RoE map", 0),
                ),
                (
                    &|m, _, _| {
                        if let Some(artifacts) = &mut red(m).artifacts {
                            artifacts.worn[18] = Some(1);
                        }
                    },
                    error("artifact at misc 5 in an RoE map", 1),
                ),
                (
                    &|m, _, _| m.events = vec![TimedEvent::default()],
                    error("timed event without human players in an RoE map", 0),
                ),
                (
                    &|m, _, _| castle(m).events = vec![TownEvent::default()],
                    error("timed event without human players in an RoE map", 0),
                ),
                (
                    &|m, _, _| {
                        let town = castle(m);
                        town.template = ObjectTemplate::from_objects_txt(RANDOM).unwrap();
                        town.alignment = Some(1);
                    },
                    error("town alignment in an AB map", 1),
                ),
                (
                    &|m, _, _| m.banned_artifacts = vec![129],
                    error("banned artifact", 129),
                ),
                (
                    &|m, _, _| {
                        if let Some(artifacts) = &mut red(m).artifacts {
                            artifacts.backpack = vec![129];
                        }
                    },
                    error("artifact", 129),
                ),
                (
                    &|m, _, _| red(m).army = Some([Some((145, 1)); ARMY_SLOTS]),
                    error("creature", 145),
                ),
                (
                    &|_, _, l| {
                        l.rewards.insert(0, Reward::Artifact(129));
                    },
                    error("artifact", 129),
                ),
            ];
            for (k, (f, refusal)) in refused.into_iter().enumerate() {
                assert_eq!(ab(f), refusal, "{k}");
            }
            // What AB added is written there: the level limit, AB's last artifact banned, the
            // Conflux allowed, a Seer's quest of any mission.
            assert!(
                ab(&|m, e, _| {
                    m.level_limit = 9;
                    m.banned_artifacts = vec![128];
                    m.players[1] = Some(Player {
                        human: false,
                        computer: true,
                        towns: 0x1ff,
                    });
                    e.quests.insert(0, Mission::Level(3));
                })
                .is_ok()
            );
        }

        /// The towns RoE cannot hold are refused ("town in an RoE map": AB's Conflux, AB's required
        /// spells, SoD's alignment), a main town that does not generate its hero (RoE's header has
        /// no such byte: its own or a given one), a town event without human players; a Castle is
        /// written.
        #[test]
        fn an_roe_map_refuses_a_town_it_cannot_hold() {
            let roe = |f: Change<'_>| with(Format::RoE, f);
            let m = read(roe(&|_, _, _| {}));
            let main = m.players[0].details.as_ref().and_then(|d| d.main_town);
            assert_eq!(main.map(|town| town.pos), Some(Pos { x: 23, y: 12, z: 0 }));
            let refused: [(Change<'_>, _); 6] = [
                (
                    &|m, _, _| castle(m).template.subclass = 8,
                    error("town in an RoE map", 8),
                ),
                (
                    &|m, _, _| castle(m).spells.required = vec![1],
                    error("town in an RoE map", 0),
                ),
                (
                    &|m, _, _| {
                        let town = castle(m);
                        town.template = ObjectTemplate::from_objects_txt(RANDOM).unwrap();
                        town.alignment = Some(1);
                    },
                    error("town in an RoE map", 0),
                ),
                (
                    &|m, _, _| {
                        castle(m).main = Some(MainTown {
                            generates_hero: false,
                        })
                    },
                    error("main town without its hero in an RoE map", 0),
                ),
                (
                    &|m, _, l| {
                        castle(m).main = None;
                        l.main_towns[0] = Some(GivenMainTown {
                            town: ObjectRef::Placed(2),
                            generates_hero: false,
                            town_type: 0xff,
                        });
                    },
                    error("main town without its hero in an RoE map", 0),
                ),
                (
                    &|m, _, _| castle(m).events = vec![TownEvent::default()],
                    error("timed event without human players in an RoE map", 0),
                ),
            ];
            for (k, (f, refusal)) in refused.into_iter().enumerate() {
                assert_eq!(roe(f), refusal, "{k}");
            }
            // AB holds a main town without its hero.
            let ab = with(Format::Ab, &|m, _, _| {
                castle(m).main = Some(MainTown {
                    generates_hero: false,
                });
            });
            let main = read(ab).players[0]
                .details
                .as_ref()
                .and_then(|d| d.main_town);
            assert_eq!(main.map(|town| town.generate_hero), Some(false));
        }

        /// E14 T7e (RMG-QUIRK-32): with [`Layout::roe_conflux`] an RoE map holds a Conflux town as
        /// the original random map generator writes one, its subclass 8 with RoE's body (the
        /// Castle's bytes but the template's subclass); what else RoE cannot hold in a town stays
        /// refused, and so do the header's allowed towns past eight factions.
        #[test]
        fn an_roe_map_holds_a_conflux_town_as_the_generator_writes_it() {
            let roe = |f: Change<'_>| with(Format::RoE, f);
            let conflux = |m: &mut Map, l: &mut Layout| {
                castle(m).template.subclass = 8;
                l.roe_conflux = true;
            };
            let plain = read(roe(&|_, _, _| {}));
            let m = read(roe(&|m, _, l| conflux(m, l)));
            let town = &m.objects[2];
            assert_eq!(m.templates[town.template as usize].subclass, 8);
            assert_eq!(town.body, plain.objects[2].body);
            assert_eq!(m.players, plain.players);
            let refused: [(Change<'_>, _); 2] = [
                (
                    &|m, _, l| {
                        conflux(m, l);
                        castle(m).spells.required = vec![1];
                    },
                    error("town in an RoE map", 8),
                ),
                (
                    &|m, _, l| {
                        conflux(m, l);
                        m.players[0].as_mut().unwrap().towns = 0x100;
                    },
                    error("allowed towns in an RoE map (eight factions)", 0x100),
                ),
            ];
            for (k, (f, refusal)) in refused.into_iter().enumerate() {
                assert_eq!(roe(f), refusal, "{k}");
            }
        }

        /// RoE's Seer's Hut asks for one artifact: another mission is refused, and a quest's or a
        /// reward's code past RoE's artifacts (127) and creatures (118); extra objects are written
        /// (before E14 T7b W2 an RoE map refused them).
        #[test]
        fn an_roe_map_refuses_a_quest_it_cannot_hold() {
            let roe = |f: Change<'_>| with(Format::RoE, f);
            let m = read(roe(&|_, e, _| {
                e.objects.push(object(0, (41, 38), template(118, 0)));
            }));
            let quest = Quest {
                mission: Mission::Artifacts(vec![7]),
                deadline: -1,
                first_visit: Text::default(),
                next_visit: Text::default(),
                completed: Text::default(),
            };
            let bodies: Vec<&Body> = m.objects[3..].iter().map(|o| &o.body).collect();
            let nothing = SeerTask {
                quest,
                reward: Reward::Nothing,
            };
            assert_eq!(
                bodies,
                [
                    &Body::SeerHut(Some(nothing)),
                    &Body::QuestGuard(None),
                    &Body::None
                ]
            );
            let not_one = error(
                "a Seer's Hut's quest in an RoE map (not one artifact; index)",
                0,
            );
            let refused: [(Change<'_>, _); 7] = [
                (
                    &|_, e, _| {
                        e.quests.insert(0, Mission::Level(3));
                    },
                    not_one.clone(),
                ),
                (
                    &|_, e, _| {
                        e.quests.insert(0, Mission::Artifacts(vec![1, 2]));
                    },
                    not_one,
                ),
                (
                    &|_, e, _| {
                        e.quests.insert(0, Mission::Artifacts(vec![127]));
                    },
                    error("artifact", 127),
                ),
                (
                    &|_, e, _| {
                        e.quests.insert(1, Mission::Artifacts(vec![127]));
                    },
                    error("artifact", 127),
                ),
                (
                    &|_, e, _| {
                        let army = vec![Stack {
                            creature: 118,
                            count: 1,
                        }];
                        e.quests.insert(1, Mission::Army(army));
                    },
                    error("creature", 118),
                ),
                (
                    &|_, _, l| {
                        l.rewards.insert(0, Reward::Artifact(127));
                    },
                    error("artifact", 127),
                ),
                (
                    &|_, _, l| {
                        let stack = Stack {
                            creature: 118,
                            count: 1,
                        };
                        l.rewards.insert(0, Reward::Creatures(stack));
                    },
                    error("creature", 118),
                ),
            ];
            for (k, (f, refusal)) in refused.into_iter().enumerate() {
                assert_eq!(roe(f), refusal, "{k}");
            }
        }
    }
}
