//! Game options (ADR-0031 point 5, E18 T4): a closed, typed registry declared in pack data (a
//! pack's `options.toml`, parsed by `h3-pack`), one set of values per game, chosen at setup.
//!
//! A pack declares each option by its local name; the compile forms its key
//! `option.<pack>.<name>` and builds the registry in load order, then declaration order. Each
//! option gets a dense [`OptionHandle`] and its value is an `i32`: a bool's 0 or 1, a choice's
//! index, an integer's value. A rule binds an option by key once, at its ruleset part's compile
//! (`Ruleset::option`, `None` when the declaring pack is not enabled: the rule's absence), and
//! reads its value by handle at the decision point (`Ruleset::option_value`). Profiles set no
//! options (ADR-0007).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use h3_kernel::{CanonicalHash, Handle, StateHasher};

use crate::error::CompileError;
use crate::key::is_valid_part;
use crate::pack::ContentPack;

/// What values an option takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionKind {
    /// On or off (the value 1 or 0).
    Bool,
    /// One of the named choices (the value is the choice's index). Each name is a key part
    /// (`[a-z0-9_-]`), listed once.
    Choice(Vec<String>),
    /// An integer between `min` and `max`, both included.
    Int {
        /// The smallest value.
        min: i32,
        /// The largest value.
        max: i32,
    },
}

/// Why a value does not fit an option's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Misfit {
    WrongKind,
    OutOfRange,
    NotAChoice,
}

impl Misfit {
    fn reason(self) -> &'static str {
        match self {
            Self::WrongKind => "of the wrong kind",
            Self::OutOfRange => "out of range",
            Self::NotAChoice => "not among the choices",
        }
    }
}

impl OptionKind {
    /// The dense value of `value` for an option of this kind.
    fn value_of(&self, value: &OptionValue) -> Result<i32, Misfit> {
        match (self, value) {
            (Self::Bool, OptionValue::Bool(on)) => Ok(i32::from(*on)),
            (Self::Choice(choices), OptionValue::Choice(name)) => choices
                .iter()
                .position(|c| c == name)
                .and_then(|i| i32::try_from(i).ok())
                .ok_or(Misfit::NotAChoice),
            (Self::Int { min, max }, OptionValue::Int(v)) => i32::try_from(*v)
                .ok()
                .filter(|v| (*min..=*max).contains(v))
                .ok_or(Misfit::OutOfRange),
            _ => Err(Misfit::WrongKind),
        }
    }
}

/// A value as written in pack data and chosen at setup: its kind must match the option's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionValue {
    /// A bool option's value.
    Bool(bool),
    /// A choice option's value: the choice's name.
    Choice(String),
    /// An integer option's value.
    Int(i64),
}

/// The text form (for messages and tools): `true` or `false`, the choice's name, the integer in
/// decimal.
impl fmt::Display for OptionValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(on) => write!(f, "{on}"),
            Self::Choice(name) => f.write_str(name),
            Self::Int(v) => write!(f, "{v}"),
        }
    }
}

/// A dependency of an option on another option's value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionRequirement {
    /// The required option's key (`option.<pack>.<name>`), of the declaring pack's dependency
    /// closure.
    pub option: String,
    /// The value it must have.
    pub is: OptionValue,
}

/// An option as a pack declares it (`[[option]]` in `options.toml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionDecl {
    /// The local name (a key part); the key is `option.<pack>.<name>`.
    pub name: String,
    /// What values it takes.
    pub kind: OptionKind,
    /// The value of a game that does not choose one.
    pub default: OptionValue,
    /// Conditions for setting it away from its default: each must hold.
    pub requires: Vec<OptionRequirement>,
}

/// A compiled option of the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOption {
    /// `option.<pack>.<name>`.
    pub key: String,
    /// What values it takes.
    pub kind: OptionKind,
    /// The default's dense value.
    pub default: i32,
    /// The requirements as (option, dense value), in declaration order.
    pub requires: Vec<(OptionHandle, i32)>,
}

/// Handle of an option in a ruleset's registry (load order, then declaration order).
pub type OptionHandle = Handle<GameOption>;

impl GameOption {
    /// The value a dense value of this option stands for, if it is one of its values (a bool's
    /// 0 or 1, a choice's index, an integer within the bounds).
    pub fn value(&self, value: i32) -> Option<OptionValue> {
        match &self.kind {
            OptionKind::Bool => match value {
                0 => Some(OptionValue::Bool(false)),
                1 => Some(OptionValue::Bool(true)),
                _ => None,
            },
            OptionKind::Choice(choices) => usize::try_from(value)
                .ok()
                .and_then(|i| choices.get(i))
                .map(|name| OptionValue::Choice(name.clone())),
            OptionKind::Int { min, max } => (*min..=*max)
                .contains(&value)
                .then_some(OptionValue::Int(i64::from(value))),
        }
    }
}

const PREFIX: &str = "option.";

/// The pack part of an option key (`option.<pack>.<name>`), if it has that shape.
fn key_pack(key: &str) -> Option<&str> {
    key.strip_prefix(PREFIX)?
        .split_once('.')
        .map(|(pack, _)| pack)
}

/// The options of the enabled packs, compiled.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct OptionRegistry {
    options: Vec<GameOption>,
    index: BTreeMap<String, OptionHandle>,
}

impl OptionRegistry {
    /// Compiles the packs' declarations (`order` and `closures` as the ruleset's load order
    /// gives them) and checks them (E18 design §5).
    pub(crate) fn compile(
        order: &[&ContentPack],
        closures: &[BTreeSet<String>],
    ) -> Result<Self, CompileError> {
        let mut registry = Self::default();
        // First every key, so that a requirement may name an option declared later.
        for pack in order {
            let id = &pack.manifest.id;
            for decl in &pack.options {
                let key = key_of(id, &decl.name);
                check_kind(&key, &decl.name, &decl.kind)?;
                let default = decl.kind.value_of(&decl.default).map_err(|m| {
                    CompileError::OptionDefaultMisfit {
                        key: key.clone(),
                        reason: m.reason(),
                    }
                })?;
                let handle = OptionHandle::from_index(registry.options.len())
                    .ok_or(CompileError::TooManyEntries("option"))?;
                if registry.index.insert(key.clone(), handle).is_some() {
                    return Err(CompileError::DuplicateKey(key));
                }
                registry.options.push(GameOption {
                    key,
                    kind: decl.kind.clone(),
                    default,
                    requires: Vec::new(),
                });
            }
        }
        let decls = order
            .iter()
            .zip(closures)
            .flat_map(|(pack, closure)| pack.options.iter().map(move |d| (pack, closure, d)));
        let mut requires = Vec::with_capacity(registry.options.len());
        for ((pack, closure, decl), declared) in decls.zip(&registry.options) {
            let mut list = Vec::with_capacity(decl.requires.len());
            for r in &decl.requires {
                let (target, option) = registry
                    .index
                    .get(&r.option)
                    .and_then(|&h| registry.options.get(h.index()).map(|o| (h, o)))
                    .ok_or_else(|| CompileError::UnknownReference {
                        kind: "option",
                        key: r.option.clone(),
                    })?;
                if !key_pack(&r.option).is_some_and(|p| closure.contains(p)) {
                    return Err(CompileError::ReferenceOutsideDependencies {
                        key: r.option.clone(),
                        pack: pack.manifest.id.clone(),
                    });
                }
                let is = option.kind.value_of(&r.is).map_err(|m| {
                    CompileError::OptionRequirementMisfit {
                        key: declared.key.clone(),
                        requires: r.option.clone(),
                        reason: m.reason(),
                    }
                })?;
                list.push((target, is));
            }
            requires.push(list);
        }
        for (option, list) in registry.options.iter_mut().zip(requires) {
            option.requires = list;
        }
        Ok(registry)
    }

    /// The options in registry order.
    pub(crate) fn options(&self) -> &[GameOption] {
        &self.options
    }

    /// The handle of the option `key`, if an enabled pack declares it.
    pub(crate) fn handle(&self, key: &str) -> Option<OptionHandle> {
        self.index.get(key).copied()
    }

    /// Every option at its default.
    pub(crate) fn defaults(&self) -> Vec<i32> {
        self.options.iter().map(|o| o.default).collect()
    }

    /// The dense values of a game that chooses `chosen` (the others keep their defaults), checked
    /// as the setup checks them (E18 design §5): refused are an unknown key, an option of a pack
    /// not among `enabled` (the ruleset's `(id, version)` list), a value of the wrong kind or out
    /// of range, the same key twice, and an option set away from its default while one of its
    /// requirements does not hold with the other options' chosen or default values.
    pub(crate) fn choose(
        &self,
        enabled: &[(String, String)],
        chosen: &[(String, OptionValue)],
    ) -> Result<Vec<i32>, CompileError> {
        let mut values = self.defaults();
        let mut seen = BTreeSet::new();
        for (key, value) in chosen {
            let Some(handle) = self.handle(key) else {
                return Err(match key_pack(key) {
                    Some(pack) if !enabled.iter().any(|(id, _)| id == pack) => {
                        CompileError::OptionPackNotEnabled(key.clone())
                    }
                    _ => CompileError::UnknownOption(key.clone()),
                });
            };
            if !seen.insert(handle) {
                return Err(CompileError::DuplicateOption(key.clone()));
            }
            // The handle comes from the index, so both lookups succeed.
            let i = handle.index();
            values
                .get_mut(i)
                .zip(self.options.get(i))
                .map(|(slot, option)| {
                    option.kind.value_of(value).map(|v| *slot = v).map_err(|m| {
                        CompileError::OptionValueMisfit {
                            key: key.clone(),
                            reason: m.reason(),
                        }
                    })
                })
                .transpose()?;
        }
        for (option, value) in self.options.iter().zip(&values) {
            if *value == option.default {
                continue;
            }
            for &(target, is) in &option.requires {
                if values.get(target.index()) != Some(&is) {
                    return Err(CompileError::BrokenOptionRequirement {
                        key: option.key.clone(),
                        requires: self
                            .options
                            .get(target.index())
                            .map(|o| o.key.clone())
                            .unwrap_or_default(),
                    });
                }
            }
        }
        Ok(values)
    }

    /// The options whose value differs from their default, as (key, value), in key order.
    pub(crate) fn differing(&self, values: &[i32]) -> Vec<(String, OptionValue)> {
        self.index
            .values()
            .filter_map(|h| self.options.get(h.index()).zip(values.get(h.index())))
            .filter(|(o, v)| **v != o.default)
            .filter_map(|(o, v)| o.value(*v).map(|value| (o.key.clone(), value)))
            .collect()
    }

    /// The ruleset hash's trailing options section (E18 design §4), written only when at least
    /// one option is declared: the count, then per option in registry order its key, kind
    /// (0 bool, 1 choice with its names as length + strings, 2 int with min and max), default,
    /// requirements as length + (handle, value) and the game's value.
    pub(crate) fn hash_section(&self, values: &[i32], h: &mut StateHasher) {
        if self.options.is_empty() {
            return;
        }
        h.write_len(self.options.len());
        for (option, value) in self.options.iter().zip(values) {
            option.key.as_str().hash_into(h);
            match &option.kind {
                OptionKind::Bool => h.write_u8(0),
                OptionKind::Choice(choices) => {
                    h.write_u8(1);
                    h.write_len(choices.len());
                    for c in choices {
                        c.as_str().hash_into(h);
                    }
                }
                OptionKind::Int { min, max } => {
                    h.write_u8(2);
                    h.write_i32(*min);
                    h.write_i32(*max);
                }
            }
            h.write_i32(option.default);
            h.write_len(option.requires.len());
            for (target, is) in &option.requires {
                target.hash_into(h);
                h.write_i32(*is);
            }
            h.write_i32(*value);
        }
    }
}

/// `option.<pack>.<name>`.
fn key_of(pack: &str, name: &str) -> String {
    let mut key = String::from(PREFIX);
    key.push_str(pack);
    key.push('.');
    key.push_str(name);
    key
}

/// Checks a declaration's name and kind.
fn check_kind(key: &str, name: &str, kind: &OptionKind) -> Result<(), CompileError> {
    let invalid = |reason| {
        Err(CompileError::InvalidOption {
            key: String::from(key),
            reason,
        })
    };
    if !is_valid_part(name) {
        return invalid("the name is not a valid key part");
    }
    match kind {
        OptionKind::Bool => Ok(()),
        OptionKind::Choice(choices) => {
            if choices.is_empty() {
                return invalid("the choice list is empty");
            }
            if !choices.iter().all(|c| is_valid_part(c)) {
                return invalid("a choice is not a valid key part");
            }
            for (i, c) in choices.iter().enumerate() {
                if choices.get(..i).unwrap_or_default().contains(c) {
                    return invalid("a choice is listed twice");
                }
            }
            Ok(())
        }
        OptionKind::Int { min, max } => {
            if min > max {
                return invalid("min is above max");
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests;
