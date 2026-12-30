//! A map set up to play and its drawing (E24 M2 T2 and T3b in `sequences`; shared with `window`
//! since T4a): a recorded sequence's or a situation's map, its live part at 0, the timeline's
//! start and actions, and the [`Painter`] that draws what the screen shows at each change (the
//! view at a draw, the cursor over it). A sequence's walk (M2 T3a, T3b) is played with the hero the
//! live part at 0 selects and the paths its recorded timeline shows; each draw moves that hero,
//! lifts it, slides the view by the walk's offset and shows the path's arrows left (the live
//! part's `walking`). A situation (the capture set's stills) stands still: its kept live part
//! (`situations/kept/<id>.toml`, `h3map.py still`) when there is one, else the map's start with
//! every tile explored but its `hidden` rectangles; a shipped map's (`map`) read from the
//! installation copy's `Maps`.

use std::cell::RefCell;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use h3_assets::fnt::Font;
use h3_formats::lod::LodArchive;
use h3_formats::text::decode_windows_1252;
use h3_game::GameRuleset;
use h3_map::Limits;

use h3_map::model::{Body, EventBody, Pos, RawMap};
use h3_map::writer::ObjectTemplate;
use h3_map_view::art::told::ToldArt;
use h3_map_view::art::{MapArt, ObjectArt, WATER};
use h3_map_view::asks::{self, Ask, Fade, Reply, Reveal, Seen, Visitor};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::{self, ComposeError, Composer, FORMAT};
use h3_map_view::damage::{Held, History, drop_held};
use h3_map_view::director::{self, Pace};
use h3_map_view::ending;
use h3_map_view::finds::plain::{self, Plain};
use h3_map_view::finds::{self, Find, FindArt, Gain, HeroShown, Lists, Told};
use h3_map_view::hover::{self, Content, Facts, Hint, Hover, Learnt, Marks, Tile};
use h3_map_view::layout::{AdventureLayout, CursorArt};
use h3_map_view::levels;
use h3_map_view::live::{
    Buttons, Calendar, ChosenTown, DateStatus, Drawn, Explored, Facing, Lifted, Live, LiveHero,
    LiveObject, Moment, Selected, Stack, Status, TOWN_CLASS, Turn, TurnStatus, Walking,
};
use h3_map_view::minimap::Shown;
use h3_map_view::notice::Notice;
use h3_map_view::objects::{self, DrawLists, Shapes};
use h3_map_view::popup::text::{Help, TileText};
use h3_map_view::popup::{self, Popup, PopupOf, Stand, TileOf};
use h3_map_view::scene::{self, Scene, TileIndex, ViewAt};
use h3_map_view::sequence::{self, DEFAULT_HERO_SPEED, DEFAULT_SCROLL_SPEED, Sequence};
use h3_map_view::situation::Situation;
use h3_map_view::sound::{Sound, TileSounds};
use h3_map_view::tables::Tables;
use h3_map_view::timeline::{
    ARTIFACT_CURSOR, Action, AfterBattle, Answer, Attacked, BATTLE_CURSOR, Before, Boats, Boxes,
    CastSeen, ChatStart, Computer, Cover, Cursor, DEFAULT_CURSOR, Defend, Defender, Direction,
    Dissolve, Draw, Events, FADE_BLACK, Fight, Found, Grown, HandOver, Hero, Hidden, LevelBox,
    Move, NextTurn, Owners, Pictures, Question, Rules, Start, Steps, Switch, Took, TownBoxes,
    TurnClock, Wake, Walked,
};
use h3_map_view::town::events::{self as town_events, EventTowns};
use h3_map_view::town::fired::Fired;
use h3_map_view::town::visit;
use h3_map_view::{clock, engine, gained, panels, scholar, shipyard, status, timeline, turn};
use h3_protocol::wire::game::{Decision, GameEvent, GameObservation, OfferKind};
use h3_render::Bugs;
use h3_render::screen::{Screen, Widening};
use h3_ui::cursor::{Cursor as Sprite, Image};
use h3_ui::message::{self, MessageBox, Picture, Style};
use h3_ui::shipyard::Open as ShipyardOpen;
use h3_ui::text::Args;
use h3_ui::town_gate::{self, Open as TownGate};
use h3_ui::ui::Item;
use h3_view::shell::start::faded;

use crate::{files, render, situation};

mod clips;
mod errands;
pub(crate) mod running;
mod steps;

/// Where the harness parks the pointer (`h3adv.py`'s `PARK`, over the right panel): a sequence's
/// start, and a situation's in the window.
pub const PARK: [i32; 2] = [700, 300];

/// A template's cells across and down (8 × 6, `Shape::new`'s).
const CELLS: [u8; 2] = [8, 6];

/// How many compositions the history keeps: a frame widened into a buffer older than that is
/// widened whole (E24 M3 T2b2).
const HISTORY: usize = 64;

/// The most assets a view decodes as it is drawn (each one the scene drawn again).
const MOST_DECODED: usize = 64;

/// A wandering monster's class and a Keymaster's Tent's (E24 M4 T2b2 part A2: a monster's
/// numbers read, a Border Guard's key).
const MONSTER: u32 = 54;
const KEYMASTER: u32 = 10;

/// A frame widened for the window (E24 M3 T2b2, *provisional*): its pixels, and what they hold.
#[derive(Debug, Default)]
pub struct Widened {
    pub xrgb: Vec<u32>,
    pub held: Option<Held>,
}

/// What every map drawn shares: the committed tables and layout, the installation copy's archives
/// and the game's object templates, whether the original's drawing bugs are reproduced.
pub struct Assets<'a> {
    pub tables: &'a Tables,
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub templates: &'a [ObjectTemplate],
    pub bugs: Bugs,
}

/// A map set up to play.
pub struct Setup<'a> {
    pub painter: Painter<'a>,
    /// The timeline's start.
    pub start: Start,
    /// The actions at their milliseconds (a situation's none).
    pub actions: BTreeMap<u32, Vec<Action>>,
    /// The recorded timeline (`timelines/<id>.txt`), if any.
    pub recorded: Option<String>,
    /// A record's battles its answers began that the map hands over as a plain cut (E24 M4 T5b1,
    /// `director::Directed::battles`): each at the millisecond the map hands it over, with the
    /// record's number of the `GameEvents` that began it (a walk's and, since E24 M4 T5b2, a
    /// switch's are the timeline's own, `Replay::battles`; E24 M4 T6, R5-2: listed once).
    pub battles: Vec<(u32, u32)>,
}

/// A whole game's record a sequence is played from (E24 M4 T4a2, design §5.13): the record (a
/// player's `h3-server record` file), the map file the engine played (its record names it by its
/// bytes' hash) and the packs' folder its rules are read from.
#[derive(Debug, Clone, Copy)]
pub struct Record<'p> {
    pub path: &'p Path,
    pub map: &'p Path,
    pub packs: &'p Path,
    /// The installation, whose texts a hidden battle's boxes take (E24 M8 T6c,
    /// `crate::hidden::catalogue`).
    pub install: &'p Path,
}

/// What a sequence takes from a record (E24 M4 T4a2): its start and turns' tables, applied after
/// the kept live part, and its walks; since E24 M4 T4b1 its visits, level-ups and its heroes'
/// experience at the start.
pub struct Played {
    pub table: toml::Table,
    pub label: String,
    pub moves: Vec<Move>,
    pub ends: Vec<Option<Pos>>,
    /// Where Space's visits put heroes, before which walk (E24 L1).
    pub sent: Vec<(usize, u16, Pos)>,
    pub visits: Vec<engine::Visit>,
    pub levels: Vec<engine::Leveled>,
    /// Since E24 M4 T4c: each walk's hero, the viewer's commands, the other players' turns in
    /// sight and the heroes the start shows.
    pub walkers: Vec<u16>,
    pub commands: Vec<engine::Command>,
    pub others: Vec<engine::OtherTurn>,
    pub shown: Vec<(u16, Pos)>,
    /// Since E24 M4 T4c2: what other players' stepless commands changed, by turn table (since
    /// E24 M4 T6 a flag and a hero lost too); since E24 M4 T6 the viewer's lists at each turn
    /// table and whether the record starts in another player's turn.
    pub between: Vec<(usize, engine::OtherEnd)>,
    pub lists: Vec<Vec<u16>>,
    /// Its towns' choices then (E24 M8 T9, R4-3).
    pub towns: Vec<Vec<Option<ChosenTown>>>,
    pub waits: bool,
    /// Since E24 M5 T6c: the battles the viewer defends.
    pub defended: Vec<engine::Defended>,
    /// Since E24 M6 T3a (MCL-Q61): the heroes' own names by type as the view's looks give them
    /// (`engine::hero_names`), play's in place of the map file's.
    pub names: BTreeMap<u8, String>,
    /// Since E24 M8 T2b3b2: play's objects as its frames told them by the record's end (the
    /// start's with those its reveals told after them); none for a record on its map's file.
    pub told: Option<ToldArt>,
    /// Since E24 M8 T9: what its own turns told of the map apart (`engine::Played::loose`).
    pub loose: Vec<timeline::Sighted>,
    /// Since E24 M8 T10: what its visits took (`engine::Played::took`; since E24 L1 the heroes
    /// they freed too, `engine::Played::freed`).
    pub took: Took,
    /// The viewer's walk in progress as it ends (L7, `engine::Played::walker`).
    pub walker: Option<engine::Walker>,
    /// Since E24 M7 T6c4: what each of the viewer's turns' starts fired, by its place among the
    /// turn tables (`engine::Played::fired`); play's boxes ([`Painter::played_starts`]).
    pub fired: Vec<(usize, Vec<Fired>)>,
    /// The viewer's first turn's place where computers played before the game's first human
    /// (`engine::Played::first_day`).
    pub first_day: Option<usize>,
    /// The window of the player whose turn began last before each of the viewer's, by the same
    /// places (`engine::Played::before`; design-m7 §7.107), under those boxes.
    pub before: Vec<(usize, TurnStatus)>,
    /// Since E24 M8 T8b: the days left to take a town told at the viewer's turns' starts, each by
    /// its place among the turn tables (`engine::Played::left`).
    pub left: Vec<(usize, u8)>,
    /// The last town's losses told on the viewer's own turns (E24 L12, `engine::Played::lost`).
    pub lost: Vec<(usize, usize)>,
    /// The objects added in play to the map's file's (E24 L12, `engine::Played::grown`).
    pub grown: Vec<engine::Grown>,
    /// Since E24 M7 T8b: what the game's start fired (`engine::Played::opening_fired`); play's
    /// first day's boxes ([`Painter::opening_starts`]).
    pub opening: Vec<Fired>,
    /// Since E24 M6 T6h: its gains' combination questions (`engine::Played::gains`).
    pub gains: Vec<engine::Gained>,
    /// Since E24 M6 T8 (R4-3): what each of play's casts' reveals told
    /// (`engine::Played::casts`), the last one's [`live_told`]'s.
    pub casts: Vec<CastSeen>,
}

/// The record's start (`engine::start`) with its turns' starts as the `turn` tables, and its
/// walks (`engine::played`) on the map `raw`, `map` the bytes of the map file the record names
/// (`record.map`).
pub fn played(
    assets: &Assets<'_>,
    raw: &RawMap,
    map: &[u8],
    record: Record<'_>,
) -> Result<Played, String> {
    let (loaded, rules) = render::load_record(record.path, map, record.packs)?;
    let art = MapArt::from_raw(raw).map_err(|e| e.to_string())?;
    played_of(
        assets,
        engine::Art::File(&art),
        &loaded,
        &rules,
        record.path.display().to_string(),
    )
}

/// What [`played`] takes from a record already loaded (`loaded`, its rules `rules`) drawn with the
/// objects `art` (its map file's, or since E24 M8 T2b3b2 play's as its frames told them), named
/// `label` in its messages (E24 M5 T2b: play's start, a record kept in memory).
pub fn played_of(
    assets: &Assets<'_>,
    art: engine::Art<'_>,
    loaded: &engine::Loaded,
    rules: &GameRuleset,
    label: String,
) -> Result<Played, String> {
    let failed = |why: &dyn std::fmt::Display| format!("{label}: {why}");
    let start = engine::start(
        loaded,
        art,
        assets.templates,
        &assets.tables.map.towns,
        &assets.tables.records,
        rules,
    )
    .map_err(|e| failed(&e))?;
    let drawn = (assets.templates, Some(&assets.tables.map.towns));
    let game = engine::played_drawn(loaded, art, rules, drawn).map_err(|e| failed(&e))?;
    let mut table = start.table;
    table.insert("turn".to_string(), toml::Value::Array(game.turns));
    Ok(Played {
        table,
        label,
        moves: game.moves,
        ends: game.ends,
        sent: game.sent,
        visits: game.visits,
        levels: game.levels,
        walkers: game.walkers,
        commands: game.commands,
        others: game.others,
        shown: game.shown,
        between: game.between,
        lists: game.lists,
        towns: game.towns,
        waits: game.waits,
        defended: game.defended,
        names: game.names,
        told: game.told,
        loose: game.loose,
        took: Took {
            towns: game.took,
            freed: game.freed,
            leaps: game.leaps,
            logs: game.logs,
            ..Took::default()
        },
        walker: game.walker,
        fired: game.fired,
        first_day: game.first_day,
        before: game.before,
        left: game.left,
        lost: game.lost,
        grown: game.grown,
        opening: game.opening_fired,
        gains: game.gains,
        casts: game.casts,
    })
}

/// The arrows of each of the engine's walks, from where its hero's walk before left it (its tile
/// at the record's start, `shown`, else `from`, the selected hero's tile at 0; E24 M4 T4a2:
/// `timeline::arrows`; since E24 M4 T4b1 a visit from beside leaves it where it stood, `ends`;
/// since E24 M4 T4c each hero's walks chain on their own; since E24 L1 from where Space's visit
/// put it, `sent`).
pub fn record_paths(
    assets: &Assets<'_>,
    from: Pos,
    played: &Played,
) -> Result<Vec<Vec<h3_map_view::live::Arrow>>, String> {
    let mut at: Vec<(u16, Pos)> = played.shown.clone();
    let mut paths = Vec::with_capacity(played.moves.len());
    let left = |at: &mut Vec<(u16, Pos)>, hero: u16, to: Pos| {
        at.retain(|(id, _)| *id != hero);
        at.push((hero, to));
    };
    let walks = played.moves.iter().zip(&played.ends).zip(&played.walkers);
    for (k, ((walk, end), &hero)) in walks.enumerate() {
        for &(_, sent, to) in played.sent.iter().filter(|(before, ..)| *before == k) {
            left(&mut at, sent, to);
        }
        let here = at
            .iter()
            .find(|(id, _)| *id == hero)
            .map_or(from, |&(_, p)| p);
        let mut arrows = timeline::arrows(&assets.tables.map.walk.arrows, here, &walk.tiles)
            .ok_or_else(|| format!("a record's walk from {here:?} is no path: {:?}", walk.tiles))?;
        // A last step the points left did not pay (MCL-Q189 (a)) showed red.
        if walk.halt == Some(timeline::Halt::Unpaid) {
            arrows
                .iter_mut()
                .last()
                .into_iter()
                .for_each(|a| a.arrow += timeline::GREEN);
        }
        left(&mut at, hero, end.unwrap_or(here));
        paths.push(arrows);
    }
    Ok(paths)
}

/// A recorded sequence (`<map>/sequences.toml`) set up: its situation's map built by the writer,
/// its live part at 0 (`live`, else `<map>/timelines/<id>-live.toml`); since E24 M4 T4a2 with a
/// whole game's `record` the record's facts in place of the recording's (its start and turns
/// over the kept live part, its walks' paths, points and reveals; the recorded timeline read only
/// to compare).
pub fn for_sequence<'a>(
    assets: &'a Assets<'a>,
    (map, install, packs): (&Path, &Path, &Path),
    sequence: &Sequence,
    live: Option<&Path>,
    record: Option<Record<'_>>,
) -> Result<Setup<'a>, String> {
    let walks = sequence.walks();
    let path = map
        .join("situations")
        .join(format!("{}.toml", sequence.situation));
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let situation = Situation::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let view = view_at(situation.view, &path)?;
    let recorded_path = map.join("timelines").join(format!("{}.txt", sequence.id));
    let recorded = fs::read_to_string(&recorded_path).ok();
    let bytes = situation::map_bytes(&situation, install, assets.templates)?;
    let raw = h3_map::parse(&bytes, &Limits::default()).map_err(|e| e.to_string())?;
    let live_path = live.map_or_else(
        || {
            map.join("timelines")
                .join(format!("{}-live.toml", sequence.id))
        },
        Path::to_path_buf,
    );
    let played = record
        .map(|r| {
            let map = fs::read(r.map).map_err(|e| format!("{}: {e}", r.map.display()))?;
            played(assets, &raw, &map, r)
        })
        .transpose()?;
    // A hot seat's record whose recording hands the seat over (E24 M5 T6c, design §5.34): the
    // record is one human's (its viewer's), the other humans' views and what they see of the
    // computers' turns not in it, so the start, the turns and the computers' walks are the
    // recording's (as an unscripted hot seat's), the record giving the viewer's own walks and
    // visits and the battles it defends.
    let seated = played.is_some() && sequence.hot_seat.is_some() && hands_over(&live_path)?;
    let after = played
        .as_ref()
        .filter(|_| !seated)
        .map(|p| (p.label.as_str(), &p.table));
    let mut painter = Painter::new(assets, &raw, Some(&live_path), after, view, &[])?;
    if let Some(played) = &played {
        painter.grow(&played.grown)?;
    }
    // What the recording's visits change of its player's heroes (E24 L1), or its record's.
    painter.took = Arc::new(match &played {
        Some(played) => played.took.clone(),
        None => Took {
            pickup: sequence.drew.pickup,
            ..recorded_took(&live_path, &painter.live)?
        },
    });
    painter.empty = sequence.drew.empty;
    // The town events' boxes at their owner's start (E24 M7 T6c3, design-m7 §7.47): the map's
    // towns with events as the engine's rules build them.
    if situation.towns.iter().any(|t| !t.events.is_empty()) {
        painter.town_events = Some(Box::new(TownEvents::of(&raw, packs, &painter.live)?));
    }
    // The recording's facts, or none with a record (E24 M4 T4a2): its timeline only compared.
    let facts = match played {
        Some(_) if !seated => "",
        _ => recorded.as_deref().unwrap_or_default(),
    };
    // A walk's hero is the live part's selected one, its paths the ones the recording shows (the
    // record's walks with one). The mouse-over's facts (E24 M3 T6a1) select a hero too: the
    // cursor reads it.
    // A town selected with no walk to play (E24 M5 T6c: `seat-defend-town`'s, the harness's
    // selection for its garrison's write) selects no hero.
    let town_selected = !walks && matches!(painter.live.kingdom.selected, Selected::Town(_));
    let (hero, paths) = if (walks || painter.live.hover.is_some()) && !town_selected {
        let live = &painter.live;
        let hero =
            sequence::selected_hero(live).map_err(|e| format!("{}: {e}", live_path.display()))?;
        painter.selected = sequence::selected_in(live).ok();
        let paths = match (&played, walks) {
            (Some(p), true) => record_paths(assets, hero.at, p)?,
            (None, true) => sequence.paths(facts)?,
            (_, false) => Vec::new(),
        };
        (Some(hero), paths)
    } else {
        (None, Vec::new())
    };
    // The selected hero's Diplomacy as the harness writes it (E24 M4 T2b2 part A2: a monster's
    // offer for gold), found by where its walk leaves it; its experience as the map gives it
    // (E24 M4 T2c: the levels a visit's experience reaches).
    let spec = hero.and_then(|h| {
        situation.heroes.iter().find(|spec| {
            let [x, y] = spec.walk.last().copied().unwrap_or(spec.at);
            [x, y] == [h.at.x, h.at.y]
        })
    });
    painter.diplomacy = spec.and_then(|spec| spec.diplomacy).unwrap_or(0);
    // A record's level-ups are its visits' own (E24 M4 T6, the reviewer's R2-3): no experience
    // followed through the tables' thresholds.
    let experience = match &played {
        Some(_) => None,
        None => spec.and_then(|spec| spec.experience),
    };
    let sound = painter.sound(hero.map(|h| h.at))?;
    // End Turn's question and the turns' messages (E24 M4 T1a); a computer's walks from the
    // recorded `hero` lines (E24 M4 T1b2).
    let lines = sequence.heroes(facts)?;
    let (question, turns) = painter
        .boxes(&lines, played.as_ref().filter(|_| !seated), None)
        .map_err(|e| format!("{}: {e}", live_path.display()))?;
    // A hot seat's hand-overs (E24 M5 T5, design §5.31): each human's turn covered, the game's
    // first too with `start`; the cover's sound's length for the wait in a sound run.
    let (turns, seat, humans) = match sequence.names()? {
        Some(names) => {
            let sample = if sequence.sound {
                Some(sample_length(install, &assets.tables.map.turn.cover)?)
            } else {
                None
            };
            // The situation's colours with a hero too (E24 M5 T6c): a record's start shows only
            // the heroes in the viewer's sight.
            let owners: Vec<u8> = situation.heroes.iter().map(|h| h.owner).collect();
            let (mut turns, boxes, humans) = painter
                .hot_seat((names, &owners), turns, &raw, sequence.start)
                .map_err(|e| format!("{}: {e}", live_path.display()))?;
            // The battles the record's viewer defends on the computers' turns (E24 M5 T6c).
            if let Some(p) = played.as_ref().filter(|_| seated) {
                painter
                    .defended(&mut turns, p, (names, &humans))
                    .map_err(|e| format!("{}: {e}", live_path.display()))?;
            }
            let seat = HandOver {
                boxes,
                sample,
                timed: sequence.timed(),
                framed: None,
            };
            (turns, Some(seat), humans)
        }
        None => {
            // A single human's starts' boxes before their redraw (E24 M7 T6c3b).
            let mut turns = turns;
            painter
                .single_starts(&mut turns, &raw)
                .map_err(|e| format!("{}: {e}", live_path.display()))?;
            (turns, None, Vec::new())
        }
    };
    // A timed hot seat's clock (E24 M5 T5 part five, design §5.32): its limit the duration's
    // minutes, restarted at the sequence's 0 but at a game's start (`h3map.py`'s staging), the
    // warning's sound's length in a sound run.
    let clock = match sequence.duration.filter(|_| sequence.timed()) {
        Some(duration) => {
            let minutes = crate::hot_seat::TURN_MINUTES
                .get(usize::from(duration))
                .copied()
                .unwrap_or(0);
            let sample = if sequence.sound {
                Some(sample_length(install, &assets.tables.map.clock.sound)?)
            } else {
                None
            };
            let mut clock = painter.turn_clock(u32::from(minutes) * 60_000, sample, &humans)?;
            clock.running = !sequence.start;
            clock.tick = STAGED_TICK;
            Some(clock)
        }
        None => None,
    };
    // The chat (E24 M8 T5b2c4b, design-m8 §8.30): its sounds' lengths in a sound run, the humans
    // (a hot seat's, else the viewer).
    let chat = ChatStart {
        lines: Vec::new(),
        heard: Vec::new(),
        left: Vec::new(),
        samples: if sequence.sound {
            let clock = &assets.tables.map.clock;
            [
                Some(sample_length(install, &clock.chat)?),
                Some(sample_length(install, &clock.system)?),
                Some(sample_length(install, &clock.exit)?),
            ]
        } else {
            [None; 3]
        },
        humans: if humans.is_empty() {
            Vec::from([painter.live.viewer])
        } else {
            humans.clone()
        },
    };
    // The finds a walk tells and the turn without a town's boxes (E24 M4 T2a2); a record's from
    // its visits (E24 M4 T4b1).
    let hover = painter.hover()?;
    let finds = match &played {
        Some(p) => {
            let mut finds = painter.record_finds(
                Some(&raw),
                (&p.visits, &p.levels, &p.moves),
                hover.as_deref(),
                None,
            )?;
            painter.record_gains(&mut finds, p)?;
            finds
        }
        None => painter.finds(&raw, hover.as_deref())?,
    };
    let town = painter.town()?;
    // The level-ups' dialogs (E24 M4 T2c): the recording's facts; a record's (E24 M4 T4b1) on
    // their visits' finds since E24 M4 T6 (R2-3), with the offer each answer took.
    let level_ups = match &played {
        Some(_) => Vec::new(),
        None => painter.level_ups(hover.as_deref())?,
    };
    let mut start = Start {
        view,
        size: i32::from(situation.size),
        scroll_speed: sequence.scroll_speed()?,
        hero_speed: sequence.hero_speed()?,
        pointer: PARK,
        hero,
        paths,
        // The path shown at 0 (E24 M3 T6b1: the staging's selection's, a sequence of choices').
        path: painter.live.path.clone(),
        live: false,
        sound,
        kingdom: painter.live.kingdom.clone(),
        // The selected hero's points memory held (E24 M3 T4b): the recording's (a record's
        // walks give theirs).
        points: sequence.points(facts)?,
        // The cursor over the view after a walk (E24 M4 T2b2 part B): the recording's (a
        // record's: none, MCL-Q37).
        reached: sequence.reached(facts)?,
        buttons: painter.live.buttons,
        // The status window's kind the recording asked at 0 (E24 M3 T5b2).
        asked: sequence.asked()?,
        hover,
        levels: painter.art.levels,
        heroes: heroes(&painter.live),
        index: painter.selected,
        chosen: painter.live.chosen.clone(),
        player: painter.live.viewer,
        move_reminder: sequence.move_reminder()?,
        question: Some(question),
        turns,
        computer: Computer {
            speed: sequence.computer_speed()?,
            blackout: sequence.blackout()?,
        },
        finds,
        town: Some(town),
        experience,
        level_ups,
        // The spells cast on the map (E24 M4 T2d3): the recording's; since E24 M6 T5d1 their
        // boxes.
        casts: if sequence.sound {
            // A sound run's casts wait for their spells' sounds (E24 M6 T9, design-m6 §6.58).
            let art = &assets.tables.map.cast;
            let mut casts = painter.live.casts.clone();
            for cast in &mut casts {
                if let Some(name) = h3_map_view::casts::sound(art, cast.spell) {
                    cast.sample = Some(sample_length(install, name)?);
                }
            }
            casts
        } else {
            painter.live.casts.clone()
        },
        cast_boxes: painter.cast_boxes()?,
        popups: Vec::new(),
        cast_gates: painter.cast_gates()?,
        opening: Vec::new(),
        // The boats and the water (E24 M4 T2d2): the live part's, the map's.
        boats: Boats::of(&painter.live),
        water: water(&painter.art),
        took: Arc::clone(&painter.took),
        // The engine's walks (E24 M4 T4a2): a record's.
        moves: played.map(|p| p.moves),
        host: None,
        seat,
        clock,
        chat,
    };
    // A record's hidden battles' boxes (E24 L4: `after-hidden`), as [`for_played`]'s.
    if let Some(record) = record {
        crate::hidden::record(&mut painter, &mut start, record)?;
    }
    let start = Start {
        popups: painter.popups(&start)?,
        ..start
    };
    Ok(Setup {
        painter,
        start,
        actions: sequence.actions()?,
        recorded,
        battles: Vec::new(),
    })
}

/// `resources` less what each of `events`' boxes adds as it opens (E24 M7 T6c4, T8b: a record's
/// treasury is the one after them).
fn less_added(resources: &mut [i32; 7], events: &Events) {
    for (_, added) in events {
        for (have, add) in resources.iter_mut().zip(added) {
            *have = have.saturating_sub(*add);
        }
    }
}

/// A computer's `walk` judged by another human's `explored` tiles (E24 M5 T6c, design §5.34: a hot
/// seat's computer's turn in the view of the human shown, `tile_or_neighbour_seen` 0x41A750): its
/// hero's tile at its choice (`map`'s, where its turn starts), each step by its start or its end.
fn seen_by(walk: &mut Steps, map: &[LiveHero], explored: &Explored) {
    let sees = |at: Pos| {
        let [x, y] = [i32::from(at.x), i32::from(at.y)];
        (-1..=1).any(|dy| (-1..=1).any(|dx| explored.explored(x + dx, y + dy, at.z)))
    };
    let mut from = map.get(walk.hero).map(|h| h.at);
    walk.seen = Some(from.is_some_and(sees));
    walk.unseen.clear();
    for (i, step) in walk.steps.iter().enumerate() {
        if !(from.is_some_and(sees) || sees(step.at)) {
            walk.unseen.push(i);
        }
        from = Some(step.at);
    }
}

/// Whether the kept live part at `path` shows a hot seat's hand-over (E24 M5 T6c: a `[[seat]]`
/// table, the view shown to another human); none kept: no.
///
/// # Errors
/// The live part does not parse.
fn hands_over(path: &Path) -> Result<bool, String> {
    let Ok(text) = fs::read_to_string(path) else {
        return Ok(false);
    };
    let table: toml::Table = text
        .parse()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(table.contains_key("seat"))
}

/// What the visits of the recording at `path` changed of its player's heroes (`Took::read`), over
/// its `live` part at 0; nothing without the file.
fn recorded_took(path: &Path, live: &Live) -> Result<Took, String> {
    let Ok(text) = fs::read_to_string(path) else {
        return Ok(Took::default());
    };
    let table = text
        .parse()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Took::read(&table, live)
        .ok_or_else(|| format!("{}: `[[freed]]` or `[[leap]]` is none", path.display()))
}

/// A whole game's record set up to play without a recording (E24 M4 T4c, design §5.17): the map
/// file it names, its start as the live part at 0 (the view on the selected hero, centred, never
/// clamped), the original's default speeds and options, its turns, walks and visits as
/// [`for_sequence`] takes them from a record, and the viewer's commands as the map's input
/// (`h3_map_view::director`) up to `limit` ms. Its other players' turns in sight played as a
/// computer's.
pub fn for_record<'a>(
    assets: &'a Assets<'a>,
    record: Record<'_>,
    limit: u32,
) -> Result<(Setup<'a>, u32), String> {
    let (bytes, raw) = read_map(record.map)?;
    let played = played(assets, &raw, &bytes, record)?;
    for_played(assets, &raw, &played, (limit, record))
}

/// A live start (E24 M5 T3b, the hot seat's view of a human: `engine::live`; T2b's start a record
/// kept in memory) set up to play as [`for_record`] sets up a record's file: the record since the
/// view was last left (`record`, its first message a snapshot of the view then), its rules and the
/// facts its host saw (`live`); since E24 M8 T2b3b2 drawn from its frames alone (no map file: the
/// art its snapshot and reveals told, [`ToldArt`]), since E24 M8 T3b the map's own texts its finds
/// show too (the decisions' as the session told them, `MCL-STUB-28` lifted); with the map's hero
/// each of the start's heroes is (by id:
/// `turn::record_heroes`, what the host keeps of the facings as it leaves the view), named `label`
/// in messages. Its input is the player's alone (E24 M5 T8, design §5.40): no record player
/// directs it (since F4, R4-6, `h3_map_view::director` is not run: its answers to the boxes the
/// start opens, a new week's message at 402 ms, were thrown away), a hot seat's cover's box
/// opening first; no record's battles.
///
/// # Errors
/// The record is not of `rules` (`engine::live`); its pictures do not read; its start or its walks
/// do not set up (`engine::start`, `engine::played`).
pub fn for_live<'a>(
    assets: &'a Assets<'a>,
    (record, rules, live): (engine::GameRecord, &GameRuleset, engine::Live),
    label: String,
) -> Result<(Setup<'a>, Vec<(u16, usize)>), String> {
    let (loaded, told) = told_record(assets, (record, rules, live), &label)?;
    let played = played_of(assets, engine::Art::Told(&told), &loaded, rules, label)?;
    let drawing = Drawing::Told {
        start: &told,
        end: played.told.as_ref().unwrap_or(&told),
    };
    let types = played.told.as_ref().unwrap_or(&told).types.clone();
    let (mut painter, mut start) = played_start(assets, drawing, &played)?;
    painter.types = types;
    // Its turns' starts' boxes (E24 M7 T6c4, design-m7 §7.49), and the game's first day's (T8b).
    painter.first_day = played.first_day;
    (painter.played_starts(&mut start.turns, &played.fired, &played.before))
        .map_err(|e| format!("{}: {e}", played.label))?;
    // The days left to take a town at each (E24 M8 T8b).
    (painter.played_days(&mut start.turns, &played.left))
        .map_err(|e| format!("{}: {e}", played.label))?;
    (painter.opening_starts(&mut start, &played.opening))
        .map_err(|e| format!("{}: {e}", played.label))?;
    let heroes = turn::record_heroes(&played.shown, &painter.live.heroes);
    let setup = Setup {
        painter,
        start,
        actions: BTreeMap::new(),
        recorded: None,
        battles: Vec::new(),
    };
    Ok((setup, heroes))
}

/// Play's record `record` under `rules` with its host's facts `live` (`engine::live`: no map
/// file), and the art its first snapshot told (E24 M8 T2b3b2): every live call reads the record
/// from that snapshot on, so each told object takes the same index in each.
fn told_record(
    assets: &Assets<'_>,
    (record, rules, live): (engine::GameRecord, &GameRuleset, engine::Live),
    label: &str,
) -> Result<(engine::Loaded, ToldArt), String> {
    let failed = |why: &dyn std::fmt::Display| format!("{label}: {why}");
    let loaded = engine::live(record, rules, live).map_err(|e| failed(&e))?;
    let first = loaded.first().map_err(|e| failed(&e))?;
    let numbered = (rules, &loaded.creatures, assets.templates);
    let told = engine::told(first, numbered).map_err(|e| failed(&e))?;
    Ok((loaded, told))
}

/// The turns' starts of a live start's record grown since (E24 M5 T3b: the same human's view
/// kept through its End Turn, the day's change in place): `record` read as [`for_live`] reads it,
/// each turn's start laid out by `painter` (the view's: its live part's turns set to the record's)
/// as a record's are, the record's heroes the view's start's map heroes `heroes` (by id; since
/// E24 M5 T4a the live part's are where the view's walks left them). Since E24 M8 T2b3b2 the
/// objects its frames told since are the painter's from here on ([`Painter::tell`]). Since E24 M8
/// T6b1 (design-m8 §8.36) a server's view (`online`) has the battles it defends laid on their
/// attackers' walks, each without its box and its end the host's ([`Painter::live_defends`]).
///
/// # Errors
/// As [`for_live`]'s; a turn's table that does not read; a battle the viewer defends that no walk
/// of its attacker's ends.
pub fn live_turns(
    painter: &mut Painter<'_>,
    (record, rules, live): (engine::GameRecord, &GameRuleset, engine::Live),
    (heroes, online): (&[(u16, usize)], bool),
    label: String,
) -> Result<Vec<NextTurn>, String> {
    let assets = painter.assets;
    let (loaded, told) = told_record(assets, (record, rules, live), &label)?;
    let played = played_of(
        assets,
        engine::Art::Told(&told),
        &loaded,
        rules,
        label.clone(),
    )?;
    // What its frames told since (E24 M8 T2b3b2), drawn from here on.
    painter.tell(played.told.as_ref())?;
    painter.loose.clone_from(&played.loose);
    // The names of the heroes sighted since too (E24 M6 T3a, MCL-Q61).
    painter.art.hero_names.clone_from(&played.names);
    let turns: Option<Vec<Turn>> = played
        .table
        .get("turn")
        .and_then(toml::Value::as_array)
        .and_then(|a| a.iter().map(Turn::read).collect());
    painter.live.turns = turns.ok_or_else(|| format!("{label}: a turn's table does not read"))?;
    let (_, mut turns) = painter.boxes(&[], Some(&played), Some(heroes))?;
    // Its turns' starts' boxes (E24 M7 T6c4, design-m7 §7.49).
    painter.first_day = played.first_day;
    painter.played_starts(&mut turns, &played.fired, &played.before)?;
    painter.played_days(&mut turns, &played.left)?;
    if online {
        Painter::live_defends(&mut turns, &played)?;
    }
    Ok(turns)
}

/// The end of the battle `battle` the viewer defended as its record `record` tells it once the
/// session hosted it (E24 M8 T6b1, design-m8 §8.36, *provisional*; read as [`live_turns`] reads
/// it): the timeline's [`Defend`] without its box, its winner, the heroes it took off the map
/// by their tiles, the objects it flagged by their indexes and the viewer's level-ups after it
/// (the engine's open one the host's to answer, `painter`'s level boxes in the viewer's colours);
/// none where the record tells no such battle or does not end it.
///
/// # Errors
/// As [`live_turns`]'s; a level-up that does not lay out.
pub fn live_defended(
    painter: &mut Painter<'_>,
    (record, rules, live): (engine::GameRecord, &GameRuleset, engine::Live),
    battle: u32,
    label: String,
) -> Result<Option<Defend>, String> {
    let assets = painter.assets;
    let (loaded, told) = told_record(assets, (record, rules, live), &label)?;
    let played = played_of(assets, engine::Art::Told(&told), &loaded, rules, label)?;
    // What its frames told since (E24 M8 T2b3b2), drawn from here on.
    painter.tell(played.told.as_ref())?;
    painter.loose.clone_from(&played.loose);
    painter.art.hero_names.clone_from(&played.names);
    let Some(defended) = played.defended.iter().find(|d| d.started == battle) else {
        return Ok(None);
    };
    let Some(winner) = defended.winner else {
        return Ok(None);
    };
    let hover = painter.hover()?;
    let base = |p: Pos| {
        let tile = [i32::from(p.x), i32::from(p.y), i32::from(p.z)];
        hover.as_ref().and_then(|h| h.laid(tile))
    };
    let flags = defended
        .flagged
        .iter()
        .filter_map(|&(anchor, colour)| base(anchor)?.object.map(|o| (o, colour)))
        .collect();
    let levels = defended
        .levels
        .iter()
        .filter_map(|&l| played.levels.get(l))
        .map(|l| painter.record_level(l, true))
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Some(Defend {
        battle,
        winner,
        told: None,
        levels,
        lost: defended.lost.clone(),
        flags,
        moves: Some(defended.moves),
        // A hidden one's result window the host's (E24 M8 T6c, `crate::hidden`).
        hidden: defended.hidden.then(Hidden::default),
        at: None,
    }))
}

/// The engine's walks of a live start's record grown since and the finds their ends tell (E24 M5
/// T4a: the hot seat's host played a walk the view asked): `record` read as [`for_live`] reads it,
/// its walks as a record's (`engine::played`), each visit's find laid out by `painter` over the
/// view's mouse-over `hover` as [`for_record`] lays a record's out; every one of them, the caller
/// takes those after the ones it knows. Since E24 M5 T4b (design §5.27) a visit whose walk `open`
/// names with the engine's decision the host holds open there asks its question with every
/// answer the host's, and its level-ups the engine holds open are the host's to answer. Since E24
/// M5 T8 (R2-10) each walk's reveal carries what it shows of the map's objects
/// (`timeline::Sighted`: the gone ones, the owners), which the view lays over the map's; since
/// E24 M8 T2b3b2 the objects its frames told since the painter's from here on
/// ([`Painter::tell`]); since E24 M8 T3b the map's own texts its questions show the decisions' as
/// the session told them (`MCL-STUB-28` lifted).
///
/// # Errors
/// As [`for_live`]'s; a find that does not lay out.
pub fn live_walks(
    painter: &mut Painter<'_>,
    (record, rules, live): (engine::GameRecord, &GameRuleset, engine::Live),
    (hover, open): (Option<&Hover>, &[(usize, Decision)]),
    label: String,
) -> Result<(Vec<Move>, Vec<Found>), String> {
    let assets = painter.assets;
    let (loaded, told) = told_record(assets, (record, rules, live), &label)?;
    let played = played_of(assets, engine::Art::Told(&told), &loaded, rules, label)?;
    // What its frames told since (E24 M8 T2b3b2), drawn from here on.
    painter.tell(played.told.as_ref())?;
    painter.last_visit = played.visits.last().map(|v| v.walk);
    painter.loose.clone_from(&played.loose);
    painter.take_in(&played.took);
    // Its walk in progress is read on from here (L7).
    painter.walker = (played.walker.clone()).map(|walker| (walker, loaded.creatures.clone()));
    // The names of the heroes sighted since too (E24 M6 T3a, MCL-Q61).
    painter.art.hero_names.clone_from(&played.names);
    // The decisions' creatures by the original's numbers (E24 M5 T6e1: a dwelling's guards').
    // One that came after a battle its walk began is the battle's return's (E24 L4: a hidden one is
    // over as the walk's reply comes; `crate::window`'s next question).
    let fought = |walk: usize| {
        let mut visits = played.visits.iter().filter(|v| v.walk == walk);
        visits.any(engine::visits::fought_at_once)
    };
    let open: Vec<(usize, Decision)> = open
        .iter()
        .filter(|(walk, _)| !fought(*walk))
        .map(|(walk, decision)| (*walk, loaded.creatures.decision(decision)))
        .collect();
    let finds = painter.record_finds(
        None,
        (&played.visits, &played.levels, &played.moves),
        hover,
        Some(&open),
    )?;
    Ok((played.moves, finds))
}

/// The object the mouse-over `hover` records on the tile `at`, if any.
fn object_on(hover: Option<&Hover>, at: Pos) -> Option<usize> {
    let tile = [i32::from(at.x), i32::from(at.y), i32::from(at.z)];
    hover?.laid(tile)?.object
}

/// Another player's turn's `walks` taken for the turns after it (E24 M8 T9, R4-1): the objects
/// their moves' ends take, remove or tell gone off `hover`, each walked hero of the map's among `heroes`
/// facing as its last step left it (its next walk into sight begins so, `turn::record_walks`).
fn walked_off(walks: &[Steps], hover: Option<&mut Arc<Hover>>, heroes: &mut [LiveHero]) {
    let ends = walks.iter().flat_map(|w| &w.ends);
    let taken: Vec<usize> = ends
        .flat_map(|e| {
            let off = e.taken.iter().map(|&(_, o, _)| o).chain(e.removed.clone());
            off.chain(e.told.gone.clone())
        })
        .collect();
    if let Some(hover) = hover {
        Arc::make_mut(hover).take(&taken);
    }
    for walk in walks {
        let facing = (walk.steps.last())
            .and_then(|h| u8::try_from(h.facing.number()).ok())
            .and_then(Facing::from_number);
        if let (Some(hero), Some(facing)) = (heroes.get_mut(walk.hero), facing) {
            hero.facing = facing;
        }
    }
}

/// What the session's `record` told since (E24 M6 T5f1, design-m6 §6.29: Town Portal's landing's
/// reveal) drawn by `painter` from here on, as [`live_walks`] grows it, its walks and finds not
/// laid out (a cast is no walk). Since E24 M6 T8 (R4-3, design-m6 §6.51) what the last cast's
/// reveal told beside its tiles, the boats and the objects, which the caller gives with the cast
/// (`Cast::seen`).
///
/// # Errors
/// The record does not read.
pub fn live_told(
    painter: &mut Painter<'_>,
    (record, rules, live): (engine::GameRecord, &GameRuleset, engine::Live),
    label: String,
) -> Result<CastSeen, String> {
    let assets = painter.assets;
    let (loaded, told) = told_record(assets, (record, rules, live), &label)?;
    let mut played = played_of(assets, engine::Art::Told(&told), &loaded, rules, label)?;
    painter.tell(played.told.as_ref())?;
    painter.loose.clone_from(&played.loose);
    painter.art.hero_names.clone_from(&played.names);
    Ok(played.casts.pop().unwrap_or_default())
}

/// A live visit's next question (E24 M5 T4b, design §5.27: the engine held another decision open
/// after an answer, a monster's flight after its offer declined): `decision`'s question about the
/// object visited from the tile `at` (the view's mouse-over `hover`), laid out by `painter` with
/// every answer the host's, the visit's `nth`; none where the decision asks no question there.
/// Since E24 M5 T4c (design §5.28) a decision the view does not ask its notice, on no object. Its
/// creatures are numbered here (`creatures`), a quest's completion worded by the seat's `view`
/// ([`engine::errands::worded`]; E24 L9b, R-l9b-1): none where the view cannot word it.
///
/// # Errors
/// Its box does not lay out.
pub fn live_question(
    painter: &mut Painter<'_>,
    (decision, view, creatures): (&Decision, &GameObservation, &engine::Creatures),
    (hover, at): (&Hover, Pos),
    nth: u8,
) -> Result<Option<Question>, String> {
    let decision = creatures.decision(decision);
    let Some((o, ask)) = asked_at(&decision, (hover, at)) else {
        return Ok(None);
    };
    let texts = &painter.assets.tables.texts;
    let Some(ask) = engine::errands::worded(ask, (&decision, view, creatures), texts) else {
        return Ok(None);
    };
    let mut question = painter.question(&ask, o)?;
    (question.yes, question.second, question.no) = (None, None, None);
    question.hosted = Some(nth);
    Ok(Some(question))
}

/// The object `decision` asks about from the tile `at` on the mouse-over `hover` and the question
/// the view asks there (E24 M5 T4b, design §5.27: [`live_question`]'s; since E24 M5 T8, F3, R3-1,
/// also whether the window answers it as a notice): [`asked_on`] over the mouse-over's tiles and
/// objects' owners.
pub(crate) fn asked_at(decision: &Decision, (hover, at): (&Hover, Pos)) -> Option<(usize, Ask)> {
    asked_on(decision, at, &tile_on(hover), &|o| hover.owner(o))
}

/// The mouse-over `hover`'s tile at a position, with no hero or boat on it (`Hover::base`).
fn tile_on(hover: &Hover) -> impl Fn(Pos) -> Option<Tile> + '_ {
    |p: Pos| hover.laid([i32::from(p.x), i32::from(p.y), i32::from(p.z)])
}

/// The object `decision` asks about from the tile `at` and the question the view asks there,
/// `tile_of` the tiles and `owner_of` the objects' owners' colours (E24 M5 T4b, design §5.27;
/// [`asked_at`]): the object of the tile's entrance; since E24 M5 T4c else the decision's (by
/// its anchor: a monster's zone entered), else none (a window's notice, on no object); since E24
/// M5 T8 (F3, R3-1) a monster's offer on its own tile first (its anchor's: a walk onto an
/// entrance in its zone meets the monster, not the entrance's object). Its question
/// `engine::visits::opened`'s, another player's mine's guards by the object's owner (E24 M5
/// T6e2; since E24 M5 T8, F3, R3-3, the object's, not the tile's: the cursor reads none for a
/// mine). None where the view asks nothing there.
fn asked_on(
    decision: &Decision,
    at: Pos,
    tile_of: &dyn Fn(Pos) -> Option<Tile>,
    owner_of: &dyn Fn(usize) -> Option<u8>,
) -> Option<(usize, Ask)> {
    let on_anchor = || {
        let tile = tile_of(anchor_of(decision)?)?;
        Some((tile.object?, tile))
    };
    let entrance = || tile_of(at).and_then(|t| Some((t.object.filter(|_| t.entrance)?, t)));
    let placed = if monster_offer(decision) {
        on_anchor().or_else(entrance)
    } else {
        entrance().or_else(on_anchor)
    };
    let (o, class, word) = placed.map_or((engine::visits::NO_OBJECT, [0, 0], None), |(o, t)| {
        (o, [t.class, t.subclass], t.word)
    });
    let ask = engine::visits::opened(decision, class, word, "")?;
    let ask = engine::visits::owned(ask, owner_of(o));
    let nowhere = matches!(ask, Ask::Notice(_) | Ask::Chest { .. });
    (o != engine::visits::NO_OBJECT || nowhere).then_some((o, ask))
}

/// Where the monster of the map's identifier `id` stands in the map `raw` (column, row, level), which a
/// quest to defeat it names (E24 L9b).
fn quest_monster(raw: &RawMap, id: u32) -> Option<[u16; 3]> {
    let named = |body: &Body| matches!(body, Body::Monster(m) if m.identifier == Some(id));
    let monster = raw.objects.iter().find(|object| named(&object.body))?;
    let at = monster.pos;
    Some([at.x, at.y, at.z].map(u16::from))
}

/// Whether play hosts `ask`'s window in place of its notice (`Question::window`; `MCL-STUB-7`
/// narrowed): the army dialog (E24 M6 T1c2, `crate::army_play`), since E24 M6 T2b the recruit
/// dialog (`crate::recruit_play`), since E24 M6 T4a a garrison's exchange (the army dialog's),
/// since E24 M6 T4b4 the meeting (`crate::meeting_play`), since E24 M6 T6b a University's dialog
/// (`crate::university_play`), since E24 M6 T6c2a a map Tavern's (`crate::tavern_play`), since E24
/// M6 T6d1 a Trading Post's market window (`crate::market_play`, [`Notice::Trade`]; since T6d2 a
/// Freelancer's Guild's, since T6d3a a Black Market's), since E24 M6 T6e a Hill Fort's
/// (`crate::hill_fort_play`), since E24 M6 T6f the Altar of Sacrifice's (`crate::altar_play`).
const fn hosts_window(ask: &Ask) -> bool {
    matches!(
        ask,
        Ask::Notice(
            Notice::Army
                | Notice::Garrison
                | Notice::Recruit
                | Notice::Meeting
                | Notice::University
                | Notice::Tavern
                | Notice::Trade
                | Notice::HillFort
                | Notice::Altar
        )
    )
}

/// `shown`, `ask`'s box, at its own place where it has one (E24 M6 T6a: a Shipyard's boat tile
/// taken, GENRLTXT 52 at (208, 40), `h3_map_view::shipyard::placed`), else as laid out (centred).
fn box_placed(ask: &Ask, shown: Arc<MessageBox>) -> Arc<MessageBox> {
    let Ask::Shipyard { visit, .. } = ask else {
        return shown;
    };
    let Some(at) = shipyard::placed(*visit) else {
        return shown;
    };
    let mut moved = (*shown).clone();
    moved.dialog.place = at;
    Arc::new(moved)
}

/// Whether `decision` is a wandering monster's offer (to join, for gold or free, or to flee),
/// which names its monster by its anchor (E24 M5 T8, F3, R3-1).
fn monster_offer(decision: &Decision) -> bool {
    matches!(
        decision,
        Decision::Offer { offer } if matches!(
            offer.kind,
            OfferKind::Join {} | OfferKind::JoinForGold { .. } | OfferKind::Pursue {}
        )
    )
}

/// What a live visit's answer `nth` shows (E24 M5 T4b: a next question's, which the client lays
/// out from the record alone): `record` read as [`for_live`] reads it, the visit at the end of
/// walk `walk`, what its answer gives the panels and, where it takes its object off the map, that
/// object (its index among the view's objects, from its tile `at` on the mouse-over `hover`; since
/// E24 M5 T4c the record's removed object's anchor's, also an earlier answer's) with a monster's
/// sound (`killfade.82M`) or a find's; none past its answers.
///
/// # Errors
/// As [`for_live`]'s.
pub fn live_reply(
    painter: &mut Painter<'_>,
    (record, rules, live): (engine::GameRecord, &GameRuleset, engine::Live),
    (hover, walk, nth): (&Hover, usize, usize),
    label: String,
) -> Result<Option<Answer>, String> {
    let (loaded, told) = told_record(painter.assets, (record, rules, live), &label)?;
    let played = played_of(
        painter.assets,
        engine::Art::Told(&told),
        &loaded,
        rules,
        label,
    )?;
    let Some(visit) = played.visits.iter().find(|v| v.walk == walk) else {
        return Ok(None);
    };
    let Some((_, events)) = visit.answers.get(nth) else {
        return Ok(None);
    };
    // The object taken by this answer, or by an earlier one whose next question showed first (E24
    // M5 T4c: a monster's join with no room, taken at its army dialog's close), by the record's
    // `ObjectRemoved` (its anchor: a monster's zone entered visits it from another tile).
    let taken = taken_by(
        &tile_on(hover),
        visit
            .answers
            .iter()
            .take(nth + 1)
            .map(|(_, e)| e.as_slice()),
    );
    // The battle it began (E24 M5 T6a, design §5.33), on the visit's object.
    let object = placed(&tile_on(hover), visit, &played.moves, Some(&[]))
        .map(|p| (p.object, [p.class[0], p.class[1]]));
    let mut reply = Answer {
        gain: engine::visits::gain(events),
        taken,
        fight: object.and_then(|(o, [class, _])| answer_fight(visit, nth, (o, class))),
        ..Answer::default()
    };
    if let Some((o, class)) = object {
        // A monster's that joined at its army dialog's close (E24 L4).
        painter.treasured(&mut reply, visit, (class[0], nth), (true, true))?;
        // A battle this answer began (a monster pursued after its offer to join was declined): what it
        // leaves, as the first question's.
        if let Some(fight) = &mut reply.fight {
            fight.wake = painter.wake(Some(visit), false, (class[0], hover.owner(o)))?;
            if let Some(spoils) = engine::visits::spoils(visit, class) {
                painter.spoiled(&mut reply, &spoils, (o, visit), true)?;
                reply.levels = painter.later_levels(visit, &played.levels, true)?;
            }
        }
    }
    Ok(Some(reply))
}

/// Live, the fight of the battle `visit`'s answer `nth` began on its object `object` of class
/// `class` (E24 M5 T6a, design §5.33, *provisional*: `engine::visits::answer_fight`): the battle's
/// switch at the answer's box's close (no attack drawn: the question's own picture stands), then
/// a monster's taken off the map after a win where the battle's end takes it, the hero gone after
/// a loss; its result the host's until it hosted the battle. Since E24 M5 T6e2 (design §5.37;
/// `MCL-STUB-10` lifted) an object's guards' as a mine's (`AfterBattle::of_guards`): won, the
/// answer's rest after the winner's level-ups ([`Painter::spoiled`]: its boxes, its flag, its
/// object taken), else the hero gone or nothing. None where the answer began none.
pub(crate) fn answer_fight(
    visit: &engine::Visit,
    nth: usize,
    (object, class): (usize, u32),
) -> Option<Fight> {
    let Some(engine::visits::Told::Fight {
        battle,
        winner,
        taken,
        lost,
        experience,
        army,
        hidden,
        ..
    }) = engine::visits::answer_fight(visit, nth)
    else {
        return None;
    };
    let after = if class == MONSTER_CLASS {
        AfterBattle::of_fight(taken, lost)
    } else {
        AfterBattle::of_guards(winner, lost)
    };
    Some(Fight {
        attacker: None,
        battle,
        winner,
        after,
        experience,
        object: (object != engine::visits::NO_OBJECT).then_some(object),
        // The hero's army after it as its frames told it (E24 M8 T3d, `GameArmies`).
        army,
        mana: None,
        defender: None,
        defender_levels: Vec::new(),
        defender_wait: None,
        // Its boxes over the map, the host's live (E24 M8 T6c, design-m8 §8.39).
        hidden: hidden.then(Hidden::default),
        wake: Wake::default(),
    })
}

/// What the hero's skills gain by the `artifact` a battle gave it, by the tables (play shows the engine's
/// facts over it, [`shown_late`]; a level-up's status before it lacks it,
/// `crate::window`'s `after::before_prize`); nothing without one.
fn worn(art: &FindArt, artifact: Option<u16>) -> Gain {
    Gain {
        skills: artifact.map_or([0; 4], |artifact| art.skills_of(artifact)),
        ..Gain::default()
    }
}

/// The visitor's status `shown` after `answer` in play: with its gain (a joined monster's too, recorded:
/// `after-join` at 1860), or where it takes an object off the map after a battle (E24 L4, recorded:
/// `after-order` at 3880), once that is gone.
pub(crate) fn shown_late(
    answer: &mut Answer,
    shown: Option<HeroShown>,
    fought: Option<AfterBattle>,
) {
    let boxed = !answer.boxes.is_empty();
    let late = match (fought, answer.taken) {
        (Some(AfterBattle::Taken), _) => boxed,
        (Some(_), taken) => taken.is_some(),
        (None, _) => false,
    };
    if late {
        answer.after.shown = shown;
    } else {
        answer.gain.shown = shown;
    }
}

/// A wandering monster's class.
const MONSTER_CLASS: u32 = 54;
/// The teleporters' classes a hero's visit puts elsewhere (E24 L1): a one-way monolith's entrance, a
/// two-way monolith, a Subterranean Gate, a Whirlpool.
const TELEPORTERS: [u32; 4] = [43, 45, plain::GATE, plain::WHIRLPOOL];
/// An event's (E24 M5 T6e2: its guards' battle told as a find).
const EVENT_CLASS: u32 = 26;
/// Pandora's Box's (E24 M6 T6h: its rewards' artifact given before its box).
const PANDORA_CLASS: u32 = 6;

/// The object the first of `answers` that takes one off the map takes, by the record's
/// `ObjectRemoved` (`engine::visits::removed`: its anchor's object on the mouse-over's tiles
/// `tile_of`), with a monster's sound (`killfade.82M`) or a pickup's (E24 M5 T4c, design §5.29:
/// every live answer's object taken the record's); none.
fn taken_by<'e>(
    tile_of: &dyn Fn(Pos) -> Option<Tile>,
    mut answers: impl Iterator<Item = &'e [GameEvent]>,
) -> Option<(usize, Fade)> {
    let at = answers.find_map(engine::visits::removed)?;
    let tile = tile_of(at)?;
    let fade = if tile.class == MONSTER_CLASS {
        Fade::Killfade
    } else {
        Fade::Pickup
    };
    Some((tile.object?, fade))
}

/// A live visit's first answer `answer` (its boxes and pictures the client's) with the record's
/// facts (E24 M5 T4c, design §5.29, the facts audit): the hero's army's slots as the record's
/// `StackChanged` tell them, the object taken only where the record's `ObjectRemoved` says
/// ([`taken_by`]), on the mouse-over's tiles `tile_of`, `events` the answer's and `walked` the
/// visit's own (E24 M5 T7b: the engine takes a treasure chest off the map at the walk's end,
/// before its choice opens, so the choice's answer tells no removal of its own).
fn as_recorded(
    answer: &mut Answer,
    (events, walked): (&[GameEvent], &[GameEvent]),
    tile_of: &dyn Fn(Pos) -> Option<Tile>,
) {
    let told = engine::visits::gain(events);
    if told.slotted {
        answer.gain.army = told.army;
        answer.gain.slotted = true;
    }
    answer.taken = taken_by(tile_of, [events, walked].into_iter());
}

/// Where a record's `visit` is told and on what object (`engine::visits::lay`'s `object_at`; E24
/// M5 T4c, *provisional*), by the mouse-over's tiles `tile_of` and the record's walks `moves`: on
/// the object whose entrance is its walk's last tile, from beside where the engine's walk stops
/// one short of it; live (`open` given), a decision the engine opened on the way (a monster's
/// zone entered: its offer, the walk stopped there) where the engine's walk ended, on the
/// decision's object (by its anchor, [`anchor_of`]; since E24 M5 T8, F3, R3-1, a monster's offer
/// so before the walk's last tile's entrance, [`asked_on`]'s way); since E24 M5 T6a (design
/// §5.33, *provisional*) a battle the walk began on the way the same, on the object of the
/// battle's tile (the defender's: a savage monster whose zone the walk entered), and since E24 M5
/// T6e3 (design §5.37) a record's too. Since E24 M5 T8 (F5, R5-1) a battle against another
/// player's hero on the walk's last tile on no object ([`engine::visits::NO_OBJECT`], a hero's
/// class) by the battle's defender, whatever object the hero stands on, but in a town's gate.
fn placed(
    tile_of: &dyn Fn(Pos) -> Option<Tile>,
    visit: &engine::Visit,
    moves: &[Move],
    open: Option<&[(usize, Decision)]>,
) -> Option<engine::visits::Placed> {
    // An event fired (E24 M8 T9; its guards' battle too since E24 L4): on its tile, no object of the
    // view's (a viewer is told of none).
    let fired = engine::visits::fired(&visit.events);
    if let Some((at, _)) = fired {
        return Some(engine::visits::Placed {
            at,
            object: engine::visits::NO_OBJECT,
            class: [EVENT_CLASS, 0],
            word: None,
            beside: false,
        });
    }
    // A decision open as the view opened (E24 M8 T10, `crate::window::opened`): on its hero's tile,
    // its object the decision's; a level-up's on none.
    let came_back = visit.walk == engine::OPENED;
    let asked = open.and_then(|open| open.iter().find(|(w, _)| *w == visit.walk));
    let nowhere = engine::visits::Placed {
        at: visit.at,
        object: engine::visits::NO_OBJECT,
        class: [0, 0],
        word: None,
        beside: false,
    };
    if came_back && asked.is_none_or(|(_, d)| matches!(d, Decision::LevelUp { .. })) {
        return Some(nowhere);
    }
    let walk = moves.get(visit.walk);
    // A last step the points left did not pay (MCL-Q189 (a)) visits nothing.
    if walk.is_some_and(|m| m.halt == Some(timeline::Halt::Unpaid)) {
        return None;
    }
    let beside = walk.is_some_and(Move::beside);
    let on = |at: Pos, o: usize, tile: Tile, beside: bool| engine::visits::Placed {
        at,
        object: o,
        class: [tile.class, tile.subclass],
        word: tile.word,
        beside,
    };
    // The engine's walk's end (never its path's last tile: TRAPS): before its first step not
    // taken.
    let end = || {
        let walked = walk.and_then(|m| match m.stops {
            Some(n) => n.checked_sub(1).and_then(|k| m.tiles.get(k)),
            None => m.tiles.last(),
        });
        walked.or(came_back.then_some(&visit.at))
    };
    let decided = open.and_then(|open| open.iter().find(|(w, _)| *w == visit.walk));
    // A monster's offer on its own tile first (E24 M5 T8, F3, R3-1).
    if let Some((_, decision)) = decided.filter(|(_, d)| monster_offer(d))
        && let Some(tile) = anchor_of(decision).and_then(tile_of)
        && let Some(o) = tile.object
        && let Some(end) = end()
    {
        return Some(on(*end, o, tile, false));
    }
    // The object whose entrance is the walk's last tile; but a battle there against another
    // player's hero (E24 M5 T6c, design §5.34: fought from beside, on no object) since E24 M5 T8
    // (F5, R5-1) on no object by the battle's defending hero, on whatever object it stands (a
    // mine's entrance, a shrine's), a town's visitor alone on its town (whose capture the battle's
    // end tells).
    let tile = tile_of(visit.at);
    let gate = tile.is_some_and(|t| t.entrance && t.class == TOWN_CLASS);
    // Since E24 L1 one on a teleporter's exit too, fought from its entrance.
    let leaps = tile.is_some_and(|t| t.entrance && TELEPORTERS.contains(&t.class));
    let hero = visit
        .battle
        .as_ref()
        .is_some_and(|b| (b.tile == Some(visit.at) || leaps) && b.defender.is_some());
    // A monster's zone entered on an object's entrance (E24 L1 a teleporter's; since E24 L4,
    // design-last §9.41, any): its battle on the monster, as where the walk stopped on the lawn; the
    // entrance's own visit goes on after it (`engine::follow`).
    let guard = visit
        .battle
        .as_ref()
        .filter(|b| b.tile != Some(visit.at) && b.defender.is_none());
    if let Some(tile) = guard.and_then(|b| b.tile).and_then(tile_of)
        && let Some(o) = tile.object.filter(|_| tile.class == MONSTER_CLASS)
    {
        return Some(on(visit.at, o, tile, false));
    }
    if let Some(tile) = tile.filter(|_| !hero || gate)
        && let Some(o) = tile.object.filter(|_| tile.entrance)
    {
        return Some(on(visit.at, o, tile, beside));
    }
    if hero {
        return Some(engine::visits::Placed {
            at: visit.at,
            object: engine::visits::NO_OBJECT,
            class: [engine::visits::HERO, 0],
            word: None,
            beside,
        });
    }
    // A record's battle begun where the walk stopped (E24 M5 T6e3, design §5.37: a monster's zone
    // entered) on the fought object, as play's.
    let fought = visit.battle.as_ref().and_then(|b| b.tile);
    let tile = match decided {
        Some((_, decision)) => anchor_of(decision).and_then(tile_of),
        None => fought.and_then(tile_of),
    };
    let placed = tile.and_then(|tile| Some(on(*end()?, tile.object?, tile, false)));
    // Open as the view opened, its object gone or none (a chest taken before its choice, an army
    // dialog's; E24 M7's review, item 3): on its hero's tile alone.
    placed.or(came_back.then_some(nowhere))
}

/// The anchor of the object `decision` asks about (E24 M5 T4c): an offer's or a choice's; none
/// for another (a window's notice names no object).
fn anchor_of(decision: &Decision) -> Option<Pos> {
    let at = match decision {
        Decision::Offer { offer } => offer.anchor,
        Decision::Choice { choice } => choice.anchor,
        _ => return None,
    };
    Some(Pos {
        x: u8::try_from(at.x).ok()?,
        y: u8::try_from(at.y).ok()?,
        z: at.level,
    })
}

/// A map file's bytes and its raw map (gzip-compressed, as the game keeps it, or not: the
/// writer's).
pub(crate) fn read_map(file: &Path) -> Result<(Vec<u8>, RawMap), String> {
    let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let raw = if bytes.starts_with(&[0x1F, 0x8B]) {
        h3_map::read(&bytes, &Limits::default())
    } else {
        h3_map::parse(&bytes, &Limits::default())
    }
    .map_err(|e| format!("{}: {e}", file.display()))?;
    Ok((bytes, raw))
}

/// A record's start and walks (`played`, on the map `raw`) set up to play, its hidden battles'
/// boxes from the record's file `record` (E24 M8 T6c), its commands directed until `limit` ms.
fn for_played<'a>(
    assets: &'a Assets<'a>,
    raw: &RawMap,
    played: &Played,
    (limit, record): (u32, Record<'_>),
) -> Result<(Setup<'a>, u32), String> {
    let (mut painter, mut start) = played_start(assets, Drawing::File(raw), played)?;
    // The last town's warnings and the days left (E24 L12, `MCL-STUB-4` lifted), whose boxes the
    // record player closes as any other.
    (painter.played_days(&mut start.turns, &played.left))
        .and_then(|()| painter.played_lost(&mut start.turns, &played.lost))
        // The battles it defends (E24 L12, `MCL-STUB-16` lifted), handed over as a walk's switch.
        .and_then(|()| painter.played_defends(&mut start.turns, played))
        .map_err(|e| format!("{}: {e}", played.label))?;
    // Its hidden battles' boxes from the record (E24 M8 T6c, design-m8 §8.39), before the record
    // player's answers are directed.
    crate::hidden::record(&mut painter, &mut start, record)?;
    let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
    let heroes = turn::record_heroes(&played.shown, &painter.live.heroes);
    let directed = director::direct(
        rules,
        &start,
        &played.commands,
        &heroes,
        Pace::default(),
        limit,
    )
    .map_err(|(t, why)| format!("{}: at {t} ms: {why}", played.label))?;
    Ok((
        Setup {
            painter,
            start,
            actions: directed.actions,
            recorded: None,
            battles: directed.battles,
        },
        directed.end,
    ))
}

/// What a record's view is drawn on (E24 M8 T2b3b2): its map's file (a record's, the test
/// tooling's), or play's art as its frames told it at the record's start (`start`) and by its
/// end (`end`), the map's own texts its finds show its decisions' (E24 M8 T3b).
#[derive(Clone, Copy)]
enum Drawing<'r> {
    /// The map's file.
    File(&'r RawMap),
    /// Play's told art.
    Told {
        start: &'r ToldArt,
        end: &'r ToldArt,
    },
}

/// A record's map file whose objects' own texts its finds show (Pandora's Box's, a guarded
/// object's message: a record holds no offer, its questions are built by the objects' classes,
/// `engine::visits::guards_asked`), by the art's index: the test tooling's. None in play, whose
/// questions carry their texts as the session told them (E24 M8 T3b, `MCL-STUB-28` lifted).
type File<'r> = Option<&'r RawMap>;

/// The attacker's walk among a record's turns `turns` that the battle `battle` the viewer defends
/// comes in (by their tables' places).
///
/// # Errors
/// The record lists no such turn or walk.
fn attacker_s<'t>(
    turns: &'t mut [NextTurn],
    battle: &engine::Defended,
) -> Result<&'t mut Steps, String> {
    (turns.get_mut(battle.turn))
        .and_then(|turn| turn.walks.get_mut(battle.walk))
        .ok_or_else(|| {
            format!(
                "a battle colour {} begins against the viewer (the record's events {}): no walk of \
                 its turn's to lay it on",
                battle.player, battle.started
            )
        })
}

/// The map body of the object `o` of a record's `file`, if any.
fn body(file: File<'_>, o: usize) -> Option<&Body> {
    file.and_then(|raw| raw.objects.get(o))
        .map(|object| &object.body)
}

/// A record's start and walks (`played`) on what `drawing` draws: its painter and the timeline's
/// start ([`for_played`]'s, and play's without the record player: [`for_live`]).
fn played_start<'a>(
    assets: &'a Assets<'a>,
    drawing: Drawing<'_>,
    played: &Played,
) -> Result<(Painter<'a>, Start), String> {
    let corner = ViewAt { x: 0, y: 0, z: 0 };
    let after = (played.label.as_str(), &played.table);
    let (mut painter, file) = match drawing {
        Drawing::File(raw) => {
            let mut painter = Painter::new(assets, raw, None, Some(after), corner, &[])?;
            painter.grow(&played.grown)?;
            (painter, Some(raw))
        }
        Drawing::Told { start, end } => {
            let mut painter = Painter::of_told(assets, start, after, corner)?;
            painter.tell(Some(end))?;
            (painter, None)
        }
    };
    // The heroes' names the engine's view gives (E24 M6 T3a, MCL-Q61), not the map file's.
    painter.art.hero_names.clone_from(&played.names);
    painter.loose.clone_from(&played.loose);
    let label = played.label.clone();
    let hero = sequence::selected_hero(&painter.live);
    painter.selected = sequence::selected_in(&painter.live).ok();
    // The view centred on the selected hero, never clamped (`hero_select`, design §5.2); with
    // none, on the selected town (E24 M5 T11b, design §5.50: a hot seat's view seen through
    // another human's turn that beat its last hero; the town's place its view's middle).
    let middle = match (&hero, painter.live.kingdom.selected) {
        (Ok(hero), _) => hero.at,
        (Err(_), Selected::Town(slot)) => painter
            .live
            .chosen
            .towns
            .get(slot)
            .and_then(|t| t.as_ref().map(|t| t.at))
            .ok_or_else(|| format!("{label}: the selected town {slot} is not chosen"))?,
        (Err(e), _) => return Err(format!("{label}: {e}")),
    };
    let hero = hero.ok();
    let view = ViewAt {
        x: i32::from(middle.x) - 9,
        y: i32::from(middle.y) - 8,
        z: middle.z,
    };
    let paths = record_paths(assets, middle, played)?;
    let sound = painter.sound(Some(middle))?;
    // Built again on what play's view is told later (E24 M8 T2b3b2, `Painter::regrow`).
    painter.middle = Some(middle);
    let (question, turns) = painter
        .boxes(&[], Some(played), None)
        .map_err(|e| format!("{label}: {e}"))?;
    let hover = painter.hover()?;
    // Its visits' finds, each with its level-ups (E24 M4 T6, R2-3: none by the thresholds).
    let mut finds = painter.record_finds(
        file,
        (&played.visits, &played.levels, &played.moves),
        hover.as_deref(),
        None,
    )?;
    painter.record_gains(&mut finds, played)?;
    let town = painter.town()?;
    let start = Start {
        view,
        size: i32::try_from(painter.art.size).unwrap_or(i32::MAX),
        scroll_speed: DEFAULT_SCROLL_SPEED,
        hero_speed: DEFAULT_HERO_SPEED,
        pointer: PARK,
        hero,
        paths,
        path: painter.live.path.clone(),
        live: false,
        sound,
        kingdom: painter.live.kingdom.clone(),
        points: Vec::new(),
        reached: Vec::new(),
        buttons: painter.live.buttons,
        asked: None,
        hover,
        levels: painter.art.levels,
        heroes: heroes(&painter.live),
        index: painter.selected,
        chosen: painter.live.chosen.clone(),
        player: painter.live.viewer,
        move_reminder: true,
        question: Some(question),
        turns,
        computer: Computer::default(),
        finds,
        town: Some(town),
        experience: None,
        level_ups: Vec::new(),
        casts: Vec::new(),
        cast_boxes: Vec::new(),
        popups: Vec::new(),
        cast_gates: Vec::new(),
        opening: Vec::new(),
        boats: Boats::of(&painter.live),
        water: water(&painter.art),
        took: Arc::new(played.took.clone()),
        moves: Some(played.moves.clone()),
        host: None,
        seat: None,
        clock: None,
        chat: ChatStart::default(),
    };
    painter.grew = false;
    Ok((painter, start))
}

/// A situation (`<map>/situations/<id>.toml`) set up to stand still: its map (the writer's, or the
/// shipped one it names), its kept live part if any, the original's default speeds, the pointer
/// parked; the viewer's hero selected when it has only one (*provisional*: M4 selects by the
/// game), its path shown as the still shows it (E24 M2 T4b: the window's live input steps it).
pub fn for_situation<'a>(
    assets: &'a Assets<'a>,
    map: &Path,
    install: &Path,
    id: &str,
) -> Result<Setup<'a>, String> {
    let path = map.join("situations").join(format!("{id}.toml"));
    let failed = |why: &dyn std::fmt::Display| format!("{}: {why}", path.display());
    let text = fs::read_to_string(&path).map_err(|e| failed(&e))?;
    let table: toml::Table = text.parse().map_err(|e| failed(&e))?;
    let (raw, view, hidden) = if let Some(name) = table.get("map") {
        // A shipped map loaded whole (E24 M1 T4b): its view, the rest the kept live part's.
        let name = name
            .as_str()
            .ok_or_else(|| failed(&"`map` is not a file name"))?;
        let file = install.join("Maps").join(name);
        let bytes = fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let raw = h3_map::read(&bytes, &Limits::default())
            .map_err(|e| format!("{}: {e}", file.display()))?;
        let view: Option<Vec<i32>> = table.get("view").and_then(|v| {
            v.as_array()?
                .iter()
                .map(|n| n.as_integer().and_then(|n| i32::try_from(n).ok()))
                .collect()
        });
        let view = view
            .and_then(|v| <[i32; 3]>::try_from(v).ok())
            .ok_or_else(|| failed(&"`view` is not [x, y, level]"))?;
        (raw, view, Vec::new())
    } else {
        let situation = Situation::parse(&text).map_err(|e| failed(&e))?;
        let bytes = situation::map_bytes(&situation, install, assets.templates)?;
        let raw = h3_map::parse(&bytes, &Limits::default()).map_err(|e| e.to_string())?;
        (raw, situation.view, situation.hidden)
    };
    let view = view_at(view, &path)?;
    let kept = map.join("situations/kept").join(format!("{id}.toml"));
    let live = kept.exists().then_some(kept);
    let mut painter = Painter::new(assets, &raw, live.as_deref(), None, view, &hidden)?;
    let hero = sequence::selected_hero(&painter.live).ok();
    painter.selected = sequence::selected_in(&painter.live).ok();
    let sound = painter.sound(hero.map(|h| h.at))?;
    let (question, turns) = painter.boxes(&[], None, None)?;
    let hover = painter.hover()?;
    let finds = painter.finds(&raw, hover.as_deref())?;
    let town = painter.town()?;
    let start = Start {
        view,
        size: i32::try_from(painter.art.size).unwrap_or(i32::MAX),
        scroll_speed: DEFAULT_SCROLL_SPEED,
        hero_speed: DEFAULT_HERO_SPEED,
        pointer: PARK,
        hero,
        paths: Vec::new(),
        path: painter.live.path.clone(),
        live: false,
        sound,
        kingdom: painter.live.kingdom.clone(),
        points: Vec::new(),
        reached: Vec::new(),
        buttons: painter.live.buttons,
        asked: None,
        hover,
        levels: painter.art.levels,
        heroes: heroes(&painter.live),
        index: painter.selected,
        chosen: painter.live.chosen.clone(),
        player: painter.live.viewer,
        // The harness's settings (E24 M4 T1a, *provisional*: the window's option is M5's).
        move_reminder: false,
        question: Some(question),
        turns,
        computer: Computer::default(),
        finds,
        town: Some(town),
        // A still reaches no level (E24 M4 T2c: its hero's experience not known).
        experience: None,
        level_ups: Vec::new(),
        casts: Vec::new(),
        cast_boxes: Vec::new(),
        popups: Vec::new(),
        cast_gates: Vec::new(),
        opening: Vec::new(),
        boats: Boats::of(&painter.live),
        water: water(&painter.art),
        took: Arc::default(),
        moves: None,
        host: None,
        seat: None,
        clock: None,
        chat: ChatStart::default(),
    };
    Ok(Setup {
        painter,
        start,
        actions: BTreeMap::new(),
        recorded: None,
        battles: Vec::new(),
    })
}

/// A hot seat's view in play as its host sees it (E24 M5 T5, design §5.31: `Painter::play_seat`):
/// each human's colour and hot-seat name (none: the colour's), the turns timed, a computer's turn
/// since the human before, and the colour the frame's picture was last drawn in (the human
/// before's view's; none: the viewer's). The cover's sound's length is not here: the window tells
/// it as it is heard (`Loop::cover_heard`, E24 M6 T9, MCL-Q89).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seated {
    pub names: Vec<(u8, Option<String>)>,
    pub timed: bool,
    pub computers: bool,
    pub framed: Option<u8>,
}

/// The tick's next 60-ms call at a recorded sequence's 0 (E24 M5 T5 part five, *provisional*: the
/// clock's five recordings poll at 59 modulo 60, the staging's last millisecond's call;
/// `tick_60ms_time` 0x6989AC is not written by the harness).
const STAGED_TICK: u32 = 59;

/// The turns `turns` a hot seat's view waiting through the computers' takes (E24 L2), those from the
/// `from`th on told since its last look: none from another human's on, whose view comes after this
/// one, the computer's before it then left open on its screen (as the original leaves it until that
/// human's cover); the viewer's own covered ([`cover_turns`]), but the first one where the view
/// opened covered (`asked`: [`covered_first`]).
pub fn seat_turns(turns: &mut Vec<NextTurn>, from: usize, (seated, asked): (&Seated, bool)) {
    let from = from.min(turns.len());
    let human = |n: &NextTurn| seated.names.iter().any(|(c, _)| *c == n.turn.player);
    let others = |n: &NextTurn| matches!(n.turn.status, Status::Turn(_));
    if let Some(at) = turns[from..].iter().position(|n| others(n) && human(n)) {
        turns.truncate(from + at);
        if let Some(last) = turns.last_mut().filter(|n| others(n)) {
            last.open = true;
        }
    }
    let told = &mut turns[from..];
    let own = told.iter().position(|n| !others(n)).filter(|_| asked);
    cover_turns(&mut told[own.map_or(0, |at| at + 1)..]);
}

/// Whether the view of `turns` opened covered on another player's turn ([`Painter::play_seat`]) and
/// no human's turn came since (E24 L6): its human has been named, its own turn starts uncovered.
pub fn covered_first(turns: &[NextTurn]) -> bool {
    let covered = |n: &NextTurn| n.cover.as_ref().is_some_and(|c| c.replay);
    let others = |n: &NextTurn| matches!(n.turn.status, Status::Turn(_));
    (turns.iter().rposition(covered)).is_some_and(|at| turns[at + 1..].iter().all(others))
}

/// The boxes the covered turn `next` opens over its cover: those of its start ([`Before::events`]) but
/// the game's first day's, which stay with it for the start redrawn ([`Before::opening`]).
fn over_cover(next: &mut NextTurn) -> Events {
    let before = next.before.take_if(|before| !before.opening);
    before.unwrap_or_default().events
}

/// The window of the player whose turn began last before the turn at `place` among the record's turn
/// tables (`engine::Played::before`).
fn last_of(before: &[(usize, TurnStatus)], place: usize) -> Option<TurnStatus> {
    (before.iter().find(|(k, _)| *k == place)).map(|&(_, window)| window)
}

/// A hot seat's turns added in place covered (E24 M5 T5, MCL-Q73: a hot seat down to one human
/// still covers each of its turns): each human's turn among `turns` covered, a computer's turn
/// before it told ([`Cover::computers`]), the boxes its start fired over its cover (E24 M7, design-m7
/// §7.107: lost before, their resources missing with them), as [`Painter::play_seat`]'s.
pub fn cover_turns(turns: &mut [NextTurn]) {
    let mut computers = false;
    for next in turns {
        if matches!(next.turn.status, Status::Turn(_)) {
            computers = true;
            continue;
        }
        next.cover = Some(Cover {
            computers: core::mem::take(&mut computers),
            events: over_cover(next),
            ..Cover::default()
        });
    }
}

/// Whether each human's turn of a recording's `turns` (each its player and whether a computer
/// plays it) comes after a computer's (`covered_view_redraw` 0x4CA5B0: its cover's sleep, move
/// hero, cast and End Turn drawn disabled; E24 M5 T5, design §5.31): a computer's turn among them
/// since the human before (E24 M5 T8, F4, R4-3: the computer's turn in sight between two humans,
/// `seat-defend-*`'s, as [`cover_turns`]), or a computer's colour of the game's (`colours` but
/// `humans`) between the human before (the first's: `viewer`) and it in the turns' order (a turn
/// out of sight, none among `turns`: `seat-new-day-ai`'s). A computer's turn's own: false.
fn computers_told(
    turns: &[(u8, bool)],
    viewer: u8,
    (colours, humans): (&[u8], &[u8]),
) -> Vec<bool> {
    let (mut before, mut passed) = (viewer, false);
    turns
        .iter()
        .map(|&(player, computer)| {
            if computer {
                passed = true;
                return false;
            }
            let between = (1..8)
                .map(|k| (before + k) % 8)
                .take_while(|&c| c != player)
                .any(|c| colours.contains(&c) && !humans.contains(&c));
            before = player;
            core::mem::take(&mut passed) || between
        })
        .collect()
}

/// A map's timed event's box (E24 M5 T5, MCL-Q71): its text, empty where it has none, over a
/// picture for each resource it `change`d (`apply_timed_event` 0x4CD710, as a town's event's:
/// [`town_events::message`]; R-l12-3). None with neither (the original's empty box is a slip).
fn event_told(text: &str, change: [i32; 7]) -> Option<Told> {
    let shows = !text.is_empty() || change != [0; 7];
    shows.then(|| town_events::message(text, change))
}

/// The map's hero of each of `kingdom`'s heroes, slot by slot, of `colour`'s (E24 M5 T5: a hot
/// seat's other human, whose list the mouse-over's facts do not hold): the colour's hero whose
/// record the facts name by the slot's portrait, else its slot's among the colour's in the live
/// part's order.
fn colour_heroes(
    live: &Live,
    kingdom: &h3_map_view::live::Kingdom,
    colour: u8,
) -> Vec<Option<usize>> {
    let owned: Vec<usize> = (0..live.heroes.len())
        .filter(|&i| live.heroes.get(i).is_some_and(|h| h.owner == colour))
        .collect();
    let ids = live.hover.as_ref().map(|f| &f.heroes);
    kingdom
        .heroes
        .iter()
        .enumerate()
        .map(|(slot, hero)| {
            let by_id = ids.and_then(|ids| {
                owned
                    .iter()
                    .copied()
                    .find(|&i| ids.get(i).is_some_and(|(id, _)| *id == hero.portrait))
            });
            by_id.or_else(|| owned.get(slot).copied())
        })
        .collect()
}

/// A sample's length, ms, as the harness's clock plays it (E24 M5 T5: `xdd.c`'s, its frames
/// × 1 000 over its rate, rounded up), from the installation's sound archives.
///
/// # Errors
/// The archives unread, or the sample missing or undecodable.
pub fn sample_length(install: &Path, name: &str) -> Result<u32, String> {
    let [length] = sample_lengths(install, [name]);
    length
}

/// The lengths of the samples `names` ([`sample_length`]'s), the sound archives read once for
/// all (E24 M5 T8, F4, R4-7); each its own error.
pub fn sample_lengths<const N: usize>(
    install: &Path,
    names: [&str; N],
) -> [Result<u32, String>; N] {
    let bytes = match crate::sounds::read_archives(install) {
        Ok(bytes) => bytes,
        Err(e) => return names.map(|_| Err(e.clone())),
    };
    let archives = match crate::sounds::parse_archives(&bytes) {
        Ok(archives) => archives,
        Err(e) => return names.map(|_| Err(e.clone())),
    };
    names.map(|name| {
        let pcm = crate::sounds::decode(&archives, &crate::sounds::stem(name))
            .ok_or_else(|| format!("{name}: not in the sound archives"))??;
        Ok(length_of(&pcm))
    })
}

/// A decoded sample's length, ms, rounded up ([`sample_length`]).
#[must_use]
pub fn length_of(pcm: &h3_assets::wav::Pcm) -> u32 {
    let frames = u64::try_from(pcm.frames()).unwrap_or(u64::MAX);
    let rate = u64::from(pcm.rate.max(1));
    u32::try_from((frames * 1000).div_ceil(rate)).unwrap_or(u32::MAX)
}

fn water(art: &MapArt) -> Arc<Vec<bool>> {
    Arc::new(art.tiles.iter().map(|t| t.terrain.code == WATER).collect())
}

/// The live part's heroes on their tiles and facings (the timeline's [`Start::heroes`]).
fn heroes(live: &Live) -> Vec<Hero> {
    live.heroes
        .iter()
        .map(|h| Hero {
            at: h.at,
            facing: Direction::ALL[usize::from(h.facing.number()) % Direction::ALL.len()],
        })
        .collect()
}

/// A situation's view, on the surface.
fn view_at([x, y, z]: [i32; 3], path: &Path) -> Result<ViewAt, String> {
    Ok(ViewAt {
        x,
        y,
        z: u8::try_from(z).map_err(|_| format!("{}: the view's level", path.display()))?,
    })
}

/// A map's drawing: its art, its live part at 0, the shapes and the assets decoded as the draws
/// need them, each level's objects indexed by their tiles; the last view drawn kept in the
/// composer's frame (E24 M3 T2b1: no copy of it).
pub struct Painter<'a> {
    assets: &'a Assets<'a>,
    art: MapArt,
    live: Live,
    /// The live part's own heroes at 0: those after them a reveal brought into sight (E24 M5
    /// T12a, `Draw::seen`).
    own_heroes: usize,
    /// A hot seat's humans' typed names by their colours (E24 M8 T8b, [`Painter::play_seat`]), or a
    /// network game's players' (T7e, [`Painter::name_players`]): a box's names, else the colour's
    /// own.
    names: BTreeMap<u8, String>,
    /// The combination the viewer is asked about in its first turn ([`Painter::start_asks`]).
    asks: Option<u32>,
    /// The windows under the boxes of the turns laid out last ([`Painter::played_starts`]' `before`),
    /// for that question's.
    lasts: Vec<(usize, TurnStatus)>,
    /// The place of the viewer's first turn where computers played before it, the game's first
    /// human's (`engine::Played::first_day`): its boxes open as the game's start's.
    first_day: Option<usize>,
    /// The boxes laid out since asked last that tell experience ([`Painter::learning`]).
    learning: Vec<Arc<MessageBox>>,
    /// The live part's moment at 0: the draws' steps count from it.
    base: Moment,
    shapes: Shapes,
    /// Each level's objects by their tiles, for the live part's objects at 0 less the objects
    /// taken off the map by the draw last drawn (E24 M4 T2a2 part B: `gone`, each level's index
    /// built again), and the other set's last indexes (a dissolve's two draws, one after the
    /// other).
    index: Vec<TileIndex>,
    gone: Arc<Vec<usize>>,
    spare: Option<(Arc<Vec<usize>>, Vec<TileIndex>)>,
    /// The terrains revealed by the draw last drawn (E24 M4 T2b2 part A2: `Draw::revealed`), the
    /// tiles its walks explored (E24 M4 T4a2: `Draw::walked`) and the tiles the live part at 0
    /// has explored, which both join.
    revealed: u32,
    walked: Walked,
    explored: Explored,
    /// The objects' owners at 0, the owners changed that the indexes' looks were built for (E24
    /// M4 T2d1: `Draw::owners`, the live part's objects holding them), and those their minimaps
    /// were built for when not the same (`Minimap::owners`, the spare set dropped: a visit's
    /// end draws the minimap before the view), with the tiles explored they were built for (E24
    /// M4 T4a2: `Minimap::walked`, a step's reveal shown on the minimap at its end).
    owners_at_0: Vec<Option<u8>>,
    owners: Owners,
    minimap_owners: Option<(Owners, Walked, Walked)>,
    /// The tiles hidden again by the draw last drawn (E24 M8 T9, `Draw::fogged`), and the objects
    /// come onto the map in it (`Draw::added`): of those added in play (`added_in_play`), which
    /// the live part at 0 does not show standing.
    fogged: Walked,
    stood: Arc<Vec<usize>>,
    /// What the record last read told of the map in the viewer's own turns apart
    /// (`engine::Played::loose`; E24 M8 T9): the window gives the map those it did not give yet.
    loose: Vec<timeline::Sighted>,
    /// The key of the last visit the record read last told ([`live_walks`]; E24 L4,
    /// `crate::window::after`).
    pub(crate) last_visit: Option<usize>,
    /// The towns the record last read's visits took (`engine::Played::took`; E24 M8 T10).
    took: Arc<Took>,
    /// The empty Seer's Hut's message a recording drew (`h3_map_view::sequence::Drew::empty`).
    empty: usize,
    added_in_play: Vec<timeline::Added>,
    /// The objects' pictures at 0 and the random objects' pictures a reveal named that the
    /// indexes were built for (E24 M5 T9a, `MCL-STUB-18` lifted: `Draw::pictures`, the live
    /// part's objects holding them).
    drawn_at_0: Vec<Option<Drawn>>,
    pictures: Pictures,
    /// The boats the live part holds now (E24 M4 T2d2: `Draw::boats`, the empty ones and the
    /// heroes' as the draw last drawn has them).
    boats: Arc<Boats>,
    batch: Batch,
    added: BTreeSet<String>,
    /// The frame the last view was drawn into, and that view's draw and buttons.
    composer: Composer,
    shown: Option<(Draw, Buttons)>,
    /// What each composition changed (E24 M3 T2b2), and a list of rectangles kept for its space.
    history: History,
    rects: Vec<[i32; 4]>,
    widening: Widening,
    /// The cursors' frames read, by the mouse manager's type and the frame.
    cursors: BTreeMap<[u32; 2], Sprite>,
    /// The battles' frames a switch shows (E24 M4 T5b2, design §5.21), by the record's number of
    /// the battle and whether it is its last (its fade out's) or its first.
    battle_frames: BTreeMap<(u32, bool), Screen>,
    /// The clips over the hidden battles' result windows (E24 M8, `clips`).
    clips: clips::Clips,
    /// A walk's hero (its index in the live part's heroes): each draw puts it where the draw has
    /// it, lifted or on its tile; none for a map that walks no hero.
    selected: Option<usize>,
    /// The selected hero's Diplomacy level a monster's offer takes (E24 M4 T2b2 part A2,
    /// *provisional*: the situation's `diplomacy`, which the harness writes and the live part does
    /// not read; 0 without one, the type's not known; the difficulty Normal's, no Easy bonus).
    diplomacy: u8,
    /// A hot seat's view the last draw showed (E24 M5 T5: `Draw::seat`, a hand-over's colour and
    /// explored tiles), and the live part's own viewer and explored tiles at 0.
    seated: Option<usize>,
    own: (u8, Explored),
    /// The live part at 0 (E24 M8 T2b3b2: what the timeline's start's mouse-over and sound are
    /// built on again when play's view is told more objects, [`Self::regrow`]), the tile the
    /// start's sound was built around, and whether objects were told since it was.
    at_0: Live,
    middle: Option<Pos>,
    grew: bool,
    /// Each object's type by its index, none for scenery (play's, `ToldArt::types`; E24 L1: the
    /// objects of a later view found by their types and anchors, [`Self::learnt`]).
    types: Vec<Option<u16>>,
    /// The objects told so far as they were told, kept for one who looks on
    /// ([`Painter::keep_told`], E24, the soak); none else.
    kept: Option<ToldArt>,
    /// The viewer's walk in progress, read on step by step (L7, [`Painter::walk_steps`]).
    walker: Option<(engine::Walker, engine::Creatures)>,
    /// The map's towns with events and the engine's rules they are built by (E24 M7 T6c3: a
    /// sequence's whose situation gives town events); none: no town event shows.
    town_events: Option<Box<TownEvents>>,
}

/// A sequence's towns with events (E24 M7 T6c3, design-m7 §7.47): the engine's rules of the
/// repository's packs (Complete's, the recordings' original's), the creatures' original numbers
/// and the towns as they build them.
struct TownEvents {
    rules: GameRuleset,
    creatures: engine::Creatures,
    towns: EventTowns,
}

impl TownEvents {
    /// The towns of `raw` with events under the packs at `packs`, a random town's faction the one
    /// `live` drew.
    fn of(raw: &RawMap, packs: &Path, live: &Live) -> Result<Self, String> {
        let rules = crate::creature::rules(packs)?;
        let drawn = |k: usize| {
            let drawn = live.objects.get(k)?.drawn.as_ref()?;
            u8::try_from(drawn.subclass).ok()
        };
        let towns = EventTowns::of(raw, &rules, &drawn);
        Ok(Self {
            creatures: engine::Creatures::new(&rules),
            rules,
            towns,
        })
    }
}

impl<'a> Painter<'a> {
    /// The map's art (E24 M7 T3a: the town screen's facts read its objects' entrances and the
    /// names it gives hero types).
    pub(crate) const fn art(&self) -> &MapArt {
        &self.art
    }

    /// The map as it stands in the draw last drawn, copied for the view of the world (E24 M6 T6g,
    /// `crate::world_play`).
    pub(crate) fn kept(&self) -> crate::world_play::Kept {
        crate::world_play::Kept {
            art: self.art.clone(),
            live: self.live.clone(),
            shapes: self.shapes.clone(),
            index: self.index.clone(),
            batch: self.batch.clone(),
        }
    }

    /// The map's drawing from its raw map, its live part at 0 read from `live` (the harness's,
    /// `render --live`'s format) or else the map's start with every tile explored but the
    /// `hidden` rectangles.
    fn new(
        assets: &'a Assets<'a>,
        raw: &RawMap,
        live: Option<&Path>,
        after: Option<(&str, &toml::Table)>,
        view: ViewAt,
        hidden: &[[i32; 4]],
    ) -> Result<Self, String> {
        let art = MapArt::from_raw(raw).map_err(|e| e.to_string())?;
        Self::on(assets, art, Some(raw), live, after, view, hidden)
    }

    /// Play's painter (E24 M8 T2b3b2, *provisional*): the art its view's frames told at its start
    /// (`told`: no map file), every object standing, undrawn and unowned, the record's start
    /// `after` laid over it as [`Self::new`] lays it over a file's.
    fn of_told(
        assets: &'a Assets<'a>,
        told: &ToldArt,
        after: (&str, &toml::Table),
        view: ViewAt,
    ) -> Result<Self, String> {
        Self::on(assets, told.art.clone(), None, None, Some(after), view, &[])
    }

    /// What the record last read told apart ([`Painter::loose`]).
    pub(crate) fn loose(&self) -> &[timeline::Sighted] {
        &self.loose
    }

    /// The towns the visits took by now (E24 M8 T10, design-m8 §8.57), told with what the view
    /// was told since ([`Painter::grown`]) where one is new.
    fn take_in(&mut self, took: &Took) {
        self.grew |= *self.took != *took;
        self.took = Arc::new(took.clone());
    }

    /// The drawing of `art` (its map's file `raw`'s, none for play's told art), as [`Self::new`]
    /// sets it up.
    fn on(
        assets: &'a Assets<'a>,
        mut art: MapArt,
        raw: Option<&RawMap>,
        live: Option<&Path>,
        after: Option<(&str, &toml::Table)>,
        view: ViewAt,
        hidden: &[[i32; 4]],
    ) -> Result<Self, String> {
        let tables = assets.tables;
        let mut start = Live::at_start(raw, &art, 0, &tables.map.towns);
        match live {
            Some(path) => {
                render::read_live(path, view, &mut art, &mut start, assets.templates)?;
                // A whole game's record's start and turns after the kept live part (E24 M4
                // T4a2), as `render --record` applies its start.
                if let Some((label, table)) = after {
                    render::apply_live(
                        label,
                        table,
                        view,
                        &mut art,
                        &mut start,
                        (assets.templates, raw.is_some()),
                    )?;
                }
            }
            None => {
                start.moment = Moment::at(0, tables.map.cycle_ms, tables.map.frame_ms);
                render::hide(&art, &mut start, view.z, hidden);
                // A record played without a recording (E24 M4 T4c): its start over the map's.
                if let Some((label, table)) = after {
                    render::apply_live(
                        label,
                        table,
                        view,
                        &mut art,
                        &mut start,
                        (assets.templates, raw.is_some()),
                    )?;
                }
            }
        }
        let archives = assets.archives;
        let mut shapes = files::load_shapes(archives, &objects::pictures(&art, &start))?;
        let heroes: Vec<String> = tables
            .map
            .heroes
            .defs()
            .into_iter()
            .map(|(d, _)| d)
            .collect();
        files::load_frames(archives, &heroes, &mut shapes)?;
        let base = start.moment;
        let index = (0..art.levels)
            .map(|z| {
                let z = u8::try_from(z).map_err(|_| format!("level {z}"))?;
                TileIndex::build(&art, &start, tables, assets.layout, &shapes, z, assets.bugs)
                    .map_err(|e| e.to_string())
            })
            .collect::<Result<Vec<_>, String>>()?;
        let composer = Composer::new(assets.layout.frame).map_err(|e| e.to_string())?;
        let explored = start.explored.clone();
        let own = (start.viewer, start.explored.clone());
        let owners_at_0 = start.objects.iter().map(|o| o.owner).collect();
        let drawn_at_0 = start.objects.iter().map(|o| o.drawn.clone()).collect();
        let boats = Arc::new(Boats::of(&start));
        let own_heroes = start.heroes.len();
        let at_0 = start.clone();
        let mut painter = Self {
            assets,
            art,
            own_heroes,
            names: BTreeMap::new(),
            asks: None,
            lasts: Vec::new(),
            first_day: None,
            learning: Vec::new(),
            live: start,
            base,
            shapes,
            index,
            gone: Arc::new(Vec::new()),
            spare: None,
            revealed: 0,
            walked: Arc::new(Vec::new()),
            explored,
            owners_at_0,
            owners: Arc::new(Vec::new()),
            minimap_owners: None,
            fogged: Arc::default(),
            stood: Arc::default(),
            loose: Vec::new(),
            last_visit: None,
            took: Arc::default(),
            empty: 0,
            added_in_play: Vec::new(),
            drawn_at_0,
            pictures: Arc::new(Vec::new()),
            boats,
            batch: Batch::default(),
            added: BTreeSet::new(),
            composer,
            shown: None,
            history: History::new(HISTORY),
            rects: Vec::new(),
            widening: Widening::new(FORMAT),
            cursors: BTreeMap::new(),
            battle_frames: BTreeMap::new(),
            clips: clips::Clips::default(),
            selected: None,
            diplomacy: 0,
            seated: None,
            own,
            at_0,
            middle: None,
            grew: false,
            types: Vec::new(),
            kept: None,
            walker: None,
            town_events: None,
        };
        painter.add([
            assets.layout.cursor.def.to_ascii_uppercase(),
            assets.layout.cursor.default_def.to_ascii_uppercase(),
            assets.layout.cursor.battle_def.to_ascii_uppercase(),
            assets.layout.cursor.artifact_def.to_ascii_uppercase(),
            assets.layout.message.font.to_ascii_uppercase(),
        ])?;
        painter.preload()?;
        Ok(painter)
    }

    /// Decodes every asset a view of the map draws at 0, each level scanned view by view (E24 M2
    /// T4b3, *provisional*): a walk or a scroll then finds its pictures decoded rather than
    /// decoding them between its frames (a path's arrows shown later, or an object's other
    /// picture, are still decoded when first drawn).
    fn preload(&mut self) -> Result<(), String> {
        let assets = self.assets;
        let view = &assets.layout.view;
        let (across, down) = (
            (view.columns[1] - view.columns[0]).max(1),
            (view.rows[1] - view.rows[0]).max(1),
        );
        let size = i32::try_from(self.art.size).map_err(|_| "the map's size".to_owned())?;
        let mut names = BTreeSet::new();
        for index in &self.index {
            let z = index.level();
            let mut y = 0;
            while y < size {
                let mut x = 0;
                while x < size {
                    let scene = scene::scene_in(
                        index,
                        &self.art,
                        &self.live,
                        assets.tables,
                        assets.layout,
                        &self.shapes,
                        ViewAt { x, y, z },
                        assets.bugs,
                    )
                    .map_err(|e| e.to_string())?;
                    names.extend(batch::names(&scene));
                    x += across;
                }
                y += down;
            }
        }
        self.add(names)
    }

    /// The map's sound from 0 (E24 M2 T5; design §3.11): each tile's ambient sound from every
    /// level's draw lists, the selected `hero`'s tile left to the timeline; none without the
    /// tables' sounds.
    fn sound(&self, hero: Option<Pos>) -> Result<Option<Sound>, String> {
        self.sound_of(&self.live, hero)
    }

    /// [`Self::sound`] of the live part `live`.
    fn sound_of(&self, live: &Live, hero: Option<Pos>) -> Result<Option<Sound>, String> {
        let Some(rules) = &self.assets.tables.sound else {
            return Ok(None);
        };
        let lists = self.lists(live)?;
        let tiles = TileSounds::build(&self.art, live, &lists, rules, hero, self.assets.bugs);
        Ok(Some(Sound::new(
            Arc::new(rules.clone()),
            Arc::new(tiles),
            self.assets.bugs,
        )))
    }

    /// The map's mouse-over from 0 (E24 M3 T6a1; design §4.10): its tiles from every level's draw
    /// lists, the live part's facts; none without them.
    fn hover(&self) -> Result<Option<Arc<Hover>>, String> {
        self.hover_of(&self.live)
    }

    /// [`Self::hover`] of the live part `live`.
    fn hover_of(&self, live: &Live) -> Result<Option<Arc<Hover>>, String> {
        if live.hover.is_none() {
            return Ok(None);
        }
        let lists = self.lists(live)?;
        let mut hover = Hover::new(&self.art, live, &self.assets.tables.records, &lists);
        // The objects added in play, for the visits laid out over it (E24 M8 T9, R3-7).
        if let Some(hover) = hover.as_mut().filter(|_| !self.added_in_play.is_empty()) {
            Arc::make_mut(hover).expect(&self.added_in_play);
        }
        Ok(hover)
    }

    /// Every level's draw lists of the live part `live`.
    fn lists(&self, live: &Live) -> Result<Vec<DrawLists>, String> {
        (0..self.art.levels)
            .map(|z| {
                let z = u8::try_from(z).map_err(|_| format!("level {z}"))?;
                DrawLists::build(&self.art, live, &self.shapes, z).map_err(|e| e.to_string())
            })
            .collect()
    }

    /// What play's view was told since (E24 M8 T2b3b2, *provisional*: `told`, its art by its
    /// record's end, whose objects keep their indexes): the objects past the art's added, each
    /// standing, undrawn and unowned at 0 (they lie under the shroud until the reveal that told
    /// them, whose `Sighted` gives the rest at its step), the templates past the art's, the map's
    /// order and the tiles told; each new template's shape loaded and its DEF decoded, each
    /// level's index built again (TRAPS: "A level's index holds for the objects it was built
    /// for"). Nothing where nothing was told.
    ///
    /// # Errors
    /// The painter's templates are not the told ones; a new template's DEF that does not load.
    pub fn tell(&mut self, told: Option<&ToldArt>) -> Result<(), String> {
        let Some(told) = told else {
            return Ok(());
        };
        self.types.clone_from(&told.types);
        if let Some(kept) = &mut self.kept {
            kept.clone_from(told);
        }
        let art = &told.art;
        let objects = art
            .objects
            .get(self.art.objects.len()..)
            .unwrap_or_default();
        let tiles = art.tiles != self.art.tiles;
        if objects.is_empty() && !tiles {
            return Ok(());
        }
        // The told objects name the told templates by their numbers: the painter's must be those
        // (the template `render::apply_live` adds for a random dwelling is a file's start's alone;
        // a told one's lies in the told art, `ToldArt::resolve`).
        let held = self.art.templates.len();
        if art.templates.get(..held) != Some(&self.art.templates[..]) {
            return Err("the painter's templates are not the ones its view was told".to_owned());
        }
        let templates = art.templates.get(held..).unwrap_or_default();
        self.art.templates.extend_from_slice(templates);
        self.art.objects.extend_from_slice(objects);
        self.art.order.clone_from(&art.order);
        if tiles {
            self.art.tiles.clone_from(&art.tiles);
        }
        self.grew_by(held, &told.added)
    }

    /// The objects added in play to a record drawn on its map's file (E24 L12, `MCL-STUB-70` lifted;
    /// [`engine::Grown`]): after the file's in the map's order, each drawn from its own turn on as one
    /// [`Self::tell`] adds.
    ///
    /// # Errors
    /// A template's DEF that does not load.
    fn grow(&mut self, grown: &[engine::Grown]) -> Result<(), String> {
        if grown.is_empty() {
            return Ok(());
        }
        let held = self.art.templates.len();
        for one in grown {
            let templates = &mut self.art.templates;
            let found = templates.iter().position(|t| *t == one.template);
            let template = found.unwrap_or_else(|| {
                templates.push(one.template.clone());
                templates.len() - 1
            });
            self.art.objects.push(ObjectArt {
                anchor: one.added.at,
                template,
            });
            if !self.art.order.is_empty() {
                self.art.order.push(one.added.object);
            }
        }
        let added: Vec<timeline::Added> = grown.iter().map(|one| one.added).collect();
        self.grew_by(held, &added)
    }

    /// The painter brought up to its art's objects and templates, grown past the `held` templates (their
    /// shapes loaded and their DEFs decoded, each level's index built again), of which `told` were
    /// added in play.
    ///
    /// # Errors
    /// A new template's DEF that does not load.
    fn grew_by(&mut self, held: usize, told: &[timeline::Added]) -> Result<(), String> {
        let templates = self.art.templates.get(held..).unwrap_or_default().to_vec();
        let count = self.art.objects.len();
        let fresh = LiveObject {
            standing: true,
            drawn: None,
            owner: None,
            phase: 0,
        };
        for live in [&mut self.live, &mut self.at_0] {
            let held = live.objects.len();
            live.objects.resize(count, fresh.clone());
            // One added in play comes later, on tiles seen (E24 M8 T9, R3-7: `Draw::added`).
            for added in told.iter().filter(|a| a.object >= held) {
                if let Some(object) = live.objects.get_mut(added.object) {
                    object.standing = false;
                }
            }
            if let Some(facts) = &mut live.hover {
                facts.tell(count);
            }
        }
        let held = self.owners_at_0.len();
        let added = told.iter().filter(|a| a.object >= held);
        self.added_in_play.extend(added);
        self.owners_at_0.resize(count, None);
        self.drawn_at_0.resize(count, None);
        for t in &templates {
            if self.shapes.get(&t.def).is_none() {
                let shape = files::load_shape(self.assets.archives, &t.def)?;
                self.shapes.insert(&t.def, shape);
            }
        }
        self.add(templates.iter().map(|t| t.def.to_ascii_uppercase()))?;
        self.index = self.indexes()?;
        self.spare = None;
        self.minimap_owners = None;
        self.grew = true;
        Ok(())
    }

    /// What the mouse-over's hints read of the viewer's game `view` with its hero `hero` selected
    /// (E24 L1, E24-design-last.md §9.15, `engine::learnt`): the view's objects by the art's
    /// indexes; none where they do not read.
    pub(crate) fn learnt(
        &self,
        view: &GameObservation,
        hero: u16,
        rules: &GameRuleset,
    ) -> Option<Learnt> {
        let place = |t: u16, x: u16, y: u16, z: u8| (t, z, y, x);
        let shown: BTreeMap<_, _> = (view.adventure.objects.iter())
            .map(|o| {
                (
                    place(o.object_type, o.anchor.x, o.anchor.y, o.anchor.level),
                    o,
                )
            })
            .collect();
        let records = &self.assets.tables.records;
        let objects = self.art.objects.iter().zip(&self.types).enumerate();
        let objects = objects.filter_map(|(i, (object, kind))| {
            let a = object.anchor;
            let shown = shown.get(&place((*kind)?, a.x.into(), a.y.into(), a.z))?;
            let template = self.art.templates.get(object.template)?;
            let class = records.game_class(template.class);
            Some((i, class, template.subclass, *shown))
        });
        let creatures = engine::Creatures::new(rules);
        let numbered = (rules, &creatures);
        engine::learnt(view, Some(hero), numbered, objects, self.art.objects.len())
    }

    /// What play's view was told since its start was set up (E24 M8 T2b3b2, [`Self::tell`]): the
    /// start's mouse-over and tiles' ambient sounds built again on the live part at 0 with them,
    /// the water with the tiles told, for the start and the replay's loops to graft on
    /// (`Start::tell`, `Replay::tell`); none where nothing was told since the last.
    ///
    /// # Errors
    /// The draw lists do not build.
    pub fn grown(&mut self) -> Result<Option<Grown>, String> {
        if !self.grew {
            return Ok(None);
        }
        let hover = self.hover_of(&self.at_0)?;
        let sound = self.sound_of(&self.at_0, self.middle)?;
        self.grew = false;
        Ok(Some(Grown {
            hover,
            tiles: sound.map(|s| Arc::clone(s.tiles())),
            water: water(&self.art),
            took: Arc::clone(&self.took),
        }))
    }

    /// The boxes End Turn opens (E24 M4 T1a, design §5.1): its question (GENRLTXT 56, style 2) and
    /// each of the live part's turns with its week's or month's message at a week's start (style
    /// 1), laid out in the box's font, framed in the viewer's colours; since E24 M4 T1b2 each
    /// turn's heroes standing and a computer's walks from the recorded `hero` lines (`lines`),
    /// since E24 M4 T4c a record's from its other players' turns in sight.
    fn boxes(
        &self,
        lines: &[(u32, Hero)],
        record: Option<&Played>,
        heroes: Option<&[(u16, usize)]>,
    ) -> Result<(Arc<MessageBox>, Vec<NextTurn>), String> {
        let assets = self.assets;
        let layout = &assets.layout.message;
        let font = self
            .batch
            .font(&layout.font)
            .ok_or_else(|| format!("{}: not decoded", layout.font))?;
        let texts = &assets.tables.texts;
        let framed = (self.live.viewer, assets.bugs);
        let laid = |text: &str, style| {
            Arc::new(message::layout(
                layout,
                (font, font),
                text,
                style,
                None,
                framed,
            ))
        };
        let question = laid(&turn::question(texts), Style::OkCancel);
        let art = &assets.tables.map.turn;
        // The week of the Deity's growth, its first creature's, read when a recording's turn needs
        // it (test tooling's: a record's week names the engine's growth, E24 M5 T4c).
        let deity = self.live.turns.iter().any(|t| t.week == Calendar::Special);
        let growth = if deity {
            crate::texts::growth(assets.archives, art.deity[0])?
        } else {
            0
        };
        let live = &self.live;
        // A record's other players' turns in sight (E24 M4 T4c): its heroes by the start's tiles,
        // the objects they take by their anchors' tiles.
        // A live view's heroes by its start (E24 M5 T4a: the live part's heroes are where the
        // view last drew them, its walks since).
        let ids = record.map(|p| {
            heroes.map_or_else(
                || turn::record_heroes(&p.shown, &live.heroes),
                <[_]>::to_vec,
            )
        });
        // A live view's record is laid on the live part at 0, each turn after what the turns before
        // it took (E24 M8 T9, R4-1): a server's view reads its record again at each graft and
        // compares its walks with those shown (`timeline::grows`). The live part as last drawn,
        // its objects taken and its heroes walked on meanwhile, would read them differently.
        let again = heroes.is_some();
        let from = if again { &self.at_0 } else { live };
        let mut standing = from.heroes.clone();
        let mut hover = self.hover_of(from)?;
        // Each map hero's type (E24 M5 T6c: a computer's walking hero among several).
        let types: Vec<u8> = hover
            .as_ref()
            .map(|h| h.facts().heroes.iter().map(|&(t, _)| t).collect())
            .unwrap_or_default();
        let turns = live
            .turns
            .iter()
            .enumerate()
            .map(|(i, t)| {
                // What stepless commands changed before this turn (E24 M4 T4c2, MCL-Q46 (c); since
                // E24 M4 T6, R1-5, every removal, a flag, a hero lost).
                let between: Vec<&engine::OtherEnd> = record
                    .iter()
                    .flat_map(|p| p.between.iter().filter(|(turn, _)| *turn == i))
                    .map(|(_, end)| end)
                    .collect();
                let taken: Vec<usize> = between
                    .iter()
                    .flat_map(|end| end.taken.iter().map(|(at, _)| at).chain(&end.removed))
                    .filter_map(|&at| object_on(hover.as_deref(), at))
                    .collect();
                // What else was told of the map since (E24 M8 T9).
                let mut told = timeline::Sighted::default();
                for end in &between {
                    told.add(end.told.clone());
                }
                if let Some(hover) = hover.as_mut().filter(|_| again) {
                    let hover = Arc::make_mut(hover);
                    hover.take(&taken);
                    hover.take(&told.gone);
                }
                let object_at = |at: Pos| object_on(hover.as_deref(), at);
                let walks = match (record, &ids) {
                    (Some(p), Some(ids)) => match p.others.iter().find(|o| o.turn == i) {
                        Some(other) => turn::record_walks(other, ids, &standing, &object_at)?,
                        None => Vec::new(),
                    },
                    _ => turn::walks(&live.turns, i, (&live.heroes, &types), lines)?,
                };
                let flags = between
                    .iter()
                    .flat_map(|end| &end.flagged)
                    .filter_map(|&(at, colour)| object_at(at).map(|o| (o, colour)))
                    .collect();
                let lost = match &ids {
                    Some(ids) => between
                        .iter()
                        .flat_map(|end| turn::map_heroes(&end.lost, ids))
                        .collect(),
                    None => Vec::new(),
                };
                // Those come into sight since the start by their types (E24 M8 T5b3).
                let gone = between.iter().flat_map(|end| end.gone.clone()).collect();
                // The boats told since the table before (E24 M4 T6, R3-3: a boat built).
                let boats = between
                    .iter()
                    .flat_map(|end| end.boats.iter().copied())
                    .collect();
                // A human's turn read under its start's boxes (E24 M7 T6c3b): its window the
                // start's, the one shown under them kept.
                let started = turn::started(t);
                let before = turn::before(t);
                // The day's list by the record's (E24 M4 T6, R1-4); a computer's turn's none.
                let list = record
                    .zip(ids.as_ref())
                    .filter(|_| !matches!(started.status, Status::Turn(_)))
                    .and_then(|(p, ids)| p.lists.get(i).map(|l| (l, ids)))
                    .map(|(list, ids)| {
                        list.iter()
                            .map(|id| ids.iter().find(|(i, _)| i == id).map(|&(_, x)| x))
                            .collect()
                    });
                // And its towns' choices (E24 M8 T9, R4-3).
                let towns = record
                    .filter(|_| !matches!(started.status, Status::Turn(_)))
                    .and_then(|p| p.towns.get(i).cloned());
                let other = record.and_then(|p| p.others.iter().find(|o| o.turn == i));
                if again {
                    walked_off(&walks, hover.as_mut(), &mut standing);
                }
                Ok(NextTurn {
                    turn: started,
                    message: turn::message(texts, art, (t.kingdom.date, t.week, t.month), growth)
                        .map(|text| laid(&text, Style::Ok)),
                    heroes: turn::placed(&live.heroes, &live.boats, t)?,
                    walks,
                    taken,
                    flags,
                    lost,
                    gone,
                    boats,
                    told,
                    list,
                    towns,
                    first: i == 0 && record.is_some_and(|p| p.waits),
                    open: other.is_some_and(|o| o.open),
                    cover: None,
                    before,
                    days: None,
                    warning: None,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok((question, turns))
    }

    /// The boxes each of the viewer's turns of `turns` opens before its start's redraw in a game of
    /// one human (E24 M7 T6c3b, design-m7 §7.48, *provisional*: `player_turn_start` 0x4CC7D0, its
    /// timed events 0x4CC838 and town events 0x4CC83F before `adventure_full_update` 0x417420):
    /// the map's timed events' and the town events' for its colour that day, from its resources
    /// as the turn's facts read them ([`Before::events`]); none, nothing kept.
    ///
    /// # Errors
    /// A box that does not lay out.
    fn single_starts(&mut self, turns: &mut [NextTurn], raw: &RawMap) -> Result<(), String> {
        let viewer = self.live.viewer;
        for next in turns.iter_mut() {
            if next.turn.player != viewer || matches!(next.turn.status, Status::Turn(_)) {
                continue;
            }
            let date = next.turn.kingdom.date;
            let held = next.turn.kingdom.resources;
            let mut events = self.timed_events(raw, viewer, date, held)?;
            let (boxes, stabled) = self.town_boxes(viewer, date, held, &events)?;
            events.extend(boxes);
            self.gained(next, &stabled);
            if !events.is_empty() {
                next.before.get_or_insert_with(Before::default).events = events;
            }
        }
        Ok(())
    }

    /// The movement points the heroes of `next`'s start gained from its boxes (E24 M7 T6c3b, design-m7
    /// §7.48: a town event's Stables), `gained` by the live part's heroes: each added to its row of
    /// the turn's kingdom (by the turn's list, else the viewer's choices), which the facts read
    /// before the visit (*provisional*: a hot seat's at its cover, a single game's under the first
    /// box).
    fn gained(&self, next: &mut NextTurn, gained: &[(usize, u32)]) {
        for &(hero, points) in gained {
            let slot = match &next.list {
                Some(list) => list.iter().position(|&h| h == Some(hero)),
                None => (self.live.chosen.heroes.iter())
                    .position(|c| c.as_ref().is_some_and(|c| c.hero == hero)),
            };
            let row = slot.and_then(|k| next.turn.kingdom.heroes.get_mut(k));
            if let Some(row) = row {
                row.points = row.points.saturating_add_unsigned(points);
            }
        }
    }

    /// A hot seat's hand-overs (E24 M5 T5, design §5.31, *provisional*): the humans the
    /// recording named (`names`, from Red on: the live part's colours with a hero in their order,
    /// the first ones; the rest computers; since E24 M5 T6c with the situation's heroes' `owners`
    /// too, a record's start showing only those in sight), each one's cover's box
    /// ([`Painter::hand_box`]); each
    /// human's turn of `turns` covered ([`Cover`]: its `[[seat]]`'s view and selection's window, a
    /// computer's turn since the human before, the map's timed events for it that day), its heroes
    /// mapped to the map's ([`NextTurn::list`]) and selected as its start selects
    /// (`player_turn_start` 0x4CCA94 after the cover, whatever the facts read under it hold, E24
    /// M7 T8b: `Kingdom::turn_selection`); with `opening` the game's first turn played covered at 0
    /// ([`NextTurn::first`]: the live part's own kingdom and selection).
    fn hot_seat(
        &mut self,
        (names, owners): (&[String], &[u8]),
        mut turns: Vec<NextTurn>,
        raw: &RawMap,
        opening: bool,
    ) -> Result<(Vec<NextTurn>, Boxes, Vec<u8>), String> {
        let live = &self.live;
        let mut colours: Vec<u8> = live.heroes.iter().map(|h| h.owner).collect();
        colours.extend(owners);
        colours.push(live.viewer);
        colours.sort_unstable();
        colours.dedup();
        let humans: Vec<u8> = colours.iter().copied().take(names.len()).collect();
        if humans.len() != names.len() {
            return Err(format!(
                "{} names for the hot seat's {} colours with a hero",
                names.len(),
                humans.len()
            ));
        }
        let boxes = humans
            .iter()
            .zip(names)
            .map(|(&colour, name)| {
                // The name as the hand-over shows it (E24 M5 T8, F4, R4-9: a default `Player`
                // the colour's, as play's).
                let name = turn::seat_name(&self.assets.tables.texts, colour, Some(name));
                Ok((colour, self.hand_box(colour, &name)?))
            })
            .collect::<Result<Vec<_>, String>>()?;
        // Each turn a computer's (or one played as a computer's, kind 5's), and what each human's
        // cover tells of the turns before it.
        let computer: Vec<(u8, bool)> = turns
            .iter()
            .map(|n| {
                let player = n.turn.player;
                let kind_5 = matches!(n.turn.status, Status::Turn(_));
                (player, !humans.contains(&player) || kind_5)
            })
            .collect();
        let told = computers_told(&computer, self.live.viewer, (&colours, &humans));
        // The seat shown since the last human's cover (none: the live part's own view).
        let mut shown: Option<usize> = None;
        for ((next, (player, computer)), computers) in turns.iter_mut().zip(computer).zip(told) {
            if computer {
                // A computer's walks seen by the human shown (E24 M5 T6c: `seat-defend-*`'s,
                // another human's view than the live part's).
                if let Some(seat) = shown.and_then(|k| self.live.seats.get(k)) {
                    for walk in &mut next.walks {
                        seen_by(walk, &self.live.heroes, &seat.explored);
                    }
                }
                continue;
            }
            let at = next.turn.at;
            let live = &self.live;
            let seat = live
                .seats
                .iter()
                .position(|s| s.at == at && s.shown == player);
            let selection = seat.and_then(|k| live.seats.get(k)?.selection.clone());
            next.turn.kingdom.selected = next.turn.kingdom.turn_selection();
            if next.list.is_none() && player != live.viewer {
                next.list = Some(colour_heroes(live, &next.turn.kingdom, player));
            }
            let held = next.turn.kingdom.resources;
            let date = next.turn.kingdom.date;
            let mut events = self.timed_events(raw, player, date, held)?;
            let (boxes, stabled) = self.town_boxes(player, date, held, &events)?;
            events.extend(boxes);
            self.gained(next, &stabled);
            shown = seat.or(shown);
            next.cover = Some(Cover {
                seat,
                computers,
                selection,
                events,
                opening: false,
                replay: false,
            });
        }
        if opening {
            let (viewer, date) = (self.live.viewer, self.live.kingdom.date);
            let held = self.live.kingdom.resources;
            let mut events = self.timed_events(raw, viewer, date, held)?;
            // The opening's kingdom is the live part's own (its points as the map gives them).
            events.extend(self.town_boxes(viewer, date, held, &events)?.0);
            let cover = Cover {
                events,
                ..Cover::default()
            };
            turns.insert(0, self.opening(cover));
        }
        Ok((turns, boxes, humans))
    }

    /// The battles a hot seat's record's viewer defends (E24 M5 T6c, design §5.34) on the
    /// recording's computers' turns `turns`: each on the walk of the next turn of its attacker's
    /// colour with one, in order, with its cover's box (GENRLTXT 48 with the defender's hot-seat
    /// name, `names` by `humans`' order, and the word of what it attacks: a town's by the
    /// battle's tile, a hero's, else a garrison's; the defender's crest; framed in the highest
    /// human's colours, `viewing_player` 0x4CEA20 in a computer's turn as MCL-Q79 reads it), its
    /// winner, its defender's level-ups' dialogs and what its end changes (the heroes off the map
    /// by their tiles, the objects flagged by their anchors' indexes).
    ///
    /// # Errors
    /// A battle with no turn of its attacker's colour left to take it, or that the record does not
    /// end; a box or a level-up that does not lay out.
    fn defended(
        &mut self,
        turns: &mut [NextTurn],
        played: &Played,
        (names, humans): (&[String], &[u8]),
    ) -> Result<(), String> {
        let hover = self.hover()?;
        let at = |p: Pos| [i32::from(p.x), i32::from(p.y), i32::from(p.z)];
        let base = |p: Pos| hover.as_ref().and_then(|h| h.laid(at(p)));
        let viewer = self.live.viewer;
        let name = humans
            .iter()
            .position(|&c| c == viewer)
            .and_then(|k| names.get(k))
            .map(String::as_str);
        let framed = humans.iter().copied().max().unwrap_or(viewer);
        let mut next = 0;
        for battle in &played.defended {
            let k = (next..turns.len())
                .find(|&k| {
                    let t = &turns[k];
                    matches!(t.turn.status, Status::Turn(_))
                        && t.turn.player == battle.player
                        && !t.walks.is_empty()
                })
                .ok_or_else(|| {
                    format!(
                        "a battle colour {} begins: no computer's walk of its left in the recording",
                        battle.player
                    )
                })?;
            next = k + 1;
            let winner = battle
                .winner
                .ok_or("a battle the viewer defends: the record does not end it")?;
            let class = battle.tile.and_then(base).map(|b| b.class);
            let kind = match (class, battle.hero) {
                (Some(TOWN_CLASS), _) => turn::Attacked::Town,
                (_, Some(_)) => turn::Attacked::Hero,
                _ => turn::Attacked::Garrison,
            };
            let message = self.attack_box((viewer, name), kind, framed)?;
            let defend = Defend {
                told: Some(message),
                ..self.defend_told(battle, winner, played, &base)?
            };
            if let Some(walk) = turns[k].walks.last_mut() {
                walk.defends.push(defend);
            }
        }
        Ok(())
    }

    /// The battle `battle` the viewer defends, won by `winner`, as the record told it whole, without a
    /// box: its level-ups' dialogs, the heroes off the map and the objects flagged (by `base`, the
    /// mouse-over's tiles). A hidden one's boxes are the record's too (E24 M8 T6c,
    /// `crate::hidden::record`).
    ///
    /// # Errors
    /// A level-up that does not lay out.
    fn defend_told(
        &mut self,
        battle: &engine::Defended,
        winner: i32,
        played: &Played,
        base: &dyn Fn(Pos) -> Option<Tile>,
    ) -> Result<Defend, String> {
        let levels = battle
            .levels
            .iter()
            .filter_map(|&l| played.levels.get(l))
            .map(|l| self.record_level(l, false))
            .collect::<Result<Vec<_>, String>>()?;
        let flags = battle
            .flagged
            .iter()
            .filter_map(|&(anchor, colour)| base(anchor)?.object.map(|o| (o, colour)))
            .collect();
        Ok(Defend {
            battle: battle.started,
            winner,
            told: None,
            levels,
            lost: battle.lost.clone(),
            flags,
            moves: None,
            hidden: battle.hidden.then(Hidden::default),
            at: None,
        })
    }

    /// The battles a record's viewer defends in the others' turns (E24 L12, `MCL-STUB-16` lifted;
    /// design-last §9.124), each on its attacker's walk of the record's turns `turns` with its whole
    /// end: as play shows one human's (§9.23), no cover and no box, whoever attacks; what is attacked
    /// selected first where no step of the attacker's was in sight. One the record ends in is left out.
    ///
    /// # Errors
    /// A battle whose turn or walk the record does not list; a level-up that does not lay out.
    fn played_defends(&mut self, turns: &mut [NextTurn], played: &Played) -> Result<(), String> {
        let hover = self.hover()?;
        let at = |p: Pos| [i32::from(p.x), i32::from(p.y), i32::from(p.z)];
        let base = |p: Pos| hover.as_ref().and_then(|h| h.laid(at(p)));
        for battle in &played.defended {
            let Some(winner) = battle.winner else {
                continue;
            };
            let told = self.defend_told(battle, winner, played, &base)?;
            let walk = attacker_s(turns, battle)?;
            let attacked = battle.tile.filter(|_| walk.bare()).map(|at| Attacked {
                at,
                hero: battle.hero.is_some(),
            });
            walk.defends.push(Defend {
                moves: Some(battle.moves),
                at: attacked,
                ..told
            });
        }
        Ok(())
    }

    /// The cover's box of a computer's attack on `colour`'s human `name` (E24 M5 T6c, design §5.34;
    /// play's too since E24 L2): GENRLTXT 48 with the name and the word of what it attacks, `kind`,
    /// the human's crest, framed in `framed`'s colours.
    ///
    /// # Errors
    /// The box's pictures or its fonts not decoded.
    pub fn attack_box(
        &mut self,
        (colour, name): (u8, Option<&str>),
        kind: turn::Attacked,
        framed: u8,
    ) -> Result<Arc<MessageBox>, String> {
        let texts = &self.assets.tables.texts;
        let told = Told {
            text: turn::under_attack(texts, &turn::seat_name(texts, colour, name), kind),
            pictures: vec![(finds::CREST, i32::from(colour))],
        };
        self.told_as(&told, Style::Ok, framed)
    }

    /// The battles a server's view defends (E24 M8 T6b1, design-m8 §8.36, *provisional*: the
    /// server's computer attacking the waiting viewer) laid on the attackers' walks of the record's
    /// turns `turns` (by their tables' places) as [`Painter::defended`] lays a hot seat's, but
    /// each without its box (a
    /// network game shows none, design §5.34) and its end left to the host: the battle is open
    /// when its walk is told ([`live_defended`] lays its end out after it), so every reading of
    /// the record lays the same. One in a walk of no hero (E24 M8 T8a, `MCL-STUB-39` lifted: no step
    /// of its attacker's in sight) has the view go to what it attacks first ([`Defend::at`]).
    ///
    /// # Errors
    /// A battle whose turn or walk the record does not list.
    fn live_defends(turns: &mut [NextTurn], played: &Played) -> Result<(), String> {
        for battle in &played.defended {
            let walk = attacker_s(turns, battle)?;
            walk.defends.push(Defend {
                battle: battle.started,
                winner: -1,
                told: None,
                levels: Vec::new(),
                lost: Vec::new(),
                flags: Vec::new(),
                moves: Some(battle.moves),
                hidden: battle.hidden.then(Hidden::default),
                at: battle.tile.map(|at| Attacked {
                    at,
                    hero: battle.hero.is_some(),
                }),
            });
        }
        Ok(())
    }

    /// The game's start covered (E24 M5 T5, design §5.31: `adventure_manager_start` 0x406FD0): a
    /// first turn ([`NextTurn::first`]) of the live part's own player, kingdom and selection, its
    /// `cover` marked the opening.
    fn opening(&self, cover: Cover) -> NextTurn {
        let live = &self.live;
        let turn = Turn {
            at: 0,
            player: live.viewer,
            kingdom: live.kingdom.clone(),
            status: live
                .kingdom
                .status
                .clone()
                .unwrap_or(Status::Date(DateStatus { frame: 0 })),
            week: Calendar::Named(0),
            month: Calendar::Named(0),
            heroes: None,
            boats: None,
        };
        NextTurn {
            turn,
            message: None,
            heroes: Vec::new(),
            walks: Vec::new(),
            taken: Vec::new(),
            flags: Vec::new(),
            lost: Vec::new(),
            gone: Vec::new(),
            boats: Vec::new(),
            told: timeline::Sighted::default(),
            list: None,
            towns: None,
            first: true,
            open: false,
            cover: Some(Cover {
                opening: true,
                ..cover
            }),
            before: None,
            days: None,
            warning: None,
        }
    }

    /// The players' own names by their colours (E24 M8 T7e: a network game's), the chat's and the
    /// boxes' from now on ([`Painter::named`]); a colour without one keeps its own name.
    ///
    /// # Errors
    /// The boxes' fonts are not decoded.
    pub fn name_players(
        &mut self,
        start: &mut Start,
        names: BTreeMap<u8, String>,
    ) -> Result<(), String> {
        self.art.player_names.clone_from(&names);
        self.rename(&mut start.turns, names)
    }

    /// The names the later boxes tell (E24 M8 T8b), the days left's laid out already among
    /// `turns` too.
    fn rename(
        &mut self,
        turns: &mut [NextTurn],
        names: BTreeMap<u8, String>,
    ) -> Result<(), String> {
        self.names = names;
        for next in turns {
            if let Some((days, _)) = next.days {
                next.days = Some((days, self.days_box(days)?));
            }
        }
        Ok(())
    }

    /// A hot seat's view in play (E24 M5 T5, design §5.31, *provisional*): `seated`'s humans'
    /// cover's boxes and the clock ([`Start::seat`]); the view's first turn covered, the game's
    /// start made covered where the record does not wait ([`Painter::opening`]), a computer's
    /// turn since the human before told ([`Cover::computers`]). The turn starts once the cover's
    /// sound ends, at most 4 000 ms after its OK (`wait_for_sample` 0x59A4C0), as the window tells
    /// it (`Loop::cover_heard`): at once where it is not heard or the player's `wait_for_sounds` is
    /// off (E24 M6 T9, design-m6 §6.62, MCL-Q89). Since E24 M7 T6c4 (design-m7 §7.49,
    /// `MCL-STUB-8` narrowed to the first day) the cover takes the boxes of the map's timed
    /// events and the town events its turn's start fired ([`Painter::played_starts`]); a
    /// replay's cover none, its events the viewer's start's after the replay, uncovered. Since
    /// E24 M7 T8b (`MCL-STUB-8` lifted) the game's start's cover takes the first day's
    /// ([`Painter::opening_starts`], [`Start::opening`]), opened after the start's redraw
    /// (recorded: `seat-town-start`). A view whose record since holds another's turn first
    /// (another human's walks in its sight: MCL-Q97 (b), the user 2026-12-05; design §5.50,
    /// *provisional*) is covered before it ([`Cover::replay`]: the cover made of the live part as
    /// the game's start is, the viewer's box), that turn and the rest played after the wait, the
    /// viewer's start uncovered after them; a human's turn shown so has kind 5's value 0 (its sand
    /// and glass hidden, `status_other_turn_step` 0x4536F0's human branch). Since E24 L6 a view that
    /// opens on a computer's turn (one of an earlier colour, `MCL-QUIRK-126`) too: the humans of one
    /// screen see no map of another's before its cover ([`covered_first`]).
    ///
    /// # Errors
    /// A box that does not lay out.
    pub fn play_seat(&mut self, start: &mut Start, seated: &Seated) -> Result<(), String> {
        let boxes = seated
            .names
            .iter()
            .map(|(colour, name)| {
                let texts = &self.assets.tables.texts;
                let name = turn::seat_name(texts, *colour, name.as_deref());
                Ok((*colour, self.hand_box(*colour, &name)?))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let typed = seated.names.iter();
        let typed = typed.filter_map(|(colour, name)| Some((*colour, name.clone()?)));
        self.rename(&mut start.turns, typed.collect())?;
        start.seat = Some(HandOver {
            boxes,
            sample: None,
            timed: seated.timed,
            framed: seated.framed,
        });
        let cover = Cover {
            computers: seated.computers,
            ..Cover::default()
        };
        for next in &mut start.turns {
            if let Status::Turn(status) = &mut next.turn.status
                && seated.names.iter().any(|(c, _)| *c == next.turn.player)
            {
                status.value = 0;
            }
        }
        match start.turns.first_mut().filter(|n| n.first) {
            Some(first) if matches!(first.turn.status, Status::Turn(_)) => {
                first.first = false;
                // Its date the viewer's own turn's (E24 L2: the cover's bar and its date's window
                // show the day that began, `covered_view_new_week` 0x4CA8B6, design §5.31).
                let own = (start.turns.iter())
                    .rfind(|n| !matches!(n.turn.status, Status::Turn(_)))
                    .map(|n| n.turn.kingdom.date);
                let mut replay = self.opening(cover);
                replay.turn.kingdom.date = own.unwrap_or(replay.turn.kingdom.date);
                replay.cover = replay.cover.map(|c| Cover {
                    opening: false,
                    replay: true,
                    ..c
                });
                start.turns.insert(0, replay);
            }
            // The boxes its start fired over its cover (E24 M7 T6c4).
            Some(first) => {
                let events = over_cover(first);
                first.cover = Some(Cover { events, ..cover });
            }
            // The game's start: its first day's boxes its cover's, after the start's redraw
            // (E24 M7 T8b), the start's resources before them.
            None => {
                let events = core::mem::take(&mut start.opening);
                let mut opening = self.opening(Cover { events, ..cover });
                opening.turn.kingdom.resources = start.kingdom.resources;
                start.turns.insert(0, opening);
            }
        }
        Ok(())
    }

    /// A hot seat's cover's box for `colour`'s human `name` (E24 M5 T5, design §5.31:
    /// `message_box` 0x4F6570 of style 1 at 0x4CA98F): GENRLTXT 14 with the name, the crest
    /// (type 10, the colour's frame captioned with the colour's name), framed in its colours.
    fn hand_box(&mut self, colour: u8, name: &str) -> Result<Arc<MessageBox>, String> {
        let texts = &self.assets.tables.texts;
        let told = Told {
            text: turn::hand_over(texts, name),
            pictures: vec![(finds::CREST, i32::from(colour))],
        };
        let pictures = self.pictures(&told)?;
        let assets = self.assets;
        Ok(Arc::new(message::told(
            &assets.layout.message,
            self.fonts()?,
            &told.text,
            Style::Ok,
            &pictures,
            (colour, assets.bugs),
        )))
    }

    /// A timed turn's clock of `limit` ms (E24 M5 T5 part five, design §5.32, *provisional*): the
    /// expiry's box of each of `humans` framed in its colours (E24 M5 T8, F4, R4-9: a recording's
    /// every human's, play's its viewer's), the warning's sound's length `sample` (none: none
    /// played); not running at 0, the tick's next call at 0, no chat, the loop's own expiry
    /// (play's host sets its own: [`TurnClock::hosted`]).
    ///
    /// # Errors
    /// The box's fonts not decoded.
    pub fn turn_clock(
        &mut self,
        limit: u32,
        sample: Option<u32>,
        humans: &[u8],
    ) -> Result<TurnClock, String> {
        let expired = humans
            .iter()
            .map(|&colour| Ok((colour, self.expiry_box(colour)?)))
            .collect::<Result<Vec<_>, String>>()?;
        Ok(TurnClock {
            limit,
            running: false,
            tick: 0,
            left: None,
            sample,
            expired,
            hosted: false,
            expiries: Vec::new(),
            lefts: Vec::new(),
            ran: Vec::new(),
            holds: Vec::new(),
        })
    }

    /// The expiry's box (E24 M5 T5 part five, design §5.32: `message_box_call` 0x4F6530 at
    /// 0x408811): GENRLTXT 202, style 1, no picture, framed in `colour`'s colours.
    fn expiry_box(&mut self, colour: u8) -> Result<Arc<MessageBox>, String> {
        let text = clock::expired(&self.assets.tables.texts);
        let assets = self.assets;
        Ok(Arc::new(message::told(
            &assets.layout.message,
            self.fonts()?,
            &text,
            Style::Ok,
            &[],
            (colour, assets.bugs),
        )))
    }

    /// The map's timed events `colour`'s human gets at its start on `date` (E24 M5 T5, MCL-Q71:
    /// `map_timed_events` 0x4CD910, *provisional*: those for its colour and humans whose first
    /// day or one of its repeats is the date), each its box ([`event_told`]) framed in the
    /// colour's colours, with the change it makes to what the player holds then, `held` before the
    /// first (`apply_timed_event` 0x4CD710: each amount added, held at 0; MCL-Q86, E24 L12).
    fn timed_events(
        &mut self,
        raw: &RawMap,
        colour: u8,
        date: h3_map_view::live::Date,
        mut held: [i32; 7],
    ) -> Result<Events, String> {
        let day = u32::from(date.month.saturating_sub(1)) * 28
            + u32::from(date.week.saturating_sub(1)) * 7
            + u32::from(date.day.saturating_sub(1));
        let mut out = Vec::new();
        for event in &raw.events {
            let first = u32::from(event.first_day);
            let interval = u32::from(event.interval);
            let due =
                day == first || (interval > 0 && day > first && (day - first) % interval == 0);
            if !due || event.players >> (colour % 8) & 1 == 0 || !event.human {
                continue;
            }
            let text = decode_windows_1252(event.message.as_bytes());
            let change = town_events::change_made(held, event.resources);
            for (have, made) in held.iter_mut().zip(change) {
                *have = have.saturating_add(made);
            }
            if let Some(told) = event_told(&text, change) {
                let pictures = self.pictures(&told)?;
                let assets = self.assets;
                let message = Arc::new(message::pictures(
                    &assets.layout.message,
                    self.fonts()?,
                    &told.text,
                    &pictures,
                    (colour, assets.bugs),
                ));
                out.push((message, change));
            }
        }
        Ok(out)
    }

    /// The town events' boxes `colour`'s human sees at its start on `date` after the map's timed
    /// events `timed` (E24 M7 T6c3, design-m7 §7.45, §7.47: `town_timed_events` 0x4CDA10), its
    /// resources `held` before them: each [`EventTowns::fire`]'s box framed in the colour's
    /// colours, with the resources it adds as it opens; the towns' names the mouse-over's facts'
    /// (the map's own where it gives one). Since E24 M7 T6c3b (design-m7 §7.48) a building's
    /// visits' boxes before its box: the colour's hero on the town's entrance (its visitor, by the
    /// live part's heroes; *provisional*: no garrison hero read, the hero's marks not), each box
    /// one hero takes from it ([`visit::of_building`]); with the live part's heroes that took the
    /// Stables (their indexes) and the points each gains.
    fn town_boxes(
        &mut self,
        colour: u8,
        date: h3_map_view::live::Date,
        mut held: [i32; 7],
        timed: &Events,
    ) -> Result<(Events, Vec<(usize, u32)>), String> {
        let Some(mut of) = self.town_events.take() else {
            return Ok((Vec::new(), Vec::new()));
        };
        for (_, resources) in timed {
            for (have, add) in held.iter_mut().zip(resources) {
                *have = have.saturating_add(*add);
            }
        }
        let day = u32::from(date.month.saturating_sub(1)) * 28
            + u32::from(date.week.saturating_sub(1)) * 7
            + u32::from(date.day);
        let mut facts = self.live.hover.clone();
        if let Some(facts) = &mut facts {
            facts.name_towns(&self.art.town_names);
        }
        let texts = &self.assets.tables.texts;
        let live = &self.live;
        let owner = |k: usize| live.objects.get(k).and_then(|o| o.owner);
        let name = |order: usize| {
            let named = facts.as_ref().and_then(|f| f.towns.get(order));
            named.map_or_else(String::new, |(name, _)| match name {
                h3_map_view::live::TownName::Record(r) => {
                    texts.text(&status::town_key(*r), &Args::new())
                }
                h3_map_view::live::TownName::Own(own) => own.clone(),
            })
        };
        let (art, heroes) = (&self.art, &live.heroes);
        let visitor = |o: usize| {
            let (x, y) = objects::entrance(art, o)?;
            let z = art.objects.get(o)?.anchor.z;
            heroes.iter().position(|h| {
                h.owner == colour && [i32::from(h.at.x), i32::from(h.at.y)] == [x, y] && h.at.z == z
            })
        };
        let stabled = RefCell::new(Vec::new());
        let visits = |o: usize, one: &[visit::Visited]| -> Vec<visit::Visited> {
            let Some(hero) = visitor(o) else {
                return Vec::new();
            };
            if one.contains(&visit::Visited::Stables) {
                stabled.borrow_mut().push(hero);
            }
            one.to_vec()
        };
        let start = town_events::Start {
            colour,
            day,
            owner: &owner,
            name: &name,
            visits: &visits,
        };
        let told = of
            .towns
            .fire(&of.rules, &of.creatures, &start, &mut held, texts);
        // The Stables' points each hero that took them gains (TWN-STB-001).
        let points = visit::stables_points(&of.rules).unwrap_or(0);
        let stabled: Vec<(usize, u32)> = (stabled.into_inner().into_iter())
            .map(|hero| (hero, points))
            .collect();
        self.town_events = Some(of);
        Ok((self.event_boxes(colour, told)?, stabled))
    }

    /// The boxes of play's turns' starts (E24 M7 T6c4, design-m7 §7.49, *provisional*): each of
    /// `turns` whose start `fired` names (by its place among the record's turn tables:
    /// `engine::Played::fired`) opens the boxes of the map's timed events and the town events it
    /// fired before its start's redraw ([`Before::events`]: over the window of the player whose
    /// turn began last before it, `before` by the same places, [`Before::last`]; a hot seat's cover
    /// takes them, [`Painter::play_seat`]), framed in the viewer's colours, each adding the change
    /// its event made as it opens. The record's turn holds the resources after them, so less what
    /// they add. Laid out as a recording's ([`Painter::single_starts`]): a timed event's boxes as
    /// [`Painter::timed_events`]' (from the change made, MCL-Q86's floor, not the resources asked),
    /// a town event's as
    /// [`town_events::of_fired`]'.
    ///
    /// # Errors
    /// A box that does not lay out.
    pub fn played_starts(
        &mut self,
        turns: &mut [NextTurn],
        fired: &[(usize, Vec<Fired>)],
        before: &[(usize, TurnStatus)],
    ) -> Result<(), String> {
        for (place, fired) in fired {
            let events = self.fired_boxes(fired)?;
            let Some(next) = turns.get_mut(*place).filter(|_| !events.is_empty()) else {
                continue;
            };
            less_added(&mut next.turn.kingdom.resources, &events);
            next.before = Some(Before {
                last: last_of(before, *place),
                events,
                opening: self.first_day == Some(*place),
                ..Before::default()
            });
        }
        before.clone_into(&mut self.lasts);
        self.start_asked(turns)
    }

    /// Whether a combination the viewer's starting bonus completed is still to be asked about
    /// ([`Painter::asks_start`]): `whole`, or none, for the turns laid out from here on.
    pub(crate) const fn start_asks(&mut self, whole: Option<u32>) {
        self.asks = whole;
    }

    /// The combination `whole` the viewer's starting bonus completed asked about first thing in the
    /// viewer's first turn (E24 M6, design-m6 §6.70; MCL-Q265, the user 2026-12-23: over the loading
    /// screen it is a slip of the original's), before the day's other boxes and where they open: over
    /// the map of a view that begins in that turn ([`Start::opening`], a hot seat's cover's by
    /// [`Painter::play_seat`]), else before that turn's start's redraw ([`Before::events`]; a view
    /// that `waits` for it: once it is told).
    ///
    /// # Errors
    /// The box does not lay out.
    pub(crate) fn asks_start(
        &mut self,
        start: &mut Start,
        (whole, waits): (u32, bool),
    ) -> Result<(), String> {
        self.start_asks(Some(whole));
        if waits || start.turns.first().is_some_and(|n| n.first) {
            return self.start_asked(&mut start.turns);
        }
        let asked = self.assembly_question(whole, None)?.asked;
        start.opening.insert(0, (asked, [0; 7]));
        Ok(())
    }

    /// The question of [`Painter::start_asks`] put before the other boxes of the viewer's first turn
    /// among `turns`, if it is there, over the same window as theirs ([`Before::last`]).
    fn start_asked(&mut self, turns: &mut [NextTurn]) -> Result<(), String> {
        let own = |(_, n): &(usize, &mut NextTurn)| !matches!(n.turn.status, Status::Turn(_));
        if let (Some(whole), Some((k, next))) = (self.asks, turns.iter_mut().enumerate().find(own))
        {
            let asked = self.assembly_question(whole, None)?.asked;
            let last = last_of(&self.lasts, k);
            let opening = self.first_day == Some(k);
            let before = next.before.get_or_insert_with(|| Before {
                last,
                opening,
                ..Before::default()
            });
            before.events.insert(0, (asked, [0; 7]));
        }
        Ok(())
    }

    /// The days left to take a town the viewer is told at its turns' starts (E24 M8 T8b, design-m8
    /// §8.50: the record's `DaysLeft`, ArrayTxt 128 and 129; `left` by the turns' places), each a
    /// box its turn's start opens ([`NextTurn::days`]).
    ///
    /// # Errors
    /// The boxes' fonts are not decoded.
    pub fn played_days(
        &mut self,
        turns: &mut [NextTurn],
        left: &[(usize, u8)],
    ) -> Result<(), String> {
        for &(place, days) in left {
            if let Some(next) = turns.get_mut(place) {
                next.days = Some((days, self.days_box(days)?));
            }
        }
        Ok(())
    }

    /// The last town's warnings a record told the viewer (E24 L12, `lost` as `engine::Played::lost` has
    /// it), each before the turn table it came before ([`NextTurn::warning`]).
    ///
    /// # Errors
    /// The box's fonts are not decoded.
    fn played_lost(
        &mut self,
        turns: &mut [NextTurn],
        lost: &[(usize, usize)],
    ) -> Result<(), String> {
        for &(place, walks) in lost {
            if let Some(next) = turns.get_mut(place) {
                next.warning = Some((walks, self.town()?.lost));
            }
        }
        Ok(())
    }

    /// The box of `days` left to take a town, the viewer named as the machine knows it.
    fn days_box(&mut self, days: u8) -> Result<Arc<MessageBox>, String> {
        let texts = &self.assets.tables.texts;
        let (viewer, days) = (self.live.viewer, i32::from(days));
        let told = match self.names.get(&viewer) {
            Some(name) => {
                let name = turn::seat_name(texts, viewer, Some(name));
                finds::days_named(texts, (viewer, &name), days)
            }
            None => finds::days_left(texts, viewer, days, self.assets.bugs == Bugs::Original),
        };
        self.told(&told)
    }

    /// The box `told` in an OK box framed in the viewer's colours (E24 M8 T8b: an elimination's,
    /// the end's), as a find's.
    ///
    /// # Errors
    /// The box's fonts are not decoded, or a picture does not read.
    pub(crate) fn told_box(&mut self, told: &Told) -> Result<Arc<MessageBox>, String> {
        self.told(told)
    }

    /// As [`Self::told_box`], a question with OK and Cancel (`crate::window`'s `parting`).
    ///
    /// # Errors
    /// As [`Self::told_box`].
    pub(crate) fn asked_box(&mut self, told: &Told) -> Result<Arc<MessageBox>, String> {
        self.told_in(told, Style::OkCancel)
    }

    /// What another player's machine or a computer told ([`ending::Notice`]) laid out by its own call
    /// (E24 L5b, design-last §9.117): a gift's and a request's up to eight pictures.
    ///
    /// # Errors
    /// As [`Self::told_box`].
    pub(crate) fn notice_box(
        &mut self,
        notice: &ending::Notice,
    ) -> Result<Arc<MessageBox>, String> {
        if notice.listed {
            self.pictured(&notice.told)
        } else {
            self.told(&notice.told)
        }
    }

    /// The name of the player of the colour `colour` in a box (E24 M8 T8b): a hot seat's typed
    /// one, else the colour's own.
    pub(crate) fn named(&self, colour: u8) -> String {
        let own = self.names.get(&colour).map(String::as_str);
        turn::seat_name(&self.assets.tables.texts, colour, own)
    }

    /// The game's first day's boxes in play (E24 M7 T8b, `MCL-STUB-8` lifted; design-m7 §7.49):
    /// those of the map's timed events and the town events the game's start fired for the
    /// viewer (`fired`, `engine::Played::opening_fired`: the record's `GameStartEvents`), laid
    /// out as a later start's ([`Painter::played_starts`]) and opened after the start's redraw
    /// (`game_main` 0x4EFE70, 0x4EFE7B after the first `newday.wav`): [`Start::opening`], a single
    /// game's at 0 (*provisional*: no recording of one), a hot seat's moved onto its opening's
    /// cover by [`Painter::play_seat`] (recorded: `seat-town-start`, the boxes after the cover's
    /// wait and the start's redraw). The snapshot holds the treasury after them (told, not
    /// folded), so `start`'s kingdom less what they add, each adding its own as it opens.
    ///
    /// # Errors
    /// A box that does not lay out.
    pub fn opening_starts(&mut self, start: &mut Start, fired: &[Fired]) -> Result<(), String> {
        let events = self.fired_boxes(fired)?;
        less_added(&mut start.kingdom.resources, &events);
        start.opening = events;
        Ok(())
    }

    /// The boxes of the events a turn's start fired (`fired`, E24 M7 T6c4): a timed event's as
    /// [`Painter::timed_events`]' (from the change made, MCL-Q86's floor, not the resources
    /// asked), a town event's as [`town_events::of_fired`]', framed in the viewer's colours.
    ///
    /// # Errors
    /// A box that does not lay out.
    fn fired_boxes(&mut self, fired: &[Fired]) -> Result<Events, String> {
        let texts = &self.assets.tables.texts;
        let mut boxes = Vec::new();
        for one in fired {
            match one {
                Fired::Timed { text, change } => boxes.extend(
                    (event_told(text, *change).into_iter())
                        .map(|told| town_events::EventBox::own(told, *change)),
                ),
                Fired::Town(town) => boxes.extend(town_events::of_fired(town, texts)),
            }
        }
        self.event_boxes(self.live.viewer, boxes)
    }

    /// The turn start's boxes `told` laid out for `colour`'s human (E24 M7 T6c3), each with the
    /// resources it adds as it opens.
    ///
    /// # Errors
    /// A box that does not lay out.
    fn event_boxes(
        &mut self,
        colour: u8,
        told: Vec<town_events::EventBox>,
    ) -> Result<Events, String> {
        let mut out = Vec::with_capacity(told.len());
        for shown in told {
            let pictures = self.pictures(&shown.told)?;
            let assets = self.assets;
            let (layout, fonts) = (&assets.layout.message, self.fonts()?);
            let (text, framed) = (&shown.told.text, (colour, assets.bugs));
            // A visit's box is `message_box`'s (E24 M7 T6c3b: its text at x 20 in the original's
            // profile), the events' own `message_box_pictures`'.
            let message = Arc::new(if shown.visit {
                message::told(layout, fonts, text, Style::Ok, &pictures, framed)
            } else {
                message::pictures(layout, fonts, text, &pictures, framed)
            });
            if shown.learns && !self.learning.contains(&message) {
                self.learning.push(Arc::clone(&message));
            }
            out.push((message, shown.resources));
        }
        Ok(out)
    }

    /// The boxes laid out since asked last that tell experience, a level-up after each
    /// ([`h3_map_view::reach::Hosted::learning`]).
    pub(crate) fn learning(&mut self) -> Vec<Arc<MessageBox>> {
        core::mem::take(&mut self.learning)
    }

    /// The pictures of `told` (`finds::picture`: each DEF decoded for its size, its caption in
    /// the small font decoded too; E24 M4 T2a2).
    fn pictures(&mut self, told: &Told) -> Result<Vec<Picture>, String> {
        let assets = self.assets;
        let layout = &assets.layout.message;
        let (art, texts) = (&assets.tables.map.finds, &assets.tables.texts);
        let shown = told
            .pictures
            .iter()
            .map(|&(kind, subtype)| {
                finds::picture(art, texts, kind, subtype)
                    .ok_or_else(|| format!("a picture of type {kind}: not built"))
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.add(
            shown
                .iter()
                .map(|p| p.def.to_ascii_uppercase())
                .chain([layout.caption_font.to_ascii_uppercase()]),
        )?;
        let pictures = shown
            .into_iter()
            .map(|p| {
                let sprite = self
                    .batch
                    .sprite(&p.def)
                    .ok_or_else(|| format!("{}: not decoded", p.def))?;
                let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
                Ok(Picture {
                    size: [side(sprite.def.width), side(sprite.def.height)],
                    def: p.def,
                    frame: p.frame,
                    caption: p.caption,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(pictures)
    }

    /// The message box's text font and caption font, decoded.
    fn fonts(&self) -> Result<(&Font, &Font), String> {
        let layout = &self.assets.layout.message;
        let font = |name: &str| {
            self.batch
                .font(name)
                .ok_or_else(|| format!("{name}: not decoded"))
        };
        Ok((font(&layout.font)?, font(&layout.caption_font)?))
    }

    /// A box of a find or of a turn without a town (E24 M4 T2a2, design §5.3): `told`'s text and
    /// pictures in an OK box of `message_box` 0x4F6570 (`message::told`), framed in the viewer's
    /// colours.
    fn told(&mut self, told: &Told) -> Result<Arc<MessageBox>, String> {
        self.told_in(told, Style::Ok)
    }

    /// The host's `text` in an OK box (style 1) framed in the viewer's colours, with no picture
    /// (E27 M5 T7, decision 116, B2: Save's GENRLTXT 351 after its screen's close, as
    /// `game_save_dialog` 0x41835A shows it), as a find's box is laid out.
    ///
    /// # Errors
    /// The box's fonts are not decoded.
    pub(crate) fn plain(&mut self, text: &str) -> Result<Arc<MessageBox>, String> {
        self.told(&Told {
            text: text.to_owned(),
            pictures: Vec::new(),
        })
    }

    /// The questions of N and L on the map (E24 L11: [`turn::leaves`]), style 2 (OK and Cancel) framed
    /// in the viewer's colours.
    ///
    /// # Errors
    /// The box's fonts are not decoded.
    pub(crate) fn leaves(&mut self) -> Result<[Arc<MessageBox>; 2], String> {
        let [new, load] = turn::leaves(&self.assets.tables.texts).map(|text| Told {
            text,
            pictures: Vec::new(),
        });
        Ok([
            self.told_in(&new, Style::OkCancel)?,
            self.told_in(&load, Style::OkCancel)?,
        ])
    }

    /// A right press's `text` in a box of style 4 framed in the viewer's colours, centred (E24 L3).
    ///
    /// # Errors
    /// The box's fonts are not decoded.
    pub(crate) fn held(&mut self, text: &str) -> Result<Arc<MessageBox>, String> {
        let told = Told {
            text: text.to_owned(),
            pictures: Vec::new(),
        };
        self.told_in(&told, Style::Popup)
    }

    /// A hidden battle's question `text` over the map (E24 M8 T6c, design-m8 §8.39: Auto Combat's
    /// GENRLTXT 414, or the offer's 130 with the gold's picture of its `price`), style 2 (OK and
    /// Cancel) framed in `framed`'s colours (none: the viewer's; E24 L2, R-l2-4: the highest human's
    /// in a hot seat's computer's turn), as a find's question is laid out.
    ///
    /// # Errors
    /// The box's fonts or the gold's DEF are not decoded.
    pub(crate) fn hidden_question(
        &mut self,
        text: &str,
        price: Option<u32>,
        framed: Option<u8>,
    ) -> Result<Arc<MessageBox>, String> {
        let gold = |price: u32| (6, i32::try_from(price).unwrap_or(i32::MAX));
        let told = Told {
            text: text.to_owned(),
            pictures: price.map(gold).into_iter().collect(),
        };
        self.told_as(&told, Style::OkCancel, framed.unwrap_or(self.live.viewer))
    }

    /// The question of combination `whole`'s assembly after a gain (E24 M6 T6h, design-m6 §6.48:
    /// GENRLTXT 733 with its picture, `h3_map_view::hero::assembly`, style 2, centred), its
    /// answers play's (`hosted`, its place among its visit's questions) or none built.
    ///
    /// # Errors
    /// The box's fonts or the artifacts' DEF are not decoded.
    pub(crate) fn assembly_question(
        &mut self,
        whole: u32,
        hosted: Option<u8>,
    ) -> Result<Question, String> {
        let said = h3_map_view::hero::assembly(&self.assets.tables.texts, whole);
        let told = Told {
            text: said.text,
            pictures: said.picture.into_iter().collect(),
        };
        Ok(Question {
            asked: self.told_in(&told, Style::OkCancel)?,
            chooses: false,
            yes: None,
            no: None,
            attacker: None,
            second: None,
            hosted,
            window: false,
            shipyard: None,
        })
    }

    /// The gains `asked` of what shows the boxes `boxes` in their gifts' order, each with the count of
    /// them shown before its question (`gained::places`; `granted`: Pandora's rewards', an event's).
    pub(crate) fn gifts(
        &self,
        boxes: &[(Arc<MessageBox>, Gain)],
        granted: bool,
        asked: Vec<gained::Completed>,
    ) -> Vec<(usize, gained::Completed)> {
        let def = &self.assets.tables.map.finds.artifacts;
        gained::places(boxes.iter().map(|(b, _)| &**b), def, granted, asked)
    }

    /// Whether `found` is Pandora's Box's visit, whose rewards' artifacts are given each before
    /// the box that shows it (`grant_rewards` 0x49FA90, design-m6 §6.48).
    pub(crate) fn grants(&self, found: &Found) -> bool {
        (found.blocks.and_then(|o| self.art.objects.get(o)))
            .and_then(|object| self.art.templates.get(object.template))
            .is_some_and(|template| template.class == PANDORA_CLASS)
    }

    /// A record's gains' questions (`Played::gains`, E24 M6 T6h, design-m6 §6.48) posed in its
    /// visits' `finds`, each with the record's answer alone (another refused), a visit's in their
    /// gifts' order; an answer's its first answer's (*provisional*).
    fn record_gains(&mut self, finds: &mut [Found], played: &Played) -> Result<(), String> {
        for gains in played
            .gains
            .chunk_by(|a, b| (a.visit, a.answer) == (b.visit, b.answer))
        {
            let Some(first) = gains.first() else {
                continue;
            };
            let walk = played.visits.get(first.visit).map(|v| v.walk);
            let Some(found) = finds.iter_mut().find(|f| f.walk == walk) else {
                continue;
            };
            let granted = self.grants(found);
            let asked = gains.iter().map(|g| g.completed.clone()).collect();
            let yes = |gain: &gained::Completed| {
                (gains.iter()).any(|g| g.yes && g.completed.whole == gain.whole)
            };
            // The first of a visit without a question of its own stands in the find, the next in
            // what it left.
            let alone = first.answer.is_none() && found.ask.is_none();
            let places = match (&mut found.ask, first.answer) {
                // An event's rewards as Pandora's (E24 L4, `grant_rewards` 0x49FA90 at 0x4A0FAA).
                _ if alone && found.event => self.gifts(&found.first, true, asked),
                _ if alone => self.gifts(&[], false, asked),
                (Some(question), Some(0)) => match gained::own(question) {
                    Some(answer) => self.gifts(&answer.boxes, granted, asked),
                    None => continue,
                },
                _ => continue,
            };
            let mut from = 0;
            for (nth, (at, gain)) in places.into_iter().enumerate() {
                let mut question = self.assembly_question(gain.whole, None)?;
                let yes = yes(&gain);
                let ask = |rest: Answer| {
                    let own = if yes {
                        &mut question.yes
                    } else {
                        &mut question.no
                    };
                    *own = Some(rest);
                    question
                };
                if alone && nth == 0 {
                    if found.event {
                        gained::pose_event(found, at, ask);
                    } else {
                        gained::pose_find(found, ask);
                    }
                    from = at;
                    continue;
                }
                let left = (found.ask.as_mut())
                    .and_then(gained::own)
                    .and_then(|answer| gained::rest_after(answer, nth - usize::from(alone)));
                if let Some(answer) = left {
                    gained::pose(answer, at - from, ask);
                }
                from = at;
            }
        }
        Ok(())
    }

    /// The pictures, DEFs and fonts of `dialog`'s items decoded (E24 M8 T6c: a hidden battle's
    /// result window over the map, laid out by the battle client's rules).
    ///
    /// # Errors
    /// A file is in no archive or does not decode.
    pub(crate) fn decode_dialog(&mut self, dialog: &MessageBox) -> Result<(), String> {
        let names: Vec<String> = (dialog.dialog.items.iter())
            .filter_map(|item| match item {
                Item::Picture(p) => Some(p.picture.clone()),
                Item::Def(d) => d.def.clone(),
                Item::Button(b) => Some(b.def.clone()),
                Item::Label(l) => Some(l.font.clone()),
                _ => None,
            })
            .filter(|n| !n.is_empty())
            .map(|n| n.to_ascii_uppercase())
            .collect();
        self.add(names)
    }

    /// The clip's file `name` opened from its `bytes` for a result window over the map (E24 M8,
    /// design-m8 §8.54): its timing, its frames decoded as they show.
    ///
    /// # Errors
    /// The bytes do not read, or are no clip the viewer decodes.
    pub(crate) fn open_clip(
        &mut self,
        name: &str,
        bytes: impl FnOnce() -> Result<Vec<u8>, String>,
    ) -> Result<h3_view::clip::Timing, String> {
        self.clips.open(name, bytes, self.assets.bugs)
    }

    /// The viewer's colour (E24 M8 T6c: a hidden battle's result window's frame).
    pub(crate) const fn viewer(&self) -> u8 {
        self.live.viewer
    }

    /// The assets it draws with (E24 M8 T6c: a hidden battle's texts).
    pub(crate) const fn assets(&self) -> &'a Assets<'a> {
        self.assets
    }

    /// The box of a network game's wait for another player's level-up (E24 M8 T6b3, design-m8
    /// §8.38, *provisional*: no recording; read): `network_wait_run` 0x556BA0's text (GENRLTXT
    /// 472) over the battle DEF `def`'s group 0 ([`message::wait::layout`], shared since E24 M8
    /// T7d), its frame in the viewer's colours. Its DEF and font decoded.
    ///
    /// # Errors
    /// A file is not found or does not decode; the DEF has no group 0.
    pub(crate) fn wait_box(&mut self, def: &str) -> Result<timeline::WaitBox, String> {
        let assets = self.assets;
        let layout = &assets.layout.message;
        let names = [&layout.background, &layout.frame, &layout.font, def];
        self.add(names.map(|n| n.to_ascii_uppercase()))?;
        let text = assets.tables.texts.text("map.wait.level-up", &Args::new());
        let font = self
            .batch
            .font(&layout.font.to_ascii_uppercase())
            .ok_or("the wait's font is not decoded")?;
        let sprite = self
            .batch
            .sprite(&def.to_ascii_uppercase())
            .ok_or_else(|| format!("{def}: not decoded"))?;
        let look = (self.live.viewer, assets.bugs);
        let wait = message::wait::layout(layout, font, &text, (def, sprite), look)
            .ok_or_else(|| format!("{def}: no group 0"))?;
        Ok(timeline::WaitBox {
            dialog: Arc::new(wait.message),
            creature: message::wait::CREATURE,
            frames: wait.frames,
        })
    }

    /// `told` in a box of `style` (E24 M4 T2b2: a question's OK and Cancel), in the viewer's colours.
    fn told_in(&mut self, told: &Told, style: Style) -> Result<Arc<MessageBox>, String> {
        self.told_as(told, style, self.live.viewer)
    }

    /// `told` in a box of `style` framed in `framed`'s colours.
    fn told_as(
        &mut self,
        told: &Told,
        style: Style,
        framed: u8,
    ) -> Result<Arc<MessageBox>, String> {
        let pictures = self.pictures(told)?;
        let assets = self.assets;
        Ok(Arc::new(message::told(
            &assets.layout.message,
            self.fonts()?,
            &told.text,
            style,
            &pictures,
            (framed, assets.bugs),
        )))
    }

    /// An event's box (E24 M4 T2a2 part B, design §5.3): `told`'s text and up to eight pictures
    /// in a box of `message_box_pictures` 0x4F7690 (`message::pictures`).
    pub(crate) fn pictured(&mut self, told: &Told) -> Result<Arc<MessageBox>, String> {
        let pictures = self.pictures(told)?;
        let assets = self.assets;
        Ok(Arc::new(message::pictures(
            &assets.layout.message,
            self.fonts()?,
            &told.text,
            &pictures,
            (self.live.viewer, assets.bugs),
        )))
    }

    /// The live part's casts' boxes (E24 M6 T5d1, design-m6 §6.23): each `told` record's text
    /// (`casts::CastBox::text`, the selected hero's name in 334 and 337) in an OK box with no
    /// picture, framed in the viewer's colours; none for a cast that told none or another record.
    fn cast_boxes(&mut self) -> Result<Vec<Option<Arc<MessageBox>>>, String> {
        let hero = self.hero_name();
        let casts = self.live.casts.clone();
        casts
            .iter()
            .map(|cast| {
                cast.told
                    .and_then(h3_map_view::casts::CastBox::of_record)
                    .map(|shown| self.plain(&shown.text(&self.assets.tables.texts, &hero)))
                    .transpose()
            })
            .collect()
    }

    /// What the tile `of` tells (E24 L3): its land's special ground and terrain and whether it can be
    /// `diggable`, or its object's hint by `hint`, a town's, a garrison's and a monster's name alone,
    /// with the kinds of its `guards`.
    pub(crate) fn tile_text(
        &self,
        of: &TileOf,
        diggable: bool,
        guards: Vec<(u32, u32)>,
        hint: impl FnOnce(&Tile, [i32; 3]) -> Hint,
    ) -> TileText {
        let (tile, at) = match of {
            TileOf::Unexplored => return TileText::Unexplored,
            TileOf::Tile(tile, at) => (tile, *at),
        };
        match tile.class {
            0 | 3 | 26 | 36 => {
                let side = self.art.size;
                let [x, y, z] = at.map(|v| usize::try_from(v).unwrap_or(usize::MAX));
                let place = z.saturating_mul(side).saturating_add(y);
                let place = place.saturating_mul(side).saturating_add(x);
                TileText::Land {
                    ground: tile.ground,
                    terrain: self.art.tiles.get(place).map_or(0, |t| t.terrain.code),
                    diggable,
                }
            }
            class @ (hover::MONSTER | hover::GARRISON | TOWN_CLASS) => TileText::Object {
                hint: Hint::Object(class),
                guards: Vec::new(),
            },
            _ => TileText::Object {
                hint: hint(tile, at),
                guards,
            },
        }
    }

    /// A tile's popup `told` laid out at `stand` (E24 L3), the heroes' own names `names` or, without
    /// them, the map's as the painter holds them.
    pub(crate) fn popup_tile(
        &mut self,
        names: Option<&BTreeMap<u8, String>>,
        told: &TileText,
        stand: Stand,
    ) -> Result<MessageBox, String> {
        let names = names.unwrap_or(&self.art.hero_names);
        let text = popup::text::tile(names, &self.assets.tables.texts, told);
        let laid = self.held(&text)?;
        Ok(popup::text::tile_at((*laid).clone(), stand))
    }

    /// A panel's item's help `help` laid out (E24 L3).
    pub(crate) fn popup_help(&mut self, help: Help) -> Result<MessageBox, String> {
        let text = popup::text::help(&self.assets.tables.texts, help);
        let laid = self.held(&text)?;
        Ok(popup::text::help_at((*laid).clone(), help))
    }

    /// What a right press on a box's picture of `kind` and `subtype` tells; none for one that tells
    /// nothing.
    pub(crate) fn picture_text(&self, kind: u32, subtype: i32) -> Option<String> {
        let told = popup::pictures::told(&self.assets.tables.texts, kind, subtype);
        told.map(|told| told.text)
    }

    /// A box's picture's text laid out, its type `kind` and `subtype` (E24 L3).
    pub(crate) fn popup_picture(&mut self, kind: u32, subtype: i32) -> Result<MessageBox, String> {
        let told = popup::pictures::told(&self.assets.tables.texts, kind, subtype)
            .ok_or_else(|| format!("a picture of type {kind} tells nothing"))?;
        let laid = self.told_in(&told, Style::Popup)?;
        Ok((*laid).clone())
    }

    /// The live part's popups laid out (E24 M6 T9, design-m6 §6.58; E24 L3): each `[[popup]]`
    /// table's monster's box, hero's, town's or garrison's quick view or text, where the loop of
    /// `start` puts what its press asks (`Loop::popup_of`, the view as at 0).
    ///
    /// # Errors
    /// A box's fonts are not decoded, or the loop's start is refused.
    fn popups(&mut self, start: &Start) -> Result<Vec<Popup>, String> {
        let told = self.live.popups.clone();
        if told.is_empty() {
            return Ok(Vec::new());
        }
        let rules = Rules::new(self.assets.tables, self.assets.layout, self.assets.bugs);
        let at_start = timeline::Loop::start(rules, start).map_err(|e| e.to_string())?;
        // A garrison's box in the colours of the last town's before it (MCL-Q518).
        let mut colours = None;
        told.into_iter()
            .map(|mut told| {
                match &mut told.facts {
                    popup::Facts::Town(town) => colours = Some(town.quick.owner),
                    popup::Facts::Garrison(garrison) => garrison.colours = colours,
                    _ => {}
                }
                let asked = told.point.and_then(|point| at_start.popup_of(point));
                Ok(Popup {
                    asked: told.at,
                    at: told.at,
                    laid: self
                        .popup(&told, asked, start.hover.as_deref())?
                        .map(Arc::new),
                })
            })
            .collect()
    }

    /// A comparison's popup `told`, its press asking `asked`.
    fn popup(
        &mut self,
        told: &popup::Told,
        asked: Option<(Stand, PopupOf)>,
        hover: Option<&Hover>,
    ) -> Result<Option<MessageBox>, String> {
        let assets = self.assets;
        let (layout, texts) = (&assets.layout, &assets.tables.texts);
        let art = &assets.tables.map.status;
        let stand = asked.map_or(Stand::Cell(told.cell), |(stand, _)| stand);
        let towns = || (layout.town_quick_view.as_ref()).map(|dialog| (dialog, art));
        Ok(match &told.facts {
            popup::Facts::Monster(creature, count, glance) => Some(popup::monster(
                (&layout.monster_quick_view, &layout.message),
                texts,
                (*creature, *count),
                glance.as_ref(),
                stand,
            )),
            popup::Facts::Hero(hero) => {
                let name = match self.art.hero_names.get(&hero.status.hero) {
                    Some(own) if hero.status.own_name => own.clone(),
                    _ => texts.text(&status::hero_key(hero.status.hero), &Args::new()),
                };
                art.portraits
                    .get(usize::from(hero.portrait))
                    .map(|portrait| {
                        let shown = status::hero_quick_view(
                            art,
                            &hero.status,
                            (portrait.as_str(), hero.mana, name),
                            (hero.owner, hero.level),
                            texts,
                        );
                        popup::hero(&layout.hero_quick_view, shown, stand)
                    })
            }
            popup::Facts::Town(town) => {
                towns().map(|dialog| popup::towns::town(dialog, texts, town, stand))
            }
            popup::Facts::Garrison(garrison) => {
                towns().map(|dialog| popup::towns::garrison(dialog, texts, garrison, stand))
            }
            popup::Facts::Skill(offer) => {
                let laid = self.held(&offer.description(texts))?;
                Some((*laid).clone())
            }
            popup::Facts::Picture(kind, subtype) => Some(self.popup_picture(*kind, *subtype)?),
            popup::Facts::Text { diggable } => match asked {
                Some((_, PopupOf::Help(help))) => Some(self.popup_help(help)?),
                Some((_, PopupOf::Tile(of))) => {
                    // The recording's facts tell each stack of the guards.
                    let guards = match of {
                        TileOf::Tile(Tile { object, .. }, _) => object
                            .zip(hover)
                            .map_or_else(Vec::new, |(o, hover)| hover.facts().guards(o)),
                        _ => Vec::new(),
                    };
                    let hint = |tile: &Tile, _| hover.map_or(Hint::Empty, |h| h.hint_of(tile));
                    let told = self.tile_text(&of, *diggable, guards, hint);
                    Some(self.popup_tile(None, &told, stand)?)
                }
                _ => None,
            },
        })
    }

    /// The live part's casts' Town Portal's town lists from Advanced (E24 M6 T5e part B,
    /// design-m6 §6.28): each `gate`'s towns by their names (`TownName.txt`'s records, a
    /// situation's own), every one taking the hero, under the spell's name and GENRLTXT 687
    /// (`map.cast.portal-choose`), the background in the viewer's colours, open as its run leaves
    /// it (`h3_ui::town_gate::Open`); none for a cast that opens none.
    fn cast_gates(&mut self) -> Result<Vec<Option<Arc<TownGate>>>, String> {
        let casts = self.live.casts.clone();
        Ok(casts
            .iter()
            .map(|cast| Some(self.cast_gate(cast.gate.as_ref()?)))
            .collect())
    }

    /// Town Portal's town list of `towns` laid out (E24 M6 T5e part B, design-m6 §6.28: the
    /// recordings' `gate`; since E24 M6 T5f2 play's, `h3_map_view::casts::portal_list`).
    pub(crate) fn cast_gate(&self, towns: &[h3_map_view::live::GateTown]) -> Arc<TownGate> {
        let texts = &self.assets.tables.texts;
        let layout = &self.assets.layout.town_gate;
        let gate = town_gate::Gate {
            caller: town_gate::Caller::TownPortal,
            title: texts.text(
                &format!("spell.{}", h3_map_view::casts::TOWN_PORTAL),
                &Args::new(),
            ),
            subtitle: texts.text("map.cast.portal-choose", &Args::new()),
            towns: towns
                .iter()
                .map(|town| town_gate::Town {
                    name: match &town.name {
                        h3_map_view::live::TownName::Record(r) => {
                            texts.text(&status::town_key(*r), &Args::new())
                        }
                        h3_map_view::live::TownName::Own(own) => own.clone(),
                    },
                    takes: true,
                })
                .collect(),
        };
        let window = town_gate::layout(layout, &gate, (town_gate::PLACE, self.live.viewer));
        Arc::new(TownGate::new(
            window,
            &gate,
            (layout.bar.clone(), self.assets.bugs),
        ))
    }

    /// The selected hero's name (E24 M4 T2a2 part B: an event's texts' `%s`): the status
    /// window's hero's, its own name the map's (since E24 M6 T3a in play and a record's the
    /// view's looks', [`Played::names`]), else its type's; empty without one.
    fn hero_name(&self) -> String {
        let texts = &self.assets.tables.texts;
        match &self.live.kingdom.status {
            Some(Status::Hero(hero)) => match self.art.hero_names.get(&hero.hero) {
                Some(own) if hero.own_name => own.clone(),
                _ => texts.text(&status::hero_key(hero.hero), &Args::new()),
            },
            _ => String::new(),
        }
    }

    /// The selected hero's spell points and their maximum (E24 M5 T9c3: a Magic Spring's facts, since
    /// E24 L1 a Magic Well's;
    /// *provisional*: `finds::max_mana` by the status window's Knowledge, no Intelligence); none
    /// without a hero selected.
    fn held_mana(&self) -> Option<(i32, i32)> {
        let kingdom = &self.live.kingdom;
        let mana = match kingdom.selected {
            Selected::Hero(i) => kingdom.heroes.get(i).map(|h| h.mana),
            _ => None,
        };
        match (&kingdom.status, mana) {
            (Some(Status::Hero(hero)), Some(mana)) => Some((mana, finds::max_mana(hero.skills[3]))),
            _ => None,
        }
    }

    /// The finds a walk's end or a key's step tells (E24 M4 T2a2, design §5.3): each object of a
    /// find's class by its entrance tile (the mouse-over's tiles), its facts from the live part's
    /// `[hover]` facts and a sign's text from the map `raw` (*provisional*: `Find::of`, the facts
    /// at 0), its first visit's box and its later one's; a pile's and an artifact's with a
    /// message or guards left out (their question: T2b2's, [`Painter::asked`]); then each event's
    /// boxes (part B, [`Painter::event`]); none without the facts. Since E24 M4 T2d1 (design
    /// §5.6, *provisional*: the owners and teams at 0) a mine's or a Lighthouse's of another team
    /// (`Find::flag_of`, the mouse-over's teams and contents) told once, its flag the viewer's
    /// colour after its box.
    fn finds(&mut self, raw: &RawMap, hover: Option<&Hover>) -> Result<Vec<Found>, String> {
        let Some(hover) = hover else {
            return Ok(Vec::new());
        };
        let assets = self.assets;
        let (art, texts) = (&assets.tables.map.finds, &assets.tables.texts);
        let facts = hover.facts();
        let size = u8::try_from(self.art.size).map_err(|_| "the map's size".to_owned())?;
        let levels = u8::try_from(self.art.levels).map_err(|_| "the map's levels".to_owned())?;
        let hero = self.hero_name();
        // E24 M5 T9c3: a Magic Spring's hero's spell points, the Sirens' and the Stables' army
        // (the status window's), the Sirens' creatures' hit points read when one is met.
        let held = self.held_mana();
        let army = match &self.live.kingdom.status {
            Some(Status::Hero(status)) => status.army,
            _ => [None; 7],
        };
        let mut health: Option<Vec<i32>> = None;
        let mut out = Vec::new();
        for z in 0..levels {
            for y in 0..size {
                for x in 0..size {
                    let at = [i32::from(x), i32::from(y), i32::from(z)];
                    let pos = Pos { x, y, z };
                    let Some(tile) = hover.laid(at) else {
                        continue;
                    };
                    let Some(o) = tile.object.filter(|_| tile.entrance) else {
                        continue;
                    };
                    let body = raw.objects.get(o).map(|object| &object.body);
                    let asks = matches!(
                        body,
                        Some(
                            Body::Resource {
                                message: Some(_),
                                ..
                            } | Body::Artifact(Some(_))
                                | Body::Scroll {
                                    message: Some(_),
                                    ..
                                }
                        )
                    );
                    // A flag raised (E24 M4 T2d1, design §5.6): a mine's or a Lighthouse's of
                    // another team, told; else (a guarded mine) the question's.
                    if finds::FLAGS.contains(&tile.class) {
                        let team = |c: u8| facts.teams.get(usize::from(c)).copied();
                        let ours = self
                            .live
                            .objects
                            .get(o)
                            .and_then(|object| object.owner)
                            .is_some_and(|c| team(c) == team(self.live.viewer));
                        let flagged = Find::flag_of(
                            [tile.class, tile.subclass],
                            facts.contents.get(&o),
                            ours,
                        );
                        if let Some(told) = flagged.and_then(|find| find.told(art, texts)) {
                            out.push(Found {
                                marked: None,
                                at: pos,
                                first: vec![(self.told(&told)?, Gain::default())],
                                again: None,
                                gain: Gain::default(),
                                found: None,
                                taken: None,
                                event: false,
                                lists: Lists::Kept,
                                blocks: None,
                                ask: None,
                                flag: Some((o, self.live.viewer)),
                                fight: None,
                                walk: None,
                                levels: Vec::new(),
                                town: None,
                                thieves: None,
                                puzzle: false,
                            });
                            continue;
                        }
                    }
                    // A border's told by its text alone (E24 L9b, design-last §9.97).
                    if let Some(found) = self.border((pos, o), tile, facts)? {
                        out.push(found);
                        continue;
                    }
                    // A quest object's (E24 L9b, design-last §9.97).
                    if errands::CLASSES.contains(&tile.class) {
                        let monster = |id| quest_monster(raw, id);
                        out.extend(self.errand((pos, o), body, monster, facts)?);
                        continue;
                    }
                    // A recording's jump (E24 L1): a Whirlpool's box before it, no other's.
                    if TELEPORTERS.contains(&tile.class)
                        && let Some((_, leap)) = self.took.leaps.first().cloned()
                    {
                        let mut found = Found::bare(pos);
                        if tile.class == plain::WHIRLPOOL
                            && let Some(told) = Find::Plain(Plain::Whirlpool).told(art, texts)
                        {
                            found.first = vec![(self.told(&told)?, Gain::default())];
                            found.gain = leap.left();
                        }
                        out.push(found);
                        continue;
                    }
                    // A treasure chest's gold is its choice's (E24 L1: its artifact a find).
                    let chooses = tile.class == finds::gifts::CHEST
                        && (tile.word)
                            .and_then(|word| finds::gifts::Gift::of(tile.class, word))
                            .is_none();
                    // The Arena, a School or the Tree visited asks nothing (E24 L5), nor a
                    // Cartographer whose kind the player bought (E24 L5b): its find.
                    let own = match facts.contents.get(&o) {
                        Some(Content::Tree { visited, .. }) => *visited,
                        _ => facts.visits.get(o).and_then(|v| v.visited),
                    };
                    let own = own == Some(true) || facts.bought(o);
                    let visited = own && Find::asked(tile.class).is_some();
                    if asks || chooses || !(visited || finds::CLASSES.contains(&tile.class)) {
                        // A question's find (E24 M4 T2b2 part A1).
                        if let Some(found) = self.asked((pos, o), tile, body, facts)? {
                            out.push(found);
                        }
                        continue;
                    }
                    let text = match body {
                        Some(Body::Sign(text)) => Some(decode_windows_1252(text.as_bytes())),
                        _ => None,
                    };
                    let mark = facts.visits.get(o).map(|&mark| hover::Visit {
                        visited: mark.visited.or_else(|| facts.bought(o).then_some(true)),
                        ..mark
                    });
                    let Some(find) = Find::of(
                        [tile.class, tile.subclass],
                        tile.word,
                        mark,
                        facts.contents.get(&o),
                        (text.as_deref(), i32::from(x)),
                    ) else {
                        continue;
                    };
                    // Since E24 M5 T9c1 an Idol's day and the Library's hero's standing.
                    let find = find
                        .spell_points(held)
                        .on_day(self.live.kingdom.date.day)
                        .standing(facts.standing)
                        .refused(facts.refused.get(&o).copied())
                        .backpack(facts.full_backpack)
                        .crowded(self.live.kingdom.heroes.len());
                    let find = if matches!(find, Find::Sirens { visited: false, .. }) {
                        let health = match &mut health {
                            Some(health) => health,
                            empty => empty.insert(crate::texts::health(assets.archives)?),
                        };
                        find.army(&army, health)
                    } else {
                        find.army(&army, &[])
                    };
                    let first = match find.told(art, texts) {
                        Some(told) => vec![(self.told(&told)?, Gain::default())],
                        None => Vec::new(),
                    };
                    let again = match find.visited().told(art, texts) {
                        Some(told) if !find.taken() => Some(self.told(&told)?),
                        _ => None,
                    };
                    out.push(Found {
                        marked: None,
                        at: pos,
                        first,
                        again,
                        gain: find.gain(art),
                        found: find.found(texts),
                        taken: find.taken().then_some(o),
                        event: false,
                        lists: find.lists(),
                        // A taken object's entrance, and (E24 M5 T9c2, design §5.44) one of a
                        // class the game never enters (`hover::NOT_ENTERED`: the Buoy, the
                        // Mermaids), visited from beside.
                        blocks: (find.taken() || hover::NOT_ENTERED.contains(&tile.class))
                            .then_some(o),
                        ask: None,
                        flag: None,
                        fight: None,
                        walk: None,
                        levels: Vec::new(),
                        town: None,
                        thieves: None,
                        puzzle: false,
                    });
                }
            }
        }
        // The events: drawn nowhere, so on no tile's record (`place_object_tiles` 0x505B20 marks
        // their tiles only); each by its template's first visitable cell.
        for (o, object) in raw.objects.iter().enumerate() {
            let Body::Event(event) = &object.body else {
                continue;
            };
            let Some((template, art)) =
                objects::template(&self.art, o).zip(self.art.objects.get(o))
            else {
                continue;
            };
            let cell = (0..CELLS[0])
                .flat_map(|dx| (0..CELLS[1]).map(move |dy| (dx, dy)))
                .find(|&(dx, dy)| template.visitable(dx, dy));
            let at = cell.and_then(|(dx, dy)| {
                Some(Pos {
                    x: art.anchor.x.checked_sub(dx)?,
                    y: art.anchor.y.checked_sub(dy)?,
                    z: art.anchor.z,
                })
            });
            if let Some(at) = at
                && let Some(found) = self.event(at, event, &hero)?
            {
                out.push(found);
            }
        }
        Ok(out)
    }

    /// The finds of a record's `visits` (E24 M4 T4b1, design §5.14): each visit on the object of
    /// its tile (the mouse-over's tiles, as [`Painter::finds`]) told by the record's events
    /// (`engine::visits::told`) and laid out as Part A's: a find's box (a pile's kind 6) and what
    /// the panels show, the object taken where the record says so; a question's box with only the
    /// record's answer built (another refused; the Arena's Cancel is its Attack, MCL-Q33). Since
    /// E24 M4 T4b2 (design §5.15) a flag raised where the record's `ObjectFlagged` says so, in its
    /// colour: a mine's and a Lighthouse's find, a dwelling's before its hire. Since E24 M4 T6 (the
    /// reviewers' R2-1 to R2-4, R2-8; `engine::visits::lay`) each visit a find of its own, played
    /// at its walk's end, with its own boxes, gain, flag and level-ups (the record's `levels`,
    /// [`Painter::record_level`]); Pandora's Box's own text in a box of its own before its
    /// question (since E24 M8 T3b its question's as the session told it; a record's from its
    /// `file`, read at run time). A visit that tells nothing is left out. Since E24 M5 T4c
    /// the record's walks `moves` tell a visit from beside (its walk stops one short: a notice's).
    fn record_finds(
        &mut self,
        file: File<'_>,
        (visits, leveled, moves): (&[engine::Visit], &[engine::Leveled], &[Move]),
        hover: Option<&Hover>,
        open: Option<&[(usize, Decision)]>,
    ) -> Result<Vec<Found>, String> {
        use engine::visits::{Laid, Told as Visited};
        let Some(hover) = hover else {
            return Ok(Vec::new());
        };
        let assets = self.assets;
        let texts = &assets.tables.texts;
        let laid = engine::visits::lay(
            visits,
            open,
            |visit| placed(&tile_on(hover), visit, moves, open),
            &assets.tables.map.finds,
            |hero| self.name_of(hero),
        );
        let mut out: Vec<Found> = Vec::new();
        for Laid {
            at: pos,
            object: o,
            walk,
            told,
            kept,
            blocks,
            levels,
            marks,
            class: placed_on,
        } in laid
        {
            // The object's owner the view's (E24 M5 T8, F3, R3-3: a mine's, which its tile does
            // not give).
            let owner = hover.owner(o);
            let visit = visits.iter().find(|v| v.walk == walk);
            let [class, subclass] = hover
                .laid([i32::from(pos.x), i32::from(pos.y), i32::from(pos.z)])
                .map_or([0, 0], |tile| [tile.class, tile.subclass]);
            // Its battle's winner's level-ups, then its reward's (E24 L4).
            let mut found = Found {
                marked: None,
                at: pos,
                first: Vec::new(),
                again: None,
                gain: Gain::default(),
                found: None,
                taken: None,
                event: false,
                lists: Lists::Kept,
                blocks: blocks.then_some(o),
                ask: None,
                flag: None,
                fight: None,
                walk: Some(walk),
                levels: levels[..visit.map_or(levels.len(), engine::visits::won_levels)]
                    .iter()
                    .filter_map(|&k| leveled.get(k))
                    .map(|l| self.record_level(l, open.is_some()))
                    .collect::<Result<Vec<_>, String>>()?,
                town: None,
                thieves: None,
                puzzle: false,
            };
            match told {
                // A savage monster fought at once (E24 M4 T5b2, design §5.21): visited from
                // beside, drawn as its attack (twice its creature in the attack DEF, as a
                // monster's question's), the battle's switch, then the monster taken off the map
                // or the hero gone (since E24 M4 T6, R5-4: both after a draw that takes both).
                Visited::Fight {
                    battle,
                    winner,
                    taken,
                    lost,
                    experience,
                    beaten,
                    captured,
                    army,
                    hidden,
                } => {
                    // Another player's hero (placed on no object: by the battle's defender since
                    // E24 M5 T8, F5, R5-1) or town (E24 M5 T6c, design §5.34): nothing drawn
                    // attacking; won, the hero beaten leaves, the town is the viewer's (its
                    // beaten visitor gone first).
                    let event = visit.is_some_and(|v| engine::visits::fired(&v.events).is_some());
                    // A map garrison, a neutral one's too (E24 M7's review, item 3, design-m7
                    // §7.106): the viewer's once won.
                    let viewer = self.live.viewer;
                    let defender = if engine::visits::GARRISONS.contains(&class) {
                        Some(Defender::Garrison(o, viewer))
                    } else {
                        Defender::of(
                            class == TOWN_CLASS && !event,
                            o == engine::visits::NO_OBJECT && !event,
                            captured,
                            viewer,
                        )
                    };
                    // An event's guards (E24 M5 T6e2, design §5.37, live: `MCL-STUB-9` lifted):
                    // nothing drawn attacking, nothing taken off (an event shows none); since E24
                    // L4 (design-last §9.41) a pile's, an artifact's and a scroll's too, each with
                    // its rest after it.
                    let guards = placed_on[0] != MONSTER_CLASS;
                    let after = match defender {
                        Some(d) => d.after(winner == 0, beaten, lost),
                        None if guards => AfterBattle::of_guards(winner, lost),
                        None => AfterBattle::of_fight(taken, lost),
                    };
                    // Live (E24 M5 T6a, design §5.33; a record's since E24 M5 T6e3, design
                    // §5.37): the monster the fight's own, and told where the walk stopped (its
                    // zone entered) its attack's frame from its own tile, plus 1 with the hero
                    // left of it.
                    let object = (defender.is_none() && !guards).then_some(o);
                    let attacker = match (blocks, self.art.objects.get(o)) {
                        (false, Some(monster)) => {
                            // Its creature as the view knows it on its own tile (E24 M5 T13,
                            // design §5.54: the mouse-over's facts, a random monster what its
                            // start or a reveal made of it, `Hover::became`); the map file's
                            // template drew a random monster's subclass 0, the Pikemen's attack
                            // (the fifth hand test's Royal Griffins). The template's where the
                            // facts show no monster there (the art's: E24 M8 T2b3b2).
                            let anchor = monster.anchor;
                            let at = [anchor.x, anchor.y, anchor.z].map(i32::from);
                            let subclass = hover
                                .laid(at)
                                .filter(|t| t.class == MONSTER_CLASS)
                                .map(|t| t.subclass)
                                .or_else(|| {
                                    let template = self.art.templates.get(monster.template);
                                    template.map(|t| t.subclass)
                                })
                                .unwrap_or(0);
                            let left = u32::from(pos.x < anchor.x);
                            subclass.saturating_mul(2) + left
                        }
                        _ => subclass.saturating_mul(2),
                    };
                    // (Other guards show no attack: recorded, `after-pile` at 100.)
                    let attacker = (!guards).then_some(attacker);
                    // An event's fired inside the step ([`Found::event`]).
                    found.event = placed_on[0] == EVENT_CLASS;
                    let beats = matches!(defender, Some(Defender::Hero | Defender::Town(..)));
                    found.fight = Some(Fight {
                        attacker,
                        battle,
                        winner,
                        after,
                        experience,
                        object,
                        // The hero's army after it as the frames told it (E24 M8 T3d).
                        army,
                        mana: None,
                        defender,
                        defender_levels: Vec::new(),
                        defender_wait: None,
                        // Its boxes over the map (E24 M8 T6c, design-m8 §8.39): live the host's,
                        // a record's laid out from it (`crate::hidden::record`).
                        hidden: hidden.then(Hidden::default),
                        wake: self.wake(visit, open.is_none() && beats, (placed_on[0], owner))?,
                    });
                    self.fought(&mut found, (visit, leveled), (o, placed_on, open.is_some()))?;
                }
                // A neutral mine's guards fought after their question (E24 M4 T5b2, design §5.21):
                // ADVEVENT 84's question (Part A's), its OK the battle's switch, then ADVEVENT 85's
                // box and MINEEVNT's by the mine's resource (MCL-Q48 (a): as told), the flag past
                // them. Since E24 M4 T6 (the reviewers' R5-4, R3-2) the battle's outcome decides:
                // the boxes only after the hero's win; lost, retreated or drawn none, the hero
                // gone where the record takes it off the map, the flag the record's alone (E24 M5
                // T1b, MCL-Q51, design §5.23: `visit_mine` ends the visit at a winner not the
                // hero, 0x4A3AE5; recorded, `battle-mine-retreat`).
                Visited::Guarded {
                    battle,
                    winner,
                    lost,
                    flag,
                    resource,
                    experience,
                    army,
                    hidden,
                } => {
                    // Another player's mine's guards (ADVEVENT 187, E24 M5 T6e3): its flag the
                    // view's, as play's.
                    let ask = engine::visits::owned(Ask::Mine, owner);
                    let mut question = self.question(&ask, o)?;
                    question.no = None;
                    question.second = None;
                    let boxes = if winner == 0 {
                        self.mine_beaten(resource)?
                    } else {
                        Vec::new()
                    };
                    let after = AfterBattle::of_guards(winner, lost);
                    question.yes = Some(Answer {
                        boxes,
                        gain: Gain::default(),
                        chooses: false,
                        then: None,
                        taken: None,
                        after: Gain::default(),
                        reveal: Reveal::None,
                        marks: false,
                        fight: Some(Fight {
                            attacker: None,
                            battle,
                            winner,
                            after,
                            experience,
                            object: None,
                            // The hero's army after it as the frames told it (E24 M8 T3d).
                            army,
                            mana: None,
                            defender: None,
                            defender_levels: Vec::new(),
                            defender_wait: None,
                            hidden: hidden.then(Hidden::default),
                            wake: self.wake(visit, false, (placed_on[0], owner))?,
                        }),
                        flag: flag.map(|colour| (o, colour)),
                        found: None,
                        boat: None,
                        prize: None,
                        levels: Vec::new(),
                    });
                    found.ask = Some(question);
                }
                Visited::Find {
                    find,
                    gain,
                    taken,
                    flag,
                } => {
                    // A Learning Stone's picture the record's experience.
                    let mut art = assets.tables.map.finds.clone();
                    art.experience = gain.experience;
                    if let Some(told) = find.told(&art, texts) {
                        found.first = vec![(self.told(&told)?, Gain::default())];
                    }
                    found.gain = gain;
                    found.found = find.found(texts);
                    found.lists = find.lists();
                    found.taken = taken.then_some(o);
                    found.flag = flag.map(|colour| (o, colour));
                }
                Visited::Ask {
                    ask,
                    flag,
                    answered,
                } => {
                    // A record's guarded object's question (E24 M5 T6e1, design §5.37): its text
                    // the map file's (a record holds no offer); play's the offer's since E24 M8 T3b
                    // (MCL-Q62 (a), MCL-Q84 (a): `engine::visits::opened`).
                    let ask = match ask {
                        Ask::Text(text) if text.is_empty() => {
                            guards_ask(body(file, o)).unwrap_or(Ask::Text(text))
                        }
                        // Another player's mine's guards (E24 M5 T6e2): its flag the view's.
                        ask => engine::visits::owned(ask, owner),
                    };
                    // A quest's by its errand (E24 L9b), after what the visit told first.
                    let visit = visits.iter().find(|v| v.walk == walk);
                    let ask = match ask {
                        Ask::Quest(quest) => {
                            found.first = self.errand_boxes(visit)?;
                            Ask::Quest(Box::new(self.errand_asks(visit, &quest)))
                        }
                        ask => ask,
                    };
                    let mut spoiled = false;
                    let mut question = self.question(&ask, o)?;
                    // Live, the engine's decision open (E24 M5 T4b, design §5.27): every answer
                    // the host's, this the visit's first question.
                    if answered == engine::visits::Answered::Open {
                        question.hosted = Some(0);
                    }
                    if !kept.yes {
                        question.yes = None;
                    }
                    if !kept.second {
                        question.second = None;
                    }
                    if !kept.no {
                        question.no = None;
                    }
                    // Live, an answer the record gives that the client does not build (the Tree
                    // of Knowledge's, the Pyramid's, a monster's offer declined): what the
                    // record's answer gives the panels (E24 M5 T4b). Since E24 M5 T6e3 (design
                    // §5.37) a record's guards' OK too, which Part A builds no reply for (its
                    // battle's).
                    let mut fight = visit.and_then(|v| answer_fight(v, 0, (o, class)));
                    if let Some(fight) = &mut fight {
                        fight.wake = self.wake(visit, false, (placed_on[0], owner))?;
                    }
                    // E24 L12: a guards' question declined too, whose answer nothing.
                    let declined = answered == engine::visits::Answered::No;
                    if open.is_some() || fight.is_some() || declined {
                        let reply = match answered {
                            engine::visits::Answered::Yes => Some(&mut question.yes),
                            engine::visits::Answered::Second => Some(&mut question.second),
                            engine::visits::Answered::No => Some(&mut question.no),
                            engine::visits::Answered::Open => None,
                        };
                        if let Some(reply @ None) = reply {
                            *reply = Some(Answer {
                                gain: visit.map(engine::visits::answered_gain).unwrap_or_default(),
                                ..Answer::default()
                            });
                        }
                    }
                    // Live, every reply kept, its facts the record's answer's (E24 M5 T4c: the
                    // slots joined, the object taken).
                    if open.is_some()
                        && let Some(v) = visit
                        && let Some((_, events)) = v.answers.first()
                    {
                        for kept in [&mut question.yes, &mut question.second, &mut question.no]
                            .into_iter()
                            .flatten()
                        {
                            as_recorded(kept, (events, &v.events), &tile_on(hover));
                        }
                    }
                    // The battle the record's answer began (E24 M5 T6a, design §5.33; the record
                    // player's since E24 M5 T6e3, design §5.37): at its box's close the battle's
                    // switch, its result once hosted (the record's in the record player).
                    if let Some(fight) = fight {
                        for kept in [&mut question.yes, &mut question.second, &mut question.no]
                            .into_iter()
                            .flatten()
                        {
                            kept.fight = Some(fight.clone());
                        }
                    }
                    // Its guards beaten (E24 M5 T6e2, design §5.37; the record player's since
                    // T6e3): the OK's rest after the battle, its flag raised there, not before
                    // the question.
                    // (A monster's offer fought: what it leaves the reply that fought it, E24 L4.)
                    if let Some(v) = visit
                        && let Some(spoils) = engine::visits::spoils(v, placed_on)
                    {
                        let replies = [&mut question.yes, &mut question.no];
                        let fought = |a: &&mut Answer| a.fight.is_some();
                        for reply in replies.into_iter().flatten().filter(fought) {
                            self.spoiled(reply, &spoils, (o, v), open.is_some())?;
                            reply.levels = self.later_levels(v, leveled, open.is_some())?;
                            spoiled = placed_on[0] != MONSTER_CLASS;
                        }
                    }
                    // A monster's treasure that joined (E24 L4): its boxes before its removal.
                    if let (Some(v), Some(reply)) = (visit, &mut question.yes) {
                        self.treasured(reply, v, (placed_on[0], 0), (open.is_some(), false))?;
                    }
                    // Pandora's Box's own text first, a box of its own (design §5.4's table:
                    // `visit_pandora_box` 0x4A0C50; the map's, R2-4): its question's as the
                    // session told it (E24 M8 T3b), a record's read from its file at run time.
                    let text = match &ask {
                        Ask::OpenBox {
                            text: Some(text), ..
                        } => Some(text.clone()),
                        _ => pandora_text(body(file, o)),
                    };
                    if let (Ask::OpenBox { .. }, Some(text)) = (&ask, text) {
                        let said = Told {
                            text,
                            pictures: Vec::new(),
                        };
                        found.first = vec![(self.told(&said)?, Gain::default())];
                    }
                    // What Scholar taught both before their meeting's window (E24 M6 T8, R3-4;
                    // `visit_hero` 0x4A289A), its pictures `message_box_pictures`'s.
                    if let Some(taught) = visit.and_then(|v| v.scholar.as_ref()) {
                        let said = scholar::told(taught, texts);
                        found.first = vec![(self.pictured(&said)?, Gain::default())];
                    }
                    found.ask = Some(question);
                    found.flag = flag.filter(|_| !spoiled).map(|colour| (o, colour));
                }
                // A flag raised and nothing else built (E24 M4 T6, the reviewers' R3-4): no box,
                // the flag at the walk's end.
                Visited::Flagged { flag } => found.flag = Some((o, flag)),
                // An object taken and nothing else built (E24 M4 T6): taken from beside, no box.
                // Since E24 L1 with what its events give.
                Visited::Taken { gain } => {
                    found.taken = Some(o);
                    found.gain = gain;
                }
                // Live, level-ups and nothing else built (E24 M5 T4b, design §5.27: the Tree of
                // Knowledge's free level): no box, the levels after what the panels show.
                Visited::Levels { gain } => found.gain = gain,
                // Live, a screen the visit opens with no decision (E24 M5 T4c, design §5.28: a
                // hero's entry into a town): its notice, a box of its own.
                // stub: MCL-STUB-7 (the screens of M6 and M7 a notice in play)
                // Since E24 M7 T3a2 a town's the town screen where the host takes it (its object:
                // `Found::town`), the notice else.
                Visited::Notice(notice) => {
                    let said = Ask::Notice(notice).told(texts);
                    found.first = vec![(self.told(&said)?, Gain::default())];
                    found.town = (notice == Notice::Town).then_some(o);
                }
                // What Scholar taught before a record's meeting (E24 M6 T9, design-m6 §6.59).
                // The jump alone, the loop's (`timeline::Took::leaps`; E24 L1).
                Visited::Leap => {}
                // A quest object's boxes (E24 L9b).
                Visited::Errand => {
                    found.first = self.errand_boxes(visits.iter().find(|v| v.walk == walk))?;
                }
                Visited::Scholar(taught) => {
                    let said = scholar::told(&taught, texts);
                    found.first = vec![(self.pictured(&said)?, Gain::default())];
                }
                // A Den of Thieves' guild (E24 M7 T6b4, design-m7 §7.44; `visit_object`'s case
                // 97): ADVEVENT 142's box (style 1, no picture), then the guild's window where the
                // host takes it (`Found::thieves`), every visit alike.
                Visited::Thieves(guild) => {
                    let said = Told {
                        text: texts.text(finds::DEN, &Args::new()),
                        pictures: Vec::new(),
                    };
                    found.first = vec![(self.told(&said)?, Gain::default())];
                    found.thieves = Some(Arc::new(guild));
                }
                // An Obelisk (E24 L8, design-last §9.82; 0x4A9872): its box, and after the
                // player's first visit's its puzzle map where the host takes it (`Found::puzzle`).
                Visited::Obelisk { first } => {
                    let said = Told {
                        text: texts.text(finds::OBELISK[usize::from(!first)], &Args::new()),
                        pictures: Vec::new(),
                    };
                    found.first = vec![(self.told(&said)?, Gain::default())];
                    found.puzzle = first;
                }
                // An event's boxes (E24 M8 T9): a map file's, by what the
                // record told it gave.
                Visited::Event {
                    text,
                    rewards,
                    hero,
                } => {
                    let (boxes, gain) = finds::rewards(&rewards, texts, &hero, &text);
                    found.first = boxes
                        .iter()
                        .map(|reward| Ok((self.pictured(&reward.told)?, reward.shows)))
                        .collect::<Result<Vec<_>, String>>()?;
                    found.gain = gain;
                    found.event = true;
                }
            }
            // What the visit tells the mouse-over of its object (E24 M5 T10d, `MCL-STUB-23`
            // narrowed): its mark and kind at its boxes' close; none for a hero placed on no
            // object.
            if marks != Marks::default() && o != engine::visits::NO_OBJECT {
                found.marked = Some((o, marks));
            }
            out.push(found);
        }
        Ok(out)
    }

    /// What a battle of `visit`'s tells right after it (E24 L4, design-last §9.42): Necromancy's
    /// raised creatures' box; none without one. In a record's (`captures`) what the artifacts of the
    /// hero it beat raise. Lost to the guards of an object of `class`, its owner `owner`, whether the
    /// player's next choice is made once more.
    fn wake(
        &mut self,
        visit: Option<&engine::Visit>,
        captures: bool,
        (class, owner): (u32, Option<u8>),
    ) -> Result<Wake, String> {
        let raised = visit.and_then(engine::visits::raised);
        let told = raised.map(|r| finds::spoils::raised(r, &self.assets.tables.texts));
        Ok(Wake {
            raised: told.map(|told| self.told(&told)).transpose()?,
            rest: None,
            gain: (visit.filter(|_| captures))
                .map(|v| engine::visits::captures(v, &self.assets.tables.map.finds))
                .unwrap_or_default(),
            again: timeline::chooses_twice(class, owner),
        })
    }

    /// The level-ups the reward of `visit`'s won battle gives (E24 L4, `engine::visits::won_levels`).
    fn later_levels(
        &mut self,
        visit: &engine::Visit,
        leveled: &[engine::Leveled],
        live: bool,
    ) -> Result<Vec<LevelBox>, String> {
        (visit.levels[engine::visits::won_levels(visit)..].iter())
            .filter_map(|&k| leveled.get(k))
            .map(|l| self.record_level(l, live))
            .collect()
    }

    /// The find `found` of a battle its walk began on the object `o` (E24 L4, design-last §9.41): the
    /// box before it (an event's text or its warning, a Whirlpool's losses) and what its won battle
    /// leaves, which its handler goes on with.
    // stub: MCL-STUB-125 (a record's battle asks no combination of the beaten hero's artifacts)
    fn fought(
        &mut self,
        found: &mut Found,
        (visit, leveled): (Option<&engine::Visit>, &[engine::Leveled]),
        (o, class, live): (usize, [u32; 2], bool),
    ) -> Result<(), String> {
        let Some(visit) = visit else {
            return Ok(());
        };
        let texts = &self.assets.tables.texts;
        let warned = engine::visits::warned(visit, class[0]);
        let drained = engine::visits::whirlpool(visit);
        let said = match (warned, drained) {
            (Some(text), _) => Some(finds::spoils::warning(&text, texts)),
            (None, Some(gain)) => {
                found.gain = gain;
                Find::Plain(Plain::Whirlpool).told(&self.assets.tables.map.finds, texts)
            }
            (None, None) => None,
        };
        if let Some(said) = said {
            found.first = vec![(self.told(&said)?, Gain::default())];
        }
        if let Some(spoils) = engine::visits::spoils(visit, class) {
            let mut rest = Answer::default();
            self.spoiled(&mut rest, &spoils, (o, visit), live)?;
            rest.levels = self.later_levels(visit, leveled, live)?;
            if let Some(fight) = &mut found.fight {
                fight.wake.rest = Some(Box::new(rest));
            }
        }
        Ok(())
    }

    /// A neutral mine's guards beaten (E24 M4 T5b2, design §5.21; `visit_mine` 0x4A39A0): ADVEVENT
    /// 85's box, then MINEEVNT's by its `resource` (MCL-Q48 (a): the one the game drew, as the
    /// engine tells it), the record player's and play's (E24 M5 T6e2).
    fn mine_beaten(&mut self, resource: u8) -> Result<Vec<(Arc<MessageBox>, Gain)>, String> {
        let texts = &self.assets.tables.texts;
        let beaten = Told {
            text: texts.text("map.find.mine-guards", &Args::new()),
            pictures: Vec::new(),
        };
        let said = Find::Mine { resource }.told(&self.assets.tables.map.finds, texts);
        let mut boxes = vec![(self.told(&beaten)?, Gain::default())];
        if let Some(said) = said {
            boxes.push((self.told(&said)?, Gain::default()));
        }
        Ok(boxes)
    }

    /// The boxes of what the monster of `visit` that joined with its answer `nth` gives (E24 L4,
    /// `engine::visits::joined_treasure`), on its answer's `reply`, whose gain has its resources in it
    /// already where `held` (a later question's, by all its events); play's (`live`) an artifact's skill
    /// by the engine's facts; nothing for another object of `class`.
    ///
    /// # Errors
    /// A box does not lay out.
    fn treasured(
        &mut self,
        reply: &mut Answer,
        visit: &engine::Visit,
        (class, nth): (u32, usize),
        (live, held): (bool, bool),
    ) -> Result<(), String> {
        let joined = engine::visits::joined_treasure(visit, class, nth);
        let Some((treasure, told)) = joined else {
            return Ok(());
        };
        // (Told with the acceptance where the army dialog came first: not among this one's gains.)
        let held = held && told;
        let (boxes, last) = treasure.told(&self.assets.tables.texts);
        // Its price is paid as the first box opens; the creatures it brought and what the artifact
        // raises show with the view's draw before its removal, the last box closed (recorded,
        // `after-join` at 1860).
        let mut price = reply.gain.resources;
        for (paid, more) in price.iter_mut().zip(treasure.resources) {
            *paid -= if held { more } else { 0 };
        }
        let paid = Gain {
            resources: price,
            ..Gain::default()
        };
        reply.boxes = (boxes.iter().enumerate())
            .map(|(k, (told, shows))| Ok((self.told(told)?, if k == 0 { paid } else { *shows })))
            .collect::<Result<_, String>>()?;
        let art = &self.assets.tables.map.finds;
        reply.gain = Gain {
            resources: last.resources,
            skills: worn(art, treasure.artifact.filter(|_| !live)).skills,
            ..reply.gain
        };
        Ok(())
    }

    /// The answer `yes` that fought an object's guards given what its won battle leaves (E24 M5
    /// T6e2, design §5.37, *provisional*; `engine::visits::spoils`), on the object `o` with the
    /// record's flag `flag`: a mine's boxes and flag ([`Painter::mine_beaten`]); a bank's
    /// ADVEVENT 34 (`finds::bank_won`, MCL-Q85) and what it gives; a pile's kind 6 and an
    /// artifact's box, what they give and the object taken with a pickup's sound; a scroll taken;
    /// a dwelling's flag (its hire the engine's next decision); Pandora's Box's rewards the
    /// question's own reply already, the Box taken with a pickup's sound (since E24 M5 T6e3).
    /// A plain artifact's skills the tables' for a record alone (`live` false; E24 M6 T3a).
    pub(crate) fn spoiled(
        &mut self,
        yes: &mut Answer,
        spoils: &engine::visits::Spoils,
        (o, visit): (usize, &engine::Visit),
        live: bool,
    ) -> Result<(), String> {
        use engine::visits::Spoils;
        let assets = self.assets;
        let art = &assets.tables.map.finds;
        let texts = &assets.tables.texts;
        yes.flag = visit.flag.map(|colour| (o, colour));
        match spoils {
            // E24 L4 (design-last §9.42): the prize's box (ADVEVENT 8), a monster's treasure before
            // it is taken, an event's rewards without the map's text.
            Spoils::Prize(prize, gain) => {
                // What it raises shows once its object is gone (recorded, `after-artifact` at 2280).
                yes.gain = *gain;
                yes.after = worn(art, Some(prize.0));
                yes.prize = Some(prize.0);
                let told = finds::spoils::prize(*prize, texts);
                yes.boxes = vec![(self.told(&told)?, Gain::default())];
                yes.taken = Some((o, Fade::Pickup));
            }
            Spoils::Monster(treasure) => {
                let (boxes, gain) = treasure.told(texts);
                yes.boxes = (boxes.iter())
                    .map(|(told, shows)| Ok((self.told(told)?, *shows)))
                    .collect::<Result<_, String>>()?;
                yes.gain = gain;
                yes.after = worn(art, treasure.artifact);
                yes.prize = treasure.artifact;
            }
            Spoils::Event(rewards) => {
                let hero = self.name_of(visit.hero_type);
                let (boxes, gain) = finds::rewards(rewards, texts, &hero, "");
                yes.boxes = (boxes.iter())
                    .map(|reward| Ok((self.pictured(&reward.told)?, reward.shows)))
                    .collect::<Result<_, String>>()?;
                yes.gain = gain;
            }
            Spoils::Mine { resource } => yes.boxes = self.mine_beaten(*resource)?,
            Spoils::Bank(rewards) => {
                let (told, gain) = finds::bank_won(rewards, texts);
                yes.boxes = vec![(self.told(&told)?, Gain::default())];
                yes.gain = gain;
            }
            Spoils::Find(find, gain) => {
                let mut gain = *gain;
                // A record's pickup with the tables' skills (the test tooling's); live, the
                // engine's facts after the battle's rest (E24 M6 T3a, MCL-Q65: the window's
                // `Gain::shown`).
                if let Find::Artifact { artifact } = find
                    && !live
                {
                    for (skill, more) in gain.skills.iter_mut().zip(art.skills_of(*artifact)) {
                        *skill = skill.saturating_add(more);
                    }
                }
                if let Some(said) = find.told(art, texts) {
                    yes.boxes = vec![(self.told(&said)?, Gain::default())];
                }
                yes.found = find.found(texts);
                yes.gain = gain;
                yes.taken = Some((o, Fade::Pickup));
            }
            // Pandora's Box taken after its rewards, as its unguarded opening (E24 M5 T6e3: live,
            // the answer's own events hold no removal, its battle's rest does; Part A's reply's
            // pickup, as the record player's).
            Spoils::Taken | Spoils::Rewards => yes.taken = Some((o, Fade::Pickup)),
            Spoils::Flagged => {}
        }
        Ok(())
    }

    /// The name of the viewer's hero of type `hero` (E24 M4 T6, the reviewer's R2-3, R2-4: a
    /// record's visit's hero, in Pandora's Box's boxes and its level-ups' dialogs): its own (the
    /// map's; since E24 M6 T3a the view's looks', [`Played::names`]) when the start's choice of
    /// it says so, else its type's; none known: the status
    /// window's hero's ([`Painter::hero_name`]).
    fn name_of(&self, hero: Option<u8>) -> String {
        let Some(hero) = hero else {
            return self.hero_name();
        };
        let own = self
            .live
            .chosen
            .heroes
            .iter()
            .flatten()
            .any(|c| c.status.hero == hero && c.status.own_name);
        match self.art.hero_names.get(&hero) {
            Some(name) if own => name.clone(),
            _ => self
                .assets
                .tables
                .texts
                .text(&status::hero_key(hero), &Args::new()),
        }
    }

    /// A record's level-up `leveled` laid out (E24 M4 T6, the reviewer's R2-3: any of the
    /// viewer's heroes'): [`Painter::lay_levels`] with the hero's name ([`Painter::name_of`]), its
    /// class's (the record's rules') and its large portrait (its slot's in the start's list, else
    /// its look's, else its type's: a hero hired since), the offer the record took.
    fn record_level(
        &mut self,
        leveled: &engine::Leveled,
        hosting: bool,
    ) -> Result<LevelBox, String> {
        let viewer = self.live.viewer;
        self.level_of(leveled, hosting, viewer)
    }

    /// Another human's level-up `leveled` that holds the game in the viewer's turn laid out (E24
    /// M5 T9b, design §5.42, `MCL-STUB-19` lifted: a two humans' battle's defender that won, its
    /// owner's decision's facts): as a record's ([`Painter::record_level`]), in its owner's colours
    /// (`colour`: `hero_level_up` 0x4AE42C's dialog, recorded in `seat-defend-level`), the host's to
    /// answer.
    ///
    /// # Errors
    /// Its hero's portrait past the tables'; an asset that does not decode.
    pub fn defender_level(
        &mut self,
        leveled: &engine::Leveled,
        colour: u8,
    ) -> Result<LevelBox, String> {
        self.level_of(leveled, true, colour)
    }

    /// [`Painter::record_level`]'s dialog in player `colour`'s colours.
    fn level_of(
        &mut self,
        leveled: &engine::Leveled,
        hosting: bool,
        colour: u8,
    ) -> Result<LevelBox, String> {
        let up = &leveled.up;
        let live = &self.live;
        let slot = live
            .chosen
            .heroes
            .iter()
            .position(|c| c.as_ref().is_some_and(|c| c.status.hero == up.hero));
        // The list's portrait, else its own as the view's looks give it, else its type's (E24 M6
        // T3a, MCL-Q61: a hero hired since).
        let portrait = slot
            .and_then(|s| live.kingdom.heroes.get(s))
            .map_or(leveled.portrait.unwrap_or(up.hero), |h| h.portrait);
        let portrait = self
            .assets
            .tables
            .map
            .status
            .portraits
            .get(usize::from(portrait))
            .ok_or("a level-up's hero's portrait is past the tables'")?
            .clone();
        let texts = &self.assets.tables.texts;
        let class = texts
            .known(&format!("hero-class.{}", leveled.class), &Args::new())
            .unwrap_or_default();
        let name = self.name_of(Some(up.hero));
        let one = core::slice::from_ref(up);
        let mut laid = self.lay_levels(one, &portrait, (&name, &class), colour)?;
        let mut level = laid.pop().ok_or("a level-up not laid out")?;
        level.chosen = leveled.chosen;
        // Live, a level-up the engine holds open is the host's to answer (E24 M5 T4b, design
        // §5.27): its two offers (a `LevelUpOpened`), none taken yet.
        level.hosted = hosting && leveled.chosen.is_none() && level.offers.len() == 2;
        Ok(level)
    }

    /// An event's find (E24 M4 T2a2 part B, design §5.3: `event_fire` 0x4A0ED0 after the step onto
    /// it, `grant_rewards` 0x49FA90's boxes for the hero named `hero`, the map's text in the
    /// first; the scenario's test after them): none when it does not fire for the viewer's colour
    /// or has guards (a battle: not built). *Provisional:* told once (one the map leaves after a
    /// visit has nothing more; one it keeps would give its rewards again, not built).
    fn event(&mut self, at: Pos, event: &EventBody, hero: &str) -> Result<Option<Found>, String> {
        let fires = event.players & (1 << (self.live.viewer % 8)) != 0;
        let guarded = event.message.as_ref().is_some_and(|m| m.guards.is_some());
        if !fires || guarded {
            return Ok(None);
        }
        let text = event
            .message
            .as_ref()
            .map(|m| decode_windows_1252(m.text.as_bytes()))
            .unwrap_or_default();
        let texts = &self.assets.tables.texts;
        let (boxes, gain) = finds::rewards(&event.rewards, texts, hero, &text);
        let first = boxes
            .iter()
            .map(|reward| Ok((self.pictured(&reward.told)?, reward.shows)))
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Some(Found {
            marked: None,
            at,
            first,
            again: None,
            gain,
            found: None,
            taken: None,
            event: true,
            lists: Lists::Kept,
            blocks: None,
            ask: None,
            flag: None,
            fight: None,
            walk: None,
            levels: Vec::new(),
            town: None,
            thieves: None,
            puzzle: false,
        }))
    }

    /// Whether the viewer holds the key of the colour `subclass`: a Keymaster's Tent of it with its
    /// mark.
    fn holds_key(&self, subclass: u32, facts: &Facts) -> bool {
        self.live.objects.iter().enumerate().any(|(i, object)| {
            let drawn = object.drawn.as_ref().map(|d| (d.class, d.subclass));
            let kind =
                drawn.or_else(|| objects::template(&self.art, i).map(|t| (t.class, t.subclass)));
            kind == Some((KEYMASTER, subclass))
                && facts.visits.get(i).and_then(|v| v.visited) == Some(true)
        })
    }

    /// A question's find (E24 M4 T2b2 part A1, design §5.4; *provisional*: `asks::Ask::of`, the
    /// facts at 0): object `o` at `pos` on its entrance `tile`, its map `body` (a pile's, a
    /// scroll's, an artifact's or since part A2 Pandora's Box's message, the Box's rewards), the
    /// mouse-over's `facts` (its word, the hero's mark, a Keymaster's Tent's key), the live part's
    /// owner and the viewer's kingdom (its resources, the selected hero's army and skills in the
    /// status window), a dwelling's creature by the tables' `dwelling_creatures` with its growth
    /// from `CRTRAITS.TXT`, a monster's creature's gold cost and AI value from it and the hero's
    /// power by them (part A2), its Diplomacy the situation's ([`Painter::diplomacy`]). Its box
    /// laid out of style 2 (style 1 where it asks nothing: a looted bank's, the Tree's visited or
    /// too poor, told at every visit), its answers where built ([`Painter::question`]); none for
    /// an object that asks nothing these parts build. Since E24 M4 T2d1 a dwelling of another
    /// team's flag, the viewer's colour, raised before its hire (`Ask::flags`).
    fn asked(
        &mut self,
        (pos, o): (Pos, usize),
        tile: Tile,
        body: Option<&Body>,
        facts: &Facts,
    ) -> Result<Option<Found>, String> {
        let assets = self.assets;
        let tables = assets.tables;
        let message = match body {
            Some(
                Body::Resource {
                    message: Some(m), ..
                }
                | Body::Scroll {
                    message: Some(m), ..
                }
                | Body::Artifact(Some(m))
                | Body::Pandora {
                    message: Some(m), ..
                },
            ) => Some(m),
            _ => None,
        };
        let message = message.map(|m| {
            let guards = m
                .guards
                .iter()
                .flatten()
                .flatten()
                .map(|s| Stack {
                    creature: s.creature,
                    count: i32::from(s.count),
                })
                .collect();
            (decode_windows_1252(m.text.as_bytes()), guards)
        });
        let rewards = match body {
            Some(Body::Pandora { rewards, .. }) => Some(rewards.clone()),
            _ => None,
        };
        let creature = match (tile.class, &tables.map.sound) {
            (17, Some(sound)) => usize::try_from(tile.subclass)
                .ok()
                .and_then(|s| sound.dwelling_creatures.get(s))
                .and_then(|&c| u16::try_from(c).ok()),
            _ => None,
        };
        let dwelling = match creature {
            Some(c) => Some((c, crate::texts::growth(assets.archives, c)?)),
            None => None,
        };
        let kingdom = &self.live.kingdom;
        let (army, skills) = match &kingdom.status {
            Some(Status::Hero(hero)) => (hero.army, hero.skills),
            _ => ([None; 7], [0; 4]),
        };
        // A monster's numbers and the hero's power by them (part A2).
        let (monster, power) = if tile.class == MONSTER {
            let traits = crate::texts::traits(assets.archives)?;
            let of = |c: u16| traits.get(usize::from(c)).copied().unwrap_or_default();
            let creature = u16::try_from(tile.subclass).unwrap_or(u16::MAX);
            let power = asks::power(&army, |c| of(c).value, [skills[0], skills[1]]);
            (Some(of(creature)), power)
        } else {
            (None, 0)
        };
        let key = self.holds_key(tile.subclass, facts);
        let visitor = Visitor {
            colour: self.live.viewer,
            teams: facts.teams,
            resources: kingdom.resources,
            army,
            power,
            diplomacy: self.diplomacy,
            hero: self.hero_name(),
        };
        // A Shipyard's boat tile and what stands there (E24 M6 T6a, design-m6 §6.31).
        let boat = (tile.class == hover::SHIPYARD)
            .then(|| tile.word.and_then(|w| shipyard::boat_tile(w, pos.z)))
            .flatten();
        let taken = boat.is_some_and(|at| {
            self.live.boats.iter().any(|b| b.at == at)
                || self.live.heroes.iter().any(|h| h.at == at)
        });
        let seen = Seen {
            class: [tile.class, tile.subclass],
            word: tile.word,
            owner: self.live.objects.get(o).and_then(|object| object.owner),
            visited: facts.visits.get(o).and_then(|v| v.visited) == Some(true),
            message,
            dwelling,
            monster,
            key,
            rewards,
            boat,
            taken,
        };
        let Some(ask) = Ask::of(&seen, &visitor, &tables.map.asks) else {
            return Ok(None);
        };
        self.asks(&ask, (pos, o)).map(Some)
    }

    /// `ask`'s find about object `o` on its entrance `pos` ([`Painter::asked`]; since E24 M6 T9 a
    /// Shipyard's used from afar in play, `h3_map_view::shipyard::own`): its box alone where it asks
    /// nothing, else its question.
    ///
    /// # Errors
    /// A box or the boat dialog does not lay out.
    pub(crate) fn asks(&mut self, ask: &Ask, (pos, o): (Pos, usize)) -> Result<Found, String> {
        let tables = self.assets.tables;
        if !ask.asks() {
            let shown = box_placed(ask, self.told(&ask.told(&tables.texts))?);
            return Ok(Found {
                marked: None,
                at: pos,
                first: vec![(Arc::clone(&shown), Gain::default())],
                again: Some(shown),
                gain: Gain::default(),
                found: None,
                taken: None,
                event: false,
                lists: Lists::Kept,
                blocks: None,
                ask: None,
                // A Shipyard of another team's flag before its box (E24 M6 T6a).
                flag: ask.flags().then_some((o, self.live.viewer)),
                fight: None,
                walk: None,
                levels: Vec::new(),
                town: None,
                thieves: None,
                puzzle: false,
            });
        }
        Ok(Found {
            marked: None,
            at: pos,
            first: Vec::new(),
            again: None,
            gain: Gain::default(),
            found: None,
            taken: None,
            event: false,
            lists: Lists::Kept,
            blocks: ask.beside().then_some(o),
            ask: Some(self.question(ask, o)?),
            // A dwelling of another team's flag before its hire (E24 M4 T2d1).
            flag: ask.flags().then_some((o, self.live.viewer)),
            fight: None,
            walk: None,
            levels: Vec::new(),
            town: None,
            thieves: None,
            puzzle: false,
        })
    }

    /// The notices of the screens without a decision (E24 M5 T4c, design §5.28, `MCL-STUB-7`:
    /// [`Notice::SCREENS`]), each laid out as a box of style 1 in the viewer's colours: a live
    /// view's in play (`h3_map_view::reach::Hosted::notices`).
    ///
    /// # Errors
    /// A box that does not lay out.
    pub fn notices(&mut self) -> Result<Vec<(Notice, Arc<MessageBox>)>, String> {
        let texts = &self.assets.tables.texts;
        Notice::SCREENS
            .into_iter()
            .map(|notice| Ok((notice, self.told(&Ask::Notice(notice).told(texts))?)))
            .collect()
    }

    /// `ask`'s question about object `o` laid out (E24 M4 T2b2): its box of style 2, its OK's and
    /// its Cancel's answers where built ([`Painter::answer`]); since part B a choice's box of
    /// style 7 or 10 ([`Painter::choice`]) and its second picture's answer.
    fn question(&mut self, ask: &Ask, o: usize) -> Result<Question, String> {
        let tables = self.assets.tables;
        let told = ask.told(&tables.texts);
        // A question's style 2, a notice's 1 (E24 M5 T4c: its OK alone).
        let asked = match ask.style() {
            style if style.chooses() => {
                self.choice(&told, style, ask.or(&tables.texts).as_deref())?
            }
            style => box_placed(ask, self.told_in(&told, style)?),
        };
        let yes = match ask.yes(&tables.map.finds, &tables.texts) {
            Some(reply) => Some(self.answer(reply, o)?),
            None => None,
        };
        let no = match ask.no() {
            Some(reply) => Some(self.answer(reply, o)?),
            None => None,
        };
        let second = match ask.second() {
            Some(reply) => Some(self.answer(reply, o)?),
            None => None,
        };
        Ok(Question {
            window: hosts_window(ask),
            hosted: None,
            asked,
            chooses: ask.chooses(),
            yes,
            no,
            attacker: ask.attacker(),
            second,
            shipyard: self.shipyard_dialog(ask)?,
        })
    }

    /// A Shipyard's boat dialog laid out and open as its run starts (E24 M6 T6a, design-m6
    /// §6.31: `h3_ui::shipyard` with the map's facts, `h3_map_view::shipyard::dialog`, the boat's
    /// frames its DEF's in its group, the background in the viewer's colours); none for another
    /// question.
    ///
    /// # Errors
    /// The boat's DEF in no archive.
    fn shipyard_dialog(&mut self, ask: &Ask) -> Result<Option<Arc<ShipyardOpen>>, String> {
        let Ask::Shipyard {
            visit: shipyard::Visit::Dialog { .. },
            price,
            ..
        } = ask
        else {
            return Ok(None);
        };
        let layout = &self.assets.layout.shipyard;
        let mut frames = 0;
        if let Some(def) = layout.boat(shipyard::FACTION) {
            let name = def.to_ascii_uppercase();
            self.add([name.clone()])?;
            frames = (self.batch.sprite(&name).into_iter())
                .flat_map(|sprite| &sprite.def.groups)
                .find(|g| g.id == h3_ui::shipyard::BOAT_GROUP)
                .map_or(0, |g| u32::try_from(g.frames.len()).unwrap_or(0));
        }
        let facts = shipyard::dialog(layout, frames, *price);
        let texts = shipyard::texts(&self.assets.tables.texts);
        let at = (h3_ui::shipyard::PLACE, self.live.viewer);
        let window = h3_ui::shipyard::layout(layout, &facts, &texts, at);
        Ok(Some(Arc::new(ShipyardOpen::new(window, &facts, &texts))))
    }

    /// A choice's box (E24 M4 T2b2 part B, design §5.4): `told`'s text and pictures in a box of
    /// `style` (7 or 10, `message::choice`) with `or` between the pictures, framed in the
    /// viewer's colours.
    fn choice(
        &mut self,
        told: &Told,
        style: Style,
        or: Option<&str>,
    ) -> Result<Arc<MessageBox>, String> {
        let pictures = self.pictures(told)?;
        let assets = self.assets;
        Ok(Arc::new(message::choice(
            &assets.layout.message,
            self.fonts()?,
            &told.text,
            style,
            &pictures,
            or,
            (self.live.viewer, assets.bugs),
        )))
    }

    /// An answer's `reply` about object `o` laid out (E24 M4 T2b2 part A2, *provisional*): its
    /// boxes (`grant_rewards`' in `message_box_pictures`' layout, else style 1), its next
    /// question, the object it takes.
    fn answer(&mut self, reply: Reply, o: usize) -> Result<Answer, String> {
        let boxes = reply
            .boxes
            .iter()
            .map(|r| {
                let laid = if reply.granted {
                    self.pictured(&r.told)?
                } else {
                    self.told(&r.told)?
                };
                Ok((laid, r.shows))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let then = match &reply.then {
            Some(next) => Some(Box::new(self.question(next, o)?)),
            None => None,
        };
        Ok(Answer {
            boxes,
            gain: reply.gain,
            chooses: reply.chooses,
            then,
            taken: reply.taken.map(|fade| (o, fade)),
            after: reply.after,
            reveal: reply.reveal,
            marks: reply.marks,
            fight: None,
            flag: None,
            found: None,
            boat: reply.boat,
            levels: Vec::new(),
            prize: None,
        })
    }

    /// The selected hero's level-ups' dialogs (E24 M4 T2c, design §5.5): each of the live part's
    /// level-ups of the status window's hero (*provisional*: the recording's facts) laid out
    /// ([`Painter::lay_levels`]) with the hero's name, its class's (the mouse-over's hero list), its
    /// large portrait (the status window's); none without a hero's window.
    fn level_ups(&mut self, hover: Option<&Hover>) -> Result<Vec<LevelBox>, String> {
        let assets = self.assets;
        let kingdom = &self.live.kingdom;
        let (Some(Status::Hero(status)), Selected::Hero(slot)) =
            (&kingdom.status, kingdom.selected)
        else {
            return Ok(Vec::new());
        };
        let hero = status.hero;
        let ups: Vec<_> = self
            .live
            .level_ups
            .iter()
            .filter(|up| up.hero == hero)
            .cloned()
            .collect();
        if ups.is_empty() {
            return Ok(Vec::new());
        }
        let portrait = kingdom
            .heroes
            .get(slot)
            .and_then(|h| {
                assets
                    .tables
                    .map
                    .status
                    .portraits
                    .get(usize::from(h.portrait))
            })
            .ok_or("a level-up's hero's portrait is past the tables'")?
            .clone();
        let texts = &assets.tables.texts;
        let class = hover
            .and_then(|h| h.facts().hero_list.iter().find(|(id, ..)| *id == hero))
            .and_then(|&(_, class, _)| texts.known(&format!("hero-class.{class}"), &Args::new()))
            .unwrap_or_default();
        let name = self.hero_name();
        let viewer = self.live.viewer;
        self.lay_levels(&ups, &portrait, (&name, &class), viewer)
    }

    /// Level-ups' dialogs `ups` of a hero named `name` of the class named `class` with the large
    /// portrait `portrait` (E24 M4 T2c, design §5.5; `levels::dialog`) in its owner's colours
    /// (`owner`: the viewer's, since E24 M5 T9b another human's), the layout's pictures, DEFs
    /// and fonts decoded.
    fn lay_levels(
        &mut self,
        ups: &[levels::LevelUp],
        portrait: &str,
        (name, class): (&str, &str),
        owner: u8,
    ) -> Result<Vec<LevelBox>, String> {
        let assets = self.assets;
        let texts = &assets.tables.texts;
        let layout = &assets.layout.level_up;
        let names = layout
            .dialog
            .items
            .iter()
            .chain(&layout.two)
            .chain(&layout.one)
            .filter_map(|item| match item {
                Item::Picture(p) => Some(p.picture.clone()),
                Item::Def(d) => d.def.clone(),
                Item::Button(b) => Some(b.def.clone()),
                Item::Label(l) => Some(l.font.clone()),
                _ => None,
            })
            .chain([portrait.to_owned()])
            .map(|n| n.to_ascii_uppercase())
            .collect::<Vec<_>>();
        self.add(names)?;
        Ok(ups
            .iter()
            .map(|up| {
                let shown = up.texts(texts, name, class);
                let dialog = levels::dialog(layout, up, shown, portrait, owner);
                LevelBox {
                    hosted: false,
                    level: up.level,
                    dialog: Arc::new(dialog),
                    offers: up.offers.clone(),
                    primary: up.primary,
                    chosen: None,
                }
            })
            .collect())
    }

    /// The viewer's boxes of a turn without a town (E24 M4 T2a2, design §5.3): the warning and
    /// the days left's for each of the tables' days, the player named as CLT-Q100 (b) has it (the
    /// colour's name: the viewer has no player name), the original's empty name with `--bugs
    /// original`.
    fn town(&mut self) -> Result<TownBoxes, String> {
        let assets = self.assets;
        let texts = &assets.tables.texts;
        let (player, original) = (self.live.viewer, assets.bugs == Bugs::Original);
        let lost = self.told(&finds::town_lost(texts, player, original))?;
        let left = (1..=i32::from(assets.tables.map.turn.town_days))
            .map(|days| self.told(&finds::days_left(texts, player, days, original)))
            .collect::<Result<Vec<_>, String>>()?;
        Ok(TownBoxes { lost, left })
    }

    /// Decodes the named assets not decoded yet.
    fn add(&mut self, names: impl IntoIterator<Item = String>) -> Result<(), String> {
        for name in names {
            if self.added.contains(&name) {
                continue;
            }
            let (_, data) = files::find(self.assets.archives, &name)?
                .ok_or(format!("{name}: in no archive"))?;
            self.batch.add(&name, &data).map_err(|e| e.to_string())?;
            self.added.insert(name);
        }
        Ok(())
    }

    /// The view as a draw shows it, with the buttons a walk sets, drawn into the composer's
    /// frame unless it holds that view already; what it changed recorded (E24 M3 T2b2).
    fn view(&mut self, draw: &Draw, buttons: Buttons) -> Result<&Screen, String> {
        // Compared by reference, the draw cloned only on a miss (T7b2, F1-5: a walk's path at
        // every frame).
        if self
            .shown
            .as_ref()
            .is_some_and(|(d, b)| d == draw && *b == buttons)
        {
            return Ok(self.composer.screen());
        }
        self.shown = None;
        let mut decoded = 0;
        loop {
            let scene = self.scene(draw, buttons)?;
            let composed = self.composer.compose_owned(scene, &self.batch).map(|_| ());
            self.history.push(self.composer.damage());
            match composed {
                Ok(()) => break,
                // An asset the preload did not decode (a path's arrows shown later, an object's
                // other picture): decoded now and the scene drawn again (E24 M3 T2b2: no scene's
                // names looked for a frame).
                Err(ComposeError::Missing(name))
                    if decoded < MOST_DECODED && self.decodes(&name) =>
                {
                    decoded += 1;
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        self.shown = Some((draw.clone(), buttons));
        Ok(self.composer.screen())
    }

    /// Whether the asset `name` (as a scene spells it) was not decoded and now is.
    fn decodes(&mut self, name: &str) -> bool {
        let upper = name.to_ascii_uppercase();
        !self.added.contains(&upper) && self.add([upper]).is_ok()
    }

    /// The scene a draw shows with the buttons a walk sets.
    fn scene(&mut self, draw: &Draw, buttons: Buttons) -> Result<Scene, String> {
        let base = self.base;
        self.live.moment = Moment {
            cycles: base.cycles.wrapping_add(draw.cycles),
            river_cycles: base.river_cycles.wrapping_add(draw.cycles),
            frames: base.frames.wrapping_add(draw.frames),
        };
        // The heroes a reveal brought into sight since 0 (E24 M5 T12a, MCL-Q94 (a)): their looks
        // after the live part's own, as the draw has them (an earlier draw's, a restart's, fewer).
        self.live.heroes.truncate(self.own_heroes + draw.seen.len());
        let had = self.live.heroes.len() - self.own_heroes.min(self.live.heroes.len());
        self.live.heroes.extend(draw.seen.iter().skip(had).copied());
        // The map's heroes as the draw has them (E24 M4 T1b2: a computer's moves), then the
        // selected hero as the draw has it (E24 M3 T6b1: a hero chosen is another; the one chosen
        // away from keeps the tile and facing its last draw gave it).
        for (live, hero) in self.live.heroes.iter_mut().zip(draw.heroes.iter()) {
            live.at = hero.at;
            live.facing = Facing::from_number(u8::try_from(hero.facing.number()).unwrap_or(0))
                .unwrap_or(live.facing);
        }
        match (draw.selected, self.selected) {
            (Some(index), _) => self.walk(index, draw),
            // A town chosen (no hero selected): the path cleared, the hero put back.
            (None, Some(_)) => {
                self.live.path.clone_from(&draw.path);
                self.live.walking = Walking {
                    offset: draw.offset,
                    aside: draw.aside,
                    lifted: None,
                    attacking: draw.attacking,
                    hidden: None,
                };
            }
            // No hero selected from the start: the live part's as it is.
            (None, None) => {}
        }
        // The heroes off the map (E24 M4 T5b2: a battle lost; T6, R1-5): drawn nowhere.
        self.live.left.clone_from(&draw.left);
        // The boats as the draw has them (E24 M4 T2d2): one boarded off its tile and its hero in
        // it, one left back on the water.
        if self.boats != draw.boats {
            self.live.boats.clone_from(&draw.boats.empty);
            for (hero, sailed) in self.live.heroes.iter_mut().zip(&draw.boats.sailed) {
                hero.boat = *sailed;
            }
            self.boats = Arc::clone(&draw.boats);
        }
        // The minimap as last drawn (E24 M3 T3b): its box's corner and the selected hero's tile.
        self.live.minimap = Some(Shown {
            view: draw.minimap.view,
            hero: draw.minimap.index.zip(draw.minimap.hero),
        });
        // The buttons pressed (E24 M3 T6b1).
        self.live.pressed.clone_from(&draw.pressed);
        // A computer player's turn's buttons and shield (E24 M4 T1b2).
        self.live.computer = draw.computer;
        // Another player's turn taking the input: no shield (E24 M8 T5b2c1, MCL-Q194 (b)); nor
        // under the boxes before a human's start's redraw (E24 M7 T6c3b).
        self.live.waiting = draw.waiting;
        self.live.started = draw.started;
        // The lists as last shown (E24 M3 T4b).
        if self.live.kingdom != *draw.kingdom {
            self.live.kingdom.clone_from(&draw.kingdom);
        }
        self.live.buttons = Some(buttons);
        // The status bar's hint as last shown (E24 M3 T6a1).
        self.live.hint = Some(draw.hint.clone());
        // A hot seat's view (E24 M5 T5, design §5.31): the colour shown and its explored tiles
        // since a hand-over, its cover.
        self.seated(draw.seat)?;
        self.live.covered = draw.cover;
        // The screen chat over the view (E24 M5 T5 part five, design §5.32).
        self.live.chat.clone_from(&draw.chat);
        self.live.edit.clone_from(&draw.edit);
        // The random objects' pictures a reveal named (E24 M5 T9a), the objects' owners changed
        // (E24 M4 T2d1), the objects taken off the map (E24 M4 T2a2 part B), the terrains
        // revealed (T2b2), then the minimap's own owners (T2d1).
        self.became(&draw.pictures)?;
        self.owned(&draw.owners)?;
        self.reveal(draw.revealed, (&draw.walked, &draw.fogged))?;
        self.come(&draw.added)?;
        self.taken(&draw.gone)?;
        self.minimap_owned(draw);
        let assets = self.assets;
        let z = draw.view.z;
        let index = self
            .index
            .get(usize::from(z))
            .ok_or(format!("level {z} is not on the map"))?;
        let mut scene = scene::scene_in(
            index,
            &self.art,
            &self.live,
            assets.tables,
            assets.layout,
            &self.shapes,
            draw.view,
            assets.bugs,
        )
        .map_err(|e| e.to_string())?;
        // The clip in a hidden battle's result window's slot (E24 M8, design-m8 §8.54); under a box
        // after it with its window (E24 L4).
        let clip = (draw.clip.as_ref())
            .filter(|clip| self.clips.show(clip, &mut self.batch))
            .map(|clip| scene::Draw::Dialog(clip.draw()));
        let (under, clip) = match &draw.under {
            Some(under) => {
                let draws = (under.dialog).draws(&under.shown, &assets.layout.player_palette);
                scene
                    .draws
                    .extend(draws.into_iter().map(scene::Draw::Dialog));
                (clip, None)
            }
            None => (None, clip),
        };
        scene.draws.extend(under);
        // The message box over everything (E24 M4 T1a): its shadow and its items.
        if let Some(message) = &draw.message {
            let draws = message
                .dialog
                .draws(&message.shown, &assets.layout.player_palette);
            scene
                .draws
                .extend(draws.into_iter().map(scene::Draw::Dialog));
            // A choice's frame shown (E24 M4 T2b2 part B), a level-up's (E24 M4 T2c).
            let palette = &assets.layout.message.font_palette;
            let frames = message.frame_draws(palette);
            let offers = levels::frame_draws(message, palette);
            scene
                .draws
                .extend(frames.into_iter().chain(offers).map(scene::Draw::Dialog));
        }
        // An offer's description held over it (E24 L3).
        if let Some(held) = &draw.described {
            let draws = (held.dialog).draws(&held.shown, &assets.layout.player_palette);
            scene
                .draws
                .extend(draws.into_iter().map(scene::Draw::Dialog));
        }
        scene.draws.extend(clip);
        // Town Portal's town list (E24 M6 T5e part B, design-m6 §6.28): its shadow, its items and
        // its bar.
        if let Some(gate) = &draw.gate {
            let draws = gate.draws(&assets.layout.player_palette);
            scene
                .draws
                .extend(draws.into_iter().map(scene::Draw::Dialog));
        }
        // A Shipyard's boat dialog (E24 M6 T6a, design-m6 §6.31): its shadow, its items and its
        // boat.
        if let Some(shipyard) = &draw.shipyard {
            let draws = shipyard.draws(&assets.layout.player_palette);
            scene
                .draws
                .extend(draws.into_iter().map(scene::Draw::Dialog));
        }
        Ok(scene)
    }

    /// The live part's objects standing but those `gone` (E24 M4 T2a2 part B: taken off the map,
    /// `remove_map_object` 0x4AABB0), each level's index built again for them (TRAPS: "A level's
    /// index holds for the objects it was built for"), or taken back from the last other set.
    fn taken(&mut self, gone: &Arc<Vec<usize>>) -> Result<(), String> {
        if self.gone == *gone {
            return Ok(());
        }
        for (i, object) in self.live.objects.iter_mut().enumerate() {
            if self.gone.contains(&i) {
                object.standing = true;
            }
            if gone.contains(&i) {
                object.standing = false;
            }
            // One added in play and not come yet (E24 M8 T9, R3-7).
            let waits = |a: &timeline::Added| a.object == i && !self.stood.contains(&i);
            if self.added_in_play.iter().any(waits) {
                object.standing = false;
            }
        }
        let index = match self.spare.take() {
            Some((spare, index)) if spare == *gone => index,
            _ => self.indexes()?,
        };
        let old = core::mem::replace(&mut self.index, index);
        let was = core::mem::replace(&mut self.gone, Arc::clone(gone));
        // Indexes whose minimaps were built for other owners than their looks' are not kept.
        self.spare = self.minimap_owners.take().is_none().then_some((was, old));
        Ok(())
    }

    /// The objects added in play standing once `added` holds them (E24 M8 T9, R3-7,
    /// `Draw::added`), each level's index built again for them.
    fn come(&mut self, added: &Arc<Vec<usize>>) -> Result<(), String> {
        if self.stood == *added {
            return Ok(());
        }
        for placed in &self.added_in_play {
            let i = placed.object;
            if let Some(object) = self.live.objects.get_mut(i) {
                object.standing = added.contains(&i) && !self.gone.contains(&i);
            }
        }
        self.stood = Arc::clone(added);
        self.index = self.indexes()?;
        self.spare = None;
        self.minimap_owners = None;
        Ok(())
    }

    /// The live part's objects' owners: those at 0 with `changed` over them (E24 M4 T2d1).
    fn set_owners(&mut self, changed: &Owners) {
        for (object, &owner) in self.live.objects.iter_mut().zip(&self.owners_at_0) {
            object.owner = owner;
        }
        for &(i, colour) in changed.iter() {
            if let Some(object) = self.live.objects.get_mut(i) {
                object.owner = colour;
            }
        }
    }

    /// The objects' owners as the view shows them (E24 M4 T2d1, design §5.6: `changed`, a flag
    /// raised), each level's index built again for them (TRAPS: "A level's index holds for the
    /// objects it was built for"; the other set's indexes dropped).
    fn owned(&mut self, changed: &Owners) -> Result<(), String> {
        if self.owners == *changed {
            return Ok(());
        }
        self.set_owners(changed);
        self.owners = Arc::clone(changed);
        self.index = self.indexes()?;
        self.spare = None;
        self.minimap_owners = None;
        Ok(())
    }

    /// The objects' pictures as the view shows them (E24 M5 T9a, `MCL-STUB-18` lifted:
    /// `changed`, the random objects a reveal named, over the live part's at 0), each new
    /// picture's shape loaded and its DEF decoded, each level's index built again for them (TRAPS:
    /// "A level's index holds for the objects it was built for"; the other set's indexes dropped).
    fn became(&mut self, changed: &Pictures) -> Result<(), String> {
        if self.pictures == *changed {
            return Ok(());
        }
        for &(i, _) in self.pictures.iter() {
            if let (Some(object), Some(at_0)) =
                (self.live.objects.get_mut(i), self.drawn_at_0.get(i))
            {
                object.drawn.clone_from(at_0);
            }
        }
        for (i, drawn) in changed.iter() {
            // (Its own too, which the client's profile draws, MCL-Q3: a combined artifact a relic became,
            // uncovered later, ended play with no shape for it; E24's soak.)
            for def in core::iter::once(&drawn.def).chain(&drawn.own) {
                if self.shapes.get(def).is_none() {
                    let shape = files::load_shape(self.assets.archives, def)?;
                    self.shapes.insert(def, shape);
                }
                self.add([def.to_ascii_uppercase()])?;
            }
            if let Some(object) = self.live.objects.get_mut(*i) {
                object.drawn = Some(drawn.clone());
            }
        }
        self.pictures = Arc::clone(changed);
        self.index = self.indexes()?;
        self.spare = None;
        self.minimap_owners = None;
        Ok(())
    }

    /// Each level's minimap built for the owners and the walks' tiles `draw`'s minimap shows when
    /// they are not the view's (E24 M4 T2d1: a visit's end draws the minimap with a flag raised,
    /// the view's next draw its flag; E24 M4 T4a2: a step's reveal shows on the view from the
    /// step's first frame, on the minimap at its end), the live part's owners and explored tiles
    /// the view's again after.
    fn minimap_owned(&mut self, draw: &Draw) {
        let minimap = &draw.minimap;
        let own = |owners: &Owners, walked: &Walked, fogged: &Walked| {
            (Arc::clone(owners), Arc::clone(walked), Arc::clone(fogged))
        };
        let differs = minimap.owners != draw.owners
            || minimap.walked != draw.walked
            || minimap.fogged != draw.fogged;
        let wanted = differs.then(|| own(&minimap.owners, &minimap.walked, &minimap.fogged));
        if self.minimap_owners == wanted {
            return;
        }
        let assets = self.assets;
        let (owners, walked, fogged) = wanted
            .clone()
            .unwrap_or_else(|| own(&draw.owners, &draw.walked, &draw.fogged));
        self.set_owners(&owners);
        let shown = self.explored_with(self.revealed, (&walked, &fogged));
        let view_explored = core::mem::replace(&mut self.live.explored, shown);
        for index in &mut self.index {
            index.minimap_again(
                &self.art,
                &self.live,
                assets.tables,
                assets.layout,
                assets.bugs,
            );
        }
        self.live.explored = view_explored;
        self.set_owners(&draw.owners);
        self.minimap_owners = wanted;
        self.spare = None;
    }

    /// Each level's index for the live part as it is.
    fn indexes(&self) -> Result<Vec<TileIndex>, String> {
        let assets = self.assets;
        (0..self.art.levels)
            .map(|z| {
                let z = u8::try_from(z).map_err(|_| format!("level {z}"))?;
                TileIndex::build(
                    &self.art,
                    &self.live,
                    assets.tables,
                    assets.layout,
                    &self.shapes,
                    z,
                    assets.bugs,
                )
                .map_err(|e| e.to_string())
            })
            .collect()
    }

    /// The tiles explored as the live part at 0 has them, every tile of the terrains in `mask`
    /// on both levels (E24 M4 T2b2 part A2: a Cartographer's, `reveal_terrain_mask` 0x4CA240, a
    /// bit per terrain code) and the tiles `walked` (E24 M4 T4a2: the walks'), each level's index
    /// built again for them (TRAPS: "A level's index holds for the objects it was built for"; the
    /// other set's indexes dropped).
    fn reveal(&mut self, mask: u32, (walked, fogged): (&Walked, &Walked)) -> Result<(), String> {
        if self.revealed == mask && self.walked == *walked && self.fogged == *fogged {
            return Ok(());
        }
        self.live.explored = self.explored_with(mask, (walked, fogged));
        self.revealed = mask;
        self.walked = Arc::clone(walked);
        self.fogged = Arc::clone(fogged);
        self.index = self.indexes()?;
        self.spare = None;
        self.minimap_owners = None;
        Ok(())
    }

    /// A hot seat's view `seat` shown (E24 M5 T5: `Draw::seat`): its colour and explored tiles
    /// (the live part's own for none), each level's index built again for them.
    fn seated(&mut self, seat: Option<usize>) -> Result<(), String> {
        if self.seated == seat {
            return Ok(());
        }
        let (viewer, explored) = match seat.and_then(|k| self.live.seats.get(k)) {
            Some(s) => (s.shown, s.explored.clone()),
            None => self.own.clone(),
        };
        self.live.viewer = viewer;
        self.explored = explored;
        self.live.explored = self.explored_with(self.revealed, (&self.walked, &self.fogged));
        self.index = self.indexes()?;
        self.spare = None;
        self.minimap_owners = None;
        self.seated = seat;
        Ok(())
    }

    /// The tiles the live part at 0 has explored with the terrains of `mask` and the tiles
    /// `walked` ([`Painter::reveal`]).
    fn explored_with(&self, mask: u32, (walked, fogged): (&Walked, &Walked)) -> Explored {
        let mut explored = self.explored.clone();
        if mask != 0 {
            for z in 0..self.art.levels {
                let Ok(z) = u8::try_from(z) else { continue };
                for y in 0..self.art.size {
                    for x in 0..self.art.size {
                        let at = [x, y].map(|v| i32::try_from(v).unwrap_or(i32::MAX));
                        let terrain = self.art.tile(at[0], at[1], z).map(|t| t.terrain.code);
                        if terrain.is_some_and(|code| mask >> code & 1 == 1) {
                            explored.set(at[0], at[1], z, true);
                        }
                    }
                }
            }
        }
        for tile in walked.iter() {
            explored.set(i32::from(tile.x), i32::from(tile.y), tile.z, true);
        }
        // Hidden again and not explored since (E24 M8 T9, R3-1).
        for tile in fogged.iter() {
            explored.set(i32::from(tile.x), i32::from(tile.y), tile.z, false);
        }
        explored
    }

    /// A dissolve's screen (E24 M4 T2a2 part B, design §5.3): the view of the draw before, its
    /// rectangle `step` eighths of the way to `drawn`'s (`h3_render::Screen::dissolve_rect`);
    /// since E24 M4 T2d3 the screen before an earlier dissolve's end (its own dissolve, step 8)
    /// and the rectangle blended from another draw ([`Dissolve::from`]: the back buffer's).
    fn dissolved(
        &mut self,
        drawn: &Draw,
        dissolve: &Dissolve,
        buttons: Buttons,
    ) -> Result<Screen, String> {
        let before = &dissolve.before;
        let mut screen = match &before.dissolve {
            Some(earlier) => self.dissolved(before, earlier, buttons)?,
            None => self.view(before, buttons)?.clone(),
        };
        if let Some(from) = &dissolve.from {
            let minimap = self.old_minimap(from, before);
            let old = self.view(from, buttons)?;
            screen.copy_rect(old, dissolve.rect);
            if let Some(area) = minimap {
                screen.copy_rect(old, area);
            }
        }
        let after = Draw {
            dissolve: None,
            ..drawn.clone()
        };
        let now = self.view(&after, buttons)?;
        screen.dissolve_rect(now, dissolve.rect, dissolve.step);
        Ok(screen)
    }

    /// The minimap's area (left, top, right, bottom) while a dissolve goes to the other level
    /// (E24 M6 T9, design-m6 §6.59, recorded: `cast-portal-below`): the old level's until its end,
    /// where the original draws the minimap again; the underground's button is the new level's.
    fn old_minimap(&self, from: &Draw, before: &Draw) -> Option<[i64; 4]> {
        let ([x, y], [w, h]) = (self.assets.layout.dialog.item(panels::id::MINIMAP))
            .filter(|_| from.view.z != before.view.z)
            .and_then(Item::area)?;
        let [left, top] = self.assets.layout.dialog.place;
        let (x, y) = (left.saturating_add(x), top.saturating_add(y));
        Some([x, y, x.saturating_add(w), y.saturating_add(h)].map(i64::from))
    }

    /// [`Painter::dissolved`] composed afresh, with no frame kept.
    fn dissolved_afresh(
        &mut self,
        drawn: &Draw,
        dissolve: &Dissolve,
        buttons: Buttons,
    ) -> Result<Screen, String> {
        let before = &dissolve.before;
        let mut screen = match &before.dissolve {
            Some(earlier) => self.dissolved_afresh(before, earlier, buttons)?,
            None => self.composed(before, buttons)?,
        };
        if let Some(from) = &dissolve.from {
            let old = self.composed(from, buttons)?;
            screen.copy_rect(&old, dissolve.rect);
            if let Some(area) = self.old_minimap(from, before) {
                screen.copy_rect(&old, area);
            }
        }
        let after = Draw {
            dissolve: None,
            ..drawn.clone()
        };
        let now = self.composed(&after, buttons)?;
        screen.dissolve_rect(&now, dissolve.rect, dissolve.step);
        Ok(screen)
    }

    /// A walk's part of a draw in the live part: the selected hero's tile and facing, lifted at
    /// the view's middle or on its tile, the view's offset, the path's arrows left.
    fn walk(&mut self, index: usize, draw: &Draw) {
        let live = &mut self.live;
        if let (Some(hero), Some(at)) = (live.heroes.get_mut(index), draw.hero) {
            hero.at = at.at;
            hero.facing = Facing::from_number(u8::try_from(at.facing.number()).unwrap_or(0))
                .unwrap_or(hero.facing);
        }
        live.path.clone_from(&draw.path);
        live.walking = Walking {
            offset: draw.offset,
            aside: draw.aside,
            lifted: draw.lifted.map(|[group, frame]| Lifted {
                hero: index,
                group,
                frame,
            }),
            attacking: draw.attacking,
            hidden: draw.hidden.then_some(index),
        };
    }

    /// The screen a draw, the buttons and a cursor show: the view and the panels, the cursor over
    /// them.
    pub fn screen(
        &mut self,
        drawn: &Draw,
        buttons: Buttons,
        cursor: Cursor,
    ) -> Result<Screen, String> {
        let faded = drawn.faded();
        let drawn = faded.as_ref().unwrap_or(drawn);
        let mut screen = match (&drawn.switch, &drawn.dissolve) {
            (Some(switch), _) => self.switched(drawn, *switch, buttons, false)?,
            (None, Some(dissolve)) => self.dissolved(drawn, dissolve, buttons)?,
            (None, None) => self.view(drawn, buttons)?.clone(),
        };
        self.cursor_onto(&mut screen, cursor)?;
        Ok(screen)
    }

    /// `cursor` drawn onto `screen` where it shows (E27 M5 T1b: over a host's dialog too).
    ///
    /// # Errors
    /// Its cursor's frame does not load.
    pub fn cursor_onto(&mut self, screen: &mut Screen, cursor: Cursor) -> Result<(), String> {
        let Cursor {
            kind,
            frame,
            at: [x, y],
            shown,
        } = cursor;
        if shown {
            let assets = self.assets;
            let cursor = cursor_in(
                &mut self.cursors,
                &self.batch,
                &assets.layout.cursor,
                [kind, frame],
            )?;
            cursor.draw(screen, x, y);
        }
        Ok(())
    }

    /// `message` as its buttons stand drawn onto `screen` (E24 M6 T9: a box told over a hosted
    /// window).
    ///
    /// # Errors
    /// A picture or a font of it does not decode.
    pub(crate) fn box_onto(
        &mut self,
        screen: &mut Screen,
        message: &MessageBox,
    ) -> Result<(), String> {
        let assets = self.assets;
        let players = &assets.layout.player_palette;
        let draws = message.dialog.draws(&message.shown, players);
        let from = (&mut self.batch, assets.archives);
        crate::decoded::paint(screen, &draws, from, assets.bugs)
    }

    /// `screen` widened for the window into `out` (E27 M5 T1b: a host's dialog over the map).
    pub fn widen(&self, screen: &Screen, out: &mut Vec<u32>) {
        self.widening.widen(screen, out);
    }

    /// [`Painter::screen`] composed afresh, with no frame kept (E24 M3 T2b2: the window's check
    /// of the frames it made).
    pub fn fresh(
        &mut self,
        drawn: &Draw,
        buttons: Buttons,
        cursor: Cursor,
    ) -> Result<Screen, String> {
        let faded = drawn.faded();
        let drawn = faded.as_ref().unwrap_or(drawn);
        let mut screen = match (&drawn.switch, &drawn.dissolve) {
            (Some(switch), _) => self.switched(drawn, *switch, buttons, true)?,
            // A dissolve's (E24 M4 T2a2 part B): its draws composed afresh.
            (None, Some(dissolve)) => self.dissolved_afresh(drawn, dissolve, buttons)?,
            (None, None) => self.composed(drawn, buttons)?,
        };
        if cursor.shown {
            let assets = self.assets;
            let sprite = cursor_in(
                &mut self.cursors,
                &self.batch,
                &assets.layout.cursor,
                [cursor.kind, cursor.frame],
            )?;
            sprite.draw(&mut screen, cursor.at[0], cursor.at[1]);
        }
        Ok(screen)
    }

    /// A battle's switch's screen (E24 M4 T5b2, design §5.21, *provisional*): the battle's frame
    /// it names ([`Painter::battle_frame`]; its first where its last is not known, black where
    /// neither is) or the draw's own view (composed `afresh` or not), each channel shifted down
    /// its steps (`h3_view::shell::start::faded`, `screen_fade_out` 0x6030E0's), black at
    /// [`FADE_BLACK`].
    fn switched(
        &mut self,
        drawn: &Draw,
        switch: Switch,
        buttons: Buttons,
        afresh: bool,
    ) -> Result<Screen, String> {
        let shown = match switch.battle {
            Some(n) => self
                .battle_frames
                .get(&(n, switch.ended))
                .or_else(|| self.battle_frames.get(&(n, false)))
                .cloned(),
            None => {
                let plain = Draw {
                    switch: None,
                    ..drawn.clone()
                };
                Some(if afresh {
                    self.composed(&plain, buttons)?
                } else {
                    self.view(&plain, buttons)?.clone()
                })
            }
        };
        let [w, h] = self.assets.layout.frame;
        let mut out = Screen::new(w, h, FORMAT).ok_or("the frame's side is too large")?;
        if let Some(shown) =
            shown.filter(|s| switch.shift != FADE_BLACK && (s.width(), s.height()) == (w, h))
        {
            faded(&shown, &mut out, switch.shift);
        }
        Ok(out)
    }

    /// A battle's frame `screen` a switch shows (E24 M4 T5b2): battle `n`'s first, or with
    /// `last` its last (its fade out's).
    pub fn battle_frame(&mut self, n: u32, last: bool, screen: Screen) {
        self.battle_frames.insert((n, last), screen);
    }

    /// A draw's view composed afresh, with no frame kept.
    fn composed(&mut self, drawn: &Draw, buttons: Buttons) -> Result<Screen, String> {
        let scene = self.scene(drawn, buttons)?;
        compose::compose(&scene, &self.batch, self.assets.layout.frame).map_err(|e| e.to_string())
    }

    /// [`Painter::screen`] widened into `out` (E24 M3 T2b1, T2b2, *provisional*): the view's
    /// frame widened by the table, only what changed since the frame `out` holds when the
    /// history still has it (the rectangles composed since, and its cursor's); then only what
    /// lies under the cursor cut out, drawn on and widened over it; no copy of the frame. A
    /// dissolve's step (E24 M4 T2a2 part B) widened whole, the frame then no composition's.
    pub fn frame_into(
        &mut self,
        drawn: &Draw,
        buttons: Buttons,
        cursor: Cursor,
        out: &mut Widened,
    ) -> Result<(), String> {
        if drawn.dissolve.is_some() || drawn.fading.is_some() || drawn.switch.is_some() {
            let screen = self.screen(drawn, buttons, cursor)?;
            self.widening.widen(&screen, &mut out.xrgb);
            out.held = None;
            return Ok(());
        }
        self.view(drawn, buttons)?;
        let screen = self.composer.screen();
        let now = self.history.now();
        self.rects.clear();
        let since = out.held.is_some_and(|held| {
            out.xrgb.len() == screen.pixels().len()
                && self.history.since(held, now, &mut self.rects)
        });
        if since {
            // Each pixel widened once: the compositions since repeat their strips (E24 M3 T7's
            // review, F2-7).
            drop_held(&mut self.rects);
            for rect in &self.rects {
                self.widening
                    .widen_rect(screen, rect.map(i64::from), &mut out.xrgb);
            }
        } else {
            self.widening.widen(screen, &mut out.xrgb);
        }
        out.held = Some(Held {
            composed: now,
            cursor: None,
        });
        let Cursor {
            kind,
            frame,
            at: [x, y],
            shown,
        } = cursor;
        if !shown {
            return Ok(());
        }
        let assets = self.assets;
        let sprite = cursor_in(
            &mut self.cursors,
            &self.batch,
            &assets.layout.cursor,
            [kind, frame],
        )?;
        let rect = sprite.rect(x, y);
        if let Some(mut under) = screen.cut(rect) {
            let (left, top) = (rect[0].max(0), rect[1].max(0));
            let at = |v: i32, from: i64| i32::try_from(i64::from(v) - from).unwrap_or(i32::MIN);
            sprite.draw(&mut under, at(x, left), at(y, top));
            self.widening
                .widen_onto(&under, [left, top], &mut out.xrgb, screen.width());
            let side = |v: i64| i32::try_from(v).unwrap_or(i32::MAX);
            let (w, h) = (i64::from(under.width()), i64::from(under.height()));
            out.held = Some(Held {
                composed: now,
                cursor: Some([side(left), side(top), side(left + w), side(top + h)]),
            });
        }
        Ok(())
    }

    /// Pushes to `out` what differs between two frames widened (E24 M3 T2b2): the rectangles
    /// composed between theirs and both cursors'; `false` when the history no longer has them.
    pub fn changed(&self, a: Held, b: Held, out: &mut Vec<[i32; 4]>) -> bool {
        self.history.changed(a, b, out)
    }

    /// The cursor's frame as an image (the hardware cursor's, E24 M2 T4b; since E24 M4 T1a by
    /// the mouse manager's type too).
    pub fn cursor_image(&mut self, kind: u32, frame: u32) -> Result<Image, String> {
        let assets = self.assets;
        let sprite = cursor_in(
            &mut self.cursors,
            &self.batch,
            &assets.layout.cursor,
            [kind, frame],
        )?;
        Ok(sprite.image(FORMAT))
    }
}

/// The layout's cursor's frame, read once into `cursors`: the adventure cursor's, or the default
/// one's (the mouse manager's type 0, a message box's: E24 M4 T1a).
fn cursor_in<'c>(
    cursors: &'c mut BTreeMap<[u32; 2], Sprite>,
    batch: &Batch,
    art: &CursorArt,
    [kind, frame]: [u32; 2],
) -> Result<&'c Sprite, String> {
    match cursors.entry([kind, frame]) {
        Entry::Occupied(known) => Ok(known.into_mut()),
        Entry::Vacant(new) => {
            let (def, [hx, hy]) = if kind == DEFAULT_CURSOR {
                (&art.default_def, art.default_hot)
            } else if kind == BATTLE_CURSOR {
                // The combat cursor a battle's switch sets (E24 M4 T5b2).
                (&art.battle_def, art.battle_hot)
            } else if kind == ARTIFACT_CURSOR {
                // An artifact held on the hero screen's cursor (E24 M6 T3c2b2).
                (&art.artifact_def, art.artifact_hot)
            } else {
                let hot = usize::try_from(frame)
                    .ok()
                    .and_then(|f| art.hot.get(f).copied())
                    .unwrap_or_default();
                (&art.def, hot)
            };
            let hot = (
                u32::try_from(hx).unwrap_or(0),
                u32::try_from(hy).unwrap_or(0),
            );
            let sprite = batch
                .sprite(&def.to_ascii_uppercase())
                .and_then(|s| Sprite::read(s, frame, hot, FORMAT))
                .ok_or_else(|| format!("{def}: no frame {frame}"))?;
            Ok(new.insert(sprite))
        }
    }
}

/// Pandora's Box's own text in its map body `body` (E24 M4 T6, the reviewer's R2-4: the map
/// file's, read at run time; since E24 M8 T3b a record's alone); none without one, or an empty
/// one.
fn pandora_text(body: Option<&Body>) -> Option<String> {
    match body {
        Some(Body::Pandora {
            message: Some(m), ..
        }) if !m.text.as_bytes().is_empty() => Some(decode_windows_1252(m.text.as_bytes())),
        _ => None,
    }
}

/// The question of a guarded object as its map body's (`body`) message has it (E24 M5 T6e1,
/// design §5.37, *provisional*: the map file's, read at run time as Pandora's text is; since
/// E24 M8 T3b a record's alone, play's the offer's): a pile's, a scroll's or an artifact's own
/// text, else a guarded artifact's GENRLTXT 421 with its first stack (the map's guards, not those
/// a battle left); none for another object or a message without guards.
fn guards_ask(body: Option<&Body>) -> Option<Ask> {
    let (message, artifact) = match body {
        Some(
            Body::Resource {
                message: Some(m), ..
            }
            | Body::Scroll {
                message: Some(m), ..
            },
        ) => (m, false),
        Some(Body::Artifact(Some(m))) => (m, true),
        _ => return None,
    };
    let first = message.guards.iter().flatten().flatten().next()?;
    if !message.text.as_bytes().is_empty() {
        return Some(Ask::Text(decode_windows_1252(message.text.as_bytes())));
    }
    artifact.then(|| {
        Ask::Artifact(Stack {
            creature: first.creature,
            count: i32::from(first.count),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use h3_map_view::live::Kingdom;

    /// A turn's start of `player`, a computer's with `computer`.
    fn next(player: u8, computer: bool) -> NextTurn {
        let status = if computer {
            Status::Turn(TurnStatus {
                crest: 0,
                sand: 0,
                glass: 0,
                value: 0,
            })
        } else {
            Status::Date(DateStatus { frame: 0 })
        };
        NextTurn {
            turn: Turn {
                at: 0,
                player,
                kingdom: Kingdom::default(),
                status,
                week: Calendar::Named(0),
                month: Calendar::Named(0),
                heroes: None,
                boats: None,
            },
            message: None,
            heroes: Vec::new(),
            walks: Vec::new(),
            taken: Vec::new(),
            flags: Vec::new(),
            lost: Vec::new(),
            gone: Vec::new(),
            boats: Vec::new(),
            told: timeline::Sighted::default(),
            list: None,
            towns: None,
            first: false,
            open: false,
            cover: None,
            before: None,
            days: None,
            warning: None,
        }
    }

    #[test]
    fn a_lone_human_s_turns_in_place_are_covered() {
        // E24 M5 T5 (MCL-Q73): each human's turn covered, a computer's before it told; a
        // computer's turn uncovered. The boxes a turn's start fired over its cover (E24 M7,
        // design-m7 §7.107).
        let mut turns = vec![next(1, true), next(0, false), next(0, false)];
        let message = MessageBox {
            dialog: h3_ui::ui::Dialog {
                place: [0, 0],
                shadow: None,
                items: Vec::new(),
            },
            shown: h3_ui::ui::Shown::default(),
        };
        let fired = vec![(Arc::new(message), [0, 0, 0, 0, 0, 0, 100])];
        turns[1].before = Some(Before {
            events: fired.clone(),
            ..Before::default()
        });
        cover_turns(&mut turns);
        let events = |k: usize| turns[k].cover.as_ref().map(|c| c.events.clone());
        assert_eq!((events(1), events(2)), (Some(fired), Some(Vec::new())));
        assert!(turns[1].before.is_none());
        assert!(turns[0].cover.is_none());
        assert_eq!(turns[1].cover.as_ref().map(|c| c.computers), Some(true));
        assert_eq!(turns[2].cover.as_ref().map(|c| c.computers), Some(false));
    }

    #[test]
    fn a_view_opened_covered_on_a_computer_s_turn_asks_its_human_once() {
        // E24 L6: the first human of a hot seat whose computer plays first is named as the view
        // opens; its own turn, told as the computer's is over, starts uncovered, its next covered.
        let seated = Seated {
            names: vec![(1, None), (2, None)],
            timed: false,
            computers: true,
            framed: None,
        };
        let mut open = vec![next(1, false), next(0, true)];
        open[0].cover = Some(Cover {
            replay: true,
            ..Cover::default()
        });
        assert!(covered_first(&open));
        let covers = |asked| {
            let mut told = vec![next(0, true), next(1, false), next(0, true), next(1, false)];
            seat_turns(&mut told, 1, (&seated, asked));
            [1, 3].map(|k: usize| told[k].cover.is_some())
        };
        assert_eq!((covers(true), covers(false)), ([false, true], [true, true]));
        // Once its turn came, or where the view opened on it, each is.
        open.push(next(1, false));
        assert!(!covered_first(&open) && !covered_first(&open[1..]));
    }

    #[test]
    fn a_recording_s_cover_tells_a_computer_s_turn_since_the_human_before() {
        // E24 M5 T8 (F4, R4-3): `seat-defend-*`'s turns (Red the viewer, Blue a human, Tan a
        // computer whose turn is in sight): Blue's cover after Red's turn tells none, Red's after
        // Tan's tells it; `seat-new-day-ai`'s (Blue a computer out of sight, no turn of its own
        // among them) tells it by its colour; a computer's own turn none.
        let (colours, humans) = ([0, 1, 2], [0, 1]);
        let defend = [(1, false), (2, true), (0, false)];
        assert_eq!(
            computers_told(&defend, 0, (&colours, &humans)),
            [false, false, true]
        );
        let out_of_sight = [(0, false), (0, false)];
        assert_eq!(
            computers_told(&out_of_sight, 0, (&[0, 1], &[0])),
            [true, true]
        );
        // A human recorded as a computer's (kind 5's): told as one.
        assert_eq!(
            computers_told(&[(1, true), (0, false)], 0, (&[0, 1], &[0, 1])),
            [false, true]
        );
    }

    #[test]
    fn a_timed_event_shows_its_text_over_what_it_changed() {
        // E24 M5 T8 (F4, R4-8), R-l12-3: an event's resources in its one box with its text, a loss
        // and a gain alike; without one the text is empty, never a Pandora's Box'; a text without
        // resources alone; neither, no box.
        let told = |text: &str, pictures: &[(u32, i32)]| {
            Some(Told {
                text: text.into(),
                pictures: pictures.to_vec(),
            })
        };
        let gold = [0, 0, 0, 0, 0, 0, 500];
        assert_eq!(
            event_told("An event.", gold),
            told("An event.", &[(6, 500)])
        );
        let both = [-3, 0, 0, 0, 0, 0, 500];
        assert_eq!(event_told("", both), told("", &[(0, -100_003), (6, 500)]));
        assert_eq!(event_told("A word.", [0; 7]), told("A word.", &[]));
        assert_eq!(event_told("", [0; 7]), None);
    }

    #[test]
    fn a_sample_s_length_rounds_up() {
        // E24 M5 T5: as the harness's clock (`xdd.c`): frames × 1 000 over the rate.
        let pcm = |frames: usize, rate: u32| h3_assets::wav::Pcm {
            rate,
            channels: 1,
            samples: vec![0; frames],
        };
        assert_eq!(length_of(&pcm(22_050, 22_050)), 1000);
        assert_eq!(length_of(&pcm(22_051, 22_050)), 1001);
        assert_eq!(length_of(&pcm(0, 0)), 0);
    }

    /// The live helpers' fixtures (E24 M5 T8, F3, R3-6): a hand-made mouse-over of four tiles
    /// on (5, 4) to (8, 4): a mine's entrance (object 1, class 53), a Peasants' monster (object 2),
    /// a School of War's entrance (object 3, class 107) and a resource pile (object 4, class 79);
    /// since F5 (R5-1) a town's gate on (9, 4) (object 5, class 98).
    mod live {
        use h3_map_view::asks::{Ask, Offer as AskOffer};
        use h3_map_view::engine::visits::{NO_OBJECT, Placed};
        use h3_protocol::wire::game::{
            AdventureEvent, ArmyRef, ArmySlot, ArmyStack, Choice, ChoiceKind, Offer,
            Pos as WirePos, PrimarySkill,
        };

        use super::*;

        fn pos(x: u8) -> Pos {
            Pos { x, y: 4, z: 0 }
        }

        fn tile_of(p: Pos) -> Option<Tile> {
            let (object, class, subclass, entrance) = match (p.x, p.y) {
                (5, 4) => (1, 53, 0, true),
                (6, 4) => (2, 54, 139, true),
                (7, 4) => (3, 107, 0, true),
                (8, 4) => (4, 79, 6, false),
                (9, 4) => (5, 98, 0, true),
                (10, 4) => (6, 45, 0, true),
                _ => return Some(Tile::default()),
            };
            Some(Tile {
                class,
                subclass,
                object: Some(object),
                entrance,
                word: (object == 2).then_some(12),
                ..Tile::default()
            })
        }

        fn wire(x: u8) -> WirePos {
            WirePos {
                x: u16::from(x),
                y: 4,
                level: 0,
            }
        }

        fn offer(x: u8, kind: OfferKind) -> Decision {
            Decision::Offer {
                offer: Offer {
                    hero: 0,
                    object_type: 1,
                    anchor: wire(x),
                    kind,
                },
            }
        }

        fn removed(x: u8) -> GameEvent {
            GameEvent::Adventure {
                event: AdventureEvent::ObjectRemoved {
                    object_type: 1,
                    anchor: wire(x),
                },
            }
        }

        fn visit(at: Pos, events: Vec<GameEvent>) -> engine::Visit {
            engine::Visit {
                decision: None,
                at,
                walk: 0,
                hero: 0,
                hero_type: None,
                held: engine::Held::default(),
                levels: Vec::new(),
                flag: None,
                events,
                answers: Vec::new(),
                revealed: Vec::new(),
                battle: None,
                scholar: None,
                errand: None,
            }
        }

        #[test]
        fn a_question_asked_on_its_object_and_its_owner() {
            // Another player's guarded mine (R3-3): ADVEVENT 187 by the object's owner, which the
            // cursor's tile does not give; the neutral one's 84.
            let fight = offer(
                5,
                OfferKind::Fight {
                    text: None,
                    guards: None,
                },
            );
            let theirs = |o: usize| (o == 1).then_some(3);
            let ask = asked_on(&fight, pos(5), &tile_of, &theirs);
            assert_eq!(ask, Some((1, Ask::MineOwned)));
            assert_eq!(
                asked_on(&fight, pos(5), &tile_of, &|_| None),
                Some((1, Ask::Mine))
            );
            // A School of War's choice (R3-1): its own question.
            let war = Decision::Choice {
                choice: Choice {
                    hero: 0,
                    object_type: 1,
                    anchor: wire(7),
                    kind: ChoiceKind::Primary {
                        skills: [PrimarySkill::Attack, PrimarySkill::Defense],
                        amount: 1,
                        price: Vec::new(),
                        leave: true,
                    },
                },
            };
            let school = asked_on(&war, pos(7), &tile_of, &|_| None);
            assert!(matches!(school, Some((3, Ask::School { war: true, .. }))));
            // A monster's offer on its own tile, though the walk ends on another's entrance (R3-1:
            // a guarded entrance): the monster's creature and word.
            let join = offer(6, OfferKind::Join {});
            let Some((
                2,
                Ask::Monster {
                    stack,
                    offer: asked,
                    ..
                },
            )) = asked_on(&join, pos(5), &tile_of, &|_| None)
            else {
                panic!("the monster's offer");
            };
            assert_eq!(
                (stack.creature, stack.count, asked),
                (139, 12, AskOffer::Join)
            );
            // Another offer the view does not ask on the object: a visit's notice.
            let pass = offer(8, OfferKind::Pass {});
            assert_eq!(
                asked_on(&pass, pos(8), &tile_of, &|_| None),
                Some((4, Ask::Notice(Notice::Visit)))
            );
            // A window on no object: its notice; a question on no object: none.
            let meeting = Decision::Meeting { heroes: [0, 1] };
            assert_eq!(
                asked_on(&meeting, pos(1), &tile_of, &|_| None),
                Some((NO_OBJECT, Ask::Notice(Notice::Meeting)))
            );
            // Play hosts its window in place of the notice (E24 M6 T4b4), as the army dialog's,
            // the recruit dialog's and a garrison's exchange; a visit's notice and the hero
            // screen's are boxes.
            for (notice, hosted) in [
                (Notice::Meeting, true),
                (Notice::Army, true),
                (Notice::Garrison, true),
                (Notice::Recruit, true),
                (Notice::University, true),
                (Notice::Tavern, true),
                (Notice::Trade, true),
                (Notice::HillFort, true),
                (Notice::Altar, true),
                (Notice::Market, false),
                (Notice::Visit, false),
                (Notice::Hero, false),
            ] {
                assert_eq!(hosts_window(&Ask::Notice(notice)), hosted, "{notice:?}");
            }
            let nowhere = offer(
                1,
                OfferKind::Fight {
                    text: None,
                    guards: None,
                },
            );
            assert_eq!(asked_on(&nowhere, pos(1), &tile_of, &|_| None), None);
            // A chest's choice on none too: the engine takes the chest off first (E24 M7's review,
            // item 3).
            let mut chest = war.clone();
            if let Decision::Choice { choice } = &mut chest {
                choice.anchor = wire(1);
                choice.kind = ChoiceKind::Chest {
                    gold: h3_protocol::wire::game::Amount {
                        resource: 6,
                        amount: 1_000,
                    },
                    experience: 500,
                };
            }
            assert_eq!(
                asked_on(&chest, pos(1), &tile_of, &|_| None),
                Some((
                    NO_OBJECT,
                    Ask::Chest {
                        gold: 1_000,
                        experience: 500
                    }
                ))
            );
        }

        #[test]
        fn a_visit_placed_on_its_monster_or_its_entrance() {
            // A monster's offer met on the way to the mine's entrance (R3-1): on the monster,
            // where the engine's walk ended; another decision on the walk's last tile's object.
            let walk = Move {
                tiles: vec![pos(3), pos(4), pos(5)],
                stops: Some(2),
                halt: None,
                ..Move::default()
            };
            let to_mine = visit(pos(5), Vec::new());
            let join = [(0, offer(6, OfferKind::Join {}))];
            let fight = [(
                0,
                offer(
                    5,
                    OfferKind::Fight {
                        text: None,
                        guards: None,
                    },
                ),
            )];
            let on = |open: &[(usize, Decision)]| {
                placed(&tile_of, &to_mine, std::slice::from_ref(&walk), Some(open))
            };
            assert_eq!(
                on(&join),
                Some(Placed {
                    at: pos(4),
                    object: 2,
                    class: [54, 139],
                    word: Some(12),
                    beside: false,
                })
            );
            assert_eq!(
                on(&fight).map(|p| (p.at, p.object, p.class)),
                Some((pos(5), 1, [53, 0]))
            );
        }

        #[test]
        fn a_battle_against_a_hero_is_placed_on_the_hero_whatever_its_tile() {
            // E24 M5 T8, F5, R5-1: another player's hero fought from beside on a mine's
            // entrance, or on an object's tile that is no entrance, is placed on no object (a
            // hero's class), by the battle's defender; a town's visitor on its town; the mine's
            // own guards (no defending hero) on the mine.
            let walk = Move {
                tiles: vec![pos(3), pos(4), pos(5)],
                stops: Some(2),
                halt: None,
                ..Move::default()
            };
            let fought = |x: u8, defender: Option<u16>| engine::Visit {
                battle: Some(engine::Battled {
                    started: 1,
                    ended: Vec::new(),
                    tile: Some(pos(x)),
                    guards: None,
                    defender,
                    army: None,
                    hidden: false,
                }),
                ..visit(pos(x), Vec::new())
            };
            let on = |v: &engine::Visit| {
                placed(&tile_of, v, std::slice::from_ref(&walk), Some(&[]))
                    .map(|p| (p.at, p.object, p.class, p.beside))
            };
            let hero = [engine::visits::HERO, 0];
            assert_eq!(
                on(&fought(5, Some(1))),
                Some((pos(5), NO_OBJECT, hero, true))
            );
            assert_eq!(
                on(&fought(8, Some(1))),
                Some((pos(8), NO_OBJECT, hero, true))
            );
            assert_eq!(on(&fought(9, Some(1))), Some((pos(9), 5, [98, 0], true)));
            assert_eq!(on(&fought(5, None)), Some((pos(5), 1, [53, 0], true)));
            // On bare ground as before.
            assert_eq!(
                on(&fought(1, Some(1))),
                Some((pos(1), NO_OBJECT, hero, true))
            );
            // E24 L1: a monster's zone on a monolith's entrance, on the monster; a hero on its exit
            // on no object; with the battle on no monster's tile the monolith.
            let zone = |x: u8, defender: Option<u16>| engine::Visit {
                battle: fought(x, defender).battle,
                ..visit(pos(10), Vec::new())
            };
            assert_eq!(on(&zone(6, None)), Some((pos(10), 2, [54, 139], false)));
            assert_eq!(
                on(&zone(1, Some(1))),
                Some((pos(10), NO_OBJECT, hero, true))
            );
            assert_eq!(on(&zone(5, None)), Some((pos(10), 6, [45, 0], true)));
            // The viewer's own hero on its exit (R-l1-3): met from the entrance, where the walk ended.
            let whole = Move {
                stops: None,
                ..walk.clone()
            };
            let meeting = [(0, Decision::Meeting { heroes: [0, 1] })];
            let met = visit(pos(10), Vec::new());
            let met = placed(&tile_of, &met, std::slice::from_ref(&whole), Some(&meeting));
            assert_eq!(
                met.map(|p| (p.at, p.object, p.beside)),
                Some((pos(10), 6, false))
            );
        }

        #[test]
        fn an_answer_s_facts_are_the_record_s() {
            // T7b's chest (b610aeb1): the walk's own removal (the engine took the chest at the
            // walk's end, before its choice) takes it; the answer's slots the record's. A Box
            // declined takes nothing; a monster's removal its sound.
            let slot = GameEvent::StackChanged {
                player: 0,
                at: ArmySlot {
                    army: ArmyRef::Hero { hero: 0 },
                    slot: 2,
                },
                stack: Some(ArmyStack {
                    slot: 2,
                    creature: 139,
                    count: 30,
                }),
            };
            let walked = visit(pos(8), vec![removed(8)]);
            let mut gold = Answer::default();
            as_recorded(&mut gold, (&[slot], &walked.events), &tile_of);
            assert_eq!(gold.taken, Some((4, Fade::Pickup)));
            assert!(gold.gain.slotted);
            assert_eq!(
                gold.gain.army[2].map(|s| (s.creature, s.count)),
                Some((139, 30))
            );
            let mut declined = Answer::default();
            as_recorded(&mut declined, (&[], &[]), &tile_of);
            assert_eq!((declined.taken, declined.gain.slotted), (None, false));
            let fled = [removed(6)];
            assert_eq!(
                taken_by(&tile_of, [&fled[..]].into_iter()),
                Some((2, Fade::Killfade))
            );
            assert_eq!(taken_by(&tile_of, [&[][..]].into_iter()), None);
        }
    }
}
