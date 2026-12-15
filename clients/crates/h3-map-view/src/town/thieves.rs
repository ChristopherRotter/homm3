//! The Thieves' Guild's window (E24 M7 T6b3; `docs/epics/E24-design-m7.md` §7.41 to §7.43): the
//! window `thieves_guild_new` 0x5C8190 builds and `thieves_guild_fill` 0x5DDA10 fills for a
//! level, its hover (`thieves_guild_hint` 0x5C9710) and its right presses
//! (`thieves_guild_proc` 0x5C9930).
//!
//! - **The columns** ([`Facts::columns`]): the players in the game in colour order, each its
//!   picture by its colour and its header, the strips between them; the rest hidden. Every row's
//!   and part's name shows whatever the level: a level shows its rows' flags only.
//! - **A row's flags** ([`flags`]): the players' places sorted as `thieves_guild_rank_sort`
//!   0x5DF160 sorts their values over the eight colour slots (exchanges from the highest, a later
//!   greater value swapped in; a colour out of the game the lowest), each run of equal places one
//!   place across, its flags at the fill's offsets by the run's size, in the sort's order.
//! - **A column's parts** by the level: the best hero's small portrait (from 1), its skills (from
//!   2), the tactic line (from 3, every column), the best creature (from 4).
//! - **The hover** ([`Thieves::hover`]): the topmost shown item under the mouse (the kingdom bar's
//!   first), for an item other than the last named its text into the status bar: a skill's value
//!   its skill's name, a best hero its name, a best creature its plural name, Exit GENRLTXT 601,
//!   anything else (a flag, a name, the bar) the empty text.
//! - **A right press** ([`Thieves::press`]): a skill's value in any column its description held;
//!   the best hero or creature only in the viewer's own column, its screen or dialog held (the
//!   caller's: M6's hero screen, the creature dialog at (119, 20)); another's nothing.
//!
//! The facts are the caller's: the stills' from the original's kept guild, play's (T6b4) from the
//! engine's view. A best hero is shown by its own look where the engine names it, else its type's
//! (MCL-Q309 (b) since E09 T92b, (a) before: [`hero_look`]) and the tactic line by the view's human mark (MCL-Q310 (a): [`Tactic::of`]) until the engine tells
//! more. *Provisional* (M7's review list): the layout's format, the facts' shape, the ids of the
//! fill's id −1 items ([`id::NAMES`], [`id::TACTIC`], [`id::FLAG`]).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::HeroLooks;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Item, Shown, State};
use serde::Deserialize;

use super::hall::def_item;

/// The string catalogue's keys the window shows texts by (`clients/text/keys.toml`): the
/// columns' headers, the rows' and the parts' names (JKTEXT's records 16 to 35), the skills'
/// names (GENRLTXT 185), the tactic (ArrayTxt 169 to 172) and Exit's hover (GENRLTXT 601). A
/// skill's description is the hero screen's (`map.hero.box.primary`), its name the
/// `primary-skill` family's.
pub const KEYS: [&str; 6] = [
    "map.town.thieves-column",
    "map.town.thieves-row",
    "map.town.thieves-part",
    "map.town.thieves-skills",
    "map.town.thieves-tactic",
    "map.town.thieves-exit",
];

/// A primary skill's description (the hero screen's key, ArrayTxt 2 to 5 by its context).
pub const SKILL_DESCRIPTION: &str = "map.hero.box.primary";

/// The window's items' ids (the original's, `thieves_guild_new` and `thieves_guild_fill`; the
/// fill's id −1 items under ids of the client's own).
pub mod id {
    /// The background.
    pub const BACKGROUND: u16 = 0;
    /// The first column's skill values: Attack, then Defense, Power and Knowledge 9 or 10 on
    /// (1 + c, 10 + c, 20 + c, 30 + c for column c).
    pub const SKILLS: [u16; 4] = [1, 10, 20, 30];
    /// The status bar.
    pub const STATUS_BAR: u16 = 40;
    /// The status bar's text.
    pub const STATUS: u16 = 41;
    /// The first row's name (the others follow; [`super::ROWS`]).
    pub const ROW: u16 = 604;
    /// The first part's name ("Best Hero", then "Personality" and "Best Monster").
    pub const PART: u16 = 620;
    /// The first strip (the others follow).
    pub const STRIP: u16 = 700;
    /// The first column's best hero (the others follow).
    pub const HERO: u16 = 750;
    /// The first column's header (the others follow).
    pub const HEADER: u16 = 800;
    /// The first column's best creature (the others follow).
    pub const CREATURE: u16 = 850;
    /// The first column's picture (the others follow).
    pub const PICTURE: u16 = 900;
    /// The kingdom bar's last area.
    pub const LAST_AREA: u16 = 1015;
    /// The first column's skills' names (the client's own id for the fill's −1; the others
    /// follow).
    pub const NAMES: u16 = 3100;
    /// The first column's tactic line (the client's own id for the fill's −1; the others follow).
    pub const TACTIC: u16 = 3110;
    /// The first flag (the client's own id for the fill's −1; the others follow in their order).
    pub const FLAG: u16 = 3200;
    /// The end of the client's own ids.
    pub const OWN_END: u16 = 3300;
    /// Exit.
    pub const EXIT: u16 = 0x7800;
    /// The original's id −1.
    pub const NONE: u16 = 0xFFFF;
}

/// The colour slots the sort runs over.
pub const COLOURS: u8 = 8;
/// The rows' names (every row's, whatever the level).
pub const ROWS: u16 = 9;
/// The rows' contexts of `map.town.thieves-row`, in the original's order.
const ROW_CONTEXTS: [&str; 9] = [
    "towns",
    "heroes",
    "gold",
    "common",
    "rare",
    "obelisks",
    "artifacts",
    "army",
    "income",
];
/// The columns' contexts of `map.town.thieves-column` ("1st" to "8th").
const COLUMN_CONTEXTS: [&str; 8] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth",
];
/// The parts' contexts of `map.town.thieves-part`.
const PART_CONTEXTS: [&str; 3] = ["hero", "personality", "creature"];
/// The primary skills' contexts of [`SKILL_DESCRIPTION`].
const SKILL_CONTEXTS: [&str; 4] = ["attack", "defense", "power", "knowledge"];
/// The level from which a column shows its best hero, its skills, its tactic and its creature.
const HERO_LEVEL: u8 = 1;
const SKILLS_LEVEL: u8 = 2;
const TACTIC_LEVEL: u8 = 3;
const CREATURE_LEVEL: u8 = 4;
/// The most a skill shows.
const SKILL_MOST: u8 = 99;

/// The window's layout (`[thieves]` of `clients/map/layouts/town.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThievesLayout {
    /// The window's corner.
    pub place: [i32; 2],
    /// A column's step across.
    pub step: i32,
    /// The columns' pictures by colour (0x68A2D4: `PR<colour>.pcx`).
    pub columns: Vec<String>,
    /// The flags' DEF (`itgflags.def`, its frame the colour).
    pub flag: String,
    /// A flag's size.
    pub flag_size: [i32; 2],
    /// The first row's first place's corner.
    pub flag_at: [i32; 2],
    /// A place's step across and a row's down.
    pub flag_step: [i32; 2],
    /// The flags' offsets in a place by the run's size (1 to 8), in the run's order.
    pub runs: Vec<Vec<[i32; 2]>>,
    /// The window's own items in the constructor's order (the strips, headers and rows' names
    /// repeated).
    pub items: Vec<Item>,
    /// A column's items in the fill's order, the first column's.
    pub column: Vec<Item>,
}

impl ThievesLayout {
    /// The layout with each entry's `repeat` made into its copies.
    #[must_use]
    pub fn expanded(self) -> Self {
        let items = Dialog {
            place: self.place,
            shadow: None,
            items: self.items,
        }
        .expanded()
        .items;
        Self { items, ..self }
    }
}

/// A column's tactic line (ArrayTxt 169 + the player's `ai_type`, +0x34).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tactic {
    /// A computer's Warrior.
    Warrior,
    /// A computer's Builder.
    Builder,
    /// A computer's Explorer.
    Explorer,
    /// A human.
    Human,
}

impl Tactic {
    /// Every tactic by its `ai_type`.
    pub const ALL: [Self; 4] = [Self::Warrior, Self::Builder, Self::Explorer, Self::Human];

    /// The line a player shows until the engine tells the computer's (MCL-Q310 (a),
    /// `TWN-STUB-18`): a human's, none for a computer's.
    #[must_use]
    pub const fn of(human: bool) -> Option<Self> {
        if human { Some(Self::Human) } else { None }
    }

    /// The tactic's context of `map.town.thieves-tactic`.
    const fn context(self) -> &'static str {
        match self {
            Self::Warrior => "warrior",
            Self::Builder => "builder",
            Self::Explorer => "explorer",
            Self::Human => "human",
        }
    }
}

/// A column's best hero as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hero {
    /// Its small portrait (`hps*.pcx`).
    pub portrait: String,
    /// Its name (the hover's).
    pub name: String,
    /// From level 2 its four primary skills.
    pub skills: Option<[u8; 4]>,
}

/// A column: a player in the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    /// Its colour.
    pub colour: u8,
    /// From level 1 its best hero.
    pub hero: Option<Hero>,
    /// From level 3 its tactic line; none: an empty line.
    pub tactic: Option<Tactic>,
    /// From level 4 its best creature's original number.
    pub creature: Option<u16>,
}

/// What the window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The viewing player (the background's colours; its own column's presses).
    pub viewer: u8,
    /// The level (0 to 5; the Den's everything).
    pub level: u8,
    /// The players in the game in colour order.
    pub columns: Vec<Column>,
    /// The rows the level shows, in the original's order: each column's place (0 the first).
    pub rows: Vec<Vec<u8>>,
}

/// The small portrait and the name of a best hero of type `hero_type`, the guild naming `hero`
/// where it has a look of its own (MCL-Q309 (b), E09 T92b): that hero's own look over its type's
/// (`HeroLooks::of`, the original's), else the map's look of its type over the type's own
/// (`looks.types`, MCL-Q309 (a)); the portrait by its number in `portraits` (`[map.lists]`'s),
/// the name the type's (`hero.<type>`) where the looks give none. None when the portrait is not
/// there.
#[must_use]
pub fn hero_look(
    looks: &HeroLooks,
    (hero, hero_type): (Option<u16>, u16),
    portraits: &[String],
    texts: &Catalogue,
) -> Option<(String, String)> {
    let look = match hero {
        Some(hero) => looks.of(hero, hero_type),
        None => (looks.types.iter())
            .find(|l| l.hero_type == hero_type)
            .map(|l| l.look.clone())
            .unwrap_or_default(),
    };
    let portrait = portraits.get(look.portrait.map_or(usize::from(hero_type), usize::from))?;
    let name = look.name.unwrap_or_else(|| {
        texts
            .known(&format!("hero.{hero_type}"), &Args::new())
            .unwrap_or_default()
    });
    Some((portrait.clone(), name))
}

/// A flag of a row: its place across (the run's number), its offset's number in the run, the
/// run's size and the colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag {
    /// The place across, from 0.
    pub place: usize,
    /// Its number in its run.
    pub at: usize,
    /// The run's size.
    pub run: usize,
    /// The colour (the flag's frame).
    pub colour: u8,
}

/// A row's flags in their drawing order (`thieves_guild_rank_sort` 0x5DF160, then the fill's
/// runs): `places` each column's place, `columns` their colours. The sort runs over the eight
/// colour slots, each valued by its place (a lower place the greater) or, out of the game, the
/// lowest; from the first, each later slot whose value is greater exchanged in. Then each run of
/// equal values of the players in the game is one place across.
#[must_use]
pub fn flags(columns: &[u8], places: &[u8]) -> Vec<Flag> {
    let mut slots: Vec<(i32, u8)> = (0..COLOURS)
        .map(|colour| {
            let value = (columns.iter().position(|&c| c == colour))
                .and_then(|k| places.get(k))
                .map_or(i32::MIN, |&p| -i32::from(p));
            (value, colour)
        })
        .collect();
    for i in 0..slots.len() {
        for j in i + 1..slots.len() {
            if slots[j].0 > slots[i].0 {
                slots.swap(i, j);
            }
        }
    }
    let shown: Vec<(i32, u8)> = slots.into_iter().filter(|s| s.0 != i32::MIN).collect();
    let mut out = Vec::new();
    for (place, run) in shown.chunk_by(|a, b| a.0 == b.0).enumerate() {
        out.extend(run.iter().enumerate().map(|(at, &(_, colour))| Flag {
            place,
            at,
            run: run.len(),
            colour,
        }));
    }
    out
}

/// What a right press shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shows {
    /// A primary skill's description held (0 Attack to 3 Knowledge; [`skill_text`]).
    Skill(u8),
    /// The viewer's best hero's screen held (the column's).
    Hero(usize),
    /// The viewer's best creature's dialog held (the column's).
    Creature(usize),
}

/// The description a press on a skill's value shows (ArrayTxt 2 to 5).
#[must_use]
pub fn skill_text(skill: u8, texts: &Catalogue) -> String {
    let context = SKILL_CONTEXTS
        .get(usize::from(skill))
        .copied()
        .unwrap_or_default();
    texts.text(SKILL_DESCRIPTION, &Args::new().context(context))
}

/// The window open: its dialog and what its items show, the item the hover last named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thieves {
    /// The dialog.
    pub dialog: Dialog,
    /// What its items show.
    pub shown: Shown,
    /// The item the hover last named (the window manager's +0x3C; the fill's −1 items as one).
    last: Option<u16>,
}

/// `item` moved `dx` across, its id `add` on.
fn shifted(item: &Item, dx: i32, add: u16) -> Item {
    let mut item = item.clone();
    match &mut item {
        Item::Picture(p) => (p.id, p.at[0]) = (p.id + add, p.at[0] + dx),
        Item::Label(l) => (l.id, l.at[0]) = (l.id + add, l.at[0] + dx),
        Item::Def(d) => (d.id, d.at[0]) = (d.id + add, d.at[0] + dx),
        Item::Button(b) => (b.id, b.at[0]) = (b.id + add, b.at[0] + dx),
        Item::Text(t) => (t.id, t.at[0]) = (t.id + add, t.at[0] + dx),
        Item::Area(a) => (a.id, a.at[0]) = (a.id + add, a.at[0] + dx),
    }
    item
}

/// Whether `id` is one of the client's own ids for the fill's id −1 items.
#[must_use]
pub const fn is_none(id: u16) -> bool {
    id >= id::NAMES && id < id::OWN_END
}

impl Thieves {
    /// The window of `facts` as `thieves_guild_new` and `thieves_guild_fill` build it from
    /// `layout` with the texts of `texts` (the creatures' frames `creature_frame` on from their
    /// numbers): the background in the viewer's colours, the columns, the flags, the parts, the
    /// status text empty.
    #[must_use]
    pub fn open(
        layout: &ThievesLayout,
        (facts, creature_frame): (&Facts, u32),
        texts: &Catalogue,
    ) -> Self {
        let mut items = layout.items.clone();
        let mut shown = Shown::default();
        shown.players.insert(id::BACKGROUND, facts.viewer);
        shown.texts.insert(id::STATUS, String::new());
        let hidden = State {
            hidden: true,
            ..State::default()
        };
        let n = u16::try_from(facts.columns.len()).unwrap_or(u16::MAX);
        // The strips' frames, the hidden columns (n − 1 strips).
        for k in 0..u16::from(COLOURS) - 1 {
            shown.frames.insert(id::STRIP + k, u32::from(k));
            if k + 1 >= n {
                shown.states.insert(id::STRIP + k, hidden);
            }
        }
        for (k, context) in (0..).zip(COLUMN_CONTEXTS) {
            let text = texts.text("map.town.thieves-column", &Args::new().context(context));
            shown.texts.insert(id::HEADER + k, text);
            if k >= n {
                shown.states.insert(id::HEADER + k, hidden);
                shown.states.insert(id::PICTURE + k, hidden);
            }
        }
        for (k, context) in (0..).zip(ROW_CONTEXTS) {
            let text = texts.text("map.town.thieves-row", &Args::new().context(context));
            shown.texts.insert(id::ROW + k, text);
        }
        for (k, context) in (0..).zip(PART_CONTEXTS) {
            let text = texts.text("map.town.thieves-part", &Args::new().context(context));
            shown.texts.insert(id::PART + k, text);
        }
        // The flags, row by row.
        let colours: Vec<u8> = facts.columns.iter().map(|c| c.colour).collect();
        let mut flag = id::FLAG;
        for (row, places) in (0..).zip(&facts.rows) {
            for f in flags(&colours, places) {
                let [dx, dy] = (layout.runs.get(f.run - 1))
                    .and_then(|run| run.get(f.at))
                    .copied()
                    .unwrap_or_default();
                let place = i32::try_from(f.place).unwrap_or(0);
                let at = [
                    layout.flag_at[0] + layout.flag_step[0] * place + dx,
                    layout.flag_at[1] + layout.flag_step[1] * row + dy,
                ];
                items.push(def_item(
                    flag,
                    &layout.flag,
                    (at, layout.flag_size),
                    u32::from(f.colour),
                ));
                flag += 1;
            }
        }
        // The columns' parts.
        let names = texts.text("map.town.thieves-skills", &Args::new());
        for (c, column) in (0..).zip(&facts.columns) {
            if let Some(picture) = layout.columns.get(usize::from(column.colour)) {
                shown.pictures.insert(id::PICTURE + c, picture.clone());
            }
            let dx = layout.step * i32::from(c);
            let hero = column.hero.as_ref().filter(|_| facts.level >= HERO_LEVEL);
            let skills = hero
                .and_then(|h| h.skills)
                .filter(|_| facts.level >= SKILLS_LEVEL);
            for item in &layout.column {
                let id = item.id();
                let wanted = match id {
                    id::HERO => hero.is_some(),
                    id::NAMES => skills.is_some(),
                    id::TACTIC => facts.level >= TACTIC_LEVEL,
                    id::CREATURE => column.creature.is_some() && facts.level >= CREATURE_LEVEL,
                    _ => id::SKILLS.contains(&id) && skills.is_some(),
                };
                if !wanted {
                    continue;
                }
                let moved = shifted(item, dx, c);
                let at = moved.id();
                match id {
                    id::HERO => {
                        let portrait = hero.map(|h| h.portrait.clone()).unwrap_or_default();
                        shown.pictures.insert(at, portrait);
                    }
                    id::NAMES => {
                        shown.texts.insert(at, names.clone());
                    }
                    id::TACTIC => {
                        let text = column.tactic.map_or_else(String::new, |t| {
                            texts.text("map.town.thieves-tactic", &Args::new().context(t.context()))
                        });
                        shown.texts.insert(at, text);
                    }
                    id::CREATURE => {
                        let number = column.creature.unwrap_or_default();
                        shown.frames.insert(at, u32::from(number) + creature_frame);
                    }
                    _ => {
                        let k = id::SKILLS.iter().position(|&s| s == id).unwrap_or(0);
                        let value = skills
                            .and_then(|s| s.get(k).copied())
                            .unwrap_or(0)
                            .min(SKILL_MOST);
                        shown.texts.insert(at, format!("{value}"));
                    }
                }
                items.push(moved);
            }
        }
        Self {
            dialog: Dialog {
                place: layout.place,
                shadow: None,
                items,
            },
            shown,
            last: None,
        }
    }

    /// The item under `point`: the topmost shown one of `bar`'s items (the kingdom bar, added
    /// after the window's; the client's own wide amounts past its last area left out), then of
    /// the window's, whose area holds it (`ItemAtPosition`).
    #[must_use]
    pub fn under(&self, bar: &Dialog, point: [i32; 2]) -> Option<u16> {
        let holds = |dialog: &Dialog, item: &Item| {
            let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
            item.area().is_some_and(|([left, top], [w, h])| {
                (left..left + w).contains(&x) && (top..top + h).contains(&y)
            })
        };
        let in_bar = (bar.items.iter().rev())
            .filter(|item| item.id() <= id::LAST_AREA)
            .find(|item| holds(bar, item));
        in_bar
            .or_else(|| {
                (self.dialog.items.iter().rev())
                    .filter(|item| !self.shown.state(item.id()).hidden)
                    .find(|item| holds(&self.dialog, item))
            })
            .map(Item::id)
    }

    /// The column of a skill's `item` and its skill (0 Attack to 3 Knowledge).
    #[must_use]
    pub fn skill_of(item: u16) -> Option<(u16, u8)> {
        (0..).zip(id::SKILLS).find_map(|(k, first)| {
            (first..first + u16::from(COLOURS))
                .contains(&item)
                .then(|| (item - first, k))
        })
    }

    /// The column of a best hero's or a best creature's `item` by its first id `first`.
    fn column_of(item: u16, first: u16) -> Option<usize> {
        (first..first + u16::from(COLOURS))
            .contains(&item)
            .then(|| usize::from(item - first))
    }

    /// The mouse moved to `point` (`thieves_guild_hint`): for an item other than the last named
    /// its text into the status bar; whether the text was set.
    pub fn hover(
        &mut self,
        (bar, point): (&Dialog, [i32; 2]),
        facts: &Facts,
        texts: &Catalogue,
    ) -> bool {
        let Some(item) = self.under(bar, point) else {
            return false;
        };
        let named = if is_none(item) { id::NONE } else { item };
        if self.last == Some(named) {
            return false;
        }
        self.last = Some(named);
        let text = text(item, facts, texts);
        self.shown.texts.insert(id::STATUS, text);
        true
    }

    /// What a right press at `point` shows (`thieves_guild_proc`): a skill's value its
    /// description; a best hero or creature of the viewer's own column its screen or dialog;
    /// anything else nothing.
    #[must_use]
    pub fn press(&self, (bar, point): (&Dialog, [i32; 2]), facts: &Facts) -> Option<Shows> {
        let item = self.under(bar, point)?;
        if let Some((_, skill)) = Self::skill_of(item) {
            return Some(Shows::Skill(skill));
        }
        let own = |c: usize| {
            facts
                .columns
                .get(c)
                .is_some_and(|column| column.colour == facts.viewer)
        };
        if let Some(c) = Self::column_of(item, id::HERO).filter(|&c| own(c)) {
            return Some(Shows::Hero(c));
        }
        Self::column_of(item, id::CREATURE)
            .filter(|&c| own(c))
            .map(Shows::Creature)
    }

    /// The status bar's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.shown.texts.get(&id::STATUS).map_or("", String::as_str)
    }
}

/// The status text of a shown `item` (`thieves_guild_hint`): a skill's value its skill's name,
/// a best hero its name, a best creature its plural name, Exit GENRLTXT 601, any other nothing.
#[must_use]
pub fn text(item: u16, facts: &Facts, texts: &Catalogue) -> String {
    if item == id::EXIT {
        return texts.text("map.town.thieves-exit", &Args::new());
    }
    if let Some((_, skill)) = Thieves::skill_of(item) {
        return texts
            .known(&format!("primary-skill.{skill}"), &Args::new())
            .unwrap_or_default();
    }
    if let Some(c) = Thieves::column_of(item, id::HERO) {
        return (facts.columns.get(c))
            .and_then(|column| column.hero.as_ref())
            .map(|hero| hero.name.clone())
            .unwrap_or_default();
    }
    (Thieves::column_of(item, id::CREATURE))
        .and_then(|c| facts.columns.get(c))
        .and_then(|column| column.creature)
        .map(|number| crate::creature::plural(texts, number))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
