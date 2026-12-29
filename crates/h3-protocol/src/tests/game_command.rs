//! The whole game's commands and rejections on the wire (E16 M5 T3a): every command maps to the
//! wire and back unchanged, every rejection maps losslessly (a test-only inverse gives the
//! engine's error back), both round-trip, for hand-built lists with every variant and for the
//! legal commands, the played commands and the rejections of games played at random on the
//! fixture maps.

use std::collections::BTreeSet;
use std::string::String;
use std::vec;
use std::vec::Vec;

use h3_adventure::{AdventureCommand, AdventureCommandError, CastError, StandError};
use h3_battle::{CommandError, Hex};
use h3_content::{CreatureTypeId, Formation as EngineFormation};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_game::{
    Actor, AltarAnswer, AltarError, AltarPlaces, Answer, ArenaChoice, ArmyCommand,
    ArmyCommandError, ArmyRef, ArmySlot, ArtifactPlace, BuildingId, ChestChoice, Consent,
    GameCommand, GameCommandError, HeldStep, HillFortAnswer, HillFortError, HireAnswer, HireError,
    Manage, ManageError, MapCastError, MarketAnswer, MarketError, NoopSink, Position, SchoolChoice,
    SkillOffer, SystemCommand, TavernAnswer, TavernError, TownArmy, TownCommand, TownCommandError,
    TownHeroChange, UniversityAnswer,
};
use h3_heroes::{CombineError, MoveError};
use h3_kernel::handle::Handle;
use h3_kernel::rng::{Rng, StreamId};
use h3_sim::adventure::AdventureEnv;
use h3_sim::adventure::rollout::choose;

use super::game::{RULES, round_trips};
use super::mapping::ENGINE_ERRORS;
use crate::map::from_engine;
use crate::map::game::{command, command_to_engine, reject};
use crate::wire::game as w;

fn slot(army: ArmyRef, slot: u8) -> ArmySlot {
    ArmySlot { army, slot }
}

/// A command of every kind, with every variant of the parts they hold.
pub(super) fn every_command() -> Vec<GameCommand> {
    let hero = HeroId::new(3);
    let at = h3_adventure::Pos::new(4, 5, 1);
    let mut commands = vec![
        GameCommand::EndTurn,
        GameCommand::Adventure(AdventureCommand::MoveHero {
            hero,
            path: vec![at, h3_adventure::Pos::new(5, 6, 1)],
        }),
        GameCommand::Adventure(AdventureCommand::MoveHero {
            hero,
            path: Vec::new(),
        }),
        GameCommand::Adventure(AdventureCommand::BuildBoat {
            object_type: Handle::from_raw(12),
            anchor: at,
        }),
        GameCommand::Adventure(AdventureCommand::Revisit { hero }),
        // E09 T82 (v128): a dig.
        GameCommand::Adventure(AdventureCommand::Dig { hero }),
        // F5 (v112): a walk streamed.
        GameCommand::Adventure(AdventureCommand::Walk {
            hero,
            path: vec![at, h3_adventure::Pos::new(5, 6, 1)],
        }),
        // E12 T39 (v153): a flight with its stop.
        GameCommand::Adventure(AdventureCommand::FlyTo {
            hero,
            path: vec![at, h3_adventure::Pos::new(5, 6, 1)],
            stop: 0,
        }),
        GameCommand::Battle(h3_battle::Command::Wait),
        GameCommand::Battle(h3_battle::Command::Move { to: Hex(17) }),
    ];
    let answers = [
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
        Answer::University(UniversityAnswer::Buy(2)),
        Answer::University(UniversityAnswer::Leave),
        Answer::Hire(HireAnswer::Buy {
            creature: CreatureTypeId::from_raw(40),
            amount: 9,
        }),
        Answer::Hire(HireAnswer::Close),
        // E09 T39a: a map Tavern's.
        Answer::Tavern(TavernAnswer::Hire { slot: 1 }),
        Answer::Tavern(TavernAnswer::Close),
        // E08 T133b (v75): a market's.
        Answer::Market(MarketAnswer::Trade {
            give: Handle::from_raw(6),
            take: Handle::from_raw(0),
            lots: 3,
        }),
        Answer::Market(MarketAnswer::Transfer {
            resource: Handle::from_raw(2),
            amount: 40,
            to: PlayerId::new(1),
        }),
        Answer::Market(MarketAnswer::Ask {
            resource: Handle::from_raw(2),
            to: PlayerId::new(1),
        }),
        Answer::Market(MarketAnswer::Sell {
            slot: 4,
            take: Handle::from_raw(6),
            lots: 12,
        }),
        Answer::Market(MarketAnswer::Buy {
            entry: 6,
            pay: Handle::from_raw(5),
        }),
        // E09 T58b (v86): a town's artifact sale, worn and in the backpack.
        Answer::Market(MarketAnswer::SellArtifact {
            place: ArtifactPlace::Worn(Position(13)),
            take: Handle::from_raw(6),
        }),
        Answer::Market(MarketAnswer::SellArtifact {
            place: ArtifactPlace::Backpack(63),
            take: Handle::from_raw(0),
        }),
        Answer::Market(MarketAnswer::Leave),
        // E08 T134a (v76): an Altar's.
        Answer::Altar(AltarAnswer::Artifacts(AltarPlaces::from_bits(
            1 << 31 | 1,
            1 << 63 | 1 << 2,
        ))),
        Answer::Altar(AltarAnswer::Creatures([0, 5, 0, 0, 12, 0, 1])),
        Answer::Altar(AltarAnswer::Leave),
        // E08 T134b1 (v77): a Hill Fort's.
        Answer::HillFort(HillFortAnswer::Upgrade(6)),
        Answer::HillFort(HillFortAnswer::All),
        Answer::HillFort(HillFortAnswer::Leave),
        Answer::Close,
        // F5 (v112): a walk's stop.
        Answer::Stop,
    ];
    commands.extend(answers.map(GameCommand::Answer));
    let manage = [
        Manage::Army(ArmyCommand::Move {
            from: slot(ArmyRef::Hero(hero), 0),
            to: slot(ArmyRef::Group, 1),
        }),
        Manage::Army(ArmyCommand::Split {
            from: slot(ArmyRef::Garrison(TownId::new(2)), 3),
            to: slot(ArmyRef::Hero(hero), 4),
            count: 7,
        }),
        Manage::Army(ArmyCommand::Dismiss {
            at: slot(ArmyRef::Hero(hero), 6),
        }),
        // E08 T114a2: a map garrison's army in its exchange.
        Manage::Army(ArmyCommand::Move {
            from: slot(ArmyRef::Hero(hero), 1),
            to: slot(ArmyRef::MapGarrison, 5),
        }),
        Manage::Formation {
            hero,
            formation: EngineFormation::Loose,
        },
        Manage::Formation {
            hero,
            formation: EngineFormation::Tight,
        },
        Manage::Tactics { hero, on: true },
        Manage::Tactics { hero, on: false },
        Manage::Artifact {
            from: (hero, ArtifactPlace::Worn(Position(5))),
            to: (HeroId::new(4), ArtifactPlace::Backpack(2)),
        },
        Manage::Assemble {
            hero,
            at: Position(1),
        },
        Manage::Disassemble {
            hero,
            at: Position(0),
        },
        Manage::Dismiss { hero },
        // E12 T46 (v156).
        Manage::Upgrade {
            hero,
            slot: 6,
            target: CreatureTypeId::from_raw(137),
        },
        // E24 M6 T9 (v161).
        Manage::Pass,
        // E24 M6 T9 (v167): a held artifact's steps, each kind.
        Manage::Held {
            from: (hero, ArtifactPlace::Worn(Position(2))),
            steps: vec![
                HeldStep::Drop {
                    hero: HeroId::new(4),
                    at: ArtifactPlace::Worn(Position(10)),
                },
                HeldStep::Assemble {
                    hero: HeroId::new(4),
                    at: Position(10),
                },
                HeldStep::Disassemble {
                    hero,
                    at: Position(3),
                },
                HeldStep::Drop {
                    hero,
                    at: ArtifactPlace::Backpack(63),
                },
            ],
        },
    ];
    commands.extend(manage.map(GameCommand::Manage));
    commands.push(GameCommand::Town(TownCommand::Build {
        town: TownId::new(3),
        building: BuildingId::from_index(9).unwrap(),
    }));
    // E09 T27 (protocol v59).
    commands.push(GameCommand::Town(TownCommand::Recruit {
        town: TownId::new(1),
        building: BuildingId::from_index(30).unwrap(),
    }));
    // E09 T28a (protocol v64).
    commands.extend(
        [
            TownHeroChange::Enter,
            TownHeroChange::Leave,
            TownHeroChange::Swap,
        ]
        .map(|change| {
            GameCommand::Town(TownCommand::Heroes {
                town: TownId::new(2),
                change,
            })
        }),
    );
    // E09 T38a1 (protocol v71).
    commands.push(GameCommand::Town(TownCommand::Hire {
        town: TownId::new(1),
        slot: 1,
    }));
    // E09 T49a2 (protocol v79).
    commands.push(GameCommand::Town(TownCommand::Open {
        town: TownId::new(2),
    }));
    // E09 T49b (protocol v80).
    commands.push(GameCommand::Town(TownCommand::BuySpellBook {
        town: TownId::new(3),
    }));
    // E09 T58a1 (protocol v85).
    commands.push(GameCommand::Town(TownCommand::Market {
        town: TownId::new(4),
    }));
    // E09 T59a (protocol v87).
    commands.push(GameCommand::Town(TownCommand::BuyWarMachine {
        town: TownId::new(1),
        building: BuildingId::from_index(16).unwrap(),
    }));
    commands.push(GameCommand::Town(TownCommand::BuildBoat {
        town: TownId::new(2),
    }));
    // E09 T59b1 (protocol v88).
    commands.push(GameCommand::Town(TownCommand::University {
        town: TownId::new(3),
        hero: HeroId::new(2),
    }));
    // E09 T59b2 (protocol v90): both armies.
    for (army, slot) in [(TownArmy::Visitor, 0), (TownArmy::Garrison, 6)] {
        commands.push(GameCommand::Town(TownCommand::Transform {
            town: TownId::new(3),
            army,
            slot,
        }));
        // E09 T70 (protocol v101): an upgrade from both armies.
        commands.push(GameCommand::Town(TownCommand::Upgrade {
            town: TownId::new(3),
            army,
            slot,
            target: Handle::from_raw(13),
        }));
    }
    // E09 T79a (protocol v117): the Castle Gate.
    commands.push(GameCommand::Town(TownCommand::CastleGate {
        town: TownId::new(3),
        target: TownId::new(1),
    }));
    // E09 T90b (protocol v139): the town screen's switch.
    commands.push(GameCommand::Town(TownCommand::Switch {
        town: TownId::new(2),
    }));
    // E08 T142a (v82): a cast without and with a target.
    commands.push(GameCommand::Cast {
        hero: HeroId::new(1),
        spell: Handle::from_raw(6),
        target: None,
    });
    commands.push(GameCommand::Cast {
        hero: HeroId::new(2),
        spell: Handle::from_raw(8),
        target: Some(h3_adventure::Pos::new(12, 4, 1)),
    });
    // E24 M8 T6c (v148): a player's Quick Combat, on and off.
    commands.extend([true, false].map(|on| GameCommand::QuickCombat { on }));
    // E16 M5 T14 (v56): the system actor's own commands.
    let player = PlayerId::new(1);
    commands.extend(
        [
            SystemCommand::EndTurn { player },
            SystemCommand::Answer { player },
            SystemCommand::Battle {
                player,
                command: h3_battle::Command::Defend,
            },
            // E10 T6a (v94): the host's hand-over.
            SystemCommand::HandOver { player },
            // F5 (v112): the host's step of a walk.
            SystemCommand::Step { player },
            // E12 T9b (v124): the host's take-over.
            SystemCommand::TakeOver { player },
        ]
        .map(GameCommand::System),
    );
    commands
}

/// A rejection of every kind, with every variant of the parts they hold.
fn every_rejection() -> Vec<GameCommandError> {
    use GameCommandError as E;
    let hero = HeroId::new(2);
    let mut errors = vec![
        E::UnknownPlayer(PlayerId::new(9)),
        E::NotYourTurn(PlayerId::new(1)),
        E::DecisionOpen,
        E::NoDecision,
        E::OfferGone,
        E::BattleOpen,
        E::NoBattle,
        E::NotYourSide,
        E::NotForSystem,
        E::SystemOnly,
        E::WrongAnswer,
        E::WaitingForLevelUp(PlayerId::new(0)),
        E::SlotClosed,
        E::CannotPay,
        E::Manage(ManageError::NotYourHero(hero)),
        E::Manage(ManageError::NotTogether),
    ];
    errors.extend(ENGINE_ERRORS.map(E::Battle));
    {
        use AdventureCommandError as A;
        let stand = [
            StandError::Outside,
            StandError::Terrain,
            StandError::Blocked,
            StandError::Occupied,
            StandError::Visited,
        ];
        errors.extend(
            stand
                .map(|error| A::Blocked { step: 4, error })
                .into_iter()
                .chain([
                    A::NotYourHero(hero),
                    A::EmptyPath,
                    A::NotNeighbour { step: 0 },
                    A::Unexplored { step: 1 },
                    A::Visit { step: 2 },
                    A::FromAbove { step: 3 },
                    A::PastVisit { step: 5 },
                    A::NoStop { step: 6 },
                    A::NotFlying,
                    A::TooFewPoints {
                        step: 7,
                        cost: 150,
                        points: 99,
                    },
                    A::Boat { step: 8 },
                    A::Landing { step: 9 },
                    A::Coast { step: 10 },
                    A::UnknownObject,
                    A::NotOwner,
                    A::NoBoatTile,
                    A::BoatTileTaken,
                    A::NothingToRevisit,
                    A::NotFullDay,
                    A::BackpackFull,
                    A::Water,
                    A::NotDiggable,
                ])
                .map(E::Adventure),
        );
    }
    {
        use ArmyCommandError as A;
        errors.extend(
            [
                A::NotYourHero(hero),
                A::NoGroup,
                A::NoSlot(7),
                A::NoStack(3),
                A::SameSlot,
                A::TooManyCreatures,
                A::LastStack,
                A::OtherCreature,
                A::SplitCount(0),
                A::Garrison(TownId::new(5)),
                A::NoGarrison,
                A::NotOwn,
                A::OnlyEmpty,
            ]
            .map(|error| E::Manage(ManageError::Army(error))),
        );
    }
    let worn = ArtifactPlace::Worn(Position(8));
    let backpack = ArtifactPlace::Backpack(3);
    errors.extend(
        [
            MoveError::NoArtifact(worn),
            MoveError::NoArtifact(backpack),
            MoveError::Unmovable(Handle::from_raw(1)),
            MoveError::SamePlace,
            MoveError::CannotPlace(worn),
            MoveError::CannotReturn(backpack),
        ]
        .map(|error| E::Manage(ManageError::Artifact(error))),
    );
    errors.extend(
        [
            CombineError::NoArtifact(Position(2)),
            CombineError::Incomplete(Position(4)),
            CombineError::NotCombination(Position(6)),
        ]
        .map(|error| E::Manage(ManageError::Combine(error))),
    );
    errors.extend(
        [
            ManageError::NotOnMap,
            ManageError::InTown,
            ManageError::LastHero,
            // E10 T10b2 (v98).
            ManageError::Critical,
            // E12 T46 (v156).
            ManageError::NoUpgrade,
            // E24 M6 T9 (v161).
            ManageError::NoTrade,
            ManageError::InHand,
            ManageError::TooManySteps,
            ManageError::NotActing,
        ]
        .map(E::Manage),
    );
    errors.extend(
        [
            HireError::NoSource,
            HireError::NotOffered(CreatureTypeId::from_raw(13)),
            HireError::Amount(0),
            HireError::NoRoom,
            // E10 T3b1 (v89).
            HireError::ReadOnly,
        ]
        .map(E::Hire),
    );
    errors.extend(
        [
            TownCommandError::UnknownTown,
            TownCommandError::NotOwner,
            TownCommandError::UnknownBuilding,
            TownCommandError::Built,
            TownCommandError::Forbidden,
            TownCommandError::NoGrail,
            TownCommandError::Requirements,
            TownCommandError::Capitol,
            TownCommandError::OfferedAs(BuildingId::from_index(37).unwrap()),
            TownCommandError::BuiltToday,
            TownCommandError::NotRecruiting,
            TownCommandError::NotStanding,
            TownCommandError::NothingSummoned,
            TownCommandError::GarrisonHeld,
            TownCommandError::NoVisitor,
            TownCommandError::ArmiesDoNotFit,
            TownCommandError::TooManyCreatures,
            TownCommandError::NoGarrisonHero,
            TownCommandError::EntranceHeld,
            TownCommandError::TooManyHeroes,
            TownCommandError::EmptyArmy,
            TownCommandError::NoTavern,
            TownCommandError::UnknownSlot,
            TownCommandError::EmptySlot,
            TownCommandError::NoGuild,
            TownCommandError::NoHero,
            TownCommandError::HasSpellBook,
            TownCommandError::NoMarket,
            TownCommandError::NoWarMachine,
            TownCommandError::HasWarMachine,
            TownCommandError::BoatSpotTaken,
            TownCommandError::NoUniversity,
            TownCommandError::NotTownHero,
            TownCommandError::NoTransformer,
            TownCommandError::NothingToTransform,
            TownCommandError::NoUpgrade,
            TownCommandError::NoGate,
            TownCommandError::Target,
        ]
        .map(E::Town),
    );
    errors.extend(
        [
            TavernError::UnknownSlot,
            TavernError::EmptySlot,
            TavernError::TooManyHeroes,
            TavernError::Occupied,
        ]
        .map(E::Tavern),
    );
    errors.extend(
        [
            MarketError::Visit,
            MarketError::Screen,
            MarketError::SameResource,
            MarketError::Amount(7),
            MarketError::Recipient,
            MarketError::Slot(3),
            MarketError::LastCreature,
            MarketError::Entry(5),
            MarketError::NoPrice,
            MarketError::NoRoom,
            MarketError::Place(ArtifactPlace::Worn(Position(2))),
            MarketError::Place(ArtifactPlace::Backpack(4)),
            MarketError::NotTradable,
        ]
        .map(E::Market),
    );
    errors.extend(
        [
            AltarError::Visit,
            AltarError::Screen,
            AltarError::Places,
            AltarError::Kept(Handle::from_raw(9)),
            AltarError::Amount(4),
            AltarError::LastCreature,
            AltarError::Nothing,
        ]
        .map(E::Altar),
    );
    errors.extend(
        [
            HillFortError::Visit,
            HillFortError::NoUpgrade(5),
            HillFortError::Nothing,
        ]
        .map(E::HillFort),
    );
    errors.extend(
        [
            MapCastError::NotYourHero(HeroId::new(3)),
            MapCastError::Unknown(Handle::from_raw(6)),
            MapCastError::NotOnMap(Handle::from_raw(2)),
            MapCastError::Target,
            MapCastError::SpellPoints,
            MapCastError::Ground,
            MapCastError::AntiMagic,
            MapCastError::Adventure(CastError::NotYourHero(HeroId::new(4))),
            MapCastError::Adventure(CastError::InBoat),
            MapCastError::Adventure(CastError::AlreadyOn),
            MapCastError::Adventure(CastError::NotHigher),
            MapCastError::Adventure(CastError::NoWater),
            MapCastError::Adventure(CastError::OutOfWindow),
            MapCastError::Adventure(CastError::NoBoat),
            MapCastError::Adventure(CastError::NoPoints),
            MapCastError::Adventure(CastError::NoCastsLeft),
            MapCastError::Adventure(CastError::NotFree),
            MapCastError::Adventure(CastError::WrongKind),
            // E09 T78 (v116).
            MapCastError::Adventure(CastError::NoTown),
            MapCastError::Adventure(CastError::Occupied),
            MapCastError::Adventure(CastError::NotDestination),
        ]
        .map(E::Cast),
    );
    // E10 T3b1 (v89): no gift to a meeting's ally's hero.
    errors.push(E::AllyHero(HeroId::new(6)));
    // E10 T4 (v92): a system command for a defeated player; the game over.
    errors.extend([E::Defeated(PlayerId::new(2)), E::GameOver]);
    // E10 T6a (v94): a hand-over of a player that is not human.
    errors.push(E::NotHuman(PlayerId::new(3)));
    // E12 T9b (v124): a take-over of a player that is human.
    errors.push(E::Human(PlayerId::new(4)));
    errors
}

// The rejections' inverse: the wire back to the engine's error, field by field (test code,
// independent of the mapping it checks; the battle's codes by the battle's own mapping, which
// `tests/mapping.rs` checks one to one).

fn step_back(step: u32) -> usize {
    usize::try_from(step).unwrap()
}

fn place_back(place: w::ArtifactPlace) -> ArtifactPlace {
    match place {
        w::ArtifactPlace::Worn { position } => ArtifactPlace::Worn(Position(position.into())),
        w::ArtifactPlace::Backpack { index } => ArtifactPlace::Backpack(index.into()),
    }
}

fn adventure_back(error: w::AdventureReject) -> AdventureCommandError {
    use AdventureCommandError as A;
    use w::AdventureReject as R;
    match error {
        R::NotYourHero { hero } => A::NotYourHero(HeroId::new(hero)),
        R::EmptyPath {} => A::EmptyPath,
        R::NotNeighbour { step } => A::NotNeighbour {
            step: step_back(step),
        },
        R::Unexplored { step } => A::Unexplored {
            step: step_back(step),
        },
        R::Blocked { step, error } => A::Blocked {
            step: step_back(step),
            error: match error {
                w::StandReject::Outside => StandError::Outside,
                w::StandReject::Terrain => StandError::Terrain,
                w::StandReject::Blocked => StandError::Blocked,
                w::StandReject::Occupied => StandError::Occupied,
                w::StandReject::Visited => StandError::Visited,
            },
        },
        R::Visit { step } => A::Visit {
            step: step_back(step),
        },
        R::FromAbove { step } => A::FromAbove {
            step: step_back(step),
        },
        R::PastVisit { step } => A::PastVisit {
            step: step_back(step),
        },
        R::NoStop { step } => A::NoStop {
            step: step_back(step),
        },
        R::NotFlying {} => A::NotFlying,
        R::TooFewPoints { step, cost, points } => A::TooFewPoints {
            step: step_back(step),
            cost,
            points,
        },
        R::Boat { step } => A::Boat {
            step: step_back(step),
        },
        R::Landing { step } => A::Landing {
            step: step_back(step),
        },
        R::Coast { step } => A::Coast {
            step: step_back(step),
        },
        R::UnknownObject {} => A::UnknownObject,
        R::NotOwner {} => A::NotOwner,
        R::NoBoatTile {} => A::NoBoatTile,
        R::BoatTileTaken {} => A::BoatTileTaken,
        R::NothingToRevisit {} => A::NothingToRevisit,
        R::NotFullDay {} => A::NotFullDay,
        R::BackpackFull {} => A::BackpackFull,
        R::Water {} => A::Water,
        R::NotDiggable {} => A::NotDiggable,
    }
}

fn manage_back(error: w::ManageReject) -> ManageError {
    match error {
        w::ManageReject::NotYourHero { hero } => ManageError::NotYourHero(HeroId::new(hero)),
        w::ManageReject::NotTogether {} => ManageError::NotTogether,
        w::ManageReject::Army { error } => ManageError::Army({
            use ArmyCommandError as A;
            use w::ArmyReject as R;
            match error {
                R::NotYourHero { hero } => A::NotYourHero(HeroId::new(hero)),
                R::NoGroup {} => A::NoGroup,
                R::NoSlot { slot } => A::NoSlot(slot),
                R::NoStack { slot } => A::NoStack(slot),
                R::SameSlot {} => A::SameSlot,
                R::TooManyCreatures {} => A::TooManyCreatures,
                R::LastStack {} => A::LastStack,
                R::OtherCreature {} => A::OtherCreature,
                R::SplitCount { count } => A::SplitCount(count),
                R::Garrison { town } => A::Garrison(TownId::new(town)),
                R::NoGarrison {} => A::NoGarrison,
                R::NotOwn {} => A::NotOwn,
                R::OnlyEmpty {} => A::OnlyEmpty,
            }
        }),
        w::ManageReject::Artifact { error } => ManageError::Artifact(match error {
            w::MoveReject::NoArtifact { place } => MoveError::NoArtifact(place_back(place)),
            w::MoveReject::Unmovable { artifact } => {
                MoveError::Unmovable(Handle::from_raw(artifact))
            }
            w::MoveReject::SamePlace {} => MoveError::SamePlace,
            w::MoveReject::CannotPlace { place } => MoveError::CannotPlace(place_back(place)),
            w::MoveReject::CannotReturn { place } => MoveError::CannotReturn(place_back(place)),
        }),
        w::ManageReject::Combine { error } => ManageError::Combine(match error {
            w::CombineReject::NoArtifact { at } => CombineError::NoArtifact(Position(at.into())),
            w::CombineReject::Incomplete { at } => CombineError::Incomplete(Position(at.into())),
            w::CombineReject::NotCombination { at } => {
                CombineError::NotCombination(Position(at.into()))
            }
        }),
        w::ManageReject::NotOnMap {} => ManageError::NotOnMap,
        w::ManageReject::InTown {} => ManageError::InTown,
        w::ManageReject::LastHero {} => ManageError::LastHero,
        w::ManageReject::Critical {} => ManageError::Critical,
        w::ManageReject::NoUpgrade {} => ManageError::NoUpgrade,
        w::ManageReject::NoTrade {} => ManageError::NoTrade,
        w::ManageReject::InHand {} => ManageError::InHand,
        w::ManageReject::TooManySteps {} => ManageError::TooManySteps,
        w::ManageReject::NotActing {} => ManageError::NotActing,
    }
}

/// The engine's error of a rejection; none for the session's own (E16 M5 T8a, T8b, T18, M7 T2,
/// E24 M8 T6c).
fn reject_back(reject: w::GameReject) -> Option<GameCommandError> {
    use GameCommandError as E;
    use w::GameReject as R;
    Some(match reject {
        R::NotSeated {}
        | R::NotStarted {}
        | R::AlreadyAsked {}
        | R::Stale {}
        | R::TurnLimit {}
        | R::BattleLimit {}
        | R::NotHost {}
        | R::AlreadyStarted {}
        | R::NotOver {}
        | R::Unverified {}
        | R::NoMapFile {}
        | R::QuestionOpen {}
        | R::NoQuestion {}
        | R::SaveKept {} => return None,
        R::UnknownPlayer { player } => E::UnknownPlayer(PlayerId::new(player)),
        R::NotYourTurn { player } => E::NotYourTurn(PlayerId::new(player)),
        R::DecisionOpen {} => E::DecisionOpen,
        R::NoDecision {} => E::NoDecision,
        R::OfferGone {} => E::OfferGone,
        R::Adventure { error } => E::Adventure(adventure_back(error)),
        R::BattleOpen {} => E::BattleOpen,
        R::NoBattle {} => E::NoBattle,
        R::NotYourSide {} => E::NotYourSide,
        R::Battle { code } => E::Battle(battle_back(code)),
        R::NotForSystem {} => E::NotForSystem,
        R::SystemOnly {} => E::SystemOnly,
        R::WrongAnswer {} => E::WrongAnswer,
        // The owner is not on the wire (E16 M5 T19): the hand-built list's is the first player.
        R::WaitingForLevelUp {} => E::WaitingForLevelUp(PlayerId::new(0)),
        R::Manage { error } => E::Manage(manage_back(error)),
        R::SlotClosed {} => E::SlotClosed,
        R::CannotPay {} => E::CannotPay,
        R::Hire { error } => E::Hire(match error {
            w::HireReject::NoSource {} => HireError::NoSource,
            w::HireReject::NotOffered { creature } => {
                HireError::NotOffered(CreatureTypeId::from_raw(creature))
            }
            w::HireReject::Amount { amount } => HireError::Amount(amount),
            w::HireReject::NoRoom {} => HireError::NoRoom,
            w::HireReject::ReadOnly {} => HireError::ReadOnly,
        }),
        R::Town { error } => E::Town(match error {
            w::TownReject::UnknownTown {} => TownCommandError::UnknownTown,
            w::TownReject::NotOwner {} => TownCommandError::NotOwner,
            w::TownReject::UnknownBuilding {} => TownCommandError::UnknownBuilding,
            w::TownReject::Built {} => TownCommandError::Built,
            w::TownReject::Forbidden {} => TownCommandError::Forbidden,
            w::TownReject::NoGrail {} => TownCommandError::NoGrail,
            w::TownReject::Requirements {} => TownCommandError::Requirements,
            w::TownReject::Capitol {} => TownCommandError::Capitol,
            w::TownReject::OfferedAs { building } => {
                TownCommandError::OfferedAs(BuildingId::from_index(usize::from(building)).unwrap())
            }
            w::TownReject::BuiltToday {} => TownCommandError::BuiltToday,
            w::TownReject::NotRecruiting {} => TownCommandError::NotRecruiting,
            w::TownReject::NotStanding {} => TownCommandError::NotStanding,
            w::TownReject::NothingSummoned {} => TownCommandError::NothingSummoned,
            w::TownReject::GarrisonHeld {} => TownCommandError::GarrisonHeld,
            w::TownReject::NoVisitor {} => TownCommandError::NoVisitor,
            w::TownReject::ArmiesDoNotFit {} => TownCommandError::ArmiesDoNotFit,
            w::TownReject::TooManyCreatures {} => TownCommandError::TooManyCreatures,
            w::TownReject::NoGarrisonHero {} => TownCommandError::NoGarrisonHero,
            w::TownReject::EntranceHeld {} => TownCommandError::EntranceHeld,
            w::TownReject::TooManyHeroes {} => TownCommandError::TooManyHeroes,
            w::TownReject::EmptyArmy {} => TownCommandError::EmptyArmy,
            w::TownReject::NoTavern {} => TownCommandError::NoTavern,
            w::TownReject::UnknownSlot {} => TownCommandError::UnknownSlot,
            w::TownReject::EmptySlot {} => TownCommandError::EmptySlot,
            w::TownReject::NoGuild {} => TownCommandError::NoGuild,
            w::TownReject::NoHero {} => TownCommandError::NoHero,
            w::TownReject::HasSpellBook {} => TownCommandError::HasSpellBook,
            w::TownReject::NoUniversity {} => TownCommandError::NoUniversity,
            w::TownReject::NotTownHero {} => TownCommandError::NotTownHero,
            w::TownReject::NoTransformer {} => TownCommandError::NoTransformer,
            w::TownReject::NothingToTransform {} => TownCommandError::NothingToTransform,
            w::TownReject::NoUpgrade {} => TownCommandError::NoUpgrade,
            w::TownReject::NoGate {} => TownCommandError::NoGate,
            w::TownReject::Target {} => TownCommandError::Target,
            w::TownReject::NoMarket {} => TownCommandError::NoMarket,
            w::TownReject::NoWarMachine {} => TownCommandError::NoWarMachine,
            w::TownReject::HasWarMachine {} => TownCommandError::HasWarMachine,
            w::TownReject::BoatSpotTaken {} => TownCommandError::BoatSpotTaken,
        }),
        R::Tavern { error } => E::Tavern(match error {
            w::TavernReject::UnknownSlot {} => TavernError::UnknownSlot,
            w::TavernReject::EmptySlot {} => TavernError::EmptySlot,
            w::TavernReject::TooManyHeroes {} => TavernError::TooManyHeroes,
            w::TavernReject::Occupied {} => TavernError::Occupied,
        }),
        R::Market { error } => E::Market(match error {
            w::MarketReject::Visit {} => MarketError::Visit,
            w::MarketReject::Screen {} => MarketError::Screen,
            w::MarketReject::SameResource {} => MarketError::SameResource,
            w::MarketReject::Amount { amount } => MarketError::Amount(amount),
            w::MarketReject::Recipient {} => MarketError::Recipient,
            w::MarketReject::Slot { slot } => MarketError::Slot(slot),
            w::MarketReject::LastCreature {} => MarketError::LastCreature,
            w::MarketReject::Entry { entry } => MarketError::Entry(entry),
            w::MarketReject::NoPrice {} => MarketError::NoPrice,
            w::MarketReject::NoRoom {} => MarketError::NoRoom,
            w::MarketReject::Place { place } => MarketError::Place(place_back(place)),
            w::MarketReject::NotTradable {} => MarketError::NotTradable,
        }),
        R::Altar { error } => E::Altar(match error {
            w::AltarReject::Visit {} => AltarError::Visit,
            w::AltarReject::Screen {} => AltarError::Screen,
            w::AltarReject::Places {} => AltarError::Places,
            w::AltarReject::Kept { artifact } => AltarError::Kept(Handle::from_raw(artifact)),
            w::AltarReject::Amount { slot } => AltarError::Amount(slot),
            w::AltarReject::LastCreature {} => AltarError::LastCreature,
            w::AltarReject::Nothing {} => AltarError::Nothing,
        }),
        R::HillFort { error } => E::HillFort(match error {
            w::HillFortReject::Visit {} => HillFortError::Visit,
            w::HillFortReject::NoUpgrade { slot } => HillFortError::NoUpgrade(slot),
            w::HillFortReject::Nothing {} => HillFortError::Nothing,
        }),
        R::Cast { error } => E::Cast(match error {
            w::CastReject::NotYourHero { hero } => MapCastError::NotYourHero(HeroId::new(hero)),
            w::CastReject::Unknown { spell } => MapCastError::Unknown(Handle::from_raw(spell)),
            w::CastReject::NotOnMap { spell } => MapCastError::NotOnMap(Handle::from_raw(spell)),
            w::CastReject::Target {} => MapCastError::Target,
            w::CastReject::SpellPoints {} => MapCastError::SpellPoints,
            w::CastReject::Ground {} => MapCastError::Ground,
            w::CastReject::AntiMagic {} => MapCastError::AntiMagic,
            w::CastReject::Adventure { error } => MapCastError::Adventure(match error {
                w::SpellReject::NotYourHero { hero } => CastError::NotYourHero(HeroId::new(hero)),
                w::SpellReject::InBoat {} => CastError::InBoat,
                w::SpellReject::AlreadyOn {} => CastError::AlreadyOn,
                w::SpellReject::NotHigher {} => CastError::NotHigher,
                w::SpellReject::NoWater {} => CastError::NoWater,
                w::SpellReject::OutOfWindow {} => CastError::OutOfWindow,
                w::SpellReject::NoBoat {} => CastError::NoBoat,
                w::SpellReject::NoPoints {} => CastError::NoPoints,
                w::SpellReject::NoCastsLeft {} => CastError::NoCastsLeft,
                w::SpellReject::NotFree {} => CastError::NotFree,
                w::SpellReject::WrongKind {} => CastError::WrongKind,
                w::SpellReject::NoTown {} => CastError::NoTown,
                w::SpellReject::Occupied {} => CastError::Occupied,
                w::SpellReject::NotDestination {} => CastError::NotDestination,
            }),
        }),
        R::AllyHero { hero } => E::AllyHero(HeroId::new(hero)),
        R::Defeated { player } => E::Defeated(PlayerId::new(player)),
        R::GameOver {} => E::GameOver,
        R::NotHuman { player } => E::NotHuman(PlayerId::new(player)),
        R::Human { player } => E::Human(PlayerId::new(player)),
    })
}

/// The battle's engine error of a code: the one the battle's one-to-one mapping gives it.
fn battle_back(code: crate::wire::RejectCode) -> CommandError {
    let found: Vec<CommandError> = ENGINE_ERRORS
        .into_iter()
        .filter(|&e| from_engine::reject(e) == code)
        .collect();
    assert_eq!(found.len(), 1, "{code:?}");
    found[0]
}

/// The variant names of a value's `Debug` text, outermost first: what a list covers.
fn kinds<T: core::fmt::Debug>(value: &T) -> String {
    std::format!("{value:?}")
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|word| word.starts_with(|c: char| c.is_ascii_uppercase()))
        .collect::<Vec<_>>()
        .join(".")
}

#[test]
fn every_command_maps_to_the_wire_and_back_and_round_trips() {
    for c in every_command() {
        let wire = command(&c);
        round_trips(&wire);
        assert_eq!(command_to_engine(wire), Ok(c));
    }
}

#[test]
fn a_building_beyond_every_record_is_refused_before_the_engine() {
    let build = |building| w::GameCommand::Town {
        command: w::TownCommand::Build { town: 3, building },
    };
    let recruit = |building| w::GameCommand::Town {
        command: w::TownCommand::Recruit { town: 3, building },
    };
    // E09 T59a (v87): a war machine's purchase names its building too.
    let machine = |building| w::GameCommand::Town {
        command: w::TownCommand::BuyWarMachine { town: 3, building },
    };
    let refused = w::GameReject::Town {
        error: w::TownReject::UnknownBuilding {},
    };
    for command in [build, recruit, machine] {
        assert_eq!(command_to_engine(command(64)), Err(refused));
        assert_eq!(command_to_engine(command(u8::MAX)), Err(refused));
        assert!(command_to_engine(command(63)).is_ok());
    }
}

#[test]
fn every_rejection_maps_back_and_round_trips() {
    let errors = every_rejection();
    // 16 of the game's own (E16 M5 T14: `SystemOnly`), 33 of the battle's (BAT-Q65 (b):
    // `AutomaticOnly`, `NotAutomatic`), 26 of the adventure's
    // (E08 T105b2: `NothingToRevisit`; E09 T82: `NotFullDay`, `BackpackFull`, `Water`,
    // `NotDiggable`), 13 of the army's (E08 T114a2: `NoGarrison`, `NotOwn`,
    // `OnlyEmpty`), 6 of an artifact's move, 3 of a combination's, 5 of a hire's, 38 of a town's
    // (E09 T27: `NotRecruiting`, `NotStanding`, `NothingSummoned`; E09 T28a: `GarrisonHeld` to
    // `EmptyArmy`; E09 T38a1: `NoTavern`, `UnknownSlot`, `EmptySlot`; E09 T49b: `NoGuild`,
    // `NoHero`, `HasSpellBook`; E09 T58a1: `NoMarket`; E09 T59a: `NoWarMachine`,
    // `HasWarMachine`, `BoatSpotTaken`; E09 T59b1: `NoUniversity`, `NotTownHero`; E09 T59b2:
    // `NoTransformer`, `NothingToTransform`; E09 T70: `NoUpgrade`; E09 T79a: `NoGate`,
    // `Target`), 4 of a
    // dismissal's (E09 T38b2: `NotOnMap`, `InTown`, `LastHero`; E10 T10b2: `Critical`), 4 of a map Tavern's hire (E09 T39a), 13 of a market's (E08 T133b; E09 T58b:
    // `Place` worn and in the backpack, `NotTradable`), 7 of an
    // Altar's (E08 T134a), 3 of a Hill Fort's (E08 T134b1), 21 of a cast's (E08 T142a: 7 of the
    // game's, 5 of the spell's own; T143a: `NoWater`, `OutOfWindow`, `NoBoat`; T143b: `NoPoints`,
    // `NoCastsLeft`, `NotFree`, `WrongKind`, `NotBuilt` gone; E09 T78: `NoTown`, `Occupied`,
    // `NotDestination`); E10 T3b1: a hire's `ReadOnly`, the game's `AllyHero`; E10 T4: the game's
    // `Defeated`, `GameOver`; E10 T6a: `NotHuman`; E12 T9b: `Human`; E12 T39: `NotFlying`;
    // E12 T46: a specialist's `NoUpgrade`; E24 M6 T9: a trade's `NoTrade`, `NotActing`, a held
    // artifact's `InHand`, `TooManySteps`.
    assert_eq!(errors.len(), 203);
    let wire: BTreeSet<String> = errors.iter().map(|&e| kinds(&reject(e))).collect();
    assert_eq!(wire.len(), errors.len(), "distinct on the wire");
    for e in errors {
        let wire = reject(e);
        round_trips(&wire);
        assert_eq!(reject_back(wire), Some(e));
    }
    // Whose level-up holds the game is not told (E16 M5 T19; SRV-Q31): every owner's alike.
    let held = |player| reject(GameCommandError::WaitingForLevelUp(PlayerId::new(player)));
    assert_eq!(held(0), held(1));
    assert_eq!(
        serde_json::to_string(&held(1)).unwrap(),
        r#"{"WaitingForLevelUp":{}}"#
    );
    // The session's own (E16 M5 T8a, T8b, T18, M7 T2, E24 M8 T6c) are no engine error's.
    let own = [
        w::GameReject::NotSeated {},
        w::GameReject::NotStarted {},
        w::GameReject::AlreadyAsked {},
        w::GameReject::Stale {},
        w::GameReject::TurnLimit {},
        w::GameReject::BattleLimit {},
        w::GameReject::NotHost {},
        w::GameReject::AlreadyStarted {},
        w::GameReject::NotOver {},
        w::GameReject::Unverified {},
        w::GameReject::NoMapFile {},
        // E24 M8 T6c (v148): Auto Combat's question.
        w::GameReject::QuestionOpen {},
        w::GameReject::NoQuestion {},
        // E24 M8 (v168): a save of the game kept.
        w::GameReject::SaveKept {},
    ];
    for code in own {
        round_trips(&code);
        assert!(!wire.contains(&kinds(&code)));
        assert_eq!(reject_back(code), None);
    }
}

fn text<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap()
}

#[test]
fn the_commands_json_is_serdes_default_form() {
    let at = w::Pos {
        x: 3,
        y: 1,
        level: 0,
    };
    let path = w::GameCommand::Adventure {
        command: w::AdventureCommand::MoveHero {
            hero: 1,
            path: vec![at],
        },
    };
    assert_eq!(
        text(&path),
        r#"{"Adventure":{"command":{"MoveHero":{"hero":1,"path":[{"x":3,"y":1,"level":0}]}}}}"#
    );
    // F5 (v112): a walk, its stop and the host's step; since v171 the pace of its seat's client,
    // none in an echo.
    let walk = w::GameCommand::Adventure {
        command: w::AdventureCommand::Walk {
            hero: 1,
            path: vec![at],
            step_ms: None,
        },
    };
    let told = r#"{"Adventure":{"command":{"Walk":{"hero":1,"path":[{"x":3,"y":1,"level":0}],"step_ms":null}}}}"#;
    assert_eq!(text(&walk), told);
    // One of before v171 reads as it was.
    let before = told.replace(r#","step_ms":null"#, "");
    assert_eq!(
        serde_json::from_str::<w::GameCommand>(&before).unwrap(),
        walk
    );
    let paced = w::GameCommand::Adventure {
        command: w::AdventureCommand::Walk {
            hero: 1,
            path: vec![at],
            step_ms: Some(150),
        },
    };
    let named = told.replace("null", "150");
    assert_eq!(text(&paced), named);
    assert_eq!(
        serde_json::from_str::<w::GameCommand>(&named).unwrap(),
        paced
    );
    let stop = w::GameCommand::Answer {
        answer: w::Answer::Stop {},
    };
    assert_eq!(text(&stop), r#"{"Answer":{"answer":{"Stop":{}}}}"#);
    let step = w::GameCommand::System {
        command: w::SystemCommand::Step { player: 2 },
    };
    assert_eq!(
        text(&step),
        r#"{"System":{"command":{"Step":{"player":2}}}}"#
    );
    // E12 T39 (v153): a flight with its stop.
    let flight = w::GameCommand::Adventure {
        command: w::AdventureCommand::FlyTo {
            hero: 1,
            path: vec![at],
            stop: 3,
        },
    };
    assert_eq!(
        text(&flight),
        r#"{"Adventure":{"command":{"FlyTo":{"hero":1,"path":[{"x":3,"y":1,"level":0}],"stop":3}}}}"#
    );
    let ticked = r#"{"Adventure":{"command":{"Walk":{"hero":1,"path":[],"tick":2}}}}"#;
    assert!(serde_json::from_str::<w::GameCommand>(ticked).is_err());
    assert_eq!(text(&w::GameCommand::EndTurn {}), r#"{"EndTurn":{}}"#);
    let yes = w::GameCommand::Answer {
        answer: w::Answer::Offer {
            consent: w::Consent::Accept,
        },
    };
    assert_eq!(
        text(&yes),
        r#"{"Answer":{"answer":{"Offer":{"consent":"Accept"}}}}"#
    );
    let split = w::Manage::Army {
        command: w::ArmyCommand::Split {
            from: w::ArmySlot {
                army: w::ArmyRef::Hero { hero: 2 },
                slot: 0,
            },
            to: w::ArmySlot {
                army: w::ArmyRef::Group {},
                slot: 1,
            },
            count: 5,
        },
    };
    assert_eq!(
        text(&split),
        r#"{"Army":{"command":{"Split":{"from":{"army":{"Hero":{"hero":2}},"slot":0},"to":{"army":{"Group":{}},"slot":1},"count":5}}}}"#
    );
    let rejected = w::GameReject::Adventure {
        error: w::AdventureReject::Blocked {
            step: 2,
            error: w::StandReject::Occupied,
        },
    };
    assert_eq!(
        text(&rejected),
        r#"{"Adventure":{"error":{"Blocked":{"step":2,"error":"Occupied"}}}}"#
    );
    assert_eq!(
        text(&w::GameReject::Battle {
            code: crate::wire::RejectCode::NotYourTurn
        }),
        r#"{"Battle":{"code":"NotYourTurn"}}"#
    );
    // Unknown fields are refused, in a command's variants as in its structs.
    for extra in [
        r#"{"EndTurn":{"player":1}}"#,
        r#"{"Adventure":{"command":{"MoveHero":{"hero":1,"path":[],"owner":0}}}}"#,
        r#"{"Manage":{"manage":{"Tactics":{"hero":1,"on":true,"player":0}}}}"#,
        r#"{"Manage":{"manage":{"Artifact":{"from":{"hero":1,"place":{"Worn":{"position":0}},"x":1},"to":{"hero":1,"place":{"Backpack":{"index":0}}}}}}}"#,
    ] {
        assert!(
            serde_json::from_str::<w::GameCommand>(extra).is_err(),
            "{extra}"
        );
    }
}

/// Plays `steps` random steps of `map`: before each, every actor's legal commands and every
/// hero's management commands map back; the played command maps back; issued by every other
/// actor, its rejection maps back. Returns the rejections' kinds met.
fn check_played(map: &[u8], seed: u64, steps: usize, met: &mut BTreeSet<String>) -> usize {
    let rules = &*RULES;
    let m = h3_map::read(map, &h3_map::Limits::default()).unwrap();
    let setup = std::sync::Arc::new(h3_map::import(&m, rules).unwrap());
    // The fixtures' switch (E10 decision 26): the maps' players start without a town.
    let mut env = AdventureEnv::new(rules.clone(), setup, seed, 28)
        .unwrap()
        .endless();
    let mut rng = Rng::for_stream(seed, StreamId::AGENT);
    let back = |c: &GameCommand| {
        let wire = command(c);
        assert_eq!(command_to_engine(wire.clone()).as_ref(), Ok(c));
        wire
    };
    let mut checked = 0;
    let players: Vec<Actor> = (0..=u8::MAX)
        .take(env.state().players())
        .map(|p| Actor::Player(PlayerId::new(p)))
        .collect();
    let actors: Vec<Actor> = players.iter().copied().chain([Actor::System]).collect();
    for step in 0..steps {
        let state = env.state();
        for &actor in &actors {
            for c in h3_game::legal_commands(state, rules, actor) {
                back(&c);
                checked += 1;
            }
        }
        for hero in state.adventure().heroes() {
            let actor = Actor::Player(hero.owner);
            for m in h3_game::legal_management(state, rules, actor, hero.id) {
                back(&GameCommand::Manage(m));
                checked += 1;
            }
        }
        let Some(seat) = env.to_move().next() else {
            break;
        };
        let action = choose(&env, seat, &mut rng);
        let mut probe = env.fork();
        let (_, played) = probe.step_decoded(seat, action, &mut NoopSink).unwrap();
        let wire = back(&played);
        if step % 25 == 0 {
            round_trips(&wire);
        }
        for &actor in actors.iter().filter(|&&a| a != seat.actor()) {
            let mut state = env.state().clone();
            if let Err(e) = h3_game::apply(&mut state, rules, actor, played.clone(), &mut NoopSink)
            {
                assert_eq!(reject_back(reject(e)), Some(e), "step {step}");
                met.insert(kinds(&e));
                checked += 1;
            }
        }
        env = probe;
    }
    checked
}

#[test]
fn a_played_games_commands_and_rejections_map_back() {
    let maps: [(&[u8], u64); 3] = [
        (
            include_bytes!("../../../../fixtures/maps/e08-duel-36.h3m"),
            11,
        ),
        (
            include_bytes!("../../../../fixtures/maps/e09-towns-36.h3m"),
            12,
        ),
        (
            include_bytes!("../../../../fixtures/maps/e08-sea-36.h3m"),
            13,
        ),
    ];
    let mut met = BTreeSet::new();
    for (map, seed) in maps {
        let checked = check_played(map, seed, 300, &mut met);
        assert!(checked >= 1_000, "{checked}");
    }
    // Played commands of one actor issued by another: out of turn, by the system actor, a
    // battle's for the other side or without a battle, an answer without a decision.
    assert!(met.len() >= 5, "{met:?}");
}
