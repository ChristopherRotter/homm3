//! The computer's answers to its visits' questions (E31 T4a; survey §3.4; ADR-0030 point 3): the
//! yes or no of an offer (`ai_fight_answer` 0x52BD10 at the guarded visits and the pursued
//! monster, `ai_gold_offer_answer` 0x527F60, the free join, the gold or experience of the Tree of
//! Knowledge) and the picks of a choice (a chest's gold or experience, the Arena's and the
//! Schools' skills), each as the human's answer; the dialogs whose computer branch of
//! `visit_object` 0x4A84F0 asks nothing (the Cartographer, a Shipyard's boat) declined and the
//! border guard passed (CPU-ANS-001 to -005). Since E31 T4b a hire question by the purchases it
//! leads to (`super::shop::question`, CPU-ANS-006, -007), the purchases' windows (`super::shop`,
//! the caller's), the exchanges (`super::meeting`) and the level-up's choice ([`level_up`],
//! CPU-SKL-004).

use h3_adventure::{
    Choice, ChoiceKind, HeroOnMap, ObjectKind, ObjectTypeId, Offer, OfferKind, Pos,
};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{HeroDetails, PrimarySkill};

use super::artifacts::Valued;
use super::fight::Fighter;
use super::memory::{Memory, Plans};
use super::objects::{self, Asking, Class};
use super::spells;
use super::start::Record;
use super::towns::Asked;
use crate::{
    Answer, ArenaChoice, ChestChoice, Consent, GameCommand, GameRuleset, GameState, SchoolChoice,
    SkillOffer,
};

/// The gold a School asks, as the computer pushes it (0x4A7B9A: 1 000).
const SCHOOL_GOLD: i32 = 1000;

/// The bound a skill's byte is held to at the Arena's and the School of War's comparison
/// (0x49E88A, 0x4A7BB5: 99).
const SKILL_CAP: i8 = 99;

/// The artifacts a full backpack holds (the Warrior's Tomb's test, 0x4A7C30: 64).
const BACKPACK: usize = 64;

/// The answer to `player`'s open offer or choice, if the computer answers it here: none for any
/// other decision, or while its memory holds no turn of the day (the record the values read; the
/// caller then answers by default). The offer's or choice's hero is the player's own, the visit
/// its walk's.
pub(super) fn answer(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &Memory,
) -> Option<GameCommand> {
    let (record, plans) = memory.record_of(state.day())?;
    if let Some(offer) = state.decision(player) {
        return with_asking(state, rules, (record, plans), offer.hero, |asking| {
            Some(offered(asking, offer))
        })
        .map(|consent| GameCommand::Answer(Answer::Offer(consent)));
    }
    let choice = state.choice(player)?;
    with_asking(state, rules, (record, plans), choice.hero, |asking| {
        Some(chosen(asking, choice))
    })
    .map(GameCommand::Answer)
}

/// The object value's question for `hero` with its owner's turn record and the hero's kept
/// destination (`Asking`), handed to `f`; none for a hero not on the map.
pub(super) fn with_asking<T>(
    state: &GameState,
    rules: &GameRuleset,
    (record, plans): (&Record, &Plans),
    hero: HeroId,
    f: impl FnOnce(Asking<'_, '_>) -> Option<T>,
) -> Option<T> {
    let found = state.adventure().hero(hero).zip(state.hero(hero));
    found.and_then(|(on_map, details)| {
        let fighter = Fighter { on_map, details };
        let weights = record.weights(rules);
        let caster = spells::record(state, rules, fighter);
        let valued = Valued::with(state, rules, (record, &weights), (fighter, caster));
        f(Asking {
            asked: Asked {
                hero: &valued,
                record,
            },
            destination: plans.get(hero).map(|plan| plan.destination),
        })
    })
}

/// The computer's pick of `choice` (CPU-ANS-003, -004): a chest's gold when it is worth more than
/// its experience (`ai_gold_or_experience` 0x527FE0 at 0x4A64E9), else the experience; the
/// Arena's lower skill; a School's ([`school`]).
fn chosen(asking: Asking<'_, '_>, choice: &Choice) -> Answer {
    let asked = asking.asked;
    match &choice.kind {
        ChoiceKind::Chest { gold, experience } => {
            // rule: CPU-ANS-003
            let gold = (gold.0, word(gold.1));
            Answer::Chest(
                if objects::gold_or_experience(asked, gold, word(*experience)) {
                    ChestChoice::Gold
                } else {
                    ChestChoice::Experience
                },
            )
        }
        ChoiceKind::Primary {
            skills,
            leave: false,
            ..
        } => {
            // rule: CPU-ANS-004
            Answer::Arena(if lower_second(asked.fighter().details, *skills) {
                ArenaChoice::Defense
            } else {
                ArenaChoice::Attack
            })
        }
        ChoiceKind::Primary { skills, .. } => {
            let state = asked.state();
            let class = class_of(asked.hero.rules, choice.object_type);
            let pos = visited(
                state,
                asked.fighter().on_map,
                choice.object_type,
                choice.anchor,
            );
            Answer::School(school(asking, class, *skills, pos))
        }
    }
}

/// The computer's consent to `offer` (CPU-ANS-001, -002, -003, -005; since E31 T4b a hire
/// question's, CPU-ANS-006, -007; since E12 T18b a Seer's Hut's, CPU-OBJ-015).
pub(super) fn offered(asking: Asking<'_, '_>, offer: &Offer) -> Consent {
    let asked = asking.asked;
    let state = asked.state();
    let rules = asked.hero.rules;
    let on_map = asked.fighter().on_map;
    let pos = visited(state, on_map, offer.object_type, offer.anchor);
    let yes = match &offer.kind {
        // rule: CPU-ANS-005
        // The Cartographer's computer branch returns at once (0x4A8A19); a map Shipyard's sets
        // its owner and asks nothing (`visit_shipyard` 0x49E2E0: the walk buys its boats from
        // afar, §3.6 row 3).
        OfferKind::Reveal { .. } | OfferKind::Boat { .. } => false,
        // rule: CPU-ANS-005
        // A border guard whose key the player holds: the computer passes without the question
        // (0x4A8755).
        OfferKind::Pass => true,
        // rule: CPU-ANS-002
        // A monster's offer to join for free (`monster_join_free`): taken.
        OfferKind::Join => true,
        OfferKind::JoinForGold { price } => {
            let monster = pos.and_then(|pos| monster_at(state, pos).map(|m| (m, pos)));
            monster.is_some_and(|((creature, count), pos)| {
                let gold = gold_price(rules, price);
                objects::gold_offer(asked, (creature, count), gold, pos)
            })
        }
        // rule: CPU-ANS-003
        // The Tree of Knowledge's price (`visit_tree_of_knowledge` 0x4A6710, 0x4A687E and
        // 0x4A693B): paid unless the price is worth more than the level's experience
        // (`experience_to_next_level` 0x4DA420 of its level).
        OfferKind::Gift { price } => price.first().is_some_and(|&(resource, amount)| {
            let next = h3_heroes::next_level_experience(asked.fighter().details, rules.core());
            !objects::gold_or_experience(asked, (resource, word(amount)), word(next))
        }),
        // rule: CPU-ANS-005
        // The Warrior's Tomb (`visit_warriors_tomb` 0x4A7C30): searched unless its team knows it
        // or the backpack is full; a bank's search (`visit_search_bank` 0x4AC490) asks the fight
        // answer.
        OfferKind::Search if pos.is_some_and(|pos| tomb_at(state, rules, pos)) => {
            let index = pos.and_then(|pos| state.adventure().tile_index(pos));
            let known = index.is_some_and(|i| state.adventure().knows(asked.player(), i));
            !known && asked.fighter().details.backpack.len() < BACKPACK
        }
        // rule: CPU-ANS-001
        OfferKind::Pursue
        | OfferKind::Fight
        | OfferKind::Search
        | OfferKind::OpenBox
        | OfferKind::SearchPyramid
        | OfferKind::Guarded { .. } => {
            pos.is_some_and(|pos| objects::visit_answer(asking, pos) > 0)
        }
        // rule: CPU-ANS-006, CPU-ANS-007
        OfferKind::Hire { .. } => {
            let index = pos.and_then(|pos| state.adventure().tile_index(pos));
            super::shop::question(asked, offer, index)
        }
        // rule: CPU-ANS-005
        // A Quest Guard's question, its check passed: the computer's branch completes at once,
        // weighing no price (`quest_guard_visit` 0x572B60 at 0x572D2A; E12 T18a).
        OfferKind::Quest { .. }
            if (rules.adventure().object_type(offer.object_type))
                .is_some_and(|ty| matches!(ty.kind, ObjectKind::QuestGuard)) =>
        {
            true
        }
        // rule: CPU-OBJ-015
        // A Seer's Hut's question, its check passed (`seer_hut_visit` 0x573670's computer branch,
        // `seer_hut_ai_accept` 0x5738FF; E12 T18b): completed when the reward's value less the
        // quest's price is above 0.
        OfferKind::Quest { .. } => {
            let index = pos.and_then(|pos| state.adventure().tile_index(pos));
            index.is_some_and(|index| objects::seer_accepts(asked, index))
        }
    };
    if yes {
        Consent::Accept
    } else {
        Consent::Decline
    }
}

/// The School's pick (CPU-ANS-004): the School of War's gold weighed against a level's
/// experience (`ai_gold_or_experience` 0x527FE0 at 0x4A7BA6), its lower skill when the experience
/// is worth more; the School of Magic's fight answer above 0, then the greater gain
/// (`ai_magic_school_choice` 0x527CD0: Knowledge when the Spell Power gain is below the Knowledge
/// gain, else Spell Power); else leaving.
// rule: CPU-ANS-004
fn school(
    asking: Asking<'_, '_>,
    class: Option<Class>,
    skills: [PrimarySkill; 2],
    pos: Option<Pos>,
) -> SchoolChoice {
    let asked = asking.asked;
    let rules = asked.hero.rules;
    let details = asked.fighter().details;
    match class {
        Some(Class::SchoolOfWar) => {
            let gold = rules.adventure().params().market().map(|m| m.cost());
            let next = h3_heroes::next_level_experience(details, rules.core());
            let gold_first = gold.is_some_and(|gold| {
                objects::gold_or_experience(asked, (gold, SCHOOL_GOLD), word(next))
            });
            if gold_first {
                SchoolChoice::Leave
            } else if lower_second(details, skills) {
                SchoolChoice::Second
            } else {
                SchoolChoice::First
            }
        }
        Some(Class::SchoolOfMagic)
            if pos.is_some_and(|pos| objects::visit_answer(asking, pos) > 0) =>
        {
            let gains = asked.values().spells;
            let skill = if gains.power < gains.knowledge {
                PrimarySkill::Knowledge
            } else {
                PrimarySkill::Power
            };
            if skills[1] == skill {
                SchoolChoice::Second
            } else {
                SchoolChoice::First
            }
        }
        _ => SchoolChoice::Leave,
    }
}

/// Whether the second of `skills` is the lower of the hero's two (CPU-ANS-004; `visit_arena`
/// 0x49E7D0 at 0x49E884, the School of War at 0x4A7BAF): each skill's byte read signed and held
/// to 0 to 99; the second when the first is above it, the first on a tie.
fn lower_second(details: &HeroDetails, skills: [PrimarySkill; 2]) -> bool {
    let held = |skill: PrimarySkill| {
        let byte = details.primary.get(skill.index()).copied().unwrap_or(0);
        i8::from_ne_bytes([byte]).clamp(0, SKILL_CAP)
    };
    held(skills[0]) > held(skills[1])
}

/// The tile the hero visited the object of type `ty` anchored at `anchor` from (the packed
/// tile `ai_hero_step` 0x42FC50 hands `hero_visit_here` 0x4ACCA0): its own when the object is
/// visited from it (an object it stands on), else the first of the eight tiles around it, in
/// the directions' order from the north clockwise, it is visited from (a pickup, a monster);
/// none when none is.
pub(super) fn visited(
    state: &GameState,
    on_map: &HeroOnMap,
    ty: ObjectTypeId,
    anchor: Pos,
) -> Option<Pos> {
    let adventure = state.adventure();
    let names = |pos: Pos| {
        adventure
            .tile_index(pos)
            .and_then(|index| adventure.object(index))
            .is_some_and(|object| object.object_type == Some(ty) && object.anchor == anchor)
    };
    let map = adventure.map();
    let (width, height) = (i32::from(map.width()), i32::from(map.height()));
    let here = on_map.pos;
    let around = AROUND.iter().filter_map(|&(dx, dy)| {
        let (x, y) = (i32::from(here.x) + dx, i32::from(here.y) + dy);
        let inside = (0..width).contains(&x) && (0..height).contains(&y);
        inside
            .then(|| (u16::try_from(x).ok(), u16::try_from(y).ok()))
            .and_then(|(x, y)| x.zip(y))
            .map(|(x, y)| Pos::new(x, y, here.level))
    });
    core::iter::once(here).chain(around).find(|&pos| names(pos))
}

/// The eight steps around a tile, from the north clockwise.
const AROUND: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// The creature and count of the wandering monster visited from `pos`, if one.
fn monster_at(state: &GameState, pos: Pos) -> Option<(h3_content::CreatureTypeId, u32)> {
    let adventure = state.adventure();
    adventure.tile_index(pos).and_then(|index| {
        let creature = adventure
            .object(index)
            .and_then(|object| object.monster.as_ref());
        creature.map(|m| (m.creature, adventure.monster_count(index).unwrap_or(0)))
    })
}

/// Whether the object visited from `pos` is a Warrior's Tomb (class 108).
fn tomb_at(state: &GameState, rules: &GameRuleset, pos: Pos) -> bool {
    let at = objects::beneath(state, rules, pos);
    at.is_some_and(|at| at.class() == Class::WarriorsTomb)
}

/// The class of the object type `ty`, none for a type the part does not hold.
pub(super) fn class_of(rules: &GameRuleset, ty: ObjectTypeId) -> Option<Class> {
    rules
        .adventure()
        .object_type(ty)
        .map(|t| Class::of(&t.kind))
}

/// The price's amount in the market's cost resource (the monsters' gold), 0 for none.
fn gold_price(rules: &GameRuleset, price: &[(h3_content::ResourceId, u32)]) -> i32 {
    let gold = rules.adventure().params().market().map(|m| m.cost());
    price
        .iter()
        .find(|&&(resource, _)| Some(resource) == gold)
        .map_or(0, |&(_, amount)| word(amount))
}

/// `n` as the original's `i32`.
fn word(n: u32) -> i32 {
    i32::from_ne_bytes(n.to_ne_bytes())
}

/// The computer's answer to `player`'s open level-up on the record of its memory's last turn
/// ([`level_up_on`]; CPU-SKL-004); none before the memory holds a turn (the caller answers by
/// default: [`unvalued_level_up`], as the original's on its start-up record).
pub(super) fn level_up(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &Memory,
) -> Option<GameCommand> {
    let record = memory.last_record()?;
    level_up_on(state, rules, player, record).map(GameCommand::Answer)
}

/// The original's answer to `player`'s open level-up when nobody gives one (HER-LVL-006; the
/// system actor's default, [`crate::default_answer`]): the computer's choice on a record nothing
/// was written to, the hero valued by no computer's turn (+0x47E and +0x486 are 0) and its owner
/// played by none (the start-up record's gold weight, 0). The state holds neither (ADR-0030 points
/// 5 and 6), so a hero or a colour some computer did value in this game is answered so too.
pub(crate) fn unvalued_level_up(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> Option<Answer> {
    level_up_on(state, rules, player, &Record::default())
}

/// The original's choice of the two offers of `player`'s open level-up (`ai_level_up_choice`
/// 0x52BBD0 with its flag set; CPU-SKL-004) by what `record` says of the hero and its owner
/// (`super::skills::level_up_choice`), the hero on the map or in a town's garrison (the first
/// offer for one in neither, which no level-up is open for); none without an open level-up.
// rule: CPU-SKL-004, HER-LVL-006
fn level_up_on(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    record: &Record,
) -> Option<Answer> {
    let adventure = state.adventure();
    let (view, level_up) = state.open_level_up(player)?;
    let on_map = adventure
        .hero(view.hero)
        .or_else(|| adventure.garrisoned(view.hero).map(|(_, h)| h));
    let hero = on_map.zip(state.hero(view.hero));
    let offer = hero.map_or(SkillOffer::First, |(on_map, details)| {
        let hero = Fighter { on_map, details };
        SkillOffer::of(super::skills::level_up_choice(
            state, rules, hero, &level_up, record,
        ))
    });
    Some(Answer::LevelUp(offer))
}

#[cfg(test)]
mod tests;
