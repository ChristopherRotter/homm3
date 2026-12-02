//! How the original random map generator lays out what the writer writes (E14 T7b, the rmg
//! lane's `cross-lane` change; survey `docs/rules/surveys/E14-generator.md` §3.3.3, "The
//! writer's gaps" 1 to 5 and 7 to 9): one object list in the caller's order with the identifiers
//! given, the template table as given, a Seer's Hut's reward, the banned artifacts as a set, a
//! colour's main town whatever its owner and an unused colour's allowed towns.
//! [`write_laid_out`](super::write_laid_out) writes them; [`Layout::default`] is the writer's own
//! layout, byte for byte what [`write_with`](super::write_with) and [`write_in`](super::write_in)
//! write. The RoE and AB layouts (the survey's item 6) are not here.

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
    /// editor's 127 to 143 with [`Map::banned_artifacts`]); `Some`, exactly these codes, below
    /// the format's artifact count, with [`Map::banned_artifacts`] empty (one source for the
    /// set).
    pub banned_artifacts: Option<Vec<u16>>,
    /// Each colour's main town as the header names it (E14 T7b, survey item 7): `None`, the
    /// writer's (the colour's own [`AnyTown`](super::AnyTown) with [`main`](super::AnyTown::main));
    /// `Some`, the given town whatever its owner (RMG-QUIRK-23), for a colour that plays and has
    /// no main town of its own.
    pub main_towns: [Option<GivenMainTown>; PLAYERS],
    /// The allowed towns of each colour nobody plays (E14 T7b, survey item 9), written in its
    /// unused bytes (SoD's bytes 4 and 5 of 15) where the writer writes 0; 0 for a colour that
    /// plays (its towns are [`Player::towns`](super::Player::towns)).
    pub unused_towns: [u16; PLAYERS],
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
    // The extra objects' bodies are SoD's (the RoE layout is the survey's item 6).
    if let Some(object) = extras.objects.first() {
        codes.refuse("an extra object in an RoE map", object.template.class)?;
    }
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
            codes.refuse("banned artifact in an RoE map", code)?;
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
            codes.refuse("allowed towns in an RoE map (eight factions)", towns)?;
        }
    }
    Ok(Plan {
        templates,
        objects,
        main_towns: main_towns(map, extras, &placed, layout)?,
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
/// its own, a town (fixed or random, placed or extra) whose entrance lies on the map.
fn main_towns(
    map: &Map,
    extras: &Extras,
    placed: &[(u8, &MapObject)],
    layout: &Layout,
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

    /// The extra objects' bodies are SoD's: an RoE map refuses them (the RoE layout is the
    /// survey's item 6).
    #[test]
    fn an_roe_map_refuses_extra_objects() {
        let extras = Extras {
            objects: vec![object(0, (5, 5), template(118, 0))],
            ..Extras::default()
        };
        assert_eq!(
            write_laid_out(&roe_map(), &extras, &Layout::default(), Format::RoE),
            error("an extra object in an RoE map", 118)
        );
    }
}
