//! Random play on imported maps (E08 T8b2a): a strategy for playable maps (generated, written,
//! read back and imported, heroes of several players) and a random-play driver through
//! `h3-game`, with the properties of what a command may do (`docs/05-testing.md`): atomicity,
//! legality consistency (`legal_commands`, and `legal_moves` per hero), ownership isolation,
//! conservation (armies; since E08 T13b treasuries, which change only by a visit's gains, and
//! since T14b an accepted offer's price), clone equivalence and determinism; since T14b with the
//! pending decisions (a Cartographer's offer) and their answers; since T15a with observatories,
//! Keymaster's tents and their keys, and border guards with the second offer; since T15b with
//! border gates, crossed by their key's holders and visited from a neighbour by the others; since
//! T19a with battles between two players' heroes, which the driver plays as the owner of the side
//! to act (a battle's outcome changes armies, removes heroes and moves a surrender's gold); since
//! T19b2 with runs of fighting steps that bring heroes together and play their battles mostly to
//! a victory, with hero casts, and heroes with Eagle Eye, Necromancy and Wisdom of their own, so
//! that winners capture, raise and learn (`the_plans_play_battles_to_a_victory`); since T20b3b1
//! with wandering monsters and special grounds (their offers to join, to join for gold and to
//! flee, groups joining, and their battles, whose unowned side the driver plays as the system
//! actor); since T21a with guarded piles (their questions, and their battles won and lost); since
//! T52 with management (increment 6): a mate of the first hero beside it with Scholar, spells and
//! Elixir of Life's parts, a full army whose join opens the army dialog, the meetings, the
//! management commands listed and arbitrary ones, the invariants of every state, management's
//! effects and a move's inverse (`the_plans_meet_and_manage`); since T64b with increment 7's
//! objects, one of each class and guarded ones ([`REWARDS`]): their decisions answered, their
//! gains conserved, and the invariants of the visits' state ([`check_rewards`],
//! `the_plans_visit_every_kind_and_answer_every_decision`); since T86b1 with increment 9's objects
//! ([`ECONOMY`]) and weeks and months of play: the flags, the mines' questions, battles and Leave
//! Guards, the boats bought and built, the weekly visits, the week's step and a creature month's
//! monsters met as placed ones (`the_plans_flag_guard_build_and_grow`); since T96b1 with increment
//! 10's dwellings and hiring (`the_plans_visit_dwellings_and_hire`); since E09 T9b1 with towns
//! ([`TownPlan`], [`Step::Town`]): own towns entered, undefended ones captured, sieges against a
//! garrison and against a visitor with the garrison merged, won and lost, the Capitol's limit, and
//! the towns' invariants ([`check_towns`], the entrances in [`check_invariants`], the store of
//! towns in the forks; `the_plans_capture_and_besiege_towns`). What a viewer may learn is
//! T8b2b's ([`super::view`]), on the same maps and driver (without the towns until E09 T9b2).

use std::ops::RangeInclusive;
use std::sync::{Arc, LazyLock};

use h3_adventure::{
    AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind, AdventureState,
    Bank, BankLevel, BankQuestion, Gift, Holds, MarkLifetime, NothingWhy, ObjectKind, ObjectTypeId,
    Offer, OfferKind, Passage, Pos as TilePos, Reach, Resolved, RewardRecord, StartingResources,
    Turn, Viewers, Visit,
};
use h3_battle::{
    CastTargets, Command, Event, EventKind, Field, cast_targets, castable_spells, second_targets,
};
use h3_content::{
    ArtifactTypeId, COMPUTER_MOVES_INTO_THE_FOG, COMPUTER_QUICK_BATTLE, CreatureFlag,
    CreatureTypeId, FLIGHT_READS_HIDDEN, Formation, HeroEffect, HeroTypeId, ResourceId,
    SIRENS_AGAIN_AFTER_BATTLE,
};
use h3_contracts::{BattleResult, BattleSide, HeroId, PlayerId, TownId};
use h3_game::{
    Actor, Answer, ArenaChoice, ArmyCommand, ArmyRef, ArmySlot, ArtifactPlace, BuildingId,
    BuildingSet, ChestChoice, ChoiceKind, Consent, DecisionView, GameCommand, GameCommandError,
    GameEvent, GameRuleset, GameState, Handicap, HeldStep, HeroChange, HeroStatus, HireAnswer,
    HireSeen, HireTarget, HireView, Manage, MarketSeen, MonthKind, NoopSink, OpenBattle, Position,
    SchoolChoice, Sink, SkillOffer, SlotState, TavernAnswer, TownCommand, TownHeroChange,
    UniversityAnswer, Viewer, apply, hire_range, legal_cast_targets, legal_commands,
    legal_management, legal_moves, observe, split_range,
};
use h3_pack_adventure::{ORIGINAL_PACKS, compile};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::subsequence;
use proptest::test_runner::TestCaseError;

use super::encode::encode;
use super::import::{object, template};
use super::sample;
use super::strategy::version;
use crate::import::codes;
use crate::model::{
    Artifacts, Bits, Body, Buildings, EventBody, HeroBody, Message, MonsterBody, MonsterTreasure,
    RandomDwelling, RawMap, Rewards, Stack, Template, Text, Tile, TimedEvent, TownBody, TownEvent,
    Version,
};
use crate::{Limits, import, parse};

/// The trades and services in the plans (E08 T135b2, increment 14's design note §18): their
/// layout's draw, their step, their listing's oracle, their answers' oracles and their cover test.
mod casts;
/// The town's services in the plans (E09 T60b, the town epic's design note §117): the service
/// towns' layer, drawn apart from [`plan`], and their cover test.
mod services;
mod trades;
/// Travel and the Grail in the plans (E09 T84, the town epic's design note §156): Town Portal's
/// casters, the gated Infernos, the Obelisks, the buried Grail and its carriers, drawn with the
/// service towns; their oracles and their cover test.
mod travel;
/// Visions' reach told after a purchase (E12 T30): what [`check_hire`] accepts after the dialog's
/// close, and its fixed case.
mod visions;
/// The hire oracle's terrain walker, whose hero can move again (ADV-MOV-018), with its fixed case.
mod walkers;
/// The walk streamed and stopped in the plans (F5): every move walked too, and stopped.
mod walks;
pub(super) use casts::{spell_plan, spell_steps};
pub(super) use services::{boat_offsets as town_boat_offsets, service_plan};
pub(super) use trades::{trade_plan, trade_steps};

fn rules(profile: &str) -> GameRuleset {
    let (core, part) = compile(&ORIGINAL_PACKS, profile).unwrap();
    let battle = h3_pack_battle::compile(
        &[
            h3_pack_battle::BASE_PACK,
            h3_pack_battle::AB_PACK,
            h3_pack_battle::SOD_PACK,
        ],
        profile,
    )
    .unwrap();
    let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS, profile).unwrap();
    GameRuleset::new(
        Arc::new(core),
        Arc::new(part),
        Arc::new(battle),
        Arc::new(towns),
    )
    .unwrap()
}

pub(super) static FAITHFUL: LazyLock<GameRuleset> = LazyLock::new(|| rules("base:faithful"));
pub(super) static STRICT: LazyLock<GameRuleset> = LazyLock::new(|| rules("base:strict-fixed"));
/// The faithful rules compiled a second time, for the determinism test.
static FAITHFUL_AGAIN: LazyLock<GameRuleset> = LazyLock::new(|| rules("base:faithful"));

/// The largest map side the strategy makes: small maps keep a case fast, and with the scouting
/// radius of 5 a player still starts with part of one hidden (at the end of a case, players have
/// explored a third to all of their map, two thirds on average).
const MAX_SIDE: u8 = 16;

/// The hero template (the editor's: blocked and visited one column left of the anchor), then the
/// blockers': one tile; two tiles, visited on the left; three tiles around a visited corner.
pub(super) const HERO_TEMPLATE: u32 = 0;
pub(super) const BLOCKERS: [(Mask, Mask); 3] = [
    (&[(0, 0)], &[]),
    (&[(0, 0), (1, 0)], &[(1, 0)]),
    (&[(1, 0), (0, 1), (1, 1)], &[(0, 0)]),
];
/// Blockers' object class: any the import keeps as a blocker (not a hero or a town): a crater
/// (`AVLc*`; E08 T72: the hole, 124 until then, is typed now).
pub(super) const BLOCKER_CLASS: u32 = 118;
/// The kinds of objects a plan lays out (E08 T12b): the blocker, then typed objects whose drawn
/// contents no viewer sees, as class, subclass and a resource body's amount: a wood pile of a
/// drawn amount, 300 gold, a campfire, a Redwood Observatory, the red Keymaster's tent, (E08
/// T14a) a land Cartographer, entered and not from above, (T15a) the red border guard and (T15b)
/// the red border gate. No random resource: its drawn pile type shows. The kinds after the first
/// [`PLAYED`] only the committed maps lay out (E08 T16a, `fixtures.rs`): the other piles of a
/// drawn amount, a random resource, the Pillar of Fire, and the green tent, guard and gate. Then
/// (E08 T20b3b1) the plans' wandering monsters ([`MONSTERS`]: goblins, gogs, pikemen, wolf riders
/// and centaurs, class 54 with the creature's code as the subclass) and special grounds (Cursed
/// Ground and Magic Plains), which the strategy draws by their objects ([`MONSTER_OBJECTS`],
/// [`GROUND_OBJECTS`]): appended, so the committed maps keep their templates. No random monster
/// and no drawn count: the drawn creature and its count's word would show (as a random resource's
/// pile type). Then (E08 T21a) the plans' guarded piles ([`GUARDED`]): 500 gold whose guards ask
/// first and four crystals whose guards fight at once. Then (E08 T64b, increment 7's design note
/// §16) increment 7's kinds ([`REWARDS`]): one of each of its 31 classes, a guarded box, a guarded
/// event that stays, a guarded artifact and a monster with a treasure artifact. Then (E08 T75b,
/// increment 8's design note §15) the sea's kinds ([`SEA`]): the three boats, the four pickups and
/// Favorable Winds. Then (E08 T86b1, increment 9's design note §15) increment 9's kinds
/// ([`ECONOMY`]): the seven mines, the abandoned mine, the Lighthouse, the Shipyard, the three
/// weekly objects and gremlins that never grow. Then (E08 T96b1, increment 10's design note §14)
/// increment 10's kinds ([`DWELLINGS`]): six dwellings, the three random dwellings and the Refugee
/// Camp. Then (E08 T106b1, increment 11's design note §14) increment 11's kinds ([`TELEPORTERS`]):
/// the monoliths of two channels, the Subterranean Gate and the Whirlpool. Then (E08 T116b1,
/// increment 12's design note §16) the map garrisons ([`GARRISONS`]) and (E08 T116b2) the bonus
/// visitables ([`BONUSES`]); then (E08 T125b2a, increment 13's design note §17) the creature banks
/// ([`BANKS`]); then (E09 T40b, the town epic's design note §78) the adventure map's Tavern and the
/// Den of Thieves ([`TAVERNS`]); then (E08 T135b2, increment 14's design note §18) the trades and
/// services ([`TRADES`]); then (E09 T84, the town epic's design note §156) the Obelisk and the
/// Grail ([`TRAVEL`]).
pub(super) const KINDS: [(u32, u32, Option<u32>); 144] = [
    (BLOCKER_CLASS, 0, None),
    (79, 0, Some(0)),
    (79, 6, Some(3)),
    (12, 0, None),
    (58, 0, None),
    (10, 2, None),
    (13, 1, None),
    (9, 2, None),
    (212, 2, None),
    (79, 1, Some(0)),
    (79, 2, Some(0)),
    (79, 3, Some(0)),
    (79, 4, Some(0)),
    (79, 5, Some(0)),
    (79, 6, Some(0)),
    (76, 0, Some(0)),
    (60, 0, None),
    (10, 1, None),
    (9, 1, None),
    (212, 1, None),
    (54, 84, None),
    (54, 44, None),
    (54, 0, None),
    (54, 86, None),
    (54, 14, None),
    (21, 0, None),
    (46, 0, None),
    (79, 6, Some(5)),
    (79, 4, Some(4)),
    (4, 0, None),
    (5, 7, None),
    (6, 0, None),
    (22, 0, None),
    (23, 0, None),
    (26, 0, None),
    (32, 0, None),
    (39, 0, None),
    (41, 0, None),
    (47, 0, None),
    (51, 0, None),
    (61, 0, None),
    (63, 0, None),
    (65, 0, None),
    (66, 0, None),
    (67, 0, None),
    (68, 0, None),
    (69, 0, None),
    (81, 0, None),
    (88, 0, None),
    (89, 0, None),
    (90, 0, None),
    (93, 0, None),
    (100, 0, None),
    (101, 0, None),
    (102, 0, None),
    (104, 0, None),
    (105, 0, None),
    (107, 0, None),
    (108, 0, None),
    (113, 0, None),
    (6, 0, None),
    (26, 0, None),
    (5, 8, None),
    (54, 98, None),
    (8, 0, None),
    (8, 1, None),
    (8, 2, None),
    (29, 0, None),
    (82, 0, None),
    (86, 0, None),
    (59, 0, None),
    (225, 0, None),
    (53, 0, None),
    (53, 1, None),
    (53, 2, None),
    (53, 3, None),
    (53, 4, None),
    (53, 5, None),
    (53, 6, None),
    (53, 7, None),
    (42, 0, None),
    (87, 0, None),
    (112, 0, None),
    (109, 0, None),
    (55, 0, None),
    (54, 28, None),
    (17, 56, None),
    (17, 29, None),
    (17, 12, None),
    (17, 58, None),
    (17, 35, None),
    (20, 0, None),
    (216, 0, None),
    (217, 1, None),
    (218, 6, None),
    (78, 0, None),
    (43, 0, None),
    (43, 1, None),
    (44, 0, None),
    (45, 0, None),
    (45, 1, None),
    (103, 0, None),
    (111, 0, None),
    (33, 0, None),
    (33, 1, None),
    (219, 0, None),
    (219, 1, None),
    (14, 0, None),
    (28, 0, None),
    (30, 0, None),
    (31, 0, None),
    (38, 0, None),
    (48, 0, None),
    (49, 0, None),
    (56, 0, None),
    (64, 0, None),
    (94, 0, None),
    (96, 0, None),
    (110, 0, None),
    (11, 0, None),
    (52, 0, None),
    (92, 0, None),
    (16, 0, None),
    (16, 1, None),
    (16, 2, None),
    (16, 3, None),
    (16, 4, None),
    (16, 5, None),
    (16, 6, None),
    (84, 0, None),
    (25, 0, None),
    (24, 0, None),
    (85, 0, None),
    (95, 0, None),
    (97, 0, None),
    (99, 0, None),
    (221, 0, None),
    (213, 0, None),
    (7, 0, None),
    (2, 0, None),
    (35, 0, None),
    (106, 0, None),
    (57, 0, None),
    (36, 0, None),
];
/// Increment 7's kinds in [`KINDS`] (E08 T64b, increment 7's design note §16): the first of them,
/// and how many. In order: the Arena, Centaur's Axe, a Pandora's Box (experience, gold, Magic Arrow
/// and four pikemen, which open the army dialog for a full army), a Corpse, Marletto Tower, an
/// event (experience and gold for every colour, computers too, removed once it fires), the Garden
/// of Revelation, a Lean To, the Library of Enlightenment, the School of Magic, the Mercenary Camp,
/// the Star Axis, the Pyramid, the five random artifacts, a Scholar of a drawn gift, the three
/// Shrines of a drawn spell, a Magic Arrow scroll, a Learning Stone, a treasure chest, a Tree of
/// Knowledge, a University, a Wagon, the School of War, a Warrior's Tomb and a Witch Hut of every
/// skill; then a box whose two gnolls fight at once, which gives a level's experience, Bless and
/// Prayer (its level-up before its spells, E08 T63b); an event two gnolls guard, which stays and
/// gives Attack and luck; Blackshard of the Dead Knight, whose gnolls ask first; and three savage
/// gnolls with Centaur's Axe as their treasure (ADV-MON-011).
pub(super) const REWARDS: (usize, usize) = (29, 35);
/// The kinds of [`REWARDS`] whose object has one tile, blocked and visited (as [`masks`] gives
/// them): the two events and the monster.
const ONE_TILE_REWARDS: [usize; 3] = [34, 61, 63];
/// The objects of [`REWARDS`] a plan draws: each kind's of a shape with a visitable tile, the
/// events' and the monster's of their one tile.
pub(super) static REWARD_OBJECTS: LazyLock<Vec<usize>> = LazyLock::new(|| {
    (REWARDS.0..REWARDS.0 + REWARDS.1)
        .flat_map(|kind| {
            let one = ONE_TILE_REWARDS.contains(&kind);
            let shapes: &[usize] = if one { &[0] } else { &[1, 2] };
            shapes
                .iter()
                .map(move |shape| BLOCKERS.len() * kind + shape)
        })
        .collect()
});
/// The sea's kinds in [`KINDS`] (E08 T75b, increment 8's design note §15): the first of them, and
/// how many. In order: the boats of the three types (class 8; no objects once imported, the map's
/// empty boats, ADV-SEA-001), Flotsam, the Sea Chest, the Shipwreck Survivor and the Ocean Bottle
/// (ADV-PIK-014 to -017; each one tile, blocked and visited from a neighbour), and Favorable Winds
/// (ADV-SEA-004; a ground, the import's one tile for a picture it does not know).
pub(super) const SEA: (usize, usize) = (64, 8);
/// The boats' objects, by type (one shape: [`masks`] gives a boat its one tile; the import takes
/// the template's visitable tile as the boat's).
pub(super) const BOAT_OBJECTS: [usize; 3] = [
    BLOCKERS.len() * SEA.0,
    BLOCKERS.len() * (SEA.0 + 1),
    BLOCKERS.len() * (SEA.0 + 2),
];
/// The sea's four pickups' objects (Flotsam, the Sea Chest, the Shipwreck Survivor, the Ocean
/// Bottle), each of its one tile.
pub(super) const PICKUP_OBJECTS: [usize; 4] = [
    BLOCKERS.len() * (SEA.0 + 3),
    BLOCKERS.len() * (SEA.0 + 4),
    BLOCKERS.len() * (SEA.0 + 5),
    BLOCKERS.len() * (SEA.0 + 6),
];
/// Favorable Winds' object (no tile blocked or visited, as a special ground's).
pub(super) const WINDS_OBJECT: usize = BLOCKERS.len() * (SEA.0 + 7);
/// Increment 9's kinds in [`KINDS`] (E08 T86b1, increment 9's design note §15): the first of them,
/// and how many. In order: the mines of the seven resources (class 53 by subclass; ADV-OWN-001,
/// ADV-MIN-002, GAM-RES-003), the abandoned mine (53.7, of a set [`body`] draws from its
/// identifier; ADV-MIN-003), the Lighthouse (ADV-OWN-005), the Shipyard (ADV-SHY-001 to -003), the
/// Windmill, the Water Wheel and the Mystical Garden (ADV-WEK-001 to -003), and twelve hostile
/// gremlins that never grow (ADV-MON-013's exception).
pub(super) const ECONOMY: (usize, usize) = (72, 14);
/// The ownable kinds of [`ECONOMY`] (the mines, the abandoned mine, the Lighthouse, the
/// Shipyard): their owners at load come from the plan's [`Plan::owners`].
const OWNABLE: RangeInclusive<usize> = ECONOMY.0..=ECONOMY.0 + 9;
/// The gremlins' kind, the last of [`ECONOMY`].
const STILL_MONSTER: usize = ECONOMY.0 + ECONOMY.1 - 1;
/// The objects of [`ECONOMY`] a plan draws: each kind's of a shape with a visitable tile, the
/// gremlins' of their one tile.
pub(super) static ECONOMY_OBJECTS: LazyLock<Vec<usize>> = LazyLock::new(|| {
    (ECONOMY.0..ECONOMY.0 + ECONOMY.1)
        .flat_map(|kind| {
            let shapes: &[usize] = if kind == STILL_MONSTER { &[0] } else { &[1, 2] };
            shapes
                .iter()
                .map(move |shape| BLOCKERS.len() * kind + shape)
        })
        .collect()
});
/// The Shipyard's object visited one column left of its anchor ([`BLOCKERS`]' second shape): a
/// plan's strait puts one on its coast, so that its first offset east of the entrance, two
/// columns, is the strait's water (ADV-SHY-001).
pub(super) const SHIPYARD_OBJECT: usize = BLOCKERS.len() * (ECONOMY.0 + 9) + 1;
/// Increment 10's kinds in [`KINDS`] (E08 T96b1, increment 10's design note §14): the first of
/// them, and how many. In order: the one-creature dwellings (class 17; ADV-DWL-001 to -004) of the
/// Guardhouse (Castle's level 1, Pikemen: free to their owner's visitor, no dialog), the Imp
/// Crucible (Inferno's level 1), the Dwarf Cottage (Rampart's level 2), the Barracks (Castle's
/// level 4) and the Monastery (Castle's level 5, guarded by nine Monks), the Elemental Conflux
/// (class 20, four creatures, guarded by twelve Earth Elementals), the random dwellings not tied to
/// a town (ADV-DWL-005: 216 of a faction set and a level range, 217 of level 2 and a set, 218 of
/// Stronghold and a range, each drawn by [`dwelling_body`] from its identifier) and the Refugee
/// Camp (78; ADV-RFG-001).
pub(super) const DWELLINGS: (usize, usize) = (86, 10);
/// The Refugee Camp's kind, the last of [`DWELLINGS`]: owned by nobody (increment 10's design note
/// §1), its every other kind ownable.
const CAMP: usize = DWELLINGS.0 + DWELLINGS.1 - 1;
/// The objects of [`DWELLINGS`] a plan draws: each kind's of a shape with a visitable tile.
pub(super) static DWELLING_OBJECTS: LazyLock<Vec<usize>> = LazyLock::new(|| {
    (DWELLINGS.0..DWELLINGS.0 + DWELLINGS.1)
        .flat_map(|kind| [1, 2].map(|shape| BLOCKERS.len() * kind + shape))
        .collect()
});

/// Increment 11's kinds in [`KINDS`] (E08 T106b1, increment 11's design note §14): the first of
/// them, and how many. In order: the one-way entrances of channels 0 and 1 (class 43; ADV-TEL-004:
/// channel 1 has no exit, so its entrance never has a candidate), the one-way exit of channel 0
/// (44: it leads nowhere), the two-way monoliths of channels 0 and 1 (45), the Subterranean Gate
/// (103; ADV-TEL-005, paired across the levels, ADV-TEL-002) and the Whirlpool (111; ADV-TEL-006).
/// None has a body (ADV-TEL-001).
pub(super) const TELEPORTERS: (usize, usize) = (96, 7);
/// The teleporters' objects, by kind (one shape each: [`masks`] gives a monolith its one tile,
/// blocked and visited, a gate the original's four tiles visited from the middle of its row, a
/// Whirlpool two tiles of a column, both visited).
pub(super) const TELEPORTER_OBJECTS: [usize; 7] = [
    BLOCKERS.len() * TELEPORTERS.0,
    BLOCKERS.len() * (TELEPORTERS.0 + 1),
    BLOCKERS.len() * (TELEPORTERS.0 + 2),
    BLOCKERS.len() * (TELEPORTERS.0 + 3),
    BLOCKERS.len() * (TELEPORTERS.0 + 4),
    BLOCKERS.len() * (TELEPORTERS.0 + 5),
    BLOCKERS.len() * (TELEPORTERS.0 + 6),
];
/// The teleporters' objects on land ([`TELEPORTER_OBJECTS`] but the Whirlpool's).
const LAND_TELEPORTERS: [usize; 6] = [
    TELEPORTER_OBJECTS[0],
    TELEPORTER_OBJECTS[1],
    TELEPORTER_OBJECTS[2],
    TELEPORTER_OBJECTS[3],
    TELEPORTER_OBJECTS[4],
    TELEPORTER_OBJECTS[5],
];
/// The Whirlpool's object, the last of [`TELEPORTER_OBJECTS`].
pub(super) const WHIRLPOOL_OBJECT: usize = TELEPORTER_OBJECTS[6];

/// Increment 12's map garrisons in [`KINDS`] (E08 T116b1, increment 12's design note §16): the
/// first of them, and how many. In order: the horizontal garrison (33.0), its anti-magic twin
/// (33.1; ADV-GAR-005), and AB's vertical ones (219.0, 219.1), which an RoE map lays out as the
/// horizontal ones of the same subclass ([`garrisons_laid_out`]: RoE has no class 219). Each takes
/// its body from the plan's [`GarrisonPlan`] (owner, army, removable flag; ADV-GAR-001).
pub(super) const GARRISONS: (usize, usize) = (103, 4);
/// The garrisons' objects, by kind (one shape each: [`masks`] gives a horizontal garrison the
/// original's three tiles of its row, entered from the middle one, one left of the anchor, and a
/// vertical one three tiles of its column, entered from the middle one, one above the anchor:
/// `garrisons_map.rs`' templates).
pub(super) const GARRISON_OBJECTS: [usize; 4] = [
    BLOCKERS.len() * GARRISONS.0,
    BLOCKERS.len() * (GARRISONS.0 + 1),
    BLOCKERS.len() * (GARRISONS.0 + 2),
    BLOCKERS.len() * (GARRISONS.0 + 3),
];

/// Increment 12's bonus visitables in [`KINDS`] (E08 T116b2, increment 12's design note §16): the
/// first of them, and how many. In order: the twelve entered on land (ADV-BON-001), the Swan Pond
/// (14), the Faerie Ring (28), the Fountain of Fortune (30), the Fountain of Youth (31), the Idol
/// of Fortune (38), the Magic Spring (48), the Magic Well (49), the Oasis (56), the Rally Flag
/// (64), the Stables (94), the Temple (96) and the Watering Hole (110); then the sea's three,
/// visited from a neighbouring water tile: the Buoy (11), the Mermaids (52) and the Sirens (92).
/// None has a body.
pub(super) const BONUSES: (usize, usize) = (107, 15);
/// The bonus visitables' objects, by kind (one shape each: [`masks`] gives the twelve on land the
/// original's templates, `garrisons_bonuses.rs`' `LAND_BONUSES`, and the sea's three one tile,
/// blocked and visited: the original's Mermaids and Sirens cover three columns of a row, one
/// fits the plans' narrowest strait, as the Whirlpool's).
pub(super) const BONUS_OBJECTS: [usize; 15] = {
    let mut objects = [0; 15];
    let mut i = 0;
    while i < objects.len() {
        objects[i] = BLOCKERS.len() * (BONUSES.0 + i);
        i += 1;
    }
    objects
};
/// How many of [`BONUS_OBJECTS`] stand on land: the first twelve.
pub(super) const BONUSES_ON_LAND: usize = 12;
/// The Stables' object (the tenth of [`BONUS_OBJECTS`]): a plan gives the hero it stands near
/// Cavaliers in one case of two ([`Bonuses::cavaliers`]), so that its visits upgrade them.
pub(super) const STABLES_OBJECT: usize = BONUS_OBJECTS[9];
/// The Cavaliers' code (the Stables' `from`, ADV-BON-005).
const CAVALIER: u16 = 10;

/// Increment 13's creature banks in [`KINDS`] (E08 T125b2a, increment 13's design note §17): the
/// first of them, and how many. In order: the nine on land, entered (ADV-BNK-001): class 16's
/// seven by subclass (the Cyclops Stockpile, the Dwarven Treasury, the Griffin Conservatory, the
/// Imp Cache, the Medusa Stores, the Naga Bank, the Dragon Fly Hive), the Crypt (84) and Dragon
/// Utopia (25); then the sea's two: the Derelict Ship (24), entered from a boat, and the Shipwreck
/// (85), visited from a neighbouring tile, a boat's or the coast's (ADV-MOV-009). None has a body:
/// the build draws each one's level, artifacts and guards (ADV-BNK-002).
pub(super) const BANKS: (usize, usize) = (122, 11);
/// The creature banks' objects, by kind (one shape each: [`masks`] gives the nine on land the
/// original's templates, `banks.rs`' `LAND_BANKS`, the Crypt's first picture's, and the sea's two
/// one tile, blocked and visited: the Derelict Ship's two columns would close the plans'
/// narrowest strait, as the Whirlpool's three).
pub(super) const BANK_OBJECTS: [usize; 11] = {
    let mut objects = [0; 11];
    let mut i = 0;
    while i < objects.len() {
        objects[i] = BLOCKERS.len() * (BANKS.0 + i);
        i += 1;
    }
    objects
};
/// How many of [`BANK_OBJECTS`] stand on land: the first nine.
pub(super) const BANKS_ON_LAND: usize = 9;
/// Dragon Utopia's blocked tiles (`banks.rs`' `LAND_BANKS`, `AVSutop0.def`): three rows, entered
/// one column left of the anchor.
const UTOPIA_BLOCKED: Mask = &[
    (1, 0),
    (2, 0),
    (3, 0),
    (1, 1),
    (2, 1),
    (3, 1),
    (4, 1),
    (5, 1),
    (0, 2),
    (1, 2),
    (2, 2),
    (3, 2),
];

/// The town epic's increment 4 kinds in [`KINDS`] (E09 T40b, the town epic's design note §78): the
/// first of them, and how many. In order: the adventure map's Tavern (95), visited from a
/// neighbour (ADV-VIS-007: its visit opens the tavern decision, GAM-DEC-010), and the Den of
/// Thieves (97), entered (ADV-VIS-008: its visit shows the Thieves' Guild at everything,
/// TWN-TAV-009). Neither has a body.
pub(super) const TAVERNS: (usize, usize) = (133, 2);
/// The map Tavern's object (the original's template, `taverns.rs`' `PICTURES`: two tiles of a row,
/// visited on the left one, from a neighbour).
pub(super) const TAVERN_OBJECT: usize = BLOCKERS.len() * TAVERNS.0;
/// The Den of Thieves' object (the original's template: two tiles of a row, entered on the anchor).
pub(super) const DEN_OBJECT: usize = BLOCKERS.len() * (TAVERNS.0 + 1);

/// Increment 14's trades and services in [`KINDS`] (E08 T135b2, increment 14's design note §18):
/// the first of them, and how many. In order: the Trading Post (99) and the snow one (221), the
/// Freelancer's Guild (213), the Black Market (7), the Altar of Sacrifice (2), the Hill Fort (35)
/// and the War Machine Factory (106), each entered (ADV-OBJ-003). None has a body: the build draws
/// each Black Market's stock (ADV-MKT-006).
pub(super) const TRADES: (usize, usize) = (135, 7);
/// The trades' and services' objects, by kind (the original's templates, `trades.rs`'
/// [`PICTURES`](super::trades::PICTURES): two tiles of a row entered on the anchor, but the
/// factory's entered on the left one and the Freelancer's Guild's three entered on the middle).
pub(super) const TRADE_OBJECTS: [usize; 7] = {
    let mut objects = [0; 7];
    let mut i = 0;
    while i < objects.len() {
        objects[i] = BLOCKERS.len() * (TRADES.0 + i);
        i += 1;
    }
    objects
};
/// The snow Trading Post's and the Freelancer's Guild's objects, AB's classes ([`TRADE_OBJECTS`]'
/// second and third): an RoE plan lays out the Trading Post (99) for either.
pub(super) const AB_TRADES: [usize; 2] = [TRADE_OBJECTS[1], TRADE_OBJECTS[2]];

/// The town epic's increment 8 kinds in [`KINDS`] (E09 T84, the town epic's design note §156):
/// the first of them, and how many. In order: the Obelisk (57; TWN-OBL-001), one tile blocked and
/// entered (the original's template, `AvXOblG`), no body; and the Grail (36; TWN-GRL-001), which
/// neither blocks nor is visited, its body's radius 0, so that the Grail lies buried on its tile
/// with no draw. The plans lay them out from [`travel::Travel`].
pub(super) const TRAVEL: (usize, usize) = (142, 2);
/// The Obelisk's object ([`TRAVEL`]' first kind).
pub(super) const OBELISK_OBJECT: usize = BLOCKERS.len() * TRAVEL.0;
/// The Grail's object ([`TRAVEL`]' second kind).
pub(super) const GRAIL_OBJECT: usize = BLOCKERS.len() * (TRAVEL.0 + 1);

/// Whether an object of kind `kind` is ownable, its owner at load from the plan's
/// [`Plan::owners`]: [`OWNABLE`]'s (E08 T86b1) and (E08 T96b1) a dwelling or a random dwelling of
/// [`DWELLINGS`] (not the camp), as the import's ownable kinds (ADV-OWN-001).
fn ownable(kind: usize) -> bool {
    OWNABLE.contains(&kind) || (DWELLINGS.0..CAMP).contains(&kind)
}
/// The plans' wandering monsters (E08 T20b3b1), by kind: the count, the disposition (0 compliant,
/// 1 friendly, 2 aggressive, 3 hostile, 4 savage), whether it never flees, and its treasure's
/// gold. Six compliant goblins join most heroes (aggression −4, ADV-MON-007); fourteen hostile
/// gogs with 100 gold mostly fight; five aggressive pikemen are weak, so they offer to flee from
/// most heroes or join one that holds pikemen; eight savage wolf riders never flee, so they fight;
/// four friendly centaurs with 50 gold join, join for gold (Diplomacy), flee or fight.
pub(super) const MONSTERS: [(usize, u16, u8, bool, i32); 5] = [
    (20, 6, 0, false, 0),
    (21, 14, 3, false, 100),
    (22, 5, 2, false, 0),
    (23, 8, 4, true, 0),
    (24, 4, 1, false, 50),
];
/// The monsters' objects (one shape: [`masks`] gives a monster its one tile, blocked and visited).
pub(super) const MONSTER_OBJECTS: [usize; 5] = [
    BLOCKERS.len() * 20,
    BLOCKERS.len() * 21,
    BLOCKERS.len() * 22,
    BLOCKERS.len() * 23,
    BLOCKERS.len() * 24,
];
/// The special grounds' objects (no tile blocked or visited: [`masks`]; the import's ground lies on
/// its anchor, an unknown picture's one tile).
pub(super) const GROUND_OBJECTS: [usize; 2] = [BLOCKERS.len() * 25, BLOCKERS.len() * 26];
/// The plans' guarded piles (E08 T21a, ADV-PIK-004), by kind: whether the guards ask first (the
/// message has a text) and their stacks by slot as creature code and count. Eight gremlins and two
/// gnolls ask before they guard 500 gold, weak enough that most heroes beat them; twenty
/// skeletons fight at once for four crystals, strong enough that many heroes lose.
pub(super) const GUARDED: [(usize, bool, Guard); 2] = [
    (27, true, [(0, 28, 8), (3, 98, 2)]),
    (28, false, [(2, 56, 20), (2, 56, 0)]),
];
/// A guarded pile's two stacks as slot, creature code and count (a count of 0: no stack).
pub(super) type Guard = [(u8, u16, u16); 2];
/// The guarded piles' objects, of a shape with a visitable tile.
pub(super) const GUARDED_OBJECTS: [usize; 4] = [
    BLOCKERS.len() * 27 + 1,
    BLOCKERS.len() * 27 + 2,
    BLOCKERS.len() * 28 + 1,
    BLOCKERS.len() * 28 + 2,
];
/// The kinds the strategy's plans draw: the first nine.
const PLAYED: usize = 9;
/// The objects a plan may lay out: object `i` has the shape `BLOCKERS[i % 3]` and the kind
/// `KINDS[i / 3]`, and the template `1 + i` (the blockers keep templates 1 to 3). The strategy
/// draws the first `OBJECTS`, of the [`PLAYED`] kinds.
pub(super) const OBJECTS: usize = BLOCKERS.len() * PLAYED;
/// The land Cartographers of a shape with a visitable tile (E08 T14b): a plan draws them more
/// often, so that random play enters charts.
const CHARTS: [usize; 2] = [BLOCKERS.len() * 6 + 1, BLOCKERS.len() * 6 + 2];
/// The observatories, red tents, red guards and (E08 T15b) red gates of a shape with a visitable
/// tile (T15a): a plan draws them more often too, and puts a tent, a guard and a gate near its
/// first hero in three cases of four, so that random play takes keys, passes guards and meets
/// gates with and without the key.
const KEYS: [usize; 8] = [
    BLOCKERS.len() * 4 + 1,
    BLOCKERS.len() * 4 + 2,
    BLOCKERS.len() * 5 + 1,
    BLOCKERS.len() * 5 + 2,
    BLOCKERS.len() * 7 + 1,
    BLOCKERS.len() * 7 + 2,
    BLOCKERS.len() * 8 + 1,
    BLOCKERS.len() * 8 + 2,
];

/// A template mask's tiles, as `(column, row)` left of and above the anchor.
pub(super) type Mask = &'static [(u8, u8)];

/// The blocked and visitable masks of object `object` ([`OBJECTS`]): its shape's
/// ([`BLOCKERS`]), but a monster's one tile, blocked and visited, and nothing of a special
/// ground's, which neither blocks nor is visited (E08 T20b3b1); an event's one tile too (E08
/// T64b: as the shipped maps' events, which the import keeps apart from the movement's masks);
/// (E08 T75b) a boat's and a sea pickup's one tile, and nothing of Favorable Winds'; (E08 T106b1) a
/// monolith's one tile, a Subterranean Gate's anchor, the two tiles left of it and the one above
/// the middle one, visited on the middle one (the original's template, `teleporters_map.rs`), and
/// a Whirlpool's anchor and the tile above it, both visited (the original's covers three columns
/// of two rows: one column fits the plans' narrowest strait); (E08 T116b1) a horizontal garrison's
/// three tiles of its row, visited on the middle one, a vertical one's three of its column,
/// visited on the middle one (the original's templates); (E08 T116b2) the land bonus
/// visitables' original templates (`garrisons_bonuses.rs`' `LAND_BONUSES`: one tile for the
/// Fountain of Fortune, the Idol and the Magic Well; two of a row visited on the left for the Swan
/// Pond, the Faerie Ring and the Temple, on the anchor for the Rally Flag and the Stables, on both
/// for the Magic Spring's two entrances; two rows of two visited on the anchor for the Fountain of
/// Youth, on its row for the Oasis; four of a row, all visited, for the Watering Hole) and the
/// sea's three one tile ([`BONUS_OBJECTS`]); (E08 T125b2a) the land banks' original templates
/// (`banks.rs`' `LAND_BANKS`: two tiles of a row, entered on the left for the Cyclops Stockpile,
/// the Medusa Stores and the Naga Bank, on the anchor for the Griffin Conservatory and the Imp
/// Cache; three of a row entered on the middle one for the Dwarven Treasury and the Crypt; the
/// Dragon Fly Hive's one left of the anchor; Dragon Utopia's twelve, [`UTOPIA_BLOCKED`]) and the
/// sea's two one tile ([`BANK_OBJECTS`]); (E09 T40b) the map Tavern's and the Den's original
/// templates (two tiles of a row, visited on the left one for the Tavern, on the anchor for the
/// Den: [`TAVERN_OBJECT`], [`DEN_OBJECT`]); (E08 T135b2) the trades' and services' (two tiles of a
/// row entered on the anchor, the factory's on the left one, the Freelancer's Guild's three
/// entered on the middle one: [`TRADE_OBJECTS`]); (E09 T84) the Obelisk's one tile, blocked and
/// visited, and nothing of the Grail's ([`TRAVEL`]).
pub(super) fn masks(object: usize) -> (Mask, Mask) {
    let (class, subclass, _) = KINDS[object / BLOCKERS.len()];
    match (class, subclass) {
        (16, 0 | 4 | 5) => return (&[(0, 0), (1, 0)], &[(1, 0)]),
        (16, 2 | 3) => return (&[(0, 0), (1, 0)], &[(0, 0)]),
        (16, 1) | (84, _) => return (&[(0, 0), (1, 0), (2, 0)], &[(1, 0)]),
        (16, _) => return (&[(1, 0)], &[(1, 0)]),
        (25, _) => return (UTOPIA_BLOCKED, &[(1, 0)]),
        (24 | 85, _) => return (&[(0, 0)], &[(0, 0)]),
        _ => {}
    }
    match class {
        54 | 26 | 8 | 29 | 82 | 86 | 59 | 43 | 44 | 45 | 57 => (&[(0, 0)], &[(0, 0)]),
        30 | 38 | 49 | 11 | 52 | 92 => (&[(0, 0)], &[(0, 0)]),
        14 | 28 | 96 | 95 => (&[(0, 0), (1, 0)], &[(1, 0)]),
        64 | 94 | 97 => (&[(0, 0), (1, 0)], &[(0, 0)]),
        48 => (&[(0, 0), (1, 0)], &[(0, 0), (1, 0)]),
        31 => (&[(0, 0), (1, 0), (0, 1), (1, 1)], &[(0, 0)]),
        56 => (&[(0, 0), (1, 0), (0, 1), (1, 1)], &[(0, 0), (1, 0)]),
        110 => (
            &[(0, 0), (1, 0), (2, 0), (3, 0)],
            &[(0, 0), (1, 0), (2, 0), (3, 0)],
        ),
        103 => (&[(0, 0), (1, 0), (2, 0), (1, 1)], &[(1, 0)]),
        111 => (&[(0, 0), (0, 1)], &[(0, 0), (0, 1)]),
        33 => (&[(0, 0), (1, 0), (2, 0)], &[(1, 0)]),
        219 => (&[(0, 0), (0, 1), (0, 2)], &[(0, 1)]),
        // E08 T135b2: the trades and services ([`TRADE_OBJECTS`]).
        99 | 221 | 7 | 2 | 35 => (&[(0, 0), (1, 0)], &[(0, 0)]),
        106 => (&[(0, 0), (1, 0)], &[(1, 0)]),
        213 => (&[(0, 0), (1, 0), (2, 0)], &[(1, 0)]),
        21 | 46 | 225 | 36 => (&[], &[]),
        _ => BLOCKERS[object % BLOCKERS.len()],
    }
}

/// The body of an object of kind `kind`: a pile's amount (and since E08 T21a its message with
/// guards, [`GUARDED`]), a monster's data ([`MONSTERS`]; its identifier, which AB and SoD store,
/// `identifier`), (E08 T64b) increment 7's ([`reward_body`]), (E08 T75b) the Ocean Bottle's
/// message, else none.
fn body(kind: usize, v: Version, identifier: u32) -> Body {
    if (REWARDS.0..REWARDS.0 + REWARDS.1).contains(&kind) {
        return reward_body(kind, v, identifier);
    }
    if (ECONOMY.0..ECONOMY.0 + ECONOMY.1).contains(&kind) {
        return economy_body(kind, v, identifier);
    }
    if (DWELLINGS.0..DWELLINGS.0 + DWELLINGS.1).contains(&kind) {
        return dwelling_body(kind, v, identifier);
    }
    if kind == SEA.0 + 6 {
        return Body::Sign(Text(b"Ahoy".to_vec()));
    }
    // E09 T84: the Grail of radius 0, buried on its tile (TWN-GRL-001).
    if kind == TRAVEL.0 + 1 {
        return Body::Grail { radius: 0 };
    }
    if let Some(&(_, count, disposition, never_flees, gold)) = MONSTERS.iter().find(|m| m.0 == kind)
    {
        return Body::Monster(MonsterBody {
            identifier: (v != Version::RoE).then_some(identifier),
            count,
            disposition,
            treasure: (gold > 0).then(|| MonsterTreasure {
                resources: [0, 0, 0, 0, 0, 0, gold],
                ..MonsterTreasure::default()
            }),
            never_flees,
            no_growth: false,
        });
    }
    let message = GUARDED
        .iter()
        .find(|g| g.0 == kind)
        .map(|&(_, asks, stacks)| {
            let mut guards = vec![None; 7];
            for (slot, creature, count) in stacks.into_iter().filter(|s| s.2 > 0) {
                guards[usize::from(slot)] = Some(Stack { creature, count });
            }
            Message {
                text: Text(if asks { b"Fight?".to_vec() } else { Vec::new() }),
                guards: Some(guards),
            }
        });
    KINDS[kind]
        .2
        .map_or(Body::None, |amount| Body::Resource { message, amount })
}
/// The body of an object of increment 7's kind `kind` ([`REWARDS`]; E08 T64b), of a map of
/// version `v`, with the monster's `identifier`.
fn reward_body(kind: usize, v: Version, identifier: u32) -> Body {
    let gnolls = |count| {
        let mut guards = vec![None; 7];
        guards[0] = Some(Stack {
            creature: 98,
            count,
        });
        guards
    };
    let gold = |amount| [0, 0, 0, 0, 0, 0, amount];
    match kind {
        30 | 42..=46 => Body::Artifact(None),
        31 => Body::Pandora {
            message: None,
            rewards: Rewards {
                experience: 500,
                resources: gold(500),
                spells: vec![15],
                creatures: vec![Stack {
                    creature: 0,
                    count: 4,
                }],
                ..Rewards::default()
            },
        },
        34 => Body::Event(EventBody {
            message: None,
            rewards: Rewards {
                experience: 300,
                resources: gold(300),
                ..Rewards::default()
            },
            players: u8::MAX,
            computer: true,
            remove_after_visit: true,
        }),
        47 => Body::Scholar { kind: -1, code: 0 },
        48..=50 => Body::Shrine {
            spell: u32::from(u8::MAX),
        },
        51 => Body::Scroll {
            message: None,
            spell: 15,
        },
        59 => Body::WitchHut(Bits(if v == Version::RoE {
            Vec::new()
        } else {
            vec![0xFF, 0xFF, 0xFF, 0x0F]
        })),
        60 => Body::Pandora {
            message: Some(Message {
                text: Text(Vec::new()),
                guards: Some(gnolls(2)),
            }),
            rewards: Rewards {
                experience: 1500,
                spells: vec![41, 48],
                ..Rewards::default()
            },
        },
        61 => Body::Event(EventBody {
            message: Some(Message {
                text: Text(Vec::new()),
                guards: Some(gnolls(2)),
            }),
            rewards: Rewards {
                luck: 1,
                primary: [1, 0, 0, 0],
                ..Rewards::default()
            },
            players: u8::MAX,
            computer: true,
            remove_after_visit: false,
        }),
        62 => Body::Artifact(Some(Message {
            text: Text(b"Fight?".to_vec()),
            guards: Some(gnolls(2)),
        })),
        63 => Body::Monster(MonsterBody {
            identifier: (v != Version::RoE).then_some(identifier),
            count: 3,
            disposition: 4,
            treasure: Some(MonsterTreasure {
                artifact: Some(7),
                ..MonsterTreasure::default()
            }),
            never_flees: true,
            no_growth: false,
        }),
        _ => Body::None,
    }
}

/// The body of an object of increment 9's kind `kind` ([`ECONOMY`]; E08 T86b1), neutral: a mine's
/// and an ownable's owner (set by [`lay_out`] from [`Plan::owners`]), an abandoned mine's set (one
/// to all seven resources, by its identifier), the gremlins' data (their identifier, which AB and
/// SoD store, `identifier`); the weekly objects' none.
fn economy_body(kind: usize, v: Version, identifier: u32) -> Body {
    match kind - ECONOMY.0 {
        0..=6 => Body::Mine {
            owner: NEUTRAL_OWNER,
        },
        7 => Body::AbandonedMine(Bits(vec![
            u8::try_from(identifier % 127).unwrap() + 1,
            0,
            0,
            0,
        ])),
        8 | 9 => Body::Owned {
            owner: NEUTRAL_OWNER,
        },
        13 => Body::Monster(MonsterBody {
            identifier: (v != Version::RoE).then_some(identifier),
            count: 12,
            disposition: 3,
            treasure: None,
            never_flees: false,
            no_growth: true,
        }),
        _ => Body::None,
    }
}

/// The body of an object of increment 10's kind `kind` ([`DWELLINGS`]; E08 T96b1), neutral: a
/// dwelling's owner (set by [`lay_out`] from [`Plan::owners`]); a random dwelling's owner, faction
/// set (216 and 217: one of the eight base factions, codes 0 to 7, in a map's set of its version's
/// bytes) and level range (216 and 218: one level, codes 0 to 6), by its `identifier`; the camp's
/// none. One outcome each, varied over the objects: the dwelling a random one becomes is a draw of
/// the setup stream that every viewer of its tiles sees (its type), which the hygiene property's
/// hidden differences (the seed, the other players' armies drawn before it) would move
/// (`view.rs`).
fn dwelling_body(kind: usize, v: Version, identifier: u32) -> Body {
    let mut set = vec![0; v.faction_bytes()];
    set[0] = 1 << (identifier % 8);
    let level = u8::try_from(identifier / 8 % 7).unwrap();
    let faction = Some((0, Some(Bits(set))));
    let (low, high) = (level, level);
    let random = |faction, levels| {
        Body::RandomDwelling(RandomDwelling {
            owner: NEUTRAL_OWNER,
            faction,
            levels,
        })
    };
    match kind - DWELLINGS.0 {
        0..=5 => Body::Owned {
            owner: NEUTRAL_OWNER,
        },
        6 => random(faction, Some((low, high))),
        7 => random(faction, None),
        8 => random(None, Some((low, high))),
        _ => Body::None,
    }
}

/// A random dwelling's outcome ([`dwelling_outcomes`]): the dwelling type, its blocked and
/// visitable cells as `(column, row)` left of and above the anchor, and its shift.
type Outcome = (ObjectTypeId, Vec<(u8, u8)>, u8);

/// The tiles and names a random dwelling of kind `kind` (216 to 218 of [`DWELLINGS`]) with `body` may
/// take on the build (E08 T96b1; ADV-DWL-005, increment 10's design note §5): for each faction of
/// its set and each level of its range (the subclass giving 217's level and 218's faction, as the
/// import reads them), the dwelling type its faction's table gives, that type's blocked and
/// visitable cells and its shift. The tables are the faithful rules' (the strict profile's are the
/// same packs').
fn dwelling_outcomes(kind: usize, body: &Body) -> Vec<Outcome> {
    let Body::RandomDwelling(d) = body else {
        return Vec::new();
    };
    let subclass = u8::try_from(KINDS[kind].1).unwrap();
    let factions: Vec<usize> = match &d.faction {
        Some((_, Some(set))) => (0..8).filter(|&b| set.bytes()[0] >> b & 1 == 1).collect(),
        _ => vec![usize::from(subclass)],
    };
    let (low, high) = d.levels.unwrap_or((subclass, subclass));
    let (core, part) = (FAITHFUL.core(), FAITHFUL.adventure());
    let mut outcomes = Vec::new();
    for faction in factions {
        let faction = core.faction_by_key(codes::FACTIONS[faction]).unwrap();
        let table = part.random_dwelling(faction).unwrap();
        for &object_type in &table[usize::from(low)..=usize::from(high)] {
            let kind = &part.object_type(object_type).unwrap().kind;
            let ObjectKind::Dwelling {
                blocked,
                visitable,
                shift,
                ..
            } = *kind
            else {
                unreachable!("a random dwelling's table names a dwelling");
            };
            let cells = blocked.offsets().chain(visitable.offsets()).collect();
            outcomes.push((object_type, cells, shift));
        }
    }
    outcomes
}

/// The tiles of the map of side `side` that the random dwelling with this kind, body and anchor
/// may cover once the build resolves it (E08 T96b1; ADV-DWL-005): every outcome's
/// ([`dwelling_outcomes`]) blocked and visitable cells from the anchor moved by its shift; none for
/// an object of another kind. No hero may stand there (`SetupError::RandomDwellingTile`) and no
/// boat lie there (`SetupError::Boat`).
fn dwelling_reach(kind: usize, body: &Body, (ax, ay, az): Spot, side: u8) -> Vec<Spot> {
    dwelling_outcomes(kind, body)
        .iter()
        .flat_map(|(_, cells, shift)| {
            cells.iter().filter_map(move |&(column, row)| {
                let x = (ax + shift).checked_sub(column).filter(|&x| x < side)?;
                Some((x, ay.checked_sub(row)?, az))
            })
        })
        .collect()
}

/// [`dwelling_reach`] of an object of a laid-out map of side `side` (E08 T96b1), for the hygiene
/// property's changes (`view.rs`).
pub(super) fn object_reach(o: &crate::model::Object, side: u8) -> Vec<Spot> {
    let kind = usize::try_from(o.template.saturating_sub(1)).unwrap() / BLOCKERS.len();
    dwelling_reach(kind, &o.body, (o.pos.x, o.pos.y, o.pos.z), side)
}

/// A neutral ownable object's owner in a map's body.
const NEUTRAL_OWNER: u32 = 0xFF;

/// A tile as column, row and level.
pub(super) type Spot = (u8, u8, u8);
/// An army's seven slots as creature code and count (none: the hero type's starting army).
pub(super) type Slots = Option<Vec<Option<(u16, u16)>>>;

/// A playable map before it is laid out: what the strategy draws.
#[derive(Debug, Clone)]
pub(super) struct Plan {
    pub(super) version: Version,
    pub(super) side: u8,
    pub(super) two_levels: bool,
    /// Terrain, road and river codes for as many tiles as the largest map has, row by row and
    /// level by level; the map takes the first ones.
    pub(super) tiles: Vec<(u8, u8, u8)>,
    /// The playing colours in order, and whether a human may play each.
    pub(super) players: Vec<(u8, bool)>,
    /// Each hero's tile (modulo the map) and army slots (none: its type's starting army); owners
    /// go round the players.
    pub(super) heroes: Vec<(Spot, Slots)>,
    /// Added to each hero's index times 7 (coprime to 128), so the heroes' types differ.
    pub(super) hero_types: u8,
    /// Artifact codes for each hero's backpack, by the hero's index (none or empty: the type's
    /// defaults); a hero with a backpack wears nothing (E08 T19a2a: a battle's capture) but the
    /// Spell Book that skills of its own come with.
    pub(super) backpacks: Vec<Vec<u16>>,
    /// Secondary skills of its own (skill code and level) for each hero, by the hero's index
    /// (none: its type's; E08 T19b2: Necromancy, Eagle Eye and Wisdom more often than the types
    /// have them, so that battles' winners raise creatures and learn spells).
    pub(super) skills: Vec<Option<Vec<(u8, u8)>>>,
    /// Each hero's movement and scouting kit, by the hero's index (none or empty: nothing of its
    /// own; E08 T42): its worn artifacts join its backpack's, its skills join its own skills (a
    /// hero with skills of its own wears the Spell Book as above).
    pub(super) kits: Vec<Kit>,
    /// A stack of Nomads (count) in the army of the hero of this index (modulo the heroes) on an
    /// AB or SoD map (E08 T42: the `ab` pack's terrain walker), its first slot's or its only one.
    pub(super) nomads: Option<(u8, u16)>,
    /// Each object's anchor (modulo the map) and object (shape and kind, [`OBJECTS`]; since E08
    /// T20b3b1 also the monsters' and grounds', [`MONSTER_OBJECTS`], [`GROUND_OBJECTS`]; since
    /// E08 T64b increment 7's, [`REWARD_OBJECTS`]).
    pub(super) blockers: Vec<(Spot, usize)>,
    /// The game's difficulty (E08 T14b), written as the map's (the import's own default is
    /// normal; the tests take the map's): impossible, with no gold to start, in half the cases,
    /// so that Cartographers are refused as well as offered.
    pub(super) difficulty: u8,
    /// (E08 T52) The first hero's exchanges: a mate of its owner beside it, and its full army;
    /// none: neither.
    pub(super) exchange: Option<Exchange>,
    /// (E08 T85b) The map's timed events ([`timed`]); before SoD the map writes no human flag, so
    /// [`lay_out`] sets it.
    pub(super) events: Vec<TimedEvent>,
    /// (E08 T86b1) The owners at load of the ownable objects ([`ownable`]; since E08 T96b1 the
    /// dwellings and random dwellings too): the `n`-th such object of [`Plan::blockers`] the
    /// `n`-th's (cyclically), a playing colour by its index (modulo the players) or none
    /// (neutral); empty: every one neutral.
    pub(super) owners: Vec<Option<u8>>,
    /// (E09 T9b1; the town epic's design note §18) The towns ([`TownPlan`], [`towns`]), laid
    /// out after every other object.
    pub(super) towns: Vec<TownPlan>,
    /// (E08 T106b1; increment 11's design note §14) The teleporters ([`teleporters`]): each one's
    /// anchor (modulo the map) and object ([`TELEPORTER_OBJECTS`]), laid out after every other
    /// object but the towns and the boats ([`teleporters_laid_out`]).
    pub(super) teleporters: Vec<(Spot, usize)>,
    /// (E08 T116b1; increment 12's design note §16) The map garrisons ([`GarrisonPlan`],
    /// [`garrisons`]), laid out after the teleporters ([`garrisons_laid_out`]).
    pub(super) garrisons: Vec<GarrisonPlan>,
    /// (E08 T116b2; increment 12's design note §16) The bonus visitables ([`bonuses`]): each one's
    /// anchor (modulo the map) and object ([`BONUS_OBJECTS`]), laid out after the garrisons
    /// ([`bonuses_laid_out`]).
    pub(super) bonuses: Vec<(Spot, usize)>,
    /// (E08 T125b2a; increment 13's design note §17) The creature banks ([`banks`]): each one's
    /// anchor (modulo the map) and object ([`BANK_OBJECTS`]), laid out after the bonus visitables
    /// (with them, [`bonuses_laid_out`]).
    pub(super) banks: Vec<(Spot, usize)>,
    /// (E09 T40b; the town epic's design note §78) The map Taverns and Dens of Thieves
    /// ([`taverns`]): each one's anchor (modulo the map) and object ([`TAVERN_OBJECT`],
    /// [`DEN_OBJECT`]), laid out after the creature banks (with them, [`bonuses_laid_out`]).
    pub(super) taverns: Vec<(Spot, usize)>,
    /// (E08 T135b2; increment 14's design note §18) The trades and services
    /// ([`trades::trades`]): each one's anchor (modulo the map) and object ([`TRADE_OBJECTS`]),
    /// laid out after the map Taverns (with them, [`bonuses_laid_out`]).
    pub(super) trades: Vec<(Spot, usize)>,
    /// (E08 T144b; increment 15's design note §17) The casters ([`casts::spell_plan`]): heroes
    /// with a Spell Book and some of the five adventure spells, laid out with the heroes.
    pub(super) casters: Vec<casts::Caster>,
    /// (E09 T84; the town epic's design note §156) Travel and the Grail ([`travel::Travel`], drawn
    /// apart from [`plan`] with the service towns, [`services::service_plan`]): Town Portal's
    /// casters, laid out with the heroes; the Obelisks and the buried Grail, laid out after the
    /// towns ([`travel::travel_laid_out`]). Its towns are the plan's ([`Plan::towns`]).
    pub(super) travel: travel::Travel,
}

/// A plan's map garrison (E08 T116b1; increment 12's design note §16; ADV-GAR-001): where it
/// stands, of which kind, and its body as the map stores it.
#[derive(Debug, Clone)]
pub(super) struct GarrisonPlan {
    /// Its entrance's offset from a hero's tile, two columns and rows left of it to two right and
    /// below, on the hero's level, and the hero (modulo the plan's): random play crosses, visits
    /// and fights it.
    pub(super) at: ((u8, u8), u8),
    /// Its kind, an index into [`GARRISON_OBJECTS`] (modulo).
    pub(super) kind: u8,
    /// Its owner at load ([`GarrisonOwner`]).
    pub(super) owner: GarrisonOwner,
    /// Its seven slots as creature code and count: a count of 0 is an empty slot at the import,
    /// so a garrison of none but those is empty (ADV-GAR-001).
    pub(super) army: Vec<Option<(u16, u16)>>,
    /// Whether its owner may take its troops back (ADV-GAR-003; AB and SoD only: an RoE map's
    /// garrisons are all removable).
    pub(super) removable: bool,
}

/// A plan's garrison's owner at load (E08 T116b1).
#[derive(Debug, Clone, Copy)]
pub(super) enum GarrisonOwner {
    /// The owner of the hero it stands near: its passage and its exchange.
    Near,
    /// A playing colour by its index (modulo the players).
    Player(u8),
    /// None: a neutral garrison.
    Neutral,
}

/// A plan's town (E09 T9b1; the town epic's design note §18), laid out as the import's tests
/// build one (`towns.rs`: the shipped towns' masks, five tiles of its row and three above, the
/// entrance in the middle of its row, so that it is entered from the row below).
#[derive(Debug, Clone)]
pub(super) struct TownPlan {
    /// Its entrance's offset from a hero's tile, two columns left of it to two right and one to
    /// four rows above, and the hero (modulo the plan's).
    pub(super) at: ((u8, u8), u8),
    /// A town of this faction's code (class 98; modulo the version's factions), or none: a random
    /// town (class 77).
    pub(super) faction: Option<u8>,
    /// The owner at load: a playing colour by its index (modulo the players), or none (neutral).
    pub(super) owner: Option<u8>,
    /// A random town's alignment on a SoD map: a playing colour by its index (modulo the
    /// players), or none (the owner's).
    pub(super) alignment: Option<u8>,
    /// The garrison: none the editor's (an owned town's empty, a neutral town's drawn,
    /// TWN-SET-004), or seven slots as creature code and count (all empty: none at all).
    pub(super) garrison: Option<Vec<Option<(u16, u16)>>>,
    /// The buildings ([`TOWN_BUILDINGS`]).
    pub(super) buildings: usize,
    /// The garrison's formation is tight.
    pub(super) tight: bool,
    /// Its entrance on the hero's tile instead, the town the hero's owner's: the hero its visitor
    /// at load (TWN-VIS-002), so that sieges meet visitors with garrisons to merge (TWN-SIE-002).
    pub(super) visited: bool,
    /// (E09 T19b) Its town events ([`town_events`]), which fire at its owner's turn starts.
    pub(super) events: Vec<TownEvent>,
    /// (E09 T60b) A service town's kind ([`services::SERVICE_TOWNS`], drawn apart from [`plan`]
    /// by [`services::service_plan`]): its custom buildings in place of [`Self::buildings`] and,
    /// with a Shipyard, water at its spot (`towns_laid_out`); none: a plain town.
    pub(super) service: Option<usize>,
}

/// The plans' towns' buildings (E09 T9b1; building bits, `docs/formats/h3m.md`, "Town
/// buildings"): the standard set without a Fort and with one, and custom sets of the Town Hall,
/// the City Hall and the Capitol (TWN-CAP-002: one Capitol per player after a capture) with a
/// Fort and a Marketplace (E09 T58a2: bit 8, so that the plans' games open towns' market windows,
/// TWN-MKT-002) and without either.
pub(super) const TOWN_BUILDINGS: [Buildings; 4] = [
    Buildings::Standard { fort: false },
    Buildings::Standard { fort: true },
    Buildings::Custom {
        built: [0b1111, 0b1, 0, 0, 0, 0],
        forbidden: [0; 6],
    },
    Buildings::Custom {
        built: [0b0111, 0, 0, 0, 0, 0],
        forbidden: [0; 6],
    },
];
/// The level-1 creatures of the eight base factions (Pikemen, Centaurs, Gremlins, Imps,
/// Skeletons, Troglodytes, Goblins and Gnolls): a plan's weak garrisons (E09 T9b1).
pub(super) const LEVEL_1: [u16; 8] = [0, 14, 28, 42, 56, 70, 84, 98];

/// Elixir of Life's three parts (E08 T52; HER-ART-006: a SoD combination of artifacts every map
/// version holds), as code and position in a map's worn slots: Ring of Vitality (94) and Ring of
/// Life (95) on the rings, Vial of Lifeblood (96) in the third misc slot.
pub(super) const ELIXIR_PARTS: [(u16, usize); 3] = [(94, 6), (95, 7), (96, 11)];
/// Scholar's and Wisdom's skill codes (E08 T52; HER-SPL-007, HER-SPL-005).
const SCHOLAR: u8 = 18;
const WISDOM: u8 = 7;
/// The spells a mate may know of its own on a SoD map (E08 T52; the map's custom spells, which
/// only SoD stores): Magic Arrow, Bless, Haste and Slow (level 1), Ice Bolt and Lightning Bolt
/// (2), Fireball and Air Shield (3), Implosion (5).
const MATE_SPELLS: [u8; 9] = [15, 41, 53, 54, 16, 17, 21, 28, 18];
/// A full army's seven creatures (E08 T52), none a plan's monster's ([`MONSTERS`]), so that a
/// group joining it finds no room: archers, griffins, swordsmen, monks, cavaliers, dwarves and
/// wood elves.
const FULL_ARMY: [u16; 7] = [2, 4, 6, 8, 10, 16, 18];

/// The first hero's exchanges (E08 T52; increment 6's design note §12 in `E08-log.md`): a mate,
/// another hero of its owner on a tile beside it, so that a step meets it (GAM-MET-001), with a
/// Spell Book, Scholar and Wisdom of its own (the first hero wearing a book too, so that a meeting
/// teaches either, HER-SPL-007), spells of its own on a SoD map, and Elixir of Life's parts worn
/// (an assembly, HER-ART-006); and in some plans the first hero's army full, seven stacks, with six
/// compliant goblins near it, so that their join finds no room and opens the army dialog
/// (GAM-DEC-004).
#[derive(Debug, Clone)]
pub(super) struct Exchange {
    /// The mate's direction from the first hero ([`DIRECTIONS`]).
    pub(super) mate: u8,
    /// The mate's Scholar level (0: none).
    pub(super) scholar: u8,
    /// The mate's Wisdom level (0: none).
    pub(super) wisdom: u8,
    /// The mate's spells of its own on a SoD map, as indices into [`MATE_SPELLS`].
    pub(super) spells: Vec<usize>,
    /// Whether the mate wears Elixir of Life's parts ([`ELIXIR_PARTS`]).
    pub(super) parts: bool,
    /// The first hero's full army ([`FULL_ARMY`]'s counts), the goblins on the tile beside it
    /// opposite the mate's; none: neither.
    pub(super) full: Option<Vec<u16>>,
}

/// The first hero's exchanges (E08 T52): the mate in any direction, Scholar and Wisdom at a level
/// or none, up to five spells, the parts in one case of two, and a full army in one case of two.
fn exchange() -> impl Strategy<Value = Exchange> {
    (
        0u8..8,
        0u8..=3,
        0u8..=3,
        subsequence((0..MATE_SPELLS.len()).collect::<Vec<_>>(), 0..=5),
        any::<bool>(),
        proptest::option::weighted(0.5, vec(1u16..=40, FULL_ARMY.len())),
    )
        .prop_map(|(mate, scholar, wisdom, spells, parts, full)| Exchange {
            mate,
            scholar,
            wisdom,
            spells,
            parts,
            full,
        })
}

/// Terrain, road and river codes: mostly land, some water and rock (codes 8 and 9).
pub(super) fn tile() -> impl Strategy<Value = (u8, u8, u8)> {
    (
        prop_oneof![20 => 0u8..=7, 1 => Just(8u8), 1 => Just(9u8)],
        prop_oneof![3 => Just(0u8), 1 => 1u8..=3],
        prop_oneof![5 => Just(0u8), 1 => 1u8..=4],
    )
}

/// Seven army slots, some empty, of the base game's creatures (no war machines).
pub(super) fn slots() -> impl Strategy<Value = Vec<Option<(u16, u16)>>> {
    let creatures: Vec<u16> = codes::CREATURES
        .iter()
        .map(|&(code, _)| code)
        .filter(|&code| code <= 117)
        .collect();
    let stack = (proptest::sample::select(creatures), 1u16..=40);
    vec(proptest::option::weighted(0.4, stack), 7)
}

/// An army of its own (seven slots, [`slots`]) or none (the hero type's starting army).
pub(super) fn army() -> impl Strategy<Value = Slots> {
    proptest::option::of(slots())
}

/// A hero's secondary skills of its own, in one case of two (E08 T19b2): Eagle Eye (code 11) and
/// up to three of Diplomacy (4; E08 T20b3b1: a monster's offer to join for gold), Wisdom (7) and
/// Necromancy (12), each at a level 1 to 3.
fn skills() -> impl Strategy<Value = Option<Vec<(u8, u8)>>> {
    proptest::option::weighted(
        0.5,
        (subsequence(vec![4u8, 7, 12], 0..=3), vec(1u8..=3, 4))
            .prop_map(|(skills, levels)| [11].into_iter().chain(skills).zip(levels).collect()),
    )
}

/// The six artifacts of a hero's movement and scouting (E08 T42; HER-ADV-003 to -006), as code and
/// position in a map's worn slots (the editor's, which the import keeps since v9, ADR-0013 point
/// 1): the Speculum (52) and the Spyglass (53) in the misc slots, Equestrian's Gloves (70) on a
/// ring, Angel Wings (72) on the shoulders (flying, ADV-MOV-009), Boots of Levitation (90, water
/// walking, ADV-MOV-010) and Boots of Speed (98) on the feet, one at a time.
pub(super) const MOVERS: [(u16, usize); 6] =
    [(52, 9), (53, 10), (70, 6), (72, 1), (90, 8), (98, 8)];
/// Angel Wings' code ([`MOVERS`]).
pub(super) const WINGS: u16 = 72;
/// Boots of Levitation's code ([`MOVERS`]).
pub(super) const LEVITATION: u16 = 90;
/// Nomads' creature code (AB and SoD maps; the `ab` pack's terrain walker: sand as dirt, ADV-MOV-004).
pub(super) const NOMADS: u16 = 142;

/// A hero's movement and scouting kit of its own (E08 T42), beside its army and skills: what it
/// wears of [`MOVERS`] and its Pathfinding (code 0), Logistics (2) and Scouting (3).
#[derive(Debug, Clone, Default)]
pub(super) struct Kit {
    /// Worn artifacts of [`MOVERS`], at most one on the feet.
    pub(super) worn: Vec<u16>,
    /// Skill code and level (1 to 3).
    pub(super) skills: Vec<(u8, u8)>,
}

/// A kit (E08 T42): in two heroes of five some of the Speculum, the Spyglass, Equestrian's Gloves
/// and Boots of Speed, in two of five some of the three skills at a level each. Angel Wings and
/// Boots of Levitation come with the plan's flyer and water walker ([`plan`]).
fn kit() -> impl Strategy<Value = Kit> {
    (
        proptest::option::weighted(0.4, subsequence(vec![52u16, 53, 70, 98], 1..=4)),
        proptest::option::weighted(0.4, (subsequence(vec![0u8, 2, 3], 1..=3), vec(1u8..=3, 3))),
    )
        .prop_map(|(worn, skills)| Kit {
            worn: worn.unwrap_or_default(),
            skills: skills.map_or_else(Vec::new, |(skills, levels)| {
                skills.into_iter().zip(levels).collect()
            }),
        })
}

/// A hero's custom experience (E08 T31): mostly up to 300 below the threshold of a level 2 to 20,
/// so that its levels at load stop one short of that level and its first battle gives the next
/// ones; sometimes any amount, the bound and past it (its levels at load then reach the highest).
pub(super) fn experience() -> impl Strategy<Value = u32> {
    prop_oneof![
        4 => (2usize..=20, 1u32..=300).prop_map(|(level, below)| {
            let thresholds = &FAITHFUL.core().hero_params().unwrap().experience;
            thresholds[level - 1] - below
        }),
        1 => any::<u32>(),
    ]
}

pub(super) fn plan() -> impl Strategy<Value = Plan> {
    let tiles = 2 * usize::from(MAX_SIDE) * usize::from(MAX_SIDE);
    (
        version(),
        5..=MAX_SIDE,
        any::<bool>(),
        vec(tile(), tiles),
        subsequence((0u8..8).collect::<Vec<_>>(), 2..=4),
        vec(any::<bool>(), 4),
        vec((any::<(u8, u8, u8)>(), army()), 2..=6),
        any::<u8>(),
        vec(
            (
                any::<(u8, u8, u8)>(),
                prop_oneof![
                    3 => 0..OBJECTS,
                    1 => proptest::sample::select(&CHARTS[..]),
                    2 => proptest::sample::select(&KEYS[..]),
                    1 => proptest::sample::select(&MONSTER_OBJECTS[..]),
                    1 => proptest::sample::select(&GROUND_OBJECTS[..]),
                    1 => proptest::sample::select(&GUARDED_OBJECTS[..]),
                ],
            ),
            0..=8,
        ),
        prop_oneof![Just(4), 0u8..4],
        proptest::option::weighted(0.75, ((0u8..7, 0u8..7), 0u8..3)),
        (
            vec(vec(7u16..=40, 0..=3), 0..=6),
            vec(skills(), 0..=6),
            proptest::option::weighted(
                0.75,
                (
                    (0u8..5, 0u8..5),
                    proptest::sample::select(&MONSTER_OBJECTS[..]),
                    proptest::option::of(proptest::sample::select(&GROUND_OBJECTS[..])),
                    any::<bool>(),
                ),
            ),
            proptest::option::weighted(
                0.5,
                (
                    (0u8..5, 0u8..5),
                    proptest::sample::select(&GUARDED_OBJECTS[..]),
                ),
            ),
            // E08 T42, drawn last so that the draws before stay as they were (the regressions
            // files' cases keep their maps).
            (
                vec(kit(), 0..=6),
                proptest::option::weighted(0.75, (any::<bool>(), 0u8..4)),
                proptest::option::weighted(0.5, (any::<u8>(), 1u16..=20)),
                // E08 T52, drawn last for the same reason.
                proptest::option::weighted(0.5, exchange()),
                // E08 T64b, drawn last for the same reason.
                rewards(),
                // E08 T75b, drawn last for the same reason.
                sea(),
                // E08 T85b, drawn last for the same reason.
                timed(),
                // E08 T86b1, drawn last for the same reason.
                economy(),
                // E08 T96b1, drawn last for the same reason.
                dwellings(),
                // E09 T9b1, drawn last for the same reason.
                towns(),
                // E08 T106b1, drawn last for the same reason.
                teleporters(),
                // E08 T116b1, drawn last for the same reason; (E08 T116b2) the bonus
                // visitables after them (a pair: the tuple holds twelve at most), (E08 T125b2a)
                // the creature banks after those.
                (garrisons(), bonuses(), banks()),
            ),
        ),
    )
        .prop_map(
            |(
                version,
                side,
                two_levels,
                mut tiles,
                colours,
                humans,
                mut heroes,
                hero_types,
                mut blockers,
                difficulty,
                keyring,
                (
                    backpacks,
                    mut skills,
                    beside,
                    pile,
                    (
                        mut kits,
                        lifts,
                        nomads,
                        exchange,
                        rewards,
                        sea,
                        events,
                        economy,
                        dwellings,
                        towns,
                        teleporters,
                        (garrisons, bonuses, banks),
                    ),
                ),
            )| {
                // In three plans of four (E08 T42) a flyer and a water walker: the first two
                // heroes in either order wear Angel Wings and Boots of Levitation (in place of
                // Boots of Speed), in one of those cases of four the flyer both; and a strip of
                // three water tiles two columns east of each, on its level, so that the flight
                // and the water walk pass over water near the objects beside the first hero.
                if let Some((swap, both)) = lifts {
                    let levels = 1 + u8::from(two_levels);
                    let (flyer, walker) = if swap { (1, 0) } else { (0, 1) };
                    kits.resize_with(kits.len().max(2), Kit::default);
                    for (index, lift) in [(flyer, WINGS), (walker, LEVITATION)] {
                        let worn = &mut kits[index].worn;
                        worn.retain(|&a| a != 98);
                        worn.push(lift);
                        if lift == WINGS && both == 0 {
                            worn.push(LEVITATION);
                        }
                        let ((hx, hy, hz), _) = heroes[index];
                        let (x, z) = ((hx % side + 2) % side, hz % levels);
                        for dy in [side - 1, 0, 1] {
                            let y = (hy % side + dy) % side;
                            let i = (usize::from(z) * usize::from(side) + usize::from(y))
                                * usize::from(side)
                                + usize::from(x);
                            tiles[i].0 = 8;
                        }
                    }
                }
                // In three plans of four a red tent within three tiles of the first hero, a red
                // guard whose visitable tile is two columns east of the tent, a row up, level or
                // down (E08 T15a), and a red gate whose visitable tile (blocked by its own mask,
                // as the guard's) is the one below the tent's (T15b): the tent is not entered
                // from above, so a hero leaving it downward crosses or stops on the gate with the
                // key, and one coming from below without the key visits it.
                if let Some(((dx, dy), row)) = keyring {
                    let ((hx, hy, hz), _) = heroes[0];
                    let levels = 1 + u8::from(two_levels);
                    let at = |h: u8, d: u8| (h % side + side + d - 3) % side;
                    let (tx, ty) = (at(hx, dx), at(hy, dy));
                    blockers.push(((tx, ty, hz % levels), KEYS[3]));
                    blockers.push(((at(tx, 6), at(ty, row + 2), hz % levels), KEYS[4]));
                    blockers.push(((at(tx, 4), at(ty, 4), hz % levels), KEYS[6]));
                }
                // In three plans of four (E08 T20b3b1) a monster within two tiles of the first
                // hero, on a special ground in one of those cases of two, so that random play
                // meets monsters early and fights some of them on a ground's battlefield; in one
                // of those cases of two the hero has expert Diplomacy and the monster is the
                // friendly centaurs, so that groups offer to join for gold too (ADV-MON-007's
                // third answer: their aggression of 5 to 7 above a weaker hero's charisma).
                if let Some(((dx, dy), monster, ground, diplomat)) = beside {
                    let monster = if diplomat {
                        MONSTER_OBJECTS[4]
                    } else {
                        monster
                    };
                    if diplomat {
                        if skills.is_empty() {
                            skills.push(None);
                        }
                        let own = skills[0].get_or_insert_with(Vec::new);
                        own.retain(|&(skill, _)| skill != 4);
                        own.push((4, 3));
                    }
                    let ((hx, hy, hz), _) = heroes[0];
                    let levels = 1 + u8::from(two_levels);
                    let at = |h: u8, d: u8| (h % side + side + d - 2) % side;
                    let (dx, dy) = if (dx, dy) == (2, 2) { (3, 2) } else { (dx, dy) };
                    let spot = (at(hx, dx), at(hy, dy), hz % levels);
                    blockers.push((spot, monster));
                    blockers.extend(ground.map(|ground| (spot, ground)));
                }
                // In half the plans (E08 T21a) a guarded pile whose visitable tile is within
                // three tiles of the first hero, so that random play meets its guards early.
                if let Some(((dx, dy), pile)) = pile {
                    let ((hx, hy, hz), _) = heroes[0];
                    let levels = 1 + u8::from(two_levels);
                    let at = |h: u8, d: u8| (h % side + side + d - 1) % side;
                    blockers.push(((at(hx, dx), at(hy, dy), hz % levels), pile));
                }
                // E08 T64b: increment 7's objects within two tiles of a hero, so that random
                // play visits them and answers what they ask.
                for ((dx, dy), hero, object) in rewards {
                    let ((hx, hy, hz), _) = heroes[usize::from(hero) % heroes.len()];
                    let levels = 1 + u8::from(two_levels);
                    let at = |h: u8, d: u8| (h % side + side + d - 2) % side;
                    blockers.push(((at(hx, dx), at(hy, dy), hz % levels), object));
                }
                // E08 T86b1: increment 9's objects within two tiles of a hero, so that random
                // play flags, guards and visits them ([`Economy`]).
                for &((dx, dy), hero, object) in &economy.objects {
                    let ((hx, hy, hz), _) = heroes[usize::from(hero) % heroes.len()];
                    let levels = 1 + u8::from(two_levels);
                    let at = |h: u8, d: u8| (h % side + side + d - 2) % side;
                    blockers.push(((at(hx, dx), at(hy, dy), hz % levels), object));
                }
                // E08 T106b1: the Whirlpools on the strait ([`Teleporters::whirlpools`]).
                let mut whirlpools = Vec::new();
                // E08 T116b2: the bonus visitables, the sea's on the strait ([`Bonuses`]).
                let mut bonused = Vec::new();
                // E08 T125b2a: the creature banks, the sea's on the strait ([`Banks`]).
                let mut banked = Vec::new();
                // E08 T75b: a strait beside a hero, its boats, pickups, winds and monster, and
                // the hero's sources of sea points ([`Sea`]).
                if let Some(sea) = sea {
                    let index = usize::from(sea.hero) % heroes.len();
                    let ((hx, hy, hz), _) = heroes[index];
                    let (hx, hy, z) = (hx % side, hy % side, hz % (1 + u8::from(two_levels)));
                    let column = |c: u8| (hx + sea.gap + c % sea.width) % side;
                    let row = |r: u8| (hy + side + r - 2) % side;
                    for c in 0..sea.width {
                        for y in 0..side {
                            let i = (usize::from(z) * usize::from(side) + usize::from(y))
                                * usize::from(side)
                                + usize::from(column(c));
                            tiles[i].0 = 8;
                        }
                    }
                    for &((c, r), object) in sea.boats.iter().chain(&sea.objects) {
                        blockers.push(((column(c), row(r), z), object));
                    }
                    for &(c, r) in &teleporters.whirlpools {
                        whirlpools.push(((column(c), row(r), z), WHIRLPOOL_OBJECT));
                    }
                    // E08 T116b2: the sea's bonus visitables on the strait ([`Bonuses::sea`]).
                    for &((c, r), object) in &bonuses.sea {
                        bonused.push(((column(c), row(r), z), object));
                    }
                    // E08 T125b2a: the sea's banks on the strait ([`Banks::sea`]).
                    for &((c, r), object) in &banks.sea {
                        banked.push(((column(c), row(r), z), object));
                    }
                    // E08 T86b1: a Shipyard on the strait's coast, its entrance two columns west
                    // of the strait ([`SHIPYARD_OBJECT`]), so that it has a boat tile.
                    if let Some(r) = economy.coast {
                        let x = (hx + sea.gap + side - 1) % side;
                        blockers.push(((x, row(r), z), SHIPYARD_OBJECT));
                    }
                    let worn = sea.worn.map(|w| SEAFARERS[w].0);
                    if let Some(code) =
                        worn.filter(|&c| c != ADMIRALS_HAT || version == Version::Sod)
                    {
                        kits.resize_with(kits.len().max(index + 1), Kit::default);
                        kits[index].worn.push(code);
                    }
                    if sea.navigation > 0 {
                        skills.resize(skills.len().max(index + 1), None);
                        let own = skills[index].get_or_insert_with(Vec::new);
                        own.push((NAVIGATION, sea.navigation));
                    }
                }
                // E08 T96b1: increment 10's objects within two tiles of a hero, so that random
                // play visits them, answers their questions, fights their guards and hires
                // ([`dwellings`]); after every other object, so that a plan without them lays out
                // as before.
                for &((dx, dy), hero, object) in &dwellings {
                    let ((hx, hy, hz), _) = heroes[usize::from(hero) % heroes.len()];
                    let levels = 1 + u8::from(two_levels);
                    let at = |h: u8, d: u8| (h % side + side + d - 2) % side;
                    blockers.push(((at(hx, dx), at(hy, dy), hz % levels), object));
                }
                // E08 T106b1: increment 11's teleporters ([`Teleporters`]): the Whirlpools on the
                // strait, those within two tiles of a hero, then those anywhere.
                let mut teleported = whirlpools;
                for &((dx, dy), hero, object, partner) in &teleporters.near {
                    let levels = 1 + u8::from(two_levels);
                    let at = |h: u8, d: u8| (h % side + side + d - 2) % side;
                    let ((hx, hy, hz), _) = heroes[usize::from(hero) % heroes.len()];
                    teleported.push(((at(hx, dx), at(hy, dy), hz % levels), object));
                    // Its partner near the next hero (mostly another player's: the owners go
                    // round the players), so that the jumps bring players' heroes together: an
                    // entrance's exit, an exit's entrance, a two-way monolith of its channel, a
                    // gate on the other level; none for channel 1's entrance.
                    if let Some((px, py)) = partner.filter(|_| object != TELEPORTER_OBJECTS[1]) {
                        let next = usize::from(hero).wrapping_add(1) % heroes.len();
                        let ((nx, ny, nz), _) = heroes[next];
                        let (kind, z) = match object {
                            o if o == TELEPORTER_OBJECTS[0] => (TELEPORTER_OBJECTS[2], nz),
                            o if o == TELEPORTER_OBJECTS[2] => (TELEPORTER_OBJECTS[0], nz),
                            o if o == TELEPORTER_OBJECTS[5] => (o, nz % levels + 1),
                            o => (o, nz),
                        };
                        teleported.push(((at(nx, px), at(ny, py), z % levels), kind));
                    }
                }
                teleported.extend(teleporters.far.iter().copied());
                // E08 T116b2: the bonus visitables on land near the heroes, and Cavaliers for the
                // hero of the first Stables ([`Bonuses`]).
                for &((dx, dy), hero, object) in &bonuses.near {
                    let levels = 1 + u8::from(two_levels);
                    let at = |h: u8, d: u8| (h % side + side + d - 2) % side;
                    let ((hx, hy, hz), _) = heroes[usize::from(hero) % heroes.len()];
                    bonused.push(((at(hx, dx), at(hy, dy), hz % levels), object));
                }
                let stables = bonuses.near.iter().find(|&&(_, _, o)| o == STABLES_OBJECT);
                if let (Some(&(_, hero, _)), Some((slot, count))) = (stables, bonuses.cavaliers) {
                    let index = usize::from(hero) % heroes.len();
                    let army = heroes[index].1.get_or_insert_with(Vec::new);
                    army.resize(army.len().max(7), None);
                    army[usize::from(slot) % 7] = Some((CAVALIER, count));
                }
                // E08 T125b2a: the creature banks on land near the heroes, and Archangels for the
                // hero of the first ([`Banks`]).
                for &((dx, dy), hero, object) in &banks.near {
                    let levels = 1 + u8::from(two_levels);
                    let at = |h: u8, d: u8| (h % side + side + d - 2) % side;
                    let ((hx, hy, hz), _) = heroes[usize::from(hero) % heroes.len()];
                    banked.push(((at(hx, dx), at(hy, dy), hz % levels), object));
                }
                if let (Some(&(_, hero, _)), Some((slot, count))) = (banks.near.first(), banks.army)
                {
                    let index = usize::from(hero) % heroes.len();
                    let army = heroes[index].1.get_or_insert_with(Vec::new);
                    army.resize(army.len().max(7), None);
                    army[usize::from(slot) % 7] = Some((ARCHANGEL, count));
                }
                Plan {
                    version,
                    side,
                    two_levels,
                    tiles,
                    players: colours.into_iter().zip(humans).collect(),
                    heroes,
                    hero_types,
                    backpacks,
                    skills,
                    kits,
                    nomads,
                    blockers,
                    difficulty,
                    exchange,
                    events,
                    owners: economy.owners,
                    towns,
                    teleporters: teleported,
                    garrisons,
                    bonuses: bonused,
                    banks: banked,
                    taverns: Vec::new(),
                    trades: Vec::new(),
                    casters: Vec::new(),
                    travel: travel::Travel::default(),
                }
            },
        )
}

/// A plan's map garrisons (E08 T116b1; increment 12's design note §16): in three plans of five
/// one to three, each near a hero ([`GarrisonPlan::at`]), of any kind, owned by the hero's owner,
/// another colour or none in about equal parts, empty in one case of five, else holding a few
/// level-1 creatures (counts of 0 among them: empty slots) that most heroes beat or, in one case
/// of four of those, twenty to forty Skeletons that most heroes lose to; removable in two cases
/// of three.
fn garrisons() -> impl Strategy<Value = Vec<GarrisonPlan>> {
    let weak = vec(
        proptest::option::weighted(0.35, (proptest::sample::select(&LEVEL_1[..]), 0u16..=8)),
        7,
    );
    let strong = (20u16..=40, 0usize..7).prop_map(|(count, slot)| {
        let mut army = vec![None; 7];
        army[slot] = Some((56, count));
        army
    });
    let army = prop_oneof![
        1 => Just(vec![None; 7]),
        3 => weak,
        1 => strong,
    ];
    let owner = prop_oneof![
        Just(GarrisonOwner::Near),
        any::<u8>().prop_map(GarrisonOwner::Player),
        Just(GarrisonOwner::Neutral),
    ];
    let garrison = (
        ((0u8..5, 0u8..5), any::<u8>()),
        0u8..4,
        owner,
        army,
        proptest::bool::weighted(2.0 / 3.0),
    )
        .prop_map(|(at, kind, owner, army, removable)| GarrisonPlan {
            at,
            kind,
            owner,
            army,
            removable,
        });
    prop_oneof![
        2 => Just(Vec::new()),
        3 => vec(garrison, 1..=3),
    ]
}

/// Increment 12's bonus visitables of a plan (E08 T116b2, increment 12's design note §16), drawn as
/// [`bonuses`] draws them; [`Plan::bonuses`] places them.
#[derive(Debug, Clone, Default)]
pub(super) struct Bonuses {
    /// The twelve on land ([`BONUS_OBJECTS`]' first [`BONUSES_ON_LAND`]), each with its anchor at
    /// an offset from a hero's tile (two columns and rows left of it to two right) and the hero
    /// (modulo the plan's), on its level, so that random play enters them.
    near: Vec<((u8, u8), u8, usize)>,
    /// On a plan with a strait ([`Sea`]): the sea's three, each at a column of the strait (modulo
    /// its width) and a row from two above the strait's hero's to thirteen below, as the
    /// Whirlpools.
    sea: Vec<((u8, u8), usize)>,
    /// Cavaliers given to the hero the first Stables stands near, as their slot (modulo seven)
    /// and count, so that the Stables upgrade them (ADV-BON-005).
    cavaliers: Option<(u8, u16)>,
}

/// A plan's bonus visitables (E08 T116b2): in three plans of four, one to five on land near the
/// heroes, a Magic Spring or a Fountain of Fortune in one of each three of them, and up to three
/// of the sea's (on a plan with a strait), each drawn among the three; with a Stables, Cavaliers
/// for its hero in two cases of three.
fn bonuses() -> impl Strategy<Value = Bonuses> {
    let land = prop_oneof![
        2 => proptest::sample::select(BONUS_OBJECTS[..BONUSES_ON_LAND].to_vec()),
        1 => proptest::sample::select(vec![BONUS_OBJECTS[2], BONUS_OBJECTS[5]]),
    ];
    let near = vec(((0u8..5, 0u8..5), any::<u8>(), land), 1..=5);
    let sea = vec(
        (
            (any::<u8>(), 0u8..16),
            proptest::sample::select(BONUS_OBJECTS[BONUSES_ON_LAND..].to_vec()),
        ),
        0..=3,
    );
    let cavaliers = proptest::option::weighted(2.0 / 3.0, (0u8..7, 1u16..=12));
    prop_oneof![
        1 => Just(Bonuses::default()),
        3 => (near, sea, cavaliers).prop_map(|(near, sea, cavaliers)| Bonuses {
            near,
            sea,
            cavaliers,
        }),
    ]
}

/// Increment 13's creature banks of a plan (E08 T125b2a, increment 13's design note §17), drawn as
/// [`banks`] draws them; [`Plan::banks`] places them.
#[derive(Debug, Clone, Default)]
pub(super) struct Banks {
    /// The nine on land ([`BANK_OBJECTS`]' first [`BANKS_ON_LAND`]), each with its anchor at an
    /// offset from a hero's tile (two columns and rows left of it to two right) and the hero
    /// (modulo the plan's), on its level, so that random play enters them.
    near: Vec<((u8, u8), u8, usize)>,
    /// On a plan with a strait ([`Sea`]): the sea's two, each at a column of the strait (modulo
    /// its width: 0, the coast's, in two cases of three, so that a Shipwreck is visited from land
    /// too) and a row from two above the strait's hero's to thirteen below, as the Whirlpools.
    sea: Vec<((u8, u8), usize)>,
    /// Archangels given to the hero the first bank on land stands near, as their slot (modulo
    /// seven) and count, so that random play wins bank battles and takes their rewards.
    army: Option<(u8, u16)>,
}

/// The Archangels' code ([`Banks::army`]).
const ARCHANGEL: u16 = 13;

/// A plan's creature banks (E08 T125b2a): in two plans of three, one to three on land near the
/// heroes and up to two of the sea's (on a plan with a strait), each drawn among its kinds; with
/// a bank on land, Archangels for its hero in three cases of four.
fn banks() -> impl Strategy<Value = Banks> {
    let land = proptest::sample::select(BANK_OBJECTS[..BANKS_ON_LAND].to_vec());
    let near = vec(((0u8..5, 0u8..5), any::<u8>(), land), 1..=3);
    let column = prop_oneof![2 => Just(0u8), 1 => any::<u8>()];
    let sea = vec(
        (
            (column, 0u8..16),
            proptest::sample::select(BANK_OBJECTS[BANKS_ON_LAND..].to_vec()),
        ),
        0..=2,
    );
    let army = proptest::option::weighted(0.75, (0u8..7, 20u16..=80));
    prop_oneof![
        1 => Just(Banks::default()),
        2 => (near, sea, army).prop_map(|(near, sea, army)| Banks { near, sea, army }),
    ]
}

/// The map Taverns and Dens of Thieves of a plan (E09 T40b, the town epic's design note §78):
/// in one plan of three, one or two near the heroes, each an offset from a hero's tile (two
/// columns and rows left of it to two right) and the hero (modulo the plan's), on its level, so
/// that random play visits them: a Tavern in two cases of three (its decision hires onto its
/// tile, GAM-DEC-010), else a Den (the Thieves' Guild at everything, TWN-TAV-009).
fn taverns() -> impl Strategy<Value = Vec<((u8, u8), u8, usize)>> {
    let kind = prop_oneof![2 => Just(TAVERN_OBJECT), 1 => Just(DEN_OBJECT)];
    let near = vec(((0u8..5, 0u8..5), any::<u8>(), kind), 1..=2);
    prop_oneof![2 => Just(Vec::new()), 1 => near]
}

/// [`plan`]'s plans with map Taverns and Dens of Thieves (E09 T40b, the town epic's design note
/// §78; [`Plan::taverns`], [`taverns`]), each at an offset from a hero's tile on its level. The
/// properties draw these; the cover tests draw [`plan`]'s, whose deterministic cases come from
/// one runner in sequence, so that a new draw there would shift every one of them (the town
/// lane's `TRAPS.md`).
pub(super) fn tavern_plan() -> impl Strategy<Value = Plan> {
    (plan(), taverns()).prop_map(|(mut plan, near)| {
        let (side, levels) = (plan.side, 1 + u8::from(plan.two_levels));
        let at = |h: u8, d: u8| (h % side + side + d - 2) % side;
        plan.taverns = near
            .iter()
            .map(|&((dx, dy), hero, object)| {
                let ((hx, hy, hz), _) = plan.heroes[usize::from(hero) % plan.heroes.len()];
                ((at(hx, dx), at(hy, dy), hz % levels), object)
            })
            .collect();
        plan
    })
}

/// A teleporter near a hero ([`Teleporters::near`]): its offset from the hero's tile, the hero, the
/// object and its partner's offset from the next hero's tile.
type Near = ((u8, u8), u8, usize, Option<(u8, u8)>);

/// Increment 11's teleporters of a plan (E08 T106b1, increment 11's design note §14), drawn as
/// [`teleporters`] draws them; [`Plan::teleporters`] places them.
#[derive(Debug, Clone, Default)]
pub(super) struct Teleporters {
    /// Teleporters on land ([`LAND_TELEPORTERS`]), each at an offset from a hero's tile (two
    /// columns and rows left of it to two right) and the hero (modulo the plan's), on its level,
    /// so that random play enters them; in two cases of three with a partner at an offset from the
    /// next hero's tile (mostly another player's): an entrance's exit, an exit's entrance, a
    /// two-way monolith of its channel, a gate on the other level (none for channel 1's entrance).
    near: Vec<Near>,
    /// Teleporters on land anywhere: an anchor (modulo the map) and the object; mostly exits, other
    /// members of a two-way channel and gates, so that the jumps cross the map and the levels.
    far: Vec<(Spot, usize)>,
    /// On a plan with a strait ([`Sea`]): Whirlpools ([`WHIRLPOOL_OBJECT`]), each at a column of the
    /// strait (modulo its width) and a row from two above the strait's hero's to thirteen below.
    whirlpools: Vec<(u8, u8)>,
}

/// A plan's teleporters (E08 T106b1): in three plans of four, one to four near the heroes, up to
/// six anywhere and (with a strait) up to four Whirlpools. The near ones are drawn among every
/// kind on land (an entrance of channel 0 or 1, the exit, a two-way monolith of channel 0 or 1, a
/// gate), the far ones mostly among the exit, the two-way monoliths and the gate, so that the
/// channels have candidates; the channel 1 entrance has none ever (no channel 1 exit).
fn teleporters() -> impl Strategy<Value = Teleporters> {
    let near = proptest::sample::select(&LAND_TELEPORTERS[..]);
    let far = prop_oneof![
        1 => Just(TELEPORTER_OBJECTS[0]),
        3 => Just(TELEPORTER_OBJECTS[2]),
        3 => Just(TELEPORTER_OBJECTS[3]),
        2 => Just(TELEPORTER_OBJECTS[4]),
        3 => Just(TELEPORTER_OBJECTS[5]),
    ];
    prop_oneof![
        1 => Just(Teleporters::default()),
        3 => (
            vec(
                (
                    (0u8..5, 0u8..5),
                    any::<u8>(),
                    near,
                    proptest::option::weighted(0.67, (0u8..5, 0u8..5)),
                ),
                1..=4,
            ),
            vec((any::<(u8, u8, u8)>(), far), 0..=6),
            vec((any::<u8>(), 0u8..16), 0..=4),
        )
            .prop_map(|(near, far, whirlpools)| Teleporters {
                near,
                far,
                whirlpools,
            }),
    ]
}

/// Increment 9's objects of a plan (E08 T86b1, increment 9's design note §15), drawn as
/// [`economy`] draws them.
#[derive(Debug, Clone)]
pub(super) struct Economy {
    /// The objects ([`ECONOMY_OBJECTS`]), each at an offset from a hero's tile (two columns and rows
    /// left of it to two right) and the hero (modulo the plan's).
    objects: Vec<((u8, u8), u8, usize)>,
    /// The ownable objects' owners at load ([`Plan::owners`]).
    owners: Vec<Option<u8>>,
    /// On a plan with a strait ([`Sea`]): a Shipyard on its coast ([`SHIPYARD_OBJECT`]) at a row
    /// from two above the strait's hero to two below (0 to 4).
    coast: Option<u8>,
}

/// A plan's increment 9 objects (E08 T86b1): in seven plans of eight, one to six; up to four
/// owners, each neutral in one case of two; in three plans of four with a strait, a Shipyard on
/// its coast.
fn economy() -> impl Strategy<Value = Economy> {
    let object = (0..ECONOMY_OBJECTS.len()).prop_map(|i| ECONOMY_OBJECTS[i]);
    (
        prop_oneof![
            1 => Just(Vec::new()),
            7 => vec(((0u8..5, 0u8..5), any::<u8>(), object), 1..=6),
        ],
        vec(proptest::option::of(any::<u8>()), 0..=4),
        proptest::option::weighted(0.75, 0u8..5),
    )
        .prop_map(|(objects, owners, coast)| Economy {
            objects,
            owners,
            coast,
        })
}

/// Increment 10's objects of a plan (E08 T96b1, increment 10's design note §14): each one's
/// offset from a hero's tile (two columns and rows left of it to two right), the hero (modulo the
/// plan's), and the object ([`DWELLING_OBJECTS`]); in seven plans of eight, one to six; their
/// owners at load are the ownable objects' ([`Plan::owners`]).
fn dwellings() -> impl Strategy<Value = Vec<((u8, u8), u8, usize)>> {
    let object = (0..DWELLING_OBJECTS.len()).prop_map(|i| DWELLING_OBJECTS[i]);
    prop_oneof![
        1 => Just(Vec::new()),
        7 => vec(((0u8..5, 0u8..5), any::<u8>(), object), 1..=6),
    ]
}

/// A plan's towns (E09 T9b1; the town epic's design note §18): in three plans of four, one to
/// four ([`TownPlan`]); each of a fixed faction in three of four, owned in two of three, a random
/// town's alignment in one of two (SoD), visited at load in one of three; its garrison the
/// editor's in one of six, none at all in two, one weak stack of a level-1 creature in two, seven
/// slots of any base creature in one ([`slots`]), so that visits capture, sieges are won and lost
/// and garrisons merge.
fn towns() -> impl Strategy<Value = Vec<TownPlan>> {
    prop_oneof![
        1 => Just(Vec::new()),
        3 => vec(town(), 1..=4),
    ]
}

/// A plan's town ([`towns`]).
pub(super) fn town() -> impl Strategy<Value = TownPlan> {
    let weak = (proptest::sample::select(&LEVEL_1[..]), 1u16..=10, 0usize..7).prop_map(
        |(creature, count, slot)| {
            let mut slots = vec![None; 7];
            slots[slot] = Some((creature, count));
            Some(slots)
        },
    );
    let garrison = prop_oneof![
        1 => Just(None),
        2 => Just(Some(vec![None; 7])),
        2 => weak,
        1 => slots().prop_map(Some),
    ];
    (
        ((0u8..5, 0u8..4), any::<u8>()),
        proptest::option::weighted(0.75, any::<u8>()),
        proptest::option::weighted(0.67, any::<u8>()),
        proptest::option::weighted(0.5, any::<u8>()),
        garrison,
        0..TOWN_BUILDINGS.len(),
        any::<bool>(),
        proptest::option::weighted(0.33, Just(())),
        town_events(),
    )
        .prop_map(
            |(at, faction, owner, alignment, garrison, buildings, tight, visited, events)| {
                TownPlan {
                    at,
                    faction,
                    owner,
                    alignment,
                    garrison,
                    buildings,
                    tight,
                    visited: visited.is_some(),
                    events,
                    service: None,
                }
            },
        )
}

/// A plan's town's events (E09 T19b; TWN-EVT-001 to -004, the town epic's design note §32): none
/// in half the towns, else one or two, each a timed event as the map's ([`timed_event`]: its
/// colours, kinds, days and resources) with none to three of the 41 map slots of a custom set as
/// its buildings (the hall's tests do not apply: a Capitol, a Grail's building, a Shipyard
/// without water, a building standing or another of its event's supersedes among them,
/// TWN-EVT-003, T-8) and creatures by level (TWN-EVT-004, E09 T26a1: added to the counts, which
/// no view shows before E09 T26b), up to 19 or (E09 T29b, one level in 21) the file's most, 65 535,
/// so that the counts meet their bound ([`check_invariants`], `TWN-QUIRK-8`) and grow, double,
/// halve and sell there.
fn town_events() -> impl Strategy<Value = Vec<TownEvent>> {
    let event = (timed_event(), vec(0u8..41, 0..=3), vec(0u16..=20, 7)).prop_map(
        |(event, slots, creatures)| {
            let mut buildings = [0u8; 6];
            for slot in slots {
                buildings[usize::from(slot / 8)] |= 1 << (slot % 8);
            }
            let creatures: Vec<u16> = creatures
                .into_iter()
                .map(|count| if count == 20 { u16::MAX } else { count })
                .collect();
            TownEvent {
                event,
                buildings,
                creatures: creatures.try_into().unwrap(),
            }
        },
    );
    prop_oneof![Just(Vec::new()), vec(event, 1..=2)]
}

/// A plan's timed events (E08 T85b; GAM-CAL-004): none to three, each for some colours (those
/// nobody plays left out by the import), humans and computers as drawn, from the file's day 0 to
/// 6 (the game's 1 to 7) once or every one to three days, each resource in four given or taken
/// (up to 3 000), so that takes meet empty treasuries (an impossible game's).
fn timed() -> impl Strategy<Value = Vec<TimedEvent>> {
    vec(timed_event(), 0..=3)
}

/// One of a plan's timed events ([`timed`]; since E09 T19b a town event's too, [`town_events`]).
fn timed_event() -> impl Strategy<Value = TimedEvent> {
    let amount = prop_oneof![3 => Just(0i32), 1 => -3000i32..=3000];
    (
        any::<u8>(),
        any::<(bool, bool)>(),
        0u16..=6,
        prop_oneof![2 => Just(0u16), 1 => 1u16..=3],
        vec(amount, 7),
    )
        .prop_map(
            |(players, (human, computer), first_day, interval, amounts)| TimedEvent {
                resources: amounts.try_into().unwrap(),
                players,
                human,
                computer,
                first_day,
                interval,
                ..TimedEvent::default()
            },
        )
}

/// Increment 7's objects of a plan (E08 T64b): each one's offset from a hero's tile (two
/// columns and rows left of it to two right), the hero (modulo the plan's), and the object
/// ([`REWARD_OBJECTS`]); in seven plans of eight, up to six.
fn rewards() -> impl Strategy<Value = Vec<((u8, u8), u8, usize)>> {
    let object = (0..REWARD_OBJECTS.len()).prop_map(|i| REWARD_OBJECTS[i]);
    prop_oneof![
        1 => Just(Vec::new()),
        7 => vec(((0u8..5, 0u8..5), any::<u8>(), object), 1..=6),
    ]
}

/// The sea's sources of a hero's points at sea (E08 T75b; HER-ADV-009), as code and position in a
/// map's worn slots: the Necklace of Ocean Guidance (71) on the neck, the Sea Captain's Hat (123)
/// and the Admiral's Hat (136, SoD's combination of the two, free boarding) on the head.
pub(super) const SEAFARERS: [(u16, usize); 3] = [(71, 2), (123, 0), (136, 0)];
/// The Admiral's Hat's code ([`SEAFARERS`]).
const ADMIRALS_HAT: u16 = 136;
/// Navigation's skill code (`SSTRAITS.TXT` order).
const NAVIGATION: u8 = 5;

/// A strait beside a hero (E08 T75b, increment 8's design note §15): water over the whole height of
/// the hero's level, with boats on it, mostly on its coast, the sea's pickups, Favorable Winds and
/// monsters on it, and the hero's sources of sea points; so that random play boards, sails, lands,
/// takes the pickups and fights at sea.
#[derive(Debug, Clone)]
pub(super) struct Sea {
    /// The hero it runs beside (modulo the plan's heroes).
    hero: u8,
    /// Its first column's distance east of the hero's: 1 (the hero on its coast) or 2.
    gap: u8,
    /// Its width in columns, 2 to 4.
    width: u8,
    /// The boats ([`BOAT_OBJECTS`]), each at a column of the strait (modulo its width: 0, the
    /// coast's, in two cases of three) and a row from two above the hero's to two below (0 to 4).
    boats: Vec<((u8, u8), usize)>,
    /// The pickups ([`PICKUP_OBJECTS`]), Favorable Winds ([`WINDS_OBJECT`]) and monsters
    /// ([`MONSTER_OBJECTS`]), placed as the boats.
    objects: Vec<((u8, u8), usize)>,
    /// The hero's Navigation level (0: none of its own).
    navigation: u8,
    /// What it wears of [`SEAFARERS`] (the Admiral's Hat, half the time, on a SoD map only).
    worn: Option<usize>,
}

/// A plan's strait (E08 T75b): in three plans of four, one to three boats and up to five objects.
fn sea() -> impl Strategy<Value = Option<Sea>> {
    let column = prop_oneof![2 => Just(0u8), 1 => any::<u8>()];
    let at = (column, 0u8..5);
    let object = prop_oneof![
        4 => proptest::sample::select(&PICKUP_OBJECTS[..]),
        1 => Just(WINDS_OBJECT),
        1 => proptest::sample::select(&MONSTER_OBJECTS[..]),
    ];
    proptest::option::weighted(
        0.75,
        (
            any::<u8>(),
            1u8..=2,
            2u8..=4,
            vec((at.clone(), proptest::sample::select(&BOAT_OBJECTS[..])), 1..=3),
            vec((at, object), 0..=5),
            0u8..=3,
            prop_oneof![1 => Just(None), 1 => Just(Some(0)), 1 => Just(Some(1)), 3 => Just(Some(2))],
        )
            .prop_map(
                |(hero, gap, width, boats, objects, navigation, worn)| Sea {
                    hero,
                    gap,
                    width,
                    boats,
                    objects,
                    navigation,
                    worn,
                },
            ),
    )
}

/// The plan as a raw map of its version: the heroes on distinct land tiles, owners round the
/// players, the blockers that would cover a hero's tile left out, and a typed object whose kind
/// is already on its anchor.
pub(super) fn lay_out(plan: &Plan) -> RawMap {
    let v = plan.version;
    let side = plan.side;
    let levels = 1 + u8::from(plan.two_levels);
    let mut m = sample(v);
    m.header.difficulty = plan.difficulty;
    m.header.size = u32::from(side);
    m.header.two_levels = plan.two_levels;
    // E08 T85b: before SoD an event fires for humans (the reader's, `docs/formats/h3m.md`).
    m.events = plan
        .events
        .iter()
        .map(|e| TimedEvent {
            human: e.human || v != Version::Sod,
            ..e.clone()
        })
        .collect();
    m.terrain.size = usize::from(side);
    m.terrain.levels = usize::from(levels);
    let count = usize::from(side) * usize::from(side) * usize::from(levels);
    m.terrain.tiles = plan.tiles[..count]
        .iter()
        .map(|&(terrain, road, river)| Tile {
            terrain,
            road,
            river,
            ..Tile::default()
        })
        .collect();
    let player = m.players[0].clone();
    m.players = Default::default();
    for &(colour, human) in &plan.players {
        m.players[usize::from(colour)] = crate::model::Player {
            human,
            computer: true,
            ..player.clone()
        };
    }
    m.templates = vec![template(34, &[(1, 0)], &[(1, 0)])];
    // The blockers' templates, and the typed objects' up to the last one the plan uses.
    // E08 T52: the goblins of a full army ([`Exchange`]) too.
    let goblins = plan
        .exchange
        .as_ref()
        .and_then(|e| e.full.as_ref())
        .map(|_| MONSTER_OBJECTS[0]);
    let used = plan.blockers.iter().map(|&(_, o)| o).chain(goblins);
    // E08 T106b1: the teleporters' too; (E08 T116b1) the garrisons'.
    let used = used.chain(plan.teleporters.iter().map(|&(_, o)| o));
    let used = used.chain(plan.garrisons.iter().map(|g| garrison_object(g, v)));
    // E08 T116b2: the bonus visitables'; (E08 T125b2a) the creature banks'.
    let used = used.chain(plan.bonuses.iter().map(|&(_, o)| o));
    let used = used.chain(plan.banks.iter().map(|&(_, o)| o));
    // E09 T40b: the map Taverns' and Dens'.
    let used = used.chain(plan.taverns.iter().map(|&(_, o)| o));
    // E08 T135b2: the trades' and services'.
    let used = used.chain(plan.trades.iter().map(|&(_, o)| o));
    // E09 T84: the Obelisk's and the Grail's.
    let used = used.chain(travel::objects(&plan.travel));
    let used = used.map(|o| o + 1).max().unwrap_or(0);
    m.templates.extend((0..used.max(BLOCKERS.len())).map(|o| {
        let (blocked, visitable) = masks(o);
        let (class, subclass, _) = KINDS[o / BLOCKERS.len()];
        Template {
            subclass,
            ..template(class, blocked, visitable)
        }
    }));
    // The first hero on each tile stays; its tile becomes land if it is water or rock.
    let mut heroes: Vec<(Spot, &Slots)> = Vec::new();
    for ((x, y, z), army) in &plan.heroes {
        let at = (x % side, y % side, z % levels);
        if heroes.iter().all(|&(taken, _)| taken != at) {
            heroes.push((at, army));
        }
    }
    // E08 T52: the first hero's full army, the goblins near it and its mate on the tile beside
    // it (none on a tile another hero holds), the last hero.
    let exchange = plan.exchange.as_ref();
    let full: Slots = exchange.and_then(|e| e.full.as_ref()).map(|counts| {
        FULL_ARMY
            .iter()
            .zip(counts)
            .map(|(&creature, &count)| Some((creature, count)))
            .collect()
    });
    let none: Slots = None;
    let mut goblins = None;
    let mut mate = None;
    if let (Some(exchange), Some(&((hx, hy, hz), _))) = (exchange, heroes.first()) {
        let beside = |direction: u8| {
            let (dx, dy) = DIRECTIONS[usize::from(direction % 8)];
            let shift = |h: u8, d: i16| {
                u8::try_from((i16::from(h) + d + i16::from(side)) % i16::from(side)).unwrap()
            };
            (shift(hx, dx), shift(hy, dy), hz)
        };
        if exchange.full.is_some() {
            heroes[0].1 = &full;
            goblins = Some((beside(exchange.mate + 4), MONSTER_OBJECTS[0]));
        }
        let at = beside(exchange.mate);
        if heroes.iter().all(|&(taken, _)| taken != at) {
            mate = Some(heroes.len());
            heroes.push((at, &none));
        }
    }
    for &((x, y, z), _) in &heroes {
        let index = (usize::from(z) * usize::from(side) + usize::from(y)) * usize::from(side)
            + usize::from(x);
        let tile = &mut m.terrain.tiles[index];
        if tile.terrain >= 8 {
            tile.terrain = 2;
        }
    }
    // The typed objects laid out, by class and subclass (a kind's type; two kinds share the gold
    // pile's, E08 T16a; the monsters' kinds the monster's) and anchor.
    let mut typed: Vec<((u32, u32), Spot)> = Vec::new();
    // E08 T75b: the tiles the objects laid out block or are visited on, and the boats, laid out
    // after them ([`boats_laid_out`]).
    let mut covered: Vec<Spot> = Vec::new();
    let mut boats: Vec<(Spot, usize)> = Vec::new();
    let colours: Vec<u8> = plan.players.iter().map(|&(colour, _)| colour).collect();
    // E08 T86b1: the ownable objects met so far, for their owners ([`Plan::owners`]).
    let mut ownables = 0;
    // E08 T96b1: the names the dwellings laid out may take, as type and anchor.
    let mut named: Vec<(ObjectTypeId, Spot)> = Vec::new();
    for &((x, y, z), shape) in plan.blockers.iter().chain(&goblins) {
        let (ax, ay, az) = (x % side, y % side, z % levels);
        if BOAT_OBJECTS.contains(&shape) {
            boats.push(((ax, ay, az), shape));
            continue;
        }
        let (blocked, visitable) = masks(shape);
        let covers = |&((hx, hy, hz), _): &(Spot, _)| {
            hz == az
                && blocked.iter().chain(visitable).any(|&(column, row)| {
                    ax.checked_sub(column) == Some(hx) && ay.checked_sub(row) == Some(hy)
                })
        };
        // At most one typed object of a kind on an anchor (E08 T14's review): what a viewer sees
        // and is told names a typed object by type and anchor, never by index (ADR-0016 point 6),
        // so a second object of the type on the anchor would share the name, and a removal could
        // not say which of the two left the view (the T13b view property failed on two campfires
        // of other shapes on one anchor). The engine removes the visited one either way.
        let kind = shape / BLOCKERS.len();
        let (class, subclass, _) = KINDS[kind];
        // Every monster has one type, whatever its creature (E08 T20b3b1); so has every placed
        // artifact, whatever its artifact (E08 T64b).
        let subclass = if class == 54 || class == 5 {
            0
        } else {
            subclass
        };
        let twin = kind > 0 && typed.contains(&((class, subclass), (ax, ay, az)));
        // E08 T96b1: a dwelling's name, a random dwelling's every outcome's (its type and moved
        // anchor, `dwelling_outcomes`), which no other dwelling may share (the build's name check,
        // `SetupError::SharedAnchor`); a random dwelling's outcomes' tiles, on which no hero may
        // stand (`SetupError::RandomDwellingTile`) and no boat lie (`SetupError::Boat`).
        let identifier = u32::try_from(m.objects.len()).unwrap();
        let body = body(kind, v, identifier);
        let outcomes = dwelling_outcomes(kind, &body);
        let names: Vec<(ObjectTypeId, Spot)> = match class {
            17 | 20 => {
                let key = codes::object_type(class, subclass).flatten().unwrap();
                let id = FAITHFUL.adventure().object_type_by_key(key).unwrap();
                vec![(id, (ax, ay, az))]
            }
            _ => outcomes
                .iter()
                .map(|&(id, _, shift)| (id, (ax + shift, ay, az)))
                .collect(),
        };
        let reach = dwelling_reach(kind, &body, (ax, ay, az), side);
        let shared = names.iter().any(|name| named.contains(name));
        let refused = heroes.iter().any(|&(at, _)| reach.contains(&at));
        // E08 T86b1: an ownable object takes the next owner ((E08 T96b1) a dwelling and a random
        // dwelling too); one of [`OWNABLE`] entered on water is left out (the import refuses it:
        // `Unsupported::OwnedOnWater`, ADV-OWN-002). (E08 T97b1) A dwelling or a random dwelling
        // entered on water is laid out, as the import builds it: a hero in a boat visits it as on
        // land (survey `E08-dwellings.md` §17, ADV-DWL-004).
        let owner = ownable(kind).then(|| {
            ownables += 1;
            let drawn = plan.owners.get((ownables - 1) % plan.owners.len().max(1));
            drawn.copied().flatten().map_or(NEUTRAL_OWNER, |n| {
                u32::from(colours[usize::from(n) % colours.len()])
            })
        });
        let afloat = OWNABLE.contains(&kind)
            && visitable.iter().any(|&(column, row)| {
                let (Some(ex), Some(ey)) = (ax.checked_sub(column), ay.checked_sub(row)) else {
                    return false;
                };
                let index = (usize::from(az) * usize::from(side) + usize::from(ey))
                    * usize::from(side)
                    + usize::from(ex);
                m.terrain.tiles[index].terrain == 8
            });
        if !twin && !afloat && !shared && !refused && !heroes.iter().any(covers) {
            if kind > 0 {
                typed.push(((class, subclass), (ax, ay, az)));
            }
            named.extend(names);
            covered.extend(reach);
            let template = 1 + u32::try_from(shape).unwrap();
            let mut o = object(ax, ay, template, body);
            o.pos.z = az;
            match (owner, &mut o.body) {
                (Some(colour), Body::Mine { owner } | Body::Owned { owner }) => *owner = colour,
                (Some(colour), Body::RandomDwelling(d)) => d.owner = colour,
                _ => {}
            }
            m.objects.push(o);
            covered.extend(
                blocked
                    .iter()
                    .chain(visitable)
                    .filter_map(|&(column, row)| {
                        Some((ax.checked_sub(column)?, ay.checked_sub(row)?, az))
                    }),
            );
        }
    }
    teleporters_laid_out(&mut m, plan, &heroes, &mut covered);
    // E09 T9b1: each hero's owner, as the heroes are laid out below.
    let owners: Vec<u8> = (0..heroes.len())
        .map(|i| colours[if Some(i) == mate { 0 } else { i } % colours.len()])
        .collect();
    garrisons_laid_out(&mut m, plan, &heroes, &owners, &mut covered);
    bonuses_laid_out(&mut m, plan, &heroes, &mut covered);
    let watered = towns_laid_out(&mut m, plan, &heroes, &owners, &mut covered);
    // E09 T84: the Obelisks and the Grail after the towns, which keep their tiles.
    travel::travel_laid_out(&mut m, plan, &heroes, &mut covered);
    boats_laid_out(&mut m, &boats, watered, &mut covered);
    // E08 T42: the hero with Nomads (AB and SoD know the creature).
    let nomads = plan
        .nomads
        .filter(|_| v != Version::RoE)
        .map(|(n, count)| (usize::from(n) % heroes.len(), count));
    for (index, &((x, y, z), army)) in (0u8..).zip(&heroes) {
        let mut army: Option<Vec<Option<Stack>>> = army.as_ref().map(|slots| {
            slots
                .iter()
                .map(|slot| slot.map(|(creature, count)| Stack { creature, count }))
                .collect()
        });
        if let Some((_, count)) = nomads.filter(|&(hero, _)| hero == usize::from(index)) {
            let slots = army.get_or_insert_with(|| vec![None; 7]);
            slots[0] = Some(Stack {
                creature: NOMADS,
                count,
            });
        }
        let hero_type = (u16::from(plan.hero_types) + 7 * u16::from(index)) % 128;
        let backpack = plan
            .backpacks
            .get(usize::from(index))
            .filter(|b| !b.is_empty());
        let kit = plan.kits.get(usize::from(index));
        let worn_kit = kit.map_or(&[][..], |kit| &kit.worn[..]);
        // A hero with skills of its own wears a Spell Book (artifact 0, on the map's book entry
        // 17; E08 T19b2, until T49a in the head's): Eagle Eye's picks are learned only with it
        // (HER-SPL-006), and its type may have none. Since E08 T42 its kit's skills are its own
        // too.
        let mut skills = plan.skills.get(usize::from(index)).cloned().flatten();
        if let Some(kit) = kit.filter(|kit| !kit.skills.is_empty()) {
            skills.get_or_insert_with(Vec::new).extend(&kit.skills);
        }
        // E08 T52: the mate's Scholar and Wisdom are its skills of its own; it and the first hero
        // wear a Spell Book (HER-SPL-007: a meeting teaches only between two books), the mate
        // Elixir of Life's parts, and on a SoD map its spells of its own.
        let mated = exchange.filter(|_| Some(usize::from(index)) == mate);
        if let Some(exchange) = mated {
            let levels = [(SCHOLAR, exchange.scholar), (WISDOM, exchange.wisdom)];
            skills = Some(levels.into_iter().filter(|&(_, l)| l > 0).collect());
        }
        let parts = mated
            .filter(|e| e.parts)
            .map_or(&[][..], |_| &ELIXIR_PARTS[..]);
        // E08 T144b: a caster wears a Spell Book with its adventure spells of its own.
        let caster = casts::caster_of(plan, usize::from(index), heroes.len());
        // E09 T84: Town Portal's caster on a SoD map, with Earth Magic at its level, if any.
        let portal = travel::portal_of(plan, usize::from(index), heroes.len());
        if let Some(portal) = portal {
            travel::with_earth(skills.get_or_insert_with(Vec::new), portal.earth);
        }
        let book = skills.is_some()
            || (index == 0 && exchange.is_some())
            || caster.is_some()
            || portal.is_some();
        let own = backpack.is_some() || book || !worn_kit.is_empty();
        let artifacts = own.then(|| {
            let mut worn = vec![None; v.artifact_slots()];
            if book {
                worn[17] = Some(0);
            }
            for &artifact in worn_kit {
                let movers = MOVERS.iter().chain(&SEAFARERS);
                let (_, slot) = movers.into_iter().find(|&&(a, _)| a == artifact).unwrap();
                worn[*slot] = Some(artifact);
            }
            for &(artifact, slot) in parts {
                worn[slot] = Some(artifact);
            }
            Artifacts {
                worn,
                backpack: backpack.into_iter().flatten().copied().map(Some).collect(),
            }
        });
        let mate_spells = mated.map_or(&[][..], |e| &e.spells[..]);
        let mate_spells = mate_spells.iter().map(|&i| MATE_SPELLS[i]);
        let cast_spells = caster.map_or(&[][..], |c| &c.spells[..]);
        let cast_spells = cast_spells.iter().map(|&i| casts::ADVENTURE_SPELLS[i]);
        let portal_spell = portal.map(|_| travel::TOWN_PORTAL);
        let own: Vec<u8> = mate_spells.chain(cast_spells).chain(portal_spell).collect();
        let spells = (v == Version::Sod && !own.is_empty()).then(|| {
            let mut bits = vec![0u8; 9];
            for spell in own {
                bits[usize::from(spell / 8)] |= 1 << (spell % 8);
            }
            Bits(bits)
        });
        // AB's one spell byte: a caster's first spell beside its type's own, else none.
        let spell = (v == Version::Ab)
            .then(|| caster.map_or(u8::MAX, |c| casts::ADVENTURE_SPELLS[c.spells[0]]));
        let primary_skills = caster
            .map(|c| c.knowledge)
            .or(portal.map(|p| p.knowledge))
            .filter(|_| v == Version::Sod)
            .map(|knowledge| [1, 1, 1, knowledge]);
        let owner = if mated.is_some() {
            0
        } else {
            usize::from(index)
        };
        let body = HeroBody {
            identifier: (v != Version::RoE).then_some(u32::from(index)),
            owner: colours[owner % colours.len()],
            hero_type: u8::try_from(hero_type).unwrap(),
            experience: (v != Version::Sod).then_some(0),
            army,
            patrol: u8::MAX,
            sex: u8::MAX,
            spell,
            artifacts,
            secondary_skills: skills,
            spells,
            primary_skills,
            ..HeroBody::default()
        };
        let mut o = object(x + 1, y, HERO_TEMPLATE, Body::Hero(Box::new(body)));
        o.pos.z = z;
        m.objects.push(o);
    }
    m
}

/// The plan's teleporters laid out after its other objects but the towns and the boats (E08
/// T106b1; increment 11's design note §14), each where the game's build takes it: every visitable
/// tile of it on the map on its surface (A-42, `SetupError::TeleporterSurface`: a monolith's and a
/// gate's on land, a Whirlpool's on water; rock is neither), one at least; and no tile of it on a
/// hero's tile or on one an object laid out before blocks or is visited on (`covered`), so that
/// each of its visitable tiles is listed for it (ADV-TEL-002: the last object visited from a tile)
/// and no two of a type share an anchor. A teleporter anywhere else is left out; plans without
/// teleporters keep their maps.
fn teleporters_laid_out(
    m: &mut RawMap,
    plan: &Plan,
    heroes: &[(Spot, &Slots)],
    covered: &mut Vec<Spot>,
) {
    let (side, levels) = (plan.side, 1 + u8::from(plan.two_levels));
    for &((x, y, z), teleporter) in &plan.teleporters {
        let (ax, ay, az) = (x % side, y % side, z % levels);
        let (blocked, visitable) = masks(teleporter);
        let tiles = |mask: Mask| -> Vec<Spot> {
            mask.iter()
                .filter_map(|&(column, row)| {
                    Some((ax.checked_sub(column)?, ay.checked_sub(row)?, az))
                })
                .collect()
        };
        let (blocks, visits) = (tiles(blocked), tiles(visitable));
        let water = teleporter == WHIRLPOOL_OBJECT;
        let surface = |&(tx, ty, tz): &Spot| {
            let index = (usize::from(tz) * usize::from(side) + usize::from(ty)) * usize::from(side)
                + usize::from(tx);
            let terrain = m.terrain.tiles[index].terrain;
            if water { terrain == 8 } else { terrain < 8 }
        };
        let taken = |t: &Spot| covered.contains(t) || heroes.iter().any(|&(at, _)| at == *t);
        if visits.is_empty()
            || !visits.iter().all(surface)
            || blocks.iter().chain(&visits).any(taken)
        {
            continue;
        }
        let template = 1 + u32::try_from(teleporter).unwrap();
        let mut o = object(ax, ay, template, Body::None);
        o.pos.z = az;
        m.objects.push(o);
        covered.extend(blocks.into_iter().chain(visits));
    }
}

/// The object of the plan's garrison `g` on a map of version `v` (E08 T116b1): its kind's of
/// [`GARRISON_OBJECTS`], on an RoE map a vertical one's horizontal twin of its subclass.
fn garrison_object(g: &GarrisonPlan, v: Version) -> usize {
    let kind = usize::from(g.kind) % GARRISON_OBJECTS.len();
    GARRISON_OBJECTS[if v == Version::RoE { kind % 2 } else { kind }]
}

/// The plan's map garrisons laid out after its teleporters (E08 T116b1; [`GarrisonPlan`]), each
/// where the import builds it: its anchor one right of a horizontal one's entrance or one below a
/// vertical one's, on the map; its entrance on land (an ownable object entered from water is
/// refused, `Unsupported::OwnedOnWater`, ADV-OWN-002; one on rock is never reached); none of its
/// tiles a hero's (a hero standing in a garrison at load is no case of the plans) or one an object
/// laid out before blocks or is visited on (`covered`, which takes its tiles); on an RoE map a
/// vertical one as the horizontal one of its subclass ([`garrison_object`]) and every one
/// removable (RoE stores no flag, `garrisons_bonuses.rs`). Its owner the hero's (`owners`), a
/// playing colour or none. A garrison anywhere else is left out; plans without garrisons keep
/// their maps.
fn garrisons_laid_out(
    m: &mut RawMap,
    plan: &Plan,
    heroes: &[(Spot, &Slots)],
    owners: &[u8],
    covered: &mut Vec<Spot>,
) {
    let (v, side) = (plan.version, plan.side);
    let colours: Vec<u8> = plan.players.iter().map(|&(colour, _)| colour).collect();
    for g in &plan.garrisons {
        let shape = garrison_object(g, v);
        let ((dx, dy), hero) = g.at;
        let index = usize::from(hero) % heroes.len();
        let ((hx, hy, z), _) = heroes[index];
        let at = |h: u8, d: u8| (h + side + d - 2) % side;
        let (ex, ey) = (at(hx, dx), at(hy, dy));
        let horizontal = KINDS[shape / BLOCKERS.len()].0 == 33;
        let (ax, ay) = if horizontal {
            (ex + 1, ey)
        } else {
            (ex, ey + 1)
        };
        if ax >= side || ay >= side {
            continue;
        }
        let (blocked, visitable) = masks(shape);
        let tiles: Vec<Spot> = blocked
            .iter()
            .chain(visitable)
            .filter_map(|&(column, row)| Some((ax.checked_sub(column)?, ay.checked_sub(row)?, z)))
            .collect();
        let index_of = |(tx, ty, tz): Spot| {
            (usize::from(tz) * usize::from(side) + usize::from(ty)) * usize::from(side)
                + usize::from(tx)
        };
        let land = m.terrain.tiles[index_of((ex, ey, z))].terrain < 8;
        let taken = |t: &Spot| covered.contains(t) || heroes.iter().any(|&(at, _)| at == *t);
        if tiles.len() < blocked.len() || !land || tiles.iter().any(taken) {
            continue;
        }
        let owner = match g.owner {
            GarrisonOwner::Near => u32::from(owners[index]),
            GarrisonOwner::Player(n) => u32::from(colours[usize::from(n) % colours.len()]),
            GarrisonOwner::Neutral => NEUTRAL_OWNER,
        };
        let army = g
            .army
            .iter()
            .map(|slot| slot.map(|(creature, count)| Stack { creature, count }))
            .collect();
        let body = Body::Garrison {
            owner,
            army,
            removable: g.removable || v == Version::RoE,
        };
        let template = 1 + u32::try_from(shape).unwrap();
        let mut o = object(ax, ay, template, body);
        o.pos.z = z;
        m.objects.push(o);
        covered.extend(tiles);
    }
}

/// The plan's bonus visitables laid out after its garrisons (E08 T116b2; [`Plan::bonuses`]), each
/// where the import builds it: every tile of its template on the map, its visitable tiles on its
/// surface (land for the twelve, rock not: never reached; water for the sea's three, which only a
/// boat visits, ADV-BON-001), none of its tiles a hero's (a hero standing on an entered one at
/// load is no case of the plans) or one an object laid out before blocks or is visited on
/// (`covered`, which takes its tiles), so that each of its visitable tiles is listed for it and no
/// two of a type share an anchor. One anywhere else is left out; plans without bonus visitables
/// keep their maps. (E08 T125b2a) The creature banks after them, laid out alike ([`Plan::banks`]):
/// the nine on land, the sea's two on water (the Shipwreck's tile beside the coast or not); (E09
/// T40b) the map Taverns and Dens, on land ([`Plan::taverns`]); (E08 T135b2) the trades and
/// services last, on land ([`Plan::trades`]).
fn bonuses_laid_out(
    m: &mut RawMap,
    plan: &Plan,
    heroes: &[(Spot, &Slots)],
    covered: &mut Vec<Spot>,
) {
    let (side, levels) = (plan.side, 1 + u8::from(plan.two_levels));
    let laid = plan.bonuses.iter().chain(&plan.banks).chain(&plan.taverns);
    for &((x, y, z), bonus) in laid.chain(&plan.trades) {
        let (ax, ay, az) = (x % side, y % side, z % levels);
        let (blocked, visitable) = masks(bonus);
        let tiles = |mask: Mask| -> Vec<Spot> {
            mask.iter()
                .filter_map(|&(column, row)| {
                    Some((ax.checked_sub(column)?, ay.checked_sub(row)?, az))
                })
                .collect()
        };
        let (blocks, visits) = (tiles(blocked), tiles(visitable));
        let water = BONUS_OBJECTS[BONUSES_ON_LAND..].contains(&bonus)
            || BANK_OBJECTS[BANKS_ON_LAND..].contains(&bonus);
        let surface = |&(tx, ty, tz): &Spot| {
            let index = (usize::from(tz) * usize::from(side) + usize::from(ty)) * usize::from(side)
                + usize::from(tx);
            let terrain = m.terrain.tiles[index].terrain;
            if water { terrain == 8 } else { terrain < 8 }
        };
        let taken = |t: &Spot| covered.contains(t) || heroes.iter().any(|&(at, _)| at == *t);
        if blocks.len() < blocked.len()
            || visits.len() < visitable.len()
            || !visits.iter().all(surface)
            || blocks.iter().chain(&visits).any(taken)
        {
            continue;
        }
        let template = 1 + u32::try_from(bonus).unwrap();
        let mut o = object(ax, ay, template, Body::None);
        o.pos.z = az;
        m.objects.push(o);
        covered.extend(blocks.into_iter().chain(visits));
    }
}

/// The tiles a town blocks (its entrance among them), as `(column, row)` left of and above its
/// anchor ([`super::towns::town_template`]'s), and its entrance.
pub(super) const TOWN_BLOCKED: Mask = &[
    (0, 0),
    (1, 0),
    (2, 0),
    (3, 0),
    (4, 0),
    (1, 1),
    (2, 1),
    (3, 1),
];
pub(super) const TOWN_ENTRANCE: (u8, u8) = (2, 0);

/// The plan's towns laid out after its other objects but the boats (E09 T9b1; [`TownPlan`]), each
/// with a template of its own after the others: its anchor on the map, its entrance on the map's
/// land, none of its tiles a hero's (the import refuses a hero in a town, a hero on its entrance
/// would be its visitor at load) or another object's (`covered`, which takes its tiles); a town
/// anywhere else is left out. Plans without towns keep their maps (the committed ones,
/// `fixtures.rs`). (E09 T60b) A service town with a Shipyard ([`services::shipyard`]) makes water
/// of the tiles at its type's boat offsets from its entrance (TWN-SET-011) that are on the map,
/// no hero's and no object's, so that its spot is one of them; returns whether any town did (the
/// coast is then marked, [`boats_laid_out`]).
fn towns_laid_out(
    m: &mut RawMap,
    plan: &Plan,
    heroes: &[(Spot, &Slots)],
    owners: &[u8],
    covered: &mut Vec<Spot>,
) -> bool {
    let mut watered = false;
    let side = plan.side;
    let colours: Vec<u8> = plan.players.iter().map(|&(colour, _)| colour).collect();
    let colour = |n: u8| colours[usize::from(n) % colours.len()];
    for town in &plan.towns {
        let ((dx, dy), hero) = town.at;
        let hero = usize::from(hero) % heroes.len();
        let ((hx, hy, hz), _) = heroes[hero];
        let (ex, ey) = if town.visited {
            (hx, hy)
        } else {
            ((hx + side + dx - 2) % side, (hy + side - 1 - dy) % side)
        };
        let (ax, ay) = (ex + TOWN_ENTRANCE.0, ey + TOWN_ENTRANCE.1);
        let tiles: Vec<Spot> = TOWN_BLOCKED
            .iter()
            .filter_map(|&(column, row)| Some((ax.checked_sub(column)?, ay.checked_sub(row)?, hz)))
            .collect();
        let index = (usize::from(hz) * usize::from(side) + usize::from(ey)) * usize::from(side)
            + usize::from(ex);
        let visitor = |t: &Spot| town.visited && *t == (ex, ey, hz);
        let taken =
            |t: &Spot| covered.contains(t) || heroes.iter().any(|&(at, _)| at == *t && !visitor(t));
        if ax >= side || m.terrain.tiles[index].terrain >= 8 || tiles.iter().any(taken) {
            continue;
        }
        let owner = if town.visited {
            owners[hero]
        } else {
            town.owner.map_or(u8::MAX, colour)
        };
        add_town(m, (ax, ay, hz), town, owner, town.alignment.map(colour));
        covered.extend(tiles);
        if town.service.is_some_and(services::shipyard) {
            for &(column, row) in services::boat_offsets() {
                let x = ex.checked_add_signed(column).filter(|&x| x < side);
                let y = ey.checked_add_signed(row).filter(|&y| y < side);
                let Some(spot) = x.zip(y).map(|(x, y)| (x, y, hz)) else {
                    continue;
                };
                if covered.contains(&spot) || heroes.iter().any(|&(at, _)| at == spot) {
                    continue;
                }
                let index = (usize::from(hz) * usize::from(side) + usize::from(spot.1))
                    * usize::from(side)
                    + usize::from(spot.0);
                m.terrain.tiles[index] = Tile {
                    terrain: 8,
                    ..Tile::default()
                };
                watered = true;
            }
        }
    }
    watered
}

/// A plan's town object pushed onto `m`, anchored at `anchor` (E09 T9b1's [`towns_laid_out`];
/// E09 T9b2b: the hygiene property's added towns, `view.rs`): of `town`'s faction (class 98, the
/// code modulo the map version's factions) or a random town (77) whose alignment is `alignment`
/// (a colour) on a SoD map, else none (its owner's); owned by `owner` (a colour, `u8::MAX`
/// neutral); with `town`'s garrison, formation and buildings ([`TOWN_BUILDINGS`]); its template
/// appended after `m`'s ([`super::towns::town_template`]).
pub(super) fn add_town(
    m: &mut RawMap,
    (ax, ay, az): Spot,
    town: &TownPlan,
    owner: u8,
    alignment: Option<u8>,
) {
    let v = m.header.version;
    let factions = if v == Version::RoE { 8 } else { 9 };
    let (class, subclass) = town
        .faction
        .map_or((77, 0), |f| (98, u32::from(f % factions)));
    let alignment = alignment
        .filter(|_| class == 77 && v == Version::Sod)
        .unwrap_or(u8::MAX);
    let garrison = town.garrison.as_ref().map(|slots| {
        slots
            .iter()
            .map(|slot| slot.map(|(creature, count)| Stack { creature, count }))
            .collect()
    });
    let identifier = u32::try_from(m.objects.len()).unwrap();
    let body = TownBody {
        identifier: (v != Version::RoE).then_some(identifier),
        owner,
        garrison,
        formation: u8::from(town.tight),
        // E09 T60b: a service town's custom set.
        buildings: town.service.map_or_else(
            || TOWN_BUILDINGS[town.buildings].clone(),
            services::buildings,
        ),
        required_spells: (v != Version::RoE).then(|| Bits(vec![0; 9])),
        banned_spells: Bits(vec![0; 9]),
        alignment,
        // E09 T19b: before SoD a town event fires for humans too, as the map's ([`lay_out`]).
        events: town
            .events
            .iter()
            .map(|e| TownEvent {
                event: TimedEvent {
                    human: e.event.human || v != Version::Sod,
                    ..e.event.clone()
                },
                ..e.clone()
            })
            .collect(),
        ..TownBody::default()
    };
    let template = u32::try_from(m.templates.len()).unwrap();
    m.templates
        .push(super::towns::town_template(class, subclass));
    let mut o = object(ax, ay, template, Body::Town(Box::new(body)));
    o.pos.z = az;
    m.objects.push(o);
}

/// The plan's boats laid out after its other objects (E08 T75b), each where the setup takes it
/// (ADV-SEA-001): on water, on no tile an object blocks or is visited on (`covered`), and on no
/// earlier boat's tile (the heroes stand on land, [`lay_out`]); a boat anywhere else is left out.
/// A map with boats has its coast marked as the game's maps have (the flag of every tile but
/// water with water on a neighbour, `h3_map::writer`'s): a boat lands only on the coast
/// (ADV-SEA-003, D-42). Plans without boats keep their maps (the committed ones, `fixtures.rs`).
/// (E09 T60b) So does a map whose service towns made water at their spots (`coast`): a boat built
/// there lands too.
fn boats_laid_out(m: &mut RawMap, boats: &[(Spot, usize)], coast: bool, covered: &mut Vec<Spot>) {
    let side = m.terrain.size;
    if coast || !boats.is_empty() {
        let water: Vec<bool> = m.terrain.tiles.iter().map(|t| t.terrain == 8).collect();
        for (i, tile) in m.terrain.tiles.iter_mut().enumerate() {
            let (x, y, z) = (i % side, i / side % side, i / side / side);
            let near = |c: usize| c.saturating_sub(1)..=(c + 1).min(side - 1);
            let coast = near(y).any(|ny| near(x).any(|nx| water[(z * side + ny) * side + nx]));
            if !water[i] && coast {
                tile.flags |= codes::COAST;
            }
        }
    }
    for &((x, y, z), shape) in boats {
        let index = (usize::from(z) * side + usize::from(y)) * side + usize::from(x);
        if m.terrain.tiles[index].terrain == 8 && !covered.contains(&(x, y, z)) {
            covered.push((x, y, z));
            let template = 1 + u32::try_from(shape).unwrap();
            let mut o = object(x, y, template, Body::None);
            o.pos.z = z;
            m.objects.push(o);
        }
    }
}

/// The plan's map written, read back and imported, and a game started on it with `seed`.
fn start(plan: &Plan, rules: &GameRuleset, seed: u64) -> GameState {
    start_on(&lay_out(plan), rules, seed)
}

/// The plan's map with `experience`, if any, as its heroes' custom experience, by the hero's index
/// in the map's order (E08 T31: their levels at load, GAM-SET-002).
pub(super) fn experienced(plan: &Plan, experience: Option<&[u32]>) -> RawMap {
    let mut m = lay_out(plan);
    let heroes = m.objects.iter_mut().filter_map(|o| match &mut o.body {
        Body::Hero(hero) => Some(hero),
        _ => None,
    });
    for (hero, &amount) in heroes.zip(experience.unwrap_or_default()) {
        hero.experience = Some(amount);
    }
    m
}

/// The map written, read back and imported, and a game started on it with `seed` at the map's
/// difficulty (the header's rating, which the import leaves to the game: E08 T14b's tests take
/// it as the game's).
/// Since E10 T4 made [`endless_without_towns`] (E10 decision 26).
pub(super) fn start_on(m: &RawMap, rules: &GameRuleset, seed: u64) -> GameState {
    endless_without_towns(start_ending_on(m, rules, seed))
}

/// [`start_on`]'s game as built, ending by the rules whatever its players hold (E10 T4).
pub(super) fn start_ending_on(m: &RawMap, rules: &GameRuleset, seed: u64) -> GameState {
    let mut m = m.clone();
    patrolled(&mut m);
    let m = parse(&encode(&m), &Limits::default()).unwrap();
    let mut setup = import(&m, rules).unwrap();
    setup.difficulty = m.header.difficulty;
    GameState::new(rules, &setup, seed).unwrap()
}

/// Gives the heroes and the prisoners of `m` a patrol byte by their type (GAM-HER-007, E12 T40):
/// none, 0, 3 and none by its top bit alone, in turn. No draw and not in [`lay_out`], so no plan,
/// seed or committed fixture moves. No rule reads a patrol: the games play on alike, and what tells
/// one, the owner's views, a hire's and a freed prisoner's last part and a player's world, the
/// oracles check.
fn patrolled(m: &mut RawMap) {
    for object in &mut m.objects {
        if let Body::Hero(hero) = &mut object.body {
            hero.patrol = [u8::MAX, 0, 3, 0x80][usize::from(hero.hero_type % 4)];
        }
    }
}

/// `state`, a game just built, made [`GameState::endless`] when one of its players holds no town
/// (E10 decision 26: the E08 fixture maps and the plans, made before the game's end, start
/// players without a town or with nothing, whom a check defeats at the first command or after
/// seven days of their own, GAM-END-001, -002, ending their games before their objects are met).
/// A game whose every player holds a town (the E09 towns maps, some plans) plays to its end by
/// the rules, which the plans' oracles follow.
pub(super) fn endless_without_towns(state: GameState) -> GameState {
    let adventure = state.adventure();
    let holds = |player| {
        (adventure.map().towns().iter()).any(|&index| adventure.owner(index) == Some(player))
    };
    let players = (0..state.players()).zip(0..=u8::MAX);
    if players.map(|(_, raw)| PlayerId::new(raw)).all(holds) {
        state
    } else {
        state.endless()
    }
}

/// The random dwellings of the map `m` as the game built on it with `rules` resolved them (E08
/// T96b1; ADV-DWL-005, increment 10's design note §5, §14), read apart from the build: each random
/// dwelling of the import's setup (its holds a faction set and a level range) is on `state`'s map
/// a dwelling of a type its holds name (a faction of the set, the dwelling of a level of the range
/// in that faction's table), with that type's blocked and visitable cells as its masks, its anchor
/// the setup's moved right by the type's shift, holding nothing and owned as the setup says; and
/// its type one of the outcomes the map's bytes name (its class, subclass and body read back,
/// [`dwelling_outcomes`], apart from the import's holds), its anchor the map's moved by that
/// outcome's shift. The number of them.
fn check_resolved(
    rules: &GameRuleset,
    m: &RawMap,
    state: &GameState,
) -> Result<usize, TestCaseError> {
    let m = parse(&encode(m), &Limits::default()).unwrap();
    let setup = import(&m, rules).unwrap();
    let (part, adventure) = (rules.adventure(), state.adventure());
    // The map's random dwellings in its order, which the import keeps (it leaves out none: a
    // plan lays out none entered on water): each one's outcomes read from its bytes read back
    // (its kind by its template, its faction set and level range by its body;
    // [`dwelling_outcomes`]), apart from the import's holds.
    let mut raw = m
        .objects
        .iter()
        .filter(|o| matches!(o.body, Body::RandomDwelling(_)));
    let mut resolved = 0;
    for (i, placed) in setup.map.objects.iter().enumerate() {
        let Holds::RandomDwelling { factions, levels } = &placed.holds else {
            continue;
        };
        resolved += 1;
        // A random dwelling is an object of the static map, which the build resolves in place.
        let object = &adventure.map().objects()[i];
        let Some(o) = raw.next() else {
            return Err(fail(format!("random dwelling {i} not in the map")));
        };
        let kind = usize::try_from(o.template - 1).unwrap() / BLOCKERS.len();
        let read = dwelling_outcomes(kind, &o.body);
        let ty = object.object_type.unwrap();
        let Some(&(_, _, shift)) = read.iter().find(|&&(named, _, _)| named == ty) else {
            return Err(fail(format!(
                "random dwelling {i} resolved to {ty:?}, not one of the map's {read:?}"
            )));
        };
        let at = TilePos::new(
            u16::from(o.pos.x) + u16::from(shift),
            u16::from(o.pos.y),
            o.pos.z,
        );
        prop_assert_eq!(object.anchor, at, "random dwelling {}", i);
        let outcomes: Vec<ObjectTypeId> = factions
            .iter()
            .flat_map(|&faction| part.random_dwelling(faction).unwrap())
            .zip((1..=7).cycle())
            .filter(|&(_, level)| (levels.0..=levels.1).contains(&level))
            .map(|(&ty, _)| ty)
            .collect();
        prop_assert!(outcomes.contains(&ty), "random dwelling {}: {:?}", i, ty);
        let Some(&ObjectKind::Dwelling {
            blocked,
            visitable,
            shift,
            ..
        }) = part.object_type(ty).map(|t| &t.kind)
        else {
            return Err(fail(format!("random dwelling {i} resolved to no dwelling")));
        };
        prop_assert_eq!((object.blocked, object.visitable), (blocked, visitable));
        let moved = TilePos::new(
            placed.anchor.x + u16::from(shift),
            placed.anchor.y,
            placed.anchor.level,
        );
        prop_assert_eq!(object.anchor, moved);
        prop_assert_eq!(&object.holds, &Holds::Nothing);
        prop_assert_eq!(adventure.owner(i), placed.owner);
    }
    prop_assert!(
        raw.next().is_none(),
        "a random dwelling of the map not imported"
    );
    Ok(resolved)
}

/// The channels of the map `m` as the game `state` built on it lists them (E08 T106b1;
/// ADV-TEL-002, increment 11's design note §5, §14), read apart from the build: a plan lays out
/// each teleporter alone on its tiles ([`teleporters_laid_out`]), so the one-way exits' and the
/// two-way monoliths' visitable tiles on the map by channel, and every Whirlpool's with its
/// anchor, in the walk's order (level, row, column); the gates' entries likewise, each paired with
/// one on the other level both ways or with none, the unpaired ones all on one level (the pairing
/// pairs while both levels hold an unpaired gate), each pair as D-56 reads the original's: over the
/// entries in the walk's order, each one still unpaired with the unpaired entry after it on
/// another level at the least truncated distance, the first on a tie. The number of teleporters
/// laid out.
fn check_channels(m: &RawMap, state: &GameState) -> Result<usize, TestCaseError> {
    let side = u16::try_from(m.terrain.size).unwrap();
    let walk = |p: &TilePos| (p.level, p.y, p.x);
    let (mut exits, mut two_way, mut gates, mut whirlpools, mut count) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), 0);
    for o in &m.objects {
        let Some(object) = usize::try_from(o.template)
            .ok()
            .and_then(|t| t.checked_sub(1))
            .filter(|&object| object < KINDS.len() * BLOCKERS.len())
            .filter(|_| o.template != HERO_TEMPLATE && !matches!(o.body, Body::Town(_)))
        else {
            continue;
        };
        let (class, subclass, _) = KINDS[object / BLOCKERS.len()];
        if ![43, 44, 45, 103, 111].contains(&class) {
            continue;
        }
        count += 1;
        let anchor = TilePos::new(o.pos.x.into(), o.pos.y.into(), o.pos.z);
        let tiles = masks(object).1.iter().filter_map(|&(column, row)| {
            let (x, y) = (
                u16::from(o.pos.x).checked_sub(column.into())?,
                u16::from(o.pos.y).checked_sub(row.into())?,
            );
            (x < side && y < side).then(|| TilePos::new(x, y, o.pos.z))
        });
        for tile in tiles {
            let channel = u8::try_from(subclass).unwrap();
            match class {
                44 => exits.push((channel, tile)),
                45 => two_way.push((channel, tile)),
                103 => gates.push(tile),
                111 => whirlpools.push((tile, anchor)),
                _ => {}
            }
        }
    }
    let channels = state.adventure().map().channels();
    let objects = state.adventure().map().objects();
    for (channel, listed) in [(0u8, channels.exits(0)), (1, channels.exits(1))] {
        let mut tiles: Vec<TilePos> = (exits.iter())
            .filter(|e| e.0 == channel)
            .map(|e| e.1)
            .collect();
        tiles.sort_by_key(walk);
        prop_assert_eq!(listed, &tiles[..]);
    }
    for (channel, listed) in [(0u8, channels.two_way(0)), (1, channels.two_way(1))] {
        let mut tiles: Vec<TilePos> = (two_way.iter())
            .filter(|e| e.0 == channel)
            .map(|e| e.1)
            .collect();
        tiles.sort_by_key(walk);
        prop_assert_eq!(listed, &tiles[..]);
    }
    whirlpools.sort_by_key(|(tile, _)| walk(tile));
    let listed: Vec<(TilePos, TilePos)> = (channels.whirlpools().iter())
        .map(|w| (w.tile, objects[w.object].anchor))
        .collect();
    prop_assert_eq!(listed, whirlpools);
    gates.sort_by_key(walk);
    let entries: Vec<TilePos> = channels.gates().iter().map(|g| g.tile).collect();
    prop_assert_eq!(&entries, &gates);
    let mut unpaired = Vec::new();
    for g in channels.gates() {
        match g.pair {
            Some(pair) => {
                prop_assert_ne!(pair.level, g.tile.level);
                prop_assert_eq!(channels.gate_pair(pair), Some(g.tile));
            }
            None => unpaired.push(g.tile.level),
        }
    }
    prop_assert!(
        unpaired.windows(2).all(|w| w[0] == w[1]),
        "{:?}",
        channels.gates()
    );
    let mut pairs: Vec<Option<TilePos>> = vec![None; gates.len()];
    for i in 0..gates.len() {
        if pairs[i].is_some() {
            continue;
        }
        let distance = |j: usize| {
            let (dx, dy) = (
                gates[i].x.abs_diff(gates[j].x),
                gates[i].y.abs_diff(gates[j].y),
            );
            (u64::from(dx) * u64::from(dx) + u64::from(dy) * u64::from(dy)).isqrt()
        };
        let nearest = (i + 1..gates.len())
            .filter(|&j| pairs[j].is_none() && gates[j].level != gates[i].level)
            .min_by_key(|&j| (distance(j), j));
        if let Some(j) = nearest {
            (pairs[i], pairs[j]) = (Some(gates[j]), Some(gates[i]));
        }
    }
    let built: Vec<Option<TilePos>> = channels.gates().iter().map(|g| g.pair).collect();
    prop_assert_eq!(built, pairs);
    Ok(count)
}

/// The eight directions, as column and row offsets.
const DIRECTIONS: [(i16, i16); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// The tile in `direction` (modulo 8) of `pos`; off the map's top or left it wraps to a column or
/// row far off the map.
fn toward(pos: TilePos, direction: u8) -> TilePos {
    let (dx, dy) = DIRECTIONS[usize::from(direction % 8)];
    TilePos::new(
        pos.x.wrapping_add_signed(dx),
        pos.y.wrapping_add_signed(dy),
        pos.level,
    )
}

/// One step of random play, resolved against the state it is played on.
#[derive(Debug, Clone)]
pub(super) enum Step {
    /// The acting player's `n`-th option ([`options`]) but its digs, modulo their number; since E09
    /// T82a in one step of sixteen (`n % 16 == 15`) its `n / 16`-th listed dig, if it lists one.
    Legal(u16),
    /// The acting player's `n`-th option that moves a hero onto, toward or (E08 T15b: a gate with
    /// its key, a removed object's tile) across an object's visitable tile, or (T19a) toward
    /// another player's hero (modulo their number; T14b), or as `Legal(n)` if none does: visits
    /// are rare among the reachable tiles.
    Visit(u16),
    /// The acting player ends its turn.
    EndTurn,
    /// The acting player's `n`-th legal move (modulo their number), edited; with no legal move,
    /// hero 0 with an empty path.
    Edited(u16, Edit),
    /// The acting player (`None`), or a player of the game or the one after the last, issues an
    /// arbitrary command.
    Free { player: Option<u8>, command: Free },
    /// (E08 T19b2) The acting player fights: on the map it seeks another player's hero
    /// ([`seek`]), in a battle it plays the `n`-th of its fighting commands ([`fight`]).
    Fight(u16),
    /// (E08 T52) The acting player's `n`-th management command ([`managing`], modulo their
    /// number), or as `Legal(n)` if it has none (a battle, an offer or a level-up open); since
    /// E09 T38b2 in one step of sixteen a hero's dismissal when one is listed ([`dismissal`]).
    Manage(u16),
    /// (E08 T52) On the map the acting player's hero seeks another of its own ([`meet`]); with a
    /// meeting or an army dialog open, as `Manage(n)`.
    Meet(u16),
    /// (E08 T52) The acting player's open offer to join accepted; on the map its `n`-th option
    /// that ends on a wandering monster's tile ([`join`]); else as `Meet(n)`.
    Join(u16),
    /// (E08 T86b1; increment 9's design note §15) With an army dialog open (a Leave Guards
    /// dialog's group is its mine's guards), as `Manage(n)`; its open offer (a mine's question)
    /// accepted; on the map the acting player's `n`-th option that enters a mine of its own (which
    /// opens Leave Guards), else one that enters a mine or another ownable object not its own
    /// (which flags it or asks first), else one that enters a weekly object ([`garrison`]); else
    /// as `Join(n)`.
    Garrison(u16),
    /// (E08 T86b1) The acting player's `n`-th listed `BuildBoat` (ADV-SHY-003; modulo their
    /// number), or as `Legal(n)` if it lists none.
    BuildBoat(u16),
    /// (E08 T96b1; increment 10's design note §14) Its open offer (a dwelling's guards' question
    /// or a hire question) accepted, declined in one step of four; its hire dialog answered with
    /// the `n`-th of its legal answers (a `Buy` or `Close`); on the map the acting player's `n`-th
    /// option that enters a dwelling or a Refugee Camp ([`hire`]); else as `Garrison(n)`.
    Hire(u16),
    /// (E09 T9b1; the town epic's design note §18) In a battle as `Fight(n)`; on the map the
    /// acting player's `n`-th option that enters a town, else one that gets nearer to a town not
    /// its own ([`visit_town`]); as `Hire(n)` on a map without towns.
    Town(u16),
    /// (E08 T106b1; increment 11's design note §14, §18) In a battle as `Fight(n)`; on the map the
    /// acting player's `n`-th listed `Revisit` in one step of two, else its `n`-th option that
    /// enters a teleporter, else one that gets nearer to one ([`teleport`]); as `Hire(n)` on a map
    /// without teleporters. A run's length bounds the revisits at 0 points, which repeat (the
    /// original's "unlimited cycling", decision 268).
    Jump(u16),
    /// (E09 T19b; the town epic's design note §32) The acting player's `n`-th listed build of a
    /// town (TWN-BLD-001; modulo their number), or as `Legal(n)` if it lists none.
    Build(u16),
    /// (E08 T116b1; increment 12's design note §16) In a battle as `Fight(n)`; with an exchange
    /// open its commands, listed or arbitrary, or `Close`; on the map a garrison's revisit, an
    /// option that ends on a garrison's entrance or one that gets nearer to one
    /// ([`exchange_with`]); as `Jump(n)` on a map without garrisons.
    Exchange(u16),
    /// (E08 T116b2; increment 12's design note §16) In a battle as `Fight(n)`; on the map a bonus
    /// visitable's revisit, an option that ends on a bonus visitable's visitable tile (entering
    /// one on land, visiting one of the sea's from a boat beside it), a walker's boarding of an
    /// empty boat on a map with the sea's, or one that gets nearer to a visitable tile
    /// ([`seek_bonus`]); as `Exchange(n)` on a map without bonus visitables.
    Bonus(u16),
    /// (E08 T125b2a; increment 13's design note §17) In a battle as `Fight(n)`; a creature bank's
    /// open question accepted, declined in one step of four; on the map a bank's revisit, an
    /// option that ends on a bank's visitable tile (entering one, visiting the Shipwreck from a
    /// boat or the coast beside it), a walker's boarding of an empty boat on a map with the sea's,
    /// or one that gets nearer to a visitable tile ([`seek_bank`]); as `Bonus(n)` on a map without
    /// banks.
    Bank(u16),
    /// (E08 T135b2; increment 14's design note §18) In a battle as `Fight(n)`; an open market's,
    /// Altar's or Hill Fort's answer, the listed or one drawn from its view; a War Machine
    /// Factory's question accepted, declined in one step of four; another decision settled; on the
    /// map a trade's revisit, an option that ends on a trade's entrance, or one that gets nearer to
    /// one ([`trades::seek_trade`]); as `Bank(n)` on a map without trades.
    Trade(u16),
    /// (E08 T144b; increment 15's design note §17) In a battle as `Fight(n)`; a decision settled;
    /// else a cast of the actor's, listed or at a target its hero's query gives, or the `n`-th
    /// option ([`casts::seek_cast`]).
    Cast(u16),
}

#[derive(Debug, Clone)]
pub(super) enum Edit {
    /// Without its last step.
    DropLast,
    /// With one more step, in this direction.
    Extend(u8),
    /// With one more step onto a tile the actor has not explored around the last, the first
    /// from this direction on (or in this direction if there is none).
    Beyond(u8),
    /// Its `n`-th step (modulo the path's length) replaced by the tile in this direction of the
    /// tile before it.
    Turn(u16, u8),
    /// For the hero with this id, modulo the heroes and one more.
    OtherHero(u8),
    /// Issued by the player with this id, modulo the players and one more.
    OtherPlayer(u8),
}

#[derive(Debug, Clone)]
pub(super) enum Free {
    EndTurn,
    /// The hero walks from its tile (or the map's corner) in these directions; the jump puts a
    /// tile anywhere at a step's index.
    Move {
        hero: Who,
        directions: Vec<u8>,
        jump: Option<(usize, (u16, u16, u8))>,
    },
    /// The hero walks from its tile straight (diagonally first) to this tile of its level:
    /// across explored and hidden tiles alike.
    Line {
        hero: Who,
        to: (u16, u16),
    },
    /// An answer to a pending decision (E08 T14b), of any kind (T63a: [`ANY_ANSWERS`]).
    Answer(Answer),
    /// (E08 T52) A management command of arbitrary heroes, slots, places and counts.
    Manage(Arbitrary),
    /// (E08 T106b1) A `Revisit` of an arbitrary hero (ADV-TEL-008): mostly refused, another
    /// player's hero or one on no object to visit again.
    Revisit(Who),
}

/// An arbitrary management command (E08 T52; GAM-MAN-001): its kind (modulo 9: a move, a split
/// and a dismissal of a stack, a formation, a flag, an artifact's move, an assembly, a
/// disassembly, a move onto the same slot; since E12 T46 the last few of its values an upgrade into
/// an arbitrary creature, which only a specialist's may pass, and before them since E24 M6 T9 a held
/// artifact's two drops, HER-ART-009), two heroes (or the group, `None`),
/// two slots (up to one past the army's), a count, and two places (worn or in the backpack, up to a
/// few past the last).
#[derive(Debug, Clone)]
pub(super) struct Arbitrary {
    kind: u8,
    heroes: [Option<Who>; 2],
    slots: [u8; 2],
    count: u32,
    places: [(bool, u8); 2],
}

impl Arbitrary {
    /// The command, its heroes resolved for `actor`.
    fn command(&self, state: &GameState, actor: PlayerId) -> Manage {
        let army = |who: Option<Who>| {
            who.map_or(ArmyRef::Group, |who| ArmyRef::Hero(who.hero(state, actor)))
        };
        let [a, b] = self.heroes.map(army);
        let [sa, sb] = self.slots;
        let from = ArmySlot { army: a, slot: sa };
        let to = ArmySlot { army: b, slot: sb };
        let hero = |who: Option<Who>| who.map_or(HeroId::new(0), |w| w.hero(state, actor));
        let place = |(worn, n): (bool, u8)| {
            if worn {
                ArtifactPlace::Worn(Position(usize::from(n)))
            } else {
                ArtifactPlace::Backpack(usize::from(n))
            }
        };
        let (h, at) = (
            hero(self.heroes[0]),
            Position(usize::from(self.places[0].1)),
        );
        // E12 T46 (GAM-MAN-004): four values in 256, so that the others keep their draws.
        if self.kind >= 252 {
            return Manage::Upgrade {
                hero: h,
                slot: sa,
                target: CreatureTypeId::from_raw(self.count.to_le_bytes()[0].into()),
            };
        }
        // E24 M6 T9 (HER-ART-009): the four before them. Dropped on the second place, what lay there
        // on the first: a move by the hand.
        if self.kind >= 248 {
            let [first, second] = self.places.map(place);
            let drop = |hero, at| HeldStep::Drop { hero, at };
            return Manage::Held {
                from: (h, first),
                steps: vec![drop(hero(self.heroes[1]), second), drop(h, first)],
            };
        }
        match self.kind % 9 {
            0 => Manage::Army(ArmyCommand::Move { from, to }),
            1 => Manage::Army(ArmyCommand::Split {
                from,
                to,
                count: self.count,
            }),
            2 => Manage::Army(ArmyCommand::Dismiss { at: from }),
            3 => Manage::Formation {
                hero: h,
                formation: if self.count.is_multiple_of(2) {
                    Formation::Loose
                } else {
                    Formation::Tight
                },
            },
            4 => Manage::Tactics {
                hero: h,
                on: self.count.is_multiple_of(2),
            },
            5 => Manage::Artifact {
                from: (h, place(self.places[0])),
                to: (hero(self.heroes[1]), place(self.places[1])),
            },
            6 => Manage::Assemble { hero: h, at },
            7 => Manage::Disassemble { hero: h, at },
            _ => Manage::Army(ArmyCommand::Move { from, to: from }),
        }
    }
}

fn arbitrary() -> impl Strategy<Value = Arbitrary> {
    (
        any::<u8>(),
        [
            proptest::option::weighted(0.9, who()),
            proptest::option::weighted(0.9, who()),
        ],
        [0u8..9, 0u8..9],
        prop_oneof![3 => 0u32..50, 1 => any::<u32>()],
        [(any::<bool>(), 0u8..24), (any::<bool>(), 0u8..24)],
    )
        .prop_map(|(kind, heroes, slots, count, places)| Arbitrary {
            kind,
            heroes,
            slots,
            count,
            places,
        })
}

/// A hero of an arbitrary command: the `n`-th of the actor's own (modulo their number; hero 0 if
/// it has none), or the hero with id `n` modulo the heroes and one more.
#[derive(Debug, Clone, Copy)]
pub(super) struct Who {
    own: bool,
    n: u8,
}

impl Who {
    fn hero(self, state: &GameState, actor: PlayerId) -> HeroId {
        let heroes = state.adventure().heroes();
        if self.own {
            let own: Vec<HeroId> = heroes
                .iter()
                .filter(|h| h.owner == actor)
                .map(|h| h.id)
                .collect();
            own.get(usize::from(self.n) % own.len().max(1))
                .copied()
                .unwrap_or(HeroId::new(0))
        } else {
            let all = u16::try_from(heroes.len()).unwrap() + 1;
            HeroId::new(u16::from(self.n) % all)
        }
    }
}

fn who() -> impl Strategy<Value = Who> {
    (any::<bool>(), any::<u8>()).prop_map(|(own, n)| Who { own, n })
}

pub(super) fn step() -> impl Strategy<Value = Step> {
    let edit = prop_oneof![
        Just(Edit::DropLast),
        any::<u8>().prop_map(Edit::Extend),
        any::<u8>().prop_map(Edit::Beyond),
        any::<(u16, u8)>().prop_map(|(n, d)| Edit::Turn(n, d)),
        any::<u8>().prop_map(Edit::OtherHero),
        any::<u8>().prop_map(Edit::OtherPlayer),
    ];
    let free = prop_oneof![
        Just(Free::EndTurn),
        (
            who(),
            vec(any::<u8>(), 0..10),
            proptest::option::of((0usize..10, (0u16..20, 0u16..20, 0u8..3))),
        )
            .prop_map(|(hero, directions, jump)| Free::Move {
                hero,
                directions,
                jump
            }),
        (who(), (0u16..MAX_SIDE.into(), 0u16..MAX_SIDE.into()))
            .prop_map(|(hero, to)| Free::Line { hero, to }),
        (0..ANY_ANSWERS.len()).prop_map(|i| Free::Answer(ANY_ANSWERS[i])),
        arbitrary().prop_map(Free::Manage),
        who().prop_map(Free::Revisit),
    ];
    prop_oneof![
        6 => any::<u16>().prop_map(Step::Legal),
        2 => any::<u16>().prop_map(Step::Visit),
        1 => Just(Step::EndTurn),
        2 => (any::<u16>(), edit).prop_map(|(n, edit)| Step::Edited(n, edit)),
        2 => (proptest::option::weighted(0.33, any::<u8>()), free)
            .prop_map(|(player, command)| Step::Free { player, command }),
        2 => any::<u16>().prop_map(Step::Manage),
    ]
}

/// Steps of random play (E08 T19b2): single steps and runs of [`Step::Fight`], long enough to
/// bring two players' heroes together and play their battle to its end; since E08 T52 runs of
/// management, a [`Step::Meet`] and then [`Step::Manage`]s, which meet a hero's mate and
/// exchange with it, and runs of joins, two [`Step::Join`]s (a visit to a monster and the
/// join's acceptance) and then [`Step::Manage`]s, which manage an army dialog; since E09 T19b
/// runs of builds ([`Step::Build`]).
pub(super) fn steps() -> impl Strategy<Value = Vec<Step>> {
    let run = vec(any::<u16>(), 16..96).prop_map(|ns| ns.into_iter().map(Step::Fight).collect());
    let manage = (any::<u16>(), vec(any::<u16>(), 2..16)).prop_map(|(n, ns)| {
        core::iter::once(Step::Meet(n))
            .chain(ns.into_iter().map(Step::Manage))
            .collect()
    });
    let join = (any::<u16>(), vec(any::<u16>(), 2..16)).prop_map(|(n, ns)| {
        [Step::Join(n), Step::Join(n)]
            .into_iter()
            .chain(ns.into_iter().map(Step::Manage))
            .collect()
    });
    // E08 T86b1: runs of garrisons, three `Step::Garrison`s (a mine's flag or its guards' battle,
    // then an own mine's visit) and then `Step::Garrison`s again, which manage its Leave Guards
    // dialog; single `Step::BuildBoat`s; and runs of 64 ends of turn, so that games reach weeks'
    // and months' starts (16 to 32 days with two to four players), a creature month's monsters
    // among them (increment 9's design note §19).
    let garrison = (any::<u16>(), vec(any::<u16>(), 2..12)).prop_map(|(n, ns)| {
        [Step::Garrison(n), Step::Garrison(n), Step::Garrison(n)]
            .into_iter()
            .chain(ns.into_iter().map(Step::Garrison))
            .collect()
    });
    let boat = any::<u16>().prop_map(|n| vec![Step::BuildBoat(n)]);
    let days = Just(vec![Step::EndTurn; 64]);
    // E08 T96b1: runs of hires, three `Step::Hire`s (a dwelling's or a camp's visit, its question
    // answered, a guards' battle's first command or a dialog's answer) and then `Step::Hire`s
    // again, which play the battle on or answer the hire question and the dialog.
    let hire = (any::<u16>(), vec(any::<u16>(), 2..12)).prop_map(|(n, ns)| {
        [Step::Hire(n), Step::Hire(n), Step::Hire(n)]
            .into_iter()
            .chain(ns.into_iter().map(Step::Hire))
            .collect()
    });
    // E09 T9b1: runs of towns, `Step::Town`s, which walk heroes to the towns' entrances, enter,
    // capture and besiege them, and play the sieges' battles.
    let town = vec(any::<u16>(), 16..64).prop_map(|ns| ns.into_iter().map(Step::Town).collect());
    // E09 T19b: runs of builds, a `Step::Build` and none to three ends of turn, one to eight
    // times, so that the towns' owners build on several days (design §32).
    let build = vec((any::<u16>(), 0usize..=3), 1..=8).prop_map(|runs| {
        runs.into_iter()
            .flat_map(|(n, ends)| {
                core::iter::once(Step::Build(n)).chain(core::iter::repeat_n(Step::EndTurn, ends))
            })
            .collect()
    });
    // E08 T106b1: runs of jumps, `Step::Jump`s, which walk and sail heroes to the teleporters,
    // enter and revisit them, and play the battles at their exits.
    let jump = vec(any::<u16>(), 8..48).prop_map(|ns| ns.into_iter().map(Step::Jump).collect());
    // E08 T116b1: runs of exchanges, `Step::Exchange`s, which walk heroes to and through the
    // garrisons, fight and take them, and manage their exchanges.
    let exchange =
        vec(any::<u16>(), 8..48).prop_map(|ns| ns.into_iter().map(Step::Exchange).collect());
    // E08 T116b2: runs of bonuses, `Step::Bonus`es with ends of turn among them, which walk and
    // sail heroes to the bonus visitables, visit and revisit them on several days.
    let bonus = vec(
        prop_oneof![6 => any::<u16>().prop_map(Step::Bonus), 1 => Just(Step::EndTurn)],
        8..48,
    );
    // E08 T125b2a: runs of banks, `Step::Bank`s with ends of turn among them, which walk and sail
    // heroes to the creature banks, answer their questions, play their battles and revisit them.
    let bank = vec(
        prop_oneof![8 => any::<u16>().prop_map(Step::Bank), 1 => Just(Step::EndTurn)],
        16..96,
    );
    vec(
        prop_oneof![
            12 => step().prop_map(|step| vec![step]),
            1 => run,
            2 => manage,
            1 => join,
            1 => garrison,
            1 => boat,
            1 => days,
            1 => hire,
            1 => town,
            1 => jump,
            1 => build,
            1 => exchange,
            1 => bonus,
            1 => bank,
        ],
        0..40,
    )
    .prop_map(|runs: Vec<Vec<Step>>| runs.into_iter().flatten().collect())
}

/// On the map (E08 T19b2): the acting player's open offer declined, its meeting or army dialog
/// closed (E08 T51b), its open level-up's first offer taken (E08 T30), its choice or University
/// answered with the `n`-th of its answers (E08 T63a); else the `n`-th of its
/// options that end nearest to another player's hero on the hero's level, nearer than the hero
/// stands (an attack, on the other hero's tile, is nearest of all; the heroes seek each other as
/// the fork benchmark's do: random play seldom meets); `EndTurn` when none gets nearer.
/// The acting player's answer to its open decision but a battle, if it has one (E08 T63a): an
/// offer declined, a level-up's first offer taken, a meeting or an army dialog closed, a choice,
/// a University or (E08 T95b) a hire dialog answered with the `n`-th of its legal answers (a hire
/// dialog's: a `Buy` of each creature's most, then `Close`); since E08 T135b2 a market, an Altar
/// or a Hill Fort alike (its listed answers, then `Leave`).
fn settle(state: &GameState, legal: &[GameCommand], n: u16) -> Option<GameCommand> {
    let actor = acting(state);
    if state.decision(actor).is_some() {
        return Some(ANSWERS[1].clone());
    }
    if state.level_up(actor).is_some() {
        return Some(LEVEL_ANSWERS[0].clone());
    }
    // E08 T116b1: an exchange too (GAM-DEC-009).
    if state.meeting(actor).is_some()
        || state.army_dialog(actor).is_some()
        || state.exchange(actor).is_some()
    {
        return Some(CLOSE);
    }
    // E09 T39a: a map Tavern too (GAM-DEC-010: its listed hires, then `Close`); E08 T135b2: a
    // market, an Altar or a Hill Fort (GAM-DEC-011 to -013: its listed answers, then `Leave`).
    (state.choice(actor).is_some()
        || state.university(actor).is_some()
        || state.tavern(actor).is_some()
        || trades::trade_open(state, actor).is_some()
        || hiring(state, actor))
    .then(|| legal[usize::from(n) % legal.len()].clone())
}

/// Whether `player`'s first open decision is a hire dialog (GAM-DEC-008, E08 T95b): an open
/// decision of none of the other kinds (since E08 T116b1 an exchange among them, GAM-DEC-009;
/// since E09 T39a a map Tavern, GAM-DEC-010; since E08 T135b2 a market, an Altar and a Hill Fort,
/// GAM-DEC-011 to -013), as `GameState` shows a hire dialog only through its owner's observation
/// ([`hire_view`]).
fn hiring(state: &GameState, player: PlayerId) -> bool {
    state.has_decision(player)
        && state.battle(player).is_none()
        && state.decision(player).is_none()
        && state.level_up(player).is_none()
        && state.meeting(player).is_none()
        && state.army_dialog(player).is_none()
        && state.exchange(player).is_none()
        && state.tavern(player).is_none()
        && trades::trade_open(state, player).is_none()
        && state.choice(player).is_none()
        && state.university(player).is_none()
}

/// `player`'s open hire dialog as its observation shows it (GAM-DEC-008, E08 T95b): its army, its
/// source by type and anchor, and the source's creatures with their counts and the cost of one;
/// none without one.
fn hire_view(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Option<HireView> {
    if !hiring(state, player) {
        return None;
    }
    match observe(state, rules, Viewer::Player(player)).decision? {
        DecisionView::Hire(view) => Some(view),
        _ => None,
    }
}

fn seek(state: &GameState, legal: &[GameCommand], n: u16) -> GameCommand {
    let actor = acting(state);
    if let Some(answer) = settle(state, legal, n) {
        return answer;
    }
    let heroes = state.adventure().heroes();
    let distance = |pos: TilePos| {
        heroes
            .iter()
            .filter(|h| h.owner != actor && h.pos.level == pos.level)
            .map(|h| h.pos.x.abs_diff(pos.x).max(h.pos.y.abs_diff(pos.y)))
            .min()
    };
    let mut best: Vec<&GameCommand> = Vec::new();
    let mut nearest = u16::MAX;
    for command in legal {
        let Some((hero, path)) = as_move(command) else {
            continue;
        };
        let here = state.adventure().hero(hero).and_then(|h| distance(h.pos));
        let there = path.last().and_then(|&to| distance(to));
        if let (Some(here), Some(there)) = (here, there)
            && there < here
            && there <= nearest
        {
            if there < nearest {
                best.clear();
                nearest = there;
            }
            best.push(command);
        }
    }
    best.get(usize::from(n) % best.len().max(1))
        .map_or(GameCommand::EndTurn, |&command| command.clone())
}

/// The armies the acting player may manage now (E08 T52; ADR-0017 point 6): a meeting's two
/// heroes, an army dialog's hero and group, and each of its other heroes alone (since E24 M6 T9
/// beside those too); none while it may
/// not manage (a battle, an offer or a level-up open, the game waiting for another player; since
/// E08 T64b's plans a choice or a University open, GAM-DEC-005, GAM-DEC-006; since E08 T95b a
/// hire dialog, GAM-DEC-008; since E09 T40b's plans a map Tavern's decision, GAM-DEC-010; since
/// E08 T135b2's a market's, an Altar's and a Hill Fort's, GAM-DEC-011 to -013).
fn managed(state: &GameState) -> Vec<Vec<ArmyRef>> {
    let player = acting(state);
    if actor(state) != Actor::Player(player)
        || state.battle(player).is_some()
        || state.decision(player).is_some()
        || state.choice(player).is_some()
        || state.university(player).is_some()
        || state.tavern(player).is_some()
        || trades::trade_open(state, player).is_some()
        || hiring(state, player)
        || state.waiting_for().is_some()
    {
        return Vec::new();
    }
    let meeting = (state.meeting(player)).map(|heroes| heroes.map(ArmyRef::Hero));
    let dialog = (state.army_dialog(player)).map(|(hero, _)| [ArmyRef::Hero(hero), ArmyRef::Group]);
    // E08 T114a2: an exchange's hero and map garrison (GAM-DEC-009).
    let exchange = (state.exchange(player))
        .map(|exchange| [ArmyRef::Hero(exchange.hero), ArmyRef::MapGarrison]);
    if let Some(together) = meeting.or(dialog).or(exchange) {
        // E24 M6 T9 (GAM-MAN-001): its other heroes one at a time.
        let mut armies = vec![together.to_vec()];
        let others = (state.adventure().heroes().iter())
            .chain(state.adventure().town_heroes().iter().map(|(_, held)| held))
            .filter(|hero| hero.owner == player)
            .map(|hero| ArmyRef::Hero(hero.id))
            .filter(|army| !together.contains(army));
        armies.extend(others.map(|army| vec![army]));
        return armies;
    }
    // E09 T28a (TWN-ROW-001): a visitor of an own town with the town's upper bar (its garrison
    // hero's army, else its garrison), and each own garrison hero (with its town's own visitor).
    let adventure = state.adventure();
    let map = adventure.map();
    let upper = |town: TownId| {
        adventure
            .town_hero(town)
            .map_or(ArmyRef::Garrison(town), |held| ArmyRef::Hero(held.id))
    };
    let own_town = |town: TownId| {
        map.town_object(town)
            .is_some_and(|index| adventure.owner(index) == Some(player))
    };
    let on_map = adventure
        .heroes()
        .iter()
        .filter(|h| h.owner == player)
        .map(|h| {
            let town = map.town_at(h.pos).filter(|&town| own_town(town));
            let mut armies = vec![ArmyRef::Hero(h.id)];
            armies.extend(town.map(upper));
            armies
        });
    let held = adventure
        .town_heroes()
        .iter()
        .filter(|(_, h)| h.owner == player)
        .map(|&(town, ref h)| {
            let visitor = adventure
                .town_visitor(town)
                .filter(|&v| adventure.hero(v).is_some_and(|v| v.owner == player));
            let mut armies = vec![ArmyRef::Hero(h.id)];
            armies.extend(visitor.map(ArmyRef::Hero));
            armies
        });
    on_map.chain(held).collect()
}

/// The stack at `at` (E08 T52): in its hero's army on the map, in the acting player's army
/// dialog's group, in a town's garrison (E09 T8b2b) or in the army of its open exchange's map
/// garrison (E08 T114a2).
fn stack_at(state: &GameState, at: ArmySlot) -> Option<h3_contracts::ArmyStack> {
    let adventure = state.adventure();
    let army = match at.army {
        // E09 T28a: or a garrison hero's.
        ArmyRef::Hero(hero) => adventure
            .hero(hero)
            .or_else(|| adventure.garrisoned(hero).map(|(_, h)| h))
            .map(|h| &h.army[..]),
        ArmyRef::Group => state.army_dialog(acting(state)).map(|(_, group)| group),
        ArmyRef::Garrison(town) => adventure
            .map()
            .town_object(town)
            .and_then(|index| adventure.town_garrison(index)),
        ArmyRef::MapGarrison => state
            .exchange(acting(state))
            .map(|open| adventure.garrison_army(open.garrison as usize)),
    };
    army.and_then(|army| army.iter().find(|s| s.slot == at.slot).copied())
}

/// The splits the acting player may give now (E08 T52; GAM-MAN-002, ADV-ARM-003): of each stack
/// of the armies it manages ([`managed`]) with each other slot of those armies, each pair with
/// its [`split_range`].
fn splits(
    state: &GameState,
    rules: &GameRuleset,
) -> Vec<(ArmySlot, ArmySlot, RangeInclusive<u32>)> {
    let actor = actor(state);
    let mut splits = Vec::new();
    for armies in managed(state) {
        let slots: Vec<ArmySlot> = armies
            .iter()
            .flat_map(|&army| (0..7).map(move |slot| ArmySlot { army, slot }))
            .collect();
        for &from in slots.iter().filter(|&&at| stack_at(state, at).is_some()) {
            for &to in &slots {
                if let Some(range) = split_range(state, rules, actor, (from, to)) {
                    splits.push((from, to, range));
                }
            }
        }
    }
    splits
}

/// The acting player's management commands (E08 T52; GAM-MAN-002): each of its heroes'
/// [`legal_management`] by id but its dismissal ([`dismissal`]'s), then its [`splits`], each to
/// its range's ends and the count between them.
pub(super) fn managing(state: &GameState, rules: &GameRuleset) -> Vec<GameCommand> {
    let actor = actor(state);
    let mut commands: Vec<GameCommand> = state
        .adventure()
        .heroes()
        .iter()
        .flat_map(|h| legal_management(state, rules, actor, h.id))
        .filter(|m| !matches!(m, Manage::Dismiss { .. }))
        .map(GameCommand::Manage)
        .collect();
    for (from, to, range) in splits(state, rules) {
        let (low, high) = (*range.start(), *range.end());
        let mut counts = vec![low, low + (high - low) / 2, high];
        counts.dedup();
        commands.extend(counts.into_iter().map(|count| {
            GameCommand::Manage(Manage::Army(ArmyCommand::Split { from, to, count }))
        }));
    }
    commands
}

/// In one [`Step::Manage`] of sixteen (E09 T38b2; GAM-MAN-003), the `n`-th of the acting
/// player's listed hero dismissals ([`legal_management`]'s last, outside a decision), so that a
/// game loses a hero now and then and keeps its others; none in the other steps or when none is
/// listed (a decision open, every hero a town's visitor, the player's last hero without a town).
fn dismissal(state: &GameState, rules: &GameRuleset, n: u16) -> Option<GameCommand> {
    if n % 16 != 15 {
        return None;
    }
    let actor = actor(state);
    let listed: Vec<GameCommand> = state
        .adventure()
        .heroes()
        .iter()
        .filter_map(|h| legal_management(state, rules, actor, h.id).pop())
        .filter(|m| matches!(m, Manage::Dismiss { .. }))
        .map(GameCommand::Manage)
        .collect();
    let at = usize::from(n / 16) % listed.len().max(1);
    listed.get(at).cloned()
}

/// A management command's kind (E08 T52): a stack's move, split or dismissal, a formation or a
/// flag, an artifact's move, an assembly or a disassembly.
fn kind(command: &GameCommand) -> usize {
    match command {
        GameCommand::Manage(Manage::Army(ArmyCommand::Move { .. })) => 0,
        GameCommand::Manage(Manage::Army(ArmyCommand::Split { .. })) => 1,
        GameCommand::Manage(Manage::Army(ArmyCommand::Dismiss { .. })) => 2,
        GameCommand::Manage(Manage::Formation { .. } | Manage::Tactics { .. }) => 3,
        GameCommand::Manage(Manage::Artifact { .. }) => 4,
        _ => 5,
    }
}

/// In one step of four an artifact's listed move by the hand (E24 M6 T9, HER-ART-009; never
/// listed): dropped there, then what lay there dropped where it was; any other command as it is.
fn by_hand(state: &GameState, command: GameCommand, n: u16) -> GameCommand {
    let GameCommand::Manage(Manage::Artifact { from, to }) = command else {
        return command;
    };
    if n >> 14 != 3 {
        return command;
    }
    let lies = |(hero, at): (HeroId, ArtifactPlace)| match at {
        ArtifactPlace::Worn(Position(at)) => state.hero(hero).unwrap().worn[at].is_some(),
        ArtifactPlace::Backpack(_) => false,
    };
    let drop = |(hero, at)| HeldStep::Drop { hero, at };
    let back = lies(to).then(|| drop(from));
    let steps = core::iter::once(drop(to)).chain(back).collect();
    GameCommand::Manage(Manage::Held { from, steps })
}

/// The `n`-th of `commands` (E08 T52), a kind ([`kind`]) chosen first among those listed, then a
/// command of it, so that a rare kind (an assembly among hundreds of moves) is played as often
/// as the others; none if there are none.
fn pick(commands: &[GameCommand], n: u16) -> Option<GameCommand> {
    let mut kinds: Vec<usize> = commands.iter().map(kind).collect();
    kinds.sort_unstable();
    kinds.dedup();
    let n = usize::from(n);
    let chosen = *kinds.get(n % kinds.len().max(1))?;
    let of: Vec<&GameCommand> = commands.iter().filter(|c| kind(c) == chosen).collect();
    Some(of[(n / kinds.len()) % of.len()].clone())
}

/// On the map (E08 T52): the acting player's open offer to join (for free or for gold) accepted,
/// another offer declined, its level-up's first offer taken; else the `n`-th of its options that
/// end on a wandering monster's tile (a visit: its offer, or its battle), those of a hero whose
/// army is full first; else as [`meet`].
fn join(state: &GameState, rules: &GameRuleset, legal: &[GameCommand], n: u16) -> GameCommand {
    let actor = acting(state);
    match state.decision(actor).map(|offer| &offer.kind) {
        Some(OfferKind::Join | OfferKind::JoinForGold { .. }) => {
            return ANSWERS[0].clone();
        }
        Some(_) => return ANSWERS[1].clone(),
        None => {}
    }
    if battle_of(state, self::actor(state)).is_none() && !state.has_decision(actor) {
        let adventure = state.adventure();
        // E08 T86b1: a monster added in play too.
        let monster = |pos: TilePos| {
            visited_at(state, pos).is_some_and(|i| adventure.object(i).unwrap().monster.is_some())
        };
        let visits: Vec<(HeroId, &GameCommand)> = legal
            .iter()
            .filter_map(|c| {
                let (hero, path) = as_move(c)?;
                path.last()
                    .is_some_and(|&to| monster(to))
                    .then_some((hero, c))
            })
            .collect();
        // A full army's visits first: their joins find no room.
        let slots = usize::from(rules.adventure().params().army_slots());
        let full = |hero: HeroId| adventure.hero(hero).is_some_and(|h| h.army.len() == slots);
        let first: Vec<&GameCommand> = visits
            .iter()
            .filter(|(h, _)| full(*h))
            .map(|&(_, c)| c)
            .collect();
        let all: Vec<&GameCommand> = visits.iter().map(|&(_, c)| c).collect();
        let visits = if first.is_empty() { all } else { first };
        if !visits.is_empty() {
            return visits[usize::from(n) % visits.len()].clone();
        }
    }
    meet(state, rules, legal, n)
}

/// [`Step::Garrison`] (E08 T86b1): with an army dialog open, the `n`-th of [`managing`] (`Close` if
/// none, and in one step of eight); its open offer accepted (a mine's guards fought); on the map
/// the `n`-th of its options that enter a mine of its own, else one that enters an ownable object
/// not its own, else one that enters a weekly object (a second visit in a week finds it empty);
/// else as [`join`].
fn garrison(state: &GameState, rules: &GameRuleset, legal: &[GameCommand], n: u16) -> GameCommand {
    let actor = acting(state);
    if battle_of(state, self::actor(state)).is_none() {
        // One step of eight closes the dialog, so that a mine keeps the group as its guards.
        if state.army_dialog(actor).is_some() {
            let managed = pick(&managing(state, rules), n).filter(|_| n % 8 != 7);
            return managed.unwrap_or(CLOSE);
        }
        if state.decision(actor).is_some() {
            return ANSWERS[0].clone();
        }
    }
    if battle_of(state, self::actor(state)).is_none() && !state.has_decision(actor) {
        let (adventure, part) = (state.adventure(), rules.adventure());
        // 0: an own mine; 1: an ownable object not its own; 2: a weekly object.
        let entered = |aim: u8| -> Vec<&GameCommand> {
            let wanted = |pos: TilePos| {
                visited_at(state, pos).is_some_and(|i| {
                    let ty = adventure.object(i).and_then(|o| o.object_type);
                    let kind = ty.and_then(|ty| part.object_type(ty)).map(|t| &t.kind);
                    let mine = matches!(
                        kind,
                        Some(ObjectKind::Mine { .. } | ObjectKind::AbandonedMine { .. })
                    );
                    let other = matches!(
                        kind,
                        Some(ObjectKind::Lighthouse { .. } | ObjectKind::Shipyard { .. })
                    );
                    let owned = adventure.owner(i) == Some(actor);
                    match aim {
                        0 => mine && owned,
                        1 => (mine || other) && !owned,
                        _ => adventure.weekly(i).is_some(),
                    }
                })
            };
            legal
                .iter()
                .filter(|c| {
                    as_move(c)
                        .and_then(|(_, path)| path.last())
                        .is_some_and(|&to| wanted(to))
                })
                .collect()
        };
        if let Some(visits) = (0..3).map(entered).find(|v| !v.is_empty()) {
            return visits[usize::from(n) % visits.len()].clone();
        }
    }
    join(state, rules, legal, n)
}

/// [`Step::Hire`] (E08 T96b1; increment 10's design note §14): not in a battle, its open offer
/// accepted, declined when `n % 4 == 3` (a guards' question or a hire question, both ways); its
/// hire dialog answered with the `n`-th of its legal answers (each creature's most, `Close`); on the
/// map the `n`-th of its options that enter a dwelling (any owner's: a flag, a guards' question
/// or a hire question) or a Refugee Camp; else as [`garrison`].
fn hire(state: &GameState, rules: &GameRuleset, legal: &[GameCommand], n: u16) -> GameCommand {
    let actor = acting(state);
    if battle_of(state, self::actor(state)).is_none() {
        if state.decision(actor).is_some() {
            return ANSWERS[usize::from(n % 4 == 3)].clone();
        }
        if hiring(state, actor) {
            return legal[usize::from(n) % legal.len()].clone();
        }
        if !state.has_decision(actor) {
            let (adventure, part) = (state.adventure(), rules.adventure());
            let wanted = |pos: TilePos| {
                visited_at(state, pos).is_some_and(|i| {
                    let ty = adventure.object(i).and_then(|o| o.object_type);
                    matches!(
                        ty.and_then(|ty| part.object_type(ty)).map(|t| &t.kind),
                        Some(ObjectKind::Dwelling { .. } | ObjectKind::RefugeeCamp { .. })
                    )
                })
            };
            let visits: Vec<&GameCommand> = legal
                .iter()
                .filter(|c| {
                    as_move(c)
                        .and_then(|(_, path)| path.last())
                        .is_some_and(|&to| wanted(to))
                })
                .collect();
            if !visits.is_empty() {
                return visits[usize::from(n) % visits.len()].clone();
            }
        }
    }
    garrison(state, rules, legal, n)
}

/// [`Step::Town`] (E09 T9b1; the town epic's design note §18): in a battle as [`fight`] (a
/// siege's too, either side's); an open decision settled as [`seek`] settles it; (E09 T29b) a
/// listed hero move between an own town's bars in five steps of eight (`Enter` in three, `Leave`
/// and `Swap` in one each), (E09 T38a2) a listed hire in one of eight, (E09 T49a2) a listed
/// opening in another, (E09 T49b) a listed spell book's purchase in the last (E09 T58a2: a listed
/// market window in one of its two, before the book); on the map the
/// `n`-th of its options that end on a town's entrance (its own entered, TWN-VIS-001; another
/// player's or a neutral one captured or besieged, TWN-CAP-001, TWN-SIE-001; another team's
/// visitor besieged with the garrison merged, TWN-SIE-002), in three steps of four of a town not
/// its own if it has such options; else the `n`-th of those that end nearer to the entrance of a
/// town not its own on the hero's level than the hero stands; else `EndTurn`, so that the turns
/// pass until a hero gets there. On a map without towns, as [`hire`].
fn visit_town(
    state: &GameState,
    rules: &GameRuleset,
    legal: &[GameCommand],
    n: u16,
) -> GameCommand {
    let (adventure, player) = (state.adventure(), acting(state));
    let map = adventure.map();
    if map.towns().is_empty() {
        return hire(state, rules, legal, n);
    }
    if battle_of(state, actor(state)).is_some() {
        return fight(state, rules, legal, n);
    }
    if let Some(answer) = settle(state, legal, n) {
        return answer;
    }
    // E09 T29b: a listed hero move at an own town (TWN-ROW-002 to -004), `Enter` in three steps
    // of eight, `Leave` and `Swap` in one each, so that garrison heroes defend sieges alone and
    // beside a visitor (TWN-SIE-001, -002 amended).
    let wanted = match n % 8 {
        0 | 2 | 4 => Some(TownHeroChange::Enter),
        1 => Some(TownHeroChange::Leave),
        3 => Some(TownHeroChange::Swap),
        _ => None,
    };
    // E09 T38a2: a listed hire (TWN-TAV-003) in one step of eight, so that hired heroes walk,
    // fight and enter garrisons in the plans' games.
    let hire = legal
        .iter()
        .find(|c| matches!(c, GameCommand::Town(TownCommand::Hire { .. })));
    if let Some(hire) = hire.filter(|_| n % 8 == 5) {
        return hire.clone();
    }
    // E09 T49a2: a listed opening (TWN-GLD-006) in one step of eight, so that the Mana Vortex and
    // the guild's spells reach the heroes a step or a build left out.
    let open = legal
        .iter()
        .find(|c| matches!(c, GameCommand::Town(TownCommand::Open { .. })));
    if let Some(open) = open.filter(|_| n % 8 == 6) {
        return open.clone();
    }
    // E09 T58a2: a listed market window (TWN-MKT-002) in one step of sixteen (half the book's),
    // so that the towns' trades meet the oracles; its answers settled as a map market's.
    let market = legal
        .iter()
        .find(|c| matches!(c, GameCommand::Town(TownCommand::Market { .. })));
    if let Some(market) = market.filter(|_| n % 16 == 15) {
        return market.clone();
    }
    // E09 T49b: a listed spell book's purchase (TWN-GLD-007) in one step of eight, so that heroes
    // without a book learn the guild's spells.
    let book = legal
        .iter()
        .find(|c| matches!(c, GameCommand::Town(TownCommand::BuySpellBook { .. })));
    if let Some(book) = book.filter(|_| n % 8 == 7) {
        return book.clone();
    }
    // E09 T59a: a listed war machine's purchase (TWN-SMT-001) in one step of sixteen and a listed
    // boat (TWN-SHY-001) in another, each in a Swap's or a Leave's place, so that heroes carry the
    // machines into battles and boats lie on the towns' spots.
    // E09 T59b1: a listed University (TWN-UNI-001) in a third, its answers settled as a map
    // University's. E09 T59b2: a listed transformation (TWN-TRF-001) in a fourth. E09 T70: a
    // listed upgrade (TWN-UPG-001) in a fifth.
    let service = legal.iter().find(|c| match c {
        GameCommand::Town(TownCommand::BuyWarMachine { .. }) => n % 16 == 11,
        GameCommand::Town(TownCommand::BuildBoat { .. }) => n % 16 == 9,
        GameCommand::Town(TownCommand::University { .. }) => n % 16 == 1,
        GameCommand::Town(TownCommand::Transform { .. }) => n % 16 == 3,
        // E09 T70: a listed upgrade (TWN-UPG-001) in an `Enter`'s place of sixteen.
        GameCommand::Town(TownCommand::Upgrade { .. }) => n % 16 == 12,
        _ => false,
    });
    if let Some(service) = service {
        return service.clone();
    }
    let row = legal.iter().find(|c| {
        matches!(c, GameCommand::Town(TownCommand::Heroes { change, .. }) if Some(*change) == wanted)
    });
    if let Some(row) = row {
        return row.clone();
    }
    let towns: Vec<(TilePos, bool)> = map
        .towns()
        .iter()
        .filter_map(|&i| {
            let entrance = map.objects()[i].entrance(map)?;
            Some((entrance, adventure.owner(i) == Some(player)))
        })
        .collect();
    let moves: Vec<(&GameCommand, HeroId, &[TilePos])> = legal
        .iter()
        .filter_map(|c| as_move(c).map(|(hero, path)| (c, hero, path)))
        .collect();
    let entering = |own: bool| -> Vec<&GameCommand> {
        moves
            .iter()
            .filter(|(_, _, path)| {
                path.last()
                    .is_some_and(|to| towns.iter().any(|&(e, o)| e == *to && (own || !o)))
            })
            .map(|&(c, _, _)| c)
            .collect()
    };
    let mut visits = entering(n % 4 == 3);
    if visits.is_empty() {
        visits = entering(true);
    }
    if !visits.is_empty() {
        return visits[usize::from(n) % visits.len()].clone();
    }
    let distance = |pos: TilePos| {
        towns
            .iter()
            .filter(|&&(e, own)| !own && e.level == pos.level)
            .map(|(e, _)| e.x.abs_diff(pos.x).max(e.y.abs_diff(pos.y)))
            .min()
    };
    let mut best: Vec<&GameCommand> = Vec::new();
    let mut nearest = u16::MAX;
    for &(command, hero, path) in &moves {
        let here = adventure.hero(hero).and_then(|h| distance(h.pos));
        let there = path.last().and_then(|&to| distance(to));
        if let (Some(here), Some(there)) = (here, there)
            && there < here
            && there <= nearest
        {
            if there < nearest {
                best.clear();
                nearest = there;
            }
            best.push(command);
        }
    }
    best.get(usize::from(n) % best.len().max(1))
        .map_or(GameCommand::EndTurn, |&command| command.clone())
}

/// [`Step::Jump`] (E08 T106b1; increment 11's design note §14): in a battle as [`fight`] (a battle
/// at an exit's too, either side's); an open decision settled as [`seek`] settles it; on the map
/// its `n`-th listed `Revisit` in one step of two if it lists one (a hero on a teleporter jumps
/// again, at 0 points too); else the `n`-th of its options that end on a teleporter's visitable
/// tile (a monolith, a gate, a Whirlpool's tile; a walk's or a boat's), in one step of two among
/// those whose [`candidates`] hold another hero if any do; with Whirlpools, in one step of two a
/// walker's that boards an empty boat; else the `n`-th of those
/// that end nearer to a teleporter's tile on the hero's level than the hero stands, but its own;
/// else `EndTurn`. On a map without teleporters, as [`hire`].
fn teleport(state: &GameState, rules: &GameRuleset, legal: &[GameCommand], n: u16) -> GameCommand {
    let adventure = state.adventure();
    let channels = adventure.map().channels();
    // The teleporters on the map, the one-way entrances (in no list) among them.
    let map = adventure.map();
    let teleporters: Vec<&h3_adventure::MapObject> = (map.objects().iter().enumerate())
        .filter(|&(i, o)| {
            let kind = o
                .object_type
                .and_then(|ty| rules.adventure().object_type(ty));
            !adventure.is_removed(i)
                && kind.is_some_and(|ty| {
                    matches!(
                        ty.kind,
                        ObjectKind::Monolith { .. }
                            | ObjectKind::SubterraneanGate
                            | ObjectKind::Whirlpool { .. }
                    )
                })
        })
        .map(|(_, o)| o)
        .collect();
    if teleporters.is_empty() {
        return hire(state, rules, legal, n);
    }
    if battle_of(state, actor(state)).is_some() {
        return fight(state, rules, legal, n);
    }
    if let Some(answer) = settle(state, legal, n) {
        return answer;
    }
    let revisits: Vec<&GameCommand> = legal
        .iter()
        .filter(|c| matches!(c, GameCommand::Adventure(AdventureCommand::Revisit { .. })))
        .collect();
    if n.is_multiple_of(2) && !revisits.is_empty() {
        return revisits[usize::from(n / 2) % revisits.len()].clone();
    }
    // Their visitable tiles, in the walk's order.
    let mut tiles: Vec<TilePos> = Vec::new();
    for z in 0..map.levels() {
        for y in 0..map.height() {
            for x in 0..map.width() {
                let pos = TilePos::new(x, y, z);
                if teleporters.iter().any(|o| o.covers(pos).1) {
                    tiles.push(pos);
                }
            }
        }
    }
    let moves: Vec<(&GameCommand, HeroId, &[TilePos])> = legal
        .iter()
        .filter_map(|c| as_move(c).map(|(hero, path)| (c, hero, path)))
        .collect();
    let entering: Vec<&GameCommand> = moves
        .iter()
        .filter(|(_, _, path)| path.last().is_some_and(|to| tiles.contains(to)))
        .map(|&(c, _, _)| c)
        .collect();
    // In one step of two, one whose exits hold another hero (another player's on a monolith's or a
    // Whirlpool's candidate, any on a gate's pair), so that battles at an exit are fought and gates'
    // meetings held (a hero stays on an exit it arrived at or that led nowhere).
    let player = acting(state);
    let fights: Vec<&GameCommand> = (entering.iter().copied())
        .filter(|c| {
            let Some((hero, &[.., to])) = as_move(c) else {
                return false;
            };
            let Some((object, kind)) = teleporter_at(state, rules, to) else {
                return false;
            };
            let exits = candidates(state, (player, hero), (to, object, &kind));
            let heroes = adventure.heroes().iter();
            exits
                .iter()
                .any(|&t| heroes.clone().any(|h| h.pos == t && h.id != hero))
        })
        .collect();
    if n % 4 < 2 && !fights.is_empty() {
        return fights[usize::from(n) % fights.len()].clone();
    }
    if !entering.is_empty() {
        return entering[usize::from(n) % entering.len()].clone();
    }
    // With Whirlpools, in one step of two a walker boards an empty boat, so that heroes sail to
    // them.
    let whirlpools = !channels.whirlpools().is_empty();
    let boarding: Vec<&GameCommand> = (moves.iter())
        .filter(|(_, hero, path)| {
            let walker = adventure.hero(*hero).is_some_and(|h| h.boat.is_none());
            walker && path.last().is_some_and(|&to| adventure.is_empty_boat(to))
        })
        .map(|&(c, _, _)| c)
        .collect();
    if whirlpools && n % 4 >= 2 && !boarding.is_empty() {
        return boarding[usize::from(n) % boarding.len()].clone();
    }
    let distance = |from: TilePos, pos: TilePos| {
        tiles
            .iter()
            .filter(|&&t| t != from && t.level == pos.level)
            .map(|t| t.x.abs_diff(pos.x).max(t.y.abs_diff(pos.y)))
            .min()
    };
    let mut best: Vec<&GameCommand> = Vec::new();
    let mut nearest = u16::MAX;
    for &(command, hero, path) in &moves {
        let Some(at) = adventure.hero(hero).map(|h| h.pos) else {
            continue;
        };
        let here = distance(at, at);
        let there = path.last().and_then(|&to| distance(at, to));
        if let (Some(here), Some(there)) = (here, there)
            && there < here
            && there <= nearest
        {
            if there < nearest {
                best.clear();
                nearest = there;
            }
            best.push(command);
        }
    }
    best.get(usize::from(n) % best.len().max(1))
        .map_or(GameCommand::EndTurn, |&command| command.clone())
}

/// The map garrisons of `state` (E08 T116b1), by object index (the static map's: a garrison is
/// never added in play).
fn garrisons_of(state: &GameState, rules: &GameRuleset) -> Vec<usize> {
    let adventure = state.adventure();
    (0..adventure.map().objects().len())
        .filter(|&i| {
            let ty = adventure.object(i).and_then(|o| o.object_type);
            let kind = ty.and_then(|ty| rules.adventure().object_type(ty));
            kind.is_some_and(|t| matches!(t.kind, ObjectKind::Garrison { .. }))
        })
        .collect()
}

/// The map garrison whose entrance is `pos` on `state`, by object index (E08 T116b1).
fn garrison_entered(state: &GameState, rules: &GameRuleset, pos: TilePos) -> Option<usize> {
    state
        .adventure()
        .garrison_at(rules.adventure(), pos)
        .map(|(i, _)| i)
}

/// [`Step::Exchange`] (E08 T116b1; increment 12's design note §16): in a battle as [`fight`];
/// with an exchange open, `Close` in one step of eight, an arbitrary army command
/// ([`arbitrary_exchange`]) in three of eight, else the `n`-th of [`managing`] (its hero's and
/// garrison's army commands; `Close` if none); another decision settled ([`settle`]); on the map,
/// in one step of four the `n`-th listed `Revisit` of a hero on a garrison's entrance, in another
/// one of four the `n`-th of its options that cross its own garrison's entrance on their way,
/// else the `n`-th of its options that end on a garrison's entrance (in one step of two its own:
/// an exchange; else any: a battle, a capture or an exchange), else one that ends nearer to an
/// entrance than its hero stands (crossing its own garrisons on the way), else `EndTurn`; as
/// [`teleport`] on a map without garrisons.
fn exchange_with(
    state: &GameState,
    rules: &GameRuleset,
    legal: &[GameCommand],
    n: u16,
) -> GameCommand {
    let garrisons = garrisons_of(state, rules);
    if garrisons.is_empty() {
        return teleport(state, rules, legal, n);
    }
    if battle_of(state, actor(state)).is_some() {
        return fight(state, rules, legal, n);
    }
    let player = acting(state);
    if let Some(open) = state.exchange(player) {
        return match n % 8 {
            7 => CLOSE,
            4..=6 => arbitrary_exchange(state, open, n),
            _ => pick(&managing(state, rules), n).unwrap_or(CLOSE),
        };
    }
    if let Some(answer) = settle(state, legal, n) {
        return answer;
    }
    let adventure = state.adventure();
    let on_garrison = |hero: HeroId| {
        adventure
            .hero(hero)
            .is_some_and(|h| garrison_entered(state, rules, h.pos).is_some())
    };
    let revisits: Vec<&GameCommand> = legal
        .iter()
        .filter(|c| {
            matches!(c, GameCommand::Adventure(AdventureCommand::Revisit { hero }) if on_garrison(*hero))
        })
        .collect();
    if n % 4 == 3 && !revisits.is_empty() {
        return revisits[usize::from(n / 4) % revisits.len()].clone();
    }
    let moves: Vec<(&GameCommand, HeroId, &[TilePos])> = legal
        .iter()
        .filter_map(|c| as_move(c).map(|(hero, path)| (c, hero, path)))
        .collect();
    let entering = |own: bool| -> Vec<&GameCommand> {
        (moves.iter())
            .filter(|(_, _, path)| {
                path.last()
                    .and_then(|&to| garrison_entered(state, rules, to))
                    .is_some_and(|i| !own || adventure.owner(i) == Some(player))
            })
            .map(|&(c, _, _)| c)
            .collect()
    };
    // In one step of four an option that crosses an own garrison's entrance on its way (passed
    // without a visit, ADV-GAR-004).
    let crossing: Vec<&GameCommand> = (moves.iter())
        .filter(|(_, _, path)| {
            path.split_last().is_some_and(|(_, way)| {
                way.iter().any(|&tile| {
                    garrison_entered(state, rules, tile)
                        .is_some_and(|i| adventure.owner(i) == Some(player))
                })
            })
        })
        .map(|&(c, _, _)| c)
        .collect();
    if n % 4 == 1 && !crossing.is_empty() {
        return crossing[usize::from(n / 4) % crossing.len()].clone();
    }
    let (own, any) = (entering(true), entering(false));
    if n.is_multiple_of(2) && !own.is_empty() {
        return own[usize::from(n / 2) % own.len()].clone();
    }
    if !any.is_empty() {
        return any[usize::from(n / 2) % any.len()].clone();
    }
    // The entrances' tiles, and the options that end nearer to one than their hero stands.
    let tiles: Vec<TilePos> = garrisons
        .iter()
        .filter_map(|&i| {
            // A horizontal garrison's entrance is one left of its anchor, a vertical one's one
            // above it.
            let o = adventure.object(i)?;
            let at = |dx: u16, dy: u16| {
                Some(TilePos::new(
                    o.anchor.x.checked_sub(dx)?,
                    o.anchor.y.checked_sub(dy)?,
                    o.anchor.level,
                ))
            };
            [at(1, 0), at(0, 1)]
                .into_iter()
                .flatten()
                .find(|&pos| garrison_entered(state, rules, pos) == Some(i))
        })
        .collect();
    let distance = |pos: TilePos| {
        (tiles.iter())
            .filter(|t| t.level == pos.level)
            .map(|t| t.x.abs_diff(pos.x).max(t.y.abs_diff(pos.y)))
            .min()
    };
    let mut best: Vec<&GameCommand> = Vec::new();
    let mut nearest = u16::MAX;
    for &(command, hero, path) in &moves {
        let Some(at) = adventure.hero(hero).map(|h| h.pos) else {
            continue;
        };
        let (here, there) = (distance(at), path.last().and_then(|&to| distance(to)));
        if let (Some(here), Some(there)) = (here, there)
            && there < here
            && there <= nearest
        {
            if there < nearest {
                best.clear();
                nearest = there;
            }
            best.push(command);
        }
    }
    best.get(usize::from(n) % best.len().max(1))
        .map_or(GameCommand::EndTurn, |&command| command.clone())
}

/// The pack keys of the bonus visitables' types, in [`BONUS_OBJECTS`]' order (E08 T116b2).
const BONUS_KEYS: [&str; 15] = [
    "base:swan_pond",
    "base:faerie_ring",
    "base:fountain_of_fortune",
    "base:fountain_of_youth",
    "base:idol_of_fortune",
    "base:magic_spring",
    "base:magic_well",
    "base:oasis",
    "base:rally_flag",
    "base:stables",
    "base:temple",
    "base:watering_hole",
    "base:buoy",
    "base:mermaids",
    "base:sirens",
];

/// The place in [`BONUS_OBJECTS`] of the bonus visitable of type `object_type` (E08 T116b2), by
/// its key ([`BONUS_KEYS`]).
fn bonus_kind(rules: &GameRuleset, object_type: Option<ObjectTypeId>) -> Option<usize> {
    let part = rules.adventure();
    let object_type = object_type?;
    BONUS_KEYS
        .iter()
        .position(|key| part.object_type_by_key(key) == Some(object_type))
}

/// Whether `kind` is a bonus visitable's (E08 T116b2; ADV-BON-001): the six kinds of the fifteen.
fn is_bonus(kind: &ObjectKind) -> bool {
    matches!(
        kind,
        ObjectKind::Bonus { .. }
            | ObjectKind::FountainOfFortune { .. }
            | ObjectKind::MagicWell
            | ObjectKind::MagicSpring
            | ObjectKind::Stables { .. }
            | ObjectKind::Sirens { .. }
    )
}

/// The bonus visitables of `state` (E08 T116b2), by object index (the static map's: none is added
/// in play).
fn bonuses_of(state: &GameState, rules: &GameRuleset) -> Vec<usize> {
    let adventure = state.adventure();
    (0..adventure.map().objects().len())
        .filter(|&i| {
            let ty = adventure.object(i).and_then(|o| o.object_type);
            let kind = ty.and_then(|ty| rules.adventure().object_type(ty));
            kind.is_some_and(|t| is_bonus(&t.kind))
        })
        .collect()
}

/// The bonus visitable visited from `pos` on `state`, by object index (E08 T116b2; the last
/// object visited from the tile, as the engine's), with its kind.
fn bonus_at<'r>(
    state: &GameState,
    rules: &'r GameRuleset,
    pos: TilePos,
) -> Option<(usize, &'r ObjectKind)> {
    let index = visited_at(state, pos)?;
    let ty = state.adventure().object(index)?.object_type?;
    let kind = &rules.adventure().object_type(ty)?.kind;
    is_bonus(kind).then_some((index, kind))
}

/// [`Step::Bonus`] (E08 T116b2; increment 12's design note §16): in a battle as [`fight`];
/// another decision settled ([`settle`]); on the map, in one step of four the `n`-th listed
/// `Revisit` of a hero standing on a bonus visitable, else the `n`-th of its options that end on
/// a bonus visitable's visitable tile (an entered one's: the hero stands on it; one of the sea's:
/// its boat's hero visits it from beside), else with the sea's on the map in one step of two a
/// walker's option onto an empty boat (so that heroes sail to them), else one that ends nearer to
/// a visitable tile than its hero stands, else `EndTurn`; as [`exchange_with`] on a map without
/// bonus visitables.
fn seek_bonus(
    state: &GameState,
    rules: &GameRuleset,
    legal: &[GameCommand],
    n: u16,
) -> GameCommand {
    let bonuses = bonuses_of(state, rules);
    if bonuses.is_empty() {
        return exchange_with(state, rules, legal, n);
    }
    if battle_of(state, actor(state)).is_some() {
        return fight(state, rules, legal, n);
    }
    if let Some(answer) = settle(state, legal, n) {
        return answer;
    }
    let adventure = state.adventure();
    let map = adventure.map();
    // Their visitable tiles, in the walk's order, and whether one of the sea's stands on the map.
    let mut tiles: Vec<TilePos> = Vec::new();
    for z in 0..map.levels() {
        for y in 0..map.height() {
            for x in 0..map.width() {
                let pos = TilePos::new(x, y, z);
                if bonus_at(state, rules, pos).is_some() {
                    tiles.push(pos);
                }
            }
        }
    }
    let sea = bonuses.iter().any(|&i| {
        let ty = adventure.object(i).and_then(|o| o.object_type);
        bonus_kind(rules, ty).is_some_and(|k| k >= BONUSES_ON_LAND)
    });
    let on_bonus = |hero: HeroId| adventure.hero(hero).is_some_and(|h| tiles.contains(&h.pos));
    let revisits: Vec<&GameCommand> = legal
        .iter()
        .filter(|c| {
            matches!(c, GameCommand::Adventure(AdventureCommand::Revisit { hero }) if on_bonus(*hero))
        })
        .collect();
    if n % 4 == 3 && !revisits.is_empty() {
        return revisits[usize::from(n / 4) % revisits.len()].clone();
    }
    let moves: Vec<(&GameCommand, HeroId, &[TilePos])> = legal
        .iter()
        .filter_map(|c| as_move(c).map(|(hero, path)| (c, hero, path)))
        .collect();
    let entering: Vec<&GameCommand> = (moves.iter())
        .filter(|(_, _, path)| path.last().is_some_and(|to| tiles.contains(to)))
        .map(|&(c, _, _)| c)
        .collect();
    if !entering.is_empty() {
        return entering[usize::from(n / 4) % entering.len()].clone();
    }
    let boarding: Vec<&GameCommand> = (moves.iter())
        .filter(|(_, hero, path)| {
            let walker = adventure.hero(*hero).is_some_and(|h| h.boat.is_none());
            walker && path.last().is_some_and(|&to| adventure.is_empty_boat(to))
        })
        .map(|&(c, _, _)| c)
        .collect();
    if sea && n % 2 == 1 && !boarding.is_empty() {
        return boarding[usize::from(n / 2) % boarding.len()].clone();
    }
    let distance = |pos: TilePos| {
        (tiles.iter())
            .filter(|t| t.level == pos.level && **t != pos)
            .map(|t| t.x.abs_diff(pos.x).max(t.y.abs_diff(pos.y)))
            .min()
    };
    let mut best: Vec<&GameCommand> = Vec::new();
    let mut nearest = u16::MAX;
    for &(command, hero, path) in &moves {
        let Some(at) = adventure.hero(hero).map(|h| h.pos) else {
            continue;
        };
        let (here, there) = (distance(at), path.last().and_then(|&to| distance(to)));
        if let (Some(here), Some(there)) = (here, there)
            && there < here
            && there <= nearest
        {
            if there < nearest {
                best.clear();
                nearest = there;
            }
            best.push(command);
        }
    }
    best.get(usize::from(n) % best.len().max(1))
        .map_or(GameCommand::EndTurn, |&command| command.clone())
}

/// The creature banks of `state` (E08 T125b2a), by object index (the static map's: none is added
/// in play).
fn banks_of(state: &GameState, rules: &GameRuleset) -> Vec<usize> {
    let adventure = state.adventure();
    (0..adventure.map().objects().len())
        .filter(|&i| bank_kind(state, rules, i).is_some())
        .collect()
}

/// The kind of the creature bank at object index `index` of `state` (E08 T125b2a), if it is one.
fn bank_kind<'r>(state: &GameState, rules: &'r GameRuleset, index: usize) -> Option<&'r Bank> {
    let ty = state.adventure().object(index)?.object_type?;
    match &rules.adventure().object_type(ty)?.kind {
        ObjectKind::Bank(bank) => Some(bank),
        _ => None,
    }
}

/// The creature bank visited from `pos` on `state`, by object index (E08 T125b2a; the last object
/// visited from the tile, as the engine's), with its kind.
fn bank_at<'r>(
    state: &GameState,
    rules: &'r GameRuleset,
    pos: TilePos,
) -> Option<(usize, &'r Bank)> {
    let index = visited_at(state, pos)?;
    bank_kind(state, rules, index).map(|bank| (index, bank))
}

/// [`Step::Bank`] (E08 T125b2a; increment 13's design note §17): in a battle as [`fight`]; a
/// creature bank's open question accepted, declined when `n % 4 == 3`; another decision settled
/// ([`settle`]); on the map, in one step of four the `n`-th listed `Revisit` of a hero standing on
/// a bank's entrance, else the `n`-th of its options that end on a bank's visitable tile (an
/// entered one's: the hero stands on it; the Shipwreck's: its hero visits it from the boat or the
/// coast beside it), else with the sea's on the map in one step of two a walker's option onto an
/// empty boat (so that heroes sail to them), else one that ends nearer to a visitable tile than
/// its hero stands, else `EndTurn`, the visitable tiles in three steps of four those of the banks
/// not looted (while there are any); as [`seek_bonus`] on a map without banks.
fn seek_bank(state: &GameState, rules: &GameRuleset, legal: &[GameCommand], n: u16) -> GameCommand {
    let banks = banks_of(state, rules);
    if banks.is_empty() {
        return seek_bonus(state, rules, legal, n);
    }
    let actor = acting(state);
    if battle_of(state, self::actor(state)).is_some() {
        return fight(state, rules, legal, n);
    }
    let asked = state.decision(actor).is_some_and(|offer| {
        let index = object_index(state, offer.object_type, offer.anchor);
        index.is_some_and(|i| bank_kind(state, rules, i).is_some())
    });
    if asked {
        return ANSWERS[usize::from(n % 4 == 3)].clone();
    }
    if let Some(answer) = settle(state, legal, n) {
        return answer;
    }
    let adventure = state.adventure();
    let map = adventure.map();
    // Their visitable tiles, in the walk's order, and whether one of the sea's stands on the map.
    let mut tiles: Vec<TilePos> = Vec::new();
    for z in 0..map.levels() {
        for y in 0..map.height() {
            for x in 0..map.width() {
                let pos = TilePos::new(x, y, z);
                if bank_at(state, rules, pos).is_some() {
                    tiles.push(pos);
                }
            }
        }
    }
    let sea = banks
        .iter()
        .any(|&i| bank_kind(state, rules, i).is_some_and(|bank| bank.deck));
    let on_bank = |hero: HeroId| adventure.hero(hero).is_some_and(|h| tiles.contains(&h.pos));
    // A looted bank asks again and again (a search's from the coast costs no points): in three
    // steps of four the visits and the approaches seek the others, while there are any.
    let unlooted: Vec<TilePos> = (tiles.iter().copied())
        .filter(|&pos| bank_at(state, rules, pos).is_some_and(|(i, _)| !adventure.is_emptied(i)))
        .collect();
    let revisits: Vec<&GameCommand> = legal
        .iter()
        .filter(|c| {
            matches!(c, GameCommand::Adventure(AdventureCommand::Revisit { hero }) if on_bank(*hero))
        })
        .collect();
    if n % 4 == 3 && !revisits.is_empty() {
        return revisits[usize::from(n / 4) % revisits.len()].clone();
    }
    let tiles = if n % 4 == 3 || unlooted.is_empty() {
        tiles
    } else {
        unlooted
    };
    let moves: Vec<(&GameCommand, HeroId, &[TilePos])> = legal
        .iter()
        .filter_map(|c| as_move(c).map(|(hero, path)| (c, hero, path)))
        .collect();
    let entering: Vec<&GameCommand> = (moves.iter())
        .filter(|(_, _, path)| path.last().is_some_and(|to| tiles.contains(to)))
        .map(|&(c, _, _)| c)
        .collect();
    if !entering.is_empty() {
        return entering[usize::from(n / 4) % entering.len()].clone();
    }
    let boarding: Vec<&GameCommand> = (moves.iter())
        .filter(|(_, hero, path)| {
            let walker = adventure.hero(*hero).is_some_and(|h| h.boat.is_none());
            walker && path.last().is_some_and(|&to| adventure.is_empty_boat(to))
        })
        .map(|&(c, _, _)| c)
        .collect();
    if sea && n % 2 == 1 && !boarding.is_empty() {
        return boarding[usize::from(n / 2) % boarding.len()].clone();
    }
    let distance = |pos: TilePos| {
        (tiles.iter())
            .filter(|t| t.level == pos.level && **t != pos)
            .map(|t| t.x.abs_diff(pos.x).max(t.y.abs_diff(pos.y)))
            .min()
    };
    let mut best: Vec<&GameCommand> = Vec::new();
    let mut nearest = u16::MAX;
    for &(command, hero, path) in &moves {
        let Some(at) = adventure.hero(hero).map(|h| h.pos) else {
            continue;
        };
        let (here, there) = (distance(at), path.last().and_then(|&to| distance(to)));
        if let (Some(here), Some(there)) = (here, there)
            && there < here
            && there <= nearest
        {
            if there < nearest {
                best.clear();
                nearest = there;
            }
            best.push(command);
        }
    }
    best.get(usize::from(n) % best.len().max(1))
        .map_or(GameCommand::EndTurn, |&command| command.clone())
}

/// An arbitrary army command of the open exchange `open` (E08 T116b1; GAM-MAN-001 amended, the one
/// owner rule): drawn from `n`, a move, a split or a dismissal (`n % 3`), from the exchange's hero to
/// its garrison, back, within the garrison or within the hero (`n / 3 % 4`), from and to slots up
/// to one past an army's (`n / 12 % 8`, `n / 96 % 8`; in one case of two of a stack into the
/// garrison, its first occupied slot: a merge or a swap, which a non-removable one refuses), a
/// split's count below 64 (`n / 768 % 64`);
/// in one case of eight (`n / 768 % 8 == 7`) the group named for the garrison, which the game
/// refuses (the garrison has no other name: E12 T44).
fn arbitrary_exchange(state: &GameState, open: &h3_adventure::Exchange, n: u16) -> GameCommand {
    let garrison = if (n / 768) % 8 == 7 {
        ArmyRef::Group
    } else {
        ArmyRef::MapGarrison
    };
    let hero = ArmyRef::Hero(open.hero);
    let (a, b) = match (n / 3) % 4 {
        0 => (hero, garrison),
        1 => (garrison, hero),
        2 => (garrison, garrison),
        _ => (hero, hero),
    };
    let slot = |k: u16| u8::try_from(k % 8).unwrap();
    let from = ArmySlot {
        army: a,
        slot: slot(n / 12),
    };
    let occupied = (a, b) == (hero, garrison) && (n / 96).is_multiple_of(2);
    let held = state.adventure().garrison_army(open.garrison as usize);
    let first = held.first();
    let to = ArmySlot {
        army: b,
        slot: first
            .filter(|_| occupied)
            .map_or(slot(n / 96), |stack| stack.slot),
    };
    let command = match n % 3 {
        0 => ArmyCommand::Move { from, to },
        1 => ArmyCommand::Split {
            from,
            to,
            count: u32::from((n / 768) % 64),
        },
        _ => ArmyCommand::Dismiss { at: from },
    };
    GameCommand::Manage(Manage::Army(command))
}

/// On the map (E08 T52): the acting player's open offer declined, its level-up's first offer
/// taken, its meeting or army dialog managed (the `n`-th of [`managing`], `Close` if none), its
/// choice or University answered as [`settle`] does (E08 T63a);
/// else the `n`-th of its options that end nearest to another of its own heroes on the hero's
/// level, nearer than the hero stands (a step onto the other's tile meets it, nearest of all);
/// `EndTurn` when none gets nearer. In a battle, as `Legal(n)`.
fn meet(state: &GameState, rules: &GameRuleset, legal: &[GameCommand], n: u16) -> GameCommand {
    let actor = acting(state);
    if battle_of(state, self::actor(state)).is_some() {
        return legal[usize::from(n) % legal.len()].clone();
    }
    // E08 T116b1: an exchange too.
    if state.meeting(actor).is_some()
        || state.army_dialog(actor).is_some()
        || state.exchange(actor).is_some()
    {
        return pick(&managing(state, rules), n).unwrap_or(CLOSE);
    }
    if let Some(answer) = settle(state, legal, n) {
        return answer;
    }
    let heroes = state.adventure().heroes();
    let distance = |mover: HeroId, pos: TilePos| {
        heroes
            .iter()
            .filter(|h| h.owner == actor && h.id != mover && h.pos.level == pos.level)
            .map(|h| h.pos.x.abs_diff(pos.x).max(h.pos.y.abs_diff(pos.y)))
            .min()
    };
    let mut best: Vec<&GameCommand> = Vec::new();
    let mut nearest = u16::MAX;
    for command in legal {
        let Some((hero, path)) = as_move(command) else {
            continue;
        };
        let here = state
            .adventure()
            .hero(hero)
            .and_then(|h| distance(hero, h.pos));
        let there = path.last().and_then(|&to| distance(hero, to));
        if let (Some(here), Some(there)) = (here, there)
            && there < here
            && there <= nearest
        {
            if there < nearest {
                best.clear();
                nearest = there;
            }
            best.push(command);
        }
    }
    best.get(usize::from(n) % best.len().max(1))
        .map_or(GameCommand::EndTurn, |&command| command.clone())
}

/// In a battle (E08 T19b2): the actor's `n`-th fighting command: in three steps of four its
/// hero's cast while it may cast (the spell, its target and a second target by `n`: the game's
/// legal commands list no casts, a separate action head, ADR-0014 point 9; Eagle Eye picks only
/// what the other side's hero casts, BAT-MAG-069), else a strike (an attack or a shot) if its
/// active stack has one, else a command that stays in the battle; in one step of 128 it leaves
/// the battle (a retreat or a surrender, if its side may), so most battles end by a victory. The
/// system actor (E08 T20b3b1) fights a monster's side alike: it has no hero to cast or leave.
fn fight(state: &GameState, rules: &GameRuleset, legal: &[GameCommand], n: u16) -> GameCommand {
    let (battle, side) = battle_of(state, actor(state)).unwrap();
    let (field, ruleset) = (battle.state(), rules.battle());
    let n = usize::from(n);
    let spells = castable_spells(field, ruleset, side);
    let count = spells.iter().count();
    if n % 4 != 3 && count > 0 {
        let spell = spells.iter().nth((n / 4) % count).unwrap();
        let mut targets = CastTargets::new();
        cast_targets(field, ruleset, side, spell, &mut targets);
        let target = targets
            .get((n / 16) % targets.len().max(1))
            .copied()
            .unwrap_or_default();
        second_targets(field, ruleset, side, (spell, target), &mut targets);
        let second = targets
            .get((n / 256) % targets.len().max(1))
            .copied()
            .unwrap_or_default();
        return GameCommand::Battle(Command::Cast {
            spell,
            target,
            second,
        });
    }
    let (staying, leaving): (Vec<&GameCommand>, Vec<&GameCommand>) = legal
        .iter()
        .partition(|c| matches!(c, GameCommand::Battle(c) if !c.leaves_battle()));
    if n % 128 == 127 && !leaving.is_empty() {
        return leaving[(n / 128) % leaving.len()].clone();
    }
    let strikes: Vec<&GameCommand> = staying
        .iter()
        .copied()
        .filter(|c| {
            matches!(
                c,
                GameCommand::Battle(Command::Attack { .. } | Command::Shoot { .. })
            )
        })
        .collect();
    let pick = if strikes.is_empty() { staying } else { strikes };
    pick.get(n % pick.len().max(1))
        .map_or_else(|| legal[n % legal.len()].clone(), |&c| c.clone())
}

fn move_hero(hero: HeroId, path: Vec<TilePos>) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero { hero, path })
}

/// Whether `command` moves a hero over a tile its owner has not explored by the original
/// computer's rule (ADV-MOV-015, E12 T38): the seat no human's and the flag on. Such a move is
/// checked against what lies there and is in no query (design note `E12-design.md` §55, §69).
pub(super) fn into_the_fog(state: &GameState, rules: &GameRuleset, command: &GameCommand) -> bool {
    let adventure = state.adventure();
    let hidden = |owner: PlayerId, pos: TilePos| {
        adventure.map().tile(pos).is_some() && !adventure.is_explored(owner, pos)
    };
    let on = rules.core().quirks();
    on.is_enabled(COMPUTER_MOVES_INTO_THE_FOG)
        && as_move(command).is_some_and(|(hero, path)| {
            let owner = adventure.hero(hero).map(|h| h.owner);
            owner.is_some_and(|owner| {
                state.human(owner) == Some(false) && path.iter().any(|&pos| hidden(owner, pos))
            })
        })
}

/// The hero and path of a move.
fn as_move(command: &GameCommand) -> Option<(HeroId, &[TilePos])> {
    match command {
        GameCommand::Adventure(AdventureCommand::MoveHero { hero, path }) => Some((*hero, path)),
        // F5: a walk (never the plans') takes its first step alone; E12 T39: a flight with its
        // stop is a walk (never the plans' either).
        GameCommand::Adventure(
            AdventureCommand::BuildBoat { .. }
            | AdventureCommand::Revisit { .. }
            | AdventureCommand::Dig { .. }
            | AdventureCommand::Walk { .. }
            | AdventureCommand::FlyTo { .. },
        )
        | GameCommand::EndTurn
        | GameCommand::Answer(_)
        | GameCommand::Battle(_)
        | GameCommand::Manage(_)
        | GameCommand::Town(_)
        | GameCommand::Cast { .. }
        | GameCommand::System(_)
        | GameCommand::QuickCombat { .. } => None,
    }
}

/// Whether another player's hero than `player`'s stands on `pos` in `state`: a step toward it is
/// a visit, a battle (E08 T19a).
fn foe_at(state: &GameState, player: PlayerId, pos: TilePos) -> bool {
    let heroes = state.adventure().heroes();
    heroes.iter().any(|h| h.pos == pos && h.owner != player)
}

/// The heroes of the battles that ended in `events`, with their results.
fn ended(events: &[GameEvent]) -> Vec<([Option<HeroId>; 2], BattleResult)> {
    events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::BattleEnded { heroes, result, .. } => Some((heroes, result)),
            _ => None,
        })
        .collect()
}

/// The battles `events` tell decided at their start (E31's quick battle, GAM-BAT-018: `faithful`
/// with no human side), each by its place among them, its tile and its result: a hidden battle's
/// start with its end right after it, none of its own events between. What its end does, and what
/// waited for it (the winner's visit, jump, capture or question), follows in the same command,
/// where a fought battle's comes in its last.
fn decided_battles(events: &[GameEvent]) -> Vec<(usize, TilePos, BattleResult)> {
    (events.windows(2).enumerate())
        .filter_map(|(at, pair)| match *pair {
            [
                GameEvent::BattleStarted {
                    heroes,
                    tile,
                    hidden: true,
                    ..
                },
                GameEvent::BattleEnded {
                    heroes: ended,
                    result,
                    ..
                },
            ] if heroes == ended => Some((at, tile, result)),
            _ => None,
        })
        .collect()
}

/// Adds to `counts` the battles `events` decided at their start ([`decided_battles`]) on a tile `on`
/// takes: those the attacker won, and the others.
fn count_decided(counts: &mut [usize; 2], events: &[GameEvent], on: impl Fn(TilePos) -> bool) {
    for (_, _, result) in decided_battles(events)
        .into_iter()
        .filter(|&(_, tile, _)| on(tile))
    {
        counts[usize::from(result.winner() != Some(BattleSide::Attacker))] += 1;
    }
}

/// A command's battle apart from what came before it: each player's treasury as the battle began,
/// and the events from there. The last command of a fought battle begins with it; that of a decided
/// one ([`decided_battles`]) may first walk its hero, or let a monster go or join, paid and with its
/// treasure, whose tile's visit waited for that (decision 279).
fn from_battle<'e>(
    before: &GameState,
    events: &'e [GameEvent],
) -> (Vec<Vec<u32>>, &'e [GameEvent]) {
    let at = decided_battles(events).first().map_or(0, |d| d.0);
    let mut treasuries: Vec<Vec<u32>> = (0..before.players())
        .map(|p| PlayerId::new(u8::try_from(p).unwrap()))
        .map(|player| before.treasury(player).unwrap().to_vec())
        .collect();
    for event in &events[..at] {
        match *event {
            GameEvent::ResourceGained {
                player,
                resource,
                amount,
            } => treasuries[player.index()][usize::from(resource.raw())] += amount,
            GameEvent::ResourcePaid {
                player,
                resource,
                amount,
            }
            | GameEvent::ResourceLost {
                player,
                resource,
                amount,
            } => treasuries[player.index()][usize::from(resource.raw())] -= amount,
            _ => {}
        }
    }
    (treasuries, &events[at..])
}

/// Where a move that `apply` accepted on `before` left its hero, from `start`, and whether it
/// visited an object or (E08 T19a) another player's hero from the tile before its last: the hero
/// steps onto every tile of the path but a neighbour visit's, the last (ADV-OBJ-003), which is a
/// visitable tile or the other hero's; the move emitted a step event per tile it stepped onto,
/// then at most one adventure event of the visit (and the removals of a battle that ended at its
/// start). Since E08 T64b an event stops the move on its tile (ADV-MOV-011), fired or held for
/// the guard of its tile: the rest of the path is dropped. Since E08 T142b so does the
/// compromise's flight (`ADV-QUIRK-15` off; increment 15's design note §11.1) on the last stop
/// node before a step its revealed tile forbids: then a tile of the rest of the path was hidden
/// from the mover's owner. A battle decided in the command ([`decided_battles`]) ends the move's own
/// events: what its end does comes after it. Since E24 M8 (ADV-MOV-006, MCL-Q189 (a)) a last step
/// the points left did not pay is not made either: nothing told but the steps before it and the
/// points gone (a visit that tells nothing taken for one where something may be visited).
fn landing(
    before: &GameState,
    start: TilePos,
    path: &[TilePos],
    events: &[GameEvent],
) -> Result<(TilePos, bool), TestCaseError> {
    // (E10 T4) The command's check may then defeat a player, whoever moved (GAM-END-001, -003;
    // a player seven days without a town, `DaysOut`): its `PlayerDefeated` and what follows (its
    // objects freed, its heroes removed) are not the move's (E12 T34b met it on a new course).
    let own = decided_battles(events)
        .first()
        .map_or(events.len(), |d| d.0);
    let kinds: Vec<AdventureEventKind> = events[..own]
        .iter()
        .take_while(|e| !matches!(e, GameEvent::PlayerDefeated { .. }))
        .filter_map(|e| match e {
            // The movement changes come last (SRV-Q26 (b)), then since E08 T115a the bonuses':
            // `view.rs`' `check_told` reads them; since E24 M5 T11b a sighting comes with its
            // step or jump, before it, since E24 M8 T10 a turn before a visit from beside; since
            // E24 L5 what the visit taught (ADV-VIS-006) and marked (ADV-TCH-001) after it, a
            // flagged object's facts just after its flag (ADV-OWN-003).
            GameEvent::Adventure(AdventureEvent { kind, .. })
                if !matches!(
                    kind,
                    AdventureEventKind::HeroRemoved { .. }
                        | AdventureEventKind::HeroSighted { .. }
                        | AdventureEventKind::HeroTurned { .. }
                        | AdventureEventKind::ObjectKnown { .. }
                        | AdventureEventKind::HeroMarked { .. }
                        | AdventureEventKind::ObjectOwned { .. }
                        | AdventureEventKind::MovementChanged { .. }
                        | AdventureEventKind::DaySpellsChanged { .. }
                        | AdventureEventKind::BonusChanged { .. }
                        | AdventureEventKind::OnceMarkChanged { .. }
                        | AdventureEventKind::TimedMarkChanged { .. }
                ) =>
            {
                Some(*kind)
            }
            _ => None,
        })
        .collect();
    let steps = kinds
        .iter()
        .take_while(|k| matches!(k, AdventureEventKind::HeroStepped { .. }))
        .count();
    // (E08 T75b) A sea pickup leaves at its visit (ADV-PIK-014 to -017): its removal follows.
    let leaves = steps + 2 == kinds.len()
        && matches!(kinds.last(), Some(AdventureEventKind::ObjectRemoved { .. }));
    // (E08 T86b1) A flag reveals around its object (ADV-OWN-001): its `TilesRevealed` follows,
    // then a Shipyard's refusal (ADV-SHY-002) or a mine's guards changed by the visit; a weekly
    // object's mark comes before its emptiness (ADV-VIS-006).
    let visit = &kinds[steps..];
    let flagged = matches!(
        visit,
        [
            AdventureEventKind::ObjectFlagged { .. },
            AdventureEventKind::TilesRevealed { .. },
            rest @ ..
        ] if rest.len() <= 1 && rest.iter().all(|k| matches!(
            k,
            AdventureEventKind::ShipyardBlocked { .. } | AdventureEventKind::GuardsChanged { .. }
        ))
    );
    let marked = matches!(
        visit,
        [
            AdventureEventKind::ObjectMarked { .. },
            AdventureEventKind::ObjectEmpty { .. }
        ]
    );
    // (E09 T9b1) An undefended town's capture reveals around it too (TWN-CAP-001): its
    // `TilesRevealed` follows. (A defeat it brings is not read, above.)
    let captured = matches!(
        visit,
        [
            AdventureEventKind::TownCaptured { .. },
            AdventureEventKind::TilesRevealed { .. }
        ]
    );
    // (E08 T106b1) A Whirlpool's loss comes before its jump (ADV-TEL-006): the jump's event
    // follows ([`check_jumps`]; the jump's exit, [`jumped_to`]).
    let whirled = matches!(
        visit,
        [
            AdventureEventKind::WhirlpoolLoss { .. },
            AdventureEventKind::HeroTeleported { .. }
        ]
    );
    // (E08 T116b2) A bonus visitable's visit tells its kind mark (`KindKnown`), nothing gained,
    // the Sirens' losses or the Stables' upgrades by slot (ADV-BON-002 to -009; the movement and
    // the marks among the last, filtered above).
    let bonused = visit.iter().all(|k| {
        matches!(
            k,
            AdventureEventKind::KindKnown { .. }
                | AdventureEventKind::NothingGained { .. }
                | AdventureEventKind::SirensLoss { .. }
                | AdventureEventKind::CreaturesUpgraded { .. }
        )
    });
    // (E08 T125b2a) A creature bank's attack kind marks its visitor's team at once and tells it
    // the hint (ADV-BNK-003, ADV-BNK-006: `ObjectMarked`, then `GuardsChanged`), or that it is
    // looted (`marked`).
    let banked = matches!(
        visit,
        [
            AdventureEventKind::ObjectMarked { .. },
            AdventureEventKind::GuardsChanged { .. }
        ]
    );
    prop_assert!(
        kinds.len() <= steps + 1
            || leaves
            || flagged
            || marked
            || captured
            || whirled
            || bonused
            || banked,
        "{:?}",
        kinds
    );
    // A live event on the last tile stepped onto stopped the move: fired, or held on a tile a
    // monster guards, whose visit comes first (E08 T63b, GAM-DEC-007; the plans' events fire for
    // every colour, computers too).
    let adventure = before.adventure();
    let event = |at: TilePos| {
        let events = adventure.map().events_at(at);
        events.iter().any(|&i| !adventure.is_removed(i))
    };
    let fired = matches!(
        kinds.get(steps),
        Some(AdventureEventKind::EventFired { .. })
    );
    let on_event = steps > 0 && event(path[steps - 1]);
    prop_assert!(!fired || on_event, "{:?}", kinds);
    let owner = adventure
        .heroes()
        .iter()
        .find(|h| h.pos == start)
        .map(|h| h.owner);
    let cut = !on_event
        && path.get(steps..).is_some_and(|rest| {
            rest.iter()
                .any(|&pos| owner.is_some_and(|o| !adventure.is_explored(o, pos)))
        });
    let stopped = (on_event || cut) && steps < path.len();
    let unpaid = steps + 1 == path.len() && !stopped && kinds.len() == steps && {
        let mover = adventure.heroes().iter().find(|h| h.pos == start);
        mover.is_some_and(|m| spent(events, m.id)) && !visitable(before, start, path)
    };
    let stays = steps + 1 == path.len() && !stopped && !unpaid;
    prop_assert!(
        steps == path.len() || stays || stopped || unpaid,
        "{} steps of {:?}",
        steps,
        path
    );
    if stays {
        prop_assert!(visitable(before, start, path), "{:?} {:?}", path, events);
    }
    let walked = &path[..steps];
    Ok((walked.last().copied().unwrap_or(start), stays))
}

/// Whether the hero that stood on `start` may visit something from beside on `path`'s last tile: an
/// object's visitable tile, or another hero, visited from the tile before: a battle or, an own one,
/// a meeting (GAM-MET-001, E08 T50).
fn visitable(before: &GameState, start: TilePos, path: &[TilePos]) -> bool {
    let Some(&to) = path.last() else {
        return false;
    };
    let adventure = before.adventure();
    let heroes = adventure.heroes();
    let mover = heroes.iter().find(|h| h.pos == start);
    (adventure.map().tile(to)).is_some_and(|tile| tile.visitable)
        || added_at(before, to)
        || mover.is_some_and(|m| heroes.iter().any(|h| h.pos == to && h.id != m.id))
}

/// Whether `events` tell `hero` left with no points.
fn spent(events: &[GameEvent], hero: HeroId) -> bool {
    events.iter().any(|e| {
        matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::MovementChanged { hero: h, movement: 0, .. },
            ..
        }) if *h == hero)
    })
}

/// Whether `events` tell that `hero` lost a battle its move started within the move's command and
/// left the map (its `HeroRemoved` after the battle's end): the defender's first shots or blows
/// kill the mover's army before any order of its owner (E09 T27's CI on #911, a defender's war
/// machines without the hero's Artillery; the server lane's CI on #922, a monster's stack acting
/// first, the adventure lane's inbox).
fn lost_on_the_way(events: &[GameEvent], hero: HeroId) -> bool {
    let ended = events
        .iter()
        .position(|e| matches!(e, GameEvent::BattleEnded { .. }));
    let removed = events.iter().position(|e| {
        matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::HeroRemoved { hero: h, .. },
            ..
        }) if *h == hero)
    });
    ended.zip(removed).is_some_and(|(e, r)| e < r)
}

/// Where `hero` arrived by a jump `events` tell (E08 T106b1; ADV-TEL-007): the exit of its
/// `HeroTeleported`, if it jumped (its walk ended on the entrance, [`landing`]).
fn jumped_to(events: &[GameEvent], hero: HeroId) -> Option<TilePos> {
    events.iter().find_map(|e| match *e {
        GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::HeroTeleported { hero: h, to, .. },
            ..
        }) if h == hero => to,
        _ => None,
    })
}

/// Whether `events` tell a boarding or a landing (ADV-SEA-002, -003), which convert the hero's
/// points and its day's maximum.
fn converted(events: &[GameEvent]) -> bool {
    events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::Boarded { .. } | AdventureEventKind::Landed { .. },
                ..
            })
        )
    })
}

/// The tile of the event that `events` tell fired, if one did (E08 T64b; ADV-OBJ-007).
fn fired_at(events: &[GameEvent]) -> Option<TilePos> {
    events.iter().find_map(|e| match *e {
        GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::EventFired { tile, .. },
            ..
        }) => Some(tile),
        _ => None,
    })
}

/// The live object tile bits of `pos` in `state`: whether an object not removed blocks it, and
/// whether one is visited on it (`MapObject::covers`).
fn live_bits(state: &GameState, pos: TilePos) -> (bool, bool) {
    let adventure = state.adventure();
    let objects = adventure.map().objects().iter().enumerate();
    objects
        .filter(|&(i, _)| !adventure.is_removed(i))
        .map(|(_, o)| o.covers(pos))
        .fold((false, false), |(b, v), (ob, ov)| (b || ob, v || ov))
}

/// Whether `pos` is water in `state`'s map.
fn is_water(state: &GameState, rules: &GameRuleset, pos: TilePos) -> bool {
    let tile = state.adventure().map().tile(pos);
    let passage = tile.and_then(|t| rules.adventure().passage(t.terrain));
    matches!(passage, Some(Passage::Water(_)))
}

/// Whether a move that ended on `pos` from `before` ended where a hero may stop (E08 T42;
/// ADV-MOV-007, ADV-MOV-009, ADV-MOV-010): land, and no object blocks it but one visited on it (an
/// entered object, a border gate its key's holder crosses).
fn stops_on(before: &GameState, rules: &GameRuleset, pos: TilePos) -> bool {
    let tile = before.adventure().map().tile(pos);
    let land = tile.and_then(|t| rules.adventure().passage(t.terrain));
    let (blocked, visited) = live_bits(before, pos);
    matches!(land, Some(Passage::Land(_))) && (!blocked || visited)
}

/// A move's rules at sea (E08 T75b; increment 8's design note §7, §8, §15): a hero not in a boat
/// steps onto no water tile an object still on the map is visited on, nor visits one from the shore
/// (ADV-PIK-018, D-46: only a boat visits the sea's objects, and no flight passes one), but where a
/// hero in a boat stands, who is met there (ADV-SEA-005); a boarding or a landing converts the
/// hero's points (ADV-SEA-002, -003; D-41): to at most the new maximum with free boarding
/// (HER-ADV-009, the Admiral's Hat), to 0 without. (E08 T125b2a) A coast kind's water entrance (the
/// Shipwreck's: ADV-MOV-009, increment 13's design note §9) is the exception: a walker's or a
/// water walker's visit from the coast, a flight's pass, as an empty boat's tile.
fn check_sea_move(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    hero: HeroId,
    path: &[TilePos],
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let afloat = before
        .adventure()
        .hero(hero)
        .is_some_and(|h| h.boat.is_some());
    let heroes = before.adventure().heroes();
    // E08 T142b: under the compromise (`ADV-QUIRK-15` off) a flight's path crosses the tiles its
    // player had not explored whatever lies there, and its walk stops before a step the revealed
    // tile forbids: a hidden tile past the steps it made is not the walk's.
    let walked = events
        .iter()
        .filter(|e| {
            matches!(e, GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroStepped { hero: h, .. },
                ..
            }) if *h == hero)
        })
        .count();
    let owner = before.adventure().hero(hero).map(|h| h.owner);
    let unwalked = |i: usize, tile: TilePos| {
        i >= walked && owner.is_some_and(|o| !before.adventure().is_explored(o, tile))
    };
    for (_, &tile) in (path.iter().enumerate()).filter(|&(i, &tile)| !afloat && !unwalked(i, tile))
    {
        // A hero in a boat on the tile is met there, whatever lies under it (ADV-SEA-005: from
        // the shore too; D-46 leaves such a tile open), and an empty boat on it is boarded
        // (ADV-SEA-002; D-46 leaves a boat's tile open too): a key holder's boat may lie on its
        // border gate's water tile, which the gate lets it end on (ADV-VIS-005), and a walker
        // boards it there from the shore (E08 decision 216).
        let met = heroes.iter().any(|h| h.pos == tile && h.id != hero)
            || before.adventure().is_empty_boat(tile);
        let coast = bank_at(before, rules, tile).is_some_and(|(_, bank)| bank.coast);
        let entrance = is_water(before, rules, tile) && live_bits(before, tile).1 && !met && !coast;
        let adventure = before.adventure();
        let objects: Vec<_> = (adventure.map().objects().iter().enumerate())
            .filter(|&(i, o)| !adventure.is_removed(i) && o.covers(tile).1)
            .map(|(_, o)| {
                o.object_type
                    .and_then(|ty| rules.adventure().object_type(ty))
                    .map(|ty| ty.key.to_string())
            })
            .collect();
        let movement = h3_heroes::movement(before.hero(hero).unwrap(), rules.core());
        prop_assert!(
            !entrance,
            "{:?} onto {:?} by {:?}: {:?} {:?}",
            hero,
            tile,
            path,
            objects,
            movement
        );
    }
    let converted = events.iter().any(|e| {
        matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::Boarded { hero: h, .. }
                | AdventureEventKind::Landed { hero: h, .. },
            ..
        }) if *h == hero)
    });
    if let Some(on) = after.adventure().hero(hero).filter(|_| converted) {
        let details = after.hero(hero).unwrap();
        if h3_heroes::free_boarding(details, rules.core()) {
            prop_assert!(on.movement <= on.max_movement, "{:?}", on);
        } else {
            prop_assert_eq!(on.movement, 0, "{:?}", on);
        }
    }
    Ok(())
}

/// The player who acts: the one whose turn is running (sequential play: one at a time), or, while
/// its battle's other side is to act, that side's owner (E08 T19a); while the other side is a
/// monster's, still the player whose battle it is ([`actor`] is then the system); while the game
/// waits for a level-up, its owner (E08 T30).
pub(super) fn acting(state: &GameState) -> PlayerId {
    let player = state.turn_group()[0];
    state.waiting_for().unwrap_or_else(|| {
        state
            .battle(player)
            .and_then(OpenBattle::owner_to_act)
            .unwrap_or(player)
    })
}

/// Who acts (E08 T20b3b1): the system actor while a battle's side to act is a monster's (no
/// player owns it: `GameState::unowned_battle`), else the acting player ([`acting`]).
pub(super) fn actor(state: &GameState) -> Actor {
    if state.waiting_for().is_none() && state.unowned_battle().is_some() {
        Actor::System
    } else {
        Actor::Player(acting(state))
    }
}

/// The player a command of `actor` is played for: the player itself, or for the system actor the
/// player whose battle it plays ([`acting`]).
pub(super) fn player_of(state: &GameState, actor: Actor) -> PlayerId {
    match actor {
        Actor::Player(player) => player,
        Actor::System => acting(state),
    }
}

/// The battle `actor` plays and its side there: a player's open battle and the side it owns, or
/// the system actor's (the first whose side to act no player owns) and that side.
fn battle_of(state: &GameState, actor: Actor) -> Option<(&OpenBattle, BattleSide)> {
    match actor {
        Actor::Player(player) => {
            let battle = state.battle(player)?;
            Some((battle, battle.side_of(player)?))
        }
        Actor::System => {
            let battle = state.unowned_battle()?;
            Some((battle, battle.state().side_to_act()?))
        }
    }
}

/// The commands the driver picks from: the actor's legal commands, then each of its legal moves
/// with the query's path, by hero and row by row (none for the system actor). The game does not
/// list moves one by one (a hero with many points reaches thousands of tiles); the small maps
/// here allow it.
pub(super) fn options(state: &GameState, rules: &GameRuleset) -> Vec<GameCommand> {
    let actor = actor(state);
    let mut options = legal_commands(state, rules, actor);
    for hero in state.adventure().heroes() {
        if let Some(moves) = legal_moves(state, rules, actor, hero.id) {
            for (to, _) in moves.tiles() {
                options.push(move_hero(hero.id, moves.path(to).unwrap()));
            }
        }
    }
    options
}

/// Whether `command` is a hero's dig (TWN-DIG-001, E09 T82a).
fn is_dig(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Adventure(AdventureCommand::Dig { .. })
    )
}

/// The `n`-th of the `legal` commands that `kind` picks (modulo their number), or the `n`-th
/// command if it picks none ([`Step::BuildBoat`], [`Step::Build`]).
fn nth_listed(legal: &[GameCommand], n: u16, kind: impl Fn(&GameCommand) -> bool) -> GameCommand {
    let picked: Vec<&GameCommand> = legal.iter().filter(|&c| kind(c)).collect();
    let command = match picked.len() {
        0 => &legal[usize::from(n) % legal.len()],
        len => picked[usize::from(n) % len],
    };
    command.clone()
}

/// A step's actor and command, given the actor's [`options`]: the acting player's, or (E08
/// T20b3b1) the system actor's in a monster's battle, whose steps but a fight's and a free
/// command's of a player are refused or its legal commands.
pub(super) fn resolve(
    state: &GameState,
    rules: &GameRuleset,
    legal: &[GameCommand],
    step: &Step,
) -> (Actor, GameCommand) {
    let who = actor(state);
    // E10 T4: once the game is over nothing is legal (GAM-END-007): the step's command is an
    // `EndTurn`, which the game refuses, changing nothing.
    if state.is_over() {
        return (who, GameCommand::EndTurn);
    }
    // E09 T82a: the steps pick among the options but the listed digs, as before the dig (so the
    // plans' coverage holds); `Step::Legal` plays one in sixteen.
    let digs: Vec<GameCommand> = legal.iter().filter(|c| is_dig(c)).cloned().collect();
    let picks: Vec<GameCommand> = legal.iter().filter(|c| !is_dig(c)).cloned().collect();
    let legal = &picks[..];
    let actor = acting(state);
    let players = u8::try_from(state.players()).unwrap();
    let heroes = u16::try_from(state.adventure().heroes().len()).unwrap();
    let visits = |command: &&GameCommand| {
        as_move(command).is_some_and(|(_, path)| {
            path.iter().any(|&to| {
                state
                    .adventure()
                    .map()
                    .tile(to)
                    .is_some_and(|tile| tile.visitable)
                    || foe_at(state, actor, to)
            })
        })
    };
    match step {
        // E09 T82a: in one step of sixteen the `n / 16`-th listed dig, if the actor lists one.
        Step::Legal(n) if n % 16 == 15 => {
            let command = digs
                .get(usize::from(n / 16) % digs.len().max(1))
                .cloned()
                .unwrap_or_else(|| legal[usize::from(*n) % legal.len()].clone());
            (who, command)
        }
        Step::Legal(n) => (who, legal[usize::from(*n) % legal.len()].clone()),
        Step::Visit(n) => {
            let visits: Vec<&GameCommand> = legal.iter().filter(visits).collect();
            let command = match visits.len() {
                0 => &legal[usize::from(*n) % legal.len()],
                len => visits[usize::from(*n) % len],
            };
            (who, command.clone())
        }
        Step::EndTurn => (who, GameCommand::EndTurn),
        Step::Fight(n) if battle_of(state, who).is_some() => (who, fight(state, rules, legal, *n)),
        Step::Fight(n) => (who, seek(state, legal, *n)),
        Step::Manage(n) => (
            who,
            dismissal(state, rules, *n)
                .or_else(|| pick(&managing(state, rules), *n).map(|c| by_hand(state, c, *n)))
                .unwrap_or_else(|| legal[usize::from(*n) % legal.len()].clone()),
        ),
        Step::Meet(n) => (who, meet(state, rules, legal, *n)),
        Step::Join(n) => (who, join(state, rules, legal, *n)),
        Step::Garrison(n) => (who, garrison(state, rules, legal, *n)),
        Step::Hire(n) => (who, hire(state, rules, legal, *n)),
        Step::Town(n) => (who, visit_town(state, rules, legal, *n)),
        Step::Jump(n) => (who, teleport(state, rules, legal, *n)),
        Step::Exchange(n) => (who, exchange_with(state, rules, legal, *n)),
        Step::Bonus(n) => (who, seek_bonus(state, rules, legal, *n)),
        Step::Bank(n) => (who, seek_bank(state, rules, legal, *n)),
        Step::Trade(n) => (who, trades::seek_trade(state, rules, legal, *n)),
        Step::Cast(n) => (who, casts::seek_cast(state, rules, legal, *n)),
        Step::BuildBoat(n) => {
            let boat = |c: &GameCommand| {
                matches!(
                    c,
                    GameCommand::Adventure(AdventureCommand::BuildBoat { .. })
                )
            };
            (who, nth_listed(legal, *n, boat))
        }
        Step::Build(n) => {
            let build = |c: &GameCommand| matches!(c, GameCommand::Town(TownCommand::Build { .. }));
            (who, nth_listed(legal, *n, build))
        }
        Step::Edited(n, edit) => {
            let moves: Vec<(HeroId, &[TilePos])> = legal.iter().filter_map(as_move).collect();
            let Some(&(mut hero, path)) = moves.get(usize::from(*n) % moves.len().max(1)) else {
                return (who, move_hero(HeroId::new(0), Vec::new()));
            };
            let origin = state.adventure().hero(hero).unwrap().pos;
            let mut path = path.to_vec();
            let mut who = who;
            match edit {
                Edit::DropLast => {
                    path.pop();
                }
                Edit::Extend(direction) => path.push(toward(*path.last().unwrap(), *direction)),
                Edit::Beyond(direction) => {
                    let last = *path.last().unwrap();
                    let adventure = state.adventure();
                    let hidden = (0..8)
                        .map(|i| toward(last, direction.wrapping_add(i)))
                        .find(|&pos| {
                            adventure.map().tile(pos).is_some()
                                && !adventure.is_explored(actor, pos)
                        });
                    path.push(hidden.unwrap_or_else(|| toward(last, *direction)));
                }
                Edit::Turn(n, direction) => {
                    let i = usize::from(*n) % path.len();
                    path[i] = toward(if i == 0 { origin } else { path[i - 1] }, *direction);
                }
                Edit::OtherHero(id) => hero = HeroId::new(u16::from(*id) % (heroes + 1)),
                Edit::OtherPlayer(id) => who = Actor::Player(PlayerId::new(id % (players + 1))),
            }
            (who, move_hero(hero, path))
        }
        Step::Free { player, command } => {
            let who = player.map_or(who, |player| {
                Actor::Player(PlayerId::new(player % (players + 1)))
            });
            let actor = player_of(state, who);
            match command {
                Free::EndTurn => (who, GameCommand::EndTurn),
                Free::Answer(answer) => (who, GameCommand::Answer(*answer)),
                Free::Manage(arbitrary) => {
                    (who, GameCommand::Manage(arbitrary.command(state, actor)))
                }
                Free::Revisit(hero) => {
                    let hero = hero.hero(state, actor);
                    (
                        who,
                        GameCommand::Adventure(AdventureCommand::Revisit { hero }),
                    )
                }
                Free::Move {
                    hero,
                    directions,
                    jump,
                } => {
                    let hero = hero.hero(state, actor);
                    let mut at = state
                        .adventure()
                        .hero(hero)
                        .map_or(TilePos::new(0, 0, 0), |h| h.pos);
                    let mut path = Vec::new();
                    for (i, &direction) in directions.iter().enumerate() {
                        at = match jump {
                            Some((j, (x, y, z))) if *j == i => TilePos::new(*x, *y, *z),
                            _ => toward(at, direction),
                        };
                        path.push(at);
                    }
                    (who, move_hero(hero, path))
                }
                Free::Line { hero, to } => {
                    let hero = hero.hero(state, actor);
                    let mut at = state
                        .adventure()
                        .hero(hero)
                        .map_or(TilePos::new(0, 0, 0), |h| h.pos);
                    let mut path = Vec::new();
                    // A step's offset on one axis: -1, 0 or 1.
                    let offset = |from: u16, to: u16| -i16::from(from.cmp(&to) as i8);
                    while (at.x, at.y) != *to {
                        at = TilePos::new(
                            at.x.wrapping_add_signed(offset(at.x, to.0)),
                            at.y.wrapping_add_signed(offset(at.y, to.1)),
                            at.level,
                        );
                        path.push(at);
                    }
                    (who, move_hero(hero, path))
                }
            }
        }
    }
}

/// Plays `step` on `state`: resolved, then applied; the events go to `sink`.
pub(super) fn advance<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    step: &Step,
    sink: &mut S,
) -> Result<(), GameCommandError> {
    let options = options(state, rules);
    let (actor, command) = resolve(state, rules, &options, step);
    apply(state, rules, actor, command, sink)
}

/// Plays a game from the plan's map: the final state, every event and the hash after each step.
fn play(
    plan: &Plan,
    rules: &GameRuleset,
    seed: u64,
    steps: &[Step],
) -> (GameState, Vec<GameEvent>, Vec<u64>) {
    let mut state = start(plan, rules, seed);
    let mut events = Vec::new();
    let mut hashes = Vec::new();
    for step in steps {
        let _ = advance(&mut state, rules, step, &mut events);
        hashes.push(state.state_hash());
    }
    (state, events, hashes)
}

/// Drops the quick views a command told after its other events (E12 T32, ADV-INF-007:
/// `HeroGlanced` and its `HeroStackGlanced` stacks), which `view.rs`' `check_told` checks against
/// each viewer's observation: the plans' oracles read the command's own events.
pub(super) fn unglance(events: &mut Vec<GameEvent>) {
    events.retain(|e| {
        !matches!(
            e,
            GameEvent::HeroGlanced { .. } | GameEvent::HeroStackGlanced { .. }
        )
    });
}

fn fail(message: String) -> TestCaseError {
    TestCaseError::fail(message)
}

/// The query for each of the heroes, by id, as `state` has them.
fn reaches(state: &GameState, rules: &GameRuleset) -> Vec<(HeroId, Reach)> {
    state
        .adventure()
        .heroes()
        .iter()
        .map(|hero| {
            let reach =
                state
                    .adventure()
                    .reach(rules.core(), rules.adventure(), state.heroes(), hero.id);
            (hero.id, reach.unwrap())
        })
        .collect()
}

/// Whether each hero can still move (ADV-MOV-018; E24 M6 T9), as its owner alone sees it, against
/// its reach: with no points left it cannot; one whose reach holds a tile can, but where
/// `ADV-QUIRK-17` prices the drop without its artifacts' flying and water walking on a ground that
/// takes the native price away, dearer than its own step.
fn check_can_move(
    state: &GameState,
    rules: &GameRuleset,
    reaches: &[(HeroId, Reach)],
) -> Result<(), TestCaseError> {
    let adventure = state.adventure();
    let quirk = (rules.core().quirks()).is_enabled(h3_content::DROP_IGNORES_ARTIFACTS);
    for player in (0..=u8::MAX).take(state.players()).map(PlayerId::new) {
        let (core, part) = (rules.core(), rules.adventure());
        let seen = adventure.observe(core, part, state.heroes(), player);
        for view in &seen.heroes {
            prop_assert_eq!(view.own.is_some(), view.owner == player);
            let Some(own) = &view.own else { continue };
            prop_assert!(own.movement > 0 || !own.can_move, "{:?}", view);
            let levels = h3_heroes::movement(state.hero(view.id).unwrap(), core);
            let lifted = levels.flying.is_some() || levels.water_walking.is_some();
            let ground = adventure.map().tile(view.pos);
            let excused = quirk && lifted && ground.is_some_and(|t| t.no_native);
            let moves = reach_of(reaches, view.id).tiles().next().is_some();
            prop_assert!(own.can_move || !moves || excused, "{:?}", view);
        }
    }
    Ok(())
}

fn reach_of(reaches: &[(HeroId, Reach)], hero: HeroId) -> &Reach {
    &reaches.iter().find(|(id, _)| *id == hero).unwrap().1
}

/// The answers to a pending offer, as `legal_commands` lists them (GAM-DEC-001).
const ANSWERS: [GameCommand; 2] = [
    GameCommand::Answer(Answer::Offer(Consent::Accept)),
    GameCommand::Answer(Answer::Offer(Consent::Decline)),
];

/// The answers to a level-up, as `legal_commands` lists them (GAM-DEC-002, E08 T30).
const LEVEL_ANSWERS: [GameCommand; 2] = [
    GameCommand::Answer(Answer::LevelUp(SkillOffer::First)),
    GameCommand::Answer(Answer::LevelUp(SkillOffer::Second)),
];

/// The answer that closes a meeting or an army dialog (GAM-DEC-003, GAM-DEC-004; E08 T63a).
const CLOSE: GameCommand = GameCommand::Answer(Answer::Close);

/// An answer of every kind (E08 T63a), the University's purchases of the slots a University may
/// have and one beyond: the free answers' pool.
const ANY_ANSWERS: [Answer; 17] = [
    Answer::Offer(Consent::Accept),
    Answer::Offer(Consent::Decline),
    Answer::LevelUp(SkillOffer::First),
    Answer::LevelUp(SkillOffer::Second),
    Answer::Chest(ChestChoice::Gold),
    Answer::Chest(ChestChoice::Experience),
    Answer::Arena(ArenaChoice::Attack),
    Answer::Arena(ArenaChoice::Defense),
    Answer::School(SchoolChoice::First),
    Answer::School(SchoolChoice::Second),
    Answer::School(SchoolChoice::Leave),
    Answer::University(UniversityAnswer::Buy(0)),
    Answer::University(UniversityAnswer::Buy(1)),
    Answer::University(UniversityAnswer::Buy(3)),
    Answer::University(UniversityAnswer::Buy(4)),
    Answer::University(UniversityAnswer::Leave),
    Answer::Close,
];

/// The answers to the acting player's open choice or University as `legal_commands` must list
/// them (GAM-DEC-005, GAM-DEC-006; E08 T63a), from the decision and the slots' states read
/// independently: a chest's gold then experience, the Arena's two skills, a School's two and
/// leaving, a University's purchase of each slot open for the hero while the treasury holds the
/// price, then leaving. None without such a decision.
fn choice_answers(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<GameCommand> {
    let answers: Vec<Answer> = if let Some(choice) = state.choice(player) {
        match choice.kind {
            ChoiceKind::Chest { .. } => vec![
                Answer::Chest(ChestChoice::Gold),
                Answer::Chest(ChestChoice::Experience),
            ],
            ChoiceKind::Primary { leave: false, .. } => vec![
                Answer::Arena(ArenaChoice::Attack),
                Answer::Arena(ArenaChoice::Defense),
            ],
            ChoiceKind::Primary { leave: true, .. } => vec![
                Answer::School(SchoolChoice::First),
                Answer::School(SchoolChoice::Second),
                Answer::School(SchoolChoice::Leave),
            ],
        }
    } else if let Some(visit) = state.university(player) {
        let treasury = state.treasury(player).unwrap();
        let pays = visit
            .price
            .iter()
            .all(|&(r, amount)| treasury[usize::from(r.raw())] >= amount);
        let hero = state.hero(visit.hero).unwrap();
        (0u8..)
            .zip(&visit.skills)
            .filter(|&(_, &skill)| {
                pays && h3_heroes::university_slot(hero, rules.core(), skill) == SlotState::Open
            })
            .map(|(slot, _)| Answer::University(UniversityAnswer::Buy(slot)))
            .chain([Answer::University(UniversityAnswer::Leave)])
            .collect()
    } else {
        Vec::new()
    };
    answers.into_iter().map(GameCommand::Answer).collect()
}

/// The creatures the hire dialog's `source` sells on `state`, with their counts as they stand
/// (ADV-HIR-002, E08 T95b), read apart from the dialog: a dwelling's kind's creatures in its order
/// with the dwelling's counts, a Refugee Camp's week's creature and count; since E09 T27 a town's
/// index's creature, an upgraded index's upgrade then its base creature, each with the index's one
/// count, or the Portal's creature and count (TWN-REC-001, -002); since E08 T135b2 a War Machine
/// Factory's machines for the dialog's hero `target` ([`trades::factory_stock`], ADV-WMF-001).
fn hire_stock(
    rules: &GameRuleset,
    state: &GameState,
    (source, target): (HireSeen, HireTarget),
) -> Vec<(CreatureTypeId, u32)> {
    let (object_type, anchor) = match source {
        HireSeen::Object {
            object_type,
            anchor,
        } => (object_type, anchor),
        HireSeen::Town { town, index } => {
            let record = state.towns().get(town).unwrap();
            let lines = &rules.towns().town(record.faction()).unwrap().creatures;
            let index = usize::from(index);
            let count = u32::from(record.available(index));
            // The part's index (E09 T91d1): `line − 1 + lines × step`.
            let at = rules.towns().line_step(index);
            let level = at.and_then(|(line, _)| lines.get(usize::from(line) - 1));
            let creatures = match (level, at.is_some_and(|(_, step)| step > 0)) {
                (Some(level), true) => level.step(1).into_iter().chain([level.base()]).collect(),
                (Some(level), false) => vec![level.base()],
                (None, _) => Vec::new(),
            };
            return creatures.into_iter().map(|c| (c, count)).collect();
        }
        HireSeen::Portal { town } => {
            let held = state.towns().get(town).unwrap().portal();
            return held
                .map(|held| (held.creature, u32::from(held.count)))
                .into_iter()
                .collect();
        }
    };
    let index = object_index(state, object_type, anchor).unwrap();
    let adventure = state.adventure();
    match rules.adventure().object_type(object_type).map(|t| &t.kind) {
        Some(ObjectKind::Dwelling { creatures, .. }) => {
            let counts = adventure.dwelling_counts(index).unwrap();
            creatures
                .iter()
                .copied()
                .zip(counts.iter().copied())
                .collect()
        }
        Some(ObjectKind::RefugeeCamp { .. }) => adventure.camp(index).into_iter().collect(),
        Some(ObjectKind::WarMachineFactory(factory)) => match target {
            HireTarget::Hero(hero) => trades::factory_stock(state, factory, hero),
            HireTarget::Garrison(_) => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// The army a hire dialog's `target` names on `state` (E09 T27): a hero's, or a town's garrison,
/// since E09 T28a its garrison hero's army when one holds the town (the upper bar, the town
/// epic's design note §49; found by E08 T116b1's draws: the purchase joins the hero).
fn hire_army(state: &GameState, target: HireTarget) -> Vec<h3_contracts::ArmyStack> {
    let adventure = state.adventure();
    match target {
        HireTarget::Hero(hero) => adventure.hero(hero).unwrap().army.clone(),
        HireTarget::Garrison(town) => adventure.town_hero(town).map_or_else(
            || {
                let index = adventure.map().town_object(town).unwrap();
                adventure.town_garrison(index).unwrap().to_vec()
            },
            |held| held.army.clone(),
        ),
    }
}

/// The cost of one `creature` (ADV-HIR-002, E08 T95b): its core cost's resources of more than 0,
/// in the core's order.
fn unit_cost(rules: &GameRuleset, creature: CreatureTypeId) -> Vec<(ResourceId, u32)> {
    let cost = &rules.core().creature(creature).unwrap().cost;
    let mut cost: Vec<(ResourceId, u32)> = cost.iter().copied().filter(|&(_, n)| n > 0).collect();
    cost.sort_unstable();
    cost
}

/// The most of `creature` of a source holding `count` of it that `player` may buy now into
/// `target`'s army (GAM-DEC-008, ADV-ARM-007; E08 T95b; since E09 T27 a town's garrison), by an
/// independent reading: the least of the count, the treasury divided by the cost of one for each
/// resource it costs, and the room, a stack's most with a slot free, else the most less the least
/// count among the army's stacks of the creature, else 0; (E08 T135b2) a War Machine Factory's
/// machine's room 1 while the hero can receive its artifact (`HeroChange::AddArtifact`'s check,
/// ADV-HIR-002), else 0.
fn hire_most(
    rules: &GameRuleset,
    state: &GameState,
    (player, target, source): (PlayerId, HireTarget, HireSeen),
    (creature, count): (CreatureTypeId, u32),
) -> u32 {
    let params = rules.adventure().params();
    let (slots, most) = (params.army_slots(), params.max_stack_count());
    let army = &hire_army(state, target);
    let machine = factory_machine(rules, (source, target), creature);
    let room = if let Some((hero, artifact)) = machine {
        let change = HeroChange::AddArtifact(artifact.into());
        let details = state.hero(hero).unwrap();
        u32::from(h3_heroes::check_change(details, rules.core(), change).is_ok())
    } else if army.len() < usize::from(slots) {
        most
    } else {
        army.iter()
            .filter(|s| s.creature == creature)
            .map(|s| most.saturating_sub(s.count))
            .max()
            .unwrap_or(0)
    };
    let treasury = state.treasury(player).unwrap();
    unit_cost(rules, creature)
        .iter()
        .map(|&(resource, each)| treasury[usize::from(resource.raw())] / each)
        .fold(count.min(room), u32::min)
}

/// The hero and the machine's artifact of a War Machine Factory's dialog's `creature` (E08 T135b2;
/// ADV-WMF-001), if the source is a factory selling it to a hero.
fn factory_machine(
    rules: &GameRuleset,
    (source, target): (HireSeen, HireTarget),
    creature: CreatureTypeId,
) -> Option<(HeroId, ArtifactTypeId)> {
    let (HireSeen::Object { object_type, .. }, HireTarget::Hero(hero)) = (source, target) else {
        return None;
    };
    match &rules.adventure().object_type(object_type)?.kind {
        ObjectKind::WarMachineFactory(factory) => factory
            .machines
            .iter()
            .find(|m| m.0 == creature)
            .map(|m| (hero, m.1)),
        _ => None,
    }
}

/// The answers to `player`'s open hire dialog as `legal_commands` must list them (GAM-DEC-008,
/// E08 T95b), from the source's stock, the treasury and the army read independently
/// ([`hire_stock`], [`hire_most`]): a `Buy` of the most of each creature in the source's order
/// whose most is at least 1, then `Close`. None without a hire dialog.
fn hire_answers(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<GameCommand> {
    let Some(view) = hire_view(state, rules, player) else {
        return Vec::new();
    };
    hire_stock(rules, state, (view.source, view.target))
        .into_iter()
        .map(|(creature, count)| {
            let dialog = (player, view.target, view.source);
            (creature, hire_most(rules, state, dialog, (creature, count)))
        })
        .filter(|&(_, most)| most > 0)
        .map(|(creature, amount)| Answer::Hire(HireAnswer::Buy { creature, amount }))
        .chain([Answer::Hire(HireAnswer::Close)])
        .map(GameCommand::Answer)
        .collect()
}

/// An open hire dialog's answers (GAM-DEC-008, ADV-HIR-002, ADV-ARM-007; E08 T95b, increment 10's
/// design note §14), `view` the actor's: the view shows the source's stock as it stands, each
/// creature with the cost of one; [`hire_range`] is 1 to each creature's most ([`hire_most`]),
/// empty for a creature the source does not sell; a `Buy` of 0 or of one past the range's end, and
/// one of a creature the source does not sell, is rejected with the state unchanged; every listed
/// `Buy` applies, pays its price (the cost of one times the amount, `ResourcePaid` per resource),
/// joins the amount to the army where ADV-ARM-007's room is (its first stack of the creature that
/// takes them within a stack's most, else its first free slot; `CreaturesJoined` to the owner
/// alone) and lowers the source's count by it, the dialog closing (`DecisionClosed`) exactly when
/// its source sells one creature or, since E09 T87, is a town's dwelling or horde (GAM-DEC-008,
/// MCL-Q308), after which only a hero's first Visions creature ([`visions::sights`], E12 T30) or
/// terrain walker ([`walkers::moves_again`]) tells more; `Close` closes it and does nothing else,
/// and nothing follows it (E08 T103d, decision 279: on a tile a monster guards, the dwelling's
/// visit came after the guard's, ADV-MON-006, GAM-DEC-007; from E08 T96b1 to T103d the guard's
/// visit followed the close).
fn check_hire(
    state: &GameState,
    rules: &GameRuleset,
    (actor, view): (PlayerId, &HireView),
    legal: &[GameCommand],
) -> Result<(), TestCaseError> {
    let (target, source) = (view.target, view.source);
    let stock = hire_stock(rules, state, (source, target));
    let shown: Vec<(CreatureTypeId, u32)> = view
        .creatures
        .iter()
        .map(|c| (c.creature, c.count))
        .collect();
    prop_assert_eq!(&shown, &stock);
    for shown in &view.creatures {
        prop_assert_eq!(&shown.cost, &unit_cost(rules, shown.creature));
    }
    let probe = |command: &GameCommand| {
        let mut probe = state.clone();
        let mut events = Vec::new();
        let command = command.clone();
        let result = apply(
            &mut probe,
            rules,
            Actor::Player(actor),
            command,
            &mut events,
        );
        unglance(&mut events);
        (probe, events, result)
    };
    let hash = state.state_hash();
    let buy =
        |creature, amount| GameCommand::Answer(Answer::Hire(HireAnswer::Buy { creature, amount }));
    let mut refused = Vec::new();
    for &(creature, count) in &stock {
        let most = hire_most(rules, state, (actor, target, source), (creature, count));
        let range = hire_range(state, rules, actor, creature);
        prop_assert_eq!(range.clone(), 1..=most, "{:?}", creature);
        refused.extend([buy(creature, 0), buy(creature, range.end() + 1)]);
    }
    let other = (0..rules.core().creature_count())
        .filter_map(CreatureTypeId::from_index)
        .find(|&c| stock.iter().all(|&(sold, _)| sold != c));
    if let Some(other) = other {
        prop_assert!(hire_range(state, rules, actor, other).is_empty());
        refused.push(buy(other, 1));
    }
    for command in &refused {
        let (after, events, result) = probe(command);
        prop_assert!(result.is_err(), "{:?} accepted", command);
        prop_assert_eq!(&after, state);
        prop_assert_eq!(after.state_hash(), hash);
        prop_assert!(events.is_empty());
    }
    // The purchase closes the dialog when its source sells one creature, and since E09 T87 a
    // town's dwelling's or horde's after any purchase (GAM-DEC-008, MCL-Q308).
    let closes = stock.len() == 1 || matches!(source, HireSeen::Town { .. });
    let (slots, most) = {
        let params = rules.adventure().params();
        (params.army_slots(), params.max_stack_count())
    };
    for command in legal {
        let (after, events, result) = probe(command);
        prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", command, result);
        let GameCommand::Answer(Answer::Hire(HireAnswer::Buy { creature, amount })) = *command
        else {
            prop_assert_eq!(
                command,
                &GameCommand::Answer(Answer::Hire(HireAnswer::Close))
            );
            // E08 T103d (decision 279): nothing follows the close, the guard of the hero's tile
            // having visited before the dwelling (ADV-MON-006, GAM-DEC-007); from E08 T96b1 the
            // guard's visit, held as a rest, followed it.
            prop_assert_eq!(
                &events[..],
                &[GameEvent::DecisionClosed { player: actor }],
                "{:?}",
                command
            );
            prop_assert!(hire_view(&after, rules, actor).is_none());
            continue;
        };
        let price: Vec<(ResourceId, u32)> = unit_cost(rules, creature)
            .into_iter()
            .map(|(resource, each)| (resource, each * amount))
            .collect();
        // E08 T135b2: a War Machine Factory's machine (ADV-WMF-001, ADV-HIR-002): its price paid,
        // its artifact given to the hero (`HeroChanged`), the army unchanged, the machine's count 0
        // after it (the hero holds it), the dialog closing exactly when it sells one machine.
        if let Some((hero, artifact)) = factory_machine(rules, (source, target), creature) {
            let mut expected: Vec<GameEvent> = price
                .iter()
                .map(|&(resource, amount)| GameEvent::ResourcePaid {
                    player: actor,
                    resource,
                    amount,
                })
                .collect();
            expected.push(GameEvent::HeroChanged {
                player: actor,
                hero,
                change: HeroChange::AddArtifact(artifact.into()),
            });
            expected.extend(closes.then_some(GameEvent::DecisionClosed { player: actor }));
            prop_assert_eq!(&events[..], &expected[..], "{:?}", command);
            prop_assert_eq!(&hire_army(&after, target), &hire_army(state, target));
            let mut left = stock.clone();
            let place = left.iter().position(|&(sold, _)| sold == creature).unwrap();
            left[place].1 -= amount;
            prop_assert_eq!(hire_stock(rules, &after, (source, target)), left);
            prop_assert_eq!(hire_view(&after, rules, actor).is_none(), closes);
            let mut treasury = state.treasury(actor).unwrap().to_vec();
            for &(resource, paid) in &price {
                treasury[usize::from(resource.raw())] -= paid;
            }
            prop_assert_eq!(after.treasury(actor).unwrap(), &treasury[..]);
            continue;
        }
        let mut army = hire_army(state, target);
        let fits = |s: &h3_contracts::ArmyStack| {
            s.creature == creature && s.count.saturating_add(amount) <= most
        };
        let joined = if let Some(at) = army.iter().position(fits) {
            army[at].count += amount;
            army[at]
        } else {
            let slot = (0..slots).find(|&slot| army.iter().all(|s| s.slot != slot));
            let slot = slot.ok_or_else(|| fail(format!("{command:?} bought without room")))?;
            let at = army
                .iter()
                .position(|s| s.slot > slot)
                .unwrap_or(army.len());
            let stack = h3_contracts::ArmyStack {
                slot,
                creature,
                count: amount,
            };
            army.insert(at, stack);
            stack
        };
        let mut expected: Vec<GameEvent> = price
            .iter()
            .map(|&(resource, amount)| GameEvent::ResourcePaid {
                player: actor,
                resource,
                amount,
            })
            .collect();
        // E09 T27: a town's purchase joins its garrison, told as the slot's `StackChanged` to the
        // owner, then the town's changed views (its counts, the garrison at each viewer's level;
        // `views_move_as_the_events_say` checks them), then the close.
        let mut told = 0;
        match target {
            HireTarget::Hero(hero) => expected.push(GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::CreaturesJoined {
                    hero,
                    creature,
                    count: amount,
                },
                seen_by: Viewers::NONE.with(actor),
            })),
            HireTarget::Garrison(town) => {
                // E09 T28a: its garrison hero's army when one holds the town ([`hire_army`]).
                let held = state
                    .adventure()
                    .town_hero(town)
                    .map(|h| ArmyRef::Hero(h.id));
                expected.push(GameEvent::StackChanged {
                    player: actor,
                    at: ArmySlot {
                        army: held.unwrap_or(ArmyRef::Garrison(town)),
                        slot: joined.slot,
                    },
                    stack: Some(joined),
                });
            }
        }
        prop_assert_eq!(events.get(..expected.len()), Some(&expected[..]));
        if let HireTarget::Garrison(town) = target {
            told = events[expected.len()..]
                .iter()
                .take_while(|e| {
                    matches!(
                        e,
                        GameEvent::TownChanged { town: t, .. }
                        | GameEvent::TownStackSeen { town: t, .. }
                        | GameEvent::TownIncomeSeen { town: t, .. } if *t == town
                    )
                })
                .count();
            let owner_told = events[expected.len()..expected.len() + told]
                .iter()
                .any(|e| matches!(*e, GameEvent::TownChanged { player, .. } if player == actor));
            prop_assert!(
                owner_told,
                "{:?} untold to its owner: {:?}",
                command,
                events
            );
        }
        let closed = expected.len() + told;
        let close = closes.then_some(GameEvent::DecisionClosed { player: actor });
        prop_assert_eq!(
            events.get(closed..closed + usize::from(closes)),
            Some(close.as_slice())
        );
        // E08 T103d: nothing follows a purchase, but (E12 T30) a hero's first Visions creature
        // shows the buyer the towns and map garrisons in his reach (TWN-VEW-003, ADV-GAR-006),
        // and (E24 M6 T9) his first terrain walker may let him move again (ADV-MOV-018).
        let mut last = if visions::raises(state, rules, target, creature) {
            visions::sights((state, &after), rules, actor)?
        } else {
            Vec::new()
        };
        let buyer = (actor, target);
        last.extend(walkers::moves_again(
            (state, &after),
            rules,
            buyer,
            creature,
        )?);
        prop_assert_eq!(
            &events[closed + usize::from(closes)..],
            &last[..],
            "{:?} after {:?}",
            events,
            command
        );
        let mut left = stock.clone();
        let place = left.iter().position(|&(sold, _)| sold == creature).unwrap();
        // E09 T27: a town's index sells its creatures from one count (TWN-REC-001).
        let one_count = matches!(source, HireSeen::Town { .. });
        for (at, (_, count)) in left.iter_mut().enumerate() {
            if at == place || one_count {
                *count -= amount;
            }
        }
        prop_assert_eq!(hire_stock(rules, &after, (source, target)), left);
        let open = hire_view(&after, rules, actor);
        prop_assert_eq!(open.is_none(), closes, "{:?}", command);
        if let Some(open) = open {
            prop_assert_eq!((open.target, open.source), (target, source));
        }
        let mut treasury = state.treasury(actor).unwrap().to_vec();
        for &(resource, paid) in &price {
            treasury[usize::from(resource.raw())] -= paid;
        }
        prop_assert_eq!(after.treasury(actor).unwrap(), &treasury[..]);
        prop_assert_eq!(&hire_army(&after, target), &army);
    }
    Ok(())
}

/// Legality consistency, before a step: only the actor has legal commands, `EndTurn`, or with an
/// open decision (only ever the acting player's in sequential play) its answers and nothing else
/// (GAM-DEC-001, E08 T14b), `Decline` alone if the offer no longer stands (T15a; never in
/// sequential play), or in a battle (T19a) the battle's commands while its side is to act, each
/// of which applies; while a monster's side is to act (E08 T20b3b1) the actor is the system, its
/// commands that side's, no player's any; the system has none otherwise and never a move; the
/// actor's legal moves are the query of each of its own heroes while no decision is open, and
/// nobody has any for another player's; every listed answer applies and closes the decision;
/// every option's move applies and leaves the hero on its last tile (on the tile before for a
/// visit from a neighbour) with the points the query reports there, one event per step. A
/// level-up (E08 T30) is a decision too, its answers `First` and `Second`, each of which applies;
/// it holds the game, so its owner acts (in its turn or not: a battle's defender that won) and no
/// one else lists a command. A hire dialog (E08 T95b) lists its answers ([`hire_answers`]), each
/// checked by [`check_hire`]; a map Tavern's decision (E09 T40b) its own ([`tavern_answers`]), each
/// checked by [`check_map_hire`]; a market's, an Altar's or a Hill Fort's (E08 T135b2) theirs
/// ([`trades::trade_answers`]), each checked by [`trades::check_trade_listing`].
fn check_legal(
    state: &GameState,
    rules: &GameRuleset,
    legal: &[GameCommand],
    reaches: &[(HeroId, Reach)],
) -> Result<(), TestCaseError> {
    // E10 T4: once the game is over nothing is legal for anyone (GAM-END-007).
    if state.is_over() {
        prop_assert!(legal.is_empty());
        for player in (0..=state.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
            prop_assert!(legal_commands(state, rules, Actor::Player(player)).is_empty());
        }
        prop_assert!(legal_commands(state, rules, Actor::System).is_empty());
        return Ok(());
    }
    let who = actor(state);
    let actor = acting(state);
    let fighting = battle_of(state, who).is_some();
    let decided = state.decision(actor).is_some();
    let levelling = state.level_up(actor).is_some();
    // E08 T51b: a meeting or an army dialog, closed by `Close` alone (T63a); (E08 T116b1) an
    // exchange (GAM-DEC-009).
    let exchanging = state.meeting(actor).is_some()
        || state.army_dialog(actor).is_some()
        || state.exchange(actor).is_some();
    // E08 T63a: a choice or a University.
    let choosing = state.choice(actor).is_some() || state.university(actor).is_some();
    // E08 T95b: a hire dialog, as its owner sees it.
    let hiring = hire_view(state, rules, actor);
    // E09 T40b: a map Tavern's decision (GAM-DEC-010).
    let taverning = state.tavern(actor).is_some();
    // E08 T135b2: a market's, an Altar's or a Hill Fort's (GAM-DEC-011 to -013).
    let trading = trades::trade_answers(state, rules, actor);
    let system = legal_commands(state, rules, Actor::System);
    prop_assert_eq!(system.is_empty(), who != Actor::System);
    prop_assert!(system.iter().all(|c| matches!(c, GameCommand::Battle(_))));
    for (hero, _) in reaches {
        prop_assert_eq!(legal_moves(state, rules, Actor::System, *hero), None);
    }
    let answers = match state.decision(actor) {
        Some(offer) if !state.adventure().offer_stands(offer) => &ANSWERS[1..],
        _ => &ANSWERS[..],
    };
    for player in (0..=state.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        let listed = legal_commands(state, rules, Actor::Player(player));
        let me = who == Actor::Player(player);
        prop_assert!(player == actor || state.decision(player).is_none());
        if me && fighting {
            prop_assert!(!listed.is_empty());
            prop_assert!(listed.iter().all(|c| matches!(c, GameCommand::Battle(_))));
        } else {
            let expected = if state.level_up(player).is_some() {
                LEVEL_ANSWERS.to_vec()
            } else if !me {
                Vec::new()
            } else if decided {
                answers.to_vec()
            } else if exchanging {
                vec![CLOSE]
            } else if choosing {
                choice_answers(state, rules, player)
            } else if taverning {
                tavern_answers(state, rules, player)
            } else if let Some(answers) = &trading {
                answers.clone()
            } else if hiring.is_some() {
                hire_answers(state, rules, player)
            } else {
                // E08 T86b1: then the Shipyards' boats it may build (ADV-SHY-003); E08 T105b2:
                // then its heroes' revisits (ADV-TEL-008); E09 T82: then its heroes' digs
                // (TWN-DIG-001); E09 T18b2b: then its towns' builds `apply` accepts
                // (TWN-BLD-001); E08 T144a1: then its heroes' casts `apply` accepts (GAM-SPL-001).
                core::iter::once(GameCommand::EndTurn)
                    .chain(buildable(state, rules, player))
                    .chain(revisitable(state, rules, player))
                    .chain(diggers(state, rules, player))
                    .chain(accepted_builds(state, rules, player))
                    .chain(accepted_casts(state, rules, player))
                    .collect()
            };
            // E10 T4: a probe's decision read where a check's defeat drops it (`defeat_pending`).
            if !defeat_pending(state) {
                prop_assert_eq!(listed, expected);
            }
        }
        // E08 T144a1: the targets of Scuttle Boat and Dimension Door, per hero (decision 422).
        let ready = me
            && !decided
            && !exchanging
            && !choosing
            && !taverning
            && trading.is_none()
            && hiring.is_none()
            && !levelling
            && !fighting;
        check_cast_targets(state, rules, player, ready)?;
        // E09 T84: each Town Portal at a queried town, probed (TWN-TPT-001 to -003).
        if ready {
            travel::check_portal_targets(state, rules, player)?;
        }
        for (hero, reach) in reaches {
            let moves = legal_moves(state, rules, Actor::Player(player), *hero);
            let own = me
                && !decided
                && !exchanging
                && !choosing
                && !taverning
                && trading.is_none()
                && hiring.is_none()
                && !levelling
                && !fighting
                && state.adventure().hero(*hero).map(|h| h.owner) == Some(actor);
            prop_assert_eq!(moves.as_ref(), own.then_some(reach));
        }
    }
    if fighting {
        prop_assert_eq!(legal, &legal_commands(state, rules, who)[..]);
        for command in legal {
            let mut probe = state.clone();
            let result = apply(&mut probe, rules, who, command.clone(), &mut Vec::new());
            prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", command, result);
        }
        return Ok(());
    }
    if levelling {
        prop_assert_eq!(legal, &LEVEL_ANSWERS[..]);
        for answer in &LEVEL_ANSWERS {
            let mut probe = state.clone();
            let result = apply(
                &mut probe,
                rules,
                Actor::Player(actor),
                answer.clone(),
                &mut Vec::new(),
            );
            prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", answer, result);
        }
        return Ok(());
    }
    if decided {
        prop_assert_eq!(legal, answers);
        for answer in answers {
            let mut probe = state.clone();
            let mut events = Vec::new();
            let result = apply(
                &mut probe,
                rules,
                Actor::Player(actor),
                answer.clone(),
                &mut events,
            );
            prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", answer, result);
            // E08 T20b3b1: a declined offer to join goes on to the monster's offer to flee
            // (ADV-MON-007), and (E08 T103d, decision 279) the answer to the offer of a monster
            // guarding the hero's tile to the visit of the tile's own entered object, held for
            // after it, which may offer too (ADV-MON-006, GAM-DEC-007; before T103d the answer
            // to the object's offer went on to the guard's visit); a dwelling's guards' question
            // accepted goes on to its hire question when their battle was decided and won in the
            // answer (E31's quick battle); every other answer closes the decision.
            let open = state.decision(actor).unwrap();
            let next = probe.decision(actor);
            let monster = |kind: &OfferKind| {
                matches!(
                    kind,
                    OfferKind::Join | OfferKind::JoinForGold { .. } | OfferKind::Pursue
                )
            };
            let flees = *answer == ANSWERS[1]
                && matches!(open.kind, OfferKind::Join | OfferKind::JoinForGold { .. })
                && next.is_some_and(|n| {
                    (n.object_type, n.anchor, &n.kind)
                        == (open.object_type, open.anchor, &OfferKind::Pursue)
                });
            let guard = state.adventure().hero(open.hero).and_then(|hero| {
                let index = state.adventure().guard_of(rules.adventure(), hero.pos)?;
                // E08 T85b: a monster added in play guards too.
                let o = state.adventure().object(index)?;
                Some((o.object_type, o.anchor))
            });
            let visited = state.adventure().hero(open.hero).and_then(|hero| {
                let o = state.adventure().object(visited_at(state, hero.pos)?)?;
                Some((o.object_type, o.anchor))
            });
            let held = monster(&open.kind)
                && guard == Some((Some(open.object_type), open.anchor))
                && next.is_some_and(|n| Some((Some(n.object_type), n.anchor)) == visited);
            let won = |d: &(usize, TilePos, BattleResult)| {
                d.2 == BattleResult::Victory(BattleSide::Attacker)
            };
            let hires = matches!(open.kind, OfferKind::Guarded { .. })
                && decided_battles(&events).first().is_some_and(won)
                && next.is_some_and(|n| {
                    (n.hero, n.object_type, n.anchor) == (open.hero, open.object_type, open.anchor)
                        && matches!(n.kind, OfferKind::Hire { .. })
                });
            prop_assert!(
                next.is_none() || flees || held || hires,
                "{:?} after {:?}: {:?}",
                open,
                answer,
                next
            );
        }
        return Ok(());
    }
    if exchanging {
        prop_assert_eq!(legal, &[CLOSE][..]);
        let mut probe = state.clone();
        let mut events = Vec::new();
        let result = apply(&mut probe, rules, Actor::Player(actor), CLOSE, &mut events);
        unglance(&mut events);
        prop_assert!(result.is_ok(), "Close rejected: {:?}", result);
        // The meeting or the army dialog closes, the dialog's group lost stack by stack
        // (GAM-DEC-003, GAM-DEC-004); what follows comes from the visit's held rests and may open
        // another decision (E08 T63b, GAM-DEC-007: a record's experience with its levels, an event
        // on the hero's tile with its guards' battle; E08 T71: a guard's join without room, then
        // the event it guarded and its guards' battle; E08 T103d: a guard's join without room,
        // then the visit of the entered object it guarded).
        // E08 T86b1: a Leave Guards dialog's group is kept as the mine's guards, lost never
        // ([`check_mine_guards`]).
        let lost = state
            .army_dialog(actor)
            .filter(|_| state.leave_guards(actor).is_none());
        let closing: Vec<GameEvent> = core::iter::once(GameEvent::DecisionClosed { player: actor })
            .chain(lost.into_iter().flat_map(|(hero, group)| {
                group.iter().map(move |&stack| GameEvent::GroupLost {
                    player: actor,
                    hero,
                    stack,
                })
            }))
            .collect();
        prop_assert_eq!(events.get(..closing.len()), Some(&closing[..]));
        prop_assert!(!probe.has_decision(actor) || events.len() > closing.len());
        return Ok(());
    }
    if choosing {
        // E08 T63a: every listed answer applies; a purchase keeps the University open, every
        // other answer closes the decision (what follows may open another: a level-up, a guard's
        // offer or battle).
        prop_assert_eq!(legal, &choice_answers(state, rules, actor)[..]);
        for answer in legal {
            let mut probe = state.clone();
            let result = apply(
                &mut probe,
                rules,
                Actor::Player(actor),
                answer.clone(),
                &mut Vec::new(),
            );
            prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", answer, result);
            let buys = matches!(
                answer,
                GameCommand::Answer(Answer::University(UniversityAnswer::Buy(_)))
            );
            prop_assert_eq!(probe.university(actor).is_some(), buys);
            prop_assert!(probe.choice(actor).is_none());
        }
        return Ok(());
    }
    // E09 T40b: a map Tavern's answers, each applied ([`check_map_hire`]).
    if taverning {
        prop_assert_eq!(legal, &tavern_answers(state, rules, actor)[..]);
        return check_map_hire(state, rules, actor, legal);
    }
    // E08 T135b2: a market's, an Altar's or a Hill Fort's answers, each applied
    // ([`trades::check_trade_listing`]).
    if let Some(answers) = &trading {
        prop_assert_eq!(legal, &answers[..]);
        return trades::check_trade_listing(state, rules, actor, legal);
    }
    // E08 T95b: a hire dialog's answers, each applied ([`check_hire`]).
    if let Some(view) = &hiring {
        prop_assert_eq!(legal, &hire_answers(state, rules, actor)[..]);
        return check_hire(state, rules, (actor, view), legal);
    }
    prop_assert_eq!(legal.first(), Some(&GameCommand::EndTurn));
    check_build_boat(state, rules, actor, legal)?;
    check_revisits(state, rules, actor, legal)?;
    check_digs(state, rules, actor, legal)?;
    check_town_builds(state, rules, actor, legal)?;
    check_casts(state, rules, actor, legal)?;
    for command in &legal[1..] {
        if matches!(
            command,
            GameCommand::Adventure(
                AdventureCommand::BuildBoat { .. }
                    | AdventureCommand::Revisit { .. }
                    | AdventureCommand::Dig { .. }
            ) | GameCommand::Town(_)
                | GameCommand::Cast { .. }
        ) {
            continue;
        }
        let (hero, path) = as_move(command).ok_or_else(|| fail(format!("{command:?}")))?;
        prop_assert_eq!(state.adventure().hero(hero).map(|h| h.owner), Some(actor));
        let to = *path.last().unwrap();
        let mut probe = state.clone();
        let mut events = Vec::new();
        let result = apply(
            &mut probe,
            rules,
            Actor::Player(actor),
            command.clone(),
            &mut events,
        );
        unglance(&mut events);
        prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", command, result);
        let start = state.adventure().hero(hero).unwrap().pos;
        let (at, visited) = landing(state, start, path, &events)?;
        // E08 T64b: an event on the way stops the move on its tile (fired, or held where a
        // monster guards it: `Reach` never reads events, increment 7's design note §12), with the
        // points the query reports there (ADV-MOV-011); (E08 T142b) so does the compromise's
        // flight (`ADV-QUIRK-15` off, increment 15's design note §11.1) on its last stop node
        // before a tile the player had not explored, its start included.
        let stopped = !visited && at != to;
        let walked = path.iter().position(|&pos| pos == at).map_or(0, |i| i + 1);
        let hidden = path[walked..]
            .iter()
            .any(|&pos| !state.adventure().is_explored(actor, pos));
        let cut = !rules.core().quirks().is_enabled(FLIGHT_READS_HIDDEN) && hidden;
        prop_assert!(!stopped || cut || !state.adventure().map().events_at(at).is_empty());
        let end = if stopped { at } else { to };
        prop_assert_eq!(
            at,
            if visited {
                path.len().checked_sub(2).map_or(start, |i| path[i])
            } else {
                end
            }
        );
        // E09 T27's CI (#911): a battle the move starts may end within the command, the
        // defender's first shots (its war machines', which fire without the hero's Artillery)
        // killing the mover's army; the loser leaves the map (its `HeroRemoved` after the
        // battle's end), and the rest of the walk's checks do not apply.
        let Some(moved) = probe.adventure().hero(hero) else {
            prop_assert!(
                lost_on_the_way(&events, hero),
                "{:?} left the map without losing its battle: {:?}",
                command,
                events
            );
            continue;
        };
        let points = reach_of(reaches, hero).points_left(end);
        // E08 T116b2: a bonus visitable's visit at the walk's end adds its points or drains them
        // (ADV-BON-002, -005; [`check_bonuses`]).
        let points = match visit_movement(rules, (state, &probe), hero, &events) {
            Some(None) => Some(0),
            Some(Some(gain)) => points.map(|p| p.saturating_add(gain)),
            None => points,
        };
        // E08 T106b1: a jump from the walk's end, the entrance, keeps the points the query reports
        // there and the day's maximum (ADV-TEL-007, increment 11's design note §14).
        let jumped = jumped_to(&events, hero);
        prop_assert_eq!(
            (moved.pos, Some(moved.movement)),
            (jumped.unwrap_or(at), points)
        );
        if jumped.is_some() && !converted(&events) {
            let was = state.adventure().hero(hero).unwrap();
            prop_assert_eq!(moved.max_movement, was.max_movement);
        }
    }
    Ok(())
}

/// The `BuildBoat`s `player` may issue now, by an oracle of ADV-SHY-003 (E08 T86b1; increment 9's
/// design note §15): one for each Shipyard in object order of its team (its own or, since E10 T3a,
/// an ally's), has a tile the player explored, a boat tile (ADV-SHY-001) with neither
/// an empty boat nor a hero on it, while the treasury pays the kind's price.
fn buildable(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<GameCommand> {
    let adventure = state.adventure();
    let map = adventure.map();
    let treasury = state.treasury(player).unwrap_or_default();
    let objects = map.objects().iter().enumerate();
    objects
        .filter_map(|(i, o)| {
            let object_type = o.object_type?;
            let kind = rules.adventure().object_type(object_type).map(|t| &t.kind);
            let Some(ObjectKind::Shipyard { price, .. }) = kind else {
                return None;
            };
            let tile = o.resolved.boat_tile()?;
            let taken =
                adventure.is_empty_boat(tile) || adventure.heroes().iter().any(|h| h.pos == tile);
            let seen = o.tiles(map).any(|pos| adventure.is_explored(player, pos));
            let pays = price
                .iter()
                .all(|&(r, amount)| treasury.get(r.index()).is_some_and(|&t| t >= amount));
            let ours = adventure
                .owner(i)
                .is_some_and(|o| adventure.allied(o, player));
            (ours && seen && !taken && pays).then_some(GameCommand::Adventure(
                AdventureCommand::BuildBoat {
                    object_type,
                    anchor: o.anchor,
                },
            ))
        })
        .collect()
}

/// The `Revisit`s `player` may issue now, by an oracle of ADV-TEL-008 (E08 T105b2; increment 11's
/// design note §13): one for each of its heroes in the order of their ids whose tile the last live
/// object visited from it is entered from (its type's visit), of a kind whose visit is built (not a
/// ground, an event, a hole or a random dwelling), and not a border gate whose key the player
/// holds (crossed, ADV-VIS-005). A hero stands on a town's entrance only as its owner's visitor
/// (TWN-VIS-001), so a town there is entered.
fn revisitable(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<GameCommand> {
    let adventure = state.adventure();
    let map = adventure.map();
    let entered = |pos: TilePos| {
        let index = map
            .visited_from(pos)
            .iter()
            .rev()
            .copied()
            .find(|&i| !adventure.is_removed(i))?;
        let ty = rules
            .adventure()
            .object_type(map.objects()[index].object_type?)?;
        let built = !matches!(
            ty.kind,
            ObjectKind::Ground { .. }
                | ObjectKind::Event
                | ObjectKind::SeaGround
                | ObjectKind::Hole
                | ObjectKind::RandomDwelling
        );
        let crossed =
            matches!(ty.kind, ObjectKind::KeyGate { key } if adventure.has_key(player, key));
        (built && ty.visit == Visit::Enter && !crossed).then_some(())
    };
    adventure
        .heroes()
        .iter()
        .filter(|h| h.owner == player && entered(h.pos).is_some())
        .map(|h| GameCommand::Adventure(AdventureCommand::Revisit { hero: h.id }))
        .collect()
}

/// Every listed cast (E08 T144a1; GAM-SPL-001) applies and tells its owner `SpellCast` first, by
/// its hero, of its spell, and its hero's spell points end at the points before less the cost
/// it tells, at least 0 (the effects' oracles: the adventure's and the game's cast tests).
fn check_casts(
    state: &GameState,
    rules: &GameRuleset,
    actor: PlayerId,
    legal: &[GameCommand],
) -> Result<(), TestCaseError> {
    for command in legal {
        let GameCommand::Cast { hero, spell, .. } = *command else {
            continue;
        };
        let mut probe = state.clone();
        let mut events = Vec::new();
        let result = apply(
            &mut probe,
            rules,
            Actor::Player(actor),
            command.clone(),
            &mut events,
        );
        unglance(&mut events);
        prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", command, result);
        let Some(&GameEvent::SpellCast {
            player,
            hero: caster,
            spell: cast,
            cost,
            ..
        }) = events.first()
        else {
            return Err(fail(format!("{command:?} told {events:?}")));
        };
        prop_assert_eq!((player, caster, cast), (actor, hero, spell));
        let points = |game: &GameState| game.hero(hero).map(|d| d.mana);
        // Summon Boat with no boat to bring is free after its draw (MCL-Q216).
        let free = events.iter().any(|e| {
            matches!(
                e,
                GameEvent::CastFailed {
                    reason: h3_adventure::CastFailure::NoBoat,
                    ..
                }
            )
        });
        let spent = if free { 0 } else { cost };
        prop_assert_eq!(
            points(&probe),
            points(state).map(|mana| mana.saturating_sub(spent))
        );
        // E09 T84: a Town Portal below Advanced, by an independent reading (TWN-TPT-001 to -003).
        travel::check_portal(rules, (state, &probe), command, &events)?;
    }
    Ok(())
}

/// The `Dig`s `player` may issue now, by an oracle of TWN-DIG-001 (E09 T82; the town epic's
/// design note §149): one for each of its heroes in the order of their ids with all its day's
/// points, fewer artifacts in its backpack than the core's room, not in a boat, on a land tile
/// that no object still on the map blocks or is visited from, with no event still on the map and
/// no Hole on it, the map's or a dug one (an added object of the Hole kind drawn there).
fn diggers(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<GameCommand> {
    let adventure = state.adventure();
    let map = adventure.map();
    let room = rules
        .core()
        .hero_params()
        .map_or(0, |p| usize::from(p.backpack));
    let free = |pos: TilePos| {
        let Some(tile) = map.tile(pos) else {
            return false;
        };
        let land = matches!(
            rules.adventure().passage(tile.terrain),
            Some(Passage::Land(_))
        );
        let on = map
            .objects()
            .iter()
            .chain(adventure.added_objects())
            .enumerate()
            .filter(|&(i, _)| !adventure.is_removed(i));
        let covered = on.clone().any(|(_, o)| o.covers(pos) != (false, false));
        let dug = on.clone().any(|(_, o)| {
            o.lies_on(pos)
                && o.object_type
                    .and_then(|ty| rules.adventure().object_type(ty))
                    .is_some_and(|ty| matches!(ty.kind, ObjectKind::Hole))
        });
        land && !covered && !dug && !tile.hole && adventure.event_at(pos).is_none()
    };
    adventure
        .heroes()
        .iter()
        .filter(|h| {
            h.owner == player
                && h.movement == h.max_movement
                && state.hero(h.id).is_some_and(|d| d.backpack.len() < room)
                && h.boat.is_none()
                && free(h.pos)
        })
        .map(|h| GameCommand::Adventure(AdventureCommand::Dig { hero: h.id }))
        .collect()
}

/// Every listed `Dig` (E09 T82; TWN-DIG-001) applies and tells `Dug` of its hero on its tile; a
/// Hole of the part's Hole kind is added there, the hero's points are 0 and its day's maximum
/// kept; where the Grail lay buried it lies buried no more, the hero's backpack holds one more
/// artifact, the core's Grail, found told, and the finder is the actor if human; elsewhere nothing
/// of the Grail changes, found told false.
fn check_digs(
    state: &GameState,
    rules: &GameRuleset,
    actor: PlayerId,
    legal: &[GameCommand],
) -> Result<(), TestCaseError> {
    for command in legal {
        let GameCommand::Adventure(AdventureCommand::Dig { hero }) = *command else {
            continue;
        };
        let mut probe = state.clone();
        let mut events = Vec::new();
        let result = apply(
            &mut probe,
            rules,
            Actor::Player(actor),
            command.clone(),
            &mut events,
        );
        unglance(&mut events);
        prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", command, result);
        let (b, a) = (state.adventure(), probe.adventure());
        let was = b.hero(hero).unwrap();
        let found = b.grail_buried() && b.map().grail() == Some(was.pos);
        let dug = events.iter().find_map(|e| match e {
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::Dug {
                        hero: h,
                        at,
                        found,
                        hole,
                        ..
                    },
                ..
            }) if *h == hero => Some((*at, *found, *hole)),
            _ => None,
        });
        let hole = rules
            .adventure()
            .object_types()
            .iter()
            .position(|ty| matches!(ty.kind, ObjectKind::Hole))
            .map(|i| ObjectTypeId::from_raw(u16::try_from(i).unwrap()));
        prop_assert_eq!(dug, Some((was.pos, Some(found), hole)));
        let added = a.added_objects();
        prop_assert_eq!(added.len(), b.added_objects().len() + 1);
        let last = added.last().unwrap();
        prop_assert_eq!((last.object_type, last.anchor), (hole, was.pos));
        let is = a.hero(hero).unwrap();
        prop_assert_eq!(
            (is.pos, is.movement, is.max_movement),
            (was.pos, 0, was.max_movement)
        );
        prop_assert_eq!(a.grail_buried(), b.grail_buried() && !found);
        // The hero's artifacts, worn and carried, by type.
        let held = |s: &GameState| {
            let details = s.hero(hero).unwrap();
            let mut held: Vec<u16> = (details.worn.iter().flatten())
                .chain(&details.backpack)
                .map(|i| i.artifact.raw())
                .collect();
            held.sort_unstable();
            held
        };
        let mut expected = held(state);
        let mut finder = state.grail_finder();
        if found {
            expected.push(rules.core().grail_artifact().unwrap().raw());
            expected.sort_unstable();
            if state.human(actor) == Some(true) {
                finder = Some(actor);
            }
        }
        prop_assert_eq!(held(&probe), expected);
        prop_assert_eq!(probe.grail_finder(), finder);
    }
    Ok(())
}

/// Every listed `Revisit` (E08 T105b2; ADV-TEL-008, increment 11's design note §13) applies, takes
/// no step and keeps every hero's points and day's maximum; its hero stays on its tile but for a
/// jump (a `HeroTeleported` of its own).
fn check_revisits(
    state: &GameState,
    rules: &GameRuleset,
    actor: PlayerId,
    legal: &[GameCommand],
) -> Result<(), TestCaseError> {
    for command in legal {
        let GameCommand::Adventure(AdventureCommand::Revisit { hero }) = *command else {
            continue;
        };
        let mut probe = state.clone();
        let mut events = Vec::new();
        let result = apply(
            &mut probe,
            rules,
            Actor::Player(actor),
            command.clone(),
            &mut events,
        );
        unglance(&mut events);
        prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", command, result);
        let stepped = events.iter().any(|e| {
            matches!(
                e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::HeroStepped { .. },
                    ..
                })
            )
        });
        prop_assert!(!stepped, "{:?} stepped", command);
        let jumped = events.iter().any(|e| {
            matches!(
                e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::HeroTeleported { hero: h, .. },
                    ..
                }) if *h == hero
            )
        });
        let (was, is) = (
            state.adventure().hero(hero).unwrap(),
            probe.adventure().hero(hero),
        );
        if let Some(is) = is {
            prop_assert!(jumped || is.pos == was.pos, "{:?} moved", command);
            // E08 T116b2: a bonus visitable's revisit gives its points to both or drains the
            // points left (ADV-BON-002, -005), as a first visit.
            let expected = match visit_movement(rules, (state, &probe), hero, &events) {
                Some(None) => (0, was.max_movement),
                Some(Some(gain)) => (
                    was.movement.saturating_add(gain),
                    was.max_movement.saturating_add(gain),
                ),
                None => (was.movement, was.max_movement),
            };
            prop_assert_eq!((is.movement, is.max_movement), expected);
        }
    }
    Ok(())
}

/// The teleporter visited from `pos` in `state` (E08 T106b1; increment 11's design note §7): its
/// object's index and kind, if the object visited from `pos` ([`visited_at`]) is a monolith, a
/// Subterranean Gate or a Whirlpool; (E08 T106b2) the hygiene property's too (`view.rs`).
pub(super) fn teleporter_at(
    state: &GameState,
    rules: &GameRuleset,
    pos: TilePos,
) -> Option<(usize, ObjectKind)> {
    let index = visited_at(state, pos)?;
    let ty = state.adventure().object(index)?.object_type?;
    let kind = rules.adventure().object_type(ty)?.kind.clone();
    matches!(
        kind,
        ObjectKind::Monolith { .. } | ObjectKind::SubterraneanGate | ObjectKind::Whirlpool { .. }
    )
    .then_some((index, kind))
}

/// Whether `pos` is the entrance of a town of `owner` in `state`: a Castle Gate's ends
/// ([`check_jumps`]).
fn own_town_at(state: &GameState, rules: &GameRuleset, pos: TilePos, owner: PlayerId) -> bool {
    visited_at(state, pos).is_some_and(|index| {
        (state.adventure().object(index))
            .and_then(|object| object.object_type)
            .and_then(|ty| rules.adventure().object_type(ty))
            .is_some_and(|ty| matches!(ty.kind, ObjectKind::Town { .. }))
            && state.adventure().owner(index) == Some(owner)
    })
}

/// The exits a jump from the teleporter `object` of kind `kind` on `entrance` may take, by an
/// oracle of ADV-TEL-003 to -006 read on `state` with `player`'s hero `mover` on `entrance`
/// (E08 T106b1; increment 11's design note §7): a gate's pair, whatever stands on it (none without
/// one); else, over its list of the static map's channels (an entrance's the channel's one-way
/// exits, a two-way monolith's the channel's members, a Whirlpool's every Whirlpool's tiles, an
/// exit's none), the tiles a hero of another player stands on, whatever their object (survey
/// §4.1: the hero's class is tested before the excluded word, so an enemy on another tile of the
/// entrance's own Whirlpool is one), and those where no hero and no empty boat stand that the
/// visit does not exclude (the entrance, a Whirlpool's own tiles).
fn candidates(
    state: &GameState,
    (player, mover): (PlayerId, HeroId),
    (entrance, object, kind): (TilePos, usize, &ObjectKind),
) -> Vec<TilePos> {
    let adventure = state.adventure();
    let tiles = listed(state, (entrance, object, kind)).into_iter();
    if matches!(kind, ObjectKind::SubterraneanGate) {
        return tiles.map(|(tile, _)| tile).collect();
    }
    tiles
        .filter(|&(tile, own)| {
            let on = (adventure.heroes().iter()).find(|h| h.id != mover && h.pos == tile);
            match on {
                Some(other) => other.owner != player,
                None => tile != entrance && !own && !adventure.is_empty_boat(tile),
            }
        })
        .map(|(tile, _)| tile)
        .collect()
}

/// The tiles of the static map's channels a jump from the teleporter `object` of kind `kind` on
/// `entrance` takes its exit among (E08 T106b1; ADV-TEL-002), each with whether it is one of the
/// entrance's own Whirlpool's: an entrance's its channel's one-way exits, a two-way monolith's its
/// channel's members, a gate's its pair, a Whirlpool's every Whirlpool's tiles, an exit's none.
fn listed(
    state: &GameState,
    (entrance, object, kind): (TilePos, usize, &ObjectKind),
) -> Vec<(TilePos, bool)> {
    let channels = state.adventure().map().channels();
    let free = |tiles: &[TilePos]| tiles.iter().map(|&t| (t, false)).collect();
    match *kind {
        ObjectKind::Monolith {
            channel,
            way: h3_adventure::MonolithWay::Entrance,
        } => free(channels.exits(channel)),
        ObjectKind::Monolith {
            channel,
            way: h3_adventure::MonolithWay::TwoWay,
        } => free(channels.two_way(channel)),
        ObjectKind::SubterraneanGate => free(channels.gate_pair(entrance).as_slice()),
        ObjectKind::Whirlpool { .. } => (channels.whirlpools().iter())
            .map(|w| (w.tile, w.object == object))
            .collect(),
        _ => Vec::new(),
    }
}

/// The teleporters' jumps and visits a command made from `before` to `after` (E08 T106b1;
/// ADV-TEL-003 to -008, increment 11's design note §7, §14), `player` acting:
///
/// - **every jump** told (`HeroTeleported`; a move's, a revisit's, or held after a battle at the
///   exit or a guard's) leaves from a teleporter that is no one-way exit, on which its hero stood,
///   for a move or a revisit to one of that teleporter's [`candidates`] there (so never the
///   entrance, a Whirlpool's never one of its own tiles but one an enemy holds), for a jump held
///   after a battle to a tile of its list ([`listed`]); never onto another hero of its team; its
///   hero stands on the exit after the command; a command that takes no step (a revisit, an answer, a battle's) keeps its
///   points and the day's maximum (a move's: [`check_legal`], by the query's points at the
///   entrance);
/// - **every visit** of a teleporter by a move whose walk ended on it or by a `Revisit`, with no
///   guard's question or battle before it (decision 279: the guard first, the visit held), went as
///   ADV-TEL-004 to -006 say: a one-way exit and a gate without a pair lead nowhere, the hero
///   staying; a gate's pair held by a hero of the team is met, by an enemy fought, else jumped to;
///   a monolith or a Whirlpool without a candidate does nothing (a Whirlpool's loss but for a
///   protected hero, [`check_whirlpool_losses`]: one loss for an unprotected hero, none for a
///   protected one), with candidates jumps to a free one or fights the enemy on one;
/// - the channels stay those of the static map's build (a fork's are a fresh build's: `channels`,
///   the build's on a new game).
///
/// The visit's teleporter's kind and what it did, if the command made one (the cover test's).
fn check_jumps(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    (player, command): (PlayerId, &GameCommand),
    events: &[GameEvent],
    channels: &h3_adventure::Channels,
) -> Result<Option<(ObjectKind, Jumped)>, TestCaseError> {
    prop_assert_eq!(after.adventure().map().channels(), channels);
    // E08 T144b: a Dimension Door's arrival is a `HeroTeleported` with no teleporter
    // ([`casts::check_casts_step`] checks it).
    if matches!(command, GameCommand::Cast { .. }) {
        return Ok(None);
    }
    let stepped = as_move(command).is_some();
    let revisit = matches!(
        command,
        GameCommand::Adventure(AdventureCommand::Revisit { .. })
    );
    let jumps: Vec<(HeroId, Option<TilePos>, Option<TilePos>)> = events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroTeleported { hero, from, to, .. },
                ..
            }) => Some((hero, from, to)),
            _ => None,
        })
        .collect();
    for &(hero, from, to) in &jumps {
        let (Some(from), Some(to)) = (from, to) else {
            return Err(fail(format!("{hero:?} jumped from {from:?} to {to:?}")));
        };
        let was = before.adventure().hero(hero).unwrap();
        let Some((object, kind)) = teleporter_at(before, rules, from) else {
            // E09's Castle Gate (`TownCommand::CastleGate`, a human's; since E31 T6c2a the
            // computer's walk inside its turn too): a jump from an own town's entrance to
            // another's, no teleporter; the gate's rules are the town lane's tests'
            // (`h3-game`'s `town/tests/gate.rs`).
            prop_assert!(
                own_town_at(before, rules, from, was.owner)
                    && own_town_at(before, rules, to, was.owner),
                "{:?} jumped from {:?} to {:?}, no teleporter and no Castle Gate",
                hero,
                from,
                to
            );
            continue;
        };
        prop_assert!(
            !matches!(
                kind,
                ObjectKind::Monolith {
                    way: h3_adventure::MonolithWay::Exit,
                    ..
                }
            ),
            "{:?} jumped from an exit",
            hero
        );
        prop_assert_ne!(from, to);
        // A move's or a revisit's jump draws now; one held after a battle at the exit (in a
        // command of the battle, or in the answer to the winner's level-up that the jump waited
        // for, its defender gone) goes to the exit its visit drew: one of the kind's list.
        let exits: Vec<TilePos> = if stepped || revisit {
            candidates(before, (was.owner, hero), (from, object, &kind))
        } else {
            let tiles = listed(before, (from, object, &kind)).into_iter();
            tiles.map(|(tile, _)| tile).collect()
        };
        prop_assert!(
            exits.contains(&to),
            "{:?} jumped from {:?} to {:?}, not among {:?}",
            hero,
            from,
            to,
            exits
        );
        let team = before.adventure().heroes().iter();
        prop_assert!(
            !team.clone().any(|h| h.id != hero
                && before.adventure().allied(h.owner, was.owner)
                && h.pos == to),
            "{:?} jumped onto its team's hero",
            hero
        );
        if matches!(kind, ObjectKind::Whirlpool { .. }) && (stepped || revisit) {
            let held = team.clone().any(|h| h.id != hero && h.pos == to);
            prop_assert!(held || visited_at(before, to) != Some(object));
        }
        let is = after.adventure().hero(hero).unwrap();
        prop_assert_eq!(is.pos, to);
        if !stepped {
            prop_assert!(
                was.pos == from,
                "{:?} jumped from {:?}, on {:?}",
                hero,
                from,
                was.pos
            );
            prop_assert_eq!(
                (is.movement, is.max_movement),
                (was.movement, was.max_movement)
            );
        }
    }
    // The visit's hero and tile: a move's walk's end, a revisit's hero's tile.
    let visit = match *command {
        GameCommand::Adventure(AdventureCommand::Revisit { hero }) => {
            before.adventure().hero(hero).map(|h| (hero, h.pos))
        }
        _ => as_move(command).and_then(|(hero, path)| {
            let last = events.iter().rev().find_map(|e| match *e {
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::HeroStepped { hero: h, to, .. },
                    ..
                }) if h == hero => to,
                _ => None,
            })?;
            (path.last() == Some(&last)).then_some((hero, last))
        }),
    };
    // A guard's question or battle comes first (decision 279), the visit held; an empty boat on
    // the walk's end (one a hero left on a Whirlpool's tile) is boarded, no visit (ADV-SEA-002).
    let guarded = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::OfferOpened { .. }
                | GameEvent::BattleStarted {
                    heroes: [_, None],
                    ..
                }
                | GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::Boarded { .. },
                    ..
                })
        )
    });
    let Some((hero, entrance)) = visit.filter(|_| !guarded) else {
        return Ok(None);
    };
    let Some((object, kind)) = teleporter_at(before, rules, entrance) else {
        return Ok(None);
    };
    let nowhere = events.iter().any(|e| {
        matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::LeadsNowhere { hero: h, .. }, ..
        }) if *h == hero)
    });
    let fought = events.iter().find_map(|e| match *e {
        GameEvent::BattleStarted {
            heroes: [Some(h), Some(other)],
            ..
        } if h == hero => Some(other),
        _ => None,
    });
    let jumped: Vec<TilePos> = (jumps.iter())
        .filter(|&&(h, _, _)| h == hero)
        .filter_map(|&(_, _, to)| to)
        .collect();
    let stays = after.adventure().hero(hero).map(|h| h.pos) == Some(entrance);
    // The jump held after the battle at its exit `tile`: a battle decided in this command
    // ([`decided_battles`]) gives it there, to a winner whose level-up does not wait; any other battle is
    // open, its mover on the entrance.
    let fought_on = |tile: TilePos| {
        if decided_battles(events).is_empty() {
            return jumped.is_empty() && stays;
        }
        match after.adventure().hero(hero) {
            None => jumped.is_empty() && lost_on_the_way(events, hero),
            Some(_) if after.level_up(player).is_some_and(|l| l.hero == hero) => {
                jumped.is_empty() && stays
            }
            Some(_) => jumped == [tile],
        }
    };
    let others = before.adventure().heroes().iter();
    let on = |tile: TilePos| others.clone().find(|h| h.id != hero && h.pos == tile);
    let exits = candidates(before, (player, hero), (entrance, object, &kind));
    let outcome = match kind {
        ObjectKind::Monolith {
            way: h3_adventure::MonolithWay::Exit,
            ..
        } => {
            prop_assert!(nowhere && jumped.is_empty() && fought.is_none() && stays);
            Jumped::Nowhere
        }
        ObjectKind::SubterraneanGate => match exits.first().map(|&pair| (pair, on(pair))) {
            None => {
                prop_assert!(nowhere && jumped.is_empty() && fought.is_none() && stays);
                Jumped::Nowhere
            }
            Some((_, Some(other))) if other.owner == player => {
                let met = after.meeting(player);
                prop_assert!(
                    met.is_some_and(|m| m.contains(&hero) && m.contains(&other.id)),
                    "{:?} met {:?}",
                    hero,
                    met
                );
                prop_assert!(!nowhere && jumped.is_empty() && fought.is_none() && stays);
                Jumped::Met
            }
            Some((_, Some(other))) => {
                prop_assert_eq!(fought, Some(other.id));
                prop_assert!(!nowhere && fought_on(other.pos), "{:?}", events);
                Jumped::Fought
            }
            Some((pair, None)) => {
                prop_assert_eq!(&jumped, &vec![pair]);
                prop_assert!(!nowhere && fought.is_none());
                Jumped::Arrived
            }
        },
        _ => {
            prop_assert!(!nowhere, "{:?} led nowhere", hero);
            if matches!(kind, ObjectKind::Whirlpool { .. }) {
                let details = before.hero(hero).unwrap();
                let protected = h3_heroes::whirlpool_protection(details, rules.core());
                let lost = events.iter().filter(|e| {
                    matches!(e, GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::WhirlpoolLoss { hero: h, .. }, ..
                    }) if *h == hero)
                });
                prop_assert_eq!(lost.count(), usize::from(!protected), "{:?}", hero);
            }
            if exits.is_empty() {
                prop_assert!(jumped.is_empty() && fought.is_none() && stays);
                Jumped::Nothing
            } else if let Some(other) = fought {
                let tile = before.adventure().hero(other).unwrap().pos;
                prop_assert!(
                    exits.contains(&tile),
                    "{:?} fought {:?} on {:?} off the candidates {:?} of {:?} {:?} by {:?}: {:?}",
                    hero,
                    other,
                    tile,
                    exits,
                    entrance,
                    kind,
                    command,
                    events
                );
                prop_assert!(fought_on(tile), "{:?}", events);
                Jumped::Fought
            } else {
                prop_assert_eq!(
                    jumped.len(),
                    1,
                    "{:?} of {:?} on {:?} {:?} by {:?}: {:?}",
                    hero,
                    exits,
                    entrance,
                    kind,
                    command,
                    events
                );
                prop_assert!(on(jumped[0]).is_none());
                Jumped::Arrived
            }
        }
    };
    Ok(Some((kind, outcome)))
}

/// What a teleporter's visit did ([`check_jumps`]; E08 T106b1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Jumped {
    /// Nothing at all: no candidate (ADV-TEL-004, ADV-TEL-006).
    Nothing,
    /// It led nowhere: a one-way exit, a gate without a pair.
    Nowhere,
    /// The hero arrived on the exit (ADV-TEL-007).
    Arrived,
    /// The hero met one of its team on a gate's pair (GAM-MET-001 amended).
    Met,
    /// The hero fought an enemy on the exit (GAM-BAT-004 amended), the jump held until its end
    /// (in the same command when it was decided at its start, GAM-BAT-018).
    Fought,
}

/// Every Whirlpool's loss a command made (E08 T106b1; ADV-TEL-006, increment 11's design note §8,
/// §14), read apart from the engine: the hero has no protection (HER-ADV-009); its army at the
/// visit (the army after the command with the loss given back: nothing after the loss changes it,
/// the jump or a battle's start at the exit; a move's or a revisit's before's army) loses in its
/// weakest stack, the least fight value × count, the first slot on a tie, all but `count /
/// divisor` (a lone stack keeping one at least), and the army is never empty. A battle decided in
/// the command ([`decided_battles`]) may come before the loss (the guard's of the Whirlpool's tile:
/// the army at the visit is then what it left) or after it (at the exit, which may end the hero: it
/// is then the before's, read of a move or a revisit without the first).
fn check_whirlpool_losses(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    command: &GameCommand,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let core = rules.core();
    let divisor = |state: &GameState, pos: TilePos| match teleporter_at(state, rules, pos) {
        Some((_, ObjectKind::Whirlpool { divisor })) => Some(divisor),
        _ => None,
    };
    let losses: Vec<(usize, HeroId, u8, CreatureTypeId, u32)> = (events.iter().enumerate())
        .filter_map(|(at, e)| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::WhirlpoolLoss {
                        hero,
                        slot,
                        creature,
                        count,
                    },
                ..
            }) => Some((at, hero, slot, creature, count)),
            _ => None,
        })
        .collect();
    let decided = decided_battles(events);
    let took_no_step = matches!(
        command,
        GameCommand::Adventure(AdventureCommand::Revisit { .. })
    );
    let from_before = took_no_step || as_move(command).is_some();
    for &(at, hero, slot, creature, count) in &losses {
        let fought_before = decided.iter().any(|d| d.0 < at);
        let fought_after = decided.iter().any(|d| d.0 > at);
        if fought_after && (fought_before || !from_before) {
            continue;
        }
        let at_visit = if fought_after { before } else { after };
        let details = at_visit.hero(hero).unwrap();
        prop_assert!(
            !h3_heroes::whirlpool_protection(details, core),
            "{:?}",
            hero
        );
        // The Whirlpool: the one the hero jumped from, else the one it stays on.
        let from = events.iter().find_map(|e| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroTeleported { hero: h, from, .. },
                ..
            }) if h == hero => from,
            _ => None,
        });
        let is = at_visit.adventure().hero(hero).unwrap();
        let stood = events[..at].iter().rev().find_map(|e| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroStepped { hero: h, to, .. },
                ..
            }) if h == hero => to,
            _ => None,
        });
        let on = if fought_after { stood } else { None };
        let divisor = divisor(before, from.or(on).unwrap_or(is.pos))
            .ok_or_else(|| fail(format!("{hero:?}'s loss off a Whirlpool")))?;
        prop_assert!(!is.army.is_empty(), "{:?}", is);
        let mut was = is.army.clone();
        match was.iter_mut().find(|s| s.slot == slot) {
            Some(stack) if fought_after => prop_assert_eq!(stack.creature, creature),
            Some(stack) => {
                prop_assert_eq!(stack.creature, creature);
                stack.count += count;
            }
            None => {
                let at = was.partition_point(|s| s.slot < slot);
                was.insert(
                    at,
                    h3_contracts::ArmyStack {
                        slot,
                        creature,
                        count,
                    },
                );
            }
        }
        let value = |s: &h3_contracts::ArmyStack| {
            let fight = core.creature(s.creature).map_or(0, |c| c.fight_value);
            (u64::from(fight) * u64::from(s.count), s.slot)
        };
        let weakest = was.iter().min_by_key(|s| value(s)).unwrap();
        prop_assert_eq!(weakest.slot, slot, "{:?}", was);
        let kept = weakest.count / divisor;
        let kept = if was.len() == 1 { kept.max(1) } else { kept };
        prop_assert_eq!(count, weakest.count - kept, "{:?}", was);
        if from_before && !fought_before {
            prop_assert_eq!(&was, &before.adventure().hero(hero).unwrap().army);
        }
    }
    Ok(())
}

/// Every `BuildBoat` (E08 T86b1; ADV-SHY-003, increment 9's design note §15): each one the actor
/// lists applies, builds the boat on its Shipyard's tile told as `BoatBuilt`, and pays the price;
/// a `BuildBoat` naming any other typed object, a Shipyard it may not build at among them, is
/// rejected with the state unchanged.
fn check_build_boat(
    state: &GameState,
    rules: &GameRuleset,
    actor: PlayerId,
    legal: &[GameCommand],
) -> Result<(), TestCaseError> {
    let map = state.adventure().map();
    for (i, o) in map.objects().iter().enumerate() {
        let Some(object_type) = o.object_type else {
            continue;
        };
        let command = GameCommand::Adventure(AdventureCommand::BuildBoat {
            object_type,
            anchor: o.anchor,
        });
        let mut probe = state.clone();
        let mut events = Vec::new();
        let result = apply(
            &mut probe,
            rules,
            Actor::Player(actor),
            command.clone(),
            &mut events,
        );
        unglance(&mut events);
        if !legal.contains(&command) {
            prop_assert!(result.is_err(), "unlisted {:?} accepted", command);
            prop_assert_eq!(&probe, state);
            prop_assert!(events.is_empty());
            continue;
        }
        prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", command, result);
        let tile = o.resolved.boat_tile().unwrap();
        let built = events.iter().any(|e| {
            matches!(e, GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::BoatBuilt { tile: t, .. },
                ..
            }) if *t == tile)
        });
        prop_assert!(built, "{:?}", events);
        prop_assert!(probe.adventure().is_empty_boat(tile));
        let Some(ObjectKind::Shipyard { price, .. }) =
            rules.adventure().object_type(object_type).map(|t| &t.kind)
        else {
            return Err(fail(format!("{command:?} listed for object {i}")));
        };
        let mut treasury = state.treasury(actor).unwrap().to_vec();
        for &(r, amount) in price {
            treasury[r.index()] -= amount;
        }
        prop_assert_eq!(probe.treasury(actor).unwrap(), &treasury[..]);
    }
    Ok(())
}

/// Every town command to probe in `state` (E09 T18b2b): for each town of the store and one past it,
/// in `TownId` order, a build of each building of its faction's record and one past it, in index
/// order, then (E09 T27) a recruitment at each of them, in the same order, then (E09 T38a2) a hire
/// of each tavern slot and one past them, then (E09 T49a2) its opening, (E09 T90b) its switch,
/// then (E09 T49b) a spell book's purchase, then (E09 T58a2) its market window, then (E09 T59a) a war machine's purchase
/// at each building selling one, at the first building and at one past the record, and its boat,
/// then (E09 T59b1) its University, (E09 T59b2) its transformations, (E09 T70) its upgrades, (E09
/// T79a) its Castle Gate to each town and one past them, then (E09 T28a) the three hero moves.
fn town_builds<'a>(
    state: &'a GameState,
    rules: &'a GameRuleset,
) -> impl Iterator<Item = (TownId, GameCommand)> + 'a {
    (0..=state.towns().len()).flat_map(move |place| {
        let town = town_id(place);
        let faction = state
            .towns()
            .get(town)
            .and_then(|record| rules.towns().town(record.faction()));
        let buildings = faction.map_or(0, |record| record.buildings.len());
        let ids = move || (0..=buildings).filter_map(BuildingId::from_index);
        let builds = ids().map(move |building| TownCommand::Build { town, building });
        let recruits = ids().map(move |building| TownCommand::Recruit { town, building });
        // E09 T38a2: the hires of its Tavern (TWN-TAV-003).
        let hires = (0..=2).map(move |slot| TownCommand::Hire { town, slot });
        // E09 T49a2: its opening (TWN-GLD-006); E09 T90b: then its switch (TWN-GLD-005).
        let open = [TownCommand::Open { town }, TownCommand::Switch { town }].into_iter();
        // E09 T49b: a spell book's purchase at its Mage Guild (TWN-GLD-007).
        let book = core::iter::once(TownCommand::BuySpellBook { town });
        // E09 T58a2: its market window (TWN-MKT-002).
        let market = core::iter::once(TownCommand::Market { town });
        // E09 T59a: its war machines (TWN-SMT-001: every building selling one, a building that
        // sells none, one the record lacks), then its boat (TWN-SHY-001).
        let sells = move |building: BuildingId| {
            faction
                .and_then(|record| record.building(building))
                .is_some_and(|b| b.war_machine.is_some())
        };
        let machines = ids()
            .filter(move |&b| b.index() == 0 || b.index() == buildings || sells(b))
            .map(move |building| TownCommand::BuyWarMachine { town, building });
        let boat = core::iter::once(TownCommand::BuildBoat { town });
        // E09 T59b1: its University for its visitor, its garrison hero, then a hero that is
        // neither (TWN-UNI-001: the student the town's, the visitor's opening listed first).
        let adventure = state.adventure();
        let students = [
            adventure.town_visitor(town),
            adventure.town_hero(town).map(|on| on.id),
        ];
        let stranger = adventure
            .heroes()
            .iter()
            .map(|on| on.id)
            .find(|&id| !students.contains(&Some(id)));
        let universities = students
            .into_iter()
            .flatten()
            .chain(stranger)
            .map(move |hero| TownCommand::University { town, hero });
        // E09 T59b2: its transformations (TWN-TRF-001): each army's slots that hold a stack, the
        // visitor's (any player's) first, then the upper bar's, then one past the army's slots.
        let most = rules.adventure().params().army_slots();
        let visiting = students[0]
            .and_then(|hero| adventure.hero(hero))
            .map_or(&[][..], |on| &on.army[..]);
        let slots = |army: &[h3_contracts::ArmyStack]| -> Vec<u8> {
            army.iter().map(|s| s.slot).chain([most]).collect()
        };
        let transforms = [
            (h3_towns::TownArmy::Visitor, slots(visiting)),
            (
                h3_towns::TownArmy::Garrison,
                slots(adventure.upper_bar(town)),
            ),
        ]
        .into_iter()
        .flat_map(move |(army, slots)| {
            slots
                .into_iter()
                .map(move |slot| TownCommand::Transform { town, army, slot })
        });
        // E09 T70: its upgrades (TWN-UPG-001): each army's slots that hold a stack, the visitor's
        // (any player's) first, then the upper bar's, then one past the army's slots; the target
        // the upgrade of the level whose base the stack's creature is in the town's faction's
        // record (whether its upgraded dwelling stands is `apply`'s to check), else the creature
        // itself (refused).
        let targeted = |army: &[h3_contracts::ArmyStack]| -> Vec<(u8, CreatureTypeId)> {
            army.iter()
                .map(|s| {
                    let level =
                        faction.and_then(|r| r.creatures.iter().find(|l| l.base() == s.creature));
                    (s.slot, level.and_then(|l| l.step(1)).unwrap_or(s.creature))
                })
                .chain([(most, CreatureTypeId::from_raw(0))])
                .collect()
        };
        let upgrades = [
            (h3_towns::TownArmy::Visitor, targeted(visiting)),
            (
                h3_towns::TownArmy::Garrison,
                targeted(adventure.upper_bar(town)),
            ),
        ]
        .into_iter()
        .flat_map(move |(army, slots)| {
            slots
                .into_iter()
                .map(move |(slot, target)| TownCommand::Upgrade {
                    town,
                    army,
                    slot,
                    target,
                })
        });
        // E09 T79a: its Castle Gate to each town and one past them (TWN-CGT-001: a target of the
        // actor's own that ever built the gate, its entrance free, not the source).
        let gates = (0..=state.towns().len()).map(move |place| TownCommand::CastleGate {
            town,
            target: town_id(place),
        });
        // E09 T28a: the hero moves between the town's bars (TWN-ROW-002 to -004).
        let rows = [
            TownHeroChange::Enter,
            TownHeroChange::Leave,
            TownHeroChange::Swap,
        ]
        .map(move |change| TownCommand::Heroes { town, change });
        builds
            .chain(recruits)
            .chain(hires)
            .chain(open)
            .chain(book)
            .chain(market)
            .chain(machines)
            .chain(boat)
            .chain(universities)
            .chain(transforms)
            .chain(upgrades)
            .chain(gates)
            .chain(rows)
            .map(move |command| (town, GameCommand::Town(command)))
    })
}

/// The town commands `player` may give in `state` by `apply`'s checks alone (E09 T18b2b;
/// TWN-BLD-001; since E09 T27 TWN-REC-001): of [`town_builds`], those a probe accepts, in that
/// order, as `legal_commands` must list them; since E09 T49a2 an opening only where the probe
/// changed the state (TWN-GLD-006: an opening that changes nothing is accepted but not listed),
/// since E09 T90b a switch so too (TWN-GLD-005);
/// since E09 T58a2 a market window only where the window the probe opened lists an answer but its
/// `Leave` (TWN-MKT-002, ADR-0017 point 6: [`trades::trade_answers`]' oracle of its listing);
/// since E09 T59b1 a University only where the one the probe opened lists an answer but its
/// `Leave` (TWN-UNI-001: a slot open for the student at a price the treasury pays).
fn accepted_builds(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<GameCommand> {
    town_builds(state, rules)
        .map(|(_, command)| command)
        .filter(|command| {
            let mut probe = state.clone();
            let actor = Actor::Player(player);
            // E09 T90b: a switch as an opening, kept only where it changed the state.
            let opening = matches!(
                command,
                GameCommand::Town(TownCommand::Open { .. } | TownCommand::Switch { .. })
            );
            let window = matches!(command, GameCommand::Town(TownCommand::Market { .. }));
            let university = matches!(command, GameCommand::Town(TownCommand::University { .. }));
            // E10 T4: an opening's change is its heroes' (a Vortex's mana, a guild's spells) and
            // its town's (the Vortex's flag), never the check's after it (the days without a
            // town it may set, GAM-END-002). E09 T71b: or the adventure's alone, the town's
            // Stables' points and week mark (TWN-STB-001; a building visited once's mark comes
            // with its gain).
            let changed = |probe: &GameState| {
                probe.heroes() != state.heroes()
                    || probe.towns() != state.towns()
                    || probe.adventure() != state.adventure()
            };
            apply(&mut probe, rules, actor, command.clone(), &mut NoopSink).is_ok()
                && (!opening || changed(&probe))
                && (!window
                    || trades::trade_answers(&probe, rules, player).is_some_and(|a| a.len() > 1))
                && (!university || university_answers(&probe, rules, player) > 1)
        })
        .collect()
}

/// The casts without a target `player` may make in `state` by `apply`'s checks alone
/// (GAM-SPL-001; E08 T144a1, decision 422): for each of its heroes in its list (GAM-HER-003), each
/// spell the adventure part binds cast without a target at some mastery (E09 T78: Town Portal's
/// below Advanced too) that the hero knows (`h3_heroes::available_spells`), in the part's order,
/// kept where a probe of the cast is accepted, as `legal_commands` must list them. A spell the
/// hero lacks is refused before anything else is read (`h3-game`'s tests).
fn accepted_casts(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<GameCommand> {
    let (adventure, part) = (state.adventure(), rules.adventure());
    let mut accepted = Vec::new();
    for hero in adventure.hero_list(player) {
        let known = state
            .hero(hero)
            .map(|d| h3_heroes::available_spells(d, rules.core()).unwrap_or_default())
            .unwrap_or_default();
        for &(spell, effect) in part.spells() {
            if !effect.untargeted() || !known.contains(&spell) {
                continue;
            }
            let command = GameCommand::Cast {
                hero,
                spell,
                target: None,
            };
            let mut probe = state.clone();
            let actor = Actor::Player(player);
            if apply(&mut probe, rules, actor, command.clone(), &mut NoopSink).is_ok() {
                accepted.push(command);
            }
        }
    }
    accepted
}

/// The targets at which `player` may cast `spell`, a spell with a target, by its hero `hero` in
/// `state` by `apply`'s checks alone (GAM-SPL-001; E08 T144a1, decision 422): none when the hero
/// does not know it (`h3_heroes::available_spells`), else each tile of the hero's level within
/// the parameters' `target_range` in row order whose probe is accepted, as `legal_cast_targets`
/// must give them; for Town Portal (E09 T78, TWN-TPT-002) each town's entrance on any level in
/// town order instead, whoever owns it.
fn accepted_targets(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (hero, spell): (HeroId, h3_content::SpellId),
) -> Vec<TilePos> {
    let adventure = state.adventure();
    let map = adventure.map();
    let (Some(on), Some(details)) = (adventure.hero(hero), state.hero(hero)) else {
        return Vec::new();
    };
    let known = h3_heroes::available_spells(details, rules.core()).unwrap_or_default();
    if !known.contains(&spell) {
        return Vec::new();
    }
    let [columns, rows] = rules
        .adventure()
        .params()
        .spells()
        .map_or([0, 0], |params| params.target_range);
    let tiles: Vec<TilePos> = if rules.adventure().adventure_spell(spell)
        == Some(h3_adventure::AdventureSpell::TownPortal)
    {
        (0..map.towns().len())
            .filter_map(|town| map.town_entrance(TownId::new(u16::try_from(town).unwrap())))
            .collect()
    } else {
        (0..map.height())
            .flat_map(|y| (0..map.width()).map(move |x| TilePos::new(x, y, on.pos.level)))
            .filter(|t| {
                t.x.abs_diff(on.pos.x) <= u16::from(columns)
                    && t.y.abs_diff(on.pos.y) <= u16::from(rows)
            })
            .collect()
    };
    tiles
        .into_iter()
        .filter(|&target| {
            let command = GameCommand::Cast {
                hero,
                spell,
                target: Some(target),
            };
            let mut probe = state.clone();
            apply(
                &mut probe,
                rules,
                Actor::Player(player),
                command,
                &mut NoopSink,
            )
            .is_ok()
        })
        .collect()
}

/// Every hero's targets of each spell with a target (E08 T144a1, decision 422) as
/// [`accepted_targets`] finds them for `player` while it may act (`ready`) and owns the hero,
/// none otherwise.
fn check_cast_targets(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    ready: bool,
) -> Result<(), TestCaseError> {
    let targeted = rules
        .adventure()
        .spells()
        .iter()
        .filter(|(_, e)| e.targets());
    for &(spell, _) in targeted {
        for on in state.adventure().heroes() {
            let queried = legal_cast_targets(state, rules, Actor::Player(player), (on.id, spell));
            let expected = if ready && on.owner == player {
                accepted_targets(state, rules, player, (on.id, spell))
            } else {
                Vec::new()
            };
            prop_assert_eq!(queried, expected, "{:?} {:?}", on.id, spell);
        }
    }
    Ok(())
}

/// What a town's recruitment at `building` opens by an independent reading of the town's record
/// (TWN-REC-001, -002; E09 T27, the town epic's design note §49): a standing dwelling's or horde's
/// index (the part's, E09 T91d1: `line − 1 + lines × step`; none for a base index whose upgraded
/// dwelling was ever built), a standing Portal's while it holds a creature.
fn recruited(
    state: &GameState,
    rules: &GameRuleset,
    (town, building): (TownId, BuildingId),
) -> Option<HireSeen> {
    let record = state.towns().get(town)?;
    let part = rules.towns().town(record.faction())?;
    let roles = &part.building(building)?.roles;
    if !record.standing(part).contains(building) {
        return None;
    }
    if roles.portal {
        return record.portal().map(|_| HireSeen::Portal { town });
    }
    let (level, step) = match (roles.dwelling, roles.horde) {
        (Some(d), _) => (d.line, d.step),
        (None, Some(h)) => (h.line, h.step),
        (None, None) => return None,
    };
    let upgraded = step != 0;
    let moved = record.built().iter().any(|b| {
        part.building(b)
            .and_then(|b| b.roles.dwelling)
            .is_some_and(|d| d.line == level && d.step != 0)
    });
    let index = rules.towns().index_of(level, step)?;
    (upgraded || !moved).then(|| HireSeen::Town {
        town,
        index: u8::try_from(index).unwrap(),
    })
}

/// Every town build (E09 T18b2b; TWN-BLD-001, the town epic's design note §29, §32): each one the
/// actor lists applies, builds its building with what it brings and the day's mark (TWN-BLD-004,
/// -005), told as `TownBuilt`, and pays its price (TWN-BLD-006), and the owner's hall
/// (`GameState::town_offer`) offers it as payable; a build of any other town or building
/// ([`town_builds`]) is rejected with the state unchanged; the offer is the owner's alone and
/// its payable set the town's listed builds.
/// A listed hero move `change` at `town` by `actor` from `state` to `after` (TWN-ROW-002 to -004;
/// E09 T28a): `Enter` makes the actor's visitor the garrison hero with its army and the town's
/// garrison's creatures, the garrison empty; `Leave` makes the actor's garrison hero the visitor
/// with its army; `Swap` changes the two; each record kept but its army (`Enter`) and its tile.
fn check_town_heroes(
    state: &GameState,
    after: &GameState,
    actor: PlayerId,
    (town, change): (TownId, TownHeroChange),
) -> Result<(), TestCaseError> {
    let (was, now) = (state.adventure(), after.adventure());
    let visitor = |a: &AdventureState| a.town_visitor(town).and_then(|id| a.hero(id)).cloned();
    let held = |a: &AdventureState| a.town_hero(town).cloned();
    let (visiting, holding) = (visitor(was), held(was));
    let index = was.map().town_object(town).unwrap();
    prop_assert_eq!(was.owner(index), Some(actor));
    match change {
        TownHeroChange::Enter => {
            let hero = visiting.ok_or_else(|| fail("Enter without a visitor".into()))?;
            prop_assert_eq!(hero.owner, actor);
            prop_assert!(holding.is_none());
            let entered = held(now).ok_or_else(|| fail("Enter left no garrison hero".into()))?;
            prop_assert_eq!(entered.id, hero.id);
            prop_assert_eq!(
                (
                    entered.movement,
                    entered.max_movement,
                    entered.formation,
                    entered.tactics
                ),
                (
                    hero.movement,
                    hero.max_movement,
                    hero.formation,
                    hero.tactics
                )
            );
            // Every creature of the two armies, by kind, in the garrison hero's.
            let mut creatures: Vec<(CreatureTypeId, u64)> = Vec::new();
            let garrison = was.town_garrison(index).unwrap_or_default();
            for s in hero.army.iter().chain(garrison) {
                match creatures.iter_mut().find(|(c, _)| *c == s.creature) {
                    Some((_, n)) => *n += u64::from(s.count),
                    None => creatures.push((s.creature, u64::from(s.count))),
                }
            }
            for (creature, n) in creatures {
                let joined: u64 = entered
                    .army
                    .iter()
                    .filter(|s| s.creature == creature)
                    .map(|s| u64::from(s.count))
                    .sum();
                prop_assert_eq!(joined, n, "{:?}", creature);
            }
            prop_assert!(now.hero(hero.id).is_none());
            prop_assert_eq!(now.town_garrison(index), Some(&[][..]));
        }
        TownHeroChange::Leave => {
            let hero = holding.ok_or_else(|| fail("Leave without a garrison hero".into()))?;
            prop_assert!(visiting.is_none());
            prop_assert!(held(now).is_none());
            let out = visitor(now).ok_or_else(|| fail("Leave left no visitor".into()))?;
            prop_assert_eq!(
                (out.id, &out.army, out.movement),
                (hero.id, &hero.army, hero.movement)
            );
        }
        TownHeroChange::Swap => {
            let (hero, other) = visiting.zip(holding).ok_or_else(|| fail("Swap".into()))?;
            prop_assert_eq!(hero.owner, actor);
            let (entered, out) = held(now)
                .zip(visitor(now))
                .ok_or_else(|| fail("Swap".into()))?;
            prop_assert_eq!((entered.id, &entered.army), (hero.id, &hero.army));
            prop_assert_eq!((out.id, &out.army), (other.id, &other.army));
        }
    }
    Ok(())
}

/// A map Tavern's answers `player` may give in `state` (GAM-DEC-010; E09 T40b): of the hires of
/// each tavern slot and one past them, those `apply` accepts, in slot order, then `Close`, as
/// `legal_commands` must list them.
fn tavern_answers(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<GameCommand> {
    (0..=2)
        .map(|slot| GameCommand::Answer(Answer::Tavern(TavernAnswer::Hire { slot })))
        .filter(|command| {
            let mut probe = state.clone();
            let actor = Actor::Player(player);
            apply(&mut probe, rules, actor, command.clone(), &mut NoopSink).is_ok()
        })
        .chain(core::iter::once(GameCommand::Answer(Answer::Tavern(
            TavernAnswer::Close,
        ))))
        .collect()
}

/// A map Tavern's answers (GAM-DEC-010; E09 T40b, the town epic's design note §66, §78): each
/// one the actor lists applies; a hire places the slot's hero, as its owner's view showed it, on
/// the Tavern's visitable tile (free before), within the part's most heroes, pays the part's
/// price, is told as `HeroHired` with its slot and tile and closes the decision, the visitor where
/// it stood; `Close` closes it and changes no hero; a hire of a slot not listed is rejected with
/// the state unchanged and the decision open.
fn check_map_hire(
    state: &GameState,
    rules: &GameRuleset,
    actor: PlayerId,
    legal: &[GameCommand],
) -> Result<(), TestCaseError> {
    let visit = *state.tavern(actor).unwrap();
    let params = rules.towns().params().unwrap();
    let seen = observe(state, rules, Viewer::Player(actor));
    let was = state.adventure();
    let own = |a: &AdventureState| a.heroes().iter().filter(|h| h.owner == actor).count();
    for slot in 0..=2u8 {
        let command = GameCommand::Answer(Answer::Tavern(TavernAnswer::Hire { slot }));
        let mut probe = state.clone();
        let mut events = Vec::new();
        let result = apply(
            &mut probe,
            rules,
            Actor::Player(actor),
            command.clone(),
            &mut events,
        );
        unglance(&mut events);
        if !legal.contains(&command) {
            prop_assert!(result.is_err(), "unlisted {:?} applied", command);
            prop_assert_eq!(probe.state_hash(), state.state_hash());
            prop_assert!(probe.tavern(actor).is_some());
            continue;
        }
        prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", command, result);
        let view = seen.tavern.get(usize::from(slot)).cloned().flatten();
        let view = view.ok_or_else(|| fail(format!("hire of {slot}: no hero in the view")))?;
        let now = probe.adventure();
        prop_assert!(was.tile_free(visit.entrance));
        prop_assert!(own(was) < usize::from(params.most_heroes));
        prop_assert_eq!(own(now), own(was) + 1);
        let id = view.hero.id;
        prop_assert!(was.hero(id).is_none() && was.town_heroes().iter().all(|(_, h)| h.id != id));
        let hired = now
            .hero(id)
            .ok_or_else(|| fail(format!("{id:?} not on the map")))?;
        prop_assert_eq!(
            (hired.owner, hired.pos, &hired.army),
            (actor, visit.entrance, &view.army)
        );
        prop_assert_eq!(
            (hired.formation, hired.tactics),
            (view.hero.formation, view.hero.tactics)
        );
        let at = |a: &AdventureState| a.hero(visit.hero).map(|h| h.pos);
        prop_assert_eq!(at(now), at(was));
        let mut treasury = state.treasury(actor).unwrap().to_vec();
        for &(r, amount) in &params.hire_price {
            treasury[r.index()] -= amount;
        }
        prop_assert_eq!(probe.treasury(actor).unwrap(), &treasury[..]);
        let told = events.iter().any(|e| {
            matches!(*e, GameEvent::HeroHired { player, hero, slot: Some(s), pos, .. }
                if player == actor && hero == id && s == slot && pos == visit.entrance)
        });
        prop_assert!(told, "{:?}", events);
        prop_assert!(probe.tavern(actor).is_none());
        let closed = GameEvent::DecisionClosed { player: actor };
        prop_assert!(events.contains(&closed), "{:?}", events);
    }
    let mut probe = state.clone();
    let mut events = Vec::new();
    let close = GameCommand::Answer(Answer::Tavern(TavernAnswer::Close));
    let result = apply(&mut probe, rules, Actor::Player(actor), close, &mut events);
    unglance(&mut events);
    prop_assert!(result.is_ok(), "Close rejected: {:?}", result);
    prop_assert!(probe.tavern(actor).is_none());
    prop_assert_eq!(probe.adventure().heroes(), was.heroes());
    prop_assert_eq!(probe.treasury(actor), state.treasury(actor));
    Ok(())
}

/// A listed opening of `actor`'s `town` (E09 T49a2; TWN-GLD-006, design note §90), from `state`
/// to `after`, by an independent reading: the town is the actor's and the opening changed the
/// state (a listed opening changes something); of its garrison hero, then its visitor, the first
/// that [`h3_towns::vortex`] raises holds its points, the week flag then cleared, the others'
/// points unchanged; each hero's spells grown by [`h3_towns::teaches`]' in their order (the
/// learning reads no spell points); (E09 T71b, T67a's visit) each hero without the week mark of
/// the Stables standing there takes it and its points, each without the town's mark of the
/// building visited once standing there takes it and its gain (a primary skill at most the
/// maximum, or the experience by its Learning); the town's record but the flag, the heroes on the
/// map and the garrison heroes' records but the Stables' points, and the treasury unchanged.
fn check_town_open(
    (state, after): (&GameState, &GameState),
    rules: &GameRuleset,
    actor: PlayerId,
    town: TownId,
) -> Result<(), TestCaseError> {
    let was = state.adventure();
    let index = was.map().town_object(town).unwrap();
    prop_assert_eq!(was.owner(index), Some(actor));
    prop_assert!(
        after != state,
        "a listed opening of {:?} changed nothing",
        town
    );
    let (core, part) = (rules.core(), rules.towns());
    let record = state.towns().get(town).unwrap();
    let statics = state.towns().town_static(town).unwrap();
    let garrison = was.town_hero(town).map(|h| h.id);
    // E09 T71b (TWN-STB-001, TWN-ONC-001; T67a's visit, met by the hero towns): each hero then
    // visits the town's buildings, the Stables' points (the adventure part's Stables, the first
    // of its kind) to a hero without their week mark, the building visited once's gain to a hero
    // without the town's mark.
    let stands = h3_towns::building_visit(record, part);
    let stables = (rules.adventure().object_types().iter()).find_map(|ty| match ty.kind {
        ObjectKind::Stables { points, .. } => Some(points),
        _ => None,
    });
    let mut moved = Vec::new();
    let mut taken = false;
    for hero in garrison.into_iter().chain(was.town_visitor(town)) {
        let details = state.hero(hero).unwrap();
        let points = (!taken)
            .then(|| h3_towns::vortex(record, part, core, details))
            .flatten();
        taken |= points.is_some();
        let mut spells = details.spells.clone();
        spells.extend(h3_towns::teaches(record, statics, part, core, details));
        let now = after.hero(hero).unwrap();
        prop_assert_eq!(now.mana, points.unwrap_or(details.mana), "{:?}", hero);
        prop_assert_eq!(&now.spells, &spells, "{:?}", hero);
        let stabled = stands.stables && was.takes_town_stables(rules.adventure(), hero);
        let gain = stands.once.filter(|_| !was.holds_town_mark(town, hero));
        if stabled {
            moved.push((hero, stables.unwrap_or(0)));
        }
        prop_assert!(
            !stabled
                || !after
                    .adventure()
                    .takes_town_stables(rules.adventure(), hero)
        );
        prop_assert!(stands.once.is_none() || after.adventure().holds_town_mark(town, hero));
        match gain {
            // At most the core's maximum (ADV-QUIRK-13's fix); no level from a skill.
            Some(h3_towns::VisitGain::Primary(primary)) => {
                let max = core.hero_params().map_or(0, |params| params.primary_max);
                let mut expected = details.primary;
                let at = &mut expected[primary.skill.index()];
                *at = at.saturating_add(primary.amount).min(max.max(*at));
                prop_assert_eq!(now.primary, expected, "{:?}", hero);
                prop_assert_eq!(now.experience, details.experience, "{:?}", hero);
            }
            // The experience times the Learning, or less under the scenario's level limit
            // (HER-EXP-003); its levels are the progression's oracles'.
            Some(h3_towns::VisitGain::Experience(amount)) => {
                let gained = h3_heroes::learning_experience(details, core, amount);
                let most = details.experience.saturating_add(gained);
                prop_assert!(
                    (details.experience..=most).contains(&now.experience),
                    "{:?}: {} after {} and {}",
                    hero,
                    now.experience,
                    details.experience,
                    gained
                );
            }
            None => {
                prop_assert_eq!(now.primary, details.primary, "{:?}", hero);
                prop_assert_eq!(now.experience, details.experience, "{:?}", hero);
            }
        }
    }
    let expected = record.with_vortex(record.vortex() && !taken);
    prop_assert_eq!(after.towns().get(town), Some(&expected));
    // The heroes on the map and in the garrisons as they were but the Stables' points, added to
    // the points left and the day's maximum, saturating.
    let raised = |on: &h3_adventure::HeroOnMap| {
        let mut on = on.clone();
        if let Some(&(_, points)) = moved.iter().find(|(hero, _)| *hero == on.id) {
            on.movement = on.movement.saturating_add(points);
            on.max_movement = on.max_movement.saturating_add(points);
        }
        on
    };
    let now = after.adventure();
    let heroes: Vec<_> = was.heroes().iter().map(raised).collect();
    prop_assert_eq!(now.heroes(), &heroes[..]);
    let garrisons: Vec<_> = (was.town_heroes().iter())
        .map(|(t, on)| (*t, raised(on)))
        .collect();
    prop_assert_eq!(now.town_heroes(), &garrisons[..]);
    prop_assert_eq!(after.treasury(actor), state.treasury(actor));
    Ok(())
}

/// A listed switch to `actor`'s `town` (E09 T90b; TWN-GLD-005, design note §168.3), from `state`
/// to `after`, by an independent reading: the town is the actor's, a visitor stands there and the
/// switch changed the state (a listed switch changes something); its visitor's and its garrison
/// hero's spells grown by [`h3_towns::teaches`]' in their order, every other field of their
/// details unchanged (no Mana Vortex, no building visited once's gain); the town's record (the
/// Vortex's flag), the heroes on the map and in the garrisons (no Stables' points), the
/// adventure's marks and the treasury unchanged.
fn check_town_switch(
    (state, after): (&GameState, &GameState),
    rules: &GameRuleset,
    actor: PlayerId,
    town: TownId,
) -> Result<(), TestCaseError> {
    let was = state.adventure();
    let index = was.map().town_object(town).unwrap();
    prop_assert_eq!(was.owner(index), Some(actor));
    prop_assert!(
        was.town_visitor(town).is_some(),
        "a listed switch of {:?} without a visitor",
        town
    );
    prop_assert!(
        after != state,
        "a listed switch of {:?} changed nothing",
        town
    );
    let (core, part) = (rules.core(), rules.towns());
    let record = state.towns().get(town).unwrap();
    let statics = state.towns().town_static(town).unwrap();
    let garrison = was.town_hero(town).map(|h| h.id);
    let learners = [was.town_visitor(town), garrison];
    prop_assert_eq!(after.heroes().len(), state.heroes().len());
    let ids = (0..=u16::MAX).map(HeroId::new);
    for ((then, now), id) in state.heroes().iter().zip(after.heroes()).zip(ids) {
        let mut expected = h3_heroes::HeroDetails::clone(then);
        if learners.contains(&Some(id)) {
            let taught = h3_towns::teaches(record, statics, part, core, then);
            expected.spells.extend(taught);
        }
        prop_assert_eq!(&**now, &expected, "{:?}", id);
    }
    prop_assert_eq!(after.towns(), state.towns());
    prop_assert_eq!(after.adventure(), was);
    prop_assert_eq!(after.treasury(actor), state.treasury(actor));
    Ok(())
}

/// A listed spell book's purchase at `actor`'s `town` (E09 T49b; TWN-GLD-007, design note §91),
/// from `state` to `after`, by an independent reading: the town is the actor's and a Mage Guild
/// stands there (its guild level above 0); its visitor, else its garrison hero, wore no spell
/// book (no worn artifact with the `spell_book` effect) and wears the ruleset's first one after,
/// its other artifacts unchanged; each of the town's heroes' spells grown by
/// [`h3_towns::teaches`]' in their order, read after the book; the part's price paid; the town's
/// record and every hero's spell points unchanged.
fn check_town_book(
    (state, after): (&GameState, &GameState),
    rules: &GameRuleset,
    actor: PlayerId,
    town: TownId,
) -> Result<(), TestCaseError> {
    let was = state.adventure();
    let index = was.map().town_object(town).unwrap();
    prop_assert_eq!(was.owner(index), Some(actor));
    let (core, part) = (rules.core(), rules.towns());
    let record = state.towns().get(town).unwrap();
    let statics = state.towns().town_static(town).unwrap();
    prop_assert!(
        h3_towns::guild_level(record, part) > 0,
        "no guild in {:?}",
        town
    );
    let is_book = |item: &Option<h3_heroes::ArtifactInstance>| {
        item.and_then(|item| core.artifact(item.artifact))
            .is_some_and(|a| a.effects.contains(&HeroEffect::SpellBook))
    };
    let book = (0_u16..)
        .zip(core.artifacts())
        .find(|(_, a)| a.effects.contains(&HeroEffect::SpellBook))
        .map(|(raw, _)| ArtifactTypeId::from_raw(raw))
        .unwrap();
    let garrison = was.town_hero(town).map(|h| h.id);
    let visitor = was.town_visitor(town);
    let buyer = visitor.or(garrison).unwrap();
    for hero in visitor.into_iter().chain(garrison) {
        let mut details = state.hero(hero).unwrap().clone();
        if hero == buyer {
            prop_assert!(!details.worn.iter().any(is_book), "{:?} had a book", hero);
            let add = HeroChange::AddArtifact(book.into());
            h3_heroes::apply_change(&mut details, core, add);
            prop_assert!(
                details.worn.iter().any(is_book),
                "{:?}'s book not worn",
                hero
            );
        }
        let mut spells = details.spells.clone();
        spells.extend(h3_towns::teaches(record, statics, part, core, &details));
        let now = after.hero(hero).unwrap();
        prop_assert_eq!(&now.worn, &details.worn, "{:?}", hero);
        prop_assert_eq!(&now.backpack, &details.backpack, "{:?}", hero);
        prop_assert_eq!(&now.spells, &spells, "{:?}", hero);
        prop_assert_eq!(now.mana, details.mana, "{:?}", hero);
    }
    prop_assert_eq!(after.towns().get(town), Some(record));
    let mut treasury = state.treasury(actor).unwrap().to_vec();
    for &(r, amount) in &part.params().unwrap().spell_book_price {
        treasury[r.index()] -= amount;
    }
    prop_assert_eq!(after.treasury(actor).unwrap(), &treasury[..]);
    Ok(())
}

/// A listed war machine's purchase at `building` of `actor`'s `town` (E09 T59a; TWN-SMT-001, design
/// note §110), from `state` to `after`, by an independent reading: the town is the actor's and the
/// building stands there selling a war machine (its record's `war_machine`); the buyer is the
/// actor's visitor, else with `TWN-QUIRK-15`'s flag off its garrison hero; it held no such artifact,
/// worn or carried, and holds it after, every other detail of its unchanged; the price of the
/// machine's creature paid, each resource as itself (`TWN-QUIRK-22`); every other hero, the town's
/// record and the adventure unchanged.
fn check_town_machine(
    (state, after): (&GameState, &GameState),
    rules: &GameRuleset,
    actor: PlayerId,
    (town, building): (TownId, BuildingId),
) -> Result<(), TestCaseError> {
    let was = state.adventure();
    let index = was.map().town_object(town).unwrap();
    prop_assert_eq!(was.owner(index), Some(actor));
    let (core, part) = (rules.core(), rules.towns());
    let record = state.towns().get(town).unwrap();
    let faction = part.town(record.faction()).unwrap();
    prop_assert!(
        record.standing(faction).contains(building),
        "{:?} not standing in {:?}",
        building,
        town
    );
    let artifact = faction.building(building).and_then(|b| b.war_machine);
    let artifact = artifact.ok_or_else(|| fail(format!("{building:?} sells none")))?;
    let creature = core.artifact(artifact).and_then(|a| a.war_machine).unwrap();
    let price = &core.creature(creature).unwrap().cost;
    let own =
        |hero: Option<HeroId>| hero.filter(|&h| was.hero(h).is_some_and(|on| on.owner == actor));
    let visitor = own(was.town_visitor(town));
    let garrison = was
        .town_hero(town)
        .filter(|on| on.owner == actor)
        .map(|on| on.id);
    let buyer = if core.quirks().is_enabled(h3_content::VISITOR_ONLY_TRADES) {
        visitor
    } else {
        visitor.or(garrison)
    };
    let buyer = buyer.ok_or_else(|| fail(format!("no buyer at {town:?}")))?;
    let mut details = state.hero(buyer).unwrap().clone();
    let held = details
        .worn
        .iter()
        .flatten()
        .chain(&details.backpack)
        .any(|item| item.artifact == artifact);
    prop_assert!(!held, "{:?} held {:?}", buyer, artifact);
    h3_heroes::apply_change(&mut details, core, HeroChange::AddArtifact(artifact.into()));
    prop_assert!(
        details
            .worn
            .iter()
            .flatten()
            .any(|item| item.artifact == artifact),
        "{:?} not worn",
        artifact
    );
    prop_assert_eq!(after.hero(buyer), Some(&details));
    let others = state.heroes().iter().zip(after.heroes()).enumerate();
    for (_, (then, now)) in others.filter(|&(i, _)| i != usize::from(buyer.raw())) {
        prop_assert_eq!(then, now);
    }
    prop_assert_eq!(after.towns().get(town), Some(record));
    prop_assert_eq!(after.adventure(), was);
    let mut treasury = state.treasury(actor).unwrap().to_vec();
    for &(r, amount) in price {
        treasury[r.index()] -= amount;
    }
    prop_assert_eq!(after.treasury(actor).unwrap(), &treasury[..]);
    Ok(())
}

/// A listed boat at `actor`'s `town` (E09 T59a; TWN-SHY-001, design note §111), from `state` to
/// `after`, by an independent reading: the town is the actor's, a building of role `shipyard`
/// stands there, and its spot (TWN-SET-011) held no empty boat and no hero (`TWN-QUIRK-19`); after,
/// one more boat, empty, of the part's type, on the spot, facing 2, the actor's, without a captain,
/// every other boat and every hero as they were; the part's price paid; the towns unchanged.
fn check_town_boat(
    (state, after): (&GameState, &GameState),
    rules: &GameRuleset,
    actor: PlayerId,
    town: TownId,
) -> Result<(), TestCaseError> {
    let was = state.adventure();
    let index = was.map().town_object(town).unwrap();
    prop_assert_eq!(was.owner(index), Some(actor));
    let part = rules.towns();
    let record = state.towns().get(town).unwrap();
    let faction = part.town(record.faction()).unwrap();
    let standing = record.standing(faction);
    prop_assert!(
        standing
            .iter()
            .any(|b| faction.building(b).is_some_and(|b| b.roles.shipyard)),
        "no Shipyard in {:?}",
        town
    );
    let spot = was.map().town_boat_spot(town).unwrap();
    prop_assert!(!was.is_empty_boat(spot));
    prop_assert!(was.heroes().iter().all(|on| on.pos != spot));
    let now = after.adventure();
    let boats: Vec<_> = now.boats().collect();
    let before: Vec<_> = was.boats().collect();
    prop_assert_eq!(boats.len(), before.len() + 1);
    prop_assert_eq!(&boats[..before.len()], &before[..]);
    let params = part.params().unwrap();
    let launched = h3_adventure::Boat {
        tile: spot,
        kind: params.boat_type,
        facing: 2,
        owner: Some(actor),
        captain: None,
        aboard: false,
        gone: false,
    };
    prop_assert_eq!(boats[before.len()].1, &launched);
    prop_assert!(now.is_empty_boat(spot));
    prop_assert_eq!(now.heroes(), was.heroes());
    prop_assert_eq!(now.town_heroes(), was.town_heroes());
    prop_assert_eq!(after.towns(), state.towns());
    prop_assert_eq!(after.heroes(), state.heroes());
    let mut treasury = state.treasury(actor).unwrap().to_vec();
    for &(r, amount) in &params.boat_price {
        treasury[r.index()] -= amount;
    }
    prop_assert_eq!(after.treasury(actor).unwrap(), &treasury[..]);
    Ok(())
}

/// A listed Castle Gate of `actor`'s from `town` to `target` (E09 T79a; TWN-CGT-001), read
/// independently of `h3_game`: the source a town of the actor's team standing a building of role
/// `castle_gate`, its visitor the actor's own or (`TWN-QUIRK-29`'s flag on) an ally's at the
/// actor's own town; the target another town of the actor's own that ever built one, no hero on
/// its entrance; after it the visitor on the target's entrance, told as its `HeroTeleported`,
/// none of its points spent, every other hero where it was and the treasury as it was (free; the
/// visit's gains are `h3_game`'s tests'). Since E09 T89b1 (TWN-CGT-002, `TWN-QUIRK-38`): a player
/// that is not human jumping its own visitor with AI-QUIRK-1's flag on spends the town part's
/// `castle_gate_computer_points`, at least 0, its day's maximum kept, and makes no visit (the
/// target's once-mark as it was).
fn check_town_gate(
    (state, after): (&GameState, &GameState),
    rules: &GameRuleset,
    actor: PlayerId,
    (town, target): (TownId, TownId),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let part = rules.towns();
    let was = state.adventure();
    let owner = |town: TownId| was.map().town_object(town).and_then(|i| was.owner(i));
    let gate = |town: TownId, standing: bool| {
        state.towns().get(town).is_some_and(|record| {
            let faction = part.town(record.faction()).unwrap();
            let set = if standing {
                record.standing(faction)
            } else {
                record.built()
            };
            set.iter()
                .any(|b| faction.building(b).is_some_and(|b| b.roles.castle_gate))
        })
    };
    prop_assert!(owner(town).is_some_and(|o| was.allied(o, actor)));
    prop_assert!(gate(town, true), "no Castle Gate in {:?}", town);
    prop_assert!(target != town);
    prop_assert_eq!(owner(target), Some(actor));
    prop_assert!(
        gate(target, false),
        "no Castle Gate ever built in {:?}",
        target
    );
    let (from, to) = (
        was.map().town_entrance(town).unwrap(),
        was.map().town_entrance(target).unwrap(),
    );
    prop_assert!(was.heroes().iter().all(|on| on.pos != to));
    let hero = was.heroes().iter().find(|on| on.pos == from).unwrap();
    let any = rules
        .core()
        .quirks()
        .is_enabled(h3_content::CASTLE_GATE_ANY_VISITOR);
    prop_assert!(hero.owner == actor || (any && owner(town) == Some(actor)));
    let now = after.adventure();
    let moved = now.hero(hero.id).unwrap();
    prop_assert_eq!(moved.pos, to);
    let computer = state.human(actor) == Some(false)
        && hero.owner == actor
        && (rules.core().quirks()).is_enabled(h3_content::ORIGINAL_COMPUTER_SLIPS);
    if computer {
        // The original computer's form: the part's points, no arrival (no visit, no mark).
        let points = part.params().map_or(0, |p| p.castle_gate_computer_points);
        prop_assert_eq!(moved.movement, hero.movement.saturating_sub(points));
        prop_assert_eq!(moved.max_movement, hero.max_movement);
        prop_assert_eq!(
            now.holds_town_mark(target, hero.id),
            was.holds_town_mark(target, hero.id)
        );
    } else {
        // Free: nothing spent (the target's Stables may add, TWN-STB-001).
        prop_assert!(moved.movement >= hero.movement);
    }
    for on in was.heroes().iter().filter(|on| on.id != hero.id) {
        prop_assert_eq!(now.hero(on.id).map(|h| h.pos), Some(on.pos));
    }
    let teleported = events.iter().any(|e| {
        matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::HeroTeleported { hero: h, from: f, to: t, .. },
            ..
        }) if *h == hero.id && *f == Some(from) && *t == Some(to))
    });
    prop_assert!(teleported, "{:?}", events);
    prop_assert_eq!(after.treasury(actor), state.treasury(actor));
    Ok(())
}

/// A listed hire of `actor`'s tavern slot `slot` at `town` (E09 T38a2; TWN-TAV-003), from
/// `state` to `after`, by an independent reading: the slot's hero in the actor's tavern view
/// before stands on the town's entrance after as its visitor, the actor's, with the view's army,
/// formation and tactics flag; no hero stood there and the actor had fewer heroes on the map than
/// the part's most; the part's price paid; `HeroHired` of the slot told; the town's record
/// unchanged.
fn check_town_hire(
    (state, after): (&GameState, &GameState),
    rules: &GameRuleset,
    actor: PlayerId,
    (town, slot): (TownId, u8),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let seen = observe(state, rules, Viewer::Player(actor));
    let view = seen.tavern.get(usize::from(slot)).cloned().flatten();
    let view = view.ok_or_else(|| fail(format!("hire of {slot}: no hero in the view")))?;
    let (was, now) = (state.adventure(), after.adventure());
    let index = was.map().town_object(town).unwrap();
    prop_assert_eq!(was.owner(index), Some(actor));
    let entrance = was.map().town_entrance(town).unwrap();
    prop_assert!(was.heroes().iter().all(|h| h.pos != entrance));
    let params = rules.towns().params().unwrap();
    let own = |a: &AdventureState| a.heroes().iter().filter(|h| h.owner == actor).count();
    prop_assert!(own(was) < usize::from(params.most_heroes));
    prop_assert_eq!(own(now), own(was) + 1);
    let id = view.hero.id;
    prop_assert!(was.hero(id).is_none() && was.town_heroes().iter().all(|(_, h)| h.id != id));
    let hired = now
        .hero(id)
        .ok_or_else(|| fail(format!("{id:?} not on the map")))?;
    prop_assert_eq!(
        (hired.owner, hired.pos, &hired.army),
        (actor, entrance, &view.army)
    );
    prop_assert_eq!(
        (hired.formation, hired.tactics),
        (view.hero.formation, view.hero.tactics)
    );
    prop_assert_eq!(now.town_visitor(town), Some(id));
    let mut treasury = state.treasury(actor).unwrap().to_vec();
    for &(r, amount) in &params.hire_price {
        treasury[r.index()] -= amount;
    }
    prop_assert_eq!(after.treasury(actor).unwrap(), &treasury[..]);
    let told = events.iter().any(|e| {
        matches!(*e, GameEvent::HeroHired { player, hero, slot: Some(s), pos, .. }
            if player == actor && hero == id && s == slot && pos == entrance)
    });
    prop_assert!(told, "{:?}", events);
    // E09 T49a1: the hire's Mana Vortex (TWN-GLD-009) to the hired hero alone, which clears the
    // town's week flag; the town's record unchanged else.
    let vortex = events.iter().any(|e| {
        matches!(*e, GameEvent::HeroChanged { hero, change: HeroChange::SetSpellPoints(_), .. }
            if hero == id)
    });
    let expected = state
        .towns()
        .get(town)
        .map(|record| record.with_vortex(record.vortex() && !vortex));
    prop_assert_eq!(after.towns().get(town), expected.as_ref());
    Ok(())
}

/// An accepted market window of `actor` at its `town`, from `state` to `probe` with `events` (E09
/// T58a2; TWN-MKT-002, GAM-DEC-011), by an independent reading of the town's heroes: told to the
/// actor alone as `MarketOpened` naming the town and the window's hero (the actor's visitor of the
/// town; with `TWN-QUIRK-15`'s flag off else its garrison hero; else none), the actor's open visit
/// the same, nothing else changed; the window lists an answer but its `Leave`
/// ([`trades::trade_answers`]) exactly when the command is `listed`.
fn check_town_market(
    (state, probe): (&GameState, &GameState),
    rules: &GameRuleset,
    (actor, town): (PlayerId, TownId),
    events: &[GameEvent],
    listed: bool,
) -> Result<(), TestCaseError> {
    let adventure = state.adventure();
    let visitor = adventure
        .town_visitor(town)
        .filter(|&h| adventure.hero(h).is_some_and(|on| on.owner == actor));
    let garrison = adventure
        .town_hero(town)
        .filter(|on| on.owner == actor)
        .map(|on| on.id);
    let visitor_only = rules
        .core()
        .quirks()
        .is_enabled(h3_content::VISITOR_ONLY_TRADES);
    let hero = if visitor_only {
        visitor
    } else {
        visitor.or(garrison)
    };
    let opened = GameEvent::MarketOpened {
        player: actor,
        hero,
        place: MarketSeen::Town(town),
    };
    prop_assert_eq!(events, &[opened][..]);
    let visit = h3_game::MarketVisit {
        hero,
        place: h3_game::MarketPlace::Town(town),
    };
    prop_assert_eq!(probe.market(actor), Some(&visit));
    prop_assert_eq!(probe.towns().get(town), state.towns().get(town));
    prop_assert_eq!(probe.treasury(actor), state.treasury(actor));
    prop_assert_eq!(probe.adventure(), state.adventure());
    let answers = trades::trade_answers(probe, rules, actor).unwrap_or_default();
    prop_assert_eq!(answers.len() > 1, listed, "{:?}", answers);
    Ok(())
}

/// The answers `player`'s open University lists (E09 T59b1): its purchases and its `Leave`; 0
/// without one.
fn university_answers(state: &GameState, rules: &GameRuleset, player: PlayerId) -> usize {
    if state.university(player).is_none() {
        return 0;
    }
    legal_commands(state, rules, Actor::Player(player))
        .iter()
        .filter(|c| matches!(c, GameCommand::Answer(Answer::University(_))))
        .count()
}

/// A University `apply` accepted at `actor`'s `town` for `hero` (E09 T59b1; TWN-UNI-001, design
/// note §112), from `state` to `probe`, by an independent reading: the town is the actor's, a
/// building of role `university` stands there, and `hero` is its visitor or its garrison hero, the
/// actor's; the one event `UniversityOpened` with the town as its place; the open University the
/// part's skills (those the map bans left out with `TWN-QUIRK-16`'s flag off) at the part's
/// price; the towns, the treasury and the adventure unchanged; and an answer listed but its
/// `Leave` exactly when the opening was `listed`.
fn check_town_university(
    (state, probe): (&GameState, &GameState),
    rules: &GameRuleset,
    (actor, town, hero): (PlayerId, TownId, HeroId),
    events: &[GameEvent],
    listed: bool,
) -> Result<(), TestCaseError> {
    let was = state.adventure();
    let index = was.map().town_object(town).unwrap();
    prop_assert_eq!(was.owner(index), Some(actor));
    let part = rules.towns();
    let record = state.towns().get(town).unwrap();
    let faction = part.town(record.faction()).unwrap();
    prop_assert!(
        record
            .standing(faction)
            .iter()
            .any(|b| faction.building(b).is_some_and(|b| b.roles.university)),
        "no University in {:?}",
        town
    );
    // E09 T60b: a garrison hero is off the map ([`hero_anywhere`]), a gap the plans met once their
    // towns stood Universities.
    let own = hero_anywhere(state, hero).is_some_and(|on| on.owner == actor);
    let here =
        was.town_visitor(town) == Some(hero) || was.town_hero(town).is_some_and(|on| on.id == hero);
    prop_assert!(own && here, "{:?} is no student at {:?}", hero, town);
    let place = h3_game::UniversityPlace::Town(town);
    let opened = GameEvent::UniversityOpened {
        player: actor,
        hero,
        place,
    };
    prop_assert_eq!(events, &[opened][..]);
    let params = part.params().unwrap();
    let ignores = rules
        .core()
        .quirks()
        .is_enabled(h3_content::UNIVERSITY_IGNORES_MAP_BANS);
    let skills: Vec<_> = params
        .university_skills
        .iter()
        .copied()
        .filter(|skill| ignores || !state.banned_skills().contains(skill))
        .collect();
    let visit = h3_game::UniversityVisit {
        hero,
        place,
        skills,
        price: params.university_price.clone(),
    };
    prop_assert_eq!(probe.university(actor), Some(&visit));
    prop_assert_eq!(probe.towns().get(town), state.towns().get(town));
    prop_assert_eq!(probe.treasury(actor), state.treasury(actor));
    prop_assert_eq!(probe.adventure(), was);
    let answers = university_answers(probe, rules, actor);
    prop_assert_eq!(answers > 1, listed, "{} answers", answers);
    Ok(())
}

/// A transformation `apply` accepted at `actor`'s `town` of the stack in `slot` of `army` (E09
/// T59b2; TWN-TRF-001, design note §113), from `state` to `probe`, by an independent reading: the
/// town is the actor's, a building of role `transformer` stands there; the army is the actor's
/// hero's on the town's entrance (the visitor's) or the upper bar's (its garrison hero's, else the
/// town's garrison); its stack in `slot` becomes the part's table's target (the dragons' creature
/// for one of the part's dragons, else the other), its count kept, never its own creature; the
/// first event that slot's `StackChanged` to the actor; the army's other stacks, the towns, the
/// treasury and every other army on the map unchanged.
fn check_town_transform(
    (state, probe): (&GameState, &GameState),
    rules: &GameRuleset,
    (actor, town): (PlayerId, TownId),
    (army, slot): (h3_towns::TownArmy, u8),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let (was, now) = (state.adventure(), probe.adventure());
    let index = was.map().town_object(town).unwrap();
    prop_assert_eq!(was.owner(index), Some(actor));
    let part = rules.towns();
    let record = state.towns().get(town).unwrap();
    let faction = part.town(record.faction()).unwrap();
    prop_assert!(
        record
            .standing(faction)
            .iter()
            .any(|b| faction.building(b).is_some_and(|b| b.roles.transformer)),
        "no Transformer in {:?}",
        town
    );
    // The army's hero (none: the town's garrison) and its stacks before and after.
    let hero = match army {
        h3_towns::TownArmy::Visitor => {
            let visitor = was.town_visitor(town);
            prop_assert!(
                visitor.is_some_and(|h| was.hero(h).is_some_and(|on| on.owner == actor)),
                "no visitor of {:?} at {:?}",
                actor,
                town
            );
            visitor
        }
        h3_towns::TownArmy::Garrison => was.town_hero(town).map(|on| on.id),
    };
    let stacks = |adventure: &AdventureState| -> Vec<h3_contracts::ArmyStack> {
        match hero {
            Some(hero) => adventure
                .hero(hero)
                .or_else(|| adventure.town_hero(town).filter(|on| on.id == hero))
                .map(|on| on.army.clone())
                .unwrap_or_default(),
            None => adventure.town_garrison(index).unwrap_or_default().to_vec(),
        }
    };
    let (before, after) = (stacks(was), stacks(now));
    let old = before.iter().find(|s| s.slot == slot);
    prop_assert!(old.is_some(), "no stack in {:?}'s slot {}", army, slot);
    let old = *old.unwrap();
    let params = part.params().unwrap();
    let target = if params.transformer_dragons.contains(&old.creature) {
        params.transformer_dragons_into
    } else {
        params.transformer_into
    };
    prop_assert_ne!(target, old.creature);
    let expected: Vec<_> = before
        .iter()
        .map(|s| {
            if s.slot == slot {
                h3_contracts::ArmyStack {
                    creature: target,
                    ..*s
                }
            } else {
                *s
            }
        })
        .collect();
    prop_assert_eq!(&after, &expected);
    let at = ArmySlot {
        army: hero.map_or(ArmyRef::Garrison(town), ArmyRef::Hero),
        slot,
    };
    let changed = GameEvent::StackChanged {
        player: actor,
        at,
        stack: expected.iter().find(|s| s.slot == slot).copied(),
    };
    prop_assert_eq!(events.first(), Some(&changed));
    prop_assert_eq!(probe.towns().get(town), state.towns().get(town));
    prop_assert_eq!(probe.treasury(actor), state.treasury(actor));
    // Every other army on the map unchanged: the heroes' but the army's hero, the towns' garrison
    // heroes and garrisons but the army's.
    for on in was.heroes() {
        if Some(on.id) != hero {
            prop_assert_eq!(now.hero(on.id).map(|h| &h.army), Some(&on.army));
        }
    }
    let visitor = matches!(army, h3_towns::TownArmy::Visitor);
    for place in 0..state.towns().len() {
        let other = town_id(place);
        if other != town || visitor {
            prop_assert_eq!(now.upper_bar(other), was.upper_bar(other));
        }
    }
    Ok(())
}

/// A listed upgrade (E09 T70; TWN-UPG-001), by an independent reading: the army `actor`'s (the
/// upper bar of its own town, the army of its hero on the town's entrance), a stack in `slot`,
/// its creature the base of a level of the town's faction's record whose upgrade is `target` and
/// one of whose upgraded dwellings the town ever built; the price each resource of the target's
/// core cost above the creature's, times the count, paid first (`ResourcePaid` in the cost's
/// order), then the stack's creature replaced in place, its count kept (`StackChanged`); every
/// other army, the towns and the other resources unchanged.
/// The upgrade's price by an independent reading of the core's costs (E09 T70; TWN-UPG-001):
/// each resource of `target`'s cost above `creature`'s, times `count`, in the target's order, the
/// resources at 0 left out.
fn upgrade_cost(
    rules: &GameRuleset,
    (creature, target): (CreatureTypeId, CreatureTypeId),
    count: u32,
) -> Vec<(ResourceId, u32)> {
    let core = rules.core();
    let cost = |c: CreatureTypeId| core.creature(c).map(|i| i.cost.clone()).unwrap_or_default();
    let base = cost(creature);
    cost(target)
        .into_iter()
        .filter_map(|(r, each)| {
            let less = base.iter().find(|&&(b, _)| b == r).map_or(0, |&(_, n)| n);
            let more = u64::from(each.saturating_sub(less)) * u64::from(count);
            (more > 0).then(|| (r, u32::try_from(more).unwrap()))
        })
        .collect()
}

fn check_town_upgrade(
    (state, probe): (&GameState, &GameState),
    rules: &GameRuleset,
    (actor, town): (PlayerId, TownId),
    (army, slot, target): (h3_towns::TownArmy, u8, CreatureTypeId),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let (was, now) = (state.adventure(), probe.adventure());
    let index = was.map().town_object(town).unwrap();
    let record = state.towns().get(town).unwrap();
    let faction = rules.towns().town(record.faction()).unwrap();
    let hero = match army {
        h3_towns::TownArmy::Visitor => {
            let visitor = was.town_visitor(town);
            prop_assert!(
                visitor.is_some_and(|h| was.hero(h).is_some_and(|on| on.owner == actor)),
                "no visitor of {:?} at {:?}",
                actor,
                town
            );
            visitor
        }
        h3_towns::TownArmy::Garrison => {
            prop_assert_eq!(was.owner(index), Some(actor));
            was.town_hero(town).map(|on| on.id)
        }
    };
    let stacks = |adventure: &AdventureState| -> Vec<h3_contracts::ArmyStack> {
        match hero {
            Some(hero) => adventure
                .hero(hero)
                .or_else(|| adventure.town_hero(town).filter(|on| on.id == hero))
                .map(|on| on.army.clone())
                .unwrap_or_default(),
            None => adventure.town_garrison(index).unwrap_or_default().to_vec(),
        }
    };
    let (before, after) = (stacks(was), stacks(now));
    let old = before.iter().find(|s| s.slot == slot).copied();
    prop_assert!(old.is_some(), "no stack in {:?}'s slot {}", army, slot);
    let old = old.unwrap();
    let level = faction
        .creatures
        .iter()
        .position(|l| l.base() == old.creature)
        .and_then(|at| u8::try_from(at + 1).ok());
    prop_assert!(
        level.is_some(),
        "{:?} is no base of {:?}",
        old.creature,
        town
    );
    prop_assert_eq!(
        faction.creatures[usize::from(level.unwrap() - 1)].step(1),
        Some(target)
    );
    let dwelling = record.built().iter().any(|b| {
        faction.building(b).is_some_and(|b| {
            b.roles
                .dwelling
                .is_some_and(|d| d.step != 0 && Some(d.line) == level)
        })
    });
    prop_assert!(
        dwelling,
        "no upgraded dwelling of level {:?} in {:?}",
        level,
        town
    );
    let price = upgrade_cost(rules, (old.creature, target), old.count);
    let paid: Vec<GameEvent> = price
        .iter()
        .map(|&(resource, amount)| GameEvent::ResourcePaid {
            player: actor,
            resource,
            amount,
        })
        .collect();
    prop_assert_eq!(&events[..paid.len()], &paid[..]);
    let mut treasury = state.treasury(actor).unwrap().to_vec();
    for &(r, amount) in &price {
        treasury[r.index()] -= amount;
    }
    prop_assert_eq!(probe.treasury(actor).unwrap(), &treasury[..]);
    let expected: Vec<_> = before
        .iter()
        .map(|s| {
            if s.slot == slot {
                h3_contracts::ArmyStack {
                    creature: target,
                    ..*s
                }
            } else {
                *s
            }
        })
        .collect();
    prop_assert_eq!(&after, &expected);
    let changed = GameEvent::StackChanged {
        player: actor,
        at: ArmySlot {
            army: hero.map_or(ArmyRef::Garrison(town), ArmyRef::Hero),
            slot,
        },
        stack: expected.iter().find(|s| s.slot == slot).copied(),
    };
    prop_assert_eq!(events.get(paid.len()), Some(&changed));
    prop_assert_eq!(probe.towns().get(town), state.towns().get(town));
    // Every other army on the map unchanged.
    for on in was.heroes() {
        if Some(on.id) != hero {
            prop_assert_eq!(now.hero(on.id).map(|h| &h.army), Some(&on.army));
        }
    }
    let visitor = matches!(army, h3_towns::TownArmy::Visitor);
    for place in 0..state.towns().len() {
        let other = town_id(place);
        if other != town || visitor {
            prop_assert_eq!(now.upper_bar(other), was.upper_bar(other));
        }
    }
    Ok(())
}

fn check_town_builds(
    state: &GameState,
    rules: &GameRuleset,
    actor: PlayerId,
    legal: &[GameCommand],
) -> Result<(), TestCaseError> {
    let part = rules.towns();
    let hash = state.state_hash();
    // E09 T50: the town whose unlisted openings and books' purchases are hashed (below).
    let hashed =
        town_id(usize::try_from(hash % u64::try_from(state.towns().len() + 1).unwrap()).unwrap());
    for (town, command) in town_builds(state, rules) {
        let mut probe = state.clone();
        let mut events = Vec::new();
        let result = apply(
            &mut probe,
            rules,
            Actor::Player(actor),
            command.clone(),
            &mut events,
        );
        unglance(&mut events);
        // E10 T4: the check after an accepted command (GAM-END-006) may set a player's days
        // without a town (`LastTownLost`, left out here) or defeat one (a probe the end's tests',
        // `h3_game`'s `tests::end`).
        let ended = |e: &GameEvent| {
            matches!(
                e,
                GameEvent::PlayerDefeated { .. } | GameEvent::GameOver { .. }
            )
        };
        if events.iter().any(ended) {
            continue;
        }
        let dated = events
            .iter()
            .any(|e| matches!(e, GameEvent::LastTownLost { .. }));
        events.retain(|e| !matches!(e, GameEvent::LastTownLost { .. }));
        if !legal.contains(&command) {
            // E09 T58a2: an unlisted market window `apply` accepts opens one that lists no
            // answer but its `Leave` (TWN-MKT-002: an empty treasury, nothing to sell).
            if result.is_ok() && matches!(command, GameCommand::Town(TownCommand::Market { .. })) {
                check_town_market((state, &probe), rules, (actor, town), &events, false)?;
                continue;
            }
            // E09 T59b1: an unlisted University `apply` accepts opens one that lists no answer
            // but its `Leave` (TWN-UNI-001: no slot open for the student, or the price unpaid).
            if let (Ok(()), GameCommand::Town(TownCommand::University { hero, .. })) =
                (&result, &command)
            {
                check_town_university(
                    (state, &probe),
                    rules,
                    (actor, town, *hero),
                    &events,
                    false,
                )?;
                continue;
            }
            // E09 T49a2: an unlisted opening is accepted when it changes nothing (TWN-GLD-006);
            // E09 T90b: a switch so too (TWN-GLD-005).
            let opening = matches!(
                command,
                GameCommand::Town(TownCommand::Open { .. } | TownCommand::Switch { .. })
            );
            prop_assert!(
                result.is_err() || opening,
                "unlisted {:?} accepted",
                command
            );
            prop_assert!(dated || &probe == state);
            prop_assert!(events.is_empty());
            // E09 T50 (design note §97): and a refused or idle opening or book's purchase its
            // hash (TWN-GLD-006, -007), those of one town a state (`hashed`, a different one at
            // every state; the others' by the state's derived equality, which implies it: every
            // town's hashed cost the property several per cent); the other players' and the
            // system's are [`check_guild_refusals`]'.
            let guild = matches!(
                command,
                GameCommand::Town(
                    TownCommand::Open { .. }
                        | TownCommand::BuySpellBook { .. }
                        | TownCommand::Switch { .. }
                )
            );
            if guild && town == hashed && !dated {
                prop_assert_eq!(probe.state_hash(), hash, "{:?}", command);
            }
            continue;
        }
        prop_assert!(result.is_ok(), "legal {:?} rejected: {:?}", command, result);
        let building = match command {
            GameCommand::Town(TownCommand::Build { building, .. }) => building,
            // E09 T27: a listed recruitment opens the town's hire dialog of what the building
            // sells, its target the garrison, told to the owner alone, changing nothing else.
            GameCommand::Town(TownCommand::Recruit { building, .. }) => {
                let source = recruited(state, rules, (town, building));
                let source = source.ok_or_else(|| fail(format!("{command:?} sells nothing")))?;
                let target = HireTarget::Garrison(town);
                let opened = GameEvent::HireOpened {
                    player: actor,
                    target,
                    source,
                };
                prop_assert_eq!(&events, &vec![opened]);
                let view = hire_view(&probe, rules, actor).unwrap();
                prop_assert_eq!((view.target, view.source), (target, source));
                prop_assert_eq!(probe.towns().get(town), state.towns().get(town));
                prop_assert_eq!(probe.treasury(actor), state.treasury(actor));
                continue;
            }
            // E09 T28a: a listed hero move, by an independent reading of the two bars before and
            // after (TWN-ROW-002 to -004).
            GameCommand::Town(TownCommand::Heroes { change, .. }) => {
                check_town_heroes(state, &probe, actor, (town, change))?;
                continue;
            }
            // E09 T38a2: a listed hire, by an independent reading of the actor's tavern view.
            GameCommand::Town(TownCommand::Hire { slot, .. }) => {
                check_town_hire((state, &probe), rules, actor, (town, slot), &events)?;
                continue;
            }
            // E09 T49a2: a listed opening, by an independent reading of the town's heroes.
            GameCommand::Town(TownCommand::Open { .. }) => {
                check_town_open((state, &probe), rules, actor, town)?;
                continue;
            }
            // E09 T90b: a listed switch, by an independent reading of the town's heroes.
            GameCommand::Town(TownCommand::Switch { .. }) => {
                check_town_switch((state, &probe), rules, actor, town)?;
                continue;
            }
            // E09 T49b: a listed spell book's purchase, by an independent reading of the town's
            // heroes and the treasury.
            GameCommand::Town(TownCommand::BuySpellBook { .. }) => {
                check_town_book((state, &probe), rules, actor, town)?;
                continue;
            }
            // E09 T58a2: a listed market window, by an independent reading of the town's heroes.
            GameCommand::Town(TownCommand::Market { .. }) => {
                check_town_market((state, &probe), rules, (actor, town), &events, true)?;
                continue;
            }
            // E09 T59a: a listed war machine's purchase, by an independent reading of the town's
            // hero and the treasury; a listed boat, of the town's spot and the boats.
            GameCommand::Town(TownCommand::BuyWarMachine { building, .. }) => {
                check_town_machine((state, &probe), rules, actor, (town, building))?;
                continue;
            }
            GameCommand::Town(TownCommand::BuildBoat { .. }) => {
                check_town_boat((state, &probe), rules, actor, town)?;
                continue;
            }
            // E09 T59b1: a listed University, by an independent reading of the town's heroes,
            // the part's skills and price and the map's bans.
            GameCommand::Town(TownCommand::University { hero, .. }) => {
                check_town_university((state, &probe), rules, (actor, town, hero), &events, true)?;
                continue;
            }
            // E09 T59b2: a listed transformation, by an independent reading of the town's armies
            // and the part's table.
            GameCommand::Town(TownCommand::Transform { army, slot, .. }) => {
                check_town_transform((state, &probe), rules, (actor, town), (army, slot), &events)?;
                continue;
            }
            // E09 T70: a listed upgrade, by an independent reading of the town's armies, its
            // record's levels and upgraded dwellings and the core's costs.
            GameCommand::Town(TownCommand::Upgrade {
                army, slot, target, ..
            }) => {
                let read = (army, slot, target);
                check_town_upgrade((state, &probe), rules, (actor, town), read, &events)?;
                continue;
            }
            // E09 T79a: a listed Castle Gate, by an independent reading of the two towns'
            // buildings, owners and entrances and of the visitor.
            GameCommand::Town(TownCommand::CastleGate { target, .. }) => {
                check_town_gate((state, &probe), rules, actor, (town, target), &events)?;
                continue;
            }
            _ => return Err(fail(format!("{command:?}"))),
        };
        let (old, new) = (
            state.towns().get(town).unwrap(),
            probe.towns().get(town).unwrap(),
        );
        prop_assert_eq!(Some(new.built()), h3_towns::built_with(old, part, building));
        prop_assert!(new.built_today());
        let told = GameEvent::TownBuilt {
            player: actor,
            town,
            building,
            event: None,
        };
        prop_assert!(events.contains(&told), "{:?}", events);
        let def = part
            .town(old.faction())
            .unwrap()
            .building(building)
            .unwrap();
        // E09 T83a: a Grail's building is free and takes one Grail from the town's two heroes
        // (TWN-GRB-001); every other build takes none.
        let cost: &[_] = if def.roles.grail { &[] } else { &def.cost };
        let taken = u32::from(def.roles.grail);
        prop_assert_eq!(
            town_grails(&probe, rules, town) + taken,
            town_grails(state, rules, town),
            "{:?}",
            command
        );
        let mut treasury = state.treasury(actor).unwrap().to_vec();
        for &(r, amount) in cost {
            treasury[r.index()] -= amount;
        }
        prop_assert_eq!(probe.treasury(actor).unwrap(), &treasury[..]);
        let offer = state.town_offer(rules, actor, town).unwrap();
        prop_assert!(
            offer.payable.contains(building),
            "{:?}: {:?}",
            command,
            offer
        );
    }
    for place in 0..state.towns().len() {
        let town = town_id(place);
        let index = state.adventure().map().towns()[place];
        let offer = state.town_offer(rules, actor, town);
        prop_assert_eq!(
            offer.is_some(),
            state.adventure().owner(index) == Some(actor)
        );
        let listed = legal.iter().filter(|command| {
            matches!(command, GameCommand::Town(TownCommand::Build { town: t, .. }) if *t == town)
        });
        let payable = offer.map_or(BuildingSet::EMPTY, |offer| offer.payable);
        prop_assert_eq!(listed.count(), payable.iter().count(), "{:?}", town);
        // E09 T27: an owned town's listed recruitments are its buildings that sell, read apart.
        let recruits: Vec<BuildingId> = legal
            .iter()
            .filter_map(|command| match *command {
                GameCommand::Town(TownCommand::Recruit { town: t, building }) if t == town => {
                    Some(building)
                }
                _ => None,
            })
            .collect();
        let selling: Vec<BuildingId> = (0..h3_towns::MAX_BUILDINGS)
            .filter_map(BuildingId::from_index)
            .filter(|&b| offer.is_some() && recruited(state, rules, (town, b)).is_some())
            .collect();
        prop_assert_eq!(recruits, selling, "{:?}", town);
    }
    Ok(())
}

/// The Grails (artifacts with the core's `grail` flag) the visitor and the garrison hero of `town`
/// carry, worn or in the backpack (E09 T83a: an independent count for the Grail's building).
fn town_grails(state: &GameState, rules: &GameRuleset, town: TownId) -> u32 {
    let adventure = state.adventure();
    let heroes = [
        adventure.town_visitor(town),
        adventure.town_hero(town).map(|on| on.id),
    ];
    let grail = |artifact: ArtifactTypeId| rules.core().artifact(artifact).is_some_and(|a| a.grail);
    heroes
        .into_iter()
        .flatten()
        .filter_map(|hero| state.hero(hero))
        .map(|details| {
            let worn = details.worn.iter().flatten().map(|item| item.artifact);
            let carried = details.backpack.iter().map(|item| item.artifact);
            let count = worn
                .chain(carried)
                .filter(|&artifact| grail(artifact))
                .count();
            u32::try_from(count).unwrap()
        })
        .sum()
}

/// Legality consistency for a command `apply` accepted although it is not an option: a move of
/// the actor's own hero along another path the hero can pay. A one-step move's tile is among its
/// legal moves, with at least the points the move left (every tile one step away is), but for a
/// computer's into the fog ([`into_the_fog`], E12 T38: never listed) and one its points do not
/// pay (ADV-MOV-006, MCL-Q189 (a)): the hero left where it stands without points. Or (E08 T19b2) a cast of
/// the actor's hero in its battle (the game lists no casts, a separate action head): of a spell
/// the battle's castable spells held, at one of its targets. The system actor (E08 T20b3b1) plays
/// only what it is listed: a monster's side has no hero to cast.
fn check_unlisted(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    actor: Actor,
    command: &GameCommand,
    reaches: &[(HeroId, Reach)],
) -> Result<(), TestCaseError> {
    let Actor::Player(actor) = actor else {
        return Err(fail(format!("the system's unlisted {command:?} accepted")));
    };
    if let GameCommand::Battle(Command::Cast { spell, target, .. }) = *command {
        let battle = before.battle(actor).unwrap();
        let side = battle.side_of(actor).unwrap();
        let (field, ruleset) = (battle.state(), rules.battle());
        prop_assert!(castable_spells(field, ruleset, side).contains(spell));
        let mut targets = CastTargets::new();
        cast_targets(field, ruleset, side, spell, &mut targets);
        prop_assert!(targets.iter().any(|&t| t == target), "{:?}", command);
        return Ok(());
    }
    // E08 T144b: a cast with a target `apply` accepts is one at a target its hero's query gives
    // (`legal_cast_targets`, GAM-SPL-001: `legal_commands` lists none of them, decision 422).
    if let GameCommand::Cast {
        hero,
        spell,
        target: Some(target),
    } = *command
    {
        let targets = legal_cast_targets(before, rules, Actor::Player(actor), (hero, spell));
        prop_assert!(targets.contains(&target), "unlisted {:?} accepted", command);
        return Ok(());
    }
    // E08 T52: a management command `apply` accepts is one its hero lists, or a split to a count
    // in its pair's range (GAM-MAN-002); (E08 T136) a garrison hero's too, off the map since E09
    // T28a (TWN-ROW-001: its formation, flag and artifacts, as `legal_town_management` lists
    // them; the seed T136's verify found is kept in `proptest-regressions/tests/play.txt`).
    if let GameCommand::Manage(manage) = command {
        let player = Actor::Player(actor);
        let garrisons = before.adventure().town_heroes().iter().map(|(_, h)| h);
        let heroes = before.adventure().heroes().iter().chain(garrisons);
        let listed = heroes
            .clone()
            .any(|h| legal_management(before, rules, player, h.id).contains(manage));
        let split = match *manage {
            Manage::Army(ArmyCommand::Split { from, to, count }) => {
                split_range(before, rules, player, (from, to)).is_some_and(|r| r.contains(&count))
            }
            // Moves in a row, listed one by one alone (E24 M6 T9).
            Manage::Held { .. } => true,
            _ => false,
        };
        prop_assert!(listed || split, "unlisted {:?} accepted", command);
        return Ok(());
    }
    // E08 T135b2: an answer to an open market or Altar the view allows, a trade of several lots,
    // a transfer, a sale or a purchase in another resource, a part of a sacrifice (GAM-DEC-011,
    // GAM-DEC-012: no transfer and one answer per action are listed), its effects
    // [`trades::check_trades`]'; a Hill Fort lists every answer `apply` accepts.
    if let GameCommand::Answer(Answer::Market(_) | Answer::Altar(_)) = command {
        prop_assert!(
            before.market(actor).is_some() || before.altar(actor).is_some(),
            "unlisted {:?} accepted",
            command
        );
        return Ok(());
    }
    let (hero, path) =
        as_move(command).ok_or_else(|| fail(format!("unlisted {command:?} accepted")))?;
    prop_assert_eq!(before.adventure().hero(hero).map(|h| h.owner), Some(actor));
    if let [to] = path {
        let best = reach_of(reaches, hero).points_left(*to);
        if into_the_fog(before, rules, command) {
            prop_assert_eq!(best, None, "{:?} listed", command);
            return Ok(());
        }
        let own = before.adventure().hero(hero).unwrap();
        let reads = (rules.core(), rules.adventure(), before.heroes());
        let asked = (before.adventure()).move_points(reads, (actor, hero), path, own.movement);
        if matches!(asked, Err(AdventureCommandError::TooFewPoints { .. })) {
            let left = after.adventure().hero(hero).map(|h| (h.pos, h.movement));
            prop_assert_eq!(left, Some((own.pos, 0)), "{:?}", command);
            return Ok(());
        }
        // A battle decided at its start (GAM-BAT-018) may have ended the hero.
        let left = after.adventure().hero(hero).map_or(0, |h| h.movement);
        prop_assert!(
            best.is_some_and(|best| best >= left),
            "{:?} left {}, the query {:?}",
            command,
            left,
            best
        );
    }
    Ok(())
}

/// Whether a monster added in play (a creature month's, E08 T85b) still stands at `pos`: visited
/// from its neighbours there, as a placed one.
fn added_at(state: &GameState, pos: TilePos) -> bool {
    let adventure = state.adventure();
    let placed = adventure.map().objects().len();
    adventure
        .added_objects()
        .iter()
        .enumerate()
        .any(|(i, o)| o.anchor == pos && !adventure.is_removed(placed + i))
}

/// Every object of `state` with its index (E08 T86b1): the static map's, then those added in play
/// (a creature month's monsters), on the map or not. (E08 T96b1) `view.rs`'s too.
pub(super) fn all_objects(
    state: &GameState,
) -> impl Iterator<Item = (usize, &h3_adventure::MapObject)> {
    let adventure = state.adventure();
    let added = adventure.added_objects().iter();
    adventure.map().objects().iter().chain(added).enumerate()
}

/// The object a visit of `pos` concerns, by index (as the engine's, ADV-OBJ-003): the last object
/// added in play still on the map that is visited from it (E08 T86b1: a creature month's monster
/// comes after the static map's in map order), else the static map's last still on the map.
fn visited_at(state: &GameState, pos: TilePos) -> Option<usize> {
    let adventure = state.adventure();
    let placed = adventure.map().objects().len();
    let live = |&i: &usize| !adventure.is_removed(i);
    let added = (placed..)
        .zip(adventure.added_objects())
        .filter(|&(i, o)| live(&i) && o.covers(pos).1)
        .map(|(i, _)| i)
        .last();
    added.or_else(|| {
        let statics = adventure.map().visited_from(pos).iter().copied();
        statics.rev().find(live)
    })
}

/// The index of the object of type `object_type` anchored at `anchor` in `state`, the objects
/// added in play included. (E08 T96b1) `view.rs`'s too.
pub(super) fn object_index(
    state: &GameState,
    object_type: ObjectTypeId,
    anchor: TilePos,
) -> Option<usize> {
    all_objects(state)
        .find(|(_, o)| (o.object_type, o.anchor) == (Some(object_type), anchor))
        .map(|(i, _)| i)
}

/// What an accepted hire question `offer` (its hero, object type and anchor) naming `creatures`
/// tells `actor` on `before` (ADV-HIR-001, ADV-ARM-007; E08 T95a1): nothing but on a dwelling
/// `actor` owns, where each of its creatures of the part's `free_level` or less in turn, by an
/// independent reading of the rule: none here at a count of 0; else all of the count joins where
/// the army has room (a stack of the creature that takes it within a stack's most, or a free
/// slot), the army taking it for the next; else refused, the army as it was.
fn free_creatures(
    rules: &GameRuleset,
    before: &GameState,
    actor: PlayerId,
    (hero, object_type, anchor): (HeroId, ObjectTypeId, TilePos),
    creatures: &[CreatureTypeId],
) -> Vec<AdventureEventKind> {
    let (part, adventure) = (rules.adventure(), before.adventure());
    let index = object_index(before, object_type, anchor).unwrap();
    let dwelling = matches!(
        part.object_type(object_type).map(|t| &t.kind),
        Some(ObjectKind::Dwelling { .. })
    );
    if !dwelling || adventure.owner(index) != Some(actor) {
        return Vec::new();
    }
    let free = part.params().dwellings().map_or(0, |p| p.free_level);
    let (most, slots) = (part.params().max_stack_count(), part.params().army_slots());
    let counts = adventure.dwelling_counts(index).unwrap();
    let mut army = adventure.hero(hero).unwrap().army.clone();
    let mut told = Vec::new();
    for (&creature, &count) in creatures.iter().zip(counts) {
        if rules.core().creature(creature).unwrap().level > free {
            continue;
        }
        let stack = army
            .iter()
            .position(|s| s.creature == creature && s.count.saturating_add(count) <= most);
        let slot = (0..slots).find(|&slot| army.iter().all(|s| s.slot != slot));
        told.push(if count == 0 {
            AdventureEventKind::NoneToRecruit {
                object_type,
                anchor,
                creature,
            }
        } else if let Some(i) = stack {
            army[i].count += count;
            AdventureEventKind::CreaturesJoined {
                hero,
                creature,
                count,
            }
        } else if let Some(slot) = slot {
            army.push(h3_contracts::ArmyStack {
                slot,
                creature,
                count,
            });
            army.sort_by_key(|s| s.slot);
            AdventureEventKind::CreaturesJoined {
                hero,
                creature,
                count,
            }
        } else {
            AdventureEventKind::JoinRefused {
                hero,
                creature,
                count,
            }
        });
    }
    told
}

/// A new day's income (GAM-RES-003 to -005, E08 T85b; increment 9's design note §14), from the
/// day's events (its `DayStarted` on): every player in id order is told, as one gain per resource
/// with an amount in the core's order, exactly what an independent sum of its parts gives on the
/// state before the day: the production of the mines it owns, (E09 T9b1) the day's income of the
/// towns it owns (TWN-INC-001, -002: `h3_towns::daily_income` of each town's record), its heroes'
/// `daily_income` (E09 T28b1: its garrison heroes' too, TWN-ROW-005), and on a week's first day
/// each creature type with a weekly resource in its heroes' armies or the upper bars of its towns
/// (a garrison hero's army, else the town's garrison) once, (E09 T68a) each of its towns'
/// Treasury's share of its gold before the day (TWN-TRS-001) and (E09 T68b) each of its towns'
/// Mystic Pond's week as the day drew it (TWN-PND-001: read `after` the day; `check_towns` checks
/// the draw). (E10 T15b) A computer's sum raised by its difficulty's row ([`computer_raise`]:
/// GAM-DIF-001, -002) before the Treasuries' share, which stays outside (TD-33); the plans set no
/// handicap (GAM-HCP-002: none checked here).
fn check_income(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    day: &[GameEvent],
) -> Result<(), TestCaseError> {
    let gains: Vec<(PlayerId, ResourceId, u32)> = day
        .iter()
        .filter_map(|e| match *e {
            GameEvent::ResourceGained {
                player,
                resource,
                amount,
            } => Some((player, resource, amount)),
            _ => None,
        })
        .collect();
    if day.is_empty() {
        prop_assert!(gains.is_empty());
        return Ok(());
    }
    let week = day
        .iter()
        .any(|e| matches!(e, GameEvent::WeekStarted { .. }));
    let (core, part, adventure) = (rules.core(), rules.adventure(), before.adventure());
    let mut expected = Vec::new();
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        let mut income = vec![0_u32; core.resources().len()];
        let mut interest = vec![0_u32; core.resources().len()];
        for i in 0..adventure.map().objects().len() {
            if adventure.owner(i) == Some(player)
                && let Some((resource, amount)) = adventure.production(part, i)
            {
                income[resource.index()] += amount;
            }
        }
        for (place, &i) in adventure.map().towns().iter().enumerate() {
            if adventure.owner(i) == Some(player) {
                let town = before.towns().get(town_id(place)).unwrap();
                for (resource, amount) in h3_towns::daily_income(town, rules.towns()) {
                    income[resource.index()] += amount;
                }
                // E09 T68a, T68b: a week's first day's Treasury and Pond.
                if let Some(params) = rules.towns().params().filter(|_| week) {
                    let gold = params.gold.index();
                    let held = before.treasury(player).unwrap()[gold];
                    interest[gold] += h3_towns::treasury_gold(town, rules.towns(), held);
                }
                let drawn = after.towns().get(town_id(place)).unwrap().pond();
                if let Some(pond) = drawn.filter(|_| week) {
                    income[pond.resource.index()] += u32::from(pond.amount);
                }
            }
        }
        let garrisons = adventure.town_heroes().iter().map(|(_, h)| h);
        let heroes: Vec<_> = adventure
            .heroes()
            .iter()
            .chain(garrisons)
            .filter(|h| h.owner == player)
            .collect();
        for hero in &heroes {
            let daily = h3_heroes::daily_income(before.hero(hero.id).unwrap(), core);
            for (entry, amount) in income.iter_mut().zip(daily) {
                *entry += amount;
            }
        }
        // The towns' garrisons it owns (with a garrison hero empty: its army is among `heroes`).
        let garrisons: Vec<_> = adventure
            .map()
            .towns()
            .iter()
            .filter(|&&i| adventure.owner(i) == Some(player))
            .flat_map(|&i| adventure.town_garrison(i).unwrap())
            .collect();
        let mut seen = Vec::new();
        let armies = heroes.iter().flat_map(|h| &h.army).chain(garrisons);
        for stack in armies.filter(|_| week) {
            if !seen.contains(&stack.creature) {
                seen.push(stack.creature);
                for ability in &core.creature(stack.creature).unwrap().abilities {
                    let h3_content::CreatureAbility::WeeklyResource { resource, amount } = *ability;
                    income[resource.index()] += amount;
                }
            }
        }
        // E10 T15b: a computer's raise, then the Treasuries' share outside it.
        prop_assert_eq!(before.handicap(player), Some(Handicap::None));
        if let (Some(start), Some(false)) = (part.params().start(), before.human(player)) {
            let row = &part.starting_resources()[usize::from(adventure.difficulty())];
            let weekday = after.weekday(rules).get();
            computer_raise(&mut income, row, start.gold.index(), weekday);
        }
        let owed = income
            .into_iter()
            .zip(interest)
            .map(|(amount, share)| amount + share)
            .enumerate()
            .filter(|&(_, amount)| amount > 0);
        expected
            .extend(owed.map(|(r, amount)| (player, ResourceId::from_index(r).unwrap(), amount)));
    }
    prop_assert_eq!(gains, expected);
    Ok(())
}

/// A computer's raise of a day's `income` at its difficulty's `row` (GAM-DIF-001, -002; E10 T15b;
/// survey `E10-bonus.md` §1.4), computed apart from the engine's: the gold at `gold` times the row's
/// fraction, rounded down (the base pack's 3/4, 5/4 and 3/2 are exact as the original's doubles);
/// then each quarter resource gains its part of floor(7w / 4), then every resource but the gold
/// its part of sevenths × its income after that, a week's total T giving T div 7 and one more on
/// the days whose place (`weekday` − 1 − i) mod 7 is below T mod 7.
fn computer_raise(income: &mut [u32], row: &StartingResources, gold: usize, weekday: u8) {
    let [num, den] = row.computer_gold().map(u64::from);
    income[gold] = u32::try_from(u64::from(income[gold]) * num / den).unwrap();
    let part = |total: u64, i: usize| {
        let place = (i64::from(weekday) - 1 - i64::try_from(i).unwrap()).rem_euclid(7);
        total / 7 + u64::from(u64::try_from(place).unwrap() < total % 7)
    };
    for i in row.computer_quarter().iter().map(|r| r.index()) {
        let w = u64::from(income[i]);
        income[i] = u32::try_from(w + part(7 * w / 4, i)).unwrap();
    }
    let sevenths = u64::from(row.computer_sevenths());
    for i in (0..income.len()).filter(|&i| i != gold) {
        let w = u64::from(income[i]);
        income[i] = u32::try_from(w + part(sevenths * w, i)).unwrap();
    }
}

/// The `TownId` of the town at `place` among the map's towns (E09 T9b1).
fn town_id(place: usize) -> TownId {
    TownId::new(u16::try_from(place).unwrap())
}

/// The map's timed events at the turn starts among a command's events (GAM-CAL-004, E08 T85b),
/// from the first `TurnStarted` on (`turn`): after each player's `TurnStarted`, exactly what each
/// event that fires for it on `day` does, in the map's order: its gains, its losses down to 0 at
/// most from the treasury as it stands then (the state's before the command, then the changes told
/// before), then `TimedEventFired` with its message. The days read on their own: the first day,
/// or every interval after it. Since E09 T19b the town events after them (TWN-EVT-001 to -004;
/// the town epic's design note §30): of each town the player owns, in `TownId` order, each event
/// that fires for it today by the same test, in the town's order: its gains, its losses down to
/// 0, `TownEventFired` with its place, then each building that `h3_towns::event_buildings` gives
/// of the town as the turn starts (with the Shipyard's water, TWN-SET-011) and that does not
/// stand by its turn (an earlier building or event brought it), a `TownBuilt` with the event's
/// place, in index order; its creatures (TWN-EVT-004) are [`check_added`]'s. The views a build tells after its
/// `TownBuilt` are the told-views property's (`view.rs`), left out of the comparison, and so
/// (E09 T69a) is a `reveal` building's `TilesRevealed`, checked as told to the builder alone. Since
/// E09 T48a each build is followed by the town's heroes learning its guild's spells (TWN-GLD-005):
/// its visitor's, then its garrison hero's `HeroChanged`s, as `h3_towns::teaches` gives them of
/// the town as built so far and the hero's spells as learned so far in the command; then (E09
/// T67a) its garrison hero, then its visitor, visit its buildings, each in turn: since F1 the Mana
/// Vortex's points (TWN-GLD-009) to the first it raises, as `h3_towns::vortex` gives them of the
/// hero as the turn starts (a night in the command regained its points first) with the town's
/// week flag (a week's start in the command set it; the gift clears it), then the building visited
/// once's gain.
fn check_timed(
    rules: &GameRuleset,
    before: &GameState,
    (events, turn): (&[GameEvent], usize),
    day: u32,
) -> Result<(), TestCaseError> {
    // E10 T4: a turn start whose check defeated a player or ended the game (GAM-END-003, -006,
    // -007) is `h3_game`'s tests' (`tests::end`): its events follow the defeat's steps.
    let ended = |e: &GameEvent| {
        matches!(
            e,
            GameEvent::PlayerDefeated { .. } | GameEvent::GameOver { .. }
        )
    };
    if events[turn..].iter().any(ended) {
        return Ok(());
    }
    let fires = |(first, every): (u16, u16)| {
        let (first, every) = (u32::from(first), u32::from(every));
        day == first || every > 0 && day > first && (day - first).is_multiple_of(every)
    };
    let players = (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap()));
    let mut treasuries: Vec<Vec<u32>> = players
        .map(|p| before.treasury(p).unwrap().to_vec())
        .collect();
    for event in &events[..turn] {
        match *event {
            GameEvent::ResourceGained {
                player,
                resource,
                amount,
            } => treasuries[player.index()][resource.index()] += amount,
            GameEvent::ResourceLost {
                player,
                resource,
                amount,
            }
            | GameEvent::ResourcePaid {
                player,
                resource,
                amount,
            } => treasuries[player.index()][resource.index()] -= amount,
            _ => {}
        }
    }
    // F1 (#1247's CI): the heroes' points and the Vortex flags as the turn starts. A night in the
    // command gave each hero its day's regain, a town's guild its visitor and garrison hero their
    // maximum (HER-MAN-002, TWN-GLD-008: `regain_mana`); a week's start set every town's flag
    // (TWN-GLD-009).
    let core = rules.core();
    let since = |kind: fn(&GameEvent) -> bool| events[..turn].iter().any(kind);
    let night = since(|e| matches!(e, GameEvent::DayStarted { .. }));
    let week = since(|e| matches!(e, GameEvent::WeekStarted { .. }));
    let refilled: Vec<HeroId> = (0..before.towns().len())
        .map(town_id)
        .filter(|&town| {
            (before.towns().get(town)).is_some_and(|t| h3_towns::refills(t, rules.towns()))
        })
        .flat_map(|town| {
            let adventure = before.adventure();
            [
                adventure.town_visitor(town),
                adventure.town_hero(town).map(|h| h.id),
            ]
        })
        .flatten()
        .collect();
    let at_turn = |hero: HeroId| {
        let mut details = before.hero(hero).unwrap().clone();
        if night {
            details.mana = if refilled.contains(&hero) {
                details.mana.max(h3_heroes::max_mana(&details, core))
            } else {
                h3_heroes::day_mana(&details, core)
            };
        }
        details
    };
    let mut expected = Vec::new();
    let mut learned = std::collections::BTreeMap::<HeroId, h3_heroes::HeroDetails>::new();
    // E09 T67a: the heroes a town event's build marked for its town (TWN-ONC-001).
    let mut marked: Vec<(TownId, HeroId)> = Vec::new();
    for event in &events[turn..] {
        let GameEvent::TurnStarted { player } = *event else {
            continue;
        };
        expected.push(*event);
        let human = before.human(player).unwrap();
        let treasury = &mut treasuries[player.index()];
        for timed in before.events() {
            let today = fires((timed.first_day, timed.interval));
            let kind = if human { timed.human } else { timed.computer };
            if !(today && kind && timed.players.contains(&player)) {
                continue;
            }
            for &(resource, amount) in timed.resources.iter().filter(|&&(_, a)| a > 0) {
                let amount = amount.unsigned_abs();
                treasury[resource.index()] += amount;
                expected.push(GameEvent::ResourceGained {
                    player,
                    resource,
                    amount,
                });
            }
            for &(resource, amount) in timed.resources.iter().filter(|&&(_, a)| a < 0) {
                let amount = amount.unsigned_abs().min(treasury[resource.index()]);
                treasury[resource.index()] -= amount;
                expected.push(GameEvent::ResourceLost {
                    player,
                    resource,
                    amount,
                });
            }
            expected.push(GameEvent::TimedEventFired {
                player,
                event: timed.message,
            });
        }
        let (map, part) = (before.adventure().map(), rules.towns());
        for (place, &index) in map.towns().iter().enumerate() {
            let town = town_id(place);
            let (Some(record), Some(statics)) =
                (before.towns().get(town), before.towns().town_static(town))
            else {
                continue;
            };
            if before.adventure().owner(index) != Some(player) {
                continue;
            }
            let water = map.town_boat_spot(town).is_some();
            let mut standing = record.clone();
            // F1: the Vortex's week flag as the turn starts, cleared by its gift.
            let mut vortex = week || record.vortex();
            for (event, at) in statics.events.iter().zip(0u16..) {
                let kind = if human { event.human } else { event.computer };
                if !(fires((event.first_day, event.interval))
                    && kind
                    && event.players.contains(&player))
                {
                    continue;
                }
                for &(resource, amount) in event.resources.iter().filter(|&&(_, a)| a > 0) {
                    let amount = amount.unsigned_abs();
                    let held = &mut treasury[resource.index()];
                    *held = held.saturating_add(amount);
                    expected.push(GameEvent::ResourceGained {
                        player,
                        resource,
                        amount,
                    });
                }
                for &(resource, amount) in event.resources.iter().filter(|&&(_, a)| a < 0) {
                    let amount = amount.unsigned_abs().min(treasury[resource.index()]);
                    treasury[resource.index()] -= amount;
                    expected.push(GameEvent::ResourceLost {
                        player,
                        resource,
                        amount,
                    });
                }
                expected.push(GameEvent::TownEventFired {
                    player,
                    town,
                    event: at,
                });
                for building in h3_towns::event_buildings(record, part, event, water).iter() {
                    if standing.built().contains(building) {
                        continue;
                    }
                    let built = h3_towns::built_with(&standing, part, building).unwrap();
                    standing = h3_towns::Town::new(standing.faction(), built, standing.forbidden())
                        .with_guild(*record.guild());
                    expected.push(GameEvent::TownBuilt {
                        player,
                        town,
                        building,
                        event: Some(at),
                    });
                    // E09 T48a: the town's heroes learn (TWN-GLD-005).
                    let adventure = before.adventure();
                    let visitor = adventure.town_visitor(town).and_then(|h| adventure.hero(h));
                    for on in [visitor, adventure.town_hero(town)].into_iter().flatten() {
                        let details = learned.entry(on.id).or_insert_with(|| at_turn(on.id));
                        for spell in h3_towns::teaches(&standing, statics, part, core, details) {
                            details.spells.push(spell);
                            expected.push(GameEvent::HeroChanged {
                                player: on.owner,
                                hero: on.id,
                                change: HeroChange::LearnSpell(spell),
                            });
                        }
                    }
                    // E09 T67a: then its garrison hero, then its visitor, visit its buildings,
                    // one hero at a time (`buildings::by`): (F1, #1247's CI) the Mana Vortex to
                    // the first whose points it raises (TWN-GLD-009: `h3_towns::vortex`'s points
                    // set, the week flag then cleared), then the building visited once's gain to
                    // a hero not marked for the town (TWN-ONC-001), each told to its owner (the
                    // Stables' points are the turn's movement, told last; the levels the
                    // experience brings are left to the progression's oracles, below, and so is
                    // what a level adds to the maximum a later build's Vortex reads).
                    let once = h3_towns::building_visit(&standing, part).once;
                    for on in [adventure.town_hero(town), visitor].into_iter().flatten() {
                        let details = learned.entry(on.id).or_insert_with(|| at_turn(on.id));
                        let flagged = standing.with_vortex(vortex);
                        if let Some(points) = h3_towns::vortex(&flagged, part, core, details) {
                            vortex = false;
                            details.mana = points;
                            expected.push(GameEvent::HeroChanged {
                                player: on.owner,
                                hero: on.id,
                                change: HeroChange::SetSpellPoints(points),
                            });
                        }
                        let Some(gain) = once else {
                            continue;
                        };
                        if adventure.holds_town_mark(town, on.id) || marked.contains(&(town, on.id))
                        {
                            continue;
                        }
                        marked.push((town, on.id));
                        let change = match gain {
                            // At most the core's maximum (ADV-QUIRK-13's fix), kept for the
                            // maximum a later build's Vortex reads (the Knowledge).
                            h3_towns::VisitGain::Primary(primary) => {
                                let mut gains = [0; 4];
                                gains[primary.skill.index()] = primary.amount;
                                let max = core.hero_params().map_or(0, |p| p.primary_max);
                                let at = &mut details.primary[primary.skill.index()];
                                *at = at.saturating_add(primary.amount).min(max.max(*at));
                                HeroChange::GainPrimary(gains)
                            }
                            h3_towns::VisitGain::Experience(amount) => HeroChange::GainExperience(
                                h3_heroes::learning_experience(details, core, amount),
                            ),
                        };
                        expected.push(GameEvent::HeroChanged {
                            player: on.owner,
                            hero: on.id,
                            change,
                        });
                    }
                }
            }
        }
    }
    // The views a town event's build tells, after its `TownBuilt`, and since E09 T26b those its
    // creatures tell (the owner's counts, TWN-VEW-004), after its `TownEventFired`; since E09 T60b
    // the map garrisons' a Tavern's build re-tells (its owner's level, `garrisons::Told`: a gap of
    // `master`'s met by the service towns, whose custom sets stand no Tavern); the turn's
    // points restored, told last (SRV-Q26 (b)), and since E08 T115a the bonuses' and marks', since
    // E24 L5 a building visited once's mark (TWN-ONC-001): `check_told` reads them all.
    // E09 T69a: a town event's build of a `reveal` building reveals for the town's owner
    // (TWN-SGT-001, the Lookout Tower), told right after its `TownBuilt` to that player alone; the
    // tiles are the explored grids' (the views' oracles), left out of the comparison.
    let mut builder = None;
    for e in &events[turn..] {
        match *e {
            GameEvent::TownBuilt { player, .. } => builder = Some(player),
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::TilesRevealed { .. },
                seen_by,
            }) => prop_assert!(
                builder.is_some_and(|p| seen_by == Viewers::NONE.with(p)),
                "{e:?}"
            ),
            _ => {}
        }
    }
    check_added(rules, before, events)?;
    let mut built = false;
    let told: Vec<GameEvent> = events[turn..]
        .iter()
        .filter(|e| {
            built |= matches!(
                e,
                GameEvent::TownBuilt { .. } | GameEvent::TownEventFired { .. }
            );
            let revealed = built
                && matches!(
                    e,
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::TilesRevealed { .. },
                        ..
                    })
                );
            let moved = matches!(
                e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::MovementChanged { .. }
                        | AdventureEventKind::DaySpellsChanged { .. }
                        | AdventureEventKind::BonusChanged { .. }
                        | AdventureEventKind::OnceMarkChanged { .. }
                        | AdventureEventKind::TimedMarkChanged { .. }
                        | AdventureEventKind::HeroMarked { .. },
                    ..
                })
            );
            // E10 T4: the days without a town told after the turn's events (GAM-END-002).
            let days = matches!(
                e,
                GameEvent::DaysLeft { .. } | GameEvent::LastTownLost { .. }
            );
            // E09 T67a: the levels a town event's build's visit brings (the Academy's
            // experience, TWN-ONC-001), the progression's oracles' (`check_progression`).
            let levels = built
                && matches!(
                    e,
                    GameEvent::LevelGained { .. } | GameEvent::LevelUpOpened { .. }
                );
            !moved
                && !days
                && !levels
                && !revealed
                && !(built
                    && matches!(
                        e,
                        GameEvent::TownChanged { .. }
                            | GameEvent::TownStackSeen { .. }
                            | GameEvent::TownIncomeSeen { .. }
                            | GameEvent::TownCreaturesAdded { .. }
                            | GameEvent::GarrisonChanged { .. }
                            | GameEvent::GarrisonStackSeen { .. }
                    ))
        })
        .copied()
        .collect();
    prop_assert_eq!(&told[..], &expected[..]);
    Ok(())
}

/// The creatures a command's town events added (TWN-EVT-004; E24 M7 R6), against the town as its
/// owner was last told it before them (the state's before the command until a view tells it: a
/// week's growth, the event's buildings): each `TownEventFired` is followed, after its builds, by
/// one `TownCreaturesAdded` per line of the event's creatures, in the record's order, whose
/// highest step's ever built dwelling took some of them (what the bound left), told to the town's
/// owner before its view, which holds the sums.
fn check_added(
    rules: &GameRuleset,
    before: &GameState,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let part = rules.towns();
    // The rises of `event`'s creatures at `town` ever built as `built` with `available`.
    let rises = |town: TownId, event: u16, (built, available): &(BuildingSet, Vec<u16>)| {
        let faction = before.towns().get(town).unwrap().faction();
        let record = part.town(faction).unwrap();
        let creatures =
            &before.towns().town_static(town).unwrap().events[usize::from(event)].creatures;
        let mut out = Vec::new();
        for (line, &count) in (1u8..).zip(creatures) {
            let dwellings = record.buildings.iter().enumerate();
            let step = dwellings
                .filter(|&(id, _)| built.contains(BuildingId::from_index(id).unwrap()))
                .filter_map(|(_, b)| b.roles.dwelling.filter(|d| d.line == line))
                .map(|d| d.step)
                .max();
            let Some(index) = step.and_then(|step| part.index_of(line, step)) else {
                continue;
            };
            let rise = count.min(h3_towns::MAX_AVAILABLE - available[index]);
            if rise > 0 {
                out.push((index, part.index_creature(record, index).unwrap(), rise));
            }
        }
        out
    };
    let mut seen: Vec<(BuildingSet, Vec<u16>)> = (0..before.towns().len())
        .map(|place| before.towns().get(town_id(place)).unwrap())
        .map(|t| (t.built(), t.counts()[..part.indexes()].to_vec()))
        .collect();
    // The event under way: its owner, town and place, and what is left to tell of its creatures.
    let mut under_way: Option<(PlayerId, TownId, u16)> = None;
    let mut left: Option<Vec<(usize, CreatureTypeId, u16)>> = None;
    for e in events {
        match *e {
            GameEvent::TownCreaturesAdded {
                player,
                town,
                event,
                creature,
                count,
            } => {
                prop_assert_eq!(Some((player, town, event)), under_way);
                let shown = &mut seen[usize::from(town.raw())];
                let rest = left.get_or_insert_with(|| rises(town, event, shown));
                prop_assert!(!rest.is_empty(), "{e:?}");
                let (index, of, rise) = rest.remove(0);
                prop_assert_eq!((creature, count), (of, rise));
                shown.1[index] += rise;
            }
            GameEvent::TownChanged {
                town,
                buildings: Some(view),
                ..
            } => {
                let shown = (view.built, view.available.as_slice().to_vec());
                let known = &mut seen[usize::from(town.raw())];
                if left.is_some() && under_way.is_some_and(|(_, t, _)| t == town) {
                    prop_assert_eq!(&shown, &*known, "the view with the creatures added");
                }
                *known = shown;
            }
            GameEvent::TownEventFired { .. } | GameEvent::TurnStarted { .. } => {
                // The one before it told all of its creatures.
                if let Some((_, town, event)) = under_way {
                    let shown = &seen[usize::from(town.raw())];
                    let rest = left.take().unwrap_or_else(|| rises(town, event, shown));
                    prop_assert!(rest.is_empty(), "{rest:?}");
                }
                under_way = match *e {
                    GameEvent::TownEventFired {
                        player,
                        town,
                        event,
                    } => Some((player, town, event)),
                    _ => None,
                };
            }
            _ => {}
        }
    }
    if let Some((_, town, event)) = under_way {
        let shown = &seen[usize::from(town.raw())];
        let rest = left.take().unwrap_or_else(|| rises(town, event, shown));
        prop_assert!(rest.is_empty(), "{rest:?}");
    }
    Ok(())
}

/// Conservation (`docs/05-testing.md`): increments 1 and 2 have no source or sink of creatures
/// (no recruitment; E08 T10b's audit), so an accepted command leaves every hero's army as it was,
/// the actor's own included, but (E08 T19a) by a battle's end: only the battle's heroes change,
/// each leaving the map or keeping an army of its own stacks. A treasury changes only by a visit's
/// gains (E08 T13b, ADR-0017's consequences): each player's by exactly the gains it was told,
/// which come with an object leaving the map, and (E08 T16a's audit) are exactly the contents
/// drawn for the objects that left, in their order (ADV-PIK-001 to -003; a passed guard has
/// none); since T14b by an accepted offer's price, which its owner is told it paid, exactly the
/// price of the decision it answered; and since T19a by a surrender's price, which the
/// surrendering side's owner pays and the other side's owner gains, as much as was paid. The
/// heroes' details (E08 T19a2a) change only by a battle's end, and (E08 T30) a hero's by the
/// levels it is told it gained answering its level-up (its level and skills, nothing else but
/// the offers' levels). Since E08 T20b3b1 a wandering
/// monster is a source of creatures and resources: a group that joins goes into its visitor's
/// army (into the stack of its creature, else the first free slot), all of it, told to the
/// visitor's owner as the creatures joining, and its treasure is the owner's gains as it leaves
/// the map; a monster that flees leaves without its treasure. Since E08 T64b increment 7's
/// sources and sinks ([`visit_gains`], [`records`]): a chest's gold when its gold is chosen, a box's and a fired
/// event's record (a positive amount a gain, a negative one a loss the treasury is told it lost,
/// never below 0), a find's contents at the visit that empties it, and the prices of a School's
/// choice and a University's purchases; a hero's details change by its changes and its levels
/// in the order it is told them (a reward's rest after a level-up, GAM-DEC-007). Since E08 T95b a
/// hire dialog's purchase pays the cost of one times the amount and joins the amount as a join does.
/// Since E09 T38a2 a town's hire pays the part's price, and its hero joins the map with its tavern
/// slot's army; its slot's refill may add a record; since E09 T40b a map Tavern's hire alike. Since E09 T38b2 a dismissed hero leaves the
/// map with its army, its record's spell points full untold. Since E08 T135b2 a market's and a Hill
/// Fort's answers pay and gain what their view prices ([`trades::trade_moves`]: a trade's lots, a
/// transfer's amount to its recipient, a sale's lots, a purchase's price, an upgrade's), and a
/// War Machine Factory's purchase pays the machine's cost and gives its artifact, the army kept.
fn check_conservation(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    command: &GameCommand,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    // E10 T4: a command whose check defeated a player or ended the game is the end's tests' (the
    // defeated player's heroes leave the map, GAM-END-003; [`end_told`]).
    if end_told(events) {
        return Ok(());
    }
    let battles = ended(events);
    if !battles.is_empty() {
        return check_battle_end(rules, (before, after), events, &battles);
    }
    // E09 T37a: a week's fill offers types to the taverns (TWN-TAV-002): their records' spell
    // points full and backpacks equipped, which no event tells (the owner's `TavernOffered`
    // carries the view), and the records of the types drawn for the first time.
    let week = events
        .iter()
        .any(|e| matches!(e, GameEvent::WeekStarted { .. }));
    // E09 T38a2: and a hire's refill of its slot (TWN-TAV-004), the hirer's.
    let hirers: Vec<PlayerId> = events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::HeroHired { player, .. } => Some(player),
            _ => None,
        })
        .collect();
    let offered: Vec<HeroId> = (0..=u8::MAX)
        .take(after.players())
        .filter(|&p| week || hirers.contains(&PlayerId::new(p)))
        .flat_map(|p| observe(after, rules, Viewer::Player(PlayerId::new(p))).tavern)
        .flatten()
        .map(|view| view.hero.id)
        .collect();
    // E09 T38b2: a dismissed hero leaves the game (GAM-MAN-003, TWN-TAV-006): its record's spell
    // points full, which no event tells, and its army off the map with it.
    let dismissed = match *command {
        GameCommand::Manage(Manage::Dismiss { hero }) => Some(hero),
        _ => None,
    };
    for (i, (b, a)) in before.heroes().iter().zip(after.heroes()).enumerate() {
        let id = HeroId::new(u16::try_from(i).unwrap());
        if offered.contains(&id) {
            continue;
        }
        // E08 T52: outside a battle a hero's details change by the changes its owner is told: a
        // meeting's spells (HER-SPL-007), an artifact's move, an assembly and a disassembly
        // (HER-ART-005, -006), each applied in order; (E08 T30) by the levels it is told it
        // gained answering its level-up, each the next level (GAM-DEC-002, HER-LVL-005).
        // E09 T29b: or a garrison hero's ([`hero_anywhere`]: its level-up answered in its town).
        // E09 T48a: or one the command hired, which learns the town's guild spells at once
        // (TWN-GLD-005): its owner after it.
        let owner = hero_anywhere(before, id)
            .or_else(|| hero_anywhere(after, id))
            .map(|h| h.owner);
        let mut told = (**b).clone();
        for event in events {
            match *event {
                GameEvent::HeroChanged {
                    player,
                    hero,
                    change,
                } if hero == id => {
                    prop_assert_eq!(Some(player), owner);
                    h3_heroes::apply_change(&mut told, rules.core(), change);
                }
                GameEvent::LevelGained {
                    player,
                    hero,
                    level,
                    primary,
                    skill,
                } if hero == id => {
                    prop_assert_eq!(Some(player), owner);
                    prop_assert!(hero_anywhere(after, id).is_some(), "{:?} levelled", id);
                    prop_assert_eq!(level, told.level + 1);
                    // The offers' levels after the last level told are the hero's (one command
                    // may give several levels).
                    let change = HeroChange::GainLevel {
                        primary,
                        learned: skill,
                        offered: if level == a.level {
                            a.offered
                        } else {
                            told.offered
                        },
                    };
                    let checked = h3_heroes::check_change(&told, rules.core(), change);
                    prop_assert!(checked.is_ok(), "{:?}: {:?}", change, checked);
                    h3_heroes::apply_change(&mut told, rules.core(), change);
                }
                // E08 T85b: a new day's regain (HER-MAN-002), which no event tells; since E09
                // T49a1 then the towns' night, as silent (TWN-GLD-008).
                GameEvent::DayStarted { .. } => {
                    told.mana = h3_heroes::day_mana(&told, rules.core());
                    if let Some(points) = night_refill(before, rules, id, &told) {
                        told.mana = points;
                    }
                }
                _ => {}
            }
        }
        if dismissed == Some(id) {
            told.mana = h3_heroes::max_mana(&told, rules.core());
        }
        prop_assert_eq!(&told, &**a);
    }
    // Nothing but a week's fill (or a hire's refill) adds a record, each a player's tavern hero.
    if week || !hirers.is_empty() {
        let new = (before.heroes().len()..after.heroes().len())
            .map(|i| HeroId::new(u16::try_from(i).unwrap()));
        for id in new {
            prop_assert!(offered.contains(&id), "{:?} added untold", id);
        }
    } else {
        prop_assert_eq!(before.heroes().len(), after.heroes().len());
    }
    let adventure = after.adventure();
    let joined: Vec<(HeroId, CreatureTypeId, u32)> = events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::CreaturesJoined {
                        hero,
                        creature,
                        count,
                    },
                ..
            }) => Some((hero, creature, count)),
            _ => None,
        })
        .collect();
    // E08 T52: a group that finds no room joins nothing and is held whole in the army dialog
    // (ADV-MON-008, GAM-DEC-004), its monster leaving as one that joins.
    // E08 T86b1: a Leave Guards dialog's stacks are its mine's guards ([`check_mine_guards`]).
    let guards = events
        .iter()
        .any(|e| matches!(e, GameEvent::LeaveGuardsOpened { .. }));
    let held: Vec<(HeroId, CreatureTypeId, u32)> = events
        .iter()
        .filter(|_| !guards)
        .filter_map(|e| match *e {
            GameEvent::ArmyDialogOpened { hero, stack, .. } => {
                Some((hero, stack.creature, stack.count))
            }
            _ => None,
        })
        .collect();
    // E08 T95a1: an accepted hire question's free creatures, one join per creature, come from its
    // dwelling, whose count of each that joined drops to 0, the others kept, as a camp's
    // (ADV-HIR-001; their events: [`free_creatures`]).
    let hired = events.iter().find_map(|e| match *e {
        GameEvent::OfferAnswered {
            player,
            accepted: true,
            ..
        } => before
            .decision(player)
            .filter(|o| matches!(o.kind, OfferKind::Hire { .. })),
        _ => None,
    });
    if let Some(offer) = hired {
        let OfferKind::Hire { creatures } = &offer.kind else {
            unreachable!()
        };
        let index = object_index(before, offer.object_type, offer.anchor).unwrap();
        let (was, now) = (before.adventure(), after.adventure());
        let mut counts = was.dwelling_counts(index).map(<[u32]>::to_vec);
        for &(hero, creature, count) in &joined {
            prop_assert_eq!(hero, offer.hero);
            let at = creatures.iter().position(|&c| c == creature);
            let left = counts.as_mut().zip(at).map(|(counts, at)| &mut counts[at]);
            prop_assert!(left.is_some(), "{:?} joined from {:?}", creature, offer);
            let left = left.unwrap();
            prop_assert_eq!(core::mem::take(left), count);
        }
        prop_assert_eq!(now.dwelling_counts(index).map(<[u32]>::to_vec), counts);
        prop_assert_eq!(now.camp(index), was.camp(index));
        prop_assert!(held.is_empty(), "{:?} held at {:?}", held, offer);
    } else {
        prop_assert!(joined.len() + held.len() <= 1, "{:?} {:?}", joined, held);
    }
    let mut contents = visit_gains(rules, (before, after), command, events);
    // E08 T125b2a: a creature bank looted outside a battle (its winner's level-up answered, its
    // yes with no guards standing) gives its level's resources ([`check_banks`]).
    if let Some((_, level, _)) = bank_looted(rules, (before, after)) {
        contents.extend(level.resources.iter().copied());
    }
    // E08 T135b2: a market's trade, transfer or sale gains what its view prices, a purchase and a
    // Hill Fort's upgrade pay it ([`trades::trade_moves`]; ADV-MKT-003 to -005, -007, ADV-HFT-002).
    let trader = acting(before);
    let trading =
        matches!(command, GameCommand::Answer(_)) && trades::trade_open(before, trader).is_some();
    let (trade_paid, trade_gains) = match command {
        GameCommand::Answer(answer) if trading => {
            trades::trade_moves(rules, before, trader, answer)
        }
        _ => Default::default(),
    };
    contents.extend(
        trade_gains
            .iter()
            .map(|&(_, resource, amount)| (resource, amount)),
    );
    // A guarding monster's treasure comes before the visit its answer held (decision 279: the
    // guard first, GAM-DEC-007), so before [`visit_gains`]' (the town lane's inbox, E09 T19a: a
    // join for gold before the Mystical Garden it guarded).
    let mut treasures = 0;
    let mut losses = Vec::new();
    for event in events {
        // E08 T64b: a box's record as it leaves, an event's as it fires, in the events' order.
        records((before, after), event, (&mut contents, &mut losses));
        if let GameEvent::Adventure(AdventureEvent {
            kind:
                AdventureEventKind::ObjectRemoved {
                    object_type,
                    anchor,
                },
            ..
        }) = *event
        {
            // E08 T86b1: a monster added in play leaves as a placed one.
            let left = all_objects(before).filter(|&(i, o)| {
                (o.object_type, o.anchor) == (Some(object_type), anchor)
                    && !before.adventure().is_removed(i)
                    && adventure.is_removed(i)
            });
            for (i, o) in left {
                // E08 T64b: a chest leaves the map with the visit, its gold given only when its
                // choice takes it ([`visit_gains`]; ADV-PIK-005); (E08 T75b) a find that leaves
                // gives what its artifact and turn say, [`visit_gains`]' too (ADV-PIK-014 to -016).
                let apart = matches!(
                    rules.adventure().object_type(object_type).map(|t| &t.kind),
                    Some(ObjectKind::Chest(_) | ObjectKind::Find(_))
                );
                if !apart {
                    contents.extend(o.contents.iter().copied());
                }
                // A monster that joins (all of it, of its creature) gives its treasure; one that
                // flees gives nothing.
                if let Some(monster) = &o.monster
                    && let Some(&(_, creature, count)) = joined.first().or(held.first())
                {
                    prop_assert_eq!(creature, monster.creature);
                    prop_assert_eq!(Some(count), before.adventure().monster_count(i));
                    for &gain in &monster.treasure {
                        contents.insert(treasures, gain);
                        treasures += 1;
                    }
                }
            }
        }
    }
    // E08 T85b: a new day's income comes after its `DayStarted`, apart from the visits' gains,
    // and the turn starts' timed events after the first `TurnStarted` ([`check_timed`]).
    let turn_at = events
        .iter()
        .position(|e| matches!(e, GameEvent::TurnStarted { .. }))
        .unwrap_or(events.len());
    let day_at = events
        .iter()
        .position(|e| matches!(e, GameEvent::DayStarted { .. }))
        .unwrap_or(turn_at);
    let gains: Vec<(ResourceId, u32)> = events[..day_at]
        .iter()
        .filter_map(|e| match *e {
            GameEvent::ResourceGained {
                resource, amount, ..
            } => Some((resource, amount)),
            _ => None,
        })
        .collect();
    prop_assert_eq!(&gains, &contents, "{:?} {:?}", command, events);
    check_income(rules, (before, after), &events[day_at..turn_at])?;
    check_timed(rules, before, (events, turn_at), after.day())?;
    let lost: Vec<(ResourceId, u32)> = events[..day_at]
        .iter()
        .filter_map(|e| match *e {
            GameEvent::ResourceLost {
                resource, amount, ..
            } => Some((resource, amount)),
            _ => None,
        })
        .collect();
    // A loss takes what the treasury holds, never more (ADV-RWD-001).
    prop_assert_eq!(lost.len(), losses.len());
    for (&(resource, amount), &(r, most)) in lost.iter().zip(&losses) {
        prop_assert!(
            resource == r && amount <= most,
            "{:?} of {:?}",
            lost,
            losses
        );
    }
    // E08 T64b: a visit's gains come with an object leaving the map, a find emptied or an event
    // fired.
    let removed = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectRemoved { .. }
                    | AdventureEventKind::EventFired { .. },
                ..
            })
        )
    }) || emptied(before, after).next().is_some()
        || weekly_emptied(before, after).next().is_some()
        || matches!(
            command,
            GameCommand::Answer(Answer::Chest(ChestChoice::Gold))
        );
    // E08 T86b1: `BuildBoat` pays its Shipyard's price (ADV-SHY-003).
    let boat = match *command {
        GameCommand::Adventure(AdventureCommand::BuildBoat { object_type, .. }) => {
            match rules.adventure().object_type(object_type).map(|t| &t.kind) {
                Some(ObjectKind::Shipyard { price, .. }) => Some(price),
                _ => None,
            }
        }
        // E09 T59a: a town's boat, the part's price (TWN-SHY-001).
        GameCommand::Town(TownCommand::BuildBoat { .. }) => {
            rules.towns().params().map(|params| &params.boat_price)
        }
        _ => None,
    };
    // E09 T18b2b: a town's build pays its building's price (TWN-BLD-006).
    let build = match *command {
        GameCommand::Town(TownCommand::Build { town, building }) => before
            .towns()
            .get(town)
            .and_then(|town| rules.towns().town(town.faction()))
            .and_then(|record| record.building(building))
            .map(|building| &building.cost),
        // E09 T59a: a war machine's, its creature's cost (TWN-SMT-001).
        GameCommand::Town(TownCommand::BuyWarMachine { town, building }) => before
            .towns()
            .get(town)
            .and_then(|town| rules.towns().town(town.faction()))
            .and_then(|record| record.building(building))
            .and_then(|building| building.war_machine)
            .and_then(|artifact| rules.core().artifact(artifact))
            .and_then(|artifact| artifact.war_machine)
            .and_then(|creature| rules.core().creature(creature))
            .map(|info| &info.cost),
        _ => None,
    };
    // E09 T70: an upgrade's, the target's cost above the stack's creature's times its count
    // (TWN-UPG-001).
    let upgrade = match *command {
        GameCommand::Town(TownCommand::Upgrade {
            town,
            army,
            slot,
            target,
        }) => {
            let adventure = before.adventure();
            let stacks = match army {
                h3_towns::TownArmy::Visitor => adventure
                    .town_visitor(town)
                    .and_then(|hero| adventure.hero(hero))
                    .map_or(&[][..], |on| &on.army[..]),
                h3_towns::TownArmy::Garrison => adventure.upper_bar(town),
            };
            stacks
                .iter()
                .find(|s| s.slot == slot)
                .map(|s| upgrade_cost(rules, (s.creature, target), s.count))
        }
        // E12 T46: a specialist's away from a town (GAM-MAN-004), the same price.
        GameCommand::Manage(Manage::Upgrade { hero, slot, target }) => hero_anywhere(before, hero)
            .and_then(|on| on.army.iter().find(|s| s.slot == slot))
            .map(|s| upgrade_cost(rules, (s.creature, target), s.count)),
        _ => None,
    };
    // E09 T38a2: a town's hire pays the part's price (TWN-TAV-003); (E09 T40b) a map Tavern's too
    // (GAM-DEC-010); (E09 T49b) a spell book's purchase its own (TWN-GLD-007).
    let hire = match *command {
        GameCommand::Town(TownCommand::Hire { .. })
        | GameCommand::Answer(Answer::Tavern(TavernAnswer::Hire { .. })) => {
            rules.towns().params().map(|params| &params.hire_price)
        }
        GameCommand::Town(TownCommand::BuySpellBook { .. }) => rules
            .towns()
            .params()
            .map(|params| &params.spell_book_price),
        _ => None,
    };
    let accepted = events.iter().find_map(|e| match *e {
        GameEvent::OfferAnswered {
            player,
            accepted: true,
            ..
        } => Some(player),
        _ => None,
    });
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        let mut treasury = before.treasury(player).unwrap().to_vec();
        let mut paid = Vec::new();
        for (at, event) in events.iter().enumerate() {
            match *event {
                GameEvent::ResourceGained {
                    player: owner,
                    resource,
                    amount,
                } => {
                    prop_assert!(
                        removed || !trade_gains.is_empty() || at > day_at,
                        "{:?} without a visit",
                        event
                    );
                    if owner == player {
                        treasury[usize::from(resource.raw())] += amount;
                    }
                }
                GameEvent::ResourcePaid {
                    player: owner,
                    resource,
                    amount,
                } => {
                    // E08 T64b: or a School's choice (GAM-DEC-005) or a University's purchase
                    // (GAM-DEC-006) answered; (E08 T95b) or a hire dialog's purchase (GAM-DEC-008);
                    // (E08 T135b2) or a market's or a Hill Fort's answer (GAM-DEC-011, -013).
                    let answered = matches!(command, GameCommand::Answer(_))
                        && (before.choice(owner).is_some()
                            || before.university(owner).is_some()
                            || trades::trade_open(before, owner).is_some()
                            || hiring(before, owner));
                    prop_assert!(
                        accepted == Some(owner)
                            || answered
                            || boat.is_some()
                            || build.is_some()
                            || upgrade.is_some()
                            || hire.is_some(),
                        "{:?} without an offer",
                        event
                    );
                    if owner == player {
                        treasury[usize::from(resource.raw())] -= amount;
                        paid.push((resource, amount));
                    }
                }
                GameEvent::ResourceLost {
                    player: owner,
                    resource,
                    amount,
                } if owner == player => treasury[usize::from(resource.raw())] -= amount,
                _ => {}
            }
        }
        prop_assert_eq!(after.treasury(player).unwrap(), &treasury[..]);
        if trading && player == trader {
            prop_assert_eq!(&paid[..], &trade_paid[..], "{:?}", command);
        } else if accepted == Some(player) {
            prop_assert_eq!(&paid[..], before.decision(player).unwrap().price());
        } else if let Some(price) = boat.filter(|_| !paid.is_empty()) {
            prop_assert_eq!(&paid[..], &price[..]);
        } else if let Some(price) = build.filter(|_| !paid.is_empty()) {
            prop_assert_eq!(&paid[..], &price[..]);
        } else if let Some(price) = upgrade.as_ref().filter(|_| !paid.is_empty()) {
            prop_assert_eq!(&paid[..], &price[..]);
        } else if let Some(price) = hire.filter(|_| !paid.is_empty()) {
            prop_assert_eq!(&paid[..], &price[..]);
        } else if let Some(choice) = before.choice(player).filter(|_| !paid.is_empty()) {
            prop_assert_eq!(&paid[..], choice.price());
        } else if let Some(visit) = before.university(player).filter(|_| !paid.is_empty()) {
            prop_assert_eq!(&paid[..], &visit.price[..]);
        } else if let GameCommand::Answer(Answer::Hire(HireAnswer::Buy { creature, amount })) =
            *command
            && hiring(before, player)
            && !paid.is_empty()
        {
            // E08 T95b: a purchase's price, the cost of one times the amount (ADV-HIR-002).
            let price: Vec<(ResourceId, u32)> = unit_cost(rules, creature)
                .into_iter()
                .map(|(resource, each)| (resource, each * amount))
                .collect();
            prop_assert_eq!(&paid[..], &price[..]);
        }
    }
    let mut expected = armies(before);
    expected.retain(|&(id, _)| Some(id) != dismissed);
    // E09 T38a2: a hired hero joins with its tavern slot's army as its owner's view showed it
    // (TWN-TAV-003).
    for event in events {
        if let GameEvent::HeroHired {
            player,
            hero,
            slot: Some(slot),
            ..
        } = *event
        {
            let seen = observe(before, rules, Viewer::Player(player));
            let view = seen.tavern.get(usize::from(slot)).cloned().flatten();
            let army = view.filter(|v| v.hero.id == hero).map(|v| v.army);
            let army = army.ok_or_else(|| fail(format!("{event:?} of no slot's hero")))?;
            let at = expected.iter().position(|&(id, _)| id > hero);
            expected.insert(at.unwrap_or(expected.len()), (hero, army));
        }
    }
    // E08 T95b: into the first stack of the creature that takes them within a stack's most, else
    // the first free slot (ADV-ARM-007; a purchase may not fit the first stack).
    let most = rules.adventure().params().max_stack_count();
    for &(hero, creature, count) in &joined {
        let (_, army) = expected.iter_mut().find(|(id, _)| *id == hero).unwrap();
        let fits = |s: &&mut h3_contracts::ArmyStack| {
            s.creature == creature && s.count.saturating_add(count) <= most
        };
        if let Some(stack) = army.iter_mut().find(fits) {
            stack.count += count;
        } else {
            let slot = (0..7).find(|&slot| army.iter().all(|s| s.slot != slot));
            let slot = slot.ok_or_else(|| fail(format!("{hero:?} joined without room")))?;
            let at = army
                .iter()
                .position(|s| s.slot > slot)
                .unwrap_or(army.len());
            army.insert(
                at,
                h3_contracts::ArmyStack {
                    slot,
                    creature,
                    count,
                },
            );
        }
    }
    // E08 T106b1: a Whirlpool's loss (ADV-TEL-006), as `WhirlpoolLoss` tells it: its slot's count
    // less the count lost, the slot emptied at 0 ([`check_whirlpool_losses`] checks the stack).
    for event in events {
        if let GameEvent::Adventure(AdventureEvent {
            kind:
                AdventureEventKind::WhirlpoolLoss {
                    hero,
                    slot,
                    creature,
                    count,
                },
            ..
        }) = *event
        {
            let (_, army) = expected
                .iter_mut()
                .find(|(id, _)| *id == hero)
                .ok_or_else(|| fail(format!("{event:?} of a hero off the map")))?;
            let stack = army
                .iter_mut()
                .find(|s| s.slot == slot)
                .ok_or_else(|| fail(format!("{event:?} of an empty slot")))?;
            prop_assert_eq!(stack.creature, creature);
            prop_assert!(stack.count >= count, "{:?}", event);
            stack.count -= count;
            army.retain(|s| s.count > 0);
        }
    }
    // E08 T116b2: the Sirens' losses (ADV-BON-008), as `SirensLoss` tells them: the slot's count
    // less the count lost, never to 0 ([`check_bonuses`] checks the part kept); the Stables'
    // upgrades (ADV-BON-005), as `CreaturesUpgraded` tells them: the slot's creature made `to`,
    // its count kept.
    for event in events {
        let GameEvent::Adventure(AdventureEvent { kind, .. }) = event else {
            continue;
        };
        let (AdventureEventKind::SirensLoss { hero, slot, .. }
        | AdventureEventKind::CreaturesUpgraded { hero, slot, .. }) = *kind
        else {
            continue;
        };
        let (_, army) = expected
            .iter_mut()
            .find(|(id, _)| *id == hero)
            .ok_or_else(|| fail(format!("{event:?} of a hero off the map")))?;
        let stack = army
            .iter_mut()
            .find(|s| s.slot == slot)
            .ok_or_else(|| fail(format!("{event:?} of an empty slot")))?;
        match *kind {
            AdventureEventKind::SirensLoss {
                creature, count, ..
            } => {
                prop_assert_eq!(stack.creature, creature);
                prop_assert!(stack.count > count, "{:?}", event);
                stack.count -= count;
            }
            AdventureEventKind::CreaturesUpgraded { from, to, .. } => {
                prop_assert_eq!(stack.creature, from);
                stack.creature = to;
            }
            _ => {}
        }
    }
    // E08 T52: a full army: the group held (the army as it was), none of its creature's stacks
    // able to take it within a stack's most (ADV-ARM-007).
    for &(hero, creature, count) in &held {
        let (_, army) = expected.iter().find(|(id, _)| *id == hero).unwrap();
        let most = rules.adventure().params().max_stack_count();
        let slots = rules.adventure().params().army_slots();
        prop_assert_eq!(army.len(), usize::from(slots), "{:?} held with room", hero);
        prop_assert!(
            army.iter()
                .all(|s| s.creature != creature || s.count.saturating_add(count) > most),
            "{:?} held a group its stack takes",
            hero
        );
    }
    // E08 T52: every slot a management command names, told with what it holds after it
    // (GAM-MAN-001).
    for event in events {
        if let GameEvent::StackChanged {
            at:
                ArmySlot {
                    army: ArmyRef::Hero(hero),
                    slot,
                },
            stack,
            ..
        } = *event
        {
            let (_, army) = expected
                .iter_mut()
                .find(|(id, _)| *id == hero)
                .ok_or_else(|| fail(format!("{event:?} of a hero off the map")))?;
            army.retain(|s| s.slot != slot);
            if let Some(stack) = stack {
                prop_assert_eq!(stack.slot, slot);
                let at = army.iter().position(|s| s.slot > slot);
                army.insert(at.unwrap_or(army.len()), stack);
            }
        }
    }
    prop_assert_eq!(expected, armies(after));
    check_groups(before, after, events)
}

/// The object a step visited (E08 T64b), by index: a move's, the live typed object visited from
/// its last tile when it stops before it (ADV-OBJ-003) or from the tile it ends on, the event
/// that fired there; an answer's, the object of the offer, choice or University it answers (none
/// for a town's University, E09 T59b1).
fn visited(before: &GameState, command: &GameCommand, events: &[GameEvent]) -> Option<usize> {
    let adventure = before.adventure();
    let map = adventure.map();
    let live = |indices: &[usize]| {
        indices
            .iter()
            .rev()
            .copied()
            .find(|&i| !adventure.is_removed(i))
    };
    let named = |(object_type, anchor): (ObjectTypeId, TilePos)| {
        let objects = map.objects().iter().enumerate().rev();
        objects
            .filter(|&(i, o)| {
                (o.object_type, o.anchor) == (Some(object_type), anchor) && !adventure.is_removed(i)
            })
            .map(|(i, _)| i)
            .next()
    };
    match command {
        GameCommand::Adventure(AdventureCommand::MoveHero { hero, path }) => {
            if let Some(tile) = fired_at(events) {
                return live(map.events_at(tile));
            }
            let start = adventure.hero(*hero)?.pos;
            let steps = events
                .iter()
                .filter(|e| {
                    matches!(
                        e,
                        GameEvent::Adventure(AdventureEvent {
                            kind: AdventureEventKind::HeroStepped { .. },
                            ..
                        })
                    )
                })
                .count();
            // An event held for its tile's guard stopped the move ([`landing`]): the guard's
            // visit, not an object's.
            if steps > 0 && steps < path.len() && live(map.events_at(path[steps - 1])).is_some() {
                return None;
            }
            let to = if steps < path.len() {
                *path.get(steps)?
            } else {
                path.last().copied().unwrap_or(start)
            };
            // A step toward a hero meets it or fights it: no object is visited there.
            let met = adventure
                .heroes()
                .iter()
                .any(|h| h.pos == to && h.id != *hero);
            if met {
                return None;
            }
            live(map.visited_from(to))
        }
        // E08 T105b2: the entered object under the hero (ADV-TEL-008).
        GameCommand::Adventure(AdventureCommand::Revisit { hero }) => {
            live(map.visited_from(adventure.hero(*hero)?.pos))
        }
        GameCommand::Answer(_) => {
            let player = acting(before);
            if let Some(offer) = before.decision(player) {
                named((offer.object_type, offer.anchor))
            } else if let Some(choice) = before.choice(player) {
                named((choice.object_type, choice.anchor))
            } else {
                // A town's University (E09 T59b1) visits no object.
                match before.university(player)?.place {
                    h3_game::UniversityPlace::Object {
                        object_type,
                        anchor,
                    } => named((object_type, anchor)),
                    h3_game::UniversityPlace::Town(_) => None,
                }
            }
        }
        _ => None,
    }
}

/// Increment 7's invariants after every command (E08 T64b, increment 7's design note §16): a
/// removed object never returns, a hero's once-per-hero marks (of a hero still on the map), a
/// player's knowledge and the emptied objects only grow (ADV-VIS-006, ADV-PIK-009 to -012), and an
/// emptied find, or a looted Pyramid, gives nothing at a later visit: no resource, artifact or
/// spell.
fn check_rewards(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    command: &GameCommand,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let (b, a) = (before.adventure(), after.adventure());
    let objects = 0..b.map().objects().len();
    let players = 0..u8::try_from(before.players()).unwrap();
    for i in objects {
        prop_assert!(!b.is_removed(i) || a.is_removed(i), "object {} returned", i);
        let (Some(was), Some(is)) = (b.visits(), a.visits()) else {
            prop_assert!(b.visits().is_none(), "the visits block went");
            continue;
        };
        prop_assert!(
            !was.is_emptied(i) || is.is_emptied(i),
            "object {} refilled",
            i
        );
        for player in players.clone().map(PlayerId::new) {
            prop_assert!(
                !was.knows(player, i) || is.knows(player, i),
                "{:?} forgot",
                player
            );
        }
        for hero in a.heroes().iter().map(|h| h.id) {
            prop_assert!(
                !was.is_marked(hero, i) || is.is_marked(hero, i),
                "{:?} unmarked",
                hero
            );
        }
    }
    let Some(index) = visited(before, command, events) else {
        return Ok(());
    };
    let finds = matches!(
        b.object(index)
            .and_then(|o| o.object_type)
            .and_then(|ty| rules.adventure().object_type(ty))
            .map(|ty| &ty.kind),
        Some(ObjectKind::Find(_) | ObjectKind::Pyramid(_))
    );
    if finds && b.visits().is_some_and(|v| v.is_emptied(index)) {
        let gives = events.iter().any(|e| {
            matches!(
                e,
                GameEvent::ResourceGained { .. }
                    | GameEvent::HeroChanged {
                        change: HeroChange::AddArtifact(_) | HeroChange::LearnSpell(_),
                        ..
                    }
            )
        });
        prop_assert!(!gives, "emptied object {} gave {:?}", index, events);
    }
    Ok(())
}

/// The objects a step emptied (E08 T64b; ADV-PIK-009 to -012, ADV-TCH-008): a find searched,
/// the Pyramid looted, by index.
fn emptied<'s>(before: &'s GameState, after: &'s GameState) -> impl Iterator<Item = usize> + 's {
    let is = |state: &GameState, i| state.adventure().visits().is_some_and(|v| v.is_emptied(i));
    (0..before.adventure().map().objects().len()).filter(move |&i| !is(before, i) && is(after, i))
}

/// The weekly objects a visit emptied between `before` and `after` (E08 T86b1; ADV-WEK-001 to
/// -003): full before, empty after.
fn weekly_emptied<'s>(
    before: &'s GameState,
    after: &'s GameState,
) -> impl Iterator<Item = usize> + 's {
    let amount = |state: &GameState, i| state.adventure().weekly(i).map_or(0, |w| w.amount);
    let weeklies = before.adventure().map().weeklies().iter().copied();
    weeklies.filter(move |&i| amount(before, i) > 0 && amount(after, i) == 0)
}

/// The finds that left the map between `before` and `after` (E08 T75b; ADV-PIK-014 to -016): a
/// sea pickup leaves at its visit instead of being emptied, so its gains come at its removal.
fn left<'s>(
    rules: &'s GameRuleset,
    before: &'s GameState,
    after: &'s GameState,
) -> impl Iterator<Item = usize> + 's {
    let map = before.adventure().map();
    (0..map.objects().len()).filter(move |&i| {
        let ty = map.objects()[i].object_type;
        let kind = ty
            .and_then(|ty| rules.adventure().object_type(ty))
            .map(|ty| &ty.kind);
        !before.adventure().is_removed(i)
            && after.adventure().is_removed(i)
            && matches!(kind, Some(ObjectKind::Find(find)) if find.leaves)
    })
}

/// Resources and their amounts, in order.
type Amounts = Vec<(ResourceId, u32)>;

/// Increment 7's resource gains of a visit outside a battle (E08 T64b; ADV-PIK-005, ADV-PIK-009
/// to -012): a chest's gold when its choice takes it, a find's at the visit that empties it; the
/// records' are [`records`]', the piles' and monsters' [`check_conservation`]'s.
fn visit_gains(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    command: &GameCommand,
    events: &[GameEvent],
) -> Amounts {
    let chest = (0..before.players()).find_map(|p| {
        let player = PlayerId::new(u8::try_from(p).unwrap());
        match before.choice(player).map(|c| &c.kind) {
            Some(&ChoiceKind::Chest { gold, .. }) if after.choice(player).is_none() => Some(gold),
            _ => None,
        }
    });
    let gold = matches!(
        command,
        GameCommand::Answer(Answer::Chest(ChestChoice::Gold))
    );
    let mut gains: Amounts = chest.filter(|_| gold).into_iter().collect();
    // E08 T86b1: a weekly object's resource and amount at the visit that empties it (ADV-WEK-001
    // to -003).
    for i in weekly_emptied(before, after) {
        let weekly = before.adventure().weekly(i).unwrap();
        gains.push((weekly.resource, weekly.amount));
    }
    // A find's (find_gains).
    find_gains(rules, (before, after), events, &mut gains);
    gains
}

/// The finds a step emptied or that left the map, their gains added to `gains` ([`visit_gains`];
/// since E08 T129a also a battle's held visit, [`check_unowned_battle_end`]): a find's artifact
/// when its hero receives it, with a fixed entry's resources (E08 T72), else what the artifact
/// turns into (the Corpse's gold, the Wagon's own resources, nothing when it is lost), or its
/// resources; (E08 T75b) a find that leaves, at its removal.
fn find_gains(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    gains: &mut Amounts,
) {
    let map = before.adventure().map();
    for i in emptied(before, after).chain(left(rules, before, after)) {
        let o = &map.objects()[i];
        let ty = o
            .object_type
            .and_then(|ty| rules.adventure().object_type(ty));
        let turn = match ty.map(|ty| &ty.kind) {
            Some(ObjectKind::Find(find)) => find.full_backpack.as_ref(),
            _ => None,
        };
        let received = |artifact: ArtifactTypeId| {
            events.iter().any(|e| {
                matches!(e, GameEvent::HeroChanged {
                    change: HeroChange::AddArtifact(item), ..
                } if item.artifact == artifact)
            })
        };
        match (o.resolved.artifact(), turn) {
            (Some(artifact), Some(Turn::Drawn)) if received(artifact) => {}
            (Some(artifact), _) if received(artifact) => gains.extend(o.contents.iter().copied()),
            (Some(_), Some(Turn::Give(resources))) => gains.extend(resources.iter().copied()),
            (Some(_), Some(Turn::Stays | Turn::Lost) | None) => {}
            (Some(_), Some(Turn::Drawn)) | (None, _) => gains.extend(o.contents.iter().copied()),
        }
    }
}

/// A reward record's resources that `event` gives (E08 T64b; ADV-RWD-001, ADV-PIK-013,
/// ADV-OBJ-007), added to `gains` (its positive amounts) and `losses` (its negative ones): a
/// box's as it leaves the map, an event's as it fires unless its guards stand (their battle gives
/// it).
fn records(
    (before, after): (&GameState, &GameState),
    event: &GameEvent,
    (gains, losses): (&mut Amounts, &mut Amounts),
) {
    let map = before.adventure().map();
    let mut give = |record: &RewardRecord| {
        for &(resource, amount) in &record.resources {
            let into = if amount < 0 {
                &mut *losses
            } else {
                &mut *gains
            };
            into.push((resource, amount.unsigned_abs()));
        }
    };
    let GameEvent::Adventure(AdventureEvent { kind, .. }) = *event else {
        return;
    };
    match kind {
        AdventureEventKind::ObjectRemoved {
            object_type,
            anchor,
        } => {
            let left = map.objects().iter().enumerate().filter(|&(i, o)| {
                (o.object_type, o.anchor) == (Some(object_type), anchor)
                    && !before.adventure().is_removed(i)
                    && after.adventure().is_removed(i)
            });
            for (_, o) in left {
                if let Holds::Record(record) = &o.holds {
                    give(record);
                }
            }
        }
        AdventureEventKind::EventFired { tile, .. } => {
            let live = map.events_at(tile).iter().rev();
            let fired = live.copied().find(|&i| !before.adventure().is_removed(i));
            let fired = fired.map(|i| (i, &map.objects()[i]));
            if let Some((i, o)) = fired
                && let Holds::Event(event) = &o.holds
                && before.adventure().guards_left(i).is_empty()
            {
                give(&event.record);
            }
        }
        _ => {}
    }
}

/// The army dialogs' groups (E08 T52; GAM-DEC-004): a dialog opens with the group whole in its
/// slot 0, as told; a slot of a group changes as told (`StackChanged`); a closed dialog's group
/// is lost, each stack it held told in slot order after the dialog's close; nothing else
/// changes a group. (E08 T86b1) An own mine's Leave Guards dialog opens empty, then with each of
/// the mine's guard stacks as told, and its close keeps the group as the mine's guards
/// (ADV-MIN-002, GAM-DEC-004 amended; [`check_mine_guards`]): nothing is lost.
/// Whether a command's `events` hold a check's defeat or the game's end (E10 T4: GAM-END-003,
/// -007): the defeat's steps, the decisions it drops and the turn passed on are `h3_game`'s tests'
/// (`tests::end`), so the oracles of a command's own effects pass such a command over.
fn end_told(events: &[GameEvent]) -> bool {
    events.iter().any(|e| {
        matches!(
            e,
            GameEvent::PlayerDefeated { .. } | GameEvent::GameOver { .. }
        )
    })
}

/// `events` but the days without a town a check tells (E10 T4: GAM-END-002).
fn undated(events: &[GameEvent]) -> Vec<GameEvent> {
    events
        .iter()
        .filter(|e| {
            !matches!(
                e,
                GameEvent::LastTownLost { .. } | GameEvent::DaysLeft { .. }
            )
        })
        .copied()
        .collect()
}

/// Whether the next check defeats a player (E10 T4; GAM-END-001, -002): one not defeated with no
/// town and either no hero or its days without a town out. Every accepted command's check then
/// changes what a probe of it shows (a dropped decision, the game's end), so the listings that
/// read a probe's decision are the end's tests'.
fn defeat_pending(state: &GameState) -> bool {
    let adventure = state.adventure();
    (0..state.players())
        .map(|p| PlayerId::new(u8::try_from(p).unwrap()))
        .filter(|&p| state.defeated(p).is_none())
        .any(|p| {
            let towns = (adventure.map().towns().iter()).any(|&i| adventure.owner(i) == Some(p));
            let heroes = adventure.heroes().iter().any(|h| h.owner == p)
                || (adventure.town_heroes().iter()).any(|(_, h)| h.owner == p);
            !towns && (!heroes || state.days_without_town(p) == Some(0))
        })
}

fn check_groups(
    before: &GameState,
    after: &GameState,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    if end_told(events) {
        return Ok(());
    }
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        let group = |state: &GameState| {
            state
                .army_dialog(player)
                .map(|(hero, group)| (hero, group.to_vec()))
        };
        let mut expected = group(before);
        let mut lost = Vec::new();
        let mut mine = before.leave_guards(player).is_some();
        for event in events {
            match *event {
                GameEvent::LeaveGuardsOpened {
                    player: owner,
                    hero,
                    ..
                } if owner == player => {
                    prop_assert!(expected.is_none(), "{:?} with a dialog open", event);
                    expected = Some((hero, Vec::new()));
                    mine = true;
                }
                // E08 T62b1: one event per stack of the group at its opening, in slot order (a
                // join's one stack in slot 0; a reward record's at their slots).
                GameEvent::ArmyDialogOpened {
                    player: owner,
                    hero,
                    stack,
                } if owner == player => match &mut expected {
                    Some((open, group))
                        if *open == hero && group.last().map_or(mine, |s| s.slot < stack.slot) =>
                    {
                        group.push(stack);
                    }
                    _ => {
                        prop_assert!(expected.is_none(), "{:?} with a dialog open", event);
                        expected = Some((hero, vec![stack]));
                    }
                },
                GameEvent::StackChanged {
                    player: owner,
                    at:
                        ArmySlot {
                            army: ArmyRef::Group,
                            slot,
                        },
                    stack,
                } if owner == player => {
                    let (_, group) = expected
                        .as_mut()
                        .ok_or_else(|| fail(format!("{event:?} without a dialog")))?;
                    group.retain(|s| s.slot != slot);
                    if let Some(stack) = stack {
                        prop_assert_eq!(stack.slot, slot);
                        let at = group.iter().position(|s| s.slot > slot);
                        group.insert(at.unwrap_or(group.len()), stack);
                    }
                }
                GameEvent::DecisionClosed { player: owner } if owner == player => {
                    if let Some((_, group)) = expected.take()
                        && !mine
                    {
                        lost = group;
                    }
                    mine = false;
                }
                GameEvent::GroupLost {
                    player: owner,
                    stack,
                    ..
                } if owner == player => {
                    prop_assert!(!lost.is_empty(), "{:?} without a group", event);
                    prop_assert_eq!(lost.remove(0), stack);
                }
                _ => {}
            }
        }
        prop_assert!(
            lost.is_empty(),
            "{:?}'s group not told lost: {:?}",
            player,
            lost
        );
        prop_assert_eq!(group(after), expected);
    }
    Ok(())
}

/// A week's step (E08 T86b1; ADV-WEK-001 to -003, ADV-MON-013; increment 9's design note §15):
/// after a `WeekStarted` every weekly object is full, its marks kept (a Windmill one of its
/// resources and an amount within its bounds, a Water Wheel its later weeks' amount, a Garden one
/// of its gifts), (E08 T96b1) every dwelling full and every camp drawn anew
/// ([`check_dwellings_week`]), and every wandering monster that stood before grew: one that grows to
/// `v + ⌊v × growth_bp ÷ 10 000⌋`, at most `growth_cap` creatures (`v` its count in growth units
/// with its fraction), as count and fraction; one that does not grow keeps its count.
fn check_week(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    if !events
        .iter()
        .any(|e| matches!(e, GameEvent::WeekStarted { .. }))
    {
        return Ok(());
    }
    let (part, b, a) = (rules.adventure(), before.adventure(), after.adventure());
    for &i in b.map().weeklies() {
        let (was, now) = (b.weekly(i).unwrap(), a.weekly(i).unwrap());
        prop_assert_eq!(now.marks, was.marks);
        let ty = b.map().objects()[i].object_type.unwrap();
        let full = match &part.object_type(ty).unwrap().kind {
            ObjectKind::Windmill { resources, amount } => {
                resources.contains(&now.resource) && (amount[0]..=amount[1]).contains(&now.amount)
            }
            ObjectKind::WaterWheel {
                resource, later, ..
            } => (now.resource, now.amount) == (*resource, *later),
            ObjectKind::Garden { gifts } => gifts.contains(&(now.resource, now.amount)),
            _ => false,
        };
        prop_assert!(full, "weekly object {} after a week's start: {:?}", i, now);
    }
    check_dwellings_week(rules, after)?;
    let Some(params) = part.params().monsters() else {
        return Ok(());
    };
    let unit = u64::from(params.growth_unit());
    let (most, rate) = (
        u64::from(params.growth_cap()) * unit,
        u64::from(params.growth_bp()),
    );
    for (i, o) in all_objects(before) {
        let Some(monster) = o.monster.as_ref().filter(|_| !b.is_removed(i)) else {
            continue;
        };
        let count = u64::from(b.monster_count(i).unwrap());
        let now = (
            u64::from(a.monster_count(i).unwrap()),
            u64::from(a.fraction(i)),
        );
        if monster.no_growth {
            prop_assert_eq!(now.0, count);
            continue;
        }
        let value = count * unit + u64::from(b.fraction(i));
        let grown = (value + value * rate / 10_000).min(most);
        prop_assert_eq!(now, (grown / unit, grown % unit), "monster {}", i);
    }
    Ok(())
}

/// After a week's step (E08 T96b1; ADV-DWL-003, ADV-RFG-001, increment 10's design note §9, §14):
/// every dwelling full, owned or not, read apart from the engine's week: each of its kind's
/// creatures its growth, its guards one stack by slot from 0 of each creature of the part's
/// `guard_level` or more, `guard_factor` times its growth, in its kind's order; every Refugee
/// Camp's creature a random monster of its kind's levels (ADV-MON-003's set, read from the core:
/// its level within them, no war machine, none of [`CAMP_NOT_RANDOM`]), its count that creature's
/// growth.
pub(super) fn check_dwellings_week(
    rules: &GameRuleset,
    after: &GameState,
) -> Result<(), TestCaseError> {
    let (core, part, a) = (rules.core(), rules.adventure(), after.adventure());
    let growth = |creature: CreatureTypeId| u32::from(core.creature(creature).unwrap().growth);
    for &i in a.map().dwellings() {
        // A dwelling is an object of the static map (`StaticMap::dwellings`), never one added in
        // play.
        let ty = a.map().objects()[i].object_type.unwrap();
        let Some(ObjectKind::Dwelling { creatures, .. }) = part.object_type(ty).map(|t| &t.kind)
        else {
            return Err(fail(format!("dwelling {i} of no dwelling's type")));
        };
        let counts: Vec<u32> = creatures.iter().map(|&c| growth(c)).collect();
        prop_assert_eq!(a.dwelling_counts(i).unwrap(), &counts[..], "dwelling {}", i);
        let params = part.params().dwellings().unwrap();
        let guards: Vec<h3_contracts::ArmyStack> = (0..)
            .zip(
                creatures
                    .iter()
                    .filter(|&&c| core.creature(c).unwrap().level >= params.guard_level),
            )
            .map(|(slot, &creature)| h3_contracts::ArmyStack {
                slot,
                creature,
                count: u32::from(params.guard_factor.get()) * growth(creature),
            })
            .collect();
        prop_assert_eq!(a.dwelling_guards(i), guards, "dwelling {}", i);
    }
    // The six creatures the original's draw leaves out (its ids 132 to 137, ADV-MON-003), named
    // here apart from the part's `not_random_monsters`, which the engine's draw reads.
    let not_random = CAMP_NOT_RANDOM.map(|key| core.creature_by_key(key).unwrap());
    for &i in a.map().camps() {
        // A camp is an object of the static map (`StaticMap::camps`), never one added in play.
        let ty = a.map().objects()[i].object_type.unwrap();
        let Some(&ObjectKind::RefugeeCamp { levels }) = part.object_type(ty).map(|t| &t.kind)
        else {
            return Err(fail(format!("camp {i} of no camp's type")));
        };
        let (creature, count) = a.camp(i).unwrap();
        // ADV-RFG-001's set read from the core, not from `random_monsters` (the pool the engine
        // draws from, which `check_camps` already reads after every command).
        let info = core.creature(creature).unwrap();
        prop_assert!(
            (levels[0]..=levels[1]).contains(&info.level)
                && !info.flags.contains(CreatureFlag::WarMachine)
                && !not_random.contains(&creature),
            "camp {}: {:?} of level {} not of the camp's set, levels {:?}",
            i,
            creature,
            info.level,
            levels
        );
        prop_assert_eq!(count, growth(creature), "camp {}", i);
    }
    Ok(())
}

/// The creatures a Refugee Camp never holds besides the war machines (ADV-RFG-001, ADV-MON-003:
/// the original's `random_creature_by_level` draws among its ids 0 to 144 without 132 to 137), by
/// key, for [`check_dwellings_week`].
const CAMP_NOT_RANDOM: [&str; 6] = [
    "ab:azure_dragon",
    "ab:crystal_dragon",
    "ab:faerie_dragon",
    "ab:rust_dragon",
    "ab:enchanter",
    "ab:sharpshooter",
];

/// The towns across a command (E09 T9b1; the town epic's design note §18): every town has one
/// owner, the adventure's (the store of towns holds none, ADR-0028), a player of the game or
/// none; it changes only by the town's capture, told by one `TownCaptured` naming the new owner
/// (TWN-CAP-001, -003), and a captured town's garrison is empty (its leftovers lost with it,
/// design §11); the store keeps the number of towns and each record's faction, and a record
/// changes only by the Capitol's limit at a capture (TWN-CAP-002), since E09 T18b2b by a build
/// (one `TownBuilt` of the town: its building with what it brings and the day's mark, no capture
/// in the same command; TWN-BLD-004, -005), since E09 T19b by a town event's builds at its
/// owner's turn start (a `TownBuilt` with the event's place each, in their order, without the
/// mark; TWN-EVT-003) or by the day's start, which clears every mark, each told by `TownChanged` (since E09 T18b2a each viewer's, all with the town's Capitol as the store
/// has it after).
fn check_towns(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    command: &GameCommand,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let (adventure, part) = (after.adventure(), rules.towns());
    let players = after.players();
    prop_assert_eq!(after.towns().len(), adventure.map().towns().len());
    prop_assert_eq!(after.towns().len(), before.towns().len());
    for (place, &i) in adventure.map().towns().iter().enumerate() {
        let town = town_id(place);
        let (was, now) = (before.adventure().owner(i), adventure.owner(i));
        prop_assert!(
            now.is_none_or(|p| p.index() < players),
            "{:?}: {:?}",
            town,
            now
        );
        let captured: Vec<PlayerId> = events
            .iter()
            .filter_map(|e| match e {
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::TownCaptured { town: t, owner, .. },
                    ..
                }) if *t == town => Some(*owner),
                _ => None,
            })
            .collect();
        if captured.is_empty() {
            prop_assert_eq!(was, now, "{:?} changed owner untold", town);
        } else {
            prop_assert_eq!(&captured, &[now.unwrap()], "{:?}", town);
            prop_assert_ne!(was, now, "{:?} captured by its owner", town);
            prop_assert_eq!(adventure.town_garrison(i), Some(&[][..]), "{:?}", town);
        }
        let (old, new) = (before.towns().get(town), after.towns().get(town));
        let (old, new) = (old.unwrap(), new.unwrap());
        prop_assert_eq!(old.faction(), new.faction());
        let changed: Vec<(PlayerId, bool)> = events
            .iter()
            .filter_map(|e| match *e {
                GameEvent::TownChanged {
                    player,
                    town: t,
                    capitol,
                    ..
                } if t == town => Some((player, capitol)),
                _ => None,
            })
            .collect();
        // Each viewer's last `TownChanged` tells the Capitol as the command left it: a siege won
        // tells the old owner the town after the garrison's battle, then after the capture and
        // its Capitol's limit (TWN-CAP-002; CI's counterexample on E08 T107's pull request).
        let capitol = after.towns().capitol(town, part);
        let last = |k: usize, p: PlayerId| changed[k + 1..].iter().all(|&(q, _)| q != p);
        prop_assert!(
            changed
                .iter()
                .enumerate()
                .all(|(k, &(p, c))| !last(k, p) || c == capitol),
            "{:?}: {:?}",
            town,
            changed
        );
        // E09 T18b2b: a build adds its building and what it brings with the day's mark
        // (TWN-BLD-004, -005), told as `TownBuilt`; the day's start clears every mark. (E09
        // T19b) A town event's buildings (TWN-EVT-003), each told as `TownBuilt` with the event's
        // place at the owner's turn start ([`check_timed`]), add theirs in their order without
        // the mark; a build or an event's builds alone in a command, none standing before it.
        let built: Vec<(BuildingId, Option<u16>)> = events
            .iter()
            .filter_map(|e| match *e {
                GameEvent::TownBuilt {
                    town: t,
                    building,
                    event,
                    ..
                } if t == town => Some((building, event)),
                _ => None,
            })
            .collect();
        let commanded = built.iter().any(|&(_, event)| event.is_none());
        prop_assert!(!commanded || built.len() == 1, "{:?}: {:?}", town, built);
        let day_started = events
            .iter()
            .any(|e| matches!(e, GameEvent::DayStarted { .. }));
        if !built.is_empty() {
            prop_assert!(captured.is_empty(), "{:?} built and captured", town);
            let mut standing = old.clone();
            for &(building, _) in &built {
                prop_assert!(
                    !standing.built().contains(building),
                    "{:?}: {:?} built again",
                    town,
                    building
                );
                let set = h3_towns::built_with(&standing, part, building);
                prop_assert!(set.is_some(), "{:?}: {:?}", town, building);
                standing = h3_towns::Town::new(standing.faction(), set.unwrap(), old.forbidden());
            }
            prop_assert_eq!(new.built(), standing.built());
            prop_assert_eq!(new.forbidden(), old.forbidden());
            // E09 T84: the Grail's building reads no day's mark (TWN-GRB-001), and sets it.
            let grail = (part.town(old.faction()).unwrap().building(built[0].0))
                .is_some_and(|b| b.roles.grail);
            if commanded {
                prop_assert!(
                    (grail || !old.built_today()) && new.built_today(),
                    "{:?}",
                    town
                );
            } else {
                let mark = old.built_today() && !day_started;
                prop_assert_eq!(new.built_today(), mark, "{:?} marked by an event", town);
            }
        }
        if day_started {
            prop_assert!(
                !new.built_today(),
                "{:?} marked after the day's start",
                town
            );
        }
        // E09 T26a1: a town's counts move with a week's start (its growth, the month's after it,
        // since E09 T26b a neutral garrison's week; TWN-GRO-003, -004, -006), a build's first
        // creatures (TWN-GRO-005), a town event's creatures (TWN-EVT-004) and (E09 T27) a purchase
        // only; (E09 T26b) its
        // Portal with a week's start, a build, a capture or a dwelling's flag for its owner
        // (TWN-GRO-007); each told to an owner, whose view shows them (TWN-VEW-004); the rest of
        // the record as before.
        let week = events
            .iter()
            .any(|e| matches!(e, GameEvent::WeekStarted { .. }));
        // E09 T27: a purchase in the town's hire dialog joins its garrison (its slot's
        // `StackChanged`, no battle) and lowers one index's count or its Portal's, the Portal's
        // creature kept (TWN-REC-001, -002; `check_hire` checks the amount); since E09 T28a its
        // garrison hero's army when one holds the town (the upper bar; found by E08 T116b1's
        // draws, as `check_hire`'s).
        let held = before
            .adventure()
            .town_hero(town)
            .map(|h| ArmyRef::Hero(h.id));
        let bought = !events
            .iter()
            .any(|e| matches!(e, GameEvent::BattleStarted { .. }))
            && events.iter().any(|e| {
                matches!(*e, GameEvent::StackChanged {
                    at: ArmySlot { army, .. },
                    ..
                } if army == ArmyRef::Garrison(town) || Some(army) == held)
            });
        // E09 T29b (design §55): a purchase lowers what it sold by its amount, never more than was
        // held: a purchase never drives a count below 0 (`check_hire` refuses one above the most;
        // `bought` is also a management's or a hero's move into the garrison: no amount).
        let amount = match *command {
            GameCommand::Answer(Answer::Hire(HireAnswer::Buy { amount, .. })) if bought => {
                Some(amount)
            }
            _ => None,
        };
        let fired = events
            .iter()
            .any(|e| matches!(*e, GameEvent::TownEventFired { town: t, .. } if t == town));
        // E09 T29b (design §47): the Plague never raises a count: its month takes the week's
        // growth again and halves (TWN-GRO-004, `TWN-QUIRK-9` on or off), so a town no event of the
        // command reached holds at most each count it held before the week.
        let plague = events.iter().any(|e| {
            matches!(
                e,
                GameEvent::MonthStarted {
                    kind: MonthKind::Plague,
                    ..
                }
            )
        });
        if plague && !fired && built.is_empty() {
            prop_assert!(
                (0..h3_towns::MAX_CREATURE_INDEXES).all(|i| new.available(i) <= old.available(i)),
                "{:?}: the Plague raised {:?} to {:?}",
                town,
                old.counts(),
                new.counts()
            );
        }
        if old.counts() != new.counts() {
            prop_assert!(
                week || !built.is_empty() || fired || bought,
                "{:?}'s counts moved without a week, a build, an event or a purchase",
                town
            );
            if !(week || !built.is_empty() || fired) {
                let lowered: Vec<usize> = (0..h3_towns::MAX_CREATURE_INDEXES)
                    .filter(|&i| old.available(i) != new.available(i))
                    .collect();
                prop_assert!(
                    lowered.len() == 1 && new.available(lowered[0]) < old.available(lowered[0]),
                    "{:?}: a purchase moved {:?}",
                    town,
                    lowered
                );
                let (was, is) = (old.available(lowered[0]), new.available(lowered[0]));
                prop_assert_eq!(amount, Some(u32::from(was - is)), "{:?}", town);
            }
        }
        if old.portal() != new.portal() {
            let flagged = events.iter().any(|e| match e {
                GameEvent::Adventure(AdventureEvent {
                    kind:
                        AdventureEventKind::ObjectFlagged {
                            object_type, owner, ..
                        },
                    ..
                }) => {
                    Some(*owner) == now
                        && matches!(
                            rules.adventure().object_type(*object_type).map(|t| &t.kind),
                            Some(ObjectKind::Dwelling { .. })
                        )
                }
                _ => false,
            });
            let bought = bought
                && matches!((old.portal(), new.portal()), (Some(o), Some(n))
                    if o.creature == n.creature
                        && n.count < o.count
                        && amount == Some(u32::from(o.count - n.count)));
            prop_assert!(
                week || !built.is_empty() || !captured.is_empty() || flagged || bought,
                "{:?}'s Portal moved without a week, a build, a capture, a flag or a purchase",
                town
            );
        }
        let counted = old.counts() != new.counts() || old.portal() != new.portal();
        if let Some(owner) = now.filter(|_| counted) {
            prop_assert!(
                changed.iter().any(|&(p, _)| p == owner),
                "{:?}'s counts or Portal moved untold to its owner",
                town
            );
        }
        // E09 T49a1 (T49b's CI): the Mana Vortex's week flag (TWN-GLD-009) is cleared when it
        // gives one of the town's heroes its points (a `SetSpellPoints` told for its visitor or
        // garrison hero: a visit's end, an opening, a build, a hire), set again at a week's
        // start, and told to the town's owner.
        if old.vortex() != new.vortex() {
            let heroes = [
                adventure.town_visitor(town),
                adventure.town_hero(town).map(|h| h.id),
            ];
            let gave = events.iter().any(|e| {
                matches!(*e, GameEvent::HeroChanged { hero, change: HeroChange::SetSpellPoints(_), .. }
                    if heroes.contains(&Some(hero)))
            });
            prop_assert!(
                if old.vortex() { gave } else { week },
                "{:?}'s Vortex flag moved without its gift or a week",
                town
            );
            if let Some(owner) = now {
                let told = changed.iter().any(|&(p, _)| p == owner);
                prop_assert!(told, "{:?}'s Vortex flag moved untold to its owner", town);
            }
        }
        // E09 T68b: the Mystic Pond's week (TWN-PND-001) moves only with a week's start, which
        // draws it for every town with a Pond ever built and clears it for every other (unless a
        // build of the command came after the draw), told to the town's owner.
        if week && built.is_empty() {
            let pond = h3_towns::has_pond(new, part);
            prop_assert_eq!(new.pond().is_some(), pond, "{:?}'s Pond's week", town);
        }
        if old.pond() != new.pond() {
            prop_assert!(week, "{:?}'s Pond's week moved without a week", town);
            if let Some(owner) = now {
                let told = changed.iter().any(|&(p, _)| p == owner);
                prop_assert!(told, "{:?}'s Pond's week moved untold to its owner", town);
            }
        }
        let with_old_counts = (0..h3_towns::MAX_CREATURE_INDEXES)
            .fold(new.clone(), |t, index| {
                t.with_available(index, old.available(index))
            })
            .with_portal(old.portal())
            .with_vortex(old.vortex())
            .with_pond(old.pond());
        if *old != with_old_counts {
            let cleared = day_started && old.built_today();

            prop_assert!(
                !captured.is_empty() || !built.is_empty() || cleared,
                "{:?} rebuilt without a capture, a build or the day's start",
                town
            );
            prop_assert!(!changed.is_empty(), "{:?} rebuilt untold", town);
        }
    }
    Ok(())
}

/// A Leave Guards dialog's close (E08 T86b1; ADV-MIN-002, GAM-DEC-004 amended, increment 9's
/// design note §15's `Step::Garrison`): the group as it stood becomes the mine's guards, by slot
/// (empty: none), and the mine stays its owner's.
fn check_mine_guards(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
) -> Result<(), TestCaseError> {
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        let (Some((object_type, anchor)), Some((_, group))) =
            (before.leave_guards(player), before.army_dialog(player))
        else {
            continue;
        };
        if after.army_dialog(player).is_some() {
            continue;
        }
        let map = before.adventure().map();
        let index = map
            .objects()
            .iter()
            .position(|o| (o.object_type, o.anchor) == (Some(object_type), anchor))
            .unwrap();
        prop_assert_eq!(
            after.adventure().mine_guards(rules.adventure(), index),
            group.to_vec()
        );
        prop_assert_eq!(after.adventure().owner(index), Some(player));
    }
    Ok(())
}

/// The creatures of `armies`, by creature, as `state` has them (E08 T52).
fn creatures(state: &GameState, armies: &[ArmyRef]) -> Vec<(CreatureTypeId, u64)> {
    let mut all: Vec<(CreatureTypeId, u64)> = Vec::new();
    for &army in armies {
        for slot in 0..7 {
            if let Some(stack) = stack_at(state, ArmySlot { army, slot }) {
                match all.iter_mut().find(|(c, _)| *c == stack.creature) {
                    Some((_, n)) => *n += u64::from(stack.count),
                    None => all.push((stack.creature, u64::from(stack.count))),
                }
            }
        }
    }
    all.sort_unstable();
    all
}

/// The artifacts `heroes` wear and carry, as type and scroll spell, sorted (E08 T52).
fn artifacts(state: &GameState, heroes: &[HeroId]) -> Vec<(u16, Option<u16>)> {
    let mut all: Vec<_> = heroes
        .iter()
        .flat_map(|&id| {
            let d = state.hero(id).unwrap();
            d.worn
                .iter()
                .flatten()
                .chain(&d.backpack)
                .map(|item| (item.artifact.raw(), item.spell.map(|s| s.raw())))
                .collect::<Vec<_>>()
        })
        .collect();
    all.sort_unstable();
    all
}

/// The armies an army command names (E08 T52): the stack's, and the target's if another.
fn named(command: &ArmyCommand) -> Vec<ArmyRef> {
    let (from, to) = match *command {
        ArmyCommand::Move { from, to } | ArmyCommand::Split { from, to, .. } => (from, Some(to)),
        ArmyCommand::Dismiss { at } => (at, None),
    };
    let mut armies = vec![from.army];
    armies.extend(to.map(|to| to.army).filter(|&army| army != from.army));
    armies
}

/// A management command's effects (E08 T52; GAM-MAN-001, ADV-ARM-001 to -006, HER-ART-005,
/// HER-ART-006), beside the told slots and hero changes [`check_conservation`] checks: it opens
/// and closes no decision; no hero moves or loses points; an army command changes only the armies
/// it names, which hold the same creatures but a dismissed stack, which leaves; a formation or a
/// flag changes only its hero's, as told; an artifact's move keeps the artifacts of the heroes it
/// names, an assembly turns its combination's parts into it, a disassembly the combination into
/// its parts; since E12 T46 an upgrade turns the creature of its one stack into its hero's
/// specialty's target ([`check_specialist`]).
fn check_management(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    player: PlayerId,
    command: &Manage,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    if end_told(events) {
        return Ok(());
    }
    let events = &undated(events)[..];
    prop_assert_eq!(before.meeting(player), after.meeting(player));
    prop_assert_eq!(
        before.army_dialog(player).map(|(hero, _)| hero),
        after.army_dialog(player).map(|(hero, _)| hero)
    );
    // E08 T116b1: an exchange too (GAM-DEC-009).
    prop_assert_eq!(before.exchange(player), after.exchange(player));
    let armies = match command {
        Manage::Army(army) => named(army),
        Manage::Upgrade { hero, .. } => vec![ArmyRef::Hero(*hero)],
        _ => Vec::new(),
    };
    // E09 T38b2: a dismissed hero leaves the map (GAM-MAN-003), the others stay as they were.
    let dismissed = match *command {
        Manage::Dismiss { hero } => Some(hero),
        _ => None,
    };
    let stayed = before.adventure().heroes().iter();
    let stayed = stayed.filter(|b| Some(b.id) != dismissed);
    prop_assert_eq!(stayed.clone().count(), after.adventure().heroes().len());
    for (b, a) in stayed.zip(after.adventure().heroes()) {
        prop_assert_eq!(
            (b.id, b.owner, b.pos, b.movement),
            (a.id, a.owner, a.pos, a.movement)
        );
        if !armies.contains(&ArmyRef::Hero(b.id)) {
            prop_assert_eq!(&b.army, &a.army);
        }
        let formation = events.iter().rev().find_map(|e| match *e {
            GameEvent::FormationSet {
                hero, formation, ..
            } if hero == b.id => Some(formation),
            _ => None,
        });
        let tactics = events.iter().rev().find_map(|e| match *e {
            GameEvent::TacticsSet { hero, on, .. } if hero == b.id => Some(on),
            _ => None,
        });
        prop_assert_eq!(a.formation, formation.unwrap_or(b.formation));
        prop_assert_eq!(a.tactics, tactics.unwrap_or(b.tactics));
    }
    match *command {
        Manage::Army(army) => {
            let mut expected = creatures(before, &armies);
            if let ArmyCommand::Dismiss { at } = army {
                let stack = stack_at(before, at).unwrap();
                let (_, n) = expected
                    .iter_mut()
                    .find(|(c, _)| *c == stack.creature)
                    .unwrap();
                *n -= u64::from(stack.count);
                expected.retain(|&(_, n)| n > 0);
            }
            prop_assert_eq!(creatures(after, &armies), expected);
        }
        Manage::Formation { hero, formation } => {
            let told = GameEvent::FormationSet {
                player,
                hero,
                formation,
            };
            prop_assert_eq!(events, &[told][..]);
        }
        Manage::Tactics { hero, on } => {
            prop_assert_eq!(events, &[GameEvent::TacticsSet { player, hero, on }][..]);
        }
        Manage::Artifact { from, to } => {
            let heroes = if from.0 == to.0 {
                vec![from.0]
            } else {
                vec![from.0, to.0]
            };
            prop_assert_eq!(artifacts(after, &heroes), artifacts(before, &heroes));
        }
        // E24 M6 T9 (HER-ART-009): the generator's two drops, nothing lost or doubled.
        Manage::Held { from, ref steps } => {
            let mut heroes: Vec<_> = steps.iter().map(HeldStep::hero).collect();
            heroes.push(from.0);
            heroes.sort_unstable();
            heroes.dedup();
            prop_assert_eq!(artifacts(after, &heroes), artifacts(before, &heroes));
        }
        Manage::Assemble { hero, .. } | Manage::Disassemble { hero, .. } => {
            let assembled = matches!(command, Manage::Assemble { .. });
            let (whole, parted) = if assembled {
                (after, before)
            } else {
                (before, after)
            };
            // The one artifact the whole side has more: the combination, whose parts the parted
            // side has instead.
            let mut gained = artifacts(whole, &[hero]);
            let mut expected = artifacts(parted, &[hero]);
            for item in artifacts(parted, &[hero]) {
                if let Some(i) = gained.iter().position(|&i| i == item) {
                    gained.remove(i);
                }
            }
            prop_assert_eq!(gained.len(), 1, "{:?}", command);
            let combination = ArtifactTypeId::from_raw(gained[0].0);
            let parts = &rules.core().artifact(combination).unwrap().parts;
            prop_assert!(!parts.is_empty(), "{:?}", combination);
            for part in parts {
                let i = expected.iter().position(|&(a, _)| a == part.raw());
                expected.remove(i.ok_or_else(|| fail(format!("{part:?} missing")))?);
            }
            expected.push(gained[0]);
            expected.sort_unstable();
            prop_assert_eq!(artifacts(whole, &[hero]), expected);
        }
        // E09 T38b2 (GAM-MAN-003): told as its removal (and its boat's), to its owner and the
        // players that see its tile, nothing else; it keeps its record and every artifact.
        Manage::Dismiss { hero } => {
            let on = before.adventure().hero(hero).unwrap();
            for event in events {
                let GameEvent::Adventure(AdventureEvent { kind, seen_by }) = event else {
                    return Err(fail(format!("{event:?} at a dismissal")));
                };
                match *kind {
                    AdventureEventKind::HeroRemoved { hero: h, pos } => {
                        prop_assert_eq!((h, pos), (hero, on.pos));
                    }
                    AdventureEventKind::BoatRemoved { hero: h, at, .. } => {
                        prop_assert_eq!((h, at, on.boat.is_some()), (hero, on.pos, true));
                    }
                    _ => return Err(fail(format!("{event:?} at a dismissal"))),
                }
                prop_assert!(seen_by.contains(on.owner), "{:?}", event);
            }
            prop_assert_eq!(events.len(), 1 + usize::from(on.boat.is_some()));
            prop_assert!(after.hero(hero).is_some());
            prop_assert_eq!(artifacts(after, &[hero]), artifacts(before, &[hero]));
        }
        Manage::Upgrade { hero, slot, target } => {
            check_specialist(rules, (before, after), player, (hero, slot, target), events)?;
        }
        // Only in a network game's trade (GAM-TEM-005): no game here is one.
        Manage::Pass => prop_assert!(false, "a trade passed"),
    }
    Ok(())
}

/// A specialist's upgrade away from a town (E12 T46; GAM-MAN-004, HER-ADV-010), by an independent
/// reading: the hero `player`'s, its type's specialty an upgrade whose target is `target`, the
/// stack in `slot` of one of its creatures or of such a one's upgrade; the price
/// ([`upgrade_cost`]) told paid first, then the slot, whose creature alone changed.
/// [`check_conservation`] checks the treasury against what is told paid.
pub(super) fn check_specialist(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    player: PlayerId,
    (hero, slot, target): (HeroId, u8, CreatureTypeId),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let core = rules.core();
    let was = hero_anywhere(before, hero).unwrap();
    prop_assert_eq!(was.owner, player);
    let from = before
        .hero(hero)
        .and_then(|details| core.hero_type(details.hero_type))
        .and_then(|info| {
            info.specialty.iter().find_map(|effect| match effect {
                HeroEffect::CreatureUpgrade { from, to } if *to == target => Some(from),
                _ => None,
            })
        });
    let from = from.ok_or_else(|| fail(format!("{hero:?} is no specialist of {target:?}")))?;
    let old = was.army.iter().find(|s| s.slot == slot).copied();
    let old = old.ok_or_else(|| fail(format!("no stack in {hero:?}'s slot {slot}")))?;
    let upgrades = |base: &CreatureTypeId| {
        *base == old.creature || core.upgrades(*base).contains(&old.creature)
    };
    prop_assert!(from.iter().any(upgrades), "{:?} into {:?}", old, target);
    let mut army = was.army.clone();
    for stack in army.iter_mut().filter(|s| s.slot == slot) {
        stack.creature = target;
    }
    prop_assert_eq!(&hero_anywhere(after, hero).unwrap().army, &army);
    let mut told: Vec<GameEvent> = upgrade_cost(rules, (old.creature, target), old.count)
        .into_iter()
        .map(|(resource, amount)| GameEvent::ResourcePaid {
            player,
            resource,
            amount,
        })
        .collect();
    told.push(GameEvent::StackChanged {
        player,
        at: ArmySlot {
            army: ArmyRef::Hero(hero),
            slot,
        },
        stack: army.iter().find(|s| s.slot == slot).copied(),
    });
    prop_assert_eq!(events.get(..told.len()), Some(&told[..]));
    Ok(())
}

/// A move and its inverse (E08 T52; increment 6's design note §12 in `E08-log.md`): a stack moved
/// onto an empty slot or swapped with another creature's stack, or an artifact moved onto an empty
/// place, goes back by the inverse move, which `apply` accepts, leaving the armies and the heroes
/// as they were. A merge's inverse is a split, and a swap of artifacts out of a backpack returns
/// the other artifact to the backpack: those have none.
fn check_inverse(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    player: PlayerId,
    command: &Manage,
) -> Result<bool, TestCaseError> {
    let inverse = match *command {
        Manage::Army(ArmyCommand::Move { from, to }) => {
            let (moved, there) = (stack_at(before, from), stack_at(before, to));
            if there.is_some_and(|t| moved.is_some_and(|m| m.creature == t.creature)) {
                return Ok(false);
            }
            // E08 T116b1: a stack moved into a non-removable garrison stays (the one owner rule:
            // its bar is nobody's, D-61).
            if to.army == ArmyRef::MapGarrison
                && let Some(open) = before.exchange(player)
                && before
                    .adventure()
                    .garrison_removable(open.garrison as usize)
                    == Some(false)
            {
                return Ok(false);
            }
            Manage::Army(ArmyCommand::Move { from: to, to: from })
        }
        Manage::Artifact { from, to } => {
            let target = before.hero(to.0).unwrap();
            if let ArtifactPlace::Worn(q) = to.1
                && target.worn[q.0].is_some()
            {
                return Ok(false);
            }
            Manage::Artifact { from: to, to: from }
        }
        _ => return Ok(false),
    };
    let mut back = after.clone();
    let result = apply(
        &mut back,
        rules,
        Actor::Player(player),
        GameCommand::Manage(inverse.clone()),
        &mut Vec::new(),
    );
    prop_assert!(
        result.is_ok(),
        "{:?} undone by {:?}: {:?}",
        command,
        inverse,
        result
    );
    prop_assert_eq!(armies(&back), armies(before));
    // E08 T116b1: and the map garrisons' (an exchange's move).
    for index in 0..before.adventure().map().objects().len() {
        let army = |state: &GameState| state.adventure().garrison_army(index).to_vec();
        prop_assert_eq!(army(&back), army(before));
    }
    prop_assert_eq!(back.heroes(), before.heroes());
    prop_assert_eq!(
        back.army_dialog(player).map(|(_, g)| g.to_vec()),
        before.army_dialog(player).map(|(_, g)| g.to_vec())
    );
    Ok(true)
}

/// The invariants of every state (E08 T52; ADV-ARM-002, -004, -007, HER-ART-001): every hero on
/// the map has one to seven stacks, in distinct slots in order, each of at least one creature and
/// at most a stack's most; every hero's details are valid; an army dialog's group has at most
/// seven stacks alike (none: all taken) and holds a hero of its player on the map; a meeting holds
/// two of the player's heroes on the map, neighbours on one level; since E09 T50 every town's
/// guild ([`check_guilds`]).
fn check_invariants(rules: &GameRuleset, state: &GameState) -> Result<(), TestCaseError> {
    let params = rules.adventure().params();
    let (slots, most) = (params.army_slots(), params.max_stack_count());
    let valid = |army: &[h3_contracts::ArmyStack]| {
        army.windows(2).all(|w| w[0].slot < w[1].slot)
            && army
                .iter()
                .all(|s| s.slot < slots && (1..=most).contains(&s.count))
    };
    for hero in state.adventure().heroes() {
        prop_assert!(!hero.army.is_empty() && valid(&hero.army), "{:?}", hero);
        let details = state.hero(hero.id).unwrap();
        let checked = h3_heroes::validate(details, rules.core());
        prop_assert!(checked.is_ok(), "{:?}: {:?}", hero.id, checked);
    }
    // E31's quick battle (GAM-BAT-018, `AI-QUIRK-7`): under it a battle is left open only with a
    // human side.
    let quick = rules.core().quirks().is_enabled(COMPUTER_QUICK_BATTLE);
    for player in (0..state.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        if let Some(battle) = state.battle(player).filter(|_| quick) {
            let mut owners = battle.owners().into_iter().flatten();
            prop_assert!(owners.any(|owner| state.human(owner) == Some(true)));
        }
    }
    // E09 T28a (design §55): no hero both on the map and in a garrison, a garrison hero's town's
    // own garrison empty, its army a hero's.
    for (town, hero) in state.adventure().town_heroes() {
        prop_assert!(state.adventure().hero(hero.id).is_none(), "{:?}", hero);
        let index = state.adventure().map().town_object(*town).unwrap();
        prop_assert_eq!(state.adventure().town_garrison(index), Some(&[][..]));
        prop_assert!(!hero.army.is_empty() && valid(&hero.army), "{:?}", hero);
        prop_assert_eq!(state.adventure().owner(index), Some(hero.owner));
    }
    // E09 T29b (design §47): no town's count and no Portal's above `MAX_AVAILABLE` (they
    // saturate, `TWN-QUIRK-8`; the plans' town events give up to 65 535 of a level, [`town_events`]).
    for place in 0..state.towns().len() {
        let town = state.towns().get(town_id(place)).unwrap();
        prop_assert!(
            town.counts()
                .iter()
                .all(|&count| count <= h3_towns::MAX_AVAILABLE)
                && town
                    .portal()
                    .is_none_or(|p| p.count <= h3_towns::MAX_AVAILABLE),
            "{:?}: {:?}, {:?}",
            town_id(place),
            town.counts(),
            town.portal()
        );
    }
    // E09 T60a (design §117): the Artifact Merchants' stock, an entry per class, each of its class.
    trades::check_stock(rules, state)?;
    // E08 T75b: the boats' invariants (increment 8's design note §6; ADV-SEA-001).
    let adventure = state.adventure();
    prop_assert!(
        adventure.check_boats(rules.adventure()),
        "{:?}",
        adventure.boats().collect::<Vec<_>>()
    );
    // E08 T83b1: the owners' and the weekly objects' invariants (increment 9's design note §6).
    prop_assert!(adventure.check_owners(rules.adventure()));
    prop_assert!(adventure.check_weekly(rules.adventure()));
    // E08 T83b2a: the monsters' fractions' and the objects added in play's invariants.
    prop_assert!(adventure.check_added(rules.adventure()));
    // E08 T96b1: the dwellings' and the camps' invariants (increment 10's design note §6): no
    // week's block while every dwelling is full, each count at most its growth, each guards' stack
    // within the full guards; each camp's creature of its levels, its count at most its growth.
    prop_assert!(adventure.check_dwellings());
    prop_assert!(adventure.check_camps(rules.core(), rules.adventure()));
    // E09 T9b1: no hero stands on the entrance of a town of another team or of none (TWN-VIS-002:
    // a town's visitor is of its owner's team; another team's hero besieges it from the tile
    // before, an undefended town is captured as it is entered), but while its battle is open: a
    // step onto an undefended town's entrance that a guard watches meets the guard first, and the
    // town's capture follows that battle (E08 T103d, decision 279; found by the server lane's CI
    // of #800, the town lane's inbox, 2026-11-09).
    let map = adventure.map();
    // E08 T106b1: the map's invariants (increment 11's design note §14; a jump keeps them, ADV-TEL-003,
    // -007, A-37 fixed by the battle): one hero a tile, a hero in a boat on water, a walker on land,
    // an empty boat on water.
    let surface = |pos: TilePos| {
        let tile = map.tile(pos);
        tile.and_then(|t| rules.adventure().passage(t.terrain))
    };
    let heroes = adventure.heroes();
    for (i, hero) in heroes.iter().enumerate() {
        prop_assert!(
            heroes[i + 1..].iter().all(|other| other.pos != hero.pos),
            "two heroes on {:?}",
            hero.pos
        );
        match (hero.boat.is_some(), surface(hero.pos)) {
            (true, Some(Passage::Water(_))) | (false, Some(Passage::Land(_))) => {}
            other => {
                return Err(fail(format!(
                    "{:?} on {:?}: {:?}",
                    hero.id, hero.pos, other
                )));
            }
        }
    }
    for (_, boat) in adventure.boats().filter(|(_, b)| !b.aboard && !b.gone) {
        prop_assert!(
            matches!(surface(boat.tile), Some(Passage::Water(_))),
            "{:?}",
            boat
        );
    }
    // A hero on a town's entrance is its visitor (TWN-VIS-002) but while its player has an open
    // decision: a guard's battle (E08 T103d, decision 279) or its question (a monster's offer to
    // join, E09 T19c1's CI counterexample) holds the town's visit, which follows the answer.
    for &i in map.towns() {
        let entrance = map.objects()[i].entrance(map);
        for hero in adventure
            .heroes()
            .iter()
            .filter(|h| Some(h.pos) == entrance && !state.has_decision(h.owner))
        {
            let owner = adventure.owner(i);
            prop_assert!(
                owner.is_some_and(|o| adventure.allied(o, hero.owner)),
                "{:?} on town {} of {:?}",
                hero.id,
                i,
                owner
            );
        }
    }
    for player in (0..state.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        let own = |hero: HeroId| {
            state
                .adventure()
                .hero(hero)
                .filter(|h| h.owner == player)
                .map(|h| h.pos)
        };
        if let Some((hero, group)) = state.army_dialog(player) {
            prop_assert!(valid(group), "{:?}", group);
            prop_assert!(own(hero).is_some());
        }
        if let Some([a, b]) = state.meeting(player) {
            let (a, b) = (own(a).unwrap(), own(b).unwrap());
            // E08 T106b1: or a gate's meeting (GAM-MET-001 amended, ADV-TEL-005), the visitor on
            // a gate whose pair the other stands on, no neighbours.
            let gate = |from: TilePos, to: TilePos| map.channels().gate_pair(from) == Some(to);
            if !gate(a, b) && !gate(b, a) {
                prop_assert_eq!(a.level, b.level);
                prop_assert_eq!(a.x.abs_diff(b.x).max(a.y.abs_diff(b.y)), 1);
            }
        }
    }
    // E09 T40a: the pool (TWN-SET-005, TWN-TAV-002, -003, -006; increment 4's design §78).
    check_pool(state)?;
    // E09 T50: the guilds' slots and what they show (TWN-GLD-002, -003; design note §97).
    check_guilds(rules, state)?;
    Ok(())
}

/// Up to `most` of `items`, evenly spread from an offset `seed` picks (E08 T52: the probes of a
/// long listing, a different sample at every state).
fn spread<T>(items: &[T], most: usize, seed: u64) -> impl Iterator<Item = &T> {
    let stride = items.len().div_ceil(most).max(1);
    let offset = usize::try_from(seed % u64::try_from(stride).unwrap()).unwrap();
    items.iter().skip(offset).step_by(stride)
}

/// Every dismissal the acting player may try, before a step (E09 T40a; GAM-MAN-003, TD-22;
/// increment 4's design §78): of each hero on the map or in a garrison, any owner's, of the first
/// record off them (a tavern hero's or one that left) and of an id past the store, a probe accepts
/// it exactly when [`legal_management`] lists it for its hero; a refused one leaves the state,
/// its hash and the events as they were. (Every record of the store probed cost the property
/// +75 %: the records off the map are refused alike.)
fn check_dismissals(state: &GameState, rules: &GameRuleset) -> Result<(), TestCaseError> {
    // E10 T4: once the game is over nothing is legal (GAM-END-007; `check_legal`).
    if state.is_over() {
        return Ok(());
    }
    let player = Actor::Player(acting(state));
    let hash = state.state_hash();
    let adventure = state.adventure();
    let garrisons = adventure.town_heroes().iter().map(|(_, hero)| hero.id);
    let mut ids: Vec<HeroId> = adventure
        .heroes()
        .iter()
        .map(|h| h.id)
        .chain(garrisons)
        .collect();
    let past = u16::try_from(state.heroes().len()).unwrap();
    ids.extend((0..past).map(HeroId::new).find(|id| !ids.contains(id)));
    ids.push(HeroId::new(past));
    for hero in ids {
        let dismiss = Manage::Dismiss { hero };
        let listed = legal_management(state, rules, player, hero).contains(&dismiss);
        let (mut probe, mut events) = (state.clone(), Vec::new());
        let command = GameCommand::Manage(dismiss);
        let result = apply(&mut probe, rules, player, command.clone(), &mut events);
        unglance(&mut events);
        if listed {
            prop_assert!(result.is_ok(), "listed {:?} refused: {:?}", command, result);
            continue;
        }
        prop_assert!(result.is_err(), "unlisted {:?} accepted", command);
        prop_assert_eq!(&probe, state);
        prop_assert_eq!(probe.state_hash(), hash);
        prop_assert!(events.is_empty());
    }
    Ok(())
}

/// Management's legality consistency, before a step (E08 T52; GAM-MAN-002, ADR-0017 point 6):
/// only the acting player lists management commands, and only while it may manage ([`managed`]):
/// for each of its heroes, beside a meeting or an army dialog too; each hero lists both
/// formations and both values of the flag and no command twice, and every command listed applies
/// (a sample of a long listing). A hero not on the map, another player's, and the system list
/// none. A pair of slots of the armies managed together has a split range exactly when a split
/// applies there: its ends apply, a count past either is refused, and a pair without one refuses
/// a split of one creature; another player has none.
fn check_managing(state: &GameState, rules: &GameRuleset) -> Result<(), TestCaseError> {
    // E10 T4: once the game is over nothing is legal (GAM-END-007; `check_legal`).
    if state.is_over() {
        return Ok(());
    }
    let player = acting(state);
    let managed = managed(state);
    let held: Vec<HeroId> = managed
        .iter()
        .flatten()
        .filter_map(|&army| match army {
            ArmyRef::Hero(hero) => Some(hero),
            ArmyRef::Group | ArmyRef::Garrison(_) | ArmyRef::MapGarrison => None,
        })
        .collect();
    let seed = state.state_hash();
    let probe = |command: Manage| {
        let mut probe = state.clone();
        let command = GameCommand::Manage(command);
        apply(
            &mut probe,
            rules,
            Actor::Player(player),
            command,
            &mut Vec::new(),
        )
    };
    let ids = (0..=u16::try_from(state.heroes().len()).unwrap()).map(HeroId::new);
    for id in ids {
        prop_assert!(legal_management(state, rules, Actor::System, id).is_empty());
        for p in (0..=state.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
            let listed = legal_management(state, rules, Actor::Player(p), id);
            let lists = p == player && held.contains(&id);
            prop_assert_eq!(
                !listed.is_empty(),
                lists,
                "{:?} for {:?}: {:?}",
                id,
                p,
                listed
            );
            if !lists {
                continue;
            }
            for formation in [Formation::Loose, Formation::Tight] {
                let set = Manage::Formation {
                    hero: id,
                    formation,
                };
                prop_assert!(listed.contains(&set), "{:?} unlisted", set);
            }
            for on in [true, false] {
                let set = Manage::Tactics { hero: id, on };
                prop_assert!(listed.contains(&set), "{:?} unlisted", set);
            }
            for (i, command) in listed.iter().enumerate() {
                prop_assert!(!listed[..i].contains(command), "{:?} twice", command);
            }
            for command in spread(&listed, 24, seed) {
                let result = probe(command.clone());
                prop_assert!(
                    result.is_ok(),
                    "listed {:?} rejected: {:?}",
                    command,
                    result
                );
            }
        }
    }
    let other = PlayerId::new((player.raw() + 1) % u8::try_from(state.players()).unwrap());
    let mut pairs = Vec::new();
    for armies in &managed {
        let slots: Vec<ArmySlot> = armies
            .iter()
            .flat_map(|&army| (0..7).map(move |slot| ArmySlot { army, slot }))
            .collect();
        for &from in slots.iter().filter(|&&at| stack_at(state, at).is_some()) {
            pairs.extend(slots.iter().map(|&to| (from, to)));
        }
    }
    for &(from, to) in spread(&pairs, 16, seed) {
        let range = split_range(state, rules, Actor::Player(player), (from, to));
        if other != player {
            prop_assert_eq!(
                split_range(state, rules, Actor::Player(other), (from, to)),
                None
            );
        }
        let split = |count| probe(Manage::Army(ArmyCommand::Split { from, to, count })).is_ok();
        match range {
            Some(range) => {
                let (low, high) = (*range.start(), *range.end());
                prop_assert!(split(low) && split(high), "{:?} {:?} {:?}", from, to, range);
                prop_assert!(
                    low == 0 || !split(low - 1),
                    "{:?} {:?} {:?}",
                    from,
                    to,
                    range
                );
                prop_assert!(!split(high + 1), "{:?} {:?} {:?}", from, to, range);
            }
            None => prop_assert!(!split(1), "{:?} {:?} split without a range", from, to),
        }
    }
    Ok(())
}

/// Every hero's army, by id.
fn armies(state: &GameState) -> Vec<(HeroId, Vec<h3_contracts::ArmyStack>)> {
    // E09 T28a: the towns' garrison heroes' too (TWN-ROW-002 to -004), by id with the others.
    let held = state.adventure().town_heroes().iter().map(|(_, h)| h);
    let mut all: Vec<_> = state
        .adventure()
        .heroes()
        .iter()
        .chain(held)
        .map(|h| (h.id, h.army.clone()))
        .collect();
    all.sort_unstable_by_key(|&(id, _)| id);
    all
}

/// A hero on the map or (E09 T28a) a town's garrison hero, by id (E09 T29b: a garrison hero
/// defends its town's siege, TWN-SIE-001 amended).
/// The spell points the towns' night gives `id` with `details` (TWN-GLD-008, E09 T49a1), by an
/// independent reading: the town it stands in as its visitor or its garrison hero in `state` (the
/// state before the command whose day advance it is: nothing moves between them), with a building
/// of role `guild` ever built there, raises its points to the maximum.
fn night_refill(
    state: &GameState,
    rules: &GameRuleset,
    id: HeroId,
    details: &h3_heroes::HeroDetails,
) -> Option<u16> {
    let adventure = state.adventure();
    let towns = state.towns();
    let town = (0..=u16::MAX)
        .take(towns.len())
        .map(TownId::new)
        .find(|&town| {
            adventure.town_visitor(town) == Some(id)
                || adventure.town_hero(town).is_some_and(|on| on.id == id)
        })?;
    let record = towns.get(town)?;
    let part = rules.towns().town(record.faction())?;
    let guild = record
        .built()
        .iter()
        .filter_map(|b| part.building(b))
        .any(|b| b.roles.guild.is_some());
    let most = h3_heroes::max_mana(details, rules.core());
    (guild && details.mana < most).then_some(most)
}

fn hero_anywhere(state: &GameState, id: HeroId) -> Option<&h3_adventure::HeroOnMap> {
    let adventure = state.adventure();
    adventure.hero(id).or_else(|| {
        let mut held = adventure.town_heroes().iter().map(|(_, h)| h);
        held.find(|h| h.id == id)
    })
}

/// The pool's invariants (E09 T40a; TWN-SET-005, TWN-TAV-002, -003, -006; increment 4's design
/// §78, its risk in §81: a type neither free nor taken is lost to every draw), by an independent
/// reading through the game's read-only pool (decision 158) against the map, the garrisons and
/// the store of heroes: no hero type in two slots, nor in a slot of two players; a slot's type
/// offered, with a record of that type, and no hero of it on the map or in a garrison; a returning
/// mark only on a slot that holds a hero; every offered type in a slot; each hero on the map or in
/// a garrison of a type taken by its owner's colour, its record that hero; every taken type
/// such a hero's; every other type (free, a prisoner's, out) neither held nor offered.
fn check_pool(state: &GameState) -> Result<(), TestCaseError> {
    let adventure = state.adventure();
    let mut held = std::collections::BTreeMap::<HeroTypeId, Vec<(HeroId, u8)>>::new();
    let garrisons = adventure.town_heroes().iter().map(|(_, hero)| hero);
    for hero in adventure.heroes().iter().chain(garrisons) {
        let details = state
            .hero(hero.id)
            .ok_or_else(|| fail(format!("{:?}", hero.id)))?;
        let colour = state.colour(hero.owner).unwrap();
        let of_type = held.entry(details.hero_type).or_default();
        of_type.push((hero.id, colour));
    }
    let mut slots = std::collections::BTreeMap::<HeroTypeId, usize>::new();
    for player in (0..state.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        let tavern = state.player_tavern(player).unwrap();
        for (slot, (t, returning)) in tavern.slots.iter().zip(tavern.returning).enumerate() {
            let Some(t) = *t else {
                prop_assert!(!returning, "{:?}'s empty slot {} returning", player, slot);
                continue;
            };
            *slots.entry(t).or_default() += 1;
            let record = state.hero_record(t).and_then(|id| state.hero(id));
            prop_assert_eq!(
                record.map(|d| d.hero_type),
                Some(t),
                "{:?} {}",
                player,
                slot
            );
        }
    }
    let types = (0..).map_while(HeroTypeId::from_index);
    for t in types.take_while(|&t| state.hero_status(t).is_some()) {
        let status = state.hero_status(t).unwrap();
        let in_slots = slots.get(&t).copied().unwrap_or(0);
        let heroes = held.get(&t).map_or(&[][..], Vec::as_slice);
        let holds = match status {
            HeroStatus::Offered => in_slots == 1 && heroes.is_empty(),
            HeroStatus::Taken(colour) => {
                in_slots == 0
                    && heroes.len() == 1
                    && heroes
                        .iter()
                        .all(|&(id, owner)| owner == colour && state.hero_record(t) == Some(id))
            }
            HeroStatus::Free | HeroStatus::Prisoner | HeroStatus::Out => {
                in_slots == 0 && heroes.is_empty()
            }
        };
        prop_assert!(
            holds,
            "{:?} {:?}: in {} slots, heroes {:?}, record {:?}",
            t,
            status,
            in_slots,
            heroes,
            state.hero_record(t)
        );
    }
    Ok(())
}

/// The mage guilds of every state (E09 T50, design note §97), by an independent reading of the
/// town's record against the ruleset, never through the draw:
/// - its slots (TWN-GLD-002): at each level from 1 to 5 the filled slots first, at most the part's
///   count and the spare, then only empty ones; each a hero spell of the ruleset of that level, no
///   creature ability nor a spell granted by name only (Titan's Lightning Bolt, which the draw
///   excludes with the bans: TD-25's excluded set), none twice in the guild, and each in the town's
///   Aurora set (TWN-GLD-004's: every such spell the town does not ban), where the town's bans are
///   read: the plans' maps ban and require none (`add_town`'s and `sample`'s empty bits), so a ban's
///   exclusion and a required spell's place are the unit tests' (`h3_towns`' TD-25);
/// - what it shows (TWN-GLD-003): at each level up to the guild level (the highest `guild` role of
///   a standing building) its first slots, the part's count of the level and one more with a
///   building of role `library` ever built, cut at the first empty one, nothing above: never more
///   than the count and the Library's one; `h3_towns::shown` and the owner's view's slots
///   (`shown_slots`) alike.
fn check_guilds(rules: &GameRuleset, state: &GameState) -> Result<(), TestCaseError> {
    let (core, part) = (rules.core(), rules.towns());
    let params = part.params().unwrap();
    let guild_spell = |spell: h3_content::SpellId, level: u8| {
        core.spell(spell).is_some_and(|s| {
            s.level == level
                && s.category != h3_content::SpellCategory::Ability
                && !s.granted_by_name_only
        })
    };
    for place in 0..state.towns().len() {
        let town = town_id(place);
        let record = state.towns().get(town).unwrap();
        let aurora = state.towns().town_static(town).unwrap().aurora;
        let faction = part.town(record.faction()).unwrap();
        let buildings = |set: BuildingSet| set.iter().filter_map(|b| faction.building(b));
        let top = buildings(record.standing(faction))
            .filter_map(|b| b.roles.guild)
            .max()
            .unwrap_or(0);
        let library = buildings(record.built()).any(|b| b.roles.library);
        let (slots, viewed) = (
            record.guild(),
            h3_towns::shown_slots(record.guild(), record, part),
        );
        let mut seen = Vec::new();
        for (level, &count) in (1..).zip(&params.guild_slots) {
            let held: Vec<_> = slots.level(level).collect();
            let filled = held.iter().take_while(|s| s.is_some()).count();
            prop_assert!(
                filled <= usize::from(count) + 1 && held[filled..].iter().all(Option::is_none),
                "{:?}'s level {}: {:?}",
                town,
                level,
                held
            );
            for &spell in held.iter().flatten() {
                prop_assert!(
                    guild_spell(spell, level) && aurora.contains(spell),
                    "{:?}'s level {}: {:?}",
                    town,
                    level,
                    spell
                );
                prop_assert!(!seen.contains(&spell), "{:?}: {:?} twice", town, spell);
                seen.push(spell);
            }
            let most = if level <= top {
                usize::from(count) + usize::from(library)
            } else {
                0
            };
            let shows: Vec<_> = held.iter().take(most).map_while(|&s| s).collect();
            let shown: Vec<_> = h3_towns::shown(slots, record, part, level).collect();
            prop_assert!(shown.len() <= most, "{:?}'s level {}", town, level);
            prop_assert_eq!(&shown, &shows, "{:?}'s level {}", town, level);
            let view: Vec<_> = viewed.level(level).collect();
            let padded = shows
                .iter()
                .map(|&s| Some(s))
                .chain(std::iter::repeat(None));
            prop_assert!(
                view.iter().copied().eq(padded.take(view.len())),
                "{:?}",
                town
            );
        }
    }
    Ok(())
}

/// The guilds across a command (E09 T50, design note §97), by an independent reading of the two
/// states:
/// - every town's slots as before (TWN-GLD-002: drawn at the build, never again);
/// - learning never forgets (TWN-GLD-005; HER-CHG-001: `LearnSpell` appends): every hero record
///   of the store before keeps its learned spells first after, in their order. The whole store,
///   wider than the heroes on the map and in the garrisons: no change takes a spell (`HeroChange`
///   has none), no record is replaced (a week's fill and a hire's refill write an offered record's
///   points and backpack, TWN-TAV-002, -004), a hero leaving the map (dismissed, defeated) keeps
///   its record whole, so one that comes back (hired again) knows what it knew;
/// - the Mana Vortex at most once a town a week (TWN-GLD-009): `given` counts by town, since the
///   last week's start (a command's `WeekStarted` restarts it before its own gifts: no gift comes
///   before a week's start in one command), the commands in which a hero standing in the town after
///   (its visitor or garrison hero) has its points raised past both its points before and its
///   maximum, and at most one such hero a command. Only the Vortex raises a town's hero so: the
///   night refills to the maximum (TWN-GLD-008), a siege's defender keeps at most its points before
///   (TWN-SIE-004), a battle only spends; a Magic Spring (ADV-BON-007) visited from a town's
///   entrance sets its visitor past it too, so a command that empties a Spring's entrance counts
///   nothing (no town's trigger comes with a visit of another object).
fn check_guild_step(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    given: &mut [u8],
) -> Result<(), TestCaseError> {
    let core = rules.core();
    for place in 0..before.towns().len() {
        let town = town_id(place);
        let (old, new) = (before.towns().get(town), after.towns().get(town));
        prop_assert_eq!(
            old.map(h3_towns::Town::guild),
            new.map(h3_towns::Town::guild),
            "{:?}'s guild drawn again",
            town
        );
    }
    for (i, (b, a)) in before.heroes().iter().zip(after.heroes()).enumerate() {
        prop_assert!(
            Arc::ptr_eq(b, a) || a.spells.starts_with(&b.spells),
            "hero {} forgot: {:?} became {:?}",
            i,
            b.spells,
            a.spells
        );
    }
    prop_assert!(after.heroes().len() >= before.heroes().len());
    if events
        .iter()
        .any(|e| matches!(e, GameEvent::WeekStarted { .. }))
    {
        given.iter_mut().for_each(|count| *count = 0);
    }
    let springs = before.adventure().emptied_springs();
    if (after.adventure().emptied_springs().iter()).any(|tile| !springs.contains(tile)) {
        return Ok(());
    }
    let adventure = after.adventure();
    for (place, count) in given.iter_mut().enumerate() {
        let town = town_id(place);
        let heroes = [
            adventure.town_visitor(town),
            adventure.town_hero(town).map(|h| h.id),
        ];
        let raised = heroes
            .into_iter()
            .flatten()
            .filter_map(|hero| before.hero(hero).zip(after.hero(hero)))
            .filter(|(then, now)| now.mana > then.mana && now.mana > h3_heroes::max_mana(now, core))
            .count();
        prop_assert!(raised <= 1, "{:?}'s Vortex to {} heroes", town, raised);
        *count += u8::try_from(raised).unwrap();
        prop_assert!(*count <= 1, "{:?}'s Vortex twice in a week", town);
    }
    Ok(())
}

/// The refused openings and spell books' purchases of the players that may give no such command
/// now, before a step (E09 T50; TWN-GLD-006, -007, GAM-DEC-001, -002; design note §97: a refused
/// command leaves the hash): `Open` and `BuySpellBook` by the system actor, by the player past the
/// last and by every player whose turn is not running, that has a decision of its own open or for
/// which the game does not wait while it waits for a level-up, each of a town picked among the
/// store's and the one past it (by `hash`, the state's: a different one at every state; the turn's
/// refusal comes before the town is read), refused with the state, its hash and the events as they
/// were (one probe's hash, the others' by the state's derived equality, which implies it). The
/// acting player's own are [`check_town_builds`]' (every town: its own, another player's, a
/// neutral one, one without a guild, one past the store). (Every town for every such actor, each
/// probe hashed, cost the property about a tenth.)
fn check_guild_refusals(
    state: &GameState,
    rules: &GameRuleset,
    hash: u64,
) -> Result<(), TestCaseError> {
    let players = u8::try_from(state.players()).unwrap();
    let held = |p: PlayerId| {
        !state.is_acting(p) || state.has_decision(p) || state.waiting_for().is_some_and(|w| w != p)
    };
    let actors = (0..=players)
        .map(PlayerId::new)
        .filter(|&p| p.raw() == players || held(p))
        .map(Actor::Player)
        .chain([Actor::System]);
    let towns: Vec<TownId> = (0..=state.towns().len()).map(town_id).collect();
    let mut hashed = false;
    for (k, actor) in (0..).zip(actors) {
        let &town = spread(&towns, 1, hash.wrapping_add(k)).next().unwrap();
        // E09 T59a: and a war machine's purchase and a boat (TWN-SMT-001, TWN-SHY-001); E09
        // T59b1 a University (TWN-UNI-001); E09 T59b2 a transformation (TWN-TRF-001).
        let commands = [
            TownCommand::Open { town },
            TownCommand::BuySpellBook { town },
            TownCommand::BuyWarMachine {
                town,
                building: BuildingId::from_index(0).unwrap(),
            },
            TownCommand::BuildBoat { town },
            // E09 T59b1 (TWN-UNI-001).
            TownCommand::University {
                town,
                hero: HeroId::new(0),
            },
            // E09 T59b2 (TWN-TRF-001).
            TownCommand::Transform {
                town,
                army: h3_towns::TownArmy::Garrison,
                slot: 0,
            },
            // E09 T70 (TWN-UPG-001).
            TownCommand::Upgrade {
                town,
                army: h3_towns::TownArmy::Garrison,
                slot: 0,
                target: CreatureTypeId::from_raw(0),
            },
        ];
        for command in commands.map(GameCommand::Town) {
            let (mut probe, mut events) = (state.clone(), Vec::new());
            let result = apply(&mut probe, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            prop_assert!(result.is_err(), "{:?}'s {:?} accepted", actor, command);
            prop_assert_eq!(&probe, state);
            if !hashed {
                prop_assert_eq!(probe.state_hash(), hash);
                hashed = true;
            }
            prop_assert!(events.is_empty());
        }
    }
    Ok(())
}

/// Conservation for a command that ended a battle (E08 T19a; GAM-BAT-002, -003, -005): only one
/// ends; heroes other than the battle's keep their armies; a battle hero that did not win leaves
/// the map, told as its removal, and one that stays keeps a nonempty army whose stacks fit its
/// slots (E09 T29b: a garrison hero that wins its siege's defence stays in the garrison, its army
/// kept even empty, E09 decision 95); a treasury changes only by a surrender's price: the surrendering side's owner pays, the
/// other side's owner gains what was paid. The heroes' details (E08 T19a2a; GAM-BAT-002, -004)
/// change exactly as the changes told to their owners, only the battle's heroes', only the
/// winner that stays gains experience, and artifacts only move between the two or leave with a
/// destroyed war machine. A monster's battle (E08 T20b3b1; ADV-MON-010): beaten, the monster
/// leaves the map, told as its removal, with its treasure for the visitor's owner (a draw gives
/// none); else it stays with at most the creatures it had; no surrender. A guarded pile's (E08
/// T21a; ADV-PIK-004): won, the pile is picked up; else its guards keep their survivors.
fn check_battle_end(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    battles: &[([Option<HeroId>; 2], BattleResult)],
) -> Result<(), TestCaseError> {
    // E31's quick battle (GAM-BAT-018): no human's hero has its battle decided at its start, and
    // after a battle's end the next that waited for it may be decided too (a guard's, then an
    // event's on its tile), which this check of one battle leaves to `h3_game`'s tests: all but the
    // first, fought or not, are such.
    let quick = decided_battles(events);
    for &(at, ..) in &quick {
        if let GameEvent::BattleStarted { heroes, .. } = events[at] {
            for hero in heroes.into_iter().flatten() {
                let owner = hero_anywhere(before, hero).unwrap().owner;
                prop_assert_eq!(before.human(owner), Some(false), "{:?}", hero);
            }
        }
    }
    if battles.len() > 1 {
        prop_assert!(quick.len() + 1 >= battles.len(), "{:?}", battles);
        return Ok(());
    }
    prop_assert_eq!(battles.len(), 1);
    // E10 T4: a battle whose command's check defeated a player (GAM-END-003, -006) is
    // `h3_game`'s tests' (`tests::end`): the defeat's steps and the turn passed on follow it.
    if events.iter().any(|e| {
        matches!(
            e,
            GameEvent::PlayerDefeated { .. } | GameEvent::GameOver { .. }
        )
    }) {
        return Ok(());
    }
    let (heroes, result) = battles[0];
    let fought = |id: HeroId| heroes.contains(&Some(id));
    let (was, is) = (armies(before), armies(after));
    for (id, army) in &was {
        let now = is.iter().find(|(other, _)| other == id).map(|(_, a)| a);
        if !fought(*id) {
            prop_assert_eq!(now, Some(army));
        }
    }
    let removed: Vec<HeroId> = events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroRemoved { hero, .. },
                ..
            }) => Some(hero),
            _ => None,
        })
        .collect();
    let monster = heroes[BattleSide::Defender.index()].is_none();
    if monster {
        check_unowned_battle_end(rules, (before, after), events, (heroes, result))?;
    }
    for (side, hero) in heroes.iter().enumerate() {
        let Some(hero) = *hero else {
            continue;
        };
        let won = result.winner().map(|w| w.index()) == Some(side);
        let stays = hero_anywhere(after, hero);
        prop_assert!(won || stays.is_none(), "{:?} did not win but stays", hero);
        prop_assert_eq!(stays.is_none(), removed.contains(&hero));
        if let Some(stays) = stays {
            let held = after.adventure().hero(hero).is_none();
            prop_assert!(held || !stays.army.is_empty());
            prop_assert!(stays.army.iter().all(|s| s.count > 0 && s.slot < 7));
        }
    }
    let owner = |id: Option<HeroId>| hero_anywhere(before, id.unwrap()).unwrap().owner;
    let mut paid = None;
    let (treasuries, of_battle) = from_battle(before, events);
    for event in of_battle {
        match *event {
            GameEvent::ResourcePaid { player, amount, .. } => {
                let BattleResult::Surrender(side) = result else {
                    return Err(fail(format!("{event:?} without a surrender")));
                };
                prop_assert_eq!(player, owner(heroes[side.index()]));
                paid = Some(amount);
            }
            GameEvent::ResourceGained { .. } if monster => {}
            GameEvent::ResourceGained { player, amount, .. } => {
                let BattleResult::Surrender(side) = result else {
                    return Err(fail(format!("{event:?} without a surrender")));
                };
                prop_assert_eq!(player, owner(heroes[side.opponent().index()]));
                prop_assert_eq!(Some(amount), paid);
            }
            _ => {}
        }
    }
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        let (b, a) = (
            &treasuries[player.index()][..],
            after.treasury(player).unwrap(),
        );
        if paid.is_none() && !monster {
            prop_assert_eq!(b, a);
        }
    }
    check_heroes_after_battle(rules, (before, after), events, (heroes, result))
}

/// The unowned side's part of [`check_battle_end`]: the object fought is the one visited at the
/// battle's tile, a wandering monster (E08 T20b3b1; ADV-MON-010) or a guarded pile (E08 T21a;
/// ADV-PIK-004), or (E08 T64b) a guarded artifact, scroll or box, the Pyramid, or a guarded
/// event lying there. A monster: a victory of the visitor's side removes it, told as its removal,
/// and gives the visitor's owner exactly its treasure; a draw removes it without one; else it
/// stays with between one and the creatures it had. A guarded object: a victory gives it after
/// the winner's levels (E08 T63b, GAM-DEC-007): in the battle's last command, told as its removal
/// (an event only with its flag; the Pyramid stays, looted) and giving the visitor's owner exactly
/// its contents (a box's and an event's record: its gains, and its losses as lost), unless the
/// winner's level-up is left open, its guards beaten meanwhile; else it stays, its guards'
/// survivors by slot each of its stack's creature and at most its count (none after a draw). An
/// event held on the tile fires after the guard's visit ([`records`]). No treasury changes
/// otherwise; no side surrenders to them or pays them. A mine's guards (E08 T86b1:
/// [`check_mine_battle_end`]) and a dwelling's (E08 T95a2: [`check_dwelling_battle_end`]) have
/// their own.
fn check_unowned_battle_end(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    (heroes, result): ([Option<HeroId>; 2], BattleResult),
) -> Result<(), TestCaseError> {
    let visitor = heroes[BattleSide::Attacker.index()].unwrap();
    let owner = before.adventure().hero(visitor).unwrap().owner;
    let started = events.iter().find_map(|e| match *e {
        GameEvent::BattleStarted { tile, .. } => Some(tile),
        _ => None,
    });
    let tile = before
        .battle(owner)
        .map(OpenBattle::tile)
        .or(started)
        .unwrap();
    let (adventure, map) = (before.adventure(), before.adventure().map());
    // E08 T86b1: a mine's guards ([`check_mine_battle_end`]); E08 T95a2: a dwelling's
    // ([`check_dwelling_battle_end`]).
    let guarded = visited_at(before, tile).and_then(|i| {
        let ty = adventure.object(i).and_then(|o| o.object_type);
        let kind = ty.and_then(|ty| rules.adventure().object_type(ty));
        kind.map(|t| (i, &t.kind))
    });
    match guarded {
        Some((index, ObjectKind::Mine { .. } | ObjectKind::AbandonedMine { .. })) => {
            return check_mine_battle_end(rules, (before, after), events, (visitor, index, result));
        }
        Some((index, ObjectKind::Dwelling { .. })) => {
            return check_dwelling_battle_end((before, after), events, (visitor, index, result));
        }
        Some((index, ObjectKind::Town { .. })) => {
            return check_town_battle_end((before, after), events, (visitor, index, result));
        }
        // E08 T116b1: a map garrison's ([`check_garrison_battle_end`]).
        Some((index, ObjectKind::Garrison { .. })) => {
            return check_garrison_battle_end((before, after), events, (visitor, index, result));
        }
        // E08 T125b2a: a creature bank's ([`check_bank_battle_end`]).
        Some((index, ObjectKind::Bank(_))) => {
            let battle = (visitor, index, result);
            return check_bank_battle_end(rules, (before, after), events, battle);
        }
        _ => {}
    }
    let (treasuries, events) = from_battle(before, events);
    // E08 T86b1: a found index may be a monster's added in play (a creature month's), read
    // through `object` (`docs/lanes/adventure/TRAPS.md`, objects added in play).
    let at = |i: usize| adventure.object(i).unwrap();
    let kind = |i: usize| {
        let ty = at(i).object_type;
        ty.and_then(|ty| rules.adventure().object_type(ty))
            .map(|t| &t.kind)
    };
    let pyramid = |i: usize| matches!(kind(i), Some(ObjectKind::Pyramid(_)));
    let live = |&i: &usize| !adventure.is_removed(i);
    let index = visited_at(before, tile)
        .filter(|&i| {
            let o = at(i);
            o.monster.is_some() || o.guards.is_some() || pyramid(i)
        })
        .or_else(|| {
            let events = map.events_at(tile).iter().copied().rev();
            events.filter(live).find(|&i| at(i).guards.is_some())
        })
        .ok_or_else(|| fail(format!("no monster or guards fought at {tile:?}")))?;
    let object = at(index);
    let removals = events
        .iter()
        .filter(|e| {
            matches!(
                e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::ObjectRemoved { anchor, .. },
                    ..
                }) if *anchor == object.anchor
            )
        })
        .count();
    let won = result.winner() == Some(BattleSide::Attacker);
    let (removed, gains) = if let Some(monster) = &object.monster {
        let beaten = won || result == BattleResult::Draw;
        if !beaten {
            let had = before.adventure().monster_count(index).unwrap();
            let left = after.adventure().monster_count(index).unwrap();
            prop_assert!((1..=had).contains(&left), "{} of {}", left, had);
        }
        (beaten, won.then(|| monster.treasure.clone()))
    } else {
        if !won && !pyramid(index) {
            let had = before.adventure().guards_left(index);
            let left = after.adventure().guards_left(index);
            prop_assert!(
                left.iter().all(|s| had
                    .iter()
                    .any(|h| (h.slot, h.creature) == (s.slot, s.creature) && h.count >= s.count)),
                "{:?} of {:?}",
                left,
                had
            );
            prop_assert_eq!(left.is_empty(), result == BattleResult::Draw);
        }
        // A level-up the battle's own experience opens holds the gift (E08 T63b, GAM-DEC-007):
        // opened before anything of the gift is told (its removal, its changes to the winner,
        // its gains); levels given at once do not hold it, nor does a level-up the gift's record
        // opens after it (a box's spells wait for that one, the box has left).
        let ended = events
            .iter()
            .position(|e| matches!(e, GameEvent::BattleEnded { .. }))
            .unwrap_or(0);
        let gift = |e: &GameEvent| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectRemoved { anchor, .. },
                ..
            }) => anchor == object.anchor,
            GameEvent::HeroChanged { hero, change, .. } => {
                hero == visitor
                    && matches!(
                        change,
                        HeroChange::GainPrimary(_)
                            | HeroChange::RaiseSkill { .. }
                            | HeroChange::LearnSpell(_)
                            | HeroChange::AddArtifact(_)
                    )
            }
            GameEvent::ResourceGained { .. } => true,
            _ => false,
        };
        let after_battle = &events[ended..];
        let opened = after_battle
            .iter()
            .position(|e| matches!(e, GameEvent::LevelUpOpened { hero, .. } if *hero == visitor));
        let levels = opened.is_some_and(|p| !after_battle[..p].iter().any(gift));
        let picked = won && !levels;
        if won && !picked && !pyramid(index) {
            prop_assert!(after.adventure().guards_left(index).is_empty());
        }
        // E08 T64b: a pile's contents; an event's record (it leaves only with its flag); a
        // box's record comes with its removal ([`rewarded`]); the Pyramid stays, looted.
        let (gains, removed) = match &object.holds {
            Holds::Record(_) => (Vec::new(), picked),
            Holds::Event(event) => {
                let positive = event.record.resources.iter().filter(|r| r.1 > 0);
                let gains = positive.map(|&(r, a)| (r, a.unsigned_abs())).collect();
                (gains, picked && event.remove)
            }
            _ if pyramid(index) => (Vec::new(), false),
            _ => (object.contents.clone(), picked),
        };
        (removed, picked.then_some(gains))
    };
    prop_assert_eq!(after.adventure().is_removed(index), removed, "{:?}", result);
    // An event is in no view: its removal is told to no one (ADV-FOG-007).
    let event = matches!(object.holds, Holds::Event(_));
    prop_assert_eq!(removals, usize::from(removed && !event));
    prop_assert!(
        !matches!(result, BattleResult::Surrender(_)),
        "{:?}",
        result
    );
    // E08 T64b: then a box's record as it leaves, and an event held on the guard's tile, which
    // fires after its visit ([`records`]).
    let mut gains = gains.unwrap_or_default();
    for event in events {
        records((before, after), event, (&mut gains, &mut Vec::new()));
    }
    // E08 T103d (decision 279): a won battle against the monster guarding the tile the hero
    // entered is followed by the visit of that tile's entered object, held for after it
    // (ADV-MON-006, GAM-DEC-007), in the same command when no level-up opened: a weekly object's
    // resource comes after the battle's own (ADV-WEK-001; found by CI's run on `master` 1e8568d,
    // 2026-11-09).
    for i in weekly_emptied(before, after) {
        let weekly = before.adventure().weekly(i).unwrap();
        gains.push((weekly.resource, weekly.amount));
    }
    // E08 T129a: or a find's that stays, emptied (a Lean To's resources: found by CI's run on
    // `master` 450e47e, 2026-11-19), or that leaves.
    find_gains(rules, (before, after), events, &mut gains);
    let mut treasury = treasuries[owner.index()].clone();
    let mut gained = Vec::new();
    for event in events {
        match *event {
            GameEvent::ResourceGained {
                player,
                resource,
                amount,
            } => {
                prop_assert_eq!(player, owner);
                treasury[usize::from(resource.raw())] += amount;
                gained.push((resource, amount));
            }
            GameEvent::ResourceLost {
                player,
                resource,
                amount,
            } => {
                prop_assert_eq!(player, owner);
                treasury[usize::from(resource.raw())] -= amount;
            }
            GameEvent::ResourcePaid { .. } => {
                return Err(fail(format!("{event:?} in a battle without an enemy hero")));
            }
            _ => {}
        }
    }
    prop_assert_eq!(gained, gains, "{:?}", events);
    prop_assert_eq!(after.treasury(owner).unwrap(), &treasury[..]);
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        if player != owner {
            prop_assert_eq!(
                Some(&treasuries[player.index()][..]),
                after.treasury(player)
            );
        }
    }
    Ok(())
}

/// The end of a siege against a town's garrison without a hero (E09 T9b1; TWN-CAP-003, design
/// §11), a neutral town's (the system played it) or another player's (its owner did): won, the
/// garrison is empty and the town is captured for the attacker's owner in the battle's last
/// command, told by its `TownCaptured` ([`check_towns`]), unless the attacker left the map (a win
/// with only created stacks) or its owner's decision (the winner's level-up) holds the capture,
/// which keeps the owner; else the owner is kept and the garrison holds survivors, each of a
/// stack it had by slot and creature with at most its count (none after a draw). No object leaves
/// the map; no treasury changes.
fn check_town_battle_end(
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    (visitor, index, result): (HeroId, usize, BattleResult),
) -> Result<(), TestCaseError> {
    let (treasuries, events) = from_battle(before, events);
    let (b, a) = (before.adventure(), after.adventure());
    let owner = b.hero(visitor).unwrap().owner;
    let (had, left) = (
        b.town_garrison(index).unwrap(),
        a.town_garrison(index).unwrap(),
    );
    let captured = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::TownCaptured { .. },
                ..
            })
        )
    });
    if result.winner() == Some(BattleSide::Attacker) {
        prop_assert!(left.is_empty(), "{:?} after a win", left);
        let stays = a.hero(visitor).is_some();
        if captured {
            prop_assert!(stays);
            prop_assert_eq!(a.owner(index), Some(owner));
        } else {
            prop_assert!(
                !stays || after.has_decision(owner),
                "{:?} not captured",
                result
            );
            prop_assert_eq!(a.owner(index), b.owner(index));
        }
    } else {
        prop_assert!(!captured);
        prop_assert_eq!(a.owner(index), b.owner(index));
        prop_assert!(
            left.iter().all(|s| had
                .iter()
                .any(|h| (h.slot, h.creature) == (s.slot, s.creature) && h.count >= s.count)),
            "{:?} of {:?}",
            left,
            had
        );
        prop_assert_eq!(
            left.is_empty(),
            result == BattleResult::Draw,
            "{:?}",
            result
        );
    }
    let removed = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectRemoved { .. },
                ..
            })
        )
    });
    prop_assert!(!removed);
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        prop_assert_eq!(
            Some(&treasuries[player.index()][..]),
            after.treasury(player)
        );
    }
    Ok(())
}

/// The end of a battle against a mine's guards (E08 T86b1; ADV-MIN-002, GAM-BAT-001 amended,
/// increment 9's design note §13), a neutral mine's or another player's (whose owner played their
/// side): won, the guards are gone and the mine is flagged for the visitor's owner, told as its
/// flag, unless the winner's level-up is left open (the flag comes after it, GAM-DEC-007); else
/// its owner is kept and its guards are survivors, each of a stack it had by slot and creature
/// with at most its count (none after a draw). No object leaves the map; no treasury changes.
fn check_mine_battle_end(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    (visitor, index, result): (HeroId, usize, BattleResult),
) -> Result<(), TestCaseError> {
    let (treasuries, events) = from_battle(before, events);
    let part = rules.adventure();
    let (b, a) = (before.adventure(), after.adventure());
    let owner = b.hero(visitor).unwrap().owner;
    let (had, left) = (b.mine_guards(part, index), a.mine_guards(part, index));
    let flagged = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectFlagged { owner: o, .. },
                ..
            }) if *o == owner
        )
    });
    if result.winner() == Some(BattleSide::Attacker) {
        prop_assert!(left.is_empty(), "{:?} left after a win", left);
        let levels = events
            .iter()
            .any(|e| matches!(e, GameEvent::LevelUpOpened { hero, .. } if *hero == visitor));
        prop_assert_eq!(flagged, !levels);
        let expected = if levels { b.owner(index) } else { Some(owner) };
        prop_assert_eq!(a.owner(index), expected);
    } else {
        prop_assert!(!flagged);
        prop_assert_eq!(a.owner(index), b.owner(index));
        prop_assert!(
            left.iter().all(|s| had
                .iter()
                .any(|h| (h.slot, h.creature) == (s.slot, s.creature) && h.count >= s.count)),
            "{:?} of {:?}",
            left,
            had
        );
        if result == BattleResult::Draw {
            prop_assert!(left.is_empty());
        }
    }
    let removed = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectRemoved { .. },
                ..
            })
        )
    });
    prop_assert!(!removed, "{:?}", events);
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        prop_assert_eq!(
            Some(&treasuries[player.index()][..]),
            after.treasury(player)
        );
    }
    Ok(())
}

/// The end of a battle against a map garrison (E08 T116b1; ADV-GAR-002, GAM-BAT-001 amended,
/// increment 12's design note §6, §14; the garrison of the visitor's battle tile), an owned one's
/// played by its owner or a neutral one's by the system, unsplit: no object leaves the map and no
/// treasury changes. Won by the visitor's side, the garrison's army is gone; after the winner's
/// levels (GAM-DEC-007) its flag for the visitor's owner, told as its flag, then the exchange
/// ([`check_decisions`]), in this command unless the winner's level-up is left open, its owner
/// kept meanwhile. Else its owner is kept, nothing is flagged, and its army is its survivors,
/// each of a stack it had by slot and creature with at most its count, none after a draw (its
/// next visitor flags it).
fn check_garrison_battle_end(
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    (visitor, index, result): (HeroId, usize, BattleResult),
) -> Result<(), TestCaseError> {
    let (treasuries, events) = from_battle(before, events);
    let (b, a) = (before.adventure(), after.adventure());
    let owner = b.hero(visitor).unwrap().owner;
    let (had, left) = (b.garrison_army(index), a.garrison_army(index));
    let o = b.object(index).unwrap();
    let flagged = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectFlagged { object_type, anchor, owner: to },
                ..
            }) if (Some(*object_type), *anchor, *to) == (o.object_type, o.anchor, owner)
        )
    });
    if result.winner() == Some(BattleSide::Attacker) {
        prop_assert!(left.is_empty(), "{:?} left after a win", left);
        let levels = events
            .iter()
            .any(|e| matches!(e, GameEvent::LevelUpOpened { hero, .. } if *hero == visitor));
        prop_assert_eq!(flagged, !levels);
        let expected = if levels { b.owner(index) } else { Some(owner) };
        prop_assert_eq!(a.owner(index), expected);
    } else {
        prop_assert!(!flagged);
        prop_assert_eq!(a.owner(index), b.owner(index));
        prop_assert!(
            left.iter().all(|s| had
                .iter()
                .any(|h| (h.slot, h.creature) == (s.slot, s.creature) && h.count >= s.count)),
            "{:?} of {:?}",
            left,
            had
        );
        if result == BattleResult::Draw {
            prop_assert!(left.is_empty());
        }
    }
    let removed = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectRemoved { .. },
                ..
            })
        )
    });
    prop_assert!(!removed, "{:?}", events);
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        prop_assert_eq!(
            Some(&treasuries[player.index()][..]),
            after.treasury(player)
        );
    }
    Ok(())
}

/// The map garrisons after an accepted command of `player` (E08 T116b1; increment 12's design
/// note §16; ADV-GAR-002, ADV-GAR-003, ADV-GAR-005, GAM-MAN-001 amended, ADV-OWN-001): a
/// garrison's army changes only by its battle's end ([`check_garrison_battle_end`]) or by an army
/// command of the player's open exchange with it, of a garrison the player owns (by the one owner
/// rule another's or a neutral garrison is never managed), and a non-removable one's stacks
/// never leave (each slot it held keeps its stack: no take, merge, swap or dismissal; only its
/// empty slots take stacks, D-61); its owner changes only by its flag, told with the new owner,
/// which only an empty garrison takes (ADV-OWN-001), or (F1) by its owner's defeat, told freed,
/// its army kept (GAM-END-003, ADV-OWN-004); and a battle started on an anti-magic
/// garrison's entrance, the garrison's own or a hero's standing on it, is fought without magic,
/// every other battle with it (ADV-GAR-005, D-60: the battle's observation, BAT-MAG-061).
fn check_garrisons(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    (player, command): (PlayerId, &GameCommand),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let (b, a) = (before.adventure(), after.adventure());
    // The garrison fought in a battle that ended in this command: its army is the battle's.
    let fought = ended(events).first().and_then(|&(heroes, _)| {
        let attacker = b.hero(heroes[BattleSide::Attacker.index()]?)?;
        if heroes[BattleSide::Defender.index()].is_some() {
            return None;
        }
        let started = events.iter().find_map(|e| match *e {
            GameEvent::BattleStarted { tile, .. } => Some(tile),
            _ => None,
        });
        let tile = before
            .battle(attacker.owner)
            .map(OpenBattle::tile)
            .or(started)?;
        garrison_entered(before, rules, tile)
    });
    // And those whose battle was decided at its start after another's end in the same command (the
    // guard's of the garrison's entrance; E31's quick battle).
    let decided: Vec<usize> = (decided_battles(events).into_iter())
        .filter_map(|(at, tile, _)| match events[at] {
            GameEvent::BattleStarted {
                heroes: [Some(_), None],
                ..
            } => garrison_entered(before, rules, tile),
            _ => None,
        })
        .collect();
    let open = before.exchange(player).map(|e| e.garrison as usize);
    let managed = match command {
        GameCommand::Manage(Manage::Army(army)) => named(army),
        _ => Vec::new(),
    };
    for index in garrisons_of(before, rules) {
        let (had, has) = (b.garrison_army(index), a.garrison_army(index));
        let (was, is) = (b.owner(index), a.owner(index));
        let o = b.object(index).unwrap();
        if was != is {
            // F1 (E31 T4d1b's and #1434's seeds): its owner's defeat made it neutral, told as
            // freed, its army kept (GAM-END-003, ADV-OWN-004: `free_owned`).
            let defeated = |e: &GameEvent| matches!(*e, GameEvent::PlayerDefeated { player, .. } if Some(player) == was);
            let freed = is.is_none()
                && events.iter().any(defeated)
                && events.iter().any(|e| {
                    matches!(
                        *e,
                        GameEvent::Adventure(AdventureEvent {
                            kind: AdventureEventKind::ObjectFreed { object_type, anchor },
                            ..
                        }) if (Some(object_type), anchor) == (o.object_type, o.anchor)
                    )
                });
            let flagged = events.iter().any(|e| {
                matches!(
                    *e,
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::ObjectFlagged { object_type, anchor, owner },
                        ..
                    }) if (Some(object_type), anchor, Some(owner)) == (o.object_type, o.anchor, is)
                )
            });
            prop_assert!(
                freed || flagged,
                "garrison {} taken from {:?} untold ({:?} after)",
                index,
                was,
                is
            );
            prop_assert!(
                freed || has.is_empty(),
                "garrison {} flagged holding {:?}",
                index,
                has
            );
        }
        if had == has || fought == Some(index) || decided.contains(&index) {
            continue;
        }
        let named = managed.contains(&ArmyRef::MapGarrison);
        prop_assert!(
            named && open == Some(index),
            "garrison {}: {:?} became {:?} by {:?}",
            index,
            had,
            has,
            command
        );
        prop_assert_eq!(was, Some(player), "garrison {} managed by another", index);
        if b.garrison_removable(index) == Some(false) {
            prop_assert!(
                had.iter().all(|s| has.contains(s)),
                "non-removable garrison {}: {:?} became {:?}",
                index,
                had,
                has
            );
        }
    }
    // ADV-GAR-005: a battle started in this command, as its attacker's owner sees it.
    for e in events {
        let GameEvent::BattleStarted { heroes, tile, .. } = *e else {
            continue;
        };
        let Some(owner) = heroes[0].and_then(|h| a.hero(h)).map(|h| h.owner) else {
            continue;
        };
        let Some(battle) = observe(after, rules, Viewer::Player(owner)).battle else {
            continue;
        };
        let anti_magic = garrison_entered(before, rules, tile).is_some_and(|i| {
            let ty = b.object(i).and_then(|o| o.object_type);
            let kind = ty.and_then(|ty| rules.adventure().object_type(ty));
            kind.is_some_and(|t| matches!(t.kind, ObjectKind::Garrison { anti_magic: true }))
        });
        prop_assert_eq!(battle.anti_magic, anti_magic, "a battle at {:?}", tile);
    }
    Ok(())
}

/// Whether `events` tell `hero`'s owner that its visit of the object `(object_type, anchor)` gave
/// nothing, for `why` (E08 T116b2; ADV-BON-002 to -008's `NothingGained`).
fn nothing_told(
    events: &[GameEvent],
    hero: HeroId,
    (object_type, anchor): (ObjectTypeId, TilePos),
    why: NothingWhy,
) -> bool {
    events.iter().any(|e| {
        matches!(
            *e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::NothingGained { hero: h, object_type: t, anchor: at, why: w },
                ..
            }) if (h, t, at, w) == (hero, object_type, anchor, why)
        )
    })
}

/// What a stack of `count` may keep at the Sirens whose part is `keep` (E08 T116b2; ADV-BON-008,
/// increment 12's design note §9), read independently of the engine's double product: the exact
/// part `count × numerator ÷ denominator` truncated, or one less (the double quotient of 7 ÷ 10
/// lies below 0.7, so a product on an integer truncates below it), at least one, at most the count.
fn sirens_kept(count: u32, (numerator, denominator): (u32, u32)) -> RangeInclusive<u32> {
    let exact = u64::from(count) * u64::from(numerator) / u64::from(denominator.max(1));
    let exact = u32::try_from(exact).unwrap_or(count).min(count);
    exact.saturating_sub(1).clamp(1, count.max(1))..=exact.clamp(1, count.max(1))
}

/// The bonus visitable `command` visited on `before` (E08 T116b2), with its visitor, its type and
/// anchor, and its kind: a revisit's under its hero, or a move's at its walk's end ([`visited`])
/// when the walk got there, an entered one with every step taken, one visited from a neighbour
/// with all but the last, and no guard's question or battle came (a monster guarding the tile
/// asks or fights first: decision 279's visit, held until the guard is settled).
fn bonus_visited<'r>(
    rules: &'r GameRuleset,
    before: &GameState,
    command: &GameCommand,
    events: &[GameEvent],
) -> Option<(HeroId, (ObjectTypeId, TilePos), &'r ObjectKind)> {
    let index = visited(before, command, events)?;
    let o = before.adventure().object(index)?;
    let object_type = o.object_type?;
    let ty = rules.adventure().object_type(object_type)?;
    if !is_bonus(&ty.kind) {
        return None;
    }
    let hero = match command {
        GameCommand::Adventure(AdventureCommand::Revisit { hero }) => *hero,
        GameCommand::Adventure(AdventureCommand::MoveHero { hero, path }) => {
            let steps = (events.iter())
                .filter(|e| {
                    matches!(
                        e,
                        GameEvent::Adventure(AdventureEvent {
                            kind: AdventureEventKind::HeroStepped { hero: h, .. },
                            ..
                        }) if h == hero
                    )
                })
                .count();
            let guarded = events.iter().any(|e| {
                matches!(
                    e,
                    GameEvent::OfferOpened { .. } | GameEvent::BattleStarted { .. }
                )
            });
            let reached = !guarded
                && match ty.visit {
                    Visit::Enter => steps == path.len(),
                    Visit::Neighbour => steps + 1 == path.len(),
                };
            if !reached {
                return None;
            }
            *hero
        }
        _ => return None,
    };
    Some((hero, (object_type, o.anchor), &ty.kind))
}

/// What a bonus visitable's visit from `before` to `after` gave `hero`'s movement (E08 T116b2;
/// ADV-BON-002, -005): a `bonus` kind's once-mark newly held gives its points (`Some(Some(_))`)
/// or with `drain` sets the points left to 0 (`Some(None)`), the Stables' week mark newly held
/// its points; `None` for neither. A battle the hero fought in the same command (a guard's,
/// decided at its start, GAM-BAT-018) cleared its once-marks before the visit it held
/// (GAM-BAT-014), so a `bonus` kind's mark held before counts as newly held after it.
fn visit_movement(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    hero: HeroId,
    events: &[GameEvent],
) -> Option<Option<u32>> {
    let part = rules.adventure();
    let cleared = (ended(events).iter()).any(|(heroes, _)| heroes.contains(&Some(hero)));
    let (was, is) = (
        before.adventure().visit_marks(hero),
        after.adventure().visit_marks(hero),
    );
    let marked = (part.object_types().iter()).find_map(|ty| match ty.kind {
        ObjectKind::Bonus {
            mark,
            points,
            drain,
            ..
        } if (cleared || !was.bonuses().has_mark(mark)) && is.bonuses().has_mark(mark) => {
            Some((!drain).then_some(points))
        }
        _ => None,
    });
    let stabled = (is.timed().iter())
        .filter(|ty| !was.timed().contains(ty))
        .find_map(|&ty| match part.object_type(ty)?.kind {
            ObjectKind::Stables { points, .. } => Some(Some(points)),
            _ => None,
        });
    marked.or(stabled)
}

/// The bonus visitables' oracle after every command (E08 T116b2; increment 12's design note §16;
/// ADV-BON-002 to -009, GAM-BAT-014), for each hero on the map before and after it:
/// - its once-marks (the battle bonuses' marks, part C) only grow but at the end of a battle it
///   fought, which clears them and the bonuses no mark names, keeping the Sirens' with
///   `ADV-QUIRK-46` off (`strict-fixed`, A-44); at most one mark joins in a command (a visit's, a
///   held visit's after the battle's clear among them), and a bonus visitable's with its amounts:
///   a `bonus` kind's day pair by the weekday, a Fountain of Fortune's luck among its values, the
///   Sirens' none;
/// - its timed marks only grow but at the day's step (the Magic Well's dropped) and the week's
///   (the Stables' too); at most one joins in a command, a Well's or a Stables' type, and with a
///   new day only the town's Stables' of a town event's build, for that town's visitor (E12 T43);
/// - a bonus visitable's visit by a move or a revisit (`visited`): a once-mark already held gives
///   nothing, told (`Visited`), the army and the movement as before; a mark set by a `bonus` kind
///   or a Stables' week mark raises the day's maximum by the kind's points and the points left
///   with it (from the walk's points left at the tile, the query's, or the hero's own on a
///   revisit), or with `drain` sets the points left to 0, the maximum kept; any other visit keeps
///   the maximum; a Well's day mark comes with the spell points set to the hero's maximum, a
///   visit told as nothing with none, and a Spring's visit sets them to twice the maximum or tells
///   nothing (emptied or full), the points kept; the Stables make every slot of `from` `to`, the
///   count kept, told by slot, and tell nothing when neither the movement nor an upgrade comes;
///   the Sirens' visit keeps of each stack of more than one creature what [`sirens_kept`] allows,
///   at least one and never more, a lone creature kept, each loss told as its slot's count, the
///   hero's experience raised when it lost any (the game's sum of the lost hit points);
/// - each player's kind marks only grow, each new one told to it (`KindKnown`) and of a type
///   whose visit sets it (`kind_mark`).
fn check_bonuses(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    command: &GameCommand,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let (b, a) = (before.adventure(), after.adventure());
    let part = rules.adventure();
    let fought: Vec<HeroId> = ended(events)
        .iter()
        .flat_map(|(heroes, _)| heroes.iter().flatten().copied())
        .collect();
    let kept: Vec<u8> = if rules.core().quirks().is_enabled(SIRENS_AGAIN_AFTER_BATTLE) {
        Vec::new()
    } else {
        (part.object_types().iter())
            .filter_map(|ty| match ty.kind {
                ObjectKind::Sirens { mark, .. } => Some(mark),
                _ => None,
            })
            .collect()
    };
    // A battle won against no hero (a monster's, guards') may hold the visit of the tile they
    // guarded, given after the battle's clear (decision 279).
    let held_after = ended(events).iter().any(|&(heroes, result)| {
        heroes[BattleSide::Defender.index()].is_none()
            && result == BattleResult::Victory(BattleSide::Attacker)
    });
    let new_day = after.day() > before.day();
    let new_week = new_day && after.weekday(rules).get() == 1;
    let weekday = before.weekday(rules).get();
    let day_pair = |days: &[(i8, i8)]| days[usize::from(weekday).min(days.len()) - 1];
    // The kind giving the once-mark `mark` among the bonus visitables', with its amounts' check.
    let mark_kind = |mark: u8| {
        part.object_types().iter().find(|ty| match &ty.kind {
            ObjectKind::Bonus { mark: m, .. }
            | ObjectKind::FountainOfFortune { mark: m, .. }
            | ObjectKind::Sirens { mark: m, .. } => *m == mark,
            _ => false,
        })
    };
    for hero in b.heroes() {
        if a.hero(hero.id).is_none() {
            continue;
        }
        let (was, is) = (b.visit_marks(hero.id), a.visit_marks(hero.id));
        // The once-marks.
        let cleared = fought.contains(&hero.id);
        let base: Vec<_> = (was.bonuses().once.iter())
            .filter(|bonus| !cleared || kept.contains(&bonus.mark))
            .copied()
            .collect();
        let once = &is.bonuses().once;
        prop_assert!(
            base.iter().all(|bonus| once.contains(bonus)),
            "{:?}'s once-marks {:?} became {:?} by {:?}",
            hero.id,
            was.bonuses().once,
            once,
            command
        );
        let joined: Vec<_> = once.iter().filter(|bonus| !base.contains(bonus)).collect();
        prop_assert!(joined.len() <= 1, "{:?} gained {:?}", hero.id, joined);
        // The bonuses no mark names end with the battle too, but a visit the battle held gives
        // them again (decision 279: an event's record after its guards' battle, won).
        if cleared && !held_after {
            let (morale, luck) = (is.bonuses().morale, is.bonuses().luck);
            prop_assert_eq!(
                (morale, luck),
                (0, 0),
                "{:?} after its battle: {:?}",
                hero.id,
                events
            );
        }
        for bonus in &joined {
            match mark_kind(bonus.mark).map(|ty| &ty.kind) {
                Some(ObjectKind::Bonus { days, .. }) => {
                    prop_assert_eq!(
                        (bonus.morale, bonus.luck),
                        day_pair(days),
                        "day {}",
                        weekday
                    );
                }
                Some(ObjectKind::FountainOfFortune { values, .. }) => {
                    prop_assert!(
                        bonus.morale == 0 && values.contains(&bonus.luck),
                        "{:?}",
                        bonus
                    );
                }
                Some(ObjectKind::Sirens { .. }) => {
                    prop_assert_eq!((bonus.morale, bonus.luck), (0, 0));
                }
                // Increment 7's marks (a Warrior's Tomb's, a looted Pyramid's): `check_rewards`.
                _ => {}
            }
        }
        // The timed marks.
        let lifetime = |ty: &ObjectTypeId| part.object_type(*ty).and_then(|t| t.kind.timed_mark());
        let base: Vec<ObjectTypeId> = (was.timed().iter())
            .filter(|ty| match lifetime(ty) {
                Some(MarkLifetime::Day) => !new_day,
                Some(MarkLifetime::Week) => !new_week,
                None => true,
            })
            .copied()
            .collect();
        let timed = is.timed();
        prop_assert!(
            base.iter().all(|ty| timed.contains(ty)),
            "{:?}'s timed marks {:?} became {:?} (day {} to {})",
            hero.id,
            was.timed(),
            timed,
            before.day(),
            after.day()
        );
        let joined_timed: Vec<_> = timed.iter().filter(|ty| !base.contains(ty)).collect();
        prop_assert!(
            joined_timed.len() <= 1 && joined_timed.iter().all(|ty| lifetime(ty).is_some()),
            "{:?} gained {:?}",
            hero.id,
            joined_timed
        );
        // A new day gives no mark but a town's Stables' (E12 T43; the inbox's seeds of
        // 2026-12-07): a town event's build at its owner's turn start, after the week's step,
        // visits the town's buildings for its visitor as every build does (TWN-EVT-003,
        // TWN-STB-001: `town_build_effects` 0x5BEDE0's argument "visit"), so with a Stables
        // standing there the visitor holds the week mark of the part's first Stables, and no
        // other hero on the map gains one (the town's garrison hero, which gets it too, is not
        // read here).
        let stables = (part.object_types().iter())
            .position(|ty| matches!(ty.kind, ObjectKind::Stables { .. }))
            .and_then(ObjectTypeId::from_index);
        let stabled = events.iter().any(|e| {
            matches!(*e, GameEvent::TownBuilt { town, event: Some(_), .. }
                if a.town_visitor(town) == Some(hero.id)
                    && (after.towns().get(town))
                        .is_some_and(|t| h3_towns::building_visit(t, rules.towns()).stables))
        });
        prop_assert!(
            !stabled || stables.is_none_or(|ty| timed.contains(&ty)),
            "{:?} without its town's Stables: {:?}",
            hero.id,
            events
        );
        prop_assert!(
            !new_day
                || joined_timed
                    .iter()
                    .all(|&&ty| stabled && Some(ty) == stables),
            "{:?} gained {:?} on day {}: {:?}",
            hero.id,
            joined_timed,
            after.day(),
            events
        );
        // Its points come with the mark, once: the hero then has what a turn started with the mark
        // gives (ADV-MOV-002, HER-ADV-003).
        if new_day && !joined_timed.is_empty() {
            let most = a.day_maximum_of(rules.core(), part, after.heroes(), hero.id);
            let on = a.hero(hero.id).map(|h| (h.movement, h.max_movement));
            prop_assert_eq!(
                on,
                most.map(|most| (most, most)),
                "{:?}: {:?}",
                hero.id,
                events
            );
        }
    }
    // A bonus visitable's visit by a move or a revisit.
    if let Some((hero, named, kind)) = bonus_visited(rules, before, command, events)
        && let (Some(then), Some(now)) = (b.hero(hero), a.hero(hero))
        && fought.is_empty()
    {
        let (was, is) = (b.visit_marks(hero), a.visit_marks(hero));
        let (details_then, details_now) = (before.hero(hero).unwrap(), after.hero(hero).unwrap());
        let gained = |mark: u8| !was.bonuses().has_mark(mark) && is.bonuses().has_mark(mark);
        // The points left the visit started from: the walk's, at the visited tile (an entered
        // one's, the hero on it) when the move takes the query's path there, or the hero's own on
        // a revisit; none known for another path or a visit from a neighbouring tile.
        let start = match command {
            GameCommand::Adventure(AdventureCommand::Revisit { .. }) => Some(then.movement),
            GameCommand::Adventure(AdventureCommand::MoveHero { path, .. })
                if now.pos != then.pos =>
            {
                let reach = reaches(before, rules);
                let reach = reach_of(&reach, hero);
                (reach.path(now.pos).as_deref() == Some(path.as_slice()))
                    .then(|| reach.points_left(now.pos))
                    .flatten()
            }
            _ => None,
        };
        let raised = |points: u32| -> Result<(), TestCaseError> {
            prop_assert_eq!(now.max_movement, then.max_movement.saturating_add(points));
            if let Some(start) = start {
                prop_assert_eq!(now.movement, start.saturating_add(points), "{:?}", command);
            }
            Ok(())
        };
        let held_visited = || nothing_told(events, hero, named, NothingWhy::Visited);
        match kind {
            ObjectKind::Bonus {
                mark,
                points,
                drain,
                ..
            } => {
                if gained(*mark) {
                    if *drain {
                        prop_assert_eq!((now.movement, now.max_movement), (0, then.max_movement));
                    } else {
                        raised(*points)?;
                    }
                } else {
                    prop_assert!(held_visited(), "{:?} at {:?}: {:?}", hero, named, events);
                    prop_assert_eq!(now.max_movement, then.max_movement);
                }
            }
            ObjectKind::FountainOfFortune { mark, .. } => {
                prop_assert!(gained(*mark) || held_visited(), "{:?}: {:?}", named, events);
                prop_assert_eq!(now.max_movement, then.max_movement);
            }
            ObjectKind::Sirens { mark, keep } => {
                prop_assert_eq!(now.max_movement, then.max_movement);
                if !gained(*mark) {
                    prop_assert!(held_visited(), "{:?}: {:?}", named, events);
                    prop_assert_eq!(&now.army, &then.army);
                } else {
                    let mut lost = false;
                    for stack in &then.army {
                        let kept = now.army.iter().find(|s| s.slot == stack.slot);
                        let count = kept.map_or(0, |s| s.count);
                        prop_assert_eq!(kept.map(|s| s.creature), Some(stack.creature));
                        let allowed = if stack.count > 1 {
                            sirens_kept(stack.count, *keep)
                        } else {
                            stack.count..=stack.count
                        };
                        prop_assert!(
                            allowed.contains(&count),
                            "{} of {} kept at the Sirens",
                            count,
                            stack.count
                        );
                        let told = events.iter().any(|e| {
                            matches!(
                                *e,
                                GameEvent::Adventure(AdventureEvent {
                                    kind: AdventureEventKind::SirensLoss { hero: h, slot, creature, count: c },
                                    ..
                                }) if (h, slot, creature, c)
                                    == (hero, stack.slot, stack.creature, stack.count - count)
                            )
                        });
                        prop_assert_eq!(told, count < stack.count, "slot {}", stack.slot);
                        lost |= count < stack.count;
                    }
                    prop_assert_eq!(now.army.len(), then.army.len());
                    // Raised by a loss but at its cap (the bound or the scenario's level limit,
                    // HER-EXP-002, -003).
                    let experience = (details_then.experience, details_now.experience);
                    let capped = experience.0 >= experience_cap(rules, before, details_then.level);
                    prop_assert!(
                        experience.1 >= experience.0
                            && (!lost || capped || experience.1 > experience.0),
                        "experience {:?} at the Sirens",
                        experience
                    );
                }
            }
            ObjectKind::MagicWell => {
                prop_assert_eq!(now.max_movement, then.max_movement);
                let marked = !was.timed().contains(&named.0) && is.timed().contains(&named.0);
                let most = h3_heroes::max_mana(details_now, rules.core());
                if marked {
                    prop_assert_eq!(details_now.mana, most);
                } else {
                    prop_assert!(
                        held_visited() || nothing_told(events, hero, named, NothingWhy::Full),
                        "{:?}: {:?}",
                        named,
                        events
                    );
                    prop_assert_eq!(details_now.mana, details_then.mana);
                }
            }
            ObjectKind::MagicSpring => {
                prop_assert_eq!(now.max_movement, then.max_movement);
                let most = h3_heroes::max_mana(details_now, rules.core());
                let nothing = nothing_told(events, hero, named, NothingWhy::Emptied)
                    || nothing_told(events, hero, named, NothingWhy::Full);
                if nothing {
                    prop_assert_eq!(details_now.mana, details_then.mana);
                } else {
                    prop_assert_eq!(details_now.mana, most.saturating_mul(2));
                }
            }
            ObjectKind::Stables { points, from, to } => {
                let marked = !was.timed().contains(&named.0) && is.timed().contains(&named.0);
                if marked {
                    raised(*points)?;
                } else {
                    prop_assert_eq!(now.max_movement, then.max_movement);
                }
                let mut upgraded = false;
                for stack in &then.army {
                    let now_stack = now.army.iter().find(|s| s.slot == stack.slot);
                    let expected = if stack.creature == *from {
                        *to
                    } else {
                        stack.creature
                    };
                    prop_assert_eq!(
                        now_stack.map(|s| (s.creature, s.count)),
                        Some((expected, stack.count))
                    );
                    let told = events.iter().any(|e| {
                        matches!(
                            *e,
                            GameEvent::Adventure(AdventureEvent {
                                kind: AdventureEventKind::CreaturesUpgraded { hero: h, slot, from: f, to: t },
                                ..
                            }) if (h, slot, f, t) == (hero, stack.slot, *from, *to)
                        )
                    });
                    prop_assert_eq!(told, stack.creature == *from);
                    upgraded |= stack.creature == *from;
                }
                prop_assert_eq!(
                    !marked && !upgraded,
                    held_visited(),
                    "the Stables: {:?}",
                    events
                );
            }
            _ => {}
        }
    }
    // The kind marks.
    for p in 0..before.players() {
        let player = PlayerId::new(u8::try_from(p).unwrap());
        let (had, has) = (b.kinds_known(player), a.kinds_known(player));
        prop_assert!(
            had.iter().all(|ty| has.contains(ty)),
            "{:?}'s kind marks {:?} became {:?}",
            player,
            had,
            has
        );
        for &ty in has.iter().filter(|ty| !had.contains(ty)) {
            prop_assert!(
                part.object_type(ty).is_some_and(|t| t.kind_mark),
                "{:?}",
                ty
            );
            let told = events.iter().any(|e| {
                matches!(
                    *e,
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::KindKnown { object_type },
                        seen_by,
                    }) if object_type == ty && seen_by.contains(player)
                )
            });
            prop_assert!(told, "{:?} learnt {:?} untold", player, ty);
        }
    }
    Ok(())
}

/// The creature bank looted between `before` and `after` (E08 T125b2a; ADV-BNK-005): one not
/// looted before and looted after, with its object index, its drawn level and the artifacts drawn
/// for it (`Resolved::Bank`); none for every other command (a command loots at most one: its
/// visitor's battle, held reward or yes).
fn bank_looted<'r, 's>(
    rules: &'r GameRuleset,
    (before, after): (&'s GameState, &GameState),
) -> Option<(usize, &'r BankLevel, &'s [ArtifactTypeId])> {
    let (b, a) = (before.adventure(), after.adventure());
    let index = (0..b.map().objects().len())
        .find(|&i| bank_kind(before, rules, i).is_some() && !b.is_emptied(i) && a.is_emptied(i))?;
    let bank = bank_kind(before, rules, index)?;
    let (level, artifacts) = b.object(index)?.resolved.bank()?;
    Some((index, bank.levels.get(usize::from(level))?, artifacts))
}

/// The creature banks' oracle after every command (E08 T125b2a; increment 13's design note §17;
/// ADV-BNK-002 to -005, HER-ADV-008, GAM-DEC-007), `player`'s (the system's battle commands its
/// visitor's owner's):
/// - a bank's drawn level and artifacts never change (the static map's), nor its guards but by the
///   end of a battle at it in this command; it stays on the map;
/// - a bank is looted only in a command that ends a won battle at it, answers its winner's
///   level-up (the reward held, GAM-DEC-007) or accepts its question with no guards standing, and
///   then gives the visitor's owner exactly its drawn level's resources, in its order, the
///   visitor exactly the drawn artifacts it can receive, relics first as drawn
///   (`can_receive_artifact`; the others lost), and the level's creature joined (ADV-ARM-007) or
///   held in the army dialog (GAM-DEC-004), nothing else of its own (no experience, skill or
///   spell); the winner gains no level and opens no level-up after the reward's first event;
/// - a looted bank's search tells it is looted and gives its kind's once-bonus (−1 morale) when
///   the hero does not hold its mark ([`check_bank_answer`]).
fn check_banks(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    (player, command): (PlayerId, &GameCommand),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let (b, a) = (before.adventure(), after.adventure());
    // The bank whose battle ended in this command, if one did, with its result.
    let started = events.iter().find_map(|e| match *e {
        GameEvent::BattleStarted { tile, .. } => Some(tile),
        _ => None,
    });
    let fought = ended(events).into_iter().find_map(|(heroes, result)| {
        let hero = heroes[BattleSide::Attacker.index()]?;
        if heroes[BattleSide::Defender.index()].is_some() {
            return None;
        }
        let owner = b.hero(hero)?.owner;
        let tile = before.battle(owner).map(OpenBattle::tile).or(started)?;
        let index = visited_at(before, tile)?;
        bank_kind(before, rules, index).map(|_| (index, hero, result))
    });
    for index in banks_of(before, rules) {
        prop_assert!(!a.is_removed(index), "bank {} removed", index);
        prop_assert_eq!(
            a.object(index).map(|o| &o.resolved),
            b.object(index).map(|o| &o.resolved)
        );
        if fought.is_none_or(|(i, ..)| i != index) {
            prop_assert_eq!(
                a.guards_left(index),
                b.guards_left(index),
                "bank {}'s guards by {:?}",
                index,
                command
            );
        }
    }
    let Some((index, level, artifacts)) = bank_looted(rules, (before, after)) else {
        return Ok(());
    };
    // Who takes it: the battle's winner, the hero whose level-up held it, or the hero asked.
    let answered = matches!(command, GameCommand::Answer(Answer::LevelUp(_)));
    let visitor = match fought {
        Some((i, hero, result)) if i == index => {
            prop_assert_eq!(result.winner(), Some(BattleSide::Attacker), "{:?}", events);
            hero
        }
        _ if answered && before.level_up(player).is_some() => {
            prop_assert!(b.guards_left(index).is_empty(), "bank {}", index);
            before.level_up(player).unwrap().hero
        }
        _ => {
            let asked = before.decision(player).filter(|o| {
                object_index(before, o.object_type, o.anchor) == Some(index)
                    && matches!(command, GameCommand::Answer(Answer::Offer(Consent::Accept)))
            });
            let asked = asked.ok_or_else(|| fail(format!("bank {index} looted by {command:?}")))?;
            prop_assert!(b.guards_left(index).is_empty(), "bank {}", index);
            asked.hero
        }
    };
    let owner = b.hero(visitor).map(|h| h.owner);
    let from = events
        .iter()
        .position(|e| matches!(e, GameEvent::BattleEnded { .. }))
        .map_or(0, |at| at + 1);
    let reward = &events[from..];
    // The resources, in the level's order.
    let gained: Vec<(ResourceId, u32)> = (reward.iter())
        .filter_map(|e| match *e {
            GameEvent::ResourceGained {
                player: p,
                resource,
                amount,
            } if Some(p) == owner => Some((resource, amount)),
            _ => None,
        })
        .collect();
    prop_assert_eq!(&gained[..], &level.resources[..], "bank {}", index);
    // The artifacts, each the hero can receive as the earlier ones leave it.
    let added: Vec<ArtifactTypeId> = (reward.iter())
        .filter_map(|e| match *e {
            GameEvent::HeroChanged {
                hero,
                change: HeroChange::AddArtifact(item),
                ..
            } if hero == visitor => Some(item.artifact),
            _ => None,
        })
        .collect();
    let mut details = before.hero(visitor).unwrap().clone();
    let mut expected = Vec::new();
    for e in &events[..from] {
        if let GameEvent::HeroChanged { hero, change, .. } = *e
            && hero == visitor
        {
            h3_heroes::apply_change(&mut details, rules.core(), change);
        }
    }
    for &artifact in artifacts {
        let item = h3_heroes::ArtifactInstance::from(artifact);
        if h3_heroes::can_receive_artifact(&details, rules.core(), item) {
            h3_heroes::apply_change(&mut details, rules.core(), HeroChange::AddArtifact(item));
            expected.push(artifact);
        }
    }
    prop_assert_eq!(
        added,
        expected,
        "bank {}'s artifacts {:?}",
        index,
        artifacts
    );
    // The creature, joined or held.
    let creatures: Vec<(CreatureTypeId, u32)> = (reward.iter())
        .filter_map(|e| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::CreaturesJoined {
                        hero,
                        creature,
                        count,
                    },
                ..
            }) if hero == visitor => Some((creature, count)),
            GameEvent::ArmyDialogOpened { hero, stack, .. } if hero == visitor => {
                Some((stack.creature, stack.count))
            }
            _ => None,
        })
        .collect();
    let creature = level.creature.map(|(c, count)| (c, u32::from(count)));
    prop_assert_eq!(creatures, creature.into_iter().collect::<Vec<_>>());
    // The winner's levels first (GAM-DEC-007), then nothing else of its own: no level, no
    // experience, skill or spell (the battle's experience comes before).
    let first = reward.iter().position(|e| match *e {
        GameEvent::ResourceGained { player: p, .. } => Some(p) == owner,
        GameEvent::HeroChanged {
            hero,
            change: HeroChange::AddArtifact(_),
            ..
        }
        | GameEvent::ArmyDialogOpened { hero, .. }
        | GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::CreaturesJoined { hero, .. },
            ..
        }) => hero == visitor,
        _ => false,
    });
    let late = first.is_some_and(|first| {
        reward[first..].iter().any(|e| {
            matches!(
                *e,
                GameEvent::LevelUpOpened { hero, .. }
                    | GameEvent::LevelGained { hero, .. }
                    | GameEvent::HeroChanged {
                        hero,
                        change: HeroChange::GainPrimary(_)
                            | HeroChange::RaiseSkill { .. }
                            | HeroChange::LearnSpell(_)
                            | HeroChange::GainExperience(_),
                        ..
                    }
                    if hero == visitor
            )
        })
    });
    prop_assert!(!late, "after bank {}'s reward: {:?}", index, reward);
    Ok(())
}

/// The end of a battle against a creature bank's guards (E08 T125b2a; ADV-BNK-004, ADV-BNK-005,
/// GAM-DEC-007; increment 13's design note §7, §8): the bank stays on the map, no side
/// surrenders. Won, none of its guards stand, and the bank is looted in this command, its reward
/// given ([`check_banks`]), unless the winner's level-up is left open (the reward comes after
/// it); else it is not looted and its guards are survivors, each of a stack it had by slot and
/// creature with at most its count, none only after a draw. Only the visitor's owner's treasury
/// changes, by the reward's resources ([`check_banks`]).
fn check_bank_battle_end(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    (visitor, index, result): (HeroId, usize, BattleResult),
) -> Result<(), TestCaseError> {
    let (b, a) = (before.adventure(), after.adventure());
    let (treasuries, events) = from_battle(before, events);
    let owner = b.hero(visitor).unwrap().owner;
    prop_assert!(!a.is_removed(index), "bank {} removed", index);
    prop_assert!(
        !matches!(result, BattleResult::Surrender(_)),
        "{:?}",
        result
    );
    if result.winner() == Some(BattleSide::Attacker) {
        prop_assert!(a.guards_left(index).is_empty(), "bank {}", index);
        let held = after.level_up(owner).is_some_and(|l| l.hero == visitor);
        prop_assert_eq!(a.is_emptied(index), !held, "bank {}: {:?}", index, events);
    } else {
        prop_assert!(!a.is_emptied(index), "bank {} looted", index);
        let (had, left) = (b.guards_left(index), a.guards_left(index));
        prop_assert!(
            left.iter().all(|s| had
                .iter()
                .any(|h| (h.slot, h.creature) == (s.slot, s.creature) && h.count >= s.count)),
            "{:?} of {:?}",
            left,
            had
        );
        prop_assert_eq!(left.is_empty(), result == BattleResult::Draw);
    }
    let reward = bank_looted(rules, (before, after));
    let mut treasury = treasuries[owner.index()].clone();
    for &(resource, amount) in reward.iter().flat_map(|(_, level, _)| &level.resources) {
        treasury[usize::from(resource.raw())] += amount;
    }
    prop_assert_eq!(after.treasury(owner).unwrap(), &treasury[..]);
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        if player != owner {
            prop_assert_eq!(
                Some(&treasuries[player.index()][..]),
                after.treasury(player)
            );
        }
    }
    Ok(())
}

/// An accepted question of the creature bank at `index` (E08 T125b2a; ADV-BNK-003, ADV-BNK-004,
/// GAM-BAT-001, BAT-SET-001, BAT-TAC-001, BAT-GEO-004, BAT-WAR-001; increment 13's design note §6,
/// §7, §12, §14; HER-ADV-008), asked of `player`'s hero `hero`: afterwards its team holds the mark
/// (a search kind's set at the yes); a looted one is told so to `player` alone, fights nothing and
/// gives a search kind's once-bonus to a hero without its mark; one with no guards standing fights
/// nothing and is looted (its reward: [`check_banks`]); else the battle against its guards starts
/// at once, at a tile it is visited from, without a defending hero, owned by nobody, not looted
/// meanwhile: each side's stacks its army's as they stood, by slot (no war machine), at the bank
/// positions by their ordinal among its filled slots, no natural obstacle and no tactics phase.
fn check_bank_answer(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    player: PlayerId,
    (hero, index): (HeroId, usize),
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let (b, a) = (before.adventure(), after.adventure());
    prop_assert!(
        a.knows(player, index),
        "bank {} unmarked after its yes",
        index
    );
    let object = b.object(index).unwrap();
    let started = events.iter().find_map(|e| match *e {
        GameEvent::BattleStarted { heroes, tile, .. } => Some((heroes, tile)),
        _ => None,
    });
    let looted = events.iter().any(|e| {
        matches!(
            *e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectEmpty { object_type, anchor },
                seen_by,
            }) if (Some(object_type), anchor, seen_by)
                == (object.object_type, object.anchor, Viewers::NONE.with(player))
        )
    });
    prop_assert_eq!(looted, b.is_emptied(index), "{:?}", events);
    // A looted search kind's once-bonus by its mark (HER-ADV-008; increment 13's design note §12):
    // given unless the hero holds the mark, which a battle's end clears ([`check_bonuses`]).
    let once = bank_kind(before, rules, index).and_then(|bank| bank.looted);
    if let Some(bonus) = once.filter(|_| looted) {
        let (was, is) = (b.visit_marks(hero).bonuses(), a.visit_marks(hero).bonuses());
        if was.has_mark(bonus.mark) {
            prop_assert_eq!(&is.once, &was.once, "bank {}", index);
        } else {
            prop_assert!(
                is.once.contains(&bonus.visit()),
                "bank {}: {:?}",
                index,
                is.once
            );
        }
    }
    let guards = b.guards_left(index);
    if looted || guards.is_empty() {
        prop_assert!(started.is_none(), "bank {}: {:?}", index, events);
        prop_assert!(
            a.is_emptied(index),
            "bank {} not looted: {:?}",
            index,
            events
        );
        return Ok(());
    }
    let Some((heroes, tile)) = started else {
        return Err(fail(format!("bank {index} without its battle: {events:?}")));
    };
    prop_assert_eq!(heroes, [Some(hero), None]);
    prop_assert_eq!(visited_at(before, tile), Some(index));
    // Its battle decided in the answer (E31's quick battle), [`check_bank_battle_end`] says
    // whether it is looted there.
    prop_assert!(!decided_battles(events).is_empty() || !a.is_emptied(index));
    if let Some(battle) = after.battle(player) {
        prop_assert_eq!(battle.owners(), [Some(player), None]);
        prop_assert_eq!(battle.tile(), tile);
        let state = battle.state();
        prop_assert!(state.obstacles().is_empty(), "obstacles at bank {}", index);
        prop_assert!(state.tactics().is_none(), "tactics at bank {}", index);
        let params = rules.battle().battle();
        let field = Field::new(params.field);
        let attacker = &b.hero(hero).unwrap().army;
        for (side, army) in [
            (BattleSide::Attacker, &attacker[..]),
            (BattleSide::Defender, guards),
        ] {
            let stacks: Vec<_> = (state.stacks().iter()).filter(|s| s.side == side).collect();
            let mut expected: Vec<_> = army.iter().map(|s| (s.slot, s.creature, s.count)).collect();
            expected.sort_by_key(|&(slot, ..)| slot);
            let set: Vec<_> = stacks
                .iter()
                .map(|s| (s.slot, s.creature, s.count))
                .collect();
            prop_assert_eq!(set, expected, "{:?} at bank {}", side, index);
            for (ordinal, s) in stacks.into_iter().enumerate() {
                let (x, y) = params.bank_position(side.index(), ordinal).unwrap();
                let hex = field.hex(i32::from(x), i32::from(y));
                prop_assert_eq!(Some(s.hex), hex, "{:?} {}", side, ordinal);
            }
        }
    }
    Ok(())
}

/// The end of a battle against a dwelling's guards (E08 T95a2; ADV-DWL-004, GAM-BAT-001 amended,
/// increment 10's design note §7 step 2, §12), a neutral dwelling's or another player's (the
/// system played its guards, unsplit, whoever its owner): its creatures' counts are kept, no
/// object leaves the map, no treasury changes, and nothing tells its guards or its emptiness. Won,
/// the guards are gone; after the winner's levels (GAM-DEC-007) the visit goes on for a visitor
/// still on the map: the dwelling is flagged for the visitor's owner, told as its flag, then asks
/// that player's hero the hire question (its kind: [`check_decisions`]), in this command unless the
/// winner's level-up is left open, its owner kept meanwhile. Else its owner is kept, nothing is
/// flagged or asked, and its guards are survivors, each of a stack it had by slot and creature
/// with at most its count, some unless after a draw (none).
fn check_dwelling_battle_end(
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    (visitor, index, result): (HeroId, usize, BattleResult),
) -> Result<(), TestCaseError> {
    let (treasuries, events) = from_battle(before, events);
    let (b, a) = (before.adventure(), after.adventure());
    let owner = b.hero(visitor).unwrap().owner;
    // A found index read through `object` (`docs/lanes/adventure/TRAPS.md`, objects added in
    // play).
    let object = b.object(index).unwrap();
    let (object_type, anchor) = (object.object_type.unwrap(), object.anchor);
    let (had, left) = (b.dwelling_guards(index), a.dwelling_guards(index));
    prop_assert_eq!(a.dwelling_counts(index), b.dwelling_counts(index));
    let flagged = events.iter().position(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectFlagged {
                    object_type: t,
                    anchor: at,
                    ..
                },
                ..
            }) if (*t, *at) == (object_type, anchor)
        )
    });
    let asked = events.iter().position(|e| {
        matches!(
            e,
            GameEvent::OfferOpened {
                player,
                hero,
                object_type: t,
                anchor: at,
            } if (*player, *hero, *t, *at) == (owner, visitor, object_type, anchor)
        )
    });
    let told = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectRemoved { .. }
                    | AdventureEventKind::ObjectEmpty { .. }
                    | AdventureEventKind::GuardsChanged { .. },
                ..
            })
        )
    });
    prop_assert!(!told, "{:?}", events);
    if result.winner() == Some(BattleSide::Attacker) {
        prop_assert!(left.is_empty(), "{:?} left after a win", left);
        let levels = events
            .iter()
            .any(|e| matches!(e, GameEvent::LevelUpOpened { hero, .. } if *hero == visitor));
        let rest = !levels && a.hero(visitor).is_some();
        prop_assert_eq!(flagged.is_some(), rest, "{:?}", events);
        prop_assert_eq!(asked.is_some(), rest, "{:?}", events);
        prop_assert!(
            flagged <= asked,
            "the flag after the question: {:?}",
            events
        );
        let expected = if rest { Some(owner) } else { b.owner(index) };
        prop_assert_eq!(a.owner(index), expected);
    } else {
        prop_assert_eq!((flagged, asked), (None, None), "{:?}", events);
        prop_assert_eq!(a.owner(index), b.owner(index));
        prop_assert!(
            left.iter().all(|s| had
                .iter()
                .any(|h| (h.slot, h.creature) == (s.slot, s.creature) && h.count >= s.count)),
            "{:?} of {:?}",
            left,
            had
        );
        prop_assert_eq!(left.is_empty(), result == BattleResult::Draw, "{:?}", left);
    }
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        prop_assert_eq!(
            Some(&treasuries[player.index()][..]),
            after.treasury(player)
        );
    }
    Ok(())
}

/// The heroes' levels by their experience, in every state the plans reach (E08 T31, increment 4's
/// design note §14; HER-EXP-002, HER-EXP-003, GAM-DEC-002), against an oracle of the ruleset's
/// thresholds (a level is the number of thresholds at or below the experience, at most the highest
/// level): no hero's level is above its experience's, nor its experience above the bound (the
/// threshold after the highest level, less one) or the scenario's level limit's threshold (or its
/// own level's, if higher); a hero has a pending level only while a level-up of its owner is open
/// for it, of the level after its own, or (E09 T67c) waits behind the open one (GAM-DEC-002: a
/// build's garrison hero's, then its visitor's, TWN-ONC-001). One level-up shows, its hero on the
/// map or (E09 T29b) in a town's garrison, and the game waits for its owner (ADR-0017 point 6) and
/// for no one else.
fn check_progression(rules: &GameRuleset, state: &GameState) -> Result<(), TestCaseError> {
    // E10 T4: the end drops an open level-up (GAM-END-007), its hero's level left pending.
    if state.is_over() {
        return Ok(());
    }
    let params = rules.core().hero_params().unwrap();
    let thresholds = &params.experience;
    let max = params.max_level;
    let waiting = state.waiting_for();
    let open = waiting.and_then(|player| state.level_up(player));
    prop_assert_eq!(
        waiting.is_some(),
        open.is_some(),
        "waiting for {:?}",
        waiting
    );
    for player in (0..state.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        prop_assert!(Some(player) == waiting || state.level_up(player).is_none());
    }
    // E09 T29b: a hero's owner, on the map or in a town's garrison, which wins its siege's
    // defence (TWN-SIE-001 amended; the plans' `Step::Town` enters the garrisons since T29b).
    let adventure = state.adventure();
    let owner = |hero: HeroId| {
        adventure.hero(hero).map(|h| h.owner).or_else(|| {
            let mut held = adventure.town_heroes().iter().map(|(_, h)| h);
            held.find(|h| h.id == hero).map(|h| h.owner)
        })
    };
    if let Some(view) = open {
        prop_assert_eq!(owner(view.hero), waiting, "{:?}", view);
    }
    for (index, details) in state.heroes().iter().enumerate() {
        let id = HeroId::new(u16::try_from(index).unwrap());
        let (level, experience) = (details.level, details.experience);
        let reached = thresholds.iter().filter(|&&t| t <= experience).count();
        let reached = u8::try_from(reached).unwrap().min(max);
        prop_assert!(
            experience <= experience_cap(rules, state, level),
            "{:?}: {} experience",
            id,
            experience
        );
        prop_assert!(
            level <= reached,
            "{:?}: level {} at {} experience",
            id,
            level,
            experience
        );
        match open.filter(|view| view.hero == id) {
            Some(view) => {
                prop_assert!(reached > level, "{:?} without a pending level", view);
                prop_assert_eq!(view.level, level + 1);
            }
            // E09 T67c: its level-up waits behind its owner's shown one.
            None if open.is_some() && reached > level => {
                prop_assert_eq!(owner(id), waiting, "{:?}: a pending level", id);
            }
            None => prop_assert_eq!(
                reached,
                level,
                "{:?}: a pending level at {} experience",
                id,
                experience
            ),
        }
    }
    Ok(())
}

/// The most experience a hero at `level` may have in `state` (HER-EXP-002, HER-EXP-003; E08 T31,
/// an oracle of the ruleset's thresholds): the threshold of the scenario's level limit, or without
/// one the bound (the threshold after the highest level, less one); its own level's if higher.
fn experience_cap(rules: &GameRuleset, state: &GameState, level: u8) -> u32 {
    let params = rules.core().hero_params().unwrap();
    let threshold = |level: u8| params.experience[usize::from(level.max(1)) - 1];
    let (limit, max) = (state.level_limit(), params.max_level);
    let cap = if (1..=max).contains(&limit) {
        threshold(limit)
    } else {
        threshold(max + 1) - 1
    };
    cap.max(threshold(level))
}

/// The heroes' part of [`check_battle_end`] (E08 T19a2a): each change goes to one of the
/// battle's heroes and is told to its owner; every other hero's details stay; a battle hero's
/// experience grows by the gains it is told (only one that stays on the map, since E09 T29b or in
/// its town's garrison, gains), its spell
/// points become the last it is told, its artifacts change in number by the ones it is told it
/// received and lost, its level, primary and secondary skills by the levels it is told it gained
/// (E08 T30: only one that stays on the map, each the next level), and nothing else of it
/// changes; the two heroes' artifacts only move between them or leave with a destroyed war
/// machine; since E09 T38b1 one that leaves without returning ends with its spell points full.
/// Since E08 T64b the winner that stays also changes by a reward's changes after the
/// battle (a guarded object's, an event's; GAM-DEC-007), applied in the order told with its
/// levels, every battle hero's bonuses end (GAM-BAT-014), and an artifact appears only as one an
/// object that left the map held (a guarded artifact's, a monster's treasure, ADV-MON-011) or (E08
/// T125b2a) one drawn for a creature bank looted in the command (ADV-BNK-005). (E09 T84) A hero
/// of a side that did not win (both after a draw) carrying the Grail loses one, which leaves the
/// game (TWN-GRB-003: never captured).
fn check_heroes_after_battle(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    events: &[GameEvent],
    (heroes, result): ([Option<HeroId>; 2], BattleResult),
) -> Result<(), TestCaseError> {
    let fought: Vec<HeroId> = heroes.iter().flatten().copied().collect();
    for event in events {
        if let GameEvent::HeroChanged { player, hero, .. } = *event {
            prop_assert!(fought.contains(&hero), "{:?} changed", hero);
            prop_assert_eq!(player, hero_anywhere(before, hero).unwrap().owner);
        }
    }
    for (i, (b, a)) in before.heroes().iter().zip(after.heroes()).enumerate() {
        let id = HeroId::new(u16::try_from(i).unwrap());
        if !fought.contains(&id) {
            prop_assert_eq!(b, a);
            continue;
        }
        let (mut experience, mut mana, mut items) = (
            b.experience,
            b.mana,
            b.worn.iter().flatten().count() + b.backpack.len(),
        );
        // The rest of the details (level, primary and secondary skills, spells, bonuses) by the
        // changes and levels told, in order.
        let mut told = (**b).clone();
        // E09 T29b: on the map or in its town's garrison ([`hero_anywhere`]).
        let stays = hero_anywhere(after, id).is_some();
        for event in events {
            match *event {
                GameEvent::HeroChanged { hero, change, .. } if hero == id => match change {
                    // E08 T31: under the bound and the scenario's level limit (HER-EXP-002, -003).
                    HeroChange::GainExperience(points) => {
                        prop_assert!(stays, "{:?} gained", id);
                        let cap = experience_cap(rules, before, b.level);
                        experience = experience.saturating_add(points).min(cap);
                    }
                    HeroChange::SetSpellPoints(points) => mana = points,
                    HeroChange::AddArtifact(_) => items += 1,
                    HeroChange::RemoveArtifact(_) => items -= 1,
                    // E08 T19a2b: only the winner that stays learns (Eagle Eye's picks; since
                    // E08 T64b a reward's spells after the battle too).
                    HeroChange::LearnSpell(_) => {
                        prop_assert!(stays, "{:?} learned", id);
                        h3_heroes::apply_change(&mut told, rules.core(), change);
                    }
                    // E08 T27: a battle tells no level; the game gives them (T30).
                    HeroChange::GainLevel { .. } => prop_assert!(false, "{:?} told a level", id),
                    // E08 T49a: nor a placed artifact (a move's).
                    HeroChange::PlaceArtifact { .. } => {
                        prop_assert!(false, "{:?} told a place", id);
                    }
                    // E08 T64b: a reward's changes after the battle, the winner's that stays (a
                    // guarded object's, an event's held on the tile; GAM-DEC-007). The bonuses'
                    // end (GAM-BAT-014) is the hero on the map's since E08 T115a.
                    HeroChange::GainPrimary(_) | HeroChange::RaiseSkill { .. } => {
                        prop_assert!(stays, "{:?} told a reward", id);
                        h3_heroes::apply_change(&mut told, rules.core(), change);
                    }
                },
                // E08 T30: the levels it is told it gained, each the next level, only one that
                // stays on the map (GAM-DEC-002, HER-LVL-005).
                GameEvent::LevelGained {
                    player,
                    hero,
                    level,
                    primary,
                    skill,
                } if hero == id => {
                    prop_assert!(stays, "{:?} levelled", id);
                    prop_assert_eq!(player, hero_anywhere(before, id).unwrap().owner);
                    prop_assert_eq!(level, told.level + 1);
                    // The offers' levels after the last level told are the hero's (one command
                    // may give several levels).
                    let change = HeroChange::GainLevel {
                        primary,
                        learned: skill,
                        offered: if level == a.level {
                            a.offered
                        } else {
                            told.offered
                        },
                    };
                    told.experience = experience;
                    let checked = h3_heroes::check_change(&told, rules.core(), change);
                    prop_assert!(checked.is_ok(), "{:?}: {:?}", change, checked);
                    h3_heroes::apply_change(&mut told, rules.core(), change);
                }
                _ => {}
            }
        }
        // E09 T38b1: a hero that leaves the game without returning has its spell points full
        // after, untold (TWN-TAV-006); a returning one, named by its owner's `TavernOffered`,
        // keeps the battle's.
        let returned = events.iter().any(
            |e| matches!(*e, GameEvent::TavernOffered { hero: Some(view), .. } if view.id == id),
        );
        if !stays && !returned {
            mana = h3_heroes::max_mana(a, rules.core());
        }
        prop_assert_eq!((a.experience, a.mana), (experience, mana));
        prop_assert_eq!(a.worn.iter().flatten().count() + a.backpack.len(), items);
        prop_assert_eq!(
            (a.hero_type, a.level, a.primary, &a.skills, &a.spells),
            (
                told.hero_type,
                told.level,
                told.primary,
                &told.skills,
                &told.spells
            )
        );
    }
    // E08 T19a2b: creatures are raised into the army of a battle hero that stays, told to its
    // owner, as a stack of the creature told with at least that many; (E09 T40b's CI of the
    // shifted cover cases) less what a Whirlpool the winner then enters takes of them, told after
    // (a guard's battle on its entrance, the visit held for after it: ADV-TEL-006).
    for (at, event) in events.iter().enumerate() {
        if let GameEvent::CreaturesRaised {
            player,
            hero,
            creature,
            count,
        } = *event
        {
            prop_assert!(fought.contains(&hero), "{:?} raised", hero);
            // E09 T29b: a garrison hero that won its defence raises in its army too.
            prop_assert_eq!(player, hero_anywhere(before, hero).unwrap().owner);
            let lost: u32 = events[at..]
                .iter()
                .map(|e| match e {
                    GameEvent::Adventure(AdventureEvent {
                        kind:
                            AdventureEventKind::WhirlpoolLoss {
                                hero: h,
                                creature: c,
                                count: n,
                                ..
                            },
                        ..
                    }) if *h == hero && *c == creature => *n,
                    _ => 0,
                })
                .sum();
            let left = count.saturating_sub(lost);
            let stays = hero_anywhere(after, hero);
            prop_assert!(
                stays.is_some_and(|h| left == 0
                    || h.army
                        .iter()
                        .any(|s| s.creature == creature && s.count >= left)),
                "{:?} raised {} of {:?}",
                hero,
                count,
                creature
            );
        }
    }
    let items = |state: &GameState| {
        let mut all: Vec<_> = fought
            .iter()
            .flat_map(|&id| {
                let d = state.hero(id).unwrap();
                d.worn
                    .iter()
                    .flatten()
                    .chain(&d.backpack)
                    .copied()
                    .collect::<Vec<_>>()
            })
            .map(|item| (item.artifact.raw(), item.spell.map(|s| s.raw())))
            .collect();
        all.sort_unstable();
        all
    };
    let mut gone = items(before);
    let mut held = left_with(before, after);
    // E08 T125b2a: a creature bank looted in the battle's command, after its winner's levels
    // (ADV-BNK-005): its drawn artifacts.
    let looted = bank_looted(rules, (before, after));
    held.extend((looted.iter()).flat_map(|&(_, _, drawn)| drawn.iter().map(|a| (a.raw(), None))));
    for item in items(after) {
        if let Some(at) = gone.iter().position(|&i| i == item) {
            gone.remove(at);
            continue;
        }
        let at = held.iter().position(|&i| i == item);
        prop_assert!(at.is_some(), "{:?} appeared", item);
        held.remove(at.unwrap());
    }
    // E09 T84: one Grail of each hero of a side that did not win leaves the game (TWN-GRB-003).
    let grail = rules.core().grail_artifact().map(|a| (a.raw(), None));
    let carries = |id: HeroId| {
        let d = before.hero(id).unwrap();
        (d.worn.iter().flatten().chain(&d.backpack))
            .any(|i| Some((i.artifact.raw(), i.spell.map(|s| s.raw()))) == grail)
    };
    for (side, hero) in heroes.iter().enumerate() {
        let lost = result.winner().map(|w| w.index()) != Some(side);
        if let Some(hero) = hero.filter(|&id| lost && carries(id)) {
            let at = gone.iter().position(|&i| Some(i) == grail);
            prop_assert!(at.is_some(), "{:?} kept its Grail", hero);
            gone.remove(at.unwrap());
        }
    }
    for (artifact, _) in gone {
        let lost = rules
            .core()
            .artifact(ArtifactTypeId::from_raw(artifact))
            .unwrap();
        prop_assert!(lost.war_machine.is_some(), "{:?} vanished", lost.key);
    }
    Ok(())
}

/// The artifacts the objects that left the map in a step held, as artifact and spell codes (E08
/// T64b): a placed or guarded artifact's or a scroll's, a random artifact's drawn one, a
/// monster's treasure artifact (ADV-MON-011).
fn left_with(before: &GameState, after: &GameState) -> Vec<(u16, Option<u16>)> {
    let map = before.adventure().map();
    let left = map
        .objects()
        .iter()
        .enumerate()
        .filter(|&(i, _)| !before.adventure().is_removed(i) && after.adventure().is_removed(i));
    left.filter_map(|(_, o)| match &o.holds {
        Holds::Artifact(item) => Some((item.artifact.raw(), item.spell.map(|s| s.raw()))),
        _ => o
            .resolved
            .artifact()
            .or_else(|| o.monster.as_ref().and_then(|m| m.artifact))
            .map(|artifact| (artifact.raw(), None)),
    })
    .collect()
}

/// The pending decisions (GAM-DEC-001, ADV-VIS-001, ADV-VIS-004; E08 T14b, T15a) and the keys
/// (ADV-VIS-003), after an accepted command of `actor` (for the system's, the player whose battle
/// it plays): an offer opens, as the actor's decision, only when it was told so and could pay the
/// price, the object's type's (the actor's treasury after the command holds it), or is refused
/// when it could not; a Cartographer's offers its reveal for its price to a player that has not
/// bought its type, a border guard's its passage without a price to a holder of its key, (E08
/// T20b3b1) a monster's its group to join (for free, or for gold the actor holds) or its flight,
/// never refused (an offer to join for gold the actor cannot pay does not open), (E08 T21a) a
/// guarded pile's question while its guards stand and its message asks, never refused; an answer
/// closes the decision it names; only an accepted Cartographer's adds the type to the actor's purchases;
/// an accepted guard's removes the guard, an accepted join (told as the creatures joining) and a
/// declined flight the monster, each told as its removal, and an accepted pursuit or question
/// starts its battle; the actor's keys grow only by the keys it is told it gained, each one it did not hold;
/// nothing else changes either. Since E08 T64b increment 7's offers too: a guarded artifact's or
/// scroll's question as a pile's, a gift's price (the Tree of Knowledge's drawn one; a School's
/// choice refused so when the treasury cannot pay), the Warrior's Tomb's, a box's and the
/// Pyramid's questions, never refused; a choice and a University open and close as told. Since
/// E08 T95b an accepted hire question's dialog opens where [`hire_opens`] says, and closes as told.
fn check_decisions(
    rules: &GameRuleset,
    (before, after): (&GameState, &GameState),
    actor: PlayerId,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    // E10 T4: a command whose check defeated a player or ended the game drops decisions
    // (GAM-END-003, -007): the end's tests' (`h3_game`'s `tests::end`).
    if events.iter().any(|e| {
        matches!(
            e,
            GameEvent::PlayerDefeated { .. } | GameEvent::GameOver { .. }
        )
    }) {
        return Ok(());
    }
    let affords = |state: &GameState, price: &[(ResourceId, u32)]| {
        let held = state.treasury(actor).unwrap();
        price
            .iter()
            .all(|&(resource, amount)| held[usize::from(resource.raw())] >= amount)
    };
    let mut decision = before.decision(actor).cloned();
    let mut bought: Vec<_> = before.adventure().bought(actor).collect();
    let mut keys = before.adventure().keys(actor);
    let mut passed = None;
    for event in events {
        match *event {
            GameEvent::OfferOpened {
                player,
                hero,
                object_type,
                anchor,
            }
            | GameEvent::OfferRefused {
                player,
                hero,
                object_type,
                anchor,
            } => {
                let opened = matches!(event, GameEvent::OfferOpened { .. });
                prop_assert_eq!(player, actor);
                prop_assert!(decision.is_none());
                prop_assert_eq!(after.adventure().hero(hero).map(|h| h.owner), Some(actor));
                let kind = &rules.adventure().object_type(object_type).unwrap().kind;
                let kind = match kind {
                    ObjectKind::Monster { .. } => {
                        prop_assert!(opened, "{:?}: a monster's offer is never refused", event);
                        let open = after.decision(actor).map(|o| o.kind.clone());
                        prop_assert!(
                            matches!(
                                open,
                                Some(
                                    OfferKind::Join
                                        | OfferKind::JoinForGold { .. }
                                        | OfferKind::Pursue
                                )
                            ),
                            "{:?}: {:?}",
                            event,
                            open
                        );
                        open.unwrap()
                    }
                    ObjectKind::RevealTerrain { price, .. } => {
                        prop_assert!(!bought.contains(&object_type));
                        OfferKind::Reveal {
                            price: price.clone(),
                        }
                    }
                    ObjectKind::KeyGuard { key } => {
                        prop_assert!(keys >> key & 1 == 1, "{:?} without the key", event);
                        OfferKind::Pass
                    }
                    // E08 T21a: a guarded pile asks while its guards stand, never refused; (E08
                    // T64b) a guarded artifact (ADV-PIK-007) and a guarded scroll with a text
                    // (ADV-PIK-008) too.
                    ObjectKind::Pickup(_) | ObjectKind::Artifact { .. } | ObjectKind::Scroll => {
                        prop_assert!(opened, "{:?}: a pile's question is never refused", event);
                        let map = before.adventure().map();
                        let asks = map.objects().iter().enumerate().any(|(i, o)| {
                            (o.object_type, o.anchor) == (Some(object_type), anchor)
                                && !before.adventure().is_removed(i)
                                && o.guards.as_ref().is_some_and(|g| g.question)
                                && !before.adventure().guards_left(i).is_empty()
                        });
                        prop_assert!(asks, "{:?} without guards that ask", event);
                        OfferKind::Fight
                    }
                    // E08 T64b (T62a, T63a): a gift's price, the Tree of Knowledge's drawn one,
                    // refused when the treasury cannot pay it; a School's choice is refused so
                    // too (its price; ADV-TCH-002), and opens as a choice otherwise.
                    ObjectKind::Gift(gift) => OfferKind::Gift {
                        price: gift_price(before, gift, (object_type, anchor)),
                    },
                    // E08 T64b (T62a, T62b1): the Warrior's Tomb's, a box's and the Pyramid's
                    // questions, never refused.
                    ObjectKind::Find(_) | ObjectKind::PandoraBox | ObjectKind::Pyramid(_) => {
                        prop_assert!(opened, "{:?}: a question is never refused", event);
                        match kind {
                            ObjectKind::Find(_) => OfferKind::Search,
                            ObjectKind::PandoraBox => OfferKind::OpenBox,
                            _ => OfferKind::SearchPyramid,
                        }
                    }
                    // E08 T86b1: a mine neutral or another's asks while its guards stand, never
                    // refused (ADV-MIN-002).
                    ObjectKind::Mine { .. } | ObjectKind::AbandonedMine { .. } => {
                        prop_assert!(opened, "{:?}: a mine's question is never refused", event);
                        let map = before.adventure().map();
                        let (part, adventure) = (rules.adventure(), before.adventure());
                        let asks = map.objects().iter().enumerate().any(|(i, o)| {
                            (o.object_type, o.anchor) == (Some(object_type), anchor)
                                && adventure.owner(i) != Some(actor)
                                && !adventure.mine_guards(part, i).is_empty()
                        });
                        prop_assert!(asks, "{:?} without guards", event);
                        OfferKind::Fight
                    }
                    // E08 T86b1: a Shipyard's boat while its boat tile is free (ADV-SHY-002),
                    // refused when the treasury cannot pay the price.
                    ObjectKind::Shipyard { price, .. } => {
                        let map = before.adventure().map();
                        let free = map.objects().iter().any(|o| {
                            (o.object_type, o.anchor) == (Some(object_type), anchor)
                                && o.resolved.boat_tile().is_some_and(|tile| {
                                    !before.adventure().is_empty_boat(tile)
                                        && after.adventure().heroes().iter().all(|h| h.pos != tile)
                                })
                        });
                        prop_assert!(free, "{:?} without a free boat tile", event);
                        OfferKind::Boat {
                            price: price.clone(),
                        }
                    }
                    // E08 T95a1: a dwelling's hire question, of its kind's creatures, never
                    // refused (no price): its visitor's own at once, unflagged, else flagged for
                    // the visitor first, told as its flag (ADV-DWL-004, ADV-OWN-001). E08 T95a2
                    // (increment 10's design note §7 step 2, §12): one not its own whose guards
                    // stand asks the guards' question instead, never refused, its owner kept and
                    // nothing flagged: the creature of their first occupied slot and the word of
                    // their total count; once the visitor's hero beat them, in this command's
                    // battle after the winner's levels (GAM-DEC-007), it is flagged, then asks
                    // the hire question.
                    ObjectKind::Dwelling { creatures, .. } => {
                        prop_assert!(
                            opened,
                            "{:?}: a dwelling's question is never refused",
                            event
                        );
                        let index = object_index(before, object_type, anchor).unwrap();
                        let (b, a) = (before.adventure(), after.adventure());
                        let (was, guards) = (b.owner(index), b.dwelling_guards(index));
                        // E08 T103d (decision 279): a battle this command won against a monster
                        // guarding the dwelling's entrance came before its visit and leaves its
                        // guards standing: only a win that beat them counts.
                        let won = a.dwelling_guards(index).is_empty()
                            && events.iter().any(|e| {
                                matches!(
                                    e,
                                    GameEvent::BattleEnded { heroes, result, .. }
                                        if heroes[BattleSide::Attacker.index()] == Some(hero)
                                            && result.winner() == Some(BattleSide::Attacker)
                                )
                            });
                        let flagged = events.iter().any(|e| {
                            matches!(
                                e,
                                GameEvent::Adventure(AdventureEvent {
                                    kind: AdventureEventKind::ObjectFlagged {
                                        object_type: t,
                                        anchor: at,
                                        owner,
                                    },
                                    ..
                                }) if (*t, *at, *owner) == (object_type, anchor, actor)
                            )
                        });
                        if was != Some(actor) && !guards.is_empty() && !won {
                            prop_assert!(!flagged, "{:?} flagged with guards standing", event);
                            prop_assert_eq!(a.owner(index), was);
                            prop_assert_eq!(a.dwelling_guards(index), guards.clone());
                            let total = guards
                                .iter()
                                .fold(0, |sum: u32, s| sum.saturating_add(s.count));
                            let words = rules.adventure().params().monsters();
                            OfferKind::Guarded {
                                creature: guards[0].creature,
                                count_word: words.map_or(0, |m| m.count_word(total)),
                            }
                        } else {
                            prop_assert_eq!(flagged, was != Some(actor), "{:?}", event);
                            prop_assert_eq!(a.owner(index), Some(actor));
                            prop_assert!(
                                was == Some(actor) || a.dwelling_guards(index).is_empty(),
                                "{:?} flagged with guards standing",
                                event
                            );
                            OfferKind::Hire {
                                creatures: creatures.clone(),
                            }
                        }
                    }
                    // E08 T125b2a: a creature bank's question (ADV-BNK-003; increment 13's
                    // design note §6), never refused (no price): an attack kind's while it is not
                    // looted, its visitor's team marked by the visit (told before it), a search
                    // kind's looted or not, its mark left to the yes.
                    ObjectKind::Bank(bank) => {
                        prop_assert!(opened, "{:?}: a bank's question is never refused", event);
                        let index = object_index(before, object_type, anchor).unwrap();
                        let (b, a) = (before.adventure(), after.adventure());
                        match bank.question {
                            BankQuestion::Attack => {
                                prop_assert!(!b.is_emptied(index), "{:?} looted", event);
                                prop_assert!(a.knows(actor, index), "{:?} unmarked", event);
                                OfferKind::Fight
                            }
                            BankQuestion::Search => {
                                prop_assert_eq!(a.knows(actor, index), b.knows(actor, index));
                                OfferKind::Search
                            }
                        }
                    }
                    // E08 T95a1: a Refugee Camp's, naming its week's creature while it has some
                    // left (ADV-RFG-001); never refused, never flagged.
                    ObjectKind::RefugeeCamp { .. } => {
                        prop_assert!(opened, "{:?}: a hire question is never refused", event);
                        let index = object_index(before, object_type, anchor).unwrap();
                        let camp = before.adventure().camp(index);
                        prop_assert!(camp.is_some_and(|(_, count)| count > 0), "{:?}", event);
                        prop_assert_eq!(after.adventure().owner(index), None);
                        OfferKind::Hire {
                            creatures: vec![camp.unwrap().0],
                        }
                    }
                    // E08 T135b2: a War Machine Factory's hire question, at every visit, never
                    // refused (no price), its machines in order (ADV-WMF-001).
                    ObjectKind::WarMachineFactory(factory) => {
                        prop_assert!(opened, "{:?}: a hire question is never refused", event);
                        OfferKind::Hire {
                            creatures: factory.machines.iter().map(|m| m.0).collect(),
                        }
                    }
                    _ => return Err(fail(format!("{event:?} offers no offer"))),
                };
                let offer = Offer {
                    hero,
                    object_type,
                    anchor,
                    kind,
                };
                prop_assert_eq!(affords(after, offer.price()), opened, "{:?}", event);
                if opened {
                    decision = Some(offer);
                }
            }
            GameEvent::OfferAnswered {
                player,
                object_type,
                anchor,
                accepted,
            } => {
                prop_assert_eq!(player, actor);
                let open = decision.take().unwrap();
                prop_assert_eq!((open.object_type, open.anchor), (object_type, anchor));
                match (accepted, open.kind) {
                    (true, OfferKind::Reveal { .. }) => {
                        bought.push(object_type);
                        bought.sort();
                    }
                    (true, OfferKind::Pass) => passed = Some((object_type, anchor)),
                    // E08 T20b3b1: the group joins and leaves the map, a declined flight lets the
                    // monster leave; an accepted pursuit is its battle.
                    // E08 T52: or, without room, the group held in the army dialog.
                    (true, OfferKind::Join | OfferKind::JoinForGold { .. }) => {
                        let joined = events.iter().any(|e| {
                            matches!(
                                e,
                                GameEvent::Adventure(AdventureEvent {
                                    kind: AdventureEventKind::CreaturesJoined { .. },
                                    ..
                                }) | GameEvent::ArmyDialogOpened { .. }
                            )
                        });
                        prop_assert!(joined, "{:?} without the creatures joining", event);
                        passed = Some((object_type, anchor));
                    }
                    (false, OfferKind::Pursue) => passed = Some((object_type, anchor)),
                    // E08 T125b2a: an accepted question of a creature bank ([`check_bank_answer`]).
                    (true, OfferKind::Fight | OfferKind::Search)
                        if object_index(before, object_type, anchor)
                            .is_some_and(|i| bank_kind(before, rules, i).is_some()) =>
                    {
                        let index = object_index(before, object_type, anchor).unwrap();
                        let visit = (open.hero, index);
                        check_bank_answer(rules, (before, after), actor, visit, events)?;
                    }
                    // E08 T21a: an accepted question of a guarded pile is its battle (its guards
                    // stand: nobody but the visitor's owner acts while it is open).
                    (true, OfferKind::Pursue | OfferKind::Fight) => {
                        let fought = events
                            .iter()
                            .any(|e| matches!(e, GameEvent::BattleStarted { .. }));
                        prop_assert!(fought, "{:?} without its battle", event);
                    }
                    // E08 T95a2: an accepted guards' question of a dwelling is their battle
                    // (ADV-DWL-004, GAM-BAT-001 amended; increment 10's design note §7 step 2,
                    // §12), on the tile its visitor stands on, without a defending hero; while it
                    // is open, unowned whoever owns the dwelling (the system plays it), its
                    // defenders the guards as they stood, unsplit, each by slot.
                    (true, OfferKind::Guarded { .. }) => {
                        let tile = before.adventure().hero(open.hero).unwrap().pos;
                        let fought = events.iter().any(|e| {
                            matches!(
                                e,
                                GameEvent::BattleStarted { heroes, tile: at, .. }
                                    if *heroes == [Some(open.hero), None] && *at == tile
                            )
                        });
                        prop_assert!(fought, "{:?} without its battle", event);
                        if let Some(battle) = after.battle(actor) {
                            prop_assert_eq!(battle.owners(), [Some(actor), None]);
                            prop_assert_eq!(battle.tile(), tile);
                            let mut defending: Vec<_> = battle
                                .state()
                                .stacks()
                                .iter()
                                .filter(|s| s.side == BattleSide::Defender)
                                .map(|s| (s.slot, s.creature, s.count))
                                .collect();
                            defending.sort_by_key(|&(slot, ..)| slot);
                            let index = object_index(before, object_type, anchor).unwrap();
                            let guards: Vec<_> = before
                                .adventure()
                                .dwelling_guards(index)
                                .iter()
                                .map(|s| (s.slot, s.creature, s.count))
                                .collect();
                            prop_assert_eq!(defending, guards);
                        }
                    }
                    // E08 T62a, T62b1: a gift's price, a find's, a box's and the Pyramid's
                    // questions (their gains: `check_rewards`, E08 T64b).
                    (
                        true,
                        OfferKind::Gift { .. }
                        | OfferKind::Search
                        | OfferKind::OpenBox
                        | OfferKind::SearchPyramid,
                    ) => {}
                    // E12 T15a: an accepted quest's question is its completion (ADV-QST-004; the
                    // plans place no Seer's Hut before E12 T19).
                    (true, OfferKind::Quest { .. }) => {
                        let completed = events.iter().any(|e| {
                            matches!(
                                e,
                                GameEvent::Adventure(AdventureEvent {
                                    kind: AdventureEventKind::QuestCompleted { .. },
                                    ..
                                })
                            )
                        });
                        prop_assert!(completed, "{:?} without its completion", event);
                    }
                    // E08 T84b2: an accepted boat offer builds its boat (the offer stood: its
                    // tile was free; the plans place Shipyards from T86).
                    (true, OfferKind::Boat { .. }) => {
                        let built = events.iter().any(|e| {
                            matches!(
                                e,
                                GameEvent::Adventure(AdventureEvent {
                                    kind: AdventureEventKind::BoatBuilt { .. },
                                    ..
                                })
                            )
                        });
                        prop_assert!(built, "{:?} without its boat", event);
                    }
                    // E08 T95a1: an accepted hire question gives exactly its free creatures
                    // ([`free_creatures`]); (E08 T95b) after them the hire dialog opens, told to
                    // the actor as `HireOpened` with the visitor's army and the source, where
                    // [`hire_opens`] says, nowhere else (ADV-HIR-002, GAM-DEC-008).
                    (true, OfferKind::Hire { creatures }) => {
                        let told: Vec<AdventureEventKind> = events
                            .iter()
                            .filter_map(|e| match *e {
                                GameEvent::Adventure(AdventureEvent { kind, seen_by })
                                    if matches!(
                                        kind,
                                        AdventureEventKind::CreaturesJoined { .. }
                                            | AdventureEventKind::JoinRefused { .. }
                                            | AdventureEventKind::NoneToRecruit { .. }
                                    ) =>
                                {
                                    Some((kind, seen_by))
                                }
                                _ => None,
                            })
                            .map(|(kind, seen_by)| {
                                prop_assert_eq!(seen_by, Viewers::NONE.with(actor));
                                Ok(kind)
                            })
                            .collect::<Result<_, TestCaseError>>()?;
                        let offer = (open.hero, object_type, anchor);
                        let expected = free_creatures(rules, before, actor, offer, &creatures);
                        prop_assert_eq!(told, expected);
                        let opened: Vec<GameEvent> = events
                            .iter()
                            .filter(|e| matches!(e, GameEvent::HireOpened { .. }))
                            .copied()
                            .collect();
                        let source = (object_type, anchor);
                        let opens = hire_opens(rules, before, actor, source, &creatures);
                        let expected = GameEvent::HireOpened {
                            player: actor,
                            target: HireTarget::Hero(open.hero),
                            source: HireSeen::Object {
                                object_type,
                                anchor,
                            },
                        };
                        prop_assert_eq!(
                            opened,
                            opens.then_some(expected).into_iter().collect::<Vec<_>>()
                        );
                        let at = events.iter().position(|e| *e == expected);
                        let late = at.is_some_and(|at| {
                            events[at..].iter().any(|e| {
                                matches!(
                                    e,
                                    GameEvent::Adventure(AdventureEvent {
                                        kind: AdventureEventKind::CreaturesJoined { .. }
                                            | AdventureEventKind::JoinRefused { .. }
                                            | AdventureEventKind::NoneToRecruit { .. },
                                        ..
                                    })
                                )
                            })
                        });
                        prop_assert!(!late, "a free creature after the dialog: {:?}", events);
                    }
                    (false, _) => {}
                }
            }
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::KeyGained { key },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, Viewers::NONE.with(actor));
                prop_assert!(keys >> key & 1 == 0, "{:?} held", event);
                keys |= 1 << key;
            }
            // E08 T95a1: a visit found empty is a weekly object's (ADV-WEK-001 to -003) or a
            // Refugee Camp's without creatures (ADV-RFG-001), told to its visitor's owner alone;
            // (E08 T125b2a) or a looted creature bank's (ADV-BNK-003).
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::ObjectEmpty {
                        object_type,
                        anchor,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, Viewers::NONE.with(actor));
                let index = object_index(before, object_type, anchor).unwrap();
                let adventure = before.adventure();
                let weekly = adventure.map().weeklies().contains(&index);
                let deserted = adventure.camp(index).is_some_and(|(_, count)| count == 0);
                let looted =
                    adventure.is_emptied(index) && bank_kind(before, rules, index).is_some();
                prop_assert!(weekly || deserted || looted, "{:?}", event);
            }
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::ObjectRemoved {
                        object_type,
                        anchor,
                    },
                ..
            }) if passed.is_some() => {
                prop_assert_eq!(passed.take(), Some((object_type, anchor)));
            }
            _ => {}
        }
    }
    prop_assert_eq!(passed, None);
    // E08 T52: a meeting of two of the actor's heroes opens as told (a step toward another of its
    // heroes, GAM-MET-001), an army dialog as told (an accepted join without room), each when
    // neither is open, and each closes as told (its `Decline`; GAM-DEC-003, GAM-DEC-004).
    // E08 T64b (T63a): a choice and a University open as told, each when nothing of these is
    // open, and close as told (GAM-DEC-005, GAM-DEC-006); (E08 T95b) a hire dialog too, which a
    // purchase of a single creature's closes (GAM-DEC-008; its purchases: [`check_hire`]).
    let dialog = |state: &GameState| state.army_dialog(actor).map(|(hero, _)| hero);
    let choosing = |state: &GameState| {
        let hero = state.choice(actor).map(|c| c.hero);
        let hero = hero.or_else(|| state.university(actor).map(|u| u.hero));
        // E08 T95b: or a hire dialog, by its army's hero (since E09 T27 or its town's garrison).
        hero.map(HireTarget::Hero)
            .or_else(|| Some(hire_view(state, rules, actor)?.target))
    };
    // E08 T116b1: an exchange with a map garrison (GAM-DEC-009), by its hero and garrison.
    let garrison = |state: &GameState| state.exchange(actor).map(|e| (e.hero, e.garrison));
    // E09 T40b: a map Tavern's decision (GAM-DEC-010), by its visitor and the Tavern's anchor,
    // opened as told when nothing of these is open and closed as told (a hire or `Close`).
    let tavern = |state: &GameState| state.tavern(actor).map(|v| (v.hero, v.anchor));
    // E08 T135b2: a market's, an Altar's or a Hill Fort's (GAM-DEC-011 to -013), by its visitor,
    // type and anchor, opened as told when nothing of these is open and closed as told (`Leave`,
    // or an Altar's sacrifice before its level-up, GAM-DEC-007).
    let trade = |state: &GameState| trades::trade_open(state, actor);
    let mut exchange = (
        before.meeting(actor),
        dialog(before),
        choosing(before),
        garrison(before),
        tavern(before),
        trade(before),
    );
    let mut guards = false;
    for event in events {
        match *event {
            GameEvent::MeetingOpened { player, heroes } => {
                prop_assert_eq!(
                    (player, exchange),
                    (actor, (None, None, None, None, None, None))
                );
                for hero in heroes {
                    let owner = after.adventure().hero(hero).map(|h| h.owner);
                    prop_assert_eq!(owner, Some(actor));
                }
                exchange.0 = Some(heroes);
            }
            // E08 T86b1: an own mine's Leave Guards dialog (ADV-MIN-002, GAM-DEC-004 amended)
            // opens as an army dialog, then tells each guard stack as its group's.
            GameEvent::LeaveGuardsOpened {
                player,
                hero,
                object_type,
                anchor,
            } => {
                prop_assert_eq!(
                    (player, exchange),
                    (actor, (None, None, None, None, None, None))
                );
                let map = after.adventure().map();
                let own = map.objects().iter().enumerate().any(|(i, o)| {
                    (o.object_type, o.anchor) == (Some(object_type), anchor)
                        && after.adventure().owner(i) == Some(actor)
                });
                prop_assert!(own, "{:?} of a mine not the actor's", event);
                exchange.1 = Some(hero);
                guards = true;
            }
            GameEvent::ArmyDialogOpened { player, hero, .. } if guards => {
                prop_assert_eq!(
                    (player, exchange),
                    (actor, (None, Some(hero), None, None, None, None))
                );
            }
            GameEvent::ArmyDialogOpened { player, hero, .. } => {
                prop_assert_eq!(
                    (player, exchange),
                    (actor, (None, None, None, None, None, None))
                );
                exchange.1 = Some(hero);
            }
            GameEvent::ChoiceOpened { player, hero, .. }
            | GameEvent::UniversityOpened { player, hero, .. }
            | GameEvent::HireOpened {
                player,
                target: HireTarget::Hero(hero),
                ..
            } => {
                prop_assert_eq!(
                    (player, exchange),
                    (actor, (None, None, None, None, None, None))
                );
                // E09 T60b: a town's University opens for its garrison hero too, off the map.
                let owner = hero_anywhere(after, hero).map(|h| h.owner);
                prop_assert_eq!(owner, Some(actor));
                exchange.2 = Some(HireTarget::Hero(hero));
            }
            // E09 T27: a town's hire dialog opens for its owner (TWN-REC-001).
            GameEvent::HireOpened {
                player,
                target: target @ HireTarget::Garrison(town),
                ..
            } => {
                prop_assert_eq!(
                    (player, exchange),
                    (actor, (None, None, None, None, None, None))
                );
                let adventure = after.adventure();
                let index = adventure.map().town_object(town);
                prop_assert_eq!(index.and_then(|i| adventure.owner(i)), Some(actor));
                exchange.2 = Some(target);
            }
            // E08 T116b1: a garrison's exchange opens for its visitor's owner, the garrison its
            // (ADV-GAR-003): by type and anchor (E12 T44), an object the map holds, the actor's
            // after the command (its team's, or just flagged), its removable flag the map's.
            GameEvent::ExchangeOpened {
                player,
                hero,
                object_type,
                anchor,
                removable,
            } => {
                prop_assert_eq!(after.adventure().hero(hero).map(|h| h.owner), Some(player));
                let index = object_index(after, object_type, anchor).unwrap();
                let garrison = u32::try_from(index).unwrap();
                prop_assert_eq!(after.adventure().owner(index), Some(player));
                let map = after.adventure().garrison_removable(index);
                prop_assert_eq!(map, Some(removable));
                // A battle's last command may be its defender's: an owned garrison's is played by
                // its owner, whose stack's death on a retaliation ends it (as a held jump's,
                // `check_jumps`); the exchange is then the winner's owner's, open after it.
                if player != actor {
                    prop_assert!(!ended(events).is_empty(), "{:?} of another player", event);
                    let open = after.exchange(player).map(|e| (e.hero, e.garrison));
                    prop_assert_eq!(open, Some((hero, garrison)));
                    continue;
                }
                prop_assert_eq!(exchange, (None, None, None, None, None, None));
                exchange.3 = Some((hero, garrison));
            }
            GameEvent::TavernOpened {
                player,
                hero,
                object_type,
                anchor,
            } => {
                prop_assert_eq!(
                    (player, exchange),
                    (actor, (None, None, None, None, None, None))
                );
                prop_assert_eq!(after.adventure().hero(hero).map(|h| h.owner), Some(actor));
                let kind = &rules.adventure().object_type(object_type).unwrap().kind;
                prop_assert!(matches!(kind, ObjectKind::Tavern), "{:?}", event);
                exchange.4 = Some((hero, anchor));
            }
            // E09 T58a2: a town's market window opens for its owner (TWN-MKT-002), its hero (none
            // possible) the owner's visitor of the town, or its garrison hero.
            GameEvent::MarketOpened {
                player,
                hero,
                place: MarketSeen::Town(town),
            } => {
                let none = (None, None, None, None, None, None);
                prop_assert_eq!((player, exchange), (actor, none));
                let adventure = after.adventure();
                let index = adventure.map().town_object(town);
                prop_assert_eq!(index.and_then(|i| adventure.owner(i)), Some(actor));
                let heroes = [
                    adventure.town_visitor(town),
                    adventure.town_hero(town).map(|on| on.id),
                ];
                prop_assert!(
                    hero.is_none_or(|h| heroes.contains(&Some(h))),
                    "{:?}",
                    event
                );
                let owner = |h: HeroId| {
                    let on = adventure
                        .hero(h)
                        .or_else(|| adventure.garrisoned(h).map(|(_, on)| on));
                    on.map(|on| on.owner)
                };
                prop_assert!(hero.is_none_or(|h| owner(h) == Some(actor)), "{:?}", event);
                exchange.5 = Some((hero, trades::TradeAt::Town(town)));
            }
            // A map market's.
            GameEvent::MarketOpened {
                player,
                hero: Some(hero),
                place:
                    MarketSeen::Object {
                        object_type,
                        anchor,
                    },
            }
            | GameEvent::AltarOpened {
                player,
                hero,
                object_type,
                anchor,
            }
            | GameEvent::HillFortOpened {
                player,
                hero,
                object_type,
                anchor,
            } => {
                let none = (None, None, None, None, None, None);
                prop_assert_eq!((player, exchange), (actor, none));
                prop_assert_eq!(after.adventure().hero(hero).map(|h| h.owner), Some(actor));
                let kind = trades::trade_kind(rules, object_type);
                let told = match event {
                    GameEvent::MarketOpened { .. } => trades::TradeKind::Market,
                    GameEvent::AltarOpened { .. } => trades::TradeKind::Altar,
                    _ => trades::TradeKind::HillFort,
                };
                prop_assert_eq!(kind, Some(told), "{:?}", event);
                // Entered: the visitor on the object's entrance (ADV-OBJ-003).
                let pos = after.adventure().hero(hero).unwrap().pos;
                let at = visited_at(after, pos).and_then(|i| after.adventure().object(i));
                let at = at.map(|o| (o.object_type, o.anchor));
                prop_assert_eq!(at, Some((Some(object_type), anchor)), "{:?}", event);
                exchange.5 = Some((Some(hero), trades::TradeAt::Object(object_type, anchor)));
            }
            GameEvent::DecisionClosed { player } => {
                prop_assert_eq!(player, actor);
                prop_assert!(
                    exchange != (None, None, None, None, None, None),
                    "{:?} with nothing open",
                    event
                );
                exchange = (None, None, None, None, None, None);
                guards = false;
            }
            _ => {}
        }
    }
    let open = (
        after.meeting(actor),
        dialog(after),
        choosing(after),
        garrison(after),
        tavern(after),
        trade(after),
    );
    prop_assert_eq!(open, exchange);
    prop_assert_eq!(after.decision(actor), decision.as_ref());
    prop_assert!(after.adventure().bought(actor).eq(bought));
    prop_assert_eq!(after.adventure().keys(actor), keys);
    Ok(())
}

/// Whether an accepted hire question of `actor` naming `creatures` at the object of `object_type`
/// on `anchor` opens the hire dialog on `before`, the state it is accepted on (ADV-HIR-002; E08
/// T95b, increment 10's design note §13): at a dwelling `actor` owns, when one of its creatures'
/// levels is above the part's `free_level`; at a Refugee Camp, always.
fn hire_opens(
    rules: &GameRuleset,
    before: &GameState,
    actor: PlayerId,
    (object_type, anchor): (ObjectTypeId, TilePos),
    creatures: &[CreatureTypeId],
) -> bool {
    let part = rules.adventure();
    let free = part.params().dwellings().map_or(0, |p| p.free_level);
    let index = object_index(before, object_type, anchor).unwrap();
    match part.object_type(object_type).map(|t| &t.kind) {
        Some(ObjectKind::Dwelling { .. }) => {
            before.adventure().owner(index) == Some(actor)
                && creatures
                    .iter()
                    .any(|&c| rules.core().creature(c).unwrap().level > free)
        }
        // E08 T135b2: a War Machine Factory's (ADV-WMF-001).
        Some(ObjectKind::RefugeeCamp { .. } | ObjectKind::WarMachineFactory(_)) => true,
        _ => false,
    }
}

/// The price of the gift `gift` of the object of `object_type` on `anchor` in `state` (E08
/// T64b; ADV-TCH-003): its one price, or the one the build drew among several (the Tree of
/// Knowledge's, [`Resolved::Price`]); empty for a free one.
fn gift_price(
    state: &GameState,
    gift: &Gift,
    (object_type, anchor): (ObjectTypeId, TilePos),
) -> Vec<(ResourceId, u32)> {
    let object = state
        .adventure()
        .map()
        .objects()
        .iter()
        .find(|o| (o.object_type, o.anchor) == (Some(object_type), anchor));
    let drawn = match object.map(|o| &o.resolved) {
        Some(Resolved::Price(drawn)) => usize::from(*drawn),
        _ => 0,
    };
    gift.prices.get(drawn).cloned().unwrap_or_default()
}

/// `army`, the army of `hero` before a command, with each slot its `StackChanged`s in `events`
/// tell (E09 T9b1): a town's garrison merged into its visitor's army before a siege
/// (TWN-SIE-002), told to the visitor's owner.
fn told_army(
    army: &[h3_contracts::ArmyStack],
    hero: HeroId,
    events: &[GameEvent],
) -> Vec<h3_contracts::ArmyStack> {
    let mut army = army.to_vec();
    for event in events {
        if let GameEvent::StackChanged {
            at:
                ArmySlot {
                    army: ArmyRef::Hero(h),
                    slot,
                },
            stack,
            ..
        } = event
            && *h == hero
        {
            army.retain(|s| s.slot != *slot);
            army.extend(stack);
            army.sort_by_key(|s| s.slot);
        }
    }
    army
}

/// Ownership isolation (since E09 T38a2 a hero the actor hires joins the map): a command of
/// `actor` moves no other player's hero, changes no other
/// player's army (but for a siege's merge into a town's visitor's army, E09 T9b1,
/// [`told_army`]), explored tiles (but for a new day's reveal in strict-fixed, which only adds,
/// E08 T40, and a town's capture after a siege its owner's garrison lost, E09 T9b1), treasury
/// (but for a new day's income and the timed events at its turn's start, E08 T85b), purchases,
/// open decision (E08 T14b) or keys (T15a),
/// and changes another player's heroes' points only when that player's turn starts
/// (ADV-MOV-002); but a battle (E08 T19a) the actor owns with another player: its commands play
/// the battle both own, and the one that ends it changes the other's hero (its army, or its
/// removal; since E09 T29b a garrison hero's that defended) and, by a surrender, its treasury
/// ([`check_battle_end`]); since E09 T38b2 the actor's dismissal takes its hero off the map.
/// Whether the command gave `b`, another player's hero (`a` after it), the town's Stables (E09
/// T67a, TWN-STB-001: the actor's town's visit gives its visitor and its garrison hero, an ally's
/// or another team's, the Stables' points): its week mark told held and its points left and its
/// day's maximum raised by the same amount.
fn stabled(
    events: &[GameEvent],
    (b, a): (&h3_adventure::HeroOnMap, &h3_adventure::HeroOnMap),
) -> bool {
    let marked = events.iter().any(|e| {
        matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::TimedMarkChanged { hero, held: true, .. },
            ..
        }) if *hero == b.id)
    });
    let raised = a.movement.checked_sub(b.movement);
    marked
        && raised.is_some_and(|by| by > 0)
        && raised == a.max_movement.checked_sub(b.max_movement)
}

fn check_isolation(
    before: &GameState,
    after: &GameState,
    actor: PlayerId,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    // E10 T4: a command whose check defeated a player or ended the game is the end's tests' (the
    // defeated player's heroes leave the map, its ownables neutral, [`end_told`]).
    if end_told(events) {
        return Ok(());
    }
    let fought: Vec<HeroId> = ended(events)
        .iter()
        .flat_map(|(heroes, _)| heroes.iter().flatten().copied())
        .collect();
    let (b, a) = (before.adventure().heroes(), after.adventure().heroes());
    for b in b {
        let a = a.iter().find(|a| a.id == b.id);
        if fought.contains(&b.id) {
            continue;
        }
        // E09 T28a: the actor's visitor into its town's garrison (TWN-ROW-002, -004).
        if a.is_none() && b.owner == actor && after.adventure().garrisoned(b.id).is_some() {
            continue;
        }
        // E09 T38b2: the actor's dismissed hero, told as its removal (GAM-MAN-003).
        let removed = |e: &GameEvent| {
            matches!(e, GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroRemoved { hero, .. }, ..
            }) if *hero == b.id)
        };
        if a.is_none() && b.owner == actor && events.iter().any(removed) {
            continue;
        }
        let a = a.ok_or_else(|| fail(format!("{:?} left the map", b.id)))?;
        prop_assert_eq!((b.id, b.owner), (a.id, a.owner));
        if b.owner == actor {
            continue;
        }
        // E09 T9b1: a siege against a town's visitor merges the garrison into its army first
        // (TWN-SIE-002), as the `StackChanged`s of its slots tell its owner.
        let besieged = events.iter().any(
            |e| matches!(e, GameEvent::BattleStarted { heroes: [_, Some(h)], .. } if *h == b.id),
        );
        let army = if besieged {
            told_army(&b.army, b.id, events)
        } else {
            b.army.clone()
        };
        prop_assert_eq!((b.pos, &army), (a.pos, &a.army));
        let started = events.contains(&GameEvent::TurnStarted { player: b.owner });
        prop_assert!(started || b.movement == a.movement || stabled(events, (b, a)));
    }
    // E09 T28a: or the actor's garrison hero out onto its town's entrance (TWN-ROW-003, -004);
    // E09 T38a2: or the actor's hero hired onto it (TWN-TAV-003), told by its `HeroHired`.
    let hired = |id: HeroId| {
        events.iter().any(
            |e| matches!(*e, GameEvent::HeroHired { player, hero, .. } if player == actor && hero == id),
        )
    };
    let out = |a: &h3_adventure::HeroOnMap| {
        a.owner == actor && (before.adventure().garrisoned(a.id).is_some() || hired(a.id))
    };
    prop_assert!(a.iter().all(|a| b.iter().any(|b| b.id == a.id) || out(a)));
    // E09 T28b1: another player's garrison hero keeps its record, but at its owner's turn start
    // its points, then full (TWN-ROW-005); a captured town's leaves the game (`TWN-QUIRK-11`),
    // and since E09 T28b2 one its siege beat.
    for (town, b) in before.adventure().town_heroes() {
        // E09 T29b: but one the command's ended battle fought (its siege's defence, won: its army
        // and record as [`check_battle_end`] checks them).
        if fought.contains(&b.id) {
            continue;
        }
        let Some(a) = after
            .adventure()
            .town_hero(*town)
            .filter(|_| b.owner != actor)
        else {
            continue;
        };
        let mut kept = a.clone();
        if events.contains(&GameEvent::TurnStarted { player: b.owner }) {
            prop_assert_eq!(a.movement, a.max_movement, "{:?}", a);
            (kept.movement, kept.max_movement) = (b.movement, b.max_movement);
        }
        if stabled(events, (b, a)) {
            (kept.movement, kept.max_movement) = (b.movement, b.max_movement);
        }
        prop_assert_eq!(&kept, b);
    }
    // The other owner of the actor's battle, before or after the command.
    let partner = |state: &GameState| {
        state
            .battle(actor)
            .map(|battle| battle.owners().into_iter().flatten().collect::<Vec<_>>())
            .unwrap_or_default()
    };
    let (mut partners, after_partners) = (partner(before), partner(after));
    partners.extend(after_partners);
    let surrendered = ended(events)
        .iter()
        .any(|(_, result)| matches!(result, BattleResult::Surrender(_)));
    // A new day's start (E08 T40): in strict-fixed (`ADV-QUIRK-18` off) every hero reveals around
    // it to its owner, so another player's explored tiles may grow then, never shrink.
    let new_day = events
        .iter()
        .any(|e| matches!(e, GameEvent::DayStarted { .. }));
    // E09 T9b1: a town captured after a siege the command ended reveals around it to its new
    // owner (TWN-CAP-003), also when the town's owner, playing its garrison's side, ended the
    // battle by its own command.
    // E08 T106b1: so does a jump held after a battle at its exit, which the battle's last command
    // gives the winner, another player's or the system's (GAM-DEC-007 amended, ADV-TEL-007).
    let captors: Vec<PlayerId> = events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::TownCaptured { owner, .. },
                ..
            }) => Some(*owner),
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroTeleported { hero, .. },
                ..
            }) => after.adventure().hero(*hero).map(|h| h.owner),
            _ => None,
        })
        .collect();
    // So does a visit held after a battle, which the battle's last command makes, another
    // player's or the system's (GAM-DEC-007; `view.rs`' seed of the town lane's E09 T56): its
    // reveal (an observatory's, ADV-VIS-002; a flag's, ADV-OWN-001), told to the visitor's owner
    // alone.
    let revealed = |player: PlayerId| {
        events.iter().any(|e| {
            matches!(e, GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::TilesRevealed { .. },
                seen_by,
            }) if seen_by.contains(player))
        })
    };
    // The tiles explored in `was` and not in `is`: none but by a Cover's hide (E09 T69b,
    // TWN-COV-001), whose `TilesHidden` tells the player's team how many; since E12 T27 (the
    // Cover of Darkness typed, ADV-INF-003) also the object's visit inside a move, or held after
    // a battle, which hides tiles from every team but the visitor's.
    let lost = |was: &h3_adventure::BitGrid, is: &h3_adventure::BitGrid| {
        (0..was.levels())
            .flat_map(|z| {
                (0..was.height()).flat_map(move |y| (0..was.width()).map(move |x| (x, y, z)))
            })
            .filter(|&(x, y, z)| {
                let pos = TilePos::new(x, y, z);
                was.get(pos) && !is.get(pos)
            })
            .count()
    };
    let hidden = |player: PlayerId| -> usize {
        (events.iter())
            .filter_map(|e| match e {
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::TilesHidden { count },
                    seen_by,
                }) if seen_by.contains(player) => usize::try_from(*count).ok(),
                _ => None,
            })
            .sum()
    };
    for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
        if player != actor {
            let (was, is) = (
                before.adventure().explored(player),
                after.adventure().explored(player),
            );
            match (was, is) {
                (Some(was), Some(is))
                    if new_day
                        || captors.contains(&player)
                        || revealed(player)
                        || hidden(player) > 0 =>
                {
                    prop_assert_eq!(lost(was, is), hidden(player));
                }
                _ => prop_assert!(was == is),
            }
            if !partners.contains(&player) {
                prop_assert_eq!(before.battle(player), after.battle(player));
            }
            // E08 T85b: a new day pays every player its income ([`check_income`]), and a turn's
            // start fires its player's timed events ([`check_timed`]).
            let started = events.contains(&GameEvent::TurnStarted { player });
            // E08 T135b2: a market's transfer gives its recipient the amount (ADV-MKT-004;
            // [`check_conservation`] checks it as told).
            let given = before.market(actor).is_some()
                && events.iter().any(
                    |e| matches!(*e, GameEvent::ResourceGained { player: p, .. } if p == player),
                );
            if !(surrendered && partners.contains(&player)) && !new_day && !started && !given {
                prop_assert_eq!(before.treasury(player), after.treasury(player));
            }
            prop_assert!(
                before
                    .adventure()
                    .bought(player)
                    .eq(after.adventure().bought(player))
            );
            prop_assert_eq!(before.decision(player), after.decision(player));
            // E08 T52: nor its meeting or army dialog.
            prop_assert_eq!(before.meeting(player), after.meeting(player));
            prop_assert_eq!(before.army_dialog(player), after.army_dialog(player));
            // E08 T30: a level-up opens for the other owner of the battle the command ended.
            // E09 T67a: or for the owner of the actor's town's visitor or garrison hero (an
            // ally's; another team's on the entrance until T67b) whose visit of the town's
            // buildings gave it the Academy's experience (TWN-ONC-001), told to it.
            let schooled = events.iter().any(|e| {
                matches!(*e, GameEvent::HeroChanged {
                    player: p,
                    change: HeroChange::GainExperience(_),
                    ..
                } if p == player)
            });
            if !partners.contains(&player) && !schooled {
                prop_assert_eq!(before.level_up(player), after.level_up(player));
            }
            prop_assert_eq!(
                before.adventure().keys(player),
                after.adventure().keys(player)
            );
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// Atomicity, legality consistency, ownership isolation and conservation at every step of
    /// random play on imported maps, in both profiles; since E08 T31 the heroes' levels by their
    /// experience in every state ([`check_progression`]), in half the cases with heroes of a
    /// custom experience ([`experience`]: levels at load, and level-ups in play from the first
    /// battle); since E09 T9b1 the towns' owners, garrisons and records ([`check_towns`]); since
    /// E09 T40a the pool in every state ([`check_pool`]) and every dismissal probed before a step
    /// ([`check_dismissals`]); since E09 T50 the guilds in every state ([`check_guilds`]), the
    /// openings and books' purchases no one may give now probed ([`check_guild_refusals`]); since
    /// E24 M6 T9 whether each hero can still move against its reach ([`check_can_move`]), and
    /// across each command the slots, the learned spells and the Vortex's week
    /// ([`check_guild_step`], `given` its count by town).
    #[test]
    fn every_step_keeps_the_commands_invariants(
        plan in service_plan(),
        strict in any::<bool>(),
        seed in any::<u64>(),
        steps in spell_steps(),
        experience in proptest::option::weighted(0.5, vec(experience(), 6)),
    ) {
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let m = experienced(&plan, experience.as_deref());
        let mut state = start_on(&m, rules, seed);
        // E08 T96b1: the random dwellings as the build resolved them.
        check_resolved(rules, &m, &state)?;
        // E08 T106b1: the channels as the plan laid the teleporters out, the build's for the game.
        check_channels(&m, &state)?;
        // E09 T84: the Obelisks numbered (TWN-OBL-001).
        travel::check_numbered(rules, &state)?;
        let channels = state.adventure().map().channels().clone();
        let mut given = vec![0; state.towns().len()];
        for step in &steps {
            check_progression(rules, &state)?;
            check_invariants(rules, &state)?;
            let legal = options(&state, rules);
            let reaches = reaches(&state, rules);
            check_legal(&state, rules, &legal, &reaches)?;
            check_can_move(&state, rules, &reaches)?;
            check_managing(&state, rules)?;
            check_dismissals(&state, rules)?;
            let (actor, command) = resolve(&state, rules, &legal, step);
            let listed = actor == self::actor(&state) && legal.contains(&command);
            let before = state.clone();
            let hash = state.state_hash();
            check_guild_refusals(&state, rules, hash)?;
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            if result.is_err() {
                // Atomicity: a rejected command changes nothing and emits nothing.
                prop_assert_eq!(&state, &before);
                prop_assert_eq!(state.state_hash(), hash);
                prop_assert!(events.is_empty());
                prop_assert!(!listed, "legal {:?} rejected", command);
                continue;
            }
            prop_assert_eq!(actor, self::actor(&before));
            if !listed {
                check_unlisted(rules, (&before, &state), actor, &command, &reaches)?;
            }
            if let Some((hero, path)) = as_move(&command) {
                let start = before.adventure().hero(hero).unwrap().pos;
                let (at, _) = landing(&before, start, path, &events)?;
                // E08 T106b1: a jump from the walk's end ([`check_jumps`]).
                let at = jumped_to(&events, hero).unwrap_or(at);
                // The adventure lane's inbox (the server lane's CI on #922): a battle the move
                // starts may end within the command, its loser leaving the map.
                if let Some(moved) = state.adventure().hero(hero) {
                    prop_assert_eq!(moved.pos, at);
                    // E08 T42 (increment 5's exit criterion 3): a flight or a water walk passes
                    // over water and blocked tiles but ends where a hero may stop, as a walk
                    // does; (E08 T75b) a boat's hero at sea.
                    let afloat = moved.boat.is_some();
                    prop_assert!(
                        stops_on(&before, rules, at) || (afloat && is_water(&before, rules, at)),
                        "{:?} ends on {:?}",
                        hero,
                        at
                    );
                } else {
                    prop_assert!(lost_on_the_way(&events, hero), "{:?}", events);
                }
                check_sea_move(rules, (&before, &state), hero, path, &events)?;
            }
            let player = player_of(&before, actor);
            check_rewards(rules, (&before, &state), &command, &events)?;
            check_decisions(rules, (&before, &state), player, &events)?;
            check_isolation(&before, &state, player, &events)?;
            check_conservation(rules, (&before, &state), &command, &events)?;
            check_mine_guards(rules, (&before, &state))?;
            check_week(rules, (&before, &state), &events)?;
            check_towns(rules, (&before, &state), &command, &events)?;
            // E09 T50: the guilds' slots, the learned spells and the Vortex's week.
            check_guild_step(rules, (&before, &state), &events, &mut given)?;
            // E08 T106b1: the teleporters' jumps and visits, the Whirlpools' losses.
            check_jumps(rules, (&before, &state), (player, &command), &events, &channels)?;
            check_whirlpool_losses(rules, (&before, &state), &command, &events)?;
            // E08 T116b1: the map garrisons' armies, owners and battles.
            check_garrisons(rules, (&before, &state), (player, &command), &events)?;
            // E08 T116b2: the bonus visitables' marks, amounts, movement and losses.
            check_bonuses(rules, (&before, &state), &command, &events)?;
            // E08 T125b2a: the creature banks' draws, guards, loots and rewards.
            check_banks(rules, (&before, &state), (player, &command), &events)?;
            // E08 T135b2: the trades' stocks and the answers' effects, listed or not.
            trades::check_trades(rules, (&before, &state), (player, &command), &events)?;
            // E08 T144b: the door's points and the day spells cleared at a new day; (E09 T84)
            // Town Portal's arrival.
            casts::check_casts_step(rules, (&before, &state), &command, &events)?;
            // E09 T84: the Obelisks' marks and counts, the owners' Grail buildings' bonuses.
            travel::check_obelisks(rules, (&before, &state), &events)?;
            travel::check_owner_bonuses(rules, &state)?;
            // E08 T52: management (GAM-MAN-001), and a move's inverse.
            if let GameCommand::Manage(manage) = &command {
                check_management(rules, (&before, &state), player, manage, &events)?;
                check_inverse(rules, (&before, &state), player, manage)?;
            }
        }
        check_progression(rules, &state)?;
        check_invariants(rules, &state)?;
    }

    /// Clone equivalence: a fork playing other commands leaves its parent as it was (since E09
    /// T9b1 its store of towns too, shared until the fork's first write), and a fork and its
    /// parent evolve identically under the same commands.
    #[test]
    fn forks_evolve_as_their_parent(
        plan in service_plan(),
        seed in any::<u64>(),
        steps in spell_steps().prop_filter("a step", |steps| !steps.is_empty()),
        split in any::<proptest::sample::Index>(),
    ) {
        let rules = &*FAITHFUL;
        let (prefix, rest) = steps.split_at(split.index(steps.len()));
        let (mut state, _, _) = play(&plan, rules, seed, prefix);
        let hash = state.state_hash();
        // E09 T9b1: the store of towns, shared by the fork and copied on its first write.
        let towns = state.towns().clone();
        // E09 T60a (design §117): the merchants' block too (TWN-STK-001, -002: a purchase or a
        // month's draw copies it first).
        let stock = state.adventure().merchants_stock().to_vec();
        let mut wild = state.clone();
        for step in rest.iter().rev() {
            let _ = advance(&mut wild, rules, step, &mut Vec::new());
        }
        prop_assert_eq!(state.state_hash(), hash);
        prop_assert_eq!(state.towns(), &towns);
        prop_assert_eq!(state.adventure().merchants_stock(), &stock[..]);
        prop_assert_eq!(&state, &play(&plan, rules, seed, prefix).0);
        let mut fork = state.clone();
        // E08 T106b1: a fork's channels are a fresh build's (increment 11's design note §14).
        let fresh = start(&plan, rules, seed);
        prop_assert_eq!(fork.adventure().map().channels(), fresh.adventure().map().channels());
        for step in rest {
            let (mut a, mut b) = (Vec::new(), Vec::new());
            let ra = advance(&mut state, rules, step, &mut a);
            let rb = advance(&mut fork, rules, step, &mut b);
            prop_assert_eq!(ra, rb);
            prop_assert_eq!(a, b);
            prop_assert_eq!(&state, &fork);
            prop_assert_eq!(state.state_hash(), fork.state_hash());
        }
        prop_assert_eq!(fork.adventure().map().channels(), fresh.adventure().map().channels());
        // E09 T50 (design note §97; TWN-GLD-002, -004): a fork's guilds are its parent's, the
        // build's slots and Aurora sets (the whole state above compares them too, the hash since
        // the store v4).
        let guilds = |state: &GameState| -> Vec<(h3_towns::GuildSlots, h3_towns::SpellSet)> {
            (0..state.towns().len())
                .map(town_id)
                .map(|t| (*state.towns().get(t).unwrap().guild(), state.towns().town_static(t).unwrap().aurora))
                .collect()
        };
        prop_assert_eq!(guilds(&fork), guilds(&fresh));
        prop_assert_eq!(guilds(&wild), guilds(&fresh));
    }

    /// A fork's week is its parent's (E09 T29b, the town epic's design note §47): from a random
    /// game's state the turns end (a battle played as [`Step::Fight`] plays it, an open decision,
    /// a meeting or an army dialog answered by a legal command) until a step starts a week. A fork made just before that step crosses it first and
    /// leaves its parent as it was (its hash, and its towns' counts and Portals read out before:
    /// the store is shared until the fork's first write); the parent crossing it then gives the
    /// same result, events, state and hash, each town's week among them (its growth, a neutral
    /// garrison's week, the Portal's draw, a month's after it: TWN-GRO-002 to -007), and since E09
    /// T40a the taverns' release and fill (TWN-TAV-002: the slots filled, from the taverns' stream
    /// forked with the state).
    #[test]
    fn a_forks_week_is_its_parents(
        plan in service_plan(),
        strict in any::<bool>(),
        seed in any::<u64>(),
        steps in spell_steps(),
        n in any::<u16>(),
    ) {
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let (mut state, _, _) = play(&plan, rules, seed, &steps);
        let counts = |state: &GameState| -> Vec<([u16; h3_towns::MAX_CREATURE_INDEXES], Option<h3_towns::Summoned>)> {
            (0..state.towns().len())
                .map(|place| state.towns().get(town_id(place)).unwrap())
                .map(|town| (*town.counts(), town.portal()))
                .collect()
        };
        let taverns = |state: &GameState| -> Vec<h3_game::PlayerTavern> {
            (0..state.players())
                .map(|p| *state.player_tavern(PlayerId::new(u8::try_from(p).unwrap())).unwrap())
                .collect()
        };
        for k in 0..512u16 {
            // E10 T4: a game whose every player holds a town ends by the rules ([`start`]): one
            // over before a week has none to fork (GAM-END-007), and the case is not counted.
            prop_assume!(!state.is_over(), "the game ended before a week");
            let step = if options(&state, rules).contains(&GameCommand::EndTurn) {
                Step::EndTurn
            } else if battle_of(&state, actor(&state)).is_some() {
                Step::Fight(n.wrapping_add(k))
            } else {
                Step::Legal(n.wrapping_add(k))
            };
            let (hash, held, slots) = (state.state_hash(), counts(&state), taverns(&state));
            let mut fork = state.clone();
            let mut forked = Vec::new();
            let result = advance(&mut fork, rules, &step, &mut forked);
            if !forked.iter().any(|e| matches!(e, GameEvent::WeekStarted { .. })) {
                state = fork;
                continue;
            }
            prop_assert_eq!(state.state_hash(), hash);
            prop_assert_eq!(counts(&state), held);
            // E09 T40a: the taverns' stream forked with the state (decision 115; design §78):
            // the fork's week filled the slots (the plans' maps allow every hero type), the
            // parent's slots as before, then its own week the fork's.
            let filled = |e: &GameEvent| matches!(e, GameEvent::TavernOffered { .. });
            prop_assert!(forked.iter().any(filled), "the week filled no slot");
            prop_assert_eq!(taverns(&state), slots);
            let mut events = Vec::new();
            prop_assert_eq!(advance(&mut state, rules, &step, &mut events), result);
            prop_assert_eq!(&events, &forked);
            prop_assert_eq!(&state, &fork);
            prop_assert_eq!(state.state_hash(), fork.state_hash());
            prop_assert_eq!(counts(&state), counts(&fork));
            prop_assert_eq!(taverns(&state), taverns(&fork));
            return Ok(());
        }
        prop_assert!(false, "no week started within 512 steps");
    }

    /// Determinism: the same map file, seed and commands give the same states, events and hashes,
    /// also with the rules compiled again.
    #[test]
    fn replays_are_deterministic(
        plan in service_plan(),
        seed in any::<u64>(),
        steps in spell_steps(),
    ) {
        let m = lay_out(&plan);
        prop_assert_eq!(parse(&encode(&m), &Limits::default()), Ok(m));
        let again = play(&plan, &FAITHFUL_AGAIN, seed, &steps);
        prop_assert_eq!(play(&plan, &FAITHFUL, seed, &steps), again);
    }
}

/// What a set of games played: the battles started and how they ended, and the heroes' part of
/// their outcomes (E08 T19b2); (E08 T20b3b1) the monsters' battles, those on a special ground,
/// how they ended for the visitor, the monsters' offers by kind, and the groups that joined; (E08
/// T21a) the guarded piles' questions and battles, and how those ended; (E08 T31) the level-ups
/// opened and the levels gained in play.
#[derive(Debug, Default)]
struct Fought {
    started: usize,
    victories: usize,
    draws: usize,
    retreats: usize,
    surrenders: usize,
    commands: usize,
    captured: usize,
    raised: usize,
    learned: usize,
    casts: usize,
    monster_battles: usize,
    on_ground: usize,
    monsters_beaten: usize,
    visitors_lost: usize,
    system_commands: usize,
    joins_offered: usize,
    gold_offered: usize,
    flights_offered: usize,
    joined: usize,
    questions: usize,
    guard_battles: usize,
    piles_won: usize,
    guards_held: usize,
    level_ups: usize,
    levels: usize,
    /// The visitors of the guarded piles' battles in progress.
    at_piles: Vec<HeroId>,
    /// The battles decided at their start (E31's quick battle), won by the attacker and not.
    decided: [usize; 2],
}

impl Fought {
    /// Counts `events`, which a command emitted on its way to `after`.
    fn count(&mut self, rules: &GameRuleset, after: &GameState, events: &[GameEvent]) {
        let part = rules.adventure();
        count_decided(&mut self.decided, events, |_| true);
        for event in events {
            match *event {
                // E08 T31: the levels in play, opened as a decision or given at once.
                GameEvent::LevelUpOpened { .. } => self.level_ups += 1,
                GameEvent::LevelGained { .. } => self.levels += 1,
                GameEvent::BattleStarted { heroes, tile, .. }
                    if heroes[1].is_none() && Self::at_pile(after, tile) =>
                {
                    self.started += 1;
                    self.guard_battles += 1;
                    self.at_piles.extend(heroes[0]);
                }
                GameEvent::BattleEnded { heroes, result, .. }
                    if heroes[0].is_some_and(|h| self.at_piles.contains(&h)) =>
                {
                    self.count_result(result);
                    self.at_piles.retain(|&h| Some(h) != heroes[0]);
                    if result.winner() == Some(BattleSide::Attacker) {
                        self.piles_won += 1;
                    } else {
                        self.guards_held += 1;
                    }
                }
                GameEvent::BattleStarted { heroes, tile, .. } if heroes[1].is_none() => {
                    self.started += 1;
                    self.monster_battles += 1;
                    let ground = |o: &h3_adventure::MapObject| {
                        o.lies_on(tile)
                            && o.object_type
                                .and_then(|id| part.object_type(id))
                                .is_some_and(|ty| matches!(ty.kind, ObjectKind::Ground { .. }))
                    };
                    if after.adventure().map().objects().iter().any(ground) {
                        self.on_ground += 1;
                    }
                }
                GameEvent::BattleEnded { heroes, result, .. } if heroes[1].is_none() => {
                    self.count_result(result);
                    if result.winner() == Some(BattleSide::Attacker) {
                        self.monsters_beaten += 1;
                    } else {
                        self.visitors_lost += 1;
                    }
                }
                GameEvent::OfferOpened {
                    player,
                    object_type,
                    ..
                } if matches!(
                    part.object_type(object_type).map(|t| &t.kind),
                    Some(ObjectKind::Monster { .. })
                ) =>
                {
                    match after.decision(player).map(|o| &o.kind) {
                        Some(OfferKind::Join) => self.joins_offered += 1,
                        Some(OfferKind::JoinForGold { .. }) => self.gold_offered += 1,
                        Some(OfferKind::Pursue) => self.flights_offered += 1,
                        _ => {}
                    }
                }
                GameEvent::OfferOpened { player, .. }
                    if after.decision(player).map(|o| &o.kind) == Some(&OfferKind::Fight) =>
                {
                    self.questions += 1;
                }
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::CreaturesJoined { .. },
                    ..
                }) => self.joined += 1,
                GameEvent::BattleStarted { .. } => self.started += 1,
                GameEvent::BattleEnded { result, .. } => self.count_result(result),
                GameEvent::HeroChanged { change, .. } => match change {
                    HeroChange::AddArtifact(_) => self.captured += 1,
                    HeroChange::LearnSpell(_) => self.learned += 1,
                    _ => {}
                },
                GameEvent::CreaturesRaised { .. } => self.raised += 1,
                GameEvent::Battle {
                    event:
                        Event {
                            kind: EventKind::SpellCast { .. },
                            ..
                        },
                    ..
                } => self.casts += 1,
                _ => {}
            }
        }
    }

    /// Whether the battle fought at `tile` is against a guarded pile's guards.
    fn at_pile(state: &GameState, tile: TilePos) -> bool {
        visited_at(state, tile)
            .is_some_and(|i| state.adventure().object(i).unwrap().guards.is_some())
    }

    fn count_result(&mut self, result: BattleResult) {
        match result {
            BattleResult::Victory(_) => self.victories += 1,
            BattleResult::Draw => self.draws += 1,
            BattleResult::Retreat(_) => self.retreats += 1,
            BattleResult::Surrender(_) => self.surrenders += 1,
        }
    }
}

/// The plans play battles to a victory (E08 T19b2): over a fixed set of cases (proptest's
/// deterministic runner), random play with the fighting runs ([`steps`]) starts battles that end
/// by victories as well as by retreats and surrenders, and their winners capture artifacts, raise
/// creatures and learn Eagle Eye's picks, so the properties above see each. Since E08 T20b3b1 it
/// meets monsters too: their battles, the system playing their side, some on a special ground,
/// won and lost; their offers to join, to join for gold and to flee, and groups that join. Since
/// E08 T21a guarded piles too: their questions, and their battles won and lost. Since E08 T31 the
/// winners' level-ups too, opened and answered, and levels given at once, the heroes' levels
/// checked after every command ([`check_progression`]). E08 T97b2: 320 cases (192 before): the
/// dwellings laid out on water changed the games, and a guarded pile was no longer won. Since E31's
/// quick battle the battles no human takes part in are decided at their start in the `faithful`
/// half (GAM-BAT-018), won and lost; the others are fought as before.
#[test]
fn the_plans_play_battles_to_a_victory() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = (plan(), any::<bool>(), any::<u64>(), steps());
    let mut fought = Fought::default();
    for _ in 0..320 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for step in &steps {
            let mut events = Vec::new();
            let fighting = state.battle(acting(&state)).is_some();
            let system = actor(&state) == Actor::System;
            if advance(&mut state, rules, step, &mut events).is_ok() && fighting {
                fought.commands += 1;
                fought.system_commands += usize::from(system);
            }
            fought.count(rules, &state, &events);
            check_progression(rules, &state).unwrap();
        }
    }
    let f = &fought;
    assert!(f.started > 0 && f.commands > 0 && f.casts > 0, "{f:?}");
    assert!(f.victories > f.retreats + f.surrenders + f.draws, "{f:?}");
    assert!(f.retreats > 0 && f.surrenders > 0, "{f:?}");
    assert!(f.captured > 0 && f.raised > 0 && f.learned > 0, "{f:?}");
    assert!(
        f.monster_battles > 0 && f.system_commands > 0 && f.on_ground > 0,
        "{f:?}"
    );
    assert!(f.monsters_beaten > 0 && f.visitors_lost > 0, "{f:?}");
    assert!(
        f.joins_offered > 0 && f.flights_offered > 0 && f.joined > 0,
        "{f:?}"
    );
    assert!(
        f.questions > 0 && f.guard_battles > 0 && f.piles_won > 0 && f.guards_held > 0,
        "{f:?}"
    );
    assert!(f.gold_offered > 0, "{f:?}");
    assert!(f.level_ups > 0 && f.levels > 0, "{f:?}");
    assert!(f.decided.iter().all(|&n| n > 0), "{f:?}");
}

/// What a set of games moved (E08 T42): the games with a hero wearing each of [`MOVERS`] and with
/// each of Pathfinding, Logistics and Scouting at the start; the accepted moves of a flyer over
/// water and over a tile an object blocks, of a water walker over water, and of a hero whose army
/// holds Nomads; the moves refused with `NoStop` (a path that ends where its hero may only pass).
/// Under `strict-fixed` (E08 T145's audit of decision 407's free probe, `ADV-QUIRK-15` off): the
/// accepted flights whose path holds a tile the mover's owner had not explored, the compromise's
/// stops (a flight cut short on its last stop node, nothing visited, a hidden tile in the rest
/// it dropped) and the Scuttle Boat and Dimension Door targets `legal_cast_targets` lists on a
/// tile hidden from the caster's owner.
#[derive(Debug, Default)]
struct Moved {
    wearing: [usize; 6],
    skilled: [usize; 3],
    flown_over_water: usize,
    flown_over_blocked: usize,
    walked_on_water: usize,
    with_nomads: usize,
    no_stop: usize,
    flown_over_hidden: usize,
    compromise_stops: usize,
    hidden_targets: usize,
}

impl Moved {
    /// Counts what the heroes of a game's first state wear and know.
    fn start(&mut self, rules: &GameRuleset, state: &GameState) {
        let core = rules.core();
        for (i, &(code, _)) in MOVERS.iter().enumerate() {
            let key = codes::ARTIFACTS[usize::from(code)];
            let worn = |d: &h3_heroes::HeroDetails| {
                d.worn.iter().flatten().any(|a| {
                    core.artifact(a.artifact)
                        .is_some_and(|ty| ty.key.as_str() == key)
                })
            };
            self.wearing[i] += usize::from(state.heroes().iter().any(|d| worn(d)));
        }
        for (i, code) in [0usize, 2, 3].into_iter().enumerate() {
            let skill = core.skill_by_key(codes::SKILLS[code]);
            let known =
                |d: &h3_heroes::HeroDetails| d.skills.iter().any(|&(s, _)| Some(s) == skill);
            self.skilled[i] += usize::from(state.heroes().iter().any(|d| known(d)));
        }
    }

    /// Counts the targeted casts' listed targets of `state` hidden from the acting player (under
    /// `strict-fixed`: [`Moved`]).
    fn targets(&mut self, rules: &GameRuleset, state: &GameState) {
        let (who, player) = (actor(state), acting(state));
        for hero in state.adventure().hero_list(player) {
            for &(spell, effect) in rules.adventure().spells() {
                if effect.targets() {
                    let targets = legal_cast_targets(state, rules, who, (hero, spell));
                    let hidden = targets
                        .iter()
                        .filter(|&&pos| !state.adventure().is_explored(player, pos));
                    self.hidden_targets += hidden.count();
                }
            }
        }
    }

    /// Counts the command `command` of `before`, accepted or refused (`result`) with `events`,
    /// under `strict-fixed` or not.
    fn count(
        &mut self,
        (rules, strict): (&GameRuleset, bool),
        before: &GameState,
        (command, events): (&GameCommand, &[GameEvent]),
        result: &Result<(), GameCommandError>,
    ) {
        let Some((hero, path)) = as_move(command) else {
            return;
        };
        if let Err(GameCommandError::Adventure(AdventureCommandError::NoStop { .. })) = result {
            self.no_stop += 1;
        }
        let (Ok(()), Some(details), Some(on_map)) =
            (result, before.hero(hero), before.adventure().hero(hero))
        else {
            return;
        };
        let movement = h3_heroes::movement(details, rules.core());
        let passed = &path[..path.len().saturating_sub(1)];
        let over_water = passed.iter().any(|&pos| is_water(before, rules, pos));
        let flies = movement.flying.is_some() || before.adventure().day_spells(hero).fly.is_some();
        if strict && flies && on_map.boat.is_none() {
            let hidden = |pos: &TilePos| !before.adventure().is_explored(on_map.owner, *pos);
            self.flown_over_hidden += usize::from(path.iter().any(hidden));
            let walk_only = events.iter().all(|e| {
                matches!(e, GameEvent::Adventure(a) if matches!(
                    a.kind,
                    AdventureEventKind::HeroStepped { .. }
                        | AdventureEventKind::HeroSighted { .. }
                        | AdventureEventKind::MovementChanged { .. }
                        | AdventureEventKind::DaySpellsChanged { .. }
                        | AdventureEventKind::BonusChanged { .. }
                        | AdventureEventKind::OnceMarkChanged { .. }
                        | AdventureEventKind::TimedMarkChanged { .. }
                ))
            });
            let steps = events.iter().filter(|e| {
                matches!(e, GameEvent::Adventure(a)
                    if matches!(a.kind, AdventureEventKind::HeroStepped { hero: h, .. } if h == hero))
            });
            let rest = path.get(steps.count()..).unwrap_or_default();
            self.compromise_stops += usize::from(walk_only && rest.iter().any(hidden));
        }
        if movement.flying.is_some() {
            self.flown_over_water += usize::from(over_water);
            let blocked = passed.iter().any(|&pos| live_bits(before, pos).0);
            self.flown_over_blocked += usize::from(blocked);
        } else if movement.water_walking.is_some() {
            self.walked_on_water += usize::from(over_water);
        }
        let nomads = codes::CREATURES
            .iter()
            .find(|&&(code, _)| code == NOMADS)
            .and_then(|&(_, key)| rules.core().creature_by_key(key));
        let holds = on_map
            .army
            .iter()
            .any(|stack| Some(stack.creature) == nomads);
        self.with_nomads += usize::from(holds);
    }
}

/// The plans fly and walk on water (E08 T42, increment 5's exit criterion 3): over a fixed set of
/// cases (proptest's deterministic runner), heroes wear each of the six artifacts and know each of
/// the three skills, and random play moves flyers over water and over tiles objects block, water
/// walkers over water and heroes with Nomads, and refuses paths that end where their heroes may
/// only pass (`NoStop`); every accepted move ends where its hero may stop
/// (`every_step_keeps_the_commands_invariants`). E08 T97b2: 96 cases (64 before): the dwellings
/// laid out on water changed the games, and no `NoStop` was left. E08 T145: under `strict-fixed`
/// the flights over hidden tiles, the compromise's stops and the hidden cast targets ([`Moved`]).
// covers: ADV-MOV-007, ADV-MOV-009, ADV-MOV-010
#[test]
fn the_plans_fly_and_walk_on_water() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = (plan(), any::<bool>(), any::<u64>(), steps());
    let mut moved = Moved::default();
    for _ in 0..96 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        moved.start(rules, &state);
        for step in &steps {
            let legal = options(&state, rules);
            if strict {
                moved.targets(rules, &state);
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            moved.count((rules, strict), &before, (&command, &events), &result);
        }
    }
    let m = &moved;
    eprintln!("{m:?}");
    assert!(m.wearing.iter().chain(&m.skilled).all(|&n| n > 0), "{m:?}");
    assert!(m.flown_over_water > 0 && m.flown_over_blocked > 0, "{m:?}");
    assert!(
        m.walked_on_water > 0 && m.with_nomads > 0 && m.no_stop > 0,
        "{m:?}"
    );
    // E08 T145 (96 cases: 1 flight over a hidden tile, 4 843 hidden targets): a hidden tile is a
    // pass, never a stop, so a flight crosses one only on its way to an explored tile beyond it,
    // which the plans' small maps, explored outward from their heroes, rarely hold; the
    // compromise's stops, which need such a flight and a revealed tile that forbids its step,
    // stay 0 and unasserted.
    assert!(m.flown_over_hidden > 0 && m.hidden_targets > 0, "{m:?}");
}

/// What a set of games managed (E08 T52): the meetings opened and the spells Scholar taught at
/// them; the accepted management commands by kind (since E09 T38b2 the heroes dismissed), those between a meeting's two heroes (stacks
/// and artifacts), the group's stacks taken into a hero's army; the army dialogs opened and the
/// stacks lost with their groups; the management commands refused; the moves undone by their
/// inverse ([`check_inverse`]).
#[derive(Debug, Default)]
struct Managed {
    meetings: usize,
    taught: usize,
    moves: usize,
    splits: usize,
    dismissals: usize,
    formations: usize,
    flags: usize,
    artifacts: usize,
    assemblies: usize,
    disassemblies: usize,
    held: usize,
    heroes_dismissed: usize,
    stacks_exchanged: usize,
    artifacts_exchanged: usize,
    dialogs: usize,
    taken: usize,
    lost: usize,
    refused: usize,
    undone: usize,
}

impl Managed {
    /// Counts an applied command and its events.
    fn count(&mut self, command: &GameCommand, accepted: bool, events: &[GameEvent]) {
        let meeting = events
            .iter()
            .any(|e| matches!(e, GameEvent::MeetingOpened { .. }));
        for event in events {
            match *event {
                GameEvent::MeetingOpened { .. } => self.meetings += 1,
                GameEvent::HeroChanged {
                    change: HeroChange::LearnSpell(_),
                    ..
                } if meeting => self.taught += 1,
                GameEvent::ArmyDialogOpened { .. } => self.dialogs += 1,
                GameEvent::GroupLost { .. } => self.lost += 1,
                _ => {}
            }
        }
        let GameCommand::Manage(manage) = command else {
            return;
        };
        if !accepted {
            self.refused += 1;
            return;
        }
        let hero = |army: ArmyRef| matches!(army, ArmyRef::Hero(_));
        match *manage {
            Manage::Army(army) => {
                match army {
                    ArmyCommand::Move { .. } => self.moves += 1,
                    ArmyCommand::Split { .. } => self.splits += 1,
                    ArmyCommand::Dismiss { .. } => self.dismissals += 1,
                }
                let armies = named(&army);
                self.stacks_exchanged +=
                    usize::from(armies.len() == 2 && armies.iter().all(|&a| hero(a)));
                self.taken += usize::from(armies.len() == 2 && armies[0] == ArmyRef::Group);
            }
            Manage::Formation { .. } => self.formations += 1,
            Manage::Tactics { .. } => self.flags += 1,
            Manage::Artifact { from, to } => {
                self.artifacts += 1;
                self.artifacts_exchanged += usize::from(from.0 != to.0);
            }
            Manage::Assemble { .. } => self.assemblies += 1,
            Manage::Disassemble { .. } => self.disassemblies += 1,
            Manage::Dismiss { .. } => self.heroes_dismissed += 1,
            // The specialist's map plays them (E12 T46, `specialist_map.rs`): rare here, where
            // only a hired Gelu or Dracon has the specialty.
            Manage::Upgrade { .. } => {}
            // Only in a network game's trade (GAM-TEM-005): no game here is one.
            Manage::Pass => {}
            Manage::Held { .. } => self.held += 1,
        }
    }
}

/// What a set of games visited and answered of increment 7 (E08 T64b): the object types visited
/// ([`visited`]), by key, and the answers applied, by the decision they answered and the answer.
#[derive(Debug, Default)]
struct Rewarded {
    visited: Vec<(String, usize)>,
    answered: Vec<(&'static str, Answer, usize)>,
}

impl Rewarded {
    /// Counts an applied command of `before` and its events.
    fn count(
        &mut self,
        rules: &GameRuleset,
        before: &GameState,
        command: &GameCommand,
        events: &[GameEvent],
    ) {
        if let Some(index) = visited(before, command, events) {
            let ty = before.adventure().object(index).and_then(|o| o.object_type);
            let ty = ty.and_then(|ty| rules.adventure().object_type(ty));
            if let Some(key) = ty.map(|ty| ty.key.as_str().to_owned()) {
                match self.visited.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, n)) => *n += 1,
                    None => self.visited.push((key, 1)),
                }
            }
        }
        let GameCommand::Answer(answer) = *command else {
            return;
        };
        let player = acting(before);
        let decision = match before.decision(player).map(|offer| &offer.kind) {
            Some(OfferKind::Gift { .. }) => "gift",
            Some(OfferKind::Search) => "search",
            Some(OfferKind::OpenBox) => "box",
            Some(OfferKind::SearchPyramid) => "pyramid",
            Some(OfferKind::Fight) => "fight",
            Some(_) => "offer",
            None if before.choice(player).is_some() => "choice",
            None if before.university(player).is_some() => "university",
            // E08 T95b: a hire dialog's purchase or close.
            None if hiring(before, player) => "hire",
            None if before.army_dialog(player).is_some() => "dialog",
            None if before.level_up(player).is_some() => "level-up",
            None => "other",
        };
        match self
            .answered
            .iter_mut()
            .find(|(d, a, _)| (*d, *a) == (decision, answer))
        {
            Some((_, _, n)) => *n += 1,
            None => self.answered.push((decision, answer, 1)),
        }
    }
}

/// The plans visit every kind and answer every decision (E08 T64b, increment 7's design note §16;
/// increment 7's exit criteria): over a fixed set of cases (proptest's deterministic runner),
/// random play visits an object of each of increment 7's 31 classes
/// ([`super::rewards_map::CLASSES`]) and answers each of its decisions both ways: a Tree's price, a
/// Warrior's Tomb's, a box's and the Pyramid's questions and a guarded artifact's accepted and
/// declined, a chest's gold and experience, the Arena's two skills, a School's two and leaving, a
/// University's purchase and leaving, and a box's army dialog closed; the properties above check
/// each (`every_step_keeps_the_commands_invariants`, `check_rewards`). Since E08 T85b the plans'
/// timed events fire, give, and take less than they would at the floor ([`check_timed`]).
// covers: ADV-PIK-005, ADV-PIK-013, ADV-TCH-001, ADV-TCH-002, ADV-TCH-003, ADV-TCH-007
// covers: ADV-TCH-008, GAM-DEC-005, GAM-DEC-006, GAM-CAL-004
#[test]
fn the_plans_visit_every_kind_and_answer_every_decision() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    // Visits and legal commands (their answers among them) more often than `steps` plays them,
    // and moves across an event's tile (`None`: a step never visits one, `Step::Visit`).
    let steps = vec(
        prop_oneof![
            4 => any::<u16>().prop_map(|n| (Step::Visit(n), false)),
            4 => any::<u16>().prop_map(|n| (Step::Legal(n), false)),
            1 => any::<u16>().prop_map(|n| (Step::Legal(n), true)),
            1 => Just((Step::EndTurn, false)),
        ],
        0..120,
    );
    let strategy = (plan(), any::<bool>(), any::<u64>(), steps);
    let mut rewarded = Rewarded::default();
    let mut timed = [0; 3];
    for _ in 0..1024 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for (step, event) in &steps {
            let mut legal = options(&state, rules);
            if *event {
                let adventure = state.adventure();
                let live = |&i: &usize| !adventure.is_removed(i);
                let crosses = |path: &[TilePos]| {
                    let map = adventure.map();
                    path.iter().any(|&at| map.events_at(at).iter().any(live))
                };
                let across: Vec<GameCommand> = legal
                    .iter()
                    .filter(|&c| as_move(c).is_some_and(|(_, path)| crosses(path)))
                    .cloned()
                    .collect();
                if !across.is_empty() {
                    legal = across;
                }
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            if apply(&mut state, rules, actor, command.clone(), &mut events).is_ok() {
                unglance(&mut events);
                rewarded.count(rules, &before, &command, &events);
                count_timed(&before, &events, &mut timed);
            }
        }
    }
    // E08 T85b: the plans' timed events fire, give and take less than they would (the floor).
    assert!(timed.iter().all(|&n| n > 0), "timed events {timed:?}");
    let r = &rewarded;
    let missed: Vec<_> = super::rewards_map::CLASSES
        .iter()
        .filter(|&&key| !r.visited.iter().any(|(v, _)| v == key))
        .collect();
    assert!(
        missed.is_empty(),
        "never visited: {missed:?} ({:?})",
        r.visited
    );
    let yes = Answer::Offer(Consent::Accept);
    let no = Answer::Offer(Consent::Decline);
    let wanted = [
        ("gift", yes),
        ("gift", no),
        ("search", yes),
        ("search", no),
        ("box", yes),
        ("box", no),
        ("pyramid", yes),
        ("pyramid", no),
        ("fight", yes),
        ("fight", no),
        ("choice", Answer::Chest(ChestChoice::Gold)),
        ("choice", Answer::Chest(ChestChoice::Experience)),
        ("choice", Answer::Arena(ArenaChoice::Attack)),
        ("choice", Answer::Arena(ArenaChoice::Defense)),
        ("choice", Answer::School(SchoolChoice::First)),
        ("choice", Answer::School(SchoolChoice::Second)),
        ("choice", Answer::School(SchoolChoice::Leave)),
        ("university", Answer::University(UniversityAnswer::Leave)),
        ("dialog", Answer::Close),
    ];
    let missed: Vec<_> = wanted
        .iter()
        .filter(|&&w| !r.answered.iter().any(|&(d, a, _)| (d, a) == w))
        .collect();
    assert!(
        missed.is_empty(),
        "never answered: {missed:?} ({:?})",
        r.answered
    );
    let bought = r.answered.iter().any(|(d, a, _)| {
        *d == "university" && matches!(a, Answer::University(UniversityAnswer::Buy(_)))
    });
    assert!(bought, "no University purchase: {:?}", r.answered);
}

/// Counts the timed events among a command's events (E08 T85b, [`check_timed`]): those that fired,
/// their gains, and their losses that took less than the event's amount (the floor at 0).
fn count_timed(before: &GameState, events: &[GameEvent], timed: &mut [usize; 3]) {
    // E09 T19b: a town event's gains and losses come before its `TownEventFired`.
    let town = |at: usize| {
        let next = events[at..].iter().find(|e| {
            matches!(
                e,
                GameEvent::TimedEventFired { .. } | GameEvent::TownEventFired { .. }
            )
        });
        matches!(next, Some(GameEvent::TownEventFired { .. }))
    };
    for (at, event) in events.iter().enumerate() {
        match *event {
            GameEvent::TimedEventFired { .. } => timed[0] += 1,
            GameEvent::ResourceGained { .. } | GameEvent::ResourceLost { .. }
                if town(at)
                    || !events[..at]
                        .iter()
                        .any(|e| matches!(e, GameEvent::TurnStarted { .. })) => {}
            GameEvent::ResourceGained { .. } => timed[1] += 1,
            GameEvent::ResourceLost {
                resource, amount, ..
            } => {
                let fired = events[at..].iter().find_map(|e| match *e {
                    GameEvent::TimedEventFired { event, .. } => Some(event),
                    _ => None,
                });
                let take = before
                    .events()
                    .iter()
                    .filter(|e| Some(e.message) == fired)
                    .flat_map(|e| &e.resources)
                    .find(|&&(r, _)| r == resource)
                    .map_or(0, |&(_, amount)| amount.unsigned_abs());
                timed[2] += usize::from(amount < take);
            }
            _ => {}
        }
    }
}

/// The plans meet and manage (E08 T52, increment 6's exit criteria 1 to 4): over a fixed set of
/// cases (proptest's deterministic runner), random play with the management runs ([`steps`])
/// meets a hero's mate and learns Scholar's spells there, moves, splits and dismisses stacks,
/// dismisses heroes (E09 T38b2),
/// exchanges stacks and artifacts between the two heroes, sets formations and flags, assembles
/// and disassembles Elixir of Life, opens army dialogs for a full army's join, takes the group's
/// stacks and loses the rest, refuses arbitrary management commands and undoes moves by their
/// inverse; the properties above check each (`every_step_keeps_the_commands_invariants`).
// covers: GAM-MAN-001, GAM-MAN-002, GAM-MAN-003, GAM-MET-001, GAM-DEC-003, GAM-DEC-004
// covers: HER-SPL-007
#[test]
fn the_plans_meet_and_manage() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = (plan(), any::<bool>(), any::<u64>(), steps());
    let mut managed = Managed::default();
    for _ in 0..320 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for step in &steps {
            let legal = options(&state, rules);
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            managed.count(&command, result.is_ok(), &events);
            if let (Ok(()), GameCommand::Manage(manage)) = (result, &command) {
                let player = player_of(&before, actor);
                let undone = check_inverse(rules, (&before, &state), player, manage).unwrap();
                managed.undone += usize::from(undone);
            }
        }
    }
    let m = &managed;
    assert!(m.meetings > 0 && m.taught > 0, "{m:?}");
    assert!(m.moves > 0 && m.splits > 0 && m.dismissals > 0, "{m:?}");
    assert!(m.formations > 0 && m.flags > 0 && m.artifacts > 0, "{m:?}");
    assert!(
        m.assemblies > 0 && m.disassemblies > 0 && m.held > 0,
        "{m:?}"
    );
    assert!(m.heroes_dismissed > 0, "{m:?}");
    assert!(m.stacks_exchanged > 0 && m.artifacts_exchanged > 0, "{m:?}");
    assert!(m.dialogs > 0 && m.taken > 0 && m.lost > 0, "{m:?}");
    assert!(m.refused > 0 && m.undone > 0, "{m:?}");
}

/// The draws' source by the profile, on the original packs (E08 T31, increment 4's design note §14;
/// GAM-HER-002, GAM-SET-002, `ADV-QUIRK-9`): in `faithful` a hero's levels at load come from its
/// own level seed and the level (the original's generator), so the levels another hero gains at
/// load before it (in hero id order) leave its own as they are; in `strict-fixed` they come from
/// the setup stream, which the other hero's levels draw from first, so they change with those for
/// some seeds.
// covers: GAM-HER-002, GAM-SET-002
#[test]
fn the_levels_at_load_follow_the_seed_in_faithful_and_the_stream_in_strict_fixed() {
    let plan = Plan {
        version: Version::RoE,
        side: 8,
        two_levels: false,
        tiles: vec![(0, 0, 0); 64],
        players: vec![(0, true), (1, true)],
        heroes: vec![((1, 1, 0), None), ((6, 6, 0), None)],
        hero_types: 0,
        backpacks: vec![],
        skills: vec![],
        kits: vec![],
        nomads: None,
        blockers: vec![],
        difficulty: 1,
        exchange: None,
        events: Vec::new(),
        owners: Vec::new(),
        towns: Vec::new(),
        teleporters: Vec::new(),
        garrisons: Vec::new(),
        bonuses: Vec::new(),
        banks: Vec::new(),
        taverns: Vec::new(),
        trades: Vec::new(),
        casters: Vec::new(),
        travel: Default::default(),
    };
    // The second hero's levels at load, at 12 000 experience (level 8), after the first hero's
    // at `first` experience.
    let second = |rules: &GameRuleset, seed: u64, first: u32| {
        let game = start_on(&experienced(&plan, Some(&[first, 12_000])), rules, seed);
        let details = game.hero(HeroId::new(1)).unwrap();
        assert_eq!(details.level, 8);
        (details.primary, details.skills.clone())
    };
    let mut changed = 0;
    for seed in 0..16 {
        // At 1 experience the first hero gains no level (0 would be RoE's default, drawn from
        // the setup stream before the seeds), at 20 000 levels 2 to 11.
        assert_eq!(
            second(&FAITHFUL, seed, 1),
            second(&FAITHFUL, seed, 20_000),
            "seed {seed}"
        );
        changed += usize::from(second(&STRICT, seed, 1) != second(&STRICT, seed, 20_000));
    }
    assert!(changed > 0);
}

/// What a set of games did at sea (E08 T75b): the boardings, those with free boarding (the
/// Admiral's Hat's conversion), the landings, the accepted moves of a hero in a boat and those
/// over Favorable Winds, the sea's pickups taken (Flotsam, the Sea Chest, the Shipwreck Survivor,
/// the Ocean Bottle), the battles with a hero in a boat (on the deck: against a monster or a
/// hero; on the two boats) and the boats that left the map with their heroes.
#[derive(Debug, Default)]
struct Sailed {
    boardings: usize,
    free: usize,
    landings: usize,
    sails: usize,
    winds: usize,
    pickups: [usize; 4],
    monsters: usize,
    deck: usize,
    two_boats: usize,
    boats_removed: usize,
}

impl Sailed {
    /// Counts a command `apply` accepted on `before`, leaving `after`, and its events.
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        command: &GameCommand,
        events: &[GameEvent],
    ) {
        let part = rules.adventure();
        let key = |ty| part.object_type(ty).map(|ty| ty.key.to_string());
        let afloat = |state: &GameState, hero| {
            state
                .adventure()
                .hero(hero)
                .is_some_and(|h| h.boat.is_some())
        };
        if let Some((hero, path)) = as_move(command).filter(|&(hero, _)| afloat(before, hero)) {
            self.sails += 1;
            let objects = before.adventure().map().objects();
            let winds = |&at: &TilePos| {
                objects.iter().any(|o| {
                    o.lies_on(at)
                        && o.object_type.and_then(key).as_deref() == Some("sod:favorable_winds")
                })
            };
            self.winds += usize::from(path.iter().any(winds));
            let _ = hero;
        }
        for event in events {
            match event {
                GameEvent::Adventure(AdventureEvent { kind, .. }) => match *kind {
                    AdventureEventKind::Boarded { hero, .. } => {
                        self.boardings += 1;
                        let details = after.hero(hero).unwrap();
                        self.free += usize::from(h3_heroes::free_boarding(details, rules.core()));
                    }
                    AdventureEventKind::Landed { .. } => self.landings += 1,
                    AdventureEventKind::BoatRemoved { .. } => self.boats_removed += 1,
                    AdventureEventKind::ObjectRemoved { object_type, .. } => {
                        let keys = [
                            "base:flotsam",
                            "base:sea_chest",
                            "base:shipwreck_survivor",
                            "base:ocean_bottle",
                        ];
                        let found = key(object_type);
                        if let Some(i) = keys.iter().position(|&k| Some(k) == found.as_deref()) {
                            self.pickups[i] += 1;
                        }
                    }
                    _ => {}
                },
                GameEvent::BattleStarted { heroes, tile, .. } => {
                    let boats = heroes
                        .iter()
                        .flatten()
                        .filter(|&&h| afloat(after, h))
                        .count();
                    let monster = heroes[1].is_none() && is_water(after, rules, *tile);
                    self.monsters += usize::from(boats > 0 && monster);
                    self.deck += usize::from(boats == 1 && !monster);
                    self.two_boats += usize::from(boats == 2);
                }
                _ => {}
            }
        }
    }
}

/// The moves of `legal` that board an empty boat or move a hero in a boat (E08 T75b), or `legal`
/// if none does: random play's preference at sea ([`the_plans_sail`], the sea XL map's test).
pub(super) fn at_sea(state: &GameState, legal: Vec<GameCommand>) -> Vec<GameCommand> {
    let adventure = state.adventure();
    let afloat = |hero| adventure.hero(hero).is_some_and(|h| h.boat.is_some());
    let sails = |c: &&GameCommand| {
        as_move(c).is_some_and(|(hero, path)| {
            afloat(hero) || path.last().is_some_and(|&t| adventure.is_empty_boat(t))
        })
    };
    let moves: Vec<GameCommand> = legal.iter().filter(sails).cloned().collect();
    if moves.is_empty() { legal } else { moves }
}

/// The plans sail (E08 T75b, increment 8's design note §15; increment 8's exit criteria 2 to 6):
/// over a fixed set of cases (proptest's deterministic runner), with steps that prefer a boarding
/// or a move of a hero in a boat when one is legal, random play boards with and without free
/// boarding, sails, over Favorable Winds too, lands, takes each of the sea's four pickups, fights
/// at sea (a monster on water, a hero on the deck from the shore, the two boats) and loses a boat
/// with its beaten hero; every command keeps the boats' invariants and the moves the sea's rules
/// (`every_step_keeps_the_commands_invariants`: `check_invariants`, [`check_sea_move`]).
// covers: ADV-SEA-001, ADV-SEA-002, ADV-SEA-003, ADV-SEA-004, ADV-SEA-005, ADV-SEA-006
#[test]
fn the_plans_sail() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let steps = vec(
        prop_oneof![
            3 => any::<u16>().prop_map(|n| (Step::Visit(n), true)),
            4 => any::<u16>().prop_map(|n| (Step::Legal(n), true)),
            1 => any::<u16>().prop_map(|n| (Step::Legal(n), false)),
            2 => any::<u16>().prop_map(|n| (Step::Fight(n), false)),
            1 => Just((Step::EndTurn, false)),
        ],
        0..120,
    );
    let strategy = (plan(), any::<bool>(), any::<u64>(), steps);
    let mut sailed = Sailed::default();
    for _ in 0..512 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for (step, sea) in &steps {
            let mut legal = options(&state, rules);
            if *sea {
                legal = at_sea(&state, legal);
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            if apply(&mut state, rules, actor, command.clone(), &mut events).is_ok() {
                unglance(&mut events);
                sailed.count(rules, (&before, &state), &command, &events);
            }
        }
    }
    let s = &sailed;
    eprintln!("{s:?}");
    assert!(s.boardings > 0 && s.free > 0 && s.landings > 0, "{s:?}");
    assert!(
        s.sails > 0 && s.winds > 0 && s.pickups.iter().all(|&n| n > 0),
        "{s:?}"
    );
    assert!(
        s.monsters > 0 && s.deck > 0 && s.two_boats > 0 && s.boats_removed > 0,
        "{s:?}"
    );
}

/// What the plans' games did with increment 9's objects (E08 T86b1, increment 9's design note
/// §15): the flags of neutral and other players' objects, the mines' questions and their guards'
/// battles, the Leave Guards dialogs and the guards they left, the boats built at a Shipyard's
/// offer and by `BuildBoat`, a Shipyard's refusals, the weekly objects' gains and empty visits,
/// the days a mine's income was paid, the weeks' starts, the monsters a creature month added and
/// those of them visited (an offer, a battle or a join, as a placed one's).
#[derive(Debug, Default)]
struct Owned {
    flags: usize,
    taken: usize,
    questions: usize,
    mine_battles: usize,
    guards_left: usize,
    guards_kept: usize,
    offered_boats: usize,
    built_boats: usize,
    blocked: usize,
    weekly_gains: usize,
    weekly_empty: usize,
    income: usize,
    weeks: usize,
    added: usize,
    added_visited: usize,
}

impl Owned {
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        command: &GameCommand,
        events: &[GameEvent],
    ) {
        let (part, adventure) = (rules.adventure(), before.adventure());
        let index_of = |object_type: ObjectTypeId, anchor: TilePos| {
            all_objects(before)
                .find(|(_, o)| (o.object_type, o.anchor) == (Some(object_type), anchor))
                .map(|(i, _)| i)
        };
        let mine = |i: usize| {
            let kind = adventure.object(i).and_then(|o| o.object_type);
            matches!(
                kind.and_then(|ty| part.object_type(ty)).map(|t| &t.kind),
                Some(ObjectKind::Mine { .. } | ObjectKind::AbandonedMine { .. })
            )
        };
        let placed = adventure.map().objects().len();
        for event in events {
            match *event {
                GameEvent::Adventure(AdventureEvent { kind, .. }) => match kind {
                    AdventureEventKind::ObjectFlagged {
                        object_type,
                        anchor,
                        ..
                    } => {
                        self.flags += 1;
                        let was = index_of(object_type, anchor).and_then(|i| adventure.owner(i));
                        self.taken += usize::from(was.is_some());
                    }
                    AdventureEventKind::BoatBuilt { .. } => {
                        if matches!(
                            command,
                            GameCommand::Adventure(AdventureCommand::BuildBoat { .. })
                        ) {
                            self.built_boats += 1;
                        } else {
                            self.offered_boats += 1;
                        }
                    }
                    AdventureEventKind::ShipyardBlocked { .. } => self.blocked += 1,
                    // E08 T95a1: a deserted Refugee Camp's is not a weekly object's.
                    AdventureEventKind::ObjectEmpty {
                        object_type,
                        anchor,
                    } => {
                        let index = index_of(object_type, anchor);
                        let weekly = |i| adventure.map().weeklies().contains(&i);
                        self.weekly_empty += usize::from(index.is_some_and(weekly));
                    }
                    AdventureEventKind::MonsterAdded { .. } => self.added += 1,
                    _ => {}
                },
                GameEvent::OfferOpened {
                    object_type,
                    anchor,
                    ..
                } => {
                    let index = index_of(object_type, anchor);
                    self.questions += usize::from(index.is_some_and(mine));
                    self.added_visited += usize::from(index.is_some_and(|i| i >= placed));
                }
                GameEvent::BattleStarted { tile, .. } => {
                    let index = visited_at(before, tile);
                    self.mine_battles += usize::from(index.is_some_and(mine));
                    self.added_visited += usize::from(index.is_some_and(|i| i >= placed));
                }
                GameEvent::DayStarted { .. } => {
                    let owned = adventure.map().ownables().iter().any(|&i| {
                        adventure.owner(i).is_some() && adventure.production(part, i).is_some()
                    });
                    self.income += usize::from(owned);
                }
                GameEvent::WeekStarted { .. } => self.weeks += 1,
                _ => {}
            }
        }
        self.weekly_gains += weekly_emptied(before, after).count();
        // A Leave Guards dialog closed: the guards it left, an empty group or not.
        for player in (0..before.players()).map(|p| PlayerId::new(u8::try_from(p).unwrap())) {
            if let (Some(_), Some((_, group)), None) = (
                before.leave_guards(player),
                before.army_dialog(player),
                after.army_dialog(player),
            ) {
                if group.is_empty() {
                    self.guards_left += 1;
                } else {
                    self.guards_kept += 1;
                }
            }
        }
        // A join of a monster added in play.
        let joined = events.iter().any(|e| {
            matches!(
                e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::CreaturesJoined { .. },
                    ..
                })
            )
        });
        let gone = (placed..placed + adventure.added_objects().len())
            .any(|i| !adventure.is_removed(i) && after.adventure().is_removed(i));
        self.added_visited += usize::from(joined && gone);
    }
}

/// The plans' games flag, guard, fight for mines, build boats, visit the weekly objects, earn a
/// mine's income and meet a creature month's monsters (E08 T86b1, increment 9's design note §15):
/// every count of [`Owned`] above zero, so that the properties' checks run on them
/// ([`check_decisions`], [`check_groups`], [`check_mine_guards`], [`check_build_boat`],
/// [`check_income`], [`check_week`], [`check_unowned_battle_end`]).
#[test]
fn the_plans_flag_guard_build_and_grow() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = (plan(), any::<bool>(), any::<u64>(), steps());
    let mut owned = Owned::default();
    for _ in 0..256 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for step in &steps {
            let legal = options(&state, rules);
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            if apply(&mut state, rules, actor, command.clone(), &mut events).is_ok() {
                unglance(&mut events);
                owned.count(rules, (&before, &state), &command, &events);
            }
        }
    }
    let o = &owned;
    eprintln!("{o:?}");
    assert!(o.flags > 0 && o.taken > 0 && o.questions > 0, "{o:?}");
    assert!(
        o.mine_battles > 0 && o.guards_left > 0 && o.guards_kept > 0,
        "{o:?}"
    );
    assert!(
        o.offered_boats > 0 && o.built_boats > 0 && o.blocked > 0,
        "{o:?}"
    );
    assert!(o.weekly_gains > 0 && o.weekly_empty > 0, "{o:?}");
    assert!(o.income > 0 && o.weeks > 0, "{o:?}");
    assert!(o.added > 0 && o.added_visited > 0, "{o:?}");
}

/// What the plans' games did with increment 10's objects (E08 T96b1, increment 10's design note
/// §14): the visits of each kind of [`DWELLINGS`] (a question opened there, a camp found deserted;
/// a random dwelling's after the build resolved it), the hire questions and the guards' questions
/// accepted and declined, the guards' battles and those won, the free creatures joined, the
/// purchases in a dwelling's and in a camp's dialog, the dialogs closed, the weeks that refilled a
/// dwelling, and the random dwellings resolved at the builds; the free creatures missing
/// (`NoneToRecruit`), the camps found deserted (`ObjectEmpty`) and the weeks started with a camp on
/// the map ([`check_dwellings_week`]'s camps).
#[derive(Debug, Default)]
struct Hired {
    visits: [usize; DWELLINGS.1],
    hire_accepted: usize,
    hire_declined: usize,
    guards_accepted: usize,
    guards_declined: usize,
    guard_battles: usize,
    guards_beaten: usize,
    free_joined: usize,
    dwelling_buys: usize,
    camp_buys: usize,
    closes: usize,
    refills: usize,
    resolved: usize,
    none_to_recruit: usize,
    camps_deserted: usize,
    camp_weeks: usize,
    /// The visitors of the guards' battles in progress.
    fighting: Vec<HeroId>,
}

impl Hired {
    /// Counts what `command` did on its way from `before` to `after`, `kinds` the plan's kind of
    /// each object of the static map, by index.
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        (command, events): (&GameCommand, &[GameEvent]),
        kinds: &[usize],
    ) {
        let part = rules.adventure();
        let player = acting(before);
        let open = before.decision(player).map(|o| &o.kind);
        let mut visit = |object_type, anchor| {
            let kind = object_index(before, object_type, anchor).and_then(|i| kinds.get(i));
            if let Some(&kind) = kind.filter(|&&k| (DWELLINGS.0..CAMP + 1).contains(&k)) {
                self.visits[kind - DWELLINGS.0] += 1;
            }
        };
        for event in events {
            match *event {
                GameEvent::OfferOpened {
                    object_type,
                    anchor,
                    ..
                }
                | GameEvent::Adventure(AdventureEvent {
                    kind:
                        AdventureEventKind::ObjectEmpty {
                            object_type,
                            anchor,
                        },
                    ..
                }) => visit(object_type, anchor),
                _ => {}
            }
        }
        for event in events {
            match *event {
                GameEvent::OfferAnswered { accepted, .. } => match open {
                    Some(OfferKind::Hire { .. }) if accepted => self.hire_accepted += 1,
                    Some(OfferKind::Hire { .. }) => self.hire_declined += 1,
                    Some(OfferKind::Guarded { .. }) if accepted => self.guards_accepted += 1,
                    Some(OfferKind::Guarded { .. }) => self.guards_declined += 1,
                    _ => {}
                },
                GameEvent::BattleStarted { heroes, .. }
                    if matches!(open, Some(OfferKind::Guarded { .. })) =>
                {
                    self.guard_battles += 1;
                    self.fighting.extend(heroes[0]);
                }
                GameEvent::BattleEnded { heroes, result, .. }
                    if heroes[0].is_some_and(|h| self.fighting.contains(&h)) =>
                {
                    self.fighting.retain(|&h| Some(h) != heroes[0]);
                    if result.winner() == Some(BattleSide::Attacker) {
                        self.guards_beaten += 1;
                    }
                }
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::CreaturesJoined { .. },
                    ..
                }) if matches!(open, Some(OfferKind::Hire { .. })) => self.free_joined += 1,
                GameEvent::WeekStarted { .. } => {
                    let (b, a) = (before.adventure(), after.adventure());
                    let refilled = b.map().dwellings().iter().any(|&i| {
                        (b.dwelling_counts(i), b.dwelling_guards(i))
                            != (a.dwelling_counts(i), a.dwelling_guards(i))
                    });
                    self.refills += usize::from(refilled);
                    self.camp_weeks += usize::from(!a.map().camps().is_empty());
                }
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::NoneToRecruit { .. },
                    ..
                }) => self.none_to_recruit += 1,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::ObjectEmpty { object_type, .. },
                    ..
                }) if matches!(
                    part.object_type(object_type).map(|t| &t.kind),
                    Some(ObjectKind::RefugeeCamp { .. })
                ) =>
                {
                    self.camps_deserted += 1;
                }
                _ => {}
            }
        }
        if let Some(view) = hire_view(before, rules, player) {
            let camp = matches!(
                view.source,
                HireSeen::Object { object_type, .. } if matches!(
                    part.object_type(object_type).map(|t| &t.kind),
                    Some(ObjectKind::RefugeeCamp { .. })
                )
            );
            match command {
                GameCommand::Answer(Answer::Hire(HireAnswer::Buy { .. })) if camp => {
                    self.camp_buys += 1;
                }
                GameCommand::Answer(Answer::Hire(HireAnswer::Buy { .. })) => {
                    self.dwelling_buys += 1;
                }
                GameCommand::Answer(Answer::Hire(HireAnswer::Close)) => self.closes += 1,
                _ => {}
            }
        }
    }
}

/// The plans' games visit dwellings, random dwellings and Refugee Camps, answer their questions,
/// fight their guards and hire (E08 T96b1, increment 10's design note §14): every count of
/// [`Hired`] above zero, so that the properties' checks run on them ([`check_decisions`]' hire
/// and guards' questions and [`free_creatures`], [`check_dwelling_battle_end`], [`check_hire`],
/// [`check_conservation`]'s purchases, [`check_week`]'s refill and camps, [`check_resolved`];
/// `view.rs`'s `check_hire_sources` on `NoneToRecruit` and a deserted camp's `ObjectEmpty`).
// covers: ADV-DWL-001, ADV-DWL-002, ADV-DWL-003, ADV-DWL-004, ADV-DWL-005
// covers: ADV-HIR-001, ADV-HIR-002, ADV-RFG-001, GAM-DEC-008
#[test]
fn the_plans_visit_dwellings_and_hire() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = (plan(), any::<bool>(), any::<u64>(), steps());
    let mut hired = Hired::default();
    for _ in 0..512 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let m = lay_out(&plan);
        let mut state = start_on(&m, rules, seed);
        hired.resolved += check_resolved(rules, &m, &state).unwrap();
        // The plan's kind of each object of the static map (the import keeps every object but
        // the heroes and the boats, in the map's order); (E09 T9b1) the towns, laid out after
        // the other objects, have none.
        let kinds: Vec<usize> = m
            .objects
            .iter()
            .filter(|o| o.template != HERO_TEMPLATE && !matches!(o.body, Body::Town(_)))
            .map(|o| usize::try_from(o.template - 1).unwrap() / BLOCKERS.len())
            .filter(|&kind| KINDS[kind].0 != 8)
            .collect();
        for step in &steps {
            let legal = options(&state, rules);
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            if apply(&mut state, rules, actor, command.clone(), &mut events).is_ok() {
                unglance(&mut events);
                hired.count(rules, (&before, &state), (&command, &events), &kinds);
            }
        }
    }
    let h = &hired;
    eprintln!("{h:?}");
    assert!(h.visits.iter().all(|&n| n > 0), "{h:?}");
    assert!(h.hire_accepted > 0 && h.hire_declined > 0, "{h:?}");
    assert!(h.guards_accepted > 0 && h.guards_declined > 0, "{h:?}");
    assert!(h.guard_battles > 0 && h.guards_beaten > 0, "{h:?}");
    assert!(
        h.free_joined > 0 && h.dwelling_buys > 0 && h.camp_buys > 0,
        "{h:?}"
    );
    assert!(h.closes > 0 && h.refills > 0 && h.resolved > 0, "{h:?}");
    assert!(
        h.none_to_recruit > 0 && h.camps_deserted > 0 && h.camp_weeks > 0,
        "{h:?}"
    );
}

/// What the plans' games did at a dwelling entered from water (E08 T97b2; survey
/// `E08-dwellings.md` §17): the questions a dwelling (a random one as the build resolved it) asked
/// a hero in a boat (its guards' question or its hire question), the flags it took for that hero's
/// owner, the guards' battles fought on the deck at its entrance (the visitor in its boat, no
/// defending hero), and the creatures that joined a hero in a boat there (free, or bought in the
/// hire dialog).
#[derive(Debug, Default)]
struct Afloat {
    questions: usize,
    flags: usize,
    deck: usize,
    joined: usize,
}

impl Afloat {
    /// Counts what `command` did on its way from `before` to `after`.
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        command: &GameCommand,
        events: &[GameEvent],
    ) {
        let part = rules.adventure();
        let player = acting(before);
        let in_boat = |state: &GameState, hero| {
            state
                .adventure()
                .hero(hero)
                .is_some_and(|h| h.boat.is_some())
        };
        let dwelling = |object_type| {
            matches!(
                part.object_type(object_type).map(|t| &t.kind),
                Some(ObjectKind::Dwelling { .. })
            )
        };
        // The visitor of the command: a hero in a boat moving, or the attacker of a battle the
        // command ended.
        let sailor = as_move(command)
            .map(|(hero, _)| hero)
            .or_else(|| ended(events).first().and_then(|(heroes, _)| heroes[0]))
            .filter(|&hero| in_boat(before, hero));
        let hiring = matches!(
            before.decision(player).map(|o| &o.kind),
            Some(OfferKind::Hire { .. })
        ) || hire_view(before, rules, player).is_some();
        for event in events {
            match *event {
                GameEvent::OfferOpened {
                    hero, object_type, ..
                } if dwelling(object_type) && in_boat(after, hero) => self.questions += 1,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::ObjectFlagged { object_type, .. },
                    ..
                }) if dwelling(object_type) && sailor.is_some() => self.flags += 1,
                GameEvent::BattleStarted {
                    heroes: [Some(hero), None],
                    tile,
                    ..
                } if in_boat(after, hero) => {
                    let ty = visited_at(before, tile)
                        .and_then(|i| before.adventure().object(i))
                        .and_then(|o| o.object_type);
                    self.deck += usize::from(ty.is_some_and(dwelling));
                }
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::CreaturesJoined { hero, .. },
                    ..
                }) if hiring && in_boat(after, hero) => self.joined += 1,
                _ => {}
            }
        }
    }
}

/// The boat plans (E08 T97b2): a plan, the profile (strict or not), the seed and up to 119 steps
/// that prefer a boarding or a move of a hero in a boat when one is legal (the step's flag:
/// [`at_sea`]) and enter a dwelling or a camp ([`Step::Hire`]); what
/// [`the_plans_visit_dwellings_from_a_boat`] counts and `view.rs`'s
/// `boat_visits_are_told_as_they_happen` checks, over proptest's deterministic runner.
pub(super) fn afloat_plans() -> impl Strategy<Value = (Plan, bool, u64, Vec<(Step, bool)>)> {
    let steps = vec(
        prop_oneof![
            3 => any::<u16>().prop_map(|n| (Step::Visit(n), true)),
            3 => any::<u16>().prop_map(|n| (Step::Legal(n), true)),
            4 => any::<u16>().prop_map(|n| (Step::Hire(n), true)),
            1 => any::<u16>().prop_map(|n| (Step::Legal(n), false)),
            1 => Just((Step::EndTurn, false)),
        ],
        0..120,
    );
    (plan(), any::<bool>(), any::<u64>(), steps)
}

/// The plans' games visit dwellings entered from water from a boat (E08 T97b2; survey
/// `E08-dwellings.md` §17, increment 10's exit criteria): over a fixed set of cases (proptest's
/// deterministic runner), with steps that prefer a boarding or a move of a hero in a boat when one
/// is legal and steps that enter a dwelling ([`afloat_plans`]), a hero in a boat is
/// asked a dwelling's questions, flags one, fights its guards on the deck at the entrance and takes
/// its creatures: every count of [`Afloat`] above zero, so that the properties' checks run on such
/// visits ([`check_decisions`]' guards' and hire questions and [`free_creatures`],
/// [`check_dwelling_battle_end`], [`check_hire`], [`check_sea_move`]; `view.rs`'s
/// `check_hire_sources`).
// covers: ADV-DWL-004, ADV-OWN-002, ADV-SEA-005
#[test]
fn the_plans_visit_dwellings_from_a_boat() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = afloat_plans();
    let mut afloat = Afloat::default();
    for _ in 0..512 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for (step, sea) in &steps {
            let mut legal = options(&state, rules);
            if *sea {
                legal = at_sea(&state, legal);
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            if apply(&mut state, rules, actor, command.clone(), &mut events).is_ok() {
                unglance(&mut events);
                afloat.count(rules, (&before, &state), &command, &events);
            }
        }
    }
    let a = &afloat;
    eprintln!("{a:?}");
    assert!(a.questions > 0 && a.flags > 0, "{a:?}");
    assert!(a.deck > 0 && a.joined > 0, "{a:?}");
}

/// What the plans' games did with their towns (E09 T9b1; the town epic's design note §18): the
/// towns the builds made; the own towns entered (TWN-VIS-001); the undefended towns captured by a
/// step, neutral and another player's (TWN-CAP-001); the sieges against a garrison alone and
/// against a visitor (TWN-SIE-001, -002), each won (the town captured after, TWN-CAP-003) or not;
/// the merges that changed a garrison's slots before a siege (TWN-SIE-002); the captures, every
/// way; and the Capitols the limit took (TWN-CAP-002); since E09 T18b2b the builds (TWN-BLD-001,
/// through `Step::Legal`, since E09 T19b [`Step::Build`]) and the days' marks the day's start
/// cleared (TWN-BLD-004); since E09 T19b the town events (TWN-EVT-001 to -003): those that fired,
/// gave, took, and named a building standing (not built again), and the buildings they built;
/// since E09 T29b the sieges of a garrison hero alone and the battles of a visitor beside one
/// (TWN-SIE-001, -002 amended), each won and lost, the hero moves (TWN-ROW-002 to -004), the
/// Plague's months and the weeks that leave a count at its bound (`TWN-QUIRK-8`).
#[derive(Debug, Default)]
struct Besieged {
    towns: usize,
    entered: usize,
    undefended: [usize; 2],
    /// By the defence: the garrison alone, a visitor, (E09 T29b) a garrison hero alone, a visitor
    /// beside a garrison hero (its battle outside the town, TWN-SIE-001, -002 amended by T28b2).
    sieges: [usize; 4],
    won: [usize; 4],
    lost: [usize; 4],
    /// E09 T29b: the hero moves accepted (`Enter`, `Leave`, `Swap`; TWN-ROW-002 to -004).
    rows: [usize; 3],
    /// E09 T29b: the Plague's months, and the weeks after which a town holds a count at its bound.
    plagues: usize,
    saturated: usize,
    merges: usize,
    captures: usize,
    limited: usize,
    /// Buildings built by a command and by a town event.
    built: [usize; 2],
    cleared: usize,
    /// Town events fired, of them those that gave, took, and named a building standing.
    fired: [usize; 4],
    /// E09 T58a2: towns' market windows opened (TWN-MKT-002), and the answers accepted in them but
    /// their `Leave`.
    windows: usize,
    traded: usize,
    /// E09 T60a: the months started (the Artifact Merchants' redraw, TWN-STK-002), and the towns'
    /// windows opened at a count of 2 or more (TWN-MKT-001), each window's count checked against
    /// [`trades::town_count`].
    months: usize,
    counted: usize,
    /// The sieges in progress: the attacking hero, and whether a visitor defends.
    open: Vec<(HeroId, usize)>,
    /// The battles at a town's entrance decided at their start (E31's quick battle), won by the
    /// attacker and not.
    decided: [usize; 2],
}

impl Besieged {
    /// Counts what `command` did on its way from `before` to `after` (the Capitols the limit took
    /// by the store: since E09 T18b2a `TownChanged` tells every view's change).
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        command: &GameCommand,
        events: &[GameEvent],
    ) {
        let map = before.adventure().map();
        let entrances: Vec<(TilePos, usize)> = map
            .towns()
            .iter()
            .filter_map(|&i| Some((map.objects()[i].entrance(map)?, i)))
            .collect();
        let town_at = |pos: TilePos| entrances.iter().find(|&&(e, _)| e == pos).map(|&(_, i)| i);
        let mut captured = false;
        // E09 T58a2: an answer in a town's market window.
        let window = before
            .market(acting(before))
            .filter(|visit| matches!(visit.place, h3_game::MarketPlace::Town(_)));
        let leave = GameCommand::Answer(Answer::Market(h3_game::MarketAnswer::Leave));
        self.traded += usize::from(window.is_some() && *command != leave);
        count_decided(&mut self.decided, events, |tile| town_at(tile).is_some());
        for event in events {
            match event {
                GameEvent::MarketOpened {
                    place: MarketSeen::Town(_),
                    ..
                } => {
                    self.windows += 1;
                    // E09 T60a: the count's oracle at each window (TWN-MKT-001).
                    let player = acting(after);
                    let view = observe(after, rules, Viewer::Player(player)).decision;
                    if let Some(DecisionView::Market(view)) = view {
                        let count = trades::town_count(rules, after, player);
                        assert_eq!(view.offers.count, count, "{command:?}");
                        self.counted += usize::from(count > 1);
                    }
                }
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::TownCaptured { town, .. },
                    ..
                }) => {
                    self.captures += 1;
                    captured = true;
                    if as_move(command).is_some() {
                        let i = map.town_object(*town).unwrap();
                        self.undefended[usize::from(before.adventure().owner(i).is_some())] += 1;
                    }
                }
                GameEvent::BattleStarted { heroes, tile, .. } if town_at(*tile).is_some() => {
                    let i = town_at(*tile).unwrap();
                    let place = map.towns().iter().position(|&t| t == i).unwrap();
                    let held = before.adventure().town_hero(town_id(place)).map(|h| h.id);
                    let defence = match (heroes[1], held) {
                        (None, _) => 0,
                        (Some(hero), Some(held)) if hero == held => 2,
                        (Some(_), Some(_)) => 3,
                        (Some(_), None) => 1,
                    };
                    self.sieges[defence] += 1;
                    self.open.push((heroes[0].unwrap(), defence));
                }
                GameEvent::MonthStarted {
                    kind: MonthKind::Plague,
                    ..
                } => {
                    self.plagues += 1;
                    self.months += 1;
                }
                GameEvent::MonthStarted { .. } => self.months += 1,
                GameEvent::WeekStarted { .. } => {
                    self.saturated += usize::from((0..map.towns().len()).any(|place| {
                        let town = after.towns().get(town_id(place)).unwrap();
                        town.counts().contains(&h3_towns::MAX_AVAILABLE)
                    }));
                }
                GameEvent::BattleEnded { heroes, result, .. } => {
                    let siege = self.open.iter().position(|&(h, _)| Some(h) == heroes[0]);
                    if let Some(siege) = siege {
                        let (_, visitor) = self.open.swap_remove(siege);
                        let won = matches!(
                            result,
                            BattleResult::Victory(BattleSide::Attacker)
                                | BattleResult::Retreat(BattleSide::Defender)
                                | BattleResult::Surrender(BattleSide::Defender)
                        );
                        if won {
                            self.won[visitor] += 1;
                        } else {
                            self.lost[visitor] += 1;
                        }
                    }
                }
                GameEvent::TownBuilt { event, .. } => self.built[usize::from(event.is_some())] += 1,
                GameEvent::TownEventFired { town, event, .. } => {
                    let statics = before.towns().town_static(*town).unwrap();
                    let fired = &statics.events[usize::from(*event)];
                    let record = before.towns().get(*town).unwrap();
                    let standing = fired.buildings.iter().any(|b| record.built().contains(b));
                    self.fired[0] += 1;
                    self.fired[1] += usize::from(fired.resources.iter().any(|&(_, a)| a > 0));
                    self.fired[2] += usize::from(fired.resources.iter().any(|&(_, a)| a < 0));
                    self.fired[3] += usize::from(standing);
                }
                GameEvent::DayStarted { .. } => {
                    self.cleared += (0..map.towns().len())
                        .filter_map(|place| before.towns().get(town_id(place)))
                        .filter(|town| town.built_today())
                        .count();
                }
                _ => {}
            }
        }
        let merged = events.iter().any(|e| {
            matches!(
                e,
                GameEvent::StackChanged {
                    at: ArmySlot {
                        army: ArmyRef::Garrison(_),
                        ..
                    },
                    ..
                }
            )
        });
        self.merges += usize::from(merged);
        if let GameCommand::Town(TownCommand::Heroes { change, .. }) = *command {
            let row = match change {
                TownHeroChange::Enter => 0,
                TownHeroChange::Leave => 1,
                TownHeroChange::Swap => 2,
            };
            self.rows[row] += 1;
        }
        let part = rules.towns();
        self.limited += (0..map.towns().len())
            .map(town_id)
            .filter(|&t| before.towns().capitol(t, part) && !after.towns().capitol(t, part))
            .count();
        if let Some((hero, _)) = as_move(command)
            && !captured
            && let Some(h) = after.adventure().hero(hero)
            && let Some(i) = town_at(h.pos)
            && before.adventure().owner(i) == Some(h.owner)
            && before
                .adventure()
                .hero(hero)
                .is_some_and(|b| b.pos != h.pos)
        {
            self.entered += 1;
        }
    }
}

/// The plans play towns (E09 T9b1; the town epic's design note §18, exit criterion 5): over a
/// fixed set of cases (proptest's deterministic runner), random play with the towns' runs
/// ([`steps`], [`Step::Town`]) enters own towns, captures undefended ones (neutral and another
/// player's), besieges towns defended by their garrison alone and by a visitor with the garrison
/// merged, and wins and loses both, and the Capitol's limit takes a Capitol, and (E09 T18b2b) its
/// owners build (since E09 T19b by [`Step::Build`]'s runs too) and the day's start clears the
/// marks, and (E09 T19b) the towns' events fire, give, take, build, and skip a building standing,
/// and (E09 T29b) heroes enter, leave and swap at the garrisons ([`visit_town`]), which then
/// defend sieges alone and beside a visitor, and the Plague comes and the counts meet their bound,
/// and (E09 T58a2) the towns' market windows open and trade, (E09 T60a) one at a count of two
/// Marketplaces or more, and months start (the merchants' redraw), so the properties above
/// ([`check_towns`], [`check_timed`], the entrances and the counts' bound
/// in [`check_invariants`], the forks' store and week, the listed builds of
/// [`check_town_builds`]) see each.
#[test]
fn the_plans_capture_and_besiege_towns() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    // More towns than the properties' plans have, so that their games meet each case.
    let towns = (plan(), vec(town(), 3..=6)).prop_map(|(plan, towns)| Plan { towns, ..plan });
    let strategy = (towns, any::<bool>(), any::<u64>(), steps());
    let mut besieged = Besieged::default();
    // E08 T142b: the flights over the hidden tiles changed the games; at 512 cases no siege
    // beside a garrison hero was won any more (3 sieges, 640 cases the first to win one): 768.
    // E24 M6 T9: the listings beside a decision changed them again, as E31's quick battle did where no
    // human fights; at 768 no market opened at a count of two: on until one did, 4 096 at most.
    let mut cases = 0;
    while cases < 768 || (besieged.counted == 0 && cases < 4_096) {
        cases += 1;
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        besieged.towns += state.towns().len();
        besieged.open.clear();
        for step in &steps {
            let legal = options(&state, rules);
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            if apply(&mut state, rules, actor, command.clone(), &mut events).is_ok() {
                unglance(&mut events);
                besieged.count(rules, (&before, &state), &command, &events);
            }
        }
    }
    let b = &besieged;
    eprintln!("{b:?}");
    assert!(b.towns > 0 && b.entered > 0, "{b:?}");
    assert!(b.undefended.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.sieges.iter().all(|&n| n > 0), "{b:?}");
    assert!(
        b.won.iter().all(|&n| n > 0) && b.lost.iter().all(|&n| n > 0),
        "{b:?}"
    );
    assert!(b.merges > 0 && b.limited > 0, "{b:?}");
    assert!(b.captures > b.undefended.iter().sum::<usize>(), "{b:?}");
    assert!(b.built.iter().all(|&n| n > 0) && b.cleared > 0, "{b:?}");
    assert!(b.fired.iter().all(|&n| n > 0), "{b:?}");
    // E09 T29b: the hero moves, and the Plague and the bound met by the towns' counts.
    assert!(b.rows.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.plagues > 0 && b.saturated > 0, "{b:?}");
    // E09 T58a2: the towns' market windows and their trades.
    assert!(b.windows > 0 && b.traded > 0, "{b:?}");
    // E09 T60a: the merchants' redraw and a count of two or more.
    assert!(b.months > 0 && b.counted > 0, "{b:?}");
    // E31's quick battle: sieges decided at their start.
    assert!(b.decided.iter().all(|&n| n > 0), "{b:?}");
}

/// What the plans' games did at the teleporters (E08 T106b1; increment 11's design note §14): the
/// teleporters laid out; the visits by kind (a one-way entrance, a one-way exit, a two-way
/// monolith, a Subterranean Gate, a Whirlpool) and by what they did ([`Jumped`]: nothing, led
/// nowhere, arrived, met, fought); those of a `Revisit` and of a revisit at 0 points; the jumps
/// held after a battle (a battle at the exit won, or a guard's); the battles at an exit lost by
/// the mover; the Whirlpools' losses of a lone stack, of a slot emptied, and the visits of a
/// protected hero.
#[derive(Debug, Default)]
struct Teleported {
    laid: usize,
    visits: [[usize; 5]; 5],
    revisits: usize,
    revisits_at_zero: usize,
    held: usize,
    exit_battles_lost: usize,
    lone_losses: usize,
    emptied: usize,
    protected: usize,
    /// The movers of the battles at an exit in progress.
    at_exits: Vec<HeroId>,
    /// The battles at an exit decided at their start (E31's quick battle), won by the mover and
    /// not.
    decided: [usize; 2],
}

impl Teleported {
    /// Counts what `command` did on its way from `before` to `after`, `visit` its teleporter's
    /// visit as [`check_jumps`] found it.
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        (command, events): (&GameCommand, &[GameEvent]),
        visit: Option<(ObjectKind, Jumped)>,
    ) {
        if let Some((kind, outcome)) = visit {
            let kind = match kind {
                ObjectKind::Monolith {
                    way: h3_adventure::MonolithWay::Entrance,
                    ..
                } => 0,
                ObjectKind::Monolith {
                    way: h3_adventure::MonolithWay::Exit,
                    ..
                } => 1,
                ObjectKind::Monolith { .. } => 2,
                ObjectKind::SubterraneanGate => 3,
                _ => 4,
            };
            self.visits[kind][outcome as usize] += 1;
            if let GameCommand::Adventure(AdventureCommand::Revisit { hero }) = *command {
                self.revisits += 1;
                let points = before.adventure().hero(hero).map(|h| h.movement);
                self.revisits_at_zero += usize::from(points == Some(0));
            }
            if kind == 4 {
                let hero = match *command {
                    GameCommand::Adventure(AdventureCommand::Revisit { hero }) => Some(hero),
                    _ => as_move(command).map(|(hero, _)| hero),
                };
                let details = hero.and_then(|hero| before.hero(hero));
                let protected =
                    details.is_some_and(|d| h3_heroes::whirlpool_protection(d, rules.core()));
                self.protected += usize::from(protected);
            }
            count_decided(&mut self.decided, events, |_| outcome == Jumped::Fought);
            if outcome == Jumped::Fought && decided_battles(events).is_empty() {
                self.at_exits.extend(as_move(command).map(|(hero, _)| hero));
                if let GameCommand::Adventure(AdventureCommand::Revisit { hero }) = *command {
                    self.at_exits.push(hero);
                }
            }
        }
        for event in events {
            match *event {
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::HeroTeleported { hero, .. },
                    ..
                }) if as_move(command).is_none()
                    && !matches!(
                        command,
                        GameCommand::Adventure(AdventureCommand::Revisit { .. })
                    ) =>
                {
                    self.held += 1;
                    self.at_exits.retain(|&h| h != hero);
                }
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::WhirlpoolLoss { hero, slot, .. },
                    ..
                }) => {
                    // A lone stack keeps one at least: its slot stays, alone.
                    let army = after.adventure().hero(hero).map(|h| &h.army);
                    let lone = |a: &Vec<h3_contracts::ArmyStack>| {
                        a.len() == 1 && a.iter().any(|s| s.slot == slot)
                    };
                    self.lone_losses += usize::from(army.is_some_and(lone));
                    self.emptied +=
                        usize::from(army.is_some_and(|a| a.iter().all(|s| s.slot != slot)));
                }
                GameEvent::BattleEnded { heroes, .. } => {
                    for hero in heroes.into_iter().flatten() {
                        let lost =
                            self.at_exits.contains(&hero) && after.adventure().hero(hero).is_none();
                        self.exit_battles_lost += usize::from(lost);
                    }
                }
                _ => {}
            }
        }
    }
}

/// The jump plans (E08 T106b1): a plan with teleporters, in half of them every other hero wearing
/// the Sea Captain's Hat (HER-ADV-009: no Whirlpool takes its troops), the profile (strict or not),
/// the seed and up to 199 steps, mostly [`Step::Jump`]s with ends of turn among them (so that a
/// hero stays on an exit while the other players play) and [`Step::Legal`]s; what
/// [`the_plans_jump_through_teleporters`] counts, over proptest's deterministic runner.
fn jump_plans() -> impl Strategy<Value = (Plan, bool, u64, Vec<Step>)> {
    let steps = vec(
        prop_oneof![
            8 => any::<u16>().prop_map(Step::Jump),
            1 => any::<u16>().prop_map(Step::Legal),
            1 => Just(Step::EndTurn),
        ],
        0..200,
    );
    let plan = plan().prop_filter("teleporters", |plan| !plan.teleporters.is_empty());
    let plan = (plan, any::<bool>()).prop_map(|(mut plan, hats)| {
        if hats {
            let heroes = plan.heroes.len();
            plan.kits
                .resize_with(plan.kits.len().max(heroes), Kit::default);
            for kit in plan.kits.iter_mut().step_by(2) {
                kit.worn.push(SEAFARERS[1].0);
            }
        }
        plan
    });
    (plan, any::<bool>(), any::<u64>(), steps)
}

/// The plans jump (E08 T106b1; increment 11's design note §14, exit criteria): over a fixed set of
/// cases (proptest's deterministic runner), random play with the jumps' steps ([`jump_plans`],
/// [`Step::Jump`]) visits every kind of teleporter and meets each of its outcomes (a one-way and a
/// two-way monolith's and a Whirlpool's jump, nothing without a candidate; an exit's and an
/// unpaired gate's "leads nowhere"; a gate's jump, meeting and battle; a battle at a monolith's
/// exit), revisits them, at 0 points too, wins battles at an exit (the jump held) and loses some,
/// and takes the Whirlpools' losses (a lone stack's, a slot emptied) and spares a protected hero,
/// so that the properties' checks ([`check_jumps`], [`check_whirlpool_losses`], [`check_channels`],
/// the map's invariants in [`check_invariants`], the jumps in [`check_legal`]) see each.
// covers: ADV-TEL-003, ADV-TEL-004, ADV-TEL-005, ADV-TEL-006, ADV-TEL-007, ADV-TEL-008
#[test]
fn the_plans_jump_through_teleporters() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = jump_plans();
    let mut teleported = Teleported::default();
    // 512 cases since E09 T19b (256 before), whose plans' town events moved the draws: the first
    // 256 met no battle at a Whirlpool's exit; 768 since E08 T116b1, whose garrisons moved them
    // again (512 met none); 1 280 since E31 T5h, whose computers' kinds (GAM-SET-005) and
    // movement bonus (ADV-MOV-014) moved them again (the first battle at a Whirlpool's exit in
    // the 1 033rd case).
    for _ in 0..1280 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let m = lay_out(&plan);
        let mut state = start_on(&m, rules, seed);
        teleported.laid += check_channels(&m, &state).unwrap();
        teleported.at_exits.clear();
        let channels = state.adventure().map().channels().clone();
        for step in &steps {
            let legal = options(&state, rules);
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            if apply(&mut state, rules, actor, command.clone(), &mut events).is_ok() {
                unglance(&mut events);
                let player = player_of(&before, actor);
                let visit = check_jumps(
                    rules,
                    (&before, &state),
                    (player, &command),
                    &events,
                    &channels,
                )
                .unwrap();
                teleported.count(rules, (&before, &state), (&command, &events), visit);
            }
        }
    }
    let t = &teleported;
    eprintln!("{t:?}");
    let [nothing, nowhere, arrived, met, fought] = [0, 1, 2, 3, 4];
    let [entrance, exit, two_way, gate, whirlpool] = t.visits;
    assert!(t.laid > 0, "{t:?}");
    assert!(
        [nothing, arrived, fought].iter().all(|&o| entrance[o] > 0),
        "{t:?}"
    );
    assert!(exit[nowhere] > 0, "{t:?}");
    assert!(
        [nothing, arrived, fought].iter().all(|&o| two_way[o] > 0),
        "{t:?}"
    );
    assert!(
        [nowhere, arrived, met, fought].iter().all(|&o| gate[o] > 0),
        "{t:?}"
    );
    assert!(
        [nothing, arrived, fought].iter().all(|&o| whirlpool[o] > 0),
        "{t:?}"
    );
    assert!(t.revisits > 0 && t.revisits_at_zero > 0, "{t:?}");
    assert!(t.held > 0 && t.exit_battles_lost > 0, "{t:?}");
    assert!(t.decided.iter().all(|&n| n > 0), "{t:?}");
    assert!(
        t.lone_losses > 0 && t.emptied > 0 && t.protected > 0,
        "{t:?}"
    );
}

/// The garrisons' kinds by the order of [`GARRISONS`] (E08 T116b1): the horizontal garrison, its
/// anti-magic twin, AB's vertical one and its anti-magic twin; none for another type.
fn garrison_kind(rules: &GameRuleset, object_type: Option<ObjectTypeId>) -> Option<usize> {
    let keys = [
        "base:garrison",
        "base:anti_magic_garrison",
        "ab:garrison_vertical",
        "ab:anti_magic_garrison_vertical",
    ];
    let part = rules.adventure();
    keys.iter()
        .position(|key| part.object_type_by_key(key) == object_type)
}

/// What the garrison plans played (E08 T116b1; increment 12's design note §16): the garrisons laid
/// out by kind ([`garrison_kind`]); their visits by kind and outcome (an exchange of the visitor's
/// own, an empty one's capture, a battle); the steps that crossed an own garrison's entrance on a
/// move's way; the battles against a garrison that ended, by its owner (owned, neutral) and result
/// (won by the visitor, lost or fled, a draw); the battles started without magic (a garrison's on
/// an anti-magic entrance, a hero's attacked standing on one); the exchanges opened after a won
/// battle; the exchanges' army commands accepted (a stack into a removable garrison, out of one,
/// into a non-removable one) and refused (`NotOwn`, `OnlyEmpty`, another refusal); the revisits
/// of a garrison; the exchanges closed.
#[derive(Debug, Default)]
struct Garrisoned {
    laid: [usize; 4],
    visits: [[usize; 3]; 4],
    crossed: usize,
    battles: [[usize; 3]; 2],
    anti_magic: [usize; 2],
    after_battle: usize,
    accepted: [usize; 3],
    refused: [usize; 3],
    revisits: usize,
    closed: usize,
    /// The battles on a garrison's entrance decided at their start (E31's quick battle), won by
    /// the attacker and not.
    decided: [usize; 2],
}

impl Garrisoned {
    /// Counts what `command` of `player` did on its way from `before` to `after` (`result` its
    /// answer, `events` its events).
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        (player, command): (PlayerId, &GameCommand),
        (result, events): (&Result<(), GameCommandError>, &[GameEvent]),
    ) {
        let (b, part) = (before.adventure(), rules.adventure());
        let named = match command {
            GameCommand::Manage(Manage::Army(army)) => named(army),
            _ => Vec::new(),
        };
        let garrison = named
            .contains(&ArmyRef::MapGarrison)
            .then(|| before.exchange(player).map(|open| open.garrison as usize))
            .flatten();
        let Ok(()) = result else {
            if let (Some(_), Err(error)) = (garrison, result) {
                let refused = match error {
                    GameCommandError::Manage(h3_game::ManageError::Army(
                        h3_adventure::ArmyCommandError::NotOwn,
                    )) => 0,
                    GameCommandError::Manage(h3_game::ManageError::Army(
                        h3_adventure::ArmyCommandError::OnlyEmpty,
                    )) => 1,
                    _ => 2,
                };
                self.refused[refused] += 1;
            }
            return;
        };
        if let (Some(index), GameCommand::Manage(Manage::Army(army))) = (garrison, command) {
            let removable = b.garrison_removable(index) == Some(true);
            if let ArmyCommand::Move { from, to } | ArmyCommand::Split { from, to, .. } = *army {
                match (from.army, to.army) {
                    (ArmyRef::Hero(_), ArmyRef::MapGarrison) if removable => {
                        self.accepted[0] += 1;
                    }
                    (ArmyRef::Hero(_), ArmyRef::MapGarrison) => self.accepted[2] += 1,
                    (ArmyRef::MapGarrison, ArmyRef::Hero(_)) => self.accepted[1] += 1,
                    _ => {}
                }
            }
        }
        count_decided(&mut self.decided, events, |tile| {
            garrison_entered(before, rules, tile).is_some()
        });
        // The visit: a move's end or a revisit's tile.
        let visited = match command {
            GameCommand::Adventure(AdventureCommand::MoveHero { path, .. }) => path.last().copied(),
            GameCommand::Adventure(AdventureCommand::Revisit { hero }) => {
                b.hero(*hero).map(|h| h.pos)
            }
            _ => None,
        };
        let entered = visited.and_then(|tile| garrison_entered(before, rules, tile));
        if let Some(index) = entered {
            let kind = garrison_kind(rules, b.object(index).and_then(|o| o.object_type));
            let flagged = events.iter().any(|e| {
                matches!(
                    e,
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::ObjectFlagged { .. },
                        ..
                    })
                )
            });
            let opened = events
                .iter()
                .any(|e| matches!(e, GameEvent::ExchangeOpened { .. }));
            let fought = events.iter().any(|e| {
                matches!(
                    e,
                    GameEvent::BattleStarted {
                        heroes: [_, None],
                        ..
                    }
                )
            });
            let outcome = if fought {
                Some(2)
            } else if opened {
                Some(usize::from(flagged))
            } else {
                None
            };
            if let (Some(kind), Some(outcome)) = (kind, outcome) {
                self.visits[kind][outcome] += 1;
            }
            if matches!(
                command,
                GameCommand::Adventure(AdventureCommand::Revisit { .. })
            ) {
                self.revisits += 1;
            }
        }
        // The crossings: a step off an own garrison's entrance the move did not start on.
        if let Some((hero, _)) = as_move(command) {
            let start = b.hero(hero).map(|h| h.pos);
            self.crossed += events
                .iter()
                .filter(|e| match **e {
                    GameEvent::Adventure(AdventureEvent {
                        kind:
                            AdventureEventKind::HeroStepped {
                                hero: h,
                                from: Some(from),
                                ..
                            },
                        ..
                    }) => {
                        h == hero
                            && Some(from) != start
                            && garrison_entered(before, rules, from)
                                .is_some_and(|i| b.owner(i) == Some(player))
                    }
                    _ => false,
                })
                .count();
        }
        for e in events {
            match *e {
                GameEvent::BattleStarted { heroes, tile, .. } => {
                    let anti_magic = garrison_entered(before, rules, tile).is_some_and(|i| {
                        let ty = b.object(i).and_then(|o| o.object_type);
                        let kind = ty.and_then(|ty| part.object_type(ty));
                        kind.is_some_and(|t| {
                            matches!(t.kind, ObjectKind::Garrison { anti_magic: true })
                        })
                    });
                    if anti_magic {
                        self.anti_magic[usize::from(heroes[1].is_some())] += 1;
                    }
                }
                GameEvent::BattleEnded {
                    heroes: [Some(attacker), None],
                    result,
                    ..
                } => {
                    let Some(owner) = b.hero(attacker).map(|h| h.owner) else {
                        continue;
                    };
                    let Some(tile) = before.battle(owner).map(OpenBattle::tile) else {
                        continue;
                    };
                    if let Some(index) = garrison_entered(before, rules, tile) {
                        let result = match result.winner() {
                            Some(BattleSide::Attacker) => 0,
                            _ if result == BattleResult::Draw => 2,
                            _ => 1,
                        };
                        self.battles[usize::from(b.owner(index).is_none())][result] += 1;
                    }
                }
                GameEvent::ExchangeOpened { .. } if !ended(events).is_empty() => {
                    self.after_battle += 1;
                }
                GameEvent::DecisionClosed { player: p }
                    if before.exchange(p).is_some() && after.exchange(p).is_none() =>
                {
                    self.closed += 1;
                }
                _ => {}
            }
        }
    }
}

/// The garrison plans (E08 T116b1): a plan with two to four garrisons in place of its own, the
/// profile (strict or not), the seed and up to 199 steps, mostly [`Step::Exchange`]s with ends of
/// turn among them (so that the other players' heroes come by) and [`Step::Legal`]s; what
/// [`the_plans_cross_fight_and_exchange_at_garrisons`] counts, over proptest's deterministic
/// runner.
fn garrison_plans() -> impl Strategy<Value = (Plan, bool, u64, Vec<Step>)> {
    let steps = vec(
        prop_oneof![
            8 => any::<u16>().prop_map(Step::Exchange),
            1 => any::<u16>().prop_map(Step::Legal),
            1 => Just(Step::EndTurn),
        ],
        0..200,
    );
    let plan = (
        plan(),
        garrisons().prop_filter("garrisons", |g| g.len() > 1),
    )
        .prop_map(|(plan, garrisons)| Plan { garrisons, ..plan });
    (plan, any::<bool>(), any::<u64>(), steps)
}

/// The plans cross, fight and exchange at garrisons (E08 T116b1; increment 12's design note §16,
/// exit criteria 2 to 5): over a fixed set of 512 cases (proptest's deterministic runner; the
/// thinnest counts, the crossings and the `OnlyEmpty` refusals, are single digits at 256), with
/// the oracles the garrisons meet after every command (below), random play
/// with the garrisons' steps ([`garrison_plans`], [`Step::Exchange`]) visits every kind of map
/// garrison and meets each of its outcomes (its own's exchange, an empty one's capture, a battle),
/// crosses its own garrisons on a move's way, wins and loses battles against owned and neutral
/// garrisons (without magic on an anti-magic one), opens the exchange after a win, revisits them,
/// and plays the exchange's army commands both ways, into a non-removable garrison too, and its
/// refusals by the one owner rule, so that the properties' checks ([`check_garrisons`],
/// [`check_garrison_battle_end`], the exchange in [`check_decisions`], [`check_management`],
/// [`check_inverse`] and [`check_legal`]) see each.
// covers: ADV-GAR-002, ADV-GAR-003, ADV-GAR-004, ADV-GAR-005, GAM-DEC-009
#[test]
fn the_plans_cross_fight_and_exchange_at_garrisons() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = garrison_plans();
    let mut garrisoned = Garrisoned::default();
    for _ in 0..512 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for index in garrisons_of(&state, rules) {
            let ty = state.adventure().object(index).and_then(|o| o.object_type);
            garrisoned.laid[garrison_kind(rules, ty).unwrap()] += 1;
        }
        for (i, step) in steps.iter().enumerate() {
            check_invariants(rules, &state).unwrap();
            let legal = options(&state, rules);
            // The listing's oracle probes every listed command: on every fourth step.
            if i % 4 == 0 {
                let reaches = reaches(&state, rules);
                check_legal(&state, rules, &legal, &reaches).unwrap();
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            let player = player_of(&before, actor);
            // The oracles the garrisons meet, after every accepted command.
            if result.is_ok() {
                let after = (&before, &state);
                check_garrisons(rules, after, (player, &command), &events).unwrap();
                check_decisions(rules, after, player, &events).unwrap();
                check_isolation(&before, &state, player, &events).unwrap();
                check_conservation(rules, after, &command, &events).unwrap();
                if let GameCommand::Manage(manage) = &command {
                    check_management(rules, after, player, manage, &events).unwrap();
                    check_inverse(rules, after, player, manage).unwrap();
                }
            } else {
                assert_eq!(state, before);
            }
            garrisoned.count(
                rules,
                (&before, &state),
                (player, &command),
                (&result, &events),
            );
        }
    }
    let g = &garrisoned;
    eprintln!("{g:?}");
    assert!(g.laid.iter().all(|&n| n > 0), "{g:?}");
    assert!(
        g.visits.iter().all(|kind| kind.iter().all(|&n| n > 0)),
        "{g:?}"
    );
    assert!(g.crossed > 0 && g.revisits > 0 && g.closed > 0, "{g:?}");
    assert!(
        g.battles.iter().all(|owner| owner[0] > 0 && owner[1] > 0),
        "{g:?}"
    );
    assert!(g.anti_magic[0] > 0 && g.after_battle > 0, "{g:?}");
    assert!(g.accepted.iter().all(|&n| n > 0), "{g:?}");
    assert!(g.refused.iter().all(|&n| n > 0), "{g:?}");
    assert!(g.decided.iter().all(|&n| n > 0), "{g:?}");
}

/// What the bonus plans played (E08 T116b2; increment 12's design note §16): the bonus visitables
/// laid out by kind ([`bonus_kind`]); their visits by kind, those that gave something (a mark, the
/// movement, the spell points, an upgrade, a loss) and those told as nothing; the nothings by why
/// (`Visited`, `Full`, `Emptied`); the revisits of a bonus visitable; the Fountains of Fortune's
/// lucks by value (−1, +1, +2, +3); the `bonus` kinds' gains on an odd weekday, an even one and
/// day 7; the Sirens' losses by slot and the lone creatures they kept; the Stables' upgrades by
/// slot; the heroes whose once-marks a battle's end cleared, the Sirens' marks such an end kept
/// (`strict-fixed`) and cleared (`faithful`); the Magic Wells' and the Stables' marks dropped at
/// the day's and the week's steps; the kind marks learnt.
#[derive(Debug, Default)]
struct Bonused {
    laid: [usize; 15],
    visits: [[usize; 2]; 15],
    nothing: [usize; 3],
    revisits: usize,
    fortunes: [usize; 4],
    weekdays: [usize; 3],
    sirens: [usize; 2],
    upgraded: usize,
    cleared: usize,
    sirens_after_battle: [usize; 2],
    dropped: [usize; 2],
    learnt: usize,
}

impl Bonused {
    /// Counts what `command` did on its way from `before` to `after` (`events` its events, an
    /// accepted command's).
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        command: &GameCommand,
        events: &[GameEvent],
    ) {
        let (b, a, part) = (before.adventure(), after.adventure(), rules.adventure());
        for e in events {
            let GameEvent::Adventure(AdventureEvent { kind, .. }) = e else {
                continue;
            };
            match *kind {
                AdventureEventKind::NothingGained { why, .. } => {
                    self.nothing[match why {
                        NothingWhy::Visited => 0,
                        NothingWhy::Full => 1,
                        NothingWhy::Emptied => 2,
                        // A gift's, no bonus visitable's (ADV-TCH-001, E24 L5).
                        NothingWhy::Refused => continue,
                    }] += 1;
                }
                AdventureEventKind::SirensLoss { .. } => self.sirens[0] += 1,
                AdventureEventKind::CreaturesUpgraded { .. } => self.upgraded += 1,
                AdventureEventKind::KindKnown { .. } => self.learnt += 1,
                _ => {}
            }
        }
        let visit = bonus_visited(rules, before, command, events);
        if let Some((hero, named, _)) = visit {
            let kind = bonus_kind(rules, Some(named.0)).unwrap();
            let nothing = events.iter().any(|e| {
                matches!(
                    *e,
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::NothingGained { hero: h, object_type, anchor, .. },
                        ..
                    }) if (h, object_type, anchor) == (hero, named.0, named.1)
                )
            });
            self.visits[kind][usize::from(nothing)] += 1;
            if matches!(
                command,
                GameCommand::Adventure(AdventureCommand::Revisit { .. })
            ) {
                self.revisits += 1;
            }
            if let (Some(then), Some(now)) = (b.hero(hero), a.hero(hero)) {
                let ty = part.object_type(named.0).map(|t| &t.kind);
                let joined = (a.visit_marks(hero).bonuses().once.iter())
                    .find(|bonus| !b.visit_marks(hero).bonuses().once.contains(bonus))
                    .copied();
                match (ty, joined) {
                    (Some(ObjectKind::FountainOfFortune { .. }), Some(bonus)) => {
                        if let Some(at) = [-1, 1, 2, 3].iter().position(|&v| v == bonus.luck) {
                            self.fortunes[at] += 1;
                        }
                    }
                    (Some(ObjectKind::Bonus { .. }), Some(_)) => {
                        let day = before.weekday(rules).get();
                        self.weekdays[if day == 7 {
                            2
                        } else {
                            usize::from(day % 2 == 0)
                        }] += 1;
                    }
                    (Some(ObjectKind::Sirens { .. }), Some(_)) => {
                        let lone = then.army.iter().filter(|s| s.count == 1);
                        self.sirens[1] += lone.filter(|s| now.army.contains(s)).count();
                    }
                    _ => {}
                }
            }
        }
        // The battles' ends and the steps' drops.
        let fought: Vec<HeroId> = ended(events)
            .iter()
            .flat_map(|(heroes, _)| heroes.iter().flatten().copied())
            .collect();
        let new_day = after.day() > before.day();
        let new_week = new_day && after.weekday(rules).get() == 1;
        let sirens: Vec<u8> = (part.object_types().iter())
            .filter_map(|ty| match ty.kind {
                ObjectKind::Sirens { mark, .. } => Some(mark),
                _ => None,
            })
            .collect();
        let quirk = rules.core().quirks().is_enabled(SIRENS_AGAIN_AFTER_BATTLE);
        for hero in b.heroes() {
            let (was, is) = (b.visit_marks(hero.id), a.visit_marks(hero.id));
            if a.hero(hero.id).is_none() {
                continue;
            }
            if fought.contains(&hero.id) && !was.bonuses().is_empty() {
                self.cleared += 1;
                let held = |marks: &h3_adventure::VisitMarks| {
                    sirens.iter().any(|&m| marks.bonuses().has_mark(m))
                };
                if held(was) {
                    self.sirens_after_battle[usize::from(quirk)] += usize::from(held(is) != quirk);
                }
            }
            let lifetime =
                |ty: &ObjectTypeId| part.object_type(*ty).and_then(|t| t.kind.timed_mark());
            for ty in was.timed().iter().filter(|ty| !is.timed().contains(ty)) {
                match lifetime(ty) {
                    Some(MarkLifetime::Day) if new_day => self.dropped[0] += 1,
                    Some(MarkLifetime::Week) if new_week => self.dropped[1] += 1,
                    _ => {}
                }
            }
        }
    }
}

/// Plans with bonus visitables (E08 T116b2), each with three or more, one of the sea's among them
/// at least (on its strait), with the profile (strict or not), the seed and up to 199 steps,
/// mostly [`Step::Bonus`]es with ends of turn and [`Step::Legal`]s among them (so that days and a
/// week pass and other heroes come by); what [`the_plans_visit_the_bonus_visitables`] counts, over
/// proptest's deterministic runner.
fn bonus_plans() -> impl Strategy<Value = (Plan, bool, u64, Vec<Step>)> {
    let steps = vec(
        prop_oneof![
            8 => any::<u16>().prop_map(Step::Bonus),
            1 => any::<u16>().prop_map(Step::Legal),
            2 => Just(Step::EndTurn),
        ],
        0..200,
    );
    let sea = |&(_, o): &(Spot, usize)| BONUS_OBJECTS[BONUSES_ON_LAND..].contains(&o);
    let plan = plan().prop_filter("bonus visitables", move |p| {
        p.bonuses.len() > 2 && p.bonuses.iter().any(sea)
    });
    (plan, any::<bool>(), any::<u64>(), steps)
}

/// The plans visit the bonus visitables (E08 T116b2; increment 12's design note §16, exit
/// criteria 6 to 8): over a fixed set of cases (proptest's deterministic runner), with the
/// oracles the bonus visitables meet after every command (below), random play with the bonus
/// steps ([`bonus_plans`], [`Step::Bonus`]) lays out and visits each of the fifteen, entered and
/// from a boat, and meets each outcome: a mark and its gain, nothing for a held mark, a full hero
/// or an emptied Spring; revisits; each Fountain of Fortune's value; the Idol's and the Temple's
/// days; the Sirens' losses and a lone creature kept; the Stables' upgrades; the battles' ends
/// clearing the once-marks, the Sirens' kept under `strict-fixed` and cleared under `faithful`;
/// the day's and the week's drops; the kind marks, so that the properties' checks
/// ([`check_bonuses`], the visits in [`landing`], [`check_conservation`], [`check_revisits`] and
/// [`check_legal`]) see each.
// covers: ADV-BON-002, ADV-BON-003, ADV-BON-004, ADV-BON-005, ADV-BON-006, ADV-BON-007
// covers: ADV-BON-008, ADV-BON-009
#[test]
fn the_plans_visit_the_bonus_visitables() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = bonus_plans();
    let mut bonused = Bonused::default();
    for _ in 0..512 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for index in bonuses_of(&state, rules) {
            let ty = state.adventure().object(index).and_then(|o| o.object_type);
            bonused.laid[bonus_kind(rules, ty).unwrap()] += 1;
        }
        for (i, step) in steps.iter().enumerate() {
            check_invariants(rules, &state).unwrap();
            let legal = options(&state, rules);
            // The listing's oracle probes every listed command: on every fourth step.
            if i % 4 == 0 {
                let reaches = reaches(&state, rules);
                check_legal(&state, rules, &legal, &reaches).unwrap();
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            let player = player_of(&before, actor);
            // The oracles the bonus visitables meet, after every accepted command.
            if result.is_ok() {
                let after = (&before, &state);
                if let Some((hero, path)) = as_move(&command) {
                    let start = before.adventure().hero(hero).unwrap().pos;
                    landing(&before, start, path, &events).unwrap();
                }
                check_bonuses(rules, after, &command, &events).unwrap();
                check_decisions(rules, after, player, &events).unwrap();
                check_isolation(&before, &state, player, &events).unwrap();
                check_conservation(rules, after, &command, &events).unwrap();
                bonused.count(rules, after, &command, &events);
            } else {
                assert_eq!(state, before);
            }
        }
    }
    let b = &bonused;
    eprintln!("{b:?}");
    assert!(b.laid.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.visits.iter().all(|kind| kind[0] > 0), "{b:?}");
    assert!(b.nothing.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.revisits > 0 && b.upgraded > 0 && b.learnt > 0, "{b:?}");
    assert!(b.fortunes.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.weekdays.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.sirens.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.cleared > 0 && b.dropped.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.sirens_after_battle.iter().all(|&n| n > 0), "{b:?}");
}

/// What [`the_plans_visit_and_fight_the_banks`] counts (E08 T125b2a): the creature banks laid out,
/// by kind; their questions asked, by kind, and answered (accepted, declined); the visits of the
/// Shipwreck from the coast and of the sea's banks from a boat; the revisits of a bank; the hints
/// told at a mark and changed at a battle's end; the bank battles started (on the deck among
/// them) and ended (won, lost or retreated, a draw); the loots (by a battle's command, after the
/// winner's level-up, by a yes without guards standing) and their creatures (joined, held in the
/// army dialog) and artifacts; the looted banks found looted (a search's once-bonus given, a
/// mark already held).
#[derive(Debug, Default)]
struct Banked {
    laid: [usize; 11],
    asked: [usize; 11],
    answered: [usize; 2],
    coast: usize,
    afloat: usize,
    revisits: usize,
    hints: [usize; 2],
    battles: [usize; 2],
    results: [usize; 3],
    loots: [usize; 3],
    creatures: [usize; 2],
    artifacts: usize,
    looted: [usize; 2],
    /// The bank battles decided at their start (E31's quick battle), won by the attacker and not:
    /// [`Self::results`] counts the fought ones.
    decided: [usize; 2],
}

/// The pack keys of the creature banks' types, in [`BANK_OBJECTS`]' order (E08 T125b2a).
const BANK_KEYS: [&str; 11] = [
    "base:cyclops_stockpile",
    "base:dwarven_treasury",
    "base:griffin_conservatory",
    "base:imp_cache",
    "base:medusa_stores",
    "base:naga_bank",
    "base:dragon_fly_hive",
    "base:crypt",
    "base:dragon_utopia",
    "base:derelict_ship",
    "base:shipwreck",
];

/// The place in [`BANK_OBJECTS`] of the creature bank of type `object_type` (E08 T125b2a), by its
/// key ([`BANK_KEYS`]).
fn bank_place(rules: &GameRuleset, object_type: Option<ObjectTypeId>) -> Option<usize> {
    let part = rules.adventure();
    let object_type = object_type?;
    BANK_KEYS
        .iter()
        .position(|key| part.object_type_by_key(key) == Some(object_type))
}

impl Banked {
    /// Counts what `command` of `player` did on its way from `before` to `after` (`events` its
    /// events, an accepted command's).
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        (player, command): (PlayerId, &GameCommand),
        events: &[GameEvent],
    ) {
        let (b, a) = (before.adventure(), after.adventure());
        let bank = |object_type: ObjectTypeId, anchor: TilePos| {
            let index = object_index(before, object_type, anchor)?;
            bank_kind(before, rules, index).map(|kind| (index, kind))
        };
        for e in events {
            match *e {
                GameEvent::OfferOpened {
                    hero,
                    object_type,
                    anchor,
                    ..
                } if bank(object_type, anchor).is_some() => {
                    self.asked[bank_place(rules, Some(object_type)).unwrap()] += 1;
                    let (index, kind) = bank(object_type, anchor).unwrap();
                    if let (Some(then), Some(now)) = (b.hero(hero), a.hero(hero)) {
                        if then.boat.is_some() && kind.deck {
                            self.afloat += 1;
                        }
                        if kind.coast
                            && now.boat.is_none()
                            && visited_at(after, now.pos) != Some(index)
                        {
                            self.coast += 1;
                        }
                    }
                    if matches!(
                        command,
                        GameCommand::Adventure(AdventureCommand::Revisit { .. })
                    ) {
                        self.revisits += 1;
                    }
                }
                GameEvent::OfferAnswered {
                    object_type,
                    anchor,
                    accepted,
                    ..
                } if bank(object_type, anchor).is_some() => {
                    self.answered[usize::from(!accepted)] += 1;
                    let (index, _) = bank(object_type, anchor).unwrap();
                    if accepted && b.is_emptied(index) {
                        let hero = before.decision(player).map(|o| o.hero).unwrap();
                        let marks =
                            |s: &GameState| s.adventure().visit_marks(hero).bonuses().once.len();
                        self.looted[usize::from(marks(after) == marks(before))] += 1;
                    }
                }
                GameEvent::Adventure(AdventureEvent {
                    kind:
                        AdventureEventKind::GuardsChanged {
                            object_type,
                            anchor,
                            ..
                        },
                    ..
                }) if bank(object_type, anchor).is_some() => {
                    let battle = events
                        .iter()
                        .any(|e| matches!(e, GameEvent::BattleEnded { .. }));
                    self.hints[usize::from(battle)] += 1;
                }
                GameEvent::BattleStarted { heroes, tile, .. }
                    if heroes[BattleSide::Defender.index()].is_none() =>
                {
                    if let Some((_, kind)) = bank_at(before, rules, tile) {
                        self.battles[usize::from(kind.deck)] += 1;
                    }
                }
                _ => {}
            }
        }
        count_decided(&mut self.decided, events, |tile| {
            bank_at(before, rules, tile).is_some()
        });
        if let Some((heroes, result)) = ended(events).first().copied()
            && heroes[BattleSide::Defender.index()].is_none()
            && let Some(battle) = before.battle(player)
            && bank_at(before, rules, battle.tile()).is_some()
        {
            self.results[match result {
                BattleResult::Victory(BattleSide::Attacker) => 0,
                BattleResult::Draw => 2,
                _ => 1,
            }] += 1;
        }
        if let Some((_, level, artifacts)) = bank_looted(rules, (before, after)) {
            let way = if !ended(events).is_empty() {
                0
            } else if matches!(command, GameCommand::Answer(Answer::LevelUp(_))) {
                1
            } else {
                2
            };
            self.loots[way] += 1;
            if level.creature.is_some() {
                let held = events
                    .iter()
                    .any(|e| matches!(e, GameEvent::ArmyDialogOpened { .. }));
                self.creatures[usize::from(held)] += 1;
            }
            self.artifacts += artifacts.len();
        }
    }
}

/// Plans with creature banks (E08 T125b2a), each with two or more, one of the sea's among them at
/// least (on its strait), with the profile (strict or not), the seed and up to 299 steps, mostly
/// [`Step::Bank`]s with ends of turn and [`Step::Legal`]s among them; what
/// [`the_plans_visit_and_fight_the_banks`] counts, over proptest's deterministic runner.
fn bank_plans() -> impl Strategy<Value = (Plan, bool, u64, Vec<Step>)> {
    let steps = vec(
        prop_oneof![
            12 => any::<u16>().prop_map(Step::Bank),
            1 => any::<u16>().prop_map(Step::Legal),
            1 => Just(Step::EndTurn),
        ],
        0..300,
    );
    let sea = |&(_, o): &(Spot, usize)| BANK_OBJECTS[BANKS_ON_LAND..].contains(&o);
    let plan = plan().prop_filter("creature banks", move |p| {
        p.banks.len() > 1 && p.banks.iter().any(sea)
    });
    (plan, any::<bool>(), any::<u64>(), steps)
}

/// The plans visit and fight the creature banks (E08 T125b2a; increment 13's design note §17, exit
/// criteria 3 to 6): over a fixed set of cases (proptest's deterministic runner), with the oracles
/// the banks meet after every command (below), random play with the bank steps ([`bank_plans`],
/// [`Step::Bank`]) lays out and asks each of the eleven, entered and from a boat, the Shipwreck
/// from the coast too, and meets each outcome: a question accepted and declined; a revisit; the
/// hint told at a mark and changed by a battle's end; bank battles on land and on the deck, won and
/// lost; the reward after a battle and after the winner's level-up, its creature joined and held
/// in the army dialog, its artifacts; a looted search's once-bonus and a mark already held, so that
/// the properties' checks ([`check_banks`], [`check_bank_answer`], [`check_bank_battle_end`], the
/// visits in [`landing`] and [`check_sea_move`], [`check_decisions`], [`check_conservation`])
/// see each.
// covers: ADV-BNK-002, ADV-BNK-003, ADV-BNK-004, ADV-BNK-005, HER-ADV-008, GAM-DEC-007
// covers: ADV-BNK-006, ADV-MOV-009, ADV-SEA-002, ADV-TEL-008, GAM-BAT-001
// covers: BAT-SET-001, BAT-TAC-001, BAT-GEO-004, BAT-WAR-001
#[test]
fn the_plans_visit_and_fight_the_banks() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = bank_plans();
    let mut banked = Banked::default();
    for _ in 0..512 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for index in banks_of(&state, rules) {
            let ty = state.adventure().object(index).and_then(|o| o.object_type);
            banked.laid[bank_place(rules, ty).unwrap()] += 1;
        }
        for (i, step) in steps.iter().enumerate() {
            check_invariants(rules, &state).unwrap();
            let legal = options(&state, rules);
            // The listing's oracle probes every listed command: on every fourth step.
            if i % 4 == 0 {
                let reaches = reaches(&state, rules);
                check_legal(&state, rules, &legal, &reaches).unwrap();
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            let player = player_of(&before, actor);
            // The oracles the creature banks meet, after every accepted command.
            if result.is_ok() {
                let after = (&before, &state);
                if let Some((hero, path)) = as_move(&command) {
                    let start = before.adventure().hero(hero).unwrap().pos;
                    landing(&before, start, path, &events).unwrap();
                    check_sea_move(rules, after, hero, path, &events).unwrap();
                }
                check_banks(rules, after, (player, &command), &events).unwrap();
                check_bonuses(rules, after, &command, &events).unwrap();
                check_decisions(rules, after, player, &events).unwrap();
                check_isolation(&before, &state, player, &events).unwrap();
                check_conservation(rules, after, &command, &events).unwrap();
                banked.count(rules, after, (player, &command), &events);
            } else {
                assert_eq!(state, before);
            }
        }
    }
    let b = &banked;
    eprintln!("{b:?}");
    assert!(b.laid.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.asked.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.answered.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.coast > 0 && b.afloat > 0 && b.revisits > 0, "{b:?}");
    assert!(b.hints.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.battles.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.results[..2].iter().all(|&n| n > 0), "{b:?}");
    assert!(b.loots[..2].iter().all(|&n| n > 0), "{b:?}");
    assert!(
        b.creatures.iter().all(|&n| n > 0) && b.artifacts > 0,
        "{b:?}"
    );
    assert!(b.looted.iter().all(|&n| n > 0), "{b:?}");
    assert!(b.decided.iter().all(|&n| n > 0), "{b:?}");
}

/// What the plans' games meet at the map Taverns and Dens of Thieves (E09 T40b; the town epic's
/// design note §78, exit criteria 3, 8 and 9): the Taverns and Dens laid out; the tavern decisions
/// opened, those whose listing holds a hire and those whose holds none (no gold, no room, or no
/// hero offered), hires at a map Tavern, `Close` answered; a hero hired there that moves off the
/// Tavern's tile; and the Thieves' Guild seen at a Den.
#[derive(Debug, Default)]
struct Taverned {
    laid: [usize; 2],
    opened: usize,
    offered: usize,
    unoffered: usize,
    hired: usize,
    closed: usize,
    moved_off: usize,
    dens: usize,
}

impl Taverned {
    fn count(
        &mut self,
        (before, after): (&GameState, &GameState),
        (actor, command): (PlayerId, &GameCommand),
        events: &[GameEvent],
    ) {
        self.opened += events
            .iter()
            .filter(|e| matches!(e, GameEvent::TavernOpened { .. }))
            .count();
        if let Some(visit) = before.tavern(actor) {
            match command {
                GameCommand::Answer(Answer::Tavern(TavernAnswer::Hire { .. })) => {
                    let placed = events.iter().any(
                        |e| matches!(*e, GameEvent::HeroHired { pos, .. } if pos == visit.entrance),
                    );
                    self.hired += usize::from(placed);
                }
                GameCommand::Answer(Answer::Tavern(TavernAnswer::Close)) => self.closed += 1,
                _ => {}
            }
        }
        if let Some((hero, _)) = as_move(command) {
            let from = before.adventure().hero(hero).map(|h| h.pos);
            let on = from.is_some_and(|pos| tavern_tile(before, pos));
            let moved = after.adventure().hero(hero).map(|h| h.pos) != from;
            self.moved_off += usize::from(on && moved);
        }
        self.dens += events
            .iter()
            .filter(|e| matches!(e, GameEvent::ThievesGuildSeen { .. }))
            .count();
    }
}

/// Whether `pos` is a map Tavern's visitable tile in `state` (E09 T40b).
fn tavern_tile(state: &GameState, pos: TilePos) -> bool {
    let adventure = state.adventure();
    visited_at(state, pos)
        .and_then(|i| adventure.object(i)?.object_type)
        .and_then(|ty| FAITHFUL.adventure().object_type(ty))
        .is_some_and(|ty| matches!(ty.kind, ObjectKind::Tavern))
}

/// Plans with map Taverns or Dens of Thieves for [`the_plans_hire_at_map_taverns`] (E09 T40b):
/// steps that mostly visit ([`Step::Visit`], which also answers a tavern decision by the listing:
/// a hire in two cases of three when one is listed), some other options and turn ends.
fn tavern_plans() -> impl Strategy<Value = (Plan, bool, u64, Vec<Step>)> {
    let steps = vec(
        prop_oneof![
            8 => any::<u16>().prop_map(Step::Visit),
            2 => any::<u16>().prop_map(Step::Legal),
            1 => Just(Step::EndTurn),
        ],
        0..200,
    );
    let plan = tavern_plan().prop_filter("map taverns", |p| !p.taverns.is_empty());
    (plan, any::<bool>(), any::<u64>(), steps)
}

/// The plans hire at map Taverns and see the Thieves' Guild at Dens (E09 T40b; the town epic's
/// design note §78, exit criteria 3, 8 and 9): over a fixed set of cases (proptest's
/// deterministic runner), with the oracles the Tavern meets after every command (below), random
/// play visits the Taverns and Dens laid out ([`tavern_plans`]) and meets each count of
/// [`Taverned`]: the tavern decision opened with a hire listed and with none, a hire placed on the
/// Tavern's tile and `Close`, the hired hero moving off that tile, a Den's guild, so that the
/// properties' checks ([`check_legal`]'s [`check_map_hire`], [`check_decisions`],
/// [`check_isolation`], [`check_conservation`], `check_invariants`' pool) see each.
// covers: GAM-DEC-010, ADV-VIS-007, ADV-VIS-008, TWN-TAV-003, TWN-TAV-004, TWN-TAV-009
#[test]
fn the_plans_hire_at_map_taverns() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = tavern_plans();
    let mut taverned = Taverned::default();
    for _ in 0..256 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        let adventure = state.adventure();
        for (i, o) in adventure.map().objects().iter().enumerate() {
            let kind = o
                .object_type
                .and_then(|ty| rules.adventure().object_type(ty))
                .map(|ty| &ty.kind);
            match kind {
                Some(ObjectKind::Tavern) if !adventure.is_removed(i) => taverned.laid[0] += 1,
                Some(ObjectKind::DenOfThieves) if !adventure.is_removed(i) => {
                    taverned.laid[1] += 1;
                }
                _ => {}
            }
        }
        for (i, step) in steps.iter().enumerate() {
            check_invariants(rules, &state).unwrap();
            let legal = options(&state, rules);
            let player = acting(&state);
            if state.tavern(player).is_some() {
                let hires = legal.iter().any(|c| {
                    matches!(
                        c,
                        GameCommand::Answer(Answer::Tavern(TavernAnswer::Hire { .. }))
                    )
                });
                if hires {
                    taverned.offered += 1;
                } else {
                    taverned.unoffered += 1;
                }
            }
            // The listing's oracle probes every listed command: on every fourth step, and at
            // every open tavern decision.
            if i % 4 == 0 || state.tavern(player).is_some() {
                let reaches = reaches(&state, rules);
                check_legal(&state, rules, &legal, &reaches).unwrap();
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            let player = player_of(&before, actor);
            if result.is_ok() {
                let after = (&before, &state);
                check_decisions(rules, after, player, &events).unwrap();
                check_isolation(&before, &state, player, &events).unwrap();
                check_conservation(rules, after, &command, &events).unwrap();
                taverned.count(after, (player, &command), &events);
            } else {
                assert_eq!(state, before);
            }
        }
    }
    let t = &taverned;
    eprintln!("{t:?}");
    assert!(t.laid.iter().all(|&n| n > 0), "{t:?}");
    assert!(t.opened > 0 && t.offered > 0 && t.unoffered > 0, "{t:?}");
    assert!(t.hired > 0 && t.closed > 0 && t.moved_off > 0, "{t:?}");
    assert!(t.dens > 0, "{t:?}");
}
