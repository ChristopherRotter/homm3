//! The files the commands read (E24 M1 T2, shared since T3b1): the default folders, the
//! committed tables and layout, the installation copy's four LOD archives and where the game
//! searches a name in them.

use std::fs;
use std::path::{Path, PathBuf};

use h3_assets::def::parse_def;
use h3_assets::msk::decode_msk;
use h3_formats::lod::LodArchive;
use h3_map::writer::ObjectTemplate;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::objects::{Shape, Shapes};
use h3_map_view::tables::{self, Tables};

/// The four LOD archives of the Complete edition.
pub const ARCHIVES: [&str; 4] = [
    "H3bitmap.lod",
    "H3sprite.lod",
    "H3ab_bmp.lod",
    "H3ab_spr.lod",
];

/// The table files, dependencies first, and the selection that holds them all.
const TABLES: [&str; 1] = ["base"];
const ALL: &str = "base";

/// The installation copy: `$H3_INSTALL`, else the repository's `original-data/install`, else the
/// player's as the shell finds it (`h3_battle_client::install`, E22 M4).
pub fn default_install() -> PathBuf {
    // An adapter's ambient input, read once here.
    std::env::var_os("H3_INSTALL")
        .map_or_else(h3_battle_client::install::default_dir, PathBuf::from)
}

/// The repository's packs (`packs/`, beside the client workspace): a record's rules (E24 M4
/// T3a). A build copied elsewhere reads the packs beside the client folder it sits in
/// ([`h3_battle_client::assets::packs_dir`], as the battle client's rules do).
pub fn default_packs() -> PathBuf {
    h3_battle_client::assets::packs_dir()
}

/// The map client's data folder (`clients/map`): that of the client folder the program sits in
/// ([`h3_battle_client::assets::clients_dir`]; E24 M5 T8's checkpoint: the shell's Begin hands play
/// [`crate::play::Folders::new`], which on a Windows build named the build machine's folder, so
/// play found no tables on the user's machine).
pub fn default_map() -> PathBuf {
    h3_battle_client::assets::clients_dir().join("map")
}

/// Reads and loads the committed tables of `<map>/assets`.
pub fn load_tables(map: &Path) -> Result<Tables, String> {
    let dir = map.join("assets");
    let mut files = Vec::new();
    for id in TABLES {
        let path = dir.join(format!("{id}.toml"));
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        files.push(tables::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?);
    }
    tables::load(&files, ALL).map_err(|e| format!("{}: {e}", dir.display()))
}

/// Reads and checks `<map>/layouts/adventure.toml`, with the town's quick view of its own layout.
pub fn load_layout(map: &Path) -> Result<AdventureLayout, String> {
    let path = map.join("layouts/adventure.toml");
    let layout = fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|t| AdventureLayout::parse(&t))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    // A town's popup is the town screen's list's (E24 L3).
    let town = crate::town::load_town_layout(map)?;
    Ok(AdventureLayout {
        town_quick_view: Some(town.quick_view),
        ..layout
    })
}

/// Whether the program's own files that play reads are there and read, in the map client's data
/// folder `map` and beside it: the tables, the layouts, the town's tables, the own texts (E22 M4:
/// a package is whole; the original's files are not asked for).
///
/// # Errors
/// The first that is missing or does not read.
pub fn check_data(map: &Path) -> Result<(), String> {
    load_tables(map)?;
    load_layout(map)?;
    crate::town::load_town_layout(map)?;
    crate::town::load_table(map)?;
    crate::hidden::layout()?;
    crate::texts::own_pack(&crate::texts::keys_beside(map)).map(|_| ())
}

/// The panels' mask of every sequence and situation (`<map>/masks.toml`, E24 M3 T2a; `h3map.py`
/// reads it too): what the viewer does not draw yet, `panels`; rectangles [x0, y0, x1, y1], the
/// last two excluded. The status bar's hint, masked from T6a1 but for the items `hinted` listed,
/// is compared everywhere since M3 T7a: another key is refused.
pub fn load_masks(map: &Path) -> Result<Vec<[i32; 4]>, String> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Masks {
        panels: Vec<[i32; 4]>,
    }
    let path = map.join("masks.toml");
    fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|t| toml::from_str::<Masks>(&t).map_err(|e| e.to_string()))
        .map(|m| m.panels)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The four archives' bytes, in [`ARCHIVES`]' order.
pub fn read_archives(install: &Path) -> Result<Vec<Vec<u8>>, String> {
    // By name whatever the case, as `h3_battle_client::lods` opens them (E22 M4: a player's
    // installation on Linux).
    let find = |dir: &Path, name: &str| {
        crate::sounds::find_ci(dir, name).map_err(|e| format!("{}: {name}: {e}", dir.display()))
    };
    let data = find(install, "Data")?;
    ARCHIVES
        .iter()
        .map(|name| {
            let path = find(&data, name)?;
            fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
        })
        .collect()
}

/// The archives parsed.
pub fn parse_archives(bytes: &[Vec<u8>]) -> Result<Vec<LodArchive<'_>>, String> {
    bytes
        .iter()
        .zip(ARCHIVES)
        .map(|(b, name)| LodArchive::parse(b).map_err(|e| format!("{name}: {e}")))
        .collect()
}

/// Where the game searches a name (`docs/epics/E17-design.md` §3.1): DEFs and MSKs in
/// `H3sprite`, then `H3ab_spr`; pictures and palettes in `H3bitmap`, then `H3ab_bmp`.
fn search(name: &str) -> [usize; 2] {
    let upper = name.to_ascii_uppercase();
    if upper.ends_with(".DEF") || upper.ends_with(".MSK") {
        [1, 3]
    } else {
        [0, 2]
    }
}

/// The archive `name` is found in, as the game searches it, and its bytes.
pub fn find(
    archives: &[LodArchive<'_>],
    name: &str,
) -> Result<Option<(&'static str, Vec<u8>)>, String> {
    for a in search(name) {
        if let Some(read) = archives[a].read_by_name(name).map_err(|e| e.to_string())? {
            return Ok(Some((ARCHIVES[a], read)));
        }
    }
    Ok(None)
}

/// The shapes of the object pictures `defs` (E24 M1 T4a): [`load_shape`] of each.
pub fn load_shapes(archives: &[LodArchive<'_>], defs: &[String]) -> Result<Shapes, String> {
    let mut shapes = Shapes::default();
    for def in defs {
        shapes.insert(def, load_shape(archives, def)?);
    }
    Ok(shapes)
}

/// Adds the frames of group 0 (by id) of each DEF in `defs` to `shapes` (E24 M1 T5a: the heroes'
/// and boats' pictures, drawn without a `.msk`).
pub fn load_frames(
    archives: &[LodArchive<'_>],
    defs: &[String],
    shapes: &mut Shapes,
) -> Result<(), String> {
    for def in defs {
        let (_, bytes) = find(archives, def)?.ok_or_else(|| format!("{def}: in no archive"))?;
        let parsed = parse_def(&bytes).map_err(|e| format!("{def}: {e:?}"))?;
        let frames = parsed
            .groups
            .iter()
            .find(|g| g.id == 0)
            .map_or(0, |g| g.frames.len());
        shapes.insert_frames(def, u32::try_from(frames).unwrap_or(u32::MAX));
    }
    Ok(())
}

/// The shape of the object picture `def`: its `.msk` (its name with the extension replaced;
/// `default.msk` when the archives lack it, as msk_load 0x514610 falls back) and the frames of
/// its DEF's first group.
pub fn load_shape(archives: &[LodArchive<'_>], def: &str) -> Result<Shape, String> {
    let stem = def.rsplit_once('.').map_or(def, |(stem, _)| stem);
    let msk = match find(archives, &format!("{stem}.msk"))? {
        Some((_, bytes)) => bytes,
        None => {
            find(archives, "default.msk")?
                .ok_or("default.msk: in no archive")?
                .1
        }
    };
    let mask = decode_msk(&msk).map_err(|e| format!("{stem}.msk: {e:?}"))?;
    let (_, bytes) = find(archives, def)?.ok_or_else(|| format!("{def}: in no archive"))?;
    let parsed = parse_def(&bytes).map_err(|e| format!("{def}: {e:?}"))?;
    let frames = parsed.groups.first().map_or(0, |g| g.frames.len());
    let frames = u32::try_from(frames).unwrap_or(u32::MAX);
    Shape::new(&mask, frames).map_err(|e| format!("{def}: {e}"))
}

/// The game's object templates (E24 M1 T4a): `Objects.txt` of the bitmap archives, its first
/// line the count.
pub fn templates(archives: &[LodArchive<'_>]) -> Result<Vec<ObjectTemplate>, String> {
    let (_, text) = find(archives, "Objects.txt")?.ok_or("Objects.txt: in no archive")?;
    let text: String = text.iter().map(|&b| char::from(b)).collect();
    text.lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            ObjectTemplate::from_objects_txt(line)
                .map_err(|e| format!("Objects.txt: {e:?}: {line}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default folders are the client folder's (E24 M5 T8's checkpoint): the build's here, a
    /// copied build's own on the user's machine (`clients_dir` finds it from the executable).
    #[test]
    fn the_default_folders_are_the_client_folder_s() {
        let clients = h3_battle_client::assets::clients_dir();
        assert_eq!(default_map(), clients.join("map"));
        assert!(default_map().join("assets").join("base.toml").is_file());
        assert_eq!(
            default_map().canonicalize().unwrap(),
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../map")
                .canonicalize()
                .unwrap()
        );
        assert_eq!(default_packs(), clients.join("../packs"));
        assert!(default_packs().join("base").is_dir());
        assert_eq!(check_data(&default_map()), Ok(()));
        assert!(check_data(&clients.join("no-such-map")).is_err());
    }
}
