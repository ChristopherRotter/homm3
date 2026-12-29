//! What the game holds of the viewer's as its view opens (E24 M8 T8a, `docs/epics/E24-design-m8.md`
//! §8.50 step 3, *provisional*), over a server: a seat re-taken by a client that kept nothing, a view
//! opened again after a re-join its messages did not go on from ([`Session::anew`]). The original has
//! none of it: its lost machine never comes back.
//!
//! - **A battle open** ([`Session::open_battle`]): the map has no walk of its to hand it over at, so
//!   it is hosted first, as the map's hand-over hosts one ([`super::talk`]), and the view opens
//!   after it. A hidden one (Quick Combat) shows nothing: its question is answered with its Cancel,
//!   and its end waited for, the window pumped meanwhile.
//! - **A decision open** is the view's to ask at its start (E24 M8 T10, [`super::opened`]), but for one
//!   no box of the map can ask (stub: `MCL-STUB-93`, a town's own window, whose town screen is not
//!   open): every walk and End Turn would be refused, so it is answered at once with its
//!   closing answer, a line in play's report.

use std::path::Path;

use h3_battle_client::audio::HostSound;
use h3_battle_client::folder;
use h3_battle_client::game_seat::GameSeat;
use h3_map_view::clock::ClockArt;
use h3_map_view::notice;
use h3_protocol::wire::game::Decision;
use h3_sdl::{Event, Window};

use super::talk::{self, Talk};
use super::{Options, POLL_MS, Session, host_ms};
use crate::battles::{self, Battles, Samples};
use crate::play::End;
use crate::sounds;

/// The most decisions answered as a view opens (a level-up opens the next).
const DECISIONS: usize = 64;

/// What came of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Before {
    /// Nothing (more): the view opens.
    Nothing,
    /// The game went on: the view is to be set up from where it stands now.
    Went,
    /// Play ended in it.
    Ended(End),
}

/// The battle and the decision the session `s` holds as its view opens (the module's text), in the
/// host's window and on its sound with the window's `options`, at most until `stop_ns` on the
/// window's clock; what happened to `lines`.
///
/// # Errors
/// As the map's hand-over's: the battle does not load, a frame does not show, the session's.
pub(crate) fn before(
    options: &Options,
    s: &mut dyn Session,
    (win, sound): (&mut Window, &mut Option<HostSound>),
    stop_ns: Option<u64>,
    lines: &mut Vec<String>,
) -> Result<Before, String> {
    if let Some((battle, hidden)) = s.open_battle() {
        lines.push(format!(
            "a battle open as the view opens (the record's events {battle}){}",
            if hidden { ", hidden" } else { "" }
        ));
        let ended = if hidden {
            unseen(s, win, stop_ns, lines)?
        } else {
            fought(options, s, (&mut *win, sound), (battle, stop_ns), lines)?
        };
        if let Some(end) = ended {
            return Ok(Before::Ended(end));
        }
        if !s.reopens() {
            s.returned(host_ms(win))?;
            s.battle_ran(host_ms(win));
        }
        return Ok(Before::Went);
    }
    let closed = close_open(s, (host_ms(win), false), lines)?;
    Ok(if closed {
        Before::Went
    } else {
        Before::Nothing
    })
}

/// The battle numbered `battle` hosted in the window to its result window's OK, or until the seat's
/// messages began anew; how play ended in it, if it did.
fn fought(
    options: &Options,
    s: &mut dyn Session,
    (win, sound): (&mut Window, &mut Option<HostSound>),
    (battle, stop_ns): (u32, Option<u64>),
    lines: &mut Vec<String>,
) -> Result<Option<End>, String> {
    let packs = h3_battle_client::assets::packs_dir();
    let keys = folder::to_read(options.keys.as_deref(), folder::KEYS)?;
    let mut list = Battles::live(&packs, &options.install, keys.as_deref())?;
    list.draws = s.record()?.1.picks.unwrap_or_default();
    let tables = crate::files::load_tables(&options.map)?;
    let archive_bytes = crate::files::read_archives(&options.install)?;
    let archives = crate::files::parse_archives(&archive_bytes)?;
    let texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    // The chat's sounds, as the map's library decodes them.
    let art = &tables.map.clock;
    let samples = match sound {
        Some(_) => samples(&options.install, art, lines)
            .map_err(|why| lines.push(format!("sound: {why}; not played")))
            .unwrap_or_default(),
        None => Samples::new(),
    };
    let seat = s.battle(host_ms(win), battle).ok_or_else(|| {
        format!("the battle open as the view opens is not held (the record's events {battle})")
    })?;
    let run = battles::Run {
        unattended: options.run.is_some(),
        by_hand: options.by_hand,
        drawn_cursor: options.drawn_cursor,
        stop_ns,
    };
    // The chat the view before left, over the battlefield (E24 M8, design-m8 §8.55), and back to
    // the view that opens after it.
    let began = host_ms(win);
    let kept = s.chat(began);
    let mut talk = Talk::new(s, (&texts, art, &samples), (&kept, 0), began);
    let mut serve = |seat: &mut GameSeat, now: u64, typed| talk.pass(s, (seat, now), typed);
    let (lent, shown) = battles::host_game(
        win,
        &mut list,
        (battle, seat, None),
        &mut serve,
        (sound.take(), run),
        &samples,
        lines,
    )?;
    *sound = lent;
    let now = host_ms(win);
    s.keep_chat(talk.left(now), 0, now);
    let closed = shown.outcome.as_ref();
    lines.push(format!(
        "the battle hosted before the view, {} frames shown, {}",
        shown.frames,
        closed.map_or_else(|| "not closed".to_owned(), |o| format!("closed: {o}")),
    ));
    if shown.quit {
        return Ok(Some(End::Quit));
    }
    Ok((shown.outcome.is_none() && !shown.left).then_some(End::MainMenu))
}

/// The chat's sounds (`art`'s) of the installation at `install`, decoded; one it lacks a line in
/// `lines`.
fn samples(install: &Path, art: &ClockArt, lines: &mut Vec<String>) -> Result<Samples, String> {
    let bytes = sounds::read_archives(install)?;
    let archives = sounds::parse_archives(&bytes)?;
    Ok(talk::samples(art, |name| {
        sounds::decode(&archives, &sounds::stem(name))
            .unwrap_or_else(|| Err(format!("{name}: not in the sound archives")))
            .map_err(|why| lines.push(format!("sound: {why}; not played")))
            .ok()
    }))
}

/// The hidden battle waited for until its end, its question answered with its Cancel; how play
/// ended meanwhile, if it did.
fn unseen(
    s: &mut dyn Session,
    win: &mut Window,
    stop_ns: Option<u64>,
    lines: &mut Vec<String>,
) -> Result<Option<End>, String> {
    loop {
        s.tick(host_ms(win))?;
        lines.extend(s.notes());
        if s.reopens() || s.fight_over() {
            return Ok(None);
        }
        if let Some(question) = s.hidden_question() {
            s.answer_hidden(false)?;
            lines.push(format!(
                "the hidden battle's {question:?} open as the view opens: answered Cancel"
            ));
        }
        if stop_ns.is_some_and(|stop| win.ticks_ns() >= stop) {
            return Ok(Some(End::MainMenu));
        }
        if win.wait(POLL_MS).contains(&Event::Quit) {
            return Ok(Some(End::Quit));
        }
    }
}

/// The viewer's decisions open answered at the host's `now` (the module's text): those the view
/// cannot ask at its start, or `every` one (its box did not lay out); a line in `lines` each;
/// whether the game took one.
///
/// # Errors
/// The session's.
// stub: MCL-STUB-93 (a town's window open as the view opens)
pub(crate) fn close_open(
    s: &mut dyn Session,
    (now, every): (u64, bool),
    lines: &mut Vec<String>,
) -> Result<bool, String> {
    let mut closed = false;
    for _ in 0..DECISIONS {
        let waits = s.waits();
        let open = s
            .decision()
            .filter(|d| every || !super::opened::asked(d, waits));
        let Some(decision) = open else { break };
        let level = matches!(decision, Decision::LevelUp { .. });
        let refused = if level {
            (!s.answer_default()?).then(|| "not the seat's to answer now".to_owned())
        } else {
            match notice::closing(&decision) {
                Some(answer) => s.answer(now, answer)?,
                None => Some("no answer closes it".to_owned()),
            }
        };
        let what = if level { "level-up" } else { "decision" };
        let what = format!("a {what} open as the view opens, which no box of it asks");
        match refused {
            None => lines.push(format!("{what}: answered with its default")),
            Some(why) => {
                lines.push(format!("{what}: {why}"));
                break;
            }
        }
        closed = true;
    }
    Ok(closed)
}
