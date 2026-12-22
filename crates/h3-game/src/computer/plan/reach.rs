//! The hero's search and what it reaches (E31 T2i; survey §1.9, §1.11): its mode-4 jumps as
//! `pathfinder_run` 0x56B440 sets them (CPU-PLN-007), the search itself with the danger map and
//! the fight answers (`ai_hero_reach_claims` 0x42F570), its colleagues' claims (CPU-PLN-002) and
//! the candidates (`ai_hero_candidates` 0x42EDD0, CPU-PLN-003) with the claimed classes
//! (`ai_class_tables_init` 0x428070).

use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;

use core::cell::OnceCell;

use h3_adventure::search::{GatePurse, GateTown};
use h3_adventure::{
    AdventureSpell, ComputerSearch, HeroOnMap, MarketScreen, MonolithWay, ObjectKind, Passage, Pos,
    SearchAsks, SearchFog, SearchJumps, SearchMode, SearchStart, SearchWindow,
};
use h3_content::SpellId;
use h3_contracts::{HeroId, TownId};
use h3_heroes::{ArtifactInstance, SchoolRaise};

use super::super::artifacts;
use super::super::conditions::{self, MUST};
use super::super::fight::{self, Fighter};
use super::super::left::Left;
use super::super::memory::{Plans, points};
use super::super::objects::{self, Asking, At, Class};
use super::super::quests;
use super::super::towns::GRAIL;
use super::super::walk;
use super::danger::Danger;
use super::gates::Gates;
use super::ways;
use super::{Candidate, Planner, entrance};
use crate::conditions::Goal;
use crate::{GameRuleset, GameState};

/// The eight steps clockwise from up (`step_directions` 0x678150: (dx, dy) and two bytes each).
pub(super) const STEPS: [(i8, i8); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// The tile whose exploring a hero's walk to the explored tile `pos` reveals, under the fair
/// variant's fog `fog` (`SearchFog::Human`; CPU-TRN-007), whose searches never reach an unexplored
/// tile; none where it uncovers nothing, and none under the computer's fog, whose searches step
/// onto the unexplored tile itself. `hero`'s patrol (GAM-HER-007) holds for that tile as for any
/// destination of the original's (CPU-PLN-003), not for `pos` alone:
///
/// - `pos` no entrance: the first of its eight neighbours the player has not explored and sees open,
///   as the fog's edge shows it (`GameState::world` keeps the ground and the objects beside an
///   explored tile): not blocked or an entrance, of water from water and of land from land,
///   inside the patrol;
/// - `pos` a teleporter that leads nowhere the player knows ([`blind`]): `pos` itself, unless a
///   visit this week (`left`) led nowhere; never for a patrolling hero, whom it takes who knows where.
// rule: CPU-TRN-007
pub(in crate::computer) fn frontier(
    state: &GameState,
    rules: &GameRuleset,
    (hero, fog, left): (&HeroOnMap, SearchFog, &Left),
    pos: Pos,
) -> Option<Pos> {
    let (adventure, player) = (state.adventure(), hero.owner);
    if fog != SearchFog::Human || !adventure.is_explored(player, pos) {
        return None;
    }
    let patrol = adventure.patrol(hero.id);
    let at = objects::at(state, rules, pos);
    if entrance(at.as_ref()) {
        return at
            .filter(|at| patrol.is_none() && blind(state, at, pos) && left.at(pos).is_none())
            .map(|_| pos);
    }
    let sailed = water(state, rules, pos);
    let mut beside = STEPS.iter().filter_map(|&(dx, dy)| {
        let x = pos.x.checked_add_signed(dx.into())?;
        let y = pos.y.checked_add_signed(dy.into())?;
        Some(Pos::new(x, y, pos.level))
    });
    beside.find(|&at| {
        !adventure.is_explored(player, at)
            && patrol.is_none_or(|patrol| patrol.allows(hero.pos.level, at))
            && adventure.map().tile(at).is_some_and(|tile| {
                (!tile.blocked || tile.visitable)
                    && match rules.adventure().passage(tile.terrain) {
                        Some(Passage::Land(_)) => !sailed,
                        Some(Passage::Water(_)) => sailed,
                        Some(Passage::Impassable) | None => false,
                    }
            })
    })
}

/// Whether what stands at `pos`, `at`, is a teleporter with no exit on the player's world (a
/// Subterranean Gate without its pair, a monolith without an exit or another member of its
/// channel: `GameState::world` keeps only those the player saw): a player who walks into it finds
/// out where it leads. A Whirlpool is not one: it takes half a stack.
fn blind(state: &GameState, at: &At<'_>, pos: Pos) -> bool {
    let At::Object { kind, .. } = at else {
        return false;
    };
    let channels = state.adventure().map().channels();
    match **kind {
        ObjectKind::SubterraneanGate => channels.gate_pair(pos).is_none(),
        ObjectKind::Monolith { channel, way } => match way {
            MonolithWay::Entrance => channels.exits(channel).is_empty(),
            MonolithWay::TwoWay => channels.two_way(channel).iter().all(|&tile| tile == pos),
            MonolithWay::Exit => false,
        },
        _ => false,
    }
}

/// What the mana must hold beyond a jump's cost (0x56B539, 0x56B68E, 0x56B6E9: 20).
const MANA_MARGIN: i32 = 20;

/// A Dimension Door leg's price (300) and at Expert (200).
const DOOR_PRICES: (u32, u32) = (300, 200);

/// The levels a jump's spell is cast at: Expert (3), the level of Angel Wings and the Boots of
/// Levitation (0x56B4B8), and from which Summon Boat makes a boat (Advanced, 2: 0x4E5686).
const EXPERT: u8 = 3;
const ADVANCED: u8 = 2;

/// The places a colleague's search reached, each with its cost.
pub(in crate::computer) type Reach = Rc<[(Pos, u16)]>;

/// A step's price on plain ground, by which a colleague's search is first read around its start
/// ([`Planner::reach_of`]: 100).
const STRIDE: u32 = 100;

/// The value of an unexplored tile while the player owns a town, and under the turn's flag
/// (0x42F16A..0x42F176: 100, 100 000).
const UNEXPLORED: (i32, i32) = (100, 100_000);

/// The classes `ai_claimed_classes` 0x693718 marks: `ai_class_tables_init` 0x428070 writes 1 at
/// the indices 0, 1, 2 … one per entry of `ai_claimed_class_list` 0x660540 (37 entries, its zero
/// at 0x6605D4), so the classes 0 to 36, not the 37 listed (survey §5.5 #1, a slip behind
/// AI-QUIRK-1).
const CLAIMED: u8 = 37;

/// The classes `ai_claimed_class_list` 0x660540 lists, ascending, which the claims apply to
/// without AI-QUIRK-1.
const LISTED: [u8; 37] = [
    5, 6, 9, 10, 12, 13, 16, 22, 24, 29, 37, 39, 42, 48, 53, 54, 55, 57, 58, 59, 60, 62, 63, 79,
    80, 81, 82, 84, 85, 86, 93, 99, 101, 105, 108, 109, 112,
];

/// Whether the claims apply to class `class` (CPU-PLN-002): with the original computer's `slips`
/// (AI-QUIRK-1) the classes below [`CLAIMED`], else the [`LISTED`] ones.
pub(super) fn claimed(class: u8, slips: bool) -> bool {
    if slips {
        class < CLAIMED
    } else {
        LISTED.binary_search(&class).is_ok()
    }
}

/// The points from which one morale and points are the Oasis's (56; 800), else the Fountain of
/// Youth's class (31).
const OASIS_POINTS: u32 = 800;
const YOUTH: u8 = 31;

/// A class past the claimed ones: the original's class of an object the values count as
/// [`Class::Other`] and of no class below 37 nor listed.
const UNCLAIMED: u8 = u8::MAX;

/// The classes of the Dragon Utopia (25), the Ocean Bottle (59) and a Trading Post (99), which
/// one class of the values stands for beside others.
const UTOPIA: u8 = 25;
const BOTTLE: u8 = 59;
const TRADING_POST: u8 = 99;

/// The class of a Sanctuary (80, listed), which the values count as [`Class::Other`] (E12 T8b).
const SANCTUARY: u8 = 80;

/// The original's class (map item +0x1E) of what stands at a tile, as far as the claims tell it
/// apart (the agent's mapping, CPU-PLN-002; change freely): none 0 (no object: 0, a coast's 3, an
/// event's 26, all below 37 and none listed); a hero 34, a boat 8; an object [`Class::number`]
/// of its class (since E12 T26 the Cover of Darkness 15 and the Eye of the Magi 27, below 37 and
/// not listed, and the Hut of the Magi 37, listed), but where one class of the values stands for classes both sides of 37 or of
/// the list ([`LISTED`]): a bank by its battle and search (the Shipwreck 85 on a deck at the
/// coast, the Derelict Ship 24 on a deck, the Crypt 84 searched, the Dragon Utopia 25 by its
/// artifacts, which no creature bank of class 16 gives, else 16), one level's experience by
/// its skill (the Mercenary Camp's Attack 51, else the Marletto Tower's Defense 23), one luck by
/// its ground (the Mermaids on water 52, else the Faerie Ring 28), one morale and points by them
/// (the Oasis's 800 points 56, else the Fountain of Youth 31, the Watering Hole's 110 read as it),
/// a border guard 9, a message that leaves the Ocean Bottle 59 (a sign 91 past 36), a market
/// that trades resources a Trading Post 99 (AB's 221 read as it; the Freelancer's Guild 213 past
/// 36), a Sanctuary 80 (E12 T8b); any other of [`Class::Other`] past 36.
// rule: CPU-PLN-002
pub(in super::super) fn class_number(state: &GameState, rules: &GameRuleset, pos: Pos) -> u8 {
    objects::at(state, rules, pos).map_or(0, |at| number_of(&at, || water(state, rules, pos)))
}

/// [`class_number`] of what stands at a tile, `water` its terrain's test.
pub(super) fn number_of(at: &At<'_>, water: impl FnOnce() -> bool) -> u8 {
    match *at {
        At::Hero(_) => Class::Hero.number(),
        At::Boat => Class::Boat.number(),
        At::Object { kind, class, .. } => match (class, kind) {
            (Class::Bank, ObjectKind::Bank(bank)) => match (bank.deck, bank.coast) {
                (true, true) => 85,
                (true, false) => 24,
                _ if bank.looted.is_some() => 84,
                _ if bank.levels.iter().any(|level| level.artifacts != [0; 4]) => UTOPIA,
                _ => Class::Bank.number(),
            },
            (Class::OneLevel, ObjectKind::Gift(gift)) => match gift.gives {
                h3_adventure::Gives::Primary([attack, ..]) if attack > 0 => 51,
                _ => Class::OneLevel.number(),
            },
            (Class::FaerieRing, _) if water() => 52,
            (Class::Oasis, ObjectKind::Bonus { points, .. }) => {
                if *points >= OASIS_POINTS {
                    Class::Oasis.number()
                } else {
                    YOUTH
                }
            }
            (Class::Other, ObjectKind::KeyGuard { .. }) => 9,
            (Class::Other, ObjectKind::Message { leaves: true }) => BOTTLE,
            (Class::Other, ObjectKind::Market(market)) if market.shows(MarketScreen::Trade) => {
                TRADING_POST
            }
            (Class::Other, ObjectKind::Sanctuary) => SANCTUARY,
            (Class::Other, _) => UNCLAIMED,
            (class, _) => class.number(),
        },
    }
}

/// Whether `pos`'s terrain is water (map item +4 = 8).
pub(super) fn water(state: &GameState, rules: &GameRuleset, pos: Pos) -> bool {
    let tile = state.adventure().map().tile(pos);
    let passage = tile.and_then(|tile| rules.adventure().passage(tile.terrain));
    matches!(passage, Some(Passage::Water(_)))
}

/// The spell of the adventure effect `effect` in the core (the original's spells 0, 6, 7 and 8
/// by the effect the adventure part gives them).
pub(in super::super) fn spell_of(rules: &GameRuleset, effect: AdventureSpell) -> Option<SpellId> {
    (0..rules.core().spells().len())
        .filter_map(SpellId::from_index)
        .find(|&spell| rules.adventure().adventure_spell(spell) == Some(effect))
}

/// The raise of `pos`'s special ground (`hero_tile_spell_field` 0x4E4FA0): its battlefield's
/// schools at Expert.
pub(in super::super) fn raise_at(state: &GameState, rules: &GameRuleset, pos: Pos) -> SchoolRaise {
    let field = fight::ground(state, rules, pos).battlefield;
    field
        .and_then(|id| rules.battle().battlefield(id))
        .map_or(SchoolRaise::None, |field| {
            SchoolRaise::Schools(field.expert_schools.iter().copied().collect())
        })
}

/// Mode 4's jumps (`pathfinder_run` 0x56B440 at 0x56B4FC..0x56B731; survey §1.11 and §5.5 #79;
/// CPU-PLN-007) on the hero's spells and masteries (ADR-0013 point 2: `h3_heroes`' queries, on
/// its tile's ground): a jump's spell castable when the hero has it (+0x430, the available
/// spells: `h3_heroes::available_spells`) and its cost there plus 20 is within its mana (a
/// signed word). Dimension Door so, its leg 300 points, 200 at Expert. Summon Boat when it
/// would bring a boat ([`summons`]) and no boat's entrance is beside the hero. Fly by Angel Wings
/// (its level 3) or so (its level its mastery there, castable or not); Water Walk by the Boots of
/// Levitation or so, alike; each level lowered to the hero's own of the day's spell when that is
/// set and lower. Town Portal so (`pathfinder_town_portal`'s own test, 0x56B074..0x56B09F, at
/// spell 9's mastery there), its answer the computer's, the fair variant's (`fair`) a human's
/// ([`super::portal::answer`], CPU-PLN-011).
// rule: CPU-PLN-007, CPU-PLN-011
pub(super) fn jumps(
    state: &GameState,
    rules: &GameRuleset,
    (hero, fair): (Fighter<'_>, bool),
) -> SearchJumps {
    let core = rules.core();
    let details = hero.details;
    let raise = raise_at(state, rules, hero.on_map.pos);
    let available = h3_heroes::available_spells(details, core).unwrap_or_default();
    let masteries = h3_heroes::spell_masteries_on(details, core, raise).unwrap_or_default();
    let mana = i32::from(i16::from_ne_bytes(details.mana.to_ne_bytes()));
    let mastery = |spell: Option<SpellId>| {
        masteries
            .iter()
            .find(|&&(s, _)| Some(s) == spell)
            .map_or(0, |&(_, level)| level)
    };
    let castable = |spell: Option<SpellId>| {
        spell.filter(|s| available.contains(s)).is_some_and(|s| {
            h3_heroes::map_spell_cost(details, core, s, raise)
                .is_ok_and(|cost| i32::from(cost) + MANA_MARGIN <= mana)
        })
    };
    let [summon, fly, walk, door, portal] = [
        AdventureSpell::SummonBoat,
        AdventureSpell::Fly,
        AdventureSpell::WaterWalk,
        AdventureSpell::DimensionDoor,
        AdventureSpell::TownPortal,
    ]
    .map(|effect| spell_of(rules, effect));
    let worn = h3_heroes::movement(details, core);
    let own = state.adventure().day_spells(hero.on_map.id);
    let level = |wears: bool, spell, own: Option<u8>| {
        let level = if wears { EXPERT } else { mastery(spell) };
        own.filter(|&own| own < level).unwrap_or(level)
    };
    let beside_boat = STEPS.iter().any(|&(dx, dy)| {
        let pos = hero.on_map.pos;
        pos.x
            .checked_add_signed(dx.into())
            .zip(pos.y.checked_add_signed(dy.into()))
            .is_some_and(|(x, y)| {
                let tile = Pos::new(x, y, pos.level);
                state.adventure().is_empty_boat(tile)
            })
    });
    SearchJumps {
        summon_boat: summons(state, rules, hero, (summon, raise)) && !beside_boat,
        door: castable(door),
        fly: worn.flying.is_some() || castable(fly),
        water_walk: worn.water_walking.is_some() || castable(walk),
        door_price: if mastery(door) >= EXPERT {
            DOOR_PRICES.1
        } else {
            DOOR_PRICES.0
        },
        fly_level: Some(level(worn.flying.is_some(), fly, own.fly)),
        water_walk_level: Some(level(worn.water_walking.is_some(), walk, own.water_walk)),
        portal: portal.filter(|_| castable(portal)).and_then(|spell| {
            let asked = (hero.on_map, fair);
            super::portal::answer(state, rules, asked, (spell, mastery(portal)))
        }),
    }
}

/// Whether the hero's Summon Boat would bring a boat (`hero_summon_boat_possible` 0x4E5550,
/// read at T2i; the agent's mapping onto the engine's boats, change freely): the spell
/// available, its cost on the hero's ground (at least 1) within the mana; then a boat
/// `summon_boat_choice` 0x4E54A0 would pick (an empty boat whose last captain is the hero, or of
/// the player or of nobody, on any level: the original's, ADV-SPL-003's faithful profile), or,
/// with the school's mastery off the ground (0x4E557A) at least Advanced, room for a new boat
/// (`boat_free_record` 0x4BB170: fewer boats in use than the part's most). The walk's step asks
/// it too (`ai_hero_step` 0x42FC50 at 0x42FD2F, CPU-WLK-006).
pub(in super::super) fn summons(
    state: &GameState,
    rules: &GameRuleset,
    hero: Fighter<'_>,
    (spell, raise): (Option<SpellId>, SchoolRaise),
) -> bool {
    let core = rules.core();
    let details = hero.details;
    let Some(spell) = spell.filter(|s| {
        h3_heroes::available_spells(details, core).is_ok_and(|spells| spells.contains(s))
    }) else {
        return false;
    };
    let mana = i32::from(i16::from_ne_bytes(details.mana.to_ne_bytes()));
    let cost = h3_heroes::map_spell_cost(details, core, spell, raise).map_or(i32::MAX, i32::from);
    if mana < cost {
        return false;
    }
    let adventure = state.adventure();
    let (id, player) = (hero.on_map.id, hero.on_map.owner);
    let mut boats = adventure
        .boats()
        .filter(|(_, boat)| !boat.aboard && !boat.gone);
    if boats.any(|(_, b)| b.captain == Some(id) || b.owner.unwrap_or(player) == player) {
        return true;
    }
    let plain = h3_heroes::spell_masteries_on(details, core, SchoolRaise::None)
        .unwrap_or_default()
        .into_iter()
        .find(|&(s, _)| s == spell)
        .map_or(0, |(_, level)| level);
    let in_use = adventure.boats().filter(|(_, boat)| !boat.gone).count();
    let most = rules.adventure().params().spells();
    plain >= ADVANCED && most.is_some_and(|params| in_use < usize::from(params.boats_most.get()))
}

/// The asks of the planning's searches: the hero's own (modes 4 and 5) the turn's danger map and
/// the fight answers of the object value with the hero's kept destination (`ai_fight_answer`
/// 0x52BD10, `objects::fight_answer`); the colleagues' claims and the value field's (modes 2 and
/// 1, pathfinders of their own) no danger, and no fight answer asked; each the turn's boat marks
/// with `ai_boat_purchase_cost` 0x431160's change of the key (`walk::purchase`, CPU-WLK-007) and
/// the Quest Guards as the hero meets them (`quests::guard`, asked from mode 4 only; E12 T18a);
/// the Castle Gate's answers ([`Gates::of`], read at the search's first ask; E31 T6c2a) and the
/// teleporters closed to the hero ([`ways::closed`]; AI-Q102).
pub(super) struct Asks<'p, 'a> {
    pub(super) planner: &'p Planner<'a>,
    pub(super) asking: Asking<'p, 'a>,
    /// The danger map the search reads: the turn's for the hero's own search, else none.
    pub(super) danger: Option<&'p Danger>,
    /// The towns' gates and their cost, read once per search.
    gates: OnceCell<Gates>,
}

impl<'p, 'a> Asks<'p, 'a> {
    /// The asks of `planner`'s search with `asking`'s fight answers and the danger map `danger`.
    pub(super) fn new(
        planner: &'p Planner<'a>,
        asking: Asking<'p, 'a>,
        danger: Option<&'p Danger>,
    ) -> Self {
        Self {
            planner,
            asking,
            danger,
            gates: OnceCell::new(),
        }
    }

    /// The towns' gates as the planner's player reads them now ([`Gates::of`] with the policy's
    /// kept marks), less those the hero left by a free jump this turn ([`Gates::closing`]), read
    /// at the first ask.
    fn gates(&self) -> &Gates {
        self.gates.get_or_init(|| {
            let planner = self.planner;
            let (state, rules) = (planner.state, planner.rules);
            let hero = planner.on_map().id;
            let left =
                (planner.gated.iter()).filter_map(|&(by, town)| (by == hero).then_some(town));
            Gates::of(state, rules, planner.player(), planner.kept).closing(left)
        })
    }
}

impl SearchAsks for Asks<'_, '_> {
    fn danger(&self, pos: Pos) -> i32 {
        self.danger.map_or(0, |danger| danger.at(pos))
    }

    fn fight_answer(&self, pos: Pos) -> i32 {
        objects::fight_answer(self.asking, pos)
    }

    // rule: CPU-WLK-007
    fn boat_mark(&self, pos: Pos) -> Option<i32> {
        let asked = self.asking.asked;
        let marks = self.planner.marks;
        marks.contains(&pos).then(|| walk::purchase(asked, pos))
    }

    // rule: CPU-PTH-005
    fn quest_guard(&self, index: usize) -> Option<i32> {
        quests::guard(self.asking.asked, index)
    }

    // rule: CPU-PLN-010
    fn castle_gate(&self, town: TownId) -> Option<GateTown> {
        self.gates().town(town)
    }

    // rule: CPU-PLN-010
    fn gate_purse(&self) -> GatePurse {
        self.gates().purse(self.asking.asked)
    }

    // rule: CPU-PLN-012
    fn teleporter_closed(&self, pos: Pos) -> bool {
        let planner = self.planner;
        ways::closed(planner.state, planner.crossed, planner.on_map().id, pos)
    }

    /// The planning hero while it is lifted off its tile ([`Planner::shown`]): the original's
    /// search hides its own hero alone, so the colleagues' claims walk over the planning hero's
    /// tile but where it stands shown, a stop on their way.
    // rule: CPU-WLK-015
    fn lifted(&self) -> Option<HeroId> {
        let planner = self.planner;
        (!planner.shown).then(|| planner.on_map().id)
    }
}

impl Planner<'_> {
    /// The hero's search (`ai_hero_reach_claims` 0x42F570 at 0x42F6B5; CPU-PLN-002): mode 4 from
    /// its tile (mode 5 for the walk's replans, the planner's mode: CPU-WLK-008) with the budget
    /// as its bound, its points left as its points, in a boat when it is, its jumps, the danger
    /// map, the fight answers of `asking` and the boat marks; none for a hero not on the map.
    pub(in crate::computer) fn search(
        &self,
        budget: i32,
        asking: Asking<'_, '_>,
    ) -> Option<ComputerSearch> {
        let (state, rules) = (self.state, self.rules);
        let start = self.start(budget);
        let asks = Asks::new(self, asking, Some(self.danger));
        let adventure = state.adventure();
        adventure.computer_search(
            rules.core(),
            rules.adventure(),
            state.heroes(),
            &start,
            &asks,
        )
    }

    /// [`Self::search`] of the planner's hero as it stands in the planner, on the map or not
    /// (`h3_adventure::AdventureState::computer_search_as`): a hire's prospects put a tavern
    /// hero on a town's entrance (CPU-TWN-014).
    pub(in crate::computer) fn placed_search(
        &self,
        budget: i32,
        asking: Asking<'_, '_>,
    ) -> ComputerSearch {
        let (state, rules) = (self.state, self.rules);
        let start = self.start(budget);
        let asks = Asks::new(self, asking, Some(self.danger));
        let adventure = state.adventure();
        let hero = self.on_map();
        adventure.computer_search_as(
            rules.core(),
            rules.adventure(),
            state.heroes(),
            (&start, hero),
            &asks,
        )
    }

    /// The start of the hero's search with `budget` ([`Self::search`]).
    fn start(&self, budget: i32) -> SearchStart {
        let hero = self.on_map();
        SearchStart {
            player: hero.owner,
            hero: hero.id,
            from: hero.pos,
            boat: hero.boat.is_some(),
            bound: u32::try_from(budget).unwrap_or(0),
            points: hero.movement,
            mode: self.mode,
            fog: self.fog,
            window: None,
            jumps: self.jumps,
            open: false,
        }
    }

    /// The colleagues' claims (`ai_hero_reach_claims` 0x42F570 from 0x42F6BA; CPU-PLN-002): a
    /// word per tile of every level, 0xFFFF, lowered by each other hero of the player whose
    /// tile's place `search` reached: its search in mode 2 from its kept destination (else its
    /// tile, the offset 0), its day's maximum (+0x49) as its bound and points, in a boat when the
    /// start tile is water, no danger (its own pathfinder's buffer none, 0x4B13AE), the boat
    /// marks, the planning hero off its tile unless it stands shown (CPU-WLK-015); its points left
    /// through the turn's overlay (CPU-WLK-011); each place it reached, inside its own patrol if it
    /// has one (0x42F8D5; GAM-HER-007, E12 T40: the search itself is not bounded by it), lowers its
    /// tile's word to its cost
    /// plus the offset (16 bits, kept when unsigned less). The offset: the kept cost beyond less
    /// its points left (16 bits) when that cost is not above them (a signed 32-bit compare),
    /// else 0 (survey §5.5 #2, a slip behind AI-QUIRK-1: a node nearer than that difference
    /// wraps and claims nothing). Without it, the user's (AI-Q57): the cost beyond less the points
    /// left when that is above 0, else 0, and the cost plus the offset held at 0xFFFF.
    // rule: CPU-PLN-002
    pub(super) fn claims(&self, search: &ComputerSearch, plans: &Plans) -> Vec<u16> {
        let (state, rules) = (self.state, self.rules);
        let adventure = state.adventure();
        let hero = self.on_map();
        let slips = super::super::slips(rules);
        let mut claims = vec![u16::MAX; self.tiles()];
        let colleagues = adventure
            .heroes()
            .iter()
            .filter(|other| other.owner == hero.owner && other.id != hero.id)
            .filter(|other| search.node(other.pos).is_some());
        for other in colleagues {
            let points = i32::from_ne_bytes(points(self.spent, other).to_ne_bytes());
            let (from, offset) = plans.get(other.id).map_or((other.pos, 0), |plan| {
                let [low, high, ..] = points.to_le_bytes();
                let beyond = i32::from(plan.beyond);
                let offset = if !slips {
                    u16::try_from(beyond.saturating_sub(points)).unwrap_or(0)
                } else if beyond <= points {
                    plan.beyond.wrapping_sub(u16::from_le_bytes([low, high]))
                } else {
                    0
                };
                (plan.destination, offset)
            });
            let start = SearchStart {
                player: hero.owner,
                hero: other.id,
                from,
                boat: water(state, rules, from),
                bound: other.max_movement,
                points: other.max_movement,
                mode: SearchMode::Claims,
                fog: self.fog,
                window: None,
                jumps: SearchJumps::default(),
                open: false,
            };
            let asked = (start, self.shown);
            let reach =
                (self.valued.reaches).of(|&kept| kept == asked, || asked, || self.reach_of(&start));
            // The test in the loop, not a filter of its iterator: that took the walk of the nodes out
            // of line (`bench-check`, `computer-turns-towns-36` +0.8 %).
            let patrol = adventure.patrol(other.id);
            for &(pos, cost) in reach.iter() {
                if patrol.is_some_and(|patrol| !patrol.allows(other.pos.level, pos)) {
                    continue;
                }
                let claim = if slips {
                    cost.wrapping_add(offset)
                } else {
                    cost.saturating_add(offset)
                };
                let slot = &mut claims[self.index(pos)];
                *slot = (*slot).min(claim);
            }
        }
        claims
    }

    /// A colleague's search from `start`, which moves by steps alone (mode 2 passes no teleporter,
    /// no gate and no Door leg): read in a box around its start as wide as plain ground lets its
    /// bound go, a step's price [`STRIDE`]. Only a node on the box's own edge, not the map's, could
    /// go on outside; when one was reached (a road goes further), the search over the whole map.
    /// The same nodes either way: each place it reached, with its cost.
    pub(super) fn reach_of(&self, start: &SearchStart) -> Reach {
        let (state, rules) = (self.state, self.rules);
        let adventure = state.adventure();
        let map = adventure.map();
        let (width, height) = (map.width(), map.height());
        let search = |window| {
            let start = SearchStart { window, ..*start };
            let (core, part) = (rules.core(), rules.adventure());
            adventure.computer_search(core, part, state.heroes(), &start, &self.marked())
        };
        let within = u16::try_from(start.bound / STRIDE).unwrap_or(u16::MAX);
        let (before, after) = (within.saturating_add(1), within.saturating_add(2));
        let from = start.from;
        let window = SearchWindow {
            left: from.x.saturating_sub(before),
            top: from.y.saturating_sub(before),
            right: from.x.saturating_add(after).min(width),
            bottom: from.y.saturating_add(after).min(height),
        };
        let near = search(Some(window));
        let columns = [
            (window.left > 0).then_some(window.left),
            (window.right < width).then(|| window.right - 1),
        ];
        let rows = [
            (window.top > 0).then_some(window.top),
            (window.bottom < height).then(|| window.bottom - 1),
        ];
        let columns = columns.into_iter().flatten();
        let rows = rows.into_iter().flatten();
        let upright = columns.flat_map(|x| (window.top..window.bottom).map(move |y| (x, y)));
        let level = rows.flat_map(|y| (window.left..window.right).map(move |x| (x, y)));
        let mut edge = upright.chain(level);
        let whole = near.as_ref().filter(|near| {
            edge.any(|(x, y)| {
                let tile = Pos::new(x, y, from.level);
                near.node(tile).is_some() || near.pass_node(tile).is_some()
            })
        });
        let reach = whole.and_then(|_| search(None)).or(near);
        let reached = reach.iter().flat_map(ComputerSearch::reached);
        reached.map(|node| (node.pos, node.cost)).collect()
    }

    /// The hero's candidates (`ai_hero_candidates` 0x42EDD0 but its Grail step; survey §1.9;
    /// CPU-PLN-003) from its search `search`, with its colleagues' claims ([`Self::claims`]) and
    /// the object value's question `asking`; with the danger of its tile, which the original's
    /// search returns (`ai_hero_reach_claims` 0x42F5EE..0x42F63C). On a town's entrance that two
    /// or more enemy heroes threaten (the record's count, town +0x3) none; one: only the enemy
    /// heroes it reaches with its points left, each a must-go. Else each place of the reached
    /// list from its end, with the mode flag clear (the walk's replans, CPU-WLK-008, 0x42EEDD)
    /// but one whose cost is below its second cost: an entrance (explored or not), or an
    /// unexplored tile while the player owns
    /// a town; inside the hero's patrol if it has one (0x42EF57; GAM-HER-007, E12 T40: on the
    /// hero's level); not the hero's own tile; of a claimed
    /// class ([`claimed`] of [`class_number`]) only when no colleague claims it at less cost.
    /// Its cost the node's second cost (the third argument 0 from 0x42E0B0, 0x42E11F), 10 000
    /// with the planner's fixed cost (the third argument 1, a hire's prospects); its value
    /// for an unexplored tile while the player owns a town 100, or 100 000 under the turn's flag
    /// (and, without a town, for the fair variant's: [`frontier`], CPU-TRN-007),
    /// else the object value (`ai_object_value` 0x528040, `objects::value`, which may change the
    /// cost); kept above 0, or at 0 while the hero's tile is in danger. Then, with no enemy hero
    /// threatening the hero's town, the Grail step ([`Self::grail`], CPU-PLN-009).
    // rule: CPU-PLN-003, CPU-PLN-009
    pub(in crate::computer) fn candidates(
        &self,
        search: &ComputerSearch,
        plans: &Plans,
        asking: Asking<'_, '_>,
    ) -> (i32, Vec<Candidate>) {
        let (state, rules) = (self.state, self.rules);
        let hero = self.on_map();
        let danger = self.danger.at(hero.pos);
        // Searched at the first place a claim could keep the hero from: most runs of `strict-fixed`
        // reach none.
        let claims = OnceCell::new();
        let claims = || &claims.get_or_init(|| self.claims(search, plans))[..];
        let adventure = state.adventure();
        let threats = adventure.map().town_at(hero.pos).map_or(0, |town| {
            let towns = &self.record.towns;
            towns
                .binary_search_by_key(&town, |&(t, _)| t)
                .map_or(0, |at| towns[at].1)
        });
        if threats >= 2 {
            return (danger, Vec::new());
        }
        let owns_town = self.owns_town();
        let points = self.points();
        let slips = super::super::slips(rules);
        let mut list = Vec::new();
        let replan = self.mode == SearchMode::Replan;
        let patrol = self.patrol();
        for node in search.reached().rev() {
            if replan && node.cost < node.cost2 {
                continue;
            }
            let pos = node.pos;
            let at = objects::at(state, rules, pos);
            // The fair variant's explored tile that uncovers one stands for the unexplored tile,
            // without a town too: the original then searches the whole map for one, its fog off.
            let dark = self.frontier(pos);
            let unexplored = dark || (!self.explored(pos) && owns_town);
            if !entrance(at.as_ref()) && !unexplored {
                continue;
            }
            if patrol.is_some_and(|patrol| !patrol.allows(hero.pos.level, pos)) {
                continue;
            }
            let mut must_go = false;
            if threats == 1 {
                let enemy = matches!(at, Some(At::Hero(other)) if !adventure.allied(other.owner, hero.owner));
                if !enemy || i32::from(node.cost) > points {
                    continue;
                }
                must_go = true;
            }
            if pos == hero.pos
                || (claimed(class_number(state, rules, pos), slips)
                    && node.cost > claims()[self.index(pos)])
            {
                continue;
            }
            let mut cost = if self.fixed_cost {
                super::FIXED_COST
            } else {
                i32::from(node.cost2)
            };
            let value = if unexplored {
                if self.flag || !owns_town {
                    UNEXPLORED.1
                } else {
                    UNEXPLORED.0
                }
            } else {
                objects::value(asking, pos, &mut cost)
            };
            if value > 0 || (value == 0 && danger < 0) {
                list.push(Candidate {
                    pos: Some(pos),
                    value,
                    cost,
                    near: false,
                    must_go,
                });
            }
        }
        // 0x42F35D: the Grail step is skipped while one enemy hero threatens the hero's town.
        if threats == 0 {
            list.extend(self.grail(search, claims));
        }
        (danger, list)
    }

    /// The candidates' Grail step (`ai_hero_candidates` 0x42EDD0 at 0x42F35A..0x42F54E; CPU-PLN-009):
    /// the player's Grail target (the start's record +0x39, CPU-STA-009) when the search reached
    /// it as a place (node +4 bit 0), no other hero stands on it (0x42F469: a hero's tile, class 34
    /// with its entrance, of another hero), it lies inside the hero's patrol if it has one
    /// (0x42F488; GAM-HER-007, E12 T40) and no colleague claims it at less cost than its node's
    /// (+0x18); worth 5 000 000 under the special goal to build the Grail (goal 4, `game`
    /// +0x1F89C), else the Grail's value to the player (`ai_artifact_value_to_player` 0x433AA0 of
    /// the artifact 2); its cost the node's, at least the hero's day's maximum now
    /// (`hero_max_movement` 0x4E4D90) plus its points left; kept above 0 (never below 10:
    /// CPU-ART-011's least).
    // rule: CPU-PLN-009
    fn grail<'c>(
        &self,
        search: &ComputerSearch,
        claims: impl FnOnce() -> &'c [u16],
    ) -> Option<Candidate> {
        let (state, rules) = (self.state, self.rules);
        let hero = self.on_map();
        let target = self.record.grail.target?;
        let node = search.node(target)?;
        let adventure = state.adventure();
        let other = adventure
            .heroes()
            .iter()
            .any(|h| h.pos == target && h.id != hero.id);
        let outside = (self.patrol()).is_some_and(|patrol| !patrol.allows(hero.pos.level, target));
        if other || outside || node.cost > claims()[self.index(target)] {
            return None;
        }
        let value = if matches!(conditions::goal(state), Some(Goal::Grail { .. })) {
            MUST
        } else {
            let weights = (self.record, self.valued.weights);
            let heroes = artifacts::players_heroes(state, rules, weights, (hero.owner, &[]));
            artifacts::value_to_player(&heroes, ArtifactInstance::from(GRAIL))
        };
        let most = adventure
            .day_maximum_of(rules.core(), rules.adventure(), state.heroes(), hero.id)
            .unwrap_or(0);
        let day = i32::from_ne_bytes(most.to_ne_bytes()).wrapping_add(self.points());
        (value > 0).then_some(Candidate {
            pos: Some(target),
            value,
            cost: i32::from(node.cost).max(day),
            near: false,
            must_go: false,
        })
    }

    /// Whether the hero's walk to `pos` uncovers unexplored ground ([`frontier`]).
    pub(super) fn frontier(&self, pos: Pos) -> bool {
        let read = (self.on_map(), self.fog, &self.record.left);
        frontier(self.state, self.rules, read, pos).is_some()
    }

    /// The asks of a search on a pathfinder of its own (the claims', the value field's): no
    /// danger, the boat marks.
    pub(super) fn marked(&self) -> Asks<'_, '_> {
        Asks::new(self, self.asking(None), None)
    }
}
