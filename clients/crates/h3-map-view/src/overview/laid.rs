//! The Kingdom Overview's items in the executable's order (E24 L10, design-last §9.101): the
//! [`frame`] (0x51FA40), then a [`page`]'s labels (0x51E330) and rows (`kingdom_overview_draw`
//! 0x51BD50), each with what it shows.

use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::scrollbar::Scrollbar;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Area, Button, Caption, Def, Dialog, Frames, Item, Label, Picture, Shown, State};

use super::{
    CARRIED_SHOWN, FLAGS_SHOWN, HeroRow, KEY_ARTIFACTS, KEY_AVAILABLE, KEY_COUNT, KEY_GROWTH,
    KEY_LABEL, KEY_TAB, Kingdom, OverviewLayout, Page, RESOURCES, ROWS, Stack, Tab, TownRow,
    WORN_ROUND, WORN_SHOWN, id,
};

/// A place and a size.
type Rect = ([i32; 2], [i32; 2]);

/// A row's height.
const ROW: i32 = 116;
/// A creature's frame in `cprsmall.def` is its number and this.
const CREATURE_FRAMES: u32 = 2;
/// The step of a hero's stacks and skills, and of a town's creatures.
const STEP: i32 = 36;
const TOWN_STEP: i32 = 37;
/// The step of a hero's artifacts.
const ARTIFACT_STEP: i32 = 48;
/// The places of a town's army's slots from the first's (0x51BD50's two tables).
const PLACES: [[i32; 2]; 7] = [
    [0, 0],
    [36, 0],
    [72, 0],
    [108, 0],
    [18, 37],
    [54, 37],
    [90, 37],
];
/// The texts' alignments: left, centred, right.
const LEFT: u32 = 0;
const CENTRED: u32 = 1;
const RIGHT: u32 = 2;
/// The texts' colours.
const PLAIN: u32 = 1;
const HEADING: u32 = 7;
/// An artifact's button's caption's alignment (0x456CA0: centred both ways).
const CAPTION: u32 = 5;
/// The experience from which its text is in thousands (0x51D916).
const THOUSANDS: u32 = 10_000;

/// Items being laid out, with what they show.
struct Laid<'a> {
    layout: &'a OverviewLayout,
    texts: &'a Catalogue,
    items: Vec<Item>,
    shown: Shown,
}

/// The id of place `k` of the family starting at `family`.
fn of(family: u16, k: usize) -> u16 {
    family.saturating_add(u16::try_from(k).unwrap_or(0))
}

/// `k` as a pixel's or a step's count.
fn px(k: usize) -> i32 {
    i32::try_from(k).unwrap_or(0)
}

impl Laid<'_> {
    fn text(&self, key: &str) -> String {
        self.texts.text(key, &Args::new())
    }

    fn number(&self, key: &str, name: &'static str, value: i64) -> String {
        self.texts.text(key, &Args::new().number(name, value))
    }

    fn picture(&mut self, id: u16, picture: &str, (at, size): Rect) {
        self.items.push(Item::Picture(Picture {
            id,
            picture: String::from(picture),
            at,
            size: Some(size),
            hint: None,
        }));
    }

    fn def(&mut self, id: u16, def: &str, (at, size): Rect, frame: u32) {
        self.items.push(Item::Def(Def {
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
        }));
    }

    /// A label in the font `font` of the colour and alignment given, showing `text`.
    fn label(
        &mut self,
        id: u16,
        rect: Rect,
        (font, colour, align): (&str, u32, u32),
        text: String,
    ) {
        let (at, size) = rect;
        self.items.push(Item::Label(Label {
            id,
            at,
            size,
            font: String::from(font),
            font_palette: self.layout.font_palette.clone(),
            colour,
            align,
            hint: None,
            repeat: None,
        }));
        self.shown.texts.insert(id, text);
    }

    /// A label in the texts' font, colour 1.
    fn small(&mut self, id: u16, rect: Rect, align: u32, text: String) {
        let font = &self.layout.font;
        self.label(id, rect, (font, PLAIN, align), text);
    }

    /// A count in the counts' font, colour 1, to the right.
    fn count(&mut self, id: u16, rect: Rect, text: String) {
        let font = &self.layout.count_font;
        self.label(id, rect, (font, PLAIN, RIGHT), text);
    }

    fn button(
        &mut self,
        id: u16,
        def: &str,
        (at, size): Rect,
        [normal, pressed]: [u32; 2],
        caption: Option<Caption>,
    ) {
        self.items.push(Item::Button(Button {
            id,
            def: String::from(def),
            at,
            size,
            frames: Frames {
                normal,
                pressed,
                ..Frames::default()
            },
            hint: None,
            caption,
        }));
    }

    /// A creature's picture at `at`.
    fn creature(&mut self, id: u16, creature: u16, at: [i32; 2]) {
        let frame = u32::from(creature).saturating_add(CREATURE_FRAMES);
        let def = &self.layout.creatures;
        self.def(id, def, (at, [32, 32]), frame);
    }
}

/// The frame's items (0x51FA40) with what `kingdom` shows on it, its flags from the list's place
/// `flags`: the original's 32-bit arithmetic without a sign (0x51E6C1 to 0x51E6CB, 0x5215AF), so a
/// place below 0 leaves the first items hidden ([`super::Open`]'s "The flags").
#[must_use]
pub fn frame(
    layout: &OverviewLayout,
    kingdom: &Kingdom,
    flags: i32,
    texts: &Catalogue,
) -> (Dialog, Shown) {
    let mut l = Laid {
        layout,
        texts,
        items: Vec::new(),
        shown: Shown::default(),
    };
    l.picture(id::BACKGROUND, &layout.background, ([0, 0], [800, 600]));
    l.picture(id::TITLE, &layout.title, ([22, 4], [702, 20]));
    for k in 0..ROWS {
        let at = [23, 25 + ROW * px(k)];
        let frame = u32::try_from(k).unwrap_or(0);
        let slot = row_id(k, id::SLOT_BACK);
        l.def(slot, &layout.slot, (at, [701, 113]), frame);
    }
    l.picture(id::FLAGS_BACK, &layout.flags_back, ([731, 45], [66, 398]));
    for k in 0..FLAGS_SHOWN {
        let y = 57 * px(k);
        let (item, count) = (of(id::FLAGS, k), of(id::FLAG_COUNTS, k));
        let flag = place_of(flags, k).and_then(|at| kingdom.flags.get(at));
        let (frame, text) = flag.map_or((0, String::new()), |f| {
            let count = l.number(KEY_COUNT, "count", i64::from(f.count));
            (f.frame, count)
        });
        l.def(item, &layout.flags, ([739, 47 + y], [50, 50]), frame);
        l.small(count, ([739, 81 + y], [50, 16]), RIGHT, text);
        if flag.is_none() {
            hide(&mut l.shown, item);
            hide(&mut l.shown, count);
        }
    }
    for r in 0..RESOURCES {
        let frame = u32::try_from(r).unwrap_or(0);
        let rect = ([20 + 80 * px(r), 494], [68, 54]);
        l.def(of(id::MINES, r), &layout.mines, rect, frame);
    }
    for (r, &count) in kingdom.mines.iter().enumerate() {
        let text = l.number("map.hero.number", "number", i64::from(count));
        let rect = ([20 + 80 * px(r), 539], [68, 20]);
        l.small(of(id::MINE_COUNTS, r), rect, CENTRED, text);
    }
    let income = (kingdom.income).map_or_else(String::new, |gold| {
        l.number("map.hero.number", "number", i64::from(gold))
    });
    l.small(id::INCOME, ([590, 539], [126, 20]), CENTRED, income);
    l.items.push(Item::Area(Area {
        id: id::INCOME_AREA,
        at: [590, 505],
        size: [126, 57],
        hint: None,
    }));
    l.picture(id::STATUS_BACK, &layout.status, ([9, 555], [730, 19]));
    l.small(id::STATUS, ([9, 556], [730, 18]), CENTRED, String::new());
    for (item, y, frames) in [
        (id::FLAG_FIRST, 4, [0, 1]),
        (id::FLAG_LAST, 466, [2, 3]),
        (id::FLAG_BACK, 24, [4, 5]),
        (id::FLAG_ON, 446, [6, 7]),
    ] {
        let rect = ([733, y], [61, 18]);
        l.button(item, &layout.flag_buttons, rect, frames, None);
    }
    for (item, def, y, frames) in [
        (id::HEROES, &layout.button, 493, [0, 1]),
        (id::TOWNS, &layout.towns_button, 528, [0, 1]),
        (id::EXIT, &layout.button, 563, [3, 4]),
    ] {
        l.button(item, def, ([748, y], [48, 32]), frames, None);
    }
    for item in [id::BACKGROUND, id::TITLE] {
        l.shown.players.insert(item, kingdom.player);
    }
    let dialog = Dialog {
        place: [0, 0],
        shadow: None,
        items: l.items,
    };
    (dialog, l.shown)
}

/// The slot `frame` of the row `k` alone, by the id `id` and the DEF `def`.
pub(super) fn slot(id: u16, def: &str, k: usize, frame: u32) -> Item {
    Item::Def(Def {
        id,
        def: Some(String::from(def)),
        at: [22, 24 + ROW * px(k)],
        size: [701, 113],
        frame,
        mirrored: false,
        group: 0,
        creature: false,
        frames_of: None,
        repeat: None,
    })
}

/// The place in a list of the item shown at `k` from the list's place `top`, none below 0.
pub(super) fn place_of(top: i32, k: usize) -> Option<usize> {
    usize::try_from(top.saturating_add(px(k))).ok()
}

fn hide(shown: &mut Shown, id: u16) {
    shown.states.entry(id).or_default().hidden = true;
}

/// The id of item `item` of row `row`'s family.
#[must_use]
pub fn row_id(row: usize, item: u16) -> u16 {
    of(1, row).saturating_mul(id::ROW).saturating_add(item)
}

/// What a page shows of the kingdom: the page, its top row, each hero's artifacts' page and place
/// in its backpack by its place in the list.
#[derive(Debug, Clone, Copy)]
pub struct Shows<'a> {
    /// The page.
    pub page: Page,
    /// Its top row.
    pub top: usize,
    /// Each hero's page of artifacts.
    pub tabs: &'a [Tab],
    /// Each hero's place in its backpack.
    pub places: &'a [usize],
}

/// The items of the page `shows` of `kingdom` (0x51E330's labels, `kingdom_overview_draw`'s rows)
/// after the [`frame`]'s, with what they show.
#[must_use]
pub fn page(
    layout: &OverviewLayout,
    kingdom: &Kingdom,
    shows: Shows<'_>,
    texts: &Catalogue,
) -> (Vec<Item>, Shown) {
    let mut l = Laid {
        layout,
        texts,
        items: Vec::new(),
        shown: Shown::default(),
    };
    let labels: &[(&str, i32, i32)] = match shows.page {
        Page::Heroes => &[("heroes", 28, 250), ("skills", 435, 287)],
        Page::Towns => &[
            ("town", 28, 230),
            ("garrison", 266, 213),
            ("visitor", 499, 213),
        ],
    };
    for (k, &(context, x, width)) in labels.iter().enumerate() {
        let text = texts.text(KEY_LABEL, &Args::new().context(context));
        let look = (layout.title_font.as_str(), PLAIN, CENTRED);
        l.label(of(id::LABELS, k), ([x, 3], [width, 20]), look, text);
    }
    for k in 0..ROWS {
        let row = Row {
            id: row_id(k, 0),
            y: ROW * px(k),
        };
        let at = shows.top.saturating_add(k);
        match shows.page {
            Page::Heroes => {
                if let Some(hero) = kingdom.heroes.get(at) {
                    let tab = shows.tabs.get(at).copied().unwrap_or_default();
                    let place = shows.places.get(at).copied().unwrap_or(0);
                    l.hero(row, hero, (tab, place));
                }
            }
            Page::Towns => {
                if let Some(town) = kingdom.towns.get(at) {
                    l.town(row, town);
                }
            }
        }
    }
    (l.items, l.shown)
}

/// A row being laid out: its family and its top from the first's.
#[derive(Debug, Clone, Copy)]
struct Row {
    id: u16,
    y: i32,
}

impl Row {
    const fn at(self, [x, y]: [i32; 2]) -> [i32; 2] {
        [x, y + self.y]
    }
}

impl Laid<'_> {
    /// A hero's row (0x51D0C8 to 0x51E2DB).
    fn hero(&mut self, row: Row, hero: &HeroRow, (tab, place): (Tab, usize)) {
        let (layout, screen) = (self.layout, &hero.screen);
        let frame = if tab == Tab::Backpack { 5 } else { 4 };
        let (rid, at) = (row.id, |p: [i32; 2]| row.at(p));
        self.def(
            rid + id::SLOT,
            &layout.slot,
            (at([22, 24]), [701, 113]),
            frame,
        );
        let name = screen.name.clone();
        self.small(rid + id::NAME, (at([97, 31]), [185, 20]), LEFT, name);
        let portrait = (at([27, 30]), [58, 64]);
        self.picture(rid + id::PORTRAIT, &screen.portrait, portrait);
        for (k, (&value, frame)) in screen.primary.iter().zip(0..).enumerate() {
            let x = 100 + STEP * px(k);
            let text = self.number("map.hero.number", "number", i64::from(value));
            let value = of(rid + id::PRIMARY, k);
            self.small(value, (at([x + 2, 82]), [30, 20]), CENTRED, text);
            let icon = of(rid + id::PRIMARY_ICONS, k);
            self.def(icon, &layout.primary, (at([x, 50]), [32, 32]), frame);
        }
        let signed = |value: i8| u32::try_from(i32::from(value) + 3).unwrap_or(0);
        let size = [30, 20];
        let (luck, morale) = (signed(screen.luck), signed(screen.morale));
        self.def(rid + id::LUCK, &layout.luck, (at([246, 52]), size), luck);
        self.def(
            rid + id::MORALE,
            &layout.morale,
            (at([246, 77]), size),
            morale,
        );
        // Its stacks side by side: the place steps with a filled slot alone (0x51D7BF).
        let stacks = (screen.army.iter().enumerate()).filter_map(|(slot, s)| Some((slot, (*s)?)));
        for (k, (slot, (creature, count))) in stacks.enumerate() {
            let x = 28 + STEP * px(k);
            self.creature(of(rid + id::ARMY, slot), creature, at([x, 101]));
            let text = self.number("map.hero.number", "number", i64::from(count));
            let rect = (at([x + 11, 122]), [20, 11]);
            self.count(of(rid + id::COUNTS, slot), rect, text);
        }
        let icon = [32, 32];
        let specialty = (at([398, 30]), icon);
        self.def(
            rid + id::SPECIALTY,
            &layout.specialty,
            specialty,
            screen.specialty,
        );
        self.def(
            rid + id::EXPERIENCE,
            &layout.primary,
            (at([352, 29]), icon),
            4,
        );
        let experience = if screen.experience < THOUSANDS {
            self.number("map.hero.number", "number", i64::from(screen.experience))
        } else {
            let thousands = i64::from(screen.experience / 1000);
            self.number("map.status.thousands", "thousands", thousands)
        };
        let tiny = (layout.count_font.as_str(), PLAIN, CENTRED);
        let text = rid + id::EXPERIENCE_TEXT;
        self.label(text, (at([346, 49]), [48, 20]), tiny, experience);
        self.def(rid + id::MANA, &layout.primary, (at([302, 29]), icon), 5);
        let [mana, most] = screen.mana.map(i64::from);
        let args = Args::new().number("mana", mana).number("most", most);
        let points = self.texts.text("map.hero.mana", &args);
        let text = rid + id::MANA_TEXT;
        self.label(text, (at([294, 49]), [48, 20]), tiny, points);
        for (k, skill) in screen.skills.iter().enumerate() {
            let rect = (at([433 + STEP * px(k), 29]), icon);
            self.def(
                of(rid + id::SKILLS, k),
                &layout.secondary,
                rect,
                skill.frame,
            );
        }
        let label = self.text(KEY_ARTIFACTS);
        let rect = (at([294, 71]), [93, 20]);
        self.small(rid + id::ARTIFACTS, rect, CENTRED, label);
        self.artifacts(row, hero, (tab, place));
        for (item, context, x, of_tab) in [
            (id::EQUIPPED, "equipped", 386, Tab::Equipped),
            (id::MISC, "misc", 498, Tab::Misc),
            (id::BACKPACK, "backpack", 610, Tab::Backpack),
        ] {
            let caption = Caption {
                font: layout.font.clone(),
                font_palette: layout.font_palette.clone(),
                colour: HEADING,
                align: CAPTION,
            };
            let rect = (at([x, 70]), [108, 16]);
            self.button(rid + item, &layout.tab, rect, [0, 1], Some(caption));
            let text = self.texts.text(KEY_TAB, &Args::new().context(context));
            self.shown.texts.insert(rid + item, text);
            if tab == of_tab {
                let state = State {
                    selected: true,
                    ..State::default()
                };
                self.shown.states.insert(rid + item, state);
            }
        }
    }

    /// A hero's row's artifacts: nine worn positions of the page (an empty one hidden, which takes
    /// the mouse still), or eight of the backpack from `place`, round, with the arrows.
    fn artifacts(&mut self, row: Row, hero: &HeroRow, (tab, place): (Tab, usize)) {
        let (layout, rid) = (self.layout, row.id);
        let size = [44, 44];
        let first = match tab {
            Tab::Equipped => 0,
            Tab::Misc => WORN_SHOWN,
            Tab::Backpack => {
                let carried = hero.backpack.len();
                let shown = (0..CARRIED_SHOWN.min(carried))
                    .filter_map(|k| carried_at(hero, place, k).map(|&(artifact, _)| (k, artifact)));
                for (k, artifact) in shown {
                    let rect = (row.at([316 + ARTIFACT_STEP * px(k), 90]), size);
                    let item = of(rid + id::CARRIED, k);
                    self.def(item, &layout.artifacts, rect, artifact);
                }
                let [back, on] = &layout.arrows;
                for (item, def, x) in [(id::CARRIED_BACK, back, 291), (id::CARRIED_ON, on, 697)] {
                    let rect = (row.at([x, 90]), [22, 46]);
                    self.button(rid + item, def, rect, [0, 1], None);
                }
                return;
            }
        };
        for k in 0..WORN_SHOWN {
            let (artifact, _) = worn_at(hero, first, k);
            let rect = (row.at([292 + ARTIFACT_STEP * px(k), 90]), size);
            let item = of(rid + id::WORN, k);
            self.def(item, &layout.artifacts, rect, artifact.unwrap_or(0));
            if artifact.is_none() {
                hide(&mut self.shown, item);
            }
        }
    }

    /// A town's row (0x51BFC3 to 0x51D0C3).
    fn town(&mut self, row: Row, town: &TownRow) {
        let layout = self.layout;
        let (rid, at) = (row.id, |p: [i32; 2]| row.at(p));
        self.def(rid + id::SLOT, &layout.slot, (at([22, 24]), [701, 113]), 6);
        let name = (at([96, 32]), [132, 19]);
        self.small(rid + id::TOWN_NAME, name, LEFT, town.name.clone());
        let picture = (at([27, 30]), [58, 64]);
        self.def(rid + id::TOWN, &layout.towns, picture, town.picture);
        let size = [38, 38];
        self.def(
            rid + id::HALL,
            &layout.halls,
            (at([91, 55]), size),
            town.hall,
        );
        self.def(
            rid + id::FORT,
            &layout.forts,
            (at([133, 55]), size),
            town.fort,
        );
        let income = self.number("map.town.income", "income", i64::from(town.income));
        let rect = (at([180, 77]), [62, 20]);
        self.small(rid + id::TOWN_INCOME, rect, CENTRED, income);
        for (bar, (hero, x, first, counts)) in [
            (id::GARRISON_HERO, 265, id::GARRISON, id::GARRISON_COUNTS),
            (id::VISITOR, 497, id::VISITING, id::VISITING_COUNTS),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(led) = &town.heroes[bar] {
                self.picture(rid + hero, &led.portrait, (at([x, 30]), [58, 64]));
            }
            // The garrison's counts 20 wide at 347, the visitor's 28 at 571 (0x15B, 0x23B).
            let (left, width) = [(11, 20), (3, 28)][bar];
            for (slot, stack) in town.armies[bar].iter().enumerate() {
                let Some(stack) = stack else { continue };
                let [dx, dy] = PLACES[slot];
                let x = x + 71 + dx;
                self.creature(of(rid + first, slot), stack.creature, at([x, 27 + dy]));
                let text = self.number("map.hero.number", "number", i64::from(stack.count));
                let rect = (at([x + left, 48 + dy]), [width, 11]);
                self.count(of(rid + counts, slot), rect, text);
            }
        }
        for (item, key, x, width) in [
            (id::GROWN_LABEL, KEY_GROWTH, 26, 54),
            (id::SOLD_LABEL, KEY_AVAILABLE, 373, 56),
        ] {
            let text = self.text(key);
            let look = (layout.font.as_str(), HEADING, LEFT);
            self.label(rid + item, (at([x, 102]), [width, 32]), look, text);
        }
        for (k, dwelling) in town.dwellings.iter().enumerate() {
            let index = usize::from(dwelling.building.saturating_sub(super::open::DWELLING));
            let growth = self.number("map.town.growth", "growth", i64::from(dwelling.growth));
            let ids = [
                of(rid + id::GROWN, index),
                of(rid + id::GROWN_COUNTS, index),
                of(rid + id::SOLD, index),
                of(rid + id::SOLD_COUNTS, index),
            ];
            self.sold(row, (ids, k), &dwelling.sold, growth);
        }
        if let Some(portal) = &town.portal {
            let growth = self.text("map.town.portal");
            let ids = [
                rid + id::PORTAL_GROWN,
                rid + id::PORTAL_GROWTH,
                rid + id::PORTAL,
                rid + id::PORTAL_COUNT,
            ];
            self.sold(row, (ids, town.dwellings.len()), &portal.sold, growth);
        }
    }

    /// A creature a town sells at the place `k` of its row: the growth's picture and text, then
    /// what is available's, their `ids` in that order.
    fn sold(&mut self, row: Row, (ids, k): ([u16; 4], usize), sold: &Stack, growth: String) {
        let x = TOWN_STEP * px(k);
        let count = self.number("map.hero.number", "number", i64::from(sold.count));
        for (left, pair, text) in [
            (78, [ids[0], ids[1]], growth),
            (431, [ids[2], ids[3]], count),
        ] {
            self.creature(pair[0], sold.creature, row.at([left + x, 102]));
            let rect = (row.at([left + 3 + x, 123]), [28, 11]);
            self.count(pair[1], rect, text);
        }
    }
}

/// The artifact worn at the place `k` of a page whose first position is `first` (0x51DF5F to
/// 0x51DF82: round 18) with its scroll's spell.
pub(super) fn worn_at(hero: &HeroRow, first: usize, k: usize) -> (Option<u32>, Option<u16>) {
    let position = first.saturating_add(k) % WORN_ROUND;
    let screen = &hero.screen;
    (screen.artifacts[position], screen.scrolls[position])
}

/// The backpack's artifact at the place `k` shown from the hero's `place` in it, round.
pub(super) fn carried_at(hero: &HeroRow, place: usize, k: usize) -> Option<&(u32, Option<u16>)> {
    let at = place.saturating_add(k).checked_rem(hero.backpack.len());
    at.and_then(|at| hero.backpack.get(at))
}

/// The scroll bar's ticks for a page of `rows` rows (0x51E3B7: the rows less three past four,
/// else one).
#[must_use]
pub fn ticks(rows: usize) -> i32 {
    if rows > ROWS { px(rows - 3) } else { 1 }
}

/// `bar` given a page's `rows` and its `top` (0x51E3C2, 0x51E3DB: the ticks, then the value; four
/// rows or fewer the ticks alone).
pub(super) fn bar_set(bar: &mut Scrollbar, rows: usize, top: usize) {
    bar.set_ticks(ticks(rows));
    if rows > ROWS {
        bar.set_value(px(top));
    }
}
