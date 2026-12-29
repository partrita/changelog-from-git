"""Thin subprocess wrapper around the git CLI."""

from __future__ import annotations

import re
import subprocess
from dataclasses import dataclass
from pathlib import Path
from urllib.parse import quote

from .errors import ChangelogError

FIELD_SEP = "\x1f"
RECORD_SEP = "\x1e"
LOG_FORMAT = "%H%x1f%h%x1f%an%x1f%ae%x1f%cs%x1f%s%x1f%b%x1e"
TAG_FORMAT = "%(refname:short)%09%(objectname)%09%(*objectname)%09%(creatordate:unix)"

GITHUB_REMOTE_RE = re.compile(r"github\.com[:/](?P<owner>[^/\s]+)/(?P<name>[^/\s]+?)(?:\.git)?/?$")


@dataclass(frozen=True)
class RawCommit:
    """One commit as read from `git log`."""

    hash: str
    short_hash: str
    author_name: str
    author_email: str
    date: str
    subject: str
    body: str


@dataclass(frozen=True)
class Tag:
    """A git tag resolved to the commit it points at."""

    name: str
    commit: str
    date: int


@dataclass(frozen=True)
class GitHubLink:
    """A parsed github.com remote."""

    owner: str
    name: str

    @property
    def repository_url(self) -> str:
        return f"https://github.com/{self.owner}/{self.name}"

    def commit_url(self, sha: str) -> str:
        return f"{self.repository_url}/commit/{sha}"

    def compare_url(self, from_ref: str, to_ref: str) -> str:
        return f"{self.repository_url}/compare/{quote(from_ref, safe='')}...{quote(to_ref, safe='')}"


def run_git(repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
    """Run `git -C repo args` and return the completed process (never raises on non-zero exit)."""

    try:
        return subprocess.run(
            ["git", "-C", str(repo), *args],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
    except FileNotFoundError as exc:
        raise ChangelogError("git executable not found on PATH") from exc
    except OSError as exc:
        raise ChangelogError(f"cannot run git: {exc}") from exc


def ensure_repo(repo: Path) -> None:
    """Raise ChangelogError unless *repo* is an existing directory inside a git work tree."""

    if not repo.exists():
        raise ChangelogError(f"repository path not found: {repo}")
    if not repo.is_dir():
        raise ChangelogError(f"not a directory: {repo}")
    proc = run_git(repo, "rev-parse", "--is-inside-work-tree")
    if proc.returncode != 0 or proc.stdout.strip() != "true":
        raise ChangelogError(f"not a git repository: {repo}")


def resolve_ref(repo: Path, ref: str) -> str:
    """Resolve *ref* (branch, tag, sha, HEAD~2, ...) to a full commit hash."""

    proc = run_git(repo, "rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}")
    sha = proc.stdout.strip()
    if proc.returncode != 0 or not sha:
        raise ChangelogError(f"unknown revision: {ref}")
    return sha


def commit_date(repo: Path, sha: str) -> str:
    """Committer date of *sha* as YYYY-MM-DD."""

    proc = run_git(repo, "show", "-s", "--format=%cs", sha)
    if proc.returncode != 0:
        raise ChangelogError(f"cannot read commit date of {sha}")
    return proc.stdout.strip()


def tags_at(repo: Path, sha: str) -> list[str]:
    """Tag names pointing exactly at *sha* (sorted)."""

    proc = run_git(repo, "tag", "--points-at", sha)
    return sorted(line.strip() for line in proc.stdout.splitlines() if line.strip())


def recent_tags(repo: Path, to_sha: str) -> list[Tag]:
    """Tags whose commits are reachable from *to_sha*, newest tag date first."""

    proc = run_git(repo, "tag", "--merged", to_sha, "--sort=-creatordate", f"--format={TAG_FORMAT}")
    if proc.returncode != 0:
        return []
    tags: list[Tag] = []
    for line in proc.stdout.splitlines():
        if not line.strip():
            continue
        parts = line.split("\t")
        if len(parts) < 4:
            continue
        name, obj, deref, date = parts[0], parts[1], parts[2], parts[3]
        commit = deref or obj
        try:
            stamp = int(date)
        except ValueError:
            stamp = 0
        tags.append(Tag(name=name, commit=commit, date=stamp))
    return tags


def previous_tag(repo: Path, to_sha: str) -> Tag | None:
    """Most recent tag strictly before *to_sha* (tags on *to_sha* itself are skipped)."""

    for tag in recent_tags(repo, to_sha):
        if tag.commit != to_sha:
            return tag
    return None


def list_commits(repo: Path, from_sha: str | None, to_sha: str) -> list[RawCommit]:
    """Non-merge commits in `from_sha..to_sha` (or all commits up to *to_sha*), oldest first."""

    revision = f"{from_sha}..{to_sha}" if from_sha else to_sha
    proc = run_git(repo, "log", "--no-merges", f"--format={LOG_FORMAT}", revision)
    if proc.returncode != 0:
        raise ChangelogError(f"git log failed for range {revision}: {proc.stderr.strip()}")
    commits: list[RawCommit] = []
    for chunk in proc.stdout.split(RECORD_SEP):
        chunk = chunk.strip("\n")
        if not chunk:
            continue
        parts = chunk.split(FIELD_SEP, 6)
        if len(parts) < 7:
            continue
        commits.append(
            RawCommit(
                hash=parts[0],
                short_hash=parts[1],
                author_name=parts[2],
                author_email=parts[3],
                date=parts[4],
                subject=parts[5],
                body=parts[6].strip(),
            )
        )
    commits.reverse()  # git log is newest-first; changelogs read oldest-first
    return commits


def github_link(repo: Path) -> GitHubLink | None:
    """Parse the `origin` remote into a GitHubLink, or return None."""

    proc = run_git(repo, "remote", "get-url", "origin")
    if proc.returncode != 0:
        return None
    url = proc.stdout.strip()
    match = GITHUB_REMOTE_RE.search(url)
    if not match:
        return None
    return GitHubLink(owner=match.group("owner"), name=match.group("name"))
