//! The scenario screen's rows and the wire's (E24 M8 T7b3, `docs/epics/E24-design-m8.md` §8.45,
//! *provisional*): `h3_view::shell::scenario`'s entry, heroes and records as a game in setup's
//! summary, heroes and records (`h3_protocol::wire::setup`), and back. `h3-view` stays pure and
//! knows no protocol type, so whoever hosts its screens on a connection translates here.
//!
//! - **To the wire** a text is cut to the wire's bound, as much of it as fits whole characters:
//!   the server compares the host's summary with its own reading of the file at Begin (design-m8
//!   §8.43) and takes a text whole or cut so, so [`summary`] of `h3_battle_client::maps::entry`
//!   must stay that reading (`tests`: every shipped map).
//! - **From the wire** an entry has no file and no heroes of its own ([`entry`]): the selected
//!   map's come beside the setup's state ([`shown_heroes`]).
//! - **In pieces:** a client's message is cut at the server's frame bound (4 KiB by default,
//!   [`FRAME`]), so the host's list and the selected map's heroes go in as many messages as they
//!   need ([`list_pieces`], [`hero_pieces`]).

use h3_protocol::codec::{self, DEFAULT_MAX_CLIENT_FRAME};
use h3_protocol::wire::ClientMessage;
use h3_protocol::wire::save::SavedGame;
use h3_protocol::wire::setup::{
    self as wire, DESCRIPTION_BYTES, MapFormat, MapSummary, OFFER_TYPES, SUMMARY_NAME_BYTES,
    SetupBonus, SetupHeroes, SetupRecord, SummarySeat,
};
use h3_view::shell::scenario::{
    Bonus, CustomHero, Entry, Format, Heroes, MainHero, Record, Saved, Seat,
};

/// The most bytes of a message a server takes (*provisional*: its default; the welcome does not
/// say its own).
pub(super) const FRAME: usize = DEFAULT_MAX_CLIENT_FRAME;

/// The host's `entry` as the guests' row and panel show it.
#[must_use]
pub fn summary(entry: &Entry) -> MapSummary {
    MapSummary {
        name: cut(&entry.name, SUMMARY_NAME_BYTES),
        description: cut(&entry.description, DESCRIPTION_BYTES),
        size: entry.size,
        levels: entry.levels,
        format: entry.format.map(|format| match format {
            Format::RoE => MapFormat::RoE,
            Format::Ab => MapFormat::Ab,
            Format::SoD => MapFormat::SoD,
        }),
        difficulty: entry.difficulty,
        victory: entry.victory,
        standard: entry.standard,
        loss: entry.loss,
        seats: entry.seats.map(|seat| SummarySeat {
            human: seat.human,
            computer: seat.computer,
            factions: seat.factions,
            random_town: seat.random_town,
            generates: seat.generates,
            random_hero: seat.random_hero,
            main_hero: seat.main_hero.map(|hero| wire::MainHero {
                hero_type: hero.hero_type,
                portrait: hero.portrait,
            }),
        }),
        teams: entry.teams,
        save: None,
    }
}

/// The host's map `summary` as a guest's scenario screen lists it: no file (the guest has none)
/// and no heroes (the selected map's: [`shown_heroes`]); a load's save by its file's name.
#[must_use]
pub fn entry(summary: &MapSummary) -> Entry {
    Entry {
        file: summary.save.as_deref().map(save_file).unwrap_or_default(),
        format: summary.format.map(|format| match format {
            MapFormat::RoE => Format::RoE,
            MapFormat::Ab => Format::Ab,
            MapFormat::SoD => Format::SoD,
        }),
        name: summary.name.clone(),
        description: summary.description.clone(),
        size: summary.size,
        levels: summary.levels,
        difficulty: summary.difficulty,
        victory: summary.victory,
        standard: summary.standard,
        loss: summary.loss,
        seats: summary.seats.map(|seat| Seat {
            human: seat.human,
            computer: seat.computer,
            factions: seat.factions,
            random_town: seat.random_town,
            generates: seat.generates,
            random_hero: seat.random_hero,
            main_hero: seat.main_hero.map(|hero| MainHero {
                hero_type: hero.hero_type,
                portrait: hero.portrait,
            }),
        }),
        teams: summary.teams,
        heroes: Heroes::default(),
        saved: summary.save.as_deref().map(saved),
    }
}

/// The name of `save`'s file in its player's folder, `<name>.GM<n>`, *n* the humans the game began
/// with: the original's automatic save's (`next_player_turn` 0x4C70B1), and the client's for one of a
/// name too (CLT-Q169 (b): the original counts those still playing, `game_save_dialog` 0x418160, so
/// that a name saved again after an elimination leaves the old file beside the new).
#[must_use]
pub fn save_file(save: &SavedGame) -> String {
    format!("{}.GM{}", save.name, save.began)
}

/// What `save` adds to its map's entry on the scenario screen in its load mode: the humans that
/// still played, the colours that had lost, each colour's records.
#[must_use]
pub fn saved(save: &SavedGame) -> Saved {
    let seats = save.seats.each_ref();
    Saved {
        difficulty: save.difficulty,
        time: i64::try_from(save.made_ms.0 / 1000).unwrap_or(i64::MAX),
        offset: None,
        humans: seats.map(|seat| seat.plays()),
        lost: seats.map(|seat| seat.lost),
        records: seats.map(|seat| shown_record(&seat.record, None)),
        duration: save.duration,
    }
}

/// The selected map's `heroes` (its entry's) for the guests.
#[must_use]
pub fn heroes(heroes: &Heroes) -> SetupHeroes {
    let offer = |types: &Vec<u8>| types.iter().copied().take(OFFER_TYPES).collect();
    SetupHeroes {
        offers: (heroes.offers.each_ref()).map(|colour| colour.each_ref().map(offer)),
        main_names: (heroes.main_names.each_ref()).map(|name| cut(name, SUMMARY_NAME_BYTES)),
        custom: (heroes.custom.iter())
            .map(|hero| wire::CustomHero {
                hero_type: hero.hero_type,
                portrait: hero.portrait,
                name: cut(&hero.name, SUMMARY_NAME_BYTES),
            })
            .collect(),
    }
}

/// The selected map's `heroes` as the server told them, for the screen's entry.
#[must_use]
pub fn shown_heroes(heroes: &SetupHeroes) -> Heroes {
    Heroes {
        offers: heroes.offers.clone(),
        main_names: heroes.main_names.clone(),
        custom: (heroes.custom.iter())
            .map(|hero| CustomHero {
                hero_type: hero.hero_type,
                portrait: hero.portrait,
                name: hero.name.clone(),
            })
            .collect(),
    }
}

/// A colour's `record` for the wire, its colour left out (the setup's slots hold the colours).
#[must_use]
pub const fn record(record: &Record) -> SetupRecord {
    SetupRecord {
        town: record.town,
        hero: record.hero,
        bonus: bonus(record.bonus),
        handicap: record.handicap,
    }
}

/// A colour's `record` ([`wire::SetupView::record`]) as the screen's, holding `colour` when a slot
/// does (none: the computer's).
#[must_use]
pub const fn shown_record(record: &SetupRecord, colour: Option<u8>) -> Record {
    Record {
        colour,
        town: record.town,
        hero: record.hero,
        bonus: shown_bonus(record.bonus),
        handicap: record.handicap,
    }
}

/// A starting `bonus` for the wire.
#[must_use]
pub const fn bonus(bonus: Bonus) -> SetupBonus {
    match bonus {
        Bonus::Artifact => SetupBonus::Artifact,
        Bonus::Gold => SetupBonus::Gold,
        Bonus::Resource => SetupBonus::Resource,
        Bonus::Random => SetupBonus::Random,
    }
}

/// The wire's starting `bonus` as the screen's.
#[must_use]
pub const fn shown_bonus(bonus: SetupBonus) -> Bonus {
    match bonus {
        SetupBonus::Artifact => Bonus::Artifact,
        SetupBonus::Gold => Bonus::Gold,
        SetupBonus::Resource => Bonus::Resource,
        SetupBonus::Random => Bonus::Random,
    }
}

/// `text` whole, or its longest start of whole characters within `bound` bytes.
fn cut(text: &str, bound: usize) -> String {
    text[..text.floor_char_boundary(bound)].to_owned()
}

/// The bytes `message` takes on the wire.
fn size(message: &ClientMessage) -> usize {
    codec::encode_text(message).len()
}

/// The host's list `entries` in pieces that each fit [`FRAME`], in order; an empty list one empty
/// piece. An entry too long for a message of its own (a description of control characters alone:
/// no real map's) has its description cut until it fits, which Begin then refuses (`OtherMap`).
pub(super) fn list_pieces(entries: Vec<MapSummary>) -> Vec<Vec<MapSummary>> {
    let bytes = |entries: Vec<MapSummary>| {
        let (from, last) = (u32::MAX, false);
        size(&ClientMessage::SetupMaps {
            from,
            entries,
            last,
        })
    };
    let empty = bytes(Vec::new());
    let mut pieces = vec![Vec::new()];
    let mut used = empty;
    for mut entry in entries {
        let mut own = bytes(vec![entry.clone()]) - empty;
        while empty + own > FRAME && !entry.description.is_empty() {
            entry.description = cut(&entry.description, entry.description.len() / 2);
            own = bytes(vec![entry.clone()]) - empty;
        }
        // The comma before it.
        let more = own + 1;
        match pieces.last_mut() {
            Some(piece) if piece.is_empty() || used + more <= FRAME => {
                piece.push(entry);
                used += more;
            }
            _ => {
                pieces.push(vec![entry]);
                used = empty + own;
            }
        }
    }
    pieces
}

/// The selected map's `heroes` in pieces that each fit [`FRAME`]: the first goes with the selection
/// (`SetupSelect`), the others after it (`SetupHeroes`, a shorter message's rest).
pub(super) fn hero_pieces(heroes: SetupHeroes) -> Vec<SetupHeroes> {
    let bytes = |heroes: SetupHeroes| {
        let heroes = Box::new(heroes);
        let entry = Some(u32::MAX);
        size(&ClientMessage::SetupSelect { entry, heroes })
    };
    let empty = bytes(SetupHeroes::default());
    let mut pieces = Pieces {
        done: Vec::new(),
        piece: SetupHeroes::default(),
        empty,
        used: empty,
    };
    let SetupHeroes {
        offers,
        main_names,
        custom,
    } = heroes;
    for (c, colour) in offers.into_iter().enumerate() {
        for (f, offer) in colour.into_iter().enumerate() {
            let mut one = SetupHeroes::default();
            one.offers[c][f].clone_from(&offer);
            pieces.add(bytes(one), |piece| piece.offers[c][f] = offer);
        }
    }
    for (c, name) in main_names.into_iter().enumerate() {
        let mut one = SetupHeroes::default();
        one.main_names[c].clone_from(&name);
        pieces.add(bytes(one), |piece| piece.main_names[c] = name);
    }
    for hero in custom {
        let one = SetupHeroes {
            custom: vec![hero.clone()],
            ..SetupHeroes::default()
        };
        // The comma before it.
        pieces.add(bytes(one) + 1, |piece| piece.custom.push(hero));
    }
    pieces.done.push(pieces.piece);
    pieces.done
}

/// `heroes` with `piece` added, as the server adds it.
pub(super) fn add_heroes(heroes: &mut SetupHeroes, piece: &SetupHeroes) {
    let had = heroes.offers.iter_mut().flatten();
    (had.zip(piece.offers.iter().flatten())).for_each(|(had, given)| had.extend(given));
    let had = heroes.main_names.iter_mut();
    (had.zip(&piece.main_names)).for_each(|(had, given)| had.push_str(given));
    heroes.custom.extend(piece.custom.iter().cloned());
}

/// The pieces of a selected map's heroes being filled.
struct Pieces {
    done: Vec<SetupHeroes>,
    /// The one being filled, of `used` bytes; an empty one's.
    piece: SetupHeroes,
    empty: usize,
    used: usize,
}

impl Pieces {
    /// Adds by `add` what alone makes a message of `alone` bytes, in a new piece when the one being
    /// filled does not hold it.
    fn add(&mut self, alone: usize, add: impl FnOnce(&mut SetupHeroes)) {
        let own = alone - self.empty;
        if self.used + own > FRAME {
            self.done.push(std::mem::take(&mut self.piece));
            self.used = self.empty;
        }
        self.used += own;
        add(&mut self.piece);
    }
}
