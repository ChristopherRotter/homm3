//! What a window's pass shows of the eliminations and of the game's end (E24 M8 T8b,
//! `docs/epics/E24-design-m8.md` §8.50 steps b3 and b4, *provisional*): each fact the session tells
//! ([`Session::told`]) laid out by `h3_map_view::ending` and told over the map
//! (`Replay::say_box`), the last town's warning at an End Turn before the turn's change
//! (`Replay::warn_turns`); once the session's view ends ([`Session::leaving`]) and everything told
//! before has been shown, the end's own box, then the view left. A view that waits as its end comes
//! by another's move shows the walks it missed before these boxes (E24 M8, design-m8 §8.64,
//! *provisional*: it has no turn of its own left to show them at).

use std::sync::Arc;

use h3_contracts::PlayerId;
use h3_game::GameRuleset;
use h3_map_view::ending::{Fact, Notice, Words};
use h3_map_view::engine::Creatures;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Start, Unplayable};
use h3_protocol::wire::game::{GameObservation, GameResult};
use h3_ui::message::MessageBox;
use h3_ui::text::Args;

use crate::paint::Painter;
use crate::window::Session;

/// Why a view ends by the game's word ([`Session::leaving`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Leaving {
    /// The game is over: the end's box, then the view left.
    Over(GameResult),
    /// The viewer is out of a server's game that goes on: its box shown, the view left (MCL-Q151).
    Eliminated,
    /// The viewer is out of a hot seat's game: its map stays until its End Turn
    /// (`ADV-QUIRK-62`), its timer stopped.
    Out,
}

/// A view's end as its window's passes bring it about.
#[derive(Debug, Default)]
pub(crate) struct Ending {
    /// The facts of an End Turn left to the next pass.
    queue: Vec<Fact>,
    /// The turn's timer held.
    held: bool,
    /// The walks the view missed asked of the map, before the boxes of its end.
    walked: bool,
    /// The end's box told, or none to tell.
    told: bool,
    /// Why Save's screen does not open, by the key of its words, to say.
    saveless: Option<&'static str>,
}

impl Ending {
    /// Save chosen in a game that keeps none: why, by the key of its words, said at the next pass.
    pub(crate) const fn saveless(&mut self, key: &'static str) {
        self.saveless = Some(key);
    }

    /// Whether the walks the view missed show before its end's boxes, or did.
    pub(crate) const fn walked(&self) -> bool {
        self.walked
    }
}

/// What a pass did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pass {
    /// Nothing.
    On,
    /// Told the map something: the frames made ahead are made again.
    Said,
    /// The view ends once what was told before has been shown: asked again soon.
    Ends,
    /// The view is left.
    Left(Leaving),
}

/// The view's parts a pass works on: its painter, its loop and its start (the headless check's).
pub(crate) type View<'v, 'p> = (&'v mut Painter<'p>, &'v mut Replay, &'v mut Start);

/// The words of `s`'s view given to `ask`: a player's name the painter's by its colour, a
/// creature's number the game's rules'; none before its first view.
fn words<T>(
    s: &dyn Session,
    painter: &Painter<'_>,
    ask: impl FnOnce(&Words<'_>) -> T,
) -> Option<T> {
    let view = s.view()?;
    let viewer = (&view, s.rules(), s.player());
    let game = (s.online(), s.clock().is_some());
    Some(words_of(viewer, game, painter, ask))
}

/// [`words`] of the viewer's view, the game's rules and the viewer; whether the game is a server's and
/// whether its turns are timed.
pub(crate) fn words_of<T>(
    (view, rules, player): (&GameObservation, &GameRuleset, PlayerId),
    (online, timed): (bool, bool),
    painter: &Painter<'_>,
    ask: impl FnOnce(&Words<'_>) -> T,
) -> T {
    let creatures = Creatures::new(rules);
    let colour = |k: u8| view.players.get(usize::from(k)).map_or(k, |p| p.colour);
    ask(&Words {
        texts: &painter.assets().tables.texts,
        view,
        viewer: player.raw(),
        online,
        timed,
        name: &|k| painter.named(colour(k)),
        creature: &|handle| creatures.number(handle),
    })
}

/// What another player's machine tells over the window open on `s` at once
/// ([`Session::told_over`]; E24 M6 T9), with its box.
pub(crate) fn over(s: &mut dyn Session, painter: &Painter<'_>) -> Option<(Fact, Notice)> {
    let fact = s.told_over()?;
    let notice = words(s, painter, |w| w.fact(&fact))?;
    Some((fact, notice))
}

/// `dialog` told over the map at `t`, `closes` its own time and what its close adds
/// (`h3_map_view::timeline::HostBox`); kept for the headless check.
fn say(
    (replay, start): (&mut Replay, &mut Start),
    t: u32,
    dialog: Arc<MessageBox>,
    closes: (Option<u32>, [i32; 7]),
) {
    let said = replay.say_box(t, dialog, closes);
    start
        .host
        .get_or_insert_with(Default::default)
        .boxes
        .push(said);
}

/// A pass over `s` at the map's `t` (after the change shown; the clock's own millisecond `now`):
/// what the session told since laid over the map, the view's end brought on.
///
/// # Errors
/// A box that does not lay out; the map cannot be played on.
pub(crate) fn pass(
    s: &mut dyn Session,
    (painter, replay, start): View<'_, '_>,
    (t, now): (u32, u32),
    ending: &mut Ending,
    lines: &mut Vec<String>,
) -> Result<Pass, String> {
    let mut facts = std::mem::take(&mut ending.queue);
    facts.extend(s.told(false));
    let mut did = saved(
        s,
        (&mut *painter, &mut *replay, &mut *start),
        t,
        &mut ending.saveless,
        lines,
    )?;
    let me = s.player().raw();
    let out = |fact: &Fact| matches!(fact, Fact::Defeated { player, .. } if *player == me);
    if s.waits()
        && (s.leaving().is_some() || facts.iter().any(out))
        && !std::mem::replace(&mut ending.walked, true)
    {
        let walks = replay.show_walks(t, None);
        let host = start.host.get_or_insert_with(Default::default);
        host.walks.push(walks);
        did = Pass::Said;
    }
    let boxes = words(s, painter, |w| {
        let facts = w.boxes(facts);
        let told = |fact: Fact| (w.fact(&fact), fact);
        facts.into_iter().map(told).collect::<Vec<_>>()
    });
    for (notice, fact) in boxes.unwrap_or_default() {
        let dialog = painter.notice_box(&notice)?;
        let closes = (notice.ms, notice.adds);
        say((&mut *replay, &mut *start), t, dialog, closes);
        lines.push(format!("{t} ms: told: {fact:?}"));
        did = Pass::Said;
    }
    let Some(leaving) = s.leaving() else {
        return Ok(did);
    };
    if !std::mem::replace(&mut ending.held, true)
        && let Some(clock) = start.clock.as_mut()
    {
        replay.timer_hold(t);
        clock.holds.push((t, None));
        did = Pass::Said;
    }
    if leaving == Leaving::Out || did == Pass::Said {
        return Ok(did);
    }
    let unplayable = |(t, why): (u32, Unplayable)| format!("at {t} ms: {why}");
    if !replay.settled(now).map_err(unplayable)? {
        return Ok(Pass::Ends);
    }
    if std::mem::replace(&mut ending.told, true) {
        return Ok(Pass::Left(leaving));
    }
    if let Leaving::Over(result) = leaving {
        let end = words(s, painter, |w| w.end(result));
        let (told, won) = end.unwrap_or_default();
        let how = if won { "won" } else { "lost" };
        lines.push(format!("{t} ms: the game is over, {how}: {:?}", result.why));
        if let Some(told) = told {
            let dialog = painter.told_box(&told)?;
            say((&mut *replay, &mut *start), t, dialog, (None, [0; 7]));
            return Ok(Pass::Said);
        }
    }
    Ok(Pass::Left(leaving))
}

/// A server's game's save told (E24 M8, design-m8 §8.63): GENRLTXT 351 over the map once the server
/// made the one asked ([`Session::saved`]), or why there is none, `saveless` the key of those for a
/// game that keeps none.
///
/// # Errors
/// The box does not lay out.
fn saved(
    s: &mut dyn Session,
    (painter, replay, start): View<'_, '_>,
    t: u32,
    saveless: &mut Option<&'static str>,
    lines: &mut Vec<String>,
) -> Result<Pass, String> {
    let told = s.saved().or_else(|| saveless.take().map(Err));
    let Some(told) = told else {
        return Ok(Pass::On);
    };
    let texts = &painter.assets().tables.texts;
    let text = told.unwrap_or_else(|key| texts.text(key, &Args::new()));
    let dialog = painter.plain(&text)?;
    let said = replay.say_box(t, dialog, (None, [0; 7]));
    let host = start.host.get_or_insert_with(Default::default);
    host.boxes.push(said);
    lines.push(format!("{t} ms: the save: {text}"));
    Ok(Pass::Said)
}

/// The End Turn asked at `t` played by `s`: the last town's warning found as the turn ended laid
/// before the turn's change (`scenario_condition_met` from `next_player_turn`), the rest of what
/// was told left to the next pass. Whether there was one.
///
/// # Errors
/// The box does not lay out.
pub(crate) fn warned(
    s: &mut dyn Session,
    (painter, replay, start): View<'_, '_>,
    t: u32,
    ending: &mut Ending,
    lines: &mut Vec<String>,
) -> Result<bool, String> {
    let mut warned = false;
    for fact in s.told(true) {
        if fact != (Fact::TownLost { ended: true }) {
            ending.queue.push(fact);
            continue;
        }
        let Some(notice) = words(s, painter, |w| w.fact(&fact)) else {
            continue;
        };
        let dialog = painter.notice_box(&notice)?;
        replay.warn_turns(t, &dialog);
        let host = start.host.get_or_insert_with(Default::default);
        host.warnings.push((t, dialog));
        lines.push(format!("{t} ms: told before the turn's change: {fact:?}"));
        warned = true;
    }
    Ok(warned)
}
