//! The hall (E24 M7 T4c1; `docs/epics/E24-design-m7.md` §7.25, §7.27): the dialog a press on the
//! town's hall building opens (`town_hall_run` 0x5D27B0, `hall_dialog_create` 0x5C9BE0,
//! `hall_dialog_fill` 0x461190, `hall_dialog_proc` 0x461AB0) as its opening draws it, and its
//! hover.
//!
//! - **The slots** ([`HallArt`], the town table's per faction): each a chain's first building in
//!   `hall_slots` 0x66CF98's order with its column and row; the building a slot shows
//!   ([`shown`]) is `hall_dialog_fill`'s: a dwelling its upgrade once ever built, the guild,
//!   the forts, the halls and the Marketplace by the original's own tests (standing or ever
//!   built, as each reads), the faction's own steps (`next`: a horde its upgrade, the Castle's
//!   Tavern and Shipyard, the Rampart's Pond, the Fortress' 21) from the table.
//! - **A slot's look** ([`Look`]): from the town's buildings and the hall's offer ([`Facts`]: the
//!   engine's `TownOffer` by original id); the bar's and the mark's frames by it.
//! - **The hover** ([`Hall::hover`]): the item under the mouse (the kingdom bar's on top, then
//!   the hall's last first) and its text into the status bar, once an item ([`slot_text`],
//!   [`item_text`]).
//!
//! The facts are the caller's: the stills' from the engine's begun game and the kept treasury,
//! play's (M7 T4d) from the view and `GameQuery::TownOffer`. *Provisional* (M7's review list): the
//! layout's and the table's formats, the facts' shape.

use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Def, Dialog, Item, Label, Shown, State};
use serde::Deserialize;

use super::describe;
use super::hover::{FACTIONS, resource_hint};

/// The string catalogue's keys the hall shows texts by (`clients/text/keys.toml`; the buildings'
/// names are [`describe::KEYS`]' and [`super::hover::KEYS`]' `map.town.special`, the dwellings'
/// [`super::build::KEYS`]' `map.town.dwelling`, the resource bar's [`super::hover::KEYS`]').
pub const KEYS: [&str; 3] = [
    "map.town.hall-title",
    "map.town.hall-info",
    "map.town.hall-today",
];

/// The hall's items' ids (the original's, `hall_dialog_create`).
pub mod id {
    /// The background.
    pub const BACKGROUND: u16 = 0;
    /// A slot's bar, plus the slot's place.
    pub const BAR: u16 = 400;
    /// A slot's name.
    pub const NAME: u16 = 600;
    /// A slot's picture.
    pub const PICTURE: u16 = 700;
    /// A slot's mark.
    pub const MARK: u16 = 800;
    /// The status bar's text.
    pub const STATUS: u16 = 502;
    /// The title.
    pub const TITLE: u16 = 503;
    /// Exit.
    pub const EXIT: u16 = 0x7800;
    /// The kingdom bar's first amount (its date and areas follow, `crate::panels::id`).
    pub const AMOUNTS: u16 = 1001;
    /// Its last area.
    pub const LAST_AREA: u16 = 1015;
    /// Its first area.
    pub const AREAS: u16 = 1009;
}

/// The most slots a hall has (the ids' room between two kinds).
const SLOTS: u16 = 100;
/// The first level's dwelling; the seven follow, then their upgrades.
const DWELLING: u8 = 30;
/// The last base dwelling.
const LAST_DWELLING: u8 = 36;
/// The levels' step from a dwelling to its upgrade.
const UPGRADE: u8 = 7;
/// The Mage Guild's first level.
const GUILD: u8 = 0;
/// The Fort.
const FORT: u8 = 7;
/// The Citadel.
const CITADEL: u8 = 8;
/// The Castle.
const CASTLE: u8 = 9;
/// The Village Hall.
const VILLAGE_HALL: u8 = 10;
/// The Town Hall.
const TOWN_HALL: u8 = 11;
/// The City Hall.
const CITY_HALL: u8 = 12;
/// The Capitol (refused while the owner holds one).
pub(super) const CAPITOL: u8 = 13;
/// The Marketplace.
const MARKETPLACE: u8 = 14;
/// The Resource Silo.
const SILO: u8 = 15;
/// The Shipyard (refused without water).
pub const SHIPYARD: u8 = 6;

/// A faction's hall in the town table (`[faction.hall]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HallArt {
    /// Each slot in `hall_slots` 0x66CF98's order: [its chain's first building, its column 0 to
    /// 6, its row 0 to 4] (the grid of `hall_dialog_create`'s switch 0x5CA50B).
    pub slots: Vec<[u8; 3]>,
    /// The faction's own steps (`hall_dialog_fill`'s switch 0x461476).
    #[serde(default)]
    pub next: Vec<Next>,
    /// The highest Mage Guild a slot shows (3 the Castle's fourth level, 2 the Stronghold's and
    /// the Fortress' third, else 4).
    pub guild_top: u8,
    /// What the slots' names move by in x from the layout's place (the constructor's faction
    /// branches: the Castle's at the picture's x, every other's 1 pixel left, 0x5CA874).
    #[serde(default)]
    pub name_dx: i32,
}

/// A faction's own step of a slot: the slot of `first` shows `shows` once any of `ever` was ever
/// built or any of `standing` stands.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Next {
    /// The slot's first building.
    pub first: u8,
    /// What it shows then.
    pub shows: u8,
    /// Buildings ever built that turn it.
    #[serde(default)]
    pub ever: Vec<u8>,
    /// Buildings standing that turn it.
    #[serde(default)]
    pub standing: Vec<u8>,
}

/// The hall's layout (`[hall]` of `clients/map/layouts/town.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HallLayout {
    /// The dialog's corner.
    pub place: [i32; 2],
    /// The background's picture by the faction's slot count.
    pub backgrounds: Vec<Background>,
    /// A slot's corner by its column and row.
    pub grid: Grid,
    /// The dialog's own items: the background first (the slots' go after it), then the status
    /// bar, its text, the title and Exit.
    pub items: Vec<Item>,
    /// A slot's items.
    pub slot: SlotArt,
}

/// A background by slot count.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Background {
    /// The slot count.
    pub slots: usize,
    /// The picture.
    pub picture: String,
}

/// The slots' grid: a slot's corner the origin plus its column and row times the step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grid {
    /// Column 0's and row 0's corner.
    pub origin: [i32; 2],
    /// A column's step in x, a row's in y.
    pub step: [i32; 2],
}

/// A slot's items, each from the slot's corner.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotArt {
    /// The bar (its frame the look).
    pub bar: DefArt,
    /// The name.
    pub name: TextArt,
    /// The building's picture (the faction's hall icons' DEF, its frame the building).
    pub picture: Place,
    /// The mark (its frame the look, hidden for a building paid and buildable).
    pub mark: DefArt,
}

/// A DEF item's art.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefArt {
    /// The DEF.
    pub def: String,
    /// Its corner.
    pub at: [i32; 2],
    /// Its size.
    pub size: [i32; 2],
}

/// A place and a size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// The corner.
    pub at: [i32; 2],
    /// The size.
    pub size: [i32; 2],
}

/// A text item's art.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextArt {
    /// Its corner.
    pub at: [i32; 2],
    /// Its size.
    pub size: [i32; 2],
    /// The font.
    pub font: String,
    /// The palette the font's colours come from.
    pub font_palette: String,
    /// The text drawer's colour.
    pub colour: u32,
    /// The text drawer's alignment.
    pub align: u32,
}

impl TextArt {
    /// The label of `id` at the art's place moved by `by`.
    #[must_use]
    pub fn label(&self, id: u16, by: [i32; 2]) -> Item {
        Item::Label(Label {
            id,
            at: [self.at[0] + by[0], self.at[1] + by[1]],
            size: self.size,
            font: self.font.clone(),
            font_palette: self.font_palette.clone(),
            colour: self.colour,
            align: self.align,
            hint: None,
            repeat: None,
        })
    }
}

/// The DEF item of `id` showing `def`'s `frame` at `at`, `size`.
#[must_use]
pub fn def_item(id: u16, def: &str, (at, size): ([i32; 2], [i32; 2]), frame: u32) -> Item {
    Item::Def(Def {
        id,
        def: Some(String::from(def)),
        at,
        size,
        frame,
        mirrored: false,
        group: 0,
        creature: false,
        frames_of: None,
        repeat: None,
    })
}

/// What the hall reads of a town (each building by its original id): its buildings, the hall's
/// offer (the engine's `TownOffer`, `h3_game::TownOffer`), the refusals' facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts<'a> {
    /// The town's faction.
    pub faction: u8,
    /// The viewing player (the background's colours).
    pub viewer: u8,
    /// The buildings standing (+0x150).
    pub standing: &'a [u8],
    /// The buildings ever built (+0x158).
    pub every_built: &'a [u8],
    /// A building was built in it today (+0x2): every slot's text GENRLTXT 224.
    pub built_today: bool,
    /// The buildings it may still build some day (`town_build_possible`).
    pub possible: &'a [u8],
    /// The buildings the hall offers now (`town_buildable_now`, none when built today).
    pub buildable: &'a [u8],
    /// Those of them the current player's treasury pays.
    pub payable: &'a [u8],
    /// The owner holds a Capitol (`player_has_capitol`).
    pub holds_capitol: bool,
    /// The town has a boat spot (`town_has_boat_spot`): its Shipyard's water.
    pub water: bool,
    /// The town's owner is the current player (E24 M7 T4d2, design-m7 §7.30: the build dialog
    /// greys Build at its creation otherwise, `build_dialog_owner_test` 0x5D5AE2: an ally's
    /// town).
    pub own: bool,
}

/// A slot's look (`hall_dialog_fill`'s states).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Ever built: the gold bar and the check.
    Built,
    /// Buildable now and paid: the green bar, no mark.
    Paid,
    /// Buildable now, not paid: the red bar and the coin.
    Unpaid,
    /// Not buildable now, possible some day: the red bar and the cross.
    NotNow,
    /// Never buildable: the grey bar and the cross.
    Never,
}

impl Look {
    /// The look of `building` in `facts`' town.
    #[must_use]
    pub fn of(facts: &Facts<'_>, building: u8) -> Self {
        if facts.every_built.contains(&building) {
            Self::Built
        } else if facts.buildable.contains(&building) {
            if facts.payable.contains(&building) {
                Self::Paid
            } else {
                Self::Unpaid
            }
        } else if facts.possible.contains(&building) {
            Self::NotNow
        } else {
            Self::Never
        }
    }

    /// The bar's frame (`TPTHBar.def`).
    #[must_use]
    pub const fn bar(self) -> u32 {
        match self {
            Self::Built => 0,
            Self::Paid => 1,
            Self::Unpaid | Self::NotNow => 2,
            Self::Never => 3,
        }
    }

    /// The mark's frame (`TPTHChk.def`), none hidden.
    #[must_use]
    pub const fn mark(self) -> Option<u32> {
        match self {
            Self::Built => Some(0),
            Self::Paid => None,
            Self::Unpaid => Some(2),
            Self::NotNow | Self::Never => Some(1),
        }
    }
}

/// The building the slot of `first` shows (`hall_dialog_fill` 0x461190): a dwelling its upgrade
/// once ever built; the guild the level above the standing one (the faction's top at most), the
/// fourth's next once the fourth was ever built; the Fort the Citadel while it stands, the Castle
/// once the Citadel was ever built; the Village Hall the Town Hall while it stands, the Town Hall
/// the City Hall, the Capitol once the City Hall was ever built; the Marketplace the Silo once
/// ever built; the faction's own steps; else the first.
#[must_use]
pub fn shown(art: &HallArt, first: u8, standing: &[u8], every_built: &[u8]) -> u8 {
    let stands = |b: &u8| standing.contains(b);
    let built = |b: &u8| every_built.contains(b);
    match first {
        DWELLING..=LAST_DWELLING if built(&first) => first + UPGRADE,
        GUILD => (0..4u8)
            .find(|&level| {
                if level < 3 {
                    stands(&level)
                } else {
                    built(&level)
                }
            })
            .map_or(GUILD, |level| (level + 1).min(art.guild_top)),
        FORT if stands(&FORT) => CITADEL,
        FORT if built(&CITADEL) => CASTLE,
        VILLAGE_HALL if stands(&VILLAGE_HALL) => TOWN_HALL,
        VILLAGE_HALL if stands(&TOWN_HALL) => CITY_HALL,
        VILLAGE_HALL if built(&CITY_HALL) => CAPITOL,
        MARKETPLACE if built(&MARKETPLACE) => SILO,
        _ => art
            .next
            .iter()
            .find(|n| {
                n.first == first && (n.ever.iter().any(built) || n.standing.iter().any(stands))
            })
            .map_or(first, |n| n.shows),
    }
}

/// The name of `building` in a town of `faction` (`town_building_name` 0x4610E0): a dwelling's
/// DWELLING.TXT's, every other's [`describe::name`].
#[must_use]
pub fn name(faction: u8, building: u8, texts: &Catalogue) -> String {
    if (DWELLING..DWELLING + 2 * UPGRADE).contains(&building) {
        let faction = FACTIONS
            .get(usize::from(faction))
            .copied()
            .unwrap_or_default();
        texts.text(
            super::build::DWELLING_NAME,
            &Args::new().context(&alloc::format!("{faction}-{building}")),
        )
    } else {
        describe::name(faction, building, texts)
    }
}

/// HallInfo's line `context` with `name`.
fn info(context: &str, name: &str, texts: &Catalogue) -> String {
    texts.text(KEYS[1], &Args::new().context(context).text("name", name))
}

/// A slot's status text for `building` (`hall_dialog_proc` 0x461AB0): a town built today GENRLTXT
/// 224 for every slot; standing HallInfo 4; not buildable now the Capitol while the owner holds
/// one HallInfo 0, the Shipyard without water 1, never buildable 2, else 5; not paid 6; else 7.
#[must_use]
pub fn slot_text(facts: &Facts<'_>, building: u8, texts: &Catalogue) -> String {
    let name = name(facts.faction, building, texts);
    if facts.built_today {
        return texts.text(KEYS[2], &Args::new());
    }
    let context = if facts.standing.contains(&building) {
        "built"
    } else if !facts.buildable.contains(&building) {
        if building == CAPITOL && facts.holds_capitol {
            "capitol"
        } else if building == SHIPYARD && !facts.water {
            "water"
        } else if facts.possible.contains(&building) {
            "cannot"
        } else {
            "never"
        }
    } else if facts.payable.contains(&building) {
        "build"
    } else {
        "afford"
    };
    info(context, &name, texts)
}

/// An item's status text that is no slot's: Exit HallInfo 8, the kingdom bar's amounts, date and
/// areas their Help.txt short texts (as the town screen's), any other HallInfo 9.
#[must_use]
pub fn item_text(item: u16, texts: &Catalogue) -> String {
    match item {
        id::EXIT => info("exit", "", texts),
        id::AMOUNTS..id::AREAS => resource_hint(item - id::AMOUNTS, texts),
        id::AREAS..=id::LAST_AREA => resource_hint(item - id::AREAS, texts),
        _ => info("options", "", texts),
    }
}

/// The hall open: its dialog and what its items show, the kingdom bar beside it, the building
/// each slot shows, the item the hover last named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hall {
    /// The dialog.
    pub dialog: Dialog,
    /// What its items show.
    pub shown: Shown,
    /// The building each slot shows, by its place.
    pub slots: Vec<u8>,
    /// The item the hover last named (the town manager's +0x194).
    last: Option<u16>,
}

impl Hall {
    /// The hall of `facts`' town as `hall_dialog_create` and `hall_dialog_fill` build it from
    /// `layout`, the faction's `art` and its hall icons' DEF `icons`: the background by the slot
    /// count in the viewer's colours, each slot's bar, name, picture and mark by its building's
    /// look, the title, the status text empty.
    #[must_use]
    pub fn open(
        layout: &HallLayout,
        (art, icons): (&HallArt, &str),
        facts: &Facts<'_>,
        texts: &Catalogue,
    ) -> Self {
        let mut items = layout.items.clone();
        let mut shown = Shown::default();
        let background = layout
            .backgrounds
            .iter()
            .find(|b| b.slots == art.slots.len())
            .map(|b| b.picture.clone())
            .unwrap_or_default();
        shown.pictures.insert(id::BACKGROUND, background);
        shown.players.insert(id::BACKGROUND, facts.viewer);
        shown
            .texts
            .insert(id::TITLE, texts.text(KEYS[0], &Args::new()));
        shown.texts.insert(id::STATUS, String::new());
        let slot = &layout.slot;
        let mut slots = Vec::new();
        let mut added = Vec::new();
        for (k, &[first, column, row]) in (0..SLOTS).zip(&art.slots) {
            let building = shown_building(art, first, facts);
            slots.push(building);
            let corner = [
                layout.grid.origin[0] + layout.grid.step[0] * i32::from(column),
                layout.grid.origin[1] + layout.grid.step[1] * i32::from(row),
            ];
            let at = |place: [i32; 2], size: [i32; 2]| {
                ([corner[0] + place[0], corner[1] + place[1]], size)
            };
            let look = Look::of(facts, building);
            let bar = &slot.bar;
            added.push(def_item(
                id::BAR + k,
                &bar.def,
                at(bar.at, bar.size),
                look.bar(),
            ));
            added.push(
                slot.name
                    .label(id::NAME + k, [corner[0] + art.name_dx, corner[1]]),
            );
            shown
                .texts
                .insert(id::NAME + k, name(facts.faction, building, texts));
            let picture = &slot.picture;
            let place = at(picture.at, picture.size);
            added.push(def_item(id::PICTURE + k, icons, place, u32::from(building)));
            let mark = &slot.mark;
            let frame = look.mark();
            added.push(def_item(
                id::MARK + k,
                &mark.def,
                at(mark.at, mark.size),
                frame.unwrap_or_default(),
            ));
            if frame.is_none() {
                shown.states.insert(
                    id::MARK + k,
                    State {
                        hidden: true,
                        ..State::default()
                    },
                );
            }
        }
        // The slots' items after the background (the constructor's order).
        let rest = items.split_off(1);
        items.extend(added);
        items.extend(rest);
        Self {
            dialog: Dialog {
                place: layout.place,
                shadow: None,
                items,
            },
            shown,
            slots,
            last: None,
        }
    }

    /// The building of a slot's name, picture or mark `item` (its bar none).
    #[must_use]
    pub fn building(&self, item: u16) -> Option<u8> {
        [id::NAME, id::PICTURE, id::MARK]
            .into_iter()
            .find(|&base| (base..base + SLOTS).contains(&item))
            .and_then(|base| self.slots.get(usize::from(item - base)).copied())
    }

    /// The item under `point`: the last of `bar`'s items (the kingdom bar, added after the hall's;
    /// the client's wide amounts none), then of the hall's, whose area holds it (hidden ones
    /// too: a paid slot's mark).
    #[must_use]
    pub fn under(&self, bar: &Dialog, point: [i32; 2]) -> Option<u16> {
        let found = |dialog: &Dialog| -> Option<u16> {
            let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
            dialog
                .items
                .iter()
                .rev()
                .filter(|item| item.id() <= id::LAST_AREA || item.id() == id::EXIT)
                .find(|item| {
                    item.area().is_some_and(|([left, top], [w, h])| {
                        (left..left + w).contains(&x) && (top..top + h).contains(&y)
                    })
                })
                .map(Item::id)
        };
        found(bar).or_else(|| found(&self.dialog))
    }

    /// The mouse moved to `point` (`hall_dialog_proc`'s message 4): for an item other than the
    /// last named its text into the status bar ([`slot_text`] for a slot's, else
    /// [`item_text`]); whether the text was set.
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
        let text = self.building(item).map_or_else(
            || item_text(item, texts),
            |building| slot_text(facts, building, texts),
        );
        self.shown.texts.insert(id::STATUS, text);
        true
    }

    /// The status bar's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.shown.texts.get(&id::STATUS).map_or("", String::as_str)
    }
}

/// The building a slot shows ([`shown`]) in `facts`' town.
fn shown_building(art: &HallArt, first: u8, facts: &Facts<'_>) -> u8 {
    shown(art, first, facts.standing, facts.every_built)
}

#[cfg(test)]
mod tests;
