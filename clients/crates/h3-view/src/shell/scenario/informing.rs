//! The scenario information during a game (E24 L8b, `docs/epics/E24-design-last.md` §9.86;
//! `scenario_info_players_create` 0x567290, its rows 0x5693A0, its flags 0x5698C0, its procedure
//! 0x5699C0): the scenario screen's information panel beside its advanced options' panel, a dialog
//! over the adventure map, every item at the screen's own place moved by the dialog's corner. So it is
//! the screen in a mode ([`Scenario::informing`]), not another window:
//!
//! - **It tells and takes nothing:** no list, no Random Map, no Advanced Options and no Begin; the
//!   difficulty's buttons disabled, the game's selected; the duration's bar disabled; Back
//!   (`scnrback.def`, its key Escape) ends it.
//! - **The rows** are the game's players as it was begun ([`Row`]): who may play the colour by the map,
//!   the name, the town and the first hero as drawn, the bonus; the flag a picture (`adopflg*.pcx`)
//!   and no button; the handicap's name in a game of several humans alone, no button; no arrow.
//! - **The conditions** in the game's own words ([`Informed::victory`], [`Informed::loss`]), where the
//!   screen has the map list's general ones.
//! - **A right press** shows what the screen's does: a town's, a hero's, a bonus's popup, the teams'
//!   dialog, an item's help; each box framed in the viewing player's colours ([`framed`]).

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::ui::{Item, Label, Shown, State};
use serde::Deserialize;

use super::advanced::{self, Fixed};
use super::{
    ADVANCED, AdvancedLook, BEGIN, Bonus, DIFFICULTIES, Entry, Heroes, LIST, MainHero, RANDOM,
    Record, Scenario,
};
use crate::message::MessageBox;

/// Its own look (the layout's `[scenario.informed]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InformedLook {
    /// The screen's corner over the map: the dialog's (18, 7) less the panel's in the screen.
    pub place: [i32; 2],
    /// The title over the players' panel, in place of the options' two lines.
    pub title: Label,
    /// A colour's flag (`{}` its letter).
    pub flag: String,
}

impl InformedLook {
    /// Every asset it names beside the screen's own: the colours' flags, by the options' letters.
    #[must_use]
    pub fn names(&self, options: &AdvancedLook) -> Vec<String> {
        (options.letters.chars())
            .map(|letter| self.flag.replace("{}", letter.encode_utf8(&mut [0; 4])))
            .collect()
    }
}

/// A player's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its name; none for a computer's (the options' word for one).
    pub name: Option<String>,
    /// Its town's faction as the game was begun; none for a player without one.
    pub town: Option<u8>,
    /// Its first hero's portrait, type and name; none for a player that began without one.
    pub hero: Option<(u8, u8, String)>,
    /// Its starting bonus.
    pub bonus: Bonus,
    /// Its handicap (0 none, 1 mild, 2 severe).
    pub handicap: u8,
}

/// What it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Informed {
    /// The title.
    pub title: String,
    /// The map's header: its name, description, size, marks, difficulty, who may play each colour and
    /// the teams.
    pub entry: Entry,
    /// Each colour's row, red first; none for a colour that is not in the game.
    pub rows: [Option<Row>; 8],
    /// The colour whose allies are named so.
    pub local: u8,
    /// The game's difficulty (0 easy to 4 impossible).
    pub difficulty: u8,
    /// The turn's duration (`turndur.txt`'s record).
    pub duration: u8,
    /// Whether the handicaps are named: a game of several humans.
    pub handicaps: bool,
    /// The victory's and the loss's words.
    pub victory: String,
    /// See [`Self::victory`].
    pub loss: String,
}

/// What the screen's own drawing takes of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Told {
    pub local: u8,
    pub victory: String,
    pub loss: String,
}

impl Scenario {
    /// The scenario information of a game under way made from this screen's layout, looks and texts
    /// (the shell's), as `look` places it, telling `informed`.
    #[must_use]
    pub fn informing(&self, look: &InformedLook, informed: Informed) -> Self {
        let Informed {
            title,
            mut entry,
            rows,
            local,
            difficulty,
            duration,
            handicaps,
            victory,
            loss,
        } = informed;
        let mut fixed = Fixed {
            names: Default::default(),
            records: [Record::NEW; 8],
            duration,
            flag: look.flag.clone(),
            handicaps,
        };
        entry.heroes = Heroes::default();
        entry.saved = None;
        for (c, (seat, row)) in entry.seats.iter_mut().zip(rows).enumerate() {
            // A colour not in the game has no row and no flag.
            let Some(row) = row else {
                *seat = super::Seat::default();
                continue;
            };
            seat.factions = row.town.map_or(0, |t| 1 << t.min(8));
            seat.random_town = row.town.is_none();
            (seat.generates, seat.random_hero) = (false, false);
            seat.main_hero = row.hero.as_ref().map(|&(portrait, hero_type, _)| MainHero {
                hero_type,
                portrait: Some(portrait),
            });
            entry.heroes.main_names[c] = row.hero.map(|(.., name)| name).unwrap_or_default();
            let computer = || self.texts.advanced.as_ref().map(|t| t.computer.clone());
            fixed.names[c] = row.name.or_else(computer).unwrap_or_default();
            fixed.records[c] = Record {
                bonus: row.bonus,
                handicap: row.handicap,
                ..Record::NEW
            };
        }
        let mut made = Self::new(
            self.dialog.clone(),
            (self.look.clone(), self.description.look().clone()),
            self.texts.clone(),
            alloc::vec![entry],
            self.bugs,
        );
        made.dialog.place = look.place;
        let gone = [LIST, ADVANCED, RANDOM, BEGIN, advanced::SUBTITLE];
        made.dialog.items.retain(|i| !gone.contains(&i.id()));
        for item in &mut made.dialog.items {
            if item.id() == advanced::TITLE {
                *item = Item::Label(Label {
                    id: advanced::TITLE,
                    ..look.title.clone()
                });
            }
        }
        made.shown.texts.insert(advanced::TITLE, title);
        for id in DIFFICULTIES {
            let state = self.shown.state(id);
            made.shown.states.insert(
                id,
                State {
                    disabled: true,
                    ..state
                },
            );
        }
        (made.difficulty, made.chosen) = (difficulty, true);
        made.informing = Some(Box::new(Told {
            local,
            victory,
            loss,
        }));
        made.advanced.iter_mut().for_each(|a| a.fix(fixed.clone()));
        made.selected = Some(0);
        made.select();
        made.toggle_advanced();
        made
    }

    /// Whether it is the scenario information of a game under way.
    #[must_use]
    pub const fn is_information(&self) -> bool {
        self.informing.is_some()
    }
}

/// What `boxed` shows with its frame's pieces (its first DEF's: `message::frame`) in `player`'s
/// colours: play keeps `dialgbox.def` loaded (`adventure_manager_start` 0x4071C8, its table
/// 0x65F4C4), and each message box gives that one copy the viewing player's colours
/// (`message_box_build` 0x4F6B49), so the popups, which give it none, come in them too; the screen's
/// own before a game come in the file's. *The original's before the first box of a game are the
/// file's blue still: a slip, the user's answer (MCL-Q560 (a), `MCL-QUIRK-137`).*
pub(super) fn framed(boxed: &MessageBox, player: u8) -> Shown {
    let mut shown = boxed.shown.clone();
    let of = |item: &Item| match item {
        Item::Def(d) => Some((d.id, d.def.clone())),
        _ => None,
    };
    let defs: Vec<_> = boxed.dialog.items.iter().filter_map(of).collect();
    let first = defs.first().map(|(_, def)| def);
    let pieces = defs.iter().filter(|(_, def)| Some(def) == first);
    shown.players.extend(pieces.map(|&(id, _)| (id, player)));
    shown
}
