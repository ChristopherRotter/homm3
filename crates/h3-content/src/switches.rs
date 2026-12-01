//! Switches (ADR-0031 point 4, E18 T5): an aspect of a rule that an edition or an extension
//! changes, with one variant per source (`base`, `ab`, `sod`, `hota`, `era`, `wog`, …), each a
//! code path.
//!
//! The switches are closed registries in code, one per context ([`SwitchRegistry`], shaped like
//! the [`crate::QuirkRegistry`]: a switch's id is its position, a variant's id its position in the
//! switch's list, the first variant the default, the engine's plain rule). The packs *provide*
//! variants in data (`[[switch]]` rows of `core.toml`, [`crate::SwitchDef`]), optionally behind a
//! toggle (a bool game option of the same pack). The core's compile resolves them all by name
//! ([`ResolvedSwitches`], [`crate::Ruleset::switches`]): of the enabled packs providing a variant
//! of a switch, the last in load order whose toggle is on (or that has none) wins, else the
//! switch keeps its default. A context's part maps the rows of its context through its registry
//! once, at its compile ([`ResolvedSwitches::for_registry`]), into dense values
//! ([`SwitchValues`]) that its rules read at the decision point; the core's own switches
//! ([`CORE_SWITCHES`]) go through the same helper.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use h3_kernel::{CanonicalHash, StateHasher};

use crate::error::CompileError;
use crate::key::is_valid_part;
use crate::options::{OptionKind, OptionRegistry};
use crate::pack::ContentPack;
use crate::quirks::{QuirkFlag, Quirks};

/// The contexts a switch key may start with (`<context>.<name>`): the core (`content`) and the
/// contexts with a ruleset part. A context gets a switch registry with its first switch; a new
/// context is added here first.
pub const SWITCH_CONTEXTS: [&str; 5] = ["content", "battle", "adventure", "town", "rmg"];

/// The id of a switch in its registry: its position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SwitchId(u16);

impl SwitchId {
    /// The switch at registry position `index` (a context's constants name its switches so).
    pub const fn at(index: u16) -> Self {
        Self(index)
    }

    /// The switch's registry position.
    pub const fn index(self) -> u16 {
        self.0
    }
}

/// The id of a variant of a switch: its position in the switch's variants, the default first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct VariantId(u8);

impl VariantId {
    /// The default variant (the first of every switch): the engine's plain rule.
    pub const DEFAULT: Self = Self(0);

    /// The variant at position `index` of its switch's list.
    pub const fn at(index: u8) -> Self {
        Self(index)
    }

    /// The variant's position.
    pub const fn index(self) -> u8 {
        self.0
    }
}

/// A variant of a registered switch: its source name and the quirk flags it subsumes (the flags
/// it makes meaningless, which read as off while it is the switch's variant).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VariantEntry {
    name: &'static str,
    subsumes: &'static [QuirkFlag],
}

impl VariantEntry {
    /// The variant `name` (a source name: `base`, `ab`, `sod`, `hota`, `era`, `wog`, …)
    /// subsuming the quirk flags `subsumes`.
    pub const fn new(name: &'static str, subsumes: &'static [QuirkFlag]) -> Self {
        Self { name, subsumes }
    }

    /// The source name.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The quirk flags the variant subsumes.
    pub const fn subsumes(&self) -> &'static [QuirkFlag] {
        self.subsumes
    }
}

/// A registered switch: its key `<context>.<name>` and its variants, the first the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwitchEntry {
    key: &'static str,
    variants: &'static [VariantEntry],
}

impl SwitchEntry {
    /// The switch `key` (`<context>.<name>`) with `variants`, the first the default; at most 256
    /// are addressable.
    pub const fn new(key: &'static str, variants: &'static [VariantEntry]) -> Self {
        Self { key, variants }
    }

    /// The key.
    pub const fn key(&self) -> &'static str {
        self.key
    }

    /// The variants, by id.
    pub const fn variants(&self) -> &'static [VariantEntry] {
        self.variants
    }

    /// Looks a variant up by its source name.
    pub fn variant(&self, name: &str) -> Option<VariantId> {
        self.variants
            .iter()
            .position(|v| v.name == name)
            .and_then(|i| u8::try_from(i).ok())
            .map(VariantId)
    }
}

/// The closed list of a context's switches: a switch's id is its position, never reordered (the
/// quirk registry's rule). Each context crate holds its own; the core's is [`CORE_SWITCHES`].
#[derive(Debug, Clone, Copy)]
pub struct SwitchRegistry {
    context: &'static str,
    switches: &'static [SwitchEntry],
}

impl SwitchRegistry {
    /// The registry of `context` (one of [`SWITCH_CONTEXTS`]) over `switches`, whose keys start
    /// with `<context>.` (at most 65 536 are addressable).
    pub const fn new(context: &'static str, switches: &'static [SwitchEntry]) -> Self {
        Self { context, switches }
    }

    /// The context: the prefix of its switches' keys.
    pub const fn context(&self) -> &'static str {
        self.context
    }

    /// The switches, by id.
    pub const fn switches(&self) -> &'static [SwitchEntry] {
        self.switches
    }

    /// Looks a switch up by its key.
    pub fn lookup(&self, key: &str) -> Option<SwitchId> {
        self.find(key).map(|(id, _)| id)
    }

    /// The switch `key` with its id.
    fn find(&self, key: &str) -> Option<(SwitchId, &'static SwitchEntry)> {
        (0u16..)
            .zip(self.switches)
            .find(|(_, e)| e.key == key)
            .map(|(i, e)| (SwitchId(i), e))
    }

    /// Number of switches.
    pub fn len(&self) -> usize {
        self.switches.len()
    }

    /// Whether the registry has no switch.
    pub fn is_empty(&self) -> bool {
        self.switches.is_empty()
    }
}

/// The core's own switches (context `content`): none yet. A switch is added with its rule, its
/// tests and a key that never changes position.
pub const CORE_SWITCHES: SwitchRegistry = SwitchRegistry::new("content", &[]);

/// One pack's provision of a variant, as the core resolved it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Provision {
    pack: String,
    variant: String,
}

/// A switch some enabled pack provides a variant of.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Provided {
    key: String,
    context: &'static str,
    /// Every provision, in load order.
    provisions: Vec<Provision>,
    /// The provision that won: the last in load order whose toggle is on; none when every
    /// toggle is off (the switch keeps its default).
    winner: Option<usize>,
}

impl Provided {
    fn winner(&self) -> Option<&str> {
        self.winner
            .and_then(|i| self.provisions.get(i))
            .map(|p| p.variant.as_str())
    }
}

/// The switches the enabled packs provide variants of, resolved by name in the core's compile
/// ([`crate::Ruleset::switches`]): by switch key, the variant that won.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResolvedSwitches {
    switches: Vec<Provided>,
}

impl ResolvedSwitches {
    /// Whether no enabled pack provides a variant of any switch (the ruleset hash then has no
    /// switch section).
    pub fn is_empty(&self) -> bool {
        self.switches.is_empty()
    }

    /// The resolved rows `(switch key, variant name)`, by key: the switches whose variant a pack
    /// decided. A switch not listed keeps its default.
    pub fn rows(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.switches
            .iter()
            .filter_map(|s| s.winner().map(|v| (s.key.as_str(), v)))
    }

    /// The variant that won the switch `key`, if a pack decided it (else it keeps its default).
    pub fn variant(&self, key: &str) -> Option<&str> {
        self.switches
            .iter()
            .find(|s| s.key == key)
            .and_then(Provided::winner)
    }

    /// Maps the rows of `registry`'s context to dense values: refuses a switch the registry does
    /// not know and a variant its switch does not know (every provision is checked, also one
    /// whose toggle is off); a switch no pack decided keeps its default. A context's part calls
    /// this once, at its compile.
    pub fn for_registry(&self, registry: &SwitchRegistry) -> Result<SwitchValues, CompileError> {
        let mut chosen = BTreeMap::new();
        for switch in self
            .switches
            .iter()
            .filter(|s| s.context == registry.context)
        {
            let (id, entry) =
                registry
                    .find(&switch.key)
                    .ok_or_else(|| CompileError::UnknownSwitch {
                        pack: first_pack(switch),
                        switch: switch.key.clone(),
                    })?;
            let ids = switch
                .provisions
                .iter()
                .map(|p| {
                    entry
                        .variant(&p.variant)
                        .ok_or_else(|| CompileError::UnknownSwitchVariant {
                            pack: p.pack.clone(),
                            switch: switch.key.clone(),
                            variant: p.variant.clone(),
                        })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let variant = switch.winner.and_then(|i| ids.get(i).copied());
            chosen.insert(id, variant.unwrap_or_default());
        }
        let variants: Vec<VariantId> = (0u16..)
            .zip(registry.switches)
            .map(|(i, _)| chosen.get(&SwitchId(i)).copied().unwrap_or_default())
            .collect();
        let subsumed = registry
            .switches
            .iter()
            .zip(&variants)
            .filter_map(|(entry, v)| entry.variants.get(usize::from(v.0)))
            .flat_map(|v| v.subsumes.iter().copied())
            .collect();
        Ok(SwitchValues { variants, subsumed })
    }
}

/// The first pack providing a variant of `switch` (every provided switch has one).
fn first_pack(switch: &Provided) -> String {
    switch
        .provisions
        .first()
        .map(|p| p.pack.clone())
        .unwrap_or_default()
}

impl CanonicalHash for ResolvedSwitches {
    /// The count of provided switches, then per switch by key its key and the variant that won
    /// (an optional string: none when every provider's toggle is off).
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_len(self.switches.len());
        for switch in &self.switches {
            switch.key.as_str().hash_into(h);
            h.write_bool(switch.winner.is_some());
            switch.winner().unwrap_or_default().hash_into(h);
        }
    }
}

/// A context's switches as dense values ([`ResolvedSwitches::for_registry`]): per switch of the
/// registry its variant, and the quirk flags those variants subsume.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchValues {
    variants: Vec<VariantId>,
    subsumed: Vec<QuirkFlag>,
}

impl SwitchValues {
    /// The variant of `switch` (of the registry these values were mapped through; the default for
    /// an id outside it).
    pub fn variant(&self, switch: SwitchId) -> VariantId {
        self.variants
            .get(usize::from(switch.0))
            .copied()
            .unwrap_or_default()
    }

    /// The quirk flags as this context's rules read them: `quirks` (the profile's,
    /// [`crate::Ruleset::quirks`]) with every flag a resolved variant subsumes off.
    pub fn effective_quirks(&self, quirks: Quirks) -> Quirks {
        self.subsumed
            .iter()
            .fold(quirks, |q, &flag| q.with(flag, false))
    }
}

/// Resolves the `[[switch]]` rows of the packs in load `order` by name (ADR-0031 point 4): checks
/// each row (its key's shape and context, one variant per switch and pack, a toggle that is a
/// bool option of the pack's own) and, per switch, lets the last provision in load order whose
/// toggle is on (by the game's option `values`) win.
pub(crate) fn resolve(
    order: &[&ContentPack],
    options: &OptionRegistry,
    values: &[i32],
) -> Result<ResolvedSwitches, CompileError> {
    let mut by_key: BTreeMap<&str, Provided> = BTreeMap::new();
    for pack in order {
        let id = pack.manifest.id.as_str();
        let mut seen = BTreeSet::new();
        for def in &pack.switches {
            let context =
                context_of(&def.switch).ok_or_else(|| CompileError::InvalidSwitchKey {
                    pack: String::from(id),
                    switch: def.switch.clone(),
                })?;
            if !seen.insert(def.switch.as_str()) {
                return Err(CompileError::SwitchProvidedTwice {
                    pack: String::from(id),
                    switch: def.switch.clone(),
                });
            }
            let on = def.toggle.as_deref().map_or(Ok(true), |toggle| {
                toggle_on(options, values, id, &def.switch, toggle)
            })?;
            let provided = by_key.entry(&def.switch).or_insert_with(|| Provided {
                key: def.switch.clone(),
                context,
                provisions: Vec::new(),
                winner: None,
            });
            provided.winner = on.then_some(provided.provisions.len()).or(provided.winner);
            provided.provisions.push(Provision {
                pack: String::from(id),
                variant: def.variant.clone(),
            });
        }
    }
    Ok(ResolvedSwitches {
        switches: by_key.into_values().collect(),
    })
}

/// The context of a switch key `<context>.<name>`, if the key has that shape and a known context.
fn context_of(key: &str) -> Option<&'static str> {
    let (context, name) = key.split_once('.')?;
    SWITCH_CONTEXTS
        .iter()
        .copied()
        .find(|c| *c == context)
        .filter(|_| is_valid_part(name))
}

/// Whether the toggle `toggle` of pack `pack`'s provision of `switch` is on: the game's value of
/// that option (the setup's choice, else its default). Refuses a toggle that is not
/// `option.<pack>.<name>` (another pack's), an option no enabled pack declares, and one that is
/// not a bool.
fn toggle_on(
    options: &OptionRegistry,
    values: &[i32],
    pack: &str,
    switch: &str,
    toggle: &str,
) -> Result<bool, CompileError> {
    toggle
        .strip_prefix("option.")
        .and_then(|rest| rest.strip_prefix(pack))
        .and_then(|rest| rest.strip_prefix('.'))
        .filter(|name| is_valid_part(name))
        .ok_or_else(|| CompileError::ToggleOutsidePack {
            pack: String::from(pack),
            switch: String::from(switch),
            toggle: String::from(toggle),
        })?;
    let (option, value) = options
        .handle(toggle)
        .and_then(|h| options.options().get(h.index()).zip(values.get(h.index())))
        .ok_or_else(|| CompileError::UnknownReference {
            kind: "option",
            key: String::from(toggle),
        })?;
    matches!(option.kind, OptionKind::Bool)
        .then_some(*value != 0)
        .ok_or_else(|| CompileError::ToggleNotBool {
            pack: String::from(pack),
            switch: String::from(switch),
            toggle: String::from(toggle),
        })
}

#[cfg(test)]
mod tests;
