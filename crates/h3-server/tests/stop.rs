//! The binary's signals (E22 M1 T2; Unix, where a signal can be sent to it alone): SIGTERM, a
//! service manager's or a container's stop, ends it promptly with a battle running, its journal
//! kept and its client told; SIGINT drains it first, and a second signal ends the drain; `check`
//! says what is kept; a start's warning of a lost key. The function under them is tested in the
//! crate (`src/tests/stop.rs`).
#![cfg(unix)]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use h3_protocol::wire::{GoodbyeReason, Seat, ServerMessage};
use h3_server::client::Client;

/// A stop ends well within what `docker stop` gives it (10 s), the machine busy or not.
const PROMPT: Duration = Duration::from_secs(8);

/// A server of the binary, killed if a test leaves it running.
struct Served {
    child: Child,
    address: std::net::SocketAddr,
    /// What it logged until it listened.
    seen: Vec<String>,
    /// Its log from here on.
    log: std::sync::mpsc::Receiver<String>,
}

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_h3-server"))
}

/// A configuration with one battle against the server's bot, its data in a fresh directory
/// `name`: the file and the data directory.
fn configured(name: &str) -> (PathBuf, PathBuf) {
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let dir = std::env::temp_dir().join(format!("h3-stop-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let text = format!(
        "[server]\nbind = \"127.0.0.1:0\"\ndata = \"data\"\n[content]\npacks = {packs:?}\n\
         [[offer]]\nid = \"bot\"\nscenario = {:?}\nbots = [\"defender\"]\n",
        packs.join("synthetic/scenarios/duel.toml"),
    );
    let path = dir.join("server.toml");
    std::fs::write(&path, text).unwrap();
    (path, dir.join("data"))
}

/// Starts the binary on the configuration at `path` and waits until it listens.
fn served(path: &Path) -> Served {
    let mut child = binary().arg(path).stderr(Stdio::piped()).spawn().unwrap();
    let lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let (to, log) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .spawn(move || {
            lines
                .map_while(Result::ok)
                .try_for_each(|line| to.send(line))
        })
        .unwrap();
    let mut seen = Vec::new();
    let address = loop {
        let line = (log.recv()).unwrap_or_else(|_| panic!("it ended: {seen:?}"));
        if let Some((_, address)) = line.split_once("listening on ws://") {
            break address.parse().unwrap();
        }
        seen.push(line);
    };
    Served {
        child,
        address,
        seen,
        log,
    }
}

impl Served {
    fn signal(&self, name: &str) {
        let sent = Command::new("kill")
            .args(["-s", name, &self.child.id().to_string()])
            .status();
        assert!(sent.unwrap().success());
    }

    /// Waits until its log holds `text`.
    fn logged(&self, text: &str) {
        while !(self.log.recv_timeout(PROMPT)).unwrap().contains(text) {}
    }

    /// Its exit code, which must come promptly.
    async fn ended(mut self) -> Option<i32> {
        let code = tokio::task::spawn_blocking(move || {
            // Its log ends with the process.
            while self.log.recv_timeout(PROMPT).is_ok() {}
            self.child.try_wait().map(|_| self.child.wait())
        });
        let code = tokio::time::timeout(PROMPT, code).await;
        code.expect("no prompt end")
            .unwrap()
            .unwrap()
            .unwrap()
            .code()
    }
}

/// A client in a battle of the server's that runs.
async fn battle(served: &Served) -> Client {
    let mut client = Client::connect(served.address).await.unwrap();
    client.hello("test").await.unwrap();
    client.create("bot", Seat::Attacker).await.unwrap();
    while !matches!(
        client.recv().await.expect("the connection closed"),
        ServerMessage::YourTurn { .. }
    ) {}
    client
}

/// The server's goodbye to `client`, the messages before it skipped.
async fn goodbye(client: &mut Client) -> GoodbyeReason {
    loop {
        let message = client.recv().await.expect("closed without a goodbye");
        if let ServerMessage::Goodbye { reason } = message {
            return reason;
        }
    }
}

fn journals(data: &Path) -> usize {
    std::fs::read_dir(data.join("games")).unwrap().count()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sigterm_stops_at_once_and_the_battle_goes_on_at_the_next_start() {
    let (path, data) = configured("term");
    let server = served(&path);
    let mut client = battle(&server).await;
    server.signal("TERM");
    let code = server.ended().await;
    assert_eq!(goodbye(&mut client).await, GoodbyeReason::Shutdown);
    assert_eq!((code, journals(&data)), (Some(0), 1));
    // What the operator's check says of it, and its exit codes.
    let checked = binary().arg("check").arg(&path).output().unwrap();
    let report = String::from_utf8(checked.stdout).unwrap();
    assert_eq!(checked.status.code(), Some(0), "{report}");
    assert!(report.contains("; running, 0 commands; kept\n"), "{report}");
    let missing = binary().arg("check").arg(data.join("none")).output();
    assert_eq!(missing.unwrap().status.code(), Some(1));
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sigint_drains_until_a_second_signal() {
    let (path, data) = configured("int");
    for second in ["INT", "TERM"] {
        let server = served(&path);
        let mut client = battle(&server).await;
        server.signal("INT");
        server.logged("draining: no new game");
        // The battle holds the drain; the second signal ends it.
        server.signal(second);
        assert_eq!(server.ended().await, Some(0));
        assert_eq!(goodbye(&mut client).await, GoodbyeReason::Shutdown);
    }
    assert_eq!(journals(&data), 2);
    // Nothing in play: the first signal stops it.
    std::fs::remove_dir_all(data.join("games")).unwrap();
    let server = served(&path);
    server.signal("INT");
    assert_eq!(server.ended().await, Some(0));
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

/// Not a signal's: what only the program says, on its standard error.
#[tokio::test]
async fn a_start_whose_data_directory_lost_its_key_warns() {
    let (path, data) = configured("key");
    let server = served(&path);
    let says = |server: &Served, text: &str| server.seen.iter().any(|line| line.contains(text));
    assert!(says(&server, "a new key in ") && !says(&server, "WARNING"));
    server.signal("INT");
    assert_eq!(server.ended().await, Some(0));
    std::fs::remove_file(data.join("server.key")).unwrap();
    for lost in [true, false] {
        let server = served(&path);
        assert_eq!(says(&server, "WARNING: no key in "), lost);
        server.signal("INT");
        assert_eq!(server.ended().await, Some(0));
    }
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}
