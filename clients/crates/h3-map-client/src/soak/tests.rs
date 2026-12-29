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
    assert_eq!(o.quick, Some(false));
    assert!(parse(&["--days"]).unwrap_err().contains("no value"));
    assert!(parse(&["--such"]).unwrap_err().contains("no option"));
}
