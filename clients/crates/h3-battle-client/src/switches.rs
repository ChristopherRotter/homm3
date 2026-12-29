//! The settings file's switches written by hand (`true` or `false`, each in a table of its own
//! beside the dialogs' `[battle]` and `[system]`): how one is read, and the sound's, which the
//! battles and the map's play share.

/// The client's sound options (E24 M6 T9, the user, 2026-12-22, design-m6 §6.62; *provisional*:
/// the table's and the option's names the agent's): the settings file's `[sound]` table, which no
/// dialog writes yet (HD's menu, E29, is to show it). [`Sounds::default`] is the original's, the
/// comparisons'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sounds {
    /// `wait_for_sounds`: where the original waits until a sound ends (`wait_for_sample` 0x59A4C0,
    /// `sample_wait` 0x599EC0: a hot seat's hand-over, a cast on the map, a building built, the
    /// battle's strikes and spells) play waits too; off, as under the HD mod, nothing waits and the
    /// sound plays on.
    pub wait_for_sounds: bool,
    /// `road_step_sounds`: a hero's walk on a road of the map sounds as the terrain's faster step
    /// sound (`HORSE20` to `HORSE27`, `HORSE29`: shipped, never loaded by the original), off by
    /// default (E24 L11, MCL-Q11 (c), the user, 2026-12-28): the original plays the terrain's one
    /// step sound whatever the tile, as every comparison does.
    pub road_step_sounds: bool,
}

impl Default for Sounds {
    fn default() -> Self {
        Self {
            wait_for_sounds: true,
            road_step_sounds: false,
        }
    }
}

/// The settings file's table of the sound options, and the options' names in it.
const SOUND: &str = "sound";
const WAIT: &str = "wait_for_sounds";
const ROAD: &str = "road_step_sounds";

impl Sounds {
    /// The sound options a settings file's text `text` holds (none: no file), as
    /// the graphics options (`h3_map_client`'s `Graphics::read`).
    ///
    /// # Errors
    /// Not TOML, or `sound` not a table.
    pub fn read(text: Option<&str>) -> Result<(Self, Vec<String>), String> {
        let mut sounds = Self::default();
        let mut options = [
            (WAIT, &mut sounds.wait_for_sounds),
            (ROAD, &mut sounds.road_step_sounds),
        ];
        let notes = switches(text, SOUND, &mut options)?;
        Ok((sounds, notes))
    }

    /// The sound options of the settings file at `path`, as the graphics options (`Graphics::read_file`).
    #[must_use]
    pub fn read_file(path: &std::path::Path) -> (Self, Vec<String>) {
        from_file(path, Self::read)
    }

    /// A command line's word for `--wait-for-sounds`: `on` or `off`.
    ///
    /// # Errors
    /// Another word.
    pub fn word(word: &str) -> Result<bool, String> {
        match word {
            "on" => Ok(true),
            "off" => Ok(false),
            _ => Err(format!("--wait-for-sounds takes on or off, not `{word}`")),
        }
    }

    /// These with the command line's `waits` ([`Sounds::word`]) in place of their own, when it gives
    /// one; the other options stay the settings file's.
    #[must_use]
    pub fn waiting(self, waits: Option<bool>) -> Self {
        Self {
            wait_for_sounds: waits.unwrap_or(self.wait_for_sounds),
            ..self
        }
    }
}

/// The switch `name` of the table `table` in a settings file's text read into `on`, as
/// [`switches`] reads several.
///
/// # Errors
/// As [`switches`]'.
pub fn switch(
    text: Option<&str>,
    (table, name): (&str, &str),
    on: &mut bool,
) -> Result<Vec<String>, String> {
    switches(text, table, &mut [(name, on)])
}

/// The switches of the table `table` in a settings file's text (none: no file) read, each into its
/// place of `options` by its name: a missing table or key leaves it; a name the table does not know
/// or a value that is not a boolean left out, each told in a line.
///
/// # Errors
/// Not TOML, or `table` not a table.
pub fn switches(
    text: Option<&str>,
    table: &str,
    options: &mut [(&str, &mut bool)],
) -> Result<Vec<String>, String> {
    let mut notes = Vec::new();
    let Some(text) = text else {
        return Ok(notes);
    };
    let file = toml::from_str::<toml::Table>(text).map_err(|e| e.to_string())?;
    let Some(kept) = file.get(table) else {
        return Ok(notes);
    };
    let kept = (kept.as_table()).ok_or_else(|| format!("`{table}` is not a table"))?;
    for (key, value) in kept {
        let option = options.iter_mut().find(|(name, _)| key == name);
        match (option, value.as_bool()) {
            (Some((_, on)), Some(value)) => **on = value,
            (Some(_), None) => {
                notes.push(format!("{table}.{key}: not a boolean, the default kept"));
            }
            (None, _) => notes.push(format!("{table}: no option `{key}`, left out")),
        }
    }
    Ok(notes)
}

/// The options `read` reads of the settings file at `path`: a missing file the default's; a file
/// that does not read or is not the settings' TOML the default's too, told in a line beside the
/// options' notes (each line headed by the file's name).
pub fn from_file<T: Default>(
    path: &std::path::Path,
    read: impl FnOnce(Option<&str>) -> Result<(T, Vec<String>), String>,
) -> (T, Vec<String>) {
    let named = |line: &str| format!("{}: {line}", path.display());
    let text = match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return (T::default(), vec![named(&e.to_string())]),
    };
    match read(text.as_deref()) {
        Ok((options, notes)) => (options, notes.iter().map(|n| named(n)).collect()),
        Err(e) => (T::default(), vec![named(&e)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_waits_for_sounds_read_from_the_settings_file_s_table_on_by_default() {
        // E24 M6 T9 (design-m6 §6.62; the user, 2026-12-22): `[sound] wait_for_sounds`, on by default
        // (no file, no table, no key), as the graphics options' read; the command line's word.
        let on = Sounds::default();
        assert!(on.wait_for_sounds);
        for text in [None, Some("[graphics]\n"), Some("[sound]\n")] {
            assert_eq!(Sounds::read(text).unwrap(), (on, Vec::new()));
        }
        let off = "[battle]\nspeed = 2\n\n[sound]\nwait_for_sounds = false\n";
        let (sounds, notes) = Sounds::read(Some(off)).unwrap();
        assert!(!sounds.wait_for_sounds && notes.is_empty());
        let odd = "[sound]\nwait_for_sounds = 0\nloud = true\n";
        let (sounds, notes) = Sounds::read(Some(odd)).unwrap();
        assert_eq!(sounds, on);
        assert_eq!(
            notes,
            [
                "sound: no option `loud`, left out",
                "sound.wait_for_sounds: not a boolean, the default kept",
            ]
        );
        assert!(Sounds::read(Some("sound = 1\n")).is_err());
        // E24 L11 (MCL-Q11 (c); the user, 2026-12-28): the roads' step sounds beside it, off by
        // default.
        assert!(!on.road_step_sounds);
        let roads = "[sound]\nroad_step_sounds = true\nwait_for_sounds = false\n";
        let (sounds, notes) = Sounds::read(Some(roads)).unwrap();
        assert!(sounds.road_step_sounds && !sounds.wait_for_sounds && notes.is_empty());
        let nowhere = std::env::temp_dir().join("h3-battle-client-no-such-settings.toml");
        assert_eq!(Sounds::read_file(&nowhere), (on, Vec::new()));
        assert_eq!(
            (Sounds::word("on"), Sounds::word("off")),
            (Ok(true), Ok(false))
        );
        assert!(Sounds::word("maybe").is_err());
        // The command line's word in place of the file's, the roads' the file's all the same.
        assert_eq!(sounds.waiting(None), sounds);
        let waits = sounds.waiting(Some(true));
        assert!(waits.wait_for_sounds && waits.road_step_sounds);
    }
}
