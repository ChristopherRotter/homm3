//! A record's battles in the map's window (E24 M4 T5b1, *provisional*; `docs/epics/E24-design.md`
//! §5.20): the battle client's element (`h3_battle_client::window::Hosted`, E17 design §13.2)
//! run in the map viewer's window where the map hands a battle over, as the original's combat
//! screen takes over the adventure map's (design §5.19), and the map back where it left off.
//!
//! - **The battles** are the record's as its player saw them (`h3_view::game_record`:
//!   `GameRecord::battles`, each a record of its own, E17 design §13.3), each loaded as a whole
//!   game's battle (`battle::Ground::load_battle`: watched, no side played here; its packs from
//!   the record's packs folder, the archives from the installation). A walk's battle is the first
//!   whose snapshot comes after the `GameEvents` whose `BattleStarted` the walk began
//!   ([`Battles::began`]).
//! - **The battle** is hosted where the map hands it over: a walk's battle no find tells at the
//!   walk's end (a plain cut); one a find tells (a monster attacked or, since E24 M5 T6e3, design
//!   §5.37, whose zone is entered, an event's guards, another player's side) or an answer's where
//!   the map's switch shows it whole (E24 M4 T5b2: the fades are the map's, from the battle's
//!   first frame, [`first_frame`], and to its last, [`Shown::last`]). Its frames are presented in the window as they fall due, its cursor the
//!   window's (drawn or the hardware's, as the map's), its sound on the host's
//!   ([`crate::audio::Player::lend`]), until the result window's OK closes its screen. An
//!   unattended run presses that OK itself (the battle's `Presses::close_result`).
//! - **The keys** are the battle window's (`h3_view::keys`: the user's file's `[battle]` table
//!   over the defaults, as `h3-view window`'s), the combat options' settings a first run's or
//!   `settings.toml`'s here (the file the options dialog writes), as `h3-view window` reads them:
//!   read again before each battle (E24 M4 T6, the reviewer's R5-10: one battle's options the
//!   next's), a failed write of them told as a line.
//!
//! - **Play's battles** (E24 M5 T6a, design §5.33, *provisional*): a battle of the viewer's in
//!   play is hosted live ([`host_game`]): the battle client's element over the session's seat
//!   (`battle::Ground::load_game`: the player's side human, the mouse's, or an unattended run's
//!   presses), loaded with the game's packs (the repository's, as play's rules,
//!   `h3_battle_client::maps::rules`); the host's pass (`window::Session::serve`) before each of
//!   the element's passes, which wait for no more than [`SERVE_MS`] while the seat plays (the
//!   in-process host answers at once); the keys and the settings as a record's. An unattended
//!   run's presses play its humans' turns, or with play's `--by-hand` (E24 M5 T7b) the window's
//!   mouse and keys do, as an attended run's.
//!
//! An adapter: it reads files and drives the window.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use h3_assets::wav::Pcm;
use h3_battle_client::audio::{HostSound, Library};
use h3_battle_client::battle::{Ground, Source};
use h3_battle_client::folder;
use h3_battle_client::game_seat::GameSeat;
use h3_battle_client::live::Computer;
use h3_battle_client::window::{Flow, Frame, Hosted, Prepared, Presses, Setup, Took};
use h3_render::screen::{Screen, Widening};
use h3_sdl::{Key, Window};
use h3_ui::book::Memory as BookMemory;
use h3_ui::chat::Sent;
use h3_ui::cursor::Cursor;
use h3_ui::keys::Window as Own;
use h3_view::anim::Speed;
use h3_view::game_record::{self, GameBattle};
use h3_view::keys::{Command, Keys};
use h3_view::options::Settings;

/// The longest a live battle's pass waits for input (E24 M5 T6a, *provisional*): the host serves
/// the seat before each pass, so its answers and the other side's turns come within it (the
/// element's own wait for a server's seat, `POLL_MS`, is the same).
pub const SERVE_MS: u32 = 10;

/// A record's battles and what each is loaded with.
#[derive(Debug)]
pub struct Battles {
    list: Vec<GameBattle>,
    source: Source,
    keys: Keys,
    /// The combat options' settings as last read, and their file.
    settings: Settings,
    settings_path: PathBuf,
    /// Whether they wait for their sounds (E24 M6 T9: the player's `wait_for_sounds`; a record's
    /// always).
    pub(crate) waits: bool,
    /// The seed of the battles' openings (E24 L11, MCL-Q96 (a): the client's own picks' in play),
    /// each battle's its own by its number ([`Battles::opening`]).
    pub(crate) draws: u64,
    /// What the spell book remembers, as each hosted battle takes it and gives it back: the
    /// session's in play (`window::Session::book_memory`; the original's 0x684B40 is one for map
    /// and battles).
    pub(crate) book: BookMemory,
}

impl Battles {
    /// The battles of the whole game's record at `record` (none for a record without any), to be
    /// loaded with the packs of `packs` and the archives of `install`; the battle's keys from the
    /// keys file `keys` (its `[battle]` table; none: the defaults).
    ///
    /// # Errors
    /// The record unreadable or not a whole game's, the keys file or the settings unreadable.
    pub fn read(
        record: &Path,
        packs: &Path,
        install: &Path,
        keys: Option<&Path>,
    ) -> Result<Self, String> {
        let text = fs::read_to_string(record).map_err(|e| format!("{}: {e}", record.display()))?;
        let game = game_record::parse(&text).map_err(|e| format!("{}: {e}", record.display()))?;
        let mut battles = Self::of(record, packs, install, keys)?;
        battles.list = game.battles();
        Ok(battles)
    }

    /// Play's battles (E24 M5 T6a, design §5.33): none of a record's, each hosted live from the
    /// session's seat ([`host_game`]) with the packs of `packs` and the archives of `install`; the
    /// keys and the settings as [`Battles::read`]'s.
    ///
    /// # Errors
    /// The keys file or the settings unreadable.
    pub fn live(packs: &Path, install: &Path, keys: Option<&Path>) -> Result<Self, String> {
        // No record: the seat's battle is the session's (`Ground::load_game` reads no input).
        Self::of(Path::new(""), packs, install, keys)
    }

    /// The battles of `record` (none listed yet) loaded with `packs` and `install`, the keys of
    /// the file `keys` and the settings read.
    fn of(
        record: &Path,
        packs: &Path,
        install: &Path,
        keys: Option<&Path>,
    ) -> Result<Self, String> {
        let keys = match keys {
            Some(path) => {
                let text =
                    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
                h3_ui::keys::Keys::with_file(&text)
                    .map_err(|e| format!("{}: {e}", path.display()))?
            }
            None => Keys::original(),
        };
        let known: Vec<&str> = Key::ALL.iter().map(|k| k.name()).collect();
        keys.check(&known)?;
        let settings_path = folder::file(folder::SETTINGS)?;
        let settings = read_settings(&settings_path)?;
        let source = Source {
            input: record.to_path_buf(),
            seed: 0,
            speed: Speed::new(settings.speed),
            packs: packs.to_path_buf(),
            install: install.to_path_buf(),
            humans: [false; 2],
            // Unread: a record's battle is watched.
            computer: Computer::Greedy,
            server: None,
            battle: 0,
        };
        Ok(Self {
            list: Vec::new(),
            draws: 0,
            source,
            keys,
            settings,
            settings_path,
            waits: true,
            book: BookMemory::default(),
        })
    }

    /// The battle's default keys that gave way to those of the user's file, for the report.
    pub(crate) fn keys_yielded(&self) -> impl Iterator<Item = String> + '_ {
        (self.keys.yielded().iter()).map(|taken| format!("the battle's keys: {taken}"))
    }

    /// The combat options' settings read again (E24 M4 T6, R5-10: the options dialog of the
    /// battle before may have written them); an unreadable file noted in `lines`, the settings
    /// read last kept.
    fn settings_now(&mut self, lines: &mut Vec<String>) -> Settings {
        match read_settings(&self.settings_path) {
            Ok(settings) => self.settings = settings,
            Err(e) => lines.push(format!("{e}; the settings read before kept")),
        }
        self.source.speed = Speed::new(self.settings.speed);
        self.settings
    }

    /// The seed of the opening of the battle numbered `n` (E24 L11, MCL-Q96 (a)): its start sound
    /// of eight and its track of four (`h3_view::sound::opening`), which the original draws anew
    /// for each battle (`battle_start` 0x462AE1, 0x46305A: `random_between` over the C library's
    /// generator, seeded with the clock); the same battle's always the same here, so that what is
    /// loaded ahead is what plays.
    fn opening(&self, n: u32) -> u64 {
        // A well-mixed step of the seed and the number (splitmix64's), its high half: the C
        // library's first draws of neighbouring seeds are neighbours.
        let mixed = (self.draws ^ u64::from(n)).wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (mixed ^ (mixed >> 31)) >> 32
    }

    /// The tracks the battle numbered `n` asks of the host's music: its combat music and the
    /// end's tunes (E24 M5 T11c: opened ahead, `audio::Player::ahead`).
    #[must_use]
    pub fn tracks(&self, n: u32) -> Vec<String> {
        h3_battle_client::window::battle_tracks(self.opening(n))
    }

    /// What the battle in play numbered `n` is loaded with, without the record's battles (E24 M5's
    /// follow-up, design §5.56: handed to the thread that loads the viewer's battle off the
    /// window's loop, [`Loading`]).
    #[must_use]
    pub fn loader(&self, n: u32) -> Self {
        Self {
            list: Vec::new(),
            source: Source {
                seed: self.opening(n),
                ..self.source.clone()
            },
            draws: self.draws,
            keys: self.keys.clone(),
            settings: self.settings,
            waits: self.waits,
            book: self.book,
            settings_path: self.settings_path.clone(),
        }
    }

    /// How many battles the record holds.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// The battle the record's `GameEvents` numbered `n` began (its place, from 0): the first
    /// whose snapshot comes after it.
    pub fn began(&self, n: u32) -> Option<usize> {
        self.list.iter().position(|b| b.at.opened > n)
    }
}

/// The combat options' settings of the file at `path` (a first run's where there is none).
fn read_settings(path: &Path) -> Result<Settings, String> {
    let shown = path.display();
    let text = path
        .exists()
        .then(|| fs::read_to_string(path))
        .transpose()
        .map_err(|e| format!("{shown}: {e}"))?;
    let (settings, _) = Settings::read(text.as_deref()).map_err(|e| format!("{shown}: {e}"))?;
    Ok(settings)
}

/// How a battle was hosted.
#[derive(Debug, Default)]
pub struct Shown {
    /// The frames presented.
    pub frames: usize,
    /// Its outcome once closed (none: not closed).
    pub outcome: Option<String>,
    /// The window quit during it (Esc over the battle, the window closed).
    pub quit: bool,
    /// Its last frame shown (E24 M4 T5b2: the switch's fade out fades it).
    pub last: Option<Screen>,
    /// Where the mouse stood over the battle's frame at its end (E24 M4 T6, R5-5: the map's
    /// mouse then; none outside the window).
    pub pointer: Option<(i32, i32)>,
    /// The host left it open ([`Served::left`]).
    pub left: bool,
}

/// What the window's run asks of a hosted battle.
#[derive(Debug, Clone, Copy)]
pub struct Run {
    /// Unattended: the keys do nothing but quit, the result window's OK pressed.
    pub unattended: bool,
    /// A live battle played by hand all the same (E24 M5 T7b, play's `--by-hand`,
    /// *provisional*): its humans take the window's mouse and keys as an attended run's, no
    /// presses; the run still ends at [`Self::stop_ns`].
    pub by_hand: bool,
    /// The cursor drawn in the frame, not the hardware's.
    pub drawn_cursor: bool,
    /// The window's clock (ns) at which an unattended run stops.
    pub stop_ns: Option<u64>,
}

/// Runs battle `k` of `battles` in `win` to its closed result window (or the window's quit, or an
/// unattended run's end), its sound on `sound`, the combat options' settings read again first;
/// the sound handed back (its battle's streams removed) and how it went. A battle that does not
/// load or start is noted in `lines` and skipped, its sound handed back; a failed write of the
/// settings is noted there too. Since E24 M5 T6c in `viewing`'s view when given (MCL-Q79 (a)).
pub fn host(
    win: &mut Window,
    battles: &mut Battles,
    (k, viewing): (usize, Option<u8>),
    sound: Option<HostSound>,
    run: Run,
    lines: &mut Vec<String>,
) -> Result<(Option<HostSound>, Shown), String> {
    let Some(battle) = battles.list.get(k).cloned() else {
        lines.push(format!("battle {}: not in the record", k + 1));
        return Ok((sound, Shown::default()));
    };
    battles.source.seed = battles.opening(u32::try_from(k).unwrap_or(u32::MAX));
    let settings = battles.settings_now(lines);
    let mut ground = match Ground::load_battle(&battles.source, battle) {
        Ok(ground) => ground,
        Err(e) => {
            lines.push(format!("battle {}: {e}; not shown", k + 1));
            return Ok((sound, Shown::default()));
        }
    };
    // A hot seat's battle in a computer's turn (E24 M5 T6c, MCL-Q79 (a)): the highest human's
    // view, its result window's colours.
    if let Some(colour) = viewing {
        ground.view_as(colour);
    }
    let prepared = match Prepared::new(&ground) {
        Ok(prepared) => prepared,
        Err(e) => {
            lines.push(format!("battle {}: {e}; not shown", k + 1));
            return Ok((sound, Shown::default()));
        }
    };
    let setup = Setup {
        library: None,
        keys: battles.keys.clone(),
        settings,
        settings_path: battles.settings_path.clone(),
        book_memory: battles.book,
        from: 0,
        sound,
        install: battles.source.install.clone(),
        seed: battles.source.seed,
        wait_for_sounds: battles.waits,
        unattended: run.unattended,
        presses: run.unattended.then_some(Presses {
            close_result: true,
            ..Presses::default()
        }),
    };
    let mut hosted = match prepared.start(setup, &|| win.ticks_ns(), lines) {
        Ok(hosted) => hosted,
        Err(not) => {
            lines.push(format!("battle {}: {}; not shown", k + 1, not.error));
            return Ok((not.sound, Shown::default()));
        }
    };
    let shown = pass(win, &mut hosted, run, lines, None);
    battles.book = hosted.book_memory();
    let sound = hosted.take_sound();
    lines.extend(hosted.take_unsaved());
    let mut shown = shown?;
    shown.outcome = hosted.outcome().map(|o| format!("{o:?}"));
    shown.last = hosted.shown().map(|f| f.screen.clone());
    shown.pointer = hosted.pointer();
    Ok((sound, shown))
}

/// What a host pass of the viewer's battle gave (E24 M8 T6b2): the engine's refusals of the
/// seat's commands, and the screen chat over the battlefield (E24 M8, design-m8 §8.55).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Served {
    /// The engine's refusals, worded.
    pub refused: Vec<String>,
    /// The chat's lines where they changed, oldest first.
    pub chat: Option<Vec<String>>,
    /// The chat's sounds to play, by file.
    pub sounds: Vec<String>,
    /// The lines for the report (E24 M8 T8a: what happened to the connection; the chat's).
    pub notes: Vec<String>,
    /// The battle left as it stands (E24 M8 T8a: the seat's messages told anew, the seat in hand of
    /// no battle of theirs).
    pub left: bool,
}

/// Runs the viewer's battle in play numbered `battle` (E24 M5 T6a, design §5.33) in `win` from the
/// session's `seat`
/// to its closed result window (or the window's quit, or an unattended run's end), as [`host`]
/// runs a record's: `serve` (the session's host pass, `window::Session::serve`, at the host's
/// time in ms, with the lines typed in the battle since) before each of its passes, the engine's
/// refusals of the seat's commands noted in `lines`, the chat's lines it gives shown over the
/// battlefield with their sounds from `samples` (E24 M8, `Hosted::chat`); the sound handed back
/// and how it went. In `viewing`'s view when given, as [`host`]'s (E24 L2, R-l2-4: a computer's
/// attack on a hot seat's human).
///
/// # Errors
/// The battle does not load or start (the engine's battle stays open: play cannot go on), a
/// frame does not show, the session's.
pub fn host_game(
    win: &mut Window,
    battles: &mut Battles,
    (battle, seat, ahead, viewing): (u32, GameSeat, Option<Ahead>, Option<u8>),
    serve: &mut Serve<'_>,
    (sound, run): (Option<HostSound>, Run),
    samples: &Samples,
    lines: &mut Vec<String>,
) -> Result<(Option<HostSound>, Shown), String> {
    let settings = battles.settings_now(lines);
    battles.source.seed = battles.opening(battle);
    // The battle loaded ahead with its first frame (E24 M5 T12b) played from `seat`, its sound
    // decoded ahead; else loaded now.
    let (mut ground, library) = match ahead {
        Some(Ahead {
            mut ground,
            library,
        }) => match ground.reseat(seat.clone()) {
            Ok(()) => (ground, library),
            Err(e) => {
                lines.push(format!("battle: loaded ahead, {e}: loaded again"));
                (load(&battles.source, seat)?, None)
            }
        },
        None => (load(&battles.source, seat)?, None),
    };
    if let Some(colour) = viewing {
        ground.view_as(colour);
    }
    let prepared = Prepared::new(&ground).map_err(|e| format!("the battle does not load: {e}"))?;
    let setup = Setup {
        library,
        keys: play_s(battles.keys.clone(), run.unattended && !run.by_hand),
        settings,
        settings_path: battles.settings_path.clone(),
        book_memory: battles.book,
        from: 0,
        sound,
        install: battles.source.install.clone(),
        seed: battles.source.seed,
        wait_for_sounds: battles.waits,
        unattended: run.unattended && !run.by_hand,
        presses: (run.unattended && !run.by_hand).then_some(Presses {
            close_result: true,
            ..Presses::default()
        }),
    };
    let mut hosted = prepared
        .start(setup, &|| win.ticks_ns(), lines)
        .map_err(|not| format!("the battle does not start: {}", not.error))?;
    let mut served = |now: u64, typed: Typed| -> Result<Served, String> {
        let Some(seat) = ground.game_seat() else {
            return Ok(Served::default());
        };
        serve(&mut seat.borrow_mut(), now, typed)
    };
    let shown = pass(win, &mut hosted, run, lines, Some((&mut served, samples)));
    win.set_text_input(false);
    battles.book = hosted.book_memory();
    let sound = hosted.take_sound();
    lines.extend(hosted.take_unsaved());
    let mut shown = shown?;
    shown.outcome = hosted.outcome().map(|o| format!("{o:?}"));
    shown.last = hosted.shown().map(|f| f.screen.clone());
    shown.pointer = hosted.pointer();
    Ok((sound, shown))
}

/// The battle's keys `keys` in play: without the viewers' quit (E24's last task, the soak's finding: it
/// ended the program). Escape over the bare battle is then a key without a command, as the original's
/// (`battle_buttons`' switch 0x4758FB has no case for it): it stops Auto Combat and does nothing else; a
/// box's, the book's and an aim's own Escape stay. A run that plays itself (`unattended`) keeps it, the
/// one key it takes.
fn play_s(keys: Keys, unattended: bool) -> Keys {
    if unattended {
        return keys;
    }
    keys.without(Command::Window(Own::Quit))
}

/// The lines typed in a battle since its last host pass, and whether a dialog covers it
/// ([`Hosted::covered`]).
pub type Typed = (Vec<Sent>, bool);

/// The session's host pass of a battle: its seat, the host's time in ms and what the battle gives
/// it ([`host_game`]).
pub type Serve<'a> = dyn FnMut(&mut GameSeat, u64, Typed) -> Result<Served, String> + 'a;

/// The chat's sounds decoded, by file ([`h3_map_view::clock::ClockArt::file`]).
pub type Samples = BTreeMap<String, Pcm>;

/// A live battle's host pass at the host's time in ms, given what the battle gives it ([`pass`]).
type HostPass<'a> = dyn FnMut(u64, Typed) -> Result<Served, String> + 'a;

/// The host's passes (E17 design §13.2's order, `h3-view window`'s loop) until the battle's
/// screen closes, the window quits or an unattended run ends; since E24 M5 T6a a live battle's
/// host pass before each (`live`'s first; its wait no longer than [`SERVE_MS`]), since E24 M8 T6b2
/// at the host's time in ms, the chat's lines it gives shown after the pass's start with their
/// sounds (`live`'s samples; E24 M8, `Hosted::chat`) and the window's text input the battle's
/// while a line is typed in it.
fn pass(
    win: &mut Window,
    hosted: &mut Hosted<'_>,
    run: Run,
    lines: &mut Vec<String>,
    mut live: Option<(&mut HostPass<'_>, &Samples)>,
) -> Result<Shown, String> {
    let mut shown = Shown::default();
    // The chat's lines and sounds not given to the battle yet (a pass begun again).
    let (mut chat, mut sounds) = (None, Vec::new());
    let mut drawn_cursor = run.drawn_cursor;
    let mut frame_now = hosted.cursor_at(hosted.ms(win.ticks_ns())).0;
    let mut cursor_visible = true;
    if !drawn_cursor {
        let image = hosted.cursor_image(&frame_now)?.1;
        if win.set_cursor(Some(image)).is_err() {
            drawn_cursor = true;
        }
    }
    // A focus lost before the battle (E24 M4 T6, R5-5): its effects held from their start (the
    // shared music knows it: the map told the host's sound).
    let mut focused = win.focused();
    if !focused {
        hosted.focus(false);
    }
    // The battle's sound in the report (E24 M5 T11c, the third hand test's 3: the map's track
    // heard through a whole battle): its library and device, then each change of the music's
    // track and of the focus, at its millisecond since the hand-over.
    hosted.describe_sound(lines);
    let began = win.ticks_ns();
    let since = |now: u64| now.saturating_sub(began) / 1_000_000;
    let mut music = hosted.music().map(str::to_owned);
    lines.push(format!(
        "battle: the music {} at the hand-over{}",
        music.as_deref().unwrap_or("none"),
        if focused { "" } else { ", the focus lost" }
    ));
    loop {
        let now = win.ticks_ns();
        if run.stop_ns.is_some_and(|s| now >= s) {
            return Ok(shown);
        }
        let mut timeout = hosted.timeout(now);
        if let Some((serve, _)) = live.as_mut() {
            let typed = (hosted.take_sent(), hosted.covered());
            let served = serve(now / 1_000_000, typed)?;
            let at = since(now);
            let refused = served.refused.into_iter();
            lines.extend(refused.map(|why| format!("battle: the engine refused {why}")));
            lines.extend((served.notes.into_iter()).map(|l| format!("battle: {at} ms in, {l}")));
            if served.left {
                shown.left = true;
                return Ok(shown);
            }
            chat = served.chat.or(chat);
            sounds.extend(served.sounds);
            timeout = timeout.min(SERVE_MS);
            win.set_text_input(hosted.typing());
        }
        let mut redraw = false;
        if hosted.before(&|| win.ticks_ns(), lines)? == Flow::Again {
            continue;
        }
        if let Some(lines) = chat.take() {
            hosted.chat(lines);
            // Its frame made in this pass.
            timeout = 0;
        }
        for sound in sounds.drain(..) {
            if let Some(sample) = live.as_ref().and_then(|(_, samples)| samples.get(&sound)) {
                hosted.sample(sample);
            }
        }
        win.tell("battle");
        let events = win.wait(timeout);
        // The window's text input, each character before the event after it.
        let mut typed = win.typed().to_vec().into_iter().peekable();
        for &has_focus in win.focus_changes() {
            if has_focus != focused {
                hosted.focus(has_focus);
                focused = has_focus;
                lines.push(format!(
                    "battle: {} ms in, the focus {}",
                    since(win.ticks_ns()),
                    if focused { "regained" } else { "lost" }
                ));
            }
        }
        for (n, event) in events.into_iter().enumerate() {
            while let Some((_, c)) = typed.next_if(|&(at, _)| at <= n) {
                hosted.typed(c);
            }
            match hosted.event(event, &|| win.ticks_ns())? {
                Took::Quit => {
                    shown.quit = true;
                    return Ok(shown);
                }
                Took::Redraw => redraw = true,
                Took::Window(Own::Fullscreen) => {
                    let on = !win.fullscreen();
                    win.set_fullscreen(on);
                }
                Took::Window(Own::Vsync) => {
                    let on = !win.vsync();
                    win.set_vsync(on);
                }
                Took::Window(Own::Cursor) => {
                    drawn_cursor = !drawn_cursor;
                    let image = if drawn_cursor {
                        None
                    } else {
                        Some(hosted.cursor_image(&frame_now)?.1)
                    };
                    if win.set_cursor(image).is_err() {
                        drawn_cursor = true;
                    }
                    redraw = true;
                }
                Took::Window(_) | Took::Nothing => {}
            }
            if hosted.take_moved() {
                redraw |= drawn_cursor;
            }
        }
        for (_, c) in typed {
            hosted.typed(c);
        }
        // The result window's OK closed the battle's screen: the map takes over.
        if hosted.closed() {
            return Ok(shown);
        }
        hosted.after(&|| win.ticks_ns())?;
        let (frame, visible) = hosted.cursor_at(hosted.ms(win.ticks_ns()));
        if (&frame, visible) != (&frame_now, cursor_visible) {
            let image = if visible && !drawn_cursor {
                Some(hosted.cursor_image(&frame)?.1)
            } else {
                None
            };
            (frame_now, cursor_visible) = (frame, visible);
            if drawn_cursor {
                redraw = true;
            } else if win.set_cursor(image).is_err() {
                drawn_cursor = true;
                redraw = true;
            }
        }
        // A hardware cursor SDL could not make again (a new scale) is drawn instead; one the
        // battle hides (a ray, a stats popup: `set_cursor(None)`) is not lost (E24 M5 T10b: taken
        // for lost, the battle went on with a drawn cursor and left the map's hidden).
        if !drawn_cursor && win.cursor_lost() {
            lines.push("battle: hardware cursor lost; drawn instead".to_owned());
            win.set_cursor(None)?;
            drawn_cursor = true;
            redraw = true;
        }
        let battle_ms = hosted.sound(win.ticks_ns());
        if hosted.music() != music.as_deref() {
            music = hosted.music().map(str::to_owned);
            lines.push(format!(
                "battle: {} ms in, the music {}",
                since(win.ticks_ns()),
                music.as_deref().unwrap_or("none")
            ));
        }
        let due = hosted.due(battle_ms)?;
        let pointer = (drawn_cursor && cursor_visible)
            .then_some(hosted.pointer())
            .flatten();
        if let Some(due) = due {
            let cursor = hosted.cursor_image(&frame_now)?.0;
            present(win, (&due, hosted.battle().widening()), pointer, &cursor)?;
            shown.frames += 1;
            hosted.showed(due)?;
        } else if redraw && hosted.shown().is_some() {
            let cursor = hosted.cursor_image(&frame_now)?.0;
            if let Some(f) = hosted.shown() {
                present(win, (f, hosted.battle().widening()), pointer, &cursor)?;
            }
        }
    }
}

/// Battle `k` of `battles`' first frame as its element draws it at its start (E24 M4 T5b2,
/// design §5.21, *provisional*: a switch's fade in): started unattended, with no sound, on a
/// stopped clock, the settings read at the window's start. None where it does not load or start
/// (noted in `lines`).
pub fn first_frame(
    battles: &Battles,
    k: usize,
    lines: &mut Vec<String>,
) -> Result<Option<Screen>, String> {
    let Some(battle) = battles.list.get(k).cloned() else {
        return Ok(None);
    };
    let name = format!("battle {}", k + 1);
    match Ground::load_battle(&battles.source, battle) {
        Ok(ground) => start_frame(battles, &ground, &name, lines),
        Err(e) => {
            lines.push(format!("{name}: {e}; its first frame not drawn"));
            Ok(None)
        }
    }
}

/// The viewer's battle in play loaded ahead with its first frame (E24 M5 T12b, *provisional*): the
/// battle's ground and, with sound, its sound decoded, which [`host_game`] plays from in place of
/// loading and decoding them at the fade in's end.
#[derive(Debug)]
pub struct Ahead {
    ground: Ground,
    library: Option<Library>,
}

/// The battle `seat` holds, loaded from `source`.
fn load(source: &Source, seat: GameSeat) -> Result<Ground, String> {
    Ground::load_game(source, seat).map_err(|e| format!("the battle does not load: {e}"))
}

/// The first frame of the viewer's battle in play from the session's `seat` (E24 M5 T6a, design
/// §5.33: a switch's fade in), as [`first_frame`] draws a record's; none where it does not load or
/// start (noted in `lines`). Since E24 M5 T12b the battle loaded for it is kept ([`Ahead`]), and
/// with `sound` (the tracks the host's sound will hold: decoded ahead on the map's side, T11c)
/// its sound decoded but those tracks.
///
/// # Errors
/// The frame does not draw.
pub fn first_game_frame(
    battles: &Battles,
    seat: GameSeat,
    sound: Option<&dyn Fn(&str) -> bool>,
    lines: &mut Vec<String>,
) -> Result<(Option<Screen>, Option<Ahead>), String> {
    let name = "the battle";
    let ground = match Ground::load_game(&battles.source, seat) {
        Ok(ground) => ground,
        Err(e) => {
            lines.push(format!("{name}: {e}; its first frame not drawn"));
            return Ok((None, None));
        }
    };
    let screen = start_frame(battles, &ground, name, lines)?;
    let library = match (sound, Prepared::new(&ground)) {
        (Some(kept), Ok(prepared)) => {
            let source = (battles.source.install.as_path(), battles.source.seed);
            prepared
                .library(source, kept, lines)
                .map_err(|e| lines.push(format!("{name}: sound: {e}; decoded at its start")))
                .ok()
        }
        _ => None,
    };
    Ok((screen, Some(Ahead { ground, library })))
}

/// The viewer's battle in play loaded off the window's loop (E24 M5's follow-up, design §5.56:
/// no freeze for loading content): [`first_game_frame`] from `seat` on a thread of its own, with
/// `battles`' [`Battles::loader`] and, with sound, all its sound decoded but `tracks` (the map's
/// side decodes those); taken by [`Loading::take`] once done, or waited for at the hand-over.
pub struct Loading {
    /// The battle: the record's number of the `GameEvents` that began it.
    pub battle: u32,
    handle: std::thread::JoinHandle<Loaded>,
}

/// A battle's load's result and its report's lines.
type Loaded = (Result<(Option<Screen>, Option<Ahead>), String>, Vec<String>);

impl Loading {
    /// The load of the battle numbered `battle` from `seat` started.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "an adapter's thread: a battle loads while the window runs (clippy.toml forbids threads in logic)"
    )]
    pub fn start(
        battles: &Battles,
        battle: u32,
        seat: GameSeat,
        tracks: Option<Vec<String>>,
    ) -> Self {
        let loader = battles.loader(battle);
        let handle = std::thread::spawn(move || {
            let mut lines = Vec::new();
            let kept = |name: &str| tracks.iter().flatten().any(|t| t == name);
            let sound = tracks.is_some().then_some(&kept as &dyn Fn(&str) -> bool);
            let loaded = first_game_frame(&loader, seat, sound, &mut lines);
            (loaded, lines)
        });
        Self { battle, handle }
    }

    /// Whether the load is done.
    #[must_use]
    pub fn done(&self) -> bool {
        self.handle.is_finished()
    }

    /// The load's first frame and what it loaded, waited for when it is not done; its lines
    /// added to `lines`.
    ///
    /// # Errors
    /// The frame does not draw, or the thread panicked.
    pub fn take(self, lines: &mut Vec<String>) -> Result<(Option<Screen>, Option<Ahead>), String> {
        let (loaded, said) = self
            .handle
            .join()
            .map_err(|_| "the battle's load stopped (a panic)".to_owned())?;
        lines.extend(said);
        loaded
    }
}

impl std::fmt::Debug for Loading {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Loading")
            .field("battle", &self.battle)
            .field("done", &self.done())
            .finish_non_exhaustive()
    }
}

/// The first frame of the battle `ground` holds (its `name` in `lines`), as its element draws it
/// at its start: unattended, no sound, a stopped clock, the settings as last read (at the
/// window's start, or again before the last battle hosted: [`Battles::settings_now`]);
/// since E24 M5 T6c a battle against a player's side before its first turn (`battle_start`'s fade
/// in comes before the first activation: `Hosted::before_first_turn`).
fn start_frame(
    battles: &Battles,
    ground: &Ground,
    name: &str,
    lines: &mut Vec<String>,
) -> Result<Option<Screen>, String> {
    let prepared = match Prepared::new(ground) {
        Ok(prepared) => prepared,
        Err(e) => {
            lines.push(format!("{name}: {e}; its first frame not drawn"));
            return Ok(None);
        }
    };
    let setup = Setup {
        library: None,
        keys: battles.keys.clone(),
        settings: battles.settings,
        settings_path: battles.settings_path.clone(),
        book_memory: battles.book,
        from: 0,
        sound: None,
        install: battles.source.install.clone(),
        seed: battles.source.seed,
        wait_for_sounds: battles.waits,
        unattended: true,
        presses: Some(Presses {
            close_result: true,
            ..Presses::default()
        }),
    };
    let mut hosted = match prepared.start(setup, &|| 0, lines) {
        Ok(hosted) => hosted,
        Err(not) => {
            lines.push(format!("{name}: {}; its first frame not drawn", not.error));
            return Ok(None);
        }
    };
    // Before its first turn where its defender is a player's (E24 M5 T6c, design §5.34: the
    // panel as built, in the defender's colours, `seat-human-*` at the fade in's end).
    if let Some(screen) = hosted.before_first_turn()? {
        return Ok(Some(screen));
    }
    Ok(hosted.due(0)?.map(|frame| frame.screen))
}

/// Presents the battle's `frame`, with the drawn cursor at `pointer` if any (only its rectangle
/// widened again, by `widening`: `h3-view window`'s way).
fn present(
    win: &mut Window,
    (frame, widening): (&Frame, &Widening),
    pointer: Option<(i32, i32)>,
    cursor: &Cursor,
) -> Result<(), String> {
    match pointer {
        Some((x, y)) => {
            let mut screen = frame.screen.clone();
            cursor.draw(&mut screen, x, y);
            let mut widened = frame.xrgb.clone();
            widening.widen_rect(&screen, cursor.rect(x, y), &mut widened);
            win.present(&widened)
        }
        None => win.present(&frame.xrgb),
    }
}

#[cfg(test)]
mod tests {
    use h3_view::keys::Context;

    use super::*;

    #[test]
    fn escape_over_play_s_battle_is_a_key_without_a_command() {
        // The original's switch of keys (0x4758FB) has no case for it; the viewers' quit ended play.
        let escape = |keys: &Keys, context| keys.command(context, false, "Escape");
        let quit = Some(Command::Window(Own::Quit));
        let play = play_s(Keys::original(), false);
        for context in [Context::Battle, Context::Tactics] {
            assert_eq!(escape(&play, context), None);
        }
        assert_eq!(escape(&Keys::original(), Context::Battle), quit);
        assert_eq!(
            escape(&play_s(Keys::original(), true), Context::Battle),
            quit
        );
        // What is open over it keeps its own.
        for context in [
            Context::Message,
            Context::Book,
            Context::Aim,
            Context::Result,
        ] {
            let own = escape(&Keys::original(), context);
            assert!(own.is_some() && own != quit, "{context:?}");
            assert_eq!(escape(&play, context), own);
        }
        // The window's other keys stay the window's.
        let full = play.command(Context::Battle, false, "F11");
        assert_eq!(full, Some(Command::Window(Own::Fullscreen)));
    }

    #[test]
    fn the_settings_read_again_before_a_battle() {
        // E24 M4 T6 (R5-10): a battle's options dialog writes the file; the next battle reads it,
        // the speed too; an unreadable file keeps the settings read before, noted.
        let dir = std::env::temp_dir().join(format!("h3-map-view-settings-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(folder::SETTINGS);
        let _ = fs::remove_file(&path);
        let first = read_settings(&path).unwrap();
        assert_eq!(first, Settings::FIRST_RUN);
        let mut battles = Battles {
            list: Vec::new(),
            draws: 0,
            source: Source {
                input: dir.join("r.jsonl"),
                seed: 0,
                speed: Speed::new(first.speed),
                packs: dir.clone(),
                install: dir.clone(),
                humans: [false; 2],
                computer: Computer::Greedy,
                server: None,
                battle: 0,
            },
            keys: Keys::original(),
            settings: first,
            settings_path: path.clone(),
            waits: true,
            book: BookMemory::default(),
        };
        let faster = Settings {
            speed: (first.speed + 1) % 3,
            ..first
        };
        fs::write(&path, faster.write()).unwrap();
        let mut lines = Vec::new();
        assert_eq!(battles.settings_now(&mut lines), faster);
        assert_eq!(battles.source.speed, Speed::new(faster.speed));
        fs::write(&path, "battle = 3").unwrap();
        assert_eq!(battles.settings_now(&mut lines), faster);
        assert_eq!(lines.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn each_battle_draws_its_start_sound_and_its_track() {
        // E24 L11 (MCL-Q96 (a)): one of eight start sounds and one of four tracks by the battle's
        // number and the game's seed, the same for what loads it ahead; none of them always.
        let packs = h3_battle_client::assets::packs_dir();
        let mut battles = Battles::live(&packs, Path::new("nowhere"), None).unwrap();
        let mut seen = [
            std::collections::BTreeSet::new(),
            std::collections::BTreeSet::new(),
        ];
        for draws in [0, 7, u64::MAX] {
            battles.draws = draws;
            for n in 0..100 {
                let seed = u32::try_from(battles.opening(n)).unwrap();
                let opening = h3_view::sound::opening(seed);
                seen[0].insert(opening.start_sound());
                seen[1].insert(opening.music_file());
                assert_eq!(battles.tracks(n)[0], opening.music_file());
                assert_eq!(battles.loader(n).source.seed, u64::from(seed));
            }
        }
        assert_eq!([seen[0].len(), seen[1].len()], [8, 4]);
    }
}
