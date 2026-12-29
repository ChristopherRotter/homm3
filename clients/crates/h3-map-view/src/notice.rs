//! The screens' notice in play (E24 M5 T4c, *provisional*; `docs/epics/E24-design.md` §5.28;
//! `MCL-STUB-7`): a screen of M6 or M7 (the hero screen, the town screen, the spell book, a visit's
//! window) that play does not build shows a box in the client's own words with
//! one OK ([`Notice::key`]: the client's own pack, no original form), in play alone: a recording
//! shows what the original showed, so there the click stays refused as before.
//!
//! - **A decision the view does not ask** ([`Notice::of`]): the engine's window a visit or an
//!   answer opens (a hire dialog, a University, a market, an Altar of Sacrifice, a Hill Fort, a map
//!   Tavern, a meeting, an army dialog, a garrison's exchange) and the offers the view does not
//!   build (since E24 M6 T2b the hire questions are asked, since E24 M6 T6a a Shipyard's boat: its
//!   dialog, `crate::shipyard`): its notice, whose OK
//!   closes the decision through the host with its closing answer ([`closing`]: the offer
//!   declined, the window left or closed), so play goes on. Since E24 M5 T6e1 (design §5.37) a
//!   guarded object's and a dwelling's guards' fight is no notice: the view asks its question
//!   (`crate::engine::visits::opened`), its OK the battle. Since E24 M5 T8 (F3, R3-1) an offer or
//!   a choice the view does not ask on its object (one whose object's class it does not place it
//!   on) is a visit's notice ([`Notice::Visit`]), closed by the engine's default for it.
//! - **A screen without a decision** ([`Notice::SCREENS`]): the hero screen (the selected hero's
//!   portrait in the hero list, the hero clicked on the map), the town screen (the selected town's
//!   picture, the town clicked on the map, a hero's entry into a town; since E24 M7 T3a the
//!   first two hosted in play where the host takes it, a building's window its own notice over
//!   the town screen, [`Notice::TownWindow`]), the spell book (cast a spell), the kingdom
//!   overview, the quest log and the adventure options: its OK closes it. Since E24 L8
//!   (design-last §9.80, §9.83) play hosts the adventure options, whose notice is a fallback, and
//!   the scenario information's ([`Notice::Scenario`]) shows where the host has none of its own.

use h3_protocol::wire::game::{
    AltarAnswer, Answer, ArenaChoice, ChestChoice, ChoiceKind, Consent, Decision, HillFortAnswer,
    HireAnswer, HireTarget, MarketAnswer, MarketSeen, SchoolChoice, TavernAnswer, UniversityAnswer,
    UniversitySeen,
};

/// A screen or window play does not build (the module's documentation), by its notice.
// stub: MCL-STUB-7 (the screens of M6 and M7 a notice in play)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Notice {
    /// The hero screen (M6).
    Hero,
    /// The town screen (M7).
    Town,
    /// The spell book (M6).
    Book,
    /// The kingdom overview: since E24 L10 play hosts its window in its place
    /// (`crate::reach::Hosted::kingdoms`, `crate::overview`), the notice where the host takes none.
    Kingdom,
    /// The quest log.
    Quests,
    /// The adventure options (the view of the world, the puzzle map, the dig among them).
    Adventure,
    /// A hire dialog (GAM-DEC-008): since E24 M6 T2b play hosts the recruit dialog in its place
    /// (`Question::window`), the notice a fallback where it does not lay out.
    Recruit,
    /// A University (GAM-DEC-006): since E24 M6 T6b play hosts its dialog in its place
    /// (`Question::window`, `crate::university`), the notice a fallback where it does not lay out.
    University,
    /// A market (GAM-DEC-011) whose window play does not draw: since E24 M6 T6d3a (design-m6
    /// §6.39) no map market's (a Trading Post's, a Freelancer's Guild's and a Black Market's are
    /// [`Notice::Trade`]), since E24 M6 T6d3b (§6.40) no town's either (screen 3 drawn: every
    /// screen is), a window of no screen alone (the engine opens none): a fallback, kept for M7's
    /// town screen's hosting (`MCL-STUB-7`).
    Market,
    /// An Altar of Sacrifice (GAM-DEC-012): since E24 M6 T6f play hosts its window in its place
    /// (`Question::window`, `crate::altar`), the notice a fallback where it does not open.
    Altar,
    /// A Hill Fort (GAM-DEC-013): since E24 M6 T6e play hosts its window in its place
    /// (`Question::window`, `crate::hill_fort`), the notice a fallback where it does not lay out.
    HillFort,
    /// A map Tavern (GAM-DEC-010): since E24 M6 T6c2a play hosts its dialog in its place
    /// (`Question::window`, `h3_ui::tavern`), the notice a fallback where it does not open.
    Tavern,
    /// A meeting of two heroes (GAM-DEC-003).
    Meeting,
    /// An army dialog (GAM-DEC-004: creatures with no room, a mine's guards left).
    Army,
    /// A map garrison's exchange (GAM-DEC-009).
    Garrison,
    /// A visit's offer or choice the view does not ask on its object (E24 M5 T8, F3, R3-1:
    /// `crate::engine::visits::opened`'s last resort; never a decision's own, [`Notice::of`]).
    Visit,
    /// A building's window on the town screen (E24 M7 T3a: the town screen played, the windows
    /// of its buildings M7 T4 to T6's), shown over the town screen (`crate::town::sequence`'s
    /// `Screen::tell`).
    TownWindow,
    /// The scenario information (the adventure options' button's, the key I; E24 L8, design-last
    /// §9.83) where the host has none.
    Scenario,
    /// A market whose every screen play draws (GAM-DEC-011; E24 M6 T6d1, design-m6 §6.37: a
    /// Trading Post's; since T6d2, §6.38, a Freelancer's Guild's; since T6d3a, §6.39, a Black
    /// Market's; since T6d3b, §6.40, a town's, M7's to host over the town screen;
    /// `crate::market::drawn`): play
    /// hosts its window in its place (`Question::window`, `h3_ui::market`), the notice a fallback
    /// where it does not open.
    Trade,
}

/// The hero whose visit asks `decision` on the map (E24 M8 T10, design-m8 §8.57: a decision open as
/// a seat comes back, whose box its new view opens at its start); none for a walk the server steps
/// on by itself and for a town's window, which its town screen asks: a hire into its garrison, its
/// market and its University, whose visitor's or garrison's hero is no visit of the map's.
#[must_use]
pub fn visitor(decision: &Decision) -> Option<u16> {
    match decision {
        Decision::Offer { offer } => Some(offer.hero),
        Decision::LevelUp { level_up } => Some(level_up.hero),
        Decision::Meeting { heroes } => Some(heroes[0]),
        Decision::Choice { choice } => Some(choice.hero),
        Decision::University { visit, .. } => match visit.place {
            UniversitySeen::Object { .. } => Some(visit.hero),
            UniversitySeen::Town { .. } => None,
        },
        Decision::Hire { hire } => match hire.target {
            HireTarget::Hero { hero } => Some(hero),
            HireTarget::Garrison { .. } => None,
        },
        Decision::Market { market } => match market.place {
            MarketSeen::Object { .. } => market.hero,
            MarketSeen::Town { .. } => None,
        },
        Decision::ArmyDialog { hero, .. }
        | Decision::Exchange { hero, .. }
        | Decision::Tavern { hero, .. } => Some(*hero),
        Decision::Altar { altar } => Some(altar.hero),
        Decision::HillFort { fort } => Some(fort.hero),
        Decision::Walk { .. } => None,
    }
}

/// The string catalogue's keys the notices show (the map client's own texts, `clients/text/map/`),
/// in [`Notice::ALL`]'s order.
pub const KEYS: [&str; 19] = [
    "map.stub.hero",
    "map.stub.town",
    "map.stub.book",
    "map.stub.kingdom",
    "map.stub.quests",
    "map.stub.adventure",
    "map.stub.recruit",
    "map.stub.university",
    "map.stub.market",
    "map.stub.altar",
    "map.stub.hill-fort",
    "map.stub.tavern",
    "map.stub.meeting",
    "map.stub.army",
    "map.stub.garrison",
    "map.stub.visit",
    "map.stub.town-window",
    "map.stub.scenario",
    "map.stub.trade",
];

impl Notice {
    /// Every notice, in its keys' order ([`KEYS`]).
    pub const ALL: [Self; 19] = [
        Self::Hero,
        Self::Town,
        Self::Book,
        Self::Kingdom,
        Self::Quests,
        Self::Adventure,
        Self::Recruit,
        Self::University,
        Self::Market,
        Self::Altar,
        Self::HillFort,
        Self::Tavern,
        Self::Meeting,
        Self::Army,
        Self::Garrison,
        Self::Visit,
        Self::TownWindow,
        Self::Scenario,
        Self::Trade,
    ];

    /// The screens without a decision (the module's documentation): their notices are laid out
    /// for a live view at its start (`crate::reach::Hosted::notices`).
    pub const SCREENS: [Self; 7] = [
        Self::Hero,
        Self::Town,
        Self::Book,
        Self::Kingdom,
        Self::Quests,
        Self::Adventure,
        Self::Scenario,
    ];

    /// Its key in the string catalogue.
    #[must_use]
    pub const fn key(self) -> &'static str {
        KEYS[self as usize]
    }

    /// The notice of `decision` where the view does not ask it: every window but a level-up's (the
    /// hire dialog's play hosts in its place, `Question::window`); since E24 M6 T2b no hire
    /// question and since E24 M6 T6a no Shipyard's boat (the view asks them,
    /// `crate::engine::visits::opened`; a boat elsewhere than on a Shipyard is a visit's notice);
    /// none for a question or choice the view asks
    /// (`crate::engine::visits::opened`: since E24 M5 T6e1 a guarded object's, a mine's, a bank's
    /// and a dwelling's guards' fight too; since E24 M5 T8 one it does not ask on its object is
    /// [`Notice::Visit`], by the object's class) and a level-up (its dialog's); since E24 M6 T6d1
    /// a market whose every screen play draws [`Notice::Trade`] (hosted), another [`Notice::Market`].
    #[must_use]
    pub fn of(decision: &Decision) -> Option<Self> {
        Some(match decision {
            Decision::Offer { .. } => return None,
            // A walk in progress (protocol v112, F5) is the walk's own: no notice.
            Decision::LevelUp { .. } | Decision::Choice { .. } | Decision::Walk { .. } => {
                return None;
            }
            Decision::Meeting { .. } => Self::Meeting,
            Decision::ArmyDialog { .. } => Self::Army,
            Decision::University { .. } => Self::University,
            Decision::Hire { .. } => Self::Recruit,
            Decision::Exchange { .. } => Self::Garrison,
            Decision::Tavern { .. } => Self::Tavern,
            Decision::Market { market } if crate::market::drawn(market) => Self::Trade,
            Decision::Market { .. } => Self::Market,
            Decision::Altar { .. } => Self::Altar,
            Decision::HillFort { .. } => Self::HillFort,
        })
    }
}

/// The answer that closes `decision` where the view shows a notice for it (its own,
/// [`Notice::of`], or since E24 M5 T8 a visit's, [`Notice::Visit`]): the engine's default for it,
/// the system actor's (`h3_game::default_answer`, ADR-0017 points 2 and 6): an offer declined (its
/// boat not built, its creatures not hired), a treasure chest's gold, the Arena's first skill, a
/// School left, a University, a market, an Altar and a Hill Fort left, a hire dialog and a map
/// Tavern closed, a meeting, an army dialog and a garrison's exchange closed (`Close`: the group's
/// rest lost, a mine's guards kept); none for a level-up (its dialog's, the view's own).
#[must_use]
pub const fn closing(decision: &Decision) -> Option<Answer> {
    Some(match decision {
        Decision::LevelUp { .. } => return None,
        Decision::Choice { choice } => match choice.kind {
            ChoiceKind::Chest { .. } => Answer::Chest {
                choice: ChestChoice::Gold,
            },
            ChoiceKind::Primary { leave: false, .. } => Answer::Arena {
                choice: ArenaChoice::Attack,
            },
            ChoiceKind::Primary { leave: true, .. } => Answer::School {
                choice: SchoolChoice::Leave,
            },
        },
        Decision::University { .. } => Answer::University {
            answer: UniversityAnswer::Leave {},
        },
        Decision::Hire { .. } => Answer::Hire {
            answer: HireAnswer::Close {},
        },
        Decision::Tavern { .. } => Answer::Tavern {
            answer: TavernAnswer::Close {},
        },
        Decision::Market { .. } => Answer::Market {
            answer: MarketAnswer::Leave {},
        },
        Decision::Altar { .. } => Answer::Altar {
            answer: AltarAnswer::Leave {},
        },
        Decision::HillFort { .. } => Answer::HillFort {
            answer: HillFortAnswer::Leave {},
        },
        Decision::Meeting { .. } | Decision::ArmyDialog { .. } | Decision::Exchange { .. } => {
            Answer::Close {}
        }
        Decision::Offer { .. } => Answer::Offer {
            consent: Consent::Decline,
        },
        // Protocol v112 (F5): a walk in progress stopped, the engine's default for it too.
        Decision::Walk { .. } => Answer::Stop {},
    })
}

#[cfg(test)]
mod tests;
