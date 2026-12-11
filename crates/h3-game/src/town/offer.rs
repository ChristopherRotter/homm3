//! The hall's offer and the legal builds (E09 T18b2b, the town epic's design note §29), since E09
//! T27 with the legal recruitments (design §49), since E09 T38a2 the hires (§64): what a town's owner may build now, as [`crate::legal_commands`] lists it ([`legal_builds`]) and as a
//! client's hall shows it ([`GameState::town_offer`]). Both read the hall's tests
//! ([`h3_towns::buildable`], [`h3_towns::possible`]) with whether the owner holds another town
//! with a standing Capitol ([`holds_capitol`]), and the owner's treasury; the command's own checks
//! are `town::command`'s, so a listed build is one `apply` accepts.

use h3_contracts::{PlayerId, TownId};
use h3_towns::{BuildingSet, TownCommand};

use super::{grail, holds_capitol};
use crate::command::GameCommand;
use crate::{GameRuleset, GameState};

/// A town's hall as its owner sees it (E09 T18b2b, design §29, the agent's call), each set over
/// the town's faction's record (`h3_towns::TownRecord`), each holding the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownOffer {
    /// The buildings it may still build some day, ever built or not ([`h3_towns::possible`]: the
    /// hall's "not now" against "never").
    pub possible: BuildingSet,
    /// The buildings the hall offers now ([`h3_towns::buildable`]): none while the town was built
    /// in today (TWN-BLD-004).
    pub buildable: BuildingSet,
    /// Those of `buildable` whose price the owner's treasury holds now (GAM-RES-001): the builds
    /// [`crate::legal_commands`] lists for the town.
    pub payable: BuildingSet,
}

impl GameState {
    /// The hall of `town` as `player` sees it (E09 T18b2b, design §29): `None` unless `player`
    /// owns the town (the adventure's owner of its object; the owner's buildings are its own to
    /// see, TWN-VEW-004). In its turn or not, as the original's town list opens the hall at any
    /// time (survey `E09-construction.md` §1.1); a build is still `apply`'s to accept. Since E09
    /// T83a its Grail's building while the town's hero carries the Grail (TWN-GRB-001, design
    /// §153: [`super::grail::town_carrier`]), free and offered on a day the town was built in.
    // rule: TWN-BLD-002, TWN-BLD-003, TWN-BLD-004, TWN-GRB-001
    pub fn town_offer(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        town: TownId,
    ) -> Option<TownOffer> {
        let adventure = self.adventure();
        let owner = adventure
            .map()
            .town_object(town)
            .and_then(|index| adventure.owner(index));
        let record = self.towns().get(town).filter(|_| owner == Some(player))?;
        let part = rules.towns();
        let holds = holds_capitol(adventure, self.towns(), part, player, town);
        // rule: TWN-GRB-001
        let grail = grail::town_carrier(self, rules.core(), town, player).is_some();
        let buildable = h3_towns::buildable(record, part, holds, grail);
        Some(TownOffer {
            possible: h3_towns::possible(record, part, holds),
            buildable,
            payable: payable(self, rules, player, town, buildable),
        })
    }
}

/// The town commands `player` may give now, for [`crate::legal_commands`] in `player`'s turn
/// without a decision: for each town it owns, in `TownId` order (the static map's towns in object
/// order), each building of the hall's offer whose price its treasury holds, in the record's order
/// (E09 T18b2b, design §29; TWN-BLD-001), then since E09 T27 a recruitment at each building whose
/// dialog opens ([`h3_towns::recruiting`]: a standing dwelling, horde, or Portal holding a
/// creature), in the record's order (TWN-REC-001, -002; design §49), then since E09 T38a2 a hire
/// of each of the player's two tavern slots that passes, in slot order (TWN-TAV-003; design §64,
/// §76: `hire::legal_hires`), then since E09 T49a2 its opening where it would change something
/// (TWN-GLD-006; design §90), then since E09 T90b its switch where it would teach (TWN-GLD-005;
/// design §168.3: a visitor stands and a hero there would learn), then since E09 T49b a spell
/// book's purchase where it would be accepted (TWN-GLD-007; design §91; all three
/// `guild::offers`), then since E09 T58a2 its market
/// window where it opens and offers a legal answer (TWN-MKT-002; design §104, §115:
/// `market::listed`, the player's count of Marketplaces once a listing), then since E09 T59a each
/// war machine's purchase its town's hero would receive (TWN-SMT-001; design §110, §115, in the
/// record's order) and its boat where its spot is free (TWN-SHY-001; design §111), then since
/// E09 T59b1 its University's opening for its visitor, then its garrison hero, where a slot is
/// open at a price the treasury holds (TWN-UNI-001; design §112; all three `services::listed`),
/// then since E09 T79a the Castle Gate's destinations for its visitor (TWN-CGT-001; design §145;
/// `gate::listed`: its own, with `TWN-QUIRK-29`'s flag on an ally's too), then since E09 T28a the
/// hero moves between its bars `Enter`, `Leave`, `Swap` the adventure accepts (TWN-ROW-002 to
/// -004; `rows::legal_moves`). A town built in today offers no build (TWN-BLD-004) and costs no
/// Capitol test, but since E09 T83a its Grail's building while the town's hero carries the Grail
/// (TWN-GRB-001: the builds' offer reads the town's hero, [`grail::carrier`]); a map without
/// towns walks nothing. Since E10 T3c2, after its own towns, the market's window and the services
/// at each ally's town its hero visits ([`visits`]).
// rule: TWN-BLD-001, TWN-BLD-004, TWN-REC-001, TWN-REC-002, TWN-ROW-002, TWN-ROW-003, TWN-ROW-004
// rule: TWN-TAV-003, TWN-GLD-006, TWN-GLD-007, TWN-MKT-002, TWN-SMT-001, TWN-SHY-001
// rule: TWN-CGT-001, TWN-GRB-001, TWN-GLD-005
pub(crate) fn legal_builds<'a>(
    state: &'a GameState,
    rules: &'a GameRuleset,
    player: PlayerId,
) -> impl Iterator<Item = GameCommand> + 'a {
    let adventure = state.adventure();
    let map = adventure.map();
    let part = rules.towns();
    let core = rules.core();
    // E09 T83b: `TWN-QUIRK-36`'s flag, once a listing (TWN-GRB-001).
    let any_visitor = grail::any_visitor(core);
    // E09 T38a2: the hires' player-wide tests, once a listing.
    let hiring = super::hire::hire_slots(state, rules, player);
    // E09 T58a2: the player's count of Marketplaces, at the first window that opens.
    let mut counted = None;
    map.towns()
        .iter()
        .filter(move |&&index| adventure.owner(index) == Some(player))
        .filter_map(move |&index| map.town_id(index))
        .flat_map(move |town| {
            let record = state.towns().get(town);
            // E09 T49a2: the hero on its entrance found once, for the hires, the opening and the
            // moves (`bench-check`'s `legal-towns-36`); since E09 T83a for the Grail's building.
            let entrance = adventure.town_entrance_hero(town);
            let on_entrance = entrance
                .and_then(|(_, at)| at)
                .map(|at| &adventure.heroes()[at]);
            let garrison = adventure.town_hero(town);
            // rule: TWN-GRB-001
            let heroes = (on_entrance, garrison);
            let grail = || grail::carrier(state, core, heroes, (player, any_visitor)).is_some();
            let buildable = record.map_or(BuildingSet::EMPTY, |record| {
                let grail = grail();
                if record.built_today() && !grail {
                    return BuildingSet::EMPTY;
                }
                let holds = holds_capitol(adventure, state.towns(), part, player, town);
                h3_towns::buildable(record, part, holds, grail)
            });
            let recruiting = record.map_or(BuildingSet::EMPTY, |record| {
                h3_towns::recruiting(record, part)
            });
            let builds = payable(state, rules, player, town, buildable)
                .iter()
                .map(move |building| GameCommand::Town(TownCommand::Build { town, building }));
            let recruits = recruiting
                .iter()
                .map(move |building| GameCommand::Town(TownCommand::Recruit { town, building }));
            let visitor = on_entrance.map(|on| on.id);
            let free = entrance.is_some_and(|(_, at)| at.is_none());
            // E09 T38a2: the hires of its Tavern (TWN-TAV-003).
            let hires = super::hire::legal_hires(state, rules, (town, hiring), free);
            // E09 T49a2: its opening, only where it would change something (TWN-GLD-006); E09
            // T49b: then a spell book's purchase for its hero (TWN-GLD-007). Both asked at once,
            // each carried as a town command (`bench-check`'s `legal-towns-36`: a game command
            // in the chain's state is copied with it).
            let heroes = (visitor, garrison.map(|on| on.id));
            let (open, switch, book) = super::guild::offers(state, rules, (town, player), heroes);
            let open = open.then_some(TownCommand::Open { town });
            // E09 T90b: then its switch where it would teach (TWN-GLD-005, design §168.3).
            let switch = switch.then_some(TownCommand::Switch { town });
            let book = book.then_some(TownCommand::BuySpellBook { town });
            // E09 T58a2: its market window (TWN-MKT-002), its heroes as `market::open` reads
            // them.
            let at = (on_entrance, garrison);
            let market =
                super::market::listed(state, rules, (town, player, false), at, &mut counted)
                    .then_some(TownCommand::Market { town });
            // E09 T59a: its war machines (TWN-SMT-001), then its boat (TWN-SHY-001), since E09
            // T59b1 its University's openings (TWN-UNI-001), asked at once of the town's record
            // (`bench-check`'s `legal-towns-36`).
            let services = super::services::listed(state, rules, (town, player, record, false), at);
            // E09 T79a: the Castle Gate's destinations for its visitor (TWN-CGT-001).
            let gate = super::gate::listed(state, rules, (town, player, record), on_entrance);
            let guild = open
                .into_iter()
                .chain(switch)
                .chain(book)
                .chain(market)
                .chain(services)
                .chain(gate)
                .map(GameCommand::Town);
            // E09 T28a: the hero moves between the town's bars (TWN-ROW-002 to -004).
            let moves = super::rows::legal_moves(state, rules, player, (town, entrance));
            builds
                .chain(recruits)
                .chain(hires)
                .chain(guild)
                .chain(moves)
        })
        .chain(visits(state, rules, player))
}

/// The town commands `player` may give at its allies' towns its heroes visit (E10 T3c2, E10's
/// design note §7; [`super::command::access`]'s ally's visit), for [`legal_builds`] after its own
/// towns' (*agent's call*: an own town's order kept), in `TownId` order: the market's window where
/// it opens and offers a legal answer (TWN-MKT-002, `market::listed` with the visit), then the
/// services `apply` accepts there, in an own town's order (TWN-SMT-001, TWN-SHY-001, TWN-UNI-001,
/// TWN-TRF-001; `services::listed` with the visit: the visitor alone served), then since E09 T79a
/// the ally's Castle Gate's destinations for the visitor (TWN-CGT-001: `player`'s own towns,
/// `gate::listed`). Nothing in a game where no player has an ally.
// rule: TWN-MKT-002, TWN-SMT-001, TWN-SHY-001, TWN-UNI-001, TWN-TRF-001, TWN-CGT-001
fn visits<'a>(
    state: &'a GameState,
    rules: &'a GameRuleset,
    player: PlayerId,
) -> impl Iterator<Item = GameCommand> + 'a {
    let adventure = state.adventure();
    let map = adventure.map();
    let allies = adventure.has_allies();
    let mut counted = None;
    map.towns()
        .iter()
        .zip((0..=u16::MAX).map(TownId::new))
        .filter(move |_| allies)
        .filter_map(move |(&index, town)| {
            let owner = adventure.owner(index);
            let visitor = super::command::ally_visitor(adventure, town, (owner, player))?;
            let at = (adventure.hero(visitor), adventure.town_hero(town));
            let market =
                super::market::listed(state, rules, (town, player, true), at, &mut counted)
                    .then_some(TownCommand::Market { town });
            let record = state.towns().get(town);
            let services = super::services::listed(state, rules, (town, player, record, true), at);
            // E09 T79a: the ally's Castle Gate for `player`'s visitor (TWN-CGT-001).
            let gate = super::gate::listed(state, rules, (town, player, record), at.0);
            Some(
                market
                    .into_iter()
                    .chain(services)
                    .chain(gate)
                    .map(GameCommand::Town),
            )
        })
        .flatten()
}

/// The buildings of `buildable` (a set over `town`'s faction's record) whose price `player`'s
/// treasury holds (GAM-RES-001; the part's `Building.txt` costs, TWN-BLD-006); a Grail's building
/// costs nothing (TWN-GRB-001: [`h3_towns::check_build`]'s price).
fn payable(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    town: TownId,
    buildable: BuildingSet,
) -> BuildingSet {
    let record = state
        .towns()
        .get(town)
        .and_then(|town| rules.towns().town(town.faction()));
    buildable
        .iter()
        .filter(|&id| {
            record
                .and_then(|record| record.building(id))
                .is_some_and(|building| {
                    building.roles.grail || state.can_pay(player, &building.cost)
                })
        })
        .fold(BuildingSet::EMPTY, BuildingSet::with)
}
