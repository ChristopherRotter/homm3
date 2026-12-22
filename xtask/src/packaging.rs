//! `cargo xtask check-packaging`: the release's scripts (`packaging/`, E22) pass their own tests,
//! the guards of the release's workflows among them, and everything the server links for each of
//! its targets has its reviewed notice (`packaging/notices.py --check`): a dependency that changes
//! here changes `packaging/notices.toml` in the same pull request, not at the next release.
//!
//! The scripts are Python 3.11's and bash's and run where a release is made, on Linux; elsewhere the
//! gate does not apply. The notices ask no network, so cargo fetches the lockfile's packages first.
//! Some of what it reads the code fingerprint leaves out (`CHANGELOG.md`, `clients/Cargo.lock`):
//! CI's light run has this gate too.

use std::process::Command;

use crate::util::{cargo, run_cmd, workspace_root};
use crate::verify::Status;

/// The command: the gate, its reason where it does not apply.
pub fn run(_args: &[String]) -> Result<(), String> {
    if let Status::NotApplicable(why) = status()? {
        println!("check-packaging: {why}");
    }
    Ok(())
}

/// The gate, for the verify pipeline.
pub fn status() -> Result<Status, String> {
    if !cfg!(target_os = "linux") {
        return Ok(Status::NotApplicable(
            "packages are made on Linux; CI runs their scripts' tests".to_owned(),
        ));
    }
    python(&[
        "-m",
        "unittest",
        "discover",
        "--start-directory",
        "packaging/tests",
    ])?;
    let mut fetch = cargo();
    fetch.args(["fetch", "--locked", "--quiet"]);
    run_cmd(fetch)?;
    python(&["packaging/notices.py", "--check"])?;
    Ok(Status::Passed)
}

fn python(args: &[&str]) -> Result<(), String> {
    let mut cmd = Command::new("python3");
    cmd.args(args).current_dir(workspace_root());
    run_cmd(cmd).map_err(|e| format!("{e} (it needs python3, 3.11 or later)"))
}
