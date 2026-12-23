//! `book`: the map's spell book opened by the cast button (E24 M6 T5c1,
//! `docs/epics/E24-design-m6.md` §6.21), for its recordings (`h3map.py book`, the runbook's "The
//! spell book on the map"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero `--hero <k>` selected and its book opened by the cast
//! button (`h3_map_view::book::Book` with the kind 1: the adventure bookmark), its facts the
//! engine's (`GameState::book_spells`, [`facts`]), then the inputs in order (`--input`, as the hero
//! screen's: `hover:`, `click:`, `rpress:` last alone, `rclick:` at a point on the screen;
//! `key:<name>`, the book's keys `enter`, `escape`, `a`, `c`, `left`, `right`, `up`, `down`), a
//! box a press shows laid out over the book as the hero screen's (`crate::hero::told_box`). Once
//! the book closed `key:c` opens it again (the cast button's hotkey; the book's memory kept); a
//! spell cast closes it (`cast <spell>`: the cast is T5d's). Since E24 M6 T9 (design-m6 §6.58)
//! `--animated` turns the option Animate SpellBook on: a turn plays its clip (`crate::page_turn`),
//! the clock 0 at the first input and stepped by `wait:<ms>` alone, 10 ms a step. Drawn alone on a black screen in the
//! original's profile; printed: each opening's `opened <bookmark> <tab> <page>`, each close's
//! `closed` or `cast <spell>`, then the book's `book`, `places`, `mana` and `status` lines and its
//! boxes (`box <x> <y> <width> <height>`: the book's, then a box over it).

use std::path::PathBuf;
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_map_view::batch::{self, Batch};
use h3_map_view::book::{self, Answer, Book, Clips, Facts};
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::map::game::answer;
use h3_protocol::wire::game::{GameAnswer, GameQuery, MovedArtifact};
use h3_render::Bugs;
use h3_ui::book::{BookLayout, Kind, Memory, Opener};
use h3_ui::message::MessageBox;
use h3_ui::text::Catalogue;

use crate::creature::{Begun, begin};
use crate::files;
use crate::hero::{Input, input, load, told_box};
use crate::page_turn::PageTurns;

/// The command's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The situation (`clients/map/book/<id>.toml`).
    pub file: PathBuf,
    /// Red's hero, by its place among Red's heroes in the situation (0 the first).
    pub hero: usize,
    /// The installation (the archives, the text tables).
    pub install: PathBuf,
    /// The map client's data folder (the layouts and tables).
    pub map: PathBuf,
    /// The repository's packs.
    pub packs: PathBuf,
    /// The picture written.
    pub out: PathBuf,
    /// The inputs in order (`--input`).
    pub inputs: Vec<Step>,
    /// The book's turns animated.
    pub animated: bool,
}

/// An `--input`: the hero screen's, or the clock's steps (E24 M6 T9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The book's.
    Input(Input),
    /// `wait:<ms>`.
    Wait(u32),
}

impl Step {
    /// The step of `text`, if it is one.
    fn read(text: &str) -> Option<Self> {
        match text.strip_prefix("wait:") {
            Some(ms) => ms.parse().ok().map(Self::Wait),
            None => input(text).map(Self::Input),
        }
    }
}

/// The clock's step in a wait, ms (the harness's).
const STEP_MS: u32 = 10;

impl Options {
    /// Parses `<situation.toml> --out <png> [--hero <k>] [--input <input>]... [--animated]
    /// [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut hero, mut inputs) = (None, 0, Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut animated = false;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            if arg == "--animated" {
                animated = true;
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("book: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("book: `--hero {value}` is no number"))?;
                }
                "--input" => inputs.push(
                    Step::read(value)
                        .ok_or_else(|| format!("book: `--input {value}` is no input"))?,
                ),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("book: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("book: which situation?")?,
            hero,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("book: --out is required")?,
            inputs,
            animated,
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
            eprintln!("book: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The book's facts of Red's hero `hero` in `begun`'s game: the engine's book
/// (`GameState::book_spells`, as `GameAnswer::Book` gives it on the wire) as `layout` shows it
/// (`h3_map_view::book::facts`), its artifacts as the window under it holds them (`moved`: the
/// Altar's, `h3_game::book_with`); none for a hero not Red's (the hero screen's too).
pub(crate) fn facts(
    begun: &Begun,
    sources: &Sources<'_>,
    (hero, moved): (u16, Vec<MovedArtifact>),
    layout: &BookLayout,
) -> Option<Facts> {
    let asked = GameQuery::Book { hero, moved };
    let answer = answer(&begun.state, &begun.rules, PlayerId::new(0), asked);
    let GameAnswer::Book {
        spells: Some(wire), ..
    } = answer
    else {
        return None;
    };
    book::facts(sources, &begun.view, hero, &wire, layout)
}

/// What the book shows, as printed: its bookmark, tab and page.
pub(crate) fn shown(book: &Book) -> String {
    let b = &book.showing().book;
    let kind = match b.kind {
        Kind::Combat => "combat",
        Kind::Adventure => "adventure",
    };
    format!("{kind} {} {}", b.tab, b.page)
}

/// The book's lines after the inputs (the hero screen's too): its bookmark, tab and page, its
/// places' spells (`-` an empty one), the hero's spell points and the status line.
pub(crate) fn lines(book: &Book) -> Vec<String> {
    let places: Vec<String> = book
        .showing()
        .page
        .places
        .iter()
        .map(|p| {
            p.as_ref()
                .map_or_else(|| "-".into(), |p| p.handle.to_string())
        })
        .collect();
    vec![
        format!("book {}", shown(book)),
        format!("places {}", places.join(" ")),
        format!("mana {}", book.showing().hero.mana),
        format!("book-status {}", book.status()),
    ]
}

/// Where the book runs: the game's facts, the book's layout and memory, the box's layout and the
/// report's lines.
struct Run<'a> {
    begun: &'a Begun,
    sources: &'a Sources<'a>,
    layout: &'a BookLayout,
    told: &'a dyn Fn(&h3_map_view::hero::Told, h3_ui::message::Style) -> Option<MessageBox>,
    memory: Memory,
    lines: Vec<String>,
    clips: Clips,
}

impl Run<'_> {
    /// The cast button's book of hero `hero` opened (the kind 1).
    fn open(&mut self, hero: u16) -> Result<Book, String> {
        let facts = facts(self.begun, self.sources, (hero, Vec::new()), self.layout)
            .ok_or_else(|| format!("no book of hero {hero}"))?;
        let mut book = Book::open(
            &mut self.memory,
            facts,
            (self.layout, self.sources.catalogue),
            (Opener::Cast, 0),
        );
        book.animate(self.clips);
        self.lines.push(format!("opened {}", shown(&book)));
        Ok(book)
    }

    /// `answer` played through: a box laid out and given, the close or a cast taking the book
    /// away (`shown` none then).
    fn play(&self, shown: &mut Option<Book>, answer: Answer, lines: &mut Vec<String>) {
        let Some(book) = shown else {
            return;
        };
        match answer {
            Answer::Nothing | Answer::Changed => {}
            Answer::Open(told, style) => {
                lines.push(format!("opened box {style:?}"));
                book.give((self.told)(&told, style), style);
            }
            Answer::Closed => {
                lines.push("closed".into());
                *shown = None;
            }
            Answer::Cast(spell) => {
                lines.push(format!("cast {spell}"));
                *shown = None;
            }
        }
    }

    /// `input` given to the book shown (`last` the run's last: a right press comes last alone);
    /// with the book closed, C's key opens it again.
    fn step(
        &mut self,
        shown: &mut Option<Book>,
        (input, last): (Input, bool),
        hero: u16,
    ) -> Result<(), String> {
        let texts = self.sources.catalogue;
        let mut lines = Vec::new();
        let Some(book) = shown else {
            if input == Input::Key(C) {
                *shown = Some(self.open(hero)?);
            }
            return Ok(());
        };
        let memory = &mut self.memory;
        match input {
            Input::Type(_) | Input::Wait(_) => {}
            Input::Hover(at) => {
                book.moved(memory, texts, at);
            }
            Input::Click(at, _) => {
                book.moved(memory, texts, at);
                let pressed = book.press(memory, texts, (at, false));
                self.play(shown, pressed, &mut lines);
                if let Some(book) = shown {
                    // The release's own message hovers too (seen after a clip a press stopped).
                    book.moved(&mut self.memory, texts, at);
                    let released = book.release();
                    self.play(shown, released, &mut lines);
                }
            }
            Input::RightPress(at) | Input::RightClick(at) => {
                if !last && matches!(input, Input::RightPress(_)) {
                    return Err(format!("an input after the right press at {at:?}"));
                }
                book.moved(memory, texts, at);
                let pressed = book.press(memory, texts, (at, true));
                self.play(shown, pressed, &mut lines);
                if let (Some(book), Input::RightClick(_)) = (shown.as_mut(), input) {
                    book.right_release();
                }
            }
            Input::Press(at) => {
                book.moved(memory, texts, at);
                let pressed = book.press(memory, texts, (at, false));
                self.play(shown, pressed, &mut lines);
            }
            Input::Release(at) => {
                book.moved(memory, texts, at);
                let released = book.release();
                self.play(shown, released, &mut lines);
            }
            Input::Key(code) => {
                let by = format!("{code:#x}");
                let down = book.key(memory, texts, (code, &by));
                self.play(shown, down, &mut lines);
                if let Some(book) = shown {
                    let up = book.key_up(&by);
                    self.play(shown, up, &mut lines);
                }
            }
        }
        self.lines.append(&mut lines);
        Ok(())
    }
}

/// C's scan code: the cast button's hotkey on the map, the combat bookmark's in the book.
const C: u8 = 0x2E;

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    let layout = files::load_layout(&options.map)?;
    let map_tables = files::load_tables(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue: Catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let bugs = Bugs::Original;
    let sources = Sources {
        manifest: &begun.manifest,
        rules: &begun.rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let told = |told: &h3_map_view::hero::Told, style| -> Option<MessageBox> {
        told_box(
            (&archives, &layout.message, &map_tables.map, &catalogue),
            (told, style),
            (0, bugs),
        )
    };
    let turns = (options.animated)
        .then(|| PageTurns::read(&crate::page_turn::archives_of(&options.install)));
    let mut run = Run {
        begun: &begun,
        sources: &sources,
        layout: &layout.book,
        told: &told,
        memory: Memory::new(bugs),
        lines: Vec::new(),
        clips: turns
            .as_ref()
            .map_or_else(Clips::default, |t| t.clips(bugs)),
    };
    let hero = begun.hero;
    let mut shown = Some(run.open(hero)?);
    let mut now = 0;
    for (k, &step) in options.inputs.iter().enumerate() {
        let steps = match step {
            Step::Input(input) => {
                run.step(&mut shown, (input, k + 1 == options.inputs.len()), hero)?;
                0
            }
            Step::Wait(ms) => ms / STEP_MS,
        };
        for passed in 0..=steps {
            now += if passed > 0 { STEP_MS } else { 0 };
            if let Some(book) = &mut shown {
                book.tick(now);
            }
        }
    }
    let mut lines = std::mem::take(&mut run.lines);
    let mut draws = Vec::new();
    if let Some(book) = &shown {
        lines.extend(self::lines(book));
        for [x, y, w, h] in book.boxes() {
            lines.push(format!("box {x} {y} {w} {h}"));
        }
        draws = book
            .draws(&layout.player_palette)
            .into_iter()
            .map(Draw::Dialog)
            .collect();
    }
    let scene = Scene {
        draws,
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs,
    };
    let mut batch = Batch::default();
    if let (Some(turns), Some(turn)) = (&turns, shown.as_ref().and_then(Book::turning)) {
        turns.give(&mut batch, turn, (&layout.book, bugs))?;
    }
    for name in batch::names(&scene) {
        if batch.picture(&name).is_none() {
            load(&mut batch, &archives, &name)?;
        }
    }
    let screen = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
    crate::hero::write_png(&options.out, &h3_render::png::encode(&screen))?;
    Ok(lines)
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
            "s.toml --out o.png --hero 1 --input hover:100,20 --install i --map m --packs p \
             --input key:c --animated --input wait:70 --input rpress:7,8",
        ))
        .unwrap();
        assert!(o.animated);
        assert_eq!(
            (o.file, o.hero, o.install, o.map, o.packs, o.out, o.inputs),
            (
                PathBuf::from("s.toml"),
                1,
                PathBuf::from("i"),
                PathBuf::from("m"),
                PathBuf::from("p"),
                PathBuf::from("o.png"),
                vec![
                    Step::Input(Input::Hover([100, 20])),
                    Step::Input(Input::Key(C)),
                    Step::Wait(70),
                    Step::Input(Input::RightPress([7, 8]))
                ]
            )
        );
        for wrong in [
            "s.toml --out o.png --input tap:1,2",
            "s.toml --out o.png --input wait:x",
            "s.toml",
            "--out o.png",
            "s.toml --out",
            "s.toml --out o.png --hero x",
            "s.toml --out o.png --wrong 1",
        ] {
            assert!(Options::parse(&args(wrong)).is_err(), "{wrong}");
        }
    }
}
