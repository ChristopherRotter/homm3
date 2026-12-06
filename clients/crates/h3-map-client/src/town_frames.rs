//! `town-frames`: the town screen's recorded sequences replayed without the original (E24 M7
//! T2c1; `docs/epics/E24-design-m7.md` §7.13, §7.16), for the comparison with their timelines
//! (`h3map.py drawn`, the runbook's "The town screen's sequences"). A sequence of
//! `<map>/town/sequences.toml`: its live part at the opening's first frame step
//! (`timelines/<id>-live.toml`, a still's kept part) gives the town, its panel and the mouse's
//! point; its situation (`situations/`) the town's name, the screen player's towns and the
//! heroes' names and pictures; since E24 M7 T2c2a the engine's rules (the repository's packs)
//! the growth boxes' parts. Its inputs are played by `h3_map_view::town::sequence` millisecond by
//! millisecond, and the numbers its timeline holds (the frame steps, the counters, the hovered
//! building, the list, the cursor, the topmost dialog, Exit's state) are compared with the
//! recorded `timelines/<id>.txt`: a difference fails. Then the whole screen (the view's last draw,
//! the panel with the status bar's text, the list as scrolled, a pressed button, the resource bar,
//! a box over them, the fade, the cursor: none while a box is held) is written as
//! `<out>/ours/t<ms>.png` at every millisecond from the load on where ours changed or the
//! timeline holds a screen, until the screen's end. Since E24 M7 T2c2b (§7.18) the battle's asset
//! tables and the engine's rules give the town's creatures (a dwelling's popup and hover), and the
//! popups drawn are the description boxes, the kept town's quick view and a dwelling's popup.
//! *Provisional* (the agent's): the command's form.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{Actor, Viewer};
use h3_map::Limits;
use h3_map_view::art::MapArt;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::panels;
use h3_map_view::reach::TownOpened;
use h3_map_view::situation::TownSpec;
use h3_map_view::situation::{Situation, hero_type};
use h3_map_view::status::hero_key;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::dwelling::TownCreatures;
use h3_map_view::town::panel;
use h3_map_view::town::quick;
use h3_map_view::town::sequence::{self, Input, Key, Opening, Screen, Timed, Town};
use h3_map_view::town::shown::TownShown;
use h3_map_view::town::still::Still;
use h3_map_view::town::visit;
use h3_map_view::town::visit::Visited;
use h3_protocol::map::game::{command_to_engine, events, observe};
use h3_protocol::wire::game::{GameCommand, TownCommand};
use h3_render::Bugs;
use h3_ui::text::{Args, Catalogue};
use serde::Deserialize;

use crate::files;
use crate::town::{load_table, load_town_layout};
use crate::town_play;
use crate::town_screen::Kit;

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    id: String,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
    /// Play's facts and boxes in place of the kept ones (E24 M7 T3a2, `--engine`).
    engine: bool,
}

impl Options {
    /// Parses `<id> --out <dir> [--install <dir>] [--map <dir>] [--packs <dir>] [--engine]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut ident, mut install, mut map, mut packs, mut out) = (None, None, None, None, None);
        let mut engine = false;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && ident.is_none() {
                ident = Some(arg.clone());
                continue;
            }
            if arg == "--engine" {
                engine = true;
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("town-frames: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("town-frames: unexpected `{other}`")),
            }
        }
        Ok(Self {
            id: ident.ok_or("town-frames: which sequence?")?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("town-frames: --out is required")?,
            engine,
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
    /// The music asked for recorded (E24 M7 T1b2b; compared since T2c3).
    #[serde(default)]
    music: bool,
    /// The visit's boxes the opening shows (E24 M7 T3a2, design §7.21): in play the engine's
    /// events give them (`h3_map_view::town::visit::boxes`), here the recording's facts, by kind.
    #[serde(default)]
    visit: Vec<VisitEntry>,
}

/// A visit's box as `sequences.toml` writes it: its kind (`vortex`, `stables`, `attack`,
/// `defense`, `power`, `knowledge`, `scholars`) and the Academy's experience `points`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct VisitEntry {
    kind: String,
    points: Option<u32>,
}

/// The visit's box `entry` writes.
fn visited(entry: &VisitEntry) -> Result<Visited, String> {
    Ok(match entry.kind.as_str() {
        "vortex" => Visited::Vortex,
        "stables" => Visited::Stables,
        "attack" => Visited::Primary(0),
        "defense" => Visited::Primary(1),
        "power" => Visited::Primary(2),
        "knowledge" => Visited::Primary(3),
        "scholars" => Visited::Scholars(entry.points.ok_or("the Academy's box without points")?),
        other => return Err(format!("no visit's box `{other}`")),
    })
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
fn hero_names(situation: &Situation, texts: &Catalogue) -> BTreeMap<u8, String> {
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

/// The sequence's kept live parts: at the opening's first frame step (`<id>-live.toml`), then
/// after each change of the town or its heroes (`<id>-live-<n>.toml`, n from 2; E24 M7 T2c3).
fn stills(timelines: &Path, id: &str) -> Result<Vec<Still>, String> {
    let mut stills = Vec::new();
    for n in 1.. {
        let path = if n == 1 {
            timelines.join(format!("{id}-live.toml"))
        } else {
            timelines.join(format!("{id}-live-{n}.toml"))
        };
        if n > 1 && !path.exists() {
            break;
        }
        let still = Still::parse(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
        stills.push(still);
    }
    Ok(stills)
}

/// Play's facts of a sequence's opening (E24 M7 T3a2, `--engine`; design §7.21): the situation
/// `path` begun by the engine as the dialogs' are (`crate::creature::begin`), Red's
/// `TownCommand::Open` of the town at `place` of its list played, the facts from Red's view after
/// it as play builds them (`town_play::Facts::of`) and the visit's boxes from the events Red was
/// told (`h3_map_view::town::visit::boxes`).
fn engine_facts(
    options: &Options,
    path: &Path,
    place: usize,
    (layout, tables, texts): (&AdventureLayout, &ViewArt, &Catalogue),
    battle: &h3_view::tables::Tables,
) -> Result<(town_play::Facts, Vec<Visited>), String> {
    let mut begun = crate::creature::begin(path, (&options.install, &options.packs), 0)?;
    let raw = h3_map::read(&begun.bytes, &Limits::default()).map_err(|e| e.to_string())?;
    let map = MapArt::from_raw(&raw).map_err(|e| e.to_string())?;
    let town = (load_table(&options.map)?, load_town_layout(&options.map)?);
    let sources = town_play::Sources {
        layout,
        tables,
        texts,
        town: &town,
        battle,
        map: &map,
        rules: &begun.rules,
        picks: None,
        bugs: Bugs::Original,
    };
    let opened = TownOpened::Listed(place);
    let id = town_play::opened_town(&begun.view, opened, &sources)
        .ok_or("no town of Red's at the opening's place")?;
    let command = command_to_engine(GameCommand::Town {
        command: TownCommand::Open { town: id },
    })
    .map_err(|e| format!("{e:?}"))?;
    let red = PlayerId::new(0);
    let mut told = Vec::new();
    h3_game::apply(
        &mut begun.state,
        &begun.rules,
        Actor::Player(red),
        command,
        &mut told,
    )
    .map_err(|e| format!("the opening refused: {e:?}"))?;
    let view = observe(&begun.state, &begun.rules, Viewer::Player(red));
    let facts = town_play::Facts::of(&view, opened, &sources, 0)?;
    let events = events(&told, Viewer::Player(red));
    let visited = visit::boxes(&events, facts.heroes, visit::stables(&begun.rules));
    Ok((facts, visited))
}

/// The facts of `ours` that are not `kept`'s, by name.
fn differing(ours: &TownShown, kept: &TownShown) -> Vec<&'static str> {
    let mut names = Vec::new();
    macro_rules! compare {
        ($($field:ident),*) => {
            $(if ours.$field != kept.$field {
                names.push(stringify!($field));
            })*
        };
    }
    compare!(
        faction,
        standing,
        every_built,
        place,
        top,
        pond,
        recruits,
        cells,
        upper,
        lower,
        garrison_hero,
        visitor,
        panel,
        growths,
        creatures,
        quick
    );
    names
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
    let stills = stills(&timelines, &entry.id)?;
    let timeline = read(&timelines.join(format!("{}.txt", entry.id)))?;
    let situation_path = set
        .join("situations")
        .join(format!("{}.toml", entry.situation));
    let situation = Situation::parse(&read(&situation_path)?)
        .map_err(|e| format!("{}: {e}", situation_path.display()))?;
    let red: Vec<&TownSpec> = situation
        .towns
        .iter()
        .filter(|t| t.owner == Some(0))
        .collect();
    let town_spec = situation
        .towns
        .iter()
        .find(|t| t.at == entry.town)
        .ok_or_else(|| format!("no town at {:?}", entry.town))?;

    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let mut kit = Kit::new(
        (load_table(&options.map)?, load_town_layout(&options.map)?),
        (&layout, &tables.map, &texts),
        &archives,
    )?;
    let rules = crate::creature::rules(&options.packs)?;
    // The town's creatures (a dwelling's popup and hover) by the battle's asset tables, the kept
    // town's quick view (E24 M7 T2c2b).
    let battle_tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let names = hero_names(&situation, &texts);
    let name_of = |hero: i32| u8::try_from(hero).ok().and_then(|h| names.get(&h).cloned());
    // Each kept town (E24 M7 T2c3: a switch's new town by its place in Red's list), as the screen
    // shows it (E24 M7 T3a: the facts play takes from the engine's view the same way).
    let kept = stills
        .iter()
        .enumerate()
        .map(|(n, still)| {
            let spec = if n == 0 {
                town_spec
            } else {
                usize::try_from(still.place)
                    .ok()
                    .and_then(|place| red.get(place).copied())
                    .ok_or_else(|| format!("live part {}: its town is not Red's", n + 1))?
            };
            let creatures =
                TownCreatures::of(&rules, &battle_tables, still.faction).unwrap_or_default();
            let panel = still.panel(spec, &red, &tables.map)?;
            let quick = still.quick_view(&panel, quick::silo(&rules, still.faction));
            Ok(still.shown(
                panel,
                (still.growths(&rules), quick),
                creatures,
                [name_of(still.garrison_hero), name_of(still.visitor)],
            ))
        })
        .collect::<Result<Vec<TownShown>, String>>()?;
    // With `--engine` (E24 M7 T3a2) play's facts in place of each kept town's, what differs told.
    let mut notes = Vec::new();
    let engine = if options.engine {
        let place = kept.first().and_then(|k| k.place).unwrap_or(0);
        let given = (&layout, &tables.map, &texts);
        Some(engine_facts(
            options,
            &situation_path,
            place,
            given,
            &battle_tables,
        )?)
    } else {
        None
    };
    let kept = match &engine {
        Some((facts, _)) => kept
            .iter()
            .map(|k| {
                let ours = k
                    .place
                    .and_then(|p| facts.towns.get(p))
                    .ok_or("a kept town not in play's list")?
                    .clone();
                let names = differing(&ours, k);
                // Both written whole beside the frames, to compare by hand.
                for (whose, facts) in [("play", &ours), ("kept", k)] {
                    let path = options.out.join(format!("facts-{whose}-{:?}.txt", k.place));
                    fs::write(&path, format!("{facts:#?}\n"))
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                }
                if !names.is_empty() {
                    notes.push(format!(
                        "place {:?}: play's {} not the kept",
                        k.place,
                        names.join(", ")
                    ));
                }
                Ok(ours)
            })
            .collect::<Result<Vec<TownShown>, String>>()?,
        None => kept,
    };
    let first = stills.first().ok_or("no live part kept")?;
    let date = first.date().ok_or("no date kept")?;
    let resources = panels::resource_bar_of(
        &layout,
        0,
        first.resources().as_ref(),
        date,
        &texts,
        Bugs::Original,
    );
    let bar_draws = match &engine {
        Some((facts, _)) => facts.bar.clone(),
        None => layout
            .resource_bar
            .draws(&resources, &layout.player_palette),
    };
    let towns: Vec<String> = red
        .iter()
        .map(|t| t.name.clone().unwrap_or_default())
        .collect();
    let (dialog, _) = panel::panel(&kit.town, &kept[0].panel.facts(), &texts);
    let musics: Vec<String> = kept
        .iter()
        .map(|k| kit.music(k.faction).to_owned())
        .collect();
    let mut shown_towns = Vec::new();
    for (k, music) in kept.iter().zip(&musics) {
        let (view, map) = kit.view(k)?;
        shown_towns.push(Town {
            view,
            buildings: k.buildings(),
            map,
            place: k.place,
            facts: k.hover(&towns),
            growths: &k.growths,
            pond: k.pond,
            music,
        });
    }
    let mut shown_towns = shown_towns.into_iter();
    let town = shown_towns.next().ok_or("no live part kept")?;
    let mut screen = Screen::open(Opening {
        town,
        after: shown_towns.collect(),
        outlines: entry.outlines != Some(0),
        pointer: first.pointer,
        poll_ms: tables.map.poll_ms,
        bugs: Bugs::Original,
        panel: &dialog,
        bar: &layout.resource_bar,
        towns: towns.len(),
        music: entry.music,
        texts: &texts,
    });
    let visit = match &engine {
        Some((_, visited)) => visited.clone(),
        None => entry
            .visit
            .iter()
            .map(visited)
            .collect::<Result<Vec<_>, _>>()?,
    };
    if options.engine {
        notes.push(format!("play's boxes {visit:?}"));
    }
    screen.visit(town_play::boxes(&visit, &texts));

    let recorded_screens: BTreeSet<u32> = sequence::screens(&timeline)
        .into_iter()
        .filter(|(at, digest)| *at >= sequence::LOAD && digest != "-")
        .map(|(at, _)| at)
        .collect();
    let ours_dir = options.out.join("ours");
    fs::create_dir_all(&ours_dir).map_err(|e| format!("{}: {e}", ours_dir.display()))?;
    let mut written = 0;
    // The last screen composed, without the cursor: a switch's fade out shows it (E24 M7 T2c3).
    let mut last: Option<h3_render::screen::Screen> = None;
    // The quick view of the first kept town alone (no still keeps another's).
    let first_place = kept[0].place;
    let first_quick = kept[0].quick.clone();
    let quick = move |place: usize| (Some(place) == first_place).then(|| first_quick.clone());
    for t in 1..=entry.ms {
        screen.play(&inputs, t).map_err(|e| e.to_string())?;
        if screen.closed.is_some() {
            break;
        }
        if !(recorded_screens.contains(&t) || screen.changes().last() == Some(&t)) {
            continue;
        }
        let k = kept
            .get(screen.taken())
            .ok_or("the screen took more facts than were kept")?;
        let mut pixels = kit.compose(&screen, (k, &quick), &bar_draws, &mut last)?;
        if let Some((cursor, [cx, cy])) = kit.cursor(&screen) {
            cursor.draw(&mut pixels, cx, cy);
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
    let notes: String = notes.iter().map(|n| format!("; {n}")).collect();
    Ok(format!(
        "as recorded to {until} ms; {written} frames{notes}"
    ))
}

#[cfg(test)]
mod tests;
