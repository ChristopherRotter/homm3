//! The running map compared with the view its seat was told (E24 M8 T9, the review's R3-9;
//! design-m8 §8.51): what the timeline shows of a seat's record against the seat's folded
//! observation drawn afresh ([`h3_map_view::engine::start`]), so that a told fact the running view
//! does not take shows as a difference. Before it the seats' observations were checked against
//! the engine and the window's frames against a second run of the same loop: a fact the timeline
//! never read passed both.

use std::collections::BTreeMap;

use h3_game::GameRuleset;
use h3_map::model::Pos;
use h3_map_view::art::told::ToldArt;
use h3_map_view::director;
use h3_map_view::engine::{self, GameRecord};
use h3_map_view::live::{Buttons, Explored, Live, LiveObject};
use h3_map_view::objects;
use h3_map_view::reach::Hosted;
use h3_map_view::replay::Replay;
use h3_map_view::scene::ViewAt;
use h3_map_view::timeline::{Action, Draw, Hotkey, Loop, Rules, Sighted};
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{GameEvent, GameObservation};

use super::{Assets, CELLS, Painter, played_of, told_record};

/// A wandering monster's class.
const MONSTER: u32 = 54;

/// What a record holds as [`super::for_live`] reads it: the viewer's commands, the objects its
/// frames told by its end and what its own turns told of the map apart (`Played::loose`).
type Held = (Vec<engine::Command>, ToldArt, Vec<Sighted>);

/// What `record` holds ([`Held`]).
///
/// # Errors
/// As [`super::for_live`]'s.
fn commands(
    assets: &Assets<'_>,
    (record, rules, live): (GameRecord, &GameRuleset, engine::Live),
    label: String,
) -> Result<Held, String> {
    let (loaded, told) = told_record(assets, (record, rules, live), &label)?;
    let played = played_of(assets, engine::Art::Told(&told), &loaded, rules, label)?;
    Ok((played.commands, played.told.unwrap_or(told), played.loose))
}

/// What the last turn of the player `viewer`'s own in `record` told of the map apart, of the
/// record's `loose` facts: the window gives it to the map in that turn (`Replay::learn`), a
/// record's player with the walk or turn table after it, which the record may not hold yet.
fn own_last(
    assets: &Assets<'_>,
    (record, rules, live): (&GameRecord, &GameRuleset, &engine::Live),
    (viewer, loose): (u8, &[Sighted]),
) -> Result<Sighted, String> {
    let began = |m: &ServerMessage| match m {
        ServerMessage::GameEvents { events, .. } => events
            .iter()
            .any(|e| matches!(e, GameEvent::TurnStarted { player } if *player == viewer)),
        _ => false,
    };
    let before = match record.messages.iter().rposition(began) {
        Some(n) => {
            let record = GameRecord {
                header: record.header.clone(),
                messages: record.messages[..n].to_vec(),
            };
            let label = "the turns before".to_owned();
            commands(assets, (record, rules, live.clone()), label)?
                .2
                .len()
        }
        None => 0,
    };
    let mut told = Sighted::default();
    for facts in &loose[before..] {
        told.add(facts.clone());
    }
    Ok(told)
}

/// When the map is given the facts of its viewer's last own turn: right before the End Turn the
/// commands `given` end it with, by what the map was `directed`, else at the end (after an earlier End
/// Turn the last turn is still open: what its walks take would be off the map before them, no box of
/// theirs opened, and the OK for it the map's own Enter).
fn learnt_at(directed: &director::Directed, given: &[engine::Command]) -> u32 {
    let walks = |c: &&engine::Command| {
        matches!(
            c,
            engine::Command::Walk { .. } | engine::Command::Visit { .. } | engine::Command::EndTurn
        )
    };
    if given.iter().rfind(walks) != Some(&engine::Command::EndTurn) {
        return directed.end;
    }
    let ends = |given: &[Action]| {
        given
            .iter()
            .any(|a| matches!(a, Action::Key(Hotkey::EndTurn)))
    };
    let mut actions = directed.actions.iter().rev();
    (actions.find(|(_, given)| ends(given))).map_or(directed.end, |(&t, _)| t.saturating_sub(1))
}

impl<'a> Painter<'a> {
    /// The drawing of the start `table` on the objects `told`.
    fn of_start(
        assets: &'a Assets<'a>,
        told: &ToldArt,
        table: &toml::Table,
    ) -> Result<Self, String> {
        let corner = ViewAt { x: 0, y: 0, z: 0 };
        Self::of_told(assets, told, ("the view", table), corner)
    }

    /// The live part as it is.
    fn live(&self) -> &Live {
        &self.live
    }

    /// The live part with `draw` laid over it (E24 M8 T9, R3-9: what the running map shows).
    fn laid(&mut self, draw: &Draw, buttons: Buttons) -> Result<&Live, String> {
        self.scene(draw, buttons)?;
        Ok(&self.live)
    }

    /// Whether a tile the map's object `i` covers (its template's cells it blocks or is visited
    /// on, else its anchor) is one of `explored`.
    fn shows(&self, i: usize, explored: &Explored) -> bool {
        let Some((object, template)) =
            (self.art.objects.get(i)).zip(objects::template(&self.art, i))
        else {
            return false;
        };
        let at = [object.anchor.x, object.anchor.y].map(i32::from);
        let cells = (0..CELLS[1]).flat_map(|dy| (0..CELLS[0]).map(move |dx| (dx, dy)));
        let covered = |&(dx, dy): &(u8, u8)| {
            (dx, dy) == (0, 0) || !template.passable(dx, dy) || template.visitable(dx, dy)
        };
        cells.filter(covered).any(|(dx, dy)| {
            let (x, y) = (at[0] - i32::from(dx), at[1] - i32::from(dy));
            explored.explored(x, y, object.anchor.z)
        })
    }

    /// The class the map's object `i` is drawn as in `object`, its template's or what it became.
    fn class(&self, i: usize, object: &LiveObject) -> u32 {
        let own = || objects::template(&self.art, i).map(|t| t.class);
        (object.drawn.as_ref().map(|d| d.class))
            .or_else(own)
            .unwrap_or(0)
    }

    /// The DEF the map's object `i` is drawn with as `object`, upper-cased.
    fn def(&self, i: usize, object: &LiveObject) -> String {
        let own = || {
            let template = self.art.objects.get(i)?.template;
            Some(self.art.templates.get(template)?.def.clone())
        };
        (object.drawn.as_ref().map(|d| d.def.clone()))
            .or_else(own)
            .unwrap_or_default()
            .to_ascii_uppercase()
    }
}

/// An object as the map shows it: its DEF, its owner's colour and a monster's word.
type ObjectShown = (String, Option<u8>, Option<u32>);

/// What a map shows of the told facts, by the told objects' indexes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Facts {
    /// The tiles explored.
    explored: Explored,
    /// Each object standing on the map with a tile of its explored: its DEF, its owner's colour
    /// and a monster's word; none for any other.
    objects: Vec<Option<ObjectShown>>,
    /// Each hero on the map by its type: its tile, its owner's colour and its boat's type.
    heroes: BTreeMap<u8, (Pos, u8, Option<u8>)>,
    /// The empty boats' types by their tiles.
    boats: BTreeMap<(u8, u8, u8), u8>,
}

impl Facts {
    /// What the live part `live` shows, its objects' DEFs by `painter`'s art, its heroes' types
    /// `types` (the mouse-over's) and its monsters' `words`.
    fn of(painter: &Painter<'_>, live: &Live, types: &[u8], words: &[Option<u32>]) -> Self {
        let objects = (live.objects.iter().enumerate())
            .map(|(i, object)| {
                let seen = painter.shows(i, &live.explored);
                let word = words.get(i).copied().flatten();
                let word = word.filter(|_| painter.class(i, object) == MONSTER);
                (object.standing && seen).then(|| (painter.def(i, object), object.owner, word))
            })
            .collect();
        let heroes = (live.heroes.iter().zip(types).enumerate())
            .filter(|(i, _)| !live.left.contains(i))
            .map(|(_, (h, &id))| (id, (h.at, h.owner, h.boat.map(|b| b.kind))))
            .collect();
        let boats = (live.boats.iter())
            .map(|b| ((b.at.z, b.at.y, b.at.x), b.kind))
            .collect();
        Self {
            explored: live.explored.clone(),
            objects,
            heroes,
            boats,
        }
    }

    /// What the running map `map` shows, its draws laid out by `painter`.
    pub(crate) fn running(painter: &mut Painter<'_>, map: &Loop) -> Result<Self, String> {
        let facts = (map.hover().map(h3_map_view::hover::Hover::facts)).ok_or("no mouse-over")?;
        let types: Vec<u8> = facts.heroes.iter().map(|h| h.0).collect();
        let live = painter.laid(map.drawn(), map.buttons())?.clone();
        Ok(Self::of(painter, &live, &types, &facts.words))
    }

    /// What the view `observation` shows drawn afresh on the objects `told` it was told so far.
    pub(crate) fn told(
        assets: &Assets<'_>,
        (observation, told): (&GameObservation, &ToldArt),
        rules: &GameRuleset,
        header: &GameRecord,
    ) -> Result<Self, String> {
        let record = GameRecord {
            header: header.header.clone(),
            messages: vec![ServerMessage::GameSnapshot {
                n: header.header.first,
                observation: observation.clone(),
            }],
        };
        let failed = |e: engine::Refused| e.to_string();
        let loaded = engine::live(record, rules, engine::Live::default()).map_err(failed)?;
        let (towns, records) = (&assets.tables.map.towns, &assets.tables.records);
        let art = engine::Art::Told(told);
        let start =
            engine::start(&loaded, art, assets.templates, towns, records, rules).map_err(failed)?;
        let painter = Painter::of_start(assets, told, &start.table)?;
        let facts = painter.live().hover.as_ref().ok_or("no mouse-over")?;
        let types: Vec<u8> = facts.heroes.iter().map(|h| h.0).collect();
        Ok(Self::of(&painter, painter.live(), &types, &facts.words))
    }

    /// Where this (the running map's) differs from `told` (its view's), a line each; the heroes
    /// this shows and `told` does not are named apart: one that left the viewer's sight stands
    /// where its last told step went, under the fog (MCL-Q44 (a)).
    pub(crate) fn differences(&self, told: &Self) -> (Vec<String>, Vec<u8>) {
        let mut lines = Vec::new();
        let (size, levels) = told.explored.size();
        let mut tiles = [Vec::new(), Vec::new()];
        for z in 0..levels {
            for y in 0..size {
                for x in 0..size {
                    let at = [x, y].map(|v| i32::try_from(v).unwrap_or(i32::MAX));
                    let z = u8::try_from(z).unwrap_or(u8::MAX);
                    let of = |e: &Explored| e.explored(at[0], at[1], z);
                    match (of(&self.explored), of(&told.explored)) {
                        (false, true) => tiles[0].push((x, y, z)),
                        (true, false) => tiles[1].push((x, y, z)),
                        _ => {}
                    }
                }
            }
        }
        for (what, tiles) in ["black", "still open"].iter().zip(&tiles) {
            if let Some(first) = tiles.first() {
                lines.push(format!("{} tiles {what}, {first:?} first", tiles.len()));
            }
        }
        let count = self.objects.len().max(told.objects.len());
        for i in 0..count {
            let (ours, theirs) = (self.objects.get(i), told.objects.get(i));
            if ours != theirs {
                lines.push(format!("object {i}: {ours:?}, told {theirs:?}"));
            }
        }
        let mut last_seen = Vec::new();
        for (id, ours) in &self.heroes {
            match told.heroes.get(id) {
                Some(theirs) if theirs == ours => {}
                Some(theirs) => lines.push(format!("hero {id}: {ours:?}, told {theirs:?}")),
                None => last_seen.push(*id),
            }
        }
        for (id, theirs) in &told.heroes {
            if !self.heroes.contains_key(id) {
                lines.push(format!("hero {id}: not shown, told {theirs:?}"));
            }
        }
        if self.boats != told.boats {
            lines.push(format!("boats {:?}, told {:?}", self.boats, told.boats));
        }
        (lines, last_seen)
    }
}

/// The record `record` played whole on its map as its frames told it (the record player's
/// commands, `h3_map_view::director`), then the map compared with the view `observation` its
/// messages fold to: the differences and the heroes shown that the view does not hold.
pub(crate) fn unlike(
    assets: &Assets<'_>,
    (record, live): (&GameRecord, &engine::Live),
    rules: &GameRuleset,
    observation: &GameObservation,
) -> Result<(Vec<String>, Vec<u8>), String> {
    let label = || "the record".to_owned();
    let (mut setup, heroes) =
        super::for_live(assets, (record.clone(), rules, live.clone()), label())?;
    let whole = (record.clone(), rules, live.clone());
    let (given, told, loose) = commands(assets, whole, label())?;
    let viewer = observation.adventure.viewer;
    let last = own_last(assets, (record, rules, live), (viewer, &loose))?;
    let timed = Rules::new(assets.tables, assets.layout, assets.bugs);
    let start = &setup.start;
    let directed = director::direct(timed.clone(), start, &given, &heroes, PACE, LONGEST)
        .map_err(|(t, why)| format!("at {t} ms: {why}"))?;
    let mut map = Loop::start(timed, start).map_err(|e| e.to_string())?;
    let at = learnt_at(&directed, &given);
    // Some redraws past its end: the comparison is of what the view last drew.
    for t in 1..=directed.end + SETTLED {
        let given = directed.actions.get(&t).map_or(&[][..], Vec::as_slice);
        if t == at {
            map.learn(at, last.clone());
        }
        map.run(t, given).map_err(|e| format!("at {t} ms: {e}"))?;
    }
    let running = Facts::running(&mut setup.painter, &map)?;
    let told = Facts::told(assets, (observation, &told), rules, record)?;
    Ok(running.differences(&told))
}

/// The record `record` played live from its first `from` messages on (E24 M8 T9): the view set up
/// on those (the viewer's End Turn the last of its commands), then every later message told alone
/// and grafted on as the window grafts it ([`crate::window::grafted`]), some seconds after the one
/// before; the map compared as [`unlike`] compares it, and the whole view run again from its start
/// the same (the window's headless check). With `others` as a server's window waits (E24 M8 T11): the
/// others' turns on the map at once, their walks shown again as the viewer's own comes.
pub(crate) fn unlike_grown(
    assets: &Assets<'_>,
    (record, live, from): (&GameRecord, &engine::Live, usize),
    (rules, others): (&GameRuleset, bool),
    observation: &GameObservation,
) -> Result<(Vec<String>, Vec<u8>), String> {
    let part = |n: usize| {
        let record = GameRecord {
            header: record.header.clone(),
            messages: record.messages[..n].to_vec(),
        };
        (record, rules, live.clone())
    };
    let label = || "the record".to_owned();
    let (mut setup, heroes) = super::for_live(assets, part(from), label())?;
    let (given, _, loose) = commands(assets, part(from), label())?;
    let (begun, ..) = part(from);
    let viewer = observation.adventure.viewer;
    let last = own_last(assets, (&begun, rules, live), (viewer, &loose))?;
    let timed = Rules::new(assets.tables, assets.layout, assets.bugs);
    let mut start = setup.start;
    start.host = others.then(|| Hosted {
        others,
        ..Hosted::default()
    });
    let directed = director::direct(timed.clone(), &start, &given, &heroes, PACE, LONGEST)
        .map_err(|(t, why)| format!("at {t} ms: {why}"))?;
    let at = learnt_at(&directed, &given);
    let actions = directed.actions;
    let mut replay =
        Replay::new(timed.clone(), &start, actions.clone()).map_err(|e| e.to_string())?;
    let mut t = directed.end;
    replay
        .at(t)
        .map_err(|(t, why)| format!("at {t} ms: {why}"))?;
    replay.learn(at, &last);
    replay
        .at(t)
        .map_err(|(t, why)| format!("at {t} ms: {why}"))?;
    let mut vanished = 0;
    for n in from + 1..=record.messages.len() {
        let known = start.turns.len();
        let painter = &mut setup.painter;
        let turns = super::live_turns(painter, part(n), (&heroes, true), label())?;
        if let Some(grown) = painter.grown()? {
            start.tell(&grown);
            replay.tell(&grown);
        }
        t += 1;
        let added = crate::window::grafted(&mut start, &turns, (known, &mut vanished))
            .map_err(|why| format!("message {n}: {why}"))?;
        if !added.is_empty() {
            replay.grow_turns(t, &added);
            start.host.get_or_insert_default().grafts = replay.grafts().clone();
        }
        t += 3_000;
        replay
            .at(t)
            .map_err(|(t, why)| format!("message {n}: at {t} ms: {why}"))?;
    }
    // The walks shown, or shown again, to their end.
    let shows = |d: &Draw| d.replaying || d.aside || d.fading.is_some();
    let begun = t;
    while shows(replay.map().drawn()) {
        // (A replay run on by [`Replay::at`] alone keeps each change with its loop.)
        if t - begun > MOST_WALKED {
            return Err(format!("at {t} ms: the walks never end"));
        }
        t += SETTLED;
        replay
            .at(t)
            .map_err(|(t, why)| format!("at {t} ms: {why}"))?;
    }
    t += SETTLED;
    replay
        .at(t)
        .map_err(|(t, why)| format!("at {t} ms: {why}"))?;
    let running = Facts::running(&mut setup.painter, replay.map())?;
    let mut again = Loop::start(timed, &start).map_err(|e| e.to_string())?;
    for t in 1..=t {
        let given = actions.get(&t).map_or(&[][..], Vec::as_slice);
        if t == at {
            again.learn(at, last.clone());
        }
        again
            .run(t, given)
            .map_err(|e| format!("again at {t} ms: {e}"))?;
    }
    if again.drawn() != replay.map().drawn() {
        return Err("run again from its start the view differs".to_owned());
    }
    let (_, told, _) = commands(assets, part(record.messages.len()), label())?;
    let told = Facts::told(assets, (observation, &told), rules, record)?;
    Ok(running.differences(&told))
}

/// How long the others' walks show at most, ms.
const MOST_WALKED: u32 = 600_000;

/// How long the map draws on before it is compared, ms (the objects' redraws come each 180 ms).
const SETTLED: u32 = 400;

/// The record player's pace here: no wait to look at.
const PACE: director::Pace = director::Pace { wait: 20, hold: 5 };

/// The longest a record is played, ms.
const LONGEST: u32 = 100_000_000;

#[cfg(test)]
mod tests;
