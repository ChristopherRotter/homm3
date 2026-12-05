//! `town-frames`: the town screen's recorded sequences replayed without the original (E24 M7
//! T2c1; `docs/epics/E24-design-m7.md` §7.13, §7.16), for the comparison with their timelines
//! (`h3map.py drawn`, the runbook's "The town screen's sequences"). A sequence of
//! `<map>/town/sequences.toml`: its live part at the opening's first frame step
//! (`timelines/<id>-live.toml`, a still's kept part) gives the town, its panel and the mouse's
//! point; its situation (`situations/`) the town's name, the screen player's towns and the
//! heroes' names; its inputs are played by `h3_map_view::town::sequence` millisecond by
//! millisecond, and the numbers its timeline holds (the frame steps, the counters, the hovered
//! building, the cursor, the topmost dialog, Exit's state) are compared with the recorded
//! `timelines/<id>.txt`: a difference fails. Then the whole screen (the view's last draw, the
//! panel with the status bar's text and Exit's state, the resource bar, the fade, the cursor) is
//! written as `<out>/ours/t<ms>.png` at every millisecond from the load on where ours changed
//! or the timeline holds a screen, until the screen's end. *Provisional* (the agent's): the
//! command's form.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_assets::pcx::Pcx;
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::{FORMAT, compose};
use h3_map_view::panels;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::situation::{Situation, hero_type};
use h3_map_view::status::hero_key;
use h3_map_view::town::hover::{self, ClickMap, Side, Zone};
use h3_map_view::town::panel::{self, id};
use h3_map_view::town::sequence::{self, Input, Key, Opening, Screen, Timed};
use h3_map_view::town::still::Still;
use h3_map_view::town::{Table, View};
use h3_render::Bugs;
use h3_ui::cursor::Cursor;
use h3_ui::text::Args;
use h3_ui::ui::State;
use serde::Deserialize;

use crate::files;
use crate::town::{load_table, load_town_layout};

/// The screen's size.
const SCREEN: [u32; 2] = [800, 600];

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    id: String,
    install: PathBuf,
    map: PathBuf,
    out: PathBuf,
}

impl Options {
    /// Parses `<id> --out <dir> [--install <dir>] [--map <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut ident, mut install, mut map, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && ident.is_none() {
                ident = Some(arg.clone());
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("town-frames: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("town-frames: unexpected `{other}`")),
            }
        }
        Ok(Self {
            id: ident.ok_or("town-frames: which sequence?")?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            out: out.ok_or("town-frames: --out is required")?,
        })
    }
}

/// Runs the command.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match replay(options) {
        Ok(summary) => {
            println!("town-frames {}: {summary}", options.id);
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("town-frames {}: {message}", options.id);
            ExitCode::FAILURE
        }
    }
}

/// An input as `sequences.toml` writes it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct InputEntry {
    at: u32,
    pointer: Option<[i32; 2]>,
    click: Option<[i32; 2]>,
    press: Option<[i32; 2]>,
    release: Option<[i32; 2]>,
    rpress: Option<[i32; 2]>,
    rrelease: Option<[i32; 2]>,
    keydown: Option<String>,
    keyup: Option<String>,
}

/// A sequence of `sequences.toml` (the fields the replay reads; the harness's own pass by).
#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    situation: String,
    town: [u8; 2],
    ms: u32,
    #[serde(default)]
    inputs: Vec<InputEntry>,
    outlines: Option<u8>,
}

/// The sequences' file.
#[derive(Debug, Deserialize)]
struct Sequences {
    sequence: Vec<Entry>,
}

/// A key's xdotool name as the harness writes it.
fn key(name: &str) -> Result<Key, String> {
    match name {
        "Up" => Ok(Key::Up),
        "Down" => Ok(Key::Down),
        "space" => Ok(Key::Space),
        "Return" => Ok(Key::Return),
        "Escape" => Ok(Key::Escape),
        other => Err(format!("no key `{other}`")),
    }
}

/// An entry's input.
fn input(entry: &InputEntry) -> Result<Timed, String> {
    let given = [
        entry.pointer.map(Input::Pointer),
        entry.click.map(Input::Click),
        entry.press.map(Input::Press),
        entry.release.map(Input::Release),
        entry.rpress.map(Input::RightPress),
        entry.rrelease.map(Input::RightRelease),
        entry
            .keydown
            .as_deref()
            .map(key)
            .transpose()?
            .map(Input::KeyDown),
        entry
            .keyup
            .as_deref()
            .map(key)
            .transpose()?
            .map(Input::KeyUp),
    ];
    let mut inputs = given.into_iter().flatten();
    match (inputs.next(), inputs.next()) {
        (Some(input), None) => Ok(Timed {
            at: entry.at,
            input,
        }),
        _ => Err(format!("the input at {} ms is not one input", entry.at)),
    }
}

/// The names of a situation's heroes by hero type: the map's own, else the type's (the `hero`
/// family's), the type the class's first not taken by an earlier hero.
fn hero_names(situation: &Situation, texts: &h3_ui::text::Catalogue) -> BTreeMap<u8, String> {
    let mut taken: BTreeMap<u8, usize> = BTreeMap::new();
    let mut names = BTreeMap::new();
    for hero in &situation.heroes {
        let nth = taken.entry(hero.class).or_default();
        if let Some(kind) = hero_type(hero.class, *nth) {
            let name = hero
                .name
                .clone()
                .unwrap_or_else(|| texts.text(&hero_key(kind), &Args::new()));
            names.insert(kind, name);
        }
        *nth += 1;
    }
    names
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

#[expect(
    clippy::too_many_lines,
    reason = "the replay's set-up, one step after another"
)]
fn replay(options: &Options) -> Result<String, String> {
    let set = options.map.join("town");
    let sequences: Sequences =
        toml::from_str(&read(&set.join("sequences.toml"))?).map_err(|e| e.to_string())?;
    let entry = sequences
        .sequence
        .iter()
        .find(|e| e.id == options.id)
        .ok_or_else(|| format!("no sequence `{}`", options.id))?;
    let inputs = entry
        .inputs
        .iter()
        .map(input)
        .collect::<Result<Vec<_>, _>>()?;
    let timelines = set.join("timelines");
    let live_path = timelines.join(format!("{}-live.toml", entry.id));
    let kept =
        Still::parse(&read(&live_path)?).map_err(|e| format!("{}: {e}", live_path.display()))?;
    let timeline = read(&timelines.join(format!("{}.txt", entry.id)))?;
    let situation_path = set
        .join("situations")
        .join(format!("{}.toml", entry.situation));
    let situation = Situation::parse(&read(&situation_path)?)
        .map_err(|e| format!("{}: {e}", situation_path.display()))?;
    let red: Vec<_> = situation
        .towns
        .iter()
        .filter(|t| t.owner == Some(0))
        .collect();
    let town_spec = situation
        .towns
        .iter()
        .find(|t| t.at == entry.town)
        .ok_or_else(|| format!("no town at {:?}", entry.town))?;

    let table: Table = load_table(&options.map)?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let mut batch = Batch::default();
    let load = |batch: &mut Batch, name: &str| -> Result<(), String> {
        let name = name.to_ascii_uppercase();
        if batch.sprite(&name).is_some()
            || batch.picture(&name).is_some()
            || batch.font(&name).is_some()
        {
            return Ok(());
        }
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())
    };
    let art = table
        .faction(kept.faction)
        .ok_or_else(|| format!("no town table holds the faction {}", kept.faction))?;
    for piece in &art.pieces {
        load(&mut batch, &format!("{}.def", piece.def))?;
    }
    let frames = |def: &str| {
        let sprite = batch.sprite(&format!("{def}.def"))?;
        let group = sprite.def.groups.iter().find(|g| g.id == 0)?;
        u32::try_from(group.frames.len()).ok()
    };
    let town = kept.buildings();
    let view = View::load(&table, kept.faction, town, &frames).map_err(|e| e.to_string())?;
    for piece in view
        .pieces
        .iter()
        .filter(|p| p.shown && !p.outline.is_empty())
    {
        load(&mut batch, &hover::zone_name(&piece.outline))?;
    }
    let zones = |name: &str| match batch.picture(&name.to_ascii_uppercase())? {
        Pcx::Indexed(image) => Some(Zone {
            width: image.width,
            height: image.height,
            pixels: &image.pixels,
        }),
        Pcx::Rgb(_) => None,
    };
    let map = ClickMap::build(&view, &zones)?;

    let tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let town_layout = load_town_layout(&options.map)?;
    let texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let facts = kept.panel(town_spec, red.len(), &tables.map)?;
    let (dialog, base) = panel::panel(&town_layout, &facts.facts(), &texts);
    let date = kept.date().ok_or("no date kept")?;
    let resources = panels::resource_bar_of(
        &layout,
        0,
        kept.resources().as_ref(),
        date,
        &texts,
        Bugs::Original,
    );
    let bar_draws = layout
        .resource_bar
        .draws(&resources, &layout.player_palette);
    let names = hero_names(&situation, &texts);
    let name_of = |hero: i32| u8::try_from(hero).ok().and_then(|h| names.get(&h).cloned());
    let (garrison_hero, visitor) = (name_of(kept.garrison_hero), name_of(kept.visitor));
    let towns: Vec<String> = red
        .iter()
        .map(|t| t.name.clone().unwrap_or_default())
        .collect();
    let cells: Vec<Option<u32>> = kept.cells.iter().map(|&c| u32::try_from(c).ok()).collect();
    let garrison_army = if kept.garrison_hero >= 0 {
        &kept.garrison_hero_army
    } else {
        &kept.garrison
    };
    let hover_facts = hover::Facts {
        faction: kept.faction,
        standing: &kept.standing,
        cells: &cells,
        towns: &towns,
        top: kept.top,
        garrison: Side {
            hero: garrison_hero.as_deref(),
            army: Some(garrison_army),
        },
        visitor: Side {
            hero: visitor.as_deref(),
            army: (kept.visitor >= 0).then_some(&kept.visitor_army[..]),
        },
    };
    let mut screen = Screen::open(Opening {
        view,
        town,
        map,
        outlines: entry.outlines != Some(0),
        pointer: kept.pointer,
        poll_ms: tables.map.poll_ms,
        bugs: Bugs::Original,
        panel: &dialog,
        bar: &layout.resource_bar,
        towns: towns.len(),
        facts: hover_facts,
        texts: &texts,
    });

    // The cursor's frames (`cradvntr.def`: the busy and the arrow) with their hot spots.
    let cursor_art = &layout.cursor;
    load(&mut batch, &cursor_art.def)?;
    let cursor = |frame: u32| -> Result<Cursor, String> {
        let hot = cursor_art
            .hot
            .get(usize::try_from(frame).unwrap_or(usize::MAX))
            .copied()
            .unwrap_or_default()
            .map(|h| u32::try_from(h).unwrap_or(0));
        batch
            .sprite(&cursor_art.def.to_ascii_uppercase())
            .and_then(|s| Cursor::read(s, frame, (hot[0], hot[1]), FORMAT))
            .ok_or_else(|| format!("{}: no frame {frame}", cursor_art.def))
    };
    let cursors = [cursor(sequence::ARROW)?, cursor(sequence::BUSY)?];

    let recorded_screens: BTreeSet<u32> = sequence::screens(&timeline)
        .into_iter()
        .filter(|(at, digest)| *at >= sequence::LOAD && digest != "-")
        .map(|(at, _)| at)
        .collect();
    let ours_dir = options.out.join("ours");
    fs::create_dir_all(&ours_dir).map_err(|e| format!("{}: {e}", ours_dir.display()))?;
    let mut written = 0;
    for t in 1..=entry.ms {
        screen.play(&inputs, t).map_err(|e| e.to_string())?;
        if screen.closed.is_some() {
            break;
        }
        if !(recorded_screens.contains(&t) || screen.changes().last() == Some(&t)) {
            continue;
        }
        let mut shown = base.clone();
        shown.texts.insert(id::STATUS, screen.status.clone());
        if screen.exit_pressed {
            let state = shown.state(id::EXIT);
            shown.states.insert(
                id::EXIT,
                State {
                    pressed: true,
                    ..state
                },
            );
        }
        let draws = screen
            .drawn
            .iter()
            .cloned()
            .chain(dialog.draws(&shown, &town_layout.player_palette))
            .chain(bar_draws.iter().cloned());
        let scene = Scene {
            draws: draws.map(Draw::Dialog).collect(),
            view: None,
            cycles: Vec::new(),
            flags: String::new(),
            bugs: Bugs::Original,
        };
        for name in batch::names(&scene) {
            load(&mut batch, &name)?;
        }
        let mut pixels = compose(&scene, &batch, SCREEN).map_err(|e| e.to_string())?;
        // The fade in's steps with the mouse hidden (`window_manager_state`'s fade), the cursor
        // over the screen once it is whole.
        match screen.fade() {
            Some(shift) if shift > 0 => {
                let from = pixels.clone();
                h3_view::shell::start::faded(&from, &mut pixels, shift);
            }
            _ => {
                let frame = usize::from(screen.cursor.frame == sequence::BUSY);
                cursors[frame].draw(&mut pixels, screen.cursor.at[0], screen.cursor.at[1]);
            }
        }
        let path = ours_dir.join(format!("t{t:05}.png"));
        fs::write(&path, h3_render::png::encode(&pixels))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        written += 1;
    }
    let until = screen.closed.unwrap_or(entry.ms);
    let lines: Vec<String> = screen
        .lines()
        .iter()
        .map(|(at, kind, value)| format!("{at} {kind} {value}"))
        .collect();
    let path = options.out.join("ours.txt");
    fs::write(&path, lines.join("\n") + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
    let differences = sequence::differences(&sequence::recorded(&timeline), screen.lines(), until);
    if !differences.is_empty() {
        return Err(format!(
            "the timeline is not the recorded one:\n  {}",
            differences.join("\n  ")
        ));
    }
    Ok(format!("as recorded to {until} ms; {written} frames"))
}

#[cfg(test)]
mod tests;
