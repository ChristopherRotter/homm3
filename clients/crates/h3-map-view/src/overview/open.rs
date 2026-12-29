//! The Kingdom Overview on the screen (E24 L10, design-last §9.102 to §9.104): its page, its rows'
//! places, what shows over it, and what each input makes of them.
//!
//! The original's rules:
//! - **A button** at its release (`kingdom_overview_proc` 0x521960's 0x200/13): a page's its page
//!   at its remembered top row; a hero's artifacts' its page of them; an arrow of the backpack a
//!   place on or back, round, only past eight: *on* from nine artifacts, *back* from ten and round
//!   one fewer, so that back from the first place skips the last (0x521BE2 to 0x521C6C: the last
//!   place taken for the count; MCL-Q573: `bugs` fixed, back as on); the exit closes.
//! - **The flags** ([`flags_moved`], 0x51E7F0, compared without a sign): to the first, to the last
//!   seven, one back while above the first, one on. With fewer than seven the last seven begin
//!   above the first, the flags at the column's foot, and one on leaves the first out (MCL-Q574:
//!   `bugs` fixed, the list stands while every kind shows).
//! - **The keys** (0x522177, at the key's going down): Home and End the first and the last rows,
//!   Page Up and Page Down four; the scroll bar keeps its thumb and its value until a page's or an
//!   artifacts' button sets the value (MCL-Q575: `bugs` fixed, it follows). With fewer than four
//!   rows End and Page Down begin above the first, where the executable reads past its lists
//!   (MCL-Q576): here the first. H, T and Enter are the buttons'.
//! - **What a change draws** (recorded): a page's turn and a row's change the items 100 to 999 alone
//!   (0x51E657, `kingdom_overview_draw`), so the scroll bar's thumb stays where it was drawn, its value
//!   set all the same, and what the old rows' slots cover beyond the empty ones stays under the new
//!   ones (a line of the rows the new page has none of); drawn whole again after a hero's screen
//!   (0x51EFD9, 0x51F58D). The flags' buttons draw it whole too (0x51E7E4, 0x51E89E) but show their
//!   column alone (0x51E8A1, 0x521A38): the rest comes to the screen with the next change that
//!   shows the window. MCL-Q579: `bugs` fixed, whole each time.
//! - **The page and both top rows** are kept from one opening to the next ([`Memory`], 0x69CC54 and
//!   0x69CC58), whoever opens it; the artifacts' pages and places begin anew.
//! - **The hover** (0x520E30): the status line at a move onto another item than the last; over the
//!   empty slot of a row more than one past the last it stays as it was (0x520E85).
//! - **A press** (`kingdom_overview_click` 0x51EE50), at the button's going down: a hero's portrait,
//!   a visitor's and a garrison hero's its hero screen; a stack its creature dialog (the left's
//!   with its Dismiss and Upgrade, the right's held); an artifact its description, the Spell Book
//!   the spell book; a skill, morale, luck, the experience, the spell points and the specialty
//!   their texts, a flagged resource's of the bar its help: the left's in an OK box, the right's
//!   held; a town's picture closes the window for its screen; a creature available the hire (the
//!   left) or its popup (the right); the buttons' helps by the right button alone.
//!
//! *Provisional* (the agent's): the wheel moves the bar as the client's other lists' do; a hover
//! while a button is held does nothing, as the other windows'.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_protocol::wire::game::{GameCommand, TownArmy};
use h3_render::Bugs;
use h3_ui::edit::RETURN;
use h3_ui::input::{Did, Held, Input};
use h3_ui::message::{self, Key, MessageBox, Outcome, Picture, Style};
use h3_ui::press::Samples;
use h3_ui::scrollbar::Scrollbar;
use h3_ui::stats::{Memory as Stats, StatsLayout};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Draw, Item, Shown};

use super::laid::{Shows, bar_set, carried_at, frame, page, row_id, worn_at};
use super::{
    CARRIED_SHOWN, FLAGS_SHOWN, HeroRow, KEY_HELP, KEY_HINT, KEY_VIEW, Kingdom, OverviewLayout,
    Page, ROWS, SLOTS, Tab, TownRow, WORN_SHOWN, id,
};
use crate::creature::{self, Asks, At, Sources, Whose};
use crate::hero::{self, Told};
use crate::town::dwelling::{self, DwellingArt};
use crate::town::hover::{resource_help, resource_hint};

/// The first dwelling (a creature's index is its building less this).
pub(super) const DWELLING: u8 = 30;
/// The creature dialog's place over the window (0x51F00E's 0x77, 0x14).
pub const CREATURE_AT: [i32; 2] = [119, 20];
/// The keys by their scan codes: Home, Page Up, End, Page Down, H, T.
const HOME: u8 = 0x47;
const PAGE_UP: u8 = 0x49;
const END: u8 = 0x4F;
const PAGE_DOWN: u8 = 0x51;
const H: u8 = 0x23;
const T: u8 = 0x14;
/// The resource bar's items: its amounts and its date (1001 to 1008), then its areas (to 1015).
const AMOUNTS: u16 = 1001;
const AREAS: u16 = 1009;
const LAST_AREA: u16 = 1015;

/// The ids of the slots left under the rows' ([`left_under`]; the executable's are pixels alone).
const UNDER: u16 = 0xF100;

/// What the window keeps from one opening to the next (0x69CC54, 0x69CC58).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Memory {
    /// The page last shown.
    pub page: Page,
    /// Each page's top row, the heroes' first.
    pub tops: [usize; 2],
}

/// What the host lays out over the window ([`child`]) and gives back with [`Open::give`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// A box: an OK box (the left button's), or `held` by the right one.
    Told {
        /// The text, its picture and its top.
        told: Told,
        /// The right button's.
        held: bool,
    },
    /// A stack's creature dialog: modal, or held by the right button.
    Creature {
        /// The stack.
        at: At,
        /// The town's bar it is on (the Upgrade's), none on the heroes' page.
        army: Option<TownArmy>,
        /// The left button's.
        modal: bool,
        /// Its Dismiss offered.
        dismiss: bool,
    },
    /// The popup of the creature the building `building` of the town at the row `row` sells.
    Dwelling {
        /// The town's place in its list.
        town: usize,
        /// The building (the original's; the Portal's 22).
        building: u8,
    },
}

/// What shows over the window while it runs: every input is its until it closes.
#[derive(Debug, Clone, PartialEq)]
pub enum Child {
    /// A told text's box (its OK).
    Box(message::Open),
    /// A box held by the right button.
    Popup(MessageBox),
    /// A creature's dialog run modally.
    Creature(creature::Open),
    /// One held by the right button.
    Held(creature::Open),
    /// A creature's popup of what a town sells, held.
    Dwelling(Dialog, Shown),
}

impl Child {
    /// Whether the right button holds it.
    #[must_use]
    pub const fn held(&self) -> bool {
        matches!(self, Self::Popup(_) | Self::Held(_) | Self::Dwelling(..))
    }

    /// What it draws, a player's colours from the palette `players`.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let of = |message: &MessageBox| message.dialog.draws(&message.shown, players);
        match self {
            Self::Box(open) => open.boxes().flat_map(of).collect(),
            Self::Popup(message) => of(message),
            Self::Creature(open) | Self::Held(open) => open.boxes().flat_map(of).collect(),
            Self::Dwelling(dialog, shown) => dialog.draws(shown, players),
        }
    }
}

/// What the kingdom is read again after ([`Open::again`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// An answer of the engine's came.
    Told,
    /// A command of a stack's creature dialog.
    Stack,
    /// A hire.
    Hire,
    /// A hero's screen.
    Hero,
}

/// What an input did to the window, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The window changed: draw it again.
    Changed,
    /// Lay this out over the window and give it back ([`Open::give`]).
    Open(Opening),
    /// Lay this description (its text and picture) out as a popup and give it back
    /// ([`Open::describe`]): a right press over the creature dialog run modally.
    Described(String, Option<Picture>),
    /// The engine's command of the creature dialog's question (a dismissal, an upgrade): the host
    /// sends it, then gives the window the kingdom after it ([`Open::again`]).
    Command(GameCommand),
    /// This hero's screen over the window, without Dismiss; the kingdom again at its close.
    Hero(u16),
    /// This hero's spell book over the window, to look at.
    Book(u16),
    /// The hire of the creature a building of a town sells; the kingdom again at its close.
    Hire {
        /// The town.
        town: u16,
        /// The building (the original's).
        building: u8,
    },
    /// The window closed for this town's screen.
    Town(u16),
    /// The window closed.
    Closed,
}

/// What the status line says of an item.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Hint {
    /// This text.
    Text(String),
    /// What it said before.
    Kept,
}

/// The window open.
#[derive(Debug, Clone)]
pub struct Open<'a> {
    layout: &'a OverviewLayout,
    texts: &'a Catalogue,
    kingdom: Kingdom,
    memory: Memory,
    /// Each hero's page of artifacts and place in its backpack, by its place in the list.
    tabs: Vec<Tab>,
    places: Vec<usize>,
    /// The flags' list's place.
    flags: i32,
    /// Its items and what they show, then the kingdom's resource bar's.
    dialog: Dialog,
    shown: Shown,
    resources: (&'a Dialog, Shown),
    bar: Scrollbar,
    /// The bar as it was last drawn, and the frames of the rows' slots drawn since the window was
    /// drawn whole, the last on top (the module's "What a change draws").
    drawn_bar: Scrollbar,
    under: [Vec<u32>; ROWS],
    /// The bar as the flags' buttons drew it with the whole window, which the screen shows with the
    /// next whole show ([`Open::flagged`]); none once it did.
    unshown: Option<Scrollbar>,
    hiring: bool,
    input: Input,
    samples: Samples,
    /// The item last entered.
    hovered: Option<u16>,
    status: String,
    child: Option<Child>,
    /// The creature dialogs' memory.
    stats: Stats,
    mouse: [i32; 2],
    /// Whether the last input was a key's: its close or answer writes no hover ([`Open::again`]).
    keyed: bool,
    /// The profile, of its display's slips too (the module's documentation; `MCL-QUIRK-146`'s is
    /// [`super::Sources::bugs`]).
    bugs: Bugs,
}

/// The flags' list moved by its button `button` from its place `top` over `count` kinds
/// (0x521A1A, 0x521A22, 0x51E7F0): compared without a sign, as the executable's.
#[must_use]
pub fn flags_moved(button: u16, top: i32, count: usize) -> i32 {
    let shown = i32::try_from(FLAGS_SHOWN).unwrap_or(0);
    let last = i32::try_from(count).unwrap_or(i32::MAX).wrapping_sub(shown);
    let below = top.cast_unsigned() < last.cast_unsigned();
    match button {
        id::FLAG_FIRST => 0,
        id::FLAG_BACK if top > 0 => top - 1,
        id::FLAG_ON if below => top.saturating_add(1),
        id::FLAG_LAST if below => last,
        _ => top,
    }
}

/// A page's top row `top` within its `rows` (0x51E380 to 0x51E3A3).
fn within(top: usize, rows: usize) -> usize {
    top.min(rows.saturating_sub(ROWS))
}

impl<'a> Open<'a> {
    /// The window of `kingdom` opened with `layout` and `texts` over the resource bar `bar` (the
    /// town layout's, `[kingdom_bar]`) showing `resources`, at the page and rows `memory` keeps, in
    /// the profile `bugs`.
    #[must_use]
    pub fn new(
        (layout, texts): (&'a OverviewLayout, &'a Catalogue),
        kingdom: Kingdom,
        (bar, resources): (&'a Dialog, Shown),
        memory: Memory,
        bugs: Bugs,
    ) -> Self {
        let mut open = Self {
            layout,
            texts,
            tabs: vec![Tab::default(); kingdom.heroes.len()],
            places: vec![0; kingdom.heroes.len()],
            kingdom,
            memory,
            flags: 0,
            dialog: Dialog {
                place: [0, 0],
                shadow: None,
                items: Vec::new(),
            },
            shown: Shown::default(),
            resources: (bar, resources),
            bar: Scrollbar::new(layout.bar.clone(), bugs),
            drawn_bar: Scrollbar::new(layout.bar.clone(), bugs),
            under: Default::default(),
            unshown: None,
            hiring: false,
            input: Input::new(bugs),
            samples: Samples::default(),
            hovered: None,
            status: String::new(),
            child: None,
            stats: Stats::new(bugs),
            mouse: [0, 0],
            keyed: false,
            bugs,
        };
        open.turned();
        open.whole();
        open
    }

    /// What it keeps for its next opening.
    #[must_use]
    pub const fn memory(&self) -> Memory {
        self.memory
    }

    /// The kingdom it shows.
    #[must_use]
    pub const fn kingdom(&self) -> &Kingdom {
        &self.kingdom
    }

    /// The status line.
    #[must_use]
    pub fn status(&self) -> &str {
        &self.status
    }

    /// What shows over the window, if anything.
    #[must_use]
    pub const fn child(&self) -> Option<&Child> {
        self.child.as_ref()
    }

    /// What shows over the window, to change what it draws.
    pub const fn child_mut(&mut self) -> Option<&mut Child> {
        self.child.as_mut()
    }

    /// The towns whose rows show, by their places in the list: none on the heroes' page.
    #[must_use]
    pub fn towns_shown(&self) -> Vec<u16> {
        match self.memory.page {
            Page::Heroes => Vec::new(),
            Page::Towns => (self.kingdom.towns.iter().skip(self.top()).take(ROWS))
                .map(|t| t.town)
                .collect(),
        }
    }

    fn rows(&self) -> usize {
        match self.memory.page {
            Page::Heroes => self.kingdom.heroes.len(),
            Page::Towns => self.kingdom.towns.len(),
        }
    }

    const fn side(&self) -> usize {
        match self.memory.page {
            Page::Heroes => 0,
            Page::Towns => 1,
        }
    }

    const fn top(&self) -> usize {
        self.memory.tops[self.side()]
    }

    const fn set_top(&mut self, top: usize) {
        self.memory.tops[self.side()] = top;
    }

    /// The page drawn anew (0x51E330): its top row within its rows, the bar's ticks and value, its
    /// items.
    fn turned(&mut self) {
        let rows = self.rows();
        let top = within(self.top(), rows);
        self.set_top(top);
        bar_set(&mut self.bar, rows, top);
        self.built();
    }

    /// The rows' items built again and drawn over what the window shows: the whole of it, what the
    /// flags' buttons drew and did not show with it ([`Self::flagged`]).
    fn built(&mut self) {
        if self.bugs == Bugs::Fixed {
            self.whole();
            return;
        }
        self.unshown.take().into_iter().for_each(|bar| {
            self.drawn_bar = bar;
            self.under = Default::default();
        });
        for (k, under) in self.under.iter_mut().enumerate() {
            if let Some(Item::Def(slot)) = self.dialog.item(row_id(k, id::SLOT)) {
                under.retain(|&frame| frame != slot.frame);
                under.push(slot.frame);
            }
        }
        self.laid();
    }

    /// The flags' list moved: the window drawn whole (0x51E7E4, 0x51E89E) and its flags' column shown
    /// alone (0x51E8A1, 0x521A38), so the bar's thumb and the slots' leftovers stay on the screen
    /// until the window is next shown whole.
    fn flagged(&mut self) {
        if self.bugs == Bugs::Fixed {
            self.whole();
            return;
        }
        self.unshown = Some(self.bar.clone());
        self.laid();
    }

    /// The window drawn and shown whole: as it opens, after a hero's screen over it.
    pub fn whole(&mut self) {
        self.unshown = None;
        self.drawn_bar = self.bar.clone();
        self.under = Default::default();
        self.laid();
    }

    /// The window's items and what they show, laid out again: a button held stays pressed.
    fn laid(&mut self) {
        let (mut dialog, mut shown) = frame(self.layout, &self.kingdom, self.flags, self.texts);
        let shows = Shows {
            page: self.memory.page,
            top: self.top(),
            tabs: &self.tabs,
            places: &self.places,
        };
        let (items, of_page) = page(self.layout, &self.kingdom, shows, self.texts);
        dialog.items.extend(items);
        let under = left_under(&self.layout.slot, &self.under);
        dialog.items.splice(1..1, under);
        shown.states.extend(of_page.states);
        shown.texts.extend(of_page.texts);
        let current = match self.memory.page {
            Page::Heroes => id::HEROES,
            Page::Towns => id::TOWNS,
        };
        shown.states.entry(current).or_default().disabled = true;
        shown.states.entry(id::EXIT).or_default().disabled = self.hiring;
        shown.texts.insert(id::STATUS, self.status.clone());
        if let Some(Held::Button { id, over: true } | Held::Key { id, .. }) = self.input.held() {
            shown.states.entry(*id).or_default().pressed = true;
        }
        (self.dialog, self.shown) = (dialog, shown);
    }

    /// The kingdom as it is now `after` what changed it (`kingdom_overview_draw` with 1, 1) with the
    /// resource bar's `resources`: the page, its rows, the artifacts' pages and places kept, the
    /// status line written for the item under the mouse after one the mouse gave. The original
    /// writes the resource bar after a hire alone (0x51F714: an Upgrade's gold stays as it was;
    /// MCL-Q579).
    pub fn again(&mut self, kingdom: Kingdom, resources: Shown, after: After) -> Answer {
        self.kingdom = kingdom;
        if after == After::Hire || self.bugs == Bugs::Fixed {
            self.resources.1 = resources;
        }
        self.tabs.resize(self.kingdom.heroes.len(), Tab::default());
        self.places.resize(self.kingdom.heroes.len(), 0);
        let top = within(self.top(), self.rows());
        self.set_top(top);
        match after {
            After::Hero => self.whole(),
            After::Told | After::Stack | After::Hire => self.built(),
        }
        self.hover_again();
        Answer::Changed
    }

    /// The hire of what a town sells runs over the window or not: the original shows the exit's
    /// button disabled meanwhile (recorded, `hire/hire`: the hire's Recruit has its id; MCL-Q579).
    pub fn hiring(&mut self, hiring: bool) {
        self.hiring = hiring && self.bugs == Bugs::Original;
        self.laid();
    }

    /// The item of the window or of its resource bar that takes the mouse at `point`: the last
    /// added whose box holds it and which is not disabled, a hidden one too (`dialog_item_at`
    /// 0x5FF3E0 tests the enabled bit alone: a worn position without an artifact); with
    /// `disabled` a disabled button too (the right press's, `def_button_message` 0x4567AD, and the
    /// hover's: the current page's button names itself, recorded).
    fn under(&self, point: [i32; 2], disabled: bool) -> Option<&Item> {
        let of = |dialog: &'_ Dialog, shown: &Shown, item: &Item| {
            let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
            let button = matches!(item, Item::Button(_));
            (!shown.state(item.id()).disabled || (disabled && button))
                && item.area().is_some_and(|([left, top], [w, h])| {
                    (left..left.saturating_add(w)).contains(&x)
                        && (top..top.saturating_add(h)).contains(&y)
                })
        };
        let (bar, shows) = (self.resources.0, &self.resources.1);
        (self.dialog.items.iter().rev())
            .find(|item| of(&self.dialog, &self.shown, item))
            .filter(|item| item.id() != id::BACKGROUND && item.id() < UNDER)
            .or_else(|| {
                // Its last ids are the fixed profile's wide amounts, none of the original's.
                let items = bar.items.iter().filter(|item| item.id() <= LAST_AREA);
                items.rev().find(|item| of(bar, shows, item))
            })
    }

    /// The row and the item of its family `id` is, and the row's place in the page's list.
    fn row_of(&self, id: u16) -> Option<(usize, u16)> {
        let family = id.checked_sub(id::ROW).filter(|_| id < AMOUNTS - 1)?;
        let row = usize::from(family / id::ROW);
        Some((self.top().saturating_add(row), family % id::ROW))
    }

    fn hero_at(&self, at: usize) -> Option<&HeroRow> {
        self.kingdom.heroes.get(at)
    }

    /// The artifact shown at the item `item` of the row of `hero` at `at` with its scroll's spell:
    /// none for no such place, `Some(None)` for a position without one.
    fn artifact_at(
        &self,
        (at, hero): (usize, &HeroRow),
        item: u16,
    ) -> Option<(Option<u32>, Option<u16>)> {
        if let Some(k) = place(id::WORN, item, WORN_SHOWN) {
            let first = match self.tabs.get(at) {
                Some(Tab::Misc) => WORN_SHOWN,
                _ => 0,
            };
            return Some(worn_at(hero, first, k));
        }
        let from = self.places.get(at).copied().unwrap_or(0);
        (place(id::CARRIED, item, CARRIED_SHOWN))
            .and_then(|k| carried_at(hero, from, k))
            .map(|&(artifact, spell)| (Some(artifact), spell))
    }

    /// What the status line says of item `item` (0x520E30).
    fn hint(&self, item: Option<u16>) -> Hint {
        let plain = |key: &str| self.texts.text(key, &Args::new());
        let of = |context: &str| self.texts.text(KEY_HINT, &Args::new().context(context));
        let Some(item) = item else {
            return Hint::Text(String::new());
        };
        if let Some((at, own)) = self.row_of(item) {
            if at > self.rows() {
                return Hint::Kept;
            }
            return Hint::Text(match self.memory.page {
                Page::Heroes => self.hero_hint(at, own),
                Page::Towns => (self.kingdom.towns.get(at))
                    .map_or_else(String::new, |town| self.town_hint(town, own)),
            });
        }
        Hint::Text(match item {
            id::INCOME_AREA => plain("map.town.daily-income"),
            id::MINES..id::STATUS_BACK => (self.texts)
                .known(&alloc::format!("mine.{}", item - id::MINES), &Args::new())
                .unwrap_or_default(),
            id::HEROES => of("heroes"),
            id::TOWNS => of("towns"),
            AMOUNTS..AREAS => resource_hint(item - AMOUNTS, self.texts),
            AREAS..=LAST_AREA => resource_hint(item - AREAS, self.texts),
            _ => place(id::FLAGS, item, FLAGS_SHOWN)
                .and_then(|k| super::laid::place_of(self.flags, k))
                .and_then(|k| self.kingdom.flags.get(k))
                .map_or_else(String::new, |flag| flag.name.clone()),
        })
    }

    fn view(&self, creature: &str) -> String {
        (self.texts).text(KEY_VIEW, &Args::new().text("creature", creature))
    }

    fn hero_hint(&self, at: usize, item: u16) -> String {
        let Some(hero) = self.hero_at(at) else {
            return String::new();
        };
        let of = |context: &str| self.texts.text(KEY_HINT, &Args::new().context(context));
        let screen = |item: u16| hero::hint(&hero.screen, Some(item), self.texts);
        match item {
            id::PORTRAIT => screen(hero::PORTRAIT),
            id::EQUIPPED => of("equipped"),
            id::MISC => of("misc"),
            id::BACKPACK => of("backpack"),
            id::ARMY..id::WORN => {
                let slot = usize::from(item - id::ARMY) % SLOTS;
                let plural = hero.screen.plurals.get(slot).cloned().flatten();
                plural.map_or_else(String::new, |name| self.view(&name))
            }
            id::WORN..id::ARTIFACTS => (self.artifact_at((at, hero), item))
                .map_or_else(String::new, |(artifact, _)| {
                    hero::artifact_hint(self.texts, artifact)
                }),
            id::SKILLS..id::PRIMARY_ICONS => place(id::SKILLS, item, hero::SKILL_PLACES)
                .map_or_else(String::new, |k| screen(place_id(hero::SKILLS, k))),
            _ => shown_by_the_screen(item).map_or_else(String::new, screen),
        }
    }

    fn town_hint(&self, town: &TownRow, item: u16) -> String {
        let hero = |bar: usize| {
            town.heroes[bar].as_ref().map_or_else(String::new, |h| {
                let args = Args::new().text("hero", &h.name).text("class", &h.class);
                self.texts.text("map.hero.hint.portrait", &args)
            })
        };
        let grows = |name: &str| {
            let args = Args::new().text("creature", name);
            self.texts.text("map.town.growth-hint", &args)
        };
        match item {
            id::VISITOR => hero(1),
            id::GARRISON_HERO => hero(0),
            id::GARRISON..id::SOLD | id::VISITING..id::TOWN_INCOME => {
                let (bar, slot) = stack_of(item);
                (town.armies[bar][slot].as_ref())
                    .map_or_else(String::new, |stack| self.view(&stack.name))
            }
            _ => match sold_of(town, item) {
                Some((dwelling, true)) => grows(&dwelling.sold.name),
                Some((dwelling, false)) => self.view(&dwelling.sold.name),
                None => String::new(),
            },
        }
    }

    /// The status line written for the item under the mouse when it is another than the last;
    /// whether it was. Nothing while a button is held.
    pub fn hover(&mut self, point: [i32; 2]) -> bool {
        if self.input.holds_button() || self.bar.held() {
            return false;
        }
        let entered = self.under(point, true).map(Item::id);
        if self.hovered == entered {
            return false;
        }
        self.hovered = entered;
        match self.hint(entered) {
            Hint::Kept => false,
            Hint::Text(text) => {
                self.shown.texts.insert(id::STATUS, text.clone());
                self.status = text;
                true
            }
        }
    }

    fn hover_again(&mut self) {
        if !self.keyed {
            self.hover(self.mouse);
        }
    }

    /// What the press of either button on `item` shows (0x51EE50).
    fn pressed(&self, item: u16, right: bool) -> Answer {
        let told = |told: Told| Answer::Open(Opening::Told { told, held: right });
        // The buttons' own, by the right one alone: the left one's press is the button's.
        let help = |context: &str| {
            let text = self.texts.text(KEY_HELP, &Args::new().context(context));
            told(Told::plain(text))
        };
        if let Some((at, own)) = self.row_of(item) {
            return match (self.memory.page, own) {
                (Page::Heroes, id::EQUIPPED) => help("equipped"),
                (Page::Heroes, id::MISC) => help("misc"),
                (Page::Heroes, id::BACKPACK) => help("backpack"),
                (Page::Heroes, _) => self.hero_pressed(at, own, right),
                (Page::Towns, _) => self.town_pressed(at, own, right),
            };
        }
        match item {
            id::HEROES => help("heroes"),
            id::TOWNS => help("towns"),
            AMOUNTS..AREAS => told(Told::plain(resource_help(item - AMOUNTS, self.texts))),
            AREAS..=LAST_AREA => told(Told::plain(resource_help(item - AREAS, self.texts))),
            _ => Answer::Nothing,
        }
    }

    fn hero_pressed(&self, at: usize, item: u16, right: bool) -> Answer {
        let Some(row) = self.hero_at(at) else {
            return Answer::Nothing;
        };
        let (screen, texts) = (&row.screen, self.texts);
        let told = |told: Option<Told>| {
            told.map_or(Answer::Nothing, |told| {
                Answer::Open(Opening::Told { told, held: right })
            })
        };
        // The original's boxes here have no picture and stand centred but morale's and luck's,
        // whose own functions the hero screen shares (0x51F2D7 to 0x51F46E).
        let bare = |id: u16| hero::told(screen, id, texts).map(|t| Told::plain(t.text));
        match item {
            id::PORTRAIT => Answer::Hero(screen.hero),
            id::ARMY..id::WORN => {
                let slot = usize::from(item - id::ARMY) % SLOTS;
                let stacks = screen.army.iter().flatten().count();
                let slot = u8::try_from(slot).unwrap_or(u8::MAX);
                Answer::Open(Opening::Creature {
                    at: (screen.hero, slot).into(),
                    army: None,
                    modal: !right,
                    dismiss: !right && stacks > 1,
                })
            }
            id::WORN..id::ARTIFACTS => match self.artifact_at((at, row), item) {
                Some((Some(0), _)) => Answer::Book(screen.hero),
                Some((Some(artifact), spell)) => told(Some(Told {
                    top: Some(hero::BOX_TOP),
                    ..Told::plain(hero::artifact_text(texts, artifact, spell))
                })),
                Some((None, _)) | None => Answer::Nothing,
            },
            id::SKILLS..id::PRIMARY_ICONS => {
                let k = place(id::SKILLS, item, hero::SKILL_PLACES);
                told(k.and_then(|k| hero::told(screen, place_id(hero::SKILLS, k), texts)))
            }
            id::LUCK => told(hero::told(screen, hero::LUCK, texts)),
            id::MORALE => told(hero::told(screen, hero::MORALE, texts)),
            _ => told(shown_by_the_screen(item).and_then(bare)),
        }
    }

    fn town_pressed(&self, at: usize, item: u16, right: bool) -> Answer {
        let Some(town) = self.kingdom.towns.get(at) else {
            return Answer::Nothing;
        };
        let hero = |bar: usize| {
            (town.heroes[bar].as_ref()).map_or(Answer::Nothing, |h| Answer::Hero(h.hero))
        };
        match item {
            id::TOWN => Answer::Town(town.town),
            id::VISITOR => hero(1),
            id::GARRISON_HERO => hero(0),
            id::GARRISON..id::SOLD | id::VISITING..id::TOWN_INCOME => {
                let (bar, slot) = stack_of(item);
                let led = town.heroes[bar].as_ref();
                let stacks = town.armies[bar].iter().flatten().count();
                // The visitor's Dismiss is always offered in the original, its last stack's too
                // (0x51F647: ADV-QUIRK-73, which the engine never takes); an ally's hero's stacks
                // no command of the viewer's changes.
                let last = stacks == 1 && (bar == 0 || self.bugs == Bugs::Fixed);
                let own = led.is_none_or(|h| h.own) || self.bugs == Bugs::Original;
                Answer::Open(Opening::Creature {
                    at: At {
                        whose: led.map_or(Whose::Garrison(town.town), |h| {
                            Whose::Unled(h.hero, town.town)
                        }),
                        slot: u8::try_from(slot).unwrap_or(u8::MAX),
                    },
                    army: Some(match bar {
                        0 => TownArmy::Garrison {},
                        _ => TownArmy::Visitor {},
                    }),
                    modal: !right,
                    dismiss: !right && own && !(led.is_some() && last),
                })
            }
            _ => match sold_of(town, item) {
                Some((dwelling, false)) if right => Answer::Open(Opening::Dwelling {
                    town: at,
                    building: dwelling.building,
                }),
                Some((dwelling, false)) => Answer::Hire {
                    town: town.town,
                    building: dwelling.building,
                },
                Some((_, true)) | None => Answer::Nothing,
            },
        }
    }

    /// The window closed over by its host's `child` laid out for the [`Answer::Open`] it was asked
    /// (none: nothing shows).
    pub fn give(&mut self, child: Option<Child>) -> Answer {
        self.child = child;
        Answer::Changed
    }

    /// The description laid out for the [`Answer::Described`] it was asked, held over the creature
    /// dialog or a box.
    pub fn describe(&mut self, popup: MessageBox) -> Answer {
        match &mut self.child {
            Some(Child::Creature(open)) => open.hold(popup),
            Some(Child::Box(open)) => open.hold(popup),
            _ => {}
        }
        Answer::Changed
    }

    /// What closed over the window gone, the status line written for the item under the mouse.
    fn uncovered(&mut self) -> Answer {
        self.child = None;
        self.hover_again();
        Answer::Changed
    }

    /// The box's `outcome`.
    fn boxed(&mut self, outcome: &Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(_) => self.uncovered(),
        }
    }

    /// The creature dialog's `answer`, its question open before it or not (`asked`): the mouse that
    /// closed the question is the dialog's again (recorded, `creatures/kept`).
    fn viewed(&mut self, asked: bool, answer: creature::Answer) -> Answer {
        match answer {
            creature::Answer::Nothing => Answer::Nothing,
            creature::Answer::Changed => {
                if let Some(Child::Creature(open)) = &mut self.child
                    && asked
                    && open.asked.is_none()
                    && !self.keyed
                {
                    open.hover(&mut self.stats, self.mouse);
                }
                Answer::Changed
            }
            creature::Answer::Closed(_) => self.uncovered(),
            creature::Answer::Command(command) => {
                self.child = None;
                Answer::Command(command)
            }
        }
    }

    /// The press samples its buttons, and those of what shows over it, started since they were
    /// last taken (`h3_ui::press`), taken.
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.samples.take();
        match &mut self.child {
            Some(Child::Box(open)) => sounds.extend(open.sounds()),
            Some(Child::Creature(open)) => sounds.extend(open.sounds()),
            _ => {}
        }
        sounds
    }

    /// The mouse moved to `point`: what shows over the window its own, else the bar it drags, the
    /// button it holds and the status line.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        (self.mouse, self.keyed) = (point, false);
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = open.moved(point);
                return self.boxed(&outcome);
            }
            Some(Child::Creature(open)) => {
                let asked = open.asked.is_some();
                let answer = open.moved(point);
                let hovered = open.hover(&mut self.stats, point);
                return match self.viewed(asked, answer) {
                    Answer::Nothing if hovered => Answer::Changed,
                    answer => answer,
                };
            }
            Some(_) => return Answer::Nothing,
            None => {}
        }
        if self.bar.held() {
            let to = self.bar.moved(point);
            return self.scrolled(to);
        }
        let hovered = self.hover(point);
        let did = self.input.moved(&self.dialog, &mut self.shown, point);
        self.samples.did(&did);
        changed(hovered || did.changed)
    }

    /// The bar's value reported (0x51FA20): the page's top row.
    fn scrolled(&mut self, to: Option<i32>) -> Answer {
        if let Some(top) = to.and_then(|v| usize::try_from(v).ok()) {
            self.set_top(top);
            self.built();
        }
        self.drawn_bar = self.bar.clone();
        (self.unshown.iter_mut()).for_each(|bar| bar.clone_from(&self.bar));
        Answer::Changed
    }

    /// The left button down at `point`.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        (self.mouse, self.keyed) = (point, false);
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = open.press(point);
                return self.boxed(&outcome);
            }
            Some(Child::Creature(open)) => {
                let asked = open.asked.is_some();
                let answer = open.press(point);
                return self.viewed(asked, answer);
            }
            // A held popup ends at the left button's press too, its click dropped.
            Some(_) => return self.uncovered(),
            None => {}
        }
        if self.input.held().is_some() {
            return Answer::Nothing;
        }
        if self.bar.contains(point) {
            let to = self.bar.press(point);
            return self.scrolled(to);
        }
        match self.under(point, false) {
            Some(Item::Button(_)) => {
                let did = self.input.press(&self.dialog, &mut self.shown, point);
                self.samples.did(&did);
                changed(did.changed)
            }
            Some(item) => self.pressed(item.id(), false),
            None => Answer::Nothing,
        }
    }

    /// The left button up.
    pub fn release(&mut self) -> Answer {
        self.keyed = false;
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = open.release();
                return self.boxed(&outcome);
            }
            Some(Child::Creature(open)) => {
                let asked = open.asked.is_some();
                let answer = open.release();
                return self.viewed(asked, answer);
            }
            Some(_) => return self.uncovered(),
            None => {}
        }
        if self.bar.held() {
            let to = self.bar.release();
            return self.scrolled(to);
        }
        let did = self.input.release(&mut self.shown);
        self.clicked(&did)
    }

    /// The right button down at `point`.
    pub fn right_press(&mut self, point: [i32; 2]) -> Answer {
        (self.mouse, self.keyed) = (point, false);
        if let Some(child) = &mut self.child {
            return match child {
                Child::Creature(open) => (open.describe(point))
                    .map_or(Answer::Nothing, |(text, p)| Answer::Described(text, p)),
                // A box's picture's text (E24 L12, `choice_frame_popup` 0x4F0B20).
                Child::Box(open) => (open.help(point))
                    .map_or(Answer::Nothing, |text| Answer::Described(text.into(), None)),
                _ => Answer::Nothing,
            };
        }
        if self.input.held().is_some() || self.bar.held() {
            return Answer::Nothing;
        }
        let item = self.under(point, true).map(Item::id);
        item.map_or(Answer::Nothing, |id| self.pressed(id, true))
    }

    /// The right button up: a popup it holds ends; a button the left one holds clicks.
    pub fn right_release(&mut self) -> Answer {
        self.keyed = false;
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = open.right_release();
                self.boxed(&outcome)
            }
            Some(Child::Creature(open)) => {
                let asked = open.asked.is_some();
                let answer = open.right_release();
                self.viewed(asked, answer)
            }
            Some(_) => self.uncovered(),
            None => {
                let did = self.input.right_release(&mut self.shown);
                self.clicked(&did)
            }
        }
    }

    /// The key of the scan code `code` down, named `by`.
    pub fn key(&mut self, code: u8, by: &str) -> Answer {
        self.keyed = true;
        let boxes = match code {
            RETURN => Some(Key::Ok),
            h3_ui::edit::ESCAPE => Some(Key::Cancel),
            _ => None,
        };
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = boxes.map_or(Outcome::Nothing, |key| open.key(key, by));
                return self.boxed(&outcome);
            }
            Some(Child::Creature(open)) => {
                let asked = open.asked.is_some();
                let answer = boxes.map_or(creature::Answer::Nothing, |key| open.key(key, by));
                return self.viewed(asked, answer);
            }
            Some(_) => return Answer::Nothing,
            None => {}
        }
        let (top, last) = (self.top(), self.rows().saturating_sub(ROWS));
        let to = match code {
            HOME => 0,
            PAGE_UP => top.saturating_sub(ROWS),
            END => last,
            PAGE_DOWN => top.saturating_add(ROWS).min(last),
            RETURN => return self.key_button(id::EXIT, by),
            H => return self.key_button(id::HEROES, by),
            T => return self.key_button(id::TOWNS, by),
            _ => return Answer::Nothing,
        };
        self.set_top(to);
        if self.bugs == Bugs::Fixed {
            let rows = self.rows();
            bar_set(&mut self.bar, rows, to);
        }
        self.built();
        Answer::Changed
    }

    fn key_button(&mut self, button: u16, by: &str) -> Answer {
        if self.shown.state(button).disabled || self.input.held().is_some() || self.bar.held() {
            return Answer::Nothing;
        }
        let did = self.input.key(&mut self.shown, button, by);
        self.samples.did(&did);
        changed(did.changed)
    }

    /// The key named `by` up.
    pub fn key_up(&mut self, by: &str) -> Answer {
        self.keyed = true;
        match &mut self.child {
            Some(Child::Box(open)) => {
                let outcome = open.key_up(by);
                return self.boxed(&outcome);
            }
            Some(Child::Creature(open)) => {
                let asked = open.asked.is_some();
                let answer = open.key_up(by);
                return self.viewed(asked, answer);
            }
            // Let go under a held popup: the button without its click (CLT-Q39 (b)).
            Some(_) => {
                let did = self.input.let_go(&mut self.shown, Some(by));
                return changed(did.changed);
            }
            None => {}
        }
        let did = self.input.key_up(&mut self.shown, by);
        self.clicked(&did)
    }

    /// The wheel turned by `by` notches: the bar's.
    pub fn wheel(&mut self, by: i32) -> Answer {
        if self.child.is_some() || self.bar.held() {
            return Answer::Nothing;
        }
        // The bar follows the rows first: a key leaves its thumb behind.
        self.bar.set_value(i32::try_from(self.top()).unwrap_or(0));
        match self.bar.wheel(by.saturating_neg()) {
            None => Answer::Nothing,
            to => self.scrolled(to),
        }
    }

    /// What the button `did` click does (0x521960's commands).
    fn clicked(&mut self, did: &Did) -> Answer {
        let Some(button) = did.clicked else {
            return changed(did.changed);
        };
        match button {
            id::EXIT => return Answer::Closed,
            id::HEROES | id::TOWNS => {
                self.memory.page = match button {
                    id::HEROES => Page::Heroes,
                    _ => Page::Towns,
                };
                self.turned();
                return Answer::Changed;
            }
            id::FLAG_FIRST | id::FLAG_LAST | id::FLAG_BACK | id::FLAG_ON => {
                let kinds = self.kingdom.flags.len();
                if self.bugs == Bugs::Original || kinds > FLAGS_SHOWN {
                    self.flags = flags_moved(button, self.flags, kinds);
                }
                self.flagged();
                return Answer::Changed;
            }
            _ => {}
        }
        let (at, own) = self.row_of(button).unwrap_or_default();
        self.row_clicked(at, own);
        Answer::Changed
    }

    /// A hero's row's button `own` clicked: a page of its artifacts, the window's page run anew with
    /// it (0x521B09, 0x521B33, 0x521B5F), so the bar's value set though not drawn; or a place on or
    /// back in its backpack, the rows alone.
    fn row_clicked(&mut self, at: usize, own: u16) {
        let carried = (self.kingdom.heroes.get(at)).map_or(0, |h| h.backpack.len());
        let round = self.bugs == Bugs::Fixed && carried > CARRIED_SHOWN;
        let row = self.tabs.get_mut(at).zip(self.places.get_mut(at));
        row.into_iter().for_each(|(tab, from)| match own {
            id::EQUIPPED => *tab = Tab::Equipped,
            id::MISC => *tab = Tab::Misc,
            id::BACKPACK => *tab = Tab::Backpack,
            id::CARRIED_ON if carried > CARRIED_SHOWN => *from = (*from + 1) % carried,
            id::CARRIED_BACK if round => *from = (*from + carried - 1) % carried,
            // The last place taken for the count (0x521BE2).
            id::CARRIED_BACK if carried > CARRIED_SHOWN + 1 => {
                *from = (*from + carried - 2) % (carried - 1);
            }
            _ => {}
        });
        match own {
            id::EQUIPPED | id::MISC | id::BACKPACK => self.turned(),
            _ => self.built(),
        }
    }

    /// The window's draws: its items, the bar, the resource bar, then what shows over it; a
    /// player's colours from the palette `players`.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let (bar, resources) = (self.resources.0, &self.resources.1);
        (self.dialog.draws(&self.shown, players).into_iter())
            .chain(self.drawn_bar.draws(self.dialog.place))
            .chain(bar.draws(resources, players))
            .chain((self.child.iter()).flat_map(|child| child.draws(players)))
            .collect()
    }

    /// Where item `item` lies on the screen (its centre): of what shows over the window first, the
    /// recordings' viewer's.
    #[must_use]
    pub fn centre(&self, item: u16) -> Option<[i32; 2]> {
        let of = |dialog: &Dialog| {
            let [px, py] = dialog.place;
            (dialog.item(item).and_then(Item::area))
                .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
        };
        let over = self.child.as_ref().and_then(|child| match child {
            Child::Box(open) => of(&open.message.dialog),
            Child::Popup(message) => of(&message.dialog),
            Child::Creature(open) | Child::Held(open) => {
                let last = open.boxes().last();
                last.and_then(|message| of(&message.dialog))
            }
            Child::Dwelling(dialog, _) => of(dialog),
        });
        over.or_else(|| of(&self.dialog))
            .or_else(|| of(self.resources.0))
    }

    /// The id of item `item` of the shown row `row`.
    #[must_use]
    pub fn row_item(row: usize, item: u16) -> u16 {
        row_id(row, item)
    }
}

/// The items of the rows' slots `frames` (`def`'s) left under the window's.
fn left_under(def: &str, frames: &[Vec<u32>; ROWS]) -> Vec<Item> {
    let rows = frames.iter().enumerate();
    rows.flat_map(|(k, frames)| frames.iter().map(move |&frame| (k, frame)))
        .zip(UNDER..)
        .map(|((k, frame), id)| super::laid::slot(id, def, k, frame))
        .collect()
}

const fn changed(changed: bool) -> Answer {
    if changed {
        Answer::Changed
    } else {
        Answer::Nothing
    }
}

/// The place of `item` in the family of `count` items from `first`.
fn place(first: u16, item: u16, count: usize) -> Option<usize> {
    item.checked_sub(first)
        .map(usize::from)
        .filter(|k| *k < count)
}

/// The item of the place `k` of the family from `first`.
fn place_id(first: u16, k: usize) -> u16 {
    first.saturating_add(u16::try_from(k).unwrap_or(0))
}

/// The hero screen's item whose text and box a hero's row's `item` has: a primary skill's, luck's,
/// morale's, the experience's, the spell points' and the specialty's pictures.
fn shown_by_the_screen(item: u16) -> Option<u16> {
    if let Some(skill) = place(id::PRIMARY_ICONS, item, 4) {
        return Some(place_id(hero::PRIMARY_ICONS, skill));
    }
    Some(match item {
        id::LUCK => hero::LUCK,
        id::MORALE => hero::MORALE,
        id::EXPERIENCE => hero::EXPERIENCE_ICON,
        id::MANA => hero::MANA_ICON,
        id::SPECIALTY => hero::SPECIALTY_ICON,
        _ => return None,
    })
}

/// The bar (0 the garrison, 1 the visitor) and the slot of a town's stack's `item`.
fn stack_of(item: u16) -> (usize, usize) {
    let (bar, first) = if item < id::SOLD {
        (0, id::GARRISON)
    } else {
        (1, id::VISITING)
    };
    (bar, usize::from(item.saturating_sub(first)) % SLOTS)
}

/// The creature a town's `item` is of, and whether it is its growth's (else what is available's).
fn sold_of(town: &TownRow, item: u16) -> Option<(&super::Dwelling, bool)> {
    /// The creatures a town has by index.
    const INDEXES: usize = 2 * SLOTS;
    let of = |k: usize| {
        let building = u8::try_from(k % INDEXES).unwrap_or(0) + DWELLING;
        town.dwellings.iter().find(|d| d.building == building)
    };
    if let Some(k) = place(id::SOLD, item, 2 * INDEXES) {
        return of(k).map(|d| (d, false));
    }
    if let Some(k) = place(id::GROWN, item, 2 * INDEXES) {
        return of(k).map(|d| (d, true));
    }
    let portal = town.portal.as_ref()?;
    match item {
        id::PORTAL_GROWN | id::PORTAL_GROWTH => Some((portal, true)),
        id::PORTAL | id::PORTAL_COUNT => Some((portal, false)),
        _ => None,
    }
}

/// What a child is laid out with: the game's sources, the creature dialog's layout, its
/// descriptions' pictures' sizes and its dismissal's question, how the host lays its Upgrade's
/// question and a told box out, the popup's assets, the viewing player.
#[derive(Clone, Copy)]
pub struct Kit<'a> {
    /// The game's sources.
    pub sources: &'a Sources<'a>,
    /// The creature dialog's layout.
    pub stats: &'a StatsLayout,
    /// The morale's and the luck's descriptions' pictures' sizes.
    pub sizes: [[i32; 2]; 2],
    /// The dismissal's question.
    pub question: &'a MessageBox,
    /// The Upgrade's question.
    pub asks: Asks<'a>,
    /// A told box: none where a picture does not decode.
    pub told: &'a dyn Fn(&Told, Style) -> Option<MessageBox>,
    /// The popup's assets.
    pub dwelling: &'a DwellingArt,
    /// The viewing player.
    pub player: u8,
}

impl core::fmt::Debug for Kit<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Kit")
            .field("player", &self.player)
            .finish_non_exhaustive()
    }
}

/// The child of `opening` over `open` laid out with `kit` from `view`: a creature dialog's Upgrade
/// the town's own from its answer among `screens` ([`super::upgrade`]), on the heroes' page the
/// hero's specialty's ([`creature::specialty`]); `acts` whether the viewer may change anything now
/// (its own turn): else the dialog's buttons but its OK disabled ([`creature::Open::wait`]). None
/// when it does not lay out.
#[must_use]
pub fn child(
    open: &mut Open<'_>,
    kit: &Kit<'_>,
    (view, screens, acts): (
        &h3_protocol::wire::game::GameObservation,
        &[(u16, h3_protocol::wire::game::TownScreen)],
        bool,
    ),
    opening: &Opening,
) -> Option<Child> {
    match opening {
        Opening::Told { told, held } => {
            let style = if *held { Style::Popup } else { Style::Ok };
            let laid = (kit.told)(told, style)?;
            Some(if *held {
                Child::Popup(laid)
            } else {
                Child::Box(hero::helped(laid, kit.sources.catalogue, told.picture))
            })
        }
        Opening::Creature {
            at,
            army,
            modal,
            dismiss,
        } => {
            let laid = (kit.stats, CREATURE_AT, kit.player, kit.sizes);
            let question = kit.question.clone();
            let memory = &mut open.stats;
            let mut dialog = match army {
                None => creature::open_away(
                    kit.sources,
                    view,
                    (*at, *modal, (*dismiss, true)),
                    laid,
                    (question, kit.asks),
                    memory,
                )?,
                Some(army) => {
                    let town = match at.whose {
                        Whose::Unled(_, town) | Whose::Garrison(town) => town,
                        _ => return None,
                    };
                    let answer = screens.iter().find(|(t, _)| *t == town).map(|(_, s)| s);
                    let offered = (modal.then_some(answer).flatten()).and_then(|answer| {
                        super::upgrade(kit.sources.rules, view, (*at, *army), Some(answer))
                    });
                    let offer = offered
                        .and_then(|upgrade| (kit.asks)(&upgrade).map(|asked| (upgrade, asked)));
                    let offers = (*at, *modal, (*dismiss, offer));
                    creature::open(kit.sources, view, offers, laid, question, memory)?
                }
            };
            Some(if *modal {
                if !acts {
                    dialog.wait();
                }
                Child::Creature(dialog)
            } else {
                Child::Held(dialog)
            })
        }
        Opening::Dwelling { town, building } => {
            let town = open.kingdom.towns.get(*town)?;
            let dwelling =
                (town.dwellings.iter().chain(&town.portal)).find(|d| d.building == *building)?;
            let sold = &dwelling.sold;
            let creature =
                dwelling::numbered(kit.sources.rules, kit.sources.tables, sold.creature)?;
            let count = i32::try_from(sold.count).unwrap_or(i32::MAX);
            let texts = kit.sources.catalogue;
            let (dialog, shown) =
                dwelling::popup(kit.dwelling, &creature, count, kit.player, texts);
            Some(Child::Dwelling(dialog, shown))
        }
    }
}
