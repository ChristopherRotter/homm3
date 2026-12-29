//! The `hommage://` links (E22 M4, decision 8; the project's name, Q2, CLT-Q190): `hommage
//! register-link` has the user's system start this program for them, `unregister-link` takes that
//! back, `open <link>` is what the system then runs. All of it is the user's own: no
//! administrator's rights, nothing outside the user's settings.
//!
//! - **Linux**: a desktop entry of the user's ([`entry`]: `hommage-link.desktop` in
//!   `$XDG_DATA_HOME/applications`), then `xdg-mime default` for `x-scheme-handler/hommage` when
//!   the system has it. Taken back: the entry, and its name in the user's `mimeapps.list` alone, an
//!   entry already gone too.
//! - **Windows**: `HKCU\Software\Classes\hommage` by the system's `reg.exe` (no code for the
//!   registry). Taken back: the values registering wrote, and each key nothing is left in.
//! - **Another program's registration is neither overwritten nor taken back**: who opens the links
//!   is asked first (`xdg-mime query default`; the key), and one that is not this program is told
//!   and left. On Windows one for all users (`HKLM`) stands behind the user's own by the system's
//!   rule: told as registering puts this program before it.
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
pub const SCHEME: &str = "hommage";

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
        ([], false) => program().and_then(|exe| system::unregister(&exe)),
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
            say!("{command}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The program `from` is `to` now (an update, `crate::first`): links that ran the one run the other.
/// What there is to tell; nothing when they did not.
#[must_use]
pub fn follow(from: &std::path::Path, to: &std::path::Path) -> Vec<String> {
    let (Some(from), Some(to)) = (from.to_str(), to.to_str()) else {
        return Vec::new();
    };
    if from == to {
        return Vec::new();
    }
    system::follow(from, to)
        .unwrap_or_else(|e| vec![format!("the {SCHEME}:// links still run {from}: {e}")])
}

/// This program's path as text the system can keep.
fn program() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("this program's path: {e}"))?;
    exe.to_str()
        .filter(|path| exe.is_file() && !path.chars().any(char::is_control))
        .map(str::to_owned)
        .ok_or_else(|| format!("{}: a path the system cannot keep", exe.display()))
}

/// Refuses a path with a character the systems read as their own in a link's command line: `%`
/// (`%1`; a desktop entry may write it `%%`, but GLib then looks for a program of that name).
fn keeps(exe: &str) -> Result<(), String> {
    if exe.contains(['"', '%']) {
        return Err(format!(
            "{exe}: a `%` or a quote in the path, which a link's command line cannot hold; unpack \
             the program elsewhere"
        ));
    }
    Ok(())
}

/// What registering tells of who opens the links: the system decides, and may ask.
fn registered() -> String {
    format!("registered for {SCHEME}:// links: a browser opens them with it, and may ask first")
}

/// The desktop entry (freedesktop.org's specification).
#[cfg_attr(windows, allow(dead_code))]
mod desktop {
    use super::SCHEME;

    /// The entry's file name, the name the user's settings know it by.
    pub const FILE: &str = "hommage-link.desktop";
    /// The line that tells the entry as this program's own.
    pub const OURS: &str = "X-HoMMage-Link=1";

    /// The line of the entry that names its program.
    pub fn runs(exe: &str) -> String {
        format!("TryExec={}", value(exe))
    }

    /// The kind of thing the entry opens.
    pub fn kind() -> String {
        format!("x-scheme-handler/{SCHEME}")
    }

    /// The desktop entry that runs `exe` for a link: not in the menus, gone with the program
    /// (`TryExec`).
    pub fn entry(exe: &str) -> String {
        format!(
            "[Desktop Entry]\nType=Application\nName=HoMMage (unofficial)\n\
             Comment=An unofficial rules engine for Heroes III: opens the {SCHEME}:// links of a \
             server's pages\n{}\nExec={} open %u\n\
             Terminal=false\nNoDisplay=true\nMimeType={};\n{OURS}\n",
            runs(exe),
            value(&word(exe)),
            kind()
        )
    }

    /// `exe` (without a `%`: [`super::keeps`]) as the first word of `Exec`: quoted only when it
    /// holds a character that must be (a plain `xdg-open` does not know the quotes).
    fn word(exe: &str) -> String {
        let plain = |c: char| c.is_alphanumeric() || "/._-+:@,".contains(c);
        if exe.chars().all(plain) {
            return exe.to_owned();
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

/// The registry's side: what `reg.exe` is told and what its answers mean, by a function that runs
/// it, so that the rules are tested on any system.
#[cfg_attr(not(windows), allow(dead_code))]
mod registry {
    use super::SCHEME;

    /// `reg.exe` run with its arguments: its answer, none when it refuses (a key or a value that
    /// is not there).
    pub type Reg<'a> = &'a dyn Fn(&[&str]) -> Result<Option<String>, String>;

    /// The key of the links, the user's own.
    pub fn key() -> String {
        format!(r"HKCU\Software\Classes\{SCHEME}")
    }

    /// The same for all users, a program installed for them.
    fn of_all() -> String {
        format!(r"HKLM\Software\Classes\{SCHEME}")
    }

    /// The key's own text: it tells the registration as this program's.
    pub const OURS: &str = "URL:HoMMage, an unofficial rules engine for Heroes III";

    /// The value that marks a link's scheme.
    const MARK: &str = "URL Protocol";

    /// The keys under the links' that registering makes, the deepest first.
    pub const UNDER: [&str; 3] = [r"\shell\open\command", r"\shell\open", r"\shell"];

    /// Whether `command`, kept for a link, runs a program called as the one at `exe`, in whatever
    /// folder.
    fn runs(command: &str, exe: &str) -> bool {
        let file = exe.rsplit('\\').next().unwrap_or(exe);
        let end = format!("\\{file}\" open \"%1\"").to_ascii_lowercase();
        command.to_ascii_lowercase().ends_with(&end)
    }

    /// The command line kept for a link: the program and the link each in quotes.
    ///
    /// # Errors
    /// [`super::keeps`]'s.
    pub fn command(exe: &str) -> Result<String, String> {
        super::keeps(exe)?;
        Ok(format!("\"{exe}\" open \"%1\""))
    }

    /// Whose the links are.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Whose {
        Nobody,
        Ours,
        Another,
    }

    /// The text of the unnamed value in `answer`, `reg query <key> /ve`'s (its name there is in
    /// the system's language).
    fn unnamed(answer: &str) -> Option<&str> {
        answer
            .lines()
            .find_map(|line| Some(line.split_once("REG_SZ")?.1.trim()))
    }

    /// Whether `answer`, `reg query <at>`'s, lists no value and no key under it: a line of a key
    /// is the one asked for itself, written whole (`HKEY_CURRENT_USER\…`), or one under it.
    fn is_empty(answer: &str, at: &str) -> bool {
        let depth = |key: &str| key.trim().matches('\\').count();
        !answer.lines().any(|line| {
            line.contains(" REG_") || line.starts_with("HKEY_") && depth(line) > depth(at)
        })
    }

    /// Whose they are, asked by the program at `exe`.
    fn whose(exe: &str, reg: Reg<'_>) -> Result<Whose, String> {
        let Some(all) = reg(&["query", &key()])? else {
            return Ok(Whose::Nobody);
        };
        if is_empty(&all, &key()) {
            return Ok(Whose::Nobody);
        }
        let root = reg(&["query", &key(), "/ve"])?;
        // A program that took the links over may have left the key's text as it was.
        let command = reg(&["query", &format!("{}{}", key(), UNDER[0]), "/ve"])?;
        let kept = command.as_deref().and_then(unnamed);
        let another = kept.is_some_and(|c| c.contains(".exe") && !runs(c, exe));
        Ok(
            if root.as_deref().and_then(unnamed) == Some(OURS) && !another {
                Whose::Ours
            } else {
                Whose::Another
            },
        )
    }

    /// Runs `reg.exe` for something that must succeed.
    fn done(reg: Reg<'_>, args: &[&str]) -> Result<(), String> {
        reg(args)?
            .map(|_| ())
            .ok_or_else(|| format!("reg.exe refused: {}", args[..2].join(" ")))
    }

    /// Registers `exe` for the links.
    ///
    /// # Errors
    /// [`command`]'s, another program's registration, or `reg.exe`.
    pub fn register(exe: &str, reg: Reg<'_>) -> Result<Vec<String>, String> {
        let (key, command) = (key(), command(exe)?);
        if whose(exe, reg)? == Whose::Another {
            return Err(format!("{key}: another program's, left"));
        }
        set(&command, reg)?;
        let mut lines = vec![format!("{key} runs {exe}"), super::registered()];
        if reg(&["query", &of_all()])?.is_some() {
            lines.push(format!(
                "another program is registered for all users of this machine ({}): this one comes \
                 before it for you until `{} unregister-link`",
                of_all(),
                h3_battle_client::version::program()
            ));
        }
        Ok(lines)
    }

    /// Writes the registration with the command line `command`.
    fn set(command: &str, reg: Reg<'_>) -> Result<(), String> {
        let key = key();
        let deepest = format!("{key}{}", UNDER[0]);
        for (at, value, data) in [
            (&key, &["/ve"][..], OURS),
            (&key, &["/v", MARK], ""),
            (&deepest, &["/ve"], command),
        ] {
            let what = ["/t", "REG_SZ", "/d", data, "/f"];
            done(reg, &[&["add", at], value, &what].concat())?;
        }
        Ok(())
    }

    /// Registers `to` where `from` is registered now: told by its whole path (in letters of any case,
    /// as Windows takes it), so that it is this project's whatever either is called.
    ///
    /// # Errors
    /// [`command`]'s, or `reg.exe`.
    pub fn follow(from: &str, to: &str, reg: Reg<'_>) -> Result<Vec<String>, String> {
        let now = reg(&["query", &format!("{}{}", key(), UNDER[0]), "/ve"])?;
        let runs = |now: &str| command(from).is_ok_and(|from| now.eq_ignore_ascii_case(&from));
        if !now.as_deref().and_then(unnamed).is_some_and(runs) {
            return Ok(Vec::new());
        }
        set(&command(to)?, reg)?;
        Ok(vec![format!("{} runs {to}", key())])
    }

    /// Takes back what [`register`] of the program at `exe` wrote: its values, then each key with
    /// nothing left in it.
    ///
    /// # Errors
    /// Another program's registration, or `reg.exe`.
    pub fn unregister(exe: &str, reg: Reg<'_>) -> Result<Vec<String>, String> {
        let key = key();
        match whose(exe, reg)? {
            Whose::Nobody => return Ok(vec!["nothing registered".to_owned()]),
            Whose::Another => return Err(format!("{key}: another program's, left")),
            Whose::Ours => {}
        }
        let keys = UNDER.map(|under| format!("{key}{under}"));
        // The key's text, that tells it as this program's, goes last: a stop in between leaves
        // what the next run takes for its own.
        for args in [
            &["query", &keys[0], "/ve"][..],
            &["query", &key, "/v", MARK],
            &["query", &key, "/ve"],
        ] {
            if reg(args)?.is_some() {
                done(reg, &[&["delete"], &args[1..], &["/f"]].concat())?;
            }
        }
        let mut left = false;
        for at in keys.iter().chain([&key]) {
            match reg(&["query", at])? {
                Some(answer) if is_empty(&answer, at) => done(reg, &["delete", at, "/f"])?,
                Some(_) => left = true,
                None => {}
            }
        }
        Ok(vec![if left {
            format!("{key}: this program's values removed; another program's in it left")
        } else {
            format!("{key} removed")
        }])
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

        /// The lists of what opens what: `xdg-mime default` writes the first, older ones the
        /// second.
        fn lists(&self) -> [PathBuf; 2] {
            [self.config.clone(), self.applications()].map(|dir| dir.join("mimeapps.list"))
        }
    }

    /// Runs one of the system's programs with arguments: its answer, none when it is not there or
    /// not content.
    pub type Ran<'a> = &'a dyn Fn(&str, &[&str]) -> Option<String>;

    #[expect(
        clippy::disallowed_methods,
        reason = "xdg-mime and update-desktop-database, their folders asked before"
    )]
    fn ran(program: &str, args: &[&str]) -> Option<String> {
        let out = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub fn register(exe: &str) -> Result<Vec<String>, String> {
        register_in(&Places::find()?, exe, &ran)
    }

    /// The entry tells itself as this program's, whatever its file is called.
    pub fn unregister(_exe: &str) -> Result<Vec<String>, String> {
        unregister_in(&Places::find()?, &ran)
    }

    pub fn follow(from: &str, to: &str) -> Result<Vec<String>, String> {
        follow_in(&Places::find()?, from, to, &ran)
    }

    /// Registers `to` where `from` is registered now.
    pub fn follow_in(
        places: &Places,
        from: &str,
        to: &str,
        ran: Ran<'_>,
    ) -> Result<Vec<String>, String> {
        let file = places.applications().join(desktop::FILE);
        let now = fs::read_to_string(&file).unwrap_or_default();
        let has = |line: &str| now.lines().any(|l| l == line);
        if has(desktop::OURS) && has(&desktop::runs(from)) {
            register_in(places, to, ran)
        } else {
            Ok(Vec::new())
        }
    }

    /// The entry at `file`: ours, another's, or none.
    fn entry_at(file: &Path) -> Result<Option<bool>, String> {
        match fs::read_to_string(file) {
            Ok(text) => Ok(Some(text.lines().any(|line| line == desktop::OURS))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", file.display())),
        }
    }

    /// The cache of the entries in `dir` made anew, but in an installation of the original's.
    fn renew(dir: &Path, ran: Ran<'_>) {
        if writes::guard(dir).is_ok() {
            ran("update-desktop-database", &[&dir.to_string_lossy()]);
        }
    }

    pub fn register_in(places: &Places, exe: &str, ran: Ran<'_>) -> Result<Vec<String>, String> {
        super::keeps(exe)?;
        // The system's program writes these itself: asked before anything is.
        for list in places.lists() {
            writes::guard(&list)?;
        }
        let kind = desktop::kind();
        // Who opens them now, in the user's settings or by a program's own entry.
        if let Some(name) = ran("xdg-mime", &["query", "default", &kind])
            && let name = name.trim()
            && !name.is_empty()
            && name != desktop::FILE
        {
            return Err(format!(
                "another program opens the {}:// links ({}), left; take it back there first",
                super::SCHEME,
                h3_battle_client::connect::printable(name)
            ));
        }
        let dir = places.applications();
        let file = dir.join(desktop::FILE);
        if entry_at(&file)? == Some(false) {
            return Err(format!("{}: not this program's, left", file.display()));
        }
        h3_battle_client::connect::write(&file, &desktop::entry(exe))?;
        let mut lines = vec![format!("{} runs {exe}", file.display())];
        renew(&dir, ran);
        let set = ran("xdg-mime", &["default", desktop::FILE, &kind]);
        lines.push(if set.is_some() {
            super::registered()
        } else {
            format!(
                "`xdg-mime default {} {kind}` did not run (xdg-utils): the desktop may ask what \
                 opens a link",
                desktop::FILE
            )
        });
        Ok(lines)
    }

    pub fn unregister_in(places: &Places, ran: Ran<'_>) -> Result<Vec<String>, String> {
        let dir = places.applications();
        let file = dir.join(desktop::FILE);
        let mut lines = Vec::new();
        match entry_at(&file)? {
            // Its name may be left in the lists all the same.
            None => {}
            Some(false) => return Err(format!("{}: not this program's, left", file.display())),
            Some(true) => {
                writes::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
                lines.push(format!("{} removed", file.display()));
            }
        }
        // Where `xdg-mime default` wrote its name, the older place too.
        for list in places.lists() {
            let Ok(text) = fs::read_to_string(&list) else {
                continue;
            };
            if let Some(left) = desktop::without(&text, &desktop::kind(), desktop::FILE) {
                h3_battle_client::connect::write(&list, &left)?;
                lines.push(format!("{}: its name removed", list.display()));
            }
        }
        if lines.is_empty() {
            return Ok(vec!["nothing registered".to_owned()]);
        }
        renew(&dir, ran);
        Ok(lines)
    }
}

#[cfg(windows)]
mod windows {
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    use super::registry;

    /// Runs the system's own `reg.exe`: it writes to the registry, no file.
    #[expect(clippy::disallowed_methods, reason = "the registry's own program")]
    fn reg(args: &[&str]) -> Result<Option<String>, String> {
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

    pub fn register(exe: &str) -> Result<Vec<String>, String> {
        registry::register(exe, &reg)
    }

    pub fn unregister(exe: &str) -> Result<Vec<String>, String> {
        registry::unregister(exe, &reg)
    }

    pub fn follow(from: &str, to: &str) -> Result<Vec<String>, String> {
        registry::follow(from, to, &reg)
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
            "hommage://play/x?s=wss%3A%2F%2Fa&g=1",
            "HoMMage://a",
            "hommage://[::1]:8443/#f",
        ] {
            assert_eq!(check(&args(&[link])), Ok(link));
        }
        let long = format!("hommage://{}", "a".repeat(MOST));
        for bad in [
            &[][..],
            // A quote in a link splits Windows' command line: a second argument is refused.
            &["hommage://a", "shell"],
            &["hommage://a", "--install", "/x"],
            &["--install"],
            &[""],
            &["hommage://"],
            &["hommage:a"],
            &["https://a"],
            &["hommagex://a"],
            &["hommage://a b"],
            &["hommage://a\"b"],
            &["hommage://a\\b"],
            &["hommage://a\u{1b}[2Jb"],
            &["hommage://a\nb"],
            &["hommage://\u{e4}"],
            &[&long],
        ] {
            let why = check(&args(bad)).unwrap_err();
            assert!(!why.chars().any(char::is_control), "{bad:?}: {why}");
            assert!(!why.contains("a\"b") && !why.contains("aaaa"), "{why}");
        }
        let not_yet = open(&args(&["hommage://secret"])).unwrap_err();
        assert!(
            not_yet.contains("cannot open hommage:// links yet"),
            "{not_yet}"
        );
        assert!(!not_yet.contains("secret"), "{not_yet}");
    }

    #[test]
    fn the_desktop_entry_runs_the_program_with_the_link_as_one_word() {
        let exec = |exe: &str| {
            let entry = desktop::entry(exe);
            let line = entry.lines().find_map(|l| l.strip_prefix("Exec="));
            line.unwrap().to_owned()
        };
        assert_eq!(exec("/opt/games/hommage"), "/opt/games/hommage open %u");
        // Quoted when it must be, in the file's own escapes; a `%` is no field.
        assert_eq!(exec("/a b/hommage"), "\"/a b/hommage\" open %u");
        assert_eq!(exec("/a$b\\c/hommage"), r#""/a\\$b\\\\c/hommage" open %u"#);
        assert_eq!(exec("/a;b/hommage"), "\"/a;b/hommage\" open %u");
        let entry = desktop::entry("/opt/hommage");
        for line in ["MimeType=x-scheme-handler/hommage;", "TryExec=/opt/hommage"] {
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

    /// The registry as `reg.exe` shows it: its keys in full, each with its values, the unnamed one
    /// under `""`.
    #[derive(Default)]
    struct Hive(std::cell::RefCell<Keys>);

    type Keys = std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>;

    impl Hive {
        /// The name `reg.exe` answers a key's with.
        fn whole(key: &str) -> String {
            key.replacen("HKCU", "HKEY_CURRENT_USER", 1)
                .replacen("HKLM", "HKEY_LOCAL_MACHINE", 1)
        }

        /// Puts the value `name` into `key`, made with those above it.
        fn put(&self, key: &str, name: &str, data: &str) {
            let whole = Self::whole(key);
            let mut keys = self.0.borrow_mut();
            for (at, _) in whole.match_indices('\\') {
                keys.entry(whole[..at].to_owned()).or_default();
            }
            let values = keys.entry(whole).or_default();
            values.insert(name.to_owned(), data.to_owned());
        }

        /// What it holds under the links' key of the user's.
        fn links(&self) -> Vec<String> {
            let root = Self::whole(&registry::key());
            let keys = self.0.borrow();
            let mut out = Vec::new();
            for (key, values) in keys.range(root.clone()..) {
                if let Some(under) = key.strip_prefix(&root) {
                    out.push(under.to_owned());
                    out.extend(values.iter().map(|(n, d)| format!("{under}:{n}={d}")));
                }
            }
            out
        }

        fn run(&self, args: &[&str]) -> Option<String> {
            let key = Self::whole(args[1]);
            let named = match args.get(2).copied() {
                Some("/ve") => Some(""),
                Some("/v") => Some(args[3]),
                _ => None,
            };
            let mut keys = self.0.borrow_mut();
            let line = |name: &str, data: &str| {
                let name = if name.is_empty() { "(Standard)" } else { name };
                format!("    {name}    REG_SZ    {data}\r\n")
            };
            match (args[0], named) {
                ("add", Some(name)) => {
                    let data = args.iter().position(|a| *a == "/d").unwrap();
                    drop(keys);
                    self.put(args[1], name, args[data + 1]);
                }
                ("query", Some(name)) => {
                    let data = keys.get(&key)?.get(name)?;
                    return Some(format!("\r\n{key}\r\n{}\r\n", line(name, data)));
                }
                ("query", None) => {
                    let values = keys.get(&key)?;
                    let mut out = format!("\r\n{key}\r\n");
                    out.extend(values.iter().map(|(n, d)| line(n, d)));
                    let under = |k: &&String| {
                        k.strip_prefix(&format!("{key}\\"))
                            .is_some_and(|rest| !rest.contains('\\'))
                    };
                    out.extend(keys.keys().filter(under).map(|k| format!("{k}\r\n")));
                    return Some(out);
                }
                ("delete", Some(name)) => {
                    keys.get_mut(&key)?.remove(name)?;
                }
                ("delete", None) => {
                    keys.get(&key)?;
                    keys.retain(|k, _| *k != key && !k.starts_with(&format!("{key}\\")));
                }
                _ => panic!("{args:?}"),
            }
            Some(String::new())
        }

        fn register(&self, exe: &str) -> Result<Vec<String>, String> {
            registry::register(exe, &|args| Ok(self.run(args)))
        }

        fn unregister(&self) -> Result<Vec<String>, String> {
            registry::unregister(EXE, &|args| Ok(self.run(args)))
        }

        fn follow(&self, from: &str, to: &str) -> Result<Vec<String>, String> {
            registry::follow(from, to, &|args| Ok(self.run(args)))
        }
    }

    const EXE: &str = r"C:\Games\HoMMage client\hommage.exe";

    #[test]
    fn the_registry_keeps_the_program_and_the_link_in_quotes() {
        let hive = Hive::default();
        let before = hive.links();
        let said = hive.register(EXE).unwrap();
        assert_eq!(said.len(), 2, "{said:?}");
        let there = [
            "",
            ":=URL:HoMMage, an unofficial rules engine for Heroes III",
            ":URL Protocol=",
            r"\shell",
            r"\shell\open",
            r"\shell\open\command",
            r#"\shell\open\command:="C:\Games\HoMMage client\hommage.exe" open "%1""#,
        ];
        assert_eq!(hive.links(), there);
        // Again, from another folder: this program's to write over.
        hive.register(r"D:\games\hommage.exe").unwrap();
        assert!(hive.links()[6].contains(r"D:\games\"));
        assert!(hive.register(r"C:\100%1\hommage.exe").is_err());
        let said = hive.unregister().unwrap();
        assert!(said[0].ends_with(r"\hommage removed"), "{said:?}");
        assert_eq!(hive.links(), before);
        let nothing = hive.unregister();
        assert_eq!(nothing, Ok(vec!["nothing registered".to_owned()]));
        // Its file goes by the name it has (a checkout's is cargo's), not by a letter's case.
        hive.register(r"C:\src\h3-client.exe").unwrap();
        assert!(hive.unregister().unwrap_err().contains("another"));
        let run = |args: &[&str]| Ok(hive.run(args));
        registry::unregister(r"C:\SRC\H3-Client.EXE", &run).unwrap();
        assert_eq!(hive.links(), before);
    }

    /// E22 M4 T8: an update may give the program another name, and the links go with it.
    #[test]
    fn the_registry_s_links_follow_an_updated_program() {
        let hive = Hive::default();
        let to = r"C:\Games\HoMMage client\another.exe";
        // Nothing registered, another copy of the program, another program: left.
        assert_eq!(hive.follow(EXE, to), Ok(Vec::new()));
        assert!(hive.links().is_empty());
        hive.register(r"D:\games\hommage.exe").unwrap();
        let before = hive.links();
        assert_eq!(hive.follow(EXE, to), Ok(Vec::new()));
        assert_eq!(hive.links(), before);
        hive.register(EXE).unwrap();
        // A folder as a person types it.
        let typed = EXE.to_ascii_lowercase();
        assert_eq!(hive.follow(&typed, to).unwrap().len(), 1);
        assert!(hive.links()[6].contains(r"\another.exe"));
        // A path the registry cannot keep leaves the links as they are.
        let before = hive.links();
        assert!(hive.follow(to, r"C:\100%1\x.exe").is_err());
        assert_eq!(hive.links(), before);
    }

    #[test]
    fn another_program_s_values_stay_in_the_registry() {
        let key = registry::key();
        // In this program's keys: only its own go, and the keys that still hold something stay.
        for (at, name) in [
            ("", "FriendlyTypeName"),
            (r"\DefaultIcon", ""),
            (r"\shell", ""),
            (r"\shell\open", "FriendlyAppName"),
            (r"\shell\open\command", "DelegateExecute"),
            (r"\shell\print\command", ""),
        ] {
            let hive = Hive::default();
            hive.register(EXE).unwrap();
            hive.put(&format!("{key}{at}"), name, "another's");
            let said = hive.unregister().unwrap();
            assert!(said[0].contains("left"), "{said:?}");
            let left = hive.links();
            assert!(left.contains(&format!("{at}:{name}=another's")), "{left:?}");
            let values = left.iter().filter(|l| l.contains('=')).count();
            assert_eq!(values, 1, "{left:?}");
        }
        // Its registration, whole, or taken over with the key's text left as it was.
        let command = format!(r"{key}\shell\open\command");
        for ours in [false, true] {
            let hive = Hive::default();
            if ours {
                hive.register(EXE).unwrap();
            } else {
                hive.put(&key, "", "URL:hommage of another");
            }
            hive.put(&command, "", r#""C:\other.exe" "%1""#);
            let before = hive.links();
            assert!(hive.register(EXE).unwrap_err().contains("another"));
            assert!(hive.unregister().unwrap_err().contains("another"));
            assert_eq!(hive.links(), before);
        }
        // A key with nothing in it is nobody's.
        let hive = Hive::default();
        hive.put(&key, "x", "");
        hive.run(&["delete", &key, "/v", "x", "/f"]).unwrap();
        assert!(hive.register(EXE).is_ok());
    }

    #[test]
    fn a_program_registered_for_all_users_is_told() {
        let hive = Hive::default();
        hive.put(
            r"HKLM\Software\Classes\hommage",
            "",
            "URL:hommage of another",
        );
        let said = hive.register(EXE).unwrap();
        assert!(said[2].contains("all users"), "{said:?}");
        hive.unregister().unwrap();
        assert!(
            hive.run(&["query", r"HKLM\Software\Classes\hommage"])
                .is_some()
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn registering_and_taking_it_back_leaves_the_user_s_files_as_they_were() {
        use std::cell::RefCell;
        use std::fs;

        let root = std::env::temp_dir().join(format!("hommage-link-{}", std::process::id()));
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
            match (program, args[0]) {
                ("xdg-mime", "default") => {
                    fs::write(&list, format!("{before}{}={}\n", args[2], args[1])).unwrap();
                }
                // The name behind the kind in the list, as it is kept.
                ("xdg-mime", _) => {
                    let text = fs::read_to_string(&list).unwrap();
                    let line = text.lines().find_map(|l| l.strip_prefix(args[2]));
                    return line.map(|l| format!("{}\n", l.trim_matches(['=', ';'])));
                }
                _ => {}
            }
            Some(String::new())
        };
        let file = root.join("data/applications").join(desktop::FILE);
        let said = linux::register_in(&places, "/opt/hommage", &ran).unwrap();
        assert!(
            said[1].contains("registered for hommage:// links"),
            "{said:?}"
        );
        assert_eq!(
            called.borrow().last().unwrap(),
            "xdg-mime default hommage-link.desktop x-scheme-handler/hommage"
        );
        // Again, from another folder: the entry is this program's to write over.
        linux::register_in(&places, "/opt/new/hommage", &ran).unwrap();
        assert!(
            fs::read_to_string(&file)
                .unwrap()
                .contains("/opt/new/hommage open %u")
        );
        // An update's program follows the one the entry runs, and no other.
        let (one, other) = ("/opt/new/hommage", "/opt/new/another");
        let nothing = linux::follow_in(&places, "/opt/hommage", other, &ran);
        assert_eq!(nothing, Ok(Vec::new()));
        assert!(
            !linux::follow_in(&places, one, other, &ran)
                .unwrap()
                .is_empty()
        );
        let entry = fs::read_to_string(&file).unwrap();
        assert!(entry.contains("/opt/new/another open %u") && !entry.contains(one));
        let said = linux::unregister_in(&places, &ran).unwrap();
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(!file.exists());
        assert_eq!(fs::read_to_string(&list).unwrap(), before);
        let nothing = linux::unregister_in(&places, &ran);
        assert_eq!(nothing, Ok(vec!["nothing registered".to_owned()]));
        // An entry already gone leaves its name in the list: taken out still.
        linux::register_in(&places, "/opt/hommage", &ran).unwrap();
        fs::remove_file(&file).unwrap();
        let said = linux::unregister_in(&places, &ran).unwrap();
        assert!(said.len() == 1 && said[0].contains("mimeapps"), "{said:?}");
        assert_eq!(fs::read_to_string(&list).unwrap(), before);
        // The links another program opens stay its own.
        let theirs = format!("{before}{}=other.desktop\n", desktop::kind());
        fs::write(&list, &theirs).unwrap();
        let why = linux::register_in(&places, "/opt/hommage", &ran).unwrap_err();
        assert!(why.contains("other.desktop"), "{why}");
        let nothing = linux::unregister_in(&places, &ran);
        assert_eq!(nothing, Ok(vec!["nothing registered".to_owned()]));
        assert!(!file.exists());
        assert_eq!(fs::read_to_string(&list).unwrap(), theirs);
        fs::write(&list, before).unwrap();
        // GLib does not start a program whose path holds a `%`.
        assert!(linux::register_in(&places, "/a%u/hommage", &ran).is_err());
        assert!(!file.exists());
        // The settings' folder in an installation of the original's, itself or by a link: the
        // system's program would write there.
        let game = root.join("game");
        fs::create_dir_all(game.join("Data")).unwrap();
        fs::write(game.join("Data/H3bitmap.lod"), "x").unwrap();
        std::os::unix::fs::symlink(&game, root.join("link")).unwrap();
        for config in ["game", "link", "link/config"] {
            let places = linux::Places {
                data: root.join("data"),
                config: root.join(config),
            };
            called.borrow_mut().clear();
            let why = linux::register_in(&places, "/opt/hommage", &ran).unwrap_err();
            assert!(why.contains("never writes"), "{why}");
            assert!(called.borrow().is_empty() && !file.exists());
        }
        // The entries' folder in one: nothing makes its cache there.
        let places_in = linux::Places {
            data: game.clone(),
            config: root.join("config"),
        };
        let ours = format!("{before}{}={}\n", desktop::kind(), desktop::FILE);
        fs::write(&list, ours).unwrap();
        called.borrow_mut().clear();
        linux::unregister_in(&places_in, &ran).unwrap();
        assert_eq!(fs::read_to_string(&list).unwrap(), before);
        assert!(called.borrow().is_empty(), "{:?}", called.borrow());
        // Another's entry of the name is neither written over nor removed.
        fs::write(&file, "[Desktop Entry]\n").unwrap();
        assert!(linux::register_in(&places, "/opt/hommage", &ran).is_err());
        assert!(linux::unregister_in(&places, &ran).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "[Desktop Entry]\n");
        // Without `xdg-mime` the entry still stands, and the line says what is left to do.
        fs::remove_file(&file).unwrap();
        let said = linux::register_in(&places, "/opt/hommage", &|_, _| None).unwrap();
        assert!(said[1].contains("did not run"), "{said:?}");
        assert!(file.is_file());
        fs::remove_dir_all(&root).unwrap();
    }
}
