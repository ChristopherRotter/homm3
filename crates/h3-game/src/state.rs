//! The whole game's state (ADR-0017, E08 T6b): the players with their RNG streams, the day's
//! schedule of turn groups, the calendar, the game's own stream, the treasuries (T13), the pending
//! decisions (T14b; battles since T19a, `state/battle.rs`; level-ups since T30,
//! `state/levels.rs`; meetings and army dialogs since T51b, managed in `state/manage.rs`; the hire
//! dialogs since T95b, `state/hire.rs`) and the contexts' states (the
//! adventure; a battle lives in its decision). Built from a validated
//! [`GameSetup`]; the steps only the game triggers (the start of a day, the start of a turn) are
//! infallible, and commands go through [`crate::apply`].

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_adventure::{
    AdventureOutcome, AdventureState, AltarVisit, ArmyRef, ArmySlot, Choice, ChoiceKind, Drowned,
    Exchange, Garrison, HeroGains, HillFortVisit, HireDialog, HireSource, HireTarget, MarketPlace,
    MarketVisit, Meeting, Mission, ObjectTypeId, Offer, OfferKind, Pick, Pos, ServiceVisit,
    TavernVisit, TownReveal, UniversityPlace, UniversityVisit, Viewers, WalkPlan, Weekday,
};
use h3_content::{HeroTypeId, ResourceId, SkillId};
use h3_contracts::{ArmyStack, HeroId, HeroSex, PlayerId, TownId};
use h3_heroes::{
    ArtifactInstance, ArtifactPlace, HeroChange, HeroDetails, LevelUp, OfferLevels, Offers,
    SlotState, apply_change, check_change, gained_experience, meeting_spells, university_slot,
};
use h3_kernel::hash::hash_of;
use h3_kernel::{CanonicalHash, Rng, StateHasher, StreamId};
use h3_towns::{Towns, WeekKind};

use crate::command::{
    Actor, AdventureSink, Answer, Consent, GameCommandError, GameEvent, HireAnswer, Sink,
    TavernAnswer, UniversityAnswer,
};
use crate::conditions::Conditions;
use crate::end::{Defeat, Ended};
use crate::looks::{Biographies, HeroLooks};
use crate::observe::LevelUpView;
use crate::town::{self, HeroPool};
use crate::treasury::Treasuries;
use crate::{
    Bonus, BonusArtifact, GAME_STATE_HASH_VERSION, GameRuleset, GameSetup, GameSetupError,
    Handicap, Loss, TimedEventSetup, Victory, start,
};
pub(crate) use goals::Moment;
pub(crate) use levels::Progression;
use rests::{Held, Rest};

mod altar;
mod battle;
mod cast;
mod day;
mod end;
mod goals;
mod hill_fort;
mod hire;
pub(crate) mod income;
mod levels;
mod manage;
mod market;
mod prison;
mod quick;
mod rests;
pub(crate) mod score;
mod specialty;
mod trade;
mod walk;
pub(crate) mod world;

pub use battle::OpenBattle;
#[cfg(test)]
pub(crate) use battle::{raised_count, seen_by};
pub use cast::BookSpell;
pub use day::MonthKind;
use day::Names;
pub use trade::Trade;

/// A player of a running game.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PlayerState {
    /// Its colour (0 red to 7 pink).
    colour: u8,
    /// Whether it counts as human (GAM-BAT-010, E08 T54; [`crate::PlayerSetup::human`]).
    human: bool,
    /// Its team (GAM-TEM-001, E10 T3a; [`crate::PlayerSetup::team`]), fixed for the game.
    team: u8,
    /// Its stream: randomness its commands cause draws only from it (ADR-0017 point 4).
    rng: Rng,
    /// Whether its turn is running: its group's turn has started and it has not ended its turn.
    acting: bool,
    /// Its defeat, once a check found it (GAM-END-003; E10 T4, design note §8): it acts no more
    /// and is in no loop over the players.
    defeated: Option<Defeat>,
    /// The turns its heroes have left to take a town (GAM-END-002; the original's record +0x3D,
    /// `None` for its −1): set to 7 by the check that finds heroes and no town, lowered at each
    /// of its turn ends, cleared by a town. Its owner's alone in the observation.
    days_without_town: Option<u8>,
    /// Its handicap (GAM-HCP-001; E10 T15a, [`crate::PlayerSetup::handicap`]), fixed for the game:
    /// the day's income reads it (T15b). Public.
    handicap: Handicap,
    /// Its starting bonus as given (E10 T15a, increment 3's design note §46): none without a
    /// choice. Public; the artifact it gave its owner's alone ([`GameState::bonus_artifact`]).
    bonus: Option<Bonus>,
    /// Its Quick Combat setting (GAM-BAT-017; E24 M8 T6c, design-m8 §8.39: the original's player
    /// record +0xE4, a network player's copy of the system options' setting): off at the start,
    /// set by its own [`crate::GameCommand::QuickCombat`] at any time while the game runs; a
    /// battle from the map whose every human side's player has it on is hidden. Its owner's
    /// alone in the observation.
    quick_combat: bool,
}

/// A pending decision (ADR-0017 point 6, GAM-DEC-001; E08 T14b): what its owners must answer
/// before anything else. Increment 2's are offers (ADV-VIS-001, ADV-VIS-004), increment 3's the
/// wandering monsters' too (ADV-MON-008, E08 T20b1); since E08 T19a a battle, owned by the
/// players of its sides, who play it; since E08 T30 a level-up with two offers (GAM-DEC-002);
/// since E08 T51b a meeting (GAM-DEC-003) and an army dialog (GAM-DEC-004), during which its
/// owner also manages the heroes (and the group) it holds together (GAM-MAN-001); since E08 T63a
/// a choice (GAM-DEC-005) and a University (GAM-DEC-006); since E08 T95b a hire dialog
/// (GAM-DEC-008); since E08 T114a2 a map garrison's exchange (GAM-DEC-009), during which its owner
/// manages the hero's army and the garrison's; since E09 T39a a map Tavern (GAM-DEC-010); since
/// E08 T133b a market (GAM-DEC-011); since E08 T134a an Altar of Sacrifice (GAM-DEC-012); since
/// E08 T134b1 a Hill Fort (GAM-DEC-013); since F5 a walk in progress (GAM-DEC-014).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Decision {
    /// An offer, answered by its owner.
    Offer {
        /// The player who answers it.
        owner: PlayerId,
        /// The offer.
        offer: Offer,
    },
    /// A battle (GAM-BAT-001), shared between forks and copied on its first write.
    Battle(Arc<OpenBattle>),
    /// A level-up with two offers (GAM-DEC-002, E08 T30), answered by the hero's owner.
    LevelUp {
        /// The hero's owner, who answers it.
        owner: PlayerId,
        /// The level drawn when the decision opened (GAM-HER-002) as its owner sees it: the
        /// hero, the new level, the primary skill, the two offers.
        view: LevelUpView,
        /// The offers' levels after the level (HER-LVL-004), whatever the answer.
        offered: OfferLevels,
    },
    /// A meeting of two heroes of one player (GAM-DEC-003, E08 T51b), closed by its owner's
    /// `Close`.
    Meeting {
        /// The heroes' owner, who closes it.
        owner: PlayerId,
        /// The visitor, then the visited hero.
        heroes: [HeroId; 2],
        /// In a network game's meeting of two humans' heroes (GAM-TEM-005, E24 M6 T9; the module
        /// `trade`), whether the visited hero's owner acts, else the visitor's; none for every
        /// other meeting.
        trade: Option<bool>,
    },
    /// An army dialog (GAM-DEC-004, E08 T51b): the group of an accepted join its hero's army had
    /// no room for, held as a small army without a hero (the original's local army) until its
    /// owner's `Close`, which loses what is left in it; since E08 T84a an own mine's Leave Guards
    /// dialog (GAM-DEC-004 amended, ADV-MIN-002), its group the mine's guards, which the `Close`
    /// keeps on the mine.
    ArmyDialog {
        /// The hero's owner, who closes it.
        owner: PlayerId,
        /// The hero the group joined, or the visiting hero on the mine's entrance.
        hero: HeroId,
        /// The group by slot: at a join's opening one stack in slot 0; a mine's guards.
        group: Vec<ArmyStack>,
        /// What holds the group: a join's, lost at the close, or a mine's guards.
        holder: Holder,
    },
    /// A visit's choice (GAM-DEC-005, E08 T63a): a treasure chest's, the Arena's or a School's,
    /// answered by its owner with the kind's answer.
    Choice {
        /// The hero's owner, who answers it.
        owner: PlayerId,
        /// The choice.
        choice: Choice,
    },
    /// A University (GAM-DEC-006, E08 T63a), open until its owner leaves it: each purchase keeps
    /// it open.
    University {
        /// The hero's owner, who answers it.
        owner: PlayerId,
        /// The University: the hero, the object, its skills and their price.
        visit: UniversityVisit,
    },
    /// A hire dialog (GAM-DEC-008, E08 T95b; the original's `H3RecruitMgr`), open until its
    /// owner closes it or buys a single creature's: the names only, its creatures and counts read
    /// from the adventure at each view and purchase.
    Hire {
        /// The hero's owner, who answers it.
        owner: PlayerId,
        /// The dialog: the army the creatures join and their source.
        dialog: HireDialog,
    },
    /// A map garrison's exchange (GAM-DEC-009, ADV-GAR-003; E08 T114a2, increment 12's design
    /// note §13; the original's `garrison_exchange_dialog` 0x5D1130), closed by its owner's
    /// `Close`: the visiting hero and the garrison, whose armies its owner's army commands name
    /// together meanwhile (`Together::Exchange`), changed at once by the one owner rule; the close
    /// only closes.
    Exchange {
        /// The hero's owner, who closes it.
        owner: PlayerId,
        /// The hero and the garrison.
        exchange: Exchange,
    },
    /// A map Tavern's decision (GAM-DEC-010, ADV-VIS-007; E09 T39a, the town epic's design note
    /// §66; the original's tavern dialog, `map_tavern_visit` 0x5D7E90), answered by its owner with
    /// a hire of one of its tavern heroes, which closes it, or its `Close`.
    Tavern {
        /// The visitor's owner, who answers it.
        owner: PlayerId,
        /// The visit: the hero, the Tavern and its visitable tile.
        visit: TavernVisit,
    },
    /// A market's decision (GAM-DEC-011, ADV-MKT-001; E08 T133b, increment 14's design note §13;
    /// the original's market dialog), open until its owner leaves it: every other answer keeps
    /// it open (the original's window stays open for more trades). The names only: its screens,
    /// rates and stock are read from the adventure at each view and answer.
    Market {
        /// The visitor's owner, who answers it.
        owner: PlayerId,
        /// The visit: the hero and the market.
        visit: MarketVisit,
    },
    /// An Altar of Sacrifice's decision (GAM-DEC-012, ADV-ALT-001; E08 T134a, increment 14's
    /// design note §14; the original's altar dialog), open until its owner leaves it or a
    /// sacrifice's levels open a level-up, before which it closes and after which its visit
    /// returns (GAM-DEC-007's `Rest::Visit`, decision 371). The names only: its screens, the
    /// hero's artifacts and army are read at each view and answer.
    Altar {
        /// The visitor's owner, who answers it.
        owner: PlayerId,
        /// The visit: the hero and the Altar.
        visit: AltarVisit,
    },
    /// A Hill Fort's decision (GAM-DEC-013, ADV-HFT-001; E08 T134b1, increment 14's design note
    /// §15; the original's Hill Fort dialog), open until its owner leaves it. The names only: its
    /// rows (the hero's army, the upgrades, the prices) and their states (the treasury) are read
    /// at each view and answer.
    HillFort {
        /// The visitor's owner, who answers it.
        owner: PlayerId,
        /// The visit: the hero and the Hill Fort.
        visit: HillFortVisit,
    },
    /// A walk in progress (GAM-DEC-014; F5, ADR-0017 point 13, `state/walk.rs`): a `Walk`'s
    /// plan after its first steps, which the host steps on (`SystemCommand::Step`, GAM-SYS-004)
    /// and its owner may stop (`Answer::Stop`, its only answer). Shared by forks, as the list.
    Walk {
        /// The hero's owner, who may stop it.
        owner: PlayerId,
        /// The plan, made at the walk's command.
        walk: Arc<WalkPlan>,
        /// The steps taken (at least one; fewer than the plan's, or all with a visit from beside due,
        /// `WalkPlan::ends_by_a_step`).
        taken: usize,
    },
}

/// What holds an army dialog's group (GAM-DEC-004 amended; E08 T84a): a join's (or a reward
/// record's) group without room, lost at the close, or the guards of the mine at an object index,
/// kept on it at the close (the Leave Guards dialog, ADV-MIN-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Holder {
    /// A group without room in its hero's army (ADV-ARM-007).
    Join,
    /// The mine at this object index.
    Mine(usize),
}

/// The object index of an exchange's map garrison (`Exchange::garrison`, E08 T114a2): past
/// the objects when it does not fit a `usize`, so it names none.
pub(crate) fn object_index(garrison: u32) -> usize {
    usize::try_from(garrison).unwrap_or(usize::MAX)
}

/// The drawn level of a level-up decision: `view`'s level with its two offers and `offered`.
const fn drawn(view: &LevelUpView, offered: OfferLevels) -> LevelUp {
    let [first, second] = view.offers;
    LevelUp {
        level: view.level,
        primary: view.primary,
        offers: Offers::Two(first, second),
        offered,
    }
}

/// The pick `answer` makes of `choice` (GAM-DEC-005, E08 T63a), if it is the choice's kind: a
/// chest's for a treasure chest, the Arena's for a choice of two skills that cannot be left, a
/// School's for one that can (ADR-0017 point 6).
const fn pick_of(choice: &Choice, answer: Answer) -> Option<Pick> {
    match (&choice.kind, answer) {
        (ChoiceKind::Chest { .. }, Answer::Chest(chest)) => Some(chest.pick()),
        (ChoiceKind::Primary { leave: false, .. }, Answer::Arena(arena)) => Some(arena.pick()),
        (ChoiceKind::Primary { leave: true, .. }, Answer::School(school)) => Some(school.pick()),
        _ => None,
    }
}

impl Decision {
    /// Whether `player` owns the decision.
    fn owned_by(&self, player: PlayerId) -> bool {
        match self {
            Self::Offer { owner, .. }
            | Self::LevelUp { owner, .. }
            | Self::Meeting { owner, .. }
            | Self::ArmyDialog { owner, .. }
            | Self::Choice { owner, .. }
            | Self::University { owner, .. }
            | Self::Hire { owner, .. }
            | Self::Exchange { owner, .. }
            | Self::Tavern { owner, .. }
            | Self::Market { owner, .. }
            | Self::Altar { owner, .. }
            | Self::HillFort { owner, .. }
            | Self::Walk { owner, .. } => *owner == player,
            Self::Battle(battle) => battle.owners().contains(&Some(player)),
        }
    }

    /// The battle, if the decision is one.
    fn battle(&self) -> Option<&Arc<OpenBattle>> {
        match self {
            Self::Battle(battle) => Some(battle),
            _ => None,
        }
    }

    /// The battle, if the decision is one, to write.
    fn battle_mut(&mut self) -> Option<&mut Arc<OpenBattle>> {
        match self {
            Self::Battle(battle) => Some(battle),
            _ => None,
        }
    }

    /// What the decision holds together for its owner's management commands, if it is a
    /// meeting, an army dialog (GAM-DEC-003, GAM-DEC-004; E08 T51b) or an exchange (GAM-DEC-009,
    /// E08 T114a2).
    const fn together(&self) -> Option<Together> {
        match self {
            Self::Meeting { heroes, .. } => Some(Together::Meeting(*heroes)),
            Self::ArmyDialog { hero, .. } => Some(Together::Dialog(*hero)),
            Self::Exchange { exchange, .. } => Some(Together::Exchange {
                hero: exchange.hero,
                garrison: exchange.garrison,
            }),
            _ => None,
        }
    }
}

/// What a player's management commands may name together (ADR-0017 point 6, GAM-MAN-001; E08
/// T51b): nothing without an open decision, a meeting's two heroes, an army dialog's hero and its
/// group, or since E08 T114a2 an exchange's hero and stationary army; one hero of the player's
/// always (since E24 M6 T9 beside each of them too).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Together {
    /// No decision open: each command names one hero.
    Alone,
    /// An open meeting's two heroes (GAM-DEC-003), the visitor first.
    Meeting([HeroId; 2]),
    /// An open army dialog's hero, with its group (GAM-DEC-004).
    Dialog(HeroId),
    /// An open exchange's hero with the stationary army it exchanges with (GAM-DEC-009, E08
    /// T114a2; increment 12's design note §13): a map garrison's, which its commands name as
    /// `ArmyRef::MapGarrison` (E12 T44). A town's bars meet outside any decision instead (E09 T28a:
    /// `Together::Alone`, `GameState::admits_army`).
    Exchange {
        /// The visiting hero.
        hero: HeroId,
        /// The map garrison's object index, handed to the adventure by [`GameState::beside`].
        garrison: u32,
    },
}

/// The state of a whole game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState {
    /// The master seed (ADR-0017 point 5: server-only, never in an observation).
    seed: u64,
    players: Vec<PlayerState>,
    /// The players' resources (GAM-RES-001, E08 T13), by player id.
    treasuries: Treasuries,
    /// The open decisions in opening order (GAM-DEC-001, E08 T14b); a player has at most one in
    /// sequential play (no command but its answer runs while it is open; a battle's owners both
    /// have it). None while no decision is
    /// open, never an empty list (equal content compares equal), and shared by forks: a fork
    /// costs nothing more without a decision and a reference count with one (`bench-check`; a
    /// list per fork, or one per player, cost the XL fork benchmark 3 to 4 %).
    decisions: Option<Arc<[Decision]>>,
    /// The rests (GAM-DEC-007, E08 T63b): what visits still owe their heroes, each held until its
    /// owner has no open decision, in holding order (the last held runs first, so a visit's own
    /// rests come before the rests of the visit it is part of). After every command each held
    /// rest's owner has an open decision ([`crate::apply`] runs the others), so a turn never ends
    /// with one; never seen by a player but through the decisions it leads to.
    rests: Vec<Held>,
    /// The day's schedule: turn groups in order, each the players who act together
    /// (ADR-0017 point 3). Sequential play, the only schedule of increment 1, is one player per
    /// group in player order.
    groups: Vec<Vec<PlayerId>>,
    /// The group whose turn is running.
    group: usize,
    /// The day, from 1.
    day: u32,
    /// The month's kind (GAM-CAL-003, E08 T85b): drawn on each month's first day after the
    /// first; a normal one until then.
    month: MonthKind,
    /// The week's kind (TWN-GRO-002, E09 T26a2; design note `E09-design.md` §42): drawn on each
    /// week's first day after the first from the towns' stream; a normal one until then. Public,
    /// as the month's.
    week: WeekKind,
    /// The names of a normal month and a normal week (GAM-CAL-005; E24 L5): public, as the kinds.
    /// One byte, where the RoE flag stood before it went to [`Progression`]: a byte more grows the
    /// state (the `fork-*` benches).
    names: Names,
    /// The map's timed events, since E09 T18c the towns' events' facts and since E10 T10a2 the
    /// scenario's settled conditions with their latches ([`Calendar`]): shared by forks, copied
    /// on a latch's write (the rest static); none for a map with none of them (the standard
    /// victory and loss), so a fork of one counts no reference
    /// (`bench-check`, fork-sea-xl-144: the month and this block cost a fork 15 Ir, +0.4 %; an
    /// `Arc` always, 19 Ir; E09 T18c: one block with the towns' events' facts, a thin pointer, 3 Ir
    /// a fork less than the timed events' slice alone, where a block of its own cost 13 Ir more).
    calendar: Option<Arc<Calendar>>,
    /// The game's own stream (the day advance; ADR-0017 point 4).
    rng: Rng,
    /// The towns' stream (`StreamId::TOWNS`, E09 T26a2; ADR-0017 point 4, E09 decision 75): the
    /// week's kind (TWN-GRO-002), so that a town's draw never moves the game's stream.
    towns_rng: Rng,
    /// The taverns' stream (`StreamId::TAVERNS`, E09 T37a; decision 115, design note §63): the
    /// taverns' fills (TWN-TAV-002), so that no other stream's draw moves.
    taverns_rng: Rng,
    /// The store of heroes (GAM-HER-001, E08 T18b): every hero's details by id, each shared
    /// between forks and copied on its first write (ADR-0017 point 1). The list too is shared, so
    /// a fork costs one reference count (`bench-check`: a list per fork cost the XL fork
    /// benchmark about 10 %); a write copies the list of references and the one hero.
    heroes: Arc<Vec<Arc<HeroDetails>>>,
    /// The hero pool (TWN-SET-005, E09 T7b1; ADR-0017's E09 paragraph): per core hero type
    /// whether it is free, taken, offered or out, the colours that may take it and since E09 T37a
    /// its record and away record, per player its faction and its two tavern heroes (design note
    /// §61). Shared by forks and copied on a write (a hero that leaves the map, a fill, a turn
    /// start that changes a tavern hero's points, a clear of a set mark).
    pool: Arc<HeroPool>,
    /// The store of towns (ADR-0028 point 4, E09 T7b2a; design note §14): every town's record and
    /// static part by `TownId`, as the build made them (TWN-SET-002 to -004). Shared by forks (a
    /// fork of a map with towns counts one reference, of one without none) and copied on a write.
    towns: Towns,
    /// What the heroes' levels read that never changes after the build (E08 T29): the scenario's
    /// level limit and banned skills, each hero's level seed (GAM-HER-002; server-only, ADR-0017
    /// point 5). Shared by forks.
    progression: Arc<Progression>,
    adventure: AdventureState,
    /// The game's result, once a check ended it (GAM-END-007; E10 T4, design note §8, §13): every
    /// command is refused from then on.
    result: Option<Ended>,
    /// Whether a player was human at the build (GAM-END-005; E10 T4, design note §12): a game
    /// built with none never ends for want of a human, it plays to one team (`state/end.rs`'s
    /// agent's call). The build's, so that a hand-over's cleared flag (GAM-END-008) leaves it.
    human_at_build: bool,
    /// What the host made of the game, by its bits in the state hash: [`ENDLESS`] and
    /// [`NETWORKED`]. One byte for both: the state's padding holds it and `grail_finder`, a byte
    /// more grew the state (the `fork-*` benches, +2.1 %; E24 M6 T9).
    switches: u8,
    /// The player whose human dug the Grail up last (GAM-SCO-001; E10 T10c, increment 2's design
    /// note §32), [`NO_GRAIL_FINDER`] for none: the original's `grail_finder` 0x69950C (−1 none),
    /// set by a human current player's dig (0x40EFF3), the score's + 25. A byte, not an
    /// `Option<PlayerId>`: the state's padding holds it, where two bytes grew `GameState` from
    /// 600 to 608 (the adventure lane's `TRAPS.md`, a field on `GameState`). Set by the dig
    /// since E09 T82 ([`GameState::grail_finder`], TWN-DIG-001).
    grail_finder: u8,
}

/// The fixtures' switch (E10 decision 26, [`GameState::endless`]): no check defeats a player or
/// ends the game.
const ENDLESS: u8 = 1;
/// A network game with allies ([`GameState::networked`], GAM-TEM-005; E24 M6 T9): a meeting of two
/// humans' heroes is a trade.
const NETWORKED: u8 = 1 << 2;

/// [`GameState`]'s `grail_finder` when nobody dug the Grail up (the original's −1).
const NO_GRAIL_FINDER: u8 = u8::MAX;

impl GameState {
    /// Builds a game from its setup and master seed: the setup's checks
    /// ([`GameSetup::validate`]), the hero pool (TWN-SET-005), its random placeholders resolved
    /// from the setup stream (first, step 1, the players' random faction choices, TWN-SET-001;
    /// step 2, the random heroes' types, TWN-SET-008, E09 T7b1, then the random towns' factions in
    /// `TownId` order, TWN-SET-002, E09 T7b2a; step 3, each main town's hero's type in player
    /// order, TWN-SET-009, E09 T7b2b, its hero after the setup's heroes; step 4, each town's
    /// garrison and buildings in `TownId` order, TWN-SET-004, TWN-SET-003; then the starting
    /// armies, GAM-SET-001, each
    /// default experience, GAM-HER-001, since E09 T37b each hero's own customisations over its
    /// type's map-wide entry and the customised types' records after the build's heroes, the map
    /// objects' contents, ADR-0016 point 4, then each
    /// hero's level seed in hero id order (the records' too), GAM-HER-002;
    /// last of the stream's draws, so the earlier ones do not depend on the heroes' levels), the
    /// Shipyards of the towns without a spot forbidden (TWN-SET-011, E09 T18a, once the adventure
    /// built the static map), the store of towns (E09 T7b2a) with each town's garrison written
    /// into the adventure, the
    /// levels at load of each hero with a custom experience in hero id order (GAM-SET-002: its
    /// levels' draws from the setup stream in `strict-fixed`), then each owned town's Portal of
    /// Summoning that the setup built, in `TownId` order (TWN-GRO-007, E09 T26b), then (E10
    /// T15a) each player's start in the setup's order: its seat's row, its starting bonus drawn
    /// and given, its handicap's cut (GAM-RES-002, GAM-BON-001 to -004, GAM-HCP-001; `start.rs`),
    /// then the Artifact Merchants' stock (TWN-STK-001, E09 T57), the Grail's place (TWN-GRL-001,
    /// E09 T80b), each unnamed town's name (TWN-NAM-001, E09 T88, in `TownId` order) and the quests'
    /// text variants with the seers' names (ADV-QST-014, E24 L9: the setup stream's last draws,
    /// none on a map without quest objects), the
    /// adventure's start of the game
    /// after them (the towns' sea points first, TWN-LHT-001, E09 T68c; the heroes' day's points
    /// and reveals from their details, E08 T40; each owned town's reveal by its own radius,
    /// TWN-CAP-001), then (E09 T48a) the heroes of each main town
    /// that generates its hero learning its guild's spells (TWN-GLD-005, TD-10), (E10 T10a2) the
    /// scenario's conditions settled on the built map (GAM-VIC-001, -002: [`Self::victory`],
    /// [`Self::loss`]; the victory's artifact kept out of the draws above, GAM-VIC-016), a stream
    /// and the treasuries of those starts (GAM-RES-002), sequential
    /// play (GAM-TRN-001) on day 1 (GAM-CAL-001), day 1's start-of-day step and the first group's
    /// turn started, so the first day starts as every later one (ADR-0017 point 3). Since E24 M6
    /// T6c1a the game's first rumour after the start's tavern fill, from the rumours' own stream
    /// (GAM-RUM-001).
    ///
    /// # Errors
    ///
    /// The first [`GameSetupError`] found, in the order of [`GameSetup::validate`].
    pub fn new(rules: &GameRuleset, setup: &GameSetup, seed: u64) -> Result<Self, GameSetupError> {
        // rule: GAM-RES-002
        let row = rules
            .adventure()
            .starting_resources()
            .get(usize::from(setup.difficulty))
            .ok_or(GameSetupError::Difficulty(setup.difficulty))?;
        let mut draws = Rng::for_stream(seed, StreamId::SETUP);
        // E09 T7b2b: the main towns' heroes follow the setup's (TWN-SET-009); E09 T37b: the
        // customised types' records follow them, each store hero's customisations as built.
        let (part, mut heroes, mut pool, mut towns, customs) =
            setup.adventure_setup(rules, &mut draws)?;
        let mut adventure = AdventureState::new(rules.core(), rules.adventure(), &part, &mut draws)
            .map_err(GameSetupError::Adventure)?;
        // E09 T18a: the Shipyards without water, the spots fixed by the static map (TWN-SET-011).
        town::without_water(&mut towns, adventure.map(), rules);
        // rule: TWN-GLD-002
        // E09 T47a2: every town's guild and Aurora set, the towns' stream's first draws (E09
        // decision 179), before any week draws from it.
        let mut towns_rng = Rng::for_stream(seed, StreamId::TOWNS);
        town::draw_guilds(setup, rules, &mut towns, &mut towns_rng);
        // rule: TWN-CAP-001
        let reveals: Vec<TownReveal> = towns
            .iter()
            .map(|(town, _)| town::adventure_reveal(town, rules))
            .collect();
        // Step 4 builds `MAX_TOWNS` towns at most (`town::build_towns`), so the store is never
        // refused here (the adventure refused a map with more, `SetupError::Towns`). Each town
        // counts the town part's creature indexes (E09 T91d1).
        let mut towns = Towns::new(towns, rules.towns().indexes()).unwrap_or_default();
        // rule: GAM-HER-006
        // E24 M6 T3a: each hero's own look by id, the disposed heroes' by type, as the map gives.
        let looks = HeroLooks {
            types: setup
                .hero_looks
                .iter()
                .filter(|(_, look)| !look.is_empty())
                .cloned()
                .collect(),
            heroes: customs
                .iter()
                .zip(0..=u16::MAX)
                .filter(|(custom, _)| !custom.look.is_empty())
                .map(|(custom, index)| (HeroId::new(index), custom.look.clone()))
                .collect(),
        };
        // rule: GAM-HER-008
        let biographies = Biographies {
            types: setup.biographies.clone(),
            heroes: (customs.iter().zip(0..=u16::MAX))
                .filter_map(|(custom, index)| {
                    let own = custom.biography.clone();
                    own.map(|text| (HeroId::new(index), text))
                })
                .collect(),
        };
        let mut progression = Progression::new(
            (setup.level_limit, setup.roe),
            &setup.banned_skills,
            (customs.iter().map(|custom| custom.sex).collect(), looks),
            biographies,
            &mut draws,
        );
        let shares = adventure.map().terrain_shares();
        for ((details, custom), index) in heroes.iter_mut().zip(&customs).zip(0..=u16::MAX) {
            if let Some(experience) = custom.experience {
                let hero = (HeroId::new(index), details);
                progression.levels_at_load(rules.core(), hero, experience, shares, &mut draws);
            }
        }
        // rule: TWN-GRO-007
        // E09 T26b: the Portals of Summoning the setup built, after every other placeholder.
        town::portal::at_setup(&adventure, &mut towns, rules, &mut draws);
        // E10 T15a (increment 3's design note §41): each player's row, bonus and handicap, the
        // bonus's draws before the merchants' (GAM-BON-004: their picker sees its artifact given).
        let started = start::run(
            rules,
            setup,
            row,
            &mut start::Built {
                part: &part,
                heroes: &mut heroes,
                pool: &mut pool,
                adventure: &mut adventure,
            },
            &mut draws,
        );
        progression.give(started.gifts, started.first);
        // rule: TWN-STK-001
        // E09 T57: the Artifact Merchants' stock, the setup stream's draws after every other.
        town::merchants::at_setup(&mut adventure, rules, &mut draws);
        // rule: TWN-GRL-001
        // E09 T80b (the town epic's design note §148): the Grail's place, the setup stream's draws
        // after every earlier one, so that none moves.
        adventure.place_grail(rules.adventure(), part.map.grail, &mut draws);
        // rule: TWN-NAM-001
        // E09 T88 (the town epic's design note §162): each unnamed town's name, after the Grail's
        // place, in `TownId` order.
        towns.draw_names(rules.towns(), &mut draws);
        // rule: ADV-QST-014
        // E24 L9: the quests' text variants and the seers' names, the setup stream's last draws,
        // after the towns' names, with the heroes their missions name by a look of their own.
        let named = |mission: &Mission| progression.looks().named(&heroes, mission);
        adventure.draw_quest_words(rules.adventure(), named, &mut draws);
        let heroes: Arc<Vec<Arc<HeroDetails>>> =
            Arc::new(heroes.into_iter().map(Arc::new).collect());
        // ADR-0017 point 1 (E08 T40): the adventure's start of the game after the levels at
        // load, then day 1's start-of-day step (ADV-MOV-002, ADV-FOG-003). Since E09 T8a1 each
        // town's radius by `TownId` (ADV-OWN-002), since E09 T7b2a its own (TWN-CAP-001), since
        // E09 T8a2 every tile of every level for a reveal of all.
        // rule: TWN-LHT-001
        // E09 T68c: the towns' sea points before the start, whose heroes in boats take them.
        town::lighthouse::set_sea_points(&mut adventure, &towns, rules);
        adventure.start_game(rules.core(), rules.adventure(), &heroes, &reveals);
        adventure.start_day(rules.core(), rules.adventure(), &heroes);
        let players: Vec<PlayerState> = setup
            .players
            .iter()
            .zip(0..=u8::MAX)
            .zip(&started.bonuses)
            .map(|((player, index), &bonus)| PlayerState {
                colour: player.colour,
                human: player.human,
                team: player.team,
                rng: Rng::for_stream(seed, StreamId::player(index)),
                acting: false,
                defeated: None,
                days_without_town: None,
                handicap: player.handicap,
                bonus,
                quick_combat: false,
            })
            .collect();
        // rule: GAM-VIC-001, GAM-VIC-002
        // E10 T10a2: the scenario's conditions settled once the heroes are placed and drawn, on
        // the towns' owners as built (the original's `victory_standard_set` 0x4BF780 with 1).
        let conditions = Conditions::settle(setup, &adventure);
        // rule: GAM-TRN-001
        let groups = (0..=u8::MAX)
            .take(players.len())
            .map(|index| alloc::vec![PlayerId::new(index)])
            .collect();
        let mut state = Self {
            seed,
            treasuries: Treasuries::from_rows(rules.core().resources().len(), &started.treasuries),
            decisions: None,
            rests: Vec::new(),
            players,
            groups,
            group: 0,
            day: 1,
            month: MonthKind::Normal,
            week: WeekKind::Normal,
            names: Names::default(),
            calendar: Calendar::new(setup, &towns, conditions),
            rng: Rng::for_stream(seed, StreamId::GAME),
            towns_rng,
            taverns_rng: Rng::for_stream(seed, StreamId::TAVERNS),
            heroes,
            pool: Arc::new(pool),
            towns,
            progression: Arc::new(progression),
            adventure,
            result: None,
            human_at_build: setup.players.iter().any(|player| player.human),
            switches: 0,
            grail_finder: NO_GRAIL_FINDER,
        };
        // rule: TWN-GLD-005
        // E09 T48a: the main towns' heroes learn their guilds' spells (TD-10), drawing nothing.
        town::guild::at_start(&mut state, rules, setup);
        // E09 T37a: the start's fill (TWN-TAV-002), each `Random` choice no start read drawn at
        // it (TWN-SET-001; design note §61).
        let undrawn: Vec<Option<town::FactionSet>> = setup
            .players
            .iter()
            .map(|player| match player.start.choice {
                Some(town::FactionChoice::Random) => Some(player.start.factions),
                _ => None,
            })
            .collect();
        town::tavern::at_start(&mut state, rules, &undrawn);
        // E24 M6 T6c1a: the game's first rumour, from its own stream (GAM-RUM-001).
        crate::rumour::at_start(&mut state, rules, setup, seed);
        let mut start = StartSink(Vec::new());
        // Only a timed or a town event fires into it, so a map with one has a calendar. E24 M7 R6:
        // its heroes' movement and marks before it, as a command's (`command::told`).
        let own = (state.calendar.is_some()).then(|| {
            let with = (rules.core(), rules.adventure(), state.heroes());
            state.adventure.own_heroes(with)
        });
        // rule: GAM-END-006
        // E10 T4: the game's first turn runs no check (A-57, `ADV-QUIRK-61`: the original's
        // `play_run` 0x4EFC58 runs the first day's events, not `player_turn_start`).
        state.start_group(rules, &mut start, false);
        // E24 M7 R6: what the visits of the events' buildings gave its heroes that no event of
        // theirs tells (the Stables' points and week mark), told last as after a command.
        if let Some(own) = own.filter(|_| !start.0.is_empty()) {
            let with = (rules.core(), rules.adventure(), state.heroes());
            own.tell(&state.adventure, with, &mut AdventureSink(&mut start));
            let (part, acting) = (rules.adventure(), state.acting());
            own.tell_taught(
                &state.adventure,
                part,
                acting,
                &mut AdventureSink(&mut start),
            );
        }
        // Not shared yet.
        if let Some(calendar) = state.calendar.as_mut().and_then(Arc::get_mut) {
            calendar.start_events = start.0;
        }
        Ok(state)
    }

    /// What the first group's turn start told inside the build (E09 T92a, MCL-Q311 (a); the town
    /// epic's design note §30): day 1's events of its players, whose turn starts there with no
    /// sink, whole and in the order they fired, as a later turn start's sink receives them (the
    /// treasury's changes, [`GameEvent::TimedEventFired`] and [`GameEvent::TownEventFired`], each
    /// town event's [`GameEvent::TownBuilt`] with the views and visits it told, its creatures
    /// added with the views; since E24 M7 R6 last what they changed of the players' own heroes'
    /// movement and marks, as after a command: the Stables' week mark), but
    /// [`GameEvent::TurnStarted`], which the turn under way tells; none on a map whose
    /// day 1 fires nothing. Unprojected, as a command's events: a server tells each viewer its
    /// projection ([`crate::project`], `docs/06-security.md`) once, after its first snapshot,
    /// which shows what they made; no rule reads them.
    pub fn start_events(&self) -> &[GameEvent] {
        self.calendar.as_deref().map_or(&[], |c| &c.start_events)
    }

    /// The town events that fired at `player`'s turn start inside the build (TWN-EVT-001, E09
    /// T18c; the town epic's design note §30), as (town, place in the town's list) in the order
    /// they fired: the [`GameEvent::TownEventFired`] of [`Self::start_events`] that name it, day
    /// 1's of the first group's players for the towns they owned at the start; empty for every
    /// other player (its turn starts with a sink, which tells them). The player's own
    /// (`docs/06-security.md`).
    pub fn town_events_at_start(&self, player: PlayerId) -> Vec<(TownId, u16)> {
        (self.start_events().iter())
            .filter_map(|event| match *event {
                GameEvent::TownEventFired {
                    player: owner,
                    town,
                    event,
                } if owner == player => Some((town, event)),
                _ => None,
            })
            .collect()
    }

    /// Ends `player`'s turn (`EndTurn`). Since E10 T4 the game's end is checked after
    /// `TurnEnded` (GAM-END-006), since E10 T10b1 after the turn end's tests of the scenario's
    /// goals (`goals::Moment::TurnEnd`), then the player's days without a town count down
    /// (GAM-END-002), unless the check ended the game (GAM-END-007: nothing advances). When every
    /// player of the group has ended its turn the next group's turn starts; after the last group
    /// the day advances (GAM-TRN-002) and the first group's turn starts; a group without a player
    /// left to act is passed over ([`Self::pass_turn`], GAM-END-003). A rejected command changes
    /// nothing.
    // rule: GAM-END-006, GAM-END-002
    pub(crate) fn end_turn<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        self.check_ready(player)?;
        self.players[player.index()].acting = false;
        // rule: TWN-TAV-005
        town::tavern::clear_marks(self, Some(player));
        sink.emit(GameEvent::TurnEnded { player });
        // E10 T10b1a: the turn's end's tests (`next_player_turn` 0x4C6FFD, 0x4C7004).
        self.moment(rules, Moment::TurnEnd, player);
        // E10 T4: the check, then the outgoing player's count-down (the original's
        // `next_player_turn` 0x4C7019, 0x4C7133; none once the check ended the game, 0x4C701E).
        self.check_end(rules, sink);
        if self.is_over() {
            return Ok(());
        }
        self.count_down(player);
        self.pass_turn(rules, sink);
        Ok(())
    }

    /// Checks that `player` is a player of the game whose turn is running (the game's part of
    /// every player command, ADR-0017 point 1).
    pub(crate) fn check_acting(&self, player: PlayerId) -> Result<(), GameCommandError> {
        self.check_player(player)?;
        if !self.players[player.index()].acting {
            return Err(GameCommandError::NotYourTurn(player));
        }
        Ok(())
    }

    /// Checks that `player` is a player of the game.
    pub(crate) fn check_player(&self, player: PlayerId) -> Result<(), GameCommandError> {
        self.players
            .get(player.index())
            .map(|_| ())
            .ok_or(GameCommandError::UnknownPlayer(player))
    }

    /// Checks that `player` may give a command other than an answer: its turn is running
    /// ([`Self::check_acting`]), it has no open decision, whose answers are then its only legal
    /// commands (ADR-0017 point 6), and the game waits for no other player's level-up
    /// ([`Self::check_held`]).
    // rule: GAM-DEC-001, GAM-DEC-002
    pub(crate) fn check_ready(&self, player: PlayerId) -> Result<(), GameCommandError> {
        self.check_acting(player)?;
        if self.has_decision(player) {
            return Err(GameCommandError::DecisionOpen);
        }
        self.check_held(Actor::Player(player))
    }

    /// Checks that the game waits for no level-up but `actor`'s own (ADR-0017 point 6,
    /// GAM-DEC-002; E08 T30): an open level-up holds the game, as the original's modal dialog,
    /// so until its owner answers no other actor's command is accepted but those that pass it
    /// (`command::passes_hold`: a setting, a colour's change of hands).
    // rule: GAM-DEC-002
    pub(crate) fn check_held(&self, actor: Actor) -> Result<(), GameCommandError> {
        match self.waiting_for() {
            Some(owner) if actor != Actor::Player(owner) => {
                Err(GameCommandError::WaitingForLevelUp(owner))
            }
            _ => Ok(()),
        }
    }

    /// The player whose level-up the game waits for, if one is open (ADR-0017 point 6,
    /// GAM-DEC-002; E08 T30): the hosting layer hands the game to it (hot seat) or pauses the
    /// other players' turn timers and answers for it with [`crate::default_answer`] after its
    /// time (online). Another player learns only this, never the level-up.
    pub fn waiting_for(&self) -> Option<PlayerId> {
        self.decisions
            .as_deref()
            .unwrap_or_default()
            .iter()
            .find_map(|d| match d {
                Decision::LevelUp { owner, .. } => Some(*owner),
                _ => None,
            })
    }

    /// Applies what the adventure left of a command of `player` or of its answer (ADR-0017
    /// point 10): first, since E10 T10b1b, the scenario's tests of a visit's or an event's end
    /// held as the visit's lowest rest (`Rest::Tests`, a game whose goal they may meet alone);
    /// then since E12 T25 a Cover of Darkness's hide (ADV-INF-003: `AdventureOutcome::cover`,
    /// [`h3_adventure::AdventureState::hide_visited`] with every town's sight,
    /// `town::cover::reveals`), then the capture of the undefended town the step entered
    /// (TWN-CAP-001, TWN-CAP-002, E09 T8a2: [`town::capture`]), at once, and since E10 T10b2 its
    /// scenario's moments (the released garrison hero's loss, the capture's goal and loss); the entered
    /// town's buildings visited and its transport goal's test (E10 T10b2: `Moment::Entered`),
    /// a wandering monster's removal's (`Moment::MonsterGone`); after a visit that flagged a dwelling
    /// the player's empty Portals of Summoning drawn from its stream (TWN-GRO-007, E09 T26b:
    /// `town::portal::on_flag`) and the dwellings goal's test, after a mine's or a Lighthouse's
    /// flag the mines goal's (E10 T10b1b: `Moment::DwellingOwner`, `MineOwner`); then the visit
    /// of the entered object
    /// whose tile's guard the outcome visits, held as a rest of the visit
    /// (`AdventureOutcome::visit_after`, ADV-MON-006, GAM-DEC-007; E08 T103d), so that it waits
    /// for whatever the guard's visit opens, a won guards' battle's reward
    /// (`AdventureOutcome::reward_after`) and an event on a guarded tile
    /// (`AdventureOutcome::event_after`, `ADV-QUIRK-29`) and the jump after a battle at a
    /// teleporter's exit (`AdventureOutcome::jump_after`, E08 T105b1) held the same way; then the
    /// gains
    /// (GAM-RES-001), the losses
    /// ([`Self::lose`], E08 T62b1), the hero's gains ([`Self::give_hero`], E08 T62a; with a group
    /// without room a reward record's experience held as a rest, given after its army dialog
    /// closes, ADV-RWD-001, E08 T63b), then
    /// the offer ([`Self::open`]) with whatever follows one that does not open, then the battle
    /// ([`Self::start_battle`]; a siege its town's visitor defends after the garrison's merge into
    /// the visitor's army, each slot it changed told to its army's owner as `StackChanged`:
    /// [`town::merge`], TWN-SIE-002, E09 T8b2b), the meeting ([`Self::meet`], E08 T51b), the army
    /// dialog ([`Self::open_army_dialog`], T51b), the choice ([`Self::open_choice`], T63a), the
    /// University ([`Self::open_university`], T63a) or the hire dialog ([`Self::open_hire`], E08
    /// T95b): an outcome has at most one of the offer, the battle, the meeting, the group without
    /// room, the choice, the University and the hire dialog; since E09 T39a the map Tavern's
    /// decision ([`Self::open_tavern`]), alone; since E09 T39b2 a Den of Thieves' Thieves' Guild
    /// at everything, told to the player ([`town::thieves::tell_den`]), alone; since E08 T133b a
    /// market's decision ([`Self::open_market`]), alone; since E08 T134a an Altar's
    /// ([`Self::open_altar`]), alone; since E08 T134b1 a Hill Fort's
    /// ([`Self::open_hill_fort`]), alone; since E08 T141a a Prison's visit
    /// ([`Self::settle_prison`]: the prisoner freed, or the eight heroes, or the Prison emptied),
    /// alone; since F5 a walk in progress ([`Self::open_walk`], GAM-DEC-014), alone.
    // rule: GAM-DEC-001, GAM-DEC-005, GAM-DEC-006, GAM-DEC-007, GAM-DEC-008, ADV-MON-006
    // rule: TWN-SIE-002, GAM-DEC-009, TWN-GRO-007, GAM-DEC-010, ADV-VIS-008, GAM-DEC-011
    // rule: GAM-DEC-012, GAM-DEC-013
    pub(crate) fn settle_outcome<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        outcome: AdventureOutcome,
        sink: &mut S,
    ) {
        let mut next = Some(outcome);
        while let Some(outcome) = next.take() {
            // rule: GAM-VIC-005, GAM-VIC-006
            // E10 T10b1b (increment 2's design note §26): a visit's or an event's tests are held
            // below the rests and decisions its outcome opens, so they run at its end.
            let moments = outcome.moments;
            let tested = (moments.visit.map(|hero| (hero, false)))
                .or(moments.event.map(|hero| (hero, true)));
            if let Some((hero, event)) = tested.filter(|_| self.tests_visits()) {
                self.hold(player, hero, Rest::Tests { event });
            }
            // rule: ADV-INF-003
            // E12 T25 (E12's increment 3 design note §39): a Cover of Darkness's visit hides its
            // disk from every team but the visitor's, then every player's re-reveal, a town by its
            // sight (the Necropolis day's body, E12 decision 59).
            if let Some((at, radius)) = outcome.cover {
                let reveals = town::cover::reveals(&self.towns, rules);
                let (core, part) = (rules.core(), rules.adventure());
                self.adventure.hide_visited(
                    (core, part),
                    &self.heroes,
                    (player, at, radius),
                    &reveals,
                    &mut AdventureSink(sink),
                );
            }
            // rule: TWN-CAP-001, TWN-CAP-002
            if let Some(captured) = outcome.capture {
                let before = self.before_capture(captured);
                town::capture(self, rules, (captured, player), sink);
                // rule: GAM-VIC-010, GAM-LOS-001, GAM-LOS-002
                // E10 T10b2: the released garrison hero's loss, then the capture's goal and loss.
                if let Some(before) = before {
                    self.captured(rules, (captured, player), before);
                }
            }
            // rule: TWN-GLD-005, TWN-GLD-009, TWN-STB-001, TWN-ONC-001
            // E09 T48b: the visit's end, after a capture's effects (design §89, §90); since E09
            // T49a1 the Mana Vortex before the learning; since E09 T67a the town's buildings
            // visited with it (design §121 call 1).
            if let Some(entered) = outcome.town_entered {
                town::buildings::visit(self, rules, entered, sink);
            }
            // rule: GAM-VIC-014
            // The entry's hero is its visit's (`visit_town` from `visit`, which names it).
            if let Some((town, hero)) = outcome.town_entered.zip(moments.visit) {
                self.moment(rules, Moment::Entered { town, hero }, player);
            }
            // rule: GAM-VIC-011
            if let Some(index) = moments.monster {
                self.moment(rules, Moment::MonsterGone { index }, player);
            }
            // rule: TWN-GRO-007
            if outcome.flagged_dwelling {
                town::portal::on_flag(self, rules, player, sink);
                // rule: GAM-VIC-012
                self.moment(rules, Moment::DwellingOwner, player);
            }
            // rule: GAM-VIC-013
            if outcome.flagged_mine {
                self.moment(rules, Moment::MineOwner, player);
            }
            if let Some(hero) = outcome.visit_after {
                self.hold(player, hero, Rest::Visit);
            }
            if let Some((hero, tile)) = outcome.reward_after {
                self.hold(player, hero, Rest::Won(tile));
            }
            if let Some((hero, tile)) = outcome.event_after {
                self.hold(player, hero, Rest::Event(tile));
            }
            if let Some((hero, exit)) = outcome.jump_after {
                self.hold(player, hero, Rest::Jump(exit));
            }
            self.gain(player, &outcome.gains, sink);
            self.lose(player, &outcome.losses, sink);
            if let Some(mut gains) = outcome.hero {
                // rule: ADV-RWD-001
                if outcome.no_room.is_some() && gains.experience > 0 {
                    self.hold(player, gains.hero, Rest::Experience(gains.experience));
                    gains.experience = 0;
                }
                self.give_hero(rules, player, gains, sink);
            }
            if let Some(drowned) = outcome.drowned {
                self.give_drowned(rules, player, &drowned, sink);
            }
            next = outcome
                .offer
                .and_then(|offer| self.open(rules, player, offer, sink));
            if let Some(mut battle) = outcome.battle {
                // rule: TWN-SIE-002
                let siege: &[TownId] = battle.town.as_slice();
                let told = town::Told::before::<S>(self, rules, siege, &[]);
                for (owner, at) in town::merge(&mut self.adventure, rules, &mut battle) {
                    let stack = self.stack_at(owner, at);
                    sink.emit(GameEvent::StackChanged {
                        player: owner,
                        at,
                        stack,
                    });
                }
                // rule: TWN-VEW-002, TWN-VEW-003
                told.tell(self, rules, sink);
                self.start_battle(rules, player, battle, sink);
            }
            if let Some(meeting) = outcome.meeting {
                self.meet(rules, player, meeting, sink);
            }
            if let Some(group) = outcome.no_room {
                let dialog = (group.hero, group.group, Holder::Join);
                self.open_army_dialog(player, dialog, sink);
            }
            if let Some(garrison) = outcome.garrison {
                self.open_leave_guards(player, garrison, sink);
            }
            if let Some(exchange) = outcome.exchange {
                // rule: ADV-GAR-006
                if outcome.garrison_flagged {
                    let index = object_index(exchange.garrison);
                    crate::garrisons::tell_all(self, rules, index, sink);
                }
                self.open_exchange(player, exchange, sink);
            }
            if let Some(choice) = outcome.choice {
                self.open_choice(player, choice, sink);
            }
            if let Some(visit) = outcome.university {
                self.open_university(player, visit, sink);
            }
            if let Some(dialog) = outcome.hire {
                self.open_hire(player, dialog, sink);
            }
            if let Some(visit) = outcome.tavern {
                self.open_tavern(player, visit, sink);
            }
            if outcome.thieves_guild {
                town::thieves::tell_den(self, rules, player, sink);
            }
            // rule: ADV-PRI-002
            if let Some(visit) = outcome.prison {
                self.settle_prison(rules, player, visit, sink);
            }
            // rule: GAM-DEC-011, GAM-DEC-012, GAM-DEC-013
            match outcome.service {
                Some(ServiceVisit::Market(visit)) => self.open_market(player, visit, sink),
                Some(ServiceVisit::Altar(visit)) => self.open_altar(player, visit, sink),
                Some(ServiceVisit::HillFort(visit)) => self.open_hill_fort(player, visit, sink),
                None => {}
            }
            // rule: GAM-DEC-014
            if let Some(walk) = outcome.walk {
                self.open_walk(player, walk, sink);
            }
        }
    }

    /// Opens the map Tavern's decision a visit of `player`'s hero made (GAM-DEC-010, ADV-VIS-007;
    /// E09 T39a, the town epic's design note §66), told to it alone (`TavernOpened`): its offers
    /// are the player's tavern heroes, whatever its gold and room (the original's dialog opens and
    /// disables its Recruit button).
    // rule: GAM-DEC-010
    fn open_tavern<S: Sink>(&mut self, player: PlayerId, visit: TavernVisit, sink: &mut S) {
        sink.emit(GameEvent::TavernOpened {
            player,
            hero: visit.hero,
            object_type: visit.object_type,
            anchor: visit.anchor,
        });
        self.push_decision(Decision::Tavern {
            owner: player,
            visit,
        });
    }

    /// Gives `player`'s hero the experience of what a Sirens' visit took from its army
    /// (ADV-BON-008, E08 T115b; increment 12's design note §9; survey `E08-garrisons-bonuses.md`
    /// §10.5): the lost creatures' hit points (the battle part's: the adventure does not read
    /// them) summed, saturating, as the battle's experience is (GAM-BAT-002), through
    /// `h3_heroes::gained_experience` (HER-EXP-001's form with Learning), then given with its levels
    /// ([`Self::give_hero`]); nothing for none.
    // rule: ADV-BON-008
    fn give_drowned<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        drowned: &Drowned,
        sink: &mut S,
    ) {
        let hit_points = |c| rules.battle().creature(c).map_or(0, |c| c.hit_points);
        let base = (drowned.lost.iter())
            .map(|&(creature, count)| hit_points(creature).saturating_mul(count))
            .fold(0_u32, u32::saturating_add);
        let experience = self
            .hero(drowned.hero)
            .map_or(0, |details| gained_experience(details, rules.core(), base));
        // `give_hero` gives none for 0.
        let gains = HeroGains {
            hero: drowned.hero,
            changes: Vec::new(),
            experience,
        };
        self.give_hero(rules, player, gains, sink);
    }

    /// Gives `player`'s hero what a visit gave it (ADR-0017 point 10, E08 T62a): each change in
    /// order ([`Self::change_hero`]: the hero model applies it, told to the player as its
    /// `HeroChanged`), then the experience under the scenario's level limit with the levels it
    /// brings ([`Self::give_levels`], GAM-DEC-002).
    // rule: GAM-DEC-002
    fn give_hero<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        gains: HeroGains,
        sink: &mut S,
    ) {
        let (core, hero) = (rules.core(), gains.hero);
        for change in gains.changes {
            self.change_hero(core, hero, Some(player), change, sink);
        }
        if gains.experience > 0 {
            let change = HeroChange::GainExperience(gains.experience);
            self.change_hero(core, hero, Some(player), change, sink);
            self.give_levels(rules, (hero, player), sink);
        }
    }

    /// Opens the choice a visit of `player`'s hero made (GAM-DEC-005, E08 T63a): as a pending
    /// decision of the player when its treasury can pay the choice's price (a School's; a
    /// chest's and the Arena's have none, so they always open), told to it alone
    /// (`ChoiceOpened`). Otherwise it does not open: the refusal is told to the player alone
    /// (`OfferRefused`, the original's message; ADV-TCH-002: nothing paid, no mark).
    // rule: GAM-DEC-005, ADV-TCH-002
    fn open_choice<S: Sink>(&mut self, player: PlayerId, choice: Choice, sink: &mut S) {
        let (hero, object_type, anchor) = (choice.hero, choice.object_type, choice.anchor);
        if self.treasuries.can_pay(player, choice.price()) {
            self.push_decision(Decision::Choice {
                owner: player,
                choice,
            });
            sink.emit(GameEvent::ChoiceOpened {
                player,
                hero,
                object_type,
                anchor,
            });
            return;
        }
        sink.emit(GameEvent::OfferRefused {
            player,
            hero,
            object_type,
            anchor,
        });
    }

    /// Opens the University a visit of `player`'s hero made (GAM-DEC-006, E08 T63a) or since E09
    /// T59b1 a town's Magic University (TWN-UNI-001, `crate::town::university::open`) as a pending
    /// decision of the player, whatever its treasury holds (the original's dialog opens and
    /// disables the purchase it cannot pay), told to it alone (`UniversityOpened`, with its
    /// place).
    // rule: GAM-DEC-006
    pub(crate) fn open_university<S: Sink>(
        &mut self,
        player: PlayerId,
        visit: UniversityVisit,
        sink: &mut S,
    ) {
        let (hero, place) = (visit.hero, visit.place);
        self.push_decision(Decision::University {
            owner: player,
            visit,
        });
        sink.emit(GameEvent::UniversityOpened {
            player,
            hero,
            place,
        });
    }

    /// Pays `price` from `player`'s treasury (GAM-RES-001), each resource told to it alone
    /// (`ResourcePaid`), in the price's order. Its callers checked that the treasury can pay.
    pub(crate) fn pay_price<S: Sink>(
        &mut self,
        player: PlayerId,
        price: &[(ResourceId, u32)],
        sink: &mut S,
    ) {
        for &(resource, amount) in price {
            let amount = self.treasuries.pay(player, resource, amount);
            sink.emit(GameEvent::ResourcePaid {
                player,
                resource,
                amount,
            });
        }
    }

    /// Opens the meeting a step of `player`'s hero toward another of its heroes made (GAM-MET-001,
    /// GAM-DEC-003; E08 T51b): Scholar first (HER-SPL-007: each hero learns the other's spells
    /// [`meeting_spells`] gives, the visitor's first, each told to the player as its
    /// `HeroChanged`), then the meeting as the player's decision, told to it alone
    /// (`MeetingOpened`). The original's `visit_hero` (0x4A2800): 0x4A2940, then the exchange
    /// screen (survey `E08-army.md` §2). Since E10 T3b1 the visited hero may be an ally's
    /// (GAM-TEM-003, increment 1's design note §5): the Scholar's as between one's own, the ally's
    /// hero's lessons told to its owner and, by name, to the visitor's (`MeetingTaught`; E24 M6
    /// T9: the original's box, 0x4A2940); the meeting the visitor's owner's decision, its
    /// `MeetingOpened` followed by the ally's hero as the visitor's owner sees it while the
    /// meeting is open (`MeetingPartSeen`, [`crate::MeetingPart::of`]).
    // rule: GAM-DEC-003, HER-SPL-007, GAM-TEM-003
    fn meet<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        Meeting { visitor, visited }: Meeting,
        sink: &mut S,
    ) {
        let core = rules.core();
        // Both heroes are on the map, so in the store (GAM-HER-001).
        let (taught_visitor, taught_visited) = self
            .hero(visitor)
            .zip(self.hero(visited))
            .map(|(a, b)| meeting_spells(a, b, core))
            .unwrap_or_default();
        // E10 T3b1: the visited hero's owner, an ally when not the player.
        let ally = self
            .adventure
            .hero(visited)
            .map(|on| on.owner)
            .filter(|&owner| owner != player);
        let taught = [
            (visitor, taught_visitor, player),
            (visited, taught_visited, ally.unwrap_or(player)),
        ];
        for (hero, spells, owner) in taught {
            for spell in spells {
                let learned = HeroChange::LearnSpell(spell);
                self.change_hero(core, hero, Some(owner), learned, sink);
                // E24 M6 T9: the visitor's player's box names an ally's hero's too.
                if owner != player {
                    sink.emit(GameEvent::MeetingTaught {
                        player,
                        hero,
                        spell,
                    });
                }
            }
        }
        let heroes = [visitor, visited];
        // rule: GAM-TEM-005
        let with = ally.filter(|&owner| self.opens_trade(player, owner));
        self.push_decision(Decision::Meeting {
            owner: player,
            heroes,
            trade: with.map(|_| false),
        });
        sink.emit(GameEvent::MeetingOpened { player, heroes });
        // rule: GAM-TEM-003
        if ally.is_some() {
            self.tell_meeting_ally(player, visited, sink);
        }
        // E24 M6 T9 (GAM-TEM-005): both told the trade, the visited hero's owner the visitor whole.
        if let Some(owner) = with {
            let trade = Trade {
                heroes,
                players: [player, owner],
                visited: false,
            };
            for player in trade.players {
                sink.emit(GameEvent::TradeOpened { player, trade });
            }
            self.tell_meeting_ally(owner, visitor, sink);
        }
    }

    /// Tells `player` the meeting's ally's hero `hero` as it stands (GAM-TEM-003; E10 T3b1): one
    /// `MeetingPartSeen` per [`crate::MeetingPart`]. Out of line: only a meeting with an ally's
    /// hero meets it.
    #[cold]
    #[inline(never)]
    fn tell_meeting_ally<S: Sink>(&self, player: PlayerId, hero: HeroId, sink: &mut S) {
        let parts = self.adventure.hero(hero).zip(self.hero(hero));
        parts
            .into_iter()
            .flat_map(|(on, details)| crate::MeetingPart::of(&on.army, details))
            .for_each(|part| sink.emit(GameEvent::MeetingPartSeen { player, hero, part }));
    }

    /// Opens the army dialog of a group that found no room in its hero's army (GAM-DEC-004; E08
    /// T51b): an accepted join's whole group as one stack in the first slot (ADV-MON-008), a
    /// reward record's stacks without room at their slots (ADV-RWD-001, E08 T62b1), as a small
    /// army without a hero, the original's local army (0x5D11D0, 0x5D12B0), as `player`'s
    /// decision, told to it alone (`ArmyDialogOpened`, one event per stack in slot order).
    // rule: GAM-DEC-004
    fn open_army_dialog<S: Sink>(
        &mut self,
        player: PlayerId,
        (hero, group, holder): (HeroId, Vec<ArmyStack>, Holder),
        sink: &mut S,
    ) {
        for &stack in &group {
            sink.emit(GameEvent::ArmyDialogOpened {
                player,
                hero,
                stack,
            });
        }
        self.push_decision(Decision::ArmyDialog {
            owner: player,
            hero,
            group,
            holder,
        });
    }

    /// Opens an own mine's Leave Guards dialog (GAM-DEC-004 amended, ADV-MIN-002; E08 T84a; survey
    /// `E08-economy.md` §3.3): the army dialog between the visiting hero's army and the mine's
    /// guards as its group, as `player`'s decision, told to it alone: the mine by type and anchor
    /// (`LeaveGuardsOpened`), then each guard stack as an army dialog's (`ArmyDialogOpened`, in slot
    /// order). A mine without guards opens one too, its group empty.
    // rule: GAM-DEC-004, ADV-MIN-002
    fn open_leave_guards<S: Sink>(&mut self, player: PlayerId, garrison: Garrison, sink: &mut S) {
        sink.emit(GameEvent::LeaveGuardsOpened {
            player,
            hero: garrison.hero,
            object_type: garrison.object_type,
            anchor: garrison.anchor,
        });
        let holder = Holder::Mine(garrison.mine);
        self.open_army_dialog(player, (garrison.hero, garrison.guards, holder), sink);
    }

    /// Opens a map garrison's exchange (GAM-DEC-009, ADV-GAR-003; E08 T114a2, increment 12's design
    /// note §13) as `player`'s decision, told to it alone: the hero and the garrison by type
    /// and anchor, never by index (E12 T44), with its removable flag (`ExchangeOpened`), then each
    /// of the garrison's stacks as what its slot holds (`StackChanged`, in slot order; none for an
    /// empty garrison).
    // rule: GAM-DEC-009
    fn open_exchange<S: Sink>(&mut self, player: PlayerId, exchange: Exchange, sink: &mut S) {
        let index = object_index(exchange.garrison);
        sink.emit(GameEvent::ExchangeOpened {
            player,
            hero: exchange.hero,
            object_type: exchange.object_type,
            anchor: exchange.anchor,
            removable: self.adventure.garrison_removable(index).unwrap_or_default(),
        });
        for &stack in self.adventure.garrison_army(index) {
            let at = ArmySlot {
                army: ArmyRef::MapGarrison,
                slot: stack.slot,
            };
            let stack = Some(stack);
            sink.emit(GameEvent::StackChanged { player, at, stack });
        }
        self.push_decision(Decision::Exchange {
            owner: player,
            exchange,
        });
    }

    /// Opens the offer a command of `player` made (ADR-0017 point 10): as a pending decision of
    /// the player if its treasury can pay the price (GAM-DEC-001; a border guard's has none, so it
    /// always opens, ADV-VIS-004), told to it alone. Otherwise the offer does not open: a
    /// wandering monster's offer to join for its price counts as declined, without an event, and
    /// the monster's answer goes on ([`AdventureState::decline_offer`]; ADV-MON-008, E08 T20b1);
    /// any other's refusal is told to the player alone (ADV-VIS-001: the original's message).
    /// Since E12 T15a a quest's question with a price (a resources mission's, E12 decision 52):
    /// the adventure tells its visit's text once the game knows whether the treasury pays
    /// ([`AdventureState::quest_priced`]); unpaid, or with a reward the hero could not be given, it
    /// does not open and no refusal of the game's is told.
    /// Returns the monster's answer, for the caller to apply.
    // rule: GAM-DEC-001, ADV-VIS-001, ADV-VIS-004, ADV-MON-008, ADV-QST-004
    pub(crate) fn open<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        offer: Offer,
        sink: &mut S,
    ) -> Option<AdventureOutcome> {
        let (hero, object_type, anchor) = (offer.hero, offer.object_type, offer.anchor);
        let paid = self.treasuries.can_pay(player, offer.price());
        if matches!(&offer.kind, OfferKind::Quest { price, .. } if !price.is_empty()) {
            // rule: ADV-QST-004
            // E12 T15a (decision 52): a priced quest's text once the treasury's answer is known;
            // unpaid, the question does not open and no refusal is told.
            let sink = &mut AdventureSink(sink);
            let missing = self.treasuries.missing(player, offer.price());
            let facts = (rules.core(), self.heroes.as_slice());
            let opens = (self.adventure).quest_priced(facts, player, (&offer, missing), sink);
            if !opens {
                return None;
            }
        }
        if paid {
            self.push_decision(Decision::Offer {
                owner: player,
                offer,
            });
            sink.emit(GameEvent::OfferOpened {
                player,
                hero,
                object_type,
                anchor,
            });
            return None;
        }
        if matches!(offer.kind, OfferKind::JoinForGold { .. }) {
            let (adventure, heroes) = self.adventure_with_heroes();
            let context = (rules.core(), rules.adventure(), heroes);
            return Some(adventure.decline_offer(context, &offer, &mut AdventureSink(sink)));
        }
        sink.emit(GameEvent::OfferRefused {
            player,
            hero,
            object_type,
            anchor,
        });
        None
    }

    /// `Answer`: answers `player`'s first open decision (GAM-DEC-001), in its turn or not, with
    /// the answer of its kind (ADR-0017 point 6, E08 T63a): an offer's
    /// ([`Self::answer_offer`]), a level-up's ([`Self::answer_level_up`], GAM-DEC-002, E08 T30),
    /// a meeting's or an army dialog's `Close` ([`Self::close_exchange`]; GAM-DEC-003,
    /// GAM-DEC-004, E08 T51b), a choice's ([`Self::answer_choice`], GAM-DEC-005), a University's
    /// purchase ([`Self::buy`]) or leaving (GAM-DEC-006), a hire dialog's purchase
    /// ([`Self::hire`]) or closing (GAM-DEC-008, E08 T95b), a map Tavern's hire or closing, each
    /// closing it (GAM-DEC-010, E09 T39a), a market's trade, transfer, sale, purchase or leaving
    /// ([`Self::answer_market`], GAM-DEC-011, E08 T133b), an Altar's sacrifice or leaving
    /// ([`Self::answer_altar`], GAM-DEC-012, E08 T134a), a Hill Fort's upgrade, all or leaving
    /// ([`Self::answer_hill_fort`], GAM-DEC-013, E08 T134b1), a walk's stop ([`Self::stop_walk`],
    /// GAM-DEC-014, F5).
    ///
    /// # Errors
    ///
    /// `UnknownPlayer`, then `NoDecision`, then `BattleOpen` when the first is a battle (E08
    /// T19a), then `WrongAnswer` for an answer of another kind (E08 T30, T63a), then `OfferGone`
    /// for an acceptance, `SlotClosed` and `CannotPay` for a University's purchase (T63a), `Hire`
    /// and `CannotPay` for a hire dialog's (T95b), `Tavern` and `CannotPay` for a map Tavern's
    /// hire (E09 T39a: [`town::hire::map_hire`]), `Market` and `CannotPay` for a market's (E08
    /// T133b), `Altar` for an Altar's (E08 T134a), `HillFort` and `CannotPay` for a Hill Fort's
    /// (E08 T134b1); the state is then unchanged.
    // rule: GAM-DEC-001, GAM-DEC-002, GAM-DEC-003, GAM-DEC-004, GAM-DEC-005, GAM-DEC-006
    // rule: GAM-DEC-008, GAM-DEC-010, GAM-DEC-011, GAM-DEC-012, GAM-DEC-013, GAM-DEC-014
    pub(crate) fn answer<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        answer: Answer,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        self.players
            .get(player.index())
            .ok_or(GameCommandError::UnknownPlayer(player))?;
        let at = self.first(player).ok_or(GameCommandError::NoDecision)?;
        match (
            self.decisions.as_deref().unwrap_or_default()[at].clone(),
            answer,
        ) {
            (Decision::Battle(_), _) => Err(GameCommandError::BattleOpen),
            (Decision::LevelUp { view, offered, .. }, Answer::LevelUp(offer)) => {
                let level_up = drawn(&view, offered);
                let choice = offer.choice();
                self.answer_level_up(rules, ((view.hero, player), at), (&level_up, choice), sink);
                Ok(())
            }
            (Decision::Offer { offer, .. }, Answer::Offer(consent)) => {
                let accepted = consent == Consent::Accept;
                if accepted && !self.adventure.offer_stands(&offer) {
                    return Err(GameCommandError::OfferGone);
                }
                self.close(at);
                self.answer_offer(rules, player, &offer, accepted, sink);
                Ok(())
            }
            (
                decision @ (Decision::Meeting { .. }
                | Decision::ArmyDialog { .. }
                | Decision::Exchange { .. }),
                Answer::Close,
            ) => {
                self.close_exchange(rules, (player, at), decision, sink);
                Ok(())
            }
            (Decision::Choice { choice, .. }, answer) => {
                let pick = pick_of(&choice, answer).ok_or(GameCommandError::WrongAnswer)?;
                self.close(at);
                self.answer_choice(rules, player, &choice, pick, sink);
                Ok(())
            }
            (
                Decision::University { visit, .. },
                Answer::University(UniversityAnswer::Buy(slot)),
            ) => self.buy(rules, player, &visit, slot, sink),
            (Decision::University { .. }, Answer::University(UniversityAnswer::Leave))
            | (Decision::Hire { .. }, Answer::Hire(HireAnswer::Close)) => {
                self.close(at);
                sink.emit(GameEvent::DecisionClosed { player });
                Ok(())
            }
            (Decision::Hire { dialog, .. }, Answer::Hire(HireAnswer::Buy { creature, amount })) => {
                self.hire(rules, (player, at), &dialog, (creature, amount), sink)
            }
            // rule: GAM-DEC-010
            (Decision::Tavern { visit, .. }, Answer::Tavern(answer)) => {
                if let TavernAnswer::Hire { slot } = answer {
                    town::hire::map_hire(self, rules, player, (&visit, slot), sink)?;
                }
                self.close(at);
                sink.emit(GameEvent::DecisionClosed { player });
                Ok(())
            }
            // rule: GAM-DEC-011
            (Decision::Market { visit, .. }, Answer::Market(answer)) => {
                self.answer_market(rules, (player, at), &visit, answer, sink)
            }
            // rule: GAM-DEC-012
            (Decision::Altar { visit, .. }, Answer::Altar(answer)) => {
                self.answer_altar(rules, (player, at), &visit, answer, sink)
            }
            // rule: GAM-DEC-013
            (Decision::HillFort { visit, .. }, Answer::HillFort(answer)) => {
                self.answer_hill_fort(rules, (player, at), &visit, answer, sink)
            }
            // rule: GAM-DEC-014
            (Decision::Walk { walk, taken, .. }, Answer::Stop) => {
                self.stop_walk(rules, (player, at), (&walk, taken), sink);
                Ok(())
            }
            _ => Err(GameCommandError::WrongAnswer),
        }
    }

    /// A choice's answer `pick`, its decision closed (GAM-DEC-005, E08 T63a), told to its owner
    /// (`DecisionClosed`): a pick that is not leaving pays the choice's price (a School's: the
    /// treasury could pay it when the choice opened, and while it is open its owner's only legal
    /// commands are its answers and no other player's command changes the owner's treasury), then
    /// what the adventure's answer gives is applied ([`AdventureState::choose`]: the chest's gold
    /// or experience, ADV-PIK-005; the gift's primary skill and the hero's mark, ADV-TCH-001,
    /// ADV-TCH-002).
    // rule: GAM-DEC-005, ADV-PIK-005, ADV-TCH-001, ADV-TCH-002
    fn answer_choice<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        choice: &Choice,
        pick: Pick,
        sink: &mut S,
    ) {
        sink.emit(GameEvent::DecisionClosed { player });
        if pick != Pick::Leave {
            self.pay_price(player, choice.price(), sink);
        }
        let outcome = self.adventure.choose(choice, pick);
        self.settle_outcome(rules, player, outcome, sink);
    }

    /// A University's purchase of the skill in `slot` (GAM-DEC-006, E08 T63a; the original's
    /// 0x5F0F60): the slot must be open for the hero (`h3_heroes::university_slot`, HER-CHG-004:
    /// the hero neither knows the skill nor eight skills, and its class weighs it), and the
    /// treasury must pay the type's price; then the price is paid (`ResourcePaid`) and the hero
    /// learns the skill at Basic (its `HeroChanged`). The University stays open: the slots are
    /// evaluated again for the next purchase.
    ///
    /// # Errors
    ///
    /// `SlotClosed` (a slot the University lacks too), then `CannotPay`; the state is then
    /// unchanged.
    // rule: GAM-DEC-006, HER-CHG-004
    fn buy<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        visit: &UniversityVisit,
        slot: u8,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let skill = visit
            .skills
            .get(usize::from(slot))
            .copied()
            .filter(|&skill| self.slot_state(rules, visit.hero, skill) == SlotState::Open)
            .ok_or(GameCommandError::SlotClosed)?;
        if !self.treasuries.can_pay(player, &visit.price) {
            return Err(GameCommandError::CannotPay);
        }
        self.pay_price(player, &visit.price, sink);
        let learned = HeroChange::RaiseSkill { skill, level: 1 };
        self.change_hero(rules.core(), visit.hero, Some(player), learned, sink);
        Ok(())
    }

    /// The state of a University's slot of `skill` for `hero` (HER-CHG-004,
    /// `h3_heroes::university_slot`); closed (`Known`) for a hero without details, which no hero
    /// on the map is.
    pub(crate) fn slot_state(
        &self,
        rules: &GameRuleset,
        hero: HeroId,
        skill: SkillId,
    ) -> SlotState {
        self.hero(hero).map_or(SlotState::Known, |details| {
            university_slot(details, rules.core(), skill)
        })
    }

    /// Closes `player`'s meeting, army dialog or exchange `decision` at `at` (GAM-DEC-003,
    /// GAM-DEC-004; E08 T51b; GAM-DEC-009, E08 T114a2), told to it (`DecisionClosed`): what is
    /// left in a join's army dialog's group is lost, each stack told after it (`GroupLost`; the
    /// original destroys its local army when the dialog returns, 0x5D11D0); a Leave Guards
    /// dialog's group stays on its mine as its guards (E08 T84a, ADV-MIN-002:
    /// `AdventureState::set_guards`; the original's dialog edits the mine record's army itself),
    /// which every viewer then sees as the guards' hint; an exchange's commands changed the
    /// garrison already, so its close only closes.
    // rule: GAM-DEC-003, GAM-DEC-004, GAM-DEC-009, ADV-MIN-002
    fn close_exchange<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (player, at): (PlayerId, usize),
        decision: Decision,
        sink: &mut S,
    ) {
        let trade = self.trade(player);
        self.close(at);
        sink.emit(GameEvent::DecisionClosed { player });
        // rule: GAM-TEM-005
        if let Some(trade) = trade {
            trade::tell_closed(trade, sink);
        }
        match decision {
            Decision::ArmyDialog {
                hero,
                group,
                holder: Holder::Join,
                ..
            } => {
                for stack in group {
                    sink.emit(GameEvent::GroupLost {
                        player,
                        hero,
                        stack,
                    });
                }
            }
            Decision::ArmyDialog {
                group,
                holder: Holder::Mine(mine),
                ..
            } => {
                let rules = (rules.core(), rules.adventure());
                let sink = &mut AdventureSink(&mut *sink);
                self.adventure.set_guards(rules, mine, group, sink);
            }
            _ => {}
        }
    }

    /// An offer's answer, its decision closed (GAM-DEC-001). Accepted (the offer still stands,
    /// [`AdventureState::offer_stands`], ADR-0017 point 10: a border guard another player of the
    /// turn group passed has left the map, E08 T15a; checked by [`Self::answer`]), the treasury
    /// pays the price and the adventure carries the offer out ([`AdventureState::accept_offer`]:
    /// a Cartographer's reveal and purchase, ADV-VIS-001; a guard's removal, ADV-VIS-004; a
    /// wandering monster's group joining with its treasure, or the pursuit of a fleeing one,
    /// ADV-MON-008, E08 T20b1). Declined, the adventure's answer goes on
    /// ([`AdventureState::decline_offer`]: after a monster's declined offer to join its next
    /// answer, after a declined flight its leaving; nothing for the others). What follows is
    /// applied as a command's outcome ([`Self::settle_outcome`]): a monster's next offer opens in
    /// the same command, so the player still has at most one open decision. ADR-0017 point
    /// 10's other check, that the treasury can pay, cannot fail and is not made: the decision
    /// opened only when the treasury could pay, and while it is open its owner's only legal
    /// commands are its answers and no other player's command changes the owner's treasury
    /// (ownership isolation; `h3-map`'s play properties check it at every step).
    // rule: GAM-DEC-001, ADV-VIS-004, ADV-MON-008
    fn answer_offer<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        offer: &Offer,
        accepted: bool,
        sink: &mut S,
    ) {
        sink.emit(GameEvent::OfferAnswered {
            player,
            object_type: offer.object_type,
            anchor: offer.anchor,
            accepted,
        });
        if accepted {
            self.pay_price(player, offer.price(), sink);
        }
        let (adventure, heroes) = self.adventure_with_heroes();
        let context = (rules.core(), rules.adventure(), heroes);
        let mut events = AdventureSink(&mut *sink);
        let outcome = if accepted {
            adventure.accept_offer(context, player, offer, &mut events)
        } else {
            adventure.decline_offer(context, offer, &mut events)
        };
        self.settle_outcome(rules, player, outcome, sink);
    }

    /// The offer of `player`'s first open decision, if it has one and it is an offer
    /// (GAM-DEC-001): what its owner sees of it ([`crate::GameObservation::decision`]). It may no
    /// longer stand ([`AdventureState::offer_stands`]): then only declining it is legal. A battle
    /// is [`Self::battle`], a level-up [`Self::level_up`].
    pub fn decision(&self, player: PlayerId) -> Option<&Offer> {
        match self.first_decision(player)? {
            Decision::Offer { offer, .. } => Some(offer),
            _ => None,
        }
    }

    /// The two heroes of `player`'s first open decision, if it is a meeting (GAM-DEC-003, E08
    /// T51b): the visitor, then the visited hero. While it is open the player manages both
    /// (GAM-MAN-001) and closes it with `Close`.
    pub fn meeting(&self, player: PlayerId) -> Option<[HeroId; 2]> {
        match self.first_decision(player)? {
            Decision::Meeting { heroes, .. } => Some(*heroes),
            _ => None,
        }
    }

    /// The ally's hero of `player`'s first open decision, if it is a meeting with one
    /// (GAM-TEM-003; E10 T3b1): its visited hero when that is another player's, an ally's; since
    /// E24 M6 T9 the visitor too for the visited hero's owner in a trade (GAM-TEM-005), whose
    /// screen shows it.
    pub fn meeting_ally_of(&self, player: PlayerId) -> Option<HeroId> {
        if let Some(trade) = self.trade(player) {
            return Some(trade.other(player));
        }
        let [_, visited] = self.meeting(player)?;
        self.adventure
            .hero(visited)
            .filter(|on| on.owner != player)
            .map(|_| visited)
    }

    /// The hero and the group of `player`'s first open decision, if it is an army dialog
    /// (GAM-DEC-004, E08 T51b): the group's stacks by slot. While it is open the player manages
    /// the hero and the group (GAM-MAN-001) and closes it with `Close`, losing the group's rest.
    pub fn army_dialog(&self, player: PlayerId) -> Option<(HeroId, &[ArmyStack])> {
        self.army_dialog_holder(player)
            .map(|(hero, group, _)| (hero, group))
    }

    /// The hero, the group and its holder of `player`'s first open decision, if it is an army
    /// dialog (GAM-DEC-004; the holder since E08 T84a).
    pub(crate) fn army_dialog_holder(
        &self,
        player: PlayerId,
    ) -> Option<(HeroId, &[ArmyStack], Holder)> {
        match self.first_decision(player)? {
            Decision::ArmyDialog {
                hero,
                group,
                holder,
                ..
            } => Some((*hero, group, *holder)),
            _ => None,
        }
    }

    /// The mine of `player`'s first open decision, by type and anchor, if it is a Leave Guards
    /// dialog (GAM-DEC-004 amended, ADV-MIN-002; E08 T84a): its group is the mine's guards, which
    /// its `Close` keeps there.
    pub fn leave_guards(&self, player: PlayerId) -> Option<(ObjectTypeId, Pos)> {
        match self.army_dialog_holder(player)? {
            (_, _, Holder::Mine(mine)) => self
                .adventure
                .object(mine)
                .and_then(|object| object.object_type.map(|ty| (ty, object.anchor))),
            (_, _, Holder::Join) => None,
        }
    }

    /// The exchange of `player`'s first open decision, if it is one (GAM-DEC-009, E08 T114a2): the
    /// hero and the map garrison. While it is open the player manages the hero's army and the
    /// garrison's (GAM-MAN-001, the one owner rule) and closes it with `Close`.
    pub fn exchange(&self, player: PlayerId) -> Option<&Exchange> {
        match self.first_decision(player)? {
            Decision::Exchange { exchange, .. } => Some(exchange),
            _ => None,
        }
    }

    /// The map Tavern of `player`'s first open decision, if it is one (GAM-DEC-010, E09 T39a): the
    /// visiting hero, the Tavern and its visitable tile. While it is open the player hires one of
    /// its tavern heroes there or closes it.
    pub fn tavern(&self, player: PlayerId) -> Option<&TavernVisit> {
        match self.first_decision(player)? {
            Decision::Tavern { visit, .. } => Some(visit),
            _ => None,
        }
    }

    /// The market of `player`'s first open decision, if it is one (GAM-DEC-011, E08 T133b): the
    /// visiting hero and the market. While it is open the player trades, transfers, sells, buys
    /// there or leaves it.
    pub fn market(&self, player: PlayerId) -> Option<&MarketVisit> {
        match self.first_decision(player)? {
            Decision::Market { visit, .. } => Some(visit),
            _ => None,
        }
    }

    /// The Altar of Sacrifice of `player`'s first open decision, if it is one (GAM-DEC-012, E08
    /// T134a): the visiting hero and the Altar. While it is open the player sacrifices there or
    /// leaves it.
    pub fn altar(&self, player: PlayerId) -> Option<&AltarVisit> {
        match self.first_decision(player)? {
            Decision::Altar { visit, .. } => Some(visit),
            _ => None,
        }
    }

    /// The Hill Fort of `player`'s first open decision, if it is one (GAM-DEC-013, E08 T134b1):
    /// the visiting hero and the Hill Fort. While it is open the player upgrades there or leaves
    /// it.
    pub fn hill_fort(&self, player: PlayerId) -> Option<&HillFortVisit> {
        match self.first_decision(player)? {
            Decision::HillFort { visit, .. } => Some(visit),
            _ => None,
        }
    }

    /// The choice of `player`'s first open decision, if it is one (GAM-DEC-005, E08 T63a): a
    /// treasure chest's, the Arena's or a School's, as its owner sees it
    /// ([`crate::DecisionView::Choice`]).
    pub fn choice(&self, player: PlayerId) -> Option<&Choice> {
        match self.first_decision(player)? {
            Decision::Choice { choice, .. } => Some(choice),
            _ => None,
        }
    }

    /// The University of `player`'s first open decision, if it is one (GAM-DEC-006, E08 T63a):
    /// the hero, the object, its skills in the draw's order and their price. While it is open the
    /// player buys an open slot's skill or leaves it.
    pub fn university(&self, player: PlayerId) -> Option<&UniversityVisit> {
        match self.first_decision(player)? {
            Decision::University { visit, .. } => Some(visit),
            _ => None,
        }
    }

    /// What `player`'s management commands may name together now (GAM-MAN-001; E08 T51b): one
    /// hero at a time without an open decision, a meeting's two heroes or an army dialog's hero
    /// and group while one is its first; `None` with another open decision.
    pub(crate) fn together(&self, player: PlayerId) -> Option<Together> {
        self.first_decision(player)
            .map_or(Some(Together::Alone), Decision::together)
    }

    /// `player`'s first open decision.
    fn first_decision(&self, player: PlayerId) -> Option<&Decision> {
        self.first(player)
            .map(|at| &self.decisions.as_deref().unwrap_or_default()[at])
    }

    /// The level-up of `player`'s first open decision, if it has one and it is a level-up
    /// (GAM-DEC-002, E08 T30): what its owner sees of it ([`crate::GameObservation::decision`]).
    pub fn level_up(&self, player: PlayerId) -> Option<LevelUpView> {
        self.open_level_up(player).map(|(view, _)| view)
    }

    /// The level-up of `player`'s first open decision, if it is one: as its owner sees it, and the
    /// drawn level its answer gives.
    pub(crate) fn open_level_up(&self, player: PlayerId) -> Option<(LevelUpView, LevelUp)> {
        match self.first_decision(player)? {
            Decision::LevelUp { view, offered, .. } => Some((*view, drawn(view, *offered))),
            _ => None,
        }
    }

    /// Whether `player` has an open decision, an offer, a level-up, a battle, a meeting or an
    /// army dialog (GAM-DEC-001).
    pub fn has_decision(&self, player: PlayerId) -> bool {
        self.first(player).is_some()
    }

    /// The index of `player`'s first open decision, if it has one.
    fn first(&self, player: PlayerId) -> Option<usize> {
        self.decisions
            .as_deref()
            .unwrap_or_default()
            .iter()
            .position(|d| d.owned_by(player))
    }

    /// Opens a decision after the open ones.
    fn push_decision(&mut self, decision: Decision) {
        let open = self
            .decisions
            .as_deref()
            .unwrap_or_default()
            .iter()
            .cloned();
        self.decisions = Some(open.chain([decision]).collect());
    }

    /// Replaces the decision at `at` with `decision` (E08 T30: a hero's next level-up).
    fn replace(&mut self, at: usize, decision: Decision) {
        let mut list: Vec<Decision> = self.decisions.as_deref().unwrap_or_default().to_vec();
        list[at] = decision;
        self.decisions = Some(list.into());
    }

    /// Closes the decision at `at` (none open: no list).
    fn close(&mut self, at: usize) {
        let rest: Vec<Decision> = self
            .decisions
            .as_deref()
            .unwrap_or_default()
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != at)
            .map(|(_, d)| d.clone())
            .collect();
        self.decisions = (!rest.is_empty()).then(|| rest.into());
    }

    /// Starts the turn of the current group: each of its players acts, each context runs its
    /// start-of-turn step for it (the adventure's movement points, ADV-MOV-002), and then the
    /// map's timed events fire for it (GAM-CAL-004, E08 T85b: [`Self::fire_events`]), then its
    /// towns' events (TWN-EVT-001, E09 T18c: `town::fire_events`). Since E10 T4 a defeated
    /// player is passed over (GAM-END-003); with `check`, a human player's turn start tests the
    /// scenario's resources goal and days (E10 T10b1, `goals::Moment::HumanTurnStart`) and checks
    /// the game's end after `TurnStarted` and before its timed events (GAM-END-006: the original's
    /// `player_turn_start` 0x4CC831; a computer's runs none, nor the game's first turn), a player
    /// it defeats starting nothing more; last, a player whose days without a town count tells
    /// them (GAM-END-002, [`GameEvent::DaysLeft`]). Once a check ended the game no other player
    /// starts.
    // rule: GAM-END-002, GAM-END-003, GAM-END-006
    fn start_group<S: Sink>(&mut self, rules: &GameRuleset, sink: &mut S, check: bool) {
        let group = self.groups[self.group].clone();
        for player in group {
            if self.is_over() {
                return;
            }
            if self.players[player.index()].defeated.is_some() {
                continue;
            }
            self.players[player.index()].acting = true;
            self.adventure
                .start_turn(rules.core(), rules.adventure(), &self.heroes, player);
            // E09 T37a: its tavern heroes' points (TWN-TAV-005).
            town::tavern::start_turn(self, rules, player);
            sink.emit(GameEvent::TurnStarted { player });
            if check && self.players[player.index()].human {
                // E10 T10b1a: a human's turn start's tests (`player_turn_start` 0x4CC816,
                // 0x4CC823), then its check.
                self.moment(rules, Moment::HumanTurnStart, player);
                self.check_end(rules, sink);
                if !self.players[player.index()].acting {
                    continue;
                }
            }
            self.fire_events(player, sink);
            town::fire_events(self, rules, player, sink);
            self.tell_days_left(player, sink);
        }
    }

    /// The day, from 1.
    pub const fn day(&self) -> u32 {
        self.day
    }

    /// The day of the week, from 1 (E08 T115b; increment 12's design note §15): the calendar's
    /// (GAM-CAL-002), the input of the adventure's commands and visits.
    pub fn weekday(&self, rules: &GameRuleset) -> Weekday {
        rules.adventure().params().calendar().weekday(self.day)
    }

    /// The month's kind (GAM-CAL-003, E08 T85b): public, as the original's month's message.
    pub const fn month(&self) -> MonthKind {
        self.month
    }

    /// The week's kind (TWN-GRO-002, E09 T26a2): public, as the original's week's message.
    pub const fn week(&self) -> WeekKind {
        self.week
    }

    /// A normal month's name (GAM-CAL-005; E24 L5): its place among the original's ten, from 0;
    /// none for a creature's month and the Plague, and in the first month, which no message names.
    pub fn month_name(&self) -> Option<u8> {
        self.names.month()
    }

    /// A normal week's name, its place among the original's fifteen, as [`Self::month_name`].
    pub fn week_name(&self) -> Option<u8> {
        self.names.week()
    }

    /// The map's timed events in the map's order (GAM-CAL-004, E08 T85b): the setup's, static.
    pub fn events(&self) -> &[TimedEventSetup] {
        self.calendar.as_deref().map_or(&[], |c| &c.events)
    }

    /// Whether a town of the map has events (E09 T18c): a turn start of a map whose towns have
    /// none reads no town.
    pub(crate) fn has_town_events(&self) -> bool {
        self.calendar.as_deref().is_some_and(|c| c.town_events)
    }

    /// How many players the game has.
    pub fn players(&self) -> usize {
        self.players.len()
    }

    /// A player's colour, if the player exists.
    pub fn colour(&self, player: PlayerId) -> Option<u8> {
        self.players.get(player.index()).map(|p| p.colour)
    }

    /// Whether a player counts as human (GAM-BAT-010, E08 T54), if the player exists.
    pub fn human(&self, player: PlayerId) -> Option<bool> {
        self.players.get(player.index()).map(|p| p.human)
    }

    /// A player's Quick Combat setting (GAM-BAT-017; E24 M8 T6c), if the player exists: its
    /// owner's alone in the observation.
    pub fn quick_combat(&self, player: PlayerId) -> Option<bool> {
        self.players.get(player.index()).map(|p| p.quick_combat)
    }

    /// `QuickCombat`: sets `player`'s own Quick Combat setting (GAM-BAT-017; E24 M8 T6c,
    /// design-m8 §8.39), at any time while the game runs: in another's turn, in a battle, under
    /// another's level-up (a setting of the system options, not a move); an unchanged value is
    /// accepted alike. Told to the player alone ([`GameEvent::QuickCombatSet`]).
    ///
    /// # Errors
    ///
    /// `UnknownPlayer`; the state is then unchanged.
    // rule: GAM-BAT-017
    pub(crate) fn set_quick_combat<S: Sink>(
        &mut self,
        player: PlayerId,
        on: bool,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let state = (self.players.get_mut(player.index()))
            .ok_or(GameCommandError::UnknownPlayer(player))?;
        state.quick_combat = on;
        sink.emit(GameEvent::QuickCombatSet { player, on });
        Ok(())
    }

    /// A player's handicap (GAM-HCP-001, E10 T15a), if the player exists. Public (the original's
    /// scenario information shows every colour's; increment 3's design note §46).
    pub fn handicap(&self, player: PlayerId) -> Option<Handicap> {
        self.players.get(player.index()).map(|p| p.handicap)
    }

    /// Sets `player`'s handicap and drawn bonus (the state hash's tests: the same treasuries and
    /// heroes with other choices).
    #[cfg(test)]
    pub(crate) fn set_start_choices(
        &mut self,
        player: PlayerId,
        handicap: Handicap,
        bonus: Option<Bonus>,
    ) {
        self.players
            .get_mut(player.index())
            .into_iter()
            .for_each(|p| {
                p.handicap = handicap;
                p.bonus = bonus;
            });
    }

    /// A player's starting bonus as the build gave it (GAM-BON-001 to -004, E10 T15a): none for
    /// a player without a choice, or one that does not exist. Public, as [`Self::handicap`]; the
    /// amounts are not told (the player sees its treasury and its hero).
    pub fn bonus(&self, player: PlayerId) -> Option<Bonus> {
        self.players.get(player.index()).and_then(|p| p.bonus)
    }

    /// The treasure `player`'s starting bonus gave its first hero, and where (GAM-BON-004; E24 M6
    /// T9): none for another bonus and without a hero. The player's own, never another's: which it
    /// is no other is told (`docs/06-security.md`).
    #[must_use]
    pub fn bonus_artifact(&self, player: PlayerId) -> Option<BonusArtifact> {
        self.progression.gift(player)
    }

    /// `player`'s first hero as the game was begun and its type (E24 L8; survey `E10-bonus.md`
    /// §1.2, the original's game +0x1F844): whatever became of it since; none for a player that
    /// began without one. What the scenario information shows of every player ([`crate::scenario`]).
    #[must_use]
    pub fn first_hero(&self, player: PlayerId) -> Option<(HeroId, HeroTypeId)> {
        self.progression.first(player)
    }

    /// The scenario's victory as the build settled it (GAM-VIC-001, -002; E10 T10a2, increment
    /// 2's design note §24): a goal the build dropped is [`Victory::Standard`], the standard flag
    /// as rewritten. Public (the original's scenario information; `docs/06-security.md`).
    pub fn victory(&self) -> Victory {
        self.conditions().victory
    }

    /// The scenario's loss as the build settled it (GAM-VIC-001; E10 T10a2): a loss the build
    /// dropped is [`Loss::Standard`]. Public, as [`Self::victory`].
    pub fn loss(&self) -> Loss {
        self.conditions().loss
    }

    /// The scenario's settled conditions and their latches (E10 T10a2): the calendar's, the
    /// standard ones without one.
    fn conditions(&self) -> Conditions {
        self.calendar
            .as_deref()
            .map_or_else(Conditions::default, |calendar| calendar.conditions)
    }

    /// A player's team (GAM-TEM-001, E10 T3a), if the player exists: the adventure's allies are
    /// the players of one team ([`h3_adventure::AdventureState::allied`]).
    pub fn team(&self, player: PlayerId) -> Option<u8> {
        self.players.get(player.index()).map(|p| p.team)
    }

    /// The players of the group whose turn is running.
    pub fn turn_group(&self) -> &[PlayerId] {
        &self.groups[self.group]
    }

    /// Whether `player`'s turn is running: its group's turn has started and it has not ended its
    /// turn.
    pub fn is_acting(&self, player: PlayerId) -> bool {
        self.players.get(player.index()).is_some_and(|p| p.acting)
    }

    /// The players whose turn runs ([`Self::is_acting`]).
    pub(crate) fn acting(&self) -> Viewers {
        (self.players.iter().zip((0..=u8::MAX).map(PlayerId::new)))
            .filter(|(player, _)| player.acting)
            .fold(Viewers::NONE, |acting, (_, id)| acting.with(id))
    }

    /// Adds a command's gains to `player`'s treasury (ADR-0017 point 10: the context applied the
    /// command, and a gain cannot fail), each told to the player alone as the amount it added.
    pub(crate) fn gain<S: Sink>(
        &mut self,
        player: PlayerId,
        gains: &[(ResourceId, u32)],
        sink: &mut S,
    ) {
        for &(resource, amount) in gains {
            let amount = self.treasuries.gain(player, resource, amount);
            sink.emit(GameEvent::ResourceGained {
                player,
                resource,
                amount,
            });
        }
    }

    /// Takes each resource of `losses` from `player`'s treasury, never below 0 (GAM-RES-001; a
    /// reward record's, ADV-RWD-001, E08 T62b1), each told to it (`ResourceLost`, the amount
    /// actually taken).
    // rule: GAM-RES-001
    pub(crate) fn lose<S: Sink>(
        &mut self,
        player: PlayerId,
        losses: &[(ResourceId, u32)],
        sink: &mut S,
    ) {
        for &(resource, amount) in losses {
            let amount = self.treasuries.pay(player, resource, amount);
            sink.emit(GameEvent::ResourceLost {
                player,
                resource,
                amount,
            });
        }
    }

    /// `BuildBoat`'s price (ADV-SHY-003, E08 T84b2; increment 9's design note §14): the
    /// adventure's checks ([`AdventureState::boat_price`]: the Shipyard known to `player`, its or
    /// an ally's, with a free boat tile), then the treasury's (GAM-RES-001), so a rejected command
    /// changes nothing.
    ///
    /// # Errors
    ///
    /// The adventure's error, then [`GameCommandError::CannotPay`].
    // rule: ADV-SHY-003
    pub(crate) fn boat_price<'r>(
        &self,
        rules: &'r GameRuleset,
        player: PlayerId,
        object_type: ObjectTypeId,
        anchor: Pos,
    ) -> Result<&'r [(ResourceId, u32)], GameCommandError> {
        let price = self
            .adventure
            .boat_price(rules.adventure(), player, object_type, anchor)
            .map_err(GameCommandError::Adventure)?;
        if !self.can_pay(player, price) {
            return Err(GameCommandError::CannotPay);
        }
        Ok(price)
    }

    /// Whether `player`'s treasury can pay `price` (GAM-RES-001): it holds each resource's
    /// amount (a player not in the game holds none).
    pub(crate) fn can_pay(&self, player: PlayerId, price: &[(ResourceId, u32)]) -> bool {
        self.treasuries.can_pay(player, price)
    }

    /// A player's treasury, by resource in the core's order, if the player exists (GAM-RES-001).
    pub fn treasury(&self, player: PlayerId) -> Option<&[u32]> {
        self.treasuries.of(player)
    }

    /// A hero's details (GAM-HER-001), if the game has the hero.
    pub fn hero(&self, hero: HeroId) -> Option<&HeroDetails> {
        self.heroes
            .get(usize::from(hero.raw()))
            .map(|details| &**details)
    }

    /// The game as if the artifact at `place` were off `hero` (GAM-HER-004; E24 M6 T3c2a, the map
    /// client's `docs/epics/E24-design-m6.md` §6.12): a copy a screen reads while its owner holds
    /// that artifact on the mouse's cursor, never played. The original's hero screen takes a
    /// picked-up artifact off the hero (`hero_remove_artifact` 0x4E2BD0) and draws its facts
    /// without it (`hero_screen_redraw_stats` 0x4E16D0); the engine's moves stay whole
    /// (HER-ART-005), so the held artifact is the client's and this copy its facts' source (the
    /// hero model's own removal, [`HeroChange::RemoveArtifact`]). None when the game has no such
    /// hero or no artifact is there.
    #[must_use]
    pub fn artifact_off(
        &self,
        rules: &GameRuleset,
        hero: HeroId,
        place: ArtifactPlace,
    ) -> Option<Self> {
        self.hero_changed(rules, hero, &[HeroChange::RemoveArtifact(place)])
    }

    /// The game as if `changes` were made of `hero`'s details, in order ([`Self::artifact_off`]'s
    /// copy, never played); none when the game has no such hero or one of them is refused.
    pub(crate) fn hero_changed(
        &self,
        rules: &GameRuleset,
        hero: HeroId,
        changes: &[HeroChange],
    ) -> Option<Self> {
        let mut details = self.hero(hero)?.clone();
        for &change in changes {
            check_change(&details, rules.core(), change).ok()?;
            apply_change(&mut details, rules.core(), change);
        }
        Some(self.with_heroes([(hero, details)]))
    }

    /// The game with `heroes`' details as given ([`Self::artifact_off`]'s copy, never played): each
    /// of the game's.
    pub(crate) fn with_heroes(
        &self,
        heroes: impl IntoIterator<Item = (HeroId, HeroDetails)>,
    ) -> Self {
        let mut copy = self.clone();
        let store = Arc::make_mut(&mut copy.heroes);
        for (hero, details) in heroes {
            // The hero is there: its caller read its details.
            store[usize::from(hero.raw())] = Arc::new(details);
        }
        copy
    }

    /// The biographies the map gives its heroes (GAM-HER-008; E24 L5): server-only but for
    /// [`crate::biography`]'s answer.
    pub(crate) fn biographies(&self) -> &Biographies {
        self.progression.biographies()
    }

    /// The heroes' looks the map gives (GAM-HER-006, E24 M6 T3a): each hero's own name and
    /// portrait by id, the disposed heroes' by type ([`HeroLooks::of`]).
    #[must_use]
    pub fn hero_looks(&self) -> &Arc<HeroLooks> {
        self.progression.looks()
    }

    /// The sex the map gave a hero (GAM-BAT-012, E08 T54), `None` for its type's own or a hero
    /// the game does not have.
    pub fn hero_sex(&self, hero: HeroId) -> Option<HeroSex> {
        self.progression.sex(hero)
    }

    /// The store of heroes (GAM-HER-001): every hero's details, by id. A context reads them by
    /// reference through the hero model (ADR-0017 point 1).
    pub fn heroes(&self) -> &[Arc<HeroDetails>] {
        &self.heroes
    }

    /// The store of towns (ADR-0028 point 4, E09 T7b2a): every town's record and static part by
    /// `TownId`, the static map's towns in object order.
    pub fn towns(&self) -> &Towns {
        &self.towns
    }

    /// The store of towns to write (E09 T18b1): the town context's commands (`town::command`)
    /// write it through the store's own writes.
    pub(crate) fn towns_mut(&mut self) -> &mut Towns {
        &mut self.towns
    }

    /// The scenario's level limit (HER-EXP-003; E08 T29): 0 none.
    pub fn level_limit(&self) -> u8 {
        self.progression.level_limit()
    }

    /// The secondary skills the scenario bans (HER-LVL-003; E08 T29), in id order.
    pub fn banned_skills(&self) -> &[SkillId] {
        self.progression.banned()
    }

    /// The hero pool (TWN-SET-005, E09 T7b1).
    pub(crate) fn pool(&self) -> &HeroPool {
        &self.pool
    }

    /// The tavern's rumour's block (GAM-RUM-001; E24 M6 T6c1a), kept in the pool's: none without
    /// the rumours' parameters.
    pub(crate) fn rumours(&self) -> Option<&crate::rumour::Rumours> {
        self.pool.rumours()
    }

    /// Sets the tavern's rumour's block (the build's and each week's draw, GAM-RUM-001): the pool
    /// copied first when a fork shares it.
    pub(crate) fn set_rumours(&mut self, rumours: crate::rumour::Rumours) {
        Arc::make_mut(&mut self.pool).set_rumours(rumours);
    }

    /// What the taverns write (E09 T37a, TWN-TAV-002): the pool, the store of heroes, the level
    /// seeds and the taverns' stream.
    pub(crate) fn taverns(&mut self) -> town::tavern::Parts<'_> {
        town::tavern::Parts {
            pool: &mut self.pool,
            heroes: &mut self.heroes,
            progression: &mut self.progression,
            draws: &mut self.taverns_rng,
        }
    }

    /// What a hire's replacement writes (E09 T38a1, TWN-TAV-004): the taverns' parts
    /// ([`Self::taverns`]) with the hirer's stream in place of the taverns' (ADR-0017 point 4).
    pub(crate) fn taverns_for(&mut self, player: PlayerId) -> town::tavern::Parts<'_> {
        town::tavern::Parts {
            pool: &mut self.pool,
            heroes: &mut self.heroes,
            progression: &mut self.progression,
            draws: &mut self.players[player.index()].rng,
        }
    }

    /// The adventure context's state.
    pub const fn adventure(&self) -> &AdventureState {
        &self.adventure
    }

    /// The adventure state to change, with the store of heroes it reads (E08 T20a2b).
    pub(crate) fn adventure_with_heroes(&mut self) -> (&mut AdventureState, &[Arc<HeroDetails>]) {
        (&mut self.adventure, &self.heroes)
    }

    /// The adventure state to change with the store of towns (E09 T68c: the towns' sea points
    /// the town lane counts, [`town::lighthouse::changed`]).
    pub(crate) fn adventure_and_towns(&mut self) -> (&mut AdventureState, &Towns) {
        (&mut self.adventure, &self.towns)
    }

    /// The adventure state to change for a command or a rest of `player`'s, with the store of
    /// heroes it reads and `player`'s stream, from which the adventure draws what a visit draws
    /// (ADR-0017 point 4, ADV-TEL-003; E08 T105a1: the visitor's stream).
    pub(crate) fn adventure_for(
        &mut self,
        player: PlayerId,
    ) -> (&mut AdventureState, &[Arc<HeroDetails>], &mut Rng) {
        let stream = &mut self.players[player.index()].rng;
        (&mut self.adventure, &self.heroes, stream)
    }

    /// The adventure state and the store of towns to change, with the stream a town's draw takes
    /// (E09 T26b, the town epic's design note §44, §45: a neutral garrison's week and a Portal of
    /// Summoning's draw): the towns' stream ([`town::Draws::Towns`], ADR-0017 point 4, E09
    /// decision 75) or a player's ([`town::Draws::Player`]: a command's build, a flag, a capture).
    pub(crate) fn town_draws(
        &mut self,
        draws: town::Draws,
    ) -> (&mut AdventureState, &mut Towns, &mut Rng) {
        let stream = match draws {
            town::Draws::Towns => &mut self.towns_rng,
            town::Draws::Player(player) => &mut self.players[player.index()].rng,
        };
        (&mut self.adventure, &mut self.towns, stream)
    }

    /// The canonical state hash (ADR-0003 point 12): content only. It covers the seed and the
    /// streams, so it never reaches a client (ADR-0017 point 5).
    pub fn state_hash(&self) -> u64 {
        hash_of(self)
    }
}

impl CanonicalHash for GameState {
    /// Encoding v24 (E09 T7b2a; v1 was E08 T6b's, v2 T13's, v3 T14b's, v4 T15a's, v5 T18b's, v6
    /// T19a's, v7 T20b1's, v8 T21a's, v9 T27's, v10 T29's, v11 T30's, v12 T49a's, v13 T51b's, v14
    /// T54's, v15 T60a's, v16 T62a's, v17 T62b1's, v18 T63a's, v19 T63b's, v20 T72's, v21
    /// T84a's, v22 T85b's, v23 E09 T7b1's): version; the master seed; the day; since v22 the month's kind
    /// ([`MonthKind`]'s encoding); since v30 (E09 T26a2) the week's kind ([`WeekKind`]'s
    /// encoding) and whether the map is RoE's; the map's timed events (length, then each:
    /// [`hash_event`]);
    /// the running group's index; the schedule (groups as
    /// length + player ids); the players (colour, since v14 whether it counts as human, acting,
    /// stream state); since v2 the treasuries (the
    /// resource kinds, then every player's amounts as length and entries); since v3 the open
    /// decisions in opening order, as length and entries: since v6 first the decision's kind, 0
    /// an offer, 1 a battle; an offer's owner, hero, object type, anchor, since v4 the offer's
    /// kind, 0 a reveal, 1 a passage, since v7 2 a join, 3 a join for gold, 4 a flight, since v8
    /// 5 a guarded pile's fight, since v16 6 a gift's price, 7 a find's question, since v17 8
    /// Pandora's Box's question, 9 the Pyramid's, since E08 T84b2 10 a Shipyard's boat (no version
    /// moved: no earlier state holds one), since E08 T95a1 11 the hire question (no version moved,
    /// as the boat's), since E08 T95a2 12 a dwelling's guards' question (no version moved, as the
    /// boat's), then a reveal's, a join for gold's, a gift's or a boat's price as length and
    /// resource–amount pairs, a hire question's creatures as length and each, a guards' question's
    /// creature and count word, from v7 to v18
    /// whether a guard's visit waits for the answer;
    /// a battle's owners and heroes by side (each 0 for none, else 1 and the id), tile and battle
    /// state hash; since v11 (E08 T30) 2 a level-up: its owner, hero, new level, primary skill
    /// (0 attack to 3 knowledge), its two offers, the offers' levels after it (Wisdom's, a
    /// school's); since v13 (E08 T51b) 3 a meeting: its owner, the visitor, the visited hero; 4 an
    /// army dialog: its owner, its hero, the group (length, then each stack's slot, creature and
    /// count), since v21 (E08 T84a) its holder (0 a join's, 1 a mine's and its object index);
    /// since v18 (E08 T63a) 5 a choice: its owner, hero, object type, anchor, 0 a chest
    /// (its gold's resource and amount, its experience) or 1 two primary skills (each, the amount,
    /// the price, whether it may be left), in v18 whether a guard's visit waits; 6 a University:
    /// its owner, hero, object type, anchor (since v42, E09 T59b1, its place's tag first: 0 a map
    /// object's type and anchor, 1 a town's id), its skills (length, then each), its price, in v18
    /// whether a guard's visit waits; since v25 (E08 T95b) 7 a hire dialog: its owner, its target
    /// (0 a hero and its id), its source (0 an object: its index, type and anchor); since v29 (E08
    /// T114a2) 8 a map garrison's exchange: its owner, its hero, the garrison's object index (a
    /// `u32`), type and anchor; since v19 (E08 T63b) the rests in holding order, as length
    /// and entries ([`Held`]'s encoding); the game's stream; since v30 the towns' stream; since v33 (E09 T37a) the taverns' stream;
    /// since v5 the store of heroes
    /// (length, then each hero's details by id, [`hash_details`]); since v23 (E09 T7b1) the hero
    /// pool (`HeroPool`'s encoding: the number of types, then each type's status, 0 free, 1 taken
    /// and the colour, 2 a prisoner's, 3 out, since v33 4 offered, and its colour mask, since v33
    /// its record and away record, then each player's faction and tavern slots); since v24 (E09 T7b2a) the
    /// store of towns (`h3_towns::Towns`' encoding: the town state hash version, the number of
    /// towns, each town's faction and ever-built and forbidden sets in `TownId` order, then each
    /// town's static part, its name and events); since v10 (E08 T29) the
    /// heroes' progression (the level limit, the banned skills, the level seeds, since v14 the
    /// heroes' sexes, since v47 the heroes' looks: [`Progression`]'s encoding); the adventure
    /// state's hash. Since v43 (E10 T4) each player's defeat after its acting flag (0 for none,
    /// else 1, the day and the reason's tag: [`Defeat`]'s encoding) and its days without a town
    /// (0 for none, else 1 and the days), and the game's result after the players (0 for none,
    /// else 1 and [`GameResult`]'s encoding), then whether a player was human at the build and the
    /// fixtures' switch (since E10 T10c its byte's bit 1 a Grail finder, its id after it). Since
    /// v44 (E10 T10a2) the settled conditions and their latches after the fixtures' switch
    /// ([`Conditions`]' encoding).
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u32(GAME_STATE_HASH_VERSION);
        h.write_u64(self.seed);
        h.write_u32(self.day);
        self.month.hash_into(h);
        self.week.hash_into(h);
        h.write_bool(self.progression.is_roe());
        // v52 (E24 L5): the month's and the week's names.
        for name in [self.month_name(), self.week_name()] {
            h.write_u8(u8::from(name.is_some()));
            name.into_iter().for_each(|name| h.write_u8(name));
        }
        let events = self.events();
        h.write_len(events.len());
        for event in events {
            hash_event(event, h);
        }
        h.write_len(self.group);
        h.write_len(self.groups.len());
        for group in &self.groups {
            h.write_len(group.len());
            for player in group {
                h.write_u8(player.raw());
            }
        }
        h.write_len(self.players.len());
        for player in &self.players {
            h.write_u8(player.colour);
            h.write_bool(player.human);
            // v41 (E10 T3a): its team.
            h.write_u8(player.team);
            h.write_bool(player.acting);
            // v50 (E24 M8 T6c): its Quick Combat setting.
            h.write_bool(player.quick_combat);
            // v43 (E10 T4): its defeat and its days without a town. E10 T15a (v45's encoding
            // extended, an unset player's unchanged): the days' byte's bit 1 marks a handicap,
            // bit 2 a drawn bonus, each after the days in that order.
            hash_option(player.defeated.as_ref(), h);
            let handicap = match player.handicap {
                Handicap::None => None,
                Handicap::Mild => Some(1),
                Handicap::Severe => Some(2),
            };
            let bonus = player.bonus.map(|bonus| match bonus {
                Bonus::Artifact => 0,
                Bonus::Gold => 1,
                Bonus::Resource => 2,
            });
            h.write_u8(
                u8::from(player.days_without_town.is_some())
                    | u8::from(handicap.is_some()) << 1
                    | u8::from(bonus.is_some()) << 2,
            );
            for byte in [player.days_without_town, handicap, bonus]
                .into_iter()
                .flatten()
            {
                h.write_u8(byte);
            }
            player.rng.hash_into(h);
        }
        // v43 (E10 T4): the game's result, whether a player was human at the build and the
        // fixtures' switch (E10 decision 26).
        hash_option(self.result.map(Ended::result).as_ref(), h);
        h.write_bool(self.human_at_build);
        // E10 T10c (v45's encoding extended, no earlier state hashing otherwise): the switch's
        // byte's bit 1 marks a Grail finder, whose id follows.
        let finder = self.grail_finder();
        // E24 M6 T9 (v51's encoding extended the same way): its bit 2 a network game with allies.
        h.write_u8(self.switches | u8::from(finder.is_some()) << 1);
        if let Some(finder) = finder {
            h.write_u8(finder.raw());
        }
        // v44 (E10 T10a2): the settled conditions and their latches.
        self.conditions().hash_into(h);
        self.treasuries.hash_into(h);
        let decisions = self.decisions.as_deref().unwrap_or_default();
        h.write_len(decisions.len());
        for decision in decisions {
            match decision {
                Decision::Offer { owner, offer } => {
                    h.write_u8(0);
                    h.write_u8(owner.raw());
                    h.write_u16(offer.hero.raw());
                    offer.object_type.hash_into(h);
                    offer.anchor.hash_into(h);
                    let (tag, price) = match &offer.kind {
                        OfferKind::Reveal { price } => (0, Some(price)),
                        OfferKind::Pass => (1, None),
                        OfferKind::Join => (2, None),
                        OfferKind::JoinForGold { price } => (3, Some(price)),
                        OfferKind::Pursue => (4, None),
                        OfferKind::Fight => (5, None),
                        OfferKind::Gift { price } => (6, Some(price)),
                        OfferKind::Search => (7, None),
                        OfferKind::OpenBox => (8, None),
                        OfferKind::SearchPyramid => (9, None),
                        OfferKind::Boat { price } => (10, Some(price)),
                        OfferKind::Hire { .. } => (11, None),
                        OfferKind::Guarded { .. } => (12, None),
                        OfferKind::Quest { price, .. } => (13, Some(price)),
                    };
                    h.write_u8(tag);
                    if let Some(price) = price {
                        hash_price(price, h);
                    }
                    match &offer.kind {
                        // E08 T95a1: the hire question's creatures, their number then each.
                        OfferKind::Hire { creatures } => {
                            h.write_len(creatures.len());
                            for creature in creatures {
                                creature.hash_into(h);
                            }
                        }
                        // E08 T95a2: the guards' question's creature and count word.
                        OfferKind::Guarded {
                            creature,
                            count_word,
                        } => {
                            creature.hash_into(h);
                            h.write_u8(*count_word);
                        }
                        // E12 T15a: a quest's question's reward, whether there is one, then it.
                        OfferKind::Quest { reward, .. } => {
                            h.write_bool(reward.is_some());
                            if let Some(reward) = reward {
                                reward.hash_into(h);
                            }
                        }
                        _ => {}
                    }
                }
                Decision::Battle(battle) => {
                    h.write_u8(1);
                    battle.hash_into(h);
                }
                Decision::LevelUp {
                    owner,
                    view,
                    offered,
                } => {
                    h.write_u8(2);
                    h.write_u8(owner.raw());
                    h.write_u16(view.hero.raw());
                    h.write_u8(view.level);
                    h.write_u8(view.primary as u8);
                    // The offers' levels (E24 M6 T3a) follow from the hero's skills, which the
                    // store of heroes' encoding holds: not repeated.
                    for skill in view.offers {
                        skill.hash_into(h);
                    }
                    h.write_u8(offered.wisdom);
                    h.write_u8(offered.school);
                }
                Decision::Meeting {
                    owner,
                    heroes,
                    trade,
                } => {
                    h.write_u8(3);
                    h.write_u8(owner.raw());
                    for hero in heroes {
                        h.write_u16(hero.raw());
                    }
                    // Who acts in a trade (E24 M6 T9, GAM-TEM-005): 0 none, 1 the visitor's
                    // owner, 2 the visited hero's; written in a network game with allies alone.
                    if self.is_networked() {
                        h.write_u8(trade.map_or(0, |visited| 1 + u8::from(visited)));
                    }
                }
                Decision::ArmyDialog {
                    owner,
                    hero,
                    group,
                    holder,
                } => {
                    h.write_u8(4);
                    h.write_u8(owner.raw());
                    h.write_u16(hero.raw());
                    h.write_len(group.len());
                    for stack in group {
                        h.write_u8(stack.slot);
                        stack.creature.hash_into(h);
                        h.write_u32(stack.count);
                    }
                    match holder {
                        Holder::Join => h.write_u8(0),
                        Holder::Mine(mine) => {
                            h.write_u8(1);
                            h.write_len(*mine);
                        }
                    }
                }
                Decision::Choice { owner, choice } => {
                    h.write_u8(5);
                    h.write_u8(owner.raw());
                    h.write_u16(choice.hero.raw());
                    choice.object_type.hash_into(h);
                    choice.anchor.hash_into(h);
                    match &choice.kind {
                        ChoiceKind::Chest { gold, experience } => {
                            h.write_u8(0);
                            gold.0.hash_into(h);
                            h.write_u32(gold.1);
                            h.write_u32(*experience);
                        }
                        ChoiceKind::Primary {
                            skills,
                            amount,
                            price,
                            leave,
                        } => {
                            h.write_u8(1);
                            for skill in skills {
                                h.write_u8(*skill as u8);
                            }
                            h.write_u8(*amount);
                            hash_price(price, h);
                            h.write_bool(*leave);
                        }
                    }
                }
                Decision::University { owner, visit } => {
                    h.write_u8(6);
                    h.write_u8(owner.raw());
                    h.write_u16(visit.hero.raw());
                    match visit.place {
                        UniversityPlace::Object {
                            object_type,
                            anchor,
                        } => {
                            h.write_u8(0);
                            object_type.hash_into(h);
                            anchor.hash_into(h);
                        }
                        UniversityPlace::Town(town) => {
                            h.write_u8(1);
                            h.write_u16(town.raw());
                        }
                    }
                    h.write_len(visit.skills.len());
                    for skill in &visit.skills {
                        skill.hash_into(h);
                    }
                    hash_price(&visit.price, h);
                }
                Decision::Hire { owner, dialog } => {
                    h.write_u8(7);
                    h.write_u8(owner.raw());
                    match dialog.target {
                        HireTarget::Hero(hero) => {
                            h.write_u8(0);
                            h.write_u16(hero.raw());
                        }
                        // E09 T27 (game state hash v32).
                        HireTarget::Garrison(town) => {
                            h.write_u8(1);
                            h.write_u16(town.raw());
                        }
                    }
                    match dialog.source {
                        HireSource::Object {
                            index,
                            object_type,
                            anchor,
                        } => {
                            h.write_u8(0);
                            h.write_len(index);
                            object_type.hash_into(h);
                            anchor.hash_into(h);
                        }
                        HireSource::Town { town, index } => {
                            h.write_u8(1);
                            h.write_u16(town.raw());
                            h.write_u8(index);
                        }
                        HireSource::Portal { town } => {
                            h.write_u8(2);
                            h.write_u16(town.raw());
                        }
                    }
                }
                Decision::Exchange { owner, exchange } => {
                    h.write_u8(8);
                    h.write_u8(owner.raw());
                    h.write_u16(exchange.hero.raw());
                    h.write_u32(exchange.garrison);
                    exchange.object_type.hash_into(h);
                    exchange.anchor.hash_into(h);
                }
                // E09 T39a (game state hash v34).
                Decision::Tavern { owner, visit } => {
                    h.write_u8(9);
                    h.write_u8(owner.raw());
                    h.write_u16(visit.hero.raw());
                    visit.object_type.hash_into(h);
                    visit.anchor.hash_into(h);
                    visit.entrance.hash_into(h);
                }
                // E08 T133b (game state hash v35); the hero an option and the place's tag since
                // E09 T58a1 (v40, the town lane's, `cross-lane`).
                Decision::Market { owner, visit } => {
                    h.write_u8(10);
                    h.write_u8(owner.raw());
                    match visit.hero {
                        None => h.write_u8(0),
                        Some(hero) => {
                            h.write_u8(1);
                            h.write_u16(hero.raw());
                        }
                    }
                    match visit.place {
                        MarketPlace::Object {
                            index,
                            object_type,
                            anchor,
                        } => {
                            h.write_u8(0);
                            h.write_len(index);
                            object_type.hash_into(h);
                            anchor.hash_into(h);
                        }
                        MarketPlace::Town(town) => {
                            h.write_u8(1);
                            h.write_u16(town.raw());
                        }
                    }
                }
                // E08 T134a (game state hash v36).
                Decision::Altar { owner, visit } => {
                    h.write_u8(11);
                    h.write_u8(owner.raw());
                    h.write_u16(visit.hero.raw());
                    h.write_len(visit.index);
                    visit.object_type.hash_into(h);
                    visit.anchor.hash_into(h);
                }
                // E08 T134b1 (game state hash v37).
                Decision::HillFort { owner, visit } => {
                    h.write_u8(12);
                    h.write_u8(owner.raw());
                    h.write_u16(visit.hero.raw());
                    h.write_len(visit.index);
                    visit.object_type.hash_into(h);
                    visit.anchor.hash_into(h);
                }
                // F5 (game state hash v46).
                Decision::Walk { owner, walk, taken } => {
                    h.write_u8(13);
                    h.write_u8(owner.raw());
                    h.write_len(*taken);
                    walk.hash_into(h);
                }
            }
        }
        h.write_len(self.rests.len());
        for held in &self.rests {
            held.hash_into(h);
        }
        self.rng.hash_into(h);
        self.towns_rng.hash_into(h);
        self.taverns_rng.hash_into(h);
        h.write_len(self.heroes.len());
        for details in self.heroes.iter() {
            hash_details(details, h);
        }
        self.pool.hash_into(h);
        self.towns.hash_into(h);
        self.progression.hash_into(h);
        h.write_u64(self.adventure.state_hash());
    }
}

/// What the calendar reads that never changes after the build: the map's timed events (GAM-CAL-004,
/// E08 T85b) and, since E09 T18c, whether a town has events and the town events that fired inside
/// the build (TWN-EVT-001; since E09 T92a every event the build's turn start told); since E10
/// T10a2 the scenario's settled conditions and their latches, which only a test's latch writes
/// (from E10 T10b1, copying the block). One block, as the towns' events' facts joined it: a field
/// of their own cost the XL fork workloads 19 to 22 Ir a fork (+0.5 %; inline, or an
/// `Option<Arc>`), in this block none on a map without them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Calendar {
    /// The map's timed events in the map's order (the setup's).
    events: Vec<TimedEventSetup>,
    /// Whether a town of the map has events.
    town_events: bool,
    /// The events the first group's turn start on day 1 told, whole and in order, but its
    /// `TurnStarted` ([`GameState::start_events`]; E09 T18c, its town events alone until E09
    /// T92a). What the build told nobody, kept for a server's opening; no rule reads it, so the
    /// hash leaves it out (it follows from the setup).
    start_events: Vec<GameEvent>,
    /// The scenario's conditions as the build settled them, with their latches (GAM-VIC-001,
    /// -002; E10 T10a2, increment 2's design note §24, §25): the victory and the loss the tests
    /// read from E10 T10b1, the players whose tests met them until the check.
    conditions: Conditions,
}

impl Calendar {
    /// The setup's timed events, whether a town of `towns` has events and the settled
    /// `conditions`; none for a map with no event and the standard victory and loss.
    fn new(setup: &GameSetup, towns: &Towns, conditions: Conditions) -> Option<Arc<Self>> {
        let town_events = (0..=u16::MAX)
            .map(TownId::new)
            .map_while(|town| towns.town_static(town))
            .any(|s| !s.events.is_empty());
        let special = conditions != Conditions::default();
        (town_events || !setup.events.is_empty() || special).then(|| {
            Arc::new(Self {
                events: setup.events.clone(),
                town_events,
                start_events: Vec::new(),
                conditions,
            })
        })
    }
}

/// The build's sink (E09 T18c; whole since E09 T92a): keeps what the first group's turn start
/// tells ([`GameState::start_events`]), so its told views are computed as a later turn start's
/// ([`Sink::RECORDS`]); its `TurnStarted` left out, as the turn under way tells it.
struct StartSink(Vec<GameEvent>);

impl Sink for StartSink {
    fn emit(&mut self, event: GameEvent) {
        if !matches!(event, GameEvent::TurnStarted { .. }) {
            self.0.push(event);
        }
    }
}

/// A price in the game state's hash (v18): its length, then each resource and amount.
/// A timed event (game state hash v22, E08 T85b): its players (length, then each id), whether it
/// fires for a human and for a computer player, its first day, its interval, its resources
/// (length, then each resource and amount), its message's index.
fn hash_event(event: &TimedEventSetup, h: &mut StateHasher) {
    h.write_len(event.players.len());
    for player in &event.players {
        h.write_u8(player.raw());
    }
    h.write_bool(event.human);
    h.write_bool(event.computer);
    h.write_u16(event.first_day);
    h.write_u16(event.interval);
    h.write_len(event.resources.len());
    for &(resource, amount) in &event.resources {
        resource.hash_into(h);
        h.write_i32(amount);
    }
    h.write_u16(event.message);
}

/// An option's encoding in the state's hash: 0 for none, else 1 and the value's (E10 T4).
fn hash_option<T: CanonicalHash>(value: Option<&T>, h: &mut StateHasher) {
    match value {
        None => h.write_u8(0),
        Some(value) => {
            h.write_u8(1);
            value.hash_into(h);
        }
    }
}

fn hash_price(price: &[(ResourceId, u32)], h: &mut StateHasher) {
    h.write_len(price.len());
    for (resource, amount) in price {
        resource.hash_into(h);
        h.write_u32(*amount);
    }
}

/// A hero's details in the game state's hash (v5; v9: the offers' levels after the experience;
/// v12: the worn artifacts by position; v15: the battle bonuses): hero type, level, experience, the levels at which
/// Wisdom and a school were last offered, the primary skills, the secondary skills (length, then
/// skill and level), the worn positions (length, then per position 0 for empty, else 1 and the
/// artifact), the backpack (length, then the artifacts), the learned spells (length, then spell),
/// the spell points, and since v15 the battle bonuses (morale, luck, the once-marks);
/// an artifact is its type and spell, 0 for none, else 1 and the spell.
fn hash_details(details: &HeroDetails, h: &mut StateHasher) {
    details.hero_type.hash_into(h);
    h.write_u8(details.level);
    h.write_u32(details.experience);
    h.write_u8(details.offered.wisdom);
    h.write_u8(details.offered.school);
    h.write_bytes(&details.primary);
    h.write_len(details.skills.len());
    for (skill, level) in &details.skills {
        skill.hash_into(h);
        h.write_u8(*level);
    }
    h.write_len(details.worn.len());
    for item in &details.worn {
        match item {
            None => h.write_u8(0),
            Some(item) => {
                h.write_u8(1);
                hash_artifact(item, h);
            }
        }
    }
    h.write_len(details.backpack.len());
    for item in &details.backpack {
        hash_artifact(item, h);
    }
    h.write_len(details.spells.len());
    for spell in &details.spells {
        spell.hash_into(h);
    }
    h.write_u16(details.mana);
}

/// An artifact in a hero's details' hash: its type, then 0 for no spell, else 1 and the spell.
fn hash_artifact(&ArtifactInstance { artifact, spell }: &ArtifactInstance, h: &mut StateHasher) {
    artifact.hash_into(h);
    match spell {
        None => h.write_u8(0),
        Some(spell) => {
            h.write_u8(1);
            spell.hash_into(h);
        }
    }
}

#[cfg(test)]
impl GameState {
    /// Sets `player`'s amount of `resource` (tests of prices a treasury can or cannot pay).
    pub(crate) fn set_resource(&mut self, player: PlayerId, resource: ResourceId, amount: u32) {
        let held = self
            .treasury(player)
            .and_then(|held| held.get(usize::from(resource.raw())).copied())
            .unwrap_or_default();
        self.treasuries.pay(player, resource, held);
        self.treasuries.gain(player, resource, amount);
    }

    /// Sets `hero`'s spell points (tests of the day's regain, E08 T85b).
    pub(crate) fn set_mana(&mut self, hero: HeroId, mana: u16) {
        let store = Arc::make_mut(&mut self.heroes);
        Arc::make_mut(&mut store[usize::from(hero.raw())]).mana = mana;
    }

    /// Sets `hero`'s backpack (tests of a tavern hero's fill, E09 T37a).
    pub(crate) fn set_backpack(&mut self, hero: HeroId, backpack: Vec<ArtifactInstance>) {
        let store = Arc::make_mut(&mut self.heroes);
        Arc::make_mut(&mut store[usize::from(hero.raw())]).backpack = backpack;
    }

    /// Sets `hero`'s learned spells (tests of a hire's parts, E09 T38a1).
    pub(crate) fn set_spells(&mut self, hero: HeroId, spells: Vec<h3_content::SpellId>) {
        let store = Arc::make_mut(&mut self.heroes);
        Arc::make_mut(&mut store[usize::from(hero.raw())]).spells = spells;
    }

    /// Sets `player`'s returning mark of `slot` (tests of the week's release and the marks' clears,
    /// E09 T37a; a return sets it from E09 T38b).
    pub(crate) fn set_returning(&mut self, player: PlayerId, slot: usize) {
        let pool = Arc::make_mut(&mut self.pool);
        (pool.tavern_mut(player).into_iter()).for_each(|tavern| tavern.returning[slot] = true);
    }

    /// Replaces the schedule (tests of turn groups larger than sequential play) and restarts the
    /// first group's turn (its players' timed and town events fire again: such tests have none).
    pub(crate) fn set_schedule(&mut self, rules: &GameRuleset, groups: Vec<Vec<PlayerId>>) {
        for player in &mut self.players {
            player.acting = false;
        }
        self.groups = groups;
        self.group = 0;
        self.start_group(rules, &mut crate::command::NoopSink, false);
    }

    /// The master seed.
    pub(crate) const fn seed(&self) -> u64 {
        self.seed
    }

    /// A hero's level seed (GAM-HER-002).
    pub(crate) fn level_seed(&self, hero: HeroId) -> u8 {
        self.progression.seed(hero)
    }

    /// Whether two games share their hero pool (a fork's is shared until a write copies it).
    pub(crate) fn shares_pool(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.pool, &other.pool)
    }

    /// Whether two games share their progression (a fork's is shared, not copied).
    pub(crate) fn shares_progression(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.progression, &other.progression)
    }

    /// A player's stream as it stands.
    pub(crate) fn stream(&self, player: PlayerId) -> Rng {
        self.players[player.index()].rng.clone()
    }

    /// The number of held rests (GAM-DEC-007).
    pub(crate) fn held_rests(&self) -> usize {
        self.rests.len()
    }

    /// Drops every held rest (GAM-DEC-007), for the hash's test.
    pub(crate) fn drop_rests(&mut self) {
        self.rests.clear();
    }
}
