//! A record's start: the mouse-over's facts (E24 M4 T3b2, *provisional*;
//! `docs/epics/E24-design.md` §5.11): the live part's `[hover]` table (`crate::hover::Facts`) from
//! the record's first observation, as a capture's keeps it (`h3mem.Mem.hover`), so that the map's
//! hint and cursor read the engine's game.
//!
//! - **Per map object** (the map's order): its entrance's word as the hint reads it, a monster's
//!   count from the word the view gives (its first count: the original's thresholds,
//!   `hover::SIZES`, are the view's, ADV-FOG-006) and a town's index among the towns written;
//!   whether a town or a garrison defends itself (its garrison as the viewer's level shows it, a
//!   hero standing on its entrance); what the viewer knows of it (the kinds its team marked, the
//!   selected hero's marks, the player's visits) and its contents (a mine's resource and guards,
//!   a Shrine's spell, a Tree's price, a Witch Hut's skill as the player's visits learnt them).
//! - **The towns** the viewer sees, in the view's order: each one's name the map's own, else its
//!   faction's first (the client's: the engine draws none), and its faction; the viewer's towns
//!   among them in its list's order (the panels', [`super::viewer_towns`]).
//! - **The heroes** in the view's order (the live part's `heroes`): each one's type and whether
//!   the view's looks name it (since E24 M6 T3a, MCL-Q61: `GameObservation::hero_looks`, by its
//!   id); the viewer's in their types' order (the panels', `super::panels`).
//! - **The teams** the map's, each colour its own without them.
//! - **Not in the record** (MCL-Q37, the engine lanes' inboxes): the selected hero's costs over
//!   several days (the cursor's days; no record holds a query's answer: in play the host's ways,
//!   `crate::reach::Ways`, E24 M8), the tiles a monster guards (the attack cursor; in play the
//!   host's reach, past it `Hover::guarded`), whether another team's town or
//!   garrison holds an army at the viewer's level 0 (in play the host's reach's
//!   `crate::reach::Reach::defended`, E24 L5): none written (no guarded tile, no reach, no army).
//! - **A visited Seer's Hut's and Quest Guard's quest** (E24 L3) from the viewer's quest log
//!   (ADV-QST-011, ADV-QST-014): the seer, the text's variant and the mission; of a hut whose quest is
//!   done, or that never held one, the seer the view knows (ADV-VIS-006, E24 L9b).
//!   No rule is copied into the client for them (the user, 2026-11-19).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use h3_adventure::{ObjectKind, ObjectTypeId};
use h3_game::GameRuleset;
use h3_kernel::Handle;
use h3_protocol::wire::game::{
    GameObservation, Garrison, HeroDetails, Known, MapHero, Object, ObjectRef, OwnMapHero, Pos,
    QuestLogEntry,
};
use toml::{Table, Value};

use super::{Creatures, int, row};
use crate::art::MapArt;
use crate::hover::contents::{Mission, Quest, SEER};
use crate::hover::{self, BY_HERO, Learnt, SEVERAL, SIZES, VISITS, Visit};
use crate::live::TOWN_CLASS;
use crate::status::town_name_value;
use crate::{objects, quest_log};

/// A monster (class 54).
const MONSTER: u32 = 54;
/// A map garrison (class 33).
const GARRISON: u32 = 33;
/// A mine (class 53).
const MINE: u32 = 53;
/// The abandoned mine's subclass, whose resource the game draws (the name's eighth).
const ABANDONED: u32 = 7;
/// The creature banks' classes (the hint's case 0x40D3F0).
const BANKS: [u32; 5] = [16, 24, 25, 84, 85];
/// The Shrines' classes.
const SHRINES: [u32; 3] = [88, 89, 90];
/// A Tree of Knowledge.
const TREE: u32 = 102;
/// A Witch Hut.
const WITCH_HUT: u32 = 113;
/// A Quest Guard.
const QUEST_GUARD: u32 = 215;
/// A Keymaster's Tent (its mark a `visits` rule, design §4.12).
const TENT: u32 = 10;
/// The Fountain of Fortune: its bonus known by the player's own visit (design §4.11).
const FORTUNE: u32 = 30;
/// Of those, the ones a player's visit marks (the player record's bits, the Pyramid's word).
const BY_PLAYER: [u32; 4] = [22, 39, 48, 63];
/// The Water Wheel and the Windmill: a mark only once the player visited them.
const ONCE_VISITED: [u32; 2] = [109, 112];
/// The Tree of Knowledge's prices' resources: gold (its price 1) and gems (2).
const GOLD: u16 = 6;
/// Gems.
const GEMS: u16 = 5;

/// What the view shows of the map's objects, by the map's order (none for an object it does not
/// show), with each one's class as the game loads it (`Records::game_class` of the live part's:
/// the class the hint dispatches on, 219 a garrison's 33, 220 a mine's 53) and subclass.
pub(super) struct Sight<'a> {
    /// The original's number of each creature handle (E24 M5 T4c: a mine's guards).
    pub creatures: &'a Creatures,
    /// The view's object of each map object.
    pub views: Vec<Option<&'a Object>>,
    /// Each map object's class as the game loads it, and its subclass.
    pub classes: Vec<(u32, u32)>,
    /// The viewer's selected hero, by its type (E24 L3: a popup's), whose marks and lore the hints
    /// tell, none without one; outside none: the first of its list, a start's.
    pub selected: Option<Option<u16>>,
}

/// The `[hover]` table of `observation` (its art `art`; since E24 M8 T2b3b2 no map file's: the
/// teams the view's) under `rules`, the map's objects as `sight` shows them, `picks` the seed of
/// the client's own picks.
pub(super) fn table(
    observation: &GameObservation,
    picks: Option<u64>,
    art: &MapArt,
    rules: &GameRuleset,
    sight: &Sight<'_>,
) -> Table {
    let adventure = &observation.adventure;
    let info = |id: u16| observation.heroes.iter().find(|h| h.id == id);
    // Whether the view's looks name a hero (E24 M6 T3a, MCL-Q61: its own over its type's).
    let own_name =
        |id: u16, hero_type: u16| observation.hero_looks.of(id, hero_type).name.is_some();
    let class_of = |hero_type: u16| {
        rules
            .core()
            .hero_type(Handle::from_raw(hero_type))
            .map_or(0, |t| int(t.class.index()))
    };
    // The towns the viewer sees, in the view's order; the viewer's among them.
    let towns: Vec<Value> = observation
        .towns
        .iter()
        .map(|t| {
            // E09 T88 (MCL-Q67 (a)): the engine's name, a listed one by its record.
            let name = town_name_value(t, picks);
            Value::Array(alloc::vec![name, Value::Integer(i64::from(t.faction))])
        })
        .collect();
    let town_list: Vec<i64> = super::panels::viewer_towns(observation)
        .into_iter()
        .filter_map(|t| observation.towns.iter().position(|o| o.town == t.town))
        .map(int)
        .collect();
    let hero_ids: Vec<Value> = adventure
        .heroes
        .iter()
        .map(|h| {
            let t = info(h.id).map_or(0, |i| i.hero_type);
            row(&[i64::from(t), i64::from(own_name(h.id, t))])
        })
        .collect();
    // The viewer's heroes in the panels' list's order (the view's hero list, GAM-HER-003; at a
    // new game their types'); the first the selected one. E24 M7 T7b: since a hero's moves in a
    // town reorder the engine's list (a garrison hero that leaves comes last), a list by type
    // named another slot's hero under the pointer than the panel draws and a click selects.
    let mine: Vec<(u16, usize, &MapHero)> = super::panels::kingdom_heroes(observation)
        .into_iter()
        .map(|(i, h, info)| (info.hero_type, i, h))
        .collect();
    let hero_list: Vec<Value> = mine
        .iter()
        .map(|&(t, _, h)| row(&[i64::from(t), class_of(t), i64::from(own_name(h.id, t))]))
        .collect();
    let selected = match sight.selected {
        None => mine.first(),
        Some(chosen) => mine.iter().find(|&&(t, ..)| Some(t) == chosen),
    };
    let seer = Seer::of(
        observation,
        selected.map(|&(_, _, h)| h.id),
        (rules, sight.creatures),
    );
    let own = seer.own;
    let teams: Vec<i64> = super::teams(observation).map(i64::from).to_vec();
    let mut words = Vec::with_capacity(sight.views.len());
    let mut armed = Vec::with_capacity(sight.views.len());
    let mut visits = Vec::with_capacity(sight.views.len());
    let mut scopes = Vec::with_capacity(sight.views.len());
    let mut contents = Contents::default();
    for (index, (view, &(class, subclass))) in sight.views.iter().zip(&sight.classes).enumerate() {
        let entrance = objects::entrance(art, index);
        let Some((object, (ex, ey))) = view.zip(entrance) else {
            words.push(Value::Integer(-1));
            armed.push(Value::Integer(0));
            visits.push(row(&[0, -1]));
            scopes.push(row(&[0, 0]));
            continue;
        };
        let level = object.anchor.level;
        let at_entrance = |p: &Pos| (i32::from(p.x), i32::from(p.y), p.level) == (ex, ey, level);
        let word = match class {
            MONSTER => object.monster.map_or(0, |m| first_count(m.count_word)),
            TOWN_CLASS => object
                .town
                .and_then(|id| observation.towns.iter().position(|t| t.town == id))
                .map_or(0, int),
            _ => 0,
        };
        words.push(Value::Integer(word));
        let visitor = adventure.heroes.iter().any(|h| at_entrance(&h.pos));
        let defended = match class {
            TOWN_CLASS => object
                .town
                .and_then(|id| observation.towns.iter().find(|t| t.town == id))
                .is_some_and(|t| visitor || holds(&t.garrison)),
            GARRISON => observation
                .garrisons
                .iter()
                .find(|g| (g.object_type, g.anchor) == (object.object_type, object.anchor))
                .is_some_and(|g| holds(&g.garrison)),
            _ => false,
        };
        armed.push(Value::Integer(i64::from(defended)));
        let visit = seer.visit((index, class, subclass), object, &mut contents);
        let mark = visit.visited.map_or(-1, i64::from);
        visits.push(row(&[i64::from(visit.known), mark]));
        scopes.push(row(&scope(class, seer.kind(object), object.object_type)));
    }
    let rows = art.size.saturating_mul(art.levels);
    // stub: MCL-Q37 (the tiles a monster guards: none in the record; in play the reach's)
    let guarded: Vec<Value> = (0..rows)
        .map(|_| Value::String("0".repeat(art.size)))
        .collect();
    let mut t = Table::new();
    t.insert("words".into(), Value::Array(words));
    t.insert("armed".into(), Value::Array(armed));
    t.insert("towns".into(), Value::Array(towns));
    t.insert("hero_ids".into(), Value::Array(hero_ids));
    t.insert("hero_list".into(), Value::Array(hero_list));
    t.insert("town_list".into(), row(&town_list));
    t.insert("teams".into(), row(&teams));
    t.insert("guarded".into(), Value::Array(guarded));
    // stub: MCL-Q37 (the selected hero's costs over several days: none in the record; in play the
    // host's ways)
    t.insert("reach".into(), Value::Array(Vec::new()));
    let day_points = own.map_or(0, |o| i64::from(o.max_movement));
    t.insert("day_points".into(), Value::Integer(day_points));
    t.insert("visits".into(), Value::Array(visits));
    t.insert("scopes".into(), Value::Array(scopes));
    contents.insert(&mut t);
    t
}

/// What the hints read of the view `observation` with the viewer's hero `hero` selected (E24 L1,
/// E24-design-last.md §9.15; none: a town, whose view shows no hero's mark), under `rules` and the
/// creatures' numbers `creatures`: `objects` the map's objects the view shows, each its index, its
/// class as the game loads it, its subclass and the view's, of `count`. None where the contents do
/// not read (an index past the map's).
#[must_use]
pub fn learnt<'a>(
    observation: &GameObservation,
    hero: Option<u16>,
    numbered: (&GameRuleset, &Creatures),
    objects: impl Iterator<Item = (usize, u32, u32, &'a Object)>,
    count: usize,
) -> Option<Learnt> {
    let seer = Seer::of(observation, hero, numbered);
    let mut visits = alloc::vec![Visit::default(); count];
    let mut contents = Contents::default();
    for (index, class, subclass, object) in objects {
        let visit = seer.visit((index, class, subclass), object, &mut contents);
        (visits.get_mut(index).into_iter()).for_each(|slot| *slot = visit);
    }
    let mut table = Table::new();
    contents.insert(&mut table);
    let contents = hover::contents::read(table, count);
    contents.map(|contents| Learnt { visits, contents })
}

/// A view's reader of what the hints show of its objects with one of its heroes selected (E24 L1:
/// [`table`]'s, [`learnt`]'s).
struct Seer<'a> {
    observation: &'a GameObservation,
    rules: &'a GameRuleset,
    creatures: &'a Creatures,
    /// The object kinds its team knows.
    kinds: BTreeSet<u16>,
    /// What its player learnt of the objects, by their type and anchor.
    known: BTreeMap<(u16, u8, u16, u16), &'a Known>,
    /// The selected hero, its own view and its details.
    selected: bool,
    own: Option<&'a OwnMapHero>,
    details: Option<&'a HeroDetails>,
}

impl<'a> Seer<'a> {
    fn of(
        observation: &'a GameObservation,
        hero: Option<u16>,
        (rules, creatures): (&'a GameRuleset, &'a Creatures),
    ) -> Self {
        let adventure = &observation.adventure;
        let mut heroes = adventure.heroes.iter();
        let own = hero.and_then(|id| heroes.find(|h| h.id == id)?.own.as_ref());
        let mut infos = observation.heroes.iter();
        let details = hero.and_then(|id| infos.find(|i| i.id == id)?.details.as_ref());
        Self {
            observation,
            rules,
            creatures,
            kinds: adventure.kinds.iter().copied().collect(),
            known: (adventure.known.iter())
                .map(|k| (place(k.object_type, k.anchor), &k.known))
                .collect(),
            selected: hero.is_some(),
            own,
            details,
        }
    }

    /// The rules' kind of `object`.
    fn kind(&self, object: &Object) -> Option<&'a ObjectKind> {
        self.rules
            .adventure()
            .object_type(ObjectTypeId::from_raw(object.object_type))
            .map(|t| &t.kind)
    }

    /// What the hint shows of `object`, the map's `index`, of `class` and `subclass`: its kind
    /// known and its mark; its contents' row added to `contents`.
    fn visit(
        &self,
        (index, class, subclass): (usize, u32, u32),
        object: &Object,
        contents: &mut Contents,
    ) -> Visit {
        let reference = ObjectRef {
            object_type: object.object_type,
            anchor: object.anchor,
        };
        let key = place(object.object_type, object.anchor);
        let known = self.known.get(&key).copied();
        let player_visited = known.is_some() || object.visited;
        let kind = self.kind(object);
        let hero_visited = self.own.is_some_and(|o| marked(o, reference, kind));
        let bonus = if class == FORTUNE {
            known.is_some()
        } else {
            self.kinds.contains(&object.object_type)
        };
        let visited = if class == TENT {
            let keys = u32::from(self.observation.adventure.keys);
            Some(keys >> subclass & 1 == 1)
        } else if BY_PLAYER.contains(&class) {
            self.selected.then_some(player_visited || hero_visited)
        } else if BY_HERO.contains(&class) {
            self.selected.then_some(hero_visited)
        } else if ONCE_VISITED.contains(&class) {
            player_visited.then_some(true)
        } else if VISITS.contains(&class) && ![35, 104].contains(&class) {
            Some(player_visited)
        } else {
            None
        };
        contents.add(
            index,
            class,
            subclass,
            object,
            known,
            bonus,
            self.own,
            self.details,
            self.creatures,
        );
        if [SEER, QUEST_GUARD].contains(&class) {
            let held = |q: &&QuestLogEntry| place(q.object_type, q.anchor) == key;
            let looks = &self.observation.hero_looks;
            let told = self.observation.quests.iter().find(held).map(|entry| {
                let quest = quest_log::quest(entry, looks, self.creatures);
                quest_row(index, entry.seer, Some(&quest))
            });
            // The quest done, or a hut that never held one: its seer alone (E24 L9b).
            let seer = || match known {
                Some(&Known::Seer { seer }) => Some(quest_row(index, Some(seer), None)),
                _ => None,
            };
            contents.quests.extend(told.or_else(seer));
        }
        Visit {
            known: bonus,
            visited,
        }
    }
}

/// An object's place in a map by its type `object_type` and anchor: level, row, column.
fn place(object_type: u16, a: Pos) -> (u16, u8, u16, u16) {
    (object_type, a.level, a.y, a.x)
}

/// The first count of the size word `word` (the view's, ADV-FOG-006): what the hint's
/// thresholds read back as that word (since E24 M5 T6e1 a dwelling's guards' question's count,
/// `super::visits::opened`).
pub(super) fn first_count(word: u8) -> i64 {
    usize::from(word)
        .checked_sub(1)
        .map_or(1, |i| SIZES.get(i).map_or(i64::MAX, |&s| i64::from(s)))
}

/// The first count of the size word a count of `count` reads as (E24 M5 T6e3: a record's
/// dwelling's guards' question, as [`first_count`] gives play's from the offer's word).
pub(super) fn counted(count: u32) -> i64 {
    SIZES
        .iter()
        .rev()
        .find(|&&s| s <= count)
        .map_or(1, |&s| i64::from(s))
}

/// Whether a garrison as the viewer's level shows it holds an army: a stack at level 1 and up,
/// or by slot for its owner's team; at level 0 the view tells nothing (none written: in play the
/// cursor asks the host's reach, `crate::reach::Reach::defended`, E24 L5, MCL-Q37 (a)).
fn holds(garrison: &Garrison) -> bool {
    !garrison.stacks.is_empty() || garrison.army.as_ref().is_some_and(|a| !a.is_empty())
}

/// Whether the selected hero `own` holds the mark of the object `object` of the kind `kind`: its
/// once-per-hero mark of the object, its type's day or week mark, or its kind's once-mark.
fn marked(own: &OwnMapHero, object: ObjectRef, kind: Option<&ObjectKind>) -> bool {
    let once = match kind {
        Some(
            ObjectKind::Bonus { mark, .. }
            | ObjectKind::FountainOfFortune { mark, .. }
            | ObjectKind::Sirens { mark, .. },
        ) => Some(*mark),
        _ => None,
    };
    own.marks.contains(&object)
        || own.timed.contains(&object.object_type)
        || once.is_some_and(|m| own.bonuses.once.iter().any(|b| b.mark == m))
}

/// The scope of the visit mark of an object of class `class`, kind `kind` and type `object_type`
/// as the `[hover]` table writes it (E24 M5 T10d, `crate::hover::Scope`): what [`marked`] keeps
/// it by, a kind's once-mark its number, a Magic Well's and the Stables' timed mark the type; no
/// mark for the classes whose hint shows none, nor for a Keymaster's Tent (its key).
fn scope(class: u32, kind: Option<&ObjectKind>, object_type: u16) -> [i64; 2] {
    if !VISITS.contains(&class) || [35, 104].contains(&class) {
        return [0, 0];
    }
    match kind {
        Some(
            ObjectKind::Bonus { mark, .. }
            | ObjectKind::FountainOfFortune { mark, .. }
            | ObjectKind::Sirens { mark, .. },
        ) => [2, i64::from(*mark)],
        Some(ObjectKind::MagicWell | ObjectKind::Stables { .. }) => [3, i64::from(object_type)],
        _ => [1, 0],
    }
}

/// The contents' rows of the `[hover]` table (`hover::contents`' written lists).
#[derive(Default)]
struct Contents {
    mines: Vec<Value>,
    banks: Vec<Value>,
    shrines: Vec<Value>,
    trees: Vec<Value>,
    witch_huts: Vec<Value>,
    quests: Vec<Value>,
}

/// The row of the visited object `index`'s `quest` (none: done, or a hut that never held one), its
/// hut's `seer` (a Quest Guard's 0, which no text reads).
fn quest_row(index: usize, seer: Option<u8>, quest: Option<&Quest>) -> Value {
    let [kind, variant] = quest.map_or([0, 0], |quest| [quest.mission.kind(), quest.variant]);
    let (values, pairs) = quest.map_or_else(Default::default, |quest| asked(&quest.mission));
    Value::Array(alloc::vec![
        Value::Integer(int(index)),
        Value::Integer(1),
        Value::Integer(i64::from(seer.unwrap_or_default())),
        Value::Integer(i64::from(kind)),
        Value::Integer(i64::from(variant)),
        row(&values),
        Value::Array(pairs),
    ])
}

/// What `mission` asks for in its row: its values and its pairs (a list of creatures').
fn asked(mission: &Mission) -> (Vec<i64>, Vec<Value>) {
    let numbers = |values: &[u32]| values.iter().map(|&v| i64::from(v)).collect();
    let hero = |named: Option<(u8, bool)>| {
        let (id, own) = named.map_or((-1, false), |(id, own)| (i64::from(id), own));
        alloc::vec![id, i64::from(own)]
    };
    let mut pairs = Vec::new();
    let values: Vec<i64> = match mission {
        Mission::Level(n) | Mission::DefeatMonster(n) => numbers(&[*n]),
        Mission::Skills(skills) => skills.iter().map(|&v| i64::from(v)).collect(),
        Mission::DefeatHero(named) | Mission::BeHero(named) => hero(*named),
        Mission::Artifacts(ids) => numbers(ids),
        Mission::Creatures(stacks) => {
            pairs.extend(stacks.iter().map(|&(id, n)| row(&[id.into(), n.into()])));
            Vec::new()
        }
        Mission::Resources(amounts) => amounts.iter().map(|&v| i64::from(v)).collect(),
        Mission::BePlayer(colour) => numbers(&[u32::from(*colour)]),
    };
    (values, pairs)
}

impl Contents {
    /// The row of the object `index` of `class` and `subclass` (its view `object`, what the
    /// player learnt of it `known`, its kind known `bonus`), the selected hero's `own` view and
    /// `details`, a creature by the original's number (`creatures`: a mine's guards).
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        index: usize,
        class: u32,
        subclass: u32,
        object: &Object,
        known: Option<&Known>,
        bonus: bool,
        own: Option<&OwnMapHero>,
        details: Option<&HeroDetails>,
        creatures: &Creatures,
    ) {
        let index = int(index);
        let kind_known = i64::from(bonus);
        let guards = || {
            object.guards.as_ref().map_or_else(Vec::new, |g| {
                let creature = g
                    .creature
                    .map_or(i64::from(SEVERAL), |c| i64::from(creatures.number(c)));
                alloc::vec![row(&[creature, first_count(g.count_word)])]
            })
        };
        if class == MINE {
            let resource = object.production.map_or_else(
                || {
                    if subclass < ABANDONED {
                        i64::from(subclass)
                    } else {
                        0
                    }
                },
                |p| i64::from(p.resource),
            );
            self.mines.push(Value::Array(alloc::vec![
                Value::Integer(index),
                Value::Integer(resource),
                Value::Array(guards()),
            ]));
        } else if BANKS.contains(&class) {
            // A visited one's guards as the view hints them to its team (ADV-BNK-006; E24 L5,
            // MCL-Q37 (a)): their creature, several's mark, and the first count of their word.
            let visited = object.visited || known.is_some();
            self.banks.push(Value::Array(alloc::vec![
                Value::Integer(index),
                Value::Integer(i64::from(visited)),
                Value::Array(guards()),
            ]));
        } else if SHRINES.contains(&class) {
            let spell = match known {
                Some(Known::Spell { spell: Some(s) }) => Some(*s),
                _ => None,
            };
            let learned = spell.is_some_and(|s| details.is_some_and(|d| d.spells.contains(&s)));
            self.shrines.push(row(&[
                index,
                kind_known,
                spell.map_or(-1, |s| i64::from(creatures.spell(s))),
                i64::from(learned),
            ]));
        } else if class == TREE {
            let price = match known {
                Some(Known::Price { price }) => Some(if price.iter().any(|a| a.resource == GEMS) {
                    2
                } else {
                    i64::from(price.iter().any(|a| a.resource == GOLD))
                }),
                _ => None,
            };
            let reference = ObjectRef {
                object_type: object.object_type,
                anchor: object.anchor,
            };
            let mark = own.map_or(-1, |o| i64::from(o.marks.contains(&reference)));
            self.trees
                .push(row(&[index, kind_known, price.unwrap_or(-1), mark]));
        } else if class == WITCH_HUT {
            let skill = match known {
                Some(Known::Skill { skill: Some(s) }) => Some(*s),
                _ => None,
            };
            let learned = skill
                .is_some_and(|s| details.is_some_and(|d| d.skills.iter().any(|k| k.skill == s)));
            self.witch_huts.push(row(&[
                index,
                kind_known,
                skill.map_or(-1, i64::from),
                i64::from(learned),
            ]));
        }
    }

    /// The lists inserted into `t`.
    fn insert(self, t: &mut Table) {
        for (key, list) in [
            ("mines", self.mines),
            ("banks", self.banks),
            ("shrines", self.shrines),
            ("trees", self.trees),
            ("witch_huts", self.witch_huts),
            ("quests", self.quests),
        ] {
            t.insert(key.into(), Value::Array(list));
        }
    }
}
