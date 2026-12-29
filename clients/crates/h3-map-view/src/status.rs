//! The adventure screen's status window (E24 M3 T5b1, *provisional*; `docs/epics/E24-design.md`
//! §4.8, §4.9): what it shows of the live part's [`Status`], a hero's (`AdStatHr.pcx`, built by
//! 0x451AB0), a town's (`AdStatCs.pcx`, 0x4521F0), since T5b2 the date's (`AdStatOt.pcx`,
//! 0x450DD0) or the kingdom's (`AdStatin.pcx`, 0x452B80), as the layout's `status_hero`,
//! `status_town`, `status_date` and `status_kingdom` panels at the dialog's area 2
//! (`status_window_choose` 0x415DE0 chooses the kind: a kind asked for a time, else the selected
//! hero's, else the selected town's, else the date's; when each shows over time is
//! [`crate::timeline`]'s). The other player's turn and the messages are M4's.
//!
//! The date's: the day's picture (`NewDay.def`) and "Day n", or on a week's first day but the
//! game's first the week's (`NewWeek1.def` to `NewWeek4.def` by the week of the month) and "Week
//! n" (the executable's "%s %d" with `GENRLTXT`'s words), the picture's frame the window's step.
//! The kingdom's: the viewer's towns counted by their halls under the four halls' pictures (a count
//! only where there are towns), "Allies:" and "Enemies:" (the executable's "%s:") and the flags of
//! the players in the game, the viewer's team's on the first row, the others' on the second.
//!
//! A hero's: its large portrait, its name, its four primary skills (each cut to 99 at the top and
//! to 0, power and knowledge to 1, at the bottom: 0x451CE4), its spell points, its morale and luck
//! (`imrl22.def`, `ilck22.def`: the bonus + 3) and its army's filled slots (`cprsmall.def`'s
//! frame the creature + 2 over the count, from 10 000 in thousands, truncated: "%dk"). A town's:
//! its picture (`itpt.def`: `town_list_frame` 0x5BD700 without the list's 2), its name, its hall
//! (`itmtls.def`: 1 to 3 for the Town Hall, City Hall and Capitol standing, tested in that order,
//! else 0) and fort (`itmcls.def`: 0 to 2 for the Fort, Citadel and Castle, else 3), the garrison
//! hero's mark (`townqkgh.pcx`), its silo's one or two resources (`smalres.def`; three or more
//! show none), its gold income (its low 16 bits, signed: MCL-Q16) and the army it shows, as a
//! hero's but its filled slots one after another from the first place (a hero's each at its
//! slot's).
//!
//! Another player's turn's (E24 M4 T1b2, design §5.1, §5.2: `AdStatNx.pcx`, built by 0x453250 as
//! the layout's `status_other`): the current player's crest (`crest58.def`, the frame its colour),
//! the sand (`HourSand.def`) and over it the glass (`HourGlas.def`), each at its frame; when they
//! step is [`crate::timeline`]'s. A human current player's texts (a hot seat's) are not drawn.
//!
//! A resource found's (E24 M4 T2a2 part B, design §5.3: `AdStatOt.pcx`, built by
//! `status_resource_create` 0x451220 as the layout's `status_found`): the text in `smalfont.fnt`
//! (colour 4) and, with a resource, its picture (`resour82.def`, the frame the resource) over its
//! amount (colour 1), each centred on the window.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{ListedName, Town};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Shown, State};
use serde::Deserialize;

use crate::hover::size_word;
use crate::layout::AdventureLayout;
use crate::lists::ListArt;
use crate::live::{
    Date, DateStatus, FoundStatus, HeroStatus, KingdomStatus, Live, Selected, Stack, Status,
    TOWN_NAMES, TownName, TownStatus, TurnStatus,
};
use crate::turn;

/// The status window's control ids (ours, design §4.8; the original numbers its items from 2000
/// in the order it adds them, the army's a picture and its count per filled slot).
pub mod id {
    /// The window's picture.
    pub const PICTURE: u16 = 2000;
    /// The hero's portrait or the town's picture.
    pub const PORTRAIT: u16 = 2001;
    /// The name.
    pub const NAME: u16 = 2002;
    /// A hero's attack, the first of its four primary skills.
    pub const SKILLS: u16 = 2003;
    /// A town's hall.
    pub const HALL: u16 = 2003;
    /// A town's fort.
    pub const FORT: u16 = 2004;
    /// A town's gold income.
    pub const INCOME: u16 = 2006;
    /// A town's silo: the first of two resources.
    pub const SILO: u16 = 2007;
    /// A town's silo: the second of two.
    pub const SILO_SECOND: u16 = 2018;
    /// A town's silo: its only resource.
    pub const SILO_ONLY: u16 = 2019;
    /// A hero's morale.
    pub const MORALE: u16 = 2008;
    /// A town's garrison hero's mark.
    pub const GARRISON: u16 = 2008;
    /// A hero's luck.
    pub const LUCK: u16 = 2009;
    /// A hero's spell points.
    pub const MANA: u16 = 2010;
    /// The army's pictures, the first of seven (the slots in order).
    pub const STACKS: u16 = 2011;
    /// The army's counts, the first of seven.
    pub const COUNTS: u16 = 2021;
    /// The date's picture (E24 M3 T5b2).
    pub const DATE_PICTURE: u16 = 2001;
    /// The date's text.
    pub const DATE_TEXT: u16 = 2002;
    /// The kingdom's halls, the first of four (the villages, Town Halls, City Halls, Capitols).
    pub const HALLS: u16 = 2001;
    /// The kingdom's counts of towns by hall, the first of four (the original's have no id).
    pub const HALL_COUNTS: u16 = 2021;
    /// The kingdom's label of the viewer's team (no id in the original).
    pub const ALLIES: u16 = 2031;
    /// Another player's turn's crest (E24 M4 T1b2; the original's ids: 2190 its picture).
    pub const CREST: u16 = 2191;
    /// Its sand.
    pub const SAND: u16 = 2192;
    /// Its glass, over the sand.
    pub const GLASS: u16 = 2193;
    /// A human's: the line over the crest (E24 L11; no id in the original).
    pub const TURN_LINE: u16 = 2194;
    /// A human's: his name under the crest (no id in the original).
    pub const TURN_NAME: u16 = 2195;
    /// The kingdom's label of the others.
    pub const ENEMIES: u16 = 2032;
    /// The flags of the viewer's team, the first of eight places.
    pub const ALLY_FLAGS: u16 = 2041;
    /// The flags of the others, the first of eight places.
    pub const ENEMY_FLAGS: u16 = 2051;
    /// A resource found's text (E24 M4 T2a2).
    pub const FOUND_TEXT: u16 = 2100;
    /// A resource found's amount.
    pub const FOUND_AMOUNT: u16 = 2102;
    /// A resource found's picture.
    pub const FOUND_PICTURE: u16 = 2103;
}

/// The kingdom's halls.
pub const HALLS: u16 = 4;
/// The places of a row of flags.
pub const FLAGS: u16 = 8;
/// The creatures an army can hold, 0 to 148 (the Ammo Cart; no army holds the Arrow Tower,
/// 149): `cprsmall.def`'s frames 2 to 150 after its blank and its unknown (the installation's
/// DEF, 151 frames; T7b2, F6-4). The gate asks the status window's DEF for all of them.
pub const ARMY_CREATURES: u32 = 149;

/// The army's slots.
pub const SLOTS: u16 = 7;

/// The string catalogue's keys the window shows numbers by (`clients/text/keys.toml`), since T5b2
/// the date (with the panels' `word.day` and `word.week`, [`crate::panels::KEYS`]) and the
/// kingdom's labels with their words; the names are the `hero` and `town-name` families'
/// ([`hero_key`], [`town_key`]). Since E24 L11 another human's turn's line.
pub const KEYS: [&str; 7] = [
    "map.status.number",
    "map.status.thousands",
    "map.status.date",
    "map.status.side",
    "word.allies",
    "word.enemies",
    "map.status.turn",
];

/// The key of the hero type `hero`'s name (the `hero` family over `HOTRAITS.TXT`, keyed by the
/// type in the map viewer: *provisional*, the battle client keys its asset tables' heroes).
#[must_use]
pub fn hero_key(hero: u8) -> String {
    format!("hero.{hero}")
}

/// The key of `TownName.txt`'s record `name` (the `town-name` family).
#[must_use]
pub fn town_key(name: u16) -> String {
    format!("town-name.{name}")
}

/// The `TownName.txt` record of a listed town name (E09 T88, MCL-Q67 answered (a): the engine
/// draws the name at the new game, `wire::game::Town::listed`): its record's faction × 16 and its
/// index, the original's rows for the original's records.
#[must_use]
pub fn listed_town(listed: &ListedName) -> u16 {
    listed
        .faction
        .saturating_mul(TOWN_NAMES)
        .saturating_add(u16::from(listed.index))
}

/// A town's name in a table (E09 T88): a listed name by its `TownName.txt` record ([`listed_town`]),
/// else the engine's text; the client's pick (`crate::picks::town_name` by `picks`, *provisional*)
/// only for a town the engine left without either, which a part without lists of names gives (the
/// synthetic packs).
#[must_use]
pub fn town_name_value(town: &Town, picks: Option<u64>) -> toml::Value {
    match &town.listed {
        Some(listed) => toml::Value::Integer(i64::from(listed_town(listed))),
        None if town.name.is_empty() => toml::Value::Integer(i64::from(crate::picks::town_name(
            town.faction,
            town.town,
            picks,
        ))),
        None => toml::Value::String(town.name.clone()),
    }
}

/// The window's art and rules (the tables' `[map.status]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusArt {
    /// A hero's large portrait by its record's portrait (`hero_info` 0x679DD0's +0x34).
    pub portraits: Vec<String>,
    /// What the town list's frame of a town adds to the window's (`town_list_frame` 0x5BD700's
    /// argument: 2).
    pub town_list: u32,
    /// What a creature's number adds to give its frame in `cprsmall.def` (2).
    pub stack: u32,
    /// What a morale or luck bonus adds to give its frame (3).
    pub bonus: i32,
    /// A primary skill's highest shown and the lowest of each (99; 0, 0, 1, 1).
    pub skills: Skills,
    /// The count from which an army's slot shows thousands (10 000).
    pub thousands: i32,
    /// The halls whose standing gives the hall's frames 1 on, in the order tested (the Town Hall
    /// 11, City Hall 12, Capitol 13); none of them 0.
    pub halls: Vec<u32>,
    /// The forts whose standing gives the fort's frames 0 on, in the order tested (the Fort 7,
    /// Citadel 8, Castle 9); none of them the next.
    pub forts: Vec<u32>,
    /// The date's window (E24 M3 T5b2): its pictures and their timing.
    pub date: DateArt,
    /// How long a click on the window asks the kingdom's or the date's window for, ms (3 000:
    /// `adventure_command` 0x40A030; E24 M3 T6b2, design §4.14).
    pub asked: u32,
    /// Another player's turn's window (E24 M4 T1b2): its timing.
    pub other: OtherArt,
}

/// Another player's turn's window's step (the tables' `[map.status.other]`; E24 M4 T1b2, design
/// §5.2: `status_other_turn_step` 0x4536F0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OtherArt {
    /// The least time between two steps, ms (the panel's +0x6C: 50).
    pub step: u32,
    /// The sand's frames (`HourSand.def`'s group 0: 10), which it steps round.
    pub sand: u32,
    /// The glass's frames (`HourGlas.def`'s: 10), which it rises through.
    pub glass: u32,
}

impl OtherArt {
    /// Kind 5's step for a computer player (0x4536F0, *provisional*: the recordings' frames
    /// agree): the glass one frame up while below (value − left) × (glass's frames − 1) / value,
    /// `left` the points its heroes have left (at most the value), never down; the sand one frame
    /// on, round its frames.
    /// A human's (its value 0) is not stepped: its sand and glass hidden (0x4536F0's human
    /// branch, design §5.2).
    #[must_use]
    pub fn stepped(&self, status: TurnStatus, left: i32) -> TurnStatus {
        if status.value <= 0 {
            return status;
        }
        let value = i64::from(status.value);
        let left = i64::from(left).min(value);
        let below = (value - left) * i64::from(self.glass.saturating_sub(1)) / value;
        let glass = if i64::from(status.glass) < below {
            status.glass.saturating_add(1)
        } else {
            status.glass
        };
        TurnStatus {
            sand: status
                .sand
                .saturating_add(1)
                .checked_rem(self.sand)
                .unwrap_or(0),
            glass,
            ..status
        }
    }
}

/// The date's window's pictures and timing (the tables' `[map.status.date]`; E24 M3 T5b2, design
/// §4.9).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DateArt {
    /// The day's picture (`NewDay.def`).
    pub day: String,
    /// The weeks' pictures by the week of the month, 1 to 4 (the table 0x660BA0).
    pub weeks: Vec<String>,
    /// The frames of each picture's group 0: the day's, then the weeks'.
    pub frames: Vec<u32>,
    /// The least time between two frames' steps, ms (the panel's +0x40).
    pub step: u32,
    /// The sound the day's window plays when built (`newday.wav`; the week's plays none).
    pub sound: String,
}

/// What the date's window shows for a date (0x450EB4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateShows<'a> {
    /// Its picture.
    pub def: &'a str,
    /// The picture's frames.
    pub frames: u32,
    /// The week's (its text the week's, no sound), not the day's.
    pub week: bool,
}

impl DateArt {
    /// What the window shows for `date`: on a week's first day but the game's first the week's
    /// picture, else the day's (a week past the table's the day's too).
    #[must_use]
    pub fn shows(&self, date: Date) -> DateShows<'_> {
        let first = date.week == 1 && date.month == 1;
        let week = usize::from(date.week)
            .checked_sub(1)
            .filter(|_| date.day == 1 && !first)
            .and_then(|i| self.weeks.get(i).map(|def| (i, def)));
        let frames = |i: usize| self.frames.get(i).copied().unwrap_or(1);
        match week {
            Some((i, def)) => DateShows {
                def,
                frames: frames(i.saturating_add(1)),
                week: true,
            },
            None => DateShows {
                def: &self.day,
                frames: frames(0),
                week: false,
            },
        }
    }
}

/// The primary skills' bounds as shown (0x451CE4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skills {
    /// The highest shown.
    pub top: i8,
    /// The lowest shown of each.
    pub bottom: [i8; 4],
}

impl StatusArt {
    /// Checks that there are portraits and that a skill's lowest lies below its highest.
    ///
    /// # Errors
    /// What breaks a rule.
    pub fn check(&self) -> Result<(), String> {
        if self.portraits.is_empty() {
            return Err("no portraits".into());
        }
        if self.skills.bottom.iter().any(|&b| b > self.skills.top) {
            return Err("a skill's lowest above its highest".into());
        }
        if self.thousands < 1 {
            return Err("thousands below 1".into());
        }
        let date = &self.date;
        if date.frames.len() != date.weeks.len().saturating_add(1) || date.frames.contains(&0) {
            return Err("the date's pictures and their frames do not match".into());
        }
        if self.other.sand == 0 || self.other.glass == 0 {
            return Err("another player's turn's sand or glass without frames".into());
        }
        Ok(())
    }

    /// The place in `tested` of the first building standing in `buildings`, if one stands.
    fn standing(tested: &[u32], buildings: u64) -> Option<u32> {
        tested
            .iter()
            .position(|&b| b < 64 && buildings >> b & 1 == 1)
            .and_then(|i| u32::try_from(i).ok())
    }

    /// The hall's frame for `buildings` standing: the first hall's place + 1, else 0.
    #[must_use]
    pub fn hall(&self, buildings: u64) -> u32 {
        Self::standing(&self.halls, buildings).map_or(0, |i| i.saturating_add(1))
    }

    /// The fort's frame for `buildings` standing: the first fort's place, else the forts'
    /// number.
    #[must_use]
    pub fn fort(&self, buildings: u64) -> u32 {
        Self::standing(&self.forts, buildings)
            .unwrap_or_else(|| u32::try_from(self.forts.len()).unwrap_or(u32::MAX))
    }
}

/// The status window drawn for `live` (design §4.8): its panel (the layout's `status_hero` or
/// `status_town`) and what its items show, the texts in `texts`, a hero's name of its own in
/// `names` (the map's, [`crate::art::MapArt::hero_names`]; one the map lacks shows its type's), a
/// player's in `players` ([`crate::art::MapArt::player_names`]; one without shows its colour's).
/// None when it shows nothing yet (no status, another kind, a hero's or a town's window without
/// that selection); an error for a portrait past the tables'.
///
/// # Errors
/// A hero's portrait the tables lack.
pub fn window<'l>(
    layout: &'l AdventureLayout,
    art: &StatusArt,
    lists: &ListArt,
    live: &Live,
    names: &BTreeMap<u8, String>,
    players: &BTreeMap<u8, String>,
    texts: &Catalogue,
) -> Result<Option<(&'l Dialog, Shown)>, String> {
    let kingdom = &live.kingdom;
    Ok(match (&kingdom.status, kingdom.selected) {
        (Some(Status::Date(status)), _) => Some((
            &layout.status_date,
            date_window(art, *status, kingdom.date, texts),
        )),
        (Some(Status::Kingdom(status)), _) => {
            Some((&layout.status_kingdom, kingdom_window(status, texts)))
        }
        (Some(Status::Turn(status)), _) => {
            Some((&layout.status_other, turn_window(*status, players, texts)))
        }
        (Some(Status::Found(found)), _) => Some((&layout.status_found, found_window(found, texts))),
        (Some(Status::Hero(status)), Selected::Hero(at)) => match kingdom.heroes.get(at) {
            Some(hero) => {
                let portrait = art
                    .portraits
                    .get(usize::from(hero.portrait))
                    .ok_or("a hero's portrait is past the tables'")?;
                let name = match names.get(&status.hero) {
                    Some(own) if status.own_name => own.clone(),
                    _ => texts.text(&hero_key(status.hero), &Args::new()),
                };
                // The window's own mana when it has one (E24 M4 T2d3, MCL-Q14).
                let mana = status.mana.unwrap_or(hero.mana);
                let shown = hero_window(art, status, (portrait, mana, name), Places::BySlot, texts);
                Some((&layout.status_hero, shown))
            }
            None => None,
        },
        (Some(Status::Town(status)), selected) => {
            let town = match selected {
                Selected::Town(at) => kingdom.towns.get(at).copied(),
                Selected::Ally(town, _) => Some(town),
                Selected::None | Selected::Hero(_) => None,
            };
            town.map(|town| {
                let picture = lists.towns.frame(town).saturating_sub(art.town_list);
                let shown = town_window(art, status, picture, texts);
                (&layout.status_town, shown)
            })
        }
        _ => None,
    })
}

/// Another player's turn's window (0x453250): the crest's, the sand's and the glass's frames; a
/// human's (E24 L11, design-m7 §7.107: 0x453537 to 0x4535F9) the line over the crest and his name
/// under it, a computer's neither.
fn turn_window(status: TurnStatus, players: &BTreeMap<u8, String>, texts: &Catalogue) -> Shown {
    let mut shown = Shown {
        frames: BTreeMap::from([
            (id::CREST, status.crest),
            (id::SAND, status.sand),
            (id::GLASS, status.glass),
        ]),
        ..Shown::default()
    };
    // A human's turn (its value 0: `status_other_turn_step` 0x4536F0 hides the sand and the
    // glass for a human; design §5.2; MCL-Q97 (b)'s replay in a hot seat, §5.50).
    if status.value <= 0 {
        let hidden = State {
            hidden: true,
            ..State::default()
        };
        shown.states.insert(id::SAND, hidden);
        shown.states.insert(id::GLASS, hidden);
        let colour = u8::try_from(status.crest).unwrap_or(u8::MAX);
        let own = players.get(&colour).map(String::as_str);
        shown.texts.extend([
            (id::TURN_LINE, texts.text("map.status.turn", &Args::new())),
            (id::TURN_NAME, turn::seat_name(texts, colour, own)),
        ]);
    }
    shown
}

/// A resource found's window (`status_resource_create` 0x451220): its text; with a resource (at
/// least 0) its picture's frame and its amount, else both hidden.
fn found_window(found: &FoundStatus, texts: &Catalogue) -> Shown {
    let mut shown = Shown::default();
    shown.texts.insert(id::FOUND_TEXT, found.text.clone());
    match u32::try_from(found.resource) {
        Ok(frame) => {
            shown.frames.insert(id::FOUND_PICTURE, frame);
            shown
                .texts
                .insert(id::FOUND_AMOUNT, number(texts, i64::from(found.amount)));
        }
        Err(_) => {
            let hidden = State {
                hidden: true,
                ..State::default()
            };
            shown.states.insert(id::FOUND_PICTURE, hidden);
            shown.states.insert(id::FOUND_AMOUNT, hidden);
        }
    }
    shown
}

/// The date's window (0x450DD0): its picture and frame, and the day's or the week's text
/// ("%s %d", 0x660C98, with `GENRLTXT`'s word).
fn date_window(art: &StatusArt, status: DateStatus, date: Date, texts: &Catalogue) -> Shown {
    let shows = art.date.shows(date);
    let (word, number) = if shows.week {
        ("word.week", date.week)
    } else {
        ("word.day", date.day)
    };
    let args = Args::new()
        .text("word", &texts.text(word, &Args::new()))
        .number("number", i64::from(number));
    let mut shown = Shown::default();
    shown.defs.insert(id::DATE_PICTURE, shows.def.into());
    shown.frames.insert(id::DATE_PICTURE, status.frame);
    shown
        .texts
        .insert(id::DATE_TEXT, texts.text("map.status.date", &args));
    shown
}

/// The kingdom's window (0x452B80): the halls' frames, the counts of towns where there are any,
/// the labels ("%s:", 0x660D28) and each row's flags from its first place, the places left over
/// hidden.
fn kingdom_window(status: &KingdomStatus, texts: &Catalogue) -> Shown {
    let hidden = State {
        hidden: true,
        ..State::default()
    };
    let mut shown = Shown::default();
    for ((hall, &count), frame) in (0..HALLS).zip(&status.halls).zip(0u32..) {
        shown.frames.insert(id::HALLS + hall, frame);
        let count_id = id::HALL_COUNTS + hall;
        if count > 0 {
            shown
                .texts
                .insert(count_id, number(texts, i64::from(count)));
        } else {
            shown.states.insert(count_id, hidden);
        }
    }
    for (label, word) in [(id::ALLIES, "word.allies"), (id::ENEMIES, "word.enemies")] {
        let args = Args::new().text("word", &texts.text(word, &Args::new()));
        shown
            .texts
            .insert(label, texts.text("map.status.side", &args));
    }
    for (first, colours) in [
        (id::ALLY_FLAGS, &status.allies),
        (id::ENEMY_FLAGS, &status.enemies),
    ] {
        for place in 0..FLAGS {
            match colours.get(usize::from(place)) {
                Some(&colour) => {
                    shown.frames.insert(first + place, u32::from(colour));
                }
                None => {
                    shown.states.insert(first + place, hidden);
                }
            }
        }
    }
    shown
}

/// A number as the window writes it (`%d`, 0x660A1C).
fn number(texts: &Catalogue, value: i64) -> String {
    texts.text("map.status.number", &Args::new().number("number", value))
}

/// A hero's window (0x451AB0).
fn hero_window(
    art: &StatusArt,
    status: &HeroStatus,
    (portrait, mana, name): (&str, i32, String),
    places: Places,
    texts: &Catalogue,
) -> Shown {
    let mut shown = Shown::default();
    shown.pictures.insert(id::PORTRAIT, portrait.into());
    shown.texts.insert(id::NAME, name);
    for ((id, &skill), &bottom) in (id::SKILLS..).zip(&status.skills).zip(&art.skills.bottom) {
        let shown_skill = skill.min(art.skills.top).max(bottom);
        shown
            .texts
            .insert(id, number(texts, i64::from(shown_skill)));
    }
    shown.texts.insert(id::MANA, number(texts, i64::from(mana)));
    for (id, bonus) in [(id::MORALE, status.morale), (id::LUCK, status.luck)] {
        let frame = i32::from(bonus).saturating_add(art.bonus);
        shown
            .frames
            .insert(id, u32::try_from(frame).unwrap_or_default());
    }
    army(art, &status.army, places, texts, &mut shown);
    shown
}

/// A hero's quick view (E24 M6 T3b2b2, `docs/epics/E24-design-m6.md` §6.9: `hero_displayed_army`
/// 0x52EAD0 at the level 2 of an own hero): a hero's window's parts ([`hero_window`]: the
/// portrait, the name, the skills, the spell points `mana`, morale and luck) with its army packed
/// from the first place (0x52F328 steps the places with a filled slot only), on its background in
/// the colours of `owner` (the hero's owner's, `dialog_picture_player_colours` 0x450520 at
/// 0x52EBFF), as the layout's `hero_quick_view` places them. Since E24 M6 T9 (design-m6 §6.58) at
/// `level` 1 too, another player's hero's out of the reach of an own hero's Advanced Visions: no
/// skills, spell points, morale and luck (0x52ECD0), each stack's count its size word (0x52F284).
#[must_use]
pub fn hero_quick_view(
    art: &StatusArt,
    status: &HeroStatus,
    (portrait, mana, name): (&str, i32, String),
    (owner, level): (u8, u8),
    texts: &Catalogue,
) -> Shown {
    let mut shown = hero_window(art, status, (portrait, mana, name), Places::Packed, texts);
    shown.players.insert(id::PICTURE, owner);
    if level < QUICK_WHOLE {
        for id in [id::MANA, id::MORALE, id::LUCK]
            .into_iter()
            .chain((id::SKILLS..).take(status.skills.len()))
        {
            shown.texts.remove(&id);
            shown.frames.remove(&id);
            shown.states.entry(id).or_default().hidden = true;
        }
        for (id, stack) in (id::COUNTS..).zip(status.army.iter().flatten()) {
            let count = u32::try_from(stack.count).unwrap_or_default();
            shown
                .texts
                .insert(id, size_word(texts, "map.popup.word", count));
        }
    }
    shown
}

/// The level from which a hero's quick view shows its facts and its army's numbers (0x52ECD0,
/// 0x52F1C3).
pub const QUICK_WHOLE: u8 = 2;

/// A town's window (0x4521F0).
pub(crate) fn town_window(
    art: &StatusArt,
    status: &TownStatus,
    picture: u32,
    texts: &Catalogue,
) -> Shown {
    let mut shown = Shown::default();
    shown.frames.insert(id::PORTRAIT, picture);
    let name = match &status.name {
        TownName::Record(record) => texts.text(&town_key(*record), &Args::new()),
        TownName::Own(own) => own.clone(),
    };
    shown.texts.insert(id::NAME, name);
    shown.frames.insert(id::HALL, art.hall(status.buildings));
    shown.frames.insert(id::FORT, art.fort(status.buildings));
    let hidden = State {
        hidden: true,
        ..State::default()
    };
    if !status.garrison {
        shown.states.insert(id::GARRISON, hidden);
    }
    let silo: &[u8] = &status.silo;
    let silo_items: &[u16] = match silo.len() {
        2 => &[id::SILO, id::SILO_SECOND],
        1 => &[id::SILO_ONLY],
        _ => &[],
    };
    for id in [id::SILO, id::SILO_SECOND, id::SILO_ONLY] {
        match silo_items.iter().position(|&i| i == id) {
            Some(at) => {
                let resource = silo.get(at).copied().unwrap_or_default();
                shown.frames.insert(id, u32::from(resource));
            }
            None => {
                shown.states.insert(id, hidden);
            }
        }
    }
    // The income's low 16 bits as a signed number (0x45279F: `movsx edx, ax`; MCL-Q16).
    let [low, high, ..] = status.income.to_le_bytes();
    let income = i16::from_le_bytes([low, high]);
    shown
        .texts
        .insert(id::INCOME, number(texts, i64::from(income)));
    army(art, &status.army, Places::Packed, texts, &mut shown);
    shown
}

/// How a window places an army's filled slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Places {
    /// Each at its slot's place (a hero's: 0x4520E9 steps the places with every slot).
    BySlot,
    /// One after another from the first place (a town's: 0x452A38 steps them with a filled slot
    /// only).
    Packed,
}

/// The army's slots (0x451EBB, 0x45280C): each filled slot's creature and count at its place
/// (`places`), the places left over hidden.
fn army(
    art: &StatusArt,
    army: &[Option<Stack>; 7],
    places: Places,
    texts: &Catalogue,
    shown: &mut Shown,
) {
    let hidden = State {
        hidden: true,
        ..State::default()
    };
    let filled: Vec<(u16, Stack)> = (0u16..)
        .zip(army)
        .filter_map(|(slot, stack)| stack.map(|s| (slot, s)))
        .enumerate()
        .map(|(n, (slot, stack))| match places {
            Places::BySlot => (slot, stack),
            Places::Packed => (u16::try_from(n).unwrap_or(u16::MAX), stack),
        })
        .collect();
    for place in 0..SLOTS {
        let (stack_id, count_id) = (id::STACKS + place, id::COUNTS + place);
        match filled.iter().find(|(p, _)| *p == place) {
            Some((_, stack)) => {
                let frame = u32::from(stack.creature).saturating_add(art.stack);
                shown.frames.insert(stack_id, frame);
                let text = if stack.count < art.thousands {
                    number(texts, i64::from(stack.count))
                } else {
                    let thousands = i64::from(stack.count / 1000);
                    texts.text(
                        "map.status.thousands",
                        &Args::new().number("thousands", thousands),
                    )
                };
                shown.texts.insert(count_id, text);
            }
            None => {
                shown.states.insert(stack_id, hidden);
                shown.states.insert(count_id, hidden);
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
