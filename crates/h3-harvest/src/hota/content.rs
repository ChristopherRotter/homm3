//! HotA's new core and battle content (E34 M2 T2c1; survey `E34-hota.md` §1.2 to §1.5): creatures
//! 150 to 199, secondary skills 28 and 29, spell 81, hero classes 18 to 23, heroes 156 to 214 and
//! artifacts 141 to 165, from `HotA.dat`'s records and `HotA_lng.lod`'s `HCTRAITS.TXT`.
//!
//! The records are the game's own layouts (`docs/formats/installation.md` §5, §7.1, §7.2). What a
//! creature or an artifact does beyond its numbers is code: the gap-fill file says it in the packs'
//! terms with a source, and names what the engine has no term for yet (`[[unbuilt]]`), which goes
//! into the pack as a comment beside the entry and into the stub registry.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::gapfill::GapFill;
use super::numbers::Numbers;
use super::pack::ID;
use super::sources::{Dat, Lng, fit, number};
use crate::artifacts::SLOT_KINDS;
use crate::gapfill::AbilitySpec;
use crate::{RESOURCE_COUNT, WAR_MACHINE_BIT, flags, key_of, quote};

/// A block of HotA's numbers: the first and their count.
type Block = (usize, usize);

/// HotA's creatures.
const CREATURES: Block = (150, 50);
/// Its secondary skills.
const SKILLS: Block = (28, 2);
/// Its spells.
const SPELLS: Block = (81, 1);
/// Its hero classes.
const CLASSES: Block = (18, 6);
/// Its heroes.
const HEROES: Block = (156, 59);
/// The numbers of its artifacts (144 and 145 stay empty).
const ARTIFACTS: [std::ops::Range<usize>; 2] = [141..144, 146..166];

/// The war machines' creature numbers, the game's (the Catapult to the Ammo Cart) and HotA's Cannon.
const WAR_MACHINES: [i32; 5] = [145, 146, 147, 148, 150];

/// The growth of a skill specialty a hero level, in basis points: the game's (`installation.md`
/// §7.4: 0.05), which HotA leaves alone.
const SKILL_SPECIALTY_BP: u16 = 500;

/// The Catapult's flag bit: the Cannon has it (it shoots at walls), but the engine's `catapult` flag
/// is the machine every besieger has, so the Cannon goes without it (HTA-STUB-2).
const CATAPULT_BIT: u32 = 0x20;

/// The slot kind and the artifact class of `HotA.dat`'s numbers (the comments beside them), by
/// number. Slot 0 is none.
const SLOTS: [&str; 15] = [
    "",
    "head",
    "shoulders",
    "neck",
    "right_hand",
    "left_hand",
    "torso",
    "ring",
    "feet",
    "misc",
    "war_machine_1",
    "war_machine_2",
    "war_machine_3",
    "war_machine_4",
    "spell_book",
];
/// See [`SLOTS`].
const ARTIFACT_CLASSES: [(i32, &str); 5] = [
    (1, "special"),
    (2, "treasure"),
    (4, "minor"),
    (8, "major"),
    (16, "relic"),
];

/// What the writers share.
#[derive(Debug)]
pub struct Build<'a> {
    /// `HotA.dat`.
    pub dat: &'a Dat<'a>,
    /// `HotA_lng.lod`.
    pub lng: &'a Lng<'a>,
    /// HotA's gap-fill file.
    pub gap: &'a GapFill,
    /// The game's: the parameters of its formulas (specialties, offers).
    pub game: &'a crate::gapfill::GapFill,
    /// Every pack's content by number, HotA's included ([`Build::register`]).
    pub numbers: Numbers,
    /// The names the gap-fill file gave that an entry took.
    used: BTreeSet<(&'static str, String)>,
}

/// A reference in quotes.
fn quoted(reference: &str) -> String {
    format!("\"{reference}\"")
}

/// An inline table: an effect or ability by its kind and parameters.
fn inline(kind: &str, params: &[(&str, String)]) -> String {
    let mut parts = vec![format!("kind = {}", quote(kind))];
    parts.extend(params.iter().map(|(k, v)| format!("{k} = {v}")));
    format!("{{ {} }}", parts.join(", "))
}

/// A list of abilities or effects as the gap-fill file has them.
fn specs(list: &[AbilitySpec]) -> Vec<String> {
    list.iter()
        .map(|spec| {
            let creature = spec.creature.iter().map(|c| ("creature", quote(c)));
            let rest = spec.params.iter().map(|(k, v)| (k.as_str(), v.to_string()));
            inline(&spec.kind, &creature.chain(rest).collect::<Vec<_>>())
        })
        .collect()
}

impl<'a> Build<'a> {
    /// The writers on the packs' numbers so far.
    pub fn new(
        dat: &'a Dat<'a>,
        lng: &'a Lng<'a>,
        gap: &'a GapFill,
        game: &'a crate::gapfill::GapFill,
        numbers: Numbers,
    ) -> Self {
        Self {
            dat,
            lng,
            gap,
            game,
            numbers,
            used: BTreeSet::new(),
        }
    }

    /// The names of a kind's entries, by number; each gets its key.
    fn register(
        &mut self,
        table: &'static str,
        entry: &str,
        string: usize,
        numbers: impl Iterator<Item = usize>,
    ) -> Result<BTreeMap<usize, String>, String> {
        let mut names = BTreeMap::new();
        for number in numbers {
            let name = self.dat.name(&format!("{entry}{number}"), string)?;
            self.numbers
                .add(table, number, format!("{ID}:{}", key_of(&name)))?;
            names.insert(number, name);
        }
        Ok(names)
    }

    /// The key of `number` as this pack refers to it.
    fn at(&self, table: &str, number: i32) -> Result<String, String> {
        self.numbers.reference(table, number, ID)
    }

    /// The gap-fill file's abilities or effects of `name`, as pack text.
    fn given(&mut self, table: &'static str, name: &str) -> Vec<String> {
        let entries = match table {
            "creature" => &self.gap.creature_abilities,
            _ => &self.gap.artifact_effects,
        };
        let found = entries.iter().find(|e| e.names.iter().any(|n| n == name));
        found.map_or_else(Vec::new, |e| {
            self.used.insert((table, name.to_owned()));
            specs(&e.abilities)
        })
    }

    /// The comment lines naming what the engine cannot express of `name` yet, by stub:
    // stub: HTA-STUB-1 the creatures' own abilities
    // stub: HTA-STUB-2 the Cannon's shots at walls
    // stub: HTA-STUB-3 Interference, Runes and Freezing
    // stub: HTA-STUB-4 the artifacts' own effects
    // stub: HTA-STUB-5 Frederick's specialty
    fn unbuilt(&mut self, table: &'static str, name: &str) -> String {
        let mut out = String::new();
        for u in &self.gap.unbuilt {
            if u.table == table && u.names.iter().any(|n| n == name) {
                let _ = writeln!(out, "# not built yet ({}): {}", u.stub, u.what);
                self.used.insert((table, name.to_owned()));
            }
        }
        out
    }

    /// The new content as one text of core and battle fields ([`crate::split::split`] parts them).
    ///
    /// # Errors
    /// A record or table not as expected, a reference to a number without content, or a gap-fill
    /// name that no entry has.
    pub fn write(mut self) -> Result<(String, Numbers), String> {
        let range = |(first, count): Block| first..first + count;
        let creatures = self.register("creature", "monst", 3, range(CREATURES))?;
        let skills = self.register("secondary_skill", "secskill", 1, range(SKILLS))?;
        let spells = self.register("spell", "spell0", 1, range(SPELLS))?;
        let classes = self.register("hero_class", "class", 1, range(CLASSES))?;
        let heroes = self.register("hero", "hero", 6, range(HEROES))?;
        let artifacts = self.register("artifact", "art", 1, ARTIFACTS.iter().cloned().flatten())?;
        let mut out = String::new();
        for (number, name) in &creatures {
            self.creature(&mut out, *number, name)?;
        }
        for (number, name) in &skills {
            let (key, unbuilt) = (key_of(name), self.unbuilt("secondary_skill", name));
            let _ = write!(
                out,
                "\n[[secondary_skill]]\nid = \"{key}\"  # original id {number}\n{unbuilt}name = {}\n",
                quote(name)
            );
        }
        for (number, name) in &spells {
            self.spell(&mut out, *number, name)?;
        }
        self.classes(&mut out, &classes)?;
        for (number, name) in &heroes {
            self.hero(&mut out, *number, name)?;
        }
        let parts = self.combinations()?;
        for (number, name) in &artifacts {
            self.artifact(&mut out, *number, name, &parts)?;
        }
        self.gap.check_used(&self.used)?;
        Ok((out, self.numbers))
    }

    /// A creature from its 116-byte record (§5: town, level, two names, the flag word, three texts,
    /// then `CRTRAITS.TXT`'s columns) and its trailing numbers, whose last is its upgrade.
    fn creature(&mut self, out: &mut String, number: usize, name: &str) -> Result<(), String> {
        let entry = format!("monst{number}");
        let what = format!("creature {number} `{name}`");
        let r = self.dat.record::<29>(&entry)?;
        let [_, _, _, upgrade] = self.dat.ints::<4>(&entry)?;
        let small = |i: usize| fit::<u16>(r[i], &what);
        let mut bits = u32::from_le_bytes(r[4].to_le_bytes());
        if bits & WAR_MACHINE_BIT != 0 {
            bits &= !CATAPULT_BIT;
        }
        let flags: Vec<String> = flags(bits)
            .map_err(|e| format!("{what}: {e}"))?
            .iter()
            .map(|f| quoted(f))
            .collect();
        let level = if r[1] < 0 {
            1
        } else {
            fit::<u8>(r[1] + 1, &what)?
        };
        let mut cost = Vec::new();
        for (resource, amount) in (0..).zip(&r[8..8 + RESOURCE_COUNT]) {
            if *amount != 0 {
                let key = quoted(&self.at("resource", resource)?);
                cost.push(format!("{key} = {}", fit::<u32>(*amount, &what)?));
            }
        }
        let _ = write!(
            out,
            "\n[[creature]]\nid = \"{}\"  # original id {number}\n{}name = {}\nplural = {}\n",
            key_of(name),
            self.unbuilt("creature", name),
            quote(name),
            quote(&self.dat.name(&entry, 4)?)
        );
        if r[0] >= 0 {
            let _ = writeln!(out, "faction = {}", quoted(&self.at("faction", r[0])?));
        }
        let _ = writeln!(out, "level = {level}");
        let _ = writeln!(out, "attack = {}\ndefense = {}", small(21)?, small(22)?);
        let _ = writeln!(out, "damage = [{}, {}]", small(23)?, small(24)?);
        let _ = writeln!(out, "hit_points = {}\nspeed = {}", small(19)?, small(20)?);
        let _ = writeln!(out, "shots = {}\ncasts = {}", small(25)?, small(26)?);
        let _ = writeln!(out, "cost = {{ {} }}", cost.join(", "));
        let _ = writeln!(
            out,
            "growth = {}\nhorde_growth = {}",
            small(17)?,
            small(18)?
        );
        let _ = writeln!(
            out,
            "fight_value = {}\nai_value = {}",
            small(15)?,
            small(16)?
        );
        let _ = writeln!(out, "adventure_count = [{}, {}]", small(27)?, small(28)?);
        let _ = writeln!(out, "flags = [{}]", flags.join(", "));
        let abilities = self.given("creature", name);
        if !abilities.is_empty() {
            let _ = writeln!(out, "abilities = [{}]", abilities.join(", "));
        }
        if upgrade >= 0 {
            let _ = writeln!(
                out,
                "upgrades = [{}]",
                quoted(&self.at("creature", upgrade)?)
            );
        }
        Ok(())
    }

    /// A creature's spell from its numbers (`spell081`: the target's polarity, the animation, the
    /// level, the cost by mastery, the power's factor, the effect by mastery, the AI value).
    fn spell(&mut self, out: &mut String, number: usize, name: &str) -> Result<(), String> {
        let entry = format!("spell0{number}");
        let rows = self.dat.rows(&entry, 8)?;
        let [polarity, _, level, cost, power, effect, _] = rows.as_slice() else {
            return Err(format!(
                "spell {number} `{name}`: {} numbers' rows",
                rows.len()
            ));
        };
        let polarity = match polarity.as_slice() {
            [-1] => "negative",
            [0] => "neutral",
            [1] => "positive",
            _ => return Err(format!("spell {number} `{name}`: polarity {polarity:?}")),
        };
        let _ = write!(
            out,
            "\n[[spell]]\nid = \"{}\"  # original id {number}\n{}name = {}\ncategory = \"ability\"\n\
             level = {}\ncost = {cost:?}\npower = {}\neffect = {effect:?}\npolarity = \"{polarity}\"\n",
            key_of(name),
            self.unbuilt("spell", name),
            quote(name),
            level[0],
            power[0]
        );
        Ok(())
    }

    /// The hero classes: the town from the 64-byte record, everything else from HotA's
    /// `HCTRAITS.TXT` (the class's row by number: aggression, the primary skills, their gains up to
    /// level 9 and from 10 on, a weight per secondary skill, then the Taverns', which are the town
    /// part's). HotA offers Wisdom and a school on the magic classes' short intervals (`dll`
    /// 0x10129C90: classes 17, 19, 21 and 23 beside the game's).
    fn classes(
        &mut self,
        out: &mut String,
        classes: &BTreeMap<usize, String>,
    ) -> Result<(), String> {
        let table = self.lng.table("HCTRAITS.TXT")?;
        let skills = self.numbers.list("secondary_skill").len();
        let offers = &self.game.heroes.offer_intervals;
        for (number, name) in classes {
            let what = format!("hero class {number} `{name}`");
            // Two header rows, whose quoted cell is one record.
            let row = table
                .records
                .get(2 + number)
                .filter(|r| r[0].trim() == name)
                .ok_or_else(|| format!("{what}: not in its row of HCTRAITS.TXT"))?;
            let four = |first: usize| -> Result<String, String> {
                let cells = (first..first + 4)
                    .map(|c| self::number::<u8>(row, c, &what).map(|n| n.to_string()))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(format!("[{}]", cells.join(", ")))
            };
            let mut weights = Vec::new();
            for skill in 0..skills {
                let weight: u8 = self::number(row, 14 + skill, &what)?;
                if weight != 0 {
                    let key = self.at("secondary_skill", fit_index(skill)?)?;
                    weights.push(format!("{} = {weight}", quoted(&key)));
                }
            }
            let [town, ..] = self.dat.record::<16>(&format!("class{number}"))?;
            let [wisdom, school] = if self.gap.magic_classes.names.contains(name) {
                offers.short
            } else {
                offers.long
            };
            let _ = write!(
                out,
                "\n[[hero_class]]\nid = \"{}\"  # original id {number}\nname = {}\nfaction = {}\n\
                 primary = {}\nprimary_gain = [{}, {}]\nskill_weights = {{ {} }}\n\
                 offer_intervals = [{wisdom}, {school}]\n",
                key_of(name),
                quote(name),
                quoted(&self.at("faction", town)?),
                four(2)?,
                four(6)?,
                four(10)?,
                weights.join(", ")
            );
            self.used.insert(("hero_class", name.clone()));
        }
        Ok(())
    }

    /// A hero from its 92-byte record (§7.1) with the army's counts `HOTRAITS.TXT` holds for the
    /// game's heroes (+0x44, three pairs), its specialty from the trailing numbers (§7.2's record
    /// behind the picture's number).
    fn hero(&mut self, out: &mut String, number: usize, name: &str) -> Result<(), String> {
        let entry = format!("hero{number}");
        let what = format!("hero {number} `{name}`");
        let r = self.dat.record::<23>(&entry)?;
        let _ = write!(
            out,
            "\n[[hero]]\nid = \"{}\"  # original id {number}\n{}name = {}\nclass = {}\n",
            key_of(name),
            self.unbuilt("hero", name),
            quote(name),
            quoted(&self.at("hero_class", r[2])?)
        );
        let mut skills = Vec::new();
        for [skill, level] in [[r[3], r[4]], [r[5], r[6]]] {
            if skill >= 0 {
                let key = quoted(&self.at("secondary_skill", skill)?);
                skills.push(format!("{{ skill = {key}, level = {level} }}"));
            }
        }
        let _ = writeln!(out, "skills = [{}]", skills.join(", "));
        if r[7].to_le_bytes()[0] != 0 {
            let _ = writeln!(out, "spell_book = true");
        }
        if r[8] >= 0 {
            let _ = writeln!(out, "spells = [{}]", quoted(&self.at("spell", r[8])?));
        }
        let (mut army, mut machines) = (Vec::new(), Vec::new());
        for (creature, counts) in r[9..12].iter().zip(r[17..23].chunks_exact(2)) {
            let key = quoted(&self.at("creature", *creature)?);
            if WAR_MACHINES.contains(creature) {
                if *counts != [1, 1] {
                    return Err(format!("{what}: a war machine with count {counts:?}"));
                }
                machines.push(key);
            } else {
                army.push(format!("{{ creature = {key}, count = {counts:?} }}"));
            }
        }
        let _ = writeln!(out, "army = [{}]", army.join(", "));
        if !machines.is_empty() {
            let _ = writeln!(out, "war_machines = [{}]", machines.join(", "));
        }
        let specialty = self.specialty(&entry, &what)?;
        if !specialty.is_empty() {
            let _ = writeln!(out, "specialty = [{specialty}]");
        }
        Ok(())
    }

    /// A hero's specialty as the game's of its kind (HER-BAT-009 to -012, GAM-RES-004): 0 a skill,
    /// 1 a creature, 2 a resource, 3 a spell, 6 an upgrade. Kind 8 is HotA's own (HTA-STUB-5).
    fn specialty(&self, entry: &str, what: &str) -> Result<String, String> {
        let [_, kind, id, _, _, _, from, to] = self.dat.ints::<8>(entry)?;
        let heroes = &self.game.heroes;
        Ok(match kind {
            0 => {
                let skill = quoted(&self.at("secondary_skill", id)?);
                inline(
                    "skill_specialty",
                    &[
                        ("skill", skill),
                        ("bp_per_level", SKILL_SPECIALTY_BP.to_string()),
                    ],
                )
            }
            1 => {
                let spec = &heroes.creature_specialty;
                let creature = self.at("creature", id)?;
                let speed = if WAR_MACHINES.contains(&id) {
                    spec.war_machine_speed
                } else {
                    spec.speed
                };
                inline(
                    "creature_specialty",
                    &[
                        ("creature", quoted(&creature)),
                        ("bp_per_step", spec.bp_per_step.to_string()),
                        ("speed", speed.to_string()),
                    ],
                )
            }
            2 => {
                // Gold is the last of the seven.
                let amount = if usize::try_from(id) == Ok(RESOURCE_COUNT - 1) {
                    heroes.resource_specialty.gold
                } else {
                    heroes.resource_specialty.amount
                };
                inline(
                    "daily_resource",
                    &[
                        ("resource", quoted(&self.at("resource", id)?)),
                        ("amount", amount.to_string()),
                    ],
                )
            }
            3 => inline(
                "spell_specialty",
                &[
                    ("spell", quoted(&self.at("spell", id)?)),
                    (
                        "bp_per_level",
                        heroes.spell_specialty.bp_per_level.to_string(),
                    ),
                ],
            ),
            6 => {
                let creatures = [id, from]
                    .map(|c| self.at("creature", c).map(|k| quoted(&k)))
                    .into_iter()
                    .collect::<Result<Vec<_>, _>>()?;
                inline(
                    "creature_upgrade",
                    &[
                        ("from", format!("[{}]", creatures.join(", "))),
                        ("to", quoted(&self.at("creature", to)?)),
                    ],
                )
            }
            8 => String::new(),
            _ => return Err(format!("{what}: specialty kind {kind}")),
        })
    }

    /// The combinations of `artsinfo0`: the artifact and its parts, by number.
    fn combinations(&self) -> Result<BTreeMap<usize, Vec<i32>>, String> {
        self.dat
            .rows("artsinfo0", 8)?
            .into_iter()
            .map(|row| match row.as_slice() {
                [_, artifact, count, parts @ ..] if usize::try_from(*count) == Ok(parts.len()) => {
                    Ok((fit(*artifact, "a combination")?, parts.to_vec()))
                }
                _ => Err(format!("artsinfo0: combination {row:?}")),
            })
            .collect()
    }

    /// An artifact from its numbers (cost, slot, class, banned by default, spells given, then the
    /// four primary skills), its other effects from the gap-fill file.
    fn artifact(
        &mut self,
        out: &mut String,
        number: usize,
        name: &str,
        combinations: &BTreeMap<usize, Vec<i32>>,
    ) -> Result<(), String> {
        let what = format!("artifact {number} `{name}`");
        let rows = self.dat.rows(&format!("art{number}"), 8)?;
        let values: Vec<i32> = rows.iter().map(|r| r[0]).collect();
        let [cost, slot, class, banned, spells, primary @ ..] = values.as_slice() else {
            return Err(format!("{what}: {} numbers", values.len()));
        };
        let slot = usize::try_from(*slot).ok().and_then(|s| SLOTS.get(s));
        let slot = slot
            .filter(|s| SLOT_KINDS.iter().any(|(_, kind, _)| kind == *s))
            .ok_or_else(|| format!("{what}: its slot"))?;
        let class = ARTIFACT_CLASSES
            .iter()
            .find(|(bit, _)| bit == class)
            .map(|(_, name)| *name)
            .ok_or_else(|| format!("{what}: its class"))?;
        if [*banned, *spells] != [0, 0] || primary.len() != 4 {
            return Err(format!("{what}: numbers not seen before, {values:?}"));
        }
        let _ = write!(
            out,
            "\n[[artifact]]\nid = \"{}\"  # original id {number}\n{}name = {}\nclass = \"{class}\"\n",
            key_of(name),
            self.unbuilt("artifact", name),
            quote(name)
        );
        if *cost != 0 {
            let _ = writeln!(out, "cost = {{ \"base:gold\" = {cost} }}");
        }
        let _ = writeln!(out, "slot = \"base:{slot}\"");
        if slot.starts_with("war_machine") {
            let machine = self.at("creature", fit_index(CREATURES.0)?)?;
            let _ = writeln!(out, "war_machine = {}", quoted(&machine));
        }
        let mut effects = Vec::new();
        let skills = ["attack", "defense", "power", "knowledge"];
        let given: Vec<(&str, String)> = skills
            .into_iter()
            .zip(primary)
            .filter(|(_, v)| **v != 0)
            .map(|(k, v)| (k, v.to_string()))
            .collect();
        if !given.is_empty() {
            effects.push(inline("primary_skills", &given));
        }
        effects.extend(self.given("artifact", name));
        if !effects.is_empty() {
            let _ = writeln!(out, "effects = [{}]", effects.join(", "));
        }
        if let Some(parts) = combinations.get(&number) {
            let parts = parts
                .iter()
                .map(|p| self.at("artifact", *p).map(|k| quoted(&k)))
                .collect::<Result<Vec<_>, _>>()?;
            let _ = writeln!(out, "parts = [{}]", parts.join(", "));
        }
        Ok(())
    }
}

/// An index as a record's number.
fn fit_index(index: usize) -> Result<i32, String> {
    i32::try_from(index).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests;
