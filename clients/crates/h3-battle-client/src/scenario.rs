//! A scenario file to a record (E17 M1 T7; ADR-0020 point 8): the battle a scenario file sets up,
//! as `h3 run` reads it (its packs compiled with its profile, obstacles generated from the seed
//! when it asks), hosted by `h3-protocol`'s session in-process, and the record of a spectator who
//! joined it: the manifest and the snapshot at the battle's start. An adapter: it reads files.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use h3_battle::{BattleSetup, BattleSide, BattleState, NoopSink, Viewer};
use h3_content::{
    CompiledHeroEffect, HeroEffect, OptionValue, RulesetSetup, SpellCategory, SpellId,
};
use h3_content_battle::BattleRuleset;
use h3_contracts::{
    BattleEffect, BattleHero, EagleEye, EffectSource, FortLevel, MachineControl, Siege,
};
use h3_kernel::{Rng, StreamId};
use h3_pack_battle::ScenarioDef;
use h3_protocol::session::{ConnId, GameConfig, SeatKind, Session};
use h3_protocol::wire::{self, ClientMessage, Command, Manifest, Observation, Seat, ServerMessage};
use h3_protocol::{codec, map};
use h3_render::Bugs;
use h3_towns::{BuildingId, TownRuleset};
use h3_view::mouse::aim::Aim;

/// The game's id in the in-process session.
pub(crate) const GAME: u32 = 1;

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The texts of the packs `ids`: `<packs>/<id>/core.toml` and, where they exist, `options.toml`
/// and the context's file `part` (`battle.toml`, `towns.toml`; empty where they do not), as
/// `h3_files::load_ruleset_setup` reads them.
fn pack_texts(packs: &Path, ids: &[String], part: &str) -> Result<Vec<[String; 3]>, String> {
    let mut texts = Vec::new();
    for id in ids {
        if id.is_empty() || id.contains(['/', '\\', '.', ':']) {
            return Err(format!("invalid pack id `{id}`"));
        }
        let dir = packs.join(id);
        let optional = |name: &str| {
            let file = dir.join(name);
            if file.is_file() {
                read(&file)
            } else {
                Ok(String::new())
            }
        };
        texts.push([
            read(&dir.join("core.toml"))?,
            optional("options.toml")?,
            optional(part)?,
        ]);
    }
    Ok(texts)
}

/// `texts` as the packs' compiles take them.
fn borrowed(texts: &[[String; 3]]) -> Vec<[&str; 3]> {
    texts
        .iter()
        .map(|pack| pack.each_ref().map(String::as_str))
        .collect()
}

/// The town part the packs `ids` (read from `packs`) compile to with `setup` (E17 M6 T3c3): the
/// town records whose building indices the wire names (`Siege.bonuses`, a hero's
/// `Source::Building`: `h3_towns::BuildingId`), so that the client knows a building by its key and
/// the original's map by its map editor slot.
fn town_part(packs: &Path, ids: &[String], setup: &RulesetSetup) -> Result<TownRuleset, String> {
    let texts = pack_texts(packs, ids, "towns.toml")?;
    h3_pack_towns::compile_setup(&borrowed(&texts), setup)
        .map_err(|e| format!("{}: {e}", packs.display()))
}

/// The battle part the packs `ids` (read from `packs`) compile to with `setup`.
fn battle_part(
    packs: &Path,
    ids: &[String],
    setup: &RulesetSetup,
) -> Result<BattleRuleset, String> {
    let texts = pack_texts(packs, ids, "battle.toml")?;
    h3_pack_battle::compile_setup(&borrowed(&texts), setup)
        .map_err(|e| format!("{}: {e}", packs.display()))
}

/// The packs' ids and the ruleset setup `manifest` names (E16 M7 T4, ADR-0031 point 6;
/// `docs/06-security.md`, "One ruleset, the server's"): its packs' load order as the ranking and
/// the game options off their defaults.
fn setup_of(manifest: &Manifest) -> (Vec<String>, RulesetSetup) {
    let ids: Vec<String> = manifest.packs.iter().map(|p| p.id.clone()).collect();
    let options = manifest.options.iter().map(|o| {
        let value = match &o.value {
            wire::OptionValue::Bool(on) => OptionValue::Bool(*on),
            wire::OptionValue::Choice(name) => OptionValue::Choice(name.clone()),
            wire::OptionValue::Int(v) => OptionValue::Int(i64::from(*v)),
        };
        (o.key.clone(), value)
    });
    let setup = RulesetSetup::new(manifest.profile.as_str())
        .with_ranking(&ids)
        .with_options(options);
    (ids, setup)
}

/// The town part a record's `manifest` names, its packs read from `packs` (E17 M6 T3c3).
pub fn towns(packs: &Path, manifest: &Manifest) -> Result<TownRuleset, String> {
    let (ids, setup) = setup_of(manifest);
    town_part(packs, &ids, &setup)
}

/// The ruleset a record's `manifest` names, its packs read from `packs` (E17 M3 T7b-2a: what a
/// spell's effect is).
pub fn ruleset(packs: &Path, manifest: &Manifest) -> Result<BattleRuleset, String> {
    let (ids, setup) = setup_of(manifest);
    battle_part(packs, &ids, &setup)
}

/// The battle `scenario` sets up with `seed`, its packs read from `packs`: the ruleset its packs
/// compile to with its profile, and the setup (obstacles generated from the seed when it asks).
pub fn battle(
    scenario: &Path,
    packs: &Path,
    seed: u64,
) -> Result<(BattleRuleset, BattleSetup), String> {
    let def = definition(scenario)?;
    let ruleset = compiled(&def, packs)?;
    let setup = set_up(&def, &ruleset, seed).map_err(|e| format!("{}: {e}", scenario.display()))?;
    Ok((ruleset, setup))
}

/// The scenario file's definition.
pub fn definition(scenario: &Path) -> Result<ScenarioDef, String> {
    h3_pack_battle::parse_scenario(&read(scenario)?)
        .map_err(|e| format!("{}: {e}", scenario.display()))
}

/// The ruleset `def`'s packs (read from `packs`) compile to with its setup (its profile, ranking
/// and game options).
pub fn compiled(def: &ScenarioDef, packs: &Path) -> Result<BattleRuleset, String> {
    battle_part(packs, &def.packs, &def.ruleset_setup())
}

/// The setup `def` resolves to in `ruleset` with `seed` (its obstacles generated from the seed
/// when it asks).
pub fn set_up(
    def: &ScenarioDef,
    ruleset: &BattleRuleset,
    seed: u64,
) -> Result<BattleSetup, String> {
    let mut setup = def.resolve(ruleset).map_err(|e| e.to_string())?;
    if def.random_obstacles {
        // For the terrain and the special battlefield, as `h3 run` (E17 M3 T2).
        let mut rng = Rng::for_stream(seed, StreamId::OBSTACLES);
        setup.obstacles = h3_battle::generate_setup_obstacles(ruleset, &setup, &mut rng);
    }
    Ok(setup)
}

/// What the original's map needs of a scenario's battle (E17 M2 T1, `situation`): its terrain's
/// key, its special battlefield's (M3 T2), each side's stacks (slot, the creature's singular
/// name, count) and formation, its hero (M3 T3a) and its war machines (M3 T3b).
#[derive(Debug, PartialEq, Eq)]
pub struct Sides {
    pub terrain: Option<String>,
    /// The special battlefield's key (E17 M3 T2).
    pub battlefield: Option<String>,
    pub stacks: [Vec<(u8, String, u32)>; 2],
    pub tight: [bool; 2],
    pub heroes: [Option<SideHero>; 2],
    /// Whether each side's player is human (the scenario's `human`; E17 M3 T6a).
    pub human: [bool; 2],
    /// Each side's war machines as its hero's artifacts (E17 M3 T3b): the worn slot (13 to 16,
    /// `ArtSlots.txt`'s order) and the artifact's number, which is the original's when the packs
    /// come in their order (base first: the Ballista 4, the Ammo Cart 5, the First Aid Tent 6).
    pub machines: [Vec<(usize, u16)>; 2],
    /// The town the battle is fought at (E17 M4 T1b).
    pub siege: Option<SiegeTown>,
    /// What each side's hero would lose by a retreat (E17 M6 T5b2a, the scenario's
    /// `[scenario.attacker_retreat]`: the retreat test's facts): its experience and a Tavern
    /// town for the original's map.
    pub retreat: [h3_contracts::RetreatFacts; 2],
}

/// A siege's town for the original's map (E17 M4 T1b, M6 T3c3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiegeTown {
    /// Its town type: the faction's index in the ruleset, the original's when the packs come in
    /// their order.
    pub town: usize,
    /// Its fort level: 1 Fort, 2 Citadel, 3 Castle; 0 none.
    pub fort: u8,
    /// The map's bits of the other buildings the battle shows (M6 T3c3), sorted: each building of
    /// the siege's `bonuses` and a hero's Grail building of the town's faction (a morale or luck
    /// effect from `Building`: the defender's owner's, whose one town is the siege's), each by its
    /// town record's map editor slot (`docs/formats/h3m.md`, "Town buildings").
    pub built: Vec<u8>,
}

/// A side's hero for the original's map (E17 M3 T3a): its hero type's and class's numbers in
/// the ruleset, which are the original's when its packs come in their order (base, ab, sod, as
/// `harvest` keys the heroes; `situation` checks the name against `hotraits.txt`), its name, its
/// attack, defense, power and knowledge, its spell book (M3 T7a-2a) and the secondary skills
/// behind its battle effects (M3 T7b-2b-2a: [`effect_skills`], each the skill's number and
/// level).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideHero {
    pub hero_type: usize,
    pub class: usize,
    pub name: String,
    pub primary: [u8; 4],
    pub book: Option<Book>,
    pub skills: Vec<(u8, u8)>,
    /// The artifacts behind its Eagle Eye's chance (E17 M6 T5c, [`eagle_eye_parts`]): each its
    /// worn position (a misc one, 9 to 12, `ArtSlots.txt`'s order) and its number, the original's
    /// when the packs come in their order.
    pub worn: Vec<(usize, u16)>,
}

/// A hero's spell book for the original's map (E17 M3 T7a-2a): the book's artifact number
/// (the original's when the packs come in their order, base first: 0), worn in the map's slot
/// 17, and its spells' names (the core ruleset's; `situation` numbers them by `sptraits.txt`:
/// the SoD pack adds 57, Titan's Lightning Bolt, after the base pack's others, so a handle is
/// the original's number only below 57). The original's hero
/// starts the map with 10 spell points per knowledge (no Intelligence), so `sides` refuses a
/// scenario whose hero's `mana` differs. `skills` (E17 M3 T7a-2b): the school skills that give
/// the hero the scenario's masteries in the original ([`school_skills`]), each the skill's
/// number and level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    pub artifact: u16,
    pub spells: Vec<String>,
    pub skills: Vec<(u8, u8)>,
}

/// The school skills behind a hero's masteries on the original's map (E17 M3 T7a-2b,
/// *provisional*): the original takes a spell's mastery from the hero's best skill among the
/// spell's schools (HER-SPL-003), so each school gets the level the scenario's `masteries` ask of
/// it, the spells of one school first (a spell of several raises its first school only when none
/// of them gives it yet). Checked against every mastery named and every spell of the book (none
/// named: none given). The skill of school `<pack>:<name>` is `<pack>:<name>_magic`, its number
/// the ruleset's, which is the original's (`sstraits.txt`'s order). `masteries` and `book` by the
/// spells' indices; the skills' numbers and levels, by number.
pub fn school_skills(
    ruleset: &BattleRuleset,
    masteries: &[(usize, u8)],
    book: &[usize],
) -> Result<Vec<(u8, u8)>, String> {
    let core = &**ruleset;
    let schools = |spell: usize| -> Vec<usize> {
        core.spells()
            .get(spell)
            .map_or_else(Vec::new, |s| s.schools.iter().map(|l| l.index()).collect())
    };
    let best = |levels: &BTreeMap<usize, u8>, spell: usize| {
        schools(spell)
            .iter()
            .map(|l| levels.get(l).copied().unwrap_or(0))
            .max()
            .unwrap_or(0)
    };
    let mut asked = masteries.to_vec();
    asked.sort_by_key(|&(spell, _)| (schools(spell).len(), spell));
    let mut levels = BTreeMap::new();
    for &(spell, level) in &asked {
        if let Some(&first) = schools(spell)
            .first()
            .filter(|_| best(&levels, spell) < level)
        {
            levels.insert(first, level);
        }
    }
    for spell in masteries
        .iter()
        .map(|&(s, _)| s)
        .chain(book.iter().copied())
    {
        let wanted = masteries
            .iter()
            .find(|&&(s, _)| s == spell)
            .map_or(0, |&(_, l)| l);
        if best(&levels, spell) != wanted {
            let name = core.spells().get(spell).map_or("?", |s| s.name.as_str());
            return Err(format!(
                "{name}: mastery {wanted}, but the school skills give {}",
                best(&levels, spell)
            ));
        }
    }
    levels
        .into_iter()
        .map(|(school, level)| {
            let key = core
                .spell_schools()
                .get(school)
                .map_or("", |s| s.key.as_str());
            let skill = format!("{key}_magic");
            let id = core
                .skill_by_key(&skill)
                .ok_or_else(|| format!("no skill `{skill}` for school `{key}`"))?;
            let number = u8::try_from(id.index()).map_err(|_| format!("{skill}: number"))?;
            Ok((number, level))
        })
        .collect()
}

/// The secondary skills behind a hero's battle effects on the original's map (E17 M3 T7b-2b-2a,
/// *provisional*; the scenario's `effects`, a derived hero's morale and luck): for each effect the
/// skill and level whose effects are that effect alone (the packs' Leadership for a morale change
/// of 1 to 3 to the own stacks, Luck for a luck change), the skill's number the ruleset's, which
/// is the original's (`sstraits.txt`'s order). An effect no skill level gives alone, or two of one
/// skill, the map cannot give the hero: an error. A morale or luck change from a town building (a
/// Grail's) is the siege town's on the map, not a skill's (E17 M6 T3c3, [`SiegeTown`]): only a
/// siege's defender has one there, `map_town` refuses the others (E17 M6 T7b). By number.
pub fn effect_skills(
    ruleset: &BattleRuleset,
    effects: &[BattleEffect],
) -> Result<Vec<(u8, u8)>, String> {
    let core = &**ruleset;
    let mut skills: Vec<(u8, u8)> = Vec::new();
    for effect in effects {
        let wanted: CompiledHeroEffect = match *effect {
            BattleEffect::Morale {
                source: EffectSource::Building { .. },
                ..
            }
            | BattleEffect::Luck {
                source: EffectSource::Building { .. },
                ..
            } => continue,
            BattleEffect::Morale {
                amount, affects, ..
            } => HeroEffect::Morale { amount, affects },
            BattleEffect::Luck {
                amount, affects, ..
            } => HeroEffect::Luck { amount, affects },
            ref other => {
                return Err(format!(
                    "{other:?}: no skill gives it on the original's map"
                ));
            }
        };
        let (number, level) = core
            .skills()
            .iter()
            .enumerate()
            .find_map(|(i, skill)| {
                (1..=3)
                    .find(|&l| skill.effects(l) == [wanted.clone()])
                    .map(|l| (i, l))
            })
            .ok_or_else(|| format!("{effect:?}: no skill level gives it alone"))?;
        let number = u8::try_from(number).map_err(|_| format!("skill number {number}"))?;
        if skills.iter().any(|&(n, _)| n == number) {
            return Err(format!("{effect:?}: a second effect of skill {number}"));
        }
        skills.push((number, level));
    }
    skills.sort_unstable();
    Ok(skills)
}

/// The [`Sides`] of the battle `scenario` sets up, its packs read from `packs`.
pub fn sides(scenario: &Path, packs: &Path) -> Result<Sides, String> {
    let def = definition(scenario)?;
    let ruleset = compiled(&def, packs)?;
    let setup = set_up(&def, &ruleset, 1).map_err(|e| format!("{}: {e}", scenario.display()))?;
    let towns = town_part(packs, &def.packs, &def.ruleset_setup())?;
    let terrain = setup
        .terrain
        .and_then(|t| ruleset.terrains().get(t.index()))
        .map(|t| t.key.as_str().to_owned());
    let stacks = [&setup.attacker, &setup.defender].map(|army| {
        army.stacks
            .iter()
            .map(|s| {
                // The core ruleset's creature (its name), not the battle's (its numbers).
                let name = (*ruleset).creature(s.creature).map(|c| c.name.clone());
                (s.slot, name.unwrap_or_default(), s.count)
            })
            .collect()
    });
    let tight = h3_pack_battle::tight_sides(setup.formations);
    // The spell book's artifact (E17 M3 T7a-2a): the one worn in the `spell_book` slot.
    let book_artifact = || -> Result<u16, String> {
        let id = ruleset
            .artifacts()
            .iter()
            .position(|a| {
                a.slot
                    .and_then(|s| ruleset.artifact_slot(s))
                    .is_some_and(|s| s.key.as_str().rsplit(':').next() == Some("spell_book"))
            })
            .ok_or("no artifact is worn in the `spell_book` slot")?;
        u16::try_from(id).map_err(|_| format!("the spell book: number {id}"))
    };
    let hero = |side: usize| -> Result<Option<SideHero>, String> {
        let Some(h) = &setup.heroes[side] else {
            return Ok(None);
        };
        let Some(t) = (*ruleset).hero_type(h.hero_type) else {
            return Ok(None);
        };
        let book = match &h.magic.spell_book {
            None => None,
            Some(spells) => {
                let mana = 10 * u16::from(h.knowledge);
                if h.magic.mana != mana {
                    return Err(format!(
                        "{}: mana {}, but the original's hero starts with {mana} (10 per knowledge)",
                        t.name, h.magic.mana
                    ));
                }
                let indices: Vec<usize> = spells.iter().map(|s| s.index()).collect();
                // The core ruleset's spell (its name), as the stacks' creatures.
                let spells = spells
                    .iter()
                    .map(|&s| {
                        (*ruleset)
                            .spell(s)
                            .map_or(String::new(), |s| s.name.clone())
                    })
                    .collect();
                let masteries: Vec<(usize, u8)> = h
                    .magic
                    .masteries
                    .iter()
                    .map(|&(s, l)| (s.index(), l))
                    .collect();
                Some(Book {
                    artifact: book_artifact()?,
                    spells,
                    skills: school_skills(&ruleset, &masteries, &indices)?,
                })
            }
        };
        let mut skills =
            effect_skills(&ruleset, &h.effects).map_err(|e| format!("{}: {e}", t.name))?;
        skills.extend(machine_skills(&ruleset, &h.war_machines)?);
        skills.extend(tactics_skill(&ruleset, h.tactics)?);
        let known = h.magic.spell_book.as_deref().unwrap_or_default();
        let (eagle, worn) = eagle_eye_parts(&ruleset, h.magic.eagle_eye.as_ref(), known)
            .map_err(|e| format!("{}: {e}", t.name))?;
        skills.extend(eagle);
        skills.sort_unstable();
        Ok(Some(SideHero {
            hero_type: h.hero_type.index(),
            class: t.class.index(),
            name: t.name.clone(),
            primary: [h.attack, h.defense, h.power, h.knowledge],
            book,
            skills,
            worn,
        }))
    };
    let heroes = [hero(0)?, hero(1)?];
    // Each war machine's artifact (E17 M3 T3b): the one that places the machine, worn in its
    // `war_machine_<n>` slot, the map's slot 12 + n.
    let artifact = |machine| -> Result<(usize, u16), String> {
        let (id, artifact) = ruleset
            .artifacts()
            .iter()
            .enumerate()
            .find(|(_, a)| a.war_machine == Some(machine))
            .ok_or("a war machine no artifact places")?;
        let slot = artifact
            .slot
            .and_then(|s| ruleset.artifact_slot(s))
            .map_or("", |s| s.key.as_str());
        let n: usize = slot
            .rsplit("war_machine_")
            .next()
            .and_then(|n| n.parse().ok())
            .filter(|n| (1..=4).contains(n))
            .ok_or_else(|| format!("{}: slot `{slot}` is no war machine's", artifact.key))?;
        let id = u16::try_from(id).map_err(|_| format!("{}: number {id}", artifact.key))?;
        Ok((12 + n, id))
    };
    let machines = |side: usize| -> Result<Vec<(usize, u16)>, String> {
        setup.war_machines[side]
            .iter()
            .map(|&m| artifact(m))
            .collect()
    };
    Ok(Sides {
        terrain,
        battlefield: setup.battlefield.as_ref().map(|k| k.as_str().to_owned()),
        stacks,
        tight: ["attacker", "defender"].map(|side| tight.iter().any(|t| t == side)),
        heroes,
        human: setup.human,
        machines: [machines(0)?, machines(1)?],
        siege: map_town(setup.siege.as_ref(), &setup.heroes, &towns)?,
        retreat: setup.retreat,
    })
}

/// The town on the original's map: the siege's ([`siege_town`]), none outside a siege, where a
/// hero's Grail building has no town to stand in: an error (E17 M6 T7b, R3-2), as the attacker's
/// in a siege.
fn map_town(
    siege: Option<&Siege>,
    heroes: &[Option<BattleHero>; 2],
    towns: &TownRuleset,
) -> Result<Option<SiegeTown>, String> {
    if let Some(siege) = siege {
        return siege_town(siege, heroes, towns).map(Some);
    }
    for (side, hero) in heroes.iter().enumerate() {
        let effects = hero.as_ref().map_or(&[][..], |h| h.effects.as_slice());
        let grail = effects.iter().any(|e| {
            matches!(
                e,
                BattleEffect::Morale {
                    source: EffectSource::Building { .. },
                    ..
                } | BattleEffect::Luck {
                    source: EffectSource::Building { .. },
                    ..
                }
            )
        });
        if grail {
            return Err(format!(
                "the {} hero's Grail building has no town on the original's map: it needs a \
                 siege, its defender's town",
                ["attacker's", "defender's"][side]
            ));
        }
    }
    Ok(None)
}

/// The town of the siege `siege` for the original's map (E17 M4 T1b, M6 T3c3; [`SiegeTown`]):
/// its buildings by `towns`' record of its faction. A hero's Grail building of another faction
/// has no town on the map, and the attacker's has none of the siege's (its owner is not the
/// town's): both are errors, as a building without a map editor slot.
fn siege_town(
    siege: &Siege,
    heroes: &[Option<BattleHero>; 2],
    towns: &TownRuleset,
) -> Result<SiegeTown, String> {
    let fort = match siege.fort {
        FortLevel::None => 0,
        FortLevel::Fort => 1,
        FortLevel::Citadel => 2,
        FortLevel::Castle => 3,
    };
    let record = towns
        .town(siege.faction)
        .ok_or_else(|| format!("faction {} has no town record", siege.faction.index()))?;
    let mut indices: Vec<u8> = siege.bonuses.iter().map(|b| b.building).collect();
    for (side, hero) in heroes.iter().enumerate() {
        let effects = hero.as_ref().map_or(&[][..], |h| h.effects.as_slice());
        for effect in effects {
            let (BattleEffect::Morale { source, .. } | BattleEffect::Luck { source, .. }) = effect
            else {
                continue;
            };
            let EffectSource::Building { faction, index } = *source else {
                continue;
            };
            if faction != siege.faction || side == 0 {
                return Err(format!(
                    "the {} hero's Grail building (faction {}, building {index}) has no town on \
                     the original's map: only the defender's of the siege's faction has",
                    ["attacker's", "defender's"][side],
                    faction.index()
                ));
            }
            indices.push(index);
        }
    }
    let mut built = indices
        .into_iter()
        .map(|index| {
            let building = BuildingId::from_index(usize::from(index))
                .and_then(|id| record.building(id))
                .ok_or_else(|| format!("the town record has no building {index}"))?;
            building
                .slot
                .ok_or_else(|| format!("{}: no map editor slot", building.key))
        })
        .collect::<Result<Vec<u8>, String>>()?;
    built.sort_unstable();
    built.dedup();
    Ok(SiegeTown {
        town: siege.faction.index(),
        fort,
        built,
    })
}

/// The skills behind a hero's command of its war machines on the original's map (E17 M4 T1b):
/// Artillery for its Ballista and a town's turrets (BAT-SIE-016), Ballistics for a siege's
/// Catapult (BAT-SIE-011), each at the control's level, its number the ruleset's (the original's,
/// `sstraits.txt`'s order). A siege's situation commands both, so that no war machine acts on its
/// own before the first command: the engine's record opens after such acts (`BattleState::new`
/// drops their events), the original's first frame before them. First Aid has none here.
fn machine_skills(
    ruleset: &BattleRuleset,
    control: &MachineControl,
) -> Result<Vec<(u8, u8)>, String> {
    let wanted = [
        ("artillery", control.ballista.map(|b| b.level)),
        ("ballistics", control.catapult.map(|c| c.level)),
    ];
    if control.tent.is_some() {
        return Err("a commanded First Aid Tent: no skill on the original's map here".into());
    }
    let mut skills = Vec::new();
    for (name, level) in wanted {
        let Some(level) = level else {
            continue;
        };
        skills.push((skill_number(ruleset, name)?, level));
    }
    Ok(skills)
}

/// The skill behind a hero's tactics level on the original's map (E17 M5 T4c2a): Tactics at that
/// level (BAT-TAC-001), none at level 0.
fn tactics_skill(ruleset: &BattleRuleset, level: u8) -> Result<Option<(u8, u8)>, String> {
    if level == 0 {
        return Ok(None);
    }
    Ok(Some((skill_number(ruleset, "tactics")?, level)))
}

/// The skill behind a hero's Eagle Eye on the original's map (its number and level), and the
/// artifacts worn for its chance (each a worn position and the artifact's number)
/// ([`eagle_eye_parts`]).
pub type EagleEyeParts = (Option<(u8, u8)>, Vec<(usize, u16)>);

/// The map's worn positions of the misc artifacts (`ArtSlots.txt`'s order: misc 1 to 4; the fifth,
/// SoD's 18, left out).
const MISC_POSITIONS: [usize; 4] = [9, 10, 11, 12];

/// The skill and the artifacts behind a hero's Eagle Eye on the original's map (E17 M6 T5c,
/// *provisional*; HER-SPL-004, `installation.md` §7.24): the skill at the lowest level whose
/// `eagle_eye` effect's `max_level` reaches the highest level among the scenario's spells, and
/// the fewest of the first four artifacts with an `eagle_eye` effect whose basis points make up
/// the rest of the chance (of as many, the lowest set as a bit mask in the ruleset's order), each
/// on the next misc position. Every spell must be a combat spell, not in the hero's book
/// (`known`), as the Heroes context derives them; the chance's own single-precision value is the
/// battle's, not read here. None without Eagle Eye. The skill's number and level; the positions
/// and the artifacts' numbers.
pub fn eagle_eye_parts(
    ruleset: &BattleRuleset,
    eagle: Option<&EagleEye>,
    known: &[SpellId],
) -> Result<EagleEyeParts, String> {
    let Some(eagle) = eagle else {
        return Ok((None, Vec::new()));
    };
    let core = &**ruleset;
    let effect = |effects: &[CompiledHeroEffect]| {
        effects.iter().find_map(|e| match *e {
            HeroEffect::EagleEye { bp, max_level } => Some((u32::from(bp), max_level)),
            _ => None,
        })
    };
    let mut highest = 0;
    for &spell in &eagle.spells {
        let level = core
            .spell(spell)
            .filter(|s| s.category == SpellCategory::Combat && !known.contains(&spell))
            .map(|s| s.level);
        let Some(level) = level else {
            return Err(format!(
                "Eagle Eye: spell {} is no combat spell outside the book",
                spell.index()
            ));
        };
        highest = highest.max(level);
    }
    let number = skill_number(ruleset, "eagle_eye")?;
    let skill = &core.skills()[usize::from(number)];
    let (level, base) = (1..=3)
        .find_map(|l| {
            effect(skill.effects(l))
                .filter(|&(_, max)| max >= highest)
                .map(|(bp, _)| (l, bp))
        })
        .ok_or_else(|| format!("Eagle Eye: no level reaches spell level {highest}"))?;
    let artifacts: Vec<(u16, u32)> = core
        .artifacts()
        .iter()
        .enumerate()
        .filter_map(|(i, a)| effect(&a.effects).map(|(bp, _)| (i, bp)))
        .map(|(i, bp)| (u16::try_from(i).unwrap_or(u16::MAX), bp))
        .take(MISC_POSITIONS.len())
        .collect();
    let chosen = |set: u32| {
        artifacts
            .iter()
            .enumerate()
            .filter(move |&(i, _)| set & 1 << i != 0)
            .map(|(_, &a)| a)
    };
    let rest = eagle.chance.bp.checked_sub(base);
    let set = (0..1_u32 << artifacts.len())
        .filter(|&set| Some(chosen(set).map(|(_, bp)| bp).sum()) == rest)
        .min_by_key(|&set| set.count_ones())
        .ok_or_else(|| {
            format!(
                "Eagle Eye: {} basis points at level {level} ({base}): no artifacts make up the rest",
                eagle.chance.bp
            )
        })?;
    let worn = MISC_POSITIONS
        .into_iter()
        .zip(chosen(set))
        .map(|(position, (artifact, _))| (position, artifact))
        .collect();
    Ok((Some((number, level)), worn))
}

/// The number of the skill whose key ends in `name`: the ruleset's, which is the original's
/// (`sstraits.txt`'s order).
fn skill_number(ruleset: &BattleRuleset, name: &str) -> Result<u8, String> {
    (**ruleset)
        .skills()
        .iter()
        .position(|s| s.key.as_str().rsplit(':').next() == Some(name))
        .and_then(|n| u8::try_from(n).ok())
        .ok_or_else(|| format!("no skill `{name}` in the ruleset"))
}

/// The record of `seat` (a spectator's, or a side's: what that side sees, its own hidden objects
/// included; E17 M4 T1b, a Tower's mines on the defender's turn) of the battle `scenario` sets
/// up with `seed`, its packs read from `packs`.
pub fn record_of(scenario: &Path, packs: &Path, seed: u64, seat: Seat) -> Result<String, String> {
    played_as(scenario, packs, seed, &[], seat)
}

/// The legal commands of the side to act at the opening of the battle `scenario` sets up with
/// `seed`, its packs read from `packs` (E17 M3 T6c-1: what the mouse's cursor asks in a still);
/// none when no side acts.
pub fn opening_legal(scenario: &Path, packs: &Path, seed: u64) -> Result<Vec<Command>, String> {
    let (ruleset, state) = opening(scenario, packs, seed)?;
    Ok(state
        .side_to_act()
        .map(|side| map::legal_commands(&state, &ruleset, side))
        .unwrap_or_default())
}

/// The engine's previews of the attacks and shots the side to act may give at the opening of
/// `scenario` (E17 M6 T4b2b2: a still's status line at Creature Info's levels 1 and 2, as
/// [`Turned::of`]'s; none when no side acts).
pub fn opening_previews(
    scenario: &Path,
    packs: &Path,
    seed: u64,
) -> Result<Vec<(Command, [u64; 2])>, String> {
    let (ruleset, state) = opening(scenario, packs, seed)?;
    Ok(state
        .side_to_act()
        .map(|side| {
            let commands = map::legal_commands(&state, &ruleset, side);
            previews(&state, &ruleset, side, &commands)
        })
        .unwrap_or_default())
}

/// The boxes the aim's refusals of the side to act's hero's `spells` (their handles and original
/// numbers) show at the opening of `scenario` once the book closed on them (E17 M5 T4a: the stack
/// spells and Teleport no hex takes; E17 M6 T5a, design §12.17: the others), by handle: those the
/// engine casts neither at once nor at a target, named by `names`, in the original's profile
/// (the stills compare with its captures).
pub fn opening_refusals(
    scenario: &Path,
    packs: &Path,
    seed: u64,
    spells: &[(u16, u32)],
    names: crate::boxes::Names<'_>,
) -> Result<Vec<(u16, String)>, String> {
    let (ruleset, state) = opening(scenario, packs, seed)?;
    let Some(side) = state.side_to_act() else {
        return Ok(Vec::new());
    };
    let own = map::observe(&state, &ruleset, Viewer::Side(side));
    let facts = crate::boxes::Facts::of(&own, &own, Some(&ruleset), names);
    let refused = |handle: u16| {
        let mut found = h3_battle::CastTargets::new();
        let id = h3_kernel::Handle::from_raw(handle);
        h3_battle::cast_targets(&state, &ruleset, side, id, &mut found);
        found.is_empty()
    };
    Ok(spells
        .iter()
        .filter(|&&(handle, _)| refused(handle))
        .filter_map(|&(handle, original)| {
            let level = ruleset.spells().get(usize::from(handle))?.level;
            let shown = (original, level);
            let text = crate::boxes::after_book(&facts, shown, Bugs::Original, names.2)?;
            Some((handle, text))
        })
        .collect())
}

/// The ruleset and the opening state of `scenario`'s battle.
fn opening(
    scenario: &Path,
    packs: &Path,
    seed: u64,
) -> Result<(BattleRuleset, BattleState), String> {
    let (ruleset, setup) = battle(scenario, packs, seed)?;
    let state =
        BattleState::new(&ruleset, &setup, seed).map_err(|e| format!("the setup: {e:?}"))?;
    Ok((ruleset, state))
}

/// A turn of a battle as the mouse asks it (E17 M3 T6c-2; M5 T3b): a spectator's observation,
/// the side to act's legal commands and the spells it may aim there (their engine parts,
/// [`crate::aims`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Turned {
    /// The spectator's observation.
    pub observation: Observation,
    /// The side to act's legal commands.
    pub commands: Vec<Command>,
    /// The spells it may aim: its hero's of the ones asked, its Faerie Dragon's drawn one.
    pub aims: Vec<Aim>,
    /// Each legal attack's and shot's least and greatest damage (E17 M6 T4b2a, design §12.14,
    /// *provisional*: CLT-Q46 answered (b) and (i)): the engine's preview (BAT-DMG-011) where the
    /// battle's state is here, the status line's at Creature Info's levels 1 and 2. A server's
    /// seat has none ([`crate::battle`]'s served turn: the one place its previews would go).
    pub previews: Vec<(Command, [u64; 2])>,
}

impl Turned {
    /// The turn of the side `side` to act in `state`, its hero's aims of `spells`.
    pub fn of(
        state: &BattleState,
        ruleset: &BattleRuleset,
        side: BattleSide,
        spells: &[u16],
    ) -> Self {
        let observation = map::observe(state, ruleset, Viewer::Spectator);
        let commands = map::legal_commands(state, ruleset, side);
        let own = map::observe(state, ruleset, Viewer::Side(side));
        let mut aims: Vec<Aim> = spells
            .iter()
            .filter_map(|&spell| crate::aims::hero(state, ruleset, side, spell))
            .collect();
        aims.extend(crate::aims::dragon(state, ruleset, side, &own));
        let previews = previews(state, ruleset, side, &commands);
        Self {
            observation,
            commands,
            aims,
            previews,
        }
    }
}

/// The engine's preview (BAT-DMG-011) of each attack and shot of `commands` the side `side` may
/// give in `state` (E17 M6 T4b2a): its first strike's least and greatest damage.
pub fn previews(
    state: &BattleState,
    ruleset: &BattleRuleset,
    side: BattleSide,
    commands: &[Command],
) -> Vec<(Command, [u64; 2])> {
    (commands.iter())
        .filter(|c| matches!(c, Command::Attack { .. } | Command::Shoot { .. }))
        .filter_map(|&c| {
            let preview = h3_battle::preview(state, ruleset, side, map::command_to_engine(c))?;
            Some((c, preview.damage))
        })
        .collect()
}

/// The battle `scenario` sets up with `seed` before each of `commands` and after the last, while
/// a side is to act (E17 M3 T6c-2: what the mouse's cursor asks at each turn): a spectator's
/// observation and the legal commands of the side to act, with the aims of `spells` (E17 M5 T3b).
/// A rejected command is an error.
pub fn turned(
    scenario: &Path,
    packs: &Path,
    seed: u64,
    commands: &[(Seat, Command)],
    spells: &[u16],
) -> Result<Vec<Turned>, String> {
    let (ruleset, setup) = battle(scenario, packs, seed)?;
    let mut state =
        BattleState::new(&ruleset, &setup, seed).map_err(|e| format!("the setup: {e:?}"))?;
    let mut out = Vec::new();
    let mut commands = commands.iter();
    while let Some(side) = state.side_to_act() {
        out.push(Turned::of(&state, &ruleset, side, spells));
        let Some(&(_, command)) = commands.next() else {
            break;
        };
        h3_battle::apply(
            &mut state,
            &ruleset,
            side,
            map::command_to_engine(command),
            &mut NoopSink,
        )
        .map_err(|e| format!("command {} ({command:?}): {e:?}", out.len()))?;
    }
    Ok(out)
}

/// The side to act's own observation in the battle `scenario` sets up with `seed` after
/// `commands`, each for the side to act (E17 M6 T5b2a: the hero's name and the price of Auto
/// Combat's question and offer in a sequence's frames); none once the battle is over. A rejected
/// command is an error.
pub fn own_view(
    scenario: &Path,
    packs: &Path,
    seed: u64,
    commands: &[Command],
) -> Result<Option<Observation>, String> {
    let (ruleset, mut state) = opening(scenario, packs, seed)?;
    for (n, &command) in commands.iter().enumerate() {
        let Some(side) = state.side_to_act() else {
            break;
        };
        h3_battle::apply(
            &mut state,
            &ruleset,
            side,
            map::command_to_engine(command),
            &mut NoopSink,
        )
        .map_err(|e| format!("command {} ({command:?}): {e:?}", n + 1))?;
    }
    Ok(state
        .side_to_act()
        .map(|side| map::observe(&state, &ruleset, Viewer::Side(side))))
}

/// How the battle `scenario` sets up with `seed` ends after `commands`, each for the side to act
/// (E17 M5 T4b1: the result window of a sequence or a still): the engine's outcome, with its
/// ruleset; none while a side is still to act. A rejected command is an error.
pub fn outcome(
    scenario: &Path,
    packs: &Path,
    seed: u64,
    commands: &[Command],
) -> Result<(BattleRuleset, Option<h3_contracts::BattleOutcome>), String> {
    let (ruleset, mut state) = opening(scenario, packs, seed)?;
    for (n, &command) in commands.iter().enumerate() {
        let Some(side) = state.side_to_act() else {
            break;
        };
        h3_battle::apply(
            &mut state,
            &ruleset,
            side,
            map::command_to_engine(command),
            &mut NoopSink,
        )
        .map_err(|e| format!("command {} ({command:?}): {e:?}", n + 1))?;
    }
    let outcome = state.outcome();
    Ok((ruleset, outcome))
}

/// The most commands a fought battle may take.
pub(crate) const FOUGHT_LIMIT: usize = 5_000;

/// The record of a spectator of the battle `scenario` sets up with `seed`, fought to its end by
/// [`Greedy`] for both sides (E17 M2 T4b-2a, `h3-view play`): the engine plays the battle, then
/// the session replays its commands from the seats, as [`played`] does.
/// With it the commands each seat sent (E17 M3 T6c-2: the window asks the battle at each turn,
/// [`turned`]). Since E17 M5 T1b `play` and `window` fight it as they play it (`crate::live`):
/// this is the reference its test compares with.
#[cfg(test)]
pub fn fought(
    scenario: &Path,
    packs: &Path,
    seed: u64,
) -> Result<(String, Vec<(Seat, Command)>), String> {
    use crate::bot::Greedy;
    use h3_battle::{BattleSide, LegalCommands};
    use h3_protocol::session::Bot as _;

    let (ruleset, setup) = battle(scenario, packs, seed)?;
    let mut state =
        BattleState::new(&ruleset, &setup, seed).map_err(|e| format!("the setup: {e:?}"))?;
    let (mut bot, mut legal, mut commands) = (Greedy, LegalCommands::new(), Vec::new());
    while let Some(side) = state.side_to_act() {
        if commands.len() >= FOUGHT_LIMIT {
            return Err(format!("no end after {FOUGHT_LIMIT} commands"));
        }
        h3_battle::legal_commands(&state, &ruleset, side, &mut legal);
        let choice = bot.command(&state, &ruleset, side, &legal);
        h3_battle::apply(&mut state, &ruleset, side, choice, &mut NoopSink)
            .map_err(|e| format!("command {} ({choice:?}): {e:?}", commands.len() + 1))?;
        let seat = match side {
            BattleSide::Attacker => Seat::Attacker,
            BattleSide::Defender => Seat::Defender,
        };
        commands.push((seat, map::command(choice)));
    }
    let text = played(scenario, packs, seed, &commands)?;
    Ok((text, commands))
}

/// The host's configuration of a game of `setup` with `seed`: one spectator, every message
/// recorded.
pub(crate) fn config(setup: BattleSetup, seed: u64) -> GameConfig {
    GameConfig {
        game: GAME,
        setup,
        seed,
        checkpoint_every: 0,
        shadow: false,
        spectators: 1,
        watchable: true,
        record_bytes: usize::MAX,
        ranked: None,
    }
}

/// The record of the spectator on `viewer`.
pub(crate) fn fetch_record(session: &mut Session<'_>, viewer: ConnId) -> Result<String, String> {
    let mut out = Vec::new();
    session.handle(viewer, ClientMessage::FetchRecord { seq: 1 }, &mut out);
    for frame in out {
        if let Ok(ServerMessage::Record { record, .. }) =
            codec::decode_server(frame.frame.as_bytes(), usize::MAX)
        {
            return Ok(record);
        }
    }
    Err("the session sent no record".to_owned())
}

/// The record of a spectator of the battle `scenario` sets up with `seed` when each seat sends
/// its `commands` in order (E17 M2 T4a: the recorded sequences); a rejected command is an error.
pub fn played(
    scenario: &Path,
    packs: &Path,
    seed: u64,
    commands: &[(Seat, Command)],
) -> Result<String, String> {
    played_as(scenario, packs, seed, commands, Seat::Spectator)
}

/// [`played`], the record `seat`'s.
fn played_as(
    scenario: &Path,
    packs: &Path,
    seed: u64,
    commands: &[(Seat, Command)],
    seat: Seat,
) -> Result<String, String> {
    let (ruleset, setup) = battle(scenario, packs, seed)?;
    let seated = !commands.is_empty() || seat != Seat::Spectator;
    let mut session = hosted(&ruleset, setup, seed, seated)?;
    let viewer = VIEWER;
    for (seq, &(seat, command)) in (1..).zip(commands) {
        let conn = seat_conn(seat);
        let mut replies = Vec::new();
        session.handle(conn, ClientMessage::Command { seq, command }, &mut replies);
        for frame in &replies {
            if let Ok(ServerMessage::Rejected { code, .. }) =
                codec::decode_server(frame.frame.as_bytes(), usize::MAX)
            {
                return Err(format!("command {seq} ({command:?}): rejected, {code:?}"));
            }
        }
    }
    let reader = match seat {
        Seat::Spectator => viewer,
        seat => seat_conn(seat),
    };
    fetch_record(&mut session, reader)
}

/// The spectator's connection in the in-process session.
pub(crate) const VIEWER: ConnId = ConnId(1);

/// The connection that holds `seat` (the attacker's or the defender's) in the in-process session.
pub(crate) fn seat_conn(seat: Seat) -> ConnId {
    ConnId(if seat == Seat::Attacker { 2 } else { 3 })
}

/// The battle `setup` with `seed` hosted by the session in-process (`ruleset` compiled from its
/// packs): a spectator joined on [`VIEWER`] (its record every message), both seats taken by
/// their tokens on their connections ([`seat_conn`]) when `seated` (the game then starts).
pub(crate) fn hosted<'r>(
    ruleset: &'r BattleRuleset,
    setup: BattleSetup,
    seed: u64,
    seated: bool,
) -> Result<Session<'r>, String> {
    let config = config(setup, seed);
    let seats = ["attacker", "defender"].map(|token| SeatKind::Player {
        token: token.to_owned(),
    });
    let mut session =
        Session::new(ruleset, config, seats).map_err(|e| format!("the setup: {e:?}"))?;
    let mut out = Vec::new();
    let join = ClientMessage::Join {
        game: GAME,
        seat: Seat::Spectator,
        token: None,
    };
    session.handle(VIEWER, join, &mut out);
    if seated {
        for (seat, token) in [(Seat::Attacker, "attacker"), (Seat::Defender, "defender")] {
            let join = ClientMessage::Join {
                game: GAME,
                seat,
                token: Some(token.to_owned()),
            };
            session.handle(seat_conn(seat), join, &mut out);
        }
    }
    Ok(session)
}

#[cfg(test)]
mod tests {
    use super::*;
    use h3_contracts::{TownBonus, TownBonuses};
    use std::path::PathBuf;

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
    }

    /// Protocol v38 (design §12.25): in every viewer's record of each synthetic scenario fought
    /// to its end (a tactics phase in `full`, a town's turrets in `siege`) the battle's start is
    /// the first `Events` message and `h3_view::record::opens` it; no command's events do, so the
    /// reading rule holds over the engine's events.
    #[test]
    fn the_start_alone_opens_a_record_s_events() {
        let packs = repo().join("packs");
        for name in ["duel", "field", "full", "siege", "skirmish"] {
            let scenario = packs.join(format!("synthetic/scenarios/{name}.toml"));
            for seed in 1..=3 {
                let (_, commands) = fought(&scenario, &packs, seed).unwrap();
                for seat in [Seat::Spectator, Seat::Attacker, Seat::Defender] {
                    let text = played_as(&scenario, &packs, seed, &commands, seat).unwrap();
                    let record = h3_view::record::parse(&text).unwrap();
                    let told: Vec<(usize, &[wire::Event])> = (record.messages.iter())
                        .enumerate()
                        .filter_map(|(i, m)| match m {
                            ServerMessage::Events { events, .. } => Some((i, events.as_slice())),
                            _ => None,
                        })
                        .collect();
                    let at = format!("{name} {seed} {seat:?}");
                    assert_eq!(
                        h3_view::record::opening_at(&record.messages),
                        told.first().map(|&(i, _)| i),
                        "{at}"
                    );
                    assert!(
                        told[1..].iter().all(|(_, e)| !h3_view::record::opens(e)),
                        "{at}"
                    );
                    assert_eq!(record.commands().count(), commands.len(), "{at}");
                }
            }
        }
    }

    #[test]
    fn a_scenario_becomes_a_spectators_record() {
        let scenario = repo().join("packs/synthetic/scenarios/duel.toml");
        let text = record_of(&scenario, &repo().join("packs"), 1, Seat::Spectator).unwrap();
        let record = h3_view::record::parse(&text).unwrap();
        assert_eq!(record.header.seat, Seat::Spectator);
        let snapshot = record.first_snapshot().unwrap();
        assert!(snapshot.spectator);
        // A side's record (E17 M4 T1b): what it sees.
        let text = record_of(&scenario, &repo().join("packs"), 1, Seat::Defender).unwrap();
        let record = h3_view::record::parse(&text).unwrap();
        assert_eq!(record.header.seat, Seat::Defender);
        assert!(!record.first_snapshot().unwrap().spectator);
        let text = record_of(&scenario, &repo().join("packs"), 1, Seat::Attacker).unwrap();
        assert_eq!(
            h3_view::record::parse(&text).unwrap().header.seat,
            Seat::Attacker
        );
        assert!(!snapshot.stacks.is_empty());
        // The duel asks for random obstacles: each placed one has its type.
        let typed = snapshot
            .removable_obstacles
            .iter()
            .all(|o| o.kind.is_some());
        assert!(typed);
    }

    #[test]
    fn the_stills_spells_are_refused_with_the_original_s_boxes() {
        // E17 M6 T5a (design §12.17, "To record" 1 to 6): at each still's opening the engine
        // gives the spell no target and no cast without one, and the box is the original's by
        // its order (the catalogue words each by its key): Cursed Ground's Lightning Bolt (Magic
        // Arrow cast), Earthquake outside a siege, Land Mine against the Stronghold's natives on
        // rough, Remove Obstacle in a siege, Clone with only Champions, Sacrifice with no loss.
        let packs = repo().join("packs");
        let tables =
            crate::assets::load(&repo().join("clients/assets"), crate::assets::ALL).unwrap();
        let catalogue = h3_ui::text::Catalogue::default();
        type Case<'a> = (&'a str, &'a [&'a str], &'a [(&'a str, &'a str)]);
        let cases: [Case<'_>; 6] = [
            (
                "msg-cursed",
                &["base:magic_arrow", "base:lightning_bolt"],
                &[("base:lightning_bolt", "aim.cursed")],
            ),
            (
                "msg-quake",
                &["base:earthquake"],
                &[("base:earthquake", "aim.no-fort")],
            ),
            (
                "msg-mine",
                &["base:land_mine"],
                &[("base:land_mine", "aim.no-one")],
            ),
            (
                "msg-remove",
                &["base:remove_obstacle"],
                &[("base:remove_obstacle", "aim.no-obstacle")],
            ),
            (
                "msg-clone",
                &["base:clone"],
                &[("base:clone", "aim.no-one")],
            ),
            (
                "msg-sacrifice",
                &["base:sacrifice"],
                &[("base:sacrifice", "aim.no-one")],
            ),
        ];
        for (id, keys, expected) in cases {
            let scenario = repo().join(format!("clients/situations/{id}.toml"));
            let text = record_of(&scenario, &packs, 1, Seat::Attacker).unwrap();
            let manifest = h3_view::record::parse(&text).unwrap().header.manifest;
            let (ruleset, _) = battle(&scenario, &packs, 1).unwrap();
            let handle = |key: &str| ruleset.spell_by_key(key).unwrap().raw();
            let spells: Vec<(u16, u32)> = keys
                .iter()
                .map(|&k| (handle(k), u32::from(tables.spells[k].original)))
                .collect();
            let names = (&manifest, &tables, &catalogue);
            let refused = opening_refusals(&scenario, &packs, 1, &spells, names).unwrap();
            let expected: Vec<(u16, String)> = expected
                .iter()
                .map(|&(k, text)| (handle(k), text.to_owned()))
                .collect();
            assert_eq!(refused, expected, "{id}");
        }
    }

    #[test]
    fn war_machines_become_their_artifacts() {
        // E17 M3 T3b: the Ballista, the Ammo Cart and the First Aid Tent as artifacts 4, 5, 6 in
        // the war machines' slots 13, 14, 15.
        let scenario = repo().join("clients/situations/war-machines.toml");
        let sides = sides(&scenario, &repo().join("packs")).unwrap();
        let all = vec![(13, 4), (14, 5), (15, 6)];
        assert_eq!(sides.machines, [all.clone(), all]);
        let grass = repo().join("clients/situations/grass.toml");
        let sides = super::sides(&grass, &repo().join("packs")).unwrap();
        assert_eq!(sides.machines, [Vec::new(), Vec::new()]);
    }

    #[test]
    fn eagle_eye_becomes_its_skill_and_artifacts() {
        // E17 M6 T5c: seq-eagle-eye.toml's 90 % with Chain Lightning (level 4): Expert Eagle Eye
        // (skill 11, level 3) and the Bird of Perception, the Stoic Watchman and the Emblem of
        // Cognizance (63, 64, 65) on the misc positions 9 to 11; Crag Hack has none.
        let scenario = repo().join("clients/situations/seq-eagle-eye.toml");
        let sides = sides(&scenario, &repo().join("packs")).unwrap();
        let [Some(orrin), Some(crag)] = &sides.heroes else {
            panic!("two heroes");
        };
        assert_eq!(orrin.skills, vec![(11, 3)]);
        assert_eq!(orrin.worn, vec![(9, 63), (10, 64), (11, 65)]);
        assert_eq!(
            (crag.skills.clone(), crag.worn.clone()),
            (Vec::new(), Vec::new())
        );
        let ruleset = compiled(&definition(&scenario).unwrap(), &repo().join("packs")).unwrap();
        let spell = |key: &str| ruleset.spell_by_key(key).unwrap();
        let eagle = |bp, keys: &[&str]| EagleEye {
            chance: h3_contracts::Rate::bp(bp),
            spells: keys.iter().map(|k| spell(k)).collect(),
        };
        let parts = |e: &EagleEye, known: &[SpellId]| eagle_eye_parts(&ruleset, Some(e), known);
        assert_eq!(eagle_eye_parts(&ruleset, None, &[]), Ok((None, Vec::new())));
        // The level from the highest spell's, the rest of the chance from the fewest artifacts:
        // the Emblem alone for 15 %, not the Bird and the Watchman.
        type Case<'a> = (u32, &'a str, u8, &'a [(usize, u16)]);
        let cases: [Case<'_>; 4] = [
            (6000, "base:chain_lightning", 3, &[]),
            (5500, "base:slow", 1, &[(9, 65)]),
            (6500, "base:force_field", 2, &[(9, 65)]),
            (7000, "base:slow", 1, &[(9, 63), (10, 64), (11, 65)]),
        ];
        for (bp, key, level, worn) in cases {
            assert_eq!(
                parts(&eagle(bp, &[key]), &[]),
                Ok((Some((11, level)), worn.to_vec())),
                "{bp} {key}"
            );
        }
        // Refused: a spell of the book, an adventure spell, a spell the ruleset lacks, one above
        // level 4, a chance below the level's or one no artifacts make up.
        let slow = spell("base:slow");
        assert!(parts(&eagle(6000, &["base:slow"]), &[slow]).is_err());
        assert!(parts(&eagle(6000, &["base:fly"]), &[]).is_err());
        let unknown = EagleEye {
            chance: h3_contracts::Rate::bp(6000),
            spells: vec![SpellId::from_index(9999).unwrap()],
        };
        assert!(parts(&unknown, &[]).unwrap_err().contains("9999"));
        assert!(parts(&eagle(6000, &["base:sacrifice"]), &[]).is_err());
        assert!(parts(&eagle(3000, &["base:slow"]), &[]).is_err());
        assert!(parts(&eagle(4100, &["base:slow"]), &[]).is_err());
    }

    #[test]
    fn a_manifest_s_ranking_and_options_compile_to_its_own_hashes() {
        // E16 M7 T4 (ADR-0031 point 6; `docs/06-security.md`, "One ruleset, the server's"): a
        // game on the synthetic pack with an option of each kind off its default and a pack that
        // does not depend on it ranked first; what the manifest names compiles to its hashes
        // here, the packs and the profile alone do not.
        let packs = std::env::temp_dir().join(format!("h3-client-options-{}", std::process::id()));
        let from = repo().join("packs/synthetic");
        for id in ["synthetic", "zeta"] {
            fs::create_dir_all(packs.join(id)).unwrap();
        }
        for part in ["core.toml", "battle.toml", "towns.toml"] {
            fs::copy(from.join(part), packs.join("synthetic").join(part)).unwrap();
        }
        let write = |file: &str, text: &str| fs::write(packs.join(file), text).unwrap();
        write(
            "synthetic/options.toml",
            "[[option]]\nname = \"growth\"\nkind = \"choice\"\n\
             choices = [\"none\", \"weekly\", \"daily\"]\ndefault = \"weekly\"\n\n\
             [[option]]\nname = \"guard\"\nkind = \"int\"\nmin = 50\nmax = 200\ndefault = 100\n",
        );
        write("zeta/core.toml", "[pack]\nid = \"zeta\"\nversion = \"1\"\n");
        write(
            "zeta/options.toml",
            "[[option]]\nname = \"fast\"\nkind = \"bool\"\ndefault = false\n",
        );
        let skirmish = read(&from.join("scenarios/skirmish.toml")).unwrap();
        let chosen = skirmish.replacen(
            "packs = [\"synthetic\"]\n",
            "packs = [\"synthetic\", \"zeta\"]\nranking = [\"zeta\", \"synthetic\"]\n\
             options = { \"option.synthetic.growth\" = \"daily\", \"option.zeta.fast\" = true, \
             \"option.synthetic.guard\" = 150 }\n",
            1,
        );
        assert_ne!(chosen, skirmish);
        write("skirmish.toml", &chosen);
        // The scenario's own setup, as the host compiles it.
        let (host, _) = battle(&packs.join("skirmish.toml"), &packs, 1).unwrap();
        let manifest = map::manifest(&host);
        let ids: Vec<&str> = manifest.packs.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["zeta", "synthetic"]);
        assert_eq!(manifest.options.len(), 3);
        let hashes = |m: &Manifest| (m.ruleset_hash, m.battle_ruleset_hash);
        let here = |m: &Manifest| map::manifest(&ruleset(&packs, m).unwrap());
        assert_eq!(hashes(&here(&manifest)), hashes(&manifest));
        assert_eq!(here(&manifest).options, manifest.options);
        assert!(towns(&packs, &manifest).is_ok());
        // Without its options, or in the other load order: another game's.
        let bare = Manifest {
            options: Vec::new(),
            ..manifest.clone()
        };
        assert_ne!(hashes(&here(&bare)), hashes(&manifest));
        let mut other = manifest.clone();
        other.packs.reverse();
        assert_ne!(hashes(&here(&other)), hashes(&manifest));
        // An option its pack does not declare: no content here.
        let mut unknown = manifest.clone();
        unknown.options[0].key = "option.zeta.slow".to_owned();
        assert!(ruleset(&packs, &unknown).is_err());
        fs::remove_dir_all(&packs).unwrap();
    }

    #[test]
    fn a_siege_towns_buildings_become_its_map_bits() {
        // E17 M6 T3c3: stats-siege.toml's Citadel, its Brotherhood of the Sword (index 20) and
        // the defender's Colossus (21) by the Castle record's map editor slots 19 and 17;
        // stats-siege-tavern.toml's Tavern (4) by slot 6.
        let packs = repo().join("packs");
        let siege = repo().join("clients/situations/stats-siege.toml");
        let town = sides(&siege, &packs).unwrap().siege.unwrap();
        assert_eq!((town.town, town.fort, town.built), (0, 2, vec![17, 19]));
        let tavern = repo().join("clients/situations/stats-siege-tavern.toml");
        let town = sides(&tavern, &packs).unwrap().siege.unwrap();
        assert_eq!(town.built, [6]);
        let castle = siege_castle();
        let towns = town_part(
            &packs,
            &["base".into()],
            &RulesetSetup::new("base:faithful"),
        )
        .unwrap();
        let grail = |faction: u16, index: u8| BattleEffect::Morale {
            amount: 2,
            affects: h3_content::Affects::Own,
            source: EffectSource::Building {
                faction: h3_content::FactionId::from_raw(faction),
                index,
            },
        };
        let hero = |effects: Vec<BattleEffect>| {
            let mut hero = BattleHero::new(h3_content::HeroTypeId::from_raw(0));
            hero.effects = effects;
            Some(hero)
        };
        // A Grail building of another faction, or the attacker's, has no town on the map.
        let rampart = [None, hero(vec![grail(1, 23)])];
        let error = siege_town(&castle, &rampart, &towns).unwrap_err();
        assert!(
            error.contains("defender's hero's Grail building (faction 1"),
            "{error}"
        );
        let attacker = [hero(vec![grail(0, 21)]), None];
        assert!(siege_town(&castle, &attacker, &towns).is_err());
        // Outside a siege no hero's Grail building has a town on the map (E17 M6 T7b, R3-2).
        let defender = [None, hero(vec![grail(0, 21)])];
        let error = map_town(None, &defender, &towns).unwrap_err();
        assert!(error.contains("defender's hero's Grail"), "{error}");
        let luck = BattleEffect::Luck {
            amount: 2,
            affects: h3_content::Affects::Own,
            source: EffectSource::Building {
                faction: h3_content::FactionId::from_raw(1),
                index: 23,
            },
        };
        assert!(map_town(None, &[hero(vec![luck]), None], &towns).is_err());
        let temporary = BattleEffect::Luck {
            amount: 2,
            affects: h3_content::Affects::Own,
            source: EffectSource::Temporary,
        };
        let skilled = [hero(vec![temporary]), None];
        assert_eq!(map_town(None, &skilled, &towns), Ok(None));
        let town = map_town(Some(&castle), &defender, &towns).unwrap().unwrap();
        assert_eq!(town.built, [17]);
        // A building the record lacks, or one without a map editor slot (the Village Hall).
        let lacking = Siege {
            bonuses: TownBonuses::new(&[TownBonus {
                building: 63,
                morale: 1,
                luck: 0,
            }])
            .unwrap(),
            ..castle
        };
        let error = siege_town(&lacking, &[None, None], &towns).unwrap_err();
        assert!(error.contains("no building 63"), "{error}");
        let hall = towns
            .town(castle.faction)
            .and_then(|r| r.building_by_key("village_hall"))
            .unwrap();
        let unslotted = Siege {
            bonuses: TownBonuses::new(&[TownBonus {
                building: u8::try_from(hall.index()).unwrap(),
                morale: 1,
                luck: 0,
            }])
            .unwrap(),
            ..castle
        };
        let error = siege_town(&unslotted, &[None, None], &towns).unwrap_err();
        assert!(
            error.contains("village_hall: no map editor slot"),
            "{error}"
        );
        let nowhere = Siege {
            faction: h3_content::FactionId::from_raw(60),
            ..castle
        };
        assert!(siege_town(&nowhere, &[None, None], &towns).is_err());
    }

    /// A Castle with a Fort and nothing else (E17 M6 T3c3).
    fn siege_castle() -> Siege {
        Siege {
            faction: h3_content::FactionId::from_raw(0),
            fort: FortLevel::Fort,
            moat: h3_contracts::Moat::Absent,
            structures: 0,
            escape_tunnel: false,
            bonuses: TownBonuses::NONE,
        }
    }

    #[test]
    fn a_tactics_level_becomes_tactics_and_its_placements_are_shaded() {
        // E17 M5 T4c2a: Orrin's Expert Tactics, Tactics (19) at level 3 on the map; Crag Hack none.
        let packs = repo().join("packs");
        let tactics = repo().join("clients/situations/tactics.toml");
        let sides = sides(&tactics, &packs).unwrap();
        let skills = sides.heroes.map(|h| h.map(|h| h.skills));
        assert_eq!(skills, [Some(vec![(19, 3)]), Some(Vec::new())]);
        // The engine's placements of the Champions all lie in the shade the client draws for
        // them (design §7.23), each with its front hex; the zone's seven columns.
        let text = record_of(&tactics, &packs, 1, Seat::Spectator).unwrap();
        let record = h3_view::record::parse(&text).unwrap();
        let snapshot = record.first_snapshot().unwrap();
        assert!(h3_view::tactics::told(snapshot));
        let shade = h3_view::tactics::shade(snapshot);
        let placements: Vec<u8> = opening_legal(&tactics, &packs, 1)
            .unwrap()
            .into_iter()
            .filter_map(|c| match c {
                Command::Move { to } => Some(to),
                _ => None,
            })
            .collect();
        assert!(!placements.is_empty());
        assert!(
            placements
                .iter()
                .all(|&to| shade.contains(&to) && shade.contains(&(to + 1)))
        );
        assert_eq!(snapshot.tactics.as_ref().map(|t| t.columns), Some(7));
    }

    #[test]
    fn a_spell_book_becomes_its_artifact_and_spells() {
        // E17 M3 T7a-2a: Orrin's book of Slow (54), the Spell Book artifact 0; Crag Hack without.
        let packs = repo().join("packs");
        let cast = repo().join("clients/situations/seq-cast.toml");
        let sides = sides(&cast, &packs).unwrap();
        let books = sides.heroes.map(|h| h.and_then(|h| h.book));
        let slow = Book {
            artifact: 0,
            spells: vec!["Slow".to_owned()],
            skills: Vec::new(),
        };
        assert_eq!(books, [Some(slow), None]);
        // The original's hero starts with 10 spell points per knowledge: other mana is refused.
        let dir = std::env::temp_dir().join(format!("h3-view-book-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let wrong = dir.join("wrong.toml");
        let text = fs::read_to_string(&cast).unwrap();
        fs::write(&wrong, text.replace("mana = 10\nmax", "mana = 9\nmax")).unwrap();
        assert!(super::sides(&wrong, &packs).unwrap_err().contains("mana 9"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn battle_effects_become_leadership_and_luck() {
        // E17 M3 T7b-2b-2a: Leadership (6) and Luck (9) at the level of the morale and luck asked.
        use h3_content::Affects;
        let packs = repo().join("packs");
        let (ruleset, _) =
            battle(&repo().join("clients/situations/seq-walk.toml"), &packs, 1).unwrap();
        let luck = |amount, affects| BattleEffect::Luck {
            amount,
            affects,
            source: EffectSource::Temporary,
        };
        let morale = BattleEffect::Morale {
            amount: 2,
            affects: Affects::Own,
            source: EffectSource::Temporary,
        };
        assert_eq!(
            effect_skills(&ruleset, &[luck(3, Affects::Own), morale]),
            Ok(vec![(6, 2), (9, 3)])
        );
        assert_eq!(effect_skills(&ruleset, &[]), Ok(Vec::new()));
        // A Grail building's morale is the town's, no skill's (E17 M6 T3c3).
        let colossus = BattleEffect::Morale {
            amount: 2,
            affects: Affects::Own,
            source: EffectSource::Building {
                faction: h3_content::FactionId::from_raw(0),
                index: 21,
            },
        };
        let guardian = BattleEffect::Luck {
            amount: 2,
            affects: Affects::Own,
            source: EffectSource::Building {
                faction: h3_content::FactionId::from_raw(1),
                index: 23,
            },
        };
        assert_eq!(
            effect_skills(&ruleset, &[colossus, guardian, morale]),
            Ok(vec![(6, 2)])
        );
        // No skill level gives these alone, or one skill twice.
        let capped = BattleEffect::LuckAtMost {
            value: 0,
            affects: Affects::Enemy,
            source: EffectSource::Temporary,
        };
        for bad in [
            vec![luck(4, Affects::Own)],
            vec![luck(1, Affects::Enemy)],
            vec![luck(1, Affects::Own), luck(2, Affects::Own)],
            vec![capped],
        ] {
            assert!(effect_skills(&ruleset, &bad).is_err(), "{bad:?}");
        }
        // A scenario's hero effects reach its hero.
        let dir = std::env::temp_dir().join(format!("h3-view-effects-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let lucky = dir.join("lucky.toml");
        let text = fs::read_to_string(repo().join("clients/situations/seq-walk.toml")).unwrap();
        let text = text.replacen(
            "knowledge = 1\n",
            "knowledge = 1\neffects = [{ kind = \"luck\", amount = 3 }, { kind = \"morale\", amount = 1 }]\n",
            1,
        );
        fs::write(&lucky, text).unwrap();
        let heroes = sides(&lucky, &packs).unwrap().heroes;
        let skills = heroes.map(|h| h.map(|h| h.skills));
        assert_eq!(skills, [Some(vec![(6, 1), (9, 3)]), Some(Vec::new())]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn masteries_become_school_skills() {
        // E17 M3 T7a-2b: the original's mastery is the best of the spell's school skills.
        let packs = repo().join("packs");
        let (ruleset, _) =
            battle(&repo().join("clients/situations/seq-cast.toml"), &packs, 1).unwrap();
        let spell = |key: &str| (*ruleset).spell_by_key(key).unwrap().index();
        let (slow, arrow, ripple) = (
            spell("base:slow"),
            spell("base:magic_arrow"),
            spell("base:death_ripple"),
        );
        let fire = spell("base:fireball");
        // Expert Earth Magic (17) for Slow; Death Ripple, an earth spell, follows it.
        assert_eq!(
            school_skills(&ruleset, &[(slow, 3), (ripple, 3)], &[slow, ripple]),
            Ok(vec![(17, 3)])
        );
        // Magic Arrow (all four schools, earth first in the pack) alone raises Earth Magic to
        // Basic; with Slow at Expert Earth it already is Expert.
        assert_eq!(
            school_skills(&ruleset, &[(arrow, 1)], &[arrow]),
            Ok(vec![(17, 1)])
        );
        assert_eq!(
            school_skills(&ruleset, &[(arrow, 3), (slow, 3)], &[arrow, slow]),
            Ok(vec![(17, 3)])
        );
        // None named, none given; masteries no school skills give are refused: Death Ripple
        // unnamed under Expert Earth, Magic Arrow below Slow's school.
        assert_eq!(school_skills(&ruleset, &[], &[slow, fire]), Ok(Vec::new()));
        for (masteries, book, name) in [
            (vec![(slow, 3)], vec![slow, ripple], "Death Ripple"),
            (vec![(slow, 3), (arrow, 1)], vec![arrow], "Magic Arrow"),
        ] {
            let error = school_skills(&ruleset, &masteries, &book).unwrap_err();
            assert!(error.contains(name), "{error}");
        }
    }

    #[test]
    fn a_bad_scenario_is_an_error() {
        let packs = repo().join("packs");
        assert!(record_of(Path::new("/no/such.toml"), &packs, 1, Seat::Spectator).is_err());
        let dir = std::env::temp_dir().join(format!("h3-view-scenario-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let bad = dir.join("bad.toml");
        fs::write(
            &bad,
            "[scenario]\nid = \"x\"\npacks = [\"../x\"]\nprofile = \"a:b\"\n",
        )
        .unwrap();
        assert!(
            record_of(&bad, &packs, 1, Seat::Spectator)
                .unwrap_err()
                .contains("invalid pack id")
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
