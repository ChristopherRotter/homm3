//! The original's computer player hosted (E31 T2a, T5c, T6f2, T7b1; ADR-0030 points 2, 3, 5, 7, 8,
//! 14): [`Host`], the computer seats of one game, each in its own [`Variant`] (each computer
//! player's memory and its own stream, the sides of its battles by its variant's battle seat, and
//! when hosted the neutral seat, a battle's unowned side by its foe's variant as the system
//! actor), and [`play`], a game
//! every seat of which a host plays: for the property tests (every command legal, a turn ending
//! within a bound of commands, the same command for the same state, memory and stream: [`play`]
//! with `checked`), the shipped maps' check (`examples/original_data.rs`) and the computer's
//! benchmark (`h3 ai computer`). The adventure env's computer seats are a host's
//! (`AdventureEnv::with_computers`, E31 T5c); the server's are E31 T5d's (`h3_protocol`'s game
//! session, the variant its offer's since T6f2); the sweep over the shipped maps (`h3 ai sweep`,
//! E31 T5e1) plays its games on one.

use h3_battle::{BattleState, Command};
use h3_contracts::{BattleSide, HeroId, PlayerId};
pub use h3_game::computer::Variant;
use h3_game::computer::{AnswerError, Census, Memory, Reply, choose_or_ask};
use h3_game::{Actor, GameCommand, GameCommandError, GameRuleset, GameState, NoopSink, apply};
use h3_kernel::{Rng, StreamId};
use h3_towns::{TownCommand, TownHeroChange};

use crate::adventure::{Players, Seat};

/// The computer seats of one game, hosted (E31 T5c, T6f2, T7b1; ADR-0030 points 2, 5, 7, 8, 14),
/// each seat in its own [`Variant`] (the faithful original or the fair variant, fixed for the
/// host's life, so that no memory passes from one variant to the other: AI-Q90, AI-Q95; a real
/// game's host gives every seat one, [`Host::new`], the head to head one each player,
/// [`Host::seated`]): for each hosted player its memory (point 5: the host's, never the game's; a
/// fresh one for a fresh game) and the stream of its seat under the game's seed
/// ([`StreamId::seat`] of its index; point 8), its commands by its variant's entry
/// ([`Variant::choose`]), the sides it owns of its battles played by its variant's battle seat
/// ([`fight`]: the original's battle AI on the whole battle, `h3_battle_ai::choose`, or on its
/// side's world, `choose_fair`; point 7) from that stream as its `GameCommand::Battle`; and when
/// the neutral seat is hosted, a battle's unowned side (a wandering monster's, a bank's guards)
/// as the system actor from the system's stream ([`StreamId::AGENT`] under the seed), by the
/// battle seat of the variant of the hosted player whose side it fights, else (an outside seat's
/// or nobody's) of the neutral seat's own (AI-Q94: each variant meets the neutrals as in its own
/// games). [`play`] hosts every seat ([`Host::every`]); the adventure env the seats its setup
/// names (`AdventureEnv::with_computers`). A plain value: a copy (a fork of the env) plays on as
/// the original would, the same state giving the same commands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    /// The hosted players by index: their memory, stream and variant; `None` an outside seat's.
    players: Vec<Option<Computer>>,
    /// The system's stream and the neutral seat's own variant when the neutral seat is hosted.
    system: Option<(Rng, Variant)>,
    /// Whether the heroes the players select are kept ([`Self::show`]).
    shown: bool,
}

/// A hosted computer player: its memory, its seat's stream and its variant.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Computer {
    memory: Memory,
    stream: Rng,
    variant: Variant,
}

impl Computer {
    /// The fresh computer player at `index` of a game of `seed` in `variant`.
    fn new(seed: u64, index: u8, variant: Variant) -> Self {
        Self {
            memory: Memory::new(),
            stream: Rng::for_stream(seed, StreamId::seat(index)),
            variant,
        }
    }

    /// Whether it is asked where its heroes go: `agents` holds its `player` and it is fair.
    fn asks(&self, agents: Players, player: PlayerId) -> bool {
        agents.contains(player) && self.variant == Variant::Fair
    }

    /// Its next command for `player` ([`Variant::choose`]), if it has one.
    fn command(
        &mut self,
        state: &GameState,
        rules: &GameRuleset,
        player: PlayerId,
    ) -> Option<Next> {
        let (memory, stream) = (&mut self.memory, &mut self.stream);
        let command = self.variant.choose(state, rules, player, memory, stream);
        command.map(|command| Next::Command(Actor::Player(player), command))
    }

    /// Its next command or question for `player`, the open question answered with `row`
    /// ([`choose_or_ask`]).
    fn reply(
        &mut self,
        state: &GameState,
        rules: &GameRuleset,
        player: PlayerId,
        row: Option<usize>,
    ) -> Result<Option<Next>, AnswerError> {
        let (memory, stream) = (&mut self.memory, &mut self.stream);
        let reply = choose_or_ask(state, rules, player, memory, stream, row)?;
        Ok(reply.map(|reply| match reply {
            Reply::Command(command) => Next::Command(Actor::Player(player), command),
            Reply::Question => Next::Question(player),
        }))
    }
}

/// What a hosted seat gives [`Host::next_or_ask`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// A command, issued as its actor.
    Command(Actor, GameCommand),
    /// The question where a hero of this player goes ([`Memory::question`] of [`Host::memory`]).
    Question(PlayerId),
}

impl Host {
    /// The host of `seats`, every one in `variant`, in a game of `seed` with `players` players
    /// (a real game's: the env's, the server's, the sweep's): [`Self::seated`]'s.
    pub fn new(seed: u64, players: usize, seats: &[Seat], variant: Variant) -> Self {
        let seats: Vec<(Seat, Variant)> = seats.iter().map(|&seat| (seat, variant)).collect();
        Self::seated(seed, players, &seats)
    }

    /// The host of `seats`, each in the variant paired with it, in a game of `seed` with `players`
    /// players (E31 T7b1, AI-Q95: the head to head's, a variant each player): each named player (a
    /// player the game does not have is none of its seats) and, when named, the neutral seat, its
    /// variant the one its unowned sides play against an outside seat (or nobody). A seat named
    /// twice takes its first variant.
    pub fn seated(seed: u64, players: usize, seats: &[(Seat, Variant)]) -> Self {
        let variant_of = |wanted: Seat| {
            (seats.iter())
                .find(|&&(seat, _)| seat == wanted)
                .map(|&(_, variant)| variant)
        };
        let players = (0..=u8::MAX)
            .take(players)
            .map(|index| {
                variant_of(Seat::Player(PlayerId::new(index)))
                    .map(|variant| Computer::new(seed, index, variant))
            })
            .collect();
        let system = variant_of(Seat::Neutral)
            .map(|variant| (Rng::for_stream(seed, StreamId::AGENT), variant));
        Self {
            players,
            system,
            shown: false,
        }
    }

    /// The host of every seat in `variant` of a game of `seed` with `players` players
    /// ([`play`]'s).
    pub fn every(seed: u64, players: usize, variant: Variant) -> Self {
        let seats: Vec<Seat> = (0..=u8::MAX)
            .take(players)
            .map(|index| Seat::Player(PlayerId::new(index)))
            .chain([Seat::Neutral])
            .collect();
        Self::new(seed, players, &seats, variant)
    }

    /// The same seats hosted in the same variants in a fresh game of `seed`: fresh memories
    /// (ADR-0030 point 5) and the new seed's streams.
    #[must_use]
    pub fn restarted(&self, seed: u64) -> Self {
        let seats: Vec<(Seat, Variant)> = (self.seats())
            .filter_map(|seat| self.variant_of(seat).map(|variant| (seat, variant)))
            .collect();
        Self::seated(seed, self.players.len(), &seats)
    }

    /// The variant `seat` plays (the neutral seat's: its unowned sides' against an outside seat or
    /// nobody); none for a seat not hosted.
    pub fn variant_of(&self, seat: Seat) -> Option<Variant> {
        match seat {
            Seat::Player(player) => self.computer(player).map(|computer| computer.variant),
            Seat::Neutral => self.system.as_ref().map(|&(_, variant)| variant),
        }
    }

    /// The hosted seats: the players in id order, then the neutral seat.
    pub fn seats(&self) -> impl Iterator<Item = Seat> + '_ {
        (0..=u8::MAX)
            .zip(&self.players)
            .filter(|(_, computer)| computer.is_some())
            .map(|(index, _)| Seat::Player(PlayerId::new(index)))
            .chain(self.system.is_some().then_some(Seat::Neutral))
    }

    /// Whether `seat` is hosted.
    pub fn hosts(&self, seat: Seat) -> bool {
        match seat {
            Seat::Player(player) => self.computer(player).is_some(),
            Seat::Neutral => self.system.is_some(),
        }
    }

    /// The memory of hosted player `player` (ADR-0030 point 5: for a saved game, a replay's
    /// check); none for an outside seat.
    pub fn memory(&self, player: PlayerId) -> Option<&Memory> {
        self.computer(player).map(|computer| &computer.memory)
    }

    /// Hosted player `player` given `memory` in place of its own (E24 L2, ADR-0030 point 5: a
    /// loaded game's, as its save kept it), its variant and stream as they were; whether it is
    /// hosted.
    pub fn remember(&mut self, player: PlayerId, memory: Memory) -> bool {
        let shown = self.shown;
        let computer = self
            .players
            .get_mut(player.index())
            .and_then(Option::as_mut);
        let given = computer.map(|computer| {
            computer.memory = memory;
            computer.memory.show(shown);
        });
        given.is_some()
    }

    /// Keeps the heroes each hosted player selects from now on for [`Self::take_selected`], or none
    /// (E24 L6; off by default and in a restarted host): for a host that shows the computers' turns.
    pub fn show(&mut self, on: bool) {
        self.shown = on;
        for computer in self.players.iter_mut().flatten() {
            computer.memory.show(on);
        }
    }

    /// The heroes hosted player `player` selected since the last call, in order (`ai_hero_turn`
    /// 0x5261F0's `hero_select`: `Memory::take_selected`); none for an outside seat.
    pub fn take_selected(&mut self, player: PlayerId) -> Vec<HeroId> {
        (self.players.get_mut(player.index()))
            .and_then(Option::as_mut)
            .map_or_else(Vec::new, |computer| computer.memory.take_selected())
    }

    /// Every hosted seat's stream begun anew under `seed` as [`Self::seated`] begins them, the
    /// memories and the variants kept (E24 L2). A host whose games are saved begins them anew at
    /// points it can tell again from the save alone (with a seed of the game's and of how many
    /// commands it accepted), so that no stream's place is saved and the computers of a loaded
    /// game draw what the game it was saved from would have drawn.
    pub fn reseed(&mut self, seed: u64) {
        for (index, computer) in (0..=u8::MAX).zip(&mut self.players) {
            if let Some(computer) = computer {
                computer.stream = Rng::for_stream(seed, StreamId::seat(index));
            }
        }
        if let Some((stream, _)) = &mut self.system {
            *stream = Rng::for_stream(seed, StreamId::AGENT);
        }
    }

    /// The census of hosted player `player`'s fallbacks since the last call (E31 T5e1, `h3 ai
    /// sweep`: `Memory::take_census`); none for an outside seat.
    pub fn take_census(&mut self, player: PlayerId) -> Option<Census> {
        let computer = self.players.get_mut(player.index())?.as_mut()?;
        Some(computer.memory.take_census())
    }

    /// The hosted player `player`'s memory and stream.
    fn computer(&self, player: PlayerId) -> Option<&Computer> {
        self.players.get(player.index()).and_then(Option::as_ref)
    }

    /// The next command of a hosted seat, issued as its actor: a battle's ([`Self::battle`]),
    /// else the first hosted player's in id order that has one on the map (its variant's
    /// [`Variant::choose`]: its turn's, an open decision's in any player's turn). `None` while no
    /// hosted seat has a command: an outside seat is to move, or the game cannot go on.
    pub fn next(&mut self, state: &GameState, rules: &GameRuleset) -> Option<(Actor, GameCommand)> {
        match self.next_or_ask(state, rules, Players::NONE, None) {
            Ok(Some(Next::Command(actor, command))) => Some((actor, command)),
            _ => None,
        }
    }

    /// [`Self::next`] with `agents` asked where their heroes go (E13 T3, ADR-0034 points 1 and 5;
    /// `h3_game::computer::choose_or_ask`): the next command, or a question, of the first hosted
    /// seat that has one or the other. A question stays open, and is given again, until a call
    /// gives `answer`: its player and the number of one of its rows. An agent that always answers
    /// with its first row plays [`Self::next`]'s game. A seat in the faithful variant is asked
    /// nothing, whatever `agents` holds: it reads what its player may not know.
    ///
    /// # Errors
    ///
    /// [`AnswerError`] for an answer to no question open now, or of no row: nothing changes.
    pub fn next_or_ask(
        &mut self,
        state: &GameState,
        rules: &GameRuleset,
        agents: Players,
        answer: Option<(PlayerId, usize)>,
    ) -> Result<Option<Next>, AnswerError> {
        if let Some((player, row)) = answer {
            // The seats before it had nothing to give when it asked, and the game stands as then.
            let asked = (self.players.get_mut(player.index()))
                .and_then(Option::as_mut)
                .filter(|computer| computer.asks(agents, player))
                .ok_or(AnswerError::NotAsked)?;
            return asked.reply(state, rules, player, Some(row));
        }
        if let Some((actor, command)) = self.battle(state, rules) {
            return Ok(Some(Next::Command(actor, command)));
        }
        for (index, computer) in (0..=u8::MAX).zip(&mut self.players) {
            let player = PlayerId::new(index);
            let Some(computer) = computer else {
                continue;
            };
            let next = if computer.asks(agents, player) {
                computer.reply(state, rules, player, None)?
            } else {
                computer.command(state, rules, player)
            };
            if next.is_some() {
                return Ok(next);
            }
        }
        Ok(None)
    }

    /// The next battle command of a hosted seat, if one is to act: the first hosted player's in id
    /// order whose battle's side to act it owns, by its variant's battle seat ([`fight`]; ADR-0030
    /// point 7) from its stream as its `GameCommand::Battle`; else with the neutral seat hosted an
    /// unowned side to act, by the system's stream as the system actor's, by the battle seat of
    /// its foe's variant (the hosted player owning the other side; an outside seat's or nobody's:
    /// the neutral seat's own; E31 T7b1, AI-Q94).
    pub fn battle(
        &mut self,
        state: &GameState,
        rules: &GameRuleset,
    ) -> Option<(Actor, GameCommand)> {
        let owned = owned_side(state, self.players.len(), |index| {
            self.players[index].is_some()
        });
        if let Some((index, player, battle, side)) = owned {
            let computer = self.players[index].as_mut()?;
            let command = fight(computer.variant, battle, rules, side, &mut computer.stream);
            return Some((Actor::Player(player), GameCommand::Battle(command)));
        }
        self.system.as_ref()?;
        let battle = state.unowned_battle()?;
        let side = battle.state().side_to_act()?;
        let variant = self.unowned_variant(battle.owners(), side)?;
        let (system, _) = self.system.as_mut()?;
        let command = fight(variant, battle.state(), rules, side, system);
        Some((Actor::System, GameCommand::Battle(command)))
    }

    /// The variant whose battle seat plays the unowned `side` of a battle whose sides `owners`
    /// own (E31 T7b1, AI-Q94): its foe's, the hosted player owning the other side, else (an
    /// outside seat's or nobody's) the neutral seat's own; none when neither is hosted.
    fn unowned_variant(&self, owners: [Option<PlayerId>; 2], side: BattleSide) -> Option<Variant> {
        let foe = owners[side.opponent().index()];
        (foe.and_then(|foe| self.variant_of(Seat::Player(foe))))
            .or_else(|| self.variant_of(Seat::Neutral))
    }
}

/// The battle seat of `variant` (ADR-0030 point 7; E31 T6f2, AI-Q90): `side`'s command in
/// `battle` by the original's battle AI, on the whole battle for the faithful variant
/// (`h3_battle_ai::choose`), on `side`'s world of it for the fair one (`h3_battle_ai::choose_fair`,
/// E26), from `rng`'s draws.
pub fn fight(
    variant: Variant,
    battle: &BattleState,
    rules: &GameRuleset,
    side: BattleSide,
    rng: &mut Rng,
) -> Command {
    match variant {
        Variant::Faithful => h3_battle_ai::choose(battle, rules.battle(), side, rng),
        Variant::Fair => h3_battle_ai::choose_fair(battle, rules.battle(), side, rng),
    }
}

/// What a game [`play`]ed gave.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Played {
    /// The day the game stopped on: the first past the limit.
    pub day: u32,
    /// The turns ended.
    pub turns: u64,
    /// Every command applied: the players' in their turns, their answers, the battles'.
    pub commands: u64,
    /// The open decisions answered.
    pub answers: u64,
    /// The battle commands, the system actor's included.
    pub battle_commands: u64,
    /// The heroes' moves between a town's two bars, by `TownHeroChange` (`Enter`, `Leave`, `Swap`).
    pub garrison_moves: [u64; 3],
    /// The most commands one turn took in its frame (its answers and battles not counted), its
    /// `EndTurn` included.
    pub longest_turn: u32,
    /// The game state's hash at the end (`GameState::state_hash`).
    pub hash: u64,
}

/// Why [`play`] stopped before its day limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayError {
    /// The game refused a command (ADR-0030 point 3: never).
    Refused {
        /// The day.
        day: u32,
        /// Whose command it was.
        actor: Actor,
        /// The command.
        command: GameCommand,
        /// The game's refusal.
        error: GameCommandError,
    },
    /// Two calls on copies of one state, memory and stream disagreed (ADR-0030 point 2).
    Unequal {
        /// The day.
        day: u32,
        /// The player.
        player: PlayerId,
    },
    /// A turn took more commands than its bound ([`turn_bound`]).
    TooLong {
        /// The day.
        day: u32,
        /// The player.
        player: PlayerId,
        /// The bound.
        bound: u32,
    },
    /// No player and no battle had a command: the game cannot go on.
    Stalled {
        /// The day.
        day: u32,
    },
}

/// The points a hired hero walks with at most in [`turn_bound`] (a tavern hero's day: its land
/// maximum, at most about 2 000 with its army's speed, Logistics and a pair of boots).
const HIRED_POINTS: u64 = 4_000;

/// The spell points a hired hero casts with at most in [`turn_bound`].
const HIRED_MANA: u64 = 1_000;

/// The most commands of one town visit in [`turn_bound`] (E31 T3e) with `offers` creature indexes
/// a town (the town part's, SoD's fourteen; E09 T91d1): the exchange's six merges, seven sheds and
/// fourteen transfers of three moves at most; the formation's seven moves; two runs of six merges,
/// seven sheds and a purchase per index (a recruit's three commands, three moves and a payment's
/// ten); the dwelling; the guild's payment and build; the book; two smiths' payments, builds and
/// machines; the University's opening, four skills and leaving; the opening.
const fn visit(offers: u64) -> u64 {
    6 + 7 + 14 * 3 + 7 + 2 * (6 + 7 + offers * 16) + 1 + 11 + 1 + 2 * 12 + 6 + 1
}

/// The most commands of `player`'s turn in its frame, `EndTurn` included (E31 T2j: the heroes
/// walk). Every command of a hero's walks takes from it at least one movement point (a move its
/// steps, a visit and the visit here the overlay's 1) or one spell point (a cast, the Door), or
/// takes the player's resources (a Shipyard, a boat: 1 000 gold each at least); a hero woken by a
/// reveal (at most once a pass) plays again, each of its turns ending in at most a garrison step.
/// So for each of its heroes at the turn's start, on the map or in a garrison (sent out, it walks
/// too): twice its points or its day's maximum, the more (the points a visit gives during the turn:
/// a Stables', a Rally Flag's, an Oasis'), plus its spell points, plus four (three garrison steps
/// and its sending out); since E31 T3b thirteen management commands for each of those visits that
/// opens an army dialog (the join without room: six merges and seven joins); plus a purchase for
/// each 1 000 of the treasury's most plentiful resource (its gold at least) and a Shipyard for each
/// of its towns; plus, for each of its towns and each enemy hero on the map, the start's and the
/// middle's defence recruits (six merges and, for each of the creature indexes' offers, its
/// recruit's five commands and a payment's ten: a Marketplace, the window, a trade for each
/// resource, the leave); since E31 T3c for each of its towns the middle's build (one a town a day)
/// and its payment (a Marketplace in each town, the window, a trade for each pair of resources, the
/// leave); since E31 T3d the middle's hire (the Tavern's build and the hire, and the hired hero's
/// walking as a hero's at [`HIRED_POINTS`] points and [`HIRED_MANA`] spell points, more than a
/// tavern hero's day) and its gifts (the window, a transfer of each resource to each other player,
/// the leave); since E31 T3e for each of its heroes and the hired one, a visit of a town at each
/// pick and each walk's entry into one, at most twice its points (as counted above) and two, each
/// [`visit`]'s commands at most; plus the end.
pub fn turn_bound(state: &GameState, player: PlayerId) -> u32 {
    let adventure = state.adventure();
    // The town part's creature indexes, as the towns' store counts them (E09 T91d1).
    let offers = u64::try_from(state.towns().indexes()).unwrap_or(u64::MAX);
    let visit = visit(offers);
    let mine = |owner: PlayerId| owner == player;
    let held = adventure
        .town_heroes()
        .iter()
        .map(|(_, hero)| hero)
        .filter(|hero| mine(hero.owner));
    let heroes = adventure
        .heroes()
        .iter()
        .filter(|h| mine(h.owner))
        .chain(held);
    let walking: u64 = heroes
        .map(|hero| {
            let mana = state.hero(hero.id).map_or(0, |details| details.mana);
            let points = 2 * u64::from(hero.movement.max(hero.max_movement));
            points + 13 * points + u64::from(mana) + 4 + 2 * (points + 2) * visit
        })
        .sum();
    let gold = state.treasury(player).map_or(0, |treasury| {
        treasury.iter().copied().max().unwrap_or(0) / 1000
    });
    let towns = adventure
        .map()
        .towns()
        .iter()
        .filter(|&&index| adventure.owner(index) == Some(player))
        .count();
    let enemies = adventure.heroes().iter().filter(|h| !mine(h.owner)).count();
    let towns = u64::try_from(towns).unwrap_or(u64::MAX);
    let defence = towns * u64::try_from(enemies).unwrap_or(u64::MAX) * 2 * (6 + offers * 15);
    let resources = state.treasury(player).map_or(0, <[u32]>::len);
    let resources = u64::try_from(resources).unwrap_or(u64::MAX);
    let builds = towns * (1 + towns + 2 + resources * resources);
    let hired = 2 * HIRED_POINTS;
    let hire = 2 + hired + 13 * hired + HIRED_MANA + 4 + 2 * (hired + 2) * visit;
    let players = u64::try_from(state.players()).unwrap_or(u64::MAX);
    let gifts = 2 + resources * players;
    let bound = walking + u64::from(gold) + towns + defence + builds + hire + gifts + 1;
    u32::try_from(bound).unwrap_or(u32::MAX)
}

/// Plays `state` to the end of day `days` (until its day is `days + 1`), every seat hosted in
/// `variant` ([`Host::every`]): every player the original's computer ([`Variant::choose`], each
/// with a memory and the seat stream of its index under `seed`), the owned battle sides by the
/// variant's battle seat ([`fight`]) as their owners' `Battle` commands and the unowned ones as
/// the system actor's, each battle side drawing from the stream of its owner's seat (the system
/// actor's: [`StreamId::AGENT`]). With `checked` each player's command is asked twice, on copies
/// of its memory and stream, and each turn held to [`turn_bound`].
///
/// # Errors
///
/// [`PlayError`]: a refused command, two answers that differ, a turn past its bound (`checked`),
/// or a game no one can go on with.
pub fn play(
    rules: &GameRuleset,
    state: GameState,
    seed: u64,
    days: u32,
    checked: bool,
    variant: Variant,
) -> Result<Played, PlayError> {
    play_with(rules, state, seed, days, checked, variant, |_, _| {})
}

/// [`play`], `before` given the state and the player of each computer's command before the game
/// applies it (E31 T6e4b2: `h3 ai computer --worlds true` builds that player's world there, the
/// cost the fair variant adds to each of its commands).
///
/// # Errors
///
/// [`play`]'s.
pub fn play_with(
    rules: &GameRuleset,
    mut state: GameState,
    seed: u64,
    days: u32,
    checked: bool,
    variant: Variant,
    mut before: impl FnMut(&GameState, PlayerId),
) -> Result<Played, PlayError> {
    let players = u8::try_from(state.players()).unwrap_or(u8::MAX);
    let mut host = Host::every(seed, usize::from(players), variant);
    let mut turn = vec![(0_u32, 0_u32); usize::from(players)];
    let mut played = Played::default();
    while state.day() <= days {
        let day = state.day();
        let (actor, command) = match host.battle(&state, rules) {
            Some(found) => {
                played.battle_commands += 1;
                found
            }
            None => {
                let mut found = None;
                for (index, computer) in (0..players).zip(&mut host.players) {
                    let player = PlayerId::new(index);
                    let Some(Computer { memory, stream, .. }) = computer.as_mut() else {
                        continue;
                    };
                    let (again, mut other) = (memory.clone(), stream.clone());
                    let Some(command) = variant.choose(&state, rules, player, memory, stream)
                    else {
                        continue;
                    };
                    if checked {
                        let mut again = again;
                        let twice = variant.choose(&state, rules, player, &mut again, &mut other);
                        if twice.as_ref() != Some(&command) || again != *memory || other != *stream
                        {
                            return Err(PlayError::Unequal { day, player });
                        }
                    }
                    found = Some((player, command));
                    break;
                }
                let (player, command) = found.ok_or(PlayError::Stalled { day })?;
                if matches!(command, GameCommand::Answer(_)) {
                    played.answers += 1;
                } else {
                    let (count, bound) = &mut turn[usize::from(player.raw())];
                    if *count == 0 {
                        *bound = turn_bound(&state, player);
                    }
                    *count += 1;
                    if checked && *count > *bound {
                        return Err(PlayError::TooLong {
                            day,
                            player,
                            bound: *bound,
                        });
                    }
                    played.longest_turn = played.longest_turn.max(*count);
                    if command == GameCommand::EndTurn {
                        played.turns += 1;
                        *count = 0;
                    }
                    if let GameCommand::Town(TownCommand::Heroes { change, .. }) = command {
                        played.garrison_moves[move_index(change)] += 1;
                    }
                }
                before(&state, player);
                (Actor::Player(player), command)
            }
        };
        apply(&mut state, rules, actor, command.clone(), &mut NoopSink).map_err(|error| {
            PlayError::Refused {
                day,
                actor,
                command,
                error,
            }
        })?;
        played.commands += 1;
    }
    played.day = state.day();
    played.hash = state.state_hash();
    Ok(played)
}

/// The place of `change` in [`Played::garrison_moves`].
const fn move_index(change: TownHeroChange) -> usize {
    match change {
        TownHeroChange::Enter => 0,
        TownHeroChange::Leave => 1,
        TownHeroChange::Swap => 2,
    }
}

/// The next battle command, if a battle's side is to act: the side an owner owns by its seat's
/// stream, else an unowned side by the system's (the battle AI of the original, `h3_battle_ai`):
/// a faithful [`Host`] of every seat's ([`Host::battle`]) on the caller's streams. Public for `h3
/// ai trace` (E31 T4e2), which fights a trace's battles as [`play`]'s faithful game does.
pub fn battle_command(
    state: &GameState,
    rules: &GameRuleset,
    streams: &mut [Rng],
    system: &mut Rng,
) -> Option<(Actor, GameCommand)> {
    if let Some((index, player, battle, side)) = owned_side(state, streams.len(), |_| true) {
        let command = h3_battle_ai::choose(battle, rules.battle(), side, &mut streams[index]);
        return Some((Actor::Player(player), GameCommand::Battle(command)));
    }
    let battle = state.unowned_battle()?.state();
    let side = battle.side_to_act()?;
    let command = h3_battle_ai::choose(battle, rules.battle(), side, system);
    Some((Actor::System, GameCommand::Battle(command)))
}

/// The first player of `players` in id order for which `hosted` holds whose battle's side to act
/// it owns: its index, its id, the battle and the side.
fn owned_side(
    state: &GameState,
    players: usize,
    hosted: impl Fn(usize) -> bool,
) -> Option<(usize, PlayerId, &BattleState, BattleSide)> {
    (0..players)
        .filter(|&index| hosted(index))
        .find_map(|index| {
            let player = PlayerId::new(u8::try_from(index).ok()?);
            let battle = state.battle(player)?;
            let side = battle.state().side_to_act()?;
            (battle.owners()[side.index()] == Some(player)).then_some((
                index,
                player,
                battle.state(),
                side,
            ))
        })
}

#[cfg(test)]
pub(crate) mod tests;
