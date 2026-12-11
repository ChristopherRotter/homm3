use super::*;
use alloc::vec;

/// A shroud table: every mask piece 1 but the ones `pieces` set.
fn pieces(set: &[(u8, u8)]) -> String {
    let mut all = vec![1u8; MASKS];
    for &(mask, piece) in set {
        all[usize::from(mask)] = piece;
    }
    let list: Vec<String> = all.iter().map(ToString::to_string).collect();
    list.join(", ")
}

/// `n` DEF names `<stem>0.def` …
fn names(stem: &str, n: usize) -> String {
    let list: Vec<String> = (0..n).map(|i| format!("\"{stem}{i}.def\"")).collect();
    list.join(", ")
}

/// The `[map.heroes]` section: every list of its length.
fn heroes() -> String {
    format!(
        "[map.heroes]\nclasses = [{}]\nflags = [{}]\nboats = [{}]\nwaves = [{}]\nboat_flags = [{}]\ngroups = [0, 1, 2, 3, 4, 3, 2, 1]\n\n{WALK}",
        names("ah", HERO_CLASSES),
        names("af", COLOURS),
        names("ab", BOAT_TYPES),
        names("abm", BOAT_TYPES),
        names("abf", BOAT_TYPES * COLOURS),
    )
}

/// The `[map.walk]` section (E24 M2 T3a), as `base.toml`'s.
const WALK: &str = "[map.walk]\ngroups = [5, 6, 7, 8, 9, 8, 7, 6]\nframes = 8\nframe_ms = 50\npixels = [[8, 8, 8, 8], [10, 12, 10], [16, 16], []]\narrows = [8, 0, 0, 0, 8, 16, 16, 16, 17, 9, 1, 1, 1, 9, 17, 17, 18, 18, 10, 2, 2, 2, 10, 18, 19, 19, 19, 11, 3, 3, 3, 11, 12, 20, 20, 20, 12, 4, 4, 4, 5, 13, 21, 21, 21, 13, 5, 5, 6, 6, 14, 22, 22, 22, 14, 6, 7, 7, 7, 15, 23, 23, 23, 15]\n";

/// The `[map.owners]` and `[map.towns]` sections: a list of every faction's town pictures each.
fn owners_and_towns() -> String {
    format!(
        "[map.owners]\npalette = \"game.pal\"\nneutral = 63\nclasses = [17, 53, 98]\n\n[map.towns]\nvillage = [{}]\nfort = [{}]\ncapitol = [{}]\n",
        names("tv", FACTIONS),
        names("tf", FACTIONS),
        names("tc", FACTIONS),
    )
}

/// A table with `[map]`.
fn base(extra: &str) -> String {
    format!(
        r#"
[table]
id = "base"
depends = []

[map]
edge = "edg.def"
path = "adag.def"
road_offset = 16
cycle_ms = 200
frame_ms = 180
scroll_steps = [1, 2, 3]
scroll_ms = 70
poll_ms = 33

[map.shroud]
full = "tshrc.def"
edge = "tshre.def"
pieces = [{}]

{}

{}

[map.records]
loaded_as = [[219, 33]]
ownable = [53]
hole = 124

[map.minimap]
radar = "radar.def"
terrain = [8, 9]
owned = [53]
blocking = [134]
other = {{ frame = 1, scale = 0x3F800000, click = 0x3F800000 }}
sizes = [{{ size = 36, columns = [4], rows = [4], radar = {{ frame = 4, scale = 0x40800000, click = 0x40800000 }} }}]

[map.lists]
portraits = ["hps000kn.pcx"]
movement = {{ step = 100, round = 0, top = [2300, 2500, 2800], from = 23 }}
mana = {{ step = 5, round = 4, top = [116, 145, 170], from = 23 }}
towns = {{ empty = 0, selected = 1, fort = 2, village = 20, faction = 2, built = 1 }}

[map.status]
portraits = ["hpl000kn.pcx"]
town_list = 2
stack = 2
bonus = 3
skills = {{ top = 99, bottom = [0, 0, 1, 1] }}
thousands = 10000
halls = [11, 12, 13]
forts = [7, 8, 9]
asked = 3000

[map.status.date]
day = "newday.def"
weeks = ["newweek1.def", "newweek2.def"]
frames = [10, 4, 8]
step = 100
sound = "newday.wav"

[map.status.other]
step = 50
sand = 10
glass = 10

[map.turn]
asked = 3000
week = "newweek.wav"
month = "newmonth.wav"
deity = [42, 43]
town_days = 7
cover = "NewWeek.wav"
wait = 4000
covered = 9999999

[map.finds]
resources = "resour82.def"
artifacts = "artifact.def"
spells = "spellscr.def"
crests = "crest58.def"
luck = "ilck82.def"
morale = "imrl82.def"
skills = "pskill.def"
secondary = "secsk82.def"
creatures = "twcrport.def"
gold = "resource.def"
halls = ["hallcstl.def"]
experience = 1000
found_ms = 5000
dissolve = [192, 160, 224, 224]
dissolve_ms = 65
pickups = ["pickup01.wav"]
killfade = "killfade.wav"
artifact_skills = [[7, 2, 0, 0, 0]]
mine_income = [2, 1, 2, 1, 1, 1, 1000]

[[terrain]]
code = 0
def = "dirttl.def"

[[terrain]]
code = 8
def = "watrtl.def"
cycles = [[229, 240], [242, 253]]

[[river]]
code = 1
def = "clrrvr.def"

[[road]]
code = 3
def = "cobbrd.def"
{extra}"#,
        pieces(&[(0, 34), (1, 133), (2, 0)]),
        heroes(),
        owners_and_towns(),
    )
}

fn table(id: &str, depends: &[&str], extra: &str) -> String {
    let depends: Vec<String> = depends.iter().map(|d| format!("\"{d}\"")).collect();
    format!(
        "[table]\nid = \"{id}\"\ndepends = [{}]\n{extra}",
        depends.join(", ")
    )
}

fn files(texts: &[String]) -> Vec<TableFile> {
    texts.iter().map(|t| parse(t).unwrap()).collect()
}

#[test]
fn loads_a_selection_dependencies_first() {
    let ab = table(
        "ab",
        &["base"],
        "[[river]]\ncode = 4\ndef = \"lavrvr.def\"\ncycles = [[240, 248]]\n",
    );
    let files = files(&[ab, base("")]);
    let tables = load(&files, "ab").unwrap();
    assert_eq!(tables.order, ["base", "ab"]);
    assert_eq!(tables.map.edge, "edg.def");
    assert_eq!(tables.map.road_offset, 16);
    assert_eq!((tables.map.cycle_ms, tables.map.frame_ms), (200, 180));
    assert_eq!(
        (
            &tables.map.scroll_steps[..],
            tables.map.scroll_ms,
            tables.map.poll_ms
        ),
        (&[1, 2, 3][..], 70, 33)
    );
    assert_eq!(
        tables
            .layer(Layer::Terrain)
            .keys()
            .copied()
            .collect::<Vec<_>>(),
        [0, 8]
    );
    assert_eq!(tables.terrains[&8].cycles, [[229, 240], [242, 253]]);
    assert_eq!(
        tables
            .layer(Layer::River)
            .keys()
            .copied()
            .collect::<Vec<_>>(),
        [1, 4]
    );
    assert_eq!(tables.layer(Layer::Road)[&3].def, "cobbrd.def");
    // The base alone leaves the expansion's river out.
    assert_eq!(load(&files, "base").unwrap().rivers.len(), 1);
    // A table two others build on loads once.
    let diamond = self::files(&[
        table("top", &["b", "c"], ""),
        table("b", &["base"], ""),
        table("c", &["base"], ""),
        base(""),
    ]);
    assert_eq!(
        load(&diamond, "top").unwrap().order,
        ["base", "b", "c", "top"]
    );
}

/// A need's name, what it is, its layer and frames.
type Need<'a> = (&'a str, &'a str, Option<(Layer, u8)>, usize);

#[test]
fn every_def_with_the_frames_the_view_draws() {
    let tables = load(&files(&[base("")]), "base").unwrap();
    let defs = tables.defs();
    let needs: Vec<Need<'_>> = defs
        .iter()
        .map(|n| (n.name.as_str(), n.what.as_str(), n.layer, n.frames))
        .collect();
    // The heroes' and boats' DEFs after the rest, each drawn in the facings' five groups.
    let heroes = HERO_CLASSES + COLOURS + 2 * BOAT_TYPES + BOAT_TYPES * COLOURS;
    // Then the towns' pictures, one frame of one group each (E24 M1 T5b1); since E24 M4 T6 (the
    // reviewer's R6-2) the finds' ten pictures, each with the frames its types draw (no asks'
    // here: no monster's attack).
    let towns = 9 + heroes + 3 * FACTIONS;
    assert_eq!(needs.len(), towns + 10);
    assert_eq!(
        needs[towns..],
        [
            ("resour82.def", "find resources", None, 7),
            ("artifact.def", "find artifacts", None, 8),
            ("spellscr.def", "find spells", None, 1),
            ("crest58.def", "find crests", None, COLOURS),
            ("ilck82.def", "find luck", None, 5),
            ("imrl82.def", "find morale", None, 5),
            ("pskill.def", "find skills", None, 6),
            ("secsk82.def", "find secondary", None, 1),
            ("twcrport.def", "find creatures", None, 1),
            ("resource.def", "find gold", None, 7),
        ]
    );
    // The shipped tables': a monster's attack too, the last artifact the tables name its own.
    let text = include_str!("../../../../map/assets/base.toml");
    let shipped = load(&[parse(text).unwrap()], "base").unwrap();
    let frames = |what: &str| {
        shipped
            .defs()
            .into_iter()
            .find(|n| n.what == what)
            .map(|n| (n.name, n.frames))
    };
    assert_eq!(frames("attacking"), Some(("avwattak.def".into(), 1)));
    assert_eq!(frames("find artifacts"), Some(("artifact.def".into(), 135)));
    let needs = &needs[..towns];
    assert!(defs[..9].iter().all(|n| n.groups == 1));
    assert!(defs[..9].iter().all(|n| n.walking.is_empty()));
    // Each also in a step's walking groups 5 to 9, 8 frames each (E24 M2 T3b).
    assert!(
        defs[9..9 + heroes]
            .iter()
            .all(|n| n.groups == 5 && n.frames == 1 && n.walking == (5..10) && n.walk_frames == 8)
    );
    assert!(
        defs[9 + heroes..towns]
            .iter()
            .all(|n| n.groups == 1 && n.frames == 1 && n.walking.is_empty())
    );
    assert!(
        defs[towns..]
            .iter()
            .all(|n| n.groups == 1 && n.walking.is_empty())
    );
    assert_eq!(
        [&needs[9 + heroes], needs.last().unwrap()],
        [
            &("tv0.def", "town village 0", None, 1),
            &("tc8.def", "town capitol 8", None, 1)
        ]
    );
    let ends = [&needs[9], &needs[8 + heroes]];
    assert_eq!(
        ends,
        [
            &("ah0.def", "hero 0", None, 1),
            &("abf23.def", "boat flag 23", None, 1)
        ]
    );
    assert_eq!(needs[9 + HERO_CLASSES].1, "hero flag 0");
    assert_eq!(
        needs[..9],
        [
            ("dirttl.def", "terrain 0", Some((Layer::Terrain, 0)), 1),
            ("watrtl.def", "terrain 8", Some((Layer::Terrain, 8)), 1),
            ("clrrvr.def", "river 1", Some((Layer::River, 1)), 1),
            ("cobbrd.def", "road 3", Some((Layer::Road, 3)), 1),
            ("edg.def", "edge", None, EDGE_FRAMES),
            ("tshrc.def", "full shroud", None, FULL_FRAMES),
            ("tshre.def", "edge shroud", None, 34),
            ("adag.def", "path", None, PATH_FRAMES),
            ("radar.def", "minimap box", None, 5),
        ]
    );
    let names: Vec<String> = tables
        .names()
        .into_iter()
        .filter(|n| !n.starts_with('A') && !n.starts_with('T'))
        .collect();
    assert_eq!(
        names,
        [
            "CLRRVR.DEF",
            "COBBRD.DEF",
            "CREST58.DEF",
            "DIRTTL.DEF",
            "EDG.DEF",
            "ILCK82.DEF",
            "IMRL82.DEF",
            "PSKILL.DEF",
            "RADAR.DEF",
            "RESOUR82.DEF",
            "RESOURCE.DEF",
            "SECSK82.DEF",
            "SPELLSCR.DEF",
            "WATRTL.DEF"
        ]
    );
}

#[test]
fn the_shrouds_pieces() {
    let shroud = Shroud {
        full: "tshrc.def".to_string(),
        edge: "tshre.def".to_string(),
        pieces: (0..=255)
            .map(|m| match m {
                0 => 1,
                1 => 5,
                2 => 3,
                3 => 103,
                4 => 0,
                5 => 34,
                6 => 133,
                8 => 100,
                255 => 0,
                _ => 2,
            })
            .collect(),
    };
    let edge = |frame, mirror| ShroudPiece::Edge { frame, mirror };
    // v of 1 or 5 on an odd x takes v + 1; v of 3 on an odd y takes 4; the frame is v − 1.
    assert_eq!(shroud.piece(0, 2, 2), edge(0, false));
    assert_eq!(shroud.piece(0, 3, 2), edge(1, false));
    assert_eq!(shroud.piece(1, 1, 0), edge(5, false));
    assert_eq!(shroud.piece(1, 0, 1), edge(4, false));
    assert_eq!(shroud.piece(2, 1, 0), edge(2, false));
    assert_eq!(shroud.piece(2, 0, 1), edge(3, false));
    assert_eq!(shroud.piece(3, 0, 1), edge(3, true));
    // An entry 0 is the full piece (the original's table: the mask 255 only); 100 no frame.
    assert_eq!(shroud.piece(4, 1, 0), ShroudPiece::Full(1));
    assert_eq!(shroud.piece(8, 0, 0), ShroudPiece::None);
    assert_eq!(shroud.piece(5, 0, 0), edge(33, false));
    assert_eq!(shroud.piece(6, 1, 1), edge(32, true));
    assert_eq!(shroud.piece(7, 0, 0), edge(1, false));
    // The full piece: ((85 x xor 85 y) div 64) and 3.
    for (x, y, frame) in [
        (0, 0, 0),
        (1, 0, 1),
        (2, 0, 2),
        (3, 0, 3),
        (1, 1, 0),
        (4, 0, 1),
        (4, 1, 0),
    ] {
        assert_eq!(
            shroud.piece(ALL_HIDDEN, x, y),
            ShroudPiece::Full(frame),
            "({x}, {y})"
        );
    }
    assert_eq!(shroud.edge_frames(), 34);
    let none = Shroud {
        pieces: vec![0; MASKS],
        ..shroud
    };
    assert_eq!(none.edge_frames(), 0);
}

#[test]
fn refuses_what_breaks_the_format() {
    let check = |texts: &[String], top: &str, expected: TableError, message: &str| {
        let err = load(&files(texts), top).unwrap_err();
        assert_eq!(err, expected);
        assert_eq!(err.to_string(), message);
    };
    check(
        &[base(""), base("")],
        "base",
        TableError::DuplicateTable("base".to_string()),
        "two tables have the id `base`",
    );
    check(
        &[base("")],
        "sod",
        TableError::UnknownTable("sod".to_string()),
        "no table has the id `sod`",
    );
    check(
        &[table("a", &["b"], ""), table("b", &["a"], "")],
        "a",
        TableError::Cycle("a".to_string()),
        "the dependencies go round through `a`",
    );
    check(
        &[table("a", &[], "")],
        "a",
        TableError::Map(0),
        "0 tables of the selection hold [map], not one",
    );
    let both = base("").replace("id = \"base\"", "id = \"ab\"\n");
    check(
        &[
            base(""),
            both.replace("depends = []", "depends = [\"base\"]"),
        ],
        "ab",
        TableError::Map(2),
        "2 tables of the selection hold [map], not one",
    );
    check(
        &[base("[[river]]\ncode = 1\ndef = \"icyrvr.def\"\n")],
        "base",
        TableError::DuplicateCode("river 1".to_string()),
        "`river 1` is defined twice",
    );
    check(
        &[base("[[road]]\ncode = 0\ndef = \"dirtrd.def\"\n")],
        "base",
        entry("road 0", "code 0 is none"),
        "`road 0`: code 0 is none",
    );
    check(
        &[base("[[terrain]]\ncode = 1\ndef = \"sandtl.pcx\"\n")],
        "base",
        entry("terrain 1", "`sandtl.pcx` is not a .DEF name"),
        "`terrain 1`: `sandtl.pcx` is not a .DEF name",
    );
    check(
        &[base(
            "[[terrain]]\ncode = 7\ndef = \".def\"\ncycles = [[1, 2]]\n",
        )],
        "base",
        entry("terrain 7", "`.def` is not a .DEF name"),
        "`terrain 7`: `.def` is not a .DEF name",
    );
    check(
        &[base(
            "[[terrain]]\ncode = 7\ndef = \"lavatl.def\"\ncycles = [[254, 246]]\n",
        )],
        "base",
        entry("terrain 7", "a cycle's first entry is after its last"),
        "`terrain 7`: a cycle's first entry is after its last",
    );
    check(
        &[base(
            "[[road]]\ncode = 1\ndef = \"dirtrd.def\"\ncycles = [[1, 2]]\n",
        )],
        "base",
        entry("road 1", "a road's palette does not cycle"),
        "`road 1`: a road's palette does not cycle",
    );
    for (field, what) in [
        ("edge = \"edg.def\"", "edge"),
        ("full = \"tshrc.def\"", "full shroud"),
        ("edge = \"tshre.def\"", "edge shroud"),
        ("path = \"adag.def\"", "path"),
    ] {
        let bad = base("").replacen(field, &field.replace(".def", ".pcx"), 1);
        let err = load(&files(&[bad]), "base").unwrap_err();
        assert!(
            matches!(&err, TableError::Entry(w, _) if w == what),
            "{field}: {err}"
        );
    }
    let short = base("").replacen("pieces = [", "pieces = [1, ", 1);
    check(
        &[short],
        "base",
        entry("shroud", "257 pieces, not one per mask (256)"),
        "`shroud`: 257 pieces, not one per mask (256)",
    );
    // The heroes' and boats' lists: one entry per class, colour, type, type and colour, facing.
    for (list, what, want) in [
        ("classes = [", "heroes", HERO_CLASSES),
        ("flags = [", "hero flags", COLOURS),
        ("boats = [", "boats", BOAT_TYPES),
        ("waves = [", "waves", BOAT_TYPES),
        ("boat_flags = [", "boat flags", BOAT_TYPES * COLOURS),
        ("groups = [", "groups", FACINGS),
    ] {
        let one = if list.starts_with("groups") {
            "0, "
        } else {
            "\"x.def\", "
        };
        let long = base("").replacen(&format!("\n{list}"), &format!("\n{list}{one}"), 1);
        let rule = format!("{} entries, not {want}", want + 1);
        check(
            &[long],
            "base",
            entry(what, &rule),
            &format!("`{what}`: {rule}"),
        );
    }
    // The owners' palette and the towns' lists (E24 M1 T5b1): one picture per faction.
    let def = base("").replacen("\"game.pal\"", "\"game.def\"", 1);
    check(
        &[def],
        "base",
        entry("owners' palette", "`game.def` is not a .PAL name"),
        "`owners' palette`: `game.def` is not a .PAL name",
    );
    for (list, what) in [
        ("village = [", "villages"),
        ("fort = [", "forts"),
        ("capitol = [", "capitols"),
    ] {
        let long = base("").replacen(&format!("\n{list}"), &format!("\n{list}\"x.def\", "), 1);
        let rule = format!("{} entries, not {FACTIONS}", FACTIONS + 1);
        check(
            &[long],
            "base",
            entry(what, &rule),
            &format!("`{what}`: {rule}"),
        );
    }
    let neutral = base("").replacen("neutral = 63", "neutral = 248", 1);
    check(
        &[neutral],
        "base",
        entry(
            "owners",
            "the neutral entry 248 leaves no room for 8 colours",
        ),
        "`owners`: the neutral entry 248 leaves no room for 8 colours",
    );
    let town = base("").replacen("\"tf2.def\"", "\"tf2.pcx\"", 1);
    check(
        &[town],
        "base",
        entry("town fort 2", "`tf2.pcx` is not a .DEF name"),
        "`town fort 2`: `tf2.pcx` is not a .DEF name",
    );
    let pcx = base("").replacen("\"ab1.def\"", "\"ab1.pcx\"", 1);
    check(
        &[pcx],
        "base",
        entry("boat 1", "`ab1.pcx` is not a .DEF name"),
        "`boat 1`: `ab1.pcx` is not a .DEF name",
    );
    // The scroll's steps (E24 M2 T2): one per speed, each at least a tile; a poll's time.
    for steps in ["[1, 2]", "[1, 2, 3, 4]", "[0, 2, 3]"] {
        let bad = base("").replacen(
            "scroll_steps = [1, 2, 3]",
            &format!("scroll_steps = {steps}"),
            1,
        );
        check(
            &[bad],
            "base",
            entry(
                "scroll_steps",
                "one step of at least a tile per scroll speed (3)",
            ),
            "`scroll_steps`: one step of at least a tile per scroll speed (3)",
        );
    }
    check(
        &[base("").replacen("poll_ms = 33", "poll_ms = 0", 1)],
        "base",
        entry("poll_ms", "a poll every 0 ms"),
        "`poll_ms`: a poll every 0 ms",
    );
    // The lists (E24 M3 T4a): portraits, the bars' rules.
    check(
        &[base("").replacen("portraits = [\"hps000kn.pcx\"]", "portraits = []", 1)],
        "base",
        entry("lists", "no portraits"),
        "`lists`: no portraits",
    );
    // The status window (E24 M3 T5b1): its portraits.
    check(
        &[base("").replacen("portraits = [\"hpl000kn.pcx\"]", "portraits = []", 1)],
        "base",
        entry("status", "no portraits"),
        "`status`: no portraits",
    );
    // The walk (E24 M2 T3a): a group per direction, frames and their time, per hero speed pixels
    // summing to one tile, or none.
    let walk = |from: &str, to: &str| base("").replacen(from, to, 1);
    check(
        &[walk("groups = [5, 6, 7, 8, 9, 8, 7, 6]", "groups = [5, 6]")],
        "base",
        entry("walk groups", "2 entries, not 8"),
        "`walk groups`: 2 entries, not 8",
    );
    for (from, to) in [
        ("frames = 8", "frames = 0"),
        ("frame_ms = 50", "frame_ms = 0"),
    ] {
        check(
            &[walk(from, to)],
            "base",
            entry("walk", "no frames, or frames of 0 ms"),
            "`walk`: no frames, or frames of 0 ms",
        );
    }
    let rule = "one list per hero speed (4), each of positive pixels summing to one tile, or empty";
    for pixels in [
        "[[8, 8, 8, 8], [10, 12, 10], [16, 16]]",
        "[[8, 8, 8, 8], [10, 12, 10], [16, 15], []]",
        "[[8, 8, 8, 8], [10, 12, 10], [32, 0], []]",
    ] {
        let bad = walk(
            "pixels = [[8, 8, 8, 8], [10, 12, 10], [16, 16], []]",
            &format!("pixels = {pixels}"),
        );
        check(
            &[bad],
            "base",
            entry("walk pixels", rule),
            &format!("`walk pixels`: {rule}"),
        );
    }
}

#[test]
fn the_facings_groups() {
    let tables = load(&files(&[base("")]), "base").unwrap();
    assert_eq!(tables.map.heroes.drawn_groups(), 5);
    let none = HeroArt {
        groups: vec![],
        ..tables.map.heroes
    };
    assert_eq!(none.drawn_groups(), 0);
    // A step's walking groups 5 to 9 (E24 M2 T3b).
    assert_eq!(tables.map.walk.drawn_groups(), 5..10);
    let still = WalkArt {
        groups: vec![],
        ..tables.map.walk
    };
    assert!(still.drawn_groups().is_empty());
}

#[test]
fn refuses_what_is_not_a_table() {
    for text in [
        "not toml",
        "[table]\nid = \"a\"\ndepends = []\n[battle]\n",
        "[table]\nid = \"a\"\n",
    ] {
        let err = parse(text).unwrap_err();
        assert!(matches!(err, TableError::Syntax(_)), "{text}");
        assert!(err.to_string().starts_with("not a table: "));
    }
}

#[test]
fn the_owners_entries_and_the_towns_pictures() {
    let tables = load(&files(&[base("")]), "base").unwrap();
    let owners = &tables.map.owners;
    // An owned class's flag pixels: entry 63 without an owner, 64 + the colour with one.
    assert_eq!(owners.entry(53, None), Some(63));
    assert_eq!(owners.entry(17, Some(0)), Some(64));
    assert_eq!(owners.entry(98, Some(7)), Some(71));
    // Every other class's are skipped.
    assert_eq!(owners.entry(54, Some(2)), None);
    let towns = &tables.map.towns;
    let bit = |id: u32| 1u64 << id;
    assert_eq!(towns.picture(0, 0), Some("tv0.def"));
    assert_eq!(towns.picture(8, bit(10) | bit(5)), Some("tv8.def"));
    for building in [FORT, CITADEL, CASTLE] {
        assert_eq!(towns.picture(3, bit(building)), Some("tf3.def"));
    }
    assert_eq!(towns.picture(4, bit(FORT) | bit(CAPITOL)), Some("tc4.def"));
    assert_eq!(towns.picture(4, bit(CAPITOL)), Some("tc4.def"));
    // A faction past the lists has none.
    assert_eq!(towns.picture(9, 0), None);
    assert_eq!(towns.picture(u32::MAX, bit(FORT)), None);
}
