"""Renderers for CHANGELOG drafts, GitHub release notes, plain text and JSON."""

from __future__ import annotations

import json

from . import __version__
from .commits import OTHER_HEADING, Changelog, Commit

SECTION_EMOJI: dict[str, str] = {
    "Added": "✨",
    "Changed": "♻️",
    "Performance": "⚡",
    "Fixed": "🐛",
    "Documentation": "📝",
    "Tests": "✅",
    "Build & CI": "🔧",
    "Chores": "🧹",
    "Reverted": "⏪",
    "Other Changes": "📦",
}


def plural(count: int, singular: str, plural_form: str | None = None) -> str:
    """`1 commit` / `2 commits`."""

    word = singular if count == 1 else (plural_form or singular + "s")
    return f"{count} {word}"


def summary_line(cl: Changelog) -> str:
    summary = cl.summary()
    parts = [
        plural(int(summary["commits"]), "commit"),
        plural(int(summary["contributors"]), "contributor"),
        plural(int(summary["breaking"]), "breaking change"),
    ]
    return " · ".join(parts)


def _commit_ref(commit: Commit, cl: Changelog) -> str:
    url = cl.commit_url(commit)
    if url:
        return f"[`{commit.short_hash}`]({url})"
    return f"`{commit.short_hash}`"


def _commit_body(commit: Commit, cl: Changelog, *, include_note: bool) -> str:
    prefix = f"**{commit.scope}**: " if commit.scope else ""
    line = f"{prefix}{commit.description} ({_commit_ref(commit, cl)})"
    if include_note and commit.breaking_note:
        line += f" — {commit.breaking_note}"
    return line


def _group_by_scope(commits: tuple[Commit, ...]) -> list[tuple[str, list[Commit]]]:
    groups: list[tuple[str, list[Commit]]] = []
    for commit in commits:
        scope = commit.scope or "general"
        if groups and groups[-1][0] == scope:
            groups[-1][1].append(commit)
        else:
            groups.append((scope, [commit]))
    return groups


def _render_section_markdown(
    commits: tuple[Commit, ...],
    cl: Changelog,
    *,
    group_by: str,
    include_note: bool = False,
) -> list[str]:
    lines: list[str] = []
    if group_by == "scope":
        for scope, members in _group_by_scope(commits):
            lines.append(f"#### {scope}")
            lines.append("")
            for commit in members:
                lines.append(f"- {_commit_body(commit, cl, include_note=include_note)}")
            lines.append("")
    else:
        for commit in commits:
            lines.append(f"- {_commit_body(commit, cl, include_note=include_note)}")
        lines.append("")
    return lines


def _range_text(cl: Changelog) -> str:
    start = cl.from_ref if cl.from_ref else "beginning"
    return f"{start} → {cl.to_ref}"


def render_changelog_markdown(cl: Changelog, *, group_by: str = "type") -> str:
    """Keep a Changelog style draft (`# Changelog` + `## [version] - date`)."""

    lines: list[str] = ["# Changelog", ""]
    if cl.version is not None:
        lines.append(f"## [{cl.version}] - {cl.date}")
    else:
        lines.append("## [Unreleased]")
    lines.append("")

    if not cl.commits:
        lines.append("_No commits in range._")
        lines.append("")
    else:
        if cl.breaking:
            lines.append("### ⚠ BREAKING CHANGES")
            lines.append("")
            lines.extend(_render_section_markdown(cl.breaking, cl, group_by="type", include_note=True))
        for section in cl.sections:
            lines.append(f"### {section.heading}")
            lines.append("")
            lines.extend(_render_section_markdown(section.commits, cl, group_by=group_by))
        if cl.other:
            lines.append("### Other Changes")
            lines.append("")
            lines.extend(_render_section_markdown(cl.other, cl, group_by="type"))

        lines.append("### Contributors")
        lines.append("")
        for contributor in cl.contributors:
            lines.append(f"- {contributor.name}")
        lines.append("")
        lines.append(f"**{summary_line(cl)}**")
        lines.append("")

    if cl.compare_url and cl.from_ref:
        lines.append(f"[{cl.title}]: {cl.compare_url}")
        lines.append("")
    return "\n".join(lines).rstrip("\n") + "\n"


def render_release_notes_markdown(cl: Changelog, *, group_by: str = "type") -> str:
    """GitHub release notes style Markdown."""

    if cl.version is not None:
        label = cl.version if cl.version.lower().startswith("v") else f"v{cl.version}"
        heading = f"## {label} — {cl.date}"
    else:
        heading = "## Unreleased"
    lines: list[str] = [heading, ""]
    lines.append(f"**{summary_line(cl)}** · range `{cl.from_ref or 'beginning'}`...`{cl.to_ref}`")
    lines.append("")

    if not cl.commits:
        lines.append("_No commits in range._")
        lines.append("")
    else:
        if cl.breaking:
            lines.append("### ⚠️ Breaking Changes")
            lines.append("")
            lines.extend(_render_section_markdown(cl.breaking, cl, group_by="type", include_note=True))
        for section in cl.sections:
            emoji = SECTION_EMOJI.get(section.heading, "•")
            lines.append(f"### {emoji} {section.heading}")
            lines.append("")
            lines.extend(_render_section_markdown(section.commits, cl, group_by=group_by))
        if cl.other:
            lines.append(f"### {SECTION_EMOJI['Other Changes']} Other Changes")
            lines.append("")
            lines.extend(_render_section_markdown(cl.other, cl, group_by="type"))

    if cl.compare_url and cl.from_ref:
        lines.append(f"**Full Changelog**: {cl.compare_url}")
    else:
        lines.append(f"**Range**: `{cl.from_ref or 'beginning'}`...`{cl.to_ref}`")
    return "\n".join(lines).rstrip("\n") + "\n"


def render_text(cl: Changelog) -> str:
    """Plain-text outline."""

    title = f"Release {cl.version} ({cl.date})" if cl.version is not None else "Unreleased"
    lines: list[str] = [title, f"Range: {_range_text(cl)} ({summary_line(cl)})", ""]
    if not cl.commits:
        lines.append("No commits in range.")
        return "\n".join(lines) + "\n"

    def item(commit: Commit, *, include_note: bool) -> str:
        prefix = f"{commit.scope}: " if commit.scope else ""
        text = f"  - {prefix}{commit.description} ({commit.short_hash})"
        if include_note and commit.breaking_note:
            text += f" — {commit.breaking_note}"
        return text

    if cl.breaking:
        lines.append("BREAKING CHANGES")
        for commit in cl.breaking:
            lines.append(item(commit, include_note=True))
        lines.append("")
    for section in cl.sections:
        lines.append(section.heading.upper())
        for commit in section.commits:
            lines.append(item(commit, include_note=False))
        lines.append("")
    if cl.other:
        lines.append(OTHER_HEADING.upper())
        for commit in cl.other:
            lines.append(item(commit, include_note=False))
        lines.append("")
    lines.append("CONTRIBUTORS")
    for contributor in cl.contributors:
        lines.append(f"  - {contributor.name} ({plural(contributor.commits, 'commit')})")
    return "\n".join(lines).rstrip("\n") + "\n"


def render_json(cl: Changelog) -> str:
    data = {
        "tool": "changelog-from-git",
        "version": __version__,
        "document": cl.document,
        "repo": cl.repo,
        "range": {
            "from": cl.from_ref,
            "from_sha": cl.from_sha,
            "to": cl.to_ref,
            "to_sha": cl.to_sha,
        },
        "release": {
            "version": cl.version,
            "tag": cl.tag,
            "title": cl.title,
            "date": cl.date,
        },
        "summary": cl.summary(),
        "breaking": [commit.to_dict() for commit in cl.breaking],
        "sections": [
            {
                "heading": section.heading,
                "types": list(section.types),
                "commits": [commit.to_dict() for commit in section.commits],
            }
            for section in cl.sections
        ],
        "other": [commit.to_dict() for commit in cl.other],
        "contributors": [contributor.to_dict() for contributor in cl.contributors],
        "links": {"repository": cl.repository_url, "compare": cl.compare_url},
    }
    return json.dumps(data, ensure_ascii=False, indent=2) + "\n"


def render_document(cl: Changelog, fmt: str, *, group_by: str = "type") -> str:
    """Render *cl* as markdown (changelog or release notes), text or json."""

    if fmt == "json":
        return render_json(cl)
    if fmt == "text":
        return render_text(cl)
    if fmt == "markdown":
        if cl.document == "release-notes":
            return render_release_notes_markdown(cl, group_by=group_by)
        return render_changelog_markdown(cl, group_by=group_by)
    raise ValueError(f"unknown format: {fmt}")
