//! HotA's battlefields and obstacles (E34 M2 T2c3b; survey `E34-hota.md` §1.7, HT-29): the three
//! special battlefields (`subterr0` to `-2`: Cracked Ice, Dunes, Fields of Glory) with the grounds of
//! the map they are fought on, and the obstacle types of `HotA.dat`'s `sobst091` to `-141` (usual
//! ones) and `lobst034` to `-042` (absolute ones), numbered after the game's.
//!
//! An obstacle's two masks are the terrains and the special battlefields it appears on, by bit. The
//! last twelve usual ones have neither: no battle starts with one (their pictures' names, `ob_ex…`
//! by ground, suggest what a detonation leaves), so they are left out. So is a type of the game's
//! own terrains (`sobst092`, on rough): there HotA's code takes every new type out of the draw
//! (0x10186420 for the usual ones, 0x101880E0 for the absolute ones), so none ever stands on them.
//!
//! The draw itself is not HotA's yet: it takes a type's number among the game's 125 on the game's
//! grounds, and among the ground's own types alone on its new ones; the engine draws among the
//! ruleset's whole list and passes over those of another ground (`BAT-STUB-25`'s sampler). The same
//! types stand with the same chances, but not the layout HotA gives the tile.
// stub: HTA-STUB-8

use std::fmt::Write as _;

use super::numbers::Numbers;
use super::pack::ID;
use super::sources::Dat;
use crate::battlefields::{hex, offset};
use crate::{key_of, quote};

/// The special battlefields, by the game's field number: `subterr0` is the first.
const FIELDS: std::ops::Range<usize> = 11..14;
/// The object class of the special grounds, by subclass from 0 in `edobjts.txt`.
const GROUND_CLASS: u32 = 141;
/// The bits of the game's own terrains, where no new type is drawn.
const GAME_TERRAINS: i32 = 0x3FF;
/// The usual obstacles.
const USUAL: std::ops::RangeInclusive<usize> = 91..=141;
/// The absolute obstacles.
const ABSOLUTE: std::ops::RangeInclusive<usize> = 34..=42;
/// The hexes of the field.
const FIELD: i32 = 17 * 11;

/// The texts the battlefields give.
#[derive(Debug)]
pub struct Texts {
    /// The `[[battlefield]]` and `[[obstacle]]` rows of `battle.toml`.
    pub battle: String,
    /// The grounds of `adventure.toml`.
    pub grounds: String,
}

/// The battlefields, the obstacles and the grounds.
///
/// # Errors
/// An obstacle's numbers not as expected, or a mask's bit without a terrain or battlefield.
pub fn write(dat: &Dat<'_>, numbers: &Numbers) -> Result<Texts, String> {
    let mut battle = String::new();
    let mut grounds =
        "\n# HT-29: the grounds of HotA's special battlefields. What else they do, if \
                       anything, is not read\n# (E34 M4).\n"
            .to_owned();
    let mut fields = Vec::new();
    for subclass in 0..FIELDS.len() {
        let name = dat.name(&format!("subterr{subclass}"), 1)?;
        let key = key_of(&name);
        let _ = write!(
            battle,
            "\n[[battlefield]]\nid = \"{key}\"\nown_obstacles = true\n"
        );
        let _ = write!(
            grounds,
            "\n# original class {GROUND_CLASS} subclass {subclass}\n[[object_type]]\nid = \"{key}\"\n\
             name = {}\nvisit = \"enter\"\nfrom_above = true\nground = {{ battlefield = \"{key}\" }}\n",
            quote(&name)
        );
        fields.push(key);
    }
    let places = Places { numbers, fields };
    for number in USUAL {
        let entry = format!("sobst{number:03}");
        let rows = dat.rows(&entry, 7)?;
        let shifts = dat.rows(&entry, 8)?;
        let (Some([terrains, fields, height, width, count, _]), [blocked]) =
            (column(&rows), shifts.as_slice())
        else {
            return Err(format!("{entry}: {rows:?}, {shifts:?}"));
        };
        if usize::try_from(count) != Ok(blocked.len()) {
            return Err(format!("{entry}: {count} hexes, not {}", blocked.len()));
        }
        let terrains = terrains & !GAME_TERRAINS;
        if terrains == 0 && fields == 0 {
            continue;
        }
        let cells = blocked
            .iter()
            .map(|&o| i16::try_from(o).map(offset))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("{entry}: {e}"))?;
        let _ = write!(
            battle,
            "\n[[obstacle]]\nid = \"obstacle_{number}\"\n{}width = {width}\nheight = {height}\n\
             blocked = [{}]\n",
            places.of(&entry, terrains, fields)?,
            cells.join(", ")
        );
    }
    for number in ABSOLUTE {
        let entry = format!("lobst{number:03}");
        let rows = dat.rows(&entry, 7)?;
        let hexes: Vec<i32> = dat.rows(&entry, 8)?.concat();
        let Some([terrains, fields, _, _]) = column(&rows) else {
            return Err(format!("{entry}: {rows:?}"));
        };
        if hexes.iter().any(|h| !(0..FIELD).contains(h)) {
            return Err(format!("{entry}: hexes {hexes:?}"));
        }
        let cells: Vec<String> = hexes.into_iter().map(hex).collect();
        let _ = write!(
            battle,
            "\n[[obstacle]]\nid = \"absolute_{number}\"\n{}absolute = true\nblocked = [{}]\n",
            places.of(&entry, terrains & !GAME_TERRAINS, fields)?,
            cells.join(", ")
        );
    }
    Ok(Texts { battle, grounds })
}

/// The rows of one number each as an array.
fn column<const N: usize>(rows: &[Vec<i32>]) -> Option<[i32; N]> {
    let values = rows.iter().map(|r| match r.as_slice() {
        [value] => Some(*value),
        _ => None,
    });
    values.collect::<Option<Vec<_>>>()?.try_into().ok()
}

/// Where the obstacles' masks lead.
struct Places<'a> {
    numbers: &'a Numbers,
    /// The keys of HotA's battlefields, from the first of [`FIELDS`].
    fields: Vec<String>,
}

impl Places<'_> {
    /// The `terrains` and `battlefields` lines of an obstacle.
    fn of(&self, entry: &str, terrains: i32, fields: i32) -> Result<String, String> {
        let bits = |mask: i32| (0..31).filter(move |b| mask >> b & 1 == 1);
        let mut out = String::new();
        let keys = bits(terrains)
            .map(|b| Ok(quote(&self.numbers.reference("terrain", b, ID)?)))
            .collect::<Result<Vec<_>, String>>()?;
        if !keys.is_empty() {
            let _ = writeln!(out, "terrains = [{}]", keys.join(", "));
        }
        let keys = bits(fields)
            .map(|b| {
                let own = usize::try_from(b).ok();
                let own = own.and_then(|b| b.checked_sub(FIELDS.start));
                (own.and_then(|b| self.fields.get(b)).map(|key| quote(key)))
                    .ok_or_else(|| format!("{entry}: battlefield {b} is not HotA's"))
            })
            .collect::<Result<Vec<_>, String>>()?;
        if !keys.is_empty() {
            let _ = writeln!(out, "battlefields = [{}]", keys.join(", "));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::dat::tests::build;
    use super::*;

    /// The entries' strings 1, 7 and 8, by key.
    fn entries() -> Vec<(String, [String; 3])> {
        let mut out = Vec::new();
        for i in 0..3 {
            let name = format!("Field {i}");
            out.push((format!("subterr{i}"), [name, String::new(), String::new()]));
        }
        for n in USUAL {
            let (terrains, fields) = match n {
                91 => (3 << 10, 0),
                92 => (0, 1 << 12 | 1 << 13),
                // The game's own ground alone.
                93 => (1 << 5, 0),
                _ => (0, 0),
            };
            let numbers = format!("{terrains} # t\r\n{fields}\r\n2\r\n3\r\n3\r\n0\r\n");
            let shifts = "# hexes\r\n1 2 -16\r\n".to_owned();
            out.push((format!("sobst{n:03}"), [String::new(), numbers, shifts]));
        }
        for n in ABSOLUTE {
            let numbers = "1025\r\n0\r\n10\r\n20\r\n".to_owned();
            let hexes = "72 90\r\n91\r\n".to_owned();
            out.push((format!("lobst{n:03}"), [String::new(), numbers, hexes]));
        }
        out
    }

    fn run(entries: &[(String, [String; 3])]) -> Result<Texts, String> {
        let strings: Vec<[&str; 9]> = (entries.iter())
            .map(|(_, [name, numbers, hexes])| ["", name, "", "", "", "", "", numbers, hexes])
            .collect();
        let specs: Vec<_> = (entries.iter().zip(&strings))
            .map(|((key, _), s)| (key.as_str(), "", s.as_slice(), None, &[][..]))
            .collect();
        let bytes = build(&specs);
        let below: String = (0..12)
            .map(|t| format!("[[terrain]]\nid = \"t{t}\"\n"))
            .collect();
        write(&Dat::read(&bytes)?, &Numbers::of(&[("base", &below)])?)
    }

    #[test]
    fn the_obstacles_are_placed_by_their_masks() {
        let texts = run(&entries()).unwrap();
        let file: toml::Table = texts.battle.parse().unwrap();
        assert_eq!(file["battlefield"][2]["id"].as_str(), Some("field_2"));
        let obstacles = file["obstacle"].as_array().unwrap();
        // The usual ones without a place are left out.
        assert_eq!(obstacles.len(), 2 + 9);
        assert_eq!(
            obstacles[0].to_string(),
            "{ blocked = [[1, 0], [2, 0], [1, -1]], height = 2, id = \"obstacle_91\", \
             terrains = [\"base:t10\", \"base:t11\"], width = 3 }"
        );
        let fields = obstacles[1]["battlefields"].to_string();
        assert_eq!(fields, "[\"field_1\", \"field_2\"]");
        assert_eq!(
            obstacles[2].to_string(),
            "{ absolute = true, blocked = [[4, 4], [5, 5], [6, 5]], id = \"absolute_34\", \
             terrains = [\"base:t10\"] }"
        );
        let grounds: toml::Table = texts.grounds.parse().unwrap();
        let ground = &grounds["object_type"][1]["ground"];
        assert_eq!(ground.to_string(), "{ battlefield = \"field_1\" }");
    }

    #[test]
    fn numbers_not_as_expected_are_refused() {
        let error = |key: &str, i: usize, text: &str| {
            let mut entries = entries();
            let entry = entries.iter_mut().find(|(k, _)| k == key).unwrap();
            text.clone_into(&mut entry.1[i]);
            run(&entries).unwrap_err()
        };
        let six = |mask: &str, count: u8| format!("{mask}\r\n2\r\n3\r\n{count}\r\n0\r\n");
        assert_eq!(
            error("sobst091", 1, "1\r\n2\r\n"),
            "sobst091: [[1], [2]], [[1, 2, -16]]"
        );
        assert_eq!(
            error("sobst091", 1, &six("1024\r\n0", 2)),
            "sobst091: 2 hexes, not 3"
        );
        assert_eq!(
            error("sobst091", 1, &six("0\r\n4", 3)),
            "sobst091: battlefield 2 is not HotA's"
        );
        assert!(error("sobst091", 1, &six("4096\r\n0", 3)).contains("terrain"));
        assert!(error("sobst091", 2, "1 2 99999\r\n").starts_with("sobst091: "));
        assert_eq!(error("lobst034", 1, "1 2\r\n"), "lobst034: [[1, 2]]");
        assert_eq!(error("lobst034", 2, "187\r\n"), "lobst034: hexes [187]");
    }
}
