//! `world`: the view of the world drawn over a still of the adventure screen (E24 M6 T6g,
//! `docs/epics/E24-design-m6.md` §6.46), for its recordings (`h3map.py world`, the runbook's "The
//! view of the world"): `render`'s still (its map, its live part read from the original's memory,
//! its view), then the window `h3_map_view::world` opens over it for `--spell` cast at
//! `--mastery` (none: the plain view), what the spell reveals read off the whole map, and the
//! inputs in their order: the pointer moved, the left button pressed and released at a point, a
//! key pressed and released by the original's scan code. Each drawing's part is printed (`part
//! <columns> <rows> <x> <y> <level>`), the window's close (`closed`, nothing drawn over the still
//! then) and the puzzle map's button (`puzzle`).

use std::process::ExitCode;

use h3_map_view::objects::Shapes;
use h3_map_view::scene::TileIndex;
use h3_map_view::world::{self, Answer, Canvas, Open, Reveals, Showing, Source};
use h3_render::screen::Screen;

use crate::army_play::decode;
use crate::render::{self, Laid};

/// One input, in the order given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Input {
    /// The pointer moved to a point.
    Move([i32; 2]),
    /// The left button pressed there.
    Press([i32; 2]),
    /// The left button released.
    Release,
    /// A key pressed and released.
    Key(u8),
    /// A key pressed.
    KeyDown(u8),
}

/// The command's options: `render`'s, the cast and the inputs.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    render: render::Options,
    spell: Option<(u8, u8)>,
    inputs: Vec<Input>,
}

impl Options {
    /// Parses `render`'s options with `[--spell <3|5> --mastery <0-3>] [--input <input>]...`, an
    /// input `move:<x>,<y>`, `press:<x>,<y>`, `click:<x>,<y>`, `release`, `key:<scan code>` or
    /// `keydown:<scan code>`.
    ///
    /// # Errors
    /// An option that does not read.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut rest = args.iter();
        let mut others = Vec::new();
        let (mut spell, mut mastery, mut inputs) = (None, None, Vec::new());
        while let Some(arg) = rest.next() {
            let mut number = |what: &str, most: u8| {
                (rest.next())
                    .and_then(|v| v.parse::<u8>().ok())
                    .filter(|&v| v <= most)
                    .ok_or_else(|| format!("world: `{what}` takes a number to {most}"))
            };
            match arg.as_str() {
                "--spell" => spell = Some(number("--spell", 69)?),
                "--mastery" => mastery = Some(number("--mastery", 3)?),
                "--input" => {
                    let value = rest.next().ok_or("world: `--input` needs a value")?;
                    let read = input(value).ok_or(format!("world: no input `{value}`"))?;
                    inputs.extend(read);
                }
                _ => others.push(arg.clone()),
            }
        }
        if spell.is_some() != mastery.is_some() {
            return Err("world: --spell and --mastery come together".into());
        }
        Ok(Self {
            render: render::Options::parse(&others)?,
            spell: spell.zip(mastery),
            inputs,
        })
    }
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
        "release" if value.is_empty() => vec![Input::Release],
        "key" => vec![Input::Key(value.parse().ok()?)],
        "keydown" => vec![Input::KeyDown(value.parse().ok()?)],
        _ => return None,
    })
}

/// Runs the command.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    let mut lines = Vec::new();
    let drawn = render::rendered(
        &options.render,
        Some(&mut |laid, batch, screen| {
            over(options, laid, batch, screen, &mut lines).map(|()| render::Mouse::Still)
        }),
    );
    for line in lines {
        println!("{line}");
    }
    match drawn {
        Ok(said) => {
            println!("world: {said}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("world: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The window drawn over `screen` after the inputs (the module's documentation).
fn over(
    options: &Options,
    laid: &Laid<'_>,
    batch: &mut h3_map_view::batch::Batch,
    screen: &mut Screen,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    let live = world::standing(laid.live);
    let index = (0..=u8::MAX)
        .take(laid.art.levels)
        .map(|z| {
            let Laid {
                art,
                shapes,
                tables,
                layout,
                bugs,
                ..
            } = *laid;
            TileIndex::build(art, &live, tables, layout, shapes, z, bugs)
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let shapes: &Shapes = laid.shapes;
    let source = Source {
        art: laid.art,
        live: &live,
        shapes,
        index: &index,
        tables: laid.tables,
        layout: laid.layout,
        told: None,
        beneath: false,
        bugs: laid.bugs,
    };
    let reveals = Reveals::of(options.spell);
    let mut open = Open::new(
        laid.layout,
        laid.tables,
        laid.art,
        (laid.view, live.viewer),
        &laid.tables.texts,
        laid.bugs,
    );
    let mut canvas = Canvas::new(screen);
    let minimap = world::minimap_area(laid.layout);
    let mut draw = |open: &Open, showing: Showing, lines: &mut Vec<String>| {
        let zoom = open.zoom().ok_or("no zoom")?;
        let part = open.part();
        let picture = source
            .picture(part, zoom, reveals)
            .map_err(|e| e.to_string())?;
        for name in picture.names() {
            decode(batch, laid.archives, &name)?;
        }
        lines.push(format!(
            "part {} {} {} {} {}",
            part.tiles[0], part.tiles[1], part.corner.x, part.corner.y, part.corner.z
        ));
        canvas
            .draw(&picture, batch, (showing, minimap))
            .map_err(|e| e.to_string())
    };
    draw(&open, Showing::All, lines)?;
    let key = |code: u8| format!("scan {code}");
    for input in &options.inputs {
        let answers = match *input {
            Input::Move(at) => vec![open.moved(at)],
            Input::Press(at) => vec![open.press(at)],
            Input::Release => vec![open.release()],
            Input::Key(code) => vec![open.key(code, &key(code)), open.key_up(&key(code))],
            Input::KeyDown(code) => vec![open.key(code, &key(code))],
        };
        for answer in answers {
            match answer {
                Answer::Nothing | Answer::Changed => {}
                Answer::Drawn(showing) => draw(&open, showing, lines)?,
                Answer::Puzzle => lines.push("puzzle".into()),
                Answer::Closed => {
                    lines.push("closed".into());
                    return Ok(());
                }
            }
        }
    }
    screen.clone_from(canvas.screen());
    for item in open.draws(&laid.layout.player_palette) {
        for name in h3_ui::paint::names(&item) {
            decode(batch, laid.archives, name)?;
        }
        h3_ui::paint::draw(screen, &item, batch, laid.bugs)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Options, String> {
        let args: Vec<String> = text.split_whitespace().map(String::from).collect();
        Options::parse(&args)
    }

    #[test]
    fn the_options_are_render_s_with_the_cast_and_the_inputs() {
        let options = parse(
            "map.h3m --view 1,2 --spell 3 --mastery 2 --input click:700,60 --input key:2 \
             --input press:1,2 --input move:3,4 --input release --input keydown:1",
        )
        .unwrap();
        assert_eq!(options.spell, Some((3, 2)));
        assert_eq!(
            options.inputs,
            [
                Input::Press([700, 60]),
                Input::Release,
                Input::Key(2),
                Input::Press([1, 2]),
                Input::Move([3, 4]),
                Input::Release,
                Input::KeyDown(1),
            ]
        );
        assert_eq!(parse("map.h3m --view 1,2").unwrap().spell, None);
        for refused in [
            "map.h3m --view 1,2 --spell 3",
            "map.h3m --view 1,2 --spell 3 --mastery 4",
            "map.h3m --view 1,2 --input",
            "map.h3m --view 1,2 --input click:7",
            "map.h3m --view 1,2 --input wave:7",
            "map.h3m",
        ] {
            assert!(parse(refused).is_err(), "{refused}");
        }
    }
}
