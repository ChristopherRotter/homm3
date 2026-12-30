//! A hidden battle in the map's window (E24 M8 T6c, `docs/epics/E24-design-m8.md` §8.39,
//! *provisional*): Quick Combat's battle (GAM-BAT-017) shows no battle screen: no battle hosted,
//! no battle sound, no fade, no combat music; its boxes over the map
//! (`h3_map_view::timeline::Hidden`).
//!
//! - **A question** (Auto Combat's, asked of the human whose side the host plays): GENRLTXT 414
//!   with the hero's name, or the offer's 130 with the price and the gold's picture
//!   (`h3_battle_client::boxes::question`'s texts, the hero its side's in the battle's first
//!   snapshot), style 2 in the viewer's colours ([`question`]). Live the window lays each out as
//!   the host tells it and plays the human's answer ([`pass`]).
//! - **The result window** over the map, not darkened (`battle_end` 0x47780F skips only the
//!   darkening): the battle client's (`h3_battle_client::results::window`) laid out from the
//!   battle's first and last `Snapshot` and its result (`results::served`), with its tune
//!   ([`result`]), its words the battle client's catalogue ([`catalogue`]); in its slot the clip
//!   the shown battle's window plays (E24 M8, design-m8 §8.54: [`clip`]).
//! - **A record's** hidden battles ([`record`]): their questions the record's `GameAsked`
//!   between the battle's start and its end, each with the answer the record shows
//!   (the next question an offer, the battle's leaving), and their result windows, all at once
//!   (the record player gives the answers, `h3_map_view::director`).
//!
//! An adapter: it reads files.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use h3_battle_client::connect::printable;
use h3_battle_client::live::Question;
use h3_battle_client::videos::Videos;
use h3_battle_client::{boxes, results};
use h3_game::GameRuleset;
use h3_map_view::engine::GameRecord;
use h3_map_view::finds::{ARTIFACT, SPELL, Told};
use h3_map_view::reach::BattleAsked;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Fight, Hidden, HiddenAsk, HiddenResult, ResultClip, Start};
use h3_protocol::wire::game::GameRecordHeader;
use h3_protocol::wire::{Observation, Outcome, ServerMessage, Side};
use h3_ui::message::MessageBox;
use h3_ui::text::Catalogue;
use h3_view::game_record::GameBattle;
use h3_view::layout::BattleLayout;
use h3_view::sound::Tune;
use h3_view::tables::Tables;

use crate::hot_seat::question_of;
use crate::paint::Painter;
use crate::window::{Session, viewing};

/// What the result window is laid out with besides the battle (the battle client's): its asset
/// tables, its layout and its catalogue ([`catalogue`]), and the archives its clip is read from.
pub(crate) type Sources<'s> = (&'s Tables, &'s BattleLayout, &'s Catalogue, &'s Videos);

/// The battle client's catalogue (`h3_battle_client::log::catalogue`: its keys over its asset
/// `tables`, its own pack, the original's of `install`'s archives and executable), whose words the
/// boxes and the result window take: the map's own catalogue holds none of the battle's keys
/// (E24 M8 T6c stage 4b: the result window over the map showed its keys).
///
/// # Errors
/// An archive or the executable missing; a key the tables do not give.
pub(crate) fn catalogue(tables: &Tables, install: &Path) -> Result<Catalogue, String> {
    let archives = h3_battle_client::lods::Lods::open(install)?;
    let exe = h3_battle_client::text::executable(install)?;
    h3_battle_client::log::catalogue(tables, &archives, &exe)
}

/// The battle client's layout from the client workspace (`layouts/battle.toml`).
///
/// # Errors
/// The file is not found or does not parse.
pub(crate) fn layout() -> Result<BattleLayout, String> {
    let path = (h3_battle_client::assets::clients_dir())
        .join("layouts")
        .join("battle.toml");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    h3_view::layout::parse_battle(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The battle of the whole game's record (`header`, `messages`) the `GameEvents` numbered `n`
/// began: the first to open after it; or the one its own snapshot `n` did (a seat's that came into
/// it).
pub(crate) fn battle_of(
    header: &GameRecordHeader,
    messages: &[ServerMessage],
    n: u32,
) -> Option<GameBattle> {
    let game = h3_view::game_record::GameRecord {
        header: header.clone(),
        messages: messages.to_vec(),
    };
    game.battles().into_iter().find(|b| b.at.opened >= n)
}

/// The battle as it ended in `battle`'s record: its last snapshot (the one before its
/// `GameEnded`, else the last).
fn end_of(battle: &GameBattle) -> Option<&Observation> {
    battle.record.ended().or_else(|| {
        battle.record.messages.iter().rev().find_map(|m| match m {
            ServerMessage::Snapshot { observation, .. } => Some(observation),
            _ => None,
        })
    })
}

/// The battle `s`'s record numbers `battle` with its snapshots, from the record of whoever fights it
/// (E24 L2, R-l2-2, `Session::fought`: another human's of a hot seat, whom a computer attacks while
/// the viewer's view waits); none where that record opens none after it.
///
/// # Errors
/// The record does not read.
pub(crate) fn fought_in(s: &dyn Session, battle: u32) -> Result<Option<GameBattle>, String> {
    let (record, n) = s.fought(battle)?;
    Ok(battle_of(&record.header, &record.messages, n))
}

/// [`fought_in`] from the record of whom its question is asked (`Session::asked_in`).
///
/// # Errors
/// The record does not read.
fn asks_in(s: &dyn Session, battle: u32) -> Result<Option<GameBattle>, String> {
    let (record, n) = s.asked_in(battle)?;
    Ok(battle_of(&record.header, &record.messages, n))
}

/// The end of the hidden battle whose boxes are `boxes` given with them at the map's `ms` (E24 M8
/// T6c): its result window as `given` lays it out, else that it has none (E24 L2, R-l2-2: the map
/// goes on all the same).
pub(crate) fn end(boxes: &mut Option<Hidden>, given: Option<&Hidden>, ms: u32) {
    if let Some(boxes) = boxes {
        // Its end's questions, its window and the boxes after it (E24 L4).
        *boxes = given.cloned().unwrap_or_default();
        boxes.over = boxes.result.is_none().then_some(ms);
    }
}

/// `question`'s box over the map (E24 M8 T6c): its text the battle client's (the hero its side's
/// in `battle`'s first snapshot, its name through the battle client's `catalogue`), laid out by
/// `painter` in `framed`'s colours (none: the viewer's), at `at`; `answer` the record's.
///
/// # Errors
/// The box's fonts or the gold's DEF are not decoded.
fn question(
    painter: &mut Painter<'_>,
    (question, battle, framed): (Question, Option<&GameBattle>, Option<u8>),
    catalogue: &Catalogue,
    (at, answer): (u32, Option<bool>),
) -> Result<HiddenAsk, String> {
    let text = battle
        .and_then(|b| {
            let own = b.record.first_snapshot()?;
            let types = &b.record.header.manifest.keys.hero_types;
            Some(boxes::question(question, own, types, catalogue, ("", [0, 0])).0)
        })
        .unwrap_or_default();
    let price = match question {
        Question::Offer { price } => Some(price),
        Question::Retreat => None,
    };
    Ok(HiddenAsk {
        at,
        dialog: painter.hidden_question(&text, price, framed)?,
        answer,
    })
}

/// The clip of the window's `tune` (`h3_view::clip::of`) from the archives `videos`, in the slot
/// `layout` gives (E24 M8, design-m8 §8.54); none where they lack it, as the original leaves the
/// slot bare then.
///
/// # Errors
/// It does not read, or is no clip the viewer decodes.
fn clip(
    painter: &mut Painter<'_>,
    (videos, layout): (&Videos, &BattleLayout),
    tune: Tune,
) -> Result<Option<ResultClip>, String> {
    let of = h3_view::clip::of(tune);
    if !std::iter::once(of.start)
        .chain(of.looped)
        .all(|name| videos.has(name))
    {
        return Ok(None);
    }
    let mut open = |name: &str| {
        let timing = painter.open_clip(name, || videos.read(name))?;
        Ok::<_, String>((name.to_owned(), timing))
    };
    Ok(Some(ResultClip {
        start: open(of.start)?,
        looped: of.looped.map(open).transpose()?,
        at: layout.result.clip,
    }))
}

/// The boxes `told` of a battle's end after its result window, their pictures of the box's type
/// `kind` (9 a spell's, 8 an artifact's), laid out over the map (E24 L4: `message_box_pictures`
/// 0x4F7690, as the shown battle's).
///
/// # Errors
/// A picture's file is in no archive or does not decode.
fn boxes_after(
    painter: &mut Painter<'_>,
    told: &[h3_view::eagle_eye::Told],
    kind: u32,
) -> Result<Vec<Arc<MessageBox>>, String> {
    let number = |frame: u32| i32::try_from(frame).unwrap_or(i32::MAX);
    (told.iter())
        .map(|t| {
            painter.pictured(&Told {
                text: t.text.clone(),
                pictures: (t.pictures.iter())
                    .map(|p| (kind, number(p.frame)))
                    .collect(),
            })
        })
        .collect()
}

/// `battle`'s result window over the map at `at` (E24 M8 T6c): the battle client's, laid out from
/// its first and last snapshot and its result, the creatures' values by `rules`' (none: not
/// known here), in `framed`'s colours (none: the viewer's), its files decoded, its clip opened ([`clip`];
/// one that fails warned of, the slot bare, as the battle client's), no question; nothing before its
/// end. Since E24 L4 (design-last §9.43) with the boxes after it: Eagle Eye's message, then the
/// captured artifacts' (`battle_end` 0x477951, 0x47795D).
///
/// # Errors
/// A file of it is in no archive or does not decode.
fn result(
    painter: &mut Painter<'_>,
    (tables, layout, catalogue, videos): Sources<'_>,
    (battle, rules): (&GameBattle, Option<&GameRuleset>),
    (at, framed): (u32, Option<u8>),
) -> Result<Hidden, String> {
    let (Some(opening), Some(end), Some((_, outcome))) = (
        battle.record.first_snapshot(),
        end_of(battle),
        battle.at.ended,
    ) else {
        return Ok(Hidden::default());
    };
    let outcome = results::served(opening, (end, Some(end)), outcome);
    let assets = painter.assets();
    let laid = results::Sources {
        manifest: &battle.record.header.manifest,
        tables,
        ruleset: rules.map(GameRuleset::battle),
        catalogue,
        layout,
        bugs: assets.bugs,
    };
    let framed = framed.unwrap_or_else(|| painter.viewer());
    let (window, tune) = results::window(&laid, opening, &outcome, framed);
    painter.decode_dialog(&window)?;
    let clip = clip(painter, (videos, layout), tune).unwrap_or_else(|e| {
        eprintln!(
            "the result window's clip: {}; its slot stays bare",
            printable(&e)
        );
        None
    });
    let learned = results::eagle_eye(&laid, opening, &outcome, ("", [0, 0]));
    let taken = results::captured(&laid, (opening, &outcome), &battle.captured);
    let mut after = boxes_after(painter, &learned, SPELL)?;
    after.extend(boxes_after(painter, &taken, ARTIFACT)?);
    let result = HiddenResult {
        at,
        dialog: Arc::new(window),
        track: tune.file().to_owned(),
        clip: clip.map(Arc::new),
    };
    Ok(Hidden {
        asks: Vec::new(),
        result: Some(result),
        after,
        over: None,
    })
}

/// A pass of the window over the hidden battle `asked` at the map's millisecond `ms` (E24 M8
/// T6c, live): the human's answer the map gave played by the host (`Session::answer_hidden`, kept
/// with the host's facts); a question the host asked and the map was not told laid out and told
/// it (`Replay::hidden_ask`); whether the battle is over (its result then laid out at the return,
/// [`fought`]). The session's frames are read by the window's tick.
///
/// # Errors
/// The host's; the box does not lay out; the record does not read.
pub(crate) fn pass(
    s: &mut dyn Session,
    (painter, catalogue): (&mut Painter<'_>, &Catalogue),
    (start, replay): (&mut Start, &mut Replay),
    asked: BattleAsked,
    ms: u32,
    lines: &mut Vec<String>,
) -> Result<bool, String> {
    let battle = asked.battle;
    if let Some(answer) = replay.hidden_asked().filter(|a| a.battle == battle) {
        s.answer_hidden(answer.ok)?;
        replay.add_hidden_answer(&answer);
        start.add_hidden_answer(&answer);
        lines.push(format!(
            "{ms} ms: the hidden battle's question {} answered {}",
            answer.k,
            if answer.ok { "OK" } else { "Cancel" }
        ));
    }
    let counted = |facts: &[(u32, usize)]| facts.iter().filter(|&&(b, _)| b == battle).count();
    let host = start.host.as_ref();
    let told = host.map_or(0, |h| h.hidden.iter().filter(|(b, _)| *b == battle).count());
    let answered = host.map_or(0, |h| counted(&h.hidden_answers));
    if told == answered
        && let Some(asked_now) = s.hidden_question()
    {
        let asks = asks_in(s, battle)?;
        let framed = viewing(s, battle);
        let asked = (asked_now, asks.as_ref(), framed);
        let ask = question(painter, asked, catalogue, (ms, None))?;
        replay.hidden_ask(battle, &ask);
        start.add_hidden_ask(battle, &ask);
        lines.push(format!(
            "{ms} ms: the hidden battle asks {asked_now:?} over the map"
        ));
    }
    Ok(s.fight_over())
}

/// The result window of the hidden battle `battle` the session's record ended, at the map's `ms`
/// (E24 M8 T6c, live: [`result`] with play's rules); none before its end.
///
/// # Errors
/// The record does not read; a file of the window is in no archive or does not decode.
pub(crate) fn fought(
    s: &dyn Session,
    painter: &mut Painter<'_>,
    sources: Sources<'_>,
    battle: u32,
    ms: u32,
) -> Result<Option<Hidden>, String> {
    let Some(fought) = fought_in(s, battle)? else {
        return Ok(None);
    };
    let framed = viewing(s, battle);
    result(painter, sources, (&fought, Some(s.rules())), (ms, framed)).map(Some)
}

/// The box of `question` the viewer's hidden battle `battle` of `s` waits on, which its view opened on
/// ([`crate::window::unseen`]).
///
/// # Errors
/// The record does not read; the box does not lay out.
pub(crate) fn asked(
    s: &dyn Session,
    painter: &mut Painter<'_>,
    catalogue: &Catalogue,
    (battle, asked): (u32, Question),
) -> Result<Arc<MessageBox>, String> {
    let record = s.whole_record()?;
    let fought = battle_of(&record.header, &record.messages, battle);
    // A server's seat alone ([`crate::window::unseen`]), so in the viewer's own colours.
    let asked = (asked, fought.as_ref(), None);
    question(painter, asked, catalogue, (0, None)).map(|ask| ask.dialog)
}

/// The result window of that battle over (its slot bare); none where the record tells no end of it.
///
/// # Errors
/// As [`fought`]'s.
pub(crate) fn ended(
    s: &dyn Session,
    painter: &mut Painter<'_>,
    sources: Sources<'_>,
    battle: u32,
) -> Result<Option<Arc<MessageBox>>, String> {
    let record = s.whole_record()?;
    let Some(fought) = battle_of(&record.header, &record.messages, battle) else {
        return Ok(None);
    };
    let result = result(painter, sources, (&fought, Some(s.rules())), (0, None))?;
    Ok(result.result.map(|result| result.dialog))
}

/// The viewer's hero that won the hidden battle `battle` of the session's record and the artifacts it
/// took of the hero it beat (E24 L4); none for another end.
///
/// # Errors
/// The record does not read.
pub(crate) fn spoils(s: &dyn Session, battle: u32) -> Result<Option<(u16, Vec<u16>)>, String> {
    let won = fought_in(s, battle)?.and_then(|fought| {
        let viewer = fought.record.first_snapshot()?.viewer;
        let hero = fought.at.heroes[usize::from(viewer == Side::Defender)]?;
        Some((hero, fought.captured))
    });
    Ok(won.filter(|(_, taken)| !taken.is_empty()))
}

/// A whole game's record's hidden battles' boxes laid into `start` (E24 M8 T6c, the record
/// player's): each hidden fight's (a find's, an answer's, a defended walk's) questions and result
/// window from the record's `file` ([`record_boxes`]), at once.
///
/// # Errors
/// The record or the battle client's sources do not read; a box does not lay out.
pub(crate) fn record(
    painter: &mut Painter<'_>,
    start: &mut Start,
    file: crate::paint::Record<'_>,
) -> Result<(), String> {
    let path = file.path;
    // The colours a hot seat's defended ones show in (E24 L2, R-l2-4: [`Start::viewing`]).
    let walks = start.turns.iter().flat_map(|t| &t.walks);
    let defended = walks.flat_map(|w| &w.defends).map(|d| d.battle);
    let viewed: Vec<(u32, u8)> = defended
        .filter_map(|n| start.viewing(n).map(|colour| (n, colour)))
        .collect();
    let mut fights: Vec<&mut Fight> = Vec::new();
    for found in &mut start.finds {
        fights.extend(found.fight.as_mut());
        if let Some(asked) = &mut found.ask {
            asked_fights(asked, &mut fights);
        }
    }
    let mut defends: Vec<_> = (start.turns.iter_mut())
        .flat_map(|t| t.walks.iter_mut())
        .flat_map(|w| w.defends.iter_mut())
        .filter(|d| d.hidden.is_some())
        .collect();
    fights.retain(|f| f.hidden.is_some());
    if fights.is_empty() && defends.is_empty() {
        return Ok(());
    }
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let record =
        h3_map_view::engine::parse(&text).map_err(|e| format!("{}: {e:?}", path.display()))?;
    let tables = h3_battle_client::assets::load(
        &h3_battle_client::assets::clients_dir().join("assets"),
        h3_battle_client::assets::ALL,
    )?;
    let layout = layout()?;
    let texts = catalogue(&tables, file.install)?;
    let videos = Videos::open(file.install);
    let sources = (&tables, &layout, &texts, &videos);
    // The creatures' values, for the winner's experience in the window (E24 L4).
    let manifest = &record.header.manifest;
    let ids: Vec<String> = manifest.packs.iter().map(|p| p.id.clone()).collect();
    let rules = h3_files::adventure::load_rules(file.packs, &ids, &manifest.profile)
        .map_err(|e| format!("{}: {e}", file.packs.display()))?;
    let record = (&record, &rules);
    for fight in fights {
        let battle = (fight.battle, None);
        fight.hidden = Some(record_boxes(painter, sources, record, battle)?);
    }
    for defend in &mut defends {
        let viewing = viewed.iter().find(|(n, _)| *n == defend.battle);
        let battle = (defend.battle, viewing.map(|&(_, colour)| colour));
        defend.hidden = Some(record_boxes(painter, sources, record, battle)?);
    }
    Ok(())
}

/// The fights `asked`'s answers begin (its OK's, its Cancel's, its second's and the questions
/// they ask next), added to `fights`.
fn asked_fights<'q>(
    asked: &'q mut h3_map_view::timeline::Question,
    fights: &mut Vec<&'q mut Fight>,
) {
    let h3_map_view::timeline::Question {
        yes, no, second, ..
    } = asked;
    for answer in [yes, no, second].into_iter().flatten() {
        fights.extend(answer.fight.as_mut());
        if let Some(then) = &mut answer.then {
            asked_fights(then, fights);
        }
    }
}

/// The questions the host asked in the messages between `n` and `until`, in order, each with the
/// answer the record shows (a retreat's OK where the offer follows it, or where it is the last and
/// the viewer's side retreated, `left` false; an offer's where it is the last and the side
/// surrendered, `left` true). Since E24 M8 T9 (R6-5) those asked in reply to the seat's own answer
/// too, which carry its number: an offer always does.
pub(crate) fn asked_in(
    messages: &[ServerMessage],
    (n, until): (u32, u32),
    left: &dyn Fn(bool) -> bool,
) -> Vec<(Question, bool)> {
    let asked: Vec<Question> = (messages.iter())
        .filter_map(|m| match m {
            ServerMessage::GameAsked {
                n: at, question, ..
            } if *at > n && *at < until => Some(question_of(*question)),
            _ => None,
        })
        .collect();
    (asked.iter().enumerate())
        .map(|(k, &q)| {
            let next = asked.get(k + 1);
            let answer = match q {
                Question::Retreat => match next {
                    Some(next) => matches!(next, Question::Offer { .. }),
                    None => left(false),
                },
                Question::Offer { .. } => next.is_none() && left(true),
            };
            (q, answer)
        })
        .collect()
}

/// The hidden battle `n`'s boxes as the whole game's `record` shows them (E24 M8 T6c): its
/// questions between its start and its end, each answered as the record shows ([`asked_in`]), and
/// its result window, all at 0.
///
/// # Errors
/// A box does not lay out.
fn record_boxes(
    painter: &mut Painter<'_>,
    sources: Sources<'_>,
    (record, rules): (&GameRecord, &GameRuleset),
    (n, framed): (u32, Option<u8>),
) -> Result<Hidden, String> {
    let fought = battle_of(&record.header, &record.messages, n);
    let ended = fought.as_ref().and_then(|b| b.at.ended);
    let until = ended.map_or(u32::MAX, |(e, _)| e);
    let viewer = fought
        .as_ref()
        .and_then(|b| b.record.first_snapshot())
        .map(|o| o.viewer);
    // The viewer's side left the battle so (a retreat, else a surrender).
    let left = |surrendered: bool| match ended.map(|(_, o)| o) {
        Some(Outcome::Retreat { side }) => !surrendered && Some(side) == viewer,
        Some(Outcome::Surrender { side }) => surrendered && Some(side) == viewer,
        _ => false,
    };
    let catalogue = sources.2;
    let mut asks = Vec::new();
    for (q, answer) in asked_in(&record.messages, (n, until), &left) {
        asks.push(question(
            painter,
            (q, fought.as_ref(), framed),
            catalogue,
            (0, Some(answer)),
        )?);
    }
    let result = match &fought {
        Some(fought) => result(painter, sources, (fought, Some(rules)), (0, framed))?,
        None => Hidden::default(),
    };
    Ok(Hidden { asks, ..result })
}
