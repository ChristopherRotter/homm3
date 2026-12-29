//! The binary's command line as an operator types it (E22 M1 T6): the usage, the commands on bare
//! file names in the folder they are run in, and the exit codes of a start that fails, by which a
//! service manager knows whether another start can help.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The map of the test's configuration, and its content hash.
const MAP: (&str, &str) = ("e08-duel-36.h3m", "0x5918efa3271a85e0");

/// A fresh folder `name`.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("h3-commands-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `h3-server <args>`, run to its end in `dir`.
fn run(dir: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_h3-server"));
    command.args(args).current_dir(dir).output().unwrap()
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

/// Writes `dir`'s `server.toml`: its map beside it, the lines `server` in its `[server]`.
fn configured(dir: &Path, server: &str) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::copy(
        source.join("fixtures/maps").join(MAP.0),
        dir.join("duel.h3m"),
    )
    .unwrap();
    let text = format!(
        "[server]\n{server}\n[content]\npacks = {:?}\n[[map]]\nid = \"duel\"\nfile = \
         \"duel.h3m\"\nhash = \"{}\"\npacks = [\"base\", \"ab\", \"sod\"]\nprofile = \
         \"base:faithful\"\n",
        source.join("packs"),
        MAP.1
    );
    std::fs::write(dir.join("server.toml"), text).unwrap();
}

#[test]
fn the_usage_is_asked_for_or_shown_for_a_mistake() {
    let dir = folder("usage");
    for flag in ["--help", "-h"] {
        let help = run(&dir, &[flag]);
        assert_eq!(help.status.code(), Some(0));
        assert!(text(&help.stdout).starts_with("usage: h3-server <config.toml>"));
        assert!(text(&help.stdout).ends_with(&format!("\n\n{}\n", h3_server::LEGAL_NOTICE)));
        assert!(text(&help.stderr).is_empty());
    }
    for mistake in [&["--halp"][..], &[], &["check", "a.toml", "b.toml"]] {
        let shown = run(&dir, mistake);
        assert_eq!(shown.status.code(), Some(2), "{mistake:?}");
        assert!(text(&shown.stderr).starts_with("usage: "), "{mistake:?}");
        assert!(text(&shown.stderr).contains(h3_server::LEGAL_NOTICE));
        assert!(text(&shown.stdout).is_empty());
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// A release's file has another name than cargo's: what the program prints of itself goes by it.
#[test]
fn the_program_calls_itself_as_its_file() {
    let dir = folder("name");
    let exe = dir.join(format!("hommage-server{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_h3-server"), &exe).unwrap();
    let run = |args: &[&str]| {
        let mut command = Command::new(&exe);
        command.args(args).current_dir(&dir).output().unwrap()
    };
    let help = run(&["--help"]);
    let usage = text(&help.stdout);
    assert!(
        usage.starts_with("usage: hommage-server <config.toml> "),
        "{usage}"
    );
    assert!(
        usage.contains("\n       hommage-server check <config.toml> "),
        "{usage}"
    );
    assert!(!usage.contains("h3-server"), "{usage}");
    let version = run(&["--version"]);
    let line = format!("hommage-server {} (commit ", env!("CARGO_PKG_VERSION"));
    assert!(text(&version.stdout).starts_with(&line));
    let gone = run(&["gone.toml"]);
    assert_eq!(gone.status.code(), Some(i32::from(h3_server::REFUSED)));
    assert!(
        text(&gone.stderr).starts_with("hommage-server: gone.toml"),
        "{}",
        text(&gone.stderr)
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// A bare file name's own parent is the empty path, which opens as no directory.
#[test]
fn the_commands_take_bare_file_names() {
    let dir = folder("bare");
    let key = run(&dir, &["list-key", "community.key"]);
    assert_eq!(key.status.code(), Some(0), "{}", text(&key.stderr));
    let again = run(&dir, &["list-key", "community.key"]);
    assert_eq!(text(&key.stdout), text(&again.stdout));
    let public = text(&key.stdout).trim();
    let list = format!(
        "name = \"Community\"\nvalid_days = 30\n[[server]]\nkey = \"{public}\"\naddress = \
         \"wss://h3.example.net\"\n"
    );
    std::fs::write(dir.join("community.toml"), list).unwrap();
    let signed = run(
        &dir,
        &["sign-list", "--key", "community.key", "community.toml"],
    );
    assert_eq!(signed.status.code(), Some(0), "{}", text(&signed.stderr));

    // The map beside the configuration, the data in this folder itself.
    configured(&dir, "data = \"\"\nbind = \"127.0.0.1:0\"");
    let checked = run(&dir, &["check", "server.toml"]);
    let report = text(&checked.stdout);
    assert_eq!(checked.status.code(), Some(0), "{report}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_start_that_fails_says_by_its_exit_code_whether_another_can_help() {
    let dir = folder("codes");
    let refused = i32::from(h3_server::REFUSED);
    // Until somebody changes the configuration, or what it names, every start fails alike.
    std::fs::write(dir.join("file"), "").unwrap();
    for (server, why) in [
        ("publik_url = \"wss://h3.example.org\"", "publik_url"),
        (
            "public_url = \"https://h3.example.org/\"",
            "write \"wss://h3.example.org\"",
        ),
        (
            "bind = \"0.0.0.0\"",
            "bind 0.0.0.0: the port is missing: write bind = \"0.0.0.0:7878\"",
        ),
        (
            "trusted_proxies = \"127.0.0.1\"",
            "expected a list in brackets, as [\"127.0.0.1\"]",
        ),
        (
            "bind = \"127.0.0.1:0\"\ndata = \"file\"",
            "the data directory is `data` in the configuration",
        ),
    ] {
        configured(&dir, server);
        let start = run(&dir, &["server.toml"]);
        let said = text(&start.stderr);
        assert_eq!(start.status.code(), Some(refused), "{server}: {said}");
        assert!(said.contains(why), "{server}: {said}");
        let checked = run(&dir, &["check", "server.toml"]);
        assert_eq!(checked.status.code(), Some(1), "{server}");
    }
    let missing = run(&dir, &["none.toml"]);
    assert_eq!(missing.status.code(), Some(refused));
    // An address in use may be free again soon.
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    configured(&dir, &format!("bind = \"{}\"", taken.local_addr().unwrap()));
    let start = run(&dir, &["server.toml"]);
    assert_eq!(start.status.code(), Some(1), "{}", text(&start.stderr));
    std::fs::remove_dir_all(dir).unwrap();
}

/// The service does not start again after the exit code of a refused configuration, and its page
/// says what the code means.
#[test]
fn the_service_and_its_page_know_the_exit_code_of_a_refused_configuration() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(crate_dir.join(path)).unwrap();
    let unit = read("../../packaging/server/hommage-server.service");
    let code = h3_server::REFUSED;
    let set = format!("RestartPreventExitStatus={code}");
    assert!(unit.lines().any(|line| line == set), "{set}");
    let page = read("README.md");
    assert!(page.contains(&format!("`status={code}`")));
    assert!(
        page.lines()
            .any(|line| line.starts_with(&format!("| {code} |")))
    );
}

/// The card asked of a running server: for a person, and as it is signed for a program.
#[test]
fn the_running_servers_card_is_shown_and_with_an_option_signed() {
    use std::io::BufRead as _;
    let dir = folder("card");
    configured(&dir, "bind = \"127.0.0.1:0\"\nname = \"Ann's\"");
    let mut server = Command::new(env!("CARGO_BIN_EXE_h3-server"))
        .arg(dir.join("server.toml"))
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let log = std::io::BufReader::new(server.stderr.take().unwrap());
    let address = (log.lines().map_while(Result::ok))
        .find_map(|line| Some(line.split_once("listening on ws://")?.1.to_owned()))
        .unwrap();
    // The same data directory, at the port the server got.
    configured(&dir, &format!("bind = \"{address}\"\nname = \"Ann's\""));
    let shown = run(&dir, &["card", "server.toml"]);
    let signed = run(&dir, &["card", "--signed", "server.toml"]);
    server.kill().unwrap();
    server.wait().unwrap();
    let gone = run(&dir, &["card", "server.toml"]);
    let shown_text = text(&shown.stdout);
    assert_eq!(shown.status.code(), Some(0), "{}", text(&shown.stderr));
    assert!(shown_text.starts_with("name     Ann's\naddress  ws://127.0.0.1:"));
    assert!(
        shown_text.contains("\nplayers  0\ngames    0\n"),
        "{shown_text}"
    );
    assert_eq!(signed.status.code(), Some(0), "{}", text(&signed.stderr));
    assert!(
        text(&signed.stdout).starts_with("{\"card\":\"{"),
        "{}",
        text(&signed.stdout)
    );
    assert_eq!(gone.status.code(), Some(1), "{}", text(&gone.stdout));
    std::fs::remove_dir_all(dir).unwrap();
}
