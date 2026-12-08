//! A building's dialog from the hall (E24 M7 T4c1; `docs/epics/E24-design-m7.md` §7.25, §7.27):
//! `build_dialog_run` 0x5D5F30 with `build_dialog_create` 0x5D55C0, its texts
//! (`build_dialog_requirements_text` 0x5D5BE0, `town_building_description` 0x5D2A40 with neither
//! flag), its cost (`building_cost_list` 0x5C1180, the places by count) and its hover
//! (`build_dialog_proc` 0x5D6810); a left press opens it modal, a right press as a held popup.
//!
//! The building's cost, requirements and what each building supersedes are the engine's ruleset's
//! ([`Record`]: the faction's town record by original id); the town's facts the hall's
//! ([`super::hall::Facts`]). *Provisional* (M7's review list): the layout's format, the cost
//! items' ids (the original's share 65535).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_assets::fnt::Font;
use h3_game::GameRuleset;
use h3_towns::BuildingSet;
use h3_ui::text::{Args, Catalogue, encode_1252};
use h3_ui::ui::{Dialog, Item, Shown, State};
use serde::Deserialize;

use super::describe::{self, NEUTRAL, faction_word};
use super::dwelling::RESOURCE_KEYS;
use super::growth::FACTION_KEYS;
use super::hall::{self, CAPITOL, Facts, Place, SHIPYARD, TextArt, def_item};

/// A dwelling's name (DWELLING.TXT's field 0) by `<faction>-<building>` (the hall's slots, the
/// title).
pub const DWELLING_NAME: &str = "map.town.dwelling";
/// A dwelling's description (its field 1).
pub const DWELLING_TEXT: &str = "map.town.dwelling-text";

/// The string catalogue's keys the dialog shows texts by (`clients/text/keys.toml`; the cost's
/// amounts [`super::dwelling::KEYS`]' `map.town.cost`, the other buildings' names and
/// descriptions [`describe::KEYS`]' and [`super::hover::KEYS`]' `map.town.special`, the refusals
/// [`hall::KEYS`]' `map.town.hall-info`).
pub const KEYS: [&str; 9] = [
    "map.town.build-title",
    "map.town.build-cancel",
    "map.town.build-requires",
    "map.town.build-comma",
    "map.town.build-gap",
    "map.town.build-line",
    "map.town.build-met",
    DWELLING_NAME,
    DWELLING_TEXT,
];

/// The dialog's items' ids (the original's but the cost's).
pub mod id {
    /// The background.
    pub const BACKGROUND: u16 = 1;
    /// The building's picture.
    pub const PICTURE: u16 = 2;
    /// The title.
    pub const TITLE: u16 = 3;
    /// The description.
    pub const DESCRIPTION: u16 = 4;
    /// The requirements.
    pub const REQUIREMENTS: u16 = 5;
    /// The status bar's text.
    pub const STATUS: u16 = 7;
    /// Build's box.
    pub const BUILD_BOX: u16 = 8;
    /// Cancel's box.
    pub const CANCEL_BOX: u16 = 9;
    /// Build.
    pub const BUILD: u16 = 0x7802;
    /// Cancel.
    pub const CANCEL: u16 = 0x7801;
    /// The cost's first amount (the client's id).
    pub const AMOUNTS: u16 = 100;
    /// The cost's first picture (the client's id).
    pub const RESOURCES: u16 = 110;
}

/// The Resource Silo, the Blacksmith (their texts their faction's own) and the first special.
const SILO: u8 = 15;
/// The Blacksmith.
const BLACKSMITH: u8 = 16;
/// The first special building.
const SPECIAL: u8 = 17;
/// The first dwelling.
const DWELLING: u8 = 30;
/// The hordes whose superseded buildings stay among the missing ones (0x5D5C7E, 0x5D5C86).
const HORDES: [u8; 2] = [18, 24];

/// The dialog's layout (`[build]` of `clients/map/layouts/town.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildLayout {
    /// Its corner on the screen.
    pub place: [i32; 2],
    /// Its size, its shadow's.
    pub shadow: [i32; 2],
    /// Its items in the constructor's order.
    pub items: Vec<Item>,
    /// The cost's items.
    pub costs: CostArt,
}

/// The cost's items (`build_dialog_run`'s table by the count).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostArt {
    /// The resources' DEF (its frame the resource).
    pub resources: String,
    /// An amount from its entry's place.
    pub amount: TextArt,
    /// A resource's picture from its entry's place.
    pub picture: Place,
    /// The entries' places by their count (one to seven).
    pub places: Vec<Vec<[i32; 2]>>,
}

/// A building of a faction's record as the dialog reads it, by original id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    /// Its cost: [resource in the original's order, amount], the non-zero ones in that order.
    pub cost: Vec<(u8, u32)>,
    /// What it requires, directly or not (`building_requirements` 0x697798), ascending.
    pub requires: Vec<u8>,
    /// What it supersedes, directly or not (`superseded_buildings` 0x6A8BB8), ascending.
    pub supersedes: Vec<u8>,
}

/// A faction's buildings from the engine's ruleset (its town record), by original id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    entries: BTreeMap<u8, Entry>,
}

impl Record {
    /// The record of `faction` (the original's code) in `rules`, none where the rules lack it.
    #[must_use]
    pub fn of(rules: &GameRuleset, faction: u8) -> Option<Self> {
        let core = rules.core();
        let record = FACTION_KEYS
            .get(usize::from(faction))
            .and_then(|key| core.faction_by_key(key))
            .and_then(|f| rules.towns().town(f))?;
        let originals = |set: BuildingSet| -> Vec<u8> {
            let mut ids: Vec<u8> = set
                .iter()
                .filter_map(|id| record.building(id).and_then(|b| b.original_id))
                .collect();
            ids.sort_unstable();
            ids
        };
        let entries = record
            .buildings
            .iter()
            .filter_map(|b| {
                let mut cost: Vec<(u8, u32)> = b
                    .cost
                    .iter()
                    .filter_map(|&(resource, amount)| {
                        let key = core
                            .resources()
                            .get(resource.index())
                            .map_or("", |r| r.key.as_str());
                        RESOURCE_KEYS
                            .iter()
                            .position(|&k| k == key)
                            .and_then(|at| u8::try_from(at).ok())
                            .map(|at| (at, amount))
                    })
                    .collect();
                cost.sort_unstable();
                let entry = Entry {
                    cost,
                    requires: originals(b.requires),
                    supersedes: originals(b.supersedes),
                };
                b.original_id.map(|id| (id, entry))
            })
            .collect();
        Some(Self { entries })
    }

    /// The entry of `building`, none where the record lacks it.
    #[must_use]
    pub fn entry(&self, building: u8) -> Option<&Entry> {
        self.entries.get(&building)
    }

    /// What `building` still requires in a town that ever built `every_built`
    /// (`build_dialog_requirements_text`): its requirements less the ever built, less what any
    /// other of them supersedes but a horde's, in id order.
    #[must_use]
    pub fn missing(&self, building: u8, every_built: &[u8]) -> Vec<u8> {
        let mut missing: Vec<u8> = self
            .entry(building)
            .map(|e| e.requires.clone())
            .unwrap_or_default();
        missing.retain(|b| !every_built.contains(b));
        let mut at = 0;
        while let Some(&b) = missing.get(at) {
            if !HORDES.contains(&b) {
                let gone = self
                    .entry(b)
                    .map(|e| e.supersedes.clone())
                    .unwrap_or_default();
                missing.retain(|m| !gone.contains(m));
            }
            at = missing.iter().position(|&m| m > b).unwrap_or(missing.len());
        }
        missing
    }
}

/// The description of `building` in a town of `faction` with neither flag
/// (`town_building_description` 0x5D2A40 with 0, 0): no title and no Mystic Pond's lines; below
/// 17 the neutral building's (the Silo's and the Blacksmith's their faction's own), 17 to 29 the
/// special building's, from 30 the dwelling's.
#[must_use]
pub fn description(faction: u8, building: u8, texts: &Catalogue) -> String {
    let word = faction_word(faction);
    let own = |key: &str, context: &str| texts.text(key, &Args::new().context(context));
    match building {
        SILO => own(describe::KEYS[4], word),
        BLACKSMITH => own(describe::KEYS[2], word),
        b if b < SPECIAL => own(describe::KEYS[1], NEUTRAL[usize::from(b)]),
        b if b < DWELLING => own(describe::KEYS[5], &format!("{word}-{b}")),
        b => own(DWELLING_TEXT, &format!("{word}-{b}")),
    }
}

/// A text's width in `font` as `font_text_width_raw` 0x4B57D0 measures it: every character's
/// three spacings, a line break's too.
fn raw_width(font: &Font, text: &str) -> i64 {
    encode_1252(text)
        .0
        .iter()
        .map(|&b| i64::from(font.glyph(b).advance()))
        .sum()
}

/// The requirements' text of `building` (`build_dialog_requirements_text`): the Capitol while the
/// owner holds one HallInfo 0, the Shipyard without water HallInfo 1, a building never buildable
/// HallInfo 2; else the `missing` ones by name after GENRLTXT 53 and a line break, joined by a
/// comma and two spaces and wrapped by hand within `width` (after each comma and each name, the
/// text from the line's start wider than `width` breaks the line before the last name: the
/// character before it a line break; the first line's measure holds GENRLTXT 53 and its break);
/// nothing missing GENRLTXT 220.
#[must_use]
pub fn requirements(
    facts: &Facts<'_>,
    (building, missing): (u8, &[u8]),
    (font, width): (&Font, i64),
    texts: &Catalogue,
) -> String {
    let info = |context: &str| {
        texts.text(
            hall::KEYS[1],
            &Args::new().context(context).text("name", ""),
        )
    };
    let word = |key: &str| texts.text(key, &Args::new());
    if building == CAPITOL && facts.holds_capitol {
        return info("capitol");
    }
    if building == SHIPYARD && !facts.water {
        return info("water");
    }
    if !facts.possible.contains(&building) {
        return info("never");
    }
    if missing.is_empty() {
        return word(KEYS[6]);
    }
    let mut text: Vec<char> = word(KEYS[2]).chars().chain(word(KEYS[5]).chars()).collect();
    let (comma, gap) = (word(KEYS[3]), word(KEYS[4]));
    let (mut line, mut last) = (0, text.len());
    let mut check = |text: &mut Vec<char>, last: usize| {
        let from: String = text[line..].iter().collect();
        if raw_width(font, &from) > width {
            line = last;
            text[last.saturating_sub(1)] = '\n';
        }
    };
    for (n, &b) in missing.iter().enumerate() {
        if n > 0 {
            text.extend(comma.chars());
            check(&mut text, last);
            text.extend(gap.chars());
        }
        last = text.len();
        text.extend(hall::name(facts.faction, b, texts).chars());
        check(&mut text, last);
    }
    text.into_iter().collect()
}

/// A building's dialog open: its dialog, what its items show, the item the hover last named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    /// The dialog.
    pub dialog: Dialog,
    /// What its items show.
    pub shown: Shown,
    /// The building's name.
    name: String,
    /// The item the hover last named.
    last: Option<u16>,
}

/// What the dialog shows: the building, its entry and what it still requires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shows<'a> {
    /// The building.
    pub building: u8,
    /// Its entry of the record (its cost).
    pub entry: &'a Entry,
    /// What it still requires ([`Record::missing`]).
    pub missing: &'a [u8],
    /// Opened by a right press: a held popup.
    pub popup: bool,
}

impl Build {
    /// The dialog of `shows` in `facts`' town (`build_dialog_create`, `build_dialog_run`): the
    /// background in the viewer's colours, the building's picture (the faction's hall icons
    /// `icons`), the title, the description, the requirements (in `font`, the item's), the
    /// status text empty, the cost's amounts and pictures by their count; Build disabled unless
    /// the building was never built, is buildable now and paid (the hall's test), since E24 M7
    /// T4d2 greyed in a town not the current player's (an ally's); a popup without Build, Cancel
    /// and their boxes.
    #[must_use]
    pub fn open(
        layout: &BuildLayout,
        (icons, font): (&str, &Font),
        facts: &Facts<'_>,
        shows: Shows<'_>,
        texts: &Catalogue,
    ) -> Self {
        let building = shows.building;
        let name = hall::name(facts.faction, building, texts);
        let mut items = layout.items.clone();
        let mut shown = Shown::default();
        shown.players.insert(id::BACKGROUND, facts.viewer);
        shown.defs.insert(id::PICTURE, String::from(icons));
        shown.frames.insert(id::PICTURE, u32::from(building));
        let titled = Args::new().text("name", &name);
        shown.texts.insert(id::TITLE, texts.text(KEYS[0], &titled));
        shown
            .texts
            .insert(id::DESCRIPTION, description(facts.faction, building, texts));
        let width = items
            .iter()
            .find(|i| i.id() == id::REQUIREMENTS)
            .and_then(Item::area)
            .map_or(0, |(_, [w, _])| i64::from(w));
        shown.texts.insert(
            id::REQUIREMENTS,
            requirements(facts, (building, shows.missing), (font, width), texts),
        );
        shown.texts.insert(id::STATUS, String::new());
        // Greyed at the creation for a town not the current player's (0x5D5AE2: an ally's, E24
        // M7 T4d2), else by the hall's test (`build_dialog_run`).
        let open = facts.own
            && !facts.every_built.contains(&building)
            && facts.buildable.contains(&building)
            && facts.payable.contains(&building);
        if !open {
            shown.states.insert(
                id::BUILD,
                State {
                    disabled: true,
                    ..State::default()
                },
            );
        }
        if shows.popup {
            for item in [id::BUILD_BOX, id::BUILD, id::CANCEL_BOX, id::CANCEL] {
                shown.states.insert(
                    item,
                    State {
                        hidden: true,
                        ..State::default()
                    },
                );
            }
        }
        let costs = &layout.costs;
        let places = shows
            .entry
            .cost
            .len()
            .checked_sub(1)
            .and_then(|n| costs.places.get(n));
        for ((n, &(resource, amount)), place) in (0u16..)
            .zip(&shows.entry.cost)
            .zip(places.into_iter().flatten())
        {
            items.push(costs.amount.label(id::AMOUNTS + n, *place));
            let args = Args::new().number("cost", i64::from(amount));
            shown
                .texts
                .insert(id::AMOUNTS + n, texts.text("map.town.cost", &args));
            let picture = costs.picture;
            let at = [place[0] + picture.at[0], place[1] + picture.at[1]];
            items.push(def_item(
                id::RESOURCES + n,
                &costs.resources,
                (at, picture.size),
                u32::from(resource),
            ));
        }
        Self {
            dialog: Dialog {
                place: layout.place,
                shadow: Some(layout.shadow),
                items,
            },
            shown,
            name,
            last: None,
        }
    }

    /// The mouse moved to `point` (`build_dialog_proc`): on another item than the last named,
    /// the status text Build's GENRLTXT 596, Cancel's 597, any other item's (or none's) empty;
    /// whether the item changed.
    pub fn hover(&mut self, point: [i32; 2], texts: &Catalogue) -> bool {
        let [x, y] = [
            point[0] - self.dialog.place[0],
            point[1] - self.dialog.place[1],
        ];
        let item = self
            .dialog
            .items
            .iter()
            .rev()
            .find(|item| {
                item.area().is_some_and(|([left, top], [w, h])| {
                    (left..left + w).contains(&x) && (top..top + h).contains(&y)
                })
            })
            .map(Item::id);
        if self.last == item {
            return false;
        }
        self.last = item;
        let args = Args::new().text("name", &self.name);
        let text = match item {
            Some(id::BUILD) => texts.text(KEYS[0], &args),
            Some(id::CANCEL) => texts.text(KEYS[1], &args),
            _ => String::new(),
        };
        self.shown.texts.insert(id::STATUS, text);
        true
    }
}

#[cfg(test)]
mod tests;
