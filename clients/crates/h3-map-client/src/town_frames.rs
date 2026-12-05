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

use h3_assets::pcx::Pcx;
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::{FORMAT, compose};
use h3_map_view::finds;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::panels;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::situation::TownSpec;
use h3_map_view::situation::{Situation, hero_type};
use h3_map_view::status::hero_key;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::describe;
use h3_map_view::town::dwelling::{self, TownCreatures};
use h3_map_view::town::hover::{self, ClickMap, Side, Zone};
use h3_map_view::town::panel::{self, TownLayout};
use h3_map_view::town::quick::{self, QuickView};
use h3_map_view::town::growth::Growth;
use h3_map_view::town::sequence::{
    self, Input, Key, Opening, Picture as Shown, Popup, Screen, Shows, Timed, Town,
};
use h3_map_view::town::still::{PanelFacts, Still};
use h3_map_view::town::{Table, View};
use h3_render::Bugs;
use h3_ui::cursor::Cursor;
use h3_ui::message::{self, MessageBox, Picture, Style};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, State};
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
    packs: PathBuf,
    out: PathBuf,
}

impl Options {
    /// Parses `<id> --out <dir> [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut ident, mut install, mut map, mut packs, mut out) = (None, None, None, None, None);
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

/// A kept live part's town and what ours reads of it (owned: the replay's [`Town`]s lend them).
struct Kept {
    still: Still,
    facts: PanelFacts,
    growths: Vec<Option<Growth>>,
    creatures: TownCreatures,
    cells: Vec<Option<u32>>,
    garrison_hero: Option<String>,
    visitor: Option<String>,
}

impl Kept {
    /// The hover's facts of the town (the screen player's towns `towns`).
    fn hover<'a>(&'a self, towns: &'a [String]) -> hover::Facts<'a> {
        let still = &self.still;
        let garrison_army = if still.garrison_hero >= 0 {
            &still.garrison_hero_army
        } else {
            &still.garrison
        };
        hover::Facts {
            faction: still.faction,
            standing: &still.standing,
            cells: &self.cells,
            towns,
            top: still.top,
            garrison: Side {
                hero: self.garrison_hero.as_deref(),
                army: Some(garrison_army),
            },
            visitor: Side {
                hero: self.visitor.as_deref(),
                army: (still.visitor >= 0).then_some(&still.visitor_army[..]),
            },
            creatures: &self.creatures,
        }
    }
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
        let still =
            Still::parse(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
        stills.push(still);
    }
    Ok(stills)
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
    let faction = |index: u8| {
        table
            .faction(index)
            .ok_or_else(|| format!("no town table holds the faction {index}"))
    };
    for still in &stills {
        for piece in &faction(still.faction)?.pieces {
            load(&mut batch, &format!("{}.def", piece.def))?;
        }
    }
    let views = {
        let frames = |def: &str| {
            let sprite = batch.sprite(&format!("{def}.def"))?;
            let group = sprite.def.groups.iter().find(|g| g.id == 0)?;
            u32::try_from(group.frames.len()).ok()
        };
        stills
            .iter()
            .map(|k| {
                View::load(&table, k.faction, k.buildings(), &frames).map_err(|e| e.to_string())
            })
            .collect::<Result<Vec<_>, _>>()?
    };
    for piece in views
        .iter()
        .flat_map(|v| &v.pieces)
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
    let maps = views
        .iter()
        .map(|view| ClickMap::build(view, &zones))
        .collect::<Result<Vec<_>, _>>()?;

    let tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let town_layout = load_town_layout(&options.map)?;
    let texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let rules = crate::creature::rules(&options.packs)?;
    // The town's creatures (a dwelling's popup and hover) by the battle's asset tables, the kept
    // town's quick view (E24 M7 T2c2b).
    let battle_tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let names = hero_names(&situation, &texts);
    let name_of = |hero: i32| u8::try_from(hero).ok().and_then(|h| names.get(&h).cloned());
    // Each kept town (E24 M7 T2c3: a switch's new town by its place in Red's list).
    let kept = stills
        .into_iter()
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
            let facts = still.panel(spec, &red, &tables.map)?;
            Ok(Kept {
                facts,
                growths: still.growths(&rules),
                creatures: TownCreatures::of(&rules, &battle_tables, still.faction)
                    .unwrap_or_default(),
                cells: still.cells.iter().map(|&c| u32::try_from(c).ok()).collect(),
                garrison_hero: name_of(still.garrison_hero),
                visitor: name_of(still.visitor),
                still,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let first = kept.first().ok_or("no live part kept")?;
    let quick_view = first
        .still
        .quick_view(&first.facts, quick::silo(&rules, first.still.faction));
    let date = first.still.date().ok_or("no date kept")?;
    let resources = panels::resource_bar_of(
        &layout,
        0,
        first.still.resources().as_ref(),
        date,
        &texts,
        Bugs::Original,
    );
    let bar_draws = layout
        .resource_bar
        .draws(&resources, &layout.player_palette);
    let towns: Vec<String> = red
        .iter()
        .map(|t| t.name.clone().unwrap_or_default())
        .collect();
    let (dialog, _) = panel::panel(&town_layout, &first.facts.facts(), &texts);
    let mut shown_towns = Vec::new();
    for ((k, view), map) in kept.iter().zip(views).zip(maps) {
        shown_towns.push(Town {
            view,
            buildings: k.still.buildings(),
            map,
            place: usize::try_from(k.still.place).ok(),
            facts: k.hover(&towns),
            growths: &k.growths,
            pond: k.still.pond,
            music: &faction(k.still.faction)?.music,
        });
    }
    let mut shown_towns = shown_towns.into_iter();
    let town = shown_towns.next().ok_or("no live part kept")?;
    let mut screen = Screen::open(Opening {
        town,
        after: shown_towns.collect(),
        outlines: entry.outlines != Some(0),
        pointer: first.still.pointer,
        poll_ms: tables.map.poll_ms,
        bugs: Bugs::Original,
        panel: &dialog,
        bar: &layout.resource_bar,
        towns: towns.len(),
        music: entry.music,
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
    // A box's cursor (`crdeflt.def`'s frame 0) and the boxes' fonts.
    load(&mut batch, &cursor_art.default_def)?;
    let hot = cursor_art
        .default_hot
        .map(|h| u32::try_from(h).unwrap_or(0));
    let boxed_cursor = batch
        .sprite(&cursor_art.default_def.to_ascii_uppercase())
        .and_then(|s| Cursor::read(s, 0, (hot[0], hot[1]), FORMAT))
        .ok_or_else(|| format!("{}: no frame 0", cursor_art.default_def))?;
    for name in [
        &layout.message.font,
        &layout.message.caption_font,
        &tables.map.finds.creatures,
    ] {
        load(&mut batch, name)?;
    }
    // A description box's picture: the factions' hall icons (its size the box's measure).
    for k in &kept {
        if let Some(icons) = town_layout.hall_icons.get(usize::from(k.still.faction)) {
            load(&mut batch, icons)?;
        }
    }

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
    for t in 1..=entry.ms {
        screen.play(&inputs, t).map_err(|e| e.to_string())?;
        if screen.closed.is_some() {
            break;
        }
        if !(recorded_screens.contains(&t) || screen.changes().last() == Some(&t)) {
            continue;
        }
        let pixels = match (screen.fading_out(), &last) {
            (Some(shift), Some(old)) => {
                let mut pixels = old.clone();
                h3_view::shell::start::faded(old, &mut pixels, shift);
                pixels
            }
            _ => {
                let k = kept
                    .get(screen.taken())
                    .ok_or("the screen took more facts than were kept")?;
                // The panel of the town the screen shows, the list as it stands
                // (`town_screen_list_update`), then the screen's state over it (the status bar's
                // text, a pressed button, the bars' selection, a switch's arrows).
                let mut now = k.facts.facts();
                (now.list.top, now.list.place) = screen.list();
                let (dialog, mut shown) = panel::panel(&town_layout, &now, &texts);
                screen.over(&mut shown);
                let boxed = match &screen.popup {
                    Some(popup) => {
                        let popups = Popups {
                            layout: &layout,
                            town: &town_layout,
                            tables: &tables.map,
                            texts: &texts,
                            faction: k.still.faction,
                            quick: (usize::try_from(first.still.place).ok(), &quick_view),
                            creatures: &k.creatures,
                            recruits: &k.still.recruits,
                        };
                        Some(popups.dialog(popup, &batch)?)
                    }
                    None => None,
                };
                let draws = screen
                    .drawn
                    .iter()
                    .cloned()
                    .chain(dialog.draws(&shown, &town_layout.player_palette))
                    .chain(bar_draws.iter().cloned())
                    .chain(
                        boxed
                            .iter()
                            .flat_map(|(dialog, shown)| dialog.draws(shown, &layout.player_palette)),
                    );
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
                last = Some(pixels.clone());
                // The fade in's steps with the mouse hidden (`window_manager_state`'s fade), the
                // cursor over the screen once it is whole; none while a box is held
                // (`popup_run_held` hides the mouse), a box's own over an OK box.
                let [cx, cy] = screen.cursor.at;
                match screen.fade() {
                    Some(shift) if shift > 0 => {
                        let from = pixels.clone();
                        h3_view::shell::start::faded(&from, &mut pixels, shift);
                    }
                    // A switch hides the mouse from its input (E24 M7 T2c3).
                    _ if screen.switching() || screen.popup.as_ref().is_some_and(|p| p.held) => {}
                    _ if screen.cursor.kind == sequence::DEFAULT => {
                        boxed_cursor.draw(&mut pixels, cx, cy);
                    }
                    _ => {
                        let frame = usize::from(screen.cursor.frame == sequence::BUSY);
                        cursors[frame].draw(&mut pixels, cx, cy);
                    }
                }
                pixels
            }
        };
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

/// What the popups are drawn from.
struct Popups<'a> {
    /// The map's layout (the message boxes').
    layout: &'a AdventureLayout,
    /// The town screen's (the quick view's and a dwelling's popup's, the hall icons).
    town: &'a TownLayout,
    /// The view's tables (the creatures' portraits, the status window's art).
    tables: &'a ViewArt,
    /// The catalogue.
    texts: &'a Catalogue,
    /// The town's faction.
    faction: u8,
    /// The kept town's place in the list and its quick view.
    quick: (Option<usize>, &'a QuickView),
    /// The town's creatures.
    creatures: &'a TownCreatures,
    /// Its creatures available, by index.
    recruits: &'a [i32],
}

impl Popups<'_> {
    /// The popup `popup` laid out: a message box (`message_box` 0x4F6570 of style 4 while held,
    /// else 1; design §7.17, §7.18: its text, its picture with the DEF's size from `batch` (a
    /// creature's portrait, `finds::picture`, or a building's hall icon captioned with its name),
    /// framed in Red's colours, placed as its press asks, its OK pressed while Enter is down); the
    /// kept town's quick view; a dwelling's popup of the town's creature with its count available.
    fn dialog(&self, popup: &Popup, batch: &Batch) -> Result<(Dialog, h3_ui::ui::Shown), String> {
        match &popup.shows {
            Shows::Message { text, picture, at } => {
                let boxed = self.message(popup, text, *picture, *at, batch)?;
                Ok((boxed.dialog, boxed.shown))
            }
            Shows::Quick(place) => {
                let (kept, quick) = self.quick;
                if kept != Some(*place) {
                    return Err(format!(
                        "no quick view of the list's town {place}: no still keeps it"
                    ));
                }
                let shown = quick::shown(&self.tables.status, quick, self.texts);
                Ok((self.town.quick_view.clone(), shown))
            }
            Shows::Dwelling(index) => {
                let creature = self
                    .creatures
                    .at(*index)
                    .ok_or_else(|| format!("no creature at the index {index}"))?;
                let available = self.recruits.get(usize::from(*index)).copied();
                let available = available.ok_or("no creatures available kept")?;
                Ok(dwelling::popup(
                    &self.town.dwelling,
                    creature,
                    available,
                    0,
                    self.texts,
                ))
            }
        }
    }

    /// The message box of `popup`.
    fn message(
        &self,
        popup: &Popup,
        text: &str,
        picture: Option<Shown>,
        at: [i32; 2],
        batch: &Batch,
    ) -> Result<MessageBox, String> {
        let sized = |def: String, frame: u32, caption: String| -> Result<Picture, String> {
            let sprite = batch
                .sprite(&def.to_ascii_uppercase())
                .ok_or_else(|| format!("{def}: not decoded"))?;
            let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
            Ok(Picture {
                size: [side(sprite.def.width), side(sprite.def.height)],
                def,
                frame,
                caption,
            })
        };
        let picture = match picture {
            Some(Shown::Creature(creature)) => {
                let subtype = i32::try_from(creature).unwrap_or(i32::MAX);
                let shown =
                    finds::picture(&self.tables.finds, self.texts, finds::CREATURE, subtype)
                        .ok_or("no creature's picture")?;
                Some(sized(shown.def, shown.frame, shown.caption)?)
            }
            Some(Shown::Building(building)) => {
                let def = self
                    .town
                    .hall_icons
                    .get(usize::from(self.faction))
                    .ok_or("no hall icons of the faction")?;
                let name = describe::name(self.faction, building, self.texts);
                Some(sized(def.clone(), u32::from(building), name)?)
            }
            None => None,
        };
        let layout = self.layout;
        let font = |name: &str| {
            batch
                .font(&name.to_ascii_uppercase())
                .ok_or_else(|| format!("{name}: not decoded"))
        };
        let fonts = (
            font(&layout.message.font)?,
            font(&layout.message.caption_font)?,
        );
        let style = if popup.held { Style::Popup } else { Style::Ok };
        let mut boxed = message::layout(
            &layout.message,
            fonts,
            text,
            style,
            picture.as_ref(),
            (0, Bugs::Original),
        );
        boxed.place_at(at);
        if popup.ok {
            let state = boxed.shown.state(message::OK);
            boxed.shown.states.insert(
                message::OK,
                State {
                    pressed: true,
                    ..state
                },
            );
        }
        Ok(boxed)
    }
}

#[cfg(test)]
mod tests;
