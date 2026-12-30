//! The adventure context's commands, their errors, outcomes and events (ADR-0017 point 1:
//! `h3-game` checks turn and phase, then passes a player's command here with the player as actor;
//! E08 T7b: `MoveHero`; T13b: its visits and their outcome, ADR-0017 point 10; T14b: the
//! Cartographer's offer; T15a: the observatories, the keys and the border guard's offer; T15b: the
//! border gates; T19a: the visit of another player's hero, which starts a battle). A
//! rejected command changes nothing and emits nothing. An event carries the players who may see
//! it, resolved when it is emitted (ADR-0016 point 6; E08 T8a).

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

use h3_content::{
    ArtifactTypeId, ContentKey, CreatureTypeId, Formation, HeroTypeId, ResourceId, Ruleset,
    SkillId, TerrainId,
};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::{ArtifactPlace, HeroChange, HeroDetails, Position, PrimarySkill, VisitBonus};

use crate::observe::KnownPart;
use crate::ruleset::{AdventureRuleset, AdventureSpell, ObjectTypeId};
use crate::setup::{Pos, StandError};
use crate::state::{
    AdventureState, DaySpellBook, DaySpells, HeldMarks, HeroOnMap, Visits, marks_in, spells_in,
};

/// A command to the adventure context, issued by a player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdventureCommand {
    /// Moves one of the player's heroes along `path` today (ADV-MOV-003 to ADV-MOV-007): each
    /// tile a neighbour of the one before (the first of the hero's), each step paid from the
    /// points left. The path is validated step by step and rejected whole: a step the hero
    /// cannot pay is a rejection, but for the path's last (ADV-MOV-006, MCL-Q189 (a)): the
    /// original's walk tries it, so the hero walks the steps before it and the points left are
    /// gone (survey §1.3); a flying or water-walking hero's only as the move's one step.
    /// Its last step may visit an object (ADV-OBJ-003): a step toward a pickup's, a border
    /// guard's or a border gate's visitable tile visits it from the tile before, which the hero
    /// does not leave (E08 T13b, T15a, T15b); a step onto a Cartographer's, an observatory's or a
    /// Keymaster's tent's enters it (T14a, T15a). A border gate whose key the player holds is
    /// crossed as any tile, anywhere on the path (ADV-VIS-005, T15b). A step toward another
    /// hero visits it from the tile before, as a neighbour-visited object: another player's
    /// starts a battle (GAM-BAT-004, E08 T19a), an own one makes a meeting (GAM-MET-001, T50).
    MoveHero {
        /// The hero.
        hero: HeroId,
        /// The tiles it steps onto, in order, without the one it stands on.
        path: Vec<Pos>,
    },
    /// `MoveHero` streamed (F5, ADV-MOV-013, GAM-DEC-014; MCL-Q87 (b), the ADR-0017 amendment):
    /// the same checks, errors and plan as [`Self::MoveHero`]'s, the plan's first step taken at
    /// once and the rest held as a walk in progress ([`AdventureOutcome::walk`]), which the game
    /// holds as a decision of the hero's owner: the host takes each next step
    /// ([`AdventureState::walk_step`]) and the owner may stop it ([`AdventureState::walk_on`]). A
    /// walk whose plan ends at its first step is the whole move, nothing held.
    Walk {
        /// The hero.
        hero: HeroId,
        /// The tiles it steps onto, in order, without the one it stands on.
        path: Vec<Pos>,
    },
    /// A flying hero's walk with its stop in one command (E12 T39, ADV-MOV-016, ADV-Q78; the
    /// design note's §56): [`Self::Walk`] along `path`, checked whole with its errors, the host's
    /// steps up to the step `stop`, then its owner's stop ([`AdventureState::walk_on`],
    /// [`AdventureState::walk_stopped`]; ADV-MOV-013), so that it leaves what those leave and
    /// tells no more: the hero stands where step `stop` left it, or on the next tile it may stand
    /// on, nothing visited, the tile's guard not met while `ADV-QUIRK-72` is on, the rest of the
    /// path unseen; a walk that ends before (an event, the compromise's cut, a visit from that
    /// tile) ends as it does. Refused for a hero that does not fly
    /// ([`AdventureCommandError::NotFlying`]) and for a `stop` not short of the path's end
    /// ([`AdventureCommandError::NoStop`]). Any player's, in no listing of legal commands: the
    /// original computer's walk goes on so from a tile beside a monster (CPU-WLK-003).
    FlyTo {
        /// The hero.
        hero: HeroId,
        /// The tiles of the whole walk, in order, without the one the hero stands on.
        path: Vec<Pos>,
        /// The step the walk is stopped after, an index of `path` short of its last. As the
        /// wire's: a wider one makes every command in a listing longer (`bench-check`).
        stop: u32,
    },
    /// Builds a boat at one of the player's or an ally's Shipyards without a visit (ADV-SHY-003,
    /// E08 T84b2; increment 9's design note §8; survey `E08-economy.md` §5.3: the original's
    /// click on an own Shipyard): an empty boat of the Shipyard's type on its boat tile, for the
    /// kind's price, which the game takes (it checks the treasury first). No hero, no movement
    /// points, no visit. The Shipyard is named as the observation names it, by type and anchor.
    BuildBoat {
        /// The Shipyard's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
    },
    /// Visits the entered object under one of the player's heroes again (ADV-TEL-008, E08 T105b2;
    /// decision 268; the original's space key, survey `E08-teleporters.md` §11): the object whose
    /// visitable tile the hero stands on, of any kind whose visit is built and that a step enters
    /// (a teleporter, a Cartographer, an observatory, a Keymaster's tent, a weekly object, a mine,
    /// a dwelling, a camp, an entered teacher or find, a town), visited as a step's last step onto
    /// it visits it, with its decisions, events and outcome. No movement points are spent or
    /// required (a revisit at 0 points), no step is taken (no step event, no reveal of its own) and
    /// no guard is tested (increment 11's design note §13).
    Revisit {
        /// The hero.
        hero: HeroId,
    },
    /// Digs for the Grail under one of the player's heroes (TWN-DIG-001, E09 T82; the town epic's
    /// design note §149; the original's dig, `adventure_dig` 0x40EE90): free to give but refused,
    /// changing nothing, unless the hero has all its day's points, room in its backpack, stands on
    /// land and on a diggable tile; then a Hole lies on its tile, the Grail goes to its backpack if
    /// it lies buried there, and its points are 0 ([`AdventureEventKind::Dug`]).
    Dig {
        /// The hero.
        hero: HeroId,
    },
}

/// Why an adventure command was rejected; the state is unchanged. `step` counts a path's steps
/// from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdventureCommandError {
    /// The hero is not on the map or not the player's (one error for both, so a command tells
    /// nothing about other players' heroes).
    NotYourHero(HeroId),
    /// The path has no step.
    EmptyPath,
    /// A step's tile is not one of the eight around the tile before it on its level
    /// (ADV-MOV-007).
    NotNeighbour {
        /// The step.
        step: usize,
    },
    /// A step's tile is on the map but the player has not explored it (ADV-MOV-008): checked
    /// before anything about the tile, so the error tells nothing about a hidden tile.
    Unexplored {
        /// The step.
        step: usize,
    },
    /// A step's tile may not be stood on (ADV-MOV-007, ADV-MAP-001).
    Blocked {
        /// The step.
        step: usize,
        /// Why.
        error: StandError,
    },
    /// A step's tile is one an object is visited from whose visit is not built: a blocker's (a
    /// class without a type, ADR-0016 point 4; every typed kind's visit is built since E08 T15b).
    Visit {
        /// The step.
        step: usize,
    },
    /// A step goes down onto the visitable tile of an object not visited from above, or up off
    /// such a tile (ADV-OBJ-004).
    FromAbove {
        /// The step.
        step: usize,
    },
    /// A step follows a visit: a visit ends the move (ADV-OBJ-003).
    PastVisit {
        /// The step after the visit.
        step: usize,
    },
    /// A flying or water-walking hero's path ends on a tile it only passes over (blocked, water,
    /// an object's tile flown over, a tile entered by a step up off the visitable tile of an
    /// object not visited from above), or a visit is made from such a tile (ADV-MOV-009,
    /// ADV-MOV-010; E08 T41): a move ends only where the hero may stop (D-25). A `FlyTo`'s stop
    /// is not short of its path's end (ADV-MOV-016).
    NoStop {
        /// The step.
        step: usize,
    },
    /// `FlyTo`'s hero does not fly today (ADV-MOV-016, E12 T39): neither a flying level nor the
    /// day's Fly, or it is in a boat.
    NotFlying,
    /// A step costs more than the points left before it (ADV-MOV-006): one before the path's
    /// last, or a last one the original's walk does not try.
    TooFewPoints {
        /// The step.
        step: usize,
        /// Its price.
        cost: u32,
        /// The points left before it.
        points: u32,
    },
    /// A step onto an empty boat's tile from a boat, or from water by a water walk (ADV-SEA-002,
    /// ADV-SEA-004; E08 T73): a boat is boarded only from a stop node.
    Boat {
        /// The step.
        step: usize,
    },
    /// A boat's step onto land that is no free coastal tile (ADV-SEA-003, D-42; E08 T73): an
    /// object's, an event's, a hole's or a hero's tile, or a tile off the coast.
    Landing {
        /// The step.
        step: usize,
    },
    /// A boat's diagonal step between two water tiles past a side tile that is not water
    /// (ADV-SEA-004; E08 T73).
    Coast {
        /// The step.
        step: usize,
    },
    /// `BuildBoat` names no Shipyard at that anchor with that type, or one with no tile the player
    /// has explored (ADV-SHY-003, E08 T84b2): one error for both, so a command reveals no hidden
    /// Shipyard.
    UnknownObject,
    /// `BuildBoat`'s Shipyard is neither the player's nor an ally's (ADV-SHY-003).
    NotOwner,
    /// `BuildBoat`'s Shipyard has no boat tile (ADV-SHY-001: none was free water when the game was
    /// built), so it never builds (ADV-SHY-003).
    NoBoatTile,
    /// `BuildBoat`'s boat tile holds a boat or a hero (ADV-SHY-003).
    BoatTileTaken,
    /// `Revisit`'s hero stands on no visitable tile of an entered object whose visit is built
    /// (ADV-TEL-008, E08 T105b2): a tile without an object, a neighbour-visited object's, a border
    /// gate the player passes. One error for every case, naming nothing but the player's own tile
    /// (increment 11's design note §13).
    NothingToRevisit,
    /// `Dig`'s hero has not all its day's points (TWN-DIG-001, E09 T82; the original's text 57):
    /// its points left differ from its day's maximum.
    NotFullDay,
    /// `Dig`'s hero carries a full backpack (TWN-DIG-001; the core's
    /// [`h3_content::HeroParams::backpack`], the original's 64; its text 248), whether or not the
    /// Grail lies under it.
    BackpackFull,
    /// `Dig`'s hero is in a boat (TWN-DIG-001; the original's text 61).
    Water,
    /// `Dig`'s hero stands on a tile that cannot be dug (TWN-DIG-001; the original's text 98): an
    /// object is visited from it or blocks it, an event lies on it, or a Hole, the map's or a dug
    /// one ([`AdventureState::diggable`]).
    NotDiggable,
}

impl fmt::Display for AdventureCommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotYourHero(hero) => write!(f, "hero {} is not the player's", hero.raw()),
            Self::EmptyPath => f.write_str("the path has no step"),
            Self::NotNeighbour { step } => {
                write!(f, "step {step} does not go to a neighbouring tile")
            }
            Self::Unexplored { step } => write!(f, "step {step} goes to an unexplored tile"),
            Self::Blocked { step, error } => write!(f, "step {step}: {error}"),
            Self::Visit { step } => {
                write!(f, "step {step} goes to a tile no visit is built for")
            }
            Self::FromAbove { step } => {
                write!(
                    f,
                    "step {step} crosses the top of an object's visitable tile"
                )
            }
            Self::PastVisit { step } => write!(f, "step {step} follows a visit"),
            Self::Boat { step } => write!(f, "step {step} goes onto an empty boat from water"),
            Self::Landing { step } => {
                write!(f, "step {step} goes ashore where no boat may land")
            }
            Self::UnknownObject => f.write_str("no Shipyard the player knows of is there"),
            Self::NotOwner => f.write_str("the Shipyard is neither the player's nor an ally's"),
            Self::NoBoatTile => f.write_str("the Shipyard has no boat tile"),
            Self::BoatTileTaken => f.write_str("a boat or a hero is on the Shipyard's boat tile"),
            Self::NothingToRevisit => f.write_str("the hero stands on no object to visit again"),
            Self::NotFullDay => f.write_str("the hero has moved today"),
            Self::BackpackFull => f.write_str("the hero's backpack is full"),
            Self::Water => f.write_str("the hero is at sea"),
            Self::NotDiggable => f.write_str("the hero's tile cannot be dug"),
            Self::Coast { step } => {
                write!(f, "step {step} sails diagonally past the coast")
            }
            Self::NoStop { step } => write!(f, "step {step} lands where the hero may not stop"),
            Self::NotFlying => f.write_str("the hero does not fly"),
            Self::TooFewPoints { step, cost, points } => {
                write!(f, "step {step} costs {cost} with {points} points left")
            }
        }
    }
}

impl core::error::Error for AdventureCommandError {}

#[cfg(test)]
impl AdventureOutcome {
    /// The outcome of `hero`'s object visit that gives and opens nothing (E10 T10b1b: its
    /// [`Moments::visit`]), for the tests' expected outcomes.
    pub(crate) fn visited(hero: HeroId) -> Self {
        Self::default().visited_by(hero)
    }

    /// This outcome as `hero`'s object visit reports it (E10 T10b1b: its [`Moments::visit`]).
    pub(crate) fn visited_by(self, hero: HeroId) -> Self {
        Self {
            moments: Moments {
                visit: Some(hero),
                event: None,
                ..self.moments
            },
            ..self
        }
    }

    /// This outcome as a monster's removal at object index `index` reports it (E10 T10b2: its
    /// [`Moments::monster`]).
    pub(crate) fn monster_gone(self, index: u32) -> Self {
        Self {
            moments: Moments {
                monster: Some(index),
                ..self.moments
            },
            ..self
        }
    }

    /// `hero`'s object visit that flagged a mine or a Lighthouse (E10 T10b1b).
    pub(crate) fn mine_flagged(hero: Option<HeroId>) -> Self {
        Self {
            flagged_mine: true,
            moments: Moments {
                visit: hero,
                ..Moments::default()
            },
            ..Self::default()
        }
    }
}

/// The original's test moments an outcome reaches (E10 T10b1b, increment 2's design note §26 "As
/// read"; ADR-0017 point 10's crossing): each names the hero whose visit or event it is. The
/// original tests the scenario's creatures and resources goals after `visit_object` returns
/// (`visit_and_update` 0x4AAAA0, `hero_visit_here` 0x4ACCA0: after the visit's dialogs and any
/// battle it began) and after a map event's rewards (`event_fire` 0x4A0ED0); the game tests them
/// once the player has no open decision the outcome opened (`h3_game`'s rests, GAM-DEC-007).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Moments {
    /// The hero whose object visit the outcome is: an object visited at a move's end, again from
    /// its tile (`Revisit`) or after its tile's guard (a monster attacked, a town entered or
    /// besieged among them), a hero met or attacked, a boat boarded, a coast landed on (the
    /// original's walk visits whatever object its last step returned, 0x4080E9). Not a guard's
    /// attack (the step's, 0x481900), nor an event.
    pub visit: Option<HeroId>,
    /// The hero a map event's reward record was given to (its guards beaten first, or none).
    pub event: Option<HeroId>,
    /// The wandering monster a hero of the outcome's player removed from the map, by its object
    /// index (E10 T10b2; increment 2's design note §29, goal 7's object): its battle won, after
    /// its treasure (`monster_fight` 0x4A6CD1), its flight let go (`monster_flee_offer`
    /// 0x4A6FE4: not after a fight), its join, free or for gold, with or without room
    /// (`monster_visit_decision` 0x4A7916, 0x4A7963). Not a draw's nor a lost battle's.
    pub monster: Option<u32>,
}

/// What an accepted command gives its player beyond the map (ADR-0017 point 10): the resources it
/// gains, which the game adds to the player's treasury (the context never sees a treasury), and
/// the offer it opens, which the game opens as a pending decision if the player can pay its price
/// (E08 T14b; a border guard's has none, T15a).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdventureOutcome {
    /// A walk in progress (F5, GAM-DEC-014; [`AdventureCommand::Walk`]): its first step taken,
    /// the rest planned, which the game holds as a decision of the hero's owner. With it the
    /// outcome holds nothing else.
    pub walk: Option<Arc<crate::WalkPlan>>,
    /// Each resource gained with its amount, in the order the rule gives them (a campfire's
    /// resource, then its gold).
    pub gains: Vec<(ResourceId, u32)>,
    /// Each resource lost with its amount, in the order the rule takes them (a reward record's
    /// negative resources, ADV-RWD-001, E08 T62b1): the game takes them from the player's
    /// treasury, never below 0.
    pub losses: Vec<(ResourceId, u32)>,
    /// The offer the command's visit makes its player, if any: a Cartographer's whose type the
    /// player has not bought (ADV-VIS-001), a border guard's whose key the player holds
    /// (ADV-VIS-004).
    pub offer: Option<Offer>,
    /// The battle the command's visit starts, if any: another player's hero's (GAM-BAT-004, E08
    /// T19a), which the game opens at once (ADR-0017 point 11).
    pub battle: Option<BattleStart>,
    /// The hero whose tile's entered object is visited after the visit of the monster guarding
    /// the tile (ADV-MON-006, GAM-DEC-007; E08 T103d, decision 279): the step entered a guarded
    /// tile with an object visited from it, and the outcome is the guard's visit (its offer or
    /// its battle). The original's step tests the guard (`hero_move_step`, 0x48169D) and the walk
    /// visits the tile's object after it (`hero_move_loop`, 0x4080E9), once the guard's answer,
    /// battle and levels are over, for a hero still on the tile (batch E11's E11-19, E11c's
    /// E11-21 and E11-22: a mine flagged and a Learning Stone's experience after the won battle).
    /// The game holds it as a rest of the visit and asks [`crate::AdventureState::visit_held`]
    /// once the player has no open decision (until then the hero cannot move). From E08 T20b1 to
    /// T103d the object was visited first and the guard after it (`guard_after`).
    pub visit_after: Option<HeroId>,
    /// The meeting the command's step toward an own hero makes (GAM-MET-001, E08 T50): the game
    /// opens it as the owner's decision (T51b).
    pub meeting: Option<Meeting>,
    /// The group that found no room in its hero's army, which the game opens the army dialog with
    /// (GAM-DEC-004, E08 T51b): an accepted join's (ADV-MON-008, E08 T50), its treasure given and
    /// the monster gone as for any join; since E08 T62b1 a reward record's stacks that found none
    /// (ADV-RWD-001).
    pub no_room: Option<NoRoom>,
    /// The Leave Guards dialog an own mine's visit opens (ADV-MIN-002, GAM-DEC-004 amended; E08
    /// T84a): the game opens the army dialog between the hero's army and the mine's guards, whose
    /// group its owner's `Close` keeps on the mine ([`crate::AdventureState::set_guards`]).
    pub garrison: Option<Garrison>,
    /// The exchange a map garrison's visit opens (ADV-GAR-003, GAM-DEC-009; E08 T114a2,
    /// increment 12's design note §13): at a garrison of the visitor's team, at an empty one the
    /// visit flags, and after a won battle's flag once the winner's levels are given
    /// ([`crate::AdventureState::give_won`]). The game opens it as the player's decision; while
    /// it stands the player's army commands name the hero's army and the garrison's
    /// ([`crate::ArmyRef::MapGarrison`]) by the one owner rule.
    pub exchange: Option<Exchange>,
    /// Whether the visit flagged [`Self::exchange`]'s garrison for the visitor's owner first
    /// (ADV-GAR-002, ADV-OWN-001; E08 T114b): an empty one of another team or neutral, or one
    /// whose army the hero beat ([`crate::AdventureState::give_won`]). Its owner changed, so every
    /// viewer's view of it did (ADV-GAR-006), which the game tells; false for a garrison of the
    /// visitor's team and with no exchange.
    pub garrison_flagged: bool,
    /// What the visit gives its hero (ADR-0017 point 10, increment 7; E08 T62a): the artifacts,
    /// spells, skills, primary skills, spell points, bonuses and experience of a pickup, a
    /// teacher or a find, checked against the details the visit read; the game applies them.
    pub hero: Option<HeroGains>,
    /// The choice the visit opens for the player (E08 T62a): a treasure chest's gold or
    /// experience (ADV-PIK-005), the Arena's or a School's primary skill (ADV-TCH-001,
    /// ADV-TCH-002). The game opens it as the player's decision when its treasury can pay the
    /// price, and gives the answer to [`crate::AdventureState::choose`].
    pub choice: Option<Choice>,
    /// The University the visit opens (ADV-TCH-007, E08 T62a): the game opens it as the player's
    /// decision, its purchases made through `h3_heroes::university_slot` (GAM-DEC-006).
    pub university: Option<UniversityVisit>,
    /// The hire dialog an accepted hire question opens (ADV-HIR-002, E08 T95b): at the visitor's
    /// own dwelling with a creature above the part's `free_level`, after its free creatures, and
    /// at a Refugee Camp. The game opens it as the player's decision (GAM-DEC-008), checks each
    /// purchase with [`crate::AdventureState::check_hire`], pays its price and makes it with
    /// [`crate::AdventureState::hire`].
    pub hire: Option<HireDialog>,
    /// The steps of the move's path not taken (ADV-MOV-011, E08 T62b2): an event fired on the
    /// tile of an earlier step and ended the move there, or (ADV-MOV-006) the points left did not
    /// pay the last; 0 for every other outcome.
    pub dropped: usize,
    /// The hero and the tile of a won battle against an object's guards whose reward comes after
    /// the winner's levels (GAM-DEC-007, E08 T63b; survey `E08-rewards.md` §8.1, the original's
    /// visit after 0x4DA720): a guarded artifact's, scroll's or pile's pickup, a Pandora's Box's
    /// or an event's record, a Pyramid's loot and spell; a mine's flag (E08 T84a), a dwelling's
    /// visit (E08 T95a2); since E09 T8b1 a town's capture after a siege won against its garrison
    /// (TWN-CAP-003). The game holds it as a rest of the visit and gives it with
    /// [`crate::AdventureState::give_won`] once the player has no open decision.
    pub reward_after: Option<(HeroId, Pos)>,
    /// The hero and the tile of an event that fires after the visit of the monster guarding its
    /// tile (ADV-OBJ-007, `ADV-QUIRK-29`; E08 T63b): the step onto it ended the move, the guard's
    /// visit is the outcome's. The game holds it as a rest of the visit (GAM-DEC-007) and fires
    /// it with [`crate::AdventureState::fire_held_event`] once the player has no open decision.
    pub event_after: Option<(HeroId, Pos)>,
    /// The hero and the exit of a jump held for the battle at the exit (GAM-DEC-007 amended,
    /// ADV-TEL-007; E08 T105b1, increment 11's design note §12 and §13): set beside
    /// [`Self::battle`] when a teleporter's exit holds an enemy hero, whom the mover fights from
    /// the entrance. The game holds it as a rest of the visit, so it waits for the battle and the
    /// winner's levels (the original gives the levels, 0x4DA720, then `hero_relocate`), and gives
    /// it with [`crate::AdventureState::arrive`] once the player has no open decision: nothing
    /// for a mover the battle took off the map.
    pub jump_after: Option<(HeroId, Pos)>,
    /// The town the outcome captures for its player, which the game applies at once (TWN-CAP-001;
    /// E09 T8a2, the town epic's design note §9 and §11): `h3_towns::reveal`, then
    /// [`crate::AdventureState::capture_town`], then the Capitol's limit (TWN-CAP-002): the
    /// undefended town a step entered (TWN-VIS-001); since E09 T8b1 a town whose siege the
    /// player's hero won, given after the winner's levels
    /// ([`crate::AdventureState::give_won`], TWN-CAP-003). The outcome changes no owner itself.
    pub capture: Option<TownId>,
    /// The visited tile and the radius of a Cover of Darkness's visit (ADV-INF-003; E12 T25, E12's
    /// increment 3 design note §39): the game hides the tiles within the radius from every team
    /// but the visitor's owner's, then every player's heroes and owned objects re-reveal around
    /// themselves, a town by its sight ([`crate::AdventureState::hide_visited`], the Necropolis
    /// day's body), as for a capture: the re-reveal reads every town's sight, which the town
    /// context gives. Every visit, by either player kind, a held one too (after the guard's battle).
    pub cover: Option<(Pos, u8)>,
    /// The town whose visit the outcome ends (TWN-GLD-005; E09 T48b, the town epic's design note
    /// §89's first row; survey `E09-guild.md` §12, the original's `town_visit` 0x4AB3C3): a town
    /// a step or a `Revisit` entered (`Visit::Enter`), of the hero's team or captured
    /// undefended, whose heroes the game teaches its guild's spells after the capture
    /// (`h3_game`'s `town::guild::learn`). None for a siege (its end teaches, in the game) and
    /// for a siege's capture after the winner's levels (the winner stays outside).
    pub town_entered: Option<TownId>,
    /// The creatures a Sirens' visit took from the hero's army (ADV-BON-008; E08 T115b, increment
    /// 12's design note §9), each with how many: the game sums their hit points (the battle part's,
    /// which the adventure does not read: ADR-0005's layers) into the hero's experience through
    /// `h3_heroes::gained_experience` (HER-EXP-001's form with Learning) and gives it with its
    /// levels; none for a visit that took nothing.
    pub drowned: Option<Drowned>,
    /// Whether the visit flagged a creature dwelling for its player (ADV-OWN-001; E09 T26b, the
    /// town epic's design note §45, decision 71): the game then draws the Portal of Summoning of
    /// each of the player's towns that has none (TWN-GRO-007), from the player's stream after the
    /// visit's draws.
    pub flagged_dwelling: bool,
    /// Whether the outcome flagged a mine, an abandoned mine or a Lighthouse for its player
    /// (ADV-OWN-001; E10 T10b1b, increment 2's design note §26: the original's `set_mine_owner`
    /// 0x4C66E0 tests the mines goal at every owner it writes, GAM-VIC-013): a visit's flag, a
    /// mine's after its guards were beaten ([`crate::AdventureState::give_won`]). The game tests
    /// the scenario's mines goal for the player there.
    pub flagged_mine: bool,
    /// The original's test moments the outcome reaches (E10 T10b1b, increment 2's design note
    /// §26; ADR-0017 point 10's crossing, no adventure state): the game tests the scenario's goals
    /// there, once whatever the outcome opens is over.
    pub moments: Moments,
    /// The tavern decision the visit of the map's Tavern opens for the visitor's owner
    /// (ADV-VIS-007, GAM-DEC-010; E09 T39a, the town epic's design note §66): the game opens it
    /// as the player's decision, whose hire places the hero on the Tavern's visitable tile
    /// ([`crate::AdventureState::check_map_tavern_hire`], [`crate::AdventureState::place_hired`]).
    pub tavern: Option<crate::TavernVisit>,
    /// Whether the visit was a Den of Thieves' (ADV-VIS-008; E09 T39b2, the town epic's design
    /// note §74): the game shows the visitor's owner the Thieves' Guild at everything (its
    /// `ThievesGuildSeen`, TWN-TAV-007 to -009), every visit alike.
    pub thieves_guild: bool,
    /// The window a service's visit opens for the visitor's owner (E08 T133a2; increment 14's
    /// design note §10): a market's at every visit of any player's hero (ADV-MKT-001). The game
    /// opens it as the player's decision (GAM-DEC-011, E08 T133b), whose answers
    /// [`crate::AdventureState::trade_lot`], [`crate::MarketWindow::check_screen`],
    /// [`crate::AdventureState::check_sale`] and [`crate::AdventureState::check_buy`] check; since
    /// E08 T134a an Altar of Sacrifice's, for a hero whose class's faction has its screens
    /// (ADV-ALT-001; GAM-DEC-012), whose sacrifices
    /// [`crate::AdventureState::check_artifact_sacrifice`] and
    /// [`crate::AdventureState::check_creature_sacrifice`] check; since E08 T134b1 a Hill Fort's,
    /// after the team's kind mark (ADV-HFT-001; GAM-DEC-013), whose upgrades
    /// [`crate::AdventureState::check_upgrade`] and [`crate::AdventureState::check_upgrade_all`]
    /// check.
    pub service: Option<ServiceVisit>,
    /// The Prison the visit reached and its prisoner (ADV-PRI-002; E08 T141a, increment 15's
    /// design note §9, ADR-0017 point 10): the game decides, no decision opened (`h3_game`'s
    /// prisoner freed: the town part's most heroes, the store), then frees it with
    /// [`crate::AdventureState::free_prisoner`] or removes an emptied Prison with
    /// [`crate::AdventureState::empty_prison`]. The visitor stays on its tile, untouched.
    pub prison: Option<PrisonVisit>,
}

/// A Prison's visit ([`AdventureOutcome::prison`]; ADV-PRI-002, E08 T141a): the visiting hero, the
/// Prison and its prisoner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrisonVisit {
    /// The visiting hero, on a tile beside the Prison's visitable tile.
    pub hero: HeroId,
    /// The Prison's index.
    pub index: usize,
    /// The Prison's visitable tile, where its prisoner is freed onto.
    pub entrance: Pos,
    /// Its prisoner ([`crate::Resolved::Prisoner`]).
    pub prisoner: HeroId,
}

/// What a Sirens' visit took from its hero's army ([`AdventureOutcome::drowned`]; E08 T115b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drowned {
    /// The hero.
    pub hero: HeroId,
    /// Each stack's creature and how many it lost, in slot order.
    pub lost: Vec<(CreatureTypeId, u32)>,
}

/// What a visit gives its hero (ADR-0017 point 10, increment 7; E08 T62a): each change passes
/// `h3_heroes::check_change` once the earlier ones are applied, against the details the visit
/// read; then the experience, which the game gives last as `HeroChange::GainExperience` under the
/// scenario's level limit, with the levels it brings (GAM-DEC-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroGains {
    /// The hero.
    pub hero: HeroId,
    /// The changes, in order.
    pub changes: Vec<HeroChange>,
    /// The experience, 0 for none.
    pub experience: u32,
}

impl HeroGains {
    /// These changes to `hero`, without experience.
    pub(crate) fn changes(hero: HeroId, changes: Vec<HeroChange>) -> Self {
        Self {
            hero,
            changes,
            experience: 0,
        }
    }

    /// This experience to `hero`, without changes.
    pub(crate) const fn experience(hero: HeroId, experience: u32) -> Self {
        Self {
            hero,
            changes: Vec::new(),
            experience,
        }
    }
}

/// A choice a visit opens for its hero's owner (ADR-0017 point 6, increment 7; E08 T62a), named
/// by the object's type and anchor as an offer names it ([`Offer`]); the answer is a [`Pick`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// The hero whose visit opened it.
    pub hero: HeroId,
    /// The object's type.
    pub object_type: ObjectTypeId,
    /// The object's anchor.
    pub anchor: Pos,
    /// What is chosen between.
    pub kind: ChoiceKind,
}

impl Choice {
    /// The price the first or second pick costs, by resource: a School's, none for the others.
    pub fn price(&self) -> &[(ResourceId, u32)] {
        match &self.kind {
            ChoiceKind::Chest { .. } => &[],
            ChoiceKind::Primary { price, .. } => price,
        }
    }

    /// Whether `pick` answers the choice: the first and the second always, leaving only a
    /// choice that may be left (a School's; the chest's and the Arena's may not).
    pub const fn allows(&self, pick: Pick) -> bool {
        match (&self.kind, pick) {
            (_, Pick::First | Pick::Second) => true,
            (ChoiceKind::Primary { leave, .. }, Pick::Leave) => *leave,
            (ChoiceKind::Chest { .. }, Pick::Leave) => false,
        }
    }

    /// The pick the system actor gives (ADR-0017 point 6's defaults): leaving where the choice
    /// may be left (a School), else the first (the chest's gold, the original's plain OK; the
    /// Arena's first skill, its Cancel).
    pub const fn default_pick(&self) -> Pick {
        if self.allows(Pick::Leave) {
            Pick::Leave
        } else {
            Pick::First
        }
    }
}

/// What a [`Choice`] chooses between.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChoiceKind {
    /// A treasure chest's (ADV-PIK-005): first its gold to the player, second the experience to
    /// the hero (the gold less the type's offset, times the hero's Learning). The chest left the
    /// map with the visit.
    Chest {
        /// The gold: its resource and amount.
        gold: (ResourceId, u32),
        /// The experience.
        experience: u32,
    },
    /// A once-per-hero gift's (ADV-TCH-001: the Arena; ADV-TCH-002: the Schools): `amount` added
    /// to the first or the second skill for the price, which marks the hero; with `leave`, the
    /// player may take neither, without paying or a mark.
    Primary {
        /// The two skills, in the dialog's order.
        skills: [PrimarySkill; 2],
        /// The gain.
        amount: u8,
        /// The price, by resource (empty: free).
        price: Vec<(ResourceId, u32)>,
        /// Whether the player may leave the choice.
        leave: bool,
    },
}

/// An answer to a [`Choice`] (E08 T62a): its first or second option, or leaving without either.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// The first option.
    First,
    /// The second option.
    Second,
    /// Neither (only a choice that [`Choice::allows`] it).
    Leave,
}

/// A University a visit opens (ADV-TCH-007, E08 T62a): its skills in the draw's order, each sold
/// at the price for the hero to learn at Basic while its slot is open
/// (`h3_heroes::university_slot`); since E09 T59b1 also a town's Magic University (TWN-UNI-001,
/// GAM-DEC-006 amended), opened by the game with its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniversityVisit {
    /// The hero whose visit opened it: the student.
    pub hero: HeroId,
    /// Where it opened (E09 T59b1).
    pub place: UniversityPlace,
    /// The skills.
    pub skills: Vec<SkillId>,
    /// The price of each, by resource.
    pub price: Vec<(ResourceId, u32)>,
}

/// Where a University opened (GAM-DEC-006 amended; E09 T59b1, the town epic's design note §112,
/// decision 210): a University on the map, or a town's Magic University (by `TownId`: this crate
/// imports no town type), whose dialog is the map's (survey `E09-trades.md` §6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniversityPlace {
    /// A University on the map.
    Object {
        /// The object's type.
        object_type: ObjectTypeId,
        /// The object's anchor.
        anchor: Pos,
    },
    /// A town (E09 T59b1).
    Town(TownId),
}

/// The window a service's visit opens (E08 T133a2; increment 14's design note §10;
/// [`AdventureOutcome::service`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceVisit {
    /// A market's window (ADV-MKT-001): a Trading Post's, the Freelancer's Guild's or a Black
    /// Market's.
    Market(MarketVisit),
    /// An Altar of Sacrifice's window (ADV-ALT-001; E08 T134a), for a hero whose class's faction
    /// sacrifices artifacts, creatures or both.
    Altar(AltarVisit),
    /// A Hill Fort's window (ADV-HFT-001; E08 T134b1), after the team's kind mark.
    HillFort(HillFortVisit),
}

/// A Hill Fort's window a visit opened (ADV-HFT-001; E08 T134b1, increment 14's design note §10):
/// the visiting hero and the object. Its rows (each stack's upgrade and price) are read from the
/// hero's army and the ruleset at each answer and view, never copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HillFortVisit {
    /// The visiting hero.
    pub hero: HeroId,
    /// The object's index.
    pub index: usize,
    /// The object's type.
    pub object_type: ObjectTypeId,
    /// The object's anchor.
    pub anchor: Pos,
}

/// Why a Hill Fort's upgrade was refused by the adventure (ADV-HFT-002; E08 T134b1, increment 14's
/// design note §11, §15; [`crate::AdventureState::check_upgrade`],
/// [`crate::AdventureState::check_upgrade_all`]); the treasury's refusal is the game's. A refused
/// answer changes nothing (ADR-0004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HillFortError {
    /// The visit's hero is not on the map, or its object is not a Hill Fort (defensive, as a
    /// market's and an Altar's).
    Visit,
    /// The slot holds no stack of the hero's army, or its creature has no upgrade (the original's
    /// row of state 0).
    NoUpgrade(u8),
    /// No stack of the army upgrades (the original's whole of state 0, for `All`).
    Nothing,
}

impl fmt::Display for HillFortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Visit => {
                f.write_str("the hill fort's hero is not on the map or its object no hill fort")
            }
            Self::NoUpgrade(slot) => write!(f, "slot {slot} holds no stack that upgrades"),
            Self::Nothing => f.write_str("no stack of the army upgrades"),
        }
    }
}

impl core::error::Error for HillFortError {}

/// An Altar of Sacrifice's window a visit opened (ADV-ALT-001; E08 T134a, increment 14's design
/// note §10): the visiting hero and the object. The screens its hero's class's faction allows,
/// the hero's artifacts and army are read at each answer and view, never copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AltarVisit {
    /// The visiting hero.
    pub hero: HeroId,
    /// The object's index.
    pub index: usize,
    /// The object's type.
    pub object_type: ObjectTypeId,
    /// The object's anchor.
    pub anchor: Pos,
}

/// The most worn positions an Altar's sacrifice names ([`AltarPlaces`]'s worn bits): the core's
/// most positions of all slots together ([`h3_content::MAX_SLOT_POSITIONS`]), so every position
/// of every ruleset has its bit.
pub const ALTAR_WORN_PLACES: usize = 32;

/// The most backpack places an Altar's sacrifice names ([`AltarPlaces`]'s backpack bits; E08
/// decision 386): the original's backpack of 64 (the base pack's `[hero_params] backpack`), so a
/// part with an Altar refuses a core whose backpack holds more.
pub const ALTAR_BACKPACK_PLACES: usize = 64;

/// The most army slots an Altar's creature sacrifice names (E08 decision 386: the answer's
/// amounts by slot, a fixed array so the answer stays `Copy`): the original's seven, so a part
/// with an Altar refuses more `army_slots`.
pub const ALTAR_SLOTS: usize = 7;

// Every position of every ruleset has its bit.
const _: () = assert!(ALTAR_WORN_PLACES == h3_content::MAX_SLOT_POSITIONS);

/// The places of a hero's artifacts an Altar's sacrifice names (ADV-ALT-002; E08 T134a, decision
/// 386: the user's choice over the design note's list, so `h3_game::Answer` stays `Copy`): a set
/// of worn positions (bit `p` of `worn`, below [`ALTAR_WORN_PLACES`]) and backpack indices (bit
/// `i` of `backpack`, below [`ALTAR_BACKPACK_PLACES`]). The places are distinct by construction;
/// [`Self::places`] gives them in the change's order (the worn ones by position, then the
/// backpack's from the last index down, so no place moves before it is removed). Nothing in it is
/// trusted: [`crate::AdventureState::check_artifact_sacrifice`] checks each place against the
/// hero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct AltarPlaces {
    /// Bit `p`: the worn position `p`.
    worn: u32,
    /// Bit `i`: the backpack's index `i`.
    backpack: u64,
}

impl AltarPlaces {
    /// No place.
    pub const NONE: Self = Self {
        worn: 0,
        backpack: 0,
    };

    /// The places of these bits (the wire's form).
    pub const fn from_bits(worn: u32, backpack: u64) -> Self {
        Self { worn, backpack }
    }

    /// The worn positions' bits.
    pub const fn worn_bits(self) -> u32 {
        self.worn
    }

    /// The backpack indices' bits.
    pub const fn backpack_bits(self) -> u64 {
        self.backpack
    }

    /// These places and `place`, if it has a bit (a position below [`ALTAR_WORN_PLACES`], an
    /// index below [`ALTAR_BACKPACK_PLACES`]).
    pub fn with(self, place: ArtifactPlace) -> Option<Self> {
        match place {
            ArtifactPlace::Worn(at) => {
                let bit = u32::try_from(at.0)
                    .ok()
                    .and_then(|p| 1_u32.checked_shl(p))?;
                Some(Self {
                    worn: self.worn | bit,
                    ..self
                })
            }
            ArtifactPlace::Backpack(i) => {
                let bit = u32::try_from(i).ok().and_then(|i| 1_u64.checked_shl(i))?;
                Some(Self {
                    backpack: self.backpack | bit,
                    ..self
                })
            }
        }
    }

    /// Whether `place` is one of these.
    pub fn contains(self, place: ArtifactPlace) -> bool {
        self.with(place) == Some(self)
    }

    /// How many places.
    pub const fn len(self) -> u32 {
        self.worn.count_ones() + self.backpack.count_ones()
    }

    /// Whether there is none.
    pub const fn is_empty(self) -> bool {
        self.worn == 0 && self.backpack == 0
    }

    /// The places in the change's order: the worn positions by position, then the backpack's
    /// indices from the last down.
    pub fn places(self) -> impl Iterator<Item = ArtifactPlace> {
        let worn = (0..ALTAR_WORN_PLACES)
            .filter(move |&p| self.worn >> p & 1 == 1)
            .map(|p| ArtifactPlace::Worn(Position(p)));
        let backpack = (0..ALTAR_BACKPACK_PLACES)
            .rev()
            .filter(move |&i| self.backpack >> i & 1 == 1)
            .map(ArtifactPlace::Backpack);
        worn.chain(backpack)
    }
}

/// Why an Altar of Sacrifice's answer is refused (ADV-ALT-002, -003; E08 T134a, increment 14's
/// design note §11, §14): the adventure's checks of a sacrifice
/// ([`crate::AdventureState::check_artifact_sacrifice`],
/// [`crate::AdventureState::check_creature_sacrifice`]). A refused answer changes nothing
/// (ADR-0004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AltarError {
    /// The visit's hero is not on the map, or its object is not an Altar (defensive, as a
    /// market's). *Agent's call* (T134a), beside the design's list, as [`MarketError::Visit`].
    Visit,
    /// The hero's class's faction does not sacrifice what the answer names (ADV-ALT-001).
    Screen,
    /// More places than the Altar takes, or a place without an artifact of the hero's.
    Places,
    /// An artifact the Altar never takes (the Spell Book, the Catapult).
    Kept(ArtifactTypeId),
    /// The slot's amount is above its stack's count (or names an empty slot).
    Amount(u8),
    /// The sacrifice would take the army's last creature (the army keeps one: survey
    /// `E08-trades.md` §12.3).
    LastCreature,
    /// The sacrifice gives no experience (the original's disabled Sacrifice): nothing named, or
    /// only what gives 0.
    Nothing,
}

impl fmt::Display for AltarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Visit => f.write_str("the altar's hero is not on the map or its object no altar"),
            Self::Screen => f.write_str("the hero's faction does not sacrifice that"),
            Self::Places => f.write_str("the places are not the hero's artifacts the altar takes"),
            Self::Kept(artifact) => {
                write!(f, "artifact {} is never sacrificed", artifact.index())
            }
            Self::Amount(slot) => write!(f, "slot {slot}'s amount is above its stack"),
            Self::LastCreature => f.write_str("the hero keeps its army's last creature"),
            Self::Nothing => f.write_str("the sacrifice gives no experience"),
        }
    }
}

impl core::error::Error for AltarError {}

/// A market's window a visit opened (ADV-MKT-001; E08 T133a2, increment 14's design note §10): the
/// window's hero and its place. Its screens and count are its place's (a map object's kind's; since
/// E09 T58a1 a town's, which the game resolves) and the stock and sold entries the state's (a Black
/// Market's own, the Artifact Merchants' for a town), read at each answer
/// ([`crate::MarketWindow`]), never copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarketVisit {
    /// The window's hero: a map market's visitor; at a town the game's (the visitor, with
    /// `TWN-QUIRK-15`'s flag off the garrison hero too), none possible (E09 T58a1, GAM-DEC-011
    /// amended: a Marketplace opens without a hero).
    pub hero: Option<HeroId>,
    /// Where the window opened.
    pub place: MarketPlace,
}

/// Where a market's window opened (GAM-DEC-011 amended; E09 T58a1, the town epic's design note
/// §104, decision 209): a market on the map, or a town's Marketplace, Artifact Merchants or
/// Freelancer's Guild (one window for the three, by `TownId`: this crate imports no town type).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarketPlace {
    /// A market on the map (a Trading Post, a Freelancer's Guild, a Black Market).
    Object {
        /// The object's index.
        index: usize,
        /// The object's type.
        object_type: ObjectTypeId,
        /// The object's anchor.
        anchor: Pos,
    },
    /// A town (E09 T58a1).
    Town(TownId),
}

/// Why a market's answer is refused (E08 T133a2; increment 14's design note §11, §13): the
/// adventure's checks of a sale ([`crate::AdventureState::check_sale`]), a purchase
/// ([`crate::AdventureState::check_buy`]), since E08 T133b a trade's lot
/// ([`crate::AdventureState::trade_lot`]) and a transfer's screen
/// ([`crate::MarketWindow::check_screen`]), and since E09 T58b an artifact's sale
/// ([`crate::AdventureState::check_artifact_sale`], TWN-MKT-005); a trade's and a transfer's amounts and a transfer's
/// recipient are the game's, which wraps these in its command error. A refused answer changes
/// nothing (ADR-0004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarketError {
    /// The visit's hero is not on the map, or its object is not a market (defensive: the game
    /// holds the visit its outcome gave, and its hero cannot move while the window is open).
    /// *Agent's call* (T133a2), beside the design's list, as the hire's `NoSource`. Since E09
    /// T58a1 also a town's place asked of the map's markets (the game resolves a town's window)
    /// and a sale or a purchase in a window without a hero (defensive: a town's window shows
    /// neither screen without one).
    Visit,
    /// The market's window has no screen for the answer.
    Screen,
    /// A trade of a resource for itself.
    SameResource,
    /// The lots (a transfer's amount) are 0 or above the most.
    Amount(u32),
    /// A transfer's recipient is the actor or not a player still in the game (the game's); a
    /// request's is no human ally of the computer that asks (ADV-MKT-009).
    Recipient,
    /// The slot holds no stack of the hero's army.
    Slot(u8),
    /// The sale would take the army's last creature (the hero keeps one: survey
    /// `E08-trades.md` §6).
    LastCreature,
    /// The entry is not one of the Black Market's stock, or it was bought.
    Entry(u8),
    /// No lot or price in the resource: a creature or an artifact of no cost in it, a price that
    /// rounds to 0, a resource the market does not value; a request for no resource of the game.
    NoPrice,
    /// The hero cannot receive the artifact (A-46 fixed, `ADV-QUIRK-48`: refused before paying).
    NoRoom,
    /// The window's hero holds no artifact at the place (an artifact's sale, E09 T58b).
    Place(ArtifactPlace),
    /// The artifact at the place is worn where the backpack does not take its slot's artifacts
    /// (HER-ART-002: the war machines, the Catapult, the Spell Book; the original's GENRLTXT 22),
    /// so it is not sold (E09 T58b).
    NotTradable,
}

impl fmt::Display for MarketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Visit => {
                f.write_str("the market's hero is not on the map or its object no market")
            }
            Self::Screen => f.write_str("the market's window has no such screen"),
            Self::SameResource => f.write_str("a resource is not traded for itself"),
            Self::Amount(amount) => write!(f, "{amount} is not an amount the market takes"),
            Self::Recipient => f.write_str("the recipient is not another player in the game"),
            Self::Slot(slot) => write!(f, "slot {slot} holds no stack of the hero's army"),
            Self::LastCreature => f.write_str("the hero keeps its army's last creature"),
            Self::Entry(entry) => write!(f, "entry {entry} is not for sale"),
            Self::NoPrice => f.write_str("the market has no price in that resource"),
            Self::NoRoom => f.write_str("the hero has no room for the artifact"),
            Self::Place(ArtifactPlace::Worn(at)) => {
                write!(f, "the hero wears no artifact at position {at}")
            }
            Self::Place(ArtifactPlace::Backpack(i)) => {
                write!(f, "the hero carries no artifact in the backpack at {i}")
            }
            Self::NotTradable => f.write_str("this artifact is not traded"),
        }
    }
}

impl core::error::Error for MarketError {}

/// The hire dialog an accepted hire question opens (ADV-HIR-002; E08 T95b, increment 10's design
/// note §8, §13; survey `E08-dwellings.md` §5, the original's `H3RecruitMgr`): the army the
/// creatures join and the source they are bought from, by name only. Its creatures and counts are
/// the state's, read at each view and purchase ([`crate::AdventureState::hire_stock`]); a
/// purchase is [`crate::AdventureState::hire`]. Both halves are enums so E09's town recruitment
/// names a town's dwelling and a garrison through the same dialog (design note §13, "E09's
/// reuse"). *Agent's call:* no read-only flag: an ally's dwelling's dialog (the original
/// disabling every button but `Close`) is read-only by its source's owner, read at each ask
/// ([`crate::AdventureState::hire_read_only`]; E10 T3b1, ADV-DWL-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HireDialog {
    /// The army the bought creatures join.
    pub target: HireTarget,
    /// Where they are bought.
    pub source: HireSource,
}

/// The army a hire dialog's creatures join ([`HireDialog`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HireTarget {
    /// The army of the hero on the source's entrance.
    Hero(HeroId),
    /// The town's upper bar (E09 T27, the town epic's design note §49): its garrison, until a
    /// garrison hero stands there (E09 T28a), never its visitor's army (survey `E09-growth.md`
    /// §8).
    Garrison(TownId),
}

/// Where a hire dialog's creatures are bought ([`HireDialog`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HireSource {
    /// An object on the map: a dwelling (its kind's creatures and their counts), a Refugee Camp
    /// (its week's creature and count) or since E08 T134b2 a War Machine Factory (its machines,
    /// one of each the dialog's hero lacks, ADV-WMF-001), named by index, type and anchor.
    Object {
        /// The object's index.
        index: usize,
        /// The object's type.
        object_type: ObjectTypeId,
        /// The object's anchor.
        anchor: Pos,
    },
    /// A town's dwelling or horde (E09 T27, the town epic's design note §49): the creatures of one
    /// of its creature indexes, their counts the town's (`h3_towns::recruit_stock`); a plain index,
    /// as this crate imports no town type.
    Town {
        /// The town.
        town: TownId,
        /// The creature index by the town part's lines and steps, `line − 1 + lines × step`
        /// (`h3_towns::TownRuleset::index_of`; SoD's `level - 1`, `+ 7` for the upgrade; E09
        /// T91e, design §169).
        index: u8,
    },
    /// A town's Portal of Summoning (E09 T27, TWN-REC-002): its creature and count, the town's.
    Portal {
        /// The town.
        town: TownId,
    },
}

/// Why a purchase in a hire dialog was refused ([`crate::AdventureState::check_hire`], in this
/// order; ADV-HIR-002, ADV-ARM-007); nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HireError {
    /// The dialog's hero is not on the map, or its source is not the dwelling, Refugee Camp or
    /// War Machine Factory it names (since E09 T27 also a town's source or target the map does
    /// not have).
    NoSource,
    /// The creature is not one of the source's.
    NotOffered(CreatureTypeId),
    /// The amount is 0 or above the source's count of the creature.
    Amount(u32),
    /// The army has no room for the amount (ADV-ARM-007: no stack of the creature takes it
    /// within a stack's most, and no slot is free; the original's GENRLTXT 426); since E08 T134b2
    /// at a War Machine Factory, the hero cannot receive the machine's artifact (HER-CHG-002: its
    /// position taken).
    NoRoom,
    /// The dialog is read-only: an ally's dwelling's, whose every button but `Close` the original
    /// disables (ADV-DWL-004; E10 T3b1, batch E10's E10-6;
    /// [`crate::AdventureState::hire_read_only`]).
    ReadOnly,
}

impl fmt::Display for HireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSource => f.write_str("the hire dialog's hero or source is not on the map"),
            Self::NotOffered(creature) => {
                write!(f, "creature {} is not the source's", creature.raw())
            }
            Self::Amount(amount) => write!(f, "{amount} is not an amount the source holds"),
            Self::NoRoom => f.write_str("the army has no room for the creatures"),
            Self::ReadOnly => f.write_str("an ally's dwelling sells nothing"),
        }
    }
}

impl core::error::Error for HireError {}

/// Two heroes of one player met by a step (GAM-MET-001, E08 T50): the visitor's move ended on the
/// tile beside the visited hero, at the step's price (ADR-0016 point 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meeting {
    /// The hero whose move made the visit.
    pub visitor: HeroId,
    /// The hero it visited.
    pub visited: HeroId,
}

/// A group its hero's army had no room for (ADV-ARM-007; E08 T50): for each of its stacks, no
/// stack of its creature takes it whole within a stack's most and no slot is free. A joining
/// group's (ADV-MON-008) is one stack in slot 0; a reward record's (ADV-RWD-001, E08 T62b1) its
/// stacks that found no room, at their slots in the record (the original's copy of the record's
/// army, each stack that joined cleared, 0x4A09BB).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoRoom {
    /// The hero it joined.
    pub hero: HeroId,
    /// Its stacks by slot, at least one.
    pub group: Vec<ArmyStack>,
}

/// An own mine's Leave Guards dialog (ADV-MIN-002, GAM-DEC-004 amended; E08 T84a; survey
/// `E08-economy.md` §3.3, the original's `army_dialog_with` 0x5D12B0 over the mine record's
/// army): the visiting hero and the mine, named by its object index for the game's decision and
/// by type and anchor for its owner's view, with its guards as they stand, by slot (none at
/// all is a dialog too: the owner may leave guards there).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Garrison {
    /// The visiting hero, on the mine's entrance.
    pub hero: HeroId,
    /// The mine's object index.
    pub mine: usize,
    /// The mine's type.
    pub object_type: ObjectTypeId,
    /// The mine's anchor.
    pub anchor: Pos,
    /// Its guards as they stand, by slot ([`crate::AdventureState::mine_guards`]).
    pub guards: Vec<ArmyStack>,
}

/// A map garrison's exchange (ADV-GAR-003, GAM-DEC-009; E08 T114a2, increment 12's design note
/// §13; survey `E08-garrisons-bonuses.md` §6, the original's `garrison_exchange_dialog` 0x5D1130):
/// the visiting hero and the garrison, named by its object index for the game's decision, which
/// passes it in beside the army commands that name the open exchange's garrison
/// ([`crate::ArmyRef::MapGarrison`]), and by type and anchor for its owner's view, which never has
/// the index (ADR-0016 point 6, E12 T44). The garrison's army and removable flag are read from the
/// adventure while it stands ([`crate::AdventureState::garrison_army`],
/// [`crate::AdventureState::garrison_removable`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exchange {
    /// The visiting hero, on the garrison's entrance.
    pub hero: HeroId,
    /// The garrison's object index (which [`crate::ArmyRef::MapGarrison`] stands for while the
    /// exchange is open).
    pub garrison: u32,
    /// The garrison's type.
    pub object_type: ObjectTypeId,
    /// The garrison's anchor.
    pub anchor: Pos,
}

/// A battle a visit starts (ADR-0017 points 10 and 11; GAM-BAT-001, E08 T19a): its two sides as
/// the adventure map has them and where it is fought, from which the game builds the battle's
/// setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleStart {
    /// The attacking side: the visiting hero's.
    pub attacker: Combatant,
    /// The defending side: another player's hero, a wandering monster (E08 T20b2) or a guarded
    /// pile's guards (E08 T21a).
    pub defender: Defender,
    /// The tile the battle is fought at: the defender's (survey `E04c-battlefields.md` §4,
    /// batch 3b), a monster's its own, a guarded pile's the pile's (the visited tile, 0x4A4886).
    pub tile: Pos,
    /// The battle's terrain by its tile ([`crate::BattleTerrains`]): the sea's when either side's
    /// hero is in a boat (E08 T74b), else the underground's, else the coast's, else the tile's
    /// own.
    pub terrain: TerrainId,
    /// The special battlefield, if any: a special ground's on the tile, else the deck with one
    /// hero in a boat and the two boats with both (E08 T74b), else the coast's
    /// ([`crate::AdventureState::sea_battle_ground`], [`crate::AdventureState::battle_ground`]).
    pub battlefield: Option<ContentKey>,
    /// The battlefield picture's variant, 0 to 2, by the scenery around the tile
    /// ([`crate::AdventureState::background`], GAM-BAT-011; E08 T54): for viewers.
    pub background: u8,
    /// The special battlefield of the special ground under the attacking hero, if any
    /// ([`crate::AdventureState::special_ground`], GAM-BAT-013; E08 T54): the original's computer
    /// values that hero's spells at the mastery of its own tile.
    pub attacker_ground: Option<ContentKey>,
    /// The town of a siege, if the battle is one (E09 T8b1; the town epic's design note §10 and
    /// §15): the battle at a defended town's entrance, `tile`. The game builds the siege's setup
    /// from the town (its facts, the defending hero's bonuses, its terrain; TWN-SIE-003 to -005)
    /// and an attacker's win captures it (TWN-CAP-003). None for every other battle.
    pub town: Option<TownId>,
    /// The players that see the defending hero only since this visit: a jump explores the tiles
    /// around an exit an enemy hero stands on with no event (`AdventureState::jump`). The game
    /// tells them the hero came into sight ([`crate::AdventureState::tell_seen`]) where the battle
    /// may take it off the map before a view shows it (GAM-BAT-018). None for every other battle.
    pub newly: Viewers,
}

/// The defending side of a battle on the map (ADR-0017 point 10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Defender {
    /// Another player's hero (GAM-BAT-004, E08 T19a).
    Hero(Combatant),
    /// A wandering monster (ADV-MON-009, E08 T20b2), unowned: its creature and its count as it
    /// stands, unsplit; the game splits it ([`crate::split`]) with the draws its profile gives
    /// (`ADV-QUIRK-6`).
    Monster {
        /// The creature.
        creature: CreatureTypeId,
        /// The count.
        count: u32,
    },
    /// A guarded pile's guards (ADV-PIK-004, E08 T21a), unowned: their stacks by slot as they
    /// stand, which defend unsplit (the original passes the map's army, 0x4A4876). Since E08
    /// T62b1 a Pandora's Box's too (ADV-PIK-013); since E08 T95a2 a dwelling's, whatever its
    /// owner (ADV-DWL-004; D-51: the original's owner −1).
    Guards {
        /// The stacks by slot.
        army: Vec<ArmyStack>,
    },
    /// Monsters of two creatures (ADV-MON-012, E08 T62b1: the Pyramid's guards), unowned: the
    /// first split as a monster's less the second's stacks, the second in its stacks, the slots
    /// in the original's order; the game splits them ([`crate::split_with_second`]) with the
    /// draws its profile gives (`ADV-QUIRK-6`). Their losses are not kept.
    Monsters {
        /// The first creature and its count.
        split: (CreatureTypeId, u32),
        /// The second creature and its stacks' counts, in order.
        fixed: (CreatureTypeId, Vec<u32>),
    },
    /// An owned mine's guards (GAM-BAT-001 amended, ADV-MIN-002; E08 T84a): an army without a
    /// hero, its side the mine's owner's, who plays it as a hero battle's defender, outside its
    /// turn (the original hands its human owner the guards' side, each stack waiting for its
    /// order: batch E9's E9-2); their stacks by slot as they stand, unsplit.
    Garrison {
        /// The mine's owner.
        owner: PlayerId,
        /// The stacks by slot.
        army: Vec<ArmyStack>,
    },
    /// A creature bank's guards (ADV-BNK-004, E08 T124b2; increment 13's design note §7, §14),
    /// unowned and without a hero, the system actor's side as [`Self::Guards`]': their stacks by
    /// slot as they stand (an earlier battle's survivors, an upgraded stack as its own creature),
    /// which defend unsplit. By the battle's cause, not its tile: only a bank's accepted question
    /// builds it, and the game sets the setup's creature bank from it (ADR-0022 point 8), so a
    /// hero met on a bank's entrance fights an ordinary battle.
    Bank {
        /// The stacks by slot.
        army: Vec<ArmyStack>,
    },
}

impl Defender {
    /// The player owning the defending side: a hero's owner, an owned mine's (E08 T84a); none for
    /// a monster's or guards' side, a creature bank's too (E08 T124b2).
    pub const fn owner(&self) -> Option<PlayerId> {
        match self {
            Self::Hero(combatant) => Some(combatant.owner),
            Self::Garrison { owner, .. } => Some(*owner),
            Self::Monster { .. }
            | Self::Guards { .. }
            | Self::Monsters { .. }
            | Self::Bank { .. } => None,
        }
    }
}

/// A side of a battle on the map as the adventure has it: a hero on the map, its owner, its army
/// by slot, the army's formation and the hero's tactics flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Combatant {
    /// The hero.
    pub hero: HeroId,
    /// The player owning it.
    pub owner: PlayerId,
    /// Its army, by slot.
    pub army: Vec<ArmyStack>,
    /// The army's formation.
    pub formation: Formation,
    /// The hero's tactics flag (ADV-ARM-006): off, the game denies the tactics phase the side
    /// would get (GAM-BAT-009; E08 T51a).
    pub tactics: bool,
}

/// An offer a visit makes to its visitor's owner, answered yes or no (ADR-0017 points 6 and 10;
/// E08 T14b, T15a). The object is named as the observation names it, by type and anchor, never by
/// index (ADR-0016 point 6), so the offer is also what its owner sees of it. Only the context
/// makes offers; [`crate::AdventureState::accept_offer`] trusts the one it is given, once
/// [`crate::AdventureState::offer_stands`] says it still stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The hero whose visit made it.
    pub hero: HeroId,
    /// The object's type.
    pub object_type: ObjectTypeId,
    /// The object's anchor (the bottom right tile its masks are relative to).
    pub anchor: Pos,
    /// What is on offer.
    pub kind: OfferKind,
}

impl Offer {
    /// The price, by resource in the core's order: a Cartographer's, none for a border guard's.
    pub fn price(&self) -> &[(ResourceId, u32)] {
        match &self.kind {
            OfferKind::Reveal { price }
            | OfferKind::JoinForGold { price }
            | OfferKind::Gift { price }
            | OfferKind::Boat { price }
            | OfferKind::Quest { price, .. } => price,
            OfferKind::Pass
            | OfferKind::Join
            | OfferKind::Pursue
            | OfferKind::Fight
            | OfferKind::Search
            | OfferKind::OpenBox
            | OfferKind::SearchPyramid
            | OfferKind::Hire { .. }
            | OfferKind::Guarded { .. } => &[],
        }
    }
}

/// What an offer offers (ADR-0017 point 6: increment 2's two kinds of decision, increment 3's
/// wandering monsters' three and a guarded pile's question).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfferKind {
    /// A Cartographer's reveal of its type's terrains, for the type's price, each amount at least
    /// 1 (ADV-VIS-001, E08 T14b).
    Reveal {
        /// The price, by resource in the core's order.
        price: Vec<(ResourceId, u32)>,
    },
    /// A border guard's passage, without a price: accepted, the guard leaves the map for everyone
    /// (ADV-VIS-004, E08 T15a; D-7 in ADV-Q10).
    Pass,
    /// A wandering monster's offer to join the hero's army for free (ADV-MON-008, E08 T20b1):
    /// accepted, the group joins as one stack, its treasure's resources go to the player and it
    /// leaves the map; declined, its answer goes on (ADV-MON-007: a fight, or its offer to flee).
    Join,
    /// A wandering monster's offer to join for a price (ADV-MON-008, E08 T20b1): its creature's
    /// cost in the monsters' price resource times its count (empty for a creature that costs
    /// none of it); otherwise as [`Self::Join`]. Made only when the player can pay: else its
    /// answer goes on as after a decline.
    JoinForGold {
        /// The price, by resource.
        price: Vec<(ResourceId, u32)>,
    },
    /// A wandering monster's offer to flee (ADV-MON-008, E08 T20b1): accepted, the hero pursues
    /// and fights it; declined, it leaves the map without its treasure.
    Pursue,
    /// A guarded pile's question (ADV-PIK-004, E08 T21a): accepted, the hero fights its guards;
    /// declined, nothing happens. Since E08 T62a a guarded artifact's (ADV-PIK-007) and a guarded
    /// scroll's with a text (ADV-PIK-008) too; since E08 T84a a guarded mine's, neutral or another
    /// player's (ADV-MIN-002: the original's ADVEVENT 84 or 187): accepted, its guards' battle, or
    /// the flag when none stand any more. Since E08 T124b2 an attack kind of creature bank's
    /// (ADV-BNK-003: ADVEVENT 32): accepted, its guards' battle, or its reward when none stand.
    Fight,
    /// A once-per-hero gift's price (ADV-TCH-003, E08 T62a: the Tree of Knowledge's drawn one),
    /// each amount at least 1: accepted, the gift is given and marks the hero; declined, nothing
    /// (no mark).
    Gift {
        /// The price, by resource in the core's order.
        price: Vec<(ResourceId, u32)>,
    },
    /// A find's question (ADV-PIK-011, E08 T62a: the Warrior's Tomb's "search?"): accepted, its
    /// contents and its bonus; declined, nothing. Since E08 T124b2 a search kind of creature
    /// bank's (ADV-BNK-003: ADVEVENT 41, 119, 122): accepted, its team's marks, then a looted
    /// one's once-bonus, its guards' battle or its reward; declined, nothing (no mark).
    Search,
    /// Pandora's Box's question (ADV-PIK-013, E08 T62b1: "open the box?"): accepted, its guards
    /// fight at once, else its reward record is given and it leaves the map; declined, nothing.
    OpenBox,
    /// The Pyramid's question (ADV-TCH-008, E08 T62b1: "search it?", at every visit): accepted,
    /// its owner learns whether it is looted, a looted one costs the hero luck once, else its
    /// guards fight; declined, nothing.
    SearchPyramid,
    /// A Shipyard's boat for its kind's price (ADV-SHY-002, E08 T84b2; the original's boat
    /// dialog): made when its boat tile is free, opened by the game only when the treasury can
    /// pay, standing while the tile stays free; accepted, an empty boat on the tile
    /// ([`crate::AdventureState::accept_offer`]); declined, nothing.
    Boat {
        /// The price, by resource in the core's order.
        price: Vec<(ResourceId, u32)>,
    },
    /// The hire question (ADV-DWL-004, ADV-RFG-001, ADV-HIR-001; E08 T95a1, increment 10's
    /// design note §7, §13: the original's ADVEVENT 35, or 36 for four creatures, and a Refugee
    /// Camp's 112), without a price: a dwelling's, after its flag when it was not the visitor's
    /// team's, and a camp's with creatures left. Accepted, on the visitor's own dwelling, each
    /// creature of the part's `free_level` or less joins free where its army has room
    /// ([`crate::AdventureState::accept_offer`]); then the hire dialog for the rest, and a camp's
    /// ([`AdventureOutcome::hire`], E08 T95b). Declined, nothing (the flag stays).
    Hire {
        /// The creatures it names: the dwelling's, in its kind's order; a camp's week's one.
        creatures: Vec<CreatureTypeId>,
    },
    /// A dwelling's guards' question (ADV-DWL-004; E08 T95a2, increment 10's design note §7 step
    /// 2, §12: the original's GENRLTXT 422), without a price: a neutral dwelling's or another
    /// team's whose guards stand. It names the creature of the guards' first occupied slot and the
    /// word of their total count (VCMI reads the first stack's: a text difference only).
    /// Accepted, the hero fights the guards, or, when none stand any more, the visit goes on (the
    /// flag, then [`Self::Hire`]); declined, nothing (the hero stays on the entrance).
    Guarded {
        /// The creature of the guards' first occupied slot.
        creature: CreatureTypeId,
        /// The word of the guards' total count ([`crate::MonsterParams::count_word`]).
        count_word: u8,
    },
    /// A quest's question (ADV-QST-004; E12 T15a, E12's increment 2 design note §21 step 4, ADR-0017
    /// point 6): its visiting hero meets its mission (ADV-QST-002) and the visitor's owner is asked
    /// whether to complete it. Accepted, the completion ([`AdventureEventKind::QuestCompleted`]),
    /// the take (ADV-QST-003), then a Seer's Hut's reward (ADV-QST-005) or a Quest Guard's removal
    /// (E12 T15b, ADV-QST-007: `ObjectRemoved`, the guard open to everyone); declined, nothing (the
    /// visited bit stays). A resources mission's amounts are its price (E12 decision 52, ADV-Q74:
    /// the game opens it only when the treasury pays and pays them at its acceptance, the take's
    /// resources).
    Quest {
        /// A Seer's Hut's reward, a record of one part; none for a reward of nothing.
        reward: Option<Box<crate::setup::RewardRecord>>,
        /// The price, a resources mission's amounts above 0 by resource in the core's order; none
        /// for another mission.
        price: Vec<(ResourceId, u32)>,
    },
}

/// What a quest object told its visitor ([`AdventureEventKind::QuestShown`]; E12 T15a, E12's
/// increment 2 design note §21, §25): the map's text or a default one is the client's to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuestText {
    /// The object holds no quest, or its quest is completed, or (a Seer's Hut's) expired: the
    /// hut's empty message (one of three, the client's draw).
    Empty,
    /// The quest's first text, at the player's first visit (its proposal).
    Proposal,
    /// The quest's progress text, at a later visit whose hero does not meet the mission.
    Progress {
        /// What of the mission's list the hero does not bring ([`QuestSetup::missing`]).
        missing: u32,
    },
    /// A Quest Guard's expired text (E12 T15b).
    Expired {
        /// Its text's variant (ADV-QST-014): no log lists a guard first visited past its deadline.
        variant: u8,
    },
    /// The hero brings all the quest asks and the engine's own rule refuses it, where the original
    /// goes on to its question (E24 L9b, MCL-Q567 (b)): in the progress text's place, after a first
    /// visit's proposal. The original has no words for it.
    Refused {
        /// Which rule.
        why: QuestRefusal,
    },
}

/// Why the engine refuses a quest whose mission its visitor meets as the original checks it
/// ([`QuestText::Refused`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuestRefusal {
    /// The creatures asked for are all the hero has: the take would leave none (`ADV-QUIRK-77`).
    LastCreature,
    /// The hero cannot be given the reward: an artifact with a full backpack, a secondary skill
    /// with none free, a spell it cannot learn (`ADV-QUIRK-81`'s fixed side).
    Reward,
}

/// Why a Shipyard's visit makes no boat offer (ADV-SHY-002, E08 T84b2; survey `E08-economy.md`
/// §5.2, the original's messages).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShipyardBlock {
    /// It has no boat tile (ADV-SHY-001: the original's "the Ways are blocked", GENRLTXT 135).
    NoTile,
    /// A boat or a hero is on its boat tile (the original's "Cannot build another boat",
    /// GENRLTXT 52).
    Taken,
}

/// The players who may see an event (ADR-0016 point 6): a set of players, resolved when the event
/// is emitted with the state at hand, so projecting an event needs no state. A game has at most
/// eight players (the ruleset part's bound, [`crate::AdventureParams::max_players`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Viewers(u8);

impl Viewers {
    /// No player.
    pub const NONE: Self = Self(0);

    /// This set and `player` (a player id of eight or more is not a game's: it is left out).
    #[must_use]
    pub const fn with(self, player: PlayerId) -> Self {
        Self(self.0 | bit(player))
    }

    /// Whether `player` may see the event.
    pub const fn contains(self, player: PlayerId) -> bool {
        self.0 & bit(player) != 0
    }

    /// The set as bits, bit `n` for the player with id `n`.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// The players in this set or in `other`.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// The players in both this set and `other`.
    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// The players in this set and not in `other`.
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Whether the set holds no player.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// The bit of `player` in [`Viewers`], in the players who bought a type (E08 T14b) and in those
/// who hold a key (T15a), none for an id of eight or more.
pub(crate) const fn bit(player: PlayerId) -> u8 {
    match 1u8.checked_shl(player.raw() as u32) {
        Some(bit) => bit,
        None => 0,
    }
}

/// Something that happened on the adventure map, with the players who may see it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdventureEvent {
    /// What happened.
    pub kind: AdventureEventKind,
    /// Who may see it.
    pub seen_by: Viewers,
}

/// What happened on the adventure map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdventureEventKind {
    /// A hero made one step of a move (one event per step: the fog changes during a move, so a
    /// viewer learns of the steps it can see, ADR-0016 point 6). Seen by the players that see the
    /// hero on the tile it leaves or on the tile it enters: its owner, every player that has
    /// explored the tile, and under `ADV-QUIRK-1` every player with the tile on its fringe
    /// (ADV-FOG-004, ADV-FOG-005). A player that sees the hero on one of the two tiles only is
    /// told both, and by `seen_from` and `seen_to` which it sees (the hero comes into sight, or goes
    /// out of it; ADR-0016 point 6 as amended 2026-12-29): the other's place, nothing else of it.
    HeroStepped {
        /// The hero.
        hero: HeroId,
        /// The tile it left (always given when emitted; `None` only in the projection of a garrison
        /// exit, [`Self::GarrisonLeft`]'s to a viewer not told it by name).
        from: Option<Pos>,
        /// The tile it entered (always given).
        to: Option<Pos>,
        /// The players that see the hero on the tile it left (the viewer alone, or none, in a
        /// projection).
        seen_from: Viewers,
        /// The players that see the hero on the tile it entered (likewise).
        seen_to: Viewers,
        /// The hero's movement points left after the step (F5, MCL-Q39 (a)), told to its owner
        /// alone: `None` in another viewer's projection.
        points: Option<u32>,
        /// The hero's owner, the one player told `points` (the viewer alone, or none, in a
        /// projection).
        owner: Viewers,
    },
    /// A hero came into the sight of players that did not see it (ADV-FOG-004, ADV-FOG-006; E24
    /// M5 T11b, SRV-Q26 (c)): what every viewer sees of it, as the observation shows it. Told just
    /// before the step ([`Self::HeroStepped`]), the jump ([`Self::HeroTeleported`]) or the
    /// garrison exit ([`Self::GarrisonLeft`]) that brings it into their sight, so that a viewer
    /// knows the hero that event names; since E31's quick battle also just before a battle decided
    /// at its start (GAM-BAT-018) with a hero a jump's exit showed ([`BattleStart::newly`]), which
    /// may leave the map in the same command. Seen by exactly the players that see the hero where it
    /// now stands and did not see it before; a garrison exit's by all of them but its owner, who
    /// has its own view of it (E24 M8 T10: an ally told the exit by name too, whose view had no
    /// hero to put there).
    HeroSighted {
        /// The hero.
        hero: HeroId,
        /// Its hero type, from the game's store of details (none when the store does not hold
        /// the hero's: an adventure played without the game, whose observation tells no type).
        hero_type: Option<HeroTypeId>,
        /// Its owner.
        owner: PlayerId,
        /// The tile it now stands on.
        pos: Pos,
        /// Its boat's type when it is in a boat (appearance only, as the observation's).
        boat: Option<u8>,
        /// The way it faces there (ADV-MOV-017; E24 M8 T10): a step's direction already.
        facing: u8,
    },
    /// A hero turned without a step (ADV-MOV-017; E24 M8 T10, MCL-Q58 (a)): toward what it visits
    /// from beside, a monster, another hero, an object not entered; told before the visit, only
    /// when it faced another way. Seen by the players that see the hero where it stands: the
    /// original draws it so on every machine. A step's own turn is the step's.
    HeroTurned {
        /// The hero.
        hero: HeroId,
        /// The way it faces now, in the original's order of eight directions from up, clockwise.
        facing: u8,
    },
    /// An object left the map (ADV-OBJ-005; a pickup in E08 T13b, an accepted border guard in
    /// T15a). Seen by the players that see
    /// it there, as the observation shows it: those that have explored a tile it covers and,
    /// under `ADV-QUIRK-1`, those with such a tile on their fringe. Named as the observation
    /// names it, by type and anchor, never by index (ADR-0016 point 6).
    ObjectRemoved {
        /// Its object type.
        object_type: ObjectTypeId,
        /// The bottom right tile its masks are relative to.
        anchor: Pos,
    },
    /// Tiles became explored for a player by an object's reveal (ADV-VIS-001: an accepted
    /// Cartographer's, E08 T14b; ADV-VIS-002: an observatory's at every visit, T15a). Seen by that
    /// player alone, as its explored tiles are.
    TilesRevealed {
        /// The revealing object's type: for a Cartographer, the kind its player now has bought.
        object_type: ObjectTypeId,
        /// How many tiles the player had not explored before.
        count: u32,
    },
    /// Tiles left a team's explored tiles at a new day's Cover of Darkness (TWN-COV-001, E09
    /// T69b; ADR-0016 point 5: the fog may lose tiles) and, since E12 T25, at the visit of a Cover
    /// of Darkness object (ADV-INF-003, inside a move: E12's increment 3 design note §40): after
    /// the hide and the re-reveal around every player's owned objects, how many tiles the team had
    /// explored and has not now. Seen by that team's players alone, as its explored tiles are;
    /// neither the Cover nor the tiles are named (the tiles' views come with what the viewer sees
    /// now, the server's reveal). Never told to the visitor's team, which loses nothing.
    TilesHidden {
        /// How many tiles the team had explored before the hide and has not after the re-reveal.
        count: u32,
    },
    /// A player got the key of a colour by a Keymaster's tent's visit (ADV-VIS-003, E08 T15a);
    /// not told when it already held it. Seen by that player alone, as its keys are.
    KeyGained {
        /// The key's colour, below [`crate::KEY_COLOURS`].
        key: u8,
    },
    /// A hero left the map by a battle's outcome (GAM-BAT-003, E08 T19a). Seen by its owner and the
    /// players that saw it there (ADV-FOG-004, ADV-FOG-005, as a step's). Since E09 T28a also a
    /// town's garrison hero leaving the game, seen by its owner alone at the town's entrance: at
    /// its town's capture without a stack (`TWN-QUIRK-11`), since E09 T28b2 by its siege.
    HeroRemoved {
        /// The hero.
        hero: HeroId,
        /// The tile it stood on.
        pos: Pos,
    },
    /// A town's visitor left the map into its town's garrison (TWN-ROW-002, -004; E09 T28a), its
    /// record kept there. Seen by its owner and the players that saw it on `pos`, the town's
    /// entrance (ADV-FOG-004, ADV-FOG-005, as [`Self::HeroRemoved`]); told by name only to those
    /// of them in `named`, the viewers that see the town's garrison hero (its owner's team, and
    /// since E09 T31 a viewer whose hero sees the town by Visions: TWN-VEW-003's level 3). Every
    /// other viewer is told a hero leaving the map ([`AdventureEvent::project`]: a
    /// [`Self::HeroRemoved`] at `pos`); its owner moves its own view into its garrison heroes.
    GarrisonEntered {
        /// The hero.
        hero: HeroId,
        /// The town.
        town: TownId,
        /// The town's entrance, where it stood.
        pos: Pos,
        /// The viewers told the move by name (E09 T31): in a projection the viewer alone.
        named: Viewers,
    },
    /// A town's garrison hero came out onto its entrance as the town's visitor (TWN-ROW-003,
    /// -004; E09 T28a), with its record as it was kept. Seen by its owner and the players that see
    /// `pos` (ADV-FOG-004, ADV-FOG-005); told by name only to those of them in `named`, as
    /// [`Self::GarrisonEntered`] (E09 T31). Every other viewer is told a hero coming into sight
    /// there (SRV-Q26 (c); [`AdventureEvent::project`]: a [`Self::HeroStepped`] with no tile it
    /// came from).
    GarrisonLeft {
        /// The hero.
        hero: HeroId,
        /// The town.
        town: TownId,
        /// The town's entrance, where it now stands.
        pos: Pos,
        /// The viewers told the move by name (E09 T31): in a projection the viewer alone.
        named: Viewers,
    },
    /// A wandering monster's group joined a hero's army (ADV-MON-008, E08 T20b1): its stack of
    /// the creature, else its first free slot. Seen by the hero's owner, as its army is; the
    /// monster's leaving the map follows ([`Self::ObjectRemoved`]). Since E08 T95a1 a dwelling's
    /// free creatures too (ADV-HIR-001: the original's GENRLTXT 424), all of its count, which
    /// the dwelling then holds no more of.
    CreaturesJoined {
        /// The hero.
        hero: HeroId,
        /// The creature.
        creature: CreatureTypeId,
        /// How many joined.
        count: u32,
    },
    /// An event fired for a hero that stepped onto its tile (ADV-OBJ-007, ADV-FOG-007; E08 T62b2):
    /// the move ended there, and its guards' battle or its reward record follows. Seen by the
    /// hero's owner alone: no other player is told of an event, nor sees one.
    EventFired {
        /// The hero.
        hero: HeroId,
        /// The event's tile, where the hero stands.
        tile: Pos,
    },
    /// The word of a wandering monster's count that a viewer sees changed (ADV-FOG-006,
    /// ADV-MON-010; E08 T20b3b1): a battle it survived left it fewer creatures. Seen by the
    /// players that see the monster, as its removal would be ([`Self::ObjectRemoved`]); not told
    /// when the word stays.
    MonsterChanged {
        /// The monster's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// The word of its count now ([`crate::MonsterParams::count_word`]).
        count_word: u8,
    },
    /// A hero boarded an empty boat (ADV-SEA-002, E08 T73; increment 8's design note §12): the boat
    /// is no longer an empty one on the tile, the hero is in it there (its step came before as
    /// [`Self::HeroStepped`]). Seen by the players that see heroes on the tile, as they see the
    /// empty boat there (ADV-FOG-008). Named by the boat's type and tile, never its index (ADR-0016
    /// point 6), owner or captain.
    Boarded {
        /// The hero.
        hero: HeroId,
        /// The boat's type (appearance only).
        boat: u8,
        /// The boat's tile, where the hero stands.
        at: Pos,
    },
    /// A hero in a boat landed (ADV-SEA-003, E08 T73; increment 8's design note §12): its boat lies
    /// empty on the water tile it left, facing the landing's way (its step came before as
    /// [`Self::HeroStepped`], which tells the landing tile to those that see it). Seen by the
    /// players that see heroes on the water tile, as they then see the empty boat there
    /// (ADV-FOG-008); never the boat's index, owner or captain.
    Landed {
        /// The hero.
        hero: HeroId,
        /// The boat's type (appearance only).
        boat: u8,
        /// The water tile the boat lies on now.
        at: Pos,
        /// The boat's facing, in the original's order of eight directions from up, clockwise.
        facing: u8,
    },
    /// A hero read an object's message (the Ocean Bottle, ADV-PIK-017, E08 T74a; increment 8's
    /// design note §12): the map's text, or a default one when it has none, is the client's to
    /// show, found by the object's type and anchor (never its index, ADR-0016 point 6). Seen by the
    /// hero's owner alone; a bottle's leaving follows as [`Self::ObjectRemoved`].
    MessageRead {
        /// The hero.
        hero: HeroId,
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
    },
    /// A hero visited a quest object (ADV-QST-004; E12 T15a, E12's increment 2 design note §21,
    /// §25): what it told, the map's text or a default one being the client's to show, found by
    /// the object's type and anchor (ADR-0016 point 6). Seen by the hero's owner alone. The
    /// quest's facts are its log's (E12 T17): an event holds no list.
    QuestShown {
        /// The hero.
        hero: HeroId,
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// What it told.
        shown: QuestText,
    },
    /// A hero completed a quest (ADV-QST-004; E12 T15a, E12's increment 2 design note §21 step 5,
    /// §25): its owner accepted its question. The completion text is the client's; the take's
    /// and the reward's events follow (the hero's changes, the creatures joined, the treasury's),
    /// or a Quest Guard's `ObjectRemoved` (E12 T15b). Seen by the hero's owner alone.
    QuestCompleted {
        /// The hero.
        hero: HeroId,
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
    },
    /// A boat left the map with its hero (ADV-SEA-006, E08 T74b; increment 8's design note §13): a
    /// battle took a hero in a boat off the map, and its boat with it (the hero's removal came
    /// before as [`Self::HeroRemoved`], at the same tile). Seen by the players that see heroes on
    /// the tile, as they saw the hero in its boat there (ADV-FOG-006, ADV-FOG-008); never the
    /// boat's index, owner or captain.
    BoatRemoved {
        /// The hero.
        hero: HeroId,
        /// The boat's type (appearance only).
        boat: u8,
        /// The water tile it left the map from, its hero's.
        at: Pos,
    },
    /// An ownable object got a new owner (ADV-OWN-001, E08 T84a; increment 9's design note §7): a
    /// visit flagged it, at once or after its guards' battle. Seen by the players that see the
    /// object, as its removal would be ([`Self::ObjectRemoved`]), and by its new owner; named by
    /// type and anchor, never by index (ADR-0016 point 6). Its reveal follows, told to the owner
    /// alone ([`Self::TilesRevealed`]).
    ObjectFlagged {
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// Its new owner.
        owner: PlayerId,
    },
    /// An ownable object lost its owner to the owner's defeat (GAM-END-003; E10 T4, increment
    /// 1's design note §11): a Shipyard, a mine or a Lighthouse (its guards kept), a dwelling or a
    /// garrison (its army kept) made neutral. Seen by the players that see the object, as its flag
    /// would be ([`Self::ObjectFlagged`]), and by the old owner; named by type and anchor.
    ObjectFreed {
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
    },
    /// A town got a new owner by its capture (TWN-CAP-001, E09 T8a2; the town epic's design note
    /// §11): an undefended town entered ([`crate::AdventureState::capture_town`]). Seen by the
    /// players that see the town, as a flag ([`Self::ObjectFlagged`]), and by its new owner. Its
    /// reveal follows, told to the owner alone ([`Self::TilesRevealed`]).
    TownCaptured {
        /// The town.
        town: TownId,
        /// Its anchor.
        anchor: Pos,
        /// Its new owner.
        owner: PlayerId,
    },
    /// A mine's guards' hint as every viewer sees it changed (ADV-OWN-003, ADV-MIN-002; E08 T84a):
    /// a battle left fewer or beat them, or its owner's Leave Guards dialog changed them, and the
    /// creature it names or the word of their total count changed, or they are gone
    /// ([`crate::GuardsView`]'s public part). Seen by the players that see the mine, as its flag
    /// would be ([`Self::ObjectFlagged`]); not told when the hint stays (as a monster's word,
    /// [`Self::MonsterChanged`]). Their stacks, the owner's team's knowledge, are told to it by
    /// the dialog's or the battle's own events.
    GuardsChanged {
        /// The mine's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// Their creature when all their stacks are of one; none for several or none at all.
        creature: Option<CreatureTypeId>,
        /// The word of their total count; none when no guards are left.
        count_word: Option<u8>,
    },
    /// A weekly object's visit set visited marks (ADV-VIS-006 amended, E08 T84b1; increment 9's
    /// design note §9): for the visitor's team (a Garden's too since T84b2, `ADV-QUIRK-35`), kept
    /// through the weeks ([`crate::ObjectView::visited`]). Seen by the
    /// players whose mark it set, whose view of the object it changes; not told to a player that
    /// held its mark already. Its gain or [`Self::ObjectEmpty`] follows.
    ObjectMarked {
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
    },
    /// A weekly object's visit found it emptied this week (ADV-WEK-001 to -003, E08 T84b1;
    /// increment 9's design note §9: the original's "nothing" message, the Garden's "already"):
    /// nothing given. Since E08 T95a1 a Refugee Camp's visit with no creature left (ADV-RFG-001:
    /// the original's ADVEVENT 44, "deserted"): no question. Seen by the visitor's owner alone,
    /// as the gain its contents would have been.
    ObjectEmpty {
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
    },
    /// A Shipyard's visit made no boat offer (ADV-SHY-002, E08 T84b2; increment 9's design note
    /// §7: the original's message): it has no boat tile, or a boat or a hero is on it. Seen by the
    /// visitor's owner alone (the tile's content is what the owner sees there, or the static map's).
    ShipyardBlocked {
        /// The Shipyard's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// Why.
        reason: ShipyardBlock,
    },
    /// A Shipyard built a boat (ADV-SHY-002, ADV-SHY-003; E08 T84b2; increment 9's design note §7):
    /// an empty boat of its type now lies on its boat tile, facing 2 as the map's boats. Seen by
    /// its builder and by the players that see heroes on the tile, as they see empty boats there
    /// (ADV-FOG-008); never the boat's index or owner.
    BoatBuilt {
        /// The boat tile.
        tile: Pos,
        /// The boat's type (appearance only).
        boat_type: u8,
    },
    /// An accepted hire question found none of a free creature at its owner's dwelling
    /// (ADV-HIR-001; E08 T95a1, increment 10's design note §7: the original's GENRLTXT 423,
    /// "There are no %s here to recruit."): nothing joins. Seen by the dwelling's owner alone.
    NoneToRecruit {
        /// The dwelling's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// The free creature.
        creature: CreatureTypeId,
    },
    /// A dwelling's free creatures found no room in the hero's army (ADV-HIR-001, ADV-ARM-007; E08
    /// T95a1, increment 10's design note §7: the original's GENRLTXT 426, "not enough
    /// provisions"): none of them joins and the dwelling keeps them (D-52 as the original: the
    /// hero's stacks are not merged to make room). Seen by the hero's owner alone, as its army
    /// is.
    JoinRefused {
        /// The hero.
        hero: HeroId,
        /// The creature.
        creature: CreatureTypeId,
        /// How many would have joined.
        count: u32,
    },
    /// A month of a creature added a wandering monster on a free land tile (ADV-MON-014; E08
    /// T85a; increment 9's design note §11): an object added in play, one tile blocked and visited
    /// from it, seen and visited as a placed monster from then on. Seen by the players that see
    /// it, as a placed monster (ADV-FOG-004: its tile explored, or on the fringe), with what they
    /// see of it ([`crate::MonsterView`]); never its index, exact count or aggression.
    MonsterAdded {
        /// The monster's type (the months' parameters' `monster`).
        object_type: ObjectTypeId,
        /// Its anchor, its one tile.
        anchor: Pos,
        /// The month's creature.
        creature: CreatureTypeId,
        /// The word of its count ([`crate::MonsterParams::count_word`]).
        count_word: u8,
    },
    /// A hero jumped through a teleporter (ADV-TEL-007; E08 T105a1, increment 11's design note
    /// §10): from the entrance it stepped onto (or stood on, for a visit after its guard) to the
    /// exit, without a step. Seen as a step's two ends ([`Self::HeroStepped`]'s fields and
    /// projection, ADV-FOG-004, ADV-FOG-005): by the players that see the hero on the entrance or
    /// on the exit, a viewer that sees one end only told that one, the other `None`; so no viewer
    /// learns a hidden exit (A-41 not reproduced, `ADV-QUIRK-43`). Its own event, not a step's,
    /// whose two tiles a client takes for neighbours. The exit's reveal is told by the explored
    /// tiles alone.
    HeroTeleported {
        /// The hero.
        hero: HeroId,
        /// The entrance (always given when emitted; `None` in a projection for a viewer that does
        /// not see the hero there).
        from: Option<Pos>,
        /// The exit (likewise).
        to: Option<Pos>,
        /// The players that see the hero on the entrance (the viewer alone, or none, in a
        /// projection).
        seen_from: Viewers,
        /// The players that see the hero on the exit (likewise).
        seen_to: Viewers,
    },
    /// A hero's teleporter leads nowhere (ADV-TEL-004, ADV-TEL-005; E08 T105a1, increment 11's
    /// design note §10): a one-way exit (the original's ADVEVENT 70, a human's only: every
    /// owner's here, decision 16) or a Subterranean Gate without a pair (ADVEVENT 153); the hero
    /// stays on it. Named by type and anchor, as the observation names the object (the client
    /// chooses the text by its kind). Seen by the hero's owner alone. A monolith without a
    /// candidate tells nothing (the original's silence).
    LeadsNowhere {
        /// The hero.
        hero: HeroId,
        /// The teleporter's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
    },
    /// A Whirlpool took a hero's troops before its jump (ADV-TEL-006; E08 T105a2, increment 11's
    /// design note §8): its weakest stack, by fight value × count, kept its count divided by the
    /// Whirlpool's divisor, the slot emptied at 0 when the army holds other stacks, a lone stack
    /// keeping one (the original's ADVEVENT 168, shown also when a lone creature lost nothing).
    /// Told before the jump; not told to a hero the Whirlpool spares (a Sea Captain's Hat). Seen
    /// by the hero's owner alone, as its army is.
    WhirlpoolLoss {
        /// The hero.
        hero: HeroId,
        /// The stack's army slot.
        slot: u8,
        /// Its creature.
        creature: CreatureTypeId,
        /// How many it lost: 0 for a lone creature kept, all of its count for a slot emptied.
        count: u32,
    },
    /// A hero's movement points left, its day's maximum and whether it can still move after a
    /// command that changed one of them (SRV-Q26 (b), the user's decision of 2026-11-09; increment
    /// 12's design note's `MovementChanged`): a step, a jump, a visit, a boarding or a landing, a
    /// battle, a new day; since E24 M6 T9 also a change of its tile, spells or levels that turns
    /// `can_move` alone.
    /// Told once a command, after its other events ([`OwnHeroes::tell`]): the rules derive them,
    /// so a client folds what the server tells. Seen by the hero's owner alone, as its movement
    /// is (ADV-FOG-006).
    MovementChanged {
        /// The hero.
        hero: HeroId,
        /// The movement points it has left today.
        movement: u32,
        /// Its day's maximum (ADR-0016 point 3).
        max_movement: u32,
        /// Whether it can still move today ([`crate::OwnHeroView::can_move`], ADV-MOV-018).
        can_move: bool,
    },
    /// A hero's day spells after a command that changed them (ADV-SPL-002, E08 T142a; increment
    /// 15's design note §16): a cast of Fly or Water Walk (since E12 T28b Visions or Disguise,
    /// ADV-INF-004), a boarding, the new day. Told once a command, after its movement
    /// ([`OwnHeroes::tell`]). Seen by the hero's owner alone, as its spells are (ADR-0016 point 6).
    DaySpellsChanged {
        /// The hero.
        hero: HeroId,
        /// Its day spells now.
        spells: DaySpells,
    },
    /// A hero's morale and luck that no once-mark names, after a command that changed either
    /// (E08 T115a; increment 12's design note §12, ADR-0016 point 6): a reward record's (a
    /// Pandora's Box's, an event's), a battle's end. Told once a command, after its other events
    /// and the hero's [`Self::MovementChanged`] ([`OwnHeroes::tell`]), with the once-marks and the
    /// timed marks it dropped before and those it gained after: the rules derive them (the
    /// once-marks' gates, the drops by the kinds' lifetimes), so a client folds what the server
    /// tells. Seen by the hero's owner alone, as its view of them is (ADV-FOG-006).
    BonusChanged {
        /// The hero.
        hero: HeroId,
        /// The morale no once-mark names, now.
        morale: i8,
        /// The luck no once-mark names, now.
        luck: i8,
    },
    /// A once-mark a hero gained with its amounts, or dropped (E08 T115a; as
    /// [`Self::BonusChanged`]): a visit's (the Warrior's Tomb's, a looted Pyramid's; increment
    /// 12's from T115b), a battle's end. The owner alone.
    OnceMarkChanged {
        /// The hero.
        hero: HeroId,
        /// The mark with the morale and luck its visit gave.
        bonus: VisitBonus,
        /// Whether the hero holds it now (gained) or not (dropped).
        held: bool,
    },
    /// A timed mark a hero gained, or dropped (E08 T115a; as [`Self::BonusChanged`]): a Magic
    /// Well's or the Stables' visit (T115b), a day's or a week's start. The owner alone.
    TimedMarkChanged {
        /// The hero.
        hero: HeroId,
        /// The mark's object type.
        object_type: ObjectTypeId,
        /// Whether the hero holds it now (gained) or not (dropped).
        held: bool,
    },
    /// A bonus visitable's visit gave nothing (ADV-BON-002 to -008, E08 T115b; increment 12's
    /// design note §8, §10: the original's "visited" messages, the Magic Well's and the Spring's
    /// "full", the Spring's "emptied"). Seen by the visitor's owner alone, as the gain would have
    /// been.
    NothingGained {
        /// The visitor.
        hero: HeroId,
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// Why.
        why: NothingWhy,
    },
    /// The Sirens took a stack's creatures (ADV-BON-008, E08 T115b; increment 12's design note
    /// §9): a stack of more than one kept its part, the rest lost; told per slot that lost, in
    /// slot order, before the hero's experience. Seen by the hero's owner alone, as its army is
    /// (as [`Self::WhirlpoolLoss`]).
    SirensLoss {
        /// The hero.
        hero: HeroId,
        /// The stack's army slot.
        slot: u8,
        /// Its creature.
        creature: CreatureTypeId,
        /// How many it lost.
        count: u32,
    },
    /// The Stables upgraded a stack (ADV-BON-005, E08 T115b; increment 12's design note §8.5, D-63):
    /// its creature became the kind's upgrade, its count kept; told per slot, in slot order. Seen
    /// by the hero's owner alone, as its army is.
    CreaturesUpgraded {
        /// The hero.
        hero: HeroId,
        /// The stack's army slot.
        slot: u8,
        /// The creature it held.
        from: CreatureTypeId,
        /// The creature it holds now.
        to: CreatureTypeId,
    },
    /// A player's team learned an object type's kind mark (ADV-BON-009, E08 T115b; increment 12's
    /// design note §3, §10, decision 302: the original's `kinds_visited`, which the map's hint
    /// reads): a visit of a type the part marks. Seen by each player of the visitor's team that
    /// did not hold it (its allies too since E10 T3a, GAM-TEM-001), as [`Self::ObjectMarked`].
    KindKnown {
        /// The type.
        object_type: ObjectTypeId,
    },
    /// A hero visited an Obelisk (TWN-OBL-001, E09 T80a; the town epic's design note §146,
    /// §153): `first` when the visit marked it for the visitor's team, else a repeat (its player
    /// held the mark, or an Obelisk past the cap, `TWN-QUIRK-32`) that changed nothing. Seen by
    /// every player of the visitor's team, whose marks the visit sets; the Obelisk named by its
    /// type and anchor, never its number or index (ADR-0016 point 6).
    ObeliskVisited {
        /// The hero.
        hero: HeroId,
        /// The Obelisk's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// Whether the visit marked it.
        first: bool,
    },
    /// A player learned a part of what an object holds by its ally's visit (ADV-VIS-006, E10
    /// T3b2; E10's increment 1's design note §6: the original's tile bits,
    /// `tile_mark_visited_by_team` 0x4FBF90, for every player of the visitor's team): a Shrine's
    /// spell, a Witch Hut's skill, the Tree of Knowledge's drawn price, whether a Wagon, a
    /// Warrior's Tomb or a Pyramid is emptied, that a Fountain of Fortune was visited
    /// ([`crate::Known`], part by part: [`crate::KnownPart`]; a price entry by entry, a free one
    /// as one part without an entry). Seen by each of the visitor's allies that did not know it,
    /// or knew it as not emptied before this visit emptied it, not for what the visitor's owner
    /// alone learns (a Corpse, a Lean To, a Magic Spring, a
    /// University: the original's player record or dialog). Told after the
    /// visit's change of the object (a find's emptying), as it stands then; the observation's
    /// [`crate::AdventureObservation::known`] holds it from there. Since E24 L5 (`SRV-STUB-4`
    /// lifted) after the command ([`OwnHeroes::tell_taught`]) to the visitor's owner too, for all
    /// it learned, a University's skills one by one ([`crate::KnownPart::Offered`]). Whether a find
    /// or a Pyramid is emptied is what the player's team's own last visit left (E24 L5b): that
    /// another team empties it later is told to nobody, so a host waits for no such event.
    ObjectKnown {
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// The part.
        part: KnownPart,
    },
    /// A hero took the once-per-hero mark of an object (ADV-TCH-001 to -003, TWN-ONC-001; E24 L5,
    /// `SRV-STUB-4` lifted): the observation's [`crate::OwnHeroView::marks`] holds it from there.
    /// Told after the command that marked it ([`OwnHeroes::tell_taught`]); for a hero that joined
    /// the map or a garrison in the command, one for each mark it holds. Seen by the hero's owner.
    HeroMarked {
        /// The hero.
        hero: HeroId,
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
    },
    /// What the team of a flagged object's new owner sees of it that no other viewer does
    /// (ADV-OWN-003; E24 L5, `SRV-STUB-10` lifted): a mine's production, a freed abandoned mine's
    /// drawn resource among them (MCL-Q48 (a)), and a Shipyard's boat tile. Told just after its
    /// [`Self::ObjectFlagged`]; nothing for an object with neither. Seen by the owner's team.
    ObjectOwned {
        /// The object's type.
        object_type: ObjectTypeId,
        /// Its anchor.
        anchor: Pos,
        /// Its production, the resource and the amount a day ([`crate::ObjectView::production`]).
        production: Option<(ResourceId, u32)>,
        /// Its boat tile ([`crate::ObjectView::boat_tile`]).
        boat_tile: Option<Pos>,
    },
    /// Summon Boat brought an empty boat beside its caster (ADV-SPL-003, E08 T143a; increment
    /// 15's design note §10.1, §16): the boat left its tile, on any level, and lies empty on the
    /// caster's water neighbour, its facing and owner kept. Seen by the players that see heroes on
    /// the tile it left or on the tile it lies on now, as they see empty boats there (ADV-FOG-008;
    /// the caster's owner sees the second); a viewer that sees one of the two only is told that
    /// one only, the other `None` in its projection (the boat goes out of sight, or comes into
    /// it). Named by the boat's type and tiles, never its index, owner or captain (ADR-0016 point
    /// 6). Told after the cast's `SpellCast`.
    BoatSummoned {
        /// The boat's type (appearance only).
        boat: u8,
        /// The tile it left (always given when emitted; `None` in a projection for a viewer that
        /// does not see heroes there).
        from: Option<Pos>,
        /// The water tile it lies on now (likewise).
        to: Option<Pos>,
        /// Its facing, kept, in the original's order of eight directions from up, clockwise.
        facing: u8,
        /// The players that see heroes on the tile it left (the viewer alone, or none, in a
        /// projection).
        seen_from: Viewers,
        /// The players that see heroes on the tile it lies on now (likewise).
        seen_to: Viewers,
    },
    /// Summon Boat found no boat to bring and made one beside its caster (ADV-SPL-003, E08 T143a;
    /// increment 15's design note §10.1: the original's `create_boat` at Advanced or Expert): an
    /// empty boat of type 0 of the caster's owner, facing 2 as the map's boats. Seen by the
    /// caster's owner and the players that see heroes on the tile, as they see empty boats there
    /// (ADV-FOG-008, as [`Self::BoatBuilt`]); never the boat's index or owner.
    BoatCreated {
        /// The water tile.
        tile: Pos,
        /// The boat's type (appearance only).
        boat_type: u8,
    },
    /// Scuttle Boat sank an empty boat (ADV-SPL-004, E08 T143a; increment 15's design note §10.2,
    /// §11.3): it left the map from its tile, its record out of use. Seen by the players that saw
    /// heroes on the tile, as they saw the empty boat there (ADV-FOG-008), before the target's
    /// reveal under `ADV-QUIRK-52` off: a caster that did not see the tile sees it empty in the
    /// command's reveal. Never the boat's index, owner or captain.
    BoatScuttled {
        /// The tile it lay on.
        tile: Pos,
        /// The boat's type (appearance only).
        boat: u8,
    },
    /// View Earth or View Air was cast (ADV-INF-010, ADV-INF-011; E12 T34b, decision 76;
    /// increment 3's design note §48): its caster's owner is shown the world view
    /// ([`AdventureState::world_view`] of the viewer, `effect` and `mastery`). The event names
    /// the view but holds none (the kind is `Copy`): whoever tells it builds the view from the
    /// state after the command, which the cast leaves as the view reads it (it changes only the
    /// caster's spell points). Nothing lasts: no mark, no explored tile. Seen by the caster's
    /// owner alone; told after the cast's `SpellCast`, before its spell points' `HeroChanged`.
    WorldViewed {
        /// The caster.
        hero: HeroId,
        /// [`AdventureSpell::ViewEarth`] or [`AdventureSpell::ViewAir`].
        effect: AdventureSpell,
        /// The mastery it was cast at (0 to 3; 0 and 1 alike).
        mastery: u8,
    },
    /// A hero dug on its tile (TWN-DIG-001, E09 T82; the town epic's design note §149, §153): a
    /// Hole of the type `hole` lies on `at` from now on, an object added in play (none for a part
    /// without a Hole kind), and `found` tells whether the Grail was there. Seen by the players
    /// that see the Hole's tile (ADV-FOG-004, as a placed Hole: every player of the hero's team
    /// among them), `found` by the hero's team alone (`None` in another viewer's projection); the
    /// Grail's place is never told otherwise (decision 284). Told before the find's `HeroChanged`
    /// (the game gives the Grail as it settles the command's outcome) and the hero's
    /// `MovementChanged` (its points 0).
    Dug {
        /// The hero.
        hero: HeroId,
        /// The Hole's type, if the part has one.
        hole: Option<ObjectTypeId>,
        /// The hero's tile, the Hole's anchor.
        at: Pos,
        /// Whether the Grail lay there (always given when emitted; `None` in a projection for a
        /// viewer outside the hero's team).
        found: Option<bool>,
        /// The hero's team, who see `found` (the viewer alone in a projection).
        team: Viewers,
    },
}

/// Why a visit gave nothing ([`AdventureEventKind::NothingGained`]; E08 T115b: a bonus
/// visitable's; since E24 L5 a once-per-hero gift's, ADV-TCH-001 to -003, MCL-Q42 (a), and a
/// Cartographer's whose kind the player bought, ADV-VIS-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NothingWhy {
    /// The hero holds the kind's mark: a once-mark until its next battle, the Magic Well's day
    /// mark, the Stables' week mark with no creature to upgrade; the object's own once-per-hero
    /// mark at a gift (the Learning Stone, the Star Axis, the Library, a School, the Tree of
    /// Knowledge). At a Cartographer the player's: its kind bought.
    Visited,
    /// The hero's spell points are at or above what the object gives: the Magic Well's maximum,
    /// the Spring's twice it.
    Full,
    /// The Magic Spring's entrance is emptied this week.
    Emptied,
    /// The object does not admit the hero (the Library of Enlightenment: its level and Diplomacy
    /// below what it asks, `h3_heroes::library_admits`; ADVEVENT 68), which it does not mark.
    Refused,
}

/// What each hero's owner alone knows of it and the rules derive, before a command, by id, to
/// tell the owners what the command changed: its movement points left, day's maximum and, since E24
/// M6 T9, whether it can still move ([`AdventureEventKind::MovementChanged`]; SRV-Q26 (b)) and since E08 T115a its battle bonuses
/// and timed marks ([`AdventureEventKind::BonusChanged`] and its two marks' events). Taken with
/// [`AdventureState::own_heroes`] before the command, told with [`Self::tell`] after it, for a
/// sink that keeps events (the game's `Sink::RECORDS`: nobody reads what a sink that keeps nothing
/// would be told).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnHeroes {
    /// Each hero's movement points left, day's maximum and whether it can still move, by id.
    movements: Vec<(HeroId, (u32, u32, bool))>,
    /// The heroes' marks' block as it was (a pointer's copy: the block is shared, a write copies).
    marks: Option<Arc<HeldMarks>>,
    /// The heroes' day spells' block as it was (E08 T142a; a pointer's copy as the marks').
    spells: Option<Arc<DaySpellBook>>,
    /// The visits' block as it was (E24 L5; a pointer's copy as the marks').
    visits: Option<Arc<Visits>>,
}

impl AdventureState {
    /// The heroes' movement points left, day's maximums, whether they can still move (ADV-MOV-018,
    /// by `rules` with the game's store of details), battle bonuses and timed marks now, by id
    /// ([`OwnHeroes`]): the heroes on the map's and, since E09 T28a, the towns' garrison heroes'.
    pub fn own_heroes(
        &self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
    ) -> OwnHeroes {
        let mut movements: Vec<(HeroId, (u32, u32, bool))> = self
            .heroes()
            .iter()
            .chain(self.town_heroes().iter().map(|(_, hero)| hero))
            .map(|hero| (hero.id, self.movement_told(rules, hero)))
            .collect();
        if !self.town_heroes().is_empty() {
            // A hero's id is unique (ADR-0003 §9).
            let _ = h3_kernel::order::sort_by_unique_key(&mut movements, |&(id, ..)| id);
        }
        OwnHeroes {
            movements,
            marks: self.held_marks(),
            spells: self.day_spell_book(),
            visits: self.visits_block(),
        }
    }

    /// What [`AdventureEventKind::MovementChanged`] tells of `hero` now: its movement points left,
    /// its day's maximum and whether it can still move.
    fn movement_told(
        &self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        hero: &HeroOnMap,
    ) -> (u32, u32, bool) {
        (hero.movement, hero.max_movement, self.can_move(rules, hero))
    }
}

impl OwnHeroes {
    /// Tells each hero's owner, in hero order, of each of its heroes on the map in `state`, then
    /// (E09 T28a) of each garrison hero in town order: its
    /// movement points, day's maximum and whether it can still move when one differs from these
    /// ([`AdventureEventKind::MovementChanged`]); then the once-marks and the timed marks it
    /// dropped, in mark and type order, its morale and luck no once-mark names when either
    /// changed, and the once-marks and timed marks it gained, in order
    /// ([`AdventureEventKind::OnceMarkChanged`], [`AdventureEventKind::BonusChanged`],
    /// [`AdventureEventKind::TimedMarkChanged`]). A hero that was not on the map then is told its
    /// movement, and its bonuses and marks against none (a hero comes onto the map without them).
    /// A hero that left the map is told nothing: its removal was (ADV-FOG-006: the owner alone;
    /// SRV-Q26 (b)).
    // rule: ADV-FOG-006, ADV-MOV-018
    pub fn tell<S: Sink>(
        &self,
        state: &AdventureState,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        sink: &mut S,
    ) {
        let garrisoned = state.town_heroes().iter().map(|(_, hero)| hero);
        for hero in state.heroes().iter().chain(garrisoned) {
            let before = self
                .movements
                .binary_search_by_key(&hero.id, |&(id, ..)| id)
                .ok()
                .map(|at| self.movements[at].1);
            let now = state.movement_told(rules, hero);
            let seen_by = Viewers::NONE.with(hero.owner);
            let mut emit = |kind| sink.emit(AdventureEvent { kind, seen_by });
            if before != Some(now) {
                let (movement, max_movement, can_move) = now;
                emit(AdventureEventKind::MovementChanged {
                    hero: hero.id,
                    movement,
                    max_movement,
                    can_move,
                });
            }
            // E08 T142a: a hero not on the map then had none (a hero off the map casts nothing).
            let spells = state.day_spells(hero.id);
            if spells_in(self.spells.as_deref(), hero.id) != spells {
                emit(AdventureEventKind::DaySpellsChanged {
                    hero: hero.id,
                    spells,
                });
            }
            // A hero not on the map then held nothing (a hero leaves the map with its marks).
            let (was, is) = (
                marks_in(self.marks.as_deref(), hero.id),
                state.visit_marks(hero.id),
            );
            if was == is {
                continue;
            }
            let (bonuses, timed) = (was.bonuses(), was.timed());
            let (now, now_timed) = (is.bonuses(), is.timed());
            let id = hero.id;
            let once = |bonus, held| AdventureEventKind::OnceMarkChanged {
                hero: id,
                bonus,
                held,
            };
            let marked = |object_type, held| AdventureEventKind::TimedMarkChanged {
                hero: id,
                object_type,
                held,
            };
            for &bonus in missing(&bonuses.once, &now.once) {
                emit(once(bonus, false));
            }
            for &object_type in missing(timed, now_timed) {
                emit(marked(object_type, false));
            }
            if (bonuses.morale, bonuses.luck) != (now.morale, now.luck) {
                emit(AdventureEventKind::BonusChanged {
                    hero: id,
                    morale: now.morale,
                    luck: now.luck,
                });
            }
            for &bonus in missing(&now.once, &bonuses.once) {
                emit(once(bonus, true));
            }
            for &object_type in missing(now_timed, timed) {
                emit(marked(object_type, true));
            }
        }
    }
}

impl OwnHeroes {
    /// Tells the players what the command's visits taught them and marked their heroes with
    /// ([`AdventureEventKind::ObjectKnown`], [`AdventureEventKind::HeroMarked`]; E24 L5), after
    /// [`Self::tell`]: `acting` the players whose turn runs, the visitor's owner among them.
    // rule: ADV-VIS-006, ADV-TCH-001
    pub fn tell_taught<S: Sink>(
        &self,
        state: &AdventureState,
        part: &AdventureRuleset,
        acting: Viewers,
        sink: &mut S,
    ) {
        let stood =
            |hero: HeroId| (self.movements.binary_search_by_key(&hero, |&(id, ..)| id)).is_ok();
        state.tell_taught(self.visits.as_ref(), part, (acting, stood), sink);
    }
}

/// The entries of `from`, in order, that `other` does not hold (both sorted, unique): a once-mark
/// whose amounts differ counts as another entry, so it is told dropped and gained.
fn missing<'a, T: PartialEq>(from: &'a [T], other: &'a [T]) -> impl Iterator<Item = &'a T> {
    from.iter().filter(move |entry| !other.contains(entry))
}

/// Receiver of the adventure context's events.
pub trait Sink {
    /// Whether the sink keeps the events (F5): a sink that drops them (the game's `NoopSink`
    /// through its adapter) spares a move the record of each step's points, which only
    /// [`AdventureEventKind::HeroStepped`] tells.
    const RECORDS: bool = true;

    /// Receives one event.
    fn emit(&mut self, event: AdventureEvent);
}

impl Sink for Vec<AdventureEvent> {
    fn emit(&mut self, event: AdventureEvent) {
        self.push(event);
    }
}

#[cfg(test)]
mod tests;
