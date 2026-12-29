//! `render`: a still of the adventure screen (E24 M1 T3b1): a map's static art from its `.h3m`,
//! the live part at the map's start (every tile explored but a chosen rectangle, the moment from
//! a time), the objects' shapes and the scene at a view, its assets from the installation copy's
//! archives, composed and written as a PNG. The comparisons with the original (T3b2 to T5b2)
//! give the live part read from its memory (`--live`: the palette step, the frame step, the
//! viewer, the objects' phases and what the random ones became, the heroes and boats, the owners,
//! the explored tiles and the path's arrows).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_game::GameRuleset;
use h3_map::Limits;
use h3_map::model::Pos;
use h3_map::writer::ObjectTemplate;
use h3_map_view::art::{MapArt, TemplateArt};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::engine;
use h3_map_view::hover::{self, Facts, Hover};
use h3_map_view::levels::LevelUp;
use h3_map_view::live::{
    Arrow, Buttons, Cast, Chosen, Drawn, Explored, Kingdom, Live, LiveBoat, LiveHero, Moment, Seat,
    Status, TOWN_CLASS, Turn,
};
use h3_map_view::objects::{self, DrawLists};
use h3_map_view::popup;
use h3_map_view::scene::{self, Draw, ViewAt};
use h3_map_view::tables::{PATH_FRAMES, Tables};
use h3_map_view::timeline::Rules;
use h3_render::Bugs;

use crate::files;
use h3_battle_client::writes;

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    map_file: PathBuf,
    view: ViewAt,
    at: u32,
    cycles: Option<u32>,
    live: Option<PathBuf>,
    record: Option<PathBuf>,
    packs: PathBuf,
    check: bool,
    viewer: u8,
    hidden: Vec<[i32; 4]>,
    bugs: Bugs,
    install: PathBuf,
    map: PathBuf,
    out: Option<PathBuf>,
    list: bool,
}

/// Parses comma-separated integers, exactly `N` of them (`what` names them in the message).
fn numbers<const N: usize>(value: &str, what: &str) -> Result<[i32; N], String> {
    let parsed: Result<Vec<i32>, _> = value.split(',').map(|v| v.trim().parse()).collect();
    parsed
        .ok()
        .and_then(|v| <[i32; N]>::try_from(v).ok())
        .ok_or_else(|| format!("render: {what} must be {N} integers separated by commas"))
}

impl Options {
    /// The map file it draws (E24 L8: `crate::screens`' game begins on it).
    pub(crate) fn map_file(&self) -> &Path {
        &self.map_file
    }

    /// Parses `<map.h3m> --view <x>,<y>[,<z>] [--at <ms>] [--cycles <k>] [--live <live.toml>]
    /// [--record <record.jsonl> [--packs <dir>] [--check]] [--viewer <0-7>]
    /// [--hidden <x0>,<y0>,<x1>,<y1>]... [--bugs fixed|original] [--install <dir>] [--map <dir>]
    /// [--out <file.png>] [--list]`. `--record` (E24 M4 T3a) takes the live part's map view from
    /// a whole game's record's start, after `--live`'s; `--check` compares it with `--live`'s
    /// and draws nothing. `--check` without `--record` or `--live`, and `--packs` without
    /// `--record`, are refused (E24 M4 T6, R4-2: a check that compares nothing must not pass).
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut rest = args.iter();
        let mut map_file = None;
        let (mut view, mut at, mut cycles, mut viewer, mut hidden) = (None, 0, None, 0, Vec::new());
        let (mut live, mut record, mut packs, mut check) = (None, None, None, false);
        let (mut bugs, mut install, mut map, mut out, mut list) =
            (Bugs::Fixed, None, None, None, false);
        while let Some(arg) = rest.next() {
            if arg == "--list" {
                list = true;
                continue;
            }
            if arg == "--check" {
                check = true;
                continue;
            }
            if !arg.starts_with("--") {
                if map_file.replace(PathBuf::from(arg)).is_some() {
                    return Err("render: one map only".into());
                }
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("render: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--view" => {
                    let v = numbers::<3>(value, "--view")
                        .or_else(|_| numbers::<2>(value, "--view").map(|[x, y]| [x, y, 0]))?;
                    let z = u8::try_from(v[2]).map_err(|_| "render: --view's level is 0 or 1")?;
                    view = Some(ViewAt {
                        x: v[0],
                        y: v[1],
                        z,
                    });
                }
                "--at" => {
                    at = value
                        .parse()
                        .map_err(|_| "render: --at takes milliseconds")?
                }
                "--cycles" => {
                    cycles = Some(
                        value
                            .parse()
                            .map_err(|_| "render: --cycles takes a count of steps")?,
                    );
                }
                "--viewer" => {
                    viewer = value
                        .parse()
                        .ok()
                        .filter(|&c: &u8| c < 8)
                        .ok_or("render: --viewer takes a colour, 0-7")?;
                }
                "--live" => live = Some(PathBuf::from(value)),
                "--record" => record = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--hidden" => hidden.push(numbers::<4>(value, "--hidden")?),
                "--bugs" => {
                    bugs = match value.as_str() {
                        "fixed" => Bugs::Fixed,
                        "original" => Bugs::Original,
                        _ => return Err("render: --bugs takes fixed or original".into()),
                    };
                }
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("render: unknown option `{other}`")),
            }
        }
        if record.is_none() {
            if check {
                return Err("render: --check compares a record's start: it needs --record".into());
            }
            if packs.is_some() {
                return Err("render: --packs reads a record's rules: it needs --record".into());
            }
        }
        if check && live.is_none() {
            return Err(
                "render: --check compares the record's start with a capture's: it needs \
                        --live"
                    .into(),
            );
        }
        Ok(Self {
            map_file: map_file.ok_or("render: which map?")?,
            view: view.ok_or("render: --view is required")?,
            at,
            cycles,
            live,
            record,
            packs: packs.unwrap_or_else(files::default_packs),
            check,
            viewer,
            hidden,
            bugs,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            out,
            list,
        })
    }

    /// The PNG's path: `--out`, else `clients/out/map/<stem>-v<x>_<y>_<z>[-<ms>ms].png`.
    fn out(&self) -> PathBuf {
        self.out.clone().unwrap_or_else(|| {
            let stem = self
                .map_file
                .file_stem()
                .map_or_else(|| "map".into(), |s| s.to_string_lossy().into_owned());
            let ViewAt { x, y, z } = self.view;
            let moment = if self.at > 0 {
                format!("-{}ms", self.at)
            } else {
                String::new()
            };
            files::default_map()
                .join("../out/map")
                .join(format!("{stem}-v{x}_{y}_{z}{moment}.png"))
        })
    }
}

pub fn run(options: &Options) -> ExitCode {
    match render(options) {
        Ok(said) => {
            println!("render: {said}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("render: {message}");
            ExitCode::FAILURE
        }
    }
}

/// What `--check` compares besides the choices (`engine::differences`, the mouse-over).
const COMPARED: &str = "the viewer, the explored tiles, the objects in sight (pictures and \
                        owners), the heroes and boats on explored tiles, the kingdom, the status \
                        window, the kingdom's window, the mouse-over over every explored tile";

/// The check's verdict (E24 M4 T6, R4-6): what the record's start `found` differs in from the
/// capture `theirs`, with the mouse-overs' differences `hover` (none when the capture has no
/// `[hover]`: a capture from before E24 M4 T3b2, which then fails, as the design's comparison
/// holds the mouse-over, §5.11); else what it compared, the choices only when the capture made
/// them (`[chosen]`: a situation's `choose`, by design, §5.10), named as not compared otherwise.
fn verdict(
    mut found: Vec<String>,
    hover: Option<Vec<String>>,
    theirs: &toml::Table,
) -> Result<String, Vec<String>> {
    match hover {
        Some(differences) => found.extend(differences),
        None => found.push("the capture has no `[hover]`: the mouse-over not compared".into()),
    }
    if !found.is_empty() {
        return Err(found);
    }
    Ok(if theirs.contains_key("chosen") {
        format!("compared {COMPARED} and the choices")
    } else {
        format!("compared {COMPARED}; not compared: the choices (the capture holds no `[chosen]`)")
    })
}

/// The map a still is drawn from, for what is drawn over it ([`rendered`]).
pub(crate) struct Laid<'a> {
    pub art: &'a MapArt,
    pub live: &'a Live,
    pub shapes: &'a objects::Shapes,
    pub tables: &'a Tables,
    pub layout: &'a h3_map_view::layout::AdventureLayout,
    pub archives: &'a [h3_formats::lod::LodArchive<'a>],
    pub view: ViewAt,
    pub bugs: Bugs,
}

/// The parked mouse over what is drawn over a still.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mouse {
    /// The still's own cursor.
    Still,
    /// A frame of the default cursor, as a window set it.
    Default(u32),
    /// Hidden.
    Hidden,
}

/// What is drawn over a still's screen before its parked cursor, with its decoded assets; the
/// cursor it leaves.
pub(crate) type Over<'o> =
    dyn FnMut(&Laid<'_>, &mut Batch, &mut h3_render::screen::Screen) -> Result<Mouse, String> + 'o;

/// Draws the still (or checks the record's start: `--check`); what `run` prints after
/// `render: `.
fn render(options: &Options) -> Result<String, String> {
    rendered(options, None)
}

/// [`render`], with `over` drawn over the screen (E24 M6 T6g: the view of the world's window,
/// `crate::world`).
pub(crate) fn rendered(options: &Options, over: Option<&mut Over<'_>>) -> Result<String, String> {
    let mut tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let path = &options.map_file;
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    // A shipped map is gzip-compressed, the writer's (a situation's) is not.
    let raw = if bytes.starts_with(&[0x1F, 0x8B]) {
        h3_map::read(&bytes, &Limits::default())
    } else {
        h3_map::parse(&bytes, &Limits::default())
    }
    .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut art = MapArt::from_raw(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut live = Live::at_start(Some(&raw), &art, options.viewer, &tables.map.towns);
    live.moment = Moment::at(options.at, tables.map.cycle_ms, tables.map.frame_ms);
    if let Some(cycles) = options.cycles {
        live.moment.cycles = cycles;
        live.moment.river_cycles = cycles;
    }
    let archive_bytes = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&archive_bytes)?;
    tables.texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let mut pointer = None;
    let templates = files::templates(&archives)?;
    // A whole game's record's start (E24 M4 T3a), built on the map file's own art before
    // `--live` changes it (E24 M4 T6, R4-3: a random dwelling's template the capture's).
    let start = options
        .record
        .as_ref()
        .map(|path| record_start(path, &bytes, &templates, &tables, &options.packs))
        .transpose()?;
    if let Some(path) = &options.live {
        pointer = read_live(path, options.view, &mut art, &mut live, &templates)?;
    }
    if let (Some(path), Some(start)) = (&options.record, &start) {
        // Its map view's live part after the capture's, or compared with it.
        if options.check {
            let theirs_path = options
                .live
                .as_ref()
                .ok_or("--check compares the record's start with --live's")?;
            let theirs = read_table(theirs_path)?;
            let found = engine::differences(start, &theirs);
            // The mouse-over over every explored tile (E24 M4 T3b2, design §5.11): the record's
            // start applied after the capture's, as a still draws it.
            let (mut our_art, mut ours) = (art.clone(), live.clone());
            let label = path.display().to_string();
            apply_live(
                &label,
                &start.table,
                options.view,
                &mut our_art,
                &mut ours,
                (&templates, true),
            )?;
            let hover = hover_differences(&archives, &tables, &our_art, &ours, &art, &live)?;
            return verdict(found, hover, &theirs)
                .map(|compared| {
                    format!("{}: its start is the capture's: {compared}", path.display())
                })
                .map_err(|found| {
                    format!(
                        "{}: its start differs from {}: {}",
                        path.display(),
                        theirs_path.display(),
                        found.join("; ")
                    )
                });
        }
        let label = path.display().to_string();
        apply_live(
            &label,
            &start.table,
            options.view,
            &mut art,
            &mut live,
            (&templates, true),
        )?;
    }
    hide(&art, &mut live, options.view.z, &options.hidden);
    // The status bar's hint of the parked mouse (E24 M3 T6a1, design §4.10).
    if let Some(point) = pointer {
        live.hint = Some(hover::parked_hint(&layout, &live, art.levels, point));
    }
    let mut shapes = files::load_shapes(&archives, &objects::pictures(&art, &live))?;
    // A still's pointer over the view (E24 M4 T3b2, design §5.11): the map's hint and cursor at its
    // tile with the hero selected at the start, as the mouse's move there shows them (0x40E360).
    let rules = Rules::new(&tables, &layout, options.bugs);
    let mut frame = layout.cursor.arrow;
    if let Some(point) = pointer.filter(|&p| rules.over_view(p))
        && live.hover.is_some()
    {
        let lists = (0..art.levels)
            .map(|z| {
                let z = u8::try_from(z).map_err(|_| format!("level {z}"))?;
                DrawLists::build(&art, &live, &shapes, z).map_err(|e| e.to_string())
            })
            .collect::<Result<Vec<_>, String>>()?;
        if let Some(over) = Hover::new(&art, &live, &tables.records, &lists) {
            let tile = rules.tile_at(options.view, point);
            if over.explored(tile) {
                let selected = over.start_selection(&live.kingdom);
                let middle = rules.column_at(point) == rules.middle;
                live.hint = Some(over.hint(tile, middle, selected));
                frame = over.cursor(tile, selected, true).frame;
            }
        }
    }
    let heroes: Vec<String> = tables
        .map
        .heroes
        .defs()
        .into_iter()
        .map(|(d, _)| d)
        .collect();
    files::load_frames(&archives, &heroes, &mut shapes)?;
    let scene = scene::scene(
        &art,
        &live,
        &tables,
        &layout,
        &shapes,
        options.view,
        options.bugs,
    )
    .map_err(|e| e.to_string())?;
    if options.list {
        print_list(&scene);
    }
    let mut batch = Batch::default();
    for name in batch::names(&scene) {
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())?;
    }
    let mut screen = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
    let mut mouse = Mouse::Still;
    if let Some(over) = over {
        let laid = Laid {
            art: &art,
            live: &live,
            shapes: &shapes,
            tables: &tables,
            layout: &layout,
            archives: &archives,
            view: options.view,
            bugs: options.bugs,
        };
        mouse = over(&laid, &mut batch, &mut screen)?;
    }
    if let Some([x, y]) = pointer.filter(|_| mouse != Mouse::Hidden) {
        // The parked mouse's cursor (E24 M3 T2a): the arrow, as the mouse manager draws it over
        // all (0x50D8B0) at the point less its hot spot; since E24 M4 T3b2 over the view the
        // map's cursor there.
        let art = &layout.cursor;
        let (def, frame) = match mouse {
            Mouse::Default(frame) => (&art.default_def, frame),
            _ => (&art.def, frame),
        };
        let name = def.to_ascii_uppercase();
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())?;
        let [hx, hy] = match mouse {
            Mouse::Default(_) => art.default_hot,
            _ => usize::try_from(frame)
                .ok()
                .and_then(|f| art.hot.get(f).copied())
                .unwrap_or_default(),
        };
        let hot = (
            u32::try_from(hx).unwrap_or(0),
            u32::try_from(hy).unwrap_or(0),
        );
        let cursor = batch
            .sprite(&name)
            .and_then(|s| h3_ui::cursor::Cursor::read(s, frame, hot, screen.format()))
            .ok_or_else(|| format!("{def}: no frame {frame}"))?;
        cursor.draw(&mut screen, x, y);
    }
    let out = options.out();
    if let Some(dir) = out.parent() {
        writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    writes::write(&out, h3_render::png::encode(&screen))
        .map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(format!("wrote {}", out.display()))
}

/// What differs between the mouse-overs of two live parts (`ours` with its art `our_art`, and
/// `theirs` with `art`) over every explored tile ([`Hover::differences`]); none when either has
/// no facts (nothing compared).
fn hover_differences(
    archives: &[h3_formats::lod::LodArchive<'_>],
    tables: &Tables,
    our_art: &MapArt,
    ours: &Live,
    art: &MapArt,
    theirs: &Live,
) -> Result<Option<Vec<String>>, String> {
    let mut defs = objects::pictures(our_art, ours);
    defs.extend(objects::pictures(art, theirs));
    defs.sort_unstable();
    defs.dedup();
    let shapes = files::load_shapes(archives, &defs)?;
    let hover = |art: &MapArt, live: &Live| -> Result<Option<std::sync::Arc<Hover>>, String> {
        let lists = (0..art.levels)
            .map(|z| {
                let z = u8::try_from(z).map_err(|_| format!("level {z}"))?;
                DrawLists::build(art, live, &shapes, z).map_err(|e| e.to_string())
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Hover::new(art, live, &tables.records, &lists))
    };
    let (Some(a), Some(b)) = (hover(our_art, ours)?, hover(art, theirs)?) else {
        return Ok(None);
    };
    Ok(Some(a.differences(
        &ours.kingdom,
        &b,
        &theirs.kingdom,
        &art.hero_names,
        &tables.texts,
    )))
}

/// The start of the whole game's record at `path` on the map file `map` (its bytes), under the
/// rules of the record's packs and profile read from `packs` (`h3_map_view::engine`), the
/// tables' towns' pictures and records: built on the map file's own art (`MapArt::from_raw`),
/// never on one a capture changed (E24 M4 T6, R4-3).
fn record_start(
    path: &Path,
    map: &[u8],
    templates: &[ObjectTemplate],
    tables: &Tables,
    packs: &Path,
) -> Result<engine::Start, String> {
    let failed = |why: &dyn std::fmt::Display| format!("{}: {why}", path.display());
    let (loaded, rules) = load_record(path, map, packs)?;
    let raw = loaded
        .file
        .as_ref()
        .map(|f| &f.raw)
        .ok_or_else(|| failed(&"no map file"))?;
    let art = MapArt::from_raw(raw).map_err(|e| failed(&e))?;
    engine::start(
        &loaded,
        engine::Art::File(&art),
        templates,
        &tables.map.towns,
        &tables.records,
        &rules,
    )
    .map_err(|e| failed(&e))
}

/// The whole game's record at `path` checked against the map file `map` (its bytes), with the
/// rules of its packs and profile read from `packs` (E24 M4 T3a; T4a2 plays its walks and turns).
/// The record is decoded once (E24 M4 T6, R4-10).
pub fn load_record(
    path: &Path,
    map: &[u8],
    packs: &Path,
) -> Result<(engine::Loaded, GameRuleset), String> {
    let failed = |why: &dyn std::fmt::Display| format!("{}: {why}", path.display());
    let text = fs::read_to_string(path).map_err(|e| failed(&e))?;
    let record = engine::parse(&text).map_err(|e| failed(&e))?;
    let manifest = &record.header.manifest;
    let ids: Vec<String> = manifest.packs.iter().map(|p| p.id.clone()).collect();
    let rules = h3_files::adventure::load_rules(packs, &ids, &manifest.profile)
        .map_err(|e| format!("{}: {e}", packs.display()))?;
    let loaded = engine::check(record, map, &rules).map_err(|e| failed(&e))?;
    Ok((loaded, rules))
}

/// The tiles of the rectangles `hidden` (`[x0, y0, x1, y1]`, corners included) on level `z` left
/// unexplored; each rectangle clamped to the map (E24 M1 T6b, the reviewer's R2-13: a huge one
/// took long).
pub fn hide(art: &MapArt, live: &mut Live, z: u8, hidden: &[[i32; 4]]) {
    let last = i32::try_from(art.size)
        .unwrap_or(i32::MAX)
        .saturating_sub(1);
    let on_map = |v: i32| v.clamp(0, last);
    for &[x0, y0, x1, y1] in hidden {
        for y in on_map(y0.min(y1))..=on_map(y0.max(y1)) {
            for x in on_map(x0.min(x1))..=on_map(x0.max(x1)) {
                live.explored.set(x, y, z, false);
            }
        }
    }
}

/// The artifacts' class.
const ARTIFACT_CLASS: u32 = 5;

/// The random dwellings' classes (216 any, 217 of a level, 218 of a faction).
const RANDOM_DWELLINGS: [u32; 3] = [216, 217, 218];

/// The original's live part as the harness read it (`h3map.py still`'s `live.toml`): `cycles`,
/// the palette step, and `river_cycles` the rivers' when it differs (E24 M1 T6a: one fewer when
/// the original's load ran a tick between the terrains' DEFs and the rivers', design §1.6;
/// otherwise `cycles`); `frames`, the objects' frame step the screen shows; `viewer`, the viewing
/// player's colour; `phases`, every object's animation phase in the map's order; `anchors`, every
/// object's anchor in that order, which must be the map's (so the phases are the objects' own; a
/// random object's may differ, T5);
/// `defs` and `classes`, every object's template in the original's memory, its DEF and its class
/// and subclass, in that order: one that differs from the map's is what a random object became
/// (E24 M1 T4b, design §2.7), its own picture the last of the game's `templates` of that class and
/// subclass (MCL-Q3); `heroes` and `boats` (E24 M1 T5a), the heroes and empty boats the view
/// draws, each `[x, y, level, class, facing, owner, boat type, boat colour]` (the boat's -1 -1 on
/// land) and `[x, y, level, type, facing]`; `explored` (E24 M1 T5b2), the viewer's explored
/// tiles, a string per row of every level in turn (level by level, rows top to bottom), `1` a tile
/// explored and `0` not; `path` (T5b2), the path shown, each arrow `[x, y, level, arrow]`; `view`,
/// the view's top-left and level the original showed, which must be `--view` (E24 M1 T6b, the
/// reviewer's R2-3); `kingdom` (E24 M3 T2a, design §4.1), what the panels show of the viewer's
/// kingdom: `{ heroes = [[asleep, movable, portrait, points, mana], ...], towns = [[faction, fort,
/// built], ...], selected = [<0 none, 1 a hero, 2 a town>, <its place in its list>], tops =
/// [<heroes>, <towns>], quests = <0 or 1> }` (since E24 M3 T4a; the heroes' points as the hero
/// list shows them, T4b); `buttons`
/// (T2a), move hero's and next hero's states as the original last set them, `[move, next]`, 1
/// enabled; `pointer`
/// (T2a), where the parked mouse is, returned; the table `[hover]` (E24 M3 T6a1, design §4.10),
/// the mouse-over's facts ([`Facts::read`]); `realm` (E24 M3 T6b2, design §4.14), the kingdom's
/// window as the original would build it, a `status` of kind 2. Each key is optional (`defs` and `classes`
/// together); other keys are left. The file's `cycles`, `frames` and `viewer` override
/// `--cycles`, `--at` and `--viewer`: the comparisons draw the original's.
pub fn read_live(
    path: &Path,
    view: ViewAt,
    art: &mut MapArt,
    live: &mut Live,
    templates: &[ObjectTemplate],
) -> Result<Option<[i32; 2]>, String> {
    let table = read_table(path)?;
    let pointer = apply_live(
        &path.display().to_string(),
        &table,
        view,
        art,
        live,
        (templates, true),
    )?;
    // A town the map names (E24 M4 T3b2): its name from the map, a capture's alone (since E24 M5
    // T4c, design §5.29: no map text reaches an engine's table, `apply_live`).
    if let Some(facts) = live.hover.as_mut().filter(|_| table.contains_key("hover")) {
        facts.name_towns(&art.town_names);
    }
    Ok(pointer)
}

/// A live part's file (`live.toml`) read as its table.
pub fn read_table(path: &Path) -> Result<toml::Table, String> {
    let failed = |why: &str| format!("{}: {why}", path.display());
    let text = fs::read_to_string(path).map_err(|e| failed(&e.to_string()))?;
    text.parse()
        .map_err(|e: toml::de::Error| failed(&e.to_string()))
}

/// A live part's table applied as [`read_live`] applies its file's, `label` naming it in a
/// message (E24 M4 T3a: a record's start, `h3_map_view::engine`, as a capture's). Since E24 M5
/// T4c (design §5.29) it puts no map text in (a capture's towns the map names: [`read_live`]'s),
/// so an engine's table, play's, shows the engine's names alone. `file`: whether `live` is a map
/// file's start, its towns drawn by their buildings and checked against the table's; play's told
/// art's is not (E24 M8 T2b3b2: no file, the table's towns as the view shows them).
pub fn apply_live(
    label: &str,
    table: &toml::Table,
    view: ViewAt,
    art: &mut MapArt,
    live: &mut Live,
    (templates, file): (&[ObjectTemplate], bool),
) -> Result<Option<[i32; 2]>, String> {
    let mut resolved = vec![false; art.objects.len()];
    let failed = |why: &str| format!("{label}: {why}");
    let number = |key: &str| -> Result<Option<u32>, String> {
        table.get(key).map_or(Ok(None), |v| {
            v.as_integer()
                .and_then(|n| u32::try_from(n).ok())
                .map(Some)
                .ok_or_else(|| failed(&format!("`{key}` is not a count")))
        })
    };
    if let Some(theirs) = table.get("view") {
        let ours = [i64::from(view.x), i64::from(view.y), i64::from(view.z)];
        let theirs: Option<Vec<i64>> = theirs
            .as_array()
            .and_then(|a| a.iter().map(toml::Value::as_integer).collect());
        if theirs.as_deref() != Some(&ours[..]) {
            return Err(failed(&format!(
                "the original showed the view at {theirs:?}, not --view {ours:?}"
            )));
        }
    }
    if let Some(cycles) = number("cycles")? {
        live.moment.cycles = cycles;
        live.moment.river_cycles = cycles;
    }
    if let Some(cycles) = number("river_cycles")? {
        live.moment.river_cycles = cycles;
    }
    // The objects' frame steps the screen shows: memory's less one, so −1 where nothing was
    // drawn at the frozen clock since they were written 0 (E24 M5 T5 part three: a hot seat's
    // start, its cover over the map; the start's redraw then draws step 0), taken modulo 2³².
    if let Some(value) = table.get("frames") {
        let frames = value
            .as_integer()
            .and_then(|n| i32::try_from(n).ok())
            .filter(|&n| n >= -1)
            .ok_or_else(|| failed("`frames` is not a count (or -1)"))?;
        live.moment.frames = frames.cast_unsigned();
    }
    if let Some(viewer) = number("viewer")? {
        live.viewer = u8::try_from(viewer)
            .ok()
            .filter(|&c| c < 8)
            .ok_or_else(|| failed("`viewer` is not a colour, 0-7"))?;
    }
    let templates_read = match (table.get("defs"), table.get("classes")) {
        (Some(defs), Some(classes)) => Some((defs, classes)),
        (None, None) => None,
        _ => return Err(failed("`defs` and `classes` go together")),
    };
    if let Some((defs, classes)) = templates_read {
        let defs: Option<Vec<&str>> = defs
            .as_array()
            .and_then(|a| a.iter().map(toml::Value::as_str).collect());
        let classes: Option<Vec<[u32; 2]>> = classes.as_array().and_then(|a| {
            a.iter()
                .map(|v| {
                    let pair: Option<Vec<u32>> = v.as_array()?.iter().map(count).collect();
                    <[u32; 2]>::try_from(pair?).ok()
                })
                .collect()
        });
        let (defs, classes) = defs
            .zip(classes)
            .filter(|(d, c)| d.len() == art.objects.len() && c.len() == art.objects.len())
            .ok_or_else(|| failed("`defs` and `classes` are not one template per object"))?;
        for (index, (def, [class, subclass])) in defs.into_iter().zip(classes).enumerate() {
            let Some(template) = objects::template(art, index).cloned() else {
                continue;
            };
            // A town's picture by its buildings: the start's (`Live::at_start`) must be the
            // table's, the original's or a record's start (E24 M1 T5b1, design §2.9; the message
            // names the table, E24 M4 T6, R4-4).
            if file && template.class == TOWN_CLASS {
                let ours = live.objects[index]
                    .drawn
                    .as_ref()
                    .map_or(template.def.as_str(), |d| d.def.as_str());
                if !ours.eq_ignore_ascii_case(def) {
                    return Err(failed(&format!(
                        "object {index}: `defs` draws the town as {def}, its buildings give {ours}"
                    )));
                }
            }
            let same = template.def.eq_ignore_ascii_case(def)
                && (template.class, template.subclass) == (class, subclass);
            let own = templates
                .iter()
                .rev()
                .find(|t| (t.class, t.subclass) == (class, subclass) && !same);
            let random_dwelling = RANDOM_DWELLINGS.contains(&template.class);
            if file && own.is_some() && random_dwelling {
                // A random dwelling became a dwelling when the map loaded, before its objects
                // were placed (0x502B60, design §2.9): its template is the game's (the last of its
                // class and subclass, 0x505F20), the anchor the original's (`anchors`).
                let dwelling = templates
                    .iter()
                    .rev()
                    .find(|o| {
                        (o.class, o.subclass) == (class, subclass)
                            && o.def.eq_ignore_ascii_case(def)
                    })
                    .ok_or_else(|| {
                        failed(&format!(
                            "object {index}: no template of the game's for the {def} the original \
                             drew"
                        ))
                    })?;
                art.templates.push(TemplateArt {
                    def: dwelling.def.clone(),
                    passable: dwelling.passable,
                    visitable: dwelling.visitable,
                    class,
                    subclass,
                    priority: dwelling.priority,
                });
                art.objects[index].template = art.templates.len() - 1;
                resolved[index] = true;
                continue;
            }
            if !same {
                // Only an artifact's copy names a wrong picture (MCL-Q3); a town's is named by its
                // buildings, and a class the game loads as another (object_class_values
                // 0x63A6E4: the vertical garrison 219 as 33, the decorations 165-205) keeps its
                // DEF.
                let own = own.filter(|_| class == ARTIFACT_CLASS);
                live.objects[index].drawn = Some(Drawn {
                    def: def.to_string(),
                    own: own.map(|t| t.def.clone()),
                    class,
                    subclass,
                });
            }
        }
    }
    if let Some(gone) = table.get("gone") {
        // The objects taken off the map before a later start (E24 M5 T4c, T4's game: the hot
        // seat's view set up again; `h3_map_view::engine`'s `gone`), by their indexes.
        let gone: Option<Vec<usize>> = gone.as_array().and_then(|a| {
            a.iter()
                .map(|v| v.as_integer().and_then(|n| usize::try_from(n).ok()))
                .collect()
        });
        let gone = gone
            .filter(|g| g.iter().all(|&i| i < live.objects.len()))
            .ok_or_else(|| failed("`gone` is not a list of objects"))?;
        for index in gone {
            live.objects[index].standing = false;
        }
    }
    if let Some(owners) = table.get("owners") {
        // Every object's owner as the view passes find it (`-1` none; E24 M1 T5b1).
        let owners: Option<Vec<i64>> = owners
            .as_array()
            .and_then(|a| a.iter().map(toml::Value::as_integer).collect());
        let owners = owners
            .filter(|o| o.len() == live.objects.len())
            .ok_or_else(|| failed("`owners` is not one owner per object"))?;
        // -1 none, 0-7 a colour, anything else refused (E24 M1 T6b, the reviewer's R2-4).
        for (index, (object, owner)) in live.objects.iter_mut().zip(owners).enumerate() {
            object.owner = match owner {
                -1 => None,
                _ => Some(byte(owner).filter(|&c| c < 8).ok_or_else(|| {
                    failed(&format!(
                        "`owners`: object {index}'s {owner} is not -1 or 0-7"
                    ))
                })?),
            };
        }
    }
    if let Some(heroes) = table.get("heroes") {
        live.heroes = LiveHero::read_all(heroes).ok_or_else(|| {
            failed("`heroes` is not a list of [x, y, level, class, facing, owner, boat, colour]")
        })?;
    }
    if let Some(boats) = table.get("boats") {
        live.boats = LiveBoat::read_all(boats)
            .ok_or_else(|| failed("`boats` is not a list of [x, y, level, type, facing]"))?;
    }
    if let Some(rows) = table.get("explored") {
        live.explored = explored(rows, art.size, art.levels).ok_or_else(|| {
            failed(&format!(
                "`explored` is not {} rows of {} tiles of 0 and 1",
                art.size * art.levels,
                art.size
            ))
        })?;
    }
    if let Some(path) = table.get("path") {
        live.path = rows::<4>(path)
            .and_then(|rows| rows.into_iter().map(arrow).collect())
            .ok_or_else(|| failed("`path` is not a list of [x, y, level, arrow 1-50]"))?;
    }
    if let Some(anchors) = table.get("anchors") {
        // A random dwelling stands where its dwelling's template put it when the map loaded
        // (0x502B60, design §2.9: its anchor moved right past the bottom row's passable cells
        // before its entrance, on its row and level: E24 M1 T6b, the reviewer's R2-5); every
        // other object must be where the map has it.
        let theirs: Option<Vec<[i64; 3]>> =
            rows::<3>(anchors).filter(|a| a.len() == art.objects.len());
        let theirs = theirs.ok_or_else(|| failed("`anchors` is not one anchor per object"))?;
        for (index, (object, [x, y, z])) in art.objects.iter_mut().zip(theirs).enumerate() {
            let a = object.anchor;
            if [a.x, a.y, a.z].map(i64::from) == [x, y, z] {
                continue;
            }
            let at = (byte(x), byte(y), byte(z));
            match at {
                (Some(x), Some(y), Some(z))
                    if resolved[index] && x > a.x && (y, z) == (a.y, a.z) =>
                {
                    object.anchor = Pos { x, y, z };
                }
                _ => {
                    return Err(failed(&format!(
                        "the original's objects are not the map's (`anchors`: object {index})"
                    )));
                }
            }
        }
    }
    if let Some(phases) = table.get("phases") {
        let phases: Option<Vec<u8>> = phases.as_array().and_then(|a| {
            a.iter()
                .map(|v| v.as_integer().and_then(|n| u8::try_from(n).ok()))
                .collect()
        });
        let phases = phases.ok_or_else(|| failed("`phases` is not a list of bytes"))?;
        if phases.len() != live.objects.len() {
            return Err(failed(&format!(
                "{} phases for {} objects",
                phases.len(),
                live.objects.len()
            )));
        }
        for (object, phase) in live.objects.iter_mut().zip(phases) {
            object.phase = phase;
        }
    }
    if let Some(value) = table.get("buttons") {
        // Move hero's and next hero's states as the original last set them (E24 M3 T2a).
        let flags: Option<Vec<bool>> = value.as_array().and_then(|a| {
            a.iter()
                .map(|v| match v.as_integer() {
                    Some(0) => Some(false),
                    Some(1) => Some(true),
                    _ => None,
                })
                .collect()
        });
        live.buttons = match flags.as_deref() {
            Some(&[move_hero, next_hero]) => Some(Buttons {
                move_hero,
                next_hero,
                left: false,
                off: false,
                sleep: false,
            }),
            _ => return Err(failed("`buttons` is not [move, next], each 0 or 1")),
        };
    }
    if let Some(value) = table.get("kingdom") {
        live.kingdom = Kingdom::read(value).ok_or_else(|| {
            failed(
                "`kingdom` is not { heroes = [[asleep, movable, portrait, points, mana], ...], \
                 towns = [[faction, fort, built], ...], selected = [kind, index], tops = [heroes, \
                 towns], quests, resources = [7 amounts], date = [month, week, day] }",
            )
        })?;
    }
    if let Some(value) = table.get("status") {
        // What the status window shows (E24 M3 T5b1, design §4.8).
        live.kingdom.status = Some(Status::read(value).ok_or_else(|| {
            failed(
                "`status` is not { kind = 1, frame }, { kind = 2, halls = [4], allies = \
                 [colours], enemies = [colours] }, { kind = 3, hero, skills = [4], morale, luck, \
                 army = [[type, count] x 7] }, { kind = 4, name, buildings = [ids], garrison, \
                 army, silo = [resources], income } or { kind }",
            )
        })?);
    }
    if let Some(value) = table.get("selection") {
        // The selection's window, which a kind asked for a time gives way to (E24 M3 T5b2,
        // design §4.9).
        live.kingdom.selection = Some(
            Status::read(value).ok_or_else(|| failed("`selection` is not a `status`'s table"))?,
        );
    }
    if let Some(value) = table.get("realm") {
        // The kingdom's window as the original would build it (E24 M3 T6b2, design §4.14: what
        // a click on the status window shows).
        let Some(Status::Kingdom(realm)) = Status::read(value) else {
            return Err(failed(
                "`realm` is not { kind = 2, halls = [4], allies = [colours], enemies = [colours] }",
            ));
        };
        live.kingdom.realm = Some(realm);
    }
    if let Some(value) = table.get("chosen") {
        // What choosing each hero and town shows (E24 M3 T6b1).
        live.chosen = Chosen::read(value).ok_or_else(|| {
            failed(
                "`[chosen]` is not heroes = [{ hero, status, path = [[x, y, level, arrow]] } or \
                 {}] and towns = [{ at = [x, y, level], status } or {}]",
            )
        })?;
    }
    if let Some(value) = table.get("turn") {
        // The turns' starts the recording reached (E24 M4 T1a, design §5.1).
        let turns: Option<Vec<Turn>> = value
            .as_array()
            .and_then(|a| a.iter().map(Turn::read).collect());
        live.turns = turns.ok_or_else(|| {
            failed(
                "`[[turn]]` is not at, player, kingdom = { ... }, status = { ... }, week = [kind, \
                 n] and month = [kind, n], with heroes and boats as the live part's",
            )
        })?;
    }
    if let Some(value) = table.get("seat") {
        // A hot seat's hand-overs the recording reached (E24 M5 T5, design §5.31).
        let seats: Option<Vec<Seat>> = value
            .as_array()
            .and_then(|a| a.iter().map(|v| seat(v, art.size, art.levels)).collect());
        live.seats = seats.ok_or_else(|| {
            failed(
                "`[[seat]]` is not at, shown, current, humans, kingdom = { ... } and explored \
                 (rows), with a selection = { ... } maybe",
            )
        })?;
    }
    if let Some(value) = table.get("level_up") {
        // The level-ups the recording reached (E24 M4 T2c, design §5.5).
        live.level_ups = LevelUp::read_all(value).ok_or_else(|| {
            failed(
                "`[[level_up]]` is not hero, level, offers = [left, right] (secskill.def's \
                 frames, -1 none) and pictures = [[def, frame], ...] (the primary skill's third \
                 from the end)",
            )
        })?;
    }
    if let Some(value) = table.get("cast") {
        // The spells the recording cast on the map (E24 M4 T2d3, design §5.8).
        live.casts = Cast::read_all(value).ok_or_else(|| {
            failed(
                "`[[cast]]` is not at, spell (0 to 69), spent (-1 none), mana and boats = [[from \
                 x, y, level, to x, y, level, type, facing], ...] (from -1, -1, -1 for one made)",
            )
        })?;
    }
    if let Some(value) = table.get("popup") {
        // The popups its right presses on the map showed (E24 M6 T9, design-m6 §6.58).
        live.popups = popup::Told::read_all(value).ok_or_else(|| {
            failed(
                "`[[popup]]` is not at, cell = [column, row] and monster = [creature, count] (under Visions answer = \
                 [kind, price]) or hero = { window = { ... }, portrait, mana, level (1 or 2), \
                 owner }",
            )
        })?;
    }
    if let Some(value) = table.get("hover") {
        // The game's facts the mouse-over reads (E24 M3 T6a1, design §4.10).
        let (objects, heroes) = (art.objects.len(), live.heroes.len());
        let facts = Facts::read(value, objects, heroes, art.size, art.levels).ok_or_else(|| {
            failed(
                "`[hover]` is not words and armed (one per object), towns ([[name, type]]), \
                     hero_ids ([[index, own name]], one per hero), hero_list ([[index, class, own \
                     name]]), town_list, teams (8), guarded (rows), reach ([[x, y, cost]]) and \
                     day_points",
            )
        })?;
        live.hover = Some(facts);
    }
    table.get("pointer").map_or(Ok(None), |value| {
        let point: Option<Vec<i32>> = value.as_array().and_then(|a| {
            a.iter()
                .map(|v| v.as_integer().and_then(|n| i32::try_from(n).ok()))
                .collect()
        });
        point
            .and_then(|p| <[i32; 2]>::try_from(p).ok())
            .map(Some)
            .ok_or_else(|| failed("`pointer` is not [x, y]"))
    })
}

/// A TOML list of lists of `N` integers.
fn rows<const N: usize>(value: &toml::Value) -> Option<Vec<[i64; N]>> {
    value
        .as_array()?
        .iter()
        .map(|row| {
            let row: Option<Vec<i64>> = row
                .as_array()?
                .iter()
                .map(toml::Value::as_integer)
                .collect();
            <[i64; N]>::try_from(row?).ok()
        })
        .collect()
}

/// A byte of a `live.toml` row.
fn byte(n: i64) -> Option<u8> {
    u8::try_from(n).ok()
}

/// `live.toml`'s `explored`: `levels` × `size` rows of `size` tiles each.
fn explored(value: &toml::Value, size: usize, levels: usize) -> Option<Explored> {
    let rows: Vec<&str> = value
        .as_array()?
        .iter()
        .map(toml::Value::as_str)
        .collect::<Option<_>>()?;
    if rows.len() != size * levels || rows.iter().any(|r| r.len() != size) {
        return None;
    }
    let mut explored = Explored::all(size, levels, false);
    for (index, row) in rows.into_iter().enumerate() {
        let (z, y) = (
            u8::try_from(index / size).ok()?,
            i32::try_from(index % size).ok()?,
        );
        for (x, tile) in row.bytes().enumerate() {
            let seen = match tile {
                b'0' => false,
                b'1' => true,
                _ => return None,
            };
            explored.set(i32::try_from(x).ok()?, y, z, seen);
        }
    }
    Some(explored)
}

/// A `[[seat]]` table of a map of `size` and `levels` (E24 M5 T5, `h3map.py`'s `seat_toml`):
/// `at`, `shown` (a colour), `current` (the same colour: the new current player's), `humans`,
/// `kingdom` ([`Kingdom::read`]), `explored` (as the live part's) and maybe `selection` (a
/// status, [`Status::read`]); none for anything else.
fn seat(value: &toml::Value, size: usize, levels: usize) -> Option<Seat> {
    let table = value.as_table()?;
    let int = |key: &str| table.get(key)?.as_integer();
    let colour = |key: &str| {
        int(key)
            .and_then(|n| u8::try_from(n).ok())
            .filter(|&c| c < 8)
    };
    let shown = colour("shown")?;
    if colour("current")? != shown {
        return None;
    }
    let selection = match table.get("selection") {
        Some(value) => Some(Status::read(value)?),
        None => None,
    };
    Some(Seat {
        at: u32::try_from(int("at")?).ok()?,
        shown,
        humans: u8::try_from(int("humans")?).ok()?,
        kingdom: Kingdom::read(table.get("kingdom")?)?,
        explored: explored(table.get("explored")?, size, levels)?,
        selection,
    })
}

/// An arrow of `live.toml`'s `path` (1 to 50: the path DEF's frames).
fn arrow([x, y, z, arrow]: [i64; 4]) -> Option<Arrow> {
    Some(Arrow {
        at: Pos {
            x: byte(x)?,
            y: byte(y)?,
            z: byte(z)?,
        },
        arrow: u16::try_from(arrow)
            .ok()
            .filter(|&a| a > 0 && usize::from(a) <= PATH_FRAMES)?,
    })
}

/// A TOML integer as a `u32`.
fn count(value: &toml::Value) -> Option<u32> {
    value.as_integer().and_then(|n| u32::try_from(n).ok())
}

/// The draw list, one line per draw, and the palette cycles.
fn print_list(scene: &scene::Scene) {
    for draw in &scene.draws {
        match draw {
            Draw::Frame {
                picture,
                players,
                viewer,
            } => println!("frame {picture} in {players} colour {viewer}"),
            Draw::Piece {
                pass,
                def,
                group,
                frame,
                x,
                y,
                mirror_x,
                mirror_y,
                clip,
                flag,
            } => {
                let mirrors = match (mirror_x, mirror_y) {
                    (false, false) => "",
                    (true, false) => " mirrored",
                    (false, true) => " flipped",
                    (true, true) => " mirrored flipped",
                };
                let flag = flag.map_or_else(String::new, |e| format!(" flag {e}"));
                println!(
                    "{pass:?} {def} {group}/{frame} at {x},{y}{mirrors} clip {},{}-{},{}{flag}",
                    clip[0], clip[1], clip[2], clip[3]
                );
            }
            Draw::Gem { def, frame, x, y } => println!("gem {def} {frame} at {x},{y}"),
            Draw::Dialog(item) => println!("dialog {item:?}"),
            Draw::Within { rect, draws } => {
                for item in draws {
                    println!("within {rect:?} dialog {item:?}");
                }
            }
            Draw::Minimap(tiles) => {
                let look = &tiles.look;
                println!(
                    "minimap {} tiles at {},{} size {}x{}",
                    tiles.colours.len(),
                    look.at[0],
                    look.at[1],
                    look.size[0],
                    look.size[1]
                );
            }
            Draw::Radar {
                def,
                frame,
                at,
                cut,
                area,
            } => println!(
                "radar {def} {frame} at {},{} cut {},{} in {},{}-{},{}",
                at[0], at[1], cut[0], cut[1], area[0], area[1], area[2], area[3]
            ),
        }
    }
    for cycle in &scene.cycles {
        println!("cycle {} {:?} by {}", cycle.def, cycle.ranges, cycle.steps);
    }
}

#[cfg(test)]
mod tests;
