//! `h3 ai trace`: the engine's side of a computer player's trace (E31 T2k; `docs/epics/E31-design.md`
//! §1, trace T-A): a map's game played to a day limit, the map's human seats only ending their
//! turns (an open decision answered by `h3_game::default_answer`), each computer seat by
//! `h3_game::computer::choose` with its memory and its seat stream (as `h3_sim::computer::play`),
//! its record on (`Memory::record`). Prints JSON lines: a start record (the setup's draws: each
//! chest's content; each hero's details; the objects; the treasuries), then one record per
//! computer turn in the structure `clients/capture/h3trace.py` writes for the original: the start's
//! records (the weights as `f64` bit patterns, exact), each hero's turn in order with its searches
//! (each with its noise's draws, `draws`: [x, y, level, 1 to 25] in order, which `h3trace.py run
//! --noise` hands to the original) and walks (each walk's ends, its points before and after with the turn's overlay, the
//! treasury, experience and army before and after), the middle, the end state (the heroes, the
//! treasury, the towns, the objects removed or owned). `h3trace.py diff` compares the two.
//!
//! **The Grail** (E31 T5h, trace T-B; CPU-STA-009, CPU-WLK-012, CPU-TWN-025): the start's records
//! carry `"grail": {"target": [x, y, level] or null, "visited": n}`, the record's Grail target
//! (+0x39) and the team's Obelisk count it was computed at; a `{"event": "grail", "after": ...,
//! "target": ..., "visited": n}` marks each change of them in the turn: `"obelisk"` the refresh
//! after a first Obelisk visit (`visit_obelisk_case` 0x4A9872 at 0x4A9930), `"dig"` the refresh
//! after a dig (`hero_dig` 0x40EC90 at 0x40F153; printed even when the target stays), `"refusal"`
//! the target cleared by a dig the engine refused. A computer's dig is `{"event": "dig", "hero":
//! type, "at": [x, y, level], "found": whether it took the Grail}`; the Grail's building is the
//! town command's `command` event (`TownCommand::Build`) and its original id 26 in the end's
//! `built`. The policy keeps its record private (`crates/h3-game/src/computer/`), so the Grail is
//! read from the memory's canonical encoding ([`grail_of`]) after each `choose`: the start's is
//! the record after the turn's first call (its first command), the same as the start computed
//! unless that call's walk had a dig refused.

use std::fmt::Write as _;
use std::path::PathBuf;

use h3_adventure::{AdventureCommand, HeroOnMap, Pos};
use h3_contracts::{HeroId, PlayerId};
use h3_game::computer::{
    Memory, TraceEvent, TraceHero, TracePlan, TraceSearch, TraceStart, choose,
};
use h3_game::{Actor, GameCommand, GameRuleset, GameState, NoopSink, apply, default_answer};
use h3_kernel::arith::{SignedX87, X87};
use h3_kernel::{Rng, StreamId};

use super::census;

/// What `h3 ai trace` plays.
#[derive(Debug, Clone)]
pub struct TraceOptions {
    /// The map file.
    pub map: PathBuf,
    /// The day limit: the game is played to the end of this day.
    pub days: u32,
    /// The game's seed.
    pub seed: u64,
    /// The game's difficulty, 0 (Easy) to 4 (Impossible).
    pub difficulty: u8,
}

/// Plays the game of `options` and returns its JSON lines.
///
/// # Errors
///
/// A map that cannot be read or imported, rules that do not compile, a game that stops or a
/// refused command.
pub fn run(options: &TraceOptions) -> Result<String, String> {
    let rules = census::original_rules()?;
    let bytes =
        std::fs::read(&options.map).map_err(|e| format!("{}: {e}", options.map.display()))?;
    let raw = h3_map::read(&bytes, &h3_map::Limits::default()).map_err(|e| format!("read: {e}"))?;
    let mut setup = h3_map::import(&raw, &rules).map_err(|e| format!("import: {e}"))?;
    setup.difficulty = options.difficulty;
    let mut state =
        GameState::new(&rules, &setup, options.seed).map_err(|e| format!("build: {e}"))?;
    let players = u8::try_from(state.players()).unwrap_or(u8::MAX);
    let mut memories = vec![Memory::new(); usize::from(players)];
    for memory in &mut memories {
        memory.record(true);
    }
    let mut streams: Vec<Rng> = (0..players)
        .map(|index| Rng::for_stream(options.seed, StreamId::seat(index)))
        .collect();
    let mut system = Rng::for_stream(options.seed, StreamId::AGENT);
    let mut out = String::new();
    start_line(&mut out, &state, &rules, options);
    let mut turn: Option<Turn> = None;
    let mut fight: Option<Fight> = None;
    while state.day() <= options.days {
        // E31 T4e2: a battle fought as `h3_sim::computer::play` fights it (the computer's side by
        // the original's battle AI from its seat's stream, an unowned side by the system's),
        // recorded as a fight event when it closes.
        if let Some((actor, command)) =
            h3_sim::computer::battle_command(&state, &rules, &mut streams, &mut system)
        {
            if fight.is_none() {
                fight = open_fight(&state, players);
            }
            apply(&mut state, &rules, actor, command.clone(), &mut NoopSink)
                .map_err(|e| format!("day {}: {command:?} refused: {e:?}", state.day()))?;
            if open_battle(&state, players).is_none()
                && let (Some(f), Some(t)) = (fight.take(), turn.as_mut())
            {
                t.events.push(fight_json(&state, &f));
            }
            continue;
        }
        let mut found = None;
        for index in 0..players {
            let player = PlayerId::new(index);
            let computer = state.human(player) == Some(false);
            let command = if computer {
                let i = usize::from(index);
                let command = choose(&state, &rules, player, &mut memories[i], &mut streams[i]);
                let grail = grail_of(&memories[i])?;
                let events = memories[i].take_record();
                // A refresh opens the call it happens in (the walk's visit or dug phase resumed).
                if !events
                    .iter()
                    .any(|event| matches!(event, TraceEvent::TurnStart(_)))
                {
                    turn = turn.map(|t| refreshed(t, grail));
                }
                for event in events {
                    turn = record(turn, &mut out, &state, &rules, (player, event, grail));
                }
                if let Some(c) = command
                    .as_ref()
                    .filter(|c| !matches!(c, GameCommand::Adventure(_) | GameCommand::EndTurn))
                {
                    turn = turn.map(|mut t| {
                        t.events.push(command_json(c, &state, player));
                        t
                    });
                }
                command
            } else if state.has_decision(player) {
                default_answer(&state, &rules, player).map(GameCommand::Answer)
            } else {
                state.is_acting(player).then_some(GameCommand::EndTurn)
            };
            if let Some(command) = command {
                found = Some((player, command));
                break;
            }
        }
        let (player, command) = found.ok_or(format!("day {}: no player acts", state.day()))?;
        let dig = match &command {
            GameCommand::Adventure(AdventureCommand::Dig { hero })
                if state.human(player) == Some(false) =>
            {
                Some((*hero, state.adventure().grail_buried()))
            }
            _ => None,
        };
        apply(
            &mut state,
            &rules,
            Actor::Player(player),
            command.clone(),
            &mut NoopSink,
        )
        .map_err(|e| format!("day {}: {command:?} refused: {e:?}", state.day()))?;
        if let (Some((hero, buried)), Some(t)) = (dig, turn.as_mut()) {
            t.events.push(dig_json(&state, hero, buried));
            t.dug = true;
        }
    }
    Ok(out)
}

/// A computer player's Grail target and its team's Obelisk count when it was computed, as its
/// memory's record holds them (the policy's `Grail`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Grail {
    target: Option<Pos>,
    visited: u8,
}

/// The memory encoding [`grail_of`] reads: a new version may move the record's Grail.
const GRAIL_ENCODING: u32 = 17;

/// The Grail of the record `memory` holds (none before its first turn), read from its canonical
/// encoding ([`Memory::encode`], version [`GRAIL_ENCODING`]): past the turn's day, pass, flag,
/// hero sent out, visit and heroes done, the record's Eye value, reserve, means, demand, rate's
/// row, mean weight and artifacts' mean, the Grail target (a tag, then the column and row u16 and
/// the level u8) and the Obelisk count (u8).
fn grail_of(memory: &Memory) -> Result<Option<Grail>, String> {
    let bytes = memory.encode();
    let mut cursor = Cursor(&bytes);
    let version = cursor.word()?;
    if version != GRAIL_ENCODING {
        return Err(format!(
            "the memory's encoding is v{version}; `h3 ai trace` reads its Grail at \
             v{GRAIL_ENCODING} (trace.rs, `grail_of`)"
        ));
    }
    if cursor.byte()? == 0 {
        return Ok(None);
    }
    cursor.skip(4 + 1 + 1)?;
    if cursor.byte()? != 0 {
        cursor.skip(2)?;
    }
    if cursor.byte()? != 0 {
        cursor.skip(3)?;
    }
    let asleep = cursor.word()?;
    cursor.skip(asleep.saturating_mul(2).saturating_add(4))?;
    let resources = cursor.word()?;
    cursor.skip(resources.saturating_mul(12).saturating_add(1 + 4 + 4))?;
    let target = if cursor.byte()? == 0 {
        None
    } else {
        let (x, y) = (cursor.half()?, cursor.half()?);
        Some(Pos::new(x, y, cursor.byte()?))
    };
    let visited = cursor.byte()?;
    Ok(Some(Grail { target, visited }))
}

/// The bytes of an encoding still to read, little-endian.
struct Cursor<'a>(&'a [u8]);

impl Cursor<'_> {
    /// The next `n` bytes.
    fn take(&mut self, n: u32) -> Result<&[u8], String> {
        let n = usize::try_from(n).unwrap_or(usize::MAX);
        if n > self.0.len() {
            return Err(String::from("the memory's encoding ends early"));
        }
        let (taken, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(taken)
    }

    fn skip(&mut self, n: u32) -> Result<(), String> {
        self.take(n).map(|_| ())
    }

    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn half(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn word(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}

/// The turn after a call of its player that did not start it: the record's Grail `now` compared
/// with the last one printed, a `grail` event for a change (after an Obelisk visit, after a dig,
/// or the target cleared by a refused dig) and always for the call after a dig.
fn refreshed(mut turn: Turn, now: Option<Grail>) -> Turn {
    let dug = std::mem::take(&mut turn.dug);
    let Some(now) = now else {
        return turn;
    };
    let after = if dug {
        Some("dig")
    } else if turn.grail.map(|g| g.visited) != Some(now.visited) {
        Some("obelisk")
    } else if turn.grail != Some(now) {
        Some("refusal")
    } else {
        None
    };
    if let Some(after) = after {
        turn.events.push(format!(
            "{{\"event\":\"grail\",\"after\":\"{after}\",{}}}",
            grail_fields(now)
        ));
        turn.grail = Some(now);
    }
    turn
}

/// A Grail's fields: `"target":[x,y,level]` or null, `"visited":n`.
fn grail_fields(grail: Grail) -> String {
    format!(
        "\"target\":{},\"visited\":{}",
        grail.target.map_or_else(|| String::from("null"), pos_json),
        grail.visited
    )
}

/// A computer's dig: the hero (its type), its tile, whether it took the Grail (it lay buried before
/// and no longer does).
fn dig_json(state: &GameState, hero: HeroId, buried: bool) -> String {
    let at = state
        .adventure()
        .hero(hero)
        .map_or_else(|| String::from("null"), |h| pos_json(h.pos));
    format!(
        "{{\"event\":\"dig\",\"hero\":{},\"at\":{at},\"found\":{}}}",
        hero_type(state, hero),
        buried && !state.adventure().grail_buried()
    )
}

/// A battle under way (E31 T4e2): its attacking hero, tile and defenders, the hero's army and
/// experience before it.
struct Fight {
    hero: HeroId,
    tile: Pos,
    guards: Vec<(u16, u32)>,
    army: String,
    experience: u32,
}

/// The battle open in `state`, a player's or an unowned one.
fn open_battle(state: &GameState, players: u8) -> Option<&h3_game::OpenBattle> {
    (0..players)
        .find_map(|index| state.battle(PlayerId::new(index)))
        .or_else(|| state.unowned_battle())
}

/// The fight of the battle just opened: its attacker's hero, the tile, the defenders' creatures
/// with their counts summed (a monster's stack split for the battle is one stack in the original's
/// quick battle), and the attacker's army and experience as they enter.
fn open_fight(state: &GameState, players: u8) -> Option<Fight> {
    let battle = open_battle(state, players)?;
    let hero = battle.heroes()[0]?;
    let mut guards: Vec<(u16, u32)> = Vec::new();
    for stack in battle.state().stacks() {
        if stack.side.index() != 1 {
            continue;
        }
        let creature = stack.creature.raw();
        match guards.iter_mut().find(|(c, _)| *c == creature) {
            Some((_, count)) => *count += stack.count,
            None => guards.push((creature, stack.count)),
        }
    }
    guards.sort_unstable();
    Some(Fight {
        hero,
        tile: battle.tile(),
        guards,
        army: army_json(state, hero),
        experience: state.hero(hero).map_or(0, |d| d.experience),
    })
}

/// A closed battle's record: the hero (its type), the tile, the defenders, whether the hero won
/// (it is still on the map with an army), its army and experience before and after.
fn fight_json(state: &GameState, fight: &Fight) -> String {
    let guards: Vec<String> = fight
        .guards
        .iter()
        .map(|(creature, count)| format!("[{creature},{count}]"))
        .collect();
    let won = state
        .adventure()
        .hero(fight.hero)
        .is_some_and(|h| !h.army.is_empty());
    format!(
        "{{\"event\":\"fight\",\"hero\":{},\"at\":{},\"guards\":[{}],\"won\":{won},\
         \"army_before\":{},\"army_after\":{},\"experience_before\":{},\"experience_after\":{}}}",
        hero_type(state, fight.hero),
        pos_json(fight.tile),
        guards.join(","),
        fight.army,
        army_json(state, fight.hero),
        fight.experience,
        state.hero(fight.hero).map_or(0, |d| d.experience),
    )
}

/// A computer turn's record being written.
struct Turn {
    /// The JSON of its events so far.
    events: Vec<String>,
    /// The day and the start's JSON.
    day: u32,
    start: String,
    /// The walk under way: the treasury, experience and army at its start.
    walk: Option<(TraceHero, Vec<u32>, u32, String)>,
    /// The record's Grail last printed (E31 T5h).
    grail: Option<Grail>,
    /// Whether the player dug since: its next call opens with the dig's refresh.
    dug: bool,
}

/// Adds `event` of `player` to the turn's record, written out at the turn's end.
fn record(
    turn: Option<Turn>,
    out: &mut String,
    state: &GameState,
    rules: &GameRuleset,
    (player, event, grail): (PlayerId, TraceEvent, Option<Grail>),
) -> Option<Turn> {
    let treasury = || {
        state
            .treasury(player)
            .map_or_else(Vec::new, <[u32]>::to_vec)
    };
    match event {
        TraceEvent::TurnStart(start) => Some(Turn {
            events: Vec::new(),
            day: start.day,
            start: start_json(&start, state, player, grail),
            walk: None,
            grail,
            dug: false,
        }),
        TraceEvent::HeroTurn { hero, second } => turn.map(|mut t| {
            t.events.push(format!(
                "{{\"event\":\"hero\",\"pass\":{},\"hero\":{}}}",
                if second { 2 } else { 1 },
                hero_json(state, &hero)
            ));
            t
        }),
        TraceEvent::Search(search) => turn.map(|mut t| {
            t.events.push(search_json(state, &search));
            t
        }),
        TraceEvent::WalkStart(hero) => turn.map(|mut t| {
            let details = state.hero(hero.hero);
            let experience = details.map_or(0, |d| d.experience);
            t.walk = Some((hero, treasury(), experience, army_json(state, hero.hero)));
            t
        }),
        TraceEvent::WalkEnd(hero) => turn.map(|mut t| {
            let (from, before, experience, army) =
                t.walk
                    .take()
                    .unwrap_or((hero, Vec::new(), 0, String::from("[]")));
            let after = state.hero(hero.hero).map_or(0, |d| d.experience);
            t.events.push(format!(
                "{{\"event\":\"walk\",\"hero\":{},\"from\":{},\"to\":{},\"points_before\":{},\
                 \"points_after\":{},\"resources_before\":{},\"resources_after\":{},\
                 \"experience_before\":{experience},\"experience_after\":{after},\
                 \"army_before\":{army},\"army_after\":{},\"plan_after\":{}}}",
                hero_type(state, hero.hero),
                pos_json(from.at),
                pos_json(hero.at),
                from.points,
                hero.points,
                list_json(&before),
                list_json(&treasury()),
                army_json(state, hero.hero),
                plan_json(hero.plan),
            ));
            t
        }),
        TraceEvent::Middle { mean } => turn.map(|mut t| {
            t.events.push(format!(
                "{{\"event\":\"middle\",\"resources\":{},\"mean\":{mean}}}",
                list_json(&treasury())
            ));
            t
        }),
        TraceEvent::TurnEnd(heroes) => {
            if let Some(t) = turn {
                let heroes: Vec<String> = heroes.iter().map(|h| hero_json(state, h)).collect();
                let kits: Vec<String> = heroes_of(state, player)
                    .map(|hero| kit_json(state, hero))
                    .collect();
                let _ = writeln!(
                    out,
                    "{{\"kind\":\"turn\",\"day\":{},\"player\":{},\"start\":{},\"events\":[{}],\
                     \"end\":{{\"heroes\":[{}],\"resources\":{},\"towns\":{},\"objects\":{},\
                     \"kits\":[{}],\"offers\":{}}}}}",
                    t.day,
                    state.colour(player).unwrap_or(0),
                    t.start,
                    t.events.join(","),
                    heroes.join(","),
                    list_json(&treasury()),
                    towns_json(state, rules, player),
                    objects_json(state, rules),
                    kits.join(","),
                    offers_json(state, player),
                );
            }
            None
        }
    }
}

/// The start record: the game's players, every hero's details, the chests' contents, the
/// objects and the treasuries.
fn start_line(out: &mut String, state: &GameState, rules: &GameRuleset, options: &TraceOptions) {
    let adventure = state.adventure();
    let players: Vec<String> = (0..state.players())
        .filter_map(|index| {
            let player = PlayerId::new(u8::try_from(index).ok()?);
            Some(format!(
                "{{\"player\":{index},\"colour\":{},\"human\":{},\"resources\":{}}}",
                state.colour(player)?,
                state.human(player)?,
                list_json(state.treasury(player)?),
            ))
        })
        .collect();
    let heroes: Vec<String> = adventure
        .heroes()
        .iter()
        .map(|hero| details_json(state, hero))
        .collect();
    let offers: Vec<String> = (0..state.players())
        .filter_map(|index| {
            let player = PlayerId::new(u8::try_from(index).ok()?);
            Some(format!(
                "{{\"colour\":{},\"offers\":{}}}",
                state.colour(player)?,
                offers_json(state, player)
            ))
        })
        .collect();
    let stock: Vec<i32> = adventure
        .merchants_stock()
        .iter()
        .map(|a| a.map_or(-1, |a| i32::from(a.raw())))
        .collect();
    let _ = writeln!(
        out,
        "{{\"kind\":\"start\",\"seed\":{},\"difficulty\":{},\"day\":{},\"players\":[{}],\
         \"heroes\":[{}],\"chests\":{},\"objects\":{},\"taverns\":[{}],\"guilds\":{},\
         \"stock\":{}}}",
        options.seed,
        options.difficulty,
        state.day(),
        players.join(","),
        heroes.join(","),
        chests_json(state, rules),
        objects_json(state, rules),
        offers.join(","),
        guilds_json(state),
        list_json(&stock),
    );
}

/// The hero type's index of `hero` (the original's hero index), -1 for none.
fn hero_type(state: &GameState, hero: HeroId) -> i32 {
    state
        .hero(hero)
        .map_or(-1, |details| i32::from(details.hero_type.raw()))
}

/// A hero's details: its type, owner, tile, points, primary skills, mana, experience, level,
/// skills and army.
fn details_json(state: &GameState, hero: &HeroOnMap) -> String {
    let Some(details) = state.hero(hero.id) else {
        return String::from("null");
    };
    let skills: Vec<String> = details
        .skills
        .iter()
        .map(|(skill, level)| format!("[{},{level}]", skill.raw()))
        .collect();
    format!(
        "{{\"hero\":{},\"id\":{},\"owner\":{},\"at\":{},\"points\":{},\"max_points\":{},\
         \"primary\":{},\"mana\":{},\"experience\":{},\"level\":{},\"skills\":[{}],\"army\":{}}}",
        details.hero_type.raw(),
        hero.id.raw(),
        state.colour(hero.owner).unwrap_or(0),
        pos_json(hero.pos),
        hero.movement,
        hero.max_movement,
        list_json(&details.primary),
        details.mana,
        details.experience,
        details.level,
        skills.join(","),
        army_json(state, hero.id),
    )
}

/// A hero at a point of the turn: its type, tile, points (the overlay applied), kept plan, army
/// and experience.
fn hero_json(state: &GameState, hero: &TraceHero) -> String {
    format!(
        "{{\"hero\":{},\"at\":{},\"points\":{},\"plan\":{},\"army\":{},\"experience\":{}}}",
        hero_type(state, hero.hero),
        pos_json(hero.at),
        hero.points,
        plan_json(hero.plan),
        army_json(state, hero.hero),
        state.hero(hero.hero).map_or(0, |d| d.experience),
    )
}

/// The turn start's records, with the record's Grail `grail` (null before a record).
fn start_json(
    start: &TraceStart,
    state: &GameState,
    player: PlayerId,
    grail: Option<Grail>,
) -> String {
    let weights: Vec<String> = start
        .weights
        .iter()
        .map(|&w| f64_bits(w).to_string())
        .collect();
    let experience: Vec<String> = start
        .experience
        .iter()
        .map(|&(hero, bits)| format!("[{},{bits}]", hero_type(state, hero)))
        .collect();
    format!(
        "{{\"flag\":{},\"eyes\":{},\"reserve\":{},\"means\":{},\"demand\":{},\"markets\":{},\
         \"weight_bits\":[{}],\"mean\":{},\"artifacts\":{},\"experience\":[{}],\"resources\":{},\
         \"grail\":{}}}",
        start.flag,
        start.eyes,
        list_json(&start.reserve),
        list_json(&start.means),
        list_json(&start.demand),
        start.markets,
        weights.join(","),
        start.mean,
        start.artifacts,
        experience.join(","),
        list_json(state.treasury(player).unwrap_or(&[])),
        grail.map_or_else(
            || String::from("null"),
            |g| format!("{{{}}}", grail_fields(g))
        ),
    )
}

/// One run of the destination.
fn search_json(state: &GameState, search: &TraceSearch) -> String {
    let candidates: Vec<String> = search.candidates.iter().map(|&pos| pos_json(pos)).collect();
    let scored: Vec<String> = search
        .scored
        .iter()
        .map(|&(pos, rate)| format!("[{},{},{},{rate}]", pos.x, pos.y, pos.level))
        .collect();
    let draws: Vec<String> = search
        .draws
        .iter()
        .map(|&(pos, draw)| format!("[{},{},{},{draw}]", pos.x, pos.y, pos.level))
        .collect();
    format!(
        "{{\"event\":\"search\",\"hero\":{},\"replan\":{},\"budget\":{},\"short\":{},\
         \"chosen\":{},\"value\":{},\"cost\":{},\"near\":{},\"must_go\":{},\"rate\":{},\
         \"score\":{},\"plan\":{},\"candidates\":[{}],\"scored\":[{}],\"draws\":[{}]}}",
        hero_type(state, search.hero),
        search.replan,
        search.budget,
        search.short,
        search.chosen.map_or_else(|| String::from("null"), pos_json),
        search.value,
        search.cost,
        search.near,
        search.must_go,
        search.rate,
        search.score,
        plan_json(search.plan),
        candidates.join(","),
        scored.join(","),
        draws.join(","),
    )
}

/// The chests' contents (ADV-PIK-005): each Treasure Chest's anchor with its gold, or its
/// artifact's id.
fn chests_json(state: &GameState, rules: &GameRuleset) -> String {
    let adventure = state.adventure();
    let chests: Vec<String> = adventure
        .map()
        .objects()
        .iter()
        .filter(|object| {
            object
                .object_type
                .and_then(|ty| rules.adventure().object_type(ty))
                .is_some_and(|ty| matches!(ty.kind, h3_adventure::ObjectKind::Chest(_)))
        })
        .map(|object| {
            let artifact = object.resolved.artifact().map(|a| a.raw());
            let gold = object.contents.first().map_or(0, |&(_, amount)| amount);
            format!(
                "{{\"anchor\":{},\"gold\":{gold},\"artifact\":{}}}",
                pos_json(object.anchor),
                artifact.map_or_else(|| String::from("null"), |a| a.to_string())
            )
        })
        .collect();
    format!("[{}]", chests.join(","))
}

/// Every object of the static map: its anchor, type's key, contents, whether it left the map
/// and its owner's colour.
fn objects_json(state: &GameState, rules: &GameRuleset) -> String {
    let adventure = state.adventure();
    let objects: Vec<String> = adventure
        .map()
        .objects()
        .iter()
        .enumerate()
        .filter_map(|(index, object)| {
            let ty = rules.adventure().object_type(object.object_type?)?;
            let contents: Vec<String> = object
                .contents
                .iter()
                .map(|&(resource, amount)| format!("[{},{amount}]", resource.raw()))
                .collect();
            let owner = adventure.owner(index).and_then(|owner| state.colour(owner));
            Some(format!(
                "{{\"anchor\":{},\"type\":\"{}\",\"contents\":[{}],\"removed\":{},\"owner\":{}}}",
                pos_json(object.anchor),
                ty.key,
                contents.join(","),
                adventure.is_removed(index),
                owner.map_or_else(|| String::from("null"), |c| c.to_string()),
            ))
        })
        .collect();
    format!("[{}]", objects.join(","))
}

/// `player`'s towns: the entrance, the garrison hero, the visitor, the garrison's army, the
/// buildings standing by their original ids ascending (the original's +0x150) and the creatures
/// available by index (+0x16).
fn towns_json(state: &GameState, rules: &GameRuleset, player: PlayerId) -> String {
    let adventure = state.adventure();
    let map = adventure.map();
    let towns: Vec<String> = (0..map.towns().len())
        .filter_map(|index| {
            let town = h3_contracts::TownId::new(u16::try_from(index).ok()?);
            let object = map.town_object(town)?;
            (adventure.owner(object) == Some(player)).then(|| {
                let anchor = map.objects().get(object).map(|o| o.anchor);
                let garrison: Vec<String> = adventure
                    .town_garrison(object)
                    .unwrap_or(&[])
                    .iter()
                    .map(|s| format!("[{},{}]", s.creature.raw(), s.count))
                    .collect();
                let (built, recruits) = state.towns().get(town).map_or_else(
                    || (Vec::new(), Vec::new()),
                    |record| {
                        let def = rules.towns().town(record.faction());
                        let mut ids: Vec<u8> = def.map_or_else(Vec::new, |def| {
                            record
                                .standing(def)
                                .iter()
                                .filter_map(|b| def.building(b).and_then(|b| b.original_id))
                                .collect()
                        });
                        ids.sort_unstable();
                        (ids, record.available_all().to_vec())
                    },
                );
                format!(
                    "{{\"anchor\":{},\"garrison_hero\":{},\"visitor\":{},\"garrison\":[{}],\
                     \"built\":{},\"recruits\":{}}}",
                    anchor.map_or_else(|| String::from("null"), pos_json),
                    adventure
                        .town_hero(town)
                        .map_or(-1, |hero| hero_type(state, hero.id)),
                    adventure
                        .town_visitor(town)
                        .map_or(-1, |hero| hero_type(state, hero)),
                    garrison.join(","),
                    list_json(&built),
                    list_json(&recruits),
                )
            })
        })
        .collect();
    format!("[{}]", towns.join(","))
}

/// Every town's mage guild slots (TWN-GLD-002, drawn at the game's build), in the map's town
/// order: per level 1 to 5 its six slots, each a spell's id or -1.
fn guilds_json(state: &GameState) -> String {
    let count = state.adventure().map().towns().len();
    let towns: Vec<String> = (0..count)
        .map(|index| {
            let town = u16::try_from(index)
                .ok()
                .and_then(|i| state.towns().get(h3_contracts::TownId::new(i)));
            let levels: Vec<String> = (1..=5_u8)
                .map(|level| {
                    let slots: Vec<i32> = town.map_or_else(Vec::new, |t| {
                        t.guild()
                            .level(level)
                            .map(|s| s.map_or(-1, |s| i32::from(s.raw())))
                            .collect()
                    });
                    list_json(&slots)
                })
                .collect();
            format!("[{}]", levels.join(","))
        })
        .collect();
    format!("[{}]", towns.join(","))
}

/// `player`'s heroes on the map in the map's order, then its towns' garrison heroes in town order.
fn heroes_of(state: &GameState, player: PlayerId) -> impl Iterator<Item = HeroId> + '_ {
    let adventure = state.adventure();
    let on_map = adventure.heroes().iter();
    let garrisons = adventure.town_heroes().iter().map(|(_, hero)| hero);
    on_map
        .chain(garrisons)
        .filter(move |hero| hero.owner == player)
        .map(|hero| hero.id)
}

/// A hero's kit: its type, spell points, spells, worn artifacts by slot (-1 empty) and backpack.
fn kit_json(state: &GameState, hero: HeroId) -> String {
    let Some(details) = state.hero(hero) else {
        return String::from("null");
    };
    let worn: Vec<i32> = details
        .worn
        .iter()
        .map(|a| a.as_ref().map_or(-1, |a| i32::from(a.artifact.raw())))
        .collect();
    let backpack: Vec<i32> = details
        .backpack
        .iter()
        .map(|a| i32::from(a.artifact.raw()))
        .collect();
    let spells: Vec<i32> = details.spells.iter().map(|s| i32::from(s.raw())).collect();
    format!(
        "{{\"hero\":{},\"mana\":{},\"spells\":{},\"worn\":{},\"backpack\":{}}}",
        details.hero_type.raw(),
        details.mana,
        list_json(&spells),
        list_json(&worn),
        list_json(&backpack),
    )
}

/// `player`'s two tavern offers by slot: each the offered hero's type, experience, level, primary
/// skills, spell points, skills, spells and army (its away record's), or null.
fn offers_json(state: &GameState, player: PlayerId) -> String {
    let slots = state
        .player_tavern(player)
        .map_or([None, None], |t| t.slots);
    let offers: Vec<String> = slots
        .iter()
        .map(|slot| {
            slot.map_or_else(
                || String::from("null"),
                |ty| {
                    let details = state.hero_record(ty).and_then(|hero| state.hero(hero));
                    let army: Vec<String> = state.away_hero(ty).map_or_else(Vec::new, |away| {
                        away.0
                            .iter()
                            .map(|s| format!("[{},{},{}]", s.slot, s.creature.raw(), s.count))
                            .collect()
                    });
                    details.map_or_else(
                        || format!("{{\"hero\":{},\"army\":[{}]}}", ty.raw(), army.join(",")),
                        |d| {
                            let skills: Vec<String> = d
                                .skills
                                .iter()
                                .map(|(skill, level)| format!("[{},{level}]", skill.raw()))
                                .collect();
                            let spells: Vec<i32> =
                                d.spells.iter().map(|s| i32::from(s.raw())).collect();
                            format!(
                                "{{\"hero\":{},\"experience\":{},\"level\":{},\"primary\":{},\
                                 \"mana\":{},\"skills\":[{}],\"spells\":{},\"army\":[{}]}}",
                                ty.raw(),
                                d.experience,
                                d.level,
                                list_json(&d.primary),
                                d.mana,
                                skills.join(","),
                                list_json(&spells),
                                army.join(","),
                            )
                        },
                    )
                },
            )
        })
        .collect();
    format!("[{}]", offers.join(","))
}

/// A computer's command other than a move or its turn's end, for reading (not compared): its
/// debug text.
fn command_json(command: &GameCommand, state: &GameState, player: PlayerId) -> String {
    let text = format!("{command:?}")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    format!(
        "{{\"event\":\"command\",\"text\":\"{text}\",\"resources\":{}}}",
        list_json(state.treasury(player).unwrap_or(&[]))
    )
}

/// A hero's army: `[creature, count]` by slot.
fn army_json(state: &GameState, hero: HeroId) -> String {
    let army = state
        .adventure()
        .hero(hero)
        .map_or(&[][..], |h| &h.army[..]);
    let stacks: Vec<String> = army
        .iter()
        .map(|s| format!("[{},{},{}]", s.slot, s.creature.raw(), s.count))
        .collect();
    format!("[{}]", stacks.join(","))
}

fn pos_json(pos: Pos) -> String {
    format!("[{},{},{}]", pos.x, pos.y, pos.level)
}

fn plan_json(plan: Option<TracePlan>) -> String {
    plan.map_or_else(
        || String::from("null"),
        |plan| {
            format!(
                "{{\"destination\":{},\"beyond\":{},\"must_go\":{}}}",
                pos_json(plan.destination),
                plan.beyond,
                plan.must_go
            )
        },
    )
}

fn list_json<T: ToString>(items: &[T]) -> String {
    let items: Vec<String> = items.iter().map(ToString::to_string).collect();
    format!("[{}]", items.join(","))
}

/// The IEEE 754 binary64 bit pattern of `x`, a value the engine rounded to double precision
/// (`h3_kernel::arith::DOUBLE_BITS`), exact: its magnitude scaled by a power of 2 until 62 bits
/// hold it, then normalised (no float arithmetic). `X87` holds no bit below 2^-64 (a value below
/// 2^-11 is not exact there already; no weight is one), and a value below 2^-64 counts as 0.
pub fn f64_bits(x: SignedX87) -> u64 {
    let sign = u64::from(x.is_negative()) << 63;
    let magnitude = x.magnitude();
    // Find the scale k with the value × 2^k in [2^61, 2^62): exact, at most 53 significant bits.
    let mut k: i32 = 0;
    let mut v = magnitude;
    let whole = v.trunc();
    if whole == 0 {
        for _ in 0..4 {
            if v.trunc() != 0 {
                break;
            }
            v = v.times(X87::int(1 << 16));
            k += 16;
        }
        if v.trunc() == 0 {
            return sign;
        }
    }
    let bits = 64 - i32::try_from(v.trunc().leading_zeros()).unwrap_or(0);
    let shift = 62 - bits;
    let scaled = if shift >= 0 {
        v.times(X87::int(1 << shift)).trunc()
    } else {
        v.trunc() >> (-shift)
    };
    k += shift;
    // value = scaled × 2^-k, scaled in [2^61, 2^62): the top bit at 61.
    let exponent = 61 - k;
    let mantissa = scaled >> 9;
    sign | (u64::try_from(exponent + 1023).unwrap_or(0) << 52) | (mantissa & ((1 << 52) - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E31 T5h: the record's Grail read from a memory's canonical encoding (v17, written by hand:
    /// a turn with one hero done and a record whose Grail target is (12, 34) at one Obelisk), and
    /// none from a memory before its first turn. A new encoding version fails here first.
    #[test]
    fn the_record_s_grail_is_read_from_the_memory_s_encoding() {
        assert_eq!(grail_of(&Memory::new()), Ok(None));
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&GRAIL_ENCODING.to_le_bytes());
        bytes.push(1);
        bytes.extend_from_slice(&3_u32.to_le_bytes());
        bytes.extend_from_slice(&[1, 1, 0, 0]);
        bytes.extend_from_slice(&1_u32.to_le_bytes());
        bytes.extend_from_slice(&5_u16.to_le_bytes());
        bytes.extend_from_slice(&0_i32.to_le_bytes());
        bytes.extend_from_slice(&7_u32.to_le_bytes());
        bytes.extend_from_slice(&[0; 7 * 3 * 4]);
        bytes.push(1);
        bytes.extend_from_slice(&[0; 8]);
        bytes.push(1);
        bytes.extend_from_slice(&12_u16.to_le_bytes());
        bytes.extend_from_slice(&34_u16.to_le_bytes());
        bytes.extend_from_slice(&[0, 1]);
        // The record's heroes, threats and towns (empty); the frame: no selection, an empty
        // overlay, no walk, errand or fold, no marks of either day; no kept plan.
        bytes.extend_from_slice(&[0; 3 * 4]);
        bytes.extend_from_slice(&[0; 1 + 4 + 3]);
        bytes.extend_from_slice(&[0; 3 * 4]);
        let memory = Memory::decode(&bytes).expect("a v17 memory");
        assert_eq!(memory.encode(), bytes);
        assert_eq!(
            grail_of(&memory),
            Ok(Some(Grail {
                target: Some(Pos::new(12, 34, 0)),
                visited: 1
            }))
        );
    }

    /// E31 T5h: a call's Grail against the last printed: an Obelisk's refresh (the count
    /// changed), the dig's (always), a refused dig's clearing, and nothing for no change.
    #[test]
    fn a_refresh_is_printed_with_what_it_follows() {
        let none = Grail {
            target: None,
            visited: 0,
        };
        let at = Grail {
            target: Some(Pos::new(3, 10, 0)),
            visited: 1,
        };
        let turn = |grail: Grail, dug: bool| Turn {
            events: Vec::new(),
            day: 2,
            start: String::new(),
            walk: None,
            grail: Some(grail),
            dug,
        };
        let after = |t: Turn, now: Grail| {
            let t = refreshed(t, Some(now));
            (t.events, t.grail, t.dug)
        };
        assert_eq!(
            after(turn(none, false), at),
            (
                vec![String::from(
                    "{\"event\":\"grail\",\"after\":\"obelisk\",\"target\":[3,10,0],\"visited\":1}"
                )],
                Some(at),
                false
            )
        );
        let (events, _, dug) = after(turn(at, true), at);
        assert_eq!((events.len(), dug), (1, false));
        assert!(events[0].contains("\"after\":\"dig\""));
        let cleared = Grail {
            target: None,
            visited: 1,
        };
        let (events, grail, _) = after(turn(at, false), cleared);
        assert!(events[0].contains("\"after\":\"refusal\",\"target\":null"));
        assert_eq!(grail, Some(cleared));
        assert_eq!(after(turn(at, false), at), (Vec::new(), Some(at), false));
    }

    #[test]
    fn a_weight_s_bits_are_its_double_s() {
        for value in [1.0_f64, 0.5, 1250.75, 0.001, 999_999.0, 0.1] {
            let bits = value.to_bits();
            // The value as an f32-free fraction: its binary64 mantissa and exponent.
            let x = SignedX87::int(i64::try_from(bits & ((1 << 52) - 1) | (1 << 52)).unwrap())
                .over(SignedX87::int(1 << 52))
                .unwrap();
            let exponent = i32::try_from((bits >> 52) & 0x7FF).unwrap() - 1023;
            let x = (0..exponent.unsigned_abs()).fold(x, |x, _| {
                if exponent >= 0 {
                    x.times(SignedX87::int(2))
                } else {
                    x.over(SignedX87::int(2)).unwrap()
                }
            });
            assert_eq!(f64_bits(x), bits, "{value}");
            assert_eq!(f64_bits(x.negated()), bits | 1 << 63, "-{value}");
        }
        assert_eq!(f64_bits(SignedX87::ZERO), 0);
    }
}
