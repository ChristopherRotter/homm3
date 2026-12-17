//! A town as the screen shows it, owned (E24 M7 T3a; `docs/epics/E24-design-m7.md` §7.20): what
//! the screen's model ([`super::sequence::Town`]) and its drawing (the panel, the boxes, the quick
//! view, a dwelling's popup) read of one town, in the original's numbers. Two sources build it: a
//! recording's kept live part ([`super::still::Still::shown`], `h3-map-view town-frames`) and the
//! engine's view in play ([`super::played::of`]); the pipeline that draws whole screens from it is
//! shared by both (`h3_map_client`'s `town_screen`). *Provisional* (M7's review list): its fields.

use alloc::string::String;
use alloc::vec::Vec;

use super::Buildings;
use super::dwelling::TownCreatures;
use super::growth::Growth;
use super::hover::{self, Side};
use super::quick::QuickView;
use super::still::PanelFacts;

/// A town's facts as the screen shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownShown {
    /// Its faction (the original's code).
    pub faction: u8,
    /// The buildings standing (the original's ids).
    pub standing: Vec<u8>,
    /// The buildings ever built.
    pub every_built: Vec<u8>,
    /// Its place in the screen player's town list, none for a town not in it.
    pub place: Option<usize>,
    /// The town list's top as the screen opens on it.
    pub top: usize,
    /// The Mystic Pond's draw of the week ([amount, resource]).
    pub pond: [i32; 2],
    /// Its creatures available by index (0 to 6 the levels, 7 to 13 their upgrades).
    pub recruits: Vec<i32>,
    /// The cells' creatures (the original's numbers), none for an empty one.
    pub cells: Vec<Option<u32>>,
    /// The upper bar's army by slot, [creature, count] (the garrison hero's, else the town's).
    pub upper: Vec<[i32; 2]>,
    /// The lower bar's (the visitor's), none without a visitor.
    pub lower: Option<Vec<[i32; 2]>>,
    /// The garrison hero's name, none without one.
    pub garrison_hero: Option<String>,
    /// The visitor's name, none without one.
    pub visitor: Option<String>,
    /// The panel's facts.
    pub panel: PanelFacts,
    /// Each cell's growth box (the eighth's and a hidden one's none).
    pub growths: Vec<Option<Growth>>,
    /// The faction's creatures (a dwelling's popup and hover).
    pub creatures: TownCreatures,
    /// Its quick view (a list slot's right press).
    pub quick: QuickView,
    /// Another player's town (an ally's at its visit, E24 M7 T4d2, design-m7 §7.30): its upper
    /// bar not the screen player's (the garrison logic's owner tests).
    pub ally: bool,
    /// Its visitor another player's (an ally's on the screen player's own town's entrance, E24
    /// M7 T8, R3-3): its lower bar not the screen player's.
    pub visitor_ally: bool,
}

impl TownShown {
    /// Its buildings.
    #[must_use]
    pub fn buildings(&self) -> Buildings<'_> {
        Buildings {
            standing: &self.standing,
            every_built: &self.every_built,
        }
    }

    /// These facts as the screen shows them after a build (E24 M7 T4c2) over the facts `before`
    /// it showed: the panel's picture `before`'s (`town_screen_refresh` leaves it as the load drew
    /// it), the town list `before`'s (its order, its top, the other towns' pictures: the screen's
    /// own) with the town's own slot its new picture (`town_screen_list_update`: the day's mark).
    pub fn keep_panel(&mut self, before: &Self) {
        let own = self
            .panel
            .place
            .and_then(|p| self.panel.frames.get(p))
            .copied();
        let panel = &mut self.panel;
        panel.picture = before.panel.picture;
        panel.frames.clone_from(&before.panel.frames);
        (panel.top, panel.place) = (before.panel.top, before.panel.place);
        if let (Some(frame), Some(slot)) = (own, panel.place.and_then(|p| panel.frames.get_mut(p)))
        {
            *slot = frame;
        }
        (self.place, self.top) = (before.place, before.top);
    }

    /// These facts with the bars `before` showed (E24 M7 T7c1, design-m7 §7.59, *provisional*: the
    /// replay host's after a build, which moves no hero and no creature): the garrison hero and
    /// the visitor, their portraits and the bars' armies. The replay's engine game, whose facts
    /// follow a build there, holds no hero the harness wrote into the town (a garrison hero).
    pub fn keep_bars(&mut self, before: &Self) {
        self.upper.clone_from(&before.upper);
        self.lower.clone_from(&before.lower);
        self.garrison_hero.clone_from(&before.garrison_hero);
        self.visitor.clone_from(&before.visitor);
        self.panel.garrison.clone_from(&before.panel.garrison);
        self.panel.visitor.clone_from(&before.panel.visitor);
    }

    /// The hover's facts of the town, the screen player's towns named `towns`.
    #[must_use]
    pub fn hover<'a>(&'a self, towns: &'a [String]) -> hover::Facts<'a> {
        hover::Facts {
            faction: self.faction,
            standing: &self.standing,
            cells: &self.cells,
            towns,
            top: self.top,
            garrison: Side {
                hero: self.garrison_hero.as_deref(),
                army: Some(&self.upper),
            },
            visitor: Side {
                hero: self.visitor.as_deref(),
                army: self.lower.as_deref(),
            },
            creatures: &self.creatures,
            portal: self.panel.portal,
            ally: self.ally,
            visitor_ally: self.visitor_ally,
        }
    }
}
