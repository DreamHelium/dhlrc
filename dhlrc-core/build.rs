/*! Stamps the core library with the date and the revision the frontends show.
 *
 * CMake fixes `DHLRC_COMPILE_DATE` at configure time and passes it to Cargo (as
 * an environment variable) and to the Qt sources (as a macro), so the core,
 * `dhlrc-tui` and `dhlrc_qt` all report the same build date. A build outside
 * CMake falls back to today's date in UTC; the local date needs the platform's
 * time-zone tables, which a build script should not depend on.
 *
 * The git revision is read here as well, so "check for updates" can tell a
 * release build (HEAD is tagged) from a build of an untagged commit: the
 * former compares version numbers, the latter commit ids. A source archive
 * without `.git/` leaves both as `unknown`, and the update check then says so
 * instead of guessing.
 */

use std::path::Path;
use std::process::Command;

use time::OffsetDateTime;

fn main() {
    println!("cargo:rerun-if-env-changed=DHLRC_COMPILE_DATE");
    println!("cargo:rerun-if-env-changed=DHLRC_GIT_COMMIT");
    println!("cargo:rerun-if-env-changed=DHLRC_GIT_RELEASE");

    let stamp = std::env::var("DHLRC_COMPILE_DATE")
        .ok()
        .filter(|value| value.len() == 8 && value.chars().all(|ch| ch.is_ascii_digit()))
        .unwrap_or_else(today);
    println!("cargo:rustc-env=DHLRC_BUILD_STAMP={stamp}");

    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf);
    if let Some(root) = &root {
        /* A new commit or tag changes these without touching the sources, so
         * Cargo has to watch them or it would keep the previous stamp. */
        for path in [".git/HEAD", ".git/refs"] {
            let path = root.join(path);
            if path.exists() {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
    }

    let commit = std::env::var("DHLRC_GIT_COMMIT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            root.as_deref()
                .and_then(|root| git(root, &["rev-parse", "HEAD"]))
        })
        .unwrap_or_else(|| "unknown".to_owned());
    let short = std::env::var("DHLRC_GIT_COMMIT_SHORT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            root.as_deref()
                .and_then(|root| git(root, &["rev-parse", "--short=7", "HEAD"]))
        })
        .unwrap_or_else(|| commit.chars().take(7).collect());
    let release = std::env::var("DHLRC_GIT_RELEASE")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            root.as_deref()
                .and_then(|root| git(root, &["describe", "--tags", "--exact-match", "HEAD"]))
        })
        .unwrap_or_default();

    println!("cargo:rustc-env=DHLRC_GIT_COMMIT={commit}");
    println!("cargo:rustc-env=DHLRC_GIT_COMMIT_SHORT={short}");
    println!("cargo:rustc-env=DHLRC_GIT_RELEASE={release}");
}

/// Runs one `git` command in the checkout and returns its trimmed output, or
/// `None` when git is missing, the directory is not a checkout, or the command
/// failed (an untagged HEAD, for one).
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Today as `%Y%m%d`, in UTC.
fn today() -> String {
    let now = OffsetDateTime::now_utc();
    format!("{:04}{:02}{:02}", now.year(), now.month() as u8, now.day())
}
