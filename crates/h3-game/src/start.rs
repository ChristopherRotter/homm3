//! The build's per-player step (E10 T15a; increment 3's design note §41 to §44): the original's
//! per-colour loop of `new_game_heroes` (0x4C018E to 0x4C042E; survey `E10-bonus.md` §1.2) for
//! each player in the setup's order: since E31 T5h its kind (GAM-SET-005: a computer's drawn
//! first, 0x4C0214; the map's where it sets one, E31 T7f6), its seat's starting row (GAM-RES-002),
//! its starting bonus (GAM-BON-001 to
//! -004) and its handicap's cut (GAM-HCP-001). [`crate::GameState::new`] runs it from the setup
//! stream after every other draw of the build but the Artifact Merchants' stock, so the
//! merchants' picker sees the bonus's artifact given; a game without a bonus and without a
//! computer seat draws nothing here (E10 decision 58).

use alloc::vec::Vec;

use h3_adventure::{
    AdventureSetup, AdventureState, COMPUTER_KINDS, HUMAN_KIND, StartParams, StartingResources,
};
use h3_content::HeroTypeId;
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{ArtifactPlace, HeroChange, HeroDetails, first_position};
use h3_kernel::Rng;
use h3_kernel::arith::{DOUBLE_BITS, X87};

use crate::town::pool::PlayerTavern;
use crate::town::{FactionChoice, HeroPool, PlayerStart};
use crate::{
    Bonus, BonusArtifact, BonusChoice, ComputerKind, GameRuleset, GameSetup, Handicap, PlayerSetup,
};

/// What the step gives the game's state: each player's treasury at the start, its drawn bonus and
/// the artifact that gave, by player id.
pub(crate) struct Started {
    /// The treasuries, each an amount per core resource.
    pub(crate) treasuries: Vec<Vec<u32>>,
    /// The drawn bonuses.
    pub(crate) bonuses: Vec<Option<Bonus>>,
    /// The artifacts they gave, each with its player.
    pub(crate) gifts: Vec<(PlayerId, BonusArtifact)>,
    /// Each player's first hero with its type (E24 L8; the original's game +0x1F844).
    pub(crate) first: Vec<Option<(HeroId, HeroTypeId)>>,
}

/// The heroes and the pool the step reads and changes: the adventure's setup (the heroes'
/// owners), the heroes' details by id (the store not shared yet), the pool (the players'
/// factions) and the adventure (the random artifacts' marks).
pub(crate) struct Built<'a> {
    /// The adventure's setup.
    pub(crate) part: &'a AdventureSetup,
    /// The heroes' details by id.
    pub(crate) heroes: &'a mut [HeroDetails],
    /// The hero pool.
    pub(crate) pool: &'a mut HeroPool,
    /// The adventure.
    pub(crate) adventure: &'a mut AdventureState,
}

/// Runs the step for every player of `setup` at the difficulty's row `row`, drawing from the
/// setup stream `draws` (design note §41): for each player in the setup's order, since E31 T5h its
/// kind (GAM-SET-005: a computer's drawn among [`COMPUTER_KINDS`], or [`PlayerStart::kind`] with
/// the draw made all the same, a human's [`HUMAN_KIND`]; [`AdventureState::set_kind`]), its seat's
/// row (the human row when it counts as human, the computer row otherwise; E10 decision 54), then
/// its bonus when it chose one and the part has the start's parameters (none: no bonus, nothing
/// drawn), then its handicap's cut of all seven amounts.
// rule: GAM-SET-005, GAM-RES-002, GAM-BON-001, GAM-HCP-001
pub(crate) fn run(
    rules: &GameRuleset,
    setup: &GameSetup,
    row: &StartingResources,
    built: &mut Built<'_>,
    draws: &mut Rng,
) -> Started {
    let params = rules.adventure().params().start();
    let mut treasuries = Vec::with_capacity(setup.players.len());
    let mut bonuses = Vec::with_capacity(setup.players.len());
    let mut gifts = Vec::new();
    let mut firsts = Vec::with_capacity(setup.players.len());
    for (seat, id) in setup.players.iter().zip((0..=u8::MAX).map(PlayerId::new)) {
        // rule: GAM-SET-005
        // E31 T5h: the original's loop draws a computer's kind before its row
        // (`random_between(0, 2)` at 0x4C0214); a human's is 3 (0x4C01D3).
        let kind = if seat.human {
            HUMAN_KIND
        } else {
            let drawn = u8::try_from(draws.below(u32::from(COMPUTER_KINDS))).unwrap_or(0);
            // E31 T7f6 (AI-Q104, `ADV-QUIRK-95`): the map's kind where it sets one. The draw is
            // made and dropped, so every later draw of the build stays where it was and such a
            // game differs by the kind alone.
            seat.start.kind.map_or(drawn, ComputerKind::number)
        };
        built.adventure.set_kind(id, kind);
        let mut amounts = if seat.human {
            row.human().to_vec()
        } else {
            row.computer().to_vec()
        };
        let first = first_hero(seat, built, id);
        let details = first.and_then(|hero| built.heroes.get(hero.index()));
        firsts.push(first.zip(details.map(|details| details.hero_type)));
        let bonus = seat.bonus.zip(params).map(|(choice, params)| {
            // rule: GAM-BON-001
            // D-91 (decision 55): without a first hero Random draws gold or resource only.
            let bonus = match choice {
                BonusChoice::Artifact => Bonus::Artifact,
                BonusChoice::Gold => Bonus::Gold,
                BonusChoice::Resource => Bonus::Resource,
                BonusChoice::Random => match first.map_or(1 + draws.below(2), |_| draws.below(3)) {
                    0 => Bonus::Artifact,
                    1 => Bonus::Gold,
                    _ => Bonus::Resource,
                },
            };
            let given = give(
                rules,
                params,
                (seat, id),
                (bonus, first),
                built,
                &mut amounts,
                draws,
            );
            gifts.extend(given.map(|given| (id, given)));
            bonus
        });
        if let Some(params) = params {
            cut(&mut amounts, seat.handicap, params);
        }
        treasuries.push(amounts);
        bonuses.push(bonus);
    }
    Started {
        treasuries,
        bonuses,
        gifts,
        first: firsts,
    }
}

/// Gives `player`'s drawn `bonus` (design note §42 to §44): the gold, the faction's resource or
/// the treasure on its first hero `first` (none: nothing, `ADV-QUIRK-70`), which it returns.
fn give(
    rules: &GameRuleset,
    params: &StartParams,
    (seat, player): (&PlayerSetup, PlayerId),
    (bonus, first): (Bonus, Option<HeroId>),
    built: &mut Built<'_>,
    amounts: &mut [u32],
    draws: &mut Rng,
) -> Option<BonusArtifact> {
    match bonus {
        Bonus::Gold => {
            // rule: GAM-BON-002
            let [low, high] = params.gold_range;
            let gold = params
                .gold_unit
                .saturating_mul(draws.range_inclusive(low, high));
            add(amounts, usize::from(params.gold.raw()), gold);
        }
        Bonus::Resource => {
            // rule: GAM-BON-003
            let tavern = built.pool.tavern_mut(player);
            let entry = faction(&seat.start, tavern, draws)
                .and_then(|faction| rules.adventure().bonus_resource(faction));
            if let Some(entry) = entry {
                let [low, high] = entry.range;
                let amount = draws.range_inclusive(low, high);
                for resource in &entry.resources {
                    add(amounts, usize::from(resource.raw()), amount);
                }
            }
        }
        Bonus::Artifact => {
            // rule: GAM-BON-004
            // A-66 accepted (decision 57, `ADV-QUIRK-70`): no first hero, nothing drawn or given.
            let hero = first.and_then(|id| built.heroes.get_mut(id.index()));
            let (id, hero) = first.zip(hero)?;
            let core = rules.core();
            let drawn = built
                .adventure
                .draw_start_artifact(core, params.artifact, draws);
            // A refused give (no room: never at a start) gives nothing (design note §44).
            return drawn.map(|artifact| {
                let place = first_position(hero, core, artifact).map_or(
                    ArtifactPlace::Backpack(hero.backpack.len()),
                    ArtifactPlace::Worn,
                );
                h3_heroes::apply_change(hero, core, HeroChange::AddArtifact(artifact.into()));
                BonusArtifact {
                    hero: id,
                    artifact,
                    place,
                }
            });
        }
    }
    None
}

/// Adds `amount` to the resource at `index` (a core resource's: always there), saturating at the
/// treasury's bound.
fn add(amounts: &mut [u32], index: usize, amount: u32) {
    amounts
        .get_mut(index)
        .into_iter()
        .for_each(|held| *held = held.saturating_add(amount).min(h3_adventure::MAX_GAIN));
}

/// `player`'s faction for its bonus Resource (design note §43): its resolved one (TWN-SET-001:
/// a fixed choice, or a `Random` one its start read), else, for a `Random` choice no start read,
/// drawn now from the setup stream, uniform over its factions, and kept as the player's (its
/// first tavern fill reads it and draws none); none without a choice. `tavern` is the player's
/// part of the pool (every player has one).
fn faction(
    start: &PlayerStart,
    tavern: Option<&mut PlayerTavern>,
    draws: &mut Rng,
) -> Option<h3_content::FactionId> {
    tavern.and_then(|tavern| {
        // The setup's checks: a `Random` choice has factions (TWN-SET-001).
        if tavern.faction.is_none() && start.choice == Some(FactionChoice::Random) {
            let drawn = usize::try_from(draws.below(start.factions.len())).unwrap_or(usize::MAX);
            tavern.faction = start.factions.iter().nth(drawn);
        }
        tavern.faction
    })
}

/// `player`'s first hero (design note §44; D-92, decision 55; the original's game +0x1F844): for
/// a human player whose main town generates its hero from a fixed pick, the player's hero of the
/// picked type; else its first hero in hero id order, so its first placed or random hero in the
/// setup's order (`GameSetup::heroes`, the map's object order) before its main town's generated
/// hero; none without a hero.
fn first_hero(seat: &PlayerSetup, built: &Built<'_>, player: PlayerId) -> Option<HeroId> {
    let owned = || built.part.heroes.iter().filter(move |h| h.owner == player);
    let generates = seat.start.main_town.is_some_and(|town| town.generates_hero);
    let picked = seat.start.pick.filter(|_| seat.human && generates);
    let of_pick = picked.and_then(|pick| {
        owned()
            .find(|h| {
                built
                    .heroes
                    .get(h.id.index())
                    .is_some_and(|details| details.hero_type == pick)
            })
            .map(|h| h.id)
    });
    of_pick.or_else(|| owned().map(|h| h.id).min())
}

/// Cuts each amount to the handicap's share (GAM-HCP-001, design note §41 step 3): trunc(fl(r ×
/// f)), f the share's 53-bit double (`X87::ratio(kept, 100, 53)`; A-65 accepted, `ADV-QUIRK-69`:
/// Severe's 0.7 gives one below 70 % for some amounts); none for no handicap.
// rule: GAM-HCP-001
fn cut(amounts: &mut [u32], handicap: Handicap, params: &StartParams) {
    let Some(kept) = kept(handicap, params) else {
        return;
    };
    let factor = share(kept);
    for amount in amounts {
        let cut = X87::int(u64::from(*amount)).times(factor).trunc();
        *amount = u32::try_from(cut).unwrap_or(u32::MAX);
    }
}

/// The percent of every amount `handicap` keeps by `params` (Mild's, Severe's: 85, 70); none for
/// no handicap (GAM-HCP-001, -002; the day's income's since E10 T15b).
pub(crate) const fn kept(handicap: Handicap, params: &StartParams) -> Option<u8> {
    match handicap {
        Handicap::None => None,
        Handicap::Mild => Some(params.handicaps[0]),
        Handicap::Severe => Some(params.handicaps[1]),
    }
}

/// The double the original multiplies by for a share of `kept` percent: the 53-bit rounding of
/// `kept / 100` (design note §45; 85 is 0x3FEB333333333333, 70 is 0x3FE6666666666666).
pub(crate) fn share(kept: u8) -> X87 {
    X87::ratio(u32::from(kept), 100, DOUBLE_BITS).unwrap_or(X87::ONE)
}
