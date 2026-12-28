//! Battles through the game (ADR-0017 points 6 and 11; E08 T19a): a battle a visit starts is a
//! pending decision of the players of its sides ([`OpenBattle`]). The game builds its setup from
//! the visit and the store of heroes (GAM-BAT-001), routes the commands of the owner of the side
//! to act to the battle, maps its events to the owners of the sides they are visible to, and
//! applies its outcome when it ends (GAM-BAT-002 to GAM-BAT-005): the armies and the map's part,
//! the heroes' through `h3_heroes`' changes (E08 T19a2a), a surrender's gold.

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cmp::Ordering;

use h3_adventure::{
    BattleStart, Combatant, Defender, Pos, TileRand, Viewers, split, split_with_second,
};
use h3_battle::{
    BattleState, Command, Event, Visibility, generate_original_obstacles, generate_setup_obstacles,
};
use h3_content::{
    COMPUTER_QUICK_BATTLE, FULL_BP, Formation, OBSTACLES_FROM_TILE, ORIGINAL_COMPUTER_SLIPS,
    Ruleset, SINGLE_PRECISION_RATES, SPLIT_FROM_TILE,
};
use h3_contracts::{
    Army, ArmyStack, BattleHero, BattleOutcome, BattleResult, BattleSetup, BattleSide, HeroId,
    PlayerId, RetreatFacts, StackOrigin, StackRecord, TownId,
};
use h3_heroes::{
    BattleBonuses, HeroChange, Necromancy, check_change, derive_battle_hero, gained_experience,
    learns_spell, lost_war_machine, max_mana, necromancy, next_capture, war_machines,
};
use h3_kernel::arith::{SINGLE_BITS, X87, mul_div_floor};
use h3_kernel::rng::CrtRand;
use h3_kernel::{CanonicalHash, Rng, StateHasher};

use super::quick::Decided;
use super::{Decision, GameState, Rest};
use crate::command::{AdventureSink, GameCommandError, GameEvent, Sink};
use crate::{GameRuleset, garrisons, town};

/// A battle in progress on the adventure map (ADR-0017 points 6 and 11; GAM-BAT-001, E08 T19a):
/// the battle's state, the players owning its sides (the attacker's the visitor's; against
/// another player's hero, the defender's that player's), the heroes leading them and the tile it
/// is fought at. A pending decision of its owners, shared between forks and copied on its first
/// write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenBattle {
    state: BattleState,
    owners: [Option<PlayerId>; 2],
    heroes: [Option<HeroId>; 2],
    tile: Pos,
}

impl OpenBattle {
    /// The battle's state: server-only as a whole (its stream, the other side's private part);
    /// each owner sees its side's observation ([`crate::GameObservation::battle`]).
    pub const fn state(&self) -> &BattleState {
        &self.state
    }

    /// The players owning the sides, by [`BattleSide::index`].
    pub const fn owners(&self) -> [Option<PlayerId>; 2] {
        self.owners
    }

    /// The heroes leading the sides, by [`BattleSide::index`].
    pub const fn heroes(&self) -> [Option<HeroId>; 2] {
        self.heroes
    }

    /// The tile the battle is fought at: the defender's.
    pub const fn tile(&self) -> Pos {
        self.tile
    }

    /// The side `player` owns, if any.
    pub fn side_of(&self, player: PlayerId) -> Option<BattleSide> {
        BattleSide::BOTH
            .into_iter()
            .find(|side| self.owners[side.index()] == Some(player))
    }

    /// A player's world of the battle (E31 T6e4a; `super::world`): its state as `viewer`'s side
    /// may know it ([`BattleState::determinized`] from `seed`, the other side's hero one of its
    /// type alone: E26's world, the one `h3_battle_ai::choose_fair` plays on), its owners, heroes
    /// and tile as they are (public); none for a battle `viewer` has no side of or whose world the
    /// battle refuses (a guess of its type alone it never does).
    pub(super) fn world(
        &self,
        rules: &h3_content_battle::BattleRuleset,
        viewer: PlayerId,
        seed: u64,
    ) -> Option<Self> {
        let side = self.side_of(viewer)?;
        let state = self.state.determinized(rules, side, None, seed).ok();
        state.map(|state| Self {
            state,
            owners: self.owners,
            heroes: self.heroes,
            tile: self.tile,
        })
    }

    /// The player owning the side to act, while the battle goes on.
    pub fn owner_to_act(&self) -> Option<PlayerId> {
        self.state
            .side_to_act()
            .and_then(|side| self.owners[side.index()])
    }

    /// Whether the side to act, while the battle goes on, is owned by no player: the system
    /// actor's to play (a wandering monster's; ADR-0017 point 2, E08 T20b2).
    pub fn unowned_to_act(&self) -> bool {
        self.state
            .side_to_act()
            .is_some_and(|side| self.owners[side.index()].is_none())
    }
}

impl CanonicalHash for OpenBattle {
    /// The game state's v6 encoding of a battle: the owners and the heroes by side (each 0 for
    /// none, else 1 and the id), the tile, the battle state's hash.
    fn hash_into(&self, h: &mut StateHasher) {
        for owner in self.owners {
            owner.map(PlayerId::raw).hash_into(h);
        }
        for hero in self.heroes {
            hero.map(HeroId::raw).hash_into(h);
        }
        self.tile.hash_into(h);
        h.write_u64(self.state.state_hash());
    }
}

/// The owners as a set of players: who sees a battle's start, its public events and its end.
pub(super) fn owners_seeing(owners: [Option<PlayerId>; 2]) -> Viewers {
    owners
        .into_iter()
        .flatten()
        .fold(Viewers::NONE, Viewers::with)
}

/// Who of a battle's `owners` sees an event of `visibility` (ADR-0017 point 11): both a public
/// one, a side's that side's owner.
pub(crate) fn seen_by(owners: [Option<PlayerId>; 2], visibility: Visibility) -> Viewers {
    match visibility {
        Visibility::Public => owners_seeing(owners),
        Visibility::Side(side) => owners_seeing([owners[side.index()], None]),
    }
}

/// The game's sink of a battle's events: each event with the owners that see it ([`seen_by`]);
/// it records what the game's sink records (E08 T19b1).
struct BattleSink<'a, S> {
    sink: &'a mut S,
    owners: [Option<PlayerId>; 2],
}

impl<S: Sink> h3_battle::Sink for BattleSink<'_, S> {
    const RECORDS: bool = S::RECORDS;

    fn emit(&mut self, event: Event) {
        let seen_by = seen_by(self.owners, event.visibility);
        self.sink.emit(GameEvent::Battle { event, seen_by });
    }
}

/// The original's draws for the obstacles of the battle at `tile` under `ADV-QUIRK-5`
/// (GAM-BAT-001): its C runtime's `rand`, seeded with 110 291 x + 167 801 y + 81 569 in 32-bit
/// arithmetic, the level not included (code 0x463A08; survey `E08-battles.md` §4.2), as it stands
/// when the obstacles are placed. The one draw between is the shown battle's opening sound, one of
/// eight (`random(1, 8)` at 0x462AEF); a `hidden` battle plays none (`installation.md` §7.66).
// rule: GAM-BAT-001
fn tile_draws(tile: Pos, hidden: bool) -> CrtRand {
    let (x, y) = (u32::from(tile.x), u32::from(tile.y));
    let mut rand = CrtRand::new(
        110_291u32
            .wrapping_mul(x)
            .wrapping_add(167_801u32.wrapping_mul(y))
            .wrapping_add(81_569),
    );
    if !hidden {
        rand.rand();
    }
    rand
}

impl GameState {
    /// The battle of `player`'s first open decision, if it is a battle (GAM-BAT-001, E08 T19a).
    pub fn battle(&self, player: PlayerId) -> Option<&OpenBattle> {
        self.decisions.as_deref().unwrap_or_default()[self.first(player)?]
            .battle()
            .map(|battle| &**battle)
    }

    /// The retreat facts of the side `player` owns in its battle ([`Self::battle`]; GAM-BAT-015,
    /// CPU-ANS-011): its hero's as the battle's start computes a computer side's (the side's
    /// player, the hero's owner, the hero, and a siege's town, found as the battle's end finds
    /// it), `wanted` the battle's own (GAM-VIC-009). None without a battle or a hero on the side.
    ///
    /// The hosts call it when they decide for a human's side (E24 M8 T6c; MCL-Q111 as the user
    /// refined it, 2026-12-16): Auto Combat's turn, a quick combat's, the run-out's, and pass the
    /// facts to the decision (`h3_battle_ai::Decision::facts`), so the original's question and
    /// offer can come. The battle itself keeps a human side's facts at their default, which never
    /// retreats: computing them at every battle's start cost about 540 000 instructions a battle
    /// with a human hero (the player's valued record), and the RL batches mark both sides human.
    /// Nothing they read changes during a battle (the hero's experience and artifacts, its owner's
    /// towns and their buildings), so a host may keep them for the battle.
    // rule: GAM-BAT-015
    pub fn battle_retreat_facts(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
    ) -> Option<RetreatFacts> {
        let battle = self.battle(player)?;
        let side = battle.side_of(player);
        let hero = side.and_then(|side| battle.heroes[side.index()]);
        // A siege's town (E09 T8b1), as `end_battle` finds it: a battle at a town, at its entrance.
        let town = h3_battle::computer::siege(&battle.state)
            .and_then(|_| self.adventure.map().town_at(battle.tile));
        side.zip(hero).and_then(|(side, hero)| {
            self.hero_owner(hero).map(|owner| {
                let facts =
                    crate::computer::retreat_facts(self, rules, (player, owner, hero), town);
                RetreatFacts {
                    wanted: h3_battle::computer::retreat_facts(&battle.state, side).wanted,
                    ..facts
                }
            })
        })
    }

    /// A hero's battle hero (`BattleSetup.heroes`): the hero model's translation of its details
    /// (ADR-0013 point 2) with its maximum spell points (HER-MAN-001); since E08 T115a with the
    /// hero on the map's battle bonuses beside them (ADR-0013 point 15.1 amended; increment 12's
    /// design note §12.5, §14), none for a hero off the map; since E09 T83b with its owner's town
    /// buildings' morale and luck (TWN-GRB-002, [`crate::town::grail::owner_bonuses`]: the hero on
    /// the map's or the garrison hero's owner).
    // rule: TWN-GRB-002
    pub(crate) fn battle_hero(&self, rules: &GameRuleset, hero: HeroId) -> Option<BattleHero> {
        let core = rules.core();
        let (town_morale, town_luck) =
            town::grail::owner_bonuses(self, rules.towns(), self.hero_owner(hero));
        let bonuses = BattleBonuses {
            town_morale,
            town_luck,
            ..self.adventure().visit_marks(hero).bonuses().battle()
        };
        self.hero(hero).and_then(|details| {
            derive_battle_hero(details, bonuses, core)
                .ok()
                .map(|mut battle| {
                    battle.magic.max_mana = max_mana(details, core);
                    battle
                })
        })
    }

    /// Starts the battle a visit of `player`'s hero started (GAM-BAT-001, GAM-BAT-004; E08 T19a):
    /// its setup from the visit and the store of heroes — the sides' armies and formations as on
    /// the map, each hero's battle hero and war machines (the hero model's), the terrain and the
    /// battlefield of the tile, each side owner's gold as its funds (a surrender's price, the
    /// battle part's resource); since E08 T54 the game's difficulty and whether each side's player
    /// counts as human (GAM-BAT-010; false for a side without a player), each side's player
    /// colour and each hero's sex the map gave (GAM-BAT-012), the battlefield picture's variant
    /// and the attacking hero's own ground (GAM-BAT-011, GAM-BAT-013), since E10 T10b2 `wanted` in
    /// the retreat facts for the side whose hero the settled goal 5 names (GAM-VIC-009, design
    /// note §34), since E31 T4c a computer side's hero's other facts and its leave question
    /// (GAM-BAT-015) — and its obstacles; the battle's own seed is the attacking player's
    /// stream's next draw, and the obstacles' seed the tile's under `ADV-QUIRK-5` (`faithful`),
    /// else the stream's draw after it (ADR-0017 point 4). Against a wandering monster (E08
    /// T20b2) the defending side has no hero and no owner, its army the monster split into stacks
    /// (ADV-MON-009, `h3_adventure::split`; its formation the default), the split's draws from the
    /// monster's tile's generator under `ADV-QUIRK-6` (`faithful`), else from the stream after the
    /// battle's seed and before the obstacles'. Against a guarded pile's guards (ADV-PIK-004, E08
    /// T21a) the defending side has no hero and no owner either, its army the guards' stacks as
    /// they stand, unsplit; since E08 T84a a mine's (ADV-MIN-002: a neutral one's single stack as a
    /// monster's, its other guards as a pile's), and an owned mine's guards (GAM-BAT-001 amended)
    /// defend as their owner's side without a hero, unsplit: its funds, human flag and colour the
    /// owner's, who plays it as a hero battle's defender. The battle opens as a decision of its
    /// owners (the visitor's alone against a monster or unowned guards), told to them with its
    /// start's events, unless it is
    /// already over (then its outcome applies at once). Since E09 T8b1 a siege
    /// ([`BattleStart::town`]) is built so, then from its town ([`town::siege_setup`]: its facts,
    /// the defending hero's bonuses, the town's terrain and the tile's special ground; TWN-SIE-003
    /// to -005) before its obstacles are drawn; since E10 T3c1 a siege an ally's visitor defends
    /// is the town owner's side (seat, funds, human flag, colour: [`town::defending_side`],
    /// TWN-SIE-001). Since E08 T114a1 a battle on an anti-magic
    /// garrison's entrance, the garrison's own or a hero's standing in it, is fought without
    /// magic (ADV-GAR-005: `AdventureState::anti_magic`, the setup's `anti_magic`, BAT-TER-004),
    /// and a map garrison's army defends as an owned mine's guards or a pile's (ADV-GAR-002).
    /// Since E08 T124b2 a creature bank's guards defend as a pile's, and the setup is a bank
    /// battle by that cause ([`Defender::Bank`]: `BattleSetup::creature_bank`, ADR-0022 point 8;
    /// ADV-BNK-004), never by the tile, so a hero met on a bank's entrance fights an ordinary one.
    /// Since E31 T5f1 a battle with no human side is hidden (GAM-BAT-016,
    /// [`BattleState::hide`]): no human watches it, so past its 30th round the simulated combat
    /// ends it, as the original ends a hidden battle (BAT-END-004); since E24 M8 T6c also one
    /// whose every human side's player has Quick Combat on (GAM-BAT-017), decided before the
    /// tactics (a hidden battle keeps its phase, GAM-BAT-009) and told in
    /// [`GameEvent::BattleStarted`]. Since E31's quick battle one with no human side is not fought at all
    /// under `AI-QUIRK-7` (`faithful`): the simulated combat decides it here and its outcome
    /// applies at once ([`Self::quick_battle`], GAM-BAT-018), no decision opened.
    /// Since E31 increment 7 a computer's defending hero with the better Tactics fights a human's
    /// attack with its army merged, split and in formation (CPU-ANS-012, the crate's
    /// `computer::defending_split`, as `adventure_battle` 0x4AE2B8 reshapes it), and keeps it so:
    /// the outcome's survivors stand in the battle's slots.
    /// Since E12 T41 a side whose `human` is false, a computer's or a neutral town's, stands in the
    /// loose formation whatever its hero's (GAM-BAT-001, `ADV-QUIRK-92` under
    /// AI-QUIRK-1's flag, `faithful`): the split above first, the battle's rows from its army after
    /// it, as the original's (0x4AE2B8, then `battle_war_machine_stacks` 0x463679). A battle decided
    /// at its start places no stack.
    /// A setup the battle refuses cannot come
    /// from a valid game (the armies, the heroes and the parts were checked when they were built);
    /// it would start no battle.
    // rule: GAM-BAT-001, GAM-BAT-004, ADV-MON-009, ADV-PIK-004, ADV-MIN-002
    // rule: TWN-SIE-003, TWN-SIE-004, TWN-SIE-005, ADV-GAR-002, ADV-GAR-005, ADV-BNK-004
    pub(crate) fn start_battle<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        start: BattleStart,
        sink: &mut S,
    ) {
        let core = rules.core();
        let defending = match &start.defender {
            Defender::Hero(hero) => Some(hero),
            Defender::Monster { .. }
            | Defender::Guards { .. }
            | Defender::Monsters { .. }
            | Defender::Garrison { .. }
            | Defender::Bank { .. } => None,
        };
        let sides: [Option<&Combatant>; 2] = [Some(&start.attacker), defending];
        // rule: GAM-VIC-009
        let wanted = self.wanted_hero();
        // rule: ADV-MIN-002, TWN-SIE-001
        // A side's owner: a hero's, or an owned mine's guards' without a hero (E08 T84a); since
        // E10 T3c1 a siege's ally's visitor's the town owner's (`town::defending_side`).
        let seat = town::defending_side(&self.adventure, &start);
        let owners = [
            Some(start.attacker.owner),
            seat.or_else(|| start.defender.owner()),
        ];
        let resource = rules.battle().battle().surrender.map(|s| s.resource);
        let funds = |owner: PlayerId| {
            resource
                .zip(self.treasury(owner))
                .and_then(|(resource, held)| held.get(usize::from(resource.raw())).copied())
                .unwrap_or(0)
        };
        // rule: GAM-BAT-010
        let human = owners.map(|owner| owner.and_then(|owner| self.human(owner)) == Some(true));
        // rule: GAM-BAT-018
        let quick = human == [false, false] && core.quirks().is_enabled(COMPUTER_QUICK_BATTLE);
        // rule: GAM-BAT-016, GAM-BAT-017
        // E24 M8 T6c: hidden when every human side's player has Quick Combat on (none with no
        // human side), decided before the tactics and kept (`battle_is_hidden` 0x46A4A0).
        let hidden = (0..2).all(|i| {
            !human[i] || owners[i].and_then(|owner| self.quick_combat(owner)) == Some(true)
        });
        let mut heroes = sides.map(|side| {
            side.and_then(|side| {
                self.battle_hero(rules, side.hero).map(|mut hero| {
                    // rule: GAM-BAT-012
                    hero.sex = self.hero_sex(side.hero);
                    hero
                })
            })
        });
        // rule: CPU-ANS-012
        // A computer's defending hero with the better Tactics (as its skill gives it, before the
        // flag below) merges and splits its army against a human's attack, whether the battle is
        // hidden or not (`ai_battle_army_split` 0x42DB20 at 0x4AE2B8).
        let [attacking, tactics] = [0, 1].map(|i| heroes[i].as_ref().map_or(0, |h| h.tactics));
        let reshaped = defending
            .filter(|_| human == [true, false] && tactics > attacking)
            .and_then(|hero| {
                crate::computer::defending_split(self, rules, (&start.attacker, hero))
            });
        // rule: GAM-BAT-009
        // E24 M8 T6c: the flag denies the phase only in a battle not hidden (0x462CE8).
        if !hidden {
            deny_tactics(
                &mut heroes,
                sides.map(|side| side.is_none_or(|side| side.tactics)),
            );
        }
        let war_machines = sides.map(|side| {
            side.and_then(|side| self.hero(side.hero))
                .map(|details| war_machines(details, core))
                .unwrap_or_default()
        });
        let funds = owners.map(|owner| owner.map_or(0, funds));
        // rule: GAM-BAT-012
        let colours = owners.map(|owner| owner.and_then(|owner| self.colour(owner)));
        // rule: GAM-BAT-015, GAM-VIC-009
        // E31 T4c: a computer side's hero (its player not human) gets the facts of the original's
        // retreat test and the leave question at its automatic Ballista's turn; every side the
        // goal's hero wanted, whatever the flags or the side (E10 T10b2, `ai_retreat_test`
        // 0x41E570). A human side's facts its host computes when it decides for the side
        // (`Self::battle_retreat_facts`; E24 M8 T6c, MCL-Q111 as the user refined it).
        let asked: [bool; 2] = core::array::from_fn(|i| sides[i].is_some() && !human[i] && !quick);
        let retreat: [RetreatFacts; 2] = core::array::from_fn(|i| {
            let facts = sides[i].zip(owners[i]).filter(|_| asked[i]).map_or_else(
                RetreatFacts::default,
                |(side, player)| {
                    let side = (player, side.owner, side.hero);
                    crate::computer::retreat_facts(self, rules, side, start.town)
                },
            );
            RetreatFacts {
                wanted: sides[i].is_some_and(|side| wanted == Some(side.hero)),
                ..facts
            }
        });
        // ADV-QUIRK-5 (`faithful`): the obstacles from the tile, with the original's own draws
        // ([`tile_draws`]); else the engine's, from the stream's draw after the battle's seed (and
        // a monster's split).
        let stream = &mut self.players[player.index()].rng;
        let seed = stream.next_u64();
        let defender = match &start.defender {
            Defender::Hero(hero) => reshaped.unwrap_or_else(|| hero.army.clone()),
            // rule: ADV-MON-009
            &Defender::Monster { creature, count } => {
                let from_tile = core.quirks().is_enabled(SPLIT_FROM_TILE);
                let mut tile = TileRand::new(start.tile);
                split(core, &start.attacker.army, (creature, count), || {
                    if from_tile {
                        tile.percent()
                    } else {
                        stream.range_inclusive(1, 100)
                    }
                })
            }
            // rule: ADV-PIK-004, ADV-MIN-002, ADV-BNK-004
            Defender::Guards { army }
            | Defender::Garrison { army, .. }
            | Defender::Bank { army } => army.clone(),
            // rule: ADV-MON-012
            Defender::Monsters {
                split: first,
                fixed: (second, stacks),
            } => {
                let from_tile = core.quirks().is_enabled(SPLIT_FROM_TILE);
                let mut tile = TileRand::new(start.tile);
                let second = (*second, &stacks[..]);
                split_with_second(core, &start.attacker.army, *first, second, || {
                    if from_tile {
                        tile.percent()
                    } else {
                        stream.range_inclusive(1, 100)
                    }
                })
            }
        };
        if quick {
            let sides = (owners, sides.map(|side| side.map(|side| side.hero)));
            self.quick_battle(rules, &start, sides, (defender, seed), sink);
            return;
        }
        let mut setup = BattleSetup {
            attacker: Army {
                stacks: start.attacker.army.clone(),
            },
            defender: Army { stacks: defender },
            heroes,
            terrain: Some(start.terrain),
            battlefield: start.battlefield.clone(),
            war_machines,
            formations: sides.map(|side| side.map(|side| side.formation).unwrap_or_default()),
            funds,
            // rule: GAM-BAT-010
            difficulty: self.adventure.difficulty(),
            human,
            retreat,
            leave_question: asked,
            // rule: GAM-BAT-013
            attacker_ground: start.attacker_ground.clone(),
            // rule: GAM-BAT-011
            background: Some(start.background),
            colours,
            // rule: ADV-GAR-005
            anti_magic: self.adventure.anti_magic(rules.adventure(), start.tile),
            // rule: ADV-BNK-004
            creature_bank: matches!(start.defender, Defender::Bank { .. }),
            ..BattleSetup::default()
        };
        // rule: TWN-SIE-003, TWN-SIE-004, TWN-SIE-005
        if let Some(town) = start.town {
            let state = (&self.towns, &self.adventure);
            town::siege_setup(state, rules, (town, start.tile), &mut setup);
        }
        // rule: GAM-BAT-001
        // E12 T41 (`ADV-QUIRK-92`, AI-QUIRK-1): the original takes the tight table only for a side
        // whose player is human (`battle_war_machine_stacks` 0x463679), so a computer's stands
        // loose whatever its hero's formation (a side without a hero is loose in every profile:
        // none set its formation, 0x463671).
        if core.quirks().is_enabled(ORIGINAL_COMPUTER_SLIPS) {
            for (formation, human) in setup.formations.iter_mut().zip(human) {
                if !human {
                    *formation = Formation::Loose;
                }
            }
        }
        setup.obstacles = if core.quirks().is_enabled(OBSTACLES_FROM_TILE) {
            let mut rand = tile_draws(start.tile, hidden);
            generate_original_obstacles(rules.battle(), &setup, &mut rand)
        } else {
            let mut rng = Rng::from_seed(stream.next_u64());
            generate_setup_obstacles(rules.battle(), &setup, &mut rng)
        };
        let heroes = sides.map(|side| side.map(|side| side.hero));
        let mut events = Vec::new();
        let Ok(mut state) = BattleState::start(rules.battle(), &setup, seed, &mut events) else {
            return;
        };
        // rule: GAM-BAT-016, GAM-BAT-017
        if hidden {
            state.hide(&setup);
        }
        sink.emit(GameEvent::BattleStarted {
            heroes,
            tile: start.tile,
            hidden,
            seen_by: owners_seeing(owners),
        });
        let mut battle_sink = BattleSink { sink, owners };
        for event in events {
            h3_battle::Sink::emit(&mut battle_sink, event);
        }
        self.push_decision(Decision::Battle(Arc::new(OpenBattle {
            state,
            owners,
            heroes,
            tile: start.tile,
        })));
        // The battle may be over before its first command (BattleState::start).
        self.settle(
            rules,
            self.decisions.as_deref().unwrap_or_default().len() - 1,
            sink,
        );
    }

    /// `Battle`: a command of `player` to the battle of its first open decision, for the side it
    /// owns while that side is to act, in its turn or not (ADR-0017 point 6; GAM-BAT-001, E08
    /// T19a); the battle's events go to the owners that see them, and the command that ends the
    /// battle applies its outcome ([`Self::end_battle`]) and closes the decision.
    ///
    /// # Errors
    ///
    /// `UnknownPlayer`, then `NoBattle` (no decision, or the first is an offer), then
    /// `NotYourSide`, then the battle's own refusal; the state is then unchanged.
    // rule: GAM-BAT-001
    pub(crate) fn battle_command<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        command: Command,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        self.owned_command(rules, (player, false), command, sink)
    }

    /// The system's `Battle` for `player`'s side (GAM-SYS-003): as the player's own
    /// ([`Self::battle_command`]); since E24 M8 T10 (MCL-Q152, GAM-END-010) the Retreat that one
    /// refuses is taken for the defending side of a colour that is no human's (handed over): the
    /// original's `network_player_left` 0x47A500, which ends the battle as the retreat of a
    /// defender who left the game, whichever side acts, with or without a hero, in a town too.
    ///
    /// # Errors
    ///
    /// [`Self::battle_command`]'s; the state is then unchanged.
    // rule: GAM-SYS-003, GAM-END-010
    pub(crate) fn side_command<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        command: Command,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let leaves = command == Command::Retreat && self.human(player) == Some(false);
        self.owned_command(rules, (player, leaves), command, sink)
    }

    /// [`Self::battle_command`] and [`Self::side_command`]: whether its player `leaves` the game.
    fn owned_command<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (player, leaves): (PlayerId, bool),
        command: Command,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        self.players
            .get(player.index())
            .ok_or(GameCommandError::UnknownPlayer(player))?;
        let at = self.first(player).ok_or(GameCommandError::NoBattle)?;
        self.command_battle(rules, (at, Some(player), leaves), command, sink)
    }

    /// `Battle` from the system actor (ADR-0017 point 2; E08 T20b2): a command to the first open
    /// battle, in the decisions' order, whose side to act no player owns (a wandering monster's,
    /// [`Self::unowned_battle`]), as an owner's to its side; the system commands no owned side.
    ///
    /// # Errors
    ///
    /// `NoBattle` when no battle waits for an unowned side, then the battle's own refusal; the
    /// state is then unchanged.
    // rule: GAM-BAT-001
    pub(crate) fn system_battle_command<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        command: Command,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let at = self
            .decisions
            .as_deref()
            .unwrap_or_default()
            .iter()
            .position(|d| d.battle().is_some_and(|b| b.unowned_to_act()))
            .ok_or(GameCommandError::NoBattle)?;
        self.command_battle(rules, (at, None, false), command, sink)
    }

    /// The first open battle, in the decisions' order, whose side to act no player owns: the
    /// system actor's to play (E08 T20b2).
    pub fn unowned_battle(&self) -> Option<&OpenBattle> {
        self.decisions
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(Decision::battle)
            .find(|b| b.unowned_to_act())
            .map(|battle| &**battle)
    }

    /// A command to the battle of the decision at `at`, for the side `owner` owns (none: an
    /// unowned side) while it is to act ([`Self::battle_command`], [`Self::system_battle_command`]);
    /// for a defender who `leaves` the game its retreat, where the battle refuses its command
    /// ([`Self::side_command`]).
    fn command_battle<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (at, owner, leaves): (usize, Option<PlayerId>, bool),
        command: Command,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        // The decision list is copied on its first write when a fork shares it (its entries are
        // references), the battle only once the command is valid.
        let list = self
            .decisions
            .as_mut()
            .map(Arc::make_mut)
            .unwrap_or_default();
        let battle = list
            .get_mut(at)
            .and_then(Decision::battle_mut)
            .ok_or(GameCommandError::NoBattle)?;
        let side = battle
            .state
            .side_to_act()
            .filter(|side| battle.owners[side.index()] == owner)
            .ok_or(GameCommandError::NotYourSide)
            .and_then(|side| {
                h3_battle::validate(&battle.state, rules.battle(), side, command)
                    .map_err(GameCommandError::Battle)
                    .map(|()| side)
            });
        let leaves = leaves && battle.owners[BattleSide::Defender.index()] == owner;
        if !leaves {
            side?;
        }
        let open = Arc::make_mut(battle);
        let mut events = BattleSink {
            sink: &mut *sink,
            owners: open.owners,
        };
        match side {
            // Validated: the command applies.
            Ok(side) => {
                let _ =
                    h3_battle::apply(&mut open.state, rules.battle(), side, command, &mut events);
            }
            // rule: GAM-END-010
            Err(_) => h3_battle::forfeit(&mut open.state, BattleSide::Defender, &mut events),
        }
        self.settle(rules, at, sink);
        Ok(())
    }

    /// Ends the battle of the decision at `at` if it is over: closes the decision and applies the
    /// outcome ([`Self::end_battle`]).
    fn settle<S: Sink>(&mut self, rules: &GameRuleset, at: usize, sink: &mut S) {
        let ended = self
            .decisions
            .as_deref()
            .unwrap_or_default()
            .get(at)
            .and_then(Decision::battle)
            .and_then(|battle| {
                let sides = (battle.owners, battle.heroes, battle.tile);
                // A siege's town (E09 T8b1): a battle at a town, fought at its entrance.
                let town = h3_battle::computer::siege(&battle.state)
                    .and_then(|_| self.adventure.map().town_at(battle.tile));
                let outcome = battle.state.outcome()?;
                Some((sides, town, outcome, Arc::clone(battle)))
            });
        if let Some((sides, town, outcome, battle)) = ended {
            self.close(at);
            // The battle as it ended, to the sink, before its outcome (SRV-Q27 (1)).
            sink.battle_ended(&battle);
            self.end_battle(rules, sides, town, &outcome, sink);
        }
    }

    /// Ends a battle that was fought: its outcome applied ([`Self::apply_outcome`]).
    pub(crate) fn end_battle<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        sides: ([Option<PlayerId>; 2], [Option<HeroId>; 2], Pos),
        town: Option<TownId>,
        outcome: &BattleOutcome,
        sink: &mut S,
    ) {
        self.apply_outcome(rules, sides, town, (outcome, Decided::Fought), sink);
    }

    /// Applies an ended battle's outcome (ADR-0017 point 11; E08 T19a), told first to its owners
    /// as its end, one context after the other: in the adventure (GAM-BAT-002, GAM-BAT-003) a hero
    /// whose side won and has army survivors keeps them as its army (a damaged top creature
    /// forgotten), every other hero — lost, retreated, surrendered, in a draw, or left with stacks
    /// created in the battle only (BAT-END-001) — leaves the map, a hero in a boat with its boat
    /// (ADV-SEA-006, E08 T74b), and since E09 T38b1 leaves the game last (below); since E09 T28b2
    /// a town's garrison hero that defended its
    /// siege so in its town, but that as the winner it keeps its survivors even when none is left
    /// (`TWN-QUIRK-11`; survey `E09-towns.md` §9.3), the town's views it changes told after the
    /// heroes' part and the bonuses (TWN-VEW-002); then the heroes' part
    /// ([`Self::heroes_after_battle`], E08 T19a2a, T19a2b); then every hero of the battle, winner
    /// and loser still on the map, loses its battle bonuses and their once-marks (GAM-BAT-014,
    /// E08 T63b; since E08 T115a the adventure's change of its heroes on the map,
    /// `AdventureState::clear_battle_bonuses`, told to the owners as the command's
    /// `BonusChanged` and `OnceMarkChanged`; the original's `hero_battle_bonuses_clear` from
    /// `battle_end`, 0x477792, after the capture); then a
    /// surrender's price leaves the
    /// surrendering side's owner's treasury and enters the other side's owner's (GAM-BAT-005,
    /// D-13), each told to its owner. A battle against a wandering monster (E08 T20b2) or a
    /// guarded pile's guards (E08 T21a), whose defending side has no hero, then ends in the
    /// adventure (`AdventureState::end_unowned_battle`): the monster's survivors stay on the map as
    /// its count, or it leaves the map, and after the visitor's victory its treasure's resources
    /// enter the visitor's owner's treasury (ADV-MON-010), its artifact the hero's when it can
    /// receive it (ADV-MON-011, E08 T62a); the guards' survivors stay with the object, or after
    /// the visitor's victory a pile is picked up, its contents entering the treasury
    /// (ADV-PIK-004), an artifact or a scroll going to the hero (ADV-PIK-007, ADV-PIK-008), a
    /// Pandora's Box giving its record (ADV-PIK-013, E08 T62b1), a won Pyramid looted and its
    /// spell taught (ADV-TCH-008), an event giving its record (ADV-OBJ-007, E08 T62b2): since E08
    /// T63b after the winner's levels, held as a rest of the visit (GAM-DEC-007), applied
    /// as a command's outcome. A siege (E09 T8b1; `town` the town fought at, the battle's
    /// `tile` its entrance) ends so too, its garrison's survivors staying as its garrison
    /// (`AdventureState::end_unowned_battle`), its defending hero keeping the smaller of the
    /// spell points it has left and those it had before ([`town::mana_after`], TWN-SIE-004); an
    /// attacker's win with a hero defending holds the capture as a rest of the visit for the
    /// attacker (TWN-CAP-003: `AdventureState::give_won` once its owner has no open decision, as
    /// the unowned battle's end holds it against a garrison), the attacker staying outside.
    /// Then (E08 T30) the winner's hero gets its pending levels
    /// ([`Self::give_levels`], GAM-BAT-008): after the whole outcome, Necromancy and Eagle Eye
    /// included, as the original gives a human player's after the battle's screen (0x4AE324).
    /// Last (E09 T38b1, the town lane's, `cross-lane`; its design note §67) each hero that left
    /// the map leaves the game (`town::leave::after_battle`, TWN-TAV-006: the hero of the side
    /// that retreated or surrendered back into its owner's tavern, every other's type free in the
    /// hero pool, TWN-SET-005), as the original's `hero_leave_game` 0x4D9EC0 after the levels
    /// (0x4AE6D5), a return told to its owner (`TavernOffered`). The `owners` are the sides'
    /// players (the battle's seats, the surrender's payer and payee); since E10 T3c1 the heroes'
    /// part and the levels go to each hero's own owner, who need not play its side (an ally's
    /// visitor defending a siege on the town owner's side, TWN-SIE-001: the original's
    /// `hero_level_up` 0x4DA720 reads the hero's own +0x22). Then (E10 T10b2) the scenario's
    /// moments of the heroes that left ([`Self::battle_moments`]: goal 5, loss 1).
    ///
    /// A battle with no human side decided at its start (`decided`, GAM-BAT-018) ends so too, but
    /// for what the original's `sim_battle_result` 0x426EE0 does otherwise: its Necromancy raises
    /// one creature and its siege's attacker gains no 500 experience
    /// ([`Self::heroes_after_battle`]), and a beaten hero that retreated leaves the game as one
    /// defeated, its type free with the artifacts it kept (`battle_aftermath` 0x4AC930 calls
    /// `hero_leave_game` 0x4D9EC0 with neither of its retreat and surrender flags set).
    // rule: GAM-BAT-002, GAM-BAT-003, GAM-BAT-005, GAM-BAT-008, ADV-MON-010, ADV-PIK-004
    // rule: GAM-BAT-014, GAM-DEC-007, TWN-SET-005, TWN-CAP-003, TWN-TAV-006, GAM-BAT-018
    pub(super) fn apply_outcome<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (owners, heroes, tile): ([Option<PlayerId>; 2], [Option<HeroId>; 2], Pos),
        town: Option<TownId>,
        (outcome, decided): (&BattleOutcome, Decided),
        sink: &mut S,
    ) {
        let result = outcome.result;
        sink.emit(GameEvent::BattleEnded {
            heroes,
            result,
            seen_by: owners_seeing(owners),
        });
        // rule: ADV-QST-008
        // E12 T16: the quests' defeat records, while the heroes and a beaten monster still stand.
        self.record_defeats(rules, (owners, heroes, tile), result);
        // E09 T28b2: a garrison hero that won its town's siege stays in its garrison, its stacks
        // left even if none (`TWN-QUIRK-11`: survey `E09-towns.md` §9.3).
        let held =
            heroes.map(|hero| hero.is_some_and(|hero| self.adventure.garrisoned(hero).is_some()));
        // rule: TWN-VEW-002
        // And its battle changes its town's upper bar, which the town's viewers see.
        let bar = town.filter(|_| held[BattleSide::Defender.index()]);
        let bar_told = town::Told::before::<S>(self, rules, bar.as_slice(), &[]);
        let army = |side: BattleSide| -> Option<&[ArmyStack]> {
            let survivors = &outcome.survivors[side.index()].stacks;
            let kept = !survivors.is_empty() || held[side.index()];
            (result.winner() == Some(side) && kept).then_some(&survivors[..])
        };
        let changes: Vec<(HeroId, Option<&[ArmyStack]>)> = BattleSide::BOTH
            .into_iter()
            .filter_map(|side| heroes[side.index()].map(|hero| (hero, army(side))))
            .collect();
        // rule: TWN-SIE-001
        // E10 T3c1: a hero's own facts are its owner's, who need not play its side (an ally's
        // visitor defends a siege on the town owner's side): taken before the losers leave.
        let keepers = heroes.map(|hero| hero.and_then(|hero| self.hero_owner(hero)));
        let left =
            self.adventure
                .end_battle(rules.core(), &changes, &mut AdventureSink(&mut *sink));
        let winner = result.winner().filter(|&side| army(side).is_some());
        let sides = (keepers, heroes, town.is_some());
        self.heroes_after_battle(rules, sides, (outcome, decided), winner, sink);
        // rule: GAM-BAT-014
        let fought: Vec<HeroId> = heroes.iter().flatten().copied().collect();
        self.adventure
            .clear_battle_bonuses(rules.core(), rules.adventure(), &fought);
        bar_told.tell(self, rules, sink);
        let resource = rules.battle().battle().surrender.map(|s| s.resource);
        let surrendered = match result {
            BattleResult::Surrender(side) => Some(side),
            _ => None,
        };
        let payment =
            surrendered.map(|side| (owners[side.index()], owners[side.opponent().index()]));
        if let (Some((Some(payer), Some(payee))), Some(price), Some(resource)) =
            (payment, outcome.surrender_cost, resource)
        {
            let amount = self.treasuries.pay(payer, resource, price);
            sink.emit(GameEvent::ResourcePaid {
                player: payer,
                resource,
                amount,
            });
            let amount = self.treasuries.gain(payee, resource, amount);
            sink.emit(GameEvent::ResourceGained {
                player: payee,
                resource,
                amount,
            });
        }
        // rule: ADV-MON-010, ADV-MON-011, ADV-PIK-004
        if let (Some(visitor), Some(hero), None) = (owners[0], heroes[0], heroes[1]) {
            let won = result.winner() == Some(BattleSide::Attacker);
            let survivors = &outcome.survivors[BattleSide::Defender.index()].stacks;
            // E09 T18b2a: a garrison's battle (TWN-CAP-003) tells its town's changed views; E08
            // T114b a map garrison's battle its own (ADV-GAR-006).
            let told = town::Told::before::<S>(self, rules, town.as_slice(), &[]);
            let garrison = S::RECORDS
                .then(|| self.adventure.garrison_at(rules.adventure(), tile))
                .flatten()
                .map(|(index, _)| index);
            let garrison_told = garrisons::Told::before::<S>(self, rules, garrison.as_slice(), &[]);
            let (adventure, store) = self.adventure_with_heroes();
            let ended = adventure.end_unowned_battle(
                (rules.core(), rules.adventure(), store),
                (hero, tile),
                (survivors, won),
                &mut AdventureSink(&mut *sink),
            );
            // rule: TWN-VEW-002, TWN-VEW-003
            told.tell(self, rules, sink);
            // rule: ADV-GAR-006
            garrison_told.tell(self, rules, sink);
            self.settle_outcome(rules, visitor, ended, sink);
        }
        // rule: TWN-CAP-003
        let attacker = (owners[0], heroes[0]);
        if let (Some(_), Some(BattleSide::Attacker), (Some(owner), Some(hero)), Some(_)) =
            (town, winner, attacker, heroes[1])
        {
            self.hold(owner, hero, Rest::Won(tile));
        }
        // rule: TWN-GLD-005
        // E09 T48b: a siege's end teaches the town's heroes as they stand, whoever won, before
        // the winner's levels (the original's `town_visit` 0x4AB3C3 before 0x4AB3CB; design §89).
        if let Some(town) = town {
            town::guild::learn(self, rules, town, sink);
        }
        // rule: GAM-BAT-008
        let levelled = winner.and_then(|w| heroes[w.index()].zip(keepers[w.index()]));
        if let Some(hero) = levelled {
            self.give_levels(rules, hero, sink);
        }
        // rule: TWN-TAV-006, TWN-SET-005
        let survivors = BattleSide::BOTH.map(|side| &outcome.survivors[side.index()].stacks[..]);
        // rule: GAM-BAT-018
        let leaves = match (decided, result) {
            (Decided::Quick, BattleResult::Retreat(side)) => BattleResult::Victory(side.opponent()),
            _ => result,
        };
        town::leave::after_battle(self, rules, (&left, heroes), (leaves, survivors), sink);
        // rule: GAM-VIC-009, GAM-LOS-002
        // E10 T10b2: after the heroes left the game (`adventure_battle`'s tests, 0x4AE6D5 on).
        self.battle_moments(rules, (owners, heroes), &left);
    }

    /// The quests' defeat records of a battle that ended with `result` between the sides of these
    /// `owners` and `heroes` at `tile` (ADV-QST-008; E12 T16, E12's increment 2 design note §23;
    /// the original's `adventure_battle_quest_hooks` 0x4AE45A), before the losers leave the map:
    /// unless the attacker won (the defender's win or a draw), the attacking hero's type beaten
    /// by the defender's owner; then unless the defender won (the attacker's win or a draw), the
    /// defending hero's type beaten by the attacker's owner, or with no defending hero the
    /// wandering monster at `tile` (`AdventureState::hero_defeated`,
    /// `AdventureState::monster_defeated_at`). A retreat or a surrender is the other side's win.
    /// A neutral side records nothing. Every battle records (A-69 fixed, `ADV-QUIRK-78`
    /// `exploit-fix`: the original's battle without a human side, `ai_quick_battle`, returns
    /// before the hooks).
    // rule: ADV-QST-008
    fn record_defeats(
        &mut self,
        rules: &GameRuleset,
        (owners, heroes, tile): ([Option<PlayerId>; 2], [Option<HeroId>; 2], Pos),
        result: BattleResult,
    ) {
        let winner = result.winner();
        let [attacking, defending] =
            heroes.map(|hero| (hero.and_then(|hero| self.hero(hero))).map(|d| d.hero_type));
        let (adventure, store) = self.adventure_with_heroes();
        if winner != Some(BattleSide::Attacker)
            && let (Some(hero_type), Some(by)) = (attacking, owners[BattleSide::Defender.index()])
        {
            adventure.hero_defeated(store, hero_type, by);
        }
        let attacker = owners[BattleSide::Attacker.index()];
        if let Some(by) = attacker.filter(|_| winner != Some(BattleSide::Defender)) {
            match defending {
                Some(hero_type) => adventure.hero_defeated(store, hero_type, by),
                None => adventure.monster_defeated_at(rules.adventure(), tile, by),
            }
        }
    }

    /// The heroes' part of an ended battle's outcome (ADR-0017 point 11; E08 T19a2a), after the
    /// adventure's, each change checked by `h3_heroes` and told to the hero's owner
    /// ([`Self::change_hero`]). First, since E09 T83a, the hero of each side that did not win (a
    /// defeat's, a retreat's, a surrender's loser; both after a draw) loses its Grail
    /// (TWN-GRB-003, `town::grail::lose`), so the winner never takes it and nobody hires it back
    /// (TD-48; TWN-8-6). Each side's hero keeps the spell points it has left
    /// (`HeroOutcome::mana`; a siege's defender at most those it had before, TWN-SIE-004, E09
    /// T8b1: `siege`; and a siege's attacker gains 500 more experience as the winner,
    /// TWN-SIE-006) and loses the artifact of each war machine destroyed in the battle
    /// (HER-WAR-002), whatever the result (GAM-BAT-002). The `winner`'s hero — that of the side
    /// that won and keeps its army, so it stays on the map — gains the battle's experience
    /// (GAM-BAT-002: [`battle_experience`], grown by Learning, HER-EXP-001) and, after a victory
    /// over a hero, its artifacts (GAM-BAT-004, HER-ART-004): one by one while the winner has room
    /// (HER-CHG-002), each moved from the loser's details to the winner's. Between the two (E08
    /// T19a2b) the creatures its Necromancy raises join its army (GAM-BAT-006: HER-NEC-001,
    /// HER-NEC-002, [`raised_count`], `AdventureState::raise`), told to its owner as
    /// `CreaturesRaised`, and it learns each Eagle Eye pick of its side's `HeroOutcome::learned`
    /// it may learn (GAM-BAT-007, HER-SPL-006), each a `LearnSpell` change. The original's order
    /// where read (`battle_end` 0x477470: the experience 0x477747, Necromancy 0x47776E, Eagle
    /// Eye 0x477776, the capture 0x477782); the spell points are spent during the original's battle,
    /// and the war machines' artifacts go first, as in VCMI.
    ///
    /// After a battle decided at its start (`decided`, GAM-BAT-018) the Necromancy raises one
    /// creature whatever the winner beat and a siege's attacker gains no 500 more:
    /// `sim_battle_result` 0x426EE0 counts the loser's army after clearing it (0x427003) and its
    /// experience (`army_experience_points` 0x4CA3B0) knows no town.
    fn heroes_after_battle<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (owners, heroes, siege): ([Option<PlayerId>; 2], [Option<HeroId>; 2], bool),
        (outcome, decided): (&BattleOutcome, Decided),
        winner: Option<BattleSide>,
        sink: &mut S,
    ) {
        let core = rules.core();
        let sides = BattleSide::BOTH.map(|side| {
            let i = side.index();
            heroes[i].map(|hero| (i, hero, owners[i]))
        });
        // rule: TWN-GRB-003
        // E09 T83a: first the Grail of each hero of a side that did not win (`battle_end`
        // 0x4774A9 to 0x4774DD, before the experience and the capture).
        let won = outcome.result.winner().map(BattleSide::index);
        for (_, hero, owner) in sides
            .into_iter()
            .flatten()
            .filter(|&(i, ..)| won != Some(i))
        {
            town::grail::lose(self, core, (hero, owner), sink);
        }
        for (i, hero, owner) in sides.into_iter().flatten() {
            // rule: GAM-BAT-002
            let mut mana = outcome.heroes[i].as_ref().map(|h| h.mana);
            // rule: TWN-SIE-004
            if siege && i == BattleSide::Defender.index() {
                let before = self.hero(hero).map(|d| d.mana);
                mana = mana
                    .zip(before)
                    .map(|(left, before)| town::mana_after(left, before));
            }
            let changed = mana.filter(|&m| self.hero(hero).is_some_and(|d| d.mana != m));
            if let Some(points) = changed {
                self.change_hero(core, hero, owner, HeroChange::SetSpellPoints(points), sink);
            }
            let destroyed = outcome.stacks[i]
                .iter()
                .filter(|s| s.origin == StackOrigin::WarMachine && s.end == 0);
            for record in destroyed {
                let lost = self
                    .hero(hero)
                    .and_then(|d| lost_war_machine(d, core, record.creature));
                if let Some(place) = lost {
                    self.change_hero(core, hero, owner, HeroChange::RemoveArtifact(place), sink);
                }
            }
        }
        let won = winner.and_then(|w| heroes[w.index()].map(|hero| (w, hero)));
        let Some((w, hero)) = won else {
            return;
        };
        let (l, owner) = (w.opponent().index(), owners[w.index()]);
        let defeated = matches!(outcome.result, BattleResult::Victory(_)) && heroes[l].is_some();
        // rule: GAM-BAT-006
        // The share, the creature and the count before the experience, as the original's
        // (0x4775A1 before 0x477747): a level the experience gives must not grow a specialist's.
        // Since E09 T69a with its owner's towns' part (TWN-NEC-001).
        let raised = self
            .hero(hero)
            .and_then(|d| necromancy(d, core, town::necromancy::points(self, rules, owner)))
            .map(|n| match decided {
                // rule: GAM-BAT-018
                Decided::Quick => (n.creature, 1),
                Decided::Fought => (n.creature, raised_count(rules, &outcome.stacks[l], n)),
            });
        let base = battle_experience(rules, &outcome.stacks[l], defeated);
        // rule: TWN-SIE-006
        let siege = siege && w == BattleSide::Attacker && decided == Decided::Fought;
        let base = town::siege_experience(base, siege);
        // rule: GAM-END-010
        // A side without a hero flees only as its player leaves the game: the original takes the
        // hero's 500 off all the same (0x46A3FC), below 0 too (a slip: held at 0).
        let left = matches!(outcome.result, BattleResult::Retreat(_)) && heroes[l].is_none();
        let base = base.saturating_sub(if left { DEFEATED_HERO_EXPERIENCE } else { 0 });
        let gained = self
            .hero(hero)
            .map_or(0, |d| gained_experience(d, core, base));
        if gained > 0 {
            self.change_hero(core, hero, owner, HeroChange::GainExperience(gained), sink);
        }
        let joined = raised.and_then(|r| self.adventure.raise(core, rules.adventure(), hero, r));
        if let (Some((creature, count)), Some(player)) = (joined, owner) {
            sink.emit(GameEvent::CreaturesRaised {
                player,
                hero,
                creature,
                count,
            });
        }
        // rule: GAM-BAT-007
        let picks = outcome.heroes[w.index()]
            .as_ref()
            .map(|h| h.learned.clone());
        for spell in picks.unwrap_or_default() {
            if self
                .hero(hero)
                .is_some_and(|d| learns_spell(d, core, spell))
            {
                self.change_hero(core, hero, owner, HeroChange::LearnSpell(spell), sink);
            }
        }
        // rule: GAM-BAT-004
        if let Some(lost) = heroes[l].filter(|_| defeated) {
            while let Some((place, item)) = self.hero(lost).and_then(|d| next_capture(d, core)) {
                let add = HeroChange::AddArtifact(item);
                if self
                    .hero(hero)
                    .is_none_or(|d| check_change(d, core, add).is_err())
                {
                    break;
                }
                // The spoils test no goal (`battle_capture_artifacts` 0x46A070, E10 T10b1b).
                self.change_hero_untested(core, hero, owner, add, sink);
                let remove = HeroChange::RemoveArtifact(place);
                self.change_hero(core, lost, owners[l], remove, sink);
            }
        }
    }

    /// The owner of `hero`, on the map or a town's garrison hero (E10 T3c1): the player a battle's
    /// hero's own changes go to, whoever played its side (TWN-SIE-001). None for a hero in neither.
    fn hero_owner(&self, hero: HeroId) -> Option<PlayerId> {
        let adventure = &self.adventure;
        adventure
            .hero(hero)
            .or_else(|| adventure.garrisoned(hero).map(|(_, held)| held))
            .map(|on| on.owner)
    }

    /// Applies `change` as [`Self::change_hero_untested`]; since E10 T10b1b an artifact added to
    /// a hero of a player is then the artifact moment for its owner (GAM-VIC-004; increment 2's
    /// design note §28: `hero_give_artifact` 0x4E3384 with its third argument set, a pickup, a
    /// reward, a purchase at the Artifact Merchants, the Blacksmith, a dwelling's or the guild's;
    /// [`GameState::artifact_gained`]). The battle's spoils, a meeting's and the hero screen's
    /// changes call the untested one (the original's argument clear).
    // rule: GAM-VIC-004
    pub(crate) fn change_hero<S: Sink>(
        &mut self,
        core: &Ruleset,
        hero: HeroId,
        owner: Option<PlayerId>,
        change: HeroChange,
        sink: &mut S,
    ) {
        self.change_hero_untested(core, hero, owner, change, sink);
        if let (HeroChange::AddArtifact(_), Some(player)) = (change, owner) {
            self.artifact_gained(core, player);
        }
    }

    /// Applies `change`, checked, to the details of `hero` in the store (copied on its first
    /// write when a fork shares it) and tells it to the hero's owner (`HeroChanged`; E08 T19a2a;
    /// a management command's since T51a; a town's guild teaching since E09 T48a,
    /// `town::guild::learn`), with no scenario test ([`Self::change_hero`]).
    pub(crate) fn change_hero_untested<S: Sink>(
        &mut self,
        core: &Ruleset,
        hero: HeroId,
        owner: Option<PlayerId>,
        change: HeroChange,
        sink: &mut S,
    ) {
        // Experience is gained under the scenario's level limit (HER-EXP-003, E08 T29).
        self.update_hero(core, hero, change);
        owner.into_iter().for_each(|player| {
            sink.emit(GameEvent::HeroChanged {
                player,
                hero,
                change,
            });
        });
    }
}

/// The tactics flag in battle (GAM-BAT-009; ADR-0017 point 11, E08 T51a): when the side whose hero
/// has the greater Tactics level (the side that gets the tactics phase, BAT-TAC-001) has its flag
/// off (`flags`, by side; a side without a hero on the map has none, on), both heroes' Tactics go
/// as 0, so no side gets the phase; equal levels cancel as before. The original clears the phase
/// a human side's flag denies (survey `E08-army.md` §4); zeroing only the flagged hero's level
/// would hand the other side a phase the original never gives (the user's condition at ADV-Q24).
// rule: GAM-BAT-009
fn deny_tactics(heroes: &mut [Option<BattleHero>; 2], flags: [bool; 2]) {
    let [attacker, defender] = heroes
        .each_ref()
        .map(|hero| hero.as_ref().map_or(0, |hero| hero.tactics));
    let denied = match attacker.cmp(&defender) {
        Ordering::Greater => !flags[0],
        Ordering::Less => !flags[1],
        Ordering::Equal => false,
    };
    if denied {
        heroes
            .iter_mut()
            .flatten()
            .for_each(|hero| hero.tactics = 0);
    }
}

/// The experience a battle gives the winner's hero before Learning (GAM-BAT-002, GAM-BAT-004;
/// E08 T19a2a): the hit points of the creatures the loser's army stacks and raised stacks lost
/// (`StackRecord`: `start − end`, each at its type's hit points, without artifacts), not those of
/// its war machines or of stacks the battle created (summoned stacks, clones), plus
/// [`DEFEATED_HERO_EXPERIENCE`] for a `defeated` hero (a victory over a side with a hero; not after
/// a retreat or a surrender). Sums saturate. The original's `battle_experience` (0x46A350: the
/// loser's 20 records without the summoned and war machine flags, `start − count` times the
/// type's hit points; +500 for the loser's hero, −500 again when a side retreated or
/// surrendered).
// rule: GAM-BAT-002, GAM-BAT-004
fn battle_experience(rules: &GameRuleset, stacks: &[StackRecord], defeated: bool) -> u32 {
    let killed = stacks
        .iter()
        .filter(|s| matches!(s.origin, StackOrigin::Army(_) | StackOrigin::Raised(_)))
        .map(|s| {
            let hit_points = rules
                .battle()
                .creature(s.creature)
                .map_or(0, |c| c.hit_points);
            s.start.saturating_sub(s.end).saturating_mul(hit_points)
        })
        .fold(0_u32, u32::saturating_add);
    let bonus = if defeated {
        DEFEATED_HERO_EXPERIENCE
    } else {
        0
    };
    killed.saturating_add(bonus)
}

/// How many creatures a hero's Necromancy raises from the loser's records (GAM-BAT-006, E08
/// T19a2b): for each record that lost creatures (`start − end`, every record: army stacks,
/// raised and summoned stacks, clones and war machines), `killed × min(hp, raised hp) × share /
/// raised hp` rounded down, at most `killed` (the hit points the types', without artifacts; the
/// raised creature's those of `necromancy.creature`); the sum, at least 1 if any record lost
/// creatures. Under quirk Q-0005 the original's arithmetic (`battle_end` 0x4775E1): per record
/// `trunc(f32(min(hp, raised hp) × killed) × share / f32(raised hp))` in its x87 arithmetic, the
/// share single precision (HER-NEC-001); its 32-bit product, which wraps above 2^31, is not
/// modelled (no army reaches it). 0 for a raised creature without hit points. Sums saturate.
pub(crate) fn raised_count(
    rules: &GameRuleset,
    stacks: &[StackRecord],
    necromancy: Necromancy,
) -> u32 {
    let hit_points = |c| rules.battle().creature(c).map_or(0, |c| c.hit_points);
    let raised_hp = hit_points(necromancy.creature);
    let single = rules.core().quirks().is_enabled(SINGLE_PRECISION_RATES);
    let share = necromancy.share;
    let share_single = share.single.map_or_else(
        || X87::ratio(share.bp, FULL_BP.into(), SINGLE_BITS).unwrap_or(X87::ZERO),
        |bits| X87::from_f32_bits(bits.get()),
    );
    let divisor = X87::int(raised_hp.into()).round(SINGLE_BITS);
    let mut any = false;
    let mut total = 0_u32;
    for record in stacks {
        let killed = record.start.saturating_sub(record.end);
        if killed == 0 || raised_hp == 0 {
            continue;
        }
        any = true;
        let points = u64::from(hit_points(record.creature).min(raised_hp)) * u64::from(killed);
        let raised = if single {
            let product = X87::int(points).round(SINGLE_BITS).times(share_single);
            product.over(divisor).map_or(0, X87::trunc)
        } else {
            let whole = u64::from(raised_hp) * u64::from(FULL_BP);
            mul_div_floor(points, share.bp.into(), whole).unwrap_or(u64::MAX)
        };
        let raised = u32::try_from(raised.min(killed.into())).unwrap_or(killed);
        total = total.saturating_add(raised);
    }
    if any { total.max(1) } else { 0 }
}

/// The experience for defeating a hero in battle (GAM-BAT-004; the original's 500 at 0x46A3DF,
/// the wiki's Experience page).
pub(crate) const DEFEATED_HERO_EXPERIENCE: u32 = 500;
