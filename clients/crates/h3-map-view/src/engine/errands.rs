//! What a Seer's Hut's or a Quest Guard's visit shows in play and in a record (E24 L9b,
//! `docs/epics/E24-design-last.md` §9.98): the engine's words of it (`QuestShown`, the quest's offer) with
//! what the viewer's own view knows of the object, its log's quest and its seer ([`Errand`]), told by
//! [`crate::quest_visit`].

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{
    AdventureEvent, Decision, GameEvent, GameObservation, Known, OfferKind, Pos, QuestText, Reward,
};
use h3_render::Bugs;
use h3_ui::text::Catalogue;

use super::Creatures;
use crate::asks::{Ask, QuestAsk};
use crate::finds::Told;
use crate::quest_visit::{self, Asked, Place, Says};

/// The question `ask` of the `decision` the engine holds open where no visit of a walk lays it out
/// (over the map, or after another question's answer): a quest's completion with the words and the
/// picture of its errand as `view` knows it, its creatures by `creatures`; none where the view
/// does not hold the quest, since a yes without its words gives away what the seer asks for unread.
/// Every other question as it is.
#[must_use]
pub fn worded(
    ask: Ask,
    (decision, view, creatures): (&Decision, &GameObservation, &Creatures),
    texts: &Catalogue,
) -> Option<Ask> {
    let Ask::Quest(quest) = ask else {
        return Some(ask);
    };
    let errand = Errand::asking(decision, view, creatures);
    let told = errand.and_then(|errand| errand.question(texts));
    told.map(|told| Ask::Quest(Box::new(QuestAsk { told, ..*quest })))
}

/// A quest object's visit's facts ([`super::Visit::errand`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Errand {
    /// The object: its type and its anchor.
    pub object: (u16, Pos),
    /// The quest its viewer's log held as the visit told it; none for an object without one the
    /// viewer may know.
    pub asked: Option<Asked>,
    /// The quest's reward as the log tells it, its creatures by the original's numbers.
    pub reward: Option<Reward>,
    /// A hut's seer's name's place.
    pub seer: Option<u8>,
    /// The map's columns and rows.
    pub size: [u16; 2],
    /// The day, counted from 1.
    pub day: u32,
    /// The map's own completion's text, as the question told it.
    pub own: Option<String>,
    /// What the hero gains of the reward's experience, as the question told it.
    pub experience: u32,
}

impl Errand {
    /// The quest object a visit's `events` tell of (`QuestShown`) or ask about (`OfferOpened`, of a
    /// quest in the log), as `view` knows it after them; none for another object.
    #[must_use]
    pub fn told(
        events: &[GameEvent],
        view: &GameObservation,
        creatures: &Creatures,
    ) -> Option<Self> {
        let shown = events.iter().find_map(|event| match event {
            GameEvent::Adventure {
                event:
                    AdventureEvent::QuestShown {
                        object_type,
                        anchor,
                        ..
                    },
            } => Some((*object_type, *anchor)),
            _ => None,
        });
        let asked = events.iter().find_map(|event| match event {
            GameEvent::OfferOpened {
                object_type,
                anchor,
                ..
            } => Some((*object_type, *anchor)),
            _ => None,
        });
        let errand = Self::of(shown.or(asked)?, view, creatures);
        (shown.is_some() || errand.asked.is_some()).then_some(errand)
    }

    /// The quest object the quest's offer `decision` asks about, open as the view begins; none for
    /// another decision.
    #[must_use]
    pub fn asking(
        decision: &Decision,
        view: &GameObservation,
        creatures: &Creatures,
    ) -> Option<Self> {
        let Decision::Offer { offer } = decision else {
            return None;
        };
        let quest = matches!(offer.kind, OfferKind::Quest { .. });
        quest.then(|| {
            let mut errand = Self::of((offer.object_type, offer.anchor), view, creatures);
            errand.offered(decision);
            errand
        })
    }

    /// The quest's question's own facts, as `decision` tells them; another decision none.
    pub fn offered(&mut self, decision: &Decision) {
        if let Decision::Offer { offer } = decision
            && let OfferKind::Quest {
                text, experience, ..
            } = &offer.kind
        {
            self.own.clone_from(text);
            self.experience = *experience;
        }
    }

    /// What `view` knows of the quest object `object`, its creatures by `creatures`' numbers.
    #[must_use]
    pub fn of(object: (u16, Pos), view: &GameObservation, creatures: &Creatures) -> Self {
        let adventure = &view.adventure;
        let mut known = adventure.known.iter();
        let seer = known.find_map(|k| match k.known {
            Known::Seer { seer } if (k.object_type, k.anchor) == object => Some(seer),
            _ => None,
        });
        let mut errand = Self {
            object,
            asked: None,
            reward: None,
            seer,
            size: [adventure.width, adventure.height],
            day: view.day,
            own: None,
            experience: 0,
        };
        errand.log(view, creatures);
        errand
    }

    /// The quest once `view`'s log holds it (told after the visit's own events: `GameQuests`); one
    /// known already stays (the log drops a completed one).
    pub fn log(&mut self, view: &GameObservation, creatures: &Creatures) {
        let mut log = view.quests.iter();
        let entry = log.find(|q| (q.object_type, q.anchor) == self.object);
        if let (Some(entry), None) = (entry, &self.asked) {
            self.asked = Some(Asked::of(entry, &view.hero_looks, creatures));
            self.reward = entry.reward.clone().map(|mut reward| {
                for stack in &mut reward.creatures {
                    stack.creature = creatures.number(stack.creature);
                }
                reward
            });
            self.seer = self.seer.or(entry.seer);
        }
    }

    /// The boxes the visit's `events` tell before any question, in order, each with whether its
    /// pictures are a list's ([`quest_visit::lists`]); a hut's empty message the `n`th in turn, the
    /// original's slip by `bugs`.
    #[must_use]
    pub fn boxes(
        &self,
        events: &[GameEvent],
        texts: &Catalogue,
        (n, bugs): (usize, Bugs),
    ) -> Vec<(Told, bool)> {
        let alone = |text| Told {
            text,
            pictures: Vec::new(),
        };
        let told = |says, own: Option<&str>| {
            let asked = self.asked.as_ref()?;
            let told = quest_visit::told(texts, asked, says, own, (self.place(), bugs));
            Some((told, quest_visit::lists(&asked.quest.mission)))
        };
        let shown = events.iter().filter_map(|event| match event {
            GameEvent::Adventure {
                event: AdventureEvent::QuestShown { shown, text, .. },
            } => Some((*shown, text.as_deref())),
            _ => None,
        });
        let boxes = shown.filter_map(|(shown, own)| match shown {
            QuestText::Empty => Some((alone(quest_visit::empty(texts, self.seer, n)), false)),
            QuestText::Expired { variant } => {
                Some((alone(quest_visit::expired(texts, variant)), false))
            }
            QuestText::Proposal => told(Says::Proposal, own),
            QuestText::Progress { missing } => told(Says::Progress { missing }, own),
            QuestText::Refused { why } => {
                let refused = quest_visit::refused(texts, why, self.reward.as_ref());
                Some((alone(refused), false))
            }
        });
        boxes.collect()
    }

    /// The question of the quest's completion: the map's own text or the default one, a hut's
    /// reward's picture; nothing for a quest the view does not hold.
    #[must_use]
    pub fn question(&self, texts: &Catalogue) -> Option<Told> {
        let asked = self.asked.as_ref()?;
        let mut told = quest_visit::told(
            texts,
            asked,
            Says::Question,
            self.own.as_deref(),
            (self.place(), Bugs::Fixed),
        );
        let reward = self.reward.as_ref();
        // Its creatures are the original's numbers already.
        let picture =
            reward.and_then(|r| quest_visit::reward(r, self.experience, |creature| creature));
        told.pictures.extend(picture);
        Some(told)
    }

    /// Where the quest is told.
    const fn place(&self) -> Place {
        Place {
            size: self.size,
            day: self.day,
        }
    }
}
