//! The split dialog on the adventure map (E24 M6 T1b2, `docs/epics/E24-design-m6.md` §6.2:
//! `split_dialog` 0x449E90, which `h3_ui::split` draws and runs): what it shows of two slots of an
//! own hero's army ([`of`]: the stack's creature by the game's rules, the battle's asset tables and
//! the catalogue, the two counts from the view), the dialog open ([`open`]: its place its own, the
//! viewing player's colours) and the engine's command its OK answers ([`Open::command`]). The hero
//! screen's (its bounds none, 0x4DDB7F); since E24 M6 T1c2 the army dialog's too (design §6.3:
//! its two bars' slots, the group's and the hero's army's, [`Shared`], with the bars' flags, the
//! bounds by them, [`bounds`]), the meeting's with the same flags (T4b2b) and the hero screen's
//! (T3c1b), all of which play hosts.
//!
//! - **The OK's command:** the original writes both slots (0x44A0E2: the target takes the source's
//!   creature, a count of 0 empties its slot); the engine's `ArmyCommand::Split` keeps a creature
//!   on each side (ADV-ARM-003: the target's count in `split_range`), so the OK's counts are sent
//!   as the command that leaves them: none when they are as before, a `Move` of the source onto
//!   the target when the source is left empty (onto an empty slot or merged), a `Move` of the
//!   target onto the source when the target is, else the `Split` of the target's count.
//! - **The frame's town** is the creature's by the rules; the original's neutral frame for the
//!   four elementals in a game of RoE's version (`map_kind` 0, 0x44994E) is an RoE campaign's
//!   alone, an RoE map's game being SoD's (E24 M6 T9, design-m6 §6.59).
//!
//! - **Recorded** (T1b2, `h3map.py split`: fifteen recordings over the original's hero screen,
//!   each exact): the dialog as it opens, the bar's arrows and drag, typed counts, the edits'
//!   focus, the status line's texts, and the hero's army after the OK (the engine's `Split` and
//!   `Move`) and the Cancel.

use h3_kernel::Handle;
use h3_protocol::wire::game::{ArmyCommand, ArmyStack, GameCommand, GameObservation, Manage};
use h3_render::Bugs;
use h3_ui::split::{self as ui, Hints, Split, SplitLayout};
use h3_ui::text::Args;

use crate::creature::{self, At, Sources};

/// The catalogue's keys the dialog shows (`clients/text/keys.toml`): its title, also the OK's
/// status text, with the creature's plural (GENRLTXT 257), and the Cancel's (GENRLTXT 258).
pub const KEYS: [&str; 2] = [TITLE, CANCEL];

/// The title's key.
const TITLE: &str = "split.title";
/// The Cancel's status text's key.
const CANCEL: &str = "split.cancel";

/// Two slots a split shares a stack between and the caller's flags (`split_dialog` 0x449E90's
/// keep-source and keep-target): the hero screen's two slots of one hero's army with neither flag
/// (`(hero, from, to)`), or since E24 M6 T1c2 the army dialog's (design §6.3: its upper bar the
/// group's, flag 0; its lower the hero's, flag 1; `town_garrison_click` 0x5D4C10's mode 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shared {
    /// The stack split.
    pub from: At,
    /// The slot that takes a part.
    pub to: At,
    /// The keep-source and keep-target flags.
    pub keep: [bool; 2],
}

impl From<(u16, u8, u8)> for Shared {
    /// Own hero `hero`'s slots `from` and `to`, neither flag (the hero screen's).
    fn from((hero, from, to): (u16, u8, u8)) -> Self {
        Self {
            from: (hero, from).into(),
            to: (hero, to).into(),
            keep: [false, false],
        }
    }
}

/// How many stacks `army` holds.
fn stacks(army: &[ArmyStack]) -> usize {
    army.iter().filter(|s| s.count > 0).count()
}

/// The bounds m₁ and m₂ (`split_dialog` 0x449F6A to 0x44A01D, read at T1c2): m₁ 1 when the
/// keep-source flag is set and the source's army holds one stack, or the keep-target flag is set
/// and the target's army holds one (the target's own last stack bounds the source too: MCL-Q202);
/// m₂ 1 when the keep-target flag is set and the target's army holds one stack.
fn bounds(keep: [bool; 2], [source, target]: [&[ArmyStack]; 2]) -> [u32; 2] {
    let one = |flag: bool, army: &[ArmyStack]| flag && stacks(army) == 1;
    let m2 = one(keep[1], target);
    [u32::from(one(keep[0], source) || m2), u32::from(m2)]
}

/// What the split dialog shows of a stack shared between the two slots of `at` in `view` (its
/// target empty or holding the same creature): the hero screen's two slots of an own hero's army
/// (its bounds none), or the army dialog's slots of its group and its hero's army with their
/// flags (its bounds by them); none when the view holds no stack in the source, the two slots are
/// one, the target holds another creature, or the rules or the tables lack the creature.
#[must_use]
pub fn of(sources: &Sources<'_>, view: &GameObservation, at: Shared) -> Option<Split> {
    let Shared { from, to, keep } = at;
    let source_army = creature::army_of(view, from.whose)?;
    let target_army = creature::army_of(view, to.whose)?;
    let source = source_army
        .iter()
        .find(|s| s.slot == from.slot)
        .filter(|_| from != to)?;
    let target = target_army.iter().find(|s| s.slot == to.slot);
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
        keep: bounds(keep, [source_army, target_army]),
    })
}

/// The split dialog open on the map: the dialog and what its OK's command needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The dialog, its host's to drive (`h3_ui::split::Open`).
    pub dialog: ui::Open,
    slots: (At, At),
    before: [u32; 2],
}

/// The dialog [`of`] shows of `at` (the source's and target's slots and the flags), laid out
/// with `layout` at its own place ([`ui::PLACE`]) in the colours of `player` (the viewing
/// player's), in the profile `bugs`. None as [`of`].
#[must_use]
pub fn open(
    sources: &Sources<'_>,
    view: &GameObservation,
    at: Shared,
    (layout, player, bugs): (&SplitLayout, u8, Bugs),
) -> Option<Open> {
    let split = of(sources, view, at)?;
    let window = ui::layout(layout, &split, (ui::PLACE, player));
    let hints = Hints {
        ok: split.title.clone(),
        cancel: sources.catalogue.text(CANCEL, &Args::new()),
    };
    Some(Open {
        dialog: ui::Open::new(window, &split, (layout.bar.clone(), bugs), hints),
        slots: (at.from, at.to),
        before: split.counts,
    })
}

impl Open {
    /// The engine's command that leaves the source and the target with `after` (the OK's counts,
    /// `h3_ui::split::Answer::Ok`), the module's documentation: none when nothing changes.
    #[must_use]
    pub fn command(&self, after: [u32; 2]) -> Option<GameCommand> {
        let (from, to) = (self.slots.0.slot(), self.slots.1.slot());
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
