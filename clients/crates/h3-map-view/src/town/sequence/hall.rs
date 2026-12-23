//! The hall over the town screen and a building's show (E24 M7 T4c2; `docs/epics/E24-design-m7.md`
//! §7.25 to §7.28): a left click on the hall's building (10 to 13) opens the hall
//! (`town_hall_run` 0x5D27B0: no fade, at once) with the host's facts ([`Ask::Hall`],
//! [`Screen::give_hall`]); its hover, a slot's building's dialog, Build and Cancel, Exit by a
//! click or at its keys' release (Enter, Escape). Its end refreshes the town screen; a building
//! built ([`Ask::Build`], the facts after it the host's) is shown first (`town_screen_show_build`
//! 0x5D6A80): the view drawn, the build's visit's boxes and level-ups the host gives over it
//! (E24 M7 T7c1, design-m7 §7.59), the facts after it taken, the new piece's rectangle dissolved in 8
//! steps of 66 ms (the Rampart's and the Necropolis' halls with their companion's piece in steps
//! of 33 ms), its outline flashed in 7 steps of 100 ms (`town_screen_build_flash` 0x5D6910), the
//! screen refreshed. Every draw here steps the pieces' frames; the frame steps wait meanwhile.
//! *Provisional* (M7's review list): the kit's and the facts' shapes.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::RangeInclusive;

use h3_assets::fnt::Font;
use h3_ui::ui::{Dialog, Draw, Item};

use super::{
    ADVENTURE, ARROW, Ask, Cursor, Input, Key, Popup, Screen, Town, Unmodelled, drawn_at, id,
};
use crate::town::build::{self, Build, BuildLayout, Entry, Record, Shows};
use crate::town::hall::{self, Hall, HallArt, HallLayout};
use crate::waits;

/// The halls (the Village Hall to the Capitol): a left click on one opens the hall (0x5D3568).
const HALLS: RangeInclusive<u8> = 10..=13;
/// The sample a build's show plays (E24 M7 T8b; `town_screen_show_build` 0x5D6D35, the union
/// halls' path 0x5D6E19: "buildtwn.82M", 0x68C3E4, by `play_sound_file` 0x59A470: category 2, the
/// WAV's volume 127, once), as the sound archives name it.
pub const BUILD_SAMPLE: &str = "buildtwn.wav";
/// The factions whose halls dissolve with their companion's piece: the Rampart, the Necropolis.
const UNION_FACTIONS: [u8; 2] = [1, 4];
/// A hall's companion piece's building: the hall's plus this (11 to 13: 27 to 29).
const COMPANION: u8 = 16;
/// A dissolve's step (`screen_dissolve` with 0x42), with the union −1's.
const DISSOLVE_MS: u32 = 66;
/// The union's step.
const UNION_MS: u32 = 33;
/// A dissolve's steps (the last shows the new picture whole).
const DISSOLVE_STEPS: u32 = 8;
/// The flash's step.
const FLASH_MS: u32 = 100;
/// The flash's steps (`game.pal`'s entries 128 to 134: `game_palette16`'s +0x11C to +0x128, the
/// entries from +0x1C); the restore follows the last.
const FLASH_STEPS: u32 = 7;
/// The longest a show waits for its sample's end after its last step (`wait_for_sample` 0x59A4C0
/// with -1: 4 000 ms of the game clock from its call).
const WAIT_MS: u32 = 4_000;
/// `game.pal`'s entry of the flash's first step.
const FLASH_FIRST: u8 = 128;
/// The ship (20) the Shipyard's boat builds (E24 M7 T6e1).
const SHIP: u8 = 20;
/// The lower bar a town's tavern hire dissolves the hired hero into (E24 M7 T6e2, design-m7
/// §7.69: `town_tavern_click`'s `screen_save_rect` 0x5D831D and `screen_dissolve` 0x5D8432 at
/// (241, 483), 494 x 64), and its step (the dissolve's -1: 33 ms, 0x602E74).
const HIRE_RECT: [i32; 4] = [241, 483, 735, 547];
const HIRE_MS: u32 = 33;
/// The Tavern, the hire show's building (none of the view's pieces changes).
const TAVERN: u8 = 5;
/// Exit's state and frame in the timeline while the Shipyard's case sets it aside (0x4008: the
/// executive manager's 14), and back.
const EXIT_ASIDE: &str = "14 4";
const EXIT_BACK: &str = "6 4";
/// The Dungeon, its fifth Mage Guild and its Mana Vortex: the Vortex's counter + 10 when the guild
/// is built with the Vortex standing (0x5D6D72).
const DUNGEON: u8 = 5;
/// The fifth Mage Guild.
const GUILD_5: u8 = 4;
/// The Mana Vortex.
const VORTEX: u8 = 21;
/// What the Vortex's counter gains.
const VORTEX_STEP: u32 = 10;
/// The first dwelling; the upgraded ones (37 to 43) from it plus the levels.
const DWELLING: u8 = 30;
/// The upgraded dwellings.
const UPGRADED: RangeInclusive<u8> = 37..=43;

/// What the screen lays the hall and a building's dialog out from (E24 M7 T4c2): the town layout's,
/// the faction's, the record of its buildings, the kingdom's resource bar and the pieces' sizes;
/// given at the opening (none: a click on the hall's building is not modelled, play's notice
/// `MCL-STUB-7`).
#[derive(Debug, Clone, Copy)]
pub struct HallKit<'a> {
    /// The hall's layout (`[hall]`).
    pub layout: &'a HallLayout,
    /// The faction's hall (its slots and chains).
    pub art: &'a HallArt,
    /// The faction's hall icons' DEF.
    pub icons: &'a str,
    /// A building's dialog's layout (`[build]`).
    pub build: &'a BuildLayout,
    /// The requirements' font (`smalfont.fnt`).
    pub font: &'a Font,
    /// The faction's buildings (their costs and requirements).
    pub record: &'a Record,
    /// The kingdom's resource bar (`[kingdom_bar]`).
    pub kingdom: &'a Dialog,
    /// Each piece's canvas (its DEF's width and height) by its DEF's name without the extension.
    pub sizes: &'a BTreeMap<String, [i32; 2]>,
}

/// The hall's facts of a town, owned: the host's ([`Screen::give_hall`]: the engine's town and
/// offer, the treasury's test, the boat spot), lent as [`hall::Facts`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HallFacts {
    /// The town's faction.
    pub faction: u8,
    /// The viewing player.
    pub viewer: u8,
    /// The buildings standing.
    pub standing: Vec<u8>,
    /// The buildings ever built.
    pub every_built: Vec<u8>,
    /// A building was built in it today.
    pub built_today: bool,
    /// The buildings it may still build some day.
    pub possible: Vec<u8>,
    /// The buildings the hall offers now.
    pub buildable: Vec<u8>,
    /// Those of them the treasury pays.
    pub payable: Vec<u8>,
    /// The owner holds a Capitol.
    pub holds_capitol: bool,
    /// The town has a boat spot.
    pub water: bool,
    /// The town's owner is the current player (E24 M7 T4d2: Build greyed in an ally's town).
    pub own: bool,
}

impl HallFacts {
    /// The facts lent.
    #[must_use]
    pub fn facts(&self) -> hall::Facts<'_> {
        hall::Facts {
            faction: self.faction,
            viewer: self.viewer,
            standing: &self.standing,
            every_built: &self.every_built,
            built_today: self.built_today,
            possible: &self.possible,
            buildable: &self.buildable,
            payable: &self.payable,
            holds_capitol: self.holds_capitol,
            water: self.water,
            own: self.own,
        }
    }
}

/// The hall open over the screen.
#[derive(Debug)]
pub(super) struct Open<'a> {
    kit: HallKit<'a>,
    hall: Hall,
    /// A building's dialog over it, with its building.
    build: Option<(Build, u8)>,
    facts: HallFacts,
    /// Exit held by its key (it acts at the release).
    exit: bool,
    /// The building's dialog's button held by its key (Build by Enter, Cancel by Escape: the
    /// dialog's 0x7802 and 0x7801; it acts at the release, E24 M7 T8, R2-2).
    key: Option<u16>,
    /// The building's dialog is a right press's popup (`popup_run_held`): held until the right
    /// button's release (E24 M7 T8, R2-2).
    popup: bool,
}

/// A build's show under way.
#[derive(Debug)]
pub(super) struct Show {
    /// Its millisecond (Build's).
    at: u32,
    /// The building shown (`town_build`'s return).
    building: u8,
    /// Its rectangle: left, top, right, bottom.
    rect: [i32; 4],
    /// The dissolve's step.
    step: u32,
    /// The view's first draw (shown at its start; the dissolve's old picture).
    before: Vec<Draw>,
    /// The Shipyard's ship's (E24 M7 T6e1): no hall's end after it (the list's update and its
    /// refresh), Exit's state back at its end.
    ship: bool,
    /// A town's tavern hire's (E24 M7 T6e2), whether its panel took the facts after it yet (from
    /// its first step): the lower bar's dissolve alone, no flash.
    hire: Option<bool>,
    /// Its sample's wait once its pictures ended, its beginning and its end
    /// ([`Screen::sample_waits`]).
    waits: Option<(u32, u32)>,
}

impl Show {
    /// How long its own steps last: the dissolve's, then the flash's (a tavern's hire's the
    /// dissolve's alone).
    const fn steps(&self) -> u32 {
        let dissolve = DISSOLVE_STEPS * self.step;
        if self.hire.is_some() {
            dissolve
        } else {
            dissolve + FLASH_STEPS * FLASH_MS
        }
    }
}

/// A build's show waiting for the build's visit to end (E24 M7 T7c1, design-m7 §7.59: its boxes
/// and level-ups over the show's first draw, `town_build_effects` 0x5BEDE0).
#[derive(Debug)]
pub(super) struct Built<'a> {
    /// The show (its millisecond the visit's end's).
    show: Show,
    /// The building built.
    built: u8,
    /// The facts after the build.
    next: Town<'a>,
}

/// How the view reaches the screen (E24 M7 T4c2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    /// The screen composed whole.
    Whole,
    /// A build's show: the screen as it stood at the show's start, its rectangle `rect` (left,
    /// top, right, bottom) blended toward the screen composed now by `eighths` of 8
    /// (`screen_dissolve` 0x602DC0's steps; 8 the new picture, as the flash shows it).
    Blend {
        /// The rectangle.
        rect: [i32; 4],
        /// The weight.
        eighths: u8,
    },
}

/// What `input` asks over the hall `open`: Build's click, enabled, or the release of the key
/// that pressed it (Enter), the building built; nothing under a popup.
pub(super) fn ask(open: &Open<'_>, input: Input) -> Option<Ask> {
    let (build, building) = open.build.as_ref().filter(|_| !open.popup)?;
    let builds = match input {
        Input::Click(point) => enabled(build) && on(&build.dialog, build::id::BUILD, point),
        Input::KeyUp(Key::Return | Key::Escape) => open.key == Some(build::id::BUILD),
        _ => false,
    };
    builds.then_some(Ask::Build(*building))
}

/// Whether the dialog `build`'s Build is enabled.
fn enabled(build: &Build) -> bool {
    !build
        .shown
        .states
        .get(&build::id::BUILD)
        .is_some_and(|s| s.disabled)
}

/// The enabled DEF button of the hall `open` at `point` (E24 M7 T9, [`super::held`]): its
/// building's dialog's Build (none while disabled) or Cancel over it, else its Exit; none under a
/// right press's popup.
pub(super) fn button_at(open: &Open<'_>, point: [i32; 2]) -> Option<u16> {
    let (dialog, shown) = match &open.build {
        _ if open.popup => return None,
        Some((build, _)) => (&build.dialog, &build.shown),
        None => (&open.hall.dialog, &open.hall.shown),
    };
    h3_ui::input::button_down(dialog, shown, point)
}

/// The button `item` of the hall `open` (its building's dialog's over it) drawn `down` or up.
pub(super) fn draw_down(open: &mut Open<'_>, item: u16, down: bool) {
    let shown = match &mut open.build {
        Some((build, _)) => &mut build.shown,
        None => &mut open.hall.shown,
    };
    shown.states.entry(item).or_default().pressed = down;
}

/// The building's dialog's button a key holds over the hall `open` up without its click (a build
/// the host's engine refused). Whether one was held.
pub(super) fn key_up(open: &mut Open<'_>) -> bool {
    let Some(button) = open.key.take() else {
        return false;
    };
    draw_down(open, button, false);
    true
}

/// Whether the hall's `item` is one of its kingdom resource bar's (an amount, the date or an
/// area).
fn resource_item(item: u16) -> bool {
    (hall::id::AMOUNTS..=hall::id::LAST_AREA).contains(&item)
}

/// Whether `point` is on the item `id` of `dialog`.
fn on(dialog: &Dialog, id: u16, point: [i32; 2]) -> bool {
    let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
    dialog
        .item(id)
        .and_then(Item::area)
        .is_some_and(|([left, top], [w, h])| {
            (left..left + w).contains(&x) && (top..top + h).contains(&y)
        })
}

impl<'a> Screen<'a> {
    /// The hall's facts given by the host (its answer to [`Ask::Hall`]): the hall the next click
    /// opens shows them; on another player's turn (E24 M8 T5b2c3b, [`Self::wait`]) with Build
    /// greyed, the town not the current player's (`build_dialog_owner_test` 0x5D5AE2).
    pub fn give_hall(&mut self, mut facts: HallFacts) {
        facts.own &= !self.waiting;
        self.hall_facts = Some(facts);
    }

    /// The hall's art of the town shown next, `kit` (E24 M7 T4d1: play gives each town's faction's
    /// at the opening and at a switch); none: a click on the hall's building is not modelled.
    pub fn give_hall_kit(&mut self, kit: Option<HallKit<'a>>) {
        self.opening.hall = kit;
    }

    /// The hall over the screen and a building's dialog over it, none while the hall is closed.
    #[must_use]
    pub fn hall_open(&self) -> Option<(&Hall, Option<&Build>)> {
        self.hall
            .as_ref()
            .map(|open| (&open.hall, open.build.as_ref().map(|(b, _)| b)))
    }

    /// Whether a building's dialog over the hall is a right press's popup, held (no cursor drawn:
    /// the still `build-popup`'s, design-m7 §7.26).
    #[must_use]
    pub fn hall_held(&self) -> bool {
        self.hall.as_ref().is_some_and(|open| open.popup)
    }

    /// Whether the Shipyard's ship's show runs (E24 M7 T6e1: the town's Exit set aside until its
    /// end).
    pub(super) fn ship_shows(&self) -> bool {
        self.show.as_ref().is_some_and(|show| show.ship)
    }

    /// Whether a build's show runs (E24 M7 T6e1: the Shipyard's ship's price is taken at its end,
    /// the host's resource bar drawn again then, 0x5D380D).
    #[must_use]
    pub const fn shows(&self) -> bool {
        self.show.is_some()
    }

    /// How the view reaches the screen now: a build's show's dissolve and flash its rectangle,
    /// from its first step on.
    #[must_use]
    pub fn display(&self) -> Display {
        match &self.show {
            Some(show) if self.now >= show.at + show.step => {
                let steps = (self.now - show.at) / show.step;
                Display::Blend {
                    rect: show.rect,
                    eighths: u8::try_from(steps.min(DISSOLVE_STEPS)).unwrap_or(8),
                }
            }
            _ => Display::Whole,
        }
    }

    /// The view's draws the screen composes now: a build's show's first draw until its dissolve's
    /// first step (the back buffer holds the new picture unseen), else the last draw.
    #[must_use]
    pub fn view(&self) -> &[Draw] {
        match &self.show {
            Some(show) if self.now < show.at + show.step => &show.before,
            _ => &self.drawn,
        }
    }

    /// How long [`BUILD_SAMPLE`] is heard, ms (E24 M6 T9, design-m6 §6.62: play's host's; none,
    /// the default and the recordings' silent runs', nothing waited for: `wait_for_sample` 0x59A4C0
    /// without a handle), which a build's show and a tavern's hire's wait for at their end.
    pub const fn sample_heard(&mut self, length: Option<u32>) {
        self.build_length = length;
    }

    /// The window's focus lost (`on` false) or regained at `t` (E24 M6 T9, design-m6 §6.62,
    /// [`crate::waits`]): lost, a show's wait for its sample ends at its next play.
    pub fn focus(&mut self, t: u32, on: bool) {
        self.focus.push((t, on));
        if let Some((_, until)) = self.show.as_mut().and_then(|s| s.waits.as_mut())
            && !on
        {
            *until = t.min(*until);
        }
    }

    /// Whether a build's show runs (it holds every input but the mouse's moves).
    #[must_use]
    pub const fn showing(&self) -> bool {
        self.show.is_some()
    }

    /// The hall's art where a click at `point` on the view opens the hall: over the hall's
    /// building, the art given.
    pub(super) fn hall_at(&self, point: [i32; 2]) -> Option<HallKit<'a>> {
        let building = self.opening.town.map.building(point)?;
        self.opening.hall.filter(|_| HALLS.contains(&building))
    }

    /// A left click on the hall's building at `t`: the hall of `kit` opened with the host's facts
    /// (`town_hall_run`: drawn whole and shown at once; its status text empty).
    pub(super) fn open_hall(&mut self, t: u32, kit: HallKit<'a>) -> Result<(), Unmodelled> {
        let facts = self.hall_facts.take().ok_or_else(|| Unmodelled {
            at: t,
            what: String::from("the hall without its facts"),
            window: None,
        })?;
        let hall = Hall::open(
            kit.layout,
            (kit.art, kit.icons),
            &facts.facts(),
            self.opening.texts,
        );
        self.hall = Some(Open {
            kit,
            hall,
            build: None,
            facts,
            exit: false,
            key: None,
            popup: false,
        });
        self.line("top", String::from("hall"));
        self.changed(t);
        Ok(())
    }

    /// An input at `t` over the hall `open` (`hall_dialog_proc` 0x461AB0, `build_dialog_proc`
    /// 0x5D6810): the mouse's moves its hover; a click its hover first, then on a slot its
    /// building's dialog, on Exit the hall's end; a right press its hover first, then on a slot
    /// its building's dialog held as a popup (§7.25, the still `build-popup`'s), every input
    /// dropped until the right button's release, which shows the hall again with its hover at the
    /// mouse; Enter or Escape Exit pressed, the hall's end at the release. In a building's dialog
    /// the moves its hover, a click on Build (enabled) the build, on Cancel the hall again with its
    /// hover at the mouse; Enter presses Build (enabled), Escape Cancel, each acting at its key's
    /// release (E24 M7 T8, R2-2; the popup's and the keys' timing recorded, `build-keys`, T9).
    /// The presses act at once, the buttons' clicks at their release ([`super::held`], E24 M7 T9).
    /// The kingdom bar's items show their box at the press (E24 M7's leftovers, design-m7 §7.82):
    /// the hover first, then the item's Help.txt long text, left an OK box, right a held one
    /// ([`Self::hall_box`] while it shows). The rest is not modelled. The hall stays open unless
    /// the input ends it.
    pub(super) fn hall_input(
        &mut self,
        t: u32,
        input: Input,
        mut open: Open<'a>,
    ) -> Result<(), Unmodelled> {
        let kit = open.kit;
        let refused = |what: &str| Unmodelled {
            at: t,
            what: String::from(what),
            window: None,
        };
        // The kingdom bar's box over the hall takes every input (its own loop).
        if self.popup.is_some() {
            self.hall_box(t, input, &mut open);
            self.hall = Some(open);
            return Ok(());
        }
        // A slot's popup held by the right button (`popup_run_held`): its release the hall again,
        // every other input dropped (the held loop), the mouse's point kept.
        if open.popup {
            match input {
                Input::RightRelease(point) => self.hall_again(t, &mut open, point),
                Input::Pointer(point) => self.pointer = point,
                _ => {}
            }
            self.hall = Some(open);
            return Ok(());
        }
        match input {
            Input::Pointer(point) => {
                self.pointer = point;
                self.hall_hover(t, &mut open, point);
            }
            Input::Click(point) | Input::Press(point) if open.build.is_some() => {
                self.pointer = point;
                self.hall_hover(t, &mut open, point);
                match (ask(&open, input), &open.build) {
                    (Some(Ask::Build(building)), _) => return self.build(t, building, kit),
                    (_, Some((build, _))) if on(&build.dialog, build::id::CANCEL, point) => {
                        self.hall_again(t, &mut open, point);
                    }
                    _ => {}
                }
            }
            Input::Click(point) | Input::Press(point) => {
                self.pointer = point;
                self.hall_hover(t, &mut open, point);
                match open.hall.under(kit.kingdom, point) {
                    Some(hall::id::EXIT) => {
                        self.end_hall(t);
                        return Ok(());
                    }
                    Some(item) if resource_item(item) => self.resource_box(t, item, false),
                    item => {
                        if let Some(building) = item.and_then(|i| open.hall.building(i)) {
                            self.build_dialog(t, &mut open, building, false);
                        }
                    }
                }
            }
            Input::RightPress(point) if open.build.is_none() => {
                self.pointer = point;
                self.hall_hover(t, &mut open, point);
                match open.hall.under(kit.kingdom, point) {
                    Some(item) if resource_item(item) => self.resource_box(t, item, true),
                    item => {
                        if let Some(building) = item.and_then(|i| open.hall.building(i)) {
                            self.build_dialog(t, &mut open, building, true);
                        }
                    }
                }
            }
            // A release with nothing held (a slot's press's: its dialog opened at the press).
            Input::Release(point) | Input::RightRelease(point) => self.pointer = point,
            Input::KeyDown(key @ (Key::Return | Key::Escape)) => {
                match open.build.as_mut() {
                    // Enter presses Build (none while it is disabled), Escape Cancel.
                    Some((build, _)) => {
                        let button = match key {
                            Key::Escape => Some(build::id::CANCEL),
                            _ => enabled(build).then_some(build::id::BUILD),
                        };
                        if let Some(button) = button {
                            if open.key.is_none() {
                                self.samples.press();
                            }
                            open.key = Some(button);
                            build.shown.states.entry(button).or_default().pressed = true;
                            self.changed(t);
                        }
                    }
                    None => {
                        if !open.exit {
                            self.samples.press();
                        }
                        open.exit = true;
                        let state = open.hall.shown.states.entry(hall::id::EXIT).or_default();
                        state.pressed = true;
                        self.changed(t);
                    }
                }
            }
            Input::KeyUp(Key::Return | Key::Escape) if open.build.is_some() => {
                match (open.key.take(), &open.build) {
                    (Some(build::id::BUILD), Some((_, building))) => {
                        let building = *building;
                        return self.build(t, building, kit);
                    }
                    (Some(_), _) => self.hall_again(t, &mut open, self.pointer),
                    (None, _) => {}
                }
            }
            Input::KeyUp(Key::Return | Key::Escape) if open.exit => {
                self.end_hall(t);
                return Ok(());
            }
            _ => {
                self.hall = Some(open);
                return Err(refused("that input over the hall"));
            }
        }
        self.hall = Some(open);
        Ok(())
    }

    /// The box of the kingdom bar's `item` at `t` (`hall_dialog_proc` 0x4620D5 to 0x462186: the
    /// Help.txt long text, `message_box` centred without a picture), `held` by the right button
    /// (style 4) or an OK box (style 1).
    fn resource_box(&mut self, t: u32, item: u16, held: bool) {
        let text = self.resource_help(item);
        self.show(t, Popup::centred(held, text));
    }

    /// An input at `t` while the kingdom bar's box shows over the hall `open`: the OK box's OK
    /// pressed by Enter and gone at its release, the held one gone at the right button's release;
    /// every other input the box's (the release of the press that showed it, a press elsewhere,
    /// Escape: an OK alone takes Enter), the mouse's point kept.
    fn hall_box(&mut self, t: u32, input: Input, open: &mut Open<'a>) {
        let (held, ok) = (self.popup.as_ref()).map_or((false, false), |p| (p.held, p.ok));
        match input {
            Input::KeyDown(Key::Return) if !held => {
                if !ok {
                    self.samples.press();
                }
                self.popup = self.popup.take().map(|p| Popup { ok: true, ..p });
                self.changed(t);
            }
            Input::KeyUp(Key::Return) if ok => self.hall_box_gone(t),
            // The button's message reaches the hall after the box: its hover there (recorded,
            // `hall-bar` at 1 800), as a window's close by the mouse's button.
            Input::RightRelease(point) if held => {
                self.pointer = point;
                self.hall_box_gone(t);
                self.hall_hover(t, open, point);
            }
            Input::Pointer(point)
            | Input::Click(point)
            | Input::Press(point)
            | Input::Release(point)
            | Input::RightPress(point)
            | Input::RightRelease(point) => self.pointer = point,
            Input::KeyDown(_) | Input::KeyUp(_) => {}
        }
    }

    /// The kingdom bar's box gone at `t`: the hall the topmost again, the map's arrow at the
    /// mouse; by Enter no hover (recorded, `hall-bar` at 1 350: the status bar keeps the pressed
    /// item's text where the mouse moved under the box, until its next move).
    fn hall_box_gone(&mut self, t: u32) {
        self.popup = None;
        self.line("top", String::from("hall"));
        self.cursor = Cursor {
            kind: ADVENTURE,
            frame: ARROW,
            at: drawn_at(self.opening.bugs, self.pointer),
        };
        self.cursor_line(t);
    }

    /// The hover at `point` at `t` over the hall `open` (its building's dialog's over it): the
    /// screen changed when its status text did.
    fn hall_hover(&mut self, t: u32, open: &mut Open<'a>, point: [i32; 2]) {
        let texts = self.opening.texts;
        let changed = match &mut open.build {
            Some((build, _)) => build.hover(point, texts),
            None => open
                .hall
                .hover((open.kit.kingdom, point), &open.facts.facts(), texts),
        };
        if changed {
            self.changed(t);
        }
    }

    /// The mouse's move to `point` at `t` over the hall `open` (E24 M7 T9): its hover, none under
    /// a right press's popup (the held loop's).
    pub(super) fn hall_moved(&mut self, t: u32, open: &mut Open<'a>, point: [i32; 2]) {
        if !open.popup {
            self.hall_hover(t, open, point);
        }
    }

    /// The dialog of `building` opened at `t` over the hall `open` (`build_dialog_run`), a right
    /// press's popup (`popup`: Build, Cancel and their boxes hidden, held) or modal.
    fn build_dialog(&mut self, t: u32, open: &mut Open<'a>, building: u8, popup: bool) {
        let kit = open.kit;
        let missing = kit.record.missing(building, &open.facts.every_built);
        let empty = Entry::default();
        let shows = Shows {
            building,
            entry: kit.record.entry(building).unwrap_or(&empty),
            missing: &missing,
            popup,
        };
        let dialog = Build::open(
            kit.build,
            (kit.icons, kit.font),
            &open.facts.facts(),
            shows,
            self.opening.texts,
        );
        open.build = Some((dialog, building));
        open.popup = popup;
        self.line("top", String::from("build"));
        self.changed(t);
    }

    /// The building's dialog gone at `t` (Cancel, its key's release or the popup's release): the
    /// hall again, its hover at `point`.
    fn hall_again(&mut self, t: u32, open: &mut Open<'a>, point: [i32; 2]) {
        open.build = None;
        open.popup = false;
        open.hall.hover(
            (open.kit.kingdom, point),
            &open.facts.facts(),
            self.opening.texts,
        );
        self.line("top", String::from("hall"));
        self.changed(t);
    }

    /// The hall's end at `t` without a build (`town_hall_run`'s end): the town screen refreshed,
    /// the town list updated and the screen refreshed again (each draw steps the pieces); the
    /// town's hover at the mouse where it moved since the town's last ([`Self::hover_moved`]).
    fn end_hall(&mut self, t: u32) {
        self.close_hall(t);
        self.draw_view();
        self.hover_moved(t);
    }

    /// The town's hover at the mouse at `t` when it moved since the town's last hover (the town
    /// again the topmost: `hall-exit`'s Exit clicked at (772, 576) leaves the status bar empty;
    /// Enter, Escape and a build's show end leave the click's text where the mouse stayed or
    /// moved over nothing with a text).
    pub(super) fn hover_moved(&mut self, t: u32) {
        if self.pointer != self.seen {
            self.mouse_over(t, self.pointer);
        }
    }

    /// The hall closed at `t`: the town the topmost, the screen refreshed (`town_screen_refresh`
    /// 0x5D5410); the next opening asks its facts again.
    fn close_hall(&mut self, t: u32) {
        self.hall = None;
        self.hall_facts = None;
        self.line("top", String::from("town"));
        self.draw_view();
        self.changed(t);
    }

    /// Build's click at `t` on `built`'s dialog (`build_dialog_run`, `town_hall_run`'s end,
    /// `town_screen_show_build`): the hall closed and the screen refreshed; the view drawn and
    /// shown (the show's first draw); the build's visit's steps the host gave (E24 M7 T7c1,
    /// [`Self::build_visit`]) shown over it, the show begun at the last one's close, else at once
    /// ([`Self::begin_show`]) over the rectangle of the building shown (`town_build`'s return:
    /// [`Self::shown_of`]).
    fn build(&mut self, t: u32, built: u8, kit: HallKit<'a>) -> Result<(), Unmodelled> {
        self.close_hall(t);
        self.show_build(t, built, kit.sizes, false)
    }

    /// The ship (20) built at `t` by the Shipyard's boat dialog's Build (E24 M7 T6e1, design-m7
    /// §7.65: `town_screen_proc` 0x5D37AE, `town_screen_show_build` with 20 after `create_boat`):
    /// its show over the facts after it as a hall's build's ([`Self::show_build`]), the town's
    /// Exit set aside until the show's end (0x200/5 with 0x4008 at the Shipyard's click, cleared
    /// by the show, 0x5D6E71: the timeline's Exit's state 14 while the town is the topmost again,
    /// its drawing unchanged); the hall's sizes the opening's.
    ///
    /// # Errors
    /// No facts after it, no hall's art given, or no ship's piece.
    pub(super) fn ship_show(&mut self, t: u32) -> Result<(), Unmodelled> {
        let kit = self.opening.hall.ok_or_else(|| Unmodelled {
            at: t,
            what: String::from("the ship's show without the hall's art"),
            window: None,
        })?;
        self.line(&format!("item {}", id::EXIT), String::from(EXIT_ASIDE));
        self.show_build(t, SHIP, kit.sizes, true)
    }

    /// The tavern's hire at `t` (E24 M7 T6e2, design-m7 §7.69: `town_tavern_click` 0x5D82FA to
    /// 0x5D843C after the dialog's Recruit): the facts after it taken (the host's, the hired hero
    /// the visitor: `town_tavern_hire`), the town screen refreshed unseen and the lower bar's old
    /// picture kept, `buildtwn` started, then the bar's rectangle dissolved toward the new bars in
    /// eight steps of 33 ms (the panel the facts after it from the first step, [`Self::taken`]);
    /// at its end `wait_for_sample` ([`Self::sample_waits`]) and the hired hero's `town_visit_buildings`
    /// (its steps the host's, [`Self::build_visit`]; recorded, `tavern-hire-visit`, E24 M7 T9).
    ///
    /// # Errors
    /// No facts after it.
    pub(super) fn hire_show(&mut self, t: u32) -> Result<(), Unmodelled> {
        let next = self.after.pop_front().ok_or_else(|| Unmodelled {
            at: t,
            what: String::from("a tavern's hire without the facts after it"),
            window: None,
        })?;
        self.swap_in(next);
        self.draw_view();
        // The split mode ends with it (+0x1C4, 0x5D83DE), the selection stays (T6E-2).
        if core::mem::take(&mut self.split) {
            self.line("split", String::from("0"));
        }
        self.started.push(String::from(BUILD_SAMPLE));
        self.show = Some(Show {
            at: t,
            building: TAVERN,
            rect: HIRE_RECT,
            step: HIRE_MS,
            before: self.drawn.clone(),
            ship: false,
            hire: Some(false),
            waits: None,
        });
        Ok(())
    }

    /// `built`'s show begun at `t` (`town_screen_show_build`), the hall's sizes `sizes`, `ship`
    /// the Shipyard's (no hall's end after it; Exit's state back at its end).
    fn show_build(
        &mut self,
        t: u32,
        built: u8,
        sizes: &BTreeMap<String, [i32; 2]>,
        ship: bool,
    ) -> Result<(), Unmodelled> {
        let building = self.shown_of(built);
        self.draw_view();
        let before = self.drawn.clone();
        let next = self.after.pop_front().ok_or_else(|| Unmodelled {
            at: t,
            what: String::from("a build without the facts after it"),
            window: None,
        })?;
        let faction = self.opening.town.facts.faction;
        let union = UNION_FACTIONS.contains(&faction) && HALLS.contains(&building);
        let rect = self.rect_of(sizes, building).ok_or_else(|| Unmodelled {
            at: t,
            what: format!("the show of the building {building} without its piece"),
            window: None,
        })?;
        let companion = union.then(|| self.rect_of(sizes, building + COMPANION));
        let (rect, step) = match companion.flatten() {
            Some(other) => (
                [
                    rect[0].min(other[0]),
                    rect[1].min(other[1]),
                    rect[2].max(other[2]),
                    rect[3].max(other[3]),
                ],
                UNION_MS,
            ),
            None => (rect, DISSOLVE_MS),
        };
        let show = Show {
            at: t,
            building,
            rect,
            step,
            before,
            ship,
            hire: None,
            waits: None,
        };
        let built = Built { show, built, next };
        let steps = core::mem::take(&mut self.build_visit);
        if steps.is_empty() {
            self.begin_show(t, built);
        } else {
            self.visit = steps.into();
            self.built = Some(built);
            self.visit_next(t);
        }
        Ok(())
    }

    /// The show `built` begun at `t`, after its visit (`town_screen_show_build`'s steps 2 and 3,
    /// E24 M7 T7c1: recorded, `hall-build-scholars`' and `-stables`' shown flags and second draw at
    /// the visit's last close): the facts after the build taken (`town_build_effects` 0x5BEDE0:
    /// the host's, the view's pieces kept, their counters, with their shown flags by the new
    /// standing set, the click map the new one's; the panel takes them at the show's end), the
    /// Dungeon's Vortex's counter ten on for its fifth guild; the view drawn again unseen; the
    /// dissolve's steps counted from `t`.
    pub(super) fn begin_show(&mut self, t: u32, built: Built<'a>) {
        let Built {
            mut show,
            built,
            next,
        } = built;
        self.swap_in(next);
        if self.opening.town.facts.faction == DUNGEON
            && built == GUILD_5
            && self.opening.town.buildings.standing.contains(&VORTEX)
            && let Some(vortex) = self
                .opening
                .town
                .view
                .pieces
                .iter_mut()
                .find(|p| p.building == VORTEX)
        {
            vortex.counter += VORTEX_STEP;
        }
        self.draw_view();
        // Its sample after the second draw, as the dissolve begins (0x5D6D35, 0x5D6E19); after the
        // flash the show waits for its end ([`Self::sample_waits`], 0x5D6E6A).
        self.started.push(String::from(BUILD_SAMPLE));
        show.at = t;
        self.show = Some(show);
    }

    /// The building a build of `built` shows (`town_build` 0x5BE930's return, 0x5BEA82): an
    /// upgraded dwelling's upgraded horde where its base horde stands, else `built`.
    fn shown_of(&self, built: u8) -> u8 {
        let town = &self.opening.town;
        if !UPGRADED.contains(&built) {
            return built;
        }
        let standing = town.buildings.standing;
        town.facts
            .creatures
            .hordes
            .iter()
            .find(|&&(horde, index)| {
                index == built - DWELLING
                    && horde
                        .checked_sub(1)
                        .is_some_and(|base| standing.contains(&base))
            })
            .map_or(built, |&(horde, _)| horde)
    }

    /// The rectangle of the piece of `building` (left, top, right, bottom: its place and its DEF's
    /// canvas), none without its piece or its size.
    fn rect_of(&self, sizes: &BTreeMap<String, [i32; 2]>, building: u8) -> Option<[i32; 4]> {
        let piece = self
            .opening
            .town
            .view
            .pieces
            .iter()
            .find(|p| p.building == building)?;
        let [w, h] = *sizes.get(&piece.def)?;
        Some([piece.x, piece.y, piece.x + w, piece.y + h])
    }

    /// The millisecond the show under way ends, its sample's end waited for (as heard so far:
    /// [`Self::focus`] may bring it forward); none without one.
    pub(super) fn show_end(&self) -> Option<u32> {
        let show = self.show.as_ref()?;
        let over = show.at + show.steps();
        let waits = || {
            let sound = (show.at, show.at + self.build_length?);
            let end = waits::end(&self.focus, Some(sound), over, WAIT_MS);
            Some(end.max(over))
        };
        Some(match show.waits {
            Some((_, end)) => end,
            None => waits().unwrap_or(over),
        })
    }

    /// The first millisecond from `next` on at which the build's show changes what shows (E24 M7
    /// T8b, K2: [`Screen::next_due`]): its dissolve's next step, from the dissolve's end the
    /// flash's next step (its last the outline's colour back), then its end once its sample ended
    /// (E24 M7 T9); none without a show.
    pub(super) fn show_due(&self, next: u32) -> Option<u32> {
        let show = self.show.as_ref()?;
        if let Some((_, end)) = show.waits {
            return Some(end.max(next));
        }
        let dissolve = DISSOLVE_STEPS * show.step;
        let since = next.saturating_sub(show.at).max(1);
        Some(
            show.at
                + if since <= dissolve {
                    since.div_ceil(show.step) * show.step
                } else {
                    // Past the last step only where a play came late: due at once.
                    let flash = (since - dissolve).div_ceil(FLASH_MS) * FLASH_MS;
                    (dissolve + flash).min(show.steps().max(since))
                },
        )
    }

    /// The millisecond `t` of a tavern's hire `show` (E24 M7 T6e2): each dissolve step shown, the
    /// panel the facts after it from the first; at the dissolve's end, its sample's waited for
    /// ([`Self::sample_waits`]), the hired hero's visit's steps (the host's, [`Self::build_visit`]), then the screen's procedure again
    /// (`town_screen_proc`'s refresh and 0x5D4217: the hover where the mouse is, the frame steps
    /// due).
    fn hire_clock(&mut self, t: u32, mut show: Show) {
        let since = t - show.at;
        let dissolve = DISSOLVE_STEPS * show.step;
        if since >= show.step && show.hire == Some(false) {
            show.hire = Some(true);
            self.taken += 1;
        }
        if since < dissolve {
            if since > 0 && since.is_multiple_of(show.step) {
                self.changed(t);
            }
            self.show = Some(show);
            return;
        }
        if let Some(show) = self.sample_waits(t, show) {
            self.show = Some(show);
            return;
        }
        // The hired hero's `town_visit_buildings` (0x5D846C): its boxes and level-ups first.
        let steps = core::mem::take(&mut self.build_visit);
        if !steps.is_empty() {
            self.visit = steps.into();
            self.hired = true;
            self.visit_next(t);
            return;
        }
        self.hire_end(t);
    }

    /// The tavern's click's end at `t`: the case's `town_screen_refresh` after `town_tavern_click`
    /// returns (the view drawn again), then 0x5D4217 (recorded, `tavern-hire` at 1 964: the hover
    /// at the mouse, the steps overdue run); after the hired hero's visit at its last step's close
    /// (T6E-8), where the visit's boxes took the mouse's messages, so no hover (recorded,
    /// `tavern-hire-visit`; as a build's visit's end: [`Self::visit_next`]).
    pub(super) fn hire_end(&mut self, t: u32) {
        self.draw_view();
        self.changed(t);
        if self.window_click {
            self.hover_moved(t);
        }
        self.step_due(t);
    }

    /// The millisecond `t` of the show `show` (after its inputs): the dissolve's steps shown; from its end the
    /// flash's steps (the building shown the hovered one, the outline's colour `game.pal`'s 128
    /// to 134, every piece drawn); then the restore (the colour back, every piece drawn), its
    /// sample's end waited for ([`Self::sample_waits`]: the building's outline in its own colour
    /// meanwhile) and the show's end ([`Self::show_ended`]).
    pub(super) fn show_clock(&mut self, t: u32, show: Show) {
        let since = t - show.at;
        let dissolve = DISSOLVE_STEPS * show.step;
        if show.hire.is_some() {
            return self.hire_clock(t, show);
        }
        if show.waits.is_some() {
            return self.build_end(t, show);
        }
        let flash = since.saturating_sub(dissolve);
        let step = flash / FLASH_MS;
        if since < dissolve || !flash.is_multiple_of(FLASH_MS) {
            if since < dissolve && since > 0 && since.is_multiple_of(show.step) {
                self.changed(t);
            }
            self.show = Some(show);
            return;
        }
        if step == 0 {
            self.hovered = Some(show.building);
            self.line("hovered", format!("{}", show.building));
        }
        if step < FLASH_STEPS {
            self.flash = Some(FLASH_FIRST + u8::try_from(step).unwrap_or_default());
            self.draw_view();
            self.changed(t);
            self.show = Some(show);
            return;
        }
        // The flash's own end: the outline's colour back, every piece drawn (0x5D6A00 to
        // 0x5D6A70), the building still the hovered one; then the sample's end waited for.
        self.flash = None;
        self.draw_view();
        self.build_end(t, show);
    }

    /// The show `show`'s wait for its sample at `t`, its pictures over (`wait_for_sample`: 0x5D6E6A a
    /// build's after its flash, 0x5D843C a tavern's hire's after its dissolve): the show still under
    /// way until the sample's end, at most [`WAIT_MS`] from here; none once over, and at once
    /// without its length ([`Self::sample_heard`]).
    fn sample_waits(&mut self, t: u32, mut show: Show) -> Option<Show> {
        let sound = (show.at, show.at + self.build_length?);
        let wait =
            (show.waits).unwrap_or_else(|| (t, waits::end(&self.focus, Some(sound), t, WAIT_MS)));
        if waits::over(&self.focus, wait, t) {
            if waits::heard(&self.focus, sound, t).0 > t {
                self.cut(Vec::from([String::from(BUILD_SAMPLE)]));
            }
            return None;
        }
        // What the pictures' end left shown, once.
        if show.waits.replace(wait).is_none() {
            self.changed(t);
        }
        Some(show)
    }

    /// The build's show `show` from its flash's end on at `t`: its sample waited for, then the
    /// screen's refresh and what follows it.
    fn build_end(&mut self, t: u32, show: Show) {
        let ship = show.ship;
        if let Some(show) = self.sample_waits(t, show) {
            self.show = Some(show);
            return;
        }
        self.show_ended(t, ship);
    }

    /// A build's show ended at `t`, its sample done (`town_screen_show_build` from 0x5D6E79):
    /// nothing hovered, the screen refreshed, the list updated and the screen refreshed again
    /// (the panel the new facts'), the hover at the mouse and the frame steps due; `ship` the
    /// Shipyard's.
    fn show_ended(&mut self, t: u32, ship: bool) {
        self.hovered = None;
        self.line("hovered", String::from("-1"));
        self.draw_view();
        // The hall's end refreshes the screen again (`town_hall_run`); the Shipyard's case ends
        // with its Exit's state back (E24 M7 T6e1).
        if ship {
            self.line(&format!("item {}", id::EXIT), String::from(EXIT_BACK));
        } else {
            self.draw_view();
        }
        self.taken += 1;
        self.hover_moved(t);
        self.changed(t);
        self.step_due(t);
    }
}

#[cfg(test)]
mod tests;
