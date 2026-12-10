//! The computer and the quests (E12 T18a; E12's increment 2 design note §26, §27; E12 decision 7,
//! `cross-lane`; survey `docs/rules/surveys/E31-computer-player.md` §3.4, §4.2): a quest's price
//! to a player (the quest types' `+4`, CPU-OBJ-014) and the Quest Guard's case of the computer's
//! search (`pathfinder_quest_guard_case` 0x56ABD3, CPU-PTH-005; `AI-STUB-23` lifted), which the
//! hero's searches ask through [`super::plan`]'s asks; since E12 T18b a quest's check and price
//! for the Seer's Hut's value and the hut's answer (`super::objects`' `seer`, CPU-OBJ-015). The
//! Quest Guard's answer is `super::answer`'s.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{MapObject, Mission, QuestSetup, QuestState, QuestVisitor};
use h3_heroes::ArtifactInstance;

use super::armies;
use super::artifacts;
use super::towns::Asked;

/// A quest's price to the asked hero's owner (the quest's `+4`; survey §3.4, CPU-OBJ-014), read by
/// the computer's search at a Quest Guard (0x56AC49) and, since E12 T18b, by the Seer's Hut's
/// value and answer (0x573648, 0x5738FC):
///
/// - an artifacts mission's: the sum of its artifacts' values to the player
///   (`ai_quest_artifacts_price` 0x56F5A0: `ai_artifact_value_to_player` 0x433AA0, CPU-ART-011,
///   over the player's heroes on the map);
/// - a creatures mission's: the sum of each creature's AI value (creature `+0x40`) times its count
///   (`ai_quest_creatures_price` 0x570480, the player unused);
/// - a resources mission's: its amounts' weighted cost at the player's weights
///   (`ai_quest_resources_price` 0x571560: `ai_weighted_cost` 0x526CC0, CPU-ARM-005);
/// - the other six missions' 0 (`message_ignored` 0x4EC560).
///
/// Every sum and product in 32 bits, wrapping as the original's.
// rule: CPU-OBJ-014
pub(super) fn price(asked: Asked<'_, '_>, quest: &QuestSetup) -> i32 {
    let rules = asked.hero.rules;
    match &quest.mission {
        Mission::Artifacts(artifacts) => {
            let weights = (asked.record, asked.hero.weights);
            let heroes =
                artifacts::players_heroes(asked.state(), rules, weights, (asked.player(), &[]));
            artifacts.iter().fold(0_i32, |sum, &artifact| {
                let item = ArtifactInstance::from(artifact);
                sum.wrapping_add(artifacts::value_to_player(&heroes, item))
            })
        }
        Mission::Creatures(creatures) => creatures.iter().fold(0_i32, |sum, &(creature, count)| {
            sum.wrapping_add(armies::ai_value(rules, creature).wrapping_mul(word(count)))
        }),
        Mission::Resources(amounts) => {
            let mut costs = vec![0_i32; rules.core().resources().len()];
            for &(resource, amount) in amounts {
                (costs.get_mut(resource.index()).into_iter()).for_each(|cost| *cost = word(amount));
            }
            armies::weighted_cost(asked.hero.weights, &costs)
        }
        _ => 0,
    }
}

/// The Quest Guard of the static map's object `index` as the asked hero's search meets it
/// (`pathfinder_quest_guard_case` 0x56ABD3 past its mode test; CPU-PTH-005, E12 T18a), the
/// answer of `h3_adventure::SearchAsks::quest_guard`:
///
/// - none for no quest (the object holds none, or none is still held) and for one past its
///   deadline on the game's day (`quest_deadline_passed` 0x56CCB0, ADV-QST-006);
/// - 0 for a guard the hero's owner has not visited (0x56AC1C: its visited bit; no check, no cost:
///   E31 quirk candidate (d), ported as read, the computer's own rule);
/// - else the quest's check on the hero (the quest's `+8`, ADV-QST-002: its details, its army and
///   the player's resources as the asked reads hold them, a hire's prospects' its own, a negative
///   amount none): none when it fails, the quest's price to the owner ([`price`]) when it passes.
// rule: CPU-PTH-005
pub(super) fn guard(asked: Asked<'_, '_>, index: usize) -> Option<i32> {
    let (quest, held) = live(asked, index)?;
    if !held.visited_by(asked.player()) {
        return Some(0);
    }
    passes(asked, quest, held)
}

/// The price to the asked hero's owner of the quest the static map's object `index` holds, when
/// the hero may complete it now (the Seer's Hut's value and answer past their visited test,
/// `ai_seer_hut_value` 0x5735E8 and `seer_hut_visit` 0x57388E; CPU-OBJ-015): none for no quest
/// still held, for one past its deadline on the game's day, and when the quest's check fails for
/// the hero; else its [`price`]. The same tests as [`guard`]'s visited branch.
pub(super) fn checked(asked: Asked<'_, '_>, index: usize) -> Option<i32> {
    live(asked, index).and_then(|(quest, held)| passes(asked, quest, held))
}

/// The quest the static map's object `index` holds and its state, while it is still held and not
/// past its deadline on the game's day (`quest_deadline_passed` 0x56CCB0, ADV-QST-006).
fn live<'a>(asked: Asked<'_, 'a>, index: usize) -> Option<(&'a QuestSetup, &'a QuestState)> {
    let state = asked.state();
    let adventure = state.adventure();
    (adventure.map().objects().get(index))
        .and_then(MapObject::quest)
        .zip(adventure.quest(index))
        .filter(|(quest, held)| held.held && !quest.expired(state.day()))
}

/// The quest's check on the asked hero (the quest's `+8`, ADV-QST-002: its details, its army and
/// the player's resources as the asked reads hold them, a negative amount none), then its price
/// ([`price`]); none when the check fails.
fn passes(asked: Asked<'_, '_>, quest: &QuestSetup, held: &QuestState) -> Option<i32> {
    let resources: Vec<u32> = (asked.treasury().into_iter())
        .map(|amount| u32::try_from(amount).unwrap_or(0))
        .collect();
    let hero = asked.fighter();
    let visitor = QuestVisitor::on_map(hero.on_map, hero.details, &resources);
    let met = quest.met(asked.hero.rules.core(), held, &visitor);
    met.then(|| price(asked, quest))
}

/// A 32-bit unsigned value as the original's signed field holds it.
const fn word(value: u32) -> i32 {
    i32::from_ne_bytes(value.to_ne_bytes())
}

#[cfg(test)]
mod tests;
