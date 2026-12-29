"""Conventional Commit parsing and the changelog data model."""

from __future__ import annotations

import re
from dataclasses import dataclass

from .gitio import RawCommit

STANDARD_TYPES: tuple[str, ...] = (
    "feat",
    "fix",
    "perf",
    "refactor",
    "docs",
    "test",
    "chore",
    "build",
    "ci",
    "style",
    "revert",
)

HEADER_RE = re.compile(
    r"^(?P<type>[a-zA-Z]+)(?:\((?P<scope>[^()\r\n]+)\))?(?P<breaking>!)?: (?P<description>\S.*)$"
)

BREAKING_LINE_RE = re.compile(r"^BREAKING[ -]CHANGE:\s*(.*)$")
FOOTER_RE = re.compile(r"^(?:BREAKING[ -]CHANGE|[A-Za-z][A-Za-z-]*)(?:: | #)")

TYPE_TO_SECTION: dict[str, str] = {
    "feat": "Added",
    "fix": "Fixed",
    "perf": "Performance",
    "refactor": "Changed",
    "style": "Changed",
    "docs": "Documentation",
    "test": "Tests",
    "build": "Build & CI",
    "ci": "Build & CI",
    "chore": "Chores",
    "revert": "Reverted",
}

SECTION_ORDER: tuple[str, ...] = (
    "Added",
    "Changed",
    "Performance",
    "Fixed",
    "Documentation",
    "Tests",
    "Build & CI",
    "Chores",
    "Reverted",
)

SECTION_TYPES: dict[str, tuple[str, ...]] = {
    "Added": ("feat",),
    "Changed": ("refactor", "style"),
    "Performance": ("perf",),
    "Fixed": ("fix",),
    "Documentation": ("docs",),
    "Tests": ("test",),
    "Build & CI": ("build", "ci"),
    "Chores": ("chore",),
    "Reverted": ("revert",),
}

OTHER_HEADING = "Other Changes"


@dataclass(frozen=True)
class Commit:
    """A parsed commit."""

    hash: str
    short_hash: str
    author_name: str
    author_email: str
    date: str
    subject: str
    body: str
    type: str | None
    scope: str | None
    description: str
    breaking: bool
    bang: bool
    breaking_note: str | None
    conventional: bool
    known_type: bool

    @property
    def section(self) -> str:
        if not self.conventional or self.type is None or self.type not in TYPE_TO_SECTION:
            return OTHER_HEADING
        return TYPE_TO_SECTION[self.type]

    def to_dict(self) -> dict[str, object]:
        return {
            "hash": self.hash,
            "short_hash": self.short_hash,
            "type": self.type,
            "scope": self.scope,
            "breaking": self.breaking,
            "breaking_note": self.breaking_note,
            "description": self.description,
            "subject": self.subject,
            "author": {"name": self.author_name, "email": self.author_email},
            "date": self.date,
        }


@dataclass(frozen=True)
class Contributor:
    """A commit author with their commit count."""

    name: str
    email: str
    commits: int

    def to_dict(self) -> dict[str, object]:
        return {"name": self.name, "email": self.email, "commits": self.commits}


@dataclass(frozen=True)
class Section:
    """One changelog section (Keep a Changelog heading) with its commits."""

    heading: str
    types: tuple[str, ...]
    commits: tuple[Commit, ...]


@dataclass(frozen=True)
class Changelog:
    """Everything the renderers need."""

    document: str
    repo: str
    from_ref: str | None
    from_sha: str | None
    to_ref: str
    to_sha: str
    version: str | None
    tag: str | None
    date: str
    commits: tuple[Commit, ...]
    breaking: tuple[Commit, ...]
    sections: tuple[Section, ...]
    other: tuple[Commit, ...]
    contributors: tuple[Contributor, ...]
    compare_url: str | None
    repository_url: str | None
    commit_url_template: str | None = None

    @property
    def title(self) -> str:
        return self.version or "Unreleased"

    def commit_url(self, commit: Commit) -> str | None:
        if self.commit_url_template:
            return self.commit_url_template.format(sha=commit.hash)
        return None

    def summary(self) -> dict[str, object]:
        by_type: dict[str, int] = {}
        conventional = 0
        for commit in self.commits:
            if commit.conventional:
                conventional += 1
                if commit.type is not None:
                    by_type[commit.type] = by_type.get(commit.type, 0) + 1
        return {
            "commits": len(self.commits),
            "conventional": conventional,
            "non_conventional": len(self.commits) - conventional,
            "breaking": len(self.breaking),
            "contributors": len(self.contributors),
            "by_type": dict(sorted(by_type.items())),
        }


def extract_breaking_note(body: str) -> str | None:
    """Return the text of a `BREAKING CHANGE:` / `BREAKING-CHANGE:` footer, if any."""

    lines = body.splitlines()
    for index, line in enumerate(lines):
        match = BREAKING_LINE_RE.match(line.strip())
        if not match:
            continue
        parts: list[str] = []
        if match.group(1).strip():
            parts.append(match.group(1).strip())
        for follow in lines[index + 1 :]:
            stripped = follow.strip()
            if not stripped or FOOTER_RE.match(stripped):
                break
            parts.append(stripped)
        return " ".join(parts) if parts else None
    return None


def parse_commit(raw: RawCommit) -> Commit:
    """Parse one raw commit into a Commit (never raises)."""

    note = extract_breaking_note(raw.body)
    match = HEADER_RE.match(raw.subject)
    if not match:
        return Commit(
            hash=raw.hash,
            short_hash=raw.short_hash,
            author_name=raw.author_name,
            author_email=raw.author_email,
            date=raw.date,
            subject=raw.subject,
            body=raw.body,
            type=None,
            scope=None,
            description=raw.subject,
            breaking=note is not None,
            bang=False,
            breaking_note=note,
            conventional=False,
            known_type=False,
        )
    ctype = match.group("type")
    scope = match.group("scope")
    bang = bool(match.group("breaking"))
    return Commit(
        hash=raw.hash,
        short_hash=raw.short_hash,
        author_name=raw.author_name,
        author_email=raw.author_email,
        date=raw.date,
        subject=raw.subject,
        body=raw.body,
        type=ctype,
        scope=scope,
        description=match.group("description").strip(),
        breaking=bang or note is not None,
        bang=bang,
        breaking_note=note,
        conventional=True,
        known_type=ctype in STANDARD_TYPES,
    )


def _commit_sort_key(commit: Commit) -> tuple[str, str, str]:
    return (commit.scope or "", commit.description.lower(), commit.short_hash)


def build_changelog(
    commits: list[Commit],
    *,
    document: str,
    repo: str,
    from_ref: str | None,
    from_sha: str | None,
    to_ref: str,
    to_sha: str,
    version: str | None,
    tag: str | None,
    date: str,
    compare_url: str | None,
    repository_url: str | None,
    commit_url_template: str | None = None,
) -> Changelog:
    """Group parsed commits into breaking changes, Keep a Changelog sections and an Other bucket."""

    breaking = sorted((c for c in commits if c.breaking), key=_commit_sort_key)
    sections: list[Section] = []
    for heading in SECTION_ORDER:
        members = [
            c for c in commits if c.conventional and not c.breaking and c.section == heading
        ]
        if members:
            sections.append(
                Section(
                    heading=heading,
                    types=SECTION_TYPES[heading],
                    commits=tuple(sorted(members, key=_commit_sort_key)),
                )
            )
    other = [c for c in commits if not c.conventional or (not c.known_type and not c.breaking)]
    # keep chronological order for the "Other" bucket
    order = {c.hash: index for index, c in enumerate(commits)}
    other.sort(key=lambda c: order[c.hash])

    counts: dict[str, int] = {}
    names: dict[str, str] = {}
    for commit in commits:
        key = commit.author_email.lower() or commit.author_name.lower()
        counts[key] = counts.get(key, 0) + 1
        names.setdefault(key, commit.author_name)
    contributors = [
        Contributor(name=names[key], email=key, commits=count)
        for key, count in sorted(counts.items(), key=lambda item: (-item[1], names[item[0]].lower()))
    ]

    return Changelog(
        document=document,
        repo=repo,
        from_ref=from_ref,
        from_sha=from_sha,
        to_ref=to_ref,
        to_sha=to_sha,
        version=version,
        tag=tag,
        date=date,
        commits=tuple(commits),
        breaking=tuple(breaking),
        sections=tuple(sections),
        other=tuple(other),
        contributors=tuple(contributors),
        compare_url=compare_url,
        repository_url=repository_url,
        commit_url_template=commit_url_template,
    )


def display_version(version: str | None) -> str | None:
    """Normalise a version for display: allow an optional leading `v`."""

    if version is None:
        return None
    return version.strip() or None


def normalise_tag_version(tag: str) -> str:
    """`v1.2.0` -> `1.2.0`; other tag names are kept as-is."""

    if len(tag) > 1 and tag[0] == "v" and tag[1].isdigit():
        return tag[1:]
    return tag
