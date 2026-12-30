//! The turn's end and the next day (E24 M4 T1a, *provisional*; `docs/epics/E24-design.md` §5.1):
//! the tables' `[map.turn]`, End Turn's question's text and the week's and the month's message's
//! (`player_turn_start` 0x4CC7D0 at 0x4CCAE5, ArrayTxt's records as `arraytxt_load` 0x5B9CC0
//! copies them), the keys and families they name. The timeline (`crate::timeline`) opens the boxes
//! and plays the turn's change; the adapter lays the boxes out (`h3_ui::message`) with the texts
//! given here. Since E24 M4 T1b2 (design §5.2) what a turn's facts give the timeline of the map's
//! heroes: those standing ([`placed`]) and a computer player's walks in sight ([`walks`]); since
//! E24 M4 T4c (design §5.16) a record's ([`record_heroes`], [`record_walks`]).

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_ui::text::{Args, Catalogue};
use serde::Deserialize;

use h3_map::model::Pos;
use h3_protocol::wire::game::StepEnd;

use crate::engine::{OtherEnd, OtherStep, OtherTurn};
use crate::live::{
    Calendar, Date, DateStatus, Facing, LiveBoat, LiveHero, Selected, Status, Turn, TurnStatus,
};
use crate::timeline::{Before, Direction, End, Hero, Steps};

/// The turn's numbers and sounds (the tables' `[map.turn]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnArt {
    /// How long a new turn asks the date's status window for, ms (`player_turn_start`'s
    /// `status_window_set_kind(1, 3000)`).
    pub asked: u32,
    /// The week's message's sound (`newweek.wav`).
    pub week: String,
    /// A month's first week's (`newmonth.wav`).
    pub month: String,
    /// The week of the Deity's two creatures (the Imp, 42, and the Familiar, 43: ArrayTxt 135's
    /// names). Test tooling's alone since E24 M5 T4c (a recording's week, [`Calendar::Special`]):
    /// play's are the record's ([`Calendar::Deity`]).
    pub deity: [u16; 2],
    /// The days a player with heroes and no town has to take one (`scenario_condition_met`
    /// 0x4F2CE0: the player's +0x3D −1 become 7; E24 M4 T2a2, design §5.3).
    pub town_days: u8,
    /// A computer player's turn's music (E24 M4 T4c, design §5.1: one of `AITheme0` to
    /// `AITheme2`, `random_between(1, 3)` − 1 at the computer's start; the client's turn by
    /// turn, *provisional*); none, no music asked.
    #[serde(default)]
    pub computer: Vec<String>,
    /// A hot seat's hand-over's sound (E24 M5 T5, design §5.31: `NewWeek.wav`,
    /// `covered_view_new_week` 0x4CA840's `play_sound_file`, on any day).
    pub cover: String,
    /// The longest the start waits for it after the cover's OK, ms (`wait_for_sample` 0x59A4C0
    /// with −1: 4 000).
    pub wait: u32,
    /// How long the cover asks the date's status window for, ms (0x4CA8B6: 9 999 999).
    pub covered: u32,
}

/// The string catalogue's keys the turn shows (`clients/text/keys.toml`); the names are the
/// `week-name`, `month-name` and `creature` families' ([`week_key`], [`month_key`]).
pub const KEYS: [&str; 12] = [
    "map.turn.attacked",
    "map.turn.end",
    "map.turn.hand-over",
    "map.turn.load",
    "map.turn.month",
    "map.turn.month-creature",
    "map.turn.new",
    "map.turn.plague",
    "map.turn.under-attack",
    "map.turn.week",
    "map.turn.week-creature",
    "map.turn.week-deity",
];

/// A normal week's names (`random_between(0, 14)` at 0x4C87A6; the catalogue's `week-name`
/// family).
pub const WEEK_NAMES: u16 = 15;

/// A normal month's names (`random_between(0, 9)` at 0x4C8FCC; `month-name`).
pub const MONTH_NAMES: u16 = 10;

/// The key of a normal week's name `n` (ArrayTxt's record 43 + n, `random_between(0, 14)` at
/// 0x4C87A6).
#[must_use]
pub fn week_key(n: u16) -> String {
    format!("week-name.{n}")
}

/// The key of a normal month's name `n` (ArrayTxt's record 32 + n, `random_between(0, 9)` at
/// 0x4C8FCC).
#[must_use]
pub fn month_key(n: u16) -> String {
    format!("month-name.{n}")
}

/// Whether `date` is a week's first day but the game's first (`player_turn_start` 0x4CCAE5, as
/// the date's window's 0x450EB4): the week's message shows, the week's picture in the window.
#[must_use]
pub fn starts_week(date: Date) -> bool {
    date.day == 1 && !(date.week == 1 && date.month == 1)
}

/// The week's message's sound on `date` (0x4CCAE5): a month's first week's `newmonth.wav`, else
/// `newweek.wav`.
#[must_use]
pub fn sound(art: &TurnArt, date: Date) -> &str {
    if date.week == 1 {
        &art.month
    } else {
        &art.week
    }
}

/// End Turn's question while a hero can still move (GENRLTXT 56, a box of style 2).
#[must_use]
pub fn question(texts: &Catalogue) -> String {
    texts.text("map.turn.end", &Args::new())
}

/// The questions before the game is left by N and by L, in [`crate::timeline::screens::Leave`]'s order
/// (E24 L11: GENRLTXT 68 and 69, boxes of style 2).
#[must_use]
pub fn leaves(texts: &Catalogue) -> [String; 2] {
    ["map.turn.new", "map.turn.load"].map(|key| texts.text(key, &Args::new()))
}

/// A hot seat's hand-over's text (E24 M5 T5, design §5.31: GENRLTXT 14 at 0x4C7807, with the
/// human's hot-seat name as set up: a default `Player` the colour's name, the caller's).
#[must_use]
pub fn hand_over(texts: &Catalogue, name: &str) -> String {
    texts.text("map.turn.hand-over", &Args::new().text("player", name))
}

/// What a computer's attack on a hot seat's human attacks (E24 M5 T6c, design §5.34: the word of
/// `adventure_battle` 0x4AE1C5 to 0x4AE1ED).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attacked {
    /// A town (a siege, whoever defends it).
    Town,
    /// A hero (on the map, or a town's visitor fought alone).
    Hero,
    /// Anything else: a garrison, a human's guarded mine (MCL-Q80).
    Garrison,
}

/// A computer's attack on a hot seat's human's text (E24 M5 T6c, design §5.34: GENRLTXT 48 at
/// 0x4AE21D with the defender's owner's `name` and the word of what is attacked).
#[must_use]
pub fn under_attack(texts: &Catalogue, name: &str, kind: Attacked) -> String {
    let context = match kind {
        Attacked::Town => "town",
        Attacked::Hero => "hero",
        Attacked::Garrison => "garrison",
    };
    let word = texts.text("map.turn.attacked", &Args::new().context(context));
    texts.text(
        "map.turn.under-attack",
        &Args::new().text("player", name).text("kind", &word),
    )
}

/// A hot seat's human's name as its hand-over shows it (E24 M5 T5, design §5.31:
/// `player_display_name` 0x4BADB0's code at 0x4C7755): its own, or for none or a default `Player`
/// (any case) its colour's name; the first letter upper-cased of either, written back into the
/// player's record (`crt_toupper` 0x4C77EB, a plain letter's; E24 M6 T9: a typed name's too).
#[must_use]
pub fn seat_name(texts: &Catalogue, colour: u8, name: Option<&str>) -> String {
    match name {
        Some(name) if !name.eq_ignore_ascii_case("player") => {
            let mut name = String::from(name);
            if let Some(first) = name.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            name
        }
        _ => crate::finds::colour(texts, i32::from(colour)),
    }
}

/// The week's or the month's message on `date` (none on another day; 0x4CCAE5): on a month's
/// first week with a normal week the month's (a normal month ArrayTxt 130 with its name, a
/// creature's 131 with the creature's singular name, its first letter upper-cased (0x618B5F),
/// twice, the Plague 132), else the week's (a normal week 133 with its name, a creature's 134 with
/// the creature's name so, twice, the Deity's 135 with its first creature's name twice, `growth`
/// (its creature record's +0x44, the Imp's) signed, its second's name and `growth` again). Since
/// E24 M5 T4c (design §5.29) a record's week of the Deity ([`Calendar::Deity`]) names the engine's
/// creatures and growth; `art`'s `deity` and `growth` are a recording's alone (test tooling's:
/// [`Calendar::Special`]).
#[must_use]
pub fn message(
    texts: &Catalogue,
    art: &TurnArt,
    (date, week, month): (Date, Calendar, Calendar),
    growth: i32,
) -> Option<String> {
    if !starts_week(date) {
        return None;
    }
    let name = |key: String| texts.text(&key, &Args::new());
    let creature =
        |c: u16| upper_first(&texts.text(&format!("creature.{c}"), &Args::new().count(1)));
    let text = match (date.week == 1, week, month) {
        (true, Calendar::Named(_), Calendar::Named(n)) => {
            let args = Args::new().text("name", &name(month_key(n)));
            texts.text("map.turn.month", &args)
        }
        (true, Calendar::Named(_), Calendar::Creature(c)) => {
            let args = Args::new().text("creature", &creature(c));
            texts.text("map.turn.month-creature", &args)
        }
        (true, Calendar::Named(_), Calendar::Special) => {
            texts.text("map.turn.plague", &Args::new())
        }
        (_, Calendar::Named(n), _) => {
            let args = Args::new().text("name", &name(week_key(n)));
            texts.text("map.turn.week", &args)
        }
        (_, Calendar::Creature(c), _) => {
            let args = Args::new().text("creature", &creature(c));
            texts.text("map.turn.week-creature", &args)
        }
        (_, Calendar::Special, _) => deity(texts, art.deity.map(Some), growth),
        (_, Calendar::Deity { creatures, bonus }, _) => {
            // An upgrade the level lacks named as its creature (*provisional*: none in the
            // original's one building of the kind).
            let [first, second] = creatures;
            deity(texts, [first, second.or(first)], i32::from(bonus))
        }
    };
    Some(text)
}

/// The Deity's week's text (ArrayTxt 135): its `creatures`' names as the creature table holds them
/// (*provisional*: the reading names no upper-casing for the Deity's; none known, empty) and its
/// `growth` signed.
fn deity(texts: &Catalogue, creatures: [Option<u16>; 2], growth: i32) -> String {
    let [first, second] = creatures.map(|c| {
        c.map(|c| texts.text(&format!("creature.{c}"), &Args::new().count(1)))
            .unwrap_or_default()
    });
    let args = Args::new()
        .text("creature", &first)
        .text("growth", &format!("{growth:+}"))
        .text("other", &second);
    texts.text("map.turn.week-deity", &args)
}

/// `name` with its first letter upper-cased (`toupper` of its first byte, 0x618B5F: an ASCII
/// letter's alone).
fn upper_first(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        let mut out = String::from(first.to_ascii_uppercase());
        out.push_str(chars.as_str());
        out
    })
}

#[cfg(test)]
mod tests;

/// A hero of the live part on its tile and facing, as the timeline holds it.
fn hero_of(h: &LiveHero) -> Hero {
    Hero {
        at: h.at,
        facing: way(h.facing),
    }
}

/// The live part's facing as the timeline's direction.
fn way(facing: Facing) -> Direction {
    Direction::ALL[usize::from(facing.number()) % Direction::ALL.len()]
}

/// The map's heroes `turn`'s facts hold standing (E24 M4 T1b2, *provisional*: the tables name no
/// hero), each by its index among the live part's `map` heroes at 0 (the timeline's
/// [`crate::timeline::Start::heroes`]): the only one of the same owner and class. None for a table
/// without them (T1a's).
///
/// # Errors
/// A hero standing that matches no map hero or several, one whose boat changed, or boats other
/// than the map's `boats` at 0 (a boat's move is not built).
pub fn placed(
    map: &[LiveHero],
    boats: &[LiveBoat],
    turn: &Turn,
) -> Result<Vec<(usize, Hero)>, String> {
    if turn.boats.as_ref().is_some_and(|b| b != boats) {
        return Err(format!(
            "the turn at {} ms: a boat moved (not built)",
            turn.at
        ));
    }
    let Some(standing) = &turn.heroes else {
        return Ok(Vec::new());
    };
    standing
        .iter()
        .map(|h| {
            let same: Vec<usize> = map
                .iter()
                .enumerate()
                .filter(|(_, m)| (m.owner, m.class) == (h.owner, h.class))
                .map(|(i, _)| i)
                .collect();
            match same[..] {
                [i] if map[i].boat == h.boat => Ok((i, hero_of(h))),
                [_] => Err(format!(
                    "the turn at {} ms: a hero's boat changed (not built)",
                    turn.at
                )),
                _ => Err(format!(
                    "the turn at {} ms: {} map heroes of owner {} and class {}",
                    turn.at,
                    same.len(),
                    h.owner,
                    h.class
                )),
            }
        })
        .collect()
}

/// The last computer's window a human's turn was read under (E24 M7 T6c3b, design-m7 §7.48): its
/// start's boxes open before its redraw (`player_turn_start` 0x4CC7D0's events), so the facts read
/// in that millisecond show another colour's turn window (kind 5) still; none for any other turn
/// (a computer's own window names its colour).
#[must_use]
pub fn before_start(turn: &Turn) -> Option<TurnStatus> {
    match turn.status {
        Status::Turn(status) if status.crest != u32::from(turn.player) => Some(status),
        _ => None,
    }
}

/// The least value of a computer's turn window (`status_other_turn_create` 0x453250: 1 000 plus
/// its heroes' maximum movement points; design §5.1).
const COMPUTER_VALUE: i32 = 1_000;

/// What a human's turn read under its start's boxes shows before them ([`before_start`]; E24 M7
/// T6c3b): the last computer's window as its last step drew it (the sand and the glass shown: the
/// value read is the human's, 0, which no step has applied yet; recorded, `turn-town-visit`) and
/// the facing of that colour's first hero on the map then ([`Before::facing`]), the boxes the
/// adapter's; none for any other turn.
#[must_use]
pub fn before(turn: &Turn) -> Option<Before> {
    let status = before_start(turn)?;
    let facing = (turn.heroes.iter().flatten())
        .find(|h| u32::from(h.owner) == status.crest)
        .map(|h| h.facing);
    Some(Before {
        status: Some(TurnStatus {
            value: status.value.max(COMPUTER_VALUE),
            ..status
        }),
        last: None,
        facing,
        events: Vec::new(),
        opening: false,
    })
}

/// The window of the turn of the player of `colour`, a `human`'s or a computer's, as its panel is
/// built (`status_other_turn_create` 0x453250: its crest, the sand and the glass at 0; E24 M7,
/// design-m7 §7.107): the value a computer's least, no hero's points told (MCL-Q43); a human's 0.
#[must_use]
pub fn window(colour: u8, human: bool) -> TurnStatus {
    TurnStatus {
        crest: u32::from(colour),
        sand: 0,
        glass: 0,
        value: if human { 0 } else { COMPUTER_VALUE },
    }
}

/// The window the turns before a human's leave (E24 M7, design-m7 §7.107): `last` the one of the
/// player whose turn began last, `shown` the one drawn. That player's own drawn (its turn in
/// sight) stays as its last step left it; another player's is the same panel given the new crest
/// and an empty glass, its sand going on (`status_other_turn_step` 0x4536F0:
/// `status_window_other_turn` 0x415F20 builds none while one shows), but in a server's game
/// (`anew`), where each turn's message builds it again (1016, 0x405F53); any other window gives
/// way to it.
#[must_use]
pub const fn left(last: TurnStatus, shown: Option<&Status>, anew: bool) -> TurnStatus {
    match shown {
        Some(Status::Turn(drawn)) if drawn.crest == last.crest => *drawn,
        Some(Status::Turn(drawn)) if !anew => TurnStatus {
            sand: drawn.sand,
            ..last
        },
        _ => last,
    }
}

/// `turn` as its start draws it (E24 M7 T6c3b): one read under its start's boxes
/// ([`before_start`]) is a human's, its window the date's at its first frame as the start's redraw
/// builds it, its selection the start's own (since E24 M7 T8b `player_turn_start`'s whatever the
/// facts hold: [`crate::live::Kingdom::turn_selection`]); any other as read.
#[must_use]
pub fn started(turn: &Turn) -> Turn {
    let mut turn = turn.clone();
    if before_start(&turn).is_some() {
        turn.status = Status::Date(DateStatus { frame: 0 });
        turn.kingdom.selected = turn.kingdom.turn_selection();
    }
    turn
}

/// A computer player's walks in the turn `turns[at]` (E24 M4 T1b2, *provisional*: M4's scripted
/// walks; Part B the engine's moves): none unless its window is another player's (kind 5). Its one
/// walking hero (its kingdom's selected one: the map's only hero of its colour; since E24 M5 T6c
/// with several, the one of the selected hero's type by `types`, each map hero's type, the
/// mouse-over's facts') and its steps, the recording's `hero` lines (`lines`,
/// [`crate::sequence::Sequence::heroes`]) from the turn's millisecond to the next turn's.
///
/// # Errors
/// A computer's turn with none selected, or with a selected hero the map does not hold by its
/// colour (and its type among several).
pub fn walks(
    turns: &[Turn],
    at: usize,
    (map, types): (&[LiveHero], &[u8]),
    lines: &[(u32, Hero)],
) -> Result<Vec<Steps>, String> {
    let Some(turn) = turns
        .get(at)
        .filter(|t| matches!(t.status, Status::Turn(_)) && before_start(t).is_none())
    else {
        return Ok(Vec::new());
    };
    let own: Vec<usize> = map
        .iter()
        .enumerate()
        .filter(|(_, h)| h.owner == turn.player)
        .map(|(i, _)| i)
        .collect();
    let walking = match (turn.kingdom.selected, &own[..]) {
        (Selected::Hero(slot), &[hero]) if turn.kingdom.heroes.len() == 1 => Some((hero, slot)),
        (Selected::Hero(slot), _) => turn.kingdom.heroes.get(slot).and_then(|chosen| {
            own.iter()
                .copied()
                .find(|&i| types.get(i) == Some(&chosen.portrait))
                .map(|hero| (hero, slot))
        }),
        _ => None,
    };
    let Some((hero, slot)) = walking else {
        return Err(format!(
            "the computer's turn at {} ms: {} heroes of its colour on the map, {} in its \
             kingdom (its selected one by its type is built)",
            turn.at,
            own.len(),
            turn.kingdom.heroes.len()
        ));
    };
    let end = turns.get(at.saturating_add(1)).map_or(u32::MAX, |t| t.at);
    let steps = lines
        .iter()
        .filter(|(t, _)| (turn.at..end).contains(t))
        .map(|&(_, h)| h)
        .collect();
    Ok(vec![Steps {
        hero,
        came: None,
        slot,
        steps,
        unseen: Vec::new(),
        out: Vec::new(),
        sea: Vec::new(),
        ends: Vec::new(),
        seen: None,
        defends: Vec::new(),
        glass: Vec::new(),
    }])
}

/// A record's heroes matched with the live part's map heroes at 0 (E24 M4 T4c): each one the
/// record's start shows (`shown`, by its id) with the map hero on its tile, by its index.
#[must_use]
pub fn record_heroes(shown: &[(u16, Pos)], map: &[LiveHero]) -> Vec<(u16, usize)> {
    shown
        .iter()
        .filter_map(|&(id, at)| Some((id, map.iter().position(|h| h.at == at)?)))
        .collect()
}

/// Another player's turn in a record as the timeline's walks (E24 M4 T4c, design §5.16,
/// *provisional*): each walk's hero by `ids` ([`record_heroes`]; since E24 M8 T5b3 one the
/// record's start does not show by its look as it came into sight, [`Steps::came`], and its
/// loss by its type, [`End::gone`]), its place in the computer's
/// kingdom the order its heroes first walk in (the turn's table's), its steps, each facing from the
/// one tile to the other, into the viewer's sight and out of it alike (E24 L6, MCL-Q44 (a):
/// `step_seen` 0x480000), those out of it by their places ([`Steps::out`]); a hero out of a garrison
/// (no tile it left) taken unseen onto its tile, facing as told there (E24 M8 T10), else as the
/// timeline's hero did (E24 M4 T6, R1-8); a step's boarding or landing (E24 M4 T4c2) kept by its
/// place. Since E24 M4 T6 each of its moves' ends
/// (R1-3, R1-5: [`crate::timeline::End`], by the steps kept), with the objects the record takes,
/// removes or flags after it, each by its anchor's index `object_at` gives (none: left out), and
/// the heroes it takes off the map; and the record's judgement of what the viewer sees (R1-2,
/// [`Steps::seen`]: the hero's tile at its choice where its first step's start is seen, at a
/// move's end where it has a step: the original asks both its tiles, 0x4806EA and 0x48070D).
///
/// # Errors
/// A walk's hero the record's start does not show without its look, a step between tiles that
/// are not neighbours.
pub fn record_walks(
    other: &OtherTurn,
    ids: &[(u16, usize)],
    map: &[LiveHero],
    object_at: &dyn Fn(Pos) -> Option<usize>,
) -> Result<Vec<Steps>, String> {
    let mut order: Vec<u16> = Vec::new();
    let objects = |at: &[Pos]| at.iter().filter_map(|&at| object_at(at)).collect();
    // A move's end after `after` of the walk's steps kept, whether the viewer sees it.
    let end_of = |end: &OtherEnd, (after, seen): (usize, bool)| End {
        after,
        message: end.message,
        taken: (end.taken.iter())
            .filter_map(|&(at, fade)| object_at(at).map(|o| (at, o, fade)))
            .collect(),
        removed: objects(&end.removed),
        flags: (end.flagged.iter())
            .filter_map(|&(at, colour)| object_at(at).map(|o| (o, colour)))
            .collect(),
        lost: map_heroes(&end.lost, ids),
        gone: end.gone.clone(),
        boats: end.boats.clone(),
        told: end.told.clone(),
        seen,
    };
    // Each walking hero's last facing, by its record id.
    let mut facings: Vec<(u16, Direction)> = Vec::new();
    other
        .walks
        .iter()
        .map(|walk| {
            // What the turn told before its first step in sight (E24 M8 T9): no hero's walk.
            if walk.bare() {
                return Ok(Steps {
                    hero: usize::MAX,
                    came: None,
                    slot: 0,
                    steps: Vec::new(),
                    unseen: Vec::new(),
                    out: Vec::new(),
                    sea: Vec::new(),
                    ends: walk.ends.iter().map(|e| end_of(e, (0, false))).collect(),
                    seen: Some(false),
                    defends: Vec::new(),
                    glass: walk.glass.clone(),
                });
            }
            // A hero come into sight since the start (E24 M8 T5b3): its map hero the timeline's
            // as the walk begins.
            let known = ids.iter().find(|(id, _)| *id == walk.hero);
            let hero = match (known, walk.came) {
                (Some(&(_, hero)), _) => hero,
                (None, Some(_)) => usize::MAX,
                (None, None) => {
                    return Err(format!(
                        "a record's hero {} walks in sight: not shown at the start, no look told",
                        walk.hero
                    ));
                }
            };
            let slot = order
                .iter()
                .position(|&id| id == walk.hero)
                .unwrap_or_else(|| {
                    order.push(walk.hero);
                    order.len() - 1
                });
            let mut facing = facings
                .iter()
                .rev()
                .find(|(h, _)| *h == walk.hero)
                .map(|&(_, f)| f)
                .or_else(|| map.get(hero).map(|h| hero_of(h).facing))
                .or_else(|| walk.came.map(|c| hero_of(&c.hero).facing))
                .unwrap_or(Direction::ALL[0]);
            let mut steps = Vec::new();
            let (mut unseen, mut out) = (Vec::new(), Vec::new());
            let mut sea = Vec::new();
            // The steps kept before each of the record's (the hourglass's levels by them too: E24 L6).
            let mut kept = Vec::with_capacity(walk.steps.len() + 1);
            for step in &walk.steps {
                kept.push(steps.len());
                sea.extend(step.sea.map(|boat| (steps.len(), boat)));
                facing = match step.from.zip(step.to) {
                    Some((from, to)) => Direction::between(from, to).ok_or_else(|| {
                        format!("a record's step from {from:?} to {to:?}: no neighbours")
                    })?,
                    None => {
                        unseen.push(steps.len());
                        step.facing.map_or(facing, way)
                    }
                };
                if step.unseen == Some(StepEnd::To) {
                    out.push(steps.len());
                }
                steps.extend(step.to.map(|at| Hero { at, facing }));
            }
            kept.push(steps.len());
            facings.push((walk.hero, facing));
            // One the host showed chosen the viewer sees (E24 L6).
            let starts = |s: &OtherStep| s.from.is_some() && s.unseen != Some(StepEnd::From);
            let chosen = walk.chosen || walk.steps.first().is_some_and(starts);
            let glass = (walk.glass.iter())
                .map(|&(after, level)| (kept.get(after).copied().unwrap_or(steps.len()), level))
                .collect();
            let ends = (walk.ends.iter())
                .map(|end| {
                    let after = kept.get(end.after).copied().unwrap_or(steps.len());
                    end_of(end, (after, end.after > 0 || chosen))
                })
                .collect();
            Ok(Steps {
                hero,
                came: walk.came,
                slot,
                steps,
                unseen,
                out,
                sea,
                ends,
                seen: Some(chosen),
                defends: Vec::new(),
                glass,
            })
        })
        .collect()
}

/// The map's heroes of the record's heroes `heroes` by `ids` ([`record_heroes`]), those it does
/// not show left out.
#[must_use]
pub fn map_heroes(heroes: &[u16], ids: &[(u16, usize)]) -> Vec<usize> {
    heroes
        .iter()
        .filter_map(|id| ids.iter().find(|(i, _)| i == id).map(|&(_, index)| index))
        .collect()
}
