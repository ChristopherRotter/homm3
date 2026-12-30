//! What a record's frames tell of the map besides the viewer's walks and the others' steps (E24 M8
//! T9, the review's R3-1 to R3-8, *provisional*; design-m8 §8.51): each told fact as the
//! timeline's [`Sighted`], for [`super::played()`] to put where the turn has it. The original's
//! machines hold the whole game and draw it: nothing says how a fact told alone shows there, so
//! each shows plainly at its place (the next draw), without a sound or a dissolve.
//!
//! - **An owner**: a town taken (`TownCaptured`, the only event of an undefended one's), an object
//!   freed by its owner's defeat (`ObjectFreed`), one flagged outside every walk.
//! - **A monster's word** (`MonsterChanged`: the weekly growth, a battle's survivors).
//! - **An object added in play** (`MonsterAdded`, a creature month's; `Dug`'s Hole): no picture is
//!   told, so it takes the game's template of its creature, or of a Hole on its tile's terrain
//!   ([`added_template`]).
//! - **A town's picture** (`TownChanged`: a Fort or a Capitol built, or lost).
//! - **A hero** another player hires or frees (`HeroHired`, `PrisonerFreed`), one that jumps
//!   (`HeroTeleported`), comes out of a garrison or goes into one; one off the map outside a walk;
//!   one that turns where it stands, toward what it visits from beside (`HeroTurned`, E24 M8 T10).
//! - **An empty boat** summoned, made or sunk.
//! - **The fog**: a reveal's tiles explored and hidden again, with what was seen on the hidden ones
//!   ([`lost`]).

use alloc::vec::Vec;

use h3_adventure::{ObjectKind, ObjectTypeId};
use h3_game::GameRuleset;
use h3_map::model::Pos;
use h3_map::writer::ObjectTemplate;
use h3_protocol::wire::game::{
    AdventureEvent, Boat as WireBoat, GameEvent, GameObservation, LostView, Object, Pos as WirePos,
    Town,
};

use super::played::{live_boat, tile};
use super::{Creatures, HOLE, MONSTER, dwellings, town_drawn};
use crate::art::told::ToldArt;
use crate::art::{MapArt, TemplateArt};
use crate::hover::SEVERAL;
use crate::live::Drawn;
use crate::tables::TownArt;
use crate::timeline::{Added, SeenHero, Sighted};

/// The rules and the creatures' numbers, the game's templates and the towns' pictures the told
/// objects are drawn by.
#[derive(Clone, Copy)]
pub(crate) struct Drawing<'a> {
    pub(crate) rules: &'a GameRuleset,
    pub(crate) creatures: &'a Creatures,
    pub(crate) templates: &'a [ObjectTemplate],
    pub(crate) towns: Option<&'a TownArt>,
}

/// An object added in play to a record drawn on its map's file (E24 L12, `MCL-STUB-70` lifted): what the
/// mouse-over records of it, its index after the file's, its type and anchor as the events name it,
/// and the game's template it is drawn with.
#[derive(Debug, Clone, PartialEq)]
pub struct Grown {
    /// What the mouse-over records of it.
    pub added: Added,
    /// Its type.
    pub object_type: u16,
    /// Its anchor.
    pub anchor: WirePos,
    /// Its template.
    pub template: TemplateArt,
}

/// The objects a record's view is drawn with, which one added in play joins: play's told ones, or its
/// map's file's (`art`) with those `grown` on it since.
pub(super) enum Growing<'a> {
    Told(&'a mut ToldArt),
    File {
        art: &'a MapArt,
        grown: &'a mut Vec<Grown>,
    },
}

impl Growing<'_> {
    /// The object of a type on an anchor by its index: a told one, or one grown on the file (the last
    /// first: found before one beaten there), else the file's by `find`.
    fn find(&self, (object_type, anchor): (u16, WirePos), find: Find<'_>) -> Option<usize> {
        match self {
            Self::Told(told) => told.find_at((object_type, anchor), &[]),
            Self::File { grown, .. } => (grown.iter().rev())
                .find(|g| (g.object_type, g.anchor) == (object_type, anchor))
                .map(|g| g.added.object)
                .or_else(|| find(object_type, anchor)),
        }
    }

    /// The view's object of a type on an anchor, as the event that adds it names it, added ([`add`]);
    /// none where the view shows none or the game has no template for it.
    fn add_named(
        &mut self,
        named: (u16, WirePos),
        observation: &GameObservation,
        by: Drawing<'_>,
    ) -> Option<Added> {
        let mut objects = observation.adventure.objects.iter();
        let object = objects.find(|o| (o.object_type, o.anchor) == named);
        object.and_then(|object| match self {
            Self::Told(told) => add(told, object, by),
            Self::File { art, grown } => grow((art, grown), object, by),
        })
    }
}

/// The view's object `object`, added in play, grown on a map's file's `art` after those `grown` on it;
/// none where the game has no template for it.
fn grow(
    (art, grown): (&MapArt, &mut Vec<Grown>),
    object: &Object,
    by: Drawing<'_>,
) -> Option<Added> {
    let at = tile(object.anchor.x, object.anchor.y, object.anchor.level)?;
    let template = added_template(object, terrain(art, at), by)?;
    let added = Added {
        object: art.objects.len().saturating_add(grown.len()),
        at,
        class: template.class,
        subclass: template.subclass,
    };
    grown.push(Grown {
        added,
        object_type: object.object_type,
        anchor: object.anchor,
        template,
    });
    Some(added)
}

/// Whether the view's object is one of the map's file's.
pub(super) type Held<'a> = &'a dyn Fn(&Object) -> bool;

/// The objects of `objects` (a reveal's) neither the file's (`held`) nor `grown` on it yet, grown
/// ([`grow`]): one added in play that the view shows only now; what the mouse-over records of each, a
/// monster's word too.
pub(super) fn grow_missing(
    (art, grown): (&MapArt, &mut Vec<Grown>),
    objects: &[Object],
    held: Held<'_>,
    by: Drawing<'_>,
) -> Sighted {
    let mut told = Sighted::default();
    for object in objects {
        let named = (object.object_type, object.anchor);
        if !held(object) && !grown.iter().any(|g| (g.object_type, g.anchor) == named) {
            let added = grow((art, grown), object, by);
            let words = added.zip(object.monster.as_ref());
            (told.words).extend(words.map(|(added, m)| (added.object, word(m.count_word))));
            told.added.extend(added);
        }
    }
    told
}

/// The terrain of the tile `at` of `art`.
fn terrain(art: &MapArt, at: Pos) -> u8 {
    art.tile(i32::from(at.x), i32::from(at.y), at.z)
        .map_or(0, |t| t.terrain.code)
}

/// The game's template the object `object`, added in play, is drawn with (E24 M8 T9, R3-7): its
/// creature's monster (the last of class 54, as a random monster's), a Hole's of the terrain
/// `terrain` its tile has; none for any other object.
fn added_template(object: &Object, terrain: u8, by: Drawing<'_>) -> Option<TemplateArt> {
    let last = |class: u32, test: &dyn Fn(&ObjectTemplate) -> bool| {
        by.templates
            .iter()
            .rev()
            .find(|t| t.class == class && test(t))
    };
    let kind = by
        .rules
        .adventure()
        .object_type(ObjectTypeId::from_raw(object.object_type))
        .map(|t| &t.kind);
    let template = match (object.monster, kind) {
        (Some(monster), _) => {
            let creature = u32::from(by.creatures.number(monster.creature));
            last(MONSTER, &|t| t.subclass == creature)
        }
        (None, Some(ObjectKind::Hole)) => last(HOLE, &|t| t.terrains >> terrain & 1 == 1),
        _ => None,
    }?;
    Some(art_of(template))
}

/// The random dwellings among `told`'s objects from index `from` on given the game's template of the
/// dwelling each became (E24 M6 T9, design-m6 §6.59; `random_dwellings_resolve` 0x502B60: the last
/// of its class and subclass, 0x505F20), by the type the view tells: its cells and its one
/// entrance with its picture. One whose type the original has none of keeps the map's.
pub(super) fn resolve_dwellings(told: &mut ToldArt, from: usize, by: Drawing<'_>) {
    told.resolve(from, &|object_type, template| {
        let random = dwellings::RANDOM_DWELLING..=dwellings::RANDOM_FACTION_DWELLING;
        let last = |became: (u32, u32)| {
            let mut templates = by.templates.iter().rev();
            templates.find(|t| (t.class, t.subclass) == became)
        };
        (by.rules.adventure())
            .object_type(ObjectTypeId::from_raw(object_type))
            .filter(|_| random.contains(&template.class))
            .and_then(|kind| dwellings::class_of(kind.key.as_str()))
            .and_then(last)
            .map(art_of)
    });
}

/// A game's template as the art holds one.
fn art_of(template: &ObjectTemplate) -> TemplateArt {
    TemplateArt {
        def: template.def.clone(),
        passable: template.passable,
        visitable: template.visitable,
        class: template.class,
        subclass: template.subclass,
        priority: template.priority,
    }
}

/// The object `object` added in play to `told`, with what the mouse-over records of it; none where
/// the game has no template for it.
pub(super) fn add(told: &mut ToldArt, object: &Object, by: Drawing<'_>) -> Option<Added> {
    let at = tile(object.anchor.x, object.anchor.y, object.anchor.level)?;
    let template = added_template(object, terrain(&told.art, at), by)?;
    Some(told.add(object.object_type, at, &template))
}

/// The objects of `objects` (the view's) not among `told`'s added to it, as [`add`] draws them; what
/// the mouse-over records of each.
pub(super) fn add_missing(told: &mut ToldArt, objects: &[Object], by: Drawing<'_>) -> Vec<Added> {
    let mut added = Vec::new();
    for object in objects {
        if told.find(object, &[]).is_none() {
            added.extend(add(told, object, by));
        }
    }
    added
}

/// The map's object of a type on an anchor, by its index.
pub(super) type Find<'a> = &'a dyn Fn(u16, WirePos) -> Option<usize>;
/// A player's colour.
pub(super) type Colour<'a> = &'a dyn Fn(u8) -> Option<u8>;

/// What a reveal tells of the towns `towns`, the ones a tile of which the viewer explored first
/// (E24 M8 T9): each one's picture by its view, its object maybe seen before on the fringe (told
/// then without its town's view), added to `out`; the objects by `find`.
pub(super) fn towns_shown(
    towns: &[Town],
    observation: &GameObservation,
    find: Find<'_>,
    by: Drawing<'_>,
    out: &mut Sighted,
) {
    let objects = &observation.adventure.objects;
    for (view, art) in by
        .towns
        .iter()
        .flat_map(|art| towns.iter().map(move |t| (t, *art)))
    {
        let object = objects.iter().find(|o| o.town == Some(view.town));
        let object = object.and_then(|o| find(o.object_type, o.anchor));
        let shown = object.zip(town_drawn(view, art));
        out.pictures.extend(shown.map(|(object, (def, subclass))| {
            let drawn = Drawn {
                def: def.into(),
                own: None,
                class: super::TOWN_CLASS,
                subclass,
            };
            (object, drawn)
        }));
    }
}

/// What `event`, folded into `observation`, tells of the map's objects, added to `out`: `growing` the
/// objects it is drawn with, which an object added in play joins (a map's file's named by `find`, by
/// type and anchor), the players' colours by `colour`.
pub(super) fn object_told(
    event: &GameEvent,
    observation: &GameObservation,
    mut growing: Growing<'_>,
    (find, colour): (Find<'_>, Colour<'_>),
    by: Drawing<'_>,
    out: &mut Sighted,
) {
    let index = |object_type: u16, anchor: WirePos| growing.find((object_type, anchor), find);
    let town = |town: u16| {
        let objects = observation.adventure.objects.iter();
        let object = objects.into_iter().find(|o| o.town == Some(town));
        object.and_then(|o| index(o.object_type, o.anchor))
    };
    let event = match event {
        GameEvent::Adventure { event } => event,
        // A town's picture by its fort and Capitol, the last told one kept (`Loop::sight`).
        GameEvent::TownChanged { town: id, .. } => {
            let view = observation.towns.iter().find(|t| t.town == *id);
            let view = view.map(core::slice::from_ref).unwrap_or_default();
            towns_shown(view, observation, &index, by, out);
            return;
        }
        _ => return,
    };
    match *event {
        AdventureEvent::TownCaptured {
            town: id, owner, ..
        } => out.owners.extend(town(id).map(|o| (o, colour(owner)))),
        AdventureEvent::ObjectFreed {
            object_type,
            anchor,
        } => {
            let object = index(object_type, anchor);
            out.owners.extend(object.map(|o| (o, None)));
        }
        AdventureEvent::ObjectFlagged {
            object_type,
            anchor,
            owner,
        } => {
            let object = index(object_type, anchor);
            out.owners.extend(object.map(|o| (o, colour(owner))));
        }
        AdventureEvent::ObjectRemoved {
            object_type,
            anchor,
        } => out.gone.extend(index(object_type, anchor)),
        // A mine's or a bank's guards beaten or left (E24 L1, `MCL-STUB-25` lifted), as the start's
        // facts write them.
        AdventureEvent::GuardsChanged {
            object_type,
            anchor,
            creature,
            count_word,
        } => {
            let object = index(object_type, anchor);
            let guards = count_word.map(|count| {
                let creature = creature.map_or(SEVERAL, |c| u32::from(by.creatures.number(c)));
                (creature, word(count))
            });
            out.guards.extend(object.map(|o| (o, guards)));
        }
        AdventureEvent::MonsterChanged {
            object_type,
            anchor,
            count_word,
        } => {
            let object = index(object_type, anchor);
            out.words.extend(object.map(|o| (o, word(count_word))));
        }
        AdventureEvent::MonsterAdded {
            object_type,
            anchor,
            count_word,
            ..
        } => {
            let added = growing.add_named((object_type, anchor), observation, by);
            out.words
                .extend(added.map(|added| (added.object, word(count_word))));
            out.added.extend(added);
        }
        AdventureEvent::Dug {
            hole: Some(object_type),
            at,
            ..
        } => {
            let added = growing.add_named((object_type, at), observation, by);
            out.added.extend(added);
        }
        AdventureEvent::BoatSummoned {
            boat,
            from,
            to,
            facing,
        } => {
            let from = from.and_then(|p| tile(p.x, p.y, p.level));
            out.sunk.extend(from);
            out.boats.extend(to.and_then(|tile| {
                live_boat(&WireBoat {
                    tile,
                    kind: boat,
                    facing,
                })
            }));
        }
        AdventureEvent::BoatCreated { tile: at, .. } => {
            let boats = &observation.adventure.boats;
            let boat = boats.iter().find(|b| b.tile == at);
            out.boats.extend(boat.and_then(live_boat));
        }
        AdventureEvent::BoatScuttled { tile: at, .. } => {
            out.sunk.extend(tile(at.x, at.y, at.level));
        }
        _ => {}
    }
}

/// A monster's word as the mouse-over reads it: the first count of its size word.
pub(crate) fn word(count_word: u8) -> u32 {
    u32::try_from(super::hover::first_count(count_word)).unwrap_or(u32::MAX)
}

/// The hero `event` puts on the map not by a step (the module's documentation), by its record id:
/// one hired, freed, jumped or come out of a garrison, and one that turns where it stands (E24 M8
/// T10: its look told again with its new facing); none for any other event.
pub(super) const fn arrival(event: &GameEvent) -> Option<u16> {
    match event {
        GameEvent::HeroHired { hero, .. } | GameEvent::PrisonerFreed { hero, .. } => Some(*hero),
        GameEvent::Adventure {
            event:
                AdventureEvent::HeroTeleported {
                    hero, to: Some(_), ..
                }
                | AdventureEvent::GarrisonLeft { hero, .. }
                | AdventureEvent::HeroTurned { hero, .. },
        } => Some(*hero),
        _ => None,
    }
}

/// What the viewer no longer sees (a Cover of Darkness's hide), as the running map takes it: its
/// heroes by their types (`type_of`) and its empty boats. The tiles are the reveal's; the objects
/// under them stand on under the shroud, the reveal that shows them again telling those taken
/// meanwhile (`super::sighted_told`).
pub(super) fn lost(lost: &LostView, type_of: &dyn Fn(u16) -> Option<u8>, out: &mut Sighted) {
    out.lost
        .extend(lost.heroes.iter().filter_map(|&h| type_of(h)));
    let boats = lost.boats.iter();
    out.sunk
        .extend(boats.filter_map(|p| tile(p.x, p.y, p.level)));
}

/// The looks `came` of heroes come into sight, each in place of an earlier one of its hero in
/// `looks`, else after them. One the start shows too (E24 L6's review, R-l6-2): the timeline may have
/// taken it off the map since, and another player may have hired it.
pub(super) fn look(looks: &mut Vec<(u16, SeenHero)>, came: &[(u16, SeenHero)]) {
    for &(id, seen) in came {
        match looks.iter_mut().find(|(held, _)| *held == id) {
            Some(held) => held.1 = seen,
            None => looks.push((id, seen)),
        }
    }
}
