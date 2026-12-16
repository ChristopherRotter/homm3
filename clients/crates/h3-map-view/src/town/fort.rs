//! The fort's window (E24 M7 T5c1; `docs/epics/E24-design-m7.md` §7.31 to §7.33): the window a
//! press on the town's Fort, Citadel or Castle opens (`fort_dialog_create` 0x5D86F0,
//! `fort_dialog_fill` 0x5DD390, `fort_dialog_hover` 0x5DCBF0, `fort_dialog_proc` 0x5DCF80) as its
//! opening draws it, its hover and what a press hires.
//!
//! - **The rows** ([`Row`]): a creature level's each, the seventh in the middle, an eighth for a
//!   Dungeon's Portal of Summoning holding a creature; a level's creature the upgrade once its
//!   upgraded dwelling was ever built; its picture, name, plural and stats whatever its dwelling,
//!   its count ("Available:  n") and growth only once its dwelling was ever built ([`rows`]).
//! - **The items** ([`Fort::open`]): the layout's (`[fort]`), in the constructor's order (each kind
//!   of item row after row; the Portal's creature first among the creatures), their ids the
//!   original's (the no-id ones the shared 65535).
//! - **The hover** ([`Fort::hover`]): the topmost item under the mouse (the kingdom bar's first),
//!   its text into the status bar once an item: a label its CastInfo line, a built row's area
//!   "Recruit %s", Exit "Exit %s", the resource bar's Help texts, any other nothing.
//! - **A press** ([`Fort::hires`]): a row's area or label, left or right alike (the window's
//!   switch never tests the button), hires its row when its dwelling was ever built or it is the
//!   Portal's.
//!
//! The facts are the caller's: the stills' from the engine's begun game, play's (M7 T5d) from the
//! view. *Provisional* (M7's review list): the layout's format, the facts' shape.

use alloc::string::String;
use alloc::vec::Vec;

use h3_content::CreatureTypeId;
use h3_game::GameRuleset;
use h3_protocol::wire::game::{TownBuildings, TownScreen};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Def, Dialog, Item, Picture, Shown};
use h3_view::tables::Tables;
use serde::Deserialize;

use super::growth::{self, FACTION_KEYS};
use super::hall::{self, Place, TextArt, def_item};
use super::hover::resource_hint;

/// The string catalogue's keys the window shows texts by (`clients/text/keys.toml`; the title is
/// [`growth::KEYS`]' `map.town.fort-name`, the count [`super::dwelling::KEYS`]' `map.town.available`,
/// the buildings' names [`hall::name`]'s, the plurals the `creature` family's).
pub const KEYS: [&str; 7] = [
    "map.town.fort-label",
    "map.town.fort-hint",
    "map.town.fort-exit",
    "map.town.fort-recruit",
    "map.town.fort-recruit-word",
    "map.town.fort-value",
    "map.town.fort-damage-high",
];

/// The six lines' kinds by place (the labels' contexts, CastInfo's lines'): attack, defense,
/// damage, health, speed, growth.
const LINES: [&str; 6] = ["attack", "defense", "damage", "health", "speed", "growth"];

/// The window's items' ids (the original's, `fort_dialog_create`).
pub mod id {
    /// The background and the title (both 0).
    pub const BACKGROUND: u16 = 0;
    /// A row's dwelling picture, plus the row.
    pub const PICTURE: u16 = 1;
    /// A row's building's name.
    pub const NAME: u16 = 9;
    /// A row's area.
    pub const AREA: u16 = 17;
    /// A row's creature's plural.
    pub const PLURAL: u16 = 25;
    /// A row's count.
    pub const COUNT: u16 = 33;
    /// A row's six values by line (attack, defense, damage, health, speed, growth), plus the row.
    pub const VALUES: [u16; 6] = [41, 49, 105, 113, 121, 129];
    /// A row's six labels by line, plus the row.
    pub const LABELS: [u16; 6] = [57, 65, 73, 81, 89, 97];
    /// The first label.
    pub const FIRST_LABEL: u16 = 57;
    /// The last label.
    pub const LAST_LABEL: u16 = 104;
    /// The status bar.
    pub const STATUS_BAR: u16 = 137;
    /// The status bar's text.
    pub const STATUS: u16 = 138;
    /// Exit.
    pub const EXIT: u16 = 0x7800;
    /// The items the original gives no id.
    pub const NONE: u16 = 65_535;
    /// The kingdom bar's first amount (its date and areas follow, `crate::panels::id`).
    pub const AMOUNTS: u16 = 1001;
    /// Its first area.
    pub const AREAS: u16 = 1009;
    /// Its last area.
    pub const LAST_AREA: u16 = 1015;
}

/// The most rows (the seven levels and the Portal's).
pub const ROWS: usize = 8;
/// The creature levels.
const LEVELS: u8 = 7;
/// The first dwelling; the seven follow, then their upgrades (`fort_dialog_fill`'s reading of the
/// ever-built set by the original's ids, the rows' layout).
const DWELLING: u8 = 30;
/// The Fort, the Citadel and the Castle (the title the standing one's).
const FORT: u8 = 7;
/// The Citadel.
const CITADEL: u8 = 8;
/// The Castle.
const CASTLE: u8 = 9;
/// The creature's group the rows show (standing) and its first frame (`fort_dialog_create`'s
/// DEFs, flags 0x12, stepped by the frame clock: T5c2's).
const STANDING: u32 = 2;

/// The window's layout (`[fort]` of `clients/map/layouts/town.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FortLayout {
    /// The window's corner.
    pub place: [i32; 2],
    /// The background by the row count less seven (`TPCastl7.pcx`, `TPCastl8.pcx`).
    pub backgrounds: Vec<String>,
    /// The seven rows' corners.
    pub rows: Vec<[i32; 2]>,
    /// With eight rows the seventh's corner and the Portal's.
    pub eight: Vec<[i32; 2]>,
    /// The creatures' backgrounds by their town (`fort_creature_backgrounds` 0x68A2F8).
    pub creature_backgrounds: Vec<String>,
    /// The window's own items: the background and the title first (the rows' go after them),
    /// then the status bar, its text and Exit.
    pub items: Vec<Item>,
    /// A row's items.
    pub row: RowArt,
}

/// A row's items, each from the row's corner.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowArt {
    /// The stats' icons (`TPCaInfo.pcx`).
    pub info: String,
    /// Its place.
    pub info_at: Place,
    /// The creature's background's place.
    pub background: Place,
    /// The building's name.
    pub name: TextArt,
    /// The count.
    pub count: TextArt,
    /// The dwelling's picture's place (the faction's hall icons' DEF, its frame the building).
    pub picture: Place,
    /// The creature's place.
    pub creature: Place,
    /// The creature's plural.
    pub plural: TextArt,
    /// The row's area.
    pub area: Place,
    /// A value (its y the line's).
    pub value: TextArt,
    /// A label (its y the line's).
    pub label: TextArt,
    /// The six lines' y from the row's corner.
    pub lines: Vec<i32>,
}

/// A creature as a row shows it: the original's number, its battle DEF, its town (none a
/// neutral's) and its stats (the creature table's own, no bonus).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Creature {
    /// The original's number.
    pub number: u16,
    /// Its battle DEF.
    pub def: String,
    /// Its town's faction, none for a neutral creature.
    pub town: Option<u8>,
    /// Attack.
    pub attack: u16,
    /// Defense.
    pub defense: u16,
    /// Damage, low and high.
    pub damage: [u16; 2],
    /// Health.
    pub health: u32,
    /// Speed.
    pub speed: u8,
}

impl Creature {
    /// The creature `handle` of `rules`, numbered and drawn by the battle's asset tables `tables`
    /// (its original number and DEF by its key); none for a creature either lacks.
    #[must_use]
    pub fn of(rules: &GameRuleset, tables: &Tables, handle: CreatureTypeId) -> Option<Self> {
        let core = rules.core();
        let (info, stats) = core.creature(handle).zip(rules.battle().creature(handle))?;
        let entry = core
            .creature_key(handle)
            .and_then(|key| tables.creatures.get(key.as_str()))?;
        Some(Self {
            number: entry.original,
            def: entry.def.clone(),
            town: info.faction.and_then(|f| u8::try_from(f.index()).ok()),
            attack: stats.attack,
            defense: stats.defense,
            damage: [stats.damage_min, stats.damage_max],
            health: stats.hit_points,
            speed: stats.speed,
        })
    }
}

/// A row: its building (the picture's frame and the name's), its creature, its count and growth
/// (none shown before its dwelling was ever built), and whether it is the Portal's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The building (a dwelling 30 to 43, the Portal 22).
    pub building: u8,
    /// The creature.
    pub creature: Creature,
    /// The count, once its dwelling was ever built (the Portal's always).
    pub count: Option<i32>,
    /// The week's growth, once its dwelling was ever built (the Portal's 0).
    pub growth: Option<i32>,
    /// The Portal's row.
    pub portal: bool,
}

/// What [`rows`] reads of a town (each building by its original id; counts and growths by the
/// creature index, 0 to 6 the levels, 7 to 13 their upgrades).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Town<'a> {
    /// The faction (the original's code).
    pub faction: u8,
    /// The buildings ever built (+0x158).
    pub every_built: &'a [u8],
    /// The available creatures by index (+0x16).
    pub available: &'a [i32],
    /// The week's growth by index (`town_dwelling_growth` 0x5BFB60).
    pub growths: &'a [i32],
    /// The Portal's creature and count when it makes the eighth row (a standing Portal holding a
    /// creature).
    pub portal: Option<(CreatureTypeId, i32)>,
}

/// The rows of `town` (`fort_dialog_fill` 0x5DD390): level i's creature the original's index i +
/// 7 when its upgraded dwelling (37 + i) was ever built, else i, its building that index's
/// dwelling (30 + index), its count and growth that index's when the dwelling 30 + i was ever
/// built; then the Portal's. The creature, the count and the growth read at the town part's index
/// of the record's line i + 1 and its step (E09 T91e; SoD's the original's index, the counts by
/// the part's indexes). None for a faction, a line or a creature `rules` or `tables` lack.
#[must_use]
pub fn rows(rules: &GameRuleset, tables: &Tables, town: &Town<'_>) -> Option<Vec<Row>> {
    let record = FACTION_KEYS
        .get(usize::from(town.faction))
        .and_then(|key| rules.core().faction_by_key(key))
        .and_then(|f| rules.towns().town(f))?;
    let (ever, part) = (|b: u8| town.every_built.contains(&b), rules.towns());
    let mut rows = Vec::with_capacity(ROWS);
    for level in 0..LEVELS {
        let upgraded = ever(DWELLING + LEVELS + level);
        let original = level + if upgraded { LEVELS } else { 0 };
        let index = part.index_of(level + 1, u8::from(upgraded));
        let creature = (index.and_then(|index| part.index_creature(record, index)))
            .and_then(|handle| Creature::of(rules, tables, handle))?;
        let built = ever(DWELLING + level);
        let at = |numbers: &[i32]| index.and_then(|i| numbers.get(i)).copied().unwrap_or(0);
        rows.push(Row {
            building: DWELLING + original,
            creature,
            count: built.then(|| at(town.available)),
            growth: built.then(|| at(town.growths)),
            portal: false,
        });
    }
    // The Portal's building the record's of its role (E24 M7 T8, R2-4: the Dungeon's 22).
    let summons = (record.buildings.iter())
        .find(|b| b.roles.portal)
        .and_then(|b| b.original_id);
    if let Some(((handle, count), building)) = town.portal.zip(summons) {
        rows.push(Row {
            building,
            creature: Creature::of(rules, tables, handle)?,
            count: Some(count),
            growth: Some(0),
            portal: true,
        });
    }
    Some(rows)
}

/// The week's growth of each of `town`'s creature indexes (`town_dwelling_growth` 0x5BFB60)
/// without the town screen's answer ([`told`]): the engine's `h3_towns::growth` with the inputs
/// of an `owned` town and none of the map's (the Statue of Legion's share, the Legion's pieces, the
/// owner's dwellings: the game's, which the view does not tell): the stills' and, in play, a
/// server's answer not come yet (E24 M7's T90 read-in, design-m7 §7.56; MCL-Q303).
#[must_use]
pub fn growths(rules: &GameRuleset, town: &h3_towns::Town, owned: bool) -> Vec<i32> {
    let inputs = h3_towns::GrowthInputs {
        owned,
        ..h3_towns::GrowthInputs::NEUTRAL
    };
    (0..rules.towns().indexes())
        .map(|index| {
            i32::from(h3_towns::growth(
                town,
                rules.towns(),
                rules.core(),
                index,
                &inputs,
            ))
        })
        .collect()
}

/// The week's growth of each creature index as the town screen's answer `screen` tells it (E24 M7's
/// T90 read-in, design-m7 §7.56: `GameQuery::TownScreen`'s `growth`, the engine's
/// `h3_game::town_screen` with the map's inputs; E09 design §168.2).
#[must_use]
pub fn told(screen: &TownScreen) -> Vec<i32> {
    screen.growth.iter().map(|&n| i32::from(n)).collect()
}

/// The rows of the engine's `town` as its owner's view `shown` tells them (E24 M7 T5c1, T5c2: the
/// stills' and the sequences'; since T5d1 play's, `super::played::fort`): the counts the view's,
/// the growths the town screen's answer `screen`'s ([`told`], since E24 M7's T90 read-in), without
/// one the engine's ([`growths`] of an `owned` town), the Portal's row where the view tells its
/// Portal's creature (none while it holds nothing or stands not: since E24 M7 T8, R2-4, no
/// faction's code read) in a town of the original's `faction`; with the Portal's creature's
/// original number and its count (`[-1, 0]` without), for the comparison with a kept part's.
/// None where [`rows`] has none.
#[must_use]
pub fn view_rows(
    (rules, tables): (&GameRuleset, &Tables),
    (town, shown, owned, screen): (&h3_towns::Town, &TownBuildings, bool, Option<&TownScreen>),
    (faction, every_built): (u8, &[u8]),
) -> Option<(Vec<Row>, [i32; 2])> {
    let available: Vec<i32> = shown.available.iter().map(|&n| i32::from(n)).collect();
    let growths = screen.map_or_else(|| growths(rules, town, owned), told);
    let portal = (shown.portal).map(|s| (CreatureTypeId::from_raw(s.creature), i32::from(s.count)));
    let number =
        portal.and_then(|(handle, _)| Creature::of(rules, tables, handle).map(|c| c.number));
    let facts_town = Town {
        faction,
        every_built,
        available: &available,
        growths: &growths,
        portal,
    };
    let rows = rows(rules, tables, &facts_town)?;
    Some((
        rows,
        [
            number.map_or(-1, i32::from),
            portal.map_or(0, |(_, count)| count),
        ],
    ))
}

/// What the window reads of a town beside its rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts<'a> {
    /// The town's faction (the original's code).
    pub faction: u8,
    /// The viewing player (the background's colours).
    pub viewer: u8,
    /// The buildings standing (+0x150: the title's fort).
    pub standing: &'a [u8],
    /// The rows ([`rows`]).
    pub rows: &'a [Row],
}

/// The title's building: the Fort while it stands, else the Citadel while it stands, else the
/// Castle (`fort_dialog_create`'s +0x88).
#[must_use]
pub fn title_building(standing: &[u8]) -> u8 {
    if standing.contains(&FORT) {
        FORT
    } else if standing.contains(&CITADEL) {
        CITADEL
    } else {
        CASTLE
    }
}

/// The title's name (`building_names_neutral` of [`title_building`]).
fn title(standing: &[u8], texts: &Catalogue) -> String {
    let context = match title_building(standing) {
        FORT => "fort",
        CITADEL => "citadel",
        _ => "castle",
    };
    texts.text(growth::KEYS[5], &Args::new().context(context))
}

/// A number as the fill writes it ("%d").
fn value(n: i64, texts: &Catalogue) -> String {
    texts.text(KEYS[5], &Args::new().number("value", n))
}

/// The six values of `row` by line: attack, defense, damage ("%d", "-%d" after it when the high
/// differs), health, speed, the growth (empty before its dwelling was ever built).
fn values(row: &Row, texts: &Catalogue) -> [String; 6] {
    let c = &row.creature;
    let [low, high] = c.damage;
    let mut damage = value(i64::from(low), texts);
    if high != low {
        damage.push_str(&texts.text(KEYS[6], &Args::new().number("high", i64::from(high))));
    }
    [
        value(i64::from(c.attack), texts),
        value(i64::from(c.defense), texts),
        damage,
        value(i64::from(c.health), texts),
        value(i64::from(c.speed), texts),
        row.growth
            .map_or_else(String::new, |g| value(i64::from(g), texts)),
    ]
}

/// The window open: its dialog and what its items show, the item the hover last named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fort {
    /// The dialog.
    pub dialog: Dialog,
    /// What its items show.
    pub shown: Shown,
    /// The rows' count (7 or 8).
    pub rows: usize,
    /// The Portal's row, if one is (its creature the first creature item).
    portal: Option<usize>,
    /// The item the hover last named (the town manager's +0x194).
    last: Option<u16>,
}

impl Fort {
    /// The window of `facts`' town as `fort_dialog_create` and `fort_dialog_fill` build it from
    /// `layout` and the faction's hall icons' DEF `icons`: the background by the row count in the
    /// viewer's colours, the title, each row's items, the status text empty.
    #[must_use]
    pub fn open(layout: &FortLayout, icons: &str, facts: &Facts<'_>, texts: &Catalogue) -> Self {
        let mut items = layout.items.clone();
        let mut shown = Shown::default();
        let count = facts.rows.len();
        let background = layout
            .backgrounds
            .get(count.saturating_sub(usize::from(LEVELS)))
            .cloned()
            .unwrap_or_default();
        shown.pictures.insert(id::BACKGROUND, background);
        shown.players.insert(id::BACKGROUND, facts.viewer);
        shown
            .texts
            .insert(id::BACKGROUND, title(facts.standing, texts));
        shown.texts.insert(id::STATUS, String::new());
        let mut corners: Vec<[i32; 2]> = layout.rows.clone();
        if count > usize::from(LEVELS) {
            corners.truncate(usize::from(LEVELS) - 1);
            corners.extend(layout.eight.iter().copied());
        }
        let rows: Vec<(u16, [i32; 2], &Row)> = (0..)
            .zip(corners)
            .zip(facts.rows)
            .map(|((k, corner), row)| (k, corner, row))
            .collect();
        let art = &layout.row;
        let place =
            |corner: [i32; 2], p: &Place| ([corner[0] + p.at[0], corner[1] + p.at[1]], p.size);
        let picture = |id: u16, name: &str, (at, size): ([i32; 2], [i32; 2])| {
            Item::Picture(Picture {
                id,
                picture: String::from(name),
                at,
                size: Some(size),
                hint: None,
            })
        };
        let mut added = Vec::new();
        for &(_, corner, _) in &rows {
            added.push(picture(id::NONE, &art.info, place(corner, &art.info_at)));
        }
        for &(_, corner, row) in &rows {
            let town = row.creature.town.map_or(usize::MAX, usize::from);
            let name = layout
                .creature_backgrounds
                .get(town)
                .map_or("", String::as_str);
            added.push(picture(id::NONE, name, place(corner, &art.background)));
        }
        for &(k, corner, row) in &rows {
            added.push(art.name.label(id::NAME + k, corner));
            let name = hall::name(facts.faction, row.building, texts);
            shown.texts.insert(id::NAME + k, name);
        }
        for &(k, corner, row) in &rows {
            added.push(art.count.label(id::COUNT + k, corner));
            shown.texts.insert(id::COUNT + k, count_text(row, texts));
        }
        for &(k, corner, row) in &rows {
            let at = place(corner, &art.picture);
            added.push(def_item(
                id::PICTURE + k,
                icons,
                at,
                u32::from(row.building),
            ));
        }
        // The creatures: the Portal's first (the constructor's order).
        for &(_, corner, row) in rows.iter().rev().filter(|r| r.2.portal) {
            added.push(creature_item(row, place(corner, &art.creature)));
        }
        for &(_, corner, row) in rows.iter().filter(|r| !r.2.portal) {
            added.push(creature_item(row, place(corner, &art.creature)));
        }
        for &(k, corner, row) in &rows {
            added.push(art.plural.label(id::PLURAL + k, corner));
            let plural = crate::creature::plural(texts, row.creature.number);
            shown.texts.insert(id::PLURAL + k, plural);
        }
        for &(k, corner, _) in &rows {
            let (at, size) = place(corner, &art.area);
            added.push(Item::Area(h3_ui::ui::Area {
                id: id::AREA + k,
                at,
                size,
                hint: None,
            }));
        }
        let texts_of: Vec<[String; 6]> = rows.iter().map(|r| values(r.2, texts)).collect();
        for (line, &base) in id::VALUES.iter().enumerate() {
            for (&(k, corner, _), row_values) in rows.iter().zip(&texts_of) {
                let dy = art.lines.get(line).copied().unwrap_or(0);
                added.push(art.value.label(base + k, [corner[0], corner[1] + dy]));
                let text = row_values.get(line).cloned().unwrap_or_default();
                shown.texts.insert(base + k, text);
            }
        }
        for (line, &base) in id::LABELS.iter().enumerate() {
            let text = texts.text(KEYS[0], &Args::new().context(LINES[line]));
            for &(k, corner, _) in &rows {
                let dy = art.lines.get(line).copied().unwrap_or(0);
                added.push(art.label.label(base + k, [corner[0], corner[1] + dy]));
                shown.texts.insert(base + k, text.clone());
            }
        }
        // The rows' items after the background and the title (the constructor's order).
        let rest = items.split_off(2.min(items.len()));
        items.extend(added);
        items.extend(rest);
        Self {
            dialog: Dialog {
                place: layout.place,
                shadow: None,
                items,
            },
            shown,
            rows: count,
            portal: facts.rows.iter().position(|r| r.portal),
            last: None,
        }
    }

    /// The item under `point`: the topmost of `bar`'s items (the kingdom bar, added after the
    /// window's; the client's wide amounts none), then of the window's, whose area holds it.
    #[must_use]
    pub fn under(&self, bar: &Dialog, point: [i32; 2]) -> Option<u16> {
        under(&[bar, &self.dialog], point, id::LAST_AREA)
    }

    /// The row a row's `item` is of: its area's, or any of its labels'.
    #[must_use]
    pub fn row_of(&self, item: u16) -> Option<usize> {
        let rows = u16::try_from(self.rows).unwrap_or(0);
        let k = if (id::AREA..id::AREA + rows).contains(&item) {
            item - id::AREA
        } else if (id::FIRST_LABEL..=id::LAST_LABEL).contains(&item) {
            (item - id::FIRST_LABEL) % 8
        } else {
            return None;
        };
        (k < rows).then_some(usize::from(k))
    }

    /// The mouse moved to `point` (`fort_dialog_hover`): for an item other than the last named its
    /// text into the status bar; whether the text was set.
    pub fn hover(
        &mut self,
        (bar, point): (&Dialog, [i32; 2]),
        facts: &Facts<'_>,
        texts: &Catalogue,
    ) -> bool {
        let Some(item) = self.under(bar, point) else {
            return false;
        };
        if self.last == Some(item) {
            return false;
        }
        self.last = Some(item);
        let text = self.text(item, facts, texts);
        self.shown.texts.insert(id::STATUS, text);
        true
    }

    /// The status text of `item`: a label its line's CastInfo text; a row's area "Recruit %s"
    /// (GENRLTXT 17 and the plural) when its dwelling was ever built, else nothing (the Portal's
    /// too); the resource bar's its Help.txt short text; Exit "Exit %s" with the title's name;
    /// any other nothing.
    #[must_use]
    pub fn text(&self, item: u16, facts: &Facts<'_>, texts: &Catalogue) -> String {
        match item {
            id::FIRST_LABEL..=id::LAST_LABEL => {
                let line = usize::from((item - id::FIRST_LABEL) / 8);
                texts.text(KEYS[1], &Args::new().context(LINES[line]))
            }
            id::AREA..id::PLURAL => self
                .row_of(item)
                .and_then(|k| facts.rows.get(k))
                .filter(|row| !row.portal && row.count.is_some())
                .map_or_else(String::new, |row| {
                    let word = texts.text(KEYS[4], &Args::new());
                    let plural = crate::creature::plural(texts, row.creature.number);
                    texts.text(
                        KEYS[3],
                        &Args::new().text("word", &word).text("creature", &plural),
                    )
                }),
            id::AMOUNTS..id::AREAS => resource_hint(item - id::AMOUNTS, texts),
            id::AREAS..=id::LAST_AREA => resource_hint(item - id::AREAS, texts),
            id::EXIT => texts.text(
                KEYS[2],
                &Args::new().text("name", &title(facts.standing, texts)),
            ),
            _ => String::new(),
        }
    }

    /// The row a press at `point` hires (`fort_dialog_proc`, `fort_dialog_hire` 0x5DCE50): a row's
    /// area or label, left or right alike, when its dwelling was ever built or it is the Portal's;
    /// none for anything else.
    #[must_use]
    pub fn hires(&self, (bar, point): (&Dialog, [i32; 2]), facts: &Facts<'_>) -> Option<usize> {
        let k = self.under(bar, point).and_then(|item| self.row_of(item))?;
        facts
            .rows
            .get(k)
            .filter(|row| row.portal || row.count.is_some())
            .map(|_| k)
    }

    /// The status bar's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.shown.texts.get(&id::STATUS).map_or("", String::as_str)
    }

    /// Row `k`'s creature shown at `frame` of `group` (the frame clock's step, E24 M7 T5c2:
    /// `dialog_creature_step` on the window's +0x68 to +0x84). The creatures are the items
    /// without an id whose DEF is a creature's, the Portal's first.
    pub fn show_creature(&mut self, k: usize, [group, frame]: [u32; 2]) {
        let place = match self.portal {
            Some(portal) if portal == k => 0,
            Some(portal) => k + usize::from(k < portal),
            None => k,
        };
        let creature = self
            .dialog
            .items
            .iter_mut()
            .filter_map(|item| match item {
                Item::Def(d) if d.creature => Some(d),
                _ => None,
            })
            .nth(place);
        if let Some(d) = creature {
            (d.group, d.frame) = (group, frame);
        }
    }

    /// Row `k`'s count again from `row` (a hire's purchase: `fort_dialog_hire` sets the row's
    /// count again, E24 M7 T5c2).
    pub fn count_again(&mut self, k: usize, row: &Row, texts: &Catalogue) {
        let k = u16::try_from(k).unwrap_or(u16::MAX);
        self.shown
            .texts
            .insert(id::COUNT.saturating_add(k), count_text(row, texts));
    }
}

/// A row's count's text: "Available:  n" once its dwelling was ever built, else nothing.
fn count_text(row: &Row, texts: &Catalogue) -> String {
    let word = texts.text(super::dwelling::KEYS[1], &Args::new());
    row.count.map_or_else(String::new, |n| {
        texts.text(
            super::dwelling::KEYS[0],
            &Args::new()
                .text("word", &word)
                .number("count", i64::from(n)),
        )
    })
}

/// A row's creature standing (group 2, frame 0, flags 0x12) at `place`.
fn creature_item(row: &Row, (at, size): ([i32; 2], [i32; 2])) -> Item {
    Item::Def(Def {
        id: id::NONE,
        def: Some(row.creature.def.clone()),
        at,
        size,
        frame: 0,
        mirrored: false,
        group: STANDING,
        creature: true,
        frames_of: None,
        repeat: None,
    })
}

/// The item under `point` among `dialogs`, the first's topmost first: the last item of a dialog
/// whose area holds it (hidden ones too), the ids above `last` none (the client's own) but Exit
/// and the items without an id.
pub(crate) fn under(dialogs: &[&Dialog], point: [i32; 2], last: u16) -> Option<u16> {
    dialogs.iter().find_map(|dialog| {
        let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
        dialog
            .items
            .iter()
            .rev()
            .filter(|item| item.id() <= last || matches!(item.id(), id::EXIT | id::NONE))
            .find(|item| {
                item.area().is_some_and(|([left, top], [w, h])| {
                    (left..left + w).contains(&x) && (top..top + h).contains(&y)
                })
            })
            .map(Item::id)
    })
}

#[cfg(test)]
mod tests;
