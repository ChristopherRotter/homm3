//! Step 10's object choice (`rmg_object_choose` 0x546190; survey
//! `docs/rules/surveys/E14-generator.md` §2.4, "Choosing an object", §3.2.10, RMG-TRS-004 and
//! -005; E14 T5d): over the object generators (+0x10F0, [`ObjectGenerators::generators`]) in
//! order, the candidates for a zone generator, a value range and the caller's flags, a prototype
//! drawn for each (0x546154) before its footprint and density tests; then one chosen by weight
//! (`rand() %` the kept densities summed, 0x546489) and its object created (the generator's slot
//! 0, [`ObjectGenerators::create`]).
//!
//! Its callers: the pile's fill (`rmg_pile_fill` 0x546520: the first object any type, the later
//! ones not of a type whose object settings +0 is set and +2 clear; both allowing seer huts and
//! Keymaster's Tents, the density filter as the pile is built, no point) and the placed hooks'
//! replacements (`rmg_keymaster_object_placed` 0x5338E0, `rmg_seer_hut_place` 0x54B490: v to
//! 1.5 v, neither flag, no density filter, the removed object's position).
use alloc::vec::Vec;

use crate::cells::Cells;
use crate::generate::{Stream, Trace};
use crate::generators::{NewObject, ObjectGenerators, ValueInput};
use crate::layout::ZoneGenerator;
use crate::objects::{ObjectFault, Objects, Shape, draw_prototype, footprint_blocked};
use crate::part::{OBJECT_TYPES, ObjectGenerator, TypeLimits, Zone};
use crate::towns::TownCounts;

/// The call site of the weighted choice (`rmg_object_choose`, `rmg_object_weight_draw`):
/// `rand() %` the kept generators' densities summed (signed), once per choice with a candidate.
pub const SITE_OBJECT_WEIGHT: u32 = 0x0054_6489;

/// What every choice reads of the generation besides its zone generator.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ChooseInput<'a> {
    /// The object generators (+0x10F0).
    pub generators: &'a ObjectGenerators,
    /// The limits by object type, per map and per zone (RMG-SET-009,
    /// [`crate::GeneratorTables::type_limits`]).
    pub limits: &'a TypeLimits,
    /// The towns counted (+0xF60, +0xF64), which the values read.
    pub towns: &'a TownCounts,
}

impl<'a> ChooseInput<'a> {
    /// What the values read for zone generator `zone`: its +0x8 town type, the towns counted,
    /// the seer hut prototype valued (+0xF58), the seer huts blocked (+0x10B4) and the Keymaster
    /// colour (+0xF5C) as `objects` hold them now.
    pub(crate) fn values(&self, zone: &ChoiceZone, objects: &Objects) -> ValueInput<'a> {
        ValueInput {
            town_type: zone.town_type,
            towns: self.towns,
            seer_prototype: objects.seer_prototype().cast_signed(),
            seers_blocked: objects.seers_blocked(),
            keymaster: objects.keymaster(),
        }
    }
}

/// The zone generator a choice is for (`rmg_object_choose`'s first argument), as it reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ChoiceZone {
    /// Its index among the zone generators: its counts by type (+0x44, the objects whose
    /// entrance is in its zone; [`Objects::zone_count`]).
    pub index: usize,
    /// Its zone's id (+0x0's +0x0), the footprint test's zone.
    pub id: i32,
    /// +0x8: the town type the values read ([`ZoneGenerator::town_type_2`]).
    pub town_type: i32,
    /// +0xC: its terrain, the prototypes' (dirt 0 to lava 7, water 8).
    pub terrain: u32,
}

impl ChoiceZone {
    /// Zone generator `index`, `generator`, of the template zone `zone`.
    pub(crate) fn new(index: usize, generator: &ZoneGenerator, zone: &Zone) -> Self {
        Self {
            index,
            id: zone.id,
            town_type: generator.town_type_2,
            terrain: generator.terrain.cast_unsigned(),
        }
    }
}

/// What a choice asks (`rmg_object_choose`'s arguments after the zone generator; the value's
/// out pointer is [`Chosen::value`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ask {
    /// +0xC: the least value.
    pub min: i32,
    /// +0x10: the greatest value.
    pub max: i32,
    /// +0x18: any type; clear, a generator whose type's object settings +0 is set and +2 clear
    /// is refused (the pile's later objects, the replacements).
    pub any_type: bool,
    /// +0x1C: the seer huts and Keymaster's Tents allowed; clear, a generator whose constant test
    /// (slot 2, [`ObjectGenerators::constant`]) is true is refused (the replacements).
    pub constant: bool,
    /// +0x20: the density filter (the pile's second three tries).
    pub density: bool,
    /// +0x24 to +0x2C: the cell the object will stand at, its footprint tested there (the
    /// original tests it when x is 0 or more; its callers give (-1, -1, -1) or a cell of the map);
    /// none for a pile's objects.
    pub at: Option<[i32; 3]>,
}

/// The object chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chosen {
    /// Its generator, by its index among [`ObjectGenerators::generators`].
    pub generator: usize,
    /// The object its slot 0 created, of the prototype drawn for it.
    pub object: NewObject,
    /// Its generator's value, read again after the choice (the out pointer +0x14).
    pub value: i32,
}

/// `rmg_object_choose` 0x546190 for zone generator `zone` and `ask` (RMG-TRS-004, -005): the
/// generators kept, each with the prototype drawn for it (`Choice::keep`). None kept: none, no
/// draw. Else r = `rand() %` their densities (+0x10) summed (0x546489, signed), the first kept
/// generator whose density, taken from r with those before it, leaves it negative (a density 0
/// is never chosen); its value read again (slot 1, as the candidate's: nothing it reads changed)
/// and its object created with the prototype drawn for it (slot 0, [`ObjectGenerators::create`]:
/// its own draws follow; a prison without a hero left: none).
///
/// The draws of every candidate stand, whatever the filter and the choice. What the original
/// does not survive is recorded in `objects` ([`Objects::take_fault`]): a density's divisor 0
/// ([`ObjectFault::Density`], RMG-QUIRK-3), a template past the masks' bits
/// ([`ObjectFault::MaskBit`]) or a footprint test's fault refuses the candidate; a sum of 0 or a
/// walk past the list ([`ObjectFault::Weight`]) chooses none.
// rule: RMG-TRS-004, RMG-TRS-005
pub(crate) fn choose<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &ChooseInput<'_>,
    zone: &ChoiceZone,
    ask: &Ask,
    cells: &Cells,
    objects: &mut Objects,
    banned: &mut [bool],
) -> Option<Chosen> {
    let choice = Choice {
        input,
        zone,
        ask,
        cells,
        values: input.values(zone, objects),
    };
    let (kept, sum) = choice.keep(stream, objects);
    if kept.is_empty() {
        return None;
    }
    // `rand()` is at most 0x7FFF: the signed remainder is not negative.
    let r = stream.draw(SITE_OBJECT_WEIGHT).cast_signed();
    let pick = r.checked_rem(sum).and_then(|mut rest| {
        kept.iter().position(|&(i, _)| {
            rest = rest.wrapping_sub(choice.generators()[i].density);
            rest < 0
        })
    });
    let Some(k) = pick else {
        objects.fail(ObjectFault::Weight);
        return None;
    };
    let (i, prototype) = kept[k];
    let g = &choice.generators()[i];
    let value = input.generators.value(g, &choice.values);
    input
        .generators
        .create(stream, g, prototype, objects, banned)
        .map(|object| Chosen {
            generator: i,
            object,
            value,
        })
}

/// One choice's arguments and the values' input (+0xF5C read once, before the loop; +0xF58 and
/// +0x10B4, which no candidate changes, with it).
struct Choice<'s, 'a> {
    input: &'s ChooseInput<'a>,
    zone: &'s ChoiceZone,
    ask: &'s Ask,
    cells: &'s Cells,
    values: ValueInput<'a>,
}

impl Choice<'_, '_> {
    /// The object generators in their order.
    fn generators(&self) -> &[ObjectGenerator] {
        self.input.generators.generators()
    }

    /// The kept generators and their prototypes, by index, and their densities summed (32-bit):
    /// per generator in order its tests and draw ([`Choice::candidate`]), then with the density
    /// filter its density ([`density`]) against the best B, 0 at first: refused when below
    /// 3B / 4; when B < 3d / 4 the list and the sum emptied and B = d. B changes only there.
    // rule: RMG-TRS-004
    fn keep<T: Trace>(
        &self,
        stream: &mut Stream<'_, T>,
        objects: &mut Objects,
    ) -> (Vec<(usize, usize)>, i32) {
        let mut kept: Vec<(usize, usize)> = Vec::new();
        let (mut sum, mut best) = (0i32, 0i32);
        for (i, g) in self.generators().iter().enumerate() {
            let Some((value, prototype)) = self.candidate(stream, objects, g) else {
                continue;
            };
            if self.ask.density {
                let shape = objects.prototypes()[prototype].shape;
                let d = match density(&shape, value) {
                    Ok(d) => d,
                    Err(fault) => {
                        objects.fail(fault);
                        continue;
                    }
                };
                if d < best.wrapping_mul(3) / 4 {
                    continue;
                }
                if best < d.wrapping_mul(3) / 4 {
                    kept.clear();
                    sum = 0;
                    best = d;
                }
            }
            sum = sum.wrapping_add(g.density);
            kept.push((i, prototype));
        }
        (kept, sum)
    }

    /// Generator `g`'s tests as `rmg_object_choose` 0x546214 to 0x5462F6 runs them, in order:
    /// with `any_type` clear, its type's object settings (`object_settings_pointer` 0x660428)
    /// not +0 set with +2 clear; with `constant` clear, its constant test (slot 2) false; the
    /// map's count of its type (+0x1110) below `rmg_type_limit_map` 0x69CE4C's and its zone
    /// generator's (+0x44) below `rmg_type_limit_zone` 0x69D1F4's (signed); its value (slot 1,
    /// the zone generator's) 0 or more and within `min` to `max`; then a prototype of its type
    /// and subtype for the zone generator's terrain drawn (`rmg_prototype_draw`, the draw
    /// 0x546154 when there is one); with a point, its footprint not blocked there
    /// (`rmg_map_footprint_blocked` 0x5318B0 with its flag set: bit 26 refuses an entrance cell;
    /// a fault refuses, recorded). Its value and the prototype when it passes.
    // rule: RMG-TRS-004
    fn candidate<T: Trace>(
        &self,
        stream: &mut Stream<'_, T>,
        objects: &mut Objects,
        g: &ObjectGenerator,
    ) -> Option<(i32, usize)> {
        let (input, zone, ask) = (self.input, self.zone, self.ask);
        // A type past the tables is refused (the compiler refuses such a generator,
        // `RmgCompileError::GeneratorTables`).
        let t = usize::try_from(g.object_type).unwrap_or(OBJECT_TYPES);
        let under = |count: Option<&i32>, limits: &[i32; OBJECT_TYPES]| {
            count.zip(limits.get(t)).is_some_and(|(c, l)| c < l)
        };
        let passes = (ask.any_type
            || !objects
                .settings_of(t)
                .is_some_and(|s| s.not_entered && !s.removable))
            && (ask.constant || !ObjectGenerators::constant(g))
            && under(objects.count_by_type().get(t), &input.limits.map)
            && under(objects.zone_count(zone.index).get(t), &input.limits.zone);
        let value = passes
            .then(|| input.generators.value(g, &self.values))
            .filter(|&v| v >= 0 && v >= ask.min && v <= ask.max)?;
        let prototype =
            draw_prototype(stream, objects, zone.terrain, t, g.subtype.cast_unsigned())?;
        let shape = objects.prototypes()[prototype].shape;
        let free = ask.at.is_none_or(|at| {
            footprint_blocked(self.cells, &shape, at, zone.id, true).map_or_else(
                |fault| {
                    objects.fail(fault);
                    false
                },
                |blocked| !blocked,
            )
        });
        free.then_some((value, prototype))
    }
}

/// The density filter's density (`rmg_object_choose` 0x54630A to 0x54639B): `value` divided
/// (signed, truncated) by the cells of the template's footprint, columns from the anchor
/// leftward and in each the rows upward, that are not passable (+0x4) or are an entrance (+0xC).
/// A cell past the masks' 48 bits (a footprint past 8 × 6): the original throws `std::bitset`'s
/// range error ([`ObjectFault::MaskBit`]); no such cell: it divides by zero (RMG-QUIRK-3,
/// [`ObjectFault::Density`]).
// rule: RMG-TRS-004
fn density(shape: &Shape, value: i32) -> Result<i32, ObjectFault> {
    (0..shape.width)
        .flat_map(|c| (0..shape.height).map(move |r| shape.cell(c, r)))
        .try_fold(0i32, |n, cell| {
            cell.map(|(passable, entrance)| n + i32::from(!passable || entrance))
        })
        .ok_or(ObjectFault::MaskBit)
        .and_then(|n| value.checked_div(n).ok_or(ObjectFault::Density))
}

#[cfg(test)]
pub(crate) mod tests;
