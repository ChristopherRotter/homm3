//! What an agent sees at a goal question (E13 T4; ADR-0034 point 6), version
//! [`GOAL_OBSERVATION_VERSION`]: fixed blocks of rows of numbers, in this order, and no picture of
//! the map.
//!
//! | block | rows | columns |
//! |---|---|---|
//! | [`GLOBALS`] | 1 | [`global`] |
//! | [`HEROES`] | [`HERO_ROWS`]: the player's own heroes, the asked one first | [`hero`] |
//! | [`OTHERS`] | [`OTHER_ROWS`]: the other players' heroes it sees, the nearest first | [`other`] |
//! | [`TOWNS`] | [`TOWN_ROWS`]: the towns it sees, its own first, then the nearest | [`town`] |
//! | [`GOALS`] | [`GOAL_ROWS`]: the question's rows, an answer the row's number | [`goal`] |
//!
//! Each block's name is its place in the whole ([`GOAL_OBSERVATION_LEN`] numbers); each column's
//! name its place in a row. A row with nothing in it is all zeros, its first column with it; rows
//! past a block's end are left out, the globals count them. Numbers are the game's own as `f32`
//! (their scale is the trainer's business); a handle is written + 1, 0 for none. Places are
//! relative to the asked hero: columns to its right, rows below it, levels under it.
//!
//! **Only what the player may know**: everything is read from its observation
//! ([`h3_game::observe`]), its own income and the question, whose numbers the fair computer player
//! read on its world of the game ([`GameState::world`]). So two games alike to the player give one
//! observation (`tests`), and a count it knows by its word alone is the word's middle count
//! (`MonsterParams::count_middle`), as that world has it.

#[cfg(test)]
mod tests;

use std::cmp::Reverse;
use std::collections::BTreeMap;

use h3_adventure::{HeroView, MonsterParams, ObjectView, OwnHeroView, Pos};
use h3_content::{CreatureTypeId, ResourceId};
use h3_contracts::{ArmyStack, HeroId, PlayerId};
use h3_game::computer::{Goal, GoalQuestion, OWN, PLACES, STAY};
use h3_game::{
    GameObservation, GameRuleset, GameState, GarrisonStackView, HeroInfo, TownView, Viewer, observe,
};

/// The version of the layout: a change of a block, a column or a meaning raises it.
pub const GOAL_OBSERVATION_VERSION: u32 = 1;

/// The resources' columns, in the core's order: wood, mercury, ore, sulfur, crystal, gems, gold.
pub const RESOURCES: usize = 7;

/// The rows of the player's own heroes.
pub const HERO_ROWS: usize = 16;

/// The rows of the other players' heroes.
pub const OTHER_ROWS: usize = 8;

/// The rows of the towns.
pub const TOWN_ROWS: usize = 16;

/// The rows of the question: every row it can have.
pub const GOAL_ROWS: usize = 128;

/// The number of the fair player's below which a fight is lost: a loss is −1 000 000 000 to it and
/// what else it adds there is far smaller (`ai_danger_map` 0x42DFC3's own test).
const LOST: i32 = -500_000_000;

/// Where the globals stand.
pub const GLOBALS: usize = 0;

/// Where the own heroes' rows start.
pub const HEROES: usize = GLOBALS + global::FEATURES;

/// Where the other heroes' rows start.
pub const OTHERS: usize = HEROES + HERO_ROWS * hero::FEATURES;

/// Where the towns' rows start.
pub const TOWNS: usize = OTHERS + OTHER_ROWS * other::FEATURES;

/// Where the question's rows start.
pub const GOALS: usize = TOWNS + TOWN_ROWS * town::FEATURES;

/// The numbers of an observation.
pub const GOAL_OBSERVATION_LEN: usize = GOALS + GOAL_ROWS * goal::FEATURES;

/// Numbers the columns of a row in their order: each a constant, its place, with its meaning.
macro_rules! columns {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        enum Column { $($name,)* }
        $($(#[$doc])* pub const $name: usize = Column::$name as usize;)*
    };
}

/// The globals' columns.
pub mod global {
    use super::RESOURCES;

    columns! {
        /// The day, from 1.
        DAY,
        /// The day of the week, from 1.
        WEEKDAY,
        /// The difficulty, 0 Easy to 4 Impossible.
        DIFFICULTY,
        /// The player's heroes, on the map and in garrisons, those without a row too.
        OWN_HEROES,
        /// The player's towns, those without a row too.
        OWN_TOWNS,
        /// The other objects the player's flag is on: mines, dwellings and the like.
        OWN_OBJECTS,
        /// The enemies' heroes and allies' it sees, those without a row too.
        OTHER_HEROES,
        /// The towns it sees, its own too, those without a row too.
        SEEN_TOWNS,
        /// The objects but towns it sees an enemy's flag on.
        ENEMY_OBJECTS,
        /// The enemy players not defeated.
        ENEMIES,
        /// Those of them a computer plays by the game's rules (its goods and bonuses by the
        /// difficulty).
        COMPUTERS,
        /// The turns its heroes have left to take a town, + 1; 0 while it holds one.
        DAYS_WITHOUT_TOWN,
        /// The Obelisks its team visited.
        OBELISKS_VISITED,
        /// The map's Obelisks.
        OBELISKS,
        /// The tiles it has explored.
        EXPLORED,
        /// The map's columns.
        WIDTH,
        /// The map's rows.
        HEIGHT,
        /// The map's levels.
        LEVELS,
        /// The rows of the question: the answers are the numbers below it.
        ROWS,
        /// The places the question left out for want of rows, the furthest.
        DROPPED,
        /// The first of the treasury's columns, by resource.
        TREASURY,
    }

    /// The first of the columns of an ordinary day's income, by resource, as the morning would pay
    /// it now.
    pub const INCOME: usize = TREASURY + RESOURCES;

    /// The columns of the globals.
    pub const FEATURES: usize = INCOME + RESOURCES;
}

/// The own heroes' columns.
pub mod hero {
    columns! {
        /// 1: a hero.
        PRESENT,
        /// 1: the hero the question is about (the first row alone).
        ASKED,
        /// 1: it stands in a town's garrison, off the map (its place the town's entrance).
        GARRISON,
        /// Its place: columns to the right of the asked hero.
        DX,
        /// Its place: rows below the asked hero.
        DY,
        /// Its place: levels under the asked hero.
        DLEVEL,
        /// Its hero type's handle + 1.
        TYPE,
        /// Its level.
        LEVEL,
        /// Its attack with its artifacts', as the three after it.
        ATTACK,
        /// Its defense.
        DEFENSE,
        /// Its spell power.
        POWER,
        /// Its knowledge.
        KNOWLEDGE,
        /// Its own morale, not clamped.
        MORALE,
        /// Its own luck, not clamped.
        LUCK,
        /// Its spell points.
        MANA,
        /// The most spell points it has.
        MANA_MAX,
        /// Its movement points left today.
        MOVEMENT,
        /// Its day's movement points.
        MOVEMENT_MAX,
        /// The value of its army: its creatures' AI values.
        ARMY,
        /// Its army's stacks.
        STACKS,
        /// The speed of its army's slowest creature.
        SPEED,
        /// 1: it is in a boat.
        BOAT,
    }

    /// The columns of a row.
    pub const FEATURES: usize = BOAT + 1;
}

/// The other heroes' columns.
pub mod other {
    columns! {
        /// 1: a hero.
        PRESENT,
        /// 1: an enemy's, 0 an ally's.
        ENEMY,
        /// 1: a computer's by the game's rules.
        COMPUTER,
        /// Its place: columns to the right of the asked hero.
        DX,
        /// Its place: rows below the asked hero.
        DY,
        /// Its place: levels under the asked hero.
        DLEVEL,
        /// Its hero type's handle + 1.
        TYPE,
        /// What the player sees of it: 0 nothing more, 1 its creatures with their counts' words,
        /// 2 their counts and its facts.
        SEEN,
        /// The value of its army as the player sees it, a word its middle count; 0 unseen.
        ARMY,
        /// Its army's stacks the player sees.
        STACKS,
        /// Its attack, 0 but where its facts are seen, as the three after it.
        ATTACK,
        /// Its defense.
        DEFENSE,
        /// Its spell power.
        POWER,
        /// Its knowledge.
        KNOWLEDGE,
        /// 1: it is in a boat.
        BOAT,
    }

    /// The columns of a row.
    pub const FEATURES: usize = BOAT + 1;
}

/// The towns' columns.
pub mod town {
    columns! {
        /// 1: a town.
        PRESENT,
        /// 1: the player's.
        OWN,
        /// 1: an ally's.
        ALLY,
        /// 1: an enemy's; a neutral town has none of the three.
        ENEMY,
        /// Its entrance: columns to the right of the asked hero.
        DX,
        /// Its entrance: rows below the asked hero.
        DY,
        /// Its entrance: levels under the asked hero.
        DLEVEL,
        /// Its faction's handle + 1.
        FACTION,
        /// Its fort: 0 none, 1 Fort, 2 Citadel, 3 Castle.
        FORT,
        /// 1: it has a Capitol.
        CAPITOL,
        /// 1: it was built in today.
        BUILT,
        /// What the player sees of its garrison: 0 nothing, 1 its creatures, 2 with their counts'
        /// words, 3 with their counts and the town's facts.
        SEEN,
        /// The value of its garrison as the player sees it: a word its middle count, a creature
        /// alone the first word's; 0 unseen.
        ARMY,
        /// Its garrison's stacks the player sees.
        STACKS,
        /// Its hall, 1 Village Hall to 4 Capitol; 0 unknown.
        HALL,
        /// The gold it gives a day; 0 unknown.
        GOLD,
        /// 1: a hero stands in its garrison (told of the player's own towns alone).
        GARRISON_HERO,
        /// The value of the creatures its dwellings hold for hire, for the player's own town.
        HIRE,
    }

    /// The columns of a row.
    pub const FEATURES: usize = HIRE + 1;
}

/// The question's columns. The first row is the fair player's own choice and the second the stay
/// ([`h3_game::computer`]'s `OWN`, `STAY`); the places follow by their cost.
pub mod goal {
    columns! {
        /// 1: a row of the question.
        PRESENT,
        /// 1: the fair computer player's own choice: the first row, and the row of its place.
        CHOICE,
        /// 1: the hero keeps where it stands for the day: the second row, and the first where that
        /// is the fair player's choice. Every column after this one is 0 there.
        STAY,
        /// 1: the place the hero went for before this question.
        LAST,
        /// The place: columns to the right of the hero.
        DX,
        /// The place: rows below the hero.
        DY,
        /// The place: levels under the hero.
        DLEVEL,
        /// What the fair player thinks it worth to the hero ([`h3_game::computer::Goal::value`]):
        /// at most some millions, for what wins or loses the game.
        VALUE,
        /// The movement points to it.
        COST,
        /// The days until the hero is there, 0 today.
        DAYS,
        /// The danger there from other players' heroes, below 0 some.
        DANGER,
        /// What the monsters on the way and there are worth to the hero as the fair player answers
        /// their fights, 0 none.
        FIGHT,
        /// 1: it thinks a fight there lost, and [`VALUE`] is 0 (its own number for it is about
        /// −1 000 000 000, as the two after it).
        VALUE_LOST,
        /// 1: another player's hero that beats this one reaches it, and [`DANGER`] is 0.
        DANGER_LOST,
        /// 1: it thinks a fight against monsters on the way or there lost, and [`FIGHT`] is 0.
        FIGHT_LOST,
        /// The type's handle + 1 of the object there; 0 for a hero, a boat or nothing.
        OBJECT,
        /// 1: a town.
        TOWN,
        /// 1: a hero stands there.
        HERO,
        /// 1: an empty boat.
        BOAT,
        /// 1: nothing stands there: a tile that uncovers fog, or the player's Grail target.
        OPEN,
        /// 1: the player's flag is on it, or its hero.
        OWN,
        /// 1: an ally's.
        ALLY,
        /// 1: an enemy's.
        ENEMY,
        /// 1: the player's team or this hero has visited it, where the game keeps a mark the
        /// player may read.
        VISITED,
        /// The creature's handle + 1 of the monster there, or of the guards the player sees if they
        /// are of one kind.
        CREATURE,
        /// Their count, its word's middle.
        COUNT,
        /// The value of the army there as the player sees it: the monster's or the guards', the
        /// garrison's or the hero's; 0 none or unseen.
        ARMY,
    }

    /// The columns of a row.
    pub const FEATURES: usize = ARMY + 1;
}

/// Writes what `player` sees of `state` at its open `question` over `out` (the module's
/// documentation).
pub fn encode(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    question: &GoalQuestion,
    out: &mut [f32; GOAL_OBSERVATION_LEN],
) {
    out.fill(0.0);
    let seen = observe(state, rules, Viewer::Player(player));
    let eyes = Eyes {
        rules,
        seen: &seen,
        origin: (seen.adventure.hero(question.hero)).map_or(Pos::new(0, 0, 0), |hero| hero.pos),
        question,
    };
    eyes.globals(state, &mut out[GLOBALS..HEROES]);
    eyes.own_heroes(rows(out, HEROES, hero::FEATURES, HERO_ROWS));
    eyes.other_heroes(rows(out, OTHERS, other::FEATURES, OTHER_ROWS));
    eyes.towns(rows(out, TOWNS, town::FEATURES, TOWN_ROWS));
    eyes.goals(rows(out, GOALS, goal::FEATURES, GOAL_ROWS));
}

/// The `count` rows of `features` numbers from `start`.
fn rows(
    out: &mut [f32],
    start: usize,
    features: usize,
    count: usize,
) -> impl Iterator<Item = &mut [f32]> {
    out[start..start + count * features].chunks_exact_mut(features)
}

fn flag(on: bool) -> f32 {
    if on { 1.0 } else { 0.0 }
}

/// A handle + 1.
fn handle(raw: u16) -> f32 {
    f32::from(raw) + 1.0
}

/// A count.
const fn count(n: usize) -> f32 {
    n as f32
}

/// The sides an owner can be on, seen by the player.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Own,
    Ally,
    Enemy,
}

/// The player's view at its question.
struct Eyes<'a> {
    rules: &'a GameRuleset,
    seen: &'a GameObservation,
    /// The asked hero's tile.
    origin: Pos,
    question: &'a GoalQuestion,
}

impl Eyes<'_> {
    /// The side of `owner`.
    fn side(&self, owner: PlayerId) -> Side {
        let team = |player: PlayerId| self.seen.players.get(player.index()).map(|p| p.team);
        if owner == self.seen.viewer {
            Side::Own
        } else if team(owner) == team(self.seen.viewer) {
            Side::Ally
        } else {
            Side::Enemy
        }
    }

    /// Whether the game's rules count `player` a computer.
    fn is_computer(&self, player: PlayerId) -> bool {
        (self.seen.players.get(player.index())).is_some_and(|player| !player.human)
    }

    /// `pos` relative to the asked hero: columns, rows, levels.
    fn relative(&self, pos: Pos) -> [f32; 3] {
        let origin = self.origin;
        [
            f32::from(pos.x) - f32::from(origin.x),
            f32::from(pos.y) - f32::from(origin.y),
            f32::from(pos.level) - f32::from(origin.level),
        ]
    }

    /// How far `pos` is from the asked hero for the order of the rows: another level's after its
    /// own's, then the larger of the columns and the rows between them.
    fn distance(&self, pos: Pos) -> (bool, u16) {
        let origin = self.origin;
        let apart = origin.x.abs_diff(pos.x).max(origin.y.abs_diff(pos.y));
        (origin.level != pos.level, apart)
    }

    /// The parameters of the counts' words.
    fn words(&self) -> Option<&MonsterParams> {
        self.rules.adventure().params().monsters()
    }

    /// The count a word stands for.
    fn middle(&self, word: u8) -> u32 {
        self.words().map_or(1, |words| words.count_middle(word))
    }

    /// The value of `count` of `creature`.
    fn value(&self, creature: CreatureTypeId, count: u32) -> f32 {
        let one = (self.rules.core().creature(creature)).map_or(0, |creature| creature.ai_value);
        (u64::from(one) * u64::from(count)) as f32
    }

    /// The value of `army`.
    fn army(&self, army: &[ArmyStack]) -> f32 {
        let values = army.iter().map(|s| self.value(s.creature, s.count));
        values.sum()
    }

    /// The value of the stacks a view shows, a count it does not tell its word's middle.
    fn shown(&self, stacks: &[GarrisonStackView]) -> f32 {
        let values = stacks.iter().map(|stack| {
            let word = stack.count_word.unwrap_or_default();
            let count = stack.count.unwrap_or_else(|| self.middle(word));
            self.value(stack.creature, count)
        });
        values.sum()
    }

    /// What the game shows of `hero` beside the map.
    fn info(&self, hero: HeroId) -> Option<&HeroInfo> {
        self.seen.heroes.iter().find(|info| info.id == hero)
    }

    /// The tile `object` is visited from.
    fn entrance(object: &ObjectView) -> Option<Pos> {
        Self::entrances(object).next()
    }

    /// The tiles `object` is visited from.
    fn entrances(object: &ObjectView) -> impl Iterator<Item = Pos> + use<> {
        let anchor = object.anchor;
        object.visitable.offsets().filter_map(move |(column, row)| {
            let x = anchor.x.checked_sub(column.into())?;
            let y = anchor.y.checked_sub(row.into())?;
            Some(Pos::new(x, y, anchor.level))
        })
    }

    /// The tile `town` is entered from.
    fn town_entrance(&self, town: &TownView) -> Pos {
        let object = (self.seen.adventure.objects.iter()).find(|o| o.town == Some(town.town));
        object.and_then(Self::entrance).unwrap_or(town.anchor)
    }

    fn globals(&self, state: &GameState, out: &mut [f32]) {
        let (seen, map) = (self.seen, &self.seen.adventure);
        let player = seen.viewer;
        let own = |owner: Option<PlayerId>| owner == Some(player);
        let enemy = |owner: Option<PlayerId>| owner.is_some_and(|o| self.side(o) == Side::Enemy);
        let flags = |on: &dyn Fn(Option<PlayerId>) -> bool| {
            let objects = map.objects.iter().filter(|o| o.town.is_none());
            count(objects.filter(|o| on(o.owner)).count())
        };
        let enemies = (0..=u8::MAX)
            .zip(&seen.players)
            .filter(|(index, other)| {
                other.defeated.is_none() && self.side(PlayerId::new(*index)) == Side::Enemy
            })
            .map(|(_, other)| other);
        let mine = map.heroes.iter().filter(|h| h.owner == player).count();
        for (at, value) in [
            (global::DAY, seen.day as f32),
            (global::WEEKDAY, f32::from(state.weekday(self.rules).get())),
            (
                global::DIFFICULTY,
                f32::from(state.adventure().difficulty()),
            ),
            (global::OWN_HEROES, count(mine + map.garrison_heroes.len())),
            (
                global::OWN_TOWNS,
                count(seen.towns.iter().filter(|t| own(t.owner)).count()),
            ),
            (global::OWN_OBJECTS, flags(&own)),
            (global::OTHER_HEROES, count(map.heroes.len() - mine)),
            (global::SEEN_TOWNS, count(seen.towns.len())),
            (global::ENEMY_OBJECTS, flags(&enemy)),
            (global::ENEMIES, count(enemies.clone().count())),
            (
                global::COMPUTERS,
                count(enemies.filter(|enemy| !enemy.human).count()),
            ),
            (
                global::DAYS_WITHOUT_TOWN,
                (seen.days_without_town).map_or(0.0, |days| f32::from(days) + 1.0),
            ),
            (global::OBELISKS_VISITED, f32::from(seen.obelisks.visited)),
            (global::OBELISKS, f32::from(seen.obelisks.numbered)),
            (
                global::EXPLORED,
                map.explored.iter().map(|w| w.count_ones() as f32).sum(),
            ),
            (global::WIDTH, f32::from(map.width)),
            (global::HEIGHT, f32::from(map.height)),
            (global::LEVELS, f32::from(map.levels)),
            (global::ROWS, count(self.question.rows())),
            (global::DROPPED, self.question.dropped as f32),
        ] {
            out[at] = value;
        }
        let income = state.day_income(self.rules, player, false);
        for (start, amounts) in [
            (global::TREASURY, &seen.treasury),
            (global::INCOME, &income),
        ] {
            for (out, &amount) in out[start..start + RESOURCES].iter_mut().zip(amounts) {
                *out = amount as f32;
            }
        }
    }

    /// The player's heroes: the asked one, the others on the map in its list's order, those in its
    /// towns' garrisons.
    fn own_heroes<'o>(&self, rows: impl Iterator<Item = &'o mut [f32]>) {
        let map = &self.seen.adventure;
        let asked = self.question.hero;
        let others = self.seen.hero_list.iter().filter(|&&hero| hero != asked);
        let on_map = std::iter::once(&asked).chain(others).filter_map(|&hero| {
            let view = map.hero(hero)?;
            Some((hero, view.pos, view.own.as_ref()?, (false, view.boat)))
        });
        let garrisons = map.garrison_heroes.iter().filter_map(|hero| {
            let town = self.seen.towns.iter().find(|t| t.town == hero.town)?;
            Some((hero.id, self.town_entrance(town), &hero.own, (true, None)))
        });
        for ((id, pos, own, (garrison, boat)), out) in on_map.chain(garrisons).zip(rows) {
            self.own_hero((self.info(id), pos, own), out);
            out[hero::ASKED] = flag(id == asked);
            out[hero::GARRISON] = flag(garrison);
            out[hero::BOAT] = flag(boat.is_some());
        }
    }

    fn own_hero(&self, (info, pos, own): (Option<&HeroInfo>, Pos, &OwnHeroView), out: &mut [f32]) {
        out[hero::PRESENT] = 1.0;
        out[hero::DX..=hero::DLEVEL].copy_from_slice(&self.relative(pos));
        if let Some(info) = info {
            out[hero::TYPE] = handle(info.hero_type.raw());
            if let Some(details) = &info.details {
                out[hero::LEVEL] = f32::from(details.level);
                out[hero::MANA] = f32::from(details.mana);
            }
            if let Some(facts) = &info.facts {
                out[hero::ATTACK..=hero::KNOWLEDGE].copy_from_slice(&facts.primary.map(f32::from));
                out[hero::MORALE] = f32::from(facts.morale);
                out[hero::LUCK] = f32::from(facts.luck);
                out[hero::MANA_MAX] = f32::from(facts.mana_max);
            }
        }
        out[hero::MOVEMENT] = own.movement as f32;
        out[hero::MOVEMENT_MAX] = own.max_movement as f32;
        out[hero::ARMY] = self.army(&own.army);
        out[hero::STACKS] = count(own.army.len());
        let speeds = (own.army.iter()).filter_map(|s| self.rules.core().creature(s.creature));
        let slowest = speeds.map(|creature| creature.speed).min();
        out[hero::SPEED] = slowest.map_or(0.0, f32::from);
    }

    /// The other players' heroes, the nearest first.
    fn other_heroes<'o>(&self, rows: impl Iterator<Item = &'o mut [f32]>) {
        let heroes = self.seen.adventure.heroes.iter();
        let mut heroes: Vec<&HeroView> = heroes.filter(|h| h.owner != self.seen.viewer).collect();
        heroes.sort_by_key(|hero| (self.distance(hero.pos), hero.id));
        for (hero, out) in heroes.into_iter().zip(rows) {
            out[other::PRESENT] = 1.0;
            out[other::ENEMY] = flag(self.side(hero.owner) == Side::Enemy);
            out[other::COMPUTER] = flag(self.is_computer(hero.owner));
            out[other::DX..=other::DLEVEL].copy_from_slice(&self.relative(hero.pos));
            out[other::BOAT] = flag(hero.boat.is_some());
            let Some(info) = self.info(hero.id) else {
                continue;
            };
            out[other::TYPE] = handle(info.hero_type.raw());
            let Some(quick) = &info.quick else { continue };
            out[other::SEEN] = f32::from(quick.level);
            out[other::ARMY] = self.shown(&quick.stacks);
            out[other::STACKS] = count(quick.stacks.len());
            if let Some(facts) = &quick.facts {
                out[other::ATTACK..=other::KNOWLEDGE]
                    .copy_from_slice(&facts.primary.map(f32::from));
            }
        }
    }

    /// The towns, the player's own first, then the nearest.
    fn towns<'o>(&self, rows: impl Iterator<Item = &'o mut [f32]>) {
        let viewer = Some(self.seen.viewer);
        let mut towns: Vec<(&TownView, Pos)> = (self.seen.towns.iter())
            .map(|town| (town, self.town_entrance(town)))
            .collect();
        towns.sort_by_key(|&(town, pos)| {
            (Reverse(town.owner == viewer), self.distance(pos), town.town)
        });
        let core = self.rules.core();
        let gold = |&&(resource, _): &&(ResourceId, u32)| {
            usize::from(resource.raw()) + 1 == core.resources().len()
        };
        for ((view, pos), out) in towns.into_iter().zip(rows) {
            out[town::PRESENT] = 1.0;
            self.mark_side(view.owner, &mut out[town::OWN..=town::ENEMY]);
            out[town::DX..=town::DLEVEL].copy_from_slice(&self.relative(pos));
            out[town::FACTION] = handle(view.faction.raw());
            out[town::FORT] = f32::from(view.fort as u8);
            out[town::CAPITOL] = flag(view.capitol);
            out[town::BUILT] = flag(view.built_today);
            out[town::SEEN] = f32::from(view.garrison.level);
            out[town::ARMY] = self.shown(&view.garrison.stacks);
            out[town::STACKS] = count(view.garrison.stacks.len());
            if let Some(facts) = &view.owner_facts {
                out[town::HALL] = f32::from(facts.hall);
                let gold = facts.income.iter().find(gold);
                out[town::GOLD] = gold.map_or(0.0, |&(_, amount)| amount as f32);
                out[town::GARRISON_HERO] = flag(facts.garrison_hero && view.owner == viewer);
            }
            if view.owner == viewer {
                out[town::HIRE] = self.for_hire(view);
            }
        }
    }

    /// The value of the creatures `view`'s dwellings hold.
    fn for_hire(&self, view: &TownView) -> f32 {
        let part = self.rules.towns();
        let (Some(record), Some(buildings)) = (part.town(view.faction), &view.buildings) else {
            return 0.0;
        };
        let held = buildings.available.as_slice().iter().enumerate();
        held.filter_map(|(at, &held)| {
            let creature = part.index_creature(record, at)?;
            Some(self.value(creature, held.into()))
        })
        .sum()
    }

    /// The three flags of `owner`'s side: own, ally, enemy; none for nobody's.
    fn mark_side(&self, owner: Option<PlayerId>, out: &mut [f32]) {
        if let Some(owner) = owner {
            out[self.side(owner) as usize] = 1.0;
        }
    }

    /// The question's rows.
    fn goals<'o>(&self, rows: impl Iterator<Item = &'o mut [f32]>) {
        let question = self.question;
        // What a visit from a tile meets: the last object of the map's order that is entered there,
        // as the game's own look-up has it.
        let entered: BTreeMap<Pos, &ObjectView> = (self.seen.adventure.objects.iter())
            .flat_map(|object| Self::entrances(object).map(move |pos| (pos, object)))
            .collect();
        let own = question.own.as_ref();
        for (row, out) in rows.enumerate().take(question.rows()) {
            out[goal::PRESENT] = 1.0;
            let place = match row {
                OWN => own,
                STAY => None,
                _ => question.places.get(row - PLACES),
            };
            let Some(place) = place else {
                out[goal::STAY] = 1.0;
                out[goal::CHOICE] = flag(own.is_none());
                continue;
            };
            out[goal::CHOICE] = flag(own.is_some_and(|own| own.pos == place.pos));
            self.goal(place, entered.get(&place.pos).copied(), out);
        }
    }

    fn goal(&self, place: &Goal, object: Option<&ObjectView>, out: &mut [f32]) {
        let map = &self.seen.adventure;
        out[goal::LAST] = flag(self.question.last == Some(place.pos));
        out[goal::DX..=goal::DLEVEL].copy_from_slice(&self.relative(place.pos));
        for (at, value) in [
            (goal::COST, place.cost as f32),
            (goal::DAYS, place.days as f32),
        ] {
            out[at] = value;
        }
        for (at, lost, value) in [
            (goal::VALUE, goal::VALUE_LOST, place.value),
            (goal::DANGER, goal::DANGER_LOST, place.danger),
            (goal::FIGHT, goal::FIGHT_LOST, place.fight),
        ] {
            if value < LOST {
                out[lost] = 1.0;
            } else {
                out[at] = value as f32;
            }
        }
        // The hero itself stands on its Grail target, no goal of its own.
        let hero = (map.heroes.iter()).find(|h| h.pos == place.pos && h.id != self.question.hero);
        if let Some(hero) = hero {
            out[goal::HERO] = 1.0;
            self.mark_side(Some(hero.owner), &mut out[goal::OWN..=goal::ENEMY]);
            let quick = self.info(hero.id).and_then(|info| info.quick.as_ref());
            out[goal::ARMY] = match (&hero.own, quick) {
                (Some(own), _) => self.army(&own.army),
                (None, Some(quick)) => self.shown(&quick.stacks),
                (None, None) => 0.0,
            };
        } else if map.boats.iter().any(|boat| boat.tile == place.pos) {
            out[goal::BOAT] = 1.0;
        } else if let Some(object) = object {
            self.object(object, out);
        } else {
            out[goal::OPEN] = 1.0;
        }
    }

    /// The columns of the object a goal's tile enters.
    fn object(&self, object: &ObjectView, out: &mut [f32]) {
        let (seen, map) = (self.seen, &self.seen.adventure);
        let named = (object.object_type, object.anchor);
        out[goal::OBJECT] = handle(object.object_type.raw());
        out[goal::TOWN] = flag(object.town.is_some());
        self.mark_side(object.owner, &mut out[goal::OWN..=goal::ENEMY]);
        let marks = (map.hero(self.question.hero))
            .and_then(|hero| hero.own.as_ref())
            .is_some_and(|own| own.marks.contains(&named));
        let known = (map.known.iter()).any(|known| (known.object_type, known.anchor) == named);
        out[goal::VISITED] = flag(object.visited || known || marks);
        let guards = object.guards.as_ref();
        let group = (object.monster.as_ref())
            .map(|monster| (Some(monster.creature), monster.count_word))
            .or_else(|| guards.map(|guards| (guards.creature, guards.count_word)));
        if let Some((creature, word)) = group {
            let middle = self.middle(word);
            out[goal::COUNT] = middle as f32;
            if let Some(creature) = creature {
                out[goal::CREATURE] = handle(creature.raw());
                out[goal::ARMY] = self.value(creature, middle);
            }
        }
        // The exact stacks of its own guards, a town's garrison, a map garrison's.
        let town = seen
            .towns
            .iter()
            .find(|town| Some(town.town) == object.town);
        let garrison = (seen.garrisons.iter())
            .find(|garrison| (garrison.object_type, garrison.anchor) == named)
            .map(|garrison| &garrison.garrison);
        if let Some(army) = guards.and_then(|guards| guards.army.as_ref()) {
            out[goal::ARMY] = self.army(army);
        } else if let Some(garrison) = town.map(|town| &town.garrison).or(garrison) {
            out[goal::ARMY] = self.shown(&garrison.stacks);
        }
    }
}
