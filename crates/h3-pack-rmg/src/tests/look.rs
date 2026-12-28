//! The look's table (E30 T4d, RMG-AIM-047): its file's format, and whether the SoD pack's still
//! belongs to the statistics.

use h3_rmg::{
    GenerateError, Generator, LOOK_STATISTICS, LOOK_VERSION, LookFamily, LookFault, LookMeasure,
    LookStatistic, MapSize, NoTrace, Water, generate,
};

use super::generate::{choices, original, settings};
use super::objective::by_default;
use super::*;

mod witness;

/// The synthetic table as written: a map by its hand-made numbers.
#[test]
fn the_synthetic_look_is_as_written() {
    let looks = parse_look(SYNTHETIC_LOOK).unwrap();
    let [look] = &looks[..] else {
        panic!("{}", looks.len());
    };
    let rule = look.rules.iter().next().unwrap();
    assert_eq!((rule.0.as_str(), rule.1), ("quirk.rmg.cosmetic", &true));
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
    assert_eq!(parse_look(""), Ok(Vec::new()), "a pack without a table");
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
        "{SYNTHETIC_LOOK}\n[[table.statistic]]\nname = \"density\"\nlevel = \"surface\"\nfloor = 1\n\
         limit = 1\nrarely = []\nquantiles = []\n"
    );
    assert_eq!(
        invalid(parse_look(&twice).unwrap_err()),
        "the look's table: `density` is given twice"
    );
    assert_eq!(
        invalid(refused("rmg.cosmetic", "rmg.beauty")),
        "the look's table: no quirk flag `quirk.rmg.beauty`"
    );
    // Another table is for the flag's other value, not for its own or for another flag's.
    let from = SYNTHETIC_LOOK.find("[[table]]").unwrap();
    let and = |rules: &str| {
        let other = SYNTHETIC_LOOK[from..].replacen("\"quirk.rmg.cosmetic\" = true", rules, 1);
        parse_look(&format!("{SYNTHETIC_LOOK}\n{other}"))
    };
    assert_eq!(and("\"quirk.rmg.cosmetic\" = false").unwrap().len(), 2);
    for rules in [
        "\"quirk.rmg.cosmetic\" = true",
        "\"quirk.rmg.delta_bound\" = false",
        "\"quirk.rmg.cosmetic\" = false, \"quirk.rmg.delta_bound\" = true",
    ] {
        assert_eq!(
            invalid(and(rules).unwrap_err()),
            "the look's table: two of them could suit one ruleset"
        );
    }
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

/// The game's profiles.
const PROFILES: [&str; 2] = ["base:faithful", "base:strict-fixed"];

/// The SoD pack's table for the rules of `core`.
fn table_of(core: &Ruleset) -> PackLook {
    let looks = parse_look(SOD_LOOK).unwrap();
    let mut suit = looks.into_iter().filter(|look| look.suits(core));
    let look = suit.next().unwrap();
    assert_eq!(suit.next(), None);
    look
}

/// The SoD pack's tables belong to the statistics as they are, one to each of the game's profiles:
/// each has every statistic, and the witnesses, maps of the original's, measure as when it was
/// written. When this fails, a statistic or a rule has changed: raise `LOOK_VERSION` if a table is
/// out and a statistic changed, and write the tables again (the command:
/// `docs/epics/E30-log-guise.md`).
// covers: RMG-AIM-047
#[test]
fn the_packs_look_belongs_to_the_statistics() {
    for (level, name) in ["surface", "underground"].into_iter().enumerate() {
        for s in LookStatistic::ALL {
            let of = format!("name = \"{}\"\nlevel = \"{name}\"", s.name());
            let should = level == 0 || s.family() != LookFamily::Coast;
            let has = SOD_LOOK.matches(&of).count();
            assert_eq!(has, 2 * usize::from(should), "{} of the {name}", s.name());
        }
    }
    let tables = PROFILES.map(|profile| {
        let (core, part) = original(profile);
        let look = table_of(core);
        assert_eq!(part.look(), Some(&look.table), "{profile}");
        assert_eq!(witness::witness(core, part), look.witness, "{profile}");
        look.table
    });
    assert_ne!(tables[0], tables[1]);
}

/// By each profile the limit of the default preset refuses about one in twenty of the original's own
/// maps: each profile's are judged by its own (the review of increment 4: by `faithful`'s table
/// alone four in five of `strict-fixed`'s small maps were refused).
// covers: RMG-AIM-047, RMG-AIM-049
#[test]
fn the_originals_maps_are_ordinary_by_either_profile() {
    let settings = settings(&choices(MapSize::Small, 2, 0));
    let above = PROFILES.map(|profile| {
        let (core, part) = original(profile);
        let table = part.look().unwrap();
        let maps = (0..20).map(|seed| {
            let map = generate(core, part, &settings, seed, &mut NoTrace).unwrap();
            table.score(&LookMeasure::new(&map)).score
        });
        maps.filter(|&score| score > 1_000).count()
    });
    assert!(above.iter().all(|&n| n <= 3), "{above:?} of 20");
}

/// The packs under `profile`, its `flag` not as it has it, which is `was`: rules between the profiles.
pub(super) fn flipped(flag: &str, profile: &str, was: bool) -> (Ruleset, RmgRuleset) {
    let flag = format!("\"{flag}\" = ");
    let base = h3_pack::BASE_CORE;
    assert_eq!(base.matches(&format!("{flag}{was}")).count(), 1);
    let base = base.replace(&format!("{flag}{was}"), &format!("{flag}{}", !was));
    let mut packs = ORIGINAL_PACKS;
    packs[0].core = &base;
    compile_with_core(&packs, profile).unwrap()
}

/// One in twenty is meant of every size: the original's small maps of one level differ more from each
/// other than larger ones, most of all those of many zones, and by one scale for all sizes twelve of
/// these eighty were refused.
// covers: RMG-AIM-048
#[test]
fn small_maps_have_a_scale_of_their_own() {
    let (core, part) = original(PROFILES[0]);
    let table = part.look().unwrap();
    let above = [5, 6].map(|players| {
        let settings = settings(&choices(MapSize::Small, players, 0));
        let maps = (0..40).map(|seed| {
            let map = generate(core, part, &settings, seed, &mut NoTrace).unwrap();
            table.score(&LookMeasure::new(&map)).score
        });
        maps.filter(|&score| score > 1_000).count()
    });
    assert!(above.iter().sum::<usize>() <= 4, "{above:?} of 40");
}

/// A ruleset between the profiles has no table where a flag that moves the look is not as its other
/// ones: a limit on the look is refused, none is not. Any other flag leaves the table.
// covers: RMG-AIM-047, RMG-AIM-049
#[test]
fn rules_no_table_is_of_have_none() {
    let rules = table_of(&original(PROFILES[0]).0).rules;
    assert!(!rules.is_empty());
    let base = settings(&choices(MapSize::Small, 2, 0));
    for (profile, was) in PROFILES.into_iter().zip([true, false]) {
        for flag in rules.keys() {
            let (core, part) = flipped(flag, profile, was);
            assert_eq!(part.look(), None, "{profile} without {flag}");
            let mut limited = base;
            let mut objectives = by_default(base).0;
            objectives.look = Some(1_000);
            limited.generator = Generator::Objective(objectives);
            let map = generate(&core, &part, &limited, 0, &mut NoTrace);
            assert_eq!(map, Err(GenerateError::NoLook));
        }
        let (_, part) = flipped("quirk.rmg.keymaster_colour_unset", profile, was);
        assert_eq!(part.look(), original(profile).1.look());
    }
}

/// The packs' part has the table, outside its hash, and it judges an original map as an ordinary one;
/// the last pack's table judges, and one that does not parse is the packs' error.
#[test]
fn the_look_is_no_part_of_the_rmg_parts_hash() {
    let (core, part) = original("base:faithful");
    let look = table_of(core).table;
    assert_eq!(part.look(), Some(&look));
    let compiled = |base, sod| {
        let mut packs = ORIGINAL_PACKS;
        (packs[0].look, packs[2].look) = (base, sod);
        compile(&packs, "base:faithful")
    };
    let made = parse_look(SYNTHETIC_LOOK).unwrap().remove(0).table;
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
