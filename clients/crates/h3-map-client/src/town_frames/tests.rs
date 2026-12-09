use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn the_options() {
    let o = Options::parse(&args(&[
        "castle-hover",
        "--out",
        "o",
        "--install",
        "i",
        "--map",
        "m",
        "--packs",
        "p",
        "--engine",
    ]))
    .unwrap();
    assert_eq!(
        o,
        Options {
            id: "castle-hover".into(),
            install: "i".into(),
            map: "m".into(),
            packs: "p".into(),
            out: "o".into(),
            engine: true,
            still: None,
        }
    );
    assert!(Options::parse(&args(&["--out", "o"])).is_err());
    assert!(Options::parse(&args(&["s"])).is_err());
    assert!(Options::parse(&args(&["s", "--out"])).is_err());
    assert!(Options::parse(&args(&["s", "--size", "2"])).is_err());
}

#[test]
fn a_visits_boxes_by_kind() {
    let entry = |text: &str| -> VisitEntry { toml::from_str(text).unwrap() };
    for (kind, wanted) in [
        ("vortex", Visited::Vortex),
        ("stables", Visited::Stables),
        ("attack", Visited::Primary(0)),
        ("defense", Visited::Primary(1)),
        ("power", Visited::Primary(2)),
        ("knowledge", Visited::Primary(3)),
    ] {
        assert_eq!(visited(&entry(&format!("kind = \"{kind}\""))), Ok(wanted));
    }
    assert_eq!(
        visited(&entry("kind = \"scholars\"\npoints = 1050")),
        Ok(Visited::Scholars(1050))
    );
    assert!(visited(&entry("kind = \"scholars\"")).is_err());
    assert!(visited(&entry("kind = \"tavern\"")).is_err());
}

#[test]
fn an_entrys_inputs() {
    let entry = |text: &str| -> InputEntry { toml::from_str(text).unwrap() };
    assert_eq!(
        input(&entry("at = 5\npointer = [1, 2]")),
        Ok(Timed {
            at: 5,
            input: Input::Pointer([1, 2]),
        })
    );
    assert_eq!(
        input(&entry("at = 6\nkeyup = \"Return\"")).unwrap().input,
        Input::KeyUp(Key::Return)
    );
    for (text, wanted) in [
        ("at = 1\nclick = [1, 2]", Input::Click([1, 2])),
        ("at = 1\npress = [1, 2]", Input::Press([1, 2])),
        ("at = 1\nrelease = [1, 2]", Input::Release([1, 2])),
        ("at = 1\nrpress = [1, 2]", Input::RightPress([1, 2])),
        ("at = 1\nrrelease = [1, 2]", Input::RightRelease([1, 2])),
        ("at = 1\nkeydown = \"Up\"", Input::KeyDown(Key::Up)),
        ("at = 1\nkeydown = \"Down\"", Input::KeyDown(Key::Down)),
        ("at = 1\nkeydown = \"space\"", Input::KeyDown(Key::Space)),
        ("at = 1\nkeydown = \"Escape\"", Input::KeyDown(Key::Escape)),
    ] {
        assert_eq!(input(&entry(text)).unwrap().input, wanted, "{text}");
    }
    assert!(input(&entry("at = 1\nkeydown = \"Left\"")).is_err());
    assert!(input(&entry("at = 1")).is_err());
    assert!(input(&entry("at = 1\npointer = [1, 2]\nclick = [1, 2]")).is_err());
}

#[test]
fn every_sequence_parses() {
    let text = fs::read_to_string(files::default_map().join("town/sequences.toml")).unwrap();
    let sequences: Sequences = toml::from_str(&text).unwrap();
    for entry in &sequences.sequence {
        for i in &entry.inputs {
            input(i).unwrap();
        }
    }
    assert!(sequences.sequence.iter().any(|e| e.outlines == Some(0)));
}
