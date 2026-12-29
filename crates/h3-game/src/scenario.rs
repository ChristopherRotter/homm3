//! What the original's in-play scenario information shows every player beside the map's header and
//! the players' public facts (E24 L8, `docs/epics/E24-design-last.md` §9.86; `cross-lane`:
//! `scenario_info_players_create` 0x567290, `scenario_victory_text` 0x5139E0, `scenario_loss_text`
//! 0x513800): each player's faction and first hero as the game was begun, and what the special
//! conditions' texts name. A projection asked for the window alone: a player's observation keeps
//! another's faction to itself ([`crate::PlayerView::faction`]).

use alloc::string::String;
use alloc::vec::Vec;

use h3_adventure::Pos;
use h3_content::{CreatureTypeId, FactionId, HeroTypeId};
use h3_contracts::{FortLevel, HeroId, PlayerId, TownId};

use crate::conditions::{Goal, Loss, Victory};
use crate::{GameRuleset, GameState};

/// The scenario information's facts ([`scenario`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScenarioView {
    /// The game's difficulty (0 easy to 4 impossible).
    pub difficulty: u8,
    /// Each player as the game was begun, in the setup's order.
    pub players: Vec<BegunView>,
    /// The town the special victory names, if it names one.
    pub victory_town: Option<NamedTown>,
    /// The town the special loss names, if it does.
    pub loss_town: Option<NamedTown>,
    /// The hero the special victory names, if it does: whose own name its text gives, whoever has
    /// met it.
    pub victory_hero: Option<HeroId>,
    /// The hero the special loss names, if it does.
    pub loss_hero: Option<HeroId>,
    /// The monster the special victory names, if it does.
    pub monster: Option<NamedMonster>,
}

/// A player as the game was begun.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BegunView {
    /// Its faction, a Random choice drawn (the original's game +0x1F6B0); none for a player
    /// without one.
    pub faction: Option<FactionId>,
    /// Its first hero (the original's +0x1F844) and that hero's type, whatever became of it since;
    /// none for a player that began without a hero.
    pub hero: Option<(HeroId, HeroTypeId)>,
}

/// A town a condition's text names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedTown {
    /// The town.
    pub town: TownId,
    /// Its name.
    pub name: String,
    /// The listed name's place, for a client that names it from its own catalogue.
    pub listed: Option<(FactionId, u8)>,
    /// It has a Fort, a Citadel or a Castle now: the original calls it a castle, else a town.
    pub fortified: bool,
}

/// A monster a condition's text names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedMonster {
    /// Its creature, a random one as drawn.
    pub creature: CreatureTypeId,
    /// Where it stands, by the original's list of directions (`direction_names` 0x6A5C48: north,
    /// then clockwise, 8 the middle; [`direction`]). Never its tile.
    pub direction: u8,
    /// It stands underground.
    pub underground: bool,
}

/// The scenario information's facts of `state` (E24 L8): the same for every player, as the original
/// shows them to every player. A pure function of the state: no stream draws and nothing changes.
// rule: GAM-SCN-001
pub fn scenario(state: &GameState, rules: &GameRuleset) -> ScenarioView {
    let players = (0..=u8::MAX).map(PlayerId::new);
    let begun = |player: PlayerId| BegunView {
        faction: state
            .player_tavern(player)
            .and_then(|tavern| tavern.faction),
        hero: state.first_hero(player),
    };
    let goal = match state.victory() {
        Victory::Standard => None,
        Victory::Special { goal, .. } => Some(goal),
    };
    let victory_town = match goal {
        Some(Goal::Upgrade { town, .. } | Goal::Capture(town) | Goal::Transport { town, .. }) => {
            Some(town)
        }
        Some(Goal::Grail { town }) => town,
        _ => None,
    };
    let victory_hero = match goal {
        Some(Goal::Hero(hero)) => hero,
        _ => None,
    };
    let (loss_town, loss_hero) = match state.loss() {
        Loss::Town(town) => (Some(town), None),
        Loss::Hero(hero) => (None, hero),
        _ => (None, None),
    };
    let map = state.adventure().map();
    let monster = match goal {
        Some(Goal::Monster(monster)) => monster,
        _ => None,
    };
    let named_monster = monster
        .and_then(|index| {
            map.objects()
                .get(usize::try_from(index).unwrap_or(usize::MAX))
        })
        .and_then(|object| {
            object.monster.as_ref().map(|monster| NamedMonster {
                creature: monster.creature,
                direction: direction(object.anchor, map.width()),
                underground: object.anchor.level != 0,
            })
        });
    ScenarioView {
        difficulty: state.adventure().difficulty(),
        players: players.take(state.players()).map(begun).collect(),
        victory_town: victory_town.and_then(|town| named_town(state, rules, town)),
        loss_town: loss_town.and_then(|town| named_town(state, rules, town)),
        victory_hero,
        loss_hero,
        monster: named_monster,
    }
}

/// `town` as a condition's text names it.
fn named_town(state: &GameState, rules: &GameRuleset, town: TownId) -> Option<NamedTown> {
    let part = rules.towns();
    let towns = state.towns();
    towns
        .town_static(town)
        .zip(towns.get(town))
        .map(|(fixed, record)| NamedTown {
            town,
            name: fixed.name.text(part).into(),
            listed: fixed.name.listed(),
            fortified: h3_towns::fort_level(record, part) != FortLevel::None,
        })
}

/// Where `tile` lies on a map of `side` tiles, by the original's thirds (0x513CF8 to 0x513E0B: 0.33
/// and 0.66 of the side, no tile of a shipped size on either border): the west column's north 7,
/// south 5, else 6, the east one's north 1, south 3, else 2, and 8, the middle, for all of the
/// middle column (never north nor south: the original's own words, kept).
pub(crate) fn direction(tile: Pos, side: u16) -> u8 {
    let (x, y) = (100 * u32::from(tile.x), 100 * u32::from(tile.y));
    let (first, second) = (33 * u32::from(side), 66 * u32::from(side));
    let (west, east) = (x < first, x > second);
    let (north, south) = (y < first, y > second);
    match (west, east) {
        (true, _) if north => 7,
        (true, _) if south => 5,
        (true, _) => 6,
        (_, true) if north => 1,
        (_, true) if south => 3,
        (_, true) => 2,
        _ => 8,
    }
}
