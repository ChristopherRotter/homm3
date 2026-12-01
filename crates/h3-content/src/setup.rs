//! The setup's input to the ruleset compiler (ADR-0031, E18): what a game chooses for its ruleset
//! beside the enabled packs.

use alloc::string::String;
use alloc::vec::Vec;

use crate::options::OptionValue;

/// A game's choices for its ruleset beside the enabled packs: the profile, the packs' ranking
/// (ADR-0031 point 2) and the game options (point 5). Built with [`RulesetSetup::new`] and the
/// `with_` methods, so a new choice breaks no caller; compiled by
/// [`crate::Ruleset::compile_setup`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulesetSetup {
    profile: String,
    ranking: Vec<String>,
    options: Vec<(String, OptionValue)>,
}

impl RulesetSetup {
    /// The setup with the profile `profile` (a `pack:name` key) and nothing else chosen: what
    /// [`crate::Ruleset::compile`] compiles.
    pub fn new(profile: impl Into<String>) -> Self {
        Self {
            profile: profile.into(),
            ranking: Vec::new(),
            options: Vec::new(),
        }
    }

    /// The setup with the packs' ranking `ids` (pack ids, the later applied last), replacing any
    /// earlier one. Between two packs that do not depend on each other the ranking decides the
    /// load order; packs it leaves out keep the tie-break by pack id, so the empty ranking is the
    /// order [`crate::Ruleset::compile`] picks. A ranking that lists a whole load order (a
    /// replay header's or a saved game's `packs`) reproduces it.
    #[must_use]
    pub fn with_ranking(mut self, ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ranking = ids.into_iter().map(Into::into).collect();
        self
    }

    /// The setup with the game options `pairs` (`option.<pack>.<name>` and the value), replacing
    /// any earlier ones; the options it leaves out keep their defaults. The compile refuses an
    /// unknown key, an option of a pack not enabled, a value of the wrong kind or out of range,
    /// a key given twice and a broken requirement (E18 design §5).
    #[must_use]
    pub fn with_options(
        mut self,
        pairs: impl IntoIterator<Item = (impl Into<String>, OptionValue)>,
    ) -> Self {
        self.options = pairs.into_iter().map(|(k, v)| (k.into(), v)).collect();
        self
    }

    /// The profile key.
    pub fn profile(&self) -> &str {
        &self.profile
    }

    /// The packs' ranking (pack ids, the later applied last).
    pub fn ranking(&self) -> &[String] {
        &self.ranking
    }

    /// The chosen game options, as given.
    pub fn options(&self) -> &[(String, OptionValue)] {
        &self.options
    }
}

#[cfg(test)]
mod tests;
