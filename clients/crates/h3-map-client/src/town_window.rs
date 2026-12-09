//! `fort` and `guild`: the fort's window and the Mage Guild's drawn at a still of the original's
//! (E24 M7 T5c1; `docs/epics/E24-design-m7.md` §7.31 to §7.33), for the comparison with the
//! recorded stills (`h3map.py drawn`, the runbook's "The fort's and the guild's stills"): a kept
//! live part (`clients/map/town/kept/fort-<id>.toml`, `guild-<id>.toml`) and its still's entry in
//! the set beside `kept/` (`fort.toml`, `guild.toml`: its situation, its town's anchor, its hovers,
//! a point pressed, left or right).
//!
//! The situation is begun by the engine as the hall's (`crate::creature::begin`); the town's
//! buildings the engine's, checked against the kept ones; the dynamic facts the view's (the fort's
//! counts and Portal, the guild's counts and Aurora), checked against the kept ones; the static
//! ones the engine's ruleset's (the creatures and their stats, the growths, the guild's slots).
//! Two facts are the kept part's, as the original's start made them: the treasury (the hall's
//! reason) and **the guild's spells** (the start's draw by the original's generator, which the
//! engine's own does not repeat: its counts are checked, its spells taken from the kept slots).
//! The window is opened, the still's hovers played and a press's answer opened over it: the fort's
//! hire (the engine's `TownCommand::Recruit` of the row's building, M6's recruit dialog), the
//! guild's box (a spell's description with its picture, the Aurora's text; an OK box, a held one
//! for the right button). The items are checked against the kept ones (each shown or not, a DEF's
//! frame, its box, a literal text): a difference fails. Then drawn in the original's profile: the
//! window, the kingdom's resource bar, what the press opened, the map's arrow at the kept pointer
//! (none while a box is held). *Provisional* (the agent's): the command's form.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::{PlayerId, TownId};
use h3_game::{Actor, BuildingId, BuildingSet, NoopSink};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::{FORMAT, compose};
use h3_map_view::creature::Sources;
use h3_map_view::live::Date;
use h3_map_view::panels;
use h3_map_view::recruit;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::town::fort::{self, Fort};
use h3_map_view::town::guild::{self, Guild, Shows};
use h3_protocol::map::game::{command_to_engine, observe, reject};
use h3_protocol::wire::game::{GameCommand, TownBuildings, TownCommand};
use h3_render::Bugs;
use h3_ui::cursor::Cursor;
use h3_ui::message::{self, MessageBox, Picture, Style};
use h3_ui::stats::Memory;
use h3_ui::text::Args;
use h3_ui::ui::{Dialog, Shown};
use serde::Deserialize;

use crate::files;
use crate::hall::{KeptItem, differences};
use crate::town::load_town_layout;

/// The screen's size.
const SCREEN: [u32; 2] = [800, 600];
/// Red, the stills' screen player.
const RED: PlayerId = PlayerId::new(0);
/// The creature indexes (the seven levels, then their upgrades).
const INDEXES: usize = 14;
/// A Dungeon (its Portal of Summoning makes the fort's eighth row).
const DUNGEON: u8 = 5;
/// The spell levels.
const LEVELS: usize = 5;

/// Which window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The fort's.
    Fort,
    /// The Mage Guild's.
    Guild,
}

impl Kind {
    /// The command's and the kept parts' name.
    const fn name(self) -> &'static str {
        match self {
            Self::Fort => "fort",
            Self::Guild => "guild",
        }
    }
}

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    kind: Kind,
    kept: PathBuf,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

impl Options {
    /// Parses `<kept.toml> --out <png> [--install <dir>] [--map <dir>] [--packs <dir>]` for `kind`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(kind: Kind, args: &[String]) -> Result<Self, String> {
        let name = kind.name();
        let (mut kept, mut install, mut map, mut packs, mut out) = (None, None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && kept.is_none() {
                kept = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("{name}: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("{name}: unexpected `{other}`")),
            }
        }
        Ok(Self {
            kind,
            kept: kept.ok_or_else(|| format!("{name}: which kept live part?"))?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or_else(|| format!("{name}: --out is required"))?,
        })
    }
}

/// Runs the command.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match draw(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{}: {message}", options.kind.name());
            ExitCode::FAILURE
        }
    }
}

/// A window still's kept live part (`h3map.py fort`, `guild`).
#[derive(Debug, Deserialize)]
struct Kept {
    owner: i32,
    faction: u8,
    standing: Vec<u8>,
    every_built: Vec<u8>,
    recruits: Vec<i32>,
    portal: [i32; 2],
    guild_counts: Vec<usize>,
    guild_slots: Vec<Vec<i64>>,
    resources: [i32; 7],
    #[serde(default)]
    window: Vec<KeptItem>,
    #[serde(default)]
    over_kind: String,
    #[serde(default)]
    over: Vec<KeptItem>,
    pointer: [i32; 2],
}

/// A still of a window's set (`<map>/town/fort.toml`, `guild.toml`).
#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    situation: String,
    town: [u16; 2],
    #[serde(default)]
    opens: Option<String>,
    /// The new game's seed (E24 M7 T5b: the guild's spells the start's draw).
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    hovers: Vec<[i32; 2]>,
    #[serde(default)]
    press: Option<[i32; 2]>,
    #[serde(default)]
    right: bool,
}

/// The set's file.
#[derive(Debug, Deserialize)]
struct Set {
    still: Vec<Entry>,
}

/// The still's entry of the kept part `<set>/kept/<kind>-<id>.toml` and the set's directory.
fn entry_of(kind: Kind, kept: &Path) -> Result<(Entry, PathBuf), String> {
    let set_dir = kept
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| format!("{}: not in a set's kept/", kept.display()))?;
    let prefix = format!("{}-", kind.name());
    let id = kept
        .file_stem()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix(&prefix))
        .ok_or_else(|| format!("{}: no {} still's id", kept.display(), kind.name()))?;
    let path = set_dir.join(format!("{}.toml", kind.name()));
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let set: Set = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let entry = set
        .still
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| format!("no {} still `{id}` in {}", kind.name(), path.display()))?;
    Ok((entry, set_dir.to_path_buf()))
}

/// What a press opened over the window.
enum Over {
    /// Nothing.
    None,
    /// The fort's hire.
    Hire(Box<recruit::Open>),
    /// The guild's box, held or not.
    Box(MessageBox, bool),
}

/// The window open.
enum Window {
    /// The fort's, its facts' rows.
    Fort(Fort, Vec<fort::Row>),
    /// The guild's, its facts' slots and spells.
    Guild(Guild, [u8; LEVELS], Vec<Vec<u16>>, bool),
}

/// The fort's rows of the engine's `town` as its owner's view `shown` tells them (E24 M7 T5c1,
/// T5c2: the stills' and the sequences'): the counts the view's, the growths the engine's, the
/// Portal's row for a Dungeon (the original's `faction`) with its Portal standing (in `standing`,
/// the original ids) holding a creature; with the Portal's creature's original number and its count
/// (`[-1, 0]` without), for the comparison with a kept part's.
///
/// # Errors
/// The rules or the battle's tables lack the town's creatures.
pub(crate) fn fort_rows(
    (rules, tables): (&h3_game::GameRuleset, &h3_view::tables::Tables),
    (town, shown, owned): (&h3_towns::Town, &TownBuildings, bool),
    (faction, standing, every_built): (u8, &[u8], &[u8]),
) -> Result<(Vec<fort::Row>, [i32; 2]), String> {
    let available: Vec<i32> = shown.available.iter().map(|&n| i32::from(n)).collect();
    let growths = fort::growths(rules, town, owned);
    let portal = (faction == DUNGEON && standing.contains(&fort::PORTAL))
        .then_some(shown.portal)
        .flatten()
        .map(|s| (h3_kernel::Handle::from_raw(s.creature), i32::from(s.count)));
    let number = portal.and_then(|(handle, _)| {
        fort::Creature::of(rules, tables, handle).map(|c| i32::from(c.number))
    });
    let facts_town = fort::Town {
        faction,
        every_built,
        available: &available,
        growths: &growths,
        portal,
    };
    let rows = fort::rows(rules, tables, &facts_town)
        .ok_or("the rules or the tables lack the town's creatures")?;
    Ok((
        rows,
        [number.unwrap_or(-1), portal.map_or(0, |(_, count)| count)],
    ))
}

/// The engine's town's original ids of `set` by `record`, in order (E24 M7 T5c1, T5c2).
pub(crate) fn originals(record: &h3_towns::TownRecord, set: BuildingSet) -> Vec<u8> {
    let mut ids: Vec<u8> = set
        .iter()
        .filter_map(|id| record.building(id).and_then(|b| b.original_id))
        .collect();
    ids.sort_unstable();
    ids
}

#[allow(clippy::too_many_lines)] // the still's steps in their order, one function as `hall`'s
fn draw(options: &Options) -> Result<(), String> {
    let path = &options.kept;
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let kept: Kept = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let (entry, set_dir) = entry_of(options.kind, path)?;
    if kept.owner != 0 {
        return Err(format!("the town is not Red's (owner {})", kept.owner));
    }
    // The guild's book offer over the town screen (E24 M7 T5c2): the town sequence's replay of
    // its situation draws it.
    if entry.opens.is_some() {
        let town = entry.town;
        return crate::town_frames::book_still(
            (&options.install, &options.map, &options.packs),
            (&entry.situation, town, entry.seed),
            kept.pointer,
            &options.out,
        );
    }
    // The situation begun by the engine; its town at the entry's anchor.
    let situation = set_dir
        .join("situations")
        .join(format!("{}.toml", entry.situation));
    let mut begun = crate::creature::begin(&situation, (&options.install, &options.packs), 0)?;
    let rules = begun.rules.clone();
    let [ax, ay] = entry.town;
    let town = (begun.view.towns.iter())
        .find(|t| t.anchor.x == ax && t.anchor.y == ay && t.anchor.level == 0)
        .ok_or_else(|| format!("no town anchored at {:?}", entry.town))?
        .clone();
    let shown = town
        .buildings
        .clone()
        .ok_or("the town's buildings are not Red's to see")?;
    let id = TownId::new(town.town);
    let engine_town = (begun.state.towns().get(id))
        .ok_or("the engine has no such town")?
        .clone();
    let town_record = rules
        .towns()
        .town(engine_town.faction())
        .ok_or("the rules have no record of the town's faction")?;
    let standing = originals(town_record, engine_town.standing(town_record));
    let every_built = originals(town_record, engine_town.built());
    // The kept sets hold the screen's own pieces too (display pieces, the halls' companions), no
    // building of the engine's record: those compared alone.
    let recorded = |set: &[u8]| -> Vec<u8> {
        let known: Vec<u8> = (town_record.buildings.iter())
            .filter_map(|b| b.original_id)
            .collect();
        let mut ids: Vec<u8> = (set.iter().copied())
            .filter(|b| known.contains(b))
            .collect();
        ids.sort_unstable();
        ids
    };
    if (recorded(&kept.standing), recorded(&kept.every_built))
        != (standing.clone(), every_built.clone())
    {
        return Err(format!(
            "the engine's town is not the original's: standing {standing:?}, ever built \
             {every_built:?} (kept {:?}, {:?})",
            kept.standing, kept.every_built
        ));
    }
    // The art, the texts, the archives.
    let layout = load_town_layout(&options.map)?;
    let adventure = files::load_layout(&options.map)?;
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
        if batch.sprite(&name).is_some()
            || batch.picture(&name).is_some()
            || batch.font(&name).is_some()
        {
            return Ok(());
        }
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())
    };
    let bar = &layout.kingdom_bar;
    let point = |p: [i32; 2]| (bar, p);
    // The window's facts and its opening.
    let mut window = match options.kind {
        Kind::Fort => {
            let available: Vec<i32> = shown.available.iter().map(|&n| i32::from(n)).collect();
            if kept.recruits.get(..INDEXES) != Some(&available[..]) {
                return Err(format!(
                    "the engine's counts are not the original's: {available:?} (kept {:?})",
                    kept.recruits
                ));
            }
            let (rows, ours) = fort_rows(
                (&rules, &tables),
                (&engine_town, &shown, town.owner.is_some()),
                (kept.faction, &standing, &every_built),
            )?;
            let theirs = if kept.portal[0] < 0 {
                [-1, 0]
            } else {
                kept.portal
            };
            if ours != theirs {
                return Err(format!(
                    "the engine's Portal is not the original's: {ours:?} (kept {:?})",
                    kept.portal
                ));
            }
            let icons = (layout.hall_icons.get(usize::from(kept.faction)))
                .ok_or("no hall icons of the faction")?
                .clone();
            let facts = fort::Facts {
                faction: kept.faction,
                viewer: 0,
                standing: &standing,
                rows: &rows,
            };
            let mut open = Fort::open(&layout.fort, &icons, &facts, &catalogue);
            for &p in &entry.hovers {
                open.hover(point(p), &facts, &catalogue);
            }
            Window::Fort(open, rows)
        }
        Kind::Guild => {
            let slots = guild::slots(&rules, &engine_town).ok_or("the rules have no guild")?;
            let counts: Vec<usize> = shown.guild.iter().map(Vec::len).collect();
            if kept.guild_counts.get(..LEVELS) != Some(&counts[..]) {
                return Err(format!(
                    "the engine's guild is not the original's: counts {counts:?} (kept {:?})",
                    kept.guild_counts
                ));
            }
            // The original's draw of the start: the kept slots' first spells.
            let spells: Vec<Vec<u16>> = (kept.guild_slots.iter())
                .zip(&counts)
                .map(|(level, &count)| {
                    level
                        .iter()
                        .take(count)
                        .map(|&n| u16::try_from(n).unwrap_or(u16::MAX))
                        .collect()
                })
                .collect();
            let facts = guild::Facts {
                faction: kept.faction,
                viewer: 0,
                slots,
                spells: &spells,
                aurora: shown.aurora,
            };
            let mut open = Guild::open(&layout.guild, &facts);
            for &p in &entry.hovers {
                open.hover(point(p), &facts, &catalogue);
            }
            Window::Guild(open, slots, spells, shown.aurora)
        }
    };
    // A press and what it opened over the window.
    let mut over = Over::None;
    if let Some(p) = entry.press {
        match &mut window {
            Window::Fort(open, rows) => {
                let facts = fort::Facts {
                    faction: kept.faction,
                    viewer: 0,
                    standing: &standing,
                    rows,
                };
                open.hover(point(p), &facts, &catalogue);
                if let Some(k) = open.hires(point(p), &facts) {
                    let row = rows.get(k).ok_or("no such row")?;
                    let building = (town_record.buildings.iter())
                        .zip((0..).map_while(BuildingId::from_index))
                        .find(|(b, _)| b.original_id == Some(row.building))
                        .map(|(_, id)| id.index())
                        .ok_or_else(|| format!("no building {} in the record", row.building))?;
                    let command = GameCommand::Town {
                        command: TownCommand::Recruit {
                            town: town.town,
                            building: u8::try_from(building).map_err(|e| e.to_string())?,
                        },
                    };
                    let engine = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
                    h3_game::apply(
                        &mut begun.state,
                        &rules,
                        Actor::Player(RED),
                        engine,
                        &mut NoopSink,
                    )
                    .map_err(|e| format!("the hire refused: {:?}", reject(e)))?;
                    begun.view = observe(&begun.state, &rules, h3_game::Viewer::Player(RED));
                    let sources = Sources {
                        manifest: &begun.manifest,
                        rules: &rules,
                        tables: &tables,
                        catalogue: &catalogue,
                    };
                    let hire = recruit::open(
                        &sources,
                        &begun.view,
                        (&adventure.recruit, 0),
                        Memory::new(Bugs::Original),
                    )
                    .ok_or_else(|| format!("no hire open: {:?}", begun.view.decision))?;
                    // The window's Exit disabled while the hire runs (the original's state 14
                    // there: the executive manager's start, not read).
                    let state = open.shown.state(fort::id::EXIT);
                    open.shown.states.insert(
                        fort::id::EXIT,
                        h3_ui::ui::State {
                            disabled: true,
                            ..state
                        },
                    );
                    over = Over::Hire(Box::new(hire));
                }
            }
            Window::Guild(open, slots, spells, aurora) => {
                let facts = guild::Facts {
                    faction: kept.faction,
                    viewer: 0,
                    slots: *slots,
                    spells,
                    aurora: *aurora,
                };
                open.hover(point(p), &facts, &catalogue);
                if let Some(shows) = open.press(point(p), &facts) {
                    let message = &adventure.message;
                    for name in [&message.font, &message.caption_font] {
                        load(&mut batch, name)?;
                    }
                    let (text, picture) = match shows {
                        Shows::Aurora => (guild::aurora_text(kept.faction, &catalogue), None),
                        Shows::Spell(n) => {
                            let text = catalogue
                                .text(&format!("spell-text.{n}"), &Args::new().context("none"));
                            let caption = catalogue
                                .known(&format!("spell.{n}"), &Args::new())
                                .unwrap_or_default();
                            load(&mut batch, &message.spell_pictures)?;
                            let sprite = batch
                                .sprite(&message.spell_pictures.to_ascii_uppercase())
                                .ok_or("no spells' pictures")?;
                            let size = [sprite.def.width, sprite.def.height]
                                .map(|v| i32::try_from(v).unwrap_or(i32::MAX));
                            let picture = Picture {
                                def: message.spell_pictures.clone(),
                                frame: u32::from(n),
                                size,
                                caption,
                            };
                            (text, Some(picture))
                        }
                    };
                    let font = |name: &str| {
                        batch
                            .font(&name.to_ascii_uppercase())
                            .ok_or_else(|| format!("{name}: not decoded"))
                    };
                    let style = if entry.right { Style::Popup } else { Style::Ok };
                    let boxed = message::layout(
                        message,
                        (font(&message.font)?, font(&message.caption_font)?),
                        &text,
                        style,
                        picture.as_ref(),
                        (0, Bugs::Original),
                    );
                    over = Over::Box(boxed, entry.right);
                }
            }
        }
    }
    // The pointer parked (the window's hover again).
    match &mut window {
        Window::Fort(open, rows) if matches!(over, Over::None) => {
            let facts = fort::Facts {
                faction: kept.faction,
                viewer: 0,
                standing: &standing,
                rows,
            };
            open.hover(point(kept.pointer), &facts, &catalogue);
        }
        Window::Guild(open, slots, spells, aurora) if matches!(over, Over::None) => {
            let facts = guild::Facts {
                faction: kept.faction,
                viewer: 0,
                slots: *slots,
                spells,
                aurora: *aurora,
            };
            open.hover(point(kept.pointer), &facts, &catalogue);
        }
        _ => {}
    }
    // The items against the original's.
    let (dialog, shown_items): (&Dialog, &Shown) = match &window {
        Window::Fort(open, _) => (&open.dialog, &open.shown),
        Window::Guild(open, ..) => (&open.dialog, &open.shown),
    };
    let mut found = differences(dialog, shown_items, &kept.window);
    match &over {
        Over::Hire(hire) => {
            let message = &hire.dialog.window.message;
            found.extend(differences(&message.dialog, &message.shown, &kept.over));
        }
        Over::Box(boxed, _) => {
            found.extend(differences(&boxed.dialog, &boxed.shown, &kept.over));
        }
        Over::None if !kept.over_kind.is_empty() => {
            found.push(format!("nothing opened (kept {})", kept.over_kind));
        }
        Over::None => {}
    }
    if !found.is_empty() {
        return Err(format!(
            "the items are not the original's:\n  {}",
            found.join("\n  ")
        ));
    }
    // Drawn: the window, the kingdom's bar, what the press opened.
    let calendar = rules.adventure().params().calendar();
    let (week_days, month_weeks) = (
        u32::from(calendar.week_days.get()),
        u32::from(calendar.month_weeks.get()),
    );
    let day = begun.view.day;
    let since = day.saturating_sub(1);
    let narrow = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
    let date = Date {
        month: narrow(since / (week_days * month_weeks) + 1),
        week: narrow(since / week_days % month_weeks + 1),
        day: calendar.weekday(day).get().into(),
    };
    let bar_shown = panels::resource_bar_shown(
        bar,
        0,
        (Some(&kept.resources), date),
        &catalogue,
        Bugs::Original,
    );
    let players = &layout.player_palette;
    let mut draws: Vec<h3_ui::ui::Draw> = dialog.draws(shown_items, players);
    draws.extend(bar.draws(&bar_shown, players));
    // The cursor: none while a box is held, the default one (`crdeflt.def`'s frame 0) over a
    // box or the hire (`mouse_set_cursor(0, 0)`), else the map's arrow.
    let art = &adventure.cursor;
    let cursor = match &over {
        Over::Hire(hire) => {
            draws.extend(hire.draws(&adventure.player_palette));
            Some((art.default_def.clone(), 0, art.default_hot))
        }
        Over::Box(boxed, held) => {
            draws.extend(boxed.dialog.draws(&boxed.shown, players));
            (!held).then(|| (art.default_def.clone(), 0, art.default_hot))
        }
        Over::None => {
            let hot = (art
                .hot
                .get(usize::try_from(art.arrow).unwrap_or(usize::MAX)))
            .copied()
            .unwrap_or_default();
            Some((art.def.clone(), art.arrow, hot))
        }
    };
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
    // The cursor at the kept pointer.
    if let Some((def, frame, hot)) = cursor {
        load(&mut batch, &def)?;
        let hot = hot.map(|h| u32::try_from(h).unwrap_or(0));
        let cursor = (batch.sprite(&def.to_ascii_uppercase()))
            .and_then(|s| Cursor::read(s, frame, (hot[0], hot[1]), FORMAT))
            .ok_or_else(|| format!("{def}: no frame {frame}"))?;
        cursor.draw(&mut screen, kept.pointer[0], kept.pointer[1]);
    }
    let out = &options.out;
    if let Some(dir) = out.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(out, h3_render::png::encode(&screen)).map_err(|e| format!("{}: {e}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn the_options() {
        let o = Options::parse(
            Kind::Guild,
            &args(&[
                "k.toml",
                "--out",
                "o.png",
                "--install",
                "i",
                "--map",
                "m",
                "--packs",
                "p",
            ]),
        )
        .unwrap();
        assert_eq!(
            o,
            Options {
                kind: Kind::Guild,
                kept: "k.toml".into(),
                install: "i".into(),
                map: "m".into(),
                packs: "p".into(),
                out: "o.png".into(),
            }
        );
        assert!(Options::parse(Kind::Fort, &args(&["--out", "o.png"])).is_err());
        assert!(Options::parse(Kind::Fort, &args(&["k.toml"])).is_err());
        assert!(Options::parse(Kind::Fort, &args(&["k.toml", "--out"])).is_err());
        assert!(Options::parse(Kind::Fort, &args(&["k.toml", "--size", "2"])).is_err());
    }
}
