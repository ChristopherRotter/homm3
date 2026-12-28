//! The market window (`market_window_run` 0x5EA130; E24 M6 T6d1, `docs/epics/E24-design-m6.md`
//! §6.37): one dialog a screen, the screen's buttons ending it with another screen's number, its
//! close ending the window. One window for every caller of the original's: a Trading Post on the
//! map (kind 1: screens 0 and 1), a Black Market (kind 2: screen 2), a Freelancer's Guild (kind 3:
//! screen 4) and a town's Marketplace, Artifact Merchants and Freelancer's Guild (kind 0, every
//! screen by the town). Built so far: the frame and **screen 0** (resources for resources,
//! `market_resources_create` 0x5DF5F0, `_redraw` 0x5EA6E0, `_proc` 0x5ECFE0), **screen 1**
//! (resources to another player, `market_transfer_create` 0x5E16C0, `_redraw` 0x5EAF50, `_proc`
//! 0x5ED550), since E24 M6 T6d2 **screen 4** (creatures for resources,
//! `market_sell_creatures_create` 0x5E7C80, `_redraw` 0x5EC550, `_proc` 0x5EE890; §6.38) and since
//! E24 M6 T6d3a **screen 2** (artifacts bought, `market_buy_artifact_create` 0x5E3730, `_redraw`
//! 0x5EB6A0, `_proc` 0x5ED9E0; §6.39) and since E24 M6 T6d3b **screen 3** (a town's artifacts
//! sold, `market_sell_artifact_create` 0x5E5730, `_redraw` 0x5EBE80, `_slot` 0x5EA5D0, `_proc`
//! 0x5EDF60, its hint 0x5EE6C0; §6.40). [`layout`] builds a screen's items in the executable's
//! order; [`Open`] is the window on the screen, each input answering what its host does next
//! ([`Answer`]); the facts it shows (the treasury, each pair's lot, the recipients, the hero's army
//! and its lots, the stock and its prices, the hero's artifacts and their prices, the title, which
//! screens' buttons show) are its host's ([`Market`]).
//!
//! The original's rules:
//! - **The window** at [`PLACE`] (100, 3) whoever opens it, 601 × 593 with a shadow (the flags
//!   0x12); its background (`TPMrkReS.pcx` on screen 0, `TPMrkPtS.pcx` on 1) in the viewing
//!   player's colours (0x200/0xD to item 0); the title in `bigfont.fnt` colour 7 by the kind (a
//!   town's GENRLTXT 159, a Trading Post's 160, the Freelancer's Guild's object name); the
//!   trader's words (item 2, centred both ways); the two panels' headers; the status line
//!   (`StatBar.pcx` and its text, items 146 and 147); OK (`iOk6432.def`, Enter and Escape).
//! - **The selection** (the procedures' 0x200/0xC: **at the press**): a resource of the left
//!   panel (its frame `TPMrkSe1.pcx`, items 28 to 34) the given one; on screen 0 a resource of the
//!   right panel (63 to 69) the wanted one, on screen 1 a recipient (`TPMrkSe2.pcx`, 70 to 76).
//!   The same pick again does nothing. A new pair (both picked) resets the bar: its most
//!   ([`Open::most`]: the given resource held over the lot's given count, the transfer's whole
//!   stock), the amount 0. Each frame shows only around its pick (bit 4) but takes the mouse
//!   always (bit 2).
//! - **A pair** (both picked and different): Trade (`TPMrkB.def`), Max (`TPMrkBu6.def`) and the
//!   bar enabled, the pair's pictures and amounts shown (the given amount the lots × the lot's
//!   given count, the wanted the lots × its wanted count; the transfer's recipient's flag and
//!   name), the trader's offer (GENRLTXT 158, 166). **No pair** (nothing, one side, or the same
//!   resource twice): Trade, Max and the bar disabled (0x1000: their frame 2, the bar darkened),
//!   the bar at 0, the pair's items hidden, the trader's welcome (164, 168) or, after a trade,
//!   its bargain (163, 167).
//! - **The rates** (screen 0's right labels, items 77 to 83, once a given resource is picked):
//!   the given one "n/a" (165); another its lot, "%d" of the wanted count when one is given,
//!   "1/%d" of the given count else (the executable's literal 0x68C5DC).
//! - **The bar** (`h3_ui::scrollbar`, a horizontal bar not blue at (231, 490), 137 × 16, eleven
//!   ticks until a pair): its value the amount (the callbacks 0x5E1600, 0x5E3670). **Max** the
//!   amount the most. **Trade** with an amount: the trade or the transfer ([`Answer::Trade`],
//!   [`Answer::Transfer`], the host's), then both picks cleared and the bargain shown
//!   ([`Open::traded`]); with none nothing. The window stays open.
//! - **The screens' buttons** (16 + n leads to screen n; which show is the host's, by the kind):
//!   the picks cleared, the other screen's dialog in its place.
//! - **The hover** (each procedure's type 4: the items' dispatch, then on entering another item
//!   its hint, 0x5ED3A0 and 0x5ED850): the newest item holding the point that takes the mouse
//!   (the hidden frames, the disabled buttons and bar too); its hint into the status line, the
//!   line drawn and shown at once: Trade's, Max's, the screen buttons' and OK's (Help.txt 595 to
//!   600 on screen 0, 603 to 607 on screen 1), a resource's name, a recipient's "%s player"
//!   (GENRLTXT 198); any other item and off the window none (empty).
//! - **The right button:** no item has a right-click text or a hint of its own
//!   (`dialog_right_click` 0x5FF790): nothing.
//! - **The press sample** ([`crate::press`]): Trade's, Max's, the screen buttons' and OK's
//!   `button.wav` as each goes down; none for a disabled one, a frame's press or the bar's.
//!
//! Screen 4's (the Freelancer's Guild's, §6.38), where it differs:
//! - **The left panel is the hero's army:** each slot with a creature its portrait
//!   (`twcrport.def` at the creature + 2, items 132 to 138), its count (35 to 41, at the rows
//!   `market_sell_count_rows` 0x68C4C0 gives) and its frame (`TPMrkSe4.pcx`, 139 to 145: the
//!   given slot's pick, drawn around it alone, taking the mouse); an empty slot neither shows nor
//!   takes the mouse. No treasury shows.
//! - **A pair** (a slot and a resource): the given creature's portrait (item 10) and its count,
//!   the resource and its units; the trader's offer GENRLTXT 270 ([`Texts::sales`]); the rates the
//!   given slot's lots ("%d" units for one creature, "1/%d" creatures for one unit), no "n/a";
//!   the most the stack's count, less one when the army has one stack, over the lot's creatures
//!   ([`Open::most`]). Trade's sale: [`Answer::Sell`].
//! - **The title** BLDGSPEC's Freelancer's Guild ([`Texts::guild`]) whatever the kind, the left
//!   header the hero's creatures ([`Texts::creatures`]); the buttons 16 and 17 (to screens 0 and
//!   1) hidden at a map's guild (kind 3: [`Market::buttons`] without them).
//! - **The hover:** a slot's frame its creature's plural ([`Texts::plurals`]), Help.txt 624 to 628
//!   for the buttons.
//! - **A right press on a slot** holds the map's creature dialog of the hero's stack while the
//!   button is ([`Open::right_press`]: the slot; the host lays the dialog out, `creature_dialog`
//!   0x4C6C50 at (119, 20) without Dismiss); anywhere else nothing.
//!
//! Screen 2's (the artifacts bought: a Black Market's, a town's Artifact Merchants', §6.39), where
//! it differs:
//! - **The right panel is the stock:** each entry's artifact (`artifact.def` 44 × 44 at the
//!   artifact's number, items 56 to 62), its price's label (77 to 83) and its frame
//!   (`TPMrkSe1.pcx`, 63 to 69: the wanted entry's pick, drawn around it alone, taking the
//!   mouse); a sold entry (none) neither shows nor takes the mouse. The labels "1/%d" of the
//!   entry's price in the given resource (the executable's literal 0x68C5DC), none without one.
//! - **A pair** (a resource and an entry): the resource (item 3) and the artifact (item 8)
//!   shown, the price paid (item 4: the amount × the price) and the count bought (item 12: the
//!   amount); the amount 1 when the treasury holds the price, else 0 (Trade then disabled); the
//!   trader's offer GENRLTXT 268 ([`Texts::purchases`]). No Max, no bar: a Trade buys one
//!   ([`Answer::Buy`]), the entry sold.
//! - **The title** by the kind ([`Texts::stock_title`]: a Black Market's GENRLTXT 350, a town's
//!   BLDGSPEC's Artifact Merchants), the right header GENRLTXT 169; the buttons 16, 17 and 19 (to
//!   screens 0, 1 and 3) hidden at a Black Market (kind 2: [`Market::buttons`] without them).
//! - **The hover:** an entry's frame its artifact's name ([`Texts::artifacts`]), a sold one's
//!   none; Help.txt 610 to 614 for the buttons.
//! - **A right press on an entry** holds its artifact's box while the button is
//!   ([`Open::right_press`]: the entry; the host lays the box out, `artifact_box` 0x4D9A00: the
//!   description at y 28, centred across, style 4); anywhere else nothing.
//!
//! Screen 3's (a town's artifacts sold, §6.40; only through screen 2's button 19), where it
//! differs:
//! - **The left side is the hero's artifacts:** 23 places, the 18 worn positions 0 to 17 (the
//!   original's order: SoD's fifth misc position never shown, MCL-Q228 (a)) and five of the
//!   backpack, each its artifact (`artifact.def`, items 84 to 106) under its frame
//!   (`TPMrkSe3.pcx`, 107 to 129: the given place's pick, drawn around it alone); an empty place
//!   neither shows nor takes the mouse. The backpack's five are its first with fewer than six
//!   artifacts, else from the scroll's offset on, wrapping ([`Open::offset`]); the arrows (130 and
//!   131, `hsbtns3.def`, `hsbtns5.def`, the keys Left and Right) move it by one, disabled below
//!   six. No treasury shows.
//! - **A pair** (a place and a resource): the artifact (item 9), "1" (item 4), the resource (11)
//!   and the price (12); Trade enabled (one artifact a trade, [`Answer::SellArtifact`]); the
//!   trader's offer GENRLTXT 269 ([`Texts::sale_offers`]). The labels (77 to 83) the given
//!   place's price in each resource ("%d"), none without one. Positions 13 to 17 (the war
//!   machines and the book) are not picked: GENRLTXT 22 in an OK box over the window
//!   ([`Answer::Untradable`], the host's).
//! - **The price after a scroll** (T-20, `TWN-QUIRK-18`): in the client's profile the place shown
//!   is priced, named and sold; in the original's ([`Market::bugs`]) the labels and the rate are
//!   backpack place p − 18's without the offset while the offer's artifact, the hint, the right
//!   press and the sale take (offset + p − 18) mod the count, as the executable's.
//! - **The title** BLDGSPEC's Artifact Merchants whatever the kind, the left header the hero's
//!   artifacts ([`Texts::hero_artifacts`]); the buttons 16, 17 and 18 (to screens 0, 1 and 2)
//!   never hidden by the screen.
//! - **The hover:** a place's frame its artifact's name ([`Texts::artifact_names`]); Help.txt 617
//!   to 621 for the buttons; the arrows none.
//! - **A right press on a place** but the book's holds its artifact's box while the button is
//!   ([`Open::right_press`]: the position; [`Open::place`] what it names).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use serde::Deserialize;

use crate::input::{Did, Input};
use crate::message::{Key, MessageBox};
use crate::press::Samples;
use crate::scrollbar::{self, Scrollbar};
use crate::ui::{Area, Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown, State};

/// The background (screen 0's `TPMrkReS.pcx`, screen 1's `TPMrkPtS.pcx`), in the viewing
/// player's colours.
pub const BACKGROUND: u16 = 0;
/// The title (by the kind).
pub const TITLE: u16 = 1;
/// The trader's words (GENRLTXT 158, 163, 164 on screen 0; 166 to 168 on screen 1).
pub const TRADER: u16 = 2;
/// The given resource's picture under the panels.
pub const GIVEN: u16 = 3;
/// The given amount.
pub const GIVEN_AMOUNT: u16 = 4;
/// Trade (`TPMrkB.def`).
pub const TRADE: u16 = 5;
/// The bar (its area: drawn by [`Open::draws`]).
pub const BAR: u16 = 6;
/// Max (`TPMrkBu6.def`).
pub const MAX: u16 = 7;
/// Screen 0's wanted resource's picture.
pub const WANTED: u16 = 11;
/// Screen 0's wanted amount, screen 1's recipient's name.
pub const WANTED_AMOUNT: u16 = 12;
/// Screen 1's recipient's flag (`crest58.def`).
pub const RECIPIENT: u16 = 13;
/// The left panel's header (GENRLTXT 271).
pub const LEFT_HEADER: u16 = 14;
/// The right panel's header (169 on screen 0, 170 on screen 1).
pub const RIGHT_HEADER: u16 = 15;
/// The button to screen `n` is `TO_SCREEN + n`.
pub const TO_SCREEN: u16 = 16;
/// The left panel's resource `r`'s picture is `PICTURES + r`.
pub const PICTURES: u16 = 21;
/// The left panel's resource `r`'s frame (its press) is `GIVE + r`.
pub const GIVE: u16 = 28;
/// The treasury's count of resource `r` is `COUNTS + r`.
pub const COUNTS: u16 = 35;
/// Screen 0's right panel's resource `r`'s picture is `OFFERED + r`.
pub const OFFERED: u16 = 42;
/// Screen 1's recipient `k`'s flag is `FLAGS + k`.
pub const FLAGS: u16 = 49;
/// Screen 0's right panel's resource `r`'s frame is `TAKE + r`.
pub const TAKE: u16 = 63;
/// Screen 1's recipient `k`'s frame is `RECIPIENTS + k`.
pub const RECIPIENTS: u16 = 70;
/// Screen 0's rate of resource `r` is `RATES + r`, screen 1's recipient `k`'s name `RATES + k`.
pub const RATES: u16 = 77;
/// Screen 4's given creature's portrait (`twcrport.def`).
pub const PORTRAIT: u16 = 10;
/// Screen 2's wanted artifact's picture (`artifact.def` 44 × 44).
pub const ARTIFACT: u16 = 8;
/// Screen 2's entry `k`'s artifact is `ARTIFACTS + k` (its frame `TAKE + k`, its price's label
/// `RATES + k`).
pub const ARTIFACTS: u16 = 56;
/// Screen 4's slot `k`'s portrait is `SLOT_PORTRAITS + k`.
pub const SLOT_PORTRAITS: u16 = 132;
/// Screen 4's slot `k`'s frame (its press) is `SLOTS + k`.
pub const SLOTS: u16 = 139;
/// Screen 3's offered artifact's picture (`artifact.def` 44 × 44).
pub const SOLD: u16 = 9;
/// Screen 3's place `p`'s artifact is `SALE_PICTURES + p` (`artifact.def` 44 × 44).
pub const SALE_PICTURES: u16 = 84;
/// Screen 3's place `p`'s frame (its press) is `SALE_FRAMES + p` (`TPMrkSe3.pcx` 48 × 48).
pub const SALE_FRAMES: u16 = 107;
/// Screen 3's backpack's left arrow (`hsbtns3.def`, the key Left).
pub const BACKPACK_LEFT: u16 = 130;
/// Screen 3's backpack's right arrow (`hsbtns5.def`, the key Right).
pub const BACKPACK_RIGHT: u16 = 131;
/// Screen 3's worn positions (the original's 0 to 17; SoD's fifth misc position, 18, never
/// shown).
pub const WORN: usize = 18;
/// Screen 3's places: the worn positions, then the backpack's five.
pub const SALE_PLACES: usize = 23;
/// Screen 3's positions not for sale (the war machines and the spell book: GENRLTXT 22's box).
pub const UNTRADABLE: core::ops::Range<usize> = 13..18;
/// Screen 3's spell book's position (no right press there).
const BOOK: usize = 17;
/// The backpack's count from which screen 3 scrolls (and its arrows are enabled).
const SCROLLS: usize = 6;
/// The status line's picture (`StatBar.pcx`).
pub const STATUS_BAR: u16 = 146;
/// The status line.
pub const STATUS: u16 = 147;
/// OK (`iOk6432.def`, Enter and Escape): the window's end.
pub const OK: u16 = 0x7802;

/// Where the window is (`market_window_run` 0x5EA171: the screens' creates' place).
pub const PLACE: [i32; 2] = [100, 3];
/// Its size (0x5DF618); it casts a shadow (the flags 0x12).
pub const SIZE: [i32; 2] = [601, 593];
/// The resources (the panels' seven).
pub const RESOURCES: usize = 7;
/// The recipients' rows at most (the transfer's seven).
pub const ROWS: usize = 7;
/// A hero's army's slots (screen 4's seven).
pub const ARMY_SLOTS: usize = 7;
/// Screen 4's counts' y by row (`market_sell_count_rows` 0x68C4C0, set by the redraw: the create
/// puts them at screen 0's).
const SLOT_COUNT_Y: [i32; 3] = [191, 289, 387];
/// Screen 4's portraits' y by row (the create's literals; x 4 right of the counts').
const SLOT_PORTRAIT_Y: [i32; 3] = [123, 221, 319];
/// Screen 2's artifacts' places by column and row (`market_buy_artifact_create` 0x5E4388 to
/// 0x5E4592: 44 × 44, centred in screen 0's right panel's frames).
const STOCK_X: [i32; 3] = [341, 424, 506];
const STOCK_Y: [i32; 3] = [182, 261, 340];
/// Screen 3's places' artifacts' corners (`market_sell_artifact_create` 0x5E63AE to 0x5E6AFE: the
/// worn positions 0 to 17, the backpack's five); each frame 2 left and 2 above its artifact.
const SALE_AT: [[i32; 2]; SALE_PLACES] = [
    [148, 76],
    [207, 288],
    [148, 126],
    [22, 115],
    [201, 230],
    [148, 177],
    [70, 115],
    [249, 230],
    [154, 341],
    [22, 189],
    [38, 239],
    [54, 290],
    [70, 341],
    [203, 76],
    [249, 76],
    [249, 122],
    [249, 168],
    [249, 357],
    [42, 411],
    [88, 411],
    [134, 411],
    [180, 411],
    [226, 411],
];
/// A resource's column and row in a panel (wood, mercury, ore; sulfur, crystal, gems; gold).
const CELLS: [(usize, usize); RESOURCES] = [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (1, 2)];
/// The panels' columns' x (the creates' literals): the left panel's pictures, counts and frames,
/// then the right panel's pictures, rates and frames.
const COLUMNS: [[i32; 3]; 6] = [
    [58, 141, 223],
    [41, 124, 207],
    [37, 120, 203],
    [346, 429, 512],
    [328, 411, 494],
    [325, 408, 491],
];
/// The panels' rows' y: the pictures', the counts' and rates', the frames'.
const ROWS_Y: [[i32; 3]; 3] = [[190, 269, 348], [230, 309, 388], [180, 259, 338]];
/// A recipient's flag's place (`crest58.def` 58 × 64; screen 1's right panel); its name 5 left
/// and 67 below, its frame 7 left and 3 above.
const FLAG_AT: [[i32; 2]; ROWS] = [
    [333, 84],
    [416, 84],
    [499, 84],
    [333, 202],
    [416, 202],
    [499, 202],
    [416, 320],
];

/// Resource `r`'s place in the panels: `column` of [`COLUMNS`], `row` of [`ROWS_Y`].
fn cell(r: usize, column: usize, row: usize) -> [i32; 2] {
    let (c, k) = CELLS[r % RESOURCES];
    [COLUMNS[column][c], ROWS_Y[row][k]]
}

/// The window's assets and fonts (the layout's `[market]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketLayout {
    /// Screen 0's background (`TPMrkReS.pcx`).
    pub resources_background: String,
    /// Screen 1's background (`TPMrkPtS.pcx`).
    pub transfer_background: String,
    /// The title's font (`bigfont.fnt`).
    pub title_font: String,
    /// The other texts' font (`smalfont.fnt`).
    pub font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// The resources' pictures (`resource.def`).
    pub resources: String,
    /// The recipients' flags (`crest58.def`).
    pub flags: String,
    /// A resource's frame (`TPMrkSe1.pcx`).
    pub frame: String,
    /// A recipient's frame (`TPMrkSe2.pcx`).
    pub recipient_frame: String,
    /// Trade (`TPMrkB.def`).
    pub trade: String,
    /// Max (`TPMrkBu6.def`; the game draws its frames by their names from `TPMrkB.def`'s, the
    /// DEF loaded first with them, in its own palette: the host's batch, `h3_map_view::batch::
    /// FRAMES_BY_NAME`).
    pub max: String,
    /// The button to screen 0 (`TPMrkBu5.def`).
    pub to_resources: String,
    /// The button to screen 1 (`TPMrkBu1.def`).
    pub to_transfer: String,
    /// The button to screen 2 (`TPMrkBu2.def`).
    pub to_artifacts: String,
    /// The button to screen 4 (`TPMrkBu4.def`).
    pub to_creatures: String,
    /// Screen 4's background (`TPMrkCrS.pcx`).
    pub creatures_background: String,
    /// Screen 4's creatures' portraits (`twcrport.def`: the creature + 2).
    pub portraits: String,
    /// Screen 4's slot's frame (`TPMrkSe4.pcx`).
    pub slot_frame: String,
    /// Screen 2's background (`TPMrkAbS.pcx`).
    pub artifacts_background: String,
    /// Screen 2's artifacts' pictures (`artifact.def`: the artifact's number).
    pub artifacts: String,
    /// The button to screen 3 (`TPMrkBu3.def`).
    pub to_sale: String,
    /// Screen 3's background (`TPMrkAsS.pcx`).
    pub sale_background: String,
    /// Screen 3's place's frame (`TPMrkSe3.pcx`).
    pub sale_frame: String,
    /// Screen 3's backpack's left arrow (`hsbtns3.def`).
    pub backpack_left: String,
    /// Screen 3's backpack's right arrow (`hsbtns5.def`).
    pub backpack_right: String,
    /// OK (`iOk6432.def`).
    pub ok: String,
    /// The status line's picture (`StatBar.pcx`).
    pub status: String,
    /// The bar (a horizontal bar not blue: `iGPCrDiv.def`'s buttons over `slider.pcx`).
    pub bar: scrollbar::Look,
}

/// A screen of the window (`market_screen` 0x6AAAA4), by its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Screen {
    /// 0: resources for resources.
    Resources,
    /// 1: resources to another player.
    Transfer,
    /// 2: artifacts bought (E24 M6 T6d3a).
    Buy,
    /// 3: a town's artifacts sold (E24 M6 T6d3b).
    SellArtifact,
    /// 4: creatures for resources (E24 M6 T6d2).
    Sell,
}

impl Screen {
    /// Its number (the button leading to it is [`TO_SCREEN`] + it).
    #[must_use]
    pub const fn number(self) -> u16 {
        match self {
            Self::Resources => 0,
            Self::Transfer => 1,
            Self::Buy => 2,
            Self::SellArtifact => 3,
            Self::Sell => 4,
        }
    }

    /// The screen of number `n`, none for a screen not built.
    #[must_use]
    pub const fn of(n: u16) -> Option<Self> {
        match n {
            0 => Some(Self::Resources),
            1 => Some(Self::Transfer),
            2 => Some(Self::Buy),
            3 => Some(Self::SellArtifact),
            4 => Some(Self::Sell),
            _ => None,
        }
    }

    /// The screens its dialog has a button to, each with the button's place (the creates': screen
    /// 0's 17, 18 and 20, screen 1's 16 and 18, screen 2's 16, 17 and 19, screen 3's 16, 17 and
    /// 18, screen 4's 16 and 17).
    #[must_use]
    pub const fn buttons(self) -> &'static [(u16, [i32; 2])] {
        match self {
            Self::Resources => &[(1, [18, 521]), (2, [18, 451]), (4, [515, 451])],
            Self::Transfer => &[(0, [515, 451]), (2, [18, 451])],
            Self::Buy => &[(0, [515, 451]), (1, [18, 521]), (3, [18, 451])],
            Self::SellArtifact => &[(0, [515, 471]), (1, [18, 521]), (2, [18, 471])],
            Self::Sell => &[(0, [515, 451]), (1, [18, 521])],
        }
    }
}

/// A place of screen 3's hero's artifacts: a worn position in the original's order (0 to 17) or
/// the backpack's index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// A worn position.
    Worn(usize),
    /// The backpack's index.
    Backpack(usize),
}

/// A rate (the engine's lot): so many of the given for so many of the wanted, one of them 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lot {
    /// How many of the given one lot takes.
    pub give: u32,
    /// How many of the wanted one lot gives.
    pub take: u32,
}

impl Lot {
    /// One for one (the transfer's, `market_transfer_proc` 0x5ED758).
    pub const ONE: Self = Self { give: 1, take: 1 };

    /// Its label on screen 0's right panel (0x5EAE47 to 0x5EAE9B): the wanted count when one is
    /// given ("%d"), else "1/%d" of the given count.
    #[must_use]
    pub fn label(self) -> String {
        if self.give > 1 {
            format!("1/{}", self.give)
        } else {
            format!("{}", self.take)
        }
    }
}

/// A stack of screen 4's army: the creature (its original number: its portrait the creature + 2
/// in `twcrport.def`) and how many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stack {
    /// The creature's original number.
    pub creature: u16,
    /// How many, at least 1.
    pub count: u32,
}

/// What the window shows: its host's facts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Market {
    /// The title (by the kind: a town's Marketplace, a Trading Post, a Freelancer's Guild).
    pub title: String,
    /// The screens whose buttons show, each on a screen: (the screen, the number of the screen its
    /// button leads to).
    pub buttons: Vec<(Screen, u16)>,
    /// The current player's treasury, by resource.
    pub treasury: [u32; RESOURCES],
    /// Each pair's lot (screen 0), by (given, wanted).
    pub lots: BTreeMap<(usize, usize), Lot>,
    /// The transfer's recipients' colours, in their order (screen 1; at most [`ROWS`]).
    pub recipients: Vec<u8>,
    /// The hero's army by slot (screen 4), none for an empty slot.
    pub army: [Option<Stack>; ARMY_SLOTS],
    /// Each stack's lot (screen 4: creatures given, units gained), by (slot, resource).
    pub sales: BTreeMap<(usize, usize), Lot>,
    /// The stock by entry (screen 2): each artifact's number (its `artifact.def` frame), none
    /// for an entry sold.
    pub stock: [Option<u16>; ROWS],
    /// Each entry's price (screen 2), by (entry, resource).
    pub prices: BTreeMap<(usize, usize), u32>,
    /// The hero's worn artifacts (screen 3) by the original's position 0 to 17: each its number,
    /// none for an empty position (a combination's locked part too).
    pub worn: [Option<u16>; WORN],
    /// The hero's backpack (screen 3): each artifact's number, in its order.
    pub backpack: Vec<u16>,
    /// Each artifact's sale price (screen 3: the units of the resource it sells for), by
    /// (artifact, resource).
    pub sale_prices: BTreeMap<(u16, usize), u32>,
    /// The profile (screen 3's price after a scroll, T-20: the original's under
    /// [`Bugs::Original`]).
    pub bugs: Bugs,
}

/// A screen's buttons' hints (Help.txt's records: screen 0's 595 to 600, screen 1's 603 to 607).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hints {
    /// Trade's.
    pub trade: String,
    /// Max's.
    pub max: String,
    /// OK's.
    pub ok: String,
    /// The screens' buttons', by the number of the screen each leads to.
    pub to: BTreeMap<u16, String>,
}

/// The window's texts, its host's (formatted).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    /// The left panel's header (GENRLTXT 271).
    pub kingdom: String,
    /// Screen 0's right panel's header (169).
    pub available: String,
    /// Screen 1's right panel's header (170).
    pub players: String,
    /// Screen 0's welcome (164).
    pub welcome: String,
    /// Screen 0's words after a trade (163).
    pub bargain: String,
    /// Screen 1's welcome (168).
    pub give_away: String,
    /// Screen 1's words after a transfer (167).
    pub more: String,
    /// A rate's label of the given resource itself (165).
    pub none: String,
    /// The resources' names (a frame's hint).
    pub names: [String; RESOURCES],
    /// The colours' names (a recipient's name under its flag), by colour.
    pub colours: BTreeMap<u8, String>,
    /// A recipient's hint (198 with its colour's name), by colour.
    pub recipient: BTreeMap<u8, String>,
    /// Screen 0's offer of each pair (158 with the lot's counts, "unit" or "units" by each, the
    /// names), by (given, wanted).
    pub offers: BTreeMap<(usize, usize), String>,
    /// Screen 1's offer (166 with the resource's and the colour's names), by (resource, colour).
    pub gifts: BTreeMap<(usize, u8), String>,
    /// Each screen's buttons' hints, by its number.
    pub hints: BTreeMap<u16, Hints>,
    /// Screen 4's title (BLDGSPEC's Freelancer's Guild, whatever the kind).
    pub guild: String,
    /// Screen 4's left header (GENRLTXT 273 with the hero's name).
    pub creatures: String,
    /// Screen 4's offer of each pair (GENRLTXT 270 with the lot's units, "unit" or "units", the
    /// resource's name, the lot's creatures and the creature's singular or plural name), by
    /// (slot, resource).
    pub sales: BTreeMap<(usize, usize), String>,
    /// Each slot's creature's plural (screen 4: a slot's hint), by slot.
    pub plurals: BTreeMap<usize, String>,
    /// Screen 2's title by the kind (a Black Market's GENRLTXT 350, a town's BLDGSPEC's
    /// Artifact Merchants).
    pub stock_title: String,
    /// Screen 2's offer of each pair (GENRLTXT 268 with the artifact's name, the price, "unit"
    /// or "units" by it and the resource's name), by (entry, resource).
    pub purchases: BTreeMap<(usize, usize), String>,
    /// Each entry's artifact's name (screen 2: an entry's hint), by entry.
    pub artifacts: BTreeMap<usize, String>,
    /// Screen 3's title (BLDGSPEC's Artifact Merchants, whatever the kind).
    pub merchants: String,
    /// Screen 3's left header (GENRLTXT 272 with the hero's name).
    pub hero_artifacts: String,
    /// Screen 3's offer (GENRLTXT 269 with the price, "unit" or "units" by it, the resource's
    /// name and the artifact's), by (artifact, resource, price).
    pub sale_offers: BTreeMap<(u16, usize, u32), String>,
    /// Each artifact's name (screen 3: a place's hint), by its number.
    pub artifact_names: BTreeMap<u16, String>,
    /// Screen 3's refusal of a war machine or the book (GENRLTXT 22, an OK box).
    pub untradable: String,
}

/// A label of `font` and `colour`, centred (1) or centred both ways (5).
fn label(
    layout: &MarketLayout,
    id: u16,
    (at, size): ([i32; 2], [i32; 2]),
    style: (&str, u32, u32),
) -> Item {
    let (font, colour, align) = style;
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
}

/// A PCX picture.
fn picture(id: u16, picture: &str, at: [i32; 2], size: [i32; 2]) -> Item {
    Item::Picture(Picture {
        id,
        picture: String::from(picture),
        at,
        size: Some(size),
        hint: None,
    })
}

/// A DEF item in `frame`.
fn def(id: u16, def: &str, (at, size): ([i32; 2], [i32; 2]), frame: u32) -> Item {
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

/// A DEF button 64 × 32 in its DEF's first frames.
fn button(id: u16, def: &str, at: [i32; 2]) -> Item {
    sized_button(id, def, (at, [64, 32]))
}

/// A DEF button of `size` in its DEF's first frames.
fn sized_button(id: u16, def: &str, (at, size): ([i32; 2], [i32; 2])) -> Item {
    Item::Button(Button {
        id,
        def: String::from(def),
        at,
        size,
        frames: Frames::default(),
        hint: None,
        caption: None,
    })
}

/// A panel (the creates', in their order): the pictures, their counts or rates, their frames;
/// `first` the left panel's ids or the right's.
fn panel(
    layout: &MarketLayout,
    items: &mut Vec<Item>,
    (pictures, texts, frames): (u16, u16, u16),
    right: bool,
) {
    let small = (layout.font.as_str(), 1, 1);
    let c = if right { 3 } else { 0 };
    for (r, k) in (0..RESOURCES).zip(0_u16..) {
        items.push(def(
            pictures + k,
            &layout.resources,
            (cell(r, c, 0), [32, 32]),
            u32::from(k),
        ));
    }
    for (r, k) in (0..RESOURCES).zip(0_u16..) {
        items.push(label(
            layout,
            texts + k,
            (cell(r, c + 1, 1), [66, 20]),
            small,
        ));
    }
    for (r, k) in (0..RESOURCES).zip(0_u16..) {
        items.push(picture(
            frames + k,
            &layout.frame,
            cell(r, c + 2, 2),
            [74, 70],
        ));
    }
}

/// The button to screen `to` at `at`.
fn screen_button(layout: &MarketLayout, to: u16, at: [i32; 2]) -> Item {
    let def = match to {
        0 => &layout.to_resources,
        1 => &layout.to_transfer,
        2 => &layout.to_artifacts,
        3 => &layout.to_sale,
        _ => &layout.to_creatures,
    };
    button(TO_SCREEN + to, def, at)
}

/// Screen 4's counts (35 to 41: the create's x, the redraw's y, [`SLOT_COUNT_Y`]).
fn slot_counts(layout: &MarketLayout, items: &mut Vec<Item>) {
    let small = (layout.font.as_str(), 1, 1);
    for (slot, k) in (0..ARMY_SLOTS).zip(0_u16..) {
        let (c, row) = CELLS[slot];
        let at = [COLUMNS[1][c], SLOT_COUNT_Y[row]];
        items.push(label(layout, COUNTS + k, (at, [66, 20]), small));
    }
}

/// Screen 4's portraits (132 to 138, `twcrport.def` 58 × 64, 4 right of the counts) and their
/// frames (139 to 145, `TPMrkSe4.pcx` 72 × 90, 7 left of and 3 above the portraits).
fn slots(layout: &MarketLayout, items: &mut Vec<Item>) {
    let place = |slot: usize| {
        let (c, row) = CELLS[slot];
        [COLUMNS[1][c] + 4, SLOT_PORTRAIT_Y[row]]
    };
    for (slot, k) in (0..ARMY_SLOTS).zip(0_u16..) {
        items.push(def(
            SLOT_PORTRAITS + k,
            &layout.portraits,
            (place(slot), [58, 64]),
            0,
        ));
    }
    for (slot, k) in (0..ARMY_SLOTS).zip(0_u16..) {
        let [x, y] = place(slot);
        items.push(picture(
            SLOTS + k,
            &layout.slot_frame,
            [x - 7, y - 3],
            [72, 90],
        ));
    }
}

/// Screen 2's stock (`market_buy_artifact_create` 0x5E4388 to 0x5E48E9): the artifacts (56 to
/// 62, `artifact.def` 44 × 44), their prices' labels (77 to 83, at screen 0's rates') and their
/// frames (63 to 69, `TPMrkSe1.pcx` at screen 0's right frames').
fn stock(layout: &MarketLayout, items: &mut Vec<Item>) {
    let small = (layout.font.as_str(), 1, 1);
    for (entry, k) in (0..ROWS).zip(0_u16..) {
        let (c, row) = CELLS[entry];
        let at = [STOCK_X[c], STOCK_Y[row]];
        items.push(def(ARTIFACTS + k, &layout.artifacts, (at, [44, 44]), 0));
    }
    for (entry, k) in (0..ROWS).zip(0_u16..) {
        items.push(label(
            layout,
            RATES + k,
            (cell(entry, 4, 1), [66, 20]),
            small,
        ));
    }
    for (entry, k) in (0..ROWS).zip(0_u16..) {
        items.push(picture(
            TAKE + k,
            &layout.frame,
            cell(entry, 5, 2),
            [74, 70],
        ));
    }
}

/// Screen 3 at `place` laid out as `market_sell_artifact_create` 0x5E5730 builds it, its background
/// in the colours of `player`: the title, the trader's words (319, 50), the resource wanted (11,
/// (429, 480)), the artifact offered (9, (135, 469)), the count (4, (124, 519)) and the price (12,
/// (411, 520)), the headers (14 (28, 48), 15 (317, 139)), Trade (268, 520), the buttons 16 (515,
/// 471), 17 (18, 521) and 18 (18, 471), the right panel as screen 0's, the places' artifacts (84
/// to 106), the backpack's arrows (130 (18, 410), 131 (271, 410), 22 × 46), the places' frames (107
/// to 129), the status line and OK. No Max, no bar, no left panel.
fn sale_layout(layout: &MarketLayout, (place, player): ([i32; 2], u8)) -> MessageBox {
    let small = (layout.font.as_str(), 1, 1);
    let mut items = alloc::vec![
        picture(BACKGROUND, &layout.sale_background, [0, 0], SIZE),
        label(
            layout,
            TITLE,
            ([0, 15], [SIZE[0], 30]),
            (&layout.title_font, 7, 1)
        ),
        label(layout, TRADER, ([319, 50], [250, 77]), (&layout.font, 1, 5)),
        def(WANTED, &layout.resources, ([429, 480], [32, 32]), 0),
        def(SOLD, &layout.artifacts, ([135, 469], [44, 44]), 0),
        label(layout, GIVEN_AMOUNT, ([124, 519], [66, 20]), small),
        label(layout, WANTED_AMOUNT, ([411, 520], [66, 20]), small),
        label(layout, LEFT_HEADER, ([28, 48], [257, 20]), small),
        label(layout, RIGHT_HEADER, ([317, 139], [257, 20]), small),
        button(TRADE, &layout.trade, [268, 520]),
    ];
    for &(to, at) in Screen::SellArtifact.buttons() {
        items.push(screen_button(layout, to, at));
    }
    panel(layout, &mut items, (OFFERED, RATES, TAKE), true);
    for (k, at) in (0_u16..).zip(SALE_AT) {
        items.push(def(SALE_PICTURES + k, &layout.artifacts, (at, [44, 44]), 0));
    }
    items.extend([
        sized_button(BACKPACK_LEFT, &layout.backpack_left, ([18, 410], [22, 46])),
        sized_button(
            BACKPACK_RIGHT,
            &layout.backpack_right,
            ([271, 410], [22, 46]),
        ),
    ]);
    for (k, [x, y]) in (0_u16..).zip(SALE_AT) {
        items.push(picture(
            SALE_FRAMES + k,
            &layout.sale_frame,
            [x - 2, y - 2],
            [48, 48],
        ));
    }
    items.extend(closing(layout));
    message(items, (place, player))
}

/// The status line's picture and text, and OK: every screen's last items.
fn closing(layout: &MarketLayout) -> [Item; 3] {
    let small = (layout.font.as_str(), 1, 1);
    [
        picture(STATUS_BAR, &layout.status, [8, 568], [585, 18]),
        label(layout, STATUS, ([8, 568], [585, 18]), small),
        Item::Button(Button {
            id: OK,
            def: layout.ok.clone(),
            at: [515, 520],
            size: [64, 32],
            frames: Frames::default(),
            hint: None,
            caption: None,
        }),
    ]
}

/// The window of `items` at `place`, its background in the colours of `player`, the status line
/// empty.
fn message(items: Vec<Item>, (place, player): ([i32; 2], u8)) -> MessageBox {
    let mut shown = Shown::default();
    shown.players.insert(BACKGROUND, player);
    shown.texts.insert(STATUS, String::new());
    MessageBox {
        dialog: Dialog {
            place,
            shadow: Some(SIZE),
            items,
        },
        shown,
    }
}

/// The window's `screen` at `place` laid out as the executable builds it (`market_resources_create`
/// 0x5DF5F0, `market_transfer_create` 0x5E16C0, `market_buy_artifact_create` 0x5E3730,
/// `market_sell_artifact_create` 0x5E5730 (screen 3's own layout), `market_sell_creatures_create`
/// 0x5E7C80: the items in their order, the bar an area in its place (screens 2 and 3 have none, nor
/// Max); screen 4's counts at the rows its redraw sets),
/// its background in the colours of `player` (the viewing player's), nothing picked: the items'
/// states as the redraw leaves them for [`Open`].
#[must_use]
pub fn layout(
    layout: &MarketLayout,
    screen: Screen,
    (place, player): ([i32; 2], u8),
) -> MessageBox {
    if screen == Screen::SellArtifact {
        return sale_layout(layout, (place, player));
    }
    let small = (layout.font.as_str(), 1, 1);
    let resource = |id: u16, at: [i32; 2]| def(id, &layout.resources, (at, [32, 32]), 0);
    let buttons = screen.buttons();
    let (background, header) = match screen {
        Screen::Resources => (&layout.resources_background, [317, 139]),
        Screen::Transfer => (&layout.transfer_background, [317, 48]),
        Screen::Buy | Screen::SellArtifact => (&layout.artifacts_background, [317, 139]),
        Screen::Sell => (&layout.creatures_background, [317, 139]),
    };
    let (trader, left) = match screen {
        Screen::Resources => ([319, 47], [28, 140]),
        Screen::Transfer => ([33, 47], [28, 140]),
        Screen::Buy | Screen::SellArtifact => ([319, 50], [28, 140]),
        Screen::Sell => ([319, 47], [28, 93]),
    };
    let mut items = alloc::vec![
        picture(BACKGROUND, background, [0, 0], SIZE),
        label(
            layout,
            TITLE,
            ([0, 15], [SIZE[0], 30]),
            (&layout.title_font, 7, 1)
        ),
        label(layout, TRADER, (trader, [250, 77]), (&layout.font, 1, 5)),
    ];
    match screen {
        Screen::Resources => items.extend([
            resource(GIVEN, [141, 457]),
            resource(WANTED, [429, 457]),
            label(layout, GIVEN_AMOUNT, ([124, 497], [66, 20]), small),
            label(layout, WANTED_AMOUNT, ([411, 497], [66, 20]), small),
        ]),
        Screen::Transfer => items.extend([
            resource(GIVEN, [141, 457]),
            def(RECIPIENT, &layout.flags, ([416, 451], [58, 64]), 0),
            label(layout, GIVEN_AMOUNT, ([124, 497], [66, 20]), small),
            label(layout, WANTED_AMOUNT, ([411, 517], [66, 20]), small),
        ]),
        Screen::Buy | Screen::SellArtifact => items.extend([
            resource(GIVEN, [141, 457]),
            def(ARTIFACT, &layout.artifacts, ([424, 448], [44, 44]), 0),
            label(layout, GIVEN_AMOUNT, ([124, 497], [66, 20]), small),
            label(layout, WANTED_AMOUNT, ([411, 497], [66, 20]), small),
        ]),
        Screen::Sell => items.extend([
            resource(WANTED, [429, 457]),
            def(PORTRAIT, &layout.portraits, ([128, 450], [58, 64]), 0),
            label(layout, GIVEN_AMOUNT, ([124, 518], [66, 20]), small),
            label(layout, WANTED_AMOUNT, ([411, 497], [66, 20]), small),
        ]),
    }
    // Screen 2's Trade stands where the others' Max does not (0x5E3B57).
    let trade = if screen == Screen::Buy {
        [268, 520]
    } else {
        [306, 520]
    };
    items.extend([
        label(layout, LEFT_HEADER, (left, [257, 20]), small),
        label(layout, RIGHT_HEADER, (header, [257, 20]), small),
        button(TRADE, &layout.trade, trade),
    ]);
    for &(to, at) in buttons {
        items.push(screen_button(layout, to, at));
    }
    if screen != Screen::Buy {
        items.push(button(MAX, &layout.max, [228, 520]));
    }
    match screen {
        Screen::Resources | Screen::Transfer | Screen::Buy | Screen::SellArtifact => {
            panel(layout, &mut items, (PICTURES, COUNTS, GIVE), false);
        }
        Screen::Sell => slot_counts(layout, &mut items),
    }
    match screen {
        Screen::Resources => panel(layout, &mut items, (OFFERED, RATES, TAKE), true),
        Screen::Transfer => {
            for (k, at) in (0_u16..).zip(FLAG_AT) {
                items.push(def(FLAGS + k, &layout.flags, (at, [58, 64]), u32::from(k)));
            }
            for (k, [x, y]) in (0_u16..).zip(FLAG_AT) {
                items.push(label(layout, RATES + k, ([x - 5, y + 67], [66, 20]), small));
            }
            for (k, [x, y]) in (0_u16..).zip(FLAG_AT) {
                let frame = &layout.recipient_frame;
                items.push(picture(RECIPIENTS + k, frame, [x - 7, y - 3], [72, 91]));
            }
        }
        Screen::Buy | Screen::SellArtifact => stock(layout, &mut items),
        Screen::Sell => {
            panel(layout, &mut items, (OFFERED, RATES, TAKE), true);
            slots(layout, &mut items);
        }
    }
    let bar = &layout.bar;
    if screen != Screen::Buy {
        items.push(Item::Area(Area {
            id: BAR,
            at: bar.at,
            size: bar.size,
            hint: None,
        }));
    }
    items.extend(closing(layout));
    message(items, (place, player))
}

/// What an input did to the open window, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed: draw it again.
    Changed,
    /// Trade clicked on screen 0 with an amount: so many lots of the pair. The host has them
    /// traded, then gives the treasury ([`Open::traded`]).
    Trade {
        /// The resource given.
        give: usize,
        /// The resource wanted.
        take: usize,
        /// The lots.
        lots: u32,
    },
    /// Trade clicked on screen 1 with an amount: so much of the resource to the recipient. The host
    /// has it moved, then gives the treasury ([`Open::traded`]).
    Transfer {
        /// The resource.
        resource: usize,
        /// The amount.
        amount: u32,
        /// The recipient's place in [`Market::recipients`].
        to: usize,
    },
    /// Trade clicked on screen 4 with an amount: so many lots of the slot's stack for the
    /// resource. The host has them sold, then gives the army ([`Open::army`]) and the treasury
    /// ([`Open::traded`]).
    Sell {
        /// The army's slot.
        slot: usize,
        /// The resource wanted.
        take: usize,
        /// The lots.
        lots: u32,
    },
    /// Trade clicked on screen 2 with the price held (`market_buy_artifact_proc` 0x5EDA99): the
    /// stock's entry bought in the resource, one artifact. The host has it bought, then gives the
    /// stock ([`Open::stock`]) and the treasury ([`Open::traded`]).
    Buy {
        /// The stock's entry.
        entry: usize,
        /// The resource paid in.
        pay: usize,
    },
    /// Trade clicked on screen 3 with a pair (`market_sell_artifact_proc` 0x5EE086): the hero's
    /// artifact at the place sold for the resource. The host has it sold, then gives the hero's
    /// artifacts ([`Open::artifacts`]) and the treasury ([`Open::traded`]).
    SellArtifact {
        /// The place sold (in the original's profile the one the executable removes).
        place: Place,
        /// The resource wanted.
        take: usize,
    },
    /// A war machine or the book pressed on screen 3 (0x5EE555): GENRLTXT 22
    /// ([`Texts::untradable`]) in an OK box over the window, the host's; nothing picked.
    Untradable,
    /// OK clicked: the window closed.
    Leave,
}

/// The window open (`market_window_run`'s loop): the screen's dialog, the host's facts, the picks,
/// the bar and its amount, the trade's flag, its buttons' input, the item the mouse last entered
/// and its buttons' press samples not taken yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The screen's dialog as it shows.
    pub window: MessageBox,
    layout: MarketLayout,
    market: Market,
    texts: Texts,
    player: u8,
    screen: Screen,
    /// The given resource, or screen 4's slot (`market_given` 0x6AAA90).
    given: Option<usize>,
    /// The wanted resource, the recipient's place, or screen 2's entry (`market_wanted`
    /// 0x6AAACC).
    wanted: Option<usize>,
    /// The pair's lot (`market_rate` 0x6AAAC0 with `market_per_unit` 0x6AAA80).
    lot: Lot,
    /// The bar's amount (`market_amount` 0x6AAAB0).
    amount: u32,
    /// The bar's most (`market_most` 0x6AAA94).
    most: u32,
    /// A trade was made on this screen (`market_traded` 0x6AAAAC).
    traded: bool,
    /// Screen 3's backpack scroll (`market_backpack_offset` 0x6AAA70), 0 at each screen's opening.
    offset: usize,
    bar: Scrollbar,
    input: Input,
    /// The item last entered (the dialog's +0x64, +0x88: none before the first move, an item's id
    /// or none off every item after it).
    hovered: Option<Option<u16>>,
    /// The items that take no mouse (their bit 2 cleared).
    deaf: BTreeSet<u16>,
    samples: Samples,
    /// Read-only ([`Self::wait`]).
    waits: bool,
}

impl Open {
    /// The window open on `screen` of `market` with `texts`, laid out with `layout` at `place` in
    /// the colours of `player`: nothing picked.
    #[must_use]
    pub fn new(
        layout: &MarketLayout,
        (market, texts): (&Market, &Texts),
        screen: Screen,
        (place, player): ([i32; 2], u8),
    ) -> Self {
        let mut open = Self {
            window: self::layout(layout, screen, (place, player)),
            layout: layout.clone(),
            market: market.clone(),
            texts: texts.clone(),
            player,
            screen,
            given: None,
            wanted: None,
            lot: Lot::ONE,
            amount: 0,
            most: 0,
            traded: false,
            offset: 0,
            bar: Self::new_bar(layout, market.bugs),
            input: Input::default(),
            hovered: None,
            deaf: BTreeSet::new(),
            samples: Samples::default(),
            waits: false,
        };
        open.refresh();
        open
    }

    /// Read-only from now on: Trade disabled on every screen, whatever is picked; the picks, Max,
    /// the bar and the screens' buttons as ever (a town's window on another player's turn, E24 M7
    /// T6e3: the trades are the current player's).
    pub fn wait(&mut self) {
        self.waits = true;
        self.refresh();
    }

    /// A screen's new bar: eleven ticks (0x5E0E6C, 0x5E2EC8).
    fn new_bar(layout: &MarketLayout, bugs: Bugs) -> Scrollbar {
        let mut bar = Scrollbar::new(layout.bar.clone(), bugs);
        bar.reset(11);
        bar
    }

    /// The screen shown.
    #[must_use]
    pub const fn screen(&self) -> Screen {
        self.screen
    }

    /// The given resource (screens 0 and 1) or slot (screen 4) picked, if any.
    #[must_use]
    pub const fn given(&self) -> Option<usize> {
        self.given
    }

    /// The wanted resource (screens 0 and 4), the recipient's place (screen 1) or the stock's
    /// entry (screen 2) picked, if any.
    #[must_use]
    pub const fn wanted(&self) -> Option<usize> {
        self.wanted
    }

    /// The bar's amount.
    #[must_use]
    pub const fn amount(&self) -> u32 {
        self.amount
    }

    /// The bar's most: the given resource held over the lot's given count (screen 0), the
    /// resource held (screen 1), the stack's count, less one when the army has one stack, over
    /// the lot's creatures (screen 4, `market_creature_rate` 0x5ECE80); on screen 2 (no bar) the
    /// resource held over the price (`market_most`, 0 without a price).
    #[must_use]
    pub const fn most(&self) -> u32 {
        self.most
    }

    /// The bar.
    #[must_use]
    pub const fn bar(&self) -> &Scrollbar {
        &self.bar
    }

    /// The host's facts as the window shows them.
    #[must_use]
    pub const fn market(&self) -> &Market {
        &self.market
    }

    /// The host's texts.
    #[must_use]
    pub const fn texts(&self) -> &Texts {
        &self.texts
    }

    /// The status line's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.window
            .shown
            .texts
            .get(&STATUS)
            .map_or("", String::as_str)
    }

    /// Whether the mouse holds a button or the bar down.
    #[must_use]
    pub const fn holds_mouse(&self) -> bool {
        self.input.holds_button() || self.bar.held()
    }

    /// The press samples its buttons started since they were last taken ([`crate::press`]: Trade's,
    /// Max's, the screen buttons', OK's as each goes down; none for a disabled one), taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.samples.take()
    }

    /// Both picked and, on screen 0, different.
    const fn pair(&self) -> Option<(usize, usize)> {
        match (self.given, self.wanted) {
            (Some(g), Some(w)) if !matches!(self.screen, Screen::Resources) || g != w => {
                Some((g, w))
            }
            _ => None,
        }
    }

    /// Item `id`'s state as `f` changes it.
    fn set(&mut self, id: u16, f: impl FnOnce(&mut State)) {
        let mut state = self.window.shown.state(id);
        f(&mut state);
        self.window.shown.states.insert(id, state);
    }

    /// Item `id` shown and taking the mouse (0x200/5 with 6) or hidden and taking none (0x200/6
    /// with 6), enabled either way when `enable` (0x1000 cleared).
    fn show(&mut self, id: u16, on: bool, enable: bool) {
        self.set(id, |s| {
            s.hidden = !on;
            if enable {
                s.disabled = false;
            }
        });
        if on {
            self.deaf.remove(&id);
        } else {
            self.deaf.insert(id);
        }
    }

    /// Item `id` disabled (0x200/5 with 0x1000), still shown.
    fn disable(&mut self, id: u16) {
        self.set(id, |s| s.disabled = true);
    }

    /// The text of item `id`.
    fn text(&mut self, id: u16, text: String) {
        self.window.shown.texts.insert(id, text);
    }

    /// The window as its screen's redraw leaves it (`market_resources_redraw` 0x5EA6E0,
    /// `market_transfer_redraw` 0x5EAF50, `market_buy_artifact_redraw` 0x5EB6A0,
    /// `market_sell_creatures_redraw` 0x5EC550; screen 3's own, [`Self::sale_refresh`]).
    fn refresh(&mut self) {
        if self.screen == Screen::SellArtifact {
            self.sale_refresh();
        } else {
            self.trade_refresh();
        }
        if self.waits {
            self.disable(TRADE);
        }
    }

    /// Screens 0, 1, 2 and 4 as their redraws leave them ([`Self::refresh`]).
    fn trade_refresh(&mut self) {
        let pair = self.pair();
        let t = &self.texts;
        let trader = match (self.screen, pair) {
            (Screen::Resources | Screen::SellArtifact, Some(p)) => {
                t.offers.get(&p).cloned().unwrap_or_default()
            }
            (Screen::Transfer, Some((g, k))) => (self.market.recipients.get(k))
                .and_then(|c| t.gifts.get(&(g, *c)))
                .cloned()
                .unwrap_or_default(),
            (Screen::Sell, Some(p)) => t.sales.get(&p).cloned().unwrap_or_default(),
            (Screen::Buy, Some((g, w))) => t.purchases.get(&(w, g)).cloned().unwrap_or_default(),
            (Screen::Resources | Screen::Buy | Screen::SellArtifact | Screen::Sell, None)
                if self.traded =>
            {
                t.bargain.clone()
            }
            (Screen::Resources | Screen::Buy | Screen::SellArtifact | Screen::Sell, None) => {
                t.welcome.clone()
            }
            (Screen::Transfer, None) if self.traded => t.more.clone(),
            (Screen::Transfer, None) => t.give_away.clone(),
        };
        let header = match self.screen {
            Screen::Resources | Screen::Buy | Screen::SellArtifact | Screen::Sell => {
                t.available.clone()
            }
            Screen::Transfer => t.players.clone(),
        };
        // Screen 4's title is the guild's whatever the kind (0x5EC69D), its left header the
        // hero's creatures (0x5EC6EF); screen 2's the kind's own (0x5EB7A5).
        let (title, left) = match self.screen {
            Screen::Sell => (t.guild.clone(), t.creatures.clone()),
            Screen::Buy => (t.stock_title.clone(), t.kingdom.clone()),
            Screen::Resources | Screen::Transfer | Screen::SellArtifact => {
                (self.market.title.clone(), t.kingdom.clone())
            }
        };
        self.text(TRADER, trader);
        self.text(TITLE, title);
        self.text(LEFT_HEADER, left);
        self.text(RIGHT_HEADER, header);
        let (first, second) = match self.screen {
            Screen::Resources | Screen::SellArtifact => (GIVEN, WANTED),
            Screen::Transfer => (GIVEN, RECIPIENT),
            Screen::Buy => (GIVEN, ARTIFACT),
            Screen::Sell => (PORTRAIT, WANTED),
        };
        let buys = self.screen == Screen::Buy;
        if let Some((g, w)) = pair {
            // Screen 2's Trade is enabled with the price held alone (0x5EB8A5), no Max nor bar.
            if !buys {
                for id in [TRADE, MAX] {
                    self.show(id, true, true);
                }
                self.set(BAR, |s| s.disabled = false);
            } else if self.amount > 0 {
                self.show(TRADE, true, true);
            } else {
                self.disable(TRADE);
            }
            for id in [first, GIVEN_AMOUNT, second, WANTED_AMOUNT] {
                self.show(id, true, true);
            }
            let picture = match self.screen {
                // The slot's creature + 2 (0x5EC9B0).
                Screen::Sell => (self.market.army.get(g).copied().flatten())
                    .map_or(0, |s| u32::from(s.creature).saturating_add(2)),
                Screen::Resources | Screen::Transfer | Screen::Buy | Screen::SellArtifact => {
                    u32::try_from(g).unwrap_or(0)
                }
            };
            self.window.shown.frames.insert(first, picture);
            let given = self.amount.saturating_mul(self.lot.give);
            self.text(GIVEN_AMOUNT, format!("{given}"));
            match self.screen {
                Screen::Resources | Screen::Sell | Screen::SellArtifact => {
                    self.window
                        .shown
                        .frames
                        .insert(WANTED, u32::try_from(w).unwrap_or(0));
                    let wanted = self.amount.saturating_mul(self.lot.take);
                    self.text(WANTED_AMOUNT, format!("{wanted}"));
                }
                Screen::Buy => {
                    let artifact = self.market.stock.get(w).copied().flatten();
                    let frame = artifact.map_or(0, u32::from);
                    self.window.shown.frames.insert(ARTIFACT, frame);
                    let bought = self.amount;
                    self.text(WANTED_AMOUNT, format!("{bought}"));
                }
                Screen::Transfer => {
                    let colour = self.market.recipients.get(w).copied().unwrap_or(0);
                    self.window
                        .shown
                        .frames
                        .insert(RECIPIENT, u32::from(colour));
                    let name = self.texts.colours.get(&colour).cloned().unwrap_or_default();
                    self.text(WANTED_AMOUNT, name);
                }
            }
        } else {
            self.disable(TRADE);
            if !buys {
                self.disable(MAX);
            }
            for id in [first, GIVEN_AMOUNT, second, WANTED_AMOUNT] {
                self.show(id, false, true);
            }
            if !buys {
                self.bar.set_value(0);
                self.set(BAR, |s| s.disabled = true);
            }
        }
        self.screen_buttons();
        match self.screen {
            Screen::Resources | Screen::Transfer | Screen::Buy | Screen::SellArtifact => {
                self.kingdom();
            }
            Screen::Sell => self.army_panel(),
        }
        match self.screen {
            Screen::Resources | Screen::SellArtifact => self.rates(),
            Screen::Transfer => self.rows(),
            Screen::Buy => self.stock_panel(),
            Screen::Sell => self.sale_rates(),
        }
    }

    /// The screen's buttons to the others: those its redraw tests (the kind's) shown by the
    /// host's screens, the others as created unless the host's window has no screen there
    /// (screen 3's never tested, 0x5EBE80).
    fn screen_buttons(&mut self) {
        for &(to, _) in self.screen.buttons() {
            let tested = !matches!(
                (self.screen, to),
                (Screen::Resources, 1)
                    | (Screen::Transfer, 0)
                    | (Screen::Sell, 0 | 1)
                    | (Screen::SellArtifact, _)
            );
            let reachable = self.market.buttons.contains(&(self.screen, to));
            if tested || !reachable {
                self.show(TO_SCREEN + to, reachable, true);
            }
        }
    }

    /// Screen 3's place `p`'s backpack index shown (`market_sell_artifact_slot` 0x5EA5D0): with
    /// fewer than six the backpack's p − 18, else (offset + p − 18) mod the count; none past the
    /// backpack or for a worn position.
    fn shown_index(&self, p: usize) -> Option<usize> {
        let n = self.market.backpack.len();
        let k = p.saturating_sub(WORN);
        let i = if n < SCROLLS {
            k
        } else {
            (self.offset + k) % n
        };
        (i < n).then_some(i)
    }

    /// The place screen 3's position `p` names, with an artifact (what its hint, its offer's
    /// artifact, its right press and Trade take): a worn position itself; a backpack's in the
    /// client's profile the one shown, in the original's (0x5EBEED, 0x5EE013, 0x5EE0D8, 0x5EE7A3)
    /// (offset + p − 18) mod the count whatever the count.
    #[must_use]
    pub fn place(&self, p: usize) -> Option<Place> {
        let place = if p < WORN {
            Place::Worn(p)
        } else if self.market.bugs == Bugs::Original {
            let n = self.market.backpack.len();
            let k = p.saturating_sub(WORN);
            Place::Backpack((self.offset + k).checked_rem(n)?)
        } else {
            Place::Backpack(self.shown_index(p)?)
        };
        self.artifact(place).map(|_| place)
    }

    /// The place whose price screen 3's position `p` shows (its labels, the pair's price): the
    /// place shown in the client's profile; in the original's a backpack's p − 18 without the
    /// offset (0x5EE4C0, 0x5ECDE7, 0x5EC3F5: T-20).
    fn priced(&self, p: usize) -> Option<Place> {
        match p.checked_sub(WORN) {
            Some(k) if self.market.bugs == Bugs::Original => Some(Place::Backpack(k)),
            _ => self.place(p),
        }
    }

    /// The artifact at `place` of screen 3's hero, if any.
    #[must_use]
    pub fn artifact(&self, place: Place) -> Option<u16> {
        match place {
            Place::Worn(p) => self.market.worn.get(p).copied().flatten(),
            Place::Backpack(i) => self.market.backpack.get(i).copied(),
        }
    }

    /// Screen 3's price of position `p` in resource `r` (its label, the pair's rate).
    fn sale_price(&self, p: usize, r: usize) -> Option<u32> {
        let artifact = self.priced(p).and_then(|place| self.artifact(place))?;
        self.market.sale_prices.get(&(artifact, r)).copied()
    }

    /// Screen 3 as its redraw leaves it (`market_sell_artifact_redraw` 0x5EBE80): the trader's
    /// offer (GENRLTXT 269) or words, the title, the headers; with a pair Trade enabled, the
    /// artifact offered, "1", the resource and the price shown; without one Trade disabled and
    /// they hidden; the arrows disabled below six (never enabled again: the backpack only
    /// shrinks); the right panel (each resource, its label the given place's price, its frame
    /// around the wanted); the 23 places (`market_sell_artifact_slot` 0x5EA5D0).
    fn sale_refresh(&mut self) {
        let pair = self.pair();
        let offered = pair
            .and_then(|(p, _)| self.place(p))
            .and_then(|q| self.artifact(q));
        let t = &self.texts;
        let trader = match (pair, offered) {
            (Some((p, r)), Some(a)) => {
                let price = self.sale_price(p, r).unwrap_or(0);
                t.sale_offers
                    .get(&(a, r, price))
                    .cloned()
                    .unwrap_or_default()
            }
            _ if self.traded => t.bargain.clone(),
            _ => t.welcome.clone(),
        };
        let texts = [
            (TRADER, trader),
            (TITLE, t.merchants.clone()),
            (LEFT_HEADER, t.hero_artifacts.clone()),
            (RIGHT_HEADER, t.available.clone()),
        ];
        for (id, text) in texts {
            self.text(id, text);
        }
        if let Some((_, w)) = pair {
            self.show(TRADE, true, true);
            for id in [GIVEN_AMOUNT, WANTED, WANTED_AMOUNT, SOLD] {
                self.show(id, true, true);
            }
            let frame = offered.map_or(0, u32::from);
            self.window.shown.frames.insert(SOLD, frame);
            self.text(GIVEN_AMOUNT, format!("{}", self.amount));
            let wanted = u32::try_from(w).unwrap_or(0);
            self.window.shown.frames.insert(WANTED, wanted);
            let price = self.amount.saturating_mul(self.lot.take);
            self.text(WANTED_AMOUNT, format!("{price}"));
        } else {
            self.disable(TRADE);
            for id in [GIVEN_AMOUNT, WANTED, WANTED_AMOUNT, SOLD] {
                self.show(id, false, true);
            }
        }
        self.screen_buttons();
        if self.market.backpack.len() < SCROLLS {
            self.disable(BACKPACK_LEFT);
            self.disable(BACKPACK_RIGHT);
        }
        for r in 0..RESOURCES {
            let k = u16::try_from(r).unwrap_or(0);
            for id in [OFFERED + k, TAKE + k, RATES + k] {
                self.show(id, true, false);
            }
            let price = self.given.and_then(|p| self.sale_price(p, r));
            self.text(RATES + k, price.map(|v| format!("{v}")).unwrap_or_default());
            let off = self.wanted != Some(r);
            self.set(TAKE + k, |s| s.hidden = off);
        }
        for p in 0..SALE_PLACES {
            let k = u16::try_from(p).unwrap_or(0);
            let shown = if p < WORN {
                self.market.worn[p]
            } else {
                self.shown_index(p)
                    .and_then(|i| self.artifact(Place::Backpack(i)))
            };
            self.show(SALE_PICTURES + k, shown.is_some(), false);
            if let Some(artifact) = shown {
                self.deaf.remove(&(SALE_FRAMES + k));
                let frame = u32::from(artifact);
                self.window.shown.frames.insert(SALE_PICTURES + k, frame);
            } else {
                self.deaf.insert(SALE_FRAMES + k);
            }
            let off = self.given != Some(p);
            self.set(SALE_FRAMES + k, |s| s.hidden = off);
        }
    }

    /// Screen 2's right panel (0x5EBC79 to 0x5EBE2B): each entry with an artifact its picture
    /// (the artifact's number) and label shown, its frame taking the mouse, the label "1/%d" of
    /// its price in the given resource (0 without a price: the original's zero branch) or empty
    /// without one; a sold entry's picture and label hidden and its frame taking no mouse; the
    /// frame drawn around the wanted entry alone.
    fn stock_panel(&mut self) {
        for entry in 0..ROWS {
            let k = u16::try_from(entry).unwrap_or(0);
            match self.market.stock[entry] {
                Some(artifact) => {
                    for id in [ARTIFACTS + k, RATES + k] {
                        self.show(id, true, false);
                    }
                    self.deaf.remove(&(TAKE + k));
                    let label = self.given.map_or_else(String::new, |g| {
                        let price = self.market.prices.get(&(entry, g)).copied();
                        format!("1/{}", price.unwrap_or(0))
                    });
                    self.text(RATES + k, label);
                    let frame = u32::from(artifact);
                    self.window.shown.frames.insert(ARTIFACTS + k, frame);
                }
                None => {
                    for id in [ARTIFACTS + k, RATES + k] {
                        self.show(id, false, false);
                    }
                    self.deaf.insert(TAKE + k);
                }
            }
            let off = self.wanted != Some(entry);
            self.set(TAKE + k, |s| s.hidden = off);
        }
    }

    /// Screens 0's and 1's left panel: the treasury's resources shown, their counts, the frame
    /// around the given one.
    fn kingdom(&mut self) {
        for r in 0..RESOURCES {
            let k = u16::try_from(r).unwrap_or(0);
            for id in [PICTURES + k, GIVE + k, COUNTS + k] {
                self.show(id, true, false);
            }
            let count = self.market.treasury[r];
            self.text(COUNTS + k, format!("{count}"));
            let off = self.given != Some(r);
            self.set(GIVE + k, |s| s.hidden = off);
        }
    }

    /// Screen 4's left panel (0x5ECA91 to 0x5ECBBF): each slot's frame hidden and taking no
    /// mouse, then an empty slot's portrait and count hidden too; a stack's frame taking the
    /// mouse, its portrait (the creature + 2) and count shown; the frame drawn around the given
    /// slot alone.
    fn army_panel(&mut self) {
        for slot in 0..ARMY_SLOTS {
            let k = u16::try_from(slot).unwrap_or(0);
            self.show(SLOTS + k, false, false);
            match self.market.army[slot] {
                Some(stack) if stack.count > 0 => {
                    self.deaf.remove(&(SLOTS + k));
                    for id in [SLOT_PORTRAITS + k, COUNTS + k] {
                        self.show(id, true, false);
                    }
                    let frame = u32::from(stack.creature).saturating_add(2);
                    self.window.shown.frames.insert(SLOT_PORTRAITS + k, frame);
                    self.text(COUNTS + k, format!("{}", stack.count));
                }
                _ => {
                    for id in [SLOT_PORTRAITS + k, COUNTS + k] {
                        self.show(id, false, false);
                    }
                }
            }
            let off = self.given != Some(slot);
            self.set(SLOTS + k, |s| s.hidden = off);
        }
    }

    /// Screen 4's right panel (0x5ECBC9 to 0x5ECCB7): every resource shown, its rate the given
    /// slot's lot (none without one; no "n/a"), its frame around the wanted.
    fn sale_rates(&mut self) {
        for r in 0..RESOURCES {
            let k = u16::try_from(r).unwrap_or(0);
            for id in [OFFERED + k, TAKE + k, RATES + k] {
                self.show(id, true, false);
            }
            let rate = (self.given)
                .and_then(|g| self.market.sales.get(&(g, r)))
                .map(|l| l.label())
                .unwrap_or_default();
            self.text(RATES + k, rate);
            let off = self.wanted != Some(r);
            self.set(TAKE + k, |s| s.hidden = off);
        }
    }

    /// Screen 0's right panel (0x5EAD90 to 0x5EAEE9): every resource shown, its rate against the
    /// given one, its frame around the wanted.
    fn rates(&mut self) {
        for r in 0..RESOURCES {
            let k = u16::try_from(r).unwrap_or(0);
            for id in [OFFERED + k, TAKE + k, RATES + k] {
                self.show(id, true, false);
            }
            let rate = match self.given {
                None => String::new(),
                Some(g) if g == r => self.texts.none.clone(),
                Some(g) => self
                    .market
                    .lots
                    .get(&(g, r))
                    .map(|l| l.label())
                    .unwrap_or_default(),
            };
            self.text(RATES + k, rate);
            let off = self.wanted != Some(r);
            self.set(TAKE + k, |s| s.hidden = off);
        }
    }

    /// Screen 1's right panel (0x5EB525 to 0x5EB63C): a row per recipient (its flag in its colour,
    /// its name, its frame taking the mouse), the rest hidden and taking none; the frame around
    /// the recipient picked.
    fn rows(&mut self) {
        for k in 0..ROWS {
            let id = u16::try_from(k).unwrap_or(0);
            let colour = self.market.recipients.get(k).copied();
            if let Some(c) = colour {
                let name = self.texts.colours.get(&c).cloned().unwrap_or_default();
                self.text(RATES + id, name);
                self.show(RATES + id, true, false);
                self.window.shown.frames.insert(FLAGS + id, u32::from(c));
                self.show(FLAGS + id, true, false);
                self.deaf.remove(&(RECIPIENTS + id));
            } else {
                self.show(RATES + id, false, false);
                self.show(FLAGS + id, false, false);
                self.deaf.insert(RECIPIENTS + id);
            }
            let off = self.wanted != Some(k);
            self.set(RECIPIENTS + id, |s| s.hidden = off);
        }
    }

    /// The newest item holding `point` (on the screen) that takes the mouse (hidden frames,
    /// disabled buttons and the disabled bar too): its id.
    fn under(&self, point: [i32; 2]) -> Option<u16> {
        let dialog = &self.window.dialog;
        let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
        dialog
            .items
            .iter()
            .rev()
            .find(|item| {
                !self.deaf.contains(&item.id())
                    && item.area().is_some_and(|([left, top], [w, h])| {
                        (left..left.saturating_add(w)).contains(&x)
                            && (top..top.saturating_add(h)).contains(&y)
                    })
            })
            .map(Item::id)
    }

    /// The hint of item `id` on this screen (0x5ED3A0, 0x5ED850, 0x5EDDD0, 0x5EEBD0): the buttons'
    /// (Help.txt), a resource's name, a recipient's, an entry's artifact's name, a slot's
    /// creature's plural; none else.
    fn hint(&self, id: Option<u16>) -> String {
        let Some(id) = id else {
            return String::new();
        };
        let hints = self.texts.hints.get(&self.screen.number());
        let hint = |f: fn(&Hints) -> &String| hints.map(f).cloned().unwrap_or_default();
        match id {
            TRADE => hint(|h| &h.trade),
            MAX => hint(|h| &h.max),
            OK => hint(|h| &h.ok),
            _ if (TO_SCREEN..TO_SCREEN + 5).contains(&id) => hints
                .and_then(|h| h.to.get(&(id - TO_SCREEN)))
                .cloned()
                .unwrap_or_default(),
            _ if self.screen != Screen::Sell && (GIVE..GIVE + 7).contains(&id) => {
                self.name(id - GIVE)
            }
            // A sold entry's frame takes no mouse; its name is none all the same (0x5EDE9A).
            _ if self.screen == Screen::Buy && (TAKE..TAKE + 7).contains(&id) => {
                let entry = usize::from(id - TAKE);
                (self.market.stock.get(entry).copied().flatten())
                    .and_then(|_| self.texts.artifacts.get(&entry))
                    .cloned()
                    .unwrap_or_default()
            }
            _ if self.screen != Screen::Transfer && (TAKE..TAKE + 7).contains(&id) => {
                self.name(id - TAKE)
            }
            _ if self.screen == Screen::Sell && (SLOTS..SLOTS + 7).contains(&id) => {
                let slot = usize::from(id - SLOTS);
                (self.market.army.get(slot).copied().flatten())
                    .and_then(|_| self.texts.plurals.get(&slot))
                    .cloned()
                    .unwrap_or_default()
            }
            // A place's artifact as [`Self::place`] names it (0x5EE776).
            _ if self.sale_frame(id).is_some() => (self.sale_frame(id))
                .and_then(|p| self.place(p))
                .and_then(|place| self.artifact(place))
                .and_then(|a| self.texts.artifact_names.get(&a))
                .cloned()
                .unwrap_or_default(),
            _ if self.screen == Screen::Transfer && (RECIPIENTS..RECIPIENTS + 7).contains(&id) => {
                (self.market.recipients.get(usize::from(id - RECIPIENTS)))
                    .and_then(|c| self.texts.recipient.get(c))
                    .cloned()
                    .unwrap_or_default()
            }
            _ => String::new(),
        }
    }

    /// Resource `r`'s name.
    fn name(&self, r: u16) -> String {
        self.texts
            .names
            .get(usize::from(r))
            .cloned()
            .unwrap_or_default()
    }

    /// The mouse moved to `point` (the procedure's type 4): on entering another item than the last
    /// (or none off every item), its hint into the status line, shown at once; nothing while the
    /// mouse holds a button or the bar. Whether the line was written.
    pub fn hover(&mut self, point: [i32; 2]) -> bool {
        if self.holds_mouse() {
            return false;
        }
        let id = self.under(point);
        if self.hovered == Some(id) {
            return false;
        }
        self.hovered = Some(id);
        let text = self.hint(id);
        self.text(STATUS, text);
        true
    }

    /// The window with only its buttons shown (the shared input's hit tests).
    fn buttons_page(&self) -> Dialog {
        let shown = &self.window.shown;
        Dialog {
            items: (self.window.dialog.items.iter())
                .filter(|i| matches!(i, Item::Button(_)) && !shown.state(i.id()).hidden)
                .cloned()
                .collect(),
            ..self.window.dialog.clone()
        }
    }

    /// `point` from the window's corner.
    const fn inside(&self, point: [i32; 2]) -> [i32; 2] {
        let [x, y] = self.window.dialog.place;
        [point[0] - x, point[1] - y]
    }

    /// The left button pressed at `point`: a frame picks at the press (the procedures'
    /// 0x200/0xC), the bar takes it (enabled), a button goes down (a disabled one nothing).
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if self.holds_mouse() || self.input.held().is_some() {
            return Answer::Nothing;
        }
        let Some(id) = self.under(point) else {
            return Answer::Nothing;
        };
        if let Some(p) = self.sale_frame(id) {
            // 0x5EE47D picks 0 to 12 and the backpack's; 13 to 17 the box (0x5EE555).
            if UNTRADABLE.contains(&p) {
                return Answer::Untradable;
            }
            return self.pick(Some(p), None);
        }
        let (left, right) = match self.screen {
            Screen::Resources | Screen::Buy | Screen::SellArtifact => (GIVE, TAKE),
            Screen::Transfer => (GIVE, RECIPIENTS),
            Screen::Sell => (SLOTS, TAKE),
        };
        if (left..left + 7).contains(&id) {
            return self.pick(Some(usize::from(id - left)), None);
        }
        if (right..right + 7).contains(&id) {
            return self.pick(None, Some(usize::from(id - right)));
        }
        if id == BAR {
            if self.window.shown.state(BAR).disabled {
                return Answer::Nothing;
            }
            let value = self.bar.press(self.inside(point));
            self.scrolled(value);
            return Answer::Changed;
        }
        let page = self.buttons_page();
        let did = self.input.press(&page, &mut self.window.shown, point);
        self.took(&did)
    }

    /// Screen 3's position whose frame item `id` is, none for another item or on another screen.
    fn sale_frame(&self, id: u16) -> Option<usize> {
        let frames = SALE_FRAMES..SALE_FRAMES + 23;
        (self.screen == Screen::SellArtifact && frames.contains(&id))
            .then(|| usize::from(id - SALE_FRAMES))
    }

    /// The slot whose creature dialog a right press at `point` holds (screen 4's 0x200/0xE on a
    /// slot's frame, `market_sell_creatures_proc` 0x5EE8DA: `creature_dialog` 0x4C6C50 held while
    /// the button is): a slot with a stack, its frame taking the mouse; on screen 2 the entry whose
    /// artifact's box it holds (0x200/0xE on an entry's frame, `market_buy_artifact_proc`
    /// 0x5EDA30: `artifact_box` 0x4D9A00 held): an entry with an artifact; on screen 3 the
    /// position whose artifact's box it holds (0x200/0xE on a place's frame, 0x5EDFD2: the
    /// place [`Self::place`] names), a place with an artifact but the book's (0x5EE5D1). None
    /// elsewhere, on another screen, or while the mouse holds a button or the bar.
    #[must_use]
    pub fn right_press(&self, point: [i32; 2]) -> Option<usize> {
        let (frames, count) = match self.screen {
            Screen::Sell => (SLOTS, 7),
            Screen::Buy => (TAKE, 7),
            Screen::SellArtifact => (SALE_FRAMES, 23),
            Screen::Resources | Screen::Transfer => return None,
        };
        if self.holds_mouse() || self.input.held().is_some() {
            return None;
        }
        let id = self.under(point)?;
        (frames..frames + count)
            .contains(&id)
            .then(|| usize::from(id - frames))
            .filter(|&p| self.screen != Screen::SellArtifact || p != BOOK)
    }

    /// The shared input's `did` as the window's answer (changed or nothing), its press sample
    /// kept.
    fn took(&mut self, did: &Did) -> Answer {
        self.samples.did(did);
        changed(did.changed)
    }

    /// A pick (0x5ED161, 0x5ED1F9; 0x5ED70C, 0x5ED72A; 0x5EEA77, 0x5EEAA6): the same again
    /// nothing; else kept, and with both sides picked the pair's lot, the bar's most and its reset
    /// (the amount 0).
    fn pick(&mut self, given: Option<usize>, wanted: Option<usize>) -> Answer {
        if given.is_some() && given == self.given || wanted.is_some() && wanted == self.wanted {
            return Answer::Nothing;
        }
        if given.is_some() {
            self.given = given;
        }
        if wanted.is_some() {
            self.wanted = wanted;
        }
        if let (Some(g), Some(w)) = (self.given, self.wanted) {
            if self.screen == Screen::Buy {
                self.priced_entry(g, w);
                self.refresh();
                return Answer::Changed;
            }
            if self.screen == Screen::SellArtifact {
                self.rated(g, w);
                self.refresh();
                return Answer::Changed;
            }
            self.lot = match self.screen {
                Screen::Resources => self.market.lots.get(&(g, w)).copied().unwrap_or(Lot::ONE),
                Screen::Transfer | Screen::Buy | Screen::SellArtifact => Lot::ONE,
                Screen::Sell => self.market.sales.get(&(g, w)).copied().unwrap_or(Lot::ONE),
            };
            self.most = match self.screen {
                Screen::Resources | Screen::Transfer | Screen::Buy | Screen::SellArtifact => {
                    let held = self.market.treasury.get(g).copied().unwrap_or(0);
                    held / self.lot.give.max(1)
                }
                Screen::Sell => self.sale_most(g, w),
            };
            self.bar.reset(
                i32::try_from(self.most)
                    .unwrap_or(i32::MAX - 1)
                    .saturating_add(1),
            );
            self.amount = 0;
        }
        self.refresh();
        Answer::Changed
    }

    /// Screen 2's pair of resource `r` and entry `entry` (0x5EDBAF to 0x5EDD0D): the lot the
    /// entry's price of `r` for one artifact (`market_rate`, `market_per_unit` 0), the most the
    /// resource held over it, the amount 1 when the treasury holds the price, else 0; without a
    /// price the original's zero branch (0x5EDCF3: the price and the most 0, the amount 1).
    fn priced_entry(&mut self, r: usize, entry: usize) {
        let price = self.market.prices.get(&(entry, r)).copied().unwrap_or(0);
        let held = self.market.treasury.get(r).copied().unwrap_or(0);
        self.lot = Lot {
            give: price,
            take: 1,
        };
        self.most = held.checked_div(price).unwrap_or(0);
        self.amount = u32::from(held >= price);
    }

    /// Screen 3's pair of position `p` and resource `r` (0x5EE455, 0x5EE4A2; the arrows' 0x5EE1F6):
    /// the rate the position's price in `r` ([`Self::sale_price`]: in the original's profile
    /// without the scroll's offset), the amount and the most 1 (one artifact a trade).
    fn rated(&mut self, p: usize, r: usize) {
        self.lot = Lot {
            give: 1,
            take: self.sale_price(p, r).unwrap_or(0),
        };
        self.amount = 1;
        self.most = 1;
    }

    /// An arrow of screen 3's backpack clicked (`market_sell_artifact_proc` 0x5EE151 left,
    /// 0x5EE293 right; disabled below six): the offset one back or on, wrapping; the pair's rate
    /// again (in the original's profile still the unscrolled place's, T-20), the window again.
    fn scroll(&mut self, right: bool) -> Answer {
        let n = self.market.backpack.len().max(1);
        self.offset = if right {
            (self.offset + 1) % n
        } else {
            (self.offset + n - 1) % n
        };
        if let Some((p, r)) = self.pair() {
            self.rated(p, r);
        }
        self.refresh();
        Answer::Changed
    }

    /// Screen 3's backpack scroll (`market_backpack_offset` 0x6AAA70).
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// Screen 4's most of `slot` for resource `r` (`market_creature_rate` 0x5ECE80): the stack's
    /// count, less one when the army has one stack (`army_stack_count`), over the lot's creatures;
    /// none without a lot.
    fn sale_most(&self, slot: usize, r: usize) -> u32 {
        let Some(lot) = self.market.sales.get(&(slot, r)) else {
            return 0;
        };
        let count = (self.market.army.get(slot).copied().flatten()).map_or(0, |s| s.count);
        let stacks = self.market.army.iter().flatten().count();
        let kept = u32::from(stacks == 1);
        count.saturating_sub(kept) / lot.give.max(1)
    }

    /// The bar's reported `value`, if any (the callbacks 0x5E1600, 0x5E3670, 0x5E9C60): the
    /// amount, the window again.
    fn scrolled(&mut self, value: Option<i32>) {
        if let Some(value) = value {
            self.amount = u32::try_from(value).unwrap_or(0);
            self.refresh();
        }
    }

    /// The mouse moved to `point`: the bar it holds follows it, or the button it holds.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        if self.bar.held() {
            let value = self.bar.moved(self.inside(point));
            self.scrolled(value);
            return Answer::Changed;
        }
        let page = self.buttons_page();
        let did = self.input.moved(&page, &mut self.window.shown, point);
        self.took(&did)
    }

    /// The left button released: the bar let go (its arrow's step), or the button held clicks
    /// when the mouse is still over it.
    pub fn release(&mut self) -> Answer {
        if self.bar.held() {
            let value = self.bar.release();
            self.scrolled(value);
            return Answer::Changed;
        }
        let did = self.input.release(&mut self.window.shown);
        self.clicked(did.clicked, did.changed)
    }

    /// The right button released: a button the mouse holds is released as by the left one.
    pub fn right_release(&mut self) -> Answer {
        let did = self.input.right_release(&mut self.window.shown);
        self.clicked(did.clicked, did.changed)
    }

    /// A key down giving `key` (`by` the key whose release clicks): Enter and Escape OK's.
    pub fn key(&mut self, _key: Key, by: &str) -> Answer {
        if self.input.held().is_some() || self.bar.held() {
            return Answer::Nothing;
        }
        let did = self.input.key(&mut self.window.shown, OK, by);
        self.took(&did)
    }

    /// The key Left (`right` false) or Right down (`by` the key whose release clicks): screen 3's
    /// backpack arrow of its hotkey (0x4B, 0x4D at their creation) goes down; nothing on another
    /// screen, for a disabled arrow (a disabled button takes no key, 0x4565E7) or while the mouse
    /// holds a button or a key a button.
    pub fn arrow_key(&mut self, right: bool, by: &str) -> Answer {
        let id = if right { BACKPACK_RIGHT } else { BACKPACK_LEFT };
        if self.screen != Screen::SellArtifact
            || self.window.shown.state(id).disabled
            || self.input.held().is_some()
        {
            return Answer::Nothing;
        }
        let did = self.input.key(&mut self.window.shown, id, by);
        self.took(&did)
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let did = self.input.key_up(&mut self.window.shown, by);
        self.clicked(did.clicked, did.changed)
    }

    /// A button's click: Trade's trade or transfer (with an amount), Max the most, a screen
    /// button its screen, OK the end.
    fn clicked(&mut self, clicked: Option<u16>, changed: bool) -> Answer {
        match clicked {
            Some(OK) => Answer::Leave,
            Some(TRADE) => self.trade().unwrap_or_else(|| self::changed(changed)),
            Some(BACKPACK_LEFT) => self.scroll(false),
            Some(BACKPACK_RIGHT) => self.scroll(true),
            Some(MAX) => {
                self.amount = self.most;
                self.bar
                    .set_value(i32::try_from(self.most).unwrap_or(i32::MAX));
                self.refresh();
                Answer::Changed
            }
            // A screen's button (every other button is above); none a release without a click.
            other => match other.and_then(|id| Screen::of(id.wrapping_sub(TO_SCREEN))) {
                Some(screen) => {
                    self.switch(screen);
                    Answer::Changed
                }
                None => self::changed(changed),
            },
        }
    }

    /// Trade's click (0x5ED048, 0x5ED5B6, 0x5EDA99, 0x5EE944): with an amount and a pair, the
    /// host's trade, transfer, purchase or sale; none else.
    fn trade(&self) -> Option<Answer> {
        let (g, w) = self.pair().filter(|_| self.amount > 0)?;
        Some(match self.screen {
            Screen::SellArtifact => Answer::SellArtifact {
                place: self.place(g)?,
                take: w,
            },
            Screen::Resources => Answer::Trade {
                give: g,
                take: w,
                lots: self.amount,
            },
            Screen::Transfer => Answer::Transfer {
                resource: g,
                amount: self.amount,
                to: w,
            },
            Screen::Sell => Answer::Sell {
                slot: g,
                take: w,
                lots: self.amount,
            },
            Screen::Buy => Answer::Buy { entry: w, pay: g },
        })
    }

    /// The trade, the transfer, the purchase or the sale made: the host's `treasury` after it (a
    /// sale's army given first, [`Self::army`]; a purchase's stock, [`Self::stock`]), both picks
    /// cleared, the bargain shown (0x5ED0E0, 0x5ED688, 0x5EDB25, 0x5EE9FB).
    pub fn traded(&mut self, treasury: [u32; RESOURCES]) {
        self.market.treasury = treasury;
        self.given = None;
        self.wanted = None;
        self.traded = true;
        self.refresh();
    }

    /// The hero's `army` after a sale (screen 4: a slot sold whole empty), kept for the
    /// [`Self::traded`] or [`Self::treasury`] that follows.
    pub fn army(&mut self, army: [Option<Stack>; ARMY_SLOTS]) {
        self.market.army = army;
    }

    /// The `stock` after a purchase (screen 2: the entry bought sold, `market_buy_artifact_proc`
    /// 0x5EDB22), kept for the [`Self::traded`] or [`Self::treasury`] that follows.
    pub fn stock(&mut self, stock: [Option<u16>; ROWS]) {
        self.market.stock = stock;
    }

    /// The hero's `worn` artifacts and `backpack` after a sale (screen 3: the artifact sold gone,
    /// the backpack's later ones moved down; the scroll's offset kept, 0x5EE10B), kept for the
    /// [`Self::traded`] or [`Self::treasury`] that follows.
    pub fn artifacts(&mut self, worn: [Option<u16>; WORN], backpack: Vec<u16>) {
        self.market.worn = worn;
        self.market.backpack = backpack;
    }

    /// The hero's artifacts' `prices` by (artifact, resource), their `offers` and their `names`
    /// after a purchase (screen 2's: the artifact bought sells on screen 3 as every other; E24
    /// M6 T8, R6-2), as [`Self::artifacts`]' kept for what follows.
    pub fn sales(
        &mut self,
        prices: BTreeMap<(u16, usize), u32>,
        offers: BTreeMap<(u16, usize, u32), String>,
        names: BTreeMap<u16, String>,
    ) {
        self.market.sale_prices = prices;
        self.texts.sale_offers = offers;
        self.texts.artifact_names = names;
    }

    /// The host's `treasury` (the view after a refused trade, say), shown.
    pub fn treasury(&mut self, treasury: [u32; RESOURCES]) {
        self.market.treasury = treasury;
        self.refresh();
    }

    /// Another screen (a screen button's click, 0x5ED114): the picks cleared, its dialog in this
    /// one's place, its bar new, no item entered yet.
    fn switch(&mut self, screen: Screen) {
        self.screen = screen;
        let place = self.window.dialog.place;
        self.window = layout(&self.layout, screen, (place, self.player));
        self.given = None;
        self.wanted = None;
        self.traded = false;
        self.amount = 0;
        self.most = 0;
        self.offset = 0;
        self.lot = Lot::ONE;
        self.bar = Self::new_bar(&self.layout, self.market.bugs);
        self.input = Input::default();
        self.hovered = None;
        self.deaf.clear();
        self.refresh();
    }

    /// The window's draw list, its players' colours from `players`: its shadow and items, then
    /// the bar, darkened while disabled (`dialog_item_darken` 0x5FE800; screen 2 has none).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window;
        let mut draws = message.dialog.draws(&message.shown, players);
        if matches!(self.screen, Screen::Buy | Screen::SellArtifact) {
            return draws;
        }
        let place = message.dialog.place;
        draws.extend(self.bar.draws(place));
        if message.shown.state(BAR).disabled {
            let look = self.bar.look();
            draws.push(Draw::Darken {
                rect: [
                    place[0].saturating_add(look.at[0]),
                    place[1].saturating_add(look.at[1]),
                    look.size[0],
                    look.size[1],
                ],
            });
        }
        draws
    }
}

/// Changed or nothing.
const fn changed(changed: bool) -> Answer {
    if changed {
        Answer::Changed
    } else {
        Answer::Nothing
    }
}

#[cfg(test)]
mod tests;
