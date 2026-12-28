//! Who plays the colours no human holds in a game of this machine (E24 L2,
//! `docs/epics/E24-design-last.md` §9.20): the engine's computer player in one of its variants
//! ([`Variant`]), chosen as the game begins, kept in the game and its save. The choice is the settings
//! file's (`settings.toml`), its table `[game]`: `computer = "fair"`, the default, which plays on what
//! its player may know, or `"faithful"`, the original's, which reads what the original reads, partly
//! through the fog (AI-Q22; *provisional*: the table's and the words' names, and no control for it
//! on the original's screens).

pub use h3_sim::computer::Variant;

/// Who plays them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// The computer player.
    Computer(Variant),
    /// Nobody: each of their turns is ended at once (the harness's: a scripted game that shows the
    /// humans' screens alone).
    Nobody,
}

/// Who plays the colours no human holds, for a game's life.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Computers {
    /// Who.
    pub by: By,
    /// What each computer's colour keeps from turn to turn (`h3_game::computer::Memory`'s encoding,
    /// ADR-0030 point 5), as the save it was loaded from kept it: none in a game begun.
    pub memories: Vec<(u8, Vec<u8>)>,
}

impl Default for Computers {
    fn default() -> Self {
        Self::of(Variant::default())
    }
}

/// The settings file's table, the option's name in it.
const GAME: &str = "game";
const COMPUTER: &str = "computer";

/// The variants' words.
const WORDS: [(&str, Variant); 2] = [("fair", Variant::Fair), ("faithful", Variant::Faithful)];

/// Nobody's word.
const IDLE: &str = "idle";

/// The word of a variant in the settings file, a save and on the command line.
#[must_use]
pub fn word(variant: Variant) -> &'static str {
    WORDS
        .iter()
        .find(|(_, v)| *v == variant)
        .map_or("", |(w, _)| w)
}

/// The variant of a word; none for another word.
#[must_use]
pub fn variant(word: &str) -> Option<Variant> {
    WORDS.iter().find(|(w, _)| *w == word).map(|&(_, v)| v)
}

impl Computers {
    /// The computer player in `variant`, a game's as it begins.
    #[must_use]
    pub const fn of(variant: Variant) -> Self {
        Self {
            by: By::Computer(variant),
            memories: Vec::new(),
        }
    }

    /// Nobody ([`By::Nobody`]).
    #[must_use]
    pub const fn nobody() -> Self {
        Self {
            by: By::Nobody,
            memories: Vec::new(),
        }
    }

    /// The same players at a new game's begin (Restart's): no memories.
    #[must_use]
    pub const fn begun(&self) -> Self {
        Self {
            by: self.by,
            memories: Vec::new(),
        }
    }

    /// The settings file's text `text`'s choice (none: no file), a missing table or key the
    /// default's; a name the table does not know or a value that is no variant's word left out, each
    /// told in a line.
    ///
    /// # Errors
    /// Not TOML, or `game` not a table.
    pub fn read(text: Option<&str>) -> Result<(Self, Vec<String>), String> {
        let (mut computers, mut notes) = (Self::default(), Vec::new());
        let file = toml::from_str::<toml::Table>(text.unwrap_or("")).map_err(|e| e.to_string())?;
        let Some(kept) = file.get(GAME) else {
            return Ok((computers, notes));
        };
        let kept = (kept.as_table()).ok_or_else(|| format!("`{GAME}` is not a table"))?;
        for (key, value) in kept {
            if key != COMPUTER {
                notes.push(format!("{GAME}: no option `{key}`, left out"));
            } else if let Some(variant) = value.as_str().and_then(variant) {
                computers = Self::of(variant);
            } else {
                notes.push(format!(
                    "{GAME}.{COMPUTER}: not \"fair\" or \"faithful\", the default kept"
                ));
            }
        }
        Ok((computers, notes))
    }

    /// The choice of the settings file at `path` ([`Computers::read`]): a missing or unreadable file
    /// the default's, told as the sound options' (`h3_battle_client::switches`).
    #[must_use]
    pub fn read_file(path: &std::path::Path) -> (Self, Vec<String>) {
        h3_battle_client::switches::from_file(path, Self::read)
    }

    /// The word a save keeps them by ([`Computers::told`]).
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self.by {
            By::Computer(variant) => word(variant),
            By::Nobody => IDLE,
        }
    }

    /// The word's of a save's or the command line's (`--computers`): `fair`, `faithful` or `idle` (nobody).
    ///
    /// # Errors
    /// Another word.
    pub fn told(word: &str) -> Result<Self, String> {
        match (word, variant(word)) {
            (IDLE, _) => Ok(Self::nobody()),
            (_, Some(variant)) => Ok(Self::of(variant)),
            _ => Err(format!("no computers `{word}` (fair, faithful or idle)")),
        }
    }
}

/// The seed of the computers' streams in a game of `seed` once it accepted `accepted` commands
/// (`crate::host`'s table begins them anew there): the game's own at its start.
pub(crate) fn seeded(seed: u64, accepted: usize) -> u64 {
    let accepted = u64::try_from(accepted).unwrap_or(u64::MAX);
    seed ^ accepted.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_computers_variant_is_the_settings_file_s_fair_by_default() {
        let fair = Computers::default();
        assert_eq!(fair.by, By::Computer(Variant::Fair));
        for text in [
            None,
            Some("[sound]\n"),
            Some("[game]\n"),
            Some("[game]\ncomputer = \"fair\"\n"),
        ] {
            assert_eq!(Computers::read(text), Ok((fair.clone(), Vec::new())));
        }
        let (faithful, notes) = Computers::read(Some("[game]\ncomputer = \"faithful\"\n")).unwrap();
        assert_eq!(
            (faithful.by, notes.len()),
            (By::Computer(Variant::Faithful), 0)
        );
        let (odd, notes) = Computers::read(Some("[game]\ncomputer = 1\nai = 2\n")).unwrap();
        assert_eq!(odd, fair);
        assert_eq!(
            notes,
            [
                "game: no option `ai`, left out",
                "game.computer: not \"fair\" or \"faithful\", the default kept",
            ]
        );
        assert!(Computers::read(Some("game = 1\n")).is_err());
        assert!(Computers::read(Some("[game\n")).is_err());
        let nowhere = std::env::temp_dir().join("h3-map-client-no-such-settings.toml");
        assert_eq!(Computers::read_file(&nowhere), (fair, Vec::new()));
    }

    #[test]
    fn the_command_line_names_a_variant_or_nobody() {
        for (word, by) in [
            ("fair", By::Computer(Variant::Fair)),
            ("faithful", By::Computer(Variant::Faithful)),
            ("idle", By::Nobody),
        ] {
            let told = Computers::told(word).unwrap();
            assert_eq!((told.by, told.name()), (by, word));
        }
        assert!(Computers::told("clever").is_err());
        assert_eq!(
            [Variant::Fair, Variant::Faithful].map(word),
            ["fair", "faithful"]
        );
        let kept = Computers {
            by: By::Nobody,
            memories: vec![(1, vec![2])],
        };
        assert_eq!(kept.begun(), Computers::nobody());
    }

    #[test]
    fn the_streams_seed_is_the_game_s_at_its_start_and_another_after_each_command() {
        let seeds: Vec<u64> = (0..100).map(|n| seeded(7, n)).collect();
        assert_eq!(seeds[0], 7);
        assert!((1..100).all(|n| !seeds[..n].contains(&seeds[n])));
    }
}
