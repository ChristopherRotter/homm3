//! The recruit dialog (the hire dialog: its manager `H3RecruitMgr`, vtable 0x640C70, shown by
//! 0x54FEA0 over its window `recruit_window_create` 0x54E850, its selection
//! `recruit_dialog_select` 0x5503A0, its procedure `recruit_dialog_proc` 0x550940 and its bar's
//! callback `recruit_bar_scrolled` 0x54E800; E24 M6 T2a, `docs/epics/E24-design-m6.md` §6.4): up
//! to four creatures of one source, each on a card, the one selected bought by an amount set by a
//! horizontal bar, an edit or Max. One dialog for every caller of the original's: a dwelling's or a
//! Refugee Camp's hire, a War Machine Factory's, a town's dwelling (the town screen's, M7) and its
//! Portal of Summoning. [`layout`] builds its items in the executable's order; [`Open`] is the
//! dialog on the screen: its cards, its bar (`h3_ui::scrollbar`), its edit (`h3_ui::edit`), its
//! Max, Recruit and Cancel (the message box's buttons, [`crate::message::Open`]), each input
//! answering what its host does next ([`Answer`]).
//!
//! The original's rules:
//! - **The window** at (143, 16) whoever opens it (0x54FEFF), 485 × 395 with a shadow; its
//!   background (`TPrcrt.pcx`) in the viewing player's colours (0x200/0xD to item 0); the title
//!   "Recruit %s" (GENRLTXT 17 and the creature's plural by the executable's "%s %s") of the
//!   creature selected; the cards (one to four, the x of each by how many: 193; 133, 253; 30, 193,
//!   356; 28, 138, 248, 358; y 65) each the creature's town frame, the creature standing (frame 0
//!   of group 2, stepped by the procedure's idle tick, the host's: [`Open::show`]) and a frame one
//!   pixel out, the selected card's in the game palette's entry 36, the others' in 31 (as the four
//!   boxes': cost, available, recruit, total); the cost of one by gold and the first other
//!   resource it costs (none: the gold's icon and number 24 to the right, the other's hidden, as
//!   the opening's selection has it), the count available less the amount, the amount in an
//!   edit, the total cost; the bar under the amount; an empty status line; Max (M), Recruit
//!   (Enter) and Cancel (Escape) on their backs.
//! - **The selection** (0x5503A0): the most the player may buy the least of the gold over the
//!   gold cost, the other resource over its cost and the count; the amount held to it; Recruit
//!   enabled for an amount above 0, Max and the bar for a most above 0, none of the three for a
//!   read-only dialog (an ally's dwelling, +0x4C); with its refresh the bar reset to most + 1
//!   ticks and set to the amount. Each change sets every text again (the edit's caret to its
//!   end).
//! - **A card pressed** (0x550F4D to 0x5511E3): another card than the one selected is selected,
//!   the amount 0, the bar reset; the selected card's left press or any card's right press asks
//!   the creature's dialog ([`Answer::Creature`], the host's: `creature_type_dialog_create`
//!   0x5F4210, `crate::stats::Form::Type`).
//! - **The bar** (0x54E800): its value the amount, then the selection. **The edit** sends 0x200/0xC
//!   after every key it takes and at a press on it (as the split dialog's, design §6.2): its text
//!   `atoi`'d, held to [0, most], the bar set to it, the selection. **Max** (532, 0x550E40): the
//!   amount the most, the bar set to it, the selection.
//! - **The status line** over another item than the one the mouse was last over: Max's, Recruit's
//!   and Cancel's hints (`Help.txt` 553 to 555, the pairs at 0x6A7558), else none.
//! - **Recruit** (30722) and **Cancel** (30721) answer their host ([`Answer::Recruit`],
//!   [`Answer::Cancel`]): the purchase, its no-room box and the close are the host's (E24 M6
//!   T2b, the purchase read 0x550AF2 to 0x550E1B); after a purchase a dialog of several
//!   creatures stays open, given what it shows again ([`Open::again`]).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use serde::Deserialize;

use crate::edit::{Caret, ESCAPE, Edit, RETURN, Scan};
use crate::message::{self, Key, MessageBox, Outcome};
use crate::scrollbar::{self, Scrollbar};
use crate::split::atoi;
use crate::ui::{Area, Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown};

/// The background (`TPrcrt.pcx`), in the viewing player's colours.
pub const BACKGROUND: u16 = 0;
/// The cost's label ("Cost Per Troop", GENRLTXT 347).
pub const COST_LABEL: u16 = 500;
/// The cost's gold icon (`resource.def` frame 6).
pub const COST_GOLD_ICON: u16 = 504;
/// The cost's other resource's icon.
pub const COST_OTHER_ICON: u16 = 508;
/// The gold one costs.
pub const COST_GOLD: u16 = 512;
/// The other resource one costs.
pub const COST_OTHER: u16 = 516;
/// The available's label ("Available", GENRLTXT 466).
pub const AVAILABLE_LABEL: u16 = 520;
/// The count available less the amount.
pub const AVAILABLE: u16 = 521;
/// The amount's label ("Recruit", GENRLTXT 17).
pub const AMOUNT_LABEL: u16 = 525;
/// The amount (an edit).
pub const AMOUNT: u16 = 526;
/// The total's label ("Total Cost", GENRLTXT 467).
pub const TOTAL_LABEL: u16 = 527;
/// The total's gold icon.
pub const TOTAL_GOLD_ICON: u16 = 528;
/// The total's other resource's icon.
pub const TOTAL_OTHER_ICON: u16 = 529;
/// The total gold.
pub const TOTAL_GOLD: u16 = 530;
/// The total of the other resource.
pub const TOTAL_OTHER: u16 = 531;
/// Max (`ircbtns.def`, M).
pub const MAX: u16 = 532;
/// The first card's creature (the others' follow).
pub const CREATURES: u16 = 534;
/// The first card's frame, the item its presses take (the others' follow).
pub const CARDS: u16 = 538;
/// The first card's town frame (the others' follow).
pub const BACKS: u16 = 542;
/// The title.
pub const TITLE: u16 = 550;
/// The four boxes' frames: the cost's, the total's, the available's, the amount's.
pub const BOXES: [u16; 4] = [551, 552, 553, 554];
/// The bar.
pub const BAR: u16 = 559;
/// The status line's picture (`StatBar.pcx`).
pub const STATUS_BACK: u16 = 560;
/// The status line's text.
pub const STATUS: u16 = 561;
/// Recruit (`iBY6432.def`, Enter).
pub const RECRUIT: u16 = message::OK;
/// Cancel (`iCN6432.def`, Escape).
pub const CANCEL: u16 = message::CANCEL;
/// The items the executable gives the id −1 take ids of their own here: the buttons' backs.
const OWN_IDS: u16 = 0x100;
/// Max's, Recruit's and Cancel's backs (`Box64x32.pcx`).
pub const BUTTON_BACKS: [u16; 3] = [OWN_IDS, OWN_IDS + 1, OWN_IDS + 2];

/// The dialog's place (0x54FEFF: its own, whoever opens it).
pub const PLACE: [i32; 2] = [143, 16];
/// Its size (0x54E876: 485 × 395); it casts a shadow (the flags 0x12).
pub const SIZE: [i32; 2] = [485, 395];
/// The most cards.
pub const MOST_CARDS: usize = 4;
/// Max's hotkey, the original's scan code of M (0x54F212).
pub const MAX_KEY: u8 = 0x32;
/// The edit's room with the terminator (0x54EE7F: 10), its corner and size.
const ROOM: usize = 10;
const EDIT_AT: [i32; 2] = [248, 245];
const EDIT_SIZE: [i32; 2] = [63, 17];
/// The game palette's entries of the frames (`game_palette16` +0x5A and +0x64, its colours from
/// +0x1C): every frame's, the selected card's.
pub const FRAME_ENTRY: u32 = 31;
/// The selected card's frame's entry.
pub const SELECTED_ENTRY: u32 = 36;
/// The cards' corners' x by how many (0x54F999 on), their y and size.
const CARDS_X: [&[i32]; MOST_CARDS] = [&[193], &[133, 253], &[30, 193, 356], &[28, 138, 248, 358]];
const CARD_Y: i32 = 65;
const CARD_SIZE: [i32; 2] = [100, 130];
/// The group the creatures stand in at the opening.
const STANDING: u32 = 2;
/// The shift of the gold's icon and numbers to the right when the creature costs gold alone.
const GOLD_ALONE: i32 = 24;
/// The resources' order (the treasury's and a cost's), gold last.
pub const GOLD: usize = 6;

/// The dialog's assets and fonts (the layout's `[recruit]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecruitLayout {
    /// The background (`TPrcrt.pcx`, 485 × 395).
    pub picture: String,
    /// The creature's frame by town (`creature_backgrounds` 0x68290C, as the split dialog's): the
    /// neutral one first, then the towns in their order.
    pub towns: Vec<String>,
    /// The title's font (`bigfont.fnt`).
    pub title_font: String,
    /// The other texts' font (`smalfont.fnt`).
    pub font: String,
    /// The palette the fonts' colours and the frames' entries come from (`game.pal`).
    pub font_palette: String,
    /// The resources' icons (`resource.def`).
    pub resources: String,
    /// The status line's picture (`StatBar.pcx`).
    pub status: String,
    /// The buttons' backs (`Box64x32.pcx`).
    pub button_back: String,
    /// The bar (0x54EEDA: (176, 279), 135 × 16, `iGPCrDiv.def` and `slider.pcx`, no page).
    pub bar: scrollbar::Look,
    /// Max (`ircbtns.def`).
    pub max: String,
    /// Recruit (`iBY6432.def`).
    pub recruit: String,
    /// Cancel (`iCN6432.def`).
    pub cancel: String,
}

/// A creature the dialog sells, on its card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    /// The title while it is selected (the key `map.recruit.title` with its plural).
    pub title: String,
    /// Its DEF.
    pub def: String,
    /// The town whose frame it stands on (none: the neutral one).
    pub town: Option<u8>,
    /// How many the source holds.
    pub count: u32,
    /// The cost of one by resource (wood, mercury, ore, sulphur, crystal, gems, gold).
    pub cost: [u32; 7],
}

impl Card {
    /// The first resource but gold it costs (0x550404: the lowest index of the six), with how
    /// much.
    #[must_use]
    pub fn other(&self) -> Option<(usize, u32)> {
        self.cost[..GOLD]
            .iter()
            .position(|&c| c != 0)
            .map(|r| (r, self.cost[r]))
    }
}

/// What the dialog sells and to whom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recruit {
    /// The cards in their order (one to four; more are not shown).
    pub cards: Vec<Card>,
    /// The viewing player's resources (as a cost's).
    pub resources: [u32; 7],
    /// Nothing may be bought (an ally's dwelling, +0x4C): Recruit, Max and the bar disabled.
    pub read_only: bool,
}

/// The labels' texts: the cost's ("Cost Per Troop", GENRLTXT 347), the available's (466), the
/// amount's ("Recruit", 17) and the total's (467).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Labels {
    /// The cost's.
    pub cost: String,
    /// The available's.
    pub available: String,
    /// The amount's.
    pub amount: String,
    /// The total's.
    pub total: String,
}

/// The status line's texts: Max's, Recruit's and Cancel's hints (`Help.txt` 553 to 555).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hints {
    /// Over Max.
    pub max: String,
    /// Over Recruit.
    pub recruit: String,
    /// Over Cancel.
    pub cancel: String,
}

/// The cards' corners for `count` of them (none for none or more than four).
#[must_use]
pub fn card_corners(count: usize) -> Vec<[i32; 2]> {
    count
        .checked_sub(1)
        .and_then(|i| CARDS_X.get(i))
        .map_or_else(Vec::new, |xs| xs.iter().map(|&x| [x, CARD_Y]).collect())
}

/// The dialog at `place` ([`PLACE`]) laid out as the executable builds it (0x54E850, the items in
/// its order, then the cards' by `sub_54FB90`), its background in the colours of `player` (the
/// viewing player's). The texts and states are [`Open::new`]'s; the bar is drawn by [`Open`], its
/// item here only takes the mouse, as do the frames' (drawn by [`Open::draws`]).
#[must_use]
pub fn layout(
    layout: &RecruitLayout,
    recruit: &Recruit,
    labels: &Labels,
    (place, player): ([i32; 2], u8),
) -> MessageBox {
    let mut items = Vec::new();
    let label = |id: u16, at: [i32; 2], size: [i32; 2], (font, colour, align): (&str, u32, u32)| {
        Item::Label(Label {
            id,
            at,
            size,
            font: String::from(font),
            font_palette: layout.font_palette.clone(),
            colour,
            align,
            hint: None,
            repeat: None,
        })
    };
    let picture = |id: u16, picture: &str, at: [i32; 2], size: [i32; 2]| {
        Item::Picture(Picture {
            id,
            picture: String::from(picture),
            at,
            size: Some(size),
            hint: None,
        })
    };
    let area = |id: u16, at: [i32; 2], size: [i32; 2]| {
        Item::Area(Area {
            id,
            at,
            size,
            hint: None,
        })
    };
    let icon = |id: u16, at: [i32; 2]| {
        Item::Def(Def {
            id,
            def: Some(layout.resources.clone()),
            at,
            size: [32, 32],
            frame: 6,
            mirrored: false,
            group: 0,
            creature: false,
            frames_of: None,
            repeat: None,
        })
    };
    let button = |id: u16, def: &str, at: [i32; 2]| {
        Item::Button(Button {
            id,
            def: String::from(def),
            at,
            size: [64, 32],
            frames: Frames::default(),
            hint: None,
            caption: None,
        })
    };
    let first = recruit.cards.first();
    let alone = if first.and_then(Card::other).is_none() {
        GOLD_ALONE
    } else {
        0
    };
    let small = (layout.font.as_str(), 1, 5);
    items.push(picture(BACKGROUND, &layout.picture, [0, 0], SIZE));
    items.push(area(BOXES[0], [64, 222], [99, 76]));
    items.push(area(BOXES[1], [322, 222], [99, 76]));
    items.push(area(BOXES[2], [172, 222], [67, 42]));
    items.push(area(BOXES[3], [246, 222], [67, 42]));
    items.push(label(
        TITLE,
        [15, 20],
        [456, 26],
        (&layout.title_font, 7, 1),
    ));
    items.push(label(COST_LABEL, [66, 224], [95, 17], small));
    items.push(icon(COST_GOLD_ICON, [74 + alone, 243]));
    items.push(icon(COST_OTHER_ICON, [122, 243]));
    items.push(label(COST_GOLD, [66 + alone, 279], [48, 17], small));
    items.push(label(COST_OTHER, [114, 279], [48, 17], small));
    items.push(label(AVAILABLE_LABEL, [173, 223], [65, 21], small));
    items.push(label(AVAILABLE, [174, 245], [63, 17], small));
    items.push(label(AMOUNT_LABEL, [247, 223], [65, 21], small));
    items.push(label(AMOUNT, EDIT_AT, EDIT_SIZE, (&layout.font, 4, 5)));
    items.push(area(BAR, layout.bar.at, layout.bar.size));
    items.push(label(TOTAL_LABEL, [324, 224], [95, 17], small));
    items.push(icon(TOTAL_GOLD_ICON, [332 + alone, 243]));
    items.push(icon(TOTAL_OTHER_ICON, [380, 243]));
    items.push(label(TOTAL_GOLD, [324 + alone, 279], [48, 17], small));
    items.push(label(TOTAL_OTHER, [372, 279], [48, 17], small));
    items.push(picture(STATUS_BACK, &layout.status, [8, 370], [468, 18]));
    items.push(label(STATUS, [8, 370], [468, 18], (&layout.font, 1, 1)));
    let buttons = [
        (MAX, &layout.max, 133),
        (RECRUIT, &layout.recruit, 211),
        (CANCEL, &layout.cancel, 289),
    ];
    for ((id, def, x), back) in buttons.into_iter().zip(BUTTON_BACKS) {
        items.push(picture(back, &layout.button_back, [x, 312], [66, 34]));
        items.push(button(id, def, [x + 1, 313]));
    }
    let cards = &recruit.cards[..recruit.cards.len().min(MOST_CARDS)];
    for ((card, at), i) in cards.iter().zip(card_corners(cards.len())).zip(0_u16..) {
        let town = card.town.map_or(0, |t| usize::from(t) + 1);
        let frame = layout.towns.get(town).map_or("", String::as_str);
        items.push(picture(BACKS + i, frame, at, CARD_SIZE));
        items.push(Item::Def(Def {
            id: CREATURES + i,
            def: Some(card.def.clone()),
            at,
            size: CARD_SIZE,
            frame: 0,
            mirrored: false,
            group: STANDING,
            creature: true,
            frames_of: None,
            repeat: None,
        }));
        items.push(area(
            CARDS + i,
            [at[0] - 1, at[1] - 1],
            [CARD_SIZE[0] + 2, CARD_SIZE[1] + 2],
        ));
    }
    let mut shown = Shown::default();
    shown.players.insert(BACKGROUND, player);
    for (id, text) in [
        (COST_LABEL, &labels.cost),
        (AVAILABLE_LABEL, &labels.available),
        (AMOUNT_LABEL, &labels.amount),
        (TOTAL_LABEL, &labels.total),
    ] {
        shown.texts.insert(id, text.clone());
    }
    shown.texts.insert(STATUS, String::new());
    shown.texts.insert(AMOUNT, String::from("0"));
    // The other resource's items as the opening's selection costs (0x550014 to 0x550131): its
    // icons' frame the resource, or the four hidden.
    match first.and_then(Card::other) {
        Some((resource, _)) => {
            let frame = u32::try_from(resource).unwrap_or(0);
            shown.frames.insert(COST_OTHER_ICON, frame);
            shown.frames.insert(TOTAL_OTHER_ICON, frame);
        }
        None => {
            for id in [COST_OTHER_ICON, TOTAL_OTHER_ICON, COST_OTHER, TOTAL_OTHER] {
                shown.states.entry(id).or_default().hidden = true;
            }
        }
    }
    MessageBox {
        dialog: Dialog {
            place,
            shadow: Some(SIZE),
            items,
        },
        shown,
    }
}

/// What an input did to the open dialog, for its host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed: draw it again.
    Changed,
    /// Recruit clicked (30722): the card selected and the amount (never 0: Recruit is disabled
    /// without one and takes no key then, recorded at E24 M6 T2b; the original's close of a
    /// source of one creature with none, 0x550B04, is reached by nothing).
    Recruit {
        /// The card selected.
        card: usize,
        /// The amount.
        amount: u32,
    },
    /// Cancel clicked (30721).
    Cancel,
    /// A card's creature dialog asked (`creature_type_dialog_create` 0x5F4210 at (119, 32)): the
    /// selected card's left press (run modal) or any card's right press (held).
    Creature {
        /// The card.
        card: usize,
        /// By the right button, shown while it is held.
        held: bool,
    },
}

/// The recruit dialog open (the modal run of its manager 0x54FEA0 over its procedure 0x550940):
/// its window with its three buttons, its bar, its edit, the card selected and the amount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window and its buttons' state.
    pub window: message::Open,
    bar: Scrollbar,
    edit: Edit,
    cards: Vec<Card>,
    resources: [u32; 7],
    read_only: bool,
    /// The card selected (+0x58).
    selected: usize,
    /// The amount (+0xB8).
    amount: u32,
    /// The most the player may buy (+0xAC).
    most: u32,
    hints: Hints,
    palette: String,
    /// The item the mouse was last over (the window manager's +0x3C), none before a move.
    hovered: Option<Option<u16>>,
}

impl Open {
    /// The dialog `window` ([`layout`]) open on `recruit` with its bar's look `bar` and the status
    /// line's `hints`, in the profile `bugs` (the bar's reports; 0x54FEA0): each card selected in turn from the last, so the first ends
    /// selected (the selection with its refresh, 0x55014A), the bar reset to the most + 1 ticks,
    /// Recruit disabled (the amount 0). `palette` is the frames' (`game.pal`).
    #[must_use]
    pub fn new(
        window: MessageBox,
        recruit: &Recruit,
        (bar, bugs): (scrollbar::Look, Bugs),
        (hints, palette): (Hints, &str),
    ) -> Self {
        let mut open = Self {
            window: message::Open::new(window),
            bar: Scrollbar::new(bar, bugs),
            edit: Edit::new("0", ROOM),
            cards: recruit.cards[..recruit.cards.len().min(MOST_CARDS)].to_vec(),
            resources: recruit.resources,
            read_only: recruit.read_only,
            selected: 0,
            amount: 0,
            most: 0,
            hints,
            palette: String::from(palette),
            hovered: None,
        };
        open.select(true);
        open.set_enabled(RECRUIT, false);
        open
    }

    /// The card selected.
    #[must_use]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    /// The amount.
    #[must_use]
    pub const fn amount(&self) -> u32 {
        self.amount
    }

    /// The most the player may buy of the card selected.
    #[must_use]
    pub const fn most(&self) -> u32 {
        self.most
    }

    /// The bar.
    #[must_use]
    pub const fn bar(&self) -> &Scrollbar {
        &self.bar
    }

    /// The edit.
    #[must_use]
    pub const fn edit(&self) -> &Edit {
        &self.edit
    }

    /// The purchase made (E24 M6 T2b, `recruit_dialog_proc` 0x550C70 to 0x550CCD, a source of
    /// several creatures): what `recruit` shows now (each card's count and the treasury after
    /// it, the engine's), the amount 0, the bar at 0, Recruit disabled (by the amount), then the
    /// selection of the card selected with its refresh (the bar reset to the most + 1 ticks).
    /// The cards' pictures are kept (no new layout).
    pub fn again(&mut self, recruit: &Recruit) {
        for (card, now) in self.cards.iter_mut().zip(&recruit.cards) {
            card.count = now.count;
            card.cost = now.cost;
        }
        self.resources = recruit.resources;
        self.amount = 0;
        self.bar.set_value(0);
        self.set_enabled(RECRUIT, false);
        self.select(true);
    }

    /// Card `card`'s creature shown at `frame` of `group` (the procedure's idle tick, its host's:
    /// `dialog_creature_step` 0x4EB060 on each card, 0x550A24).
    pub fn show(&mut self, card: usize, [group, frame]: [u32; 2]) {
        let Ok(i) = u16::try_from(card) else {
            return;
        };
        let id = CREATURES.saturating_add(i);
        let message = &mut self.window.message;
        if let Some(Item::Def(d)) = message.dialog.items.iter_mut().find(|i| i.id() == id) {
            d.group = group;
            message.shown.frames.insert(id, frame);
        }
    }

    /// `point` on the screen from the dialog's corner.
    fn inside(&self, point: [i32; 2]) -> [i32; 2] {
        let [x, y] = self.window.message.dialog.place;
        [point[0].saturating_sub(x), point[1].saturating_sub(y)]
    }

    /// The card whose frame holds `point` (from the dialog's corner).
    fn card_at(&self, point: [i32; 2]) -> Option<usize> {
        card_corners(self.cards.len()).iter().position(|&[x, y]| {
            (x - 1..x + CARD_SIZE[0] + 1).contains(&point[0])
                && (y - 1..y + CARD_SIZE[1] + 1).contains(&point[1])
        })
    }

    /// Whether `point` (from the dialog's corner) is on the edit.
    fn on_edit(point: [i32; 2]) -> bool {
        (EDIT_AT[0]..EDIT_AT[0] + EDIT_SIZE[0]).contains(&point[0])
            && (EDIT_AT[1]..EDIT_AT[1] + EDIT_SIZE[1]).contains(&point[1])
    }

    /// Whether item `id` is enabled.
    fn enabled(&self, id: u16) -> bool {
        !self.window.message.shown.state(id).disabled
    }

    /// The press samples its Max's, Recruit's and Cancel's started since they were last taken
    /// (E24 M7 T8b, [`message::Open::sounds`]), taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.window.sounds()
    }

    /// The left button pressed at `point` (on the screen): on the bar its press (when enabled; a
    /// value reported is the amount, [`Self::scrolled`]); on the edit its focus and its text read
    /// ([`Self::read`]); on a card its selection or its creature's dialog; on a button the button
    /// down.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if self.window.holds_mouse() || self.bar.held() {
            return Answer::Nothing;
        }
        let inside = self.inside(point);
        if self.bar.contains(inside) {
            if !self.enabled(BAR) {
                return Answer::Nothing;
            }
            let value = self.bar.press(inside);
            self.scrolled(value);
            return Answer::Changed;
        }
        if Self::on_edit(inside) {
            self.edit.set_focus(true);
            self.read();
            return Answer::Changed;
        }
        if let Some(card) = self.card_at(inside) {
            return self.card_pressed(card, false);
        }
        let outcome = self.window.press(point);
        self.answer(outcome)
    }

    /// The right button pressed at `point` (on the screen): on a card its creature's dialog,
    /// held; else nothing (the procedure's 0x200/0xE takes only the cards).
    pub fn right_press(&mut self, point: [i32; 2]) -> Answer {
        if self.window.holds_mouse() || self.bar.held() {
            return Answer::Nothing;
        }
        let inside = self.inside(point);
        match self.card_at(inside) {
            Some(card) => self.card_pressed(card, true),
            None => Answer::Nothing,
        }
    }

    /// Card `card` pressed (0x550F4D on, per card): by the left button another card than the
    /// selected one is selected (the amount 0, the bar at 0, the selection with its refresh);
    /// the selected card's left press, or any card's right press, asks its creature's dialog.
    fn card_pressed(&mut self, card: usize, held: bool) -> Answer {
        if held || card == self.selected {
            return Answer::Creature { card, held };
        }
        self.selected = card;
        self.amount = 0;
        self.bar.set_value(0);
        self.set_enabled(RECRUIT, false);
        self.select(true);
        Answer::Changed
    }

    /// The mouse moved to `point`: the bar it holds follows it (its thumb dragged), else the
    /// button it holds follows it on or off.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        if self.bar.held() {
            let value = self.bar.moved(self.inside(point));
            self.scrolled(value);
            return Answer::Changed;
        }
        let outcome = self.window.moved(point);
        self.answer(outcome)
    }

    /// The left button released: the bar let go (an arrow steps it), else the button held clicks
    /// when the mouse is still over it.
    pub fn release(&mut self) -> Answer {
        if self.bar.held() {
            let value = self.bar.release();
            self.scrolled(value);
            return Answer::Changed;
        }
        let outcome = self.window.release();
        self.answer(outcome)
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks a
    /// button): Enter Recruit's and Escape Cancel's (refused by the edit, 0x5BBA20); every other
    /// key to the edit while it has the focus, its text read when it takes it; else M Max's.
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        match scan.code {
            RETURN | ESCAPE => {
                let key = if scan.code == RETURN {
                    Key::Ok
                } else {
                    Key::Cancel
                };
                let outcome = self.window.key(key, by);
                return self.answer(outcome);
            }
            _ => {}
        }
        if self.window.holds_mouse() {
            return Answer::Nothing;
        }
        if self.edit.focused() {
            if !self.edit.key(scan) {
                return Answer::Nothing;
            }
            self.read();
            return Answer::Changed;
        }
        if scan.code == MAX_KEY {
            let outcome = self.window.key_on(MAX, by);
            return self.answer(outcome);
        }
        Answer::Nothing
    }

    /// One of the edit's own keys (the client's profile: the viewer's key table, `h3_ui::edit`'s
    /// [`Caret`]) to the edit while it has the focus, its text read.
    pub fn caret_key(&mut self, caret: Caret) -> Answer {
        if self.window.holds_mouse() || !self.edit.focused() || !self.edit.caret_key(caret) {
            return Answer::Nothing;
        }
        self.read();
        Answer::Changed
    }

    /// A character typed (the client's profile: the window's text input) into the edit while it
    /// has the focus, its text read.
    pub fn typed(&mut self, c: char) -> Answer {
        if self.window.holds_mouse() || !self.edit.focused() || !self.edit.typed(c) {
            return Answer::Nothing;
        }
        self.read();
        Answer::Changed
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let outcome = self.window.key_up(by);
        self.answer(outcome)
    }

    /// Lets what the key `by` holds go without its click (a release a held popup took: CLT-Q39
    /// (b)).
    pub fn let_go(&mut self, by: &str) -> Answer {
        let outcome = self.window.let_go(Some(by));
        self.answer(outcome)
    }

    /// The mouse moved to `point`: over another item than the one it was last over (the item
    /// that takes the mouse there: a disabled button is not, so the disabled Recruit's hint never
    /// shows; recorded), the status line's text that item's ([`Hints`]: Max's, Recruit's,
    /// Cancel's, else none; 0x551204). Nothing while the mouse holds a button or the bar. Whether
    /// the text was set.
    pub fn hover(&mut self, point: [i32; 2]) -> bool {
        if self.window.holds_mouse() || self.bar.held() {
            return false;
        }
        let message = &self.window.message;
        let item = message
            .dialog
            .item_taking(point, &message.shown)
            .map(Item::id);
        if self.hovered == Some(item) {
            return false;
        }
        self.hovered = Some(item);
        let text = match item {
            Some(MAX) => self.hints.max.clone(),
            Some(RECRUIT) => self.hints.recruit.clone(),
            Some(CANCEL) => self.hints.cancel.clone(),
            _ => String::new(),
        };
        self.window.message.shown.texts.insert(STATUS, text);
        true
    }

    /// The dialog's draw list, its players' colours from `players`: its shadow and items, the edit
    /// with its caret, the frames' outlines (the selected card's in [`SELECTED_ENTRY`]), the bar,
    /// darkened while disabled.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        self.edit.place(AMOUNT, &mut draws);
        let [px, py] = message.dialog.place;
        let selected = u16::try_from(self.selected).map_or(CARDS, |s| CARDS.saturating_add(s));
        for item in &message.dialog.items {
            let Item::Area(a) = item else {
                continue;
            };
            let card = (CARDS..CARDS + 4).contains(&a.id);
            if !card && !BOXES.contains(&a.id) {
                continue;
            }
            let entry = if a.id == selected {
                SELECTED_ENTRY
            } else {
                FRAME_ENTRY
            };
            let at = [px.saturating_add(a.at[0]), py.saturating_add(a.at[1])];
            draws.extend(message::outline_in(at, a.size, &self.palette, entry));
        }
        draws.extend(self.bar.draws(message.dialog.place));
        // A disabled bar is darkened after its draw (`dialog_item_darken` 0x5FE800: the scroll
        // bar keeps the base's; recorded, `poor`); the buttons draw their disabled frame alone.
        if !self.enabled(BAR) {
            let look = self.bar.look();
            draws.push(Draw::Darken {
                rect: [
                    px.saturating_add(look.at[0]),
                    py.saturating_add(look.at[1]),
                    look.size[0],
                    look.size[1],
                ],
            });
        }
        draws
    }

    /// Item `id` enabled or disabled (its vtable +0x24).
    fn set_enabled(&mut self, id: u16, on: bool) {
        self.window
            .message
            .shown
            .states
            .entry(id)
            .or_default()
            .disabled = !on;
    }

    /// The bar's reported `value` (0x54E800), if any: the amount, Recruit enabled for a value
    /// above 0, then the selection.
    fn scrolled(&mut self, value: Option<i32>) {
        let Some(value) = value else {
            return;
        };
        self.amount = u32::try_from(value).unwrap_or(0);
        self.set_enabled(RECRUIT, self.amount != 0);
        self.select(false);
    }

    /// The edit's text read (the procedure's 0x200/0xC, 0x550EC2): the amount `atoi` of it held
    /// to [0, most], the bar set to it, Recruit enabled for an amount above 0, the selection.
    fn read(&mut self) {
        let most = i64::from(self.most);
        self.amount = u32::try_from(atoi(self.edit.text()).clamp(0, most)).unwrap_or(0);
        self.bar
            .set_value(i32::try_from(self.amount).unwrap_or(i32::MAX));
        self.set_enabled(RECRUIT, self.amount != 0);
        self.select(false);
    }

    /// Max clicked (0x550E40): the amount the most, the bar set to it, Recruit enabled for an
    /// amount above 0, the selection.
    fn max(&mut self) {
        self.amount = self.most;
        self.bar
            .set_value(i32::try_from(self.amount).unwrap_or(i32::MAX));
        self.set_enabled(RECRUIT, self.amount != 0);
        self.select(false);
    }

    /// The selection (`recruit_dialog_select` 0x5503A0) of the card selected: its title, the
    /// count available less the amount, the most, the amount held to it, the three controls
    /// enabled, with `refresh` the bar reset to the most + 1 ticks and set to the amount; the
    /// amount, the cost of one and the totals' texts.
    fn select(&mut self, refresh: bool) {
        let Some(card) = self.cards.get(self.selected) else {
            return;
        };
        let (title, count, cost, other) = (card.title.clone(), card.count, card.cost, card.other());
        let afford = |have: u32, each: u32| have.checked_div(each).unwrap_or(u32::MAX);
        let mut most = afford(self.resources[GOLD], cost[GOLD]).min(count);
        if let Some((r, each)) = other {
            most = most.min(afford(self.resources[r], each));
        }
        self.most = most;
        self.amount = self.amount.min(most);
        let can = most > 0 && !self.read_only;
        self.set_enabled(RECRUIT, self.amount != 0 && can);
        self.set_enabled(MAX, can);
        self.set_enabled(BAR, can);
        if refresh {
            self.bar
                .reset(i32::try_from(most).unwrap_or(i32::MAX).saturating_add(1));
            self.bar
                .set_value(i32::try_from(self.amount).unwrap_or(i32::MAX));
        }
        let amount = format!("{}", self.amount);
        self.edit.set_text(&amount);
        let other_cost = other.map_or(0, |(_, each)| each);
        let texts = [
            (TITLE, title),
            (AVAILABLE, format!("{}", count.saturating_sub(self.amount))),
            (AMOUNT, amount),
            (
                TOTAL_GOLD,
                format!("{}", u64::from(cost[GOLD]) * u64::from(self.amount)),
            ),
            (COST_GOLD, format!("{}", cost[GOLD])),
            (
                TOTAL_OTHER,
                format!("{}", u64::from(other_cost) * u64::from(self.amount)),
            ),
            (COST_OTHER, format!("{other_cost}")),
        ];
        let shown = &mut self.window.message.shown.texts;
        for (id, text) in texts {
            shown.insert(id, text);
        }
    }

    /// The buttons' `outcome` as the host's answer: Max's the most, Recruit's the purchase asked,
    /// Cancel's the close.
    fn answer(&mut self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(MAX) => {
                self.max();
                Answer::Changed
            }
            Outcome::Closed(RECRUIT) => Answer::Recruit {
                card: self.selected,
                amount: self.amount,
            },
            Outcome::Closed(_) => Answer::Cancel,
        }
    }
}

#[cfg(test)]
mod tests;
