//! `creature`: the map's creature dialog drawn from the engine's facts (E24 M6 T1b1 part two,
//! `docs/epics/E24-design-m6.md` §6.1), for its recordings over the original's hero screen
//! (`h3map.py creature`, the runbook's "The creature dialog"): a situation's map written
//! (`crate::situation::map_bytes`), imported and begun by the engine with the repository's packs
//! (Complete's content, the faithful profile), Red's view observed (`HeroInfo::facts`), and Red's
//! hero's stack's dialog opened at the hero screen's place in Red's colours
//! (`h3_map_view::creature::open`) as the hero screen opens it: modal by a left click, its Dismiss
//! offered for an army of more than one stack (0x4DDA0E); held (not modal, neither button) by a
//! right click. Then at most one input: the Dismiss clicked (its question over the dialog), or a
//! right press on morale's or luck's picture (its description held, style 4). The dialog, the
//! question or the description over it, drawn alone on a black screen (the host's masked), in the
//! original's profile; the boxes drawn listed on stdout (`box <x> <y> <width> <height>`, the
//! dialog's first). *Provisional* (the agent's): the command's form.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{BonusChoice, GameSetup, GameState, Viewer};
use h3_map::{Limits, MAP_IMPORT_VERSION};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::{self, HERO_SCREEN, Sources};
use h3_map_view::engine;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::situation::Situation;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::MapIdentity;
use h3_render::Bugs;
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::stats::{self, Memory};
use h3_ui::ui::Item;

use crate::files;
use h3_battle_client::writes;

/// The engine's seed for the game begun (its draws touch nothing the dialog shows of Red's own).
pub(crate) const SEED: u64 = 1;

/// The packs and the profile the game is played by (as the recordings' original: Complete).
const PACKS: [&str; 3] = ["base", "ab", "sod"];
const PROFILE: &str = "base:faithful";

/// The input given after the opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// None: the dialog as it opens.
    None,
    /// The Dismiss clicked: its question over the dialog.
    Dismiss,
    /// A right press held on morale's picture: its description.
    Morale,
    /// The same on luck's.
    Luck,
}

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    slot: u8,
    hero: usize,
    held: bool,
    press: Press,
    shown: Option<[u32; 2]>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

impl Options {
    /// Parses `<situation.toml> --slot <n> --out <png> [--hero <k>] [--held] [--press
    /// dismiss|morale|luck] [--shown <group>,<frame>] [--install <dir>] [--map <dir>] [--packs
    /// <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut slot, mut hero, mut held, mut press, mut shown) =
            (None, None, 0, false, Press::None, None);
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if arg == "--held" {
                held = true;
                continue;
            }
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("creature: `{arg}` needs a value"))?;
            let number = |v: &str| {
                v.parse::<u32>()
                    .map_err(|_| format!("creature: `{arg} {v}` is no number"))
            };
            match arg.as_str() {
                "--slot" => {
                    slot = Some(
                        u8::try_from(number(value)?)
                            .ok()
                            .filter(|s| *s < 7)
                            .ok_or("creature: --slot is 0 to 6")?,
                    );
                }
                "--hero" => hero = usize::try_from(number(value)?).map_err(|e| e.to_string())?,
                "--press" => {
                    press = match value.as_str() {
                        "dismiss" => Press::Dismiss,
                        "morale" => Press::Morale,
                        "luck" => Press::Luck,
                        other => return Err(format!("creature: no press `{other}`")),
                    };
                }
                "--shown" => {
                    let parts: Vec<&str> = value.split(',').collect();
                    let [group, frame] = parts[..] else {
                        return Err("creature: --shown is <group>,<frame>".into());
                    };
                    shown = Some([number(group)?, number(frame)?]);
                }
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("creature: unexpected `{other}`")),
            }
        }
        if held && press != Press::None {
            return Err("creature: a held dialog takes no press".into());
        }
        Ok(Self {
            file: file.ok_or("creature: which situation?")?,
            slot: slot.ok_or("creature: --slot is required")?,
            hero,
            held,
            press,
            shown,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("creature: --out is required")?,
        })
    }
}

/// Runs the command: the boxes drawn printed, or the failure.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match draw(options) {
        Ok(boxes) => {
            for [x, y, w, h] in boxes {
                println!("box {x} {y} {w} {h}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("creature: {message}");
            ExitCode::FAILURE
        }
    }
}

/// A box's place and size on the screen (its shadow left out).
fn rect(message: &MessageBox) -> [i32; 4] {
    let [x, y] = message.dialog.place;
    let [w, h] = message.dialog.shadow.unwrap_or_default();
    [x, y, w, h]
}

/// The centre of the item `id` of `message` on the screen.
fn centre(message: &MessageBox, id: u16) -> Result<[i32; 2], String> {
    let [px, py] = message.dialog.place;
    message
        .dialog
        .items
        .iter()
        .find(|i| i.id() == id)
        .and_then(Item::area)
        .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
        .ok_or_else(|| format!("the dialog has no item {id}"))
}

/// A situation's game begun by the engine in-process for a dialog drawn from Red's view (the
/// creature dialog's, since E24 M6 T1b2 the split dialog's): the rules, the state, Red's view,
/// the game's manifest and Red's hero `hero` (its index in Red's hero list).
pub(crate) struct Begun {
    /// The rules (the repository's packs, faithful).
    pub rules: h3_game::GameRuleset,
    /// The game begun.
    pub state: GameState,
    /// Red's view of it.
    pub view: h3_protocol::wire::game::GameObservation,
    /// The game's manifest.
    pub manifest: h3_protocol::wire::game::GameManifest,
    /// Red's hero's id.
    pub hero: u16,
    /// The map's file as written (gzipped; E24 M7 T3a2: its art, `MapArt::from_raw`).
    pub bytes: Vec<u8>,
}

/// The engine's rules of the repository's packs at `packs` (Complete's, faithful: the recordings'
/// original's), as the dialogs' situations are begun by them (since E24 M7 T2c2a the town screen's
/// replay reads its growth box's parts there too).
pub(crate) fn rules(packs: &Path) -> Result<h3_game::GameRuleset, String> {
    let ids = PACKS.map(String::from);
    h3_files::adventure::load_rules(packs, &ids, PROFILE)
        .map_err(|e| format!("{}: {e}", packs.display()))
}

/// The situation `path`'s map written (the shipped maps and, for objects given by their DEF, the
/// game's templates read from `install`), imported and begun
/// by the engine with the packs of `packs` (Complete's, faithful), Red's view observed; since E24
/// M6 T2a at the difficulty whose human start is the situation's `resources` when one is (the
/// harness writes them into the original's game).
pub(crate) fn begin(
    path: &Path,
    (install, packs): (&Path, &Path),
    hero: usize,
) -> Result<Begun, String> {
    begin_with(path, (install, packs), (hero, SEED), &|_, _| {})
}

/// Red's treasury in the engine's view as the windows' recordings compare it (E24 M6 T2b; since
/// design-m6 §6.71 after an Upgrade too): `treasury <seven amounts>`.
pub(crate) fn treasury(begun: &Begun) -> String {
    let amounts: Vec<String> = begun.view.treasury.iter().map(u32::to_string).collect();
    format!("treasury {}", amounts.join(" "))
}

/// The seats of the original's recorded game in an engine game's `setup` (E24 M7 T9, design-m7
/// §7.104): a single game, Red its one human, every other colour a computer's (a map's import
/// seats a human wherever one may play, which the Thieves' Guild would name so), each with the
/// starting bonus the harness gives every seat (`bonus = "gold"`).
pub(crate) fn single(setup: &mut GameSetup) {
    for player in &mut setup.players {
        player.human = player.colour == 0;
        player.bonus = Some(BonusChoice::Gold);
    }
}

/// What a replay writes into an engine game's setup before it is built ([`begin_with`]): the
/// setup and the game's creature keys by handle.
pub(crate) type KeptSetup<'a> = dyn Fn(&mut GameSetup, &[String]) + 'a;

/// [`begin`] with `kept` applied to the map's setup before the game is built (E24 M7 T6d3,
/// design-m7 §7.52: a town sequence's replay writes the facts the harness wrote into the
/// original's game, its heroes' armies and experience), given the game's creature keys by handle
/// (the manifest's), the game's seed `seed` ([`SEED`]; a sequence's own since E24 M7's leftovers).
pub(crate) fn begin_with(
    path: &Path,
    (install, packs): (&Path, &Path),
    (hero, seed): (usize, u64),
    kept: &KeptSetup<'_>,
) -> Result<Begun, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let situation = Situation::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    // Its objects by their DEF need the game's templates (E24 M6 T1c1: a mine, an event).
    let templates = if situation.needs_templates() {
        files::templates(&files::parse_archives(&files::read_archives(install)?)?)?
    } else {
        Vec::new()
    };
    let bytes = h3_map::writer::gzip(&crate::situation::map_bytes(
        &situation, install, &templates,
    )?);
    let rules = rules(packs)?;
    let raw = h3_map::read(&bytes, &Limits::default()).map_err(|e| e.to_string())?;
    let mut setup = h3_map::import(&raw, &rules).map_err(|e| e.to_string())?;
    // E24 M6 T2a: Red's resources the harness writes into the original's game (`resources`) are
    // the engine's start of the difficulty whose human row they are (the recruit dialog's most).
    if let Some(written) = situation.resources {
        let rows = rules.adventure().starting_resources();
        let same = |row: &[u32]| {
            (0..7).all(|r| i64::from(row.get(r).copied().unwrap_or(0)) == i64::from(written[r]))
        };
        if let Some(d) = rows.iter().position(|row| same(row.human())) {
            setup.difficulty = u8::try_from(d).unwrap_or(setup.difficulty);
        }
    }
    let identity = MapIdentity {
        content_hash: WireU64(engine::content_hash(&bytes)),
        import_version: MAP_IMPORT_VERSION,
    };
    let manifest = manifest(&rules, identity);
    kept(&mut setup, &manifest.keys.creatures);
    let state = GameState::new(&rules, &setup, seed).map_err(|e| e.to_string())?;
    let red = PlayerId::new(0);
    let view = observe(&state, &rules, Viewer::Player(red));
    let hero = *view
        .hero_list
        .get(hero)
        .ok_or_else(|| format!("Red has no hero {hero}"))?;
    Ok(Begun {
        rules,
        state,
        view,
        manifest,
        hero,
        bytes,
    })
}

fn draw(options: &Options) -> Result<Vec<[i32; 4]>, String> {
    let Begun {
        rules,
        view,
        manifest: game_manifest,
        hero,
        ..
    } = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    let stacks = view
        .adventure
        .heroes
        .iter()
        .find(|h| h.id == hero)
        .and_then(|h| h.own.as_ref())
        .map_or(0, |o| o.army.len());

    let layout = files::load_layout(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let mut batch = Batch::default();
    let load = |batch: &mut Batch, name: &str| -> Result<(), String> {
        let name = name.to_ascii_uppercase();
        if batch.sprite(&name).is_some() || batch.font(&name).is_some() {
            return Ok(());
        }
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())
    };
    let described = [
        layout.stats.morale_described.clone(),
        layout.stats.luck_described.clone(),
    ];
    for name in [
        &layout.message.font,
        &layout.message.caption_font,
        &described[0],
        &described[1],
    ] {
        load(&mut batch, name)?;
    }
    let sizes = described.clone().map(|d| {
        batch.sprite(&d.to_ascii_uppercase()).map_or([0, 0], |s| {
            [s.def.width, s.def.height].map(|v| i32::try_from(v).unwrap_or(i32::MAX))
        })
    });
    let bugs = Bugs::Original;
    let fonts = {
        let font = |n: &str| {
            batch
                .font(&n.to_ascii_uppercase())
                .ok_or_else(|| format!("{n}: not decoded"))
        };
        (
            font(&layout.message.font)?,
            font(&layout.message.caption_font)?,
        )
    };
    let question = creature::question(&layout.message, fonts, &catalogue, (0, bugs));
    let sources = Sources {
        manifest: &game_manifest,
        rules: &rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let modal = !options.held;
    let offered = (modal && stacks > 1, None);
    let mut memory = Memory::new(bugs);
    let mut open = creature::open(
        &sources,
        &view,
        ((hero, options.slot).into(), modal, offered),
        (&layout.stats, HERO_SCREEN, 0, sizes),
        question,
        &mut memory,
    )
    .ok_or_else(|| format!("no stack in slot {} of Red's hero {hero}", options.slot))?;
    let mut boxes = vec![open.modal.open.message.clone()];
    match options.press {
        Press::None => {}
        Press::Dismiss => {
            let at = centre(&boxes[0], stats::DISMISS)?;
            // The mouse comes over the button first: its hint in the status line.
            open.hover(&mut memory, at);
            open.press(at);
            open.release();
            let asked = open.asked.as_ref().ok_or("the Dismiss asked no question")?;
            boxes.push(asked.message.clone());
        }
        Press::Morale | Press::Luck => {
            let id = if options.press == Press::Morale {
                stats::MORALE
            } else {
                stats::LUCK
            };
            let at = centre(&boxes[0], id)?;
            open.hover(&mut memory, at);
            let described = open.describe(at).ok_or("the picture has no description")?;
            boxes.push(popup(&batch, &layout.message, described, (0, bugs))?);
        }
    }
    // The dialog as its input left it (a hover's status line), its creature at `shown`.
    let mut window = open.modal.open.message.clone();
    if let Some([group, frame]) = options.shown {
        for item in &mut window.dialog.items {
            if let Item::Def(d) = item
                && d.id == stats::CREATURE
            {
                (d.group, d.frame) = (group, frame);
            }
        }
    }
    boxes[0] = window;
    let mut draws = Vec::new();
    for message in &boxes {
        draws.extend(
            message
                .dialog
                .draws(&message.shown, &layout.player_palette)
                .into_iter()
                .map(Draw::Dialog),
        );
    }
    let scene = Scene {
        draws,
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs,
    };
    for name in batch::names(&scene) {
        load(&mut batch, &name)?;
    }
    let screen = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
    write_png(&options.out, &h3_render::png::encode(&screen))?;
    Ok(boxes.iter().map(rect).collect())
}

/// The creature dialog's description `described` (its text and picture) as the popup a right press
/// holds over it (`creature_dialog_proc` 0x5F48AD: style 4, centred, in the colours of `player`),
/// its fonts decoded in `batch`.
///
/// # Errors
/// A font is not decoded.
pub(crate) fn popup(
    batch: &Batch,
    layout: &message::MessageLayout,
    (text, picture): (String, Option<message::Picture>),
    (player, bugs): (u8, Bugs),
) -> Result<MessageBox, String> {
    let font = |n: &str| {
        batch
            .font(&n.to_ascii_uppercase())
            .ok_or_else(|| format!("{n}: not decoded"))
    };
    Ok(message::layout(
        layout,
        (font(&layout.font)?, font(&layout.caption_font)?),
        &text,
        Style::Popup,
        picture.as_ref(),
        (player, bugs),
    ))
}

fn write_png(out: &Path, png: &[u8]) -> Result<(), String> {
    if let Some(dir) = out.parent() {
        writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    writes::write(out, png).map_err(|e| format!("{}: {e}", out.display()))
}
