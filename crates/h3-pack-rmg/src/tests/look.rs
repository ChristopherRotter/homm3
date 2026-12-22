//! The look's table (E30 T4d, RMG-AIM-047): its file's format, and whether the SoD pack's still
//! belongs to the statistics.

use h3_rmg::{
    LOOK_STATISTICS, LOOK_VERSION, LookFamily, LookFault, LookMeasure, LookStatistic, MapSize,
    NoTrace, Water, generate,
};

use super::generate::{choices, original, settings};
use super::*;

mod witness;

/// The synthetic table as written: a map by its hand-made numbers.
#[test]
fn the_synthetic_look_is_as_written() {
    let look = parse_look(SYNTHETIC_LOOK).unwrap().unwrap();
    assert_eq!(look.witness, 0x0123_4567_89AB_CDEF);
    let mut surface = [None; LOOK_STATISTICS];
    let mut under = surface;
    surface[LookStatistic::Density as usize] = Some(7_000);
    under[LookStatistic::RoadEnds as usize] = Some(700);
    let score = |size, levels: &[_]| {
        look.table.score(&LookMeasure {
            size,
            water: Water::None,
            levels: levels.to_vec(),
        })
    };
    // 1.96 deviations by a limit of two.
    assert_eq!(score(MapSize::Small, &[surface]).score, 980);
    // Small has no row under ground: the surface's 980 and the whole's 50 over 0.5 there, their
    // mean 540, 10 less and over 0.9; the family alone stays 980.
    assert_eq!(score(MapSize::Small, &[surface, under]).score, 1_077);
    // Medium has one, by a limit of 2.5: 784, by its scale 1 668, the levels' mean 1 324; the
    // families are nearer.
    let medium = score(MapSize::Medium, &[surface, under]);
    assert_eq!(medium.score, 1_460);
    let farthest = medium.farthest.map(|p| p.map(|p| (p.level, p.statistic)));
    let expected = [(0, LookStatistic::Density), (1, LookStatistic::RoadEnds)];
    assert_eq!(farthest, [Some(expected[0]), Some(expected[1]), None]);
    // Where every map of the group has it, one without is far; the first row may lack it.
    under[LookStatistic::RoadEnds as usize] = None;
    let place = |size| {
        let map = LookMeasure {
            size,
            water: Water::None,
            levels: vec![surface, under],
        };
        look.table.places(&map, 1)[LookStatistic::RoadEnds as usize].far
    };
    assert_eq!([MapSize::Medium, MapSize::Large].map(place), [0, 1_500]);
    assert_eq!(parse_look(""), Ok(None), "a pack without a table");
}

/// Text that is no table is refused, each with its reason.
#[test]
fn malformed_looks_are_refused() {
    let refused = |from: &str, to: &str| {
        assert!(SYNTHETIC_LOOK.contains(from), "{from}");
        parse_look(&SYNTHETIC_LOOK.replacen(from, to, 1)).unwrap_err()
    };
    let syntax = |e| matches!(e, RmgPackError::Syntax(_));
    assert!(syntax(refused("floor = 100", "flaw = 100")));
    assert!(syntax(refused("limit = 2000\n", "")));
    assert!(syntax(refused("\"surface\"", "\"sky\"")));
    let invalid = |e: RmgPackError| match e {
        RmgPackError::Invalid(e) => e,
        e => panic!("{e:?}"),
    };
    assert_eq!(
        invalid(refused("\"density\"", "\"beauty\"")),
        "the look's table: no statistic `beauty`"
    );
    let twice = format!(
        "{SYNTHETIC_LOOK}\n[[statistic]]\nname = \"density\"\nlevel = \"surface\"\nfloor = 1\n\
         limit = 1\nrarely = []\nquantiles = []\n"
    );
    assert_eq!(
        invalid(parse_look(&twice).unwrap_err()),
        "the look's table: `density` is given twice"
    );
    assert_eq!(
        invalid(refused("[100, 200, 300,", "[100, 200,")),
        "the look's table: `road_ends` has a row of 6 quantiles"
    );
    assert_eq!(
        invalid(refused("[0, 1000], [-50, 500]", "[-50, 500]")),
        "the look's table: 6 scales for 6 families and the whole"
    );
    assert_eq!(
        invalid(refused("0123456789abcdef", "none")),
        "the look's table: no witness `none`"
    );
    let version = refused("version = 1", "version = 0");
    assert_eq!(version, RmgPackError::Look(LookFault::Version(0)));
    assert_eq!(
        version.to_string(),
        format!("the look's table: for version 0 of the measure, not {LOOK_VERSION}")
    );
}

/// The SoD pack's table belongs to the statistics as they are: it has every one of them, and the
/// witnesses, maps of the original's, measure as when it was written. When this fails, a statistic
/// has changed: raise `LOOK_VERSION` if a table is out, and write the table again (the command:
/// `docs/epics/E30-log-guise.md`).
// covers: RMG-AIM-047
#[test]
fn the_packs_look_belongs_to_the_statistics() {
    let look = parse_look(SOD_LOOK).unwrap().unwrap();
    for (level, name) in ["surface", "underground"].into_iter().enumerate() {
        for s in LookStatistic::ALL {
            let has = SOD_LOOK.contains(&format!("name = \"{}\"\nlevel = \"{name}\"", s.name()));
            let should = level == 0 || s.family() != LookFamily::Coast;
            assert_eq!(has, should, "{} of the {name}", s.name());
        }
    }
    let (core, part) = original("base:faithful");
    assert_eq!(witness::witness(core, part), look.witness);
}

/// The packs' part has the table, outside its hash, and it judges an original map as an ordinary one;
/// the last pack's table judges, and one that does not parse is the packs' error.
#[test]
fn the_look_is_no_part_of_the_rmg_parts_hash() {
    let (core, part) = original("base:faithful");
    let look = parse_look(SOD_LOOK).unwrap().unwrap().table;
    assert_eq!(part.look(), Some(&look));
    let compiled = |base, sod| {
        let mut packs = ORIGINAL_PACKS;
        (packs[0].look, packs[2].look) = (base, sod);
        compile(&packs, "base:faithful")
    };
    let made = parse_look(SYNTHETIC_LOOK).unwrap().unwrap().table;
    for (base, sod, found) in [
        ("", "", None),
        (SYNTHETIC_LOOK, "", Some(&made)),
        (SYNTHETIC_LOOK, SOD_LOOK, Some(&look)),
    ] {
        let other = compiled(base, sod).unwrap();
        assert_eq!(other.look(), found);
        assert_eq!(other.content_hash(), part.content_hash());
    }
    let broken = compiled("", "version = 1");
    assert!(matches!(broken, Err(RmgPackError::Syntax(_))));
    let settings = settings(&choices(MapSize::Small, 2, 0));
    let map = generate(core, part, &settings, 7, &mut NoTrace).unwrap();
    assert!(look.score(&LookMeasure::new(&map)).score <= 1_000);
}
