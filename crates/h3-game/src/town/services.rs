//! The services the legal listing offers at a town (E09 T59a, the town epic's design note §110,
//! §111, §115): its war machines' purchases (TWN-SMT-001, `town::smith`) and its boat
//! (TWN-SHY-001, `town::boat`), since E09 T59b1 its University's openings (TWN-UNI-001,
//! `town::university`), since E09 T59b2 its Transformer's transformations (TWN-TRF-001,
//! `town::transform`), since E09 T70 its upgrades (TWN-UPG-001, `town::upgrade`), as `apply`
//! accepts them, asked of the town part at once ([`h3_towns::service_offers`],
//! [`h3_towns::town_upgrades`]).

use h3_adventure::HeroOnMap;
use h3_content::CreatureTypeId;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_towns::{BuildingSet, Town, TownArmy, TownCommand, TownUpgrades};

use super::market::hero_of;
use super::smith::receives;
use super::transform::changing;
use super::university::sells;
use super::upgrade::{specialty_upgrading, upgrading};
use crate::{GameRuleset, GameState};

/// What [`crate::legal_commands`] lists of the services at `player`'s own `town`, its record
/// `record` (the listing's; none for a town the store lacks, which lists none), in `player`'s turn
/// without a decision (TWN-SMT-001, TWN-SHY-001; E09
/// T59a, design §115): the war machines' purchases `town::smith::buy` accepts (each standing seller
/// of [`h3_towns::service_offers`], in the record's order, whose machine the town's hero, the
/// market window's, would receive and whose price `player`'s treasury holds) and whether
/// `town::boat::build` accepts its boat (a standing Shipyard, the price in the treasury, the spot
/// free); since E09 T59b1 the University's openings `town::university::open` accepts for the
/// town's visitor and its garrison hero, `player`'s, each where its University sells a slot open
/// for the hero at a price the treasury holds (`town::university::sells`); since E09 T59b2 the
/// transformations `town::transform::transform` accepts at a standing Transformer, each stack
/// that changes ([`changing`]) of `player`'s visitor's army, then of the upper bar's; since E09
/// T70 the upgrades `town::upgrade::upgrade` accepts, each stack the town upgrades at a price the
/// treasury holds ([`upgrading`]) of `player`'s visitor's army, then of the upper bar's, and since
/// E09 T92d each stack of a hero's army its specialty upgrades into another target at a price
/// held ([`specialty_upgrading`]), in the same order. `visitor` and
/// `garrison` are the heroes the listing found (the hero on the town's entrance, any player's, and
/// its garrison hero). The cheapest test first: a hero there, the town's spot, a record with a
/// Transformer or an upgraded dwelling ever built ([`h3_towns::serves_garrison`]: its garrison
/// needs no hero), then the town part's
/// offers (its derived roles), then the heroes and the treasury, then the walk over the heroes on
/// the map for the spot (`bench-check`'s `legal-towns-36`: the town part asked of every owned
/// town cost +2.4 % on `master`'s games). Since E10 T3c2 at an ally's visit too (`visit`,
/// `town::offer::legal_builds`' allies' towns; E10's design note §7): the same services with the
/// visitor alone as the buyer, the student and the army transformed or upgraded (never the ally's
/// garrison hero nor its upper bar), the boat `player`'s.
// rule: TWN-SMT-001, TWN-SHY-001, TWN-UNI-001, TWN-TRF-001, TWN-UPG-001
pub(crate) fn listed<'a>(
    state: &GameState,
    rules: &'a GameRuleset,
    (town, player, record, visit): (TownId, PlayerId, Option<&Town>, bool),
    heroes: (Option<&HeroOnMap>, Option<&HeroOnMap>),
) -> Services<'a> {
    let offered =
        record.and_then(|record| offered(state, rules, (town, player, record, visit), heroes));
    Services { town, offered }
}

/// [`listed`]'s answers: the purchases' buildings, the boat, the University's students (the
/// visitor's opening, then the garrison hero's), the transformations' slots and since E09 T70 the
/// upgrades' (E09 T70: bits by army and slot, the visitor's army's first, so that the listing's
/// chain of a town carries little, `bench-check`'s `legal-towns-36`).
#[derive(Debug, Clone, Copy)]
struct Offered<'a> {
    machines: BuildingSet,
    boat: bool,
    students: [Option<HeroId>; 2],
    /// A bit per army and slot ([`army_slot`]): the visitor's slot `s` at bit `s`, the upper
    /// bar's at `8 + s`.
    transforms: u16,
    /// Four bits per army and slot, as `transforms`' bit `b` at bits `4b` to `4b + 3`: the
    /// upgraded stack's line's place in the town's record plus one, 0 for none.
    upgrades: u64,
    /// What the town upgrades: a line's target ([`TownUpgrades::line_target`], E09 T91d2: the
    /// line's highest ever-built step) is an upgrade's (where `upgrades` names one).
    targets: TownUpgrades<'a>,
    /// A bit per army and slot, as `transforms`: the army's hero's specialty upgrades the stack
    /// into `specialty_targets`' (E09 T92d, HER-ADV-010).
    specialties: u16,
    /// The specialty's target of the visitor's hero, then of the garrison hero.
    specialty_targets: [Option<CreatureTypeId>; 2],
}

impl Offered<'_> {
    /// Whether it offers nothing more.
    fn is_empty(&self) -> bool {
        self.machines.is_empty()
            && !self.boat
            && self.students == [None; 2]
            && self.transforms == 0
            && self.upgrades == 0
            && self.specialties == 0
    }
}

/// [`listed`]'s answers of a town the store holds, none where it offers nothing: neither a hero
/// stands there, nor the town has a spot, nor a service may name its garrison
/// ([`h3_towns::serves_garrison`]: a Transformer, an upgraded dwelling), or nothing passes.
fn offered<'a>(
    state: &GameState,
    rules: &'a GameRuleset,
    (town, player, record, visit): (TownId, PlayerId, &Town, bool),
    (visitor, garrison): (Option<&HeroOnMap>, Option<&HeroOnMap>),
) -> Option<Offered<'a>> {
    // Machines and the University need a hero in the town; a boat needs a spot: a town without
    // one stands no Shipyard (TWN-SET-011), and its boat would be refused (`BoatSpotTaken`).
    // Neither: the town part is not asked (most towns of a listing).
    // A transformation needs no hero: the town's garrison's (TWN-TRF-001); nor an upgrade
    // (TWN-UPG-001).
    let (core, part) = (rules.core(), rules.towns());
    let spot = state.adventure().map().town_boat_spot(town);
    if visitor.is_none()
        && garrison.is_none()
        && spot.is_none()
        && !h3_towns::serves_garrison(record, part)
    {
        return None;
    }
    let offers = h3_towns::service_offers(record, part);
    // E10 T3c2: at an ally's visit its garrison hero serves nothing.
    let garrison = garrison.filter(|_| !visit);
    let machines = if offers.machines.is_empty() {
        BuildingSet::EMPTY
    } else {
        let heroes = [visitor, garrison].map(|on| on.map(|on| (on.id, on.owner)));
        let buyer = hero_of(rules, player, heroes).and_then(|hero| state.hero(hero));
        buyer.map_or(BuildingSet::EMPTY, |details| {
            offers
                .machines
                .iter()
                .filter(|&building| {
                    h3_towns::check_war_machine(record, part, core, building).is_ok_and(|sale| {
                        state.can_pay(player, sale.price) && receives(details, core, sale.artifact)
                    })
                })
                .fold(BuildingSet::EMPTY, BuildingSet::with)
        })
    };
    let boat = offers.boat.is_some_and(|sale| {
        state.can_pay(player, sale.price) && state.adventure().free_town_boat_spot(town).is_some()
    });
    // The University's students: the town's visitor and garrison hero, each `player`'s.
    let students = offers.university.map_or([None; 2], |sale| {
        [visitor, garrison].map(|on| {
            on.filter(|on| on.owner == player)
                .map(|on| on.id)
                .filter(|&hero| sells(state, rules, (player, hero), sale))
        })
    });
    // The armies a transformation or an upgrade names: `player`'s visitor's, then the upper
    // bar's (E10 T3c2: never an ally's upper bar at its visit).
    let armies = || {
        let visiting = visitor
            .filter(|on| on.owner == player)
            .map(|on| &on.army[..]);
        let upper = (!visit)
            .then(|| garrison.map_or_else(|| state.adventure().upper_bar(town), |on| &on.army[..]));
        [visiting, upper]
    };
    // The transformations (TWN-TRF-001).
    let transforms = offers.transformer.map_or(0, |sale| {
        let [visiting, upper] = armies().map(|army| army.map_or(0, |a| changing(a, sale)));
        u16::from(visiting) | u16::from(upper) << 8
    });
    // E09 T70: the upgrades (TWN-UPG-001), at the price `player`'s treasury holds.
    let read = || (offers.upgrades, core, state.treasury(player).unwrap_or(&[]));
    let upgrades = if offers.upgrades.is_empty() {
        0
    } else {
        let read = read();
        let [visiting, upper] = armies().map(|army| army.map_or(0, |a| upgrading(a, read)));
        u64::from(visiting) | u64::from(upper) << 32
    };
    // E09 T92d: a hero's specialty's (HER-ADV-010), whatever the town upgrades: `player`'s
    // visitor's army, then the garrison hero's (never at an ally's visit); most heroes have none,
    // and their armies are not walked.
    let specialty = |on: Option<&HeroOnMap>| {
        let on = on?;
        let effect = state
            .hero(on.id)
            .and_then(|details| h3_heroes::upgrade_specialty(details, core))?;
        Some(specialty_upgrading(&on.army, effect, read()))
    };
    let visiting = specialty(visitor.filter(|on| on.owner == player)).unwrap_or_default();
    let upper = specialty(garrison).unwrap_or_default();
    let specialties = u16::from(visiting.0) | u16::from(upper.0) << 8;
    let offered = Offered {
        machines,
        boat,
        students,
        transforms,
        upgrades,
        targets: offers.upgrades,
        specialties,
        specialty_targets: [visiting.1, upper.1],
    };
    (!offered.is_empty()).then_some(offered)
}

/// The services [`listed`] lists at a town, as town commands: each war machine's purchase in the
/// record's order, then the boat (E09 T59a), then the University's openings, the visitor's first
/// (E09 T59b1), then the transformations, the visitor's army's in slot order, then the upper
/// bar's (E09 T59b2), then the upgrades in the same order (E09 T70), then the heroes' specialties'
/// upgrades in the same order (E09 T92d). One small iterator, so that
/// the listing's chain of a town carries little (`bench-check`'s `legal-towns-36`); none for a
/// town that offers nothing, which ends at once.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Services<'a> {
    town: TownId,
    offered: Option<Offered<'a>>,
}

impl Iterator for Services<'_> {
    type Item = TownCommand;

    fn next(&mut self) -> Option<TownCommand> {
        let town = self.town;
        let command = self
            .offered
            .as_mut()
            .and_then(|offered| take_command(offered, town));
        // Nothing left: later calls end at once.
        if command.is_none() {
            self.offered = None;
        }
        command
    }

    /// The listing folds its chain (`legal_commands`): a town that offers nothing, most of them,
    /// ends here without a call to [`Self::next`] (`bench-check`'s `legal-towns-36`).
    #[inline]
    fn fold<B, F>(mut self, init: B, mut f: F) -> B
    where
        F: FnMut(B, TownCommand) -> B,
    {
        let mut acc = init;
        while self.offered.is_some()
            && let Some(command) = self.next()
        {
            acc = f(acc, command);
        }
        acc
    }
}

/// The next command of `offered` at `town`, taken out of it ([`Services`]' order); none when it
/// offers nothing more.
fn take_command(offered: &mut Offered<'_>, town: TownId) -> Option<TownCommand> {
    if let Some(building) = offered.machines.iter().next() {
        offered.machines = offered
            .machines
            .difference(BuildingSet::EMPTY.with(building));
        return Some(TownCommand::BuyWarMachine { town, building });
    }
    // The boat once, after the machines.
    if core::mem::take(&mut offered.boat) {
        return Some(TownCommand::BuildBoat { town });
    }
    // Each student once, the visitor first.
    if let Some(hero) = offered.students.iter_mut().find_map(Option::take) {
        return Some(TownCommand::University { town, hero });
    }
    // Each changing slot once, the visitor's army first, in slot order.
    if offered.transforms != 0 {
        let bit = offered.transforms.trailing_zeros();
        offered.transforms &= offered.transforms - 1;
        let (army, slot) = army_slot(bit);
        return Some(TownCommand::Transform { town, army, slot });
    }
    // Each upgraded slot once, in the same order, with its line's target (E09 T70, T91d2).
    if offered.upgrades != 0 {
        let bit = offered.upgrades.trailing_zeros() / 4;
        let line = (offered.upgrades >> (bit * 4)) & 0xF;
        offered.upgrades &= !(0xF << (bit * 4));
        let (army, slot) = army_slot(bit);
        let at = u8::try_from(line - 1).unwrap_or(u8::MAX);
        let target = (offered.targets.line_target(at)).unwrap_or(CreatureTypeId::from_raw(0));
        return Some(TownCommand::Upgrade {
            town,
            army,
            slot,
            target,
        });
    }
    // Each slot a hero's specialty upgrades once, in the same order, with its hero's target (E09
    // T92d).
    if offered.specialties != 0 {
        let bit = offered.specialties.trailing_zeros();
        offered.specialties &= offered.specialties - 1;
        let (army, slot) = army_slot(bit);
        let hero = usize::from(army == TownArmy::Garrison);
        let target = offered.specialty_targets.get(hero).copied().flatten();
        return Some(TownCommand::Upgrade {
            town,
            army,
            slot,
            target: target.unwrap_or(CreatureTypeId::from_raw(0)),
        });
    }
    None
}

/// The army and slot of bit `bit` of [`Offered`]'s masks: the visitor's slots, then the upper
/// bar's.
fn army_slot(bit: u32) -> (TownArmy, u8) {
    let army = if bit < 8 {
        TownArmy::Visitor
    } else {
        TownArmy::Garrison
    };
    // Below 16: a `u16`'s bit, or a `u64`'s nibble.
    (army, u8::try_from(bit % 8).unwrap_or(u8::MAX))
}
