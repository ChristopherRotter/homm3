//! The split dialog on the adventure map (E24 M6 T1b2, `docs/epics/E24-design-m6.md` §6.2:
//! `split_dialog` 0x449E90, which `h3_ui::split` draws and runs): what it shows of two slots of an
//! own hero's army ([`of`]: the stack's creature by the game's rules, the battle's asset tables and
//! the catalogue, the two counts from the view), the dialog open ([`open`]: its place its own, the
//! viewing player's colours) and the engine's command its OK answers ([`Open::command`]). The hero
//! screen's (its bounds none, 0x4DDB7F); the meeting's bounds (`Split::keep`) come with T4. No host
//! opens it in play yet (`MCL-STUB-7`): T1c's army dialog and T3's hero screen will.
//!
//! - **The OK's command:** the original writes both slots (0x44A0E2: the target takes the source's
//!   creature, a count of 0 empties its slot); the engine's `ArmyCommand::Split` keeps a creature
//!   on each side (ADV-ARM-003: the target's count in `split_range`), so the OK's counts are sent
//!   as the command that leaves them: none when they are as before, a `Move` of the source onto
//!   the target when the source is left empty (onto an empty slot or merged), a `Move` of the
//!   target onto the source when the target is, else the `Split` of the target's count.
//! - **The frame's town** is the creature's by the rules; the original's neutral frame for the
//!   four elementals in a map of RoE (`map_kind` 0, 0x44994E) is not built (*provisional*: the
//!   view does not tell a map's kind; no RoE map is played yet).
//!
//! - **Recorded** (T1b2, `h3map.py split`: fifteen recordings over the original's hero screen,
//!   each exact): the dialog as it opens, the bar's arrows and drag, typed counts, the edits'
//!   focus, the status line's texts, and the hero's army after the OK (the engine's `Split` and
//!   `Move`) and the Cancel.

use h3_kernel::Handle;
use h3_protocol::wire::game::{
    ArmyCommand, ArmyRef, ArmySlot, GameCommand, GameObservation, Manage,
};
use h3_ui::split::{self as ui, Hints, Split, SplitLayout};
use h3_ui::text::Args;

use crate::creature::{self, Sources};

/// The catalogue's keys the dialog shows (`clients/text/keys.toml`): its title, also the OK's
/// status text, with the creature's plural (GENRLTXT 257), and the Cancel's (GENRLTXT 258).
pub const KEYS: [&str; 2] = [TITLE, CANCEL];

/// The title's key.
const TITLE: &str = "split.title";
/// The Cancel's status text's key.
const CANCEL: &str = "split.cancel";

/// What the split dialog shows of slot `from` of own hero `hero`'s army in `view` shared with
/// slot `to` (empty or holding the same creature), as the hero screen opens it (its bounds none);
/// none when the view holds no stack in `from`, `to` is `from` or holds another creature, or the
/// rules or the tables lack the creature.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    (hero, from, to): (u16, u8, u8),
) -> Option<Split> {
    let army = creature::own_army(view, hero)?;
    let source = army
        .iter()
        .find(|s| s.slot == from)
        .filter(|_| from != to)?;
    let target = army.iter().find(|s| s.slot == to);
    if target.is_some_and(|t| t.creature != source.creature) {
        return None;
    }
    let key = sources
        .manifest
        .keys
        .creatures
        .get(usize::from(source.creature))?;
    let entry = sources.tables.creatures.get(key)?;
    let info = sources
        .rules
        .core()
        .creature(Handle::from_raw(source.creature))?;
    let name = creature::plural(sources.catalogue, entry.original);
    Some(Split {
        title: sources
            .catalogue
            .text(TITLE, &Args::new().text("creature", &name)),
        def: entry.def.clone(),
        town: info.faction.and_then(|f| u8::try_from(f.index()).ok()),
        counts: [source.count, target.map_or(0, |t| t.count)],
        keep: [0, 0],
    })
}

/// The split dialog open on the map: the dialog and what its OK's command needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The dialog, its host's to drive (`h3_ui::split::Open`).
    pub dialog: ui::Open,
    hero: u16,
    slots: (u8, u8),
    before: [u32; 2],
}

/// The dialog [`of`] shows of `at` (its hero and the source's and target's slots), laid out with
/// `layout` at its own place ([`ui::PLACE`]) in the colours of `player` (the viewing player's).
/// None as [`of`].
#[must_use]
pub fn open(
    sources: &Sources<'_>,
    view: &GameObservation,
    at: (u16, u8, u8),
    (layout, player): (&SplitLayout, u8),
) -> Option<Open> {
    let split = of(sources, view, at)?;
    let window = ui::layout(layout, &split, (ui::PLACE, player));
    let hints = Hints {
        ok: split.title.clone(),
        cancel: sources.catalogue.text(CANCEL, &Args::new()),
    };
    let (hero, from, to) = at;
    Some(Open {
        dialog: ui::Open::new(window, &split, layout.bar.clone(), hints),
        hero,
        slots: (from, to),
        before: split.counts,
    })
}

impl Open {
    /// The engine's command that leaves the source and the target with `after` (the OK's counts,
    /// `h3_ui::split::Answer::Ok`), the module's documentation: none when nothing changes.
    #[must_use]
    pub fn command(&self, after: [u32; 2]) -> Option<GameCommand> {
        let hero = self.hero;
        let slot = |slot: u8| ArmySlot {
            army: ArmyRef::Hero { hero },
            slot,
        };
        let (from, to) = (slot(self.slots.0), slot(self.slots.1));
        let command = match after {
            _ if after == self.before => return None,
            [0, _] => ArmyCommand::Move { from, to },
            [_, 0] => ArmyCommand::Move { from: to, to: from },
            [_, count] => ArmyCommand::Split { from, to, count },
        };
        Some(GameCommand::Manage {
            manage: Manage::Army { command },
        })
    }
}
