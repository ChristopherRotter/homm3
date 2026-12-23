//! `h3-map-view connect` (E24 M8 T4a, `docs/epics/E24-design-m8.md` §8.16): a seat of a
//! server's whole game, headless, as the battle client's `h3-view connect` plays a battle's. It
//! dials the server and takes the seat ([`crate::remote::Remote::join`]: a game created of a
//! host's map file or of the server's offer, or one joined), runs the content check, and plays the
//! seat with the plain player ([`plain`]) until the game ends or the day limit passes, a line per
//! step. An adapter: the socket, the files.
//!
//! Since E24 M8 T4b a new game's creator names the colours the server's computer plays
//! (`--computer`, protocol v132), and a script plays the seat first (`--script`, its own player's
//! lines alone: [`crate::script`] over the wire), the plain player after its last line.
//!
//! Since E24 M8 T4c the session checks its seat's record at its end against the server's
//! (`FetchRecord`: the part the server keeps, byte for byte) and writes it (`--record`), and it
//! may drop its connection once its view reaches a day and re-take the seat by its token at once
//! (`--drop`: what it missed from the seat's record, the fresh snapshot folded).
//!
//! Since E24 M8 T5a the seat may be played by hand in a window (`--window`, with `play`'s window
//! flags): the view opens at the seat's turn (since E24 M8 T5b2a in another player's turn at once,
//! waiting through it) and stays through the other players' turns
//! ([`crate::play::online_viewed`]); the record is checked at its end as the headless session's.
//! Since E24 M8 T5c2 the window's seat drops and re-takes its seat too (`--drop`, the seat's own:
//! [`remote::Online::dropped`]), its view living on through it.
//!
//! Since E24 M8 T6c the machine's Quick Combat may be turned on once the view reaches a day
//! (`--quick-combat`, at the drop's moment: [`remote::Online::quick_combat_due`]), as the system
//! options' close sends a change (a seat's window lends none).
//!
//! Since E24 M8 T7b3 (design-m8 §8.45) a seat may be taken through a game in setup, the original's
//! network scenario screen by flags: `--host <name> --map <file>` opens one and begins it,
//! `--join <id or name>` joins one ([`crate::setup::headless`]); the seat then plays on as any.
//!
//! Since E24 M8 T7e (design-m8 §8.48) the window's seat is played by [`play_seat`], which the shell
//! calls too with its own window ([`mod@seat`]).
//!
//! Since E24 M8 T8a (design-m8 §8.50) a connection lost by itself is dialed again until the seat is
//! back, whatever plays it, what happened told in the report; a session without a window gives up
//! after five minutes. `--lose <day>` closes it at a day (the ordinary loss, a runner's).
//! `--drop-battle <day>` drops and re-takes the seat inside its first battle from that day on, once a
//! command of its own was answered there.
//!
//! Since E24 M8 T8b (design-m8 §8.50) the seat may leave the game: resigned at its own turn on or
//! after a day (`--resign`), or left with its token good (`--leave`); its token is kept in a file
//! (`--seats`, beside the pins by default: [`crate::leaving::Seats`]), from which `--game` takes the
//! seat again without `--token`; the server is left in good order at every end.
//!
//! *Provisional* (T4a to T5a, agent decisions): the flags, the plain player (a test's player), the
//! day limit (the session ends once its view's day is past it, its turn or not), the drop's moment
//! (the first pass outside a battle of its view at the day, before a script's line or the plain
//! player's step), the lines' wording.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_battle_client::assets;
use h3_battle_client::folder;
use h3_battle_client::writes;
use h3_contracts::PlayerId;
use h3_protocol::wire::Refusal;
use h3_protocol::wire::game::GameCommand;
use h3_render::Bugs;
use h3_view::remote::Content;

use crate::files;
use crate::host::Host;
use crate::hot_seat::Seat;
use crate::leaving::{self, Seats};
use crate::play::{Folders, Windowed};
use crate::remote::{self, Ask, Dial, Remote, SILENCE};
use crate::saved::SaveTold;
use crate::script::{self, Played};
use crate::setup::SetupView;
use crate::setup::headless::{self, Entering, Flags, Way};

mod seat;

pub use seat::{Shown, Taken, Waits, dialed, play_seat};

/// The most turns the plain player ends before it gives up (*provisional*).
const TURNS: u32 = 1_000;

/// The game a session plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Game {
    /// A new game of the host's map file `map`, under the server's rules for hosts' maps `rules`.
    Upload {
        /// The map file.
        map: PathBuf,
        /// The rules' id.
        rules: String,
    },
    /// A new game of the server's map offer, by its id.
    Offer(String),
    /// A game on the server, by its id.
    Join(u32),
    /// A game in setup, opened or joined, then begun (E24 M8 T7b3).
    Setup(Box<Entering>),
}

/// The command's options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The address dialed.
    pub address: String,
    /// The game created or joined.
    pub game: Game,
    /// The player whose seat is taken: its index among the map's players. Through a setup its
    /// slot's colour gives it instead (0 here).
    pub player: u8,
    /// The players a new game's creator names the server's computer's (E24 M8 T4b), by index.
    pub computers: Vec<u8>,
    /// The seat's token, re-taking a seat taken before.
    pub token: Option<String>,
    /// The display name in the hello.
    pub name: String,
    /// The pins file.
    pub pins: PathBuf,
    /// The packs the content check compiles.
    pub packs: PathBuf,
    /// The last day played: the session ends once its view's day is past it.
    pub days: Option<u32>,
    /// The script whose lines of the seat's player it plays first (E24 M8 T4b).
    pub script: Option<PathBuf>,
    /// The day its view reaches when it drops its connection and re-takes the seat by its token
    /// (E24 M8 T4c).
    pub drop: Option<u32>,
    /// The day from which the same is done inside a battle of its (E24 M8 T8a, `--drop-battle`).
    pub drop_battle: Option<u32>,
    /// The day its view reaches when its connection is closed under it (E24 M8 T8a, `--lose`): the
    /// ordinary loss, dialed again.
    pub lose: Option<u32>,
    /// Where the seat's record is written at the end (E24 M8 T4c).
    pub record: Option<PathBuf>,
    /// The day its view reaches when the machine's Quick Combat is turned on (E24 M8 T6c,
    /// `--quick-combat`, *provisional*: the seat's system options are not lent).
    pub quick_combat: Option<u32>,
    /// The seat played by hand in a window (E24 M8 T5a, `--window`), with its options.
    pub window: Option<Windowed>,
    /// The day on or after which the seat resigns at its own turn (E24 M8 T8b, `--resign`).
    pub resign: Option<u32>,
    /// The day its view reaches when the seat leaves the server, its token good (E24 M8 T8b,
    /// `--leave`).
    pub leave: Option<u32>,
    /// The folder the seat keeps its saves in (E24 M8, design-m8 §8.63, `--saves`): its automatic one
    /// as each is told, and the one `save` asks; none, none kept.
    pub saves: Option<PathBuf>,
    /// The day on or after which the seat saves the game at its own turn, and the save's name
    /// (`--save <day>:<name>`).
    pub save: Option<(u32, String)>,
    /// The file the seat's token is kept in (E24 M8 T8b, `--seats`), beside the pins by default.
    pub seats: PathBuf,
}

impl Options {
    /// What the options plan for the seat's connection, each once, in a window as without one: its
    /// drop (E24 M8 T4c) and the one inside a battle (T8a), its connection closed under it (T8a),
    /// the machine's Quick Combat turned on at its day (T6c).
    const fn plan(&self, remote: &mut Remote) {
        remote.plan_drop(self.drop);
        remote.plan_battle_drop(self.drop_battle);
        remote.plan_loss(self.lose);
        remote.plan_quick_combat(self.quick_combat);
    }

    /// Parses `<ws://… | wss://…> (--upload <map.h3m> --rules <id> | --offer <id> | --game <id>)
    /// --player <index> [--computer <index>]… [--token <t>], or through a game in setup (E24 M8
    /// T7b3) (--host <name> (--map <map.h3m> | --load <save.GMn>) [--rules <id>] [--colour <c>] [--difficulty <d>]
    /// [--duration <minutes>|unlimited] [--begin-when <n>] | --join <id|name>) [--town <t>] [--hero
    /// <type>] [--bonus <b>] [--say <line>]…; then [--name <display>] [--pins <file>]
    /// [--packs <dir>] [--days <n>] [--script <file>] [--drop <day>] [--drop-battle <day>]
    /// [--lose <day>] [--record <file>] [--quick-combat <day>] [--resign <day>] [--leave <day>]
    /// [--saves <dir> [--save <day>:<name>]] [--seats <file>]
    /// [--window [--install <dir>] [--map <dir>] [--keys <file>] [--scale <n>] [--mute] [--bugs
    /// fixed|original] [--check <s> | --measure <s>] [--drawn-cursor] [--pressed] [--cues
    /// <file>]]`.
    ///
    /// # Errors
    /// A flag unknown or without its value, a bad number, no address, no game or two, no player;
    /// a window's flag without `--window`, or `--window` with `--days` or `--script`; a setup's
    /// flag without one, or `--player`, `--computer` or `--token` with one.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut window, mut install, mut folder, mut keys, mut scale) =
            (false, None, None, None, None);
        let (mut mute, mut bugs, mut run, mut drawn_cursor, mut windowed) =
            (false, Bugs::Fixed, None, false, false);
        let (mut pressed, mut quick_combat, mut lose, mut drop_battle) = (false, None, None, None);
        let mut cues = None;
        let (mut address, mut upload, mut rules, mut offer, mut game) =
            (None, None, None, None, None);
        let (mut player, mut token, mut name, mut pins, mut packs, mut days) =
            (None, None, None, None, None, None);
        let (mut computers, mut script, mut drop, mut record) = (Vec::new(), None, None, None);
        let mut setup = Flags::default();
        let (mut resign, mut leave, mut seats) = (None, None, None);
        let (mut saves, mut save) = (None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            let mut value = || {
                rest.next()
                    .cloned()
                    .ok_or_else(|| format!("connect: `{arg}` needs a value"))
            };
            let number = |v: String| {
                v.parse::<u32>()
                    .map_err(|_| format!("connect: bad number `{v}` for `{arg}`"))
            };
            match arg.as_str() {
                flag if Flags::NAMES.contains(&flag) => {
                    let value = value()?;
                    setup.take(flag, value)?;
                }
                "--upload" => upload = Some(PathBuf::from(value()?)),
                "--rules" => rules = Some(value()?),
                "--offer" => offer = Some(value()?),
                "--game" => game = Some(number(value()?)?),
                "--player" | "--computer" => {
                    let v = value()?;
                    let index = v.parse::<u8>().ok().filter(|&i| i < 8);
                    let index = index.ok_or_else(|| format!("connect: bad player `{v}`"))?;
                    if arg == "--player" {
                        player = Some(index);
                    } else {
                        computers.push(index);
                    }
                }
                "--script" => script = Some(PathBuf::from(value()?)),
                "--token" => token = Some(value()?),
                "--name" => name = Some(value()?),
                "--pins" => pins = Some(PathBuf::from(value()?)),
                "--packs" => packs = Some(PathBuf::from(value()?)),
                "--days" => days = Some(number(value()?)?),
                "--drop" => drop = Some(number(value()?)?),
                "--drop-battle" => drop_battle = Some(number(value()?)?),
                "--lose" => lose = Some(number(value()?)?),
                "--record" => record = Some(writes::settled(PathBuf::from(value()?))?),
                "--quick-combat" => quick_combat = Some(number(value()?)?),
                "--resign" => resign = Some(number(value()?)?),
                "--leave" => leave = Some(number(value()?)?),
                "--seats" => seats = Some(writes::settled(PathBuf::from(value()?))?),
                "--saves" => saves = Some(writes::settled(PathBuf::from(value()?))?),
                "--save" => {
                    let v = value()?;
                    let parts = v
                        .split_once(':')
                        .and_then(|(day, name)| Some((day.parse().ok()?, name.to_owned())));
                    let bad = || format!("connect: `{v}` for `--save` (<day>:<name>)");
                    save = Some(parts.ok_or_else(bad)?);
                }
                "--window" => window = true,
                // `play`'s window flags (E24 M8 T5a).
                "--install" => install = Some(PathBuf::from(value()?)),
                "--map" => folder = Some(PathBuf::from(value()?)),
                "--keys" => keys = Some(PathBuf::from(value()?)),
                "--scale" => scale = Some(number(value()?)?.clamp(1, 16)),
                "--mute" => mute = true,
                "--drawn-cursor" => drawn_cursor = true,
                "--pressed" => pressed = true,
                "--cues" => cues = Some(PathBuf::from(value()?)),
                "--bugs" => {
                    bugs = match value()?.as_str() {
                        "fixed" => Bugs::Fixed,
                        "original" => Bugs::Original,
                        _ => return Err("connect: --bugs takes fixed or original".into()),
                    };
                }
                "--check" => run = Some((number(value()?)?, true)),
                "--measure" => run = Some((number(value()?)?, false)),
                flag if flag.starts_with("--") => {
                    return Err(format!("connect: unknown option `{flag}`"));
                }
                url if address.is_none() => address = Some(url.to_owned()),
                extra => return Err(format!("connect: unexpected `{extra}`")),
            }
        }
        // With `--host`, `--map` is its map's file; the window's folder is then the default one.
        let map = setup.hosts().then(|| folder.take()).flatten();
        let setup = setup.way(map, &mut rules)?;
        if setup.is_some() && (player.is_some() || token.is_some() || !computers.is_empty()) {
            let flags = "--player, --computer and --token";
            return Err(format!(
                "connect: a setup's colours give the seats: no {flags}"
            ));
        }
        if setup.is_some() {
            player = Some(0);
        }
        let game = match (upload, rules, offer, game) {
            (None, None, None, None) if let Some(entering) = setup => {
                Game::Setup(Box::new(entering))
            }
            _ if setup.is_some() => {
                return Err("connect: --host and --join take no other game".to_owned());
            }
            (Some(map), Some(rules), None, None) => Game::Upload { map, rules },
            (Some(_), None, None, None) => return Err("connect: --upload needs --rules".into()),
            (None, None, Some(offer), None) => Game::Offer(offer),
            (None, None, None, Some(id)) => Game::Join(id),
            (None, None, None, None) => {
                let ways = "--upload, --offer, --game, --host or --join";
                return Err(format!("connect: needs {ways}"));
            }
            _ => return Err("connect: one of --upload (with --rules), --offer, --game".into()),
        };
        windowed |= install.is_some() || folder.is_some() || keys.is_some() || scale.is_some();
        windowed |= mute || drawn_cursor || run.is_some() || bugs != Bugs::Fixed;
        windowed |= cues.is_some();
        if pressed && run.is_none() {
            return Err("connect: --pressed needs --check or --measure".into());
        }
        if windowed && !window {
            return Err("connect: a window's flag needs --window".into());
        }
        if window && (days.is_some() || script.is_some()) {
            return Err("connect: --window plays by hand: no --days or --script".into());
        }
        if save.is_some() && saves.is_none() {
            return Err("connect: --save needs --saves <dir>".into());
        }
        if window && saves.is_some() {
            return Err("connect: --window without the shell keeps no saves: no --saves".into());
        }
        if window && (resign.is_some() || leave.is_some()) {
            return Err("connect: --window leaves by hand: no --resign or --leave".into());
        }
        let window = window.then(|| Windowed {
            folders: Folders {
                keys,
                bugs,
                map: folder.unwrap_or_else(files::default_map),
                ..Folders::new(install.unwrap_or_else(files::default_install))
            },
            scale,
            mute,
            run,
            drawn_cursor,
            pressed,
            cues,
            fade_in: false,
        });
        let pins = folder::settled(pins, folder::PINS)?;
        Ok(Self {
            saves,
            save,
            seats: seats.unwrap_or_else(|| pins.with_file_name("seats.toml")),
            resign,
            leave,
            address: address.ok_or("connect: needs the server's address (ws://… or wss://…)")?,
            game,
            player: player.ok_or("connect: needs --player")?,
            computers,
            token,
            name: name.unwrap_or_else(|| "player".to_owned()),
            pins,
            packs: packs.unwrap_or_else(assets::packs_dir),
            days,
            script,
            drop,
            drop_battle,
            lose,
            record,
            quick_combat,
            window,
        })
    }

    /// The map file of a game this client's host begins or uploads.
    fn map(&self) -> Option<&Path> {
        match &self.game {
            Game::Upload { map, .. } => Some(map),
            Game::Setup(entering) if let Way::Host(hosting) = &entering.way => Some(&hosting.map),
            Game::Setup(_) | Game::Offer(_) | Game::Join(_) => None,
        }
    }
}

/// What a session ended with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Done {
    /// The game's id on the server.
    pub game: u32,
    /// The seat's player.
    pub player: PlayerId,
    /// The seat's token (none for an account's).
    pub token: Option<String>,
    /// The content check's verdict.
    pub content: Content,
    /// What the script played (E24 M8 T4b): its lines' report and counts.
    pub played: Option<Played>,
    /// The turns the plain player ended.
    pub turns: u32,
    /// The day its view showed last.
    pub day: u32,
    /// The seat's record (E24 M8 T4c), as `--record` writes it.
    pub record: String,
    /// How the window's play ended (E24 M8 T5a), with `--window`.
    pub window: Option<String>,
}

/// Runs the command: what happened, a line each, printed whether the session ends well or not.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    let mut lines = Vec::new();
    let ran = session(options, &mut lines);
    for line in &lines {
        println!("{line}");
    }
    match ran {
        Ok(done) => {
            println!(
                "game {}, player {}: content {:?}; {} turns ended; day {}",
                done.game,
                done.player.raw(),
                done.content,
                done.turns,
                done.day
            );
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("h3-map-view connect: {message}");
            ExitCode::FAILURE
        }
    }
}

/// A session: dials, takes the seat, plays the script's lines of its player if there is one, then
/// plays it with the plain player until the game ends or its view's day is past `options`' limit.
/// What happened goes to `lines`, a line each, whether it ends well or not.
///
/// # Errors
/// The map file or the script does not read; the dial, the welcome or the lobby failed; the server
/// went silent or said goodbye; a frame does not fold; a script's line fails
/// ([`script::Run::step`]); the plain player has nothing to give in its turn, or the game rejects
/// it; no end after [`TURNS`] turns.
pub fn session(options: &Options, lines: &mut Vec<String>) -> Result<Done, String> {
    if let Some(windowed) = &options.window {
        return by_hand(options, windowed, lines);
    }
    let script = match &options.script {
        Some(path) => {
            let text =
                std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            Some(script::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?)
        }
        None => None,
    };
    let (mut remote, _) = taken(options, lines)?;
    let seats = Seats::at(options.seats.clone());
    // The script's lines of the seat's player.
    let own = remote.player();
    let script = script.map(|all| {
        let own = |line: &script::Line| line.step.player() == own;
        all.into_iter().filter(own).collect::<Vec<_>>()
    });
    options.plan(&mut remote);
    // Without a window nobody ends a wait for a server that does not come back.
    if options.window.is_none() {
        remote.unattended();
    }
    let token = remote.token().map(str::to_owned);
    if let Some(token) = &token {
        lines.push(format!("the seat's token: {token}"));
    }
    let content = remote::content(&options.packs, remote.manifest());
    lines.push(format!("content: {content:?}"));
    let (game, player) = (remote.game(), remote.player());
    let mut online = remote.seated();
    leaving::keep(&online, &seats, &options.name, lines);
    let (mut turns, mut left) = (0, false);
    let mut save = options.save.clone();
    let day = |online: &remote::Online| {
        let view = online.seat(player).and_then(|s| s.view.as_ref());
        view.map_or(0, |v| v.day)
    };
    // The script first (E24 M8 T4b): its report's lines as they are played. A battle of the
    // seat's held before a line that is none of its battle's is the plain player's to fight.
    let mut run = match script {
        Some(_) => script::Run::start(&online),
        None => script::Run::default(),
    };
    let mut told = 0;
    let played = match script {
        Some(script) => {
            for line in &script {
                if online.fighting() == Some(player) && !line.step.battle() {
                    let fought = run.fight(&mut online, player);
                    report(&run, &mut told, lines);
                    tell_news(&online, lines);
                    fought?;
                }
                if !line.step.battle() {
                    online.dropped(lines)?;
                }
                // A line in the chat, in the seat's turn (E24 M8 T9, R5-7).
                if let script::Step::Say(_, text) = &line.step {
                    while online.turn() != Some(player) {
                        online.host().wait(SILENCE)?;
                        online.listen()?;
                    }
                    online.host().say(None, text)?;
                    lines.push(format!("day {}: said: {text}", day(&online)));
                    continue;
                }
                let stepped = run.step(&mut online, line);
                report(&run, &mut told, lines);
                tell_news(&online, lines);
                stepped?;
            }
            let played = run.finish(&online, script.len());
            lines.extend(played.lines[told..].iter().cloned());
            (run, told) = (script::Run::default(), 0);
            Some(played)
        }
        None => None,
    };
    loop {
        let listened = online.listen();
        tell_news(&online, lines);
        keep_saves(&online, options.saves.as_deref(), lines)?;
        listened?;
        // Its battle (E24 M8 T4b): the plain player's to fight.
        if online.fighting() == Some(player) {
            let fought = run.fight(&mut online, player);
            report(&run, &mut told, lines);
            fought?;
            continue;
        }
        if online.result().is_some() {
            let view = online.seat(player).and_then(|s| s.view.as_ref());
            lines.extend(view.and_then(|v| h3_map_view::ending::report(v, player.raw())));
            break;
        }
        if let Some(days) = options.days.filter(|&days| day(&online) > days) {
            lines.push(format!("day {}: past the day limit {days}", day(&online)));
            break;
        }
        let dropped = online.dropped(lines);
        tell_news(&online, lines);
        if dropped? {
            continue;
        }
        // The seat left (E24 M8 T8b): its connection alone, or for good at its own turn.
        let today = day(&online);
        if options.leave.is_some_and(|due| today >= due) {
            online.host().part();
            lines.push(format!("day {today}: left"));
            left = true;
            break;
        }
        if online.turn() != Some(player) {
            online.host().wait(SILENCE)?;
            continue;
        }
        if options.resign.is_some_and(|due| today >= due) {
            if let Some(code) = online.host().resign()? {
                return Err(format!("the game refuses the resignation: {code:?}"));
            }
            // What came with it folded; the seat is gone then.
            let _ = online.listen();
            lines.push(format!("day {today}: resigned"));
            left = true;
            break;
        }
        if let Some((_, name)) = save.take_if(|(due, _)| today >= *due) {
            online.host().save(&name);
            lines.push(format!("day {today}: saves as {name}"));
            while online.host().saving() {
                online.host().wait(SILENCE)?;
                online.listen()?;
            }
            keep_saves(&online, options.saves.as_deref(), lines)?;
        }
        if turns >= TURNS {
            return Err(format!("no end after {TURNS} turns"));
        }
        let seat = online.seat(player).ok_or("the seat")?;
        let command = plain(seat).ok_or("a turn without an End Turn or an answer")?;
        let (end, today) = (matches!(command, GameCommand::EndTurn {}), day(&online));
        let played = online.play(player, command);
        tell_news(&online, lines);
        if let Some(code) = played? {
            return Err(format!(
                "the game rejects the plain player's command: {code:?}"
            ));
        }
        if end {
            turns += 1;
            lines.push(format!("day {today}: ended its turn"));
        } else {
            lines.push(format!("day {today}: answered its decision"));
        }
    }
    // A seat that left has no server to check its record against.
    let record = if left {
        online.record(player).ok_or("no record")?
    } else {
        checked(&mut online, lines)?
    };
    // What the seat heard of the others' chat (E24 M8 T5c3: the runner's expectation on what a
    // headless seat saw of a window's), the lines read by the record's check among them.
    tell_heard(online.host().heard(), lines);
    leaving::closing(&online, (None, true), &seats, lines);
    if let Some(path) = &options.record {
        writes::write(path, &record).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(Done {
        game,
        player,
        token,
        content,
        played,
        turns,
        day: day(&online),
        record,
        window: None,
    })
}

/// The seat played by hand in a window of its own (E24 M8 T5a), under the rules compiled here:
/// [`play_seat`], its record checked against the server's at its end.
///
/// # Errors
/// As [`session`]'s up to the seat, and the window's; its check failed.
fn by_hand(
    options: &Options,
    windowed: &Windowed,
    lines: &mut Vec<String>,
) -> Result<Done, String> {
    let mut taken = dialed(options, lines)?;
    let remote = taken.online.host();
    let (game, player) = (remote.game(), remote.player());
    let token = remote.token().map(str::to_owned);
    if let Some(token) = &token {
        lines.push(format!("the seat's token: {token}"));
    }
    let content = remote::content(&options.packs, remote.manifest());
    lines.push(format!("content: {content:?}"));
    let (view, ok, end) = seat::in_window(&mut taken, windowed)?;
    lines.extend(view);
    let ended = format!("the window's play ended: {end:?}");
    lines.push(ended.clone());
    if !ok {
        return Err("the window's check failed".to_owned());
    }
    let record = taken.close(&end, true, lines)?;
    let view = taken.online.seat(player).and_then(|s| s.view.as_ref());
    Ok(Done {
        game,
        player,
        token,
        content,
        played: None,
        turns: 0,
        day: view.map_or(0, |v| v.day),
        record,
        window: Some(ended),
    })
}

/// The seat `options` names taken: a game created or joined, or begun from its setup, whose last
/// state then comes with it (E24 M8 T7e).
fn taken(
    options: &Options,
    lines: &mut Vec<String>,
) -> Result<(Remote, Option<SetupView>), String> {
    let ask = match &options.game {
        Game::Upload { map, rules } => Ask::Upload {
            map: std::fs::read(map).map_err(|e| format!("{}: {e}", map.display()))?,
            rules: rules.clone(),
        },
        Game::Offer(offer) => Ask::Offer(offer.clone()),
        Game::Join(game) => Ask::Join(*game),
        Game::Setup(entering) => {
            let dialed = (options.address.as_str(), options.name.as_str());
            let entered = headless::enter((dialed.0, dialed.1, &options.pins), entering, lines)?;
            return Ok((entered.0, Some(entered.1)));
        }
    };
    // A seat taken before by its token kept (E24 M8 T8b).
    let seats = Seats::at(options.seats.clone());
    let kept = match (&options.game, &options.token) {
        (Game::Join(game), None) => seats.token(&options.address, *game, options.player)?,
        _ => None,
    };
    let dial = Dial {
        address: &options.address,
        ask: &ask,
        player: options.player,
        computers: &options.computers,
        token: options.token.as_deref().or(kept.as_deref()),
        name: &options.name,
        pins: &options.pins,
    };
    let remote = match (Remote::join(&dial, lines), &kept) {
        // A token kept of a game this server does not hold any more: taken as a new seat.
        // Its game stopped: it goes on from a save alone (E24 M8, design-m8 §8.63).
        (Err(why), Some(_)) if *why == remote::refused(Refusal::GameStopped) => {
            if let Game::Join(game) = &options.game {
                seats.forget(&options.address, *game, options.player)?;
            }
            return Err(why.clone());
        }
        (Err(why), Some(_)) if why.starts_with("refused:") => {
            lines.push(format!("the seat's token kept takes nothing: {why}"));
            if let Game::Join(game) = &options.game {
                seats.forget(&options.address, *game, options.player)?;
            }
            Remote::join(
                &Dial {
                    token: None,
                    ..dial
                },
                lines,
            )?
        }
        (joined, _) => joined?,
    };
    Ok((remote, None))
}

/// What the server told of the seat's saves since (E24 M8, design-m8 §8.63) kept in the folder
/// `saves`, where there is one, and told in a headless seat's report.
///
/// # Errors
/// A file does not write.
fn keep_saves(
    online: &remote::Online,
    saves: Option<&Path>,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    for told in online.host().saves() {
        match (told, saves) {
            (SaveTold::Refused(why), _) => lines.push(format!("not saved: {why:?}")),
            (SaveTold::Made(asked, kept), Some(dir)) => {
                let file = kept.file();
                let name = Path::new(&file).file_name();
                if name.is_none_or(|name| name != file.as_str()) {
                    return Err(format!("{file}: not a save's file name"));
                }
                h3_battle_client::connect::write_private(&dir.join(&file), &kept.write())?;
                let how = asked.map_or("kept by itself", |_| "saved");
                lines.push(format!("{how}: {file}"));
            }
            (SaveTold::Made(..), None) => {}
        }
    }
    Ok(())
}

/// What happened to the connection of `online` since (E24 M8 T8a: [`remote::Remote::news`]), and to
/// the others' seats (T8b: [`remote::Remote::presence`]), told in a headless seat's report.
fn tell_news(online: &remote::Online, lines: &mut Vec<String>) {
    let news = online.host().news();
    lines.extend(news.into_iter().flat_map(remote::News::lines));
    let seats = online.host().presence();
    lines.extend(seats.into_iter().map(remote::Presence::line));
}

/// The other players' chat lines a headless seat `heard` told in its report (E24 M8 T5c3), a line
/// each in the order heard: `heard from player <k>: <text>`, a whisper `whispered by player <k>:
/// <text>`.
pub(crate) fn tell_heard(heard: Vec<remote::Heard>, lines: &mut Vec<String>) {
    for line in heard {
        let how = if line.whisper {
            "whispered by"
        } else {
            "heard from"
        };
        lines.push(format!("{how} player {}: {}", line.from.raw(), line.text));
    }
}

/// The seat's record checked against the server's at the session's end (E24 M8 T4c): the server's
/// (`FetchRecord`) is fetched, what came before its answer folded, and the seat's record of the
/// messages the server's holds must be its text, byte for byte. The seat's whole record.
///
/// # Errors
/// The fetch failed; a frame does not fold; the server's record does not read, or differs.
pub(crate) fn checked(
    online: &mut remote::Online,
    lines: &mut Vec<String>,
) -> Result<String, String> {
    let player = online.host().player();
    let server = online.host().fetch_record()?;
    // Every frame up to the record's last came before its answer.
    online.listen()?;
    let (header, messages) =
        h3_protocol::record::read_game(&server).map_err(|e| format!("the server's record: {e}"))?;
    let last = messages
        .last()
        .and_then(crate::hot_seat::number)
        .unwrap_or(header.first.saturating_sub(1));
    let ours = online.record_span(player, header.first, last);
    if ours.as_deref() != Some(server.as_str()) {
        let at = ours.as_deref().map_or(0, |ours| {
            let mut pairs = ours.lines().zip(server.lines());
            pairs.position(|(a, b)| a != b).unwrap_or(0) + 1
        });
        return Err(format!(
            "the seat's record differs from the server's (messages {} to {last}): line {at}",
            header.first
        ));
    }
    lines.push(format!(
        "the seat's record: the server's, messages {} to {last}",
        header.first
    ));
    online.record(player).ok_or_else(|| "no record".to_owned())
}

/// The lines `run` reported since the `told` first, added to `lines`.
fn report(run: &script::Run, told: &mut usize, lines: &mut Vec<String>) {
    let played = &run.played().lines;
    lines.extend(played[*told..].iter().cloned());
    *told = played.len();
}

/// The plain player's command in `seat`'s turn (*provisional*, a test's player): its open
/// decision's first legal answer, else its End Turn; none when it may give neither.
#[must_use]
pub fn plain(seat: &Seat) -> Option<GameCommand> {
    let legal = seat.legal.as_ref()?;
    let first = |f: fn(&GameCommand) -> bool| legal.iter().find(|c| f(c)).cloned();
    first(|c| matches!(c, GameCommand::Answer { .. }))
        .or_else(|| first(|c| matches!(c, GameCommand::EndTurn {})))
}
