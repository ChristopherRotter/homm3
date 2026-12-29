//! The whole game's events (E16 M5 T3b): what happened, as one viewer may see it
//! (`h3_game::project`). The engine's `h3_game::GameEvent`, `h3_adventure::AdventureEventKind`
//! and `h3_heroes::HeroChange` one to one but for who sees an event: a projected event is the
//! viewer's alone, so its sets of viewers (`seen_by`, a step's `seen_from` and `seen_to`) are not
//! sent, and a step's or a jump's end the viewer does not see is `None`. A battle's event is the
//! battle wire's [`Event`].
//!
//! The same rules as [`super`]'s; the variants and fields are documented on the engine's types.
//! Provisional (E16 M5 part 1's review): the shapes, the viewer sets left out.

use alloc::string::String;

use serde::{Deserialize, Serialize};

use super::{
    Amount, ArmySlot, ArmyStack, Artifact, ArtifactPlace, DaySpells, DefeatReason, EndTown,
    Formation, GameResult, HireSeen, HireTarget, MarketSeen, Month, Score, UniversitySeen, Week,
};
use super::{
    GarrisonStack, GuildPart, HiredPart, MeetingPart, OfferLevels, Pos, PrimarySkill, QuickFacts,
    TavernHeroHead, TavernPart, TownBuildings, Trade, VisitBonus, VisitRest, WorldSpell, WorldView,
};
use crate::wire::{Event, Outcome};

/// One game event, projected for its viewer (`h3_game::GameEvent`).
#[allow(missing_docs)] // the variants and fields are documented on `h3_game::GameEvent`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum GameEvent {
    TurnEnded {
        player: u8,
    },
    DayStarted {
        day: u32,
    },
    WeekStarted {
        week: u32,
        kind: Week,
        /// A normal week's name (v171, E24 L5; [`super::GameObservation::week_name`]).
        name: Option<u8>,
    },
    MonthStarted {
        month: u32,
        kind: Month,
        /// A normal month's name (v171).
        name: Option<u8>,
    },
    TurnStarted {
        player: u8,
    },
    // E24 M8 T3b (v126): the event's message, MCL-Q62 (a).
    TimedEventFired {
        player: u8,
        event: u16,
        text: Option<String>,
    },
    Adventure {
        event: AdventureEvent,
    },
    ResourceGained {
        player: u8,
        resource: u16,
        amount: u32,
    },
    // E24 M6 T9 (v161, GAM-TEM-005): the trade the player takes part in, a network game's meeting of
    // two humans' heroes: opened (after it the visitor's parts to the visited hero's owner,
    // `MeetingPartSeen`), its action passed, closed.
    TradeOpened {
        player: u8,
        trade: Trade,
    },
    TradePassed {
        player: u8,
        visited: bool,
    },
    TradeClosed {
        player: u8,
    },
    // E24 M6 T9 (v161, ADV-MKT-004): a resource sent by the player `from`, after the gain it made.
    ResourceSent {
        player: u8,
        from: u8,
        resource: u16,
        amount: u32,
    },
    // E24 L5b (v172, ADV-MKT-009): a computer ally asks for a resource, no amount.
    ResourceAsked {
        player: u8,
        from: u8,
        resource: u16,
    },
    OfferOpened {
        player: u8,
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    OfferRefused {
        player: u8,
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    OfferAnswered {
        player: u8,
        object_type: u16,
        anchor: Pos,
        accepted: bool,
    },
    /// A battle started: its heroes by side, attacker first, and its tile; since v148 (E24 M8
    /// T6c, GAM-BAT-017) whether it is hidden (false where a record before it has none). The
    /// defending hero may not be in the player's view yet: after a jump onto an exit where it stands
    /// out of sight, the `GameReveal` or view that holds it follows the command's events. Read both
    /// heroes from the battle's `Snapshot`, not from the map's view here (CLT-Q199 (a)).
    BattleStarted {
        heroes: [Option<u16>; 2],
        tile: Pos,
        #[serde(default)]
        hidden: bool,
    },
    Battle {
        event: Event,
    },
    BattleEnded {
        heroes: [Option<u16>; 2],
        result: Outcome,
    },
    HeroChanged {
        player: u8,
        hero: u16,
        change: HeroChange,
    },
    CreaturesRaised {
        player: u8,
        hero: u16,
        creature: u16,
        count: u32,
    },
    // E24 L4 (v172, GAM-DEC-007): a visit goes on; what follows is its rest's.
    VisitResumed {
        player: u8,
        hero: u16,
        rest: VisitRest,
    },
    LevelUpOpened {
        player: u8,
        hero: u16,
        level: u8,
        primary: PrimarySkill,
        offers: [u16; 2],
        levels: [u8; 2],
    },
    LevelGained {
        player: u8,
        hero: u16,
        level: u8,
        primary: PrimarySkill,
        skill: Option<u16>,
    },
    ResourceLost {
        player: u8,
        resource: u16,
        amount: u32,
    },
    ResourcePaid {
        player: u8,
        resource: u16,
        amount: u32,
    },
    /// A slot of an army changed: the stack there now, none when it is empty.
    StackChanged {
        player: u8,
        at: ArmySlot,
        stack: Option<ArmyStack>,
    },
    // E12 T32 (v146, ADV-INF-007): another player's hero's quick view as the viewer sees it, its
    // stacks following, after the command's other events and before the owners'
    // `MovementChanged` (E10 T3b2's `HeroStackSeen`, v91 to v145, replaced: GAM-TEM-004).
    HeroGlanced {
        player: u8,
        hero: u16,
        level: u8,
        facts: Option<QuickFacts>,
        slots: bool,
    },
    HeroStackGlanced {
        player: u8,
        hero: u16,
        stack: GarrisonStack,
        slot: Option<u8>,
    },
    FormationSet {
        player: u8,
        hero: u16,
        formation: Formation,
    },
    TacticsSet {
        player: u8,
        hero: u16,
        on: bool,
    },
    MeetingOpened {
        player: u8,
        heroes: [u16; 2],
    },
    // E24 M6 T9 (v166): a spell Scholar taught the ally's hero the viewer's hero meets
    // (HER-SPL-007, GAM-TEM-003), before its `MeetingOpened`; it changes nothing of the view.
    MeetingTaught {
        player: u8,
        hero: u16,
        spell: u16,
    },
    // E10 T3b1 (v89): the meeting's ally's hero as the visitor's owner sees it (GAM-TEM-003),
    // after its `MeetingOpened`, one part each in `MeetingPart`'s order.
    MeetingPartSeen {
        player: u8,
        hero: u16,
        part: MeetingPart,
    },
    ArmyDialogOpened {
        player: u8,
        hero: u16,
        stack: ArmyStack,
    },
    LeaveGuardsOpened {
        player: u8,
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    ExchangeOpened {
        player: u8,
        hero: u16,
        object_type: u16,
        anchor: Pos,
        removable: bool,
    },
    ChoiceOpened {
        player: u8,
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    /// The place a town's too since E09 T59b1 (v88).
    UniversityOpened {
        player: u8,
        hero: u16,
        place: UniversitySeen,
    },
    HireOpened {
        player: u8,
        target: HireTarget,
        source: HireSeen,
    },
    /// E09 T39a (v73).
    TavernOpened {
        player: u8,
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    /// E08 T133b (v75); the hero optional and the place a town's too since E09 T58a1 (v85).
    MarketOpened {
        player: u8,
        hero: Option<u16>,
        place: MarketSeen,
    },
    /// E08 T134a (v76).
    AltarOpened {
        player: u8,
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    /// E08 T134b1 (v77).
    HillFortOpened {
        player: u8,
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    /// F5 (v112).
    WalkOpened {
        player: u8,
        hero: u16,
    },
    DecisionClosed {
        player: u8,
    },
    GroupLost {
        player: u8,
        hero: u16,
        stack: ArmyStack,
    },
    TownChanged {
        player: u8,
        town: u16,
        owner: Option<u8>,
        fort: u8,
        capitol: bool,
        built_today: bool,
        level: u8,
        slots: bool,
        hall: Option<u8>,
        garrison_hero: bool,
        buildings: Option<TownBuildings>,
    },
    TownStackSeen {
        player: u8,
        town: u16,
        stack: GarrisonStack,
        slot: Option<u8>,
    },
    TownIncomeSeen {
        player: u8,
        town: u16,
        resource: u16,
        amount: u32,
    },
    TavernOffered {
        player: u8,
        slot: u8,
        hero: Option<TavernHeroHead>,
    },
    TavernPartSeen {
        player: u8,
        slot: u8,
        part: TavernPart,
    },
    // E09 T38a1 (v71).
    HeroHired {
        player: u8,
        hero: u16,
        hero_type: u16,
        slot: Option<u8>,
        pos: Pos,
    },
    HiredPartSeen {
        player: u8,
        hero: u16,
        part: HiredPart,
    },
    // E08 T141a (v81): a Prison's prisoner freed (as a hire; its view for its owner alone, its
    // lists as `PrisonerPartSeen` and its other parts as `HiredPartSeen` following), the eight
    // heroes, an emptied Prison.
    PrisonerFreed {
        player: u8,
        hero: u16,
        hero_type: u16,
        pos: Pos,
        view: Option<TavernHeroHead>,
    },
    PrisonerPartSeen {
        player: u8,
        hero: u16,
        part: TavernPart,
    },
    PrisonFull {
        player: u8,
        hero: u16,
    },
    PrisonEmptied {
        player: u8,
        hero: u16,
    },
    // E09 T39b2 (v74): a Den of Thieves' Thieves' Guild, its parts following.
    ThievesGuildSeen {
        player: u8,
        level: u8,
    },
    GuildPartSeen {
        player: u8,
        part: GuildPart,
    },
    GarrisonChanged {
        player: u8,
        object_type: u16,
        anchor: Pos,
        owner: Option<u8>,
        level: u8,
        slots: bool,
        removable: Option<bool>,
    },
    GarrisonStackSeen {
        player: u8,
        object_type: u16,
        anchor: Pos,
        stack: GarrisonStack,
        slot: Option<u8>,
    },
    TownBuilt {
        player: u8,
        town: u16,
        building: u8,
        event: Option<u16>,
    },
    // E24 M8 T3b (v126): the event's message, MCL-Q62 (a).
    TownEventFired {
        player: u8,
        town: u16,
        event: u16,
        text: Option<String>,
    },
    // E24 M7 R6 (v158): the creatures a town event added, one per line, before its town's view.
    TownCreaturesAdded {
        player: u8,
        town: u16,
        event: u16,
        creature: u16,
        count: u16,
    },
    // E08 T142a (v82): a cast on the map, before the spell points' `HeroChanged`.
    SpellCast {
        player: u8,
        hero: u16,
        spell: u16,
        mastery: u8,
        cost: u16,
    },
    // E08 T143a (v83): an accepted cast's failure, after its `SpellCast` (charged but `NoBoat`).
    CastFailed {
        player: u8,
        hero: u16,
        spell: u16,
        reason: CastFailure,
    },
    // E10 T4 (v92): the game's end (GAM-END-001 to -007): the viewer's days set to 7, its days
    // left at its turn start, a player's defeat (public), the game's result (public).
    LastTownLost {
        player: u8,
    },
    DaysLeft {
        player: u8,
        days: u8,
    },
    PlayerDefeated {
        player: u8,
        why: DefeatReason,
    },
    GameOver {
        result: GameResult,
        /// The viewer's score (GAM-SCO-001, -002; v100, E10 T10c): its own, which the session
        /// adds to its projection (`map::game::ended`); none for a viewer without one.
        score: Option<Score>,
        /// The town whose capture or loss it is, where the end's box names it to the viewer (v163,
        /// E24 M8 T10): the session's as the score.
        town: Option<EndTown>,
    },
    // E10 T6a (v94): a human player's colour handed to the computer (GAM-END-008, public).
    PlayerHandedOver {
        player: u8,
    },
    // E12 T9b (v124): a computer's colour made human by the host (GAM-END-009, public).
    PlayerTakenOver {
        player: u8,
    },
    // E24 M8 T6c (v148): a player's Quick Combat setting set (GAM-BAT-017), its own alone.
    QuickCombatSet {
        player: u8,
        on: bool,
    },
}

/// An end of a step ([`AdventureEvent::HeroStepped`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepEnd {
    /// The tile left.
    From,
    /// The tile entered.
    To,
}

/// Something that happened on the adventure map, projected for its viewer
/// (`h3_adventure::AdventureEventKind`). Not `Copy` since v126 (E24 M8 T3b): a sign's and an
/// event's message ride with their events. The texts (`text`, MCL-Q62 (a)) are the session's: the
/// map's own, decoded as Windows-1252, told with the event that shows them and never before; none
/// without one (or past the session's texts' bound, `session::game::texts`).
#[allow(missing_docs)] // the variants and fields are documented on `h3_adventure::AdventureEventKind`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AdventureEvent {
    /// A step: the tile left and the tile entered; since v112 (F5, MCL-Q39 (a)) the hero's points
    /// left after it, its owner's alone (`None` for another viewer). Since v172 (E24 L6, MCL-Q44
    /// (a)) both tiles to every viewer told it, `unseen` the end where it does not see the hero, if
    /// one: the view holds it no longer after a step out of its sight ([`StepEnd::To`]). `from` is
    /// `None` for a hero come out of a garrison.
    HeroStepped {
        hero: u16,
        from: Option<Pos>,
        to: Option<Pos>,
        points: Option<u32>,
        unseen: Option<StepEnd>,
    },
    ObjectRemoved {
        object_type: u16,
        anchor: Pos,
    },
    TilesRevealed {
        object_type: u16,
        count: u32,
    },
    /// E09 T69b (v99).
    TilesHidden {
        count: u32,
    },
    KeyGained {
        key: u8,
    },
    HeroRemoved {
        hero: u16,
        pos: Pos,
    },
    /// E09 T28a (v64).
    GarrisonEntered {
        hero: u16,
        town: u16,
        pos: Pos,
    },
    /// E09 T28a (v64).
    GarrisonLeft {
        hero: u16,
        town: u16,
        pos: Pos,
    },
    CreaturesJoined {
        hero: u16,
        creature: u16,
        count: u32,
    },
    // E24 M8 T3b (v126): the event's message, MCL-Q62 (a).
    EventFired {
        hero: u16,
        tile: Pos,
        text: Option<String>,
    },
    MonsterChanged {
        object_type: u16,
        anchor: Pos,
        count_word: u8,
    },
    Boarded {
        hero: u16,
        boat: u8,
        at: Pos,
    },
    Landed {
        hero: u16,
        boat: u8,
        at: Pos,
        facing: u8,
    },
    // E24 M8 T3b (v126): the sign's or the bottle's message, MCL-Q62 (a).
    MessageRead {
        hero: u16,
        object_type: u16,
        anchor: Pos,
        text: Option<String>,
    },
    // E12 T15a (v134): a quest object's visit, what it told, the owner's alone; since E24 L9b
    // (v172) with the map's own proposal or progress text, if it writes one (else the client's).
    QuestShown {
        hero: u16,
        object_type: u16,
        anchor: Pos,
        shown: QuestText,
        text: Option<String>,
    },
    // E12 T15a (v134): a quest completed, the owner's alone.
    QuestCompleted {
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    BoatRemoved {
        hero: u16,
        boat: u8,
        at: Pos,
    },
    ObjectFlagged {
        object_type: u16,
        anchor: Pos,
        owner: u8,
    },
    // E10 T4 (v92): an ownable made neutral by its owner's defeat (GAM-END-003).
    ObjectFreed {
        object_type: u16,
        anchor: Pos,
    },
    TownCaptured {
        town: u16,
        anchor: Pos,
        owner: u8,
    },
    GuardsChanged {
        object_type: u16,
        anchor: Pos,
        creature: Option<u16>,
        count_word: Option<u8>,
    },
    ObjectMarked {
        object_type: u16,
        anchor: Pos,
    },
    ObjectEmpty {
        object_type: u16,
        anchor: Pos,
    },
    ShipyardBlocked {
        object_type: u16,
        anchor: Pos,
        reason: ShipyardBlock,
    },
    BoatBuilt {
        tile: Pos,
        boat_type: u8,
    },
    NoneToRecruit {
        object_type: u16,
        anchor: Pos,
        creature: u16,
    },
    JoinRefused {
        hero: u16,
        creature: u16,
        count: u32,
    },
    MonsterAdded {
        object_type: u16,
        anchor: Pos,
        creature: u16,
        count_word: u8,
    },
    /// A jump: its two ends, each `None` where the viewer does not see the hero.
    HeroTeleported {
        hero: u16,
        from: Option<Pos>,
        to: Option<Pos>,
    },
    LeadsNowhere {
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    WhirlpoolLoss {
        hero: u16,
        slot: u8,
        creature: u16,
        count: u32,
    },
    // `can_move` since v166 (ADV-MOV-018; E24 M6 T9): told too when it alone changed.
    MovementChanged {
        hero: u16,
        movement: u32,
        max_movement: u32,
        can_move: bool,
    },
    BonusChanged {
        hero: u16,
        morale: i8,
        luck: i8,
    },
    OnceMarkChanged {
        hero: u16,
        bonus: VisitBonus,
        held: bool,
    },
    TimedMarkChanged {
        hero: u16,
        object_type: u16,
        held: bool,
    },
    NothingGained {
        hero: u16,
        object_type: u16,
        anchor: Pos,
        why: NothingWhy,
    },
    SirensLoss {
        hero: u16,
        slot: u8,
        creature: u16,
        count: u32,
    },
    CreaturesUpgraded {
        hero: u16,
        slot: u8,
        from: u16,
        to: u16,
    },
    KindKnown {
        object_type: u16,
    },
    // E08 T142a (v82): a hero's day spells, told after the command.
    DaySpellsChanged {
        hero: u16,
        spells: DaySpells,
    },
    // E08 T143a (v83): Summon Boat's and Scuttle Boat's boats. A summoned boat's tile left and
    // tile now, each `None` where the viewer does not see heroes there.
    BoatSummoned {
        boat: u8,
        from: Option<Pos>,
        to: Option<Pos>,
        facing: u8,
    },
    BoatCreated {
        tile: Pos,
        boat_type: u8,
    },
    BoatScuttled {
        tile: Pos,
        boat: u8,
    },
    // E10 T3b2 (v91): a part of what an ally's visit taught the viewer of an object; since v171
    // (E24 L5) of what its own did, told after the command. A find's or a Pyramid's emptying is as
    // the viewer's team's own last visit left it: another team's is never told.
    ObjectKnown {
        object_type: u16,
        anchor: Pos,
        part: KnownPart,
    },
    /// E24 L5 (v171; ADV-TCH-001 to -003, TWN-ONC-001): a hero of the viewer's took an object's
    /// once-per-hero mark ([`super::OwnMapHero::marks`]).
    HeroMarked {
        hero: u16,
        object_type: u16,
        anchor: Pos,
    },
    /// E24 L5 (v171; ADV-OWN-003, MCL-Q48 (a)): what the viewer's team sees of an object it just
    /// flagged: a mine's production (a freed abandoned mine's drawn resource), a Shipyard's boat
    /// tile.
    ObjectOwned {
        object_type: u16,
        anchor: Pos,
        production: Option<Amount>,
        boat_tile: Option<Pos>,
    },
    /// E24 M5 T11b (v104; SRV-Q26 (c)): a hero came into the viewer's sight, told just before
    /// the step, jump or garrison exit that brings it there: what the viewer sees of it, its
    /// type (none where the game's store holds no details), owner, tile and boat's type; since
    /// v163 (E24 M8 T10) the way it faces there.
    HeroSighted {
        hero: u16,
        hero_type: Option<u16>,
        owner: u8,
        pos: Pos,
        boat: Option<u8>,
        facing: u8,
    },
    /// E24 M8 T10 (v163; ADV-MOV-017): a hero in the viewer's sight turned without a step, toward
    /// what it visits from beside, before that visit; the way it faces, eight from up, clockwise.
    HeroTurned {
        hero: u16,
        facing: u8,
    },
    // E09 T80a (v118): an Obelisk's visit told to the visitor's team, `first` when it marked it.
    ObeliskVisited {
        hero: u16,
        object_type: u16,
        anchor: Pos,
        first: bool,
    },
    // E09 T82 (v128): a hero's dig, its Hole (the type's handle; none in a part without one) on
    // `at`, `found` to the hero's team alone (`None` for another viewer).
    Dug {
        hero: u16,
        hole: Option<u16>,
        at: Pos,
        found: Option<bool>,
    },
    /// E12 T34b (v147; ADV-INF-010, -011, E12 decision 76): View Earth's or View Air's world
    /// view, its caster's owner's alone, after the cast's `SpellCast`: the spell, its mastery and
    /// the view (`super::world`), which the session builds from the game after the command.
    WorldViewed {
        hero: u16,
        spell: WorldSpell,
        mastery: u8,
        view: WorldView,
    },
}

/// A part of what a player learned of an object by its own or its ally's visit
/// (`h3_adventure::KnownPart`; E10 T3b2, v91): [`super::Known`] part by part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KnownPart {
    /// A Shrine's spell; none for one without a spell to give.
    Spell {
        /// The spell's handle.
        spell: Option<u16>,
    },
    /// A Witch Hut's skill; none for one whose every skill is banned.
    Skill {
        /// The skill's handle.
        skill: Option<u16>,
    },
    /// An entry of a gift's drawn price, in the price's order; none for a free price.
    Price {
        /// The entry.
        entry: Option<Amount>,
    },
    /// Whether a find is emptied, as the visit left it.
    Emptied {
        /// It is emptied.
        emptied: bool,
    },
    /// That the viewer's team visited it, nothing more.
    Visited,
    /// A Seer's Hut's seer (v172).
    Seer {
        /// Its place among the names.
        seer: u8,
    },
    /// A skill a University offers, in its draw's order (v171): its visitor's owner's alone.
    Offered {
        /// The skill's handle.
        skill: u16,
    },
}

/// Why a visit gave nothing (`h3_adventure::NothingWhy`): a bonus visitable's, since v171 a
/// once-per-hero gift's (MCL-Q42 (a)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NothingWhy {
    /// The hero holds the kind's mark, or the object's own once-per-hero mark.
    Visited,
    /// The hero's spell points are at or above what the object gives.
    Full,
    /// The Magic Spring's entrance is emptied this week.
    Emptied,
    /// The Library of Enlightenment does not admit the hero (its level; v171).
    Refused,
}

/// Why an accepted cast on the map failed, its spell points spent but for `NoBoat`
/// (`h3_adventure::CastFailure`; E08 T143a, v83; MCL-Q216).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastFailure {
    /// The chance draw came above the spell's chance.
    Chance,
    /// Summon Boat found no boat to bring and made none: free, no `HeroChanged` follows
    /// (MCL-Q216).
    NoBoat,
    /// The target held nothing the spell acts on, or could not take the hero (a Dimension Door's
    /// explored target of the wrong kind, never revealed; E08 T145's audit).
    Target,
}

/// Why a Shipyard builds no boat (`h3_adventure::ShipyardBlock`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShipyardBlock {
    /// It has no boat tile.
    NoTile,
    /// A boat or a hero is on its boat tile.
    Taken,
}

/// What a quest object told its visitor (`h3_adventure::QuestText`; E12 T15a, v134).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestText {
    /// No quest, a completed one or a Seer's Hut's expired one: the hut's empty message.
    Empty,
    /// The quest's first text, at the player's first visit.
    Proposal,
    /// The quest's progress text, at a later visit whose hero does not meet the mission.
    Progress {
        /// What of the mission's list, as the quest log tells it, the hero does not bring, a bit
        /// each entry, the first the lowest (the first 32; v172): the primary skills, the
        /// artifacts, the creatures or the resources the original's text and pictures name; 0 for
        /// a mission without a list.
        missing: u32,
    },
    /// A Quest Guard's expired text.
    Expired {
        /// Its variant, 0 to 2 (ADV-QST-014; v172): no log lists a guard first visited past its
        /// deadline.
        variant: u8,
    },
    /// The hero brings all it asks and the engine's own rule refuses it (MCL-Q567 (b); v172); the
    /// client's own words, the original has none.
    Refused {
        /// Which rule.
        why: QuestRefusal,
    },
}

/// Why the engine refuses a quest whose mission its visitor meets
/// (`h3_adventure::QuestRefusal`; v172).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestRefusal {
    /// The take would leave the hero without a creature.
    LastCreature,
    /// The hero cannot be given the reward (the log tells it: an artifact, a secondary skill or a
    /// spell).
    Reward,
}

/// A change of a hero's details (`h3_heroes::HeroChange`).
#[allow(missing_docs)] // the variants and fields are documented on `h3_heroes::HeroChange`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum HeroChange {
    GainExperience {
        amount: u32,
    },
    SetSpellPoints {
        points: u16,
    },
    AddArtifact {
        artifact: Artifact,
    },
    RemoveArtifact {
        place: ArtifactPlace,
    },
    PlaceArtifact {
        artifact: Artifact,
        at: ArtifactPlace,
    },
    LearnSpell {
        spell: u16,
    },
    GainLevel {
        primary: PrimarySkill,
        learned: Option<u16>,
        offered: OfferLevels,
    },
    /// Primary skills gained: attack, defense, power, knowledge.
    GainPrimary {
        primary: [u8; 4],
    },
    RaiseSkill {
        skill: u16,
        level: u8,
    },
}
