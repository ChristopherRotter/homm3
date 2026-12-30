//! The whole game's mapping (E16 M5 part 1, SRV-Q25; ADR-0018 points 5 and 7 as amended): the
//! engine's observation of a game on the wire ([`crate::wire::game`]). Every field of the
//! engine's types is named in a pattern, without `..`, and every enum is matched without a
//! wildcard: a new field or variant fails this crate's build until it is mapped. What leaves is
//! projected by construction: [`observe`] takes the viewer and calls the engine's `observe`.
//! The commands both ways and the rejections: [`command`], [`command_to_engine`], [`reject`]
//! (T3a, `game/command.rs`); the events, projected for their viewer: [`events`] (T3b,
//! `game/event.rs`); a seat's queries, answered for its player: [`answer`], a hero's moves as a
//! path tree [`moves`] (M5 T11, `game/query.rs`).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use h3_adventure::{
    AdventureObservation, AdventureReveal as EngineAdventureReveal, BoatView,
    Choice as EngineChoice, ChoiceKind as EngineChoiceKind, GuardsView, HeroBonuses, HeroView,
    HireTarget as EngineHireTarget, Known as EngineKnown, KnownObject, MissionView, MonsterView,
    ObjectTypeId, ObjectView, Offer as EngineOffer, OfferKind as EngineOfferKind, OwnHeroView,
    Patrol as EnginePatrol, QuestLogEntry as EngineQuestEntry, RevealedTile as EngineRevealedTile,
    RewardRecord, StaticTile, TileMask, TileView, UniversityPlace as EngineUniversityPlace,
    UniversityVisit as EngineVisit,
};
use h3_content::{
    CreatureTypeId, FactionId, Formation as EngineFormation, HeroTypeId, ResourceId, SpellId,
};
use h3_contracts::{ArmyStack as EngineStack, FortLevel, HeroId, PlayerId, TownId};
use h3_game::{
    AltarView, DecisionView, GameRuleset, GameState, GarrisonStackView, GarrisonView,
    GuardsSeen as EngineGuardsSeen, GuildHero as EngineGuildHero, GuildPart as EngineGuildPart,
    GuildPlayer as EngineGuildPlayer, GuildRow as EngineGuildRow, HeroFacts as EngineFacts,
    HeroInfo as EngineInfo, HeroQuickView as EngineQuick, HillFortView,
    HireCreature as EngineCreature, HireSeen as EngineSeen, HireView, HiredPart as EngineHiredPart,
    LevelUpView, MapGarrisonView, MarketScreen as EngineScreen, MarketSeen as EngineMarketSeen,
    MarketView, MeetingPart as EngineMeetingPart, MonthKind, PlayerKind as EnginePlayerKind,
    PlayerView, QuickFacts as EngineQuickFacts, SlotState as EngineSlot,
    TavernHero as EngineTavernHero, TavernHeroView as EngineTavernView,
    TavernPart as EngineTavernPart, ThievesGuildView, TownBuildingsView, TownOwnerView, TownView,
    Viewer, WeekKind,
};
use h3_heroes::{
    ArtifactInstance, HeroDetails as EngineDetails, HeroReward, OfferLevels as EngineLevels,
    PrimarySkill as EnginePrimary, VisitBonus as EngineVisitBonus,
};
use h3_kernel::handle::Handle;

use crate::wire::WireU64;
use crate::wire::game::{
    Adventure, AdventureReveal, AllyHero, AllyScreen, AllySeen, AltarItem, AltarStack, AltarWindow,
    Amount, ArmyStack, ArmyTold, Artifact, ArtifactSale, Boat, BonusArtifact, Bonuses, Choice,
    ChoiceKind, Conditions, CreatureCount, Decision, Defeat, DefeatReason, DetailsTold, EndReason,
    EndTown, Formation, GameObservation, GameResult, GameReveal, Garrison, GarrisonHero,
    GarrisonStack, Goal, GoalKind, Guards, GuardsSeen, GuildHero, GuildPart, GuildPlayer,
    GuildRanking, GuildRow, Handicap, HeroDetails, HeroFacts, HeroInfo, HeroLook, HeroLooks,
    HeroQuickView, HillFortRow, HillFortState, HillFortWindow, Hire, HireCreature, HireSeen,
    HireTarget, HiredPart, Known, KnownObject as WireKnownObject, LevelUp, ListedName, Loss,
    LossKind, LostView, Lot, MapGarrison, MapHero, MarketScreen, MarketSeen, MarketWindow,
    MeetingPart, Monster, Month, ObeliskCount, Object, ObjectRef, Offer, OfferKind, OfferLevels,
    OwnLook, OwnMapHero, Patrol, Pictures, Player, PlayerKind, Pos, PrimarySkill, QuestLogEntry,
    QuestMission, QuestMonster, QuickFacts, ResourceChange, ResourceLot, RevealedArea,
    RevealedView, Reward, SaleLots, Score, SkillLevel, SlotState, StackFacts, StartBonus,
    StockEntry, Summoned, TavernHero, TavernHeroHead, TavernPart, ThievesGuild, Tile, Town,
    TownBuildings, TownOwnerFacts, Trade, TradeLot, TypeLook, UniversitySeen, UniversityVisit,
    Victory, VisitBonus, Week,
};

mod command;
mod event;
mod manifest;
mod query;
mod ways;
mod world;

pub(crate) use command::place_to_engine;
pub use command::{cast_reject, command, command_to_engine, reject};
pub use event::{ended, events};
pub use manifest::{host_rules, key_tables, manifest, map_offer, offer_clock};
pub use query::{
    answer, book_spell, glance, held, moves, puzzle, rumour, scenario, tile_glance, town_screen,
    trade_held,
};
pub use world::{world_effect, world_view};

/// What `viewer` may know of the game, on the wire (`h3_game::observe`).
pub fn observe(state: &GameState, rules: &GameRuleset, viewer: Viewer) -> GameObservation {
    observation(&h3_game::observe(state, rules, viewer))
}

/// `viewer`'s open decision as it sees it, on the wire (`h3_game::decision`; E24 M8 T3a): what
/// [`observe`] gives as its `decision`.
pub fn decision(state: &GameState, rules: &GameRuleset, viewer: Viewer) -> Option<Decision> {
    let Viewer::Player(player) = viewer;
    h3_game::decision(state, rules, player)
        .as_ref()
        .map(decision_view)
}

/// `viewer`'s quest log, on the wire (ADV-QST-011; E12 T17, v136;
/// `h3_adventure::AdventureState::quest_log`): what [`observe`] gives as its `quests`, from the
/// adventure alone (no whole observation).
pub fn quests(state: &GameState, rules: &GameRuleset, viewer: Viewer) -> Vec<QuestLogEntry> {
    let Viewer::Player(player) = viewer;
    quest_log(&(state.adventure()).quest_log(rules.adventure(), state.heroes(), player))
}

/// `viewer`'s own heroes' facts, on the wire, by hero (`h3_game::own_facts`; E24 M8 T3c): what
/// [`observe`] gives as their `HeroInfo::facts`.
pub fn facts(state: &GameState, rules: &GameRuleset, viewer: Viewer) -> Vec<(u16, HeroFacts)> {
    let Viewer::Player(player) = viewer;
    facts_from(rules, &h3_game::FactsInputs::of(state, rules, player))
}

/// `viewer`'s open meeting's ally's hero with its facts, on the wire (`h3_game::hero_facts_of`;
/// E24 M6 T4b3a, GAM-TEM-003): what [`observe`] gives as that hero's `HeroInfo::facts`; none
/// without such a meeting (or for a hero whose details break the hero model).
pub fn met_facts(
    state: &GameState,
    rules: &GameRuleset,
    viewer: Viewer,
) -> Option<(u16, HeroFacts)> {
    let Viewer::Player(player) = viewer;
    let hero = state.meeting_ally_of(player)?;
    h3_game::hero_facts_of(state, rules, hero).map(|facts| (hero.raw(), hero_facts(&facts)))
}

/// The own heroes' facts made of `inputs`, on the wire, by hero (`h3_game::facts_from`; E24 M8
/// T3c).
pub fn facts_from(rules: &GameRuleset, inputs: &h3_game::FactsInputs) -> Vec<(u16, HeroFacts)> {
    h3_game::facts_from(rules, inputs)
        .iter()
        .map(|(hero, facts)| (hero.raw(), hero_facts(facts)))
        .collect()
}

/// What a player is told of its own heroes' armies (E24 M8 T3d; `SRV-STUB-9` lifted): from
/// `last`, what its heroes' facts were made of when it was last told, to `now`, what they are made
/// of now (`h3_game::FactsInputs::armies`), each own hero of `now` whose army is not its army in
/// `last` (a hero new to it with its army), on the wire, by hero.
pub fn armies_changed(last: &h3_game::FactsInputs, now: &h3_game::FactsInputs) -> Vec<ArmyTold> {
    let was = |hero| {
        last.armies()
            .find(|&(h, _)| h == hero)
            .map(|(_, army)| army)
    };
    let mut told: Vec<ArmyTold> = (now.armies())
        .filter(|&(hero, army)| was(hero) != Some(army))
        .map(|(hero, stacks)| ArmyTold {
            hero: hero.raw(),
            army: army(stacks),
        })
        .collect();
    // A hero's id is unique (ADR-0003 §9).
    let _ = h3_kernel::order::sort_by_unique_key(&mut told, |t| t.hero);
    told
}

/// What a player is told of its own heroes' details (E24 M8 T3e1; `SRV-STUB-7`, `-8` lifted,
/// `-6` an own hero's part): from `last`, what its heroes' facts were made of when it was last
/// told, to `now`, what they are made of now (`h3_game::FactsInputs::details`), each own hero of
/// `now` whose details are not its details in `last` (a hero new to it with its details), on the
/// wire, by hero; none for a hero whose details the store lacks (as `observe` gives none).
pub fn details_changed(
    last: &h3_game::FactsInputs,
    now: &h3_game::FactsInputs,
) -> Vec<DetailsTold> {
    let was = |hero| {
        last.details()
            .find(|&(h, _)| h == hero)
            .and_then(|(_, details)| details)
    };
    let mut told: Vec<DetailsTold> = (now.details())
        .filter_map(|(hero, details)| details.map(|details| (hero, details)))
        .filter(|&(hero, details)| was(hero) != Some(details))
        .map(|(hero, details)| DetailsTold {
            hero: hero.raw(),
            details: hero_details(details),
        })
        .collect();
    // A hero's id is unique (ADR-0003 §9).
    let _ = h3_kernel::order::sort_by_unique_key(&mut told, |t| t.hero);
    told
}

/// What `viewer` sees now that it did not see through `since`, an earlier explored grid of its
/// own, on the wire (`h3_game::reveal`, SRV-Q26 (a); E16 M5 T5c).
pub fn reveal(
    state: &GameState,
    rules: &GameRuleset,
    viewer: Viewer,
    since: &h3_game::BitGrid,
) -> GameReveal {
    reveal_view(&h3_game::reveal(state, rules, viewer, since))
}

/// A game reveal on the wire.
pub(crate) fn reveal_view(r: &h3_game::GameReveal) -> GameReveal {
    let h3_game::GameReveal {
        adventure,
        heroes,
        towns,
        garrisons,
        lost_garrisons,
    } = r;
    let EngineAdventureReveal {
        viewer,
        tiles,
        heroes: seen,
        objects: newly,
        boats,
        towns: ids,
        lost,
    } = adventure;
    let (palette, areas) = revealed(tiles);
    GameReveal {
        adventure: AdventureReveal {
            viewer: viewer.raw(),
            palette,
            areas,
            heroes: seen.iter().map(map_hero).collect(),
            objects: objects(newly),
            boats: boats.iter().map(boat).collect(),
            towns: ids.iter().map(|&t| t.raw()).collect(),
            // The session's (E24 M8 T2b2): the engine's state holds no pictures.
            pictures: Pictures::default(),
        },
        heroes: heroes.iter().map(hero_info).collect(),
        towns: towns.iter().map(town).collect(),
        garrisons: map_garrisons(garrisons),
        lost: LostView {
            heroes: lost.heroes.iter().map(|hero| hero.raw()).collect(),
            objects: lost.objects.iter().copied().map(object_ref).collect(),
            boats: lost.boats.iter().copied().map(pos).collect(),
            towns: lost.towns.iter().map(|t| t.raw()).collect(),
            garrisons: lost_garrisons.iter().copied().map(object_ref).collect(),
        },
    }
}

/// A trade on the wire.
pub(crate) fn trade_view(trade: h3_game::Trade) -> Trade {
    let h3_game::Trade {
        heroes,
        players,
        visited,
    } = trade;
    Trade {
        heroes: heroes.map(HeroId::raw),
        players: players.map(PlayerId::raw),
        visited,
    }
}

/// A game observation on the wire.
pub(crate) fn observation(o: &h3_game::GameObservation) -> GameObservation {
    let h3_game::GameObservation {
        viewer,
        day,
        month,
        week,
        month_name,
        week_name,
        players,
        turn_group,
        treasury,
        events_today,
        decision,
        trade,
        heroes,
        hero_looks,
        hero_list,
        town_list,
        adventure,
        towns,
        garrisons,
        tavern,
        battle,
        days_without_town,
        quick_combat,
        bonus_artifact,
        result,
        conditions,
        score,
        end_town: ended,
        obelisks,
        quests,
    } = o;
    GameObservation {
        viewer: viewer.raw(),
        day: *day,
        month: month_kind(*month),
        week: week_kind(*week),
        month_name: *month_name,
        week_name: *week_name,
        players: players
            .iter()
            .map(
                |&PlayerView {
                     colour,
                     team,
                     acting,
                     human,
                     defeated,
                     handicap,
                     bonus,
                     faction,
                 }| Player {
                    colour,
                    team,
                    acting,
                    human,
                    defeated: defeated.map(defeat),
                    handicap: handicap_wire(handicap),
                    bonus: bonus.map(start_bonus),
                    faction: faction.map(Handle::raw),
                },
            )
            .collect(),
        turn_group: turn_group.iter().map(|p| p.raw()).collect(),
        treasury: treasury.clone(),
        events_today: events_today.clone(),
        decision: decision.as_ref().map(decision_view),
        trade: trade.map(trade_view),
        heroes: heroes.iter().map(hero_info).collect(),
        hero_looks: looks_wire(hero_looks),
        hero_list: hero_list.iter().map(|hero| hero.raw()).collect(),
        town_list: town_list.iter().map(|town| town.raw()).collect(),
        adventure: adventure_view(adventure),
        towns: towns.iter().map(town).collect(),
        garrisons: map_garrisons(garrisons),
        tavern: tavern.each_ref().map(|view| view.as_ref().map(tavern_hero)),
        battle: battle.as_ref().map(crate::map::observation),
        days_without_town: *days_without_town,
        quick_combat: *quick_combat,
        bonus_artifact: bonus_artifact.map(start_artifact),
        result: result.map(game_result),
        conditions: conditions_view(*conditions),
        score: score.map(score_wire),
        end_town: ended.as_ref().map(end_town),
        obelisks: obelisk_count(*obelisks),
        quests: quest_log(quests),
    }
}

/// A quest log on the wire (ADV-QST-011; E12 T17, v136).
fn quest_log(entries: &[EngineQuestEntry]) -> Vec<QuestLogEntry> {
    entries.iter().map(quest_entry).collect()
}

/// A quest of the log on the wire (ADV-QST-011; E12 T17, v136).
fn quest_entry(e: &EngineQuestEntry) -> QuestLogEntry {
    let EngineQuestEntry {
        object_type,
        anchor,
        mission,
        deadline,
        reward: r,
        variant,
        seer,
        hero,
    } = e;
    QuestLogEntry {
        object_type: object_type.raw(),
        anchor: pos(*anchor),
        mission: quest_mission(mission),
        deadline: *deadline,
        reward: r.as_ref().map(reward),
        variant: *variant,
        seer: *seer,
        hero: hero.map(HeroId::raw),
    }
}

/// A quest's mission as the log tells it, on the wire (ADV-QST-011; E12 T17, v136).
fn quest_mission(m: &MissionView) -> QuestMission {
    match m {
        MissionView::Level(level) => QuestMission::Level { level: *level },
        MissionView::Primary(primary) => QuestMission::Primary { primary: *primary },
        MissionView::DefeatHero(hero_type) => QuestMission::DefeatHero {
            hero_type: hero_type.map(HeroTypeId::raw),
        },
        MissionView::DefeatMonster(monster) => QuestMission::DefeatMonster {
            monster: monster.map(|(creature, anchor)| QuestMonster {
                creature: creature.raw(),
                anchor: pos(anchor),
            }),
        },
        MissionView::Artifacts(artifacts) => QuestMission::Artifacts {
            artifacts: artifacts.iter().map(|a| a.raw()).collect(),
        },
        MissionView::Creatures(creatures) => QuestMission::Creatures {
            creatures: (creatures.iter())
                .map(|&(creature, count)| CreatureCount {
                    creature: creature.raw(),
                    count,
                })
                .collect(),
        },
        MissionView::Resources(resources) => QuestMission::Resources {
            resources: amounts(resources),
        },
        MissionView::Hero(hero_type) => QuestMission::Hero {
            hero_type: hero_type.raw(),
        },
        MissionView::Player(player) => QuestMission::Player {
            player: player.raw(),
        },
    }
}

/// A player's count of the Obelisks on the wire (TWN-VEW-007; E09 T81b1, v125).
pub(super) const fn obelisk_count(
    h3_game::ObeliskCount { visited, numbered }: h3_game::ObeliskCount,
) -> ObeliskCount {
    ObeliskCount { visited, numbered }
}

/// The name of the town that ended the game on the wire (E24 M8 T10, v163).
pub(super) fn end_town(town: &h3_game::EndTown) -> EndTown {
    EndTown {
        name: town.name.clone(),
        listed: town.listed.map(listed_name),
    }
}

/// A listed town name's place on the wire (E09 T88).
const fn listed_name((record, index): (FactionId, u8)) -> ListedName {
    ListedName {
        faction: record.raw(),
        index,
    }
}

/// A won game's score on the wire (GAM-SCO-001, -002; E10 T10c, v100).
pub(super) const fn score_wire(h3_game::Score { base, total }: h3_game::Score) -> Score {
    Score { base, total }
}

/// The scenario's conditions on the wire (E10 T10a2b, v95): every field by its handle or id.
fn conditions_view(c: h3_game::ConditionsView) -> Conditions {
    use h3_game::{GoalView, LossView, VictoryView};
    Conditions {
        victory: match c.victory {
            VictoryView::Standard => Victory::Standard {},
            VictoryView::Special {
                goal,
                standard_also,
                computers_too,
            } => Victory::Special {
                goal: match goal {
                    GoalView::Artifact(artifact) => Goal::Artifact {
                        artifact: artifact.raw(),
                    },
                    GoalView::Creatures { creature, count } => Goal::Creatures {
                        creature: creature.raw(),
                        count,
                    },
                    GoalView::Resources { resource, amount } => Goal::Resources {
                        resource: resource.raw(),
                        amount,
                    },
                    GoalView::Upgrade { town, hall, fort } => Goal::Upgrade {
                        town: town.raw(),
                        hall,
                        fort,
                    },
                    GoalView::Grail { town } => Goal::Grail {
                        town: town.map(TownId::raw),
                    },
                    GoalView::Hero(hero_type) => Goal::Hero {
                        hero_type: hero_type.map(HeroTypeId::raw),
                    },
                    GoalView::Capture(town) => Goal::Capture { town: town.raw() },
                    GoalView::Monster => Goal::Monster {},
                    GoalView::Dwellings => Goal::Dwellings {},
                    GoalView::Mines => Goal::Mines {},
                    GoalView::Transport { artifact, town } => Goal::Transport {
                        artifact: artifact.raw(),
                        town: town.raw(),
                    },
                },
                standard_also,
                computers_too,
            },
        },
        loss: match c.loss {
            LossView::Standard => Loss::Standard {},
            LossView::Town(town) => Loss::Town { town: town.raw() },
            LossView::Hero(hero_type) => Loss::Hero {
                hero_type: hero_type.map(HeroTypeId::raw),
            },
            LossView::Time { days } => Loss::Time { days },
        },
    }
}

/// A player's defeat on the wire (E10 T4, v92).
const fn defeat(h3_game::Defeat { day, why }: h3_game::Defeat) -> Defeat {
    Defeat {
        day,
        why: defeat_reason(why),
    }
}

/// A player's handicap on the wire (GAM-HCP-001; E10 T15c, v110).
pub(super) const fn handicap_wire(handicap: h3_game::Handicap) -> Handicap {
    match handicap {
        h3_game::Handicap::None => Handicap::None,
        h3_game::Handicap::Mild => Handicap::Mild,
        h3_game::Handicap::Severe => Handicap::Severe,
    }
}

/// The viewer's own starting bonus's treasure (GAM-BON-004, v167).
fn start_artifact(given: h3_game::BonusArtifact) -> BonusArtifact {
    BonusArtifact {
        hero: given.hero.raw(),
        artifact: given.artifact.raw(),
        place: command::artifact_place(given.place),
    }
}

/// A player's drawn starting bonus on the wire (GAM-BON-001 to -004; E10 T15c, v110).
pub(super) const fn start_bonus(bonus: h3_game::Bonus) -> StartBonus {
    match bonus {
        h3_game::Bonus::Artifact => StartBonus::Artifact,
        h3_game::Bonus::Gold => StartBonus::Gold,
        h3_game::Bonus::Resource => StartBonus::Resource,
    }
}

/// Why a player was defeated, on the wire (E10 T4, v92).
pub(super) const fn defeat_reason(why: h3_game::DefeatReason) -> DefeatReason {
    match why {
        h3_game::DefeatReason::NoHeroNoTown => DefeatReason::NoHeroNoTown,
        h3_game::DefeatReason::DaysOut => DefeatReason::DaysOut,
    }
}

/// The game's result on the wire (E10 T4, v92; the scenario's conditions since v96, E10 T10b1a).
pub(super) const fn game_result(
    h3_game::GameResult { winner, why }: h3_game::GameResult,
) -> GameResult {
    GameResult {
        winner,
        why: match why {
            h3_game::EndReason::Conquest => EndReason::Conquest,
            h3_game::EndReason::NoHumanLeft => EndReason::NoHumanLeft,
            h3_game::EndReason::Goal { goal, player } => EndReason::Goal {
                goal: goal_kind(goal),
                player: player.raw(),
            },
            h3_game::EndReason::Lost { loss, player } => EndReason::Lost {
                loss: match loss {
                    h3_game::LossKind::Town => LossKind::Town,
                    h3_game::LossKind::Hero => LossKind::Hero,
                },
                player: player.raw(),
            },
            h3_game::EndReason::TimeOut => EndReason::TimeOut,
        },
    }
}

/// A goal's kind on the wire (E10 T10b1a, v96).
const fn goal_kind(goal: h3_game::GoalKind) -> GoalKind {
    match goal {
        h3_game::GoalKind::Artifact => GoalKind::Artifact,
        h3_game::GoalKind::Creatures => GoalKind::Creatures,
        h3_game::GoalKind::Resources => GoalKind::Resources,
        h3_game::GoalKind::Upgrade => GoalKind::Upgrade,
        h3_game::GoalKind::Grail => GoalKind::Grail,
        h3_game::GoalKind::Hero => GoalKind::Hero,
        h3_game::GoalKind::Capture => GoalKind::Capture,
        h3_game::GoalKind::Monster => GoalKind::Monster,
        h3_game::GoalKind::Dwellings => GoalKind::Dwellings,
        h3_game::GoalKind::Mines => GoalKind::Mines,
        h3_game::GoalKind::Transport => GoalKind::Transport,
    }
}

/// A tavern hero's parts without a list on the wire (protocol v70, E09 T37a).
pub(super) const fn tavern_head(h: EngineTavernHero) -> TavernHeroHead {
    let EngineTavernHero {
        id,
        hero_type,
        level,
        experience,
        primary,
        mana,
        carried,
        formation,
        tactics,
    } = h;
    TavernHeroHead {
        id: id.raw(),
        hero_type: hero_type.raw(),
        level,
        experience,
        primary,
        mana,
        carried,
        formation: formation_of(formation),
        tactics,
    }
}

/// A part of a tavern hero's view on the wire (protocol v70).
pub(super) fn tavern_part(part: EngineTavernPart) -> TavernPart {
    match part {
        EngineTavernPart::Stack(stack) => TavernPart::Stack {
            stack: army_stack(stack),
        },
        EngineTavernPart::Skill { skill, level } => TavernPart::Skill {
            skill: SkillLevel {
                skill: skill.raw(),
                level,
            },
        },
        EngineTavernPart::Artifact { place, artifact: a } => TavernPart::Artifact {
            place: command::artifact_place(place),
            artifact: artifact(a),
        },
    }
}

/// A part of a hired hero's details on the wire (protocol v71, E09 T38a1).
pub(super) const fn hired_part(part: EngineHiredPart) -> HiredPart {
    match part {
        EngineHiredPart::Details {
            offered: EngineLevels { wisdom, school },
            positions,
        } => HiredPart::Details {
            offered: OfferLevels { wisdom, school },
            positions,
        },
        EngineHiredPart::Carried(a) => HiredPart::Carried {
            artifact: artifact(a),
        },
        EngineHiredPart::Spell(spell) => HiredPart::Spell { spell: spell.raw() },
        EngineHiredPart::Patrol(held) => HiredPart::Patrol {
            patrol: patrol(held),
        },
    }
}

/// A hero's patrol on the wire (protocol v154, E12 T40).
const fn patrol(held: EnginePatrol) -> Patrol {
    let EnginePatrol { centre, radius } = held;
    Patrol {
        centre: pos(centre),
        radius,
    }
}

/// A row of the Thieves' Guild on the wire (protocol v74, E09 T39b2).
const fn guild_row(row: EngineGuildRow) -> GuildRow {
    match row {
        EngineGuildRow::Towns => GuildRow::Towns,
        EngineGuildRow::Heroes => GuildRow::Heroes,
        EngineGuildRow::Gold => GuildRow::Gold,
        EngineGuildRow::Common => GuildRow::Common,
        EngineGuildRow::Rare => GuildRow::Rare,
        EngineGuildRow::Obelisks => GuildRow::Obelisks,
        EngineGuildRow::Artifacts => GuildRow::Artifacts,
        EngineGuildRow::Army => GuildRow::Army,
        EngineGuildRow::Income => GuildRow::Income,
    }
}

/// A player's kind on the wire (protocol v164, E31 T7f4).
const fn player_kind(kind: EnginePlayerKind) -> PlayerKind {
    match kind {
        EnginePlayerKind::Warrior => PlayerKind::Warrior,
        EnginePlayerKind::Builder => PlayerKind::Builder,
        EnginePlayerKind::Explorer => PlayerKind::Explorer,
        EnginePlayerKind::Human => PlayerKind::Human,
    }
}

/// What the guild shows of a player on the wire (protocol v74; its kind since v164).
fn guild_player(
    EngineGuildPlayer {
        hero,
        kind,
        creature,
    }: EngineGuildPlayer,
) -> GuildPlayer {
    GuildPlayer {
        hero: hero.map(
            |EngineGuildHero {
                 hero,
                 hero_type,
                 skills,
             }| GuildHero {
                hero: hero.map(HeroId::raw),
                hero_type: hero_type.raw(),
                skills,
            },
        ),
        kind: kind.map(player_kind),
        creature: creature.map(CreatureTypeId::raw),
    }
}

/// A part of the Thieves' Guild on the wire (protocol v74, E09 T39b2).
pub(super) fn guild_part(part: EngineGuildPart) -> GuildPart {
    match part {
        EngineGuildPart::Place { row, of, place } => GuildPart::Place {
            row: guild_row(row),
            of: of.raw(),
            place,
        },
        EngineGuildPart::Player { of, shown } => GuildPart::Player {
            of: of.raw(),
            shown: guild_player(shown),
        },
    }
}

/// The Thieves' Guild on the wire (protocol v74, E09 T39b2): the guild query's answer.
pub(crate) fn thieves_guild(view: &ThievesGuildView) -> ThievesGuild {
    ThievesGuild {
        level: view.level,
        rows: (view.rows.iter())
            .map(|ranking| GuildRanking {
                row: guild_row(ranking.row),
                places: ranking.places.clone(),
            })
            .collect(),
        of: view.of.iter().map(|p| p.raw()).collect(),
        players: view.players.iter().copied().map(guild_player).collect(),
    }
}

/// A tavern hero on the wire (protocol v70): its head, then its lists as its parts give them.
fn tavern_hero(view: &EngineTavernView) -> TavernHero {
    let mut hero = TavernHero {
        hero: tavern_head(view.hero),
        army: Vec::new(),
        skills: Vec::new(),
        artifacts: Vec::new(),
    };
    for part in view.parts() {
        hero.see(tavern_part(part));
    }
    hero
}

/// A formation on the wire.
const fn formation_of(formation: EngineFormation) -> Formation {
    match formation {
        EngineFormation::Loose => Formation::Loose,
        EngineFormation::Tight => Formation::Tight,
    }
}

/// A month's kind on the wire.
const fn month_kind(month: MonthKind) -> Month {
    match month {
        MonthKind::Normal => Month::Normal {},
        MonthKind::Creature(creature) => Month::Creature {
            creature: creature.raw(),
        },
        MonthKind::Plague => Month::Plague {},
    }
}

/// A week's kind on the wire; a building's week's creatures its line's steps as listed
/// (`h3_towns::WeekKind::steps`: to the last present step, at least two; v141, E09 T91e).
fn week_kind(week: WeekKind) -> Week {
    match week {
        WeekKind::Normal => Week::Normal {},
        WeekKind::Creature(creature) => Week::Creature {
            creature: creature.raw(),
        },
        WeekKind::Of { bonus, .. } => Week::Of {
            creatures: week
                .steps()
                .iter()
                .map(|step| step.map(CreatureTypeId::raw))
                .collect(),
            bonus,
        },
    }
}

/// An open decision on the wire.
fn decision_view(d: &DecisionView) -> Decision {
    match d {
        DecisionView::Offer {
            offer: o,
            guards,
            asking,
            experience,
        } => Decision::Offer {
            offer: offer(o, guards.as_ref(), *asking, *experience),
        },
        DecisionView::LevelUp(LevelUpView {
            hero,
            level,
            primary,
            offers,
            levels,
        }) => Decision::LevelUp {
            level_up: LevelUp {
                hero: hero.raw(),
                level: *level,
                primary: primary_skill(*primary),
                offers: offers.map(Handle::raw),
                levels: *levels,
            },
        },
        DecisionView::Meeting { heroes } => Decision::Meeting {
            heroes: heroes.map(HeroId::raw),
        },
        DecisionView::ArmyDialog { hero, group, mine } => Decision::ArmyDialog {
            hero: hero.raw(),
            group: army(group),
            mine: mine.map(object_ref),
        },
        DecisionView::Choice(c) => Decision::Choice { choice: choice(c) },
        DecisionView::University { visit, slots } => {
            let EngineVisit {
                hero,
                place,
                skills,
                price,
            } = visit;
            Decision::University {
                visit: UniversityVisit {
                    hero: hero.raw(),
                    place: university_seen(*place),
                    skills: skills.iter().map(|&s| s.raw()).collect(),
                    price: amounts(price),
                },
                slots: slots
                    .iter()
                    .map(|slot| match slot {
                        EngineSlot::Known => SlotState::Known,
                        EngineSlot::NoRoom => SlotState::NoRoom,
                        EngineSlot::Barred => SlotState::Barred,
                        EngineSlot::Open => SlotState::Open,
                    })
                    .collect(),
            }
        }
        DecisionView::Hire(h) => Decision::Hire { hire: hire(h) },
        DecisionView::Exchange {
            hero,
            object,
            removable,
            army: stacks,
        } => Decision::Exchange {
            hero: hero.raw(),
            object: object_ref(*object),
            removable: *removable,
            army: army(stacks),
        },
        DecisionView::Tavern {
            hero,
            object_type,
            anchor,
        } => Decision::Tavern {
            hero: hero.raw(),
            object: object_ref((*object_type, *anchor)),
        },
        DecisionView::Market(view) => Decision::Market {
            market: market(view),
        },
        DecisionView::Altar(view) => Decision::Altar { altar: altar(view) },
        DecisionView::HillFort(view) => Decision::HillFort {
            fort: hill_fort(view),
        },
        // F5 (v112).
        DecisionView::Walk { hero } => Decision::Walk { hero: hero.raw() },
    }
}

/// A Hill Fort's decision on the wire (E08 T134b1, v77).
fn hill_fort(view: &HillFortView) -> HillFortWindow {
    let state = |state: h3_game::HillFortState| match state {
        h3_game::HillFortState::NoUpgrade => HillFortState::NoUpgrade {},
        h3_game::HillFortState::Affordable => HillFortState::Affordable {},
        h3_game::HillFortState::TooDear => HillFortState::TooDear {},
    };
    HillFortWindow {
        hero: view.hero.raw(),
        object: object_ref((view.object_type, view.anchor)),
        rows: view
            .rows
            .iter()
            .map(|row| HillFortRow {
                slot: row.row.slot,
                creature: row.row.creature.raw(),
                count: row.row.count,
                upgrade: row.row.upgrade.map(|upgrade| upgrade.raw()),
                price: amounts(&row.row.price),
                state: state(row.state),
            })
            .collect(),
        all: amounts(&view.all),
        all_state: state(view.all_state),
    }
}

/// An Altar's decision on the wire (E08 T134a, v76).
fn altar(view: &AltarView) -> AltarWindow {
    let offers = &view.offers;
    AltarWindow {
        hero: view.hero.raw(),
        object: object_ref((view.object_type, view.anchor)),
        artifacts: offers.screens.artifacts,
        creatures: offers.screens.creatures,
        places: offers.places,
        items: offers
            .artifacts
            .iter()
            .map(|item| AltarItem {
                place: command::artifact_place(item.place),
                artifact: item.artifact.raw(),
                experience: item.experience,
            })
            .collect(),
        stacks: offers
            .stacks
            .iter()
            .map(|stack| AltarStack {
                slot: stack.slot,
                each: stack.each,
                most: stack.most,
                experience: stack.experience,
            })
            .collect(),
        to_next_level: offers.to_next_level,
    }
}

/// A market's decision on the wire (E08 T133b, v75).
fn market(view: &MarketView) -> MarketWindow {
    let lot = |l: h3_game::Lot| Lot {
        give: l.give,
        take: l.take,
    };
    let offers = &view.offers;
    MarketWindow {
        hero: view.hero.map(HeroId::raw),
        place: market_seen(view.place),
        screens: offers
            .screens
            .iter()
            .map(|screen| match screen {
                EngineScreen::Trade => MarketScreen::Trade,
                EngineScreen::Transfer => MarketScreen::Transfer,
                EngineScreen::Sell => MarketScreen::Sell,
                EngineScreen::Buy => MarketScreen::Buy,
                EngineScreen::SellArtifact => MarketScreen::SellArtifact,
            })
            .collect(),
        count: offers.count,
        trades: offers
            .trades
            .iter()
            .map(|t| TradeLot {
                give: t.give.raw(),
                take: t.take.raw(),
                lot: lot(t.lot),
            })
            .collect(),
        sales: offers
            .sales
            .iter()
            .map(|sale| SaleLots {
                slot: sale.slot,
                lots: sale
                    .lots
                    .iter()
                    .map(|&(resource, l)| ResourceLot {
                        resource: resource.raw(),
                        lot: lot(l),
                    })
                    .collect(),
            })
            .collect(),
        stock: stock_entries(&offers.stock),
        artifact_sales: artifact_sales(&offers.artifacts),
        recipients: view.recipients.iter().map(|p| p.raw()).collect(),
    }
}

/// A market's stock on the wire: each entry's artifact (none once bought) and price per resource.
fn stock_entries(stock: &[h3_game::StockEntry]) -> Vec<StockEntry> {
    stock
        .iter()
        .map(|entry| StockEntry {
            artifact: entry.artifact.map(Handle::raw),
            prices: amounts(&entry.prices),
        })
        .collect()
}

/// A town window's artifacts' sale on the wire: each place that sells, its artifact and price.
fn artifact_sales(sales: &[h3_game::ArtifactSaleOffer]) -> Vec<ArtifactSale> {
    sales
        .iter()
        .map(|sale| ArtifactSale {
            place: command::artifact_place(sale.place),
            artifact: sale.artifact.raw(),
            prices: amounts(&sale.prices),
        })
        .collect()
}

/// An offer on the wire, with the first stack of the guards its question names (E24 M8 T3b), the
/// monsters that ask gold to join (E24 L5) or what a quest's reward's `experience` gives the hero
/// (E24 L9b): its own text, if the map gives one, is the session's to tell
/// (`session::game::texts`).
fn offer(
    o: &EngineOffer,
    guards: Option<&EngineGuardsSeen>,
    asking: Option<(CreatureTypeId, u32)>,
    experience: u32,
) -> Offer {
    let EngineOffer {
        hero,
        object_type,
        anchor,
        kind,
    } = o;
    Offer {
        hero: hero.raw(),
        object_type: object_type.raw(),
        anchor: pos(*anchor),
        kind: match kind {
            EngineOfferKind::Reveal { price } => OfferKind::Reveal {
                price: amounts(price),
            },
            EngineOfferKind::Pass => OfferKind::Pass {},
            EngineOfferKind::Join => OfferKind::Join {},
            EngineOfferKind::JoinForGold { price } => OfferKind::JoinForGold {
                price: amounts(price),
                asking: asking.map(|(creature, count)| CreatureCount {
                    creature: creature.raw(),
                    count,
                }),
            },
            EngineOfferKind::Pursue => OfferKind::Pursue {},
            EngineOfferKind::Fight => OfferKind::Fight {
                text: None,
                guards: guards.map(|g| GuardsSeen {
                    creature: g.creature.raw(),
                    count_word: g.count_word,
                }),
            },
            EngineOfferKind::Gift { price } => OfferKind::Gift {
                price: amounts(price),
            },
            EngineOfferKind::Search => OfferKind::Search {},
            EngineOfferKind::OpenBox => OfferKind::OpenBox { text: None },
            EngineOfferKind::SearchPyramid => OfferKind::SearchPyramid {},
            EngineOfferKind::Boat { price } => OfferKind::Boat {
                price: amounts(price),
            },
            EngineOfferKind::Hire { creatures } => OfferKind::Hire {
                creatures: creatures.iter().map(|&c| c.raw()).collect(),
            },
            EngineOfferKind::Guarded {
                creature,
                count_word,
            } => OfferKind::Guarded {
                creature: creature.raw(),
                count_word: *count_word,
            },
            // The map's own text the session's (v173).
            EngineOfferKind::Quest { reward: r, price } => OfferKind::Quest {
                text: None,
                experience,
                reward: r.as_deref().map(reward),
                price: amounts(price),
            },
        },
    }
}

/// A reward record on the wire (E12 T15a, v134).
fn reward(r: &RewardRecord) -> Reward {
    let RewardRecord {
        hero:
            HeroReward {
                experience,
                primary,
                skills,
                mana,
                morale,
                luck,
                artifacts,
                spells,
            },
        resources,
        creatures,
    } = r;
    Reward {
        experience: *experience,
        primary: *primary,
        skills: skills
            .iter()
            .map(|&(skill, level)| SkillLevel {
                skill: skill.raw(),
                level,
            })
            .collect(),
        mana: *mana,
        morale: *morale,
        luck: *luck,
        artifacts: artifacts.iter().map(|a| a.raw()).collect(),
        spells: spells.iter().map(|s| s.raw()).collect(),
        resources: resources
            .iter()
            .map(|&(resource, amount)| ResourceChange {
                resource: resource.raw(),
                amount,
            })
            .collect(),
        creatures: creatures.iter().copied().map(army_stack).collect(),
    }
}

/// A primary skill on the wire.
const fn primary_skill(skill: EnginePrimary) -> PrimarySkill {
    match skill {
        EnginePrimary::Attack => PrimarySkill::Attack,
        EnginePrimary::Defense => PrimarySkill::Defense,
        EnginePrimary::Power => PrimarySkill::Power,
        EnginePrimary::Knowledge => PrimarySkill::Knowledge,
    }
}

/// A visit's choice on the wire.
fn choice(c: &EngineChoice) -> Choice {
    let EngineChoice {
        hero,
        object_type,
        anchor,
        kind,
    } = c;
    Choice {
        hero: hero.raw(),
        object_type: object_type.raw(),
        anchor: pos(*anchor),
        kind: match kind {
            EngineChoiceKind::Chest { gold, experience } => ChoiceKind::Chest {
                gold: amount(*gold),
                experience: *experience,
            },
            EngineChoiceKind::Primary {
                skills,
                amount: gain,
                price,
                leave,
            } => ChoiceKind::Primary {
                skills: skills.map(primary_skill),
                amount: *gain,
                price: amounts(price),
                leave: *leave,
            },
        },
    }
}

/// A hire dialog on the wire.
fn hire(h: &HireView) -> Hire {
    let HireView {
        target,
        source,
        creatures,
    } = h;
    Hire {
        target: hire_target(*target),
        source: hire_seen(*source),
        creatures: creatures
            .iter()
            .map(
                |EngineCreature {
                     creature,
                     count,
                     cost,
                 }| HireCreature {
                    creature: creature.raw(),
                    count: *count,
                    cost: amounts(cost),
                },
            )
            .collect(),
    }
}

/// The heroes' looks on the wire (protocol v114, E24 M6 T3a; GAM-HER-006).
fn looks_wire(looks: &h3_game::HeroLooks) -> HeroLooks {
    let look = |l: &h3_game::HeroLook| HeroLook {
        name: l.name.clone(),
        portrait: l.portrait,
    };
    HeroLooks {
        types: looks
            .types
            .iter()
            .map(|(hero_type, l)| TypeLook {
                hero_type: hero_type.raw(),
                look: look(l),
            })
            .collect(),
        heroes: looks
            .heroes
            .iter()
            .map(|(hero, l)| OwnLook {
                hero: hero.raw(),
                look: look(l),
            })
            .collect(),
    }
}

/// What a viewer knows of a hero on the wire.
fn hero_info(h: &EngineInfo) -> HeroInfo {
    let EngineInfo {
        id,
        hero_type,
        details,
        quick,
        facts,
    } = h;
    HeroInfo {
        id: id.raw(),
        hero_type: hero_type.raw(),
        details: details.as_deref().map(hero_details),
        quick: quick.as_ref().map(quick_view),
        facts: facts.as_ref().map(hero_facts),
    }
}

/// Another player's hero's quick view on the wire (protocol v146, E12 T32, ADV-INF-007).
fn quick_view(q: &EngineQuick) -> HeroQuickView {
    let EngineQuick {
        level,
        stacks,
        facts,
        army,
    } = q;
    HeroQuickView {
        level: *level,
        stacks: stacks.iter().copied().map(garrison_stack).collect(),
        facts: facts.map(quick_facts),
        army: army
            .as_ref()
            .map(|army| army.iter().copied().map(army_stack).collect()),
    }
}

/// A hero's facts on its quick view's top level, on the wire (protocol v146, E12 T32).
pub(crate) const fn quick_facts(
    EngineQuickFacts {
        primary,
        mana,
        morale,
        luck,
    }: EngineQuickFacts,
) -> QuickFacts {
    QuickFacts {
        primary,
        mana,
        morale,
        luck,
    }
}

/// An own hero's facts on the wire (protocol v108, E24 M6 T1b1; the hero's own since v114).
fn hero_facts(f: &EngineFacts) -> HeroFacts {
    HeroFacts {
        primary: f.primary,
        morale: f.morale,
        luck: f.luck,
        mana_max: f.mana_max,
        morale_luck: f
            .morale_luck
            .iter()
            .filter_map(super::morale_luck)
            .collect(),
        alliance: f.alliance,
        stacks: f.stacks.iter().map(stack_facts).collect(),
    }
}

/// A stack's facts on the wire (protocol v108).
const fn stack_facts(s: &h3_game::StackFacts) -> StackFacts {
    StackFacts {
        slot: s.slot,
        attack: s.attack,
        defense: s.defense,
        damage: s.damage,
        health: s.health,
        speed: s.speed,
        morale: s.morale,
        luck: s.luck,
    }
}

/// A part of the meeting's ally's hero on the wire (protocol v89, E10 T3b1).
pub(super) fn meeting_part(part: EngineMeetingPart) -> MeetingPart {
    match part {
        EngineMeetingPart::Head {
            level,
            experience,
            primary,
            mana,
            offered: EngineLevels { wisdom, school },
            positions,
        } => MeetingPart::Head {
            level,
            experience,
            primary,
            mana,
            offered: OfferLevels { wisdom, school },
            positions,
        },
        EngineMeetingPart::Stack(stack) => MeetingPart::Stack {
            stack: army_stack(stack),
        },
        EngineMeetingPart::Skill { skill, level } => MeetingPart::Skill {
            skill: SkillLevel {
                skill: skill.raw(),
                level,
            },
        },
        EngineMeetingPart::Artifact { place, artifact: a } => MeetingPart::Artifact {
            place: command::artifact_place(place),
            artifact: artifact(a),
        },
        EngineMeetingPart::Spell(spell) => MeetingPart::Spell { spell: spell.raw() },
    }
}

/// A hero's details on the wire.
fn hero_details(d: &EngineDetails) -> HeroDetails {
    let EngineDetails {
        hero_type,
        level,
        experience,
        offered,
        primary,
        skills,
        worn,
        backpack,
        spells,
        mana,
    } = d;
    let EngineLevels { wisdom, school } = *offered;
    HeroDetails {
        hero_type: hero_type.raw(),
        level: *level,
        experience: *experience,
        offered: OfferLevels { wisdom, school },
        primary: *primary,
        skills: skills
            .iter()
            .map(|&(skill, level)| SkillLevel {
                skill: skill.raw(),
                level,
            })
            .collect(),
        worn: worn.iter().map(|a| a.map(artifact)).collect(),
        backpack: backpack.iter().copied().map(artifact).collect(),
        spells: spells.iter().map(|&s| s.raw()).collect(),
        mana: *mana,
    }
}

/// What an ally's hero's hero screen shows on the wire (TWN-VEW-009): its details but what the
/// screen does not show (the levels last offered, the base primary skills, the spells), its facts,
/// its formation, its tactics flag and its owner's quest log.
fn ally_screen(
    details: &EngineDetails,
    facts: &h3_game::HeroFacts,
    (formation, tactics): (EngineFormation, bool),
    quests: &[EngineQuestEntry],
) -> AllyScreen {
    let HeroDetails {
        level,
        experience,
        skills,
        worn,
        backpack,
        mana,
        ..
    } = hero_details(details);
    AllyScreen {
        level,
        experience,
        skills,
        worn,
        backpack,
        mana,
        facts: hero_facts(facts),
        formation: formation_of(formation),
        tactics,
        quests: quest_log(quests),
    }
}

/// An ally's hero at a town on the wire ([`AllyHero`], v165; E24 M7 T9, TWN-VEW-009): the engine's
/// [`h3_game::AllyHeroView`], what its hero screen shows as [`ally_screen`] tells it.
pub(super) fn ally_hero(view: &h3_game::AllyHeroView) -> AllyHero {
    AllyHero {
        hero: view.id.raw(),
        hero_type: view.hero_type.raw(),
        army: view.army.iter().copied().map(army_stack).collect(),
        seen: match &view.seen {
            h3_game::AllySeen::Visitor {
                stacks,
                book,
                screen,
            } => AllySeen::Visitor {
                stacks: stacks.iter().map(stack_facts).collect(),
                book: *book,
                screen: ally_screen(
                    &screen.details,
                    &screen.facts,
                    (screen.formation, screen.tactics),
                    &screen.quests,
                ),
            },
            h3_game::AllySeen::Held {
                details,
                facts,
                formation,
                tactics,
                quests,
            } => {
                let AllyScreen {
                    level,
                    experience,
                    skills,
                    worn,
                    backpack,
                    mana,
                    facts,
                    formation,
                    tactics,
                    quests,
                } = ally_screen(details, facts, (*formation, *tactics), quests);
                AllySeen::Held {
                    level,
                    experience,
                    skills,
                    worn,
                    backpack,
                    mana,
                    facts,
                    formation,
                    tactics,
                    quests,
                }
            }
        },
    }
}

/// A hero on the map's battle bonuses on the wire (v57, E08 T115a).
fn bonuses(b: &HeroBonuses) -> Bonuses {
    Bonuses {
        morale: b.morale,
        luck: b.luck,
        once: b.once.iter().copied().map(visit_bonus).collect(),
    }
}

/// A visit's battle bonus on the wire (v57).
pub(crate) const fn visit_bonus(b: EngineVisitBonus) -> VisitBonus {
    VisitBonus {
        mark: b.mark,
        morale: b.morale,
        luck: b.luck,
    }
}

/// An artifact on the wire.
const fn artifact(a: ArtifactInstance) -> Artifact {
    let ArtifactInstance { artifact, spell } = a;
    Artifact {
        artifact: artifact.raw(),
        spell: match spell {
            Some(s) => Some(s.raw()),
            None => None,
        },
    }
}

/// A town as its viewer sees it on the wire.
fn town(t: &TownView) -> Town {
    let TownView {
        town,
        anchor,
        owner,
        faction,
        name,
        listed,
        fort,
        capitol,
        built_today,
        garrison,
        owner_facts,
        buildings,
    } = t;
    Town {
        town: town.raw(),
        anchor: pos(*anchor),
        owner: owner.map(PlayerId::raw),
        faction: faction.raw(),
        name: name.clone(),
        listed: listed.map(listed_name),
        fort: fort_level(*fort),
        capitol: *capitol,
        built_today: *built_today,
        garrison: garrison_wire(garrison),
        owner_facts: owner_facts.as_ref().map(
            |TownOwnerView {
                 hall,
                 income,
                 garrison_hero,
             }| TownOwnerFacts {
                hall: *hall,
                income: amounts(income),
                garrison_hero: *garrison_hero,
            },
        ),
        buildings: buildings.map(town_buildings),
    }
}

/// A viewer's map garrisons on the wire, in their places' order ([`MapGarrison::place`]; the
/// engine's are in object order).
fn map_garrisons(views: &[MapGarrisonView]) -> Vec<MapGarrison> {
    let mut garrisons: Vec<MapGarrison> = views.iter().map(map_garrison).collect();
    let _ = h3_kernel::order::sort_by_unique_key(&mut garrisons, MapGarrison::place);
    garrisons
}

/// A map garrison as its viewer sees it on the wire.
fn map_garrison(v: &MapGarrisonView) -> MapGarrison {
    let MapGarrisonView {
        object_type,
        anchor,
        owner,
        garrison,
        removable,
    } = v;
    MapGarrison {
        object_type: object_type.raw(),
        anchor: pos(*anchor),
        owner: owner.map(PlayerId::raw),
        garrison: garrison_wire(garrison),
        removable: *removable,
    }
}

/// A garrison as a viewer's level shows it on the wire (a town's, a map garrison's).
fn garrison_wire(g: &GarrisonView) -> Garrison {
    let GarrisonView {
        level,
        stacks,
        army: by_slot,
    } = g;
    Garrison {
        level: *level,
        stacks: stacks.iter().copied().map(garrison_stack).collect(),
        army: by_slot.as_deref().map(army),
    }
}

/// A fort level on the wire: 0 none, 1 Fort, 2 Citadel, 3 Castle.
pub(crate) const fn fort_level(fort: FortLevel) -> u8 {
    match fort {
        FortLevel::None => 0,
        FortLevel::Fort => 1,
        FortLevel::Citadel => 2,
        FortLevel::Castle => 3,
    }
}

/// A garrison's stack as a viewer's level shows it, on the wire.
pub(crate) const fn garrison_stack(
    GarrisonStackView {
        creature,
        count_word,
        count,
    }: GarrisonStackView,
) -> GarrisonStack {
    GarrisonStack {
        creature: creature.raw(),
        count_word,
        count,
    }
}

/// A town's buildings as its owner sees them, on the wire.
pub(crate) fn town_buildings(
    TownBuildingsView {
        built,
        forbidden,
        available,
        portal,
        guild,
        aurora,
        vortex,
        pond,
        water,
    }: TownBuildingsView,
) -> TownBuildings {
    TownBuildings {
        built: WireU64(built.bits()),
        forbidden: WireU64(forbidden.bits()),
        available: available.as_slice().to_vec(),
        portal: portal.map(|summoned| Summoned {
            creature: summoned.creature.raw(),
            count: summoned.count,
        }),
        guild: [1, 2, 3, 4, 5]
            .map(|level| guild.level(level).flatten().map(SpellId::raw).collect()),
        aurora,
        vortex,
        pond: pond.map(|p| amount((p.resource, u32::from(p.amount)))),
        water,
    }
}

/// Amounts of resources on the wire.
fn amounts(price: &[(ResourceId, u32)]) -> Vec<Amount> {
    price.iter().copied().map(amount).collect()
}

/// An adventure observation on the wire.
pub(crate) fn adventure_view(o: &AdventureObservation) -> Adventure {
    let AdventureObservation {
        viewer,
        width,
        height,
        levels,
        stride,
        explored,
        fringe,
        tiles,
        heroes,
        objects,
        bought,
        keys,
        known,
        boats,
        kinds,
        garrison_heroes,
    } = o;
    let (palette, tiles) = packed(tiles);
    Adventure {
        viewer: viewer.raw(),
        width: *width,
        height: *height,
        levels: *levels,
        // At most 1 024: a width is a `u16`.
        stride: u16::try_from(*stride).unwrap_or(u16::MAX),
        explored: words(explored),
        fringe: words(fringe),
        palette,
        tiles,
        heroes: heroes.iter().map(map_hero).collect(),
        objects: crate::map::game::objects(objects),
        bought: bought.iter().map(|&t| t.raw()).collect(),
        keys: *keys,
        known: known.iter().map(known_object).collect(),
        boats: boats.iter().map(boat).collect(),
        kinds: kinds.iter().map(|&t| t.raw()).collect(),
        garrison_heroes: garrison_heroes
            .iter()
            .map(|g| GarrisonHero {
                town: g.town.raw(),
                id: g.id.raw(),
                own: own_map_hero(&g.own),
            })
            .collect(),
        // The session's (E24 M8 T2b2): the engine's state holds no pictures.
        pictures: Pictures::default(),
    }
}

/// The tiles whose sight changed as the wire packs them (E16 M5 T7a1): their distinct views in
/// the order of their first use in tile order, and for each level that has any, by level, the
/// smallest rectangle holding them, each tile's index among the views from 1 (0 for a tile of
/// the rectangle whose sight did not change).
fn revealed(tiles: &[EngineRevealedTile]) -> (Vec<RevealedView>, Vec<RevealedArea>) {
    let mut spans: BTreeMap<u8, Span> = BTreeMap::new();
    for &EngineRevealedTile { pos: at, .. } in tiles {
        let span = spans
            .entry(at.level)
            .or_insert(((at.x, at.x), (at.y, at.y)));
        let ((left, right), (top, bottom)) = span;
        (*left, *right) = ((*left).min(at.x), (*right).max(at.x));
        (*top, *bottom) = ((*top).min(at.y), (*bottom).max(at.y));
    }
    let mut index = BTreeMap::new();
    let mut palette = Vec::new();
    let areas = spans
        .into_iter()
        .map(|(level, ((left, right), (top, bottom)))| {
            let width = right - left + 1;
            let mut area = alloc::vec![0; usize::from(width) * (usize::from(bottom - top) + 1)];
            for &EngineRevealedTile {
                pos: at,
                explored,
                view,
            } in tiles.iter().filter(|t| t.pos.level == level)
            {
                let seen = RevealedView {
                    explored,
                    view: tile(view),
                };
                let n = *index.entry(seen).or_insert_with(|| {
                    palette.push(seen);
                    // At most one per tile, which a map's `u16` sides and `u8` levels bound.
                    u32::try_from(palette.len()).unwrap_or(u32::MAX)
                });
                // Inside the span by its construction.
                area[usize::from(at.y - top) * usize::from(width) + usize::from(at.x - left)] = n;
            }
            RevealedArea {
                corner: Pos {
                    x: left,
                    y: top,
                    level,
                },
                width,
                tiles: area,
            }
        })
        .collect();
    (palette, areas)
}

/// A level's columns and rows that a reveal's tiles span: the first and last of each.
type Span = ((u16, u16), (u16, u16));

/// The tiles as their distinct views, in the order of their first use, and each tile's index
/// among them.
fn packed(tiles: &[TileView]) -> (Vec<Tile>, Vec<u32>) {
    let mut index = BTreeMap::new();
    let mut palette = Vec::new();
    let packed = tiles
        .iter()
        .map(|&view| {
            let view = tile(view);
            *index.entry(view).or_insert_with(|| {
                // Below the tile count, which a map's `u16` sides and `u8` levels bound.
                let next = u32::try_from(palette.len()).unwrap_or(u32::MAX);
                palette.push(view);
                next
            })
        })
        .collect();
    (palette, packed)
}

/// A plane's words on the wire.
fn words(plane: &[u64]) -> Vec<WireU64> {
    plane.iter().map(|&w| WireU64(w)).collect()
}

/// A tile's view on the wire.
fn tile(view: TileView) -> Tile {
    match view {
        TileView::Hidden => Tile::Hidden {},
        TileView::Ground {
            terrain,
            road,
            river,
        } => Tile::Ground {
            terrain: terrain.raw(),
            road: road.map(Handle::raw),
            river: river.map(Handle::raw),
        },
        TileView::Seen(StaticTile {
            terrain,
            road,
            river,
            blocked,
            visitable,
            no_native,
            winds,
            hole,
        }) => Tile::Seen {
            terrain: terrain.raw(),
            road: road.map(Handle::raw),
            river: river.map(Handle::raw),
            blocked,
            visitable,
            no_native,
            winds,
            hole,
        },
    }
}

/// A hire dialog's army on the wire (E09 T27: a town's garrison too).
pub(crate) const fn hire_target(target: EngineHireTarget) -> HireTarget {
    match target {
        EngineHireTarget::Hero(hero) => HireTarget::Hero { hero: hero.raw() },
        EngineHireTarget::Garrison(town) => HireTarget::Garrison { town: town.raw() },
    }
}

/// A hire dialog's source on the wire (E09 T27).
pub(crate) const fn hire_seen(source: EngineSeen) -> HireSeen {
    match source {
        EngineSeen::Object {
            object_type,
            anchor,
        } => HireSeen::Object {
            object_type: object_type.raw(),
            anchor: pos(anchor),
        },
        EngineSeen::Town { town, index } => HireSeen::Town {
            town: town.raw(),
            index,
        },
        EngineSeen::Portal { town } => HireSeen::Portal { town: town.raw() },
    }
}

/// A tile's position on the wire.
pub(crate) const fn pos(p: h3_adventure::Pos) -> Pos {
    let h3_adventure::Pos { x, y, level } = p;
    Pos { x, y, level }
}

/// A market's place on the wire (E09 T58a1, v85).
pub(crate) const fn market_seen(place: EngineMarketSeen) -> MarketSeen {
    match place {
        EngineMarketSeen::Object {
            object_type,
            anchor,
        } => MarketSeen::Object {
            object: object_ref((object_type, anchor)),
        },
        EngineMarketSeen::Town(town) => MarketSeen::Town { town: town.raw() },
    }
}

/// A University's place on the wire (E09 T59b1, v88).
pub(crate) const fn university_seen(place: EngineUniversityPlace) -> UniversitySeen {
    match place {
        EngineUniversityPlace::Object {
            object_type,
            anchor,
        } => UniversitySeen::Object {
            object: object_ref((object_type, anchor)),
        },
        EngineUniversityPlace::Town(town) => UniversitySeen::Town { town: town.raw() },
    }
}

/// An object by type and anchor on the wire.
pub(crate) const fn object_ref(
    (object_type, anchor): (ObjectTypeId, h3_adventure::Pos),
) -> ObjectRef {
    ObjectRef {
        object_type: object_type.raw(),
        anchor: pos(anchor),
    }
}

/// An amount of a resource on the wire.
pub(crate) const fn amount((resource, amount): (ResourceId, u32)) -> Amount {
    Amount {
        resource: resource.raw(),
        amount,
    }
}

/// An army's stacks on the wire.
pub(crate) fn army(stacks: &[EngineStack]) -> Vec<ArmyStack> {
    stacks.iter().copied().map(army_stack).collect()
}

/// An army's stack on the wire.
const fn army_stack(s: EngineStack) -> ArmyStack {
    let EngineStack {
        slot,
        creature,
        count,
    } = s;
    ArmyStack {
        slot,
        creature: creature.raw(),
        count,
    }
}

/// A tile mask on the wire: its bits.
const fn mask(m: TileMask) -> WireU64 {
    WireU64(m.bits())
}

/// A hero on the map on the wire.
fn map_hero(h: &HeroView) -> MapHero {
    let HeroView {
        id,
        owner,
        pos: at,
        boat,
        facing,
        own,
    } = h;
    MapHero {
        id: id.raw(),
        owner: owner.raw(),
        pos: pos(*at),
        boat: *boat,
        facing: *facing,
        own: own.as_ref().map(own_map_hero),
    }
}

/// An own hero's details on the map on the wire.
fn own_map_hero(h: &OwnHeroView) -> OwnMapHero {
    let OwnHeroView {
        army: stacks,
        movement,
        max_movement,
        can_move,
        formation,
        tactics,
        marks,
        bonuses: held,
        timed,
        spells,
        patrol: held_patrol,
    } = h;
    OwnMapHero {
        army: army(stacks),
        movement: *movement,
        max_movement: *max_movement,
        can_move: *can_move,
        formation: match formation {
            EngineFormation::Loose => Formation::Loose,
            EngineFormation::Tight => Formation::Tight,
        },
        tactics: *tactics,
        marks: marks.iter().copied().map(object_ref).collect(),
        bonuses: bonuses(held),
        timed: timed.iter().map(|ty| ty.raw()).collect(),
        spells: event::day_spells(*spells),
        patrol: held_patrol.map(patrol),
    }
}

/// Objects on the wire, in tile order ([`Object::place`]; E16 M5 T5c): the engine lists them in
/// the map's order, which a fold cannot keep without each object's index
/// (`docs/06-security.md`).
fn objects(views: &[ObjectView]) -> Vec<Object> {
    let mut objects: Vec<Object> = views.iter().map(object).collect();
    // Objects sharing a place are alike in every field (`Object::place`): their order is no
    // choice.
    let _ = h3_kernel::order::sort_by_unique_key(&mut objects, Object::place);
    objects
}

/// An object on the wire.
fn object(o: &ObjectView) -> Object {
    let ObjectView {
        object_type,
        anchor,
        blocked,
        visitable,
        drawn,
        monster,
        owner,
        production,
        guards,
        visited,
        boat_tile,
        artifact,
        town,
    } = o;
    Object {
        object_type: object_type.raw(),
        anchor: pos(*anchor),
        blocked: mask(*blocked),
        visitable: mask(*visitable),
        drawn: mask(*drawn),
        monster: monster.map(
            |MonsterView {
                 creature,
                 count_word,
             }| Monster {
                creature: creature.raw(),
                count_word,
            },
        ),
        owner: owner.map(PlayerId::raw),
        production: production.map(amount),
        guards: guards.as_ref().map(
            |GuardsView {
                 creature,
                 count_word,
                 army: stacks,
             }| Guards {
                creature: creature.map(Handle::raw),
                count_word: *count_word,
                army: stacks.as_deref().map(army),
            },
        ),
        visited: *visited,
        boat_tile: boat_tile.map(pos),
        artifact: artifact.map(Handle::raw),
        town: town.map(TownId::raw),
    }
}

/// What a player knows of an object on the wire.
fn known_object(k: &KnownObject) -> WireKnownObject {
    let KnownObject {
        object_type,
        anchor,
        known,
    } = k;
    WireKnownObject {
        object_type: object_type.raw(),
        anchor: pos(*anchor),
        known: match known {
            EngineKnown::Spell(spell) => Known::Spell {
                spell: spell.map(Handle::raw),
            },
            EngineKnown::Skill(skill) => Known::Skill {
                skill: skill.map(Handle::raw),
            },
            EngineKnown::Price(price) => Known::Price {
                price: amounts(price),
            },
            EngineKnown::Skills(skills) => Known::Skills {
                skills: skills.iter().map(|&s| s.raw()).collect(),
            },
            EngineKnown::Emptied(emptied) => Known::Emptied { emptied: *emptied },
            EngineKnown::Visited => Known::Visited,
            EngineKnown::Seer(seer) => Known::Seer { seer: *seer },
        },
    }
}

/// An empty boat on the wire.
const fn boat(b: &BoatView) -> Boat {
    let BoatView { tile, kind, facing } = *b;
    Boat {
        tile: pos(tile),
        kind,
        facing,
    }
}
