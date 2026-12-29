//! A right press on the adventure screen (E24 M6 T9, *provisional*;
//! `docs/epics/E24-design-m6.md` §6.58, [`crate::popup`]; every tile, the lists and the panels since
//! E24 L3, `docs/epics/E24-design-last.md` §9.30): what lies under the mouse tells while the button
//! is held.
//!
//! The original (`tile_click_path` 0x40A5D0's right branch, `panel_right_click` 0x402E70,
//! `dialog_show_held` 0x530D30, `popup_run_held` 0x602A40): on any player's turn, the popup shown
//! with the mouse hidden, the tick alone run under it (the palettes' clock), until the right
//! button's release or the left button's press or release, which does nothing more; every other
//! message is dropped.
//!
//! Its box is a recording's ([`super::Start::popups`]) or asked of the host
//! ([`Loop::popup_asked`]), the map standing still under it as under any box ([`Told::Popup`]),
//! nothing drawn until a server's answer came.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_ui::message::{MessageBox, Open, Outcome};
use h3_ui::ui::{Dialog, Shown};

use crate::hover::{COUNT, GARRISON, MONSTER, Tile};
use crate::live::{HERO_CLASS, TOWN_CLASS};
use crate::panels::id;
use crate::popup::text::Help;
use crate::popup::{Popup, PopupAsked, PopupOf, Stand, TileOf, TownOf, pictures};

use super::{Action, Boxed, DEFAULT_CURSOR, Loop, Told, Unplayable, key_name};
use crate::levels;

impl Loop {
    /// The popup asked of the host, in play with [`crate::reach::Hosted::popups`], until the host
    /// gave it ([`Loop::give_popup`]) or the button was released.
    #[must_use]
    pub const fn popup_asked(&self) -> Option<PopupAsked> {
        self.popup_asked
    }

    /// The popup asked at [`Popup::asked`] given by the host.
    pub fn give_popup(&mut self, popup: Popup) {
        if self.popup_asked.is_some_and(|a| a.at == popup.asked) {
            self.popup_asked = None;
        }
        Arc::make_mut(&mut self.popups).push(popup);
    }

    /// A right press at `t`: the popup of what lies under the mouse; nothing where the original
    /// shows none ([`Loop::popup_of`]).
    pub(super) fn popup(&mut self, t: u32) -> Result<(), Unplayable> {
        let Some((stand, of)) = self.popup_of(self.pointer) else {
            return Ok(());
        };
        if !self.ask_popup(t, stand, of)? {
            return Ok(());
        }
        let before = [self.cursor.kind, self.cursor.frame];
        if is_text(of) {
            self.set_cursor(DEFAULT_CURSOR, 0);
        }
        self.cursor.shown = false;
        self.boxed = Some(Boxed {
            told: Told::Popup(t),
            open: Open::new(MessageBox {
                dialog: Dialog {
                    place: [0, 0],
                    shadow: None,
                    items: Vec::new(),
                },
                shown: Shown::default(),
            }),
            cursor: before,
            deadline: None,
            learns: false,
        });
        self.popup_step(t);
        Ok(())
    }

    /// The popup `of` standing at `stand` a right press at `t` shows: one known, or asked of the
    /// host. Whether one shows (none where nothing was laid out).
    fn ask_popup(&mut self, t: u32, stand: Stand, of: PopupOf) -> Result<bool, Unplayable> {
        match self.popups.iter().find(|p| p.asked == t) {
            Some(popup) => Ok(popup.laid.is_some()),
            None if self.host.as_ref().is_some_and(|h| h.popups) => {
                self.popup_asked = Some(PopupAsked {
                    at: t,
                    stand,
                    selected: (self.selected_hero())
                        .and_then(|place| self.map_hero(place))
                        .and_then(|j| self.record_index(j)),
                    of,
                });
                Ok(true)
            }
            None => self
                .unbuilt(Unplayable::OverView(self.pointer))
                .map(|()| false),
        }
    }

    /// What a right press at `point` shows, and where: over the view its tile's
    /// ([`Loop::tile_popup`]), else the panels' item's ([`Loop::panel_popup`]).
    #[must_use]
    pub fn popup_of(&self, point: [i32; 2]) -> Option<(Stand, PopupOf)> {
        if self.rules.over_view(point) {
            let stand = Stand::Cell(self.rules.column_at(point));
            return self.tile_popup(point).map(|of| (stand, of));
        }
        self.panel_popup(point)
    }

    /// Whose popup a right press on the view at `point` shows (`tile_click_path` 0x40A703 to
    /// 0x40A85C): nothing past the map's edge (0x40A610); on a tile the viewer has not explored that text; else the
    /// selected hero's at the view's middle on its own player's turn (lifted off its tile), a
    /// hero's, a wandering monster's, a town's or a garrison's on any tile of its class, and every
    /// other tile's text.
    fn tile_popup(&self, point: [i32; 2]) -> Option<PopupOf> {
        let hover = self.hover.as_ref()?;
        let tile = self.rules.tile_at(self.view, point);
        let selected = self.selection();
        let now = hover.current(tile, selected)?;
        if !hover.explored(tile) {
            return Some(PopupOf::Tile(TileOf::Unexplored));
        }
        let middle = self.rules.column_at(point) == self.rules.middle;
        if let Some(s) = selected.filter(|s| s.lifted && middle && !self.drawn.waiting) {
            return Some(PopupOf::Hero(s.id));
        }
        match now {
            Tile {
                class: HERO_CLASS,
                hero,
                ..
            } => hero.map(PopupOf::Hero),
            Tile {
                class: MONSTER,
                subclass,
                word,
                ..
            } => word.map(|word| PopupOf::Monster {
                tile,
                creature: subclass,
                count: word & COUNT,
            }),
            Tile {
                class: TOWN_CLASS,
                object,
                ..
            } => object.map(|object| PopupOf::Town(TownOf::Map(object))),
            Tile {
                class: GARRISON,
                object,
                ..
            } => object.map(PopupOf::Garrison),
            _ => (hover.hint_place(tile, middle, selected))
                .map(|(tile, at)| PopupOf::Tile(TileOf::Tile(tile, at))),
        }
    }

    /// What a right press on the panels at `point` shows (`panel_right_click` 0x402E70, then
    /// `adventure_click` 0x4097E0's end): the status window's text over its items, the resource
    /// bar's item's, else the dialog's item's: a hero's quick view on its row's portrait, a town's
    /// on its picture, each beside its row, nothing on a slot without one; every other item's
    /// text, a disabled button's too; nothing over the status bar, whose edit takes the press.
    fn panel_popup(&self, point: [i32; 2]) -> Option<(Stand, PopupOf)> {
        let panels = &self.rules.panels;
        let help = |help| Some((Stand::Cell([0; 2]), PopupOf::Help(help)));
        if self.kingdom.status.is_some() && panels.in_status(point) {
            return help(Help::StatusWindow);
        }
        if let Some(pair) = panels.in_bar(point) {
            return help(Help::Item(pair));
        }
        let item = panels.at(point, |item| self.takes_right(item))?;
        // A row's popup stands beside its middle (its item's top and half its height).
        let row = |item| {
            let area = panels.area(item);
            area.map(|[_, top, _, bottom]| Stand::Row(top + (bottom - top) / 2))
        };
        let [heroes_top, towns_top] = self.kingdom.tops;
        let place = |first: u16, top: usize| top.saturating_add(usize::from(item - first));
        match item {
            i if (id::FRAMES..id::FRAMES + 5).contains(&i) => {
                let place = place(id::FRAMES, heroes_top);
                let hero = (self.map_hero(place)).and_then(|j| self.record_index(j))?;
                row(item).map(|stand| (stand, PopupOf::Hero(hero)))
            }
            i if (id::TOWN_PICTURES..id::TOWN_PICTURES + 5).contains(&i) => {
                let place = place(id::TOWN_PICTURES, towns_top);
                let chosen = self.chosen.towns.get(place).and_then(Option::as_ref);
                let town = TownOf::Listed(place, chosen.map(|chosen| chosen.at));
                row(item).map(|stand| (stand, PopupOf::Town(town)))
            }
            i if (id::MOVEMENT..id::MOVEMENT + 10).contains(&i) => help(Help::Item(14)),
            30 => help(Help::Item(15)),
            31 => help(Help::Item(16)),
            1..=14 => help(Help::Item(u8::try_from(item - 1).unwrap_or_default())),
            _ => None,
        }
    }

    /// Whether the dialog's item `item` takes a right press (the items' message handlers, 0x44FF60,
    /// 0x456190, 0x4EA810: bit 2 of its state, never the disabled bit 8): each but a list's
    /// picture and bars in a slot without a hero or a town.
    fn takes_right(&self, item: u16) -> bool {
        let [heroes_top, towns_top] = self.kingdom.tops;
        match item {
            i if (id::PORTRAITS..id::PORTRAITS + 15).contains(&i) => {
                heroes_top.saturating_add(usize::from((i - id::PORTRAITS) % 5))
                    < self.kingdom.heroes.len()
            }
            i if (id::TOWN_PICTURES..id::TOWN_PICTURES + 5).contains(&i) => {
                towns_top.saturating_add(usize::from(i - id::TOWN_PICTURES))
                    < self.kingdom.towns.len()
            }
            _ => true,
        }
    }

    /// Whether a popup is held over the map.
    pub(super) fn popup_held(&self) -> bool {
        (self.boxed.as_ref()).is_some_and(|b| matches!(b.told, Told::Popup(_)))
    }

    /// The popup asked at `asked` as given by `t`: its box, or none laid out; none before.
    fn given(&self, asked: u32, t: u32) -> Option<Option<Arc<MessageBox>>> {
        let given = (self.popups.iter()).find(|p| p.asked == asked && p.at <= t);
        given.map(|p| p.laid.clone())
    }

    /// A held popup's turn at `t`: its box drawn once the host gave it, a box's own
    /// popup over it. Whether the popup is gone, none laid out.
    pub(super) fn popup_step(&mut self, t: u32) -> bool {
        if let Some(laid) = self.describing.and_then(|(asked, _)| self.given(asked, t)) {
            if laid.is_none() {
                self.described_gone();
            }
            self.drawn.described = laid;
        }
        let Some(Told::Popup(asked)) = self.boxed.as_ref().map(|b| &b.told) else {
            return false;
        };
        let given = self.given(*asked, t);
        let gone = given == Some(None);
        if let Some(laid) = given {
            self.drawn.message = laid;
        }
        gone
    }

    /// An action under a held popup: the mouse's point read, the popup gone at the right button's
    /// release, a left press or a left release, which does nothing more.
    pub(super) fn popup_act(
        &mut self,
        t: u32,
        action: Action,
        fresh: bool,
    ) -> Result<(), Unplayable> {
        if let Some(at) = action.point().filter(|_| fresh) {
            self.pointer = at;
        }
        if ends_hold(action) {
            self.close_box(t, 0)
        } else {
            Ok(())
        }
    }

    /// What a right press on the open box holds (E24 L3): over a level-up's dialog the description of
    /// the offer there at the level it reaches (`level_up_dialog_proc` 0x4F9780's subtype 14 on 2010 to
    /// 2013), over another box its picture's ([`pictures`]); nothing while the mouse holds a button.
    fn box_popup(&self) -> Option<PopupOf> {
        let boxed = self.boxed.as_ref().filter(|b| !b.open.holds_mouse())?;
        let message = &boxed.open.message;
        if let Told::Level(leveling) = &boxed.told {
            let offer = levels::offer_at(message, self.pointer)?;
            return leveling.open.offers.get(offer).copied().map(PopupOf::Skill);
        }
        let (def, frame) = message.picture_at(self.pointer)?;
        pictures::kind(&self.rules.finds, def, frame).map(|(k, s)| PopupOf::Picture(k, s))
    }

    /// A right press over an open box (E24 L3, [`Loop::box_popup`]): its text held over the box, the
    /// mouse hidden, until the right button's release or the left button's press or release, which
    /// does nothing more; every other message dropped meanwhile. Whether the action was the text's.
    pub(super) fn described_act(
        &mut self,
        t: u32,
        action: Action,
        fresh: bool,
    ) -> Result<bool, Unplayable> {
        if self.describing.is_none() {
            let of = (action == Action::RightPress).then(|| self.box_popup());
            let Some(of) = of.flatten() else {
                return Ok(false);
            };
            if self.ask_popup(t, Stand::Cell([0; 2]), of)? {
                self.describing = Some((t, [self.cursor.kind, self.cursor.frame]));
                self.set_cursor(DEFAULT_CURSOR, 0);
                self.cursor.shown = false;
                self.popup_step(t);
            }
            return Ok(true);
        }
        if let Some(at) = action.point().filter(|_| fresh) {
            self.pointer = at;
        }
        if ends_hold(action) {
            self.described_gone();
        } else if let Action::BoxKeyUp(key) = action
            && let Some(boxed) = self.boxed.as_mut()
            && boxed.open.let_go(Some(key_name(key))) == Outcome::Changed
        {
            // A key held as the text opened: the button it holds goes up without its click (CLT-Q39).
            self.drawn.message = Some(Arc::new(boxed.open.message.clone()));
        }
        Ok(true)
    }

    /// The text over a box gone: the mouse shown again where it is, the box's cursor again.
    pub(super) fn described_gone(&mut self) {
        self.popup_asked = None;
        let now = [self.cursor.kind, self.cursor.frame];
        let before = self.describing.take().map_or(now, |(_, before)| before);
        [self.cursor.kind, self.cursor.frame] = before;
        self.drawn.described = None;
        self.cursor.shown = true;
        self.cursor.at = self.rules.drawn_at(self.pointer);
    }

    /// The popup gone: the mouse shown again where it is (`mouse_show` 0x50D5B0), what lies under
    /// it looked at when it left its tile meanwhile (recorded: `popup-map` at 700).
    pub(super) fn popup_gone(&mut self) {
        self.popup_asked = None;
        self.cursor.shown = true;
        self.cursor.at = self.rules.drawn_at(self.pointer);
        self.moved();
    }
}

/// Whether the popup `of` is a text's box, which sets the default cursor under the mouse until it
/// goes (`message_box_build` 0x4F6990, style 4 too; recorded, `popup-visits-a`); a quick view leaves
/// the cursor's type.
const fn is_text(of: PopupOf) -> bool {
    matches!(
        of,
        PopupOf::Tile(_) | PopupOf::Help(_) | PopupOf::Skill(_) | PopupOf::Picture(..)
    )
}

/// Whether `action` ends a held popup (`popup_run_held` 0x602A40: the right button's release, the
/// left button's press or release).
const fn ends_hold(action: Action) -> bool {
    matches!(
        action,
        Action::RightRelease | Action::Click(_) | Action::Press(_) | Action::Release(_)
    )
}
