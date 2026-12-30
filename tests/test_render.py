import json

from changelog_from_git.commits import build_changelog, parse_commit
from changelog_from_git.gitio import RawCommit
from changelog_from_git.render import (
    plural,
    render_changelog_markdown,
    render_document,
    render_json,
    render_release_notes_markdown,
    render_text,
    summary_line,
)


def make(subject: str, short: str, *, name: str = "Taeyoon Kim", email: str = "kim@example.com", body: str = ""):
    return parse_commit(
        RawCommit(
            hash=short + "0" * 33,
            short_hash=short,
            author_name=name,
            author_email=email,
            date="2026-01-05",
            subject=subject,
            body=body,
        )
    )


def sample_changelog(*, version: str | None = "1.0.0", tag: str | None = "v1.0.0", **overrides):
    commits = [
        make("feat(api): add endpoint", "1111111"),
        make("feat(cli)!: rename --out to --output", "2222222", body="BREAKING CHANGE: use --output instead."),
        make("fix: null check", "3333333"),
        make("docs(readme): document exit codes", "4444444"),
        make("stray message", "5555555"),
    ]
    defaults = {
        "document": "changelog",
        "repo": ".",
        "from_ref": "v0.9.0",
        "from_sha": "0000001",
        "to_ref": "HEAD",
        "to_sha": "9999999",
        "version": version,
        "tag": tag,
        "date": "2026-01-10",
        "compare_url": None,
        "repository_url": None,
    }
    defaults.update(overrides)
    return build_changelog(commits, **defaults)


def test_plural():
    assert plural(1, "commit") == "1 commit"
    assert plural(2, "commit") == "2 commits"
    assert plural(0, "breaking change") == "0 breaking changes"


def test_summary_line():
    assert summary_line(sample_changelog()) == "5 commits · 1 contributor · 1 breaking change"


def test_changelog_markdown_structure():
    text = render_changelog_markdown(sample_changelog())
    assert text.startswith("# Changelog\n\n## [1.0.0] - 2026-01-10\n")
    assert "### ⚠ BREAKING CHANGES" in text
    assert "- **cli**: rename --out to --output (`2222222`) — use --output instead." in text
    assert "### Added\n\n- **api**: add endpoint (`1111111`)" in text
    assert "### Fixed\n\n- null check (`3333333`)" in text
    assert "### Documentation\n\n- **readme**: document exit codes (`4444444`)" in text
    assert "### Other Changes\n\n- stray message (`5555555`)" in text
    assert "### Contributors\n\n- Taeyoon Kim\n" in text
    assert text.rstrip().endswith("**5 commits · 1 contributor · 1 breaking change**")
    # breaking commit is not repeated in the Added section
    added_block = text.split("### Added")[1].split("###")[0]
    assert "rename --out" not in added_block
    assert "headings order: breaking before Added before Fixed before Documentation"
    assert text.index("BREAKING CHANGES") < text.index("### Added") < text.index("### Fixed") < text.index("### Documentation")


def test_changelog_markdown_unreleased_heading():
    text = render_changelog_markdown(sample_changelog(version=None, tag=None))
    assert "## [Unreleased]\n" in text
    assert "2026-01-10" not in text.split("###")[0]


def test_changelog_markdown_empty_range():
    changelog = build_changelog(
        [],
        document="changelog",
        repo=".",
        from_ref="v0.9.0",
        from_sha="0000001",
        to_ref="HEAD",
        to_sha="9999999",
        version="1.0.0",
        tag="v1.0.0",
        date="2026-01-10",
        compare_url=None,
        repository_url=None,
    )
    text = render_changelog_markdown(changelog)
    assert "_No commits in range._" in text
    assert "### Added" not in text


def test_changelog_markdown_group_by_scope():
    text = render_changelog_markdown(sample_changelog(), group_by="scope")
    added_block = text.split("### Added")[1].split("### Fixed")[0]
    assert "#### api\n\n- **api**: add endpoint" in added_block
    fixed_block = text.split("### Fixed")[1].split("\n### ")[0]
    assert "#### general\n\n- null check" in fixed_block


def test_changelog_markdown_with_links():
    changelog = sample_changelog(
        compare_url="https://github.com/o/r/compare/v0.9.0...HEAD",
        repository_url="https://github.com/o/r",
        commit_url_template="https://github.com/o/r/commit/{sha}",
    )
    text = render_changelog_markdown(changelog)
    assert "- **api**: add endpoint ([`1111111`](https://github.com/o/r/commit/1111111" + "0" * 33 + "))" in text
    assert "[1.0.0]: https://github.com/o/r/compare/v0.9.0...HEAD" in text


def test_release_notes_markdown_structure():
    changelog = sample_changelog(document="release-notes")
    text = render_release_notes_markdown(changelog)
    assert text.startswith("## v1.0.0 — 2026-01-10\n")
    assert "**5 commits · 1 contributor · 1 breaking change** · range `v0.9.0`...`HEAD`" in text
    assert "### ⚠️ Breaking Changes" in text
    assert "### ✨ Added" in text
    assert "### 🐛 Fixed" in text
    assert "### 📝 Documentation" in text
    assert "### 📦 Other Changes" in text
    assert text.rstrip().endswith("**Range**: `v0.9.0`...`HEAD`")


def test_release_notes_with_compare_link():
    changelog = sample_changelog(
        document="release-notes",
        compare_url="https://github.com/o/r/compare/v0.9.0...HEAD",
    )
    text = render_release_notes_markdown(changelog)
    assert text.rstrip().endswith("**Full Changelog**: https://github.com/o/r/compare/v0.9.0...HEAD")
    assert "**Range**" not in text


def test_release_notes_without_from_ref_uses_beginning():
    changelog = sample_changelog(document="release-notes", from_ref=None)
    text = render_release_notes_markdown(changelog)
    assert "range `beginning`...`HEAD`" in text
    assert "**Range**: `beginning`...`HEAD`" in text


def test_text_render():
    text = render_text(sample_changelog())
    assert text.startswith("Release 1.0.0 (2026-01-10)\n")
    assert "Range: v0.9.0 → HEAD (5 commits · 1 contributor · 1 breaking change)" in text
    assert "BREAKING CHANGES\n  - cli: rename --out to --output (2222222) — use --output instead." in text
    assert "ADDED\n  - api: add endpoint (1111111)" in text
    assert "OTHER CHANGES\n  - stray message (5555555)" in text
    assert "CONTRIBUTORS\n  - Taeyoon Kim (5 commits)" in text


def test_text_render_unreleased_and_empty():
    empty = build_changelog(
        [],
        document="changelog",
        repo=".",
        from_ref=None,
        from_sha=None,
        to_ref="HEAD",
        to_sha="9999999",
        version=None,
        tag=None,
        date="2026-01-10",
        compare_url=None,
        repository_url=None,
    )
    text = render_text(empty)
    assert text.startswith("Unreleased\n")
    assert "No commits in range." in text


def test_json_render_structure():
    changelog = sample_changelog(
        compare_url="https://github.com/o/r/compare/v0.9.0...HEAD",
        repository_url="https://github.com/o/r",
    )
    data = json.loads(render_json(changelog))
    assert data["tool"] == "changelog-from-git"
    assert data["document"] == "changelog"
    assert data["repo"] == "."
    assert data["range"] == {
        "from": "v0.9.0",
        "from_sha": "0000001",
        "to": "HEAD",
        "to_sha": "9999999",
    }
    assert data["release"] == {"version": "1.0.0", "tag": "v1.0.0", "title": "1.0.0", "date": "2026-01-10"}
    assert data["summary"]["commits"] == 5
    assert data["summary"]["breaking"] == 1
    assert [c["description"] for c in data["breaking"]] == ["rename --out to --output"]
    assert data["breaking"][0]["breaking_note"] == "use --output instead."
    headings = [section["heading"] for section in data["sections"]]
    assert headings == ["Added", "Fixed", "Documentation"]
    assert data["sections"][0]["types"] == ["feat"]
    assert [c["subject"] for c in data["other"]] == ["stray message"]
    assert data["contributors"] == [{"name": "Taeyoon Kim", "email": "kim@example.com", "commits": 5}]
    assert data["links"] == {
        "repository": "https://github.com/o/r",
        "compare": "https://github.com/o/r/compare/v0.9.0...HEAD",
    }


def test_render_document_dispatches():
    changelog = sample_changelog()
    assert render_document(changelog, "markdown") == render_changelog_markdown(changelog)
    assert render_document(changelog, "text") == render_text(changelog)
    assert render_document(changelog, "json") == render_json(changelog)
    notes = sample_changelog(document="release-notes")
    assert render_document(notes, "markdown") == render_release_notes_markdown(notes)


def test_release_notes_json_keeps_document_kind():
    data = json.loads(render_document(sample_changelog(document="release-notes"), "json"))
    assert data["document"] == "release-notes"
