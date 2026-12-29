//! A record's visits told (E24 M4 T4b1, *provisional*; `docs/epics/E24-design.md` §5.14): what
//! one of the viewer's visits in a whole game's record shows, as Part A built it (T2: the finds,
//! the questions and choices), its facts the record's events and its answers the record's.
//!
//! - **A find told** ([`Told::Find`], [`crate::finds::Find`]): a Temple (96: the once-mark's
//!   morale gained, else nothing gained, visited), a resource pile (79: the resource gained), an
//!   artifact (5: the artifact added), a Learning Stone (100: the experience gained; its box's
//!   picture the record's amount), a Star Axis (61: its Spell Power gained) and a Windmill (112:
//!   the resource gained, else emptied); the object taken where an `ObjectRemoved` says so. Since
//!   E24 M5 T9c1 (design §5.43) the Mercenary Camp (51), the Marletto Tower (23) and the Garden of
//!   Revelation (32) as the Star Axis (their skill gained), the Library of Enlightenment (41: its
//!   four skills gained) and an Idol of Fortune (38: its once-mark's luck, morale or both); each
//!   visited by a `NothingGained`, and the Library's refusal by the level (E24 L5, MCL-Q42 (a));
//!   with them the Arena, the Schools and the Tree of Knowledge the hero visited already
//!   ([`crate::finds::Find::Asked`]: their box, no question). Since E24 M5 T9c2 (design §5.44) the
//!   luck, morale and movement objects ([`crate::finds::BONUSES`]: their once-mark's morale or
//!   luck gained), a Fountain of Fortune (30: its once-mark's luck, its picture by the sign) and
//!   a Temple's seventh day (its morale +2: two pictures); each visited by a `NothingGained`.
//!   Since E24 M5 T9c3 (design §5.45) a Magic Spring (48: its spell points set, else emptied or
//!   full by a `NothingGained`), the Sirens (92: its once-mark with the experience and the slots
//!   the `SirensLoss`es leave, else visited) and the Stables (94: its week mark, its
//!   `CreaturesUpgraded`, else visited); the slots against the army the hero held.
//! - **A question or a choice** ([`Told::Ask`], [`crate::asks::Ask`]) with the record's answer
//!   ([`Answered`]): the Arena (4: the skill raised by the answer's gain), Pandora's Box (6: the
//!   answer's gains as its rewards), a treasure chest (101: the part chosen by the answer's
//!   gain) and since E24 M4 T6 (R2-2) a School of Magic (47: a skill bought, its gain and price the
//!   answer's), since E24 M5 T8 (F3, R3-1) a School of War (107) the same. Since E24 L12 (MCL-Q41 (a))
//!   a choice's parts whole and a School left, and a guards' question declined, by the decision the
//!   session told ([`Visit::decision`]); a record before protocol v123 holds none: the part not
//!   taken none, a School left and a declined question not shown.
//! - **What the panels show** ([`gain`]): the resources gained, the primary skills raised, a
//!   once-mark's morale and luck, the experience.
//! - **A flag raised** (E24 M4 T4b2, design §5.15): a mine (53: its resource its type's) and a
//!   Lighthouse (42) whose visit the record's `ObjectFlagged` makes the visitor's, a find told
//!   with the record's new owner; a dwelling (17, 20; since E24 M4 T6 17 alone) flagged so, then
//!   its hire's question with the record's answer: accepted, its free creatures as the record
//!   tells them (joined, refused for want of room, none; another answer, or none told: nothing,
//!   its gap).
//!
//! A visit of another class, or whose events tell none of these, tells nothing here (its frames
//! differ from the original's: their gaps). A find's numbers the record gives replace the tables'
//! (Part A's rules for the facts at a sequence's 0); its texts and pictures are Part A's.
//!
//! Since E24 M4 T6 (the reviewers' R2-1 to R2-8):
//!
//! - **Each visit laid out on its own** ([`lay`], [`Laid`]): every visit of the record to a tile
//!   its own find, played at its own walk's end, with its own box, gain, flag and level-ups (a
//!   Windmill taken, then found empty; Pandora's Box declined, then opened); a question's answers
//!   but the record's left out ([`Kept`]).
//! - **Pandora's Box's rewards** as the record tells them (R2-4, [`Told::Ask`]'s `OpenBox`): the
//!   experience, the primary and secondary skills, the spell points and the morale and luck
//!   changed (against [`Held`]), the resources gained and lost, the artifacts, the spells learned
//!   and the creatures joined; since E24 M5 T6e3 a Box whose guards the answer fights its
//!   question accepted, its rewards the battle's rest's (the client's battle the OK's). What the
//!   record does not tell (a part the hero does not get) is MCL-Q54's.
//! - **An artifact picked up** (R2-6): the primary skills of the artifact the record's
//!   `AddArtifact` adds (the tables' `artifact_skills`, as Part A's), on its window, taken as worn
//!   (*provisional*: a record before protocol v130 does not tell where it lands; since E24 M8
//!   T3e1 its `GameDetails` after the visit do, folded into the view but not read here). Since E24
//!   M6 T3a (MCL-Q65) a record's alone: play's status takes the engine's facts after the pickup.
//! - **A dwelling of class 20** (R2-5): a record's hire tells nothing (play asks its question,
//!   ADVEVENT 36, since E24 M6 T2b: [`opened`]).
//! - **A flag in its owner's colour** (the reviewers' R3-1, R3-4): the record's `ObjectFlagged`
//!   names the owner by its player id, which `super::played` turns into its colour
//!   ([`Visit::flag`]); a visit that raises a flag and tells nothing else Part A builds (a
//!   dwelling's hire not built, a Shipyard, an abandoned mine, a guarded dwelling) raises it
//!   alone ([`Told::Flagged`]), so that every flag the viewer's visits raise is drawn.
//!
//! Since E24 M5 T4c (design §5.28, *provisional*; `MCL-STUB-7`): live, a decision the view does
//! not ask is its notice ([`Ask::Notice`], [`crate::notice`]), its every answer its OK's; a visit
//! is placed where the engine's walk ended ([`Placed`]: from beside where it stops one short, a
//! monster's zone entered on the monster, a meeting on no object); a town entered shows the town
//! screen's notice ([`Told::Notice`]).
//!
//! Since E24 M5 T6e3 (design §5.37, *provisional*): a record's guards' question whose OK began
//! the battle is play's by the object's class ([`told`]'s `guards_asked`), an event's guards'
//! battle a fight, a record's monster's and event's fight placed as play's ([`Placed::beside`]).

use alloc::boxed::Box;
use alloc::string::String;

use alloc::vec::Vec;

use h3_map::model::{Pos, Rewards};
use h3_protocol::wire::game::{
    AdventureEvent, Answer, ArenaChoice, ArmyRef, ArmySlot, ChestChoice, ChoiceKind, Consent,
    Decision, GameEvent, HeroChange, NothingWhy, OfferKind, PrimarySkill, SchoolChoice,
    ShipyardBlock, ThievesGuild, VisitRest,
};
use h3_protocol::wire::{Outcome, Side};

use super::creatures::NONE;
use super::played::{Battled, Held, Taught, Visit};
use crate::asks::{Ask, Offer as AskOffer, QuestAsk, Recruit, Reveal};
use crate::finds::gifts::{self, Gift, Lesson};
use crate::finds::plain::{self, Plain};
use crate::finds::spoils::Treasure;
use crate::finds::{Find, FindArt, Gain, Refusal, Told as Said};
use crate::hover::Marks;
use crate::live::{KingdomTown, Stack};
use crate::notice::Notice;
use crate::scholar::Scholar;

/// A Temple's class.
const TEMPLE: u32 = 96;
/// A resource pile's.
const PILE: u32 = 79;
/// An artifact's.
pub(super) const ARTIFACT: u32 = 5;
/// The random artifacts' first and last (any, treasure, minor, major, relic): a new game made each
/// an artifact, which the view names (E24 L5); its pickup the record tells by its `AddArtifact`
/// (E24 M5 T4c, T4's game: taken with no box before).
pub(super) const RANDOM_ARTIFACT: u32 = 65;
pub(super) const RANDOM_RELIC: u32 = 69;
/// A Learning Stone's.
const STONE: u32 = 100;
/// The Idol of Fortune's (E24 M5 T9c1).
const IDOL: u32 = 38;
/// The Library of Enlightenment's (E24 M5 T9c1).
const LIBRARY: u32 = 41;
/// A Fountain of Fortune's (E24 M5 T9c2).
const FORTUNE: u32 = 30;
/// A Magic Spring's, the Sirens' and the Stables' (E24 M5 T9c3).
const SPRING: u32 = 48;
const SIRENS: u32 = 92;
const STABLES: u32 = 94;
/// A Windmill's.
const WINDMILL: u32 = 112;
/// The Arena's.
const ARENA: u32 = 4;
/// Pandora's Box's.
const PANDORA: u32 = 6;
/// A treasure chest's.
const CHEST: u32 = 101;
/// A School of Magic's (E24 M4 T6, R2-2).
const SCHOOL: u32 = 47;
/// A School of War's (E24 M5 T8, F3, R3-1).
const SCHOOL_OF_WAR: u32 = 107;
/// A mine's.
const MINE: u32 = 53;
/// A wandering monster's (E24 M4 T5b2).
const MONSTER: u32 = 54;
/// A hero's (E24 M5 T6c, design §5.34: another player's, fought on its tile, where no object of
/// the map's stands: [`Placed::class`]).
pub const HERO: u32 = crate::live::HERO_CLASS;
/// A Lighthouse's.
const LIGHTHOUSE: u32 = 42;
/// A dwelling's.
const DWELLING: u32 = super::dwellings::DWELLING;
/// A dwelling's of several creatures.
const DWELLINGS: u32 = super::dwellings::DWELLINGS;
/// A random dwelling's whose drawn type the view could not place on a class (E24 M6 T8, R1-1:
/// `super::became`, a pack's own type): asked by its offer all the same.
const RANDOM_DWELLING: core::ops::RangeInclusive<u32> =
    super::dwellings::RANDOM_DWELLING..=super::dwellings::RANDOM_FACTION_DWELLING;
/// A Refugee Camp (E24 M6 T2b: its hire's question).
const CAMP: u32 = crate::asks::CAMP;
/// A War Machine Factory (E24 M6 T2b: its hire's question).
const FACTORY: u32 = 106;
/// A creature bank's (E24 M5 T6e1: the attack kinds, class 16 and Dragon Utopia's).
const BANK: u32 = 16;
/// Dragon Utopia's.
const UTOPIA: u32 = 25;
/// The search kinds' (E24 M5 T6e1: the Derelict Ship, the Crypt, the Shipwreck).
const DERELICT_SHIP: u32 = 24;
const CRYPT: u32 = 84;
const SHIPWRECK: u32 = 85;
/// An event's (none drawn: its removal shows nothing).
const EVENT: u32 = 26;
/// The map garrisons' two classes (E24 M7's review, item 3: another's or a neutral one's battle a
/// find's fight, design-m7 §7.106).
pub const GARRISONS: [u32; 2] = [33, 219];
/// A Sign's class and an Ocean Bottle's (E24 M8 T9: their messages, `MessageRead`).
const SIGN: u32 = 91;
const BOTTLE: u32 = 59;
/// Gold's place among the resources.
const GOLD: usize = 6;
/// Gold's handle (as a price's `[resource, amount]`).
const GOLD_HANDLE: i32 = 6;
/// Gems' handle.
pub(super) const GEMS: u16 = 5;
/// Wood's handle (E24 M6 T6a: a boat's price).
const WOOD_HANDLE: i32 = 0;
/// A Shipyard's class (E24 M6 T6a).
const SHIPYARD: u32 = crate::hover::SHIPYARD;
/// The Tree of Knowledge's class.
const TREE: u32 = 102;
/// The Warrior's Tomb's.
const TOMB: u32 = 108;
/// The Pyramid's.
const PYRAMID: u32 = 63;
/// A Border Guard's.
const BORDER_GUARD: u32 = 9;
/// A Cartographer's.
const CARTOGRAPHER: u32 = 13;
/// A monster's count in the view's word (its first of the count's word).
const COUNT: u32 = 0xFFF;
/// A town's (as the game loads it).
const TOWN: u32 = 98;
/// A Magic Well's (E24 L1).
const WELL: u32 = 49;
/// The Shrines' (E24 L1: of the first circle to the third).
const SHRINE: u32 = 88;
const SHRINE_THIRD: u32 = 90;
/// A Witch Hut's (E24 L1).
const HUT: u32 = 113;
/// A Seer's Hut's, a Quest Guard's (E24 L9b).
const SEER: u32 = 83;
const QUEST_GUARD: u32 = 215;
/// A Keymaster's Tent's and a Border Gate's (E24 L9b).
const TENT: u32 = 10;
const BORDER_GATE: u32 = 212;
/// The Redwood Observatory's (E24 M5 T4c).
const OBSERVATORY: u32 = 58;
/// The Pillar of Fire's.
const PILLAR: u32 = 60;

/// The object of a live visit's notice on a tile with no object's entrance ([`lay`]: a meeting's,
/// the visited hero's tile; E24 M5 T4c): none of the map's.
pub const NO_OBJECT: usize = usize::MAX;

/// What a visit shows (the module's documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// A find told: its facts, what the panels show at its box's close and whether its object is
    /// taken off the map.
    Find {
        /// The find.
        find: Find,
        /// What the panels show.
        gain: Gain,
        /// The object taken.
        taken: bool,
        /// The colour its flag is raised in (E24 M4 T4b2: the record's `ObjectFlagged`).
        flag: Option<u8>,
    },
    /// A question or a choice and the answer the record gives it.
    Ask {
        /// The question.
        ask: Ask,
        /// The answer.
        answered: Answered,
        /// The colour the object's flag is raised in before it asks (E24 M4 T4b2: a dwelling's).
        flag: Option<u8>,
    },
    /// A wandering monster fought at once (E24 M4 T5b2, design §5.21): the record's battle, its
    /// winner, what the map shows after it and the experience gained. Since E24 M5 T6c (design
    /// §5.34) another player's hero (on no object: [`HERO`]) or town fought from beside the same,
    /// with what its end took or gave.
    Fight {
        /// The record's number of the `GameEvents` whose `BattleStarted` began it.
        battle: u32,
        /// The winner: 0 the attacker, 1 the defender (an attacker's retreat or surrender), −1
        /// none.
        winner: i32,
        /// The monster taken off the map after it (`ObjectRemoved`).
        taken: bool,
        /// The hero gone after it (`HeroRemoved` of the visit's hero).
        lost: bool,
        /// The experience gained.
        experience: i32,
        /// Another hero gone after it (E24 M5 T6c: `HeroRemoved` of another than the visit's, the
        /// defending hero beaten).
        beaten: bool,
        /// The town taken after it (E24 M5 T6c: `TownCaptured`), as the town list shows it: its
        /// faction the object's subclass, its Fort and its building today the record's last
        /// `TownChanged` of it.
        captured: Option<KingdomTown>,
        /// The visit's hero's army after it as the record told it (E24 M8 T3d:
        /// [`Battled::army`]); none: as it was.
        army: Option<[Option<Stack>; 7]>,
        /// Hidden (E24 M8 T6c, [`Battled::hidden`]).
        hidden: bool,
    },
    /// A neutral mine's guards' question accepted and their battle (E24 M4 T5b2, design §5.21):
    /// the battle, its winner, the colour of the flag raised after it (the record's
    /// `ObjectFlagged`), the mine's resource (an abandoned mine's the one the game drew, by its
    /// `ObjectOwned`: E24 L5, MCL-Q48 (a)) and the experience gained; since E24 M4 T6 (the reviewers' R5-4,
    /// R3-2) whether the hero is gone after it.
    Guarded {
        /// The record's number of the `GameEvents` whose `BattleStarted` began it.
        battle: u32,
        /// The winner, as [`Told::Fight`]'s.
        winner: i32,
        /// The hero gone after it (`HeroRemoved`: beaten, retreated or a draw).
        lost: bool,
        /// The flag's colour.
        flag: Option<u8>,
        /// The resource.
        resource: u8,
        /// The experience gained.
        experience: i32,
        /// The visit's hero's army after it as the record told it (E24 M8 T3d:
        /// [`Battled::army`]); none: as it was.
        army: Option<[Option<Stack>; 7]>,
        /// Hidden (E24 M8 T6c, [`Battled::hidden`]).
        hidden: bool,
    },
    /// A flag raised and nothing else built (E24 M4 T6, the reviewers' R3-4, *provisional*): a
    /// dwelling whose hire is declined, not free or of class 20, a Shipyard, an abandoned mine, a
    /// guarded dwelling's battle won; the object the owner's from the visit's end on, no box.
    Flagged {
        /// The flag's colour.
        flag: u8,
    },
    /// An object the visit takes off the map and nothing else built (E24 M4 T6, *provisional*):
    /// one visited from beside whose visit Part A does not build, taken as a pickup is, no box;
    /// since E24 L1 (design §9.10) with what its events give, as a find's.
    Taken {
        /// What the panels show.
        gain: Gain,
    },
    /// Live, a visit that tells nothing built but opens level-ups (E24 M5 T4b, design §5.27: the
    /// Tree of Knowledge's free level): no box, what the panels show, then its level-ups' dialogs
    /// (the engine holds them open). Since E24 M5 T8 (F3, R3-5) one with no level-up whose events
    /// give the panels something (an object whose box is not built: since E24 M5 T9c3 none of
    /// the bonus visitables, `MCL-STUB-17` lifted; a Wagon's) the same.
    Levels {
        /// What the panels show.
        gain: Gain,
    },
    /// A teleporter's visit whose jump is all it shows (E24 L1, design §9.17: a monolith's, a
    /// Subterranean Gate's, a Whirlpool's that took nothing): no box, the jump the loop's
    /// ([`crate::timeline::Took::leaps`]).
    Leap,
    /// A Seer's Hut's or a Quest Guard's visit that asks nothing (E24 L9b): the boxes its errand
    /// tells ([`super::errands::Errand::boxes`]).
    Errand,
    /// A record's meeting after what Scholar taught (E24 M6 T9, design-m6 §6.59): its box alone, the
    /// meeting's window not a record's.
    Scholar(Scholar),
    /// Live, a screen the visit opens with no decision (E24 M5 T4c, design §5.28, `MCL-STUB-7`: a
    /// hero's entry into a town, the town screen of M7): its notice, a box of its own whose OK
    /// closes it.
    Notice(Notice),
    /// A Den of Thieves' visit (E24 M7 T6b4, design-m7 §7.44; `visit_object`'s case 97): the
    /// Thieves' Guild its events tell ([`thieves`]): ADVEVENT 142's box, then the guild's window
    /// over the map where the host takes it.
    Thieves(ThievesGuild),
    /// An Obelisk's visit (E24 L8, design-last §9.82; `visit_object` 0x4A9872): the `first` of the
    /// player's shows ADVEVENT 96's box, then its puzzle map where the host takes it, a later one
    /// ADVEVENT 97's alone.
    Obelisk {
        /// Whether it is the player's first there.
        first: bool,
    },
    /// An event's firing without guards (E24 M8 T9; `event_fire`
    /// 0x4A0ED0, `grant_rewards` 0x49FA90): the map's text as the record told it (`EventFired`)
    /// in the first of the boxes of what it gave ([`crate::finds::rewards`]).
    Event {
        /// The text; empty for none.
        text: String,
        /// What it gave, by the record's events.
        rewards: Rewards,
        /// The visit's hero's name, which the boxes' own texts hold.
        hero: String,
    },
}

/// Which of a question's answers the record's takes: its OK or a choice's first picture, a
/// choice's second picture, its Cancel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answered {
    /// The OK, or the first picture.
    Yes,
    /// The second picture.
    Second,
    /// The Cancel.
    No,
    /// None yet: live, the host holds the engine's decision open (E24 M5 T4b, design §5.27),
    /// every answer the host's ([`opened`]).
    Open,
}

/// What `visit` of an object of `class` and `subclass` shows (the module's documentation), the
/// hero named `hero` in Pandora's Box's boxes; none for another class or events that tell none.
/// Since E24 M4 T6 (the reviewers' R3-1, R3-4) a visit whose flag the record raises shows at
/// least that ([`Told::Flagged`]), in its owner's colour ([`Visit::flag`]).
///
/// Since E24 M4 T6 (*provisional*) a visit that takes an object off the map (an event's aside) and
/// tells nothing else takes it alone ([`Told::Taken`]), so that the map does not keep it.
///
/// Since E24 M5 T6e3 (design §5.37) a record's guards' question accepted and fought is play's
/// ([`guards_asked`]), and an event's guards' battle a fight as a monster's. Since E24 M7 T6b4
/// (design-m7 §7.44) a Den of Thieves' guild ([`Told::Thieves`]).
#[must_use]
pub fn told(visit: &Visit, class: [u32; 2], hero: &str) -> Option<Told> {
    guards_asked(visit, class)
        .or_else(|| thieves(&visit.events).map(Told::Thieves))
        .or_else(|| obelisk(&visit.events))
        .or_else(|| shown(visit, class, hero))
        .or_else(|| declined(visit, class, hero))
        .or_else(|| visit.flag.map(|flag| Told::Flagged { flag }))
        .or_else(|| {
            (class[0] != EVENT && removes(&visit.events)).then(|| Told::Taken {
                gain: given(visit, &visit.events),
            })
        })
        .or_else(|| {
            let leaps = visit.events.iter().any(|e| {
                matches!(
                    e,
                    GameEvent::Adventure {
                        event: AdventureEvent::HeroTeleported { hero, to: Some(_), .. }
                    } if *hero == visit.hero
                )
            });
            leaps.then_some(Told::Leap)
        })
}

/// An Obelisk's visit by its `events` (E24 L8); none without one.
fn obelisk(events: &[GameEvent]) -> Option<Told> {
    events.iter().find_map(|e| match e {
        GameEvent::Adventure {
            event: AdventureEvent::ObeliskVisited { first, .. },
        } => Some(Told::Obelisk { first: *first }),
        _ => None,
    })
}

/// The Thieves' Guild a Den of Thieves' visit's `events` tell (E24 M7 T6b4, design-m7 §7.44):
/// its `ThievesGuildSeen`'s level, then the parts after it folded in their order
/// (`ThievesGuild::see`); none without one.
#[must_use]
pub fn thieves(events: &[GameEvent]) -> Option<ThievesGuild> {
    let (at, level) = events.iter().enumerate().find_map(|(k, e)| match e {
        GameEvent::ThievesGuildSeen { level, .. } => Some((k, *level)),
        _ => None,
    })?;
    let mut guild = ThievesGuild::at(level);
    for event in &events[at + 1..] {
        match event {
            GameEvent::GuildPartSeen { part, .. } => guild.see(*part),
            _ => break,
        }
    }
    Some(guild)
}

/// A record's guards' question whose OK began the visit's battle (E24 M5 T6e3, design §5.37,
/// *provisional*): play's question ([`opened`]) by the object's class, since a record holds no
/// offer (its `OfferOpened` names none): a creature bank's ([`Ask::Bank`]), Dragon Utopia's, a
/// search kind's, a dwelling's guards' ([`Ask::Guarded`]: the battle's first snapshot's, its
/// count the first of its count's word, [`super::Battled::guards`]) and every other object's
/// ([`Ask::Text`] with no text: the client gives the map's), answered by its OK, the object's
/// flag the record's. None for another answer, a battle no answer began, or a mine's (its own,
/// [`Told::Guarded`]), Pandora's Box's (its rewards', [`asked`]), a monster's, a hero's, a
/// town's or an event's.
fn guards_asked(visit: &Visit, [class, subclass]: [u32; 2]) -> Option<Told> {
    let (
        Answer::Offer {
            consent: Consent::Accept,
        },
        began,
    ) = visit.answers.first()?
    else {
        return None;
    };
    let battle = visit.battle.as_ref().filter(|_| {
        began
            .iter()
            .any(|e| matches!(e, GameEvent::BattleStarted { .. }))
    })?;
    let ask = match class {
        MINE | PANDORA | MONSTER | HERO | TOWN | EVENT => return None,
        BANK => Ask::Bank {
            kind: subclass,
            looted: false,
        },
        UTOPIA => Ask::Utopia,
        DERELICT_SHIP | CRYPT | SHIPWRECK => Ask::Search(class),
        DWELLING | DWELLINGS => {
            let (creature, count) = battle.guards?;
            Ask::Guarded {
                dwelling: subclass,
                guards: Stack {
                    creature,
                    count: i32::try_from(super::hover::counted(count)).unwrap_or(i32::MAX),
                },
                several: class == DWELLINGS,
            }
        }
        _ => Ask::Text(String::new()),
    };
    Some(Told::Ask {
        ask,
        answered: Answered::Yes,
        flag: visit.flag,
    })
}

/// A record's guards' question declined (E24 L12, `MCL-STUB-15` lifted): play's question ([`opened`])
/// by the decision the session told ([`Visit::decision`]): a mine's, a bank's, a dwelling's, a search
/// kind's, a guarded pile's or artifact's; its answer nothing. None in a record that tells none.
fn declined(visit: &Visit, class: [u32; 2], hero: &str) -> Option<Told> {
    let (
        Answer::Offer {
            consent: Consent::Decline,
        },
        _,
    ) = visit.answers.first()?
    else {
        return None;
    };
    let decision = visit.decision.as_ref()?;
    let Decision::Offer { offer } = decision else {
        return None;
    };
    let guards = matches!(
        offer.kind,
        OfferKind::Fight { .. }
            | OfferKind::Guarded { .. }
            | OfferKind::Search {}
            | OfferKind::SearchPyramid {}
    );
    guards
        .then(|| live(visit, decision, (class, None), hero))
        .flatten()
}

/// The question a live visit of an object of `class` and subclass asks while the host holds
/// `decision` open (E24 M5 T4b, design §5.27, *provisional*): its facts the engine's (the viewer's
/// open decision as the engine projects it; a monster's creature its subclass and its count the
/// first of its word as the view shows it, `word`), its hero named `hero` (Pandora's Box's
/// boxes); its answers the host's. A treasure chest's gold and experience, the Arena's gain, a
/// School's gain and price, Pandora's Box (its rewards told by the answer), the Warrior's Tomb
/// (its artifact told by the answer), the Tree of Knowledge's price in gold or gems, a
/// Cartographer's map, a Border Guard's passage, the Pyramid, a wandering monster's offer to join
/// free or for its price (its gold's) and its flight (each next offer the engine's next decision:
/// no flight of the client's); none for a level-up. Since E24 M5 T4c (design §5.28) a decision
/// the view does not ask its notice ([`Ask::Notice`], [`Notice::of`]: a dwelling's hire, a
/// Shipyard's boat and every window of M6 and M7 but a level-up's), whatever the object.
///
/// Since E24 M5 T8 (F3, R3-1, *provisional*) chosen by the decision's kind first where it names its
/// question whatever the object's class (the view's class may be the map file's: a random
/// artifact's or dwelling's; a random monster's until E24 M5 T9a): a choice of a
/// primary skill the Arena's without leaving, else a School's (of War where its first skill is
/// Attack: ADVEVENT 158), a monster's offers a monster's (its creature the tile's subclass); and
/// every offer left (its object's class not the one the view places it on) a visit's
/// notice ([`Notice::Visit`]), declined at its OK ([`crate::notice::closing`]), so that no decision
/// stays open unseen; a chest's choice is asked whatever the class (E24 M7's review, item 3).
///
/// Since E24 M5 T6e1 (design §5.37, *provisional*; no longer `MCL-STUB-7`'s notices) the guards'
/// questions, their OK the battle: a mine's (ADVEVENT 84, [`Ask::Mine`]: a neutral one's; another
/// player's, 187, the caller's by the object's owner: [`owned`]), a creature bank's (ADVEVENT 32
/// with its kind, the subclass: [`Ask::Bank`]), Dragon Utopia's ([`Ask::Utopia`]), a search
/// kind's ([`Ask::Search`]), a dwelling's guards (GENRLTXT 422, [`Ask::Guarded`]: the offer's
/// creature, by the original's number once `super::Creatures::decision` numbered it, and the
/// first count of its count word) and every other object's guards' question (a guarded pile's, an
/// artifact's, a scroll's: [`Ask::Text`] with the object's own text the offer carries since E24
/// M8 T3b, MCL-Q62 (a), or a guarded artifact's [`Ask::Artifact`] with the guards' first stack it
/// carries, MCL-Q84 (a); with neither no text).
#[must_use]
pub fn opened(
    decision: &Decision,
    [class, subclass]: [u32; 2],
    word: Option<u32>,
    hero: &str,
) -> Option<Ask> {
    let clamp = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
    // The dwelling its names go by: none where the view did not resolve a random one.
    let random = RANDOM_DWELLING.contains(&class);
    let dwelling = if random { u32::MAX } else { subclass };
    let monster = |offer| Ask::Monster {
        stack: Stack {
            creature: u16::try_from(subclass).unwrap_or(u16::MAX),
            count: word.map_or(0, |w| clamp(w & COUNT)),
        },
        offer,
        room: true,
        flees: false,
    };
    let asked = match decision {
        Decision::Choice { choice } => match (&choice.kind, class) {
            // Whatever the class (E24 M7's review, item 3): the engine takes the chest off the map
            // before its choice, so asked again nothing of it stands there, and a notice's answer
            // would choose the gold for the player.
            (ChoiceKind::Chest { gold, experience }, _) => Some(Ask::Chest {
                gold: clamp(gold.amount),
                experience: clamp(*experience),
            }),
            // By the choice's kind (E24 M5 T8, F3, R3-1): the Arena's, else a School's.
            (
                ChoiceKind::Primary {
                    amount,
                    leave: false,
                    ..
                },
                _,
            ) => Some(Ask::Arena(i8::try_from(*amount).unwrap_or(i8::MAX))),
            (
                ChoiceKind::Primary {
                    skills,
                    amount,
                    price,
                    leave: true,
                },
                _,
            ) => {
                let price = price.first().map_or([GOLD_HANDLE, 0], |p| {
                    [i32::from(p.resource), clamp(p.amount)]
                });
                Some(Ask::School {
                    gain: i8::try_from(*amount).unwrap_or(i8::MAX),
                    price,
                    war: skills[0] == PrimarySkill::Attack,
                })
            }
        },
        Decision::Offer { offer } => match (&offer.kind, class) {
            (OfferKind::OpenBox { text }, PANDORA) => Some(Ask::OpenBox {
                rewards: Rewards::default(),
                hero: String::from(hero),
                text: text.clone(),
            }),
            (OfferKind::Search {}, TOMB) => Some(Ask::Tomb {
                artifact: None,
                morale: 0,
            }),
            (OfferKind::Gift { price }, TREE) => Some(Ask::Tree {
                gems: price.iter().any(|p| p.resource == GEMS),
                visited: false,
                poor: false,
            }),
            (OfferKind::Reveal { price }, CARTOGRAPHER) => Some(Ask::Maps {
                kind: subclass,
                price: price.first().map_or([GOLD_HANDLE, 0], |p| {
                    [i32::from(p.resource), clamp(p.amount)]
                }),
                reveal: Reveal::None,
            }),
            (OfferKind::Pass {}, BORDER_GUARD) => Some(Ask::Pass),
            // A quest's completion (E24 L9b): its text and picture its errand's
            // (`super::errands::Errand::question`).
            (OfferKind::Quest { .. }, _) => Some(quest(class, Gain::default())),
            // The hire's questions (E24 M6 T2b, design §6.4): their OK the engine's accept, the
            // hire dialog the engine opens then play's (`crate::recruit`). A random dwelling the
            // view did not resolve by the offer's creatures (E24 M6 T8, R1-1).
            (OfferKind::Hire { creatures }, _)
                if class == DWELLING || random && creatures.len() < 2 =>
            {
                Some(Ask::Hire {
                    dwelling,
                    joins: Stack {
                        creature: creatures.first().copied().unwrap_or(NONE),
                        count: 0,
                    },
                    free: false,
                    room: true,
                    flag: false,
                })
            }
            (OfferKind::Hire { creatures }, _) if class == DWELLINGS || random => {
                let mut four = [NONE; 4];
                for (slot, &creature) in four.iter_mut().zip(creatures) {
                    *slot = creature;
                }
                Some(Ask::Recruit(Recruit::Four {
                    dwelling,
                    creatures: four,
                }))
            }
            (OfferKind::Hire { creatures }, CAMP) => Some(Ask::Recruit(Recruit::Camp {
                creature: creatures.first().copied().unwrap_or(NONE),
            })),
            (OfferKind::Hire { .. }, FACTORY) => Some(Ask::Recruit(Recruit::Factory)),
            // A Shipyard's boat (E24 M6 T6a, design-m6 §6.31): its dialog at the offer's price,
            // its boat tile told by the answer (`live`); the visit's flag the record's.
            (OfferKind::Boat { price }, SHIPYARD) => {
                let amount = |handle: i32| {
                    price
                        .iter()
                        .filter(|p| i32::from(p.resource) == handle)
                        .fold(0_u32, |sum, p| sum.saturating_add(p.amount))
                };
                Some(Ask::Shipyard {
                    visit: crate::shipyard::Visit::Dialog { tile: None },
                    flag: false,
                    hero: String::from(hero),
                    price: [amount(GOLD_HANDLE), amount(WOOD_HANDLE)],
                })
            }
            (OfferKind::SearchPyramid {}, PYRAMID) => Some(Ask::Pyramid),
            // A monster's offers by their kind, whatever the class (E24 M5 T8, F3, R3-1).
            (OfferKind::Join {}, _) => Some(monster(AskOffer::Join)),
            (OfferKind::JoinForGold { price, asking }, _) => {
                // Its gold's (E24 M5 T8, F3, R3-8: no other resource summed as gold).
                let gold = price
                    .iter()
                    .filter(|p| i32::from(p.resource) == GOLD_HANDLE)
                    .fold(0_i32, |sum, p| sum.saturating_add(clamp(p.amount)));
                // Their exact number, which the box names (E24 L5, MCL-Q63 (a)): the offer's.
                let asked = monster(AskOffer::Gold(gold));
                Some(match (asked, asking) {
                    (
                        Ask::Monster {
                            stack,
                            offer,
                            room,
                            flees,
                        },
                        Some(asking),
                    ) => Ask::Monster {
                        stack: Stack {
                            count: clamp(asking.count),
                            ..stack
                        },
                        offer,
                        room,
                        flees,
                    },
                    (asked, _) => asked,
                })
            }
            (OfferKind::Pursue {}, _) => Some(monster(AskOffer::Flee)),
            // The guards' questions (E24 M5 T6e1, design §5.37).
            (OfferKind::Fight { .. }, MINE) => Some(Ask::Mine),
            (OfferKind::Fight { .. }, BANK) => Some(Ask::Bank {
                kind: subclass,
                looted: false,
            }),
            (OfferKind::Fight { .. }, UTOPIA) => Some(Ask::Utopia),
            // Since E24 M8 T3b (MCL-Q62 (a), MCL-Q84 (a)) the object's own text as the session
            // told it, else a guarded artifact's GENRLTXT 421 with its guards' first stack (the
            // offer's, numbered: `super::Creatures::decision`).
            (
                OfferKind::Fight {
                    text: Some(text), ..
                },
                _,
            ) => Some(Ask::Text(text.clone())),
            (
                OfferKind::Fight {
                    guards: Some(guards),
                    ..
                },
                ARTIFACT | RANDOM_ARTIFACT..=RANDOM_RELIC,
            ) => Some(Ask::Artifact(Stack {
                creature: guards.creature,
                count: i32::try_from(super::hover::first_count(guards.count_word))
                    .unwrap_or(i32::MAX),
            })),
            (OfferKind::Fight { .. }, _) => Some(Ask::Text(String::new())),
            (OfferKind::Search {}, DERELICT_SHIP | CRYPT | SHIPWRECK) => Some(Ask::Search(class)),
            (
                OfferKind::Guarded {
                    creature,
                    count_word,
                },
                _,
            ) => Some(Ask::Guarded {
                dwelling,
                guards: Stack {
                    creature: *creature,
                    count: i32::try_from(super::hover::first_count(*count_word))
                        .unwrap_or(i32::MAX),
                },
                several: class == DWELLINGS,
            }),
            _ => None,
        },
        _ => None,
    };
    // Any offer left: a visit's notice (E24 M5 T8, F3, R3-1); every choice is asked.
    let visit = matches!(decision, Decision::Offer { .. });
    asked
        .or_else(|| Notice::of(decision).map(Ask::Notice))
        .or_else(|| visit.then_some(Ask::Notice(Notice::Visit)))
}

/// `ask` as the view's object with the flag of `owner` asks it (E24 M5 T6e2, design §5.37,
/// *provisional*): a mine's guards another player's ADVEVENT 187 ([`Ask::MineOwned`]: the offer
/// names no owner, the view's flag does; the object's, `crate::hover::Hover::owner`, since E24 M5
/// T8, F3, R3-3), every other question as it is.
#[must_use]
pub fn owned(ask: Ask, owner: Option<u8>) -> Ask {
    match ask {
        Ask::Mine if owner.is_some() => Ask::MineOwned,
        ask => ask,
    }
}

/// What a live visit tells (E24 M5 T4b, design §5.27): the question of the decision the host held
/// open there ([`opened`], `class` its object's class and subclass and its word), unanswered
/// every answer the host's ([`Answered::Open`]); answered, the record's answer, the question's
/// facts brought up to what it told (Pandora's Box's rewards, the Tomb's artifact, a monster's
/// creatures joined). None where the decision asks no question here. A notice's every answer its
/// OK's (E24 M5 T4c: the host's closing answer).
#[must_use]
pub fn live(
    visit: &Visit,
    decision: &Decision,
    (class, word): ([u32; 2], Option<u32>),
    hero: &str,
) -> Option<Told> {
    let ask = opened(decision, class, word, hero)?;
    let flag = visit.flag;
    let Some((answer, after)) = visit.answers.first() else {
        return Some(Told::Ask {
            ask,
            answered: Answered::Open,
            flag,
        });
    };
    let answered = match *answer {
        _ if matches!(ask, Ask::Notice(_)) => Answered::Yes,
        Answer::Offer {
            consent: Consent::Accept,
        }
        | Answer::Chest {
            choice: ChestChoice::Gold,
        }
        | Answer::Arena {
            choice: ArenaChoice::Attack,
        }
        | Answer::School {
            choice: SchoolChoice::First,
        } => Answered::Yes,
        Answer::Chest {
            choice: ChestChoice::Experience,
        }
        | Answer::Arena {
            choice: ArenaChoice::Defense,
        }
        | Answer::School {
            choice: SchoolChoice::Second,
        } => Answered::Second,
        _ => Answered::No,
    };
    let ask = match ask {
        Ask::OpenBox { hero, text, .. } => Ask::OpenBox {
            rewards: rewards(visit),
            hero,
            text,
        },
        // The Tomb's artifact and its morale lost (`OnceMarkChanged`), the record's.
        Ask::Tomb { .. } => Ask::Tomb {
            artifact: after.iter().find_map(|e| match e {
                GameEvent::HeroChanged {
                    change: HeroChange::AddArtifact { artifact },
                    ..
                } => Some(artifact.artifact),
                _ => None,
            }),
            morale: gain(after).morale[0],
        },
        // A dwelling's creatures of level 1 (E24 M6 T8, R1-2): joined, none left or no room for
        // them, the box of each (GENRLTXT 424, 423, 426) as a record's; no such event where the
        // answer opened the hire dialog.
        Ask::Hire {
            dwelling,
            joins,
            flag,
            ..
        } => {
            let free = joining(after);
            let (joins, room) = free.unwrap_or((joins, true));
            Ask::Hire {
                dwelling,
                joins,
                free: free.is_some(),
                room,
                flag,
            }
        }
        // The boat the answer built (its `BoatBuilt`), the record's (E24 M6 T6a).
        Ask::Shipyard {
            visit: crate::shipyard::Visit::Dialog { .. },
            flag,
            hero,
            price,
        } => Ask::Shipyard {
            visit: crate::shipyard::Visit::Dialog {
                tile: after.iter().find_map(|e| match e {
                    GameEvent::Adventure {
                        event: AdventureEvent::BoatBuilt { tile: at, .. },
                    } => super::played::tile(at.x, at.y, at.level),
                    _ => None,
                }),
            },
            flag,
            hero,
            price,
        },
        // The tiles the answer revealed (its `GameReveal`), the record's.
        Ask::Maps { kind, price, .. } => Ask::Maps {
            kind,
            price,
            reveal: {
                let (tiles, sighted) = visit.revealed.first().cloned().unwrap_or_default();
                Reveal::Tiles(tiles, Box::new(sighted))
            },
        },
        Ask::Monster {
            stack, offer, room, ..
        } => {
            let joined = after.iter().find_map(|e| match e {
                GameEvent::Adventure {
                    event:
                        AdventureEvent::CreaturesJoined {
                            creature, count, ..
                        },
                } => Some(Stack {
                    creature: *creature,
                    count: i32::try_from(*count).unwrap_or(i32::MAX),
                }),
                _ => None,
            });
            Ask::Monster {
                stack: joined.unwrap_or(stack),
                offer,
                room: room && joined.is_some(),
                flees: false,
            }
        }
        // What the completion took and gave, the record's (E24 L9b).
        Ask::Quest(_) => quest(class[0], given(visit, after)),
        ask => ask,
    };
    Some(Told::Ask {
        ask,
        answered,
        flag,
    })
}

/// A quest's completion's question at an object of `class` whose answer gives `gain` (E24 L9b).
fn quest(class: u32, gain: Gain) -> Ask {
    Ask::Quest(Box::new(QuestAsk {
        told: Said {
            text: String::new(),
            pictures: Vec::new(),
        },
        gain,
        guard: class == QUEST_GUARD,
    }))
}

/// What the answers of a record's visit give, by what the panels show (E24 M5 T4b: a live
/// answer's reply the client does not build, the Tree of Knowledge's experience and price).
#[must_use]
pub fn answered_gain(visit: &Visit) -> Gain {
    let after: Vec<GameEvent> = visit
        .answers
        .iter()
        .flat_map(|(_, events)| events.iter().cloned())
        .collect();
    gain(&after)
}

/// Whether `events` take an object off the map (`ObjectRemoved`; since E24 M5 T4b a live answer's
/// object taken, `h3-map-client`'s).
#[must_use]
pub fn removes(events: &[GameEvent]) -> bool {
    removed(events).is_some()
}

/// The anchor of the first object `events` take off the map (`ObjectRemoved`; E24 M5 T4c, design
/// §5.29: a live answer's object taken, the record's), none without one or off the map's tiles.
#[must_use]
pub fn removed(events: &[GameEvent]) -> Option<Pos> {
    events.iter().find_map(|e| match e {
        GameEvent::Adventure {
            event: AdventureEvent::ObjectRemoved { anchor, .. },
        } => Some(Pos {
            x: u8::try_from(anchor.x).ok()?,
            y: u8::try_from(anchor.y).ok()?,
            z: anchor.level,
        }),
        _ => None,
    })
}

/// The slots of `visit`'s hero's army its `events` change by slot (E24 M5 T9c3, design §5.45):
/// each one the Sirens took from (`SirensLoss`: its count less the loss) or the Stables upgraded
/// (`CreaturesUpgraded`: the new creature, its count kept), as it is after, against the army the
/// hero held as its walk began ([`Held::army`]); none for every other.
fn slots_after(visit: &Visit, events: &[GameEvent]) -> [Option<Stack>; 7] {
    let mut after = [None; 7];
    for event in events {
        let (slot, change) = match event {
            GameEvent::Adventure {
                event:
                    AdventureEvent::SirensLoss {
                        slot,
                        creature,
                        count,
                        ..
                    },
            } => (
                *slot,
                (Some(*creature), i32::try_from(*count).unwrap_or(i32::MAX)),
            ),
            GameEvent::Adventure {
                event: AdventureEvent::CreaturesUpgraded { slot, to, .. },
            } => (*slot, (Some(*to), 0)),
            _ => continue,
        };
        let slot = usize::from(slot);
        let held = after
            .get(slot)
            .copied()
            .flatten()
            .or_else(|| visit.held.army.get(slot).copied().flatten());
        if let (Some(now), Some(held), (Some(creature), lost)) = (after.get_mut(slot), held, change)
        {
            *now = Some(Stack {
                creature,
                count: held.count.saturating_sub(lost),
            });
        }
    }
    after
}

/// What [`told`] builds of `visit` beyond its flag alone.
fn shown(visit: &Visit, [class, subclass]: [u32; 2], hero: &str) -> Option<Told> {
    let events = &visit.events;
    // Whether a battle's end took the hero off the map (`HeroRemoved`).
    let removed = |ended: &[GameEvent]| {
        ended.iter().any(|e| {
            matches!(
                e,
                GameEvent::Adventure {
                    event: AdventureEvent::HeroRemoved { .. },
                }
            )
        })
    };
    // A wandering monster's battle begun by the step (E24 M4 T5b2), once it ended; since E24 M5
    // T6c another player's hero's or town's; since E24 M5 T6e3 an event's guards' (design §5.37).
    // Since E24 L4 every battle no question began: a guarded pile's, a garrison's.
    if (matches!(class, MONSTER | HERO | TOWN | EVENT) || !answered(visit))
        && let Some(battle) = &visit.battle
        && let Some(GameEvent::BattleEnded { .. }) = battle.ended.first()
    {
        return Some(fight_of(battle, visit.hero, subclass));
    }
    // A neutral mine's guards fought after their question (E24 M4 T5b2), once it ended.
    if class == MINE
        && let Some(battle) = &visit.battle
        && let Some(GameEvent::BattleEnded { result, .. }) = battle.ended.first()
        && let Some((
            Answer::Offer {
                consent: Consent::Accept,
            },
            _,
        )) = visit.answers.first()
    {
        return Some(Told::Guarded {
            battle: battle.started,
            winner: winner(result),
            lost: removed(&battle.ended),
            flag: visit.flag,
            resource: mined(&battle.ended, subclass),
            experience: gain(&battle.ended).experience,
            army: battle.army,
            hidden: battle.hidden,
        });
    }
    // An event fired without guards (E24 M8 T9): its text and what it gave.
    if class == EVENT {
        let (_, text) = fired(events)?;
        let rewards = rewards(visit);
        let tells = text.is_some_and(|t| !t.is_empty()) || rewards != Rewards::default();
        return tells.then(|| Told::Event {
            text: text.unwrap_or_default().into(),
            rewards,
            hero: String::from(hero),
        });
    }
    let flag = visit.flag;
    let gained = given(visit, events);
    let taken = removes(events);
    let visited = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure {
                event: AdventureEvent::NothingGained {
                    why: NothingWhy::Visited,
                    ..
                }
            }
        )
    });
    let emptied = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure {
                event: AdventureEvent::ObjectEmpty { .. }
            }
        )
    });
    // An observatory's reveal told (E24 M5 T4c: `TilesRevealed`, at every visit).
    let revealed = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure {
                event: AdventureEvent::TilesRevealed { .. }
            }
        )
    });
    let find = |find: Find| {
        Some(Told::Find {
            find,
            gain: gained,
            taken,
            flag: None,
        })
    };
    // A primary-skill object (E24 M5 T9c1: the Mercenary Camp, the Marletto Tower, the Star Axis,
    // the Garden of Revelation): its skill gained, or visited (`NothingGained`, since E24 L5).
    if let Some(skill) = Find::primary(class) {
        return (visited || gained.skills != [0; 4]).then_some(Told::Find {
            find: Find::Primary {
                skill,
                visited: !gained.skills.iter().any(|&s| s > 0),
            },
            gain: gained,
            taken,
            flag: None,
        });
    }
    // The Arena, a School or the Tree of Knowledge the hero visited already (E24 L5, MCL-Q42 (a)),
    // a Cartographer whose kind the player bought (E24 L5b): its box alone, no question.
    if visited && let Some(asked) = Find::asked(class) {
        return find(asked);
    }
    // A price the treasury does not hold (E24 L5b, design-last §9.116: `OfferRefused` in the walk's
    // own events, no question opened): its box alone.
    let refused = (events.iter()).any(|e| matches!(e, GameEvent::OfferRefused { .. }));
    if refused && let Some(ask) = dear(class, visit.held.taught) {
        return Some(Told::Ask {
            ask,
            answered: Answered::Yes,
            flag: None,
        });
    }
    // Why a visit gave nothing (E24 M5 T9c3: a Magic Spring's emptied or full; E24 L5: the
    // Library's refusal).
    let nothing = |why: NothingWhy| {
        events.iter().any(|e| {
            matches!(
                e,
                GameEvent::Adventure {
                    event: AdventureEvent::NothingGained { why: w, .. }
                } if *w == why
            )
        })
    };
    // A luck, morale or movement object (E24 M5 T9c2): its once-mark's morale or luck gained,
    // or visited (`NothingGained`); its points the record's `MovementChanged`, not a box's.
    if Find::bonus(class).is_some() {
        let given = gained.morale != [0; 2] || gained.luck != 0;
        return (visited || given).then_some(Told::Find {
            find: Find::Bonus {
                class,
                visited: !given,
            },
            gain: gained,
            taken,
            flag: None,
        });
    }
    match class {
        TEMPLE if visited => find(Find::Temple {
            visited: true,
            seventh: false,
        }),
        // Its morale +2 on the week's seventh day (E24 M5 T9c2): two pictures.
        TEMPLE if gained.morale != [0; 2] => find(Find::Temple {
            visited: false,
            seventh: gained.morale[0] > 1,
        }),
        // A Fountain of Fortune (E24 M5 T9c2): its once-mark's luck gained (its value, never 0:
        // the engine's ADV-BON-003), its picture by the sign; else visited.
        FORTUNE if gained.luck != 0 => find(Find::Fortune {
            visited: false,
            luck: gained.luck,
        }),
        FORTUNE if visited => find(Find::Fortune {
            visited: true,
            luck: 0,
        }),
        // The Library of Enlightenment (E24 M5 T9c1): its four skills gained, or visited; its
        // refusal by the level (E24 L5, MCL-Q42 (a)).
        LIBRARY if nothing(NothingWhy::Refused) => find(Find::Library {
            visited: false,
            refused: true,
        }),
        LIBRARY if gained.skills != [0; 4] => find(Find::Library {
            visited: false,
            refused: false,
        }),
        LIBRARY if visited => find(Find::Library {
            visited: true,
            refused: false,
        }),
        // An Idol of Fortune (E24 M5 T9c1): its once-mark's luck or morale gained, its pictures
        // by what it gave; else visited.
        IDOL if gained.luck != 0 || gained.morale != [0; 2] => find(Find::Idol {
            visited: false,
            luck: gained.luck > 0,
            morale: gained.morale[0] > 0,
        }),
        IDOL if visited => find(Find::Idol {
            visited: true,
            luck: false,
            morale: false,
        }),
        // A Magic Spring (E24 M5 T9c3): emptied or full as the engine tells it, else its spell
        // points set (`SetSpellPoints`), the gain against what the hero held.
        SPRING if nothing(NothingWhy::Emptied) || nothing(NothingWhy::Full) => find(Find::Spring {
            emptied: nothing(NothingWhy::Emptied),
            full: !nothing(NothingWhy::Emptied),
            mana: 0,
        }),
        SPRING if gained.mana != 0 => find(Find::Spring {
            emptied: false,
            full: false,
            mana: gained.mana,
        }),
        // The Sirens (E24 M5 T9c3): visited, else its once-mark (no morale, no luck) with the
        // experience the losses gave (`SirensLoss`, its hero's slots after them).
        SIRENS if visited => find(Find::Sirens {
            visited: true,
            experience: 0,
            army: [None; 7],
        }),
        SIRENS => {
            let marked = events.iter().any(|e| {
                matches!(
                    e,
                    GameEvent::Adventure {
                        event: AdventureEvent::OnceMarkChanged { held: true, .. }
                    }
                )
            });
            let army = slots_after(visit, events);
            (marked || army.iter().any(Option::is_some)).then_some(Told::Find {
                find: Find::Sirens {
                    visited: false,
                    experience: gained.experience,
                    army,
                },
                gain: Gain {
                    army,
                    slotted: true,
                    ..gained
                },
                taken,
                flag: None,
            })
        }
        // The Stables (E24 M5 T9c3): its week mark gained (the movement), its Cavaliers
        // upgraded (`CreaturesUpgraded`), or neither (`NothingGained`, visited).
        STABLES => {
            let moves = events.iter().any(|e| {
                matches!(
                    e,
                    GameEvent::Adventure {
                        event: AdventureEvent::TimedMarkChanged { held: true, .. }
                    }
                )
            });
            let army = slots_after(visit, events);
            let upgrades = events.iter().any(|e| {
                matches!(
                    e,
                    GameEvent::Adventure {
                        event: AdventureEvent::CreaturesUpgraded { .. }
                    }
                )
            });
            (moves || upgrades || visited).then_some(Told::Find {
                find: Find::Stables {
                    moves,
                    upgrades,
                    army,
                },
                gain: Gain {
                    army,
                    slotted: true,
                    ..gained
                },
                taken,
                flag: None,
            })
        }
        // A Refugee Camp with no creature left (E24 M6 T8, R1-4): deserted, no question.
        CAMP if emptied => find(Find::Deserted),
        OBSERVATORY | PILLAR if revealed => find(Find::Observatory {
            fire: class == PILLAR,
        }),
        STONE if visited => find(Find::Stone { visited: true }),
        // A Sign's or an Ocean Bottle's message as the record told it (E24 M8 T9: the map's, none
        // for the default by the object's column, 0x4AA056), the bottle then taken as a pickup is
        // (0x4A9B79).
        SIGN | BOTTLE => events.iter().find_map(|e| match e {
            GameEvent::Adventure {
                event: AdventureEvent::MessageRead { anchor, text, .. },
            } => find(Find::Sign {
                text: text.clone().filter(|t| !t.is_empty()),
                column: i32::from(anchor.x),
            }),
            _ => None,
        }),
        STONE if gained.experience > 0 => find(Find::Stone { visited: false }),
        // A Shipyard that builds no boat (E24 M6 T6a, design-m6 §6.31): no boat tile, the tile
        // taken (`ShipyardBlocked`) or the treasury short of the offer's price (`OfferRefused`),
        // each its box (GENRLTXT 135 with the hero's name, 52, 330), its OK the visit's end.
        SHIPYARD => boat_offered(visit, hero, flag).or_else(|| {
            let visit = events.iter().find_map(|e| match e {
                GameEvent::Adventure {
                    event: AdventureEvent::ShipyardBlocked { reason, .. },
                } => Some(match reason {
                    ShipyardBlock::NoTile => crate::shipyard::Visit::Blocked,
                    ShipyardBlock::Taken => crate::shipyard::Visit::Taken,
                }),
                GameEvent::OfferRefused { .. } => Some(crate::shipyard::Visit::Poor),
                _ => None,
            })?;
            Some(Told::Ask {
                ask: Ask::Shipyard {
                    visit,
                    flag: false,
                    hero: String::from(hero),
                    price: crate::shipyard::PRICE,
                },
                answered: Answered::Yes,
                flag,
            })
        }),
        PILE | WINDMILL => {
            let Some((resource, amount)) = resource(&gained) else {
                return (class == WINDMILL && emptied).then_some(Told::Find {
                    find: Find::Windmill {
                        resource: 0,
                        amount: 0,
                    },
                    gain: gained,
                    taken,
                    flag: None,
                });
            };
            find(if class == PILE {
                Find::Pile { resource, amount }
            } else {
                Find::Windmill { resource, amount }
            })
        }
        ARTIFACT | RANDOM_ARTIFACT..=RANDOM_RELIC => {
            let artifact = item(events)?.0;
            find(Find::Artifact { artifact })
        }
        // E24 L1 (design §9.11, §9.12): what the finds that tell nothing before gave, or their
        // empty boxes.
        CHEST if item(events).is_some() => gift(visit, class, gained, taken).and_then(find),
        gifts::SCHOLAR => lesson(events).map(Find::Lesson).and_then(find),
        WELL => {
            let full = nothing(NothingWhy::Full);
            (visited || full || gained.mana != 0)
                .then_some(Find::Well {
                    visited,
                    full,
                    mana: gained.mana,
                })
                .and_then(find)
        }
        SHRINE..=SHRINE_THIRD => shrine(visit, class).and_then(find),
        HUT => hut(visit).and_then(find),
        // Those whose box is its text alone (E24 L1, design §9.16).
        plain::PRISON => prison(events).map(Find::Plain).and_then(find),
        plain::EXIT | plain::GATE => {
            let nowhere = (events.iter()).any(|e| {
                matches!(
                    e,
                    GameEvent::Adventure {
                        event: AdventureEvent::LeadsNowhere { .. }
                    }
                )
            });
            let plain = if class == plain::EXIT {
                Plain::Exit
            } else {
                Plain::Gate
            };
            nowhere.then_some(Find::Plain(plain)).and_then(find)
        }
        plain::WHIRLPOOL => whirlpool(visit).map(|gain| Told::Find {
            find: Find::Plain(Plain::Whirlpool),
            gain,
            taken,
            flag: None,
        }),
        _ if class != CHEST && gifts::CLASSES.contains(&class) => {
            gift(visit, class, gained, taken).and_then(find)
        }
        ARENA | PANDORA | CHEST | SCHOOL | SCHOOL_OF_WAR => asked(visit, class, hero),
        // A quest object's answered question, else the boxes it told (E24 L9b).
        SEER | QUEST_GUARD => asked(visit, class, hero).or_else(|| {
            let tells = |e: &GameEvent| {
                matches!(
                    e,
                    GameEvent::Adventure {
                        event: AdventureEvent::QuestShown { .. }
                    }
                )
            };
            events.iter().any(tells).then_some(Told::Errand)
        }),
        MINE | LIGHTHOUSE => {
            let find = match class {
                // stub: MCL-Q55 (a record's mine's income: the tables')
                MINE => Find::Mine {
                    resource: Some(mined(events, subclass)).filter(|r| *r <= 6)?,
                },
                _ => Find::Lighthouse,
            };
            flag.map(|_| Told::Find {
                find,
                gain: gained,
                taken,
                flag,
            })
        }
        DWELLING => hired(visit, subclass, flag),
        // A record's class-20 dwelling's hire (E24 M4 T6, R2-5): told as nothing (play asks its
        // question, ADVEVENT 36, since E24 M6 T2b: `opened`).
        DWELLINGS => None,
        _ => None,
    }
}

/// The first artifact `events` give the hero (`AddArtifact`), with a scroll's spell.
fn item(events: &[GameEvent]) -> Option<(u16, Option<u16>)> {
    events.iter().find_map(|e| match e {
        GameEvent::HeroChanged {
            change: HeroChange::AddArtifact { artifact },
            ..
        } => Some((artifact.artifact, artifact.spell)),
        _ => None,
    })
}

/// What a visit of an object of one of [`gifts::CLASSES`] gave (E24 L1, design §9.11), the panels'
/// `gained`: the artifact added (a scroll's its spell) and the resources; nothing given, its empty
/// box where the engine tells the visit: the object `taken`, a weekly one empty (`ObjectEmpty`), a
/// find known emptied after it ([`Taught`]). None for one that told none of these (a guarded
/// scroll's question).
fn gift(visit: &Visit, class: u32, gained: Gain, taken: bool) -> Option<Find> {
    let item = item(&visit.events).map(|(artifact, spell)| spell.unwrap_or(artifact));
    let gift = Gift {
        class,
        item,
        resources: gained.resources,
    };
    let empty = visit.events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure {
                event: AdventureEvent::ObjectEmpty { .. }
            }
        )
    });
    let emptied = visit.held.taught == Some(Taught::Emptied);
    // A find at sea holds nothing by its draw; a scroll or a chest taken gave what it is (a battle's
    // rest tells it apart).
    let none = taken && matches!(class, gifts::FLOTSAM | gifts::SEA_CHEST | gifts::SURVIVOR);
    (!gift.nothing() || none || empty || emptied).then_some(Find::Gift(gift))
}

/// What a Scholar's visit taught (E24 L1, design §9.11): the first change of the hero's that is a
/// lesson, the engine's word (its fallback a primary skill).
fn lesson(events: &[GameEvent]) -> Option<Lesson> {
    events.iter().find_map(|e| match e {
        GameEvent::HeroChanged { change, .. } => match *change {
            HeroChange::GainPrimary { primary } => {
                let mut raised = (0_u8..).zip(primary);
                let raised = raised.find(|&(_, more)| more > 0);
                raised.map(|(skill, _)| Lesson::Primary { skill })
            }
            HeroChange::RaiseSkill { skill, level } => Some(Lesson::Secondary { skill, level }),
            HeroChange::LearnSpell { spell } => Some(Lesson::Spell { spell }),
            _ => None,
        },
        _ => None,
    })
}

/// A Shrine's visit (E24 L1, design §9.12; `visit_shrine` 0x4A5610): the spell learned, or the one
/// the viewer knows after it ([`Taught`]) with the hero's refusal, in the original's order: known, no Spell Book worn, else
/// above its Wisdom. None for a Shrine without a spell.
fn shrine(visit: &Visit, class: u32) -> Option<Find> {
    let level = u8::try_from(class + 1 - SHRINE).unwrap_or(1);
    let learned = visit.events.iter().find_map(|e| match e {
        GameEvent::HeroChanged {
            change: HeroChange::LearnSpell { spell },
            ..
        } => Some(*spell),
        _ => None,
    });
    let (spell, refusal) = match (learned, visit.held.taught) {
        (Some(spell), _) => (spell, None),
        (None, Some(Taught::Spell(Some(spell)))) => {
            let refusal = if visit.held.knows_spell(spell) {
                Refusal::Known
            } else if visit.held.book {
                Refusal::Wisdom
            } else {
                Refusal::NoBook
            };
            (spell, Some(refusal))
        }
        _ => return None,
    };
    Some(Find::Shrine {
        level,
        spell,
        refusal,
    })
}

/// A Witch Hut's visit (E24 L1, design §9.12; `visit_witch_hut` 0x4A8080): the skill learned, or the
/// one the viewer knows after it refused, known (tested first) or the hero with its most skills; none to
/// teach, deserted.
fn hut(visit: &Visit) -> Option<Find> {
    let learned = visit.events.iter().find_map(|e| match e {
        GameEvent::HeroChanged {
            change: HeroChange::RaiseSkill { skill, .. },
            ..
        } => Some(*skill),
        _ => None,
    });
    let (skill, refused) = match (learned, visit.held.taught) {
        (Some(skill), _) => (Some(skill), false),
        (None, Some(Taught::Skill(skill))) => (skill, skill.is_some()),
        _ => return None,
    };
    let known = refused && skill.is_some_and(|skill| visit.held.knows_skill(skill));
    Some(Find::WitchHut {
        skill: skill.and_then(|skill| u8::try_from(skill).ok()),
        known,
        full: refused && !known,
    })
}

/// What a Prison's visit's `events` tell (E24 L1, design §9.16; ADV-PRI-002).
fn prison(events: &[GameEvent]) -> Option<Plain> {
    events.iter().find_map(|e| match e {
        GameEvent::PrisonerFreed { .. } => Some(Plain::Freed),
        GameEvent::PrisonFull { .. } => Some(Plain::Crowded),
        GameEvent::PrisonEmptied { .. } => Some(Plain::Deserted),
        _ => None,
    })
}

/// What a Whirlpool's visit took (E24 L1, design §9.16; `whirlpool_losses` 0x4ACAA0, ADV-TEL-006): the
/// slot it told (`WhirlpoolLoss`, with nothing lost too: a lone creature) as it is after, against
/// the army the hero held; none told, the hero spared. Since E24 L4 told before a battle on its
/// exit too.
#[must_use]
pub fn whirlpool(visit: &Visit) -> Option<Gain> {
    let (slot, lost) = visit.events.iter().find_map(|e| match e {
        GameEvent::Adventure {
            event: AdventureEvent::WhirlpoolLoss { slot, count, .. },
        } => Some((
            usize::from(*slot),
            i32::try_from(*count).unwrap_or(i32::MAX),
        )),
        _ => None,
    })?;
    let mut gain = Gain {
        slotted: true,
        ..Gain::default()
    };
    let held = visit.held.army.get(slot).copied().flatten();
    let left = held.map(|stack| Stack {
        count: stack.count.saturating_sub(lost),
        ..stack
    });
    match (
        left.filter(|stack| stack.count > 0),
        gain.army.get_mut(slot),
    ) {
        (None, Some(_)) => gain.emptied = 1 << slot,
        (stack, Some(now)) => *now = stack,
        (_, None) => {}
    }
    Some(gain)
}

/// An artifact's or a Spell Scroll's visit that took nothing and asked nothing (E24 L1, design
/// §9.11): the hero's backpack is full (ADV-PIK-006, ADV-PIK-008: the engine's one reason to leave
/// it with no guards' question or battle), the visit from `beside` it the engine's walk's.
fn backpack(visit: &Visit, class: u32, beside: bool) -> Option<Told> {
    let item = matches!(
        class,
        ARTIFACT | RANDOM_ARTIFACT..=RANDOM_RELIC | gifts::SCROLL
    );
    let asked = !visit.answers.is_empty()
        || visit.battle.is_some()
        || visit.events.iter().any(|e| {
            matches!(
                e,
                GameEvent::OfferOpened { .. }
                    | GameEvent::OfferRefused { .. }
                    | GameEvent::ChoiceOpened { .. }
            )
        });
    (item && beside && !asked).then_some(Told::Find {
        find: Find::Backpack,
        gain: Gain::default(),
        taken: false,
        flag: None,
    })
}

/// A border's object's visit told by its text alone (E24 L9b, `visit_object` 0x4A84F0's cases): a
/// Keymaster's Tent's key given (`KeyGained`) or held already, a Border Guard or a Border Gate visited
/// from `beside` it with nothing asked: its key not held. No event of the engine's says so, so it
/// rests on the visit having taken place: a streamed walk (play's and its records', E24 L7) has none
/// for a last step the points left do not pay; an older record's walk straight at a border may be
/// either (`super::played`'s `halted`, *provisional*), and tells the box.
fn border(visit: &Visit, class: u32, beside: bool) -> Option<Told> {
    let gained = visit.events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure {
                event: AdventureEvent::KeyGained { .. }
            }
        )
    });
    let asked = !visit.answers.is_empty() || visit.battle.is_some();
    let plain = match class {
        TENT if gained => Plain::Key,
        TENT if !asked => Plain::KeyHeld,
        BORDER_GUARD | BORDER_GATE if beside && !asked => Plain::Locked,
        _ => return None,
    };
    Some(Told::Find {
        find: Find::Plain(plain),
        gain: Gain::default(),
        taken: false,
        flag: None,
    })
}

/// A dwelling's hire with the record's answer (E24 M4 T4b2, design §5.15), its flag raised first
/// in `flag`'s colour where the record says so: accepted, its free creatures as the record tells
/// them (`CreaturesJoined`, `JoinRefused` for want of room, `NoneToRecruit`); none for another
/// answer or none told (the hire dialog, M5's).
fn hired(visit: &Visit, subclass: u32, flag: Option<u8>) -> Option<Told> {
    let (
        Answer::Offer {
            consent: Consent::Accept,
        },
        after,
    ) = visit.answers.first()?
    else {
        return None;
    };
    let (joins, room) = joining(after)?;
    Some(Told::Ask {
        ask: Ask::Hire {
            dwelling: subclass,
            joins,
            free: true,
            room,
            flag: flag.is_some(),
        },
        answered: Answered::Yes,
        flag,
    })
}

/// A Shipyard's boat dialog with the record's answer (E24 M6 T9, design-m6 §6.59): Build the boat
/// the answer built (`BoatBuilt`) at what it paid, Cancel neither (its price the original's: a
/// record names an offer's price by what was paid alone); none for a visit without an answer or
/// whose accepted offer told no boat.
fn boat_offered(visit: &Visit, hero: &str, flag: Option<u8>) -> Option<Told> {
    let (answer, after) = visit.answers.first()?;
    let built = after.iter().find_map(|e| match e {
        GameEvent::Adventure {
            event: AdventureEvent::BoatBuilt { tile: at, .. },
        } => super::played::tile(at.x, at.y, at.level),
        _ => None,
    });
    let build = matches!(
        answer,
        Answer::Offer {
            consent: Consent::Accept,
        }
    );
    if build && built.is_none() {
        return None;
    }
    let paid = |handle: i32| {
        after.iter().fold(0_u32, |sum, e| match *e {
            GameEvent::ResourcePaid {
                resource, amount, ..
            } if i32::from(resource) == handle => sum.saturating_add(amount),
            _ => sum,
        })
    };
    Some(Told::Ask {
        ask: Ask::Shipyard {
            visit: crate::shipyard::Visit::Dialog { tile: built },
            flag: flag.is_some(),
            hero: String::from(hero),
            price: if build {
                [paid(GOLD_HANDLE), paid(WOOD_HANDLE)]
            } else {
                crate::shipyard::PRICE
            },
        },
        answered: if build { Answered::Yes } else { Answered::No },
        flag,
    })
}

/// What an accepted hire's events tell of a dwelling's free creatures: their stack (none left: a
/// count of 0) and whether the army had room for them; none where they tell nothing of them (the
/// hire dialog's).
fn joining(after: &[GameEvent]) -> Option<(Stack, bool)> {
    let stack = |creature: u16, count: u32| Stack {
        creature,
        count: i32::try_from(count).unwrap_or(i32::MAX),
    };
    after.iter().find_map(|e| match e {
        GameEvent::Adventure { event } => match *event {
            AdventureEvent::CreaturesJoined {
                creature, count, ..
            } => Some((stack(creature, count), true)),
            AdventureEvent::JoinRefused {
                creature, count, ..
            } => Some((stack(creature, count), false)),
            AdventureEvent::NoneToRecruit { creature, .. } => Some((stack(creature, 0), true)),
            _ => None,
        },
        _ => None,
    })
}

/// The box of an object of `class` whose price the visitor's treasury does not hold (E24 L5b): the
/// Tree of Knowledge's by the price the visit taught (`taught`; ADVEVENT 150 in gold, 152 in
/// gems), a Cartographer's or a School's ([`Ask::dear`]); none for another class.
const fn dear(class: u32, taught: Option<Taught>) -> Option<Ask> {
    if class == TREE {
        return Some(Ask::Tree {
            gems: matches!(taught, Some(Taught::Price { gems: true })),
            visited: false,
            poor: true,
        });
    }
    Ask::dear(class)
}

/// The question of `visit` (Pandora's Box, the Arena, a treasure chest, a School of Magic or since
/// E24 M5 T8 of War) with its first answer (none without one).
fn asked(visit: &Visit, class: u32, hero: &str) -> Option<Told> {
    let (answer, after) = visit.answers.first()?;
    // A choice's parts whole, the one not taken too, as the session told them (E24 L12, MCL-Q41 (a)).
    if let Some(decision @ Decision::Choice { .. }) = &visit.decision {
        return live(visit, decision, ([class, 0], None), hero);
    }
    let gained = gain(after);
    let (ask, answered) = match (class, *answer) {
        (ARENA, Answer::Arena { choice }) => {
            let raised = gained.skills.iter().copied().max().unwrap_or(0);
            let answered = match choice {
                ArenaChoice::Attack => Answered::Yes,
                ArenaChoice::Defense => Answered::Second,
            };
            (Ask::Arena(raised), answered)
        }
        (PANDORA, Answer::Offer { consent }) => {
            // Its guards fought (E24 M5 T6e3, design §5.37): its OK the battle (the client's),
            // its rewards the battle's rest's.
            let rewards = rewards(visit);
            let answered = match consent {
                Consent::Accept => Answered::Yes,
                Consent::Decline => Answered::No,
            };
            let hero = String::from(hero);
            (
                Ask::OpenBox {
                    rewards,
                    hero,
                    text: None,
                },
                answered,
            )
        }
        // The School of War's the same (E24 M5 T8, F3, R3-1).
        (SCHOOL | SCHOOL_OF_WAR, Answer::School { choice }) => {
            // A skill bought (E24 M4 T6, R2-2): its gain and price the record's; left, neither
            // is told in a record without the decision (before protocol v123).
            let answered = match choice {
                SchoolChoice::First => Answered::Yes,
                SchoolChoice::Second => Answered::Second,
                SchoolChoice::Leave => return None,
            };
            let price = after.iter().find_map(|e| match *e {
                GameEvent::ResourcePaid {
                    resource, amount, ..
                } => Some([
                    i32::from(resource),
                    i32::try_from(amount).unwrap_or(i32::MAX),
                ]),
                _ => None,
            })?;
            let gain = gained.skills.iter().copied().max().unwrap_or(0);
            let war = class == SCHOOL_OF_WAR;
            (Ask::School { gain, price, war }, answered)
        }
        // A quest's completion (E24 L9b), taken or not.
        (SEER | QUEST_GUARD, Answer::Offer { consent }) => {
            let answered = match consent {
                Consent::Accept => Answered::Yes,
                Consent::Decline => Answered::No,
            };
            (quest(class, given(visit, after)), answered)
        }
        (CHEST, Answer::Chest { choice }) => {
            // A record without the decision (before protocol v123): the part not taken none.
            let (answered, gold, experience) = match choice {
                ChestChoice::Gold => (Answered::Yes, gained.resources[GOLD], 0),
                ChestChoice::Experience => (Answered::Second, 0, gained.experience),
            };
            (Ask::Chest { gold, experience }, answered)
        }
        _ => return None,
    };
    Some(Told::Ask {
        ask,
        answered,
        flag: None,
    })
}

/// Pandora's Box's rewards as the record tells them from its answers' events (E24 M4 T6, the
/// reviewer's R2-4; `grant_rewards` 0x49FA90's parts, Part A's [`crate::finds::rewards`] draws
/// them): the experience (given after the army dialog of the creatures with no room, when there
/// is one), the primary skills, each secondary skill at the level it reaches (`RaiseSkill`), the
/// spell points and the morale and luck no once-mark names changed (a record tells them as they
/// are after: against what the hero held as its walk began, brought on by the command's events,
/// [`Held`]), the resources gained and lost, the artifacts added, the spells learned and the
/// creatures joined, then those with no room (the army dialog's group, `ArmyDialogOpened`).
/// An event's (E24 M8 T9) come with its firing, in the walk's own events.
// stub: MCL-Q54 (what the record does not tell: the parts the hero does not get)
fn rewards(visit: &Visit) -> Rewards {
    let answered = visit.answers.iter().flat_map(|(_, events)| events.iter());
    let mut events = visit.events.iter();
    let fires = events.position(|e| fired(core::slice::from_ref(e)).is_some());
    let (walked, given) = visit.events.split_at(fires.unwrap_or(visit.events.len()));
    let mut after: Vec<GameEvent> = given.iter().chain(answered).cloned().collect();
    let mut before = held(visit.held, walked);
    // Its guards beaten (E24 M5 T6e2, design §5.37): the rewards the battle's rest's, what the
    // battle itself changed (its experience, the spell points left) before them.
    if let Some(battle) = &visit.battle {
        let (fought, rest) = battle.ended.split_at(rest_at(&battle.ended));
        before = held(held(before, &after), fought);
        after = rest.to_vec();
    }
    let gained = gain(&after);
    let now = held(before, &after);
    let mut rewards = Rewards {
        experience: u32::try_from(gained.experience).unwrap_or(0),
        mana: i32::from(now.mana) - i32::from(before.mana),
        morale: now.morale.saturating_sub(before.morale),
        luck: now.luck.saturating_sub(before.luck),
        resources: gained.resources,
        primary: gained.skills.map(|s| u8::try_from(s).unwrap_or(0)),
        ..Rewards::default()
    };
    let mut group = Vec::new();
    for event in &after {
        match event {
            GameEvent::ArmyDialogOpened { stack, .. } => group.push(h3_map::model::Stack {
                creature: stack.creature,
                count: u16::try_from(stack.count).unwrap_or(u16::MAX),
            }),
            GameEvent::HeroChanged { change, .. } => match *change {
                HeroChange::RaiseSkill { skill, level } => {
                    if let Ok(skill) = u8::try_from(skill) {
                        rewards.skills.push((skill, level));
                    }
                }
                HeroChange::AddArtifact { artifact } => rewards.artifacts.push(artifact.artifact),
                HeroChange::LearnSpell { spell } => {
                    if let Ok(spell) = u8::try_from(spell) {
                        rewards.spells.push(spell);
                    }
                }
                _ => {}
            },
            GameEvent::Adventure {
                event:
                    AdventureEvent::CreaturesJoined {
                        creature, count, ..
                    },
            } => rewards.creatures.push(h3_map::model::Stack {
                creature: *creature,
                count: u16::try_from(*count).unwrap_or(u16::MAX),
            }),
            _ => {}
        }
    }
    rewards.creatures.extend(group);
    rewards
}

/// The event `events` tell firing (E24 M8 T9: `EventFired`): its tile and the map's text; none
/// without one.
#[must_use]
pub fn fired(events: &[GameEvent]) -> Option<(Pos, Option<&str>)> {
    events.iter().find_map(|e| match e {
        GameEvent::Adventure {
            event: AdventureEvent::EventFired { tile: at, text, .. },
        } => super::played::tile(at.x, at.y, at.level).map(|at| (at, text.as_deref())),
        _ => None,
    })
}

/// Where the rest of a won battle's visit begins among the events from its end on, `ended` (E24 M5
/// T6e2, design §5.37, *provisional*): the engine tells the battle's end (`BattleEnded`, the
/// adventure's part), then the winner's (its hero's changes, the creatures raised, its levels),
/// then the visit's rest once the levels are answered (GAM-DEC-007: a reward's creatures and the
/// object's removal first, the adventure's events, then the hero's gains), so the rest begins at
/// the first event after the winner's part that is none of it; with no part of the winner's, after
/// the end.
/// Since E24 L4 (protocol v172) the engine tells it (`VisitResumed`); the above a record's of before.
fn rest_at(ended: &[GameEvent]) -> usize {
    if let Some(at) = won_at(ended) {
        return at;
    }
    let winner = |e: &GameEvent| {
        matches!(
            e,
            GameEvent::HeroChanged { .. }
                | GameEvent::CreaturesRaised { .. }
                | GameEvent::LevelGained { .. }
                | GameEvent::LevelUpOpened { .. }
        )
    };
    match ended.iter().position(winner) {
        Some(first) => ended[first..]
            .iter()
            .position(|e| !winner(e))
            .map_or(ended.len(), |k| first + k),
        None => ended.len().min(1),
    }
}

/// Where the engine tells, among the events from a battle's end on, that its visit goes on with what
/// the won battle leaves (`VisitResumed`, protocol v172): the place after it.
fn won_at(ended: &[GameEvent]) -> Option<usize> {
    let told = |e: &GameEvent| {
        matches!(
            e,
            GameEvent::VisitResumed {
                rest: VisitRest::Won,
                ..
            }
        )
    };
    ended.iter().position(told).map(|at| at + 1)
}

/// How many of `visit`'s level-ups its battle's winner gained (E24 L4): those told before what the won
/// battle leaves ([`won_at`]); the others its reward's experience's, after its boxes. All of them
/// where nothing tells it (a monster's treasure, which holds no experience, is told before
/// them), or without a battle.
#[must_use]
pub fn won_levels(visit: &Visit) -> usize {
    let ended = visit.battle.as_ref().map_or(&[][..], |b| &b.ended);
    let rest = won_at(ended).map_or(&[][..], |at| &ended[at..]);
    let mut open = false;
    let mut later = 0;
    for event in rest {
        match event {
            GameEvent::LevelUpOpened { .. } => {
                open = true;
                later += 1;
            }
            GameEvent::LevelGained { .. } if !core::mem::take(&mut open) => later += 1,
            _ => {}
        }
    }
    visit.levels.len().saturating_sub(later)
}

/// What a hero holding `held` holds after `events` (E24 M4 T6, R2-4): its spell points as the
/// last `SetSpellPoints` sets them, its morale and luck as the last `BonusChanged` tells them.
fn held(mut held: Held, events: &[GameEvent]) -> Held {
    for event in events {
        match event {
            GameEvent::HeroChanged {
                change: HeroChange::SetSpellPoints { points },
                ..
            } => held.mana = *points,
            GameEvent::Adventure {
                event: AdventureEvent::BonusChanged { morale, luck, .. },
            } => {
                held.morale = *morale;
                held.luck = *luck;
            }
            _ => {}
        }
    }
    held
}

/// One of a record's visits as the timeline's find lays it out (E24 M4 T6, the reviewers' R2-1 and
/// R2-8; the module's documentation): its tile, its object, its walk, what it shows, the answers
/// its question keeps, whether its object blocks its tile and its level-ups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Laid {
    /// The walk's last tile (the visited object's entrance, or the tile it is visited from beside
    /// on).
    pub at: Pos,
    /// The object (its index in the map's order).
    pub object: usize,
    /// The walk's place among the record's walks ([`Visit::walk`]): the visit is that walk's
    /// end's.
    pub walk: usize,
    /// What it shows.
    pub told: Told,
    /// The answers its question keeps.
    pub kept: Kept,
    /// Its object blocks its tile: a key's step or a path's last node visits it from beside (a
    /// monster fought, a find taken, a question of [`Ask::beside`]).
    pub blocks: bool,
    /// Its level-ups' places among the record's ([`Visit::levels`]).
    pub levels: Vec<usize>,
    /// What its events tell the mouse-over (E24 M5 T10d, `MCL-STUB-23` narrowed: [`marks`]).
    pub marks: Marks,
    /// The class and subclass it is told on ([`Placed::class`]).
    pub class: [u32; 2],
}

/// The answers a record's question keeps (E24 M4 T6, R2-8): the record's alone (another is
/// refused in the timeline, `Unplayable::Answer`), the Arena's Cancel with its Attack (MCL-Q33),
/// a guarded mine's OK (its battle).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Kept {
    /// Its OK, or a choice's first picture.
    pub yes: bool,
    /// A choice's second picture.
    pub second: bool,
    /// Its Cancel.
    pub no: bool,
}

impl Kept {
    /// What `told`'s question keeps (none for a find or a fight).
    #[must_use]
    pub const fn of(told: &Told) -> Self {
        let none = Self {
            yes: false,
            second: false,
            no: false,
        };
        match told {
            Told::Ask {
                ask,
                answered: Answered::Yes,
                ..
            } => Self {
                yes: true,
                no: matches!(ask, Ask::Arena(_)),
                ..none
            },
            Told::Ask {
                answered: Answered::Second,
                ..
            } => Self {
                second: true,
                ..none
            },
            Told::Ask {
                answered: Answered::No,
                ..
            } => Self { no: true, ..none },
            Told::Ask {
                answered: Answered::Open,
                ..
            } => none,
            Told::Guarded { .. } => Self { yes: true, ..none },
            Told::Find { .. }
            | Told::Fight { .. }
            | Told::Flagged { .. }
            | Told::Taken { .. }
            | Told::Event { .. }
            | Told::Levels { .. }
            | Told::Scholar(_)
            | Told::Leap
            | Told::Errand
            | Told::Notice(_)
            | Told::Obelisk { .. }
            | Told::Thieves(_) => none,
        }
    }
}

/// `visits` laid out (E24 M4 T6, the reviewers' R2-1, R2-6 and R2-8): each on the object whose
/// entrance `object_at` finds on its tile (its index and its class and subclass; since E24 M5 T4c
/// `object_at` is given the visit), told
/// ([`told`]) with its hero named by `name` (by its type), in the record's order, one a visit; a
/// record's artifact's pickup with the artifact's primary skills (`art`'s `artifact_skills`, taken
/// as worn, *provisional*: a record's `GameDetails` since E24 M8 T3e1 tell where it landed, not read
/// here; live, since E24 M6 T3a, none: play's status takes the engine's facts,
/// `crate::finds::Gain::shown`); a visit on no object, or that tells nothing, left out. Since E24
/// M5 T4b (live, design §5.27: `open` given, none for a record) a visit whose walk `open` names
/// asks the question of the decision the host held open there ([`live`]): with no answer yet every
/// answer the host's ([`Answered::Open`]), else the record's; one that tells nothing else but opens
/// level-ups shows them ([`Told::Levels`]); `object_at` gives its object's word too (the view's:
/// a monster's first count of its word). Since E24 M5 T4c (design §5.28) `object_at` places the
/// visit ([`Placed`]): the tile it is told on and whether the engine's walk stops one short of it
/// too; live, a question's visit is from beside where it does (the engine's walk), a meeting's
/// too and where its tile is the visited hero's with no object's entrance there (its object
/// [`NO_OBJECT`]), not one on a teleporter's exit (E24 L1); a decision the view does not ask is its
/// notice ([`Ask::Notice`]); a live visit to a town that tells nothing else shows the town screen's
/// notice ([`Told::Notice`]).
#[must_use]
pub fn lay(
    visits: &[Visit],
    open: Option<&[(usize, Decision)]>,
    object_at: impl Fn(&Visit) -> Option<Placed>,
    art: &FindArt,
    name: impl Fn(Option<u8>) -> String,
) -> Vec<Laid> {
    visits
        .iter()
        .filter_map(|visit| laid(visit, open, object_at(visit), art, &name(visit.hero_type)))
        .collect()
}

/// Where a visit is told and on what object ([`lay`]'s `object_at`, E24 M5 T4c,
/// *provisional*): a record's on the object of its walk's last tile; live, a decision the engine
/// opened on the way (a monster's zone entered: its offer) where the engine's walk ended, on the
/// decision's object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    /// The tile it is told on: the walk's last (the object's entrance, or the tile it is visited
    /// from beside on), or where the engine's walk ended.
    pub at: Pos,
    /// The object (its index in the map's order).
    pub object: usize,
    /// Its class and subclass.
    pub class: [u32; 2],
    /// Its word (the view's: a monster's first count of its word).
    pub word: Option<u32>,
    /// The engine's walk stops one short of the tile: its object visited from beside.
    pub beside: bool,
}

/// `visit` laid out as [`lay`] lays it ([`lay`]'s body, not generic: E24 M5 T4c, each
/// instance of a generic function's closures counted on its own): as `found` places it, its hero
/// named `hero`.
fn laid(
    visit: &Visit,
    open: Option<&[(usize, Decision)]>,
    found: Option<Placed>,
    art: &FindArt,
    hero: &str,
) -> Option<Laid> {
    // A record's meeting (E24 M6 T9): on the visited hero's tile, from beside it.
    if let Some(taught) = visit.scholar.as_ref().filter(|_| open.is_none()) {
        return Some(Laid {
            at: visit.at,
            object: NO_OBJECT,
            walk: visit.walk,
            kept: Kept::default(),
            marks: Marks::default(),
            told: Told::Scholar(taught.clone()),
            blocks: true,
            levels: visit.levels.clone(),
            class: [0, 0],
        });
    }
    let Placed {
        at,
        object,
        class,
        word,
        beside,
    } = match found {
        Some(found) => found,
        // Live, a notice on no object's entrance (a meeting: the visited hero's tile).
        None if notice_of(visit, open).is_some() => Placed {
            at: visit.at,
            object: NO_OBJECT,
            class: [0, 0],
            word: None,
            beside: false,
        },
        None => return None,
    };
    let mut told = laid_live(visit, open, (class, word), hero)
        .or_else(|| backpack(visit, class[0], beside))
        .or_else(|| border(visit, class[0], beside))?;
    // A record's pickup with the tables' skills (the test tooling's); play's status takes the
    // engine's facts after the walk instead (E24 M6 T3a, MCL-Q65: `Gain::shown`, the window's).
    if let Told::Find {
        find: Find::Artifact { artifact },
        gain,
        ..
    } = &mut told
        && open.is_none()
    {
        for (skill, more) in gain.skills.iter_mut().zip(art.skills_of(*artifact)) {
            *skill = skill.saturating_add(more);
        }
    }
    // A hero fought on a teleporter's exit from its entrance (E24 L1): the walk's end is there.
    let exit = visit.battle.as_ref().and_then(|b| b.tile);
    let exit = class[0] == HERO && exit.is_some_and(|t| t != visit.at);
    let blocks = match &told {
        // Live, a fight from beside where the engine's walk stops one short of the tile; told
        // where the walk stopped, not (E24 M5 T6a: a monster's zone entered). Since E24 M5 T6e3
        // (design §5.37) a record's monster's and event's as play's (an event's on its tile).
        // Since E24 L4 (design-last §9.41) every other's too (a guarded pile's, a garrison's); a
        // hero's on a teleporter's exit from its entrance.
        Told::Fight { .. } if open.is_some() || exit || !matches!(class[0], HERO | TOWN) => beside,
        Told::Fight { .. } | Told::Taken { .. } => true,
        // What it gives alone (E24 L1), from beside where the engine's walk stops one short.
        Told::Flagged { .. } | Told::Levels { .. } => beside,
        Told::Guarded { .. }
        | Told::Notice(_)
        | Told::Leap
        | Told::Scholar(_)
        | Told::Event { .. }
        | Told::Obelisk { .. }
        | Told::Thieves(_) => false,
        // A guard's from beside it (E24 L9b).
        Told::Errand => beside,
        // A find's object left on the map visited from beside too (E24 L1: a class the game never
        // enters).
        Told::Find { taken, .. } => *taken || beside,
        // A meeting from beside, but one on a teleporter's exit from its entrance (E24 L1), where the
        // walk has ended (`visit_subterranean_gate` 0x4AA493 calls `visit_hero` from there).
        Told::Ask {
            ask: Ask::Notice(Notice::Meeting),
            ..
        } => beside || object == NO_OBJECT,
        // Live, from beside where the engine's walk stops one short of the tile (E24 M5 T4c).
        Told::Ask { .. } if open.is_some() => beside,
        Told::Ask { ask, .. } => ask.beside(),
    };
    Some(Laid {
        at,
        object,
        walk: visit.walk,
        kept: Kept::of(&told),
        marks: marks(&told, &visit.events),
        told,
        blocks,
        levels: visit.levels.clone(),
        class,
    })
}

/// What a visit telling `told` with the events `events` tells the mouse-over (E24 M5 T10d,
/// `MCL-STUB-23` narrowed): a find's mark set unless the visit gave nothing (`NothingGained`) or
/// where an event sets it (`ObjectMarked`, a once-mark or a timed mark gained, since E24 L5 the
/// hero's own mark of a once-per-hero object, `HeroMarked`); its kind known by
/// `KindKnown`. A question's mark is not told (its answer sets it).
pub fn marks(told: &Told, events: &[GameEvent]) -> Marks {
    let any = |of: fn(&AdventureEvent) -> bool| {
        events
            .iter()
            .any(|e| matches!(e, GameEvent::Adventure { event } if of(event)))
    };
    let marked = any(|e| {
        matches!(
            e,
            AdventureEvent::ObjectMarked { .. }
                | AdventureEvent::HeroMarked { .. }
                | AdventureEvent::OnceMarkChanged { held: true, .. }
                | AdventureEvent::TimedMarkChanged { held: true, .. }
        )
    });
    let nothing = any(|e| matches!(e, AdventureEvent::NothingGained { .. }));
    Marks {
        visited: matches!(told, Told::Find { .. }) && (marked || !nothing),
        known: any(|e| matches!(e, AdventureEvent::KindKnown { .. })),
    }
}

/// What `visit` tells as [`lay`] lays it out (its object of `class` with its `word`, its hero
/// named `hero`): live (`open` given), the question of the decision the host held open at its walk
/// ([`live`]), else what it tells ([`told`]), else its level-ups alone ([`Told::Levels`]), else at
/// a town the town screen's notice (E24 M5 T4c: [`Told::Notice`]), else since E24 M5 T8 (F3,
/// R3-5) what it gives the panels alone ([`Told::Levels`] with no level: an object whose box is
/// not built, a Wagon's, its facts the record's at once); a record's, what it tells.
fn laid_live(
    visit: &Visit,
    open: Option<&[(usize, Decision)]>,
    (class, word): ([u32; 2], Option<u32>),
    hero: &str,
) -> Option<Told> {
    let Some(open) = open else {
        return told(visit, class, hero);
    };
    let asked = open
        .iter()
        .find(|(walk, _)| *walk == visit.walk)
        .and_then(|(_, decision)| live(visit, decision, (class, word), hero));
    // Since E24 M7 T3a2 a town's screen (its notice); since E24 M7 T6d4 part b (design-m7 §7.55)
    // its visit's level-ups (the Academy of Battle Scholars' experience) shown over the town
    // screen by its host, after GENRLTXT 584, as the original's: the find's `levels` are laid out
    // but never due on the map (the notice's gain holds no experience).
    asked
        .or_else(|| fighting(visit, class))
        .or_else(|| told(visit, class, hero))
        .or_else(|| (class[0] == TOWN).then_some(Told::Notice(Notice::Town)))
        .or_else(|| {
            (!visit.levels.is_empty()).then(|| Told::Levels {
                gain: given(visit, &visit.events),
            })
        })
        .or_else(|| {
            // Since E24 L1 (design §9.10) one that changes the hero alone too (an artifact, a skill,
            // a spell): its panel the engine's facts after it.
            let gain = given(visit, &visit.events);
            let changed = visit
                .events
                .iter()
                .any(|e| matches!(e, GameEvent::HeroChanged { .. }));
            (changed || gain != Gain::default()).then_some(Told::Levels { gain })
        })
}

/// Live, the battle `visit`'s walk began with no question (E24 M5 T6a, design §5.33: a wandering
/// monster's; since E24 M5 T6c, design §5.34, another player's hero's or town's; since E24 M5 T6e2,
/// design §5.37, an event's guards'; since E24 L4, design-last §9.41, a guarded pile's, artifact's or
/// scroll's without a text and a garrison's), ended or not: its fight, its result the host's until it
/// hosted the battle (the timeline's `Loop::add_battle`); none for an answer's battle (its answer's).
fn fighting(visit: &Visit, [_, subclass]: [u32; 2]) -> Option<Told> {
    let battle = visit.battle.as_ref().filter(|_| !answered(visit))?;
    Some(fight_of(battle, visit.hero, subclass))
}

/// Whether `visit` began its battle with no question (E24 L4): a decision the game holds open on it
/// came after the battle, no question of the visit's own (Quick Combat's battle is over as the walk's
/// reply comes, its reward's army dialog open).
#[must_use]
pub fn fought_at_once(visit: &Visit) -> bool {
    visit.battle.is_some() && !answered(visit)
}

/// What the artifacts the hero of `visit` took of the one it beat raise in the status window, by the
/// tables (a record's, as its pickups'; play's status takes the engine's facts: E24 L4).
#[must_use]
pub fn captures(visit: &Visit, art: &FindArt) -> Gain {
    let mut gain = Gain::default();
    for event in visit.battle.iter().flat_map(|b| &b.ended) {
        if let GameEvent::HeroChanged {
            hero,
            change: HeroChange::AddArtifact { artifact },
            ..
        } = event
            && *hero == visit.hero
        {
            let skills = art.skills_of(artifact.artifact);
            for (skill, more) in gain.skills.iter_mut().zip(skills) {
                *skill = skill.saturating_add(more);
            }
        }
    }
    gain
}

/// Whether an answer of `visit`'s is a question's own, not a level-up's.
fn answered(visit: &Visit) -> bool {
    let level = |answer: &Answer| matches!(answer, Answer::LevelUp { .. });
    visit.answers.iter().any(|(answer, _)| !level(answer))
}

/// The creatures the Necromancy of `visit`'s hero raised after the battle it won (E24 L4: its
/// `CreaturesRaised`); none for another's, or a battle the hero defended.
#[must_use]
pub fn raised(visit: &Visit) -> Option<Stack> {
    let ended = visit.battle.iter().flat_map(|b| &b.ended);
    ended.into_iter().find_map(|e| match e {
        GameEvent::CreaturesRaised {
            hero,
            creature,
            count,
            ..
        } if *hero == visit.hero => Some(Stack {
            creature: *creature,
            count: i32::try_from(*count).unwrap_or(i32::MAX),
        }),
        _ => None,
    })
}

/// The box before the battle of `visit` on an object of `class` (E24 L4): an event's text as the
/// record told it, empty where the map gives none (`event_fire` 0x4A0ED0); none for another.
// stub: MCL-STUB-163 (a map's own text on a monster, an unguarded artifact, scroll or pile)
#[must_use]
pub fn warned(visit: &Visit, class: u32) -> Option<String> {
    let text = || fired(&visit.events).and_then(|(_, text)| text);
    (class == EVENT && visit.battle.is_some()).then(|| String::from(text().unwrap_or_default()))
}

/// A beaten monster's treasure by the events after its removal (E24 L4, `monster_treasure`
/// 0x4A6B30): the artifact its hero took or had no room for (`NothingGained`, full), each resource
/// gained.
fn treasure(events: &[GameEvent]) -> Treasure {
    let removed = events.iter().position(|e| {
        matches!(
            e,
            GameEvent::Adventure {
                event: AdventureEvent::ObjectRemoved { .. },
            }
        )
    });
    let after = &events[removed.unwrap_or(events.len())..];
    let full = |e: &GameEvent| {
        matches!(
            e,
            GameEvent::Adventure {
                event: AdventureEvent::NothingGained {
                    why: NothingWhy::Full,
                    ..
                },
            }
        )
    };
    Treasure {
        artifact: item(after).map(|(artifact, _)| artifact),
        lost: after.iter().any(full),
        resources: gain(after).resources,
    }
}

/// The treasure of the monster of `visit`, an object of `class`, that joined, shown with its answer `nth`
/// (E24 L4: `monster_join_free` 0x4A7130), and whether that answer's own events tell it; none for one
/// fought, let go or without one. With no slot free for its group the army dialog comes first (0x4A7116):
/// the boxes are its close's, though the engine tells what they give with the acceptance.
#[must_use]
pub fn joined_treasure(visit: &Visit, class: u32, nth: usize) -> Option<(Treasure, bool)> {
    let of = |k: usize| visit.answers.get(k).map(|(_, events)| events.as_slice());
    let own = of(nth)?;
    let full = |events: &[GameEvent]| {
        let opened = |e: &GameEvent| matches!(e, GameEvent::ArmyDialogOpened { .. });
        events.iter().any(opened)
    };
    let before = (nth.checked_sub(1).and_then(of)).filter(|events| full(events));
    let told = treasure(before.unwrap_or(own));
    let joined = class == MONSTER && visit.battle.is_none() && !full(own);
    (joined && told != Treasure::default()).then_some((told, before.is_none()))
}

/// Live, the fight of the battle `visit`'s answer `nth` began (E24 M5 T6a, design §5.33,
/// *provisional*: a monster's offer declined, its pursuit accepted, Pandora's Box opened on its
/// guards; the answer's events hold its `BattleStarted`), as [`Told::Fight`] tells a monster's:
/// its result once the record ended it, else none yet (the host's); none where that answer began
/// none.
#[must_use]
pub fn answer_fight(visit: &Visit, nth: usize) -> Option<Told> {
    let (_, events) = visit.answers.get(nth)?;
    let began = events
        .iter()
        .any(|e| matches!(e, GameEvent::BattleStarted { .. }));
    visit
        .battle
        .as_ref()
        .filter(|_| began)
        .map(|battle| fight_of(battle, visit.hero, 0))
}

/// What a won battle against an object's guards leaves for its visit's rest (E24 M5 T6e2, design
/// §5.37, *provisional*; [`spoils`]): the object's handler goes on after `adventure_battle` and
/// the winner's levels as its plain visit does, its facts the record's events after the battle's
/// own (the engine's reward after the levels, GAM-DEC-007).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spoils {
    /// A mine's (`visit_mine` 0x4A39A0, design §5.21): ADVEVENT 85, then MINEEVNT's by its
    /// resource (the subclass, as the record player's [`Told::Guarded`]), then its flag.
    Mine {
        /// The resource.
        resource: u8,
    },
    /// A creature bank's, Dragon Utopia's or a search kind's (`bank_battle_reward` 0x4ABDC0, the
    /// banks' survey §6): ADVEVENT 34 with its reward, the creatures joined (with those for the
    /// army dialog), the artifacts and the resources gained ([`crate::finds::bank_won`]).
    Bank(Rewards),
    /// A guarded pile's take, as its plain visit's ([`Told::Find`]'s find: a pile's kind 6), the
    /// object taken (`visit_guarded_resource` 0x4A489C on), and what the panels show.
    Find(Find, Gain),
    /// A guarded artifact's or scroll's (E24 L4, `visit_guarded_artifact` 0x49F539,
    /// `visit_guarded_scroll` 0x4A5B74): ADVEVENT 8 with its picture, not the plain pickup's text,
    /// then the object taken; a scroll with its spell.
    Prize((u16, Option<u16>), Gain),
    /// A beaten monster's (E24 L4): its treasure's boxes before it is taken off the map.
    Monster(Treasure),
    /// An event's rewards (E24 L4, `event_fire` 0x4A0F96): its boxes without the map's text, which
    /// its warning showed.
    Event(Rewards),
    /// An object taken and nothing else built.
    Taken,
    /// A dwelling's: its flag; its hire the engine's next decision.
    Flagged,
    /// Pandora's Box's rewards (`grant_rewards` without the map's text, design §5.4's table): its
    /// question's own reply ([`Ask::OpenBox`]'s, its rewards the battle's rest's).
    Rewards,
}

/// What `visit`'s won battle against the guards of its object of `class` and subclass leaves
/// ([`Spoils`], E24 M5 T6e2); none for a battle not ended or not won by the visitor, or an object
/// whose rest tells nothing.
#[must_use]
pub fn spoils(visit: &Visit, [class, subclass]: [u32; 2]) -> Option<Spoils> {
    let battle = visit.battle.as_ref()?;
    let Some(GameEvent::BattleEnded { result, .. }) = battle.ended.first() else {
        return None;
    };
    if winner(result) != 0 {
        return None;
    }
    let rest = &battle.ended[rest_at(&battle.ended)..];
    match class {
        MINE => Some(Spoils::Mine {
            resource: mined(&battle.ended, subclass),
        }),
        BANK | UTOPIA | DERELICT_SHIP | CRYPT | SHIPWRECK => Some(Spoils::Bank(rewards(visit))),
        PANDORA => Some(Spoils::Rewards),
        DWELLING | DWELLINGS => Some(Spoils::Flagged),
        MONSTER => Some(Spoils::Monster(treasure(&battle.ended))),
        EVENT => Some(Spoils::Event(rewards(visit))),
        // (Another player's hero or town leaves what the battle itself gave; a map garrison's flag
        // is its battle's end's, `Defender::Garrison`.)
        HERO | TOWN => None,
        _ if GARRISONS.contains(&class) => None,
        ARTIFACT | RANDOM_ARTIFACT..=RANDOM_RELIC | gifts::SCROLL if item(rest).is_some() => {
            item(rest).map(|prize| Spoils::Prize(prize, given(visit, rest)))
        }
        _ => {
            // A guarded pile's take, as its plain visit's.
            let taken = Visit {
                events: rest.to_vec(),
                answers: Vec::new(),
                battle: None,
                ..visit.clone()
            };
            match shown(&taken, [class, subclass], "") {
                Some(Told::Find { find, gain, .. }) => Some(Spoils::Find(find, gain)),
                _ => removes(rest).then_some(Spoils::Taken),
            }
        }
    }
}

/// The resource a mine of the original's `subclass` gives its new owner, as `events` tell it with
/// its flag (`ObjectOwned`, E24 L5, MCL-Q48 (a): a freed abandoned mine's the one the game drew,
/// MINEEVNT's record and picture by it), else its subclass (0 to 6 the resources' own).
fn mined(events: &[GameEvent], subclass: u32) -> u8 {
    let told = events.iter().find_map(|e| match e {
        GameEvent::Adventure {
            event:
                AdventureEvent::ObjectOwned {
                    production: Some(production),
                    ..
                },
        } => u8::try_from(production.resource).ok(),
        _ => None,
    });
    told.unwrap_or_else(|| u8::try_from(subclass).unwrap_or(u8::MAX))
}

/// `battle`'s fight (E24 M5 T6a): once the record ended it its winner, whether its end took an
/// object off the map (`ObjectRemoved`) and the hero (`HeroRemoved`), the experience gained; else
/// a winner of none and nothing taken (its result the host's, given once it hosted the battle).
/// Since E24 M5 T6c (design §5.34) the hero the visit's `hero` (the record's id), another one
/// removed the defending hero beaten, and a town captured as the town list shows it (its faction
/// `faction`).
fn fight_of(battle: &Battled, hero: u16, faction: u32) -> Told {
    let ended = &battle.ended;
    let winner = match ended.first() {
        Some(GameEvent::BattleEnded { result, .. }) => winner(result),
        _ => -1,
    };
    let removes = |mine: Option<bool>| {
        ended.iter().any(|e| match e {
            GameEvent::Adventure {
                event: AdventureEvent::ObjectRemoved { .. },
            } => mine.is_none(),
            GameEvent::Adventure {
                event: AdventureEvent::HeroRemoved { hero: gone, .. },
            } => mine == Some(*gone == hero),
            _ => false,
        })
    };
    // Its hero's whole army fallen (E24 L4: `battle_end` leaves no stack, recorded, `after-draw` at
    // 1210); one that retreated or surrendered keeps it until it leaves the game.
    let fallen = match ended.first() {
        Some(GameEvent::BattleEnded { result, .. }) => matches!(
            result,
            Outcome::Draw { .. }
                | Outcome::Victory {
                    side: Side::Defender
                }
        ),
        _ => false,
    };
    Told::Fight {
        battle: battle.started,
        winner,
        taken: removes(None),
        lost: removes(Some(true)),
        experience: gain(ended).experience,
        beaten: removes(Some(false)),
        captured: captured(ended, faction),
        army: battle.army.or(fallen.then_some([None; 7])),
        hidden: battle.hidden,
    }
}

/// The town a battle's end `ended` took (E24 M5 T6c, design §5.34: its `TownCaptured`), as the
/// town list shows it: its faction `faction`, its Fort and its building today by the last
/// `TownChanged` of it (the new owner's); none without one.
fn captured(ended: &[GameEvent], faction: u32) -> Option<KingdomTown> {
    let town = ended.iter().find_map(|e| match e {
        GameEvent::Adventure {
            event: AdventureEvent::TownCaptured { town, .. },
        } => Some(*town),
        _ => None,
    })?;
    let changed = ended.iter().rev().find_map(|e| match e {
        GameEvent::TownChanged {
            town: changed,
            fort,
            built_today,
            ..
        } if *changed == town => Some((*fort > 0, *built_today)),
        _ => None,
    });
    let (fort, built) = changed.unwrap_or_default();
    Some(KingdomTown {
        faction: u8::try_from(faction).unwrap_or(u8::MAX),
        fort,
        built,
    })
}

/// The notice of the decision the host held open at `visit`'s walk (live, `open` given; E24 M5
/// T4c), none without one.
fn notice_of(visit: &Visit, open: Option<&[(usize, Decision)]>) -> Option<Notice> {
    open?
        .iter()
        .find(|(walk, _)| *walk == visit.walk)
        .and_then(|(_, decision)| Notice::of(decision))
}

/// The one resource `gained` holds, with its amount; none for none or several.
fn resource(gained: &Gain) -> Option<(i32, i32)> {
    let mut found = gained
        .resources
        .iter()
        .enumerate()
        .filter(|&(_, &amount)| amount != 0);
    let (resource, &amount) = found.next()?;
    if found.next().is_some() {
        return None;
    }
    Some((i32::try_from(resource).unwrap_or(0), amount))
}

/// A battle's winner as the timeline's `battle` line gives it (E24 M4 T5b2): 0 the attacker, 1
/// the defender (an attacker that retreated or surrendered lost), −1 a draw.
pub(super) fn winner(result: &Outcome) -> i32 {
    match result {
        Outcome::Victory {
            side: Side::Attacker,
        }
        | Outcome::Retreat {
            side: Side::Defender,
        }
        | Outcome::Surrender {
            side: Side::Defender,
        } => 0,
        Outcome::Victory {
            side: Side::Defender,
        }
        | Outcome::Retreat {
            side: Side::Attacker,
        }
        | Outcome::Surrender {
            side: Side::Attacker,
        } => 1,
        _ => -1,
    }
}

/// What `events` give `visit`'s hero that the panels show ([`gain`]), with its spell points against
/// what it held as its walk began (E24 L1, design §9.10: a record tells them as they are after,
/// `SetSpellPoints`: a Magic Spring's, a Magic Well's).
fn given(visit: &Visit, events: &[GameEvent]) -> Gain {
    let mana = i32::from(held(visit.held, events).mana) - i32::from(visit.held.mana);
    Gain {
        mana,
        ..gain(events)
    }
}

/// What `events` give that the panels show: the resources gained (in the bar's order), the
/// primary skills raised, a once-mark's morale (on any day: the record's) and luck, the
/// experience. Since E24 M5 T4c (design §5.29, the facts audit) the resources paid and lost
/// taken off (a Tree of Knowledge's price, a Cartographer's, a monster's join for gold) and the
/// hero's army's slots as the record tells them ([`Gain::slotted`]: `StackChanged`; since E24 M6
/// T1c2 an emptied slot too, [`Gain::emptied`]).
#[must_use]
pub fn gain(events: &[GameEvent]) -> Gain {
    let mut gain = Gain::default();
    // A resource's amount added (a gain) or taken off (a price paid, a loss).
    let changed = |resources: &mut [i32; 7], resource: u16, amount: u32, more: bool| {
        if let Some(r) = resources.get_mut(usize::from(resource)) {
            let amount = i32::try_from(amount).unwrap_or(i32::MAX);
            *r = if more {
                r.saturating_add(amount)
            } else {
                r.saturating_sub(amount)
            };
        }
    };
    for event in events {
        match event {
            GameEvent::ResourceGained {
                resource, amount, ..
            } => changed(&mut gain.resources, *resource, *amount, true),
            GameEvent::ResourcePaid {
                resource, amount, ..
            }
            | GameEvent::ResourceLost {
                resource, amount, ..
            } => changed(&mut gain.resources, *resource, *amount, false),
            GameEvent::StackChanged {
                at:
                    ArmySlot {
                        army: ArmyRef::Hero { .. },
                        slot,
                    },
                stack: Some(stack),
                ..
            } => {
                if let Some(held) = gain.army.get_mut(usize::from(*slot)) {
                    *held = Some(Stack {
                        creature: stack.creature,
                        count: i32::try_from(stack.count).unwrap_or(i32::MAX),
                    });
                    gain.slotted = true;
                    gain.emptied &= !(1 << slot);
                }
            }
            // An emptied slot (E24 M6 T1c2).
            GameEvent::StackChanged {
                at:
                    ArmySlot {
                        army: ArmyRef::Hero { .. },
                        slot,
                    },
                stack: None,
                ..
            } => {
                if let Some(held) = gain.army.get_mut(usize::from(*slot)) {
                    *held = None;
                    gain.slotted = true;
                    gain.emptied |= 1 << slot;
                }
            }
            GameEvent::HeroChanged { change, .. } => match change {
                HeroChange::GainPrimary { primary } => {
                    for (skill, raised) in gain.skills.iter_mut().zip(primary) {
                        *skill = skill.saturating_add(i8::try_from(*raised).unwrap_or(i8::MAX));
                    }
                }
                HeroChange::GainExperience { amount } => {
                    gain.experience = gain
                        .experience
                        .saturating_add(i32::try_from(*amount).unwrap_or(i32::MAX));
                }
                _ => {}
            },
            GameEvent::Adventure {
                event:
                    AdventureEvent::OnceMarkChanged {
                        bonus, held: true, ..
                    },
            } => {
                gain.morale = gain.morale.map(|m| m.saturating_add(bonus.morale));
                gain.luck = gain.luck.saturating_add(bonus.luck);
            }
            _ => {}
        }
    }
    gain
}
