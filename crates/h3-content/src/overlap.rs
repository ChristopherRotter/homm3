//! The combination's overlaps (ADR-0031 point 3, E18 T3): the fields that the overrides of two or
//! more enabled packs set. Overrides apply in load order, field by field (a list field is one
//! field), so the last of an overlap's packs gives the ruleset's value.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::key::ContentKey;
use crate::pack::{ContentPack, CreaturePatch};

/// A field of one entity that the overrides of two or more enabled packs set (ADR-0031 point 3):
/// the last pack's value is the ruleset's. Listed by [`crate::Ruleset::overlaps`] for the tests
/// and the docs; not part of the ruleset hash (it follows from the content).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overlap {
    /// The overridden entity's key.
    pub key: ContentKey,
    /// The field's name in the pack format (`cost`, `abilities_outside_battle`, `specialty`…).
    pub field: &'static str,
    /// The entity's kind: `creature`, `hero type`, `hero class`, `spell`, `artifact` or
    /// `artifact slot`.
    pub kind: &'static str,
    /// The packs whose overrides set the field, in load order (each once).
    pub packs: Vec<String>,
}

/// The fields a creature patch sets, by their names in the pack format.
fn creature_fields(p: &CreaturePatch) -> [(&'static str, bool); 14] {
    [
        ("speed", p.speed.is_some()),
        ("name", p.name.is_some()),
        ("plural", p.plural.is_some()),
        ("faction", p.faction.is_some()),
        ("level", p.level.is_some()),
        ("cost", p.cost.is_some()),
        ("growth", p.growth.is_some()),
        ("horde_growth", p.horde_growth.is_some()),
        ("fight_value", p.fight_value.is_some()),
        ("ai_value", p.ai_value.is_some()),
        ("adventure_count", p.adventure_count.is_some()),
        ("flags", p.flags.is_some()),
        ("upgrades", p.upgrades.is_some()),
        ("abilities_outside_battle", p.abilities.is_some()),
    ]
}

/// The packs that set each overridden field so far, in load order, keyed by (entity key, field,
/// kind): the order of [`Overlap`]s.
#[derive(Debug, Default)]
pub(crate) struct FieldSetters(BTreeMap<(ContentKey, &'static str, &'static str), Vec<String>>);

impl FieldSetters {
    fn set(&mut self, kind: &'static str, key: &ContentKey, field: &'static str, pack: &str) {
        let packs = self.0.entry((key.clone(), field, kind)).or_default();
        if packs.last().is_none_or(|last| last != pack) {
            packs.push(String::from(pack));
        }
    }

    /// Records the fields the overrides of `pack` (just compiled, the packs before it in load
    /// order already recorded) set. `applies` tells whether an override gated by a data quirk
    /// (`fixes`) applies with the profile; one that does not sets nothing.
    pub(crate) fn record(&mut self, pack: &ContentPack, applies: impl Fn(Option<&str>) -> bool) {
        let id = pack.manifest.id.as_str();
        for o in &pack.creature_overrides {
            if applies(o.fixes.as_deref()) {
                for (field, _) in creature_fields(&o.patch).into_iter().filter(|(_, s)| *s) {
                    self.set("creature", &o.target, field, id);
                }
            }
        }
        for o in &pack.hero_overrides {
            if applies(o.fixes.as_deref()) {
                let fields = [
                    ("specialty", o.patch.specialty.is_some()),
                    ("skills", o.patch.skills.is_some()),
                    ("name", o.patch.name.is_some()),
                    ("army", o.patch.army.is_some()),
                ];
                for (field, _) in fields.into_iter().filter(|(_, s)| *s) {
                    self.set("hero type", &o.target, field, id);
                }
            }
        }
        for o in &pack.hero_class_overrides {
            if applies(o.fixes.as_deref()) {
                let fields = [
                    ("offer_intervals", o.patch.offer_intervals.is_some()),
                    ("skill_weights", o.patch.skill_weights.is_some()),
                ];
                for (field, _) in fields.into_iter().filter(|(_, s)| *s) {
                    self.set("hero class", &o.target, field, id);
                }
            }
        }
        for o in &pack.spell_overrides {
            let fields = [
                ("cost", o.patch.cost.is_some()),
                ("power", o.patch.power.is_some()),
                ("effect", o.patch.effect.is_some()),
            ];
            for (field, _) in fields.into_iter().filter(|(_, s)| *s) {
                self.set("spell", &o.target, field, id);
            }
        }
        for o in &pack.artifact_overrides {
            let fields = [
                ("name", o.patch.name.is_some()),
                ("cost", o.patch.cost.is_some()),
                ("effects", o.patch.effects.is_some()),
            ];
            for (field, _) in fields.into_iter().filter(|(_, s)| *s) {
                self.set("artifact", &o.target, field, id);
            }
        }
        for o in &pack.artifact_slot_overrides {
            let fields = [("name", o.name.is_some()), ("count", o.count.is_some())];
            for (field, _) in fields.into_iter().filter(|(_, s)| *s) {
                self.set("artifact slot", &o.target, field, id);
            }
        }
    }

    /// The fields two or more packs set, sorted by (entity key, field, kind).
    pub(crate) fn overlaps(self) -> Vec<Overlap> {
        self.0
            .into_iter()
            .filter(|(_, packs)| packs.len() > 1)
            .map(|((key, field, kind), packs)| Overlap {
                key,
                field,
                kind,
                packs,
            })
            .collect()
    }
}
