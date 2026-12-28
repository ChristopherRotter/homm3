//! The player's name between the program's runs (E24 M8 T7e, `docs/epics/E24-design-m8.md` §8.52):
//! the original's setting `Network Default Name` (0x698817, saved by `network_open` 0x554410,
//! Host and Join) as the settings file's `[network]` table's `name`, beside its `server`.
//! *Provisional*: its place and its name.
//!
//! The writing changes that one line: the rest of the file, its comments too, stays as it is.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use h3_battle_client::writes;

use crate::save::quoted;

/// The settings file `settings`' name, empty without a file, one that is not TOML (its other
/// readers tell that) or a name in it.
#[must_use]
pub fn kept(settings: Option<&Path>) -> String {
    let text = settings.and_then(|path| fs::read_to_string(path).ok());
    let name = text.as_deref().and_then(name_in).unwrap_or_default();
    name.chars().filter(|c| !c.is_control()).collect()
}

/// `name` written to the settings file at `path`, made if it is not there yet.
///
/// # Errors
/// The file does not read or does not take the name, or the writing's.
pub fn keep(path: &Path, name: &str) -> Result<(), String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    let text = with_name(&text, name).ok_or("no place for the name in its [network] table")?;
    writes::write_whole(path, &text).map_err(|e| e.to_string())
}

/// The settings text's `[network]` table's `name`.
fn name_in(text: &str) -> Option<String> {
    let file: toml::Table = text.parse().ok()?;
    Some(file.get("network")?.get("name")?.as_str()?.to_owned())
}

/// The settings text `text` with `name` as its `[network]` table's: the line there changed, else one
/// after the table's header, else the table at the end. None where that does not give the name (a
/// text that is not TOML, a table written another way).
fn with_name(text: &str, name: &str) -> Option<String> {
    let line = format!("name = {}", quoted(name));
    let header = |line: &str| line.trim_start().starts_with('[');
    let mut lines: Vec<&str> = text.lines().collect();
    let code = |line: &str| line.split('#').next().unwrap_or("").trim().to_owned();
    match lines.iter().position(|l| code(l) == "[network]") {
        Some(at) => {
            let table = lines.iter().skip(at + 1).take_while(|l| !header(l));
            let is_name = |l: &&str| code(l).split('=').next().unwrap_or("").trim() == "name";
            match { table }.position(is_name) {
                Some(k) => lines[at + 1 + k] = &line,
                None => lines.insert(at + 1, &line),
            }
        }
        None => {
            if !lines.is_empty() {
                lines.push("");
            }
            lines.extend(["[network]", &line]);
        }
    }
    let written = lines.join("\n") + "\n";
    (name_in(&written).as_deref() == Some(name)).then_some(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_goes_into_the_network_s_table_and_leaves_the_rest() {
        let written = |text: &str| with_name(text, "Ann \"A\" #1").unwrap();
        let name = r#"name = "Ann \"A\" #1""#;
        assert_eq!(written(""), format!("[network]\n{name}\n"));
        let rest = "# mine\n[battle]\nmusic_volume = 3 # loud\n";
        assert_eq!(written(rest), format!("{rest}\n[network]\n{name}\n"));
        let table = "[network] # the server\nserver = \"a:1\"\n\n[system]\nname = 1\n";
        let after =
            format!("[network] # the server\n{name}\nserver = \"a:1\"\n\n[system]\nname = 1\n");
        assert_eq!(written(table), after);
        // Its own line again, another's name left.
        assert_eq!(written(&after), after);
        let other = after.replace(name, "name=\"Bob\" # old");
        assert_eq!(written(&other), after);
        // Not TOML, or no table of lines: left alone.
        assert_eq!(with_name("[network", "Ann"), None);
        assert_eq!(with_name("network = { server = \"a\" }", "Ann"), None);
    }

    #[test]
    fn the_name_is_kept_in_the_settings_file() {
        let folder = std::env::temp_dir().join(format!("h3-name-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.toml");
        assert_eq!((kept(None), kept(Some(&path))), Default::default());
        keep(&path, "Ann").unwrap();
        assert_eq!(kept(Some(&path)), "Ann");
        fs::write(
            &path,
            "[network]\nserver = \"a:1\"\nname = \"B\\u0007ob\"\n",
        )
        .unwrap();
        assert_eq!(kept(Some(&path)), "Bob");
        fs::write(&path, "[network").unwrap();
        assert_eq!(kept(Some(&path)), "");
        assert!(keep(&path, "Ann").unwrap_err().contains("no place"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "[network");
        // A folder in its place.
        assert!(keep(&folder, "Ann").is_err());
        fs::remove_dir_all(&folder).unwrap();
    }
}
