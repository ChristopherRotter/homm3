//! The other objects' harvest on synthetic tables, neutral names.

use std::collections::BTreeMap;

use super::super::dat::tests::build;
use super::super::gapfill::GapFill;
use super::super::lod::HashedLod;
use super::super::lod::tests::hashed;
use super::super::numbers::Numbers;
use super::super::sources::{Dat, Lng};
use super::*;

const EDITOR_TEXT: &str = "Sign\r\n\"Well\r\nDry.\"\r\n\"Well\r\n+2 of it for 30-40\r\n\"\"x\"\"\"\r\n\
                           \"Oak\r\nShade.\"\r\n\"Raft\r\nIt floats.\"\r\n\"Hut\r\n5\"\r\n";
const GAP: &str = "[[source]]\nid = \"a\"\nkind = \"wiki\"\nref = \"r\"\nurl = \"https://x.org\"\n\
                   retrieved = \"2026-12-29\"\n\
                   [[faction]]\nname = \"Bay\"\nnative_terrain = \"x\"\nsources = [\"a\"]\n\
                   [[object]]\nname = \"Well\"\nclass = [144, 0]\nnumbers = [2, 30, 40]\n\
                   kind_mark = true\nkind = \"magic_well = {}\"\nsources = [\"a\"]\n\
                   [[object]]\nname = \"Raft\"\nclass = [145, 0]\nsources = [\"a\"]\n\
                   [[object]]\nname = \"Hut\"\nid = \"small_hut\"\nclass = [212, 7]\nnumbers = [5]\n\
                   kind = \"tavern = {}\"\nsources = [\"a\"]\n\
                   [[unbuilt]]\nstub = \"X-STUB-1\"\ntable = \"object_type\"\n\
                   names = [\"Raft\", \"Sea Door\"]\nwhat = \"drifts\"\nsources = [\"a\"]\n";

fn run(actor: &str, gap: &str) -> Result<String, String> {
    let entry = |i: usize, text: &str| {
        let mut texts = vec![String::new(); 9];
        texts[i] = text.to_owned();
        texts
    };
    let ways = |last: &str| format!("{}{last}\r\n\r\n", "Door\r\n".repeat(GAME_CHANNELS));
    let entries = [
        ("actobj000", entry(1, actor)),
        ("picobj000", entry(1, "Raft")),
        ("mapeddescr0", entry(7, EDITOR_TEXT)),
        ("onewaymonol0", entry(8, &ways("Way In"))),
        ("onewaymonol1", entry(8, &ways("Way Out"))),
        ("twowaymonol0", entry(8, &ways("Sea Door\r\nDoor"))),
    ];
    let texts: Vec<(&str, Vec<&str>)> = (entries.iter())
        .map(|(key, texts)| (*key, texts.iter().map(String::as_str).collect()))
        .collect();
    let specs: Vec<_> = (texts.iter())
        .map(|(key, texts)| (*key, "", texts.as_slice(), None, &[][..]))
        .collect();
    let bytes = build(&specs);
    let (lng, lod) = (h3_formats::lod::build(200, &[]), hashed(7, &[]));
    let gap = GapFill::parse(gap)?;
    let sources = Sources {
        dat: &Dat::read(&bytes)?,
        lng: &Lng::read(&lng)?,
        lod: &HashedLod::parse(&lod).map_err(|e| e.to_string())?,
        gap: &gap,
        numbers: &Numbers::default(),
        classes: &BTreeMap::new(),
        lines: &[],
    };
    let mut used = Used::new();
    let out = write(&sources, &mut used)?;
    gap.check_used(&used)?;
    Ok(out)
}

#[test]
fn an_object_is_its_row_s_kind_or_an_empty_one() {
    let text = run("Well", GAP).unwrap();
    assert!(
        text.contains(
            "\n# original class 144 subclass 0\n[[object_type]]\nid = \"well\"\nname = \"Well\"\n\
             visit = \"enter\"\nfrom_above = false\nkind_mark = true\nmagic_well = {}\n"
        ),
        "{text}"
    );
    assert!(text.contains(
        "[[object_type]]\n# not built yet (X-STUB-1): drifts\nid = \"raft\"\nname = \"Raft\"\n\
         visit = \"neighbour\"\nfrom_above = true\nempty = {}\n"
    ));
    assert!(text.contains(
        "subclass 7\n[[object_type]]\nid = \"small_hut\"\nname = \"Hut\"\nvisit = \"enter\"\n\
         from_above = true\ntavern = {}\n"
    ));
}

#[test]
fn the_monoliths_follow_the_game_s_channels() {
    let text = run("Well", GAP).unwrap();
    let file: toml::Table = text.parse().unwrap();
    let rows = file["object_type"].as_array().unwrap();
    let found: Vec<(&str, &str, String)> = (rows.iter())
        .filter_map(|r| {
            let monolith = r.get("monolith")?.to_string();
            Some((r["id"].as_str()?, r["name"].as_str()?, monolith))
        })
        .collect();
    let row = |channel: usize, way: &str| format!("{{ channel = {channel}, way = \"{way}\" }}");
    assert_eq!(
        found,
        [
            ("monolith_entrance_8", "Way In 8", row(8, "entrance")),
            ("monolith_exit_8", "Way Out 8", row(8, "exit")),
            ("monolith_two_way_8", "Sea Door 8", row(8, "two_way")),
            ("monolith_two_way_9", "Door 9", row(9, "two_way")),
        ]
    );
    let sea = "[[object_type]]\n# not built yet (X-STUB-1): drifts\nid = \"monolith_two_way_8\"\n";
    assert!(text.contains(sea), "{text}");
}

#[test]
fn a_row_the_files_say_otherwise_of_is_refused() {
    let err = |from: &str, to: &str| {
        assert!(GAP.contains(from), "{from}");
        run("Well", &GAP.replacen(from, to, 1)).unwrap_err()
    };
    assert_eq!(
        run("Oak", GAP).unwrap_err(),
        "actobj000 is `Oak`, not `Well`"
    );
    assert_eq!(
        err("[2, 30, 40]", "[2, 30]"),
        "`Well`: [2, 30], where the map editor says [[], [2, 30, 40]]"
    );
    assert_eq!(
        err("[145, 0]", "[17, 0]"),
        "picobj000 has no row in the gap-fill file"
    );
    assert_eq!(
        err("[145, 0]\n", "[145, 0]\nkind = \"x = {}\"\n"),
        "`Raft` has a kind and an [[unbuilt]] row"
    );
    assert_eq!(
        err("names = [\"Raft\", ", "names = ["),
        "`Raft` has no kind and no [[unbuilt]] row"
    );
}
