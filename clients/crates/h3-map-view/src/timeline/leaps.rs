//! A hero put on another tile at once (`hero_relocate` 0x41D930): Town Portal's and Dimension Door's
//! landings (E24 M6 T5d2b1, `docs/epics/E24-design-m6.md` §6.25) and since E24 L1
//! (`docs/epics/E24-design-last.md` §9.17) the jump of the viewer's own hero through a monolith, a
//! Subterranean Gate or a Whirlpool, at the end of its visit there.
//!
//! - **What a teleporter calls** (`visit_monolith_one_way` 0x4A8230, `visit_monolith_two_way`
//!   0x4A8390, `visit_subterranean_gate` 0x4AA35E, `visit_whirlpool` 0x4A95A5): `hero_relocate` with
//!   the exit's tile and 0, 1, 0, as Town Portal's, the sound `telptout.wav` for a monolith and none
//!   for the other two. So the drawing is the spell's: [`Loop::depart`], [`Loop::alight`],
//!   [`Loop::alighted`].
//! - **Where the hero comes out** is the engine's telling (`HeroTeleported`,
//!   [`super::Took::leaps`]), with the tiles its scouting shows there, shown before the dissolve (0x41DBE7
//!   before 0x41DC37): the visit's own reveal ([`super::Move::revealed`]'s last), else the jump's
//!   ([`Leap::revealed`]).
//! - **The wait for the sound** (`wait_for_sample` at 0x41DC66) stands on the length the host tells
//!   ([`crate::reach::Hosted::leaps`]).

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;

use super::given::Leap;
use super::sounding::Sample;
use super::{Action, CURSOR_TYPE, Dissolving, Draw, Gain, Hero, Loop, Then, Unplayable};
use crate::casts::{TOWN_PORTAL, sound};

/// The monoliths' classes (a one-way's entrance and exit, a two-way): their jump sounds.
const MONOLITHS: core::ops::RangeInclusive<u32> = 43..=45;

/// The screen as a relocation leaves it: the view the dissolve starts from and, where the level
/// changes, the whole one before it ([`super::Dissolve::from`]).
pub(super) type Departed = (Arc<Draw>, Option<Arc<Draw>>);

impl Loop {
    /// How long a monolith's sound is heard in play from `t` on, ms
    /// ([`crate::reach::Hosted::leaps`]): none where it is not, or the program waits for no sound.
    pub fn leap_heard(&mut self, t: u32, length: Option<u32>) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).leaps.push((t, length));
    }

    /// The jump `leap` at the end of find `find`'s visit at `t`: the hero put back and lifted with
    /// the view on it (`hero_select` with 0, 0, 1), its sound, then its landing
    /// ([`Loop::depart`], [`Loop::alight`]) with the tiles the visit shows; its end at the
    /// dissolve's ([`Loop::leapt`]).
    pub(super) fn leap(&mut self, t: u32, find: usize, leap: &Leap) {
        self.lift(t, true);
        self.draw(t);
        let at = self
            .finds
            .get(find)
            .map(|f| [f.at.x, f.at.y, f.at.z].map(i32::from));
        let from = (self.hover.as_ref().zip(at)).and_then(|(hover, at)| hover.laid(at));
        if from.is_some_and(|tile| MONOLITHS.contains(&tile.class)) {
            self.leap_sound(t);
        }
        let departed = self.depart(t, leap.to);
        let tiles = self.owed_tiles();
        self.explore(&tiles);
        self.explore(&leap.revealed);
        self.sight(&leap.sighted);
        self.alight(t, departed, Then::Leapt(find));
    }

    /// A monolith's sound played at `t` (the landing spells' own), its end kept for
    /// the wait where the host tells its length.
    fn leap_sound(&mut self, t: u32) {
        let name = sound(&self.rules.cast, TOWN_PORTAL).map(String::from);
        if let Some((effects, name)) = self.sound.as_mut().zip(name.as_ref()) {
            effects.effect(t, name);
        }
        let told = self.host.as_ref().and_then(|h| {
            let mut told = h.leaps.iter().rev();
            told.find(|(at, _)| *at <= t)
                .and_then(|&(_, length)| length)
        });
        self.sample = told
            .zip(name)
            .map(|(length, name)| Sample::begun(name, t, length));
    }

    /// The jump of find `find`'s visit over at `t` (after its dissolve and its sound): the landing's
    /// tail, then the visit's end ([`Loop::found_end`]) and the actions given meanwhile.
    pub(super) fn leapt(
        &mut self,
        t: u32,
        find: usize,
        queued: Vec<Action>,
    ) -> Result<(), Unplayable> {
        self.alighted(t);
        // After a battle on the exit the visit from beside left it hidden.
        self.cursor.shown = true;
        let ended = self.found_end(t, find);
        ended.and_then(|()| self.resume(t, queued))
    }

    /// The hero off for the tile `to` at `t`: `path_cancel` (move hero disabled, a shown path
    /// cleared, the view drawn and shown), then its tile and the view's corner there.
    pub(super) fn depart(&mut self, t: u32, to: Pos) -> Departed {
        self.path.clear();
        self.aim(None);
        self.buttons.move_hero = false;
        self.draw(t);
        let mut before = Arc::new(self.drawn.clone());
        let from = (to.z != self.view.z).then(|| {
            let from = Arc::clone(&before);
            Arc::make_mut(&mut before).view.z = to.z;
            from
        });
        self.hero = self.hero.map(|h| Hero { at: to, ..h });
        self.centre();
        (before, from)
    }

    /// The hero drawn on the tile it was put on: `adventure_full_update` with 0, 0 into the back
    /// buffer, only the view's rectangle shown, dissolved from the screen it departed; `then` after it.
    pub(super) fn alight(&mut self, t: u32, (before, from): Departed, then: Then) {
        self.walked = true;
        self.draw_lists();
        self.choose(t, true);
        self.draw_minimap();
        self.draw(t);
        let [x, y, w, h] = self.rules.cast.relocate.map(i64::from);
        self.dissolve_over(
            t,
            Dissolving {
                start: t,
                before,
                shown: self.cursor.shown,
                from,
                rect: [x, y, x + w, y + h],
                step_ms: self.rules.cast.dissolve_ms,
                queued: Vec::new(),
                gain: Gain::default(),
                holds: false,
                then,
            },
        );
    }

    /// The landing's tail after its dissolve and its sound's wait: the ambient sounds around the
    /// view's middle and the terrain's music when it differs; the minimap; the view's objects' step
    /// when due; the mouse-over done again where the mouse is.
    pub(super) fn alighted(&mut self, t: u32) {
        let middle = self.middle();
        if let (Some(sound), Some(hero)) = (&mut self.sound, self.hero) {
            sound.select(t, middle, hero.at, true);
        }
        self.draw_minimap();
        self.step_objects(t);
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        self.column = None;
        self.moved();
    }
}
