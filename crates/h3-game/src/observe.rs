//! What a viewer may know of the whole game (ADR-0017 points 1 and 2, E08 T8b1;
//! `docs/06-security.md`, "Information hiding"): the game's public facts (the day, since E08 T85b the
//! month's kind, the players' colours, whose turn is running), the viewer's own treasury (E08 T13a; other players' never
//! show), since E08 T85b the timed events that fired at its turn start today, and open decision (T14b; since T30 an offer or a level-up, since T51b a meeting or an
//! army dialog, since T63a a choice or a University, since T95b a hire dialog), the heroes it sees with their types and its own heroes'
//! details (T18b, GAM-HER-001; since E12 T32 another player's hero's quick view, ADV-INF-007), each context's observation for the viewer (since T19a its
//! battle's, as its side sees it; since E09 T8c1 the towns it sees, TWN-VEW-001 to -003; since E08
//! T114b the map garrisons it sees, ADV-GAR-006; since E10 T10a2b the scenario's conditions,
//! GAM-VIC-001; since E12 T17 its quest log, ADV-QST-011), and the projection of the game's events. The seed, the streams and the state hash never show
//! (ADR-0017 point 5).

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cell::OnceCell;

use h3_adventure::{
    AdventureObservation, AdventureReveal, AltarOffers, BitGrid, Choice, GarrisonHeroView,
    HeroView, HillFortRow, HireSource, HireTarget, MarketOffers, MarketPlace, ObjectTypeId, Offer,
    OfferKind, Pos, QuestLogEntry, UniversityVisit, Viewers,
};
use h3_content::{CreatureTypeId, FactionId, HeroTypeId, ResourceId, SkillId};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::{HeroDetails, PrimarySkill, SlotState, gained_experience};

use crate::command::GameEvent;
use crate::conditions::ConditionsView;
use crate::end::{Defeat, EndTown, GameResult, Score};
use crate::facts::{HeroFacts, hero_facts_of, own_facts};
use crate::garrisons::{MapGarrisonView, garrison_views, lost_garrisons, revealed};
use crate::glance::{HeroQuickView, quick_view};
use crate::looks::HeroLooks;
use crate::town::puzzle::ObeliskCount;
use crate::town::tavern::TavernHeroView;
use crate::town::view::{TownView, town_views, views_of};
use crate::{Bonus, BonusArtifact, GameRuleset, GameState, Handicap, MonthKind, Trade, WeekKind};

/// Who an observation or an event's projection is for (ADR-0017 point 2). The spectator, who
/// sees public facts only, comes with the server lane as an additive variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Viewer {
    /// A player: what it may know.
    Player(PlayerId),
}

/// What one viewer may know of a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameObservation {
    /// The player this observation is for.
    pub viewer: PlayerId,
    /// The day, from 1.
    pub day: u32,
    /// The month's kind (GAM-CAL-003, E08 T85b): public, as the original's month's message.
    pub month: MonthKind,
    /// The week's kind (TWN-GRO-002, E09 T26a2): public, as the original's week's message.
    pub week: WeekKind,
    /// A normal month's name (GAM-CAL-005; E24 L5, [`GameState::month_name`]): public.
    pub month_name: Option<u8>,
    /// A normal week's name ([`GameState::week_name`]): public.
    pub week_name: Option<u8>,
    /// The players, by id.
    pub players: Vec<PlayerView>,
    /// The players of the group whose turn is running.
    pub turn_group: Vec<PlayerId>,
    /// The viewer's treasury, by resource in the core's order (GAM-RES-001); empty for a viewer
    /// that is not a player of the game.
    pub treasury: Vec<u32>,
    /// The map's timed events that fired at the viewer's turn start today, by their messages in
    /// the map's order (GAM-CAL-004, E08 T85b: [`GameState::events_today`]); empty before its
    /// turn starts. Day 1's fire inside the build, which keeps what they told for a server's
    /// opening ([`GameState::start_events`], E09 T92a). Other players' never show.
    pub events_today: Vec<u16>,
    /// The viewer's first open decision but a battle (GAM-DEC-001, E08 T14b; GAM-DEC-002, T30;
    /// GAM-DEC-003, GAM-DEC-004, T51b; GAM-DEC-005, GAM-DEC-006, T63a; GAM-DEC-008, T95b): an
    /// offer, its object named by type and anchor, with its price, a level-up with its offers, a
    /// meeting's two heroes, an army dialog's hero and group, a choice, a University with its
    /// slots, or a hire dialog with its creatures; other
    /// players' never show. While it is open the viewer's only legal commands are
    /// its answers, and in a meeting or an army dialog the management commands on what it holds.
    pub decision: Option<DecisionView>,
    /// The trade the viewer takes part in (GAM-TEM-005; E24 M6 T9): its own open meeting with
    /// another human's hero in a network game, or that of the player its hero is met by, whose
    /// decision it is.
    pub trade: Option<Trade>,
    /// The heroes the viewer sees on the adventure map (its own and the others its explored tiles
    /// show) and, since E09 T28a, its own garrison heroes, by id: each hero's type (and so its
    /// class), and the details of its own only (GAM-HER-001, E08 T18b; survey `E08-battles.md`
    /// §9); since E10 T3b2 the army of each of its allies' (GAM-TEM-004), since E12 T32 in each
    /// other player's hero's quick view (ADV-INF-007, [`HeroInfo::quick`]).
    pub heroes: Vec<HeroInfo>,
    /// The heroes' looks the map gives (GAM-HER-006; E24 M6 T3a, MCL-Q61): each placed hero's and
    /// prisoner's own name and portrait by hero id, the disposed heroes' by type
    /// ([`HeroLooks::of`]); public map text, the same in every observation of the game, so that
    /// a fold keeps it from its first (an event names no look). Shared, not copied.
    pub hero_looks: Arc<HeroLooks>,
    /// The viewer's list of heroes (GAM-HER-003; E08 T141a, decision 413): its heroes on the map in
    /// the order they joined it, its towns' garrison heroes not among them
    /// ([`h3_adventure::AdventureState::hero_list`]); empty for a viewer without heroes on the map.
    pub hero_list: Vec<HeroId>,
    /// The viewer's list of towns (TWN-LST-001): the towns it owns in the order they joined it, the
    /// new game's by their entrances' tiles ([`h3_adventure::AdventureState::town_list`]); its own,
    /// never another player's, an ally's neither.
    pub town_list: Vec<TownId>,
    /// The adventure map as the viewer sees it.
    pub adventure: AdventureObservation,
    /// The towns the viewer sees, in `TownId` order (TWN-VEW-001 to -003, E09 T8c1): each town a
    /// tile of which it has explored, its object among [`Self::adventure`]'s
    /// ([`h3_adventure::ObjectView::town`]), with its public facts, its garrison by the viewer's
    /// level and, for its owner's team, the popup's top level's facts.
    pub towns: Vec<TownView>,
    /// The map garrisons the viewer sees, in object order (ADV-GAR-006, E08 T114b): each
    /// garrison a tile of which it has explored, its object among [`Self::adventure`]'s by type
    /// and anchor, with its owner, its army at the viewer's level (TWN-VEW-002, -003) and, for its
    /// owner's team, its removable flag.
    pub garrisons: Vec<MapGarrisonView>,
    /// The viewer's two tavern heroes by slot (TWN-TAV-002; E09 T37a, design note §75, decision
    /// 134): each one's view as the tavern's held hero screen shows it, none for an empty slot;
    /// shown whether or not the viewer owns a Tavern (they tell nothing of another player).
    /// Another player's never show.
    pub tavern: [Option<TavernHeroView>; 2],
    /// The battle of the viewer's first open decision, as the viewer's side sees it
    /// (`h3_battle::observe`, ADR-0013 point 9; GAM-BAT-001, E08 T19a); other players' battles
    /// never show.
    pub battle: Option<h3_battle::Observation>,
    /// The turns the viewer's heroes have left to take a town (GAM-END-002; E10 T4, design note
    /// §8), if they are counting down: the viewer's own, never another player's.
    pub days_without_town: Option<u8>,
    /// The viewer's Quick Combat setting (GAM-BAT-017; E24 M8 T6c, design-m8 §8.39): its own,
    /// never another player's.
    pub quick_combat: bool,
    /// The treasure the viewer's starting bonus gave its first hero, and where (GAM-BON-004; E24 M6
    /// T9, MCL-Q265): its own, never another player's, whose kind of bonus alone is public. No event
    /// changes it.
    pub bonus_artifact: Option<BonusArtifact>,
    /// The game's result, once it is over (GAM-END-004 to -007; E10 T4): public.
    pub result: Option<GameResult>,
    /// The scenario's victory and loss as the build settled them (GAM-VIC-001; E10 T10a2b,
    /// increment 2's design note §25): public, as the original's scenario information shows them
    /// to every player; a hero by its type, a goal's monster by nothing, the latches never.
    pub conditions: ConditionsView,
    /// The viewer's score once the game is over, when it is a human player of the winning team
    /// (GAM-SCO-001, -002; E10 T10c, increment 2's design note §32, [`GameState::score`]): its
    /// own, never another player's (`docs/06-security.md`).
    pub score: Option<Score>,
    /// The town whose capture or loss ended the game, once it is over, where the end's box names
    /// it to the viewer ([`GameState::end_town`]; E24 M8 T10), seen or not
    /// (`docs/06-security.md`).
    pub end_town: Option<EndTown>,
    /// The viewer's count of the Obelisks, v of n (TWN-OBL-001, TWN-VEW-007; E09 T81b1, decision
    /// 305): its team's marks, never another team's; its puzzle is [`crate::puzzle`]'s, on
    /// request.
    pub obelisks: ObeliskCount,
    /// The viewer's quest log (ADV-QST-011; E12 T17, E12's increment 2 design note §29,
    /// [`h3_adventure::AdventureState::quest_log`]): the quests still held that its heroes visited,
    /// the Seer's Huts first then the Quest Guards in the map's order, each by type and anchor
    /// with its facts; an expired quest stays, a completed one leaves. Its own, never another
    /// player's; the visited bits and the defeat records never show (`docs/06-security.md`).
    pub quests: Vec<QuestLogEntry>,
}

/// The first stack of guards as a question names it (E24 M8 T3b, MCL-Q84 (a)): its creature and
/// the word of its count ([`h3_adventure::MonsterParams::count_word`]), as a dwelling's guards'
/// question names its guards (`h3_adventure::OfferKind::Guarded`), never the count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardsSeen {
    /// The stack's creature.
    pub creature: CreatureTypeId,
    /// The word of its count (0 for a ruleset without monster parameters).
    pub count_word: u8,
}

/// An open decision as its owner sees it (E08 T30): a battle is [`GameObservation::battle`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecisionView {
    /// An offer (GAM-DEC-001), answered `Offer`. Since E24 M8 T3b (MCL-Q84 (a)) with the first
    /// stack of the guards a guarded artifact's or scroll's question names
    /// ([`h3_adventure::AdventureState::question_guards`]: what the original's question shows when
    /// the object has no text of its own), as they stand when the view is made; none for every
    /// other offer.
    Offer {
        /// The offer.
        offer: Offer,
        /// The guards' first stack its question names.
        guards: Option<GuardsSeen>,
        /// The wandering monsters that ask gold to join, their creature and exact count, which
        /// their question names with the price (ADV-MON-008; E24 L5, MCL-Q63 (a),
        /// [`h3_adventure::AdventureState::asking_monsters`]); none for every other offer.
        asking: Option<(CreatureTypeId, u32)>,
        /// What a quest's reward's experience gives the visiting hero, its Learning counted
        /// (ADV-QST-004, HER-EXP-001; E24 L9b: the question's picture shows it, 0x573F25); 0 for
        /// every other offer.
        experience: u32,
    },
    /// A level-up with two offers (GAM-DEC-002), answered `LevelUp`.
    LevelUp(LevelUpView),
    /// A meeting of two of the viewer's heroes (GAM-DEC-003, E08 T51b), closed with `Close`;
    /// meanwhile the viewer manages both, also between them.
    Meeting {
        /// The visitor, then the visited hero.
        heroes: [HeroId; 2],
    },
    /// An army dialog (GAM-DEC-004, E08 T51b), closed with `Close`, which loses the group's
    /// rest; meanwhile the viewer manages the hero and the group, also between them. Since E08
    /// T84a an own mine's Leave Guards dialog (ADV-MIN-002): its group the mine's guards, which
    /// the `Close` keeps there.
    ArmyDialog {
        /// The hero the group joined, or the visiting hero on the mine's entrance.
        hero: HeroId,
        /// The group's stacks, by slot.
        group: Vec<ArmyStack>,
        /// A Leave Guards dialog's mine, by type and anchor (E08 T84a); none for a join's group.
        mine: Option<(ObjectTypeId, Pos)>,
    },
    /// A visit's choice (GAM-DEC-005, E08 T63a): a treasure chest's gold and experience
    /// (answered `Chest`), the Arena's two skills and their gain (`Arena`), or a School's two
    /// skills, gain and price (`School`).
    Choice(Choice),
    /// A University (GAM-DEC-006, E08 T63a): its skills in the draw's order with their price,
    /// and each slot's state for the hero (`h3_heroes::university_slot`: an open one may be
    /// bought while the treasury can pay), answered `University`.
    University {
        /// The University.
        visit: UniversityVisit,
        /// Each skill's slot state for the hero, in the skills' order.
        slots: Vec<SlotState>,
    },
    /// A hire dialog (GAM-DEC-008, E08 T95b): its army, its source and the source's creatures
    /// with their counts and costs, answered `Hire`.
    Hire(HireView),
    /// A map garrison's exchange (GAM-DEC-009, E08 T114a2; increment 12's design note §13),
    /// closed with `Close`; meanwhile the viewer manages the hero's army and the garrison's
    /// (`h3_adventure::ArmyRef::MapGarrison`), also between them, by the one owner rule
    /// (ADV-GAR-003).
    Exchange {
        /// The visiting hero, on the garrison's entrance.
        hero: HeroId,
        /// The garrison by type and anchor, never by index (ADR-0016 point 6, E12 T44).
        object: (ObjectTypeId, Pos),
        /// Whether the viewer may take its troops back (its removable flag).
        removable: bool,
        /// The garrison's stacks, by slot.
        army: Vec<ArmyStack>,
    },
    /// A map Tavern (GAM-DEC-010, E09 T39a; the town epic's design note §75), answered `Tavern`:
    /// a hire of one of the viewer's tavern heroes ([`GameObservation::tavern`], its offers) or
    /// closing it.
    Tavern {
        /// The visiting hero.
        hero: HeroId,
        /// The Tavern's type.
        object_type: ObjectTypeId,
        /// The Tavern's anchor.
        anchor: Pos,
    },
    /// A market (GAM-DEC-011, ADV-MKT-008; E08 T133b, increment 14's design note §12, §13),
    /// answered `Market`: a trade, a transfer, a sale, a purchase or leaving it.
    Market(MarketView),
    /// An Altar of Sacrifice (GAM-DEC-012, ADV-ALT-001 to -003; E08 T134a, increment 14's design
    /// note §14), answered `Altar`: a sacrifice of artifacts or creatures, or leaving it.
    Altar(AltarView),
    /// A Hill Fort (GAM-DEC-013, ADV-HFT-001, -002; E08 T134b1, increment 14's design note §15),
    /// answered `HillFort`: a row's upgrade, all of them, or leaving it.
    HillFort(HillFortView),
    /// A walk in progress (GAM-DEC-014; F5, ADR-0017 point 13), answered `Stop`: the host steps
    /// it on meanwhile. The hero alone: the client keeps the path it sent, and the plan's end
    /// (an event's stop, the compromise's cut) shows only as its steps come.
    Walk {
        /// The walking hero.
        hero: HeroId,
    },
}

/// A Hill Fort's decision as its owner sees it (ADV-HFT-002, GAM-DEC-013; E08 T134b1, increment
/// 14's design note §15; survey `E08-trades.md` §13): the hero, the Hill Fort by type and anchor
/// (never by index, ADR-0016 point 6), each stack's row with its state against the owner's
/// treasury, and the whole's price and state, as the original computes them at each step (so a
/// client and the env need no copy of the computation; the answers are checked against the
/// state, never against this).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HillFortView {
    /// The visiting hero.
    pub hero: HeroId,
    /// The Hill Fort's type.
    pub object_type: ObjectTypeId,
    /// The Hill Fort's anchor.
    pub anchor: Pos,
    /// Each stack of the hero's army in its order, with its state.
    pub rows: Vec<HillFortRowView>,
    /// The whole's price: the sum of the rows' that upgrade, by resource in the core's order.
    pub all: Vec<(ResourceId, u32)>,
    /// The whole's state (the original's +0x298): [`HillFortState::NoUpgrade`] when no row
    /// upgrades, [`HillFortState::Affordable`] when the treasury pays the whole's price, else
    /// [`HillFortState::TooDear`].
    pub all_state: HillFortState,
}

/// A row of a Hill Fort's view ([`HillFortView`]): the adventure's row (the stack, its upgrade,
/// the upgrade's price) and its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HillFortRowView {
    /// The row (`h3_adventure::AdventureState::hill_fort_rows`).
    pub row: HillFortRow,
    /// Its state.
    pub state: HillFortState,
}

/// A Hill Fort's row's or whole's state (GAM-DEC-013; survey `E08-trades.md` §13: the original's
/// 0, 1 and 2), against the owner's treasury at each step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HillFortState {
    /// No upgrade (0): the stack's creature has none, or no row upgrades.
    NoUpgrade,
    /// Every resource of the price within the treasury (1): the upgrade is legal.
    Affordable,
    /// Some resource of the price beyond the treasury (2).
    TooDear,
}

/// An Altar of Sacrifice's decision as its owner sees it (ADV-ALT-001 to -003, GAM-DEC-012; E08
/// T134a, increment 14's design note §14): the hero, the Altar by type and anchor (never by index,
/// ADR-0016 point 6) and what its window offers with the experience the state's answers give (so a
/// client and the env need no copy of the computation; the answers are checked against the state,
/// never against this).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AltarView {
    /// The visiting hero.
    pub hero: HeroId,
    /// The Altar's type.
    pub object_type: ObjectTypeId,
    /// The Altar's anchor.
    pub anchor: Pos,
    /// What the window offers (`h3_adventure::AdventureState::altar_offers`): the screens, the
    /// places, each artifact's and each stack's experience, the experience to the next level.
    pub offers: AltarOffers,
}

/// A market's decision as its owner sees it (ADV-MKT-008, GAM-DEC-011; E08 T133b, increment 14's
/// design note §12, §13; E09 T58a1 at a town, TWN-VEW-005): the hero, the place (a market by type
/// and anchor, never by index, ADR-0016 point 6; a town by its id), what its window offers with
/// the rates the state's answers use (so a client and the env need no copy of the computation;
/// the answers are checked against the state, never against this) and the transfer's recipients.
/// A Black Market's stock and the Artifact Merchants' show here alone, to the window's owner while
/// the decision is open; nothing of them is kept after (design note §12; the town epic's §101
/// call 6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketView {
    /// The window's hero: a map market's visitor; a town's visitor or garrison hero, none
    /// possible at a town (E09 T58a1).
    pub hero: Option<HeroId>,
    /// The market's place.
    pub place: MarketSeen,
    /// What the window offers (`h3_adventure::AdventureState::market_offers`).
    pub offers: MarketOffers,
    /// With the transfer's screen, every other player of the game not defeated in order
    /// (ADV-MKT-004; GAM-END-003, since E10 T4); none without it.
    pub recipients: Vec<PlayerId>,
}

impl DecisionView {
    /// The offer, if the decision is one.
    pub const fn offer(&self) -> Option<&Offer> {
        match self {
            Self::Offer { offer, .. } => Some(offer),
            _ => None,
        }
    }

    /// The level-up, if the decision is one.
    pub const fn level_up(&self) -> Option<&LevelUpView> {
        match self {
            Self::LevelUp(level_up) => Some(level_up),
            _ => None,
        }
    }
}

/// A hire dialog as its owner sees it (GAM-DEC-008, E08 T95b; increment 10's design note §13):
/// what the original's `H3RecruitMgr` shows but the most, which the owner's own treasury gives (a
/// client draws the slider). The source is named as [`HireSeen`] says, never by an object's index
/// (ADR-0016 point 6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HireView {
    /// The army the bought creatures join: the visiting hero's, or since E09 T27 a town's garrison.
    pub target: HireTarget,
    /// The source.
    pub source: HireSeen,
    /// The source's creatures in its order (a dwelling's kind's; a camp's one; since E09 T27 a
    /// town's index's, the upgrade first, or its Portal's one).
    pub creatures: Vec<HireCreature>,
}

/// A hire dialog's source as its owner sees it ([`HireView`], [`crate::GameEvent::HireOpened`];
/// E09 T27, the town epic's design note §49): a map object by type and anchor, never by index
/// (ADR-0016 point 6), or a town's index or Portal by the town's id (ADR-0028 point 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HireSeen {
    /// A dwelling or a Refugee Camp on the map.
    Object {
        /// The object's type.
        object_type: ObjectTypeId,
        /// The object's anchor.
        anchor: Pos,
    },
    /// A town's dwelling or horde: one of its creature indexes, `line − 1 + lines × step` by the
    /// town part (`h3_towns::TownRuleset::index_of`; SoD's fourteen: `level - 1`, `+ 7`
    /// upgraded; E09 T91e, design §169).
    Town {
        /// The town.
        town: TownId,
        /// The creature index.
        index: u8,
    },
    /// A town's Portal of Summoning.
    Portal {
        /// The town.
        town: TownId,
    },
}

/// A market's place as its owner sees it ([`MarketView`], [`crate::GameEvent::MarketOpened`]; E09
/// T58a1, the town epic's design note §104): a market on the map by type and anchor, never by
/// index (ADR-0016 point 6), or a town by its id (ADR-0028 point 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarketSeen {
    /// A market on the map.
    Object {
        /// The market's type.
        object_type: ObjectTypeId,
        /// The market's anchor.
        anchor: Pos,
    },
    /// A town's Marketplace, Artifact Merchants or Freelancer's Guild.
    Town(TownId),
}

impl MarketSeen {
    /// `place` as its owner sees it.
    pub(crate) const fn of(place: &MarketPlace) -> Self {
        match *place {
            MarketPlace::Object {
                object_type,
                anchor,
                ..
            } => Self::Object {
                object_type,
                anchor,
            },
            MarketPlace::Town(town) => Self::Town(town),
        }
    }
}

impl HireSeen {
    /// `source` as its owner sees it.
    pub(crate) const fn of(source: &HireSource) -> Self {
        match *source {
            HireSource::Object {
                object_type,
                anchor,
                ..
            } => Self::Object {
                object_type,
                anchor,
            },
            HireSource::Town { town, index } => Self::Town { town, index },
            HireSource::Portal { town } => Self::Portal { town },
        }
    }
}

/// A creature a hire dialog sells, as its owner sees it ([`HireView`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HireCreature {
    /// The creature.
    pub creature: CreatureTypeId,
    /// How many the source holds now.
    pub count: u32,
    /// The cost of one, by resource in the core's order (each resource it costs more than 0 of).
    pub cost: Vec<(ResourceId, u32)>,
}

/// A level-up with two offers as its owner sees it (GAM-DEC-002, E08 T30): what the original's
/// dialog shows. The hero's level seed never shows (ADR-0017 point 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelUpView {
    /// The hero.
    pub hero: HeroId,
    /// The new level.
    pub level: u8,
    /// The primary skill it raises by 1.
    pub primary: PrimarySkill,
    /// The offers, the dialog's left (`First`) and right (`Second`).
    pub offers: [SkillId; 2],
    /// The level each offer brings the hero to (HER-LVL-005, E24 M6 T3a: MCL-Q66), 1 Basic to 3
    /// Expert: what the dialog names under it. Derived from the hero's skills when the level-up
    /// opens (the store's encoding holds them, so the state hash does not repeat these).
    pub levels: [u8; 2],
}

/// What a viewer knows of a hero beyond the adventure map's view of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroInfo {
    /// The hero.
    pub id: HeroId,
    /// Its hero type: identity and class, public as the original's portrait.
    pub hero_type: HeroTypeId,
    /// Its details (experience, primary and secondary skills, artifacts, spells, spell points),
    /// for its owner only; since E10 T3b1 also for the visitor's owner while its meeting with this
    /// hero, an ally's, is open (GAM-TEM-003: the exchange screen's other hero).
    pub details: Option<Arc<HeroDetails>>,
    /// Its quick view, for a viewer that is not its owner (ADV-INF-007; E12 T32, increment 3's
    /// design note §45: the original's hero popup at the viewer's level, its stacks, at the top
    /// level its facts), with its army by slot, exact, for a viewer of its owner's team
    /// (GAM-TEM-004, E12 decision 65: E10 T3b2's `army`, GAM-TEM-003's open meeting's ally's hero
    /// among them); none for its owner (its own is the adventure map's view,
    /// [`h3_adventure::OwnHeroView::army`]) and for a hero in a garrison. Kept current by
    /// [`GameEvent::HeroGlanced`].
    pub quick: Option<HeroQuickView>,
    /// Its facts, for its owner only (GAM-HER-004, E24 M6 T1b1): its morale and luck effects
    /// with their sources and each stack's numbers, morale and luck with it, as the creature
    /// dialog on the map shows them ([`crate::hero_facts`]); none for a hero whose details break
    /// the hero model. Since E24 M6 T4b3a also for the visitor's owner while its meeting with this
    /// hero, an ally's, is open, as its owner has them (GAM-TEM-003, [`crate::hero_facts_of`]:
    /// the exchange screen's other hero's primary skills, morale, luck and most spell points).
    pub facts: Option<HeroFacts>,
}

/// A player as every viewer sees it, but for its faction, which it alone sees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerView {
    /// Its colour (0 red to 7 pink).
    pub colour: u8,
    /// Its team (GAM-TEM-001, GAM-TEM-004; E10 T3b2), public as the original's kingdom panel and
    /// scenario dialogs flag the allies: [`GameState::team`], the players of one team are allies;
    /// a map without teams gives each player a team of its own (its index,
    /// [`crate::PlayerSetup::team`]).
    pub team: u8,
    /// Whether its turn is running: its group's turn has started and it has not ended its turn.
    pub acting: bool,
    /// Whether it counts as human (GAM-BAT-010; E10 T4, design note §8): public, as the
    /// original's scenario dialogs show each colour's human or computer seat.
    pub human: bool,
    /// Its defeat, if a check found it (GAM-END-003; E10 T4): public, as the original's kingdom
    /// panel and its messages tell every player.
    pub defeated: Option<Defeat>,
    /// Its handicap (GAM-HCP-001; E10 T15c, increment 3's design note §46): public, as the
    /// original's in-play scenario information shows every colour's ([`GameState::handicap`]).
    pub handicap: Handicap,
    /// Its starting bonus as the build gave it, a `Random` choice drawn (GAM-BON-001 to -004; E10
    /// T15c): public as the handicap; none without a choice ([`GameState::bonus`]). The amounts
    /// are not told: the player sees its own treasury and heroes.
    pub bonus: Option<Bonus>,
    /// Its faction as the build resolved it, a `Random` choice drawn (TWN-SET-001; E24 M6 T9,
    /// MCL-Q291 (a): its own disguised hero's quick view at Expert shows it, ADV-INF-008): the
    /// viewer's own alone, none for every other player and for one without a faction.
    pub faction: Option<FactionId>,
}

/// The first stack of the guards `offer`'s question names as its visitor sees it (E24 M8 T3b,
/// MCL-Q84 (a); ADV-PIK-007): [`h3_adventure::AdventureState::question_guards`]'s with the word
/// of its count.
fn question_guards(state: &GameState, rules: &GameRuleset, offer: &Offer) -> Option<GuardsSeen> {
    let stack = state
        .adventure()
        .question_guards(rules.adventure(), offer)?;
    let words = rules.adventure().params().monsters();
    Some(GuardsSeen {
        creature: stack.creature,
        count_word: words.map_or(0, |m| m.count_word(stack.count)),
    })
}

/// What the experience of a quest's reward gives `offer`'s hero ([`DecisionView::Offer`]).
fn quest_experience(state: &GameState, rules: &GameRuleset, offer: &Offer) -> u32 {
    let OfferKind::Quest {
        reward: Some(reward),
        ..
    } = &offer.kind
    else {
        return 0;
    };
    (state.hero(offer.hero)).map_or(0, |details| {
        gained_experience(details, rules.core(), reward.hero.experience)
    })
}

/// `player`'s first open decision but a battle as its owner sees it ([`GameObservation::decision`];
/// a battle is [`GameObservation::battle`]): what a seat's dialog shows. Since E24 M8 T3a (SRV-STUB-5
/// lifted) the session tells it on its own after a command whenever it changed, since the events
/// that open an offer, a choice, a University, a hire, a market, an Altar or a Hill Fort carry no
/// view (`docs/epics/E24-design-m8.md` §8.11).
pub fn decision(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Option<DecisionView> {
    state
        .decision(player)
        .map(|offer| DecisionView::Offer {
            guards: question_guards(state, rules, offer),
            asking: state.adventure().asking_monsters(offer),
            experience: quest_experience(state, rules, offer),
            offer: offer.clone(),
        })
        .or_else(|| state.level_up(player).map(DecisionView::LevelUp))
        .or_else(|| {
            let heroes = state.meeting(player)?;
            Some(DecisionView::Meeting { heroes })
        })
        .or_else(|| {
            let (hero, group) = state.army_dialog(player)?;
            Some(DecisionView::ArmyDialog {
                hero,
                group: group.to_vec(),
                mine: state.leave_guards(player),
            })
        })
        .or_else(|| state.choice(player).cloned().map(DecisionView::Choice))
        .or_else(|| {
            let visit = state.university(player)?;
            Some(DecisionView::University {
                slots: visit
                    .skills
                    .iter()
                    .map(|&skill| state.slot_state(rules, visit.hero, skill))
                    .collect(),
                visit: visit.clone(),
            })
        })
        .or_else(|| {
            let dialog = state.hire_dialog(player)?;
            Some(DecisionView::Hire(state.hire_view(rules, dialog)))
        })
        .or_else(|| {
            let exchange = state.exchange(player)?;
            let index = crate::state::object_index(exchange.garrison);
            let adventure = state.adventure();
            Some(DecisionView::Exchange {
                hero: exchange.hero,
                object: (exchange.object_type, exchange.anchor),
                removable: adventure.garrison_removable(index).unwrap_or_default(),
                army: adventure.garrison_army(index).to_vec(),
            })
        })
        .or_else(|| {
            let visit = state.tavern(player)?;
            Some(DecisionView::Tavern {
                hero: visit.hero,
                object_type: visit.object_type,
                anchor: visit.anchor,
            })
        })
        .or_else(|| {
            let visit = state.market(player)?;
            Some(DecisionView::Market(
                state.market_view(rules, player, visit),
            ))
        })
        .or_else(|| {
            let visit = state.altar(player)?;
            Some(DecisionView::Altar(state.altar_view(rules, visit)))
        })
        .or_else(|| {
            let visit = state.hill_fort(player)?;
            Some(DecisionView::HillFort(
                state.hill_fort_view(rules, player, visit),
            ))
        })
        .or_else(|| {
            let walk = state.walk(player)?;
            Some(DecisionView::Walk { hero: walk.hero() })
        })
}

/// What `viewer` may know of the game: the public facts and the adventure map as it sees it
/// (ADV-FOG-004 to ADV-FOG-006). A viewer that is not a player of the game sees the public facts
/// and no tile.
pub fn observe(state: &GameState, rules: &GameRuleset, viewer: Viewer) -> GameObservation {
    let Viewer::Player(player) = viewer;
    let adventure =
        state
            .adventure()
            .observe(rules.core(), rules.adventure(), state.heroes(), player);
    let towns = town_views(state, rules, &adventure);
    let garrisons = garrison_views(state, rules, player);
    GameObservation {
        viewer: player,
        day: state.day(),
        month: state.month(),
        week: state.week(),
        // rule: GAM-CAL-005
        month_name: state.month_name(),
        week_name: state.week_name(),
        players: (0..=u8::MAX)
            .take(state.players())
            .map(PlayerId::new)
            .map(|p| PlayerView {
                colour: state.colour(p).unwrap_or(u8::MAX),
                // rule: GAM-TEM-004
                team: state.team(p).unwrap_or(u8::MAX),
                acting: state.is_acting(p),
                // rule: GAM-END-003
                human: state.human(p).unwrap_or(false),
                defeated: state.defeated(p),
                // rule: GAM-HCP-001
                handicap: state.handicap(p).unwrap_or_default(),
                // rule: GAM-BON-001
                bonus: state.bonus(p),
                // rule: TWN-SET-001
                faction: (state.player_tavern(p).filter(|_| p == player))
                    .and_then(|tavern| tavern.faction),
            })
            .collect(),
        turn_group: state.turn_group().to_vec(),
        treasury: state
            .treasury(player)
            .map_or_else(Vec::new, <[u32]>::to_vec),
        events_today: state.events_today(player),
        decision: decision(state, rules, player),
        // rule: GAM-TEM-005
        trade: state.trade(player),
        heroes: hero_infos(
            (state, rules),
            (player, state.meeting_ally_of(player)),
            &adventure.heroes,
            &adventure.garrison_heroes,
        ),
        // rule: GAM-HER-003
        // rule: GAM-HER-006
        hero_looks: Arc::clone(state.hero_looks()),
        hero_list: state.adventure().hero_list(player),
        // rule: TWN-LST-001
        town_list: state.adventure().town_list(player),
        adventure,
        towns,
        garrisons,
        tavern: crate::town::tavern::views(state, player),
        battle: state.battle(player).and_then(|open| {
            open.side_of(player)
                .map(|side| h3_battle::observe(open.state(), rules.battle(), side))
        }),
        // rule: GAM-END-002
        days_without_town: state.days_without_town(player),
        // rule: GAM-BAT-017
        quick_combat: state.quick_combat(player).unwrap_or(false),
        // rule: GAM-BON-004
        bonus_artifact: state.bonus_artifact(player),
        // rule: GAM-END-007
        result: state.result(),
        // rule: GAM-VIC-001
        conditions: crate::conditions::view(state.victory(), state.loss(), |hero| {
            state.hero(hero).map(|details| details.hero_type)
        }),
        // rule: GAM-SCO-001, GAM-SCO-002
        score: state.score(player),
        end_town: state.end_town(rules, player),
        // rule: TWN-VEW-007
        obelisks: crate::town::puzzle::obelisk_count(state, player),
        // rule: ADV-QST-011
        quests: (state.adventure()).quest_log(rules.adventure(), state.heroes(), player),
    }
}

/// The heroes of `views` with their types and, for the viewer's own, their details
/// ([`GameObservation::heroes`], GAM-HER-001), with the viewer's garrison heroes `held` (E09
/// T28a, its own: their details too), by id; since E10 T3b1 `ally`, the viewer's open meeting's
/// ally's hero, with its details (GAM-TEM-003); since E24 M6 T1b1 each of its own with its facts
/// (GAM-HER-004: [`own_facts`] of the viewer, its heroes with their armies, by id); since E24 M6
/// T4b3a `ally` with its facts too, as its owner has them ([`hero_facts_of`], GAM-TEM-003); since
/// E12 T32 each other player's hero with its quick view (ADV-INF-007, [`HeroQuickView`]: the
/// team's with its army by slot, GAM-TEM-004 and E10 T3b2's `army` folded in by decision 65).
fn hero_infos(
    (state, rules): (&GameState, &GameRuleset),
    (viewer, ally): (PlayerId, Option<HeroId>),
    views: &[HeroView],
    held: &[GarrisonHeroView],
) -> Vec<HeroInfo> {
    let adventure = state.adventure();
    // rule: GAM-HER-004
    let facts = own_facts(state, rules, viewer);
    // rule: ADV-INF-007
    let seers = OnceCell::new();
    let mut all: Vec<(HeroId, bool)> = (views.iter())
        .map(|view| (view.id, view.own.is_some()))
        .chain(held.iter().map(|g| (g.id, true)))
        .collect();
    if !held.is_empty() {
        // A hero's id is unique (ADR-0003 §9).
        let _ = h3_kernel::order::sort_by_unique_key(&mut all, |&(id, _)| id);
    }
    all.into_iter()
        .flat_map(|(id, own)| {
            // Every hero on the map or in a garrison has its details in the store, at its id.
            let details = state.heroes().get(usize::from(id.raw()));
            // rule: GAM-TEM-003
            let met = ally == Some(id);
            let quick = (!own).then(|| adventure.hero(id)).flatten().map(|hero| {
                let seers = seers.get_or_init(|| crate::visions::seers(state, rules, viewer));
                quick_view((state, rules), hero, (viewer, seers), &mut None)
            });
            details.map(|details| HeroInfo {
                id,
                hero_type: details.hero_type,
                details: (own || met).then(|| Arc::clone(details)),
                quick,
                facts: if met {
                    hero_facts_of(state, rules, id)
                } else {
                    own.then(|| facts.binary_search_by_key(&id, |&(hero, _)| hero).ok())
                        .flatten()
                        .map(|at| facts[at].1.clone())
                },
            })
        })
        .collect()
}

/// What a viewer sees now that it did not see through an earlier explored grid of its own
/// ([`reveal`]; SRV-Q26 (a), the server lane's E16 M5 T5c): [`GameObservation`]'s parts that the
/// grids' difference decides, each as [`observe`] shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameReveal {
    /// The adventure map's: the tiles whose sight changed, the heroes, objects and empty boats
    /// the viewer sees now and did not, the towns it newly explored.
    pub adventure: AdventureReveal,
    /// The heroes of [`AdventureReveal::heroes`] with their types, in their order, as
    /// [`GameObservation::heroes`] holds them (none is the viewer's own, so none has details; each
    /// has its quick view since E12 T32, ADV-INF-007, an ally's with its army, GAM-TEM-004).
    pub heroes: Vec<HeroInfo>,
    /// The viewer's views of [`AdventureReveal::towns`], in their order, as
    /// [`GameObservation::towns`] holds them (TWN-VEW-001 to -004).
    pub towns: Vec<TownView>,
    /// The viewer's views of the map garrisons a tile of which it explored since, in object
    /// order, as [`GameObservation::garrisons`] holds them (ADV-GAR-006, E08 T114b).
    pub garrisons: Vec<MapGarrisonView>,
    /// The map garrisons a tile of which the viewer had explored and has none now, by type and
    /// anchor, in object order (E09 T69b, TWN-COV-001: a Cover of Darkness's hide, the day's or,
    /// since E12 T25, a Cover object's visit's, ADV-INF-003): its views of them go, as
    /// [`AdventureReveal::lost`]'s parts.
    pub lost_garrisons: Vec<(ObjectTypeId, Pos)>,
}

/// What `viewer` sees now that it did not see through `since`, an earlier explored grid of its
/// own (SRV-Q26 (a); `h3_adventure::AdventureState::reveal`): the tiles whose sight changed with
/// their views, the heroes (with their types), typed objects and empty boats it sees now and did
/// not, and its views of the towns and (E08 T114b) the map garrisons a tile of which it explored
/// since, each as [`observe`] shows it. A server keeps each viewer's grid (`state.adventure().explored(player)`, cheap to keep:
/// its copies share their blocks) and asks when the viewer's explored count grew; the viewer's
/// view folded with its events and this answer is its observation again. What it saw through
/// `since` stays the events' to keep current.
// rule: ADV-FOG-004, ADV-FOG-005, ADV-FOG-006, ADV-FOG-008, TWN-VEW-001
pub fn reveal(
    state: &GameState,
    rules: &GameRuleset,
    viewer: Viewer,
    since: &BitGrid,
) -> GameReveal {
    let Viewer::Player(player) = viewer;
    let adventure = state
        .adventure()
        .reveal(rules.core(), rules.adventure(), player, since);
    GameReveal {
        heroes: hero_infos((state, rules), (player, None), &adventure.heroes, &[]),
        towns: views_of(state, rules, player, &adventure.towns),
        garrisons: revealed(state, rules, player, since),
        lost_garrisons: lost_garrisons(state, player, since),
        adventure,
    }
}

/// The event as `viewer` may see it, or `None` if it is hidden from it: the game's own events are
/// public but a treasury's change, a timed event's firing (E08 T85b), an offer's, a hero's change and its level-ups, which show to
/// their owner only (E08 T13b, T14b, T19a2a, T30; a management command's since T51a, a meeting's
/// and an army dialog's since T51b, a choice's and a University's since T63a, a hire dialog's
/// since T95b; a town's build since E09 T18b1; a town's view, told to each of its viewers, since
/// E09 T18b2a; a map garrison's view, since E08 T114b; another player's hero's quick view, told
/// to each of its viewers, since E12 T32, an ally's hero's army's slot from E10 T3b2 before), a
/// battle's, which show to the owners
/// that see them (E08 T19a); an adventure or
/// a battle event shows to
/// the players who see it, naming the viewer alone among them
/// ([`h3_adventure::AdventureEvent::project`]).
pub fn project(event: &GameEvent, viewer: Viewer) -> Option<GameEvent> {
    let Viewer::Player(player) = viewer;
    let alone = Viewers::NONE.with(player);
    match *event {
        GameEvent::Adventure(event) => event.project(player).map(GameEvent::Adventure),
        GameEvent::BattleStarted {
            heroes,
            tile,
            hidden,
            seen_by,
        } => seen_by
            .contains(player)
            .then_some(GameEvent::BattleStarted {
                heroes,
                tile,
                hidden,
                seen_by: alone,
            }),
        GameEvent::Battle { event, seen_by } => {
            seen_by.contains(player).then_some(GameEvent::Battle {
                event,
                seen_by: alone,
            })
        }
        GameEvent::BattleEnded {
            heroes,
            result,
            seen_by,
        } => seen_by.contains(player).then_some(GameEvent::BattleEnded {
            heroes,
            result,
            seen_by: alone,
        }),
        // rule: TWN-TAV-003
        GameEvent::HeroHired {
            player: owner,
            hero,
            hero_type,
            slot,
            pos,
            seen_by,
        } => seen_by.contains(player).then_some(GameEvent::HeroHired {
            player: owner,
            hero,
            hero_type,
            slot: slot.filter(|_| owner == player),
            pos,
            seen_by: alone,
        }),
        // rule: ADV-PRI-003
        // E08 T141a (increment 15's design note §13): a freed prisoner as a hire, its view to its
        // owner alone.
        GameEvent::PrisonerFreed {
            player: owner,
            hero,
            hero_type,
            pos,
            seen_by,
            view,
        } => seen_by
            .contains(player)
            .then_some(GameEvent::PrisonerFreed {
                player: owner,
                hero,
                hero_type,
                pos,
                seen_by: alone,
                view: view.filter(|_| owner == player),
            }),
        GameEvent::ResourceGained { player: owner, .. }
        | GameEvent::ResourceSent { player: owner, .. }
        | GameEvent::ResourceAsked { player: owner, .. }
        | GameEvent::TradeOpened { player: owner, .. }
        | GameEvent::TradePassed { player: owner, .. }
        | GameEvent::TradeClosed { player: owner }
        | GameEvent::ResourceLost { player: owner, .. }
        | GameEvent::ResourcePaid { player: owner, .. }
        | GameEvent::TownBuilt { player: owner, .. }
        | GameEvent::TownEventFired { player: owner, .. }
        | GameEvent::TownCreaturesAdded { player: owner, .. }
        | GameEvent::TownChanged { player: owner, .. }
        | GameEvent::TownStackSeen { player: owner, .. }
        | GameEvent::TownIncomeSeen { player: owner, .. }
        | GameEvent::TavernOffered { player: owner, .. }
        | GameEvent::TavernPartSeen { player: owner, .. }
        | GameEvent::HiredPartSeen { player: owner, .. }
        | GameEvent::PrisonerPartSeen { player: owner, .. }
        | GameEvent::PrisonFull { player: owner, .. }
        | GameEvent::PrisonEmptied { player: owner, .. }
        | GameEvent::SpellCast { player: owner, .. }
        | GameEvent::CastFailed { player: owner, .. }
        | GameEvent::ThievesGuildSeen { player: owner, .. }
        | GameEvent::GuildPartSeen { player: owner, .. }
        | GameEvent::GarrisonChanged { player: owner, .. }
        | GameEvent::GarrisonStackSeen { player: owner, .. }
        | GameEvent::HeroChanged { player: owner, .. }
        | GameEvent::CreaturesRaised { player: owner, .. }
        | GameEvent::VisitResumed { player: owner, .. }
        | GameEvent::OfferOpened { player: owner, .. }
        | GameEvent::OfferRefused { player: owner, .. }
        | GameEvent::OfferAnswered { player: owner, .. }
        | GameEvent::LevelUpOpened { player: owner, .. }
        | GameEvent::LevelGained { player: owner, .. }
        | GameEvent::StackChanged { player: owner, .. }
        | GameEvent::HeroGlanced { player: owner, .. }
        | GameEvent::HeroStackGlanced { player: owner, .. }
        | GameEvent::FormationSet { player: owner, .. }
        | GameEvent::TacticsSet { player: owner, .. }
        | GameEvent::MeetingOpened { player: owner, .. }
        | GameEvent::MeetingTaught { player: owner, .. }
        | GameEvent::MeetingPartSeen { player: owner, .. }
        | GameEvent::ArmyDialogOpened { player: owner, .. }
        | GameEvent::LeaveGuardsOpened { player: owner, .. }
        | GameEvent::ExchangeOpened { player: owner, .. }
        | GameEvent::ChoiceOpened { player: owner, .. }
        | GameEvent::UniversityOpened { player: owner, .. }
        | GameEvent::HireOpened { player: owner, .. }
        | GameEvent::TavernOpened { player: owner, .. }
        | GameEvent::MarketOpened { player: owner, .. }
        | GameEvent::AltarOpened { player: owner, .. }
        | GameEvent::HillFortOpened { player: owner, .. }
        | GameEvent::WalkOpened { player: owner, .. }
        | GameEvent::DecisionClosed { player: owner }
        | GameEvent::GroupLost { player: owner, .. }
        // rule: GAM-END-002
        | GameEvent::LastTownLost { player: owner }
        | GameEvent::DaysLeft { player: owner, .. }
        // rule: GAM-BAT-017
        | GameEvent::QuickCombatSet { player: owner, .. }
        | GameEvent::TimedEventFired { player: owner, .. } => (owner == player).then_some(*event),
        // rule: GAM-END-003, GAM-END-007, GAM-END-008, GAM-END-009
        GameEvent::PlayerDefeated { .. }
        | GameEvent::PlayerHandedOver { .. }
        | GameEvent::PlayerTakenOver { .. }
        | GameEvent::GameOver { .. }
        | GameEvent::TurnEnded { .. }
        | GameEvent::DayStarted { .. }
        | GameEvent::WeekStarted { .. }
        | GameEvent::MonthStarted { .. }
        | GameEvent::TurnStarted { .. } => Some(*event),
    }
}
