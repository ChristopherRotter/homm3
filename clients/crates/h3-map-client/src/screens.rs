//! `options` and `puzzle`: the Adventure Options window and the puzzle map drawn over a still of the
//! adventure screen (E24 L8, `docs/epics/E24-design-last.md` §9.80, §9.82), for their recordings
//! (`h3map.py screens`, the runbook's "The adventure options and the puzzle map"): `render`'s still
//! (its map, its live part read from the original's memory, its view), then the window over it after
//! the inputs in their order.
//!
//! - **`options`**: `--dig` and `--replay` enable their buttons, `--hovered <id>` the item last
//!   entered before the window. A button's choice is printed (`chosen <name>`, `closed` for OK),
//!   nothing drawn over the still then.
//! - **`puzzle`**: the puzzle the engine tells the player `--player` (0) of the game the map begins,
//!   after `--script`'s lines (`crate::script`: the walks onto its Obelisks), `--step <k>` of the
//!   dissolve shown (by default its end), `--mark <i>,<j>` the original's mark of the Grail's tile by
//!   its place in the view, `--origin <x>,<y>` the view's first tile on the map (its objects then in
//!   the still's phases), which the engine never tells (decision 284), `--faction <n>` the faction
//!   the player begins with in place of the map's. What it tells is printed
//!   (`puzzle <visited> of <Obelisks>, <pieces>`).

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use h3_content::FactionId;
use h3_contracts::PlayerId;
use h3_game::{FactionChoice, FactionSet};
use h3_map_view::adventure_options::{self, Choice, Enabled};
use h3_map_view::batch::Batch;
use h3_map_view::puzzle::{self, Canvas, Facts, Picture, STEPS};
use h3_protocol::wire::game::{GameAnswer, GameQuery, Puzzle};
use h3_render::screen::Screen;

use crate::army_play::decode;
use crate::creature::popup;
use crate::hot_seat::HotSeat;
use crate::render::{self, Laid, Mouse};
use crate::{files, play, script};

/// The game's seed: what it tells of the puzzle draws on none of it.
const SEED: u64 = 1;
/// `turndur.txt`'s record of a turn without an end.
const UNLIMITED: u8 = 10;

/// One input, in the order given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Input {
    /// The pointer moved to a point.
    Move([i32; 2]),
    /// The left button pressed there.
    Press([i32; 2]),
    /// The left button released.
    Release,
    /// The right button pressed there.
    Right([i32; 2]),
    /// The right button released.
    RightUp,
    /// A key pressed and released, by its scan code.
    Key(u8),
    /// A key pressed.
    KeyDown(u8),
}

/// The input `text` names, a click its press and release.
fn input(text: &str) -> Option<Vec<Input>> {
    let (verb, value) = text.split_once(':').unwrap_or((text, ""));
    let point = || {
        let (x, y) = value.split_once(',')?;
        Some([x.parse().ok()?, y.parse().ok()?])
    };
    Some(match verb {
        "move" => vec![Input::Move(point()?)],
        "press" => vec![Input::Press(point()?)],
        "click" => vec![Input::Press(point()?), Input::Release],
        "right" => vec![Input::Right(point()?)],
        "release" if value.is_empty() => vec![Input::Release],
        "rightup" if value.is_empty() => vec![Input::RightUp],
        "key" => vec![Input::Key(value.parse().ok()?)],
        "keydown" => vec![Input::KeyDown(value.parse().ok()?)],
        _ => return None,
    })
}

/// The puzzle map's own options.
#[derive(Debug, Default, PartialEq, Eq)]
struct PuzzleOptions {
    script: Option<PathBuf>,
    player: u8,
    step: u8,
    mark: Option<[i32; 2]>,
    origin: Option<[i32; 2]>,
    faction: Option<u16>,
}

/// The window drawn.
#[derive(Debug, PartialEq, Eq)]
enum Window {
    Options(Enabled, Option<u16>),
    Puzzle(PuzzleOptions),
}

/// The command's options: `render`'s, the window and the inputs.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    render: render::Options,
    window: Window,
    inputs: Vec<Input>,
}

impl Options {
    /// Parses the options of the command `command` (`options` or `puzzle`; the module's
    /// documentation): `render`'s, the window's own and `[--input <input>]...`, an input
    /// `move:<x>,<y>`, `press:<x>,<y>`, `click:<x>,<y>`, `right:<x>,<y>`, `release`, `rightup`,
    /// `key:<scan code>` or `keydown:<scan code>`.
    ///
    /// # Errors
    /// An option that does not read.
    pub fn parse(command: &str, args: &[String]) -> Result<Self, String> {
        let mut rest = args.iter();
        let (mut others, mut inputs) = (Vec::new(), Vec::new());
        let (mut enabled, mut hovered) = (Enabled::default(), None);
        let mut puzzle = PuzzleOptions {
            step: STEPS,
            ..PuzzleOptions::default()
        };
        let options = command == "options";
        while let Some(arg) = rest.next() {
            let mut value = || {
                let value = rest.next().map(String::as_str);
                value.ok_or_else(|| format!("{command}: `{arg}` needs a value"))
            };
            let bad = |v: &str| format!("{command}: no `{arg}` of `{v}`");
            match arg.as_str() {
                "--input" => {
                    let v = value()?;
                    inputs.extend(input(v).ok_or_else(|| bad(v))?);
                }
                "--dig" if options => enabled.dig = true,
                "--replay" if options => enabled.replay = true,
                "--hovered" if options => {
                    let v = value()?;
                    hovered = Some(v.parse().map_err(|_| bad(v))?);
                }
                "--script" if !options => puzzle.script = Some(PathBuf::from(value()?)),
                "--player" if !options => {
                    let v = value()?;
                    puzzle.player = v.parse().map_err(|_| bad(v))?;
                }
                "--faction" if !options => {
                    let v = value()?;
                    puzzle.faction = Some(v.parse().map_err(|_| bad(v))?);
                }
                "--step" if !options => {
                    let v = value()?;
                    puzzle.step = v.parse().map_err(|_| bad(v))?;
                }
                "--mark" | "--origin" if !options => {
                    let v = value()?;
                    let place = v.split_once(',').and_then(|(i, j)| {
                        let place: [i32; 2] = [i.parse().ok()?, j.parse().ok()?];
                        Some(place)
                    });
                    let place = Some(place.ok_or_else(|| bad(v))?);
                    if arg == "--mark" {
                        puzzle.mark = place;
                    } else {
                        puzzle.origin = place;
                    }
                }
                _ => others.push(arg.clone()),
            }
        }
        Ok(Self {
            render: render::Options::parse(&others)?,
            window: if options {
                Window::Options(enabled, hovered)
            } else {
                Window::Puzzle(puzzle)
            },
            inputs,
        })
    }
}

/// Runs the command.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    let mut lines = Vec::new();
    let drawn = render::rendered(
        &options.render,
        Some(&mut |laid, batch, screen| {
            let over = (laid, batch, screen);
            match &options.window {
                Window::Options(enabled, hovered) => {
                    over_options((*enabled, *hovered), &options.inputs, over, &mut lines)
                }
                Window::Puzzle(puzzle) => {
                    over_puzzle(options, puzzle, over, &mut lines).map(|()| Mouse::Still)
                }
            }
        }),
    );
    for line in lines {
        println!("{line}");
    }
    match drawn {
        Ok(said) => {
            println!("screens: {said}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("screens: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The still's parts, its decoded assets and its screen.
type Still<'a, 'b> = (&'a Laid<'b>, &'a mut Batch, &'a mut Screen);

/// `draws` drawn over the still.
fn paint(
    draws: &[h3_ui::ui::Draw],
    (laid, batch, screen): (&Laid<'_>, &mut Batch, &mut Screen),
) -> Result<(), String> {
    for item in draws {
        for name in h3_ui::paint::names(item) {
            decode(batch, laid.archives, name)?;
        }
        h3_ui::paint::draw(screen, item, batch, laid.bugs)?;
    }
    Ok(())
}

/// What a choice is called in the lines.
const fn named(choice: Choice) -> &'static str {
    match choice {
        Choice::World => "world",
        Choice::Puzzle => "puzzle",
        Choice::Scenario => "scenario",
        Choice::Dig => "dig",
        Choice::Replay => "replay",
    }
}

/// The adventure options drawn over the still after the inputs.
fn over_options(
    (enabled, hovered): (Enabled, Option<u16>),
    inputs: &[Input],
    (laid, batch, screen): Still<'_, '_>,
    lines: &mut Vec<String>,
) -> Result<Mouse, String> {
    use adventure_options::Answer;
    let viewer = laid.live.viewer;
    let look = &laid.layout.adventure_options;
    let texts = &laid.tables.texts;
    let mut open = adventure_options::Open::new(look, texts, (viewer, enabled), hovered, laid.bugs);
    let key = |code: u8| format!("scan {code}");
    for input in inputs {
        let answers = match *input {
            Input::Move(at) => vec![open.moved(at)],
            Input::Press(at) => vec![open.press(at)],
            Input::Release => vec![open.release()],
            Input::Right(at) => vec![open.right_press(at)],
            Input::RightUp => vec![open.right_release()],
            Input::Key(code) => vec![open.key(code, &key(code)), open.key_up(&key(code))],
            Input::KeyDown(code) => vec![open.key(code, &key(code))],
        };
        for answer in answers {
            match answer {
                Answer::Nothing | Answer::Changed => {}
                Answer::Help(text) => {
                    let message = &laid.layout.message;
                    for font in [&message.font, &message.caption_font] {
                        decode(batch, laid.archives, font)?;
                    }
                    open.hold(popup(batch, message, (text, None), (viewer, laid.bugs))?);
                }
                Answer::Closed(choice) => {
                    lines.push(choice.map_or_else(
                        || "closed".to_owned(),
                        |choice| format!("chosen {}", named(choice)),
                    ));
                    return Ok(Mouse::Still);
                }
            }
        }
    }
    let said = open
        .hovered()
        .map_or("none".to_owned(), |id| id.to_string());
    lines.push(format!("hovered {said}"));
    paint(
        &open.draws(&laid.layout.player_palette),
        (laid, batch, screen),
    )?;
    Ok(match open.cursor() {
        _ if open.popup().is_some() => Mouse::Hidden,
        Some(frame) => Mouse::Default(frame),
        None => Mouse::Still,
    })
}

/// The puzzle the game the map begins tells `own`'s player after its script, and the key of its
/// faction with the faction's record.
fn told(
    options: &Options,
    own: &PuzzleOptions,
    rules: &h3_game::GameRuleset,
) -> Result<(Puzzle, String), String> {
    let mut game = play::begin(options.render.map_file(), None, (SEED, UNLIMITED), rules)?;
    if let Some(faction) = own.faction {
        let player = game.setup.players.get_mut(usize::from(own.player));
        let player = player.ok_or_else(|| format!("no player {}", own.player))?;
        let faction = FactionId::from_raw(faction);
        player.start.factions = FactionSet::EMPTY.with(faction);
        player.start.choice = Some(FactionChoice::Fixed(faction));
    }
    let mut hot = HotSeat::start(&game, rules)?;
    if let Some(path) = &own.script {
        let named = |e: String| format!("{}: {e}", path.display());
        let text = fs::read_to_string(path).map_err(|e| named(e.to_string()))?;
        let lines = script::parse(&text).map_err(|e| named(e.clone()))?;
        script::play(&mut hot, &lines).map_err(named)?;
    }
    let puzzle = match hot.query(PlayerId::new(own.player), GameQuery::Puzzle) {
        Some(GameAnswer::Puzzle {
            puzzle: Some(puzzle),
        }) => puzzle,
        other => return Err(format!("no puzzle of player {}: {other:?}", own.player)),
    };
    let factions = &hot.manifest().keys.factions;
    let key = factions.get(usize::from(puzzle.faction)).cloned();
    let key = key.ok_or_else(|| format!("no faction {}", puzzle.faction))?;
    Ok((puzzle, key))
}

/// The puzzle map drawn over the still after the inputs.
fn over_puzzle(
    options: &Options,
    own: &PuzzleOptions,
    (laid, batch, screen): Still<'_, '_>,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    use puzzle::Answer;
    let rules = h3_battle_client::maps::rules()?;
    let (puzzle, key) = told(options, own, &rules)?;
    lines.push(format!(
        "puzzle {} of {}, {}",
        puzzle.visited,
        puzzle.obelisks,
        puzzle.pieces.0.count_ones()
    ));
    let known = (laid.tables, laid.layout);
    let art = match puzzle::art(&puzzle).map_err(|e| e.to_string())? {
        Some(art) => {
            let defs: Vec<String> = art.art.templates.iter().map(|t| t.def.clone()).collect();
            let shapes = files::load_shapes(laid.archives, &defs)?;
            Some((art, shapes))
        }
        None => None,
    };
    let faction = FactionId::from_raw(puzzle.faction);
    let record = rules.towns().town(faction).ok_or("no town record")?;
    let mut facts = Facts::new(&puzzle, (&key, &record.puzzle), art, known, laid.bugs)?;
    facts.mark = own.mark;
    if let Some([left, top]) = own.origin {
        // The objects' phases as the still's live part has them.
        let still = laid.art.objects.iter().zip(&laid.live.objects).enumerate();
        let still: Vec<_> = still
            .filter_map(|(i, (object, live))| {
                let a = object.anchor;
                let def = &h3_map_view::objects::template(laid.art, i)?.def;
                let at = [i32::from(a.x) - left, i32::from(a.y) - top];
                Some((at, def.as_str(), live.phase))
            })
            .collect();
        facts.phases(|at, def| {
            (still.iter())
                .find(|s| s.0 == at && s.1 == def)
                .map(|s| s.2)
        });
    }
    let look = &laid.layout.puzzle;
    let viewer = laid.live.viewer;
    let mut open = puzzle::Open::new(look, &laid.tables.texts, viewer, laid.bugs);
    let moment = (viewer, laid.live.moment);
    let picture =
        Picture::new(&facts, &open, known, moment, laid.bugs).map_err(|e| e.to_string())?;
    for name in picture.names() {
        decode(batch, laid.archives, &name)?;
    }
    let canvas = Canvas::new(screen, &picture, batch, look).map_err(|e| e.to_string())?;
    let key = |code: u8| format!("scan {code}");
    for input in &options.inputs {
        let answers = match *input {
            Input::Move(at) => vec![open.moved(at)],
            Input::Press(at) => vec![open.press(at)],
            Input::Release => vec![open.release()],
            Input::Right(_) => Vec::new(),
            Input::RightUp => vec![open.right_release()],
            Input::Key(code) => vec![open.key(code, &key(code)), open.key_up(&key(code))],
            Input::KeyDown(code) => vec![open.key(code, &key(code))],
        };
        if answers.contains(&Answer::Closed) {
            lines.push("closed".into());
            return Ok(());
        }
    }
    *screen = canvas.screen(own.step);
    paint(
        &open.button(&laid.layout.player_palette),
        (laid, batch, screen),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(command: &str, text: &str) -> Result<Options, String> {
        let args: Vec<String> = text.split_whitespace().map(String::from).collect();
        Options::parse(command, &args)
    }

    #[test]
    fn the_options_are_render_s_with_the_window_s_own() {
        let options = parse(
            "options",
            "map.h3m --view 1,2 --dig --hovered 200 --input click:300,150 --input right:1,2 \
             --input rightup --input key:47 --input keydown:1 --input move:3,4 --input press:5,6 \
             --input release",
        )
        .unwrap();
        let enabled = Enabled {
            dig: true,
            replay: false,
        };
        assert_eq!(options.window, Window::Options(enabled, Some(200)));
        assert_eq!(
            options.inputs,
            [
                Input::Press([300, 150]),
                Input::Release,
                Input::Right([1, 2]),
                Input::RightUp,
                Input::Key(47),
                Input::KeyDown(1),
                Input::Move([3, 4]),
                Input::Press([5, 6]),
                Input::Release,
            ]
        );
        let puzzle = parse(
            "puzzle",
            "map.h3m --view 1,2 --script s.txt --player 1 --step 3 --mark 9,8 --origin -7,2 \
             --faction 4",
        );
        assert_eq!(
            puzzle.unwrap().window,
            Window::Puzzle(PuzzleOptions {
                script: Some(PathBuf::from("s.txt")),
                player: 1,
                step: 3,
                mark: Some([9, 8]),
                origin: Some([-7, 2]),
                faction: Some(4),
            })
        );
        let replay = parse("options", "map.h3m --view 1,2 --replay").unwrap();
        assert!(matches!(replay.window, Window::Options(e, None) if e.replay && !e.dig));
        for (command, refused) in [
            ("options", "map.h3m --view 1,2 --hovered x"),
            ("options", "map.h3m --view 1,2 --step 3"),
            ("options", "map.h3m --view 1,2 --input wave:1"),
            ("options", "map.h3m --view 1,2 --input click:1"),
            ("options", "map.h3m --view 1,2 --input"),
            ("puzzle", "map.h3m --view 1,2 --dig"),
            ("puzzle", "map.h3m --view 1,2 --player x"),
            ("puzzle", "map.h3m --view 1,2 --step x"),
            ("puzzle", "map.h3m --view 1,2 --mark 9"),
            ("puzzle", "map.h3m --view 1,2 --origin x,1"),
            ("puzzle", "map.h3m"),
        ] {
            assert!(parse(command, refused).is_err(), "{command} {refused}");
        }
    }
}
