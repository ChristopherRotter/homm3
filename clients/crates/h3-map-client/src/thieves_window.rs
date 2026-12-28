//! `thieves`: the Thieves' Guild's window drawn at a still of the original's (E24 M7 T6b3,
//! `docs/epics/E24-design-m7.md` §7.43), for the comparison with the recorded stills (`h3map.py
//! drawn`, the runbook's "The Thieves' Guild's stills"): a kept live part
//! (`clients/map/town/kept/thieves-<id>.toml`) and its still's entry in the set beside `kept/`
//! (`thieves.toml`: its situation, how it opened, its hovers, a point right-pressed).
//!
//! The window's facts are the engine's guild (every still's since E24 M7 T9, design §7.104; the map
//! Tavern's since E24 M6 T6c2b, design-m6 §6.36): the still's situation begun by the engine as the
//! original's single game (Red the one human) under the still's `engine_seed`, whose draws are the
//! original's (each computer's kind, the order of its starting gold), then Red's hero stepped onto
//! the Den of Thieves (its events' guild folded) or onto the map Tavern (`Decision::Tavern`), or
//! its town's Tavern (the engine's answer to `GameQuery::ThievesGuild`), made facts by play's
//! `crate::thieves_play::facts`. They must be the kept part's, the original's guild as it showed:
//! the level (by the rows shown and the parts), the players in the game, each one's best hero,
//! skills, kind and best creature, the places; a row of the still's `drawn_rows` takes the kept
//! places (`den-eight`'s gold: seven kinds and bonuses at once, which no search repeats). The
//! resource bar's amounts and date are the kept items'. A best hero shows its type's look
//! (MCL-Q309 (a): no situation paints one). The window is opened, the still's hovers played and
//! a right press's answer opened over it: a skill's description held, the own best hero's screen
//! held (M6's, no Dismiss) or the own best creature's dialog held at (119, 20) (its army found
//! in the engine's begun situation by the original's rule: the towns' shown armies, then the
//! heroes', the creature's first stack), the hero and the army the engine's. The items are
//! checked against the kept ones (the window's in its order, each shown or not, its picture or
//! DEF and frame, its box, a literal text; the bar's and the press's by id): a difference fails.
//! Then drawn in the original's profile: the window, the kingdom's resource bar, what the press
//! opened, the map's arrow at the kept pointer (none while a press is held). *Provisional* (the
//! agent's): the command's form.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_formats::lod::LodArchive;
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::{FORMAT, compose};
use h3_map_view::creature::{self, HERO_SCREEN, Sources};
use h3_map_view::engine::visits;
use h3_map_view::hero::{self, Portraits};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::live::Date;
use h3_map_view::panels;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::town::thieves::{self, Column, Facts, Hero, Shows, Thieves};
use h3_protocol::map::game::answer;
use h3_protocol::wire::game::{GameAnswer, GameQuery, HeroLooks, PlayerKind};
use h3_render::Bugs;
use h3_ui::cursor::Cursor;
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::ui::Item;
use serde::Deserialize;

use crate::army;
use crate::creature::{Begun, SEED, begin, begin_with, single};
use crate::files;
use crate::hall::differences;
use crate::town::load_town_layout;
use h3_battle_client::writes;

/// The screen's size.
const SCREEN: [u32; 2] = [800, 600];
/// A kept item's state bit: shown.
const SHOWN: u16 = 4;
/// The level a Den of Thieves shows (99: everything).
const DEN: u8 = 5;
/// The kingdom bar's ids (`resource_bar_create` with 1): the picture, the seven amounts, the
/// date, the amounts' hint areas.
const BAR: std::ops::RangeInclusive<u16> = 1000..=1015;
/// The amounts' first id (wood, mercury, ore, sulfur, crystal, gems, gold).
const AMOUNTS: u16 = 1001;
/// The date's id.
const DATE: u16 = 1008;

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    kept: PathBuf,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

impl Options {
    /// Parses `<kept.toml> --out <png> [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut kept, mut install, mut map, mut packs, mut out) = (None, None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && kept.is_none() {
                kept = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("thieves: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("thieves: unexpected `{other}`")),
            }
        }
        Ok(Self {
            kept: kept.ok_or("thieves: which kept live part?")?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("thieves: --out is required")?,
        })
    }
}

/// Runs the command.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match draw(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("thieves: {message}");
            ExitCode::FAILURE
        }
    }
}

/// A kept item: id, state, frame (−1 none), picture (a DEF's or a PCX's name), label, box.
type KeptItem = (u16, u16, i32, String, String, i32, i32, i32, i32);

/// A still's kept live part (`h3map.py thieves`).
#[derive(Debug, Deserialize)]
struct Kept {
    viewer: u8,
    players: Vec<u8>,
    columns: Vec<u8>,
    /// Each row's places: [row, place, colours in the dialog's item order].
    rows: Vec<(u8, u8, Vec<u8>)>,
    /// Each column's parts: [colour, hero type (−1 none), skills, tactic's label, creature].
    parts: Vec<(u8, i32, Vec<u8>, String, i32)>,
    window: Vec<KeptItem>,
    #[serde(default)]
    over_kind: String,
    #[serde(default)]
    over: Vec<KeptItem>,
    pointer: [i32; 2],
}

/// A still of the set (`<map>/town/thieves.toml`).
#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    situation: String,
    opens: String,
    /// Red's hero's step onto the Den or the map Tavern (E24 M6 T6c2b: the engine's too).
    #[serde(default)]
    step: Option<String>,
    /// The engine game's seed whose draws are the original's kinds (E24 M7 T9; [`SEED`] without).
    #[serde(default)]
    engine_seed: Option<u64>,
    /// The rows whose places no searched seed repeats (E24 M7 T9: seven computers' bonuses).
    #[serde(default)]
    drawn_rows: Vec<usize>,
    #[serde(default)]
    hovers: Vec<[i32; 2]>,
    #[serde(default)]
    press: Option<[i32; 2]>,
}

/// The set's file.
#[derive(Debug, Deserialize)]
struct Set {
    still: Vec<Entry>,
}

/// The still's entry of the kept part `<set>/kept/thieves-<id>.toml` and the set's directory.
fn entry_of(kept: &Path) -> Result<(Entry, PathBuf), String> {
    let set_dir = kept
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| format!("{}: not in a set's kept/", kept.display()))?;
    let id = kept
        .file_stem()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix("thieves-"))
        .ok_or_else(|| format!("{}: no Thieves' Guild still's id", kept.display()))?;
    let path = set_dir.join("thieves.toml");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let set: Set = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let entry = (set.still.into_iter())
        .find(|e| e.id == id)
        .ok_or_else(|| format!("no Thieves' Guild still `{id}` in {}", path.display()))?;
    Ok((entry, set_dir.to_path_buf()))
}

/// The kind of a kept tactic's label (the harness's: ArrayTxt 169 to 171 a computer's, the human's
/// "Human" found first in GENRLTXT 500); none for an empty one.
fn kind(label: &str) -> Result<Option<PlayerKind>, String> {
    Ok(match label {
        "" => None,
        "ARRAYTXT:169" => Some(PlayerKind::Warrior),
        "ARRAYTXT:170" => Some(PlayerKind::Builder),
        "ARRAYTXT:171" => Some(PlayerKind::Explorer),
        "ARRAYTXT:172" | "GENRLTXT:500" => Some(PlayerKind::Human),
        other => return Err(format!("a tactic's label not known: {other}")),
    })
}

/// The window's facts of `kept` (the hero types' looks by `looks`, `portraits`' small ones):
/// the columns, each row's places by column, the level by the rows (2 at 0 and 1, 4, 6, 8, 9 at
/// 5) and the parts (level 1 shows the heroes) or, from a Den, everything.
fn facts(
    kept: &Kept,
    den: bool,
    (looks, portraits, texts): (&HeroLooks, &[String], &Catalogue),
) -> Result<Facts, String> {
    if kept.players != kept.columns {
        return Err(format!(
            "the players in the game {:?} are not the columns {:?}",
            kept.players, kept.columns
        ));
    }
    let mut columns = Vec::new();
    for &colour in &kept.columns {
        let (_, hero_type, skills, label, creature) =
            (kept.parts.iter())
                .find(|p| p.0 == colour)
                .ok_or_else(|| format!("no parts of colour {colour}"))?;
        let hero = match u16::try_from(*hero_type) {
            Ok(ty) => {
                let (portrait, name) = thieves::hero_look(looks, (None, ty), portraits, texts)
                    .ok_or_else(|| format!("no portrait of hero type {ty}"))?;
                let skills = <[u8; 4]>::try_from(skills.as_slice()).ok();
                Some(Hero {
                    portrait,
                    name,
                    skills,
                })
            }
            Err(_) => None,
        };
        columns.push(Column {
            colour,
            hero,
            kind: kind(label)?,
            creature: u16::try_from(*creature).ok(),
        });
    }
    let shown = kept
        .rows
        .iter()
        .map(|r| usize::from(r.0) + 1)
        .max()
        .unwrap_or(0);
    let mut rows = vec![Vec::new(); shown];
    for (row, places) in (0..).zip(&mut rows) {
        for &colour in &kept.columns {
            let place = (kept.rows.iter())
                .find(|r| r.0 == row && r.2.contains(&colour))
                .ok_or_else(|| format!("row {row}: no place of colour {colour}"))?
                .1;
            places.push(place);
        }
    }
    let shows_hero = kept.window.iter().any(|k| (750..758).contains(&k.0));
    let level = match shown {
        _ if den => DEN,
        9 => DEN,
        8 => 4,
        6 => 3,
        4 => 2,
        _ if shows_hero => 1,
        _ => 0,
    };
    Ok(Facts {
        viewer: kept.viewer,
        level,
        columns,
        rows,
    })
}

/// The window's facts of the engine's guild at the still of `entry` (E24 M6 T6c2b's map Tavern,
/// every still since M7 T9; the module's documentation): the `situation` begun by the engine as the
/// original's single game ([`single`]) under the still's `engine_seed`, then as play meets it, Red's hero stepped onto the Den (the guild its
/// events fold) or onto the map Tavern, or its town's Tavern (the engine's answer to
/// `GameQuery::ThievesGuild`); made facts by play's `thieves_play::facts` (`small` the small
/// portraits; the creatures' original numbers by the battle's asset tables). They must show the
/// `kept` part's level, columns (each its colour, best hero, skills, kind and best creature) and
/// places, but for the still's `drawn_rows`, whose places are the kept part's.
fn engine_facts(
    options: &Options,
    (situation, entry): (&Path, &Entry),
    kept: &Facts,
    (small, catalogue): (&[String], &Catalogue),
) -> Result<Facts, String> {
    let seed = entry.engine_seed.unwrap_or(SEED);
    let packs = (options.install.as_path(), options.packs.as_path());
    let mut begun: Begun = begin_with(situation, packs, (0, seed), &|setup, _| single(setup))?;
    let told = match &entry.step {
        Some(step) => army::stepped(&mut begun, army::step(step)?)?,
        None => Vec::new(),
    };
    let red = PlayerId::new(0);
    let guild = if entry.opens == "den" {
        visits::thieves(&told)
    } else {
        match answer(&begun.state, &begun.rules, red, GameQuery::ThievesGuild) {
            GameAnswer::ThievesGuild { guild } => guild,
            _ => None,
        }
    }
    .ok_or("the engine opens no Thieves' Guild there")?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let original = |handle: u16| {
        let key = begun.manifest.keys.creatures.get(usize::from(handle))?;
        tables.creatures.get(key).map(|e| e.original)
    };
    let (mut facts, _) =
        crate::thieves_play::facts(&guild, &begun.view, (small, catalogue), &original)?;
    for (k, (row, kept)) in facts.rows.iter_mut().zip(&kept.rows).enumerate() {
        if entry.drawn_rows.contains(&k) {
            row.clone_from(kept);
        }
    }
    if facts != *kept {
        return Err(format!(
            "the engine's guild is not the original's:\n  {facts:?}\n  (kept) {kept:?}"
        ));
    }
    Ok(facts)
}

/// The differences of the window's items, in their order, from the kept ones (the bar's left
/// out: [`differences`] by id): the id (the fill's −1 under the client's own), shown or not, the
/// picture or DEF, a DEF's frame, the box and a literal text.
fn window_differences(window: &Thieves, kept: &[KeptItem]) -> Vec<String> {
    let theirs: Vec<&KeptItem> = (kept.iter().rev())
        .filter(|k| !BAR.contains(&k.0))
        .collect();
    let ours = &window.dialog.items;
    let mut out = Vec::new();
    if ours.len() != theirs.len() {
        out.push(format!("{} items (kept {})", ours.len(), theirs.len()));
    }
    let shown = &window.shown;
    for (k, (item, kept)) in ours.iter().zip(&theirs).enumerate() {
        let id = item.id();
        let (kid, state, frame, picture, label, x, y, w, h) = kept;
        let named = if thieves::is_none(id) { 0xFFFF } else { id };
        if named != *kid {
            out.push(format!("item {k}: id {id} (kept {kid})"));
            continue;
        }
        let hidden = shown.state(id).hidden;
        if (state & SHOWN != 0) == hidden {
            out.push(format!("{id}: shown {} (kept state {state})", !hidden));
        }
        let ours_picture = match item {
            Item::Picture(p) => shown.pictures.get(&id).unwrap_or(&p.picture).clone(),
            Item::Def(d) => d.def.clone().unwrap_or_default(),
            Item::Button(_) | Item::Label(_) | Item::Text(_) | Item::Area(_) => String::new(),
        };
        if !ours_picture.eq_ignore_ascii_case(picture) {
            out.push(format!("{id}: picture {ours_picture:?} (kept {picture:?})"));
        }
        if let Item::Def(d) = item {
            let ours = shown.frames.get(&id).copied().unwrap_or(d.frame);
            if i64::from(ours) != i64::from(*frame) {
                out.push(format!("{id}: frame {ours} (kept {frame})"));
            }
        }
        if let Some(([ix, iy], [iw, ih])) = item.area() {
            let at = [
                window.dialog.place[0] + ix,
                window.dialog.place[1] + iy,
                iw,
                ih,
            ];
            if at != [*x, *y, *w, *h] {
                out.push(format!("{id}: box {at:?} (kept {:?})", [x, y, w, h]));
            }
        }
        if matches!(item, Item::Label(_)) && !label.starts_with('[') && !hidden {
            let ours = shown.texts.get(&id).map_or("", String::as_str);
            if ours != label {
                out.push(format!("{id}: text {ours:?} (kept {label:?})"));
            }
        }
    }
    out
}

/// The kept items as [`differences`] reads them (id, state, frame, label, box).
fn by_id(kept: &[KeptItem]) -> Vec<crate::hall::KeptItem> {
    kept.iter()
        .map(|(id, state, frame, _, label, x, y, w, h)| {
            (*id, *state, *frame, label.clone(), *x, *y, *w, *h)
        })
        .collect()
}

/// The resource bar's amounts (wood, mercury, ore, sulfur, crystal, gems, gold) and date (its
/// month, week and day: the label's numbers) of the kept window's items.
fn bar_of(kept: &[KeptItem]) -> Result<([i32; 7], Date), String> {
    let item = |id: u16| {
        (kept.iter())
            .find(|k| k.0 == id)
            .ok_or_else(|| format!("no bar item {id}"))
    };
    let mut amounts = [0; 7];
    for (k, amount) in (0..).zip(&mut amounts) {
        let text = &item(AMOUNTS + k)?.4;
        *amount = text
            .parse()
            .map_err(|e| format!("the amount {text:?}: {e}"))?;
    }
    let date = &item(DATE)?.4;
    let numbers: Vec<u16> = (date.split(": ").skip(1))
        .filter_map(|part| part.split(',').next()?.trim().parse().ok())
        .collect();
    let [month, week, day] = numbers[..] else {
        return Err(format!("the date {date:?}: not three numbers"));
    };
    Ok((amounts, Date { month, week, day }))
}

/// What a press opened over the window.
enum Over {
    /// Nothing.
    None,
    /// A box held.
    Box(MessageBox),
    /// The hero screen held.
    Hero(MessageBox),
    /// The creature dialog held.
    Creature(MessageBox),
}

/// The own best hero's screen (`hero_screen`: held, no Dismiss, `hero_screen_show` with edx 1)
/// or else the own best creature's dialog (held at (119, 20), no buttons) a right press shows,
/// of the kept part's type or creature in the still's situation begun by the engine.
fn held(
    options: &Options,
    (situation, kept, hero_screen): (&Path, &Kept, bool),
    (adventure, map_tables): (&AdventureLayout, &h3_map_view::tables::Tables),
    (catalogue, batch, archives): (&Catalogue, &mut Batch, &[LodArchive<'_>]),
) -> Result<Over, String> {
    let mut begun: Begun = begin(situation, (&options.install, &options.packs), 0)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let sources = Sources {
        manifest: &begun.manifest,
        rules: &begun.rules,
        tables: &tables,
        catalogue,
    };
    let (_, hero_type, _, _, creature) = (kept.parts.iter())
        .find(|p| p.0 == kept.viewer)
        .ok_or("no parts of the viewer's")?;
    if hero_screen {
        let ty = u16::try_from(*hero_type).map_err(|e| e.to_string())?;
        let list = begun.view.hero_list.clone();
        let info = (begun.view.heroes.iter_mut())
            .find(|h| h.hero_type == ty && list.contains(&h.id))
            .ok_or_else(|| format!("Red has no hero of type {ty}"))?;
        let hero = info.id;
        // The experience the original's new game draws (the situation gives none): the kept
        // screen's (the treasury's case at T5c1).
        let experience = (kept.over.iter())
            .find(|k| k.0 == hero::EXPERIENCE)
            .and_then(|k| k.4.parse().ok())
            .ok_or("no kept experience")?;
        if let Some(details) = info.details.as_mut() {
            details.experience = experience;
        }
        let view = &begun.view;
        let portraits = Portraits {
            large: &map_tables.map.status.portraits,
            small: &map_tables.map.lists.portraits,
        };
        let screen = hero::of(&sources, view, hero, (&adventure.hero, portraits, true))
            .ok_or_else(|| format!("no hero screen of hero {hero}"))?;
        return Ok(Over::Hero(hero::layout(
            &adventure.hero,
            &screen,
            (0, true),
            catalogue,
        )));
    }
    let view = &begun.view;
    let number = u16::try_from(*creature).map_err(|e| e.to_string())?;
    let original = |handle: u16| {
        let key = begun.manifest.keys.creatures.get(usize::from(handle))?;
        tables.creatures.get(key).map(|e| e.original)
    };
    let at = crate::thieves_play::creature_at(view, (number, &original))
        .ok_or_else(|| format!("Red's armies have no creature {number}"))?;
    let (sizes, question) =
        crate::hero::parts(batch, archives, adventure, (catalogue, Bugs::Original))?;
    let mut memory = Memory::new(Bugs::Original);
    let open = creature::open(
        &sources,
        view,
        (at, false, (false, None)),
        (&adventure.stats, HERO_SCREEN, 0, sizes),
        question,
        &mut memory,
    )
    .ok_or_else(|| format!("no creature dialog of {at:?}"))?;
    Ok(Over::Creature(open.modal.open.message))
}

#[allow(clippy::too_many_lines)] // the still's steps in their order, one function as `hall`'s
fn draw(options: &Options) -> Result<(), String> {
    let path = &options.kept;
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let kept: Kept = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let (entry, set_dir) = entry_of(path)?;
    if kept.viewer != 0 {
        return Err(format!("the viewer is not Red ({})", kept.viewer));
    }
    // The art, the texts, the archives.
    let layout = load_town_layout(&options.map)?;
    let adventure = files::load_layout(&options.map)?;
    let map_tables = files::load_tables(&options.map)?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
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
    let small = &map_tables.map.lists.portraits;
    let kept_facts = facts(
        &kept,
        entry.opens == "den",
        (&HeroLooks::default(), small, &catalogue),
    )?;
    // The engine's guild in its place (a map Tavern's E24 M6 T6c2b, every still's M7 T9).
    let situation = (set_dir.join("situations")).join(format!("{}.toml", entry.situation));
    let facts = engine_facts(
        options,
        (&situation, &entry),
        &kept_facts,
        (small, &catalogue),
    )?;
    let bar = &layout.kingdom_bar;
    let point = |p: [i32; 2]| (bar, p);
    let mut window = Thieves::open(&layout.thieves, (&facts, layout.creature_frame), &catalogue);
    for &p in &entry.hovers {
        window.hover(point(p), &facts, &catalogue);
    }
    // A right press and what it opened over the window, held.
    let mut over = Over::None;
    if let Some(p) = entry.press {
        window.hover(point(p), &facts, &catalogue);
        match window.press(point(p), &facts) {
            None => {}
            Some(Shows::Skill(skill)) => {
                let message = &adventure.message;
                for name in [&message.font, &message.caption_font] {
                    load(&mut batch, name)?;
                }
                let font = |name: &str| {
                    batch
                        .font(&name.to_ascii_uppercase())
                        .ok_or_else(|| format!("{name}: not decoded"))
                };
                let boxed = message::layout(
                    message,
                    (font(&message.font)?, font(&message.caption_font)?),
                    &thieves::skill_text(skill, &catalogue),
                    Style::Popup,
                    None,
                    (0, Bugs::Original),
                );
                over = Over::Box(boxed);
            }
            Some(shows @ (Shows::Hero(_) | Shows::Creature(_))) => {
                over = held(
                    options,
                    (&situation, &kept, matches!(shows, Shows::Hero(_))),
                    (&adventure, &map_tables),
                    (&catalogue, &mut batch, &archives),
                )?;
            }
        }
    } else {
        window.hover(point(kept.pointer), &facts, &catalogue);
    }
    // A right press's pointer moves with the button held (the harness releases it after the
    // dump): no hover, whatever the press opened (`den-four-other` keeps Blue's hero's name).

    // The items against the original's.
    let mut found = window_differences(&window, &kept.window);
    let (amounts, date) = bar_of(&kept.window)?;
    let bar_shown =
        panels::resource_bar_shown(bar, 0, (Some(&amounts), date), &catalogue, Bugs::Original);
    let bar_kept: Vec<KeptItem> = (kept.window.iter())
        .filter(|k| BAR.contains(&k.0))
        .cloned()
        .collect();
    found.extend(differences(bar, &bar_shown, &by_id(&bar_kept)));
    let over_box = match &over {
        Over::None => None,
        Over::Box(b) | Over::Hero(b) | Over::Creature(b) => Some(b),
    };
    let kind = match &over {
        Over::None => "",
        Over::Box(_) => "message",
        Over::Hero(_) => "hero",
        Over::Creature(_) => "creature",
    };
    if kind != kept.over_kind {
        found.push(format!("opened {kind:?} (kept {:?})", kept.over_kind));
    }
    if let Some(boxed) = over_box {
        // The hero screen's list slots past the kingdom's heroes: the original's shown with no
        // picture and not enabled (state 4), M6's hidden; neither draws anything.
        let empty_slot = |k: &&KeptItem| {
            matches!(over, Over::Hero(_))
                && (hero::LIST..hero::LIST_FRAME).contains(&k.0)
                && k.3.is_empty()
                && k.1 == SHOWN
        };
        let compared: Vec<KeptItem> = (kept.over.iter())
            .filter(|k| !empty_slot(k))
            .cloned()
            .collect();
        found.extend(differences(&boxed.dialog, &boxed.shown, &by_id(&compared)));
    }
    if !found.is_empty() {
        return Err(format!(
            "the items are not the original's:\n  {}",
            found.join("\n  ")
        ));
    }
    // Drawn: the window, the kingdom's bar, what the press opened.
    let players = &layout.player_palette;
    let mut draws: Vec<h3_ui::ui::Draw> = window.dialog.draws(&window.shown, players);
    draws.extend(bar.draws(&bar_shown, players));
    if let Some(boxed) = over_box {
        draws.extend(boxed.dialog.draws(&boxed.shown, players));
    }
    let scene = Scene {
        draws: draws.into_iter().map(Draw::Dialog).collect(),
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs: Bugs::Original,
    };
    for name in batch::names(&scene) {
        load(&mut batch, &name)?;
    }
    let mut screen = compose(&scene, &batch, SCREEN).map_err(|e| e.to_string())?;
    // The map's arrow at the kept pointer; none while a press is held.
    if over_box.is_none() {
        let art = &adventure.cursor;
        let hot = (art
            .hot
            .get(usize::try_from(art.arrow).unwrap_or(usize::MAX)))
        .copied()
        .unwrap_or_default()
        .map(|h| u32::try_from(h).unwrap_or(0));
        load(&mut batch, &art.def)?;
        let cursor = (batch.sprite(&art.def.to_ascii_uppercase()))
            .and_then(|s| Cursor::read(s, art.arrow, (hot[0], hot[1]), FORMAT))
            .ok_or_else(|| format!("{}: no frame {}", art.def, art.arrow))?;
        cursor.draw(&mut screen, kept.pointer[0], kept.pointer[1]);
    }
    let out = &options.out;
    if let Some(dir) = out.parent() {
        writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    writes::write(out, h3_render::png::encode(&screen))
        .map_err(|e| format!("{}: {e}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn the_options() {
        let o = Options::parse(&args(&[
            "k.toml",
            "--out",
            "o.png",
            "--install",
            "i",
            "--map",
            "m",
            "--packs",
            "p",
        ]))
        .unwrap();
        assert_eq!(
            o,
            Options {
                kept: "k.toml".into(),
                install: "i".into(),
                map: "m".into(),
                packs: "p".into(),
                out: "o.png".into(),
            }
        );
        assert!(Options::parse(&args(&["--out", "o.png"])).is_err());
        assert!(Options::parse(&args(&["k.toml"])).is_err());
        assert!(Options::parse(&args(&["k.toml", "--out"])).is_err());
        assert!(Options::parse(&args(&["k.toml", "--size", "2"])).is_err());
    }

    #[test]
    fn a_kept_tactics_kind() {
        // Matched, not compared: the view's derived equality stays out of this crate's tests.
        assert!(matches!(kind(""), Ok(None)));
        assert!(matches!(kind("GENRLTXT:500"), Ok(Some(PlayerKind::Human))));
        assert!(matches!(kind("ARRAYTXT:172"), Ok(Some(PlayerKind::Human))));
        assert!(matches!(
            kind("ARRAYTXT:169"),
            Ok(Some(PlayerKind::Warrior))
        ));
        assert!(matches!(
            kind("ARRAYTXT:170"),
            Ok(Some(PlayerKind::Builder))
        ));
        assert!(matches!(
            kind("ARRAYTXT:171"),
            Ok(Some(PlayerKind::Explorer))
        ));
        assert!(kind("HELP:1").is_err());
    }
}
