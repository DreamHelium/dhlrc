/*! Checking GitHub for a newer build.
 *
 * The check is shared by both frontends: it asks the repository for its newest
 * published release and, when there is none, for the newest commit on `main`.
 * That is why it lives in the core rather than in either frontend.
 *
 * Which identity is compared follows the same rule the build stamp uses: a
 * checkout whose `HEAD` carries a tag is a release build and is compared by
 * version number, while an untagged commit is compared by commit id. GitHub's
 * compare API answers "ahead", "behind", "diverged" or "identical" for the two
 * ids, so a release *older* than a local build is not reported as an update.
 *
 * Nothing here needs an event loop: the requests block, exactly like the
 * downloader, so a caller runs the check on a worker thread.
 */

use std::io::Read;
use std::time::Duration;

use serde_json::Value;

/// The repository the programme is published from.
const REPOSITORY: &str = "DreamHelium/dhlrc";
/// The GitHub API root of that repository.
const API: &str = "https://api.github.com/repos/DreamHelium/dhlrc";
/// Where the download page is when GitHub's own links are missing.
const RELEASES_URL: &str = "https://github.com/DreamHelium/dhlrc/releases";
/// How long one request may take before the check is given up on.
const TIMEOUT: Duration = Duration::from_secs(15);
/// GitHub answers 403 to a request without a user agent.
const USER_AGENT: &str = "dhlrc-update-check";

/// How a build or a remote revision is named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A published release, named by its tag (for example `20261017`).
    Release,
    /// An untagged commit, named by its short id (for example `e50432e`).
    Commit,
}

/// The revision the running binary was built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    /// The tag `HEAD` carries, when it carries one.
    pub release: Option<String>,
    /// The full commit id, or `"unknown"` for a source archive without git.
    pub commit: String,
    /// The abbreviated commit id the frontends show.
    pub short_commit: String,
}

impl Build {
    /// The name to show for this build: its release tag, else its short commit.
    pub fn version(&self) -> &str {
        self.release.as_deref().unwrap_or(&self.short_commit)
    }

    /// Whether the build is a release build or a commit build.
    pub fn kind(&self) -> Kind {
        if self.release.is_some() {
            Kind::Release
        } else {
            Kind::Commit
        }
    }
}

/// The newest revision GitHub has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub kind: Kind,
    /// The release tag or the short commit id.
    pub version: String,
    /// The page a user can open to read about or fetch it.
    pub url: String,
}

/// The result of one check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    /// The build that was checked.
    pub build: Build,
    /// The newest release, or the newest commit when there is no release.
    pub remote: Remote,
    /// Whether the remote revision is newer than this build.
    pub update_available: bool,
}

/// Why a check did not finish.
#[derive(Debug)]
pub enum Error {
    /// The request could not be made at all (DNS, TLS, connection, timeout).
    Transport(String),
    /// The server answered with an HTTP error other than "no release".
    Status(u16),
    /// What the server sent is not the JSON that was expected.
    Parse(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Transport(message) => write!(formatter, "{message}"),
            Error::Status(code) => write!(formatter, "the server answered HTTP {code}"),
            Error::Parse(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Error::Parse(error.to_string())
    }
}

/// The build this binary was compiled from, stamped by `build.rs`.
pub fn build() -> Build {
    let release = option_env!("DHLRC_GIT_RELEASE")
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .map(str::to_owned);
    let commit = option_env!("DHLRC_GIT_COMMIT")
        .filter(|commit| !commit.is_empty())
        .unwrap_or("unknown")
        .to_owned();
    let short_commit = option_env!("DHLRC_GIT_COMMIT_SHORT")
        .filter(|commit| !commit.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| short_commit(&commit));
    Build {
        release,
        commit,
        short_commit,
    }
}

/// Asks GitHub which revision is the newest.
///
/// A published release wins: its tag is the version to compare, and it is the
/// page to send the user to. Only when the repository has no release at all is
/// the newest commit on `main` consulted instead, and then the commit ids are
/// compared directly.
pub fn check() -> Result<Check, Error> {
    check_at(API)
}

/// The check against one API root, so a test can point it at a local server.
fn check_at(api: &str) -> Result<Check, Error> {
    let build = build();
    let agent = ureq::AgentBuilder::new()
        .timeout(TIMEOUT)
        .user_agent(USER_AGENT)
        .build();

    let release = match get_json(&agent, &format!("{api}/releases/latest"))? {
        Some(json) => Some(release_from_json(&json)?),
        None => None,
    };

    if let Some(release) = release {
        /* A local commit GitHub does not know cannot be compared; an exact
         * tag match is still trustworthy, and a missing compare falls back
         * to "a newer release is available". */
        let status = if build.commit == "unknown" {
            None
        } else {
            compare_status(&agent, api, &build.commit, &release.tag)?
        };
        let update_available = check_status(&build, &release, status.as_deref());
        return Ok(Check {
            remote: Remote {
                kind: Kind::Release,
                version: release.tag,
                url: release.url,
            },
            build,
            update_available,
        });
    }

    let head = latest_commit(&agent, api)?;
    let update_available = build.commit != head.commit;
    Ok(Check {
        remote: Remote {
            kind: Kind::Commit,
            version: short_commit(&head.commit),
            url: head.url,
        },
        build,
        update_available,
    })
}

/// Whether a release is newer than `build`, given GitHub's compare status.
///
/// The status describes the remote tag relative to the local commit: "ahead"
/// means the release is newer, "behind" that the local build already contains
/// it. Without a comparison — an uncommitted or never-pushed commit — the tag
/// is the only evidence left: same tag means current, anything else an update.
fn check_status(build: &Build, release: &Release, status: Option<&str>) -> bool {
    match status {
        Some("ahead") | Some("diverged") => true,
        Some("behind") | Some("identical") => false,
        _ => build.release.as_deref() != Some(release.tag.as_str()),
    }
}

/// One published release.
struct Release {
    tag: String,
    url: String,
}

/// One commit on the default branch.
struct Commit {
    commit: String,
    url: String,
}

fn release_from_json(json: &Value) -> Result<Release, Error> {
    let tag = json
        .get("tag_name")
        .and_then(Value::as_str)
        .filter(|tag| !tag.is_empty())
        .ok_or_else(|| Error::Parse("the latest release has no tag".to_owned()))?;
    let url = json
        .get("html_url")
        .and_then(Value::as_str)
        .filter(|url| !url.is_empty())
        .unwrap_or(RELEASES_URL);
    Ok(Release {
        tag: tag.to_owned(),
        url: url.to_owned(),
    })
}

fn latest_commit(agent: &ureq::Agent, api: &str) -> Result<Commit, Error> {
    let url = format!("{api}/commits/main");
    let json = get_json(agent, &url)?
        .ok_or_else(|| Error::Parse("the main branch has no commits".to_owned()))?;
    commit_from_json(&json)
}

fn commit_from_json(json: &Value) -> Result<Commit, Error> {
    let commit = json
        .get("sha")
        .and_then(Value::as_str)
        .filter(|sha| !sha.is_empty())
        .ok_or_else(|| Error::Parse("the newest commit has no id".to_owned()))?;
    let page = json
        .get("html_url")
        .and_then(Value::as_str)
        .filter(|url| !url.is_empty())
        .unwrap_or(REPOSITORY);
    Ok(Commit {
        commit: commit.to_owned(),
        url: page.to_owned(),
    })
}

/// `"ahead"`, `"behind"`, `"diverged"` or `"identical"`, or `None` when GitHub
/// does not know `base` (a commit that was never pushed).
fn compare_status(
    agent: &ureq::Agent,
    api: &str,
    base: &str,
    head: &str,
) -> Result<Option<String>, Error> {
    let url = format!("{api}/compare/{base}...{head}");
    let Some(json) = get_json(agent, &url)? else {
        return Ok(None);
    };
    Ok(json
        .get("status")
        .and_then(Value::as_str)
        .map(str::to_owned))
}

/// Fetches and parses one JSON document; `None` for a 404, which is how GitHub
/// says the repository has no release.
fn get_json(agent: &ureq::Agent, url: &str) -> Result<Option<Value>, Error> {
    let response = match agent
        .get(url)
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::Status(404, _)) => return Ok(None),
        Err(ureq::Error::Status(code, _)) => return Err(Error::Status(code)),
        Err(ureq::Error::Transport(transport)) => {
            return Err(Error::Transport(transport.to_string()));
        }
    };
    let mut text = String::new();
    response
        .into_reader()
        .read_to_string(&mut text)
        .map_err(|error| Error::Transport(error.to_string()))?;
    Ok(Some(serde_json::from_str(&text)?))
}

/// The first seven characters, which is how `git` and the frontends write a
/// commit.
fn short_commit(commit: &str) -> String {
    commit.chars().take(7).collect()
}

#[cfg(test)]
mod tests {
    use super::{
        Build, Kind, Release, check_status, commit_from_json, release_from_json, short_commit,
    };

    fn local(release: Option<&str>, commit: &str) -> Build {
        Build {
            release: release.map(str::to_owned),
            commit: commit.to_owned(),
            short_commit: short_commit(commit),
        }
    }

    #[test]
    fn a_tagged_build_is_named_by_its_tag() {
        let build = local(Some("20261018"), "a3d2fb633ccc6b4e4a86c00718e69184f145c1d0");
        assert_eq!(build.version(), "20261018");
        assert_eq!(build.kind(), Kind::Release);
    }

    #[test]
    fn an_untagged_build_is_named_by_its_short_commit() {
        let build = local(None, "e50432e1234567890");
        assert_eq!(build.version(), "e50432e");
        assert_eq!(build.kind(), Kind::Commit);
        assert_eq!(short_commit("e50432e1234567890"), "e50432e");
    }

    #[test]
    fn a_release_names_its_tag_and_page() {
        let json = serde_json::json!({
            "tag_name": "20261017",
            "html_url": "https://github.com/DreamHelium/dhlrc/releases/tag/20261017",
        });
        let release = release_from_json(&json).unwrap();
        assert_eq!(release.tag, "20261017");
        assert_eq!(
            release.url,
            "https://github.com/DreamHelium/dhlrc/releases/tag/20261017"
        );
    }

    #[test]
    fn a_release_without_a_tag_is_a_parse_error() {
        let json = serde_json::json!({ "html_url": "https://example.invalid" });
        assert!(release_from_json(&json).is_err());
    }

    #[test]
    fn the_release_page_falls_back_to_the_download_page() {
        let json = serde_json::json!({ "tag_name": "20261017" });
        assert_eq!(release_from_json(&json).unwrap().url, super::RELEASES_URL);
    }

    #[test]
    fn a_commit_names_its_id_and_page() {
        let json = serde_json::json!({
            "sha": "a3d2fb633ccc6b4e4a86c00718e69184f145c1d0",
            "html_url": "https://github.com/DreamHelium/dhlrc/commit/a3d2fb6",
        });
        let commit = commit_from_json(&json).unwrap();
        assert_eq!(commit.commit, "a3d2fb633ccc6b4e4a86c00718e69184f145c1d0");
        assert_eq!(
            commit.url,
            "https://github.com/DreamHelium/dhlrc/commit/a3d2fb6"
        );
    }

    #[test]
    fn a_release_ahead_of_the_build_is_an_update() {
        let release = Release {
            tag: "20261017".to_owned(),
            url: "https://example.invalid/release".to_owned(),
        };
        assert!(check_status(
            &local(None, "e50432e"),
            &release,
            Some("ahead")
        ));
        assert!(check_status(
            &local(None, "e50432e"),
            &release,
            Some("diverged")
        ));
    }

    #[test]
    fn a_build_at_or_past_the_release_is_current() {
        let release = Release {
            tag: "20261017".to_owned(),
            url: "https://example.invalid/release".to_owned(),
        };
        assert!(!check_status(
            &local(None, "e50432e"),
            &release,
            Some("behind")
        ));
        assert!(!check_status(
            &local(Some("20261017"), "e50432e"),
            &release,
            Some("identical")
        ));
    }

    #[test]
    fn without_a_comparison_the_tag_decides() {
        let release = Release {
            tag: "20261017".to_owned(),
            url: "https://example.invalid/release".to_owned(),
        };
        assert!(check_status(&local(None, "e50432e"), &release, None));
        assert!(!check_status(
            &local(Some("20261017"), "e50432e"),
            &release,
            None
        ));
    }
}
