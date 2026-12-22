//! A gain's combination question (E24 M6 T6h, `docs/epics/E24-design-m6.md` §6.48): what
//! `hero_give_artifact` 0x4E3070 asks in SoD where its question's flag is set (a purchase, a
//! pickup, a visit's or an event's reward) of an equipped part that completes its combination:
//! GENRLTXT 733 with the combination's name and picture in a centred yes/no box
//! ([`crate::hero::assembly`]), once per player and combination, its yes the assembly.
//!
//! - **[`completed`]**: the combinations a gain completes, from the hero's details before and
//!   after it (the engine's: no client rule but the original's test of the parts) and the player's
//!   memory (the record's +0xE8, the client's per session, design §6.13): a combination gained,
//!   worn or carried, is remembered and asks nothing; a part gained and worn whose combination has
//!   every part worn is asked once.
//! - **Where it shows** ([`pose`], [`pose_find`]): each handler gives the artifact after its
//!   visit's box and before what follows it (the object's removal, the levels: `visit_artifact`
//!   0x49F7E0, `visit_treasure_chest`, `visit_wagon`, `bank_battle_reward`), so the question
//!   follows the visit's boxes; `grant_rewards` 0x49FA90 (Pandora's Box) gives each artifact as
//!   it lists it, before the box that shows it ([`shows_at`]). The rest of the visit is the
//!   question's answer, a yes' and a no's alike.
//!
//! *Provisional* (the agent's): the question is the visit's own next question
//! ([`crate::timeline::Question`]), hosted in play (the host's assembly before the rest shows),
//! with a number past the engine's decisions' ([`FIRST`]).

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_kernel::Handle;
use h3_map::model::Pos;
use h3_protocol::wire::game::{Artifact, GameObservation, HeroDetails};
use h3_ui::message::MessageBox;
use h3_ui::ui::Item;

use crate::asks::Fade;
use crate::finds::{Gain, Lists};
use crate::timeline::{Answer, Found, Question};

/// The first gain's question's place among its visit's questions ([`Question::hosted`]): past
/// every decision's the engine opens in a visit, which are counted from 0.
pub const FIRST: u8 = 0x80;

/// A combination a gain completed, to ask the assembly of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completed {
    /// The combination's number.
    pub whole: u32,
    /// The part gained that completed it.
    pub part: u32,
}

/// Hero `hero`'s details in `view`; none for a hero not the viewer's own.
#[must_use]
pub fn details(view: &GameObservation, hero: u16) -> Option<&HeroDetails> {
    let info = view.heroes.iter().find(|h| h.id == hero)?;
    info.details.as_ref()
}

/// The combination artifact `number` is a part of, with its parts' numbers.
pub(crate) fn combination_of(core: &Ruleset, number: u16) -> Option<(u32, Vec<u16>)> {
    core.artifacts().iter().enumerate().find_map(|(at, whole)| {
        let parts: Vec<u16> = whole.parts.iter().map(|p| p.raw()).collect();
        (parts.contains(&number)).then(|| (u32::try_from(at).unwrap_or(u32::MAX), parts))
    })
}

/// `now`'s artifacts less one of each of `before`'s.
fn more<'a>(
    now: impl Iterator<Item = &'a Artifact>,
    before: impl Iterator<Item = &'a Artifact>,
) -> Vec<u16> {
    let mut held: Vec<u16> = before.map(|a| a.artifact).collect();
    now.map(|a| a.artifact)
        .filter(|a| match held.iter().position(|h| h == a) {
            Some(at) => {
                held.swap_remove(at);
                false
            }
            None => true,
        })
        .collect()
}

/// The combinations the hero's gain between its details `before` and `after` completes under
/// `core`'s combinations, each asked once by the player's memory `remembered`
/// (`hero_give_artifact` 0x4E30A6 to 0x4E3370, SoD): a combination gained, worn or carried, sets
/// its own bit; a part gained and worn whose combination has every part worn sets the
/// combination's and is asked where it was clear.
pub fn completed(
    core: &Ruleset,
    (before, after): (&HeroDetails, &HeroDetails),
    remembered: &mut BTreeSet<u32>,
) -> Vec<Completed> {
    let worn = |details: &'_ HeroDetails| details.worn.iter().flatten().copied().collect();
    let (was, now): (Vec<Artifact>, Vec<Artifact>) = (worn(before), worn(after));
    let gained = more(
        now.iter().chain(&after.backpack),
        was.iter().chain(&before.backpack),
    );
    for number in gained {
        let whole = core.artifact(Handle::from_raw(number));
        if whole.is_some_and(|a| a.is_combination()) {
            remembered.insert(u32::from(number));
        }
    }
    let holds = |part: &u16| now.iter().any(|a| a.artifact == *part);
    more(now.iter(), was.iter())
        .into_iter()
        .filter_map(|part| {
            let (whole, parts) = combination_of(core, part)?;
            (parts.iter().all(holds) && remembered.insert(whole)).then_some(Completed {
                whole,
                part: u32::from(part),
            })
        })
        .collect()
}

/// The engine's worn position of a part of combination `whole` on a hero of `details` (the
/// assembly's: `hero_build_combination` 0x4DBF30 with no position takes one copy of each part, the
/// highest positions first); none worn, none.
#[must_use]
pub fn part_at(core: &Ruleset, details: &HeroDetails, whole: u32) -> Option<u16> {
    let whole = Handle::from_raw(u16::try_from(whole).ok()?);
    let parts = &core.artifact(whole)?.parts;
    details
        .worn
        .iter()
        .rposition(|a| a.is_some_and(|a| parts.iter().any(|p| p.raw() == a.artifact)))
        .and_then(|at| u16::try_from(at).ok())
}

/// The first of a reward's boxes `boxes` that shows artifact `part` by the artifacts' DEF `def`
/// (`grant_rewards` gives it before that box); past the last, none.
#[must_use]
pub fn shows_at<'a>(
    boxes: impl ExactSizeIterator<Item = &'a MessageBox>,
    def: &str,
    part: u32,
) -> usize {
    let most = boxes.len();
    boxes
        .enumerate()
        .find(|(_, shown)| {
            shown.dialog.items.iter().any(|item| match item {
                Item::Def(d) => d.frame == part && d.def.as_deref() == Some(def),
                _ => false,
            })
        })
        .map_or(most, |(at, _)| at)
}

/// `answer` cut before its box `at` (past the last: after them all) by a gain's question: `ask`
/// makes the question of what is left of it (the boxes from there, the gain, the next question,
/// the object taken), its answer's.
pub fn pose(answer: &mut Answer, at: usize, ask: impl FnOnce(Answer) -> Question) {
    let mut rest = core::mem::take(answer);
    answer.fight = rest.fight.take();
    answer.marks = rest.marks;
    let at = at.min(rest.boxes.len());
    let later = rest.boxes.split_off(at);
    answer.boxes = core::mem::replace(&mut rest.boxes, later);
    // Either answer goes on: a No marks the visit answered as a yes does.
    rest.marks = true;
    answer.then = Some(Box::new(ask(rest)));
}

/// `found`'s first visit cut after its boxes by a gain's question ([`pose`]'s, a plain find's): its
/// object taken and its gain the question's answer's.
pub fn pose_find(found: &mut Found, ask: impl FnOnce(Answer) -> Question) {
    let rest = rest_of(found);
    found.ask = Some(ask(rest));
}

/// What a gain's question leaves of `found` to its answer: the object taken, the gain.
fn rest_of(found: &mut Found) -> Answer {
    let gain = core::mem::take(&mut found.gain);
    let taken = found.taken.take().map(|object| (object, Fade::Pickup));
    // A pickup's gain at its dissolve's end, another's at once.
    let (gain, after) = match taken {
        Some(_) => (Gain::default(), gain),
        None => (gain, Gain::default()),
    };
    Answer {
        gain,
        taken,
        after,
        marks: true,
        ..Answer::default()
    }
}

/// A visit the view tells nothing of (an object whose box is not built), at the end `at` of walk
/// `walk`: a find with nothing to show, for a gain's question alone ([`pose_find`]).
#[must_use]
pub fn alone(at: Pos, walk: usize) -> Found {
    Found {
        at,
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: None,
        flag: None,
        marked: None,
        fight: None,
        walk: Some(walk),
        levels: Vec::new(),
        town: None,
        thieves: None,
    }
}
