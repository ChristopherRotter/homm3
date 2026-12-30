//! A game in setup in its load mode (E24 M8, the second look, v168;
//! `docs/epics/E24-design-m8.md` §8.63): the original's scenario screen over its saved games
//! (`scenario_load` 0x4F0610), whose host's list holds saves in the maps' place.
//!
//! - **The selection** ([`Setup::may_select_save`], then [`Setup::select_save`]): the host names a
//!   save by its id and key, which its server alone can look up; the server's own summary takes the
//!   entry's place in the list, whatever the host's client wrote there, and is told to every slot
//!   (`SetupEntry`) with the map's heroes (`SetupHeroes`), the host's too: it may have no map file.
//! - **What is chosen**: who plays which colour, by the host's flags among the colours a human may
//!   play that have not lost, a computer's too; nothing else: difficulty, duration and records are
//!   the save's ([`Setup::given`]).
//! - **The colours** as the original gives them (`scenario_players_init` 0x584CBB's two passes;
//!   MCL-Q198 (a): by nobody's name or old seat): the save's humans' in colour order to the slots in
//!   the order they came, then the others. A newcomer takes the first free one of these alone
//!   (MCL-Q130 (b)), while the host shows the options the first free one in colour order (0x58A168).
//! - **Load** ([`Setup::load`]): the host's, with a save selected and two slots with a colour; the
//!   host's own slot needs none (the original skips a new game's 531). A save's human whose colour
//!   nobody took is the computer's, with no word (MCL-Q199 (a)), as the state's rows show before.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use super::{Bounds, Setup, named, summary_fits};
use crate::session::{ConnId, Outbound, reply};
use crate::wire::save::{SavedGame, SavedSeat, is_save_name};
use crate::wire::setup::{
    DIFFICULTIES, FACTIONS, HANDICAPS, MapSummary, PLAYER_CHARS, SLOTS, SetupCause, SetupHeroes,
    SetupRecord,
};
use crate::wire::{Refusal, ServerMessage};

/// Whether `entry` is one a list of the load mode (`load`) or of a new game's takes: with a saved
/// game or without one, every field within its bound.
pub(super) fn entry_fits(entry: &MapSummary, (load, bounds): (bool, &Bounds)) -> bool {
    let save = match &entry.save {
        Some(save) => load && saved_fits(save, bounds),
        None => !load,
    };
    save && summary_fits(entry)
}

/// Whether `save` keeps every field within its bound ([`SavedGame`]'s).
fn saved_fits(save: &SavedGame, bounds: &Bounds) -> bool {
    let seat = |seat: &SavedSeat| {
        let record = &seat.record;
        (seat.name.is_empty() || named(&seat.name, PLAYER_CHARS))
            && record.town.is_none_or(|f| usize::from(f) < FACTIONS)
            && record.handicap <= HANDICAPS
    };
    is_save_name(&save.name)
        && usize::from(save.began) <= SLOTS
        && save.difficulty <= DIFFICULTIES
        && save.duration < bounds.durations
        && save.seats.iter().all(seat)
}

impl Setup {
    /// The setup in the load mode (`OpenSetup`'s `load`).
    #[must_use]
    pub const fn loading(mut self) -> Self {
        self.load = true;
        self
    }

    /// The saves its host's list holds, each by its game and when it was made
    /// ([`SavedGame::made_ms`]): the host's word, which its server compares with its own.
    pub fn saves(&self) -> BTreeSet<(u32, u64)> {
        let saves = self.list.iter().filter_map(|entry| entry.save.as_ref());
        saves.map(|save| (save.game, save.made_ms.0)).collect()
    }

    /// Whether connection `conn` may select a save for the list's entry `entry`
    /// (`SetupSelectSave`): asked before its server looks for it; why not otherwise.
    pub fn may_select_save(&self, conn: ConnId, entry: u32) -> Result<(), Refusal> {
        if self.beginning {
            return Err(Refusal::SetupBeginning);
        }
        self.hosted(conn)?;
        let listed = usize::try_from(entry).is_ok_and(|entry| entry < self.list.len());
        if self.load && listed {
            Ok(())
        } else {
            Err(Refusal::BadChoice)
        }
    }

    /// The save its server found for [`Self::may_select_save`]'s entry `entry` is selected: its own
    /// `summary` in the entry's place and the map's `heroes`, told to every slot, then the state
    /// (`Changed`): the save's difficulty, duration and records, the colours given anew.
    pub fn select_save(
        &mut self,
        entry: u32,
        (summary, heroes): (MapSummary, SetupHeroes),
        out: &mut Vec<Outbound>,
    ) {
        let at = usize::try_from(entry).unwrap_or(usize::MAX);
        let Some(listed) = self.list.get_mut(at) else {
            return;
        };
        let now = (self.difficulty, self.duration);
        let given = |save: &SavedGame| (save.difficulty, save.duration);
        (self.difficulty, self.duration) = summary.save.as_deref().map_or(now, given);
        *listed = summary.clone();
        self.selection = Some(entry);
        self.heroes = heroes.clone();
        self.seat();
        let (summary, heroes) = (Box::new(summary), Box::new(heroes));
        let first = true;
        for message in [
            ServerMessage::SetupEntry { entry, summary },
            ServerMessage::SetupHeroes { first, heroes },
        ] {
            let slots = self.slots.iter().flatten();
            out.extend(slots.map(|slot| reply(slot.conn, &message)));
        }
        self.tell(SetupCause::Changed {}, out);
    }

    /// `SetupLoad` of connection `conn`: it begins, every slot told (`Beginning`), until its server
    /// made the loaded game of [`Self::begun`] or [`Self::resume`] ends it; else why not, nothing
    /// changed.
    pub fn load(&mut self, conn: ConnId, out: &mut Vec<Outbound>) -> Result<(), Refusal> {
        self.hosted(conn)?;
        if self.beginning {
            return Err(Refusal::SetupBeginning);
        }
        if !self.load {
            return Err(Refusal::BadChoice);
        }
        self.placed()?;
        self.beginning = true;
        self.tell(SetupCause::Beginning {}, out);
        Ok(())
    }

    /// The selected saved game; none in a new game's setup.
    pub(super) fn saved(&self) -> Option<&SavedGame> {
        self.selected()?.save.as_deref()
    }

    /// Each slot's colour's record the save's, a slot without one's none, and the computers' the
    /// save's too: whatever was given before. Nothing in a new game's setup.
    pub(super) fn given(&mut self) {
        let Some(save) = self.saved() else {
            return;
        };
        let records = save.seats.each_ref().map(|seat| seat.record);
        for slot in self.slots.iter_mut().flatten() {
            let record = |colour: u8| records.get(usize::from(colour)).copied();
            slot.record = slot
                .colour
                .and_then(record)
                .unwrap_or(SetupRecord::default());
        }
        self.computers = records;
    }
}
