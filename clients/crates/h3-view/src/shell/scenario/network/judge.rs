//! What an ask does to the setup, as the server judges it (E24 M8 T7e, *provisional*;
//! `docs/epics/E24-design-m8.md` §8.52): `h3_protocol::setup`'s rules for the requests this screen
//! makes, over its plain values, so that a press shows before the server answered. What the server
//! would refuse changes nothing here either. `h3-client`'s tests hold the two against each other
//! (`network/setup/tests/late.rs`).

use alloc::string::String;

use super::super::advanced::town_shown;
use super::super::{Entry, Heroes, Seat};
use super::{Ask, Change, Record, Setup};

/// `ask` done to `setup`, or nothing where the server refuses it. The host's list as sent: its
/// files `sent`, their maps among `entries`; the selected map's `heroes` as told (a guest's; the
/// host's are its entry's own).
pub(super) fn done(
    ask: &Ask,
    setup: &mut Setup,
    (sent, entries): (&[String], &[Entry]),
    heroes: &Heroes,
) {
    let listed = |place: u32| {
        let file = usize::try_from(place).ok().and_then(|k| sent.get(k))?;
        entries.iter().find(|e| e.file == *file)
    };
    let map = setup.selection.and_then(listed);
    let host = setup.hosts();
    match ask {
        Ask::Set(colour, change) => {
            let hosted = map.filter(|_| host).map(|map| &map.heroes);
            if let Some(seat) = map.and_then(|map| map.seats.get(usize::from(*colour))) {
                set(setup, (*colour, *seat), *change, hosted.unwrap_or(heroes));
            }
        }
        _ if !host => {}
        Ask::List(_) => {
            setup.listed = true;
            setup.view.top = 0;
            select(setup, None, None);
        }
        Ask::Select(place, _) => select(setup, *place, place.and_then(listed)),
        Ask::Colours(colours) => give(setup, colours, map),
        Ask::View(view) => setup.view = *view,
        Ask::Panel(panel) => setup.panel = *panel,
        Ask::Options(difficulty, duration) => {
            setup.difficulty = *difficulty;
            setup.duration = *duration;
        }
        Ask::Begin(_) => setup.beginning = true,
        Ask::Say(_) | Ask::Ping => {}
    }
}

/// `record`'s town and hero Random.
const fn unpicked(record: &mut Record) {
    record.town = None;
    record.hero = None;
}

/// Colour `colour` `record`'s: another than before, its town and hero Random.
fn take(record: &mut Record, colour: Option<u8>) {
    if record.colour != colour {
        record.colour = colour;
        unpicked(record);
    }
}

/// The map at `place` of the list selected (`map`), or none: every town and hero Random, and each
/// colour a human may play there to the next held slot (`Setup::select`, `Setup::seat`).
fn select(setup: &mut Setup, place: Option<u32>, map: Option<&Entry>) {
    setup.selection = place;
    let slots = setup.slots.iter_mut().flatten().map(|s| &mut s.record);
    slots.chain(&mut setup.computers).for_each(unpicked);
    let mut humans = (0u8..8).filter(|&c| human(map, c));
    for slot in setup.slots.iter_mut().flatten() {
        take(&mut slot.record, humans.next());
    }
}

/// Whether a human may play colour `colour` on `map`.
fn human(map: Option<&Entry>, colour: u8) -> bool {
    map.and_then(|map| map.seats.get(usize::from(colour)))
        .is_some_and(|seat| seat.human)
}

/// The colours the host gives (`Setup::colours`): all, or none of them when one is no human's
/// there, twice given or an empty slot's.
fn give(setup: &mut Setup, colours: &[Option<u8>; 8], map: Option<&Entry>) {
    let right = |(k, slot): (usize, &Option<_>)| {
        colours[k]
            .is_none_or(|c| slot.is_some() && human(map, c) && !colours[..k].contains(&Some(c)))
    };
    if setup.slots.iter().enumerate().all(right) {
        for (slot, &colour) in setup.slots.iter_mut().zip(colours) {
            slot.iter_mut().for_each(|s| take(&mut s.record, colour));
        }
    }
}

/// `change` made to the record of a colour of seat `seat` (`Setup::set`): a slot's own by its
/// player, a colour no slot holds by the host, any handicap by the host.
fn set(setup: &mut Setup, (colour, seat): (u8, Seat), change: Change, heroes: &Heroes) {
    let holder = setup.colours().iter().position(|c| *c == Some(colour));
    let own = holder == Some(usize::from(setup.you));
    let host = setup.hosts();
    let mut record = *record_mut(setup, holder, colour);
    let mut others = setup.slots.iter().flatten().map(|slot| slot.record);
    let mut taken = |hero| others.any(|r| r.colour != Some(colour) && r.hero == Some(hero));
    let fits = match change {
        Change::Handicap(handicap) => {
            record.handicap = handicap;
            host
        }
        Change::Town(town) => {
            unpicked(&mut record);
            record.town = town;
            town.is_none_or(|t| (seat.factions & 0x1FF) >> t & 1 == 1)
        }
        Change::Hero(hero) => {
            record.hero = hero;
            let town = town_shown(seat, record.town).map(usize::from);
            let offer = town.and_then(|t| heroes.offers[usize::from(colour & 7)].get(t));
            let offered = |h| offer.is_some_and(|offer| offer.contains(&h));
            hero.is_none_or(|h| holder.is_some() && offered(h) && !taken(h))
        }
        Change::Bonus(bonus) => {
            record.bonus = bonus;
            true
        }
    };
    let allowed = own || matches!(change, Change::Handicap(_)) || (host && holder.is_none());
    if allowed && seat.plays() && fits {
        *record_mut(setup, holder, colour) = record;
    }
}

/// The record of `colour`: its `holder`'s slot's, else the computer's.
fn record_mut(setup: &mut Setup, holder: Option<usize>, colour: u8) -> &mut Record {
    match holder.and_then(|at| setup.slots[at].as_mut()) {
        Some(slot) => &mut slot.record,
        None => &mut setup.computers[usize::from(colour & 7)],
    }
}
