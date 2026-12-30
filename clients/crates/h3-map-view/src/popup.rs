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
//!
//! Since E24 L3 (`docs/epics/E24-design-last.md` §9.30 on) every other right press of the adventure
//! screen: a tile's text and the panels' items' ([`text`]), a town's and a garrison's quick view
//! ([`towns`]), the hero list's and the town list's rows the heroes' and the towns' beside their row
//! ([`Stand::Row`]: `panel_right_click` 0x402E70).

pub mod pictures;
pub mod text;
pub mod towns;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;
use h3_protocol::wire::game::{GlanceAnswer, MonsterGlance};
use h3_ui::message::{self as boxes, MessageBox, MessageLayout};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Shown, State};
use serde::Deserialize;

use crate::creature::{plural, singular};
use crate::hover::{LAST_CREATURE, Tile, monster_text};
use crate::levels::Offer;
use crate::live::{HeroStatus, Stack, Status};
use crate::town::quick::QuickView;
use text::Help;
use towns::{GarrisonFacts, TownFacts};

/// The catalogue's keys a monster's popup shows beside its hint's (`map.hint.monster`), and the size
/// words of a hero's at level 1.
pub const KEYS: [&str; 15] = [
    "map.popup.count",
    "map.popup.thousands",
    "map.popup.flee",
    "map.popup.fight",
    "map.popup.join",
    "map.popup.join-for",
    "map.popup.word.0",
    "map.popup.word.1",
    "map.popup.word.2",
    "map.popup.word.3",
    "map.popup.word.4",
    "map.popup.word.5",
    "map.popup.word.6",
    "map.popup.word.7",
    "map.popup.word.8",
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

/// The column a list row's popup is centred on (0x402EFF: 508; kept on the screen).
const ROW: i32 = 508;

/// Where a popup stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    /// About the corner of the view's cell under the mouse (column, row).
    Cell([i32; 2]),
    /// Beside a list's row, by its middle's line on the screen: without the shadow
    /// (`hero_popup`'s and `town_popup`'s last argument 0, the dialog's flag 0x10 cleared).
    Row(i32),
}

impl Stand {
    /// The point a quick view is centred on.
    #[must_use]
    pub const fn point(self) -> [i32; 2] {
        match self {
            Self::Cell([c, r]) => [c.saturating_mul(TILE), r.saturating_mul(TILE)],
            Self::Row(y) => [ROW, y],
        }
    }
}

/// A popup asked of the host: the right press's millisecond, where it stands and what stands there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupAsked {
    /// The press's millisecond.
    pub at: u32,
    /// Where it stands.
    pub stand: Stand,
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
    /// A tile's text (E24 L3, [`text`]).
    Tile(TileOf),
    /// A town's quick view (E24 L3, [`towns`]).
    Town(TownOf),
    /// A map garrison's, by its object in the map's order.
    Garrison(usize),
    /// A panel's item's text.
    Help(Help),
    /// A level-up's offer's description.
    Skill(Offer),
    /// A message box's picture's text, by its type and subtype ([`pictures`]).
    Picture(u32, i32),
}

/// What tells a tile's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileOf {
    /// One the viewer has not explored.
    Unexplored,
    /// One the viewer explored: the hint's tile (`hint_tile` 0x40AFB0) and where it lies.
    Tile(Tile, [i32; 3]),
}

/// Whose town a popup shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TownOf {
    /// A town of the map, by its object in the map's order.
    Map(usize),
    /// The viewer's town at this place of the town list shown, by its entrance: the host's view is
    /// ahead of the one shown, and a town taken or lost since moves the places
    /// ([`crate::reach::TownAsked::door`]); none where its choice is not known, the place alone.
    Listed(usize, Option<Pos>),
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
    /// The mouse's point at the press.
    pub point: Option<[i32; 2]>,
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
    /// A text: a tile's (E24 L3), the tile's own facts ([`crate::hover::Facts`]') and whether it can
    /// be dug, or a panel's item's.
    Text {
        /// GENRLTXT 331 stands in it.
        diggable: bool,
    },
    /// A town's.
    Town(TownFacts),
    /// A map garrison's.
    Garrison(GarrisonFacts),
    /// A level-up's offer's description.
    Skill(Offer),
    /// A message box's picture's text, by its type and subtype ([`pictures`]).
    Picture(u32, i32),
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

/// A `[[popup]]` table as the harness writes it ([`Told::read_all`]).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    at: u32,
    cell: [i32; 2],
    #[serde(default)]
    point: Option<[i32; 2]>,
    monster: Option<[u32; 2]>,
    answer: Option<[u32; 2]>,
    hero: Option<HeroTable>,
    text: Option<TextTable>,
    town: Option<TownTable>,
    garrison: Option<GarrisonTable>,
    skill: Option<[u8; 2]>,
    picture: Option<(u32, i32)>,
}

impl HeroTable {
    fn facts(self) -> Option<Facts> {
        let Some(Status::Hero(status)) = Status::read(&self.window) else {
            return None;
        };
        ((1..=2).contains(&self.level) && self.owner < 8).then_some(Facts::Hero(HeroFacts {
            status,
            portrait: self.portrait,
            mana: self.mana,
            level: self.level,
            owner: self.owner,
        }))
    }
}

/// Its `text`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TextTable {
    diggable: bool,
}

/// Its `town`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TownTable {
    window: toml::Value,
    picture: u32,
    level: u8,
    owner: u8,
}

/// Its `garrison`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GarrisonTable {
    army: Vec<(u16, i32)>,
    level: u8,
}

impl TownTable {
    fn facts(self) -> Option<Facts> {
        let Some(Status::Town(status)) = Status::read(&self.window) else {
            return None;
        };
        (self.level <= towns::WHOLE && self.owner < 8).then_some(Facts::Town(TownFacts {
            quick: QuickView {
                status,
                picture: self.picture,
                owner: self.owner,
            },
            level: self.level,
        }))
    }
}

impl GarrisonTable {
    fn facts(self) -> Option<Facts> {
        let mut army = [None; 7];
        if self.level > towns::WHOLE || self.army.len() > army.len() {
            return None;
        }
        for (place, (creature, count)) in army.iter_mut().zip(self.army) {
            *place = Some(Stack { creature, count });
        }
        Some(Facts::Garrison(GarrisonFacts {
            army,
            level: self.level,
            colours: None,
        }))
    }
}

/// Its `hero`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeroTable {
    window: toml::Value,
    portrait: u8,
    mana: i32,
    level: u8,
    owner: u8,
}

impl Told {
    /// A live part's `[[popup]]` tables: `at = <ms>`, `cell = [column, row]` and either
    /// `monster = [creature, count]` with `answer = [0 flee, 1 fight, 2 join, 3 join for gold,
    /// the price]` under Visions, or `hero = { window = <its status window's table>, portrait,
    /// mana, level, owner }`; since E24 L3 with `point = [x, y]`, the mouse's, `text = { diggable
    /// }`, `town = { window = <its status window's table>, picture, level, owner }` or `garrison = {
    /// army = [[creature, count], ...], level }`, `skill = [skill, level]` or `picture = [type,
    /// subtype]`; none for anything else.
    #[must_use]
    pub fn read_all(value: &toml::Value) -> Option<Vec<Self>> {
        let tables: Vec<Table> = value.clone().try_into().unwrap_or_default();
        let told: Vec<Self> = tables.into_iter().filter_map(Self::of).collect();
        // Every table read, and one at least: the harness writes none for no popup.
        let all = value.as_array().is_some_and(|a| a.len() == told.len());
        (all && !told.is_empty()).then_some(told)
    }

    fn of(table: Table) -> Option<Self> {
        let answer = table.answer;
        let shows = [
            table.monster.map(|monster| monster_facts(monster, answer)),
            table.hero.map(HeroTable::facts),
            table.text.map(|text| {
                Some(Facts::Text {
                    diggable: text.diggable,
                })
            }),
            table.town.map(TownTable::facts),
            table.garrison.map(GarrisonTable::facts),
            (table.skill).map(|[skill, level]| Some(Facts::Skill(Offer { skill, level }))),
            (table.picture).map(|(kind, subtype)| Some(Facts::Picture(kind, subtype))),
        ];
        // One of them, and one alone.
        let mut shows = shows.into_iter().flatten();
        let facts = shows.next().flatten().filter(|_| shows.next().is_none())?;
        Some(Self {
            at: table.at,
            point: table.point,
            cell: table.cell,
            facts,
        })
    }
}

/// A `monster` with its `answer`.
fn monster_facts([creature, count]: [u32; 2], answer: Option<[u32; 2]>) -> Option<Facts> {
    let answer = match answer {
        None => None,
        Some([0, _]) => Some(GlanceAnswer::Flee),
        Some([1, _]) => Some(GlanceAnswer::Fight),
        Some([2, _]) => Some(GlanceAnswer::Join),
        Some([3, price]) => Some(GlanceAnswer::JoinForGold { price }),
        Some(_) => return None,
    };
    let glance = answer.map(|answer| MonsterGlance { count, answer });
    Some(Facts::Monster(creature, count, glance))
}

/// A popup's place, `size` its dialog's: its middle on `stand`'s point (a cell's corner, its tiles
/// from the screen's corner, 0x4166F6, 0x417378: not the view's own, (8, 8)), kept on the screen.
#[must_use]
pub fn place(stand: Stand, size: [i32; 2]) -> [i32; 2] {
    let along = |(point, size, last): (i32, i32, i32)| {
        let half = size / 2;
        point.min(last - half).max(half) - half
    };
    let point = stand.point();
    let [x, y] = [0, 1].map(|i: usize| (point[i], size[i], LAST[i]));
    [along(x), along(y)]
}

/// A quick view, `dialog` showing `shown`, placed at `stand`, without its shadow beside a row.
#[must_use]
pub fn about(mut dialog: Dialog, shown: Shown, stand: Stand) -> MessageBox {
    dialog.place = place(stand, dialog.shadow.unwrap_or_default());
    if matches!(stand, Stand::Row(_)) {
        dialog.shadow = None;
    }
    MessageBox { dialog, shown }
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
    stand: Stand,
) -> MessageBox {
    let size = dialog.shadow.unwrap_or_default();
    let mut dialog = dialog.clone();
    dialog.place = place(stand, size);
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
pub fn hero(dialog: &Dialog, shown: Shown, stand: Stand) -> MessageBox {
    about(dialog.clone(), shown, stand)
}

#[cfg(test)]
mod tests;
