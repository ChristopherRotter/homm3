//! The recruit dialog on the adventure map (E24 M6 T2a, `docs/epics/E24-design-m6.md` §6.4: the
//! hire dialog `H3RecruitMgr` 0x54FEA0, which `h3_ui::recruit` draws and runs): what it shows of
//! the engine's open hire (`Decision::Hire`, GAM-DEC-008; [`of`]: each creature's card by the
//! battle's asset tables, the game's rules and the catalogue, its count and cost from the view, the
//! viewer's treasury, whether it is read-only) and the dialog open ([`open`]: its place its own,
//! the viewing player's colours). One builder for every source the engine names (`HireSeen`): a
//! dwelling or a Refugee Camp on the map, a War Machine Factory, a town's dwelling (the town
//! screen's, M7) and its Portal of Summoning.
//!
//! - **Read-only** (+0x4C, `dwelling_offer_hire` 0x4ABA50): a source another player owns (an
//!   ally's dwelling, ADV-DWL-004; a town of another player's) as the view tells its owner.
//! - **The frame's town** is the creature's by the rules; the original's neutral frame for the
//!   four elementals in a map of RoE (`map_kind` 0, `sub_54FB90`) is not built (*provisional*, as
//!   the split dialog's: the view does not tell a map's kind).
//! - *Not built (T2b):* Recruit's purchase as the engine's `HireAnswer::Buy`, its no-room box, the
//!   close, the cards' creature dialog (`sub_5F4210`), the dialog in play; the War Machine
//!   Factory's machines (their count and cards).

use alloc::vec::Vec;

use h3_kernel::Handle;
use h3_protocol::wire::game::{Decision, GameObservation, Hire, HireCreature, HireSeen};
use h3_ui::recruit::{self as ui, Card, Hints, Labels, Recruit, RecruitLayout};
use h3_ui::text::Args;

use crate::creature::{self, Sources};

/// The catalogue's keys the dialog shows (`clients/text/keys.toml`): its title (the executable's
/// "%s %s" with GENRLTXT 17 and the plural), its labels (GENRLTXT 347, 466, 17, 467) and the
/// buttons' hints (`Help.txt` 553 to 555).
pub const KEYS: [&str; 8] = [
    TITLE,
    RECRUIT,
    COST,
    AVAILABLE,
    TOTAL,
    HINT_MAX,
    HINT_RECRUIT,
    HINT_CANCEL,
];

/// The title's key (`recruit`, `creature`).
const TITLE: &str = "map.recruit.title";
/// "Recruit" (GENRLTXT 17): the title's first word and the amount's label.
const RECRUIT: &str = "map.recruit.recruit";
/// "Cost Per Troop" (GENRLTXT 347).
const COST: &str = "map.recruit.cost";
/// "Available" (GENRLTXT 466).
const AVAILABLE: &str = "map.recruit.available";
/// "Total Cost" (GENRLTXT 467).
const TOTAL: &str = "map.recruit.total";
/// The buttons' hints.
const HINT_MAX: &str = "map.recruit.hint.max";
const HINT_RECRUIT: &str = "map.recruit.hint.recruit";
const HINT_CANCEL: &str = "map.recruit.hint.cancel";

/// The engine's open hire in `view`, none without one.
#[must_use]
pub fn hire(view: &GameObservation) -> Option<&Hire> {
    match &view.decision {
        Some(Decision::Hire { hire }) => Some(hire),
        _ => None,
    }
}

/// Whether `hire`'s source is another player's in `view` (the original's +0x4C: Recruit, Max and
/// the bar disabled): a map object's owner, a town's.
fn read_only(view: &GameObservation, hire: &Hire) -> bool {
    let owner = match hire.source {
        HireSeen::Object {
            object_type,
            anchor,
        } => view
            .adventure
            .objects
            .iter()
            .find(|o| o.object_type == object_type && o.anchor == anchor)
            .and_then(|o| o.owner),
        HireSeen::Town { town, .. } | HireSeen::Portal { town } => view
            .towns
            .iter()
            .find(|t| t.town == town)
            .and_then(|t| t.owner),
    };
    owner.is_some_and(|o| o != view.viewer)
}

/// The card of `sold` (its creature's DEF and original number by the battle's asset tables, its
/// town by the rules, its plural by the catalogue), none when the tables or the rules lack it.
fn card(sources: &Sources<'_>, sold: &HireCreature) -> Option<Card> {
    let key = sources
        .manifest
        .keys
        .creatures
        .get(usize::from(sold.creature))?;
    let entry = sources.tables.creatures.get(key)?;
    let info = sources
        .rules
        .core()
        .creature(Handle::from_raw(sold.creature))?;
    let name = creature::plural(sources.catalogue, entry.original);
    let word = sources.catalogue.text(RECRUIT, &Args::new());
    let mut cost = [0_u32; 7];
    for amount in &sold.cost {
        if let Some(slot) = cost.get_mut(usize::from(amount.resource)) {
            *slot = amount.amount;
        }
    }
    Some(Card {
        title: sources.catalogue.text(
            TITLE,
            &Args::new().text("recruit", &word).text("creature", &name),
        ),
        def: entry.def.clone(),
        town: info.faction.and_then(|f| u8::try_from(f.index()).ok()),
        count: sold.count,
        cost,
    })
}

/// What the recruit dialog shows of `hire` in `view`: a card per creature it sells (in its
/// order), the viewer's treasury, read-only for another player's source; none when the tables or
/// the rules lack a creature.
#[must_use]
pub fn of(sources: &Sources<'_>, view: &GameObservation, hire: &Hire) -> Option<Recruit> {
    let cards = hire
        .creatures
        .iter()
        .map(|sold| card(sources, sold))
        .collect::<Option<Vec<Card>>>()?;
    let mut resources = [0_u32; 7];
    for (slot, &have) in resources.iter_mut().zip(&view.treasury) {
        *slot = have;
    }
    Some(Recruit {
        cards,
        resources,
        read_only: read_only(view, hire),
    })
}

/// The labels' and the hints' texts from the catalogue.
fn texts(sources: &Sources<'_>) -> (Labels, Hints) {
    let text = |key: &str| sources.catalogue.text(key, &Args::new());
    (
        Labels {
            cost: text(COST),
            available: text(AVAILABLE),
            amount: text(RECRUIT),
            total: text(TOTAL),
        },
        Hints {
            max: text(HINT_MAX),
            recruit: text(HINT_RECRUIT),
            cancel: text(HINT_CANCEL),
        },
    )
}

/// The recruit dialog open on the map: the dialog and the hire it answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The dialog, its host's to drive (`h3_ui::recruit::Open`).
    pub dialog: ui::Open,
    /// The hire it shows.
    pub hire: Hire,
}

/// The dialog [`of`] shows of the engine's open hire in `view`, laid out with `layout` at its own
/// place ([`ui::PLACE`]) in the colours of `player` (the viewing player's). None without an open
/// hire, or as [`of`].
#[must_use]
pub fn open(
    sources: &Sources<'_>,
    view: &GameObservation,
    (layout, player): (&RecruitLayout, u8),
) -> Option<Open> {
    let hire = hire(view)?;
    let recruit = of(sources, view, hire)?;
    let (labels, hints) = texts(sources);
    let window = ui::layout(layout, &recruit, &labels, (ui::PLACE, player));
    Some(Open {
        dialog: ui::Open::new(
            window,
            &recruit,
            layout.bar.clone(),
            (hints, &layout.font_palette),
        ),
        hire: hire.clone(),
    })
}
