//! The tavern dialog (`tavern_dialog` 0x5D7EC0, built by `tavern_dialog_create` 0x5D70B0, run by
//! its procedure `tavern_dialog_proc` 0x5D7B30 with `tavern_dialog_hint` 0x5D7920; E24 M6 T6c1b,
//! `docs/epics/E24-design-m6.md` §6.34): the player's two tavern heroes, the week's rumour and the
//! tavern's clip, Recruit, the Thieves' Guild and Cancel. One dialog for both callers of the
//! original's: a map Tavern's visit (`map_tavern_visit` 0x5D7E90, `tavern_from_map` 0x6AAA48 set)
//! and a town's Tavern (`town_tavern_click` 0x5D82B0, cleared: Recruit refused while the town has
//! a visitor). [`layout`] builds its items in the executable's order; [`Open`] is the dialog on the
//! screen, each input answering what its host does next ([`Answer`]); the facts it shows (the
//! offers, the rumour, why Recruit is refused) are its host's.
//!
//! The original's rules:
//! - **The window** 395 × 504 with a shadow at [`PLACE`] (the flags 0x12; both callers'):
//!   `TPTavern.pcx` in the viewing player's colours, `TPTavDes.pcx` under the description,
//!   `TPTavRol.pcx` under the status line, `TPTavSel.pcx` the selection frames under the
//!   portraits; the title (JKTEXT "Tavern") and "Heroes for Hire" in `bigfont.fnt` colour 7, the
//!   rumour (GENRLTXT 217 round the week's rumour, a human's alone), the price (`hero_price`,
//!   `%d`), the description and the status line in `smalfont.fnt` colour 1, all centred; the
//!   offers' large portraits; the price's area (item 15); Recruit (`TPTav01.def`, Enter), the
//!   Thieves' Guild (`TPTav02.def`, T) and Cancel (`iCancel.def`, Escape, closing).
//! - **The offers:** the first present one selected (its frame shown, the other's hidden), its
//!   description GENRLTXT 216 ("%s is a level %d %s\nwith %d artifacts.", the worn ones but the
//!   spell book and the war machines and the carried ones; for one artifact the text's last two
//!   characters made "."). A missing offer's portrait is not given; **the second offer's portrait
//!   is not given either when the first is missing** (0x5D80D0: the message's subtype is still the
//!   price's text, 3, where the first offer's sets the picture's, 0xB), [`Bugs::Original`].
//! - **Recruit** disabled (frame 2) for gold below the price, no offer selected, eight heroes on
//!   the map or, in a town's tavern, a visitor there (0x5D81EE), fixed at the opening; disabled
//!   too for a current player not human (0x5D824A: its vtable +0x24 with 0; E24 M7 T6e2, read: a
//!   town's tavern on another player's turn, design-m8 §8.25), whose hover the original writes
//!   nothing for (0x5D79D9: the status line keeps the last text written); ours an empty line
//!   (MCL-Q313 answered (c) by the user, 2026-12-22). The Thieves' Guild's button is disabled then
//!   too, its hint an empty line (MCL-Q326 answered (a) by the user, 2026-12-22: the engine answers
//!   the guild in the viewer's turn alone; the original opens it with no test of the turn).
//! - **The hover** (the items' own: the newest item holding the point names it,
//!   `dialog_item_message` type 4, the hidden frames and the disabled Recruit too) writes
//!   `tavern_dialog_hint`'s text into the status line **without showing it** (`dialog_redraw` with
//!   0 for the screen, items 13 and 14; leaving every item writes none): the screen shows the line
//!   as the last whole redraw left it
//!   ([`Bugs::Original`]; [`Bugs::Fixed`] shows it at once). The hints: an offer's "Select %s"
//!   (none for a missing one), the Thieves' Guild's, the price's, Cancel's, and Recruit's: its
//!   refusal (gold, then exactly eight heroes, then a town's visitor), else "Recruit %s the %s" of
//!   the offer in the dialog's slot (+0x60: 0 at the opening, the last offer pressed), none when
//!   that one is missing; every other item none.
//! - **An offer pressed** (either button, `tavern_dialog_proc` 0x5D7C4D, at the press): the slot
//!   taken (+0x60); a present one selected (its frame shown, the other's hidden, the description
//!   its own); the right button then holds the hero's view-only screen (`hero_screen_show` with
//!   its held flag, the clip paused while it shows); then the dialog redrawn whole and shown.
//!   Every other right press nothing (no item has a right-click text).
//! - **The clip** (`TAVERN.BIK`, the clip table's 6th entry, at the screen's (272, 104), played on
//!   and circling; [`Clip`]): frame 0 from the opening, frame k ≥ 1 from ⌊1000 (k + 1) / rate⌋
//!   ms after it (one decode at the show before the first tick: `video_play_in_dialog` then
//!   `dialog_show`'s `video_redraw_any`; measured, `open`, `wrap`), the clip's last frame followed
//!   by its first again; paused while a held hero screen shows and, resumed, its next frame at
//!   once and the rest a period apart from there (measured, `popup`; design §6.34).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use serde::Deserialize;

use crate::input::Input;
use crate::message::MessageBox;
use crate::press::Samples;
use crate::ui::{Area, Button, Dialog, Draw, Frames, Item, Label, Picture, Shown, State};

/// The background (`TPTavern.pcx`), in the viewing player's colours.
pub const BACKGROUND: u16 = 0;
/// The title (JKTEXT's "Tavern").
pub const TITLE: u16 = 1;
/// The rumour (GENRLTXT 217 round the week's rumour).
pub const RUMOUR: u16 = 2;
/// "Heroes for Hire".
pub const HEROES: u16 = 3;
/// The price.
pub const PRICE: u16 = 4;
/// Offer `i`'s large portrait is `PORTRAITS + i`.
pub const PORTRAITS: u16 = 5;
/// The selected offer's description (GENRLTXT 216).
pub const DESCRIPTION: u16 = 7;
/// Offer `i`'s selection frame (`TPTavSel.pcx`) is `FRAMES + i`.
pub const FRAMES: u16 = 8;
/// The description's background (`TPTavDes.pcx`).
pub const DESCRIPTION_BACK: u16 = 10;
/// The Thieves' Guild (`TPTav02.def`, T).
pub const THIEVES: u16 = 11;
/// Recruit (`TPTav01.def`, Enter).
pub const RECRUIT: u16 = 12;
/// The status line's background (`TPTavRol.pcx`).
pub const STATUS_BACK: u16 = 13;
/// The status line.
pub const STATUS: u16 = 14;
/// The price's area (`dialog_area_create`: the gold's picture in the background).
pub const GOLD: u16 = 15;
/// Cancel (`iCancel.def`, Escape).
pub const CANCEL: u16 = 0x7800;

/// The place (`tavern_dialog` 0x5D7F00: the constructor's (202, 48), both callers').
pub const PLACE: [i32; 2] = [202, 48];
/// Its size (0x5D70D8); it casts a shadow (the flags 0x12).
pub const SIZE: [i32; 2] = [395, 504];
/// The clip's place from the dialog's corner (the screen's (272, 104), 0x5D7E32).
pub const CLIP_AT: [i32; 2] = [70, 56];
/// The original's scan codes of the buttons' hotkeys: Recruit's Enter, the guild's T, Cancel's
/// Escape (0x5D7614, 0x5D766B, 0x5D76BF).
pub const HOTKEYS: [(u16, u16); 3] = [(RECRUIT, 0x1C), (THIEVES, 0x14), (CANCEL, 0x01)];

/// The dialog's assets and fonts (the layout's `[tavern]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TavernLayout {
    /// The background (`TPTavern.pcx`).
    pub background: String,
    /// The description's background (`TPTavDes.pcx`).
    pub description: String,
    /// The status line's background (`TPTavRol.pcx`).
    pub status: String,
    /// The selection frame (`TPTavSel.pcx`).
    pub frame: String,
    /// The title's and "Heroes for Hire"'s font (`bigfont.fnt`).
    pub title_font: String,
    /// The other texts' font (`smalfont.fnt`).
    pub font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// Recruit (`TPTav01.def`).
    pub recruit: String,
    /// The Thieves' Guild (`TPTav02.def`).
    pub thieves: String,
    /// Cancel (`iCancel.def`).
    pub cancel: String,
    /// The clip (`Tavern.bik`, the clip table's 6th entry with the lookup's extension).
    pub clip: String,
}

/// An offer as the dialog shows it: its portrait and the host's texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// Its large portrait (the hero table's +0x34).
    pub portrait: String,
    /// Its description (GENRLTXT 216).
    pub description: String,
    /// Its portrait's hint ("Select %s").
    pub select: String,
    /// Recruit's hint for it ("Recruit %s the %s").
    pub recruit: String,
}

/// Why Recruit is refused, in the hint's order (`tavern_dialog_hint` 0x5D79F2 to 0x5D7A58).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The player's gold below the price (TvrnInfo's first record).
    Poor,
    /// Eight heroes on the map (the second, with 8; the button refuses from eight, the hint says
    /// it at exactly eight).
    Full,
    /// A town's tavern with a visitor in the town (the third).
    Visitor,
}

/// What the dialog shows: the offers by slot, the rumour's text (none: a computer's, no rumour),
/// why Recruit is refused (none: enabled with an offer selected), and whether the viewing player
/// is a human (Recruit and the Thieves' Guild disabled for another, their hover an empty line:
/// E24 M7 T6e2, MCL-Q313, MCL-Q326).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tavern {
    /// The offers, by slot.
    pub offers: [Option<Offer>; 2],
    /// The rumour, framed (GENRLTXT 217).
    pub rumour: Option<String>,
    /// Why Recruit is refused.
    pub refusal: Option<Refusal>,
    /// The current player is a human.
    pub human: bool,
}

/// The texts the dialog shows that are not the offers'.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texts {
    /// The title ("Tavern").
    pub title: String,
    /// "Heroes for Hire".
    pub heroes: String,
    /// The price (`hero_price` by `%d`).
    pub price: String,
    /// The refusals' hints: gold, eight heroes (with 8), a visitor.
    pub refusals: [String; 3],
    /// The Thieves' Guild's hint.
    pub thieves: String,
    /// The price's hint.
    pub gold: String,
    /// Cancel's hint.
    pub cancel: String,
}

/// The clip's timing: its frames and their rate (`[num, den]`), none decoded (no frames).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Clip {
    /// Its frames.
    pub frames: usize,
    /// Its rate as the file gives it.
    pub rate: [u32; 2],
}

impl Clip {
    /// The decodes due `since` ms after a decode at 0 (`BinkWait`'s schedule: decode p at
    /// ⌊1000 p den / num⌋; `h3_view::clip`'s `Timing::due`); none for a rate of 0.
    fn due(self, since: u32) -> i64 {
        let [num, den] = self.rate.map(u64::from);
        if num == 0 || den == 0 {
            return 0;
        }
        i64::try_from(((u64::from(since) + 1) * num - 1) / (1000 * den)).unwrap_or(i64::MAX)
    }
}

/// Where the clip stands: decode `first + p` from `base`, p the decodes due since (frame 0 below
/// 0), or held at a frame while paused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Clock {
    base: i64,
    first: i64,
    paused: Option<usize>,
}

/// The dialog's layout: its items in the executable's order (`tavern_dialog_create` 0x5D70B0)
/// with what `tavern_dialog` gives them for `tavern` with `texts`, at its place in the colours of
/// `player` (the viewing player's), in the profile `bugs` (the second portrait's slip,
/// [`Bugs::Original`]).
#[must_use]
pub fn layout(
    layout: &TavernLayout,
    tavern: &Tavern,
    texts: &Texts,
    (player, bugs): (u8, Bugs),
) -> MessageBox {
    let label = |id: u16, at: [i32; 2], size: [i32; 2], (font, colour): (&str, u32)| {
        Item::Label(Label {
            id,
            at,
            size,
            font: String::from(font),
            font_palette: layout.font_palette.clone(),
            colour,
            align: 1,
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
    let button = |id: u16, def: &str, at: [i32; 2], size: [i32; 2]| {
        Item::Button(Button {
            id,
            def: String::from(def),
            at,
            size,
            frames: Frames::default(),
            hint: None,
            caption: None,
        })
    };
    let big = (layout.title_font.as_str(), 7);
    let small = (layout.font.as_str(), 1);
    let items = alloc::vec![
        picture(BACKGROUND, &layout.background, [0, 0], SIZE),
        picture(DESCRIPTION_BACK, &layout.description, [29, 372], [234, 36]),
        picture(STATUS_BACK, &layout.status, [7, 478], [381, 19]),
        picture(FRAMES, &layout.frame, [70, 297], [62, 68]),
        picture(FRAMES + 1, &layout.frame, [160, 297], [62, 68]),
        label(TITLE, [0, 20], [SIZE[0], 30], big),
        label(RUMOUR, [35, 188], [326, 80], small),
        label(HEROES, [29, 271], [233, 30], big),
        label(PRICE, [273, 320], [94, 20], small),
        label(DESCRIPTION, [29, 372], [234, 40], small),
        label(STATUS, [7, 478], [381, 20], small),
        picture(PORTRAITS, "", [72, 299], [58, 64]),
        picture(PORTRAITS + 1, "", [162, 299], [58, 64]),
        Item::Area(Area {
            id: GOLD,
            at: [272, 285],
            size: [96, 54],
            hint: None,
        }),
        button(RECRUIT, &layout.recruit, [272, 355], [96, 54]),
        button(THIEVES, &layout.thieves, [22, 428], [64, 30]),
        button(CANCEL, &layout.cancel, [310, 428], [64, 30]),
    ];
    let hidden = State {
        hidden: true,
        ..State::default()
    };
    let mut shown = Shown::default();
    shown.players.insert(BACKGROUND, player);
    for (id, text) in [
        (TITLE, &texts.title),
        (HEROES, &texts.heroes),
        (PRICE, &texts.price),
    ] {
        shown.texts.insert(id, text.clone());
    }
    shown
        .texts
        .insert(RUMOUR, tavern.rumour.clone().unwrap_or_default());
    shown.texts.insert(STATUS, String::new());
    // The second portrait given only with the first (0x5D80D0, module doc).
    let first = tavern.offers[0].is_some();
    for (slot, offer) in (0_u16..).zip(&tavern.offers) {
        match offer {
            Some(o) if slot == 0 || first || bugs == Bugs::Fixed => {
                shown.pictures.insert(PORTRAITS + slot, o.portrait.clone());
            }
            _ => {
                shown.states.insert(PORTRAITS + slot, hidden);
            }
        }
    }
    let selected = selected(tavern);
    for slot in 0..2_u16 {
        if selected != Some(usize::from(slot)) {
            shown.states.insert(FRAMES + slot, hidden);
        }
    }
    let description = selected.and_then(|s| tavern.offers[s].as_ref());
    shown.texts.insert(
        DESCRIPTION,
        description
            .map(|o| o.description.clone())
            .unwrap_or_default(),
    );
    if tavern.refusal.is_some() || selected.is_none() {
        shown.states.insert(
            RECRUIT,
            State {
                disabled: true,
                ..State::default()
            },
        );
    }
    // Not a human's turn (E24 M7 T6e2: `player_is_human_both` 0x5D824A, Recruit's vtable +0x24
    // with 0, disabled; M6 T6c1b had it hidden, never reached on the map); the guild's button too
    // (MCL-Q326 (a)).
    if !tavern.human {
        for id in [RECRUIT, THIEVES] {
            shown.states.insert(
                id,
                State {
                    disabled: true,
                    ..State::default()
                },
            );
        }
    }
    MessageBox {
        dialog: Dialog {
            place: PLACE,
            shadow: Some(SIZE),
            items,
        },
        shown,
    }
}

/// The first present offer's slot (`tavern_dialog` 0x5D800A to 0x5D814B), none without one.
fn selected(tavern: &Tavern) -> Option<usize> {
    tavern.offers.iter().position(Option::is_some)
}

/// What an input did to the open dialog, for its host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed: draw it again.
    Changed,
    /// An offer's portrait pressed by the right button: the host holds the hero's view-only
    /// screen over the dialog while the right button is (`hero_screen_show` 0x4E1800 with its
    /// held flag), the clip paused ([`Open::pause`], then [`Open::resume`] at the release).
    Held(usize),
    /// Recruit clicked: the selected offer's slot hired (the host's), the dialog closed.
    Recruit(usize),
    /// The Thieves' Guild clicked: the host shows its window over the dialog (the clip paused).
    Thieves,
    /// Cancel clicked: the dialog closed.
    Cancel,
}

/// The dialog open (its modal run): its window, the offers, the selected one, the slot pressed
/// last (+0x60), the status line's text on the screen, the buttons' input, the item the mouse last
/// entered, the clip's clock and the texts of the hints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window as it shows.
    pub window: MessageBox,
    offers: [Option<Offer>; 2],
    refusal: Option<Refusal>,
    human: bool,
    selected: Option<usize>,
    slot: usize,
    /// The status line as the screen shows it.
    on_screen: String,
    input: Input,
    /// The item the mouse last entered (none: off every item), none before the first move.
    hovered: Option<Option<usize>>,
    clip: Clip,
    clock: Clock,
    clip_name: String,
    texts: Texts,
    bugs: Bugs,
    samples: Samples,
    /// A held hero screen shows over the dialog (an offer's right press, until the release).
    holding: bool,
}

impl Open {
    /// The dialog `window` ([`layout`]) open on `tavern` with `texts`, opened at the time 0 of its
    /// clip `clip` (named `name`, the layout's), in the profile `bugs`: the first present offer
    /// selected, the slot 0, no item entered yet.
    #[must_use]
    pub fn new(
        window: MessageBox,
        tavern: &Tavern,
        texts: &Texts,
        (clip, name, bugs): (Clip, &str, Bugs),
    ) -> Self {
        Self {
            window,
            offers: tavern.offers.clone(),
            refusal: tavern.refusal,
            human: tavern.human,
            selected: selected(tavern),
            slot: 0,
            on_screen: String::new(),
            input: Input::new(bugs),
            hovered: None,
            clip,
            clock: Clock {
                base: 0,
                // One decode at the show before the first tick (the original's); frame 0 its
                // one period as every other (the fixed profile, as `h3_view::clip`'s CLT-Q31).
                first: if bugs == Bugs::Original { -1 } else { 0 },
                paused: None,
            },
            clip_name: String::from(name),
            texts: texts.clone(),
            bugs,
            samples: Samples::default(),
            holding: false,
        }
    }

    /// The press samples its buttons started since they were last taken (E24 M7 T8b,
    /// [`crate::press`]: Recruit's, the guild's, Cancel's as each goes down by the mouse or its
    /// key; none for a disabled one), taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.samples.take()
    }

    /// The selected offer's slot, none without one.
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The status line's text as the dialog holds it (the back buffer's).
    #[must_use]
    pub fn status(&self) -> &str {
        self.window
            .shown
            .texts
            .get(&STATUS)
            .map_or("", String::as_str)
    }

    /// The status line's text as the screen shows it.
    #[must_use]
    pub fn on_screen(&self) -> &str {
        &self.on_screen
    }

    /// Whether Recruit is enabled.
    #[must_use]
    pub fn recruits(&self) -> bool {
        let state = self.window.shown.state(RECRUIT);
        !state.disabled && !state.hidden
    }

    /// Whether the mouse holds a button down (its own loop: the moves only its own, no hover).
    #[must_use]
    pub const fn holds_mouse(&self) -> bool {
        self.input.holds_button()
    }

    /// The clip's frame on the screen `since` ms after the opening (0 without frames).
    #[must_use]
    pub fn frame(&self, since: u32) -> usize {
        if self.clip.frames == 0 {
            return 0;
        }
        let k = self.clock.paused.unwrap_or_else(|| {
            let since = u32::try_from(i64::from(since) - self.clock.base).unwrap_or(0);
            let p = self.clip.due(since);
            usize::try_from(self.clock.first.saturating_add(p).max(0)).unwrap_or(0)
        });
        k % self.clip.frames
    }

    /// The clip paused at `since` (a held hero screen, the guild's window: `videos_pause`
    /// 0x5977A0): its frame kept.
    pub fn pause(&mut self, since: u32) {
        if self.clock.paused.is_none() {
            self.clock.paused = Some(self.frame(since));
        }
    }

    /// The clip resumed at `since` (`videos_resume` 0x597850): its next frame at once, the rest a
    /// period apart from there (measured, module doc).
    pub fn resume(&mut self, since: u32) {
        if let Some(k) = self.clock.paused.take() {
            self.clock = Clock {
                base: i64::from(since),
                first: i64::try_from(k).unwrap_or(0).saturating_add(1),
                paused: None,
            };
        }
    }

    /// When the clip's frame on the screen next changes after `since` ms after the opening, in ms
    /// after the opening (E24 M6 T6c2a: play's host wakes there, `Dialog::due`): the next decode
    /// that shows another frame, frame k ≥ 1 of a run from ⌊1000 q den / num⌋ ms after the run's
    /// start for its q-th decode ([`Open::frame`]'s clock); none without frames, with a single
    /// frame or a rate of 0, or while paused.
    #[must_use]
    pub fn next_change(&self, since: u32) -> Option<u32> {
        let [num, den] = self.clip.rate.map(u64::from);
        if self.clip.frames < 2 || num == 0 || den == 0 || self.clock.paused.is_some() {
            return None;
        }
        let since = u32::try_from(i64::from(since) - self.clock.base).unwrap_or(0);
        let p = self.clip.due(since);
        // Frame 0 stands until the run's first frame past it (the original's start: its first
        // decode shows frame 0 again).
        let q = p.saturating_add(1).max(1 - self.clock.first);
        let at = u64::try_from(q).unwrap_or(0) * 1000 * den / num;
        let at = i64::try_from(at).unwrap_or(i64::MAX);
        u32::try_from(self.clock.base.saturating_add(at)).ok()
    }

    /// The newest item whose box holds `point` (on the screen), hidden ones too (each item takes
    /// the mouse: its state's bit 2): its place in the window's items.
    fn under(&self, point: [i32; 2]) -> Option<usize> {
        let dialog = &self.window.dialog;
        let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
        dialog.items.iter().rposition(|item| {
            item.area().is_some_and(|([left, top], [w, h])| {
                (left..left.saturating_add(w)).contains(&x)
                    && (top..top.saturating_add(h)).contains(&y)
            })
        })
    }

    /// The id of the window's item at `index`.
    fn id_at(&self, index: usize) -> Option<u16> {
        self.window.dialog.items.get(index).map(Item::id)
    }

    /// The hint of item `id` (`tavern_dialog_hint` 0x5D7920, module doc).
    fn hint(&self, id: u16) -> String {
        let t = &self.texts;
        let offer = |slot: usize| self.offers.get(slot).and_then(Option::as_ref);
        if let Some(slot) = Self::slot_of(id) {
            return offer(slot).map_or_else(String::new, |o| o.select.clone());
        }
        match id {
            THIEVES if self.human => t.thieves.clone(),
            GOLD => t.gold.clone(),
            CANCEL => t.cancel.clone(),
            RECRUIT if self.human => match self.refusal {
                Some(Refusal::Poor) => t.refusals[0].clone(),
                Some(Refusal::Full) => t.refusals[1].clone(),
                Some(Refusal::Visitor) => t.refusals[2].clone(),
                None => (match self.bugs {
                    Bugs::Original => offer(self.slot),
                    Bugs::Fixed => self.selected.and_then(offer),
                })
                .map_or_else(String::new, |o| o.recruit.clone()),
            },
            // Not a human's turn (E24 M7 T6e2): `tavern_dialog_hint` writes nothing into its
            // buffer (0x5D79D9), so the original's status line gets the last text written there;
            // ours an empty line (MCL-Q313 answered (c) by the user, 2026-12-22), the disabled
            // guild's button's likewise (MCL-Q326 (a)).
            _ => String::new(),
        }
    }

    /// The mouse moved to `point` (the items' own type 4, `tavern_dialog_hint` 0x5D7920): on
    /// entering another item than the last, or leaving every item, its hint (none off every item:
    /// measured, `hints`) into the status line, shown at once only in the fixed profile (module
    /// doc); nothing while the mouse holds a button. Whether the line was written.
    pub fn hover(&mut self, point: [i32; 2]) -> bool {
        if self.input.holds_button() {
            return false;
        }
        let index = self.under(point);
        if self.hovered == Some(index) {
            return false;
        }
        self.hovered = Some(index);
        let text = index
            .and_then(|i| self.id_at(i))
            .map_or_else(String::new, |id| self.hint(id));
        if self.bugs == Bugs::Fixed {
            self.on_screen.clone_from(&text);
        }
        self.window.shown.texts.insert(STATUS, text);
        true
    }

    /// Forgets the item last entered (`hovered_item` cleared as a window over the dialog that the
    /// mouse entered is destroyed): the next move writes the status line again.
    pub fn forget_hover(&mut self) {
        self.hovered = None;
    }

    /// The dialog redrawn whole and shown by its host (E24 M6 T6c2b: the Thieves' Guild's window
    /// over it closed, the screen it covered drawn again; *provisional*, not recorded): the status
    /// line's text reaches the screen, the item last entered kept (the dialog's own +0x64/+0x68).
    pub fn redrawn(&mut self) {
        self.shown_whole();
    }

    /// The dialog redrawn whole and shown (`dialog_redraw` with the screen): the status line's
    /// text reaches the screen.
    fn shown_whole(&mut self) {
        self.on_screen = String::from(self.status());
    }

    /// The left button pressed at `point`: an offer's portrait acts at the press (the slot taken,
    /// a present offer selected, the dialog redrawn whole), a button there goes down (a disabled
    /// one nothing).
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if self.input.held().is_some() {
            return Answer::Nothing;
        }
        let Some(id) = self.under(point).and_then(|i| self.id_at(i)) else {
            return Answer::Nothing;
        };
        if let Some(slot) = Self::slot_of(id) {
            self.choose(slot);
            return Answer::Changed;
        }
        if !matches!(id, RECRUIT | THIEVES | CANCEL) {
            return Answer::Nothing;
        }
        let did = self
            .input
            .press(&self.window.dialog, &mut self.window.shown, point);
        self.samples.did(&did);
        Self::changed(did.changed)
    }

    /// The offer's slot of portrait `id`.
    fn slot_of(id: u16) -> Option<usize> {
        (PORTRAITS..DESCRIPTION)
            .contains(&id)
            .then(|| usize::from(id - PORTRAITS))
    }

    /// Slot `slot`'s portrait pressed (`tavern_dialog_proc` 0x5D7C4D): the slot taken; a present
    /// offer selected (its frame shown, the other's hidden, its description); the dialog redrawn
    /// whole and shown.
    fn choose(&mut self, slot: usize) {
        self.slot = slot;
        if let Some(offer) = self.offers.get(slot).and_then(Option::as_ref) {
            let description = offer.description.clone();
            let shown = &mut self.window.shown;
            for (k, frame) in (0..2).zip([FRAMES, FRAMES + 1]) {
                let state = shown.state(frame);
                shown.states.insert(
                    frame,
                    State {
                        hidden: k != slot,
                        ..state
                    },
                );
            }
            shown.texts.insert(DESCRIPTION, description);
            self.selected = Some(slot);
        }
        self.shown_whole();
    }

    /// The mouse moved to `point`: the button it holds follows it on or off.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        let did = self
            .input
            .moved(&self.window.dialog, &mut self.window.shown, point);
        self.samples.did(&did);
        Self::changed(did.changed)
    }

    /// The left button released: the button held clicks when the mouse is still over it.
    pub fn release(&mut self) -> Answer {
        let did = self.input.release(&mut self.window.shown);
        self.clicked(did.clicked, did.changed)
    }

    /// The right button pressed at `point` (none while the mouse holds a button): an offer's
    /// portrait as the left button's, then its hero held when present ([`Answer::Held`]); every
    /// other item nothing.
    pub fn right_press(&mut self, point: [i32; 2]) -> Answer {
        if self.input.holds_button() {
            return Answer::Nothing;
        }
        let slot = self
            .under(point)
            .and_then(|i| self.id_at(i))
            .and_then(Self::slot_of);
        let Some(slot) = slot else {
            return Answer::Nothing;
        };
        self.choose(slot);
        if self.offers[slot].is_some() {
            self.holding = true;
            Answer::Held(slot)
        } else {
            Answer::Changed
        }
    }

    /// The right button released: a held hero screen gone, the dialog redrawn whole and shown
    /// (0x5D7DB1, after `hero_screen_show` returns); a button the mouse holds released as by the
    /// left one; else nothing (recorded: `right-other`).
    pub fn right_release(&mut self) -> Answer {
        if self.input.holds_button() {
            let did = self.input.right_release(&mut self.window.shown);
            return self.clicked(did.clicked, did.changed);
        }
        if !core::mem::take(&mut self.holding) {
            return Answer::Nothing;
        }
        self.shown_whole();
        Answer::Changed
    }

    /// A key down by the original's scan code `code` (`by` the key whose release clicks): a
    /// button's hotkey ([`HOTKEYS`]) presses it, a disabled or hidden one nothing.
    pub fn key(&mut self, code: u16, by: &str) -> Answer {
        if self.input.held().is_some() {
            return Answer::Nothing;
        }
        let Some(&(id, _)) = HOTKEYS.iter().find(|(_, k)| *k == code) else {
            return Answer::Nothing;
        };
        let state = self.window.shown.state(id);
        if state.disabled || state.hidden {
            return Answer::Nothing;
        }
        let did = self.input.key(&mut self.window.shown, id, by);
        self.samples.did(&did);
        Self::changed(did.changed)
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let did = self.input.key_up(&mut self.window.shown, by);
        self.clicked(did.clicked, did.changed)
    }

    /// Lets what the key `by` holds go without its click (a release the held hero screen took:
    /// CLT-Q39 (b), as [`crate::university::Open::let_go`]).
    pub fn let_go(&mut self, by: &str) -> Answer {
        let did = self.input.let_go(&mut self.window.shown, Some(by));
        Self::changed(did.changed)
    }

    /// A button's click: Recruit the selected offer's hire, the guild's window, Cancel the close.
    fn clicked(&self, clicked: Option<u16>, changed: bool) -> Answer {
        match (clicked, self.selected) {
            (Some(RECRUIT), Some(slot)) => Answer::Recruit(slot),
            (Some(THIEVES), _) => Answer::Thieves,
            (Some(CANCEL), _) => Answer::Cancel,
            _ => Self::changed(changed),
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

    /// The name of the clip's frame `frame`, the picture the host gives the frame's pixels (a
    /// 24-bit picture, drawn opaque).
    #[must_use]
    pub fn clip_picture(&self, frame: usize) -> String {
        format!("{}#{frame}", self.clip_name)
    }

    /// The dialog's draw list `since` ms after the opening, its players' colours from `players`:
    /// its items with the status line as the screen shows it, then the clip's frame over its place
    /// (none without frames).
    #[must_use]
    pub fn draws(&self, players: &str, since: u32) -> Vec<Draw> {
        let mut shown = self.window.shown.clone();
        shown.texts.insert(STATUS, self.on_screen.clone());
        let mut draws = self.window.dialog.draws(&shown, players);
        if self.clip.frames > 0 {
            let [x, y] = self.window.dialog.place;
            draws.push(Draw::Picture {
                picture: self.clip_picture(self.frame(since)),
                x: x + CLIP_AT[0],
                y: y + CLIP_AT[1],
                player: None,
                size: None,
            });
        }
        draws
    }
}

#[cfg(test)]
mod tests;
