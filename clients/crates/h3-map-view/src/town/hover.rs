//! The town screen's hover (E24 M7 T2c1; `docs/epics/E24-design-m7.md` §7.3, §7.8, §7.16): what
//! `town_screen_hover` 0x5C77A0 does with a move of the mouse. The item under it (the panel's,
//! the resource bar's, or the view's area) gives the status bar's text; over a piece of the view
//! the click map ([`ClickMap`], `town_screen_refresh` 0x5D5410) names the hovered building, whose
//! outline the next frame step draws. [`Facts`] is what a town gives the texts, [`under`] the item
//! the mouse is over, [`hover`] the building hovered and the text. With no stack selected (a
//! selection, Split's mode and the bars' moves are T2c3's). *Provisional* (M7's review list): the
//! facts' shape.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::Dialog;

use super::View;
use super::dwelling::TownCreatures;
use super::panel::{CELLS, LIST_SLOTS, id};
use crate::garrison::{Bar, Hints, Named, SLOTS};

/// The screen's width: the click map's (`town_screen_refresh`'s 800 × 600 words).
const WIDTH: usize = 800;
/// The screen's height.
const HEIGHT: usize = 600;

/// The resource bar's first amount (1001); the date is 1008.
const AMOUNTS: u16 = 1001;
/// The resource bar's date.
const DATE: u16 = 1008;
/// The resource bar's first area (1009, the wood's icon); the others follow.
const AREAS: u16 = 1009;
/// The resource bar's amounts too wide for their boxes (1016 to 1022: the client's, not the
/// original's, over the amounts; the adventure layout's): they take no mouse.
const OURS: u16 = 1016;
/// The resources' contexts of `map.town.resource-hint`, by the bar's order (wood, mercury, ore,
/// sulfur, crystal, gems, gold: `resource_bar_hint_pairs` 0x642E70's pairs 19 to 24 and 18),
/// then the date's (25).
const RESOURCE_HINTS: [&str; 8] = [
    "wood", "mercury", "ore", "sulfur", "crystal", "gems", "gold", "date",
];

/// The factions' names in the contexts of `map.town.special` (`<faction>-<building>`).
pub(crate) const FACTIONS: [&str; 9] = [
    "castle",
    "rampart",
    "tower",
    "inferno",
    "necropolis",
    "dungeon",
    "stronghold",
    "fortress",
    "conflux",
];

/// The string catalogue's keys the hover shows texts by (`clients/text/keys.toml`); Split's and the
/// bars' are the garrison bars' ([`HINTS`]).
pub const KEYS: [&str; 8] = [
    "map.town.building",
    "map.town.special",
    "map.town.recruit",
    "map.town.view",
    "map.town.exit",
    "map.town.daily-income",
    "map.town.growth-hint",
    "map.town.resource-hint",
];

/// The garrison bars' keys the town's hover shows too (`crate::army::KEYS`' among them: the army
/// dialog's, M6's): Split with no stack selected, an empty portrait or slot, a hero or a stack of
/// the upper bar, of the lower.
pub const HINTS: [&str; 4] = [
    "map.garrison.hint.split-army",
    "map.garrison.hint.empty",
    "map.garrison.hint.select-garrison",
    "map.garrison.hint.select-visiting",
];

/// A zone PCX's pixels (8-bit: the click map takes its non-zero ones).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zone<'a> {
    /// Its width.
    pub width: u32,
    /// Its height.
    pub height: u32,
    /// Its palette indices, row by row.
    pub pixels: &'a [u8],
}

/// The town dialog's click map (+0x50): building + 1 at each pixel of the screen, 0 none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClickMap {
    words: Vec<u8>,
}

/// A piece's hit zone: its outline's name with Z as its second letter (`TOCsCas1` → `TZCsCas1`,
/// design §7.1), with the extension.
#[must_use]
pub fn zone_name(outline: &str) -> String {
    let mut name: String = outline.chars().take(1).collect();
    name.push('Z');
    name.extend(outline.chars().skip(2));
    format!("{name}.pcx")
}

impl ClickMap {
    /// The click map of `view` (`town_screen_refresh` 0x5D5410): cleared, then every shown piece
    /// with an outline in the drawing order writes building + 1 where its zone's pixel is not 0
    /// (`pcx8_mask_fill` 0x44FBA0 at the piece's place, clipped to the screen), the last piece
    /// over a pixel owning it; `zones` gives a zone by its name ([`zone_name`]).
    ///
    /// # Errors
    /// A shown piece's zone is missing (its name).
    pub fn build<'z>(
        view: &View,
        zones: &dyn Fn(&str) -> Option<Zone<'z>>,
    ) -> Result<Self, String> {
        let mut words = vec![0; WIDTH * HEIGHT];
        for piece in view
            .pieces
            .iter()
            .filter(|p| p.shown && !p.outline.is_empty())
        {
            let name = zone_name(&piece.outline);
            let zone = zones(&name).ok_or_else(|| format!("{name}: no such zone"))?;
            let width = zone.width as usize;
            for (row, line) in zone.pixels.chunks(width.max(1)).enumerate() {
                for (column, &pixel) in line.iter().enumerate() {
                    let at = point_index([
                        piece
                            .x
                            .saturating_add(i32::try_from(column).unwrap_or(i32::MAX)),
                        piece
                            .y
                            .saturating_add(i32::try_from(row).unwrap_or(i32::MAX)),
                    ]);
                    if let (Some(at), true) = (at, pixel != 0) {
                        words[at] = piece.building.saturating_add(1);
                    }
                }
            }
        }
        Ok(Self { words })
    }

    /// The building whose zone holds `point`, if any.
    #[must_use]
    pub fn building(&self, point: [i32; 2]) -> Option<u8> {
        point_index(point)
            .and_then(|at| self.words.get(at))
            .and_then(|&word| word.checked_sub(1))
    }
}

/// The index of `point` in an 800 × 600 buffer, none outside.
fn point_index([x, y]: [i32; 2]) -> Option<usize> {
    let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
    (x < WIDTH && y < HEIGHT).then_some(y * WIDTH + x)
}

/// A bar as the hover reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Side<'a> {
    /// Its hero's name (the garrison hero's or the visitor's), none without one.
    pub hero: Option<&'a str>,
    /// Its army's slots, [creature, count] (none: a bar without an army, a missing visitor's).
    pub army: Option<&'a [[i32; 2]]>,
}

/// What a town gives the hover's texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts<'a> {
    /// The town's faction (a special building's name).
    pub faction: u8,
    /// The buildings standing (+0x150): the hall's and the fort's icons name the first of them in
    /// the code's order.
    pub standing: &'a [u8],
    /// The creature of each cell of the creature panel (its hover's name), none for a hidden one.
    pub cells: &'a [Option<u32>],
    /// The screen player's towns' names, in its list's order.
    pub towns: &'a [String],
    /// The town list's top.
    pub top: usize,
    /// The upper bar.
    pub garrison: Side<'a>,
    /// The lower bar.
    pub visitor: Side<'a>,
    /// The town's creatures (a dwelling's or a horde's hover names its creature; E24 M7 T2c2b).
    pub creatures: &'a TownCreatures,
    /// The Portal of Summoning's creature (a Dungeon's, standing), none while it holds nothing
    /// (E24 M7 T8b, R4: a left click on it then shows its empty box, `town_portal_hire` 0x5D2A0C).
    pub portal: Option<u32>,
    /// Another player's town (an ally's at its visit, E24 M7 T4d2, design-m7 §7.30): the upper
    /// bar not the screen player's, the garrison logic's owner tests.
    pub ally: bool,
    /// The visitor another player's (an ally's on the screen player's own town's entrance, E24 M7
    /// T8, R3-3): the lower bar not the screen player's, the same owner tests.
    pub visitor_ally: bool,
}

impl Facts<'_> {
    /// Whether `bar` is another player's than the screen player's (the owner tests of
    /// `town_garrison_hover` 0x5C7400 and `town_hero_hover` 0x5C7250, design-m7 §7.30).
    #[must_use]
    pub const fn foreign(&self, bar: Bar) -> bool {
        match bar {
            Bar::Upper => self.ally,
            Bar::Lower => self.visitor_ally,
        }
    }

    /// Whether the town is an ally's with no hero of the screen player's in it (opened from the
    /// map from afar: E24 M8, MCL-Q195, design-m8 §8.57): read alone, since the engine lets an ally
    /// use a town only where its hero visits it (`town::command::access`, E10 T3c2).
    #[must_use]
    pub const fn afar(&self) -> bool {
        self.ally && (self.visitor.hero.is_none() || self.visitor_ally)
    }
}

/// What the item under the mouse is (`town_screen_hover`'s message's item, as the dialog finds
/// it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Under {
    /// The view (a piece's item or the view's area 0x93): the click map decides.
    View,
    /// A panel's or the resource bar's item.
    Item(u16),
    /// No item.
    Nothing,
}

/// The item that takes the mouse at `point` (*provisional*, the dialog's search not read for the
/// town: design §7.16): the last of the resource bar's items (`bar`, added after the panel's by
/// `resource_bar_create` 0x558BA0; the client's wide amounts 1016 to 1022 none), then of the
/// panel's, whose area holds it and whose state has the bit 2, hidden or disabled ones too (the bars' hidden selection frames take the mouse:
/// `town_screen_hover`'s switch 0x5C7977 has their ids, not the slots'; Split disabled names
/// itself). Every item has the bit 2 but the town list's frame and its slots at or past the
/// towns' count (`town_screen_list_slot` takes their state 2 away); the view's area is [`Under::View`].
#[must_use]
pub fn under(panel: &Dialog, bar: &Dialog, towns: usize, point: [i32; 2]) -> Under {
    let takes = |id: u16| {
        let past = (id::SLOTS..id::SLOTS + LIST_SLOTS).contains(&id)
            && usize::from(id - id::SLOTS) >= towns;
        id != id::FRAME && !past && !(OURS..=OURS + 6).contains(&id)
    };
    let found = |dialog: &Dialog| -> Option<u16> {
        let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
        dialog
            .items
            .iter()
            .rev()
            .filter(|item| takes(item.id()))
            .find(|item| {
                item.area().is_some_and(|([left, top], [w, h])| {
                    (left..left.saturating_add(w)).contains(&x)
                        && (top..top.saturating_add(h)).contains(&y)
                })
            })
            .map(h3_ui::ui::Item::id)
    };
    match found(bar).or_else(|| found(panel)) {
        Some(id::AREA) => Under::View,
        Some(id) => Under::Item(id),
        None => Under::Nothing,
    }
}

/// What a move of the mouse does: the building hovered (`town_hovered_building` 0x6AA9E8, −1
/// none) and the status bar's text, none where the hover leaves the text as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hovered {
    /// The building hovered.
    pub building: Option<u8>,
    /// The status bar's new text (`town_screen_hover`'s +0x144 sent to the item 0x97), none when
    /// it keeps the last.
    pub status: Option<String>,
}

/// The hover at `point` over `under` (`town_screen_hover` 0x5C77A0 with no stack selected):
/// over the view the click map's building and its text ([`building_text`]); over an item its
/// text ([`item_text`]); elsewhere nothing hovered and an empty text.
#[must_use]
pub fn hover(
    under: Under,
    map: &ClickMap,
    facts: &Facts<'_>,
    point: [i32; 2],
    texts: &Catalogue,
) -> Hovered {
    match under {
        Under::View => {
            let building = map.building(point);
            Hovered {
                building,
                status: Some(building.map_or_else(String::new, |b| {
                    building_text(b, facts.faction, facts.creatures, texts)
                })),
            }
        }
        Under::Item(id) => Hovered {
            building: None,
            status: item_text(id, facts, texts),
        },
        Under::Nothing => Hovered {
            building: None,
            status: Some(String::new()),
        },
    }
}

/// A building's status text (`town_screen_hover`'s switch 0x5C7829 and 0x5C7977): TCOMMAND's
/// generic words by `map.town.building`'s contexts, a special building's (17, 21 to 23, 26) its
/// own name by `map.town.special` (BLDGSPEC's record 11 f + b − 17); a dwelling (30 to 43) or a
/// horde (18, 19, 24, 25) `map.town.recruit` with the plural of its creature among `creatures`
/// (`town_creatures` by faction × 14 + building − 30, a horde's by its hire level: E24 M7 T2c2b,
/// MCL-STUB-200 lifted; the empty name for a creature they lack, as the original's past 150);
/// none for 27 to 29 and the rest.
#[must_use]
pub fn building_text(
    building: u8,
    faction: u8,
    creatures: &TownCreatures,
    texts: &Catalogue,
) -> String {
    let word = |context: &str| texts.text(KEYS[0], &Args::new().context(context));
    match building {
        0..=4 => word("mage-guild"),
        5 => word("tavern"),
        6 | 20 => word("shipyard"),
        7 => word("fort"),
        8 => word("citadel"),
        9 => word("castle"),
        10 => word("village-hall"),
        11 => word("town-hall"),
        12 => word("city-hall"),
        13 => word("capitol"),
        14 => word("marketplace"),
        15 => word("silo"),
        16 => word("blacksmith"),
        17 | 21..=23 | 26 => special_name(faction, building, texts),
        18 | 19 | 24 | 25 | 30..=43 => {
            let plural = creatures
                .of_building(building)
                .map_or_else(String::new, |c| crate::creature::plural(texts, c.number));
            texts.text(KEYS[2], &Args::new().text("creature", &plural))
        }
        _ => String::new(),
    }
}

/// A special building's own name (17 to 19, 21 to 26: BLDGSPEC's record 11 f + b − 17, as
/// `town_building_name` 0x4610E0 gives it) by `map.town.special`'s `<faction>-<building>`.
#[must_use]
pub fn special_name(faction: u8, building: u8, texts: &Catalogue) -> String {
    let faction = FACTIONS
        .get(usize::from(faction))
        .copied()
        .unwrap_or_default();
    texts.text(
        KEYS[1],
        &Args::new().context(&format!("{faction}-{building}")),
    )
}

/// The standing set's bit test.
fn stands(facts: &Facts<'_>, building: u8) -> bool {
    facts.standing.contains(&building)
}

/// The bars' and the panel's texts by item (`town_screen_hover`'s switches 0x5C7977 and 0x5C7CF9,
/// the resource bar's 0x5C7E4B, with no stack selected; design §7.8, §7.16):
///
/// - the hall's icon TCOMMAND 20, 22, 23 or 24 by the first of the Village Hall, the Town Hall,
///   the City Hall standing, else the Capitol's; the fort's 28, 29 or 18 by the first of the Fort,
///   the Citadel, the Castle standing, none without (an empty text); the income GENRLTXT 256;
/// - a cell or its text: the cell's hover (GENRLTXT 589 with its creature's singular; a hidden
///   cell's empty, `town_creature_panel`'s), the eighth's an empty text (the switch ends at the
///   seventh: its default's, recorded at T2c2a in `dungeon-portal-cells`);
/// - a list's slot "View %s" with the town at top + n; Split "Split army"; Exit "Exit town";
/// - the resource bar's amounts and areas their resource's Help.txt short text, the date's its
///   own (`resource_bar_hint_pairs` 0x642E70);
/// - the upper bar's crest, portrait and its frame: "Empty" without a garrison hero, else
///   "Select %s (in garrison)" with its name; the lower's portrait and frame the same for the
///   visitor, "(visiting)"; a slot's frame (`town_garrison_hover_other` 0x5C8080 with 0): nothing
///   on a bar without an army, "Empty" on an empty slot, else "Select %s (in garrison)" or
///   "(visiting)" with its creature's singular for a count of 1, else the plural (a creature past
///   150 the empty name);
/// - every other item an empty text.
#[must_use]
pub fn item_text(item: u16, facts: &Facts<'_>, texts: &Catalogue) -> Option<String> {
    let word = |context: &str| texts.text(KEYS[0], &Args::new().context(context));
    let upper = Bar::Upper.ids();
    let lower = Bar::Lower.ids();
    let none = Args::new();
    Some(match item {
        id::HALL => {
            let hall = [(10, "village-hall"), (11, "town-hall"), (12, "city-hall")]
                .into_iter()
                .find(|&(b, _)| stands(facts, b))
                .map_or("capitol", |(_, w)| w);
            word(hall)
        }
        id::FORT => [(7, "fort"), (8, "citadel"), (9, "castle")]
            .into_iter()
            .find(|&(b, _)| stands(facts, b))
            .map_or_else(String::new, |(_, w)| word(w)),
        id::INCOME => texts.text(KEYS[5], &none),
        _ if (id::CELLS..id::CELLS + CELLS - 1).contains(&item)
            || (id::GROWTHS..id::GROWTHS + CELLS - 1).contains(&item) =>
        {
            let cell = usize::from(if item >= id::GROWTHS {
                item - id::GROWTHS
            } else {
                item - id::CELLS
            });
            facts
                .cells
                .get(cell)
                .copied()
                .flatten()
                .map_or_else(String::new, |c| {
                    let name = texts.text(&format!("creature.{c}"), &Args::new().count(1));
                    texts.text(KEYS[6], &Args::new().text("creature", &name))
                })
        }
        _ if (id::SLOTS..id::SLOTS + LIST_SLOTS).contains(&item) => {
            let town = facts.top.saturating_add(usize::from(item - id::SLOTS));
            let name = facts.towns.get(town).map_or("", String::as_str);
            texts.text(KEYS[3], &Args::new().text("town", name))
        }
        id::SPLIT => texts.text(HINTS[0], &none),
        id::EXIT => texts.text(KEYS[4], &none),
        AMOUNTS..=DATE => resource_hint(item - AMOUNTS, texts),
        _ if (AREAS..AREAS + 7).contains(&item) => resource_hint(item - AREAS, texts),
        _ if Some(item) == upper.crest
            || item == upper.portrait
            || item == upper.portrait_frame =>
        {
            portrait(facts.garrison.hero, "garrison", texts)
        }
        _ if item == lower.portrait || item == lower.portrait_frame => {
            portrait(facts.visitor.hero, "visiting", texts)
        }
        _ if (upper.frames..upper.frames + SLOTS).contains(&item) => {
            return slot(facts.garrison, (Bar::Upper, item - upper.frames), texts);
        }
        _ if (lower.frames..lower.frames + SLOTS).contains(&item) => {
            return slot(facts.visitor, (Bar::Lower, item - lower.frames), texts);
        }
        _ => String::new(),
    })
}

/// The resource bar's text at its place `n` (0 to 6 the resources, 7 the date).
pub(crate) fn resource_hint(n: u16, texts: &Catalogue) -> String {
    let context = RESOURCE_HINTS
        .get(usize::from(n))
        .copied()
        .unwrap_or_default();
    texts.text(KEYS[7], &Args::new().context(context))
}

/// The resource bar's box of the pair `n` (0 to 6 the resources', 7 the date's: Help.txt's long
/// text, E24 L10: the Kingdom Overview's bar, 0x51F81B and 0x51F87B).
pub(crate) fn resource_help(n: u16, texts: &Catalogue) -> String {
    let context = (RESOURCE_HINTS.get(usize::from(n)).copied()).unwrap_or_default();
    texts.text("map.town.resource-help", &Args::new().context(context))
}

/// The key of a bar's "Select %s (…)": the upper bar's "(in garrison)", the lower's "(visiting)".
fn select_key(side: &str) -> &'static str {
    if side == "garrison" {
        HINTS[2]
    } else {
        HINTS[3]
    }
}

/// A portrait's text: "Empty" without a hero, else "Select %s (<side>)".
fn portrait(hero: Option<&str>, side: &str, texts: &Catalogue) -> String {
    hero.map_or_else(
        || texts.text(HINTS[1], &Args::new()),
        |name| texts.text(select_key(side), &Args::new().text("creature", name)),
    )
}

/// A slot's text (`town_garrison_hover_other` 0x5C8080 with its third argument 0: the shared
/// [`Hints::other`] with the town's selects): nothing on a bar without an army.
fn slot(side: Side<'_>, (bar, n): (Bar, u16), texts: &Catalogue) -> Option<String> {
    let army = side.army?;
    let [creature, count] = army.get(usize::from(n)).copied().unwrap_or([-1, 0]);
    let names = names(creature, texts);
    let stack = names.as_ref().map(|(singular, plural)| Named {
        creature,
        count: i64::from(count),
        singular,
        plural,
    });
    Some(Hints::town(texts).other(bar, stack.as_ref()).0)
}

/// A creature's singular and plural (`creature.<n>`), none below 0; past 150 the empty names (the
/// original's, read past its table).
#[must_use]
pub fn names(creature: i32, texts: &Catalogue) -> Option<(String, String)> {
    let creature = u32::try_from(creature).ok()?;
    if creature > 150 {
        return Some((String::new(), String::new()));
    }
    let name = |count| texts.text(&format!("creature.{creature}"), &Args::new().count(count));
    Some((name(1), name(2)))
}

#[cfg(test)]
mod tests;
