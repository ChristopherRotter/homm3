//! What a right press on the map shows while the button is held (E24 M6 T9, *provisional* names;
//! `docs/epics/E24-design-m6.md` §6.58): a wandering monster's popup (`monster_popup` 0x417150,
//! its dialog `monster_quick_view_create` 0x52F8C0) and a hero's (`hero_popup` 0x416590, its
//! dialog the quick view, `hero_displayed_army` 0x52EAD0), asked by [`crate::timeline`] of the
//! tile under the mouse (`tile_click_path` 0x40A5D0's right branch, 0x40A703 to 0x40A85C), on
//! any player's turn.
//!
//! - **A monster's:** a framed box of 256 × 256 in the frame's own colours, the creature's
//!   portrait and its count's word with the plural, whatever the count; with the Visions of the
//!   viewer's selected hero in reach ([`MonsterGlance`]) the number (from 1000 in thousands), one
//!   creature's name the singular, and its answer to that hero (GENRLTXT 244 to 247).
//! - **A hero's:** the quick view the hero screen's list and the town screen's portraits hold
//!   ([`crate::status::hero_quick_view`]), at level 2 (the numbers and the facts) for a hero of the
//!   viewer's team or in the reach of an own hero's Advanced Visions, else at level 1 (the words
//!   alone).
//!
//! Each is centred on the pressed cell's corner ([`place`]). What each shows is the host's: a
//! recording's `[[popup]]` tables ([`Facts`]), play's the engine's.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_protocol::wire::game::{GlanceAnswer, MonsterGlance};
use h3_ui::message::{self as boxes, MessageBox, MessageLayout};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Shown, State};

use crate::creature::{plural, singular};
use crate::hover::{LAST_CREATURE, monster_text};
use crate::live::{HeroStatus, Status};

/// The catalogue's keys a monster's popup shows beside its hint's (`map.hint.monster`).
pub const KEYS: [&str; 6] = [
    "map.popup.count",
    "map.popup.thousands",
    "map.popup.flee",
    "map.popup.fight",
    "map.popup.join",
    "map.popup.join-for",
];

/// The layout's `monster_quick_view`'s items: the creature's portrait, its line and its answer
/// (the original gives both lines the id 1001).
pub mod id {
    /// The creature's portrait (`TwCrPort.def`).
    pub const PORTRAIT: u16 = 1000;
    /// Its count and name.
    pub const NAME: u16 = 1001;
    /// Its answer under Visions; hidden without.
    pub const ANSWER: u16 = 1002;
}

/// A tile's side on the screen, and the screen's last column and row (0x31F, 0x257).
const TILE: i32 = 32;
const LAST: [i32; 2] = [799, 599];
/// A creature's frame in `TwCrPort.def`: its number and this (0x52F9AA).
const FIRST_FRAME: u32 = 2;
/// The count from which the popup shows thousands (0x3E8).
const THOUSAND: u32 = 1000;

/// A popup asked of the host: the right press's millisecond, the view's cell under the mouse
/// (column, row) and what stands there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupAsked {
    /// The press's millisecond.
    pub at: u32,
    /// The view's cell under the mouse.
    pub cell: [i32; 2],
    /// The viewer's selected hero, by its record's index: whose Visions tell of a monster
    /// (`monster_popup` 0x4171A1, the screen player's +0x4); none without one.
    pub selected: Option<u8>,
    /// Whose popup.
    pub of: PopupOf,
}

/// Whose popup a right press asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupOf {
    /// A wandering monster's.
    Monster {
        /// Its tile.
        tile: [i32; 3],
        /// Its creature, by its original number.
        creature: u32,
        /// Its count as the map's facts have it (in play the first of its word's).
        count: u32,
    },
    /// A hero's, by its record's index.
    Hero(u8),
}

/// A popup the host gave: of the press at `asked`, shown from `at` on (the press's millisecond
/// but where a server's answer came later); none laid out: nothing shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Popup {
    /// The press's millisecond ([`PopupAsked::at`]).
    pub asked: u32,
    /// The millisecond it shows from.
    pub at: u32,
    /// Its dialog laid out.
    pub laid: Option<Arc<MessageBox>>,
}

/// A comparison's `[[popup]]` table (`h3map.py`'s `popup_toml`): what the popup shown at `at`
/// was built of, read from the original's memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// The press's millisecond.
    pub at: u32,
    /// The view's cell under the mouse (the manager's +0xEC, +0xF0).
    pub cell: [i32; 2],
    /// What it shows.
    pub facts: Facts,
}

/// What a popup shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Facts {
    /// A monster's: the creature's original number, its count, and under Visions what they tell.
    Monster(u32, u32, Option<MonsterGlance>),
    /// A hero's.
    Hero(HeroFacts),
}

/// What a hero's popup shows in a comparison: its window's facts, its army as the popup's items
/// show it, one stack after another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroFacts {
    /// Its type, skills, morale, luck and army (the last three nothing's at level 1).
    pub status: HeroStatus,
    /// Its portrait (a hero record's, +0x34).
    pub portrait: u8,
    /// Its spell points.
    pub mana: i32,
    /// The popup's level, 1 or 2.
    pub level: u8,
    /// Its owner's colour.
    pub owner: u8,
}

impl Told {
    /// A live part's `[[popup]]` tables: `at = <ms>`, `cell = [column, row]` and either `monster = [creature, count]`
    /// with `answer = [0 flee, 1 fight, 2 join, 3 join for gold, the price]` under Visions, or
    /// `hero = <its window's table>` with `portrait`, `mana`, `level` and `owner`; none for
    /// anything else.
    #[must_use]
    pub fn read_all(value: &toml::Value) -> Option<Vec<Self>> {
        value.as_array()?.iter().map(Self::read).collect()
    }

    fn read(value: &toml::Value) -> Option<Self> {
        let table = value.as_table()?;
        let number = |v: &toml::Value| u32::try_from(v.as_integer()?).ok();
        let byte = |key: &str| u8::try_from(table.get(key)?.as_integer()?).ok();
        let pair = |v: &toml::Value| match v.as_array()?.as_slice() {
            [a, b] => Some([number(a)?, number(b)?]),
            _ => None,
        };
        let facts = match table.get("monster") {
            Some(monster) => {
                let [creature, count] = pair(monster)?;
                let glance = match table.get("answer") {
                    None => None,
                    Some(answer) => Some(MonsterGlance {
                        count,
                        answer: match pair(answer)? {
                            [0, _] => GlanceAnswer::Flee,
                            [1, _] => GlanceAnswer::Fight,
                            [2, _] => GlanceAnswer::Join,
                            [3, price] => GlanceAnswer::JoinForGold { price },
                            _ => return None,
                        },
                    }),
                };
                Facts::Monster(creature, count, glance)
            }
            None => {
                let Some(Status::Hero(status)) = Status::read(table.get("hero")?) else {
                    return None;
                };
                Facts::Hero(HeroFacts {
                    status,
                    portrait: byte("portrait")?,
                    mana: i32::try_from(table.get("mana")?.as_integer()?).ok()?,
                    level: byte("level").filter(|l| (1..=2).contains(l))?,
                    owner: byte("owner").filter(|&o| o < 8)?,
                })
            }
        };
        let [column, row] = pair(table.get("cell")?)?;
        Some(Self {
            at: number(table.get("at")?)?,
            cell: [i32::try_from(column).ok()?, i32::try_from(row).ok()?],
            facts,
        })
    }
}

/// A popup's place, `size` its dialog's: its middle on the cell's corner, `cell` tiles from the
/// screen's (0x4166F6, 0x417378: not the view's own corner, (8, 8)), kept on the screen.
#[must_use]
pub fn place(cell: [i32; 2], size: [i32; 2]) -> [i32; 2] {
    let along = |(cell, size, last): (i32, i32, i32)| {
        let half = size / 2;
        cell.saturating_mul(TILE).min(last - half).max(half) - half
    };
    let [x, y] = [0, 1].map(|i: usize| (cell[i], size[i], LAST[i]));
    [along(x), along(y)]
}

/// A monster's popup: `dialog` the layout's `monster_quick_view`, its frame `message`'s, its
/// `creature` by its original number, its `count` the map's facts', `glance` what the selected
/// hero's Visions tell of it.
#[must_use]
pub fn monster(
    (dialog, message): (&Dialog, &MessageLayout),
    texts: &Catalogue,
    (creature, count): (u32, u32),
    glance: Option<&MonsterGlance>,
    cell: [i32; 2],
) -> MessageBox {
    let size = dialog.shadow.unwrap_or_default();
    let mut dialog = dialog.clone();
    dialog.place = place(cell, size);
    let frame = boxes::frame((&message.background, &message.frame), size.map(i64::from));
    dialog.items.splice(0..0, frame);
    let mut shown = Shown::default();
    let portrait = creature.saturating_add(FIRST_FRAME);
    shown.frames.insert(id::PORTRAIT, portrait);
    match glance {
        Some(glance) => {
            shown
                .texts
                .insert(id::NAME, counted(texts, creature, glance.count));
            shown.texts.insert(id::ANSWER, answer(texts, glance.answer));
        }
        None => {
            shown
                .texts
                .insert(id::NAME, monster_text(texts, creature, count));
            let hidden = State {
                hidden: true,
                ..State::default()
            };
            shown.states.insert(id::ANSWER, hidden);
        }
    }
    MessageBox { dialog, shown }
}

/// Creature `creature`'s line under Visions: its number, from [`THOUSAND`] in thousands, and its
/// name, one creature's the singular (0x52FA1F).
fn counted(texts: &Catalogue, creature: u32, count: u32) -> String {
    let name = match u16::try_from(creature) {
        Ok(number) if creature <= LAST_CREATURE => {
            if count == 1 {
                singular(texts, number)
            } else {
                plural(texts, number)
            }
        }
        _ => String::new(),
    };
    let args = Args::new().text("creature", &name);
    if count < THOUSAND {
        texts.text("map.popup.count", &args.number("number", i64::from(count)))
    } else {
        let thousands = i64::from(count / THOUSAND);
        texts.text("map.popup.thousands", &args.number("thousands", thousands))
    }
}

/// A monster's answer's line (0x52FB90: GENRLTXT 246, 247, 244, and 245 with the price).
fn answer(texts: &Catalogue, answer: GlanceAnswer) -> String {
    match answer {
        GlanceAnswer::Flee => texts.text("map.popup.flee", &Args::new()),
        GlanceAnswer::Fight => texts.text("map.popup.fight", &Args::new()),
        GlanceAnswer::Join => texts.text("map.popup.join", &Args::new()),
        GlanceAnswer::JoinForGold { price } => texts.text(
            "map.popup.join-for",
            &Args::new().number("price", i64::from(price)),
        ),
    }
}

/// A hero's popup: `dialog` the layout's `hero_quick_view`, `shown` what its items show
/// ([`crate::status::hero_quick_view`]).
#[must_use]
pub fn hero(dialog: &Dialog, shown: Shown, cell: [i32; 2]) -> MessageBox {
    let mut dialog = dialog.clone();
    dialog.place = place(cell, dialog.shadow.unwrap_or_default());
    MessageBox { dialog, shown }
}

#[cfg(test)]
mod tests;
