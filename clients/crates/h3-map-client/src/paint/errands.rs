//! A recording's visit of a Seer's Hut or a Quest Guard laid out (E24 L9b,
//! `docs/epics/E24-design-last.md` §9.96, §9.97): the boxes and the question
//! [`h3_map_view::quest_visit`] tells by the live part's facts at 0 and what the map file gives the
//! quest (its deadline, its texts, its reward). Play's visits are the engine's
//! (`h3_map_view::engine::visits`).

use std::sync::Arc;

use h3_map::model::{Body, Mission as Asks, Pos, Quest as Given, Reward, Rewards, Text};
use h3_map_view::asks::{Ask, QuestAsk};
use h3_map_view::engine::Visit;
use h3_map_view::finds::plain::Plain;
use h3_map_view::finds::{self, Find, FindArt, Gain, Told};
use h3_map_view::hover::contents::Content;
use h3_map_view::hover::{Facts, Tile};
use h3_map_view::quest_visit::{self, Asked, Place, Says};
use h3_map_view::timeline::Found;
use h3_protocol::wire::game::{self, ArmyStack, ResourceChange, SkillLevel};
use h3_ui::message::MessageBox;
use h3_ui::text::Catalogue;

use super::{KEYMASTER, Painter, decode_windows_1252};

/// The classes: a Seer's Hut's, a Quest Guard's.
pub(super) const CLASSES: [u32; 2] = [83, 215];

/// A Border Guard's and a Border Gate's.
const BORDER_GUARD: u32 = 9;
const BORDER_GATE: u32 = 212;

/// How many pictures a box of a list holds (`message_box_pictures` 0x4F7690).
const PICTURES: usize = 8;

impl Painter<'_> {
    /// The visit of the quest object `o` on its entrance or, a guard's, its own tile `pos`, by the
    /// `facts` at 0 and the map's `body`: the proposal at a first visit, a later one's progress text where
    /// the hero does not meet the quest, its question where it does; a hut's empty message, a guard's
    /// expired text; none for a guard without a quest or facts that do not tell.
    pub(super) fn errand(
        &mut self,
        (pos, o): (Pos, usize),
        body: Option<&Body>,
        monster: impl Fn(u32) -> Option<[u16; 3]>,
        facts: &Facts,
    ) -> Result<Option<Found>, String> {
        let texts = &self.assets.tables.texts;
        let (given, reward) = match body {
            Some(Body::SeerHut(Some(hut))) => (Some(&hut.quest), Some(&hut.reward)),
            Some(Body::QuestGuard(Some(quest))) => (Some(quest), None),
            _ => (None, None),
        };
        let hut = matches!(body, Some(Body::SeerHut(_)));
        let Some(Content::Quest {
            visited,
            seer,
            quest,
        }) = facts.contents.get(&o)
        else {
            return Ok(None);
        };
        let seer = hut.then_some(*seer);
        let date = self.live.kingdom.date;
        let day = (u32::from(date.month) * 4 + u32::from(date.week))
            .saturating_sub(5)
            .saturating_mul(7)
            + u32::from(date.day);
        let mut found = Found::bare(pos);
        found.blocks = (!hut).then_some(o);
        let alone = |text| Told {
            text,
            pictures: Vec::new(),
        };
        let deadline = given.and_then(|given| u32::try_from(given.deadline).ok());
        let (Some(quest), Some(given), false) = (quest, given, deadline.is_some_and(|d| d < day))
        else {
            let told = match (hut, quest) {
                (true, _) => alone(quest_visit::empty(texts, seer, self.empty)),
                (false, Some(quest)) => alone(quest_visit::expired(texts, quest.variant)),
                (false, None) => return Ok(None),
            };
            let shown = self.told(&told)?;
            found.first = vec![(Arc::clone(&shown), Gain::default())];
            found.again = Some(shown);
            return Ok(Some(found));
        };
        let asked = Asked {
            names: self.art.hero_names.clone(),
            quest: (**quest).clone(),
            seer,
            deadline,
            monster: match given.mission {
                Asks::KillCreature(id) => monster(id),
                _ => None,
            },
        };
        let size = u16::try_from(self.art.size).map_err(|_| "the map's size".to_owned())?;
        let place = Place {
            size: [size, size],
            day,
        };
        let own = |text: &Text| {
            let text = decode_windows_1252(text.as_bytes());
            (!text.is_empty()).then_some(text)
        };
        let place = (place, self.assets.bugs);
        let says = |says, text| quest_visit::told(texts, &asked, says, own(text).as_deref(), place);
        let (met, missing) = facts.quest_checks.get(&o).copied().unwrap_or_default();
        let list = quest_visit::lists(&asked.quest.mission);
        let progress = says(Says::Progress { missing }, &given.next_visit);
        if !visited {
            let proposal = says(Says::Proposal, &given.first_visit);
            found.first = self.listed(&proposal, list)?;
        } else if !met {
            found.first = self.listed(&progress, list)?;
        }
        if met {
            let mut told = says(Says::Question, &given.completed);
            let (wire, rewards) = rewards(reward.unwrap_or(&Reward::Nothing));
            told.pictures = quest_visit::reward(&wire, wire.experience, |creature| creature)
                .into_iter()
                .collect();
            let gain = gain(&self.assets.tables.map.finds, texts, given, &rewards);
            let ask = Ask::Quest(Box::new(QuestAsk {
                told,
                gain,
                guard: !hut,
            }));
            found.ask = Some(self.question(&ask, o)?);
        } else {
            found.again = self.listed(&progress, list)?.pop().map(|(shown, _)| shown);
        }
        Ok(Some(found))
    }

    /// The boxes play's (or a record's) `visit` of a quest object tells before any question
    /// (`h3_map_view::engine::errands`).
    pub(super) fn errand_boxes(
        &mut self,
        visit: Option<&Visit>,
    ) -> Result<Vec<(Arc<MessageBox>, Gain)>, String> {
        let texts = &self.assets.tables.texts;
        let told = visit.and_then(|v| {
            let errand = v.errand.as_ref()?;
            Some(errand.boxes(&v.events, texts, (v.walk, self.assets.bugs)))
        });
        let mut boxes = Vec::new();
        for (told, list) in told.unwrap_or_default() {
            boxes.extend(self.listed(&told, list)?);
        }
        Ok(boxes)
    }

    /// The question `quest` of a visit's completion as its errand tells it.
    pub(super) fn errand_asks(&self, visit: Option<&Visit>, quest: &QuestAsk) -> QuestAsk {
        let texts = &self.assets.tables.texts;
        let told = visit.and_then(|v| v.errand.as_ref()?.question(texts));
        QuestAsk {
            told: told.unwrap_or_else(|| quest.told.clone()),
            ..*quest
        }
    }

    /// A recording's visit of a Keymaster's Tent, or of a border whose key the viewer lacks, on the
    /// `tile` at `pos` of the object `o` (E24 L9b): its box's text alone; none for another object or
    /// a border it holds the key of.
    pub(super) fn border(
        &mut self,
        (pos, o): (Pos, usize),
        tile: Tile,
        facts: &Facts,
    ) -> Result<Option<Found>, String> {
        let key = self.holds_key(tile.subclass, facts);
        let (first, again) = match tile.class {
            KEYMASTER if key => (Plain::KeyHeld, Plain::KeyHeld),
            KEYMASTER => (Plain::Key, Plain::KeyHeld),
            BORDER_GUARD | BORDER_GATE if !key => (Plain::Locked, Plain::Locked),
            _ => return Ok(None),
        };
        let (art, texts) = (&self.assets.tables.map.finds, &self.assets.tables.texts);
        let said = |plain| Find::Plain(plain).told(art, texts);
        let (Some(first), Some(again)) = (said(first), said(again)) else {
            return Ok(None);
        };
        let mut found = Found::bare(pos);
        found.first = vec![(self.told(&first)?, Gain::default())];
        found.again = Some(self.told(&again)?);
        found.blocks = (tile.class != KEYMASTER).then_some(o);
        Ok(Some(found))
    }

    /// `told` in its boxes: a `list`'s up to eight pictures each, the text on the first alone
    /// (`message_box_pictures` 0x4F7690, its 0x4F782E; recorded, `quest-nine`), another's one.
    pub(super) fn listed(
        &mut self,
        told: &Told,
        list: bool,
    ) -> Result<Vec<(Arc<MessageBox>, Gain)>, String> {
        if !list {
            return Ok(vec![(self.told(told)?, Gain::default())]);
        }
        (told.pictures.chunks(PICTURES).enumerate())
            .map(|(k, pictures)| {
                let part = Told {
                    text: if k == 0 {
                        told.text.clone()
                    } else {
                        String::new()
                    },
                    pictures: pictures.to_vec(),
                };
                Ok((self.pictured(&part)?, Gain::default()))
            })
            .collect()
    }
}

/// A map's `reward` as the engine's question tells one and as the map's records hold it.
fn rewards(reward: &Reward) -> (game::Reward, Rewards) {
    let mut wire = game::Reward {
        experience: 0,
        primary: [0; 4],
        skills: Vec::new(),
        mana: 0,
        morale: 0,
        luck: 0,
        artifacts: Vec::new(),
        spells: Vec::new(),
        resources: Vec::new(),
        creatures: Vec::new(),
    };
    let mut rewards = Rewards::default();
    let int = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
    match *reward {
        Reward::Nothing => {}
        Reward::Experience(n) => (wire.experience, rewards.experience) = (n, n),
        Reward::Mana(n) => (wire.mana, rewards.mana) = (int(n), int(n)),
        Reward::Morale(n) => (wire.morale, rewards.morale) = (n, n),
        Reward::Luck(n) => (wire.luck, rewards.luck) = (n, n),
        Reward::Resource { resource, amount } => {
            wire.resources.push(ResourceChange {
                resource: u16::from(resource),
                amount: int(amount),
            });
            if let Some(gained) = rewards.resources.get_mut(usize::from(resource)) {
                *gained = int(amount);
            }
        }
        Reward::PrimarySkill { skill, amount } => {
            if let Some(gained) = wire.primary.get_mut(usize::from(skill)) {
                *gained = i8::try_from(amount).unwrap_or(i8::MAX);
                rewards.primary[usize::from(skill)] = amount;
            }
        }
        Reward::SecondarySkill { skill, level } => {
            let skill = u16::from(skill);
            wire.skills.push(SkillLevel { skill, level });
        }
        Reward::Artifact(id) => {
            wire.artifacts.push(id);
            rewards.artifacts.push(id);
        }
        Reward::Spell(id) => wire.spells.push(u16::from(id)),
        Reward::Creatures(stack) => {
            wire.creatures.push(ArmyStack {
                slot: 0,
                creature: stack.creature,
                count: u32::from(stack.count),
            });
            rewards.creatures.push(stack);
        }
    }
    (wire, rewards)
}

/// What a quest's completion shows the panels: its reward's (an event's, an artifact taken as worn
/// by `art`'s skills) less the resources it takes.
fn gain(art: &FindArt, texts: &Catalogue, given: &Given, rewards: &Rewards) -> Gain {
    let (_, mut gain) = finds::rewards(rewards, texts, "", "");
    gain.resources = rewards.resources;
    if let Asks::Resources(taken) = &given.mission {
        for (left, &amount) in gain.resources.iter_mut().zip(taken) {
            *left -= i32::try_from(amount).unwrap_or(i32::MAX);
        }
    }
    for &artifact in &rewards.artifacts {
        for (skill, more) in gain.skills.iter_mut().zip(art.skills_of(artifact)) {
            *skill = skill.saturating_add(more);
        }
    }
    gain
}

#[cfg(test)]
mod tests {
    use super::*;
    use h3_map::model::Stack;

    #[test]
    fn a_map_s_reward_as_the_engine_tells_one_and_as_the_records_hold_it() {
        let shown = |reward: Reward| {
            let (wire, _) = rewards(&reward);
            quest_visit::reward(&wire, wire.experience, |creature| creature)
        };
        let stack = Stack {
            creature: 13,
            count: 2,
        };
        let resource = Reward::Resource {
            resource: 5,
            amount: 10,
        };
        let primary = |skill| Reward::PrimarySkill { skill, amount: 3 };
        for (reward, picture) in [
            (Reward::Nothing, None),
            (Reward::Experience(500), Some((17, 500))),
            (Reward::Mana(7), Some((35, 7))),
            (Reward::Morale(1), Some((14, 1))),
            (Reward::Luck(-2), Some((11, -2))),
            (resource, Some((5, 10))),
            (primary(1), Some((32, 3))),
            (primary(9), None),
            (
                Reward::SecondarySkill { skill: 3, level: 2 },
                Some((20, 13)),
            ),
            (Reward::Artifact(10), Some((8, 10))),
            (Reward::Spell(15), Some((9, 15))),
            (Reward::Creatures(stack), Some((21, (2 << 16) | 13))),
        ] {
            assert_eq!(shown(reward), picture, "{reward:?}");
        }
        let (_, held) = rewards(&resource);
        assert_eq!(held.resources, [0, 0, 0, 0, 0, 10, 0]);
        assert_eq!(rewards(&Reward::Artifact(10)).1.artifacts, [10]);
        assert_eq!(rewards(&Reward::Creatures(stack)).1.creatures.len(), 1);
        assert_eq!(rewards(&primary(1)).1.primary, [0, 3, 0, 0]);
    }
}
