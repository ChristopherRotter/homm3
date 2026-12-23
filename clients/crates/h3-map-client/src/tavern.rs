//! `tavern`: the tavern dialog drawn from the engine's view (E24 M6 T6c1b,
//! `docs/epics/E24-design-m6.md` §6.34), for its recordings (`h3map.py tavern`, the runbook's "The
//! tavern"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero stepped one tile onto a map Tavern by the engine's
//! `MoveHero` (`crate::army::stepped`, the engine's `Decision::Tavern`), the rumour the engine tells
//! (`GameQuery::Rumour`) or the one given (`--rumour`, the original's own for the recordings), an
//! offer emptied (`--missing`, the harness's -1 in the original's slot), then the dialog
//! (`h3_map_view::tavern`, in Red's colours) with its inputs at their milliseconds after the
//! opening: the mouse over a point or an item (the status line), a click (pressed and released
//! there), a press and a release apart, the right button pressed and released (an offer's held
//! view-only hero screen, the clip paused), a key pressed and released. Each input over a point
//! moves the mouse there first.
//!
//! The engine's two offers first (`offer <slot> <type> <experience> <mana> <creature>:<count>...`,
//! the creatures by their original numbers: the harness writes them into the original's game,
//! whose own draw differs) and the rumour (`rumour <kind>`). Each shot (`--shot <ms>`) drawn alone
//! on a black screen in the original's profile into `<out>/ours-<ms>.png`, its lines `shot <ms>`,
//! the boxes (`box <x> <y> <width> <height>`, the dialog's, then a held screen's), the status line
//! as the dialog holds it and as the screen shows it, the clip's frame and the selected slot; once
//! the dialog closed `shot <ms> closed`, the Thieves' Guild's window over it (E24 M6 T9: the
//! guild's button or T, until Enter, its Exit's key) `shot <ms> guild`; the closing answer `answer <recruit <slot>|cancel>`.
//! The clip read from the installation's `Data/Video.vid`, else the repository's
//! `original-data/tavern-videos.vid` (the user's `TAVERN.BIK` alone, as the battle's clips'
//! stand-ins); none found: the slot bare. Since E24 M7 T6e2 `--offers` prints the engine's offers
//! and rumour alone, no step and no dialog (a town sequence's `tavern`: the harness writes them
//! into the original's game before a town's Tavern opens).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_assets::palette::Rgb;
use h3_assets::pcx::{Pcx, RgbImage};
use h3_assets::vid::{directory, directory_bytes};
use h3_contracts::PlayerId;
use h3_formats::lod::LodArchive;
use h3_map::Limits;
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::hero::{self, Portraits};
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::tavern;
use h3_protocol::map::game::answer;
use h3_protocol::wire::game::{GameAnswer, GameQuery, LeaderStatistic, Rumour};
use h3_render::Bugs;
use h3_ui::message::MessageBox;
use h3_ui::tavern::{self as ui, Answer, Clip};
use h3_view::clip::Video;

use crate::army;
use crate::creature::begin;
use crate::files;
use h3_battle_client::writes;

/// What an input does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    /// The mouse over a spot.
    Hover(Spot),
    /// The left button pressed and released at a spot.
    Click(Spot),
    /// The left button pressed at a spot.
    Press(Spot),
    /// The right button pressed at a spot.
    RightPress(Spot),
    /// The left button released.
    Release,
    /// The right button released.
    RightRelease,
    /// A key pressed and released, by the original's scan code.
    Key(u16),
}

/// An input at its millisecond after the opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input {
    /// Its millisecond.
    pub at: u32,
    /// What it does.
    pub verb: Verb,
}

/// Where an input points: a point on the screen, or an item's centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A point on the screen.
    At([i32; 2]),
    /// An item's centre by its id.
    Item(u16),
}

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    step: [i8; 2],
    hero: usize,
    inputs: Vec<Input>,
    shots: Vec<u32>,
    missing: Option<usize>,
    rumour: Option<Option<Rumour>>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
    /// The engine's offers and rumour alone, no step and no dialog (E24 M7 T6e2: a town's
    /// sequences write them into the original's game, `h3map.py town-frames`'s `tavern`).
    offers: bool,
}

/// An item by its name: `recruit`, `thieves`, `cancel`, `gold`, `offer:<0|1>`, `title`,
/// `rumour`, `heroes`, `description`, `background`.
fn item(name: &str) -> Option<u16> {
    Some(match name {
        "recruit" => ui::RECRUIT,
        "thieves" => ui::THIEVES,
        "cancel" => ui::CANCEL,
        "gold" => ui::GOLD,
        "offer:0" => ui::PORTRAITS,
        "offer:1" => ui::PORTRAITS + 1,
        "title" => ui::TITLE,
        "rumour" => ui::RUMOUR,
        "heroes" => ui::HEROES,
        "description" => ui::DESCRIPTION,
        "background" => ui::BACKGROUND,
        _ => return None,
    })
}

/// A spot by its text: an item's name or `<x>,<y>` on the screen.
fn spot(text: &str) -> Result<Spot, String> {
    if let Some(id) = item(text) {
        return Ok(Spot::Item(id));
    }
    let number = |v: &str| {
        v.parse::<i32>()
            .map_err(|_| format!("tavern: `{text}` is no spot"))
    };
    match text.split(',').collect::<Vec<_>>()[..] {
        [x, y] => Ok(Spot::At([number(x)?, number(y)?])),
        _ => Err(format!("tavern: `{text}` is no spot")),
    }
}

/// An input by its text: `<ms>:hover:<spot>`, `<ms>:click:<spot>`, `<ms>:press:<spot>`,
/// `<ms>:rpress:<spot>`, `<ms>:release`, `<ms>:rrelease`, `<ms>:key:<enter|escape|t>`.
///
/// # Errors
/// A text not understood.
pub fn input(text: &str) -> Result<Input, String> {
    let bad = || format!("tavern: `{text}` is no input");
    let (at, rest) = text.split_once(':').ok_or_else(bad)?;
    let at = at.parse::<u32>().map_err(|_| bad())?;
    let verb = match rest {
        "release" => Verb::Release,
        "rrelease" => Verb::RightRelease,
        _ => {
            let (verb, arg) = rest.split_once(':').ok_or_else(bad)?;
            match verb {
                "hover" => Verb::Hover(spot(arg)?),
                "click" => Verb::Click(spot(arg)?),
                "press" => Verb::Press(spot(arg)?),
                "rpress" => Verb::RightPress(spot(arg)?),
                "key" => Verb::Key(match arg {
                    "enter" => 0x1C,
                    "escape" => 0x01,
                    "t" => 0x14,
                    other => return Err(format!("tavern: no key `{other}`")),
                }),
                _ => return Err(bad()),
            }
        }
    };
    Ok(Input { at, verb })
}

/// `rumour`, the engine's without a session, with the text of the map file `bytes` where it is the
/// map's own (play's comes with it, the session's `MapTexts::rumours`).
pub(crate) fn own(rumour: Rumour, bytes: &[u8]) -> Rumour {
    let Rumour::Map { index, .. } = rumour else {
        return rumour;
    };
    let raw = h3_map::read(bytes, &Limits::default()).ok();
    let texts = raw.and_then(|raw| h3_map::texts(&raw).ok());
    let text = texts.and_then(|t| t.rumours.into_iter().nth(index.into()));
    Rumour::Map { index, text }
}

/// A rumour by its text: `none`, `text:<row>`, `map:<index>`,
/// `leader:<obelisks|artifacts|army|income>:<player>`, `region:<region>:<surface|underground>`,
/// `terrain:<handle>`.
///
/// # Errors
/// A text not understood.
pub fn rumour(text: &str) -> Result<Option<Rumour>, String> {
    let bad = || format!("tavern: `{text}` is no rumour");
    let number = |v: &str| v.parse::<u16>().map_err(|_| bad());
    let small = |v: &str| v.parse::<u8>().map_err(|_| bad());
    let parts: Vec<&str> = text.split(':').collect();
    Ok(Some(match parts[..] {
        ["none"] => return Ok(None),
        ["text", row] => Rumour::Text { row: number(row)? },
        ["map", index] => Rumour::Map {
            index: number(index)?,
            text: None,
        },
        ["leader", statistic, player] => Rumour::Leader {
            statistic: match statistic {
                "obelisks" => LeaderStatistic::Obelisks,
                "artifacts" => LeaderStatistic::Artifacts,
                "army" => LeaderStatistic::Army,
                "income" => LeaderStatistic::Income,
                _ => return Err(bad()),
            },
            player: small(player)?,
        },
        ["region", region, level] => Rumour::GrailRegion {
            region: small(region)?,
            underground: match level {
                "surface" => false,
                "underground" => true,
                _ => return Err(bad()),
            },
        },
        ["terrain", terrain] => Rumour::GrailTerrain {
            terrain: number(terrain)?,
        },
        _ => return Err(bad()),
    }))
}

impl Options {
    /// Parses `<situation.toml> --offers` (the engine's offers and rumour alone, E24 M7 T6e2) or
    /// `<situation.toml> --step <up|down|left|right> --out <dir> [--hero <k>] [--input
    /// <input>]... [--shot <ms>]... [--missing <slot>] [--rumour <rumour>] [--install <dir>] [--map
    /// <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut step, mut hero, mut inputs, mut shots) =
            (None, None, 0, Vec::new(), Vec::new());
        let (mut missing, mut told) = (None, None);
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut offers = false;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            if arg == "--offers" {
                offers = true;
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("tavern: `{arg}` needs a value"))?;
            let number = |what: &str| {
                value
                    .parse::<u32>()
                    .map_err(|_| format!("tavern: `{what} {value}` is no number"))
            };
            match arg.as_str() {
                "--step" => {
                    step = Some(army::step(value).map_err(|e| e.replace("army", "tavern"))?);
                }
                "--hero" => hero = usize::try_from(number("--hero")?).unwrap_or(usize::MAX),
                "--input" => inputs.push(input(value)?),
                "--shot" => shots.push(number("--shot")?),
                "--missing" => {
                    missing = Some(match value.as_str() {
                        "0" => 0,
                        "1" => 1,
                        _ => return Err(format!("tavern: `--missing {value}` is no slot")),
                    });
                }
                "--rumour" => told = Some(rumour(value)?),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("tavern: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("tavern: which situation?")?,
            step: match step {
                Some(step) => step,
                None if offers => [0, 0],
                None => return Err("tavern: --step is required".into()),
            },
            hero,
            inputs,
            shots,
            missing,
            rumour: told,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: match out {
                Some(out) => out,
                None if offers => PathBuf::new(),
                None => return Err("tavern: --out is required".into()),
            },
            offers,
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
            eprintln!("tavern: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The video archives a clip is looked up in, in order: the installation's `Data/Video.vid`,
/// else the repository's stand-in of the tavern's clip (E24 M6 T6c1b).
pub(crate) fn archives_of(install: &Path) -> Vec<PathBuf> {
    let data = crate::sounds::find_ci(install, "Data").unwrap_or_else(|_| install.join("Data"));
    crate::sounds::find_ci(&data, "Video.vid").map_or_else(
        |_| vec![h3_battle_client::assets::original_data().join("tavern-videos.vid")],
        |p| vec![p],
    )
}

/// The bytes of the clip `name` (ignoring case) in the first of `archives` that holds it.
pub(crate) fn clip_bytes(archives: &[PathBuf], name: &str) -> Option<Vec<u8>> {
    archives.iter().find_map(|path| {
        let mut file = File::open(path).ok()?;
        let len = u32::try_from(file.metadata().ok()?.len()).ok()?;
        let mut count = [0; 4];
        file.read_exact(&mut count).ok()?;
        let size = directory_bytes(&count)
            .filter(|&n| u64::try_from(n).is_ok_and(|n| n <= u64::from(len)))?;
        let mut head = vec![0; size];
        file.seek(SeekFrom::Start(0)).ok()?;
        file.read_exact(&mut head).ok()?;
        let entry = directory(&head, len)
            .ok()?
            .into_iter()
            .find(|e| e.name.eq_ignore_ascii_case(name))?;
        let mut bytes = vec![0; usize::try_from(entry.size).ok()?];
        file.seek(SeekFrom::Start(u64::from(entry.offset))).ok()?;
        file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    })
}

/// A frame of 5-6-5 pixels as a 24-bit picture whose truncation to the screen gives them back.
pub(crate) fn picture(video: &Video, frame: usize) -> Option<Pcx> {
    let pixels = video.frames.get(frame)?;
    let rgb = pixels
        .iter()
        .map(|&p| Rgb {
            r: u8::try_from((p >> 11) << 3).unwrap_or(0),
            g: u8::try_from(((p >> 5) & 63) << 2).unwrap_or(0),
            b: u8::try_from((p & 31) << 3).unwrap_or(0),
        })
        .collect();
    Some(Pcx::Rgb(RgbImage {
        width: u32::try_from(video.width).ok()?,
        height: u32::try_from(video.height).ok()?,
        pixels: rgb,
    }))
}

/// The point on the screen of `spot` in the dialog: an item's centre, or the point.
fn point(open: &ui::Open, spot: Spot) -> Result<[i32; 2], String> {
    match spot {
        Spot::At(at) => Ok(at),
        Spot::Item(id) => {
            let [px, py] = open.window.dialog.place;
            open.window
                .dialog
                .item(id)
                .and_then(h3_ui::ui::Item::area)
                .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
                .ok_or_else(|| format!("no item {id}"))
        }
    }
}

/// The sprite, font or picture `name` decoded from `archives` into `batch`, unless it is there.
fn load(batch: &mut Batch, archives: &[LodArchive<'_>], name: &str) -> Result<(), String> {
    let name = name.to_ascii_uppercase();
    if batch.sprite(&name).is_some()
        || batch.font(&name).is_some()
        || batch.picture(&name).is_some()
    {
        return Ok(());
    }
    let (_, data) = files::find(archives, &name)?.ok_or(format!("{name}: in no archive"))?;
    batch.add(&name, &data).map_err(|e| e.to_string())
}

/// The dialog as the inputs leave it: open with what shows over it, or closed by an answer.
struct Run {
    open: ui::Open,
    held: Option<MessageBox>,
    /// The Thieves' Guild's window over the dialog (E24 M6 T9, design-m6 §6.59).
    guild: bool,
    closed: Option<String>,
}

/// The scan code of Enter, the Thieves' Guild's Exit's key.
const ENTER: u16 = 0x1C;

/// One input to `run` at its millisecond, the held hero screen of a slot made by `held`.
fn give(
    run: &mut Run,
    input: Input,
    held: &dyn Fn(usize) -> Result<MessageBox, String>,
) -> Result<(), String> {
    let open = &mut run.open;
    if run.guild {
        // The guild's window takes them all; its Exit as play's (`crate::tavern_play`).
        if input.verb == Verb::Key(ENTER) {
            run.guild = false;
            open.resume(input.at);
            open.redrawn();
        }
        return Ok(());
    }
    let moved = |open: &mut ui::Open, spot: Spot| -> Result<[i32; 2], String> {
        let at = point(open, spot)?;
        open.moved(at);
        open.hover(at);
        Ok(at)
    };
    let mut answers = Vec::new();
    match input.verb {
        Verb::Hover(spot) => {
            moved(open, spot)?;
        }
        Verb::Click(spot) => {
            let at = moved(open, spot)?;
            answers.push(open.press(at));
            answers.push(open.release());
        }
        Verb::Press(spot) => {
            let at = moved(open, spot)?;
            answers.push(open.press(at));
        }
        Verb::RightPress(spot) => {
            let at = moved(open, spot)?;
            answers.push(open.right_press(at));
        }
        Verb::Release => answers.push(open.release()),
        Verb::RightRelease => {
            if run.held.take().is_some() {
                open.resume(input.at);
            }
            answers.push(open.right_release());
        }
        Verb::Key(code) => {
            let by = format!("{code:#x}");
            answers.push(open.key(code, &by));
            answers.push(open.key_up(&by));
        }
    }
    for answer in answers {
        match answer {
            Answer::Nothing | Answer::Changed => {}
            Answer::Held(slot) => {
                run.open.pause(input.at);
                run.held = Some(held(slot)?);
            }
            Answer::Recruit(slot) => run.closed = Some(format!("recruit {slot}")),
            Answer::Thieves => {
                run.open.pause(input.at);
                run.guild = true;
            }
            Answer::Cancel => run.closed = Some(String::from("cancel")),
        }
        if run.closed.is_some() {
            break;
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "one command's whole course, step by step"
)]
fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    if !options.offers {
        army::stepped(&mut begun, options.step)?;
    }
    let layout = files::load_layout(&options.map)?;
    let map_tables = files::load_tables(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let sources = Sources {
        manifest: &begun.manifest,
        rules: &begun.rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let mut view = begun.view.clone();
    let mut lines = Vec::new();
    for (slot, offer) in view.tavern.iter().enumerate() {
        let Some(offer) = offer else {
            lines.push(format!("offer {slot} none"));
            continue;
        };
        let army = (offer.army.iter())
            .map(|s| {
                let key = (begun.manifest.keys.creatures).get(usize::from(s.creature));
                let number = key
                    .and_then(|k| tables.creatures.get(k))
                    .map_or(u16::MAX, |c| c.original);
                format!("{}:{number}:{}", s.slot, s.count)
            })
            .collect::<Vec<_>>();
        lines.push(format!(
            "offer {slot} {} {} {} {}",
            offer.hero.hero_type,
            offer.hero.experience,
            offer.hero.mana,
            army.join(" ")
        ));
    }
    let told = match answer(
        &begun.state,
        &begun.rules,
        PlayerId::new(0),
        GameQuery::Rumour,
    ) {
        GameAnswer::Rumour { rumour } => rumour,
        _ => None,
    };
    lines.push(format!("rumour {told:?}"));
    if options.offers {
        return Ok(lines);
    }
    let rumour = options.rumour.clone().unwrap_or(told);
    if let Some(slot) = options.missing {
        view.tavern[slot] = None;
    }
    let rumour = rumour.map(|r| own(r, &begun.bytes));
    let text = rumour
        .as_ref()
        .and_then(|r| tavern::rumour(&sources, &view, r, &BTreeMap::new()));
    let portraits = &map_tables.map.status.portraits;
    let (shown, texts) = tavern::of(&sources, &view, (text.as_deref(), false, true), portraits);
    let bugs = Bugs::Original;
    let video = clip_bytes(&archives_of(&options.install), &layout.tavern.clip)
        .and_then(|bytes| Video::decode(&bytes, bugs).ok());
    let clip = video.as_ref().map_or_else(Clip::default, |v| Clip {
        frames: v.frames.len(),
        rate: v.rate,
    });
    let open = tavern::open((&shown, &texts), (&layout.tavern, 0), (clip, bugs));
    let held = |slot: usize| -> Result<MessageBox, String> {
        let facts = tavern::facts(&sources, &view, slot).ok_or("no facts of the tavern hero")?;
        let portraits = Portraits {
            large: &map_tables.map.status.portraits,
            small: &map_tables.map.lists.portraits,
        };
        let screen = hero::tavern(&sources, &view, (slot, facts), (&layout.hero, portraits))
            .ok_or("no screen of the tavern hero")?;
        Ok(hero::layout(&layout.hero, &screen, (0, true), &catalogue))
    };
    let mut run = Run {
        open,
        held: None,
        guild: false,
        closed: None,
    };
    let mut events: Vec<(u32, Option<Input>)> = (options.inputs.iter())
        .map(|i| (i.at, Some(*i)))
        .chain(options.shots.iter().map(|&s| (s, None)))
        .collect();
    // Inputs before the shots of their millisecond, each kind in its given order.
    events.sort_by_key(|(at, input)| (*at, input.is_none()));
    writes::create_dir_all(&options.out).map_err(|e| format!("{}: {e}", options.out.display()))?;
    let mut batch = Batch::default();
    for (at, input) in events {
        if let Some(input) = input {
            if run.closed.is_none() {
                give(&mut run, input, &held)?;
                if let Some(closed) = &run.closed {
                    lines.push(format!("answer {closed}"));
                }
            }
            continue;
        }
        if run.closed.is_some() {
            lines.push(format!("shot {at} closed"));
            continue;
        }
        if run.guild {
            lines.push(format!("shot {at} guild"));
            continue;
        }
        let open = &run.open;
        let frame = open.frame(at);
        if let Some(pcx) = video.as_ref().and_then(|v| picture(v, frame)) {
            batch.add_picture(&open.clip_picture(frame), pcx);
        }
        let mut draws: Vec<Draw> = (open.draws(&layout.player_palette, at).into_iter())
            .map(Draw::Dialog)
            .collect();
        let [x, y] = open.window.dialog.place;
        let [w, h] = ui::SIZE;
        let mut boxes = vec![[x, y, w, h]];
        if let Some(over) = &run.held {
            draws.extend(
                (over
                    .dialog
                    .draws(&over.shown, &layout.player_palette)
                    .into_iter())
                .map(Draw::Dialog),
            );
            let [x, y] = over.dialog.place;
            let size = over.dialog.shadow.unwrap_or([0, 0]);
            boxes.push([x, y, size[0], size[1]]);
        }
        let scene = Scene {
            draws,
            view: None,
            cycles: Vec::new(),
            flags: String::new(),
            bugs,
        };
        for name in batch::names(&scene) {
            load(&mut batch, &archives, &name)?;
        }
        let screen = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
        let png = options.out.join(format!("ours-{at}.png"));
        writes::write(&png, h3_render::png::encode(&screen))
            .map_err(|e| format!("{}: {e}", png.display()))?;
        lines.push(format!("shot {at}"));
        for [x, y, w, h] in boxes {
            lines.push(format!("box {x} {y} {w} {h}"));
        }
        lines.push(format!("status {}", open.status().replace('\n', "\\n")));
        lines.push(format!("screen {}", open.on_screen().replace('\n', "\\n")));
        lines.push(format!("frame {frame}"));
        lines.push(format!(
            "selected {}",
            open.selected()
                .map_or_else(|| "-".to_string(), |s| s.to_string())
        ));
    }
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
            "a.toml --step up --out o --hero 1 --input 10:click:offer:1 --input 20:rpress:offer:0 \
             --input 30:key:escape --input 40:release --input 50:hover:10,20 \
             --input 60:press:recruit --input 70:rrelease --input 80:key:t --input 90:key:enter \
             --shot 100 --missing 0 --rumour text:12 --install i --map m --packs p",
        ))
        .unwrap();
        assert_eq!(o.step, [0, -1]);
        assert_eq!(o.hero, 1);
        assert_eq!(o.inputs.len(), 9);
        assert_eq!(
            o.inputs[0],
            Input {
                at: 10,
                verb: Verb::Click(Spot::Item(ui::PORTRAITS + 1))
            }
        );
        assert_eq!(o.inputs[2].verb, Verb::Key(0x01));
        assert_eq!(o.inputs[4].verb, Verb::Hover(Spot::At([10, 20])));
        assert_eq!(o.shots, [100]);
        assert_eq!(o.missing, Some(0));
        assert_eq!(o.rumour, Some(Some(Rumour::Text { row: 12 })));
        assert!(!o.offers);
        let offers = Options::parse(&args("a.toml --offers")).unwrap();
        assert!(offers.offers);
        assert_eq!((offers.step, offers.out), ([0, 0], PathBuf::new()));
        for bad in [
            "a.toml --out o",
            "a.toml --step up",
            "--step up --out o",
            "a.toml --step north --out o",
            "a.toml --step up --out o --hero x",
            "a.toml --step up --out o --input fly",
            "a.toml --step up --out o --input x:hover:recruit",
            "a.toml --step up --out o --input 1:fly:1",
            "a.toml --step up --out o --input 1:hover:1,2,3",
            "a.toml --step up --out o --input 1:hover:nowhere",
            "a.toml --step up --out o --input 1:key:f1",
            "a.toml --step up --out o --input 1:clickok",
            "a.toml --step up --out o --shot x",
            "a.toml --step up --out o --missing 2",
            "a.toml --step up --out o --rumour what",
            "a.toml --step up --out o --what 1",
            "a.toml --step",
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad}");
        }
        for name in [
            "thieves",
            "cancel",
            "gold",
            "title",
            "rumour",
            "heroes",
            "description",
            "background",
        ] {
            assert!(spot(name).is_ok(), "{name}");
        }
    }

    #[test]
    fn the_rumours_parse() {
        assert_eq!(rumour("none"), Ok(None));
        let own = Rumour::Map {
            index: 2,
            text: None,
        };
        assert_eq!(rumour("map:2"), Ok(Some(own)));
        assert_eq!(
            rumour("leader:army:3"),
            Ok(Some(Rumour::Leader {
                statistic: LeaderStatistic::Army,
                player: 3
            }))
        );
        for (text, statistic) in [
            ("obelisks", LeaderStatistic::Obelisks),
            ("artifacts", LeaderStatistic::Artifacts),
            ("income", LeaderStatistic::Income),
        ] {
            assert_eq!(
                rumour(&format!("leader:{text}:0")),
                Ok(Some(Rumour::Leader {
                    statistic,
                    player: 0
                }))
            );
        }
        assert_eq!(
            rumour("region:8:underground"),
            Ok(Some(Rumour::GrailRegion {
                region: 8,
                underground: true
            }))
        );
        assert_eq!(
            rumour("region:0:surface"),
            Ok(Some(Rumour::GrailRegion {
                region: 0,
                underground: false
            }))
        );
        assert_eq!(
            rumour("terrain:2"),
            Ok(Some(Rumour::GrailTerrain { terrain: 2 }))
        );
        for bad in [
            "text:x",
            "leader:luck:0",
            "leader:army:x",
            "region:1:sky",
            "terrain",
            "",
        ] {
            assert!(rumour(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_frame_as_a_picture_and_the_clips_archives() {
        let video = Video {
            width: 2,
            height: 1,
            rate: [15, 1],
            frames: vec![vec![0xFFFF, 0x0841]],
        };
        let Some(Pcx::Rgb(image)) = picture(&video, 0) else {
            panic!("a 24-bit picture");
        };
        assert_eq!(image.width, 2);
        assert_eq!(
            image.pixels,
            [
                Rgb {
                    r: 248,
                    g: 252,
                    b: 248
                },
                Rgb { r: 8, g: 8, b: 8 }
            ]
        );
        assert!(picture(&video, 1).is_none());
        let none = Path::new("/nowhere");
        assert!(archives_of(none)[0].ends_with("original-data/tavern-videos.vid"));
        assert!(clip_bytes(&[none.join("x.vid")], "Tavern.bik").is_none());
    }
}
