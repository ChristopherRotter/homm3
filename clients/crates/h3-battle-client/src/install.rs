//! The player's installation of Heroes III (E22 M4): found once, read only, for ever. The client
//! never writes into it (`docs/adr` 0009; [`crate::folder`] keeps the player's files elsewhere).
//!
//! The order ([`find`]): the command line's `--install`, `$H3_INSTALL`, a checkout's staged copy
//! (`original-data/install`; a package has none), the one remembered ([`remember`]: `install.txt`
//! in the player's folder, written by `hommage install <dir>` or by the question at the first
//! start), then the usual places ([`usual`]: what the original's installers wrote in the
//! registry, then their default folders). The first two are the player's word: one that is no
//! installation is told, never passed over. The others count only when they are one.
//!
//! An installation is a folder with `Heroes3.exe` (some of the game's texts are in it) whose
//! `Data` holds the four LOD archives, each with a table that reads ([`check`]): the Complete
//! edition's. Ubisoft's HD Edition (Steam) has no expansion's archives and is refused. What else
//! the client reads (the sounds, the music, the videos, the maps) may be missing: it then plays
//! without.

use std::fmt;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use crate::assets;
use crate::folder;
use crate::lods::Lods;

/// The variable that names the installation.
pub const INSTALL_VAR: &str = "H3_INSTALL";

/// The file of the player's folder that remembers the installation: its path, a line.
pub const REMEMBERED: &str = "install.txt";

/// The first line [`remember`] writes.
const HEADER: &str = "# The installation of Heroes III that HoMMage reads (its command `install`).";

/// The most bytes of the remembered file read.
const MOST: u64 = 64 << 10;

/// How an installation was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// The command line's.
    Given,
    /// `$H3_INSTALL`'s.
    Variable,
    /// A checkout's staged copy.
    Staged,
    /// The one remembered in the player's folder.
    Remembered,
    /// What an installer left, or its default folder.
    Usual,
}

impl fmt::Display for How {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Given => "named on the command line",
            Self::Variable => "named by H3_INSTALL",
            Self::Staged => "the checkout's copy",
            Self::Remembered => "remembered",
            Self::Usual => "found where its installer puts it",
        })
    }
}

/// Why there is no installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Missing {
    /// The one the player named is none: how it was named ([`How::Given`] or
    /// [`How::Variable`]), what it lacks.
    Wrong(How, String),
    /// None named, none found; what the one remembered lacks, if there is one.
    Unknown(Option<String>),
}

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wrong(How::Variable, why) => {
                write!(f, "the variable {INSTALL_VAR} names {why}")
            }
            Self::Wrong(_, why) => f.write_str(why),
            Self::Unknown(gone) => {
                if let Some(why) = gone {
                    writeln!(f, "the installation remembered is gone: {why}")?;
                }
                f.write_str(
                    "this program needs your own installation of Heroes of Might and Magic III \
                     Complete and found none",
                )
            }
        }
    }
}

/// The installation the program reads and how it was found, in the module's order; `given` the
/// command line's.
///
/// # Errors
/// [`Missing`].
pub fn find(given: Option<&Path>) -> Result<(PathBuf, How), Missing> {
    // An adapter's ambient input.
    let variable = variable();
    let named = given
        .map(|dir| (dir.to_path_buf(), How::Given))
        .or_else(|| variable.map(|dir| (dir, How::Variable)));
    if let Some((dir, how)) = named {
        return match check(&dir) {
            Ok(()) => Ok((dir, how)),
            Err(why) => Err(Missing::Wrong(how, why)),
        };
    }
    let kept = folder::own()
        .ok()
        .map(|own| own.join(REMEMBERED))
        .and_then(|file| remembered(&file));
    search(staged(), kept, usual)
}

/// The rest of the order: the first of `staged`, `kept` and `usual`'s that is an installation.
fn search(
    staged: PathBuf,
    kept: Option<PathBuf>,
    usual: impl FnOnce() -> Vec<PathBuf>,
) -> Result<(PathBuf, How), Missing> {
    if check(&staged).is_ok() {
        return Ok((staged, How::Staged));
    }
    let mut gone = None;
    if let Some(dir) = kept {
        match check(&dir) {
            Ok(()) => return Ok((dir, How::Remembered)),
            Err(why) => gone = Some(why),
        }
    }
    usual()
        .into_iter()
        .find(|dir| check(dir).is_ok())
        .map(|dir| (dir, How::Usual))
        .ok_or(Missing::Unknown(gone))
}

/// `$H3_INSTALL`, when it is set to something: it comes before the installation remembered.
#[must_use]
pub fn variable() -> Option<PathBuf> {
    std::env::var_os(INSTALL_VAR)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// A checkout's staged copy, there or not.
fn staged() -> PathBuf {
    assets::original_data().join("install")
}

/// The installation of a command that names none and has no `$H3_INSTALL` (the viewers' and the
/// harness's commands): the checkout's staged copy while its `Data` is there, else the rest of
/// the order, else the staged copy's path after all, which the command then cannot open.
#[must_use]
pub fn default_dir() -> PathBuf {
    let staged = staged();
    if staged.join("Data").is_dir() {
        return staged;
    }
    find(None).map_or(staged, |(dir, _)| dir)
}

/// Whether `dir` is an installation the client can read: only listed, nothing written.
///
/// # Errors
/// What is missing, the folder named.
pub fn check(dir: &Path) -> Result<(), String> {
    crate::gate::find_ci(dir, "Heroes3.exe")
        .map_err(|e| format!("Heroes3.exe: {e}"))
        .and_then(|_| Lods::open(dir))
        .map(|_| ())
        .map_err(|why| {
            let shown = dir.display();
            format!("{shown}: no installation of Heroes III Complete ({why})")
        })
}

/// The installation the player's words name: quotes and spaces around them left out (a folder
/// dragged into a console), a `~` before it the user's home as in a shell (which has not read what
/// is typed at the question), the folder of a file named in it (`Heroes3.exe`), the parent of its
/// `Data`; whole from the root.
///
/// # Errors
/// [`check`]'s, or no such folder.
pub fn typed(words: &str) -> Result<PathBuf, String> {
    let words = words.trim().trim_matches(['"', '\'']).trim();
    if words.is_empty() {
        return Err("no folder named".to_owned());
    }
    let named = &from_home(words, std::env::var_os("HOME"));
    let dir = std::path::absolute(named).map_err(|e| format!("{}: {e}", named.display()))?;
    let dir = if dir.is_file() {
        dir.parent().unwrap_or(&dir).to_path_buf()
    } else {
        dir
    };
    let data = dir
        .file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("Data"));
    let dir = match dir.parent() {
        Some(parent) if data && check(&dir).is_err() => parent.to_path_buf(),
        _ => dir,
    };
    check(&dir).map(|()| dir)
}

/// `words` with a `~` that stands for the user's home in its place (not on Windows, where it is a
/// name like another).
fn from_home(words: &str, home: Option<std::ffi::OsString>) -> PathBuf {
    let rest = words
        .strip_prefix('~')
        .filter(|rest| cfg!(not(windows)) && (rest.is_empty() || rest.starts_with('/')));
    match (rest, home.filter(|home| !home.is_empty())) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest.trim_start_matches('/')),
        _ => PathBuf::from(words),
    }
}

/// Keeps `dir` as the installation in the player's folder; the file written.
///
/// # Errors
/// A path that is no text, no folder of the player's, or the file does not write.
pub fn remember(dir: &Path) -> Result<PathBuf, String> {
    keep(&folder::own()?.join(REMEMBERED), dir)
}

fn keep(file: &Path, dir: &Path) -> Result<PathBuf, String> {
    let path = dir
        .to_str()
        .filter(|p| !p.contains(['\n', '\r']))
        .ok_or_else(|| format!("{}: a path that cannot be kept as text", dir.display()))?;
    crate::connect::write(file, &format!("{HEADER}\n{path}\n"))?;
    Ok(file.to_path_buf())
}

/// The installation `file` remembers: its first line that is no comment; none for a file that is
/// not there or does not read.
fn remembered(file: &Path) -> Option<PathBuf> {
    use std::io::Read as _;
    let mut text = String::new();
    std::fs::File::open(file)
        .ok()?
        .take(MOST)
        .read_to_string(&mut text)
        .ok()?;
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .map(PathBuf::from)
}

/// Asks for the installation until one is named ([`typed`]), at `input`'s end or an empty line
/// none.
///
/// # Errors
/// `input` or `output`.
pub fn ask(
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Result<Option<PathBuf>, std::io::Error> {
    loop {
        write!(
            output,
            "Its folder (or drag Heroes3.exe here; empty to give up): "
        )?;
        output.flush()?;
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 || line.trim().is_empty() {
            return Ok(None);
        }
        match typed(&line) {
            Ok(dir) => return Ok(Some(dir)),
            Err(why) => writeln!(output, "{why}")?,
        }
    }
}

/// The folders under a drive, or under Wine's, where the original's installers put it by default
/// (GOG's, GOG Galaxy's, Ubisoft's and 3DO's discs').
const FOLDERS: [&str; 7] = [
    "GOG Games/HoMM 3 Complete",
    "GOG Games/Heroes of Might and Magic 3 Complete",
    "Program Files (x86)/GOG Galaxy/Games/HoMM 3 Complete",
    "Program Files (x86)/GOG Galaxy/Games/Heroes of Might and Magic 3 Complete",
    "Program Files (x86)/GOG.com/Heroes of Might and Magic 3 Complete",
    "Program Files (x86)/3DO/Heroes 3 Complete",
    "Program Files (x86)/3DO/Heroes III Complete",
];

/// The usual places on Windows: what an installer left in the registry, then the default folders
/// on the system's drive.
#[cfg(windows)]
#[must_use]
pub fn usual() -> Vec<PathBuf> {
    let mut places: Vec<PathBuf> = REGISTRY
        .iter()
        .filter_map(|(key, value)| exported(&export(key)?, value).map(PathBuf::from))
        .collect();
    let mut drive = std::env::var_os("SystemDrive").unwrap_or_else(|| "C:".into());
    drive.push("/");
    places.extend(FOLDERS.map(|f| Path::new(&drive).join(f)));
    places
}

/// The registry's key `key` as `reg export` writes it to a file: UTF-16, where `reg query` answers
/// in the console's code page, which has not every letter of a folder's name. None with no place
/// for that file ([`export_file`]).
#[cfg(windows)]
#[expect(
    clippy::disallowed_methods,
    reason = "reg.exe writes the one file, its place asked before"
)]
fn export(key: &str) -> Option<Vec<u8>> {
    let root = PathBuf::from(std::env::var_os("SystemRoot")?);
    let file = export_file(&std::env::temp_dir())?;
    // The 32-bit view: the installers are 32-bit programs.
    let done = std::process::Command::new(root.join("System32").join("reg.exe"))
        .args(["export", key])
        .arg(&file)
        .args(["/y", "/reg:32"])
        .stdin(std::process::Stdio::null())
        .output();
    let bytes = done
        .is_ok_and(|out| out.status.success())
        .then(|| std::fs::read(&file).ok())
        .flatten();
    let _ = crate::writes::remove_file(&file);
    bytes
}

/// The usual places elsewhere: Wine's and Lutris' drives.
#[cfg(not(windows))]
#[must_use]
pub fn usual() -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) else {
        return Vec::new();
    };
    usual_under(Path::new(&home))
}

#[cfg(not(windows))]
fn usual_under(home: &Path) -> Vec<PathBuf> {
    let drives = [
        ".wine/drive_c",
        "Games/heroes-of-might-and-magic-iii/drive_c",
        "Games/gog/heroes-of-might-and-magic-3-complete-edition/drive_c",
    ];
    drives
        .iter()
        .flat_map(|drive| FOLDERS.map(|f| home.join(drive).join(f)))
        .collect()
}

/// Where the original's installers wrote the folder: GOG's number of the game (*provisional*:
/// from GOG's shop, not yet seen on a machine), and the original's own key, its settings'
/// (`AppPath`, which `settings_first_run` 0x50B4D0 writes and `clients/capture/setup.sh` sets
/// under Wine).
#[cfg_attr(not(windows), allow(dead_code))]
const REGISTRY: [(&str, &str); 2] = [
    (r"HKLM\SOFTWARE\GOG.com\Games\1207658787", "path"),
    (
        "HKLM\\SOFTWARE\\New World Computing\\Heroes of Might and Magic\u{ae} III\\1.0",
        "AppPath",
    ),
];

/// The file in the temporary folder `temp` that [`export`] has written and removes again; none with
/// that folder in an installation of the original's, where nothing is written.
#[cfg_attr(not(windows), allow(dead_code))]
fn export_file(temp: &Path) -> Option<PathBuf> {
    let name = format!("hommage-install-{}.reg", std::process::id());
    crate::writes::settled(temp.join(name)).ok()
}

/// The text of the value `name` of the first key in a file of `reg export`'s (UTF-16 with its
/// mark; `"name"="text"`, a backslash and a quote in either behind a backslash).
#[cfg_attr(not(windows), allow(dead_code))]
fn exported(file: &[u8], name: &str) -> Option<String> {
    let units: Vec<u16> = file
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let text = String::from_utf16(&units).ok()?;
    text.lines()
        .skip_while(|line| !line.starts_with('['))
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .find_map(|line| {
            let (key, rest) = quoted(line)?;
            let (value, _) = quoted(rest.strip_prefix('=')?)?;
            (key.eq_ignore_ascii_case(name) && !value.trim().is_empty())
                .then(|| value.trim().to_owned())
        })
}

/// The quoted text `line` begins with, its escapes read, and what follows it.
#[cfg_attr(not(windows), allow(dead_code))]
fn quoted(line: &str) -> Option<(String, &str)> {
    let mut chars = line.strip_prefix('"')?.char_indices();
    let mut text = String::new();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return Some((text, &line[at + 2..])),
            '\\' => text.push(chars.next()?.1),
            c => text.push(c),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Cursor;

    use h3_formats::lod::build;

    use super::*;

    /// A scratch folder with an installation in `game`: the program, the four archives, empty.
    fn scratch(name: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("h3-install-{name}-{}", std::process::id()));
        let game = root.join("HoMM 3 Complete");
        installation(&game);
        (root, game)
    }

    fn installation(game: &Path) {
        let data = game.join("Data");
        fs::create_dir_all(&data).unwrap();
        fs::write(game.join("HEROES3.EXE"), "MZ").unwrap();
        for lod in crate::lods::SPRITES.iter().chain(&crate::lods::BITMAPS) {
            fs::write(data.join(lod), build(1, &[])).unwrap();
        }
    }

    #[test]
    fn an_installation_has_the_four_archives_and_stays_untouched() {
        let (root, game) = scratch("check");
        let listed = || {
            let mut names: Vec<_> = fs::read_dir(game.join("Data"))
                .unwrap()
                .map(|e| e.unwrap().file_name())
                .collect();
            names.sort();
            names
        };
        let before = listed();
        assert_eq!(check(&game), Ok(()));
        assert_eq!(listed(), before);
        // An archive missing (the HD Edition's case), or not an archive.
        fs::remove_file(game.join("Data/H3ab_bmp.lod")).unwrap();
        let why = check(&game).unwrap_err();
        assert!(why.contains("no installation of Heroes III"), "{why}");
        assert!(why.contains("H3ab_bmp.lod"), "{why}");
        fs::write(game.join("Data/H3ab_bmp.lod"), "PK").unwrap();
        assert!(check(&game).is_err());
        assert!(check(&root.join("nowhere")).is_err());
        installation(&game);
        fs::remove_file(game.join("HEROES3.EXE")).unwrap();
        assert!(check(&game).unwrap_err().contains("Heroes3.exe"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_words_typed_name_the_installation() {
        let (root, game) = scratch("typed");
        let shown = game.display();
        for words in [
            format!("{shown}"),
            format!("  \"{shown}\" \r\n"),
            format!("'{shown}'"),
            format!("{shown}/HEROES3.EXE"),
            format!("{shown}/Data"),
            format!("{shown}/Data/H3bitmap.lod"),
        ] {
            assert_eq!(typed(&words), Ok(game.clone()), "{words}");
        }
        assert_eq!(typed(" \"\" "), Err("no folder named".to_owned()));
        assert!(typed(&root.display().to_string()).is_err());
        // Asked again until one is, none at the end or on an empty line.
        let mut said = Vec::new();
        let answers = format!("{}\n{shown}\n", root.display());
        let dir = ask(&mut Cursor::new(answers), &mut said).unwrap();
        assert_eq!(dir, Some(game));
        let said = String::from_utf8(said).unwrap();
        assert_eq!(said.matches("Its folder").count(), 2, "{said}");
        assert!(said.contains("no installation"), "{said}");
        for none in ["", "\n", "  \nx\n"] {
            assert_eq!(ask(&mut Cursor::new(none), &mut Vec::new()).unwrap(), None);
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_first_installation_of_the_order_is_taken() {
        let (root, game) = scratch("order");
        let (staged, other) = (root.join("staged"), root.join("other"));
        installation(&other);
        let none = Vec::new;
        // The usual places' first that is one.
        let places = || vec![root.join("a"), other.clone(), game.clone()];
        assert_eq!(
            search(staged.clone(), None, places),
            Ok((other.clone(), How::Usual))
        );
        // The one remembered before them; one that is gone told when nothing else is found.
        assert_eq!(
            search(staged.clone(), Some(game.clone()), places),
            Ok((game.clone(), How::Remembered))
        );
        let gone = Some(root.join("gone"));
        assert_eq!(
            search(staged.clone(), gone.clone(), places),
            Ok((other.clone(), How::Usual))
        );
        let missing = search(staged.clone(), gone, none).unwrap_err();
        let said = missing.to_string();
        assert!(said.contains("remembered is gone"), "{said}");
        assert!(said.contains("needs your own installation"), "{said}");
        assert_eq!(
            search(staged.clone(), None, none),
            Err(Missing::Unknown(None))
        );
        // A checkout's copy first.
        installation(&staged);
        assert_eq!(
            search(staged.clone(), Some(game.clone()), places),
            Ok((staged, How::Staged))
        );
        // The player's word is never passed over.
        let wrong = find(Some(&root)).unwrap_err();
        assert!(matches!(wrong, Missing::Wrong(How::Given, _)), "{wrong:?}");
        // The variable's told as its own: naming another would not help.
        let stale = Missing::Wrong(How::Variable, "/gone: none".to_owned());
        assert_eq!(
            stale.to_string(),
            "the variable H3_INSTALL names /gone: none"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_installation_is_remembered_as_a_line() {
        let (root, game) = scratch("kept");
        let file = root.join("own").join(REMEMBERED);
        assert_eq!(remembered(&file), None);
        assert_eq!(keep(&file, &game), Ok(file.clone()));
        assert_eq!(remembered(&file), Some(game));
        // Over the one before.
        let next = root.join("a # path with spaces");
        keep(&file, &next).unwrap();
        assert_eq!(remembered(&file), Some(next));
        assert!(keep(&file, Path::new("a\nb")).is_err());
        fs::write(&file, "# nothing\n\n").unwrap();
        assert_eq!(remembered(&file), None);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_registry_s_file_gives_the_folder_in_any_letters() {
        let file = |text: &str| -> Vec<u8> {
            let text = format!("\u{feff}Windows Registry Editor Version 5.00\r\n\r\n{text}");
            text.encode_utf16().flat_map(u16::to_le_bytes).collect()
        };
        let key = "[HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\GOG.com\\Games\\1207658787]\r\n";
        let export = file(&format!(
            "{key}\"gameName\"=\"a \\\"b\\\"\"\r\n\"size\"=dword:00000001\r\n\
             \"path\"=\"D:\\\\Spiele für Žofie\\\\Герои\"\r\n\r\n{key}\"other\"=\"x\"\r\n"
        ));
        let found = |name| exported(&export, name);
        assert_eq!(
            found("PATH").as_deref(),
            Some("D:\\Spiele für Žofie\\Герои")
        );
        assert_eq!(found("gameName").as_deref(), Some("a \"b\""));
        for none in ["size", "AppPath", "other"] {
            assert_eq!(found(none), None, "{none}");
        }
        assert_eq!(
            exported(&file(&format!("{key}\"path\"=\" \"\r\n")), "path"),
            None
        );
        assert_eq!(exported(b"ERROR", "path"), None);
        assert_eq!(exported(&[], "path"), None);
    }

    #[cfg(not(windows))]
    #[test]
    fn the_registry_s_file_is_never_made_in_an_installation() {
        let root = std::env::temp_dir().join(format!("h3-export-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("game/Data")).unwrap();
        fs::create_dir_all(root.join("game/Temp")).unwrap();
        fs::write(root.join("game/Data/H3bitmap.lod"), "x").unwrap();
        assert_eq!(export_file(&root.join("game/Temp")), None);
        let file = export_file(&root).unwrap();
        assert_eq!(file.parent(), Some(root.as_path()));
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_tilde_typed_is_the_home() {
        let at = |words: &str| from_home(words, Some("/home/a".into()));
        assert_eq!(at("~/Games/h3"), Path::new("/home/a/Games/h3"));
        assert_eq!(at("~"), Path::new("/home/a"));
        for other in ["/x/~/y", "~b/x", "x"] {
            assert_eq!(at(other), Path::new(other));
        }
        assert_eq!(from_home("~/x", None), Path::new("~/x"));
    }

    #[cfg(not(windows))]
    #[test]
    fn a_wine_drive_is_a_usual_place() {
        let (root, _) = scratch("usual");
        let game = root.join(".wine/drive_c/GOG Games/HoMM 3 Complete");
        installation(&game);
        let found = search(root.join("staged"), None, || usual_under(&root));
        assert_eq!(found, Ok((game, How::Usual)));
        fs::remove_dir_all(&root).unwrap();
    }
}
