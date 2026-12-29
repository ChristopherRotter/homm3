//! The WoG readers on synthetic archives (the original data: `examples/original_data.rs`).

use std::path::PathBuf;

use h3_formats::lod::build;

use super::*;

fn pac(file: &str, items: &[(&str, &[u8])]) -> Archive {
    let items: Vec<(&str, &[u8], bool)> = items
        .iter()
        .enumerate()
        .map(|(i, (name, data))| (*name, *data, i % 2 == 1))
        .collect();
    Archive::parse(file, build(200, &items)).unwrap()
}

/// WoG (lowest) and WoG Scripts over SoD: `zsetup01.txt` in both mods, `crtraits.txt` in WoG and
/// SoD, `skilllev.txt` in SoD only.
fn resources() -> Resources {
    let wog = Layer::new(
        "WoG",
        vec![
            pac(
                "hmm35wog.pac",
                &[("ZSETUP01.TXT", b"wog"), ("crtraits.txt", b"wog crtraits")],
            ),
            pac("era_InterfaceAssets.pac", &[("button.def", b"def")]),
        ],
    );
    let scripts = Layer::new(
        "WoG Scripts",
        vec![pac("wog scripts.pac", &[("zsetup01.txt", b"scripts")])],
    );
    let sod = Layer::new(
        SOD,
        vec![pac(
            "H3bitmap.lod",
            &[("CRTRAITS.TXT", b"sod crtraits"), ("SKILLLEV.TXT", b"sod")],
        )],
    );
    Resources::new(vec![wog, scripts], sod)
}

#[test]
fn the_mod_list_reads_by_line() {
    let list =
        parse_mod_list("WoG\r\nEra Erm Framework\r\n\r\n  Easy Cheats \nWoG Scripts\r\n").unwrap();
    assert_eq!(
        list,
        ["WoG", "Era Erm Framework", "Easy Cheats", "WoG Scripts"]
    );
    assert_eq!(parse_mod_list("").unwrap(), Vec::<String>::new());
    let err = parse_mod_list("WoG\r\nwog\r\n").unwrap_err();
    assert!(err.contains("`wog` twice"), "{err}");
}

#[test]
fn the_oracle_mods_keep_the_lists_order() {
    let list =
        parse_mod_list("WoG\r\nEra Erm Framework\r\nEasy Cheats\r\nWOG Scripts\r\nTrainerX\r\n")
            .unwrap();
    assert_eq!(
        mods_in_order(&list, &ORACLE_MODS).unwrap(),
        ["WoG", "Era Erm Framework", "WOG Scripts"]
    );
    let err = mods_in_order(&list[..2], &ORACLE_MODS).unwrap_err();
    assert!(err.contains("`WoG Scripts`"), "{err}");
}

#[test]
fn a_lower_mod_hides_a_higher_one_and_sod_lies_below() {
    let r = resources();
    let names: Vec<&str> = r.layers().iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["WoG Scripts", "WoG", SOD]);
    let found = r.find("ZSetup01.txt").unwrap().unwrap();
    assert_eq!(
        found,
        Found {
            layer: "WoG Scripts".into(),
            archive: "wog scripts.pac".into(),
            bytes: b"scripts".to_vec(),
        }
    );
    let found = r.find("CrTraits.txt").unwrap().unwrap();
    assert_eq!(
        (found.layer.as_str(), found.bytes.as_slice()),
        ("WoG", &b"wog crtraits"[..])
    );
    let found = r.find("skilllev.txt").unwrap().unwrap();
    assert_eq!(
        (found.layer.as_str(), found.archive.as_str()),
        (SOD, "H3bitmap.lod")
    );
    assert_eq!(r.find("nothing.txt").unwrap(), None);
}

#[test]
fn the_tables_are_listed_with_their_serving_layer() {
    let names = resources().names_with_extension("TXT").unwrap();
    let got: Vec<(&str, &str, &str)> = names
        .iter()
        .map(|(n, (l, a))| (n.as_str(), l.as_str(), a.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("crtraits.txt", "WoG", "hmm35wog.pac"),
            ("skilllev.txt", SOD, "H3bitmap.lod"),
            ("zsetup01.txt", "WoG Scripts", "wog scripts.pac"),
        ]
    );
}

#[test]
fn two_archives_of_one_mod_with_one_name_are_refused() {
    let wog = Layer::new(
        "WoG",
        vec![
            pac("b.pac", &[("x.txt", b"1")]),
            pac("a.pac", &[("X.TXT", b"2")]),
        ],
    );
    assert_eq!(wog.archives[0].file, "a.pac");
    let r = Resources::new(vec![wog], Layer::new(SOD, vec![]));
    let err = r.find("x.txt").unwrap_err();
    assert_eq!(err, "WoG: `x.txt` is in both a.pac and b.pac");
    let err = r.names_with_extension("txt").unwrap_err();
    assert_eq!(err, "WoG: `x.txt` is in both a.pac and b.pac");
    // A higher layer's copy does not count against a lower one's.
    let scripts = Layer::new("WoG Scripts", vec![pac("s.pac", &[("y.txt", b"3")])]);
    let wog = Layer::new("WoG", vec![pac("w.pac", &[("Y.txt", b"4")])]);
    let r = Resources::new(vec![wog, scripts], Layer::new(SOD, vec![]));
    assert_eq!(r.names_with_extension("txt").unwrap().len(), 1);
}

#[test]
fn a_broken_archive_or_entry_is_reported() {
    let err = Archive::parse("bad.pac", b"not a lod".to_vec()).unwrap_err();
    assert!(err.starts_with("bad.pac: "), "{err}");
    let mut bytes = build(200, &[("z.txt", b"some text to compress", true)]);
    let last = bytes.len() - 1;
    bytes[last] ^= 0xFF;
    let archive = Archive::parse("z.pac", bytes).unwrap();
    let err = archive.read("z.txt").unwrap_err();
    assert!(err.starts_with("z.pac: z.txt: "), "{err}");
    assert_eq!(archive.read("other.txt").unwrap(), None);
}

/// A folder under the system's temporary folder, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("h3-harvest-wog-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, rel: &str, bytes: &[u8]) {
        let path = self.0.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn an_installation_copy_loads_from_disk() {
    let dir = TempDir::new("load");
    dir.write(
        "era/Mods/list.txt",
        b"WoG\r\nEra Erm Framework\r\nEasy Cheats\r\nWoG Scripts\r\n",
    );
    dir.write(
        "era/Mods/WoG/Data/hmm35wog.PAC",
        &build(200, &[("zsetup01.txt", b"wog", false)]),
    );
    dir.write("era/Mods/WoG/Data/notes.txt", b"loose, not read");
    dir.write(
        "era/Mods/WoG/Data/sub.pac/inner.pac",
        b"a folder, not an archive",
    );
    dir.write("era/Mods/Era Erm Framework/Data/s/x.erm", b"script");
    dir.write(
        "era/Mods/Easy Cheats/Data/cheats.pac",
        b"not read: not an oracle mod",
    );
    dir.write(
        "era/Mods/WoG Scripts/Data/wog scripts.pac",
        &build(200, &[("zsetup01.txt", b"scripts", true)]),
    );
    dir.write(
        "sod/Data/H3bitmap.lod",
        &build(200, &[("crtraits.txt", b"sod", false)]),
    );
    let r = Resources::load(&dir.0.join("era"), &dir.0.join("sod")).unwrap();
    let layers: Vec<(&str, usize)> = r
        .layers()
        .iter()
        .map(|l| (l.name.as_str(), l.archives.len()))
        .collect();
    assert_eq!(
        layers,
        [
            ("WoG Scripts", 1),
            ("Era Erm Framework", 0),
            ("WoG", 1),
            (SOD, 1)
        ]
    );
    assert_eq!(r.find("zsetup01.txt").unwrap().unwrap().bytes, b"scripts");
    assert_eq!(r.find("crtraits.txt").unwrap().unwrap().layer, SOD);
    assert_eq!(r.find("notes.txt").unwrap(), None);

    let missing = Resources::load(&dir.0.join("era"), &dir.0.join("nowhere")).unwrap_err();
    assert!(missing.contains("H3bitmap.lod"), "{missing}");
    dir.write("era/Mods/list.txt", b"WoG\r\nWoG Scripts\r\n");
    let unlisted = Resources::load(&dir.0.join("era"), &dir.0.join("sod")).unwrap_err();
    assert!(unlisted.contains("`Era Erm Framework`"), "{unlisted}");
    let no_list = Resources::load(&dir.0.join("sod"), &dir.0.join("sod")).unwrap_err();
    assert!(no_list.contains("list.txt"), "{no_list}");
    dir.write(
        "era/Mods/list.txt",
        b"WoG\r\nEra Erm Framework\r\nWoG Scripts\r\n",
    );
    dir.write("era/Mods/WoG/Data/broken.pac", b"LOD");
    let broken = Resources::load(&dir.0.join("era"), &dir.0.join("sod")).unwrap_err();
    assert!(broken.starts_with("broken.pac: "), "{broken}");
}

#[test]
fn records_end_at_crlf_only() {
    let t = parse_table(b"Name\tText\r\nGhost\tline one\nline two\r\nlast\tno end").unwrap();
    assert_eq!(
        t.records,
        [
            vec!["Name", "Text"],
            vec!["Ghost", "line one\nline two"],
            vec!["last", "no end"],
        ]
    );
    // The engine's reader splits the bare LF; on CRLF-only text both agree.
    let crlf = b"a\t\"b\tc\"\td\r\n\"\"\"quoted\"\"\"\te\r\n\r\nlone\rcr\t\r\n";
    assert_eq!(parse_table(crlf).unwrap(), TextTable::parse(crlf).unwrap());
    assert_eq!(
        parse_table(crlf).unwrap().records,
        [
            vec!["a", "b\tc", "d"],
            vec!["\"quoted\"", "e"],
            vec![""],
            vec!["lone\rcr", ""],
        ]
    );
    assert_eq!(TextTable::parse(b"x\ny\r\n").unwrap().records.len(), 2);
    assert_eq!(parse_table(b"x\ny\r\n").unwrap().records, [vec!["x\ny"]]);
}

#[test]
fn a_quoted_field_keeps_line_breaks_and_must_close() {
    let t = parse_table(b"\"two\r\nlines\"\tx\r\n\xe9\r\n").unwrap();
    assert_eq!(t.records, [vec!["two\r\nlines", "x"], vec!["\u{e9}"]]);
    assert_eq!(parse_table(b"").unwrap().records, Vec::<Vec<String>>::new());
    let err = parse_table(b"ok\r\n\"open\tfield").unwrap_err();
    assert_eq!(err, "record 2: unterminated quoted field");
}

#[test]
fn the_checked_archives_are_the_catalogues() {
    let tsv = include_str!("../../../../docs/rules/surveys/E35-wog-era-2.304-files.tsv");
    for a in original::ARCHIVES {
        let (name, file, bytes, kinds) = (a.mod_name, a.file, a.bytes, a.kinds);
        let path = format!("Mods/{name}/Data/{file}");
        let row = tsv
            .lines()
            .find(|l| l.ends_with(&format!("\t{path}")))
            .unwrap_or_else(|| panic!("{path} is not catalogued"));
        assert_eq!(
            row.split('\t').nth(1),
            Some(bytes.to_string().as_str()),
            "{path}"
        );
        assert!(!kinds.is_empty());
    }
    let tables: usize = original::TABLES_BY_LAYER.iter().map(|(_, n)| n).sum();
    assert_eq!(tables, 97);
}

#[test]
fn the_check_skips_without_the_copy() {
    let dir = TempDir::new("skip");
    let note = original::check(&dir.0.join("era"), &dir.0.join("sod")).unwrap();
    assert!(note.starts_with("WoG's readers skipped ("), "{note}");
    assert!(note.contains("list.txt"), "{note}");
    dir.write("era/Mods/list.txt", b"WoG\r\n");
    let note = original::check(&dir.0.join("era"), &dir.0.join("sod")).unwrap();
    assert!(note.contains("H3bitmap.lod"), "{note}");
}

#[test]
fn the_check_names_every_mismatch() {
    let dir = TempDir::new("check");
    dir.write(
        "era/Mods/list.txt",
        b"WoG Scripts\r\nEra Erm Framework\r\nWoG\r\n",
    );
    dir.write(
        "era/Mods/WoG/Data/hmm35wog.pac",
        &build(
            200,
            &[
                ("zcrexp.txt", b"a\nb\r\n", false),
                ("bad.txt", b"\"open", false),
            ],
        ),
    );
    dir.write("era/Mods/WoG/Data/loose.TXT", b"x");
    dir.write(
        "sod/Data/H3bitmap.lod",
        &build(200, &[("crtraits.txt", b"sod", false)]),
    );
    dir.write("sod/Heroes3.exe", b"");
    let errors = original::check(&dir.0.join("era"), &dir.0.join("sod")).unwrap_err();
    let has = |needle: &str| errors.iter().any(|e| e.contains(needle));
    assert!(
        has("the mods' order is [\"WoG Scripts\", \"Era Erm Framework\", \"WoG\"]"),
        "{errors:?}"
    );
    assert!(has("1 archives in the mods, not 6"), "{errors:?}");
    assert!(has("wog scripts.pac: 0 bytes"), "{errors:?}");
    assert!(has("WoG Scripts: wog scripts.pac not loaded"), "{errors:?}");
    assert!(has("hmm35wog.pac: entries {\"TXT\": 2}"), "{errors:?}");
    assert!(has("loose.TXT: a loose table"), "{errors:?}");
    assert!(has("WoG serves 2 tables, not 77"), "{errors:?}");
    assert!(
        has("bad.txt: record 1: unterminated quoted field"),
        "{errors:?}"
    );
    assert!(has("zcrexp.txt: 1 records by CRLF, not 457"), "{errors:?}");
    assert!(has("znpc00.txt: not found"), "{errors:?}");
    // The harvest wants the pinned edition first.
    assert!(has("h3era.exe: "), "{errors:?}");
    dir.write("era/Mods/WoG/Data/broken.pac", b"LOD");
    let errors = original::check(&dir.0.join("era"), &dir.0.join("sod")).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
}
