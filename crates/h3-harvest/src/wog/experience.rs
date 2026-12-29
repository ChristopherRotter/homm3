//! WoG's stack experience for the `wog` pack (E35 T2c4): the ranks, how much experience they take,
//! and what each gives a creature.
//!
//! - **`crexpbon.txt`** ([`BONUSES`]): a row is a creature (or a default), a letter for what it gets,
//!   a modifier and a value for each rank, 0 to 10. The letters are `zcrexp.txt`'s, which names each;
//!   what they do is WoG's code (survey `docs/rules/surveys/E35-wog.md` §5.7, read in ERA's
//!   executable). They are written under names of the pack's own ([`AMOUNTS`], [`FLAGS`], …).
//! - **The defaults** −1 to −7 are of a creature's level and **−8 of every creature** (0x71B02A to
//!   0x71B1F5), not of an 8th level. A creature's own row of the attack, the defense, the hit points,
//!   the damage or the speed takes the place of the default's; any other row is one more.
//! - **`crexpmod.txt`** ([`SCALES`]): the experience the ranks take, by level (−1 to −7) and for single
//!   creatures. Its multipliers are written in percent: the ruleset has no fractions.
//! - **Rows of creatures no pack has** are left out: the Emissaries (`WOG-STUB-1`), and a Commander's
//!   174 to 191, which count for one standing on the map as a monster, without a hero.
//! - **Nothing plays them yet** (`WOG-STUB-4`; increment 4).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use h3_formats::exe::PeImage;
use h3_formats::text::TextTable;

use super::commanders::words;
use crate::{FLAG_BITS, quote};

/// What each rank gives.
pub const BONUSES: &str = "crexpbon.txt";
/// The experience the ranks take.
pub const SCALES: &str = "crexpmod.txt";
/// The experience's texts, the ranks' names first.
pub const TEXTS: &str = "zcrexp.txt";
/// The ranks, 0 (Basic) to 10 (Ace).
pub const RANKS: usize = 11;
/// The shares of the tenth rank's experience (`h3era.exe`): the whole, 17 500, then each rank's.
pub const STEPS_VA: u32 = 0x0079_1E94;

/// The letters that change an amount, and what the pack calls it. The modifier says how: added
/// (`+`), a share of the creature's own (`%`) or in its place (`=`).
pub const AMOUNTS: [(char, &str); 18] = [
    ('A', "attack"),
    ('D', "defense"),
    ('H', "hit_points"),
    ('m', "damage_min"),
    ('M', "damage_max"),
    ('S', "speed"),
    ('O', "shots"),
    ('P', "casts"),
    ('R', "retaliations"),
    ('d', "defend_bonus"),
    ('W', "magic_resistance"),
    ('B', "block"),
    ('C', "spell_cost_reduction"),
    ('E', "death_stare"),
    ('b', "defense_reduction"),
    ('e', "death_blow"),
    ('g', "spell_damage_reduction"),
    ('G', "guards"),
];
/// The letters that switch something on, whatever their modifier.
pub const SWITCHES: [(char, &str); 3] = [
    ('F', "fear"),
    ('i', "no_range_penalty"),
    ('o', "no_obstacle_penalty"),
];
/// The modifiers of `f` that are a creature's flag bits ([`FLAG_BITS`]).
pub const FLAGS: [(char, u32); 10] = [
    ('F', 0x2),
    ('S', 0x4),
    ('B', 0x8),
    ('P', 0x400),
    ('E', 0x1000),
    ('D', 0x8000),
    ('R', 0x1_0000),
    ('M', 0x2_0000),
    ('U', 0x4_0000),
    ('A', 0x8_0000),
];
/// The modifiers of `f` that are abilities of WoG's code.
pub const ABILITIES: [(char, &str); 7] = [
    ('b', "strike_and_return"),
    ('c', "charge"),
    ('f', "fearless"),
    ('m', "positive_morale"),
    ('r', "rebirth"),
    ('s', "shoots_adjacent"),
    ('u', "magic_aura"),
];
/// The modifiers of `w` that are a school's spells.
pub const SCHOOLS: [(char, &str); 4] = [
    ('A', "base:air"),
    ('E', "base:earth"),
    ('F', "base:fire"),
    ('W', "base:water"),
];
/// The modifiers of `w` that are single spells, by number (0x71CDD1 to 0x71CF22; `N`, `P`, `p`:
/// 0x71E964).
pub const SPELLS: [(char, &[u16]); 14] = [
    ('B', &[62]),
    ('C', &[16, 20]),
    ('D', &[15, 16, 17, 18, 19, 20, 21, 22, 23, 26]),
    ('H', &[60]),
    ('I', &[18]),
    ('K', &[59]),
    ('L', &[17, 19, 57]),
    ('M', &[23]),
    ('N', &[78]),
    ('O', &[11, 13, 21, 22, 26, 29]),
    ('P', &[35]),
    ('R', &[26]),
    ('S', &[54]),
    ('m', &[50, 59, 60, 61, 62]),
];
/// The letters of a spell cast in a blow, with the chance by rank: when, and at which mastery
/// (0x71D9D5 to 0x71DA0B, 0x71DB7F, 0x71DBD8). `c` casts as a creature's own spell does.
pub const CASTS: [(char, &str); 6] = [
    ('c', "{ kind = \"cast_on_attack\""),
    ('p', "{ kind = \"cast_before_attack\", mastery = \"expert\""),
    (
        'J',
        "{ kind = \"cast_before_attack\", mastery = \"advanced\"",
    ),
    ('a', "{ kind = \"cast_after_attack\", mastery = \"expert\""),
    (
        'K',
        "{ kind = \"cast_after_attack\", mastery = \"advanced\"",
    ),
    ('k', "{ kind = \"cast_after_attack\", mastery = \"basic\""),
];
/// The letters that call a stack, a share of the caller's number: in the second round and every
/// fourth after it, once in the second round, or a clone in every round from the second on.
pub const SUMMONS: [(char, &str); 3] = [
    ('U', "summon_every_fourth_round"),
    ('u', "summon_once"),
    ('l', "summon_clones"),
];

/// The shares of the tenth rank's experience in `h3era.exe`.
///
/// # Errors
/// No PE image, the table outside it, or shares that do not add up to the whole.
pub fn steps(exe: &[u8]) -> Result<Vec<u32>, String> {
    let image = PeImage::parse(exe).map_err(|e| format!("h3era.exe: {e}"))?;
    words(&image, exe, STEPS_VA, RANKS)
        .filter(|s| s[0] != 0 && s[1..].iter().map(|n| u64::from(*n)).sum::<u64>() == s[0].into())
        .ok_or_else(|| format!("h3era.exe: no ranks' experience at {STEPS_VA:#x}"))
}

/// What the stack experience is harvested from.
#[derive(Debug, Clone)]
pub struct Tables {
    /// `crexpbon.txt`.
    pub bonuses: TextTable,
    /// `crexpmod.txt`.
    pub scales: TextTable,
    /// `zcrexp.txt`.
    pub texts: TextTable,
    /// The shares of the tenth rank's experience, the whole first.
    pub steps: Vec<u32>,
}

/// The keys the tables name, by original number.
#[derive(Debug, Clone, Copy)]
pub struct Keys<'a> {
    /// SoD's creatures and WoG's.
    pub creatures: &'a BTreeMap<u16, String>,
    /// SoD's spells.
    pub spells: &'a BTreeMap<u16, String>,
}

/// The harvested tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Experience {
    /// Their part of `wog.toml`.
    pub text: String,
    /// What was not harvested.
    pub report: Vec<String>,
}

/// Writes the stack experience's tables of `wog.toml`.
///
/// # Errors
/// A row the pack cannot hold: a letter, modifier or number that is not one of the oracle's, a
/// spell without a key.
pub fn harvest(tables: &Tables, keys: Keys<'_>) -> Result<Experience, String> {
    // stub: WOG-STUB-4
    let mut out = Experience {
        text: String::from("\n[stack_experience]\n"),
        report: Vec::new(),
    };
    let names = (tables.texts.records.iter().skip(1).take(RANKS))
        .filter_map(|r| r.get(1))
        .map(|n| quote(n.trim()))
        .collect::<Vec<_>>();
    if names.len() != RANKS {
        return Err(format!("{TEXTS}: {} ranks' names", names.len()));
    }
    let _ = writeln!(
        out.text,
        "ranks = [{}]\nsteps = {:?}",
        names.join(", "),
        &tables.steps[1..]
    );
    scales(&mut out, tables, keys)?;
    bonuses(&mut out, tables, keys)?;
    Ok(out)
}

/// Who a row is for: a head of the pack's entry, or no creature of a pack.
fn subject(id: i32, keys: Keys<'_>) -> Result<Option<String>, String> {
    match (id, u16::try_from(id)) {
        (-8, _) => Ok(Some("levels = [1, 7]\n".into())),
        (-7..=-1, _) => Ok(Some(format!("levels = [{0}, {0}]\n", -id))),
        (_, Ok(number)) => Ok(keys
            .creatures
            .get(&number)
            .map(|key| format!("creature = \"{key}\"  # original id {id}\n"))),
        _ => Err(format!("`{id}` is no creature")),
    }
}

/// Writes the experience of the ranks by level and creature.
fn scales(out: &mut Experience, tables: &Tables, keys: Keys<'_>) -> Result<(), String> {
    for (line, record) in tables.scales.records.iter().enumerate().skip(1) {
        let wrong = |e: String| format!("{SCALES}: record {line}: {e}");
        let cell = |i: usize| record.get(i).map_or("", |c| c.trim());
        if TextTable::is_blank(record) {
            continue;
        }
        let number = |i: usize| -> Result<u32, String> {
            (cell(i).parse()).map_err(|_| wrong(format!("`{}` is no number", cell(i))))
        };
        let share = |i: usize| -> Result<u32, String> {
            percent(cell(i)).ok_or_else(|| wrong(format!("`{}` is no share", cell(i))))
        };
        let id = (cell(0).parse()).map_err(|_| wrong(format!("`{}` is no creature", cell(0))))?;
        let Some(head) = subject(id, keys).map_err(wrong)? else {
            out.report.push(format!(
                "stack experience of the creature {id} ({}): in no pack, not harvested",
                cell(6)
            ));
            continue;
        };
        let _ = write!(
            out.text,
            "\n[[experience_scale]]\n{head}gain = {}\nupgrade_keeps = {}\nrank_10 = {}\n\
             most_per_battle = {}\npast_rank_10 = {}\n",
            share(1)?,
            share(2)?,
            number(3)?,
            number(4)?,
            number(5)?
        );
    }
    Ok(())
}

/// A decimal of at most two places in percent (`0.75` is 75).
fn percent(text: &str) -> Option<u32> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let hundredths = format!("{part:0<2}");
    if hundredths.len() > 2 {
        return None;
    }
    let whole: u32 = whole.parse().ok()?;
    let hundredths: u32 = hundredths.parse().ok()?;
    whole.checked_mul(100)?.checked_add(hundredths)
}

/// Writes what the ranks give, a table's rows of one creature together and in their order.
fn bonuses(out: &mut Experience, tables: &Tables, keys: Keys<'_>) -> Result<(), String> {
    let mut by_creature: BTreeMap<i32, Vec<String>> = BTreeMap::new();
    let mut left: BTreeMap<i32, usize> = BTreeMap::new();
    for (line, record) in tables.bonuses.records.iter().enumerate().skip(1) {
        let wrong = |e: String| format!("{BONUSES}: record {line}: {e}");
        let cell = |i: usize| record.get(i).map_or("", |c| c.trim());
        let id = (cell(0).parse()).map_err(|_| wrong(format!("`{}` is no creature", cell(0))))?;
        if subject(id, keys).map_err(wrong)?.is_none() {
            *left.entry(id).or_default() += 1;
            continue;
        }
        let values = (3..3 + RANKS)
            .map(|i| cell(i).parse::<u8>().map_err(|_| cell(i)))
            .collect::<Result<Vec<u8>, _>>()
            .map_err(|c| wrong(format!("`{c}` is no rank's value")))?;
        let bonus = bonus(cell(1), cell(2), &values, keys).map_err(wrong)?;
        by_creature.entry(id).or_default().push(bonus);
    }
    for (id, rows) in left {
        out.report.push(format!(
            "{rows} bonuses of the creature {id}'s ranks: in no pack, not harvested"
        ));
    }
    for (id, rows) in by_creature {
        let head = subject(id, keys)?.unwrap_or_default();
        let _ = write!(out.text, "\n[[rank_bonuses]]\n{head}bonuses = [\n");
        for row in rows {
            let _ = writeln!(out.text, "    {row},");
        }
        out.text.push_str("]\n");
    }
    Ok(())
}

/// One bonus as the pack writes it.
fn bonus(letter: &str, modifier: &str, ranks: &[u8], keys: Keys<'_>) -> Result<String, String> {
    let unknown = || format!("no bonus `{letter}` `{modifier}` is known");
    let mut chars = letter.chars();
    let (Some(letter), None) = (chars.next(), chars.next()) else {
        return Err(unknown());
    };
    let sign = modifier.chars().next().ok_or_else(unknown)?;
    // `#` and a number, a byte: a spell, a creature or a share.
    let number = modifier
        .strip_prefix('#')
        .map(|n| n.parse::<u8>().map_err(|_| unknown()))
        .transpose()?;
    let spell = |id: u16| {
        (keys.spells.get(&id).cloned()).ok_or_else(|| format!("the spell {id} is in no pack"))
    };
    let creature = |id: u8| {
        (keys.creatures.get(&id.into()).cloned())
            .ok_or_else(|| format!("the creature {id} is in no pack"))
    };
    let named = |of: &[(char, &'static str)], c: char| {
        of.iter().find(|(known, _)| *known == c).map(|(_, n)| *n)
    };
    if let Some(number) = number {
        return Ok(match letter {
            's' => format!(
                "{{ kind = \"enchanted\", spell = \"{}\", grade = {ranks:?} }}",
                spell(number.into())?
            ),
            // Ten times the value in percent; above 200 it would be less damage, which no row has.
            'h' if ranks.iter().all(|v| *v <= 200) => {
                let more: Vec<u32> = ranks.iter().map(|v| u32::from(*v) * 10).collect();
                format!(
                    "{{ kind = \"hatred\", creature = \"{}\", percent = {more:?} }}",
                    creature(number)?
                )
            }
            'r' => {
                format!("{{ kind = \"regeneration\", chance = {number}, hit_points = {ranks:?} }}")
            }
            // From 100 on the number is the chance (and 100), under it the share less one.
            'L' if number >= 100 => format!(
                "{{ kind = \"deflect\", chance = {}, percent = {ranks:?} }}",
                number - 100
            ),
            'L' => format!(
                "{{ kind = \"deflect\", percent = {}, chance = {ranks:?} }}",
                number + 1
            ),
            _ => match (named(&CASTS, letter), named(&SUMMONS, letter)) {
                (Some(cast), _) => {
                    format!(
                        "{cast}, spell = \"{}\", chance = {ranks:?} }}",
                        spell(number.into())?
                    )
                }
                (None, Some(summon)) => format!(
                    "{{ kind = \"{summon}\", creature = \"{}\", percent = {ranks:?} }}",
                    creature(number)?
                ),
                (None, None) => return Err(unknown()),
            },
        });
    }
    if modifier.chars().count() != 1 {
        return Err(unknown());
    }
    if letter == 'f' {
        let bit = FLAGS.iter().find(|(c, _)| *c == sign).map(|(_, bit)| *bit);
        let flag = FLAG_BITS.iter().find(|(b, _)| Some(*b) == bit);
        let head = match (flag, named(&ABILITIES, sign)) {
            (Some((_, flag)), _) => format!("kind = \"flag\", flag = \"{flag}\""),
            (None, Some(ability)) => format!("kind = \"{ability}\""),
            (None, None) => return Err(unknown()),
        };
        return switched(&head, ranks);
    }
    if letter == 'w' {
        let head = match (sign, named(&SCHOOLS, sign)) {
            ('0', _) => "kind = \"receptive\"".to_owned(),
            ('1'..='5', _) => format!("kind = \"spell_immunity\", levels = [1, {sign}]"),
            // Dispel by an enemy alone.
            ('p', _) => format!(
                "kind = \"spell_immunity\", spells = [\"{}\"], hostile_caster = true",
                spell(35)?
            ),
            (_, Some(school)) => format!("kind = \"spell_immunity\", school = \"{school}\""),
            _ => {
                let of = (SPELLS.iter().find(|(c, _)| *c == sign)).ok_or_else(unknown)?;
                let names = (of.1.iter())
                    .map(|id| spell(*id).map(|key| quote(&key)))
                    .collect::<Result<Vec<_>, _>>()?;
                format!("kind = \"spell_immunity\", spells = [{}]", names.join(", "))
            }
        };
        return switched(&head, ranks);
    }
    if let Some(kind) = named(&SWITCHES, letter) {
        return switched(&format!("kind = \"{kind}\""), ranks);
    }
    if (letter, sign) == ('G', '=') {
        return switched("kind = \"guards_upgraded\"", ranks);
    }
    let how = match sign {
        '+' => "add",
        '%' => "percent",
        '=' => "set",
        _ => return Err(unknown()),
    };
    let kind = named(&AMOUNTS, letter).ok_or_else(unknown)?;
    Ok(format!("{{ kind = \"{kind}\", {how} = {ranks:?} }}"))
}

/// A switch's ranks: those with a 1, which follow each other (a 0 or a 2 leaves the creature as it is:
/// no row takes away what its creature has).
fn switched(head: &str, ranks: &[u8]) -> Result<String, String> {
    let on: Vec<usize> = (ranks.iter().enumerate())
        .filter_map(|(rank, v)| (*v == 1).then_some(rank))
        .collect();
    let (Some(first), Some(last)) = (on.first(), on.last()) else {
        return Err(format!("{head}: at no rank"));
    };
    if last - first + 1 != on.len() || ranks.iter().any(|v| *v > 2) {
        return Err(format!("{head}: ranks {ranks:?}"));
    }
    let until = if last + 1 == RANKS {
        String::new()
    } else {
        format!(", to_rank = {last}")
    };
    Ok(format!("{{ {head}, from_rank = {first}{until} }}"))
}
