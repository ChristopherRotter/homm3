//! What goes on after a battle or a guard's answer in play (E24 L4,
//! `docs/epics/E24-design-last.md` §9.41, §9.44): the question the engine holds open after them (a
//! garrison's exchange, a reward's army dialog, a dwelling's hire), and the visit that goes on once
//! the guard's is over ([`h3_map_view::engine::follow`]), its find given to the view beside the
//! battle's result or the answer that ended the guard's.

use h3_map::model::Pos;
use h3_map_view::engine::{Creatures, follow, follows};
use h3_map_view::finds::HeroShown;
use h3_map_view::hover::Hover;
use h3_map_view::reach::Fought;
use h3_map_view::timeline::{Answer, Fight, Found, LevelBox, Question, Start};
use h3_protocol::wire::game::{Artifact, Decision, HeroDetails};

use super::{Session, asks};
use crate::paint::{self, Painter};

/// The decisions the view's visits opened, each by its visit's key.
type Opened = Vec<(usize, Decision)>;

/// The key of the last visit the record tells where it goes on after the visit `walk`'s.
fn goes_on(painter: &Painter<'_>, walk: usize) -> Option<usize> {
    let next = follow(walk);
    (painter.last_visit).filter(|&last| last == next || last == follow(next))
}

/// The question the engine holds open after what the visit `walk` showed so far, its find on the tile
/// `at` of the mouse-over `hover`: the visit's next, kept in `opened`. None without one, or where the
/// visit that goes on after it asks it ([`gone_on`]).
///
/// # Errors
/// Its box does not lay out.
pub(super) fn next_question(
    painter: &mut Painter<'_>,
    s: &dyn Session,
    (hover, at): (Option<&Hover>, Option<Pos>),
    (walk, opened): (Option<usize>, &mut Opened),
) -> Result<Option<Box<Question>>, String> {
    let open = s.decision().filter(asks);
    let (Some(next), Some(hover), Some(at), Some(walk)) = (open, hover, at, walk) else {
        return Ok(None);
    };
    if goes_on(painter, walk).is_some() {
        return Ok(None);
    }
    let of = || opened.iter().filter(|(w, _)| *w == walk);
    let known = of().position(|(_, d)| *d == next);
    let nth = known.unwrap_or_else(|| of().count());
    let nth = u8::try_from(nth).unwrap_or(u8::MAX);
    let view = s.view().ok_or("no view asks what the game holds open")?;
    let asked = (&next, &view, &Creatures::new(s.rules()));
    let then = paint::live_question(painter, asked, (hover, at), nth)?;
    if then.is_some() && known.is_none() {
        opened.push((walk, next));
    }
    Ok(then.map(Box::new))
}

/// The finds of the visits that go on after the visit `walk`'s as the session's record tells them,
/// but those `start` holds; the decision the engine holds open is the last one's (`opened`).
///
/// # Errors
/// As [`paint::live_walks`]'.
pub(super) fn gone_on(
    painter: &mut Painter<'_>,
    s: &dyn Session,
    (start, opened): (&Start, &mut Opened),
    walk: Option<usize>,
) -> Result<Vec<Found>, String> {
    let Some(last) = walk.and_then(|walk| goes_on(painter, walk)) else {
        return Ok(Vec::new());
    };
    let open = s.decision().filter(asks);
    if let Some(decision) = open.filter(|_| !opened.iter().any(|(w, _)| *w == last)) {
        opened.push((last, decision));
    }
    let label = format!("play: colour {}'s view", s.colour());
    let (record, live) = s.record()?;
    let hover = start.hover.as_deref();
    let (_, finds) = paint::live_walks(painter, (record, s.rules(), live), (hover, opened), label)?;
    let known = |f: &Found| start.finds.iter().any(|held| held.walk == f.walk);
    Ok(finds
        .into_iter()
        .filter(|f| f.walk.is_some_and(follows) && !known(f))
        .collect())
}

/// The battle, shown, one of the finds `gone` begins, whose first frame its switch needs.
pub(super) fn begins(gone: &[Found]) -> Option<u32> {
    let fights = gone.iter().filter_map(|f| f.fight.as_ref());
    fights
        .into_iter()
        .find(|f| f.hidden.is_none())
        .map(|f| f.battle)
}

/// The key of the visit whose own fight, or whose answer's, the battle `battle` is; none known.
pub(super) fn fought_by(start: &Start, battle: u32) -> Option<usize> {
    let of = |f: Option<&Fight>| f.is_some_and(|f| f.battle == battle);
    let answers = start.host.iter().flat_map(|h| &h.answers);
    let answered = (answers.into_iter()).find(|(_, a)| of(a.fight.as_ref()));
    let found = (start.finds.iter()).find(|f| of(f.fight.as_ref()));
    let found = found.or_else(|| start.finds.get(answered?.0.find));
    found.and_then(|f| f.walk)
}

/// What the battle `fought` leaves for its visit's handler: its answer's, else its own.
pub(super) fn rest(fought: &Fought) -> Option<&Answer> {
    let own = fought.fight.wake.rest.as_deref();
    fought.answer.as_ref().or(own)
}

/// The rest of the battle `battle` as `start` holds it: its walk's fight's own, else the answer's that
/// began it.
pub(super) fn rest_of(start: &Start, battle: u32) -> Option<&Answer> {
    let of = |f: &Fight| f.battle == battle;
    let own = (start.finds.iter().filter_map(|f| f.fight.as_ref())).find(|f| of(f));
    let mut answers = start.host.iter().flat_map(|h| &h.answers).map(|(_, a)| a);
    own.and_then(|f| f.wake.rest.as_deref())
        .or_else(|| answers.find(|a| a.fight.as_ref().is_some_and(of)))
}

/// The winner's status `shown` after a level-up of the battle whose rest is `rest`, without what the
/// prize it leaves raises, which the engine gave already: that shows once its object is gone (recorded,
/// `after-order` at 3880). Nothing of one the hero, of `details` now, carries in the backpack.
pub(super) fn before_prize(
    rest: Option<&Answer>,
    details: Option<&HeroDetails>,
    mut shown: HeroShown,
) -> HeroShown {
    let holds = |a: &Artifact, prize: u16| a.artifact == prize;
    let worn = |prize: u16| {
        details.is_some_and(|d| {
            d.worn.iter().flatten().any(|a| holds(a, prize))
                && !d.backpack.iter().any(|a| holds(a, prize))
        })
    };
    let rest = rest.filter(|rest| rest.prize.is_some_and(worn));
    let prize = rest.map_or([0; 4], |rest| rest.after.skills);
    for (skill, more) in shown.skills.iter_mut().zip(prize) {
        *skill = skill.saturating_sub(more);
    }
    shown
}

/// The level-ups the visit of `found` opens, by what shows them one after another: its own, then its
/// question's replies' and its battle's rest's (a reward's, after its boxes).
pub(super) fn groups(found: &Found) -> Vec<Vec<LevelBox>> {
    let replies = (found.ask.iter()).flat_map(|q| [&q.yes, &q.second, &q.no]);
    let rest = found.fight.as_ref().and_then(|f| f.wake.rest.as_deref());
    let rests = replies.flatten().chain(rest);
    let later = rests.map(|a: &Answer| a.levels.clone());
    core::iter::once(found.levels.clone())
        .chain(later)
        .collect()
}

/// Every level-up the visit of `found` opens ([`groups`]).
pub(super) fn levels(found: &Found) -> Vec<LevelBox> {
    groups(found).concat()
}

/// Whether the view asks what the game holds open after a battle or an answer: a question or a
/// level-up of its rest `rest`, or of the visits `gone` that go on.
pub(super) fn asks_on(rest: Option<&Answer>, gone: &[Found]) -> bool {
    let holds = |levels: &[LevelBox]| levels.iter().any(|l| l.hosted);
    rest.is_some_and(|a| a.then.is_some() || holds(&a.levels))
        || gone.iter().any(|f| f.ask.is_some() || holds(&levels(f)))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use h3_map_view::timeline::{AfterBattle, Wake};
    use h3_protocol::wire::game::OfferLevels;
    use h3_ui::message::MessageBox;
    use h3_ui::ui::{Dialog, Shown};

    use super::*;

    fn level(level: u8, hosted: bool) -> LevelBox {
        let dialog = Dialog {
            place: [0, 0],
            shadow: None,
            items: Vec::new(),
        };
        let shown = Shown::default();
        LevelBox {
            level,
            dialog: Arc::new(MessageBox { dialog, shown }),
            offers: Vec::new(),
            primary: 0,
            chosen: None,
            hosted,
        }
    }

    fn battle(after: AfterBattle) -> Fight {
        Fight {
            attacker: None,
            battle: 4,
            winner: 0,
            after,
            experience: 0,
            object: None,
            army: None,
            mana: None,
            defender: None,
            defender_levels: Vec::new(),
            defender_wait: None,
            hidden: None,
            wake: Wake::default(),
        }
    }

    #[test]
    fn a_reward_s_level_up_is_asked_after_its_boxes_not_after_the_winner_s() {
        // The window game `after`: an event's guards beaten (level 2), its reward's experience (level
        // 3, held open): the reward's follows no level of the winner's, and is asked by the rest.
        let rest = Answer {
            levels: vec![level(3, true)],
            ..Answer::default()
        };
        let found = Found {
            levels: vec![level(2, true)],
            fight: Some(Fight {
                wake: Wake {
                    rest: Some(Box::new(rest.clone())),
                    ..Wake::default()
                },
                ..battle(AfterBattle::Boxes)
            }),
            ..super::super::opened::found_of(None, Vec::new())
        };
        let of = |levels: &[LevelBox]| levels.iter().map(|l| l.level).collect::<Vec<_>>();
        let groups: Vec<_> = groups(&found).iter().map(|g| of(g)).collect();
        assert_eq!(groups, [vec![2], vec![3]]);
        assert_eq!(of(&levels(&found)), [2, 3]);
        assert!(asks_on(Some(&rest), &[]) && asks_on(None, &[found]));
        let taken = Answer {
            levels: vec![level(3, false)],
            ..Answer::default()
        };
        assert!(!asks_on(Some(&taken), &[]) && !asks_on(None, &[]));
    }

    #[test]
    fn a_level_up_s_status_waits_for_the_prize() {
        // The window game `after`: a treasure's Centaur's Axe (Attack 2), the engine's by the time of the
        // level-up before its box.
        let shown = HeroShown {
            skills: [3, 0, 4, 2],
            morale: 1,
            luck: 0,
        };
        let hero = |worn: u16, carried: u16| {
            let artifact = |artifact| Artifact {
                artifact,
                spell: None,
            };
            HeroDetails {
                hero_type: 0,
                level: 1,
                experience: 0,
                offered: OfferLevels {
                    wisdom: 0,
                    school: 0,
                },
                primary: [0; 4],
                skills: Vec::new(),
                worn: vec![None, Some(artifact(worn))],
                backpack: vec![artifact(carried)],
                spells: Vec::new(),
                mana: 0,
            }
        };
        let (wears, carries) = (hero(7, 1), hero(1, 7));
        let mut rest = Answer::default();
        assert_eq!(before_prize(None, Some(&wears), shown), shown);
        assert_eq!(before_prize(Some(&rest), Some(&wears), shown), shown);
        (rest.after.skills, rest.prize) = ([2, 0, 0, 0], Some(7));
        let before = HeroShown {
            skills: [1, 0, 4, 2],
            ..shown
        };
        assert_eq!(before_prize(Some(&rest), Some(&wears), shown), before);
        // In the backpack (R-l4-8: a weapon worn already): the engine's status never had it.
        assert_eq!(before_prize(Some(&rest), Some(&carries), shown), shown);
        assert_eq!(before_prize(Some(&rest), None, shown), shown);
    }
}
