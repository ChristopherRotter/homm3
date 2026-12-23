//! The combination question of a new game's artifact bonus (E24 M6 T9, `MCL-STUB-148`,
//! `docs/epics/E24-design-m6.md` §6.48): `new_game_heroes` 0x4C03AC gives a colour's first hero a
//! treasure by `hero_give_artifact` with its question's flag set, so a part that completes a
//! combination asks before the map shows: SoD's box over the loading screen, its bar as far as the
//! map's read stepped it ([`h3_map_view::layout::Loading`]).
//!
//! - **Who is asked:** the viewing player (0x4CEA20): a single game's human, a hot seat's first
//!   (`current_player_first` 0x4C0630 ran before the start). Another human's combination is
//!   remembered and asks nothing, its parts kept: the hero screen's right press assembles them.
//! - **What was given** the engine tells by nothing but the hero's artifacts: the start is built
//!   again without the bonus, and the heroes' details of the two compared
//!   ([`h3_map_view::gained::completed`]).
//! - **Its yes** is the engine's assembly, as every gain's (`crate::gain_play`).
//! - **After it** the bar full and faded out as the host's loading screen was (`screen_fade_out`
//!   0x6030E0: three steps 50 ms apart), then the map's own start. The shell that asks [`asks`] calls
//!   play over its loading screen as it stands, before its own fade.
//!
//! `h3-map-view start` draws the question alone, for its recordings (`h3map.py start`).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;

use h3_battle_client::audio::HostSound;
use h3_battle_client::writes;
use h3_contracts::PlayerId;
use h3_formats::lod::LodArchive;
use h3_game::{Actor, Bonus, BonusChoice, GameRuleset, GameSetup, GameState, NoopSink, Viewer};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::FORMAT;
use h3_map_view::gained;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::scene::{Draw as SceneDraw, Scene};
use h3_map_view::tables::ViewArt;
use h3_protocol::map::game::{command_to_engine, observe};
use h3_protocol::wire::game::{GameCommand, HeroDetails, Manage, StartBonus};
use h3_render::Bugs;
use h3_render::blit::draw_image;
use h3_render::screen::{Screen, Widening};
use h3_sdl::{Event, Key, Window};
use h3_ui::cursor::Cursor;
use h3_ui::message::{self, Key as BoxKey, Open, Outcome, Style};
use h3_ui::text::Catalogue;
use h3_ui::ui::Draw;
use h3_view::clip_sound::ClipSound;
use h3_view::options::sound_volume;
use h3_view::shell::start::{FADE_STEP, faded};

use crate::army_play::decode;
use crate::files;
use crate::hot_seat::{HotSeat, Seat};
use crate::play::Game;
use crate::sounds;
use crate::window::{Options as Windowed, cursor_image};

/// How long the question shows in an unattended run, ns; then its No.
const UNATTENDED_NS: u64 = 15_000_000_000;

/// The longest wait for input, ms.
const WAIT_MS: u32 = 250;

/// The full volume of a sample (`play_sample`'s 127).
const FULL: u8 = 127;

/// The recordings' engine seed: the banned treasures leave the bonus's draw one.
const SEED: u64 = 1;

/// A combination a human's hero completed by its start's bonus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Completed {
    pub(crate) player: PlayerId,
    pub(crate) hero: u16,
    pub(crate) whole: u32,
}

/// Whether `details` wears a combination's every part.
pub(crate) fn wears_whole(rules: &GameRuleset, details: &HeroDetails) -> bool {
    let mut bare = details.clone();
    bare.worn.iter_mut().for_each(|worn| *worn = None);
    let mut memory = BTreeSet::new();
    !gained::completed(rules.core(), (&bare, details), &mut memory).is_empty()
}

/// Whether play of `game` begins with a question over the host's loading screen ([`of_play`]'s): a
/// host that asks it calls play before it fades that screen out (play fades it).
#[must_use]
pub fn asks(game: &Game, rules: &GameRuleset) -> bool {
    let players = (0..=u8::MAX).map(PlayerId::new).zip(&game.setup.players);
    let first = (players.into_iter()).find(|(_, p)| p.human);
    // No start built where the first human's bonus is none or another's.
    let artifact = |p: &h3_game::PlayerSetup| {
        matches!(p.bonus, Some(BonusChoice::Artifact | BonusChoice::Random))
    };
    let first = first.filter(|(_, p)| artifact(p)).map(|(id, _)| id);
    game.played.is_empty()
        && first.is_some()
        && completed((&game.setup, game.seed), rules)
            .is_ok_and(|found| found.iter().any(|asked| Some(asked.player) == first))
}

/// What the first human of `game`, begun as `hot`, is asked at its start: nothing for a game that
/// went on (a loaded one). The other humans' are kept in their memories.
// stub: MCL-STUB-148 (a network game's host: the wire names no artifact of the bonus)
///
/// # Errors
/// As [`completed`]'s.
pub(crate) fn of_play(
    game: &Game,
    rules: &GameRuleset,
    hot: &mut HotSeat<'_>,
) -> Result<Vec<Completed>, String> {
    // The start built again for a hero that wears a combination's parts alone.
    let likely = |seat: &Seat| {
        let Some(view) = seat.view.as_ref().filter(|_| seat.human) else {
            return false;
        };
        (view.players.get(seat.player.index()))
            .is_some_and(|p| p.bonus == Some(StartBonus::Artifact))
            && (view.heroes.iter().filter_map(|h| h.details.as_ref()))
                .any(|d| wears_whole(rules, d))
    };
    if !game.played.is_empty() || !hot.seats().iter().any(likely) {
        return Ok(Vec::new());
    }
    let mut found = completed((&game.setup, game.seed), rules)?;
    for asked in &found {
        let seat = hot.seat(asked.player);
        let mut memory = seat.map(|s| s.combinations.clone()).unwrap_or_default();
        memory.insert(asked.whole);
        hot.remember(asked.player, memory);
    }
    let first = hot.seats().iter().find(|s| s.human).map(|s| s.player);
    found.retain(|asked| Some(asked.player) == first);
    Ok(found)
}

/// The combinations the artifact bonuses of the game begun from `setup` and `seed` complete on its
/// humans' heroes, in the players' order.
///
/// # Errors
/// The engine starts no game of the setup.
pub(crate) fn completed(
    (setup, seed): (&GameSetup, u64),
    rules: &GameRuleset,
) -> Result<Vec<Completed>, String> {
    let begun = |setup: &GameSetup| {
        GameState::new(rules, setup, seed).map_err(|e| format!("the start again: {e}"))
    };
    let given = begun(setup)?;
    let mut plain = setup.clone();
    let mut asked = Vec::new();
    for (player, seat) in (0..=u8::MAX).map(PlayerId::new).zip(&mut plain.players) {
        if seat.human && given.bonus(player) == Some(Bonus::Artifact) {
            seat.bonus = None;
            asked.push(player);
        }
    }
    if asked.is_empty() {
        return Ok(Vec::new());
    }
    let plain = begun(&plain)?;
    let mut found = Vec::new();
    for player in asked {
        let [before, after] =
            [&plain, &given].map(|state| observe(state, rules, Viewer::Player(player)));
        for hero in &after.heroes {
            let details = hero.details.as_ref();
            let Some((was, now)) = gained::details(&before, hero.id).zip(details) else {
                continue;
            };
            let done = gained::completed(rules.core(), (was, now), &mut BTreeSet::new());
            found.extend(done.into_iter().map(|c| Completed {
                player,
                hero: hero.id,
                whole: c.whole,
            }));
        }
    }
    Ok(found)
}

/// The question over the loading screen: what it is drawn from.
pub(crate) struct Asked<'a> {
    layout: &'a AdventureLayout,
    batch: Batch,
    open: Open,
    bugs: Bugs,
}

impl<'a> Asked<'a> {
    /// The question of combination `whole` in player `colour`'s colours, its parts decoded from
    /// `archives`.
    ///
    /// # Errors
    /// A part is in no archive or does not decode; the box does not lay out.
    pub(crate) fn new(
        archives: &[LodArchive<'_>],
        (layout, art, texts): (&'a AdventureLayout, &ViewArt, &Catalogue),
        whole: u32,
        (colour, bugs): (u8, Bugs),
    ) -> Result<Self, String> {
        let told = h3_map_view::hero::assembly(texts, whole);
        let laid = crate::hero::told_box(
            (archives, &layout.message, art, texts),
            (&told, Style::OkCancel),
            (colour, bugs),
        )
        .ok_or("the assembly's question does not lay out")?;
        let open = Open::new(laid);
        let mut batch = Batch::default();
        let scene = Scene {
            draws: (draws(layout, &open).into_iter().map(SceneDraw::Dialog)).collect(),
            view: None,
            cycles: Vec::new(),
            flags: String::new(),
            bugs,
        };
        let full = layout.loading.pieces(layout.loading.full);
        let bar = full.iter().flat_map(h3_ui::paint::names).map(String::from);
        let own = [
            layout.loading.picture.clone(),
            layout.cursor.default_def.clone(),
        ];
        for name in batch::names(&scene).into_iter().chain(bar).chain(own) {
            if batch.sprite(&name).is_none() && batch.picture(&name).is_none() {
                decode(&mut batch, archives, &name)?;
            }
        }
        Ok(Self {
            layout,
            batch,
            open,
            bugs,
        })
    }

    /// The loading screen with its bar's first `pieces`, the question over it while `asked`.
    ///
    /// # Errors
    /// A part is not decoded.
    pub(crate) fn screen(&self, pieces: u32, asked: bool) -> Result<Screen, String> {
        let [width, height] = self.layout.frame;
        let mut screen = Screen::new(width, height, FORMAT).ok_or("no screen")?;
        let loading = &self.layout.loading;
        let picture = (self.batch.picture(&loading.picture))
            .ok_or_else(|| format!("{}: not decoded", loading.picture))?;
        draw_image(&mut screen, picture, 0, 0);
        let question = asked.then(|| draws(self.layout, &self.open));
        for draw in (loading.pieces(pieces).iter()).chain(question.iter().flatten()) {
            h3_ui::paint::draw(&mut screen, draw, &self.batch, self.bugs)?;
        }
        Ok(screen)
    }

    /// The message box's cursor (`crdeflt.def`'s arrow).
    fn arrow(&self) -> Result<Cursor, String> {
        let art = &self.layout.cursor;
        let hot = art.default_hot.map(|v| u32::try_from(v).unwrap_or(0));
        (self.batch.sprite(&art.default_def))
            .and_then(|sprite| Cursor::read(sprite, 0, (hot[0], hot[1]), FORMAT))
            .ok_or_else(|| format!("{}: no arrow", art.default_def))
    }
}

/// The question's draws.
fn draws(layout: &AdventureLayout, open: &Open) -> Vec<Draw> {
    let shown = &open.message;
    shown.dialog.draws(&shown.shown, &layout.player_palette)
}

/// The button's press on a host's sound.
struct Click<'s> {
    sound: &'s mut Option<HostSound>,
    clip: Option<ClipSound>,
    volume: u8,
    streams: Vec<usize>,
}

impl Click<'_> {
    /// The samples the box started since: its button's.
    fn play(&mut self, started: usize) {
        for _ in 0..started {
            if let (Some(host), Some(clip)) = (&mut *self.sound, &self.clip) {
                self.streams.extend(host.play_clip(clip, self.volume));
            }
        }
    }

    /// Its streams given back.
    fn end(self) {
        if let Some(host) = &mut *self.sound {
            self.streams.into_iter().for_each(|s| host.stop_clip(s));
        }
    }
}

/// The question of `whole` asked in the host's `window` and on its `sound`, in `colour`'s colours,
/// with the window's `options` and the effects' volume `effects` (0 to 9, full without one): its answer, then the
/// loading screen full and faded out to black; none when the window closed. What it could not play
/// goes to `lines`.
///
/// # Errors
/// The files do not read, the box does not lay out or draw, the window does not show it: nothing
/// asked, play begins (the caller's).
pub(crate) fn ask(
    (window, sound): (&mut Window, &mut Option<HostSound>),
    options: &Windowed,
    (whole, colour): (u32, u8),
    effects: Option<u8>,
    lines: &mut Vec<String>,
) -> Result<Option<bool>, String> {
    let mut tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let bytes = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&bytes)?;
    tables.texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let look = (&layout, &tables.map, &tables.texts);
    let mut asked = Asked::new(&archives, look, whole, (colour, options.bugs))?;
    let clip = match (
        &*sound,
        tables.sound.as_ref().and_then(|s| s.button.clone()),
    ) {
        (Some(_), Some(name)) => sample(options, &name)
            .map_err(|why| lines.push(format!("sound: {why}; not played")))
            .ok(),
        _ => None,
    };
    let mut click = Click {
        sound,
        clip,
        volume: effects.map_or(FULL, |setting| sound_volume(FULL, setting)),
        streams: Vec::new(),
    };
    let arrow = asked.arrow()?;
    // In the frame where the window makes none.
    let drawn = options.drawn_cursor
        || (window.set_cursor(Some(cursor_image(arrow.image(FORMAT))))).is_err();
    let widening = Widening::new(FORMAT);
    let mut frame = Vec::new();
    let from = window.ticks_ns();
    let mut dirty = true;
    window.set_text_input(false);
    let yes = 'asked: loop {
        if options.run.is_some() && window.ticks_ns().saturating_sub(from) >= UNATTENDED_NS {
            lines.push("the start's combination's question: no answer, its No".into());
            break false;
        }
        if std::mem::take(&mut dirty) {
            let mut screen = asked.screen(layout.loading.asked, true)?;
            if let (true, Some((x, y))) = (drawn, window.pointer()) {
                arrow.draw(&mut screen, x, y);
            }
            widening.widen(&screen, &mut frame);
            window.present(&frame)?;
        }
        for event in window.wait(WAIT_MS) {
            dirty |= drawn && matches!(event, Event::Pointer(_));
            if event == Event::Quit {
                click.end();
                return Ok(None);
            }
            let outcome = given(&mut asked.open, &event);
            click.play(asked.open.sounds().len());
            match outcome {
                Outcome::Nothing => {}
                Outcome::Changed => dirty = true,
                Outcome::Closed(id) => break 'asked id == message::YES,
            }
        }
    };
    let whole = asked.screen(layout.loading.full, false)?;
    let mut shown = whole.clone();
    let _ = window.set_cursor(None);
    let began = window.ticks_ns();
    for (step, shift) in (1_u64..).zip([Some(0), Some(1), Some(2), None]) {
        match shift {
            Some(shift) => faded(&whole, &mut shown, shift),
            None => shown.pixels_mut().fill(0),
        }
        widening.widen(&shown, &mut frame);
        window.present(&frame)?;
        let due = began + step * u64::from(FADE_STEP) * 1_000_000;
        while shift.is_some() && window.ticks_ns() < due {
            let left = (due - window.ticks_ns()).div_ceil(1_000_000);
            if (window.wait(u32::try_from(left).unwrap_or(u32::MAX))).contains(&Event::Quit) {
                click.end();
                return Ok(None);
            }
        }
    }
    click.end();
    Ok(Some(yes))
}

/// `event` given to the question.
fn given(open: &mut Open, event: &Event) -> Outcome {
    let key = |key: Key| match key {
        Key::Return => Some(BoxKey::Ok),
        Key::Escape => Some(BoxKey::Cancel),
        _ => None,
    };
    match *event {
        Event::Redraw => Outcome::Changed,
        Event::Pointer(Some((x, y))) => open.moved([x, y]),
        Event::Click {
            down: true,
            at: (x, y),
        } => open.press([x, y]),
        Event::Click { down: false, .. } => open.release(),
        Event::KeyUp(Key::RightButton) if open.holds_mouse() => open.release(),
        Event::Key(k) => key(k).map_or(Outcome::Nothing, |of| open.key(of, k.name())),
        Event::KeyUp(k) => open.key_up(k.name()),
        _ => Outcome::Nothing,
    }
}

/// The WAV `name` of the installation's sound archives.
fn sample(options: &Windowed, name: &str) -> Result<ClipSound, String> {
    let bytes = sounds::read_archives(&options.install)?;
    let archives = sounds::parse_archives(&bytes)?;
    let pcm = sounds::decode(&archives, &sounds::stem(name))
        .unwrap_or_else(|| Err(format!("{name}: not in the sound archives")))?;
    Ok(ClipSound {
        rate: pcm.rate,
        channels: pcm.channels,
        samples: pcm.samples,
    })
}

/// The recordings' command's options (`h3-map-view start`).
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    held: bool,
    answer: Option<bool>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

impl Options {
    /// Parses `<situation.toml> --out <png> [--held] [--answer <yes|no>] [--install <dir>]
    /// [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut held, mut answer) = (None, false, None);
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            if arg == "--held" {
                held = true;
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("start: `{arg}` needs a value"))?;
            match (arg.as_str(), value.as_str()) {
                ("--answer", "yes") => answer = Some(true),
                ("--answer", "no") => answer = Some(false),
                ("--install", _) => install = Some(PathBuf::from(value)),
                ("--map", _) => map = Some(PathBuf::from(value)),
                ("--packs", _) => packs = Some(PathBuf::from(value)),
                ("--out", _) => out = Some(PathBuf::from(value)),
                _ => return Err(format!("start: unexpected `{arg} {value}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("start: which situation?")?,
            held,
            answer,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("start: --out is required")?,
        })
    }
}

/// Runs the command: what it printed, or the failure.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match alone(options) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("start: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The question of the situation's game begun by the engine with Red's bonus an artifact, in the
/// original's profile: drawn into the file (its OK held with `--held`), the combination told
/// (`asks <number>`); with an answer the hero's worn artifacts after it instead (`worn <numbers>`,
/// in ascending order).
fn alone(options: &Options) -> Result<Vec<String>, String> {
    let found: RefCell<Option<GameSetup>> = RefCell::default();
    let kept = |setup: &mut GameSetup, _: &[String]| {
        if let Some(red) = setup.players.first_mut() {
            red.bonus = Some(BonusChoice::Artifact);
        }
        *found.borrow_mut() = Some(setup.clone());
    };
    let folders = (options.install.as_path(), options.packs.as_path());
    let mut begun = crate::creature::begin_with(&options.file, folders, (0, SEED), &kept)?;
    let setup = found.take().ok_or("no setup")?;
    let done = completed((&setup, SEED), &begun.rules)?;
    let [asked] = done.as_slice() else {
        return Err(format!("not one combination completed: {done:?}"));
    };
    let mut lines = vec![format!("asks {}", asked.whole)];
    if let Some(yes) = options.answer {
        let red = PlayerId::new(0);
        let details = |state: &GameState| {
            let view = observe(state, &begun.rules, Viewer::Player(red));
            gained::details(&view, asked.hero).cloned()
        };
        if yes {
            let worn = details(&begun.state).ok_or("no such hero of Red's")?;
            let at = gained::part_at(begun.rules.core(), &worn, asked.whole).ok_or("no part")?;
            let command = GameCommand::Manage {
                manage: Manage::Assemble {
                    hero: asked.hero,
                    at,
                },
            };
            let command = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
            let (rules, by) = (&begun.rules, Actor::Player(red));
            h3_game::apply(&mut begun.state, rules, by, command, &mut NoopSink)
                .map_err(|e| format!("the assembly refused: {e:?}"))?;
        }
        let after = details(&begun.state).ok_or("no such hero of Red's")?;
        let mut worn: Vec<u16> = after.worn.iter().flatten().map(|a| a.artifact).collect();
        worn.sort_unstable();
        let worn: Vec<String> = worn.iter().map(ToString::to_string).collect();
        lines.push(format!("worn {}", worn.join(",")));
        return Ok(lines);
    }
    let mut tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let bytes = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&bytes)?;
    tables.texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let look = (&layout, &tables.map, &tables.texts);
    let mut shown = Asked::new(&archives, look, asked.whole, (0, Bugs::Original))?;
    if options.held {
        shown.open.key(BoxKey::Ok, "Return");
    }
    let screen = shown.screen(layout.loading.asked, true)?;
    writes::write(&options.out, h3_render::png::encode(&screen))
        .map_err(|e| format!("{}: {e}", options.out.display()))?;
    Ok(lines)
}

#[cfg(test)]
mod tests;
