//! The env on the town map (E09 T9c, the town epic's design note §18; exit criterion 7): the
//! committed `fixtures/maps/e09-towns-36.h3m` (`h3-map`'s `tests/towns_map.rs` lays it out: eight
//! towns of every kind the import reads, red's and blue's main towns, a garrison of random stacks,
//! a visitor). A hero enters a town by a move onto its entrance, which captures an undefended one
//! (TWN-CAP-001) or opens a siege (TWN-SIE-001, -002) the battle encoding plays; since E09 T19c1
//! (encoding v9) a town's owner builds with the entry `BUILD` (its town's entrance in the tile
//! head, the building in the building head; TWN-BLD-001), and since E09 T27 (encoding v10) it
//! recruits with `RECRUIT` (the same heads; TWN-REC-001, -002), the dialog's purchases its hire
//! entries, and since E09 T38a2 (encoding v12) it hires with `TAVERN_HIRE` (the town's entrance in
//! the tile head; TWN-TAV-003). Each of the towns' features has a script on the map, its setup
//! made to need no particular seed ([`Watched::script`]): an undefended capture, the sieges, a
//! build, a purchase into the garrison, a hire at the Tavern, the visitor's purchases and the market
//! window; one random game ([`play`]) runs to the day limit with the masks agreeing with the game.
//! The golden replays `towns-s173-d21`, `-s1702-d21` and `-s3435-d21` keep three random games of
//! E09 T9a as their commands; the main property `steps_agree_with_the_masks_and_the_game` aims
//! moves at the towns' entrances ([`entrances`]).

use h3_adventure::{AdventureEvent, AdventureEventKind, Pos};
use h3_contracts::{BattleResult, BattleSide, HeroId, TownId};
use h3_game::GameEvent;

use super::*;

const TOWNS: &[u8] = include_bytes!("../../../../../fixtures/maps/e09-towns-36.h3m");

/// The town map's setup at `difficulty`.
pub(super) fn town_setup(rules: &GameRuleset, difficulty: u8) -> Arc<GameSetup> {
    let m = h3_map::read(TOWNS, &h3_map::Limits::default()).unwrap();
    let mut setup = h3_map::import(&m, rules).unwrap();
    setup.difficulty = difficulty;
    Arc::new(setup)
}

/// The entrances of `state`'s towns, in `TownId` order.
pub(super) fn entrances(state: &GameState) -> Vec<Pos> {
    let map = state.adventure().map();
    map.towns()
        .iter()
        .filter_map(|&index| map.objects()[index].entrance(map))
        .collect()
}

/// What a game on the town map did with its towns, counted from the steps' events.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Played {
    /// Towns captured undefended: a `TownCaptured` that follows no siege won there (TWN-CAP-001).
    undefended: u32,
    /// Battles opened on a town's entrance: sieges (TWN-SIE-003).
    sieges: u32,
    /// Sieges whose step merged the garrison into the defending visitor's army before the battle
    /// (`StackChanged` before `BattleStarted`; TWN-SIE-002).
    merged: u32,
    /// Sieges the attacker won.
    won: u32,
    /// Towns captured after a siege won, in its step or, with the winner's level-up open, in its
    /// answer's (TWN-CAP-003).
    taken: u32,
    /// Sieges the attacker lost.
    lost: u32,
    /// Buildings built by their owners' commands (TWN-BLD-001: a `TownBuilt` of no town event).
    built: u32,
    /// Town hire dialogs opened (E09 T27, TWN-REC-001: a `HireOpened` into a town's garrison).
    recruited: u32,
    /// Purchases into a town's garrison (a garrison's `StackChanged` in a step with no battle).
    bought: u32,
    /// Tavern heroes hired at a town (E09 T38a2, TWN-TAV-003: a `HeroHired` of a slot).
    hired: u32,
    /// Spell books bought at a town's Mage Guild (E09 T49b, TWN-GLD-007: an accepted
    /// [`SPELL_BOOK`] action).
    books: u32,
    /// Market windows opened at a town (E09 T58a2, TWN-MKT-002: a `MarketOpened` at a town's
    /// place, by an accepted [`TOWN_MARKET`] action).
    markets: u32,
    /// Answers accepted in a town's market window but its `Leave` (a trade, a sale or a purchase
    /// by the market's entries).
    traded: u32,
    /// War machines bought at a town (E09 T59a, TWN-SMT-001: an accepted [`WAR_MACHINE`] action).
    machines: u32,
    /// Boats built at a town's Shipyard (E09 T59a, TWN-SHY-001: an accepted [`TOWN_BOAT`]
    /// action).
    boats: u32,
}

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The seats of a game on the town map.
const SEATS: [Seat; 3] = [Seat::Player(RED), Seat::Player(BLUE), Seat::Neutral];

/// The map's heroes and towns the scripts use, by their index in its setup (`h3-map`'s
/// `tests/towns_map.rs`): red's Orrin, Valeska and Sorsha, blue's Yog, who stands on the Tower's
/// entrance; red's random town, the neutral Inferno and Necropolis and blue's Tower.
const ORRIN: usize = 0;
const VALESKA: usize = 1;
const SORSHA: usize = 2;
const YOG: usize = 4;
const OWN: usize = 1;
const INFERNO: usize = 2;
const NECROPOLIS: usize = 3;
const TOWER: usize = 6;

/// A game on the town map through the env, each step checked and what it did with the towns
/// counted ([`Self::step`]).
struct Watched {
    env: AdventureEnv,
    played: Played,
    /// The town of the siege in progress.
    siege: Option<TownId>,
    /// The town of the last siege won, until it is captured.
    beaten: Option<TownId>,
}

impl Watched {
    /// The game of `seed` on `setup` to its day limit `days`.
    fn new(setup: Arc<GameSetup>, seed: u64, days: u32) -> Self {
        Self {
            env: AdventureEnv::new(FAITHFUL.clone(), setup, seed, days)
                .unwrap()
                .endless(),
            played: Played::default(),
            siege: None,
            beaten: None,
        }
    }

    /// A script's game: the town map with `edit` made to its setup (what the script's feature
    /// needs, so that it rests on no seed), every seat's masks checked against the game.
    fn script(edit: impl FnOnce(&mut GameSetup)) -> Self {
        let mut setup = GameSetup::clone(&town_setup(&FAITHFUL, 1));
        edit(&mut setup);
        let game = Self::new(Arc::new(setup), 1, 0);
        game.check();
        game
    }

    /// Every seat's masks agree with the game.
    fn check(&self) {
        for seat in SEATS {
            check_masks(&self.env, seat).unwrap();
        }
    }

    /// A script's step ([`Self::step`]), every seat's masks checked after it.
    fn act(&mut self, seat: impl Into<Seat>, action: Action) {
        self.step(seat.into(), action);
        self.check();
    }

    /// Steps `action` of `seat`: it is legal by the masks and accepted, and only the day limit
    /// ends the episode. Counts what it did with the towns; a captured town is its new owner's in
    /// its observation at once, and a town built in offers no other build that day (TWN-BLD-004:
    /// its entrance out of `BUILD`'s tile mask).
    fn step(&mut self, seat: Seat, action: Action) {
        assert!(
            legal_by_masks(&self.env, seat, action),
            "{seat:?} {action:?}"
        );
        let trading = seat
            .player()
            .and_then(|player| self.env.state().market(player))
            .is_some_and(|visit| matches!(visit.place, h3_game::MarketPlace::Town(_)));
        let mut events = Vec::new();
        let result = self.env.step_with(seat, action, &mut events).unwrap();
        let over = self.env.is_done();
        assert_eq!((result.done, result.truncated), (over, over));
        let entry = match action {
            Action::Adventure(a) => a.entry,
            Action::Battle(_) => ENTRY_COUNT,
        };
        let played = &mut self.played;
        played.books += u32::from(entry == SPELL_BOOK);
        played.machines += u32::from((WAR_MACHINE..TOWN_BOAT).contains(&entry));
        played.boats += u32::from(entry == TOWN_BOAT);
        played.traded += u32::from(trading && action != Action::map(DECLINE, 0));
        let battle = events
            .iter()
            .any(|e| matches!(e, GameEvent::BattleStarted { .. }));
        // Whether the step told a stack's change before the event at hand.
        let mut changed = false;
        for event in &events {
            self.count(event, battle, changed);
            changed |= matches!(event, GameEvent::StackChanged { .. });
        }
    }

    /// Counts an event of a step, which started a `battle` or not and had already told a stack's
    /// change (`changed`) or not ([`Self::step`]).
    fn count(&mut self, event: &GameEvent, battle: bool, changed: bool) {
        let (env, played) = (&self.env, &mut self.played);
        match *event {
            GameEvent::StackChanged { at, .. } => {
                let garrison = matches!(at.army, h3_game::ArmyRef::Garrison(_));
                played.bought += u32::from(garrison && !battle);
            }
            GameEvent::HireOpened {
                target: h3_game::HireTarget::Garrison(_),
                ..
            } => {
                played.recruited += 1;
            }
            GameEvent::MarketOpened {
                place: h3_game::MarketSeen::Town(_),
                ..
            } => {
                played.markets += 1;
            }
            GameEvent::HeroHired { slot: Some(_), .. } => {
                played.hired += 1;
            }
            GameEvent::BattleStarted { tile, .. } => {
                self.siege = env.state().adventure().map().town_at(tile);
                played.sieges += u32::from(self.siege.is_some());
                played.merged += u32::from(self.siege.is_some() && changed);
            }
            GameEvent::BattleEnded { result, .. } if self.siege.is_some() => {
                // The attacker is side 0: it won when the defender fell, fled or yielded.
                let won = matches!(
                    result,
                    BattleResult::Victory(BattleSide::Attacker)
                        | BattleResult::Retreat(BattleSide::Defender)
                        | BattleResult::Surrender(BattleSide::Defender)
                );
                played.won += u32::from(won);
                played.lost += u32::from(!won);
                self.beaten = self.siege.take().filter(|_| won);
            }
            GameEvent::TownBuilt {
                player,
                town,
                event: None,
                ..
            } => {
                played.built += 1;
                let mut tiles = Vec::new();
                env.tile_mask(player, BUILD, &mut tiles);
                let gate = town_tile(env.state(), town).unwrap() as usize;
                assert!(!tiles[gate], "{town:?} built twice a day");
            }
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::TownCaptured { town, owner, .. },
                ..
            }) => {
                let taken = self.beaten == Some(town);
                self.beaten = self.beaten.filter(|_| !taken);
                played.taken += u32::from(taken);
                played.undefended += u32::from(!taken);
                assert_eq!(owner_seen(env, owner, town), Some(owner));
            }
            _ => {}
        }
    }

    /// Red's hero of the setup's index `hero` moves onto `to`.
    fn walk(&mut self, hero: usize, to: Pos) {
        let state = self.env.state();
        let id = hero_id(hero);
        let slot = (0..HERO_SLOTS)
            .find(|&slot| hero_in_slot(state, RED, slot) == Some(id))
            .unwrap();
        let tile = tile_index(state, to).unwrap();
        self.act(RED, Action::move_to(slot, tile));
    }

    /// Plays the open siege to its end: the side to act strikes the first enemy it can, else
    /// defends.
    fn fight(&mut self) {
        // The scripts' sieges end by the strong side's first blows; the bound only stops a loop.
        for _ in 0..32 {
            if self.siege.is_none() {
                return;
            }
            let seat = self.env.to_move().next().unwrap();
            let (state, rules) = (self.env.state(), self.env.rules().battle());
            let (battle, side) = action::battle_of(state, seat).unwrap();
            let mut legal = LegalCommands::new();
            h3_battle::legal_commands(battle, rules, side, &mut legal);
            let blow = legal
                .iter()
                .find(|c| matches!(c, h3_battle::Command::Attack { .. }))
                .copied()
                .unwrap_or(h3_battle::Command::Defend);
            let action = battle::encode(battle, rules, blow).unwrap();
            self.act(seat, Action::Battle(action));
        }
        panic!("the siege goes on");
    }

    /// The first command listed for red that `wanted` takes, as its action.
    fn listed(&self, wanted: impl Fn(&GameCommand) -> bool) -> Option<Action> {
        let (state, rules) = (self.env.state(), self.env.rules());
        let command = legal_commands(state, rules, Actor::Player(RED))
            .into_iter()
            .find(wanted)?;
        Some(action::encode(state, rules, RED, &command).unwrap())
    }
}

/// The hero of the setup's index `hero`.
fn hero_id(hero: usize) -> HeroId {
    HeroId::new(u16::try_from(hero).unwrap())
}

/// The town of the setup's index `town`.
fn town_id(town: usize) -> TownId {
    TownId::new(u16::try_from(town).unwrap())
}

/// The owner of `town` in `player`'s observation.
fn owner_seen(env: &AdventureEnv, player: PlayerId, town: TownId) -> Option<PlayerId> {
    let view = env.observation(player);
    view.towns.iter().find(|t| t.town == town).unwrap().owner
}

fn creature(key: &str) -> h3_content::CreatureTypeId {
    FAITHFUL.core().creature_by_key(key).unwrap()
}

/// A stack of a script's: its creature's key and its count.
type Stack = (&'static str, u32);

/// The garrison a siege's script merges into the visitor's army.
const GREMLIN: Stack = ("base:gremlin", 1);

/// The stacks of a siege's attacker and defender, so uneven that whoever strikes first the battle
/// goes as asked: `won` by the attacker or lost.
fn sides(won: bool) -> [Stack; 2] {
    let (strong, weak) = (("base:archangel", 10), ("base:pikeman", 1));
    if won { [strong, weak] } else { [weak, strong] }
}

/// An army of one stack.
fn army((key, count): Stack) -> h3_game::HeroArmy {
    h3_game::HeroArmy::Custom(vec![h3_contracts::ArmyStack {
        slot: 0,
        creature: creature(key),
        count,
    }])
}

/// A garrison of one stack.
fn garrison((key, count): Stack) -> Option<Vec<h3_towns::GarrisonStack>> {
    Some(vec![h3_towns::GarrisonStack {
        slot: 0,
        creature: h3_towns::GarrisonCreature::Creature(creature(key)),
        count,
    }])
}

/// Red's random town made a Castle with the buildings of the map's `slots`, its garrison empty
/// and Valeska, a Knight without a spell book, on its entrance.
fn own_castle(setup: &mut GameSetup, slots: &[u8]) {
    let castle = FAITHFUL.core().faction_by_key("base:castle").unwrap();
    let town = &mut setup.towns[OWN];
    town.faction = h3_towns::TownFaction::Fixed(castle);
    town.buildings = h3_towns::BuildingsSetup::Custom {
        built: slots
            .iter()
            .copied()
            .fold(h3_towns::SlotSet::EMPTY, h3_towns::SlotSet::with),
        forbidden: h3_towns::SlotSet::EMPTY,
    };
    town.garrison = Some(Vec::new());
    setup.heroes[VALESKA].pos = Pos::new(7, 12, 0);
}

/// Plays the town map with the env's random agent (as `random_rollout` and `h3 adventure run
/// --seed N --agent-seed N`) to its day limit `days`, each step checked ([`Watched::step`]) and
/// the masks against the game before it: every seat's battle masks at every step, the map's (each
/// hero's reach over the map, nearly all of the cost in a debug build) of the acting seat at every
/// sixteenth and of every seat at every forty-eighth. The scripts check every seat's around their
/// towns' features, the main property (`steps_agree_with_the_masks_and_the_game`) at every step.
fn play(seed: u64, days: u32) -> Watched {
    let mut game = Watched::new(town_setup(&FAITHFUL, 1), seed, days);
    let mut rng = Rng::for_stream(seed, StreamId::AGENT);
    loop {
        let env = &game.env;
        let Some(seat) = env.to_move().next() else {
            return game;
        };
        let steps = env.steps();
        for other in SEATS {
            let map = steps.is_multiple_of(48) || other == seat && steps.is_multiple_of(16);
            if map || env.phase(other) == Phase::Battle {
                check_masks(env, other).unwrap();
            } else {
                check_battle_masks(env, other).unwrap();
            }
        }
        let action = choose(env, seat, &mut rng);
        game.step(seat, action);
    }
}

/// A random game on the town map to its end of days (three weeks), on a seed like any other: what
/// every game shows. The masks agree with the game before each step ([`play`]), each chosen action
/// is legal by them and accepted ([`Watched::step`]), every siege opened ends won or lost, no town
/// builds a boat (none of the map's has a boat spot, TWN-SHY-001), and the game ends on the day
/// after the limit with no seat to move. What a game does with its towns depends on its seed, so
/// this test asks for none of it: each feature has its script below.
#[test]
fn the_env_plays_the_town_map_to_its_end_of_days() {
    let Watched { env, played, .. } = play(1, 21);
    assert!(env.is_done());
    assert_eq!((env.day(), env.to_move().count()), (22, 0));
    assert_eq!(
        env.fork().step(RED, Action::end_turn()),
        Err(StepError::EpisodeOver)
    );
    assert_eq!(played.won + played.lost, played.sieges, "{played:?}");
    let map = env.state().adventure().map();
    assert!((0..map.towns().len()).all(|t| map.town_boat_spot(town_id(t)).is_none()));
    assert_eq!(played.boats, 0, "{played:?}");
}

/// Valeska, two steps from the neutral Necropolis, whose garrison is empty, walks onto its
/// entrance: captured without a battle (TWN-CAP-001), red's in red's observation at once.
#[test]
fn an_undefended_town_is_captured_by_the_move_onto_its_entrance() {
    let mut game = Watched::script(|setup| setup.heroes[VALESKA].pos = Pos::new(12, 20, 0));
    let town = town_id(NECROPOLIS);
    assert_eq!(owner_seen(&game.env, RED, town), None);
    let gate = entrances(game.env.state())[NECROPOLIS];
    game.walk(VALESKA, gate);
    let undefended = Played {
        undefended: 1,
        ..Played::default()
    };
    assert_eq!(game.played, undefended);
    assert_eq!(owner_seen(&game.env, RED, town), Some(RED));
}

/// A siege against a garrison alone, the neutral Inferno's (the neutral seat plays it), won and
/// lost: Orrin stands beside its entrance, ten Archangels against a Pikeman ([`sides`]).
/// Won, the town is captured after the battle (TWN-CAP-003), no undefended capture; lost, it stays
/// neutral and Orrin leaves the map.
#[test]
fn a_siege_against_a_garrison_alone_is_won_or_lost() {
    for won in [true, false] {
        let [red, theirs] = sides(won);
        let mut game = Watched::script(|setup| {
            setup.heroes[ORRIN].pos = Pos::new(18, 6, 0);
            setup.heroes[ORRIN].army = army(red);
            setup.towns[INFERNO].garrison = garrison(theirs);
        });
        let gate = entrances(game.env.state())[INFERNO];
        game.walk(ORRIN, gate);
        assert_eq!(game.siege, Some(town_id(INFERNO)));
        game.fight();
        let siege = Played {
            sieges: 1,
            won: u32::from(won),
            taken: u32::from(won),
            lost: u32::from(!won),
            ..Played::default()
        };
        assert_eq!(game.played, siege);
        let owner = owner_seen(&game.env, RED, town_id(INFERNO));
        assert_eq!(owner, won.then_some(RED));
        let orrin = game.env.state().adventure().hero(hero_id(ORRIN));
        assert_eq!(orrin.is_some(), won);
    }
}

/// A siege against a visitor, blue's Yog in the Tower, won and lost: Sorsha stands beside the
/// entrance, ten Archangels against a Pikeman ([`sides`]). The step that opens the battle first
/// merges the garrison, a Gremlin, into Yog's free slot (TWN-SIE-002). Won, the experience for Yog
/// gives Sorsha a level, and the Tower is captured once she has chosen her skill (TWN-CAP-003);
/// lost, it stays blue's, the Gremlin in Yog's army.
#[test]
fn a_siege_against_a_visitor_merges_the_garrison_and_is_won_or_lost() {
    for won in [true, false] {
        let [red, theirs] = sides(won);
        let mut game = Watched::script(|setup| {
            setup.heroes[SORSHA].pos = Pos::new(28, 11, 0);
            setup.heroes[SORSHA].army = army(red);
            setup.heroes[SORSHA].details.experience = Some(500);
            setup.heroes[YOG].army = army(theirs);
            setup.towns[TOWER].garrison = garrison(GREMLIN);
        });
        let gate = entrances(game.env.state())[TOWER];
        game.walk(SORSHA, gate);
        assert_eq!(game.siege, Some(town_id(TOWER)));
        let adventure = game.env.state().adventure();
        let index = adventure.map().towns()[TOWER];
        assert_eq!(adventure.town_garrison(index), Some(&[][..]));
        let held = |stacks: &[h3_contracts::ArmyStack]| {
            stacks
                .iter()
                .map(|s| (s.creature, s.count))
                .collect::<Vec<_>>()
        };
        let merged = [theirs, GREMLIN].map(|(key, count)| (creature(key), count));
        let yog = |game: &Watched| {
            let hero = game.env.state().adventure().hero(hero_id(YOG));
            hero.map(|hero| held(&hero.army))
        };
        assert_eq!(yog(&game).as_deref(), Some(&merged[..]));
        game.fight();
        assert_eq!(game.env.state().level_up(RED).is_some(), won);
        if won {
            assert_eq!(game.played.taken, 0);
            game.act(RED, Action::first());
        }
        let siege = Played {
            sieges: 1,
            merged: 1,
            won: u32::from(won),
            taken: u32::from(won),
            lost: u32::from(!won),
            ..Played::default()
        };
        assert_eq!(game.played, siege);
        let owner = owner_seen(&game.env, RED, town_id(TOWER));
        assert_eq!(owner, Some(if won { RED } else { BLUE }));
        assert_eq!(yog(&game).as_deref(), (!won).then_some(&merged[..]));
    }
}

/// Red builds in each of its two towns on day 1, each town once ([`Watched::step`]; TWN-BLD-001,
/// TWN-BLD-004), after which no build is listed; the next day the first builds again.
#[test]
fn a_town_builds_once_a_day_and_again_the_next() {
    let mut game = Watched::script(|_| ());
    let build = |c: &GameCommand| matches!(c, GameCommand::Town(TownCommand::Build { .. }));
    let first = game.listed(build).unwrap();
    game.act(RED, first);
    let second = game.listed(build).unwrap();
    game.act(RED, second);
    assert_eq!(game.listed(build), None);
    game.act(RED, Action::end_turn());
    game.act(BLUE, Action::end_turn());
    let next = game.listed(build).unwrap();
    game.act(RED, next);
    let built = Played {
        built: 3,
        ..Played::default()
    };
    assert_eq!(game.played, built);
}

/// Red opens the hire dialog of its Castle's Guardhouse (TWN-REC-001) and buys: the Pikemen join
/// the town's empty garrison, though a hero visits, and the dialog, sold out, closes.
#[test]
fn a_towns_hire_dialog_buys_into_its_garrison() {
    let mut game = Watched::script(|setup| own_castle(setup, &[22]));
    let town = town_id(OWN);
    let dialog = game
        .listed(
            |c| matches!(*c, GameCommand::Town(TownCommand::Recruit { town: t, .. }) if t == town),
        )
        .unwrap();
    game.act(RED, dialog);
    game.act(RED, Action::hire(0));
    let bought = Played {
        recruited: 1,
        bought: 1,
        ..Played::default()
    };
    assert_eq!(game.played, bought);
    assert!(game.env.state().hire_dialog(RED).is_none());
    let adventure = game.env.state().adventure();
    let garrison = adventure.town_garrison(adventure.map().towns()[OWN]);
    let stacks: Vec<_> = garrison.unwrap().iter().map(|s| s.creature).collect();
    assert_eq!(stacks, [creature("base:pikeman")]);
}

/// Red hires a hero at a town's Tavern (TWN-TAV-003): one more on its list.
#[test]
fn a_tavern_hero_is_hired_at_a_town() {
    let mut game = Watched::script(|_| ());
    let heroes = |game: &Watched| game.env.state().adventure().hero_list(RED).len();
    let before = heroes(&game);
    let hire = |c: &GameCommand| matches!(c, GameCommand::Town(TownCommand::Hire { .. }));
    let hire = game.listed(hire).unwrap();
    game.act(RED, hire);
    let hired = Played {
        hired: 1,
        ..Played::default()
    };
    assert_eq!((game.played, heroes(&game)), (hired, before + 1));
}

/// Valeska, visiting red's Castle, buys a spell book at its Mage Guild (TWN-GLD-007) and a
/// Ballista at its Blacksmith (TWN-SMT-001), each offered no second time; then red opens the
/// Castle's market window, trades one lot and leaves it (TWN-MKT-002).
#[test]
fn a_visitor_is_served_at_its_town_and_the_market_window_trades() {
    let mut game = Watched::script(|setup| own_castle(setup, &[7, 8, 11]));
    let gate = town_tile(game.env.state(), town_id(OWN)).unwrap();
    for purchase in [Action::spell_book(gate), Action::war_machine(gate, 0)] {
        game.act(RED, purchase);
        assert!(!legal_by_masks(&game.env, RED.into(), purchase));
    }
    let mut played = Played {
        books: 1,
        machines: 1,
        ..Played::default()
    };
    assert_eq!(game.played, played);
    game.act(RED, Action::town_market(gate));
    let treasury = |game: &Watched| game.env.state().treasury(RED).unwrap().to_vec();
    let before = treasury(&game);
    let trade = |c: &GameCommand| {
        matches!(
            c,
            GameCommand::Answer(h3_game::Answer::Market(h3_game::MarketAnswer::Trade { .. }))
        )
    };
    let trade = game.listed(trade).unwrap();
    game.act(RED, trade);
    assert_ne!(treasury(&game), before);
    game.act(RED, Action::decline());
    assert!(game.env.state().market(RED).is_none());
    played.markets = 1;
    played.traded = 1;
    assert_eq!(game.played, played);
}

/// The town map's rollouts are deterministic, and a fork taken while a siege is open (seed 29: a
/// siege on day 1; seed 6's before E09 T82b, 70's before E09 T38a2, 46's before E09 T28a, 244's before E09 T27, 330's before E09 T19c1,
/// 3435's before E08 T105b2) carries it: played on by one agent, the fork and its parent evolve
/// identically, and another agent's play on a fork leaves the parent as it was.
#[test]
fn town_map_rollouts_and_forks_are_deterministic() {
    let new = || {
        AdventureEnv::new(FAITHFUL.clone(), town_setup(&FAITHFUL, 1), 29, 3)
            .unwrap()
            .endless()
    };
    let (mut a, mut b) = (new(), new());
    let ra = random_rollout(&mut a, 29, 0);
    assert_eq!(ra, random_rollout(&mut b, 29, 0));
    assert_eq!(a.state_hash(), b.state_hash());
    let mut parent = new();
    let mut rng = Rng::for_stream(29, StreamId::AGENT);
    let besieged = |env: &AdventureEnv| {
        let map = env.state().adventure().map();
        (0..env.state().players()).any(|p| {
            let player = PlayerId::new(u8::try_from(p).unwrap());
            env.state()
                .battle(player)
                .is_some_and(|battle| map.town_at(battle.tile()).is_some())
        })
    };
    while !besieged(&parent) {
        let seat = parent
            .to_move()
            .next()
            .expect("a siege before the day limit");
        let action = choose(&parent, seat, &mut rng);
        parent.step(seat, action).unwrap();
    }
    let hash = parent.state_hash();
    let mut wild = parent.fork();
    random_rollout(&mut wild, 1, 40);
    assert_eq!(parent.state_hash(), hash);
    let mut fork = parent.fork();
    let played = random_rollout(&mut parent, 7, 0);
    assert_eq!(played, random_rollout(&mut fork, 7, 0));
    assert_eq!(parent.state(), fork.state());
    assert_eq!(parent.state_hash(), fork.state_hash());
}

/// The rollout draws a town's builds (E09 T19c1, encoding v9; from E09 T18b2b they were left out
/// of the draw, decision 56): on red's first turn of the town map `legal_commands` lists red's
/// builds, and of 64 agent streams' first choices some are builds, each legal by the masks and
/// decoding to a listed build.
#[test]
fn the_rollout_draws_the_builds() {
    let env = AdventureEnv::new(FAITHFUL.clone(), town_setup(&FAITHFUL, 1), 173, 21)
        .unwrap()
        .endless();
    let red = Seat::Player(PlayerId::new(0));
    let listed = legal_commands(env.state(), env.rules(), red.actor());
    assert!(listed.iter().any(|c| matches!(c, GameCommand::Town(_))));
    let mut drawn = 0;
    for stream in 0..64 {
        let action = choose(&env, red, &mut Rng::for_stream(stream, StreamId::AGENT));
        if matches!(action, Action::Adventure(a) if a.entry == BUILD) {
            drawn += 1;
            assert!(legal_by_masks(&env, red, action), "{action:?}");
            let command = action::decode(env.state(), env.rules(), red, action).unwrap();
            assert!(listed.contains(&command), "{command:?}");
        }
    }
    assert!(drawn > 0);
}

/// A build's action names its town by the town's entrance and its building by its index in the
/// town's record (E09 T19c1, encoding v9): red's first listed build on the town map encodes so and
/// decodes back; a building past the head, a tile that is no town's entrance or off the map, and a
/// town the map does not have name nothing; after `BUILD` and a tile with no town the building
/// mask is empty, after `EndTurn` 0 alone at tile 0 and nothing at another tile; a building with
/// another entry decodes to nothing.
#[test]
fn a_build_action_names_its_town_by_the_entrance() {
    let env = AdventureEnv::new(FAITHFUL.clone(), town_setup(&FAITHFUL, 1), 173, 21)
        .unwrap()
        .endless();
    let (state, rules) = (env.state(), env.rules());
    let red = PlayerId::new(0);
    let build = legal_commands(state, rules, Actor::Player(red))
        .into_iter()
        .find(|c| matches!(c, GameCommand::Town(_)))
        .unwrap();
    let GameCommand::Town(TownCommand::Build { town, building }) = build else {
        unreachable!()
    };
    let gate = town_tile(state, town).unwrap();
    assert_eq!(
        tile_pos(state, gate),
        entrances(state).get(town.index()).copied()
    );
    let action = Action::build(gate, building.raw());
    assert_eq!(action::encode(state, rules, red, &build), Some(action));
    assert_eq!(action::decode(state, rules, red, action), Some(build));
    let count = u32::try_from(env.tile_count()).unwrap();
    let elsewhere = (0..count).find(|&t| town_of(state, t).is_none()).unwrap();
    for none in [
        Action::build(gate, u8::try_from(BUILDING_COUNT).unwrap()),
        Action::build(elsewhere, building.raw()),
        Action::build(count, building.raw()),
        Action::Adventure(MapAction {
            entry: END_TURN,
            tile: 0,
            building: 3,
        }),
    ] {
        assert_eq!(action::decode(state, rules, red, none), None, "{none:?}");
    }
    let unknown = GameCommand::Town(TownCommand::Build {
        town: TownId::new(99),
        building,
    });
    assert_eq!(action::encode(state, rules, red, &unknown), None);
    assert_eq!(town_tile(state, TownId::new(99)), None);
    let mut mask = [true; BUILDING_COUNT];
    env.building_mask(red, BUILD, elsewhere, &mut mask);
    assert_eq!(mask, [false; BUILDING_COUNT]);
    env.building_mask(red, BUILD, gate, &mut mask);
    assert!(mask[building.index()]);
    env.building_mask(red, END_TURN, 0, &mut mask);
    assert_eq!((mask[0], mask.iter().filter(|&&b| b).count()), (true, 1));
    env.building_mask(red, END_TURN, 1, &mut mask);
    assert_eq!(mask, [false; BUILDING_COUNT]);
}

/// A hire's action names its town by the town's entrance and the slot by its entry (E09 T38a2,
/// encoding v12): each listed hire of red's on the town map's first turn encodes so, decodes back
/// and is legal by the masks; a slot past the two encodes to nothing, and a tile that is no town's
/// entrance, a tile off the map or a building other than 0 decode to nothing.
#[test]
fn a_hire_action_names_its_town_by_the_entrance_and_the_slot_by_its_entry() {
    let env = AdventureEnv::new(FAITHFUL.clone(), town_setup(&FAITHFUL, 1), 173, 21)
        .unwrap()
        .endless();
    let (state, rules) = (env.state(), env.rules());
    let red = PlayerId::new(0);
    let hires: Vec<GameCommand> = legal_commands(state, rules, Actor::Player(red))
        .into_iter()
        .filter(|c| matches!(c, GameCommand::Town(TownCommand::Hire { .. })))
        .collect();
    assert!(!hires.is_empty());
    for hire in &hires {
        let GameCommand::Town(TownCommand::Hire { town, slot }) = *hire else {
            unreachable!()
        };
        let action = Action::tavern_hire(town_tile(state, town).unwrap(), usize::from(slot));
        assert_eq!(action::encode(state, rules, red, hire), Some(action));
        assert_eq!(
            action::decode(state, rules, red, action),
            Some(hire.clone())
        );
        assert!(
            legal_by_masks(&env, Seat::Player(red), action),
            "{action:?}"
        );
    }
    let GameCommand::Town(TownCommand::Hire { town, .. }) = hires[0] else {
        unreachable!()
    };
    let gate = town_tile(state, town).unwrap();
    let past = GameCommand::Town(TownCommand::Hire { town, slot: 2 });
    assert_eq!(action::encode(state, rules, red, &past), None);
    let count = u32::try_from(env.tile_count()).unwrap();
    let elsewhere = (0..count).find(|&t| town_of(state, t).is_none()).unwrap();
    for none in [
        Action::tavern_hire(elsewhere, 0),
        Action::tavern_hire(count, 1),
        Action::Adventure(MapAction {
            entry: TAVERN_HIRE,
            tile: gate,
            building: 1,
        }),
    ] {
        assert_eq!(action::decode(state, rules, red, none), None, "{none:?}");
    }
}

/// The town whose entrance is the tile at `index`, if one's is.
fn town_of(state: &GameState, index: u32) -> Option<TownId> {
    state.adventure().map().town_at(tile_pos(state, index)?)
}

/// The town map as a replay names it.
fn towns_map() -> replay::MapRef {
    replay::MapRef {
        path: "fixtures/maps/e09-towns-36.h3m".to_owned(),
        content_hash: replay::map_content_hash(TOWNS),
        import_version: h3_map::MAP_IMPORT_VERSION,
    }
}

/// The players' choices over the import (replay format v20, E27 M4 T3a; CLT-Q156 (a)): a game set
/// up with red's hero picked and blue's faction drawn (its one faction, the map's fixed choice)
/// and its human flag turned records them and verifies against the map's plain import; without
/// them the import's game is another. A choice of a colour no player has, or of a colour twice,
/// is refused before the game is built, and a pick the offer lacks by the game.
#[test]
fn a_replay_keeps_the_players_choices_over_the_import() {
    use h3_game::FactionChoice;
    use replay::ReplayError as E;
    let import = town_setup(&FAITHFUL, 1);
    let (red, seed) = (PlayerId::new(0), 7);
    let drawn = GameState::new(&FAITHFUL, &import, seed)
        .unwrap()
        .state_hash();
    let mut setup = (*import).clone();
    setup.players[1].start.choice = Some(FactionChoice::Random);
    setup.players[1].human = !setup.players[1].human;
    let offer = setup.offer(&FAITHFUL, red);
    // A hero of red's offer whose game is not the import's draw.
    let pick = offer
        .iter()
        .copied()
        .find(|&hero| {
            setup.players[0].start.pick = Some(hero);
            GameState::new(&FAITHFUL, &setup, seed).is_ok_and(|s| s.state_hash() != drawn)
        })
        .unwrap();
    setup.players[0].start.pick = Some(pick);
    let commands = vec![(Actor::Player(red), GameCommand::EndTurn)];
    let recorded =
        replay::Replay::record_commands(&FAITHFUL, (&setup, towns_map()), seed, commands, 1)
            .unwrap();
    assert_eq!(recorded.players, replay::PlayerChoices::of(&setup));
    assert_eq!(recorded.players.len(), import.players.len());
    assert_eq!(recorded.setup(&import), Ok(setup.clone()));
    let verify = |r: &replay::Replay| r.verify(&FAITHFUL, &towns_map(), &import);
    assert_eq!(verify(&recorded), Ok(()));
    let mut none = recorded.clone();
    none.players.clear();
    assert_eq!(none.setup(&import), Ok((*import).clone()));
    assert!(matches!(verify(&none), Err(E::HashMismatch { .. })));
    let mut stranger = recorded.clone();
    stranger.players[1].colour = 9;
    assert_eq!(verify(&stranger), Err(E::Incompatible("players")));
    let mut twice = recorded.clone();
    twice.players[1].colour = twice.players[0].colour;
    assert_eq!(twice.setup(&import), Err(E::Incompatible("players")));
    let unoffered = (0..u16::MAX)
        .map(h3_content::HeroTypeId::from_raw)
        .find(|hero| !offer.contains(hero))
        .unwrap();
    let mut wrong = recorded.clone();
    wrong.players[0].hero = Some(unoffered);
    assert_eq!(
        verify(&wrong),
        Err(E::Setup(h3_game::GameSetupError::Pick(red)))
    );
}

/// A town's Magic University by its entrance and its student's entry (E09 T59b1, encoding v25;
/// TWN-UNI-001): red's random town on the town map made a Conflux with its University (map slot
/// 18) and its Mage Guild, Valeska moved onto its entrance; her listed opening encodes as the
/// visitor's [`TOWN_UNIVERSITY`] entry at the entrance, decodes back and is legal by the masks; the
/// garrison hero's entry decodes to nothing without one, and so do a tile that is no town's
/// entrance and a building other than 0.
#[test]
fn a_university_action_names_its_town_by_the_entrance_and_the_student_by_its_entry() {
    let rules = &*FAITHFUL;
    let conflux = rules.core().faction_by_key("ab:conflux").unwrap();
    let plain = town_setup(rules, 1);
    let probe = AdventureEnv::new(rules.clone(), plain.clone(), 173, 21)
        .unwrap()
        .endless();
    let entrance = entrances(probe.state())[1];
    let mut setup = (*plain).clone();
    setup.towns[1].faction = h3_towns::TownFaction::Fixed(conflux);
    setup.towns[1].buildings = h3_towns::BuildingsSetup::Custom {
        built: [11, 18]
            .into_iter()
            .fold(h3_towns::SlotSet::EMPTY, h3_towns::SlotSet::with),
        forbidden: h3_towns::SlotSet::EMPTY,
    };
    let valeska = setup
        .heroes
        .iter_mut()
        .find(|hero| hero.pos == Pos::new(11, 8, 0))
        .unwrap();
    valeska.pos = entrance;
    let env = AdventureEnv::new(rules.clone(), Arc::new(setup), 173, 21)
        .unwrap()
        .endless();
    let (state, red) = (env.state(), PlayerId::new(0));
    let town = TownId::new(1);
    let hero = state.adventure().town_visitor(town).unwrap();
    let listed = GameCommand::Town(TownCommand::University { town, hero });
    assert!(
        legal_commands(state, rules, Actor::Player(red)).contains(&listed),
        "{:?}",
        state.towns().get(town)
    );
    let gate = town_tile(state, town).unwrap();
    let action = Action::town_university(gate, 0);
    assert_eq!(action::encode(state, rules, red, &listed), Some(action));
    assert_eq!(action::decode(state, rules, red, action), Some(listed));
    assert!(
        legal_by_masks(&env, Seat::Player(red), action),
        "{action:?}"
    );
    // No garrison hero: its entry names nothing; neither does another tile or building.
    let count = u32::try_from(env.tile_count()).unwrap();
    let elsewhere = (0..count).find(|&t| town_of(state, t).is_none()).unwrap();
    for none in [
        Action::town_university(gate, 1),
        Action::town_university(elsewhere, 0),
        Action::Adventure(MapAction {
            entry: TOWN_UNIVERSITY,
            tile: gate,
            building: 1,
        }),
    ] {
        assert_eq!(action::decode(state, rules, red, none), None, "{none:?}");
    }
    // A hero that is neither of the town's encodes to nothing.
    let stranger = GameCommand::Town(TownCommand::University {
        town,
        hero: HeroId::new(5),
    });
    assert_eq!(action::encode(state, rules, red, &stranger), None);
}

/// A town's transformation by its entrance and its army's slot's entry (E09 T59b2, encoding v26;
/// TWN-TRF-001): red's random town on the town map made a Necropolis with its Skeleton
/// Transformer (map slot 20), Valeska moved onto its entrance; each listed transformation of the
/// town (her army's stacks, the upper bar's where its garrison holds one) encodes as its army's
/// [`TOWN_TRANSFORM`] entry for its slot at the entrance, decodes back and is legal by the masks;
/// a tile that is no town's entrance and a building other than 0 decode to nothing.
#[test]
fn a_transformation_action_names_its_town_by_the_entrance_and_the_stack_by_its_entry() {
    let rules = &*FAITHFUL;
    let necropolis = rules.core().faction_by_key("base:necropolis").unwrap();
    let plain = town_setup(rules, 1);
    let probe = AdventureEnv::new(rules.clone(), plain.clone(), 173, 21)
        .unwrap()
        .endless();
    let entrance = entrances(probe.state())[1];
    let mut setup = (*plain).clone();
    setup.towns[1].faction = h3_towns::TownFaction::Fixed(necropolis);
    setup.towns[1].buildings = h3_towns::BuildingsSetup::Custom {
        built: h3_towns::SlotSet::EMPTY.with(20),
        forbidden: h3_towns::SlotSet::EMPTY,
    };
    let valeska = setup
        .heroes
        .iter_mut()
        .find(|hero| hero.pos == Pos::new(11, 8, 0))
        .unwrap();
    valeska.pos = entrance;
    let env = AdventureEnv::new(rules.clone(), Arc::new(setup), 173, 21)
        .unwrap()
        .endless();
    let (state, red) = (env.state(), PlayerId::new(0));
    let town = TownId::new(1);
    let hero = state.adventure().town_visitor(town).unwrap();
    let first = state.adventure().hero(hero).unwrap().army[0].slot;
    let listed: Vec<GameCommand> = legal_commands(state, rules, Actor::Player(red))
        .into_iter()
        .filter(|command| matches!(command, GameCommand::Town(TownCommand::Transform { .. })))
        .collect();
    let visitor = GameCommand::Town(TownCommand::Transform {
        town,
        army: h3_towns::TownArmy::Visitor,
        slot: first,
    });
    assert!(listed.contains(&visitor), "{listed:?}");
    let gate = town_tile(state, town).unwrap();
    assert_eq!(
        action::encode(state, rules, red, &visitor),
        Some(Action::town_transform(gate, 0, usize::from(first)))
    );
    for command in &listed {
        let action = action::encode(state, rules, red, command).unwrap();
        assert_eq!(
            action::decode(state, rules, red, action).as_ref(),
            Some(command)
        );
        assert!(
            legal_by_masks(&env, Seat::Player(red), action),
            "{action:?}"
        );
    }
    // Another tile or building names nothing.
    let count = u32::try_from(env.tile_count()).unwrap();
    let elsewhere = (0..count).find(|&t| town_of(state, t).is_none()).unwrap();
    for none in [
        Action::town_transform(elsewhere, 0, usize::from(first)),
        Action::Adventure(MapAction {
            entry: TOWN_TRANSFORM,
            tile: gate,
            building: 1,
        }),
    ] {
        assert_eq!(action::decode(state, rules, red, none), None, "{none:?}");
    }
}

/// An upgrade specialist's stack decodes to its specialty's target where its price is held, else
/// to the town's (E09 T92d, no new entry; TWN-UPG-001, HER-ADV-010): red's random town on the
/// town map made a Castle with its upgraded level-2 dwelling (map slot 26), Valeska made the AB
/// pack's Gelu with `n` Archers on its entrance; both targets are listed, the Sharpshooters
/// (400 gold) decoded while red holds their price, the Marksmen (150) once it does not.
#[test]
fn a_specialists_upgrade_decodes_to_the_specialtys_target_where_it_is_held() {
    let rules = &*FAITHFUL;
    let core = rules.core();
    let castle = core.faction_by_key("base:castle").unwrap();
    let [archer, marksman, sharpshooter] = ["base:archer", "base:marksman", "ab:sharpshooter"]
        .map(|k| core.creature_by_key(k).unwrap());
    let gelu = core.hero_type_by_key("ab:gelu").unwrap();
    let plain = town_setup(rules, 1);
    let probe = AdventureEnv::new(rules.clone(), plain.clone(), 173, 21).unwrap();
    let entrance = entrances(probe.state())[1];
    let gold = probe.state().treasury(PlayerId::new(0)).unwrap()[6];
    let env = |archers: u32| {
        let mut setup = (*plain).clone();
        setup.towns[1].faction = h3_towns::TownFaction::Fixed(castle);
        setup.towns[1].buildings = h3_towns::BuildingsSetup::Custom {
            built: h3_towns::SlotSet::EMPTY.with(26),
            forbidden: h3_towns::SlotSet::EMPTY,
        };
        let hero = setup
            .heroes
            .iter_mut()
            .find(|hero| hero.pos == Pos::new(11, 8, 0))
            .unwrap();
        hero.pos = entrance;
        hero.hero_type = Some(gelu);
        hero.army = h3_game::HeroArmy::Custom(vec![h3_contracts::ArmyStack {
            slot: 0,
            creature: archer,
            count: archers,
        }]);
        AdventureEnv::new(rules.clone(), Arc::new(setup), 173, 21)
            .unwrap()
            .endless()
    };
    let (red, town) = (PlayerId::new(0), TownId::new(1));
    let upgrade = |target| {
        GameCommand::Town(TownCommand::Upgrade {
            town,
            army: h3_towns::TownArmy::Visitor,
            slot: 0,
            target,
        })
    };
    // Few Archers: both listed, the Sharpshooters decoded.
    let few = env(1);
    let state = few.state();
    let listed: Vec<GameCommand> = legal_commands(state, rules, Actor::Player(red))
        .into_iter()
        .filter(|command| matches!(command, GameCommand::Town(TownCommand::Upgrade { .. })))
        .collect();
    assert_eq!(listed, [upgrade(marksman), upgrade(sharpshooter)]);
    let action = Action::town_upgrade(town_tile(state, town).unwrap(), 0, 0);
    for target in [marksman, sharpshooter] {
        assert_eq!(
            action::encode(state, rules, red, &upgrade(target)),
            Some(action)
        );
    }
    assert_eq!(
        action::decode(state, rules, red, action),
        Some(upgrade(sharpshooter))
    );
    assert!(legal_by_masks(&few, Seat::Player(red), action));
    // As many as the Marksmen's price allows: the Sharpshooters' is not held, the Marksmen decoded.
    let many = env(gold / 50);
    let state = many.state();
    assert!(gold / 50 * 300 > gold);
    assert_eq!(
        action::decode(state, rules, red, action),
        Some(upgrade(marksman))
    );
    assert!(legal_by_masks(&many, Seat::Player(red), action));
}

/// A town's upgrade by its entrance and its army's slot's entry (E09 T70, encoding v27;
/// TWN-UPG-001): red's random town on the town map made a Castle with its upgraded level-1
/// dwelling (map slot 23) and ten Pikemen in its garrison's slot 2, Valeska (five Halberdiers,
/// which no town upgrades) moved onto its entrance; the listed upgrade of the upper bar's
/// Pikemen into Halberdiers encodes as the upper bar's [`TOWN_UPGRADE`] entry for slot 2 at the
/// entrance, decodes back with the town's target and is legal by the masks; an upgrade named with
/// another target encodes to the same action, which decodes to the town's; the visitor's
/// Halberdiers, an empty slot, a tile that is no town's entrance and a building other than 0
/// decode to nothing.
#[test]
fn an_upgrade_action_names_its_town_by_the_entrance_and_the_stack_by_its_entry() {
    let rules = &*FAITHFUL;
    let core = rules.core();
    let castle = core.faction_by_key("base:castle").unwrap();
    let pikeman = core.creature_by_key("base:pikeman").unwrap();
    let halberdier = core.creature_by_key("base:halberdier").unwrap();
    let plain = town_setup(rules, 1);
    let probe = AdventureEnv::new(rules.clone(), plain.clone(), 173, 21)
        .unwrap()
        .endless();
    let entrance = entrances(probe.state())[1];
    let mut setup = (*plain).clone();
    setup.towns[1].faction = h3_towns::TownFaction::Fixed(castle);
    setup.towns[1].buildings = h3_towns::BuildingsSetup::Custom {
        built: h3_towns::SlotSet::EMPTY.with(23),
        forbidden: h3_towns::SlotSet::EMPTY,
    };
    setup.towns[1].garrison = Some(vec![h3_towns::GarrisonStack {
        slot: 2,
        creature: h3_towns::GarrisonCreature::Creature(pikeman),
        count: 10,
    }]);
    let valeska = setup
        .heroes
        .iter_mut()
        .find(|hero| hero.pos == Pos::new(11, 8, 0))
        .unwrap();
    valeska.pos = entrance;
    let env = AdventureEnv::new(rules.clone(), Arc::new(setup), 173, 21)
        .unwrap()
        .endless();
    let (state, red) = (env.state(), PlayerId::new(0));
    let town = TownId::new(1);
    let listed: Vec<GameCommand> = legal_commands(state, rules, Actor::Player(red))
        .into_iter()
        .filter(|command| matches!(command, GameCommand::Town(TownCommand::Upgrade { .. })))
        .collect();
    let upper = GameCommand::Town(TownCommand::Upgrade {
        town,
        army: h3_towns::TownArmy::Garrison,
        slot: 2,
        target: halberdier,
    });
    assert_eq!(listed, core::slice::from_ref(&upper));
    let gate = town_tile(state, town).unwrap();
    let action = Action::town_upgrade(gate, 1, 2);
    assert_eq!(action::encode(state, rules, red, &upper), Some(action));
    assert_eq!(action::decode(state, rules, red, action), Some(upper));
    assert!(legal_by_masks(&env, Seat::Player(red), action));
    // Another target: the same action, decoded to the town's.
    let other = GameCommand::Town(TownCommand::Upgrade {
        town,
        army: h3_towns::TownArmy::Garrison,
        slot: 2,
        target: pikeman,
    });
    assert_eq!(action::encode(state, rules, red, &other), Some(action));
    // The visitor's Halberdiers, an empty slot, another tile or building name nothing.
    let hero = state.adventure().town_visitor(town).unwrap();
    let first = state.adventure().hero(hero).unwrap().army[0].slot;
    let count = u32::try_from(env.tile_count()).unwrap();
    let elsewhere = (0..count).find(|&t| town_of(state, t).is_none()).unwrap();
    for none in [
        Action::town_upgrade(gate, 0, usize::from(first)),
        Action::town_upgrade(gate, 1, 0),
        Action::town_upgrade(elsewhere, 1, 2),
        Action::Adventure(MapAction {
            entry: TOWN_UPGRADE + ARMY_SLOTS + 2,
            tile: gate,
            building: 1,
        }),
    ] {
        assert_eq!(action::decode(state, rules, red, none), None, "{none:?}");
    }
    // A town without a visitor: the visitor's entry names nothing.
    let lone = (0..8)
        .map(TownId::new)
        .find(|&t| state.adventure().town_visitor(t).is_none())
        .unwrap();
    let lone_gate = town_tile(state, lone).unwrap();
    assert_eq!(
        action::decode(state, rules, red, Action::town_upgrade(lone_gate, 0, 0)),
        None
    );
}
