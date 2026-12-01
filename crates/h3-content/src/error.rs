//! Errors of the ruleset compiler (the battle part's own are `h3-content-battle`'s, R01).

use alloc::string::String;
use core::fmt;

/// Why a set of content packs could not be compiled into a [`crate::Ruleset`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileError {
    /// A pack id is not a valid key part.
    InvalidPackId(String),
    /// Two packs share an id.
    DuplicatePack(String),
    /// A pack depends on a pack that is not enabled.
    MissingDependency {
        /// The depending pack.
        pack: String,
        /// The missing dependency.
        depends: String,
    },
    /// The dependencies of the enabled packs form a cycle; the payload is one pack on it.
    DependencyCycle(String),
    /// A pack defines content outside its own namespace.
    KeyOutsidePack {
        /// The offending key.
        key: String,
        /// The pack defining it.
        pack: String,
    },
    /// Two definitions share a key.
    DuplicateKey(String),
    /// A creature definition is invalid.
    InvalidCreature {
        /// The creature's key.
        key: String,
        /// What is wrong.
        reason: &'static str,
    },
    /// More creature types than handles can address.
    TooManyCreatures,
    /// More entries of a kind (`resource`, `faction`) than handles can address.
    TooManyEntries(&'static str),
    /// A reference (faction, resource, override target) names a key that is not defined.
    UnknownReference {
        /// What kind of entity was expected.
        kind: &'static str,
        /// The key.
        key: String,
    },
    /// A pack refers to (or overrides) content of a pack outside its dependency closure.
    ReferenceOutsideDependencies {
        /// The referenced key.
        key: String,
        /// The referring pack.
        pack: String,
    },
    /// A creature names a flag the engine does not know.
    UnknownFlag(String),
    /// More than one pack provides hero parameters.
    DuplicateHeroParams(String),
    /// The hero parameters are invalid.
    InvalidHeroParams(&'static str),
    /// A spell, secondary skill, hero class or hero type is invalid (E04a T3).
    InvalidContent {
        /// What kind of entry.
        kind: &'static str,
        /// Its key.
        key: String,
        /// What is wrong.
        reason: &'static str,
    },
    /// The selected profile does not exist.
    UnknownProfile(String),
    /// A profile sets a quirk flag the engine does not know.
    UnknownQuirk {
        /// The profile.
        profile: String,
        /// The flag name.
        flag: String,
    },
    /// An override fixes a flag that is not a registered data quirk (`quirk.content.<name>`,
    /// ADR-0007, amendment E04b T8e).
    NotADataQuirk(String),
    /// The setup's ranking names a pack that is not enabled (ADR-0031 point 2, E18 T3).
    UnknownRankedPack(String),
    /// The setup's ranking names a pack twice.
    PackRankedTwice(String),
    /// The setup's ranking puts a pack before one it depends on (directly or not). Reported only
    /// when the dependencies alone have no cycle (that is [`CompileError::DependencyCycle`]).
    RankingContradictsDependencies {
        /// The pack ranked first.
        pack: String,
        /// A pack it depends on, ranked after it.
        depends: String,
    },
    /// A declared game option's name or kind is invalid (E18 T4).
    InvalidOption {
        /// The option's key.
        key: String,
        /// What is wrong.
        reason: &'static str,
    },
    /// A declared game option's default does not fit its kind (E18 T4).
    OptionDefaultMisfit {
        /// The option's key.
        key: String,
        /// How it does not fit.
        reason: &'static str,
    },
    /// A game option's requirement names a value that does not fit the required option
    /// (E18 T4).
    OptionRequirementMisfit {
        /// The requiring option's key.
        key: String,
        /// The required option's key.
        requires: String,
        /// How the value does not fit.
        reason: &'static str,
    },
    /// The setup chooses an option no enabled pack declares (E18 T4).
    UnknownOption(String),
    /// The setup chooses an option of a pack that is not enabled (E18 T4).
    OptionPackNotEnabled(String),
    /// The setup chooses a value that does not fit the option (E18 T4).
    OptionValueMisfit {
        /// The option's key.
        key: String,
        /// How it does not fit.
        reason: &'static str,
    },
    /// The setup chooses the same option twice (E18 T4).
    DuplicateOption(String),
    /// The setup sets an option away from its default while one of its requirements does not
    /// hold (E18 T4).
    BrokenOptionRequirement {
        /// The option's key.
        key: String,
        /// The required option's key.
        requires: String,
    },
    /// A pack's `[[switch]]` row names a switch whose key is not `<context>.<name>` with a known
    /// context (ADR-0031 point 4, E18 T5).
    InvalidSwitchKey {
        /// The providing pack.
        pack: String,
        /// The key.
        switch: String,
    },
    /// A pack provides a switch twice (a pack provides at most one variant per switch).
    SwitchProvidedTwice {
        /// The providing pack.
        pack: String,
        /// The switch.
        switch: String,
    },
    /// A switch's toggle is not an option of the providing pack (`option.<pack>.<name>`).
    ToggleOutsidePack {
        /// The providing pack.
        pack: String,
        /// The switch.
        switch: String,
        /// The toggle.
        toggle: String,
    },
    /// A pack provides a switch its context's registry does not know.
    UnknownSwitch {
        /// The first pack providing it.
        pack: String,
        /// The switch.
        switch: String,
    },
    /// A pack provides a variant its switch does not know.
    UnknownSwitchVariant {
        /// The providing pack.
        pack: String,
        /// The switch.
        switch: String,
        /// The variant.
        variant: String,
    },
    /// A switch's toggle is an option of the providing pack that is not a bool.
    ToggleNotBool {
        /// The providing pack.
        pack: String,
        /// The switch.
        switch: String,
        /// The toggle.
        toggle: String,
    },
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPackId(id) => write!(f, "invalid pack id `{id}`"),
            Self::DuplicatePack(id) => write!(f, "pack `{id}` is loaded twice"),
            Self::MissingDependency { pack, depends } => {
                write!(
                    f,
                    "pack `{pack}` depends on `{depends}`, which is not enabled"
                )
            }
            Self::DependencyCycle(pack) => {
                write!(f, "pack dependencies form a cycle through `{pack}`")
            }
            Self::KeyOutsidePack { key, pack } => {
                write!(f, "pack `{pack}` defines `{key}` outside its namespace")
            }
            Self::DuplicateKey(key) => write!(f, "`{key}` is defined twice"),
            Self::InvalidCreature { key, reason } => write!(f, "creature `{key}`: {reason}"),
            Self::TooManyCreatures => f.write_str("too many creature types"),
            Self::TooManyEntries(kind) => write!(f, "too many {kind} entries"),
            Self::UnknownReference { kind, key } => write!(f, "unknown {kind} `{key}`"),
            Self::ReferenceOutsideDependencies { key, pack } => write!(
                f,
                "pack `{pack}` refers to `{key}`, which is not in its dependencies"
            ),
            Self::UnknownFlag(name) => write!(f, "unknown creature flag `{name}`"),
            Self::DuplicateHeroParams(pack) => {
                write!(f, "pack `{pack}` provides hero parameters a second time")
            }
            Self::InvalidHeroParams(reason) => write!(f, "hero parameters: {reason}"),
            Self::InvalidContent { kind, key, reason } => write!(f, "{kind} `{key}`: {reason}"),
            Self::UnknownProfile(key) => write!(f, "unknown profile `{key}`"),
            Self::UnknownQuirk { profile, flag } => {
                write!(f, "profile `{profile}` sets unknown quirk flag `{flag}`")
            }
            Self::NotADataQuirk(flag) => {
                write!(
                    f,
                    "an override fixes `{flag}`, which is no registered data quirk flag"
                )
            }
            Self::UnknownRankedPack(pack) => {
                write!(f, "the ranking names `{pack}`, which is not enabled")
            }
            Self::PackRankedTwice(pack) => write!(f, "the ranking names `{pack}` twice"),
            Self::RankingContradictsDependencies { pack, depends } => write!(
                f,
                "the ranking puts `{pack}` before `{depends}`, which `{pack}` depends on"
            ),
            Self::InvalidOption { key, reason } => write!(f, "option `{key}`: {reason}"),
            Self::OptionDefaultMisfit { key, reason } => {
                write!(f, "option `{key}`: the default is {reason}")
            }
            Self::OptionRequirementMisfit {
                key,
                requires,
                reason,
            } => write!(
                f,
                "option `{key}` requires a value of `{requires}` that is {reason}"
            ),
            Self::UnknownOption(key) => write!(f, "unknown option `{key}`"),
            Self::OptionPackNotEnabled(key) => {
                write!(f, "option `{key}` belongs to a pack that is not enabled")
            }
            Self::OptionValueMisfit { key, reason } => {
                write!(f, "option `{key}`: the chosen value is {reason}")
            }
            Self::DuplicateOption(key) => write!(f, "option `{key}` is chosen twice"),
            Self::BrokenOptionRequirement { key, requires } => write!(
                f,
                "option `{key}` is set away from its default while its requirement on \
                 `{requires}` does not hold"
            ),
            Self::InvalidSwitchKey { pack, switch } => write!(
                f,
                "pack `{pack}` provides `{switch}`, which is no `<context>.<name>` switch key"
            ),
            Self::SwitchProvidedTwice { pack, switch } => {
                write!(f, "pack `{pack}` provides switch `{switch}` twice")
            }
            Self::ToggleOutsidePack {
                pack,
                switch,
                toggle,
            } => write!(
                f,
                "pack `{pack}` toggles switch `{switch}` with `{toggle}`, which is no option of its own"
            ),
            Self::UnknownSwitch { pack, switch } => {
                write!(f, "pack `{pack}` provides unknown switch `{switch}`")
            }
            Self::UnknownSwitchVariant {
                pack,
                switch,
                variant,
            } => write!(
                f,
                "pack `{pack}` provides unknown variant `{variant}` of switch `{switch}`"
            ),
            Self::ToggleNotBool {
                pack,
                switch,
                toggle,
            } => write!(
                f,
                "pack `{pack}` toggles switch `{switch}` with `{toggle}`, which is no bool option"
            ),
        }
    }
}

impl core::error::Error for CompileError {}
