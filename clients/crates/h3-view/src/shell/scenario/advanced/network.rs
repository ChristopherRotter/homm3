//! The advanced options of a network game (E24 M8 T7d, *provisional*;
//! `docs/epics/E24-design-m8.md` §8.40, §8.47): the hot seat's rows over the records the server
//! told ([`Advanced::told`]), a human record a held slot. A press is tried on a copy
//! ([`Advanced::tried`]); what it changes is asked of the server and shows with the setup at once
//! (E24 M8 T7e: `super::super::network`).
//!
//! - **The host** gives the colours by the flags (`hot_seat_colour_cycle` 0x577AE0 as in the hot
//!   seat; the client's exchange, CLT-Q94), sets every handicap, a computer's town and bonus, its
//!   own town, hero and bonus, and the duration.
//! - **A guest** sets its own record's town, hero and bonus (`scenario_town_choosable` 0x58CEB0,
//!   `scenario_hero_choosable` 0x58CFB0, the bonus's arrows 0x58DD48); no flag highlights
//!   (0x58821D), its handicaps take no press (0x581737), the duration's bar is dimmed (0x58138A).

use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_ui::ui::Shown;

use super::super::network::Change;
use super::{
    Advanced, BONUS_RIGHT, DURATION, HANDICAP, Human, Map, Record, UNLIMITED, flag_of, text_at,
};

/// The setup's records as the options show them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::shell::scenario) struct Seated {
    /// Each held slot's name and record, in the slots' order.
    pub humans: Vec<(String, Record)>,
    /// Their slots.
    pub slots: Vec<u8>,
    /// This player's among them.
    pub mine: Option<usize>,
    /// Whether this player is the host.
    pub host: bool,
    /// The computers' records, by colour.
    pub computers: [Record; 8],
    /// The turn's duration.
    pub duration: u8,
}

/// Whose rows this player may change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Net {
    /// The human records' slots.
    slots: Vec<u8>,
    /// This player's human record.
    pub mine: Option<usize>,
    /// Whether this player is the host.
    pub host: bool,
}

/// What a press would change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::shell::scenario) struct Tried {
    /// The held slots' colours after a flag's press; empty for another.
    pub colours: Vec<(u8, Option<u8>)>,
    /// The changes of the row's colour.
    pub changes: Vec<(u8, Change)>,
}

/// Whether item `id` is a button of a colour's row: a handicap, an arrow or a flag.
pub(in crate::shell::scenario) const fn owns_row(id: u16) -> bool {
    matches!(id, HANDICAP..=270)
}

impl Advanced {
    /// The options in a network game: no records before the first setup.
    pub(in crate::shell::scenario) fn networked(mut self) -> Self {
        self.net = Some(Net::default());
        self.humans.clear();
        self
    }

    /// Whether they are a network game's guest's.
    pub(super) const fn guest(&self) -> bool {
        matches!(self.net, Some(Net { host: false, .. }))
    }

    /// Whether this player may change colour `c`'s row in a network game: its own record's, or a
    /// computer's as the host; every one in another game.
    pub(super) fn may_change(&self, c: u8) -> bool {
        self.net.as_ref().is_none_or(|net| {
            let holder = self.humans.iter().position(|h| h.record.colour == Some(c));
            holder.map_or(net.host, |h| Some(h) == net.mine)
        })
    }

    /// The setup's records taken ([`Seated`]), the duration's bar where the mouse does not hold it.
    pub(in crate::shell::scenario) fn told(&mut self, seated: &Seated) {
        self.net = Some(Net {
            slots: seated.slots.clone(),
            mine: seated.mine,
            host: seated.host,
        });
        let human = |(name, record): &(String, Record)| Human {
            name: name.clone(),
            record: *record,
        };
        self.humans = seated.humans.iter().map(human).collect();
        self.computers = seated.computers;
        if !self.bar.held() {
            self.duration = seated.duration.min(UNLIMITED);
            self.bar.set_value(i32::from(self.duration));
        }
    }

    /// The rows over the same map after new records: the names, the arrows, the captions and the
    /// duration's text.
    pub(in crate::shell::scenario) fn redrawn(&mut self, map: &Map, shown: &mut Shown) {
        self.set_names(shown);
        self.refresh(&map.seats, shown);
        let duration = text_at(&self.texts.durations, usize::from(self.duration));
        shown.texts.insert(DURATION, duration);
    }

    /// What the click of item `id` would change of the setup `seated` over `map` (the original's
    /// host and guests do it at once and send it): none where it changes nothing here (a guest's
    /// flag or handicap, another player's row).
    pub(in crate::shell::scenario) fn tried(
        &mut self,
        id: u16,
        map: &Map,
        seated: &Seated,
    ) -> Option<Tried> {
        let mut trial = self.clone();
        trial.told(seated);
        let mut shown = Shown::default();
        if let Some(c) = flag_of(id) {
            if !seated.host {
                return None;
            }
            trial.flag_click(c, map, &mut shown);
            // (The cycle's memory, the original's profile's.)
            (self.pressed, self.kept) = (trial.pressed, trial.kept);
            let colours = trial.humans.iter().map(|h| h.record.colour);
            return Some(Tried {
                colours: seated.slots.iter().copied().zip(colours).collect(),
                changes: Vec::new(),
            });
        }
        let c = u8::try_from(id.saturating_sub(HANDICAP) % 8).unwrap_or(0);
        let changes_it = trial.may_change(c);
        let own = if id < HANDICAP + 8 {
            seated.host
        } else {
            changes_it
        };
        if !own || id > BONUS_RIGHT + 7 {
            return None;
        }
        let before = trial.record(c);
        // (A resource under a shown Random town goes to Random as the row draws: from there.)
        trial.refresh(&map.seats, &mut shown);
        trial.click(id, map, &mut shown);
        let after = trial.record(c);
        let mut changes = Vec::new();
        let mut hero = before.hero;
        if after.town != before.town {
            changes.push((c, Change::Town(after.town)));
            hero = None;
        }
        if after.hero != hero {
            changes.push((c, Change::Hero(after.hero)));
        }
        // (Not another player's, whose handicap alone the host changes.)
        if changes_it && after.bonus != before.bonus {
            changes.push((c, Change::Bonus(after.bonus)));
        }
        if after.handicap != before.handicap {
            changes.push((c, Change::Handicap(after.handicap)));
        }
        Some(Tried {
            colours: Vec::new(),
            changes,
        })
    }

    /// Whether the handicaps' captions follow their records: a network game's (its records' own,
    /// `scenario_players_received` 0x58BB4A), the client's hot seat's (CLT-Q144 (b)).
    pub(super) fn captions_follow(&self) -> bool {
        self.net.is_some() || (self.hot_seat && self.bugs == Bugs::Fixed)
    }
}
