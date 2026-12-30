//! Thin subprocess wrapper around the git CLI.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use regex::Regex;

use crate::errors::ChangelogError;
use crate::pytext::{normalize_path_str, py_strip, quote_safe_none, splitlines};

pub const FIELD_SEP: char = '\x1f';
pub const RECORD_SEP: char = '\x1e';
pub const LOG_FORMAT: &str = "%H%x1f%h%x1f%an%x1f%ae%x1f%cs%x1f%s%x1f%b%x1e";
pub const TAG_FORMAT: &str =
    "%(refname:short)%09%(objectname)%09%(*objectname)%09%(creatordate:unix)";

static GITHUB_REMOTE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"github\.com[:/](?P<owner>[^/\s]+)/(?P<name>[^/\s]+?)(?:\.git)?/?$")
        .expect("valid github remote regex")
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawCommit {
    pub hash: String,
    pub short_hash: String,
    pub author_name: String,
    pub author_email: String,
    pub date: String,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    pub commit: String,
    pub date: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubLink {
    pub owner: String,
    pub name: String,
}

impl GitHubLink {
    pub fn repository_url(&self) -> String {
        format!("https://github.com/{}/{}", self.owner, self.name)
    }

    pub fn commit_url(&self, sha: &str) -> String {
        format!("{}/commit/{}", self.repository_url(), sha)
    }

    pub fn compare_url(&self, from_ref: &str, to_ref: &str) -> String {
        format!(
            "{}/compare/{}...{}",
            self.repository_url(),
            quote_safe_none(from_ref),
            quote_safe_none(to_ref)
        )
    }
}

pub struct GitResult {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Run `git -C repo args` and return the completed process (never raises on non-zero exit).
pub fn run_git(repo: &Path, args: &[&str]) -> Result<GitResult, ChangelogError> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo);
    cmd.args(args);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = match cmd.output() {
        Ok(output) => output,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Err(ChangelogError(
                "git executable not found on PATH".to_string(),
            ));
        }
        Err(err) => {
            return Err(ChangelogError(format!("cannot run git: {}", err)));
        }
    };
    Ok(GitResult {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

/// Raise `ChangelogError` unless `repo_arg` is an existing directory inside a git work tree.
pub fn ensure_repo(repo_arg: &str) -> Result<(), ChangelogError> {
    let display = normalize_path_str(repo_arg);
    let repo = Path::new(&display);
    if std::fs::metadata(repo).is_err() {
        return Err(ChangelogError(format!(
            "repository path not found: {}",
            display
        )));
    }
    if !repo.is_dir() {
        return Err(ChangelogError(format!("not a directory: {}", display)));
    }
    let proc = run_git(repo, &["rev-parse", "--is-inside-work-tree"])?;
    if proc.code != 0 || proc.stdout.trim() != "true" {
        return Err(ChangelogError(format!("not a git repository: {}", display)));
    }
    Ok(())
}

/// Resolve `ref` (branch, tag, sha, HEAD~2, ...) to a full commit hash.
pub fn resolve_ref(repo: &Path, ref_: &str) -> Result<String, ChangelogError> {
    let spec = format!("{}^{{commit}}", ref_);
    let proc = run_git(repo, &["rev-parse", "--verify", "--quiet", &spec])?;
    let sha = proc.stdout.trim().to_string();
    if proc.code != 0 || sha.is_empty() {
        return Err(ChangelogError(format!("unknown revision: {}", ref_)));
    }
    Ok(sha)
}

/// Committer date of `sha` as YYYY-MM-DD.
pub fn commit_date(repo: &Path, sha: &str) -> Result<String, ChangelogError> {
    let proc = run_git(repo, &["show", "-s", "--format=%cs", sha])?;
    if proc.code != 0 {
        return Err(ChangelogError(format!(
            "cannot read commit date of {}",
            sha
        )));
    }
    Ok(proc.stdout.trim().to_string())
}

/// Tag names pointing exactly at `sha` (sorted).
pub fn tags_at(repo: &Path, sha: &str) -> Vec<String> {
    let Ok(proc) = run_git(repo, &["tag", "--points-at", sha]) else {
        return Vec::new();
    };
    let mut tags: Vec<String> = splitlines(&proc.stdout)
        .into_iter()
        .map(py_strip)
        .filter(|line| !line.is_empty())
        .map(|line| line.to_string())
        .collect();
    tags.sort();
    tags
}

/// Tags whose commits are reachable from `to_sha`, newest tag date first.
pub fn recent_tags(repo: &Path, to_sha: &str) -> Vec<Tag> {
    let format_arg = format!("--format={}", TAG_FORMAT);
    let Ok(proc) = run_git(
        repo,
        &[
            "tag",
            "--merged",
            to_sha,
            "--sort=-creatordate",
            &format_arg,
        ],
    ) else {
        return Vec::new();
    };
    if proc.code != 0 {
        return Vec::new();
    }
    let mut tags: Vec<Tag> = Vec::new();
    for line in splitlines(&proc.stdout) {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 4 {
            continue;
        }
        let name = parts[0].to_string();
        let obj = parts[1];
        let deref = parts[2];
        let date = parts[3];
        let commit = if deref.is_empty() {
            obj.to_string()
        } else {
            deref.to_string()
        };
        let stamp = date.trim().parse::<i64>().unwrap_or(0);
        tags.push(Tag {
            name,
            commit,
            date: stamp,
        });
    }
    tags
}

/// Most recent tag strictly before `to_sha` (tags on `to_sha` itself are skipped).
pub fn previous_tag(repo: &Path, to_sha: &str) -> Option<Tag> {
    recent_tags(repo, to_sha)
        .into_iter()
        .find(|tag| tag.commit != to_sha)
}

/// Non-merge commits in `from_sha..to_sha` (or all commits up to `to_sha`), oldest first.
pub fn list_commits(
    repo: &Path,
    from_sha: Option<&str>,
    to_sha: &str,
) -> Result<Vec<RawCommit>, ChangelogError> {
    let revision = match from_sha {
        Some(from) => format!("{}..{}", from, to_sha),
        None => to_sha.to_string(),
    };
    let format_arg = format!("--format={}", LOG_FORMAT);
    let proc = run_git(repo, &["log", "--no-merges", &format_arg, &revision])?;
    if proc.code != 0 {
        return Err(ChangelogError(format!(
            "git log failed for range {}: {}",
            revision,
            py_strip(&proc.stderr)
        )));
    }
    let mut commits: Vec<RawCommit> = Vec::new();
    for chunk in proc.stdout.split(RECORD_SEP) {
        let chunk = chunk.trim_matches('\n');
        if chunk.is_empty() {
            continue;
        }
        let parts: Vec<&str> = chunk.splitn(7, FIELD_SEP).collect();
        if parts.len() < 7 {
            continue;
        }
        commits.push(RawCommit {
            hash: parts[0].to_string(),
            short_hash: parts[1].to_string(),
            author_name: parts[2].to_string(),
            author_email: parts[3].to_string(),
            date: parts[4].to_string(),
            subject: parts[5].to_string(),
            body: py_strip(parts[6]).to_string(),
        });
    }
    commits.reverse(); // git log is newest-first; changelogs read oldest-first
    Ok(commits)
}

/// Parse the `origin` remote into a GitHubLink, or return None.
pub fn github_link(repo: &Path) -> Option<GitHubLink> {
    let Ok(proc) = run_git(repo, &["remote", "get-url", "origin"]) else {
        return None;
    };
    if proc.code != 0 {
        return None;
    }
    let url = proc.stdout.trim();
    let caps = GITHUB_REMOTE_RE.captures(url)?;
    Some(GitHubLink {
        owner: caps.name("owner")?.as_str().to_string(),
        name: caps.name("name")?.as_str().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_link_parses_remotes() {
        let cases = [
            (
                "https://github.com/partrita/changelog-from-git.git",
                "partrita",
                "changelog-from-git",
            ),
            (
                "https://github.com/partrita/changelog-from-git",
                "partrita",
                "changelog-from-git",
            ),
            (
                "git@github.com:partrita/changelog-from-git.git",
                "partrita",
                "changelog-from-git",
            ),
            (
                "ssh://git@github.com/partrita/changelog-from-git.git",
                "partrita",
                "changelog-from-git",
            ),
        ];
        for (url, owner, name) in cases {
            let caps = GITHUB_REMOTE_RE
                .captures(url)
                .unwrap_or_else(|| panic!("{}", url));
            assert_eq!(&caps["owner"], owner);
            assert_eq!(&caps["name"], name);
        }
        assert!(GITHUB_REMOTE_RE
            .captures("https://gitlab.com/partrita/thing.git")
            .is_none());
        assert!(GITHUB_REMOTE_RE
            .captures("git@gitlab.com:x/y.git")
            .is_none());
    }

    #[test]
    fn github_link_urls() {
        let link = GitHubLink {
            owner: "o".to_string(),
            name: "r".to_string(),
        };
        assert_eq!(link.repository_url(), "https://github.com/o/r");
        assert_eq!(link.commit_url("abc"), "https://github.com/o/r/commit/abc");
        assert_eq!(
            link.compare_url("feature/x", "v1"),
            "https://github.com/o/r/compare/feature%2Fx...v1"
        );
        assert_eq!(
            link.compare_url("v1.0.0", "HEAD"),
            "https://github.com/o/r/compare/v1.0.0...HEAD"
        );
    }
}
