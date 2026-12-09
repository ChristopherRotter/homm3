//! `meeting`: the meeting's exchange screen drawn from the engine's view as it opens (E24 M6 T4b1,
//! `docs/epics/E24-design-m6.md` §6.16), for its recordings (`h3map.py meeting`, the runbook's
//! "The meeting"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero `--hero <k>` stepped by one tile (`--step`, the engine's
//! `MoveHero`, `crate::army::stepped`) onto another of Red's heroes, the meeting's screen laid out
//! from Red's view (`h3_map_view::meeting::of` and `layout`, in Red's colours; the map a SoD map,
//! as the situations' writer writes them), drawn alone in the original's profile: its box printed
//! (`box <x> <y> <width> <height>`) and the facts it shows, a line per side (`left` the visitor,
//! `right` the visited: `<side> hero <id> primary <four> morale <m> luck <l> mana <points>
//! experience <n> worn <p>:<frame> ... backpack <frames> ...`). The mouse moved over it first
//! (`--input hover:<x>,<y>`, a point on the screen, in order: `h3_map_view::meeting::Open::moved`),
//! the status line's text printed after the facts (`status <text>`). Since T4b2a (design §6.17)
//! the hero screen's inputs (`click:`, `rpress:` held to the end, `rclick:`, `key:<name>`;
//! `crate::hero::input`): a press's box laid out over the screen (`crate::hero::told_box`), a
//! stack's creature dialog held at the hero screen's place, each with its box printed after the
//! screen's; a portrait's press its hero's screen over the meeting (`crate::hero::Run::show`,
//! Dismiss disabled), the inputs after it the hero screen's (`crate::hero::step`) until it closes,
//! then the meeting laid out again from the engine's view; while it shows its boxes printed after
//! the meeting's, and its status line (`hero-status <text>`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_map_view::batch::Batch;
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::hero::{self, Kit, Portraits};
use h3_map_view::meeting::{self, Answer, Open};
use h3_map_view::scene::{Draw, Scene};
use h3_render::Bugs;
use h3_ui::edit::Scan;
use h3_ui::message::{MessageBox, Style};
use h3_ui::stats::Memory;

use crate::army::{step, stepped};
use crate::creature::begin;
use crate::files;
use crate::hero::{Input, Run, input, load, parts, told_box};

/// The command's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The situation (`clients/map/meeting/<id>.toml`).
    pub file: PathBuf,
    /// Red's visiting hero, by its place among Red's heroes in the situation (0 the first).
    pub hero: usize,
    /// The visitor stepped by one tile that way onto the visited hero (the engine's `MoveHero`).
    pub step: [i8; 2],
    /// The installation (the archives, the text tables).
    pub install: PathBuf,
    /// The map client's data folder (the layouts and tables).
    pub map: PathBuf,
    /// The repository's packs.
    pub packs: PathBuf,
    /// The picture written.
    pub out: PathBuf,
    /// The inputs in order (`--input`: the hero screen's, `crate::hero::input`).
    pub inputs: Vec<Input>,
}

impl Options {
    /// Parses `<situation.toml> --step <up|down|left|right> --out <png> [--hero <k>] [--input
    /// <input>]... [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut hero, mut step_by, mut inputs) = (None, 0, None, Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("meeting: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("meeting: `--hero {value}` is no number"))?;
                }
                "--step" => step_by = Some(step(value)?),
                "--input" => inputs.push(
                    input(value)
                        .ok_or_else(|| format!("meeting: `--input {value}` is no input"))?,
                ),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("meeting: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("meeting: which situation?")?,
            hero,
            step: step_by.ok_or("meeting: --step is required")?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("meeting: --out is required")?,
            inputs,
        })
    }
}

/// Runs the command: what it printed, or the failure.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match draw(options) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("meeting: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The facts the screen shows of `meeting`, a line per side.
fn facts(meeting: &meeting::Meeting) -> Vec<String> {
    ["left", "right"]
        .into_iter()
        .zip(&meeting.heroes)
        .map(|(side, screen)| {
            let worn: Vec<String> = screen
                .worn
                .iter()
                .enumerate()
                .filter_map(|(p, f)| f.map(|f| format!("{p}:{f}")))
                .collect();
            let backpack: Vec<String> = screen.backpack.iter().map(u32::to_string).collect();
            let p = screen.primary;
            format!(
                "{side} hero {} primary {} {} {} {} morale {} luck {} mana {} experience {} worn \
                 {} backpack {}",
                screen.hero,
                p[0],
                p[1],
                p[2],
                p[3],
                screen.morale,
                screen.luck,
                screen.mana[0],
                screen.experience,
                worn.join(" "),
                backpack.join(" "),
            )
        })
        .collect()
}

/// The meeting's screen in the engine's view now, laid out (Red's colours, the viewer's: the
/// situations' human; the situations' maps are SoD's).
fn laid(
    run: &Run<'_>,
    layout: &meeting::MeetingLayout,
    hero: (&hero::HeroLayout, Portraits<'_>),
) -> Result<(meeting::Meeting, MessageBox), String> {
    let view = &run.begun.view;
    let shown = meeting::of(run.sources, view, hero)
        .ok_or_else(|| format!("no meeting: {:?}", view.decision.as_ref()))?;
    let window = meeting::layout(layout, &shown, (0, true), run.sources.catalogue);
    Ok((shown, window))
}

/// The meeting's host: the hero screen's run (the boxes' kit, the engine's game), the hero screen
/// a portrait opened while it shows and whether the right button opened it, the meeting's layouts
/// and the pointer's last place.
struct Host<'a, 'b> {
    run: Run<'a>,
    hero: Option<hero::Open>,
    layout: &'b meeting::MeetingLayout,
    shown: (&'b hero::HeroLayout, Portraits<'b>),
    bugs: Bugs,
    point: [i32; 2],
    right: bool,
}

impl Host<'_, '_> {
    /// `answer` played: a box or the creature dialog laid out and given, a portrait's hero
    /// screen shown.
    fn play(&mut self, open: &mut Open, answer: Answer) -> Result<(), String> {
        match answer {
            Answer::Nothing | Answer::Changed => {}
            Answer::Open(opening) => {
                self.run.lines.push(format!("opened {opening:?}"));
                let child = meeting::child(open, &self.run.kit, &self.run.begun.view, opening);
                open.give(child);
            }
            Answer::Hero(side) => {
                let id = open.meeting.heroes[side].hero;
                self.run.lines.push(format!("shown hero {id}"));
                self.hero = Some(self.run.show(id, Memory::new(self.bugs))?);
            }
        }
        Ok(())
    }

    /// `input` given to what shows: the hero screen a portrait opened (at its close the meeting
    /// laid out again from the engine's view, then the mouse's move at the pointer's place, as
    /// the original's: observed, `portrait-exit`), else the meeting (`last` the run's last).
    fn input(&mut self, open: &mut Open, input: Input, last: bool) -> Result<(), String> {
        if let Input::Hover(at)
        | Input::Click(at, _)
        | Input::RightPress(at)
        | Input::RightClick(at) = input
        {
            self.point = at;
        }
        if let Some(screen) = &mut self.hero {
            if crate::hero::step(screen, &mut self.run, input, last)? {
                self.hero = None;
                self.run.lines.push("closed hero".into());
                let (shown, window) = laid(&self.run, self.layout, self.shown)?;
                let texts = self.run.sources.catalogue;
                open.refresh(window, shown, self.right, texts);
                open.moved(self.point, texts);
            }
            return Ok(());
        }
        let texts = self.run.sources.catalogue;
        let answer = match input {
            Input::Hover(at) => {
                open.moved(at, texts);
                Answer::Nothing
            }
            Input::Click(at, _) => {
                open.moved(at, texts);
                let pressed = open.press(at, false, texts);
                self.right = false;
                self.play(open, pressed)?;
                // A hero screen opened at the press (modal) takes the release: nothing.
                if self.hero.is_some() {
                    return Ok(());
                }
                open.release()
            }
            Input::RightPress(at) => {
                if !last {
                    return Err(format!("an input after the right press at {at:?}"));
                }
                open.moved(at, texts);
                open.press(at, true, texts)
            }
            Input::RightClick(at) => {
                open.moved(at, texts);
                let pressed = open.press(at, true, texts);
                self.right = true;
                self.play(open, pressed)?;
                if self.hero.is_some() {
                    return Ok(());
                }
                open.right_release()
            }
            Input::Key(code) => {
                let by = format!("{code:#x}");
                let down = open.key(Scan::plain(code), &by);
                self.play(open, down)?;
                open.key_up(&by)
            }
        };
        self.play(open, answer)
    }
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    stepped(&mut begun, options.step)?;
    let layout = files::load_layout(&options.map)?;
    let map_tables = files::load_tables(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let bugs = Bugs::Original;
    let mut batch = Batch::default();
    let (sizes, question) = parts(&mut batch, &archives, &layout, (&catalogue, bugs))?;
    let manifest = begun.manifest.clone();
    let rules = begun.rules.clone();
    let sources = Sources {
        manifest: &manifest,
        rules: &rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let portraits = Portraits {
        large: &map_tables.map.status.portraits,
        small: &map_tables.map.lists.portraits,
    };
    let told = |told: &hero::Told, style: Style| -> Option<MessageBox> {
        told_box(
            (&archives, &layout.message, &map_tables.map, &catalogue),
            (told, style),
            (0, bugs),
        )
    };
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes,
        question: &question,
        split: &layout.split,
        quick: (&layout.hero_quick_view, &map_tables.map.status),
        told: &told,
        player: 0,
    };
    let visitor = begun.hero;
    // The hero screen a portrait opens: Dismiss disabled (`hero_screen_show`'s edx 1, 0x5B00D6).
    let run = Run::new(
        &mut begun,
        (&sources, kit),
        (&layout.hero, portraits),
        (visitor, true),
    );
    let mut host = Host {
        run,
        hero: None,
        layout: &layout.meeting,
        shown: (&layout.hero, portraits),
        bugs,
        point: [-1, -1],
        right: false,
    };
    let (shown, window) = laid(&host.run, &layout.meeting, (&layout.hero, portraits))?;
    let mut lines = facts(&shown);
    let mut open = Open::new(window, shown, &catalogue, Memory::new(bugs));
    for (k, &input) in options.inputs.iter().enumerate() {
        host.input(&mut open, input, k + 1 == options.inputs.len())?;
    }
    lines.append(&mut host.run.lines);
    let mut boxes = open.boxes();
    lines.push(format!("status {}", open.status()));
    let mut draws = open.draws(&layout.player_palette);
    if let Some(screen) = &host.hero {
        boxes.extend(screen.boxes());
        lines.push(format!("hero-status {}", screen.status()));
        draws.extend(screen.draws(&layout.player_palette));
    }
    for [x, y, w, h] in boxes {
        lines.push(format!("box {x} {y} {w} {h}"));
    }
    let scene = Scene {
        draws: draws.into_iter().map(Draw::Dialog).collect(),
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs,
    };
    for name in h3_map_view::batch::names(&scene) {
        load(&mut batch, &archives, &name)?;
    }
    let screen = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
    write_png(&options.out, &h3_render::png::encode(&screen))?;
    Ok(lines)
}

fn write_png(out: &Path, png: &[u8]) -> Result<(), String> {
    if let Some(dir) = out.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(out, png).map_err(|e| format!("{}: {e}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_options_parse() {
        let o = Options::parse(&args(
            "s.toml --step right --out o.png --hero 1 --input hover:100,20 --install i --map m \
             --packs p --input hover:-3,4",
        ))
        .unwrap();
        assert_eq!(
            (
                o.file, o.hero, o.step, o.install, o.map, o.packs, o.out, o.inputs
            ),
            (
                PathBuf::from("s.toml"),
                1,
                [1, 0],
                PathBuf::from("i"),
                PathBuf::from("m"),
                PathBuf::from("p"),
                PathBuf::from("o.png"),
                vec![Input::Hover([100, 20]), Input::Hover([-3, 4])]
            )
        );
        let o = Options::parse(&args(
            "s.toml --step left --out o.png --input click:1,2 --input rpress:3,4 \
             --input rclick:5,6 --input key:enter",
        ))
        .unwrap();
        assert_eq!(
            o.inputs,
            vec![
                Input::Click([1, 2], false),
                Input::RightPress([3, 4]),
                Input::RightClick([5, 6]),
                Input::Key(h3_ui::edit::RETURN)
            ]
        );
        for wrong in ["press:1,2", "hover", "hover:1", "hover:x,2", "hover:1,y"] {
            assert!(
                Options::parse(&args(&format!(
                    "s.toml --step up --out o.png --input {wrong}"
                )))
                .is_err()
            );
        }
        assert!(Options::parse(&args("s.toml --out o.png")).is_err());
        assert!(Options::parse(&args("--step up --out o.png")).is_err());
        assert!(Options::parse(&args("s.toml --step up")).is_err());
        assert!(Options::parse(&args("s.toml --step up --out o.png --hero x")).is_err());
        assert!(Options::parse(&args("s.toml --step x --out o.png")).is_err());
        assert!(Options::parse(&args("s.toml --step up --out o.png --wrong 1")).is_err());
        assert!(Options::parse(&args("s.toml --step up --out")).is_err());
    }
}
