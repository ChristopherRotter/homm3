//! The soak's own parts, and a short run of it on an installation's map.

use super::*;

#[test]
fn a_line_s_kind_leaves_its_numbers_out() {
    assert_eq!(kind("12 ms: hero 7 at (3, 40)"), "# ms: hero # at (#, #)");
}

#[test]
fn the_options_read() {
    let parse =
        |args: &[&str]| Options::parse(&args.iter().map(ToString::to_string).collect::<Vec<_>>());
    let o = parse(&["a.h3m", "--days", "3", "--humans", "2", "--quick", "no"]).unwrap();
    assert_eq!(
        (o.maps, o.days, o.humans),
        (vec![PathBuf::from("a.h3m")], 3, 2)
    );
    assert_eq!(
        (o.quick, o.duration, o.wide),
        (Some(false), UNLIMITED, false)
    );
    let o = parse(&["a.h3m", "--wide", "--duration", "0"]).unwrap();
    assert_eq!((o.wide, o.duration), (true, 0));
    assert!(parse(&["--days"]).unwrap_err().contains("no value"));
    assert!(parse(&["--such"]).unwrap_err().contains("no option"));
}

#[test]
fn a_short_game_plays_itself_and_finds_nothing() {
    // With the installation alone (its assets draw the map): a small map of its own for two days, the
    // same game twice.
    use crate::play::tests::{MapFile, deep};
    let install = crate::files::default_install();
    if !install.join("Data").exists() {
        return;
    }
    let file = MapFile::new(
        "soak",
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [5, 5], class = 2 }, { at = [30, 30], owner = 1 }]\n\
         view = [0, 0, 0]\n",
    );
    let rules = h3_battle_client::maps::rules().unwrap();
    let play = || {
        let of = (Some(true), UNLIMITED, &Computers::nobody());
        played((&file.0, 1, 7), (2, false, false), of, &install, &rules).unwrap()
    };
    let (first, again) = deep(|| (play(), play()));
    assert_eq!(first.found, []);
    assert!(first.checks > 5 && first.ended.0 >= 2, "{:?}", first.ended);
    assert_eq!((&first.steps, first.ended), (&again.steps, again.ended));
}
