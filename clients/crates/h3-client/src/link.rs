//! The `h3://` links (E22 M4, decision 8; the name provisional with Q2): `h3-client
//! register-link` has the user's system start this program for them, `unregister-link` takes that
//! back, `open <link>` is what the system then runs. All of it is the user's own: no
//! administrator's rights, nothing outside the user's settings.
//!
//! - **Linux**: a desktop entry of the user's ([`entry`]: `homm3-h3-link.desktop` in
//!   `$XDG_DATA_HOME/applications`), then `xdg-mime default` for `x-scheme-handler/h3` when the
//!   system has it. Taken back: the entry, and its name in the user's `mimeapps.list` alone.
//! - **Windows**: `HKCU\Software\Classes\h3` by the system's `reg.exe` (no code for the
//!   registry). Taken back: what registering wrote; the key itself when nothing else is in it.
//! - Another program's registration is neither overwritten nor taken back.
//!
//! **A link is untrusted**: any page may offer one. The system hands it over as one argument, in
//! quotes, with no shell between (`open %u`; `open "%1"`). On Windows the quotes are the
//! program's to split, so a link with a quote in it could still begin a second argument: `open`
//! therefore takes exactly one and refuses the rest ([`open`]), and since the command line begins
//! with `open`, a link can reach no other command or option. What the link holds is checked
//! before anything reads it ([`check`]) and never printed. What `open` does with a link is E21
//! M2's (its form) and E28's; it must also read the player's own `accounts.txt` and `pins.txt`
//! alone (`h3_battle_client::folder::own`), not a working directory's: a link does not choose
//! where the system starts the program.

use std::process::ExitCode;

/// The links' scheme.
pub const SCHEME: &str = "h3";

/// The longest link taken, in bytes (*provisional*: the form is E21's).
pub const MOST: usize = 2_048;

/// The refusal of a link, or of what came with it.
///
/// # Errors
/// More or less than one argument, too long, another scheme, or a character no address has:
/// told without the link's own text.
pub fn check(args: &[String]) -> Result<&str, String> {
    let [link] = args else {
        return Err(format!("one link, not {} arguments", args.len()));
    };
    if link.len() > MOST {
        return Err(format!("a link of {} bytes ({MOST} at most)", link.len()));
    }
    // The characters of an address (RFC 3986: unreserved, reserved and `%`), no other: no
    // control, space, quote or backslash, and nothing outside ASCII.
    let allowed = |b: u8| b.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&'()*+,;=%".contains(&b);
    if !link.bytes().all(allowed) {
        return Err("a character in the link that no address has".to_owned());
    }
    let after = link
        .split_once("://")
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case(SCHEME));
    match after {
        Some((_, rest)) if !rest.is_empty() => Ok(link),
        _ => Err(format!("not a link of the form {SCHEME}://…")),
    }
}

/// The command `open <link>`: until E21 M2 gives the links their form, a refusal that says so.
///
/// # Errors
/// Always (E22 M4).
pub fn open(args: &[String]) -> Result<(), String> {
    check(args)?;
    Err(format!(
        "this version cannot open {SCHEME}:// links yet. Start the game itself, or get a newer \
         version."
    ))
}

/// Runs `register-link` or `unregister-link`.
#[must_use]
pub fn run(register: bool, args: &[String]) -> ExitCode {
    let command = if register {
        "register-link"
    } else {
        "unregister-link"
    };
    let done = match (args, register) {
        ([], true) => program().and_then(|exe| system::register(&exe)),
        ([], false) => system::unregister(),
        _ => Err("takes no argument".to_owned()),
    };
    match done {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("h3-client {command}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// This program's path as text the system can keep.
fn program() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("this program's path: {e}"))?;
    exe.to_str()
        .filter(|path| exe.is_file() && !path.chars().any(char::is_control))
        .map(str::to_owned)
        .ok_or_else(|| format!("{}: a path the system cannot keep", exe.display()))
}

/// The desktop entry (freedesktop.org's specification).
#[cfg_attr(windows, allow(dead_code))]
mod desktop {
    use super::SCHEME;

    /// The entry's file name, the name the user's settings know it by.
    pub const FILE: &str = "homm3-h3-link.desktop";
    /// The line that tells the entry as this program's own.
    pub const OURS: &str = "X-Homm3-Link=1";

    /// The kind of thing the entry opens.
    pub fn kind() -> String {
        format!("x-scheme-handler/{SCHEME}")
    }

    /// The desktop entry that runs `exe` for a link: not in the menus, gone with the program
    /// (`TryExec`).
    pub fn entry(exe: &str) -> String {
        format!(
            "[Desktop Entry]\nType=Application\nName=homm3 (unofficial), {SCHEME}:// links\n\
             Comment=Opens the links of an h3 server's pages\nTryExec={}\nExec={} open %u\n\
             Terminal=false\nNoDisplay=true\nMimeType={};\n{OURS}\n",
            value(exe),
            value(&word(exe)),
            kind()
        )
    }

    /// `exe` as the first word of `Exec`: quoted only when it holds a character that must be (a
    /// plain `xdg-open` does not know the quotes), `%` doubled.
    fn word(exe: &str) -> String {
        let exe = exe.replace('%', "%%");
        let plain = |c: char| c.is_alphanumeric() || "/._-+:@,%".contains(c);
        if exe.chars().all(plain) {
            return exe;
        }
        let mut quoted = String::from("\"");
        for c in exe.chars() {
            if matches!(c, '"' | '`' | '$' | '\\') {
                quoted.push('\\');
            }
            quoted.push(c);
        }
        quoted.push('"');
        quoted
    }

    /// `text` as a value of the file: its backslashes doubled.
    fn value(text: &str) -> String {
        text.replace('\\', "\\\\")
    }

    /// `text`, a `mimeapps.list`, without `file` among the programs of `kind`; a line left with
    /// none goes too, every other byte stays. None when it does not name it.
    pub fn without(text: &str, kind: &str, file: &str) -> Option<String> {
        let mut changed = false;
        let mut out = String::with_capacity(text.len());
        for line in text.split_inclusive('\n') {
            let named = line
                .split_once('=')
                .filter(|(key, value)| {
                    key.trim() == kind && value.split(';').any(|v| v.trim() == file)
                })
                .map(|(key, value)| (key, value.trim_end()));
            let Some((key, value)) = named else {
                out.push_str(line);
                continue;
            };
            changed = true;
            let kept: Vec<&str> = value
                .split(';')
                .filter(|v| !v.trim().is_empty() && v.trim() != file)
                .collect();
            if !kept.is_empty() {
                out.push_str(&format!("{key}={};\n", kept.join(";")));
            }
        }
        changed.then_some(out)
    }
}

/// The registry's side, as `reg.exe` takes and gives it.
#[cfg_attr(not(windows), allow(dead_code))]
mod registry {
    use super::SCHEME;

    /// The key of the links, the user's own.
    pub fn key() -> String {
        format!(r"HKCU\Software\Classes\{SCHEME}")
    }

    /// The key's own text: it tells the registration as this program's.
    pub const OURS: &str = "URL:h3 link (homm3, unofficial)";

    /// The keys under the links' that registering makes, the deepest first.
    pub const UNDER: [&str; 3] = [r"\shell\open\command", r"\shell\open", r"\shell"];

    /// The command line kept for a link: the program and the link each in quotes.
    ///
    /// # Errors
    /// A path with a character the system would read as its own (`%`, as in `%1`).
    pub fn command(exe: &str) -> Result<String, String> {
        if exe.contains(['"', '%']) {
            return Err(format!(
                "{exe}: a `%` in the path, which a link's command line cannot hold; unpack the \
                 program elsewhere"
            ));
        }
        Ok(format!("\"{exe}\" open \"%1\""))
    }

    /// What `reg add` is told, a call each: the key and its text, the mark of a link's scheme,
    /// the command line.
    ///
    /// # Errors
    /// [`command`]'s.
    pub fn adds(exe: &str) -> Result<[Vec<String>; 3], String> {
        let command = command(exe)?;
        let add = |key: String, value: &[&str], data: &str| {
            let mut args = vec!["add".to_owned(), key];
            args.extend(value.iter().map(|v| (*v).to_owned()));
            args.extend(["/t", "REG_SZ", "/d", data, "/f"].map(str::to_owned));
            args
        };
        Ok([
            add(key(), &["/ve"], OURS),
            add(key(), &["/v", "URL Protocol"], ""),
            add(format!("{}{}", key(), UNDER[0]), &["/ve"], &command),
        ])
    }

    /// Whether `answer`, `reg query <key> /ve`'s, is this program's registration.
    pub fn is_ours(answer: &str) -> bool {
        answer.lines().any(|line| {
            line.split_once("REG_SZ")
                .is_some_and(|(_, text)| text.trim() == OURS)
        })
    }

    /// Whether `answer`, `reg query <key> /s`'s, lists keys that registering did not make.
    pub fn holds_more(answer: &str) -> bool {
        let root = format!(r"HKEY_CURRENT_USER\Software\Classes\{SCHEME}");
        answer
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("HKEY_"))
            .any(|line| {
                let known = std::iter::once("").chain(UNDER);
                !known
                    .map(|under| format!("{root}{under}"))
                    .any(|k| k.eq_ignore_ascii_case(line))
            })
    }
}

#[cfg(not(windows))]
use linux as system;
#[cfg(windows)]
use windows as system;

#[cfg(not(windows))]
mod linux {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    use h3_battle_client::writes;

    use super::desktop;

    /// The user's folders the registration is written to.
    pub struct Places {
        /// The data (`$XDG_DATA_HOME`, else `~/.local/share`).
        pub data: PathBuf,
        /// The settings (`$XDG_CONFIG_HOME`, else `~/.config`).
        pub config: PathBuf,
    }

    impl Places {
        /// The user's.
        fn find() -> Result<Self, String> {
            // An adapter's ambient input.
            let absolute = |name: &str| {
                std::env::var_os(name)
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
            };
            let home = absolute("HOME");
            let place = |name: &str, under: &str| {
                absolute(name)
                    .or_else(|| home.as_ref().map(|h| h.join(under)))
                    .ok_or_else(|| format!("neither HOME nor {name} is set"))
            };
            Ok(Self {
                data: place("XDG_DATA_HOME", ".local/share")?,
                config: place("XDG_CONFIG_HOME", ".config")?,
            })
        }

        fn applications(&self) -> PathBuf {
            self.data.join("applications")
        }
    }

    /// Whether the system's `program` ran with `args` and was content.
    fn ran(program: &str, args: &[&str]) -> bool {
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    pub fn register(exe: &str) -> Result<Vec<String>, String> {
        register_in(&Places::find()?, exe, &ran)
    }

    pub fn unregister() -> Result<Vec<String>, String> {
        unregister_in(&Places::find()?, &ran)
    }

    /// The entry at `file`: ours, another's, or none.
    fn entry_at(file: &Path) -> Result<Option<bool>, String> {
        match fs::read_to_string(file) {
            Ok(text) => Ok(Some(text.lines().any(|line| line == desktop::OURS))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", file.display())),
        }
    }

    pub fn register_in(
        places: &Places,
        exe: &str,
        ran: &dyn Fn(&str, &[&str]) -> bool,
    ) -> Result<Vec<String>, String> {
        let dir = places.applications();
        let file = dir.join(desktop::FILE);
        if entry_at(&file)? == Some(false) {
            return Err(format!("{}: not this program's, left", file.display()));
        }
        h3_battle_client::connect::write(&file, &desktop::entry(exe))?;
        let mut lines = vec![format!("{} runs {exe}", file.display())];
        // The list of what opens what that the desktops read, made anew.
        ran("update-desktop-database", &[&dir.to_string_lossy()]);
        let kind = desktop::kind();
        lines.push(if ran("xdg-mime", &["default", desktop::FILE, &kind]) {
            format!("the {}:// links open with it", super::SCHEME)
        } else {
            format!(
                "`xdg-mime default {} {kind}` did not run (xdg-utils): the desktop may ask what \
                 opens a link",
                desktop::FILE
            )
        });
        Ok(lines)
    }

    pub fn unregister_in(
        places: &Places,
        ran: &dyn Fn(&str, &[&str]) -> bool,
    ) -> Result<Vec<String>, String> {
        let dir = places.applications();
        let file = dir.join(desktop::FILE);
        match entry_at(&file)? {
            None => return Ok(vec!["nothing registered".to_owned()]),
            Some(false) => return Err(format!("{}: not this program's, left", file.display())),
            Some(true) => {}
        }
        writes::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let mut lines = vec![format!("{} removed", file.display())];
        // Where `xdg-mime default` wrote its name, the older place too.
        for list in [
            places.config.join("mimeapps.list"),
            dir.join("mimeapps.list"),
        ] {
            let Ok(text) = fs::read_to_string(&list) else {
                continue;
            };
            if let Some(left) = desktop::without(&text, &desktop::kind(), desktop::FILE) {
                h3_battle_client::connect::write(&list, &left)?;
                lines.push(format!("{}: its name removed", list.display()));
            }
        }
        ran("update-desktop-database", &[&dir.to_string_lossy()]);
        Ok(lines)
    }
}

#[cfg(windows)]
mod windows {
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    use super::registry::{self, key};

    /// Runs the system's own `reg.exe`: its answer, none when it refuses (a key not there).
    fn reg(args: &[String]) -> Result<Option<String>, String> {
        let root = std::env::var_os("SystemRoot").ok_or("SystemRoot is not set")?;
        let program = PathBuf::from(root).join("System32").join("reg.exe");
        let out = Command::new(&program)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("{}: {e}", program.display()))?;
        let answer = String::from_utf8_lossy(&out.stdout).into_owned();
        Ok(out.status.success().then_some(answer))
    }

    fn told(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| (*a).to_owned()).collect()
    }

    /// The registration there is: ours, another program's, or none.
    fn there() -> Result<Option<bool>, String> {
        if reg(&told(&["query", &key()]))?.is_none() {
            return Ok(None);
        }
        let text = reg(&told(&["query", &key(), "/ve"]))?;
        Ok(Some(text.is_some_and(|t| registry::is_ours(&t))))
    }

    fn done(args: &[String]) -> Result<(), String> {
        reg(args)?
            .map(|_| ())
            .ok_or_else(|| format!("reg.exe refused: {}", args[..2].join(" ")))
    }

    pub fn register(exe: &str) -> Result<Vec<String>, String> {
        let adds = registry::adds(exe)?;
        if there()? == Some(false) {
            return Err(format!("{}: another program's, left", key()));
        }
        for add in &adds {
            done(add)?;
        }
        Ok(vec![
            format!("{} runs {exe}", key()),
            format!("the {}:// links open with it", super::SCHEME),
        ])
    }

    pub fn unregister() -> Result<Vec<String>, String> {
        match there()? {
            None => return Ok(vec!["nothing registered".to_owned()]),
            Some(false) => return Err(format!("{}: another program's, left", key())),
            Some(true) => {}
        }
        let all = reg(&told(&["query", &key(), "/s"]))?.unwrap_or_default();
        if registry::holds_more(&all) {
            // Something of another program's in the key: only the values registering wrote.
            let command = format!("{}{}", key(), registry::UNDER[0]);
            done(&told(&["delete", &command, "/ve", "/f"]))?;
            done(&told(&["delete", &key(), "/v", "URL Protocol", "/f"]))?;
            done(&told(&["delete", &key(), "/ve", "/f"]))?;
            return Ok(vec![format!("{}: this program's values removed", key())]);
        }
        done(&told(&["delete", &key(), "/f"]))?;
        Ok(vec![format!("{} removed", key())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| (*a).to_owned()).collect()
    }

    #[test]
    fn a_link_is_one_address_of_the_scheme_and_never_told_back() {
        for link in [
            "h3://play/x?s=wss%3A%2F%2Fa&g=1",
            "H3://a",
            "h3://[::1]:8443/#f",
        ] {
            assert_eq!(check(&args(&[link])), Ok(link));
        }
        let long = format!("h3://{}", "a".repeat(MOST));
        for bad in [
            &[][..],
            // A quote in a link splits Windows' command line: a second argument is refused.
            &["h3://a", "shell"],
            &["h3://a", "--install", "/x"],
            &["--install"],
            &[""],
            &["h3://"],
            &["h3:a"],
            &["https://a"],
            &["h3x://a"],
            &["h3://a b"],
            &["h3://a\"b"],
            &["h3://a\\b"],
            &["h3://a\u{1b}[2Jb"],
            &["h3://a\nb"],
            &["h3://\u{e4}"],
            &[&long],
        ] {
            let why = check(&args(bad)).unwrap_err();
            assert!(!why.chars().any(char::is_control), "{bad:?}: {why}");
            assert!(!why.contains("a\"b") && !why.contains("aaaa"), "{why}");
        }
        let not_yet = open(&args(&["h3://secret"])).unwrap_err();
        assert!(not_yet.contains("cannot open h3:// links yet"), "{not_yet}");
        assert!(!not_yet.contains("secret"), "{not_yet}");
    }

    #[test]
    fn the_desktop_entry_runs_the_program_with_the_link_as_one_word() {
        let exec = |exe: &str| {
            let entry = desktop::entry(exe);
            let line = entry.lines().find_map(|l| l.strip_prefix("Exec="));
            line.unwrap().to_owned()
        };
        assert_eq!(exec("/opt/h3/h3-client"), "/opt/h3/h3-client open %u");
        // Quoted when it must be, in the file's own escapes; a `%` is no field.
        assert_eq!(exec("/a b/h3-client"), "\"/a b/h3-client\" open %u");
        assert_eq!(exec("/a%u/h3"), "/a%%u/h3 open %u");
        assert_eq!(exec("/a$b\\c/h3"), r#""/a\\$b\\\\c/h3" open %u"#);
        assert_eq!(exec("/a;b/h3"), "\"/a;b/h3\" open %u");
        let entry = desktop::entry("/opt/h3-client");
        for line in ["MimeType=x-scheme-handler/h3;", "TryExec=/opt/h3-client"] {
            assert!(entry.lines().any(|l| l == line), "{entry}");
        }
    }

    #[test]
    fn the_name_alone_leaves_the_user_s_list() {
        let (kind, file) = (desktop::kind(), desktop::FILE);
        let text = format!(
            "[Default Applications]\nx-scheme-handler/http=b.desktop\n{kind}={file}\n\n\
             [Added Associations]\n{kind}=a.desktop;{file};b.desktop;\n{kind}x={file}\n"
        );
        let left = desktop::without(&text, &kind, file).unwrap();
        assert_eq!(
            left,
            format!(
                "[Default Applications]\nx-scheme-handler/http=b.desktop\n\n\
                 [Added Associations]\n{kind}=a.desktop;b.desktop;\n{kind}x={file}\n"
            )
        );
        assert_eq!(desktop::without(&left, &kind, file), None);
        assert_eq!(desktop::without("", &kind, file), None);
    }

    #[test]
    fn the_registry_keeps_the_program_and_the_link_in_quotes() {
        let adds = registry::adds(r"C:\Games\homm3 client\h3-client.exe").unwrap();
        assert_eq!(
            adds[0][..3],
            args(&["add", r"HKCU\Software\Classes\h3", "/ve"])
        );
        assert_eq!(
            adds[1],
            args(&[
                "add",
                r"HKCU\Software\Classes\h3",
                "/v",
                "URL Protocol",
                "/t",
                "REG_SZ",
                "/d",
                "",
                "/f"
            ])
        );
        assert_eq!(
            adds[2],
            args(&[
                "add",
                r"HKCU\Software\Classes\h3\shell\open\command",
                "/ve",
                "/t",
                "REG_SZ",
                "/d",
                r#""C:\Games\homm3 client\h3-client.exe" open "%1""#,
                "/f"
            ])
        );
        assert!(registry::adds(r"C:\100%1\h3-client.exe").is_err());
    }

    #[test]
    fn the_registry_s_answers_tell_whose_the_links_are() {
        let ours = "\r\nHKEY_CURRENT_USER\\Software\\Classes\\h3\r\n    (Standard)    REG_SZ    \
                    URL:h3 link (homm3, unofficial)\r\n\r\n";
        assert!(registry::is_ours(ours));
        assert!(!registry::is_ours(&ours.replace("homm3", "another")));
        assert!(!registry::is_ours(""));
        let root = "HKEY_CURRENT_USER\\Software\\Classes\\h3";
        let all = format!(
            "\r\n{root}\r\n    URL Protocol    REG_SZ    \r\n\r\n{root}\\shell\r\n\r\n\
             {root}\\shell\\open\r\n\r\n{root}\\shell\\open\\command\r\n    (Default)    REG_SZ    \
             \"C:\\h3-client.exe\" open \"%1\"\r\n"
        );
        assert!(!registry::holds_more(&all));
        assert!(registry::holds_more(&format!(
            "{all}\r\n{root}\\DefaultIcon\r\n"
        )));
    }

    #[cfg(not(windows))]
    #[test]
    fn registering_and_taking_it_back_leaves_the_user_s_files_as_they_were() {
        use std::cell::RefCell;
        use std::fs;

        let root = std::env::temp_dir().join(format!("h3-link-{}", std::process::id()));
        let places = linux::Places {
            data: root.join("data"),
            config: root.join("config"),
        };
        fs::create_dir_all(&places.config).unwrap();
        let list = places.config.join("mimeapps.list");
        let before = "[Default Applications]\nx-scheme-handler/http=b.desktop\n";
        fs::write(&list, before).unwrap();
        // `xdg-mime default` as the system's does it: a line under its heading.
        let called = RefCell::new(Vec::new());
        let ran = |program: &str, args: &[&str]| {
            called
                .borrow_mut()
                .push(format!("{program} {}", args.join(" ")));
            if program == "xdg-mime" {
                fs::write(&list, format!("{before}{}={}\n", args[2], args[1])).unwrap();
            }
            true
        };
        let file = root.join("data/applications").join(desktop::FILE);
        let said = linux::register_in(&places, "/opt/h3-client", &ran).unwrap();
        assert!(said[1].contains("h3:// links open with it"), "{said:?}");
        assert_eq!(
            called.borrow().last().unwrap(),
            "xdg-mime default homm3-h3-link.desktop x-scheme-handler/h3"
        );
        // Again, from another folder: the entry is this program's to write over.
        linux::register_in(&places, "/opt/new/h3-client", &ran).unwrap();
        assert!(
            fs::read_to_string(&file)
                .unwrap()
                .contains("/opt/new/h3-client open %u")
        );
        let said = linux::unregister_in(&places, &ran).unwrap();
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(!file.exists());
        assert_eq!(fs::read_to_string(&list).unwrap(), before);
        let nothing = linux::unregister_in(&places, &ran);
        assert_eq!(nothing, Ok(vec!["nothing registered".to_owned()]));
        // Another's entry of the name is neither written over nor removed.
        fs::write(&file, "[Desktop Entry]\n").unwrap();
        assert!(linux::register_in(&places, "/opt/h3-client", &ran).is_err());
        assert!(linux::unregister_in(&places, &ran).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "[Desktop Entry]\n");
        // Without `xdg-mime` the entry still stands, and the line says what is left to do.
        fs::remove_file(&file).unwrap();
        let said = linux::register_in(&places, "/opt/h3-client", &|_, _| false).unwrap();
        assert!(said[1].contains("did not run"), "{said:?}");
        assert!(file.is_file());
        fs::remove_dir_all(&root).unwrap();
    }
}
