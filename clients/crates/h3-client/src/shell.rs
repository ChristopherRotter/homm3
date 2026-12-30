//! `h3-client shell` (E27 M2 T3a, T4; CLT-Q103, decision 21; `h3-view shell` until the shell's
//! own crate, E24 M5 T2b's agreement): the game shell's frame, three ways.
//!
//! - **Headless by words** (T3a): `h3_view::shell::text`, a word a line: the screen on is printed
//!   with the words it takes, each word read ends it and prints the next. The words come from
//!   standard input, or from a script file (`--script`), each echoed after `> `; a word a script's
//!   screen does not take ends the run with exit code 1.
//! - **A recipe's steps replayed** (T4: `--steps <file> --frames <dir>`): a capture recipe's steps
//!   (`clients/capture/shell/<group>.toml`, a step a line) played on the shell's own clock
//!   (`h3_view::shell::replay`), each shot written as `<dir>/<shot>.565` and each clip's changed
//!   frame as `<dir>/<clip>/t<ms>.565` (800 × 600 pixels of 5-6-5, little-endian, as the
//!   harness's dumps), listed in `<dir>/replay.txt` (`shot <name> t<ms>`, `clip <name> t<ms>`, and
//!   `stop <k> <why>` when step `k` is one the viewer cannot take). `h3shell.py drawn` compares
//!   them with the original's shots.
//! - **In a window** (T4: `--window`): the built screens drawn (`h3_view::shell::look`), the
//!   others black until their task, the cursor the shell's arrow; the words still read from
//!   standard input. Closing the window ends it. The main menu takes the mouse and its hotkeys
//!   (T6a: `h3_view::shell::menu`, the key table `h3_view::shell::keys`; since M2's review the
//!   user's file over it as the battle window's, `--keys`, else the player's `keys.toml`: its
//!   `[shell]`), New Game's and Load Game's menus theirs (T6b1), each press playing its sample
//!   (`button.wav`); the music (`MAINMENU.MP3`, looping) is asked for as each menu opens, as
//!   `main_menu_run` and `game_type_menu_run` ask for it (the track playing goes on). High Scores'
//!   tables are the window's scores file's (E27 M4 T1b: `--scores`, else the player's
//!   `scores.toml`; none there: `CampHigh.txt`'s defaults), written whole as Reset's OK resets
//!   them; the replay starts from the defaults and writes none. A game begun is played (E27, "Begin
//!   calls play"): at the loading screen's black the shell hands it to the map client's play
//!   (`h3_map_client::play::play`, E24 M5 T2b's API) with the window and the sound lent, and takes
//!   play's end as its own ([`play_ended`]); the replay and the words stop at play as before.
//!
//! `--no-intro` starts at the main menu (the setting `Show Intro` off); else the start's clips
//! play first (T5a: `h3_view::shell::start`, read from the video archives, `introrim.pcx` from the
//! LODs), from Bink or with `--video-quality low` from their Smacker copies (the setting Bink
//! Video 0, CLT-Q96). The replay draws them as the DLLs copy them and paces a silent Smacker clip
//! as `SmackWait` does (`Bugs::Original`), the window whole and each frame on its time
//! (CLT-Q129 (b)), on the window's own clock. Both give the main menu the inputs of the fade
//! before it (CLT-Q130 (a), `Start::keeps_input`).
//!
//! **The sound** (E27 M2 T5b1): `--effects <0..9>` is the effects setting (the window's default
//! the settings file's, 5 without one, the game's; the replay's 0, the harness's silent runs).
//! The window opens its sound device whatever the settings (since E24 M8's second hand test,
//! design-m8 §8.53: a volume raised from 0 in play is heard, there and after it); after play its
//! music's and clips' volumes are the settings play's system options left (`shell_sound`). Without
//! the window's focus its music fades out and its clips play silent
//! (`HostSound::window_focus`), looked at on every turn of its loop: so whatever play left the
//! sound as, the menus' music comes back with them. With the effects
//! above 0, with a sound device (the window's) or none needed (the replay), the clips play with
//! their sound: a Smacker clip's frames then follow it (`h3_view::shell::start::SmackSound`), and
//! the window plays each clip's track from its start (`HostSound::play_clip`, at
//! `h3_view::clip_sound::volume`) until a skip stops it, or whole once its clip ran to its end
//! (CLT-Q125, decision 34: the original cuts the last frame's sound at the close); the replay
//! lists each start, skip and close in `replay.txt` (`sound <file> t<ms>`, `quiet <file> t<ms>`,
//! `closed <file> t<ms>`), and (T6a) each press's sample as the harness logs the original's
//! (`sample button.wav t<ms> ch<k> <length>ms x1`: `h3_view::shell::samples`).
//!
//! **The network** (E24 M8 T7c, [`crate::network`]): the window's Multiplayer dialog under TCP/IP
//! lists, hosts and joins the games in setup of a server (`--server <address>`, else the settings
//! file's `[network]` table's `server`, else the one Search names), its keys pinned in `pins.txt`
//! here; the replay answers the dialog as the harness's Wine answers the original.
//!
//! The menus' boxes (T6a, T6b1): Quit's question and the buttons' help, their texts the user's
//! tables' through the key catalogue (`shell.main-menu.*`, `shell.game-type.help.*`), laid out at
//! the start. The stubs (T6b2): New Game's Campaign and Tutorial and the main menu's High Scores
//! and Credits show a notice in the client's own words (`shell.stub.*`, its own pack
//! `clients/text/en.json`) over the menu they were chosen from, in the window; its OK goes back to
//! that menu. The replay stops at them (the original shows its own screens there). The
//! Multiplayer dialog and the hot seat's names (T7): their hints, help and title the user's
//! tables' (`shell.multiplayer.*`, `shell.hot-seat.*`), the network modes' notice and the scenario
//! screen's stub the client's (`shell.stub.network`, `shell.stub.scenario`); the window, the
//! client's profile alone since T7b (decision 39), gives the dialogs' edits the text the keys
//! print while an edit types (SDL's text input, `h3_sdl::Window::typed`: the system's layout),
//! the edits' keys and the hot seat's ring through the key table with Shift as held
//! (`h3_sdl::Window::scans`, `keys::command_for`), no scan code (the original's profile's
//! typing, by the US table, is the replay's alone: M2's review). The replay draws a game type
//! menu's rows its redraw does not show as last shown (CLT-Q118: `h3_view::shell::menu::Stale`,
//! the original's profile).

use std::cell::RefCell;
use std::fs;
use std::io::{self, BufRead};
use std::mem;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

use h3_assets::wav::Pcm;
use h3_game::GameRuleset;
use h3_render::Bugs;
use h3_render::blit::draw_image;
use h3_render::screen::Screen as Pixels;
use h3_sdl::{Config, CursorImage, Event, Key, KeyScan, Window};
use h3_ui::cursor::Cursor;
use h3_ui::keys::Keys;
use h3_ui::text::Args;
use h3_view::batch::Batch;
use h3_view::compose::FORMAT;
use h3_view::message::{self, MessageBox, Style};
use h3_view::shell::credits::{self, Credits};
use h3_view::shell::keys::{self as shell_keys, Command, GAME_TYPE, MAIN_MENU};
use h3_view::shell::look::{self, CursorLook, ShellLayout};
use h3_view::shell::lost::{self, Lost};
use h3_view::shell::menu::{self, Arrow, Boxes, Front, Kind, Menu, Menus};
use h3_view::shell::multiplayer::{self, Multiplayer, Texts};
use h3_view::shell::play::Ending;
use h3_view::shell::replay::{self, INPUT_STEP, Replay, Stop, Take};
use h3_view::shell::scenario::{self, Begun, Bonus, Scenario};
use h3_view::shell::scores::{self, Pictures, Scores, ScoresLook, Tab, Tables};
use h3_view::shell::start::{self as clips, Header, Op, Pace, Part, Picture, Source, Start};
use h3_view::shell::won::{self, Victory, Won};
use h3_view::shell::{Ended, Game, Kind as ScenarioKind, PlayEnd, Request, Screen, Shell, text};

use h3_battle_client::assets;
use h3_battle_client::audio::HostSound;
use h3_battle_client::folder;
use h3_battle_client::lods::Lods;
use h3_battle_client::videos::Videos;
use h3_battle_client::writes;

use crate::black::Black;
use crate::network::begin::{self as launch, Launch};
use crate::network::setup::Room;
use crate::network::{self, Network};

/// The original's screen.
const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;
/// Where the harness parks the pointer before the game starts (h3shell's `PARK`).
const PARK: [i32; 2] = [400, 300];

/// How the command runs.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Mode {
    /// Words from standard input, or from a script.
    Words(Option<PathBuf>),
    /// A recipe's steps into frames.
    Replay {
        steps: PathBuf,
        frames: PathBuf,
        pointer: [i32; 2],
        input_step: u32,
        /// The original's draws of the scenario screen's background, an opening each (E27 M3
        /// T1a: `--backgrounds`, a recipe's).
        backgrounds: Vec<u8>,
        /// A file naming the maps the scenario list reads, one a line (E27 M3 T1b1: `--maps`, a
        /// recipe's `maps`); none for every map of the installation.
        maps: Option<PathBuf>,
        /// The harness's probes (E27 M5 T1c1: `--probes`, `clients/capture/screens.toml`): play's
        /// screens and buttons, looked for in play's frames.
        probes: Option<PathBuf>,
    },
    /// In a window, at a scale (`None`: the largest that fits).
    Window(Option<u32>),
}

/// The command's options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    mode: Mode,
    intro: bool,
    /// The setting Bink Video (Video Quality High: the start's Bink clips).
    bink_video: bool,
    /// The effects setting (0 to 9), when given.
    effects: Option<u8>,
    /// The installation named (the command line's; a replay's else `$H3_INSTALL`'s, which a window
    /// leaves to `h3_battle_client::install::find`, that names it); empty when none is, until
    /// [`Options::settled`] finds one.
    install: PathBuf,
    /// The window's key file (`--keys`; else the player's `keys.toml` if there is one,
    /// `h3_battle_client::folder`: its `[shell]` table, M2's review of E27, as the battle window's
    /// `[battle]`).
    keys: Option<PathBuf>,
    /// The window's scores file (E27 M4 T1b: `--scores`; else the player's `scores.toml`, beside
    /// the settings' and the keys').
    scores: Option<PathBuf>,
    /// The saves' folder (E27 M4 T4b1: `--games`; else in a window the player's
    /// ([`crate::saves::folder`]), in a replay `games` here): the load mode lists its saves, a
    /// replay's the harness's made saves.
    games: Option<PathBuf>,
    /// The settings file (E27 M5 T2b1: `--settings`; else in a window the player's
    /// `settings.toml`, the battle window's): the system options' settings read from it and written
    /// at their close after a change; a replay's the harness's (a recipe's registry). Its
    /// `[graphics]` and `[sound]` read as each play begins in a window (E27 M5 T7, decision 116; E24
    /// M6 T9), never in a replay.
    settings: Option<PathBuf>,
    /// The window's server for TCP/IP (E24 M8 T7c: `--server`; else the settings file's
    /// `[network]` table's `server`, *provisional*).
    server: Option<String>,
    /// A server's game's seat the window plays at once (E24 M8 T7e: `--online`,
    /// `h3-map-view connect`'s arguments).
    online: Option<Box<h3_map_client::connect::Options>>,
    /// A server's game's view checked, for at most this many seconds (E24 M8 T7e: `--check`, the
    /// runners').
    check: Option<u32>,
    /// Play's sound options in place of the settings file's (E24 M6 T9, design-m6 §6.62:
    /// `--wait-for-sounds on|off`).
    sounds: Option<h3_map_client::play::Sounds>,
}

impl Options {
    /// Parses `[--script <file> | --steps <file> --frames <dir> [--pointer <x>,<y>]
    /// [--input-step <ms>] [--backgrounds <n>,…] [--maps <file>] [--probes <file>] | --window [--scale <n>]
    /// [--keys <file>] [--scores <file>] [--server <address>] [--online <connect's arguments>]
    /// [--check <s>] [--wait-for-sounds on|off]] [--games <dir>] [--settings <file>] [--no-intro]
    /// [--video-quality high|low] [--effects <0..9>] [--install <dir>]`; the installation
    /// defaults to `$H3_INSTALL`, else a replay's and a window's are found as they start
    /// ([`Options::settled`]).
    ///
    /// # Errors
    /// An unknown argument, a flag without its value, or two modes.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        // An adapter's ambient input, read once here.
        let env = std::env::var_os("H3_INSTALL").map(PathBuf::from);
        Self::parse_with(args, env)
    }

    fn parse_with(args: &[String], env: Option<PathBuf>) -> Result<Self, String> {
        let (mut script, mut steps, mut frames, mut install) = (None, None, None, None);
        let (mut pointer, mut input_step, mut scale) = (None, None, None);
        let (mut intro, mut window, mut bink_video) = (true, false, true);
        let (mut effects, mut keys, mut backgrounds, mut maps) = (None, None, None, None);
        let (mut scores, mut games, mut probes, mut settings) = (None, None, None, None);
        let (mut server, mut online, mut check) = (None, None, None);
        let mut sounds = None;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            let mut value = || {
                rest.next()
                    .cloned()
                    .ok_or_else(|| format!("shell: `{arg}` needs a value"))
            };
            match arg.as_str() {
                "--script" => script = Some(PathBuf::from(value()?)),
                "--steps" => steps = Some(PathBuf::from(value()?)),
                "--frames" => frames = Some(PathBuf::from(value()?)),
                "--install" => install = Some(PathBuf::from(value()?)),
                "--pointer" => pointer = Some(point(&value()?)?),
                "--input-step" => input_step = Some(number(&value()?)?),
                "--backgrounds" => backgrounds = Some(draws(&value()?)?),
                "--maps" => maps = Some(PathBuf::from(value()?)),
                "--probes" => probes = Some(PathBuf::from(value()?)),
                "--scale" => scale = Some(number(&value()?)?),
                "--keys" => keys = Some(PathBuf::from(value()?)),
                "--scores" => scores = Some(PathBuf::from(value()?)),
                "--games" => games = Some(PathBuf::from(value()?)),
                "--settings" => settings = Some(PathBuf::from(value()?)),
                "--server" => server = Some(value()?),
                "--online" => online = Some(Box::new(launch::online(&value()?)?)),
                "--check" => check = Some(number(&value()?)?),
                "--wait-for-sounds" => {
                    let word = h3_map_client::play::Sounds::word(&value()?);
                    sounds = Some(word.map_err(|e| format!("shell: {e}"))?);
                }
                "--window" => window = true,
                "--no-intro" => intro = false,
                "--effects" => {
                    let v = value()?;
                    effects = Some(
                        v.parse::<u8>()
                            .ok()
                            .filter(|e| *e <= 9)
                            .ok_or_else(|| format!("shell: effects `{v}` (0 to 9)"))?,
                    );
                }
                "--video-quality" => {
                    bink_video = match value()?.as_str() {
                        "high" => true,
                        "low" => false,
                        other => return Err(format!("shell: video quality `{other}`")),
                    };
                }
                other => return Err(format!("shell: unknown argument `{other}`")),
            }
        }
        let replaying = steps.is_some() || frames.is_some();
        let modes = usize::from(script.is_some()) + usize::from(replaying) + usize::from(window);
        if modes > 1 {
            return Err("shell: one of --script, --steps and --window".into());
        }
        let lone = |given: bool, flag: &str, mode: &str| {
            if given {
                Err(format!("shell: {flag} only with {mode}"))
            } else {
                Ok(())
            }
        };
        let replay_only = pointer.is_some()
            || input_step.is_some()
            || backgrounds.is_some()
            || maps.is_some()
            || probes.is_some();
        lone(
            !replaying && replay_only,
            "--pointer, --input-step, --backgrounds, --maps and --probes",
            "--steps",
        )?;
        lone(!window && scale.is_some(), "--scale", "--window")?;
        lone(!window && keys.is_some(), "--keys", "--window")?;
        lone(!window && scores.is_some(), "--scores", "--window")?;
        lone(!window && server.is_some(), "--server", "--window")?;
        lone(!window && online.is_some(), "--online", "--window")?;
        lone(!window && check.is_some(), "--check", "--window")?;
        lone(!window && sounds.is_some(), "--wait-for-sounds", "--window")?;
        let mode = match (steps, frames) {
            (Some(steps), Some(frames)) => Mode::Replay {
                steps,
                frames,
                pointer: pointer.unwrap_or(PARK),
                input_step: input_step.unwrap_or(INPUT_STEP),
                backgrounds: backgrounds.unwrap_or_default(),
                maps,
                probes,
            },
            (None, None) if window => Mode::Window(scale),
            (None, None) => Mode::Words(script),
            _ => return Err("shell: --steps and --frames go together".into()),
        };
        Ok(Self {
            mode,
            intro,
            bink_video,
            effects,
            install: install.or(env.filter(|_| !window)).unwrap_or_default(),
            keys,
            scores,
            games,
            settings,
            server,
            online,
            check,
            sounds,
        })
    }

    /// The options of a player's start (E22 M4): the shell in a window, everything by default.
    #[must_use]
    pub fn player() -> Self {
        Self {
            mode: Mode::Window(None),
            intro: true,
            bink_video: true,
            effects: None,
            install: PathBuf::new(),
            keys: None,
            scores: None,
            games: None,
            settings: None,
            server: None,
            online: None,
            check: None,
            sounds: None,
        }
    }

    /// The options with the installation settled (E22 M4): the one named; else a replay's the
    /// checkout's copy, as the viewers', and a window's found or asked for
    /// ([`crate::install::settle`]). None when the player quit at a question.
    ///
    /// # Errors
    /// A window's: the one named is none, or none is found and nobody names one.
    fn settled(&self) -> Result<Option<Self>, String> {
        let named = Some(self.install.as_path()).filter(|dir| !dir.as_os_str().is_empty());
        let install = match (&self.mode, named) {
            (Mode::Window(_), named) => match crate::install::settle(named)? {
                Some(install) => install,
                None => return Ok(None),
            },
            (_, Some(dir)) => dir.to_path_buf(),
            (_, None) => h3_battle_client::install::default_dir(),
        };
        Ok(Some(Self {
            install,
            ..self.clone()
        }))
    }

    /// The saves' folders: `--games`'s, else a window's the player's ([`crate::saves::folder`]),
    /// a replay's [`crate::saves::GAMES`] in the working directory, never the player's own saves.
    ///
    /// # Errors
    /// There is no folder for them, or it is in an installation.
    fn games(&self) -> Result<crate::saves::Folders, String> {
        let one = match (&self.games, &self.mode) {
            (Some(games), _) => games.clone(),
            (None, Mode::Window(_)) => return crate::saves::folder(),
            (None, _) => PathBuf::from(crate::saves::GAMES),
        };
        writes::settled(one).map(crate::saves::Folders::one)
    }

    /// The system options' settings (E27 M5 T2b1, *provisional*): the settings file's
    /// (`--settings`, else in a window the player's, `h3_battle_client::folder`: the battle
    /// window's, `[battle]` the combat options', `[system]` the system options', since E27 M5 T7
    /// `[graphics]` play's graphics options, `h3_map_client::play::Graphics`) when it is there,
    /// else a first run's (`h3_view::shell::system::Settings::read`), each value its reading left
    /// out told on standard error; the file the dialog writes them to (none in a replay or a script
    /// without `--settings`).
    ///
    /// # Errors
    /// The file does not read, or is not the settings' TOML.
    fn settings(&self) -> Result<(h3_view::shell::system::Settings, Option<PathBuf>), String> {
        let window = matches!(self.mode, Mode::Window(_));
        let path = match &self.settings {
            Some(path) => Some(writes::settled(path.clone())?),
            None if window => Some(folder::file(folder::SETTINGS)?),
            None => None,
        };
        let text = match &path {
            Some(p) => match fs::read_to_string(p) {
                Ok(text) => Some(text),
                Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                Err(e) => return Err(format!("{}: {e}", p.display())),
            },
            None => None,
        };
        let from = || {
            path.as_ref()
                .map_or(String::new(), |p| p.display().to_string())
        };
        let (settings, notes) = h3_view::shell::system::Settings::read(text.as_deref())
            .map_err(|e| format!("{}: {e}", from()))?;
        for note in notes {
            say!("shell: settings: {}: {note}", from());
        }
        Ok((settings, path))
    }
}

/// The scores file's text at `path` (E27 M4 T1b): none when there is none yet (a first run's, or
/// one never reset: the defaults).
fn scores_text(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// The maps a replay's file `path` names, one a line (E27 M3 T1b1: a recipe's `maps`); none for
/// none given.
fn maps_named(path: Option<&Path>) -> Result<Option<Vec<String>>, String> {
    path.map(|p| {
        let text = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect())
    })
    .transpose()
}

fn number(s: &str) -> Result<u32, String> {
    s.parse()
        .map_err(|_| format!("shell: `{s}` is not a number"))
}

/// The scenario screen's background draws, `0` or `1` each, comma-separated.
fn draws(s: &str) -> Result<Vec<u8>, String> {
    s.split(',')
        .map(|n| match n.trim() {
            "0" => Ok(0),
            "1" => Ok(1),
            _ => Err(format!("shell: background `{n}` (0 or 1)")),
        })
        .collect()
}

fn point(s: &str) -> Result<[i32; 2], String> {
    let bad = || format!("shell: `{s}` is not <x>,<y>");
    let (x, y) = s.split_once(',').ok_or_else(bad)?;
    Ok([x.parse().map_err(|_| bad())?, y.parse().map_err(|_| bad())?])
}

/// Runs the shell as the options say.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    if let Mode::Words(script) = &options.mode {
        return words(options.intro, script.as_deref());
    }
    match drawn(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            say!("shell: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The player's start (E22 M4): the shell in its window ([`Options::player`]).
///
/// # Errors
/// The program's own files, the installation, the player's folder or the window.
pub fn start() -> Result<(), String> {
    drawn(&Options::player())
}

/// Reads the program's own files that the window and play read, the original's aside (E22 M4:
/// whether a package is whole): the line to tell.
///
/// # Errors
/// The first that is missing or does not read.
pub fn check() -> Result<String, String> {
    assets::check_data()?;
    assets::check_files()?;
    let clients = assets::clients_dir();
    let read = |path: PathBuf| {
        fs::read_to_string(&path)
            .map_err(|e| format!("{}: {e}", path.display()))
            .map(|text| (path.display().to_string(), text))
    };
    let (path, text) = read(clients.join("layouts").join("shell.toml"))?;
    look::parse_layout(&text).map_err(|e| format!("{path}: {e}"))?;
    let tables = assets::load(&assets::default_dir(), assets::ALL)?;
    let keys = h3_battle_client::text::default_keys();
    let (path, text) = read(keys.clone())?;
    let entries = h3_battle_client::text::entries(&tables);
    let parsed =
        h3_ui::text::keys::Keys::parse(&text, &entries).map_err(|e| format!("{path}: {e}"))?;
    h3_battle_client::text::own_pack(&keys, &parsed)?;
    h3_battle_client::maps::rules()?;
    h3_map_client::check_data(&clients.join("map"))?;
    Ok(format!(
        "the program's own files are whole ({})",
        clients.display()
    ))
}

/// A replay or the window.
fn drawn(options: &Options) -> Result<(), String> {
    assets::check_data()?;
    let Some(options) = &options.settled()? else {
        return Ok(());
    };
    match &options.mode {
        Mode::Words(_) => Ok(()),
        // A replay's High Scores start from the defaults (as the recipes' runs: no HiScore.dat)
        // and write no file.
        Mode::Replay { maps, .. } => maps_named(maps.as_deref())
            .and_then(|only| {
                // The replay lists the saves once, at its start (E27 M4 T6, the review's B4).
                let given = (only.as_deref(), options.games()?, true);
                Drawer::load(&options.install, Bugs::Original, given, None)
            })
            .and_then(|drawer| replay_steps(options, &drawer)),
        Mode::Window(scale) => {
            let path = folder::settled(options.scores.clone(), folder::SCORES)?;
            scores_text(&path)
                .and_then(|text| {
                    let file = Some((path.as_path(), text.as_deref()));
                    let given = (None, options.games()?, false);
                    Drawer::load(&options.install, Bugs::Fixed, given, file)
                })
                .and_then(|drawer| in_window(options, *scale, &drawer, &path))
        }
    }
}

/// The words, from standard input or a script (T3a).
fn words(intro: bool, script: Option<&Path>) -> ExitCode {
    let mut shell = Shell::new(intro);
    println!("{}", text::describe(shell.screen()));
    let lines: Vec<String> = match script {
        Some(path) => match fs::read_to_string(path) {
            Ok(script) => script.lines().map(String::from).collect(),
            Err(e) => {
                say!("shell: {}: {e}", path.display());
                return ExitCode::FAILURE;
            }
        },
        None => {
            for line in io::stdin().lock().lines() {
                let Ok(line) = line else { break };
                println!("{}", text::answer(&mut shell, &line));
                if shell.screen() == Screen::End {
                    break;
                }
            }
            return ExitCode::SUCCESS;
        }
    };
    for line in lines {
        let refused = !line.trim().is_empty() && text::ending(shell.screen(), &line).is_none();
        println!("> {}", line.trim());
        println!("{}", text::answer(&mut shell, &line));
        if refused {
            return ExitCode::FAILURE;
        }
        if shell.screen() == Screen::End {
            break;
        }
    }
    ExitCode::SUCCESS
}

/// `H3Intro`'s frame (`start_clips` 0x4EE7A6 hands it to `video_play_framed`).
const RIM: &str = "introrim.pcx";
/// The buttons' press sample (`button_sample` 0x694DA4, loaded at 0x4EDA51), and its entry in the
/// sound archives (their names without the extension).
const BUTTON: &str = "button.wav";
const BUTTON_ENTRY: &str = "BUTTON";
/// Its volume (`button_press` 0x45688F: 64, on Miles' scale).
const BUTTON_VOLUME: u8 = 64;

/// The sound archives' entry of a network game's chat's sample (E24 M8 T7d).
fn chat_entry(sound: scenario::ChatSound) -> String {
    h3_battle_client::audio::stem(sound.file())
}

/// The menus' music (`main_menu_run` 0x4FB6E0: "MainMenu", `MAINMENU.MP3`).
const MAIN_MUSIC: &str = "MainMenu";
/// The lost screen's music (`scenario_lose_screen` 0x4EE2DE: "UltimateLose", once; E27 M5 T6a).
const LOSE_MUSIC: &str = "UltimateLose";
/// The won screen's music (`scenario_win_screen` 0x4F420A: "Win Scenario", looping through the
/// entry and High Scores; E27 M5 T6b).
const WIN_MUSIC: &str = "Win Scenario";

/// The shell's layout, its assets and its cursor: what draws a frame.
struct Drawer {
    layout: ShellLayout,
    batch: Batch,
    /// The arrows, the default cursors' and the adventure map's (CLT-Q137), each drawn and as
    /// the window's hardware cursor.
    cursor: Cursor,
    hardware: CursorImage,
    adventure: Cursor,
    adventure_hardware: CursorImage,
    /// The hourglass (E24 M8 T7e).
    busy: Cursor,
    busy_hardware: CursorImage,
    bugs: Bugs,
    /// `introrim.pcx` drawn on the screen (none when the LODs lack it: `H3Intro` then plays on
    /// what the back buffer held).
    rim: Option<Pixels>,
    videos: Videos,
    /// `LOSEGAME.SMK`'s bytes (E27 M5 T6a: the lost screen's clip), none when no archive holds
    /// it (the screen then goes to its fade).
    lose: Option<Vec<u8>>,
    /// The won screen's clip 35, `HSANIM.SMK` and `HSLOOP.SMK` (E27 M5 T6b), none where the
    /// archives hold none.
    win: [Option<Vec<u8>>; 2],
    /// The menus as they open: their dialogs and their boxes laid out (T6a, T6b1).
    menus: Menus,
    /// The press sample, when the sound archives hold it.
    button: Option<Pcm>,
    /// A network game's (E24 M8 T7d): the chat's samples by their entries, and the battle DEFs a
    /// wait's creature is drawn of (those of High Scores' creatures, less the Devils:
    /// `scenario_network_message` 0x588EB9).
    chat: std::collections::BTreeMap<String, Pcm>,
    walkers: Vec<String>,
    /// The game's rules the maps are imported with (E27 M3 T3b1), the begin's setup too (T6).
    rules: GameRuleset,
    /// Play's notices in place of the stub's (T6; E27 M4 T4b2).
    play: PlayNotices,
    /// The saves' folder and what a save the client cannot list shows (E27 M4 T4b1: the window
    /// lists the folder again at each opening of the load mode).
    games: PathBuf,
    /// The folder of servers' games' files, the same one but in an install (`crate::saves::Folders`).
    servers: PathBuf,
    broken: crate::saves::Broken,
}

impl Drawer {
    /// This machine's saves listed now, over the maps of `install`.
    fn saves(&self, install: &Path) -> crate::saves::Listing {
        let own = crate::saves::Which::Own;
        crate::saves::listing(&self.games, install, &self.rules, &self.broken, own)
    }

    /// The layout (`clients/layouts/shell.toml`) and its assets from `install`'s archives, read
    /// by their tables in one batch (CLT-Q2); High Scores' tables the scores file's (its path
    /// and text, `scores`: the window's, its text none while there is no file) over the defaults
    /// (E27 M4 T1b), the defaults with none; its error box named after the path (T6). The saves
    /// of `games` listed now when `listed` (the replay's, which lists once; the window lists them
    /// at each opening of the load mode, E27 M4 T6, the review's B4).
    fn load(
        install: &Path,
        bugs: Bugs,
        (maps, folders, listed): (Option<&[String]>, crate::saves::Folders, bool),
        scores: Option<(&Path, Option<&str>)>,
    ) -> Result<Self, String> {
        let crate::saves::Folders { games, servers } = folders;
        let path = assets::clients_dir().join("layouts").join("shell.toml");
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let layout = look::parse_layout(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let lods = Lods::open(install)?;
        let tables = assets::load(&assets::default_dir(), assets::ALL)?;
        let mut names = look::names(&layout);
        names.push(String::from(RIM));
        // The heroes' small portraits (E27 M3 T3b1: the advanced options' rows).
        names.extend(portraits(&tables));
        // High Scores' defaults, a scores file's tables (T1b) and the creatures' DEFs the rows of
        // both show (E27 M4 T1a).
        let (scores_tables, creature_defs) = scores_tables(&layout.high_scores, &lods, scores)?;
        names.extend(creature_defs.values().cloned());
        let walks = |id: &i32| (0..112).contains(id) && !matches!(id, 54 | 55);
        let walkers = creature_defs.iter().filter(|(id, _)| walks(id));
        let walkers = walkers.map(|(_, def)| def.clone()).collect();
        let mut batch = Batch::with_bugs(bugs);
        for (name, bytes) in names.iter().zip(lods.batch(&names)?) {
            batch.add(name, &bytes).map_err(|e| e.to_string())?;
        }
        let pictures = creature_pictures(&batch, creature_defs);
        let (menus, rules, play, broken) = menus(
            &layout,
            (&batch, &tables),
            &lods,
            (install, maps, listed.then_some(games.as_path())),
            (scores_tables, pictures),
            bugs,
        )?;
        let mut lines = Vec::new();
        let mut samples = vec![BUTTON_ENTRY.to_owned()];
        samples.extend(scenario::ChatSound::ALL.map(chat_entry));
        let mut chat = h3_battle_client::audio::clips(install, &samples, &mut lines)?;
        let button = chat.remove(BUTTON_ENTRY);
        let rim = batch.picture(RIM).and_then(|pcx| {
            let mut pixels = Pixels::new(WIDTH, HEIGHT, FORMAT)?;
            draw_image(&mut pixels, pcx, 0, 0);
            Some(pixels)
        });
        let arrow = |look: &CursorLook| {
            let (def, frame) = (&look.def, look.frame);
            let cursor = batch
                .sprite(def)
                .and_then(|s| Cursor::read(s, frame, (look.hot[0], look.hot[1]), FORMAT))
                .ok_or_else(|| format!("{def}: no frame {frame}"))?;
            let image = cursor.image(FORMAT);
            let hardware = CursorImage {
                width: image.width,
                height: image.height,
                hot_x: image.hot.0,
                hot_y: image.hot.1,
                rgba: image.rgba,
            };
            Ok::<_, String>((cursor, hardware))
        };
        let (cursor, hardware) = arrow(&layout.cursor)?;
        let (adventure, adventure_hardware) = arrow(&layout.adventure_cursor)?;
        let (busy, busy_hardware) = arrow(&layout.busy_cursor)?;
        let videos = Videos::open(install);
        // The lost screen's clip (E27 M5 T6a), silent on the replay's frozen clock until the
        // caller says otherwise ([`lost_screen`]).
        let lose = videos.read(Part::Lose.file(false)).ok();
        let mut menus = menus;
        menus.lost = lost_screen(lose.as_deref(), bugs, (false, None, false));
        // The won screen's clip 35 (E27 M5 T6b), silent likewise.
        let win = [Part::Win, Part::WinLoop].map(|part| videos.read(part.file(false)).ok());
        menus.won = won_screen(menus.won, &win, false);
        Ok(Self {
            layout,
            batch,
            cursor,
            hardware,
            adventure,
            adventure_hardware,
            busy,
            busy_hardware,
            bugs,
            rim,
            videos,
            lose,
            win,
            menus,
            button,
            chat,
            walkers,
            rules,
            play,
            games,
            servers,
            broken,
        })
    }

    /// The press sample's length in ms (as the harness logs it: its frames at its rate, rounded
    /// up), none without it.
    fn button_ms(&self) -> Option<u32> {
        let pcm = self.button.as_ref()?;
        Some(h3_view::sound::length_ms(pcm.frames() as u64, pcm.rate))
    }

    /// A network game's wait at Begin (E24 M8 T7d; GENRLTXT 534): its box over a creature drawn by
    /// `draw` among [`Drawer::walkers`]; none without one.
    fn wait(&self, draw: u64) -> Option<message::wait::Wait> {
        let count = u64::try_from(self.walkers.len()).ok().filter(|&n| n > 0)?;
        let def = self.walkers.get(usize::try_from(draw % count).ok()?)?;
        let look = &self.layout.message;
        message::wait::layout(
            look,
            self.batch.font(&look.font)?,
            &self.play.launching,
            (def, self.batch.sprite(def)?),
            (menu::BOX_PLAYER, self.bugs),
        )
    }

    /// The start's clips' bytes from the video archives (none for a clip no archive holds: the
    /// sequence ends there, as the original's).
    fn clips(&self, bink_video: bool) -> [Option<Vec<u8>>; 3] {
        Part::ALL.map(|part| self.videos.read(part.file(bink_video)).ok())
    }

    /// The frame of `screen` (a menu or the Multiplayer dialog as `front` is), the cursor at
    /// `pointer` if any and shown: a built screen's background copied whole, its dialog over it,
    /// the rows a redraw left as last shown (the original's profile), the box over them;
    /// another's black.
    fn frame(
        &self,
        screen: Screen,
        pointer: Option<[i32; 2]>,
        front: Option<&Front>,
    ) -> Result<Pixels, String> {
        let mut pixels = Pixels::new(WIDTH, HEIGHT, FORMAT).ok_or("no 800 × 600 screen")?;
        let (mut cursor, mut arrow) = (true, &self.cursor);
        // Play's end (E27 M5 T3b): play's last frame faded, the cursor over it unfaded.
        if let Some(Front::Ending(ending)) = front {
            pixels = ending.frame();
            arrow = self.arrow(ending.arrow());
        } else if let Some(shown) = look::look(&self.layout, screen, front) {
            paint(&mut pixels, &shown, &self.batch, self.bugs)?;
            cursor = shown.cursor;
            arrow = self.arrow(shown.arrow);
        }
        self.draw_arrow(&mut pixels, arrow, pointer.filter(|_| cursor));
        Ok(pixels)
    }

    /// The cursor `arrow` names, to be drawn.
    const fn arrow(&self, arrow: Arrow) -> &Cursor {
        match arrow {
            Arrow::Default => &self.cursor,
            Arrow::Adventure => &self.adventure,
            Arrow::Busy => &self.busy,
        }
    }

    /// `arrow` drawn over `pixels` at `pointer`, if any.
    fn draw_arrow(&self, pixels: &mut Pixels, arrow: &Cursor, pointer: Option<[i32; 2]>) {
        if let Some([x, y]) = pointer {
            // The original's bug: the mouse's x rounded down to even first (0x50CE04, E17
            // design §9.9: fixed, reproduced for the comparisons only, as the battle's).
            let x = match self.bugs {
                Bugs::Original => x & !1,
                Bugs::Fixed => x,
            };
            arrow.draw(pixels, x, y);
        }
    }

    /// The won screen's frame (E27 M5 T6b): its clip's `picture` as shown, the entry's dialog
    /// over it while `won` shows it, the default arrow at `pointer`, if any, once the mouse shows
    /// (the entry's, the fade's).
    fn over_won(
        &self,
        picture: &Pixels,
        won: &Won,
        pointer: Option<[i32; 2]>,
    ) -> Result<Pixels, String> {
        let mut pixels = picture.clone();
        for draw in won.entry_draws(&self.layout.player_palette) {
            h3_ui::paint::draw(&mut pixels, &draw, &self.batch, self.bugs)?;
        }
        self.draw_arrow(&mut pixels, &self.cursor, pointer.filter(|_| won.cursor()));
        Ok(pixels)
    }

    /// The won screen's `ops` from `applied` on carried out on its `picture` (E27 M5 T6b), its
    /// texts ([`Op::Texts`]: `won`'s) drawn over the back buffer.
    fn won_catch_up(
        &self,
        picture: &mut Picture<'_, '_>,
        won: &Won,
        applied: &mut usize,
    ) -> Result<(), String> {
        for op in won.ops().get(*applied..).unwrap_or_default() {
            if *op == Op::Texts {
                for draw in won.texts() {
                    h3_ui::paint::draw(picture.back_mut(), &draw, &self.batch, self.bugs)?;
                }
            } else {
                picture
                    .apply(*op)
                    .map_err(|e| format!("the won screen's {op:?}: {e:?}"))?;
            }
        }
        *applied = won.ops().len();
        Ok(())
    }

    /// The won screen's clip 35, parsed (E27 M5 T6b): a part no archive holds, or not Smacker,
    /// none.
    fn win_clips(&self) -> [Option<h3_smacker::Clip<'_>>; 2] {
        self.win
            .each_ref()
            .map(|b| b.as_deref().and_then(|b| h3_smacker::Clip::parse(b).ok()))
    }

    /// The lost screen's frame (E27 M5 T6a): its clip's `picture` as shown, the default arrow
    /// over it at `pointer`, if any (the end's path, `mouse_set_cursor`(0, 0)).
    fn over_clip(&self, picture: &Pixels, pointer: Option<[i32; 2]>) -> Pixels {
        let mut pixels = picture.clone();
        self.draw_arrow(&mut pixels, &self.cursor, pointer);
        pixels
    }
}

/// `shown` painted over `pixels` (800 × 600) with `batch`'s assets in the profile `bugs`: its
/// background copied whole, its dialog over it, the pieces a redraw left as last shown (the
/// original's profile), the box over them, then the fade's step; no cursor (the shell's screens,
/// and Save's screen over play: E27 M5 T4a).
///
/// # Errors
/// What it draws from does not load.
pub(crate) fn paint(
    pixels: &mut Pixels,
    shown: &look::Look,
    batch: &Batch,
    bugs: Bugs,
) -> Result<(), String> {
    let background = batch
        .picture(&shown.background)
        .ok_or_else(|| format!("{}: not loaded", shown.background))?;
    draw_image(pixels, background, 0, 0);
    for draw in &shown.draws {
        h3_ui::paint::draw(pixels, draw, batch, bugs)?;
    }
    for stale in &shown.stale {
        let mut kept = Pixels::new(WIDTH, HEIGHT, FORMAT).ok_or("no 800 × 600 screen")?;
        draw_image(&mut kept, background, 0, 0);
        for draw in &stale.draws {
            h3_ui::paint::draw(&mut kept, draw, batch, bugs)?;
        }
        for &rect in &stale.rects {
            copy_rect(pixels, &kept, rect);
        }
    }
    for draw in &shown.over {
        h3_ui::paint::draw(pixels, draw, batch, bugs)?;
    }
    // Play's start's fade (E27 M3 T6): the screen drawn, its channels shifted down.
    if shown.shift > 0 {
        let from = pixels.clone();
        clips::faded(&from, pixels, shown.shift);
    }
    Ok(())
}

/// `from`'s pixels inside `rect` (left, top, width, height; clipped to the screen) copied onto
/// `to` (both 800 × 600).
fn copy_rect(to: &mut Pixels, from: &Pixels, [x, y, w, h]: [i32; 4]) {
    let clamp = |v: i32, most: u32| usize::try_from(v.clamp(0, most as i32)).unwrap_or(0);
    let (left, right) = (clamp(x, WIDTH), clamp(x.saturating_add(w), WIDTH));
    let (top, bottom) = (clamp(y, HEIGHT), clamp(y.saturating_add(h), HEIGHT));
    let width = WIDTH as usize;
    let source = from.pixels();
    let target = to.pixels_mut();
    for row in top..bottom {
        let span = row * width + left..row * width + right;
        target[span.clone()].copy_from_slice(&source[span]);
    }
}

/// The objects' class of a map's monster (`class_template_last`'s 0x36 at High Scores' callers).
const MONSTER: u32 = 54;

/// High Scores' defaults (E27 M4 T1a: `CampHigh.txt`'s records, the user's tables), the tables of
/// the scores file `file` (its path and text) when there is one (T1b: `Tables::read`, over the
/// defaults), and
/// the DEF of each creature a score can earn (the rows of both, Reset's OK setting the defaults
/// again, a won game's new row: E27 M5 T6b): the
/// adventure map's last template of the creature (class 54, its subclass the creature) in
/// `objects.txt`'s order, as `game_init` fills the game's map with them (0x505DA0) and
/// `class_template_last` 0x505EA0 finds them (a creature without one shows none).
fn scores_tables(
    look: &ScoresLook,
    lods: &Lods,
    file: Option<(&Path, Option<&str>)>,
) -> Result<(ScoresTables, std::collections::BTreeMap<i32, String>), String> {
    let bytes = lods.lookup("CAMPHIGH.TXT")?;
    let table =
        h3_formats::text::TextTable::parse(&bytes).map_err(|e| format!("CAMPHIGH.TXT: {e:?}"))?;
    // The headers 0 and 12 and the rows 1 to 11 and 13 to 23 (E27 M4 T6, the review's A5).
    let defaults = Tables::defaults(&table.records).ok_or(
        "CAMPHIGH.TXT: fewer than 24 records (the headers 0 and 12, the rows 1 to 11 and 13 to \
         23), or a row without the player, the land, the days and the score",
    )?;
    let tables = file
        .and_then(|(path, text)| Some((path, text?)))
        .map(|(path, text)| Tables::read(text).map_err(|e| format!("{}: {e}", path.display())))
        .transpose()?;
    // Latin-1, one byte a character; the first line the count.
    let objects: String = lods
        .lookup("OBJECTS.TXT")?
        .into_iter()
        .map(char::from)
        .collect();
    let mut last = std::collections::BTreeMap::new();
    for line in objects.lines().skip(1) {
        if let Ok(template) = h3_map::writer::ObjectTemplate::from_objects_txt(line)
            && template.class == MONSTER
        {
            last.insert(template.subclass, template.def);
        }
    }
    // Every creature a score can earn (E27 M5 T6b: a won game's new row shows one no table held
    // at the start), the tables' first.
    let defs = [Some(&defaults), tables.as_ref()]
        .into_iter()
        .flatten()
        .flat_map(|t| {
            Tab::ALL
                .iter()
                .flat_map(move |&tab| t.of(tab).iter().map(move |r| (tab, r.score)))
        })
        .filter_map(|(tab, score)| look.creature(score, tab))
        .chain(look.creatures.iter().map(|&[_, creature]| creature))
        .filter_map(|c| {
            let def = last.get(&u32::try_from(c).ok()?)?;
            Some((c, def.clone()))
        })
        .collect();
    let file = file.map(|(path, _)| path.to_path_buf());
    Ok((
        ScoresTables {
            defaults,
            tables,
            file,
        },
        defs,
    ))
}

/// High Scores' tables as the start reads them (E27 M4 T1b): the defaults, and a scores file's;
/// the window's file, which its error box names (T6; none in the replay, which writes none).
struct ScoresTables {
    defaults: Tables,
    tables: Option<Tables>,
    file: Option<PathBuf>,
}

/// Each creature's picture: its DEF and the frames of its group 0 in `batch` (0 when the batch
/// lacks it).
fn creature_pictures(batch: &Batch, defs: std::collections::BTreeMap<i32, String>) -> Pictures {
    defs.into_iter()
        .map(|(creature, def)| {
            let frames = batch
                .sprite(&def)
                .and_then(|s| s.def.groups.iter().find(|g| g.id == 0))
                .map_or(0, |g| u32::try_from(g.frames.len()).unwrap_or(u32::MAX));
            (creature, scores::Picture { def, frames })
        })
        .collect()
}

/// The menus as they open (T6a, T6b1): the layout's dialogs, Quit's question and the buttons'
/// help laid out in the batch's fonts, their texts the user's tables' (`shell.main-menu.quit`,
/// `shell.main-menu.help.<button>`, `shell.game-type.help.<button>`: Load Game's the same as New
/// Game's), and the stubs' notices (T6b2: `shell.stub.<screen>`, the client's own pack's, style
/// 1), framed in the viewing player's colours; High Scores (E27 M4 T1a) with `scores`' tables and
/// creatures, its headings and Reset's question (T1b) the user's tables' (`shell.high-scores.*`);
/// the load mode's screen over the saves of `games` (none given: none yet, E27 M4 T6).
fn menus(
    layout: &ShellLayout,
    (batch, tables): (&Batch, &h3_view::tables::Tables),
    lods: &Lods,
    (install, maps, games): (&Path, Option<&[String]>, Option<&Path>),
    (scores_tables, pictures): (ScoresTables, Pictures),
    bugs: Bugs,
) -> Result<(Menus, GameRuleset, PlayNotices, crate::saves::Broken), String> {
    let exe = h3_battle_client::text::executable(install)?;
    let catalogue = h3_battle_client::log::catalogue(tables, lods, &exe)?;
    // The game's rules (E27 M3 T3b1: the maps' heroes; T3b2: the hero types' classes).
    let rules = h3_battle_client::maps::rules()?;
    let font = |name: &str| {
        batch
            .font(name)
            .ok_or_else(|| format!("{name}: not loaded"))
    };
    let fonts = (
        font(&layout.message.font)?,
        font(&layout.message.caption_font)?,
    );
    let laid = |key: &str, style| {
        message::layout(
            &layout.message,
            fonts,
            &catalogue.text(key, &Args::new()),
            style,
            None,
            (menu::BOX_PLAYER, bugs),
        )
    };
    let help = MAIN_MENU
        .iter()
        .map(|&(id, name, _)| {
            let key = format!("shell.main-menu.help.{name}");
            (id, laid(&key, Style::Popup))
        })
        .collect();
    let main = Menu::new(
        Kind::Main,
        layout.main_menu.dialog.clone(),
        layout.main_menu.redrawn.clone(),
        Boxes {
            question: Some(laid("shell.main-menu.quit", Style::OkCancel)),
            help,
        },
        PARK,
        bugs,
    );
    let game_help: std::collections::BTreeMap<u16, _> = GAME_TYPE
        .iter()
        .map(|&(choice, name, _)| {
            let key = format!("shell.game-type.help.{name}");
            (choice as u16, laid(&key, Style::Popup))
        })
        .collect();
    let game_type = |game| {
        let look = &layout.game_type;
        Menu::new(
            Kind::GameType(game),
            look.dialog_for(game),
            look.redrawn.clone(),
            Boxes {
                question: None,
                help: game_help.clone(),
            },
            PARK,
            bugs,
        )
    };
    let notices = menu::STUBS
        .iter()
        .map(|&(screen, _, _)| {
            let key = format!("shell.stub.{}", menu::stub_name(screen));
            (screen, laid(&key, Style::Ok))
        })
        .collect();
    // The Multiplayer dialog's and the hot seat's texts (T7).
    let mut hints = std::collections::BTreeMap::new();
    let mut help = std::collections::BTreeMap::new();
    let texted = multiplayer::TEXTED
        .iter()
        .map(|&(id, name)| (id, "multiplayer", name))
        .chain(
            multiplayer::HOT_SEAT_TEXTED
                .iter()
                .map(|&(id, name)| (id, "hot-seat", name)),
        )
        .chain(
            multiplayer::HOST_TEXTED
                .iter()
                .map(|&(id, name)| (id, "multiplayer.host", name)),
        );
    for (id, dialog, name) in texted {
        let hint = catalogue.text(&format!("shell.{dialog}.hint.{name}"), &Args::new());
        hints.insert(id, hint);
        help.insert(
            id,
            laid(&format!("shell.{dialog}.help.{name}"), Style::Popup),
        );
    }
    let text = |key: &str| catalogue.text(key, &Args::new());
    let pair = |a: &str, b: &str| [text(a), text(b)];
    // (The server's address in the client's own words: MCL-Q122 (b).)
    let address = match bugs {
        Bugs::Original => "shell.multiplayer.address",
        Bugs::Fixed => "shell.multiplayer.server",
    };
    let texts = Texts {
        hints,
        help,
        network: laid("shell.stub.network", Style::Ok),
        title: text("shell.hot-seat.title"),
        // Its stage 2's and the Host dialog's (E24 M8 T7c).
        headings: pair(
            "shell.multiplayer.heading.game",
            "shell.multiplayer.heading.host",
        ),
        host_labels: pair(
            "shell.multiplayer.host.label.session",
            "shell.multiplayer.host.label.password",
        ),
        search_labels: pair(
            "shell.multiplayer.search.label.address",
            "shell.multiplayer.search.label.password",
        ),
        session: text("shell.multiplayer.host.session"),
        address: around(&catalogue, address, "address"),
        running: around(&catalogue, "shell.multiplayer.running", "name"),
        failures: multiplayer::Failure::ALL
            .iter()
            .map(|&(failure, name)| {
                let key = format!("shell.multiplayer.failure.{name}");
                (failure, laid(&key, Style::Ok))
            })
            .collect(),
        reasons: multiplayer::Reason::ALL
            .iter()
            .map(|&(reason, name)| {
                let key = format!("shell.multiplayer.reason.{name}");
                (reason, laid(&key, Style::Ok))
            })
            .collect(),
        edit_font: metrics(font(multiplayer::EDIT_FONT)?),
    };
    // The scenario screen's texts (E27 M3 T1a) and the installation's maps.
    let labels = scenario::LABELS
        .iter()
        .map(|&(id, name)| {
            let word = text(&format!("shell.scenario.{name}"));
            let shown = if scenario::COLONED.contains(&id) {
                catalogue.text("shell.scenario.label", &Args::new().text("word", &word))
            } else {
                word
            };
            (id, shown)
        })
        .collect();
    let standard = text("shell.scenario.victory.0");
    let or = text("shell.scenario.or");
    let scenario_texts = scenario::Texts {
        labels,
        unnamed: text("shell.scenario.unnamed"),
        difficulties: ["easy", "normal", "hard", "expert", "impossible"]
            .iter()
            .map(|d| text(&format!("shell.scenario.difficulty.{d}")))
            .collect(),
        ratings: scenario::RATINGS
            .iter()
            .map(|&r| {
                let args = Args::new().number("rating", i64::from(r));
                catalogue.text("shell.scenario.rating", &args)
            })
            .collect(),
        victories: (0..12)
            .map(|k| text(&format!("shell.scenario.victory.{k}")))
            .collect(),
        with_standard: (1..12)
            .map(|k| {
                let goal = text(&format!("shell.scenario.victory.{k}"));
                let args = Args::new()
                    .text("goal", &goal)
                    .text("or", &or)
                    .text("standard", &standard);
                catalogue.text("shell.scenario.with-standard", &args)
            })
            .collect(),
        losses: (0..4)
            .map(|k| text(&format!("shell.scenario.loss.{k}")))
            .collect(),
        help: scenario::HELPED
            .iter()
            .map(|&(id, name)| (id, name))
            // The advanced options' items of every colour (T3c2): one key, eight items.
            .chain(
                scenario::COLOUR_HELPED
                    .iter()
                    .flat_map(|&(id, name)| (0..8u16).map(move |c| (id + c, name))),
            )
            // The random map's tab (T5b).
            .chain(scenario::RANDOM_HELPED.iter().copied())
            // A network game's chat (E24 M8 T7d).
            .chain(scenario::CHAT_HELPED.iter().copied())
            .map(|(id, name)| {
                let key = format!("shell.scenario.help.{name}");
                (id, laid(&key, Style::Popup))
            })
            .collect(),
        // The list's columns (T1b1): "%d/%d" by the players and the humans, the sizes' letters.
        players: (0..9i64)
            .flat_map(|p| (0..9i64).map(move |h| (p, h)))
            .map(|(p, h)| {
                let args = Args::new().number("players", p).number("humans", h);
                catalogue.text("shell.scenario.players", &args)
            })
            .collect(),
        sizes: ["small", "medium", "large", "extra-large"]
            .iter()
            .map(|s| text(&format!("shell.scenario.size.{s}")))
            .collect(),
        // The teams' dialog (T1b2): its title and "Team %d" of 1 to 8.
        teams: Some(scenario::Teams {
            look: layout.scenario.teams.clone(),
            title: text("shell.scenario.teams.title"),
            names: (1..=8i64)
                .map(|k| {
                    let args = Args::new().number("team", k);
                    catalogue.text("shell.scenario.teams.team", &args)
                })
                .collect(),
        }),
        // Begin's message over an empty list (T2b: GENRLTXT 530).
        no_maps: Some(laid("shell.scenario.no-maps", Style::Ok)),
        // Begin's messages over a map (T4b: GENRLTXT 531, 83).
        unplaced: Some(laid("shell.scenario.unplaced", Style::Ok)),
        too_few: Some(laid("shell.scenario.too-few", Style::Ok)),
        // The description's split (T2c): the font's metrics alone.
        description_font: Some(metrics(font(&layout.scenario.description.font)?)),
        // The advanced options (T3a).
        advanced: Some(advanced_texts(
            &layout.scenario.advanced,
            (tables, &rules),
            &catalogue,
        )),
        // A random map's name and description (T5a).
        random: [
            text("shell.scenario.random-name"),
            text("shell.scenario.random-description"),
        ],
        // Begin with a random map chosen (T5b): the client's stub (CLT-Q92).
        random_stub: Some(laid("shell.stub.random-map", Style::Ok)),
        // The load mode (E27 M4 T4b1): its title, the autosave's name, a save's date (its
        // placeholders kept for the screen to fill); T4b2: Delete's question (GENRLTXT 688, the
        // file's name the screen's to fill) and the notice with no saves (686).
        load_title: text("shell.scenario.load-title"),
        autosave: text("shell.scenario.autosave"),
        date: catalogue.text(
            "shell.scenario.date",
            &["month", "day", "year", "hour", "minute"]
                .iter()
                .fold(Args::new(), |args, name| {
                    args.text(name, &format!("{{{{{name}}}}}"))
                }),
        ),
        delete: Some(scenario::Asking {
            layout: layout.message.clone(),
            fonts: [metrics(fonts.0), metrics(fonts.1)],
            text: catalogue.text(
                "shell.scenario.delete",
                &Args::new().text("file", scenario::FILE),
            ),
        }),
        no_saves: Some(laid("shell.scenario.no-saves", Style::Ok)),
        // E27 M4 T5b1: the hot seat's load's Show Saved Games (GENRLTXT 656).
        list_saved: text("shell.scenario.list-saved"),
        // E27 M5 T4a: the save mode's title (ArrayTxt.txt 231) and Save's overwrite question
        // (GENRLTXT 494, the name the screen's to fill).
        save_title: text("shell.scenario.save-title"),
        overwrite: Some(scenario::Asking {
            layout: layout.message.clone(),
            fonts: [metrics(fonts.0), metrics(fonts.1)],
            text: catalogue.text(
                "shell.scenario.overwrite",
                &Args::new().text("file", scenario::FILE),
            ),
        }),
        // E27 M5 T4b: the save's box with no room (GENRLTXT 709).
        no_room: Some(laid("shell.scenario.no-room", Style::Ok)),
        // E24 M8 T7d: a network game's chat, waits and boxes.
        chat: Some(network::setup::chat_texts(
            &layout.scenario.chat,
            &catalogue,
            &|key| laid(key, Style::Ok),
        )),
    };
    // High Scores (E27 M4 T1a), the scores file's error box at a failed write named after the
    // window's file (T6, the review's item 7: `file_error_box`, GENRLTXT 11, style 1; the
    // original's names the file alone, `high_score_file_name`, the client's the path it writes).
    let scores_screen = Scores::new(
        layout.high_scores.clone(),
        scores::Texts {
            rank: text("shell.high-scores.rank"),
            player: text("shell.high-scores.player"),
            land: text("shell.high-scores.land"),
            days: text("shell.high-scores.days"),
            campaign: text("shell.high-scores.campaign"),
            score: text("shell.high-scores.score"),
        },
        scores_tables.defaults.clone(),
        pictures,
        laid("shell.high-scores.reset", Style::OkCancel),
        bugs,
    )
    .with_tables(scores_tables.tables.unwrap_or(scores_tables.defaults));
    let scores_screen = match &scores_tables.file {
        Some(path) => {
            let args = Args::new().text("file", &path.display().to_string());
            scores_screen.with_file_error(message::layout(
                &layout.message,
                fonts,
                &catalogue.text("shell.high-scores.file-error", &args),
                Style::Ok,
                None,
                (menu::BOX_PLAYER, bugs),
            ))
        }
        None => scores_screen,
    };
    // A save the client cannot list (E27 M4 T4b1: GENRLTXT 431, 505).
    let broken = crate::saves::Broken {
        name: text("shell.scenario.broken-name"),
        description: text("shell.scenario.broken"),
    };
    // The load mode's screen (E27 M4 T4b1): the saves of `games` (the replay's; T6, the
    // review's B4: the window's none until its first opening lists them), their dates at the
    // zone's present offset (the window's read again at each opening, the review's B2).
    let offset = h3_sdl::local_offset().unwrap_or(0);
    let saves = games.map_or_else(Vec::new, |games| {
        let own = crate::saves::Which::Own;
        let listing = crate::saves::listing(games, install, &rules, &broken, own);
        tell_unread(&listing.unread);
        listing.entries
    });
    let load = Scenario::new(
        layout.scenario.dialog.clone(),
        (
            layout.scenario.list.clone(),
            layout.scenario.description.clone(),
        ),
        scenario_texts.clone(),
        saves,
        bugs,
    )
    .loading(&layout.scenario.load_begin, offset);
    // Play's notices: the engine's refusal of the begin's setup (T6), a save loaded and a save
    // the load refuses (E27 M4 T4b2).
    let play = PlayNotices {
        launching: text("shell.scenario.network.launching"),
        lost: laid("shell.scenario.network.lost", Style::Ok),
        refused: laid("shell.stub.play-refused", Style::Ok),
        loaded: laid("shell.stub.loaded", Style::Ok),
        load_refused: laid("shell.stub.load-refused", Style::Ok),
        // The dialogs play hosts (E27 M5 T1b, T2b1, T3a): laid out in the viewer's colours as
        // each opens.
        in_play: crate::in_play::Words {
            system: h3_view::shell::system::Texts::new(&catalogue),
            saved: catalogue.text(
                "shell.scenario.saved",
                &Args::new().text("name", crate::in_play::NAME),
            ),
        },
    };
    let menus = Menus {
        main,
        new_game: game_type(Game::New),
        load_game: game_type(Game::Load),
        notices,
        multiplayer: Multiplayer::new(layout.multiplayer_dialogs(), texts, bugs),
        scenario: Scenario::new(
            layout.scenario.dialog.clone(),
            (
                layout.scenario.list.clone(),
                layout.scenario.description.clone(),
            ),
            scenario_texts,
            h3_battle_client::maps::named(
                h3_battle_client::maps::entries(install, &rules),
                maps,
                &rules,
            ),
            bugs,
        )
        .with_random_offers(h3_battle_client::maps::random_offers(&rules)),
        load,
        // High Scores (E27 M4 T1a).
        scores: scores_screen,
        // The credits (E27 M4 T2): Credits.txt's two records, the text's lines counted in its
        // font.
        credits: Credits::laid(
            layout.credits.clone(),
            credits::Texts {
                text: text("shell.credits.text"),
                closing: text("shell.credits.closing"),
            },
            font(&layout.credits.font)?,
            bugs,
        ),
        // The lost screen (E27 M5 T6a): its clip's header set once the videos are open
        // (`Drawer::load`), the sleep and the music the window's (`in_window`).
        lost: Lost::new((None, None), bugs, None, false, menu::Hovers::default()),
        // The won screen (E27 M5 T6b): its clips' headers likewise (`won_screen`).
        won: Won::new(
            layout.won.clone(),
            won_texts(&layout.high_scores, tables, &catalogue),
            [(None, None), (None, None)],
            bugs,
            menu::Hovers::default(),
        ),
    };
    Ok((menus, rules, play, broken))
}

/// The won screen's texts (E27 M5 T6b): its labels and the entry's congratulation (the user's
/// tables', `shell.won.*`), the difficulties' names, each creature's singular name that High
/// Scores' pairs (`look`'s) name by its original id (the asset tables' key), the pairs, and the
/// colours' names (`player-colour.*`, the first letter upper case).
fn won_texts(
    look: &ScoresLook,
    tables: &h3_view::tables::Tables,
    catalogue: &h3_ui::text::Catalogue,
) -> won::Texts {
    let text = |key: &str| catalogue.text(key, &Args::new());
    let creatures = look
        .creatures
        .iter()
        .map(|&[_, id]| id)
        .collect::<std::collections::BTreeSet<i32>>()
        .into_iter()
        .filter_map(|id| {
            let (key, _) = tables
                .creatures
                .iter()
                .find(|(_, c)| i32::from(c.original) == id)?;
            Some((
                id,
                catalogue.text(&format!("creature.{key}"), &Args::new().count(1)),
            ))
        })
        .collect();
    let colours = (0..8)
        .map(|c| {
            let name = catalogue
                .known(&format!("player-colour.{c}"), &Args::new())
                .unwrap_or_default();
            let mut chars = name.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect();
    won::Texts {
        labels: ["days", "base", "difficulty", "total", "rank"]
            .map(|name| text(&format!("shell.won.{name}"))),
        difficulties: ["easy", "normal", "hard", "expert", "impossible"]
            .map(|name| text(&format!("shell.scenario.difficulty.{name}"))),
        entry: text("shell.won.entry"),
        creatures,
        ranks: look.creatures.clone(),
        colours,
    }
}

/// Play's notices in place of the stub's `shell.stub.play` (the client's own words): the
/// engine's refusal of the begin's setup (T6) or play's of the game (E27, "Begin calls play"), a
/// save loaded whose names change its humans (CLT-STUB-13, narrowed at E27 M5 T5a), a save the
/// load refuses (E27 M4 T4b2, *provisional*: the original's load and its messages are M5's).
#[derive(Debug, Clone)]
struct PlayNotices {
    /// The guests' wait at Begin (E24 M8 T7d: GENRLTXT 534), laid out as the wait opens.
    launching: String,
    /// A server's game lost before its play (E24 M8 T7e: GENRLTXT 329).
    lost: MessageBox,
    /// `shell.stub.play-refused`: the setup's refusal, or play's.
    refused: MessageBox,
    /// `shell.stub.loaded`.
    loaded: MessageBox,
    /// `shell.stub.load-refused`.
    load_refused: MessageBox,
    /// The words of the dialogs play hosts (E27 M5 T1b, T2b1, T3a): the system options' (their
    /// questions among them), Save's box once the game is saved (GENRLTXT 351, E27 M5 T4b).
    in_play: crate::in_play::Words,
}

/// The advanced options' texts (E27 M3 T3a): the catalogue's `shell.advanced.*` and, for the
/// towns' popups, each creature's singular name by its original id (the asset tables' key); for a
/// hero's popup (T3b2) each hero type's class's name (its class in `rules`) and specialty's name.
fn advanced_texts(
    look: &scenario::AdvancedLook,
    (tables, rules): (&h3_view::tables::Tables, &GameRuleset),
    catalogue: &h3_ui::text::Catalogue,
) -> scenario::AdvancedTexts {
    let text = |key: &str| catalogue.text(key, &Args::new());
    let ids: std::collections::BTreeSet<u16> = look
        .town_popup
        .creatures
        .iter()
        .flatten()
        .copied()
        .collect();
    let creature_names = ids
        .into_iter()
        .map(|id| {
            let name = tables
                .creatures
                .iter()
                .find(|(_, c)| c.original == id)
                .map(|(key, _)| catalogue.text(&format!("creature.{key}"), &Args::new().count(1)))
                .unwrap_or_default();
            (id, name)
        })
        .collect();
    let resource = |name: &str| {
        [
            text(&format!("shell.advanced.resource.{name}.caption")),
            text(&format!("shell.advanced.resource.{name}.text")),
        ]
    };
    // A faction's resource (design §3.15): wood and ore, crystal (Rampart), gems (Tower), mercury
    // (Inferno, Conflux), sulfur (Dungeon).
    let resources = [
        "wood-ore", "crystal", "gems", "mercury", "wood-ore", "sulfur", "wood-ore", "wood-ore",
        "mercury",
    ]
    .map(resource)
    .to_vec();
    let popup = |bonus: &str, caption: bool, body: bool| {
        let key = |part: &str| format!("shell.advanced.bonus-popup.{bonus}.{part}");
        [
            text(&key("title")),
            if caption {
                text(&key("caption"))
            } else {
                String::new()
            },
            if body {
                text(&key("text"))
            } else {
                String::new()
            },
        ]
    };
    // The hero types by their original ids (E27 M3 T3b1): their names and small portraits, in
    // type order.
    let mut heroes: Vec<(u16, &str, Option<&String>)> = tables
        .heroes
        .iter()
        .map(|(key, h)| (h.original, key.as_str(), h.small_portrait.as_ref()))
        .collect();
    heroes.sort_unstable_by_key(|h| h.0);
    scenario::AdvancedTexts {
        look: look.clone(),
        hero_names: heroes
            .iter()
            .map(|(_, key, _)| catalogue.text(&format!("hero.{key}"), &Args::new()))
            .collect(),
        portraits: heroes
            .iter()
            .map(|(_, _, p)| p.cloned().unwrap_or_default())
            .collect(),
        random_hero: [
            text("shell.advanced.random-hero.title"),
            text("shell.advanced.random-hero.text"),
        ],
        hero_popup: [
            text("shell.advanced.hero-popup.title"),
            text("shell.advanced.hero-popup.specialty"),
        ],
        hero_line: catalogue.text(
            "shell.advanced.hero-popup.name",
            &Args::new()
                .text("name", &String::from(scenario::HERO_NAME))
                .text("class", &String::from(scenario::HERO_CLASS)),
        ),
        // The hero types' classes as the game's rules give them, in type order (the engine's
        // hero type and class numbers are the original's).
        hero_classes: rules
            .core()
            .hero_types()
            .iter()
            .map(|h| text(&format!("hero-class.{}", h.class.index())))
            .collect(),
        specialties: heroes
            .iter()
            .map(|(_, key, _)| text(&format!("hero-specialty.{key}")))
            .collect(),
        kinds: ["both", "human", "computer"].map(|k| text(&format!("shell.advanced.kind.{k}"))),
        computer: text("shell.advanced.computer"),
        handicaps: [0, 1, 2].map(|h| text(&format!("shell.advanced.handicap.{h}"))),
        random: text("shell.advanced.random"),
        none: text("shell.advanced.none"),
        towns: (0..9)
            .map(|t| text(&format!("shell.advanced.town.{t}")))
            .collect(),
        bonuses: ["artifact", "gold", "resource"]
            .iter()
            .map(|b| text(&format!("shell.advanced.bonus.{b}")))
            .collect(),
        durations: (0..11)
            .map(|d| text(&format!("shell.advanced.duration.{d}")))
            .collect(),
        alignment: text("shell.advanced.alignment"),
        creatures: text("shell.advanced.creatures"),
        creature_names,
        random_town: [
            text("shell.advanced.random-town.title"),
            text("shell.advanced.random-town.text"),
        ],
        bonus_popups: [
            popup("artifact", false, true),
            popup("gold", true, true),
            popup("resource", false, false),
            popup("random", false, true),
        ],
        resources,
    }
}

/// The heroes' small portraits the asset tables name (E27 M3 T3b1), in their keys' order.
fn portraits(tables: &h3_view::tables::Tables) -> Vec<String> {
    tables
        .heroes
        .values()
        .filter_map(|h| h.small_portrait.clone())
        .collect()
}

/// The text of `key` before and after its argument `arg`.
fn around(catalogue: &h3_ui::text::Catalogue, key: &str, arg: &str) -> [String; 2] {
    let text = catalogue.text(key, &Args::new().text(arg, "\u{1}"));
    let (before, after) = text.split_once('\u{1}').unwrap_or((&text, ""));
    [before.to_owned(), after.to_owned()]
}

/// A font's metrics alone (its glyphs' pixels dropped): what a split measures.
fn metrics(font: &h3_assets::fnt::Font) -> h3_assets::fnt::Font {
    let mut metrics = font.clone();
    for glyph in &mut metrics.glyphs {
        glyph.pixels = Vec::new();
    }
    metrics
}

/// A start clip parsed.
enum Parsed<'a> {
    Smacker(h3_smacker::Clip<'a>),
    Bink(h3_bink::Clip<'a>),
}

/// The start's clips parsed (none for one missing or not readable as its format: the original
/// ends the sequence at a clip it cannot open).
fn parse_clips(bytes: &[Option<Vec<u8>>; 3]) -> [Option<Parsed<'_>>; 3] {
    let mut parsed = [None, None, None];
    for (slot, bytes) in parsed.iter_mut().zip(bytes) {
        *slot = bytes.as_deref().and_then(|b| {
            h3_smacker::Clip::parse(b)
                .map(Parsed::Smacker)
                .or_else(|_| h3_bink::Clip::parse(b).map(Parsed::Bink))
                .ok()
        });
    }
    parsed
}

/// The lost screen (E27 M5 T6a) over `LOSEGAME.SMK`'s `bytes` (none, or not a Smacker clip: the
/// screen goes to its fade), in the profile `bugs`: with its sound when `sound` (the effects above
/// 0 and a device), asleep `slept` ms on the caller's clock ([`lost::slept`] on the window's; none
/// on the replay's frozen one: until its next reading), waiting for the music when it plays
/// (`music`).
fn lost_screen(
    bytes: Option<&[u8]>,
    bugs: Bugs,
    (sound, slept, music): (bool, Option<u32>, bool),
) -> Lost {
    let clip = bytes
        .and_then(|b| h3_smacker::Clip::parse(b).ok())
        .map(Parsed::Smacker);
    let header = clip.as_ref().map(Parsed::header);
    let rate = clip.as_ref().filter(|_| sound).and_then(Parsed::sound);
    Lost::new((header, rate), bugs, slept, music, menu::Hovers::default())
}

/// The won screen `won` (E27 M5 T6b) over clip 35's parts' `bytes` (`HSANIM.SMK`, `HSLOOP.SMK`;
/// none, or not a Smacker clip: the part does not open), with their sound when `sound` (the
/// effects above 0 and a device).
fn won_screen(won: Won, bytes: &[Option<Vec<u8>>; 2], sound: bool) -> Won {
    let clips = bytes.each_ref().map(|b| {
        let clip = b
            .as_deref()
            .and_then(|b| h3_smacker::Clip::parse(b).ok())
            .map(Parsed::Smacker);
        let header = clip.as_ref().map(Parsed::header);
        let rate = clip.as_ref().filter(|_| sound).and_then(Parsed::sound);
        (header, rate)
    });
    won.with_clips(clips)
}

/// The won screen's picture (E27 M5 T6b) over clip 35's parts `clips` in the profile `bugs`,
/// black; a part its decoder refuses does not open.
fn won_picture<'c, 'a>(
    clips: &'c [Option<h3_smacker::Clip<'a>>; 2],
    bugs: Bugs,
) -> Option<Picture<'c, 'a>> {
    let black = Pixels::new(WIDTH, HEIGHT, FORMAT)?;
    let sources = clips.each_ref().map(|clip| {
        let clip = clip.as_ref()?;
        let decoder = h3_smacker::Decoder::new(clip).ok()?;
        let header = Parsed::Smacker(clip.clone()).header();
        let source = Source::Smacker {
            reader: Box::new(clip.reader()),
            decoder: Box::new(decoder),
        };
        Some((source, header))
    });
    Some(Picture::win(black, sources, bugs))
}

/// The lost screen's picture (E27 M5 T6a) over `clip` (`LOSEGAME.SMK`) in the profile `bugs`,
/// black; none when its decoder refuses it.
fn lost_picture<'c, 'a>(clip: &'c h3_smacker::Clip<'a>, bugs: Bugs) -> Option<Picture<'c, 'a>> {
    let decoder = h3_smacker::Decoder::new(clip).ok()?;
    let header = Parsed::Smacker(clip.clone()).header();
    let black = Pixels::new(WIDTH, HEIGHT, FORMAT)?;
    let source = Source::Smacker {
        reader: Box::new(clip.reader()),
        decoder: Box::new(decoder),
    };
    Some(Picture::lose(black, (source, header), bugs))
}

impl Parsed<'_> {
    /// The clip's sound in bytes a second (E27 M2 T5b1), none without a track: a Smacker clip's
    /// first track present, as `SMACKW32.DLL` counts it (16-bit and stereo doubling the rate);
    /// a Bink clip's first.
    fn sound(&self) -> Option<u32> {
        match self {
            Self::Smacker(clip) => clip
                .tracks
                .iter()
                .find(|t| t.rate != 0 && t.flags & 0x40 != 0)
                .map(|t| {
                    t.rate * (1 + u32::from(t.flags >> 5 & 1)) * (1 + u32::from(t.flags >> 4 & 1))
                }),
            Self::Bink(clip) => clip.tracks.first().map(|t| u32::from(t.rate) * 4),
        }
    }

    const fn format(&self) -> h3_view::clip_sound::Format {
        match self {
            Self::Smacker(_) => h3_view::clip_sound::Format::Smacker,
            Self::Bink(_) => h3_view::clip_sound::Format::Bink,
        }
    }

    /// What the start's timing takes of the header (a Smacker clip's ring frame not counted, as
    /// the handle's +0xC).
    fn header(&self) -> Header {
        match self {
            Self::Smacker(clip) => Header {
                size: [clip.width, clip.height],
                frames: u32::try_from(clip.frames() - usize::from(clip.ring())).unwrap_or(0),
                pace: Pace::Smacker(clips::smack_period(clip.rate)),
            },
            Self::Bink(clip) => Header {
                size: [clip.width, clip.height],
                frames: u32::try_from(clip.frames().len()).unwrap_or(0),
                pace: Pace::Bink {
                    num: clip.rate_num,
                    den: clip.rate_den,
                },
            },
        }
    }
}

/// The start from its clips at 0 ms, and its picture (`bugs` the DLLs' copies or whole frames);
/// with `sound` the clips play with their sound (E27 M2 T5b1).
fn start_of<'c, 'a>(
    parsed: &'c [Option<Parsed<'a>>; 3],
    rim: Option<&'c Pixels>,
    bink_video: bool,
    bugs: Bugs,
    sound: bool,
) -> Result<((Start, Vec<Op>), Picture<'c, 'a>), String> {
    let sounds = parsed
        .each_ref()
        .map(|p| p.as_ref().filter(|_| sound).and_then(Parsed::sound));
    let headers = parsed.each_ref().map(|p| p.as_ref().map(Parsed::header));
    // The residues as the DLL reads them for the comparisons (CLT-Q68).
    let reading = match bugs {
        Bugs::Fixed => h3_bink::Reading::Fixed,
        Bugs::Original => h3_bink::Reading::Original,
    };
    let mut sources = [None, None, None];
    for (slot, p) in sources.iter_mut().zip(parsed) {
        *slot = match p {
            Some(Parsed::Smacker(clip)) => {
                h3_smacker::Decoder::new(clip)
                    .ok()
                    .map(|decoder| Source::Smacker {
                        reader: Box::new(clip.reader()),
                        decoder: Box::new(decoder),
                    })
            }
            Some(Parsed::Bink(clip)) => h3_bink::Decoder::new(clip)
                .ok()
                .map(|decoder| decoder.reading(reading))
                .map(|decoder| Source::Bink {
                    clip,
                    decoder: Box::new(decoder),
                    next: 0,
                }),
            None => None,
        }
        .zip(p.as_ref().map(Parsed::header));
    }
    // A clip whose decoder refuses it does not open.
    let headers = {
        let mut h = headers;
        for (header, source) in h.iter_mut().zip(&sources) {
            if source.is_none() {
                *header = None;
            }
        }
        h
    };
    let black = Pixels::new(WIDTH, HEIGHT, FORMAT).ok_or("no 800 × 600 screen")?;
    let picture = Picture::new(black, sources, rim, bink_video, bugs);
    let mut ops = Vec::new();
    let start = Start::with_sound(headers, sounds, bink_video, bugs, 0, &mut ops);
    Ok(((start, ops), picture))
}

/// Carries out the ops `picture` has not yet.
fn catch_up(picture: &mut Picture<'_, '_>, ops: &[Op], applied: &mut usize) -> Result<(), String> {
    for op in ops.get(*applied..).unwrap_or_default() {
        picture
            .apply(*op)
            .map_err(|e| format!("the start's {op:?}: {e:?}"))?;
    }
    *applied = ops.len();
    Ok(())
}

/// The frame's pixels as the harness's dumps hold them: 5-6-5, little-endian, row by row.
fn raw(pixels: &Pixels) -> Vec<u8> {
    pixels
        .pixels()
        .iter()
        .flat_map(|p| p.to_le_bytes())
        .collect()
}

/// Why the replay stopped, a line of `replay.txt`.
fn stopped(k: usize, stop: &Stop) -> String {
    match stop {
        Stop::Harness(verb) => format!("stop {k} harness {verb}"),
        Stop::NoButton(name) => format!("stop {k} no-button {name}"),
        Stop::Unknown(name) => format!("stop {k} unknown {name}"),
        Stop::NotBuilt(screen) => {
            format!(
                "stop {k} not-built {} ({})",
                text::name(*screen),
                screen.task()
            )
        }
        // The network modes' notice (CLT-STUB-6), Begin's with a random map chosen (E27 M3 T5b:
        // the original generates it; CLT-Q92, decision 13), or play's after a load whose names
        // change its humans (CLT-STUB-13's notice, narrowed at E27 M5 T5a).
        Stop::Stub(screen) => {
            let why = match screen {
                Screen::Scenario(..) => "a random map: CLT-Q92, no generator",
                Screen::Play { .. } => "CLT-STUB-13: a load's humans changed",
                _ => "CLT-STUB-6, E28",
            };
            format!(
                "stop {k} stub {} (the client's notice: {why})",
                text::name(*screen)
            )
        }
        Stop::Play => format!("stop {k} play (no game begun or loaded)"),
        Stop::NotShown { screens, screen } => {
            format!(
                "stop {k} not-shown {} on {}",
                screens.join("|"),
                text::name(*screen)
            )
        }
    }
}

/// A recipe's steps into frames (T4).
fn replay_steps(options: &Options, drawer: &Drawer) -> Result<(), String> {
    let Mode::Replay {
        steps,
        frames,
        pointer,
        input_step,
        backgrounds,
        ..
    } = &options.mode
    else {
        return Err("not a replay".into());
    };
    let text = fs::read_to_string(steps).map_err(|e| format!("{}: {e}", steps.display()))?;
    // Each step with its text (E27 M5 T1c1: play reads a poke's address and bytes).
    let parsed = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| replay::parse(l).map(|step| (step, l.to_owned())))
        .collect::<Result<Vec<_>, _>>()?;
    writes::create_dir_all(frames).map_err(|e| format!("{}: {e}", frames.display()))?;
    let write = |path: &Path, bytes: &[u8]| {
        writes::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
    };
    let mut listing = Vec::new();
    let mut last: Option<Vec<u16>> = None;
    let bytes = if options.intro && options.online.is_none() {
        drawer.clips(options.bink_video)
    } else {
        [None, None, None]
    };
    let clips = parse_clips(&bytes);
    let sound = options.effects.unwrap_or(0) > 0;
    let (start, mut picture) = start_of(
        &clips,
        drawer.rim.as_ref(),
        options.bink_video,
        drawer.bugs,
        sound,
    )?;
    let mut applied = 0;
    let shell = Shell::new(options.intro);
    // The lost screen (E27 M5 T6a): with the clips' sound when the effects are on; its sleep no
    // time on the frozen clock, no music to wait for. Its picture made as it opens.
    let mut menus = drawer.menus.clone();
    menus.lost = lost_screen(drawer.lose.as_deref(), drawer.bugs, (sound, None, false));
    let lose = drawer
        .lose
        .as_deref()
        .and_then(|b| h3_smacker::Clip::parse(b).ok());
    let mut lost: (Option<Picture<'_, '_>>, usize) = (None, 0);
    // The won screen (E27 M5 T6b): with the clips' sound when the effects are on; its picture
    // made as it opens.
    menus.won = won_screen(menus.won, &drawer.win, sound);
    let win = drawer.win_clips();
    let mut won: (Option<Picture<'_, '_>>, usize) = (None, 0);
    // The last frame drawn (the lost screen asleep shows it).
    let mut shown: Option<Pixels> = None;
    let mut lost_heard: (usize, Vec<String>) = (0, Vec::new());
    let mut r = Replay::new(shell, *pointer, *input_step, Some(start), &menus)
        .with_backgrounds(backgrounds);
    if sound && let Some(ms) = drawer.button_ms() {
        r = r.with_sound(ms);
    }
    let mut k = 0;
    // A restart's setup (E27 M5 T3b): the next play's, played at its loading screen's black.
    let mut restart: Option<(Box<h3_game::GameSetup>, u64)> = None;
    // The settings the last play left (E27 M5 T7, A6), the next play's.
    let mut settings: Option<h3_view::shell::system::Settings> = None;
    while let Some((step, _)) = parsed.get(k) {
        let mut take = |r: &Replay, t: Take<'_>| -> Result<(), String> {
            catch_up(&mut picture, r.ops(), &mut applied)?;
            let pixels = if r.screen() == Screen::Start {
                picture.screen().clone()
            } else if let (Some(Front::Lost(l)), Some(before)) = (r.front(), shown.as_ref())
                && l.shows_before()
            {
                // The lost screen asleep on the frozen clock (E27 M5 T6a): the screen before it.
                before.clone()
            } else if let (Some(Front::Lost(l)), Some(clip)) = (r.front(), lose.as_ref()) {
                // The lost screen (E27 M5 T6a): its clip's picture, made anew as a screen opens.
                if lost.0.is_none() || l.ops().len() < lost.1 {
                    lost = (lost_picture(clip, drawer.bugs), 0);
                }
                match lost.0.as_mut() {
                    Some(p) => {
                        catch_up(p, l.ops(), &mut lost.1)?;
                        drawer.over_clip(p.screen(), Some(r.pointer()))
                    }
                    None => drawer.frame(r.screen(), Some(r.pointer()), r.front())?,
                }
            } else if let Some(Front::Won(w)) = r.front() {
                // The won screen (E27 M5 T6b): its clip's picture and texts, made anew as a
                // screen opens; the entry over it.
                if won.0.is_none() || w.ops().len() < won.1 {
                    won = (won_picture(&win, drawer.bugs), 0);
                }
                match won.0.as_mut() {
                    Some(p) => {
                        drawer.won_catch_up(p, w, &mut won.1)?;
                        drawer.over_won(p.screen(), w, Some(r.pointer()))?
                    }
                    None => drawer.frame(r.screen(), Some(r.pointer()), r.front())?,
                }
            } else {
                drawer.frame(r.screen(), Some(r.pointer()), r.front())?
            };
            shown = Some(pixels.clone());
            match t {
                Take::Shot(name) => {
                    write(&frames.join(format!("{name}.565")), &raw(&pixels))?;
                    listing.push(format!("shot {name} t{}", r.time()));
                }
                Take::Clip { name, first } => {
                    if first || last.as_deref() != Some(pixels.pixels()) {
                        let dir = frames.join(name);
                        writes::create_dir_all(&dir)
                            .map_err(|e| format!("{}: {e}", dir.display()))?;
                        write(&dir.join(format!("t{}.565", r.time())), &raw(&pixels))?;
                        listing.push(format!("clip {name} t{}", r.time()));
                        last = Some(pixels.pixels().to_vec());
                    }
                }
            }
            Ok(())
        };
        let stop = r.play(step, &mut take)?;
        // The load mode's Delete (E27 M5 T7, B6): its OK deletes the file from the run's folder,
        // as the window's (a failure told on standard error).
        if let Some(file) = r.take_deleted()
            && let Err(e) = crate::saves::delete(&drawer.games, &file)
        {
            say!("shell: delete: {e}");
        }
        // The lost screen's sound (E27 M5 T6a), the won screen's (T6b), listed as the start's
        // below.
        let heard = match r.front() {
            Some(Front::Lost(l)) => Some((l.ops(), l.op_times())),
            Some(Front::Won(w)) => Some((w.ops(), w.op_times())),
            _ => None,
        };
        if let Some((ops, times)) = heard {
            if ops.len() < lost_heard.0 {
                lost_heard.0 = 0;
            }
            let effects = options.effects.unwrap_or(0);
            let volume = h3_view::clip_sound::volume(
                h3_view::clip_sound::Format::Smacker,
                effects,
                drawer.bugs,
            );
            for (op, t) in ops.iter().zip(times).skip(lost_heard.0) {
                match op {
                    Op::Sound(part) => {
                        let file = part.file(false);
                        lost_heard.1.push(format!("sound {file} t{t} v{volume}"));
                    }
                    Op::Quiet(part) => {
                        lost_heard
                            .1
                            .push(format!("quiet {} t{t}", part.file(false)));
                    }
                    Op::Closed(part) => {
                        lost_heard
                            .1
                            .push(format!("closed {} t{t}", part.file(false)));
                    }
                    _ => {}
                }
            }
            lost_heard.0 = ops.len();
        }
        match stop {
            // Play (E27 M5 T1c1): the game begun played on from here in play's headless loop;
            // its end by a request the shell's again (E27 M5 T3a), the steps after it here.
            Some(Stop::Play) => {
                let played = replayed_play(
                    options,
                    drawer,
                    &r,
                    (&parsed, k),
                    (restart.take(), settings),
                )?;
                settings = played.settings.or(settings);
                if let Some(saves) = played.saves {
                    r.list_saves(saves);
                }
                listing.extend(played.lines);
                // The kept save Save left (E27 M5 T4b), the load mode's again.
                if let Some(kept) = &played.kept {
                    r.keep_save(kept);
                }
                let Some(resume) = played.resume else {
                    break;
                };
                // Play's end (E27 M5 T3b): its last frame faded out, a restart's setup kept for
                // the next play (a new seed each).
                let seed = played.seed.wrapping_add(1);
                restart = resume.restart.map(|setup| (setup, seed));
                let picture = narrowed(&resume.frame)?;
                // A victory's end facts (E27 M5 T6b): the won screen's score, name and land.
                if let Some(victory) = played.victory {
                    r.won_by(victory);
                }
                r.play_ended(
                    resume.end,
                    (picture, drawer.bugs),
                    [resume.at, resume.time],
                    resume.pointer,
                );
                k = resume.next;
                continue;
            }
            Some(stop) => {
                listing.push(stopped(k, &stop));
                break;
            }
            None => {}
        }
        k += 1;
    }
    // The clips' sound (E27 M2 T5b1): when each started, at what volume (T5b2: 0 to 127, the
    // index of `SMACKW32.DLL`'s table or Miles' volume), and when it stopped: a skip (`quiet`) or
    // the close after its last frame (`closed`), as the original's (`h3shell.py`'s voices).
    let effects = options.effects.unwrap_or(0);
    for (op, t) in r.ops().iter().zip(r.op_times()) {
        let line = match *op {
            Op::Sound(part) => {
                let volume = clips[part as usize].as_ref().map_or(0, |clip| {
                    h3_view::clip_sound::volume(clip.format(), effects, drawer.bugs)
                });
                format!("sound {} t{t} v{volume}", part.file(options.bink_video))
            }
            Op::Quiet(part) => format!("quiet {} t{t}", part.file(options.bink_video)),
            Op::Closed(part) => format!("closed {} t{t}", part.file(options.bink_video)),
            _ => continue,
        };
        listing.push(line);
    }
    listing.extend(lost_heard.1);
    // The press samples (T6a), as the harness logs the original's.
    for p in r.samples() {
        listing.push(format!(
            "sample {BUTTON} t{} ch{} {}ms x1",
            p.time, p.channel, p.length
        ));
    }
    let listing: String = listing.iter().map(|l| format!("{l}\n")).collect();
    print!("{listing}");
    write(&frames.join("replay.txt"), listing.as_bytes())
}

/// A replay's play (E27 M5 T1c1, decision 87; `crate::replay_play`): the game `r` begun, set up
/// as Begin sets it up and played with [`crate::replay_play::REPLAY_SEED`] (or the save `r`
/// loaded, restored with its own seed: E27 M5 T5a) in play's headless loop from the step `first`
/// of `steps` on, at `r`'s clock and pointer, the shell's dialogs lent (their settings the
/// settings file's, a recipe's registry: E27 M5 T2b1; no audio device), the shots and clips
/// written into the replay's frames. The listing's lines (the setup's or the save's refusal, a
/// load whose names change its humans: a `stop` line) and where the shell's replay goes on after
/// play's end by a request (E27 M5 T3a).
///
/// # Errors
/// The probes file or the settings file does not read.
fn replayed_play(
    options: &Options,
    drawer: &Drawer,
    r: &Replay,
    (steps, first): (&[(replay::Step, String)], usize),
    (restart, carried): (
        Option<(Box<h3_game::GameSetup>, u64)>,
        Option<h3_view::shell::system::Settings>,
    ),
) -> Result<crate::replay_play::Played, String> {
    let Mode::Replay {
        frames,
        input_step,
        probes,
        ..
    } = &options.mode
    else {
        return Err("not a replay".into());
    };
    let probes = probes
        .as_deref()
        .map(crate::replay_play::Probes::read)
        .transpose()?;
    let seed = restart
        .as_ref()
        .map_or(crate::replay_play::REPLAY_SEED, |&(_, seed)| seed);
    let stop = |line: String| crate::replay_play::Played {
        lines: vec![line],
        resume: None,
        seed,
        kept: None,
        victory: None,
        settings: None,
        saves: None,
    };
    let at = (options.install.as_path(), &drawer.rules);
    let (shell_game, game) = if let Some(begun) = r.begun() {
        let shell_game = match begun_game(begun, at, &mut || {}) {
            // A restart's (E27 M5 T3b): the setup play handed back, the next seed. Nobody at the
            // other colours (E24 L2): a replay shows the humans' screens alone.
            Ok(mut game) => {
                game.computers = h3_map_client::computers::Computers::nobody();
                if let Some((setup, _)) = restart {
                    game.setup = *setup;
                }
                game
            }
            Err(e) => return Ok(stop(format!("stop {first} play the setup refused: {e}"))),
        };
        let game = shell_game.for_play(&options.install, seed);
        (shell_game, game)
    } else if let Some(load) = r.loaded() {
        // A save loaded (E27 M5 T5a, decision 82): read from the run's saves' folder and loaded
        // by the engine, played restored when the load keeps its humans (its seed the save's),
        // else the client's notice (`CLT-STUB-13`, narrowed); a restart's begins it again from
        // the setup play handed back, under the load's names, the next seed.
        let loaded = match loaded_game(&drawer.games.join(&load.file), at, &mut || {}) {
            Ok(loaded) => loaded,
            Err(e) => return Ok(stop(format!("stop {first} play the save refused: {e}"))),
        };
        let humans = loaded.humans(load.seated.clone());
        let Some(mut restored) = loaded.played_as(&options.install, humans.as_ref()) else {
            return Ok(stop(stopped(first, &Stop::Stub(r.screen()))));
        };
        let mut shell_game = loaded.game;
        // Nobody at the other colours, as a begun one's above.
        restored.computers = h3_map_client::computers::Computers::nobody();
        shell_game.computers = restored.computers.clone();
        shell_game.names.clone_from(&restored.names);
        let game = match restart {
            Some((setup, _)) => {
                shell_game.setup = *setup;
                shell_game.for_play(&options.install, seed)
            }
            None => restored,
        };
        (shell_game, game)
    } else {
        return Ok(stop(stopped(first, &Stop::Play)));
    };
    // The graphics and the sound options the default's whatever the settings file says (E27 M5 T7,
    // decision 116: the original's look and its waits, the comparisons').
    let folders = h3_map_client::play::Folders {
        bugs: drawer.bugs,
        ..h3_map_client::play::Folders::new(options.install.clone())
    };
    let keys = Keys::original();
    // The harness's settings file never written (the replay's dialogs the host's); read at the
    // first play, the last play's settings at the next (E27 M5 T7, A6).
    let settings = replay_settings(options, carried)?;
    let mut dialogs = crate::in_play::InPlay::new(
        (
            &drawer.layout.message,
            &drawer.batch,
            &drawer.layout.player_palette,
        ),
        (&drawer.layout.system_options, &drawer.play.in_play),
        (&keys, drawer.bugs, false),
        settings,
        None,
    )
    // Save's screen (E27 M5 T4a): the saves' folder (the run's `--games`) read again at each
    // opening, at the times the recipe's `games-time` gave (the replay's load mode's at play's
    // start, then those in play: T4b), the recipe's next background draws, the replay's kept save;
    // the begin's bonuses and handicaps with each save.
    .with_saves(crate::in_play::Saves {
        layout: &drawer.layout,
        screen: &drawer.menus.scenario,
        folder: crate::in_play::Folder {
            games: &drawer.games,
            servers: &drawer.servers,
            install: &options.install,
            rules: &drawer.rules,
            broken: &drawer.broken,
        },
        times: Some(Rc::new(RefCell::new(crate::in_play::Times::of(r.saves())))),
        backgrounds: Some(r.backgrounds().into()),
        offset: h3_sdl::local_offset().unwrap_or(0),
        table: (shell_game.bonuses, shell_game.handicaps),
        kept: String::from(r.kept_save()),
        automatic: None,
        confirmed: None,
    });
    let start = crate::replay_play::Start {
        time: r.time(),
        pointer: r.pointer(),
        input_step: *input_step,
        going_on: r.crossing(),
    };
    let played = crate::replay_play::played(
        (&game, &drawer.rules, &folders),
        &mut dialogs,
        (steps, first),
        start,
        probes,
        frames,
    );
    // A victory's end facts (E27 M5 T6b): the won screen's score, the screen player's name and
    // the land the game played.
    let victory = played.resume.as_ref().and_then(|r| r.won).map(|facts| {
        let score = (facts.days, facts.base, facts.total, facts.difficulty);
        victory(&game, score, None, &drawer.menus.won)
    });
    // The run's saves' folder listed again (E27 M5 T7, B6: Save in play may have written one),
    // with the times the recipe gave (the load mode's at play's start, then play's `games-time`).
    let listing = drawer.saves(&options.install);
    tell_unread(&listing.unread);
    let mut saves = listing.entries;
    if let Some(times) = dialogs.times() {
        times.borrow().apply(&mut saves);
    }
    // The game's own seed (E27 M5 T7, B5): a load's the save's, so its restart plays the save's
    // seed + 1.
    Ok(crate::replay_play::Played {
        seed: game.seed,
        kept: dialogs.kept().map(String::from),
        victory,
        saves: Some(saves),
        ..played
    })
}

/// The settings a replay's play opens with (E27 M5 T7, A6; *provisional*, the agent's helper):
/// the last play's as its dialogs and
/// pokes left them (`carried`: the original's settings and the window's outlive a play), else the
/// harness's settings file's.
///
/// # Errors
/// The settings file does not read.
fn replay_settings(
    options: &Options,
    carried: Option<h3_view::shell::system::Settings>,
) -> Result<h3_view::shell::system::Settings, String> {
    carried.map_or_else(|| options.settings().map(|(s, _)| s), Ok)
}

/// The won screen's victory (E27 M5 T6b; design §5.5, §5.6) of `game` played to its end, its
/// `score`'s days, base, total and difficulty: the land the map's name (empty when its file does
/// not read), the name the screen player's (`colour`; none: the first named colour, else the
/// setup's first human) as the entry opens with it (`Won::entry_name`, E27 M5 T7, C7: a hot
/// seat's name, its first letter upper case; a single scenario's empty in the original's
/// profile, its colour's name in the client's).
fn victory(
    game: &h3_map_client::play::Game,
    (days, base, total, difficulty): (i32, i32, i32, u8),
    colour: Option<u8>,
    won: &Won,
) -> Victory {
    let first_human = (game.setup.players.iter())
        .find(|p| p.human)
        .map(|p| p.colour);
    let name = won.entry_name(&game.names, colour, first_human);
    let land = crate::begin::read(&game.map)
        .map(|map| h3_ui::text::decode_1252(map.header.name.as_bytes()))
        .unwrap_or_default();
    Victory {
        days,
        base,
        total,
        difficulty,
        name,
        land,
    }
}

/// A window's frame (`0x00RRGGBB`, 800 × 600) as the shell's pixels (E27 M5 T3b: play's last
/// frame, widened from the game's 5-6-5, so narrowed back whole).
///
/// # Errors
/// A frame of another size.
fn narrowed(xrgb: &[u32]) -> Result<Pixels, String> {
    let mut pixels = Pixels::new(WIDTH, HEIGHT, FORMAT).ok_or("no 800 × 600 screen")?;
    if xrgb.len() != pixels.pixels().len() {
        return Err(format!(
            "play's last frame: {} pixels, not 800 × 600",
            xrgb.len()
        ));
    }
    let narrow = crate::replay_play::narrow(xrgb);
    pixels.pixels_mut().copy_from_slice(&narrow);
    Ok(pixels)
}

/// The shell in a window (T4): the built screens drawn, the words from standard input; the
/// start's clips on the window's clock (T5a), a key or a left press skipping them.
fn in_window(
    options: &Options,
    scale: Option<u32>,
    drawer: &Drawer,
    scores: &Path,
) -> Result<(), String> {
    let mut shell = if options.online.is_some() {
        Shell::playing()
    } else {
        Shell::new(options.intro)
    };
    // The menus as they open, the scenario screen's kept map carried from one to the next.
    let mut menus = drawer.menus.clone();
    let bytes = if options.intro {
        drawer.clips(options.bink_video)
    } else {
        [None, None, None]
    };
    let clips = parse_clips(&bytes);
    // The system options' settings handed to play and read back (E27 M5 T1b), the settings
    // file's (T2b1), written there as the dialog closes after a change.
    let (mut settings, settings_file) = options.settings()?;
    // The Multiplayer dialog's stage 2 against a server (E24 M8 T7c), and the game in setup it
    // enters for its scenario screen (T7d).
    let server = network::configured(options.server.as_deref(), settings_file.as_deref())?;
    // The servers' keys by address, the seats kept beside them (`leaving::Seats`): the player's.
    let pins = folder::file(folder::PINS)?;
    let mut network = Network::new(server, &pins);
    // The player's name as the settings file keeps it (E24 M8 T7e).
    let named = network::name::kept(settings_file.as_deref());
    menus.multiplayer = menus.multiplayer.with_name(&named);
    // The sound (E27 M2 T5b1): the clips and the presses' samples with the effects above 0 and
    // a device, else silent (the game opens no track without a driver, and its Smacker clips
    // keep their clock); the menus' music (T6a) at the music setting. Both the settings file's
    // (E27 M5 T7, C3: `--effects` over its effects), and after play the settings play left
    // ([`shell_sound`]); the device whatever they are (E24 M8, design-m8 §8.53).
    let (mut effects, mut music_volume, music_on) = shell_sound(&settings, options.effects);
    let mut host = match HostSound::open(drawer.bugs) {
        Ok(host) => Some(host),
        Err(e) => {
            say!("shell: no sound ({e})");
            None
        }
    };
    // The start's clips heard: the effects above 0 and the device.
    let effects_heard = effects > 0 && host.is_some();
    // The track heard, as last told.
    let mut playing: Option<String> = None;
    // Each clip's track decoded beside the window (H3Intro's takes seconds), taken at its start.
    let mut samples = [0, 1, 2].map(|k| {
        let format = clips[k].as_ref()?.format();
        let bytes = bytes[k].clone()?;
        effects_heard.then_some(())?;
        thread::Builder::new()
            .name("h3-client shell's clip sound".to_owned())
            .spawn(move || {
                let samples = match format {
                    h3_view::clip_sound::Format::Smacker => {
                        h3_view::clip_sound::ClipSound::smacker(&bytes)
                            .ok()
                            .and_then(|tracks| tracks.into_iter().next())
                    }
                    h3_view::clip_sound::Format::Bink => {
                        h3_view::clip_sound::ClipSound::bink(&bytes).ok().flatten()
                    }
                };
                samples.map(|s| (s, format))
            })
            .ok()
    });
    let mut streams: [Option<usize>; 3] = [None; 3];
    // The menus' music decoded beside the window (T6a), added once decoded (the music waits for
    // it); the presses' samples on streams of their own, each removed once played.
    let install = options.install.clone();
    let mut music = host.as_ref().and_then(|_| {
        thread::Builder::new()
            .name("h3-client shell's music".to_owned())
            .spawn(move || h3_battle_client::audio::mp3(&install, "MAINMENU", &mut Vec::new()))
            .ok()
    });
    // The lost screen (E27 M5 T6a): its sleep on the window's clock ([`lost::slept`]), its clip with its
    // sound when the effects are heard, `UltimateLose` decoded beside the window and waited for
    // after a clip that ran to its end; the clip's picture made as the screen opens.
    menus.lost = lost_screen(
        drawer.lose.as_deref(),
        drawer.bugs,
        (
            effects_heard,
            Some(lost::slept(drawer.bugs)),
            host.is_some() && music_on,
        ),
    );
    let lose = drawer
        .lose
        .as_deref()
        .and_then(|b| h3_smacker::Clip::parse(b).ok());
    let mut lost_shown: (Option<Picture<'_, '_>>, usize) = (None, 0);
    let mut lost_heard = 0;
    let mut lose_sample = drawer
        .lose
        .clone()
        .filter(|_| host.is_some())
        .and_then(|bytes| {
            thread::Builder::new()
                .name("h3-client shell's lost clip sound".to_owned())
                .spawn(move || {
                    h3_view::clip_sound::ClipSound::smacker(&bytes)
                        .ok()
                        .and_then(|tracks| tracks.into_iter().next())
                })
                .ok()
        });
    let mut lose_sound: Option<h3_view::clip_sound::ClipSound> = None;
    let mut lose_stream: Option<usize> = None;
    let install = options.install.clone();
    let mut lose_music = host.as_ref().and_then(|_| {
        thread::Builder::new()
            .name("h3-client shell's lost music".to_owned())
            .spawn(move || h3_battle_client::audio::mp3(&install, "UltimateLose", &mut Vec::new()))
            .ok()
    });
    // The won screen (E27 M5 T6b): clip 35 with its parts' sound when the effects are heard,
    // "Win Scenario" decoded beside the window; the clip's picture made as the screen opens.
    menus.won = won_screen(menus.won, &drawer.win, effects_heard);
    let clip_35 = drawer.win_clips();
    let mut won_shown: (Option<Picture<'_, '_>>, usize) = (None, 0);
    let mut won_heard = 0;
    let mut win_samples = drawer.win.clone().map(|bytes| {
        bytes.filter(|_| host.is_some()).and_then(|bytes| {
            thread::Builder::new()
                .name("h3-client shell's won clip sound".to_owned())
                .spawn(move || {
                    h3_view::clip_sound::ClipSound::smacker(&bytes)
                        .ok()
                        .and_then(|tracks| tracks.into_iter().next())
                })
                .ok()
        })
    });
    let mut win_sounds: [Option<h3_view::clip_sound::ClipSound>; 2] = [None, None];
    let mut win_streams: [Option<usize>; 2] = [None, None];
    let install = options.install.clone();
    let mut win_music = host.as_ref().and_then(|_| {
        thread::Builder::new()
            .name("h3-client shell's won music".to_owned())
            .spawn(move || h3_battle_client::audio::mp3(&install, WIN_MUSIC, &mut Vec::new()))
            .ok()
    });
    let mut presses: Vec<usize> = Vec::new();
    // The game in setup a network game's scenario screen shows (E24 M8 T7d), and the stream of its
    // chat's last sample.
    let mut room: Option<Room> = None;
    let mut chat_stream: Option<usize> = None;
    // A server's game on its way into play (E24 M8 T7e): the host's scenario screen behind the
    // loading screen while its file goes up, then the seat, or the seat `--online` names.
    let mut behind: Option<Front> = None;
    let mut launched: Option<Launch> = match &options.online {
        Some(connect) => Some(Launch::dialing((**connect).clone())?),
        None => None,
    };
    // The pieces of the loading screen's bar the host's file gave it so far.
    let mut given = 0;
    // The user's key file over the defaults, every key one the adapter knows (M2's review of
    // E27: the battle window's `load_keys`, the shell's `[shell]` table).
    let (keys, keys_from) =
        h3_battle_client::window::load_keys::<Command>(options.keys.as_deref())?;
    say!("shell: keys: {keys_from}");
    // What takes the inputs on the screen, opened as its screen shows (`on`: the screen it was
    // opened for; `previous`: what took them before, the Multiplayer dialog's menu).
    let mut front: Option<Front> = None;
    let mut previous: Option<Front> = None;
    let ((mut start, mut ops), mut picture) = start_of(
        &clips,
        drawer.rim.as_ref(),
        options.bink_video,
        drawer.bugs,
        effects_heard,
    )?;
    let mut applied = 0;
    let mut heard = 0;
    if start.ended() {
        let _ = shell.end(Ended::Start);
    }
    let mut on: Option<Screen> = None;
    println!("{}", text::describe(shell.screen()));
    let (sender, words) = mpsc::channel();
    // Standard input's reader, beside the window's loop (as the connection's I/O thread, `net`).
    thread::Builder::new()
        .name("h3-client shell's words".to_owned())
        .spawn(move || {
            for line in io::stdin().lock().lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        })
        .map_err(|e| format!("the words' thread: {e}"))?;
    let mut win = Window::open(&Config {
        title: h3_battle_client::version::TITLE.to_owned(),
        width: WIDTH,
        height: HEIGHT,
        scale,
        vsync: true,
        fullscreen: false,
    })?;
    let drawn = win.set_cursor(Some(drawer.hardware.clone())).is_err();
    // The start's clock: the window's, from its opening (the start read at 0 ms there).
    let began = win.ticks_ns();
    let now = |win: &Window| {
        u32::try_from(win.ticks_ns().saturating_sub(began) / 1_000_000).unwrap_or(u32::MAX)
    };
    let (mut pointer, mut dirty, mut cursor_hidden) = (None, true, false);
    let mut cursor_arrow = Arrow::Default;
    // The cursor to set again whatever was set last (play set its own: E27, "Begin calls play").
    let mut cursor_stale = false;
    // The inputs given during the start's last fade, the main menu's first (CLT-Q130 (a)).
    let mut kept: Vec<Given> = Vec::new();
    // The begin's choices (T6) until play's start, and the game it began until play takes it at
    // the loading screen's black (E27, "Begin calls play"; a restart's, kept again).
    let mut begun: Option<Begun> = None;
    let mut game: Option<crate::begin::Game> = None;
    // A loaded game as play restores it (E27 M5 T5a, decision 82: its commands played again),
    // beside `game` (the loaded game's begin: its table for Save, its setup for a restart).
    let mut restored: Option<h3_map_client::play::Game> = None;
    // The save the load mode's Load named (E27 M4 T4b2) and the hot seat's load's names by colour
    // (E27 M4 T5b1, CLT-Q160 (a)). A load whose names change the save's humans keeps its game
    // and who is human after the load (E27 M4 T6: the hot seat's names, or a single load's
    // current player alone, CLT-Q170 (a)) under the client's notice (`CLT-STUB-13`, narrowed:
    // the engine's step that sets them).
    let mut to_load: Option<PathBuf> = None;
    let mut loaded: Option<(crate::save::Loaded, Option<crate::save::Humans>)> = None;
    let mut seated: Option<[Option<String>; 8]> = None;
    // How long the end's screen lets wait after play's last frame (E24 M8).
    let mut ended: Option<Black> = None;
    loop {
        let starting = shell.screen() == Screen::Start;
        // Play's fade (T6) steps every 50 ms, the credits every 100 (E27 M4 T2), High Scores'
        // creatures once more than 200 ms passed (T1a; T6, the review's A3: under the idle 50 ms
        // wait their pace was 200 to 250 ms): the window's wait as the start's.
        let fading = matches!(&front, Some(Front::Play(p)) if !p.noticing())
            || matches!(
                &front,
                Some(
                    Front::Credits(_)
                        | Front::Scores(_)
                        | Front::Ending(_)
                        | Front::Lost(_)
                        | Front::Won(_)
                )
            );
        // The edits' typing (T7b): text input while one has the focus.
        win.set_text_input(front.as_ref().is_some_and(Front::typing));
        // A held key's repeats on the scenario screen (E27 M4 T4b1: the original queues every key
        // down, `input_key_message` 0x4EC0E0, a repeat's too; *provisional*: the other screens
        // take none, design §16.4).
        win.set_key_repeats(matches!(front, Some(Front::Scenario(_))));
        let events = win.wait(if starting || fading { 5 } else { 50 });
        if let Some(host) = host.as_mut()
            && host.window_focus(win.focused())
        {
            let (did, sound) = if win.focused() {
                ("regained", "resumed")
            } else {
                ("lost", "held")
            };
            say!("shell: {did} the focus: the sound {sound}");
        }
        let mut inputs = if starting {
            Vec::new()
        } else {
            mem::take(&mut kept)
        };
        inputs.extend(merged(events, win.scans(), win.typed()));
        for given in inputs {
            let mut did = menu::Did::default();
            match given {
                Given::Typed(c) => {
                    if let Some(front) = front.as_mut() {
                        did = front.typed(c);
                    }
                }
                Given::Event(Event::Quit, _) => return Ok(()),
                Given::Event(Event::Pointer(at), _) => {
                    pointer = at.map(|(x, y)| [x, y]);
                    dirty |= drawn;
                    if let (Some(front), Some(at)) = (front.as_mut(), pointer) {
                        did = front.moved(at);
                    }
                }
                Given::Event(Event::Redraw, _) => dirty = true,
                // During the start's last fade an input waits for the main menu, which opens
                // at its end (`Start::keeps_input`).
                Given::Event(event, scan) if starting && start.keeps_input() => {
                    kept.push(Given::Event(event, scan));
                }
                // A key down or a press goes to the clip, which only some stop (F4 does not).
                Given::Event(event @ (Event::Key(_) | Event::Click { down: true, .. }), _)
                    if starting =>
                {
                    if skips_start(&event) {
                        start.skip(now(&win), &mut ops);
                    }
                }
                Given::Event(event, scan) => {
                    if let Some(front) = front.as_mut() {
                        // The scenario list's double press is timed on the window's clock (T1b1);
                        // the credits step and end by it (E27 M4 T2).
                        let ticked = front.clock(now(&win));
                        did = if ticked.ended.is_some() {
                            ticked
                        } else {
                            let given = (&event, scan);
                            let did = on_front(front, &keys, given, pointer.unwrap_or(PARK));
                            menu::Did {
                                changed: did.changed || ticked.changed,
                                ..did
                            }
                        };
                    }
                }
            }
            dirty |= did.changed;
            // High Scores' Reset (E27 M4 T1b): the scores file written whole as its OK resets
            // the tables (the original's HiScore.dat); a failure told on standard error and by
            // the original's `file_error_box` over the dialog (T6, the review's item 7).
            if let Some(Front::Scores(s)) = front.as_mut() {
                dirty |= save_scores(s, scores, writes::write_whole);
            }
            // The Multiplayer dialog's name taken (E24 M8 T7e): the next opening's, and the file's.
            if let Some(Front::Multiplayer(m)) = front.as_mut()
                && let Some(name) = m.take_name()
            {
                menus.multiplayer = menus.multiplayer.with_name(&name);
                if let Some(path) = settings_file.as_deref()
                    && let Err(e) = network::name::keep(path, &name)
                {
                    say!("shell: settings: {}: {e}", path.display());
                }
            }
            // The load mode's Delete (E27 M4 T4b2): its OK deletes the file from the client's own
            // folder (the original does not check its `DeleteFileA`: a failure told).
            // The list a server's load shows is of its games' files.
            let listed = if room.is_some() {
                &drawer.servers
            } else {
                &drawer.games
            };
            if let Some(Front::Scenario(s)) = front.as_mut()
                && let Some(file) = s.take_deleted()
                && let Err(e) = crate::saves::delete(listed, &file)
            {
                say!("shell: delete: {e}");
            }
            if did.sample
                && effects > 0
                && let (Some(host), Some(pcm)) = (host.as_mut(), drawer.button.as_ref())
            {
                let volume = h3_view::options::sound_volume(BUTTON_VOLUME, effects);
                presses.extend(host.play_clip(&clip_sound(pcm), volume).ok());
            }
            if let Some(ended) = did.ended {
                // The begin's choices (T6), or the load's save (E27 M4 T4b2), for play's start.
                if let (Ended::Scenario(true), Some(Front::Scenario(s))) = (ended, front.as_ref()) {
                    begun = s.begun();
                    to_load = s.loaded().map(|file| drawer.games.join(file));
                    seated = s.seated();
                }
                // The loaded game whose humans changed left as play's stub ends (CLT-STUB-13,
                // narrowed: the engine's step that sets a loaded game's humans).
                if let (Ended::Play(_), Some((loaded, _))) = (ended, loaded.take()) {
                    say!(
                        "shell: {} left (CLT-STUB-13: its humans changed)",
                        loaded.game.file
                    );
                    seated = None;
                }
                let _ = shell.end(ended);
                println!("{}", text::describe(shell.screen()));
                if shell.screen() == Screen::End {
                    return Ok(());
                }
                on = None;
                previous = front.take();
                dirty = true;
            }
        }
        if let Some(host) = host.as_mut() {
            if music.as_ref().is_some_and(thread::JoinHandle::is_finished) {
                let decoded = music.take().and_then(|t| t.join().ok());
                let _ = host.add_track(MAIN_MUSIC, decoded.and_then(Result::ok).flatten());
            }
            if lose_music
                .as_ref()
                .is_some_and(thread::JoinHandle::is_finished)
            {
                let decoded = lose_music.take().and_then(|t| t.join().ok());
                let _ = host.add_track(LOSE_MUSIC, decoded.and_then(Result::ok).flatten());
            }
            if win_music
                .as_ref()
                .is_some_and(thread::JoinHandle::is_finished)
            {
                let decoded = win_music.take().and_then(|t| t.join().ok());
                let _ = host.add_track(WIN_MUSIC, decoded.and_then(Result::ok).flatten());
            }
            host.service(music_volume);
            // Told as it changes (E24 M8, design-m8 §8.53: a hand test's log says what played).
            if host.playing() != playing.as_deref() {
                playing = host.playing().map(str::to_owned);
                let track = playing.as_deref().unwrap_or("-");
                say!("shell: the music {track}, volume {music_volume} of 127");
            }
            presses.retain(|&stream| {
                let playing = host.clip_playing(stream);
                if !playing {
                    host.stop_clip(stream);
                }
                playing
            });
        }
        if shell.screen() == Screen::Start {
            start.read(now(&win), &mut ops);
        }
        // The clips' sound started and stopped as the ops say.
        if let Some(host) = host.as_mut() {
            for op in ops.get(heard..).unwrap_or_default() {
                match *op {
                    Op::Sound(part) => {
                        let decoded = samples[part as usize].take().and_then(|t| t.join().ok());
                        if let Some(Some((sound, format))) = decoded {
                            let volume = h3_view::clip_sound::volume(format, effects, drawer.bugs);
                            streams[part as usize] = host.play_clip(&sound, volume).ok();
                        }
                    }
                    // A skip stops the sound; the close after the last frame cuts it in the
                    // original's only (CLT-Q125, decision 34: the track plays out).
                    Op::Quiet(part) | Op::Closed(part)
                        if matches!(op, Op::Quiet(_)) || drawer.bugs == Bugs::Original =>
                    {
                        if let Some(stream) = streams[part as usize].take() {
                            host.stop_clip(stream);
                        }
                    }
                    _ => {}
                }
            }
        }
        heard = ops.len();
        if shell.screen() == Screen::Start {
            dirty |= applied < ops.len();
            catch_up(&mut picture, &ops, &mut applied)?;
            if start.ended() {
                let _ = shell.end(Ended::Start);
                println!("{}", text::describe(shell.screen()));
                dirty = true;
            }
        }
        while let Ok(line) = words.try_recv() {
            let before = shell.screen();
            let entering = matches!(&front, Some(Front::Won(w)) if !w.entered());
            if let Some(refusal) = refused_word(before, &line, entering) {
                say!("shell: {refusal}");
                println!("{}", text::describe(before));
                continue;
            }
            println!("{}", text::answer(&mut shell, &line));
            if shell.screen() == Screen::End {
                return Ok(());
            }
            if shell.screen() != before {
                on = None;
                previous = front.take();
            }
            dirty = true;
        }
        // The help popup hides the cursor (`popup_run_held`): the hardware one too; play's
        // loading screen and fade too (T6).
        let hidden = front.as_ref().is_some_and(|f| match f {
            Front::Menu(m) => !m.cursor(),
            Front::Multiplayer(m) => !m.cursor(),
            Front::Scenario(s) => !s.cursor(),
            Front::Play(p) => !p.noticing() || !p.menu().cursor(),
            Front::Scores(_) | Front::Credits(_) | Front::Ending(_) | Front::Lost(_) => false,
            // The won screen hides the mouse over its score screen (E27 M5 T6b).
            Front::Won(w) => !w.cursor(),
        });
        // Which arrow (CLT-Q137): the adventure map's after the scenario screen's busy cursor.
        let arrow = front.as_ref().map_or(Arrow::Default, Front::arrow);
        if !drawn && (cursor_stale || hidden != cursor_hidden || arrow != cursor_arrow) {
            let image = (!hidden).then(|| match arrow {
                Arrow::Default => drawer.hardware.clone(),
                Arrow::Adventure => drawer.adventure_hardware.clone(),
                Arrow::Busy => drawer.busy_hardware.clone(),
            });
            win.set_cursor(image)?;
            cursor_hidden = hidden;
            cursor_arrow = arrow;
            cursor_stale = false;
        }
        // A screen shown anew (the start's end, a menu's, a word's): its menu opened at the
        // pointer, before it is drawn, its music asked for (the track playing goes on:
        // E24-design §3.11).
        if on != Some(shell.screen()) {
            on = Some(shell.screen());
            // The load mode's saves listed anew at each opening (E27 M4 T4b1: the original reads
            // its folder at each one).
            // E27 M4 T5b1: the hot seat's load's too.
            if let Screen::Scenario(
                Game::Load,
                h3_view::shell::Kind::Single | h3_view::shell::Kind::Multiplayer,
            ) = shell.screen()
            {
                let install = options.install.as_path();
                let listing = drawer.saves(install);
                // What the listing could not read told once a listing (E27 M4 T6, the review's
                // B5 and B7), the zone's present offset read anew (B2).
                tell_unread(&listing.unread);
                menus.load.set_entries(listing.entries);
                menus.load.set_offset(h3_sdl::local_offset().unwrap_or(0));
            }
            // A network game's scenario screen (E24 M8 T7d) over the game the dialog entered; the
            // connection closed with it (Back, its end), but for the seat of a game begun.
            room = None;
            let setup = matches!(shell.screen(), Screen::Scenario(_, ScenarioKind::Network));
            let hovers = previous.as_ref().map(Front::hovers).unwrap_or_default();
            front = menus.front(shell.screen(), previous.take(), pointer.unwrap_or(PARK));
            if setup {
                room = network.take_entered().map(Room::new);
                // A load's list: this player's saves of the server (E24 M8, design-m8 §8.63).
                if let Some(room) = room.as_mut().filter(|room| room.loads()) {
                    let entries = room.list_saves(&drawer.servers, &pins);
                    menus.load.set_entries(entries);
                    menus.load.set_offset(h3_sdl::local_offset().unwrap_or(0));
                }
                let screens = (&menus.scenario, &menus.load);
                let mut opened = room.as_ref().and_then(|r| r.open(screens, hovers));
                if let (Some(screen), Some(wait)) = (&mut opened, drawer.wait(win.ticks_ns())) {
                    screen.set_wait(wait);
                }
                front = opened.map(|screen| Front::Scenario(Box::new(screen)));
                if front.is_none() {
                    // No game on a server behind it: New Game's menu, as Back.
                    let _ = shell.end(Ended::Scenario(false));
                    on = None;
                    continue;
                }
            }
            // The scenario screen's background, the client's own draw (E27 M3 T1a, a look):
            // `random_between(1, 100) < 51` gives `gamselb1.pcx`.
            if let Some(Front::Scenario(s)) = front.as_mut() {
                **s = s.as_ref().clone().with_background(background_draw());
            }
            // Play's start (T6): the loading screen's bar stepped as the begin's work goes, the
            // game kept for play or its refusal the notice's, then the bar full and the fade.
            if matches!(front, Some(Front::Play(_))) {
                let screen = shell.screen();
                let mut show = |front: &mut Option<Front>, step: bool| {
                    if let (Some(Front::Play(p)), true) = (front.as_mut(), step) {
                        p.step();
                    }
                    if let Ok(frame) = drawer.frame(screen, None, front.as_ref()) {
                        let _ = win.present(&frame.xrgb());
                    }
                };
                show(&mut front, false);
                let at = (options.install.as_path(), &drawer.rules);
                let outcome = begun
                    .take()
                    .map(|b| begun_game(&b, at, &mut || show(&mut front, true)));
                match outcome {
                    Some(Ok(mut begun)) => {
                        begun.computers = computers(settings_file.as_deref());
                        say!(
                            "shell: {} begun, {} players: played at the fade's black",
                            begun.file,
                            begun.setup.players.len()
                        );
                        game = Some(begun);
                    }
                    Some(Err(e)) => {
                        say!("shell: the game's setup refused: {e}");
                        if let Some(Front::Play(p)) = front.as_mut() {
                            p.notice(drawer.play.refused.clone());
                        }
                    }
                    None => {}
                }
                // A load (E27 M4 T4b2): the save read and its game loaded by the engine
                // (`save::load`), then played at the fade's black as a begun game (E27 M5 T5a,
                // decision 82) when the load keeps the save's humans; else the client's notice.
                let outcome = to_load
                    .take()
                    .map(|path| loaded_game(&path, at, &mut || show(&mut front, true)));
                let notice = match outcome {
                    Some(Ok(load)) => {
                        // The hot seat's names decide who is human (CLT-Q160 (a)); a single load
                        // makes the current player the only one (E27 M4 T6, CLT-Q170 (a)).
                        let humans = load.humans(seated.take());
                        say!("shell: who is human after the load: {humans:?}");
                        if let Some(play) = load.played_as(&options.install, humans.as_ref()) {
                            say!(
                                "shell: {} loaded, day {}: played at the fade's black",
                                load.game.file,
                                load.state.day()
                            );
                            // A restart begins it again under the load's names.
                            let mut begin = load.game;
                            begin.names.clone_from(&play.names);
                            restored = Some(play);
                            game = Some(begin);
                            None
                        } else {
                            say!(
                                "shell: {} loaded, day {}: its humans changed, the \
                                 game kept (CLT-STUB-13)",
                                load.game.file,
                                load.state.day()
                            );
                            loaded = Some((load, humans));
                            Some(&drawer.play.loaded)
                        }
                    }
                    Some(Err(e)) => {
                        say!("shell: the save refused: {e}");
                        Some(&drawer.play.load_refused)
                    }
                    None => None,
                };
                if let (Some(Front::Play(p)), Some(notice)) = (front.as_mut(), notice) {
                    p.notice(notice.clone());
                }
                // (A server's game's once its seat has what play needs: below.)
                if let (Some(Front::Play(p)), None) = (front.as_mut(), &launched) {
                    p.loaded(now(&win));
                }
            }
            if let Some(front) = front.as_mut() {
                front.clock(now(&win));
            }
            // High Scores after the won screen (E27 M5 T6b): the scores file written with the
            // entry's row (the original's `HiScore.dat` at the entry's end).
            if let Some(Front::Scores(s)) = front.as_mut() {
                save_scores(s, scores, writes::write_whole);
            }
            // The lost and won screens ask for their own music as they open (E27 M5 T6a, T6b),
            // below; High Scores has none of its own ("Win Scenario" plays on after the won
            // screen, the menus' music after the main menu); a restart's loading screen none
            // (E27 M5 T7, CLT-Q185 (a): [`menus_music_on`]).
            if let (Some(host), true) = (
                host.as_mut(),
                front.is_some()
                    && !matches!(
                        front,
                        Some(Front::Lost(_) | Front::Won(_) | Front::Scores(_))
                    )
                    && menus_music_on(shell.screen()),
            ) {
                let _ = host.request(MAIN_MUSIC, false);
            }
            dirty = true;
        }
        // A network game's scenario screen (E24 M8 T7d): asked and told without waiting, its wait's
        // creature on the window's clock, its chat's samples each unless the last still plays;
        // under the host's loading screen while its file goes up (T7e).
        let mut begun = false;
        let screen = if behind.is_some() {
            behind.as_mut()
        } else {
            front.as_mut()
        };
        if let (Some(shown), Some(Front::Scenario(s))) = (room.as_mut(), screen) {
            let passed = shown.pass(s, &options.install);
            dirty |= passed.changed | s.tick(now(&win));
            for note in &passed.notes {
                say!("shell: network: {note}");
            }
            for sound in passed.sounds {
                let still = |h: &HostSound| chat_stream.is_some_and(|c| h.clip_playing(c));
                if let (Some(host), Some(pcm), true) = (
                    host.as_mut().filter(|h| !still(h)),
                    drawer.chat.get(&chat_entry(sound)),
                    effects > 0,
                ) {
                    let volume = h3_view::options::sound_volume(BUTTON_VOLUME, effects);
                    chat_stream = host.play_clip(&clip_sound(pcm), volume).ok();
                    presses.extend(chat_stream);
                }
            }
            begun = passed.begun;
        }
        // Begin (E24 M8 T7e): the loading screen over the host's screen while its file goes up, the
        // scenario screen again when the server refused it; the game begun, the seat goes on
        // behind the loading screen (a guest's opens then).
        let sending = room.as_ref().and_then(Room::sending);
        let loading = Screen::Play { restart: false };
        if (begun || sending.is_some()) && behind.is_none() {
            let opened = menus.front(loading, front.clone(), pointer.unwrap_or(PARK));
            behind = mem::replace(&mut front, opened);
            given = 0;
            dirty = true;
        } else if behind.is_some() && !begun && sending.is_none() {
            front = behind.take();
            dirty = true;
        }
        // (A guest's bar begins with the game begun.)
        let due = sending.or(begun.then_some(1)).unwrap_or(0);
        if let Some(Front::Play(p)) = front.as_mut() {
            while given < due {
                p.step();
                given += 1;
                dirty = true;
            }
        }
        if begun {
            behind = None;
            let seat = room
                .take()
                .and_then(|room| room.seat(&assets::packs_dir(), &pins));
            launched = seat.map(Launch::of);
            // (The link tells the game begun with its seat: never without one.)
            if let (Some(Front::Play(p)), None) = (front.as_mut(), &launched) {
                p.notice(drawer.play.lost.clone());
                p.loaded(now(&win));
            }
            let _ = shell.end(Ended::Scenario(true));
            println!("{}", text::describe(shell.screen()));
            on = Some(shell.screen());
        }
        // The seat behind the loading screen (E24 M8 T7e): what came read, the bar a piece longer
        // at each part that is there, then full and faded out; lost, 329's box over the main menu.
        if let (Some(launching), Some(Front::Play(p))) = (launched.as_mut(), front.as_mut()) {
            let went = launching.pass();
            for note in &went.notes {
                say!("shell: online: {note}");
            }
            for _ in 0..went.steps {
                p.step();
            }
            dirty |= went.steps > 0;
            if let Some(why) = &went.lost {
                say!("shell: online: {why}");
                p.notice(drawer.play.lost.clone());
            }
            if went.ready || went.lost.is_some() {
                p.loaded(now(&win));
                dirty = true;
            }
            if went.lost.is_some() {
                launched = None;
            }
        }
        // The Multiplayer dialog's network (E24 M8 T7c): asked and told without waiting; its
        // connection closed once neither the dialog nor the game's scenario screen is on.
        if let Some(Front::Multiplayer(dialog)) = front.as_mut() {
            let did = network.serve(dialog, now(&win));
            dirty |= did.changed;
            if let Some(ended) = did.ended {
                let _ = shell.end(ended);
                // A seat of a game begun taken again (E24 M8 T10): no scenario screen, play behind
                // its loading screen, as `--online`'s.
                if let Some(seat) = network.take_again() {
                    let _ = shell.end(Ended::Scenario(true));
                    launched = Some(seat);
                }
                println!("{}", text::describe(shell.screen()));
                on = None;
                previous = front.take();
                continue;
            }
        } else if !matches!(shell.screen(), Screen::Scenario(_, ScenarioKind::Network)) {
            network.close();
        }
        // Play's fade (T6), High Scores' creatures (E27 M4 T1a), the credits (T2) and play's
        // end (E27 M5 T3b) on the window's clock; the credits' end the main menu, play's end at
        // its black the request it ended with, opened at the next turn (the program's end at
        // once).
        if let Some(
            f @ (Front::Play(_)
            | Front::Scores(_)
            | Front::Credits(_)
            | Front::Ending(_)
            | Front::Lost(_)
            | Front::Won(_)),
        ) = front.as_mut()
        {
            let mut ticked = f.clock(now(&win));
            // The won screen (E27 M5 T6b): "Win Scenario" looping as it opens; its parts' sound
            // started and stopped as its ops say.
            if let Front::Won(w) = f {
                if w.take_music()
                    && let Some(host) = host.as_mut()
                {
                    let _ = host.request(WIN_MUSIC, false);
                }
                if let Some(host) = host.as_mut() {
                    if w.ops().len() < won_heard {
                        won_heard = 0;
                    }
                    for op in w.ops().get(won_heard..).unwrap_or_default() {
                        let k = |part: Part| usize::from(part == Part::WinLoop);
                        match *op {
                            Op::Sound(part) => {
                                let i = k(part);
                                let kept = kept_sound(&mut win_samples[i], &mut win_sounds[i]);
                                if let Some(sound) = kept {
                                    let volume = h3_view::clip_sound::volume(
                                        h3_view::clip_sound::Format::Smacker,
                                        effects,
                                        drawer.bugs,
                                    );
                                    if let Some(stream) = win_streams[i].take() {
                                        host.stop_clip(stream);
                                    }
                                    win_streams[i] = host.play_clip(sound, volume).ok();
                                }
                            }
                            Op::Quiet(part) | Op::Closed(part)
                                if matches!(op, Op::Quiet(_)) || drawer.bugs == Bugs::Original =>
                            {
                                if let Some(stream) = win_streams[k(part)].take() {
                                    host.stop_clip(stream);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                won_heard = w.ops().len();
            }
            // The lost screen (E27 M5 T6a): `UltimateLose` once as it opens, its end waited for
            // after a clip that ran to its end (none without the music).
            if let Front::Lost(l) = f {
                if l.take_music()
                    && let Some(host) = host.as_mut()
                {
                    let _ = host.request(LOSE_MUSIC, true);
                }
                if l.waits_for_music()
                    && host
                        .as_ref()
                        .is_none_or(|h| h.playing() != Some(LOSE_MUSIC))
                {
                    ticked.ended = l.music_ended().ended;
                }
                // Its clip's sound started and stopped as its ops say.
                if let Some(host) = host.as_mut() {
                    if l.ops().len() < lost_heard {
                        lost_heard = 0;
                    }
                    for op in l.ops().get(lost_heard..).unwrap_or_default() {
                        match *op {
                            // Its sound kept for a second lost screen (E27 M5 T7, C1).
                            Op::Sound(_) => {
                                if let Some(sound) = kept_sound(&mut lose_sample, &mut lose_sound) {
                                    let volume = h3_view::clip_sound::volume(
                                        h3_view::clip_sound::Format::Smacker,
                                        effects,
                                        drawer.bugs,
                                    );
                                    lose_stream = host.play_clip(sound, volume).ok();
                                }
                            }
                            Op::Quiet(_) | Op::Closed(_)
                                if matches!(op, Op::Quiet(_)) || drawer.bugs == Bugs::Original =>
                            {
                                if let Some(stream) = lose_stream.take() {
                                    host.stop_clip(stream);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                lost_heard = l.ops().len();
            }
            dirty |= ticked.changed;
            if let Some(ended) = ticked.ended {
                let _ = shell.end(ended);
                println!("{}", text::describe(shell.screen()));
                if shell.screen() == Screen::End {
                    return Ok(());
                }
                on = None;
                previous = front.take();
                continue;
            }
        }
        // Play (E27, "Begin calls play"): at the loading screen's black (a begin's, or a
        // restart's: E27 M5 T3b, §4.6), the game begun handed to the map client's play, the
        // window and the sound lent; play's refusal the client's notice over the main menu.
        // Play's end (T3b, decision 97): its last frame faded out ([`Ending`]), the request it
        // ended with taken at the black (the main menu, Load Game's menu, the same game again
        // after its loading screen, the end).
        let black = matches!(&front, Some(Front::Play(p)) if p.noticing());
        let handed = if black {
            // A server's game's seat (E24 M8 T7e), else a game of this machine: a loaded one
            // restored (E27 M5 T5a), its seed the save's; a begun one with a seed drawn from the
            // system's randomness, else the window's clock.
            let seat = launched.take().and_then(Launch::seat).map(Handed::Seat);
            seat.or_else(|| {
                let begun = game.take()?;
                let play = restored.take().unwrap_or_else(|| {
                    let seed = getrandom::u64().unwrap_or_else(|_| win.ticks_ns());
                    begun.for_play(&options.install, seed)
                });
                Some(Handed::Game(Box::new((begun, play))))
            })
        } else {
            None
        };
        if let Some(mut handed) = handed {
            say!("shell: {}", handed.told());
            // The menus' music still decoding (a process begun in play, `--online`): missing until
            // it is there, or the music's thread would wait for it through the whole of play
            // (E24 M8, design-m8 §8.53).
            if let (Some(host), Some(_)) = (host.as_mut(), &music) {
                let _ = host.add_track(MAIN_MUSIC, None);
            }
            // The kept save (`scenario_last_save`, E27 M5 T4b): the load mode's into play's Save,
            // what Save left back to the load mode.
            let mut kept = String::from(menus.load.kept());
            let hosted = hosted(
                &mut handed,
                (drawer, &keys),
                options,
                (&mut win, &mut host),
                (&mut settings, settings_file.as_deref(), &mut kept),
            );
            if let (Some(host), Some(_)) = (host.as_mut(), &music) {
                host.forget_track(MAIN_MUSIC);
            }
            menus.load.keep_save(&kept);
            // Play took the window's events: the mouse where play left it (E27 M5 T7, A4), so
            // the fade's drawn arrow and the next screen's hovers start there.
            pointer = pointer_after_play(&win);
            // The window's sound as play's system options left the settings (E27 M5 T7, C3): the
            // screens after play at the player's volumes, the lost screen waiting for its music
            // only when it plays.
            let after = shell_sound(&settings, None);
            (effects, music_volume) = (after.0, after.1);
            menus.lost = lost_screen(
                drawer.lose.as_deref(),
                drawer.bugs,
                (
                    effects > 0 && host.is_some(),
                    Some(lost::slept(drawer.bugs)),
                    host.is_some() && after.2,
                ),
            );
            menus.won = won_screen(menus.won, &drawer.win, effects > 0 && host.is_some());
            match hosted {
                Ok(end) => {
                    ended = Some(Black::new(win.shown_at(), win.ticks_ns()));
                    let hovers = front.as_ref().map(Front::hovers).unwrap_or_default();
                    let picture = narrowed(win.shown())?;
                    let lost = lost_by(&end);
                    // Won (E27 M5 T6b): the engine's score and day, the setup's difficulty.
                    if let (h3_map_client::play::End::Over(over), false) = (&end, lost) {
                        let (colour, score) = over
                            .score
                            .map_or((None, (0, 0)), |(c, s)| (Some(c), (s.base, s.total)));
                        let days = i32::try_from(over.day).unwrap_or(i32::MAX);
                        let victory = handed.victory((days, score.0, score.1), colour, &menus.won);
                        menus.won = menus.won.clone().with_victory(victory);
                    }
                    // A restart begins the game again from the setup play handed back: each
                    // Random town and drawn starting hero as the engine drew them, a new seed
                    // (CLT-Q97 (a), CLT-Q178 (a); E27 M5 T1a).
                    if let (h3_map_client::play::End::Restart(setup), Handed::Game(played)) =
                        (&end, handed)
                    {
                        let (mut begun, _) = *played;
                        begun.setup = (**setup).clone();
                        game = Some(begun);
                    }
                    let next = play_ended(&end, lost);
                    let ending = Ending::new(picture, next, now(&win), hovers, drawer.bugs);
                    front = Some(Front::Ending(Box::new(ending)));
                }
                // A checked run ends with its failure (E24 M8 T7e: `--check`, the runners').
                Err(e) if options.check.is_some() => return Err(e),
                Err(e) => {
                    say!("shell: play refused the game: {e}");
                    let notice = match &handed {
                        Handed::Game(_) => &drawer.play.refused,
                        Handed::Seat(_) => &drawer.play.lost,
                    };
                    if let Some(Front::Play(p)) = front.as_mut() {
                        p.notice(notice.clone());
                    }
                    // The notice stands over the main menu: its music (play may have asked its
                    // own before it failed).
                    if let Some(host) = host.as_mut() {
                        let _ = host.request(MAIN_MUSIC, false);
                    }
                }
            }
            // Play set its cursor, key repeats and text input: the shell's set again (the
            // repeats and the input at the loop's top), the screen drawn whole.
            cursor_stale = true;
            dirty = true;
        }
        if dirty {
            let frame = if shell.screen() == Screen::Start {
                picture.screen().clone()
            } else if let (Some(Front::Lost(l)), Some(clip)) = (front.as_ref(), lose.as_ref()) {
                // The lost screen (E27 M5 T6a): its clip's picture, made anew as a screen opens.
                if lost_shown.0.is_none() || l.ops().len() < lost_shown.1 {
                    lost_shown = (lost_picture(clip, drawer.bugs), 0);
                }
                match lost_shown.0.as_mut() {
                    Some(p) => {
                        catch_up(p, l.ops(), &mut lost_shown.1)?;
                        drawer.over_clip(p.screen(), pointer.filter(|_| drawn))
                    }
                    None => {
                        drawer.frame(shell.screen(), pointer.filter(|_| drawn), front.as_ref())?
                    }
                }
            } else if let Some(Front::Won(w)) = front.as_ref() {
                // The won screen (E27 M5 T6b): its clip's picture and texts, made anew as a
                // screen opens; the entry over it.
                if won_shown.0.is_none() || w.ops().len() < won_shown.1 {
                    won_shown = (won_picture(&clip_35, drawer.bugs), 0);
                }
                match won_shown.0.as_mut() {
                    Some(p) => {
                        drawer.won_catch_up(p, w, &mut won_shown.1)?;
                        drawer.over_won(p.screen(), w, pointer.filter(|_| drawn))?
                    }
                    None => {
                        drawer.frame(shell.screen(), pointer.filter(|_| drawn), front.as_ref())?
                    }
                }
            } else {
                // (The host's loading screen stands over its scenario screen: E24 M8 T7e.)
                let screen = behind.as_ref().map_or(shell.screen(), |_| loading);
                drawer.frame(screen, pointer.filter(|_| drawn), front.as_ref())?
            };
            win.present(&frame.xrgb())?;
            let shows = (&frame, matches!(front, Some(Front::Ending(_))));
            if let Some(told) = (ended.as_mut()).and_then(|b| b.shown(shows, win.shown_at())) {
                say!("shell: {told}");
                ended = None;
            }
            dirty = false;
        }
    }
}

/// A sample as the sound device plays a clip's track.
fn clip_sound(pcm: &Pcm) -> h3_view::clip_sound::ClipSound {
    h3_view::clip_sound::ClipSound {
        rate: pcm.rate,
        channels: pcm.channels,
        samples: pcm.samples.clone(),
    }
}

/// The window's own sound as `settings` say (E27 M5 T7, C3: Music Volume and Sound Volume are the
/// original's globals, so the screens after play sound at what the player set in play): the
/// effects' setting (the clips' and the presses' volumes; `effects`, the start's `--effects`,
/// over the settings'), the music stream's volume, and whether the music plays (the lost screen
/// waits for it). *Provisional* (the agent's): after play `--effects` no longer counts, as play's
/// own sounds took the settings'.
fn shell_sound(settings: &h3_view::shell::system::Settings, effects: Option<u8>) -> (u8, u8, bool) {
    let music = h3_view::options::sound_volume(h3_view::sound::MUSIC_VOLUME, settings.music);
    (
        effects.unwrap_or(settings.effects),
        music,
        settings.music > 0,
    )
}

/// A clip's sound decoded beside the window (`decoding`), joined at its first use and `kept` for
/// the next (E27 M5 T7, C1; *provisional*, the agent's helper: a second lost or won screen in one
/// window session plays it too).
fn kept_sound<'k, T>(
    decoding: &mut Option<thread::JoinHandle<Option<T>>>,
    kept: &'k mut Option<T>,
) -> Option<&'k T> {
    if let Some(t) = decoding.take() {
        *kept = t.join().ok().flatten();
    }
    kept.as_ref()
}

/// Whether `screen`, shown anew with a front that takes no music of its own, asks for the menus'
/// music ("MainMenu", the menus' runs: design §2.3, §2.4): every one but a restart's loading
/// screen (E27 M5 T7, CLT-Q185 (a); *provisional*, the agent's helper; read: the restart path,
/// `game_main`'s case 107 0x4EF1BC to play's start, runs no menu and asks for no music, and play's
/// end leaves the map's track playing, `adventure_manager_exit`'s `music_track_play(-1)` 0x40780B
/// playing nothing; so the map's track plays on through the end's fade and the loading screen, and
/// the restarted play's request for its terrain's track keeps it or replaces it).
const fn menus_music_on(screen: Screen) -> bool {
    !matches!(screen, Screen::Play { restart: true })
}

/// The shell's pointer after play returned the window (E27 M5 T7, A4; *provisional*, the agent's
/// helper): the window's last point
/// (play's moves among it), none once the mouse left the window.
fn pointer_after_play(win: &Window) -> Option<[i32; 2]> {
    win.pointer().map(|(x, y)| [x, y])
}

/// What a listing of the saves could not read (E27 M4 T6, the review's B5 and B7:
/// `crate::saves::Listing::unread`), a line each on standard error.
pub(crate) fn tell_unread(unread: &[String]) {
    for line in unread {
        say!("shell: saves: {line}");
    }
}

/// High Scores' scores file written at `path` by `write` when Reset's OK set the tables since the
/// last time (E27 M4 T1b: `Scores::take_save`); a failure told on standard error, the path and
/// the reason, and by the original's `file_error_box` over the dialog (T6, the review's item 7:
/// `Scores::write_failed`). Whether what shows changed.
fn save_scores(
    s: &mut Scores,
    path: &Path,
    write: impl FnOnce(&Path, &str) -> io::Result<()>,
) -> bool {
    let Some(text) = s.take_save() else {
        return false;
    };
    match write(path, &text) {
        Ok(()) => false,
        Err(e) => {
            say!("shell: scores: {}: {e}", path.display());
            s.write_failed()
        }
    }
}

/// The game `begun` begins (T6; `crate::begin`): its map read from `install`'s copy, its setup
/// made and validated under `rules`, each a step of the loading screen's bar (`step`: the
/// client's steps).
///
/// # Errors
/// The map does not read or import, or the engine refuses the setup.
fn begun_game(
    begun: &Begun,
    (install, rules): (&Path, &GameRuleset),
    step: &mut dyn FnMut(),
) -> Result<crate::begin::Game, String> {
    let map = crate::begin::read(&crate::begin::map_path(install, &begun.file))?;
    step();
    let setup = crate::begin::setup(&map, begun, rules)?;
    step();
    crate::begin::validated(&setup, rules)?;
    step();
    Ok(crate::begin::game(setup, begun))
}

/// Who plays the colours no human holds in a game begun now (E24 L2): the settings file `file`'s
/// choice (none: no file), each reading's note told on standard error; fixed in the game and its
/// save from here on.
fn computers(file: Option<&Path>) -> h3_map_client::computers::Computers {
    use h3_map_client::computers::Computers;
    let (computers, notes) = file.map_or_else(Default::default, Computers::read_file);
    for note in notes {
        eprintln!("h3-client shell: settings: {note}");
    }
    computers
}

/// What play is handed at the loading screen's black.
enum Handed {
    /// A game of this machine: its begin (a loaded game's: its table for Save, its setup for a
    /// restart) and play's own.
    Game(Box<(crate::begin::Game, h3_map_client::play::Game)>),
    /// A seat of a server's game (E24 M8 T7e).
    Seat(Box<h3_map_client::connect::Taken>),
}

impl Handed {
    /// The line for standard error.
    fn told(&self) -> String {
        match self {
            Self::Game(game) => format!(
                "{} played, seed {}, {} commands played again, the computers {}",
                game.0.file,
                game.1.seed,
                game.1.played.len(),
                game.1.computers.name()
            ),
            Self::Seat(seat) => format!("{} played online", seat.shown().title.display()),
        }
    }

    /// The bonuses and handicaps kept with each save (E27 M5 T4b); a server's game is not saved
    /// here.
    fn table(&self) -> ([Bonus; 8], [u8; 8]) {
        match self {
            Self::Game(game) => (game.0.bonuses, game.0.handicaps),
            Self::Seat(_) => ([Bonus::Random; 8], [0; 8]),
        }
    }

    /// The won screen's victory at the days, the base and the total `score` ([`victory`]); a
    /// server's game's by its setup's names and map, as far as they are known, its difficulty the
    /// score's own ([`scored_at`]: a seat re-taken by another run of the program has no setup).
    fn victory(&self, score: (i32, i32, i32), colour: Option<u8>, won: &Won) -> Victory {
        let (days, base, total) = score;
        match self {
            Self::Game(game) => {
                let score = (days, base, total, game.1.setup.difficulty);
                victory(&game.1, score, colour, won)
            }
            Self::Seat(seat) => {
                let shown = seat.shown();
                Victory {
                    days,
                    base,
                    total,
                    difficulty: scored_at(base, total).unwrap_or(shown.difficulty),
                    name: won.entry_name(&shown.names, colour, seat.colour()),
                    land: shown.land.clone(),
                }
            }
        }
    }
}

/// The difficulty a score's `total` of its `base` was made at (E24 M8 T8b; GAM-SCO-002: the base
/// times 0.8, 1.0, 1.3, 1.6 or 2.0, the original's `f32`, truncated: so a tenth's product less
/// one at most); none where the base is too small to tell them apart.
fn scored_at(base: i32, total: i32) -> Option<u8> {
    let off = |tenths: i64| (i64::from(base) * tenths - i64::from(total) * 10).abs();
    let mut fits = (0..)
        .zip([8, 10, 13, 16, 20])
        .filter(|&(_, f)| off(f) <= 10);
    match (fits.next(), fits.next()) {
        (Some((difficulty, _)), None) => Some(difficulty),
        _ => None,
    }
}

/// `handed` played (E27, "Begin calls play"; a loaded game's restored, E27 M5 T5a; a server's
/// game's seat, E24 M8 T7e: [`launch::Hosting`]): handed to the
/// map client's play (`h3_map_client::play::play`, E24 M5 T2b's API) under the shell's rules,
/// from its installation copy, its key file and its drawing, in `win` with `host`'s sound lent
/// and the shell's dialogs in play (E27 M5 T1b, `crate::in_play`: their keys `keys`'s, the
/// shell's `settings` handed in and read back, written to `file` at a change: T2b1; Save's
/// table the begin's bonuses and handicaps, E27 M5 T4b); the graphics options `file`'s
/// `[graphics]` and its sound options' `[sound]` (E24 M6 T9; `--wait-for-sounds` before it) as play
/// begins (E27 M5 T7, decision 116; none, a missing or unreadable file: the original's, each
/// reading's note told on standard error); how play ended (the shell's
/// ending: [`play_ended`]).
///
/// # Errors
/// Play's refusal (the map, the client's files, the engine refusing the game).
fn hosted(
    handed: &mut Handed,
    (drawer, keys): (&Drawer, &Keys<Command>),
    options: &Options,
    (win, host): (&mut Window, &mut Option<HostSound>),
    (settings, file, kept): (
        &mut h3_view::shell::system::Settings,
        Option<&Path>,
        &mut String,
    ),
) -> Result<h3_map_client::play::End, String> {
    let (graphics, sounds) = file.map_or_else(Default::default, |path| {
        let (graphics, mut notes) = h3_map_client::play::Graphics::read_file(path);
        let (sounds, more) = h3_map_client::play::Sounds::read_file(path);
        // A file that does not read is told once.
        notes.extend(more);
        notes.dedup();
        for note in notes {
            say!("shell: settings: {note}");
        }
        (graphics, sounds)
    });
    let folders = h3_map_client::play::Folders {
        keys: options.keys.clone(),
        bugs: drawer.bugs,
        graphics,
        sounds: options.sounds.unwrap_or(sounds),
        ..h3_map_client::play::Folders::new(options.install.clone())
    };
    let audio = host.is_some();
    let mut dialogs = crate::in_play::InPlay::new(
        (
            &drawer.layout.message,
            &drawer.batch,
            &drawer.layout.player_palette,
        ),
        (&drawer.layout.system_options, &drawer.play.in_play),
        (keys, drawer.bugs, audio),
        *settings,
        file,
    )
    // Save's screen (E27 M5 T4a): the saves' folder read again at each opening (written by
    // Save: T4b), the background drawn at random, the zone's present offset, the kept save; the
    // begin's bonuses and handicaps with each save.
    .with_saves(crate::in_play::Saves {
        layout: &drawer.layout,
        screen: &drawer.menus.scenario,
        folder: crate::in_play::Folder {
            games: &drawer.games,
            servers: &drawer.servers,
            install: &options.install,
            rules: &drawer.rules,
            broken: &drawer.broken,
        },
        times: None,
        backgrounds: None,
        offset: h3_sdl::local_offset().unwrap_or(0),
        table: handed.table(),
        kept: kept.clone(),
        automatic: None,
        confirmed: None,
    });
    let end = match handed {
        Handed::Game(game) => {
            let dialogs: &mut dyn h3_map_client::play::Dialogs = &mut dialogs;
            h3_map_client::play::play(&game.1, &drawer.rules, win, host, &folders, Some(dialogs))
        }
        Handed::Seat(seat) => {
            let hosting = launch::Hosting {
                folders: &folders,
                check: options.check,
            };
            hosting.played(seat, (win, host), &mut dialogs)
        }
    };
    *settings = dialogs.settings;
    if let Some(left) = dialogs.kept() {
        left.clone_into(kept);
    }
    end
}

/// How play ended (`h3_map_client::play::End`) as the shell's ending (E27, "Begin calls play"):
/// the request play makes of the menu loop's top (§2.2: Main Menu the main menu, Load Load Game's
/// menu, Restart play again, Quit the end); the game over (E27 M5 T1a, §5.3) the lost screen when
/// the screen's players `lost` it (E27 M5 T6a), else the won screen, its score and the entry
/// (T6b).
fn play_ended(end: &h3_map_client::play::End, lost: bool) -> Ended {
    use h3_map_client::play::End;
    Ended::Play(match end {
        // The player out of a server's game (E24 M8 T8b): the lost screen too.
        End::Eliminated { .. } => PlayEnd::Lost,
        End::Over(_) if lost => PlayEnd::Lost,
        End::Over(_) => PlayEnd::Won,
        End::MainMenu => PlayEnd::Request(Request::MainMenu),
        End::Load => PlayEnd::Request(Request::LoadGame),
        End::Restart(_) => PlayEnd::Request(Request::Restart),
        End::Quit => PlayEnd::Request(Request::Quit),
    })
}

/// Whether play's end `end` is a scenario lost by the window's players (`scenario_result` 0, §5.3):
/// a game over none of them won ([`h3_map_client::play::Over::won`], E24 M8 T8b), or the player
/// out of a server's game that goes on. Any other end: false.
const fn lost_by(end: &h3_map_client::play::End) -> bool {
    use h3_map_client::play::End;
    match end {
        End::Over(over) => !over.won,
        End::Eliminated { .. } => true,
        _ => false,
    }
}

/// The game the save at `path` holds (E27 M4 T4b2; `crate::save`): the file read, then loaded by
/// the engine over `install`'s map under `rules` (`save::load`: its commands replayed), each a
/// step of the loading screen's bar (`step`).
///
/// # Errors
/// The file does not read as a save, or the load refuses it.
fn loaded_game(
    path: &Path,
    (install, rules): (&Path, &GameRuleset),
    step: &mut dyn FnMut(),
) -> Result<crate::save::Loaded, String> {
    let save = crate::save::read_file(path)?;
    step();
    let loaded = crate::save::load(&save, install, rules)?;
    step();
    Ok(loaded)
}

/// Why the window refuses the standard input's word `line` on `screen` (E27 M3 T7, the review's
/// C6; `entering` *provisional*, the agent's: the won screen's state from the caller), none
/// where the shell's words take it, so the screen stays: `begin` makes no game's setup
/// (the scenario screen's Begin does, its choices with it); `won` and `lost` no game over (E27 M5
/// T7, C2: play's end comes from play, its score and day with it); `network` no game on a server (E24 M8 T7c: Host or Join has it);
/// `done` on the won screen before
/// its entry ended (`entering`: the won screen not past its entry's OK) no row (C2: its name the
/// entry's).
fn refused_word(screen: Screen, line: &str, entering: bool) -> Option<&'static str> {
    match text::ending(screen, line)? {
        Ended::Scenario(true) => {
            Some("begin refused: a game begins from the scenario screen's Begin")
        }
        Ended::Play(PlayEnd::Lost | PlayEnd::Won) => {
            Some("won and lost refused: play's game over ends it")
        }
        Ended::Network => Some("network refused: a game is hosted or joined from the dialog"),
        Ended::Done if screen == Screen::Won && entering => {
            Some("done refused: the won screen ends at its entry's OK")
        }
        _ => None,
    }
}

/// The scenario screen's background drawn as the original draws it (`random_between(1, 100) <
/// 51`: 1), from the system's randomness (none: 0).
pub(crate) fn background_draw() -> u8 {
    getrandom::u32().map_or(0, |v| u8::from(v % 100 + 1 < 51))
}

/// What the window gave in one wait, in order (T7b): its events, each keyboard key down with its
/// Shift, and the characters its text input typed between them.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Given {
    /// An event and, for a keyboard key down, its Shift.
    Event(Event, Option<KeyScan>),
    /// A character typed.
    Typed(char),
}

/// Whether a window's event stops a start's clip: a key down but F4 (`h3_view`'s rule,
/// [`clips::key_skips`], the replay's too), a left press, a right press (the adapter's
/// [`Key::RightButton`]).
fn skips_start(event: &Event) -> bool {
    match event {
        Event::Key(key) => clips::key_skips(key.name()),
        Event::Click { down, .. } => *down,
        _ => false,
    }
}

/// A wait's `events` with their `scans` and the characters `typed` among them (each with the
/// number of events before it, `h3_sdl::Window::typed`), in order.
fn merged(events: Vec<Event>, scans: &[Option<KeyScan>], typed: &[(usize, char)]) -> Vec<Given> {
    let mut given = Vec::with_capacity(events.len() + typed.len());
    let mut typed = typed.iter().copied().peekable();
    for (i, (event, &scan)) in events.into_iter().zip(scans).enumerate() {
        while let Some((_, c)) = typed.next_if(|&(at, _)| at <= i) {
            given.push(Given::Typed(c));
        }
        given.push(Given::Event(event, scan));
    }
    given.extend(typed.map(|(_, c)| Given::Typed(c)));
    given
}

/// A window's event to what takes the inputs on the screen: the left button's press and release,
/// the right button's (wherever the mouse is: at `pointer`), a key's down (its command with Shift
/// as held, T7b; no scan code: the window runs the client's profile, whose edits type the text
/// input, M2's review) and up through the key table.
fn on_front(
    front: &mut Front,
    keys: &Keys<Command>,
    (event, scan): (&Event, Option<KeyScan>),
    pointer: [i32; 2],
) -> menu::Did {
    match event {
        Event::Click {
            down: true,
            at: (x, y),
        } => front.press([*x, *y]),
        Event::Click { down: false, .. } => front.release(),
        Event::Key(Key::RightButton) => front.right(pointer),
        Event::KeyUp(Key::RightButton) => front.right_release(),
        Event::Wheel(notches) => front.wheel(pointer, *notches),
        Event::Key(key) => {
            let shift = scan.is_some_and(|s| s.shift);
            let command = shell_keys::command_for(keys, &front.contexts(), shift, key.name());
            front.key(None, command, key.name())
        }
        Event::KeyUp(key) => front.key_up(key.name()),
        _ => menu::Did::default(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use h3_battle_client::{folder, writes};
    use std::path::{Path, PathBuf};

    use super::{
        Given, Mode, Options, PARK, loaded_game, lost_by, merged, play_ended, refused_word,
        save_scores, scores_text, skips_start,
    };
    use h3_sdl::{Event, Key, KeyScan};
    use h3_ui::keys::Keys;
    use h3_view::shell::keys::Command;

    #[test]
    fn a_score_tells_its_difficulty() {
        // The base times each factor, truncated, and one less (1.3 as an `f32` is a little less).
        for (difficulty, total) in [(0, 178), (1, 223), (2, 289), (3, 356), (4, 446)] {
            assert_eq!(super::scored_at(223, total), Some(difficulty));
        }
        assert_eq!(super::scored_at(100, 129), Some(2));
        assert_eq!(super::scored_at(-135, -108), Some(0));
        assert_eq!(super::scored_at(223, 0), None);
        assert_eq!(
            (super::scored_at(0, 0), super::scored_at(1, 1)),
            (None, None)
        );
    }

    #[test]
    fn the_shell_s_keys_are_the_adapter_s() {
        // E27 M2 T7b: the edits' keys and the ring among them (Tab, BackSpace, Delete, Shift+Tab).
        let known: Vec<&str> = Key::ALL.iter().map(|k| k.name()).collect();
        assert_eq!(Keys::<Command>::original().check(&known), Ok(()));
        // M2's review of E27: the window's table as the battle window's, the defaults without a
        // file here; a file named that is not there refused.
        let (keys, from) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
        assert_eq!((keys, from.as_str()), (Keys::original(), "the defaults"));
        assert!(
            h3_battle_client::window::load_keys::<Command>(Some(Path::new("no/such/keys.toml")))
                .is_err()
        );
    }

    /// E27 M5 T7 (A4): after play the shell's pointer is where play left the mouse (the window's
    /// last point, play's waits among it), not the shell's point from before play.
    #[test]
    fn the_pointer_after_play_is_where_play_left_the_mouse() {
        struct Moved;
        impl h3_sdl::Script for Moved {
            fn wait(&mut self, now: u64, _: u32, _: &[u32], _: bool) -> h3_sdl::Waited {
                h3_sdl::Waited {
                    now,
                    events: vec![Event::Pointer(Some((12, 34)))],
                    ..h3_sdl::Waited::default()
                }
            }

            fn pointer(&self) -> Option<(i32, i32)> {
                Some((400, 300))
            }
        }
        let mut win = h3_sdl::Window::headless(800, 600, 0, Box::new(Moved));
        assert_eq!(super::pointer_after_play(&win), Some([400, 300]));
        // Play's wait moved the mouse.
        let _ = win.wait(10);
        assert_eq!(super::pointer_after_play(&win), Some([12, 34]));
    }

    /// E27 M5 T7 (A6): a replay's first play opens with the harness's settings file's settings
    /// (none named: a first run's), every later play with the settings the last play left.
    #[test]
    fn a_replay_s_next_play_opens_with_the_settings_the_last_left() {
        use h3_view::shell::system::Settings;
        let dir = std::env::temp_dir().join("h3-client-shell-replay-settings");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.toml");
        fs::write(&file, "[system]\nwalk_speed = 1\n").unwrap();
        let named = file.to_str().unwrap();
        let replay = parse(&["--steps", "s", "--frames", "f", "--settings", named]).unwrap();
        let first = super::replay_settings(&replay, None).unwrap();
        assert_eq!(first.walk_speed, 1);
        let changed = Settings {
            walk_speed: 3,
            ..first
        };
        assert_eq!(super::replay_settings(&replay, Some(changed)), Ok(changed));
        let unnamed = parse(&["--steps", "s", "--frames", "f"]).unwrap();
        assert_eq!(
            super::replay_settings(&unnamed, None),
            Ok(Settings::FIRST_RUN)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// E27 M5 T7 (C3): the window's sound is the settings' (the file's at the start, `--effects`
    /// over its effects; play's after play): the effects, the music's volume, whether it plays.
    #[test]
    fn the_window_s_sound_is_the_settings() {
        use h3_view::shell::system::Settings;
        let first = Settings::FIRST_RUN;
        let full = h3_view::options::sound_volume(h3_view::sound::MUSIC_VOLUME, first.music);
        assert_eq!(super::shell_sound(&first, None), (5, full, true));
        assert_eq!(super::shell_sound(&first, Some(2)), (2, full, true));
        let silent = Settings {
            music: 0,
            effects: 7,
            ..first
        };
        assert_eq!(super::shell_sound(&silent, None), (7, 0, false));
        let loud = Settings { music: 9, ..first };
        let (_, volume, on) = super::shell_sound(&loud, None);
        assert!(on && volume > full);
    }

    /// E27 M5 T7 (C1): a clip's sound decoded beside the window is joined once and kept, so a
    /// second lost screen plays it too.
    #[test]
    fn a_clip_s_sound_is_kept_after_its_first_use() {
        let mut decoding = std::thread::Builder::new().spawn(|| Some(5_u8)).ok();
        let mut kept = None;
        assert_eq!(super::kept_sound(&mut decoding, &mut kept), Some(&5));
        assert!(decoding.is_none());
        assert_eq!(super::kept_sound(&mut decoding, &mut kept), Some(&5));
        let mut none: Option<std::thread::JoinHandle<Option<u8>>> = None;
        assert_eq!(super::kept_sound(&mut none, &mut None), None);
    }

    /// E27 M5 T7 (CLT-Q185 (a), A5): a restart's loading screen asks for no "MainMenu" (the
    /// map's track plays on); a begin's loading screen and the menus ask for it.
    #[test]
    fn a_restart_s_loading_screen_asks_for_no_menus_music() {
        use h3_view::shell::{Game, Screen};
        assert!(!super::menus_music_on(Screen::Play { restart: true }));
        for screen in [
            Screen::Play { restart: false },
            Screen::MainMenu,
            Screen::GameType(Game::Load),
        ] {
            assert!(super::menus_music_on(screen), "{screen:?}");
        }
    }

    /// E27 M3 T7 (the review's C6): the window's typed `begin` makes no setup, so it is refused on
    /// the scenario screen; its other words, and `begin` where no screen takes it, are the
    /// shell's.
    #[test]
    fn a_typed_begin_is_refused_on_the_scenario_screen() {
        use h3_view::shell::{Game, Kind, Screen};
        let scenario = Screen::Scenario(Game::New, Kind::Single);
        assert!(refused_word(scenario, " begin ", false).is_some_and(|r| r.contains("Begin")));
        assert_eq!(refused_word(scenario, "back", false), None);
        assert_eq!(refused_word(Screen::MainMenu, "begin", false), None);
        // E24 M8 T7c: a network game comes from Host or Join alone.
        let dialog = Screen::Multiplayer(Game::New);
        assert!(refused_word(dialog, "network", false).is_some_and(|r| r.contains("joined")));
        assert_eq!(refused_word(dialog, "cancel", false), None);
    }

    /// E27 M5 T7 (C2): `won` and `lost` on play's screens (its loading screen, its refusal's
    /// notice) are refused, as `done` on the won screen before its entry ended; the requests and
    /// `done` past the entry are the shell's.
    #[test]
    fn a_typed_game_over_and_an_early_done_are_refused() {
        use h3_view::shell::Screen;
        for restart in [false, true] {
            let play = Screen::Play { restart };
            for word in ["won", "lost"] {
                assert!(refused_word(play, word, false).is_some(), "{word}");
            }
            assert_eq!(refused_word(play, "main-menu", false), None);
        }
        assert!(refused_word(Screen::Won, "done", true).is_some());
        assert_eq!(refused_word(Screen::Won, "done", false), None);
        assert_eq!(refused_word(Screen::Lost, "done", true), None);
    }

    /// E27, "Begin calls play": play's ends taken as the menu loop's top takes play's requests
    /// (Main Menu the main menu, Load Load Game's menu, Restart play again, Quit the end).
    #[test]
    fn play_s_ends_are_the_shell_s() {
        use h3_map_client::play::{End, EndReason, GameResult, Over};
        use h3_view::shell::{Choice, Ended, Game, Request, Screen, Shell};
        let over = Over {
            result: GameResult {
                winner: Some(0),
                why: EndReason::Conquest,
            },
            won: true,
            day: 1,
            score: None,
        };
        // A restart's setup (E27 M5 T1a): the committed duel map's import.
        let rules = h3_battle_client::maps::rules().unwrap();
        let duel =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps/e08-duel-36.h3m");
        let map = crate::begin::read(&duel).unwrap();
        let setup = Box::new(h3_map::import(&map, &rules).unwrap());
        for (end, screen) in [
            (End::MainMenu, Screen::MainMenu),
            (End::Load, Screen::GameType(Game::Load)),
            (End::Restart(setup), Screen::Play { restart: true }),
            (End::Quit, Screen::End),
            // E27 M5 T6a, T6b: the game over the lost screen when the window's players lost it,
            // else the won screen.
            (End::Over(over), Screen::Won),
            // E24 M8 T8b: out of a server's game that goes on.
            (End::Eliminated { day: 3 }, Screen::Lost),
        ] {
            let mut shell = Shell::new(false);
            for ended in [
                Ended::MainMenu(Request::NewGame),
                Ended::GameType(Choice::Single),
                Ended::Scenario(true),
            ] {
                shell.end(ended).unwrap();
            }
            assert_eq!(shell.screen(), Screen::Play { restart: false });
            assert_eq!(shell.end(play_ended(&end, false)), Ok(screen), "{end:?}");
            // A restart's play ends as a first play's.
            if screen == (Screen::Play { restart: true }) {
                assert_eq!(
                    shell.end(play_ended(&End::MainMenu, false)),
                    Ok(Screen::MainMenu)
                );
            }
        }
    }

    /// E27 M5 T6a: a game over lost by the window's players the lost screen; since E24 M8 T8b
    /// play tells whether they won it.
    #[test]
    fn a_lost_game_over_is_the_lost_screen() {
        use h3_map_client::play::{End, EndReason, GameResult, Over};
        use h3_view::shell::{Choice, Ended, Request, Screen, Shell};
        let over = |won| {
            End::Over(Over {
                result: GameResult {
                    winner: Some(1),
                    why: EndReason::Conquest,
                },
                won,
                day: 1,
                score: None,
            })
        };
        assert!(!lost_by(&over(true)) && lost_by(&over(false)));
        assert!(lost_by(&End::Eliminated { day: 2 }));
        assert!(!lost_by(&End::MainMenu));
        // The shell's end: the lost screen, then the main menu.
        let mut shell = Shell::new(false);
        for ended in [
            Ended::MainMenu(Request::NewGame),
            Ended::GameType(Choice::Single),
            Ended::Scenario(true),
        ] {
            shell.end(ended).unwrap();
        }
        assert_eq!(shell.end(play_ended(&over(false), true)), Ok(Screen::Lost));
        assert_eq!(shell.end(Ended::Done), Ok(Screen::MainMenu));
    }

    #[test]
    fn every_key_but_f4_and_a_press_stop_the_start_as_in_the_replay() {
        // The review of M2 (fix 1): F4 skipped the start in the window, not in the original or
        // the replay.
        for &key in Key::ALL.iter() {
            assert_eq!(skips_start(&Event::Key(key)), key != Key::F4, "{key:?}");
        }
        assert!(skips_start(&Event::Key(Key::RightButton)));
        // E27 M3 T1a (M2's leftover): a key `h3_sdl::Key` has no variant for (a digit, B,
        // Insert) reaches the window as `Key::Other` (`Window::events`), which skips too.
        assert!(skips_start(&Event::Key(Key::Other)));
        assert!(skips_start(&Event::Click {
            down: true,
            at: (1, 2)
        }));
        for event in [
            Event::Click {
                down: false,
                at: (1, 2),
            },
            Event::KeyUp(Key::Escape),
            Event::Pointer(Some((1, 2))),
            Event::Redraw,
        ] {
            assert!(!skips_start(&event), "{event:?}");
        }
    }

    #[test]
    fn the_typed_characters_come_between_the_events() {
        let scan = Some(KeyScan { shift: false });
        let events = vec![Event::Key(Key::A), Event::KeyUp(Key::A), Event::Redraw];
        let scans = [scan, None, None];
        assert_eq!(
            merged(events, &scans, &[(0, 'x'), (1, 'a'), (3, 'b'), (3, 'c')]),
            [
                Given::Typed('x'),
                Given::Event(Event::Key(Key::A), scan),
                Given::Typed('a'),
                Given::Event(Event::KeyUp(Key::A), None),
                Given::Event(Event::Redraw, None),
                Given::Typed('b'),
                Given::Typed('c'),
            ]
        );
        assert_eq!(merged(Vec::new(), &[], &[(0, 'é')]), [Given::Typed('é')]);
    }

    #[test]
    fn the_scores_file_is_read_when_there_is_one() {
        // E27 M4 T1b: none there yet is a first run's (the defaults); a file's text as it is;
        // one that cannot be read, an error naming it.
        let dir = std::env::temp_dir().join(format!("h3-client-scores-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("scores.toml");
        let _ = fs::remove_file(&path);
        assert_eq!(scores_text(&path), Ok(None));
        fs::write(&path, "version = 1\n").unwrap();
        assert_eq!(scores_text(&path), Ok(Some(String::from("version = 1\n"))));
        let refused = scores_text(&dir).unwrap_err();
        assert!(refused.starts_with(&dir.display().to_string()), "{refused}");
        fs::remove_dir_all(&dir).unwrap();
    }

    fn parse(args: &[&str]) -> Result<Options, String> {
        let args: Vec<String> = args.iter().map(|a| String::from(*a)).collect();
        Options::parse_with(&args, Some(PathBuf::from("env")))
    }

    #[test]
    fn no_place_to_write_is_taken_in_an_installation() {
        // E22 M4: each way in, before anything is played.
        let root = std::env::temp_dir().join(format!("h3-shell-guard-{}", std::process::id()));
        let game = root.join("HoMM 3");
        fs::create_dir_all(game.join("Data")).unwrap();
        fs::create_dir_all(game.join("Games")).unwrap();
        fs::write(game.join("Data/H3bitmap.lod"), "x").unwrap();
        let inside = |name: &str| game.join(name).to_str().unwrap().to_owned();
        let (games, file) = (inside("Games"), inside("settings.toml"));
        for mode in [&["--window"][..], &["--steps", "s", "--frames", "f"]] {
            let with = |flag: &str, value: &str| parse(&[mode, &[flag, value]].concat()).unwrap();
            let why = with("--games", &games).games().unwrap_err();
            assert!(why.contains("never writes"), "{why}");
            let why = with("--settings", &file).settings().unwrap_err();
            assert!(why.contains("never writes"), "{why}");
            let own = root.join("saves");
            let one = crate::saves::Folders::one(own.clone());
            assert_eq!(with("--games", own.to_str().unwrap()).games(), Ok(one));
        }
        let scores = parse(&["--window", "--scores", &inside("scores.toml")]).unwrap();
        assert!(folder::settled(scores.scores, folder::SCORES).is_err());
        // And as it writes, whatever settled the path.
        let save = game.join("Games/a.GM1");
        assert!(writes::write_whole(&save, "x").is_err() && !save.exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_options_are_a_mode_the_intro_and_the_installation() {
        let none = parse(&[]).unwrap();
        assert_eq!((none.mode, none.intro), (Mode::Words(None), true));
        assert_eq!(none.install, PathBuf::from("env"));
        let both = parse(&["--no-intro", "--script", "menus.txt"]).unwrap();
        assert_eq!(both.mode, Mode::Words(Some(PathBuf::from("menus.txt"))));
        assert!(!both.intro);
        let replay = parse(&["--steps", "s", "--frames", "f", "--install", "i"]).unwrap();
        assert_eq!(
            replay.mode,
            Mode::Replay {
                steps: "s".into(),
                frames: "f".into(),
                pointer: PARK,
                input_step: 100,
                backgrounds: Vec::new(),
                maps: None,
                probes: None,
            }
        );
        assert_eq!(replay.install, PathBuf::from("i"));
        // A window leaves `$H3_INSTALL` to `install::find`, which names it when it is stale (E22
        // M4); the command line's is the window's own.
        assert_eq!(parse(&["--window"]).unwrap().install, PathBuf::new());
        let named = parse(&["--window", "--install", "i"]).unwrap();
        assert_eq!(named.install, PathBuf::from("i"));
        // E27 M3 T1a: the scenario screen's background draws, a replay's alone.
        let drawn = parse(&["--steps", "s", "--frames", "f", "--backgrounds", "0,0,1"]);
        assert!(matches!(
            drawn.unwrap().mode,
            Mode::Replay { backgrounds, .. } if backgrounds == [0, 0, 1]
        ));
        assert!(parse(&["--steps", "s", "--frames", "f", "--backgrounds", "2"]).is_err());
        assert!(parse(&["--window", "--backgrounds", "1"]).is_err());
        // E27 M3 T1b1: the maps a recipe gives, a replay's alone.
        let named = parse(&["--steps", "s", "--frames", "f", "--maps", "m.txt"]);
        assert!(matches!(
            named.unwrap().mode,
            Mode::Replay { maps: Some(m), .. } if m == Path::new("m.txt")
        ));
        assert!(parse(&["--window", "--maps", "m.txt"]).is_err());
        // E27 M5 T1c1: the harness's probes for play's screens, a replay's alone.
        let probed = parse(&["--steps", "s", "--frames", "f", "--probes", "p.toml"]);
        assert!(matches!(
            probed.unwrap().mode,
            Mode::Replay { probes: Some(p), .. } if p == Path::new("p.toml")
        ));
        assert!(parse(&["--window", "--probes", "p.toml"]).is_err());
        let placed = parse(&[
            "--steps",
            "s",
            "--frames",
            "f",
            "--pointer",
            "1,2",
            "--input-step",
            "50",
        ]);
        assert!(matches!(
            placed.unwrap().mode,
            Mode::Replay {
                pointer: [1, 2],
                input_step: 50,
                ..
            }
        ));
        assert_eq!(
            parse(&["--window", "--scale", "2"]).unwrap().mode,
            Mode::Window(Some(2))
        );
        // M2's review of E27: the window's key file.
        assert_eq!(none.keys, None);
        assert_eq!(
            parse(&["--window", "--keys", "k.toml"]).unwrap().keys,
            Some(PathBuf::from("k.toml"))
        );
        // E27 M4 T1b: the window's scores file.
        assert_eq!(none.scores, None);
        assert_eq!(
            parse(&["--window", "--scores", "s.toml"]).unwrap().scores,
            Some(PathBuf::from("s.toml"))
        );
        // E24 M8 T7e: a server's game's seat, and its view checked.
        assert!(none.online.is_none() && none.check.is_none());
        let seat = "ws://here:1 --game 3 --player 0";
        let online = parse(&["--window", "--online", seat, "--check", "9"]).unwrap();
        assert_eq!(online.online.unwrap().address, "ws://here:1");
        assert_eq!(online.check, Some(9));
        // E24 M6 T9: play's waits for sounds in place of the settings file's.
        assert_eq!(none.sounds, None);
        let off = parse(&["--window", "--wait-for-sounds", "off"]).unwrap();
        assert_eq!(off.sounds.map(|s| s.wait_for_sounds), Some(false));
        assert!(none.bink_video);
        assert!(!parse(&["--video-quality", "low"]).unwrap().bink_video);
        assert!(parse(&["--video-quality", "high"]).unwrap().bink_video);
        // E27 M2 T5b1: the effects setting, 0 to 9.
        assert_eq!(none.effects, None);
        assert_eq!(parse(&["--effects", "5"]).unwrap().effects, Some(5));
        assert!(parse(&["--effects", "10"]).is_err());
        assert!(parse(&["--effects", "x"]).is_err());
        let refused = [
            &["--script"][..],
            &["--intro"],
            &["--steps", "s"],
            &["--frames", "f"],
            &["--window", "--script", "x"],
            &["--steps", "s", "--frames", "f", "--window"],
            &["--pointer", "1,2"],
            &["--steps", "s", "--frames", "f", "--pointer", "1"],
            &["--steps", "s", "--frames", "f", "--pointer", "x,2"],
            &["--input-step", "x"],
            &["--scale", "2"],
            &["--keys", "k.toml"],
            &["--window", "--keys"],
            &["--scores", "s.toml"],
            &["--server", "a:1"],
            &["--window", "--server"],
            &["--online", seat],
            &["--check", "9"],
            &["--wait-for-sounds", "off"],
            &["--window", "--wait-for-sounds", "sometimes"],
            &["--window", "--online", "nothing --known"],
            &["--window", "--check", "x"],
            &["--window", "--scores"],
            &["--video-quality", "medium"],
        ];
        for args in refused {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn a_load_reads_the_save_and_loads_its_game_stepping_the_bar() {
        // E27 M4 T4b2: Load's end, over a save made on a committed map (CI runs it).
        let rules = h3_battle_client::maps::rules().unwrap();
        let dir = std::env::temp_dir().join(format!("h3-client-load-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let maps = dir.join(h3_battle_client::maps::MAPS);
        fs::create_dir_all(&maps).unwrap();
        let duel = "e08-duel-36.h3m";
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps");
        fs::copy(fixture.join(duel), maps.join(duel)).unwrap();
        let save = crate::saves::made(&dir, &rules, duel, (1, 2), "two").unwrap();
        let path = dir.join("two.GM1");
        crate::save::write_file(&path, &save).unwrap();
        let mut steps = 0;
        let loaded = loaded_game(&path, (&dir, &rules), &mut || steps += 1).unwrap();
        assert_eq!(
            (loaded.game.file.as_str(), loaded.state.day(), steps),
            (duel, 2, 2)
        );
        // Not a save, or a save whose map is gone: refused, the bar stepped as far as it went.
        fs::write(dir.join("bad.GM1"), "not a save").unwrap();
        let mut steps = 0;
        assert!(loaded_game(&dir.join("bad.GM1"), (&dir, &rules), &mut || steps += 1).is_err());
        assert_eq!(steps, 0);
        fs::remove_file(maps.join(duel)).unwrap();
        let mut steps = 0;
        assert!(loaded_game(&path, (&dir, &rules), &mut || steps += 1).is_err());
        assert_eq!(steps, 1);
        let _ = fs::remove_dir_all(&dir);
    }

    /// E27 M4 T6 (the review's item 7, A7): Reset's OK writes the scores file; a failed write
    /// shows the file's error box over High Scores (and is told on standard error).
    #[test]
    fn a_failed_write_of_the_scores_file_shows_its_error_box() {
        use h3_assets::fnt::{Font, Glyph};
        use h3_render::Bugs;
        use h3_ui::ui::Item;
        use h3_view::message::{self, Key, Style};
        use h3_view::shell::scores::{Pictures, RESET, Scores, Tables, Texts};
        let path = h3_battle_client::assets::clients_dir()
            .join("layouts")
            .join("shell.toml");
        let layout =
            h3_view::shell::look::parse_layout(&fs::read_to_string(path).unwrap()).unwrap();
        let glyph = Glyph {
            left: 0,
            width: 8,
            right: 0,
            pixels: Vec::new(),
        };
        let font = Font {
            height: 16,
            y_offset: 0,
            glyphs: vec![glyph; 256],
        };
        let laid = |text: &str, style| {
            message::layout(
                &layout.message,
                (&font, &font),
                text,
                style,
                None,
                (h3_view::shell::menu::BOX_PLAYER, Bugs::Fixed),
            )
        };
        let records: Vec<Vec<String>> = (0..24)
            .map(|r| (0..5).map(|f| format!("{}", r * 10 + f)).collect())
            .collect();
        let mut s = Scores::new(
            layout.high_scores.clone(),
            Texts::default(),
            Tables::defaults(&records).unwrap(),
            Pictures::new(),
            laid("Reset?", Style::OkCancel),
            Bugs::Fixed,
        )
        .with_file_error(laid("Error opening file scores.toml!", Style::Ok));
        let reset = layout
            .high_scores
            .dialog
            .items
            .iter()
            .find_map(|i| match i {
                Item::Button(b) if b.id == RESET => Some([b.at[0] + 5, b.at[1] + 5]),
                _ => None,
            })
            .unwrap();
        let reset_ok = |s: &mut Scores| {
            s.press(reset);
            s.release();
            s.key(Some(Command::Message(Key::Ok)), "Return");
            s.key_up("Return");
            assert!(s.question().is_none());
        };
        let dir = Path::new("no/such/scores.toml");
        // Nothing due: nothing written.
        assert!(!save_scores(&mut s, dir, |_, _| panic!("written")));
        reset_ok(&mut s);
        let mut written = None;
        assert!(!save_scores(&mut s, dir, |_, text| {
            written = Some(text.to_owned());
            Ok(())
        }));
        assert!(written.is_some_and(|t| t.contains("version = 1")));
        assert!(s.question().is_none());
        reset_ok(&mut s);
        assert!(save_scores(&mut s, dir, writes::write_whole));
        assert!(s.question().is_some());
    }
}
