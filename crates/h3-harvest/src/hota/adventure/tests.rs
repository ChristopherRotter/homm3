//! The map part's harvest on synthetic tables, neutral names.

use super::super::dat::tests::build;
use super::super::lod::tests::hashed;
use super::*;

const LEVEL: &str = "30 # chance\r\n0 1 0 -1 -1 -1 -1 # types\r\n5 6 7 0 0 0 0\r\n50\r\n\
                     0 2 0 0 0 0 100\r\n0 1 0 2\r\n1 # reward\r\n3\r\n";
const NEVER: &str = "0\r\n0 -1 -1 -1 -1 -1 -1\r\n5 0 0 0 0 0 0\r\n0\r\n0 0 0 0 0 0 0\r\n0 0 0 0\r\n\
                     -1\r\n0\r\n";

struct Case {
    /// The strings of an entry that differ from the usual, by key and index.
    texts: BTreeMap<(String, usize), String>,
    objects: String,
    aggression: &'static str,
}

fn case() -> Case {
    let mut texts = BTreeMap::new();
    let mut text = |key: String, i: usize, text: &str| texts.insert((key, i), text.to_owned());
    let names = "Not Used\r\nCave\r\nCave\r\n";
    text("newdwellings0".to_owned(), 7, names);
    let rows = "-1 -1 # 88 Not Used\r\n1 80 # 89 Cave (wide)\r\n1 80 # 90 Cave\r\n";
    text("newdwellings0".to_owned(), 8, rows);
    for bank in BANKS {
        text(format!("crbank{bank}"), 1, &format!("Vault {bank}"));
        let numbers = format!("# precise\r\n0\r\n{LEVEL}\r\n{NEVER}");
        text(format!("crbank{bank}"), 7, &numbers);
    }
    for store in 0..WAREHOUSES {
        text(format!("store{store}"), 1, &format!("Shed {store}"));
        let row = |i: usize| if i == store { "4 4\r\n" } else { "0 0\r\n" };
        text(
            format!("store{store}"),
            7,
            &(0..7).map(row).collect::<String>(),
        );
    }
    // The other objects' tables (`super::super::objects`' tests), without a row of theirs.
    text("mapeddescr0".to_owned(), 7, "");
    for monolith in ["onewaymonol0", "onewaymonol1", "twowaymonol0"] {
        text(monolith.to_owned(), 8, "Door\r\n");
    }
    let mask = |cells: &str, rest: char| format!("{cells}{}", rest.to_string().repeat(39));
    let (wide, narrow) = (mask("001111110", '1'), mask("001111111", '1'));
    let (left, right) = (mask("010000000", '0'), mask("100000000", '0'));
    Case {
        texts,
        objects: format!(
            "4\r\na.def {narrow} {right} 1 1 17 89 6 0\r\nb.def {wide} {left} 1 1 17 89 6 0\r\n\
             c.def {narrow} {right} 1 1 17 90 6 0\r\nd.def {wide} {left} 1 1 16 90 6 0\r\n"
        ),
        aggression: "0.9",
    }
}

impl Case {
    fn run(&self) -> Result<String, String> {
        let mut entries: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for ((key, i), text) in &self.texts {
            entries.entry(key).or_insert_with(|| vec![""; 9])[*i] = text;
        }
        let specs: Vec<_> = (entries.iter())
            .map(|(key, strings)| (*key, "", strings.as_slice(), None, &[][..]))
            .collect();
        let bytes = build(&specs);
        let classes = format!("h\r\nh\r\nL0\t{}\r\n", self.aggression);
        let classes = [("HCTRAITS.TXT", classes.as_bytes(), true)];
        let lng = h3_formats::lod::build(200, &classes);
        let lod = hashed(7, &[("objects.txt", self.objects.as_bytes(), true)]);
        let mut below = "[[creature]]\nid = \"c0\"\n[[creature]]\nid = \"c1\"\n".to_owned();
        for r in 0..7 {
            let _ = writeln!(below, "[[resource]]\nid = \"r{r}\"");
        }
        let gap = "[[source]]\nid = \"a\"\nkind = \"wiki\"\nref = \"r\"\nurl = \"https://x.org\"\n\
                   retrieved = \"2026-12-29\"\n[[faction]]\nname = \"Bay\"\nnative_terrain = \"x\"\n\
                   sources = [\"a\"]\n[[unbuilt]]\nstub = \"X-STUB-1\"\ntable = \"object_type\"\n\
                   names = [\"Vault 22\"]\nwhat = \"sings\"\nsources = [\"a\"]\n";
        let sources = Sources {
            dat: &Dat::read(&bytes)?,
            lng: &Lng::read(&lng)?,
            lod: &HashedLod::parse(&lod).map_err(|e| e.to_string())?,
            gap: &GapFill::parse(gap)?,
            numbers: &Numbers::of(&[("base", &below)])?,
            classes: &BTreeMap::from([(0, "L0".to_owned())]),
            lines: &[("Bay".to_owned(), (1..8).map(|l| (l, 1)).collect())],
        };
        write(&sources, &mut Used::new())
    }

    /// The error with `to` in place of `from` in the string `i` of the entry `key`.
    fn error(key: &str, i: usize, from: &str, to: &str) -> String {
        let mut case = case();
        let text = case.texts.get_mut(&(key.to_owned(), i)).unwrap();
        assert!(text.contains(from), "{key}: {from}");
        *text = text.replacen(from, to, 1);
        case.run().unwrap_err()
    }
}

#[test]
fn the_objects_are_made_of_their_tables() {
    let text = case().run().unwrap();
    let file: toml::Table = text.parse().unwrap();
    let objects = file["object_type"].as_array().unwrap();
    assert_eq!(objects.len(), 2 + 12 + 7);
    let row = |id: &str, field: &str| {
        let found = objects.iter().find(|o| o["id"].as_str() == Some(id));
        found.unwrap()[field].to_string()
    };
    // The last template of a subclass gives the footprint, the comment the key.
    assert_eq!(row("cave_wide", "name"), "\"Cave\"");
    assert_eq!(
        row("cave_wide", "dwelling"),
        "{ blocked = [[0, 0], [1, 0], [0, 1]], creatures = [\"base:c1\"], visitable = [[1, 0]] }"
    );
    assert_eq!(
        file["random_dwelling"][0]["dwellings"].to_string(),
        "[\"cave\", \"cave\", \"cave\", \"cave\", \"cave\", \"cave\", \"cave\"]"
    );
    let bank = row("vault_21", "bank");
    let level = "{ artifacts = { minor = 1, relic = 2 }, chance = 30, \
                 creature = { count = 3, creature = \"base:c1\" }, \
                 guards = [{ count = 5, creature = \"base:c0\" }, { count = 6, creature = \"base:c1\" }, \
                 { count = 7, creature = \"base:c0\" }], \
                 resources = { \"base:r1\" = 2, \"base:r6\" = 100 }, upgrade = 50 }";
    assert_eq!(
        bank,
        format!("{{ levels = [{level}], question = \"attack\" }}")
    );
    assert!(
        text.contains("[[object_type]]\n# not built yet (X-STUB-1): sings\nid = \"vault_22\"\n")
    );
    let wheel =
        |r: usize, n: u32| format!("{{ first = {n}, later = {n}, resource = \"base:r{r}\" }}");
    assert_eq!(row("shed_0", "water_wheel"), wheel(0, 4));
    assert_eq!(row("shed_6", "water_wheel"), wheel(6, 2000));
    assert_eq!(file["class_aggression"]["l0"].as_integer(), Some(90));
}

#[test]
fn a_table_not_as_expected_is_refused() {
    let cases = [
        (
            "newdwellings0",
            8,
            "# 89",
            "89",
            "newdwellings0: dwelling 89: 1 80 89 Cave (wide)",
        ),
        (
            "newdwellings0",
            8,
            "1 80",
            "x 80",
            "newdwellings0: dwelling 89: no creature",
        ),
        (
            "newdwellings0",
            8,
            "# 90",
            "# 91",
            "newdwellings0: dwelling 90: its comment is ` 91 Cave`",
        ),
        ("crbank21", 7, "50\r\n", "", "crbank21: 16 numbers' rows"),
        (
            "crbank21",
            7,
            "0 1 0 2",
            "0 1 0",
            "crbank21: a level's rows hold [7, 7, 7, 3] numbers",
        ),
        (
            "crbank21",
            7,
            "30 #",
            "30 2 #",
            "crbank21: the chance: [30, 2]",
        ),
        ("store2", 7, "4 4", "4 5", "store2: 4 to 5 of resource 2"),
        (
            "store2",
            7,
            "4 4",
            "0 0",
            "store2: [[0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0]]",
        ),
    ];
    for (key, i, from, to, expected) in cases {
        assert_eq!(Case::error(key, i, from, to), expected);
    }
    let mut no_template = case();
    no_template.objects = no_template.objects.replace("17 90", "18 90");
    assert_eq!(
        no_template.run().unwrap_err(),
        "newdwellings0: dwelling 90: no template in objects.txt"
    );
    let mut aggression = case();
    aggression.aggression = "0.955";
    let error = aggression.run().unwrap_err();
    assert_eq!(error, "HCTRAITS.TXT: `L0`: Some(\"0.955\")");
    assert_eq!(percent("1"), Some(100));
    assert_eq!(percent("1.25"), Some(125));
    assert_eq!(percent("x"), None);
}
