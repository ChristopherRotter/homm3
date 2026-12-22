//! `hall`: the hall, and a building's dialog over it, drawn at a still of the original's (E24 M7
//! T4c1; `docs/epics/E24-design-m7.md` §7.25 to §7.27), for the comparison with the recorded
//! stills (`h3map.py drawn`, the runbook's "The hall's stills"): a kept live part
//! (`clients/map/town/kept/hall-<id>.toml`) and its still's entry in the set beside `kept/`
//! (`hall.toml`: its situation, its town's anchor, its hovers, the slot whose dialog opens, by a
//! left press or held by a right one, the dialog's hovers).
//!
//! The situation is begun by the engine as the dialogs' are (`crate::creature::begin`); the
//! town's buildings and the hall's offer are the engine's (its town and `GameState::town_offer`,
//! each by original id), checked against the kept ones (the buildings of its record: the town
//! screen's display pieces and companions are not the engine's); the owner's Capitol the view's
//! towns', since E24 M7 T4d1 the boat spot the view's too (`TownBuildings::water`, MCL-Q305),
//! checked against the kept spot for a faction with a Shipyard (the original keeps none for the
//! others, the engine the map's). Two facts are the kept part's, as the harness wrote them into
//! the original's game: the treasury (the engine starts from a difficulty's row: what is paid is
//! the buildable ones the kept treasury holds, the original's own test 0x46177A) and the day's
//! mark (a town built today: nothing buildable). The
//! hall (`h3_map_view::town::hall`) and the dialog (`town::build`) are opened, the still's hovers
//! played, and their items checked against the kept ones (each shown or not, disabled or not, a
//! DEF item's frame, its box; a text where its label is the text itself): a difference fails.
//! Then drawn in the original's profile: the hall, the kingdom's resource bar, the dialog with its
//! shadow, the map's arrow at the kept pointer (none while a popup is held). *Provisional* (the
//! agent's): the command's form.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::{PlayerId, TownId};
use h3_game::BuildingSet;
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::{FORMAT, compose};
use h3_map_view::live::Date;
use h3_map_view::panels;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::town::build::{Build, Record, Shows};
use h3_map_view::town::hall::{self, Facts, Hall};
use h3_render::Bugs;
use h3_ui::cursor::Cursor;
use h3_ui::ui::{Dialog, Item, Shown};
use serde::Deserialize;

use crate::files;
use crate::town::{load_table, load_town_layout};
use h3_battle_client::writes;

/// The screen's size.
const SCREEN: [u32; 2] = [800, 600];
/// Red, the stills' screen player.
const RED: PlayerId = PlayerId::new(0);
/// A kept item's state bits: shown, disabled.
const SHOWN: u16 = 4;
/// Disabled.
const DISABLED: u16 = 8;
/// A button disabled by its own (the recruit dialog's Recruit at the amount 0: E24 M7 T5c1, the
/// fort's hire).
const DISABLED_BUTTON: u16 = 0x20;
/// The id the original's cost items share.
const SHARED: u16 = 65_535;
/// No boat spot (+0x8).
const NO_SPOT: [u8; 2] = [255, 255];
/// The font of the build dialog's requirements.
pub(crate) const REQUIREMENTS_FONT: &str = "SMALFONT.FNT";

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
                .ok_or_else(|| format!("hall: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("hall: unexpected `{other}`")),
            }
        }
        Ok(Self {
            kept: kept.ok_or("hall: which kept live part?")?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("hall: --out is required")?,
        })
    }
}

/// Runs the command.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match draw(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("hall: {message}");
            ExitCode::FAILURE
        }
    }
}

/// A kept item: [id, state, frame, label, x, y, width, height].
pub(crate) type KeptItem = (u16, u16, i32, String, i32, i32, i32, i32);

/// A hall still's kept live part (`h3map.py hall`).
#[derive(Debug, Deserialize)]
struct Kept {
    owner: i32,
    faction: u8,
    standing: Vec<u8>,
    every_built: Vec<u8>,
    mark: u8,
    spot: [u8; 2],
    resources: [i32; 7],
    hall: Vec<KeptItem>,
    build: Vec<KeptItem>,
    pointer: [i32; 2],
}

/// A still of the hall's set (`<map>/town/hall.toml`).
#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    situation: String,
    town: [u16; 2],
    #[serde(default)]
    hovers: Vec<[i32; 2]>,
    slot: Option<u8>,
    #[serde(default)]
    right: bool,
    #[serde(default)]
    dialog_hovers: Vec<[i32; 2]>,
}

/// The set's file.
#[derive(Debug, Deserialize)]
struct Set {
    still: Vec<Entry>,
}

/// The still's entry of the kept part `<set>/kept/hall-<id>.toml` and the set's directory.
fn entry_of(kept: &Path) -> Result<(Entry, PathBuf), String> {
    let set_dir = kept
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| format!("{}: not in a set's kept/", kept.display()))?;
    let id = kept
        .file_stem()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix("hall-"))
        .ok_or_else(|| format!("{}: no hall still's id", kept.display()))?;
    let path = set_dir.join("hall.toml");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let set: Set = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let entry = set
        .still
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| format!("no hall still `{id}` in {}", path.display()))?;
    Ok((entry, set_dir.to_path_buf()))
}

/// Where `dialog` drawn as `shown` differs from the original's `kept` items (by id; the ids two
/// kept items share left out): shown or not, disabled or not, a DEF item's frame, the box, a text
/// whose label is the text itself.
pub(crate) fn differences(dialog: &Dialog, shown: &Shown, kept: &[KeptItem]) -> Vec<String> {
    let mut out = Vec::new();
    for item in &dialog.items {
        let id = item.id();
        let mut found = kept.iter().filter(|k| k.0 == id);
        let (Some(k), None) = (found.next(), found.next()) else {
            continue;
        };
        if id == SHARED {
            continue;
        }
        let (_, state, frame, label, x, y, w, h) = k;
        let ours = shown.state(id);
        if (state & SHOWN != 0) == ours.hidden {
            out.push(format!("{id}: shown {} (kept state {state})", !ours.hidden));
        }
        if (state & (DISABLED | DISABLED_BUTTON) != 0) != ours.disabled {
            out.push(format!(
                "{id}: disabled {} (kept state {state})",
                ours.disabled
            ));
        }
        if let Item::Def(def) = item {
            let ours = shown.frames.get(&id).copied().unwrap_or(def.frame);
            if i64::from(ours) != i64::from(*frame) {
                out.push(format!("{id}: frame {ours} (kept {frame})"));
            }
        }
        if let Some(([ix, iy], [iw, ih])) = item.area() {
            let at = [dialog.place[0] + ix, dialog.place[1] + iy, iw, ih];
            if at != [*x, *y, *w, *h] {
                out.push(format!("{id}: box {at:?} (kept {:?})", [x, y, w, h]));
            }
        }
        let text = matches!(item, Item::Label(_) | Item::Text(_));
        if text && !label.starts_with('[') && !ours.hidden {
            let ours = shown.texts.get(&id).map_or("", String::as_str);
            if ours != label.as_str() {
                out.push(format!("{id}: text {ours:?} (kept {label:?})"));
            }
        }
    }
    out
}

#[allow(clippy::too_many_lines)] // the still's steps in their order, one function as `town`'s
fn draw(options: &Options) -> Result<(), String> {
    let path = &options.kept;
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let kept: Kept = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let (entry, set_dir) = entry_of(path)?;
    if kept.owner != 0 {
        return Err(format!("the town is not Red's (owner {})", kept.owner));
    }
    // The situation begun by the engine; its town at the entry's anchor.
    let situation = set_dir
        .join("situations")
        .join(format!("{}.toml", entry.situation));
    let begun = crate::creature::begin(&situation, (&options.install, &options.packs), 0)?;
    let rules = &begun.rules;
    let [ax, ay] = entry.town;
    let town = (begun.view.towns.iter())
        .find(|t| t.anchor.x == ax && t.anchor.y == ay && t.anchor.level == 0)
        .ok_or_else(|| format!("no town anchored at {:?}", entry.town))?;
    let id = TownId::new(town.town);
    let engine_town = (begun.state.towns().get(id)).ok_or("the engine has no such town")?;
    let town_record = rules
        .towns()
        .town(engine_town.faction())
        .ok_or("the rules have no record of the town's faction")?;
    let record = Record::of(rules, kept.faction).ok_or("no record of the kept faction")?;
    // The original ids of a set's buildings, ascending.
    let originals = |set: BuildingSet| -> Vec<u8> {
        let mut ids: Vec<u8> = set
            .iter()
            .filter_map(|id| town_record.building(id).and_then(|b| b.original_id))
            .collect();
        ids.sort_unstable();
        ids
    };
    let standing = originals(engine_town.standing(town_record));
    let every_built = originals(engine_town.built());
    let recorded = |set: &[u8]| -> Vec<u8> {
        let mut ids: Vec<u8> = (set.iter().copied())
            .filter(|&b| record.entry(b).is_some())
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
    let offer = (begun.state.town_offer(rules, RED, id)).ok_or("Red has no offer of the town")?;
    let possible = originals(offer.possible);
    let built_today = kept.mark != 0;
    let buildable = if built_today {
        Vec::new()
    } else {
        originals(offer.buildable)
    };
    let pays = |b: &u8| {
        record.entry(*b).is_some_and(|e| {
            (e.cost.iter()).all(|&(r, amount)| {
                (kept.resources.get(usize::from(r)))
                    .is_some_and(|&have| i64::from(have) >= i64::from(amount))
            })
        })
    };
    let payable: Vec<u8> = buildable.iter().copied().filter(pays).collect();
    let holds_capitol = (begun.view.towns.iter()).any(|t| t.owner == Some(0) && t.capitol);
    // The boat spot the view's (E24 M7 T4d1, MCL-Q305), the original's spot kept: the original
    // keeps one only for a faction with a Shipyard (the hall's only reader), the engine the map's.
    let water = town.buildings.as_ref().is_some_and(|b| b.water);
    let shipyard = record.entry(hall::SHIPYARD).is_some();
    if shipyard && water != (kept.spot != NO_SPOT) {
        return Err(format!(
            "the engine's boat spot is not the original's: water {water} (kept spot {:?})",
            kept.spot
        ));
    }
    let facts = Facts {
        faction: kept.faction,
        viewer: 0,
        standing: &standing,
        every_built: &every_built,
        built_today,
        possible: &possible,
        buildable: &buildable,
        payable: &payable,
        holds_capitol,
        water,
        own: true,
    };
    // The art, the texts, the archives.
    let table = load_table(&options.map)?;
    let layout = load_town_layout(&options.map)?;
    let adventure = files::load_layout(&options.map)?;
    let art = (table.faction(kept.faction))
        .and_then(|f| f.hall.as_ref())
        .ok_or_else(|| format!("no hall in the town table of the faction {}", kept.faction))?;
    let icons = (layout.hall_icons.get(usize::from(kept.faction)))
        .ok_or("no hall icons of the faction")?
        .clone();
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
    load(&mut batch, REQUIREMENTS_FONT)?;
    // The hall opened, its hovers played.
    let bar = &layout.kingdom_bar;
    let mut hall = Hall::open(&layout.hall, (art, &icons), &facts, &catalogue);
    for &point in &entry.hovers {
        hall.hover((bar, point), &facts, &catalogue);
    }
    let mut build = None;
    if let Some(building) = entry.slot {
        let k = (hall.slots.iter().position(|&b| b == building))
            .ok_or_else(|| format!("no slot shows the building {building}"))?;
        let k = u16::try_from(k).map_err(|e| e.to_string())?;
        let ([x, y], [w, h]) = (hall.dialog.item(hall::id::PICTURE + k))
            .and_then(Item::area)
            .ok_or("no slot's picture")?;
        hall.hover((bar, [x + w / 2, y + h / 2]), &facts, &catalogue);
        let missing = record.missing(building, &every_built);
        let empty = h3_map_view::town::build::Entry::default();
        let shows = Shows {
            building,
            entry: record.entry(building).unwrap_or(&empty),
            missing: &missing,
            popup: entry.right,
        };
        let font = batch
            .font(REQUIREMENTS_FONT)
            .ok_or("no requirements' font")?;
        let mut open = Build::open(&layout.build, (&icons, font), &facts, shows, &catalogue);
        if !entry.right {
            for &point in entry.dialog_hovers.iter().chain([&kept.pointer]) {
                open.hover(point, &catalogue);
            }
        }
        build = Some(open);
    } else {
        hall.hover((bar, kept.pointer), &facts, &catalogue);
    }
    // The items against the original's.
    let mut found = differences(&hall.dialog, &hall.shown, &kept.hall);
    if let Some(open) = &build {
        found.extend(differences(&open.dialog, &open.shown, &kept.build));
    }
    if !found.is_empty() {
        return Err(format!(
            "the items are not the original's:\n  {}",
            found.join("\n  ")
        ));
    }
    // Drawn: the hall, the kingdom's bar, the dialog.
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
    let draws = (hall.dialog.draws(&hall.shown, players).into_iter())
        .chain(bar.draws(&bar_shown, players))
        .chain(build.iter().flat_map(|b| b.dialog.draws(&b.shown, players)));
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
    let mut screen = compose(&scene, &batch, SCREEN).map_err(|e| e.to_string())?;
    // The map's arrow at the kept pointer, none while a popup is held.
    if !entry.right {
        let art = &adventure.cursor;
        load(&mut batch, &art.def)?;
        let hot = (art
            .hot
            .get(usize::try_from(art.arrow).unwrap_or(usize::MAX)))
        .copied()
        .unwrap_or_default()
        .map(|h| u32::try_from(h).unwrap_or(0));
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
}
