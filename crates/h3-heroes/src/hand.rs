//! An artifact held through several drops (E24 M6 T9, MCL-Q264; HER-ART-009,
//! `docs/epics/E24-design-m6.md` §6.68): what the original does with the artifact on the mouse's
//! cursor (`held_artifact` 0x698A88) from its pick-up to the cursor's next empty state, on heroes
//! that change only if every step does. A single drop is a move ([`crate::check_move`],
//! HER-ART-005), which gives what lay there back to the picked-up one's place; here it stays in
//! hand, so that more than two artifacts can change places without a free one.

use alloc::vec;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::HeroId;

use crate::change::{ArtifactPlace, HeroChange, apply_change};
use crate::combine::{assemble_changes, disassemble_changes};
use crate::details::{ArtifactInstance, HeroDetails};
use crate::error::{HeldError, MoveError};
use crate::moves::{check_drop, movable};
use crate::positions::Position;

/// Something done while an artifact is held (HER-ART-009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeldStep {
    /// The held artifact put on a worn position, what that held in hand then, or into a backpack at
    /// an index ([`check_drop`]).
    Drop {
        /// The hero.
        hero: HeroId,
        /// The place.
        at: ArtifactPlace,
    },
    /// A combination assembled of worn parts ([`crate::check_assemble`]).
    Assemble {
        /// The hero.
        hero: HeroId,
        /// The position of a part.
        at: Position,
    },
    /// A worn combination disassembled ([`crate::check_disassemble`]).
    Disassemble {
        /// The hero.
        hero: HeroId,
        /// The combination's position.
        at: Position,
    },
}

impl HeldStep {
    /// The hero it changes.
    #[must_use]
    pub const fn hero(&self) -> HeroId {
        match *self {
            Self::Drop { hero, .. }
            | Self::Assemble { hero, .. }
            | Self::Disassemble { hero, .. } => hero,
        }
    }
}

/// What a held artifact's steps make ([`held_changes`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The heroes as they stand after the steps, the artifact in hand off them.
    pub heroes: Vec<(HeroId, HeroDetails)>,
    /// The changes that make them so, in order, each checked to apply after those before it
    /// ([`crate::check_change`]).
    pub changes: Vec<(HeroId, HeroChange)>,
    /// The artifact in hand after them, if any.
    pub hand: Option<ArtifactInstance>,
}

/// The artifact at `from` of one of `heroes` taken up, then `steps` in order (HER-ART-009): every
/// one of them or none. Each drop asks what the original asks as it is made (the position's slot
/// and locks with its own artifact gone, HER-ART-001; the backpack's most, HER-ART-002), with the
/// heroes as the steps before it left them; the Spell Book and the Catapult never move
/// (HER-ART-005). After a drop onto a free place nothing is in hand, and no further one is taken up.
///
/// # Errors
/// [`HeldError::Hero`] for a hero not among `heroes`; [`HeldError::Move`] for a place that holds
/// nothing to take up, an artifact that never moves, a drop refused or one with nothing in hand;
/// [`HeldError::Combine`] for an assembly or a disassembly refused.
pub fn held_changes(
    mut heroes: Vec<(HeroId, HeroDetails)>,
    ruleset: &Ruleset,
    (off, from): (HeroId, ArtifactPlace),
    steps: &[HeldStep],
) -> Result<Held, HeldError> {
    // rule: HER-ART-009
    let mut changes = Vec::new();
    let item = movable(find(&mut heroes, off)?, ruleset, from).map_err(HeldError::Move)?;
    let mut hand = Some(item);
    let mut make = |details: &mut HeroDetails, hero: HeroId, made: Vec<HeroChange>| {
        for change in made {
            apply_change(details, ruleset, change);
            changes.push((hero, change));
        }
    };
    make(
        find(&mut heroes, off)?,
        off,
        vec![HeroChange::RemoveArtifact(from)],
    );
    for step in steps {
        let hero = step.hero();
        let details = find(&mut heroes, hero)?;
        let made = match *step {
            HeldStep::Drop { at, .. } => {
                let artifact = hand.ok_or(HeldError::Move(MoveError::NoArtifact(at)))?;
                hand = check_drop(details, ruleset, artifact, at).map_err(HeldError::Move)?;
                let gone = hand.map(|_| HeroChange::RemoveArtifact(at));
                let placed = HeroChange::PlaceArtifact { artifact, at };
                gone.into_iter().chain([placed]).collect()
            }
            HeldStep::Assemble { at, .. } => {
                assemble_changes(details, ruleset, at).map_err(HeldError::Combine)?
            }
            HeldStep::Disassemble { at, .. } => {
                disassemble_changes(details, ruleset, at).map_err(HeldError::Combine)?
            }
        };
        make(details, hero, made);
    }
    Ok(Held {
        heroes,
        changes,
        hand,
    })
}

/// The details of `hero` among `heroes`.
fn find(heroes: &mut [(HeroId, HeroDetails)], hero: HeroId) -> Result<&mut HeroDetails, HeldError> {
    let found = heroes.iter_mut().find(|(id, _)| *id == hero);
    found
        .map(|(_, details)| details)
        .ok_or(HeldError::Hero(hero))
}
