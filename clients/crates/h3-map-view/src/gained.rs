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
//!   it lists it, before the box that shows it, a box's eighth after it; several in the gifts'
//!   order ([`places`]). The rest of the visit is the question's answer, a yes' and a no's alike.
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completed {
    /// The combination's number.
    pub whole: u32,
    /// Its parts gained and worn: the last given completed it.
    pub parts: Vec<u32>,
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
    let mut done: Vec<Completed> = Vec::new();
    for part in more(now.iter(), was.iter()) {
        let Some((whole, parts)) = combination_of(core, part) else {
            continue;
        };
        let part = u32::from(part);
        if let Some(asked) = done.iter_mut().find(|d| d.whole == whole) {
            asked.parts.push(part);
        } else if parts.iter().all(holds) && remembered.insert(whole) {
            done.push(Completed {
                whole,
                parts: Vec::from([part]),
            });
        }
    }
    done
}

/// `details` without one of each of the artifacts `taken` (E24 L4: a hero that won a battle, as it was
/// before it took the beaten one's), a worn one first: where it took it to equip.
#[must_use]
pub fn without(details: &HeroDetails, taken: &[u16]) -> HeroDetails {
    let mut before = details.clone();
    for number in taken {
        let worn = before.worn.iter_mut();
        if let Some(place) = { worn }.find(|a| a.is_some_and(|a| a.artifact == *number)) {
            *place = None;
        } else if let Some(at) = before.backpack.iter().position(|a| a.artifact == *number) {
            before.backpack.remove(at);
        }
    }
    before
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

/// The pictures a reward's box holds (`grant_rewards` 0x4A0458: a box of eight is shown before its
/// eighth artifact is given).
const REWARD_SLOTS: usize = 8;

/// The gains `asked` of one answer in the order of their gifts, each with the count of the
/// answer's boxes `boxes` shown before its question: their artifacts' pictures (by the artifacts'
/// DEF `def`) are in the gifts' order. Pandora's rewards' (`granted`, `grant_rewards` 0x49FA90)
/// comes before the box that shows its last part, or after it where that is the box's eighth picture;
/// every other visit's after all of its boxes. A part no box shows comes last.
#[must_use]
pub fn places<'a>(
    boxes: impl IntoIterator<Item = &'a MessageBox>,
    def: &str,
    granted: bool,
    asked: Vec<Completed>,
) -> Vec<(usize, Completed)> {
    let mut most = 0;
    // Each artifact's picture: its box, its place in it, the artifact.
    let mut shown: Vec<(usize, usize, u32)> = Vec::new();
    for (at, of) in boxes.into_iter().enumerate() {
        most = at + 1;
        let pictures = of.dialog.items.iter().filter_map(|item| match item {
            Item::Def(d) if d.def.as_deref() == Some(def) => Some(d.frame),
            _ => None,
        });
        shown.extend(pictures.enumerate().map(|(nth, frame)| (at, nth, frame)));
    }
    // Its last part's gift: each part's first picture, the last of them.
    let given = |part: &u32| {
        let found = shown.iter().find(|(.., frame)| frame == part);
        found.map_or((most, 0), |&(at, nth, _)| (at, nth))
    };
    let mut placed: Vec<((usize, usize), Completed)> = asked
        .into_iter()
        .map(|gain| {
            (
                gain.parts.iter().map(given).max().unwrap_or((most, 0)),
                gain,
            )
        })
        .collect();
    placed.sort_by_key(|(at, gain)| (*at, gain.whole));
    let before = |(at, nth): (usize, usize)| {
        if granted {
            (at + usize::from(nth + 1 >= REWARD_SLOTS)).min(most)
        } else {
            most
        }
    };
    placed
        .into_iter()
        .map(|(at, gain)| (before(at), gain))
        .collect()
}

/// The answer a recorded question `question` has (a record's: its own alone), its rest.
pub fn own(question: &mut Question) -> Option<&mut Answer> {
    [&mut question.yes, &mut question.second, &mut question.no]
        .into_iter()
        .find_map(Option::as_mut)
}

/// What is left of `answer` after the first `asked` of its next questions, each a record's
/// ([`own`]): where a gain's next question of the same answer is posed.
pub fn rest_after(answer: &mut Answer, asked: usize) -> Option<&mut Answer> {
    (0..asked).try_fold(answer, |rest, _| own(rest.then.as_mut()?))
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

/// An event's visit `found` cut before its box `at` (past the last: after them all) by a gain's question
/// ([`pose_find`]'s, `grant_rewards` giving each artifact before the box that shows it): its boxes from
/// there the question's answer's too.
pub fn pose_event(found: &mut Found, at: usize, ask: impl FnOnce(Answer) -> Question) {
    let mut rest = rest_of(found);
    rest.boxes = found.first.split_off(at.min(found.first.len()));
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
        puzzle: false,
    }
}
