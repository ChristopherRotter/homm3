//! The town events' boxes at their owner's turn start (E24 M7 T6c3; `docs/epics/E24-design-m7.md`
//! §7.45 read, §7.46 recorded, §7.47 drawn): each fired event's message box
//! (`apply_timed_event` 0x4CD710), its buildings' boxes and its creatures' box
//! (`town_events_apply` 0x5BFEB0 with `town_event_buildings_message` 0x5C0220 and
//! `town_event_creatures_message` 0x5C0400), each an OK box (style 1) centred.
//!
//! - [`change_made`]: what the event's resources change, each the player's amount set to 0 when
//!   below, so a loss at most what was held (none when none was).
//! - [`message`]: the event's text (none: the empty one) and a picture per change not 0 in
//!   resource order, a loss's subtype its amount − 100 000; a box always, an empty one for an
//!   event with neither text nor change.
//! - [`buildings`]: the buildings built in id order, eight a box (the box at the eighth picture,
//!   the rest after the loop), each naming its own: GENRLTXT 587 with the town's name and the
//!   names joined by ", " and " and " before the last; the pictures the building's in the hall's
//!   DEF of the town's faction (types 22 to 30). A building's visits' boxes (the garrison hero's,
//!   then the visitor's) come before the box its picture goes into.
//! - [`creatures`]: per line with a count whose dwelling stands, the creature's portrait
//!   (type 21, the count in the subtype's high word): GENRLTXT 588 with the first's count, the
//!   first's name alone (singular for 1) and each later one's count and name, and the town's name.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_content::FactionId;
use h3_game::GameRuleset;
use h3_kernel::Rng;
use h3_map::model::{Body, RawMap};
use h3_towns::{TownEvent, TownFaction};
use h3_ui::text::{Args, Catalogue};

use super::fired::TownFired;
use super::growth::FACTION_KEYS;
use super::visit::{self, Visited};
use crate::engine::Creatures;
use crate::finds::{CREATURE, Told};
use crate::live::TownName;
use crate::status::town_key;

/// The string catalogue's keys of the boxes' texts (`clients/text/keys.toml`): the buildings'
/// (GENRLTXT 587) and the creatures' (GENRLTXT 588).
pub const KEYS: [&str; 2] = ["map.town.event.built", "map.town.event.creatures"];

/// The list's ", " and " and " (the quests' list's own keys, `crate::hover::contents::KEYS`)
/// and a later creature's count and name (`crate::finds::KEYS`'): held by those lists.
const LISTED: [&str; 3] = ["map.hint.comma", "map.hint.and", "map.find.count"];

/// The pictures a box of the buildings holds at most (`town_events_apply` 0x5BFEB0: the box shown
/// at the eighth).
pub const PER_BOX: usize = 8;

/// The picture type of a Castle's building (`message_box_picture`'s 22; the faction's adds).
pub const BUILDING: u32 = 22;

/// A loss's picture subtype is its amount less this (`apply_timed_event` 0x4CD710, as a find's).
const BELOW: i32 = 100_000;

/// The change an event's `asked` resources make to `held` (`apply_timed_event` 0x4CD710): each
/// amount added, the sum set to 0 when below, so a loss takes at most what was held.
#[must_use]
pub fn change_made(held: [i32; 7], asked: [i32; 7]) -> [i32; 7] {
    let mut change = [0; 7];
    for ((made, &have), &add) in change.iter_mut().zip(&held).zip(&asked) {
        *made = have.saturating_add(add).max(0) - have.max(0);
    }
    change
}

/// The message box of an event with `text` (empty: none) that made `change`: a picture per
/// resource whose change is not 0, in resource order (a loss's subtype its amount − 100 000);
/// a box always.
#[must_use]
pub fn message(text: &str, change: [i32; 7]) -> Told {
    let pictures = (0u32..)
        .zip(change)
        .filter(|&(_, amount)| amount != 0)
        .map(|(kind, amount)| {
            let subtype = if amount < 0 {
                amount.saturating_sub(BELOW)
            } else {
                amount
            };
            (kind, subtype)
        })
        .collect();
    Told {
        text: String::from(text),
        pictures,
    }
}

/// One box a turn start's town events show (E24 M7 T6c3b): its text and pictures, the resources
/// it adds as it opens, and whose box it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventBox {
    /// Its text and pictures.
    pub told: Told,
    /// The resources it adds as it opens (a message box's change made; none for the others).
    pub resources: [i32; 7],
    /// A building's visit's box (`town_visit_buildings` 0x5BD8E0's `message_box` 0x4F6570, its
    /// text at x 20 in the original's profile: [`visit::told`]); else the events' own
    /// (`message_box_pictures` 0x4F7690, the text centred at x 25).
    pub visit: bool,
    /// Whether it tells the experience its visit gives (E24 L11: an Academy of Battle Scholars'),
    /// whose level-ups open at its close.
    pub learns: bool,
}

impl EventBox {
    /// The events' own box `told` adding `resources`.
    #[must_use]
    pub const fn own(told: Told, resources: [i32; 7]) -> Self {
        Self {
            told,
            resources,
            visit: false,
            learns: false,
        }
    }

    /// The box of a building's `visit`.
    #[must_use]
    pub fn visit(visit: Visited, texts: &Catalogue) -> Self {
        Self {
            told: visit::told(visit, texts),
            resources: [0; 7],
            visit: true,
            learns: matches!(visit, Visited::Scholars(_)),
        }
    }
}

/// One box's buildings, `built` in id order with each one's visits' boxes before it: the boxes
/// of the buildings of a town of `faction` named `town` (a building's name `name`: the hall's,
/// `super::hall::name`), each box after the visits' boxes of its buildings.
#[must_use]
pub fn buildings(
    (town, faction): (&str, u8),
    built: &[(u8, Vec<EventBox>)],
    name: &dyn Fn(u8) -> String,
    texts: &Catalogue,
) -> Vec<EventBox> {
    let mut out = Vec::new();
    for chunk in built.chunks(PER_BOX) {
        for (_, visits) in chunk {
            out.extend(visits.iter().cloned());
        }
        let names: Vec<String> = chunk.iter().map(|&(b, _)| name(b)).collect();
        let args = Args::new()
            .text("town", town)
            .text("buildings", &listed(&names, texts));
        let told = Told {
            text: texts.text(KEYS[0], &args),
            pictures: chunk
                .iter()
                .map(|&(b, _)| (BUILDING + u32::from(faction), i32::from(b)))
                .collect(),
        };
        out.push(EventBox::own(told, [0; 7]));
    }
    out
}

/// The creatures' box of a town named `town` given `added` (each creature's original number and
/// count, by line; `name` a creature's name for a count, singular for 1): none when none.
#[must_use]
pub fn creatures(
    town: &str,
    added: &[(u16, u16)],
    name: &dyn Fn(u16, u16) -> String,
    texts: &Catalogue,
) -> Option<Told> {
    let &(first, count) = added.first()?;
    let mut names = Vec::with_capacity(added.len());
    names.push(name(first, count));
    for &(creature, count) in added.iter().skip(1) {
        let args = Args::new()
            .number("amount", i64::from(count))
            .text("name", &name(creature, count));
        names.push(texts.text(LISTED[2], &args));
    }
    let args = Args::new()
        .number("amount", i64::from(count))
        .text("creatures", &listed(&names, texts))
        .text("town", town);
    Some(Told {
        text: texts.text(KEYS[1], &args),
        pictures: added
            .iter()
            .map(|&(creature, count)| (CREATURE, i32::from(creature) | i32::from(count) << 16))
            .collect(),
    })
}

/// The boxes of the town event `fired` as play's record tells it (E24 M7 T6c4, design-m7 §7.49:
/// [`super::fired`]), laid out as [`EventTowns::fire`] lays out a recording's: its message box
/// with the change it made, its buildings' boxes (each after the boxes its heroes took from its
/// buildings) and its creatures' box, the town's name the catalogue's for a listed record.
#[must_use]
pub fn of_fired(fired: &TownFired, texts: &Catalogue) -> Vec<EventBox> {
    let name = match &fired.name {
        TownName::Record(record) => texts.text(&town_key(*record), &Args::new()),
        TownName::Own(own) => own.clone(),
    };
    let mut out = vec![EventBox::own(
        message(&fired.text, fired.change),
        fired.change,
    )];
    let shown = |visits: &[Visited]| visits.iter().map(|v| EventBox::visit(*v, texts)).collect();
    let built: Vec<(u8, Vec<EventBox>)> = (fired.built.iter())
        .map(|(b, visits)| (*b, shown(visits)))
        .collect();
    let hall = |b: u8| super::hall::name(fired.faction, b, texts);
    out.extend(buildings((&name, fired.faction), &built, &hall, texts));
    let named = |creature: u16, count: u16| named(creature, count, texts);
    let told = creatures(&name, &fired.added, &named, texts);
    out.extend(told.map(|told| EventBox::own(told, [0; 7])));
    out
}

/// A creature's name for `count` of them (the original's number `creature`): its singular for 1.
fn named(creature: u16, count: u16, texts: &Catalogue) -> String {
    let args = Args::new().count(if count == 1 { 1 } else { 2 });
    texts.text(&format!("creature.{creature}"), &args)
}

/// A town of the map with events (the engine's build of it: the static facts from the engine's
/// ruleset, E24 M7's decision): its map object, its place among the map's towns (`TownId`), its
/// faction's original code, whether it has a boat spot (E24 M7 T8b), the engine's town (its
/// ever-built set, which its events change) and its events (the map's, each with the engine's).
#[derive(Debug, Clone)]
struct EventTown {
    object: usize,
    order: usize,
    faction: u8,
    water: bool,
    engine: h3_towns::Town,
    events: Vec<(h3_map::model::TimedEvent, TownEvent)>,
}

/// The towns of a map whose towns have events, as the engine builds them (E24 M7 T6c3, design-m7
/// §7.47, *provisional*): what each fired event shows at its owner's start. Since E24 M7 T8b each
/// town's boat spot as the engine's game fixes it (`town_boat_spot` 0x5C0C90: an event's
/// Shipyard built only where there is one, `town_events_apply` 0x5BFEB0). The Grail's building
/// is never forbidden here, which changes no box: events ignore the forbidden set (the
/// original's 0x5F2160 writes only +0x160, TWN-EVT-003). A standard set's level-2 dwelling is
/// drawn with a seed of 0, not the recorded game's roll (`standard_dwelling_2_roll` 0x5C0C5B):
/// the situations' towns' sets are chosen ones, so no recording depends on it.
#[derive(Debug, Clone, Default)]
pub struct EventTowns {
    towns: Vec<EventTown>,
}

/// Who sees a turn start's boxes and when: the colour, its date's day (from 1), its towns' owner
/// by map object, the town's name by its place among the map's towns, a building's visits' boxes
/// by the town's object and those one hero takes from it ([`visit::of_building`]: the garrison
/// hero's, then the visitor's; `town_build_effects` with the visit).
#[allow(missing_debug_implementations)] // its closures
pub struct Start<'f> {
    /// The player's colour.
    pub colour: u8,
    /// Its date's day, from 1.
    pub day: u32,
    /// A map object's owner's colour.
    pub owner: &'f dyn Fn(usize) -> Option<u8>,
    /// A town's name by its place among the map's towns.
    pub name: &'f dyn Fn(usize) -> String,
    /// The boxes the town's heroes take from a building just built (E24 M7 T6c3b), by its town's
    /// object and those one hero takes from it ([`visit::of_building`]): each hero's in turn, the
    /// garrison hero's first.
    pub visits: &'f dyn Fn(usize, &[Visited]) -> Vec<Visited>,
}

impl EventTowns {
    /// The towns of `raw` with events as the engine imports and builds them under `rules` (a
    /// random town's faction its drawn one, `drawn` by its object's index; none: left out); none
    /// when the map does not import.
    pub fn of(raw: &RawMap, rules: &GameRuleset, drawn: &dyn Fn(usize) -> Option<u8>) -> Self {
        let objects: Vec<(usize, &h3_map::model::TownBody)> = (raw.objects.iter().enumerate())
            .filter_map(|(k, o)| match &o.body {
                Body::Town(town) => Some((k, &**town)),
                _ => None,
            })
            .collect();
        if objects.iter().all(|(_, town)| town.events.is_empty()) {
            return Self::default();
        }
        let towns = h3_map::import(raw, rules)
            .ok()
            .map(|setup| {
                let spots = boat_spots(&setup, rules);
                (objects.into_iter().zip(&setup.towns).enumerate())
                    .filter_map(|(order, ((object, body), town))| {
                        let water = spots.get(order).copied().unwrap_or(false);
                        EventTown::of((object, order, water), (body, town), rules, drawn)
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self { towns }
    }

    /// The boxes `start`'s human sees after the map's timed events (`town_timed_events`
    /// 0x4CDA10, the module's documentation): for each town it owns in the map's order, each of
    /// its events due that day for the colour and humans, in order, its message box with the
    /// change it made to `held` (which it changes), its buildings' boxes (each after its visits'
    /// boxes) and its creatures' box, each with the resources it adds as it opens; the towns'
    /// buildings built.
    pub fn fire(
        &mut self,
        rules: &GameRuleset,
        numbers: &Creatures,
        start: &Start<'_>,
        held: &mut [i32; 7],
        texts: &Catalogue,
    ) -> Vec<EventBox> {
        let part = rules.towns();
        let mut out = Vec::new();
        let owned = (self.towns.iter_mut())
            .filter(|town| (start.owner)(town.object) == Some(start.colour))
            .filter_map(|town| {
                part.town(town.engine.faction())
                    .map(|record| (record, town))
            });
        for (record, town) in owned {
            let name = (start.name)(town.order);
            let due: Vec<&(h3_map::model::TimedEvent, TownEvent)> = (town.events.iter())
                .filter(|(event, _)| fires(event, start.colour, start.day))
                .collect();
            // Each event's buildings as the turn start found the town (the engine's `firing`).
            let sets: Vec<_> = (due.iter())
                .map(|(_, event)| h3_towns::event_buildings(&town.engine, part, event, town.water))
                .collect();
            for ((event, engine), set) in due.into_iter().zip(sets) {
                let change = change_made(*held, event.resources);
                for (have, made) in held.iter_mut().zip(change) {
                    *have = have.saturating_add(made);
                }
                let text = h3_ui::text::decode_1252(event.message.as_bytes());
                out.push(EventBox::own(message(&text, change), change));
                let mut built = Vec::new();
                for id in set.iter() {
                    if town.engine.built().contains(id) {
                        continue;
                    }
                    let engine = &town.engine;
                    let after = h3_towns::built_with(engine, part, id).unwrap_or(engine.built());
                    town.engine = h3_towns::Town::new(engine.faction(), after, engine.forbidden());
                    let original = (record.building(id))
                        .and_then(|b| (b.original_id).map(|o| (o, visit::of_building(&b.roles))));
                    built.extend(original.map(|(o, one)| {
                        let taken = (start.visits)(town.object, &one);
                        (
                            o,
                            (taken.into_iter())
                                .map(|v| EventBox::visit(v, texts))
                                .collect(),
                        )
                    }));
                }
                let hall = |b: u8| super::hall::name(town.faction, b, texts);
                out.extend(buildings((&name, town.faction), &built, &hall, texts));
                let added = added((&town.engine, record), (rules, numbers), &engine.creatures);
                let named = |creature: u16, count: u16| named(creature, count, texts);
                if let Some(told) = creatures(&name, &added, &named, texts) {
                    out.push(EventBox::own(told, [0; 7]));
                }
            }
        }
        out
    }
}

impl EventTown {
    /// The map's town `object` (its place `order` among the towns, with a boat spot or not:
    /// `water`) of `body`, imported as `town`, built by the engine under `rules` (the draws, the
    /// garrison's and a standard set's level-2 dwelling's, none of the events' facts: any seed);
    /// none without events or a faction of the original's.
    fn of(
        (object, order, water): (usize, usize, bool),
        (body, town): (&h3_map::model::TownBody, &h3_towns::TownSetup),
        rules: &GameRuleset,
        drawn: &dyn Fn(usize) -> Option<u8>,
    ) -> Option<Self> {
        if body.events.is_empty() {
            return None;
        }
        let faction = match town.faction {
            TownFaction::Fixed(faction) => faction,
            TownFaction::Random { .. } => faction_id(rules, drawn(object)?)?,
        };
        let sides = (body.owner != NEUTRAL, false);
        let (part, core) = (rules.towns(), rules.core());
        let built = h3_towns::town_setup(town, faction, sides, part, core, &mut Rng::from_seed(0));
        built.ok().map(|built| Self {
            object,
            order,
            faction: faction_code(rules, faction),
            water,
            engine: built.town,
            events: (body.events.iter())
                .map(|e| e.event.clone())
                .zip(built.town_static.events)
                .collect(),
        })
    }
}

/// A neutral town's owner byte in the map.
const NEUTRAL: u8 = 0xFF;

/// Whether each town of `setup`, by its place among the map's towns (`TownId`), has a boat spot
/// as the engine's game built under `rules` fixes it (E24 M7 T8b, TWN-SET-011: the static map's
/// `fix_boat_tiles`, the original's `town_boat_spot` 0x5C0C90 at the start: the tile two rows
/// below the entrance and a column left, else right, on its level, water, not blocked and with no
/// object); none when the game does not build (every town then without one).
fn boat_spots(setup: &h3_game::GameSetup, rules: &GameRuleset) -> Vec<bool> {
    h3_game::GameState::new(rules, setup, 0)
        .map(|state| {
            let map = state.adventure().map();
            (map.towns().iter())
                .map(|&object| {
                    map.town_id(object)
                        .and_then(|town| map.town_boat_spot(town))
                })
                .map(|spot| spot.is_some())
                .collect()
        })
        .unwrap_or_default()
}

/// Whether the map's timed `event` fires for `colour`'s human on `day` (from 1; the map's first
/// day from 0, the map's timed events' test, `crate::timeline`'s adapter's).
fn fires(event: &h3_map::model::TimedEvent, colour: u8, day: u32) -> bool {
    let first = u32::from(event.first_day) + 1;
    let interval = u32::from(event.interval);
    // An interval of 0 makes only the first day a multiple (`is_multiple_of(0)` is `== 0`).
    let due = day >= first && (day - first).is_multiple_of(interval);
    due && event.human && event.players >> (colour % 8) & 1 == 1
}

/// The creatures an event's `counts` (by line, from 1; E09 T91d2b) add to `town` of `record` (its
/// buildings as the event's built them): per line with a count whose dwelling stands, the
/// creature of the line's highest step whose dwelling stands (`h3_towns::event_creatures`'s
/// choice, read at the part's indexes), each with the line's count, by the original's numbers.
fn added(
    (town, record): (&h3_towns::Town, &h3_towns::TownRecord),
    (rules, creatures): (&GameRuleset, &Creatures),
    counts: &[u16],
) -> Vec<(u16, u16)> {
    let part = rules.towns();
    let empty = h3_towns::Town::new(town.faction(), town.built(), town.forbidden());
    let after = h3_towns::event_creatures(&empty, part, counts);
    (1..=u8::MAX)
        .zip(counts)
        .filter_map(|(line, &count)| {
            let count = Some(count).filter(|&c| c > 0)?;
            let index = (0..part.steps())
                .rev()
                .filter_map(|step| part.index_of(line, step))
                .find(|&index| after.available(index) > 0)?;
            let creature = part.index_creature(record, index);
            creature.map(|c| (creatures.number(c.raw()), count))
        })
        .collect()
}

/// The faction of the original's town `code` in `rules`.
fn faction_id(rules: &GameRuleset, code: u8) -> Option<FactionId> {
    let key = FACTION_KEYS.get(usize::from(code))?;
    rules.core().faction_by_key(key)
}

/// The original's town code of `faction` in `rules` (a faction the import gave or the original
/// drew: one of the original's; 0 for another).
fn faction_code(rules: &GameRuleset, faction: FactionId) -> u8 {
    (0u8..)
        .zip(FACTION_KEYS)
        .find(|(_, key)| rules.core().faction_by_key(key) == Some(faction))
        .map_or(0, |(code, _)| code)
}

/// `items` joined by ", ", " and " before the last (`town_event_buildings_message` 0x5C0220,
/// `town_event_creatures_message` 0x5C0400); one alone as it is.
fn listed(items: &[String], texts: &Catalogue) -> String {
    let (comma, and) = (
        texts.text(LISTED[0], &Args::new()),
        texts.text(LISTED[1], &Args::new()),
    );
    let mut out = String::new();
    for (k, item) in items.iter().enumerate() {
        if k > 0 {
            out.push_str(if k + 1 == items.len() { &and } else { &comma });
        }
        out.push_str(item);
    }
    out
}

#[cfg(test)]
mod tests;
