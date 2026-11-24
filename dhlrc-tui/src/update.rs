/*! The `check-update` command.
 *
 * It asks the core the same question the Qt "Check for Updates" window does:
 * the newest GitHub release, or the newest commit when the repository has no
 * release. The core decides which identity to compare (a release tag or a
 * commit id); this module only lays the answer out for a terminal.
 *
 * The interactive UI runs the same `report ()`, so both entry points agree.
 */

use crate::i18n::gettext;
use dhlrc_core::update::{self, Check, Kind};
use formatx::formatx;
use std::process::ExitCode;

pub fn run() -> ExitCode {
    match report() {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}: {error}", gettext("Could not check for updates"));
            ExitCode::FAILURE
        }
    }
}

/// The check as the lines a terminal shows, shared with the `:update` command.
pub fn report() -> Result<Vec<String>, String> {
    let check = update::check().map_err(|error| error.to_string())?;
    Ok(lines(&check))
}

fn lines(check: &Check) -> Vec<String> {
    let mut lines = vec![
        formatx!(gettext("Current: {}"), check.build.version()).unwrap_or_default(),
        formatx!(
            gettext("Latest: {} ({})"),
            check.remote.version.clone(),
            kind_name(check.remote.kind)
        )
        .unwrap_or_default(),
    ];
    if check.update_available {
        lines.push(
            formatx!(
                gettext("A newer version is available: {}"),
                check.remote.url.clone()
            )
            .unwrap_or_default(),
        );
    } else {
        lines.push(gettext("You are using the latest version."));
    }
    lines
}

/// The word the result uses for a release or a commit.
fn kind_name(kind: Kind) -> String {
    match kind {
        Kind::Release => gettext("release"),
        Kind::Commit => gettext("commit"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_result_names_the_tag_and_the_page() {
        let check = Check {
            build: dhlrc_core::update::Build {
                release: None,
                commit: "e50432e1234567890".to_owned(),
                short_commit: "e50432e".to_owned(),
            },
            remote: dhlrc_core::update::Remote {
                kind: Kind::Release,
                version: "20261017".to_owned(),
                url: "https://example.invalid/release".to_owned(),
            },
            update_available: true,
        };
        let lines = lines(&check);
        assert_eq!(lines[0], "Current: e50432e");
        assert_eq!(lines[1], "Latest: 20261017 (release)");
        assert_eq!(
            lines[2],
            "A newer version is available: https://example.invalid/release"
        );
    }

    #[test]
    fn a_current_build_says_so() {
        let check = Check {
            build: dhlrc_core::update::Build {
                release: Some("20261017".to_owned()),
                commit: "c626cc7".to_owned(),
                short_commit: "c626cc7".to_owned(),
            },
            remote: dhlrc_core::update::Remote {
                kind: Kind::Release,
                version: "20261017".to_owned(),
                url: "https://example.invalid/release".to_owned(),
            },
            update_available: false,
        };
        let lines = lines(&check);
        assert_eq!(lines[0], "Current: 20261017");
        assert_eq!(lines[2], "You are using the latest version.");
    }
}
