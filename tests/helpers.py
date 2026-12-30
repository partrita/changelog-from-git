"""Helpers to build tiny git repositories for tests."""

from __future__ import annotations

import os
import subprocess
from pathlib import Path

DEFAULT_DATE = "2026-01-01T09:00:00+09:00"


def git(repo: Path, *args: str, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    full_env = dict(os.environ)
    full_env.update({"GIT_TERMINAL_PROMPT": "0"})
    if env:
        full_env.update(env)
    return subprocess.run(
        ["git", "-C", str(repo), *args],
        capture_output=True,
        text=True,
        encoding="utf-8",
        env=full_env,
        check=True,
    )


def init_repo(path: Path) -> Path:
    path.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        ["git", "-C", str(path), "init", "-q", "-b", "main"],
        capture_output=True,
        text=True,
        check=True,
    )
    git(path, "config", "commit.gpgsign", "false")
    git(path, "config", "tag.gpgsign", "false")
    git(path, "config", "user.name", "Taeyoon Kim")
    git(path, "config", "user.email", "kim@example.com")
    return path


def add_commit(
    repo: Path,
    message: str,
    *,
    author: str = "Taeyoon Kim",
    email: str = "kim@example.com",
    date: str = DEFAULT_DATE,
) -> str:
    notes = repo / "notes.txt"
    previous = notes.read_text(encoding="utf-8") if notes.exists() else ""
    notes.write_text(previous + message.splitlines()[0] + "\n", encoding="utf-8")
    git(repo, "add", "notes.txt")
    git(
        repo,
        "commit",
        "-q",
        "-m",
        message,
        env={
            "GIT_AUTHOR_DATE": date,
            "GIT_COMMITTER_DATE": date,
            "GIT_AUTHOR_NAME": author,
            "GIT_AUTHOR_EMAIL": email,
            "GIT_COMMITTER_NAME": author,
            "GIT_COMMITTER_EMAIL": email,
        },
    )
    return git(repo, "rev-parse", "HEAD").stdout.strip()


def add_empty_commit(
    repo: Path,
    message: str,
    *,
    author: str = "Taeyoon Kim",
    email: str = "kim@example.com",
    date: str = DEFAULT_DATE,
) -> str:
    git(
        repo,
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        message,
        env={
            "GIT_AUTHOR_DATE": date,
            "GIT_COMMITTER_DATE": date,
            "GIT_AUTHOR_NAME": author,
            "GIT_AUTHOR_EMAIL": email,
            "GIT_COMMITTER_NAME": author,
            "GIT_COMMITTER_EMAIL": email,
        },
    )
    return git(repo, "rev-parse", "HEAD").stdout.strip()


def add_tag(repo: Path, name: str, *, annotated: bool = True, date: str = DEFAULT_DATE) -> None:
    env = {
        "GIT_COMMITTER_DATE": date,
        "GIT_COMMITTER_NAME": "Taeyoon Kim",
        "GIT_COMMITTER_EMAIL": "kim@example.com",
    }
    if annotated:
        git(repo, "tag", "-a", name, "-m", f"{name} release", env=env)
    else:
        git(repo, "tag", name)


def add_remote(repo: Path, url: str) -> None:
    git(repo, "remote", "add", "origin", url)


def build_sample_repo(path: Path, *, remote: str | None = None) -> Path:
    """A 8-commit repo with two tags: v0.2.0 at HEAD and v0.1.0 three commits earlier.

    Range v0.1.0..HEAD has 5 commits: one breaking feat with a footer, one feat, one docs,
    one non-conventional commit and one fix with a trailing period.
    """

    init_repo(path)
    add_commit(path, "chore: bootstrap", date="2026-01-01T09:00:00+09:00")
    add_commit(
        path,
        "feat(core): add generator",
        author="Ada Lovelace",
        email="ada@example.com",
        date="2026-01-02T09:00:00+09:00",
    )
    add_commit(path, "fix(parser): handle empty body", date="2026-01-03T09:00:00+09:00")
    add_tag(path, "v0.1.0", date="2026-01-04T09:00:00+09:00")
    add_commit(
        path,
        "feat(cli)!: rename --out to --output\n\nBREAKING CHANGE: use --output instead.",
        date="2026-01-05T09:00:00+09:00",
    )
    add_commit(
        path,
        "feat(api): add json format",
        author="Ada Lovelace",
        email="ada@example.com",
        date="2026-01-06T09:00:00+09:00",
    )
    add_commit(path, "docs: document lint exit codes", date="2026-01-07T09:00:00+09:00")
    add_commit(path, "bad commit message", date="2026-01-08T09:00:00+09:00")
    add_commit(path, "fix(api): escape pipe in cell.", date="2026-01-09T09:00:00+09:00")
    add_tag(path, "v0.2.0", date="2026-01-10T09:00:00+09:00")
    if remote:
        add_remote(path, remote)
    return path
