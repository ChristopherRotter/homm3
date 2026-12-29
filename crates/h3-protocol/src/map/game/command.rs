//! The whole game's commands both ways and its rejections on the wire (E16 M5 T3a). Every enum
//! is matched without a wildcard and every struct's fields named: a new variant or field of the
//! engine's fails this crate's build until it is mapped (ADR-0018 point 5 as amended). A client's
//! command maps to the engine whatever its values: the engine validates them against the state
//! and the trusted actor (ADR-0008); an index the wire holds narrower than the engine (a step, an
//! artifact's place) is the engine's own echo of a client's value or a value of the game's
//! bounds, so it never saturates in play.

use h3_adventure::{
    AdventureCommand as EngineAdventure, AdventureCommandError, CastError, StandError,
};
use h3_content::{CreatureTypeId, Formation as EngineFormation};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_game::{
    AltarAnswer as EngineAltar, AltarError, AltarPlaces, Answer as EngineAnswer,
    ArenaChoice as EngineArena, ArmyCommand as EngineArmy, ArmyCommandError,
    ArmyRef as EngineArmyRef, ArmySlot as EngineSlot, ArtifactPlace as EnginePlace, BuildingId,
    ChestChoice as EngineChest, Consent as EngineConsent, GameCommand as EngineCommand,
    GameCommandError, HeldStep as EngineStep, HillFortAnswer as EngineHillFort, HillFortError,
    HireAnswer as EngineHire, HireError, Manage as EngineManage, ManageError, MapCastError,
    MarketAnswer as EngineMarket, MarketError, Position, SchoolChoice as EngineSchool,
    SkillOffer as EngineOffer, SystemCommand as EngineSystem, TavernAnswer as EngineTavern,
    TavernError, TownArmy as EngineTownArmy, TownCommand as EngineTown, TownCommandError,
    TownHeroChange as EngineHeroChange, UniversityAnswer as EngineUniversity,
};
use h3_heroes::{CombineError, MoveError};
use h3_kernel::handle::Handle;

use super::pos;
use crate::map::{command_to_engine as battle_to_engine, from_engine};
use crate::wire::game::{
    AdventureCommand, AdventureReject, AltarAnswer, AltarReject, Answer, ArenaChoice, ArmyCommand,
    ArmyRef, ArmyReject, ArmySlot, ArtifactAt, ArtifactPlace, CastReject, ChestChoice,
    CombineReject, Consent, Formation, GameCommand, GameReject, HeldStep, HillFortAnswer,
    HillFortReject, HireAnswer, HireReject, Manage, ManageReject, MarketAnswer, MarketReject,
    MoveReject, Pos, SchoolChoice, SkillOffer, SpellReject, StandReject, SystemCommand,
    TavernAnswer, TavernReject, TownArmy, TownCommand, TownHeroChange, TownReject,
    UniversityAnswer,
};

/// An engine command on the wire (a legal list's, the echo of an applied command).
pub fn command(command: &EngineCommand) -> GameCommand {
    match command {
        EngineCommand::EndTurn => GameCommand::EndTurn {},
        EngineCommand::Adventure(c) => GameCommand::Adventure {
            command: match c {
                EngineAdventure::MoveHero { hero, path } => AdventureCommand::MoveHero {
                    hero: hero.raw(),
                    path: path.iter().map(|&p| pos(p)).collect(),
                },
                EngineAdventure::BuildBoat {
                    object_type,
                    anchor,
                } => AdventureCommand::BuildBoat {
                    object_type: object_type.raw(),
                    anchor: pos(*anchor),
                },
                EngineAdventure::Revisit { hero } => AdventureCommand::Revisit { hero: hero.raw() },
                // E09 T82 (v128).
                EngineAdventure::Dig { hero } => AdventureCommand::Dig { hero: hero.raw() },
                // F5 (v112).
                EngineAdventure::Walk { hero, path } => AdventureCommand::Walk {
                    hero: hero.raw(),
                    path: path.iter().map(|&p| pos(p)).collect(),
                    step_ms: None,
                },
                // E12 T39 (v153).
                EngineAdventure::FlyTo { hero, path, stop } => AdventureCommand::FlyTo {
                    hero: hero.raw(),
                    path: path.iter().map(|&p| pos(p)).collect(),
                    stop: *stop,
                },
            },
        },
        EngineCommand::Answer(a) => GameCommand::Answer { answer: answer(*a) },
        EngineCommand::Battle(c) => GameCommand::Battle {
            command: from_engine::command(*c),
        },
        EngineCommand::Manage(m) => GameCommand::Manage { manage: manage(m) },
        EngineCommand::Town(c) => GameCommand::Town {
            command: match *c {
                EngineTown::Build { town, building } => TownCommand::Build {
                    town: town.raw(),
                    building: building.raw(),
                },
                EngineTown::Recruit { town, building } => TownCommand::Recruit {
                    town: town.raw(),
                    building: building.raw(),
                },
                EngineTown::Heroes { town, change } => TownCommand::Heroes {
                    town: town.raw(),
                    change: match change {
                        EngineHeroChange::Enter => TownHeroChange::Enter {},
                        EngineHeroChange::Leave => TownHeroChange::Leave {},
                        EngineHeroChange::Swap => TownHeroChange::Swap {},
                    },
                },
                // E09 T38a1 (v71).
                EngineTown::Hire { town, slot } => TownCommand::Hire {
                    town: town.raw(),
                    slot,
                },
                // E09 T49a2 (v79).
                EngineTown::Open { town } => TownCommand::Open { town: town.raw() },
                // E09 T49b (v80).
                EngineTown::BuySpellBook { town } => TownCommand::BuySpellBook { town: town.raw() },
                // E09 T58a1 (v85).
                EngineTown::Market { town } => TownCommand::Market { town: town.raw() },
                // E09 T59a (v87).
                EngineTown::BuyWarMachine { town, building } => TownCommand::BuyWarMachine {
                    town: town.raw(),
                    building: building.raw(),
                },
                EngineTown::BuildBoat { town } => TownCommand::BuildBoat { town: town.raw() },
                // E09 T59b1 (v88).
                EngineTown::University { town, hero } => TownCommand::University {
                    town: town.raw(),
                    hero: hero.raw(),
                },
                // E09 T59b2 (v90).
                EngineTown::Transform { town, army, slot } => TownCommand::Transform {
                    town: town.raw(),
                    army: army_to_wire(army),
                    slot,
                },
                // E09 T70 (v101).
                EngineTown::Upgrade {
                    town,
                    army,
                    slot,
                    target,
                } => TownCommand::Upgrade {
                    town: town.raw(),
                    army: army_to_wire(army),
                    slot,
                    target: target.raw(),
                },
                // E09 T79a (v117).
                EngineTown::CastleGate { town, target } => TownCommand::CastleGate {
                    town: town.raw(),
                    target: target.raw(),
                },
                // E09 T90b (v139).
                EngineTown::Switch { town } => TownCommand::Switch { town: town.raw() },
            },
        },
        // E08 T142a (v82).
        EngineCommand::Cast {
            hero,
            spell,
            target,
        } => GameCommand::Cast {
            hero: hero.raw(),
            spell: spell.raw(),
            target: target.map(pos),
        },
        // E24 M8 T6c (v148).
        EngineCommand::QuickCombat { on } => GameCommand::QuickCombat { on: *on },
        // E16 M5 T14 (v56): the system actor's own commands, the host's.
        EngineCommand::System(c) => GameCommand::System {
            command: match *c {
                EngineSystem::EndTurn { player } => SystemCommand::EndTurn {
                    player: player.raw(),
                },
                EngineSystem::Answer { player } => SystemCommand::Answer {
                    player: player.raw(),
                },
                EngineSystem::Battle { player, command } => SystemCommand::Battle {
                    player: player.raw(),
                    command: from_engine::command(command),
                },
                // E10 T6a (v94).
                EngineSystem::HandOver { player } => SystemCommand::HandOver {
                    player: player.raw(),
                },
                // F5 (v112).
                EngineSystem::Step { player } => SystemCommand::Step {
                    player: player.raw(),
                },
                // E12 T9b (v124).
                EngineSystem::TakeOver { player } => SystemCommand::TakeOver {
                    player: player.raw(),
                },
            },
        },
    }
}

/// An answer on the wire.
fn answer(a: EngineAnswer) -> Answer {
    match a {
        EngineAnswer::Offer(consent) => Answer::Offer {
            consent: match consent {
                EngineConsent::Accept => Consent::Accept,
                EngineConsent::Decline => Consent::Decline,
            },
        },
        EngineAnswer::LevelUp(offer) => Answer::LevelUp {
            offer: match offer {
                EngineOffer::First => SkillOffer::First,
                EngineOffer::Second => SkillOffer::Second,
            },
        },
        EngineAnswer::Chest(choice) => Answer::Chest {
            choice: match choice {
                EngineChest::Gold => ChestChoice::Gold,
                EngineChest::Experience => ChestChoice::Experience,
            },
        },
        EngineAnswer::Arena(choice) => Answer::Arena {
            choice: match choice {
                EngineArena::Attack => ArenaChoice::Attack,
                EngineArena::Defense => ArenaChoice::Defense,
            },
        },
        EngineAnswer::School(choice) => Answer::School {
            choice: match choice {
                EngineSchool::First => SchoolChoice::First,
                EngineSchool::Second => SchoolChoice::Second,
                EngineSchool::Leave => SchoolChoice::Leave,
            },
        },
        EngineAnswer::University(answer) => Answer::University {
            answer: match answer {
                EngineUniversity::Buy(slot) => UniversityAnswer::Buy { slot },
                EngineUniversity::Leave => UniversityAnswer::Leave {},
            },
        },
        EngineAnswer::Hire(answer) => Answer::Hire {
            answer: match answer {
                EngineHire::Buy { creature, amount } => HireAnswer::Buy {
                    creature: creature.raw(),
                    amount,
                },
                EngineHire::Close => HireAnswer::Close {},
            },
        },
        EngineAnswer::Tavern(answer) => Answer::Tavern {
            answer: match answer {
                EngineTavern::Hire { slot } => TavernAnswer::Hire { slot },
                EngineTavern::Close => TavernAnswer::Close {},
            },
        },
        EngineAnswer::Market(answer) => Answer::Market {
            answer: match answer {
                EngineMarket::Trade { give, take, lots } => MarketAnswer::Trade {
                    give: give.raw(),
                    take: take.raw(),
                    lots,
                },
                EngineMarket::Transfer {
                    resource,
                    amount,
                    to,
                } => MarketAnswer::Transfer {
                    resource: resource.raw(),
                    amount,
                    to: to.raw(),
                },
                EngineMarket::Ask { resource, to } => MarketAnswer::Ask {
                    resource: resource.raw(),
                    to: to.raw(),
                },
                EngineMarket::Sell { slot, take, lots } => MarketAnswer::Sell {
                    slot,
                    take: take.raw(),
                    lots,
                },
                EngineMarket::Buy { entry, pay } => MarketAnswer::Buy {
                    entry,
                    pay: pay.raw(),
                },
                EngineMarket::SellArtifact { place, take } => MarketAnswer::SellArtifact {
                    place: artifact_place(place),
                    take: take.raw(),
                },
                EngineMarket::Leave => MarketAnswer::Leave {},
            },
        },
        EngineAnswer::Altar(answer) => Answer::Altar {
            answer: match answer {
                EngineAltar::Artifacts(places) => AltarAnswer::Artifacts {
                    worn: places.worn_bits(),
                    backpack: places.backpack_bits(),
                },
                EngineAltar::Creatures(amounts) => AltarAnswer::Creatures { amounts },
                EngineAltar::Leave => AltarAnswer::Leave {},
            },
        },
        EngineAnswer::HillFort(answer) => Answer::HillFort {
            answer: match answer {
                EngineHillFort::Upgrade(slot) => HillFortAnswer::Upgrade { slot },
                EngineHillFort::All => HillFortAnswer::All {},
                EngineHillFort::Leave => HillFortAnswer::Leave {},
            },
        },
        EngineAnswer::Close => Answer::Close {},
        // F5 (v112).
        EngineAnswer::Stop => Answer::Stop {},
    }
}

/// A management command on the wire.
fn manage(m: &EngineManage) -> Manage {
    match *m {
        EngineManage::Army(command) => Manage::Army {
            command: match command {
                EngineArmy::Move { from, to } => ArmyCommand::Move {
                    from: slot(from),
                    to: slot(to),
                },
                EngineArmy::Split { from, to, count } => ArmyCommand::Split {
                    from: slot(from),
                    to: slot(to),
                    count,
                },
                EngineArmy::Dismiss { at } => ArmyCommand::Dismiss { at: slot(at) },
            },
        },
        EngineManage::Formation { hero, formation } => Manage::Formation {
            hero: hero.raw(),
            formation: match formation {
                EngineFormation::Loose => Formation::Loose,
                EngineFormation::Tight => Formation::Tight,
            },
        },
        EngineManage::Tactics { hero, on } => Manage::Tactics {
            hero: hero.raw(),
            on,
        },
        EngineManage::Artifact { from, to } => Manage::Artifact {
            from: artifact_at(from),
            to: artifact_at(to),
        },
        EngineManage::Assemble { hero, at } => Manage::Assemble {
            hero: hero.raw(),
            at: position(at),
        },
        EngineManage::Disassemble { hero, at } => Manage::Disassemble {
            hero: hero.raw(),
            at: position(at),
        },
        EngineManage::Dismiss { hero } => Manage::Dismiss { hero: hero.raw() },
        // E12 T46 (v156).
        // E24 M6 T9 (v161; the held artifact v167).
        EngineManage::Pass => Manage::Pass {},
        EngineManage::Held { from, ref steps } => Manage::Held {
            from: artifact_at(from),
            steps: steps.iter().map(|&step| held_step(step)).collect(),
        },
        EngineManage::Upgrade { hero, slot, target } => Manage::Upgrade {
            hero: hero.raw(),
            slot,
            target: target.raw(),
        },
    }
}

/// An army slot on the wire.
pub(super) const fn slot(s: EngineSlot) -> ArmySlot {
    let EngineSlot { army, slot } = s;
    ArmySlot {
        army: match army {
            EngineArmyRef::Hero(hero) => ArmyRef::Hero { hero: hero.raw() },
            EngineArmyRef::Group => ArmyRef::Group {},
            EngineArmyRef::Garrison(town) => ArmyRef::Garrison { town: town.raw() },
            EngineArmyRef::MapGarrison => ArmyRef::MapGarrison {},
        },
        slot,
    }
}

/// A held artifact's step on the wire (v167).
fn held_step(step: EngineStep) -> HeldStep {
    match step {
        EngineStep::Drop { hero, at } => HeldStep::Drop {
            to: artifact_at((hero, at)),
        },
        EngineStep::Assemble { hero, at } => HeldStep::Assemble {
            hero: hero.raw(),
            at: position(at),
        },
        EngineStep::Disassemble { hero, at } => HeldStep::Disassemble {
            hero: hero.raw(),
            at: position(at),
        },
    }
}

/// A hero's artifact place on the wire.
fn artifact_at((hero, place): (HeroId, EnginePlace)) -> ArtifactAt {
    ArtifactAt {
        hero: hero.raw(),
        place: artifact_place(place),
    }
}

/// An artifact place on the wire.
pub(super) fn artifact_place(place: EnginePlace) -> ArtifactPlace {
    match place {
        EnginePlace::Worn(at) => ArtifactPlace::Worn {
            position: position(at),
        },
        EnginePlace::Backpack(index) => ArtifactPlace::Backpack {
            index: narrow(index),
        },
    }
}

/// A worn position on the wire.
fn position(Position(at): Position) -> u16 {
    narrow(at)
}

/// An engine index as the wire's `u16` (a client's own value echoed, or one below the ruleset's
/// bounds: never saturated in play).
fn narrow(index: usize) -> u16 {
    u16::try_from(index).unwrap_or(u16::MAX)
}

/// A path's step as the wire's `u32` (a path is bounded by its frame).
fn step(step: usize) -> u32 {
    u32::try_from(step).unwrap_or(u32::MAX)
}

/// A client's command in the engine. The engine validates every value against the state and the
/// actor, which the session gives (ADR-0008).
///
/// # Errors
///
/// A value no engine command holds: a building at an index of 64 or more, which no faction's
/// record has ([`TownReject::UnknownBuilding`]), the state untouched.
pub fn command_to_engine(command: GameCommand) -> Result<EngineCommand, GameReject> {
    Ok(match command {
        GameCommand::EndTurn {} => EngineCommand::EndTurn,
        GameCommand::Adventure { command } => EngineCommand::Adventure(match command {
            AdventureCommand::MoveHero { hero, path } => EngineAdventure::MoveHero {
                hero: HeroId::new(hero),
                path: path.into_iter().map(pos_to_engine).collect(),
            },
            AdventureCommand::BuildBoat {
                object_type,
                anchor,
            } => EngineAdventure::BuildBoat {
                object_type: Handle::from_raw(object_type),
                anchor: pos_to_engine(anchor),
            },
            AdventureCommand::Revisit { hero } => EngineAdventure::Revisit {
                hero: HeroId::new(hero),
            },
            AdventureCommand::Dig { hero } => EngineAdventure::Dig {
                hero: HeroId::new(hero),
            },
            // F5 (v112).
            AdventureCommand::Walk { hero, path, .. } => EngineAdventure::Walk {
                hero: HeroId::new(hero),
                path: path.into_iter().map(pos_to_engine).collect(),
            },
            // E12 T39 (v153).
            AdventureCommand::FlyTo { hero, path, stop } => EngineAdventure::FlyTo {
                hero: HeroId::new(hero),
                path: path.into_iter().map(pos_to_engine).collect(),
                stop,
            },
        }),
        GameCommand::Answer { answer } => EngineCommand::Answer(answer_to_engine(answer)),
        GameCommand::Battle { command } => EngineCommand::Battle(battle_to_engine(command)),
        GameCommand::Manage { manage } => EngineCommand::Manage(manage_to_engine(manage)),
        GameCommand::Town { command } => {
            let building = |building: u8| {
                BuildingId::from_index(usize::from(building)).ok_or(GameReject::Town {
                    error: TownReject::UnknownBuilding {},
                })
            };
            EngineCommand::Town(match command {
                TownCommand::Build { town, building: b } => EngineTown::Build {
                    town: TownId::new(town),
                    building: building(b)?,
                },
                TownCommand::Recruit { town, building: b } => EngineTown::Recruit {
                    town: TownId::new(town),
                    building: building(b)?,
                },
                // E09 T28a (v64).
                TownCommand::Heroes { town, change } => EngineTown::Heroes {
                    town: TownId::new(town),
                    change: match change {
                        TownHeroChange::Enter {} => EngineHeroChange::Enter,
                        TownHeroChange::Leave {} => EngineHeroChange::Leave,
                        TownHeroChange::Swap {} => EngineHeroChange::Swap,
                    },
                },
                // E09 T38a1 (v71): the slot as sent; the engine refuses one past the two.
                TownCommand::Hire { town, slot } => EngineTown::Hire {
                    town: TownId::new(town),
                    slot,
                },
                // E09 T49a2 (v79).
                TownCommand::Open { town } => EngineTown::Open {
                    town: TownId::new(town),
                },
                // E09 T49b (v80).
                TownCommand::BuySpellBook { town } => EngineTown::BuySpellBook {
                    town: TownId::new(town),
                },
                // E09 T58a1 (v85).
                TownCommand::Market { town } => EngineTown::Market {
                    town: TownId::new(town),
                },
                // E09 T59a (v87).
                TownCommand::BuyWarMachine { town, building: b } => EngineTown::BuyWarMachine {
                    town: TownId::new(town),
                    building: building(b)?,
                },
                TownCommand::BuildBoat { town } => EngineTown::BuildBoat {
                    town: TownId::new(town),
                },
                // E09 T59b1 (v88).
                TownCommand::University { town, hero } => EngineTown::University {
                    town: TownId::new(town),
                    hero: HeroId::new(hero),
                },
                // E09 T59b2 (v90).
                TownCommand::Transform { town, army, slot } => EngineTown::Transform {
                    town: TownId::new(town),
                    army: army_to_engine(army),
                    slot,
                },
                // E09 T70 (v101).
                TownCommand::Upgrade {
                    town,
                    army,
                    slot,
                    target,
                } => EngineTown::Upgrade {
                    town: TownId::new(town),
                    army: army_to_engine(army),
                    slot,
                    target: CreatureTypeId::from_raw(target),
                },
                // E09 T79a (v117).
                TownCommand::CastleGate { town, target } => EngineTown::CastleGate {
                    town: TownId::new(town),
                    target: TownId::new(target),
                },
                // E09 T90b (v139).
                TownCommand::Switch { town } => EngineTown::Switch {
                    town: TownId::new(town),
                },
            })
        }
        // E24 M8 T6c (v148).
        GameCommand::QuickCombat { on } => EngineCommand::QuickCombat { on },
        // E16 M5 T14 (v56): the engine refuses it from a seat (`SystemOnly`).
        GameCommand::System { command } => EngineCommand::System(match command {
            SystemCommand::EndTurn { player } => EngineSystem::EndTurn {
                player: PlayerId::new(player),
            },
            SystemCommand::Answer { player } => EngineSystem::Answer {
                player: PlayerId::new(player),
            },
            SystemCommand::Battle { player, command } => EngineSystem::Battle {
                player: PlayerId::new(player),
                command: battle_to_engine(command),
            },
            // E10 T6a (v94).
            SystemCommand::HandOver { player } => EngineSystem::HandOver {
                player: PlayerId::new(player),
            },
            // F5 (v112).
            SystemCommand::Step { player } => EngineSystem::Step {
                player: PlayerId::new(player),
            },
            // E12 T9b (v124).
            SystemCommand::TakeOver { player } => EngineSystem::TakeOver {
                player: PlayerId::new(player),
            },
        }),
        GameCommand::Cast {
            hero,
            spell,
            target,
        } => EngineCommand::Cast {
            hero: HeroId::new(hero),
            spell: Handle::from_raw(spell),
            target: target.map(pos_to_engine),
        },
    })
}

/// A town's army on the wire (E09 T59b2, v90; since v101 an upgrade's too).
pub(super) const fn army_to_wire(army: EngineTownArmy) -> TownArmy {
    match army {
        EngineTownArmy::Visitor => TownArmy::Visitor {},
        EngineTownArmy::Garrison => TownArmy::Garrison {},
    }
}

/// A town's army from the wire (E09 T59b2, v90; since v101 an upgrade's too).
const fn army_to_engine(army: TownArmy) -> EngineTownArmy {
    match army {
        TownArmy::Visitor {} => EngineTownArmy::Visitor,
        TownArmy::Garrison {} => EngineTownArmy::Garrison,
    }
}

/// A wire tile in the engine.
const fn pos_to_engine(p: Pos) -> h3_adventure::Pos {
    let Pos { x, y, level } = p;
    h3_adventure::Pos::new(x, y, level)
}

/// A wire answer in the engine.
fn answer_to_engine(a: Answer) -> EngineAnswer {
    match a {
        Answer::Offer { consent } => EngineAnswer::Offer(match consent {
            Consent::Accept => EngineConsent::Accept,
            Consent::Decline => EngineConsent::Decline,
        }),
        Answer::LevelUp { offer } => EngineAnswer::LevelUp(match offer {
            SkillOffer::First => EngineOffer::First,
            SkillOffer::Second => EngineOffer::Second,
        }),
        Answer::Chest { choice } => EngineAnswer::Chest(match choice {
            ChestChoice::Gold => EngineChest::Gold,
            ChestChoice::Experience => EngineChest::Experience,
        }),
        Answer::Arena { choice } => EngineAnswer::Arena(match choice {
            ArenaChoice::Attack => EngineArena::Attack,
            ArenaChoice::Defense => EngineArena::Defense,
        }),
        Answer::School { choice } => EngineAnswer::School(match choice {
            SchoolChoice::First => EngineSchool::First,
            SchoolChoice::Second => EngineSchool::Second,
            SchoolChoice::Leave => EngineSchool::Leave,
        }),
        Answer::University { answer } => EngineAnswer::University(match answer {
            UniversityAnswer::Buy { slot } => EngineUniversity::Buy(slot),
            UniversityAnswer::Leave {} => EngineUniversity::Leave,
        }),
        Answer::Hire { answer } => EngineAnswer::Hire(match answer {
            HireAnswer::Buy { creature, amount } => EngineHire::Buy {
                creature: CreatureTypeId::from_raw(creature),
                amount,
            },
            HireAnswer::Close {} => EngineHire::Close,
        }),
        Answer::Tavern { answer } => EngineAnswer::Tavern(match answer {
            TavernAnswer::Hire { slot } => EngineTavern::Hire { slot },
            TavernAnswer::Close {} => EngineTavern::Close,
        }),
        Answer::Market { answer } => EngineAnswer::Market(match answer {
            MarketAnswer::Trade { give, take, lots } => EngineMarket::Trade {
                give: Handle::from_raw(give),
                take: Handle::from_raw(take),
                lots,
            },
            MarketAnswer::Transfer {
                resource,
                amount,
                to,
            } => EngineMarket::Transfer {
                resource: Handle::from_raw(resource),
                amount,
                to: PlayerId::new(to),
            },
            MarketAnswer::Ask { resource, to } => EngineMarket::Ask {
                resource: Handle::from_raw(resource),
                to: PlayerId::new(to),
            },
            MarketAnswer::Sell { slot, take, lots } => EngineMarket::Sell {
                slot,
                take: Handle::from_raw(take),
                lots,
            },
            MarketAnswer::Buy { entry, pay } => EngineMarket::Buy {
                entry,
                pay: Handle::from_raw(pay),
            },
            MarketAnswer::SellArtifact { place, take } => EngineMarket::SellArtifact {
                place: place_to_engine(place),
                take: Handle::from_raw(take),
            },
            MarketAnswer::Leave {} => EngineMarket::Leave,
        }),
        Answer::Altar { answer } => EngineAnswer::Altar(match answer {
            AltarAnswer::Artifacts { worn, backpack } => {
                EngineAltar::Artifacts(AltarPlaces::from_bits(worn, backpack))
            }
            AltarAnswer::Creatures { amounts } => EngineAltar::Creatures(amounts),
            AltarAnswer::Leave {} => EngineAltar::Leave,
        }),
        Answer::HillFort { answer } => EngineAnswer::HillFort(match answer {
            HillFortAnswer::Upgrade { slot } => EngineHillFort::Upgrade(slot),
            HillFortAnswer::All {} => EngineHillFort::All,
            HillFortAnswer::Leave {} => EngineHillFort::Leave,
        }),
        Answer::Close {} => EngineAnswer::Close,
        // F5 (v112).
        Answer::Stop {} => EngineAnswer::Stop,
    }
}

/// A wire management command in the engine.
fn manage_to_engine(m: Manage) -> EngineManage {
    match m {
        Manage::Army { command } => EngineManage::Army(match command {
            ArmyCommand::Move { from, to } => EngineArmy::Move {
                from: slot_to_engine(from),
                to: slot_to_engine(to),
            },
            ArmyCommand::Split { from, to, count } => EngineArmy::Split {
                from: slot_to_engine(from),
                to: slot_to_engine(to),
                count,
            },
            ArmyCommand::Dismiss { at } => EngineArmy::Dismiss {
                at: slot_to_engine(at),
            },
        }),
        Manage::Formation { hero, formation } => EngineManage::Formation {
            hero: HeroId::new(hero),
            formation: match formation {
                Formation::Loose => EngineFormation::Loose,
                Formation::Tight => EngineFormation::Tight,
            },
        },
        Manage::Tactics { hero, on } => EngineManage::Tactics {
            hero: HeroId::new(hero),
            on,
        },
        Manage::Artifact { from, to } => EngineManage::Artifact {
            from: artifact_at_to_engine(from),
            to: artifact_at_to_engine(to),
        },
        Manage::Assemble { hero, at } => EngineManage::Assemble {
            hero: HeroId::new(hero),
            at: Position(usize::from(at)),
        },
        Manage::Disassemble { hero, at } => EngineManage::Disassemble {
            hero: HeroId::new(hero),
            at: Position(usize::from(at)),
        },
        Manage::Dismiss { hero } => EngineManage::Dismiss {
            hero: HeroId::new(hero),
        },
        Manage::Pass {} => EngineManage::Pass,
        Manage::Held { from, steps } => EngineManage::Held {
            from: artifact_at_to_engine(from),
            steps: steps.into_iter().map(held_step_to_engine).collect(),
        },
        Manage::Upgrade { hero, slot, target } => EngineManage::Upgrade {
            hero: HeroId::new(hero),
            slot,
            target: Handle::from_raw(target),
        },
    }
}

/// A wire army slot in the engine.
const fn slot_to_engine(s: ArmySlot) -> EngineSlot {
    let ArmySlot { army, slot } = s;
    EngineSlot {
        army: match army {
            ArmyRef::Hero { hero } => EngineArmyRef::Hero(HeroId::new(hero)),
            ArmyRef::Group {} => EngineArmyRef::Group,
            ArmyRef::Garrison { town } => EngineArmyRef::Garrison(TownId::new(town)),
            ArmyRef::MapGarrison {} => EngineArmyRef::MapGarrison,
        },
        slot,
    }
}

/// A wire step of a held artifact in the engine.
pub(super) fn held_step_to_engine(step: HeldStep) -> EngineStep {
    match step {
        HeldStep::Drop { to } => {
            let (hero, at) = artifact_at_to_engine(to);
            EngineStep::Drop { hero, at }
        }
        HeldStep::Assemble { hero, at } => EngineStep::Assemble {
            hero: HeroId::new(hero),
            at: Position(usize::from(at)),
        },
        HeldStep::Disassemble { hero, at } => EngineStep::Disassemble {
            hero: HeroId::new(hero),
            at: Position(usize::from(at)),
        },
    }
}

/// A wire artifact place of a hero in the engine.
fn artifact_at_to_engine(at: ArtifactAt) -> (HeroId, EnginePlace) {
    let ArtifactAt { hero, place } = at;
    (HeroId::new(hero), place_to_engine(place))
}

/// A wire artifact place in the engine.
pub(crate) fn place_to_engine(place: ArtifactPlace) -> EnginePlace {
    match place {
        ArtifactPlace::Worn { position } => EnginePlace::Worn(Position(usize::from(position))),
        ArtifactPlace::Backpack { index } => EnginePlace::Backpack(usize::from(index)),
    }
}

/// The engine's reason for a rejection on the wire.
pub fn reject(error: GameCommandError) -> GameReject {
    use GameCommandError as E;
    match error {
        E::UnknownPlayer(player) => GameReject::UnknownPlayer {
            player: player.raw(),
        },
        E::NotYourTurn(player) => GameReject::NotYourTurn {
            player: player.raw(),
        },
        E::DecisionOpen => GameReject::DecisionOpen {},
        E::NoDecision => GameReject::NoDecision {},
        E::OfferGone => GameReject::OfferGone {},
        E::Adventure(error) => GameReject::Adventure {
            error: adventure_reject(error),
        },
        E::BattleOpen => GameReject::BattleOpen {},
        E::NoBattle => GameReject::NoBattle {},
        E::NotYourSide => GameReject::NotYourSide {},
        E::Battle(error) => GameReject::Battle {
            code: from_engine::reject(error),
        },
        E::NotForSystem => GameReject::NotForSystem {},
        E::SystemOnly => GameReject::SystemOnly {},
        E::WrongAnswer => GameReject::WrongAnswer {},
        // Whose level-up holds the game is not told (E16 M5 T19; SRV-Q31).
        E::WaitingForLevelUp(_) => GameReject::WaitingForLevelUp {},
        E::Manage(error) => GameReject::Manage {
            error: manage_reject(error),
        },
        E::SlotClosed => GameReject::SlotClosed {},
        E::CannotPay => GameReject::CannotPay {},
        E::Hire(error) => GameReject::Hire {
            error: match error {
                HireError::NoSource => HireReject::NoSource {},
                HireError::NotOffered(creature) => HireReject::NotOffered {
                    creature: creature.raw(),
                },
                HireError::Amount(amount) => HireReject::Amount { amount },
                HireError::NoRoom => HireReject::NoRoom {},
                HireError::ReadOnly => HireReject::ReadOnly {},
            },
        },
        E::Town(error) => GameReject::Town {
            error: match error {
                TownCommandError::UnknownTown => TownReject::UnknownTown {},
                TownCommandError::NotOwner => TownReject::NotOwner {},
                TownCommandError::UnknownBuilding => TownReject::UnknownBuilding {},
                TownCommandError::Built => TownReject::Built {},
                TownCommandError::Forbidden => TownReject::Forbidden {},
                TownCommandError::NoGrail => TownReject::NoGrail {},
                TownCommandError::Requirements => TownReject::Requirements {},
                TownCommandError::Capitol => TownReject::Capitol {},
                TownCommandError::OfferedAs(building) => TownReject::OfferedAs {
                    building: building.raw(),
                },
                TownCommandError::BuiltToday => TownReject::BuiltToday {},
                TownCommandError::NotRecruiting => TownReject::NotRecruiting {},
                TownCommandError::NotStanding => TownReject::NotStanding {},
                TownCommandError::NothingSummoned => TownReject::NothingSummoned {},
                TownCommandError::GarrisonHeld => TownReject::GarrisonHeld {},
                TownCommandError::NoVisitor => TownReject::NoVisitor {},
                TownCommandError::ArmiesDoNotFit => TownReject::ArmiesDoNotFit {},
                TownCommandError::TooManyCreatures => TownReject::TooManyCreatures {},
                TownCommandError::NoGarrisonHero => TownReject::NoGarrisonHero {},
                TownCommandError::EntranceHeld => TownReject::EntranceHeld {},
                TownCommandError::TooManyHeroes => TownReject::TooManyHeroes {},
                TownCommandError::EmptyArmy => TownReject::EmptyArmy {},
                TownCommandError::NoTavern => TownReject::NoTavern {},
                TownCommandError::UnknownSlot => TownReject::UnknownSlot {},
                TownCommandError::EmptySlot => TownReject::EmptySlot {},
                // E09 T49b (v80).
                TownCommandError::NoGuild => TownReject::NoGuild {},
                TownCommandError::NoHero => TownReject::NoHero {},
                TownCommandError::HasSpellBook => TownReject::HasSpellBook {},
                // E09 T58a1 (v85).
                TownCommandError::NoMarket => TownReject::NoMarket {},
                // E09 T59a (v87).
                TownCommandError::NoWarMachine => TownReject::NoWarMachine {},
                TownCommandError::HasWarMachine => TownReject::HasWarMachine {},
                TownCommandError::BoatSpotTaken => TownReject::BoatSpotTaken {},
                // E09 T59b1 (v88).
                TownCommandError::NoUniversity => TownReject::NoUniversity {},
                TownCommandError::NotTownHero => TownReject::NotTownHero {},
                // E09 T59b2 (v90).
                TownCommandError::NoTransformer => TownReject::NoTransformer {},
                TownCommandError::NothingToTransform => TownReject::NothingToTransform {},
                // E09 T70 (v101).
                TownCommandError::NoUpgrade => TownReject::NoUpgrade {},
                TownCommandError::NoGate => TownReject::NoGate {},
                TownCommandError::Target => TownReject::Target {},
            },
        },
        E::Tavern(error) => GameReject::Tavern {
            error: match error {
                TavernError::UnknownSlot => TavernReject::UnknownSlot {},
                TavernError::EmptySlot => TavernReject::EmptySlot {},
                TavernError::TooManyHeroes => TavernReject::TooManyHeroes {},
                TavernError::Occupied => TavernReject::Occupied {},
            },
        },
        E::Market(error) => GameReject::Market {
            error: match error {
                MarketError::Visit => MarketReject::Visit {},
                MarketError::Screen => MarketReject::Screen {},
                MarketError::SameResource => MarketReject::SameResource {},
                MarketError::Amount(amount) => MarketReject::Amount { amount },
                MarketError::Recipient => MarketReject::Recipient {},
                MarketError::Slot(slot) => MarketReject::Slot { slot },
                MarketError::LastCreature => MarketReject::LastCreature {},
                MarketError::Entry(entry) => MarketReject::Entry { entry },
                MarketError::NoPrice => MarketReject::NoPrice {},
                MarketError::NoRoom => MarketReject::NoRoom {},
                MarketError::Place(place) => MarketReject::Place {
                    place: artifact_place(place),
                },
                MarketError::NotTradable => MarketReject::NotTradable {},
            },
        },
        E::Altar(error) => GameReject::Altar {
            error: match error {
                AltarError::Visit => AltarReject::Visit {},
                AltarError::Screen => AltarReject::Screen {},
                AltarError::Places => AltarReject::Places {},
                AltarError::Kept(artifact) => AltarReject::Kept {
                    artifact: artifact.raw(),
                },
                AltarError::Amount(slot) => AltarReject::Amount { slot },
                AltarError::LastCreature => AltarReject::LastCreature {},
                AltarError::Nothing => AltarReject::Nothing {},
            },
        },
        E::HillFort(error) => GameReject::HillFort {
            error: match error {
                HillFortError::Visit => HillFortReject::Visit {},
                HillFortError::NoUpgrade(slot) => HillFortReject::NoUpgrade { slot },
                HillFortError::Nothing => HillFortReject::Nothing {},
            },
        },
        // E08 T142a (v82).
        E::Cast(error) => GameReject::Cast {
            error: cast_reject(error),
        },
        // E10 T3b1 (v89).
        E::AllyHero(hero) => GameReject::AllyHero { hero: hero.raw() },
        // E10 T4 (v92).
        E::Defeated(player) => GameReject::Defeated {
            player: player.raw(),
        },
        E::GameOver => GameReject::GameOver {},
        // E10 T6a (v94).
        E::NotHuman(player) => GameReject::NotHuman {
            player: player.raw(),
        },
        // E12 T9b (v124).
        E::Human(player) => GameReject::Human {
            player: player.raw(),
        },
    }
}

/// The game's reason for refusing a cast on the map, on the wire (E08 T142a, v82).
pub const fn cast_reject(error: MapCastError) -> CastReject {
    match error {
        MapCastError::NotYourHero(hero) => CastReject::NotYourHero { hero: hero.raw() },
        MapCastError::Unknown(spell) => CastReject::Unknown { spell: spell.raw() },
        MapCastError::NotOnMap(spell) => CastReject::NotOnMap { spell: spell.raw() },
        MapCastError::Target => CastReject::Target {},
        MapCastError::SpellPoints => CastReject::SpellPoints {},
        MapCastError::Ground => CastReject::Ground {},
        MapCastError::AntiMagic => CastReject::AntiMagic {},
        MapCastError::Adventure(error) => CastReject::Adventure {
            error: match error {
                CastError::NotYourHero(hero) => SpellReject::NotYourHero { hero: hero.raw() },
                CastError::InBoat => SpellReject::InBoat {},
                CastError::AlreadyOn => SpellReject::AlreadyOn {},
                CastError::NotHigher => SpellReject::NotHigher {},
                CastError::NoWater => SpellReject::NoWater {},
                CastError::OutOfWindow => SpellReject::OutOfWindow {},
                CastError::NoBoat => SpellReject::NoBoat {},
                CastError::NoPoints => SpellReject::NoPoints {},
                CastError::NoCastsLeft => SpellReject::NoCastsLeft {},
                CastError::NotFree => SpellReject::NotFree {},
                CastError::WrongKind => SpellReject::WrongKind {},
                // E09 T78 (v116).
                CastError::NoTown => SpellReject::NoTown {},
                CastError::Occupied => SpellReject::Occupied {},
                CastError::NotDestination => SpellReject::NotDestination {},
            },
        },
    }
}

/// The adventure's reason on the wire.
fn adventure_reject(error: AdventureCommandError) -> AdventureReject {
    use AdventureCommandError as E;
    match error {
        E::NotYourHero(hero) => AdventureReject::NotYourHero { hero: hero.raw() },
        E::EmptyPath => AdventureReject::EmptyPath {},
        E::NotNeighbour { step: s } => AdventureReject::NotNeighbour { step: step(s) },
        E::Unexplored { step: s } => AdventureReject::Unexplored { step: step(s) },
        E::Blocked { step: s, error } => AdventureReject::Blocked {
            step: step(s),
            error: match error {
                StandError::Outside => StandReject::Outside,
                StandError::Terrain => StandReject::Terrain,
                StandError::Blocked => StandReject::Blocked,
                StandError::Occupied => StandReject::Occupied,
                StandError::Visited => StandReject::Visited,
            },
        },
        E::Visit { step: s } => AdventureReject::Visit { step: step(s) },
        E::FromAbove { step: s } => AdventureReject::FromAbove { step: step(s) },
        E::PastVisit { step: s } => AdventureReject::PastVisit { step: step(s) },
        E::NoStop { step: s } => AdventureReject::NoStop { step: step(s) },
        E::NotFlying => AdventureReject::NotFlying {},
        E::TooFewPoints {
            step: s,
            cost,
            points,
        } => AdventureReject::TooFewPoints {
            step: step(s),
            cost,
            points,
        },
        E::Boat { step: s } => AdventureReject::Boat { step: step(s) },
        E::Landing { step: s } => AdventureReject::Landing { step: step(s) },
        E::Coast { step: s } => AdventureReject::Coast { step: step(s) },
        E::UnknownObject => AdventureReject::UnknownObject {},
        E::NotOwner => AdventureReject::NotOwner {},
        E::NoBoatTile => AdventureReject::NoBoatTile {},
        E::BoatTileTaken => AdventureReject::BoatTileTaken {},
        E::NothingToRevisit => AdventureReject::NothingToRevisit {},
        E::NotFullDay => AdventureReject::NotFullDay {},
        E::BackpackFull => AdventureReject::BackpackFull {},
        E::Water => AdventureReject::Water {},
        E::NotDiggable => AdventureReject::NotDiggable {},
    }
}

/// A management command's reason on the wire.
fn manage_reject(error: ManageError) -> ManageReject {
    match error {
        ManageError::NotYourHero(hero) => ManageReject::NotYourHero { hero: hero.raw() },
        ManageError::NotTogether => ManageReject::NotTogether {},
        ManageError::Army(error) => ManageReject::Army {
            error: match error {
                ArmyCommandError::NotYourHero(hero) => ArmyReject::NotYourHero { hero: hero.raw() },
                ArmyCommandError::NoGroup => ArmyReject::NoGroup {},
                ArmyCommandError::NoSlot(slot) => ArmyReject::NoSlot { slot },
                ArmyCommandError::NoStack(slot) => ArmyReject::NoStack { slot },
                ArmyCommandError::SameSlot => ArmyReject::SameSlot {},
                ArmyCommandError::TooManyCreatures => ArmyReject::TooManyCreatures {},
                ArmyCommandError::LastStack => ArmyReject::LastStack {},
                ArmyCommandError::OtherCreature => ArmyReject::OtherCreature {},
                ArmyCommandError::SplitCount(count) => ArmyReject::SplitCount { count },
                ArmyCommandError::Garrison(town) => ArmyReject::Garrison { town: town.raw() },
                ArmyCommandError::NoGarrison => ArmyReject::NoGarrison {},
                ArmyCommandError::NotOwn => ArmyReject::NotOwn {},
                ArmyCommandError::OnlyEmpty => ArmyReject::OnlyEmpty {},
            },
        },
        ManageError::Artifact(error) => ManageReject::Artifact {
            error: match error {
                MoveError::NoArtifact(place) => MoveReject::NoArtifact {
                    place: artifact_place(place),
                },
                MoveError::Unmovable(artifact) => MoveReject::Unmovable {
                    artifact: artifact.raw(),
                },
                MoveError::SamePlace => MoveReject::SamePlace {},
                MoveError::CannotPlace(place) => MoveReject::CannotPlace {
                    place: artifact_place(place),
                },
                MoveError::CannotReturn(place) => MoveReject::CannotReturn {
                    place: artifact_place(place),
                },
            },
        },
        ManageError::Combine(error) => ManageReject::Combine {
            error: match error {
                CombineError::NoArtifact(at) => CombineReject::NoArtifact { at: position(at) },
                CombineError::Incomplete(at) => CombineReject::Incomplete { at: position(at) },
                CombineError::NotCombination(at) => {
                    CombineReject::NotCombination { at: position(at) }
                }
            },
        },
        ManageError::NotOnMap => ManageReject::NotOnMap {},
        ManageError::InTown => ManageReject::InTown {},
        ManageError::Critical => ManageReject::Critical {},
        ManageError::LastHero => ManageReject::LastHero {},
        ManageError::NoUpgrade => ManageReject::NoUpgrade {},
        // E24 M6 T9 (v161).
        ManageError::NoTrade => ManageReject::NoTrade {},
        // E24 M6 T9 (v167).
        ManageError::InHand => ManageReject::InHand {},
        ManageError::TooManySteps => ManageReject::TooManySteps {},
        ManageError::NotActing => ManageReject::NotActing {},
    }
}
